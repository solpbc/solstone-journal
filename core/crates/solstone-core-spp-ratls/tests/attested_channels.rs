// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Real-boundary RA-TLS channel tests that bind loopback sockets.

use std::{
    collections::BTreeSet,
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream},
    path::Path,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, SystemTime},
};

use rcgen::{CertificateParams, CustomExtension, KeyPair, PKCS_ECDSA_P256_SHA256};
use ring::{
    rand::SystemRandom,
    signature::{RSA_PKCS1_SHA256, RsaKeyPair},
};
use rustls::{
    ServerConfig, ServerConnection, StreamOwned,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
    server::{ClientHello, ResolvesServerCert},
    sign::CertifiedKey,
};
use socket2::{Domain, Protocol, Socket, Type};
use solstone_core_spp_attest::{
    CpuBundle, PcrMode,
    nvgpu::claims::GpuAppraisal,
    snp::{CpuAppraisal, CpuTcb, TcbVersion, check_pcr_fingerprint},
};
use solstone_core_spp_ratls::{
    AttestationFailureKind, AttestationStateStore, AttestedChannel, CompositeVerdict,
    CompositeVerificationError, CompositeVerificationInput, CompositeVerifier, RatlsChannelError,
    RatlsEndpoint, classify_channel_failure,
    qualification::{QualificationRequest, qualification_policy, run_qualification},
    ratls::contract::{
        COMPOSITE_EVIDENCE_OID, CompositeEvidence, EXPORTER_BYTES, EXPORTER_LABEL,
        EXPORTER_PROOF_MEDIA_TYPE, ExporterProof, exporter_binding, exporter_context,
    },
    send_json_request,
};
use x509_parser::{pem::parse_x509_pem, prelude::FromDer};

const MAX_PROOF_RESPONSE_HEADERS: usize = 16 * 1024;
const MAX_PROOF_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(2);
const THREAD_TIMEOUT: Duration = Duration::from_secs(3);

struct AcceptingCompositeVerifier;
struct RejectingCompositeVerifier;

const TEST_AK_PRIVATE_PEM: &str = "-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQDd4QO8Gw8LEy9I\nBWtcCN/nqi8GQAwYRMrPKcvR98vqWF6VImZoRQVLotl9ud+k/oSzDH/APeKzdhlH\nyMhHedGJxDProAmegyeIi7TtekICkM811sslns7kyCaCRRV90nQ0Gzmf7WWCsOJX\nRwAH3YQlAJAMfK/SLRnoVb3bG1qwfnCOrNuhsmcMZt7baMH8HpG1/rm39KrRFnow\n5lyIBuoGH9TXuellFb4MTMf8ntXMosqOHe4R3LpfaJ17KjBZkGPPwy+PRiVidfYt\nKkwrCWS30XPfsahxCIF8+aFFmb12fpDvR7g4K+7xrhmfL8SXx00n5C00ucmUSCRT\n0QekpVujAgMBAAECggEADkrHwE6n5ek68vMyaq/BqH0MYWUvwkJwI+8Hy4MgNfyy\nPv4DxbSodipLwy79anXgm13zPrFd0HyLfVXAHOaKakrio0tgQz8khUWmhmOJK/wi\n9M9cr5QutIr1/A8yJrQvOwoD6LrUfpohQkj3BgqtT+rc3IkNlEbGc/JN8/arnVGw\n73DA82n4ajY16mlGBTVVMVmBr77D1as0fAUF8mH5S1mCkmdHz1FJOyEDG3F4C/Gm\nR6ZAnEN/dd4eCTI4GMcfrUZV/LXZuwE2xkUoCMP/7h7S+PA08RIDLZu/b/2c4kZp\nN37Hr+BvmPRpui74NzQszMXvpuLVxTr0/CebRisr5QKBgQD95euOEySX0bsyyQsq\ngwPycxpTJl9h0xUBUuZ69zRXMbYY6tc7xAlQaZSYaNfsFGLvPYxelZGVgXbw+nEI\nKoFuz70AI8HrDX1fb6IOQ6NwGT2qPkqZpySmJC9CQ8WcRwX8sdKVrigHPvI0i4tt\nQh4DOYOgmo1BTnWYRk0EuCEX5wKBgQDftzyvg4WaVp5xyZVyc8bCooMwfbnRKvBk\nYwwpxAJZQssRtWgy6gZ7f1m4wIaxmdNay9oKzMoGEaq6hb23uTe90nNyNtvb69I/\nBdJT6/HA8fmRyyyLqfcBLhpiqVlWWEuk1NHvti96VkjgVz7scVIV34kvEqPV+z/X\nVT/ibvX25QKBgQCaQ3cydIkYQVL3EVXad44PYkYNXVQ4sLKjgkYNUmOX0tlsHEu3\nwW1TUUL6s0D17JEMAR5nXYL+DpJA6jmBF6patJeGHTO2aBTTxpT1C72i34MrC/vx\nja9jzrp0DY9kW3bUyQpE7XLerC0nJd4J/VEU7n3+N8k5c71ZTuV+x4074wKBgCuE\nLR3G65oV90QS/isBMkxx6CrqidaSD6i3S4pkQkCyqWWMb/RXaWNkZkN1z72EOoSS\n2pr3MuTzUs5tbXXrZVhbM3GoEiQ5PvBbZYpFfwUVDIK7jrKsIQvtt9wxLNuK2Uv6\nyctjGOEnH43j6q17bYgrrzek3JGnCcgNIRwekWGxAoGAe6Et5hGK+jLoRmUIvoZw\nBriUxphnVgDIvZpWb3ZYNdKlHHVQh4GwClJ3cfFoTYKjI1KRdUjEAZg8dAmAr+gN\niEljJylwJzlVN6TJ43FQ2UwqcglRHGyir9lyfCaNvDJqAuGSfGF6AhRZl7MSpcou\nE9nC0XWcWIVtpOJj3T+19Jk=\n-----END PRIVATE KEY-----\n";
const TEST_AK_PUBLIC_PEM: &str = "-----BEGIN PUBLIC KEY-----\nMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA3eEDvBsPCxMvSAVrXAjf\n56ovBkAMGETKzynL0ffL6lhelSJmaEUFS6LZfbnfpP6Eswx/wD3is3YZR8jIR3nR\nicQz66AJnoMniIu07XpCApDPNdbLJZ7O5MgmgkUVfdJ0NBs5n+1lgrDiV0cAB92E\nJQCQDHyv0i0Z6FW92xtasH5wjqzbobJnDGbe22jB/B6Rtf65t/Sq0RZ6MOZciAbq\nBh/U17npZRW+DEzH/J7VzKLKjh3uEdy6X2ideyowWZBjz8Mvj0YlYnX2LSpMKwlk\nt9Fz37GocQiBfPmhRZm9dn6Q70e4OCvu8a4Zny/El8dNJ+QtNLnJlEgkU9EHpKVb\nowIDAQAB\n-----END PUBLIC KEY-----\n";

impl CompositeVerifier for AcceptingCompositeVerifier {
    fn verify(
        &self,
        _: CpuBundle<'_>,
        _: CompositeVerificationInput<'_>,
    ) -> Result<CompositeVerdict, CompositeVerificationError> {
        Ok(test_verdict())
    }
}

impl CompositeVerifier for RejectingCompositeVerifier {
    fn verify(
        &self,
        _: CpuBundle<'_>,
        _: CompositeVerificationInput<'_>,
    ) -> Result<CompositeVerdict, CompositeVerificationError> {
        Err(CompositeVerificationError {
            reason_code: "composite_appraisal_failed",
        })
    }
}

#[derive(Debug)]
struct StaticCertResolver(Arc<CertifiedKey>);

impl ResolvesServerCert for StaticCertResolver {
    fn resolve(&self, _: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        Some(self.0.clone())
    }
}

fn server_config(
    versions: &[&'static rustls::SupportedProtocolVersion],
    certificate: CertificateDer<'static>,
    private_key: PrivateKeyDer<'static>,
) -> ServerConfig {
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    let signing_key = provider
        .key_provider
        .load_private_key(private_key)
        .expect("test signing key");
    let certified_key = CertifiedKey::new(vec![certificate], signing_key);
    ServerConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(versions)
        .expect("test protocol versions")
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(StaticCertResolver(Arc::new(certified_key))))
}

fn test_verdict() -> CompositeVerdict {
    let tcb = TcbVersion {
        boot_loader: None,
        tee: None,
        snp: None,
        microcode: None,
        fmc: None,
    };
    CompositeVerdict {
        verified: true,
        legs: ["cpu", "gpu"],
        substrate: String::new(),
        checked_at: SystemTime::UNIX_EPOCH,
        cpu: CpuAppraisal {
            steps: Vec::new(),
            hcla_version: 0,
            report_version: 0,
            cpuid_family: None,
            cpuid_model: None,
            cpuid_step: None,
            tcb: CpuTcb {
                current: tcb.clone(),
                reported: tcb.clone(),
                committed: tcb.clone(),
                launch: tcb,
            },
            pcr_sha256: String::new(),
            host_data_hex: String::new(),
            measurement_hex: String::new(),
            chip_id_hex: String::new(),
        },
        gpu: GpuAppraisal {
            steps: Vec::new(),
            driver_version: String::new(),
            vbios_version: String::new(),
            hwmodel: String::new(),
            ueid: String::new(),
            oemid: String::new(),
            eat_nonce: String::new(),
            claims_version: String::new(),
            arch: String::new(),
            envelope_gpu_uuid: String::new(),
            status: solstone_core_spp_attest::nvgpu::GpuStatusAuthorization::OnlineNonce,
        },
    }
}

fn test_quote(binding: &[u8; EXPORTER_BYTES]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let (_, private_key) = parse_x509_pem(TEST_AK_PRIVATE_PEM.as_bytes()).expect("test AK PEM");
    test_quote_signed_by(binding, &private_key.contents)
}

fn test_quote_signed_by(
    binding: &[u8; EXPORTER_BYTES],
    ak_pkcs8: &[u8],
) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut pcrs = Vec::new();
    pcrs.extend_from_slice(&1u32.to_le_bytes());
    pcrs.extend_from_slice(&0x000bu16.to_le_bytes());
    pcrs.push(1);
    pcrs.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0]);
    pcrs.extend_from_slice(&[0; 5]);
    for _ in 1..8 {
        pcrs.extend_from_slice(&[0; 16]);
    }
    pcrs.extend_from_slice(&1u32.to_le_bytes());
    pcrs.extend_from_slice(&1u32.to_le_bytes());
    pcrs.extend_from_slice(&32u16.to_le_bytes());
    pcrs.extend_from_slice(&[0x42; 32]);
    pcrs.extend_from_slice(&[0; 32]);
    for _ in 1..8 {
        pcrs.extend_from_slice(&[0; 66]);
    }

    let pcr_digest = ring::digest::digest(&ring::digest::SHA256, &[0x42; 32]);
    let mut quote_message = Vec::new();
    quote_message.extend_from_slice(&0xff54_4347u32.to_be_bytes());
    quote_message.extend_from_slice(&0x8018u16.to_be_bytes());
    quote_message.extend_from_slice(&0u16.to_be_bytes());
    quote_message.extend_from_slice(&32u16.to_be_bytes());
    quote_message.extend_from_slice(binding);
    quote_message.extend_from_slice(&0u64.to_be_bytes());
    quote_message.extend_from_slice(&0u32.to_be_bytes());
    quote_message.extend_from_slice(&0u32.to_be_bytes());
    quote_message.push(1);
    quote_message.extend_from_slice(&0u64.to_be_bytes());
    quote_message.extend_from_slice(&1u32.to_be_bytes());
    quote_message.extend_from_slice(&0x000bu16.to_be_bytes());
    quote_message.push(1);
    quote_message.push(1);
    quote_message.extend_from_slice(&32u16.to_be_bytes());
    quote_message.extend_from_slice(pcr_digest.as_ref());

    let key = RsaKeyPair::from_pkcs8(ak_pkcs8).expect("test AK PKCS#8");
    let mut signature = vec![0; key.public().modulus_len()];
    key.sign(
        &RSA_PKCS1_SHA256,
        &SystemRandom::new(),
        &quote_message,
        &mut signature,
    )
    .expect("test quote signature");
    let mut quote_signature = Vec::new();
    quote_signature.extend_from_slice(&0x0014u16.to_be_bytes());
    quote_signature.extend_from_slice(&0x000bu16.to_be_bytes());
    quote_signature.extend_from_slice(&(signature.len() as u16).to_be_bytes());
    quote_signature.extend_from_slice(&signature);
    (quote_message, quote_signature, pcrs)
}

fn proof_response(proof: ExporterProof) -> Vec<u8> {
    let proof = proof.to_der();
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {EXPORTER_PROOF_MEDIA_TYPE}\r\nContent-Length: {}\r\n\r\n",
        proof.len()
    )
    .into_bytes()
    .into_iter()
    .chain(proof)
    .collect()
}

fn certificate_with_evidence(
    owner_nonce: &[u8],
    critical: bool,
    wrong_spki: bool,
) -> (ServerConfig, CompositeEvidence) {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("test key");
    let params = CertificateParams::new(vec!["spp-engine".to_owned()]).expect("params");
    let base_certificate = params.self_signed(&key).expect("base certificate");
    let (_, parsed) = x509_parser::prelude::X509Certificate::from_der(base_certificate.der())
        .expect("parse base certificate");
    let mut evidence = CompositeEvidence {
        owner_nonce: owner_nonce.to_vec(),
        tls_spki_der: parsed.public_key().raw.to_vec(),
        amd_report: Vec::new(),
        hcl_report: Vec::new(),
        ak_public_key_pem: TEST_AK_PUBLIC_PEM.as_bytes().to_vec(),
        quote_message: Vec::new(),
        quote_signature: Vec::new(),
        quote_pcrs: Vec::new(),
        amd_ark_pem: Vec::new(),
        amd_ask_pem: Vec::new(),
        amd_vcek_pem: Vec::new(),
        gpu_envelope: b"test GPU envelope".to_vec(),
    };
    if wrong_spki {
        evidence.tls_spki_der[0] ^= 0x01;
    }
    let mut params = CertificateParams::new(vec!["spp-engine".to_owned()]).expect("params");
    let mut extension = CustomExtension::from_oid_content(
        &[
            2,
            25,
            3_708_997_813,
            3_535_365_757,
            2_172_800_616,
            1_077_671_698,
        ],
        evidence.to_der(),
    );
    extension.set_criticality(critical);
    params.custom_extensions.push(extension);
    let certificate = params.self_signed(&key).expect("evidence certificate");
    let config = server_config(
        &[&rustls::version::TLS13],
        CertificateDer::from(certificate.der().to_vec()),
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
    );
    (config, evidence)
}

fn certificate_without_evidence() -> ServerConfig {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("test key");
    let params = CertificateParams::new(vec!["spp-engine".to_owned()]).expect("params");
    let certificate = params.self_signed(&key).expect("certificate");
    server_config(
        &[&rustls::version::TLS13],
        CertificateDer::from(certificate.der().to_vec()),
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
    )
}

enum GatewayResponse {
    None,
    Static(Vec<u8>),
    ValidProof(Box<CompositeEvidence>),
    /// A valid exporter proof whose quote is signed by this PKCS#8 AK.
    ValidProofSignedBy(Box<CompositeEvidence>, Vec<u8>),
}

struct GatewayPlan {
    proof: GatewayResponse,
    application_responses: Vec<Vec<u8>>,
    capture_unanswered_application: bool,
}

#[derive(Default)]
struct GatewayObservation {
    group: Option<rustls::NamedGroup>,
    preface: Vec<u8>,
    exporter_request: Vec<u8>,
    application_requests: Vec<Vec<u8>>,
}

struct Gateway {
    port: u16,
    observed: mpsc::Receiver<GatewayObservation>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Gateway {
    fn finish(mut self) -> GatewayObservation {
        let observation = self.observed.recv_timeout(THREAD_TIMEOUT);
        let joined = join_bounded(&mut self.handle);
        assert!(
            joined.is_ok(),
            "{}",
            joined.expect_err("failed join has detail")
        );
        observation.expect("gateway observation arrives within bound")
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        let _ = join_bounded(&mut self.handle);
    }
}

fn join_bounded(handle: &mut Option<thread::JoinHandle<()>>) -> Result<(), String> {
    let Some(handle_ref) = handle.as_ref() else {
        return Ok(());
    };
    let deadline = std::time::Instant::now() + THREAD_TIMEOUT;
    while !handle_ref.is_finished() && std::time::Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    if !handle_ref.is_finished() {
        handle.take();
        return Err("gateway thread exceeded join bound".to_owned());
    }
    handle
        .take()
        .expect("gateway handle remains owned")
        .join()
        .map_err(|_| "gateway thread panicked".to_owned())
}

fn read_http_request(reader: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut byte = [0_u8; 1];
    while !bytes.ends_with(b"\r\n\r\n") {
        if bytes.len() == MAX_PROOF_RESPONSE_HEADERS {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "request headers exceed fixture cap",
            ));
        }
        reader.read_exact(&mut byte)?;
        bytes.push(byte[0]);
    }
    let header = std::str::from_utf8(&bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "request header UTF-8"))?;
    let content_length = header
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    if content_length > 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "request body exceeds fixture cap",
        ));
    }
    let header_len = bytes.len();
    bytes.resize(header_len + content_length, 0);
    reader.read_exact(&mut bytes[header_len..])?;
    Ok(bytes)
}

fn start_gateway(config: ServerConfig, plan: GatewayPlan) -> Gateway {
    start_gateway_with_writer(config, plan, |stream, response| stream.write_all(response))
}

fn start_gateway_with_writer(
    config: ServerConfig,
    plan: GatewayPlan,
    write_application: impl FnMut(
        &mut StreamOwned<ServerConnection, TcpStream>,
        &[u8],
    ) -> io::Result<()>
    + Send
    + 'static,
) -> Gateway {
    start_gateway_with_proof_writer(
        config,
        plan,
        |stream, response| stream.write_all(response),
        write_application,
    )
}

fn start_gateway_with_proof_writer(
    config: ServerConfig,
    plan: GatewayPlan,
    write_proof: impl FnMut(&mut StreamOwned<ServerConnection, TcpStream>, &[u8]) -> io::Result<()>
    + Send
    + 'static,
    write_application: impl FnMut(
        &mut StreamOwned<ServerConnection, TcpStream>,
        &[u8],
    ) -> io::Result<()>
    + Send
    + 'static,
) -> Gateway {
    start_gateway_with_admission_timeout(config, plan, IO_TIMEOUT, write_proof, write_application)
}

fn start_gateway_with_admission_timeout(
    mut config: ServerConfig,
    plan: GatewayPlan,
    admission_timeout: Duration,
    mut write_proof: impl FnMut(&mut StreamOwned<ServerConnection, TcpStream>, &[u8]) -> io::Result<()>
    + Send
    + 'static,
    mut write_application: impl FnMut(
        &mut StreamOwned<ServerConnection, TcpStream>,
        &[u8],
    ) -> io::Result<()>
    + Send
    + 'static,
) -> Gateway {
    // No session tickets: a client that rejects at once never reads them, and on
    // Windows its close then resets the connection before the gateway reads the
    // proof request it already sent.
    config.send_tls13_tickets = 0;
    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let port = listener.local_addr().expect("listener address").port();
    listener.set_nonblocking(true).expect("nonblocking accept");
    let (observed_sender, observed_receiver) = mpsc::channel();
    let handle = thread::spawn(move || {
        let accept_deadline = std::time::Instant::now() + IO_TIMEOUT;
        let mut socket = loop {
            match listener.accept() {
                Ok((socket, _)) => break socket,
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock
                        && std::time::Instant::now() < accept_deadline =>
                {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("bounded gateway accept failed: {error}"),
            }
        };
        socket
            .set_nonblocking(false)
            .expect("make accepted gateway connection blocking");
        socket
            .set_read_timeout(Some(IO_TIMEOUT))
            .expect("read timeout");
        socket
            .set_write_timeout(Some(IO_TIMEOUT))
            .expect("write timeout");
        let mut observation = GatewayObservation::default();
        observation.preface.resize(b"SPPRAT1\0".len() + 32, 0);
        if socket.read_exact(&mut observation.preface).is_err() {
            observed_sender.send(observation).expect("observation send");
            return;
        }
        let mut stream = StreamOwned::new(
            ServerConnection::new(Arc::new(config)).expect("server connection"),
            socket,
        );
        while stream.conn.is_handshaking() {
            if stream.conn.complete_io(&mut stream.sock).is_err() {
                observed_sender.send(observation).expect("observation send");
                return;
            }
        }
        observation.group = stream
            .conn
            .negotiated_key_exchange_group()
            .map(|group| group.name());
        stream
            .sock
            .set_read_timeout(Some(admission_timeout))
            .expect("admission timeout");
        observation.exporter_request = match read_http_request(&mut stream) {
            Ok(request) => request,
            Err(_) => {
                observed_sender.send(observation).expect("observation send");
                return;
            }
        };
        assert_eq!(observation.exporter_request, exact_exporter_request());
        let response = match plan.proof {
            GatewayResponse::None => None,
            GatewayResponse::Static(response) => Some(response),
            GatewayResponse::ValidProof(_) | GatewayResponse::ValidProofSignedBy(..) => {
                let (evidence, ak) = match plan.proof {
                    GatewayResponse::ValidProof(evidence) => (evidence, None),
                    GatewayResponse::ValidProofSignedBy(evidence, ak) => (evidence, Some(ak)),
                    _ => unreachable!(),
                };
                let mut exporter = [0; EXPORTER_BYTES];
                stream
                    .conn
                    .export_keying_material(
                        &mut exporter,
                        EXPORTER_LABEL,
                        Some(&exporter_context(
                            &evidence.owner_nonce,
                            &evidence.tls_spki_der,
                        )),
                    )
                    .expect("server exporter");
                let binding = exporter_binding(
                    &evidence.owner_nonce,
                    &evidence.tls_spki_der,
                    &exporter,
                    &evidence.gpu_envelope,
                );
                let (quote_message, quote_signature, quote_pcrs) = match ak {
                    None => test_quote(&binding),
                    Some(ak) => test_quote_signed_by(&binding, &ak),
                };
                Some(proof_response(ExporterProof {
                    owner_nonce: evidence.owner_nonce,
                    tls_spki_der: evidence.tls_spki_der,
                    tls_exporter: exporter.to_vec(),
                    quote_message,
                    quote_signature,
                    quote_pcrs,
                }))
            }
        };
        if let Some(response) = response {
            write_proof(&mut stream, &response).expect("proof response");
        }
        stream
            .sock
            .set_read_timeout(Some(IO_TIMEOUT))
            .expect("application timeout");
        for response in plan.application_responses {
            let request = read_http_request(&mut stream).expect("bounded application request");
            observation.application_requests.push(request);
            write_application(&mut stream, &response).expect("application response");
        }
        if plan.capture_unanswered_application {
            let mut first = [0u8; 1];
            if stream.read(&mut first).is_ok_and(|n| n > 0) {
                // Even a partial request is application traffic on a channel
                // whose appraisal may have rejected it.
                let mut reader = io::Cursor::new(first).chain(&mut stream);
                observation
                    .application_requests
                    .push(read_http_request(&mut reader).unwrap_or_else(|_| first.to_vec()));
            }
        }
        observed_sender.send(observation).expect("observation send");
    });
    Gateway {
        port,
        observed: observed_receiver,
        handle: Some(handle),
    }
}

#[test]
fn proof_exchange_precedes_slow_appraisal_without_admitting_rejected_channels() {
    struct SlowVerifier {
        proof_sent: std::sync::Mutex<mpsc::Receiver<()>>,
        reject: bool,
    }
    impl CompositeVerifier for SlowVerifier {
        fn verify(
            &self,
            _: CpuBundle<'_>,
            _: CompositeVerificationInput<'_>,
        ) -> Result<CompositeVerdict, CompositeVerificationError> {
            self.proof_sent
                .lock()
                .unwrap()
                .recv_timeout(IO_TIMEOUT)
                .map_err(|_| CompositeVerificationError {
                    reason_code: "proof_not_sent_before_appraisal",
                })?;
            // Cross the gateway's short admission deadline while its proof
            // waits in the socket. Its post-proof application timeout is longer.
            thread::sleep(Duration::from_millis(400));
            if self.reject {
                Err(CompositeVerificationError {
                    reason_code: "composite_appraisal_failed",
                })
            } else {
                Ok(test_verdict())
            }
        }
    }

    for reject in [false, true] {
        let (config, evidence) = certificate_with_evidence(&[7; 32], true, false);
        let (proof_sent, proof_received) = mpsc::channel();
        let gateway = start_gateway_with_admission_timeout(
            config,
            GatewayPlan {
                proof: GatewayResponse::ValidProof(Box::new(evidence)),
                application_responses: if reject {
                    vec![]
                } else {
                    vec![static_response(200, b"synthetic result")]
                },
                capture_unanswered_application: true,
            },
            Duration::from_millis(200),
            move |stream, response| {
                stream.write_all(response)?;
                stream.flush()?;
                proof_sent.send(()).expect("proof sent signal");
                Ok(())
            },
            |stream, response| stream.write_all(response),
        );
        let verifier = SlowVerifier {
            proof_sent: std::sync::Mutex::new(proof_received),
            reject,
        };
        let result = establish(gateway.port, &verifier);
        if reject {
            assert_eq!(rejected(result).reason_code, "composite_appraisal_failed");
        } else {
            let mut channel = result.expect("proof survives slow appraisal");
            let response = send_json_request(
                &mut channel,
                "spp-engine",
                "/v1/chat/completions",
                Some("synthetic-credential"),
                b"{\"synthetic\":true}",
                false,
            )
            .expect("application request after admission");
            assert_eq!(response.body, b"synthetic result");
        }
        let observation = gateway.finish();
        assert_eq!(observation.exporter_request, exact_exporter_request());
        if reject {
            assert!(
                observation.application_requests.is_empty(),
                "no application bytes on a rejected channel"
            );
        } else {
            assert_eq!(observation.application_requests.len(), 1);
            let request = std::str::from_utf8(&observation.application_requests[0]).unwrap();
            assert!(request.starts_with("POST /v1/chat/completions HTTP/1.1\r\n"));
            assert!(request.contains("Authorization: Bearer synthetic-credential\r\n"));
            assert!(request.ends_with("{\"synthetic\":true}"));
        }
    }
}

fn endpoint(port: u16) -> RatlsEndpoint {
    RatlsEndpoint::new("127.0.0.1", port)
}

#[cfg(not(feature = "test-hooks"))]
use solstone_core_spp_ratls::establish_attested_channel;

#[cfg(feature = "test-hooks")]
#[allow(clippy::too_many_arguments)]
fn establish_attested_channel(
    endpoint: &RatlsEndpoint,
    nonce: &[u8],
    root: &Path,
    now: SystemTime,
    roots: Option<&Path>,
    policy: Option<&solstone_core_spp_attest::Policy>,
    quote: Option<&dyn solstone_core_spp_attest::QuoteVerifier>,
    verifier: &dyn CompositeVerifier,
    timeout: Duration,
    epoch: u64,
) -> Result<AttestedChannel, RatlsChannelError> {
    solstone_core_spp_ratls::establish_local_test_channel_with_clock(
        endpoint,
        nonce,
        root,
        now,
        roots,
        policy,
        quote,
        verifier,
        timeout,
        epoch,
        &solstone_core_spp_ratls::SystemAdmissionClock,
    )
}

fn establish(
    port: u16,
    verifier: &dyn CompositeVerifier,
) -> Result<AttestedChannel, RatlsChannelError> {
    establish_attested_channel(
        &endpoint(port),
        &[7; 32],
        Path::new("."),
        SystemTime::UNIX_EPOCH,
        None,
        None,
        None,
        verifier,
        Duration::from_secs(2),
        4,
    )
}

fn exact_preface() -> Vec<u8> {
    b"SPPRAT1\0".iter().copied().chain([7_u8; 32]).collect()
}

fn exact_exporter_request() -> &'static [u8] {
    b"GET /._sol/spp/exporter-proof HTTP/1.1\r\nHost: spp-engine\r\nContent-Length: 0\r\n\r\n"
}

fn assert_preface(observation: &GatewayObservation) {
    assert_eq!(observation.preface, exact_preface());
}

fn static_response(status: u16, body: &[u8]) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes()
    .into_iter()
    .chain(body.iter().copied())
    .collect()
}

fn rejected(result: Result<AttestedChannel, RatlsChannelError>) -> RatlsChannelError {
    match result {
        Err(error) => error,
        Ok(_) => panic!("test gateway unexpectedly established a channel"),
    }
}

fn certificate_with_distinct_evidence(owner_nonce: &[u8]) -> (ServerConfig, CompositeEvidence) {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("test key");
    let params = CertificateParams::new(vec!["spp-engine".to_owned()]).expect("params");
    let base_certificate = params.self_signed(&key).expect("base certificate");
    let (_, parsed) = x509_parser::prelude::X509Certificate::from_der(base_certificate.der())
        .expect("parse base certificate");
    let evidence = CompositeEvidence {
        owner_nonce: owner_nonce.to_vec(),
        tls_spki_der: parsed.public_key().raw.to_vec(),
        amd_report: b"distinct-amd-report".to_vec(),
        hcl_report: b"distinct-hcl-report".to_vec(),
        ak_public_key_pem: TEST_AK_PUBLIC_PEM.as_bytes().to_vec(),
        quote_message: b"distinct-quote-message".to_vec(),
        quote_signature: b"distinct-quote-signature".to_vec(),
        quote_pcrs: b"distinct-quote-pcrs".to_vec(),
        amd_ark_pem: b"distinct-amd-ark".to_vec(),
        amd_ask_pem: b"distinct-amd-ask".to_vec(),
        amd_vcek_pem: b"distinct-amd-vcek".to_vec(),
        gpu_envelope: b"test GPU envelope".to_vec(),
    };
    let mut params = CertificateParams::new(vec!["spp-engine".to_owned()]).expect("params");
    let mut extension = CustomExtension::from_oid_content(
        &[
            2,
            25,
            3_708_997_813,
            3_535_365_757,
            2_172_800_616,
            1_077_671_698,
        ],
        evidence.to_der(),
    );
    extension.set_criticality(true);
    params.custom_extensions.push(extension);
    let certificate = params.self_signed(&key).expect("evidence certificate");
    let config = server_config(
        &[&rustls::version::TLS13],
        CertificateDer::from(certificate.der().to_vec()),
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
    );
    (config, evidence)
}

struct TempTestDir(std::path::PathBuf);
impl TempTestDir {
    fn new(suffix: &str) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "spp-ratls-qual-{suffix}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp test dir");
        Self(path)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempTestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn tls_client_rejects_a_tls12_only_gateway() {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("test key");
    let certificate = CertificateParams::new(vec!["spp-engine".to_owned()])
        .expect("params")
        .self_signed(&key)
        .expect("cert");
    let config = ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::aws_lc_rs::default_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS12])
    .expect("TLS 1.2 provider")
    .with_no_client_auth()
    .with_single_cert(
        vec![CertificateDer::from(certificate.der().to_vec())],
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
    )
    .expect("TLS 1.2 server config");
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::None,
            application_responses: vec![],
            capture_unanswered_application: false,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "gateway_unreachable"
    );
    let observation = gateway.finish();
    assert_preface(&observation);
    assert!(observation.exporter_request.is_empty());
}

#[test]
fn certificate_rejection_allows_only_the_bodyless_proof_request_and_closes() {
    let (config, _) = certificate_with_evidence(&[7; 32], true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::None,
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    let error = rejected(establish(gateway.port, &RejectingCompositeVerifier));
    assert_eq!(error.reason_code, "composite_appraisal_failed");
    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn exporter_mismatch_rejects_after_a_verified_certificate() {
    let (config, evidence) = certificate_with_evidence(&[7; 32], true, false);
    assert_eq!(
        COMPOSITE_EVIDENCE_OID,
        "2.25.3708997813.3535365757.2172800616.1077671698"
    );
    let proof = ExporterProof {
        owner_nonce: vec![7; 32],
        tls_spki_der: evidence.tls_spki_der.clone(),
        tls_exporter: vec![0; EXPORTER_BYTES],
        quote_message: Vec::new(),
        quote_signature: Vec::new(),
        quote_pcrs: Vec::new(),
    }
    .to_der();
    let response = format!("HTTP/1.1 200 OK\r\nContent-Type: {EXPORTER_PROOF_MEDIA_TYPE}\r\nContent-Length: {}\r\n\r\n", proof.len()).into_bytes().into_iter().chain(proof).collect();
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::Static(response),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "exporter_mismatch"
    );
    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn proof_headers_cannot_overshoot_the_cap() {
    let (config, _) = certificate_with_evidence(&[7; 32], true, false);
    let prefix = b"HTTP/1.1 200 OK\r\nX: ";
    let suffix = b"\r\nContent-Length: 0\r\n\r\n";
    let padding_len = MAX_PROOF_RESPONSE_HEADERS + 1 - prefix.len() - (suffix.len() - 4);
    let response = prefix
        .iter()
        .copied()
        .chain(std::iter::repeat_n(b'a', padding_len))
        .chain(suffix.iter().copied())
        .collect::<Vec<_>>();
    assert_eq!(
        response
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("response marker"),
        MAX_PROOF_RESPONSE_HEADERS + 1
    );
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::Static(response),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "proof_http_framing"
    );
    let observation = gateway.finish();
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn proof_body_length_cannot_exceed_the_cap() {
    let (config, _) = certificate_with_evidence(&[7; 32], true, false);
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
        MAX_PROOF_RESPONSE_BYTES + 1
    )
    .into_bytes();
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::Static(response),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "proof_http_framing"
    );
    let observation = gateway.finish();
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn proof_headers_require_crlf_framing() {
    let (config, _) = certificate_with_evidence(&[7; 32], true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::Static(b"HTTP/1.1 200 OK\nContent-Length: 0\r\n\r\n".to_vec()),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "proof_http_framing"
    );
    let observation = gateway.finish();
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn non_200_exporter_proof_is_rejected() {
    let (config, _) = certificate_with_evidence(&[7; 32], true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::Static(static_response(503, b"unavailable")),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "proof_http_status"
    );
    let observation = gateway.finish();
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn exporter_proof_with_wrong_content_type_is_rejected() {
    let (config, _) = certificate_with_evidence(&[7; 32], true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::Static(
                b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nContent-Type: private\r\n\r\n".to_vec(),
            ),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "proof_http_content_type"
    );
    let observation = gateway.finish();
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn exporter_proof_with_trailing_tls_plaintext_is_rejected() {
    let (config, _) = certificate_with_evidence(&[7; 32], true, false);
    // The bounded body read ends before the final plaintext byte, so this
    // exercises the channel's trailing check rather than header-read surplus.
    let length = MAX_PROOF_RESPONSE_HEADERS;
    let mut response = format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n").into_bytes();
    response.extend(std::iter::repeat_n(b'x', length + 1));
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::Static(response),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    assert_eq!(
        rejected(establish(gateway.port, &AcceptingCompositeVerifier)).reason_code,
        "proof_http_trailing"
    );
    let observation = gateway.finish();
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn exact_spprat1_preface_nonce_and_exporter_request_establish_channel() {
    let (config, evidence) = certificate_with_evidence(&[7; 32], true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::ValidProof(Box::new(evidence)),
            application_responses: vec![],
            capture_unanswered_application: false,
        },
    );
    let channel = establish(gateway.port, &AcceptingCompositeVerifier).expect("attested channel");
    assert_eq!(channel.verified.verdict, test_verdict());
    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
}

#[cfg(feature = "full-tests")]
fn probe_with_encrypted_record(complete: bool) {
    let (config, evidence) = certificate_with_evidence(&[7; 32], true, false);
    let (release_sender, release_receiver) = mpsc::channel();
    let gateway = start_gateway_with_writer(
        config,
        GatewayPlan {
            proof: GatewayResponse::ValidProof(Box::new(evidence)),
            application_responses: vec![static_response(200, b"")],
            capture_unanswered_application: false,
        },
        move |stream, response| {
            stream.sock.set_nodelay(true)?;
            stream.conn.writer().write_all(response)?;
            let mut encrypted = Vec::new();
            while stream.conn.wants_write() {
                stream.conn.write_tls(&mut encrypted)?;
            }
            assert_eq!(encrypted[0], 23, "application-data TLS record");
            let record_length = 5 + usize::from(u16::from_be_bytes([encrypted[3], encrypted[4]]));
            assert_eq!(encrypted.len(), record_length, "one encrypted record");
            if complete {
                stream.sock.write_all(&encrypted)?;
            } else {
                let prefix_end = 32.min(record_length - 1);
                assert!(prefix_end > 25 && prefix_end < record_length);
                stream.sock.write_all(&encrypted[..5])?;
                for byte in &encrypted[5..prefix_end] {
                    thread::sleep(Duration::from_millis(40));
                    stream.sock.write_all(std::slice::from_ref(byte))?;
                }
            }
            let _ = release_receiver.recv_timeout(THREAD_TIMEOUT);
            Ok(())
        },
    );
    let mut channel =
        establish(gateway.port, &AcceptingCompositeVerifier).expect("attested channel");
    let started = std::time::Instant::now();
    let result = solstone_core_spp_ratls::send_admission_probe(
        &mut channel,
        "spp-engine",
        None,
        Duration::from_millis(200),
    );
    let elapsed = started.elapsed();
    eprintln!("complete={complete} result={result:?} elapsed={elapsed:?}");
    if complete {
        assert_eq!(result, Ok(()));
    } else {
        assert_eq!(result, Err("local_endpoint_unreachable"));
        assert!(
            elapsed < Duration::from_millis(600),
            "total deadline overrun: {elapsed:?}"
        );
    }
    release_sender
        .send(())
        .expect("release peer after measuring caller");
    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert_eq!(
        observation.application_requests,
        vec![b"GET /solstone-admission HTTP/1.1\r\nHost: spp-engine\r\n\r\n".to_vec()]
    );
}

#[cfg(feature = "full-tests")]
#[test]
fn admission_probe_incomplete_encrypted_record_obeys_total_deadline() {
    probe_with_encrypted_record(false);
}

#[cfg(feature = "full-tests")]
#[test]
fn admission_probe_complete_encrypted_record_is_admitted() {
    probe_with_encrypted_record(true);
}

/// A clock the gateway moves between its own writes.
struct MovedClock(std::sync::Mutex<std::time::Instant>);

impl MovedClock {
    fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }
}

impl solstone_core_spp_ratls::AdmissionClock for MovedClock {
    fn now_system(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH
    }
    fn now_monotonic(&self) -> std::time::Instant {
        *self.0.lock().unwrap()
    }
}

const ALLOWANCE: Duration = Duration::from_secs(120);

/// Runs one establishment against a gateway that seals its proof response in
/// one TLS record and moves the clock before each 64-byte piece of it. With
/// `finishes`, the rest follows the last piece; without, the gateway goes
/// silent and reports whether the caller left first.
///
/// The clock starts a whole allowance behind this device's, so a deadline left
/// on an admitted channel has already passed.
fn proof_in_pieces(
    steps: &'static [Duration],
    finishes: bool,
) -> (
    Result<AttestedChannel, RatlsChannelError>,
    mpsc::Receiver<bool>,
    Gateway,
) {
    #[cfg(not(feature = "test-hooks"))]
    use solstone_core_spp_ratls::establish_attested_channel_with_clock as establish_with_clock;
    #[cfg(feature = "test-hooks")]
    use solstone_core_spp_ratls::establish_local_test_channel_with_clock as establish_with_clock;

    let clock = Arc::new(MovedClock(std::sync::Mutex::new(
        std::time::Instant::now() - ALLOWANCE,
    )));
    let gateway_clock = clock.clone();
    let (left, caller_left) = mpsc::channel();
    let (config, evidence) = certificate_with_evidence(&[7; 32], true, false);
    let gateway = start_gateway_with_proof_writer(
        config,
        GatewayPlan {
            proof: GatewayResponse::ValidProof(Box::new(evidence)),
            application_responses: if finishes {
                vec![static_response(200, b"synthetic result")]
            } else {
                vec![]
            },
            capture_unanswered_application: false,
        },
        move |stream, response| {
            stream.conn.writer().write_all(response)?;
            let mut record = Vec::new();
            while stream.conn.wants_write() {
                stream.conn.write_tls(&mut record)?;
            }
            let mut pieces = record.chunks(64);
            for (step, piece) in steps.iter().zip(&mut pieces) {
                gateway_clock.advance(*step);
                if stream.sock.write_all(piece).is_err() {
                    break;
                }
            }
            if finishes {
                return pieces.try_for_each(|piece| stream.sock.write_all(piece));
            }
            assert!(
                pieces.next().is_some(),
                "the proof response stays unfinished"
            );
            let gone = match stream.sock.read(&mut [0; 64]) {
                Ok(count) => count == 0,
                Err(error) => !matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ),
            };
            left.send(gone).expect("caller outcome");
            Ok(())
        },
        |stream, response| stream.write_all(response),
    );
    let result = establish_with_clock(
        &endpoint(gateway.port),
        &[7; 32],
        Path::new("."),
        SystemTime::UNIX_EPOCH,
        None,
        None,
        None,
        &AcceptingCompositeVerifier,
        ALLOWANCE,
        4,
        &*clock,
    );
    (result, caller_left, gateway)
}

#[test]
fn proof_waits_share_the_establishment_allowance() {
    const SLOW_PIECES: &[Duration] = &[Duration::from_secs(30); 5];
    const SILENCE_NEAR_THE_END: &[Duration] = &[Duration::from_millis(119_800)];
    for steps in [SLOW_PIECES, SILENCE_NEAR_THE_END] {
        let (result, caller_left, gateway) = proof_in_pieces(steps, false);
        assert_eq!(rejected(result).reason_code, "proof_http_timeout");
        assert_eq!(caller_left.recv_timeout(THREAD_TIMEOUT), Ok(true));
        drop(gateway.finish());
    }
}

#[test]
fn an_establishment_inside_the_allowance_leaves_no_limit_on_later_requests() {
    const NEARLY_SPENT: &[Duration] = &[
        Duration::from_secs(50),
        Duration::from_secs(50),
        Duration::from_secs(19),
    ];
    let (result, _, gateway) = proof_in_pieces(NEARLY_SPENT, true);
    let mut channel = result.expect("119 of 120 seconds is inside the allowance");
    assert_eq!(channel.sock.read_timeout().unwrap(), None);
    assert_eq!(channel.sock.write_timeout().unwrap(), None);
    let response = send_json_request(
        &mut channel,
        "spp-engine",
        "/v1/chat/completions",
        None,
        b"{}",
        false,
    )
    .expect("a request past the establishment deadline");
    assert_eq!(response.body, b"synthetic result");
    assert_eq!(gateway.finish().application_requests.len(), 1);
}

#[test]
fn held_bound_not_listening_socket_is_unreachable_without_port_race() {
    let socket =
        Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP)).expect("refusal socket");
    socket
        .bind(&SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0).into())
        .expect("bind refusal socket without listen");
    socket
        .set_nonblocking(true)
        .expect("refusal socket can be inspected without blocking");
    let accept_error = socket
        .accept()
        .expect_err("bound-only refusal fixture must not be listening");
    assert_ne!(
        accept_error.kind(),
        io::ErrorKind::WouldBlock,
        "a listening nonblocking fixture would wait for a connection"
    );
    let port = socket
        .local_addr()
        .expect("refusal address")
        .as_socket()
        .expect("IP address")
        .port();
    assert_eq!(
        rejected(establish(port, &AcceptingCompositeVerifier)).reason_code,
        "gateway_unreachable"
    );
}

#[test]
fn certificate_evidence_nonce_spki_criticality_and_presence_are_enforced() {
    for (config, expected) in [
        (
            certificate_with_evidence(&[8; 32], true, false).0,
            "nonce_mismatch",
        ),
        (
            certificate_with_evidence(&[7; 32], true, true).0,
            "spki_mismatch",
        ),
        (
            certificate_with_evidence(&[7; 32], false, false).0,
            "certificate_extension_not_critical",
        ),
        (
            certificate_without_evidence(),
            "certificate_extension_missing",
        ),
    ] {
        let gateway = start_gateway(
            config,
            GatewayPlan {
                proof: GatewayResponse::None,
                application_responses: vec![],
                capture_unanswered_application: false,
            },
        );
        let error = rejected(establish(gateway.port, &AcceptingCompositeVerifier));
        assert_eq!(error.reason_code, expected);
        let observation = gateway.finish();
        assert_preface(&observation);
        assert!(observation.exporter_request.is_empty());
    }
}

#[test]
fn live_post_attestation_json_request_has_exact_framing_with_and_without_authorization() {
    let body = br#"{"model":"fixture","messages":[]}"#;
    for (credential, expected_group) in [
        (None, rustls::NamedGroup::X25519MLKEM768),
        (Some("fixture-token"), rustls::NamedGroup::X25519MLKEM768),
        (Some("fixture-token"), rustls::NamedGroup::X25519),
    ] {
        let (mut config, evidence) = certificate_with_evidence(&[7; 32], true, false);
        if expected_group == rustls::NamedGroup::X25519 {
            let mut provider = rustls::crypto::aws_lc_rs::default_provider();
            provider.kx_groups = vec![rustls::crypto::aws_lc_rs::kx_group::X25519];
            config = ServerConfig::builder_with_provider(Arc::new(provider))
                .with_protocol_versions(&[&rustls::version::TLS13])
                .expect("fixture protocol")
                .with_no_client_auth()
                .with_cert_resolver(config.cert_resolver);
        }
        let response_body = br#"{"ok":true}"#;
        let gateway = start_gateway(
            config,
            GatewayPlan {
                proof: GatewayResponse::ValidProof(Box::new(evidence)),
                application_responses: vec![static_response(200, response_body)],
                capture_unanswered_application: false,
            },
        );
        let mut channel =
            establish(gateway.port, &AcceptingCompositeVerifier).expect("attested channel");
        let response = send_json_request(
            &mut channel,
            "spp-engine",
            "/v1/chat/completions",
            credential,
            body,
            false,
        )
        .expect("application response");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, response_body);
        let observation = gateway.finish();
        assert_preface(&observation);
        assert_eq!(observation.exporter_request, exact_exporter_request());
        assert_eq!(observation.group, Some(expected_group));
        let authorization = credential
            .map(|token| format!("Authorization: Bearer {token}\r\n"))
            .unwrap_or_default();
        let expected = format!(
            "POST /v1/chat/completions HTTP/1.1\r\nHost: spp-engine\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{authorization}\r\n{}",
            body.len(),
            std::str::from_utf8(body).expect("fixture JSON")
        );
        assert_eq!(
            observation.application_requests,
            vec![expected.into_bytes()]
        );
    }
}

#[test]
fn missing_evidence_teardown_precedes_failure_recording() {
    let gateway = start_gateway(
        certificate_without_evidence(),
        GatewayPlan {
            proof: GatewayResponse::None,
            application_responses: vec![],
            capture_unanswered_application: false,
        },
    );
    let error = rejected(establish(gateway.port, &AcceptingCompositeVerifier));
    assert_ne!(error.reason_code, "gateway_unreachable");
    assert_eq!(
        classify_channel_failure(error.reason_code),
        AttestationFailureKind::Failed
    );
    let observation = gateway.finish();
    assert_preface(&observation);
    assert!(observation.exporter_request.is_empty());
    let store = AttestationStateStore::new();
    store.record_attestation_failed(
        classify_channel_failure(error.reason_code),
        error.reason_code,
    );
    let state = store.get_attestation_state();
    assert!(state.session.is_none());
    assert_eq!(
        state.failure.expect("failure").reason_code,
        "certificate_extension_missing"
    );
}

#[test]
fn qualification_record_mode_persists_distinct_evidence_and_computes_fingerprint_without_content() {
    let nonce = [7u8; 32];
    let (config, evidence) = certificate_with_distinct_evidence(&nonce);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::ValidProof(Box::new(evidence)),
            application_responses: vec![],
            capture_unanswered_application: false,
        },
    );
    let temp_dir = TempTestDir::new("record-mode");
    let policy = qualification_policy(PcrMode::Record, BTreeSet::new());
    let request = QualificationRequest {
        host: "127.0.0.1".into(),
        port: gateway.port,
        policy: policy.clone(),
        output_dir: temp_dir.path().to_path_buf(),
        model: None,
        credential: None,
        content: false,
        owner_nonce: nonce,
        now: SystemTime::UNIX_EPOCH,
        socket_timeout: Duration::from_secs(2),
    };
    let success = run_qualification(&request, Path::new("unused"), &AcceptingCompositeVerifier)
        .expect("qualification success");

    let nonce_hex = std::fs::read_to_string(temp_dir.path().join("nonce.hex")).expect("nonce.hex");
    assert_eq!(
        nonce_hex,
        nonce.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
    assert_eq!(
        std::fs::read(temp_dir.path().join("akpub.pem")).expect("akpub"),
        success.evidence.ak_public_key_pem
    );
    assert_eq!(
        std::fs::read(temp_dir.path().join("quote.msg")).expect("quote.msg"),
        success.evidence.quote_message
    );
    assert_eq!(
        std::fs::read(temp_dir.path().join("quote.sig")).expect("quote.sig"),
        success.evidence.quote_signature
    );
    assert_eq!(
        std::fs::read(temp_dir.path().join("quote.pcrs")).expect("quote.pcrs"),
        success.evidence.quote_pcrs
    );
    assert_eq!(
        std::fs::read(temp_dir.path().join("hcl_report.bin")).expect("hcl_report"),
        success.evidence.hcl_report
    );

    assert_eq!(success.evidence.quote_message, b"distinct-quote-message");
    assert_eq!(
        success.evidence.quote_signature,
        b"distinct-quote-signature"
    );
    assert_eq!(success.evidence.quote_pcrs, b"distinct-quote-pcrs");
    assert_eq!(success.evidence.hcl_report, b"distinct-hcl-report");

    let expected_pcr_sha256 =
        check_pcr_fingerprint(&success.evidence.quote_pcrs, &policy).expect("fingerprint");
    assert_eq!(success.pcr_sha256, Some(expected_pcr_sha256));

    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn qualification_pin_mode_mismatch_rejects_before_application_and_leaves_output_clean() {
    let nonce = [7u8; 32];
    let (config, evidence) = certificate_with_evidence(&nonce, true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::ValidProof(Box::new(evidence)),
            application_responses: vec![],
            capture_unanswered_application: true,
        },
    );
    let temp_dir = TempTestDir::new("pin-mismatch");
    let mut pins = BTreeSet::new();
    pins.insert("0".repeat(64));
    let policy = qualification_policy(PcrMode::Pin, pins);
    let request = QualificationRequest {
        host: "127.0.0.1".into(),
        port: gateway.port,
        policy,
        output_dir: temp_dir.path().to_path_buf(),
        model: Some("probe-model".into()),
        credential: Some("probe-credential".into()),
        content: true,
        owner_nonce: nonce,
        now: SystemTime::UNIX_EPOCH,
        socket_timeout: Duration::from_secs(2),
    };
    let error = run_qualification(&request, Path::new("unused"), &AcceptingCompositeVerifier)
        .expect_err("pin mismatch rejected");
    assert!(error.to_string().contains("pcr_pin_mismatch"));
    assert_eq!(error.reason_code, "pcr_pin_mismatch");

    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());

    for filename in [
        "nonce.hex",
        "akpub.pem",
        "quote.msg",
        "quote.sig",
        "quote.pcrs",
        "hcl_report.bin",
    ] {
        assert!(!temp_dir.path().join(filename).exists());
    }
}

#[test]
fn qualification_unreachable_gateway_returns_error_and_leaves_output_clean() {
    let socket =
        Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP)).expect("refusal socket");
    socket
        .bind(&SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0).into())
        .expect("bind refusal socket without listen");
    socket
        .set_nonblocking(true)
        .expect("refusal socket can be inspected without blocking");
    let port = socket
        .local_addr()
        .expect("refusal address")
        .as_socket()
        .expect("IP address")
        .port();

    let temp_dir = TempTestDir::new("unreachable");
    let policy = qualification_policy(PcrMode::Record, BTreeSet::new());
    let request = QualificationRequest {
        host: "127.0.0.1".into(),
        port,
        policy,
        output_dir: temp_dir.path().to_path_buf(),
        model: None,
        credential: None,
        content: false,
        owner_nonce: [7u8; 32],
        now: SystemTime::UNIX_EPOCH,
        socket_timeout: Duration::from_secs(2),
    };
    let error = run_qualification(&request, Path::new("unused"), &AcceptingCompositeVerifier)
        .expect_err("unreachable gateway");
    assert!(error.to_string().contains("gateway_unreachable"));
    assert_eq!(error.reason_code, "gateway_unreachable");

    for filename in [
        "nonce.hex",
        "akpub.pem",
        "quote.msg",
        "quote.sig",
        "quote.pcrs",
        "hcl_report.bin",
    ] {
        assert!(!temp_dir.path().join(filename).exists());
    }
}

#[test]
fn qualification_success_with_no_content_sends_no_application_requests() {
    let nonce = [7u8; 32];
    let (config, evidence) = certificate_with_evidence(&nonce, true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::ValidProof(Box::new(evidence)),
            application_responses: vec![],
            capture_unanswered_application: false,
        },
    );
    let temp_dir = TempTestDir::new("no-content");
    let policy = qualification_policy(PcrMode::Record, BTreeSet::new());
    let request = QualificationRequest {
        host: "127.0.0.1".into(),
        port: gateway.port,
        policy,
        output_dir: temp_dir.path().to_path_buf(),
        model: None,
        credential: None,
        content: false,
        owner_nonce: nonce,
        now: SystemTime::UNIX_EPOCH,
        socket_timeout: Duration::from_secs(2),
    };
    run_qualification(&request, Path::new("unused"), &AcceptingCompositeVerifier)
        .expect("qualification success");

    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert!(observation.application_requests.is_empty());
}

#[test]
fn qualification_success_with_content_sends_chat_and_multipart_transcription_requests() {
    let nonce = [7u8; 32];
    let (config, evidence) = certificate_with_evidence(&nonce, true, false);
    let gateway = start_gateway(
        config,
        GatewayPlan {
            proof: GatewayResponse::ValidProof(Box::new(evidence)),
            application_responses: vec![
                static_response(200, br#"{"choices":[]}"#),
                static_response(200, br#"{"text":"hello"}"#),
            ],
            capture_unanswered_application: false,
        },
    );
    let temp_dir = TempTestDir::new("with-content");
    let policy = qualification_policy(PcrMode::Record, BTreeSet::new());
    let request = QualificationRequest {
        host: "127.0.0.1".into(),
        port: gateway.port,
        policy,
        output_dir: temp_dir.path().to_path_buf(),
        model: Some("probe-model".into()),
        credential: Some("probe-credential".into()),
        content: true,
        owner_nonce: nonce,
        now: SystemTime::UNIX_EPOCH,
        socket_timeout: Duration::from_secs(2),
    };
    run_qualification(&request, Path::new("unused"), &AcceptingCompositeVerifier)
        .expect("qualification success");

    let port = gateway.port;
    let observation = gateway.finish();
    assert_preface(&observation);
    assert_eq!(observation.exporter_request, exact_exporter_request());
    assert_eq!(observation.application_requests.len(), 2);

    let chat_request =
        std::str::from_utf8(&observation.application_requests[0]).expect("chat UTF-8");
    assert!(chat_request.starts_with("POST /v1/chat/completions HTTP/1.1\r\n"));
    assert!(chat_request.contains("Content-Type: application/json\r\n"));
    assert!(chat_request.contains(&format!("Host: 127.0.0.1:{port}\r\n")));
    assert!(chat_request.contains("Authorization: Bearer probe-credential\r\n"));
    assert!(
        chat_request.contains("\"model\":\"probe-model\"")
            || chat_request.contains("\"model\": \"probe-model\"")
    );
    assert!(chat_request.contains("qualification"));

    let stt_request = &observation.application_requests[1];
    let stt_header =
        std::str::from_utf8(stt_request.split(|b| *b == b'\r').next().unwrap_or(&[])).unwrap_or("");
    assert_eq!(stt_header, "POST /v1/audio/transcriptions HTTP/1.1");
    let stt_str = String::from_utf8_lossy(stt_request);
    assert!(
        stt_str.contains("Content-Type: multipart/form-data; boundary=solstone-confidential-stt-")
    );
    assert!(stt_str.contains(&format!("Host: 127.0.0.1:{port}\r\n")));
    assert!(stt_str.contains("Authorization: Bearer probe-credential\r\n"));
    assert!(stt_str.contains("filename=\"audio.wav\""));
    assert!(stt_str.contains("name=\"response_format\"\r\n\r\nverbose_json\r\n"));
    assert!(stt_str.contains("name=\"timestamp_granularities[]=word\"\r\n\r\nword\r\n"));
}

// --- status-proof extension and admission, through the real TLS client ---------

struct RecordingCompositeVerifier {
    status: solstone_core_spp_attest::nvgpu::GpuStatusAuthorization,
    seen: std::sync::Mutex<Option<Option<Vec<u8>>>>,
}

impl RecordingCompositeVerifier {
    fn new(status: solstone_core_spp_attest::nvgpu::GpuStatusAuthorization) -> Self {
        Self {
            status,
            seen: std::sync::Mutex::new(None),
        }
    }

    fn seen(&self) -> Option<Option<Vec<u8>>> {
        self.seen.lock().unwrap().clone()
    }
}

impl CompositeVerifier for RecordingCompositeVerifier {
    fn verify(
        &self,
        _: CpuBundle<'_>,
        input: CompositeVerificationInput<'_>,
    ) -> Result<CompositeVerdict, CompositeVerificationError> {
        *self.seen.lock().unwrap() = Some(input.status_proofs.map(<[u8]>::to_vec));
        let mut verdict = test_verdict();
        verdict.gpu.status = self.status;
        Ok(verdict)
    }
}

struct FixedClock(SystemTime, std::time::Instant);

impl solstone_core_spp_ratls::AdmissionClock for FixedClock {
    fn now_system(&self) -> SystemTime {
        self.0
    }
    fn now_monotonic(&self) -> std::time::Instant {
        self.1
    }
}

/// Successive readings, last one repeated.
struct SteppingClock(std::sync::Mutex<Vec<SystemTime>>, std::time::Instant);

impl solstone_core_spp_ratls::AdmissionClock for SteppingClock {
    fn now_system(&self) -> SystemTime {
        let mut times = self.0.lock().unwrap();
        if times.len() > 1 {
            times.remove(0)
        } else {
            times[0]
        }
    }
    fn now_monotonic(&self) -> std::time::Instant {
        self.1
    }
}

fn exchange_fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/spp_attest/status-proofs")
            .join(name),
    )
    .expect("status-proof fixture")
}

fn pem_contents(pem: &[u8]) -> Vec<u8> {
    parse_x509_pem(pem).expect("PEM").1.contents
}

fn python_evidence() -> CompositeEvidence {
    let der = exchange_fixture("exchange/certificate.der");
    let (_, certificate) = x509_parser::prelude::X509Certificate::from_der(&der).expect("cert");
    let extension = certificate
        .extensions()
        .iter()
        .find(|extension| extension.oid.to_id_string() == COMPOSITE_EVIDENCE_OID)
        .expect("composite extension");
    CompositeEvidence::from_der(extension.value).expect("composite evidence")
}

/// Serves an independently generated certificate with its own key and AK.
fn python_gateway(
    certificate: &str,
    plan_proof: bool,
    application_responses: Vec<Vec<u8>>,
) -> Gateway {
    let config = server_config(
        &[&rustls::version::TLS13],
        CertificateDer::from(exchange_fixture(&format!("exchange/{certificate}"))),
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pem_contents(&exchange_fixture(
            "exchange/tls-key.pem",
        )))),
    );
    let proof = if plan_proof {
        GatewayResponse::ValidProofSignedBy(
            Box::new(python_evidence()),
            pem_contents(&exchange_fixture("exchange/ak-key.pem")),
        )
    } else {
        GatewayResponse::None
    };
    start_gateway(
        config,
        GatewayPlan {
            proof,
            application_responses,
            capture_unanswered_application: true,
        },
    )
}

fn establish_python(
    port: u16,
    verifier: &dyn CompositeVerifier,
    clock: &dyn solstone_core_spp_ratls::AdmissionClock,
) -> Result<AttestedChannel, RatlsChannelError> {
    #[cfg(not(feature = "test-hooks"))]
    use solstone_core_spp_ratls::establish_attested_channel_with_clock as establish_with_clock;
    #[cfg(feature = "test-hooks")]
    use solstone_core_spp_ratls::establish_local_test_channel_with_clock as establish_with_clock;
    establish_with_clock(
        &endpoint(port),
        &python_evidence().owner_nonce,
        Path::new("."),
        SystemTime::UNIX_EPOCH,
        None,
        None,
        None,
        verifier,
        Duration::from_secs(2),
        4,
        clock,
    )
}

const T0: u64 = 1_790_996_648;

fn at(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
}

fn offline_until(deadline: u64) -> solstone_core_spp_attest::nvgpu::GpuStatusAuthorization {
    solstone_core_spp_attest::nvgpu::GpuStatusAuthorization::OfflineSignedAge {
        verified_at: at(T0),
        deadline: at(deadline),
    }
}

#[test]
fn independent_certificate_carries_the_exact_proof_bundle_to_composite_verification() {
    let gateway = python_gateway("certificate.der", true, vec![]);
    let verifier = RecordingCompositeVerifier::new(
        solstone_core_spp_attest::nvgpu::GpuStatusAuthorization::OnlineNonce,
    );
    let channel = establish_python(
        gateway.port,
        &verifier,
        &FixedClock(at(T0), std::time::Instant::now()),
    )
    .expect("channel");
    assert_eq!(
        verifier.seen(),
        Some(Some(exchange_fixture("nvidia/bundle.der")))
    );
    assert_eq!(
        channel.admission.status,
        solstone_core_spp_ratls::ChannelStatus::OnlineNonce
    );
    drop(channel);
    let observation = gateway.finish();
    assert_eq!(observation.exporter_request, exact_exporter_request());
}

#[test]
fn a_certificate_without_proofs_reaches_composite_verification_with_none() {
    let gateway = python_gateway("certificate-without-proofs.der", true, vec![]);
    let verifier = RecordingCompositeVerifier::new(
        solstone_core_spp_attest::nvgpu::GpuStatusAuthorization::OnlineNonce,
    );
    establish_python(
        gateway.port,
        &verifier,
        &FixedClock(at(T0), std::time::Instant::now()),
    )
    .expect("channel");
    assert_eq!(verifier.seen(), Some(None));
    drop(gateway.finish());
}

#[test]
fn critical_or_malformed_proof_extensions_refuse_before_composite_verification() {
    for certificate in [
        "certificate-proofs-critical.der",
        "certificate-proofs-version-2.der",
        "certificate-proofs-trailing.der",
    ] {
        let gateway = python_gateway(certificate, false, vec![]);
        let verifier = RecordingCompositeVerifier::new(offline_until(T0 + 3_600));
        let error = rejected(establish_python(
            gateway.port,
            &verifier,
            &FixedClock(at(T0), std::time::Instant::now()),
        ));
        assert_eq!(
            error.reason_code, "certificate_status_proofs_invalid",
            "{certificate}"
        );
        assert_eq!(verifier.seen(), None, "{certificate}");
        let observation = gateway.finish();
        assert!(observation.exporter_request.is_empty(), "{certificate}");
    }
}

fn rcgen_gateway(extensions: Vec<CustomExtension>) -> Gateway {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("test key");
    let mut params = CertificateParams::new(vec!["spp-engine".to_owned()]).expect("params");
    params.custom_extensions = extensions;
    let certificate = params.self_signed(&key).expect("certificate");
    start_gateway(
        server_config(
            &[&rustls::version::TLS13],
            CertificateDer::from(certificate.der().to_vec()),
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
        ),
        GatewayPlan {
            proof: GatewayResponse::None,
            application_responses: vec![],
            capture_unanswered_application: false,
        },
    )
}

#[test]
fn duplicate_extensions_and_oversized_certificates_refuse_before_composite_verification() {
    let composite = || {
        let mut extension = CustomExtension::from_oid_content(
            &[
                2,
                25,
                3_708_997_813,
                3_535_365_757,
                2_172_800_616,
                1_077_671_698,
            ],
            b"evidence".to_vec(),
        );
        extension.set_criticality(true);
        extension
    };
    let proofs = || {
        CustomExtension::from_oid_content(
            &solstone_core_spp_ratls::ratls::contract::STATUS_PROOFS_OID_ARCS,
            exchange_fixture("nvidia/bundle.der"),
        )
    };
    let oversized = {
        let mut extension = CustomExtension::from_oid_content(
            &[
                2,
                25,
                3_708_997_813,
                3_535_365_757,
                2_172_800_616,
                1_077_671_698,
            ],
            vec![0; solstone_core_spp_ratls::ratls::contract::MAX_CERTIFICATE_BYTES],
        );
        extension.set_criticality(true);
        extension
    };
    for (label, extensions, expected) in [
        (
            "duplicate proofs",
            vec![composite(), proofs(), proofs()],
            &["certificate_extension_duplicated", "certificate_invalid"][..],
        ),
        (
            "duplicate composite",
            vec![composite(), composite(), proofs()],
            &["certificate_extension_duplicated", "certificate_invalid"][..],
        ),
        ("oversized", vec![oversized], &["certificate_too_large"][..]),
    ] {
        let gateway = rcgen_gateway(extensions);
        let verifier = RecordingCompositeVerifier::new(offline_until(T0 + 3_600));
        let error = rejected(establish_python(
            gateway.port,
            &verifier,
            &FixedClock(at(T0), std::time::Instant::now()),
        ));
        assert!(
            expected.contains(&error.reason_code),
            "{label}: {}",
            error.reason_code
        );
        assert_eq!(verifier.seen(), None, "{label}");
        drop(gateway.finish());
    }
}

#[test]
fn admission_needs_130_seconds_of_status_left_after_the_exporter_proof() {
    let deadline = T0 + 1_000;
    for (admitted_at, admits) in [(deadline - 130, true), (deadline - 129, false)] {
        let gateway = python_gateway("certificate.der", true, vec![]);
        let verifier = RecordingCompositeVerifier::new(offline_until(deadline));
        let monotonic = std::time::Instant::now();
        let result = establish_python(
            gateway.port,
            &verifier,
            &FixedClock(at(admitted_at), monotonic),
        );
        let observation_needs_proof = true;
        match (result, admits) {
            (Ok(channel), true) => {
                assert_eq!(
                    channel.admission,
                    solstone_core_spp_ratls::ChannelAdmission {
                        at_system: at(admitted_at),
                        at_monotonic: monotonic,
                        status: solstone_core_spp_ratls::ChannelStatus::OfflineUntil(at(deadline)),
                    }
                );
            }
            (Err(error), false) => {
                assert_eq!(error.reason_code, "status_deadline_insufficient");
            }
            (result, _) => panic!("{admitted_at}: unexpected {}", result.is_ok()),
        }
        // The deadline is judged only after the exporter proof was requested
        // and verified.
        let observation = gateway.finish();
        assert_eq!(
            observation.exporter_request.is_empty(),
            !observation_needs_proof
        );
    }
}

#[test]
fn time_spent_in_the_exporter_exchange_counts_against_the_status() {
    // Verified with 150 s left; the exporter round trip took 21 s on this
    // device's clock, which leaves 129 s at admission.
    let gateway = python_gateway("certificate.der", true, vec![]);
    let verifier = RecordingCompositeVerifier::new(offline_until(T0 + 150));
    let clock = SteppingClock(
        std::sync::Mutex::new(vec![at(T0 + 21)]),
        std::time::Instant::now(),
    );
    let error = rejected(establish_python(gateway.port, &verifier, &clock));
    assert_eq!(error.reason_code, "status_deadline_insufficient");
    drop(gateway.finish());
}

#[test]
fn qualification_starts_no_request_past_the_offline_admission_window() {
    let evidence = python_evidence();
    let gateway = python_gateway(
        "certificate.der",
        true,
        vec![static_response(200, br#"{"choices":[]}"#)],
    );
    let temp_dir = TempTestDir::new("status-window");
    let request = QualificationRequest {
        host: "127.0.0.1".into(),
        port: gateway.port,
        policy: qualification_policy(PcrMode::Record, BTreeSet::new()),
        output_dir: temp_dir.path().to_path_buf(),
        model: Some("probe-model".into()),
        credential: Some("probe-credential".into()),
        content: true,
        owner_nonce: evidence.owner_nonce.clone().try_into().expect("nonce"),
        now: at(T0),
        socket_timeout: Duration::from_secs(2),
    };
    // Admitted at T0 with 200 s of status: the chat request starts at +60 s,
    // the transcription would start at +121 s, past the 120 s window.
    let clock = SteppingClock(
        std::sync::Mutex::new(vec![at(T0), at(T0 + 60), at(T0 + 121)]),
        std::time::Instant::now(),
    );
    let verifier = RecordingCompositeVerifier::new(offline_until(T0 + 200));
    let error = solstone_core_spp_ratls::qualification::run_qualification_with_clock(
        &request,
        Path::new("unused"),
        &verifier,
        &clock,
    )
    .expect_err("the second request is refused");
    assert_eq!(error.reason_code, "status_deadline_passed");
    let observation = gateway.finish();
    assert_eq!(observation.application_requests.len(), 1);
    assert!(
        String::from_utf8_lossy(&observation.application_requests[0])
            .starts_with("POST /v1/chat/completions ")
    );
}

// --- synthetic full exchange through the actual nvattest helper ---------------
//
// Operator-run: the helper is a separately built native artifact, so these
// are ignored unless a real installation is named.
//
// Unix: name an installed helper and point every NVIDIA endpoint at one
// loopback trap, which the helper inherits:
//
//   SOLSTONE_SPP_TEST_NVATTEST_DIR=<installed nvattest> \
//   NVAT_OCSP_BASE_URL=http://127.0.0.1:47811/ NVAT_RIM_SERVICE_BASE_URL=http://127.0.0.1:47811/ \
//   NVAT_NRAS_BASE_URL=http://127.0.0.1:47811/ cargo test -p solstone-core-spp-ratls \
//     --test attested_channels -- --ignored --test-threads 1 real_helper
//
// Windows: the helper is app-local, so name a privately signed payload root
// and the public key that signed its inventory. The production launch clears
// the helper's environment, so no trap URL can reach it; the harness counts
// the helper's outbound connection attempts with Windows Filtering Platform
// audit events instead, per test, with the online control as its instrument
// check:
//
//   SOLSTONE_SPP_TEST_NVATTEST_DIR=<payload root> SOLSTONE_SPP_TEST_PAYLOAD_PIN=<minisign .pub>
//   cargo test -p solstone-core-spp-ratls --features nvattest-directory \
//     --test attested_channels -- --ignored --test-threads 1 --exact <one real_helper test>
//
// The gateway is synthetic and cannot reproduce an AMD-signed CPU leg, so the
// composite verifier substitutes a fixed CPU appraisal for a test-only pin and
// then runs the production GPU half: profile selection, the bounded proofs,
// the helper on this device's (fixed) clock, the claim parser and admission.
// It is evidence of client compatibility, not a qualified successor image.

#[cfg(feature = "nvattest-directory")]
const REAL_HELPER_PIN: &str = "5ec0aaaa5ec0aaaa5ec0aaaa5ec0aaaa5ec0aaaa5ec0aaaa5ec0aaaa5ec0aaaa";
// One hour after the captured NVIDIA responses were signed.
#[cfg(feature = "nvattest-directory")]
const REAL_PROOFS_VERIFIED_AT: u64 = 1_790_996_649;
#[cfg(feature = "nvattest-directory")]
const REAL_PROOFS_DEADLINE: u64 = 1_790_993_048 + 86_400;

#[cfg(feature = "nvattest-directory")]
struct SyntheticCpuRealGpu {
    nvattest_dir: std::path::PathBuf,
    profiles: solstone_core_spp_attest::nvgpu::GpuProfiles,
    now: SystemTime,
    /// Hands the helper a nonce the GPU evidence does not carry, as if a CPU
    /// leg had accepted an engine whose GPU evidence was made for another owner.
    gpu_nonce: Option<[u8; 32]>,
}

#[cfg(feature = "nvattest-directory")]
impl CompositeVerifier for SyntheticCpuRealGpu {
    fn verify(
        &self,
        _: CpuBundle<'_>,
        input: CompositeVerificationInput<'_>,
    ) -> Result<CompositeVerdict, CompositeVerificationError> {
        let mut cpu = test_verdict().cpu;
        cpu.pcr_sha256 = REAL_HELPER_PIN.to_owned();
        let input = CompositeVerificationInput {
            owner_nonce: self
                .gpu_nonce
                .as_ref()
                .map_or(input.owner_nonce, |nonce| nonce),
            ..input
        };
        solstone_core_spp_ratls::verify_gpu_after_cpu(
            cpu,
            &input,
            &solstone_core_spp_attest::NvattestGpuAppraiser,
            &self.profiles,
            &self.nvattest_dir,
            self.now,
        )
    }
}

#[cfg(feature = "nvattest-directory")]
fn real_helper_dir() -> std::path::PathBuf {
    let dir = std::env::var_os("SOLSTONE_SPP_TEST_NVATTEST_DIR")
        .map(std::path::PathBuf::from)
        .expect("SOLSTONE_SPP_TEST_NVATTEST_DIR names an installed nvattest helper");
    #[cfg(windows)]
    {
        let pin = std::env::var_os("SOLSTONE_SPP_TEST_PAYLOAD_PIN")
            .expect("SOLSTONE_SPP_TEST_PAYLOAD_PIN names the payload's fixture signing key");
        solstone_core_spp_attest::nvgpu::install_test_fixture_pin(Path::new(&pin))
            .expect("fixture payload pin");
    }
    dir
}

#[cfg(feature = "nvattest-directory")]
fn real_helper(mode: solstone_core_spp_attest::nvgpu::StatusMode, now: u64) -> SyntheticCpuRealGpu {
    SyntheticCpuRealGpu {
        nvattest_dir: real_helper_dir(),
        profiles: real_helper_profiles(mode),
        now: at(now),
        gpu_nonce: None,
    }
}

#[cfg(feature = "nvattest-directory")]
fn real_helper_profiles(
    mode: solstone_core_spp_attest::nvgpu::StatusMode,
) -> solstone_core_spp_attest::nvgpu::GpuProfiles {
    use solstone_core_spp_attest::nvgpu::{GpuProfile, GpuProfiles, ManifestSet};
    // Test-only coexistence: an online fixture profile beside the profile
    // whose status mode this test selects.
    GpuProfiles::from_profiles(vec![
        GpuProfile::new(
            "11".repeat(32),
            ManifestSet::QUALIFIED_595_71_05,
            solstone_core_spp_attest::nvgpu::StatusMode::OnlineNonce,
        ),
        GpuProfile::new(REAL_HELPER_PIN, ManifestSet::QUALIFIED_595_71_05, mode),
    ])
}

/// Counts every connection the helper might attempt to the NVIDIA, RIM or
/// NRAS endpoints. The operator points all three at one loopback port
/// (`NVAT_OCSP_BASE_URL`, `NVAT_RIM_SERVICE_BASE_URL`, `NVAT_NRAS_BASE_URL`);
/// the helper inherits that environment.
#[cfg(all(unix, feature = "nvattest-directory"))]
struct EndpointTrap {
    attempts: Arc<std::sync::atomic::AtomicUsize>,
}

#[cfg(all(unix, feature = "nvattest-directory"))]
fn endpoint_trap() -> &'static EndpointTrap {
    static TRAP: std::sync::OnceLock<EndpointTrap> = std::sync::OnceLock::new();
    TRAP.get_or_init(bind_endpoint_trap)
}

#[cfg(all(unix, feature = "nvattest-directory"))]
fn bind_endpoint_trap() -> EndpointTrap {
    let urls = [
        "NVAT_OCSP_BASE_URL",
        "NVAT_RIM_SERVICE_BASE_URL",
        "NVAT_NRAS_BASE_URL",
    ]
    .map(|name| std::env::var(name).unwrap_or_else(|_| panic!("{name} names the trap")));
    assert!(
        urls.iter().all(|url| url == &urls[0]),
        "one trap for all three"
    );
    let authority = urls[0]
        .strip_prefix("http://127.0.0.1:")
        .and_then(|rest| rest.split('/').next())
        .expect("trap is a loopback http URL");
    let listener = TcpListener::bind(format!("127.0.0.1:{authority}")).expect("trap listener");
    let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = attempts.clone();
    thread::spawn(move || {
        for connection in listener.incoming() {
            counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            drop(connection);
        }
    });
    EndpointTrap { attempts }
}

/// The helper's endpoint attempts so far, where this process can count them.
/// On Windows the harness counts them outside the process.
#[cfg(feature = "nvattest-directory")]
fn helper_contacts() -> Option<usize> {
    #[cfg(unix)]
    {
        Some(
            endpoint_trap()
                .attempts
                .load(std::sync::atomic::Ordering::SeqCst),
        )
    }
    #[cfg(not(unix))]
    {
        None
    }
}

#[cfg(feature = "nvattest-directory")]
fn assert_no_helper_contact(before: Option<usize>) {
    assert_eq!(
        helper_contacts(),
        before,
        "the helper contacted an endpoint"
    );
}

#[cfg(feature = "nvattest-directory")]
#[test]
#[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
fn real_helper_offline_exchange_admits_with_signed_age_and_contacts_no_one() {
    let before = helper_contacts();
    let gateway = python_gateway("certificate.der", true, vec![]);
    let verifier = real_helper(
        solstone_core_spp_attest::nvgpu::StatusMode::OfflineSignedAge,
        REAL_PROOFS_VERIFIED_AT,
    );
    let channel = establish_python(
        gateway.port,
        &verifier,
        &FixedClock(at(REAL_PROOFS_VERIFIED_AT), std::time::Instant::now()),
    )
    .expect("offline exchange admits");
    assert_eq!(
        channel.verified.verdict.gpu.status,
        solstone_core_spp_attest::nvgpu::GpuStatusAuthorization::OfflineSignedAge {
            verified_at: at(REAL_PROOFS_VERIFIED_AT),
            deadline: at(REAL_PROOFS_DEADLINE),
        }
    );
    assert_eq!(channel.verified.verdict.gpu.driver_version, "595.71.05");
    assert_eq!(
        channel.admission.status,
        solstone_core_spp_ratls::ChannelStatus::OfflineUntil(at(REAL_PROOFS_DEADLINE))
    );
    drop(channel);
    drop(gateway.finish());
    assert_no_helper_contact(before);
}

#[cfg(feature = "nvattest-directory")]
#[test]
#[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
fn real_helper_offline_refusals_contact_no_one() {
    use solstone_core_spp_attest::nvgpu::StatusMode;
    let before = helper_contacts();
    let cases: [(&str, &str, StatusMode, u64, u64, &str); 5] = [
        // No proofs: stops before the helper is launched.
        (
            "missing proofs",
            "certificate-without-proofs.der",
            StatusMode::OfflineSignedAge,
            REAL_PROOFS_VERIFIED_AT,
            REAL_PROOFS_VERIFIED_AT,
            "gpu_status_proofs_missing",
        ),
        // Expired on this device's clock: the helper refuses, with no fallback.
        (
            "expired",
            "certificate.der",
            StatusMode::OfflineSignedAge,
            REAL_PROOFS_DEADLINE,
            REAL_PROOFS_DEADLINE,
            "gpu_appraisal_failed",
        ),
        // Signed more than 60 s in this device's future.
        (
            "future",
            "certificate.der",
            StatusMode::OfflineSignedAge,
            1_790_993_049 - 61,
            1_790_993_049 - 61,
            "gpu_appraisal_failed",
        ),
        // Valid when appraised, but too little left by admission.
        (
            "headroom",
            "certificate.der",
            StatusMode::OfflineSignedAge,
            REAL_PROOFS_DEADLINE - 200,
            REAL_PROOFS_DEADLINE - 129,
            "status_deadline_insufficient",
        ),
        // A pin with no profile at all.
        (
            "unknown pin",
            "certificate.der",
            StatusMode::OfflineSignedAge,
            REAL_PROOFS_VERIFIED_AT,
            REAL_PROOFS_VERIFIED_AT,
            "gpu_status_profile_missing",
        ),
    ];
    for (label, certificate, mode, appraised_at, admitted_at, reason) in cases {
        let gateway = python_gateway(certificate, true, vec![]);
        let mut verifier = real_helper(mode, appraised_at);
        if label == "unknown pin" {
            verifier.profiles = solstone_core_spp_attest::nvgpu::GpuProfiles::production();
        }
        let error = rejected(establish_python(
            gateway.port,
            &verifier,
            &FixedClock(at(admitted_at), std::time::Instant::now()),
        ));
        assert_eq!(error.reason_code, reason, "{label}");
        drop(gateway.finish());
    }
    assert_no_helper_contact(before);
}

/// The python certificate's composite extension, re-issued on a fresh key:
/// the evidence then binds an SPKI the presented certificate does not have.
#[cfg(feature = "nvattest-directory")]
fn python_evidence_on_a_fresh_key() -> ServerConfig {
    let der = exchange_fixture("exchange/certificate.der");
    let (_, certificate) = x509_parser::prelude::X509Certificate::from_der(&der).expect("cert");
    let mut extensions = Vec::new();
    for extension in certificate.extensions() {
        let oid = extension.oid.to_id_string();
        if oid == COMPOSITE_EVIDENCE_OID
            || oid
                == solstone_core_spp_ratls::ratls::contract::STATUS_PROOFS_OID_ARCS
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(".")
        {
            let arcs: Vec<u64> = oid.split('.').map(|arc| arc.parse().unwrap()).collect();
            let mut copy = CustomExtension::from_oid_content(&arcs, extension.value.to_vec());
            copy.set_criticality(extension.critical);
            extensions.push(copy);
        }
    }
    assert_eq!(extensions.len(), 2, "evidence and proofs re-issued");
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).expect("test key");
    let mut params = CertificateParams::new(vec!["spp-engine".to_owned()]).expect("params");
    params.custom_extensions = extensions;
    let reissued = params.self_signed(&key).expect("certificate");
    server_config(
        &[&rustls::version::TLS13],
        CertificateDer::from(reissued.der().to_vec()),
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
    )
}

/// An exporter proof for the python evidence whose exporter value is not this
/// session's: the certificate and the real helper both admit first.
#[cfg(feature = "nvattest-directory")]
fn python_wrong_exporter_response() -> Vec<u8> {
    let evidence = python_evidence();
    let proof = ExporterProof {
        owner_nonce: evidence.owner_nonce.clone(),
        tls_spki_der: evidence.tls_spki_der.clone(),
        tls_exporter: vec![0; EXPORTER_BYTES],
        quote_message: Vec::new(),
        quote_signature: Vec::new(),
        quote_pcrs: Vec::new(),
    }
    .to_der();
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {EXPORTER_PROOF_MEDIA_TYPE}\r\nContent-Length: {}\r\n\r\n",
        proof.len()
    )
    .into_bytes()
    .into_iter()
    .chain(proof)
    .collect()
}

#[cfg(feature = "nvattest-directory")]
#[test]
#[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
fn real_helper_composite_refusals_send_no_application_content() {
    use solstone_core_spp_attest::nvgpu::StatusMode;
    let before = helper_contacts();
    let owner_nonce = python_evidence().owner_nonce;
    let mut wrong_owner_nonce = owner_nonce.clone();
    wrong_owner_nonce[0] ^= 1;
    let python_config = |certificate: &str| {
        server_config(
            &[&rustls::version::TLS13],
            CertificateDer::from(exchange_fixture(&format!("exchange/{certificate}"))),
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pem_contents(&exchange_fixture(
                "exchange/tls-key.pem",
            )))),
        )
    };
    let wrong_gpu_nonce = {
        let mut verifier = real_helper(StatusMode::OfflineSignedAge, REAL_PROOFS_VERIFIED_AT);
        let mut nonce = [0; 32];
        nonce.copy_from_slice(&wrong_owner_nonce);
        verifier.gpu_nonce = Some(nonce);
        verifier
    };
    let offline = real_helper(StatusMode::OfflineSignedAge, REAL_PROOFS_VERIFIED_AT);
    let expired = real_helper(StatusMode::OfflineSignedAge, REAL_PROOFS_DEADLINE);
    type Case<'a> = (
        &'a str,
        ServerConfig,
        GatewayResponse,
        &'a [u8],
        &'a SyntheticCpuRealGpu,
        u64,
        &'a str,
    );
    let cases: [Case<'_>; 6] = [
        // The helper itself refuses GPU evidence made for another nonce.
        (
            "gpu nonce",
            python_config("certificate.der"),
            GatewayResponse::None,
            &owner_nonce,
            &wrong_gpu_nonce,
            REAL_PROOFS_VERIFIED_AT,
            "gpu_nonce_mismatch",
        ),
        // The certificate's evidence is for another owner nonce.
        (
            "owner nonce",
            python_config("certificate.der"),
            GatewayResponse::None,
            &wrong_owner_nonce,
            &offline,
            REAL_PROOFS_VERIFIED_AT,
            "nonce_mismatch",
        ),
        // The evidence binds an SPKI the presented certificate lacks.
        (
            "spki",
            python_evidence_on_a_fresh_key(),
            GatewayResponse::None,
            &owner_nonce,
            &offline,
            REAL_PROOFS_VERIFIED_AT,
            "spki_mismatch",
        ),
        // The certificate and helper admit; the exporter proof is not this session's.
        (
            "exporter",
            python_config("certificate.der"),
            GatewayResponse::Static(python_wrong_exporter_response()),
            &owner_nonce,
            &offline,
            REAL_PROOFS_VERIFIED_AT,
            "exporter_mismatch",
        ),
        // Expired status on this device's clock.
        (
            "status expired",
            python_config("certificate.der"),
            GatewayResponse::None,
            &owner_nonce,
            &expired,
            REAL_PROOFS_DEADLINE,
            "gpu_appraisal_failed",
        ),
        // Appraised in time, too little status left at admission.
        (
            "status headroom",
            python_config("certificate.der"),
            GatewayResponse::ValidProofSignedBy(
                Box::new(python_evidence()),
                pem_contents(&exchange_fixture("exchange/ak-key.pem")),
            ),
            &owner_nonce,
            &real_helper(StatusMode::OfflineSignedAge, REAL_PROOFS_DEADLINE - 200),
            REAL_PROOFS_DEADLINE - 129,
            "status_deadline_insufficient",
        ),
    ];
    for (label, config, proof, nonce, verifier, admitted_at, reason) in cases {
        let gateway = start_gateway(
            config,
            GatewayPlan {
                proof,
                application_responses: vec![],
                capture_unanswered_application: true,
            },
        );
        #[cfg(not(feature = "test-hooks"))]
        use solstone_core_spp_ratls::establish_attested_channel_with_clock as establish_with_clock;
        #[cfg(feature = "test-hooks")]
        use solstone_core_spp_ratls::establish_local_test_channel_with_clock as establish_with_clock;
        let error = rejected(establish_with_clock(
            &endpoint(gateway.port),
            nonce,
            Path::new("."),
            SystemTime::UNIX_EPOCH,
            None,
            None,
            None,
            verifier,
            Duration::from_secs(2),
            4,
            &FixedClock(at(admitted_at), std::time::Instant::now()),
        ));
        assert_eq!(error.reason_code, reason, "{label}");
        let observation = gateway.finish();
        assert!(
            observation.application_requests.is_empty(),
            "{label}: application content reached the gateway"
        );
    }
    assert_no_helper_contact(before);
}

#[cfg(feature = "nvattest-directory")]
#[test]
#[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
fn real_helper_trap_control_counts_the_online_path() {
    // The instrument check: the same helper under an online profile asks the
    // OCSP endpoint, so a zero above is a measurement, not silence. On Unix
    // the trap counts it; on Windows the harness does.
    let before = helper_contacts();
    let gateway = python_gateway("certificate.der", true, vec![]);
    let verifier = real_helper(
        solstone_core_spp_attest::nvgpu::StatusMode::OnlineNonce,
        REAL_PROOFS_VERIFIED_AT,
    );
    let error = rejected(establish_python(
        gateway.port,
        &verifier,
        &FixedClock(at(REAL_PROOFS_VERIFIED_AT), std::time::Instant::now()),
    ));
    assert_eq!(error.reason_code, "gpu_appraisal_failed");
    drop(gateway.finish());
    if let (Some(before), Some(after)) = (before, helper_contacts()) {
        assert!(after > before);
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn fixture_seam_refuses_every_non_loopback_endpoint_before_resolution() {
    for host in [
        "processing.solstone.app",
        "localhost",
        "192.0.2.1",
        "::ffff:192.0.2.1",
    ] {
        let error = rejected(establish_attested_channel(
            &RatlsEndpoint::new(host, 443),
            &[7; 32],
            Path::new("."),
            SystemTime::UNIX_EPOCH,
            None,
            None,
            None,
            &AcceptingCompositeVerifier,
            IO_TIMEOUT,
            0,
        ));
        assert_eq!(error.reason_code, "test_endpoint_not_loopback");
    }
}

// --- the app-local Windows payload, through the production locator ----------
//
// Operator-run with the real-helper variables above, plus
// SOLSTONE_SPP_TEST_NVATTEST_FIXTURES naming the offline appraisal fixtures
// (`offline/gpu-evidence.json`, `offline/rims`, `offline/bundle.der`). Each
// mutation of the named payload is restored before the next case.

#[cfg(all(windows, feature = "nvattest-directory"))]
mod windows_payload {
    use super::*;
    use solstone_core_spp_attest::error::GpuAppraisalReason;
    use solstone_core_spp_attest::nvgpu::{
        NvattestVerdict, StatusExpectation, appraise::run_nvattest_for_tests,
        build_nvattest_offline_attest_command, classify_nvattest_result, parse_nvattest_stdout,
    };
    use std::path::PathBuf;

    const OFFLINE_NONCE: &str = "a892c0c66c8a5abf562b00223099061ae2c789673515554ccee5ea276a377ef1";

    fn fixtures() -> PathBuf {
        PathBuf::from(
            std::env::var_os("SOLSTONE_SPP_TEST_NVATTEST_FIXTURES")
                .expect("SOLSTONE_SPP_TEST_NVATTEST_FIXTURES names the offline fixtures"),
        )
    }

    fn nonce() -> [u8; 32] {
        let mut nonce = [0; 32];
        for (index, byte) in nonce.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&OFFLINE_NONCE[index * 2..index * 2 + 2], 16).unwrap();
        }
        nonce
    }

    /// One offline appraisal through the production locator and launch.
    fn appraise(root: &Path, evidence: &Path) -> Result<Output, GpuAppraisalReason> {
        let fixtures = fixtures();
        let command = build_nvattest_offline_attest_command(
            root,
            evidence,
            &nonce(),
            &fixtures.join("offline").join("rims"),
            &fixtures.join("offline").join("bundle.der"),
            REAL_PROOFS_VERIFIED_AT as i64,
        )?;
        run_nvattest_for_tests(command, Duration::from_secs(60))
    }

    use std::process::Output;

    fn classify(output: &Output) -> NvattestVerdict {
        let stdout = String::from_utf8(output.stdout.clone()).expect("UTF-8 helper output");
        let parsed = parse_nvattest_stdout(&stdout).expect("helper JSON");
        classify_nvattest_result(
            output.status.code().unwrap_or(-1),
            &parsed,
            &nonce(),
            StatusExpectation::OfflineSignedAge {
                verification_time_unix: REAL_PROOFS_VERIFIED_AT as i64,
            },
        )
    }

    fn evidence() -> PathBuf {
        fixtures().join("offline").join("gpu-evidence.json")
    }

    fn assert_admits(root: &Path) {
        let output = appraise(root, &evidence()).expect("the helper runs");
        assert!(
            matches!(classify(&output), NvattestVerdict::Accepted(_)),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
    }

    /// Runs `body` with `path` changed, restoring the original bytes after.
    fn with_changed(path: &Path, change: impl FnOnce(&Path), body: impl FnOnce()) {
        let original = std::fs::read(path).expect("payload member");
        change(path);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
        if std::fs::read(path).ok().as_deref() != Some(original.as_slice()) {
            std::fs::write(path, &original).expect("restore");
        }
        if let Err(panic) = result {
            std::panic::resume_unwind(panic);
        }
    }

    fn icacls(path: &Path, args: &[&str]) {
        let status = std::process::Command::new("icacls")
            .arg(path)
            .args(args)
            .status()
            .expect("icacls");
        assert!(status.success(), "icacls {args:?}");
    }

    #[test]
    #[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
    fn real_helper_windows_payload_refuses_missing_changed_and_denied_members() {
        let root = real_helper_dir();
        assert_admits(&root);
        for member in [
            "lib/solstone-nvattest/nvattest.exe",
            "share/ca/ca-bundle.pem",
            "lib/solstone-nvattest/msvcp140.dll",
            "lib/solstone-nvattest/vcruntime140.dll",
            #[cfg(not(target_arch = "aarch64"))]
            "lib/solstone-nvattest/vcruntime140_1.dll",
        ] {
            let path = root.join(member);
            with_changed(
                &path,
                |path| std::fs::remove_file(path).unwrap(),
                || assert!(appraise(&root, &evidence()).is_err(), "missing {member}"),
            );
            with_changed(
                &path,
                |path| {
                    let mut bytes = std::fs::read(path).unwrap();
                    let last = bytes.len() - 1;
                    bytes[last] ^= 1;
                    std::fs::write(path, bytes).unwrap();
                },
                || {
                    assert_eq!(
                        appraise(&root, &evidence()).unwrap_err(),
                        GpuAppraisalReason::NvattestIntegrityFailed,
                        "changed {member}"
                    )
                },
            );
        }
        // An owner who cannot read the pinned CA cannot appraise with it.
        let ca = root.join("share/ca/ca-bundle.pem");
        let user = std::env::var("USERNAME").expect("USERNAME");
        icacls(&ca, &["/deny", &format!("{user}:(R)")]);
        let denied = std::panic::catch_unwind(|| appraise(&root, &evidence()));
        icacls(&ca, &["/remove:d", &user]);
        assert!(denied.expect("no panic").is_err(), "denied CA");
        // A DLL planted beside the helper is outside the signed inventory.
        let planted = root.join("bin/version.dll");
        std::fs::write(&planted, b"planted").unwrap();
        let result = appraise(&root, &evidence());
        std::fs::remove_file(&planted).unwrap();
        assert_eq!(
            result.unwrap_err(),
            GpuAppraisalReason::NvattestIntegrityFailed
        );
        assert_admits(&root);
    }

    #[test]
    #[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
    fn real_helper_windows_paths_refuse_unc_and_beyond_max_path() {
        let root = real_helper_dir();
        let canonical = std::fs::canonicalize(&root).unwrap();
        let text = canonical
            .to_str()
            .unwrap()
            .trim_start_matches(r"\\?\")
            .to_owned();
        let drive = &text[..1];
        let rest = &text[3..];
        for unc in [
            format!(r"\\localhost\{drive}$\{rest}"),
            format!(r"\\?\UNC\localhost\{drive}$\{rest}"),
        ] {
            assert!(
                appraise(Path::new(&unc), &evidence()).is_err(),
                "UNC root {unc}"
            );
        }
        // A root whose helper path exceeds MAX_PATH in UTF-16 units refuses
        // before anything is verified or launched.
        let scratch = TempTestDir::new("win-payload");
        let mut long = scratch.path().to_path_buf();
        while long.to_str().unwrap().encode_utf16().count() < 300 {
            long.push("长路径段");
        }
        std::fs::create_dir_all(long.join("lib/solstone-nvattest")).unwrap();
        std::fs::copy(
            root.join("lib/solstone-nvattest/nvattest.exe"),
            long.join("lib/solstone-nvattest/nvattest.exe"),
        )
        .unwrap();
        assert_eq!(
            appraise(&long, &evidence()).unwrap_err(),
            GpuAppraisalReason::NvattestUnavailable
        );
        // An evidence path beyond MAX_PATH refuses before launch too.
        let long_evidence = long.join("gpu-evidence.json");
        std::fs::copy(evidence(), &long_evidence).unwrap();
        assert!(appraise(&root, &long_evidence).is_err());
    }

    #[test]
    #[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
    fn real_helper_windows_malformed_evidence_and_helper_output_refuse() {
        let root = real_helper_dir();
        let scratch = TempTestDir::new("win-payload");
        let original = std::fs::read(evidence()).unwrap();
        let truncated = scratch.path().join("truncated.json");
        std::fs::write(&truncated, &original[..original.len() / 2]).unwrap();
        let not_json = scratch.path().join("not-json.json");
        std::fs::write(&not_json, b"\x00\xffnot evidence").unwrap();
        for malformed in [&truncated, &not_json] {
            let output = appraise(&root, malformed).expect("the helper runs");
            let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
            let refused = match parse_nvattest_stdout(&stdout) {
                Err(_) => true,
                Ok(parsed) => !matches!(
                    classify_nvattest_result(
                        output.status.code().unwrap_or(-1),
                        &parsed,
                        &nonce(),
                        StatusExpectation::OfflineSignedAge {
                            verification_time_unix: REAL_PROOFS_VERIFIED_AT as i64,
                        },
                    ),
                    NvattestVerdict::Accepted(_)
                ),
            };
            assert!(
                refused,
                "malformed evidence {} admitted",
                malformed.display()
            );
        }
        // The helper's own accepted output, cut short or extended, does not parse
        // as an acceptance.
        let output = appraise(&root, &evidence()).expect("the helper runs");
        assert!(matches!(classify(&output), NvattestVerdict::Accepted(_)));
        let stdout = String::from_utf8(output.stdout).unwrap();
        for malformed in [
            stdout[..stdout.len() / 2].to_owned(),
            format!("{stdout}{stdout}"),
            stdout.replacen('{', "[", 1),
        ] {
            let admitted = parse_nvattest_stdout(&malformed).is_ok_and(|parsed| {
                matches!(
                    classify_nvattest_result(
                        0,
                        &parsed,
                        &nonce(),
                        StatusExpectation::OfflineSignedAge {
                            verification_time_unix: REAL_PROOFS_VERIFIED_AT as i64,
                        },
                    ),
                    NvattestVerdict::Accepted(_)
                )
            });
            assert!(!admitted, "malformed helper output admitted");
        }
    }

    #[test]
    #[ignore = "needs an installed nvattest helper: SOLSTONE_SPP_TEST_NVATTEST_DIR"]
    fn real_helper_windows_launch_ignores_hostile_environment_and_cwd() {
        // The positive control: the same appraisal admits here first.
        assert_admits(&real_helper_dir());
        let hostile = TempTestDir::new("win-hostile");
        for planted in [
            "vcruntime140.dll",
            "vcruntime140_1.dll",
            "msvcp140.dll",
            "libcrypto-3-x64.dll",
            "version.dll",
        ] {
            std::fs::write(hostile.path().join(planted), b"planted").unwrap();
        }
        std::fs::write(
            hostile.path().join("evil.cnf"),
            b"openssl_conf = evil\n[evil]\n",
        )
        .unwrap();
        // The child re-runs the positive offline appraisal under the hostile
        // environment and working directory; it must admit unchanged.
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "windows_payload::real_helper_windows_hostile_environment_driver",
                "--ignored",
                "--nocapture",
                "--test-threads",
                "1",
            ])
            .env("PATH", hostile.path())
            .env("OPENSSL_CONF", hostile.path().join("evil.cnf"))
            .env("OPENSSL_MODULES", hostile.path())
            .env("OPENSSL_ENGINES", hostile.path())
            .env("SSL_CERT_FILE", hostile.path().join("evil.cnf"))
            .env("SSL_CERT_DIR", hostile.path())
            .env("CURL_CA_BUNDLE", hostile.path().join("evil.cnf"))
            .env("NVAT_OCSP_BASE_URL", "http://192.0.2.1/")
            .env("NVAT_RIM_SERVICE_BASE_URL", "http://192.0.2.1/")
            .env("NVAT_NRAS_BASE_URL", "http://192.0.2.1/")
            .env("HTTPS_PROXY", "http://192.0.2.1:3128")
            .env("HTTP_PROXY", "http://192.0.2.1:3128")
            .env("ALL_PROXY", "http://192.0.2.1:3128")
            .current_dir(hostile.path())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        // Without the OS root the launch refuses before starting the helper.
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "windows_payload::real_helper_windows_missing_system_root_driver",
                "--ignored",
                "--nocapture",
                "--test-threads",
                "1",
            ])
            .env_remove("SystemRoot")
            .env_remove("SYSTEMROOT")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    }

    #[test]
    #[ignore = "child process entry"]
    fn real_helper_windows_hostile_environment_driver() {
        assert_admits(&real_helper_dir());
    }

    #[test]
    #[ignore = "child process entry"]
    fn real_helper_windows_missing_system_root_driver() {
        assert!(std::env::var_os("SystemRoot").is_none());
        assert_eq!(
            appraise(&real_helper_dir(), &evidence()).unwrap_err(),
            GpuAppraisalReason::NvattestUnavailable
        );
    }
}

#[test]
fn proof_boundary_complete_fragmented_and_cut_controls() {
    for mode in [
        "complete_fragmented",
        "cut_header",
        "cut_body",
        "cut_tls_record",
    ] {
        let (config, evidence) = certificate_with_evidence(&[7; 32], true, false);
        let gateway = start_gateway_with_proof_writer(
            config,
            GatewayPlan {
                proof: GatewayResponse::ValidProof(Box::new(evidence)),
                application_responses: vec![],
                capture_unanswered_application: mode != "complete_fragmented",
            },
            move |stream, response| {
                let head_end = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                let end = match mode {
                    "cut_header" => head_end - 1,
                    "cut_body" => response.len() - 1,
                    _ => response.len(),
                };
                // Each write becomes a distinct TLS application record. Both the
                // HTTP header terminator and DER proof cross record boundaries.
                let mut encrypted = Vec::new();
                let mut records = 0;
                for part in response[..end].chunks(7) {
                    stream.conn.writer().write_all(part)?;
                    while stream.conn.wants_write() {
                        stream.conn.write_tls(&mut encrypted)?;
                    }
                    records += 1;
                }
                assert!(records > 2);
                if mode == "cut_tls_record" {
                    encrypted.pop().expect("last encrypted byte");
                }
                // TCP may coalesce these writes; the TLS record cuts above are
                // deterministic regardless of how the socket delivers bytes.
                for part in encrypted.chunks(11) {
                    stream.sock.write_all(part)?;
                }
                eprintln!(
                    "proof_boundary sent mode={mode} plaintext={end}/{} ciphertext={} records={records}",
                    response.len(),
                    encrypted.len()
                );
                stream.sock.shutdown(std::net::Shutdown::Write)?;
                Ok(())
            },
            |stream, response| stream.write_all(response),
        );
        let result = establish(gateway.port, &AcceptingCompositeVerifier);
        match mode {
            "complete_fragmented" => {
                assert!(
                    result.is_ok(),
                    "complete valid proof rejected: {:?}",
                    result.err()
                );
                eprintln!("proof_boundary result mode={mode} admitted=true");
            }
            _ => {
                let error = rejected(result);
                assert_eq!(error.reason_code, "proof_http_eof", "{mode}");
                eprintln!(
                    "proof_boundary result mode={mode} reason={}",
                    error.reason_code
                );
            }
        }
        let observation = gateway.finish();
        assert_preface(&observation);
        assert_eq!(observation.exporter_request, exact_exporter_request());
        assert!(observation.application_requests.is_empty());
    }
}

#[test]
fn signed_exporter_proof_selects_one_complete_application_profile() {
    use solstone_core_spp_attest::pins::{IMAGE_7_APPLICATION_PCRS, PUBLISHED_QUOTE_PCR_SELECTION};
    use solstone_core_spp_attest::{
        ApplicationExpectations, ApplicationPcrPolicy, ApplicationPcrProfiles, Policy,
        parse_quote_pcrs,
    };
    use solstone_core_spp_ratls::ratls::verify::verify_exporter_proof;
    let first = include_bytes!("../../../../tests/fixtures/spp_attest/image7-post-roll-quote.pcrs")
        .to_vec();
    let mut second = first.clone();
    second[274..306].fill(0x33);
    second[472..504].fill(0x44);
    let mut mixed = first.clone();
    mixed[472..504].fill(0x44);
    let quotes = [first, second, mixed];
    let pins: Vec<_> = quotes
        .iter()
        .map(|q| check_pcr_fingerprint(q, &Policy::default()).unwrap())
        .collect();
    let first_values = IMAGE_7_APPLICATION_PCRS
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut second_values = first_values.clone();
    second_values.insert(4, [0x33; 32]);
    second_values.insert(9, [0x44; 32]);
    let profile = |values| ApplicationPcrPolicy {
        selection: PUBLISHED_QUOTE_PCR_SELECTION.to_vec(),
        expectations: ApplicationExpectations::new(values).unwrap(),
    };
    let a = profile(first_values);
    let b = profile(second_values);
    let profiles = ApplicationPcrProfiles::from_profiles(vec![
        (pins[0].clone(), a.clone()),
        (pins[1].clone(), b.clone()),
        (pins[2].clone(), a.clone()),
    ]);
    let mut policy = Policy {
        pcr_mode: PcrMode::Pin,
        pcr_pins: pins.iter().cloned().collect(),
        application_pcrs: Some(profiles),
        ..Policy::default()
    };
    let nonce = [0x11; 32];
    let exporter = [0x22; 32];
    let evidence = CompositeEvidence {
        owner_nonce: nonce.to_vec(),
        tls_spki_der: b"synthetic SPKI".to_vec(),
        amd_report: Vec::new(),
        hcl_report: Vec::new(),
        ak_public_key_pem: TEST_AK_PUBLIC_PEM.as_bytes().to_vec(),
        quote_message: Vec::new(),
        quote_signature: Vec::new(),
        quote_pcrs: Vec::new(),
        amd_ark_pem: Vec::new(),
        amd_ask_pem: Vec::new(),
        amd_vcek_pem: Vec::new(),
        gpu_envelope: b"synthetic GPU envelope".to_vec(),
    };
    let binding = exporter_binding(
        &nonce,
        &evidence.tls_spki_der,
        &exporter,
        &evidence.gpu_envelope,
    );
    let (_, private) = parse_x509_pem(TEST_AK_PRIVATE_PEM.as_bytes()).unwrap();
    let key = RsaKeyPair::from_pkcs8(&private.contents).unwrap();
    let proofs: Vec<_> = quotes
        .iter()
        .map(|quote| {
            let values = parse_quote_pcrs(quote, &PUBLISHED_QUOTE_PCR_SELECTION).unwrap();
            let mut mask = [0u8; 3];
            let mut digests = Vec::new();
            for pcr in PUBLISHED_QUOTE_PCR_SELECTION {
                mask[pcr as usize / 8] |= 1 << (pcr % 8);
                digests.extend_from_slice(&values[&pcr]);
            }
            let mut message = Vec::new();
            message.extend_from_slice(&0xff54_4347u32.to_be_bytes());
            message.extend_from_slice(&0x8018u16.to_be_bytes());
            message.extend_from_slice(&0u16.to_be_bytes());
            message.extend_from_slice(&32u16.to_be_bytes());
            message.extend_from_slice(&binding);
            message.extend_from_slice(&0u64.to_be_bytes());
            message.extend_from_slice(&0u32.to_be_bytes());
            message.extend_from_slice(&0u32.to_be_bytes());
            message.push(1);
            message.extend_from_slice(&0u64.to_be_bytes());
            message.extend_from_slice(&1u32.to_be_bytes());
            message.extend_from_slice(&0x000bu16.to_be_bytes());
            message.push(3);
            message.extend_from_slice(&mask);
            message.extend_from_slice(&32u16.to_be_bytes());
            message
                .extend_from_slice(ring::digest::digest(&ring::digest::SHA256, &digests).as_ref());
            let mut signature = vec![0; key.public().modulus_len()];
            key.sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                &message,
                &mut signature,
            )
            .unwrap();
            let mut signature_blob = Vec::new();
            signature_blob.extend_from_slice(&0x0014u16.to_be_bytes());
            signature_blob.extend_from_slice(&0x000bu16.to_be_bytes());
            signature_blob.extend_from_slice(&(signature.len() as u16).to_be_bytes());
            signature_blob.extend_from_slice(&signature);
            ExporterProof {
                owner_nonce: nonce.to_vec(),
                tls_spki_der: evidence.tls_spki_der.clone(),
                tls_exporter: exporter.to_vec(),
                quote_message: message,
                quote_signature: signature_blob,
                quote_pcrs: quote.clone(),
            }
            .to_der()
        })
        .collect();
    let verify = |proof: &[u8], policy: &Policy| {
        verify_exporter_proof(proof, &evidence, &exporter, &nonce, Some(policy))
    };
    assert!(verify(&proofs[0], &policy).is_ok());
    assert!(verify(&proofs[1], &policy).is_ok());
    assert_eq!(
        verify(&proofs[2], &policy).unwrap_err().reason_code,
        "pcr_9_mismatch"
    );
    policy.application_pcrs = Some(ApplicationPcrProfiles::from_profiles(vec![
        (pins[0].clone(), b.clone()),
        (pins[1].clone(), a.clone()),
    ]));
    for proof in &proofs[..2] {
        assert_eq!(
            verify(proof, &policy).unwrap_err().reason_code,
            "pcr_4_mismatch"
        );
    }
    policy.application_pcrs = Some(ApplicationPcrProfiles::from_profiles(Vec::new()));
    assert_eq!(
        verify(&proofs[0], &policy).unwrap_err().reason_code,
        "pcr_profile_missing"
    );
    policy.application_pcrs = Some(ApplicationPcrProfiles::from_profiles(vec![
        (pins[0].clone(), a),
        (pins[0].clone(), b),
    ]));
    assert_eq!(
        verify(&proofs[0], &policy).unwrap_err().reason_code,
        "pcr_profile_missing"
    );
    policy.pcr_pins.clear();
    assert_eq!(
        verify(&proofs[0], &policy).unwrap_err().reason_code,
        "pcr_pin_mismatch"
    );
}
