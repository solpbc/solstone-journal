//! Voice data from the speaker model retired on 2026-04-24.
//!
//! Vectors from that model live in a different space from current ones, so a
//! comparison across the two means nothing. A recording's embeddings file says
//! which model wrote it; a voiceprint row says which recording it came from.
//! These helpers answer "is this from the retired model" for both, so every
//! reader that compares vectors can leave the old ones out.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde_json::Value;
use solstone_core_journal_io::{DEFAULT_STREAM, SegmentLayout};
use solstone_core_speaker_id::embeddings::from_retired_model;

/// Whether the recording's voice data, as attribution reads it, came from the
/// retired speaker model. A recording with no embeddings file is not.
#[must_use]
pub fn recording_from_retired_model(segment_dir: &Path) -> bool {
    crate::resolve::embeddings_path(segment_dir)
        .ok()
        .flatten()
        .is_some_and(|(_, path)| from_retired_model(&path))
}

/// Whether one embeddings source in a recording came from the retired model.
/// An absent file is not.
#[must_use]
pub fn source_from_retired_model(segment_dir: &Path, source: &str) -> bool {
    from_retired_model(&segment_dir.join(format!("{source}.npz")))
}

/// Whether a voiceprint row was taken from a recording made with the retired
/// model. A row whose recording can't be found, or whose metadata doesn't
/// name one, is not: it counts as it always has.
#[must_use]
pub fn row_from_retired_model(journal_root: &Path, metadata: &Value) -> bool {
    row_embeddings_file(journal_root, metadata).is_some_and(|path| from_retired_model(&path))
}

fn row_embeddings_file(journal_root: &Path, metadata: &Value) -> Option<PathBuf> {
    let day = metadata.get("day")?.as_str()?;
    let segment_key = metadata.get("segment_key")?.as_str()?;
    let source = metadata.get("source")?.as_str()?;
    let stream = metadata.get("stream").and_then(Value::as_str);
    let layout = match metadata.get("stream_layout").and_then(Value::as_str) {
        Some("direct") => SegmentLayout::Direct,
        Some("named") => SegmentLayout::Named,
        Some(_) => return None,
        None if stream.is_none_or(|stream| stream == DEFAULT_STREAM) => SegmentLayout::Direct,
        None => SegmentLayout::Named,
    };
    let stream = stream.unwrap_or(DEFAULT_STREAM);
    segment_dir(journal_root, day, stream, segment_key, layout)
        .map(|dir| dir.join(format!("{source}.npz")))
}

/// Whether one embeddings source, named by its recording's coordinates, came
/// from the retired model. A recording that can't be found is not.
#[must_use]
pub fn located_source_from_retired_model(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment_key: &str,
    layout: SegmentLayout,
    source: &str,
) -> bool {
    segment_dir(journal_root, day, stream, segment_key, layout)
        .is_some_and(|dir| source_from_retired_model(&dir, source))
}

fn segment_dir(
    journal_root: &Path,
    day: &str,
    stream: &str,
    segment_key: &str,
    layout: SegmentLayout,
) -> Option<PathBuf> {
    let key = (
        journal_root.to_path_buf(),
        format!("{day}\u{0}{stream}\u{0}{segment_key}\u{0}{layout:?}"),
    );
    type Found = HashMap<(PathBuf, String), PathBuf>;
    static FOUND: OnceLock<Mutex<Found>> = OnceLock::new();
    let found = FOUND.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(dir) = found.lock().ok().and_then(|found| found.get(&key).cloned()) {
        return Some(dir);
    }
    let dir = crate::segment_catalog::resolve_exact(journal_root, day, stream, segment_key, layout)
        .ok()
        .flatten()?;
    if let Ok(mut found) = found.lock() {
        found.insert(key, dir.clone());
    }
    Some(dir)
}
