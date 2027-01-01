// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The one pack Korean, Vietnamese and Arabic share on Linux and Windows, made out of the files of
//! the two it replaces.
//!
//! As after a real update, the speech program the new pack runs in isn't there yet. It has an
//! origin of its own, so every request the first one sees is for a pack.

use super::*;

const NEW: &str = sp::COHERE_NANO_EXT_FAMILY_ID;
const OLD: [&str; 2] = [sp::KO_NANO_EXT_FAMILY_ID, sp::VI_NANO_EXT_FAMILY_ID];
const TARGETS: [(&str, &str); 4] = [
    ("linux", "x86_64"),
    ("linux", "aarch64"),
    ("windows", "x86_64"),
    ("windows", "aarch64"),
];
const UNMETERED: sp::MeteredConnectionState = sp::MeteredConnectionState::Unmetered;

struct Pc {
    host: Mac,
    target: (&'static str, &'static str),
    pin: SpeechComponentPin,
    programs: MiniOriginServer,
}

impl Pc {
    fn new() -> Self {
        Self::on(TARGETS[0])
    }

    fn on(target: (&'static str, &'static str)) -> Self {
        let (pin, key, archive, ..) = build_versioned_component_archive_and_pin(
            "v4",
            vec![wire::AdapterKind::SherpaCohereV1],
        );
        Self {
            host: Mac::new(),
            target,
            pin,
            programs: MiniOriginServer::start(BTreeMap::from([(key, archive)]), false),
        }
    }

    fn build(&self, journal: &Path, network: sp::MeteredConnectionState, free: u64) -> Service {
        let probe = probe_with_loopback(
            &self.host.data_root(),
            self.pin.clone(),
            &self.programs.base_url,
        );
        self.host.service(
            journal,
            ReleaseCatalog::for_target(self.target.0, self.target.1),
            Arc::into_inner(probe),
            network,
            free,
        )
    }

    /// Start the new build, let it finish what it began, and stop it.
    fn start_on(
        &self,
        journal: &Path,
        network: sp::MeteredConnectionState,
        free: u64,
    ) -> (Service, SpeechPackReconcileReport) {
        let service = self.build(journal, network, free);
        let report = reconcile(&service);
        settle(&service);
        (service, report)
    }

    fn start(&self, journal: &Path) -> (Service, SpeechPackReconcileReport) {
        self.start_on(journal, UNMETERED, PLENTY)
    }

    fn has(&self, family_id: &str) -> bool {
        self.host.generation(family_id).exists()
    }

    fn claims(&self, service: &Service) -> sp::policy::JournalClaimRecord {
        sp::policy::read_state_read_only(&self.host.paths())
            .unwrap()
            .journal(service.scope())
            .cloned()
            .unwrap_or_default()
    }

    /// This journal has exactly `languages`, installed on the new pack and waiting for nothing.
    fn assert_on_new_pack(&self, service: &Service, languages: &[&str], case: &str) {
        let journal = self.claims(service);
        let on: Vec<_> = journal.claims.keys().map(String::as_str).collect();
        assert_eq!(on, languages, "{case}");
        for (language, claim) in &journal.claims {
            assert_eq!(claim.family_id, NEW, "{case}: {language}");
            assert_eq!(claim.pending_target_digest, None, "{case}: {language}");
        }
        assert_eq!(journal.families.keys().collect::<Vec<_>>(), [NEW], "{case}");
        // Kept as its predecessor, an old pack would never be cleared.
        assert!(journal.families[NEW].predecessor.is_none(), "{case}");
        let pack = self.host.packs[NEW].to_artifact_generation().unwrap();
        assert!(pack.is_sealed(&self.host.generation(NEW)), "{case}");
    }

    /// The new pack is all that is left, and no pack was asked for since `requests`.
    fn assert_moved(&self, service: &Service, languages: &[&str], requests: usize, case: &str) {
        self.assert_on_new_pack(service, languages, case);
        assert!(
            !OLD.iter().any(|old| self.has(old)),
            "{case}: old pack left"
        );
        assert_eq!(self.host.origin.requests(), requests, "{case}");
    }

    /// A recording in `language` brings the program, and then the words.
    fn assert_works_once_the_program_is_here(&self, service: &Service, language: &str) {
        service.ensure_demand(&demand(service, language), "recording");
        settle(service);
        assert_ready(service, language, "with the program");
    }
}

#[test]
fn an_installed_pack_moves_over_with_nothing_to_download() {
    for target in TARGETS {
        for languages in [vec!["ko"], vec!["vi"], vec!["ko", "vi"]] {
            let case = format!("{target:?} {languages:?}");
            let pc = Pc::on(target);
            let journal = pc.host.journal("j", KO);
            for language in &languages {
                pc.host.install_old(&journal, language);
            }
            let requests = pc.host.origin.requests();

            let (service, report) = pc.start(&journal);
            assert!(report.left_superseded_pack, "{case}");
            assert_eq!(report.superseded_pack_error, None, "{case}");
            assert!(!service.has_pending_retry_or_wake(), "{case}");
            pc.assert_moved(&service, &languages, requests, &case);
            assert_eq!(pc.programs.requests(), 0, "{case}");

            for language in &languages {
                pc.assert_works_once_the_program_is_here(&service, language);
            }
            assert_eq!(pc.programs.requests(), 1, "{case}");

            let (service, report) = pc.start(&journal);
            assert!(!report.left_superseded_pack, "{case}");
            pc.assert_moved(&service, &languages, requests, &case);
        }
    }
}

#[test]
fn a_language_added_to_the_pack_needs_no_new_files() {
    for target in TARGETS {
        let mut pc = Pc::on(target);
        let compiled = pc.host.packs.clone();
        pc.host.with_only_korean_and_vietnamese();
        let journal = pc.host.journal("j", KO);
        let (service, _) = pc.start(&journal);
        install(&service, "ko");
        pc.assert_works_once_the_program_is_here(&service, "ko");
        let pack = pc.host.generation(NEW);
        let (before, requests) = (written(&pack), pc.host.origin.requests());

        pc.host.packs = compiled;
        let (service, report) = pc.start(&journal);
        assert!(!report.left_superseded_pack, "{target:?}");
        let origin = &pc.host.origin;
        assert_added_language_needs_no_files(&service, &pack, &before, origin, requests);
        assert_eq!(pc.programs.requests(), 1, "{target:?}");
    }
}

#[test]
fn a_recording_that_was_waiting_gets_its_words() {
    let pc = Pc::new();
    // The first journal still has to fetch the program. For the second it is already here.
    for (name, programs) in [("first", 1), ("second", 1)] {
        let journal = pc.host.journal(name, KO);
        pc.host.install_old(&journal, "ko");
        seed_waiting_intent(&journal, "audio.wav", "ko");
        let (requests, wakes) = (pc.host.origin.requests(), pc.host.wakes.count());
        let (service, _) = pc.start(&journal);
        assert_ready(&service, "ko", name);
        assert_eq!(pc.host.wakes.count(), wakes + 1, "{name}");
        assert_eq!(pc.host.origin.requests(), requests, "{name}");
        assert_eq!(pc.programs.requests(), programs, "{name}");
    }
}

#[test]
fn the_move_waits_for_no_setting_connection_or_space() {
    let metered = sp::MeteredConnectionState::Metered;
    for (case, config, network, free) in [
        ("downloads off", KO_MANUAL, UNMETERED, PLENTY),
        ("processed elsewhere", KO_HOSTED, UNMETERED, PLENTY),
        ("metered", KO, metered, PLENTY),
        ("disk full", KO, UNMETERED, 0),
    ] {
        let pc = Pc::new();
        let journal = pc.host.journal("j", KO);
        pc.host.install_old(&journal, "ko");
        setup_journal(&journal, Some(config));
        let requests = pc.host.origin.requests();

        let (service, _) = pc.start_on(&journal, network, free);
        pc.assert_moved(&service, &["ko"], requests, case);
        assert_eq!(pc.programs.requests(), 0, "{case}");
        assert!(!service.has_pending_retry_or_wake(), "{case}");

        // With downloads off, the owner's own install needs only the program.
        if config == KO_MANUAL {
            install(&service, "ko");
            settle(&service);
            assert_ready(&service, "ko", case);
            assert_eq!(pc.host.origin.requests(), requests, "{case}");
        }
    }
}

/// While this is held, `path` is there and can't be read.
struct ReadRefused {
    #[cfg(unix)]
    path: PathBuf,
    #[cfg(windows)]
    _held: fs::File,
}

impl ReadRefused {
    /// `None` when running as root: the mode can't stop a read.
    #[cfg(unix)]
    fn new(path: PathBuf) -> Option<Self> {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let refused = Self { path };
        fs::File::open(&refused.path).is_err().then_some(refused)
    }

    #[cfg(windows)]
    fn new(path: PathBuf) -> Option<Self> {
        use std::os::windows::fs::OpenOptionsExt;
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&path);
        let _held = held.unwrap();
        assert!(fs::File::open(&path).is_err());
        Some(Self { _held })
    }
}

#[cfg(unix)]
impl Drop for ReadRefused {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.path, fs::Permissions::from_mode(0o644)).unwrap();
    }
}

#[test]
fn a_file_that_cannot_be_read_just_now_puts_the_move_off() {
    for file in ["model.weights", "tokens.txt", ".generation.json"] {
        let pc = Pc::new();
        let journal = pc.host.journal("j", KO);
        pc.host.install_old(&journal, "ko");
        let requests = pc.host.origin.requests();

        let Some(refused) = ReadRefused::new(pc.host.generation(OLD[0]).join(file)) else {
            return;
        };
        let before = pc.claims(&pc.build(&journal, UNMETERED, PLENTY));
        let (service, report) = pc.start(&journal);
        assert_eq!(report.superseded_pack_error, Some("io_error"), "{file}");
        assert_eq!(pc.claims(&service), before, "{file}");
        drop(refused);
        assert!(pc.has(OLD[0]), "{file}");
        assert!(!pc.host.generation(NEW).join(".generation.json").exists());

        // No restart needed: the next pass moves it, and clears the old pack too.
        assert_eq!(reconcile(&service).superseded_pack_error, None, "{file}");
        settle(&service);
        pc.assert_moved(&service, &["ko"], requests, file);
    }
}

#[test]
fn settings_that_cannot_be_read_put_the_move_off() {
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.install_old(&journal, "ko");
    let service = pc.build(&journal, UNMETERED, PLENTY);
    setup_journal(&journal, Some("{"));
    let owner = begin_target_use(&journal).unwrap();
    let superseded = superseded_families(&service);
    // Read again a moment later they may be fine, so "nothing to keep" would be a guess.
    assert!(seal_replacement_packs(&service, owner.root().as_ref(), &superseded).is_err());
    assert!(pc.has(OLD[0]));
}

#[test]
fn no_cleanup_takes_an_installed_pack_whose_move_was_put_off() {
    let mut pc = Pc::new();
    pc.host.hard_links = false;
    let config =
        r#"{"transcribe":{"language":"ko","speech_packs":{"suppressed_languages":["vi"]}}}"#;
    let (journal, other) = (pc.host.journal("j", KO), pc.host.journal("other", KO));
    pc.host.install_old(&journal, "vi");
    let old = pc.host.install_old(&journal, "ko");
    ask_for_new_pack(&pc, &old);
    setup_journal(&journal, Some(config));
    let requests = pc.host.origin.requests();

    // This journal's own, when it removes the language that was turned off.
    let (service, report) = pc.start_on(&journal, UNMETERED, 0);
    assert_eq!(report.superseded_pack_error, Some("low_disk"));
    assert_eq!(report.removed_suppressed_claims, 1);
    assert!(pc.has(OLD[0]) && !pc.has(OLD[1]));
    // Another journal's.
    let other = pc.build(&other, UNMETERED, PLENTY);
    other.manager().gc().unwrap();
    assert!(pc.has(OLD[0]));

    // A failed download drops the claim that asked for it. The old pack is still installed.
    sp::policy::update_state(&pc.host.paths(), |state| {
        state.journal_mut(service.scope()).claims.clear();
        Ok(())
    })
    .unwrap();
    other.manager().gc().unwrap();
    assert!(pc.has(OLD[0]));
    let (service, _) = pc.start(&journal);
    pc.assert_moved(&service, &["ko"], requests, "put off");
}

#[test]
fn a_broken_new_pack_is_mended_without_losing_its_good_files() {
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.install_old(&journal, "ko");
    let service = pc.build(&journal, UNMETERED, PLENTY);
    drop(service.manager().seal_from_installed(NEW).unwrap());
    // The new pack lost a small file, and the only other model here is damaged.
    fs::remove_file(pc.host.generation(NEW).join("tokens.txt")).unwrap();
    let model = pc.host.generation(OLD[0]).join("model.weights");
    let size = fs::metadata(&model).unwrap().len() as usize;
    fs::remove_file(&model).unwrap();
    fs::write(&model, vec![b'x'; size]).unwrap();
    let requests = pc.host.origin.requests();

    let (service, _) = pc.start(&journal);
    pc.assert_on_new_pack(&service, &["ko"], "mended");
    assert_eq!(pc.host.origin.requests(), requests);
}

#[test]
fn a_damaged_new_pack_is_never_taken_for_a_good_one() {
    let damage = |pc: &Pc, family_id: &str| {
        let model = pc.host.generation(family_id).join("model.weights");
        let size = fs::metadata(&model).unwrap().len() as usize;
        fs::remove_file(&model).unwrap();
        fs::write(&model, vec![b'x'; size]).unwrap();
    };
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.install_old(&journal, "ko");
    let service = pc.build(&journal, UNMETERED, PLENTY);
    drop(service.manager().seal_from_installed(NEW).unwrap());
    let requests = pc.host.origin.requests();

    // Every name and size is right, and the old pack still has the good model.
    damage(&pc, NEW);
    let (service, _) = pc.start(&journal);
    pc.assert_moved(&service, &["ko"], requests, "mended");

    // The new pack lost its model, and the old one's is damaged: it must not end up there.
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.install_old(&journal, "ko");
    let service = pc.build(&journal, UNMETERED, PLENTY);
    drop(service.manager().seal_from_installed(NEW).unwrap());
    let model = pc.host.generation(NEW).join("model.weights");
    fs::remove_file(&model).unwrap();
    damage(&pc, OLD[0]);
    for _ in 0..2 {
        assert!(
            service
                .manager()
                .seal_from_installed(NEW)
                .unwrap()
                .is_none()
        );
        assert!(!model.exists());
    }
}

#[test]
fn without_hard_links_it_copies_once_there_is_room() {
    for asked_first in [false, true] {
        let mut pc = Pc::new();
        pc.host.hard_links = false;
        let journal = pc.host.journal("j", KO);
        let old = pc.host.install_old(&journal, "ko");
        if asked_first {
            ask_for_new_pack(&pc, &old);
        }
        let requests = pc.host.origin.requests();

        let before = pc.claims(&pc.build(&journal, UNMETERED, 0));
        let (service, report) = pc.start_on(&journal, UNMETERED, 0);
        assert_eq!(report.superseded_pack_error, Some("low_disk"));
        assert_eq!(pc.claims(&service), before);
        assert!(pc.has(OLD[0]) && !pc.has(NEW));
        assert_eq!(pc.host.origin.requests(), requests);
        assert_eq!(pc.programs.requests(), 0);

        let (service, _) = pc.start(&journal);
        pc.assert_moved(&service, &["ko"], requests, "with room");
    }
}

/// What a recording made before the first start's move leaves: the language's claim asks for the
/// new pack, and only the old pack's record says that it is here.
fn ask_for_new_pack(pc: &Pc, service: &Service) {
    let digest = pc.host.packs[NEW].descriptor_digest();
    sp::policy::update_state(&pc.host.paths(), |state| {
        let journal = state.journal_mut(service.scope());
        let claim = journal.claims.get_mut("ko").unwrap();
        claim.family_id = NEW.to_owned();
        claim.profile_id = sp::COHERE_NANO_EXT_R1_KO_PROFILE_ID.to_owned();
        claim.pending_target_digest = Some(digest.clone());
        claim.activated_generation_digest = None;
        journal.families.entry(NEW.to_owned()).or_default();
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_recording_that_asks_first_does_not_cost_the_model() {
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    let old = pc.host.install_old(&journal, "ko");
    ask_for_new_pack(&pc, &old);
    let requests = pc.host.origin.requests();
    let (service, _) = pc.start(&journal);
    pc.assert_moved(&service, &["ko"], requests, "asked first");
}

#[test]
fn a_damaged_model_is_fetched_and_never_carried_over() {
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.install_old(&journal, "ko");
    let model = pc.host.generation(OLD[0]).join("model.weights");
    let damaged = vec![b'x'; fs::metadata(&model).unwrap().len() as usize];
    fs::write(&model, &damaged).unwrap();
    let before = pc.host.origin.requests();

    let (service, _) = pc.start(&journal);
    pc.assert_on_new_pack(&service, &["ko"], "damaged");
    assert_ready(&service, "ko", "damaged");
    let requested = &pc.host.origin.requested()[before..];
    assert!(requested.contains(&"assets/speech-cohere-nano-ext/r1/model.weights".to_owned()));
    assert!(
        requested
            .iter()
            .all(|key| key.starts_with("assets/speech-cohere-nano-ext/"))
    );
}

#[test]
fn a_move_cut_short_finishes_at_the_next_start() {
    type Cut = fn(&Pc, &Service);
    let cuts: [(&str, Cut); 2] = [
        ("before sealing", |pc, _| {
            let unsealed = pc.host.generation(NEW);
            fs::create_dir_all(&unsealed).unwrap();
            // A file that was being copied, one being written, and the record being published.
            for name in ["model.weights", "tokens.txt", "_tmp_generation.json_1.tmp"] {
                fs::write(unsealed.join(name), b"cut short").unwrap();
            }
        }),
        ("before the claim", |pc, service| {
            assert!(
                service
                    .manager()
                    .seal_from_installed(NEW)
                    .unwrap()
                    .is_some()
            );
            assert!(pc.has(NEW));
        }),
    ];
    for (case, cut) in cuts {
        let pc = Pc::new();
        let journal = pc.host.journal("j", KO);
        pc.host.install_old(&journal, "ko");
        cut(&pc, &pc.build(&journal, UNMETERED, PLENTY));
        let requests = pc.host.origin.requests();
        let (service, _) = pc.start(&journal);
        pc.assert_moved(&service, &["ko"], requests, case);
    }
}

#[test]
fn nothing_clears_the_new_pack_before_it_is_claimed() {
    // Another journal's cleanup.
    let pc = Pc::new();
    let (first, second) = (pc.host.journal("first", KO), pc.host.journal("second", KO));
    pc.host.install_old(&first, "ko");
    let other = pc.build(&second, UNMETERED, PLENTY);
    let lease = pc
        .build(&first, UNMETERED, PLENTY)
        .manager()
        .seal_from_installed(NEW)
        .unwrap();
    other.manager().gc().unwrap();
    assert!(pc.has(NEW) && pc.has(OLD[0]));
    drop(lease);
    other.manager().gc().unwrap();
    assert!(!pc.has(NEW) && pc.has(OLD[0]));

    // This journal's own, when it removes a language that was turned off.
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    for language in ["ko", "vi"] {
        pc.host.install_old(&journal, language);
    }
    let config =
        r#"{"transcribe":{"language":"ko","speech_packs":{"suppressed_languages":["vi"]}}}"#;
    setup_journal(&journal, Some(config));
    let requests = pc.host.origin.requests();
    let (service, report) = pc.start(&journal);
    assert_eq!(report.removed_suppressed_claims, 1);
    assert_eq!(report.superseded_pack_error, None);
    pc.assert_moved(&service, &["ko"], requests, "one turned off");
}

#[test]
fn a_language_turned_off_is_cleared_and_not_carried_over() {
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.install_old(&journal, "ko");
    turn_off(&journal, "ko");
    let requests = pc.host.origin.requests();
    let (service, _) = pc.start(&journal);
    assert!(pc.claims(&service).claims.is_empty());
    assert!(!pc.has(NEW) && !pc.has(OLD[0]));
    assert_eq!(pc.host.origin.requests(), requests);
}

#[test]
fn another_journal_keeps_the_old_pack_until_it_moves_too() {
    let pc = Pc::new();
    let (first, second) = (pc.host.journal("first", KO), pc.host.journal("second", KO));
    pc.host.install_old(&first, "ko");
    pc.host.install_old(&second, "ko");
    let requests = pc.host.origin.requests();

    let (service, _) = pc.start(&first);
    pc.assert_on_new_pack(&service, &["ko"], "first");
    assert!(pc.has(OLD[0]));
    assert_ready(&pc.host.old_build(&second), "ko", "second, not moved yet");

    let (service, _) = pc.start(&second);
    pc.assert_moved(&service, &["ko"], requests, "second");
}

#[test]
fn an_unfinished_download_carries_on_with_the_new_pack() {
    // With no pack here yet, what has arrived is kept.
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.interrupt_old(&journal, false);
    let arrived = pc.host.fetched_bytes();
    let (service, _) = pc.start_on(&journal, sp::MeteredConnectionState::Metered, PLENTY);
    assert!(service.has_pending_target_for_language("ko"));
    assert_eq!(pc.host.fetched_bytes(), arrived);
    let (service, _) = pc.start(&journal);
    pc.assert_on_new_pack(&service, &["ko"], "resumed");
    assert_ready(&service, "ko", "resumed");

    // With the other language's pack here, nothing more is needed.
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    pc.host.install_old(&journal, "ko");
    pc.host.origin.stalled.store(true, Ordering::Release);
    let old = pc.host.old_build(&journal);
    old.ensure_demand(&demand(&old, "vi"), "recording");
    pc.host.stop_mid_transfer(&old);
    assert!(old.has_pending_target_for_language("vi"));
    let requests = pc.host.origin.requests();
    let (service, _) = pc.start(&journal);
    pc.assert_moved(&service, &["ko", "vi"], requests, "one unfinished");
    assert_ready(&service, "vi", "one unfinished");
}

#[test]
fn settings_shows_one_model_shared_by_every_offered_language() {
    let pc = Pc::new();
    let journal = pc.host.journal("j", KO);
    let service = pc.build(&journal, UNMETERED, PLENTY);
    let config = read_journal_config(&journal).unwrap().config.unwrap();
    let packs = read_settings_speech_projections(
        &journal,
        Some(&config),
        service.catalog(),
        service.as_ref(),
        &HostedSpeechCapabilities::production_default(),
        pc.target.0,
        pc.target.1,
    )
    .speech_packs
    .unwrap();
    let tags = [
        "de", "el", "en-US", "es-419", "fr", "it", "nl", "pl", "pt", "ko", "vi", "ar",
    ];
    for tag in ["ko", "vi", "ar"] {
        let others: Vec<_> = tags.iter().filter(|other| **other != tag).collect();
        let rows = packs["packs"].as_array().unwrap();
        let row = rows.iter().find(|row| row["tag"] == tag).unwrap();
        assert_eq!(row["shared_with_offered_tags"], json!(others), "{row}");
    }
}
