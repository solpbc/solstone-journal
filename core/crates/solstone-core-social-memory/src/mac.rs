// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-read authentication of space commits and records. The writer's public
//! KEM key comes from the resolved DID document, never from the response.

use crate::record_content::decode_bytes;
use crate::space::SpaceError;
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use hkdf::Hkdf;
use hmac::{Hmac, Mac as _};
use p256::{
    PublicKey, SecretKey,
    elliptic_curve::{sec1::ToSec1Point, zeroize::Zeroize},
};
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::Value;
use sha2::Sha256;
use solstone_core_oauth::ssrf::HttpResponse;
use std::collections::BTreeMap;

const KEM: &[u8] = b"KEM\x00\x10";
const SUITE: &[u8] = b"HPKE\x00\x10\x00\x01\xff\xff";
pub const COMMIT: &str = "atproto-space-commit";
pub const RECORD: &str = "atproto-space-record";
const BAD: SpaceError = SpaceError::Malformed("space MAC");

fn extract(id: &[u8], salt: &[u8], label: &[u8], ikm: &[u8]) -> [u8; 32] {
    Hkdf::<Sha256>::extract(Some(salt), &[b"HPKE-v1", id, label, ikm].concat())
        .0
        .into()
}

fn expand(id: &[u8], prk: &[u8], label: &[u8], info: &[u8]) -> Result<[u8; 32], SpaceError> {
    let mut output = [0; 32];
    Hkdf::<Sha256>::from_prk(prk)
        .map_err(|_| BAD)?
        .expand(&[b"\x00\x20HPKE-v1", id, label, info].concat(), &mut output)
        .map_err(|_| BAD)?;
    Ok(output)
}

pub struct Challenge {
    key: [u8; 32],
    share: String,
    profile: &'static str,
}

impl Drop for Challenge {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

fn split_sf_top_level(input: &str, sep: u8) -> Result<Vec<&str>, SpaceError> {
    let mut parts = Vec::new();
    let bytes = input.as_bytes();
    let mut start = 0;
    let mut in_quotes = false;
    let mut escaped = false;
    let mut parens = 0usize;
    let mut in_bytes = false;
    for (idx, &b) in bytes.iter().enumerate() {
        if in_quotes {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_quotes = false;
            }
            continue;
        }
        if in_bytes {
            if b == b':' {
                in_bytes = false;
            }
            continue;
        }
        match b {
            b'"' => in_quotes = true,
            b':' => in_bytes = true,
            b'(' => parens += 1,
            b')' => {
                parens = parens.checked_sub(1).ok_or(BAD)?;
            }
            c if c == sep && parens == 0 => {
                parts.push(input[start..idx].trim_matches([' ', '\t']));
                start = idx + 1;
            }
            _ => {}
        }
    }
    if in_quotes || in_bytes || parens != 0 {
        return Err(BAD);
    }
    parts.push(input[start..].trim_matches([' ', '\t']));
    Ok(parts)
}

fn parse_sf_dict(input: &str) -> Result<Vec<(&str, &str)>, SpaceError> {
    let mut entries = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for raw in split_sf_top_level(input, b',')? {
        if raw.is_empty() {
            return Err(BAD);
        }
        let (key, val) = raw.split_once('=').ok_or(BAD)?;
        if key.is_empty() || !seen.insert(key) {
            return Err(BAD);
        }
        entries.push((key, val));
    }
    Ok(entries)
}

fn decode_sf_bytes(raw: &str) -> Result<Vec<u8>, SpaceError> {
    let encoded = raw
        .strip_prefix(':')
        .and_then(|s| s.strip_suffix(':'))
        .ok_or(BAD)?;
    STANDARD
        .decode(encoded)
        .or_else(|_| STANDARD_NO_PAD.decode(encoded))
        .map_err(|_| BAD)
}

impl Challenge {
    pub fn new(author: &str, profile: &'static str) -> Result<Self, SpaceError> {
        let mut bytes = [0u8; 32];
        let rng = SystemRandom::new();
        let secret = loop {
            rng.fill(&mut bytes).map_err(|_| BAD)?;
            if let Ok(key) = SecretKey::from_slice(&bytes) {
                bytes.zeroize();
                break key;
            }
        };
        Self::with_secret(author, profile, &secret)
    }

    fn with_secret(
        author: &str,
        profile: &'static str,
        secret: &SecretKey,
    ) -> Result<Self, SpaceError> {
        let encoded = author
            .strip_prefix("did:key:z")
            .filter(|s| s.len() < 64)
            .ok_or(BAD)?;
        let compressed = bs58::decode(encoded).into_vec().map_err(|_| BAD)?;
        let bytes = compressed
            .strip_prefix(&[0x80, 0x24])
            .filter(|b| b.len() == 33)
            .ok_or(BAD)?;
        let public = PublicKey::from_sec1_bytes(bytes).map_err(|_| BAD)?;
        let eph = secret.public_key();
        let share = format!(
            "did:key:z{}",
            bs58::encode([&[0x80, 0x24][..], eph.to_sec1_point(true).as_bytes()].concat())
                .into_string()
        );
        let context = [
            eph.to_sec1_point(false).as_bytes(),
            public.to_sec1_point(false).as_bytes(),
        ]
        .concat();
        let dh = secret.diffie_hellman(&public);
        let prk = extract(KEM, &[], b"eae_prk", dh.raw_secret_bytes());
        let kem = expand(KEM, &prk, b"shared_secret", &context)?;
        let context = [
            &[0][..],
            &extract(SUITE, &[], b"psk_id_hash", &[]),
            &extract(SUITE, &[], b"info_hash", b"atproto-mac"),
        ]
        .concat();
        let exp = expand(
            SUITE,
            &extract(SUITE, &kem, b"secret", &[]),
            b"exp",
            &context,
        )?;
        let key = expand(SUITE, &exp, b"sec", &[])?;
        Ok(Self {
            key,
            share,
            profile,
        })
    }

    fn params(&self) -> String {
        format!(
            "(\"{}\";sf);keyid=\"{}\";tag=\"{}\"",
            self.profile, self.share, self.profile
        )
    }
    pub fn request(&self) -> String {
        format!("mac={}", self.params())
    }

    fn match_signature_input<'a>(
        &self,
        header_value: &'a str,
    ) -> Result<(&'a str, &'a str), SpaceError> {
        let expected_inner = format!("\"{}\";sf", self.profile);
        let expected_tag = format!("\"{}\"", self.profile);
        let expected_keyid = format!("\"{}\"", self.share);
        let mut matched: Option<(&'a str, &'a str)> = None;
        for (label, params) in parse_sf_dict(header_value)? {
            let Some(after_open) = params.strip_prefix('(') else {
                continue;
            };
            let Some((inner, tail)) = after_open.split_once(')') else {
                return Err(BAD);
            };
            let mut tag = None;
            let mut keyid = None;
            let mut alg = None;
            let param_parts = if let Some(rest) = tail.strip_prefix(';') {
                split_sf_top_level(rest, b';')?
            } else if tail.is_empty() {
                Vec::new()
            } else {
                return Err(BAD);
            };
            for part in param_parts {
                let Some((k, v)) = part.split_once('=') else {
                    continue;
                };
                let slot = match k {
                    "tag" => Some(&mut tag),
                    "keyid" => Some(&mut keyid),
                    "alg" => Some(&mut alg),
                    _ => None,
                };
                if let Some(slot) = slot
                    && slot.replace(v).is_some()
                {
                    return Err(BAD);
                }
            }
            if tag == Some(expected_tag.as_str()) {
                if inner.trim_matches([' ', '\t']) != expected_inner
                    || keyid != Some(expected_keyid.as_str())
                    || alg.is_some_and(|a| a != "\"hmac-sha256\"")
                    || matched.is_some()
                {
                    return Err(BAD);
                }
                matched = Some((label, params));
            }
        }
        matched.ok_or(BAD)
    }

    fn verify(&self, res: &HttpResponse, expected: &[(&str, String)]) -> Result<(), SpaceError> {
        let header = |name: &str| -> Result<String, SpaceError> {
            let values = res.headers_named(name);
            if values.is_empty() {
                return Err(BAD);
            }
            Ok(values.join(", "))
        };
        let sig_input_header = header("signature-input")?;
        let (label, params) = self.match_signature_input(&sig_input_header)?;
        let sig_header = header("signature")?;
        let sig_raw = parse_sf_dict(&sig_header)?
            .into_iter()
            .find_map(|(k, v)| (k == label).then_some(v))
            .ok_or(BAD)?;
        let tag = decode_sf_bytes(sig_raw)?;
        // The fields in these two profiles contain only integers, byte
        // sequences and quoted identifiers. Verify each parsed member once
        // and reserialize in the received order for the RFC 9421 sf base.
        let expected: BTreeMap<_, _> = expected.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let mut remaining = expected;
        let profile_header = header(self.profile)?;
        let mut members = Vec::new();
        for (k, v) in parse_sf_dict(&profile_header)? {
            let want = remaining.remove(k).ok_or(BAD)?;
            let canonical = if want.starts_with(':') && want.ends_with(':') {
                let got = decode_sf_bytes(v)?;
                let want_bytes = decode_sf_bytes(want)?;
                if got != want_bytes {
                    return Err(BAD);
                }
                format!("{k}={want}")
            } else {
                if v != want {
                    return Err(BAD);
                }
                format!("{k}={v}")
            };
            members.push(canonical);
        }
        if !remaining.is_empty() {
            return Err(BAD);
        }
        let base = format!(
            "\"{}\";sf: {}\n\"@signature-params\": {}",
            self.profile,
            members.join(", "),
            params
        );
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.key).map_err(|_| BAD)?;
        mac.update(base.as_bytes());
        mac.verify_slice(&tag).map_err(|_| BAD)
    }

    pub fn verify_commit(
        &self,
        res: &HttpResponse,
        commit: &Value,
        space: &str,
        repo: &str,
    ) -> Result<[u8; 32], SpaceError> {
        if self.profile != COMMIT
            || commit["repo"] != repo
            || commit["space"] != space
            || commit["ver"] != 1
        {
            return Err(BAD);
        }
        let rev = commit["rev"].as_str().filter(|s| tid(s)).ok_or(BAD)?;
        let data = decode_bytes(&commit["data"])?;
        let data: [u8; 32] = data.try_into().map_err(|_| BAD)?;
        self.verify(
            res,
            &[
                ("ver", "1".into()),
                ("repo", format!("\"{repo}\"")),
                ("space", format!("\"{space}\"")),
                ("rev", format!("\"{rev}\"")),
                ("data", format!(":{}:", STANDARD.encode(data))),
            ],
        )?;
        Ok(data)
    }

    pub fn verify_record(
        &self,
        res: &HttpResponse,
        uri: &str,
        cid: &str,
    ) -> Result<(), SpaceError> {
        if self.profile != RECORD {
            return Err(BAD);
        }
        self.verify(
            res,
            &[("uri", format!("\"{uri}\"")), ("cid", format!("\"{cid}\""))],
        )
    }
}

pub(crate) use crate::record_content::tid;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upstream_reader_verifies_commit_and_record() {
        let v: Value =
            serde_json::from_str(include_str!("../tests/fixtures/spaces-alpha/vectors.json"))
                .unwrap();
        for (name, profile) in [
            ("listRepoOps", COMMIT),
            ("getRecord", RECORD),
            ("getRepo", COMMIT),
        ] {
            let m = &v[name]["mac"];
            let mut scalar = [0u8; 32];
            for (i, chunk) in m["ephemeralScalarHex"]
                .as_str()
                .unwrap()
                .as_bytes()
                .chunks_exact(2)
                .enumerate()
            {
                scalar[i] = u8::from_str_radix(std::str::from_utf8(chunk).unwrap(), 16).unwrap();
            }
            let c = Challenge::with_secret(
                v["writerKem"]["didKey"].as_str().unwrap(),
                profile,
                &SecretKey::from_slice(&scalar).unwrap(),
            )
            .unwrap();
            assert_eq!(c.request(), m["acceptSignature"]);
            assert_eq!(crate::record::hex(&c.key), m["exporterHex"]);
            for field in ["responseHeaders", "equivalentHeaders"] {
                let response = HttpResponse {
                    status: 200,
                    body: Vec::new(),
                    headers: m[field]
                        .as_object()
                        .unwrap()
                        .iter()
                        .map(|(k, v)| (k.clone(), v.as_str().unwrap().into()))
                        .collect(),
                };
                if profile == RECORD {
                    let r = &v[name]["response"];
                    c.verify_record(
                        &response,
                        r["uri"].as_str().unwrap(),
                        r["cid"].as_str().unwrap(),
                    )
                    .unwrap();
                } else {
                    let hash = c
                        .verify_commit(
                            &response,
                            &v["listRepoOps"]["response"]["commit"],
                            v["space"].as_str().unwrap(),
                            v["repo"].as_str().unwrap(),
                        )
                        .unwrap();
                    if name == "getRepo" {
                        let mut response = response;
                        response.body = STANDARD
                            .decode(v[name]["starBase64"].as_str().unwrap())
                            .unwrap();
                        let parse = |response: &HttpResponse| {
                            crate::archive::star(
                                response,
                                &c,
                                v["space"].as_str().unwrap(),
                                v["repo"].as_str().unwrap(),
                            )
                        };
                        let writer = parse(&response).unwrap();
                        let mut folded = crate::archive::Writer::default();
                        for op in v["listRepoOps"]["response"]["ops"].as_array().unwrap() {
                            folded.apply(op).unwrap();
                        }
                        folded.check_hash(&hash).unwrap();
                        assert_eq!(writer.entries.len(), folded.entries.len());
                        for (path, entry) in folded.entries {
                            assert_eq!(entry.cid, writer.entries[&path].cid);
                            assert_eq!(entry.value, writer.entries[&path].value);
                        }
                        response.body.push(0);
                        assert!(parse(&response).is_err());
                    }
                }
            }
        }
    }

    #[test]
    fn verify_accepts_alternate_label_extra_signatures_alg_param_and_repeated_headers() {
        let mut scalar = [0u8; 32];
        scalar[31] = 7;
        let writer_secret = SecretKey::from_slice(&scalar).unwrap();
        let writer_did = format!(
            "did:key:z{}",
            bs58::encode(
                [
                    &[0x80, 0x24][..],
                    writer_secret.public_key().to_sec1_point(true).as_bytes(),
                ]
                .concat()
            )
            .into_string()
        );
        let challenge = Challenge::with_secret(&writer_did, RECORD, &writer_secret).unwrap();
        let uri = "at:space/did:plc:alice/app.solstone.memory.shared/3n2wamhgx6k2n/did:plc:alice/app.solstone.memory.experience/3n2wamhgx6k2o";
        let cid = "bafyreigzgrhazmmij5kv2t4g5mbs3z2dpuufjvbf3ix7e4liphntcntog4";
        let params = format!(
            "(\"{RECORD}\";sf);alg=\"hmac-sha256\";keyid=\"{}\";tag=\"{RECORD}\"",
            challenge.share
        );
        let base = format!(
            "\"{RECORD}\";sf: uri=\"{uri}\", cid=\"{cid}\"\n\"@signature-params\": {params}"
        );
        let mut mac = Hmac::<Sha256>::new_from_slice(&challenge.key).unwrap();
        mac.update(base.as_bytes());
        let tag = STANDARD_NO_PAD.encode(mac.finalize().into_bytes());
        let response = HttpResponse {
            status: 200,
            body: Vec::new(),
            headers: vec![
                (
                    "Signature-Input".into(),
                    "other=(\"@status\");tag=\"other\"".into(),
                ),
                ("Signature-Input".into(), format!("s1={params}")),
                ("Signature".into(), "other=:AAAA:".into()),
                ("Signature".into(), format!("s1=:{tag}:")),
                (RECORD.into(), format!("uri=\"{uri}\"")),
                (RECORD.into(), format!("cid=\"{cid}\"")),
            ],
        };
        challenge.verify_record(&response, uri, cid).unwrap();
    }
}
