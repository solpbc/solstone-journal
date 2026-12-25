// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An erase that also removes the thing from every backup, end to end: a real
//! recording deleted and erased through the trash's own kinds, backups written
//! by the journal's own backup run to a loopback S3 bucket, the backup half
//! drained by the maintenance routine through the journal's restic helper, and
//! stock restic as the outside check. Synthetic journal only. Run explicitly:
//!
//! SOLSTONE_NATIVE_RESTIC=<restic> SOLSTONE_NATIVE_RCLONE=<rclone> \
//!   cargo test -p solstone-core-maintenance --test backup_erase_native -- --ignored --test-threads 1
//!
//! The helper, `restic-erase`, sits beside that restic, as in a payload.

use std::fs;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use jiff::tz::Offset;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
use solstone_core_backup::archive_admission::{ArchiveBudget, ArchiveCancellation};
use solstone_core_backup::archive_readback::OwnedReadOperation;
use solstone_core_backup::{
    Destination, generate_and_store_keys, record_verification_result, set_destination, set_enabled,
    set_offload, set_recovery_key_confirmed,
};
use solstone_core_backup_runtime::hosted_runtime::{
    HttpError, HttpRequest, HttpResponse, HttpTransport,
};
use solstone_core_backup_runtime::{
    BackupServices, Clock, DirectReadFinishOwner, NativeJournalMaintenance, SystemToolRunner,
    UreqHttpTransport, admit_prepared_archive_owned_creator_installed,
    admit_prepared_archive_owned_read_installed, init_repository, run_backup,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_offload::run::{
    OwnedOffloadPlanFinish, create_owned_planned_offload_offers, prepare_owned_offload_plan,
};
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_retention::marks::Mark;
use solstone_core_retention::remove_marked::{
    OwnedReviewedArchiveFinish, remove_reviewed_with_owned_archive,
};
use solstone_core_retention::review_context::{check_review_context, read_review_context};

const DAY: &str = "20261101";
const STREAM: &str = "macbook";
const ERASED: &str = "090000_300";
const KEPT: &str = "091000_300";

struct WallClock;
impl Clock for WallClock {
    fn now_unix(&self) -> i64 {
        Timestamp::now().as_second()
    }
    fn iso_week(&self) -> u8 {
        Offset::UTC
            .to_datetime(Timestamp::now())
            .date()
            .iso_week_date()
            .week()
            .unsigned_abs()
    }
}

/// The loopback bucket can't answer S3's versioning and object-lock queries.
/// This answers them as a bucket configured `versioning`, read-only, and sends
/// everything else on.
struct BucketSays {
    versioning: &'static str,
}
impl HttpTransport for BucketSays {
    fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
        self.execute_cancellable(request, &ArchiveCancellation::new())
    }
    fn execute_cancellable(
        &self,
        request: &HttpRequest,
        cancellation: &ArchiveCancellation,
    ) -> Result<HttpResponse, HttpError> {
        let answer = |status: u16, body: String| {
            Ok(HttpResponse {
                status,
                headers: vec![],
                body: body.into_bytes(),
            })
        };
        if request.url.ends_with("?object-lock=") {
            return answer(
                404,
                "<Error><Code>ObjectLockConfigurationNotFoundError</Code></Error>".into(),
            );
        }
        if request.url.ends_with("?versioning=") {
            return answer(
                200,
                format!(
                    "<VersioningConfiguration><Status>{}</Status></VersioningConfiguration>",
                    self.versioning
                ),
            );
        }
        UreqHttpTransport.execute_cancellable(request, cancellation)
    }
}

struct OwnedChild(Child);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn required(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("{name} is required")))
}

fn native_tempdir(prefix: &str) -> tempfile::TempDir {
    let within =
        std::env::var_os("SOLSTONE_NATIVE_TMP").map_or_else(std::env::temp_dir, PathBuf::from);
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(within)
        .unwrap()
}

fn serve_s3(rclone: &Path, directory: &Path) -> (OwnedChild, String) {
    fs::create_dir_all(directory.join("fixture-bucket")).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let child = Command::new(rclone)
        .args(["serve", "s3"])
        .arg(directory)
        .args([
            "--no-cleanup",
            "--addr",
            &address.to_string(),
            "--config",
            "/dev/null",
        ])
        .env("RCLONE_AUTH_KEY", "\"fixture-access,fixture-secret\"")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("fixture S3 server");
    let owned = OwnedChild(child);
    let deadline = Instant::now() + Duration::from_secs(15);
    while TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err() {
        assert!(Instant::now() < deadline, "S3 fixture readiness");
        std::thread::sleep(Duration::from_millis(50));
    }
    (owned, format!("http://{address}"))
}

struct Fixture {
    _server: OwnedChild,
    tmp: tempfile::TempDir,
    journal: PathBuf,
    restic: PathBuf,
    repository: String,
    password: String,
}

fn segment_rel(key: &str) -> String {
    format!("chronicle/{DAY}/{STREAM}/{key}")
}

impl Fixture {
    fn new() -> Self {
        let restic = required("SOLSTONE_NATIVE_RESTIC");
        assert!(
            restic.with_file_name("restic-erase").is_file(),
            "restic-erase must sit beside {}",
            restic.display()
        );
        let rclone = required("SOLSTONE_NATIVE_RCLONE");
        let tmp = native_tempdir("backup-erase-");
        let (server, endpoint) = serve_s3(&rclone, &tmp.path().join("s3"));
        let repository = format!("s3:{endpoint}/fixture-bucket/byo");
        let destination = Destination {
            repository: repository.clone(),
            backend: "s3".into(),
            credentials:
                json!({"access_key_id": "fixture-access", "secret_access_key": "fixture-secret"})
                    .as_object()
                    .unwrap()
                    .clone(),
        };
        let journal = tmp.path().join("journal");
        fs::create_dir_all(journal.join("config")).unwrap();
        for key in [ERASED, KEPT] {
            let dir = journal.join(segment_rel(key));
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("audio.m4a"),
                format!("synthetic audio {key} ").repeat(4000),
            )
            .unwrap();
            fs::write(
                dir.join("audio.jsonl"),
                format!("{{\"text\":\"synthetic words {key}\"}}\n"),
            )
            .unwrap();
        }
        set_destination(&journal, &destination).unwrap();
        let keys = generate_and_store_keys(&journal).unwrap();
        init_repository(
            &SystemToolRunner,
            &destination,
            &keys.daily_key,
            &keys.recovery_key,
            &restic,
        )
        .expect("init");
        set_enabled(&journal, true).unwrap();
        set_recovery_key_confirmed(&journal, true).unwrap();
        Self {
            _server: server,
            tmp,
            journal,
            restic,
            repository,
            password: keys.daily_key,
        }
    }

    fn services(&self) -> BackupServices<'_> {
        self.services_with(&UreqHttpTransport)
    }

    fn services_with<'a>(&'a self, http: &'a dyn HttpTransport) -> BackupServices<'a> {
        BackupServices {
            runner: &SystemToolRunner,
            http,
            clock: &WallClock,
            restic: Some((&self.restic).into()),
            rclone_path: None,
            version: "backup-erase-fixture",
            journal_maintenance: &NativeJournalMaintenance,
        }
    }

    fn backup(&self) -> String {
        std::thread::sleep(Duration::from_millis(1100));
        let result = run_backup(&self.journal, &self.services());
        assert_eq!(result.status, "ok", "{result:?}");
        result.snapshot_id.unwrap()
    }

    fn restic_with(&self, program: &Path, args: &[&str]) -> std::process::Output {
        Command::new(program)
            .args(args)
            .env("RESTIC_REPOSITORY", &self.repository)
            .env("RESTIC_PASSWORD", &self.password)
            .env("AWS_ACCESS_KEY_ID", "fixture-access")
            .env("AWS_SECRET_ACCESS_KEY", "fixture-secret")
            .env("RESTIC_CACHE_DIR", self.tmp.path().join("cache"))
            .output()
            .unwrap()
    }

    fn restic(&self, args: &[&str]) -> String {
        let output = self.restic_with(&self.restic, args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn snapshots(&self) -> Vec<Value> {
        serde_json::from_str(&self.restic(&["snapshots", "--json"])).unwrap()
    }

    /// Every data piece under `rel` in `snapshot`, read with stock restic.
    fn pieces(&self, snapshot: &str, rel: &str) -> Vec<String> {
        let root = self.journal.canonicalize().unwrap().join(rel);
        let tree: Value = serde_json::from_str(&self.restic(&[
            "cat",
            "tree",
            &format!("{snapshot}:{}", root.display()),
        ]))
        .unwrap();
        tree["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|node| node["content"].as_array().cloned().unwrap_or_default())
            .map(|id| id.as_str().unwrap().to_owned())
            .collect()
    }

    /// Stock restic lists `rel` in any snapshot.
    fn listed_anywhere(&self, rel: &str) -> bool {
        let root = self.journal.canonicalize().unwrap();
        self.snapshots().iter().any(|sn| {
            self.restic(&["ls", "--json", sn["id"].as_str().unwrap()])
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|node| node["path"].as_str().map(str::to_owned))
                .any(|path| path == root.join(rel).to_string_lossy())
        })
    }

    /// The physical scan, through the helper's read-only command, of a list
    /// built independently above.
    fn stored_copies(&self, pieces: &[String]) -> u64 {
        let list = self.tmp.path().join("control.json");
        let targets: Vec<String> = pieces.iter().map(|id| format!("data:{id}")).collect();
        fs::write(&list, json!({"schema": 1, "targets": targets}).to_string()).unwrap();
        let helper = self.restic.with_file_name("restic-erase");
        let output = self.restic_with(
            &helper,
            &[
                "--no-cache",
                "scan-blobs",
                "--state",
                list.to_str().unwrap(),
            ],
        );
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<Value>(&output.stdout).unwrap()["occurrences"]
            .as_u64()
            .unwrap()
    }
}

impl Fixture {
    /// Put one made-up file in the journal.
    fn put(&self, rel: &str, bytes: impl AsRef<[u8]>) {
        let path = self.journal.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    /// A backup as versions before this one made it: of the whole journal.
    fn older_backup(&self) -> String {
        let journal = self.journal.canonicalize().unwrap();
        self.archive(
            &["--tag", "solstone-archive"],
            journal.parent().unwrap(),
            &[journal.to_str().unwrap()],
        )
    }

    /// Media archives an offload uploaded and never recorded, at the paths it
    /// gives them: a descriptor's folder and the file's own name.
    fn unrecorded_archive(&self, folder: &Path, names: &[&str]) -> String {
        let paths: Vec<String> = names
            .iter()
            .map(|name| format!("/proc/self/fd/9/{name}"))
            .collect();
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        self.archive(
            &[
                "--tag",
                "spb-offload-archive",
                "--time",
                "2026-11-02 10:00:00",
            ],
            folder,
            &paths,
        )
    }

    fn archive(&self, options: &[&str], folder: &Path, paths: &[&str]) -> String {
        let before: Vec<Value> = self.snapshots();
        let output = Command::new("bash")
            .args(["-c", "exec 9<\"$1\"; shift; exec \"$@\"", "archive"])
            .arg(folder)
            .arg(&self.restic)
            .args(["backup", "-q"])
            .args(options)
            .args(paths)
            .env("RESTIC_REPOSITORY", &self.repository)
            .env("RESTIC_PASSWORD", &self.password)
            .env("AWS_ACCESS_KEY_ID", "fixture-access")
            .env("AWS_SECRET_ACCESS_KEY", "fixture-secret")
            .env("RESTIC_CACHE_DIR", self.tmp.path().join("cache"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let made = self
            .snapshots()
            .into_iter()
            .find(|sn| !before.iter().any(|old| old["id"] == sn["id"]))
            .unwrap();
        made["id"].as_str().unwrap().to_owned()
    }

    /// The snapshot that is `id`, or was rewritten from it.
    fn now(&self, id: &str) -> Option<String> {
        self.snapshots()
            .iter()
            .find(|sn| sn["id"] == id || sn["original"] == id)
            .map(|sn| sn["id"].as_str().unwrap().to_owned())
    }

    /// Delete the recording, erase it with its backups, and drain that.
    fn erase_with_backups(&self, key: &str) -> solstone_core_offload::backup_erase::Report {
        let id = delete(&self.journal, key);
        erase(&self.journal, &id, true);
        let removes = BucketSays { versioning: "" };
        solstone_core_offload::backup_erase::run(&self.journal, &self.services_with(&removes))
    }
}

fn web() -> Surface {
    Surface::Web {
        page: Page::Settings,
    }
}

fn segment_unit(key: &str) -> Unit {
    Unit::Segment {
        day: DAY.into(),
        stream: STREAM.into(),
        segment: key.into(),
    }
}

/// Delete the recording to the trash through its own kind; returns the item id.
fn delete(journal: &Path, key: &str) -> String {
    solstone_core_import::trash_kinds::with_kinds(journal, |kinds| {
        let unit = segment_unit(key);
        let kind = kinds
            .iter()
            .find(|kind| kind.handles(&unit))
            .expect("a kind for recordings");
        solstone_core_trash::detach(
            journal,
            *kind,
            unit,
            Action::SegmentDelete,
            web(),
            vec![segment_rel(key)],
        )
        .expect("delete to the trash")
        .id
    })
}

fn erase(journal: &Path, id: &str, backups: bool) {
    solstone_core_import::trash_kinds::with_kinds(journal, |kinds| {
        solstone_core_trash::erase_with(journal, kinds, id, Action::Erase, web(), None, backups)
            .expect("erase")
    });
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn erase_with_backups_removes_it_from_every_backup_and_keeps_everything_else() {
    let fixture = Fixture::new();
    let journal = &fixture.journal;
    let before_delete = fixture.backup();
    let id = delete(journal, ERASED);
    assert!(journal.join(".trash").join(&id).exists());
    let in_trash = fixture.backup();
    let erased_pieces = {
        let mut pieces = fixture.pieces(&before_delete, &segment_rel(ERASED));
        pieces.extend(fixture.pieces(
            &in_trash,
            &format!(".trash/{id}/files/{}", segment_rel(ERASED)),
        ));
        pieces
    };
    let kept_pieces = fixture.pieces(&in_trash, &segment_rel(KEPT));
    assert!(
        !erased_pieces.is_empty() && fixture.stored_copies(&erased_pieces) > 0,
        "positive control"
    );

    // Erase now, with the choice ticked: the local erase is done at once, and
    // the entry is written for the backup half.
    erase(journal, &id, true);
    assert!(
        !journal.join(".trash").join(&id).exists(),
        "the local erase waits for nothing"
    );
    let (entries, _) = solstone_core_trash::backup_erase::pending(journal);
    assert_eq!(entries.len(), 1, "one entry for the item the act erased");
    assert_eq!(entries[0].id, id);

    let removes = BucketSays { versioning: "" };
    let report =
        solstone_core_offload::backup_erase::run(journal, &fixture.services_with(&removes));
    assert_eq!(report.state, "done", "{report:?}");
    assert_eq!(
        (report.removed, report.shared, report.staying),
        (1, 0, 0),
        "{report:?}"
    );
    assert!(
        solstone_core_trash::backup_erase::pending(journal)
            .0
            .is_empty()
    );

    // Stock restic: healthy, every backup kept, the erased recording at neither
    // path, the kept one restoring byte for byte.
    fixture.restic(&["check", "--read-data", "-q"]);
    assert_eq!(fixture.snapshots().len(), 2, "no backup was lost");
    assert!(!fixture.listed_anywhere(&format!("{}/audio.m4a", segment_rel(ERASED))));
    assert!(!fixture.listed_anywhere(&format!(".trash/{id}")));
    assert!(
        fixture.listed_anywhere(&format!("{}/tombstone.json", segment_rel(ERASED))),
        "the tombstone stays"
    );
    assert_eq!(
        fixture.stored_copies(&erased_pieces),
        0,
        "its stored pieces are gone"
    );
    assert!(fixture.stored_copies(&kept_pieces) > 0);
    let restored = fixture.tmp.path().join("restored");
    for sn in fixture.snapshots() {
        let target = restored.join(sn["id"].as_str().unwrap());
        fixture.restic(&[
            "restore",
            sn["id"].as_str().unwrap(),
            "--target",
            target.to_str().unwrap(),
            "-q",
        ]);
        let kept = target
            .join(journal.canonicalize().unwrap().strip_prefix("/").unwrap())
            .join(segment_rel(KEPT))
            .join("audio.m4a");
        assert_eq!(
            fs::read(&kept).unwrap(),
            fs::read(journal.join(segment_rel(KEPT)).join("audio.m4a")).unwrap()
        );
    }

    // The removal history says so.
    let history = solstone_core_removals::history(journal, 50).unwrap();
    assert!(
        format!("{history:?}").contains("BackupErase"),
        "the history holds the backup half"
    );
}

/// sol pbc's operated storage, with a stub broker handing out credentials for
/// the loopback bucket. It records each scope asked for.
struct StubBroker {
    endpoint: String,
    scopes: std::cell::RefCell<Vec<String>>,
}
impl StubBroker {
    fn answer(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
        if !request.url.ends_with("/backup/credentials") {
            return Err(HttpError::Other);
        }
        let scope = serde_json::from_slice::<Value>(&request.body).unwrap()["scope"]
            .as_str()
            .unwrap()
            .to_owned();
        self.scopes.borrow_mut().push(scope);
        Ok(HttpResponse {
            status: 200,
            headers: vec![],
            body: serde_json::to_vec(&json!({
                "access_key_id": "fixture-access", "secret_access_key": "fixture-secret",
                "session_token": "fixture-session", "endpoint": self.endpoint,
                "expires_at": "2099-01-01T00:00:00Z",
            }))
            .unwrap(),
        })
    }
}
impl HttpTransport for StubBroker {
    fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
        self.answer(request)
    }
    fn execute_cancellable(
        &self,
        request: &HttpRequest,
        _: &ArchiveCancellation,
    ) -> Result<HttpResponse, HttpError> {
        self.answer(request)
    }
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn operated_storage_takes_the_same_choice_through_the_maintenance_credential() {
    let fixture = Fixture::new();
    let journal = &fixture.journal;
    let endpoint = fixture
        .repository
        .trim_start_matches("s3:")
        .trim_end_matches("/fixture-bucket/byo")
        .to_owned();
    solstone_core_backup::save_hosted_binding(
        journal,
        &solstone_core_backup::HostedBinding {
            broker_endpoint: "https://broker.invalid".into(),
            account_id: "synthetic-account".into(),
            instance_id: "synthetic-instance".into(),
            bucket: "fixture-bucket".into(),
            prefix: "byo".into(),
            broker_token: "synthetic-broker-token".into(),
        },
    )
    .unwrap();
    solstone_core_backup::set_mode(journal, "operated").unwrap();
    let broker = StubBroker {
        endpoint,
        scopes: std::cell::RefCell::new(Vec::new()),
    };
    let rclone = required("SOLSTONE_NATIVE_RCLONE");
    let services = BackupServices {
        rclone_path: Some(&rclone),
        ..fixture.services_with(&broker)
    };
    let backup = || {
        std::thread::sleep(Duration::from_millis(1100));
        let result = run_backup(journal, &services);
        assert_eq!(result.status, "ok", "{result:?}");
        result.snapshot_id.unwrap()
    };
    let before_delete = backup();
    let id = delete(journal, ERASED);
    let in_trash = backup();
    let mut erased_pieces = fixture.pieces(&before_delete, &segment_rel(ERASED));
    erased_pieces.extend(fixture.pieces(
        &in_trash,
        &format!(".trash/{id}/files/{}", segment_rel(ERASED)),
    ));
    assert!(
        !erased_pieces.is_empty() && fixture.stored_copies(&erased_pieces) > 0,
        "positive control"
    );
    let kept_pieces = fixture.pieces(&in_trash, &segment_rel(KEPT));
    assert!(
        !broker.scopes.borrow().iter().any(|s| s == "maintenance"),
        "a backup never asks for the delete-capable credential"
    );

    erase(journal, &id, true);
    assert_eq!(
        solstone_core_trash::backup_erase::pending(journal).0.len(),
        1
    );
    broker.scopes.borrow_mut().clear();
    let report = solstone_core_offload::backup_erase::run(journal, &services);
    assert_eq!(report.state, "done", "{report:?}");
    assert_eq!(
        (report.removed, report.shared, report.staying),
        (1, 0, 0),
        "{report:?}"
    );
    let asked = broker.scopes.borrow().clone();
    assert!(
        !asked.is_empty() && asked.iter().all(|s| s == "maintenance"),
        "the erase takes only the maintenance credential: {asked:?}"
    );

    fixture.restic(&["check", "--read-data", "-q"]);
    assert_eq!(fixture.snapshots().len(), 2, "no backup was lost");
    assert!(!fixture.listed_anywhere(&format!("{}/audio.m4a", segment_rel(ERASED))));
    assert!(!fixture.listed_anywhere(&format!(".trash/{id}")));
    assert_eq!(fixture.stored_copies(&erased_pieces), 0);
    assert!(fixture.stored_copies(&kept_pieces) > 0);
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn storage_that_keeps_versions_or_cant_say_is_never_called_done() {
    for (versioning, reason) in [(Some("Enabled"), "versions"), (None, "unknown")] {
        let fixture = Fixture::new();
        let journal = &fixture.journal;
        fixture.backup();
        let id = delete(journal, ERASED);
        fixture.backup();
        erase(journal, &id, true);
        let says = versioning.map(|versioning| BucketSays { versioning });
        let services = match &says {
            Some(says) => fixture.services_with(says),
            None => fixture.services(),
        };
        let report = solstone_core_offload::backup_erase::run(journal, &services);
        assert_eq!(
            (report.state.as_str(), report.reason.as_deref()),
            ("stays", Some(reason)),
            "{report:?}"
        );
        assert_eq!(report.staying, 1);
        // No backup can restore it all the same.
        assert!(!fixture.listed_anywhere(&format!(".trash/{id}")));
        let status = solstone_core_offload::backup_erase::status(journal);
        assert_eq!(
            (status.state.as_str(), status.reason.as_deref()),
            ("stays", Some(reason))
        );
        // The page counts the storage half by these two.
        assert_eq!(
            (status.partly, status.keeps.as_deref()),
            (Some(0), Some(reason)),
            "{status:?}"
        );
        let history = format!(
            "{:?}",
            solstone_core_removals::history(journal, 50).unwrap()
        );
        assert!(history.contains("BackupEraseStays"), "{history}");
    }
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn erase_without_backups_writes_no_entry_and_the_backups_keep_it() {
    let fixture = Fixture::new();
    let journal = &fixture.journal;
    fixture.backup();
    let id = delete(journal, ERASED);
    fixture.backup();
    erase(journal, &id, false);
    assert!(
        solstone_core_trash::backup_erase::pending(journal)
            .0
            .is_empty()
    );
    let report = solstone_core_offload::backup_erase::run(journal, &fixture.services());
    assert_eq!(report.state, "nothing");
    assert!(
        fixture.listed_anywhere(&format!(".trash/{id}")),
        "unticked leaves the backups as they were"
    );
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn a_timed_erase_follows_the_setting_and_backup_off_writes_no_entry() {
    let fixture = Fixture::new();
    let journal = &fixture.journal;
    fixture.backup();
    let id = delete(journal, ERASED);
    fixture.backup();
    // The setting on: what the timer erases leaves the backups too.
    let config = journal.join("config/journal.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    value["trash"] = json!({"erase_from_backups": true, "erase_after_days": 1});
    fs::write(&config, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
    let later = Timestamp::now() + SignedDuration::from_hours(24 * 31);
    solstone_core_import::trash_kinds::sweep(journal, later);
    let (entries, _) = solstone_core_trash::backup_erase::pending(journal);
    assert_eq!(
        entries.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
        [id.as_str()]
    );
    // Backup turned off: an erase writes nothing, and what was pending for the
    // destination that is gone is retired unreached.
    set_enabled(journal, false).unwrap();
    let other = delete(journal, KEPT);
    erase(journal, &other, true);
    assert_eq!(
        solstone_core_trash::backup_erase::pending(journal).0.len(),
        1,
        "no entry while backup is off"
    );
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn each_entry_stands_alone_and_nothing_unreadable_is_dropped() {
    let fixture = Fixture::new();
    let journal = &fixture.journal;
    fixture.backup();
    let first = delete(journal, ERASED);
    let second = delete(journal, KEPT);
    fixture.backup();
    erase(journal, &first, true);
    erase(journal, &second, true);
    let dir = journal.join("health/backup-erase");
    // The second waits on its own, not yet due; a torn entry sits beside them.
    let later = solstone_core_time::utc_rfc3339(Timestamp::now() + SignedDuration::from_hours(3));
    fs::write(
        dir.join("status.json"),
        serde_json::to_vec(&json!({
            "state": "failed", "pending": 2, "updated": solstone_core_time::utc_rfc3339(Timestamp::now()),
            "held": {second.clone(): {"reason": "ledger", "attempts": 1, "next_try": later}},
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(dir.join("torn.json"), b"{").unwrap();

    let removes = BucketSays { versioning: "" };
    let report =
        solstone_core_offload::backup_erase::run(journal, &fixture.services_with(&removes));
    // The fixture's recordings share a small piece, so the first is removed
    // or removed-but-shared: either way it ran.
    assert_eq!(
        report.removed + report.shared,
        1,
        "the first ran while the second sat out: {report:?}"
    );
    let (left, torn) = solstone_core_trash::backup_erase::pending(journal);
    assert_eq!(
        left.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
        [second.as_str()]
    );
    assert_eq!(torn, ["torn.json"], "an entry that can't be read is kept");
    let status = solstone_core_offload::backup_erase::status(journal);
    assert_eq!(status.pending, 2, "{status:?}");
    assert!(status.held.contains_key(&second), "{status:?}");
    assert!(!fixture.listed_anywhere(&format!("{}/audio.m4a", segment_rel(ERASED))));
    assert!(
        fixture.listed_anywhere(&format!("{}/audio.m4a", segment_rel(KEPT))),
        "a held entry's thing is untouched"
    );

    // A destination other than the one set up now: retired unreached, with no
    // claim; the torn entry still waits and says so.
    let path = dir.join(format!("{second}.json"));
    let mut entry: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    entry["destination"] = json!("byo:s3:somewhere-else");
    fs::write(&path, serde_json::to_vec(&entry).unwrap()).unwrap();
    let report =
        solstone_core_offload::backup_erase::run(journal, &fixture.services_with(&removes));
    assert_eq!(report.unreached, 1, "{report:?}");
    assert!(
        solstone_core_trash::backup_erase::pending(journal)
            .0
            .is_empty()
    );
    let status = solstone_core_offload::backup_erase::status(journal);
    assert_eq!(
        (status.state.as_str(), status.reason.as_deref()),
        ("failed", Some("unreadable")),
        "{status:?}"
    );
    let results = fs::read_to_string(dir.join("results.jsonl")).unwrap();
    assert!(results.contains("not_reached"), "{results}");
    let history = format!(
        "{:?}",
        solstone_core_removals::history(journal, 50).unwrap()
    );
    assert_eq!(
        history.matches("BackupErase").count(),
        1,
        "no claim for the unreached one"
    );
}

/// Back up a copy of the journal from another place, as an earlier copy of it
/// would have, and record that place as where it was restored from.
fn earlier_copy(fixture: &Fixture, name: &str) -> PathBuf {
    let old = fixture.tmp.path().join(name);
    let status = Command::new("cp")
        .args(["-a"])
        .arg(&fixture.journal)
        .arg(&old)
        .status()
        .unwrap();
    assert!(status.success());
    let old = old.canonicalize().unwrap();
    fixture.restic(&["backup", old.to_str().unwrap(), "-q"]);
    std::thread::sleep(Duration::from_millis(1100));
    let at = solstone_core_time::utc_z(Timestamp::now(), solstone_core_time::Precision::Secs);
    std::thread::sleep(Duration::from_millis(1100));
    solstone_core_backup_runtime::erase_paths::record_origin(
        &fixture.journal,
        &"a".repeat(64),
        old.to_str().unwrap(),
        &at,
    )
    .unwrap();
    old
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn a_restored_journals_old_place_is_reached_only_when_gone_and_quiet() {
    let removes = BucketSays { versioning: "" };
    let old_holds = |fixture: &Fixture, old: &Path, key: &str| {
        let wanted = format!("{}/{}/audio.m4a", old.display(), segment_rel(key));
        fixture.snapshots().iter().any(|sn| {
            fixture
                .restic(&["ls", sn["id"].as_str().unwrap()])
                .lines()
                .any(|l| l == wanted)
        })
    };

    // Still on this device: left alone, and the entry says older backups hold it.
    let fixture = Fixture::new();
    let journal = &fixture.journal;
    let old = earlier_copy(&fixture, "old-journal");
    fixture.backup();
    let first = delete(journal, ERASED);
    fixture.backup();
    erase(journal, &first, true);
    let report =
        solstone_core_offload::backup_erase::run(journal, &fixture.services_with(&removes));
    assert_eq!(report.staying, 1, "{report:?}");
    assert!(
        old_holds(&fixture, &old, ERASED),
        "the old place is left alone"
    );
    let results = fs::read_to_string(journal.join("health/backup-erase/results.jsonl")).unwrap();
    assert!(results.contains("still_on_this_device"), "{results}");
    assert!(
        format!(
            "{:?}",
            solstone_core_removals::history(journal, 50).unwrap()
        )
        .contains("BackupErasePartly")
    );

    // Gone from this device and quiet since the restore: reached.
    fs::remove_dir_all(&old).unwrap();
    let second = delete(journal, KEPT);
    fixture.backup();
    erase(journal, &second, true);
    let report =
        solstone_core_offload::backup_erase::run(journal, &fixture.services_with(&removes));
    assert_eq!(report.removed + report.shared, 1, "{report:?}");
    assert!(
        !old_holds(&fixture, &old, KEPT),
        "the old place's backups are rewritten"
    );
    fixture.restic(&["check", "-q"]);

    // Backed up again since the restore: left alone.
    let fixture = Fixture::new();
    let journal = &fixture.journal;
    let old = earlier_copy(&fixture, "old-journal");
    fixture.restic(&["backup", old.to_str().unwrap(), "-q"]);
    fs::remove_dir_all(&old).unwrap();
    fixture.backup();
    let id = delete(journal, ERASED);
    fixture.backup();
    erase(journal, &id, true);
    let report =
        solstone_core_offload::backup_erase::run(journal, &fixture.services_with(&removes));
    assert_eq!(report.staying, 1, "{report:?}");
    assert!(old_holds(&fixture, &old, ERASED));
    let results = fs::read_to_string(journal.join("health/backup-erase/results.jsonl")).unwrap();
    assert!(results.contains("backed_up_since_the_restore"), "{results}");
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn an_erase_reaches_what_a_journal_merge_copied() {
    let fixture = Fixture::new();
    let work = "imports/archive-merge-work";
    let audio = fs::read(fixture.journal.join(segment_rel(ERASED)).join("audio.m4a")).unwrap();
    let kept = fs::read(fixture.journal.join(segment_rel(KEPT)).join("audio.m4a")).unwrap();
    let staged = format!("{work}/runs/0a1b/staged-publish");
    let extracted = format!("{work}/extract-0a1b/journal/chronicle/{DAY}/old/{ERASED}");
    fixture.put(
        &format!("{staged}/{}/audio.m4a", segment_rel(ERASED)),
        &audio,
    );
    fixture.put(&format!("{staged}/{}/audio.m4a", segment_rel(KEPT)), &kept);
    fixture.put(&format!("{extracted}/audio.m4a"), &audio);
    // The transcript as it was then, which no other backup holds.
    fixture.put(
        &format!("{extracted}/audio.jsonl"),
        "{\"text\":\"earlier made-up words\"}\n",
    );
    fixture.put(&format!("{work}/runs/0a1b/decision-log.jsonl"), "{}\n");
    let older = fixture.older_backup();
    let mut erased = fixture.pieces(&older, &extracted);
    erased.extend(fixture.pieces(&older, &segment_rel(ERASED)));
    // A new backup leaves both out, and keeps the run's own record.
    let new = fixture.backup();
    let listed = fixture.restic(&["ls", &new]);
    assert!(!listed.contains("staged-publish") && !listed.contains("extract-0a1b"));
    assert!(listed.contains("runs/0a1b/decision-log.jsonl"));
    // This version clears both from the journal.
    fs::remove_dir_all(fixture.journal.join(format!("{work}/extract-0a1b"))).unwrap();
    fs::remove_dir_all(fixture.journal.join(&staged)).unwrap();

    let report = fixture.erase_with_backups(ERASED);
    assert_eq!(
        (report.state.as_str(), report.removed),
        ("done", 1),
        "{report:?}"
    );
    assert_eq!(
        fixture.stored_copies(&erased),
        0,
        "an earlier transcript included"
    );
    let older = fixture.now(&older).unwrap();
    assert!(
        fixture
            .restic(&["ls", &older])
            .contains(&format!("{staged}/{}/audio.m4a", segment_rel(KEPT))),
        "what the merge copied of a kept recording stays in the older backup"
    );
    fixture.restic(&["check", "--read-data", "-q"]);
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn an_erase_says_an_older_backup_holds_an_uploaded_zip() {
    // The upload, and the copy the page makes to preview one.
    for file in ["Made-up.ZIP", "preview-a1b2c3/export.zip"] {
        let mut fixture = Fixture::new();
        // Letters a search pattern reads as its own.
        let odd = fixture.tmp.path().join("My [old] journal*");
        fs::rename(&fixture.journal, &odd).unwrap();
        fixture.journal = odd;
        let import = "20261103_120000";
        let zip = format!("imports/{import}/{file}");
        fixture.put(&zip, b"a made-up journal ZIP");
        fixture.put(
            &format!("imports/{import}/import.json"),
            json!({"source_hint": "journal_archive",
                   "file_path": fixture.journal.join(&zip),
                   "merge_log_path": fixture.journal.join("imports/archive-merge-work/runs/0a1b/decision-log.jsonl")})
            .to_string(),
        );
        fixture.put(
            "imports/archive-merge-work/runs/0a1b/decision-log.jsonl",
            format!(
                "{{\"detail\":{{\"destination\":\"{}\"}}}}\n",
                segment_rel(ERASED)
            ),
        );
        fixture.older_backup();
        fs::remove_file(fixture.journal.join(&zip)).unwrap();
        fixture.backup();
        let report = fixture.erase_with_backups(ERASED);
        assert_eq!(
            (report.partly, report.removed),
            (1, 0),
            "{file}: {report:?}"
        );
        let report = fixture.erase_with_backups(KEPT);
        assert_eq!(
            (report.partly, report.removed),
            (0, 1),
            "{file}: {report:?}"
        );
    }
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn an_erase_reaches_archives_an_interrupted_offload_never_recorded() {
    let fixture = Fixture::new();
    let folder = fixture.tmp.path().join("prepared");
    fs::create_dir_all(&folder).unwrap();
    for (key, name) in [(ERASED, "audio.m4a"), (KEPT, "other.m4a")] {
        let segment = segment_rel(key);
        fs::copy(
            fixture.journal.join(&segment).join("audio.m4a"),
            folder.join(name),
        )
        .unwrap();
        // The same small file in both, as recordings with no known voice have.
        fixture.put(
            &format!("{segment}/talents/speaker_labels.json"),
            "{\"labels\":[]}",
        );
    }
    // The record of something else, so rewritten archives are followed.
    fixture.put(
        "health/offload/20261009.jsonl",
        format!("{{\"snapshot_id\":\"{}\"}}\n", "7".repeat(64)),
    );
    let regular = fixture.backup();
    let both = fixture.unrecorded_archive(&folder, &["audio.m4a", "other.m4a"]);
    let alone = fixture.unrecorded_archive(&folder, &["audio.m4a"]);
    let erased = fixture.pieces(&regular, &segment_rel(ERASED));
    let kept = fixture.pieces(&regular, &segment_rel(KEPT));

    let report = fixture.erase_with_backups(ERASED);
    assert_eq!(
        (
            report.state.as_str(),
            report.removed,
            report.shared,
            report.partly
        ),
        ("done", 0, 1, 0),
        "only the small file stays: {report:?}"
    );
    assert_eq!(fixture.stored_copies(&erased), 0);
    assert_eq!(fixture.now(&alone), None, "nothing else was in it");
    let rewritten = fixture.now(&both).expect("the archive stays");
    assert_ne!(rewritten, both);
    assert_eq!(
        fixture.restic(&["dump", &rewritten, "/proc/self/fd/9/other.m4a"]),
        fs::read_to_string(folder.join("other.m4a")).unwrap()
    );
    fixture.restic(&["check", "--read-data", "-q"]);

    // Rewritten once already, it is still an archive nothing names.
    let report = fixture.erase_with_backups(KEPT);
    assert_eq!(
        (report.removed, report.shared, report.partly),
        (1, 0, 0),
        "{report:?}"
    );
    assert_eq!(fixture.now(&both), None);
    assert_eq!(fixture.stored_copies(&kept), 0);
    fixture.restic(&["check", "--read-data", "-q"]);
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn an_erase_leaves_an_archive_that_may_be_an_only_copy() {
    // A record inside a backup names it: this journal was restored from an
    // older backup, or another computer offloaded it.
    let fixture = Fixture::new();
    let segment = fixture.journal.join(segment_rel(ERASED));
    let archive = fixture.unrecorded_archive(&segment, &["audio.m4a"]);
    let record = format!("health/offload/{DAY}.jsonl");
    fixture.put(&record, format!("{{\"snapshot_id\":\"{archive}\"}}\n"));
    fixture.backup();
    fs::remove_file(fixture.journal.join(&record)).unwrap();
    let audio = fs::read(segment.join("audio.m4a")).unwrap();
    let report = fixture.erase_with_backups(ERASED);
    assert_eq!(
        (report.partly, report.removed, report.shared),
        (1, 0, 0),
        "{report:?}"
    );
    assert_eq!(
        fixture
            .restic(&["dump", &archive, "/proc/self/fd/9/audio.m4a"])
            .as_bytes(),
        audio
    );

    // Another computer made it. The only backup with that computer's record of
    // it is long pruned.
    let fixture = Fixture::new();
    let segment = fixture.journal.join(segment_rel(ERASED));
    fixture.backup();
    let archive = fixture.archive(
        &[
            "--tag",
            "spb-offload-archive",
            "--time",
            "2026-11-02 10:00:00",
            "--host",
            "another-computer",
        ],
        &segment,
        &["/proc/self/fd/9/audio.m4a"],
    );
    let report = fixture.erase_with_backups(ERASED);
    assert_eq!(
        (report.partly, report.removed, report.shared),
        (1, 0, 0),
        "{report:?}"
    );
    assert_eq!(fixture.now(&archive).as_deref(), Some(archive.as_str()));

    // A kept recording is the same, byte for byte.
    let fixture = Fixture::new();
    let segment = fixture.journal.join(segment_rel(ERASED));
    fs::copy(
        segment.join("audio.m4a"),
        fixture.journal.join(segment_rel(KEPT)).join("audio.m4a"),
    )
    .unwrap();
    let archive = fixture.unrecorded_archive(&segment, &["audio.m4a"]);
    fixture.backup();
    let report = fixture.erase_with_backups(ERASED);
    assert_eq!(
        (report.partly, report.removed, report.shared),
        (1, 0, 0),
        "{report:?}"
    );
    assert_eq!(fixture.now(&archive).as_deref(), Some(archive.as_str()));

    // The same without the archive: what stays is only what was kept.
    let fixture = Fixture::new();
    let segment = fixture.journal.join(segment_rel(ERASED));
    fs::copy(
        segment.join("audio.m4a"),
        fixture.journal.join(segment_rel(KEPT)).join("audio.m4a"),
    )
    .unwrap();
    fixture.backup();
    let report = fixture.erase_with_backups(ERASED);
    assert_eq!(
        (report.partly, report.removed, report.shared),
        (0, 0, 1),
        "{report:?}"
    );
}

#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn an_original_leaves_an_upload_it_shared_and_the_other_stays_whole() {
    const OTHER: &str = "screen.mov";
    // Whether the erased original had been brought back from the upload. Without
    // that the record doesn't show the upload is of it, so all of it stays.
    for came_back in [true, false] {
        let fixture = Fixture::new();
        let segment = segment_rel(ERASED);
        let other = "synthetic screen ".repeat(4000);
        fixture.put(&format!("{segment}/{OTHER}"), &other);
        let folder = fixture.journal.join(&segment);
        let upload = fixture.unrecorded_archive(&folder, &["audio.m4a", OTHER]);
        let config: Value =
            serde_json::from_str(&fixture.restic(&["cat", "config", "--json"])).unwrap();
        let repository = config["id"].as_str().unwrap().to_owned();
        let journal_id = JournalRoot::open(&fixture.journal)
            .unwrap()
            .identity()
            .observation_id();
        let files: Vec<Value> = ["audio.m4a", OTHER]
            .iter()
            .map(|name| {
                let mut bytes = fs::File::open(folder.join(name)).unwrap();
                let digest = solstone_core_journal_io::media::digest_reader(&mut bytes).unwrap();
                json!({"witness_id": format!("witness-{name}"), "name": name, "bytes": digest.size,
                       "sha256": digest.sha256, "archive_path": format!("/proc/self/fd/9/{name}"),
                       "processing": {"record": null, "has_analysis_row": true}})
            })
            .collect();
        let uploaded = "2026-11-02T10:00:00Z".parse::<Timestamp>().unwrap();
        let mut ledger = json!({
            "event_kind": "offload_archive_v2", "schema_version": 2, "time": uploaded.as_second(),
            "day": DAY, "stream": STREAM, "segment": ERASED, "segment_dir": ERASED,
            "layout": "named", "journal_id": journal_id, "manifest_id": "manifest",
            "repository_id": repository, "snapshot_id": upload, "files": files,
        })
        .to_string();
        if came_back {
            let back = json!({
                "event_kind": "offload_restore_v2", "schema_version": 2,
                "time": uploaded.as_second() + 60, "day": DAY, "stream": STREAM,
                "segment": ERASED, "operation_id": "back",
                "files": [{"witness_id": "witness-audio.m4a", "name": "audio.m4a",
                           "disposition": "published"}],
            });
            ledger.push_str(&format!("\n{back}"));
        }
        fixture.put(&format!("health/offload/{DAY}.jsonl"), ledger + "\n");
        fs::remove_file(folder.join(OTHER)).unwrap();
        let regular = fixture.backup();
        let kept = fixture.pieces(&regular, &segment_rel(KEPT));

        let item = solstone_core_retention::original_trash::trash_originals(
            &fixture.journal,
            &solstone_core_retention::receipt::Target {
                day: DAY.into(),
                stream: STREAM.into(),
                dir: ERASED.into(),
            },
            vec!["audio.m4a".into()],
            Action::OriginalsRelease,
            web(),
            &|| Ok(()),
        )
        .unwrap();
        erase(&fixture.journal, &item.id, true);
        let removes = BucketSays { versioning: "" };
        let services = fixture.services_with(&removes);
        let report = solstone_core_offload::backup_erase::run(&fixture.journal, &services);
        let wanted = if came_back { (1, 0) } else { (0, 1) };
        assert_eq!((report.removed, report.partly), wanted, "{report:?}");

        let now = fixture.now(&upload).expect("the other one is in it");
        assert_eq!(now != upload, came_back);
        assert_eq!(
            solstone_core_offload::ledger::current_archive_id(&fixture.journal, &upload),
            now
        );
        let listed = fixture.restic(&["ls", &now]);
        // Its first line names every path the upload was made of, whatever is left.
        let held = |name: &str| {
            let path = format!("/proc/self/fd/9/{name}");
            listed.lines().any(|line| line == path)
        };
        assert_eq!(
            (held("audio.m4a"), held(OTHER)),
            (!came_back, true),
            "{listed}"
        );
        assert!(!fixture.listed_anywhere(&format!("{segment}/audio.m4a")));
        assert!(fixture.stored_copies(&kept) > 0);
        fixture.restic(&["check", "--read-data", "-q"]);

        assert_eq!(
            fixture.restic(&["dump", &now, &format!("/proc/self/fd/9/{OTHER}")]),
            other
        );
    }
}

/// Set in the run of this program that [`in_a_package`] starts.
const PACKAGED: &str = "SOLSTONE_NATIVE_PACKAGED";

/// Whether this is already the run from inside a package. Otherwise `test` is
/// run that way here, as an installed journal is: it reads what was uploaded
/// only with the restic that is listed beside it.
fn in_a_package(test: &str) -> bool {
    use solstone_core_installed_payload::{
        COMPILED_VERSION, INSTALLED_PAYLOAD_MANIFEST, PRODUCT, compiled_target,
        render_installed_payload,
    };
    if std::env::var_os(PACKAGED).is_some() {
        return true;
    }
    let restic = required("SOLSTONE_NATIVE_RESTIC");
    let package = native_tempdir("backup-erase-package-");
    let root = package.path().canonicalize().unwrap();
    let tools = root.join("lib/solstone-restic");
    fs::create_dir_all(&tools).unwrap();
    for tool in ["restic", "restic-erase"] {
        fs::copy(restic.with_file_name(tool), tools.join(tool)).unwrap();
    }
    let manifest = render_installed_payload(
        &root,
        PRODUCT,
        COMPILED_VERSION,
        compiled_target(),
        "fixture",
    )
    .unwrap();
    let listed = root.join(INSTALLED_PAYLOAD_MANIFEST);
    fs::create_dir_all(listed.parent().unwrap()).unwrap();
    fs::write(listed, manifest).unwrap();
    fs::create_dir(root.join("bin")).unwrap();
    let program = root.join("bin/backup-erase-native");
    fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
    let run = Command::new(program)
        .args(["--ignored", "--exact", test, "--nocapture"])
        .env(PACKAGED, "1")
        .env("SOLSTONE_NATIVE_RESTIC", tools.join("restic"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success() && said.contains("1 passed"),
        "{said}\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    false
}

impl Fixture {
    fn root(&self) -> Arc<JournalRoot> {
        Arc::new(JournalRoot::open(&self.journal).unwrap())
    }

    /// What every transfer of an original starts from.
    fn prepared(&self) -> OwnedPreparedArchiveOperation {
        let clock = Arc::new(WallClock);
        let budget = ArchiveBudget::new(clock.as_ref()).unwrap();
        OwnedPreparedArchiveOperation::prepare(self.root(), budget, clock)
            .unwrap_or_else(|failure| panic!("preparation: {:?}", failure.reason()))
    }

    fn read(&self) -> (OwnedReadOperation, DirectReadFinishOwner) {
        let config: Value =
            serde_json::from_str(&self.restic(&["cat", "config", "--json"])).unwrap();
        admit_prepared_archive_owned_read_installed(
            self.prepared(),
            config["id"].as_str().unwrap().to_owned(),
            self.restic.as_path(),
            "backup-erase-fixture",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts()
    }

    /// Upload the originals that can go, and offer to remove them. The offers.
    fn offer(&self) -> Vec<Mark> {
        let prepared = self.prepared();
        let now = solstone_core_time::at_offset(Timestamp::now(), Offset::UTC);
        let inputs = prepare_owned_offload_plan(&prepared, now)
            .unwrap_or_else(|failure| panic!("plan: {:?}", failure.reason()));
        let (admitted, outside) = admit_prepared_archive_owned_creator_installed(
            prepared,
            self.restic.as_path(),
            None::<&Path>,
            "backup-erase-fixture",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts();
        let plan = create_owned_planned_offload_offers(admitted, inputs);
        assert!(plan.reason().is_none(), "{:?}", plan.reason());
        match plan.finish() {
            OwnedOffloadPlanFinish::Settled(settled) => {
                drop(outside.finish_owned(settled.into_parts().0));
            }
            OwnedOffloadPlanFinish::Held(held) => panic!("{:?}", held.finish_refusal()),
        }
        let register = solstone_core_retention::marks::load(&self.journal).unwrap();
        register.marks.into_values().collect()
    }

    /// The uploads the storage has now.
    fn uploads(&self) -> Vec<String> {
        let held = self.snapshots();
        held.iter()
            .filter(|held| {
                let tags = held["tags"].as_array().into_iter().flatten();
                tags.into_iter().any(|tag| *tag == "spb-offload-archive")
            })
            .map(|held| held["id"].as_str().unwrap().to_owned())
            .collect()
    }

    /// The files a stock restic lists in `upload`, without what it was made of.
    fn files_in(&self, upload: &str) -> Vec<String> {
        self.restic(&["ls", "--json", upload])
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|node| node["type"] == "file")
            .map(|node| node["name"].as_str().unwrap().to_owned())
            .collect()
    }
}

/// One upload holds two originals. The owner deletes one before they answer its
/// offer, and erases it from the backups too: the upload is made anew without
/// it. The other one is still offered from there. The owner approves that, which
/// leaves its only copy in the backup, and brings it back. Every step is the
/// journal's own, with its own restic.
#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn the_other_original_of_an_upload_is_approved_and_brought_back() {
    if !in_a_package("the_other_original_of_an_upload_is_approved_and_brought_back") {
        return;
    }
    const SHARED: &str = "100000_300";
    let [erased, other] = ["first.webm", "second.webm"];
    let screen = |name: &str| format!("synthetic screen in {name} ").repeat(4000);
    let fixture = Fixture::new();
    let segment = segment_rel(SHARED);
    for name in [erased, other] {
        fixture.put(&format!("{segment}/{name}"), screen(name));
        let looked_at = json!({"_solstone_processing": {
            "schema": "solstone.processing.v1", "state": "empty", "handler": "describe",
            "reason_code": "no_decodable_frames", "attempted_at": "2026-11-01T17:00:00Z",
            "input_size": screen(name).len(),
        }});
        let beside = Path::new(name).with_extension("jsonl");
        let beside = format!("{segment}/{}", beside.display());
        fixture.put(&beside, format!("{looked_at}\n"));
    }
    // Where an approval notes what it removed. A running journal has it.
    fs::create_dir_all(fixture.journal.join(format!("chronicle/{DAY}/health"))).unwrap();
    fixture.backup();
    let now = json!(Timestamp::now().as_second());
    record_verification_result(
        &fixture.journal,
        "ok",
        now,
        Value::Null,
        json!("1/52"),
        None,
    )
    .unwrap();
    let small = json!({"enabled": true, "budget_bytes": 1, "floor_bytes": 1});
    set_offload(&fixture.journal, small.as_object().unwrap()).unwrap();

    let [offer] = &fixture.offer()[..] else {
        panic!("one offer of both")
    };
    assert_eq!(offer.proposal.names, [erased, other]);
    let [first] = &fixture.uploads()[..] else {
        panic!("one upload of both")
    };
    assert_eq!(fixture.files_in(first), [erased, other]);

    let item = solstone_core_retention::original_trash::trash_originals(
        &fixture.journal,
        &solstone_core_retention::receipt::Target {
            day: DAY.into(),
            stream: STREAM.into(),
            dir: SHARED.into(),
        },
        vec![erased.into()],
        Action::OriginalsRelease,
        web(),
        &|| Ok(()),
    )
    .unwrap();
    erase(&fixture.journal, &item.id, true);
    let removes = BucketSays { versioning: "" };
    let services = fixture.services_with(&removes);
    let report = solstone_core_offload::backup_erase::run(&fixture.journal, &services);
    assert_eq!((report.removed, report.partly), (1, 0), "{report:?}");
    let [anew] = &fixture.uploads()[..] else {
        panic!("one upload, made anew")
    };
    assert_ne!(anew, first);
    assert_eq!(fixture.files_in(anew), [other]);
    assert!(!fixture.listed_anywhere(&format!("{segment}/{erased}")));

    // The one that is left needs no other upload.
    let [offer] = &fixture.offer()[..] else {
        panic!("one offer of what is left")
    };
    assert_eq!(offer.proposal.names, [other]);
    assert_eq!(fixture.uploads(), std::slice::from_ref(anew));

    let (read, outside) = fixture.read();
    let root = Arc::clone(read.journal_root());
    let context = read_review_context(&root, std::slice::from_ref(&offer.id)).unwrap();
    let checked = check_review_context(root, &context).unwrap();
    let at = solstone_core_time::at_offset(Timestamp::now(), Offset::UTC);
    let run = remove_reviewed_with_owned_archive(checked, read, at.date(), at.timestamp());
    assert!(run.refusal().is_none(), "{:?}", run.refusal());
    match run.finish() {
        OwnedReviewedArchiveFinish::Settled(settled) => {
            drop(outside.finish_owned(settled.into_parts().0));
        }
        OwnedReviewedArchiveFinish::Held(held) => panic!("{:?}", held.outcome()),
    }
    let folder = fixture.journal.join(&segment);
    assert!(!folder.join(other).exists());

    let (read, outside) = fixture.read();
    let now = u64::try_from(Timestamp::now().as_second()).unwrap();
    let outcome = solstone_core_offload::restore::owned::restore_owned_all(read, now);
    assert_eq!(outcome.report().files_restored, 1, "{:?}", outcome.report());
    match outcome.settle_direct() {
        Ok((read, _report)) => drop(outside.finish_owned(read)),
        Err(_held) => panic!("the bring-back didn't settle"),
    }
    let back = fs::read_to_string(folder.join(other)).unwrap();
    assert_eq!(back, screen(other));
    assert!(!folder.join(erased).exists());
    fixture.restic(&["check", "--read-data", "-q"]);
}

/// An original waits in the trash with a record that can't be read, and its
/// recording is erased with its backups. What the backups have of the original
/// inside its own item stays, by stock restic too; what they had of it in the
/// recording's folder goes. An item that isn't in the trash any more keeps
/// nothing.
#[test]
#[ignore = "requires native restic, its erase helper and rclone; see the module doc"]
fn an_unread_original_in_the_trash_stays_in_the_backups_when_its_recording_goes() {
    for still_there in [true, false] {
        let fixture = Fixture::new();
        fixture.backup();
        let original = solstone_core_retention::original_trash::trash_originals(
            &fixture.journal,
            &solstone_core_retention::receipt::Target {
                day: DAY.into(),
                stream: STREAM.into(),
                dir: ERASED.into(),
            },
            vec!["audio.m4a".into()],
            Action::OriginalsRelease,
            web(),
            &|| Ok(()),
        )
        .unwrap()
        .id;
        let folder = format!(".trash/{original}");
        let copy = format!("{folder}/files/{}/audio.m4a", segment_rel(ERASED));
        let saved = fixture.backup();
        let held = Path::new(&copy).parent().unwrap().to_str().unwrap();
        let pieces = fixture.pieces(&saved, held);
        assert!(!pieces.is_empty());

        let recording = delete(&fixture.journal, ERASED);
        fs::write(fixture.journal.join(&folder).join("item.json"), "{ cut").unwrap();
        if !still_there {
            fs::remove_dir_all(fixture.journal.join(&folder)).unwrap();
        }
        erase(&fixture.journal, &recording, true);
        let removes = BucketSays { versioning: "" };
        let services = fixture.services_with(&removes);
        let report = solstone_core_offload::backup_erase::run(&fixture.journal, &services);
        let wanted = if still_there { (0, 1) } else { (1, 0) };
        assert_eq!((report.removed, report.partly), wanted, "{report:?}");
        assert_eq!(
            solstone_core_trash::backup_erase::pending(&fixture.journal),
            (vec![], vec![]),
            "nothing waits for the item"
        );

        assert_eq!(fixture.listed_anywhere(&copy), still_there);
        assert_eq!(fixture.stored_copies(&pieces) > 0, still_there);
        assert!(!fixture.listed_anywhere(&format!("{}/audio.jsonl", segment_rel(ERASED))));
        assert!(!fixture.listed_anywhere(&format!("{}/audio.m4a", segment_rel(ERASED))));
        assert!(fixture.listed_anywhere(&format!("{}/audio.m4a", segment_rel(KEPT))));
    }
}
