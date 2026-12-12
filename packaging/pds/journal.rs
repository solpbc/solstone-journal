// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::serve::Listener;
use base64::{Engine, engine::general_purpose::STANDARD};
use rustls::{
    RootCertStore, ServerConfig, pki_types::PrivatePkcs8KeyDer, server::WebPkiClientVerifier,
};
use std::{io, net::SocketAddr, sync::Arc};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{TlsAcceptor, server::TlsStream};

// The private stdin pipe carries only this worker's credentials. The other
// end remains open as a lifetime signal for the normal drain path.
pub fn configure(args: &mut super::Args) -> anyhow::Result<TlsAcceptor> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let cfg: serde_json::Value = serde_json::from_str(&line)?;
    let field = |name: &str| {
        cfg[name]
            .as_str()
            .ok_or_else(|| io::Error::other("missing PDS credential"))
    };
    if let Some(key)=cfg["handoff"].as_str() {
        atproto_pds::http::portal_migrate::set_journal_key(key.to_owned());
    }
    args.admin_password = field("admin")?.into();
    args.jwt_secret = field("jwt")?.into();
    args.smtp_url = cfg["smtp"].as_str().map(String::from);
    args.email_from_address = cfg["from"].as_str().map(String::from);
    anyhow::ensure!(args.bind == "127.0.0.1", "invalid PDS bind");
    let mut clients = RootCertStore::empty();
    clients.add(STANDARD.decode(field("client")?)?.into())?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let verifier =
        WebPkiClientVerifier::builder_with_provider(clients.into(), provider.clone()).build()?;
    let tls = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(verifier)
        .with_single_cert(
            vec![STANDARD.decode(field("server")?)?.into()],
            PrivatePkcs8KeyDer::from(STANDARD.decode(field("server_key")?)?).into(),
        )?;
    Ok(TlsAcceptor::from(Arc::new(tls)))
}

pub struct Local {
    listener: TcpListener,
    tls: TlsAcceptor,
    pending: tokio::task::JoinSet<Option<(TlsStream<TcpStream>, SocketAddr)>>,
}
impl Local {
    pub fn new(listener: TcpListener, tls: TlsAcceptor) -> Self {
        Self {
            listener,
            tls,
            pending: Default::default(),
        }
    }
}
impl Listener for Local {
    type Io = TlsStream<TcpStream>;
    type Addr = SocketAddr;
    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.listener.local_addr()
    }
    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            tokio::select! {
                res=self.pending.join_next(), if !self.pending.is_empty()=> {
                    if let Some(Ok(Some(peer)))=res {return peer;}
                }
                (socket,addr)=Listener::accept(&mut self.listener), if self.pending.len()<32=>{
                    let tls=self.tls.clone();
                    self.pending.spawn(async move {
                        let stream=tokio::time::timeout(std::time::Duration::from_secs(4),tls.accept(socket)).await.ok()?.ok()?;
                        Some((stream,addr))
                    });
                }
            }
        }
    }
}
