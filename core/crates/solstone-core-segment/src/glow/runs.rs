// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A microphone callback is a transport boundary, not a speech boundary.
use super::{Glow, Media, hash, publication, read};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

pub const RUN: &str = "glow_run_v1";
const MAX_MS: u64 = 180_000;
const MAX_PARTS: usize = 2048;

fn end(m: &Media) -> u64 {
    m.at_ms.saturating_add(m.samples.unwrap_or_default() / 16)
}

impl Glow {
    pub fn analysis(&self) -> Self {
        let followers = self.followers();
        let mut view = self.clone();
        view.media.retain(|item| !followers.contains(&item.file));
        view
    }

    pub fn continuous(&self, a: &Media, b: &Media) -> bool {
        if a.recording || b.recording {
            return a.recording && b.continuation && end(a) == b.at_ms;
        }
        a.samples.is_some()
            && b.samples.is_some()
            && b.at_ms.saturating_sub(end(a)) <= 1000
            && !self
                .typing_ms
                .iter()
                .any(|[s, e]| s < e && *s >= end(a) && *e <= b.at_ms)
            && !self
                .notes
                .iter()
                .any(|n| n.at_ms > a.at_ms && n.at_ms <= b.at_ms)
    }

    pub fn voice_runs(&self) -> Vec<Vec<&Media>> {
        let mut items: Vec<_> = self.media.iter().filter(|m| m.kind == "voice").collect();
        items.sort_by_key(|m| m.at_ms);
        let mut out = vec![];
        for group in items.chunk_by(|a, b| !a.recording && self.continuous(a, b)) {
            let mut rest = group;
            while !rest.is_empty() {
                let mut n = 0usize;
                let mut cursor = 0;
                for m in rest.iter().take(MAX_PARTS) {
                    let offset = (m.at_ms - rest[0].at_ms).saturating_mul(16);
                    cursor = offset
                        .max(cursor)
                        .saturating_add(m.samples.unwrap_or_default());
                    if cursor > MAX_MS * 16 {
                        break;
                    }
                    n += 1;
                }
                n = n.max(1);
                // Keep a short final syllable with its preceding context.
                if n < rest.len() && end(rest[rest.len() - 1]) - rest[n].at_ms < 5000 {
                    n = n.div_ceil(2);
                }
                out.push(rest[..n].to_vec());
                rest = &rest[n..];
            }
        }
        out
    }

    pub fn followers(&self) -> HashSet<String> {
        self.voice_runs()
            .iter()
            .flat_map(|run| run.iter().skip(1).map(|m| m.file.clone()))
            .collect()
    }
}

pub fn run_name(file: &str) -> Option<String> {
    let i = file.strip_prefix("glow-")?.strip_suffix(".gwav")?;
    (!i.is_empty() && i.bytes().all(|c| c.is_ascii_digit())).then(|| format!("glow-run-{i}.gtext"))
}

pub fn is_run_output(path: &Path) -> bool {
    path.file_name()
        .and_then(|s| s.to_str())
        .and_then(|s| s.strip_prefix("glow-run-"))
        .and_then(|s| s.strip_suffix(".gtext"))
        .is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()))
}

pub fn run_output(path: &Path) -> Option<PathBuf> {
    let file = path.file_name()?.to_str()?;
    let name = run_name(file)?;
    let g = super::load(path.parent()?)?;
    g.voice_runs()
        .iter()
        .any(|r| r.len() > 1 && r[0].file == file)
        .then(|| path.with_file_name(name))
}

// Bind even a post-expiry result to the ordered input identities, offsets
// and original event digests. A size vector alone cannot distinguish recordings.
fn proof(run: &[&Media], files: &HashMap<&str, &Value>) -> Option<Value> {
    let mut sizes = Vec::with_capacity(run.len());
    let mut members = Vec::with_capacity(run.len());
    for item in run {
        let file = files.get(item.file.as_str())?;
        sizes.push(file["size"].as_u64()?);
        members.push((item, file["sha256"].as_str()?));
    }
    Some(serde_json::json!({"members":hash(&serde_json::to_vec(&members).ok()?), "sizes":sizes}))
}
pub fn matches_run(dir: &Path, run: &[&Media], record: &Value) -> bool {
    let Some((_, event)) = publication(dir) else {
        return false;
    };
    let Some(files) = event_files(&event) else {
        return false;
    };
    proof(run, &files).is_some_and(|v| {
        record["schema"] == solstone_core_processing_record::vocab::SCHEMA
            && record[RUN] == v
            && record["input_size"] == v["sizes"][0]
            && record["handler"] == "transcribe"
    })
}
fn event_files(event: &Value) -> Option<HashMap<&str, &Value>> {
    event["files"]
        .as_array()?
        .iter()
        .map(|f| Some((f["written"].as_str()?, f)))
        .collect()
}

pub struct VoiceRun {
    pub pcm: Vec<u8>,
    pub proof: Value,
}

impl VoiceRun {
    pub fn samples(&self) -> impl Iterator<Item = f32> + '_ {
        self.pcm
            .chunks_exact(2)
            .map(|s| f32::from(i16::from_le_bytes([s[0], s[1]])) / 32768.)
    }
    pub fn wav(self) -> Vec<u8> {
        let len = self.pcm.len() as u32;
        let mut out = wav_header(len);
        out.extend(self.pcm);
        out
    }
}

pub fn wav_header(len: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(44);
    out.extend(b"RIFF");
    out.extend((len + 36).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0, 128, 62, 0, 0, 0, 125, 0, 0, 2, 0, 16, 0]);
    out.extend(b"data");
    out.extend(len.to_le_bytes());
    out
}

pub(super) fn read_member(path: &Path, proof: &Value) -> Option<Vec<u8>> {
    if !std::fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    read_verified(std::fs::File::open(path).ok()?, proof)
}

fn read_verified(reader: impl std::io::Read, proof: &Value) -> Option<Vec<u8>> {
    use std::io::Read;
    let size = proof["size"].as_u64()?;
    if size > 2_097_152 {
        return None;
    }
    let mut bytes = Vec::new();
    reader.take(size + 1).read_to_end(&mut bytes).ok()?;
    (size == bytes.len() as u64 && proof["sha256"] == hash(&bytes)).then_some(bytes)
}

pub fn voice_run(path: &Path) -> Option<VoiceRun> {
    assemble(path, false)
}

pub fn playback(path: &Path) -> Option<Vec<u8>> {
    assemble(path, true).map(VoiceRun::wav)
}

fn assemble(path: &Path, playback: bool) -> Option<VoiceRun> {
    let dir = path.parent()?;
    let file = path.file_name()?.to_str()?;
    let (g, event) = publication(dir)?;
    let runs = g.voice_runs();
    let idx = runs.iter().position(|r| r.len() > 1 && r[0].file == file)?;
    let run = &runs[idx];
    let files = event_files(&event)?;
    let mut result = VoiceRun {
        pcm: vec![],
        proof: proof(run, &files)?,
    };
    for item in run {
        let bytes = read_member(&dir.join(&item.file), files.get(item.file.as_str())?)?;
        let samples = wav_pcm(&bytes)?;
        if item.samples != Some(samples.len() as u64 / 2) {
            return None;
        }
        let offset = (item.at_ms - run[0].at_ms) as usize * 32;
        // The wire floors fractional milliseconds. Keep the actual samples
        // at adjacent boundaries, padding only a measured positive gap.
        if offset > result.pcm.len() {
            result.pcm.resize(offset, 0);
        }
        result.pcm.extend(samples);
    }
    // A duration/count split carries the measured pause on the preceding
    // player. Never extend a clip through a typing or recording break.
    if playback
        && let Some(next) = runs.get(idx + 1)
        && g.continuous(run.last()?, next[0])
    {
        let until = (next[0].at_ms - run[0].at_ms) as usize * 32;
        result.pcm.resize(until.max(result.pcm.len()), 0);
    }
    Some(result)
}

/// Only a terminal result for this exact ordered recording can supersede
/// older jobs. An empty replacement never takes precedence over words.
pub fn accepted(dir: &Path, run: &[&Media]) -> Option<bool> {
    let leader = &run.first()?.file;
    let path = dir.join(run_name(leader)?);
    let bytes = read(&path)?;
    let header: Value = serde_json::from_slice(bytes.split(|b| *b == b'\n').next()?).ok()?;
    let record = &header["_solstone_processing"];
    if header["raw"] != *leader || !matches_run(dir, run, record) {
        return None;
    }
    match record["state"].as_str()? {
        "analyzed" if has_words(&path) => Some(true),
        "empty"
            if !run
                .iter()
                .any(|item| has_words(&dir.join(&item.file).with_extension("gtext"))) =>
        {
            Some(false)
        }
        _ => None,
    }
}

pub fn has_words(path: &Path) -> bool {
    read(path).is_some_and(|b| {
        b.split(|c| *c == b'\n')
            .skip(1)
            .filter_map(|l| serde_json::from_slice::<Value>(l).ok())
            .any(|row| row["text"].as_str().is_some_and(|s| !s.trim().is_empty()))
    })
}

pub fn wav_pcm(bytes: &[u8]) -> Option<&[u8]> {
    wav_item(bytes).map(|(pcm, _)| pcm)
}

/// A LIST of type glw1 carries the first sample's position within the
/// current recording. Older readers ignore the optional RIFF metadata.
pub fn wav_item(bytes: &[u8]) -> Option<(&[u8], Option<u64>)> {
    let mut offset = None;
    if bytes.len() < 12
        || &bytes[..4] != b"RIFF"
        || &bytes[8..12] != b"WAVE"
        || bytes[4..8] != ((bytes.len() - 8) as u32).to_le_bytes()
    {
        return None;
    }
    let mut rest = &bytes[12..];
    let mut format = false;
    let mut samples = None;
    while !rest.is_empty() {
        if rest.len() < 8 {
            return None;
        }
        let size = u32::from_le_bytes(rest[4..8].try_into().ok()?) as usize;
        let data = rest.get(8..8 + size)?;
        match &rest[..4] {
            b"fmt "
                if !format
                    && data
                        .starts_with(&[1, 0, 1, 0, 128, 62, 0, 0, 0, 125, 0, 0, 2, 0, 16, 0])
                    && (size == 16 || size == 18 && data[16..] == [0, 0]) =>
            {
                format = true
            }
            b"data"
                if format
                    && samples.is_none()
                    && size.is_multiple_of(2)
                    && (2..=1920000).contains(&size) =>
            {
                samples = Some(data)
            }
            b"LIST" if data.starts_with(b"glw1") => {
                if samples.is_none()
                    || offset.is_some()
                    || size != 20
                    || &data[4..12] != b"samp\x08\0\0\0"
                {
                    return None;
                }
                offset = Some(u64::from_le_bytes(data[12..].try_into().ok()?));
            }
            b"JUNK" | b"LIST" | b"fact" => {}
            _ => return None,
        }
        rest = rest.get(8 + size + size % 2..)?;
    }
    Some((samples?, offset))
}

#[cfg(any(
    feature = "test-fixtures",
    all(test, feature = "full-tests", feature = "glow-dev")
))]
#[allow(clippy::disallowed_methods)]
pub fn fixture(root: &Path, parts: &[(u64, &[u8])], typing: &[[u64; 2]]) -> PathBuf {
    voice_fixture(root, parts, typing, false)
}

#[cfg(any(
    feature = "test-fixtures",
    all(test, feature = "full-tests", feature = "glow-dev")
))]
#[allow(clippy::disallowed_methods)]
pub fn voice_fixture(
    root: &Path,
    parts: &[(u64, &[u8])],
    typing: &[[u64; 2]],
    recording: bool,
) -> PathBuf {
    use serde_json::json;
    use std::fs;
    let id = "00000000-0000-4000-8000-000000000002";
    let dir = root.join("chronicle/20260101/lab_glow/120000_300");
    let receipts = root.join("config/glow/received");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(&receipts).unwrap();
    let mut media = vec![];
    let mut files = vec![];
    let mut write = |file: &str, bytes: &[u8]| {
        fs::write(dir.join(file), bytes).unwrap();
        files.push(json!({"written":file,"size":bytes.len(),"sha256":hash(bytes)}));
    };
    for (i, (at, pcm)) in parts.iter().enumerate() {
        let name = format!("glow-{i}.gwav");
        write(
            &name,
            &VoiceRun {
                pcm: pcm.to_vec(),
                proof: Value::Null,
            }
            .wav(),
        );
        let mut item = json!({"file":name,"at_ms":at,"kind":"voice","samples":pcm.len()/2});
        if recording {
            item["recording"] = json!(true);
        }
        media.push(item);
    }
    let manifest=json!({"id":id,"source":"glow","owner":true,"opened_at":"2026-01-01T12:00:00Z","duration_ms":300000,"typing_ms":typing,"text":"","media":media}).to_string();
    write("glow.json", manifest.as_bytes());
    let event = json!({"record_type":"device_ingest","source":"glow","cid":"lab","segment":"120000_300","day":"20260101","stream":"lab_glow","files":files});
    fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
    fs::write(
        receipts.join(id),
        json!({"done":true,"day":"20260101","stream":"lab_glow","key":"120000_300","cid":"lab"})
            .to_string(),
    )
    .unwrap();
    dir
}

#[cfg(all(test, feature = "full-tests", feature = "glow-dev"))]
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;
    use crate::{glow, test_support::TempDir};
    use serde_json::json;
    use std::fs;
    #[test]
    fn glow_runs_keep_pcm_and_timing() {
        let root = TempDir::new();
        let a = vec![7; 3200];
        let b = vec![8; 3200];
        let c = vec![9; 3200];
        let dir = fixture(
            root.path(),
            &[(214, &b), (15, &a), (329, &c), (500, &a)],
            &[[430, 499]],
        );
        let leader = dir.join("glow-1.gwav");
        assert_eq!(glow::handler(&leader), Some("transcribe"));
        assert_eq!(glow::handler(&dir.join("glow-0.gwav")), None);
        assert_eq!(glow::handler(&dir.join("glow-3.gwav")), Some("transcribe"));
        let result = voice_run(&leader).unwrap();
        assert_eq!(result.proof["sizes"], json!([3244, 3244, 3244]));
        let audio = result.wav();
        assert_eq!(
            wav_pcm(&audio).unwrap(),
            [a, vec![0; 99 * 32], b, vec![0; 15 * 32], c].concat()
        );
        fs::write(dir.join("glow-2.gwav"), vec![4; 3244]).unwrap();
        assert!(voice_run(&leader).is_none());
        let expanded = vec![7; 2_097_153];
        let mut reader = std::io::Cursor::new(&expanded);
        assert!(read_verified(&mut reader, &json!({"size":3244})).is_none());
        assert_eq!(reader.position(), 3245);
        reader.set_position(0);
        assert!(
            read_verified(
                &mut reader,
                &json!({"size":expanded.len(),"sha256":hash(&expanded)})
            )
            .is_none()
        );
        assert_eq!(reader.position(), 0);
        fs::write(dir.join("glow-2.gwav"), expanded).unwrap();
        assert!(voice_run(&leader).is_none());
        fs::remove_file(dir.join("glow-2.gwav")).unwrap();
        assert!(voice_run(&leader).is_none());
    }

    #[test]
    fn visual_origins_completed_silent_run_leaves_the_frame_readable() {
        let root = TempDir::new();
        let pcm = [0; 3200];
        let dir = fixture(root.path(), &[(0, &pcm), (100, &pcm)], &[]);
        let load = |name: &str| {
            serde_json::from_slice::<Value>(&fs::read(dir.join(name)).unwrap()).unwrap()
        };
        let mut manifest = load("glow.json");
        manifest["media"]
            .as_array_mut()
            .unwrap()
            .push(json!({"file":"glow-2.gframe","kind":"rear","at_ms":50}));
        let bytes = manifest.to_string();
        let mut event = load("events.jsonl");
        let proof = event["files"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|p| p["written"] == "glow.json")
            .unwrap();
        proof["sha256"] = json!(hash(bytes.as_bytes()));
        proof["size"] = json!(bytes.len());
        fs::write(dir.join("glow.json"), bytes).unwrap();
        fs::write(dir.join("events.jsonl"), event.to_string()).unwrap();
        let frame = json!({"raw":"glow-2.gframe","_solstone_processing":{"handler":"depict","state":"analyzed"}});
        fs::write(
            dir.join("glow-2.gtext"),
            format!("{frame}\n{}\n", json!({"text":"Mira Ellis"})),
        )
        .unwrap();
        assert!(glow::complete_lines(&dir).is_none());
        let leader = dir.join("glow-0.gwav");
        let run = voice_run(&leader).unwrap();
        let header = json!({"raw":"glow-0.gwav","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"empty","input_size":3244,RUN:run.proof}});
        fs::write(glow::output(&leader), header.to_string()).unwrap();
        let lines = glow::complete_lines(&dir).unwrap();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].frame.is_some());
        assert_eq!(lines[0].text, "Mira Ellis");
    }

    #[test]
    fn glow_runs_recover_once_and_survive_expiry() {
        let root = TempDir::new();
        let pcm = vec![2; 3200];
        let parts: Vec<_> = (0..1147).map(|i| (i * 100, pcm.as_slice())).collect();
        let dir = fixture(root.path(), &parts, &[]);
        let leader = dir.join("glow-0.gwav");
        let run = voice_run(&leader).unwrap();
        assert_eq!(run.pcm, pcm.repeat(1147));
        let output = glow::output(&leader);
        let old = leader.with_extension("gtext");
        let write = |p: &Path, state: &str, word: &str| {
            let mut header = json!({"raw":"glow-0.gwav","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":state,"input_size":3244}});
            if p == output {
                header["_solstone_processing"][RUN] = run.proof.clone();
            }
            fs::write(
                p,
                format!(
                    "{header}\n{}\n",
                    json!({"text":word,"timing":{"start":37.25}})
                ),
            )
            .unwrap();
        };
        let words = || {
            glow::lines(&dir)
                .unwrap()
                .into_iter()
                .map(|l| (l.at_ms, l.text))
                .collect::<Vec<_>>()
        };
        write(&old, "analyzed", "partial");
        assert_ne!(output, old);
        assert!(!output.exists());
        for state in ["failed", "empty"] {
            write(&output, state, "");
            assert_eq!(words(), [(37250, "partial".to_owned())]);
        }
        write(&output, "analyzed", "complete");
        assert_eq!(words(), [(37250, "complete".to_owned())]);
        fs::remove_file(&leader).unwrap();
        assert_eq!(words(), [(37250, "complete".to_owned())]);
        let moved = root.path().join("removed");
        fs::rename(&dir, &moved).unwrap();
        assert!(glow::lines(&dir).is_none());
        fs::rename(&moved, &dir).unwrap();
        assert_eq!(words(), [(37250, "complete".to_owned())]);
    }

    #[test]
    fn glow_runs_rebuild_sample_and_balance_tail() {
        let wav = include_bytes!("../../../../fixtures/parakeet_sample.wav");
        // The sample has a non-wire FLLR chunk. Rewrap just its PCM.
        assert_eq!(&wav[4088..4092], b"data");
        let pcm = &wav[4096..];
        for ms in [100usize, 500] {
            let root = TempDir::new();
            let parts: Vec<_> = pcm
                .chunks(ms * 32)
                .enumerate()
                .map(|(i, b)| ((i * ms) as u64, b))
                .collect();
            let dir = fixture(root.path(), &parts, &[]);
            assert_eq!(voice_run(&dir.join("glow-0.gwav")).unwrap().pcm, pcm);
        }
        let root = TempDir::new();
        let data = vec![0; 3200];
        let parts: Vec<_> = (0..1801).map(|i| (i * 100, data.as_slice())).collect();
        let dir = fixture(root.path(), &parts, &[]);
        let g = glow::load(&dir).unwrap();
        let lengths: Vec<_> = g.voice_runs().iter().map(Vec::len).collect();
        assert_eq!(lengths, [900, 901]);
        let root = TempDir::new();
        let data = vec![4; 3230];
        let parts: Vec<_> = (0..1800).map(|i| (i * 100, data.as_slice())).collect();
        let dir = fixture(root.path(), &parts, &[]);
        let g = glow::load(&dir).unwrap();
        assert_eq!(g.voice_runs().len(), 2);
        for run in g.voice_runs() {
            assert!(voice_run(&dir.join(&run[0].file)).unwrap().pcm.len() <= 180000 * 32);
        }
        let root = TempDir::new();
        let long = vec![4; 60000 * 32];
        let mark = vec![7; 5000 * 32];
        let dir = fixture(
            root.path(),
            &[
                (0, &long),
                (60000, &long),
                (120000, &long),
                (180500, &mark),
                (185500, &mark),
            ],
            &[],
        );
        let audio = playback(&dir.join("glow-0.gwav")).unwrap();
        assert_eq!(audio.len(), 44 + 180500 * 32);
        assert!(audio[44 + 180000 * 32..].iter().all(|&b| b == 0));
        assert_eq!(
            &playback(&dir.join("glow-3.gwav")).unwrap()[44..],
            mark.repeat(2)
        );
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)]
mod watch_tests {
    use super::*;
    use crate::{glow, test_support::TempDir};
    use serde_json::json;
    use std::fs;

    #[test]
    fn watch_glow_publication_compat_lines_and_runs_split_across_tapped_notes() {
        use super::super::{
            Glow, GlowDevice, TappedCategory, TappedNote, TappedWord, TappedWordKind,
        };

        // 1. Backward compat: phone Glow omits "device" and "notes", and pre-change JSON loads.
        let legacy = json!({
            "id": "00000000-0000-4000-8000-000000000010",
            "source": "glow",
            "owner": true,
            "opened_at": "2026-01-01T12:00:00Z",
            "duration_ms": 1000,
            "text": "quiet thought",
            "text_at_ms": 500,
            "typing_ms": [[0, 500]],
            "media": []
        });
        let parsed: Glow = serde_json::from_value(legacy).unwrap();
        assert_eq!(parsed.device, None);
        assert!(parsed.notes.is_empty());
        let serialized: Value = serde_json::to_value(&parsed).unwrap();
        assert!(serialized.get("device").is_none());
        assert!(serialized.get("notes").is_none());

        let write_seg =
            |root: &Path, id: &str, event_source: &str, manifest: Value, wavs: &[(&str, &[u8])]| {
                let day = "20260101";
                let stream = "phone_watch_glow";
                let key = "120000_60";
                let dir = root.join("chronicle").join(day).join(stream).join(key);
                let receipts = root.join("config/glow/received");
                fs::create_dir_all(&dir).unwrap();
                fs::create_dir_all(&receipts).unwrap();
                let mut files = Vec::new();
                for (name, bytes) in wavs {
                    fs::write(dir.join(name), bytes).unwrap();
                    files
                        .push(json!({"written": name, "size": bytes.len(), "sha256": hash(bytes)}));
                }
                let raw = manifest.to_string();
                files.push(
                json!({"written": "glow.json", "size": raw.len(), "sha256": hash(raw.as_bytes())}),
            );
                fs::write(dir.join("glow.json"), &raw).unwrap();
                let event = json!({
                    "record_type": "device_ingest",
                    "source": event_source,
                    "cid": "phone",
                    "segment": key,
                    "day": day,
                    "stream": stream,
                    "files": files
                });
                fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
                fs::write(
                    receipts.join(id),
                    json!({"done": true, "day": day, "stream": stream, "key": key, "cid": "phone"})
                        .to_string(),
                )
                .unwrap();
                dir
            };

        let note = TappedNote {
            id: "11111111-1111-4111-8111-111111111111".to_owned(),
            at_ms: 980,
            text: "i'm with Maya".to_owned(),
            category: TappedCategory::Moment,
            parts: vec!["moment".to_owned(), "i_m_with".to_owned()],
            word: Some(TappedWord {
                kind: TappedWordKind::Person,
                value: "Maya".to_owned(),
            }),
            via_recent: true,
        };
        let pcm = vec![1u8; 16_000 * 2];
        let wav = [wav_header(pcm.len() as u32), pcm].concat();

        // 2. Valid watch glow loads, splits unmarked voice runs even with 20 ms clock jitter
        //    before end(a), and emits "owner tapped from watch" lines + clean render().
        let root = TempDir::new();
        let id = "00000000-0000-4000-8000-000000000011";
        let dir = write_seg(
            root.path(),
            id,
            "watch-glow",
            json!({
                "id": id,
                "source": "glow",
                "device": "watch",
                "owner": true,
                "opened_at": "2026-01-01T12:00:00Z",
                "duration_ms": 5000,
                "text": "",
                "text_at_ms": null,
                "typing_ms": [],
                "notes": [note],
                "media": [
                    {"kind": "voice", "file": "glow-0.gwav", "at_ms": 0, "samples": 16000},
                    {"kind": "voice", "file": "glow-1.gwav", "at_ms": 1100, "samples": 16000}
                ]
            }),
            &[("glow-0.gwav", &wav), ("glow-1.gwav", &wav)],
        );
        if glow::ENABLED {
            let g = glow::load(&dir).expect("valid watch glow loads");
            assert_eq!(g.device, Some(GlowDevice::Watch));
            assert!(g.has_written_content());
            assert_eq!(
                g.voice_runs().len(),
                2,
                "tapped note at 980ms splits 0..1000ms and 1100..2100ms"
            );
            let reading = glow::owner_lines(&dir).expect("owner lines");
            assert_eq!(reading.lines.len(), 1);
            assert_eq!(reading.lines[0].channel, "owner tapped from watch");
            assert_eq!(reading.lines[0].text, "i'm with Maya");
            assert_eq!(
                reading.lines[0].render(),
                "[glow 12:00:00 +980ms owner tapped from watch] i'm with Maya"
            );
            let tap = reading.lines[0].tap.as_ref().expect("tap metadata");
            assert_eq!(tap.category, TappedCategory::Moment);
            assert_eq!(tap.parts, vec!["moment", "i_m_with"]);
            assert_eq!(tap.word.as_ref().unwrap().value, "Maya");
            assert!(tap.via_recent);
        } else {
            assert!(glow::load(&dir).is_none());
        }

        // 3. Fail-closed publication checks.
        for (idx, (event_source, manifest)) in [
            (
                "glow",
                json!({
                    "id": "00000000-0000-4000-8000-000000000012",
                    "source": "glow",
                    "device": "watch",
                    "owner": true,
                    "opened_at": "2026-01-01T12:00:00Z",
                    "duration_ms": 1000,
                    "text": "",
                    "text_at_ms": null,
                    "typing_ms": [],
                    "notes": [note],
                    "media": []
                }),
            ),
            (
                "glow",
                json!({
                    "id": "00000000-0000-4000-8000-000000000013",
                    "source": "glow",
                    "owner": true,
                    "opened_at": "2026-01-01T12:00:00Z",
                    "duration_ms": 1000,
                    "text": "",
                    "text_at_ms": null,
                    "typing_ms": [],
                    "notes": [note],
                    "media": []
                }),
            ),
            (
                "watch-glow",
                json!({
                    "id": "00000000-0000-4000-8000-000000000014",
                    "source": "glow",
                    "device": "watch",
                    "owner": true,
                    "opened_at": "2026-01-01T12:00:00Z",
                    "duration_ms": 1000,
                    "text": "typed on watch",
                    "text_at_ms": 500,
                    "typing_ms": [[0, 500]],
                    "notes": [],
                    "media": []
                }),
            ),
            (
                "watch-glow",
                json!({
                    "id": "00000000-0000-4000-8000-000000000015",
                    "source": "glow",
                    "device": "watch",
                    "owner": true,
                    "opened_at": "2026-01-01T12:00:00Z",
                    "duration_ms": 1000,
                    "text": "",
                    "text_at_ms": null,
                    "typing_ms": [],
                    "notes": [note],
                    "media": [{"kind": "front", "file": "glow-0.gframe", "at_ms": 0}]
                }),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let bad_root = TempDir::new();
            let bad_id = manifest["id"].as_str().unwrap().to_owned();
            let bad_dir = write_seg(bad_root.path(), &bad_id, event_source, manifest, &[]);
            assert!(
                glow::load(&bad_dir).is_none(),
                "invalid watch glow case {idx} must fail closed"
            );
        }
    }
}
