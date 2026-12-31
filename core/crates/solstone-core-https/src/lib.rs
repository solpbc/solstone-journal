// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! HTTPS defaults shared by the journal's outbound HTTP clients.

use std::sync::Arc;
use std::time::Duration;
use ureq::{
    Agent,
    config::ConfigBuilder,
    tls::{RootCerts, TlsConfig},
    typestate::AgentScope,
};

/// Use the same TLS provider for HTTP requests from binaries and embedded journals.
pub fn agent_config() -> ConfigBuilder<AgentScope> {
    with_roots(RootCerts::WebPki)
}

/// Download without following redirects. Limit each wait for progress, not
/// the whole transfer. A ureq response-header deadline continues through
/// the body and reduces later waits to one second after it expires.
pub fn download_agent(idle: Duration, connect: Duration) -> Agent {
    use ureq::unversioned::transport::{Connector, DefaultConnector};
    let config = agent_config()
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_resolve(Some(connect))
        .timeout_connect(Some(connect))
        .timeout_recv_response(None)
        .timeout_recv_body(None)
        .build();
    Agent::with_parts(
        config,
        DefaultConnector::default().chain(IdleBound(idle)),
        ureq::unversioned::resolver::DefaultResolver::default(),
    )
}

#[derive(Debug)]
struct IdleBound(Duration);

#[derive(Debug)]
struct IdleTransport<T>(T, Duration);

fn idle_timeout(
    mut timeout: ureq::unversioned::transport::NextTimeout,
    bound: Duration,
) -> ureq::unversioned::transport::NextTimeout {
    if *timeout.after > bound {
        timeout.after = bound.into();
    }
    timeout
}

impl<T: ureq::unversioned::transport::Transport> ureq::unversioned::transport::Connector<T>
    for IdleBound
{
    type Out = IdleTransport<T>;

    fn connect(
        &self,
        _: &ureq::unversioned::transport::ConnectionDetails,
        chained: Option<T>,
    ) -> Result<Option<Self::Out>, ureq::Error> {
        Ok(chained.map(|transport| IdleTransport(transport, self.0)))
    }
}

impl<T: ureq::unversioned::transport::Transport> ureq::unversioned::transport::Transport
    for IdleTransport<T>
{
    fn buffers(&mut self) -> &mut dyn ureq::unversioned::transport::Buffers {
        self.0.buffers()
    }

    fn transmit_output(
        &mut self,
        amount: usize,
        timeout: ureq::unversioned::transport::NextTimeout,
    ) -> Result<(), ureq::Error> {
        self.0
            .transmit_output(amount, idle_timeout(timeout, self.1))
    }

    fn await_input(
        &mut self,
        timeout: ureq::unversioned::transport::NextTimeout,
    ) -> Result<bool, ureq::Error> {
        self.0.await_input(idle_timeout(timeout, self.1))
    }

    fn is_open(&mut self) -> bool {
        self.0.is_open()
    }

    fn is_tls(&self) -> bool {
        self.0.is_tls()
    }
}

fn with_roots(roots: RootCerts) -> ConfigBuilder<AgentScope> {
    let tls = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .root_certs(roots)
        .build();
    Agent::config_builder().tls_config(tls)
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    #[test]
    fn https_requests_prefer_hybrid_and_complete_with_classical_servers() {
        let identity = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let cert = identity.cert.der();
        let roots = [ureq::tls::Certificate::from_der(cert).to_owned()];
        let agent = with_roots(roots.into()).proxy(None).build().new_agent();
        for group in [
            rustls::NamedGroup::X25519MLKEM768,
            rustls::NamedGroup::X25519,
        ] {
            let mut provider = rustls::crypto::aws_lc_rs::default_provider();
            if group == rustls::NamedGroup::X25519 {
                provider.kx_groups = vec![rustls::crypto::aws_lc_rs::kx_group::X25519];
            }
            let key =
                rustls::pki_types::PrivatePkcs8KeyDer::from(identity.key_pair.serialize_der());
            let server = rustls::ServerConfig::builder_with_provider(Arc::new(provider))
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(vec![cert.clone()], key.into())
                .unwrap();
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let worker = std::thread::spawn(move || {
                let (tcp, _) = listener.accept().unwrap();
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let conn = rustls::ServerConnection::new(Arc::new(server)).unwrap();
                let mut tls = rustls::StreamOwned::new(conn, tcp);
                let mut input = BufReader::new(&mut tls);
                let mut line = String::new();
                input.read_line(&mut line).unwrap();
                assert_eq!(line, "GET /check HTTP/1.1\r\n");
                loop {
                    line.clear();
                    assert!(input.read_line(&mut line).unwrap() > 0);
                    if line == "\r\n" {
                        break;
                    }
                }
                tls.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                )
                .unwrap();
                tls.flush().unwrap();
                tls.conn.negotiated_key_exchange_group().unwrap().name()
            });
            let mut response = agent
                .get(format!("https://localhost:{port}/check"))
                .call()
                .unwrap();
            assert_eq!(response.body_mut().read_to_string().unwrap(), "ok");
            assert_eq!(worker.join().unwrap(), group);
        }
    }
}
