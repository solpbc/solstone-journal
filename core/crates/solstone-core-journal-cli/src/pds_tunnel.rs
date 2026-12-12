// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{error, field, random};
use base64::Engine;
use ring::hmac;
use solstone_core_mcp_endpoint::pds::{OwnerTunnel, public_address};
use std::{io, time::Duration};
use ureq::unversioned::{
    resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
    transport::{DefaultConnector, NextTimeout},
};

#[derive(Debug)]
struct PublicOnly;

impl Resolver for PublicOnly {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let addrs = DefaultResolver::default().resolve(uri, config, timeout)?;
        if addrs.iter().any(|addr| !public_address(addr.ip())) {
            return Err(ureq::Error::HostNotFound);
        }
        Ok(addrs)
    }
}

pub(super) fn validate(host: &str, port: &str) -> io::Result<u16> {
    if crate::pds_policy::external_domain(host).as_deref() != Some(host) {
        return Err(error("invalid_tunnel_host"));
    }
    port.parse::<u16>()
        .ok()
        .filter(|p| *p > 0)
        .ok_or_else(|| error("invalid_port"))
}

pub(super) fn verify(host: &str, secret: &str, live: bool) -> io::Result<()> {
    let nonce = random()?;
    let agent = ureq::Agent::with_parts(
        solstone_core_https::agent_config()
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(12)))
            .build(),
        DefaultConnector::default(),
        PublicOnly,
    );
    let path = if live {
        format!("/xrpc/com.atproto.server.describeServer?solstone_probe={nonce}")
    } else {
        format!("/.well-known/solstone-pds/{nonce}")
    };
    let mut response = agent
        .get(format!("https://{host}{path}"))
        .call()
        .map_err(|e| match e {
            ureq::Error::Rustls(rustls::Error::InvalidCertificate(_)) => {
                error("outside_wrong_certificate")
            }
            _ => error("outside_unreachable"),
        })?;
    if response.status() != 200 {
        return Err(error("outside_unreachable"));
    }
    if live {
        let tag = response
            .headers()
            .get("solstone-pds-proof")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| super::STANDARD.decode(v).ok())
            .ok_or_else(|| error("outside_wrong_listener"))?;
        let body = response
            .body_mut()
            .with_config()
            .limit(65536)
            .read_to_vec()
            .map_err(|_| error("outside_unreachable"))?;
        return verify_live(host, secret, &nonce, &tag, &body);
    }
    let tag = response
        .body_mut()
        .with_config()
        .limit(64)
        .read_to_vec()
        .map_err(|_| error("outside_unreachable"))?;
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    hmac::verify(&key, format!("{host}/{nonce}").as_bytes(), &tag)
        .map_err(|_| error("outside_wrong_listener"))
}

pub(super) async fn checked(host: &str, port: u16, secret: String) -> io::Result<OwnerTunnel> {
    let listener = OwnerTunnel::bind(host, port, secret.as_bytes()).await?;
    let host = host.to_owned();
    listener
        .check(async move {
            tokio::task::spawn_blocking(move || verify(&host, &secret, false))
                .await
                .map_err(io::Error::other)?
        })
        .await?;
    Ok(listener)
}

pub(super) fn preflight(host: &str, port: &str) -> io::Result<String> {
    let port = validate(host, port)?;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(checked(host, port, random()?))?;
    Ok("outside_ok\n".into())
}

pub(super) fn active(client: &super::Local, host: &str) -> io::Result<()> {
    verify(host, field(&client.credentials, "tunnel")?, true)
}

fn verify_live(host: &str, secret: &str, nonce: &str, tag: &[u8], body: &[u8]) -> io::Result<()> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    hmac::verify(&key, format!("live/{host}/{nonce}").as_bytes(), tag)
        .map_err(|_| error("outside_wrong_listener"))?;
    let description: serde_json::Value =
        serde_json::from_slice(body).map_err(|_| error("unexpected_pds"))?;
    if description["did"] != format!("did:web:{host}") || description["inviteCodeRequired"] != true
    {
        return Err(error("unexpected_pds"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn active_proof_is_fresh_and_bound_to_the_served_pds() {
        let secret = "a".repeat(64);
        let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
        let tag = hmac::sign(&key, b"live/pds.example.org/current");
        let valid = br#"{"did":"did:web:pds.example.org","inviteCodeRequired":true}"#;
        let check = |token: &str, nonce: &str, body: &[u8]| {
            verify_live("pds.example.org", token, nonce, tag.as_ref(), body)
        };
        check(&secret, "current", valid).unwrap();
        assert!(check("other", "current", valid).is_err());
        assert!(check(&secret, "previous", valid).is_err());
        assert!(
            check(
                &secret,
                "current",
                br#"{"did":"did:web:other.example.org","inviteCodeRequired":true}"#
            )
            .is_err()
        );
        assert!(
            check(
                &secret,
                "current",
                br#"{"did":"did:web:pds.example.org","inviteCodeRequired":false}"#
            )
            .is_err()
        );
        assert!(check(&secret, "current", b"").is_err());
    }
    #[test]
    fn tunnel_and_managed_names_do_not_overlap() {
        assert_eq!(validate("pds.example.org", "8123").unwrap(), 8123);
        for host in [
            "localhost",
            "127.0.0.1",
            "example.localhost",
            "solstone.me",
            "abcdefgh.solstone.me",
            "owner.example.org:443",
            "https://owner.example.org",
        ] {
            assert!(validate(host, "8123").is_err(), "{host}");
        }
        assert!(validate("pds.example.org", "0").is_err());
    }
}
