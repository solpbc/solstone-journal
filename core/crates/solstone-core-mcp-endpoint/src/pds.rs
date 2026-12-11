// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One explicitly confirmed AT repository origin. No agent or journal router
//! participates in this listener. Authenticate the local container on every
//! upstream connection, even when the loopback port has been recycled.

use crate::{bridge_forwarder, server::PrefixedStream};
use base64::Engine;
use hyper::{Method, Request, Response, StatusCode, body::Incoming, header, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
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

const DEADLINE: Duration = Duration::from_secs(8);

#[derive(Clone)]
struct Destination {
    host: String,
    port: u16,
    connector: TlsConnector,
}

impl Destination {
    fn new(host: &str, port: u16, certificate: &str) -> io::Result<Self> {
        if !crate::account_wire::is_valid_hostname(host) || port == 0 {
            return Err(io::Error::other("invalid_endpoint"));
        }
        let der = base64::engine::general_purpose::STANDARD
            .decode(certificate.trim())
            .map_err(io::Error::other)?;
        let mut roots = RootCertStore::empty();
        roots
            .add(CertificateDer::from(der))
            .map_err(io::Error::other)?;
        let config = ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(io::Error::other)?
        .with_root_certificates(roots)
        .with_no_client_auth();
        Ok(Self {
            host: host.to_owned(),
            port,
            connector: TlsConnector::from(Arc::new(config)),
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
    certificate: &str,
    replace: bool,
    mut stop: watch::Receiver<bool>,
) -> io::Result<()> {
    let target = Arc::new(Destination::new(host, port, certificate)?);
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
                tasks.spawn(serve_stream(socket,config.clone(),target.clone(),cancel.clone()));
            }
        }
    }
}

async fn serve_stream(
    mut socket: DuplexStream,
    config: Arc<rustls::ServerConfig>,
    target: Arc<Destination>,
    cancel: watch::Receiver<()>,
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
            service_fn(move |req| forward(req, ip, target.clone(), cancel.clone())),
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
        || path.starts_with("/xrpc/com.atproto.admin.")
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
    if headers.contains_key(header::COOKIE)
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
    mut cancel: watch::Receiver<()>,
) -> io::Result<Response<Incoming>> {
    let upgrade = prepare(&mut req, &target.host, ip)?;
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
        for (authority, path) in [
            (host, "/app/home"),
            (host, "/mcp"),
            (host, "/xrpc/com.atproto.admin.getAccountInfo"),
            (host, "/xrpc/com.atproto.server.createAccount"),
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
