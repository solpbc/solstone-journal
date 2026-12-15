// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! OpenID Connect ID token (RS256 JWS) verification against a remote JWKS.
//!
//! Uses `ring`'s RSA-PKCS1-SHA256 verifier directly with zero extra crates.

use std::fmt;
use std::sync::Mutex;

use ring::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use serde_json::Value;
use subtle::ConstantTimeEq;

use crate::ssrf::{HttpRequest, OAuthHttpClient, SsrfFetchError, validate_https_url};

/// Consumer Microsoft Account (`consumers`) OIDC issuer.
pub const MICROSOFT_CONSUMERS_ISSUER: &str =
    "https://login.microsoftonline.com/9188040d-6c67-4c5b-b112-36a304b66dad/v2.0";

/// Consumer Microsoft Account JWKS endpoint.
pub const MICROSOFT_CONSUMERS_JWKS_URL: &str =
    "https://login.microsoftonline.com/consumers/discovery/v2.0/keys";

/// Explicit response-body cap for JWKS fetches (well above `SsrfHttpsClient`'s 64 KiB default).
pub const JWKS_MAX_BODY_BYTES: usize = 256 * 1024;

/// Allowed clock skew for `exp` and `nbf` claims (seconds).
pub const CLOCK_SKEW_SECS: i64 = 60;

/// Verified OIDC ID token claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedIdToken {
    pub issuer: String,
    pub subject: String,
    pub audience: String,
    pub email: Option<String>,
    pub preferred_username: Option<String>,
    pub nonce: Option<String>,
    pub expires_at: i64,
}

/// Errors returned during OIDC ID token verification or JWKS retrieval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OidcVerifyError {
    MalformedToken(&'static str),
    UnsupportedAlgorithm,
    MalformedJwks,
    UnknownKeyId,
    InvalidSignature,
    InvalidIssuer,
    InvalidAudience,
    Expired,
    NotYetValid,
    MissingSubject,
    InvalidNonce,
    InvalidJwksUrl,
    JwksFetch(SsrfFetchError),
    JwksStatus(u16),
}

impl fmt::Display for OidcVerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedToken(part) => write!(f, "malformed OIDC ID token ({part})"),
            Self::UnsupportedAlgorithm => f.write_str("unsupported OIDC ID token algorithm"),
            Self::MalformedJwks => f.write_str("malformed JWKS document"),
            Self::UnknownKeyId => f.write_str("signing key id not found in JWKS"),
            Self::InvalidSignature => f.write_str("OIDC ID token signature verification failed"),
            Self::InvalidIssuer => f.write_str("OIDC ID token issuer mismatch"),
            Self::InvalidAudience => f.write_str("OIDC ID token audience mismatch"),
            Self::Expired => f.write_str("OIDC ID token is expired"),
            Self::NotYetValid => f.write_str("OIDC ID token is not yet valid"),
            Self::MissingSubject => f.write_str("OIDC ID token is missing sub claim"),
            Self::InvalidNonce => f.write_str("OIDC ID token nonce mismatch"),
            Self::InvalidJwksUrl => f.write_str("invalid JWKS endpoint URL"),
            Self::JwksFetch(err) => write!(f, "failed to fetch JWKS: {err}"),
            Self::JwksStatus(status) => write!(f, "JWKS endpoint returned HTTP {status}"),
        }
    }
}

impl std::error::Error for OidcVerifyError {}

/// Strict RFC 4648 base64url (unpadded) decoder.
/// Rejects `=`, invalid lengths (`len % 4 == 1`), non-alphabet characters, and non-zero trailing bits.
pub fn decode_base64url_no_pad(input: &str) -> Option<Vec<u8>> {
    let bytes = input.as_bytes();
    if bytes.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity((bytes.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for &b in bytes {
        let val: u32 = match b {
            b'A'..=b'Z' => u32::from(b - b'A'),
            b'a'..=b'z' => u32::from(b - b'a' + 26),
            b'0'..=b'9' => u32::from(b - b'0' + 52),
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    if bits > 0 {
        let mask = (1u32 << bits) - 1;
        if (buf & mask) != 0 {
            return None;
        }
    }
    Some(out)
}

/// Verify an RS256 OIDC ID token against `jwks_json` and validate standard claims.
pub fn verify_rs256_id_token(
    id_token: &str,
    jwks_json: &str,
    expected_issuer: &str,
    expected_audience: &str,
    expected_nonce: Option<&str>,
    now_unix: i64,
) -> Result<VerifiedIdToken, OidcVerifyError> {
    let mut parts = id_token.split('.');
    let Some(header_b64) = parts.next().filter(|s| !s.is_empty()) else {
        return Err(OidcVerifyError::MalformedToken("header"));
    };
    let Some(payload_b64) = parts.next().filter(|s| !s.is_empty()) else {
        return Err(OidcVerifyError::MalformedToken("payload"));
    };
    let Some(sig_b64) = parts.next().filter(|s| !s.is_empty()) else {
        return Err(OidcVerifyError::MalformedToken("signature"));
    };
    if parts.next().is_some() {
        return Err(OidcVerifyError::MalformedToken("extra_segments"));
    }

    let header_bytes =
        decode_base64url_no_pad(header_b64).ok_or(OidcVerifyError::MalformedToken("header_b64"))?;
    let header_val: Value = serde_json::from_slice(&header_bytes)
        .map_err(|_| OidcVerifyError::MalformedToken("header_json"))?;
    let alg = header_val
        .get("alg")
        .and_then(Value::as_str)
        .ok_or(OidcVerifyError::UnsupportedAlgorithm)?;
    if alg != "RS256" {
        return Err(OidcVerifyError::UnsupportedAlgorithm);
    }
    let kid = header_val
        .get("kid")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());

    let signature =
        decode_base64url_no_pad(sig_b64).ok_or(OidcVerifyError::MalformedToken("signature_b64"))?;
    let (n, e) = select_rsa_jwk(jwks_json, kid)?;

    let signing_input = format!("{header_b64}.{payload_b64}");
    RsaPublicKeyComponents { n: &n, e: &e }
        .verify(
            &RSA_PKCS1_2048_8192_SHA256,
            signing_input.as_bytes(),
            &signature,
        )
        .map_err(|_| OidcVerifyError::InvalidSignature)?;

    let payload_bytes = decode_base64url_no_pad(payload_b64)
        .ok_or(OidcVerifyError::MalformedToken("payload_b64"))?;
    let claims: Value = serde_json::from_slice(&payload_bytes)
        .map_err(|_| OidcVerifyError::MalformedToken("payload_json"))?;

    let issuer = claims
        .get("iss")
        .and_then(Value::as_str)
        .ok_or(OidcVerifyError::InvalidIssuer)?;
    if issuer != expected_issuer {
        return Err(OidcVerifyError::InvalidIssuer);
    }

    let aud_ok = match claims.get("aud") {
        Some(Value::String(s)) => s == expected_audience,
        Some(Value::Array(arr)) => arr.len() == 1 && arr[0].as_str() == Some(expected_audience),
        _ => false,
    };
    if !aud_ok {
        return Err(OidcVerifyError::InvalidAudience);
    }

    let expires_at = claims
        .get("exp")
        .and_then(Value::as_i64)
        .ok_or(OidcVerifyError::Expired)?;
    if expires_at <= now_unix.saturating_sub(CLOCK_SKEW_SECS) {
        return Err(OidcVerifyError::Expired);
    }

    if let Some(nbf_val) = claims.get("nbf") {
        let nbf = nbf_val.as_i64().ok_or(OidcVerifyError::NotYetValid)?;
        if nbf > now_unix.saturating_add(CLOCK_SKEW_SECS) {
            return Err(OidcVerifyError::NotYetValid);
        }
    }

    let subject = claims
        .get("sub")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or(OidcVerifyError::MissingSubject)?
        .to_owned();

    let nonce = claims
        .get("nonce")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if let Some(expected) = expected_nonce {
        let Some(actual) = nonce.as_deref() else {
            return Err(OidcVerifyError::InvalidNonce);
        };
        if !bool::from(actual.as_bytes().ct_eq(expected.as_bytes())) {
            return Err(OidcVerifyError::InvalidNonce);
        }
    }

    let email = claims
        .get("email")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let preferred_username = claims
        .get("preferred_username")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    Ok(VerifiedIdToken {
        issuer: issuer.to_owned(),
        subject,
        audience: expected_audience.to_owned(),
        email,
        preferred_username,
        nonce,
        expires_at,
    })
}

fn select_rsa_jwk(
    jwks_json: &str,
    kid: Option<&str>,
) -> Result<(Vec<u8>, Vec<u8>), OidcVerifyError> {
    let doc: Value = serde_json::from_str(jwks_json).map_err(|_| OidcVerifyError::MalformedJwks)?;
    let keys = doc
        .get("keys")
        .and_then(Value::as_array)
        .ok_or(OidcVerifyError::MalformedJwks)?;

    let mut candidate: Option<&Value> = None;
    for key in keys {
        if key.get("kty").and_then(Value::as_str) != Some("RSA") {
            continue;
        }
        if let Some(usage) = key.get("use").and_then(Value::as_str)
            && usage != "sig"
        {
            continue;
        }
        if let Some(alg) = key.get("alg").and_then(Value::as_str)
            && alg != "RS256"
        {
            continue;
        }
        match kid {
            Some(wanted) => {
                if key.get("kid").and_then(Value::as_str) == Some(wanted) {
                    candidate = Some(key);
                    break;
                }
            }
            None => {
                if candidate.is_some() {
                    return Err(OidcVerifyError::UnknownKeyId);
                }
                candidate = Some(key);
            }
        }
    }

    let jwk = candidate.ok_or(OidcVerifyError::UnknownKeyId)?;
    let n_b64 = jwk
        .get("n")
        .and_then(Value::as_str)
        .ok_or(OidcVerifyError::MalformedJwks)?;
    let e_b64 = jwk
        .get("e")
        .and_then(Value::as_str)
        .ok_or(OidcVerifyError::MalformedJwks)?;
    let n = decode_base64url_no_pad(n_b64).ok_or(OidcVerifyError::MalformedJwks)?;
    let e = decode_base64url_no_pad(e_b64).ok_or(OidcVerifyError::MalformedJwks)?;
    if n.is_empty() || e.is_empty() {
        return Err(OidcVerifyError::MalformedJwks);
    }
    Ok((n, e))
}

/// In-process JWKS cache supporting a single refresh on key rotation (`UnknownKeyId`).
#[derive(Debug, Default)]
pub struct JwksCache {
    cached_json: Mutex<Option<String>>,
}

impl JwksCache {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cached_json: Mutex::new(None),
        }
    }

    /// Clear cached JWKS (useful for tests).
    pub fn clear(&self) {
        *self.cached_json.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// Verify `id_token`, fetching `jwks_url` via `http` when cache is empty or `kid` rotates.
    /// Performs at most one HTTPS fetch per verification call.
    #[allow(clippy::too_many_arguments)]
    pub fn verify_rs256(
        &self,
        http: &dyn OAuthHttpClient,
        jwks_url: &str,
        id_token: &str,
        expected_issuer: &str,
        expected_audience: &str,
        expected_nonce: Option<&str>,
        now_unix: i64,
    ) -> Result<VerifiedIdToken, OidcVerifyError> {
        validate_https_url(jwks_url).map_err(|_| OidcVerifyError::InvalidJwksUrl)?;

        let cached = self
            .cached_json
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(jwks) = cached {
            match verify_rs256_id_token(
                id_token,
                &jwks,
                expected_issuer,
                expected_audience,
                expected_nonce,
                now_unix,
            ) {
                Ok(verified) => return Ok(verified),
                Err(OidcVerifyError::UnknownKeyId) => {}
                Err(err) => return Err(err),
            }
        }

        let req = HttpRequest::get(jwks_url).with_max_body_bytes(JWKS_MAX_BODY_BYTES);
        let resp = http.send(&req).map_err(OidcVerifyError::JwksFetch)?;
        if resp.status != 200 {
            return Err(OidcVerifyError::JwksStatus(resp.status));
        }
        let fresh = String::from_utf8(resp.body).map_err(|_| OidcVerifyError::MalformedJwks)?;
        let verified = verify_rs256_id_token(
            id_token,
            &fresh,
            expected_issuer,
            expected_audience,
            expected_nonce,
            now_unix,
        )?;
        *self.cached_json.lock().unwrap_or_else(|e| e.into_inner()) = Some(fresh);
        Ok(verified)
    }
}

/// Deterministic RSA-2048 signing helpers strictly for unit/integration tests.
#[cfg(any(test, feature = "test-oidc-signer"))]
pub mod test_signer {
    use ring::rand::SystemRandom;
    use ring::signature::{RSA_PKCS1_SHA256, RsaKeyPair};
    use serde_json::{Value, json};

    use super::decode_base64url_no_pad;
    use crate::base64_url_no_pad;

    // Throwaway test-only RSA-2048 PKCS#8 DER (base64url, unpadded) — never used outside tests.
    const TEST_RSA_PKCS8_B64U: &str = "MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQCoAG8DwSYXW9XfZ-W14KGLdZ9eQx8NPC219aTlQVtqzBcoNOQEwlmOttr18mEkSUy99MRVXmcthRPtOqquOYKrzxZIcQPagDio-acXN6yJnUwJnjKqI9lLNs62MkwJm5_6VrwWtV_28MdRPFmcNzlblXL5v5bFIPu-Nk5RXeMSsZoJPLP6S1UTcVdcvX5ZMUTFkCZWAtdV0053z6svB4xW8NvyG1vGKCg75qD0jC96laQihtyrWM9ZAvtYE0nlOak6yAe6yHWEhZ4bsjgIgQmqf_aTFRiBVaVI07c7eJaI1RMX7Ncbg2sX4MX9eK23_S7XsrsWtEE_b2GJzldtSonZAgMBAAECggEAGC7dzBbOzqB50BuS0aQ45MwE6Yr0apGNy-pE9vo6OEySDcfVRckbHqO8L5iY-qHxgct8woQhCoikNmsSPBuLr4MTBFD-WsLHxS0QrBMnyzRhCGZlCSA5bG4CgfAKCX0FIYJAN22a139P1aYACTBa2Y_Q-dnmEFC_5CDJk8VVxTAfMJxGZp9IJWlbGB30aGikMQ5pEZ2zSVnGaves47qUqZALzyFu0X4VhKrBXEvbey3XN7UOtpfq-_Q53RAMq8E0-YmH7H7AteNUFaLo6pY6_6bSC0HNFQEOkS96HqhqsvpOuQUiwAEcgtrlqTW9zbcw7M3W8d4jy3JxLsNJPrUQLQKBgQDeSrKs5XMGC_xgw3BsgJUVwJsoPLkn3Yulv_z4N5mfu3Xoy-heyezvtLBRy90TP7Lvja2UAvac11QAyOXbCglbs86h082WYj_HC6Pboc6JJZRZiyVyEmOhOmV6mYfAKssN9AHjM87z1DlMfo0yysszRcsR0ZljhH_HU2-9nJ8UPQKBgQDBejXLmcu6-uf5kHJHtY_Ttn7ZlfPxc30XLYaLSCXmXK41IkV4OmyfaqZ1ET7i1clCxqaKXypa1cYvfPpbCAx_I9EfIRhSpNG3bCF6LUkphAJo3ZSAq9mHp9NtgjzIdnLGiLa6UUGtdrpQUeHrwwE24kh9z9MzYnNamT4cf5j5zQKBgQDIAd_oLv8ihrBLBC5ogf0iOE2ik5hpJS6cMTVUxPolvY7mqmlmuDrGpwYqYsqEokDGx-xRC6WHEzuTBS_DuLEY4JzgAGmvkLEfz_pcCKeDwNtNAiTsEV2xWJCsEe4R2q8e29jC6_-eZeo0SH2VIOBaPsbrPnLMFxC9cPZOXdjIZQKBgG-BCUPfzQRj2hGAZ_xf7RYs1Qp9W2vKDUuwVxwqZn1O6K-CotrZgQSXKHvLhpygbS9o4U5Z7kUPcvqnYnnYN6uGbt0r66Kljp_RV7HcK5Abnm_lU9KcN-_wju9L4c_-Q8ObwwO6FMnt5Q6pQjTn2-lPnEu13Jh-otCSBLPT7cv5AoGBALAA-Z679i-akjQ_aZu0P64sp9aOCYOrlc5E3BvZx-WxyT-udduuGf7GER5FnnP4ZCQiPAoHPDFayQtMizmTnlZ2RfoU93V-S0JlHUgHcASxp0zelLvwdvMSpLYaKlqNCYXvVnOI_Lg8l_WzVF0yAspHNLgMPKGQ9GyF7BYzAQKg";
    const TEST_RSA_N_B64U: &str = "qABvA8EmF1vV32flteChi3WfXkMfDTwttfWk5UFbaswXKDTkBMJZjrba9fJhJElMvfTEVV5nLYUT7TqqrjmCq88WSHED2oA4qPmnFzesiZ1MCZ4yqiPZSzbOtjJMCZuf-la8FrVf9vDHUTxZnDc5W5Vy-b-WxSD7vjZOUV3jErGaCTyz-ktVE3FXXL1-WTFExZAmVgLXVdNOd8-rLweMVvDb8htbxigoO-ag9IwvepWkIobcq1jPWQL7WBNJ5TmpOsgHush1hIWeG7I4CIEJqn_2kxUYgVWlSNO3O3iWiNUTF-zXG4NrF-DF_Xitt_0u17K7FrRBP29hic5XbUqJ2Q";
    const TEST_RSA_E_B64U: &str = "AQAB";

    /// Build a JWKS JSON string advertising the test RSA-2048 public key under `kid`.
    #[must_use]
    pub fn jwks_json(kid: &str) -> String {
        json!({
            "keys": [{
                "kty": "RSA",
                "use": "sig",
                "alg": "RS256",
                "kid": kid,
                "n": TEST_RSA_N_B64U,
                "e": TEST_RSA_E_B64U,
            }]
        })
        .to_string()
    }

    /// Sign `claims` as an RS256 JWS using the test RSA-2048 keypair under `kid`.
    #[must_use]
    pub fn sign_rs256_id_token(kid: &str, claims: &Value) -> String {
        sign_with_header(&json!({"alg": "RS256", "typ": "JWT", "kid": kid}), claims)
    }

    /// Sign `claims` with an arbitrary protected header JSON (for negative algorithm tests).
    #[must_use]
    pub fn sign_with_header(header: &Value, claims: &Value) -> String {
        let der = decode_base64url_no_pad(TEST_RSA_PKCS8_B64U).expect("valid test pkcs8");
        let kp = RsaKeyPair::from_pkcs8(&der).expect("valid test rsa keypair");
        let header_b64 = base64_url_no_pad(header.to_string().as_bytes());
        let payload_b64 = base64_url_no_pad(claims.to_string().as_bytes());
        let signing_input = format!("{header_b64}.{payload_b64}");
        let rng = SystemRandom::new();
        let mut sig = vec![0u8; kp.public().modulus_len()];
        kp.sign(&RSA_PKCS1_SHA256, &rng, signing_input.as_bytes(), &mut sig)
            .expect("sign test rs256");
        format!("{signing_input}.{}", base64_url_no_pad(&sig))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use serde_json::json;

    use super::test_signer::{jwks_json, sign_rs256_id_token, sign_with_header};
    use super::*;
    use crate::base64_url_no_pad;
    use crate::ssrf::HttpResponse;

    const AUD: &str = "00000000-0000-4000-8000-000000000001";
    const NOW: i64 = 1_800_000_000;

    fn valid_claims(nonce: Option<&str>) -> Value {
        let mut c = json!({
            "iss": MICROSOFT_CONSUMERS_ISSUER,
            "aud": AUD,
            "sub": "AAAAAAAAAAAAAAAAAAAAAP-test-sub-001",
            "exp": NOW + 3600,
            "nbf": NOW - 60,
            "iat": NOW - 60,
            "email": "maya@outlook.com",
            "preferred_username": "maya@outlook.com",
        });
        if let Some(n) = nonce {
            c.as_object_mut()
                .unwrap()
                .insert("nonce".to_owned(), Value::String(n.to_owned()));
        }
        c
    }

    struct ScriptedHttp {
        responses: Mutex<VecDeque<HttpResponse>>,
        requests: Mutex<Vec<HttpRequest>>,
    }

    impl ScriptedHttp {
        fn new(responses: Vec<HttpResponse>) -> Self {
            Self {
                responses: Mutex::new(VecDeque::from(responses)),
                requests: Mutex::new(Vec::new()),
            }
        }
    }

    impl OAuthHttpClient for ScriptedHttp {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
            self.requests.lock().unwrap().push(request.clone());
            self.responses
                .lock()
                .unwrap()
                .pop_front()
                .ok_or(SsrfFetchError::Connect)
        }
    }

    #[test]
    fn valid_rs256_consumer_id_token_verifies_and_extracts_claims() {
        let jwks = jwks_json("kid-1");
        let token = sign_rs256_id_token("kid-1", &valid_claims(Some("nonce-abc")));
        let verified = verify_rs256_id_token(
            &token,
            &jwks,
            MICROSOFT_CONSUMERS_ISSUER,
            AUD,
            Some("nonce-abc"),
            NOW,
        )
        .expect("valid token");
        assert_eq!(verified.subject, "AAAAAAAAAAAAAAAAAAAAAP-test-sub-001");
        assert_eq!(verified.email.as_deref(), Some("maya@outlook.com"));
        assert_eq!(verified.nonce.as_deref(), Some("nonce-abc"));
    }

    #[test]
    fn tampered_payload_fails_signature_check() {
        let jwks = jwks_json("kid-1");
        let token = sign_rs256_id_token("kid-1", &valid_claims(None));
        let mut parts: Vec<&str> = token.split('.').collect();
        let mut tampered_claims = valid_claims(None);
        tampered_claims["sub"] = json!("attacker-sub");
        let tampered_b64 = base64_url_no_pad(tampered_claims.to_string().as_bytes());
        parts[1] = &tampered_b64;
        let tampered = parts.join(".");
        assert_eq!(
            verify_rs256_id_token(&tampered, &jwks, MICROSOFT_CONSUMERS_ISSUER, AUD, None, NOW),
            Err(OidcVerifyError::InvalidSignature)
        );
    }

    #[test]
    fn rejects_none_and_hs256_algorithms() {
        let jwks = jwks_json("kid-1");
        for alg in ["none", "HS256", "ES256"] {
            let token = sign_with_header(
                &json!({"alg": alg, "typ": "JWT", "kid": "kid-1"}),
                &valid_claims(None),
            );
            assert_eq!(
                verify_rs256_id_token(&token, &jwks, MICROSOFT_CONSUMERS_ISSUER, AUD, None, NOW),
                Err(OidcVerifyError::UnsupportedAlgorithm)
            );
        }
    }

    #[test]
    fn rejects_wrong_issuer_audience_expiry_nbf_nonce_and_missing_sub() {
        let jwks = jwks_json("kid-1");

        // Wrong issuer (work tenant UUID instead of consumer MSA)
        let mut wrong_iss = valid_claims(None);
        wrong_iss["iss"] =
            json!("https://login.microsoftonline.com/11111111-1111-1111-1111-111111111111/v2.0");
        assert_eq!(
            verify_rs256_id_token(
                &sign_rs256_id_token("kid-1", &wrong_iss),
                &jwks,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            ),
            Err(OidcVerifyError::InvalidIssuer)
        );

        // Wrong audience
        let mut wrong_aud = valid_claims(None);
        wrong_aud["aud"] = json!("00000000-0000-4000-8000-999999999999");
        assert_eq!(
            verify_rs256_id_token(
                &sign_rs256_id_token("kid-1", &wrong_aud),
                &jwks,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            ),
            Err(OidcVerifyError::InvalidAudience)
        );

        // Expired token (beyond 60s skew)
        let mut expired = valid_claims(None);
        expired["exp"] = json!(NOW - 120);
        assert_eq!(
            verify_rs256_id_token(
                &sign_rs256_id_token("kid-1", &expired),
                &jwks,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            ),
            Err(OidcVerifyError::Expired)
        );

        // Not yet valid (beyond 60s skew)
        let mut future_nbf = valid_claims(None);
        future_nbf["nbf"] = json!(NOW + 120);
        assert_eq!(
            verify_rs256_id_token(
                &sign_rs256_id_token("kid-1", &future_nbf),
                &jwks,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            ),
            Err(OidcVerifyError::NotYetValid)
        );

        // Wrong nonce
        assert_eq!(
            verify_rs256_id_token(
                &sign_rs256_id_token("kid-1", &valid_claims(Some("wrong-nonce"))),
                &jwks,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                Some("expected-nonce"),
                NOW,
            ),
            Err(OidcVerifyError::InvalidNonce)
        );

        // Missing sub
        let mut no_sub = valid_claims(None);
        no_sub.as_object_mut().unwrap().remove("sub");
        assert_eq!(
            verify_rs256_id_token(
                &sign_rs256_id_token("kid-1", &no_sub),
                &jwks,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            ),
            Err(OidcVerifyError::MissingSubject)
        );
    }

    #[test]
    fn jwks_cache_refreshes_once_on_unknown_kid_and_sets_explicit_body_cap() {
        let http = ScriptedHttp::new(vec![
            HttpResponse {
                status: 200,
                headers: vec![],
                body: jwks_json("kid-old").into_bytes(),
            },
            HttpResponse {
                status: 200,
                headers: vec![],
                body: jwks_json("kid-new").into_bytes(),
            },
            HttpResponse {
                status: 200,
                headers: vec![],
                body: jwks_json("kid-new").into_bytes(),
            },
        ]);
        let cache = JwksCache::new();
        let token_old = sign_rs256_id_token("kid-old", &valid_claims(None));
        cache
            .verify_rs256(
                &http,
                MICROSOFT_CONSUMERS_JWKS_URL,
                &token_old,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            )
            .expect("initial verify");
        // Cache hit on second verify with same kid -> still 1 request total.
        cache
            .verify_rs256(
                &http,
                MICROSOFT_CONSUMERS_JWKS_URL,
                &token_old,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            )
            .expect("cached verify");
        assert_eq!(http.requests.lock().unwrap().len(), 1);
        assert_eq!(
            http.requests.lock().unwrap()[0].max_body_bytes,
            JWKS_MAX_BODY_BYTES
        );

        // Rotated kid triggers a single fresh JWKS fetch and succeeds.
        let token_new = sign_rs256_id_token("kid-new", &valid_claims(None));
        cache
            .verify_rs256(
                &http,
                MICROSOFT_CONSUMERS_JWKS_URL,
                &token_new,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            )
            .expect("rotated verify");
        assert_eq!(http.requests.lock().unwrap().len(), 2);

        // Still-unknown kid fails closed with UnknownKeyId after single refresh without looping.
        let token_missing = sign_rs256_id_token("kid-missing", &valid_claims(None));
        assert_eq!(
            cache.verify_rs256(
                &http,
                MICROSOFT_CONSUMERS_JWKS_URL,
                &token_missing,
                MICROSOFT_CONSUMERS_ISSUER,
                AUD,
                None,
                NOW,
            ),
            Err(OidcVerifyError::UnknownKeyId)
        );
        assert_eq!(http.requests.lock().unwrap().len(), 3);
    }
}
