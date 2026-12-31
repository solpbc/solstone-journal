// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Remembered journal folders, overlap checks, backup sharing, and same-mark
//! inspection for the Windows journal app.
//!
//! Kept platform-neutral so routine unit tests run on both Linux and Windows.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};
use solstone_core_journal_io::path_overlap::{candidate_overlaps_known, normalized_path_key};

const MAX_METADATA_BYTES: u64 = 1024 * 1024;
const MAX_SIBLING_INDEX: u32 = 999;

/// Single backend operation gate shared across service actions (`start`, `stop`,
/// `restart`, `signIn`, `resetDashboardPin`) and folder transitions
/// (`startNewJournal`, `switchJournal`).
#[derive(Clone, Default)]
pub struct OpGate {
    busy: Arc<AtomicBool>,
}

pub struct OpGuard {
    busy: Arc<AtomicBool>,
}

impl Drop for OpGuard {
    fn drop(&mut self) {
        self.busy.store(false, Ordering::SeqCst);
    }
}

impl OpGate {
    pub fn try_acquire(&self) -> Option<OpGuard> {
        self.busy
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| OpGuard {
                busy: Arc::clone(&self.busy),
            })
    }

    pub fn is_busy(&self) -> bool {
        self.busy.load(Ordering::SeqCst)
    }
}

/// Why starting a new journal or switching to another journal is blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalChangeBlock {
    /// `setup-continuation.json` is pending (or `session.continuation_pending` is set).
    Continuation,
    /// `setup-continuation.json` could not be read or parsed (fail-closed; not
    /// reported as a pending continuation so the pane never tells the owner to
    /// finish setup in the solstone app when the marker itself is unreadable).
    ContinuationUnreadable,
    /// Another backend operation or setup turn is currently running.
    Busy,
}

impl JournalChangeBlock {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Continuation => "continuation",
            Self::ContinuationUnreadable => "continuation_unreadable",
            Self::Busy => "busy",
        }
    }

    pub const fn error_key(self) -> &'static str {
        match self {
            // Distinct unreadable copy so neither backend refusals nor the pane
            // tell the owner to finish setup when the marker itself cannot be read.
            Self::Continuation => "error.setup.continuation",
            Self::ContinuationUnreadable => "error.setup.continuation.unreadable",
            Self::Busy => "error.operation.busy",
        }
    }
}

/// Session and gate flags evaluated alongside `setup-continuation.json`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JournalChangeFlags {
    pub session_busy: bool,
    pub continuation_pending: bool,
    pub op_inflight: bool,
}

/// Whether `session` is currently busy with a setup flow turn or running setup.
pub fn session_is_busy(session: &crate::setup_flow::Session) -> bool {
    session.busy
        || session.setup_running
        || session.inflight.is_some()
        || session.page_attempt == crate::setup_flow::PageAttempt::Dispatching
}

/// Return why starting a new journal or switching to another journal is blocked,
/// or `None` when permitted.
///
/// Fails closed with `Continuation` when `setup-continuation.json` is pending
/// and `ContinuationUnreadable` when it cannot be read or parsed, matching the
/// macOS app's continuation lock and taking precedence over transient busy
/// flags so an active continuation explanation does not disappear during brief
/// refreshes.
pub fn journal_change_block_from_flags(
    flags: JournalChangeFlags,
    state_dir: &Path,
) -> Option<JournalChangeBlock> {
    if flags.continuation_pending {
        return Some(JournalChangeBlock::Continuation);
    }
    match crate::setup_handoff::read_pending(state_dir) {
        Ok(None) => {}
        Ok(Some(_)) => return Some(JournalChangeBlock::Continuation),
        Err(error) => {
            log::warn!(
                "setup-continuation.json unreadable; failing closed on journal change: {error}"
            );
            return Some(JournalChangeBlock::ContinuationUnreadable);
        }
    }
    if flags.op_inflight || flags.session_busy {
        return Some(JournalChangeBlock::Busy);
    }
    None
}

/// Convenience wrapper over [`journal_change_block_from_flags`] for a live session.
pub fn journal_change_block(
    session: &crate::setup_flow::Session,
    op_inflight: bool,
    state_dir: &Path,
) -> Option<JournalChangeBlock> {
    journal_change_block_from_flags(
        JournalChangeFlags {
            session_busy: session_is_busy(session),
            continuation_pending: session.continuation_pending,
            op_inflight,
        },
        state_dir,
    )
}

/// Existing remembered folders other than `current`, most recent first.
pub fn other_journal_roots(known: &[String], current: Option<&str>) -> Vec<String> {
    let current_key = current
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(|path| normalized_path_key(Path::new(path)));
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for entry in known.iter().rev() {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = normalized_path_key(Path::new(trimmed));
        if current_key.as_deref() == Some(key.as_str()) || seen.contains(&key) {
            continue;
        }
        if Path::new(trimmed).is_dir() {
            seen.push(key);
            out.push(trimmed.to_owned());
        }
    }
    out
}

/// Most recently left existing journal folder reachable from setup.
///
/// While creating a new journal, prefers the in-memory `left_journal` first so
/// `go back` offers the journal the owner just left even when other folders are
/// remembered and setup has not rebound away from `left_journal` yet. Falls back
/// to persistent `known` so quitting and relaunching mid-setup keeps `go back`
/// visible.
pub fn return_journal_root(
    known: &[String],
    active_journal: Option<&str>,
    left_journal: Option<&str>,
    creating_new_journal: bool,
) -> Option<String> {
    if creating_new_journal
        && let Some(left) = left_journal.map(str::trim).filter(|path| !path.is_empty())
        && Path::new(left).is_dir()
    {
        return Some(left.to_owned());
    }
    other_journal_roots(known, active_journal)
        .into_iter()
        .next()
}

/// Envelope pushed to the webview when a background setup-flow event finishes.
pub fn flow_envelope(view: Value, block: Option<JournalChangeBlock>) -> Value {
    json!({
        "type": "flow",
        "view": view,
        "can_change_journal": block.is_none(),
        "can_change_journal_reason": block.map(JournalChangeBlock::as_str),
    })
}

/// Reply envelope sent for a `flow` IPC command, keeping `value` as the raw
/// setup-flow view while carrying the post-turn `can_change_journal` state.
pub fn flow_reply(id: &Value, view: Value, block: Option<JournalChangeBlock>) -> Value {
    json!({
        "type": "reply",
        "id": id,
        "ok": true,
        "value": view,
        "can_change_journal": block.is_none(),
        "can_change_journal_reason": block.map(JournalChangeBlock::as_str),
    })
}

/// Whether `candidate` equals, encloses, or sits inside any folder in `known` or
/// `current`, excluding entries matching `exclude` by normalized path key.
///
/// Fails closed (`true`) when `candidate` itself cannot be resolved (for example
/// a symlink loop or unreadable ancestor). When a remembered entry lives on an
/// unmounted drive or offline share, falls back to lexical overlap.
pub fn folders_overlap_any(
    candidate: &Path,
    known: &[String],
    current: Option<&str>,
    exclude: Option<&str>,
) -> bool {
    let exclude_key = exclude
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(|path| normalized_path_key(Path::new(path)));
    for entry in known
        .iter()
        .map(String::as_str)
        .chain(current)
        .map(str::trim)
        .filter(|path| !path.is_empty())
    {
        let entry_key = normalized_path_key(Path::new(entry));
        if exclude_key.as_deref() == Some(entry_key.as_str()) {
            continue;
        }
        match candidate_overlaps_known(candidate, Path::new(entry)) {
            Ok(true) | Err(_) => return true,
            Ok(false) => {}
        }
    }
    false
}

/// Pick the first free sibling default folder under `home` (`journal`,
/// `journal-2`, ..., `journal-999`) that does not exist and does not overlap
/// any known or current journal folder.
pub fn next_free_journal_root(home: &Path, known: &[String], current: Option<&str>) -> PathBuf {
    for index in 1..=MAX_SIBLING_INDEX {
        let name = if index == 1 {
            "journal".to_owned()
        } else {
            format!("journal-{index}")
        };
        let candidate = home.join(name);
        if std::fs::symlink_metadata(&candidate).is_ok() {
            continue;
        }
        if !folders_overlap_any(&candidate, known, current, None) {
            return candidate;
        }
    }
    home.join(format!("journal-{}", MAX_SIBLING_INDEX + 1))
}

fn read_json_bounded(path: &Path) -> Option<Value> {
    let file = File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(MAX_METADATA_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_METADATA_BYTES {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

/// Read the hosted backup prefix if and only if encrypted backup operated by
/// sol pbc is enabled and bound to a non-empty prefix.
///
/// Own-storage (`byo`) backups return `None` because a restore preserves prior
/// backups there and needs no extra warning.
pub fn read_hosted_backup_prefix(root: &Path) -> Option<String> {
    let journal = read_json_bounded(&root.join("config").join("journal.json"))?;
    let backup = journal.get("backup")?;
    if backup.get("enabled").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    if backup.get("mode").and_then(Value::as_str) != Some("operated") {
        return None;
    }
    let binding = read_json_bounded(&root.join("backup").join("hosted").join("binding.json"))?;
    binding
        .get("prefix")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|prefix| !prefix.is_empty())
        .map(str::to_owned)
}

/// Read `<root>/link/ca/state.json` `instance_id` for same-mark detection.
pub fn read_instance_id(root: &Path) -> Option<String> {
    let state = read_json_bounded(&root.join("link").join("ca").join("state.json"))?;
    state
        .get("instance_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewJournalConfirm {
    pub hosted: bool,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchConfirm {
    pub hosted_share_other: Option<String>,
    pub same_mark: bool,
    pub title: String,
    pub body: String,
}

/// Build structured confirmation data for starting a new journal from `current`.
pub fn inspect_new_journal_confirm(current: &Path) -> NewJournalConfirm {
    let current_text = current.to_string_lossy();
    let hosted = read_hosted_backup_prefix(current).is_some();
    let mut paragraphs = vec![crate::i18n::strings(
        "location.start.new.journal.confirm",
        &[("path", current_text.as_ref())],
    )];
    if hosted {
        paragraphs.push(crate::i18n::text("location.new.journal.hosted.share"));
    }
    NewJournalConfirm {
        hosted,
        title: crate::i18n::text("location.start.new.journal.confirm.title"),
        body: paragraphs.join("\n\n"),
    }
}

/// Build structured confirmation data for switching to `target`.
///
/// When `leaving_setup` is `true`, the leading line says setup stops rather
/// than naming a running journal. `target` itself is excluded from `others`
/// by `normalized_path_key` so differing case or trailing slashes never
/// produce a self-sharing warning.
pub fn inspect_switch_confirm(
    target: &Path,
    current: Option<&Path>,
    known: &[String],
    leaving_setup: bool,
) -> SwitchConfirm {
    let target_text = target.to_string_lossy();
    let target_key = normalized_path_key(target);
    let mut others: Vec<PathBuf> = Vec::new();
    let mut seen: Vec<String> = vec![target_key];
    for candidate in current
        .into_iter()
        .map(Path::to_path_buf)
        .chain(known.iter().rev().map(PathBuf::from))
    {
        if candidate.as_os_str().is_empty() {
            continue;
        }
        let key = normalized_path_key(&candidate);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        others.push(candidate);
    }

    let hosted_share_other = read_hosted_backup_prefix(target).and_then(|target_prefix| {
        others.iter().find_map(|other| {
            (read_hosted_backup_prefix(other).as_deref() == Some(target_prefix.as_str()))
                .then(|| other.to_string_lossy().into_owned())
        })
    });
    let same_mark = read_instance_id(target).is_some_and(|target_id| {
        others
            .iter()
            .any(|other| read_instance_id(other).as_deref() == Some(target_id.as_str()))
    });

    let mut paragraphs = Vec::new();
    if leaving_setup {
        paragraphs.push(crate::i18n::text("location.leave.setup.confirm"));
    } else if let Some(current) = current {
        let current_text = current.to_string_lossy();
        paragraphs.push(crate::i18n::strings(
            "location.switch.confirm",
            &[("path", current_text.as_ref())],
        ));
    } else {
        paragraphs.push(crate::i18n::text("location.leave.setup.confirm"));
    }
    if let Some(other) = hosted_share_other.as_deref() {
        paragraphs.push(crate::i18n::strings(
            "location.shared.hosted",
            &[("path", other)],
        ));
    }
    if same_mark {
        paragraphs.push(crate::i18n::text("location.same.mark"));
    }

    SwitchConfirm {
        hosted_share_other,
        same_mark,
        title: crate::i18n::strings(
            "location.switch.confirm.title",
            &[("path", target_text.as_ref())],
        ),
        body: paragraphs.join("\n\n"),
    }
}

/// Which folder (if any) to exclude during overlap validation before `setup`.
///
/// While creating a new journal before `setup` has rebound the installation,
/// `active_journal` still names the stopped `left_journal`, so nothing is
/// excluded (refusing `left_journal` as overlapping). Once `setup` already
/// bound the new `candidate` (for example retrying after `service start`
/// failed), exclude `candidate` so retrying does not refuse itself.
pub fn setup_overlap_exclude<'a>(
    candidate: &'a str,
    active_journal: Option<&str>,
    left_journal: Option<&str>,
) -> Option<&'a str> {
    let active = active_journal?.trim();
    if active.is_empty() {
        return None;
    }
    let candidate_key = normalized_path_key(Path::new(candidate));
    let active_key = normalized_path_key(Path::new(active));
    if candidate_key != active_key {
        return None;
    }
    if let Some(left) = left_journal.map(str::trim).filter(|p| !p.is_empty())
        && normalized_path_key(Path::new(left)) == active_key
    {
        return None;
    }
    Some(candidate)
}

/// Map a browser-open failure on a one-time restore link to the generic copy so
/// `?auth=<token>` never enters owner-visible error text.
pub fn map_restore_open_result(result: Result<(), String>) -> Result<(), String> {
    result.map_err(|_| crate::i18n::text("browser.failed"))
}

/// Serialize folder controls state for the web view.
pub fn folders_view(
    known: &[String],
    active_journal: Option<&str>,
    left_journal: Option<&str>,
    creating_new_journal: bool,
    block: Option<JournalChangeBlock>,
) -> Value {
    let active_path = active_journal
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(Path::new);
    let new_journal_confirm = active_path.map(|current| {
        let confirm = inspect_new_journal_confirm(current);
        json!({
            "title": confirm.title,
            "body": confirm.body,
            "hosted": confirm.hosted,
        })
    });
    let other_journals: Vec<Value> = other_journal_roots(known, active_journal)
        .into_iter()
        .map(|path| {
            let confirm = inspect_switch_confirm(Path::new(&path), active_path, known, false);
            json!({
                "path": path,
                "confirm_title": confirm.title,
                "confirm_body": confirm.body,
                "hosted_share_other": confirm.hosted_share_other,
                "same_mark": confirm.same_mark,
            })
        })
        .collect();
    let return_journal =
        return_journal_root(known, active_journal, left_journal, creating_new_journal).map(
            |path| {
                let confirm = inspect_switch_confirm(Path::new(&path), active_path, known, true);
                json!({
                    "path": path,
                    "label": crate::i18n::strings("setup.go.back.to.journal", &[("path", &path)]),
                    "confirm_title": confirm.title,
                    "confirm_body": confirm.body,
                    "hosted_share_other": confirm.hosted_share_other,
                    "same_mark": confirm.same_mark,
                })
            },
        );
    json!({
        "can_change_journal": block.is_none(),
        "can_change_journal_reason": block.map(JournalChangeBlock::as_str),
        "new_journal_confirm": new_journal_confirm,
        "other_journals": other_journals,
        "return_journal": return_journal,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_backup(
        root: &Path,
        enabled: bool,
        mode: &str,
        prefix: Option<&str>,
        repo: Option<&str>,
    ) {
        let cfg = root.join("config");
        std::fs::create_dir_all(&cfg).unwrap();
        let mut backup = serde_json::Map::new();
        backup.insert("enabled".to_owned(), json!(enabled));
        backup.insert("mode".to_owned(), json!(mode));
        if let Some(repo) = repo {
            backup.insert("destination".to_owned(), json!({ "repository": repo }));
        }
        std::fs::write(
            cfg.join("journal.json"),
            json!({ "backup": backup }).to_string(),
        )
        .unwrap();
        if let Some(prefix) = prefix {
            let hosted = root.join("backup").join("hosted");
            std::fs::create_dir_all(&hosted).unwrap();
            std::fs::write(
                hosted.join("binding.json"),
                json!({ "prefix": prefix }).to_string(),
            )
            .unwrap();
        }
    }

    fn write_instance(root: &Path, instance_id: &str) {
        let ca = root.join("link").join("ca");
        std::fs::create_dir_all(&ca).unwrap();
        std::fs::write(
            ca.join("state.json"),
            json!({ "instance_id": instance_id }).to_string(),
        )
        .unwrap();
    }

    #[test]
    fn remember_dedupes_case_insensitively_and_orders_most_recent_last() {
        let mut known = Vec::new();
        crate::prefs::insert_known_journal_root(&mut known, r"C:\Users\o\Journal");
        crate::prefs::insert_known_journal_root(&mut known, r"C:\Users\o\journal-2");
        crate::prefs::insert_known_journal_root(&mut known, r"c:/users/o/journal/");
        assert_eq!(known, vec![r"C:\Users\o\journal-2", r"c:/users/o/journal/"]);
    }

    #[test]
    fn next_free_and_overlap_skip_existing_and_handle_unmounted_drive() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("journal");
        std::fs::create_dir_all(&first).unwrap();
        let known = vec![
            first.to_string_lossy().into_owned(),
            r"E:\unplugged\journal".to_owned(),
            r"\\offline-nas\share\journal".to_owned(),
        ];

        let next = next_free_journal_root(dir.path(), &known, None);
        assert_eq!(next, dir.path().join("journal-2"));
        assert!(!folders_overlap_any(&next, &known, None, None));
        assert!(folders_overlap_any(
            &first.join("nested"),
            &known,
            None,
            None
        ));
        assert!(folders_overlap_any(dir.path(), &known, None, None));
        assert!(folders_overlap_any(
            Path::new(r"E:\unplugged\journal\child"),
            &known,
            None,
            None
        ));
    }

    #[test]
    fn return_journal_persists_from_known_when_in_memory_left_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("journal");
        let new = dir.path().join("journal-2");
        let gone = dir.path().join("deleted");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        let known = vec![
            old.to_string_lossy().into_owned(),
            gone.to_string_lossy().into_owned(),
        ];

        assert_eq!(
            return_journal_root(&known, Some(&new.to_string_lossy()), None, false),
            Some(old.to_string_lossy().into_owned())
        );
        assert_eq!(
            return_journal_root(
                &known,
                Some(&old.to_string_lossy()),
                Some(&old.to_string_lossy()),
                true,
            ),
            Some(old.to_string_lossy().into_owned())
        );
    }

    #[test]
    fn return_journal_prefers_left_journal_while_creating_new_with_multiple_known() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("journal");
        let b = dir.path().join("journal-2");
        let missing = dir.path().join("missing");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let a_str = a.to_string_lossy().into_owned();
        let b_str = b.to_string_lossy().into_owned();
        let missing_str = missing.to_string_lossy().into_owned();
        let known = vec![b_str.clone(), a_str.clone()];

        assert_eq!(
            return_journal_root(&known, Some(&a_str), Some(&a_str), true),
            Some(a_str.clone())
        );
        assert_eq!(
            return_journal_root(&known, Some(&a_str), Some(&a_str), false),
            Some(b_str.clone())
        );
        assert_eq!(
            return_journal_root(&known, Some(&a_str), None, false),
            Some(b_str.clone())
        );
        assert_eq!(
            return_journal_root(&known, Some(&a_str), Some(&missing_str), true),
            Some(b_str)
        );
    }

    #[test]
    fn flow_envelope_reply_and_folders_view_carry_can_change_journal_reason() {
        let view = json!({"phase": "mark", "busy": false});
        let id = json!(7);
        for (block, expected_can_change, expected_reason) in [
            (None, true, Value::Null),
            (Some(JournalChangeBlock::Busy), false, json!("busy")),
            (
                Some(JournalChangeBlock::Continuation),
                false,
                json!("continuation"),
            ),
            (
                Some(JournalChangeBlock::ContinuationUnreadable),
                false,
                json!("continuation_unreadable"),
            ),
        ] {
            assert_eq!(
                flow_envelope(view.clone(), block),
                json!({
                    "type": "flow",
                    "view": view,
                    "can_change_journal": expected_can_change,
                    "can_change_journal_reason": expected_reason,
                })
            );
            assert_eq!(
                flow_reply(&id, view.clone(), block),
                json!({
                    "type": "reply",
                    "id": 7,
                    "ok": true,
                    "value": view,
                    "can_change_journal": expected_can_change,
                    "can_change_journal_reason": expected_reason,
                })
            );
            let folders = folders_view(&[], None, None, false, block);
            assert_eq!(folders["can_change_journal"], json!(expected_can_change));
            assert_eq!(folders["can_change_journal_reason"], expected_reason);
        }
        assert_eq!(
            JournalChangeBlock::Continuation.error_key(),
            "error.setup.continuation"
        );
        assert_eq!(
            JournalChangeBlock::ContinuationUnreadable.error_key(),
            "error.setup.continuation.unreadable"
        );
        assert_eq!(JournalChangeBlock::Busy.error_key(), "error.operation.busy");
    }

    #[test]
    fn new_journal_and_switch_confirm_flags_cover_hosted_and_negative_twins() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        let c = dir.path().join("c");
        for root in [&a, &b, &c] {
            std::fs::create_dir_all(root).unwrap();
        }
        assert!(!inspect_new_journal_confirm(&a).hosted);
        // Own-storage enabled produces NO hosted flag.
        write_backup(&a, true, "byo", None, Some("s3:https://example.invalid/r"));
        assert!(!inspect_new_journal_confirm(&a).hosted);
        // Hosted enabled with empty prefix produces NO hosted flag.
        write_backup(&a, true, "operated", Some("   "), None);
        assert!(!inspect_new_journal_confirm(&a).hosted);
        // Hosted disabled produces NO hosted flag.
        write_backup(&a, false, "operated", Some("acct/inst"), None);
        assert!(!inspect_new_journal_confirm(&a).hosted);
        // Hosted enabled with non-empty prefix sets hosted = true.
        write_backup(&a, true, "operated", Some("acct/inst"), None);
        assert!(inspect_new_journal_confirm(&a).hosted);

        write_backup(&b, true, "operated", Some("acct/inst"), None);
        write_backup(&c, true, "operated", Some("acct/other"), None);
        write_instance(&a, "inst-1");
        write_instance(&b, "inst-1");
        write_instance(&c, "inst-2");

        let known = vec![
            a.to_string_lossy().into_owned(),
            c.to_string_lossy().into_owned(),
        ];
        let shared = inspect_switch_confirm(&a, Some(&b), &known, false);
        assert_eq!(
            shared.hosted_share_other.as_deref(),
            Some(b.to_string_lossy().as_ref())
        );
        assert!(shared.same_mark);

        // Returning to A from Phase::Folder (current == A with trailing slash) never self-matches.
        let a_slash = PathBuf::from(format!("{}/", a.display()));
        let self_return = inspect_switch_confirm(&a, Some(&a_slash), &known, true);
        assert_eq!(self_return.hosted_share_other, None);
        assert!(!self_return.same_mark);
    }

    #[test]
    fn retry_setup_excludes_already_bound_new_journal_but_not_left_journal() {
        assert_eq!(
            setup_overlap_exclude(
                r"C:\Users\o\journal",
                Some(r"C:\Users\o\journal"),
                Some(r"c:\users\o\journal\")
            ),
            None
        );
        assert_eq!(
            setup_overlap_exclude(
                r"C:\Users\o\journal-2",
                Some(r"C:\Users\o\journal-2"),
                Some(r"C:\Users\o\journal")
            ),
            Some(r"C:\Users\o\journal-2")
        );
        assert_eq!(
            setup_overlap_exclude(
                r"C:\Users\o\journal",
                Some(r"C:\Users\o\journal-2"),
                Some(r"C:\Users\o\journal")
            ),
            None
        );
    }

    #[test]
    fn restore_open_error_hides_one_time_auth_token() {
        let raw =
            Err("windows couldn't open http://localhost:5015/?auth=secret-nonce-123".to_owned());
        let mapped = map_restore_open_result(raw).unwrap_err();
        assert!(!mapped.contains("auth="));
        assert!(!mapped.contains("secret-nonce-123"));
        assert_eq!(mapped, crate::i18n::text("browser.failed"));
    }

    #[test]
    fn op_gate_session_busy_and_continuation_block_reasons() {
        let dir = tempfile::tempdir().unwrap();
        let clear_session = crate::setup_flow::Session::default();
        let gate = OpGate::default();
        assert_eq!(
            journal_change_block(&clear_session, gate.is_busy(), dir.path()),
            None
        );

        // Each busy flag blocks independently with Busy when all others are clear.
        let guard = gate.try_acquire().expect("first acquire");
        assert!(gate.try_acquire().is_none());
        assert_eq!(
            journal_change_block(&clear_session, gate.is_busy(), dir.path()),
            Some(JournalChangeBlock::Busy)
        );
        drop(guard);
        assert_eq!(
            journal_change_block(&clear_session, gate.is_busy(), dir.path()),
            None
        );

        let mut busy_session = clear_session.clone();
        busy_session.busy = true;
        assert_eq!(
            journal_change_block(&busy_session, false, dir.path()),
            Some(JournalChangeBlock::Busy)
        );

        let mut setup_session = clear_session.clone();
        setup_session.setup_running = true;
        assert_eq!(
            journal_change_block(&setup_session, false, dir.path()),
            Some(JournalChangeBlock::Busy)
        );

        let mut inflight_session = clear_session.clone();
        inflight_session.inflight = Some(1);
        assert_eq!(
            journal_change_block(&inflight_session, false, dir.path()),
            Some(JournalChangeBlock::Busy)
        );

        // In-memory continuation_pending takes precedence over transient busy flags.
        let mut pending_session = busy_session.clone();
        pending_session.continuation_pending = true;
        assert_eq!(
            journal_change_block(&pending_session, true, dir.path()),
            Some(JournalChangeBlock::Continuation)
        );

        // Pending continuation on disk blocks with Continuation and wins over busy.
        crate::setup_handoff::write_pending(dir.path(), "01234567-89ab-4def-8123-456789abcdef")
            .unwrap();
        assert_eq!(
            journal_change_block(&clear_session, false, dir.path()),
            Some(JournalChangeBlock::Continuation)
        );
        assert_eq!(
            journal_change_block(&busy_session, true, dir.path()),
            Some(JournalChangeBlock::Continuation)
        );

        // Corrupt JSON, invalid UUID, and a directory at the path all fail closed
        // as ContinuationUnreadable (distinct from a pending continuation) and win over busy.
        let marker = dir.path().join("setup-continuation.json");
        std::fs::write(&marker, b"not-json").unwrap();
        assert_eq!(
            journal_change_block(&clear_session, false, dir.path()),
            Some(JournalChangeBlock::ContinuationUnreadable)
        );
        assert_eq!(
            journal_change_block(&busy_session, true, dir.path()),
            Some(JournalChangeBlock::ContinuationUnreadable)
        );
        std::fs::write(&marker, br#"{"handoff_id":"not-a-uuid"}"#).unwrap();
        assert_eq!(
            journal_change_block(&clear_session, false, dir.path()),
            Some(JournalChangeBlock::ContinuationUnreadable)
        );
        std::fs::remove_file(&marker).unwrap();
        std::fs::create_dir(&marker).unwrap();
        assert_eq!(
            journal_change_block(&clear_session, false, dir.path()),
            Some(JournalChangeBlock::ContinuationUnreadable)
        );
    }
}
