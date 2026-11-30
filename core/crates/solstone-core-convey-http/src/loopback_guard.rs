// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure loopback request guard logic.

use axum::http::{HeaderMap, HeaderName, Method, Uri, header};

pub const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");

/// Three-way refusal for loopback guard evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopbackRefusal {
    HostNotAllowed,
    CrossSite,
    CrossOrigin,
}

/// Pure evaluation of loopback request host, origin, and sec-fetch-site headers.
pub fn evaluate_loopback_request(
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
) -> Option<LoopbackRefusal> {
    if !host_allowed(uri, headers) {
        return Some(LoopbackRefusal::HostNotAllowed);
    }
    if matches!(
        *method,
        Method::GET | Method::HEAD | Method::OPTIONS | Method::TRACE
    ) {
        return None;
    }
    for value in headers.get_all(&SEC_FETCH_SITE) {
        if !matches!(value.to_str(), Ok("same-origin" | "same-site" | "none")) {
            return Some(LoopbackRefusal::CrossSite);
        }
    }
    for value in headers.get_all(header::ORIGIN) {
        if !value.to_str().is_ok_and(loopback_origin) {
            return Some(LoopbackRefusal::CrossOrigin);
        }
    }
    None
}

/// A request must name a host, and every name it carries must be loopback.
pub fn host_allowed(uri: &Uri, headers: &HeaderMap) -> bool {
    host_allowed_with_extras(uri, headers, &[])
}

/// A request must name a host, and every name it carries must be loopback or
/// match one of `extra_hosts` (ASCII case-insensitive; bracketed IPv6 entries
/// such as `[2001:db8::1]` match only bracketed wire syntax).
pub fn host_allowed_with_extras(uri: &Uri, headers: &HeaderMap, extra_hosts: &[String]) -> bool {
    let host_count = headers.get_all(header::HOST).iter().count();
    if host_count > 1 {
        return false;
    }
    let mut named = false;
    if let Some(authority) = uri.authority() {
        if !authority_allowed(authority.as_str(), extra_hosts) {
            return false;
        }
        named = true;
    }
    for value in headers.get_all(header::HOST) {
        if !value
            .to_str()
            .is_ok_and(|raw| authority_allowed(raw, extra_hosts))
        {
            return false;
        }
        named = true;
    }
    named
}

pub fn loopback_origin(value: &str) -> bool {
    value
        .strip_prefix("http://")
        .or_else(|| value.strip_prefix("https://"))
        .is_some_and(loopback_authority)
}

/// `host[:port]` where the host is exactly a loopback name. Anything else,
/// including user-info, a path, an empty port or an unbracketed IPv6 literal,
/// is not one.
pub fn loopback_authority(value: &str) -> bool {
    authority_allowed(value, &[])
}

fn authority_allowed(value: &str, extra_hosts: &[String]) -> bool {
    let bracketed = value.starts_with('[');
    let (host, port) = if bracketed {
        let Some((literal, tail)) = value[1..].split_once(']') else {
            return false;
        };
        match tail {
            "" => (literal, None),
            _ => match tail.strip_prefix(':') {
                Some(port) => (literal, Some(port)),
                None => return false,
            },
        }
    } else {
        match value.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (value, None),
        }
    };
    if host.is_empty()
        || host
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace() || b == b'/' || b == b'@')
    {
        return false;
    }
    let name_allowed = if bracketed {
        host == "::1"
            || extra_hosts.iter().any(|allowed| {
                allowed
                    .strip_prefix('[')
                    .and_then(|rest| rest.strip_suffix(']'))
                    .is_some_and(|literal| host.eq_ignore_ascii_case(literal))
            })
    } else {
        host.eq_ignore_ascii_case("localhost")
            || host == "127.0.0.1"
            || extra_hosts.iter().any(|allowed| {
                !allowed.starts_with('[')
                    && !allowed.ends_with(']')
                    && host.eq_ignore_ascii_case(allowed)
            })
    };
    name_allowed && port.is_none_or(valid_port)
}

pub fn valid_port(port: &str) -> bool {
    port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_guard_pure_decision() {
        let uri: Uri = "/test".parse().unwrap();
        let mut headers = HeaderMap::new();
        assert_eq!(
            evaluate_loopback_request(&Method::GET, &uri, &headers),
            Some(LoopbackRefusal::HostNotAllowed)
        );

        headers.insert(header::HOST, "localhost:8080".parse().unwrap());
        assert_eq!(
            evaluate_loopback_request(&Method::GET, &uri, &headers),
            None
        );

        headers.insert(header::ORIGIN, "https://evil.example".parse().unwrap());
        assert_eq!(
            evaluate_loopback_request(&Method::GET, &uri, &headers),
            None
        );
        assert_eq!(
            evaluate_loopback_request(&Method::POST, &uri, &headers),
            Some(LoopbackRefusal::CrossOrigin)
        );
    }

    #[test]
    fn host_allowed_with_extras_checks_loopback_extra_hosts_and_ipv6() {
        let extras = vec!["demo.solstone.app".to_owned(), "[2001:db8::1]".to_owned()];
        let rel: Uri = "/api/shell".parse().unwrap();

        // Missing Host refused
        let empty = HeaderMap::new();
        assert!(!host_allowed_with_extras(&rel, &empty, &extras));

        // Built-in loopback hosts allowed
        for allowed in [
            "localhost",
            "LOCALHOST:8080",
            "127.0.0.1",
            "127.0.0.1:18442",
            "[::1]",
            "[::1]:8080",
        ] {
            let mut h = HeaderMap::new();
            h.insert(header::HOST, allowed.parse().unwrap());
            assert!(
                host_allowed_with_extras(&rel, &h, &extras),
                "expected {allowed} allowed"
            );
        }

        // Configured plain extra host (case-insensitive, with or without port)
        for allowed in [
            "demo.solstone.app",
            "DEMO.SOLSTONE.APP",
            "demo.solstone.app:443",
        ] {
            let mut h = HeaderMap::new();
            h.insert(header::HOST, allowed.parse().unwrap());
            assert!(
                host_allowed_with_extras(&rel, &h, &extras),
                "expected {allowed} allowed"
            );
        }

        // Configured bracketed IPv6 extra host
        for allowed in ["[2001:db8::1]", "[2001:DB8::1]:8080"] {
            let mut h = HeaderMap::new();
            h.insert(header::HOST, allowed.parse().unwrap());
            assert!(
                host_allowed_with_extras(&rel, &h, &extras),
                "expected {allowed} allowed"
            );
        }

        // Unbracketed IPv6, disallowed host, invalid port, userinfo, bracketed DNS rejected
        for rejected in [
            "2001:db8::1",
            "evil.example",
            "demo.solstone.app:",
            "demo.solstone.app:99999",
            "demo.solstone.app:abc",
            "user@demo.solstone.app",
            "[demo.solstone.app]",
        ] {
            let mut h = HeaderMap::new();
            h.insert(header::HOST, rejected.parse().unwrap());
            assert!(
                !host_allowed_with_extras(&rel, &h, &extras),
                "expected {rejected} rejected"
            );
        }

        // Duplicate Host rejected
        let mut dup = HeaderMap::new();
        dup.append(header::HOST, "demo.solstone.app".parse().unwrap());
        dup.append(header::HOST, "localhost".parse().unwrap());
        assert!(!host_allowed_with_extras(&rel, &dup, &extras));

        // Distinct allowed URI authority and Host permitted (matches host_allowed contract)
        let abs_ok: Uri = "http://127.0.0.1:5015/api/shell".parse().unwrap();
        let mut host_local = HeaderMap::new();
        host_local.insert(header::HOST, "localhost".parse().unwrap());
        assert!(host_allowed_with_extras(&abs_ok, &host_local, &extras));

        // Disallowed URI authority with allowed Host rejected
        let abs_bad: Uri = "http://evil.example/api/shell".parse().unwrap();
        assert!(!host_allowed_with_extras(&abs_bad, &host_local, &extras));
    }
}
