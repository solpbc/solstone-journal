// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The one pack Korean, Vietnamese and Arabic share on Apple silicon, run by the helper that ships
//! with the app, and the way there from the two packs and the speech program it replaces.
//!
//! The packs keep their real names, paths and notices over tiny contents, and the origin serves
//! the old files too, so a request for one would succeed and be seen.

mod linux_and_windows;
mod own_language;

use super::*;
use crate::speech_routing::native_runtime::{NativeSpeechRuntimeProbe, SpeechComponentPin};
use crate::speech_routing::read_settings_speech_projections;
use solstone_core_journal_io::hold_shared_lock;
use std::time::SystemTime;

const KO: &str = r#"{"transcribe":{"language":"ko"}}"#;
const KO_MANUAL: &str =
    r#"{"transcribe":{"language":"ko","speech_packs":{"auto_download":false}}}"#;
const KO_HOSTED: &str =
    r#"{"transcribe":{"language":"ko","backend":"confidential"},"services":{"confidential":{}}}"#;
const PLENTY: u64 = 1024 * 1024 * 1024;

struct NoHardLinks;

impl sp::FileStageOps for NoHardLinks {
    fn hard_link(&self, _: &Path, _: &Path) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// A graph the readiness check accepts, as the encoder or decoder of the ONNX packs.
fn cohere_graph(role: &str, weights: u64) -> Vec<u8> {
    let mut graph = build_valid_onnx_graph("model.weights", weights, 14965, 8);
    for (key, value) in [
        ("model_type", "cohere-transcribe-2.0-nano"),
        ("graph_role", role),
    ] {
        // One more metadata entry: field 14, holding the key as field 1 and the value as field 2.
        graph.extend([14 << 3 | 2, (key.len() + value.len() + 4) as u8]);
        for (field, text) in [(1, key), (2, value)] {
            graph.extend([field << 3 | 2, text.len() as u8]);
            graph.extend(text.as_bytes());
        }
    }
    graph
}

struct Mac {
    tmp: TempDir,
    wakes: Arc<RecordingWakeSink>,
    hard_links: bool,
    packs: BTreeMap<&'static str, sp::FamilyDescriptor>,
    origin: MiniOriginServer,
}

type Service = Arc<LiveHostSpeechPackService>;

impl Mac {
    fn new() -> Self {
        let compiled = sp::SpeechPackCatalog::compiled().unwrap();
        let mut files = BTreeMap::new();
        let mut packs = BTreeMap::new();
        for family_id in [
            sp::KO_NANO_EXT_FAMILY_ID,
            sp::VI_NANO_EXT_FAMILY_ID,
            sp::COHERE_NANO_EXT_FAMILY_ID,
            sp::COHERE_NANO_COREML_FAMILY_ID,
        ] {
            let mut family = compiled.family(family_id).unwrap().clone();
            for member in &mut family.members {
                // The three ONNX packs hold the same files, apart from the Vietnamese one's labels.
                let onnx = family_id != sp::COHERE_NANO_COREML_FAMILY_ID;
                let shared = if onnx { "onnx" } else { family_id };
                let made = |name: &str| format!("{shared} {name}").repeat(40).into_bytes();
                let weights = made("model.weights").len() as u64;
                let body = match (member.role, family_id) {
                    (sp::MemberRole::EncoderGraph, _) if onnx => cohere_graph("encoder", weights),
                    (sp::MemberRole::DecoderGraph, _) if onnx => cohere_graph("decoder", weights),
                    (sp::MemberRole::Notice, _) => {
                        sp::SpeechPackCatalog::embedded_notice_bytes(family_id)
                            .unwrap()
                            .to_vec()
                    }
                    (sp::MemberRole::Tokenizer, sp::VI_NANO_EXT_FAMILY_ID) => {
                        b"<|en|> 1\n<|vi|> 2\n<|ko|> 3\n".to_vec()
                    }
                    (sp::MemberRole::Tokenizer, _) => b"<|en|> 1\n<|ko|> 2\n<|vi|> 3\n".to_vec(),
                    _ => made(&member.filename),
                };
                member.size_bytes = body.len() as u64;
                member.sha256 = sha256_hex(&body);
                files.insert(member.origin_key.clone(), body);
            }
            packs.insert(family_id, family);
        }
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("helper"), b"").unwrap();
        Self {
            tmp,
            wakes: Arc::new(RecordingWakeSink::new(false)),
            hard_links: true,
            packs,
            origin: MiniOriginServer::start(files, false),
        }
    }

    fn data_root(&self) -> PathBuf {
        self.tmp.path().join("data")
    }

    fn paths(&self) -> sp::SpeechPackPaths {
        sp::SpeechPackPaths::new(
            self.tmp.path().join("cache"),
            self.data_root().join("speech-packs"),
        )
    }

    fn journal(&self, name: &str, config: &str) -> PathBuf {
        let journal = self.tmp.path().join(name);
        setup_journal(&journal, Some(config));
        journal
    }

    fn probe(&self) -> NativeSpeechRuntimeProbe {
        NativeSpeechRuntimeProbe::unpinned(Some(self.data_root()))
            .with_bundled_helper(self.tmp.path().join("helper"))
            .with_retired_component(v3())
    }

    fn service(
        &self,
        journal: &Path,
        catalog: ReleaseCatalog,
        probe: Option<NativeSpeechRuntimeProbe>,
        network: sp::MeteredConnectionState,
        free: u64,
    ) -> Service {
        let scope = sp::JournalScope::from_journal_path("inst-mac", journal).unwrap();
        let packs = sp::SpeechPackCatalog::from_families(self.packs.values().cloned().collect());
        let mut config = sp::HostSpeechPackConfig::new(self.paths(), scope, packs.unwrap());
        config.headroom_bytes = 0;
        config.fetch_authority = Arc::new(sp::FixtureFetchAuthority::allow_all());
        config.fetch_transport = Arc::new(sp::LoopbackFetchTransport::new(&self.origin.base_url));
        config.metered_provider = Arc::new(sp::StaticMeteredProvider(network));
        config.disk_provider = Arc::new(StaticTestDiskProvider { available: free });
        if probe.is_none() {
            config.readiness_probe = Arc::new(sp::StructuralNoticeProbe);
        }
        if !self.hard_links {
            config.stage_ops = Arc::new(NoHardLinks);
        }
        LiveHostSpeechPackService::with_config_and_runtime_probe(
            journal.to_path_buf(),
            catalog,
            HostedSpeechCapabilities::production_default(),
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::clone(&self.wakes) as Arc<dyn SpeechWakeSink>,
            config,
            probe.map(Arc::new),
            false,
        )
    }

    /// The last release: one ONNX pack for each language, on every computer.
    fn old_build(&self, journal: &Path) -> Service {
        self.service(
            journal,
            ReleaseCatalog::for_target("linux", "x86_64")
                .with_language_pack(
                    "ko",
                    sp::KO_NANO_EXT_FAMILY_ID,
                    sp::KO_NANO_EXT_R1_KO_PROFILE_ID,
                )
                .with_language_pack(
                    "vi",
                    sp::VI_NANO_EXT_FAMILY_ID,
                    sp::VI_NANO_EXT_R1_VI_PROFILE_ID,
                ),
            None,
            sp::MeteredConnectionState::Unmetered,
            PLENTY,
        )
    }

    fn new_build(&self, journal: &Path) -> Service {
        self.new_build_on(journal, sp::MeteredConnectionState::Unmetered, PLENTY)
    }

    fn new_build_on(
        &self,
        journal: &Path,
        network: sp::MeteredConnectionState,
        free: u64,
    ) -> Service {
        self.service(journal, mac_catalog(), Some(self.probe()), network, free)
    }

    /// Start the new build on `journal`, let it finish what it began, and stop it.
    fn start(&self, journal: &Path) -> (Service, SpeechPackReconcileReport) {
        let service = self.new_build(journal);
        let report = reconcile(&service);
        settle(&service);
        (service, report)
    }

    fn install_old(&self, journal: &Path, language_tag: &str) -> Service {
        let service = self.old_build(journal);
        install(&service, language_tag);
        assert_ready(&service, language_tag, "");
        service
    }

    /// Stop the old build with part of its model on disk.
    fn interrupt_old(&self, journal: &Path, explicit: bool) {
        self.origin.stalled.store(true, Ordering::Release);
        let service = self.old_build(journal);
        let demand = demand(&service, "ko");
        if explicit {
            service
                .install(service.journal_binding_id(), &demand, false)
                .unwrap();
        } else {
            service.ensure_demand(&demand, "recording");
        }
        self.stop_mid_transfer(&service);
        assert!(service.has_pending_target_for_language("ko"));
    }

    /// Stop a build whose download the origin is holding, and wait until none of it is running.
    /// However slow the stop, the download can neither finish nor fail before it.
    fn stop_mid_transfer(&self, service: &Service) {
        self.origin.dripping.store(true, Ordering::Release);
        wait_until("a partial file", || self.fetched_bytes() > 0);
        assert!(service.shutdown_and_join_bounded(Duration::from_secs(60)));
        self.origin.stalled.store(false, Ordering::Release);
        self.origin.dripping.store(false, Ordering::Release);
    }

    /// A build from before the shared packs had any language but Korean and Vietnamese.
    fn with_only_korean_and_vietnamese(&mut self) {
        for family_id in [
            sp::COHERE_NANO_EXT_FAMILY_ID,
            sp::COHERE_NANO_COREML_FAMILY_ID,
        ] {
            let profiles = &mut self.packs.get_mut(family_id).unwrap().profiles;
            profiles.retain(|p| ["ko", "vi"].contains(&p.language_tag.as_str()));
            assert_eq!(profiles.len(), 2);
        }
    }

    fn generation(&self, family_id: &str) -> PathBuf {
        self.packs[family_id]
            .to_artifact_generation()
            .unwrap()
            .directory(&self.paths().generations_root())
    }

    fn fetched_bytes(&self) -> u64 {
        tree(&self.paths().fetch_root())
            .iter()
            .map(|file| fs::metadata(file).unwrap().len())
            .sum()
    }

    /// Requests so far for anything but the new pack.
    fn old_requests(&self) -> usize {
        self.origin
            .requested()
            .iter()
            .filter(|path| !path.starts_with("assets/cohere-nano-coreml/"))
            .count()
    }

    fn seed_intent(
        &self,
        service: &Service,
        family_id: &str,
        change: fn(&mut DurableComponentIntent),
    ) {
        mutate_component_intent_store(&service.manager.paths().state_root, |store| {
            let mut intent = DurableComponentIntent {
                language_tag: self.packs[family_id].profiles[0].language_tag.clone(),
                family_id: family_id.to_owned(),
                profile_id: self.packs[family_id].profiles[0].profile_id.clone(),
                operation_id: format_component_operation_id(&service.scope().journal_id, 1),
                operation_epoch: 1,
                claim_epoch: 1,
                explicit_install: false,
                allow_metered: false,
                repair_corrupt: false,
                cancelled: false,
                completed: false,
                manifest_sha256: Some(v3().manifest_sha256().to_owned()),
                wake_pending: false,
                terminal_state: None,
                terminal_reason: None,
            };
            change(&mut intent);
            store
                .journals
                .entry(scope_intent_key(service.scope()))
                .or_default()
                .insert_for(intent);
        })
        .unwrap();
    }

    fn intents(&self) -> usize {
        read_component_intent_store_read_only(&self.paths().state_root)
            .journals
            .values()
            .map(|journal| journal.families.len())
            .sum()
    }

    /// Every place a speech program leaves files: installed, downloaded, staged.
    fn program_dirs(&self, pin: &SpeechComponentPin) -> [PathBuf; 3] {
        let installed = pin.component_dir(&self.data_root());
        let root = installed.parent().unwrap().to_path_buf();
        let archive = pin.spec().archive_sha256().unwrap()[..16].to_owned();
        let staged = format!("{}-leftover", pin.manifest_sha256());
        [
            installed,
            root.join(".fetch").join(archive),
            root.join(".staging").join(staged),
        ]
    }

    fn seed_program(&self, pin: &SpeechComponentPin) {
        for dir in self.program_dirs(pin) {
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("part"), b"x").unwrap();
        }
    }

    fn has_program(&self, pin: &SpeechComponentPin) -> bool {
        self.program_dirs(pin).iter().any(|dir| dir.exists())
    }

    /// Neither the journal nor the disk knows the old Korean pack any more.
    fn assert_old_korean_gone(&self, service: &Service, case: &str) {
        let state = sp::policy::read_state_read_only(service.manager.paths()).unwrap();
        let old = [sp::KO_NANO_EXT_FAMILY_ID.to_owned()];
        assert!(
            !state
                .journal(service.scope())
                .is_some_and(|j| names_family(j, &old)),
            "{case}: still claimed"
        );
        assert_eq!(self.intents(), 0, "{case}: component intent left");
        assert!(!self.generation(&old[0]).exists(), "{case}: model left");
    }
}

fn mac_catalog() -> ReleaseCatalog {
    ReleaseCatalog::for_target("macos", "aarch64")
}

fn v3() -> SpeechComponentPin {
    SpeechComponentPin::retired_macos_cohere().unwrap()
}

fn demand(service: &Service, language_tag: &str) -> PackDemand {
    pack_demand_for_language(service.catalog(), language_tag).unwrap()
}

fn state_of(service: &Service, language_tag: &str) -> HostPackReadinessState {
    service.probe(&demand(service, language_tag)).state
}

/// Installed and usable, or a report of what went wrong.
fn assert_ready(service: &Service, language_tag: &str, case: &str) {
    let snapshot = service.probe(&demand(service, language_tag));
    let state = sp::policy::read_state_read_only(service.manager.paths());
    assert_eq!(
        snapshot.state,
        HostPackReadinessState::Ready,
        "{case}: {snapshot:#?}\n{state:#?}"
    );
}

fn install(service: &Service, language_tag: &str) {
    service
        .install(
            service.journal_binding_id(),
            &demand(service, language_tag),
            false,
        )
        .unwrap();
    service.manager().join_background_workers();
}

fn reconcile(service: &Service) -> SpeechPackReconcileReport {
    reconcile_journal_speech_state(service, None, LockOptions::default()).unwrap()
}

fn settle(service: &Service) {
    service.join_component_workers();
    service.manager().join_background_workers();
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

/// Every file under `root`, apart from the empty lock files any download leaves.
fn tree(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            files.extend(tree(&entry.path()));
        } else if entry.path().extension().is_none_or(|ext| ext != "lock") {
            files.push(entry.path());
        }
    }
    files
}

/// Korean and Arabic work on `service` from the files Korean already had: nothing was asked for
/// since `requests`, no file was replaced, and no update is waiting.
fn assert_added_language_needs_no_files(
    service: &Service,
    pack: &Path,
    before: &[(PathBuf, SystemTime)],
    origin: &MiniOriginServer,
    requests: usize,
) {
    service.ensure_demand(&demand(service, "ar"), "recording");
    settle(service);
    for language_tag in ["ko", "ar"] {
        assert_ready(service, language_tag, "a language was added");
        let snapshot = service.probe(&demand(service, language_tag));
        assert_eq!(snapshot.update_status, PackUpdateStatus::None);
        assert_eq!(snapshot.transfer.incremental_bytes, Some(0));
    }
    assert_eq!(written(pack), before);
    assert_eq!(origin.requests(), requests);
}

/// Every file of an installed pack and when it was written.
fn written(pack: &Path) -> Vec<(PathBuf, SystemTime)> {
    let mut files: Vec<_> = tree(pack)
        .into_iter()
        .map(|file| {
            let at = fs::metadata(&file).unwrap().modified().unwrap();
            (file, at)
        })
        .collect();
    files.sort();
    assert!(!files.is_empty());
    files
}

fn turn_off(journal: &Path, language_tag: &str) {
    let config = json!({"transcribe": {
        "language": language_tag,
        "speech_packs": {"suppressed_languages": [language_tag]},
    }});
    setup_journal(journal, Some(&config.to_string()));
}

// ---------------------------------------------------------------------------------------------
// Install and lifecycle
// ---------------------------------------------------------------------------------------------

#[test]
fn both_languages_share_one_install_and_no_speech_program() {
    let mac = Mac::new();
    let service = mac.new_build(&mac.journal("j", KO));
    let ko = demand(&service, "ko");
    assert_eq!(service.probe(&ko).transfer.runtime_bytes, Some(0));

    install(&service, "ko");
    assert_ready(&service, "ko", "");
    let mut requested = mac.origin.requested();
    requested.sort();
    let mut pack: Vec<String> = mac.packs[sp::COHERE_NANO_COREML_FAMILY_ID]
        .members
        .iter()
        .map(|member| member.origin_key.clone())
        .collect();
    pack.sort();
    assert_eq!(requested, pack);
    assert_eq!(pack.len(), 22);

    install(&service, "vi");
    assert_ready(&service, "vi", "");
    for language_tag in ["ko", "vi"] {
        let demand = demand(&service, language_tag);
        assert!(service.probe(&demand).notices_available, "{language_tag}");
        let notice = service.read_notices(&demand).unwrap().text;
        assert_eq!(notice.as_bytes(), sp::COHERE_NANO_COREML_NOTICE_BYTES);
    }

    let files = mac.generation(sp::COHERE_NANO_COREML_FAMILY_ID);
    let binding = service.journal_binding_id();
    service.remove(binding, &ko).unwrap();
    assert!(files.exists());
    assert_ready(&service, "vi", "");
    service.remove(binding, &demand(&service, "vi")).unwrap();
    assert!(!files.exists());
    assert_eq!(mac.origin.requests(), 22);
}

#[test]
fn a_language_added_to_the_pack_needs_no_new_files() {
    let mut mac = Mac::new();
    let compiled = mac.packs.clone();
    mac.with_only_korean_and_vietnamese();
    let journal = mac.journal("j", KO);
    install(&mac.new_build(&journal), "ko");
    let pack = mac.generation(sp::COHERE_NANO_COREML_FAMILY_ID);
    let (before, requests) = (written(&pack), mac.origin.requests());

    mac.packs = compiled;
    let (service, report) = mac.start(&journal);
    assert!(!report.left_superseded_pack);
    assert_added_language_needs_no_files(&service, &pack, &before, &mac.origin, requests);
}

/// The packs nothing installs any more are given up, and never the one in use.
#[test]
fn only_the_replaced_packs_are_superseded() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    for (os, arch) in [
        ("macos", "aarch64"),
        ("linux", "x86_64"),
        ("linux", "aarch64"),
        ("windows", "x86_64"),
        ("windows", "aarch64"),
    ] {
        let catalog = ReleaseCatalog::for_target(os, arch);
        let service = mac.service(
            &journal,
            catalog,
            None,
            sp::MeteredConnectionState::Unmetered,
            PLENTY,
        );
        let superseded = superseded_families(&service);
        for old in [sp::KO_NANO_EXT_FAMILY_ID, sp::VI_NANO_EXT_FAMILY_ID] {
            assert!(superseded.iter().any(|id| id == old), "{os}/{arch}: {old}");
        }
        for language_tag in ["ko", "vi", "ar"] {
            let used = demand(&service, language_tag).family_id;
            assert!(!superseded.contains(&used), "{os}/{arch}: {used}");
        }
    }
}

#[test]
fn an_interrupted_install_resumes_and_leaves_nothing_behind() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    let family_id = sp::COHERE_NANO_COREML_FAMILY_ID;
    let sealed = mac.generation(family_id);

    // Stopped mid-transfer: the rest is fetched, and nothing twice.
    mac.origin.stalled.store(true, Ordering::Release);
    let service = mac.new_build(&journal);
    service.ensure_demand(&demand(&service, "ko"), "recording");
    mac.stop_mid_transfer(&service);

    // Stopped mid-promotion: some files are already in the unsealed generation.
    let first = &mac.packs[family_id].members[1].filename;
    assert!(first.contains('/'));
    let promoted = sealed.join(first);
    fs::create_dir_all(promoted.parent().unwrap()).unwrap();
    fs::write(&promoted, b"cut short").unwrap();

    let (service, report) = mac.start(&journal);
    assert_eq!(report.resumed_pending_transfers, 1);
    assert_ready(&service, "ko", "");
    assert_eq!(tree(&mac.paths().fetch_root()), Vec::<PathBuf>::new());
    let finished_twice = |paths: Vec<String>| {
        let mut count = BTreeMap::new();
        for path in paths {
            *count.entry(path).or_insert(0) += 1;
        }
        count.values().filter(|n| **n > 1).count()
    };
    assert!(
        finished_twice(mac.origin.requested()) <= 1,
        "only the cut transfer"
    );

    // Cancelled with files half promoted: the next start clears them.
    service
        .remove(service.journal_binding_id(), &demand(&service, "ko"))
        .unwrap();
    assert!(!sealed.exists());
    fs::create_dir_all(promoted.parent().unwrap()).unwrap();
    fs::write(&promoted, b"cut short").unwrap();
    turn_off(&journal, "ko");
    let (service, _) = mac.start(&journal);
    assert!(!sealed.exists());
    assert_eq!(tree(&mac.paths().cache_root), Vec::<PathBuf>::new());
    assert_eq!(state_of(&service, "ko"), HostPackReadinessState::Suppressed);
}

#[test]
fn network_disk_and_automatic_download_rules_apply() {
    let mac = Mac::new();
    let hold = |config: &str, network, free| {
        let service = mac.new_build_on(&mac.journal("j", config), network, free);
        let state = service
            .ensure_demand(&demand(&service, "ko"), "recording")
            .state;
        settle(&service);
        state
    };
    let (metered, unmetered) = (
        sp::MeteredConnectionState::Metered,
        sp::MeteredConnectionState::Unmetered,
    );
    assert_eq!(
        hold(KO, metered, PLENTY),
        HostPackReadinessState::MeteredHold
    );
    assert_eq!(hold(KO, unmetered, 100), HostPackReadinessState::LowDisk);
    assert_eq!(
        hold(KO_MANUAL, unmetered, PLENTY),
        HostPackReadinessState::NotInstalledManual
    );
    assert_eq!(mac.origin.requests(), 0);

    // Cancelling stops the transfer and drops the claim.
    mac.origin.stalled.store(true, Ordering::Release);
    let service = mac.new_build(&mac.journal("j", KO));
    let ko = demand(&service, "ko");
    service
        .install(service.journal_binding_id(), &ko, false)
        .unwrap();
    wait_until("a transfer", || mac.origin.requests() > 0);
    let operation = service.probe(&ko).operation_id.unwrap();
    service
        .cancel(service.journal_binding_id(), &ko, &operation)
        .unwrap();
    mac.origin.stalled.store(false, Ordering::Release);
    settle(&service);
    assert!(!service.has_pending_target_for_language("ko"));
    assert!(!mac.generation(sp::COHERE_NANO_COREML_FAMILY_ID).exists());
}

#[test]
fn a_missing_helper_is_a_broken_app_and_downloads_nothing() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    let probe = mac
        .probe()
        .with_bundled_helper(mac.tmp.path().join("no-such-file"));
    let service = mac.service(
        &journal,
        mac_catalog(),
        Some(probe),
        sp::MeteredConnectionState::Unmetered,
        PLENTY,
    );
    let ko = demand(&service, "ko");
    assert_eq!(
        service.probe(&ko).state,
        HostPackReadinessState::FailedRuntime
    );
    service.ensure_demand(&ko, "recording");
    let _ = service.install(service.journal_binding_id(), &ko, false);
    reconcile(&service);
    settle(&service);
    assert_eq!(mac.origin.requests(), 0);
    assert_eq!(
        service.probe(&ko).state,
        HostPackReadinessState::FailedRuntime
    );
}

#[test]
fn settings_shows_one_size_shared_by_every_offered_language() {
    let mut mac = Mac::new();
    let compiled = sp::SpeechPackCatalog::compiled().unwrap();
    for (family_id, pack) in &mut mac.packs {
        *pack = compiled.family(family_id).unwrap().clone();
    }
    let journal = mac.journal("j", KO);
    let service = mac.new_build(&journal);
    let config = read_journal_config(&journal).unwrap().config.unwrap();
    let packs = read_settings_speech_projections(
        &journal,
        Some(&config),
        service.catalog(),
        service.as_ref(),
        &HostedSpeechCapabilities::production_default(),
        "macos",
        "aarch64",
    )
    .speech_packs
    .unwrap();
    let tags = [
        "de", "el", "en-US", "es-419", "fr", "it", "nl", "pl", "pt", "ko", "vi", "ar",
    ];
    for tag in ["ko", "vi", "ar"] {
        let others: Vec<_> = tags.iter().filter(|other| **other != tag).collect();
        let row = packs["packs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["tag"] == tag)
            .unwrap();
        assert_eq!(row["model_bytes"], 509_944_000, "{row}");
        assert_eq!(row["runtime_bytes"], 0, "{row}");
        assert_eq!(row["shared_with_offered_tags"], json!(others), "{row}");
    }
}

// ---------------------------------------------------------------------------------------------
// Moving over from the packs of the last release
// ---------------------------------------------------------------------------------------------

#[test]
fn an_installed_old_pack_is_replaced_at_the_next_start() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    let old = mac.install_old(&journal, "ko");
    mac.seed_intent(&old, sp::KO_NANO_EXT_FAMILY_ID, |intent| {
        intent.completed = true
    });
    mac.seed_program(&v3());
    let before = mac.old_requests();
    let config = fs::read(journal.join("config/journal.json")).unwrap();

    let (service, report) = mac.start(&journal);
    assert!(report.left_superseded_pack && report.removed_retired_program);
    mac.assert_old_korean_gone(&service, "installed");
    assert!(!mac.has_program(&v3()));
    assert_ready(&service, "ko", "");
    assert_eq!(mac.old_requests(), before);
    assert_eq!(
        fs::read(journal.join("config/journal.json")).unwrap(),
        config
    );

    // The next start finds nothing left to do.
    let requests = mac.origin.requests();
    let (service, report) = mac.start(&journal);
    assert!(!report.left_superseded_pack && !report.removed_retired_program);
    assert_ready(&service, "ko", "");
    assert_eq!(mac.origin.requests(), requests);
}

#[test]
fn an_unfinished_old_download_starts_over_on_the_new_pack() {
    for (config, explicit) in [(KO, false), (KO, true), (KO_MANUAL, true)] {
        let case = format!("{config} explicit={explicit}");
        let mac = Mac::new();
        let journal = mac.journal("j", config);
        mac.interrupt_old(&journal, explicit);
        let before = mac.old_requests();
        let (service, _) = mac.start(&journal);
        mac.assert_old_korean_gone(&service, &case);
        assert_eq!(mac.fetched_bytes(), 0, "{case}");
        assert_ready(&service, "ko", &case);
        assert_eq!(mac.old_requests(), before, "{case}");
    }
}

#[test]
fn the_owners_unfinished_install_waits_for_an_unmetered_connection() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO_MANUAL);
    mac.interrupt_old(&journal, true);
    let before = mac.origin.requests();
    let service = mac.new_build_on(&journal, sp::MeteredConnectionState::Metered, PLENTY);
    reconcile(&service);
    settle(&service);
    mac.assert_old_korean_gone(&service, "metered");
    assert_eq!(mac.origin.requests(), before);
    assert!(service.has_pending_target_for_language("ko"));

    let (service, _) = mac.start(&journal);
    assert_ready(&service, "ko", "");
}

#[test]
fn an_installed_old_pack_is_not_replaced_when_downloads_are_manual() {
    for stopped_between_writes in [false, true] {
        let mac = Mac::new();
        let journal = mac.journal("j", KO_MANUAL);
        let old = mac.install_old(&journal, "ko");
        mac.seed_intent(&old, sp::KO_NANO_EXT_FAMILY_ID, |intent| {
            intent.completed = true;
            intent.explicit_install = true;
        });
        if stopped_between_writes {
            let service = mac.new_build(&journal);
            service
                .manager()
                .replace_families(&superseded_families(&service), &[], &[])
                .unwrap();
        }
        let before = mac.origin.requests();
        let (service, _) = mac.start(&journal);
        mac.assert_old_korean_gone(&service, "manual");
        assert_eq!(mac.origin.requests(), before);
        assert!(!service.has_pending_target_for_language("ko"));
        assert_eq!(
            state_of(&service, "ko"),
            HostPackReadinessState::NotInstalledManual
        );
    }
}

#[test]
fn an_install_stopped_before_its_first_claim_starts_over_too() {
    for stopped_between_writes in [false, true] {
        let mac = Mac::new();
        let journal = mac.journal("j", KO);
        let service = mac.new_build(&journal);
        mac.seed_intent(&service, sp::KO_NANO_EXT_FAMILY_ID, |_| {});
        if stopped_between_writes {
            service
                .manager()
                .replace_families(
                    &superseded_families(&service),
                    &[],
                    &[to_2a_demand(&demand(&service, "ko"))],
                )
                .unwrap();
        }
        let (service, _) = mac.start(&journal);
        mac.assert_old_korean_gone(&service, "intent only");
        assert_ready(&service, "ko", "");
        assert_eq!(mac.old_requests(), 0);
    }
}

#[test]
fn what_nobody_asked_for_is_cleaned_up_and_not_replaced() {
    type Arrange = fn(&Mac, &Path);
    let cases: [(&str, Arrange); 4] = [
        ("turned off", |mac, journal| {
            mac.install_old(journal, "ko");
            turn_off(journal, "ko");
        }),
        ("removed", |mac, journal| {
            let old = mac.install_old(journal, "ko");
            mac.seed_intent(&old, sp::KO_NANO_EXT_FAMILY_ID, |intent| {
                intent.completed = true
            });
            old.remove(old.journal_binding_id(), &demand(&old, "ko"))
                .unwrap();
        }),
        ("cancelled", |mac, journal| {
            let service = mac.new_build(journal);
            mac.seed_intent(&service, sp::KO_NANO_EXT_FAMILY_ID, |intent| {
                intent.cancelled = true
            });
        }),
        ("failed", |mac, journal| {
            let service = mac.new_build(journal);
            sp::policy::update_state(service.manager().paths(), |state| {
                state
                    .journal_mut(service.scope())
                    .families
                    .entry(sp::KO_NANO_EXT_FAMILY_ID.to_owned())
                    .or_default()
                    .last_install_error = Some(sp::policy::InstallFailureRecord {
                    target_descriptor_digest: "0".repeat(64),
                    state: sp::HostPackReadinessState::FailedIntegrity,
                    error_code: "speech_pack_failed_integrity".to_owned(),
                    detail: String::new(),
                    failed_epoch: 1,
                });
                Ok(())
            })
            .unwrap();
        }),
    ];
    for (case, arrange) in cases {
        let mac = Mac::new();
        let journal = mac.journal("j", KO);
        arrange(&mac, &journal);
        let before = mac.origin.requests();
        let (service, _) = mac.start(&journal);
        mac.assert_old_korean_gone(&service, case);
        assert!(!service.has_pending_target_for_language("ko"), "{case}");
        assert_eq!(mac.origin.requests(), before, "{case}");
    }
}

#[test]
fn a_journal_already_on_the_new_pack_sheds_the_old_one() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    let old = mac.install_old(&journal, "ko");
    mac.seed_intent(&old, sp::KO_NANO_EXT_FAMILY_ID, |intent| {
        intent.completed = true
    });
    install(&mac.new_build(&journal), "ko");
    let before = mac.origin.requests();
    let (service, report) = mac.start(&journal);
    assert!(report.left_superseded_pack);
    mac.assert_old_korean_gone(&service, "already moved");
    assert_ready(&service, "ko", "");
    assert_eq!(mac.origin.requests(), before);
}

#[test]
fn hosted_processing_drops_the_old_pack_and_asks_for_nothing() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    mac.install_old(&journal, "ko");
    setup_journal(&journal, Some(KO_HOSTED));
    let before = mac.origin.requests();
    let (service, _) = mac.start(&journal);
    mac.assert_old_korean_gone(&service, "hosted");
    assert_eq!(mac.origin.requests(), before);
    assert!(!service.has_pending_retry_or_wake());
}

#[test]
fn another_journal_keeps_the_old_pack_and_program_until_it_moves_too() {
    type Hold = fn(&Mac, &Path);
    let holds: [(&str, bool, Hold); 3] = [
        ("claim", true, |mac, journal| {
            mac.install_old(journal, "ko");
        }),
        ("record", false, |mac, journal| {
            let service = mac.old_build(journal);
            sp::policy::update_state(service.manager().paths(), |state| {
                state
                    .journal_mut(service.scope())
                    .families
                    .entry(sp::VI_NANO_EXT_FAMILY_ID.to_owned())
                    .or_default();
                Ok(())
            })
            .unwrap();
        }),
        ("intent", false, |mac, journal| {
            let service = mac.old_build(journal);
            mac.seed_intent(&service, sp::VI_NANO_EXT_FAMILY_ID, |intent| {
                intent.completed = true
            });
        }),
    ];
    for (case, keeps_model, hold) in holds {
        let mac = Mac::new();
        let (first, second) = (mac.journal("first", KO), mac.journal("second", KO));
        mac.install_old(&first, "ko");
        mac.seed_program(&v3());
        hold(&mac, &second);

        let (service, _) = mac.start(&first);
        assert_ready(&service, "ko", case);
        let old_model = mac.generation(sp::KO_NANO_EXT_FAMILY_ID);
        assert_eq!(old_model.exists(), keeps_model, "{case}");
        assert!(mac.has_program(&v3()), "{case}");

        let (service, _) = mac.start(&second);
        mac.assert_old_korean_gone(&service, case);
        assert!(!mac.has_program(&v3()), "{case}");
    }
}

#[test]
fn a_pack_another_journal_has_is_not_taken_with_downloads_off() {
    let mac = Mac::new();
    let (first, second) = (mac.journal("first", KO), mac.journal("second", KO_MANUAL));
    install(&mac.new_build(&first), "ko");
    mac.install_old(&second, "ko");
    let requests = mac.origin.requests();
    let (service, _) = mac.start(&second);
    mac.assert_old_korean_gone(&service, "second");
    let state = sp::policy::read_state_read_only(&mac.paths()).unwrap();
    let journal = state.journal(service.scope());
    assert!(journal.is_none_or(|journal| journal.claims.is_empty()));
    assert_eq!(mac.origin.requests(), requests);
}

#[test]
fn files_in_use_stay_for_a_later_start() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    let old = mac.install_old(&journal, "ko");
    mac.seed_program(&v3());
    let model = old.acquire_generation_lease(&demand(&old, "ko")).unwrap();
    let locks = v3()
        .component_dir(&mac.data_root())
        .with_file_name(".locks");
    fs::create_dir_all(&locks).unwrap();
    let program = hold_shared_lock(
        locks.join(format!("{}.use", v3().manifest_sha256())),
        LockOptions::default(),
    )
    .unwrap();
    let old_model = mac.generation(sp::KO_NANO_EXT_FAMILY_ID);

    let (service, report) = mac.start(&journal);
    assert_ready(&service, "ko", "");
    assert!(old_model.exists() && mac.has_program(&v3()));
    assert!(!report.removed_retired_program);

    drop((model, program, old));
    assert!(reconcile(&service).removed_retired_program);
    assert!(!mac.has_program(&v3()));
    mac.start(&journal);
    assert!(!old_model.exists());
}

#[test]
fn only_the_replaced_speech_program_is_removed() {
    let v2 = SpeechComponentPin::production_for_target("macos-arm64").unwrap();
    assert_ne!(v2.manifest_sha256(), v3().manifest_sha256());
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    install(&mac.new_build(&journal), "ko");
    mac.seed_program(&v2);
    for present in 0..3 {
        // Installed, or only its archive, or only a staged leftover.
        let dir = &mac.program_dirs(&v3())[present];
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("part"), b"x").unwrap();
        assert!(mac.start(&journal).1.removed_retired_program, "{present}");
        assert!(!mac.has_program(&v3()), "{present}");
    }
    assert!(!mac.start(&journal).1.removed_retired_program);
    assert!(mac.program_dirs(&v2).iter().all(|dir| dir.exists()));
}

#[test]
fn a_program_a_damaged_record_might_name_stays() {
    let mac = Mac::new();
    let journal = mac.journal("j", KO);
    install(&mac.new_build(&journal), "ko");
    mac.seed_program(&v3());
    let intents = component_intents_path(&mac.paths().state_root);
    fs::write(&intents, b"{").unwrap();
    let (_, report) = mac.start(&journal);
    assert!(!report.removed_retired_program && mac.has_program(&v3()));
    assert_eq!(
        report.superseded_pack_error,
        Some("component_intent_store_corrupt")
    );

    fs::remove_file(&intents).unwrap();
    let (_, report) = mac.start(&journal);
    assert!(report.removed_retired_program && report.superseded_pack_error.is_none());
}
