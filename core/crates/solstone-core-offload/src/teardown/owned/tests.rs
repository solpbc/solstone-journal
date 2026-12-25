// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
#[cfg(feature = "full-tests")]
use serde_json::json;
#[cfg(feature = "full-tests")]
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
#[cfg(any(feature = "full-tests", target_os = "android"))]
use std::io::{Read, Write};
#[cfg(any(feature = "full-tests", target_os = "android"))]
use std::net::{TcpListener, TcpStream};
#[cfg(feature = "full-tests")]
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering};
#[cfg(any(feature = "full-tests", target_os = "android"))]
use std::time::{Duration, Instant};

#[cfg(feature = "full-tests")]
use solstone_core_backup::HostedBinding;
#[cfg(any(feature = "full-tests", target_os = "android"))]
use solstone_core_backup::save_hosted_binding;
#[cfg(any(feature = "full-tests", target_os = "android"))]
use solstone_core_journal_io::activity::{ActivityAdmissionError, ActivityLease};
#[cfg(any(feature = "full-tests", target_os = "android"))]
use solstone_core_journal_io::activity_obligations::observe_obligations;
#[cfg(any(feature = "full-tests", target_os = "android"))]
use solstone_core_journal_io::media::ActivityCarrierRetirementEffect;
#[cfg(any(feature = "full-tests", target_os = "android"))]
use solstone_core_journal_io::media::{Confirmation, Durability};

#[cfg(feature = "full-tests")]
mod hosted_end;

struct TestClock(AtomicI64);
impl Clock for TestClock {
    fn now_unix(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
    fn iso_week(&self) -> u8 {
        1
    }
}

#[cfg(feature = "full-tests")]
fn request(peer: &mut TcpStream) -> (String, Vec<u8>) {
    // macOS hands an accepted socket the listener's non-blocking mode; Linux doesn't.
    peer.set_nonblocking(false).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    peer.set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut bytes = Vec::new();
    while !bytes.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        peer.read_exact(&mut byte).unwrap();
        bytes.push(byte[0]);
        assert!(bytes.len() < 65536);
    }
    let head = String::from_utf8(bytes).unwrap();
    let length = head
        .lines()
        .find_map(|line| {
            line.split_once(':')
                .filter(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .map(|(_, value)| value.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(length < 4 * 1024 * 1024);
    let mut body = vec![0; length];
    peer.read_exact(&mut body).unwrap();
    (head, body)
}

#[cfg(feature = "full-tests")]
fn respond(peer: &mut TcpStream, body: &[u8]) {
    write!(
        peer,
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .unwrap();
    peer.write_all(body).unwrap();
}

#[cfg(feature = "full-tests")]
fn closed(peer: &mut TcpStream) {
    peer.set_nonblocking(false).unwrap();
    let mut extra = Vec::new();
    match peer.read_to_end(&mut extra) {
        Ok(_) => {}
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
            ) => {}
        Err(error) => panic!("actual request socket did not close: {error}"),
    }
    assert!(extra.is_empty());
}

#[test]
fn production_reaches_root_admission_and_closed_custody_is_send() {
    let cancellation = ArchiveCancellation::new();
    let result = run_owned_teardown(
        Path::new("/no-journal-open"),
        Arc::new(TestClock(AtomicI64::new(1_700_000_000))),
        cancellation.clone(),
        "fixture",
        None,
    );
    assert!(matches!(
        result.refusal(),
        Some(TeardownRunRefusal::Root(_))
    ));
    assert_eq!(result.phase(), TeardownRunPhase::Admission);
    assert!(result.journal_root().is_none() && result.teardown_lease().is_none());
    assert!(result.carrier().is_none());
    assert!(!result.remote().unwrap().broker_attempted());
    assert!(
        !result.attempts().clear()
            && !result.attempts().binding()
            && !result.attempts().retirement()
    );
    assert!(result.refused_before_effects());
    assert!(result.cancellation().is_some());
    fn send_static<T: Send + 'static>() {}
    send_static::<OwnedTeardownOutcome>();
    send_static::<SettledTeardownReport>();
}

/// An operated journal whose hosted binding points at a local listener.
#[cfg(feature = "full-tests")]
struct OperatedJournal {
    temp: tempfile::TempDir,
    listener: Option<TcpListener>,
}

/// The record of one archived file, and where it is kept.
#[cfg(feature = "full-tests")]
fn archive_record(journal: &Path, directory: &str) -> (std::path::PathBuf, String) {
    let event = json!({
        "event_kind":"offload_archive_v2", "schema_version":2, "time":2,
        "day":"20260101", "stream":"_default", "segment":"010000_001",
        "segment_dir":directory, "layout":"direct",
        "journal_id":"native-root-v1:unix:0000000000000001:0000000000000002",
        "repository_id":"c".repeat(64), "snapshot_id":"b".repeat(64),
        "manifest_id":"manifest", "files":[{
            "witness_id":"witness", "name":"clip.webm", "bytes":3,
            "sha256":"a".repeat(64), "archive_path":"/stage/clip.webm",
            "processing":{"record":null,"has_analysis_row":true}
        }]
    });
    let ledger = crate::ledger::ledger_path_for_day(journal, "20260101").unwrap();
    (ledger, format!("{event}\n"))
}

#[cfg(all(test, feature = "full-tests"))]
impl OperatedJournal {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join("config")).unwrap();
        fs::write(
            temp.path().join("config/journal.json"),
            br#"{"backup":{"enabled":true,"mode":"operated"},"other":7}"#,
        )
        .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let binding = HostedBinding {
            broker_endpoint: format!("http://{}", listener.local_addr().unwrap()),
            account_id: "account".into(),
            instance_id: "instance".into(),
            bucket: "bucket".into(),
            prefix: "owner/".into(),
            broker_token: "fixture-token".into(),
        };
        save_hosted_binding(temp.path(), &binding).unwrap();
        Self {
            temp,
            listener: Some(listener),
        }
    }

    /// Record one bound archived file and return its local path.
    fn archive(&self, bound: bool) -> std::path::PathBuf {
        let directory = if bound {
            "010000_001_full"
        } else {
            "010000_001"
        };
        let segment = self.temp.path().join("chronicle/20260101").join(directory);
        fs::create_dir_all(&segment).unwrap();
        if bound {
            let (ledger, event) = archive_record(self.temp.path(), directory);
            fs::create_dir_all(ledger.parent().unwrap()).unwrap();
            fs::write(ledger, event).unwrap();
        } else {
            crate::ledger::v1_sample::append_v1_archive(
                self.temp.path(),
                "20260101",
                "_default",
                directory,
                "legacy-snapshot",
                &[solstone_core_retention::archive_catalog::OffloadFile {
                    name: "clip.webm".into(),
                    bytes: 3,
                    sha256: "a".repeat(64),
                }],
                1,
            )
            .unwrap();
        }
        segment.join("clip.webm")
    }

    fn run(&self) -> OwnedTeardownOutcome {
        self.run_with(None)
    }

    fn run_with(&self, answer: Option<&str>) -> OwnedTeardownOutcome {
        run_owned_teardown(
            self.temp.path(),
            Arc::new(TestClock(AtomicI64::new(1_700_000_000))),
            ArchiveCancellation::new(),
            "fixture",
            answer,
        )
    }

    fn effects(&self) -> [Vec<u8>; 2] {
        [
            fs::read(self.temp.path().join("config/journal.json")).unwrap(),
            fs::read(self.temp.path().join("backup/hosted/binding.json")).unwrap(),
        ]
    }

    fn no_request(&self) {
        assert!(matches!(
            self.listener.as_ref().unwrap().accept(),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
        ));
    }
}

#[test]
#[cfg(feature = "full-tests")]
fn backup_only_media_refuses_before_any_remote_or_config_effect() {
    use solstone_core_backup_runtime::TeardownReaderRefusal;
    use solstone_core_backup_runtime::teardown_admission::{
        TeardownAdmissionRefusal, TeardownCarrierRefusal,
    };
    // One that isn't here at all is looked for in the storage first.
    for case in ["unbound", "resized"] {
        let journal = OperatedJournal::new();
        let local = journal.archive(case != "unbound");
        match case {
            "unbound" => fs::write(&local, b"abc").unwrap(),
            _ => fs::write(&local, b"different local bytes").unwrap(),
        }
        let before = journal.effects();
        let local_before = fs::read(&local).ok();
        let result = journal.run();
        assert_eq!(result.phase(), TeardownRunPhase::Preparation, "{case}");
        assert!(
            matches!(
                result.refusal(),
                Some(TeardownRunRefusal::CarrierPreparation)
            ),
            "{case}"
        );
        assert_eq!(
            result.preparation_failure().unwrap().refusal(),
            TeardownCarrierRefusal::Admission(TeardownAdmissionRefusal::Reader(
                TeardownReaderRefusal::BackupOnlyHeld
            )),
            "{case}"
        );
        assert!(result.refused_before_effects(), "{case}");
        assert!(!result.remote().unwrap().broker_attempted(), "{case}");
        journal.no_request();
        assert_eq!(journal.effects(), before, "{case}");
        assert_eq!(fs::read(&local).ok(), local_before, "{case}");
        let root = result.journal_root().unwrap().clone();
        drop(result);
        assert!(
            observe_obligations(&root).unwrap().entries().is_empty(),
            "{case}"
        );
        drop(ActivityLease::try_acquire(root).unwrap());
    }
}

#[test]
#[cfg(feature = "full-tests")]
fn fully_local_catalog_passes_coverage_and_asks_the_storage() {
    let mut journal = OperatedJournal::new();
    let local = journal.archive(true);
    fs::write(&local, b"abc").unwrap();
    let before = journal.effects();
    // Close the bound port so the remote phase ends locally, without any server.
    let closed = journal.listener.take().unwrap().local_addr().unwrap();
    let result = journal.run();
    assert!(TcpStream::connect(closed).is_err());
    assert_eq!(
        super::super::held_reason(&result),
        Some("storage_unreached")
    );
    assert!(matches!(
        result.refusal(),
        Some(TeardownRunRefusal::Remote(_))
    ));
    assert!(result.refused_before_effects());
    assert!(!result.attempts().clear());
    assert_eq!(journal.effects(), before);
    assert_eq!(fs::read(local).unwrap(), b"abc");
}

/// A hosted backup of an ordinary journal, with the service that hands out its
/// credentials, its storage, and a restic that finds what that storage holds.
#[cfg(feature = "full-tests")]
struct HostedBackup {
    journal: OperatedJournal,
    storage: Arc<Mutex<HostedStorage>>,
    address: std::net::SocketAddr,
    _restic: Option<solstone_core_backup_runtime::test_support::TeardownResticFixture>,
    server: Option<std::thread::JoinHandle<()>>,
}

/// What the storage was asked to do, in order.
#[cfg(feature = "full-tests")]
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    Objects,
    Delete(Vec<String>),
    Uploads,
    Abort(String),
}

#[cfg(feature = "full-tests")]
#[derive(Clone, Copy)]
enum Instead {
    Answer(&'static str),
    /// Do all but the last of what was asked, and refuse that one.
    Deny,
    Fail,
    /// Do what was asked, and close without a word.
    Silence,
}

/// Sees every request so far, this one last, and may change how it is answered.
#[cfg(feature = "full-tests")]
type Interrupt = Box<dyn FnMut(&[Asked]) -> Option<Instead> + Send>;

#[cfg(feature = "full-tests")]
#[derive(Default)]
struct HostedStorage {
    keys: BTreeSet<String>,
    /// Uploads nobody finished: the object's key, and the upload's own id.
    uploads: BTreeSet<(String, String)>,
    asked: Vec<Asked>,
    interrupt: Option<Interrupt>,
    silent: bool,
    /// Where each page that was handed out as unfinished goes on.
    pages: BTreeMap<String, String>,
    archive: bool,
    /// The delete that names this file removes only it, and then fails, once.
    cut_after: Option<&'static str>,
    /// What the next listing of the snapshots alone answers, or that it fails.
    odd_listing: Option<Option<&'static str>>,
    /// Snapshots that aren't a backup of a journal, as restic lists them.
    rows: BTreeMap<String, serde_json::Value>,
    /// A snapshot that arrives while restic lists them.
    arrives: Option<String>,
    /// The storage's own id, when it isn't the one the record gives.
    id: Option<String>,
    /// Files in its backups of the journal: the snapshot, and where.
    files: Vec<(String, String)>,
    /// Keys that no longer open it.
    refused_keys: BTreeSet<String>,
    /// Another copy of the journal has the backup.
    taken_over: bool,
    /// How often credentials were asked for, and what restic was.
    brokered: usize,
    restic: Vec<String>,
    closed: bool,
}

#[cfg(feature = "full-tests")]
struct Opens(Arc<Mutex<HostedStorage>>);

#[cfg(feature = "full-tests")]
impl solstone_core_backup_runtime::runner::ToolRunner for Opens {
    fn run(
        &self,
        request: &solstone_core_backup_runtime::runner::ToolRequest<'_>,
    ) -> std::io::Result<solstone_core_backup_runtime::runner::ToolOutput> {
        let mut storage = self.0.lock().unwrap();
        let ids = storage.named("snapshots/");
        let command = request.argv[0].to_str().unwrap();
        storage.restic.push(command.into());
        if let Some(id) = storage.arrives.take() {
            storage.keys.insert(format!("owner/snapshots/{id}"));
        }
        let password = &request.env[std::ffi::OsStr::new("RESTIC_PASSWORD")];
        let refused = storage.refused_keys.contains(password.to_str().unwrap());
        let words = || -> Vec<String> {
            let words = request.argv.iter().map(|word| word.to_str().unwrap());
            words.map(str::to_owned).collect()
        };
        let (returncode, stdout) = match command {
            _ if refused || storage.named("keys/").is_empty() => (12, String::new()),
            _ if !storage.keys.contains("owner/config") => (10, String::new()),
            "snapshots" => {
                let ids = ids.iter().filter(|id| id.len() == 64);
                let backups = ids.map(|id| {
                    if let Some(row) = storage.rows.get(id) {
                        return row.clone();
                    }
                    let mut backup =
                        json!({"id":id, "time":"2026-01-01T00:00:00Z", "paths":["/journal"]});
                    if storage.archive {
                        backup["tags"] = json!(["solstone-archive"]);
                    }
                    backup
                });
                (0, serde_json::Value::from_iter(backups).to_string())
            }
            "cat" if request.argv[1] == "config" => {
                let id = storage.id.clone().unwrap_or_else(|| "c".repeat(64));
                (0, json!({"version":2, "id":id}).to_string())
            }
            "cat" => {
                let file = json!({"name":"clip.webm", "type":"file", "size":3, "content":["ab"]});
                (0, json!({"nodes":[file]}).to_string())
            }
            "find" => (0, super::own_storage_tests::found(&storage.files, &words())),
            other => panic!("unexpected call: {other}"),
        };
        Ok(solstone_core_backup_runtime::runner::ToolOutput {
            returncode,
            stdout: stdout.into_bytes(),
            stderr: Vec::new(),
        })
    }
}

#[cfg(feature = "full-tests")]
impl HostedStorage {
    fn named(&self, folder: &str) -> Vec<String> {
        let folder = format!("owner/{folder}");
        let names = self.keys.iter().filter_map(|key| key.strip_prefix(&folder));
        names.map(str::to_owned).collect()
    }

    /// The answer to one request, or `None` for one that fails.
    fn answer(&mut self, endpoint: &str, asked: &str, body: &str) -> Option<String> {
        if asked == "POST /backup/credentials HTTP/1.1" {
            self.brokered += 1;
            return Some(
                json!({"access_key_id":"fixture-key", "secret_access_key":"fixture-secret",
                    "session_token":"fixture-session", "endpoint":endpoint,
                    "expires_at":"2023-11-14T22:23:20Z"})
                .to_string(),
            );
        }
        let (method, target) = asked
            .strip_suffix(" HTTP/1.1")
            .and_then(|line| line.split_once(" /bucket"))
            .unwrap_or_else(|| panic!("unexpected request: {asked}"));
        let (path, query) = target.split_once('?').unwrap();
        let query: BTreeMap<_, _> = query
            .split('&')
            .map(|pair| pair.split_once('=').unwrap())
            .map(|(name, value)| (name, unescaped(value)))
            .collect();
        if method == "POST" {
            let batch_delete = BTreeMap::from([("delete", String::new())]);
            assert_eq!((path, &query), ("", &batch_delete), "{asked}");
        }
        let mut denied = None;
        let mut named: Vec<_> = body
            .split("<Key>")
            .skip(1)
            .map(|rest| rest.split_once("</Key>").unwrap().0.to_owned())
            .collect();
        let snapshots_only = query
            .get("prefix")
            .is_some_and(|prefix| prefix == "owner/snapshots/");
        if !snapshots_only {
            self.asked.push(match method {
                "POST" => Asked::Delete(named.clone()),
                "DELETE" => Asked::Abort(unescaped(path.trim_start_matches('/'))),
                _ if query.contains_key("uploads") => Asked::Uploads,
                _ => Asked::Objects,
            });
            match self.interrupt.as_mut().and_then(|look| look(&self.asked)) {
                Some(Instead::Answer(answer)) => return Some(answer.to_owned()),
                Some(Instead::Deny) => denied = named.pop(),
                Some(Instead::Fail) => return None,
                Some(Instead::Silence) => self.silent = true,
                None => {}
            }
        }
        if method == "POST" {
            assert!(named.len() <= 1000, "one delete named {}", named.len());
            if let Some(cut) = self
                .cut_after
                .take_if(|cut| named.iter().any(|key| key == cut))
            {
                self.keys.remove(cut);
                return None;
            }
            let deleted = named.iter().map(|key| {
                self.keys.remove(key);
                format!("<Deleted><Key>{key}</Key></Deleted>")
            });
            let deleted: String = deleted.collect();
            let denied = denied.map_or(String::new(), |key| {
                format!("<Error><Key>{key}</Key><Code>AccessDenied</Code></Error>")
            });
            return Some(format!("<DeleteResult>{deleted}{denied}</DeleteResult>"));
        }
        if method == "DELETE" {
            let upload = (
                unescaped(path.trim_start_matches('/')),
                query["uploadId"].clone(),
            );
            return self.uploads.remove(&upload).then(String::new);
        }
        let prefix = &query["prefix"];
        if query.contains_key("uploads") {
            let from = query.get("upload-id-marker").map(|id| {
                assert_eq!(self.pages.get(id), query.get("key-marker"), "{asked}");
                (query["key-marker"].clone(), id.clone())
            });
            let mut left = self
                .uploads
                .iter()
                .filter(|upload| upload.0.starts_with(prefix) && Some(*upload) > from.as_ref());
            let page: Vec<_> = left.by_ref().take(2).cloned().collect();
            let next = left.next().map(|_| page.last().unwrap());
            let more = next.map(|(key, id)| {
                self.pages.insert(id.clone(), key.clone());
                format!("<NextKeyMarker>{key}</NextKeyMarker><NextUploadIdMarker>{id}</NextUploadIdMarker>")
            });
            let listed: String = page
                .iter()
                .map(|(key, id)| {
                    format!("<Upload><Key>{key}</Key><UploadId>{id}</UploadId></Upload>")
                })
                .collect();
            return Some(format!(
                "<ListMultipartUploadsResult><Prefix>{prefix}</Prefix>{listed}<IsTruncated>{}</IsTruncated>{}</ListMultipartUploadsResult>",
                more.is_some(),
                more.unwrap_or_default()
            ));
        }
        assert_eq!(
            (method, path, query["list-type"].as_str()),
            ("GET", "", "2"),
            "{asked}"
        );
        if snapshots_only && let Some(odd) = self.odd_listing.take() {
            return odd.map(str::to_owned);
        }
        let from = query
            .get("continuation-token")
            .map(|token| self.pages.get(token).expect("a page it was given").clone());
        let mut left = self
            .keys
            .iter()
            .filter(|key| key.starts_with(prefix) && Some(*key) > from.as_ref());
        let page: Vec<_> = left.by_ref().take(1000).cloned().collect();
        let more = left.next().map(|_| {
            let token = format!("more/{}+=", self.pages.len());
            self.pages
                .insert(token.clone(), page.last().unwrap().clone());
            format!("<NextContinuationToken>{token}</NextContinuationToken>")
        });
        let listed: String = page
            .iter()
            .map(|key| format!("<Contents><Key>{key}</Key></Contents>"))
            .collect();
        Some(format!(
            "<ListBucketResult><Prefix>{prefix}</Prefix>{listed}<IsTruncated>{}</IsTruncated>{}</ListBucketResult>",
            more.is_some(),
            more.unwrap_or_default()
        ))
    }
}

/// A request line's percent-escapes undone.
#[cfg(feature = "full-tests")]
fn unescaped(value: &str) -> String {
    let mut parts = value.split('%');
    let mut bytes = parts.next().unwrap().as_bytes().to_vec();
    for part in parts {
        bytes.push(u8::from_str_radix(&part[..2], 16).unwrap());
        bytes.extend_from_slice(&part.as_bytes()[2..]);
    }
    String::from_utf8(bytes).unwrap()
}

#[cfg(feature = "full-tests")]
impl HostedBackup {
    /// The journal's settings are as a nightly job up to 2.0.41 left them with
    /// offload off, so they say it ran.
    fn never_offloaded() -> Self {
        let mut journal = OperatedJournal::new();
        fs::write(
            journal.temp.path().join("config/journal.json"),
            br#"{"backup":{"enabled":true,"mode":"operated",
                "last_offload":{"status":"skipped","time":1690000000}}}"#,
        )
        .unwrap();
        solstone_core_backup::generate_and_store_keys(journal.temp.path()).unwrap();
        let storage = Arc::new(Mutex::new(HostedStorage::default()));
        for key in ["config", "data/aa/1", "index/1", "keys/1"] {
            storage.lock().unwrap().keys.insert(format!("owner/{key}"));
        }
        for id in ["a", "b"] {
            let id = id.repeat(64);
            let key = format!("owner/snapshots/{id}");
            storage.lock().unwrap().keys.insert(key);
        }
        let listener = journal.listener.take().unwrap();
        let address = listener.local_addr().unwrap();
        let endpoint = format!("http://{address}");
        let restic = solstone_core_backup_runtime::test_support::teardown_restic(
            &format!("s3:{endpoint}/bucket/owner/"),
            Opens(storage.clone()),
        );
        let answers = storage.clone();
        let server = std::thread::spawn(move || {
            while !answers.lock().unwrap().closed {
                let Ok((mut peer, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(2));
                    continue;
                };
                let (head, body) = request(&mut peer);
                let asked = head.lines().next().unwrap();
                let body = String::from_utf8(body).unwrap();
                let mut storage = answers.lock().unwrap();
                let answer = storage.answer(&endpoint, asked, &body);
                if std::mem::take(&mut storage.silent) {
                    continue;
                }
                if storage.taken_over && asked.contains("/backup/credentials") {
                    let body = r#"{"error":"binding_superseded"}"#;
                    let length = body.len();
                    let head = "HTTP/1.1 401 Unauthorized\r\nConnection: close";
                    write!(peer, "{head}\r\nContent-Length: {length}\r\n\r\n{body}").unwrap();
                    continue;
                }
                drop(storage);
                match answer {
                    Some(answer) => respond(&mut peer, answer.as_bytes()),
                    None => peer
                        .write_all(
                            b"HTTP/1.1 503 Slow Down\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        )
                        .unwrap(),
                }
            }
        });
        Self {
            journal,
            storage,
            address,
            _restic: Some(restic),
            server: Some(server),
        }
    }

    /// Settings that say nothing of offload, and no record of it.
    fn never_used() -> Self {
        let backup = Self::never_offloaded();
        backup.settings(|backup| drop(backup.remove("last_offload").unwrap()));
        backup
    }

    fn settings(&self, change: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>)) {
        let config = self.journal.temp.path().join("config/journal.json");
        let mut settings: serde_json::Value =
            serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
        change(settings["backup"].as_object_mut().unwrap());
        fs::write(&config, settings.to_string()).unwrap();
    }

    /// One upload with a recording that is here, and a record that names it.
    fn offloaded() -> Self {
        let backup = Self::never_used();
        fs::write(backup.journal.archive(true), b"abc").unwrap();
        backup.holds_upload("b", 3);
        backup
    }

    /// The turn-off goes on reaching the storage for as long as this is held.
    fn without_restic(&mut self) -> impl Sized + use<> {
        self._restic = None;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            solstone_core_backup_runtime::test_support::hold_loopback_address(self.address)
        }
        // The address resolves in this process there.
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            self.address
        }
    }

    fn without_keys(&self) {
        self.settings(|backup| {
            for key in ["daily_key", "recovery_key"] {
                backup.remove(key).unwrap();
            }
        });
    }

    fn holds_upload(&self, id: &str, bytes: u64) {
        let id = id.repeat(64);
        let row = json!({
            "id":id, "time":"2026-01-01T00:00:00Z", "tags":["solstone-archive"],
            "paths":["/stage/clip.webm"],
            "summary":{"total_files_processed":1, "total_bytes_processed":bytes},
        });
        let mut storage = self.storage();
        storage.keys.insert(format!("owner/snapshots/{id}"));
        storage.rows.insert(id, row);
    }

    /// The question it ends in, with nothing changed.
    fn asks(&self, answer: Option<&str>) -> super::super::TeardownQuestion {
        let (before, held) = (self.journal.effects(), self.storage().keys.clone());
        let result = self.journal.run_with(answer);
        assert!(result.refused_before_effects());
        assert_eq!(self.journal.effects(), before);
        assert_eq!(self.storage().keys, held);
        let Some(TeardownRunRefusal::Question(question)) = result.refusal() else {
            panic!("{:?}", super::super::held_reason(&result))
        };
        super::super::TeardownQuestion::clone(question)
    }

    fn finishes_with(&self, answer: Option<&str>) {
        let result = self.journal.run_with(answer);
        assert!(
            matches!(result, OwnedTeardownOutcome::Finished(_)),
            "{:?} {:?}",
            result.phase(),
            super::super::held_reason(&result)
        );
        assert!(self.storage().keys.is_empty());
    }

    fn storage(&self) -> std::sync::MutexGuard<'_, HostedStorage> {
        self.storage.lock().unwrap()
    }

    /// Turn it off, refused before anything changed.
    fn refused(&self, reason: &str) {
        let (before, held) = (self.journal.effects(), self.storage().keys.clone());
        let result = self.journal.run();
        assert_eq!(super::super::held_reason(&result), Some(reason));
        assert!(result.refused_before_effects());
        assert_eq!(self.journal.effects(), before);
        assert_eq!(self.storage().keys, held);
    }

    fn finished(&self) {
        let result = self.journal.run();
        assert!(
            matches!(result, OwnedTeardownOutcome::Finished(_)),
            "{:?} {:?}",
            result.phase(),
            super::super::held_reason(&result)
        );
        let storage = self.storage();
        let ours = |key: &String| key.starts_with("owner/");
        assert!(!storage.keys.iter().any(ours));
        assert!(!storage.uploads.iter().any(|(key, _)| ours(key)));
    }

    /// 2,500 objects, so three pages of them, and three unfinished uploads on two.
    fn of_many_pages() -> Self {
        let backup = Self::never_offloaded();
        let mut storage = backup.storage();
        storage.keys.insert("owner/keys/2".into());
        for number in storage.keys.len()..2500 {
            storage.keys.insert(format!("owner/data/bb/{number:04}"));
        }
        for number in 1..=3 {
            let upload = (
                format!("owner/data/cc/{number}"),
                format!("upload+{number}"),
            );
            storage.uploads.insert(upload);
        }
        drop(storage);
        backup
    }

    /// Answer the request `at` picks, once, from what was asked before it.
    fn interrupt(
        &self,
        at: impl Fn(&[Asked]) -> bool + Send + 'static,
        mut answer: impl FnMut() -> Option<Instead> + Send + 'static,
    ) {
        let mut waiting = true;
        self.storage().interrupt = Some(Box::new(move |asked| {
            if !waiting || !at(asked) {
                return None;
            }
            waiting = false;
            answer()
        }));
    }

    /// Turn it off, stopped by the storage or by a change under it, and nothing
    /// here cleared. How many deletes and aborts were sent, and how many held.
    fn stopped(&self, reason: &str) -> [u64; 4] {
        let result = self.journal.run();
        assert_eq!(result.phase(), TeardownRunPhase::Remote);
        assert_eq!(super::super::held_reason(&result), Some(reason));
        assert!(!result.attempts().clear());
        let remote = result.remote().unwrap();
        [
            remote.delete_attempts(),
            remote.delete_confirmations(),
            remote.abort_attempts(),
            remote.abort_confirmations(),
        ]
    }
}

#[cfg(feature = "full-tests")]
fn deletes(asked: &[Asked]) -> usize {
    let sent = asked.iter().filter(|one| matches!(one, Asked::Delete(_)));
    sent.count()
}

#[cfg(feature = "full-tests")]
impl Drop for HostedBackup {
    fn drop(&mut self) {
        // A failed check may have poisoned it; the server must still stop.
        let storage = self.storage.lock();
        storage.unwrap_or_else(|held| held.into_inner()).closed = true;
        let served = self.server.take().unwrap().join();
        assert!(served.is_ok() || std::thread::panicking());
    }
}

/// Hosted storage is looked in with the credentials that would delete it.
#[test]
#[cfg(feature = "full-tests")]
fn a_missing_offload_record_is_checked_against_the_hosted_backup() {
    let backup = HostedBackup::never_offloaded();
    backup.storage().archive = true;
    backup.refused("backup_unaccounted");
    backup.storage().archive = false;
    backup.finished();
    // Snapshots nothing can open any more may be archives.
    let backup = HostedBackup::never_offloaded();
    backup.storage().keys.remove("owner/config");
    backup.refused("backup_unread");
    // Nor is a listing that fails, or that may not be all of it, an empty one.
    let unsaid = "<ListBucketResult></ListBucketResult>";
    let more = "<ListBucketResult><IsTruncated>true</IsTruncated><NextContinuationToken>more</NextContinuationToken></ListBucketResult>";
    let start = ("more".into(), "owner/".into());
    backup.storage().pages.extend([start]);
    for odd in [None, Some(unsaid), Some(more)] {
        backup.storage().odd_listing = Some(odd);
        backup.refused("backup_unread");
        assert!(backup.storage().odd_listing.is_none(), "it was asked");
    }
}

/// With no snapshot there, nothing in the backup is anyone's only copy.
#[test]
#[cfg(feature = "full-tests")]
fn a_missing_offload_record_keeps_no_empty_hosted_backup_on() {
    for missing in ["config", "restic", "keys"] {
        println!("{missing}");
        let mut backup = HostedBackup::never_offloaded();
        let mut loopback = None;
        let snapshot = |key: &String| key.starts_with("owner/snapshots/");
        backup.storage().keys.retain(|key| !snapshot(key));
        match missing {
            "config" => assert!(backup.storage().keys.remove("owner/config")),
            "restic" => loopback = Some(backup.without_restic()),
            _ => backup.without_keys(),
        }
        backup.finished();
        drop(loopback);
    }
}

/// What each kind of record makes of each thing a look can find.
#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_turn_off_goes_by_the_record_and_by_what_it_could_see() {
    use solstone_core_backup_runtime::teardown::owned::RemoteTeardownPhase;
    const REFUSES: &str = "offload_record_unavailable";
    let short = HostedBackup::never_offloaded;
    type Build = fn() -> HostedBackup;
    let records: [(&str, Build); 3] = [
        ("never", HostedBackup::never_used),
        ("whole", HostedBackup::offloaded),
        ("short", short),
    ];
    for (record, build) in records {
        for look in ["ordinary", "unnamed", "names", "nothing", "taken over"] {
            let case = format!("{record}, {look}");
            println!("{case}");
            let backup = build();
            match look {
                "unnamed" => backup.holds_upload("c", 5),
                "names" => assert!(backup.storage().keys.remove("owner/config")),
                "nothing" => backup.storage().odd_listing = Some(None),
                "taken over" => backup.storage().taken_over = true,
                _ => {}
            }
            let expected = match (record, look) {
                (_, "ordinary") | ("never", "names" | "nothing") => "off",
                (_, "unnamed") => "looked",
                ("whole", "names") => "blind",
                ("short", "names" | "nothing") => "backup_unread",
                (_, "nothing") => "storage_unreached",
                ("short", _) => REFUSES,
                _ => "superseded",
            };
            match expected {
                "off" => backup.finishes_with(None),
                "looked" | "blind" => {
                    let question = backup.asks(None);
                    assert_eq!(question.unread.is_none(), expected == "looked", "{case}");
                    assert_eq!(backup.asks(Some("else")).code, question.code, "{case}");
                    backup.finishes_with(Some(&question.code));
                }
                "superseded" => {
                    let held = backup.storage().keys.clone();
                    let result = backup.journal.run();
                    assert!(
                        matches!(result, OwnedTeardownOutcome::Finished(_)),
                        "{case}"
                    );
                    let phase = result.remote().unwrap().phase();
                    assert_eq!(phase, RemoteTeardownPhase::BindingSuperseded, "{case}");
                    assert_eq!(backup.storage().keys, held, "{case}");
                }
                reason => {
                    let (before, held) = (backup.journal.effects(), backup.storage().keys.clone());
                    let result = backup.journal.run();
                    assert_eq!(super::super::held_reason(&result), Some(reason), "{case}");
                    assert!(result.refused_before_effects(), "{case}");
                    assert_eq!(backup.journal.effects(), before, "{case}");
                    assert_eq!(backup.storage().keys, held, "{case}");
                }
            }
        }
    }
}

/// An ordinary turn-off asks for credentials and lists the snapshots once more.
#[test]
#[cfg(feature = "full-tests")]
fn an_ordinary_hosted_turn_off_looks_once() {
    for backup in [HostedBackup::never_used(), HostedBackup::offloaded()] {
        backup.finishes_with(None);
        let storage = backup.storage();
        assert_eq!(
            (storage.brokered, &storage.restic[..]),
            (2, &["snapshots".into()][..])
        );
    }
}

/// A delete that an older version cut short can leave a backup nothing opens,
/// with more snapshots than one page lists.
#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_backup_that_cannot_be_opened_is_asked_about_and_can_go() {
    for missing in ["config", "restic", "keys"] {
        println!("{missing}");
        let mut backup = HostedBackup::offloaded();
        let mut loopback = None;
        for number in 0..1500 {
            let key = format!("owner/snapshots/{number:064x}");
            backup.storage().keys.insert(key);
        }
        match missing {
            "config" => assert!(backup.storage().keys.remove("owner/config")),
            "restic" => loopback = Some(backup.without_restic()),
            _ => backup.without_keys(),
        }
        // A recording the owner deleted isn't one that is only in the backup.
        let recording = backup.journal.archive(true);
        fs::remove_file(&recording).unwrap();
        fs::write(recording.with_file_name("tombstone.json"), "{}").unwrap();
        let question = backup.asks(None);
        let cause = question.unread.as_ref().unwrap().code;
        match missing {
            "config" => assert_eq!(cause, "repo_missing"),
            "restic" => assert_eq!(cause, "restic_unavailable"),
            _ => assert_eq!(cause, "keys_unavailable"),
        }
        assert_eq!(backup.asks(None).code, question.code, "{missing}");
        backup.finishes_with(Some(&question.code));
        drop(loopback);
    }
}

#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_delete_takes_only_what_was_looked_at() {
    let backup = HostedBackup::offloaded();
    backup.storage().arrives = Some("d".repeat(64));
    assert_eq!(backup.stopped("backup_changed"), [0; 4]);
    assert_eq!(deletes(&backup.storage().asked), 0);
    backup.holds_upload("d", 9);
    let question = backup.asks(None);
    assert_eq!((question.copies.count, question.copies.bytes), (1, Some(9)));
    // Restic passes over a file whose name isn't an id, and it goes with the rest.
    backup
        .storage()
        .keys
        .insert("owner/snapshots/notes.txt".into());
    backup.finishes_with(Some(&question.code));
}

#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_delete_that_was_cut_short_can_be_finished() {
    let snapshot: &str = Box::leak(format!("owner/snapshots/{}", "b".repeat(64)).into());
    for last in [
        snapshot,
        "owner/index/1",
        "owner/data/aa/1",
        "owner/config",
        "owner/keys/1",
    ] {
        let backup = HostedBackup::never_offloaded();
        backup.storage().cut_after = Some(last);
        let result = backup.journal.run();
        assert_eq!(result.phase(), TeardownRunPhase::Remote, "{last}");
        assert_eq!(
            super::super::held_reason(&result),
            Some("teardown_partial"),
            "{last}"
        );
        assert!(!backup.storage().keys.contains(last));
        assert!(!result.attempts().clear(), "{last}");
        drop(result);
        backup.finished();
    }
}

#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_backup_of_many_pages_is_deleted_whole_and_its_neighbours_are_not() {
    let backup = HostedBackup::of_many_pages();
    let neighbours = ["another/config", "ownerx/config", "ownerx/data/aa/1"].map(str::to_owned);
    let upload = ("ownerx/data/cc/1".to_owned(), "theirs".to_owned());
    backup.storage().keys.extend(neighbours.clone());
    backup.storage().uploads.insert(upload.clone());
    backup.finished();
    let storage = backup.storage();
    assert_eq!(storage.keys, BTreeSet::from(neighbours));
    assert_eq!(storage.uploads, BTreeSet::from([upload]));
    // It is all listed before any of it goes, and looked over again at the end.
    let steps: Vec<_> = storage
        .asked
        .iter()
        .map(|asked| match asked {
            Asked::Objects => "objects".to_owned(),
            Asked::Delete(keys) => format!("delete {}", keys.len()),
            Asked::Uploads => "uploads".to_owned(),
            Asked::Abort(key) => format!("abort {key}"),
        })
        .collect();
    assert_eq!(
        steps,
        [
            "objects",
            "objects",
            "objects",
            "delete 2",
            "delete 1",
            "delete 1000",
            "delete 1000",
            "delete 494",
            "delete 3",
            "uploads",
            "uploads",
            "abort owner/data/cc/1",
            "abort owner/data/cc/2",
            "abort owner/data/cc/3",
            "objects",
            "uploads",
        ]
    );
    // One cut short leaves no snapshot whose files are gone, no index that lists
    // files that are gone, and a backup that still opens.
    let delete = |keys: &[&str]| Asked::Delete(keys.iter().map(|key| (*key).into()).collect());
    let snapshots = ["a", "b"].map(|id| format!("owner/snapshots/{}", id.repeat(64)));
    assert_eq!(storage.asked[3], Asked::Delete(snapshots.into()));
    assert_eq!(storage.asked[4], delete(&["owner/index/1"]));
    assert_eq!(
        storage.asked[8],
        delete(&["owner/config", "owner/keys/1", "owner/keys/2"])
    );
}

#[test]
#[cfg(feature = "full-tests")]
fn nothing_hosted_is_deleted_from_a_list_that_is_not_whole() {
    let cut = "<ListBucketResult><Contents><Key>owner/data/bb/1000</Key></Contents><Contents><IsTruncated>false</IsTruncated></ListBucketResult>";
    let unsaid =
        "<ListBucketResult><Contents><Key>owner/data/bb/1000</Key></Contents></ListBucketResult>";
    for second_page in [Instead::Fail, Instead::Answer(cut), Instead::Answer(unsaid)] {
        let backup = HostedBackup::of_many_pages();
        let (held, before) = (backup.storage().keys.clone(), backup.journal.effects());
        backup.interrupt(|asked| asked.len() == 2, move || Some(second_page));
        assert_eq!(backup.stopped("storage_unreached"), [0; 4]);
        assert_eq!(backup.storage().asked, [Asked::Objects, Asked::Objects]);
        assert_eq!(backup.storage().keys, held);
        assert_eq!(backup.journal.effects(), before);
        backup.finished();
    }
}

#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_delete_that_fails_part_way_says_so_and_can_be_finished() {
    // While the snapshots go, the index, the data, and what opens the backup.
    for nth in [1, 2, 4, 6] {
        for answer in [
            Instead::Fail,
            Instead::Silence,
            Instead::Deny,
            Instead::Answer("<DeleteResult/>"),
        ] {
            let backup = HostedBackup::of_many_pages();
            let before = backup.journal.effects();
            backup.interrupt(move |asked| deletes(asked) == nth, move || Some(answer));
            let sent = nth as u64;
            assert_eq!(backup.stopped("teardown_partial"), [sent, sent - 1, 0, 0]);
            assert_eq!(deletes(&backup.storage().asked), nth);
            assert_eq!(backup.journal.effects(), before);
            backup.finished();
        }
    }
    // The objects are gone, and the uploads can't be listed or stopped.
    for (at, sent) in [
        (Asked::Uploads, [6, 6, 0, 0]),
        (Asked::Abort("owner/data/cc/2".into()), [6, 6, 2, 1]),
    ] {
        let backup = HostedBackup::of_many_pages();
        let before = backup.journal.effects();
        backup.interrupt(
            move |asked| asked.last() == Some(&at),
            || Some(Instead::Fail),
        );
        assert_eq!(backup.stopped("teardown_partial"), sent);
        assert_eq!(backup.journal.effects(), before);
        backup.finished();
    }
}

#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_backup_with_nothing_in_it_is_turned_off_without_a_delete() {
    let backup = HostedBackup::never_offloaded();
    backup.storage().keys.clear();
    let result = backup.journal.run();
    assert!(matches!(result, OwnedTeardownOutcome::Finished(_)));
    let steps = [
        Asked::Objects,
        Asked::Uploads,
        Asked::Objects,
        Asked::Uploads,
    ];
    assert_eq!(backup.storage().asked, steps);
    let remote = result.remote().unwrap();
    assert_eq!((remote.delete_attempts(), remote.abort_attempts()), (0, 0));
}

/// Media that is only in the backup can appear while it is being deleted.
#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_delete_looks_at_the_journal_again_before_each_step() {
    let nth = |step: fn(&Asked) -> bool, nth: usize| {
        move |asked: &[Asked]| {
            asked.last().is_some_and(step) && asked.iter().filter(|one| step(one)).count() == nth
        }
    };
    let list = |one: &Asked| matches!(one, Asked::Objects);
    let delete = |one: &Asked| matches!(one, Asked::Delete(_));
    let abort = |one: &Asked| matches!(one, Asked::Abort(_));
    // The file's record appears while the last page is listed, or while a
    // delete or an abort is answered: the step after it is never asked for.
    for (at, reason, sent, left) in [
        (nth(list, 3), "backup_changed", [0, 0, 0, 0], 2503),
        (nth(delete, 1), "teardown_partial", [1, 1, 0, 0], 2501),
        (nth(delete, 6), "teardown_partial", [6, 6, 0, 0], 3),
        (nth(abort, 1), "teardown_partial", [6, 6, 1, 1], 2),
    ] {
        let backup = HostedBackup::of_many_pages();
        let record = archive_record(backup.journal.temp.path(), "010000_001_full");
        backup.interrupt(at, move || {
            let (ledger, event) = &record;
            fs::create_dir_all(ledger.parent().unwrap()).unwrap();
            fs::write(ledger, event).unwrap();
            None
        });
        assert_eq!(backup.stopped(reason), sent);
        let storage = backup.storage();
        assert_eq!(storage.keys.len() + storage.uploads.len(), left);
    }
}

#[test]
#[cfg(feature = "full-tests")]
fn a_hosted_delete_stops_when_the_backup_settings_change_under_it() {
    let backup = HostedBackup::of_many_pages();
    let config = backup.journal.temp.path().join("config/journal.json");
    backup.interrupt(
        |asked| deletes(asked) == 1,
        move || {
            let mut changed: serde_json::Value =
                serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
            changed["backup"]["enabled"] = json!(false);
            fs::write(&config, serde_json::to_vec(&changed).unwrap()).unwrap();
            None
        },
    );
    assert_eq!(backup.stopped("teardown_partial"), [1, 0, 0, 0]);
    assert_eq!(deletes(&backup.storage().asked), 1);
}

#[test]
fn owner_configured_destination_is_refused_after_admission_without_effects() {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("config")).unwrap();
    let config = br#"{"backup":{"enabled":true,"destination":{"repository":"s3:bucket/prefix","backend":"s3"}}}"#;
    fs::write(temp.path().join("config/journal.json"), config).unwrap();
    let result = run_owned_teardown(
        temp.path(),
        Arc::new(TestClock(AtomicI64::new(1_700_000_000))),
        ArchiveCancellation::new(),
        "fixture",
        None,
    );
    assert_eq!(result.phase(), TeardownRunPhase::Admission);
    assert!(matches!(
        result.refusal(),
        Some(TeardownRunRefusal::UnsupportedDestination)
    ));
    assert!(result.refused_before_effects());
    assert_eq!(
        fs::read(temp.path().join("config/journal.json")).unwrap(),
        config
    );
}

#[test]
fn operated_destination_without_a_binding_is_not_called_unsupported() {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("config")).unwrap();
    let config = br#"{"backup":{"enabled":true,"mode":"operated"}}"#;
    fs::write(temp.path().join("config/journal.json"), config).unwrap();
    let result = run_owned_teardown(
        temp.path(),
        Arc::new(TestClock(AtomicI64::new(1_700_000_000))),
        ArchiveCancellation::new(),
        "fixture",
        None,
    );
    assert!(!matches!(
        result.refusal(),
        Some(TeardownRunRefusal::UnsupportedDestination)
    ));
    assert!(result.refused_before_effects());
    assert_eq!(
        fs::read(temp.path().join("config/journal.json")).unwrap(),
        config
    );
}

#[cfg(any(feature = "full-tests", target_os = "android"))]
const BOUNDARY_CASES: [&str; 12] = [
    "complete",
    "superseded",
    "late_catalog",
    "late_binding",
    "cancel_body",
    "oversize_body",
    "panic_remote",
    "panic_transfer",
    "panic_postretire",
    "expiry",
    "backward",
    "cancel_post",
];

#[test]
#[ignore = "requires the copied installed package with the actual owned DNS member"]
#[cfg(all(test, feature = "full-tests"))]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn packaged_owned_teardown_boundaries() {
    let case = std::env::var("SOLSTONE_OWNED_TEARDOWN_CASE").unwrap();
    owned_teardown_boundaries(&case);
}

/// Windows resolves in process, so every case runs here without a package.
#[test]
#[cfg(all(test, feature = "full-tests"))]
#[cfg(windows)]
fn owned_teardown_boundaries_on_windows() {
    for case in BOUNDARY_CASES {
        owned_teardown_boundaries(case);
    }
}

/// Android's permanent in-process resolver uses the same owning coordinator.
#[test]
#[cfg(target_os = "android")]
fn owned_teardown_boundaries_on_android() {
    for case in BOUNDARY_CASES {
        owned_teardown_boundaries(case);
    }
}

#[cfg(all(test, feature = "full-tests"))]
fn owned_teardown_boundaries(case: &str) {
    let case = case.to_owned();
    assert!(BOUNDARY_CASES.contains(&case.as_str()));
    #[cfg(all(unix, not(target_os = "android")))]
    let parent = fs::canonicalize("/var/tmp").unwrap();
    #[cfg(any(windows, target_os = "android"))]
    let parent = fs::canonicalize(std::env::temp_dir()).unwrap();
    let temp = tempfile::Builder::new()
        .prefix("owned-teardown-journal-")
        // macOS links /var to /private/var; the journal root binds its real path.
        .tempdir_in(parent)
        .unwrap();
    fs::create_dir(temp.path().join("config")).unwrap();
    fs::write(
        temp.path().join("config/journal.json"),
        br#"{"backup":{"enabled":true,"mode":"operated"},"other":7}"#,
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let binding = HostedBinding {
        broker_endpoint: endpoint.clone(),
        account_id: "account".into(),
        instance_id: "instance".into(),
        bucket: "bucket".into(),
        prefix: "owner/&/".into(),
        broker_token: "fixture-token".into(),
    };
    save_hosted_binding(temp.path(), &binding).unwrap();
    let catalog = crate::ledger::ledger_path_for_day(temp.path(), "20260101").unwrap();
    fs::create_dir_all(catalog.parent().unwrap()).unwrap();
    let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
    super::super::read_teardown_coverage(
        &root,
        &solstone_core_backup::teardown_configuration::TeardownConfiguration::capture(&root)
            .unwrap(),
        None,
    )
    .unwrap();
    let clock = Arc::new(TestClock(AtomicI64::new(1_700_000_000)));
    let cancellation = ArchiveCancellation::new();
    let server_clock = clock.clone();
    let server_cancel = cancellation.clone();
    let journal = temp.path().to_owned();
    let server_case = case.clone();
    let expected = if ["late_binding", "expiry", "backward", "cancel_post"].contains(&case.as_str())
    {
        5
    } else if case == "superseded" {
        2
    } else if ["late_catalog", "cancel_body", "oversize_body"].contains(&case.as_str()) {
        6
    } else {
        9
    };
    let server = std::thread::spawn(move || {
        for step in 0..expected {
            let end = Instant::now() + Duration::from_secs(15);
            let (mut peer, _) = loop {
                match listener.accept() {
                    Ok(peer) => break peer,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(Instant::now() < end, "missing actual request step{step}");
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    Err(error) => panic!("{error}"),
                }
            };
            let (head, body) = request(&mut peer);
            // The look asks for its own credentials, and then the delete does.
            let credentials = step == 0 || step == 2 || server_case == "superseded";
            let expected_line = match step {
                _ if credentials => "POST /backup/credentials HTTP/1.1",
                1 => "GET /bucket?list-type=2&prefix=owner%2F%26%2Fsnapshots%2F HTTP/1.1",
                3 | 7 => "GET /bucket?list-type=2&prefix=owner%2F%26%2F HTTP/1.1",
                4 => "POST /bucket?delete= HTTP/1.1",
                5 | 8 => "GET /bucket?prefix=owner%2F%26%2F&uploads= HTTP/1.1",
                6 => "DELETE /bucket/owner/%26/part?uploadId=up%26id HTTP/1.1",
                _ => unreachable!(),
            };
            assert_eq!(head.lines().next(), Some(expected_line));
            if credentials {
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
                    json!({"scope":"maintenance"})
                );
                if server_case == "superseded" {
                    let body = br#"{"error":"binding_superseded"}"#;
                    write!(
                        peer,
                        "HTTP/1.1 401 Unauthorized\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .unwrap();
                    peer.write_all(body).unwrap();
                    continue;
                }
                respond(&mut peer,&serde_json::to_vec(&json!({
                    "access_key_id":"fixture-key","secret_access_key":"fixture-secret","session_token":"fixture-session",
                    "endpoint":endpoint,"expires_at":"2023-11-14T22:23:20Z"
                })).unwrap());
            } else {
                assert!(head.lines().any(|line| {
                    line.to_ascii_lowercase()
                        .starts_with("authorization: aws4-hmac-sha256 ")
                }));
                match step {
                    1=>respond(&mut peer,b"<ListBucketResult><IsTruncated>false</IsTruncated></ListBucketResult>"),
                    3=>respond(&mut peer,b"<ListBucketResult><Prefix>owner/&amp;/</Prefix><Contents><Key>owner/&amp;/one&amp;two</Key></Contents><IsTruncated>false</IsTruncated></ListBucketResult>"),
                    4=> {
                        assert_eq!(body,b"<Delete><Object><Key>owner/&amp;/one&amp;two</Key></Object></Delete>");
                        match server_case.as_str() {
                            "late_catalog"=>fs::write(&catalog,b"{torn\n").unwrap(),
                            "late_binding"=>{let mut changed=binding.clone();changed.bucket="different".into();save_hosted_binding(&journal,&changed).unwrap();},
                            "expiry"=>server_clock.0.store(1_700_000_600,Ordering::SeqCst),
                            "backward"=>server_clock.0.store(1_699_999_999,Ordering::SeqCst),
                            "cancel_post"=>{
                                server_cancel.cancel();
                                // Cancellation must close the in-flight request without
                                // waiting for a response. Windows may reset this socket.
                                closed(&mut peer);
                                continue;
                            },
                            _=>{},
                        }
                        respond(&mut peer,b"<DeleteResult><Deleted><Key>owner/&amp;/one&amp;two</Key></Deleted></DeleteResult>");
                    },
                    5 if server_case=="cancel_body"=>{
                        peer.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 500\r\n\r\nx").unwrap();
                        server_cancel.cancel();
                    },
                    5 if server_case=="oversize_body"=>{
                        let length=4*1024*1024+1;
                        write!(peer,"HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n").unwrap();
                        let _=peer.write_all(&vec![b'x';length]);
                    },
                    5=>respond(&mut peer,b"<ListMultipartUploadsResult><Prefix>owner/&amp;/</Prefix><Upload><Key>owner/&amp;/part</Key><UploadId>up&amp;id</UploadId></Upload><IsTruncated>false</IsTruncated></ListMultipartUploadsResult>"),
                    6=>{assert!(body.is_empty());respond(&mut peer,b"");},
                    7=>respond(&mut peer,b"<ListBucketResult><IsTruncated>false</IsTruncated></ListBucketResult>"),
                    8=>respond(&mut peer,b"<ListMultipartUploadsResult><IsTruncated>false</IsTruncated></ListMultipartUploadsResult>"),
                    _=>unreachable!(),
                }
            }
            if step == 5 && ["cancel_body", "oversize_body"].contains(&server_case.as_str()) {
                closed(&mut peer);
            }
        }
        assert!(
            matches!(listener.accept(),Err(error) if error.kind()==std::io::ErrorKind::WouldBlock)
        );
        expected
    });
    let cut = match case.as_str() {
        "panic_remote" => Some(TeardownRunPhase::Remote),
        "panic_transfer" => Some(TeardownRunPhase::CarrierTransfer),
        "panic_postretire" => Some(TeardownRunPhase::FinalChecks),
        _ => None,
    };
    PANIC_AT.with(|slot| slot.set(cut));
    // This installed fixture drives the coordinator directly with the actual owned
    // DNS member. Its writers use the actual protocols.
    let result = execute(
        temp.path(),
        Outside::new(clock, cancellation),
        "fixture",
        None,
    );
    assert_eq!(server.join().unwrap(), expected);
    let remote = result.remote().unwrap();
    assert_eq!(remote.delete_attempts(), u64::from(case != "superseded"));
    if case == "cancel_post" {
        assert_eq!(remote.delete_confirmations(), 0);
        assert_eq!(remote.abort_attempts(), 0);
    }
    if ["late_catalog", "cancel_body", "oversize_body"].contains(&case.as_str()) {
        assert_eq!(remote.delete_confirmations(), 1);
        assert_eq!(remote.abort_attempts(), 0);
    }
    if ["complete", "superseded"].contains(&case.as_str()) {
        assert!(matches!(result, OwnedTeardownOutcome::Finished(_)));
        // Another copy of the journal has the backup now: this one lets go of
        // it and says nothing was deleted, because nothing was.
        let deleted = case == "complete";
        assert_eq!(super::super::superseded(&result), !deleted);
        super::super::record_backup_off(
            temp.path(),
            &result,
            solstone_core_removals::Surface::Web {
                page: solstone_core_removals::Page::Backup,
            },
        );
        assert_eq!(
            solstone_core_removals::history(temp.path(), 10)
                .unwrap()
                .total,
            usize::from(deleted)
        );
        if deleted {
            assert_eq!(remote.delete_confirmations(), 1);
            assert_eq!(remote.abort_attempts(), 1);
            assert_eq!(remote.abort_confirmations(), 1);
            assert!(remote.objects_empty() && remote.uploads_empty());
        }
        assert!(result.binding().unwrap().complete());
        let retirement = result.retirement().unwrap();
        assert_eq!(
            retirement.effect(),
            ActivityCarrierRetirementEffect::Removed
        );
        // Windows has no directory flush; there the removal is confirmed unflushed.
        assert_eq!(
            retirement.root_durability(),
            if cfg!(windows) {
                Durability::Unproven
            } else {
                Durability::Synced
            }
        );
        assert_eq!(retirement.confirmation(), Confirmation::Confirmed);
        assert!(retirement.failures().is_empty());
        assert!(!temp.path().join("backup/hosted/binding.json").exists());
        assert!(observe_obligations(&root).unwrap().entries().is_empty());
        assert!(
            fs::read_to_string(temp.path().join("config/journal.json"))
                .unwrap()
                .contains("\"other\": 7")
        );
        drop(ActivityLease::try_acquire(root.clone()).unwrap());
    } else {
        assert!(!matches!(result, OwnedTeardownOutcome::Finished(_)));
        assert!(matches!(
            ActivityLease::try_acquire(root.clone()),
            Err(ActivityAdmissionError::Busy)
        ));
        if cut.is_some() {
            assert!(matches!(result, OwnedTeardownOutcome::Unknown(_)));
        }
        if case == "panic_postretire" {
            assert_eq!(
                result.retirement().unwrap().effect(),
                ActivityCarrierRetirementEffect::Removed
            );
            assert!(result.binding().unwrap().complete());
            assert!(observe_obligations(&root).unwrap().entries().is_empty());
        } else {
            assert!(result.retirement().is_none());
            assert!(!observe_obligations(&root).unwrap().entries().is_empty());
        }
        if case == "panic_transfer" {
            assert!(result.publication().is_some() && result.binding().unwrap().complete());
            assert!(
                result.carrier().is_none(),
                "no owner reconstruction after consuming transfer"
            );
            assert!(result.attempts().retirement());
        }
        if !["panic_transfer", "panic_postretire"].contains(&case.as_str()) {
            assert!(!result.attempts().clear());
            assert!(temp.path().join("backup/hosted/binding.json").is_file());
        }
    }
    std::thread::spawn(move || drop(result)).join().unwrap();
    drop(ActivityLease::try_acquire(root).unwrap());
    println!("owned_teardown_{case}_ok requests={expected}");
}

#[test]
fn desktop_run_owned_teardown_refusal_does_not_create_recovery_file() {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("config")).unwrap();
    let config = br#"{"backup":{"enabled":true,"destination":{"repository":"s3:bucket/prefix","backend":"s3"}}}"#;
    fs::write(temp.path().join("config/journal.json"), config).unwrap();
    let result = run_owned_teardown(
        temp.path(),
        Arc::new(TestClock(AtomicI64::new(1_700_000_000))),
        ArchiveCancellation::new(),
        "fixture",
        None,
    );
    assert_eq!(result.phase(), TeardownRunPhase::Admission);
    assert!(result.refused_before_effects());
    let recovery_file = temp.path().join("backup/teardown-recovery.json");
    assert!(!recovery_file.exists());
    assert_eq!(
        fs::read(temp.path().join("config/journal.json")).unwrap(),
        config
    );
}

#[cfg(target_os = "android")]
#[path = "android_tests.rs"]
mod android_tests;
