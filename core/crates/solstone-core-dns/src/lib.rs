// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! DNS lookups through the computer's own configured resolvers: the
//! nameservers in `/etc/resolv.conf` on Unix and the network adapters' DNS
//! servers on Windows, with no public fallback and no search suffix. Every
//! query is a single bounded question to those servers.

use std::time::Duration;

use hickory_resolver::config::{NameServerConfig, Protocol};
pub use hickory_resolver::config::{ResolverConfig, ResolverOpts};
use hickory_resolver::error::ResolveErrorKind;

/// The resolver configuration this computer uses.
#[cfg(not(windows))]
pub fn system_resolver_config() -> Result<(ResolverConfig, ResolverOpts), String> {
    let content = std::fs::read_to_string("/etc/resolv.conf").map_err(|e| e.to_string())?;
    let nameservers = content.lines().filter_map(|line| {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.starts_with(';') {
            return None;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        (parts.len() >= 2 && parts[0] == "nameserver")
            .then(|| parts[1].parse::<std::net::IpAddr>().ok())
            .flatten()
    });
    resolver_config_from_nameservers(nameservers)
        .ok_or_else(|| "no nameservers found in /etc/resolv.conf".to_string())
}

/// The resolver configuration this computer uses.
#[cfg(windows)]
pub fn system_resolver_config() -> Result<(ResolverConfig, ResolverOpts), String> {
    let adapters = ipconfig::get_adapters().map_err(|e| e.to_string())?;
    resolver_config_from_nameservers(
        adapters
            .iter()
            .flat_map(|adapter| adapter.dns_servers().iter().copied()),
    )
    .ok_or_else(|| "no nameservers found in Windows adapter configuration".to_string())
}

/// A configuration that asks exactly these nameservers, over UDP port 53.
pub fn resolver_config_from_nameservers(
    nameservers: impl IntoIterator<Item = std::net::IpAddr>,
) -> Option<(ResolverConfig, ResolverOpts)> {
    let mut config = ResolverConfig::new();
    for ip in nameservers {
        config.add_name_server(NameServerConfig {
            socket_addr: std::net::SocketAddr::new(ip, 53),
            protocol: Protocol::Udp,
            tls_dns_name: None,
            trust_negative_responses: true,
            bind_addr: None,
        });
    }
    if config.name_servers().is_empty() {
        return None;
    }
    Some((config, ResolverOpts::default()))
}

/// Why a DNS lookup gave no answer. A name with no matching records is not an
/// error: it returns an empty result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxtLookupError {
    NoResolver(String),
    Failed,
}

/// Alias for [`TxtLookupError`] shared across TXT, MX, and SRV lookups.
pub type DnsLookupError = TxtLookupError;

/// One normalized MX record returned by [`lookup_mx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MxRecord {
    pub preference: u16,
    /// Lowercased exchange hostname with any trailing dot stripped.
    pub exchange: String,
}

/// One normalized SRV record returned by [`lookup_srv`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SrvRecord {
    pub priority: u16,
    pub weight: u16,
    pub port: u16,
    /// Lowercased target hostname with any trailing dot stripped.
    pub target: String,
}

/// Result of an RFC 2782 / RFC 6186 SRV lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SrvLookupOutcome {
    /// One or more usable targets, sorted by `(priority, Reverse(weight), target, port)`.
    Records(Vec<SrvRecord>),
    /// Domain explicitly declared the service unavailable (`target == "."` or `port == 0`).
    Disabled,
    /// No SRV records exist at this name.
    Empty,
}

fn to_fqdn(name: &str) -> String {
    if name.ends_with('.') {
        name.to_owned()
    } else {
        format!("{name}.")
    }
}

fn system_resolver(timeout: Duration) -> Result<hickory_resolver::Resolver, DnsLookupError> {
    let (config, mut opts) = system_resolver_config().map_err(DnsLookupError::NoResolver)?;
    opts.timeout = timeout;
    opts.attempts = 1;
    hickory_resolver::Resolver::new(config, opts).map_err(|_| DnsLookupError::Failed)
}

fn normalize_dns_target(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.to_ascii_lowercase())
}

/// Normalize and sort raw `(preference, exchange)` pairs per RFC 5321,
/// dropping RFC 7505 null-MX (`"."`) targets.
pub fn normalize_mx_records(raw: impl IntoIterator<Item = (u16, String)>) -> Vec<MxRecord> {
    let mut records: Vec<MxRecord> = raw
        .into_iter()
        .filter_map(|(preference, exchange)| {
            let exchange = normalize_dns_target(&exchange)?;
            Some(MxRecord {
                preference,
                exchange,
            })
        })
        .collect();
    records.sort_by(|a, b| {
        a.preference
            .cmp(&b.preference)
            .then_with(|| a.exchange.cmp(&b.exchange))
    });
    records
}

/// Normalize and sort raw `(priority, weight, port, target)` SRV tuples per
/// RFC 2782 / RFC 6186, detecting explicit service-disabled (`"."` / port `0`) sentinels.
pub fn normalize_srv_records(
    raw: impl IntoIterator<Item = (u16, u16, u16, String)>,
) -> SrvLookupOutcome {
    let raw_vec: Vec<_> = raw.into_iter().collect();
    if raw_vec.is_empty() {
        return SrvLookupOutcome::Empty;
    }
    let mut saw_disabled = false;
    let mut records = Vec::new();
    for (priority, weight, port, target) in raw_vec {
        let Some(host) = normalize_dns_target(&target) else {
            saw_disabled = true;
            continue;
        };
        if port == 0 {
            saw_disabled = true;
            continue;
        }
        records.push(SrvRecord {
            priority,
            weight,
            port,
            target: host,
        });
    }
    if records.is_empty() {
        return if saw_disabled {
            SrvLookupOutcome::Disabled
        } else {
            SrvLookupOutcome::Empty
        };
    }
    records.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| b.weight.cmp(&a.weight))
            .then_with(|| a.target.cmp(&b.target))
            .then_with(|| a.port.cmp(&b.port))
    });
    SrvLookupOutcome::Records(records)
}

/// Look up `name`'s TXT records through the system resolvers, blocking for at
/// most `timeout`. Each record's character strings are joined, as RFC 7208
/// reads a split record.
pub fn lookup_txt(name: &str, timeout: Duration) -> Result<Vec<String>, TxtLookupError> {
    let resolver = system_resolver(timeout)?;
    match resolver.txt_lookup(to_fqdn(name)) {
        Ok(lookup) => Ok(lookup
            .iter()
            .map(|txt| {
                txt.txt_data()
                    .iter()
                    .map(|part| String::from_utf8_lossy(part))
                    .collect::<String>()
            })
            .collect()),
        Err(err) if matches!(err.kind(), ResolveErrorKind::NoRecordsFound { .. }) => Ok(Vec::new()),
        Err(_) => Err(TxtLookupError::Failed),
    }
}

/// Look up `domain`'s MX records through the system resolvers, blocking for at
/// most `timeout`. Sorted by preference ascending; RFC 7505 null-MX (`"."`)
/// yields an empty list.
pub fn lookup_mx(domain: &str, timeout: Duration) -> Result<Vec<MxRecord>, DnsLookupError> {
    let resolver = system_resolver(timeout)?;
    match resolver.mx_lookup(to_fqdn(domain)) {
        Ok(lookup) => Ok(normalize_mx_records(
            lookup
                .iter()
                .map(|mx| (mx.preference(), mx.exchange().to_utf8())),
        )),
        Err(err) if matches!(err.kind(), ResolveErrorKind::NoRecordsFound { .. }) => Ok(Vec::new()),
        Err(_) => Err(DnsLookupError::Failed),
    }
}

/// Look up `qname`'s SRV records (e.g. `_imaps._tcp.example.com`) through the
/// system resolvers, blocking for at most `timeout`.
pub fn lookup_srv(qname: &str, timeout: Duration) -> Result<SrvLookupOutcome, DnsLookupError> {
    let resolver = system_resolver(timeout)?;
    match resolver.srv_lookup(to_fqdn(qname)) {
        Ok(lookup) => Ok(normalize_srv_records(lookup.iter().map(|srv| {
            (
                srv.priority(),
                srv.weight(),
                srv.port(),
                srv.target().to_utf8(),
            )
        }))),
        Err(err) if matches!(err.kind(), ResolveErrorKind::NoRecordsFound { .. }) => {
            Ok(SrvLookupOutcome::Empty)
        }
        Err(_) => Err(DnsLookupError::Failed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_nameservers_only_no_public_fallback_or_search_suffix() {
        let ips = [
            "192.0.2.53".parse().unwrap(),
            "2001:db8::53".parse().unwrap(),
        ];
        let (config, _) = resolver_config_from_nameservers(ips).unwrap();
        let servers = config.name_servers();
        assert_eq!(servers.len(), ips.len());
        for (server, ip) in servers.iter().zip(ips) {
            assert_eq!(server.socket_addr, std::net::SocketAddr::new(ip, 53));
            assert_eq!(server.protocol, Protocol::Udp);
        }
        assert!(config.domain().is_none());
        assert!(config.search().is_empty());
        assert!(resolver_config_from_nameservers([]).is_none());
    }

    #[test]
    fn normalize_mx_sorts_by_preference_lowercases_and_drops_null_mx() {
        let records = normalize_mx_records([
            (20, "MX2.Example.COM.".to_owned()),
            (10, "mx1.example.com.".to_owned()),
            (0, ".".to_owned()),
            (10, "mx0.example.com".to_owned()),
        ]);
        assert_eq!(
            records,
            vec![
                MxRecord {
                    preference: 10,
                    exchange: "mx0.example.com".to_owned(),
                },
                MxRecord {
                    preference: 10,
                    exchange: "mx1.example.com".to_owned(),
                },
                MxRecord {
                    preference: 20,
                    exchange: "mx2.example.com".to_owned(),
                },
            ]
        );
        assert!(normalize_mx_records([(0, ".".to_owned())]).is_empty());
    }

    #[test]
    fn normalize_srv_handles_disabled_sentinel_and_rfc2782_ordering() {
        assert_eq!(normalize_srv_records([]), SrvLookupOutcome::Empty);
        assert_eq!(
            normalize_srv_records([(0, 0, 0, ".".to_owned())]),
            SrvLookupOutcome::Disabled
        );
        assert_eq!(
            normalize_srv_records([(10, 0, 0, "imap.example.com.".to_owned())]),
            SrvLookupOutcome::Disabled
        );
        assert_eq!(
            normalize_srv_records([
                (20, 1, 993, "Backup.Example.COM.".to_owned()),
                (10, 5, 993, "imap-a.example.com.".to_owned()),
                (10, 20, 993, "imap-b.example.com.".to_owned()),
            ]),
            SrvLookupOutcome::Records(vec![
                SrvRecord {
                    priority: 10,
                    weight: 20,
                    port: 993,
                    target: "imap-b.example.com".to_owned(),
                },
                SrvRecord {
                    priority: 10,
                    weight: 5,
                    port: 993,
                    target: "imap-a.example.com".to_owned(),
                },
                SrvRecord {
                    priority: 20,
                    weight: 1,
                    port: 993,
                    target: "backup.example.com".to_owned(),
                },
            ])
        );
    }

    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn windows_system_resolver_uses_actual_adapter_dns_servers() {
        // Exercise the production loader. This catches a Unix-file read and a
        // substituted public resolver on Windows.
        let expected: Vec<_> = ipconfig::get_adapters()
            .unwrap()
            .iter()
            .flat_map(|adapter| adapter.dns_servers().iter().copied())
            .collect();
        assert!(
            !expected.is_empty(),
            "native host needs configured DNS servers"
        );
        let (config, _) = system_resolver_config().unwrap();
        let actual: Vec<_> = config
            .name_servers()
            .iter()
            .map(|server| server.socket_addr.ip())
            .collect();
        assert_eq!(actual, expected);
        assert!(config.domain().is_none());
        assert!(config.search().is_empty());
    }
}
