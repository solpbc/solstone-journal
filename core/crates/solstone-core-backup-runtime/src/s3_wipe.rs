// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Minimal SigV4 S3 signing for the operated backup's delete, which is in `owned`.

use std::fmt;

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

use crate::hosted_runtime::HttpRequest;

#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    target_os = "ios",
    windows
))]
pub(crate) mod owned;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "android",
    target_os = "ios",
    windows,
    test
))]
mod strict;

type HmacSha256 = Hmac<Sha256>;
pub(crate) const S3_WIPE_TIMEOUT_SECONDS: u64 = 60;
pub(crate) const DELETE_OBJECT_BATCH_SIZE: usize = 1000;
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct S3Credentials {
    pub endpoint: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub session_token: String,
    pub region: String,
}
impl fmt::Debug for S3Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("S3Credentials")
            .field("endpoint", &self.endpoint)
            .field("access_key_id", &"<redacted>")
            .field("secret_access_key", &"<redacted>")
            .field("session_token", &"<redacted>")
            .field("region", &self.region)
            .finish()
    }
}

fn percent(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}
pub(crate) fn canonical_uri(bucket: &str, key: Option<&str>) -> String {
    let mut parts = vec![percent(bucket)];
    if let Some(key) = key {
        parts.extend(key.split('/').map(percent));
    }
    format!("/{}", parts.join("/"))
}
pub(crate) fn canonical_query(params: &[(String, String)]) -> String {
    let mut params = params.to_vec();
    params.sort();
    params
        .iter()
        .map(|(name, value)| format!("{}={}", percent(name), percent(value)))
        .collect::<Vec<_>>()
        .join("&")
}
pub(crate) fn normalize_header_value(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub(crate) fn signing_key(secret: &str, date: &str, region: &str) -> Vec<u8> {
    fn sign(key: &[u8], value: &str) -> Vec<u8> {
        let mut mac = HmacSha256::new_from_slice(key).expect("hmac key");
        mac.update(value.as_bytes());
        mac.finalize().into_bytes().to_vec()
    }
    let date = sign(format!("AWS4{secret}").as_bytes(), date);
    let region = sign(&date, region);
    let service = sign(&region, "s3");
    sign(&service, "aws4_request")
}
#[allow(clippy::too_many_arguments)] // SigV4's independently specified inputs are an API vector.
pub(crate) fn authorization_header(
    method: &str,
    uri: &str,
    query: &str,
    headers: &[(String, String)],
    payload_hash: &str,
    access: &str,
    secret: &str,
    region: &str,
    amz_date: &str,
) -> String {
    let mut lowered = headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), normalize_header_value(value)))
        .filter(|(name, _)| {
            matches!(
                name.as_str(),
                "content-md5"
                    | "host"
                    | "x-amz-content-sha256"
                    | "x-amz-date"
                    | "x-amz-security-token"
            )
        })
        .collect::<Vec<_>>();
    lowered.sort_by(|left, right| left.0.cmp(&right.0));
    let canonical_headers = lowered
        .iter()
        .map(|(name, value)| format!("{name}:{value}\n"))
        .collect::<String>();
    let signed = lowered
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(";");
    let canonical =
        format!("{method}\n{uri}\n{query}\n{canonical_headers}\n{signed}\n{payload_hash}");
    let date = &amz_date[..8];
    let scope = format!("{date}/{region}/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{:x}",
        Sha256::digest(canonical.as_bytes())
    );
    let mut mac = HmacSha256::new_from_slice(&signing_key(secret, date, region)).expect("hmac key");
    mac.update(string_to_sign.as_bytes());
    let signature = format!("{:x}", mac.finalize().into_bytes());
    format!(
        "AWS4-HMAC-SHA256 Credential={access}/{scope}, SignedHeaders={signed}, Signature={signature}"
    )
}

struct Signer<'a> {
    credentials: &'a S3Credentials,
    amz_date: &'a str,
}
impl Signer<'_> {
    fn signed_request(
        &self,
        method: &str,
        bucket: &str,
        key: Option<&str>,
        query: Vec<(String, String)>,
        body: Vec<u8>,
        extra: Vec<(String, String)>,
    ) -> HttpRequest {
        let base = self.credentials.endpoint.trim_end_matches('/');
        let uri = canonical_uri(bucket, key);
        let query_text = canonical_query(&query);
        let url = if query_text.is_empty() {
            format!("{base}{uri}")
        } else {
            format!("{base}{uri}?{query_text}")
        };
        let host = base
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .split('/')
            .next()
            .unwrap_or_default();
        let hash = if body.is_empty() {
            EMPTY_SHA256.to_owned()
        } else {
            format!("{:x}", Sha256::digest(&body))
        };
        let mut headers = vec![
            ("Host".into(), host.into()),
            ("x-amz-content-sha256".into(), hash.clone()),
            ("x-amz-date".into(), self.amz_date.to_owned()),
            (
                "x-amz-security-token".into(),
                self.credentials.session_token.clone(),
            ),
            ("Connection".into(), "close".into()),
        ];
        headers.extend(extra);
        let authorization = authorization_header(
            method,
            &uri,
            &query_text,
            &headers,
            &hash,
            &self.credentials.access_key_id,
            &self.credentials.secret_access_key,
            &self.credentials.region,
            self.amz_date,
        );
        headers.push(("Authorization".into(), authorization));
        HttpRequest {
            method: method.into(),
            url,
            headers,
            body,
            timeout: std::time::Duration::from_secs(S3_WIPE_TIMEOUT_SECONDS),
        }
    }
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let value = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(TABLE[((value >> 18) & 63) as usize] as char);
        out.push(TABLE[((value >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn credentials() -> S3Credentials {
        S3Credentials {
            endpoint: "https://s3.example".into(),
            access_key_id: "ACCESS".into(),
            secret_access_key: "SECRET".into(),
            session_token: "TOKEN".into(),
            region: "us-east-1".into(),
        }
    }

    #[test]
    fn canonical_values_preserve_slashes_and_sort_query() {
        assert_eq!(canonical_uri("bucket", Some("a/b c")), "/bucket/a/b%20c");
        assert_eq!(
            canonical_query(&[("b".into(), "x y".into()), ("a".into(), "".into())]),
            "a=&b=x%20y"
        );
        assert_eq!(normalize_header_value(" a\t b \n c "), "a b c");
    }

    #[test]
    fn debug_redacts_s3_values() {
        let text = format!("{:?}", credentials());
        assert!(!text.contains("ACCESS") && !text.contains("SECRET") && !text.contains("TOKEN"));
    }
}
