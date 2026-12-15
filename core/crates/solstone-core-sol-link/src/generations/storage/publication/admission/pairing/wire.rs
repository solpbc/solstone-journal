// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Single requests on the restricted SPL/2 pairing mux.
use super::HomeError;
use crate::pairing_identity::{CeremonyPairingIdentity, validate_ceremony_pairing_identity};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use spl_home::HomeError::Closed;

type Decode<T> = Result<Option<T>, HomeError>;

pub(super) struct Request {
    pub csr: Vec<u8>,
    pub label: String,
    pub hints: CeremonyPairingIdentity,
}

// The mux bounds the total request. No content-length ambiguity or surplus.
fn post<'a>(wire: &'a [u8], line: &str) -> Decode<&'a [u8]> {
    const HEAD_LIMIT: usize = 16_384;
    let Some(end) = wire.windows(4).position(|w| w == b"\r\n\r\n") else {
        // At most three bytes of the delimiter may already be buffered.
        if wire.len() > HEAD_LIMIT + 3 {
            return Err(Closed);
        }
        return Ok(None);
    };
    if end > HEAD_LIMIT {
        return Err(Closed);
    }
    let mut lines = std::str::from_utf8(&wire[..end])
        .map_err(|_| Closed)?
        .split("\r\n");
    if lines.next() != Some(line) {
        return Err(Closed);
    }
    let mut size = None;
    for field in lines {
        let (name, value) = field.split_once(':').ok_or(Closed)?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_\x60|~".contains(&b))
            || value.bytes().any(|b| b.is_ascii_control() && b != b'\t')
            || name.eq_ignore_ascii_case("transfer-encoding")
        {
            return Err(Closed);
        }
        if name.eq_ignore_ascii_case("content-length") {
            let value = value.trim_ascii();
            if size.is_some() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(Closed);
            }
            size = Some(value.parse::<usize>().map_err(|_| Closed)?);
        }
    }
    let size = size.ok_or(Closed)?;
    let body = &wire[end + 4..];
    if size == 0 || size > spl_core::mux::INITIAL_WINDOW / 2 - end - 4 || body.len() > size {
        return Err(Closed);
    }
    Ok((body.len() == size).then_some(body))
}

pub(super) fn issuance(wire: &[u8]) -> Decode<Request> {
    let Some(body) = post(wire, "POST /app/network/pair HTTP/1.1")? else {
        return Ok(None);
    };
    if body.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Closed);
    }
    let request: spl_core::PairRequest = serde_json::from_slice(body).map_err(|_| Closed)?;
    let mut lines = request.csr.trim_ascii().lines();
    if lines.next() != Some("-----BEGIN CERTIFICATE REQUEST-----")
        || lines.next_back() != Some("-----END CERTIFICATE REQUEST-----")
    {
        return Err(Closed);
    }
    let csr = STANDARD
        .decode(lines.collect::<String>())
        .map_err(|_| Closed)?;
    if csr.is_empty() || csr.len() > u16::MAX as usize {
        return Err(Closed);
    }
    Ok(Some(Request {
        csr,
        label: request.device_label,
        hints: validate_ceremony_pairing_identity(&request.additional_fields),
    }))
}

pub(super) fn commit(wire: &[u8]) -> Decode<[u8; 33]> {
    post(wire, "POST /app/network/pair/commit HTTP/1.1")?
        .map(|b| b.try_into().map_err(|_| Closed))
        .transpose()
}

pub(super) fn reply(leaf: &[u8]) -> Vec<u8> {
    let mut pem = String::from("-----BEGIN CERTIFICATE-----\n");
    for part in STANDARD.encode(leaf).as_bytes().chunks(64) {
        pem.push_str(std::str::from_utf8(part).expect("base64"));
        pem.push('\n');
    }
    pem.push_str("-----END CERTIFICATE-----\n");
    let body=serde_json::json!({"client_cert":pem,"cid":format!("sha256:{}",spl_core::ca::sha256_hex(leaf))}).to_string();
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;

    #[test]
    fn delimiter_splits_have_the_same_header_bound() {
        let base = "POST /app/network/pair HTTP/1.1";
        let prefix = format!("{base}\r\nContent-Length: 1\r\nX: ");
        for end in [16384, 16385] {
            let raw = format!("{prefix}{}\r\n\r\nx", "a".repeat(end - prefix.len()));
            for n in 0..4 {
                let partial = post(&raw.as_bytes()[..end + n], base);
                if end == 16384 {
                    assert!(partial.unwrap().is_none());
                } else {
                    assert!(!matches!(partial, Ok(Some(_))));
                }
            }
            assert_eq!(
                matches!(post(raw.as_bytes(), base), Ok(Some(b"x"))),
                end == 16384
            );
        }
    }

    #[test]
    fn one_exact_post_and_independent_optional_hints() {
        for (name, platform) in [
            (serde_json::json!("Desk"), serde_json::json!(42)),
            (serde_json::json!(false), serde_json::json!("linux")),
        ] {
            let payload=serde_json::json!({"csr":"-----BEGIN CERTIFICATE REQUEST-----\nYWJj\n-----END CERTIFICATE REQUEST-----\n","device_label":"Phone","platform":platform,"client_label":name}).to_string();
            let post = format!(
                "POST /app/network/pair HTTP/1.1\r\nContent-Length: {}\r\n\r\n{payload}",
                payload.len()
            );
            for n in 0..post.len() {
                assert!(issuance(&post.as_bytes()[..n]).unwrap().is_none());
            }
            let request = issuance(post.as_bytes()).unwrap().unwrap();
            assert_eq!(request.hints.platform.is_some(), platform.is_string());
            assert_eq!(request.hints.client_label.is_some(), name.is_string());
            for bad in [
                post.replace("POST", "GET"),
                post.replace("/pair ", "/pair?token=x "),
                post.replace("/network/", "/link/"),
                post.replace("HTTP/1.1", "HTTP/1.1\r\ncontent-length: 1"),
                post.replace("HTTP/1.1", "HTTP/1.1\r\nTransfer-Encoding: chunked"),
                post.replace("YWJj", "----"),
                format!("{post}x"),
            ] {
                assert!(issuance(bad.as_bytes()).is_err());
            }
        }
        for n in [32, 33, 34] {
            let bytes = format!(
                "POST /app/network/pair/commit HTTP/1.1\r\nContent-Length: {n}\r\n\r\n{}",
                "x".repeat(n)
            );
            assert_eq!(matches!(commit(bytes.as_bytes()), Ok(Some(_))), n == 33);
            assert!(issuance(bytes.as_bytes()).is_err());
        }
    }
}
