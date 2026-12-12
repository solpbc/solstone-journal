// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Local ingress for a TLS terminator operated by the owner. Only a
//! host-bound challenge is available until the public route checks out.

use super::{DEADLINE, Destination, forward_prepared, prepare};
use axum::body::Body;
use base64::Engine;
use hyper::{Method, Request, Response, body::Incoming, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use ring::hmac;
use std::{
    io,
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
};
use tokio::{net::TcpListener, sync::watch, task::JoinSet, time::timeout};

pub fn public_address(ip: IpAddr) -> bool {
    if let IpAddr::V6(v6) = ip {
        let first = v6.segments()[0];
        if !(0x2000..0x4000).contains(&first) || first == 0x2002 {
            return false;
        }
    }
    crate::oauth::cimd::classify_unusable_ip(ip).is_none()
}

pub struct OwnerTunnel {
    listener: TcpListener,
    host: String,
    proof: Arc<hmac::Key>,
}

impl OwnerTunnel {
    pub async fn bind(host: &str, port: u16, secret: &[u8]) -> io::Result<Self> {
        if host == "solstone.me"
            || host.ends_with(".solstone.me")
            || !host.contains('.')
            || host
                .bytes()
                .any(|b| !matches!(b,b'a'..=b'z'|b'0'..=b'9'|b'-'|b'.'))
            || secret.len() < 32
        {
            return Err(io::Error::other("invalid_endpoint"));
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
        Ok(Self {
            listener,
            host: host.to_owned(),
            proof: Arc::new(hmac::Key::new(hmac::HMAC_SHA256, secret)),
        })
    }

    // Run the caller's HTTPS check while answering only its challenge.
    // Do not let a preflight connection carry a subsequent live request.
    pub async fn check(&self, check: impl Future<Output = io::Result<()>>) -> io::Result<()> {
        tokio::select! {
            result=check=>result,
            result=self.listen(None)=>result,
        }
    }

    pub async fn serve(
        &self,
        port: u16,
        keys: (&str, &str, &str),
        mut stop: watch::Receiver<bool>,
    ) -> io::Result<()> {
        let target = Arc::new(Destination::new(&self.host, port, keys.0, keys.1, keys.2)?);
        timeout(DEADLINE, target.connect()).await??;
        tokio::select! {
            _=stop.changed()=>Ok(()),
            result=self.listen(Some(target))=>result,
        }
    }

    async fn listen(&self, target: Option<Arc<Destination>>) -> io::Result<()> {
        let mut tasks = JoinSet::new();
        let (_guard, cancel) = watch::channel(());
        let route = Arc::new(Route {
            host: self.host.clone(),
            proof: self.proof.clone(),
            target,
            cancel,
        });
        loop {
            tokio::select! {
                Some(_) = tasks.join_next() => {},
                accepted = self.listener.accept(), if tasks.len() < 32 => {
                    let (socket, peer) = accepted?;
                    if peer.ip().is_loopback() {
                        tasks.spawn(route.clone().accept(socket));
                    }
                }
            }
        }
    }
}

struct Route {
    host: String,
    proof: Arc<hmac::Key>,
    target: Option<Arc<Destination>>,
    cancel: watch::Receiver<()>,
}

impl Route {
    async fn accept(self: Arc<Self>, socket: tokio::net::TcpStream) {
        let _ = hyper::server::conn::http1::Builder::new()
            .timer(TokioTimer::new())
            .header_read_timeout(DEADLINE)
            .keep_alive(self.target.is_some())
            .max_buf_size(65536)
            .serve_connection(
                TokioIo::new(socket),
                service_fn(move |req| self.clone().respond(req)),
            )
            .with_upgrades()
            .await;
    }

    async fn respond(self: Arc<Self>, mut req: Request<Incoming>) -> io::Result<Response<Body>> {
        let reject = || {
            Response::builder()
                .status(404)
                .header("cache-control", "no-store")
                .body(Body::empty())
                .map_err(io::Error::other)
        };
        // Never grant loopback privileges to an untrusted forwarded request.
        let ip = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
        let Ok(upgrade) = prepare(&mut req, &self.host, ip) else {
            return reject();
        };
        if let Some(nonce) = req.uri().path().strip_prefix("/.well-known/solstone-pds/") {
            if req.method() != Method::GET
                || nonce.len() != 64
                || !nonce.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return reject();
            }
            let tag = hmac::sign(&self.proof, format!("{}/{nonce}", self.host).as_bytes());
            return Response::builder()
                .header("cache-control", "no-store")
                .body(Body::from(tag.as_ref().to_vec()))
                .map_err(io::Error::other);
        }
        let Some(target) = &self.target else {
            return reject();
        };
        // Prove the same origin also forwards XRPC to the live helper.
        // Never use the preflight MAC as an account-publication proof.
        let proof = if req.method() == Method::GET
            && req.uri().path() == "/xrpc/com.atproto.server.describeServer"
        {
            req.uri()
                .query()
                .and_then(|q| q.strip_prefix("solstone_probe="))
                .filter(|n| n.len() == 64 && n.bytes().all(|b| b.is_ascii_hexdigit()))
                .map(|n| hmac::sign(&self.proof, format!("live/{}/{n}", self.host).as_bytes()))
        } else {
            None
        };
        let mut response =
            forward_prepared(req, target.clone(), self.cancel.clone(), upgrade).await?;
        response.headers_mut().remove("solstone-pds-proof");
        if let Some(tag) = proof
            && response.status() == 200
        {
            let value = base64::engine::general_purpose::STANDARD.encode(tag.as_ref());
            response.headers_mut().insert(
                "solstone-pds-proof",
                value.parse().map_err(io::Error::other)?,
            );
        }
        Ok(response.map(Body::new))
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod network_tests {
    use super::*;

    #[tokio::test]
    async fn preflight_proves_the_selected_listener_and_nothing_else() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        async fn request(address: std::net::SocketAddr, host: &str, path: &str) -> Vec<u8> {
            let mut socket = tokio::net::TcpStream::connect(address).await.unwrap();
            socket
                .write_all(
                    format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .await
                .unwrap();
            let mut bytes = vec![];
            socket.read_to_end(&mut bytes).await.unwrap();
            bytes
        }
        let host = "pds.example.org";
        let secret = [17u8; 32];
        let listener = OwnerTunnel::bind(host, 0, &secret).await.unwrap();
        let address = listener.listener.local_addr().unwrap();
        assert!(address.ip().is_loopback());
        let nonce = "a".repeat(64);
        let path = format!("/.well-known/solstone-pds/{nonce}");
        timeout(
            DEADLINE,
            listener.check(async {
                for (name, url) in [
                    ("other.example.org", path.as_str()),
                    (host, "/app/backup/status"),
                    (host, "/xrpc/com.atproto.server.describeServer"),
                    (host, "/.well-known/solstone-pds/bad"),
                ] {
                    assert!(
                        request(address, name, url)
                            .await
                            .starts_with(b"HTTP/1.1 404")
                    );
                }
                let bytes = request(address, host, &path).await;
                assert!(bytes.starts_with(b"HTTP/1.1 200"));
                let tag = &bytes[bytes.len() - 32..];
                let key = hmac::Key::new(hmac::HMAC_SHA256, &secret);
                let wrong = hmac::Key::new(hmac::HMAC_SHA256, &[2u8; 32]);
                let value = format!("{host}/{nonce}");
                assert!(hmac::verify(&key, value.as_bytes(), tag).is_ok());
                assert!(hmac::verify(&wrong, value.as_bytes(), tag).is_err());
                assert!(hmac::verify(&key, b"pds.example.org/stale", tag).is_err());
                Ok(())
            }),
        )
        .await
        .unwrap()
        .unwrap();
        drop(listener);
        assert!(tokio::net::TcpStream::connect(address).await.is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_internal_and_mapped_routes() {
        for addr in [
            "127.0.0.1",
            "::1",
            "::ffff:127.0.0.1",
            "169.254.169.254",
            "10.0.0.1",
            "fe80::1",
            "64:ff9b::7f00:1",
            "2002:7f00:1::",
        ] {
            assert!(!public_address(addr.parse().unwrap()), "{addr}");
        }
        assert!(public_address("1.1.1.1".parse().unwrap()));
    }
}
