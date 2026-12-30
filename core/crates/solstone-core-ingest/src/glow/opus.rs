// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A watch sends its voice as Ogg Opus. It is stored as the same PCM recording
//! a WAV glow gets, so nothing after intake knows the difference. Decoding is
//! slow next to the rest of intake and never runs under the glow lock.
use super::{
    Failure::{Invalid, Unavailable},
    Result,
    store::{self, private},
    wire::Part,
};
use solstone_core_journal_io::{ExclusiveStagedDir, StagedDirOptions};
use solstone_core_observe_audio::{AudioError, decode_f32_mono_bounded};
use solstone_core_ogg_opus::{MAX_CLIP, MAX_END_TRIM, mono_opus};
use std::{collections::HashMap, fs, path::Path};

// Counted at 48 kHz, stored at 16 kHz.
const MAX_CLIP_SAMPLES: u64 = MAX_CLIP / 3;
const MAX_TRIM_SAMPLES: u64 = MAX_END_TRIM / 3;
/// One window is at most five minutes. The rest is room for a late stop.
pub(super) const MAX_GLOW_SAMPLES: u64 = 360 * 16_000;

/// Little-endian 16 kHz mono PCM for each Opus item of one part, in order.
pub(super) type Clips = Vec<Vec<u8>>;

/// The clips of the stored parts, by the hash of the very bytes decoded.
#[derive(Default)]
pub(super) struct Decoded(HashMap<String, Result<Clips>>);

impl Decoded {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn keep(&mut self, hash: String, clips: Clips) {
        if !clips.is_empty() {
            self.0.insert(hash, Ok(clips));
        }
    }
    pub fn clips(&self, hash: &str) -> Result<&[Vec<u8>]> {
        match self.0.get(hash) {
            None => Ok(&[]),
            Some(Ok(clips)) => Ok(clips),
            Some(Err(_)) => Err(Invalid),
        }
    }
}

fn wrong_or_passing(error: &AudioError) -> super::Failure {
    const EINVAL: i32 = 22;
    match error {
        // A number from the system is about this computer, not the clip.
        // FFmpeg reports bad data without one, or as a bad argument.
        _ if error.ffmpeg_errno().is_some_and(|n| n != EINVAL) => Unavailable,
        AudioError::DecodedSampleLimit { .. }
        | AudioError::NoAudioStream { .. }
        | AudioError::NoDecodedAudio { .. }
        | AudioError::EmptyInput { .. }
        | AudioError::CorruptInput { .. } => Invalid,
        _ => Unavailable,
    }
}

/// `counted` is the clip's length from its packets. A clip whose last page has
/// the wrong position comes back shorter, with nothing else to show for it.
fn decode(dir: &Path, bytes: &[u8], counted: u64) -> Result<Vec<u8>> {
    let path = dir.join("clip.opus");
    fs::write(&path, bytes)?;
    let samples = decode_f32_mono_bounded(&path, MAX_CLIP_SAMPLES as usize)
        .map_err(|error| wrong_or_passing(&error))?;
    if samples.len() as u64 + MAX_TRIM_SAMPLES < counted {
        return Err(Invalid);
    }
    Ok(samples
        .into_iter()
        .flat_map(|s| ((s * 32768.).round().clamp(-32768., 32767.) as i16).to_le_bytes())
        .collect())
}

/// Every clip is checked and measured before the decoder opens the first one.
pub(super) fn decode_part(root: &Path, cid: &str, part: &Part) -> Result<Clips> {
    let items = part.opus()?;
    if items.is_empty() {
        return Ok(vec![]);
    }
    let mut clips = Vec::with_capacity(items.len());
    let mut total = 0;
    for bytes in &items {
        let clip = mono_opus(bytes).ok_or(Invalid)?;
        let samples = clip.samples.div_ceil(3);
        total += samples;
        if samples > MAX_CLIP_SAMPLES || total > MAX_GLOW_SAMPLES {
            return Err(Invalid);
        }
        clips.push((clip.bytes, samples));
    }
    #[cfg(test)]
    store::pause::at(root, "decoding");
    let device = store::incoming(root, cid);
    private(&device)?;
    let dir = ExclusiveStagedDir::create_in(
        &device,
        "opus".as_ref(),
        StagedDirOptions {
            directory_mode: Some(0o700),
        },
    )
    .map_err(|_| Unavailable)?;
    #[cfg(test)]
    store::pause::at(root, "writing");
    clips
        .into_iter()
        .map(|(bytes, counted)| decode(dir.path(), bytes, counted))
        .collect()
}

/// Decode what finish will need. This never answers the request: a part that is
/// missing, changed or passingly unreadable is left out, and finish finds out
/// under its lock.
pub(super) fn prepare(root: &Path, cid: &str, id: &str, parts: usize, decoded: &mut Decoded) {
    let stage = store::incoming(root, cid).join(id);
    let mut total = 0;
    for index in 0..parts {
        let Ok(bytes) = fs::read(stage.join(index.to_string())) else {
            return;
        };
        let hash = store::digest(&bytes);
        if decoded.0.contains_key(&hash) {
            continue;
        }
        let clips = Part::parse(&bytes).and_then(|part| decode_part(root, cid, &part));
        match clips {
            Ok(clips) => {
                total += clips.iter().map(|c| c.len() as u64 / 2).sum::<u64>();
                decoded.keep(hash, clips);
                // Finish refuses at this part, so the rest is never needed.
                if total > MAX_GLOW_SAMPLES {
                    return;
                }
            }
            Err(Invalid) => {
                decoded.0.insert(hash, Err(Invalid));
            }
            Err(_) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passing_fault_is_not_the_clips_fault() {
        let path = || "clip.opus".into();
        let corrupt = |errno| AudioError::CorruptInput {
            path: path(),
            detail: String::new(),
            errno,
        };
        let full = AudioError::Io {
            path: path(),
            source: std::io::Error::from(std::io::ErrorKind::StorageFull),
        };
        let numbers = [2, 5, 12, 13, 16, 23, 24, 28].map(|n| corrupt(Some(n)));
        for error in numbers.into_iter().chain([full]) {
            assert_eq!(wrong_or_passing(&error), Unavailable, "{error}");
        }
        let long = AudioError::DecodedSampleLimit {
            path: path(),
            max_samples: 1,
        };
        for error in [
            long,
            corrupt(None),
            corrupt(Some(22)),
            AudioError::NoDecodedAudio { path: path() },
        ] {
            assert_eq!(wrong_or_passing(&error), Invalid, "{error}");
        }
    }

    use solstone_core_ogg_opus::{EndMark, Prepared, RawOggPage, prepare, read_raw_ogg_pages};

    const SWEEP: &[u8] = include_bytes!("../../../../fixtures/glow/sweep-12s.opus");

    fn accepted(root: &Path, bytes: &[u8]) -> Vec<i16> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let part = serde_json::json!({
            "v":1,"source":"glow","id":"db54e2b0-708d-4074-bab8-fd5578e77190","index":0,
            "items":[{"kind":"voice","at_ms":0,"codec":"opus","data":STANDARD.encode(bytes)}],
        });
        let part = Part::parse(part.to_string().as_bytes()).unwrap();
        let clips = decode_part(root, "phone", &part).expect("the journal takes it");
        clips[0]
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect()
    }

    /// The rule the phones rely on: what `prepare` hands them, this takes.
    #[test]
    fn what_a_phone_prepares_is_taken() {
        let dir = tempfile::tempdir().unwrap();
        let examples: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../docs/openapi/client-ingest-contract/fixtures/glow.json"
        ))
        .unwrap();
        let clips = |list: &str| -> Vec<Vec<u8>> {
            let parts = examples[list].as_array().unwrap().iter();
            parts
                .flat_map(|case| case["parts"].as_array().unwrap())
                .filter_map(|items| {
                    let part = serde_json::json!({"v":1,"source":"glow","index":0,
                        "id":"db54e2b0-708d-4074-bab8-fd5578e77190","items":items});
                    Part::parse(part.to_string().as_bytes()).ok()?.opus().ok()
                })
                .flatten()
                .collect()
        };
        let good = clips("opus_accepted");
        assert!(good.len() > 3);
        for bytes in good {
            let Prepared::Sound(sound) = prepare(&bytes) else {
                panic!("an accepted clip was not prepared");
            };
            assert!(sound.bytes == bytes && sound.from_start && !sound.damaged);
        }
        let refused = clips("opus_refused");
        assert!(refused.len() > 8);
        for bytes in refused {
            if let Prepared::Sound(sound) = prepare(&bytes) {
                accepted(dir.path(), &sound.bytes);
            }
        }

        // The same for a real encoder's pages, damaged at random.
        let whole = accepted(dir.path(), SWEEP);
        let pages = read_raw_ogg_pages(SWEEP, EndMark::Required).unwrap();
        let mut seed = 0x2545_f491_4f6c_dd1d_u64;
        let mut random = move |below: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % below as u64) as usize
        };
        let rounds = if cfg!(feature = "full-tests") {
            3000
        } else {
            150
        };
        let (mut kept, mut moved) = (0, 0);
        for round in 0..rounds {
            let mut damaged = pages.clone();
            for _ in 0..random(3) {
                let at = random(damaged.len());
                match random(6) {
                    0 => drop(damaged.remove(at)),
                    1 => damaged.insert(at, damaged[at].clone()),
                    2 => damaged[at].header_type = random(8) as u8,
                    3 => damaged[at].granule_pos = random(1 << 20) as i64 - (1 << 18),
                    4 => damaged[at].serial += 1,
                    _ => damaged.swap(at, 2),
                }
            }
            let mut bytes: Vec<u8> = damaged.iter().flat_map(RawOggPage::to_bytes).collect();
            for _ in 0..random(3) {
                let at = random(bytes.len());
                match random(3) {
                    0 => bytes[at] ^= 1 << random(8),
                    1 => bytes.truncate(at.max(1)),
                    _ => drop(bytes.drain(at..(at + random(4000)).min(bytes.len()))),
                }
                if bytes.is_empty() {
                    break;
                }
            }
            let Prepared::Sound(sound) = prepare(&bytes) else {
                continue;
            };
            let samples = accepted(dir.path(), &sound.bytes);
            assert!(
                (samples.len() as u64).abs_diff(sound.samples / 3) <= MAX_TRIM_SAMPLES,
                "round {round}"
            );
            kept += 1;
            moved += usize::from(sound.skipped > 0);
        }
        assert!(kept > rounds / 2 && moved > rounds / 50, "{kept} {moved}");

        // A page lost in the middle: what follows is the right sound, in place.
        let mut gap = pages.clone();
        gap.remove(5);
        let bytes: Vec<u8> = gap.iter().flat_map(RawOggPage::to_bytes).collect();
        let Prepared::Sound(sound) = prepare(&bytes) else {
            panic!("no sound left");
        };
        let samples = accepted(dir.path(), &sound.bytes);
        let place = (sound.skipped / 3) as usize;
        // The decoder needs a moment to settle after a cold start.
        let part = &samples[8_000..40_000];
        let apart = |lag: usize| -> f64 {
            let there = &whole[place + 8_000 + lag - 320..];
            let pairs = part.iter().zip(there);
            pairs
                .map(|(a, b)| f64::from(*a as i32 - *b as i32).abs())
                .sum()
        };
        let best = (0..=640)
            .min_by(|&a, &b| apart(a).total_cmp(&apart(b)))
            .unwrap();
        assert!(
            best.abs_diff(320) <= 320 && best != 0 && best != 640,
            "{best}"
        );
        assert!(apart(best) * 10. < apart(320 + 200), "{best}");
    }
}
