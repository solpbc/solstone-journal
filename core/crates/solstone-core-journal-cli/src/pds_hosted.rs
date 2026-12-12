// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Local, error, field};
use serde_json::{Value, json};
use solstone_core_sol_link::{committed::load_committed_identity, home_reach::sign_pds_action};
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
    time::Duration,
};

pub(super) fn managed(host: &str) -> bool {
    host.strip_suffix(".solstone.me")
        .is_some_and(|l| l.len() == 8 && l.bytes().all(|b| matches!(b,b'a'..=b'z' | b'2'..=b'7')))
}

fn https() -> ureq::Agent {
    solstone_core_https::agent_config()
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .new_agent()
}

pub(super) fn action(root: &Path, payload: Value) -> io::Result<Value> {
    let owner = load_committed_identity(root).map_err(|_| error("identity_unavailable"))?;
    let payload = payload.to_string();
    let assertion = sign_pds_action(&owner, jiff::Timestamp::now().as_second(), &payload)
        .map_err(|_| error("signing_failed"))?;
    let body = json!({"instance_id":owner.instance_id(),"ca_pubkey":assertion.ca_pubkey_pem,
        "assertion":assertion.compact,"payload":payload});
    let mut response = https()
        .post("https://services.solstone.app/reach/pds/identity")
        .config()
        .http_status_as_error(false)
        .build()
        .content_type("application/json")
        .send(body.to_string())
        .map_err(|_| error("services_unreachable"))?;
    let text = response
        .body_mut()
        .with_config()
        .limit(65536)
        .read_to_string()
        .map_err(|_| error("unreadable_response"))?;
    let result: Value = serde_json::from_str(&text)?;
    if !response.status().is_success() {
        return Err(error(
            result["error"]
                .as_str()
                .filter(|s| s.len() <= 64 && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
                .unwrap_or("request_refused"),
        ));
    }
    Ok(result)
}

pub(super) fn require_address(root: &Path, host: &str, published: bool) -> io::Result<()> {
    if !managed(host)
        || action(
            root,
            json!({"action":if published {"ready"} else {"status"}}),
        )?["hostname"]
            != host
    {
        return Err(error("address_mismatch"));
    }
    if published {
        let result = get(
            &format!("https://{host}/xrpc/com.atproto.server.describeServer"),
            "application/json",
        )?;
        if result["did"] != format!("did:web:{host}") || result["inviteCodeRequired"] != true {
            return Err(error("endpoint_unavailable"));
        }
    }
    Ok(())
}

// The lifecycle lock serializes starts and stops. A second lock spans the
// entire serving future, including initial issuance and reconnections.
pub(super) fn listener_file(root: &Path) -> io::Result<File> {
    File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("config/.pds-serve.lock"))
}

pub(super) fn reserve_listener(root: &Path) -> io::Result<File> {
    let guard = listener_file(root)?;
    guard.try_lock().map_err(|_| error("already_serving"))?;
    File::create(root.join("config/.pds-running"))?;
    Ok(guard)
}

pub(super) fn halt_listener(root: &Path) -> io::Result<()> {
    let marker = root.join("config/.pds-running");
    if marker.try_exists()? {
        std::fs::remove_file(marker)?;
    }
    let listener = listener_file(root)?;
    let deadline = std::time::Instant::now() + Duration::from_secs(50);
    loop {
        match listener.try_lock() {
            Ok(()) => return Ok(()),
            Err(std::fs::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50))
            }
            Err(_) => return Err(error("listener_stop_unconfirmed")),
        }
    }
}

pub(super) fn preview(root: &Path, args: &[&str]) -> Option<io::Result<String>> {
    let input = match args {
        ["address"] => json!({"action":"address"}),
        ["bindings"] => json!({"action":"status"}),
        ["availability", label] => json!({"action":"availability","label":label}),
        ["reserve", label, "--confirm"] => json!({"action":"reserve","label":label,"confirm":true}),
        ["review", label, "--confirm"] => match read_input() {
            Ok(reason) => {
                json!({"action":"review","label":label,"confirm":true,"explanation":reason.trim()})
            }
            Err(e) => return Some(Err(e)),
        },
        ["withdraw", attempt, "--confirm"] => {
            json!({"action":"withdraw","attempt":attempt,"confirm":true})
        }
        _ => return None,
    };
    Some(action(root, input).map(|v| format!("{v}\n")))
}

pub(super) enum Route {
    Managed { replace: bool },
    Tunnel(Box<Tunnel>),
}

pub(super) struct Tunnel {
    pub runtime: tokio::runtime::Runtime,
    pub listener: solstone_core_mcp_endpoint::pds::OwnerTunnel,
    pub secret: String,
}

pub(super) fn serve(
    client: &Local,
    root: &Path,
    host: &str,
    route: Option<Route>,
    child: &mut std::process::Child,
    stop: Option<tokio::sync::watch::Receiver<bool>>,
) -> io::Result<()> {
    let config = &client.credentials;
    let keys = (
        field(config, "server")?,
        field(config, "client")?,
        field(config, "private")?,
    );
    let fallback;
    let runtime = if let Some(Route::Tunnel(tunnel)) = &route {
        &tunnel.runtime
    } else {
        fallback = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        &fallback
    };
    runtime.block_on(async {
        let (_keep,rx)=tokio::sync::watch::channel(false);
        let process=async {
            let proof=|| -> io::Result<solstone_core_mcp_endpoint::pds::ReachCheck>{
                let origin=host.to_owned();
                let secret=field(config,"tunnel")?.to_owned();
                Ok(std::sync::Arc::new(move || super::tunnel::verify(&origin,&secret,true)))
            };
            match &route {
                Some(Route::Managed{replace}) => solstone_core_mcp_endpoint::pds::serve(root,host,client.port,keys,(field(config,"tunnel")?.as_bytes(),proof()?),*replace,rx).await,
                Some(Route::Tunnel(tunnel))=>tunnel.listener.serve(client.port,keys,proof()?,rx).await,
                None=>std::future::pending().await,
            }
        };
        tokio::select! {
            result=process=>result,
            result=async {
                while root.join("config/.pds-running").try_exists()?{
                    if let Some(status)=child.try_wait()? {return Err(error(format!("PDS exited: {status}")));}
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
                Ok(())
            }=>result,
            result=async {
                match stop {
                    Some(mut signal) => { let _ = signal.changed().await; Ok(()) },
                    None => tokio::signal::ctrl_c().await
                }
            }=>result
        }
    })
}

pub(super) fn read_input() -> io::Result<String> {
    let mut text = String::new();
    io::stdin().lock().take(65537).read_to_string(&mut text)?;
    if text.is_empty() || text.len() > 65536 {
        return Err(error("invalid_input"));
    }
    Ok(text)
}

pub(super) fn session(
    client: &Local,
    root: &Path,
    host: &str,
    public: Option<&str>,
    input: &str,
) -> io::Result<String> {
    let mut input: Value = serde_json::from_str(input)?;
    let method = if let Some(public) = public {
        let obj = input
            .as_object_mut()
            .ok_or_else(|| error("invalid_signup"))?;
        if obj
            .keys()
            .any(|k| !matches!(k.as_str(), "email" | "password" | "inviteCode"))
        {
            return Err(error("invalid_signup"));
        }
        input["recoveryKey"] = public.into();
        input["handle"] = host.into();
        if managed(host) {
            require_address(root, host, true)?;
        }
        super::tunnel::active(client, host)?;
        "createAccount"
    } else {
        "createSession"
    };
    Ok(format!("{}\n", client.request(method, Some(input), None)?))
}

pub(super) fn resolve_default(host: &str) -> io::Result<String> {
    https()
        .get(format!("https://{host}/.well-known/atproto-did"))
        .call()
        .map_err(|_| error("resolution_unavailable"))?
        .body_mut()
        .with_config()
        .limit(512)
        .read_to_string()
        .map_err(|_| error("resolution_unavailable"))
}

fn get(url: &str, accept: &str) -> io::Result<Value> {
    let text = https()
        .get(url)
        .header("accept", accept)
        .call()
        .map_err(|_| error("resolution_unavailable"))?
        .body_mut()
        .with_config()
        .limit(65536)
        .read_to_string()
        .map_err(|_| error("resolution_unavailable"))?;
    Ok(serde_json::from_str(&text)?)
}

pub(super) fn check_domain(domain: &str, did: &str) -> io::Result<()> {
    let name = format!("_atproto.{domain}");
    let dns = get(
        &format!("https://cloudflare-dns.com/dns-query?type=TXT&name={name}"),
        "application/dns-json",
    )?;
    if dns["Status"] == 3 {
        return Err(error("dns_pending"));
    }
    if dns["Status"] != 0 || dns["TC"] == true {
        return Err(error("dns_unavailable"));
    }
    let rows = dns["Answer"]
        .as_array()
        .ok_or_else(|| error("dns_pending"))?;
    if rows.len() != 1
        || rows[0]["type"] != 16
        || rows[0]["data"] != format!("\"did={did}\"")
        || rows[0]["name"].as_str().map(|s| s.trim_end_matches('.')) != Some(&name)
    {
        return Err(error("dns_conflict"));
    }
    Ok(())
}

pub(super) fn document(host: &str, did: &str) -> io::Result<Value> {
    if !did
        .strip_prefix("did:plc:")
        .is_some_and(|v| v.len() == 24 && v.bytes().all(|b| matches!(b,b'a'..=b'z'|b'2'..=b'7')))
    {
        return Err(error("invalid_identity"));
    }
    let doc = get(&format!("https://plc.directory/{did}"), "application/json")?;
    let pds = doc["service"]
        .as_array()
        .and_then(|list| {
            list.iter().find(|item| {
                item["id"]
                    .as_str()
                    .is_some_and(|s| s.ends_with("#atproto_pds"))
                    && item["type"] == "AtprotoPersonalDataServer"
            })
        })
        .ok_or_else(|| error("pds_missing"))?;
    if doc["id"] != did || pds["serviceEndpoint"] != format!("https://{host}") {
        return Err(error("different_pds"));
    }
    Ok(doc)
}

pub(super) fn preferred(doc: &Value, domain: &str) -> bool {
    doc["alsoKnownAs"].as_array().and_then(|a| {
        a.iter()
            .filter_map(Value::as_str)
            .find_map(|s| s.strip_prefix("at://"))
    }) == Some(domain)
}

pub(super) fn assign(
    client: &Local,
    root: &Path,
    host: &str,
    choice: &str,
    verb: &str,
    confirm: bool,
    token: &str,
) -> io::Result<String> {
    let fallback = verb == "default";
    let custom = verb == "domain" || fallback;
    let token = token.trim();
    if !token
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(error("invalid_token"));
    }
    let bearer = format!("Bearer {token}");
    let session = client.request("getSession", None, Some(&bearer))?;
    let did = session["did"]
        .as_str()
        .ok_or_else(|| error("identity_unavailable"))?;
    let doc = document(host, did)?;
    let request = |verb: &str, attempt: &str, handle: Option<&str>| -> io::Result<Value> {
        if attempt.len() != 36 || !attempt.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            return Err(error("invalid_attempt"));
        }
        let method = format!(
            "getServiceAuth?aud=did:web:services.solstone.app:pds:{attempt}&lxm=app.solstone.pds.claim&exp={}",
            jiff::Timestamp::now().as_second() + 60
        );
        let proof = client.request(&method, None, Some(&bearer))?;
        action(
            root,
            json!({"action":verb,"attempt":attempt,"handle":handle,"proof":proof["token"],"did":did,"confirm":true}),
        )
    };
    let domain = if fallback {
        host.to_owned()
    } else if custom {
        let choice = external_domain(choice)?;
        if !confirm {
            return Ok(format!(
                "{}\n",
                json!({"name":format!("_atproto.{choice}"),"type":"TXT","value":format!("did={did}")})
            ));
        }
        choice.to_owned()
    } else {
        let response = request(
            if verb == "reclaim" {
                "restore"
            } else {
                "publish"
            },
            choice,
            None,
        )?;
        response["handle"]
            .as_str()
            .ok_or_else(|| error("missing_handle"))?
            .to_owned()
    };
    if !fallback {
        check_domain(&domain, did)?;
    }
    if !preferred(&doc, &domain) || session["handle"] != domain {
        super::tunnel::active(client, host)?;
        client.request(
            "updateHandle",
            Some(json!({"handle":domain})),
            Some(&bearer),
        )?;
    }
    let updated = document(host, did)?;
    let fresh = client.request("getSession", None, Some(&bearer))?;
    if fresh["did"] != did || fresh["handle"] != domain || !preferred(&updated, &domain) {
        return Err(error("identity_pending"));
    }
    if fallback {
        if resolve_default(host)?.trim() != did {
            return Err(error("identity_pending"));
        }
    } else {
        check_domain(&domain, did)?;
    }
    if custom && !managed(host) {
        return Ok(format!(
            "{}\n",
            json!({"state":"verified","handle":domain,"did":did,"cleanup_pending":false})
        ));
    }
    if custom {
        let status = action(root, json!({"action":"status"}))?;
        let rows = status["handles"]
            .as_array()
            .ok_or_else(|| error("invalid_state"))?;
        let mut pending = false;
        for row in rows
            .iter()
            .filter(|h| h["did"] == did && h["state"] == "active")
        {
            let attempt = row["attempt"]
                .as_str()
                .ok_or_else(|| error("missing_attempt"))?;
            let result = request("park", attempt, Some(&domain))?;
            pending = result["cleanup_pending"] == true;
        }
        return Ok(format!(
            "{}\n",
            json!({"state":"verified","handle":domain,"did":did,"cleanup_pending":pending})
        ));
    }
    Ok(format!("{}\n", request("verify", choice, None)?))
}

fn external_domain(input: &str) -> io::Result<String> {
    crate::pds_policy::external_domain(input).ok_or_else(|| error("invalid_domain"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn external_authorities_have_separate_rules() {
        assert_eq!(
            external_domain("support.BÜCHER.org").unwrap(),
            "support.xn--bcher-kva.org"
        );
        assert_eq!(external_domain("a.example.org").unwrap(), "a.example.org");
        for bad in [
            "sub.solstone.me",
            "a.b.SOLSTONE.me",
            "solstone.me",
            "solstone。me",
            "example.123",
            "a.local",
            "name.org.",
            "pаul.org",
            "🎡.com",
            "x\u{200b}y.org",
        ] {
            assert!(external_domain(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn serving_has_a_separate_lifetime() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("config")).unwrap();
        let guard = reserve_listener(root.path()).unwrap();
        assert!(reserve_listener(root.path()).is_err());
        drop(guard);
        halt_listener(root.path()).unwrap();
        assert!(!root.path().join("config/.pds-running").exists());
    }
}
