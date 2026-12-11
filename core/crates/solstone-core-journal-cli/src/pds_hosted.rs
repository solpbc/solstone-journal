// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Engine, error, output};
use serde_json::{Value, json};
use solstone_core_sol_link::{committed::load_committed_identity, home_reach::sign_pds_action};
use std::{
    io::{self, Read, Write},
    path::Path,
    process::Stdio,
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

fn action(root: &Path, payload: Value) -> io::Result<Value> {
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

pub(super) fn preview(root: &Path, args: &[&str]) -> Option<io::Result<String>> {
    let input = match args {
        ["address"] => json!({"action":"address"}),
        ["bindings"] => json!({"action":"status"}),
        ["reserve", label] => json!({"action":"reserve","label":label}),
        ["withdraw", attempt, "--confirm"] => {
            json!({"action":"withdraw","attempt":attempt,"confirm":true})
        }
        _ => return None,
    };
    Some(action(root, input).map(|v| format!("{v}\n")))
}

pub(super) fn certificate(engine: &Engine, id: &str) -> io::Result<String> {
    engine.run(&[
        "exec",
        "--user",
        "65532:65532",
        id,
        "/opt/pds/manage",
        "certificate",
    ])
}

pub(super) fn serve(
    engine: &Engine,
    id: &str,
    root: &Path,
    host: &str,
    replace: bool,
) -> io::Result<String> {
    let binding = engine.run(&["port", id, "4800/tcp"])?;
    let address: std::net::SocketAddrV4 =
        binding.trim().parse().map_err(|_| error("invalid_port"))?;
    if !address.ip().is_loopback() {
        return Err(error("invalid_port"));
    }
    let cert = certificate(engine, id)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let (stop, rx) = tokio::sync::watch::channel(false);
        let process =
            solstone_core_mcp_endpoint::pds::serve(root, host, address.port(), &cert, replace, rx);
        tokio::pin!(process);
        tokio::select! {
            result=&mut process=>result?,
            result=tokio::signal::ctrl_c()=>{result?; stop.send_replace(true);}
        }
        Ok(String::new())
    })
}

fn read_input() -> io::Result<String> {
    let mut text = String::new();
    io::stdin().lock().take(65537).read_to_string(&mut text)?;
    if text.is_empty() || text.len() > 65536 {
        return Err(error("invalid_input"));
    }
    Ok(text)
}

// Transfer credentials over a private pipe. They do not enter arguments,
// environment variables, the portal's account service or journal settings.
fn local(engine: &Engine, id: &str, method: &str, arg: &str, input: &str) -> io::Result<Value> {
    let mut cmd = engine.command();
    cmd.args([
        "exec",
        "-i",
        "--user",
        "65532:65532",
        id,
        "/opt/pds/manage",
        method,
        arg,
    ]);
    let mut stdin = tempfile::tempfile()?;
    writeln!(stdin, "{input}")?;
    std::io::Seek::rewind(&mut stdin)?;
    let result = output(cmd.stdin(Stdio::from(stdin)), engine.deadline)
        .map_err(|_| error("local_request_failed"))?;
    if result.trim().is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(&result)?)
}

pub(super) fn session(engine: &Engine, id: &str, host: &str, method: &str) -> io::Result<String> {
    let mut input: Value = serde_json::from_str(&read_input()?)?;
    if method == "signup" {
        if !input["recoveryKey"]
            .as_str()
            .is_some_and(|s| s.starts_with("did:key:"))
            || input.get("did").is_some()
        {
            return Err(error("recovery_key_required"));
        }
        input["handle"] = host.into();
    }
    Ok(format!(
        "{}\n",
        local(engine, id, method, "", &input.to_string())?
    ))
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

fn check_domain(domain: &str, did: &str) -> io::Result<()> {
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

fn document(host: &str, did: &str) -> io::Result<Value> {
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

fn preferred(doc: &Value, domain: &str) -> bool {
    doc["alsoKnownAs"].as_array().and_then(|a| {
        a.iter()
            .filter_map(Value::as_str)
            .find_map(|s| s.strip_prefix("at://"))
    }) == Some(domain)
}

pub(super) fn assign(
    engine: &Engine,
    id: &str,
    root: &Path,
    host: &str,
    choice: &str,
    custom: bool,
    confirm: bool,
) -> io::Result<String> {
    let token = read_input()?;
    let token = token.trim();
    if !token
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(error("invalid_token"));
    }
    let session = local(engine, id, "identity", "", token)?;
    let did = session["did"]
        .as_str()
        .ok_or_else(|| error("identity_unavailable"))?;
    let doc = document(host, did)?;
    let request = |verb: &str| -> io::Result<Value> {
        let proof = local(engine, id, "proof", choice, token)?;
        action(
            root,
            json!({"action":verb,"attempt":choice,"proof":proof["token"],"did":did,"confirm":true}),
        )
    };
    let domain = if custom {
        if !super::public_hostname(choice)
            || choice == "solstone.me"
            || choice.ends_with(".solstone.me")
            || choice.len() > 244
        {
            return Err(error("invalid_domain"));
        }
        if !confirm {
            return Ok(format!(
                "{}\n",
                json!({"name":format!("_atproto.{choice}"),"type":"TXT","value":format!("did={did}")})
            ));
        }
        choice.to_owned()
    } else {
        let response = request("publish")?;
        if response["state"] == "verified" {
            return Ok(format!("{response}\n"));
        }
        response["handle"]
            .as_str()
            .ok_or_else(|| error("missing_handle"))?
            .to_owned()
    };
    check_domain(&domain, did)?;
    if !preferred(&doc, &domain) {
        local(engine, id, "rename", &domain, token)?;
    }
    let updated = document(host, did)?;
    if !preferred(&updated, &domain) {
        return Err(error("identity_pending"));
    }
    check_domain(&domain, did)?;
    if custom {
        return Ok(format!(
            "{}\n",
            json!({"state":"verified","handle":domain,"did":did})
        ));
    }
    Ok(format!("{}\n", request("verify")?))
}
