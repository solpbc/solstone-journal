// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use solstone_core_journal_io::durability::{ArtifactId, DurabilityClass, artifacts};

/// Journal files read under their owning module's policy instead of the
/// shared durable readers. Other crates may observe these paths without
/// performing a durable read or repair.
const OWNER_MANAGED_PATHS: [&str; 10] = [
    // Provider install status: the installer reads it strictly and leaves a
    // damaged record in place; the thinking status reads it only to tell
    // whether a local model download is under way, and an unreadable record
    // reads as no download.
    "health/providers/local.json",
    // Push episode bookkeeping: owner_notice treats an unreadable record as
    // empty under its lock. Losing it can repeat a notice; no owner intent
    // or journal content is lost.
    "health/owner-notices.json",
    // Access-notice facts: one row per new device pairing or agent grant.
    // An unreadable file stays in place and is never replaced with an empty
    // list. Losing it can drop an unpublished notice; it does not change
    // who has access.
    "health/access-notice-facts.json",
    // Notification history: written under its own lock before delivery. An
    // unreadable record stays in place and the notice API reports unavailable;
    // it is never replaced with an empty list. Losing it drops the stored
    // notice text and read marks. Repeat suppression stays in owner-notices.
    "health/notifications.json",
    // Per-pairing alert pause state: written atomically under the push
    // registry lock as a sibling of push-registry.json so older binaries keep
    // reading the registry. A damaged record stays in place and fails closed,
    // suppressing deliveries and live alerts until repaired or removed.
    "config/push-alert-pause.json",
    // Kept copy of the signed security advisory: every read re-verifies the
    // signature and expiry, and an unreadable copy reads as no advisory until
    // the next daily fetch replaces it. Losing it flags nothing for a while;
    // no owner intent or journal content is lost.
    "health/security-advisory.json",
    // Monotonic local counter bumped on permanent Trash erasure to invalidate
    // staged export copies. Export reads fail closed on unreadable or damaged
    // records; no owner intent or journal content is lost.
    "health/trash-erasure-epoch.json",
    // Ephemeral local speech-to-text free-memory hold marker written by
    // transcribe on a memory deferral and cleared on the next successful
    // transcription. Thinking reads it read-only to surface a <24h recovery
    // banner; an unreadable or missing record reads as no hold and no owner
    // intent or journal content is lost.
    "health/stt-memory-hold.json",
    // What a hosted turn-off had shown before it deleted anything. One that
    // can't be read or belongs to another setup is no evidence, and then the
    // turn-off refuses; no owner intent or journal content is lost.
    "health/hosted-turn-off.json",
    // Which entities the journal has tried to label, and any new label waiting
    // for a second day. The label itself is on the entity. One that can't be
    // read is started again, at most one more call for each unlabeled entity;
    // no owner intent or journal content is lost.
    "health/entity-labels.json",
];

const NO_SEMANTIC_VARIANTS: [ArtifactId; 13] = [
    ArtifactId::DirectDoor,
    ArtifactId::DirectDoorGeneration,
    ArtifactId::CallosumSock,
    ArtifactId::GenerateSock,
    ArtifactId::ParakeetSock,
    ArtifactId::SpeakersInstallGeneration,
    ArtifactId::SpeakersInstallOwner,
    ArtifactId::AwarenessCurrent,
    ArtifactId::SegmentSpeakers,
    ArtifactId::SegmentSpeakerLabels,
    ArtifactId::SegmentSpeakerCorrections,
    ArtifactId::SegmentStream,
    ArtifactId::SegmentIngest,
];

#[test]
fn artifact_paths_are_unique_and_strict_artifacts_preserve_irreplaceable_evidence_and_owner_answers()
 {
    let mut seen_paths = BTreeSet::new();
    let mut must_be_valid_paths = Vec::new();

    for entry in artifacts() {
        assert!(
            seen_paths.insert(entry.path),
            "duplicate path in JOURNAL_ARTIFACTS: {}",
            entry.path
        );
        if entry.class == DurabilityClass::MustBeValid {
            must_be_valid_paths.push(entry.path);
        }
    }

    assert_eq!(
        must_be_valid_paths,
        vec![
            "config/journal.json",
            "health/owner-asks.json",
            "health/week-left-out.json",
            "solstone/apps/map/places.json",
            "solstone/apps/body/hidden-days.json",
            "facets/*/hidden-names.json",
            "tiles/registry.json",
            "config/speech-intent/*.json",
            "health/parent-loss/generations/*/census-obligation.json",
            "health/parent-loss/generations/*/census-started.json",
            "health/parent-loss/generations/*/census-refusal.json",
            // Owner-authored line answers that can't be rebuilt.
            "chronicle/**/talents/owner_line_labels.json",
        ],
        "MustBeValid artifacts must match the reviewed configuration, owner asks, week leave-outs, place names and hides, names hidden in a facet, retirement evidence and owner line answers; found: {:?}",
        must_be_valid_paths
    );
}

#[test]
fn no_semantic_variants_have_whole_json_or_socket_and_exist_in_registry() {
    let registered_ids: BTreeSet<ArtifactId> = artifacts().iter().map(|a| a.id).collect();
    for id in &NO_SEMANTIC_VARIANTS {
        assert!(
            registered_ids.contains(id),
            "NO_SEMANTIC_VARIANTS member {:?} is not in JOURNAL_ARTIFACTS",
            id
        );
    }
}

fn collect_production_rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name != "target"
                    && name != "tests"
                    && name != "fixtures"
                    && name != "contracts"
                    && !name.starts_with('.')
                {
                    collect_production_rust_files(&path, files);
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let path_str = path.to_string_lossy();
                let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !path_str.contains("/tests/")
                    && !path_str.contains("/fixtures/")
                    && !path_str.contains("repository-contracts")
                    && file_name != "tests.rs"
                    && !file_name.ends_with("_tests.rs")
                    && !file_name.contains("test_support")
                    && file_name != "durability.rs"
                {
                    files.push(path);
                }
            }
        }
    }
}

#[test]
fn production_file_collection_excludes_test_modules_and_keeps_production_checks() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path().join("src");
    fs::create_dir_all(src.join("worker/tests")).unwrap();
    for name in [
        "owner.rs",
        "contests.rs",
        "worker/owner.rs",
        "tests.rs",
        "worker/tests.rs",
        "worker/owner_tests.rs",
        "worker/tests/fixture.rs",
    ] {
        fs::write(src.join(name), "").unwrap();
    }
    let mut files = Vec::new();
    collect_production_rust_files(&src, &mut files);
    let actual: BTreeSet<_> = files
        .iter()
        .map(|path| path.strip_prefix(&src).unwrap().to_path_buf())
        .collect();
    let expected: BTreeSet<_> = ["owner.rs", "contests.rs", "worker/owner.rs"]
        .into_iter()
        .map(PathBuf::from)
        .collect();
    assert_eq!(actual, expected);
    assert_eq!(
        undeclared_journal_literal("root.join(\"health/unregistered-fixture.json\")"),
        vec!["health/unregistered-fixture.json"]
    );
}

fn matches_glob(pattern: &str, candidate: &str) -> bool {
    if pattern == candidate {
        return true;
    }
    let parts: Vec<&str> = pattern.split('*').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return true;
    }
    let mut remainder = candidate;
    if !pattern.starts_with('*') {
        if !remainder.starts_with(parts[0]) {
            return false;
        }
        remainder = &remainder[parts[0].len()..];
    }
    for &part in &parts[if pattern.starts_with('*') { 0 } else { 1 }..if pattern.ends_with('*') {
        parts.len()
    } else {
        parts.len() - 1
    }] {
        if let Some(pos) = remainder.find(part) {
            remainder = &remainder[pos + part.len()..];
        } else {
            return false;
        }
    }
    if !pattern.ends_with('*') {
        let last_part = parts[parts.len() - 1];
        if !remainder.ends_with(last_part) {
            return false;
        }
    }
    true
}

#[test]
fn every_artifact_has_owning_production_mention_outside_durability() {
    let crates_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .to_path_buf();

    let mut files = Vec::new();
    collect_production_rust_files(&crates_dir, &mut files);

    let mut combined_source = String::new();
    for file in &files {
        if let Ok(content) = fs::read_to_string(file) {
            combined_source.push_str(&content);
            combined_source.push('\n');
        }
    }

    // Keep substring matching (including prefixes) without rescanning the
    // entire workspace for each registry entry.
    let mentions: Vec<_> = combined_source
        .match_indices("ArtifactId::")
        .map(|(offset, _)| &combined_source[offset..])
        .collect();
    for entry in artifacts() {
        let variant_str = format!("{:?}", entry.id);
        let pattern = format!("ArtifactId::{variant_str}");
        if mentions.iter().any(|text| text.starts_with(&pattern)) {
            continue;
        }
        let has_special_reader = match entry.id {
            ArtifactId::JournalConfig => combined_source.contains("read_journal_config"),
            ArtifactId::ParentLossCensusStarted => {
                combined_source.contains(".join(\"census-started.json\")")
            }
            ArtifactId::ParentLossCensusRefusal => {
                combined_source.contains("fn legacy_refusal_marker(")
                    && combined_source.contains("\"census-refusal.json\"")
            }
            ArtifactId::CallosumSock => combined_source.contains("callosum.sock"),
            ArtifactId::GenerateSock => combined_source.contains("generate.sock"),
            ArtifactId::ParakeetSock => combined_source.contains("parakeet.sock"),
            ArtifactId::SyncHeartbeat => {
                combined_source.contains("fn classify_heartbeat")
                    || combined_source.contains("classify_heartbeat(")
            }
            ArtifactId::HealthMarkerStream
            | ArtifactId::HealthMarkerDaily
            | ArtifactId::HealthMarkerBody => {
                combined_source.contains("read_health_marker")
                    || combined_source.contains("HealthMarkerKind")
            }
            ArtifactId::SegmentSpeakers => combined_source.contains("speakers.json"),
            ArtifactId::SegmentSpeakerLabels => combined_source.contains("speaker_labels.json"),
            ArtifactId::SegmentSpeakerCorrections => {
                combined_source.contains("speaker_corrections.json")
            }
            ArtifactId::SegmentStream => combined_source.contains("stream.json"),
            ArtifactId::WeekLeftOut => combined_source.contains("week-left-out.json"),
            ArtifactId::BodyHiddenDays => combined_source.contains("body/hidden-days.json"),
            ArtifactId::MapPlaces => {
                combined_source.contains(".join(\"places.json\")")
                    && combined_source.contains("fn read_strict(")
            }
            ArtifactId::ProcessingDisplay => combined_source.contains("fn read_display_snapshot("),
            ArtifactId::SegmentIngest => combined_source.contains("ingest.json"),
            ArtifactId::TalentProvenance => combined_source.contains("talent-provenance"),
            ArtifactId::EntityAmbiguities => {
                combined_source.contains("ambiguities.jsonl")
                    || combined_source.contains("ambiguities_path")
                    || combined_source.contains("read_ambiguities")
            }
            ArtifactId::OperationalLog => {
                combined_source.contains("oplog--")
                    || combined_source.contains("classify_oplog_name")
            }
            ArtifactId::OffloadLedger => {
                combined_source.contains("fn catalog_day(")
                    && combined_source.contains("\"health/offload\"")
            }
            _ => false,
        };
        assert!(
            has_special_reader,
            "ArtifactId::{variant_str} at path {} has no owning production mention outside durability.rs",
            entry.path
        );
    }
}

#[test]
fn production_files_do_not_pass_durability_class_to_read_json_durable() {
    let crates_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .to_path_buf();

    let mut files = Vec::new();
    collect_production_rust_files(&crates_dir, &mut files);

    for file in &files {
        if let Ok(content) = fs::read_to_string(file)
            && content.contains("read_json_durable")
            && content.contains("DurabilityClass::")
        {
            panic!(
                "file {} must not pass DurabilityClass:: to read_json_durable",
                file.display()
            );
        }
    }
}

pub fn undeclared_journal_literal(src: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let known_paths: Vec<&str> = artifacts()
        .iter()
        .map(|a| a.path)
        .chain(OWNER_MANAGED_PATHS)
        .collect();

    for line in src.lines() {
        let is_candidate_line = line.contains("read_json(")
            || line.contains("join(\"")
            || line.contains("from_slice")
            || line.contains("from_str");
        if !is_candidate_line {
            continue;
        }

        let mut rest = line;
        while let Some(start) = rest.find('"') {
            rest = &rest[start + 1..];
            let Some(end) = rest.find('"') else { break };
            let literal = &rest[..end];
            rest = &rest[end + 1..];

            if literal.ends_with(".lock") || literal.ends_with(".tmp") {
                continue;
            }

            if literal.starts_with("health/")
                || literal.starts_with("config/")
                || literal.starts_with("chronicle/")
                || literal.starts_with("facets/")
                || literal.starts_with("entities/")
            {
                // Only consider structured artifact targets (.json, .jsonl, .sock, .check, .updated, or oplog)
                let is_artifact_path = literal.ends_with(".json")
                    || literal.ends_with(".jsonl")
                    || literal.ends_with(".sock")
                    || literal.ends_with(".check")
                    || literal.ends_with(".updated")
                    || literal.contains("oplog--");
                if !is_artifact_path {
                    continue;
                }

                let matches_known = known_paths
                    .iter()
                    .any(|&known| matches_glob(known, literal) || known.ends_with(literal));

                if !matches_known {
                    findings.push(literal.to_owned());
                }
            }
        }

        if (line.contains("from_slice") || line.contains("from_str"))
            && !line.contains("read_json_durable")
            && !line.contains("read_jsonl_durable")
            && let Some(comment_idx) = line.find("//")
        {
            let comment = line[comment_idx + 2..].trim();
            for word in comment.split_whitespace() {
                let clean = word.trim_matches(|c: char| {
                    !c.is_alphanumeric() && c != '/' && c != '.' && c != '-' && c != '_'
                });
                if clean.starts_with("health/")
                    || clean.starts_with("config/")
                    || clean.starts_with("chronicle/")
                {
                    findings.push(clean.to_owned());
                }
            }
        }
    }
    findings
}

fn strip_test_code(content: &str) -> String {
    let mut prod_lines = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "#[cfg(test)]"
            || trimmed.starts_with("#[cfg(all(test")
            || trimmed == "mod tests {"
            || trimmed == "mod test {"
            || trimmed == "#[test]"
            || trimmed == "#[tokio::test]"
        {
            break;
        }
        if !trimmed.starts_with("#[cfg(test)]") {
            prod_lines.push(line);
        }
    }
    prod_lines.join("\n")
}

#[test]
fn production_sources_contain_no_undeclared_journal_literals_or_raw_bypasses() {
    let crates_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .to_path_buf();

    let mut files = Vec::new();
    collect_production_rust_files(&crates_dir, &mut files);

    for file in &files {
        // Skip files that intentionally define or test the durability infrastructure or raw IO primitives
        let file_str = file.to_string_lossy().replace('\\', "/");
        if file_str.contains("solstone-core-journal-io/src/reader.rs")
            || file_str.contains("solstone-core-journal-io/src/atomic.rs")
            || file_str.contains("solstone-core-journal-config/src/config.rs")
            || file_str.contains("solstone-core-doctor/src/checks/journal_durability.rs")
        {
            continue;
        }

        if let Ok(content) = fs::read_to_string(file) {
            let prod_source = strip_test_code(&content);
            let findings = undeclared_journal_literal(&prod_source);
            if !findings.is_empty() {
                panic!(
                    "production file {} has undeclared journal literals / bypasses: {:?}",
                    file.display(),
                    findings
                );
            }
        }
    }
}
