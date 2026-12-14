// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The private-origin exception is local to Home Assistant. Neither transport
//! follows redirects or looks up a hostname again after admission.
use super::*;
use moments::{Inventory, Person};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};
use tungstenite::{Message, WebSocket};
use ureq::unversioned::{
    resolver::{ResolvedSocketAddrs, Resolver},
    transport::{DefaultConnector, NextTimeout},
};

const TIMEOUT: Duration = Duration::from_secs(15);
const LIMIT: usize = 8 * 1024 * 1024;

#[derive(Debug)]
struct Pinned(SocketAddr);
impl Resolver for Pinned {
    fn resolve(
        &self,
        _: &ureq::http::Uri,
        _: &ureq::config::Config,
        _: NextTimeout,
    ) -> std::result::Result<ResolvedSocketAddrs, ureq::Error> {
        let mut a = self.empty();
        a.push(self.0);
        Ok(a)
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub(super) struct Home {
    pub origin: String,
    addr: SocketAddr,
    pub identity: Option<String>,
}
pub(super) struct Client {
    pub home: Home,
    agent: ureq::Agent,
}

fn private(ip: IpAddr, local: bool) -> bool {
    let ip = ip.to_canonical();
    if ip.is_loopback() {
        return local;
    }
    match ip {
        IpAddr::V4(ip) => ip.is_private(),
        IpAddr::V6(ip) => ip.is_unique_local(),
    }
}
fn origin(raw: &str, trust: bool) -> Result<(String, String, u16)> {
    let raw = raw.trim();
    if raw.len() > 512
        || raw.contains(['#', '?', '@', '\\', '%'])
        || raw.chars().any(|c| c.is_control())
    {
        return Err(Error::Address);
    }
    let uri = raw.parse::<ureq::http::Uri>().map_err(|_| Error::Address)?;
    let scheme = uri.scheme_str().ok_or(Error::Address)?;
    let authority = uri.authority().ok_or(Error::Address)?.as_str();
    let name = uri
        .host()
        .ok_or(Error::Address)?
        .trim_matches(['[', ']'])
        .to_ascii_lowercase();
    let loopback = name == "localhost" || name.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
    if uri.path() != "/"
        || !matches!(scheme, "https" | "http")
        || name.is_empty()
        || authority.ends_with(':')
        || (!name.contains(':')
            && !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-')))
    {
        return Err(Error::Address);
    }
    if scheme == "http" && !loopback && !trust {
        return Err(Error::Trust);
    }
    if let Some((_, suffix)) = authority.rsplit_once(':')
        && !authority.ends_with(']')
        && suffix.parse::<u16>().is_err()
    {
        return Err(Error::Address);
    }
    let port = uri
        .port_u16()
        .unwrap_or(if scheme == "http" { 80 } else { 443 });
    if port == 0 {
        return Err(Error::Address);
    }
    let host = if (scheme == "https" && port == 443) || (scheme == "http" && port == 80) {
        uri.host().ok_or(Error::Address)?
    } else {
        authority
    };
    Ok((
        format!("{scheme}://{}", host.to_ascii_lowercase()),
        name,
        port,
    ))
}
fn resolve(name: &str, port: u16) -> Result<SocketAddr> {
    let local = name == "localhost" || name.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
    let name = name.to_string();
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = tx.send((name.as_str(), port).to_socket_addrs());
    });
    let mut addrs: Vec<_> = rx
        .recv_timeout(TIMEOUT)
        .map_err(|_| Error::Offline)?
        .map_err(|_| Error::Offline)?
        .collect();
    if addrs.iter().any(|a| !private(a.ip(), local)) {
        return Err(Error::Address);
    }
    addrs.sort_by_key(|a| (a.is_ipv6(), *a));
    addrs.into_iter().next().ok_or(Error::Offline)
}

fn response(
    result: std::result::Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<Vec<u8>> {
    let mut response = result.map_err(|_| Error::Offline)?;
    match response.status().as_u16() {
        200..=299 => (),
        401 | 403 => return Err(Error::Login),
        413 => return Err(Error::Large),
        404 => return Err(Error::History),
        429 | 500..=599 => return Err(Error::Offline),
        _ => return Err(Error::Response),
    }
    response
        .body_mut()
        .with_config()
        .limit(LIMIT as u64)
        .read_to_vec()
        .map_err(|e| match e {
            ureq::Error::BodyExceedsLimit(_) => Error::Large,
            _ => Error::Response,
        })
}

impl Client {
    pub fn connect(raw: &str, trust: bool, saved: Option<&Home>) -> Result<Self> {
        let (origin, name, port) = origin(raw, trust)?;
        let addr = resolve(&name, port)?;
        if saved.is_some_and(|s| s.origin != origin || s.addr != addr) {
            return Err(Error::Changed);
        }
        let config = solstone_core_https::agent_config()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(TIMEOUT))
            .build();
        let agent = ureq::Agent::with_parts(config, DefaultConnector::default(), Pinned(addr));
        let bytes = response(
            agent
                .get(format!("{origin}/.well-known/oauth-authorization-server"))
                .call(),
        )
        .map_err(|e| {
            if e == Error::Offline {
                e
            } else {
                Error::Unsupported
            }
        })?;
        let meta: Value = serde_json::from_slice(&bytes).map_err(|_| Error::Unsupported)?;
        for (key, path) in [
            ("authorization_endpoint", "/auth/authorize"),
            ("token_endpoint", "/auth/token"),
            ("revocation_endpoint", "/auth/revoke"),
        ] {
            let endpoint = field(&meta, key);
            if endpoint != path && endpoint != format!("{origin}{path}") {
                return Err(Error::Unsupported);
            }
        }
        if !meta["code_challenge_methods_supported"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == "S256"))
        {
            return Err(Error::Unsupported);
        }
        // The issuer may simply echo the URL, which changes on a move.
        let identity = meta["uuid"]
            .as_str()
            .or_else(|| {
                meta["issuer"]
                    .as_str()
                    .filter(|issuer| issuer.trim_end_matches('/') != origin)
            })
            .map(digest)
            .or_else(|| {
                if origin.starts_with("http:") && !addr.ip().is_loopback() {
                    discovery::instance(addr)
                } else {
                    None
                }
            });
        let home = Home {
            origin,
            addr,
            identity,
        };
        if saved.is_some_and(|s| s != &home) {
            return Err(Error::Changed);
        }
        Ok(Self { home, agent })
    }
    pub fn form(&self, path: &str, fields: &[(&str, &str)]) -> Result<Vec<u8>> {
        let body = solstone_core_oauth::encode_form(
            &fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );
        let r = self
            .agent
            .post(format!("{}{path}", self.home.origin))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .send(body.as_bytes());
        if r.as_ref().is_ok_and(|r| r.status().as_u16() == 400) {
            return Err(Error::Login);
        }
        response(r)
    }

    pub fn history(
        &self,
        token: &str,
        ids: &[&str],
        start: i64,
        end: i64,
        attributes: bool,
    ) -> Result<Vec<Vec<Value>>> {
        if ids.is_empty() || start >= end {
            return Err(Error::Selection);
        }
        let mut req = self
            .agent
            .get(format!(
                "{}/api/history/period/{}",
                self.home.origin,
                stamp(start)?
            ))
            .header("Authorization", format!("Bearer {token}"))
            .query("filter_entity_id", ids.join(","))
            .query("end_time", stamp(end)?);
        if !attributes {
            req = req.query("no_attributes", "1")
        }
        serde_json::from_slice(&response(req.call())?).map_err(|_| Error::Response)
    }

    pub fn inventory(
        &self,
        token: &str,
        selection: Option<Option<&Person>>,
        live: impl Fn() -> Result<()>,
    ) -> Result<Inventory> {
        live()?;
        let mut socket = self.socket()?;
        let deadline = Instant::now() + TIMEOUT;
        let receive = |socket: &mut WebSocket<Box<dyn Stream>>| -> Result<Value> {
            while Instant::now() < deadline {
                match socket.read().map_err(|_| Error::Offline)? {
                    Message::Text(msg) => {
                        return serde_json::from_str(&msg).map_err(|_| Error::Response);
                    }
                    Message::Ping(_) | Message::Pong(_) => (),
                    _ => return Err(Error::Response),
                }
            }
            Err(Error::Offline)
        };
        let send = |socket: &mut WebSocket<Box<dyn Stream>>, msg: Value| {
            live()?;
            socket
                .send(Message::text(msg.to_string()))
                .map_err(|_| Error::Offline)
        };
        if receive(&mut socket)?["type"] != "auth_required" {
            return Err(Error::Response);
        }
        send(&mut socket, json!({"type":"auth","access_token":token}))?;
        if receive(&mut socket)?["type"] != "auth_ok" {
            return Err(Error::Login);
        }
        let mut read = |msg: Value| -> Result<Value> {
            send(&mut socket, msg.clone())?;
            let mut reply = receive(&mut socket)?;
            if reply["id"] != msg["id"] || reply["success"] != true {
                return Err(Error::Response);
            }
            Ok(reply["result"].take())
        };
        let user = read(json!({"id":1,"type":"auth/current_user"}))?;
        let registry = read(json!({"id":2,"type":"config/entity_registry/list"}))?;
        let devices = read(json!({"id":3,"type":"config/device_registry/list"}))?;
        let areas = read(json!({"id":4,"type":"config/area_registry/list"}))?;
        let registry = registry.as_array().ok_or(Error::Response)?;
        let ids = registry
            .iter()
            .filter(|v| v["disabled_by"].is_null())
            .filter_map(|v| {
                let id = field(v, "entity_id");
                let include = match id.split_once('.')?.0 {
                    "person" => {
                        selection.is_none_or(|p| p.is_some_and(|p| digest(field(v, "id")) == p.key))
                    }
                    "binary_sensor" | "cover" | "lock" | "alarm_control_panel" | "event" => true,
                    "sensor" => v["platform"] == "nut" && v["translation_key"] == "ups_status",
                    _ => false,
                };
                (include
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.')))
                .then_some(id)
            })
            .collect::<Vec<_>>();
        let states = if ids.is_empty() {
            json!({})
        } else {
            read(json!({"id":5,"type":"subscribe_entities","entity_ids":ids}))?;
            let mut snap = receive(&mut socket)?;
            if snap["id"] != 5 {
                return Err(Error::Response);
            }
            snap["event"]["a"].take()
        };
        let _ = socket.close(None);
        moments::inventory(
            field(&user, "id").into(),
            registry,
            areas.as_array().ok_or(Error::Response)?,
            devices.as_array().ok_or(Error::Response)?,
            &states,
        )
    }

    fn socket(&self) -> Result<WebSocket<Box<dyn Stream>>> {
        let tcp =
            TcpStream::connect_timeout(&self.home.addr, TIMEOUT).map_err(|_| Error::Offline)?;
        tcp.set_read_timeout(Some(TIMEOUT))
            .map_err(|_| Error::Offline)?;
        tcp.set_write_timeout(Some(TIMEOUT))
            .map_err(|_| Error::Offline)?;
        let stream: Box<dyn Stream> = if self.home.origin.starts_with("https:") {
            let roots =
                rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
            let config = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
                rustls::crypto::aws_lc_rs::default_provider(),
            ))
            .with_safe_default_protocol_versions()
            .map_err(|_| Error::Unsupported)?
            .with_root_certificates(roots)
            .with_no_client_auth();
            let (_, name, _) = origin(&self.home.origin, true)?;
            let conn = rustls::ClientConnection::new(
                std::sync::Arc::new(config),
                name.try_into().map_err(|_| Error::Address)?,
            )
            .map_err(|_| Error::Offline)?;
            Box::new(rustls::StreamOwned::new(conn, tcp))
        } else {
            Box::new(tcp)
        };
        let url = format!(
            "{}/api/websocket",
            self.home.origin.replacen("http", "ws", 1)
        );
        let config = tungstenite::protocol::WebSocketConfig::default()
            .max_message_size(Some(LIMIT))
            .max_frame_size(Some(LIMIT));
        tungstenite::client::client_with_config(url, stream, Some(config))
            .map(|p| p.0)
            .map_err(|_| Error::Offline)
    }
}
trait Stream: std::io::Read + std::io::Write {}
impl<T: std::io::Read + std::io::Write> Stream for T {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lan_only() {
        assert_eq!(
            origin("https://HOUSE.local:443", false),
            origin("https://house.local", false)
        );
        assert_eq!(
            origin("http://myhouse.local:8123", false),
            Err(Error::Trust)
        );
        assert!(origin("http://myhouse.local:8123", true).is_ok());
        for url in [
            "https://ha.local:65537",
            "http://me:pw@ha.local",
            "https://ha.local/path",
            "https://ha.local?x",
            "http://ha.local#bad",
            "file:///ha",
        ] {
            assert!(origin(url, true).is_err(), "{url}")
        }
        for ip in [
            "169.254.169.254",
            "127.0.0.1",
            "::ffff:127.0.0.1",
            "8.8.8.8",
            "::1",
        ] {
            assert!(!private(ip.parse().unwrap(), false))
        }
        for ip in ["10.0.0.4", "192.168.1.2", "fd00::1"] {
            assert!(private(ip.parse().unwrap(), false))
        }
    }
}
