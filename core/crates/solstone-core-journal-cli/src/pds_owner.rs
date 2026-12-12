// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop control plane. Keep sign-in input and one-use migration invites
//! out of persistent state. Access tokens stay in this process.

use super::{directory, error, execute, field, hosted, load, random, recovery, save, tunnel};
use crate::pds_policy;
use serde_json::{Value, json};
use solstone_core_journal_io::JournalRoot;
use std::{
    io,
    path::Path,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

struct Approval {
    token: String,
    at: Instant,
    plan: Value,
}

struct Service {
    _lifetime: tokio::sync::watch::Sender<bool>,
    task: thread::JoinHandle<io::Result<String>>,
}

#[derive(Default)]
pub struct Atmosphere {
    approval: Option<Approval>,
    service: Option<Service>,
}

fn config(root: &Path) -> io::Result<Value> {
    let dir = root.join("pds");
    if !dir.try_exists()? {
        return Ok(Value::Null);
    }
    directory(&dir)?;
    load(&dir.join("instance.json"))
}

fn account(root: &Path) -> io::Result<Value> {
    let live = root.join("pds/live");
    if !live.try_exists()? || live.join("new").try_exists()? {
        return Ok(Value::Null);
    }
    for dir in [&live, &live.join("store"), &live.join("store/data")] {
        directory(dir)?;
    }
    use rusqlite::{Connection, OpenFlags, OptionalExtension};
    let db = Connection::open_with_flags(
        live.join("store/data/accounts.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(io::Error::other)?;
    let mut identity = db.query_row("SELECT did,handle,state FROM account LIMIT 1", [], |r| {
        Ok(json!({
            "did":r.get::<_,String>(0)?,"handle":r.get::<_,String>(1)?,"state":r.get::<_,String>(2)?
        }))
    })
    .optional()
    .map_err(io::Error::other)?
    .unwrap_or_default();
    if let Some(did) = identity["did"].as_str() {
        let migration = db.query_row(
            "SELECT state, blobs_done, blobs_total, out_operation_json IS NOT NULL FROM migration
             WHERE did=?1 ORDER BY updated_at DESC LIMIT 1",
            [did], |r| Ok(json!({
                "phase":r.get::<_,String>(0)?, "synced":r.get::<_,i64>(1)?,
                "total":r.get::<_,i64>(2)?, "signed":r.get::<_,bool>(3)?
            }))
        ).optional().map_err(io::Error::other)?;
        if let Some(transfer) = migration {
            identity["transfer"] = transfer;
        }
    }
    Ok(identity)
}

fn call(root: &Path, args: &[&str], input: &str) -> io::Result<String> {
    execute(root, args, input, None).map(|s| s.trim().to_owned())
}

fn bindings(root: &Path) -> io::Result<Value> {
    hosted::action(root, json!({"action":"status"}))
}

fn handle_row<'a>(status: &'a Value, label: &str) -> Option<&'a Value> {
    status["handles"]
        .as_array()?
        .iter()
        .find(|row| row["label"] == label)
}

fn normalize(host: &str, kind: &str, name: &str) -> io::Result<String> {
    match kind {
        "default" => Ok(host.into()),
        "domain" => pds_policy::external_domain(name).ok_or_else(|| error("invalid_domain")),
        "chosen" if hosted::managed(host) => {
            let local = pds_policy::classify(name);
            match local["state"].as_str() {
                Some("eligible" | "review") => {
                    Ok(format!("{}.solstone.me", field(&local, "label")?))
                }
                Some("invalid") => Err(error("invalid_name")),
                _ => Err(error("unavailable")),
            }
        }
        _ => Err(error("invalid_choice")),
    }
}

fn selection(root: &Path, host: &str, label: &str, reserve: bool) -> io::Result<Value> {
    let status = bindings(root)?;
    if status["hostname"] != host {
        return Err(error("address_mismatch"));
    }
    if let Some(row) = handle_row(&status, label) {
        return match row["state"].as_str() {
            Some("approved" | "pending" | "publishing" | "parked") => Ok(row.clone()),
            Some("review") => Ok(row.clone()),
            _ => Err(error("unavailable")),
        };
    }
    hosted::action(
        root,
        json!({"action":if reserve{"reserve"}else{"availability"},"label":label,"confirm":reserve}),
    )
}

fn update(root: &Path, cfg: &Value) -> io::Result<()> {
    let _lock = super::lock_instance(root)?;
    let _listener;
    let _writer;
    if cfg["retired"] == true {
        // Same order as start. Neither a competing CLI nor a previous
        // helper can acquire the store while retirement is committed.
        _listener = hosted::listener_file(root)?;
        _listener.try_lock().map_err(|_| error("pause_first"))?;
        _writer = super::offline(&root.join("pds"))?;
    }
    let mut current = config(root)?;
    if current["host"] != cfg["host"]
        || current["port"] != cfg["port"]
        || current["retired"] == true
    {
        return Err(error("stale"));
    }
    if cfg["retired"] == true && current["desktop"]["enabled"] != false {
        return Err(error("pause_first"));
    }
    current["desktop"] = cfg["desktop"].clone();
    current["retired"] = cfg["retired"].clone();
    save(&root.join("pds/instance.json"), &current)
}

fn check(root: &JournalRoot) -> io::Result<&Path> {
    root.revalidate_canonical_binding()
        .map_err(|_| error("journal_changed"))?;
    let p = root.canonical_path();
    if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(p) {
        return Err(error("journal_changed"));
    }
    Ok(p)
}

fn reconcile(cfg: &Value, identity: &Value, rows: &[Value]) -> (bool, bool) {
    let plan = &cfg["desktop"]["plan"];
    let mut pending = cfg["desktop"]["pending"] == true;
    let mut cleanup = false;
    for row in rows.iter().filter(|r| r["did"] == identity["did"]) {
        if (!cfg["desktop"]["withdrawal"].is_null()
            && row["attempt"] == cfg["desktop"]["withdrawal"])
            || row["state"] == "retiring"
            || (row["state"] == "parked" && row["cleanup_pending"] == true)
        {
            cleanup = true;
        }
        if plan["kind"] == "chosen"
            && row["attempt"] == plan["attempt"]
            && !plan["attempt"].is_null()
            && row["state"] == "active"
            && identity["handle"] == plan["handle"]
        {
            pending = false;
        }
    }
    if (plan["kind"] == "domain" || plan["kind"] == "default")
        && identity["handle"] == plan["handle"]
        && !rows
            .iter()
            .any(|r| r["did"] == identity["did"] && r["state"] == "active")
    {
        pending = false;
    }
    (pending, cleanup)
}

fn require_enabled(cfg: &Value, plan: &Value) -> io::Result<()> {
    if !cfg.is_null()
        && matches!(plan["purpose"].as_str(), Some("change" | "create" | "move"))
        && cfg["desktop"]["enabled"] != true
    {
        return Err(error("resume_first"));
    }
    Ok(())
}

fn command(input: &Value) -> &str {
    input["action"].as_str().unwrap_or("")
}

impl Drop for Atmosphere {
    fn drop(&mut self) {
        let _ = self.drain();
    }
}

impl Atmosphere {
    pub fn drain(&mut self) -> io::Result<()> {
        self.approval = None;
        if let Some(service) = self.service.take() {
            drop(service._lifetime);
            let _ = service.task.join().map_err(|_| error("worker_panicked"))?;
        }
        Ok(())
    }

    pub fn bound(root: &Path) -> bool {
        bindings(root).is_ok()
    }

    pub fn verify_dns(root: &JournalRoot) -> io::Result<Value> {
        let path = check(root)?;
        let cfg = config(path)?;
        let id = account(path)?;
        let host = field(&cfg, "host")?;
        let did = field(&id, "did")?;
        let name = field(&id, "handle")?;
        if name == host || !super::public_hostname(name) {
            return Err(error("invalid_domain"));
        }
        let doc = hosted::document(host, did)?;
        if !hosted::preferred(&doc, name) {
            return Err(error("identity_pending"));
        }
        hosted::check_domain(name, did)?;
        if account(path)? != id {
            return Err(error("stale"));
        }
        Ok(json!({"verified":true,"handle":name,"did":did}))
    }

    pub fn state(root: &JournalRoot, host_view: bool) -> io::Result<Value> {
        let path = check(root)?;
        let cfg = config(path)?;
        let mut result =
            json!({"host":cfg["host"],"retired":cfg["retired"]==true,"viewer_host":host_view});
        if !cfg.is_null() {
            result["managed"] = cfg["desktop"].is_object().into();
            let mut identity = account(path)?;
            if !host_view && let Some(object) = identity.as_object_mut() {
                object.remove("transfer");
            }
            result["needs_handle"] = (identity["handle"].is_string()
                && identity["handle"] == cfg["desktop"]["withdrawing_handle"])
                .into();
            result["identity"] = identity;
            result["running"] = match call(path, &["status"], "").as_deref() {
                Ok("running") => true.into(),
                Ok("configured" | "stopped") => false.into(),
                _ => Value::Null,
            };
            result["checked"] = cfg["desktop"]["checked"].clone();
            result["verified"] = cfg["desktop"]["verified"].clone();
            if host_view {
                result["plan"] = cfg["desktop"]["plan"].clone();
                result["pending"] = cfg["desktop"]["pending"].clone();
                result["cleanup"] = cfg["desktop"]["cleanup"].clone();
                result["paused"] = (cfg["desktop"]["enabled"] == false).into();
            }
        }
        if host_view {
            result["confirmed"] = recovery::confirmed(path)
                .is_ok_and(|key| {
                    let live = path.join("pds/live");
                    if !live.exists() {
                        return true;
                    }
                    load(&live.join("control.json"))
                        .is_ok_and(|c| recovery::public(&key).is_ok_and(|id| c["recovery"] == id))
                })
                .into();
        }
        Ok(result)
    }

    fn start(&mut self, root: Arc<JournalRoot>, cfg: &Value) -> io::Result<()> {
        if self.service.as_ref().is_some_and(|s| !s.task.is_finished()) {
            return Ok(());
        }
        let host = field(cfg, "host")?.to_owned();
        let port = cfg["desktop"]["plan"]["ingress"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        let lease =
            solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(root.clone())
                .map_err(|_| error("journal_changed"))?;
        let (tx, rx) = tokio::sync::watch::channel(false);
        let task = thread::Builder::new()
            .name("journal-pds".into())
            .spawn(move || {
                let mut args = vec!["serve", "--confirm", &host];
                if !hosted::managed(&host) {
                    args.extend(["--tunnel-port", &port]);
                }
                let _admission = lease;
                execute(check(&root)?, &args, "", Some(rx))
            })?;
        self.service = Some(Service {
            _lifetime: tx,
            task,
        });
        Ok(())
    }

    pub fn resume(&mut self, root: Arc<JournalRoot>) -> io::Result<()> {
        let path = check(&root)?;
        let cfg = config(path)?;
        if cfg["desktop"]["enabled"] == true && cfg["retired"] != true {
            self.start(root, &cfg)?;
        }
        Ok(())
    }

    fn confirm(&mut self, req: &Value) -> io::Result<Value> {
        let approval = self.approval.take().ok_or_else(|| error("stale"))?;
        let plan = &approval.plan;
        if approval.at.elapsed() > Duration::from_secs(600)
            || req["token"] != approval.token
            || req["plan"] != *plan
            || req["consent"] != true
            || (plan["kind"] != "default" && req["name_consent"] != true)
        {
            return Err(error("stale"));
        }
        Ok(approval.plan)
    }

    pub fn submit(&mut self, root: Arc<JournalRoot>, req: &Value) -> io::Result<Value> {
        let path = check(&root)?;
        let mut cfg = config(path)?;
        if cfg["retired"] == true {
            return Err(error("retired"));
        }
        let action = command(req);
        if action != "confirm" {
            self.approval = None;
        }
        if !cfg.is_null() && cfg["desktop"].is_null() {
            return Err(error("unmanaged"));
        }
        match action {
            "transfer" | "transfer_code" => {
                let host = field(&cfg, "host")?;
                if req["host"] != host
                    || cfg["desktop"]["enabled"] != true
                    || call(path, &["status"], "")? != "running"
                {
                    return Err(error("stale"));
                }
                let id = account(path)?;
                if action == "transfer_code" {
                    let did = field(&id, "did")?;
                    if req["did"] != did || req["confirm"] != true {
                        return Err(error("stale"));
                    }
                    use rusqlite::{Connection, OpenFlags, OptionalExtension};
                    let db = Connection::open_with_flags(
                        path.join("pds/live/store/data/accounts.sqlite"),
                        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
                    )
                    .map_err(io::Error::other)?;
                    let code:Option<String>=db.query_row("SELECT token FROM email_token WHERE did=?1 AND purpose='plc_operation' AND julianday(expires_at)>julianday('now') ORDER BY expires_at DESC LIMIT 1",[did],|r|r.get(0)).optional().map_err(io::Error::other)?;
                    return Ok(json!({"code":code}));
                }
                let direction = field(req, "direction")?;
                match direction {
                    "out" if id["state"] == "active" && req["did"] == id["did"] => {}
                    "in" if cfg["migrations"] == true && req["did"] == id["did"] => {}
                    _ => return Err(error("stale")),
                }
                let creds = load(&path.join("pds/local.json"))?;
                let key = ring::hmac::Key::new(
                    ring::hmac::HMAC_SHA256,
                    field(&creds, "handoff")?.as_bytes(),
                );
                let message = format!("{}.{direction}", jiff::Timestamp::now().as_millisecond());
                let sig = ring::hmac::sign(&key, message.as_bytes());
                use std::fmt::Write;
                let mut ticket = format!("{message}.");
                for b in sig.as_ref() {
                    write!(ticket, "{b:02x}").unwrap();
                }
                Ok(json!({"ticket":ticket}))
            }
            "address" => {
                let address = hosted::action(path, json!({"action":"address"}))?;
                let host = field(&address, "hostname")?;
                if !hosted::managed(host) {
                    return Err(error("invalid_endpoint"));
                }
                Ok(json!({"host":host}))
            }
            "tunnel" => {
                let host = field(req, "host")?;
                tunnel::preflight(host, field(req, "ingress")?)?;
                Ok(json!({"host":host}))
            }
            "lookup" | "review" => {
                let host = field(req, "host")?;
                let handle = normalize(host, "chosen", field(req, "label")?)?;
                let label = handle.trim_end_matches(".solstone.me");
                let row = selection(path, host, label, false)?;
                if action == "review" {
                    if row["state"] != "review" || !row["ticket"].is_null() {
                        return Err(error("stale"));
                    }
                    let reason = field(req, "reason")?.trim();
                    if reason.is_empty() || reason.len() > 1800 {
                        return Err(error("explanation_required"));
                    }
                    let receipt = hosted::action(
                        path,
                        json!({"action":"review","label":label,"confirm":true,"explanation":reason}),
                    )?;
                    if receipt["state"] != "review" || !receipt["ticket"].is_string() {
                        return Err(error("review_unconfirmed"));
                    }
                    return Ok(
                        json!({"state":"review","ticket":receipt["ticket"],"expires":receipt["expires_at"]}),
                    );
                }
                Ok(
                    json!({"state":row["state"],"ticket":row["ticket"],"expires":row["expires_at"],"handle":handle}),
                )
            }
            "preview" => {
                let host = field(req, "host")?;
                let ingress = req["ingress"].as_str().unwrap_or("");
                let kind = field(req, "kind")?;
                let handle = normalize(host, kind, req["label"].as_str().unwrap_or(""))?;
                let purpose = field(req, "purpose")?;
                require_enabled(&cfg, req)?;
                let identity = account(path)?;
                match purpose {
                    "create" | "move" if identity.is_null() => {}
                    "change"
                        if identity["state"] == "active"
                            && (handle != identity["handle"]
                                || (cfg["desktop"]["pending"] == true
                                    && cfg["desktop"]["plan"]["handle"] == handle)) => {}
                    "withdraw" if !identity.is_null() && kind == "chosen" => {}
                    "detach" if !cfg.is_null() && kind == "default" => {}
                    _ => return Err(error("stale")),
                }
                if !cfg.is_null()
                    && (cfg["host"] != host
                        || cfg["desktop"]["plan"]["ingress"].as_str().unwrap_or("") != ingress)
                {
                    return Err(error("address_mismatch"));
                }
                let mut attempt = Value::Null;
                if purpose == "detach" {
                    // Local retirement must remain possible during an outage.
                    if cfg["desktop"]["enabled"] != false {
                        return Err(error("pause_first"));
                    }
                } else if hosted::managed(host) {
                    let status = bindings(path)?;
                    if status["hostname"] != host {
                        return Err(error("address_mismatch"));
                    }
                    if kind == "chosen" {
                        let label = handle.trim_end_matches(".solstone.me");
                        if purpose == "withdraw" {
                            let row = handle_row(&status, label).ok_or_else(|| error("stale"))?;
                            if row["did"] != identity["did"]
                                || !matches!(row["state"].as_str(), Some("parked" | "active"))
                            {
                                return Err(error("stale"));
                            }
                            attempt = row["attempt"].clone();
                        } else {
                            let row = selection(path, host, label, false)?;
                            if !matches!(
                                row["state"].as_str(),
                                Some("eligible" | "pending" | "approved" | "parked" | "publishing")
                            ) {
                                return Err(error("unavailable"));
                            }
                            attempt = row["attempt"].clone();
                        }
                    }
                } else {
                    tunnel::validate(host, ingress)?;
                    if cfg.is_null() {
                        tunnel::preflight(host, ingress)?;
                    }
                }
                let email = if purpose == "create" {
                    field(req, "email")?.trim()
                } else {
                    ""
                };
                if purpose == "create" && (email.len() > 254 || !email.contains('@')) {
                    return Err(error("invalid_email"));
                }
                let plan = json!({"host":host,"ingress":ingress,"purpose":purpose,"kind":kind,"handle":handle,"attempt":attempt,"identity":identity,"email":email});
                let token = random()?;
                self.approval = Some(Approval {
                    token: token.clone(),
                    at: Instant::now(),
                    plan: plan.clone(),
                });
                Ok(json!({"token":token,"plan":plan}))
            }
            "confirm" => {
                let mut plan = self.confirm(req)?;
                require_enabled(&cfg, &plan)?;
                if account(path)? != plan["identity"] {
                    return Err(error("stale"));
                }
                let hostname = field(&plan, "host")?.to_owned();
                let host = hostname.as_str();
                if !cfg.is_null() && cfg["host"] != host {
                    return Err(error("stale"));
                }
                if plan["purpose"] == "detach" {
                    if cfg["desktop"]["enabled"] != false
                        || call(path, &["status"], "")? == "running"
                    {
                        return Err(error("pause_first"));
                    }
                    cfg["retired"] = true.into();
                    update(path, &cfg)?;
                    return Ok(json!({"retired":true}));
                }
                if plan["purpose"] == "withdraw" {
                    let status = bindings(path)?;
                    let label = field(&plan, "handle")?.trim_end_matches(".solstone.me");
                    let row = handle_row(&status, label).ok_or_else(|| error("stale"))?;
                    if row["attempt"] != plan["attempt"]
                        || row["did"] != plan["identity"]["did"]
                        || status["hostname"] != host
                    {
                        return Err(error("stale"));
                    }
                    // A lost receipt must leave the cleanup visible until a fresh
                    // status confirms removal of this specific assignment.
                    cfg["desktop"]["cleanup"] = true.into();
                    cfg["desktop"]["withdrawal"] = row["attempt"].clone();
                    if plan["identity"]["handle"] == plan["handle"] {
                        cfg["desktop"]["withdrawing_handle"] = plan["handle"].clone();
                        cfg["desktop"]["verified"] = Value::Null;
                    }
                    update(path, &cfg)?;
                    let receipt = hosted::action(
                        path,
                        json!({"action":"withdraw","attempt":row["attempt"],"confirm":true}),
                    )?;
                    if receipt["state"] == "withdrawn" {
                        let latest = bindings(path)?;
                        if let Some(rows) = latest["handles"].as_array() {
                            let (_, cleanup) = reconcile(&cfg, &plan["identity"], rows);
                            cfg["desktop"]["cleanup"] = cleanup.into();
                            update(path, &cfg)?;
                        }
                    }
                    return Ok(receipt);
                }
                let _ = recovery::confirmed(path)?;
                if hosted::managed(host) {
                    hosted::require_address(path, host, false)?;
                }
                if plan["kind"] == "chosen" {
                    let label = field(&plan, "handle")?.trim_end_matches(".solstone.me");
                    let row = selection(path, host, label, true)?;
                    if !matches!(
                        row["state"].as_str(),
                        Some("pending" | "approved" | "parked" | "publishing")
                    ) || (!plan["attempt"].is_null() && row["attempt"] != plan["attempt"])
                    {
                        return Err(error("stale"));
                    }
                    plan["attempt"] = field(&row, "attempt")?.into();
                    plan["expires"] = row["expires_at"].clone();
                }
                check(&root)?;
                let mut public = plan.clone();
                public.as_object_mut().unwrap().remove("email");
                let mut desktop = cfg["desktop"].clone();
                desktop["pending"] =
                    (plan["kind"] != "default" || plan["purpose"] == "change").into();
                desktop["plan"] = public;
                desktop["enabled"] = true.into();
                if cfg.is_null() {
                    let port = free_port(field(&plan, "ingress")?)?;
                    let mut args = vec!["init", host, port.as_str()];
                    if plan["purpose"] == "move" {
                        args.push("--accept-migrations")
                    }
                    let _lock = super::lock_instance(path)?;
                    super::initialize(path, &args, Some(&desktop))?;
                    cfg = config(path)?;
                } else {
                    cfg["desktop"] = desktop;
                    update(path, &cfg)?;
                }
                self.finish(root, cfg, req, Some(&plan))
            }
            "pause" => {
                if cfg.is_null() || req["host"] != cfg["host"] {
                    return Err(error("stale"));
                }
                cfg["desktop"]["enabled"] = false.into();
                update(path, &cfg)?;
                self.drain()?;
                call(path, &["stop"], "")?;
                Ok(json!({"paused":true}))
            }
            "resume" | "verify" => {
                if cfg.is_null() || req["host"] != cfg["host"] {
                    return Err(error("stale"));
                }
                if action == "resume" {
                    cfg["desktop"]["enabled"] = true.into();
                    update(path, &cfg)?;
                }
                self.finish(root, cfg, req, None)
            }
            "names" if cfg["host"].as_str().is_some_and(hosted::managed) => {
                let status = bindings(path)?;
                if status["hostname"] != cfg["host"] {
                    return Err(error("address_mismatch"));
                }
                let rows = status["handles"]
                    .as_array()
                    .ok_or_else(|| error("invalid_state"))?;
                let identity = account(path)?;
                if !identity.is_null() {
                    let (pending, cleanup) = reconcile(&cfg, &identity, rows);
                    cfg["desktop"]["pending"] = pending.into();
                    cfg["desktop"]["cleanup"] = cleanup.into();
                    update(path, &cfg)?;
                }
                Ok(status)
            }
            "restore" if cfg.is_null() => {
                let host = field(req, "host")?;
                let ingress = field(req, "ingress")?;
                if hosted::managed(host) {
                    hosted::require_address(path, host, false)?;
                } else {
                    tunnel::validate(host, ingress)?;
                }
                let file = field(req, "file")?;
                if !file.ends_with(".snapshot")
                    || file.len() > 180
                    || !file
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
                {
                    return Err(error("invalid_backup"));
                }
                let from = path.join(file);
                if !std::fs::symlink_metadata(&from)?.is_file() {
                    return Err(error("invalid_backup"));
                }
                let key = recovery::confirmed(path)?;
                let _lock = super::lock_instance(path)?;
                if path.join("pds").try_exists()? {
                    return Err(error("empty_destination_required"));
                }
                // Never install config or secrets from an unauthenticated archive.
                let tmp = tempfile::Builder::new()
                    .prefix(".pds-restore-")
                    .tempdir_in(path)?;
                std::fs::File::create_new(tmp.path().join("unused"))?;
                let live = super::snapshot::stage(tmp.path(), &from, host, &key)?;
                std::fs::rename(live.path(), tmp.path().join("live"))?;
                std::fs::remove_file(tmp.path().join("unused"))?;
                let port: u16 = free_port(ingress)?.parse().map_err(io::Error::other)?;
                let control = load(&tmp.path().join("live/control.json"))?;
                let mut desktop = control["desktop"].clone();
                if desktop.is_null() {
                    desktop = json!({"plan":{"purpose":"restored"},"enabled":false});
                }
                desktop["plan"]["host"] = host.into();
                desktop["plan"]["ingress"] = ingress.into();
                desktop["verified"] = Value::Null;
                desktop["checked"] = Value::Null;
                let settings = json!({"host":host,"port":port,"migrations":control["migrations"]==true,"desktop":desktop});
                save(&tmp.path().join("instance.json"), &settings)?;
                check(&root)?;
                recovery::bind(path, &key)?;
                std::fs::rename(tmp.path(), path.join("pds"))?;
                drop(_lock);
                if settings["desktop"]["enabled"] == true {
                    self.start(root, &settings)?;
                }
                Ok(json!({"restored":true}))
            }
            "snapshot" => {
                if cfg.is_null() || req["host"] != cfg["host"] {
                    return Err(error("stale"));
                }
                let file = format!("server-{}.snapshot", jiff::Timestamp::now().as_second());
                let out = path.join(&file);
                let running = cfg["desktop"]["enabled"] == true;
                let file_path = out.to_str().ok_or_else(|| error("invalid_path"))?;
                if running {
                    self.drain()?;
                }
                let saved = call(path, &["backup", file_path], "");
                let restarted = if running {
                    self.start(root, &cfg)
                } else {
                    Ok(())
                };
                saved?;
                restarted?;
                Ok(json!({"file":file}))
            }
            _ => Err(error("invalid_action")),
        }
    }

    fn finish(
        &mut self,
        root: Arc<JournalRoot>,
        mut cfg: Value,
        req: &Value,
        plan: Option<&Value>,
    ) -> io::Result<Value> {
        let path = check(&root)?;
        let host = field(&cfg, "host")?.to_owned();
        let args = ["check-reach"];
        if cfg["desktop"]["enabled"] == true
            && call(path, &["status"], "").as_deref().ok() != Some("running")
        {
            self.start(root.clone(), &cfg)?;
            let deadline = Instant::now() + Duration::from_secs(25);
            while call(path, &["status"], "").as_deref().ok() != Some("running") {
                if self.service.as_ref().is_some_and(|s| s.task.is_finished()) {
                    let service = self.service.take().unwrap();
                    service.task.join().map_err(|_| error("start_failed"))??;
                    return Err(error("start_failed"));
                }
                if Instant::now() > deadline {
                    return Err(error("start_pending"));
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
        call(path, &args, "")?;
        cfg["desktop"]["checked"] = jiff::Timestamp::now().as_second().into();
        update(path, &cfg)?;
        let mut identity = account(path)?;
        let mut token = None;
        if let Some(plan) = plan {
            if identity != plan["identity"] {
                return Err(error("stale"));
            }
            check(&root)?;
            if plan["purpose"] == "move" {
                if cfg["migrations"] != true {
                    return Err(error("migration_disabled"));
                }
                return Ok(json!({"invite":call(path,&["invite"],"")?}));
            }
            if plan["purpose"] == "create" {
                let password = field(req, "password")?;
                if password.is_empty() {
                    return Err(error("password_required"));
                }
                let signup = json!({"inviteCode":call(path,&["invite"],"")?,"email":plan["email"],"password":password});
                let result: Value = serde_json::from_str(&call(
                    path,
                    &["signup", "--confirm", &host],
                    &signup.to_string(),
                )?)?;
                identity = account(path)?;
                if result["did"] != identity["did"] || identity.is_null() {
                    return Err(error("identity_pending"));
                }
                token = Some(field(&result, "accessJwt")?.to_string());
            }
            if plan["kind"] != "default" || plan["purpose"] == "change" {
                let did = field(&identity, "did")?;
                let handle = field(plan, "handle")?;
                if plan["kind"] == "domain" {
                    hosted::check_domain(handle, did)?;
                }
                let access = match token {
                    Some(s) => s,
                    None => {
                        let credentials =
                            json!({"identifier":did,"password":field(req,"password")?});
                        let session: Value = serde_json::from_str(&call(
                            path,
                            &["session"],
                            &credentials.to_string(),
                        )?)?;
                        if session["did"] != did {
                            return Err(error("stale"));
                        }
                        field(&session, "accessJwt")?.into()
                    }
                };
                check(&root)?;
                if plan["kind"] != "chosen" {
                    let args: &[&str] = if plan["kind"] == "default" {
                        &["default", "--confirm"]
                    } else {
                        &["domain", handle, "--confirm"]
                    };
                    let result: Value = serde_json::from_str(&call(path, args, &access)?)?;
                    cfg["desktop"]["cleanup"] = result["cleanup_pending"].clone();
                } else {
                    let status = bindings(path)?;
                    let row = handle_row(&status, handle.trim_end_matches(".solstone.me"))
                        .ok_or_else(|| error("attempt_expired"))?;
                    if status["hostname"] != host
                        || (!row["did"].is_null() && row["did"] != did)
                        || (!plan["attempt"].is_null() && row["attempt"] != plan["attempt"])
                    {
                        return Err(error("stale"));
                    }
                    let op = if row["state"] == "parked" {
                        "reclaim"
                    } else {
                        "publish"
                    };
                    let result: Value = serde_json::from_str(&call(
                        path,
                        &[op, field(row, "attempt")?, "--confirm"],
                        &access,
                    )?)?;
                    cfg["desktop"]["cleanup"] = result["cleanup_pending"].clone();
                }
                cfg["desktop"]["pending"] = false.into();
                update(path, &cfg)?;
                identity = account(path)?;
            }
        }
        if !identity.is_null() {
            let did = field(&identity, "did")?;
            let handle = field(&identity, "handle")?;
            if hosted::managed(&host) {
                let status = bindings(path)?;
                if status["hostname"] != host {
                    return Err(error("address_mismatch"));
                }
                let rows = status["handles"]
                    .as_array()
                    .ok_or_else(|| error("invalid_state"))?;
                let (pending, cleanup) = reconcile(&cfg, &identity, rows);
                cfg["desktop"]["pending"] = pending.into();
                cfg["desktop"]["cleanup"] = cleanup.into();
                update(path, &cfg)?;
            }
            let doc = hosted::document(&host, did)?;
            if !hosted::preferred(&doc, handle) {
                return Err(error("identity_pending"));
            }
            if handle == host {
                let answer = hosted::resolve_default(&host)?;
                if answer.trim() != did {
                    return Err(error("identity_pending"));
                }
            } else {
                hosted::check_domain(handle, did)?;
            }
            cfg["desktop"]["verified"] =
                json!({"at":jiff::Timestamp::now().as_second(),"handle":handle,"did":did});
            update(path, &cfg)?;
        }
        Ok(json!({"verified":!identity.is_null()}))
    }
}

// A conflicting local bind is harmless. Both ends require the fresh mTLS
// certificates before any command or public request reaches the worker.
fn free_port(ingress: &str) -> io::Result<String> {
    let mut bytes = [0u8; 2];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    let port = 49152 + (u16::from_le_bytes(bytes) % 16384);
    Ok(if port.to_string() == ingress {
        port ^ 1
    } else {
        port
    }
    .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prepared() -> Atmosphere {
        Atmosphere {
            approval: Some(Approval {
                token: "secret".into(),
                at: Instant::now(),
                plan: json!({"purpose":"create","host":"test.example.org","kind":"chosen","handle":"maya.solstone.me"}),
            }),
            service: None,
        }
    }
    #[test]
    fn consent_is_bound_to_the_preview_and_consumed_on_failure() {
        let good = json!({"token":"secret","plan":prepared().approval.take().unwrap().plan,"consent":true,"name_consent":true});
        for key in ["purpose", "host", "kind", "handle"] {
            let mut c = prepared();
            let mut req = good.clone();
            req["plan"][key] = "changed".into();
            assert!(c.confirm(&req).is_err());
            assert!(c.confirm(&good).is_err());
        }
        for key in ["token", "consent", "name_consent"] {
            let mut req = good.clone();
            req[key] = Value::Null;
            assert!(prepared().confirm(&req).is_err());
        }
        let mut expired = prepared();
        expired.approval.as_mut().unwrap().at -= Duration::from_secs(610);
        assert!(expired.confirm(&good).is_err());
        let mut c = prepared();
        assert!(c.confirm(&good).is_ok());
        assert!(c.confirm(&good).is_err());
    }
    #[test]
    fn recovery_requires_the_same_reservation_and_cleanup_receipt() {
        let cfg = json!({"desktop":{"pending":true,"plan":{"kind":"chosen","handle":"maya.solstone.me","attempt":"a"}}});
        let identity = json!({"did":"d","handle":"maya.solstone.me"});
        let row = json!({"did":"d","attempt":"a","state":"active"});
        let stale = json!({"did":"d","attempt":"b","state":"active"});
        let old = json!({"did":"d","state":"retiring"});
        assert_eq!(reconcile(&cfg, &identity, &[stale]), (true, false));
        assert_eq!(
            reconcile(&cfg, &identity, &[row.clone(), old]),
            (false, true)
        );
        let mut withdrawing = cfg.clone();
        withdrawing["desktop"]["withdrawal"] = "a".into();
        assert_eq!(
            reconcile(&withdrawing, &identity, std::slice::from_ref(&row)),
            (false, true)
        );
        assert_eq!(reconcile(&withdrawing, &identity, &[]), (true, false));
        assert_eq!(reconcile(&cfg, &identity, &[row]), (false, false));
    }

    #[test]
    fn offline_retirement_is_bound_to_the_paused_instance_and_survives_restart() {
        let temp = tempfile::tempdir().unwrap();
        let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
        let path = root.canonical_path();
        std::fs::create_dir_all(path.join("config")).unwrap();
        std::fs::create_dir(path.join("pds")).unwrap();
        std::fs::File::create_new(path.join("pds/unused")).unwrap();
        let hostname = "abcdefgh.solstone.me";
        save(
            &path.join("pds/instance.json"),
            &json!({"host":hostname,"port":12345,
            "desktop":{"enabled":false,"plan":{"host":hostname,"ingress":""}}}),
        )
        .unwrap();
        let mut control = Atmosphere::default();
        let preview =
            json!({"action":"preview","host":hostname,"kind":"default","purpose":"detach"});
        let mut approval = control.submit(root.clone(), &preview).unwrap();
        approval["action"] = "confirm".into();
        approval["consent"] = true.into();
        assert_eq!(
            control.submit(root.clone(), &approval).unwrap()["retired"],
            true
        );
        assert!(
            Atmosphere::default()
                .submit(root.clone(), &json!({"action":"resume","host":hostname}))
                .is_err()
        );
        assert!(path.join("pds/instance.json").is_file());
    }

    #[test]
    fn setup_renames_the_pending_plan_with_the_instance() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let plan = json!({"enabled":true,"plan":{"purpose":"move","host":"social.example.org"}});
        super::super::initialize(
            root,
            &["init", "social.example.org", "23456", "--accept-migrations"],
            Some(&plan),
        )
        .unwrap();
        let cfg = super::config(root).unwrap();
        assert_eq!(cfg["desktop"], plan);
        assert_eq!(cfg["migrations"], true);
    }

    #[test]
    fn paused_intent_survives_a_handle_change() {
        let cfg = json!({"desktop":{"enabled":false}});
        assert!(require_enabled(&cfg, &json!({"purpose":"change"})).is_err());
        assert!(require_enabled(&cfg, &json!({"purpose":"detach"})).is_ok());
        assert_eq!(cfg["desktop"]["enabled"], false);
    }
    #[test]
    fn owner_tunnels_cannot_request_managed_labels() {
        assert!(normalize("journal.example.org", "chosen", "maya").is_err());
        assert!(normalize("journal.example.org", "domain", "reserved.solstone.me").is_err());
        assert_eq!(
            normalize("abcdefgh.solstone.me", "chosen", "Sunshine").unwrap(),
            "sunshine.solstone.me"
        );
    }
}
