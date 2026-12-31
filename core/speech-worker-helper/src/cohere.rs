// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{RawDecodeOutput, RecognizerInstance};
use serde::Deserialize;
use solstone_core_speech_wire::Suppression;
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::path::Path;
use std::ptr::{NonNull, null};
use unicode_normalization::UnicodeNormalization;

const BLANK: i32 = 14964;
unsafe extern "C" {
    fn solstone_speech_last_error() -> *const c_char;
    fn cohere_open(
        encoder: *const c_char,
        decoder: *const c_char,
        tokens: *const c_char,
        language_tag: *const c_char,
        threads: i32,
        low_ram: i32,
    ) -> *mut c_void;
    fn cohere_close(ptr: *mut c_void);
    fn cohere_decode(
        ptr: *mut c_void,
        x: *const f32,
        samples: i32,
        scores: *mut *const f32,
        edges: *mut *const f32,
        text: *mut *const u8,
        length: *mut i32,
    ) -> i32;
    fn align_words(
        scores: *const f32,
        edges: *const f32,
        frames: i32,
        labels: *const i32,
        ends: *const i32,
        words: i32,
        out: *mut i32,
    ) -> i32;
}

#[derive(Deserialize)]
struct Tokenizer {
    model: Model,
}
#[derive(Deserialize)]
struct Model {
    vocab: HashMap<String, i32>,
    merges: Vec<[String; 2]>,
}
struct Alphabet {
    vocab: HashMap<String, i32>,
    ranks: HashMap<(i32, i32), (usize, i32)>,
}

impl Alphabet {
    fn new(model: Model) -> Result<Self, String> {
        let vocab = model.vocab;
        if vocab.len() != 14716
            || vocab.values().any(|id| !(0..=BLANK).contains(id))
            || vocab.get("▁") != Some(&BLANK)
            || (0..=255).any(|b| vocab.get(&format!("<0x{b:02X}>")) != Some(&(b + 1)))
        {
            return Err("invalid alignment alphabet".into());
        }
        let mut ranks = HashMap::new();
        let id = |s: &str| {
            vocab
                .get(s)
                .copied()
                .filter(|k| (0..=BLANK).contains(k))
                .ok_or("unknown merge symbol")
        };
        for (rank, [a, b]) in model.merges.into_iter().enumerate() {
            ranks.insert((id(&a)?, id(&b)?), (rank, id(&format!("{a}{b}"))?));
        }
        Ok(Self { vocab, ranks })
    }

    // Normalize only the labels. The transcript retains case and punctuation.
    fn encode(&self, word: &str) -> Vec<i32> {
        let chars: Vec<_> = word.nfkc().flat_map(char::to_lowercase).collect();
        let mut ids = vec![BLANK];
        for (i, &ch) in chars.iter().enumerate() {
            let decimal = matches!(ch, '.' | '\u{66b}')
                && i > 0
                && chars[i - 1].is_numeric()
                && chars.get(i + 1).is_some_and(|c| c.is_numeric());
            if !ch.is_alphanumeric() && !decimal {
                continue;
            }
            let symbol = if decimal {
                ".".to_owned()
            } else {
                ch.to_string()
            };
            if let Some(&id) = self.vocab.get(&symbol) {
                ids.push(id)
            } else {
                ids.extend(symbol.bytes().map(|b| i32::from(b) + 1))
            }
        }
        while let Some((_, i, replacement)) = ids
            .windows(2)
            .enumerate()
            .filter_map(|(i, pair)| {
                self.ranks
                    .get(&(pair[0], pair[1]))
                    .map(|&(rank, r)| (rank, i, r))
            })
            .min()
        {
            ids[i] = replacement;
            ids.remove(i + 1);
        }
        ids.retain(|&id| id != BLANK);
        ids
    }
}

struct Recognizer {
    ptr: NonNull<c_void>,
    alphabet: Alphabet,
}
impl Drop for Recognizer {
    fn drop(&mut self) {
        // SAFETY: only this instance owns the native recognizer.
        unsafe { cohere_close(self.ptr.as_ptr()) }
    }
}

pub(super) fn open(
    encoder: &Path,
    decoder: &Path,
    tokens: &Path,
    alignment: &Path,
    language_tag: Option<&str>,
    threads: u16,
    low_ram: bool,
) -> Result<Box<dyn RecognizerInstance>, String> {
    let path = |p: &Path| {
        CString::new(p.to_str().ok_or("invalid model path")?).map_err(|_| "invalid model path")
    };
    let (enc, dec, tok) = (path(encoder)?, path(decoder)?, path(tokens)?);
    let lang_c = match language_tag {
        Some(tag) => Some(CString::new(tag).map_err(|_| "invalid language_tag")?),
        None => None,
    };
    let file = std::fs::File::open(alignment).map_err(|_| "missing alignment vocabulary")?;
    if file
        .metadata()
        .map_err(|_| "missing vocabulary size")?
        .len()
        > 4 * 1024 * 1024
    {
        return Err("oversized alignment vocabulary".into());
    }
    let tokenizer: Tokenizer = serde_json::from_reader(std::io::BufReader::new(file))
        .map_err(|_| "invalid alignment vocabulary")?;
    let alphabet = Alphabet::new(tokenizer.model)?;
    // SAFETY: paths and optional language_tag remain valid through construction.
    let ptr = unsafe {
        cohere_open(
            enc.as_ptr(),
            dec.as_ptr(),
            tok.as_ptr(),
            lang_c.as_ref().map_or(null(), |c| c.as_ptr()),
            i32::from(threads),
            i32::from(low_ram),
        )
    };
    let Some(ptr) = NonNull::new(ptr) else {
        // SAFETY: solstone_speech_last_error returns a valid NUL-terminated
        // thread-local C string populated by cohere_open on failure.
        let detail = unsafe {
            let err_ptr = solstone_speech_last_error();
            if err_ptr.is_null() {
                String::new()
            } else {
                CStr::from_ptr(err_ptr).to_string_lossy().into_owned()
            }
        };
        return Err(if detail.is_empty() {
            "failed to open Cohere model".into()
        } else {
            detail
        });
    };
    Ok(Box::new(Recognizer { ptr, alphabet }))
}

fn transcript(bytes: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid decoded UTF-8")?;
    if text.contains(['\0', '\u{fffd}']) {
        return Err("invalid decoded character".into());
    }
    Ok(text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .nfc()
        .collect())
}

impl RecognizerInstance for Recognizer {
    fn decode(&mut self, rate: u32, samples: &[f32]) -> Result<RawDecodeOutput, String> {
        if rate != 16000 || samples.is_empty() || samples.len() > 480000 {
            return Err("invalid audio window".into());
        }
        let (mut scores, mut edges, mut buf, mut len) = (null(), null(), null(), 0);
        let mut output = RawDecodeOutput {
            text: String::new(),
            tokens: Vec::new(),
            timestamps: Vec::new(),
            durations: Vec::new(),
            suppression: None,
        };
        // SAFETY: exclusive recognizer, bounded input, and initialized output slots.
        let frames = unsafe {
            cohere_decode(
                self.ptr.as_ptr(),
                samples.as_ptr(),
                samples.len() as i32,
                &mut scores,
                &mut edges,
                &mut buf,
                &mut len,
            )
        };
        // The native decoder reports an intentionally empty window as 0 (silence),
        // 1 (runaway repetition guard) or 2 (token limit without an end of sequence).
        let suppression = match frames {
            0 => Some(Suppression::Silence),
            1 => Some(Suppression::Runaway),
            2 => Some(Suppression::MaxTokens),
            _ => None,
        };
        if suppression.is_some() {
            output.suppression = suppression;
            return Ok(output);
        }
        if !(3..=3002).contains(&frames)
            || len < 0
            || buf.is_null()
            || scores.is_null()
            || edges.is_null()
        {
            return Err("Cohere inference failed".into());
        }
        // SAFETY: byte length comes from the joined native string. No decode
        // or close can invalidate the text or logits while we hold &mut self.
        output.text = transcript(unsafe { std::slice::from_raw_parts(buf, len as usize) })?;
        if output.text.is_empty() {
            return Ok(output);
        }
        let mut prefix = String::new();
        let mut labels = Vec::new();
        let mut ends = Vec::new();
        for word in output.text.split_whitespace() {
            let ids = self.alphabet.encode(word);
            if ids.is_empty() {
                if let Some(last) = output.tokens.last_mut() {
                    last.push(' ');
                    last.push_str(word)
                } else {
                    prefix.push_str(word);
                    prefix.push(' ');
                }
                continue;
            }
            labels.extend(ids);
            ends.push(labels.len() as i32);
            prefix.push_str(word);
            output.tokens.push(std::mem::take(&mut prefix));
        }
        if ends.is_empty() || labels.len() > 752 {
            return Err("impossible alignment".into());
        }
        let mut out = vec![0i32; 2 * ends.len()];
        // SAFETY: native decode verified both tensor dimensions. The final end
        // equals labels.len(), and each word gets exactly two output slots.
        if unsafe {
            align_words(
                scores,
                edges,
                frames,
                labels.as_ptr(),
                ends.as_ptr(),
                ends.len() as i32,
                out.as_mut_ptr(),
            )
        } < 0
        {
            return Err("Cohere alignment failed".into());
        }
        for span in out.chunks_exact(2) {
            let start = span[0] * 160;
            let end = (span[1] * 160).min(samples.len() as i32);
            output.timestamps.push(start as f32 / 16000.);
            output.durations.push((end - start) as f32 / 16000.);
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joined_utf8() {
        let chunks: [&[u8]; 2] = [&[0xed, 0x95], &[0x9c]];
        assert_eq!(transcript(&chunks.concat()).unwrap(), "한");
        assert!(transcript(chunks[0]).is_err());
    }

    #[test]
    #[ignore = "requires exported alignment fixtures"]
    fn label_parity() {
        let t: Tokenizer = serde_json::from_slice(
            &std::fs::read(std::env::var("ALIGNMENT_JSON").unwrap()).unwrap(),
        )
        .unwrap();
        let a = Alphabet::new(t.model).unwrap();
        let words: HashMap<String, Vec<i32>> = serde_json::from_slice(
            &std::fs::read(std::env::var("ALIGNMENT_CASES").unwrap()).unwrap(),
        )
        .unwrap();
        assert!(!words.is_empty());
        for (word, expected) in words {
            assert_eq!(a.encode(&word), expected, "{word}")
        }
    }
}
