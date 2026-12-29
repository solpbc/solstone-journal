// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::Outcome;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use solstone_core_journal::resolve_current_journal;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[path = "pds_hosted.rs"]
mod hosted;
#[path = "pds_owner.rs"]
pub(crate) mod owner;
#[path = "pds_recovery.rs"]
mod recovery;
#[path = "pds_snapshot.rs"]
mod snapshot;
#[path = "pds_tunnel.rs"]
mod tunnel;

const USAGE: &str = "\
solstone journal pds address | bindings
solstone journal pds check-name LABEL | availability LABEL
solstone journal pds reserve LABEL --confirm
solstone journal pds review LABEL --confirm  (explanation on stdin)
solstone journal pds serve --confirm HOST [--replace-account]
solstone journal pds check-tunnel HOST PORT | check-reach
solstone journal pds serve --confirm HOST --tunnel-port PORT
solstone journal pds signup --confirm HOST | session  (JSON on stdin)
solstone journal pds publish ATTEMPT --confirm | reclaim ATTEMPT --confirm  (access token on stdin)
solstone journal pds domain DOMAIN [--confirm]  (access token on stdin)
solstone journal pds withdraw ATTEMPT --confirm
solstone journal pds init HOST PORT [--accept-migrations]
solstone journal pds start (foreground) | stop | status | invite
solstone journal pds migrations on|off
solstone journal pds mail FROM  (smtps:// URL on stdin)
solstone journal pds mail off
solstone journal pds backup OUTPUT
solstone journal pds restore BACKUP [--key-stdin]
";

fn error(message: impl Into<String>) -> io::Error {
    io::Error::other(message.into())
}

pub(crate) fn dispatch(args: &[OsString]) -> Outcome {
    match run(args) {
        Ok(stdout) => Outcome::LocalSuccess {
            stdout,
            stderr: String::new(),
        },
        Err(e) => Outcome::LocalFailure {
            stdout: String::new(),
            stderr: format!("pds: {e}\n"),
            exit: 1,
        },
    }
}
fn lock_instance(journal: &Path) -> io::Result<File> {
    lifecycle_lock(journal, false)
}
fn lifecycle_lock(journal: &Path, starting: bool) -> io::Result<File> {
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(journal.join("config").join(".pds.lock"))?;
    // Status can win the race just after the supervisor spawns us. Let
    // that short read finish without queuing behind a long operation.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
    loop {
        match lock.try_lock() {
            Ok(()) => return Ok(lock),
            Err(std::fs::TryLockError::WouldBlock)
                if starting && std::time::Instant::now() < deadline =>
            {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => return Err(error(format!("could not lock this journal's PDS: {e}"))),
        }
    }
}

fn public_hostname(host: &str) -> bool {
    host.len() <= 253
        && host.contains('.')
        && !host.ends_with(".localhost")
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        })
        && host
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.bytes().all(|c| c.is_ascii_lowercase()))
}

fn run(args: &[OsString]) -> io::Result<String> {
    let args = args
        .iter()
        .map(|v| v.to_str().ok_or_else(|| error("arguments require UTF-8")))
        .collect::<io::Result<Vec<_>>>()?;
    if matches!(args.as_slice(), [] | ["--help" | "-h" | "help"]) {
        return Ok(USAGE.to_owned());
    }
    if let ["check-name", label] = args.as_slice() {
        return Ok(format!("{}\n", crate::pds_policy::classify(label)));
    }
    let journal = resolve_current_journal()
        .map_err(|_| error("could not resolve journal"))?
        .path
        .canonicalize()?;

    if let Some(result) = hosted::preview(&journal, &args) {
        return result;
    }

    if let ["check-tunnel", host, port] = args.as_slice() {
        return tunnel::preflight(host, port);
    }
    // Do not keep stop or backup waiting for interactive credentials.
    let input = match args.as_slice() {
        ["signup", "--confirm", _]
        | ["session"]
        | ["publish" | "reclaim", _, "--confirm"]
        | ["domain", _]
        | ["domain", _, "--confirm"] => hosted::read_input()?,
        _ => String::new(),
    };
    execute(&journal, args.as_slice(), &input, None)
}

// Caller holds the journal's lifecycle lock. Make desktop intent visible
// in the same rename as the configuration, including on a cold start.
#[test]
fn pending_rotation_must_finish_before_server_creation() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let path = journal.join("config/journal.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, br#"{"backup":{"pending_key_revocation":{}}}"#).unwrap();
    let args = ["init", "my.example.org", "1234"];
    assert!(execute(journal, &args, "", None).is_err());
    assert!(!journal.join("pds").exists());
    fs::write(path, b"{}").unwrap();
    execute(journal, &args, "", None).unwrap();
}

fn initialize(journal: &Path, args: &[&str], desktop: Option<&Value>) -> io::Result<String> {
    let root = journal.join("pds");
    if let ["init", host, port, flags @ ..] = args {
        let port = port
            .parse::<u16>()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| error(USAGE))?;
        if !public_hostname(host) || !matches!(flags, [] | ["--accept-migrations"]) {
            return Err(error(USAGE));
        }
        if *host == "solstone.me" || host.ends_with(".solstone.me") {
            hosted::require_address(journal, host, false)?;
        }
        if root.try_exists()? {
            return Err(error("already_configured"));
        }
        if solstone_core_backup::get_backup_config(journal)
            .map_err(|_| error("journal_recovery_unavailable"))?
            .contains_key("pending_key_revocation")
        {
            return Err(error("journal_recovery_key_conflict"));
        }
        let mut builder = tempfile::Builder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o700));
        }
        builder.prefix(".pds-init-");
        let tmp = builder.tempdir_in(journal)?;
        save(
            &tmp.path().join("instance.json"),
            &json!({"host":host,"port":port,"migrations":!flags.is_empty(),"desktop":desktop}),
        )?;
        File::create_new(tmp.path().join("unused"))?;
        fs::rename(tmp.path(), &root)?;
        return Ok("configured\n".into());
    }
    Err(error(USAGE))
}

fn execute(
    journal: &Path,
    args: &[&str],
    input: &str,
    stop: Option<tokio::sync::watch::Receiver<bool>>,
) -> io::Result<String> {
    let _lock = lifecycle_lock(journal, matches!(args.first(), Some(&"start" | &"serve")))?;
    let root = journal.join("pds");
    let config = root.join("instance.json");
    if args.first() == Some(&"init") {
        return initialize(journal, args, None);
    }
    if args == ["status"] && !root.try_exists()? {
        return Ok("unconfigured\n".into());
    }
    directory(&root)?;
    if args == ["stop"] {
        hosted::halt_listener(journal)?;
        offline(&root)?;
        return Ok("stopped\n".into());
    }
    let mut settings = load(&config)?;
    let host = field(&settings, "host")?.to_owned();
    let host = host.as_str();
    if !public_hostname(host) {
        return Err(error("invalid_origin"));
    }
    let port = settings["port"]
        .as_u64()
        .and_then(|p| u16::try_from(p).ok())
        .filter(|p| *p > 0)
        .ok_or_else(|| error("invalid_port"))?;
    let live = root.join("live");
    if matches!(args, ["mail" | "migrations", _]) {
        let _guard = offline(&root)?;
        match args {
            ["migrations", mode @ ("on" | "off")] => {
                settings["migrations"] = (*mode == "on").into()
            }
            ["mail", "off"] => {
                settings["smtp"] = Value::Null;
                settings["from"] = Value::Null;
            }
            ["mail", from] if from.contains('@') && !from.contains(char::is_whitespace) => {
                let input = hosted::read_input()?;
                let url = input.trim();
                if !url.starts_with("smtps://") || url.contains(char::is_whitespace) {
                    return Err(error("invalid_smtp"));
                }
                settings["smtp"] = url.into();
                settings["from"] = (*from).into();
            }
            _ => return Err(error(USAGE)),
        }
        save(&config, &settings)?;
        return Ok("configured\n".into());
    }
    if let ["restore", file, flags @ ..] = args {
        fresh(&root)?;
        let key = match flags {
            [] => recovery::confirmed(journal)?,
            ["--key-stdin"] => recovery::read_key()?,
            _ => return Err(error(USAGE)),
        };
        let staged = snapshot::stage(&root, Path::new(file), host, &key)?;
        if !flags.is_empty() {
            recovery::adopt(journal, &key)?;
        }
        recovery::bind(journal, &key)?;
        fs::rename(staged.path(), &live)?;
        fs::remove_file(root.join("unused"))?;
        return Ok("restored\n".into());
    }
    if args == ["status"] {
        if !live.try_exists()? {
            fresh(&root)?;
            return Ok("configured\n".into());
        }
        for dir in [&live, &live.join("store"), &live.join("store/data")] {
            directory(dir)?;
        }
        if offline(&root).is_ok() {
            database(&live)?;
            return Ok("stopped\n".into());
        }
        Local::new(&root, port)?.health(host)?;
        return Ok("running\n".into());
    }
    let key = recovery::confirmed(journal)?;
    let public = recovery::public(&key)?;
    let start = matches!(args, ["start"]);
    let serving = match args {
        ["serve", "--confirm", expected, extra @ ..]
            if *expected == host
                && hosted::managed(host)
                && matches!(extra, [] | ["--replace-account"]) =>
        {
            Some(hosted::Route::Managed {
                replace: !extra.is_empty(),
            })
        }
        ["serve", "--confirm", expected, "--tunnel-port", ingress] if *expected == host => {
            let ingress = tunnel::validate(host, ingress)?;
            if port == ingress {
                return Err(error("tunnel_port_conflict"));
            }
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            let secret = random()?;
            let listener = runtime.block_on(tunnel::checked(host, ingress, secret.clone()))?;
            Some(hosted::Route::Tunnel(Box::new(hosted::Tunnel {
                runtime,
                listener,
                secret,
            })))
        }
        _ => None,
    };
    if (start || serving.is_some()) && settings["retired"] == true {
        return Err(error("retired"));
    }
    if start || serving.is_some() {
        if !live.try_exists()? {
            fresh(&root)?;
            let tmp = tempfile::tempdir_in(&root)?;
            fs::create_dir_all(tmp.path().join("store/data"))?;
            File::create_new(tmp.path().join("store/.writer"))?;
            File::create_new(tmp.path().join("new"))?;
            save(
                &tmp.path().join("control.json"),
                &json!({"host":host,"recovery":public,"admin":random()?,"jwt":random()?}),
            )?;
            fs::rename(tmp.path(), &live)?;
        }
        if root.join("unused").try_exists()? {
            fs::remove_file(root.join("unused"))?;
        }
    }
    directory(&live)?;
    directory(&live.join("store"))?;
    directory(&live.join("store/data"))?;
    let control = load(&live.join("control.json"))?;
    binding(&control, host, &public)?;
    if start || serving.is_some() {
        recovery::bind(journal, &key)?;
        let _listener = hosted::reserve_listener(journal)?;
        offline(&root)?;
        if !live.join("new").try_exists()? {
            database(&live)?;
        }
        let mut process = Worker::spawn(&live, &settings, &control, host, port, serving.is_some())?;
        let mut client = Local::new(&root, port)?;
        process.ready(&client, host)?;
        if live.join("new").try_exists()? {
            database(&live)?;
            fs::remove_file(live.join("new"))?;
        }
        if let Some(route) = &serving {
            client.credentials["tunnel"] = match route {
                hosted::Route::Tunnel(listener) => listener.secret.clone(),
                hosted::Route::Managed { .. } => random()?,
            }
            .into();
            save(&root.join("local.json"), &client.credentials)?;
        }
        drop(_lock);
        let result = hosted::serve(&client, journal, host, serving, &mut process.0, stop);
        let stopped = process.shutdown();
        result?;
        stopped?;
        return Ok(String::new());
    }
    if let ["backup", file] = args {
        let _guard = offline(&root)?;
        database(&live)?;
        snapshot::backup(&live, Path::new(file), &key, &settings)?;
        return Ok("saved\n".into());
    }
    let client = Local::new(&root, port)?;
    match args {
        ["check-reach"] => {
            client.health(host)?;
            if hosted::managed(host) {
                hosted::require_address(journal, host, true)?;
            }
            tunnel::active(&client, host)?;
            Ok("outside_ok\n".into())
        }
        ["invite"] => {
            let basic = format!(
                "Basic {}",
                STANDARD.encode(format!("admin:{}", field(&control, "admin")?))
            );
            let invite = client.request(
                "createInviteCode",
                Some(json!({"useCount":1})),
                Some(&basic),
            )?;
            Ok(format!("{}\n", field(&invite, "code")?))
        }
        ["signup", "--confirm", expected] if *expected == host => {
            hosted::session(&client, journal, host, Some(&public), input)
        }
        ["session"] => hosted::session(&client, journal, host, None, input),
        [verb @ ("publish" | "reclaim"), attempt, "--confirm"] if hosted::managed(host) => {
            hosted::assign(&client, journal, host, attempt, verb, true, input)
        }
        ["default", "--confirm"] => {
            hosted::assign(&client, journal, host, host, "default", true, input)
        }
        ["domain", domain, extra @ ..] if matches!(extra, [] | ["--confirm"]) => hosted::assign(
            &client,
            journal,
            host,
            domain,
            "domain",
            !extra.is_empty(),
            input,
        ),
        _ => Err(error(USAGE)),
    }
}

// The engine opens actors with create-if-missing. Inspect the pinned schema
// first, without ever creating an empty replacement for a public repository.
fn database(live: &Path) -> io::Result<()> {
    use rusqlite::{Connection, OpenFlags};
    use sha2::{Digest, Sha256};
    let invalid = |_| error("invalid_repository_database");
    let open = |path: &Path| {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(error("missing_repository_database"));
        }
        Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(invalid)
    };
    let data = live.join("store/data");
    let db = open(&data.join("accounts.sqlite"))?;
    // Incoming migrations can legitimately have no head before import.
    let mut stmt = db
        .prepare("SELECT did, signing_key_ref FROM account WHERE state = 'active'")
        .map_err(invalid)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(invalid)?;
    for row in rows {
        let (did, signing) = row.map_err(invalid)?;
        // FileKeyStore names a signing key with the first 16 bytes of the
        // public key digest. Do not interpret a database value as a path.
        let name = signing
            .strip_prefix("file:")
            .filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| error("invalid_signing_key_ref"))?;
        let keys = data.join("keys");
        directory(&keys)?;
        let path = keys.join(format!("{name}.key"));
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_file() || !(40..=256).contains(&meta.len()) {
            return Err(error("missing_signing_key"));
        }
        let mut prefix = [0; 9];
        File::open(path)?.read_exact(&mut prefix)?;
        if &prefix != b"did:key:z" {
            return Err(error("invalid_signing_key"));
        }

        let actors = data.join("actors");
        directory(&actors)?;
        let actor = open(&actors.join(format!("{:x}.sqlite", Sha256::digest(did.as_bytes()))))?;
        let present: bool = actor.query_row(
            "SELECT length(cid)>0 AND length(signature_blob)>0 FROM commit_obj ORDER BY rev DESC LIMIT 1",
            [], |row| row.get(0)).map_err(invalid)?;
        if !present {
            return Err(error("missing_repository_head"));
        }
    }
    Ok(())
}

fn binding(control: &Value, host: &str, public: &str) -> io::Result<()> {
    if control["host"] != host {
        return Err(error("origin_mismatch"));
    }
    if control["recovery"] != public {
        return Err(error("journal_recovery_key_changed"));
    }
    Ok(())
}
fn fresh(root: &Path) -> io::Result<()> {
    if !root.join("unused").is_file() || root.join("live").try_exists()? {
        return Err(error("empty_destination_required"));
    }
    Ok(())
}
fn directory(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0 {
        return Err(error("invalid_state_directory"));
    }
    if !meta.is_dir() {
        return Err(error("invalid_state_directory"));
    }
    Ok(())
}
fn offline(root: &Path) -> io::Result<Option<File>> {
    if !root.join("live").try_exists()? {
        return Ok(None);
    }
    let lock = File::options()
        .read(true)
        .write(true)
        .open(root.join("live/store/.writer"))?;
    lock.try_lock().map_err(|_| error("stop_pds_first"))?;
    Ok(Some(lock))
}
fn random() -> io::Result<String> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(io::Error::other)?;
    Ok(b.iter().map(|b| format!("{b:02x}")).collect())
}
fn save(path: &Path, value: &Value) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    serde_json::to_writer(&mut tmp, value)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}
fn load(path: &Path) -> io::Result<Value> {
    Ok(serde_json::from_reader(File::open(path)?.take(65537))?)
}
fn field<'a>(obj: &'a Value, key: &str) -> io::Result<&'a str> {
    obj[key]
        .as_str()
        .ok_or_else(|| error("invalid_pds_configuration"))
}

struct Worker(std::process::Child);
impl Worker {
    fn spawn(
        live: &Path,
        settings: &Value,
        control: &Value,
        host: &str,
        port: u16,
        announce: bool,
    ) -> io::Result<Self> {
        let binary = std::env::current_exe()?
            .with_file_name(format!("solstone-pds{}", std::env::consts::EXE_SUFFIX));
        let pair = || -> io::Result<_> {
            let key = rcgen::KeyPair::generate().map_err(io::Error::other)?;
            let cert = rcgen::CertificateParams::new(vec!["localhost".into(), "127.0.0.1".into()])
                .map_err(io::Error::other)?
                .self_signed(&key)
                .map_err(io::Error::other)?;
            Ok((STANDARD.encode(cert.der()), key))
        };
        let (server, server_key) = pair()?;
        let (client, client_key) = pair()?;
        let mut cmd = Command::new(binary);
        cmd.env_clear()
            .current_dir(live.join("store"))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .env("PDS_PORT", port.to_string())
            .env("PDS_BIND", "127.0.0.1")
            .env("PDS_HOSTNAME", host)
            .env("PDS_SERVICE_DID", format!("did:web:{host}"))
            .env("PDS_DATA_DIRECTORY", "data")
            .env("PDS_PASSKEY_RP_ID", host)
            .env("PDS_SERVICE_HANDLE_DOMAINS", host)
            .env("PDS_PRODUCTION", "true")
            .env("PDS_INVITE_REQUIRED", "true")
            .env("PDS_TRUSTED_PROXY_HOPS", "1")
            .env("PDS_DURABILITY_PROFILE", "sql")
            .env("PDS_RECOVERY_KEY_RESET", "true")
            .env("PDS_DID_PLC_URL", "https://plc.directory")
            .env("PDS_DPOP_NONCE_REQUIRED", "true")
            .env("PDS_OWNER_ORIGIN", host)
            .env("PDS_BSKY_APP_VIEW_DID", "did:web:api.bsky.app")
            .env("PDS_BSKY_APP_VIEW_URL", "https://api.bsky.app")
            .env("RUST_LOG", "error")
            .env(
                "PDS_ACCEPTING_MIGRATIONS",
                (settings["migrations"] == true).to_string(),
            );
        if announce {
            cmd.env(
                "PDS_CRAWLERS",
                "https://relay1.us-east.bsky.network,https://relay1.us-west.bsky.network",
            );
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
            cmd.env(
                "SystemRoot",
                std::env::var_os("SystemRoot").ok_or_else(|| error("missing_system_root"))?,
            );
        }
        let mut worker = Self(
            cmd.spawn()
                .map_err(|e| error(format!("could not launch bundled PDS: {e}")))?,
        );
        let handoff = random()?;
        let secrets = json!({"handoff":handoff,"admin":field(control,"admin")?,"jwt":field(control,"jwt")?,"smtp":settings["smtp"],"from":settings["from"],
            "server":server,"server_key":STANDARD.encode(server_key.serialize_der()),"client":client});
        writeln!(worker.0.stdin.as_mut().unwrap(), "{secrets}")?;
        save(
            &live.parent().unwrap().join("local.json"),
            &json!({"handoff":handoff,"server":server,"client":client,"private":client_key.serialize_pem()}),
        )?;
        Ok(worker)
    }
    fn ready(&mut self, client: &Local, host: &str) -> io::Result<()> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(status) = self.0.try_wait()? {
                return Err(error(format!("PDS exited during startup: {status}")));
            }
            if client.health(host).is_ok() {
                return Ok(());
            }
            if Instant::now() >= end {
                return Err(error("pds_start_timeout"));
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    }
    fn shutdown(&mut self) -> io::Result<()> {
        drop(self.0.stdin.take());
        let end = Instant::now() + Duration::from_secs(45);
        loop {
            if let Some(status) = self.0.try_wait()? {
                return if status.success() {
                    Ok(())
                } else {
                    Err(error(format!("PDS exited: {status}")))
                };
            }
            if Instant::now() >= end {
                return Err(error("pds_drain_timeout"));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

struct Local {
    credentials: Value,
    port: u16,
    agent: ureq::Agent,
}
impl Local {
    fn new(root: &Path, port: u16) -> io::Result<Self> {
        use ureq::tls::{Certificate, ClientCert, PrivateKey, RootCerts, TlsConfig};
        let credentials = load(&root.join("local.json"))?;
        let cert = |name: &str| -> io::Result<_> {
            let der = STANDARD
                .decode(field(&credentials, name)?)
                .map_err(io::Error::other)?;
            Ok(Certificate::from_der(&der).to_owned())
        };
        let key = PrivateKey::from_pem(field(&credentials, "private")?.as_bytes())
            .map_err(io::Error::other)?;
        let tls = TlsConfig::builder()
            .unversioned_rustls_crypto_provider(std::sync::Arc::new(
                rustls::crypto::aws_lc_rs::default_provider(),
            ))
            .root_certs(RootCerts::new_with_certs(&[cert("server")?]))
            .client_cert(Some(ClientCert::new_with_certs(&[cert("client")?], key)))
            .build();
        let agent = ureq::Agent::config_builder()
            .proxy(None)
            .tls_config(tls)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(60)))
            .timeout_connect(Some(Duration::from_secs(2)))
            .build()
            .new_agent();
        Ok(Self {
            credentials,
            port,
            agent,
        })
    }
    fn health(&self, host: &str) -> io::Result<()> {
        let result = self.request("describeServer", None, None)?;
        if result["did"] != format!("did:web:{host}") || result["inviteCodeRequired"] != true {
            return Err(error("unexpected_pds"));
        }
        Ok(())
    }
    fn request(&self, method: &str, body: Option<Value>, auth: Option<&str>) -> io::Result<Value> {
        let ns = if method == "updateHandle" {
            "identity"
        } else {
            "server"
        };
        let url = format!(
            "https://127.0.0.1:{}/xrpc/com.atproto.{ns}.{method}",
            self.port
        );
        let mut response = if let Some(body) = body {
            let mut req = self.agent.post(&url).content_type("application/json");
            if let Some(token) = auth {
                req = req.header("Authorization", token);
            }
            req.send(body.to_string())
        } else {
            let mut req = self.agent.get(&url);
            if let Some(token) = auth {
                req = req.header("Authorization", token);
            }
            req.call()
        }
        .map_err(|e| match e {
            ureq::Error::StatusCode(code) => error(format!("PDS request refused ({code})")),
            _ => error("local_pds_unavailable"),
        })?;
        if !response.status().is_success() {
            return Err(error("invalid_response"));
        }
        let body = response
            .body_mut()
            .with_config()
            .limit(65536)
            .read_to_string()
            .map_err(io::Error::other)?;
        if body.is_empty() {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_str(&body)?)
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn competing_lifecycle_commands_cannot_take_the_same_lock() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir(journal.path().join("config")).unwrap();
        let writer = super::lock_instance(journal.path()).unwrap();
        assert!(super::lock_instance(journal.path()).is_err());
        std::thread::scope(|s| {
            let waiter = s.spawn(|| super::lifecycle_lock(journal.path(), true));
            std::thread::sleep(std::time::Duration::from_millis(30));
            drop(writer);
            assert!(waiter.join().unwrap().is_ok());
        });
        assert!(super::lock_instance(journal.path()).is_ok());
    }

    #[test]
    fn public_origin_is_a_bare_dns_name() {
        assert!(super::public_hostname("pds.example.com"));
        for invalid in [
            "localhost",
            "foo.localhost",
            "127.0.0.1",
            "a..test",
            "pds.test/path",
            "x.test:4321",
            "--host",
            "a-.test",
        ] {
            assert!(!super::public_hostname(invalid));
        }
    }
}

#[cfg(test)]
#[test]
fn classify_registration_names() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../contracts/pds-handle-cases.json")).unwrap();
    for c in cases {
        let input = c["input"].as_str().unwrap();
        let v = crate::pds_policy::classify(input);
        let state = if v["label"].is_string()
            && (v["label"] == c["claimed"] || v["label"] == c["generated"])
        {
            "unavailable"
        } else if c["claimed"]
            .as_str()
            .is_some_and(|s| crate::pds_policy::classify(s)["skeleton"] == v["skeleton"])
        {
            "review"
        } else {
            v["state"].as_str().unwrap()
        };
        assert_eq!(state, c["expect"].as_str().unwrap(), "{input}");
    }
}
