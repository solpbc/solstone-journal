// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end proof that a V2 install can upgrade itself.
//!
//! `install.sh`'s documented respin/upgrade route drops a newer build into a
//! fresh sibling `versions/<ver>-<digest>` directory and reflips `current`
//! onto it, leaving the old version directory in place. `journal setup`
//! must then re-admit the existing installation and repoint the managed
//! wrapper at the new build -- not refuse admission, and not silently leave
//! the wrapper pointed at the old one.
//!
//! This deliberately never sets `SETUP_FIXTURE_BIN_DIR`, unlike every other
//! setup-process test in this crate. That override is exactly what hides
//! this defect: it substitutes a literal, caller-supplied path for what a
//! real `journal` binary computes from `std::env::current_exe()`. On Linux
//! that reads `/proc/self/exe`, which the kernel keeps fully dereferenced,
//! so a binary launched through `current/bin/journal` never actually sees
//! `"current"` in its own executable directory -- it sees whatever
//! directory `current` resolves to. Letting the fixture resolve its own
//! path, exactly like the shipped binary does, is what makes this test see
//! what an installed journal saw.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

fn write_layout_anchors(share: &Path) {
    for relative in [
        "solstone/talent/journal/contract/bundle.json",
        "solstone/think/contract/layout.json",
        "solstone/think/templates/segment_preamble.md",
    ] {
        let path = share.join(relative);
        fs::create_dir_all(path.parent().expect("anchor parent")).expect("create anchor dir");
        fs::write(&path, relative).expect("write layout anchor");
    }
}

/// Builds `<prefix>/versions/<version_dir>/{bin,share}` the way `install.sh`
/// lays out a real release tree, using the setup-fixture binary as a stand-in
/// for both `journal` and `solstone` so no real subprocess (models, skills,
/// service) is ever invoked for real.
fn make_version(prefix: &Path, fixture: &Path, version_dir: &str) -> PathBuf {
    let dir = prefix.join("versions").join(version_dir);
    fs::create_dir_all(dir.join("bin")).expect("create version bin dir");
    for binary in ["journal", "solstone"] {
        let dest = dir.join("bin").join(binary);
        fs::copy(fixture, &dest).expect("copy fixture binary");
        fs::set_permissions(&dest, fs::Permissions::from_mode(0o755)).expect("make executable");
    }
    write_layout_anchors(&dir.join("share"));
    dir
}

fn run_setup(
    journal_bin: &Path,
    home: &Path,
    journal_path: &Path,
    extra_args: &[&str],
) -> std::process::Output {
    let empty_path = home.parent().expect("home parent").join("empty-path");
    fs::create_dir_all(&empty_path).expect("create empty PATH dir");
    Command::new(journal_bin)
        .arg("setup")
        .args(extra_args)
        .arg("--yes")
        .env("HOME", home)
        .env("SOLSTONE_JOURNAL", journal_path)
        .env("PATH", &empty_path)
        .output()
        .expect("run journal setup")
}

#[test]
fn v2_self_upgrade_repoints_wrapper_after_a_same_version_respin() {
    let fixture = Path::new(env!("CARGO_BIN_EXE_setup-fixture-journal"));
    let root =
        std::env::temp_dir().join(format!("solstone-v2-self-upgrade-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create scratch root");
    let prefix = root.join("prefix");
    let home = root.join("home");
    let journal_path = home.join("journal");
    fs::create_dir_all(&prefix).expect("create prefix");

    let first = make_version(&prefix, fixture, "2.0.0-aaaaaaaaaaaa");
    symlink("versions/2.0.0-aaaaaaaaaaaa", prefix.join("current")).expect("link current first");

    let output = run_setup(
        &prefix.join("current/bin/journal"),
        &home,
        &journal_path,
        &[],
    );
    assert!(
        output.status.success(),
        "first (fresh) setup failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // The documented respin/upgrade route: a new sibling version directory,
    // `current` reflipped onto it, the old directory left on disk.
    let second = make_version(&prefix, fixture, "2.0.0-bbbbbbbbbbbb");
    fs::remove_file(prefix.join("current")).expect("remove current first");
    symlink("versions/2.0.0-bbbbbbbbbbbb", prefix.join("current")).expect("link current second");

    let output = run_setup(
        &prefix.join("current/bin/journal"),
        &home,
        &journal_path,
        &["--accept-existing-journal"],
    );
    assert!(
        output.status.success(),
        "second setup, after a same-version respin, refused or failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // A mac never gets a PATH wrapper: the journal app's admin terminal
    // provides the commands. There the
    // respin proof is the re-admission above plus no wrapper appearing.
    if cfg!(target_os = "macos") {
        assert!(
            fs::symlink_metadata(home.join(".local/bin/journal")).is_err(),
            "setup wrote a journal PATH wrapper on a mac"
        );
        assert!(
            fs::symlink_metadata(home.join(".local/bin/solstone")).is_err(),
            "setup wrote a solstone PATH wrapper on a mac"
        );
        let _ = fs::remove_dir_all(&root);
        return;
    }

    assert!(
        fs::symlink_metadata(home.join(".local/bin/journal")).is_err(),
        "setup wrote a journal PATH wrapper"
    );
    let wrapper = fs::read_to_string(home.join(".local/bin/solstone")).expect("read wrapper");
    let sol_bin_line = wrapper
        .lines()
        .find(|line| line.starts_with("SOL_BIN="))
        .expect("wrapper carries SOL_BIN");
    assert!(
        sol_bin_line.contains(second.join("bin/solstone").to_str().expect("utf8 path")),
        "wrapper was not repointed at the newly installed build: {sol_bin_line}"
    );
    assert!(
        !sol_bin_line.contains(first.join("bin/solstone").to_str().expect("utf8 path")),
        "wrapper still names the old build: {sol_bin_line}"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn setup_to_real_skills_composition_covers_conflicts_locale_controls_and_upgrade() {
    use serde_json::Value;

    fn write_packaged_payload(share: &Path) {
        for name in ["solstone", "journal"] {
            let dir = share.join("solstone/talent").join(name);
            fs::create_dir_all(&dir).expect("create router skill dir");
            fs::write(dir.join("SKILL.md"), format!("# {name}\n")).expect("write router SKILL.md");
        }
        write_layout_anchors(share);
    }

    fn make_real_skills_version(prefix: &Path, version_dir: &str) -> PathBuf {
        let fixture = Path::new(env!("CARGO_BIN_EXE_setup-fixture-journal"));
        let dir = prefix.join("versions").join(version_dir);
        fs::create_dir_all(dir.join("bin")).expect("create version bin dir");
        for binary in ["journal", "solstone"] {
            let dest = dir.join("bin").join(binary);
            fs::copy(fixture, &dest).expect("copy fixture binary");
            fs::set_permissions(&dest, fs::Permissions::from_mode(0o755))
                .expect("chmod executable");
        }
        write_packaged_payload(&dir.join("share"));
        dir
    }

    fn run_setup_real_skills(
        journal_bin: &Path,
        home: &Path,
        journal_path: &Path,
        locale: Option<&str>,
        extra_args: &[&str],
    ) -> std::process::Output {
        let empty_path = home.parent().expect("home parent").join("empty-path");
        fs::create_dir_all(&empty_path).expect("create empty PATH dir");
        let mut cmd = Command::new(journal_bin);
        cmd.arg("setup")
            .args(extra_args)
            .arg("--yes")
            .arg("--skip-models")
            .arg("--skip-service")
            .env("HOME", home)
            .env("SOLSTONE_JOURNAL", journal_path)
            .env("PATH", &empty_path)
            .env("SETUP_FIXTURE_REAL_SKILLS", "1");
        if let Some(locale) = locale {
            cmd.env("SOLSTONE_LOCALE", locale);
        } else {
            cmd.env_remove("SOLSTONE_LOCALE");
        }
        cmd.output().expect("run journal setup")
    }

    fn parse_jsonl(stdout: &[u8]) -> Vec<Value> {
        String::from_utf8_lossy(stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                serde_json::from_str::<Value>(line)
                    .unwrap_or_else(|error| panic!("invalid jsonl line {line:?}: {error}"))
            })
            .collect()
    }

    let temp = tempfile::Builder::new()
        .prefix("solstone-skills-setup-comp-")
        .tempdir()
        .expect("tempdir");
    let prefix = temp.path().join("prefix");
    let v1 = make_real_skills_version(&prefix, "2.0.123-aaaaaaaaaaaa");
    let v2 = make_real_skills_version(&prefix, "2.0.124-bbbbbbbbbbbb");
    symlink("versions/2.0.123-aaaaaaaaaaaa", prefix.join("current")).expect("link current -> v1");

    // 1. Foreign symlink conflict: English --jsonl + terminal, plus SOLSTONE_LOCALE=fr.
    let home_symlink = temp.path().join("case-symlink/home");
    let journal_symlink = temp.path().join("case-symlink/journal");
    fs::create_dir_all(&home_symlink).unwrap();
    fs::create_dir_all(journal_symlink.join(".claude/skills")).unwrap();
    let foreign_link = journal_symlink.join(".claude/skills/journal");
    symlink("owner-foreign-target", &foreign_link).expect("seed foreign symlink");

    let jsonl_en = run_setup_real_skills(
        &prefix.join("current/bin/journal"),
        &home_symlink,
        &journal_symlink,
        None,
        &["--jsonl", "--skip-wrapper", "--accept-existing-journal"],
    );
    assert!(
        jsonl_en.status.success(),
        "setup with foreign symlink must succeed: {}",
        String::from_utf8_lossy(&jsonl_en.stderr)
    );
    let events_en = parse_jsonl(&jsonl_en.stdout);
    let canonical_link = fs::canonicalize(&journal_symlink)
        .unwrap()
        .join(".claude/skills/journal");
    let warning_en = events_en
        .iter()
        .find(|event| event["event"] == "step.warning" && event["step"] == "skills_journal")
        .unwrap_or_else(|| panic!("missing skills_journal step.warning: {events_en:?}"));
    let expected_path = canonical_link.display().to_string();
    assert!(
        warning_en["text"]
            .as_str()
            .unwrap_or_default()
            .contains(&expected_path),
        "{warning_en:?}"
    );
    assert!(
        warning_en["fix_hint"]
            .as_str()
            .unwrap_or_default()
            .contains("solstone skills install --project "),
        "{warning_en:?}"
    );
    assert!(
        events_en
            .iter()
            .any(|event| event["event"] == "setup.completed" && event["status"] == "ok"),
        "{events_en:?}"
    );
    assert_eq!(
        fs::read_link(&foreign_link).unwrap(),
        Path::new("owner-foreign-target")
    );
    assert!(journal_symlink.join(".claude/skills/solstone").is_symlink());
    assert!(journal_symlink.join(".agents/skills/journal").is_symlink());
    assert!(journal_symlink.join(".agents/skills/solstone").is_symlink());

    // Terminal run + non-English SOLSTONE_LOCALE=fr still surfaces warning (prior status is
    // "warning", so can_skip is false) and persists English in setup-state.json.
    let term_fr = run_setup_real_skills(
        &prefix.join("current/bin/journal"),
        &home_symlink,
        &journal_symlink,
        Some("fr"),
        &["--skip-wrapper", "--accept-existing-journal"],
    );
    assert!(
        term_fr.status.success(),
        "fr terminal setup failed: {}",
        String::from_utf8_lossy(&term_fr.stderr)
    );
    let term_stdout = String::from_utf8_lossy(&term_fr.stdout);
    assert!(term_stdout.contains(&expected_path), "{term_stdout}");
    assert!(
        term_stdout.contains("solstone skills install --project "),
        "{term_stdout}"
    );
    let manifest: Value = serde_json::from_slice(
        &fs::read(journal_symlink.join("health/setup-state.json")).expect("read manifest"),
    )
    .expect("parse manifest");
    let skills_step = manifest["steps"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|step| step["name"] == "skills_journal")
        .expect("skills_journal manifest row");
    assert_eq!(skills_step["status"], "warning");
    assert!(
        skills_step["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("kept what was already at"),
        "{skills_step:?}"
    );

    // 2. NonSymlink directory positive control: directory preserved and step.warning emitted.
    let home_dir_conflict = temp.path().join("case-dir/home");
    let journal_dir_conflict = temp.path().join("case-dir/journal");
    fs::create_dir_all(&home_dir_conflict).unwrap();
    let owner_dir = journal_dir_conflict.join(".claude/skills/journal");
    fs::create_dir_all(&owner_dir).unwrap();
    fs::write(owner_dir.join("SKILL.md"), "# my custom journal skill\n").unwrap();
    let dir_out = run_setup_real_skills(
        &prefix.join("current/bin/journal"),
        &home_dir_conflict,
        &journal_dir_conflict,
        None,
        &["--jsonl", "--skip-wrapper", "--accept-existing-journal"],
    );
    assert!(dir_out.status.success());
    let dir_events = parse_jsonl(&dir_out.stdout);
    assert!(
        dir_events
            .iter()
            .any(|event| event["event"] == "step.warning" && event["step"] == "skills_journal"),
        "{dir_events:?}"
    );
    assert_eq!(
        fs::read_to_string(owner_dir.join("SKILL.md")).unwrap(),
        "# my custom journal skill\n"
    );

    // 3. WarningStale negative control: owner's non-router directory must NOT trigger step.warning.
    let home_stale = temp.path().join("case-stale/home");
    let journal_stale = temp.path().join("case-stale/journal");
    fs::create_dir_all(&home_stale).unwrap();
    let custom_dir = journal_stale.join(".claude/skills/my-custom-skill");
    fs::create_dir_all(&custom_dir).unwrap();
    fs::write(custom_dir.join("SKILL.md"), "# custom\n").unwrap();
    let stale_out = run_setup_real_skills(
        &prefix.join("current/bin/journal"),
        &home_stale,
        &journal_stale,
        Some("fr"),
        &["--jsonl", "--skip-wrapper", "--accept-existing-journal"],
    );
    assert!(stale_out.status.success());
    let stale_events = parse_jsonl(&stale_out.stdout);
    assert!(
        !stale_events
            .iter()
            .any(|event| event["event"] == "step.warning" && event["step"] == "skills_journal"),
        "owner non-router dir must not trigger skills_journal step.warning: {stale_events:?}"
    );
    assert!(custom_dir.join("SKILL.md").is_file());

    // 4. Genuine failure control: file blocking .agents makes skills_journal and setup fail.
    let home_fail = temp.path().join("case-fail/home");
    let journal_fail = temp.path().join("case-fail/journal");
    fs::create_dir_all(&home_fail).unwrap();
    fs::create_dir_all(&journal_fail).unwrap();
    fs::write(journal_fail.join(".agents"), "blocker file").unwrap();
    let fail_out = run_setup_real_skills(
        &prefix.join("current/bin/journal"),
        &home_fail,
        &journal_fail,
        None,
        &["--jsonl", "--skip-wrapper", "--accept-existing-journal"],
    );
    assert!(!fail_out.status.success());
    let fail_events = parse_jsonl(&fail_out.stdout);
    assert!(
        fail_events
            .iter()
            .any(|event| event["event"] == "step.failed" && event["step"] == "skills_journal"),
        "{fail_events:?}"
    );
    assert!(
        fail_events
            .iter()
            .any(|event| event["event"] == "setup.completed" && event["status"] == "failed"),
        "{fail_events:?}"
    );

    // 5. Linux versioned upgrade past a prior OK manifest: wrapper drift forces skills_journal
    //    to re-run without --force and updates owned links from pruned v1 to v2.
    if cfg!(target_os = "linux") {
        let home_upg = temp.path().join("case-upgrade/home");
        let journal_upg = temp.path().join("case-upgrade/journal");
        fs::create_dir_all(&home_upg).unwrap();
        let first_upg = run_setup_real_skills(
            &prefix.join("current/bin/journal"),
            &home_upg,
            &journal_upg,
            None,
            &[],
        );
        assert!(
            first_upg.status.success(),
            "first versioned setup failed: {}",
            String::from_utf8_lossy(&first_upg.stderr)
        );
        assert!(
            fs::read_link(journal_upg.join(".claude/skills/journal"))
                .unwrap()
                .to_string_lossy()
                .contains("2.0.123-aaaaaaaaaaaa/share/solstone/talent/journal")
        );

        fs::remove_file(prefix.join("current")).unwrap();
        symlink("versions/2.0.124-bbbbbbbbbbbb", prefix.join("current")).unwrap();
        fs::remove_dir_all(&v1).unwrap();
        let second_upg = run_setup_real_skills(
            &v2.join("bin/journal"),
            &home_upg,
            &journal_upg,
            None,
            &["--accept-existing-journal"],
        );
        assert!(
            second_upg.status.success(),
            "second versioned setup failed: {}",
            String::from_utf8_lossy(&second_upg.stderr)
        );
        for rel in [
            ".claude/skills/journal",
            ".claude/skills/solstone",
            ".agents/skills/journal",
            ".agents/skills/solstone",
        ] {
            let target = fs::read_link(journal_upg.join(rel)).unwrap();
            assert!(
                target
                    .to_string_lossy()
                    .contains("2.0.124-bbbbbbbbbbbb/share/solstone/talent/"),
                "expected {rel} to upgrade to v2 after pruning v1, got {}",
                target.display()
            );
        }
    }
}
