// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{Outcome, layout::resolve_current_journal};
use sha2::{Digest, Sha256};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config,
};
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[cfg(not(target_os = "ios"))]
#[path = "pds_hosted.rs"]
mod hosted;

const REVISION: &str = include_str!("../../../../packaging/pds/REVISION");
const USAGE: &str = "\
solstone journal pds install
solstone journal pds address | bindings
solstone journal pds check-name LABEL | availability LABEL
solstone journal pds reserve LABEL --confirm
solstone journal pds review LABEL --confirm  (explanation on stdin)
solstone journal pds serve --confirm HOST [--replace-account]
solstone journal pds signup --confirm HOST | session  (JSON on stdin)
solstone journal pds publish ATTEMPT --confirm | reclaim ATTEMPT --confirm  (access token on stdin)
solstone journal pds domain DOMAIN [--confirm]  (access token on stdin)
solstone journal pds withdraw ATTEMPT --confirm
solstone journal pds init HOST PORT [--accept-migrations]
solstone journal pds start | stop | status | invite | detach
solstone journal pds migrations on|off
solstone journal pds mail FROM  (smtps:// URL on stdin)
solstone journal pds mail off
solstone journal pds backup AGE-RECIPIENT OUTPUT
solstone journal pds restore AGE-IDENTITY BACKUP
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

struct Engine {
    endpoint: String,
    deadline: Instant,
    client_config: tempfile::TempDir,
}

impl Engine {
    fn local() -> io::Result<Self> {
        let deadline = Instant::now() + Duration::from_secs(60);
        let context = std::env::var("DOCKER_CONTEXT").unwrap_or_default();
        let explicit = std::env::var("DOCKER_HOST").unwrap_or_default();
        let endpoint = if context.is_empty() && !explicit.is_empty() {
            explicit
        } else {
            let mut command = Command::new("docker");
            command.args([
                "context",
                "inspect",
                "--format",
                "{{.Endpoints.docker.Host}}",
            ]);
            if !context.is_empty() {
                command.arg(context);
            }
            output(&mut command, deadline)?.trim().to_owned()
        };
        if !local_endpoint(&endpoint) {
            return Err(error("select a Docker engine on this computer"));
        }
        let client_config = tempfile::tempdir()?;
        // With no auth configuration Docker auto-detects the OS credential
        // helper. Both base images are public and need only anonymous pulls.
        std::fs::write(
            client_config.path().join("config.json"),
            br#"{"auths":{"https://index.docker.io/v1/":{}}}"#,
        )?;
        Ok(Self {
            endpoint,
            deadline,
            client_config,
        })
    }

    fn command(&self) -> Command {
        let mut command = Command::new("docker");
        command
            .arg("--config")
            .arg(self.client_config.path())
            .env("DOCKER_CONFIG", self.client_config.path());
        for name in [
            "DOCKER_AUTH_CONFIG",
            "BUILDKIT_HOST",
            "BUILDX_BUILDER",
            "BUILDX_CONFIG",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
        ] {
            command.env_remove(name);
        }
        command
            .env_remove("DOCKER_CONTEXT")
            .args(["--host", &self.endpoint]);
        command
    }

    fn run(&self, args: &[&str]) -> io::Result<String> {
        output(self.command().args(args), self.deadline)
    }
}

fn local_endpoint(value: &str) -> bool {
    value
        .strip_prefix("unix://")
        .is_some_and(|p| p.starts_with('/') && !p.starts_with("//"))
        || value
            .strip_prefix("npipe:////./pipe/")
            .is_some_and(|p| !p.is_empty() && !p.contains(['/', '\\']))
}

// Files keep engine output bounded by disk rather than pipe capacity while we
// wait for the subprocess. Killing a stuck client must not hang on its pipes.
fn output(command: &mut Command, deadline: Instant) -> io::Result<String> {
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    let mut child = command
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error("timed out waiting for the local Docker engine"));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let result = if status.success() {
        &mut stdout
    } else {
        &mut stderr
    };
    result.rewind()?;
    let mut message = String::new();
    result.read_to_string(&mut message)?;
    if !status.success() {
        return Err(error(message.trim()));
    }
    Ok(message)
}

fn lock_instance(journal: &Path) -> io::Result<File> {
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(journal.join("config").join(".pds.lock"))?;
    lock.try_lock()
        .map_err(|e| error(format!("could not lock this journal's PDS: {e}")))?;
    Ok(lock)
}

fn private_network(engine: &Engine, name: &str) -> io::Result<String> {
    let network = format!("{name}-net");
    let format = r#"{{.Driver}} {{index .Labels "org.solstone.pds.instance"}} {{.Internal}}"#;
    // A detached container can retain this network. Use it again only when
    // it has the isolation properties this instance installed.
    let inspect = || engine.run(&["network", "inspect", "--format", format, &network]);
    if inspect().is_err() {
        engine.run(&[
            "network",
            "create",
            "--driver",
            "bridge",
            "--label",
            &format!("org.solstone.pds.instance={name}"),
            &network,
        ])?;
    }
    if inspect()?.trim() != format!("bridge {name} false") {
        return Err(error(
            "the PDS network has unexpected ownership or settings",
        ));
    }
    Ok(network)
}

const BUILD_CONTEXT: [(&str, &str); 5] = [
    (
        "Dockerfile",
        include_str!("../../../../packaging/pds/Dockerfile"),
    ),
    ("REVISION", REVISION),
    (
        "migrated-member.patch",
        include_str!("../../../../packaging/pds/migrated-member.patch"),
    ),
    ("manage", include_str!("../../../../packaging/pds/manage")),
    ("network", include_str!("../../../../packaging/pds/network")),
];

fn image_tag() -> String {
    let mut digest = Sha256::new();
    for (name, content) in BUILD_CONTEXT {
        digest.update(name.as_bytes());
        digest.update([0]);
        digest.update(content.as_bytes());
        digest.update([0]);
    }
    format!("solstone-journal-pds:{:x}", digest.finalize())
}

fn install(engine: &Engine) -> io::Result<String> {
    let context = tempfile::tempdir()?;
    for (name, content) in BUILD_CONTEXT {
        std::fs::write(context.path().join(name), content)?;
    }
    let image = image_tag();
    let status = engine
        .command()
        .args(["build", "--tag", &image])
        .arg(context.path())
        .status()?;
    if !status.success() {
        return Err(error("PDS image build failed"));
    }
    Ok(format!("installed {image}\n"))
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

fn instance_name(journal: &Path, initialize: bool) -> io::Result<Option<String>> {
    const FIELD: &str = "pds_instance";
    let validate = |value: &serde_json::Value| -> io::Result<String> {
        let id = value
            .as_str()
            .filter(|id| id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit()))
            .ok_or_else(|| error("invalid PDS association in journal configuration"))?;
        Ok(format!("solstone-pds-{id}"))
    };
    if !initialize {
        let data =
            solstone_core_journal_config::read_journal_config(journal).map_err(io::Error::other)?;
        return data
            .config
            .as_ref()
            .and_then(|c| c.get(FIELD))
            .map(validate)
            .transpose();
    }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    let value = serde_json::Value::String(format!("{:032x}", u128::from_be_bytes(bytes)));
    let tx = mutate_journal_config(journal, LockOptions::default(), |config| {
        let changed = !config.contains_key(FIELD);
        let association = config.entry(FIELD).or_insert(value);
        JournalConfigMutation {
            changed,
            value: validate(association),
        }
    })
    .map_err(io::Error::other)?;
    tx.value.map(Some)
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
    if args.as_slice() == ["install"] {
        return install(&Engine::local()?);
    }
    let journal = resolve_current_journal()
        .map_err(|_| error("could not resolve journal"))?
        .path
        .canonicalize()?;

    #[cfg(not(target_os = "ios"))]
    if let Some(result) = hosted::preview(&journal, &args) {
        return result;
    }

    if let ["init", host, port, flags @ ..] = args.as_slice() {
        if !public_hostname(host)
            || port.parse::<u16>().ok().filter(|p| *p > 0).is_none()
            || !matches!(flags, [] | ["--accept-migrations"])
        {
            return Err(error(USAGE));
        }
        #[cfg(not(target_os = "ios"))]
        if *host == "solstone.me" || host.ends_with(".solstone.me") {
            hosted::require_address(&journal, host, false)?;
        }
        let engine = Engine::local()?;
        let name =
            instance_name(&journal, true)?.ok_or_else(|| error("missing PDS association"))?;
        let _lock = lock_instance(&journal)?;
        let network = private_network(&engine, &name)?;
        let platform = engine.run(&["info", "--format", "{{.OperatingSystem}}"])?;
        let wsl_gateway = platform
            .trim()
            .starts_with("Rancher Desktop WSL Distribution");
        let image = image_tag();
        // No host paths or journal credentials cross the engine boundary. An anonymous
        // volume belongs to this instance for its lifetime, including engine restarts.
        engine.run(&[
            "create",
            "--pull=never",
            "--name",
            &name,
            "--label",
            &format!("org.solstone.pds.instance={name}"),
            "--user",
            "0:0",
            "--read-only",
            "--cap-drop=ALL",
            "--cap-add=NET_ADMIN",
            "--cap-add=SETUID",
            "--cap-add=SETGID",
            "--cap-add=SETPCAP",
            "--entrypoint",
            "/opt/pds/network",
            "--security-opt",
            "no-new-privileges",
            "--network",
            &network,
            "--pids-limit",
            "256",
            "--tmpfs",
            "/tmp:rw,nosuid,nodev,noexec,mode=1777,size=128m",
            "--mount",
            "type=volume,destination=/data",
            "--publish",
            &format!("127.0.0.1:{port}:4800/tcp"),
            "--restart",
            "unless-stopped",
            "--stop-timeout",
            "45",
            "-e",
            &format!("PDS_HOSTNAME={host}"),
            "-e",
            &format!("PDS_WSL_GATEWAY={wsl_gateway}"),
            "-e",
            &format!("PDS_SERVICE_DID=did:web:{host}"),
            "-e",
            &format!("PDS_PASSKEY_RP_ID={host}"),
            "-e",
            &format!("PDS_SERVICE_HANDLE_DOMAINS={host}"),
            "-e",
            &format!("PDS_ACCEPTING_MIGRATIONS={}", !flags.is_empty()),
            &image,
        ])?;
        return Ok(format!("configured https://{host} on 127.0.0.1:{port}\n"));
    }
    let Some(name) = instance_name(&journal, false)? else {
        return if args.as_slice() == ["status"] {
            Ok("unconfigured\n".into())
        } else {
            Err(error("initialize the PDS first"))
        };
    };
    let _lock = lock_instance(&journal)?;
    #[cfg(not(target_os = "ios"))]
    if matches!(args.as_slice(), ["stop" | "detach"]) {
        hosted::halt_listener(&journal)?;
    }
    let engine = Engine::local()?;
    // Address all mutations by the immutable ID returned by the ownership check.
    let desc = engine.run(&[
        "container",
        "inspect",
        "--format",
        "{{.Id}} {{index .Config.Labels \"org.solstone.pds.instance\"}} {{.Image}} {{range .Config.Env}}{{println .}}{{end}}",
        &name,
    ])?;
    let mut fields = desc.splitn(4, ' ');
    let id = fields.next().unwrap_or_default();
    if fields.next() != Some(name.as_str()) {
        return Err(error("container belongs to a different journal"));
    }
    let image = fields.next().ok_or_else(|| error("missing engine image"))?;
    let host = fields
        .next()
        .and_then(|env| {
            env.lines()
                .find_map(|line| line.strip_prefix("PDS_HOSTNAME="))
        })
        .filter(|value| public_hostname(value))
        .ok_or_else(|| error("missing PDS hostname"))?;
    #[cfg(not(target_os = "ios"))]
    if hosted::managed(host) {
        match args.as_slice() {
            ["serve", "--confirm", expected, extra @ ..]
                if *expected == host && matches!(extra, [] | ["--replace-account"]) =>
            {
                let _listener = hosted::reserve_listener(&journal)?;
                drop(_lock);
                return hosted::serve(&engine, id, &journal, host, !extra.is_empty());
            }
            ["signup", "--confirm", expected] if *expected == host => {
                hosted::require_address(&journal, host, true)?;
                return hosted::session(&engine, id, host, "signup");
            }
            ["session"] => return hosted::session(&engine, id, host, "session"),
            [verb @ ("publish" | "reclaim"), attempt, "--confirm"] => {
                return hosted::assign(&engine, id, &journal, host, attempt, verb, true);
            }
            ["domain", domain, extra @ ..] if matches!(extra, [] | ["--confirm"]) => {
                return hosted::assign(
                    &engine,
                    id,
                    &journal,
                    host,
                    domain,
                    "domain",
                    !extra.is_empty(),
                );
            }
            _ => {}
        }
    }
    match args.as_slice() {
        ["start"] => {
            engine.run(&["start", id])?;
            let binding = engine.run(&["port", id, "4800/tcp"])?;
            let address: std::net::SocketAddrV4 = binding
                .trim()
                .parse()
                .map_err(|_| error("missing loopback PDS port"))?;
            if *address.ip() != std::net::Ipv4Addr::LOCALHOST {
                return Err(error("PDS needs a port on 127.0.0.1"));
            }
            let url = format!("http://{address}/xrpc/com.atproto.server.describeServer");
            let expected_did = format!("did:web:{host}");
            loop {
                let state = status(&engine, id)?;
                match state.trim() {
                    "running healthy" => {
                        #[cfg(not(target_os = "ios"))]
                        if hosted::managed(host) {
                            hosted::certificate(&engine, id)?;
                            return Ok(format!("local PDS ready for https://{host}\n"));
                        }
                        let remaining = engine.deadline.saturating_duration_since(Instant::now());
                        let client: ureq::Agent = ureq::Agent::config_builder()
                            .proxy(None)
                            .max_redirects(0)
                            .timeout_global(Some(remaining.min(Duration::from_secs(2))))
                            .build()
                            .into();
                        if !remaining.is_zero()
                            && let Ok(mut response) = client.get(&url).call()
                            && response.status().is_success()
                            && let Ok(body) = response
                                .body_mut()
                                .with_config()
                                .limit(65_536)
                                .read_to_string()
                            && let Ok(info) = serde_json::from_str::<serde_json::Value>(&body)
                            && info["did"].as_str() == Some(expected_did.as_str())
                            && Instant::now() < engine.deadline
                        {
                            return Ok(format!("local PDS ready for https://{host}\n"));
                        }
                    }
                    "running starting" | "running unhealthy" => {}
                    _ => return Err(error(format!("PDS startup returned {}", state.trim()))),
                }
                if Instant::now() >= engine.deadline {
                    return Err(error(format!(
                        "could not verify the PDS identity at {address} before startup timed out"
                    )));
                }
                std::thread::sleep(
                    Duration::from_millis(500)
                        .min(engine.deadline.saturating_duration_since(Instant::now())),
                );
            }
        }
        ["status"] => status(&engine, id),
        ["detach"] => {
            let state = status(&engine, id)?;
            if !matches!(state.split_whitespace().next(), Some("created" | "exited")) {
                return Err(error("stop the PDS before detaching it"));
            }
            let saved = format!("{name}-saved-{id}");
            engine.run(&["update", "--restart=no", id])?;
            engine.run(&["stop", id])?;
            let retired = offline_helper(&engine, id, image, host)
                .arg("retire")
                .stdin(Stdio::null())
                .status()?;
            if !retired.success() {
                return Err(error("could not retire the old writer"));
            }
            engine.run(&["rename", id, &saved])?;
            Ok(format!(
                "retained stopped container {saved} and its data volume\n"
            ))
        }
        ["stop"] => {
            engine.run(&["stop", id])?;
            Ok("stopped\n".to_owned())
        }
        ["invite"] => engine.run(&[
            "exec",
            "--user",
            "65532:65532",
            id,
            "/opt/pds/manage",
            "invite",
        ]),
        ["migrations", mode @ ("on" | "off")] => {
            configure(&engine, id, image, host, "migrations", mode)
        }
        ["mail", from]
            if *from == "off" || (from.contains('@') && !from.contains(char::is_whitespace)) =>
        {
            configure(&engine, id, image, host, "mail", from)
        }
        ["backup", recipient, dest] => {
            if !recipient.starts_with("age1") {
                return Err(error("expected an age X25519 public recipient"));
            }
            let path = Path::new(dest);
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            let temp = tempfile::NamedTempFile::new_in(parent)?;
            let outcome = offline_helper(&engine, id, image, host)
                .args(["backup", recipient])
                .stdin(Stdio::null())
                .stdout(temp.reopen()?)
                .status()?;
            if !outcome.success() {
                return Err(error(
                    "backup failed; stop the PDS before taking a snapshot",
                ));
            }
            temp.as_file().sync_all()?;
            temp.persist_noclobber(path).map_err(|e| e.error)?;
            Ok(format!("saved {}\n", path.display()))
        }
        ["restore", identity, archive] => {
            let keyfile = std::fs::read_to_string(identity)?;
            let key = keyfile
                .lines()
                .map(str::trim)
                .find(|s| s.starts_with("AGE-SECRET-KEY-1"))
                .ok_or_else(|| error("expected an age X25519 identity file"))?;
            let mut archive = File::open(archive)?;
            let mut child = offline_helper(&engine, id, image, host)
                .arg("restore")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()?;
            let mut input = child.stdin.take().expect("requested piped stdin");
            let written =
                writeln!(input, "{key}").and_then(|()| io::copy(&mut archive, &mut input));
            drop(input);
            let outcome = child.wait()?;
            if !outcome.success() {
                return Err(error(
                    "restore failed; use a newly initialized, never-started destination with the original hostname",
                ));
            }
            written?;
            Ok("restored\n".to_owned())
        }
        _ => Err(error(USAGE)),
    }
}

// A mistaken SMTP setting must be repairable even if it prevents startup.
fn configure(
    engine: &Engine,
    id: &str,
    image: &str,
    host: &str,
    setting: &str,
    value: &str,
) -> io::Result<String> {
    let state = status(engine, id)?;
    let mut command = if state.starts_with("running ") {
        let mut cmd = engine.command();
        cmd.args(["exec", "-i", "--user", "65532:65532", id, "/opt/pds/manage"]);
        cmd
    } else {
        let mut cmd = offline_helper(engine, id, image, host);
        cmd.arg("configure-stopped");
        cmd
    };
    if setting != "mail" || value == "off" {
        command.stdin(Stdio::null());
    }
    if !command.args([setting, value]).status()?.success() {
        return Err(error("could not save PDS settings"));
    }
    Ok("saved. settings apply on the next PDS start.\n".to_owned())
}

fn status(engine: &Engine, id: &str) -> io::Result<String> {
    engine.run(&[
        "container",
        "inspect",
        "--format",
        "{{.State.Status}} {{if .State.Health}}{{.State.Health.Status}}{{end}}",
        id,
    ])
}

fn offline_helper(engine: &Engine, id: &str, image: &str, host: &str) -> Command {
    let mut command = engine.command();
    command.args([
        "run",
        "--rm",
        "-i",
        "--network=none",
        "--read-only",
        "--cap-drop=ALL",
        "--security-opt",
        "no-new-privileges",
        "--tmpfs",
        "/tmp:rw,nosuid,nodev,noexec,mode=1777,size=128m",
        "--volumes-from",
        id,
        "--no-healthcheck",
        "-e",
        &format!("PDS_HOSTNAME={host}"),
        image,
    ]);
    command
}

#[cfg(test)]
mod tests {
    #[test]
    fn competing_lifecycle_commands_cannot_take_the_same_lock() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir(journal.path().join("config")).unwrap();
        let writer = super::lock_instance(journal.path()).unwrap();
        assert!(super::lock_instance(journal.path()).is_err());
        drop(writer);
        assert!(super::lock_instance(journal.path()).is_ok());
    }

    #[test]
    fn local_engine_transports() {
        for local in ["unix:///run/docker.sock", "npipe:////./pipe/docker_engine"] {
            assert!(super::local_endpoint(local));
        }
        for remote in [
            "ssh://operator@elsewhere",
            "tcp://localhost:2375",
            "npipe:////example/pipe/docker_engine",
            "unix://example/socket",
        ] {
            assert!(!super::local_endpoint(remote));
        }
    }

    #[test]
    fn journal_move_preserves_instance_without_waking_an_engine() {
        let folder = tempfile::tempdir().unwrap();
        let journal = folder.path().join("source");
        std::fs::create_dir(&journal).unwrap();
        assert_eq!(super::instance_name(&journal, false).unwrap(), None);
        let id = super::instance_name(&journal, true).unwrap().unwrap();
        let moved = folder.path().join("moved");
        std::fs::rename(journal, &moved).unwrap();
        assert_eq!(super::instance_name(&moved, false).unwrap(), Some(id));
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

#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
mod process_tests {
    #[test]
    fn a_stalled_engine_client_obeys_the_deadline() {
        let start = std::time::Instant::now();
        let result = super::output(
            std::process::Command::new("sleep").arg("10"),
            start + std::time::Duration::from_millis(100),
        );
        assert!(result.unwrap_err().to_string().contains("timed out"));
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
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
