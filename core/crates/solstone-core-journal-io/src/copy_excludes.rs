// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Journal-relative operational paths omitted from backups and portable copies.
//!
//! Raw content may have any plain filename, including writer-shaped temps and
//! locks. Keep ambiguous inert files: a name alone cannot establish ownership.

/// Root-relative patterns. `*` spans one component; `**` spans directories.
/// A matching directory also omits its descendants. The numeric day selector
/// uses eight `[0-9]` classes, shared with restic's glob syntax.
/// Marks a whole-journal restore started during setup, so it may finish by
/// removing what the snapshot doesn't hold. Local state: backups omit it.
pub const INIT_RESTORE_FILE: &str = "health/init-restore.json";

/// Monotonic local epoch bumped after every permanent Trash erasure so staged
/// export copies are invalidated immediately. Local state: backups and portable
/// copies omit it.
pub const TRASH_ERASURE_EPOCH_FILE: &str = "health/trash-erasure-epoch.json";

/// Only this exact journal-generated header marks a segment as unpublished
/// for a running restic backup. The marker itself contains no owner metadata.
pub const PENDING_LIBRARY_PHOTO_TAG: &str =
    r#"{"status":"pending","format":"solstone.photos-library/1"}"#;

pub const COPY_EXCLUDES: &[&str] = &[
    // Only the stopped, authenticated PDS snapshot can restore a writer.
    "pds",
    "indexer",
    "cache",
    ".cache",
    // Durable endpoint credentials, certificates, connected-agent ledgers, and
    // correction suggestions travel with the backup. Exclude only live sockets,
    // lock sidecars, atomic staging candidates, live posture projections, and
    // the short-lived one-shot solstone.me account-replace request.
    "mcp-endpoint/**/*.sock",
    "mcp-endpoint/**/*.lock",
    "mcp-endpoint/**/*.tmp",
    "mcp-endpoint/**/.tmp*",
    "mcp-endpoint/local-door-state.json",
    "mcp-endpoint/lan-door-state.json",
    "mcp-endpoint/byo-door-state.json",
    "mcp-endpoint/owner-state.json",
    "mcp-endpoint/owner-state.display.json",
    "mcp-endpoint/sme-account-replace.json",
    "config/*-sign-in.json*",
    // Deletion pivots must never be restored, including ambiguous raw names.
    "**/.removing_*",
    // A bundle on its way in. Nothing there is kept until it's been saved.
    "bundles/.workspace",
    // These namespaces are application-owned, unlike raw segment filenames.
    "health/sync",
    "health/brain.json",
    "health/init-restore.json",
    TRASH_ERASURE_EPOCH_FILE,
    // Short-lived local bearer JWT cache for Garmin Personal API.
    "health/garmin-bearer.json",
    // Local restore obligation. A snapshot must not import, overwrite, or erase it.
    crate::whole_journal_restore::WHOLE_JOURNAL_RESTORE_FILE,
    crate::whole_journal_restore::HOSTED_RECOVERY_FILE,
    // Local obligation: what an erase left for the backup to remove. A copy or
    // restore must not bring the list back, nor the names it holds.
    "health/backup-erase",
    // What a hosted turn-off had shown of this computer's setup before it
    // deleted anything. It can end only the turn-off that saved it.
    "health/hosted-turn-off.json",
    "health/!solstone-claim-00000000-*",
    "health/brain.log",
    "health/brain-fingerprint.key",
    "health/brain-refresh.lease",
    "health/supervisor.ready",
    "health/supervisor.start_time",
    // The Windows resident's own process identity and Callosum pipe file,
    // its counterparts of the pid, start time and socket above. Another
    // machine's copies would name a process this one is not running.
    "health/supervisor.process_instance",
    // A restore runs inside this computer's admitted process generation. The
    // snapshot's process identities and lease files cannot replace that authority.
    "health/parent-loss",
    "health/speakers-analyze",
    "health/callosum.pipe-*",
    "health/parakeet-cpp.placement",
    // Transient Unix-socket staging directory used during atomic rename of
    // health/parakeet.sock if the helper dies mid-bind.
    "health/.p-*",
    // Ephemeral host free-memory deferral marker for local speech-to-text.
    "health/stt-memory-hold.json",
    "health/scheduler.json",
    // The model-call line's waiting tickets belong to this computer's processes.
    "health/model-calls",
    // Live execution claims for retry-tracked work units belong to this host.
    "health/work-retry/claims",
    // Transient coalesced dirty-day markers for automatic activity media matching.
    "health/activity-media-pending",
    // What a model wrote before it ran out, kept about a week for diagnosis. A
    // backup or copy would keep it longer than that.
    "health/incomplete-answers",
    "health/**/*.sock",
    "health/**/*.pid",
    "health/**/*.port",
    "health/**/*.lock",
    "health/**/*.tmp",
    "health/**/.tmp*",
    // Per-day processing claims are process-local. Keep durable health records
    // and raw content, including a capture stream literally named health.
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/health/daily-units/*.lock",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/health/segment-think/**/*.lock",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/health/talent-provenance/**/*.lock",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/health/stream.updated.lock",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/health/daily.updated.lock",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/health/body.updated.lock",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/health/sense-day.lease",
    // Atomic candidates can contain credentials before their final rename.
    "config/**/*.lock",
    "config/**/*.tmp",
    "config/**/.tmp*",
    // Unpublished Photos Library copies are requested again after restore.
    "config/photos-library/.stage",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/photos/.library-photo-*",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/photos/*/library_photo.jpg",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/photos/*/library_photo_original.*",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/photos/*/library_photo_input.json",
    "chronicle/[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/photos/*/library_photo_read.json",
    // Rebuildable SQLite query cache inside the Photos Library holding area.
    // The plain JSON files beside it are the durable authority.
    "config/photos-library/selection/selection_cache.sqlite",
    "config/photos-library/selection/selection_cache.sqlite-wal",
    "config/photos-library/selection/selection_cache.sqlite-shm",
    "config/photos-library/selection/selection_cache.sqlite-journal",
    "link/**/*.lock",
    "link/**/*.tmp",
    "link/**/.tmp*",
    // This computer's hosted backup storage pass. Kept in the live journal and
    // portable exports; omitted from backups because restore issues a fresh pass.
    "backup/hosted/binding.json",
    "backup/**/*.lock",
    "backup/**/*.tmp",
    "backup/**/.tmp*",
    // A body import's sorted staging is rebuilt from its export. Its state file
    // is carried, so a restored journal still knows the run didn't finish.
    "imports/.apple_health-run/scan",
    "imports/.apple_health-run/placed",
    // Oura's run stages the pages it fetched, which a run fetches again.
    "imports/.oura-run/scan",
    "imports/.oura-run/placed",
    "imports/.oura-run/pages",
    // Garmin's run stages the pages it fetched, which a run fetches again.
    "imports/.garmin-run/scan",
    "imports/.garmin-run/placed",
    "imports/.garmin-run/pages",
    // A journal merge's own copies of recordings. What a run set aside, and its
    // decision log, are carried.
    "imports/archive-merge-work/extract-*",
    "imports/archive-merge-work/runs/*/staged-publish",
    // Uncommitted upload staging is rebuilt or resumed from the sending device.
    "imports/.save-tmp",
    "imports/.uploads",
    // Durable tiles registry, manifests, blobs, and per-tile stores travel with
    // the journal. Exclude ephemeral upload staging, locks, and atomic temps.
    "tiles/staging",
    "tiles/**/*.lock",
    "tiles/**/*.tmp",
    "tiles/**/.tmp*",
];

/// Whether a slash-separated journal-relative path is operational copy state.
pub fn copy_excluded(member: &str) -> bool {
    let components: Vec<_> = member.split('/').collect();
    COPY_EXCLUDES.iter().any(|pattern| {
        let pattern: Vec<_> = pattern.split('/').collect();
        prefix_matches(&pattern, &components)
    })
}

/// Filename classification only. Callers must separately require a regular file;
/// JSONL history, malformed names, directories and nested raw content are owner data.
pub fn is_runtime_log_path(member: &str) -> bool {
    use crate::operational_log::{OplogFormat, OplogNameClassification, classify_oplog_name};
    let parts = member.split('/').collect::<Vec<_>>();
    if parts.len() != 4 || parts[1].len() != 8 || !parts[1].bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let roots_match = if cfg!(windows) {
        parts[0].eq_ignore_ascii_case("chronicle") && parts[2].eq_ignore_ascii_case("health")
    } else {
        parts[0] == "chronicle" && parts[2] == "health"
    };
    roots_match
        && matches!(classify_oplog_name(std::ffi::OsStr::new(parts[3])),
        OplogNameClassification::Candidate(Ok(name)) if name.format() == OplogFormat::Log)
}

/// Exact database filenames in mixed owner/application namespaces.
pub const LEGACY_DAY_DATABASES: &[&str] = &["indexer.sqlite", "transcripts.sqlite"];
pub const BODY_DATABASES: &[&str] = &["health-dedupe.sqlite", ".health-dedupe.sqlite.rebuild"];
pub const SQLITE_SUFFIXES: &[&str] = &["", "-wal", "-shm", "-journal"];

/// A directory with one of these names is owner content, never a database prune.
pub fn copy_file_excluded(member: &str) -> bool {
    let parts: Vec<_> = member.split('/').collect();
    let (name, databases) = match parts.as_slice() {
        ["imports", name] => (*name, BODY_DATABASES),
        ["chronicle", day, "indexer", name]
            if day.len() == 8 && day.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            (*name, LEGACY_DAY_DATABASES)
        }
        _ => return false,
    };
    databases.iter().any(|database| {
        SQLITE_SUFFIXES.iter().any(|suffix| {
            name.strip_prefix(database)
                .is_some_and(|tail| tail == *suffix)
        })
    })
}

fn prefix_matches(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => true,
        Some((&"**", rest)) => (0..=path.len()).any(|skip| prefix_matches(rest, &path[skip..])),
        Some((first, rest)) => path.split_first().is_some_and(|(name, tail)| {
            component_matches(first, name) && prefix_matches(rest, tail)
        }),
    }
}

fn component_matches(pattern: &str, name: &str) -> bool {
    // Keep the journal day selector identical to restic's numeric glob.
    if pattern == "[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]" {
        return name.len() == 8 && name.bytes().all(|byte| byte.is_ascii_digit());
    }
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let pieces: Vec<_> = parts.collect();
    let Some((last, middle)) = pieces.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        let Some(index) = rest.find(part) else {
            return false;
        };
        rest = &rest[index + part.len()..];
    }
    rest.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::{copy_excluded, copy_file_excluded};

    #[test]
    fn live_pds_is_never_a_portable_copy() {
        assert!(copy_excluded("pds/live/store/data/accounts.sqlite"));
        assert!(copy_excluded("pds/local.json"));
        assert!(!copy_excluded("imports/pds/data"));
    }

    /// The deletion record must reach every backup and come back on restore.
    #[test]
    fn photos_backup_begins_with_published_content() {
        let prefix = "chronicle/20261201/photos";
        for raw in [
            "120000_0/library_photo.jpg",
            "120000_0/library_photo_input.json",
            "120000_0/library_photo_read.json",
            ".library-photo-asset/events.jsonl",
        ] {
            assert!(copy_excluded(&format!("{prefix}/{raw}")));
        }
        assert!(!copy_excluded(&format!("{prefix}/120000_0/original.jpg")));
        assert!(!copy_excluded(
            "chronicle/20261201/another/120000_0/library_photo.jpg"
        ));
    }

    #[test]
    fn the_deletion_record_is_always_copied() {
        let entry = "config/removals/20261108T170000000Z-0a1b2c3d-0000.json";
        assert!(!copy_excluded(entry));
        assert!(!copy_file_excluded(entry));
        assert!(!copy_excluded("config/removals"));
    }

    #[test]
    fn a_body_runs_staging_is_left_out_and_its_state_is_carried() {
        assert!(copy_excluded("imports/.apple_health-run/scan/000001.run"));
        assert!(copy_excluded("imports/.apple_health-run/placed/000000.run"));
        assert!(!copy_excluded("imports/.apple_health-run/state.json"));
        assert!(!copy_excluded("imports/20261104_120000/body-touched.jsonl"));
    }

    #[test]
    fn an_oura_runs_staging_and_pages_are_left_out_and_its_state_is_carried() {
        assert!(copy_excluded("imports/.oura-run/scan/000001.run"));
        assert!(copy_excluded("imports/.oura-run/placed/000000.run"));
        assert!(copy_excluded("imports/.oura-run/pages/index.json"));
        assert!(copy_excluded("imports/.oura-run/pages/sleep/0-0.json"));
        assert!(!copy_excluded("imports/.oura-run/state.json"));
        assert!(!copy_excluded("imports/.oura-zone.json"));
        assert!(!copy_excluded("imports/.oura-coverage.json"));
        assert!(!copy_excluded("imports/oura.json"));
    }

    #[test]
    fn a_merges_own_copies_are_left_out_and_its_records_are_carried() {
        let work = "imports/archive-merge-work";
        let recording = "chronicle/20260311/120000_60/audio.flac";
        assert!(copy_excluded(&format!("{work}/extract-0a1b/{recording}")));
        assert!(copy_excluded(&format!(
            "{work}/runs/0a1b/staged-publish/{recording}"
        )));
        for kept in [
            "decision-log.jsonl",
            "staged-entities/a/entity.json",
            "publish-undo/entities/a/entity.json",
        ] {
            assert!(!copy_excluded(&format!("{work}/runs/0a1b/{kept}")));
        }
    }

    #[test]
    fn a_bundle_on_its_way_in_is_left_out_and_a_finished_one_stays() {
        let id = "0123456789abcdef0123456789abcdef";
        assert!(copy_excluded("bundles/.workspace"));
        assert!(copy_excluded(&format!("bundles/.workspace/{id}/job.json")));
        assert!(copy_excluded(&format!(
            "bundles/.removing_{id}/bundle.json"
        )));
        assert!(!copy_excluded(&format!("bundles/{id}/bundle.json")));
        assert!(!copy_excluded(&format!("bundles/{id}/batches/1/text")));
        assert!(!copy_excluded("imports/bundles/.workspace"));
    }

    #[test]
    fn uncommitted_import_upload_staging_is_left_out_and_committed_imports_stay() {
        assert!(copy_excluded("imports/.save-tmp/.tmp12345"));
        assert!(copy_excluded(
            "imports/.uploads/550e8400-e29b-41d4-a716-446655440000/payload.part"
        ));
        assert!(copy_excluded(
            "imports/.uploads/550e8400-e29b-41d4-a716-446655440000/meta.json"
        ));
        assert!(!copy_excluded("imports/20261124_120000/import.json"));
        assert!(!copy_excluded("imports/20261124_120000/export.zip"));
    }

    #[test]
    fn database_files_match_only_exact_operational_slots() {
        for member in [
            "imports/health-dedupe.sqlite",
            "imports/.health-dedupe.sqlite.rebuild-journal",
            "chronicle/20260101/indexer/indexer.sqlite-wal",
            "chronicle/20260101/indexer/transcripts.sqlite-shm",
        ] {
            assert!(copy_file_excluded(member), "{member}");
        }
        for member in [
            "imports/health-dedupe.sqlite-notes",
            "imports/health-dedupe.sqlite/original.key",
            "chronicle/20260101/indexer/120000_60.sqlite",
            "chronicle/20260101/indexer/indexer.sqlite/original.key",
            "chronicle/20260101/indexer/indexer.sqlite.lock",
        ] {
            assert!(!copy_file_excluded(member), "{member}");
        }
    }

    #[test]
    fn operational_paths_are_rooted_and_owner_names_survive() {
        for path in [
            "indexer/journal.sqlite-wal",
            "cache/providers/model",
            "health/brain-fingerprint.key",
            "health/whole-journal-restore.json",
            "health/callosum.sock",
            "health/generate.sock",
            "health/parakeet.sock",
            "health/parakeet.bind.lock",
            "health/.p-deadbeef/s",
            "health/model-calls/wait-1-00000000000000000001-00000000000000000001-a.ticket",
            "health/incomplete-answers/20261205.jsonl",
            "health/incomplete-answers/20261205.wedged-1764932100-line-2.jsonl",
            "health/callosum.pipe-secret",
            "health/supervisor.process_instance",
            "health/parent-loss/active-generation.json",
            "health/parent-loss/coordinator.lease",
            "health/parent-loss/generations/3/admissions/sense-1/acknowledgement.json",
            "health/speakers-analyze/install-generation.json",
            "health/speakers-analyze/owner.json",
            "health/locks/backup-activity.lock",
            "chronicle/20261003/health/daily-units/u-entities%3Aentity_suggest.f-personal.execution.lock",
            "chronicle/20261003/health/daily-units/u-entities%3Aentity_suggest.f-personal.json.lock",
            "chronicle/20260929/health/segment-think/import.document/120001_0.lock",
            "chronicle/20260929/health/talent-provenance/activity-inputs/personal/activity.json.lock",
            "chronicle/20260929/health/stream.updated.lock",
            "chronicle/20260929/health/daily.updated.lock",
            "chronicle/20260929/health/body.updated.lock",
            "chronicle/20260929/health/sense-day.lease",
            "health/sync/state",
            "mcp-endpoint/.create.lock",
            "mcp-endpoint/.door-state-publication.lock",
            "mcp-endpoint/oauth.json.lock",
            "mcp-endpoint/correction-suggestions/suggestions.lock.lock",
            "mcp-endpoint/direct.sock",
            "mcp-endpoint/byo/ingress.sock",
            "mcp-endpoint/byo/cutover.sock",
            "mcp-endpoint/nested/x.sock",
            "mcp-endpoint/oauth.json.tmp",
            "mcp-endpoint/.tmp_123_4.tmp",
            "mcp-endpoint/_tmp_123_4.tmp",
            "mcp-endpoint/.stage_123_4.tmp",
            "mcp-endpoint/_stage_123_4.tmp",
            "mcp-endpoint/.tmp_direct",
            "mcp-endpoint/tls/.tmp_123_4",
            "mcp-endpoint/local-door-state.json",
            "mcp-endpoint/lan-door-state.json",
            "mcp-endpoint/byo-door-state.json",
            "mcp-endpoint/owner-state.json",
            "mcp-endpoint/owner-state.display.json",
            "mcp-endpoint/sme-account-replace.json",
            "mcp-endpoint/nested/.removing_old/key",
            "config/chatgpt-sign-in.json",
            "config/chatgpt-sign-in.json.lock",
            "config/chatgpt-sign-in.json.unreadable-1",
            "config/plaud-sign-in.json",
            "config/plaud-sign-in.json.lock",
            "config/plaud-sign-in.json.renewal",
            "config/plaud-sign-in.json.unreadable-1",
            "config/.tmp_123_4.tmp",
            "config/_stage_123_4.tmp",
            "link/ca/.tmp_123_4.tmp",
            "link/.tmp_mode_123_4.tmp",
            "backup/hosted/.tmp_123_4.tmp",
            "chronicle/20260101/source/.removing_120000_60/tombstone.json",
            ".removing_old/file",
            "chronicle/20260101/120000_60/.removing_original",
            "imports/item/deep/.removing_old/file",
        ] {
            assert!(copy_excluded(path), "operational path included: {path}");
        }
        assert!(
            !copy_excluded("chronicle/20261205/.p-deadbeef/s"),
            "staging dir exclusion must stay rooted under health/"
        );
        assert!(
            !copy_excluded("health/parakeet-notes.json"),
            "non-staging health files must survive"
        );
        for path in [
            "entities/cache/entity.json",
            "config/journal.json",
            "config/sign-in.json",
            "config/plaud-notes.json",
            "owner/config/plaud-sign-in.json",
            "mcp-endpoint",
            "mcp-endpoint/pop.ed25519.pk8",
            "mcp-endpoint/tokens.json",
            "mcp-endpoint/oauth.json",
            "mcp-endpoint/permissions.json",
            "mcp-endpoint/agent-state.json",
            "mcp-endpoint/correction-suggestions/settings.json",
            "mcp-endpoint/correction-suggestions/records/r1.json",
            "mcp-endpoint/correction-suggestions/ask-outcomes/s1-accept.json",
            "mcp-endpoint/correction-suggestions/ask-outcomes/s1-undo.json",
            "mcp-endpoint/tls/account-production.pk8",
            "mcp-endpoint/tls/account-staging.pk8",
            "mcp-endpoint/tls/state.json",
            "mcp-endpoint/tls/renewal.json",
            "mcp-endpoint/tls/issuance.json",
            "mcp-endpoint/lan-ca.key",
            "mcp-endpoint/lan-ca.pem",
            "mcp-endpoint/lan-leaf.pem",
            "mcp-endpoint/lan-tls.pem",
            "mcp-endpoint/byo/accounts/a/account.pk8",
            "mcp-endpoint/byo/accounts/a/account.uri",
            "mcp-endpoint/byo/certs/h/1/state.json",
            "mcp-endpoint/byo/certs/h/1/renewal.json",
            "mcp-endpoint/byo/certs/h/1/issuance.json",
            "mcp-endpoint/byo/relay/client-key",
            "mcp-endpoint/byo/relay/known-host",
            "mcp-endpoint/sme-account-replaced.json",
            "mcp-endpoint/sme-account-replaced-seen.json",
            "imports/item/mcp-endpoint/owner-state.json",
            "imports/item/mcp-endpoint/pop.ed25519.pk8",
            "imports/item/mcp-endpoint/.create.lock",
            "imports/item/mcp-endpoint/.tmp_direct",
            "imports/item/mcp-endpoint/sme-account-replace.json",
            "imports/item/mcp-endpoint/byo/ingress.sock",
            "facets/indexer/facet.json",
            "imports/item/source.key",
            "imports/item/cache/a.sqlite",
            "imports/health-dedupe.sqlite/original.key",
            "imports/health-dedupe.sqlite-notes/original.key",
            "chronicle/20260101/indexer/120000_60.sqlite/original.key",
            "chronicle/20260101/indexer/indexer.sqlite/original.key",
            "imports/item/.removing",
            "imports/item/notes.removing_original",
            "chronicle/20260101/indexer/120000_60/original.key",
            "chronicle/20260101/source/120000_60/brain.json",
            "chronicle/20260101/source/120000_60/audio.jsonl.lock",
            "chronicle/20260101/source/120000_60/.tmp_123_4.tmp",
            "entities/indexer/brain-fingerprint.key",
            "facets/cache/note.tmp",
            "health/retention.log",
            "health/parent-loss-notes/original.json",
            "health/speakers-analyze-notes/owner.json",
            "chronicle/20261112/health/120000_60/oplog--raw.log",
            "chronicle/20261112/health/120000_60/health/parent-loss/active-generation.json",
            "chronicle/notes/health/oplog--owner.log",
            "health/pruning-runs/run.jsonl",
            "health/incomplete-answers-notes/20261205.jsonl",
            "chronicle/20260101/health/incomplete-answers/20261205.jsonl",
            "chronicle/20260101/health/talent-provenance/run.json",
            "chronicle/20261003/health/daily-units/u-entities%3Aentity_suggest.f-personal.json",
            "chronicle/20261003/import.audio/120001_7/owner.execution.lock",
            "chronicle/20261003/health/daily-units-original/owner.execution.lock",
            "chronicle/20260929/health/segment-think-original/owner.lock",
            "chronicle/20260929/health/120001_0/owner.lock",
            "chronicle/20260929/health/talent-provenance/activity-inputs/personal/activity.json",
            "chronicle/20260929/health/stream.updated",
            "chronicle/20260929/health/daily.updated",
            "chronicle/20260929/health/sense-day.lease-notes",
            "chronicle/notes/health/segment-think/import.document/120001_0.lock",
            "chronicle/notes/health/daily-units/owner.execution.lock",
            "chronicle/2026a003/health/daily-units/owner.execution.lock",
            "chronicle/202610031/health/daily-units/owner.execution.lock",
        ] {
            assert!(!copy_excluded(path), "owner path excluded: {path}");
        }
    }

    #[test]
    fn tiles_durable_state_travels_and_staging_locks_temps_are_excluded() {
        for excluded in [
            "tiles/staging",
            "tiles/staging/staging.lock",
            "tiles/staging/tu_000000000000000000000001/meta.json",
            "tiles/staging/tu_000000000000000000000001/files/abcd",
            "tiles/registry.json.lock",
            "tiles/.tmp_1_2.tmp",
            "tiles/blobs/.tmp_1_2.tmp",
            "tiles/manifests/.stage_1_2.tmp",
            "tiles/stores/tl_000000000000000000000001.json.tmp",
            "tiles/.removing_old/x",
        ] {
            assert!(copy_excluded(excluded), "should be excluded: {excluded}");
        }
        for kept in [
            "tiles",
            "tiles/registry.json",
            "tiles/manifests/bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4.cbor",
            "tiles/blobs/bafkreie2grvv6epokcwlxyj3dexqf2hkhuwxop2pg4p7koagzmg3frn4xi",
            "tiles/stores/tl_000000000000000000000001.json",
            "imports/item/tiles/staging/meta.json",
        ] {
            assert!(!copy_excluded(kept), "should be kept: {kept}");
        }
    }

    #[test]
    fn work_retry_claims_are_left_out_and_retry_records_stay() {
        let id = "a".repeat(64);
        for excluded in [
            "health/work-retry/claims".to_owned(),
            "health/work-retry/claims/sentinel".to_owned(),
            format!("health/work-retry/claims/{id}.execution.lock"),
            "health/work-retry/records.lock".to_owned(),
            "health/work-retry/execution-claims.lock".to_owned(),
        ] {
            assert!(copy_excluded(&excluded), "should be excluded: {excluded}");
        }
        for kept in [
            "health/work-retry/claims-notes/record.json".to_owned(),
            format!("health/work-retry/{id}.json"),
        ] {
            assert!(!copy_excluded(&kept), "should be kept: {kept}");
        }
    }

    #[test]
    fn hosted_binding_is_excluded_from_backups_while_nested_owner_paths_stay() {
        assert!(copy_excluded("backup/hosted/binding.json"));
        assert!(copy_excluded("backup/hosted/binding.json.lock"));
        assert!(copy_excluded("backup/hosted/pass-rotation.lock"));
        assert!(!copy_excluded("backup/hosted/note.txt"));
        assert!(!copy_excluded("imports/item/backup/hosted/binding.json"));
    }
}
