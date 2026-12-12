// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure request guard logic for BYO owner-hostname MCP ingress.

use axum::http::{HeaderMap, HeaderName, Method, Uri, header};

use crate::loopback_guard::{LoopbackRefusal, SEC_FETCH_SITE};

pub static FORWARDED: HeaderName = HeaderName::from_static("forwarded");
pub static X_FORWARDED_FOR: HeaderName = HeaderName::from_static("x-forwarded-for");
pub static X_FORWARDED_HOST: HeaderName = HeaderName::from_static("x-forwarded-host");
pub static X_FORWARDED_PROTO: HeaderName = HeaderName::from_static("x-forwarded-proto");
pub static X_REAL_IP: HeaderName = HeaderName::from_static("x-real-ip");

/// Pure evaluation of BYO hostname request host, origin, sec-fetch-site, and proxy headers.
pub fn evaluate_byo_hostname_request(
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
    canonical_hostname: &str,
) -> Option<LoopbackRefusal> {
    // 1. Rejects proxy forwarding headers
    if headers.contains_key(&FORWARDED)
        || headers.contains_key(&X_FORWARDED_FOR)
        || headers.contains_key(&X_FORWARDED_HOST)
        || headers.contains_key(&X_FORWARDED_PROTO)
        || headers.contains_key(&X_REAL_IP)
    {
        return Some(LoopbackRefusal::HostNotAllowed);
    }

    // 2. Validate Host header and URI authority
    if !host_matches_canonical(uri, headers, canonical_hostname) {
        return Some(LoopbackRefusal::HostNotAllowed);
    }

    // A hosted OAuth client navigates the browser to the pairing page.
    // Require unambiguous top-level navigation metadata, even on reload.
    if method == Method::GET
        && uri.path() == "/authorize"
        && headers.get_all(&SEC_FETCH_SITE).iter().eq(["cross-site"])
        && headers.get_all("sec-fetch-mode").iter().eq(["navigate"])
        && headers.get_all("sec-fetch-dest").iter().eq(["document"])
        && !headers.contains_key(header::ORIGIN)
    {
        return None;
    }

    for value in headers.get_all(&SEC_FETCH_SITE) {
        if !matches!(value.to_str(), Ok("same-origin" | "same-site" | "none")) {
            return Some(LoopbackRefusal::CrossSite);
        }
    }

    let expected_origin_default = format!("https://{canonical_hostname}");
    let expected_origin_443 = format!("https://{canonical_hostname}:443");

    for value in headers.get_all(header::ORIGIN) {
        let Ok(origin_str) = value.to_str() else {
            return Some(LoopbackRefusal::CrossOrigin);
        };
        if origin_str != expected_origin_default && origin_str != expected_origin_443 {
            return Some(LoopbackRefusal::CrossOrigin);
        }
    }

    None
}

fn host_matches_canonical(uri: &Uri, headers: &HeaderMap, canonical: &str) -> bool {
    let mut host_iter = headers.get_all(header::HOST).iter();
    let Some(host_val) = host_iter.next() else {
        return false;
    };
    if host_iter.next().is_some() {
        return false;
    }
    let Ok(host_str) = host_val.to_str() else {
        return false;
    };

    if !authority_matches_canonical(host_str, canonical) {
        return false;
    }

    if let Some(authority) = uri.authority() {
        let authority_str = authority.as_str();
        if !authority_matches_canonical(authority_str, canonical) || authority_str != host_str {
            return false;
        }
    }

    true
}

fn authority_matches_canonical(authority: &str, canonical: &str) -> bool {
    if authority == canonical {
        return true;
    }
    if let Some(host) = authority.strip_suffix(":443") {
        return host == canonical;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    const CANONICAL: &str = "mcp.example.com";

    #[test]
    fn cross_site_authorization_requires_unambiguous_top_level_navigation() {
        let uri: Uri = "/authorize?state=example".parse().unwrap();
        let mut nav = HeaderMap::new();
        nav.insert(header::HOST, HeaderValue::from_static(CANONICAL));
        nav.insert(&SEC_FETCH_SITE, HeaderValue::from_static("cross-site"));
        nav.insert("sec-fetch-mode", HeaderValue::from_static("navigate"));
        nav.insert("sec-fetch-dest", HeaderValue::from_static("document"));
        let check = |headers: &HeaderMap| {
            evaluate_byo_hostname_request(&Method::GET, &uri, headers, CANONICAL)
        };
        assert_eq!(check(&nav), None);
        let blocked = Some(LoopbackRefusal::CrossSite);
        for (name, value) in [
            ("sec-fetch-site", "cross-site"),
            ("sec-fetch-mode", "navigate"),
            ("sec-fetch-dest", "document"),
        ] {
            let mut headers = nav.clone();
            headers.append(name, HeaderValue::from_static(value));
            assert_eq!(check(&headers), blocked, "duplicate {name}");
            headers.insert(name, HeaderValue::from_static("unknown"));
            assert_eq!(check(&headers), blocked, "invalid {name}");
            headers.remove(name);
            if name == "sec-fetch-site" {
                assert_eq!(check(&headers), None);
            } else {
                assert_eq!(check(&headers), blocked, "missing {name}");
            }
        }
        let mut with_origin = nav.clone();
        with_origin.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://mcp.example.com"),
        );
        assert_eq!(check(&with_origin), blocked);
        for method in [Method::HEAD, Method::OPTIONS, Method::DELETE, Method::POST] {
            assert_eq!(
                evaluate_byo_hostname_request(&method, &uri, &nav, CANONICAL),
                blocked
            );
        }
        let other = "/authorize/".parse().unwrap();
        assert_eq!(
            evaluate_byo_hostname_request(&Method::GET, &other, &nav, CANONICAL),
            blocked
        );
        let mut forwarded = nav.clone();
        forwarded.insert(&FORWARDED, HeaderValue::from_static("for=192.0.2.1"));
        assert_eq!(check(&forwarded), Some(LoopbackRefusal::HostNotAllowed));
        nav.insert(header::HOST, HeaderValue::from_static("other.example.com"));
        assert_eq!(check(&nav), Some(LoopbackRefusal::HostNotAllowed));
    }

    #[test]
    fn evaluate_byo_guard_cases() {
        let uri: Uri = "/mcp".parse().unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static(CANONICAL));

        // Valid GET
        assert_eq!(
            evaluate_byo_hostname_request(&Method::GET, &uri, &headers, CANONICAL),
            None
        );

        // Valid POST with matching Origin and Sec-Fetch-Site
        let mut post_headers = headers.clone();
        post_headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://mcp.example.com"),
        );
        post_headers.insert(&SEC_FETCH_SITE, HeaderValue::from_static("same-origin"));
        assert_eq!(
            evaluate_byo_hostname_request(&Method::POST, &uri, &post_headers, CANONICAL),
            None
        );

        // Port 443 permitted in Host and Origin
        let mut port443_headers = HeaderMap::new();
        port443_headers.insert(
            header::HOST,
            HeaderValue::from_static("mcp.example.com:443"),
        );
        port443_headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://mcp.example.com:443"),
        );
        assert_eq!(
            evaluate_byo_hostname_request(&Method::POST, &uri, &port443_headers, CANONICAL),
            None
        );

        // Wrong host
        let mut wrong_host = headers.clone();
        wrong_host.insert(header::HOST, HeaderValue::from_static("other.example.com"));
        assert_eq!(
            evaluate_byo_hostname_request(&Method::GET, &uri, &wrong_host, CANONICAL),
            Some(LoopbackRefusal::HostNotAllowed)
        );

        // Duplicate Host
        let mut dup_host = headers.clone();
        dup_host.append(header::HOST, HeaderValue::from_static(CANONICAL));
        assert_eq!(
            evaluate_byo_hostname_request(&Method::GET, &uri, &dup_host, CANONICAL),
            Some(LoopbackRefusal::HostNotAllowed)
        );

        // Forwarded headers rejected
        for fwd_header in [
            &FORWARDED,
            &X_FORWARDED_FOR,
            &X_FORWARDED_HOST,
            &X_FORWARDED_PROTO,
            &X_REAL_IP,
        ] {
            let mut fwd_map = headers.clone();
            fwd_map.insert(fwd_header, HeaderValue::from_static("1.2.3.4"));
            assert_eq!(
                evaluate_byo_hostname_request(&Method::GET, &uri, &fwd_map, CANONICAL),
                Some(LoopbackRefusal::HostNotAllowed)
            );
        }

        // Cross-origin rejected on POST and GET
        let mut cross_origin = headers.clone();
        cross_origin.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://evil.example.com"),
        );
        assert_eq!(
            evaluate_byo_hostname_request(&Method::POST, &uri, &cross_origin, CANONICAL),
            Some(LoopbackRefusal::CrossOrigin)
        );
        assert_eq!(
            evaluate_byo_hostname_request(&Method::GET, &uri, &cross_origin, CANONICAL),
            Some(LoopbackRefusal::CrossOrigin)
        );

        // Cross-site rejected on POST and GET
        let mut cross_site = headers.clone();
        cross_site.insert(&SEC_FETCH_SITE, HeaderValue::from_static("cross-site"));
        assert_eq!(
            evaluate_byo_hostname_request(&Method::POST, &uri, &cross_site, CANONICAL),
            Some(LoopbackRefusal::CrossSite)
        );
        assert_eq!(
            evaluate_byo_hostname_request(&Method::GET, &uri, &cross_site, CANONICAL),
            Some(LoopbackRefusal::CrossSite)
        );
    }
}
