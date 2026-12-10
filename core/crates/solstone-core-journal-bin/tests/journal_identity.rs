// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use std::env;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread::{self, sleep};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use sha2::{Digest, Sha256};

const LOCAL_OPS_JSON: &str = include_str!("../../../fixtures/journal-cli/local-ops-v1.json");
const LOCAL_OPS_SHA256: &str = "107021e204451838845312975ac3c11ec346f87bde4cb9d4b8fc2f0d8ca93889";
const CLI_BOUNDARY_JSON: &str = include_str!("../../../fixtures/native-sol/cli-boundary-v1.json");

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be available")
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "solstone-core-{name}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temporary test directory");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_solstone-core-journal")
}

fn local_ops_fixture() -> Value {
    serde_json::from_str(LOCAL_OPS_JSON).expect("parse journal local operations fixture")
}

fn local_op_paths(fixture: &Value) -> Vec<String> {
    fixture["commands"]
        .as_array()
        .expect("commands must be an array")
        .iter()
        .map(|command| {
            command["path"]
                .as_array()
                .expect("command path must be an array")
                .iter()
                .map(|token| token.as_str().expect("path token must be a string"))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

fn output_with_retry(args: &[String], path: Option<&Path>) -> Output {
    for _ in 0..100 {
        let mut command = Command::new(bin());
        command.args(args);
        if let Some(path) = path {
            command.env("PATH", path);
        }
        match command.output() {
            Ok(output) => return output,
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("solstone-core should execute: {error:?}"),
        }
    }
    panic!("solstone-core stayed busy after retries")
}

fn run_journal(args: &[&str], path: Option<&Path>) -> Output {
    let full = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
    output_with_retry(&full, path)
}

fn run_journal_with_journal(args: &[&str], path: Option<&Path>, journal: &Path) -> Output {
    let full = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
    for _ in 0..100 {
        let mut command = Command::new(bin());
        command.args(&full).env("SOLSTONE_JOURNAL", journal);
        if let Some(path) = path {
            command.env("PATH", path);
        }
        match command.output() {
            Ok(output) => return output,
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("solstone-core should execute: {error:?}"),
        }
    }
    panic!("solstone-core stayed busy after retries")
}

fn seed_journal(root: &Path) {
    for directory in ["chronicle", "entities", "facets", "imports"] {
        fs::create_dir_all(root.join(directory)).expect("seed journal directory");
    }
}

fn seed_name_variant_orphans(root: &Path, order: &[&str], reverse_mtimes: bool) {
    seed_journal(root);
    for (index, slug) in order.iter().enumerate() {
        let facet = root.join("facets").join(slug);
        fs::create_dir_all(facet.join("news")).expect("seed variant orphan");
        match *slug {
            "field-notes" => {
                fs::write(facet.join("news/destination.md"), b"destination\n")
                    .expect("write destination content");
            }
            "field.notes" => {
                fs::write(facet.join("news/collision.md"), b"from-dot\n")
                    .expect("write dot content");
            }
            "field_notes" => {
                fs::write(facet.join("news/collision.md"), b"from-underscore\n")
                    .expect("write underscore content");
            }
            _ => panic!("unknown variant slug: {slug}"),
        }
        let offset = if reverse_mtimes {
            order.len() - index
        } else {
            index
        };
        fs::File::open(&facet)
            .expect("open variant facet directory")
            .set_times(
                fs::FileTimes::new()
                    .set_modified(UNIX_EPOCH + Duration::from_secs(1_000 + offset as u64)),
            )
            .expect("set variant facet mtime");
    }
}

fn write_forbidden_shim(path: &Path, sentinel: &Path) {
    let script = format!(
        "#!/bin/sh\nprintf '%s %s\\n' \"$0\" \"$*\" >> '{}'\nexit 97\n",
        sentinel.display()
    );
    fs::write(path, script).expect("write forbidden interpreter shim");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .expect("make forbidden interpreter shim executable");
}

fn poison_path(temp: &TempDir) -> (PathBuf, PathBuf) {
    let shims = temp.path.join("shims");
    let sentinel = temp.path.join("sentinel.log");
    fs::create_dir(&shims).expect("create shim directory");
    for name in ["python", "python3", "pytest", "uv", "ruff"] {
        write_forbidden_shim(&shims.join(name), &sentinel);
    }
    let path = format!(
        "{}:{}",
        shims.display(),
        env::var("PATH").expect("PATH must be set")
    );
    (PathBuf::from(path), sentinel)
}

fn assert_sentinel_untouched(sentinel: &Path) {
    assert!(
        !sentinel.exists()
            || fs::read_to_string(sentinel)
                .expect("read sentinel")
                .is_empty(),
        "journal identity invoked a forbidden interpreter: {}",
        fs::read_to_string(sentinel).unwrap_or_default(),
    );
}

#[test]
fn journal_indexer_full_rescan_exit_names_failed_files_and_status_writes_nothing() {
    let temp = TempDir::new("journal-indexer-failed-exit");
    let journal = temp.path.join("journal");
    seed_journal(&journal);
    let note = journal.join("chronicle/20260809/default/120000_1/talents/native.md");
    fs::create_dir_all(note.parent().expect("note parent")).expect("create note directory");
    fs::write(&note, "# Native index\n\nneedle\n").expect("write note");
    // An observation whose relation note is an object fails edge extraction.
    let observations = journal.join("facets/work/entities/source/observations.jsonl");
    fs::create_dir_all(observations.parent().expect("parent")).expect("create facet directory");
    fs::write(
        &observations,
        r#"{"observed_at":1777556100000,"source_day":"20260430","relation":{"kind":"works-with","target_entity_id":"other","target_name":"Other","note":{"bad":true}}}
"#,
    )
    .expect("write observations");

    // The light rescan the nightly processing runs keeps exit 0 and says so.
    let light = run_journal_with_journal(&["indexer", "--rescan"], None, &journal);
    let light_stdout = String::from_utf8_lossy(&light.stdout);
    assert!(light.status.success(), "light rescan: {light_stdout}");
    assert!(light_stdout.contains(", failed 1"), "{light_stdout}");

    // The operator's full rescan exits nonzero when a file failed.
    let full = run_journal_with_journal(&["indexer", "--rescan-full"], None, &journal);
    assert_eq!(full.status.code(), Some(1));

    let index = journal.join("indexer/journal.sqlite");
    let before = fs::read(&index).expect("index bytes");
    let status = run_journal_with_journal(&["indexer", "status", "--json"], None, &journal);
    assert!(status.status.success());
    assert_eq!(fs::read(&index).expect("index bytes"), before);
    let value: serde_json::Value = serde_json::from_slice(&status.stdout).expect("status is JSON");
    assert_eq!(value["files"]["missing"], 0);
    assert_eq!(value["generation"]["generation"], 1);
    assert!(value["health"]["state"].is_string());
    assert!(
        value["last_scan"]["full"]
            .as_bool()
            .expect("last scan recorded")
    );
}

#[test]
fn journal_indexer_writes_real_index_with_interpreters_poisoned() {
    let temp = TempDir::new("journal-indexer-native-poison");
    let journal = temp.path.join("journal");
    seed_journal(&journal);
    let talent = journal.join("chronicle/20260809/default/120000_1/talents/native.md");
    fs::create_dir_all(talent.parent().expect("talent parent")).expect("create talent directory");
    fs::write(&talent, "# Native index\n\ninterpreter poison needle\n").expect("write index input");
    let (path, sentinel) = poison_path(&temp);

    let output = run_journal_with_journal(&["indexer", "--rescan-full"], Some(&path), &journal);

    assert!(
        output.status.success(),
        "native journal indexer failed: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_sentinel_untouched(&sentinel);
    let conn = rusqlite::Connection::open(journal.join("indexer/journal.sqlite"))
        .expect("open written index");
    let indexed: i64 = conn
        .query_row(
            "SELECT count(*) FROM chunks WHERE chunks MATCH 'interpreter' AND content LIKE '%poison needle%'",
            [],
            |row| row.get(0),
        )
        .expect("query written index");
    assert_eq!(indexed, 1, "native writer did not index the real file");

    let query = run_journal_with_journal(&["indexer", "-q", "interpreter"], Some(&path), &journal);
    assert!(
        query.status.success(),
        "native journal query failed: stdout={} stderr={}",
        String::from_utf8_lossy(&query.stdout),
        String::from_utf8_lossy(&query.stderr),
    );
    assert_sentinel_untouched(&sentinel);
    let stdout = String::from_utf8_lossy(&query.stdout);
    assert!(
        stdout.lines().any(|line| line == "Total: 1 chunk"),
        "unexpected query output: {stdout}"
    );
    assert!(
        stdout.contains("poison needle"),
        "query did not return indexed content: {stdout}"
    );
}

struct InstalledLayout {
    binary: PathBuf,
    bin: PathBuf,
}

fn installed_layout(temp: &TempDir) -> InstalledLayout {
    let prefix = temp.path.join("prefix");
    let bin_dir = prefix.join("bin");
    fs::create_dir_all(&bin_dir).expect("create installed binary directory");
    let binary = bin_dir.join("solstone-core-journal");
    fs::copy(bin(), &binary).expect("copy solstone-core-journal binary");
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o755))
        .expect("make copied binary executable");
    InstalledLayout {
        binary,
        bin: bin_dir,
    }
}

fn installed_output(layout: &InstalledLayout, args: &[&str]) -> Output {
    for _ in 0..100 {
        let mut command = Command::new(&layout.binary);
        command.args(args);
        match command.output() {
            Ok(output) => return output,
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("installed solstone-core should execute: {error:?}"),
        }
    }
    panic!("installed solstone-core stayed busy after retries")
}

#[test]
fn journal_binary_cannot_switch_to_the_sol_identity() {
    let journal = run_journal(&["--version"], None);

    assert_eq!(journal.status.code(), Some(0));
    let journal_stdout = String::from_utf8(journal.stdout).expect("journal stdout should be utf-8");
    assert!(journal_stdout.starts_with("journal (solstone) "));

    let sol_marker = output_with_retry(
        &["__solstone_identity=sol".to_owned(), "--version".to_owned()],
        None,
    );
    assert_eq!(sol_marker.status.code(), Some(64));
    assert_eq!(sol_marker.stdout, b"");
    assert_eq!(
        String::from_utf8(sol_marker.stderr).expect("stderr should be utf-8"),
        solstone_core_journal_cli::JOURNAL_USAGE
    );
}

#[test]
fn lock_reset_clears_only_the_selected_journal_without_a_running_service() {
    let temp = TempDir::new("dashboard-lock-reset");
    let (path, sentinel) = poison_path(&temp);
    let config = temp.path.join("config/journal.json");
    fs::create_dir(config.parent().unwrap()).unwrap();
    let record = br#"{"dashboard_lock":{"damaged":true},"kept":"owner setting"}"#;
    fs::write(&config, record).unwrap();
    let invoke = |args: &[&str]| run_journal_with_journal(args, Some(&path), &temp.path);
    assert_eq!(
        invoke(&["lock", "reset", "--force"]).status.code(),
        Some(64)
    );
    assert_eq!(fs::read(&config).unwrap(), record);
    for _ in 0..2 {
        assert!(invoke(&["lock", "reset"]).status.success());
        let value: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
        assert_eq!(value, serde_json::json!({"kept": "owner setting"}));
    }
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_identity_runs_every_local_leaf_natively_without_spawning() {
    let temp = TempDir::new("journal-known-tokens");
    let (path, sentinel) = poison_path(&temp);
    let fixture = local_ops_fixture();
    let local_paths = local_op_paths(&fixture);

    for token in [
        "lock reset",
        "archive export",
        "archive merge",
        "facet doctor",
        "facet merge",
    ] {
        assert!(
            local_paths.iter().any(|path| path == token),
            "local path must remain in the frozen local-operation census: {token}"
        );
        let parts = token.split_once(' ').expect("unavailable path has a group");
        let output = run_journal(&[parts.0, parts.1, "--help"], Some(&path));
        assert_eq!(output.status.code(), Some(0), "{token}");
        assert!(
            String::from_utf8(output.stdout)
                .expect("stdout should be utf-8")
                .starts_with("Usage: solstone journal "),
            "{token}"
        );
        assert_eq!(output.stderr, b"", "{token}");
    }
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_identity_executes_all_local_authorities_in_the_real_binary() {
    let temp = TempDir::new("journal-local-authorities");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal");
    seed_journal(&journal);

    let inside_exported_tree = journal.join("chronicle/archive.zip");
    let rejected_export = run_journal_with_journal(
        &[
            "archive",
            "export",
            "--out",
            inside_exported_tree.to_str().unwrap(),
        ],
        Some(&path),
        &journal,
    );
    assert_eq!(rejected_export.status.code(), Some(65));
    assert!(!inside_exported_tree.exists());

    let export = temp.path.join("journal.zip");
    let export_output = run_journal_with_journal(
        &["archive", "export", "--out", export.to_str().unwrap()],
        Some(&path),
        &journal,
    );
    assert_eq!(export_output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(export_output.stdout).expect("export stdout"),
        format!("{}\n", export.display())
    );
    assert_eq!(export_output.stderr, b"");
    assert_eq!(&fs::read(&export).expect("read archive")[..2], b"PK");

    let source = temp.path.join("source");
    seed_journal(&source);
    fs::create_dir_all(source.join("chronicle/20260807/120000_60")).expect("seed merge day");
    fs::write(source.join("chronicle/20260807/120000_60/value"), b"day\n")
        .expect("seed merge item");
    let source_zip = temp.path.join("source.zip");
    let export_source = run_journal_with_journal(
        &["archive", "export", "--out", source_zip.to_str().unwrap()],
        Some(&path),
        &source,
    );
    assert_eq!(export_source.status.code(), Some(0));
    let dry_run = run_journal_with_journal(
        &[
            "archive",
            "merge",
            source_zip.to_str().unwrap(),
            "--dry-run",
            "--json",
        ],
        Some(&path),
        &journal,
    );
    assert_eq!(dry_run.status.code(), Some(0));
    let dry_run_json: Value = serde_json::from_slice(&dry_run.stdout).expect("dry-run JSON");
    assert_eq!(dry_run_json["ok"], true);
    assert_eq!(dry_run_json["dry_run"], true);
    assert_eq!(dry_run_json["index_rebuild"], "not-requested");
    assert!(!journal.with_extension("merge").exists());

    let orphan = journal.join("facets/field-notes");
    fs::create_dir_all(orphan.join("news")).expect("seed orphan facet");
    fs::write(orphan.join("news/20260807.md"), b"existing\n").expect("seed orphan content");
    let doctor = run_journal_with_journal(&["facet", "doctor"], Some(&path), &journal);
    assert_eq!(doctor.status.code(), Some(0));
    assert_eq!(
        doctor.stdout,
        b"Orphan facets:\n- field-notes\n1 orphan facet found. Run with --adopt to register it.\n"
    );
    assert!(!orphan.join("facet.json").exists());

    let merge_requires_adopt =
        run_journal_with_journal(&["facet", "doctor", "--merge"], Some(&path), &journal);
    assert_eq!(merge_requires_adopt.status.code(), Some(64));
    assert_eq!(merge_requires_adopt.stdout, b"");
    assert_eq!(
        merge_requires_adopt.stderr,
        b"solstone journal facet doctor: --merge requires --adopt\n"
    );

    // --fix repairs; it never registers a folder as a facet.
    let fix = run_journal_with_journal(&["facet", "doctor", "--fix"], Some(&path), &journal);
    assert_eq!(fix.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&fix.stdout).contains("Run with --adopt to register it."),
        "{}",
        String::from_utf8_lossy(&fix.stdout)
    );
    assert!(!orphan.join("facet.json").exists());

    for (slug, title, id) in [
        ("source", "Source", "11111111-1111-4111-8111-111111111111"),
        (
            "dest",
            "Destination",
            "22222222-2222-4222-8222-222222222222",
        ),
    ] {
        let facet = journal.join("facets").join(slug);
        fs::create_dir_all(facet.join("news")).expect("seed merge facet");
        fs::write(
            facet.join("facet.json"),
            format!("{{\"id\":\"{id}\",\"title\":\"{title}\"}}\n"),
        )
        .expect("write facet declaration");
    }
    fs::write(
        journal.join("facets/source/news/20260807.md"),
        b"source-only\n",
    )
    .expect("seed source facet content");
    fs::create_dir_all(journal.join("config")).expect("seed journal config directory");
    fs::write(
        journal.join("config/convey.json"),
        b"{\"facets\":{\"selected\":\"source\",\"order\":[\"dest\",\"source\"]}}\n",
    )
    .expect("seed convey config");
    let merge = run_journal_with_journal(
        &[
            "facet",
            "merge",
            "source",
            "--into",
            "dest",
            "--consent",
            "--yes",
        ],
        Some(&path),
        &journal,
    );
    assert_eq!(
        merge.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&merge.stderr)
    );
    assert_eq!(
        merge.stdout,
        b"Merged 'source' into 'dest'. Index rebuild completed.\n"
    );
    assert!(!journal.join("facets/source").exists());
    let retired: Value = serde_json::from_slice(
        &fs::read(journal.join("facets/retired.json")).expect("source name retired"),
    )
    .expect("retired record");
    assert_eq!(
        retired["names"]["source"]["successor"],
        "22222222-2222-4222-8222-222222222222"
    );
    assert_eq!(
        fs::read(journal.join("facets/dest/news/20260807.md")).unwrap(),
        b"source-only\n"
    );
    assert_eq!(
        fs::read(journal.join("config/convey.json")).unwrap(),
        b"{\"facets\":{\"selected\":\"source\",\"order\":[\"dest\",\"source\"]}}\n"
    );
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_facet_doctor_adopt_registers_lone_folders_and_leaves_variants_and_twins() {
    let temp = TempDir::new("journal-facet-doctor-adopt");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal");
    seed_name_variant_orphans(
        &journal,
        &["field_notes", "field.notes", "field-notes"],
        true,
    );
    let solo = journal.join("facets/solo");
    fs::create_dir_all(solo.join("news")).expect("seed lone orphan");
    fs::write(solo.join("news/solo.md"), b"solo\n").expect("write lone orphan");
    let declared = journal.join("facets/bluesky");
    fs::create_dir_all(&declared).expect("seed declared facet");
    fs::write(
        declared.join("facet.json"),
        br#"{"id":"3c9d2e1f-5a6b-4c7d-8e9f-0a1b2c3d4e5f","title":"Bluesky"}"#,
    )
    .expect("declare facet");
    let twin = journal.join("facets/blue_sky");
    fs::create_dir_all(twin.join("news")).expect("seed twin");
    fs::write(twin.join("news/twin.md"), b"twin\n").expect("write twin");
    // Named like a facet whose declaration is damaged: left until it's repaired.
    let damaged = journal.join("facets/ledger");
    fs::create_dir_all(&damaged).expect("seed damaged facet");
    fs::write(damaged.join("facet.json"), b"{").expect("damaged declaration");
    let beside_damaged = journal.join("facets/led_ger");
    fs::create_dir_all(beside_damaged.join("news")).expect("seed folder beside damaged");
    fs::write(beside_damaged.join("news/l.md"), b"l\n").expect("write folder beside damaged");

    let output = run_journal_with_journal(&["facet", "doctor", "--adopt"], Some(&path), &journal);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).expect("stdout"),
        "Repaired orphan facets:\n- solo\n1 orphan facet repaired. search is catching up.\n\nName-variant groups:\n- field-notes, field.notes, field_notes -> field-notes\nThese were not registered. Run with --adopt --merge to collapse them into one.\n\nFolders named like a facet you have:\n- blue_sky -> bluesky\nThese are never registered beside it. Run with --adopt --merge to fold them into it; a merge is permanent, and a file both have keeps the facet's copy.\nTo see what one would bring first: solstone journal facet merge blue_sky --into bluesky --dry-run\n\nFolders left as they are:\n- led_ger: named like ledger, whose facet.json needs repair first\n"
    );
    assert_eq!(output.stderr, b"");
    assert!(solo.join("facet.json").is_file());
    for slug in [
        "field-notes",
        "field.notes",
        "field_notes",
        "blue_sky",
        "led_ger",
    ] {
        assert!(
            !journal
                .join("facets")
                .join(slug)
                .join("facet.json")
                .exists(),
            "{slug} stays unregistered"
        );
    }
    assert!(
        !journal.join("config/actions").exists(),
        "--adopt without --merge must not emit facet_merge audit records"
    );

    let merged = run_journal_with_journal(
        &["facet", "doctor", "--adopt", "--merge"],
        Some(&path),
        &journal,
    );
    assert_eq!(
        merged.status.code(),
        Some(0),
        "{}\n{}",
        String::from_utf8_lossy(&merged.stdout),
        String::from_utf8_lossy(&merged.stderr)
    );
    assert!(
        !twin.exists(),
        "the twin folds into the facet it is named like"
    );
    assert_eq!(
        fs::read(declared.join("news/twin.md")).expect("twin content kept"),
        b"twin\n"
    );
    assert!(declared.join("facet.json").is_file());
    assert!(!beside_damaged.join("facet.json").exists());

    // An orphan named like two declared facets is never registered.
    let unclear = temp.path.join("unclear");
    seed_journal(&unclear);
    for name in ["bluesky", "blue-sky"] {
        let facet = unclear.join("facets").join(name);
        fs::create_dir_all(&facet).expect("seed declared facet");
        fs::write(facet.join("facet.json"), br#"{"title":"Bluesky"}"#).expect("declare facet");
    }
    let orphan = unclear.join("facets/blue_sky");
    fs::create_dir_all(orphan.join("news")).expect("seed unclear orphan");
    fs::write(orphan.join("news/x.md"), b"x\n").expect("write unclear orphan");
    for flags in [&["--adopt"][..], &["--adopt", "--merge"][..]] {
        let output = run_journal_with_journal(
            &[&["facet", "doctor"][..], flags].concat(),
            Some(&path),
            &unclear,
        );
        assert_eq!(output.status.code(), Some(0));
        assert!(!orphan.join("facet.json").exists());
        assert!(orphan.join("news/x.md").exists());
    }
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_facet_doctor_never_registers_a_name_the_action_logs_show_was_retired() {
    let temp = TempDir::new("journal-facet-doctor-history-first");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal");
    seed_journal(&journal);
    let live = journal.join("facets/work-life");
    fs::create_dir_all(&live).expect("seed live facet");
    fs::write(
        live.join("facet.json"),
        br#"{"id":"7d1e2c3b-4a5f-4e6d-9c8b-0a1b2c3d4e5f","title":"Work life"}"#,
    )
    .expect("declare live facet");
    let leftover = journal.join("facets/work");
    fs::create_dir_all(leftover.join("news")).expect("seed leftover folder");
    fs::write(leftover.join("news/old.md"), b"old\n").expect("write leftover");
    fs::create_dir_all(journal.join("config/actions")).expect("seed action log");
    fs::write(
        journal.join("config/actions/20260101.jsonl"),
        br#"{"timestamp":"2026-01-01T00:00:01Z","action":"facet_rename","params":{"old_name":"work","new_name":"work-life"}}"#.as_slice(),
    )
    .expect("write action log");

    let adopt = run_journal_with_journal(&["facet", "doctor", "--adopt"], Some(&path), &journal);
    assert_eq!(adopt.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&adopt.stdout).into_owned();
    assert!(
        stdout.contains("run with --fix to record them: work"),
        "{stdout}"
    );
    assert!(!leftover.join("facet.json").exists());

    let both = run_journal_with_journal(
        &["facet", "doctor", "--fix", "--adopt"],
        Some(&path),
        &journal,
    );
    assert_eq!(both.status.code(), Some(0));
    assert!(
        !leftover.join("facet.json").exists(),
        "the retired name stays retired"
    );
    assert!(leftover.join("news/old.md").exists());
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_facet_doctor_merges_variants_deterministically_and_isolates_failures() {
    let temp = TempDir::new("journal-facet-doctor-merge");
    let (path, sentinel) = poison_path(&temp);
    let first = temp.path.join("first");
    let second = temp.path.join("second");
    seed_name_variant_orphans(
        &first,
        &["field-notes", "field.notes", "field_notes"],
        false,
    );
    seed_name_variant_orphans(
        &second,
        &["field_notes", "field.notes", "field-notes"],
        true,
    );

    let expected = b"Merged orphan facets:\n- field.notes -> field-notes\n- field_notes -> field-notes\n\nRegular-file collisions:\n- field_notes -> field-notes: news/collision.md (kept field.notes)\n\nAdopted orphan facets:\n- field-notes\n\n3 orphan facet(s) repaired. search is catching up.\n";
    let first_output = run_journal_with_journal(
        &["facet", "doctor", "--adopt", "--merge"],
        Some(&path),
        &first,
    );
    let second_output = run_journal_with_journal(
        &["facet", "doctor", "--merge", "--adopt"],
        Some(&path),
        &second,
    );
    for (journal, output) in [(&first, &first_output), (&second, &second_output)] {
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stdout, expected);
        assert_eq!(output.stderr, b"");
        assert!(journal.join("facets/field-notes/facet.json").exists());
        assert!(!journal.join("facets/field.notes").exists());
        assert!(!journal.join("facets/field_notes").exists());
        assert_eq!(
            fs::read(journal.join("facets/field-notes/news/collision.md"))
                .expect("read retained collision"),
            b"from-dot\n"
        );

        let action_records = fs::read_dir(journal.join("config/actions"))
            .expect("read action log directory")
            .flat_map(|entry| {
                fs::read_to_string(entry.expect("action log entry").path())
                    .expect("read action log")
                    .lines()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .map(|line| serde_json::from_str::<Value>(&line).expect("parse action log"))
            .filter(|record| record["action"] == "facet_merge")
            .collect::<Vec<_>>();
        assert_eq!(action_records.len(), 2);
        assert!(
            action_records
                .iter()
                .all(|record| record["params"]["consent"] == true)
        );
    }
    assert_eq!(first_output.stdout, second_output.stdout);

    let merge_failure = temp.path.join("merge-failure");
    seed_journal(&merge_failure);
    let destination = merge_failure.join("facets/bad-notes");
    fs::create_dir_all(destination.join("news")).expect("seed failed merge destination");
    fs::write(destination.join("news/collision"), b"destination\n")
        .expect("write failed merge destination");
    let source = merge_failure.join("facets/bad_notes");
    fs::create_dir_all(source.join("news/collision")).expect("seed failed merge source");
    fs::write(source.join("news/collision/source.md"), b"source\n")
        .expect("write failed merge source");
    let singleton = merge_failure.join("facets/solo");
    fs::create_dir_all(singleton.join("news")).expect("seed singleton orphan");
    fs::write(singleton.join("news/solo.md"), b"solo\n").expect("write singleton orphan");

    let merge_failure_output = run_journal_with_journal(
        &["facet", "doctor", "--adopt", "--merge"],
        Some(&path),
        &merge_failure,
    );
    assert_eq!(merge_failure_output.status.code(), Some(74));
    let merge_failure_stdout = String::from_utf8(merge_failure_output.stdout).expect("stdout");
    assert!(merge_failure_stdout.contains("Adopted orphan facets:\n- bad-notes\n- solo\n"));
    assert!(merge_failure_stdout.contains("Failed orphan facets:\n- bad_notes -> bad-notes (merge failed before commit: solstone journal facet merge: unsafe facet entry:"));
    assert!(merge_failure_stdout.contains("2 orphan facet(s) repaired; 1 orphan facet failed."));
    assert_eq!(
        merge_failure_output.stderr,
        b"solstone journal facet doctor: one or more orphan facet repairs failed\n"
    );
    assert!(destination.join("facet.json").exists());
    assert!(!source.join("facet.json").exists());
    assert_eq!(
        fs::read(source.join("news/collision/source.md")).expect("read failed source"),
        b"source\n"
    );
    assert!(singleton.join("facet.json").exists());

    let adoption_failure = temp.path.join("adoption-failure");
    seed_journal(&adoption_failure);
    let blocked_destination = adoption_failure.join("facets/blocked-notes");
    fs::create_dir_all(blocked_destination.join("news")).expect("seed blocked destination");
    fs::write(
        blocked_destination.join("news/destination.md"),
        b"destination\n",
    )
    .expect("write blocked destination");
    let blocked_source = adoption_failure.join("facets/blocked_notes");
    fs::create_dir_all(blocked_source.join("news")).expect("seed blocked source");
    fs::write(blocked_source.join("news/source.md"), b"source\n").expect("write blocked source");
    let independent = adoption_failure.join("facets/independent");
    fs::create_dir_all(independent.join("news")).expect("seed independent orphan");
    fs::write(independent.join("news/independent.md"), b"independent\n")
        .expect("write independent orphan");
    fs::set_permissions(&blocked_destination, fs::Permissions::from_mode(0o500))
        .expect("make destination read-only");

    let adoption_failure_output = run_journal_with_journal(
        &["facet", "doctor", "--merge", "--adopt"],
        Some(&path),
        &adoption_failure,
    );
    fs::set_permissions(&blocked_destination, fs::Permissions::from_mode(0o700))
        .expect("restore destination permissions");
    assert_eq!(adoption_failure_output.status.code(), Some(74));
    let adoption_failure_stdout =
        String::from_utf8(adoption_failure_output.stdout).expect("adoption failure stdout");
    assert!(adoption_failure_stdout.contains("Adopted orphan facets:\n- independent\n"));
    assert!(
        adoption_failure_stdout
            .contains("Failed orphan facets:\n- blocked-notes (adoption failed:")
    );
    assert!(adoption_failure_stdout.contains("blocked_notes was not merged)"));
    assert!(adoption_failure_stdout.contains("1 orphan facet repaired; 2 orphan facet(s) failed."));
    assert_eq!(
        adoption_failure_output.stderr,
        b"solstone journal facet doctor: one or more orphan facet repairs failed\n"
    );
    assert!(!blocked_destination.join("facet.json").exists());
    assert!(!blocked_source.join("facet.json").exists());
    assert!(independent.join("facet.json").exists());
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_local_operations_fixture_is_the_boundary_census() {
    assert_eq!(
        format!("{:x}", Sha256::digest(LOCAL_OPS_JSON.as_bytes())),
        LOCAL_OPS_SHA256,
        "journal local behavior corpus changed without an independent contract review"
    );
    let fixture = local_ops_fixture();
    assert_eq!(fixture["schema"], "journal-local-ops-v1");
    assert_eq!(fixture["source"], "P-CLI");
    assert_eq!(fixture["exit_codes"]["success"], 0);
    assert_eq!(fixture["exit_codes"]["operation_failed"], 1);
    assert_eq!(fixture["exit_codes"]["usage"], 64);
    assert_eq!(fixture["exit_codes"]["unsafe_or_malformed_input"], 65);
    assert_eq!(fixture["exit_codes"]["io_or_lock_failure"], 74);
    assert_eq!(
        fixture["shared_invariants"]
            .as_array()
            .expect("shared_invariants must be an array")
            .len(),
        8
    );
    let local_paths = local_op_paths(&fixture);
    assert_eq!(local_paths.len(), 5);
    assert_eq!(fixture["leaf_count"], local_paths.len());
    let unique = local_paths
        .iter()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        unique.len(),
        local_paths.len(),
        "local operation paths repeat"
    );

    for command in fixture["commands"]
        .as_array()
        .expect("commands must be an array")
    {
        assert_eq!(command["owner"], "journal-direct");
        assert!(
            command["grammar"]
                .as_str()
                .is_some_and(|grammar| grammar.starts_with("journal "))
        );
        assert!(
            command["cases"]
                .as_array()
                .is_some_and(|cases| cases.len() >= 2),
            "each local operation needs executable success/failure cases"
        );
        assert!(
            command["capabilities"]
                .as_array()
                .is_some_and(|capabilities| !capabilities.is_empty()),
            "each local operation needs pinned capabilities"
        );
        // A command that replaced an older spelling names it; one that was
        // born local has none to name.
        let spellings = command["retired_spellings"]
            .as_array()
            .expect("retired_spellings must be an array");
        if command["introduced_local"] == Value::Bool(true) {
            assert!(
                spellings.is_empty(),
                "a command introduced as local has no retired spelling"
            );
        } else {
            assert!(
                !spellings.is_empty(),
                "each intentional break needs an explicit retired spelling"
            );
        }
        for case in command["cases"].as_array().expect("cases must be an array") {
            assert!(case["name"].is_string(), "case name must be a string");
            assert!(case["argv"].is_array(), "case argv must be an array");
            assert!(case["stdin"].is_string(), "case stdin must be a string");
            assert!(case["fixture"].is_string(), "case fixture must be a string");
            assert!(
                case["expected_exit"].is_number() || case["expected_recovery_exit"].is_number(),
                "case must pin a direct or recovery exit"
            );
        }
    }

    let boundary: Value =
        serde_json::from_str(CLI_BOUNDARY_JSON).expect("parse CLI boundary fixture");
    let planned = boundary["identities"]["journal"]["planned_local_paths"]
        .as_array()
        .expect("planned_local_paths must be an array")
        .iter()
        .map(|path| path.as_str().expect("planned local path must be a string"))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        planned,
        local_paths.iter().map(String::as_str).collect(),
        "journal local behavior corpus drifted from the identity boundary"
    );

    let retired = boundary["identities"]["solstone"]["retired_invocations"]
        .as_array()
        .expect("retired_invocations must be an array")
        .iter()
        .map(|path| path.as_str().expect("retired invocation must be a string"))
        .collect::<Vec<_>>();
    for path in [
        "lock reset",
        "archive export",
        "archive merge",
        "facet doctor",
        "facet merge",
    ] {
        assert!(
            fixture["commands"]
                .as_array()
                .expect("commands must be an array")
                .iter()
                .any(|command| command["path"]
                    .as_array()
                    .expect("command path must be an array")
                    .iter()
                    .map(|token| token.as_str().expect("path token must be a string"))
                    .collect::<Vec<_>>()
                    .join(" ")
                    == path),
            "missing journal-owned path {path}"
        );
    }
    assert!(retired.contains(&"call journal export"));
    assert!(retired.contains(&"call journal facet doctor"));
    assert!(retired.contains(&"call journal facet merge"));
    assert!(retired.contains(&"call journal merge"));
    assert!(retired.contains(&"call journal news --write"));

    let archive_export = fixture["commands"]
        .as_array()
        .expect("commands must be an array")
        .iter()
        .find(|command| command["path"] == serde_json::json!(["archive", "export"]))
        .expect("archive export must be in the local-operation census");
    assert_eq!(
        archive_export["retired_spellings"],
        serde_json::json!(["sol call journal export"]),
        "the retired sol-call spelling is retained for archive export's migration guidance"
    );
    assert!(
        boundary["identities"]["journal"]["service_commands"]
            .as_array()
            .expect("journal service_commands must be an array")
            .iter()
            .all(|command| command != "export"),
        "root journal export must not remain a service-process command"
    );
}

#[test]
fn journal_identity_runs_path_status_and_root_without_spawning() {
    let temp = TempDir::new("journal-host-primitives");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal");

    for token in ["--path", "path"] {
        let output = run_journal_with_journal(&[token], Some(&path), &journal);
        assert_eq!(output.status.code(), Some(0), "{token}");
        assert_eq!(
            String::from_utf8(output.stdout).expect("stdout should be utf-8"),
            format!("{}\n", journal.display()),
            "{token}"
        );
        assert_eq!(output.stderr, b"", "{token}");
        assert!(!journal.exists(), "{token} must not create the journal");
    }

    let status = run_journal_with_journal(&["status"], Some(&path), &journal);
    assert_eq!(status.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(status.stdout).expect("stdout should be utf-8"),
        format!(
            "Journal: {}\nSource: env\nExists: no\nDays: 0\nMark: your journal's identity is created when its mark is locked in during setup.\n",
            journal.display()
        )
    );
    assert_eq!(status.stderr, b"");

    // `journal root` prints the installation root, which in a checkout is the
    // payload root and not the repository. This is the CLI-observable form of
    // the resolver guarantee: whatever this prints, `solstone/talent/...` joins
    // onto it and resolves, in all three layouts.
    let root = run_journal_with_journal(&["root"], Some(&path), &journal);
    assert_eq!(root.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(root.stdout).expect("stdout should be utf-8"),
        format!(
            "{}\n",
            repo_root()
                .join(solstone_core_journal::CHECKOUT_PAYLOAD_ROOT)
                .display()
        )
    );
    assert_eq!(root.stderr, b"");
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_identity_notify_reuses_the_native_handler_and_socket_protocol() {
    let temp = TempDir::new("journal-notify");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal");

    let missing_socket = run_journal_with_journal(&["notify", "hello"], Some(&path), &journal);
    assert_eq!(missing_socket.status.code(), Some(1));
    assert_eq!(missing_socket.stdout, b"");
    assert_eq!(
        String::from_utf8(missing_socket.stderr).expect("missing socket stderr should be utf-8"),
        "Failed to send notification (is callosum running?)\n"
    );

    for args in [
        vec!["notify", "--auto-dismiss", "nope", "hello"],
        vec!["notify"],
    ] {
        let output = run_journal_with_journal(&args, Some(&path), &journal);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(output.stdout, b"", "{args:?}");
        assert!(
            String::from_utf8(output.stderr)
                .expect("notify argparse stderr should be utf-8")
                .contains("journal notify: error:"),
            "{args:?}"
        );
    }

    let socket = journal.join("health/callosum.sock");
    fs::create_dir_all(socket.parent().expect("socket parent")).expect("create health directory");
    let listener = UnixListener::bind(&socket).expect("bind callosum socket");
    let received = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept notification connection");
        let mut line = String::new();
        stream
            .read_to_string(&mut line)
            .expect("read notification line");
        line
    });
    let output = run_journal_with_journal(
        &[
            "notify",
            "--title",
            "Test",
            "--icon",
            "triangle-alert",
            "--event",
            "custom",
            "--action",
            "/open",
            "--app",
            "alerts",
            "--badge",
            "7",
            "--auto-dismiss",
            "3000",
            "--no-dismiss",
            "-v",
            "-d",
            "hello",
            "world",
        ],
        Some(&path),
        &journal,
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"");
    assert_eq!(output.stderr, b"Notification sent\n");
    assert_eq!(
        received
            .join()
            .expect("notification listener should finish"),
        "{\"tract\": \"notification\", \"event\": \"custom\", \"message\": \"hello world\", \"title\": \"Test\", \"icon\": \"triangle-alert\", \"action\": \"/open\", \"app\": \"alerts\", \"badge\": \"7\", \"autoDismiss\": 3000, \"dismissible\": false}\n"
    );
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_identity_requires_an_executable_sibling_for_native_think() {
    let temp = TempDir::new("journal-missing-native-think");
    let layout = installed_layout(&temp);

    let missing = installed_output(&layout, &["think"]);
    assert_eq!(missing.status.code(), Some(70));
    assert_eq!(missing.stdout, b"");
    assert!(
        String::from_utf8(missing.stderr)
            .expect("missing native sibling stderr should be utf-8")
            .contains("native-helper-missing:")
    );

    fs::write(layout.bin.join("solstone-core"), "not executable")
        .expect("write non-executable native sibling");
    fs::set_permissions(
        layout.bin.join("solstone-core"),
        fs::Permissions::from_mode(0o644),
    )
    .expect("make native sibling non-executable");
    let non_executable = installed_output(&layout, &["think"]);
    assert_eq!(non_executable.status.code(), Some(70));
    assert_eq!(non_executable.stdout, b"");
    assert!(
        String::from_utf8(non_executable.stderr)
            .expect("non-executable native sibling stderr should be utf-8")
            .contains("native-helper-not-executable:")
    );
}

#[test]
fn journal_status_counts_days_and_rejects_a_file_root() {
    let temp = TempDir::new("journal-status");
    let journal = temp.path.join("journal");
    fs::create_dir_all(journal.join("chronicle/20260807")).expect("create day");
    fs::create_dir(journal.join("chronicle/2026080x")).expect("create lookalike");
    fs::write(journal.join("chronicle/20260808"), "not a directory").expect("write file");

    let status = run_journal_with_journal(&["status"], None, &journal);
    assert_eq!(status.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(status.stdout).expect("stdout should be utf-8"),
        format!(
            "Journal: {}\nSource: env\nExists: yes\nDays: 1\nMark: your journal's identity is created when its mark is locked in during setup.\n",
            journal.display()
        )
    );
    assert_eq!(status.stderr, b"");

    let file_root = temp.path.join("journal-file");
    fs::write(&file_root, "not a directory").expect("write journal file");
    let rejected = run_journal_with_journal(&["status"], None, &file_root);
    assert_eq!(rejected.status.code(), Some(74));
    assert_eq!(rejected.stdout, b"");
    assert!(
        String::from_utf8(rejected.stderr)
            .expect("stderr should be utf-8")
            .contains("not a directory")
    );
}

#[test]
fn journal_identity_rejects_dotted_modules_and_unknown_without_spawning() {
    let temp = TempDir::new("journal-rejected-tokens");
    let (path, sentinel) = poison_path(&temp);

    for token in [
        "solstone.think.supervisor",
        "a.b",
        "totally-unknown-command",
    ] {
        let output = run_journal(&[token], Some(&path));
        assert_eq!(output.status.code(), Some(64), "{token}");
        assert_eq!(output.stdout, b"", "{token}");
        assert_eq!(
            String::from_utf8(output.stderr).expect("stderr should be utf-8"),
            solstone_core_journal_cli::JOURNAL_USAGE,
            "{token}"
        );
    }
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn journal_binary_rejects_internal_core_and_legacy_identity_tokens() {
    for args in [
        vec!["__solstone_identity=journal".to_owned()],
        vec!["journal-path".to_owned()],
        vec!["local".to_owned(), "plan".to_owned()],
    ] {
        let output = output_with_retry(&args, None);
        assert_eq!(output.status.code(), Some(64), "{args:?}");
        assert_eq!(output.stdout, b"", "{args:?}");
        assert_eq!(
            String::from_utf8(output.stderr).expect("stderr should be utf-8"),
            solstone_core_journal_cli::JOURNAL_USAGE,
            "{args:?}"
        );
    }
}

fn repo_root() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("workspace checkout root")
        .to_path_buf();
    assert!(
        root.join("Makefile").is_file(),
        "repo root must contain Makefile"
    );
    root
}

fn is_binary_target(target: &serde_json::Value) -> bool {
    target["kind"]
        .as_array()
        .is_some_and(|kinds| kinds.iter().any(|kind| kind.as_str() == Some("bin")))
}

#[test]
fn cargo_metadata_confirms_distinct_public_identity_binaries() {
    let root = repo_root();
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--manifest-path",
            "core/Cargo.toml",
        ])
        .current_dir(root)
        .output()
        .expect("cargo metadata should execute");
    assert!(
        output.status.success(),
        "cargo metadata failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata must be valid JSON");
    let packages = metadata["packages"]
        .as_array()
        .expect("metadata packages must be an array");
    let binaries = packages
        .iter()
        .flat_map(|package| {
            let package_name = package["name"]
                .as_str()
                .expect("package name must be a string");
            package["targets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|target| is_binary_target(target))
                .map(move |target| {
                    (
                        package_name,
                        target["name"]
                            .as_str()
                            .expect("target name must be a string"),
                    )
                })
        })
        .collect::<Vec<_>>();
    assert!(
        binaries
            .iter()
            .all(|(_package, target)| { !matches!(*target, "sol" | "solstone" | "journal") })
    );

    let sol = binaries
        .iter()
        .filter(|(_package, target)| *target == "solstone-core-sol")
        .collect::<Vec<_>>();
    assert_eq!(sol, vec![&("solstone-core-sol-bin", "solstone-core-sol")]);

    let journal = binaries
        .iter()
        .filter(|(_package, target)| *target == "solstone-core-journal")
        .collect::<Vec<_>>();
    assert_eq!(
        journal,
        vec![&("solstone-core-journal-bin", "solstone-core-journal")]
    );
}

fn seed_four_family_journal(root: &Path) {
    seed_journal(root);
    fs::create_dir_all(root.join("chronicle/20260807/120000_60")).expect("seed chronicle");
    fs::write(
        root.join("chronicle/20260807/120000_60/value"),
        b"day-bytes",
    )
    .expect("seed day");
    fs::create_dir_all(root.join("entities/person")).expect("seed entity dir");
    fs::write(
        root.join("entities/person/entity.json"),
        br#"{"id":"person","name":"Person","type":"Person"}"#,
    )
    .expect("seed entity");
    fs::create_dir_all(root.join("facets/work")).expect("seed facet");
    fs::write(root.join("facets/work/facet.json"), br#"{"title":"Work"}"#)
        .expect("seed facet json");
    fs::create_dir_all(root.join("imports/imp1")).expect("seed import");
    fs::write(root.join("imports/imp1/file"), b"import-bytes").expect("seed import file");
}

#[test]
fn archive_merge_zip_round_trips_all_four_families_and_reindexes() {
    let temp = TempDir::new("archive-merge-ac8");
    let (path, sentinel) = poison_path(&temp);
    let source = temp.path.join("journal-a");
    let target = temp.path.join("journal-b");
    seed_four_family_journal(&source);
    seed_journal(&target);
    let zip = temp.path.join("portable.zip");
    let export = run_journal_with_journal(
        &["archive", "export", "--out", zip.to_str().unwrap()],
        Some(&path),
        &source,
    );
    assert_eq!(
        export.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&export.stderr)
    );
    let nested = target.join("imports/20260311/file.zip");
    fs::create_dir_all(nested.parent().expect("nested parent")).expect("imports ts dir");
    fs::copy(&zip, &nested).expect("copy zip into target");
    let merge = run_journal_with_journal(
        &["archive", "merge", nested.to_str().unwrap(), "--json"],
        Some(&path),
        &target,
    );
    assert_eq!(
        merge.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&merge.stderr)
    );
    let payload: Value = serde_json::from_slice(&merge.stdout).expect("merge json");
    assert_eq!(payload["ok"], true);
    assert_eq!(payload["code"], "ok");
    assert_eq!(payload["index_rebuild"], "queued");
    assert!(!target.join("indexer/journal.sqlite").exists());
    assert_eq!(
        fs::read(target.join("chronicle/20260807/120000_60/value")).expect("copied day"),
        b"day-bytes"
    );
    assert!(target.join("entities/person/entity.json").is_file());
    assert!(target.join("facets/work/facet.json").is_file());
    assert_eq!(
        fs::read(target.join("imports/imp1/file")).expect("copied import"),
        b"import-bytes"
    );
    let drain = run_journal_with_journal(&["indexer", "drain", "--force"], Some(&path), &target);
    assert!(
        drain.status.success(),
        "{}",
        String::from_utf8_lossy(&drain.stderr)
    );
    let conn = rusqlite::Connection::open(target.join("indexer/journal.sqlite"))
        .expect("open written index");
    let (state, files_count, chunks_count): (String, i64, i64) = conn
        .query_row(
            "SELECT CAST(state AS TEXT), CAST(files_count AS INTEGER), CAST(chunks_count AS INTEGER) FROM index_build_state WHERE id=1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("read index build state");
    assert_eq!(state, "complete");
    let live_files: i64 = conn
        .query_row("SELECT count(*) FROM files", [], |row| row.get(0))
        .expect("count files");
    let live_chunks: i64 = conn
        .query_row("SELECT count(*) FROM chunks", [], |row| row.get(0))
        .expect("count chunks");
    assert_eq!(files_count, live_files);
    assert_eq!(chunks_count, live_chunks);
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn archive_merge_wrapper_folder_still_merges_and_skips_extra_trees() {
    let temp = TempDir::new("archive-merge-ac10");
    let (path, sentinel) = poison_path(&temp);
    let target = temp.path.join("journal-b");
    seed_journal(&target);
    let zip = temp.path.join("wrapped.zip");
    let file = fs::File::create(&zip).expect("create wrapped zip");
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    for (name, bytes) in [
        (
            "journal/chronicle/20260811/120000_60/value",
            b"wrapped-day".as_slice(),
        ),
        (
            "journal/config/journal.json",
            br#"{"secret":true}"#.as_slice(),
        ),
        ("journal/indexer/journal.sqlite", b"not-an-index".as_slice()),
        ("journal/apps/observer/x.json", b"{}".as_slice()),
    ] {
        writer.start_file(name, options).expect("zip member");
        writer.write_all(bytes).expect("zip bytes");
    }
    writer.finish().expect("finish zip");
    let merge = run_journal_with_journal(
        &["archive", "merge", zip.to_str().unwrap(), "--json"],
        Some(&path),
        &target,
    );
    assert_eq!(
        merge.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&merge.stderr)
    );
    let payload: Value = serde_json::from_slice(&merge.stdout).expect("merge json");
    assert_eq!(
        fs::read(target.join("chronicle/20260811/120000_60/value")).expect("copied wrapped day"),
        b"wrapped-day"
    );
    assert!(!target.join("config").exists());
    assert!(!target.join("apps").exists());
    let log = fs::read_to_string(payload["decision_log"].as_str().expect("decision log path"))
        .expect("read decision log");
    assert!(log.contains("\"state\":\"skipped\""));
    assert!(log.contains("config") && log.contains("indexer") && log.contains("apps"));
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn archive_merge_directory_source_is_unsafe() {
    let temp = TempDir::new("archive-merge-directory");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal");
    let source = temp.path.join("source-dir");
    seed_journal(&journal);
    seed_journal(&source);
    let merge = run_journal_with_journal(
        &["archive", "merge", source.to_str().unwrap()],
        Some(&path),
        &journal,
    );
    assert_eq!(merge.status.code(), Some(65));
    let stderr = String::from_utf8_lossy(&merge.stderr);
    assert!(stderr.contains("SOURCE must be a regular file"), "{stderr}");
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn hosted_local_journal_entry_acknowledges_once_and_rejects_identity_reuse() {
    use solstone_core_system::lifecycle::{
        AdmissionIntent, HostedServiceKind, ParentLossLedger, write_parent_loss_admission_intent,
    };
    use solstone_core_system::process::{
        InspectResult, ProcessInstanceSource, SystemProcessInstanceSource,
    };

    let temp = TempDir::new("journal-local-admission");
    let journal = temp.path.join("journal");
    fs::create_dir(&journal).unwrap();
    // A hosted entry serves only while the generation it names still admits.
    let ledger = ParentLossLedger::open(&journal).unwrap();
    let InspectResult::Present { instance, .. } =
        SystemProcessInstanceSource.inspect(std::process::id())
    else {
        panic!("fixture process identity unavailable");
    };
    let active = ledger
        .reserve_generation(instance, [HostedServiceKind::Cortex])
        .unwrap();
    ledger.initialize_record(&active).unwrap();
    ledger
        .persist_coordinator_identity(active.generation, instance)
        .unwrap();
    ledger.mark_admitting(active.generation, instance).unwrap();
    // The launcher records its intent before it starts the child; only the
    // intent creates the entry the child acknowledges into.
    write_parent_loss_admission_intent(
        &journal,
        &AdmissionIntent::new(
            active.generation,
            "journal-tool-local",
            None,
            Some("talent-parent".to_owned()),
        ),
    )
    .unwrap();
    let generation = active.generation.to_string();
    let invoke = || {
        Command::new(bin())
            .arg("--help")
            .env("SOLSTONE_JOURNAL", &journal)
            .env("SOL_PARENT_LOSS_GENERATION", &generation)
            .env("SOL_PARENT_LOSS_LAUNCH_ID", "journal-tool-local")
            .env("SOL_PARENT_LOSS_PARENT_LAUNCH_ID", "talent-parent")
            .output()
            .unwrap()
    };
    let first = invoke();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let ack_path = journal.join(format!(
        "health/parent-loss/generations/{generation}/admissions/journal-tool-local/acknowledgement.json"
    ));
    let before = fs::read(&ack_path).expect("local entry must acknowledge before returning help");
    let ack: Value = serde_json::from_slice(&before).unwrap();
    assert_eq!(ack["identity"]["parent_launch_id"], "talent-parent");
    assert_eq!(ack["identity"]["launch_id"], "journal-tool-local");
    let second = invoke();
    assert_eq!(second.status.code(), Some(70));
    assert!(second.stdout.is_empty());
    assert_eq!(fs::read(ack_path).unwrap(), before);
}

#[test]
fn managed_wrapper_reaches_explicit_socket_without_root_and_fails_closed_with_root() {
    use solstone_core_installation_identity::{
        Generation, GuardFields, InstallationId, NamespaceName, journal_token_from_path,
    };
    use solstone_core_setup::wrapper::{WrapperCommand, render_wrapper, render_wrapper_version};
    use std::os::unix::fs::symlink;
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    };

    // Keep the temp path short under /var/tmp so macOS stays below the 104-byte sun_path cap.
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_nanos();
    let short_root =
        PathBuf::from("/var/tmp").join(format!("sol-w9-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&short_root).expect("create short root");
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(short_root.clone());
    let root = fs::canonicalize(&short_root).expect("canonicalize short root");
    let journal = root.join("journal");
    let bin_dir = root.join("bin");
    fs::create_dir_all(&journal).expect("create journal dir");
    fs::create_dir_all(&bin_dir).expect("create bin dir");

    let sol_target = bin_dir.join("solstone");
    symlink(bin(), &sol_target).expect("symlink solstone binary");

    let guard = GuardFields {
        namespace: NamespaceName::parse(
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .unwrap(),
        id: InstallationId::parse("00112233445566778899aabbccddeeff").unwrap(),
        generation: Generation::new(1).unwrap(),
        journal_token: journal_token_from_path(&journal).unwrap(),
    };
    let v9_wrapper = root.join("solstone-v9");
    let v8_wrapper = root.join("solstone-v8");
    fs::write(
        &v9_wrapper,
        render_wrapper(WrapperCommand::Solstone, &journal, &sol_target, &guard).unwrap(),
    )
    .unwrap();
    fs::set_permissions(&v9_wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(
        &v8_wrapper,
        render_wrapper_version(
            WrapperCommand::Solstone,
            &journal,
            &sol_target,
            Some(&guard),
            8,
        )
        .unwrap(),
    )
    .unwrap();
    fs::set_permissions(&v8_wrapper, fs::Permissions::from_mode(0o755)).unwrap();

    let socket = root.join("link.sock");
    let listener = UnixListener::bind(&socket).expect("bind link socket");
    listener.set_nonblocking(true).expect("set nonblocking");
    let stop = Arc::new(AtomicBool::new(false));
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let stop_server = Arc::clone(&stop);
    let seen_server = Arc::clone(&seen);
    let about_body = r#"{"protocol_version":1,"version":"2.0.105","os":"linux","os_version":"test","arch":"x86_64","about":"journal 2.0.105 · linux test · x86_64"}"#;
    let server = thread::spawn(move || {
        while !stop_server.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buffer = [0u8; 4096];
                    let len = stream.read(&mut buffer).unwrap_or(0);
                    let request = String::from_utf8_lossy(&buffer[..len]);
                    let first_line = request.lines().next().unwrap_or("").to_owned();
                    seen_server.lock().unwrap().push(first_line.clone());
                    if first_line.starts_with("GET /api/system/about ") {
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            about_body.len(),
                            about_body
                        );
                        let _ = stream.write_all(response.as_bytes());
                    } else {
                        let _ = stream.write_all(
                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        );
                    }
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let invoke = |wrapper: &Path, explicit_root: Option<&Path>| -> (Output, Vec<String>) {
        seen.lock().unwrap().clear();
        let mut command = Command::new(wrapper);
        command
            .arg("about")
            .env_remove("SOLSTONE_JOURNAL")
            .env_remove("SOLSTONE_CONVEY_PORT")
            .env_remove("SOLSTONE_LOCAL_JOURNAL_ROOT")
            .env_remove("SOLSTONE_LOCAL_CONVEY_PORT")
            .env_remove("SOLSTONE_LOCALE")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env_remove("LANG")
            .env("SOLSTONE_JOURNAL_SOCKET", &socket);
        if let Some(selected) = explicit_root {
            command.env("SOLSTONE_JOURNAL", selected);
        }
        let output = command.output().expect("run managed wrapper");
        let routes = seen.lock().unwrap().clone();
        (output, routes)
    };

    // 1. v9 wrapper with explicit socket and no journal root reaches `/api/system/about`.
    let (v9_ok, v9_ok_routes) = invoke(&v9_wrapper, None);
    assert!(
        v9_ok.status.success(),
        "v9 wrapper should reach explicit socket: stderr={} routes={v9_ok_routes:?}",
        String::from_utf8_lossy(&v9_ok.stderr)
    );
    assert!(
        String::from_utf8_lossy(&v9_ok.stdout).contains("journal 2.0.105 · linux test · x86_64"),
        "unexpected stdout: {}",
        String::from_utf8_lossy(&v9_ok.stdout)
    );
    assert!(
        v9_ok_routes
            .iter()
            .any(|line| line.starts_with("GET /api/system/about ")),
        "expected /api/system/about, saw {v9_ok_routes:?}"
    );
    assert!(
        !v9_ok_routes
            .iter()
            .any(|line| line.starts_with("GET /_solstone/local-runtime ")),
        "unexpected local-runtime probe: {v9_ok_routes:?}"
    );

    // 2. v9 wrapper with explicit socket AND explicit journal root fails closed on local-runtime.
    let (v9_with_root, v9_root_routes) = invoke(&v9_wrapper, Some(&journal));
    assert!(
        !v9_with_root.status.success(),
        "v9 wrapper with explicit root must fail closed on a 404 local-runtime socket"
    );
    assert!(
        v9_root_routes
            .iter()
            .any(|line| line.starts_with("GET /_solstone/local-runtime ")),
        "expected local-runtime probe, saw {v9_root_routes:?}"
    );
    assert!(
        !v9_root_routes
            .iter()
            .any(|line| line.starts_with("GET /api/system/about ")),
        "must not reach /api/system/about after local-runtime refusal: {v9_root_routes:?}"
    );

    // 3. Falsification control: v8 wrapper injects SOLSTONE_JOURNAL even without explicit root.
    let (v8_fail, v8_routes) = invoke(&v8_wrapper, None);
    assert!(
        !v8_fail.status.success(),
        "v8 control wrapper should fail closed by injecting SOLSTONE_JOURNAL"
    );
    assert!(
        v8_routes
            .iter()
            .any(|line| line.starts_with("GET /_solstone/local-runtime ")),
        "v8 control should have probed local-runtime, saw {v8_routes:?}"
    );
    assert!(
        !v8_routes
            .iter()
            .any(|line| line.starts_with("GET /api/system/about ")),
        "v8 control must not reach /api/system/about: {v8_routes:?}"
    );

    stop.store(true, Ordering::SeqCst);
    server.join().expect("join mock socket server");
}
