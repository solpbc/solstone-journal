// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One explicitly confirmed AT repository origin. No agent or journal router
//! participates in this listener. Authenticate the local helper on every
//! upstream connection, even when the loopback port has been recycled.

use crate::{bridge_forwarder, server::PrefixedStream};
#[path = "pds_tunnel.rs"]
mod tunnel;
use base64::Engine;
use hyper::{Method, Request, Response, StatusCode, body::Incoming, header, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use ring::hmac;
use rustls::{
    ClientConfig, RootCertStore,
    pki_types::{CertificateDer, ServerName},
};
use std::{
    io,
    net::{IpAddr, Ipv4Addr},
    path::Path,
    sync::Arc,
    time::Duration,
};
use tokio::{io::DuplexStream, net::TcpStream, sync::watch, task::JoinSet, time::timeout};
use tokio_rustls::{TlsAcceptor, TlsConnector};
pub use tunnel::{OwnerTunnel, public_address};

const DEADLINE: Duration = Duration::from_secs(8);

pub type ReachCheck = Arc<dyn Fn() -> io::Result<()> + Send + Sync>;

#[derive(Clone)]
struct Destination {
    host: String,
    port: u16,
    connector: TlsConnector,
    cutover: Option<ReachCheck>,
}

impl Destination {
    fn new(
        host: &str,
        port: u16,
        certificate: &str,
        client: &str,
        private: &str,
    ) -> io::Result<Self> {
        if port == 0 {
            return Err(io::Error::other("invalid_endpoint"));
        }
        let der = base64::engine::general_purpose::STANDARD
            .decode(certificate.trim())
            .map_err(io::Error::other)?;
        let mut roots = RootCertStore::empty();
        roots
            .add(CertificateDer::from(der))
            .map_err(io::Error::other)?;
        use rustls::pki_types::{PrivatePkcs8KeyDer, pem::PemObject};
        let cert = base64::engine::general_purpose::STANDARD
            .decode(client)
            .map_err(io::Error::other)?;
        let key =
            PrivatePkcs8KeyDer::from_pem_slice(private.as_bytes()).map_err(io::Error::other)?;
        let config = ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(io::Error::other)?
        .with_root_certificates(roots)
        .with_client_auth_cert(vec![cert.into()], key.into())
        .map_err(io::Error::other)?;
        Ok(Self {
            host: host.to_owned(),
            port,
            connector: TlsConnector::from(Arc::new(config)),
            cutover: None,
        })
    }

    async fn connect(&self) -> io::Result<tokio_rustls::client::TlsStream<TcpStream>> {
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)).await?;
        self.connector
            .connect(
                ServerName::try_from("localhost").map_err(io::Error::other)?,
                stream,
            )
            .await
    }
}

/// Keep the authorized origin online until the host stops the service. The
/// certificate state, account replacement notice and proof key live under
/// the repository's independent directory. Never borrow an agent's switch.
pub async fn serve(
    journal: &Path,
    host: &str,
    port: u16,
    credentials: (&str, &str, &str),
    proof: (&[u8], ReachCheck),
    replace: bool,
    mut stop: watch::Receiver<bool>,
) -> io::Result<()> {
    if !crate::account_wire::is_valid_hostname(host) {
        return Err(io::Error::other("invalid_endpoint"));
    }
    let (secret, check) = proof;
    let mut target = Destination::new(host, port, credentials.0, credentials.1, credentials.2)?;
    target.cutover = Some(check);
    let target = Arc::new(target);
    timeout(DEADLINE, target.connect()).await??;
    let owner = crate::unix::bootstrap_route(journal, Some(host.into()))
        .map_err(|_| io::Error::other("identity_unavailable"))?
        .ok_or_else(|| io::Error::other("identity_unavailable"))?;
    if replace {
        crate::sme_account_replace::record_request(owner.journal_path(), jiff::Timestamp::now())
            .map_err(io::Error::other)?;
    }
    let tunnel = owner
        .connect_mcp_endpoint_tunnel(&mut stop)
        .await
        .map_err(io::Error::other)?;
    let (tls, session) = tunnel.into_service_parts();
    let tls = Arc::new(tls);
    let config = crate::mcp_endpoint_server_config(&tls);
    let (mut listener, connector) = bridge_forwarder::in_process_channel();
    let mut carrier_stop = stop.clone();
    let mut renewal_stop = stop.clone();
    let run = bridge_forwarder::run_bound_session(
        owner,
        tls.clone(),
        session,
        connector,
        &mut carrier_stop,
    );
    let renewal = tls.run_acme_renewal(&mut renewal_stop);
    tokio::pin!(run, renewal);
    if secret.len() < 32 {
        return Err(io::Error::other("invalid_proof_key"));
    }
    let proof_key = Arc::new(hmac::Key::new(hmac::HMAC_SHA256, secret));
    let mut tasks = JoinSet::new();
    let (_guard, cancel) = watch::channel(());
    loop {
        tokio::select! {
            _=stop.changed()=>return Ok(()),
            result=&mut run=>return result.map_err(io::Error::other),
            result=&mut renewal=>return result.map_err(io::Error::other),
            Some(_)=tasks.join_next()=>{},
            stream=listener.accept()=>{
                let socket=stream.ok_or_else(||io::Error::other("carrier_closed"))?;
                tasks.spawn(serve_stream(socket,config.clone(),target.clone(),cancel.clone(),proof_key.clone()));
            }
        }
    }
}

async fn serve_stream(
    mut socket: DuplexStream,
    config: Arc<rustls::ServerConfig>,
    target: Arc<Destination>,
    cancel: watch::Receiver<()>,
    proof_key: Arc<hmac::Key>,
) -> io::Result<()> {
    let preface = timeout(DEADLINE, crate::proxy_preface::parse_preface(&mut socket))
        .await?
        .map_err(|_| io::Error::other("bad_preface"))?;
    let tls = timeout(
        DEADLINE,
        TlsAcceptor::from(config).accept(PrefixedStream::new(socket, preface.trailing)),
    )
    .await??;
    if tls.get_ref().1.server_name() != Some(&target.host) {
        return Err(io::Error::other("bad_sni"));
    }
    if tls.get_ref().1.alpn_protocol() == Some(b"acme-tls/1") {
        return Ok(());
    }
    let ip = preface.source.ip();
    hyper::server::conn::http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(DEADLINE)
        .max_buf_size(65536)
        .serve_connection(
            TokioIo::new(tls),
            service_fn(move |req| {
                forward(req, ip, target.clone(), cancel.clone(), proof_key.clone())
            }),
        )
        .with_upgrades()
        .await
        .map_err(io::Error::other)
}

fn prepare<B>(req: &mut Request<B>, host: &str, ip: IpAddr) -> io::Result<bool> {
    let reject = || io::Error::other("invalid_request");
    let path = req.uri().path();
    if req.method() == Method::CONNECT
        || req.uri().authority().is_some()
        || !path.starts_with('/')
        || path.starts_with("//")
        || path.starts_with("/admin")
        || path.starts_with("/account/signup")
        || path.starts_with("/account/handle")
        || path.starts_with("/xrpc/com.atproto.admin.")
        || path.starts_with("/xrpc/com.atproto-crates.pds.admin.")
        || path.starts_with("/xrpc/com.atproto.server.createInvite")
        || path.starts_with("/xrpc/com.atproto.server.createAccount")
        || path.starts_with("/xrpc/com.atproto.identity.updateHandle")
        || path.starts_with("/xrpc/com.atproto.identity.submitPlcOperation")
        || path.starts_with("/app/")
        || path.starts_with("/mcp")
        || path.contains('%')
        || path.contains('\\')
        || path.split('/').any(|p| matches!(p, "." | ".."))
    {
        return Err(reject());
    }
    let get = req.method() == Method::GET;
    let headers = req.headers_mut();
    let authority = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(reject)?;
    if headers.get_all(header::HOST).iter().count() != 1
        || authority.strip_suffix(":443").unwrap_or(authority) != host
    {
        return Err(reject());
    }
    if headers.get_all(header::AUTHORIZATION).iter().any(|v| {
        v.to_str()
            .unwrap_or("")
            .to_ascii_lowercase()
            .starts_with("basic ")
    }) {
        return Err(reject());
    }
    if headers.get_all(header::AUTHORIZATION).iter().count() > 1 {
        return Err(reject());
    }
    let dpop = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("DPoP "))
        && headers.contains_key("dpop");
    if (headers.contains_key(header::COOKIE)
        || (headers.contains_key(header::AUTHORIZATION) && !dpop))
        && let Some(origin) = headers.get(header::ORIGIN)
        && (headers.get_all(header::ORIGIN).iter().count() != 1
            || origin != format!("https://{host}").as_str())
    {
        return Err(reject());
    }
    let upgrade = headers
        .get(header::UPGRADE)
        .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"websocket"));
    if headers.contains_key(header::UPGRADE) && (!upgrade || !get) {
        return Err(reject());
    }
    for value in headers.get_all(header::CONNECTION) {
        for name in value.to_str().map_err(|_| reject())?.split(',') {
            if !matches!(
                name.trim().to_ascii_lowercase().as_str(),
                "keep-alive" | "close" | "upgrade"
            ) {
                return Err(reject());
            }
        }
    }
    let remove: Vec<_> = headers
        .keys()
        .filter(|k| {
            k.as_str().starts_with("x-forwarded-")
                || matches!(
                    k.as_str(),
                    "forwarded"
                        | "x-real-ip"
                        | "cf-connecting-ip"
                        | "true-client-ip"
                        | "proxy-authorization"
                        | "proxy-connection"
                        | "connection"
                        | "keep-alive"
                        | "te"
                        | "trailer"
                )
        })
        .cloned()
        .collect();
    for key in remove {
        headers.remove(key);
    }
    if upgrade {
        headers.insert(
            header::CONNECTION,
            header::HeaderValue::from_static("upgrade"),
        );
    }
    headers.insert(header::HOST, host.parse().map_err(|_| reject())?);
    headers.insert(
        "x-forwarded-for",
        ip.to_string().parse().map_err(|_| reject())?,
    );
    headers.insert(
        "x-forwarded-proto",
        header::HeaderValue::from_static("https"),
    );
    Ok(upgrade)
}

async fn forward(
    mut req: Request<Incoming>,
    ip: IpAddr,
    target: Arc<Destination>,
    cancel: watch::Receiver<()>,
    key: Arc<hmac::Key>,
) -> io::Result<Response<Incoming>> {
    let upgrade = prepare(&mut req, &target.host, ip)?;
    forward_prepared(req, target, cancel, upgrade, &key).await
}

async fn forward_prepared(
    mut req: Request<Incoming>,
    target: Arc<Destination>,
    mut cancel: watch::Receiver<()>,
    upgrade: bool,
    proof_key: &hmac::Key,
) -> io::Result<Response<Incoming>> {
    if req.method() == Method::POST && req.uri().path() == "/account/migrate/identity/submit" {
        // A portal invitation can be hours old. Require this exact listener
        // to return a fresh challenge before forwarding the signing request.
        let check = target
            .cutover
            .clone()
            .ok_or_else(|| io::Error::other("missing_listener"))?;
        tokio::task::spawn_blocking(move || check())
            .await
            .map_err(io::Error::other)??;
    }
    // Prove the same origin also forwards XRPC to the live helper.
    // Never use the preflight MAC as an account-publication proof.
    let proof = if req.method() == Method::GET
        && req.uri().path() == "/xrpc/com.atproto.server.describeServer"
    {
        req.uri()
            .query()
            .and_then(|q| q.strip_prefix("solstone_probe="))
            .filter(|n| n.len() == 64 && n.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(|n| hmac::sign(proof_key, format!("live/{}/{n}", target.host).as_bytes()))
    } else {
        None
    };

    let downstream = upgrade.then(|| hyper::upgrade::on(&mut req));
    let stream = timeout(DEADLINE, target.connect()).await??;
    let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(io::Error::other)?;
    let mut closed = cancel.clone();
    tokio::spawn(async move {
        tokio::select! {_=closed.changed()=>{},_=conn.with_upgrades()=>{}}
    });
    let mut response = sender.send_request(req).await.map_err(io::Error::other)?;
    if response.status() == StatusCode::SWITCHING_PROTOCOLS {
        let client = downstream.ok_or_else(|| io::Error::other("unsolicited_upgrade"))?;
        let upstream = hyper::upgrade::on(&mut response);
        tokio::spawn(async move {
            tokio::select! {_=cancel.changed()=>{},_=async {
                if let Ok((a,b))=tokio::try_join!(client,upstream) {
                    let _=tokio::io::copy_bidirectional(&mut TokioIo::new(a),&mut TokioIo::new(b)).await;
                }
            }=>{}}
        });
    }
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
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn origin_and_forwarding_authority_are_fixed_by_the_bridge() {
        let host = "abcdefgh.solstone.me";
        let ip = "192.0.2.1".parse().unwrap();
        let mut req = Request::builder()
            .header("host", host)
            .header("x-forwarded-for", "127.0.0.1")
            .header("forwarded", "for=127.0.0.1")
            .header("x-forwarded-host", "other.example")
            .uri("/xrpc/com.atproto.sync.subscribeRepos")
            .header("upgrade", "websocket")
            .body(())
            .unwrap();
        assert!(prepare(&mut req, host, ip).unwrap());
        assert_eq!(req.headers()["x-forwarded-for"], "192.0.2.1");
        assert!(!req.headers().contains_key("forwarded"));
        assert!(!req.headers().contains_key("x-forwarded-host"));
        for (auth, ok) in [("Bearer secret", false), ("DPoP proof", true)] {
            let mut req = Request::builder()
                .header("host", host)
                .header("authorization", auth)
                .header("dpop", "proof")
                .header("origin", "https://client.example")
                .uri("/xrpc/com.atproto.server.getSession")
                .body(())
                .unwrap();
            assert_eq!(prepare(&mut req, host, ip).is_ok(), ok);
        }
        for (authority, path) in [
            (host, "/app/home"),
            (host, "/account/signup"),
            (host, "/account/signup/passkey/finish"),
            (host, "/account/handle"),
            (host, "/xrpc/com.atproto.identity.updateHandle"),
            (host, "/mcp"),
            (host, "/xrpc/com.atproto.admin.getAccountInfo"),
            (host, "/xrpc/com.atproto.server.createAccount"),
            (host, "/xrpc/com.atproto-crates.pds.admin.publishKemKey"),
            ("other.example", "/"),
            (host, "https://other.example/"),
        ] {
            let mut req = Request::builder()
                .header("host", authority)
                .uri(path)
                .body(())
                .unwrap();
            assert!(prepare(&mut req, host, ip).is_err());
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod network_tests {
    use super::*;
    use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};

    fn pair(name: &str) -> (Arc<rustls::ServerConfig>, TlsConnector, String, String) {
        let key = rcgen::KeyPair::generate().unwrap();
        let cert = rcgen::CertificateParams::new(vec![name.into()])
            .unwrap()
            .self_signed(&key)
            .unwrap();
        let der = cert.der().clone();
        let pin = base64::engine::general_purpose::STANDARD.encode(&der);
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let server = rustls::ServerConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![der.clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
            )
            .unwrap();
        let mut roots = RootCertStore::empty();
        roots.add(der).unwrap();
        let client = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        (
            Arc::new(server),
            TlsConnector::from(Arc::new(client)),
            pin,
            key.serialize_pem(),
        )
    }

    async fn head<R: AsyncRead + Unpin>(r: &mut R) -> String {
        let mut bytes = Vec::new();
        while !bytes.ends_with(b"\r\n\r\n") {
            assert!(bytes.len() < 8192);
            bytes.push(r.read_u8().await.unwrap());
        }
        String::from_utf8(bytes).unwrap()
    }

    #[tokio::test]
    async fn loopback_requires_the_helpers_certificate() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (_, _, pin, key) = pair("localhost");
        let (substitute, _, _, _) = pair("localhost");
        let target = Destination::new(
            "aaaaaaaa.solstone.me",
            listener.local_addr().unwrap().port(),
            &pin,
            &pin,
            &key,
        )
        .unwrap();
        let (_, result) = tokio::join!(
            async {
                let (stream, _) = listener.accept().await.unwrap();
                assert!(TlsAcceptor::from(substitute).accept(stream).await.is_err());
            },
            target.connect()
        );
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn carrier_streams_a_large_blob_and_upgrades_the_feed() {
        async fn exercise() {
            let host = "aaaaaaaa.solstone.me";
            let (tls, client, _, _) = pair(host);
            let (local, _, pin, key) = pair("localhost");
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let target = Arc::new(
                Destination::new(
                    host,
                    listener.local_addr().unwrap().port(),
                    &pin,
                    &pin,
                    &key,
                )
                .unwrap(),
            );
            let (guard, cancel) = watch::channel(());
            let (mut wire, server) = tokio::io::duplex(16 * 1024);
            let proxy = tokio::spawn(serve_stream(
                server,
                tls,
                target,
                cancel,
                Arc::new(hmac::Key::new(hmac::HMAC_SHA256, &[31; 32])),
            ));
            let repo = tokio::spawn(async move {
                let acceptor = TlsAcceptor::from(local);
                let mut up = acceptor
                    .accept(listener.accept().await.unwrap().0)
                    .await
                    .unwrap();
                let metadata = head(&mut up).await;
                assert!(metadata.contains("x-forwarded-for: 198.51.100.12"));
                assert!(!metadata.contains("127.0.0.1"));
                for _ in 0..128 {
                    let mut chunk = [0; 16384];
                    up.read_exact(&mut chunk).await.unwrap();
                    assert!(chunk.iter().all(|b| *b == 42));
                }
                up.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}")
                    .await
                    .unwrap();
                let mut up = acceptor
                    .accept(listener.accept().await.unwrap().0)
                    .await
                    .unwrap();
                assert!(head(&mut up).await.contains("upgrade: websocket"));
                up.write_all(b"HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n\x82\x04feed").await.unwrap();
                let mut reply = [0; 8];
                up.read_exact(&mut reply).await.unwrap();
                assert_eq!(&reply, b"\x82\x82\x00\x00\x00\x00ok");
            });
            wire.write_all(b"PROXY TCP4 198.51.100.12 127.0.0.1 4321 443\r\n")
                .await
                .unwrap();
            let mut public = client
                .connect(ServerName::try_from(host).unwrap(), wire)
                .await
                .unwrap();
            public.write_all(format!("POST /xrpc/com.atproto.repo.uploadBlob HTTP/1.1\r\nHost: {host}\r\nX-Forwarded-For: 127.0.0.1\r\nContent-Length: 2097152\r\n\r\n").as_bytes()).await.unwrap();
            for _ in 0..128 {
                public.write_all(&[42; 16384]).await.unwrap();
            }
            public.flush().await.unwrap();
            assert!(head(&mut public).await.starts_with("HTTP/1.1 200"));
            assert_eq!(public.read_u16().await.unwrap(), u16::from_be_bytes(*b"{}"));
            public.write_all(format!("GET /xrpc/com.atproto.sync.subscribeRepos HTTP/1.1\r\nHost: {host}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n").as_bytes()).await.unwrap();
            public.flush().await.unwrap();
            assert!(head(&mut public).await.starts_with("HTTP/1.1 101"));
            let mut data = [0; 6];
            public.read_exact(&mut data).await.unwrap();
            assert_eq!(&data, b"\x82\x04feed");
            public
                .write_all(b"\x82\x82\x00\x00\x00\x00ok")
                .await
                .unwrap();
            public.flush().await.unwrap();
            repo.await.unwrap();
            proxy.await.unwrap().unwrap();
            drop(guard);
        }
        timeout(Duration::from_secs(20), exercise()).await.unwrap();
    }
}
