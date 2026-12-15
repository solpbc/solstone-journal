// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! TLS client construction and loopback-only certificate trust for IMAP
//! (implicit TLS and STARTTLS) over workspace `rustls` + `webpki-roots`.

use std::sync::{Arc, Mutex};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, DigitallySignedStruct, Error as TlsError, RootCertStore, SignatureScheme,
};
use sha2::{Digest, Sha256};

use crate::error::{EmailError, Result};
use crate::store::{ImapConnectionConfig, is_loopback_host, normalize_cert_sha256};

/// Shared slot populated when a loopback TLS handshake rejects an untrusted
/// leaf certificate, allowing the caller to surface its SHA-256 fingerprint.
pub(crate) type UntrustedFingerprintSlot = Arc<Mutex<Option<String>>>;

/// Build a `rustls::ClientConfig` for `cfg`.
///
/// - Remote hosts ALWAYS use `webpki-roots` strictly; custom CA or fingerprint
///   pinning is refused upfront.
/// - Loopback hosts (`localhost`, `127.0.0.1`, `::1`) may supply a custom CA
///   PEM or a pinned leaf SHA-256 hex digest. Without one, standard webpki
///   verification runs and records the rejected leaf certificate's SHA-256
///   fingerprint so the owner can inspect and pin it.
pub(crate) fn build_tls_config(
    cfg: &ImapConnectionConfig,
) -> Result<(Arc<ClientConfig>, UntrustedFingerprintSlot)> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let fp_slot: UntrustedFingerprintSlot = Arc::new(Mutex::new(None));
    let loopback = is_loopback_host(&cfg.host);

    if !loopback && (cfg.ca_cert_pem.is_some() || cfg.cert_sha256.is_some()) {
        return Err(EmailError::InvalidInput(
            "custom certificate trust is allowed for loopback servers only".into(),
        ));
    }

    if loopback && let Some(ref hex_fp) = cfg.cert_sha256 {
        let expected = decode_sha256_hex(hex_fp)?;
        let verifier = Arc::new(PinnedLoopbackCertVerifier {
            expected_sha256: expected,
            algs: provider.signature_verification_algorithms,
            observed_untrusted: Arc::clone(&fp_slot),
        });
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| EmailError::TlsFailed(e.to_string()))?
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_no_client_auth();
        return Ok((Arc::new(config), fp_slot));
    }

    let mut roots = RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    if loopback && let Some(ref pem) = cfg.ca_cert_pem {
        let certs = parse_pem_certificates(pem)?;
        if certs.is_empty() {
            return Err(EmailError::InvalidInput(
                "no PEM certificates found in custom CA bundle".into(),
            ));
        }
        let (added, _) = roots.add_parsable_certificates(certs);
        if added == 0 {
            return Err(EmailError::InvalidInput(
                "custom CA PEM did not contain a valid X.509 certificate".into(),
            ));
        }
    }

    if loopback {
        let webpki = rustls::client::WebPkiServerVerifier::builder_with_provider(
            Arc::new(roots),
            Arc::clone(&provider),
        )
        .build()
        .map_err(|e| EmailError::TlsFailed(e.to_string()))?;
        let verifier = Arc::new(RecordingLoopbackVerifier {
            inner: webpki,
            observed_untrusted: Arc::clone(&fp_slot),
        });
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| EmailError::TlsFailed(e.to_string()))?
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_no_client_auth();
        return Ok((Arc::new(config), fp_slot));
    }

    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| EmailError::TlsFailed(e.to_string()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok((Arc::new(config), fp_slot))
}

/// Convert a TLS handshake/IO error into the appropriate typed [`EmailError`],
/// surfacing `TlsUntrustedCert` when a loopback server failed verification and
/// recorded its leaf SHA-256 fingerprint.
pub(crate) fn map_tls_io_error(
    err: std::io::Error,
    host: &str,
    fp_slot: &UntrustedFingerprintSlot,
) -> EmailError {
    if is_loopback_host(host)
        && let Ok(guard) = fp_slot.lock()
        && let Some(fp) = guard.as_ref()
    {
        return EmailError::TlsUntrustedCert {
            fingerprint: fp.clone(),
            detail: err.to_string(),
        };
    }
    let msg = err.to_string();
    let lower = msg.to_ascii_lowercase();
    if lower.contains("certificate")
        || lower.contains("handshake")
        || lower.contains("tls")
        || lower.contains("ssl")
        || lower.contains("alert")
        || lower.contains("cipher")
        || lower.contains("unexpected eof")
        || lower.contains("connection reset")
    {
        EmailError::TlsFailed(msg)
    } else {
        EmailError::Unreachable(msg)
    }
}

/// Parse one or more `-----BEGIN CERTIFICATE-----` blocks into DER bytes.
pub(crate) fn parse_pem_certificates(pem: &str) -> Result<Vec<CertificateDer<'static>>> {
    let mut certs = Vec::new();
    let mut in_block = false;
    let mut b64 = String::new();
    for line in pem.lines() {
        let trimmed = line.trim();
        if trimmed == "-----BEGIN CERTIFICATE-----" {
            in_block = true;
            b64.clear();
            continue;
        }
        if trimmed == "-----END CERTIFICATE-----" {
            if in_block {
                let der = base64_decode_standard(&b64).ok_or_else(|| {
                    EmailError::InvalidInput("malformed base64 in PEM certificate".into())
                })?;
                certs.push(CertificateDer::from(der));
                b64.clear();
                in_block = false;
            }
            continue;
        }
        if in_block {
            b64.push_str(trimmed);
        }
    }
    Ok(certs)
}

/// Lowercase 64-character hex SHA-256 digest of DER certificate bytes.
#[must_use]
pub(crate) fn cert_sha256_hex(der: &[u8]) -> String {
    let digest = Sha256::digest(der);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn decode_sha256_hex(raw: &str) -> Result<[u8; 32]> {
    let norm = normalize_cert_sha256(raw)?;
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let pair = &norm[i * 2..i * 2 + 2];
        *slot = u8::from_str_radix(pair, 16).map_err(|_| {
            EmailError::InvalidInput("invalid SHA-256 hex certificate fingerprint".into())
        })?;
    }
    Ok(out)
}

#[derive(Debug)]
struct RecordingLoopbackVerifier {
    inner: Arc<dyn ServerCertVerifier>,
    observed_untrusted: UntrustedFingerprintSlot,
}

impl ServerCertVerifier for RecordingLoopbackVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, TlsError> {
        match self.inner.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        ) {
            Ok(v) => Ok(v),
            Err(err) => {
                if let Ok(mut slot) = self.observed_untrusted.lock() {
                    *slot = Some(cert_sha256_hex(end_entity.as_ref()));
                }
                Err(err)
            }
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

#[derive(Debug)]
struct PinnedLoopbackCertVerifier {
    expected_sha256: [u8; 32],
    algs: rustls::crypto::WebPkiSupportedAlgorithms,
    observed_untrusted: UntrustedFingerprintSlot,
}

impl ServerCertVerifier for PinnedLoopbackCertVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, TlsError> {
        let actual: [u8; 32] = Sha256::digest(end_entity.as_ref()).into();
        // Constant-time byte compare to avoid leaking prefix match timing.
        let mut diff = 0u8;
        for (a, b) in actual.iter().zip(self.expected_sha256.iter()) {
            diff |= a ^ b;
        }
        if diff == 0 {
            Ok(ServerCertVerified::assertion())
        } else {
            if let Ok(mut slot) = self.observed_untrusted.lock() {
                *slot = Some(cert_sha256_hex(end_entity.as_ref()));
            }
            Err(TlsError::InvalidCertificate(
                rustls::CertificateError::UnknownIssuer,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.algs)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.algs)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algs.supported_schemes()
    }
}

/// Encode bytes using standard RFC 4648 base64 (`+`, `/`, `=`).
#[must_use]
pub(crate) fn base64_encode_standard(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Decode standard RFC 4648 base64 (ignoring ASCII whitespace).
pub(crate) fn base64_decode_standard(input: &str) -> Option<Vec<u8>> {
    let cleaned: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if cleaned.is_empty() || !cleaned.len().is_multiple_of(4) {
        return None;
    }
    let val = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    for (idx, chunk) in cleaned.chunks_exact(4).enumerate() {
        let is_last = (idx + 1) * 4 == cleaned.len();
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        let pad_c = chunk[2] == b'=';
        let pad_d = chunk[3] == b'=';
        if (pad_c || pad_d) && !is_last {
            return None;
        }
        if pad_c && !pad_d {
            return None;
        }
        let c = if pad_c { 0 } else { val(chunk[2])? };
        let d = if pad_d { 0 } else { val(chunk[3])? };
        let triple =
            (u32::from(a) << 18) | (u32::from(b) << 12) | (u32::from(c) << 6) | u32::from(d);
        out.push(((triple >> 16) & 0xFF) as u8);
        if !pad_c {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if !pad_d {
            out.push((triple & 0xFF) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{PROVIDER_IMAP, TlsMode};
    use std::net::IpAddr;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn loopback_cfg(host: &str) -> ImapConnectionConfig {
        ImapConnectionConfig {
            provider: PROVIDER_IMAP.to_owned(),
            account: "alice@example.org".into(),
            account_subject: None,
            username: "alice@example.org".into(),
            password: "secret".into(),
            auth_mode: crate::store::AuthMode::Password,
            oauth_access_token: None,
            oauth_provider_id: None,
            oauth_issuer: None,
            host: host.to_owned(),
            port: 993,
            tls_mode: TlsMode::ImplicitTls,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        }
    }

    fn make_self_signed_loopback_cert() -> (CertificateDer<'static>, String, String) {
        let certified = rcgen::generate_simple_self_signed(vec![
            "localhost".to_owned(),
            "127.0.0.1".to_owned(),
        ])
        .expect("generate self-signed loopback cert");
        let der = CertificateDer::from(certified.cert.der().to_vec());
        let fp = cert_sha256_hex(der.as_ref());
        let pem = certified.cert.pem();
        (der, fp, pem)
    }

    #[test]
    fn refuses_custom_ca_or_pin_on_non_loopback_hosts() {
        let (_der, fp, pem) = make_self_signed_loopback_cert();
        let mut with_ca = loopback_cfg("imap.example.org");
        with_ca.ca_cert_pem = Some(pem);
        assert!(matches!(
            build_tls_config(&with_ca),
            Err(EmailError::InvalidInput(_))
        ));

        let mut with_pin = loopback_cfg("imap.example.org");
        with_pin.cert_sha256 = Some(fp);
        assert!(matches!(
            build_tls_config(&with_pin),
            Err(EmailError::InvalidInput(_))
        ));
    }

    #[test]
    fn loopback_untrusted_cert_records_sha256_and_maps_to_typed_error() {
        let (der, expected_fp, _pem) = make_self_signed_loopback_cert();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let webpki =
            rustls::client::WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider)
                .build()
                .unwrap();
        let slot: UntrustedFingerprintSlot = Arc::new(Mutex::new(None));
        let verifier = RecordingLoopbackVerifier {
            inner: webpki,
            observed_untrusted: Arc::clone(&slot),
        };
        let now = UnixTime::since_unix_epoch(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default(),
        );
        let server_name = ServerName::IpAddress(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST).into());
        assert!(
            verifier
                .verify_server_cert(&der, &[], &server_name, &[], now)
                .is_err()
        );
        assert_eq!(slot.lock().unwrap().as_deref(), Some(expected_fp.as_str()));

        let mapped = map_tls_io_error(std::io::Error::other("unknown issuer"), "127.0.0.1", &slot);
        match mapped {
            EmailError::TlsUntrustedCert { fingerprint, .. } => {
                assert_eq!(fingerprint, expected_fp);
            }
            other => panic!("expected TlsUntrustedCert, got {other:?}"),
        }
    }

    #[test]
    fn loopback_pin_verifier_accepts_matching_sha256_and_rejects_mismatch() {
        let (der, fp, _pem) = make_self_signed_loopback_cert();
        let provider = rustls::crypto::aws_lc_rs::default_provider();
        let slot: UntrustedFingerprintSlot = Arc::new(Mutex::new(None));
        let expected = decode_sha256_hex(&fp).unwrap();
        let verifier = PinnedLoopbackCertVerifier {
            expected_sha256: expected,
            algs: provider.signature_verification_algorithms,
            observed_untrusted: Arc::clone(&slot),
        };
        let now = UnixTime::since_unix_epoch(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default(),
        );
        let server_name = ServerName::try_from("localhost").unwrap();
        assert!(
            verifier
                .verify_server_cert(&der, &[], &server_name, &[], now)
                .is_ok()
        );
        assert!(slot.lock().unwrap().is_none());

        let mut wrong = expected;
        wrong[0] ^= 0xFF;
        let bad_verifier = PinnedLoopbackCertVerifier {
            expected_sha256: wrong,
            algs: provider.signature_verification_algorithms,
            observed_untrusted: Arc::clone(&slot),
        };
        assert!(
            bad_verifier
                .verify_server_cert(&der, &[], &server_name, &[], now)
                .is_err()
        );
        assert_eq!(slot.lock().unwrap().as_deref(), Some(fp.as_str()));
    }

    #[test]
    fn loopback_custom_ca_pem_builds_and_verifies_ip_san_cert() {
        let (der, _fp, pem) = make_self_signed_loopback_cert();
        let mut cfg = loopback_cfg("127.0.0.1");
        cfg.ca_cert_pem = Some(pem.clone());
        let (_client_cfg, _slot) = build_tls_config(&cfg).expect("loopback custom CA accepted");

        let parsed = parse_pem_certificates(&pem).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].as_ref(), der.as_ref());

        // Reject malformed PEM on loopback cleanly.
        let mut bad_cfg = loopback_cfg("localhost");
        bad_cfg.ca_cert_pem = Some("not a certificate".into());
        assert!(matches!(
            build_tls_config(&bad_cfg),
            Err(EmailError::InvalidInput(_))
        ));
    }

    #[test]
    fn base64_round_trips_binary_and_utf8_payloads() {
        for raw in [
            b"".as_slice(),
            b"a",
            b"ab",
            b"abc",
            b"\0alice@example.org\0p@ss-w0rd \"caf\xc3\xa9\"",
        ] {
            let enc = base64_encode_standard(raw);
            if raw.is_empty() {
                assert_eq!(enc, "");
            } else {
                assert_eq!(base64_decode_standard(&enc).as_deref(), Some(raw));
            }
        }
    }
}
