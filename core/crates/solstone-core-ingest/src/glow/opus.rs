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
use solstone_core_observe_audio::{AudioError, decode_f32_mono_bounded, ogg::mono_opus};
use std::{collections::HashMap, fs, path::Path};

const MAX_CLIP_SAMPLES: u64 = 60 * 16_000;
/// The longest Opus packet, 120 ms. An encoder trims less than one at the end.
const MAX_TRIM_SAMPLES: u64 = 1_920;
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
}
