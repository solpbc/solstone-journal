// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;
use solstone_core_import::dedupe::hash_source;
use solstone_core_import::{
    AutoTimestamp, DetectedTimestamp, ManifestSummary, ModelDetectionError, RegistrySource,
    ResolutionError, ResolutionOptions, ResolutionOutcome, ResolutionSeams, ResolvedSource,
    SkipReason, SourceHash, Timestamp, validate_timestamp,
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const CORPUS: &str = include_str!("../../../fixtures/import_resolver_corpus.json");
struct Tree(PathBuf);
impl Tree {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "solstone-import-{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, b"contents").unwrap();
        path
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn opt(media: &Path) -> ResolutionOptions<'_> {
    ResolutionOptions {
        media,
        source: None,
        timestamp: None,
        auto: AutoTimestamp::Bare,
        dry_run: true,
        deterministic_only: false,
        force: false,
        fallback_timestamp: None,
    }
}
fn answer() -> DetectedTimestamp {
    DetectedTimestamp::new(validate_timestamp(&recorded_timestamp()).unwrap())
}
fn generated_timestamp() -> Timestamp {
    validate_timestamp(&recorded_timestamp()).unwrap()
}
fn recorded_timestamp() -> String {
    serde_json::from_str::<Value>(CORPUS).unwrap()["passes"]["native_detector_answers_no"]
        ["timestamp=20260311_120000::audio.m4a"]["result"]["timestamp"]
        .as_str().unwrap().to_owned()
}
fn recorded_oura_message() -> String {
    serde_json::from_str::<Value>(CORPUS).unwrap()["passes"]["native_detector_answers_no"]
        ["source=oura::plain.txt"]["raised"]["message"]
        .as_str().unwrap().replace("use journal importer --sync oura", "use solstone journal importer --sync oura")
}
fn recorded_impossible_day() -> String {
    "timestamp=20260230_120000::audio.m4a"
        .trim_start_matches("timestamp=")
        .trim_end_matches("::audio.m4a")
        .to_owned()
}
fn no_apple(_: &Path) -> Result<bool, ()> {
    Ok(false)
}
fn yes_apple(_: &Path) -> Result<bool, ()> {
    Ok(true)
}
fn no_claim(_: RegistrySource, _: &Path) -> Result<bool, ()> {
    Ok(false)
}
fn document(source: RegistrySource, _: &Path) -> Result<bool, ()> {
    Ok(source == RegistrySource::Document)
}
fn corpus_extension_claim(source: RegistrySource, path: &Path) -> Result<bool, ()> {
    Ok(matches!(
        (
            source,
            path.extension().and_then(|extension| extension.to_str())
        ),
        (RegistrySource::Ics, Some("ics"))
            | (RegistrySource::Document, Some("pdf"))
            | (RegistrySource::Image, Some("png"))
    ))
}
fn failed_claim(_: RegistrySource, _: &Path) -> Result<bool, ()> {
    Err(())
}
fn boundary_claim(source: RegistrySource, path: &Path) -> Result<bool, ()> {
    Ok(match source {
        RegistrySource::Document => top_level_pdf(path),
        _ => false,
    })
}
fn top_level_pdf(path: &Path) -> bool {
    if path.is_file() {
        return path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"));
    }
    fs::read_dir(path).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        })
    })
}
fn deterministic(_: &Path, _: Option<&str>) -> Option<DetectedTimestamp> {
    Some(answer())
}
fn undetected(_: &Path, _: Option<&str>) -> Option<DetectedTimestamp> {
    None
}
fn no_model(
    _: &Path,
    _: Option<&str>,
) -> Result<Option<DetectedTimestamp>, ModelDetectionError<()>> {
    Ok(None)
}
fn lookup_none(_: &SourceHash) -> Option<ManifestSummary> {
    None
}
type TestSeams = ResolutionSeams<
    fn(&Path) -> Result<bool, ()>,
    fn(RegistrySource, &Path) -> Result<bool, ()>,
    fn(&Path, Option<&str>) -> Option<DetectedTimestamp>,
    fn(&Path, Option<&str>) -> Result<Option<DetectedTimestamp>, ModelDetectionError<()>>,
    fn(&SourceHash) -> Option<ManifestSummary>,
    fn() -> Timestamp,
>;

fn seams() -> TestSeams {
    ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: deterministic,
        model_detector: no_model,
        manifest_lookup: lookup_none,
        generated_timestamp,
    }
}

#[test]
fn missing_path_precedes_every_seam() {
    // corpus missing_path
    let tree = Tree::new();
    let mut seam = seams();
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0.join("missing")), &mut seam),
        Err(ResolutionError::MissingPath)
    ));
}

#[test]
fn ac2_source_presence_gates_apple_preempt() {
    // constructed Apple export plus top-level PDF tree
    let tree = Tree::new();
    tree.file("top.pdf");
    let mut seam = seams();
    seam.apple_detector = yes_apple;
    assert_eq!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0), &mut seam).unwrap(),
        ResolutionOutcome::RouteAppleHealth
    );
    for source in ["recording", "nosuch", "plaud"] {
        let mut options = opt(&tree.0);
        options.source = Some(source);
        let mut no = seams();
        no.claims = document;
        assert!(matches!(
            solstone_core_import::detect::resolve_import(&options, &mut no),
            Ok(ResolutionOutcome::Resolved {
                source: ResolvedSource::Registry(RegistrySource::Document),
                ..
            })
        ));
    }
    let mut forced = opt(&tree.0);
    forced.source = Some("ics");
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&forced, &mut seam),
        Ok(ResolutionOutcome::Resolved {
            source: ResolvedSource::Registry(RegistrySource::Ics),
            ..
        })
    ));
}

#[test]
fn ac2a_apple_detector_seam_expresses_yes_no_and_error() {
    // constructed Apple export directory
    let tree = Tree::new();
    let mut yes = seams();
    yes.apple_detector = yes_apple;
    assert_eq!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0), &mut yes).unwrap(),
        ResolutionOutcome::RouteAppleHealth
    );
    let mut no = seams();
    no.claims = document;
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0), &mut no),
        Ok(ResolutionOutcome::Resolved { .. })
    ));
    let mut error = ResolutionSeams {
        apple_detector: |_: &Path| Err::<bool, _>("no answer"),
        claims: no_claim,
        deterministic_detector: deterministic,
        model_detector: no_model,
        manifest_lookup: lookup_none,
        generated_timestamp,
    };
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0), &mut error),
        Err(ResolutionError::AppleDetection(_))
    ));
}

#[test]
fn ac5_apple_no_continues_to_document_claim() {
    // corpus bare::dir_apple_AND_pdf, native_detector_answers_no
    let tree = Tree::new();
    tree.file("top.pdf");
    let mut seam = seams();
    seam.claims = document;
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0), &mut seam),
        Ok(ResolutionOutcome::Resolved {
            source: ResolvedSource::Registry(RegistrySource::Document),
            ..
        })
    ));
}

#[test]
fn ac7_apple_route_leaves_source_tree_byte_identical() {
    // constructed Apple source tree
    let tree = Tree::new();
    tree.file("export.xml");
    let before = snapshot(&tree.0);
    let mut seam = seams();
    seam.apple_detector = yes_apple;
    assert_eq!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0), &mut seam).unwrap(),
        ResolutionOutcome::RouteAppleHealth
    );
    assert_eq!(snapshot(&tree.0), before);
}

#[test]
fn ac3_non_registry_source_is_ignored_on_files() {
    // corpus source=recording::{cal.ics,doc.pdf,pic.png,audio.m4a,plain.txt}; source=nosuch::plain.txt
    let tree = Tree::new();
    for (name, expected) in [
        ("cal.ics", ResolvedSource::Registry(RegistrySource::Ics)),
        (
            "doc.pdf",
            ResolvedSource::Registry(RegistrySource::Document),
        ),
        ("pic.png", ResolvedSource::Registry(RegistrySource::Image)),
        ("audio.m4a", ResolvedSource::GenericAudio),
        ("plain.txt", ResolvedSource::GenericText),
    ] {
        let path = tree.file(name);
        for source in ["recording", "nosuch"] {
            let mut options = opt(&path);
            options.source = Some(source);
            let mut seam = seams();
            seam.claims = corpus_extension_claim;
            let outcome =
                solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
            assert!(
                matches!(outcome, ResolutionOutcome::Resolved { source: actual, .. } if actual == expected)
            );
        }
    }
}

#[test]
fn ac6_claim_errors_are_swallowed_as_non_answers() {
    // corpus bare::zip_generic
    let tree = Tree::new();
    let path = tree.file("generic.zip");
    let mut seam = seams();
    seam.claims = failed_claim;
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&path), &mut seam),
        Ok(ResolutionOutcome::Resolved {
            source: ResolvedSource::GenericAudio,
            ..
        })
    ));
}

#[test]
fn ac8_oura_file_source_requires_sync() {
    // corpus source=oura::plain.txt
    let tree = Tree::new();
    let path = tree.file("plain.txt");
    let mut option = opt(&path);
    option.source = Some("oura");
    let mut seam = seams();
    let error = solstone_core_import::detect::resolve_import(&option, &mut seam).unwrap_err();
    assert_eq!(error.message(), recorded_oura_message());
    option.source = None;
    option.timestamp = None;
    option.auto = AutoTimestamp::Bare;
    option.dry_run = false;
    let mut duplicate = seams();
    duplicate.manifest_lookup = |_| Some(ManifestSummary { entry_count: 1 });
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&option, &mut duplicate),
        Ok(ResolutionOutcome::Skipped {
            reason: SkipReason::AlreadyImported,
            ..
        })
    ));
    option.dry_run = true;
    let mut dry = seams();
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&option, &mut dry),
        Ok(ResolutionOutcome::Resolved { .. })
    ));
}

#[test]
fn ac9_zero_entry_manifest_does_not_skip_generic_source() {
    // constructed original and staged-lookalike files; the resolver must hash the original.
    let tree = Tree::new();
    let path = tree.file("generic.m4a");
    let staged = tree.file("staged.m4a");
    fs::write(&staged, b"different staged copy").unwrap();
    let original_hash = hash_source(&path).unwrap();
    let mut options = opt(&path);
    options.dry_run = false;
    let mut positive = ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: deterministic,
        model_detector: no_model,
        manifest_lookup: |hash: &SourceHash| {
            assert_eq!(hash, &original_hash);
            Some(ManifestSummary { entry_count: 1 })
        },
        generated_timestamp,
    };
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&options, &mut positive),
        Ok(ResolutionOutcome::Skipped {
            reason: SkipReason::AlreadyImported,
            ..
        })
    ));
    let mut zero = seams();
    zero.manifest_lookup = |_| Some(ManifestSummary { entry_count: 0 });
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&options, &mut zero),
        Ok(ResolutionOutcome::Resolved { .. })
    ));
    options.force = true;
    let mut force = seams();
    force.manifest_lookup = |_| Some(ManifestSummary { entry_count: 1 });
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&options, &mut force),
        Ok(ResolutionOutcome::Resolved { .. })
    ));
}

#[test]
fn registry_exports_keep_the_supplied_fallback_across_later_resolution() {
    let tree = Tree::new();
    let export = tree.file("export.zip");
    for source in [
        "ics",
        "claude",
        "chatgpt",
        "gemini",
        "document",
        "journal_archive",
        "strava",
    ] {
        let mut options = opt(&export);
        options.source = Some(source);
        options.fallback_timestamp = Some("20261014_090000");
        let mut seam = ResolutionSeams {
            apple_detector: no_apple,
            claims: no_claim,
            deterministic_detector: deterministic,
            model_detector: no_model,
            manifest_lookup: lookup_none,
            generated_timestamp: || panic!("saved export must retain its fallback identity"),
        };
        let outcome = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
        assert!(
            matches!(outcome, ResolutionOutcome::Resolved { timestamp, .. }
            if timestamp.as_str() == "20261014_090000"),
            "{source}"
        );
        options.timestamp = Some("20261015_100000");
        let outcome = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
        assert!(
            matches!(outcome, ResolutionOutcome::Resolved { timestamp, .. }
            if timestamp.as_str() == "20261015_100000"),
            "{source}"
        );
    }
}

#[test]
fn registry_timestamp_is_injected_and_not_used_by_generic_resolution() {
    // constructed registry and generic files; cli.py:617 supplies local current time in the caller.
    let tree = Tree::new();
    let registry = tree.file("calendar.ics");
    let generated = generated_timestamp();
    let mut options = opt(&registry);
    options.source = Some("ics");
    let mut calls = 0;
    let mut seam = ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: deterministic,
        model_detector: no_model,
        manifest_lookup: lookup_none,
        generated_timestamp: || {
            calls += 1;
            generated.clone()
        },
    };
    let outcome = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
    assert!(
        matches!(outcome, ResolutionOutcome::Resolved { timestamp, .. } if timestamp == generated)
    );
    assert_eq!(calls, 1);
    let generic = tree.file("generic.m4a");
    let generic_options = opt(&generic);
    let mut generic_seam = ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: deterministic,
        model_detector: no_model,
        manifest_lookup: lookup_none,
        generated_timestamp: || panic!("generic path must not read generated timestamp"),
    };
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&generic_options, &mut generic_seam),
        Ok(ResolutionOutcome::Resolved { .. })
    ));
}

#[test]
fn ac10_dry_run_suppresses_generic_dedup_lookup() {
    // constructed generic source
    let tree = Tree::new();
    let path = tree.file("generic.m4a");
    let mut options = opt(&path);
    options.timestamp = None;
    options.auto = AutoTimestamp::Bare;
    let mut seam = seams();
    seam.manifest_lookup = |_| panic!("dry run must not look up a manifest");
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&options, &mut seam),
        Ok(ResolutionOutcome::Resolved { .. })
    ));
}

#[test]
fn ac12_auto_states_preserve_adoption_rules() {
    // corpus auto=*::dated.m4a
    let tree = Tree::new();
    let path = tree.file("audio.m4a");
    for (auto, resolved) in [
        (AutoTimestamp::Absent, false),
        (AutoTimestamp::Bare, true),
        (AutoTimestamp::from_raw(Some(Some("hint"))), true),
        (AutoTimestamp::EmptyGuidance, false),
    ] {
        let mut option = opt(&path);
        option.timestamp = None;
        option.auto = auto;
        let mut seam = seams();
        assert_eq!(
            matches!(
                solstone_core_import::detect::resolve_import(&option, &mut seam).unwrap(),
                ResolutionOutcome::Resolved { .. }
            ),
            resolved
        );
    }
}

#[test]
fn ac13_deterministic_only_skips_without_model_detection() {
    // corpus bare::audio.m4a, auto=absent::audio.m4a_undetectable
    let tree = Tree::new();
    let path = tree.file("audio.m4a");
    let mut option = opt(&path);
    option.timestamp = None;
    option.deterministic_only = true;
    let mut seam = seams();
    seam.deterministic_detector = undetected;
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&option, &mut seam),
        Ok(ResolutionOutcome::Skipped {
            reason: SkipReason::NoDeterministicMatch,
            ..
        })
    ));
}

#[test]
fn ac11a_calendar_validation_applies_to_registry_sources() {
    // constructed file-importer path; corpus calendar message class
    let tree = Tree::new();
    let path = tree.file("calendar.ics");
    let mut options = opt(&path);
    options.source = Some("ics");
    let impossible_day = recorded_impossible_day();
    options.timestamp = Some(&impossible_day);
    let mut seam = seams();
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&options, &mut seam),
        Err(ResolutionError::InvalidTimestampCalendar { .. })
    ));
}

#[test]
fn ac12a_guidance_reaches_model_for_non_detectable_source() {
    // constructed non-detectable source
    let tree = Tree::new();
    let path = tree.file("unknown.m4a");
    for (auto, expected) in [
        (
            AutoTimestamp::from_raw(Some(Some("help"))),
            Some("help".to_owned()),
        ),
        (AutoTimestamp::EmptyGuidance, Some(String::new())),
    ] {
        let mut options = opt(&path);
        options.timestamp = None;
        options.auto = auto;
        let mut captured = None;
        let mut seam = ResolutionSeams {
            apple_detector: no_apple,
            claims: no_claim,
            deterministic_detector: undetected,
            model_detector: |_: &Path, guidance: Option<&str>| {
                captured = guidance.map(str::to_owned);
                Ok::<_, ModelDetectionError<()>>(Some(answer()))
            },
            manifest_lookup: lookup_none,
            generated_timestamp,
        };
        let _ = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
        assert_eq!(captured, expected);
    }
}

#[test]
fn ac12b_model_detector_runs_exactly_once() {
    // constructed non-detectable source
    let tree = Tree::new();
    let path = tree.file("unknown.m4a");
    let mut options = opt(&path);
    options.timestamp = None;
    options.auto = AutoTimestamp::Bare;
    let mut calls = 0;
    let mut seam = ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: undetected,
        model_detector: |_: &Path, _: Option<&str>| {
            calls += 1;
            Ok::<_, ModelDetectionError<()>>(Some(answer()))
        },
        manifest_lookup: lookup_none,
        generated_timestamp,
    };
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&options, &mut seam),
        Ok(ResolutionOutcome::Resolved { .. })
    ));
    assert_eq!(calls, 1);
}

#[test]
fn ac12c_unexpected_model_failure_is_named_refusal() {
    // constructed non-detectable source; deliberate divergence from detect_created.py:282-288
    let tree = Tree::new();
    let path = tree.file("unknown.m4a");
    let mut options = opt(&path);
    options.timestamp = None;
    let mut seam = ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: undetected,
        model_detector: |_: &Path, _: Option<&str>| {
            Err::<Option<DetectedTimestamp>, _>(ModelDetectionError::Failed("raw provider failure"))
        },
        manifest_lookup: lookup_none,
        generated_timestamp,
    };
    let error = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap_err();
    assert!(matches!(
        error,
        ResolutionError::ModelDetectionFailed { .. }
    ));
    assert!(error.message().contains("provide --timestamp"));
    assert!(!error.message().contains("raw provider failure"));

    let mut unavailable = ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: undetected,
        model_detector: |_: &Path, _: Option<&str>| {
            Err::<Option<DetectedTimestamp>, _>(ModelDetectionError::<&str>::Unavailable)
        },
        manifest_lookup: lookup_none,
        generated_timestamp,
    };
    let error =
        solstone_core_import::detect::resolve_import(&options, &mut unavailable).unwrap_err();
    assert!(matches!(error, ResolutionError::CouldNotDetectTimestamp));
    assert!(!error.message().contains("raw provider failure"));

    let mut none = ResolutionSeams {
        apple_detector: no_apple,
        claims: no_claim,
        deterministic_detector: undetected,
        model_detector: |_: &Path, _: Option<&str>| Ok::<_, ModelDetectionError<()>>(None),
        manifest_lookup: lookup_none,
        generated_timestamp,
    };
    let error = solstone_core_import::detect::resolve_import(&options, &mut none).unwrap_err();
    assert!(matches!(error, ResolutionError::CouldNotDetectTimestamp));
}

#[test]
fn ac16_corpus_directory_and_extension_boundaries() {
    // corpus bare::{UPPER.PDF,dir_pdf_in_subdir,dir_vault_3md_hidden,dir_vault_3md_nested,dir_vault_logseq,dir_only_images}
    // These faithful predicate stand-ins certify resolver dispatch/order only; source-body certification waits for the document port.
    let tree = Tree::new();
    let upper = tree.file("UPPER.PDF");
    let mut upper_seam = seams();
    upper_seam.claims = boundary_claim;
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&upper), &mut upper_seam),
        Ok(ResolutionOutcome::Resolved {
            source: ResolvedSource::Registry(RegistrySource::Document),
            ..
        })
    ));

    let sub_pdf = tree.0.join("dir_pdf_in_subdir");
    fs::create_dir_all(sub_pdf.join("nested")).unwrap();
    fs::write(sub_pdf.join("nested/document.pdf"), b"pdf").unwrap();
    let hidden = tree.0.join("dir_vault_3md_hidden");
    fs::create_dir_all(hidden.join(".hidden")).unwrap();
    for index in 0..3 {
        fs::write(
            hidden.join(".hidden").join(format!("{index}.md")),
            b"markdown",
        )
        .unwrap();
    }
    let images = tree.0.join("dir_only_images");
    fs::create_dir_all(&images).unwrap();
    fs::write(images.join("image.png"), b"image").unwrap();
    let nested = tree.0.join("dir_vault_3md_nested");
    fs::create_dir_all(nested.join("notes")).unwrap();
    for index in 0..3 {
        fs::write(
            nested.join("notes").join(format!("{index}.md")),
            b"markdown",
        )
        .unwrap();
    }
    let logseq = tree.0.join("dir_vault_logseq");
    fs::create_dir_all(logseq.join("logseq")).unwrap();
    for path in [&sub_pdf, &hidden, &images, &nested, &logseq] {
        let mut seam = seams();
        seam.claims = boundary_claim;
        assert!(matches!(
            solstone_core_import::detect::resolve_import(&opt(path), &mut seam),
            Err(ResolutionError::UnclaimedDirectory)
        ));
    }
}

#[test]
fn ac17_unclaimed_directory_refusal_follows_pdf_boundary() {
    // not measured — derived from cli.py:557-561 and :681-690
    let tree = Tree::new();
    let mut seam = seams();
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&tree.0), &mut seam),
        Err(ResolutionError::UnclaimedDirectory)
    ));
    let pdf = tree.0.with_extension("pdf");
    fs::rename(&tree.0, &pdf).unwrap();
    std::mem::forget(tree);
    let mut seam = seams();
    assert!(matches!(
        solstone_core_import::detect::resolve_import(&opt(&pdf), &mut seam),
        Err(ResolutionError::PdfRequiresDocumentImporter { .. })
    ));
    let _ = fs::remove_dir_all(pdf);
}

fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut rows = fs::read_dir(root)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (entry.path(), fs::read(entry.path()).unwrap_or_default())
        })
        .collect::<Vec<_>>();
    rows.sort();
    rows
}

#[test]
fn deterministic_only_none_skips_with_no_deterministic_match() {
    let tree = Tree::new();
    let file = tree.file("sample.txt");
    let mut options = opt(&file);
    options.deterministic_only = true;
    let mut seam = seams();
    seam.deterministic_detector = |_, _| None;
    let outcome = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
    assert_eq!(
        outcome,
        ResolutionOutcome::Skipped {
            reason: SkipReason::NoDeterministicMatch,
            detected_timestamp: None,
        }
    );
    let msg = solstone_core_import::cli_render::resolution_skipped(
        SkipReason::NoDeterministicMatch,
        false,
    );
    assert!(msg.contains("YYYYMMDD_HHMMSS"));
    let json = solstone_core_import::cli_render::resolution_skipped(
        SkipReason::NoDeterministicMatch,
        true,
    );
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        parsed,
        serde_json::json!({
            "status": "skipped",
            "reason": "no_deterministic_match"
        })
    );
}

#[test]
fn auto_adopts_none_none_no_fallback_errors_could_not_detect() {
    let tree = Tree::new();
    let file = tree.file("generic.bin");
    let mut options = opt(&file);
    options.auto = AutoTimestamp::Bare;
    let mut seam = seams();
    seam.deterministic_detector = |_, _| None;
    seam.model_detector = |_, _| Ok(None);
    let outcome = solstone_core_import::detect::resolve_import(&options, &mut seam);
    assert!(matches!(
        outcome,
        Err(ResolutionError::CouldNotDetectTimestamp)
    ));
}

#[test]
fn explicit_timestamp_wins_for_image_over_detector() {
    let tree = Tree::new();
    let file = tree.file("photo.jpg");
    let mut options = opt(&file);
    options.source = Some("image");
    options.timestamp = Some("20260301_120000");
    let mut seam = seams();
    seam.claims = |src, _| Ok(src == RegistrySource::Image);
    seam.deterministic_detector = |_, _| {
        Some(DetectedTimestamp::new(
            validate_timestamp("20260510_143000").unwrap(),
        ))
    };
    let outcome = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
    match outcome {
        ResolutionOutcome::Resolved {
            timestamp, source, ..
        } => {
            assert_eq!(source, ResolvedSource::Registry(RegistrySource::Image));
            assert_eq!(timestamp.as_str(), "20260301_120000");
        }
        _ => panic!("expected resolved outcome"),
    }
}

#[test]
fn fallback_is_an_explicit_option_for_generic_files_and_unknown_date_images() {
    let tree = Tree::new();
    let generic_file = tree.file("generic.bin");
    let mut generic_options = opt(&generic_file);
    generic_options.fallback_timestamp = Some("20260701_100000");
    let mut seam = seams();
    seam.deterministic_detector = |_, _| None;
    seam.model_detector = |_, _| Ok(None);
    let outcome =
        solstone_core_import::detect::resolve_import(&generic_options, &mut seam).unwrap();
    match outcome {
        ResolutionOutcome::Resolved { timestamp, .. } => {
            assert_eq!(timestamp.as_str(), "20260701_100000");
        }
        _ => panic!("expected resolved generic outcome"),
    }

    let image_file = tree.file("photo.jpg");
    let mut image_options = opt(&image_file);
    image_options.source = Some("image");
    image_options.fallback_timestamp = Some("20260701_100000");
    let mut seam2 = seams();
    seam2.claims = |src, _| Ok(src == RegistrySource::Image);
    seam2.deterministic_detector = |_, _| None;
    seam2.model_detector = |_, _| Ok(None);
    let image_outcome = solstone_core_import::detect::resolve_import(&image_options, &mut seam2);
    let ResolutionOutcome::Resolved { timestamp, .. } = image_outcome.unwrap() else {
        panic!("resolved fallback")
    };
    assert_eq!(timestamp.as_str(), "20260701_100000");
}

#[test]
fn structured_exports_route_to_generic_text_only_when_recognised_and_unclaimed() {
    let tree = Tree::new();
    let recognised = [
        (
            "telegram.json",
            r#"{"name":"Harbor","type":"personal_chat","id":1,"messages":[{"id":1,"type":"message","date":"2026-04-01T08:05:00","date_unixtime":"1775030700","from":"Mira","text":"Ready?"}]}"#,
        ),
        (
            "fireflies.csv",
            "Speaker,Start Time,End Time,Sentence\nMira,00:00:01,00:00:02,Ready?\n",
        ),
        ("whisper.tsv", "start\tend\ttext\n0\t1200\tReady?\n"),
        (
            "messages.html",
            r#"<!DOCTYPE html><html><body><div class="page_body chat_page"><div class="history"><div class="message default" id="m1"><div class="body"><div class="pull_right date details" title="01.04.2026 11:05:00 UTC+03:00">11:05</div><div class="from_name">Mira</div><div class="text">Ready?</div></div></div></div></div></body></html>"#,
        ),
    ];
    for (name, body) in recognised {
        let file = tree.file(name);
        fs::write(&file, body).unwrap();
        let mut options = opt(&file);
        options.timestamp = Some("20260701_100000");
        let mut seam = seams();
        let outcome = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap();
        assert!(
            matches!(
                outcome,
                ResolutionOutcome::Resolved {
                    source: ResolvedSource::GenericText,
                    ref stream,
                    ..
                } if stream == "import.text"
            ),
            "{name} should route to GenericText, got {outcome:?}"
        );
    }

    // Unrecognised structured files are refused and never fall through to GenericAudio.
    let unrecognised = [
        ("config.json", r#"{"host":"127.0.0.1","port":8080}"#),
        ("table.csv", "item,qty\nbolts,12\n"),
        ("table.tsv", "item\tqty\nbolts\t12\n"),
        (
            "page.html",
            "<!DOCTYPE html><html><body><p>Hello.</p></body></html>",
        ),
    ];
    for (name, body) in unrecognised {
        let file = tree.file(name);
        fs::write(&file, body).unwrap();
        let mut options = opt(&file);
        options.timestamp = Some("20260701_100000");
        let mut seam = seams();
        let err = solstone_core_import::detect::resolve_import(&options, &mut seam).unwrap_err();
        assert!(
            matches!(err, ResolutionError::UnrecognisedStructuredExport),
            "{name} must fail with UnrecognisedStructuredExport, got {err:?}"
        );
        assert_eq!(
            err.message(),
            "could not tell what kind of export this is; name it with --source, for example --source chatgpt"
        );
    }

    // Registry sweep still runs first: a claimed JSON or CSV goes to its registry source.
    let gemini = tree.file("gemini.json");
    fs::write(&gemini, r#"{"host":"ignored"}"#).unwrap();
    let mut gemini_opts = opt(&gemini);
    gemini_opts.timestamp = Some("20260701_100000");
    let mut gemini_seams = seams();
    gemini_seams.claims = |src, _| Ok(src == RegistrySource::Gemini);
    let outcome =
        solstone_core_import::detect::resolve_import(&gemini_opts, &mut gemini_seams).unwrap();
    assert!(matches!(
        outcome,
        ResolutionOutcome::Resolved {
            source: ResolvedSource::Registry(RegistrySource::Gemini),
            ..
        }
    ));

    let strava = tree.file("activities.csv");
    fs::write(&strava, "item,qty\nbolts,12\n").unwrap();
    let mut strava_opts = opt(&strava);
    strava_opts.timestamp = Some("20260701_100000");
    let mut strava_seams = seams();
    strava_seams.claims = |src, _| Ok(src == RegistrySource::Strava);
    let outcome =
        solstone_core_import::detect::resolve_import(&strava_opts, &mut strava_seams).unwrap();
    assert!(matches!(
        outcome,
        ResolutionOutcome::Resolved {
            source: ResolvedSource::Registry(RegistrySource::Strava),
            ..
        }
    ));
}
