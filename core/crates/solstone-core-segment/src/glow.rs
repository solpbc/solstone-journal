// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Published device recordings. The durable device event binds the manifest
//! and each input by digest. The receipt binds its ID to this segment.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub mod runs;

// Desktop speech analysis decodes its whole input before voice detection.
// Bound each physical input to 30 minutes (115.2 MB of mono f32); longer
// recordings continue at the exact next sample on the same playback timeline.
pub const RECORDING_SAMPLES: u64 = 30 * 60 * 16_000;

pub const ENABLED: bool = solstone_core_format::GLOW_ENABLED;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Media {
    pub file: String,
    pub kind: String,
    pub at_ms: u64,
    pub samples: Option<u64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub recording: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub continuation: bool,
    // Only a verified publication may supply this, never the wire manifest.
    #[serde(skip)]
    camera_proof: Option<(u64, String)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GlowDevice {
    Watch,
}

impl GlowDevice {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Watch => "watch",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TappedCategory {
    Feel,
    Body,
    Moment,
    Mind,
}

impl TappedCategory {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Feel => "feel",
            Self::Body => "body",
            Self::Moment => "moment",
            Self::Mind => "mind",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TappedWordKind {
    Person,
    Place,
    Project,
    Thing,
}

impl TappedWordKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Place => "place",
            Self::Project => "project",
            Self::Thing => "thing",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TappedWord {
    pub kind: TappedWordKind,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TappedNote {
    pub id: String,
    pub at_ms: u64,
    pub text: String,
    pub category: TappedCategory,
    pub parts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<TappedWord>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub via_recent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TappedNoteMeta {
    pub category: TappedCategory,
    pub parts: Vec<String>,
    pub word: Option<TappedWord>,
    pub via_recent: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Glow {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<GlowDevice>,
    pub owner: bool,
    pub opened_at: String,
    pub duration_ms: u64,
    pub text: String,
    pub text_at_ms: Option<u64>,
    pub typing_ms: Vec<[u64; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<TappedNote>,
    pub media: Vec<Media>,
}

impl Glow {
    pub fn has_written_content(&self) -> bool {
        !self.text.is_empty() || !self.notes.is_empty()
    }

    pub const fn expected_event_source(&self) -> &'static str {
        match self.device {
            Some(GlowDevice::Watch) => "watch-glow",
            None => "glow",
        }
    }
}
fn read(path: &Path) -> Option<Vec<u8>> {
    fs::symlink_metadata(path)
        .ok()?
        .is_file()
        .then(|| fs::read(path).ok())?
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn matches_file(event: &Value, name: &str, bytes: &[u8]) -> bool {
    event["files"]
        .as_array()
        .and_then(|files| files.iter().find(|f| f["written"] == name))
        .is_some_and(|file| file["size"] == bytes.len() as u64 && file["sha256"] == hash(bytes))
}
fn publication(dir: &Path) -> Option<(Glow, Value)> {
    if !ENABLED || !dir.join("glow.json").is_file() {
        return None;
    }
    let stream = dir.parent()?;
    let day = stream.parent()?;
    let chronicle = day.parent()?;
    if chronicle.file_name()? != "chronicle"
        || [dir, stream, day, chronicle]
            .iter()
            .any(|d| !fs::symlink_metadata(d).is_ok_and(|m| m.is_dir()))
        || crate::owner_deleted(dir).ok()?
    {
        return None;
    }
    let bytes = read(&dir.join("glow.json"))?;
    let glow: Glow = serde_json::from_slice(&bytes).ok()?;
    if !glow.owner
        || glow.source != "glow"
        || (!glow.notes.is_empty() && glow.device != Some(GlowDevice::Watch))
        || (glow.device == Some(GlowDevice::Watch)
            && (!glow.text.is_empty()
                || !glow.typing_ms.is_empty()
                || glow.media.iter().any(|m| m.kind != "voice")))
        || glow.id.len() != 36
        || !glow.id.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
    {
        return None;
    }
    let receipt: Value = serde_json::from_slice(&read(
        &chronicle
            .parent()?
            .join("config/glow/received")
            .join(&glow.id),
    )?)
    .ok()?;
    if (receipt["done"] != true && receipt["ready"] != true)
        || receipt["day"] != day.file_name()?.to_str()?
        || receipt["stream"] != stream.file_name()?.to_str()?
        || receipt["key"] != dir.file_name()?.to_str()?
    {
        return None;
    }
    let expected_source = glow.expected_event_source();
    let events = read(&dir.join("events.jsonl"))?;
    let event = events
        .split(|b| *b == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .find(|row| {
            row["record_type"] == "device_ingest"
                && row["source"] == expected_source
                && row["cid"] == receipt["cid"]
                && row["segment"] == receipt["key"]
                && row["day"] == receipt["day"]
                && row["stream"] == receipt["stream"]
                && matches_file(row, "glow.json", &bytes)
        })?;
    if glow.media.iter().any(|m| {
        !is_input(Path::new(&m.file))
            || Path::new(&m.file)
                .file_name()
                .is_none_or(|name| name != m.file.as_str())
    }) {
        return None;
    }
    Some((glow, event))
}
fn file_proofs(event: &Value) -> std::collections::HashMap<&str, &Value> {
    let Some(files) = event["files"].as_array() else {
        return std::collections::HashMap::new();
    };
    let mut proofs = std::collections::HashMap::new();
    for proof in files {
        if let Some(name) = proof["written"].as_str() {
            proofs.entry(name).or_insert(proof);
        }
    }
    proofs
}

pub fn load(dir: &Path) -> Option<Glow> {
    let (mut g, event) = publication(dir)?;
    // Index the event once for the entire view, including the analysis
    // projection used by health and the transcript page after raw expiry.
    let proofs = std::cell::OnceCell::new();
    for item in g.media.iter_mut().filter(|m| m.file.ends_with(".gframe")) {
        item.camera_proof = proofs
            .get_or_init(|| file_proofs(&event))
            .get(item.file.as_str())
            .and_then(|p| Some((p["size"].as_u64()?, p["sha256"].as_str()?.to_owned())));
    }
    Some(g)
}

pub fn is_input(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    matches!(numbered_extension(name), Some("gwav" | "gframe"))
}

fn numbered_extension(name: &str) -> Option<&str> {
    let (stem, ext) = name.split_once('.')?;
    let index = stem.strip_prefix("glow-")?;
    (!index.is_empty() && index.bytes().all(|b| b.is_ascii_digit())).then_some(ext)
}

/// Whether `name` is what the faces in one of a Glow's camera frames gave.
pub fn is_face_file(name: &str) -> bool {
    numbered_extension(name) == Some("gfaces")
}

pub(super) fn is_media_entry(name: &std::ffi::OsStr) -> bool {
    matches!(
        name.to_str()
            .and_then(|s| s.strip_prefix("glow-run-").map_or_else(
                || numbered_extension(s),
                |tail| {
                    let (n, e) = tail.split_once('.')?;
                    (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).then_some(e)
                }
            )),
        Some("gwav" | "gframe" | "gtext" | "gtext.lock" | "gfaces" | "gnpz")
    )
}

#[cfg(feature = "test-fixtures")]
#[allow(clippy::disallowed_methods)] // Synthetic files in a temporary directory.
pub fn populate_media_entries(dir: &Path) {
    for i in 0..1263 {
        let voice = i < 1147;
        let raw = if voice { "gwav" } else { "gframe" };
        for ext in [raw, "gtext", "gtext.lock"] {
            fs::write(dir.join(format!("glow-{i}.{ext}")), []).unwrap();
        }
        if !voice {
            fs::write(dir.join(format!("glow-{i}.gfaces")), []).unwrap();
        }
    }
    for file in ["glow.json", "events.jsonl"] {
        fs::write(dir.join(file), []).unwrap();
    }
}

pub fn input(path: &Path) -> Option<Media> {
    original(path).map(|(item, ..)| item)
}
pub fn original(path: &Path) -> Option<(Media, fs::File, u64)> {
    use std::io::{Read, Seek};
    if !is_input(path) {
        return None;
    }
    let name = path.file_name()?.to_str()?;
    let (glow, event) = publication(path.parent()?)?;
    let item = glow.media.into_iter().find(|item| item.file == name)?;
    let proof = event["files"]
        .as_array()?
        .iter()
        .find(|f| f["written"] == name)?;
    let size = proof["size"].as_u64()?;
    if item.recording {
        if item.kind != "voice"
            || size > RECORDING_SAMPLES * 2 + 44
            || size != item.samples?.checked_mul(2)?.checked_add(44)?
        {
            return None;
        }
    } else if size > 2_097_152 {
        return None;
    }
    if !fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    let mut file = fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() != size {
        return None;
    }
    let mut digest = Sha256::new();
    if std::io::copy(&mut file.by_ref().take(size + 1), &mut digest).ok()? != size
        || proof["sha256"] != format!("{:x}", digest.finalize())
    {
        return None;
    }
    file.rewind().ok()?;
    Some((item, file, size))
}
/// Visit the entire publication even when repair has only one pending file.
/// A missing or invalid member breaks continuity. No raw bytes leave this pass.
pub fn visit_camera_frames(dir: &Path, mut visit: impl FnMut(&Media, Option<&[u8]>) -> bool) {
    let Some((mut g, event)) = publication(dir) else {
        return;
    };
    let proofs = file_proofs(&event);
    g.media
        .retain(|m| matches!(m.kind.as_str(), "front" | "rear") && m.file.ends_with(".gframe"));
    g.media
        .sort_by(|a, b| a.kind.cmp(&b.kind).then(a.at_ms.cmp(&b.at_ms)));
    for media in &g.media {
        let bytes = proofs
            .get(media.file.as_str())
            .and_then(|p| runs::read_member(&dir.join(&media.file), p));
        if !visit(media, bytes.as_deref()) {
            break;
        }
    }
}

/// A camera skip is evidence about one specific original. Unlike an analyzed
/// row there is no text to witness its processing. Recheck after publication
/// as well as under the writer's claim, before reporting empty or releasing.
pub fn verified_skip(raw_name: &str, header: &Value, bytes: &[u8]) -> bool {
    let record = &header["_solstone_processing"];
    header["raw"] == raw_name
        && record["state"] == "empty"
        && matches!(
            record["glow_selection_v1"].as_str(),
            Some("skip" | "face_only")
        )
        && record["input_size"] == bytes.len() as u64
        && record["input_sha256"] == hash(bytes)
}

pub fn skip_matches(output: &Path, record: &Value) -> bool {
    use std::io::Read;
    let raw = output.with_extension("gframe");
    let Some(name) = raw.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if !fs::symlink_metadata(&raw).is_ok_and(|m| m.is_file() && m.len() <= 2_097_152)
        || !fs::symlink_metadata(output).is_ok_and(|m| m.is_file())
    {
        return false;
    }
    let Some(header) = solstone_core_processing_record::read_jsonl_header(output) else {
        return false;
    };
    let mut bytes = Vec::new();
    header.get("_solstone_processing") == Some(record)
        && fs::File::open(&raw)
            .and_then(|f| f.take(2_097_153).read_to_end(&mut bytes))
            .is_ok()
        && verified_skip(name, &header, &bytes)
}

impl Media {
    /// After raw expiry the published ingest event still witnesses the original.
    pub fn expired_skip_matches(&self, header: &Value) -> bool {
        let record = &header["_solstone_processing"];
        header["raw"] == self.file
            && matches!(
                record["glow_selection_v1"].as_str(),
                Some("skip" | "face_only")
            )
            && self.camera_proof.as_ref().is_some_and(|(size, digest)| {
                record["input_size"] == *size && record["input_sha256"] == digest.as_str()
            })
    }
}

pub fn handler(path: &Path) -> Option<&'static str> {
    if path.extension().is_some_and(|ext| ext == "gwav") {
        let manifest = load(path.parent()?)?;
        let name = path.file_name()?.to_str()?;
        let runs = manifest.voice_runs();
        let run = runs.iter().find(|r| r[0].file == name)?;
        if run.len() > 1 {
            runs::voice_run(path)?;
            return Some("transcribe");
        }
    }
    match input(path)?.kind.as_str() {
        "voice" => Some("transcribe"),
        "front" | "rear" => Some("depict"),
        _ => None,
    }
}
/// The ordinary JSONL reader also admits arbitrary basenames by transcriber
/// header. Keep this output outside that vocabulary even after downgrade.
pub fn output(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    if let Some(run) = runs::run_output(path) {
        return run;
    }
    path.with_extension(if is_input(path) { "gtext" } else { "jsonl" })
}

/// Coordinates are only a lookup hint. Readers must still load the published
/// manifest and check that the source is visible before returning any words.
fn receipt_coordinates(path: &Path) -> Option<[String; 3]> {
    let r: Value = serde_json::from_slice(&read(path)?).ok()?;
    let part = |key: &str| {
        let s = r[key].as_str()?;
        (Path::new(s).file_name()?.to_str()? == s && !s.contains(['/', '\\', ':']))
            .then(|| s.to_owned())
    };
    Some([part("day")?, part("stream")?, part("key")?])
}

/// Whether moving the recording at `source` to `destination` would leave a Glow
/// without its proof. The receipt names one place, and nothing else can show
/// that a recording is the one received there. A Glow that an earlier version
/// moved away can still go back to the place its receipt names.
///
/// `destination` is relative to the journal: the journal's own path can be
/// written in more than one way.
pub fn bound_to_its_place(root: &Path, source: &Path, destination: &str) -> bool {
    if fs::symlink_metadata(source.join("glow.json"))
        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    {
        return false;
    }
    let named = || {
        let glow: Value = serde_json::from_slice(&read(&source.join("glow.json"))?).ok()?;
        let id = glow["id"].as_str().filter(|id| {
            id.len() == 36 && id.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
        })?;
        let [day, stream, key] = receipt_coordinates(&root.join("config/glow/received").join(id))?;
        Some(format!("chronicle/{day}/{stream}/{key}"))
    };
    named().is_none_or(|place| place != destination)
}

/// Stream day, stream and segment keys without scanning non-glow recordings.
/// A malformed receipt is distinguishable from a journal without glows.
pub fn received(root: &Path) -> std::io::Result<impl Iterator<Item = Option<[String; 3]>>> {
    let entries = match fs::read_dir(root.join("config/glow/received")) {
        Ok(entries) if ENABLED => Some(entries),
        Ok(_) => None,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    Ok(entries
        .into_iter()
        .flatten()
        .map(|entry| receipt_coordinates(&entry.ok()?.path())))
}

/// Enumerate by durable receipt. Never follow a receipt outside this journal.
/// The live manifest, not an acknowledgement, determines membership.
pub fn live(root: &Path) -> impl Iterator<Item = (PathBuf, Glow)> + '_ {
    let mut receipts = if ENABLED {
        fs::read_dir(root.join("config/glow/received"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect::<Vec<_>>()
    } else {
        vec![]
    };
    receipts.sort();
    receipts.into_iter().filter_map(move |p| {
        let [day, stream, key] = receipt_coordinates(&p)?;
        let dir = root.join("chronicle").join(day).join(stream).join(key);
        let glow = load(&dir)?;
        (glow.id == p.file_name()?.to_str()?).then_some((dir, glow))
    })
}

pub fn seek_ms(row: &Value) -> u64 {
    row["timing"]["start"]
        .as_f64()
        .map_or(0, |s| (s * 1000.).round() as u64)
}

/// A glow's voice transcript, as [`voice_transcript`] selects it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiceTranscript {
    /// The one transcript: `file` inside the segment, reading the voice input
    /// `raw` (for parts joined into one run, its first part).
    One { file: String, raw: String },
    /// No transcript to read: the glow is unpublished, has no voice, or its
    /// voice is not transcribed, was silent, or is a run not yet accepted.
    None,
    /// Several separate voice clips, each with its own transcript.
    Several,
}

/// Whether `name` is the shape of a glow voice transcript file:
/// `glow-N.gtext`, or `glow-run-N.gtext` for joined parts.
pub fn is_voice_transcript_name(name: &str) -> bool {
    numbered_extension(name) == Some("gtext") || runs::is_run_output(Path::new(name))
}

/// The single voice transcript file of this published glow. Its header names
/// the `.gwav` as `raw` and carries an analyzed transcribe record; for joined
/// parts it is the run's file, and only once the run is accepted. Every reader
/// that labels a glow's speech uses this one selection.
pub fn voice_transcript(dir: &Path) -> VoiceTranscript {
    let Some(glow) = load(dir) else {
        return VoiceTranscript::None;
    };
    let voice_runs = glow.voice_runs();
    let run = match voice_runs.as_slice() {
        [] => return VoiceTranscript::None,
        [run] => run,
        _ => return VoiceTranscript::Several,
    };
    let raw = run[0].file.as_str();
    let path = if run.len() > 1 {
        match (runs::accepted(dir, run), runs::run_name(raw)) {
            (Some(true), Some(name)) => dir.join(name),
            _ => return VoiceTranscript::None,
        }
    } else {
        dir.join(raw).with_extension("gtext")
    };
    let Some(header) = read(&path).and_then(|bytes| {
        serde_json::from_slice::<Value>(bytes.split(|b| *b == b'\n').next()?).ok()
    }) else {
        return VoiceTranscript::None;
    };
    let record = &header["_solstone_processing"];
    match path.file_name().and_then(|name| name.to_str()) {
        Some(file)
            if header["raw"] == raw
                && record["handler"] == "transcribe"
                && record["state"] == "analyzed" =>
        {
            VoiceTranscript::One {
                file: file.to_owned(),
                raw: raw.to_owned(),
            }
        }
        _ => VoiceTranscript::None,
    }
}

/// Only regular, segment-local private derivatives can be evidence.
pub fn private_file(raw: &Path, ext: &str) -> Option<PathBuf> {
    if !is_input(raw) || !matches!(ext, "gfaces" | "gnpz" | "gtext") {
        return None;
    }
    let p = output(raw).with_extension(ext);
    fs::symlink_metadata(&p).ok()?.is_file().then_some(p)
}

/// Camera attribution from the same bytes used for the projection.
#[derive(Clone)]
pub struct FrameEvidence {
    pub path: PathBuf,
    pub digest: String,
    pub header: serde_json::Map<String, Value>,
    pub row: serde_json::Map<String, Value>,
}

pub struct Line {
    pub frame: Option<FrameEvidence>,
    pub tap: Option<TappedNoteMeta>,
    pub channel: &'static str,
    pub text: String,
    pub at_ms: u64,
    time_ms: i64,
    pub clock: String,
}

impl Line {
    pub fn render(&self) -> String {
        format!(
            "[glow {} +{}ms {}] {}",
            self.clock, self.at_ms, self.channel, self.text
        )
    }
}

pub fn lines(dir: &Path) -> Option<Vec<Line>> {
    Some(read_lines(dir, true)?.lines)
}

/// A frame alone cannot show that the same name was never spoken.
pub fn complete_lines(dir: &Path) -> Option<Vec<Line>> {
    let reading = read_lines(dir, true)?;
    (!reading.incomplete_voice).then_some(reading.lines)
}

pub struct Reading {
    pub lines: Vec<Line>,
    pub incomplete_voice: bool,
}

/// Share the verified line reader, without reading camera descriptions.
/// A recording awaiting transcription or with a failed reading is distinct
/// from one that finished without speech.
pub fn owner_lines(dir: &Path) -> Option<Reading> {
    read_lines(dir, false)
}

fn read_lines(dir: &Path, include_frames: bool) -> Option<Reading> {
    let g = load(dir)?;
    let start = g
        .opened_at
        .parse::<jiff::Timestamp>()
        .ok()?
        .as_millisecond();
    let mut result = Vec::new();
    let mut add = |at: u64,
                   channel: &'static str,
                   mut text: &str,
                   frame: Option<&FrameEvidence>,
                   tap: Option<&TappedNoteMeta>| {
        if at > g.duration_ms || text.trim().is_empty() {
            return false;
        }
        let Some(clock) = dir.file_name().and_then(|s| s.to_str()).and_then(|key| {
            solstone_core_format::content::screen_text::screen_text_clock(
                key,
                start.rem_euclid(1000) + at as i64,
            )
        }) else {
            return false;
        };
        while !text.is_empty() {
            let split = text.floor_char_boundary(8192);
            let (part, rest) = text.split_at(split);
            text = rest;
            result.push(Line {
                frame: frame.cloned(),
                tap: tap.cloned(),
                channel,
                text: part.to_owned(),
                at_ms: at,
                time_ms: start.saturating_add(at as i64),
                clock: clock.clone(),
            });
        }
        true
    };
    if let Some(at) = g.text_at_ms {
        add(at, "owner typed", &g.text, None, None);
    }
    for note in &g.notes {
        let meta = TappedNoteMeta {
            category: note.category,
            parts: note.parts.clone(),
            word: note.word.clone(),
            via_recent: note.via_recent,
        };
        add(
            note.at_ms,
            "owner tapped from watch",
            &note.text,
            None,
            Some(&meta),
        );
    }
    let mut covered = std::collections::HashSet::new();
    let mut replacements = std::collections::HashMap::new();
    for run in g.voice_runs().into_iter().filter(|r| r.len() > 1) {
        let leader = &run[0].file;
        let path = dir.join(runs::run_name(leader)?);
        match runs::accepted(dir, &run) {
            Some(true) => {
                covered.extend(run.iter().skip(1).map(|m| m.file.as_str()));
                replacements.insert(leader.as_str(), path);
            }
            Some(false) => {
                // A completed, silent run supersedes its individual inputs.
                covered.extend(run.iter().map(|m| m.file.as_str()));
            }
            _ => {}
        }
    }
    let mut incomplete_voice = false;
    for m in &g.media {
        let voice = m.kind == "voice";
        if (!include_frames && !voice) || covered.contains(m.file.as_str()) {
            continue;
        }
        let path = replacements
            .remove(m.file.as_str())
            .unwrap_or_else(|| dir.join(&m.file).with_extension("gtext"));
        let Some(data) = read(&path) else {
            incomplete_voice |= voice;
            continue;
        };
        let mut rows = data.split(|b| *b == b'\n');
        let Some(header) = rows
            .next()
            .and_then(|b| serde_json::from_slice::<Value>(b).ok())
        else {
            incomplete_voice |= voice;
            continue;
        };
        let proof = &header["_solstone_processing"];
        if voice
            && header["raw"] == m.file
            && proof["handler"] == "transcribe"
            && proof["state"] == "empty"
        {
            continue;
        }
        if proof["state"] != "analyzed" || header["raw"] != m.file {
            incomplete_voice |= voice;
            continue;
        }
        let channel = match m.kind.as_str() {
            "voice" if proof["handler"] == "transcribe" => "owner spoke",
            "front" if proof["handler"] == "depict" => "front",
            "rear" if proof["handler"] == "depict" => "rear",
            _ => {
                incomplete_voice |= voice;
                continue;
            }
        };
        let mut heard = false;
        for bytes in rows.filter(|b| !b.is_empty()) {
            let Ok(row) = serde_json::from_slice::<Value>(bytes) else {
                incomplete_voice |= voice;
                continue;
            };
            if let Some(text) = row["text"].as_str() {
                let offset = if voice { seek_ms(&row) } else { 0 };
                let frame = (!voice).then(|| FrameEvidence {
                    path: path.clone(),
                    digest: format!("{:x}", Sha256::digest(&data)),
                    header: header.as_object().expect("validated header").clone(),
                    row: row.as_object().expect("text row").clone(),
                });
                heard |= add(
                    m.at_ms.saturating_add(offset),
                    channel,
                    text,
                    frame.as_ref(),
                    None,
                );
            }
        }
        incomplete_voice |= voice && !heard;
    }
    result.sort_by_key(|c| c.at_ms);
    Some(Reading {
        lines: result,
        incomplete_voice,
    })
}

pub fn chunks(dir: &Path) -> Option<Vec<solstone_core_format::content::IndexChunk>> {
    use solstone_core_format::content::{IndexChunk, OccurrenceTimeMs};
    Some(
        lines(dir)?
            .into_iter()
            .map(|line| IndexChunk {
                content: line.render(),
                occurrence_time_ms: Some(OccurrenceTimeMs(line.time_ms)),
                group_offset_ms: Some(line.at_ms as i64),
                source: None,
            })
            .collect(),
    )
}

#[cfg(feature = "test-fixtures")]
#[allow(clippy::disallowed_methods)] // Synthetic files in a temporary directory.
pub fn fixture_camera(root: &Path, lens: &str, bytes: &[u8]) -> PathBuf {
    fixture_frames(root, &[(lens, 250, bytes)]).join("glow-0.gframe")
}

#[cfg(feature = "test-fixtures")]
#[allow(clippy::disallowed_methods)] // Synthetic files in a temporary directory.
pub fn fixture_frames(root: &Path, frames: &[(&str, u64, &[u8])]) -> PathBuf {
    use serde_json::json;
    let day = "20260101";
    let stream = "phone_glow_2";
    let key = "120000_60";
    let id = "00000000-0000-4000-8000-000000000001";
    let dir = root.join("chronicle").join(day).join(stream).join(key);
    let receipts = root.join("config/glow/received");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(&receipts).unwrap();
    let mut files = Vec::new();
    let mut media = Vec::new();
    for (i, (kind, at_ms, bytes)) in frames.iter().enumerate() {
        let ext = if *kind == "voice" { "gwav" } else { "gframe" };
        let name = format!("glow-{i}.{ext}");
        fs::write(dir.join(&name), bytes).unwrap();
        media.push(json!({"file":name,"kind":kind,"at_ms":at_ms}));
        files.push(json!({"written":name,"size":bytes.len(),"sha256":hash(bytes)}));
    }
    let manifest = json!({
        "id":id, "source":"glow", "owner":true, "opened_at":"2026-01-01T12:00:00Z",
        "duration_ms":60000, "text":"", "typing_ms":[],
        "media":media
    })
    .to_string();
    files.push(
        json!({"written":"glow.json","size":manifest.len(),"sha256":hash(manifest.as_bytes())}),
    );
    fs::write(dir.join("glow.json"), &manifest).unwrap();
    let event = json!({
        "record_type":"device_ingest","source":"glow","stream":stream,"segment":key,"day":day,"cid":"phone",
        "files":files
    });
    fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
    fs::write(
        receipts.join(id),
        json!({
            "done":true,"day":day,"stream":stream,"key":key,"cid":"phone"
        })
        .to_string(),
    )
    .unwrap();
    dir
}
