// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which ended approvals keep the journal and which let go of it. Each runs in
//! its own worker, as from a page. Only the program its child runs is a script.

use serde_json::{Value, json};
use solstone_core_backup::archive_readback::scripted::{REPOSITORY_ID, ScriptedRestic};
use solstone_core_backup::bounded_child::lose_next_child;
use solstone_core_backup::{Destination, generate_and_store_keys, set_destination, set_enabled};
use solstone_core_journal_io::activity_obligations::observe_obligations;
use solstone_core_journal_io::media::retire_orphan_root_carriers;
use solstone_core_retention::remove_marked::recover_interrupted_removals;
use solstone_core_retention::restore_intent::recover_abandoned_restores;

use super::*;

const RAW: &[u8] = b"synthetic original";

/// A journal with one recording that is in the scripted backup, offered and
/// about to be approved.
struct Approving {
    restic: ScriptedRestic,
    deps: crate::BackupWebDeps,
    root: Arc<JournalRoot>,
    context: ReviewContext,
    segment: PathBuf,
    journal: tempfile::TempDir,
    _folder: tempfile::TempDir,
}

impl Approving {
    fn new(names: &[&str]) -> Self {
        use sha2::{Digest, Sha256};
        let folder = tempfile::tempdir().unwrap();
        let journal = tempfile::tempdir().unwrap();
        let destination = Destination {
            repository: "s3:bucket/prefix".into(),
            backend: "s3".into(),
            credentials: json!({"access_key_id":"ACCESS","secret_access_key":"SECRET"})
                .as_object()
                .unwrap()
                .clone(),
        };
        set_destination(journal.path(), &destination).unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        set_enabled(journal.path(), true).unwrap();
        fs::create_dir_all(journal.path().join("health")).unwrap();
        let config = journal.path().join("config/journal.json");
        let mut settings: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
        settings["retention"] = json!({"raw_media":"days","raw_media_days":30});
        settings["backup"]["offload"] = json!({"enabled":true,"floor_bytes":7});
        fs::write(&config, serde_json::to_vec(&settings).unwrap()).unwrap();

        let source = folder.path().join("audio.flac");
        fs::write(&source, RAW).unwrap();
        let input = Input {
            mode: Cut::Complete,
            journal: journal.path().to_path_buf(),
            restic_path: PathBuf::new(),
            repository_id: REPOSITORY_ID.into(),
            snapshot_id: "b".repeat(64),
            archive_path: source.to_string_lossy().into_owned(),
            bytes: RAW.len() as u64,
            sha256: format!("{:x}", Sha256::digest(RAW)),
        };
        let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
        let (mark, segment) = seed_files(&input, &root, names);
        let restic = ScriptedRestic::place(folder.path()).unwrap();
        let stored = mark.offload.as_ref().unwrap().proof.files.iter();
        let stored = stored.map(|file| (file.archive_path.as_str(), RAW));
        restic
            .store(&input.snapshot_id, &stored.collect::<Vec<_>>())
            .unwrap();
        let context = read_review_context(&root, std::slice::from_ref(&mark.id)).unwrap();
        let mut deps = crate::BackupWebDeps::new(journal.path().to_path_buf());
        deps.clock = Arc::new(LiveClock(Instant::now()));
        deps.executable = journal.path().join("missing/bin/solstone");
        Self {
            restic,
            deps,
            root,
            context,
            segment,
            journal,
            _folder: folder,
        }
    }

    fn approve(&self, control: DispatchControl) -> String {
        DISPATCH.with(|dispatch| {
            *dispatch.borrow_mut() = DispatchControl {
                restic: Some(self.restic.program().to_owned()),
                ..control
            }
        });
        let today = jiff::civil::date(2026, 10, 11);
        let now = Offset::UTC.to_timestamp(today.at(12, 0, 0, 0)).unwrap();
        let started = start(&self.deps, self.context.clone(), today, now).unwrap();
        join_pending(&self.deps.operations);
        started.generation
    }

    fn ended(&self, generation: &str) -> ApprovalStatus {
        let ended = status(&self.deps.operations, generation).unwrap();
        assert!(ended.worker_settled, "{ended:?}");
        ended
    }

    /// The journal takes the next job. No page waits for this one, and one
    /// that asks still gets its answer until then.
    fn assert_over(&self, generation: &str) {
        let slot = &self.deps.operations;
        let ended = self.ended(generation);
        assert_eq!(running(slot), None, "{ended:?}");
        assert!(!operation::is_busy(slot), "{ended:?}");
        self.assert_next_job_clears_up();
        assert!(TeardownLease::try_acquire(Arc::clone(&self.root)).is_ok());
        assert!(response(slot, generation).unwrap().status().is_success());
        assert!(cancel_response(slot, generation).is_err());
        let again = self.ended(generation);
        assert_eq!((again.state, again.report), (ended.state, ended.report));
        assert!(operation::begin(slot, "enable", None, None, None).is_ok());
        assert!(status(slot, generation).is_err());
    }

    /// The next job takes the lock and looks for what an ended one left before
    /// it creates anything. All of it goes the first time, and nothing is left
    /// that would refuse a job.
    fn assert_next_job_clears_up(&self) {
        for again in [false, true] {
            let lease = ActivityLease::try_acquire(Arc::clone(&self.root)).unwrap();
            let removals = recover_interrupted_removals(&lease).unwrap();
            assert!(
                removals.iter().all(|removal| removal.outcome.is_ok()),
                "{removals:?}"
            );
            let restores = recover_abandoned_restores(&lease).unwrap();
            assert!(
                restores.iter().all(|restore| restore.outcome.is_ok()),
                "{restores:?}"
            );
            let folders = retire_orphan_root_carriers(&lease).unwrap();
            let left = observe_obligations(&self.root).unwrap();
            assert!(left.entries().is_empty(), "{left:?}");
            if again {
                assert_eq!((removals.len(), restores.len(), folders), (0, 0, 0));
            }
        }
    }

    /// Nothing else gets the journal, and a page that opens now has to know.
    fn assert_held(&self, generation: &str) {
        let slot = &self.deps.operations;
        assert!(!self.ended(generation).let_go);
        assert_eq!(running(slot).as_deref(), Some(generation));
        assert!(response(slot, generation).unwrap().status().is_success());
        blocked(slot, &self.root, &Arc::clone(&self.deps.clock));
    }

    fn append_restore_of(&self, name: &str) -> impl FnOnce() -> std::io::Result<()> + use<> {
        let line = codec::Event::RestoreV2 {
            schema_version: 2,
            time: 2,
            day: "20261009".into(),
            stream: "_default".into(),
            segment: "120000_60".into(),
            operation_id: "restore".into(),
            files: vec![solstone_core_retention::archive_catalog::RestoreFileV2 {
                witness_id: format!("synthetic-worker-witness-{name}"),
                name: name.into(),
                disposition:
                    solstone_core_retention::archive_catalog::RestoreDisposition::Published,
            }],
        };
        let ledger = self.journal.path().join("health/offload/20261009.jsonl");
        move || {
            solstone_core_journal_io::append_jsonl(&ledger, &line).unwrap();
            Ok(())
        }
    }
}

fn fault(
    primitive: MediaPrimitive,
    nth: usize,
    fault: impl FnOnce() -> std::io::Result<()> + Send + 'static,
) -> DispatchControl {
    DispatchControl {
        fault: Some((primitive, nth, Box::new(fault))),
        ..Default::default()
    }
}

fn refused() -> std::io::Result<()> {
    Err(std::io::Error::from_raw_os_error(5))
}

/// What left, and what didn't with whether it was gone already.
fn told(ended: &ApprovalStatus) -> (Vec<String>, Vec<(String, bool)>) {
    let report = ended.report.as_ref().unwrap();
    let name = |path: &Value| {
        path.as_str()
            .unwrap()
            .rsplit('/')
            .next()
            .unwrap()
            .to_owned()
    };
    let gone = report["already_gone"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let row = &report["outcome"]["targets"][0];
    let removed = row["removed"]
        .as_array()
        .unwrap()
        .iter()
        .map(name)
        .collect();
    let left = row["not_removed"].as_array().unwrap().iter();
    let left = left.map(|item| (name(&item["entry"]), gone.contains(&item["entry"])));
    (removed, left.collect())
}

#[test]
fn an_approval_that_removed_everything_is_over() {
    let approving = Approving::new(&["audio.flac", "second.flac"]);
    let generation = approving.approve(DispatchControl::default());
    let ended = approving.ended(&generation);
    assert_eq!(ended.state, ApprovalState::Completed, "{ended:?}");
    assert!(!ended.let_go);
    let both = vec!["audio.flac".to_owned(), "second.flac".to_owned()];
    assert_eq!(told(&ended), (both, vec![]));
    assert_eq!(approving.restic.ran("dump"), 2);
    approving.assert_over(&generation);
}

#[test]
fn an_original_that_was_gone_before_ends_the_approval() {
    for others in [&[][..], &["second.flac"][..]] {
        let approving = Approving::new(&[&["audio.flac"][..], others].concat());
        fs::remove_file(approving.segment.join("audio.flac")).unwrap();
        let generation = approving.approve(DispatchControl::default());
        let ended = approving.ended(&generation);
        assert_eq!(ended.state, ApprovalState::Completed, "{ended:?}");
        assert!(!ended.let_go);
        let others = others.iter().map(|name| (*name).to_owned()).collect();
        let gone = vec![("audio.flac".to_owned(), true)];
        assert_eq!(told(&ended), (others, gone));
        approving.assert_over(&generation);
    }
}

/// A bring-back is recorded while the first one goes: the second stays.
#[test]
fn an_original_kept_for_a_known_reason_ends_the_approval() {
    let approving = Approving::new(&["audio.flac", "second.flac"]);
    let record = approving.append_restore_of("second.flac");
    let generation = approving.approve(fault(MediaPrimitive::RemovalCompletion, 1, record));
    let ended = approving.ended(&generation);
    assert_eq!(ended.state, ApprovalState::Completed, "{ended:?}");
    assert!(!ended.let_go);
    assert_eq!(told(&ended).0, ["audio.flac"]);
    assert!(told(&ended).1.iter().all(|(_, gone)| !gone), "{ended:?}");
    assert!(!ended.report.as_ref().unwrap()["refusal"].is_null());
    assert!(!approving.segment.join("audio.flac").exists());
    assert_eq!(
        fs::read(approving.segment.join("second.flac")).unwrap(),
        RAW
    );
    approving.assert_over(&generation);
}

#[test]
fn an_uncertain_approval_lets_go_and_keeps_its_answer() {
    type Case = (&'static str, bool, fn(&Approving) -> DispatchControl);
    let cases: [Case; 7] = [
        ("its event isn't written", true, |approving| {
            fs::create_dir(approving.segment.join("events.jsonl")).unwrap();
            DispatchControl::default()
        }),
        ("the list changed meanwhile", true, |approving| {
            let list = approving.journal.path().join("health/retention-marks.json");
            let mut changed: Value = serde_json::from_slice(&fs::read(&list).unwrap()).unwrap();
            for mark in changed["marks"].as_object_mut().unwrap().values_mut() {
                mark["marked_at"] = json!("2026-10-09T13:00:00Z");
            }
            fault(MediaPrimitive::RemovalCompletion, 1, move || {
                fs::write(list, serde_json::to_vec(&changed).unwrap())
            })
        }),
        ("a copy it read back stays", false, |_| {
            fault(MediaPrimitive::StageUnlink, 1, refused)
        }),
        ("its folder at the root stays", true, |_| {
            fault(MediaPrimitive::CarrierRetirementRootSync, 1, refused)
        }),
        ("it's stopped after the last write", true, |_| {
            DispatchControl {
                cut: Some(Cut::CancelBeforeFinish),
                ..Default::default()
            }
        }),
        (
            "the backup tool changed before a read",
            false,
            |approving| {
                replace_tool(approving, "cat");
                DispatchControl::default()
            },
        ),
        ("the backup tool changed in a read", false, |approving| {
            replace_tool(approving, "dump");
            DispatchControl::default()
        }),
    ];
    for (name, removes, prepare) in cases {
        let approving = Approving::new(&["audio.flac"]);
        let generation = approving.approve(prepare(&approving));
        let ended = approving.ended(&generation);
        assert_eq!(ended.state, ApprovalState::Held, "{name}: {ended:?}");
        assert!(ended.let_go, "{name}: {ended:?}");
        assert!(ended.report.is_some(), "{name}");
        assert_ne!(ended.actor_phase.as_deref(), Some("done"), "{name}");
        let original = approving.segment.join("audio.flac");
        assert_eq!(!original.exists(), removes, "{name}: {ended:?}");
        approving.assert_over(&generation);
    }
}

/// The same before anything was read or removed.
#[test]
fn an_approval_that_ended_before_its_work_lets_go() {
    type Case = (
        &'static str,
        ApprovalState,
        fn(&Approving) -> DispatchControl,
    );
    let cases: [Case; 3] = [
        (
            "stopped, and the backup tool changed",
            ApprovalState::Held,
            |approving| {
                let tool = approving.restic.program().to_owned();
                DispatchControl {
                    opened: Some(Box::new(move |slot| {
                        cancel(slot);
                        let newer = tool.with_extension("newer");
                        fs::copy(&tool, &newer).unwrap();
                        fs::rename(newer, tool).unwrap();
                    })),
                    ..Default::default()
                }
            },
        ),
        (
            "stopped, and its folder at the root stays",
            ApprovalState::Unknown,
            |_| DispatchControl {
                opened: Some(Box::new(cancel)),
                ..fault(MediaPrimitive::CarrierRetirementRootSync, 1, refused)
            },
        ),
        (
            "the settings can't be read, and its folder at the root stays",
            ApprovalState::Held,
            |approving| {
                fs::write(approving.journal.path().join("config/journal.json"), "{").unwrap();
                fault(MediaPrimitive::CarrierRetirementRootSync, 1, refused)
            },
        ),
    ];
    for (name, state, prepare) in cases {
        let approving = Approving::new(&["audio.flac"]);
        let generation = approving.approve(prepare(&approving));
        let ended = approving.ended(&generation);
        assert_eq!(ended.state, state, "{name}: {ended:?}");
        assert!(ended.let_go, "{name}: {ended:?}");
        assert_eq!(ended.actor_phase.as_deref(), Some("error"), "{name}");
        assert_eq!(approving.restic.ran("dump"), 0, "{name}");
        assert!(approving.segment.join("audio.flac").exists(), "{name}");
        approving.assert_over(&generation);
    }
}

/// As when the app is updated right then.
fn replace_tool(approving: &Approving, during: &str) {
    let shell = "cp \"$here/restic\" \"$here/newer\" && mv \"$here/newer\" \"$here/restic\"";
    approving.restic.during(during, 1, shell).unwrap();
}

/// One that may still have a child or thread at work, or whose lock is no
/// longer the one it took, is the only reason to keep the journal.
#[test]
fn an_approval_that_may_still_be_at_work_keeps_the_journal() {
    // The first folder is the approval's own, the second the read's: a child
    // that opens the backup, then one that reads from it.
    for folder in [1, 2] {
        let approving = Approving::new(&["audio.flac"]);
        let generation = approving.approve(fault(MediaPrimitive::StageCreated, folder, || {
            lose_next_child();
            Ok(())
        }));
        let ended = approving.ended(&generation);
        assert_eq!(ended.state, ApprovalState::Held, "{folder}: {ended:?}");
        assert!(approving.segment.join("audio.flac").exists());
        approving.assert_held(&generation);
    }

    // While it removes, and at its very end.
    let panics = || -> std::io::Result<()> { panic!("while its folder at the root goes") };
    for control in [
        DispatchControl {
            cut: Some(Cut::ActorPanic),
            ..Default::default()
        },
        fault(MediaPrimitive::CarrierRetirementRootSync, 1, panics),
    ] {
        let approving = Approving::new(&["audio.flac"]);
        let generation = approving.approve(control);
        assert_eq!(approving.ended(&generation).state, ApprovalState::Unknown);
        approving.assert_held(&generation);
    }

    let approving = Approving::new(&["audio.flac"]);
    let generation = approving.approve(fault(
        MediaPrimitive::CarrierRetirementRootSync,
        1,
        displace_lock(approving.journal.path()),
    ));
    let slot = &approving.deps.operations;
    assert!(!approving.ended(&generation).let_go);
    assert_eq!(running(slot), Some(generation));
    assert!(operation::is_busy(slot));

    // The same without a backup check.
    let (journal, root, marks) = policy_fixture(&["audio.flac"], false);
    DISPATCH.with(|dispatch| {
        *dispatch.borrow_mut() = fault(
            MediaPrimitive::CarrierRetirementRootSync,
            1,
            displace_lock(journal.path()),
        );
    });
    let (deps, started) = policy_start(&journal, &root, &marks);
    let generation = started.unwrap().generation;
    let ended = status(&deps.operations, &generation).unwrap();
    assert_eq!(ended.state, ApprovalState::Held, "{ended:?}");
    assert!(!ended.let_go);
    assert_eq!(running(&deps.operations), Some(generation));
    assert!(operation::is_busy(&deps.operations));
}

fn displace_lock(journal: &std::path::Path) -> impl FnOnce() -> std::io::Result<()> + use<> {
    let journal = journal.to_owned();
    move || {
        fs::rename(
            journal.join("backup-activity.lock"),
            journal.join("taken-away"),
        )
        .unwrap();
        refused()
    }
}

/// A return nobody waits for any more is kept, and says nothing for its
/// successor.
#[test]
fn an_approval_that_was_replaced_never_lets_go() {
    let approving = Approving::new(&["audio.flac"]);
    let generation = approving.approve(DispatchControl {
        cut: Some(Cut::Stale),
        ..Default::default()
    });
    let slot = &approving.deps.operations;
    assert!(status(slot, &generation).is_err());
    assert_eq!(slot.lock().unwrap().archive.retained().count(), 1);
    blocked(slot, &approving.root, &Arc::clone(&approving.deps.clock));
}
