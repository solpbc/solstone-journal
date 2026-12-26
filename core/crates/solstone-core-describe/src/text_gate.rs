// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The text gate keeps a frame the image hash calls unchanged when its text has changed.
//!
//! The hash reads a 9x8 thumbnail, so a new chat message, a new inbox row or a scrolled
//! column of same-styled text rarely crosses its threshold. On a frame the winnow drops
//! as below threshold, at least [`MIN_SECONDS`] after the last kept frame and the last
//! check, and only when pixels moved since then, the gate reads the frame with the
//! screen-text helper and compares its lines with the last kept frame's. Enough new
//! lines or words keep the frame.
//!
//! The text exists only for that comparison. Nothing the gate reads is written
//! anywhere; a kept frame reaches the screen-text record through the normal path.

use std::collections::HashSet;

use solstone_core_format::unspaced::{ScriptClass, script_class};
use unicode_general_category::{GeneralCategory, get_general_category};
use unicode_normalization::UnicodeNormalization;

use crate::WinnowVerdict;
use crate::decode::{RgbFrame, encode_png};
use crate::screen_ocr::{OcrWorker, OcrWorkerFactory, RawOccurrence};

/// Seconds after the last kept frame, and between checks, before the gate reads a frame.
const MIN_SECONDS: f64 = 5.0;
/// A frame with this many new lines is kept. Three catches a short message or reply that
/// stays on an otherwise unchanged screen, which four left out; two would cost more describe
/// calls than they recover.
const MIN_NEW_LINES: usize = 3;
/// A frame with this many words on new lines is kept.
const MIN_NEW_WORDS: usize = 10;
/// Reads per video. Static screens cost nothing; this bounds a screen that never settles.
const MAX_CHECKS: usize = 20;
/// Motion is judged on a thumbnail this many times smaller in each dimension.
const MOTION_SCALE: usize = 8;
/// A thumbnail pixel moved when its brightness changed by more than this.
const MOTION_LEVEL: u8 = 12;
/// The frame moved when more than this fraction of its thumbnail pixels moved.
const MOTION_FRACTION: f64 = 0.0005;
/// Lines below this recognition confidence are not compared.
const MIN_CONFIDENCE: f32 = 0.85;
/// Two lines whose character similarity reaches this percentage are the same line.
const SAME_LINE_RATIO: f64 = 88.0;

/// Decides, frame by frame, whether a frame the hash dropped should be kept.
pub(crate) struct TextGate<'a> {
    factory: &'a mut dyn OcrWorkerFactory,
    reader: Reader,
    motion: Motion,
    moved: bool,
    anchor: Option<Anchor>,
    last_check: Option<f64>,
    checks: usize,
}

enum Reader {
    NotStarted,
    Ready(Box<dyn OcrWorker>),
    Off,
}

struct Anchor {
    timestamp: f64,
    /// The kept frame's pixels until a check first needs its text.
    pixels: Option<RgbFrame>,
    lines: Option<Lines>,
}

impl<'a> TextGate<'a> {
    pub(crate) fn new(factory: &'a mut dyn OcrWorkerFactory) -> Self {
        Self {
            factory,
            reader: Reader::NotStarted,
            motion: Motion::default(),
            moved: false,
            anchor: None,
            last_check: None,
            checks: 0,
        }
    }

    /// A gate whose anchor is the previous segment's last kept frame of the same screen,
    /// already read: `occurrences` are that frame's stored lines. Nothing is known about
    /// motion since then, so the first frame the hash drops is read and compared.
    pub(crate) fn carried(
        factory: &'a mut dyn OcrWorkerFactory,
        occurrences: &[RawOccurrence],
    ) -> Self {
        let mut gate = Self::new(factory);
        gate.anchor = Some(Anchor {
            timestamp: f64::NEG_INFINITY,
            pixels: None,
            lines: Some(Lines::from_occurrences(occurrences)),
        });
        gate.moved = true;
        gate
    }

    /// Sees every decoded frame with its hash verdict. `true` keeps a below-threshold frame.
    pub(crate) fn frame(
        &mut self,
        timestamp: f64,
        frame: &RgbFrame,
        verdict: WinnowVerdict,
    ) -> bool {
        let moved = self.motion.moved(frame);
        match verdict {
            WinnowVerdict::Kept | WinnowVerdict::SceneCut | WinnowVerdict::TextChanged => {
                self.anchor = Some(Anchor {
                    timestamp,
                    pixels: Some(frame.clone()),
                    lines: None,
                });
                self.moved = false;
                return false;
            }
            WinnowVerdict::StrideDropped => {
                self.moved |= moved;
                return false;
            }
            WinnowVerdict::BelowThreshold => self.moved |= moved,
        }
        let Some(anchor_timestamp) = self.anchor.as_ref().map(|anchor| anchor.timestamp) else {
            return false;
        };
        if timestamp - anchor_timestamp < MIN_SECONDS
            || self
                .last_check
                .is_some_and(|last| timestamp - last < MIN_SECONDS)
            || !self.moved
            || self.checks >= MAX_CHECKS
            || matches!(self.reader, Reader::Off)
        {
            return false;
        }
        self.last_check = Some(timestamp);
        self.moved = false;
        self.checks += 1;
        let Some(current) = self.read(frame) else {
            return false;
        };
        let Some(anchor) = self.anchor_lines() else {
            return false;
        };
        if !anchor.has_new_text(&current) {
            return false;
        }
        self.anchor = Some(Anchor {
            timestamp,
            pixels: None,
            lines: Some(current),
        });
        true
    }

    fn anchor_lines(&mut self) -> Option<&Lines> {
        let pixels = self.anchor.as_mut()?.pixels.take();
        if let Some(pixels) = pixels {
            let lines = self.read(&pixels)?;
            self.anchor.as_mut()?.lines = Some(lines);
        }
        self.anchor.as_ref()?.lines.as_ref()
    }

    /// Any failure turns the gate off for the rest of the video; what it kept stays kept.
    fn read(&mut self, frame: &RgbFrame) -> Option<Lines> {
        if matches!(self.reader, Reader::NotStarted) {
            self.reader = match self.factory.create() {
                Ok(Some(worker)) => Reader::Ready(worker),
                Ok(None) | Err(_) => Reader::Off,
            };
        }
        let Reader::Ready(worker) = &mut self.reader else {
            return None;
        };
        let lines = encode_png(frame)
            .and_then(|png| worker.recognize(&png).ok())
            .map(|occurrences| Lines::from_occurrences(&occurrences));
        if lines.is_none() {
            self.reader = Reader::Off;
        }
        lines
    }
}

/// Brightness thumbnails of consecutive frames, compared pixel by pixel.
#[derive(Default)]
struct Motion {
    previous: Option<(usize, usize, Vec<u8>)>,
}

impl Motion {
    fn moved(&mut self, frame: &RgbFrame) -> bool {
        let current = thumbnail(frame);
        let moved = match &self.previous {
            _ if current.2.is_empty() => false,
            Some((width, height, previous)) if (*width, *height) == (current.0, current.1) => {
                let changed = previous
                    .iter()
                    .zip(&current.2)
                    .filter(|(before, after)| before.abs_diff(**after) > MOTION_LEVEL)
                    .count();
                changed as f64 > MOTION_FRACTION * previous.len() as f64
            }
            // A new frame size is a new screen.
            Some(_) => true,
            None => false,
        };
        self.previous = Some(current);
        moved
    }
}

fn thumbnail(frame: &RgbFrame) -> (usize, usize, Vec<u8>) {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let (small_width, small_height) = (width / MOTION_SCALE, height / MOTION_SCALE);
    if small_width == 0 || small_height == 0 {
        return (0, 0, Vec::new());
    }
    let mut sums = vec![0_u32; small_width * small_height];
    for (y, row) in frame
        .pixels
        .chunks_exact(width * 3)
        .take(small_height * MOTION_SCALE)
        .enumerate()
    {
        let sums = &mut sums[(y / MOTION_SCALE) * small_width..][..small_width];
        for (x, rgb) in row
            .chunks_exact(3)
            .take(small_width * MOTION_SCALE)
            .enumerate()
        {
            sums[x / MOTION_SCALE] += luma(rgb);
        }
    }
    let cell = (MOTION_SCALE * MOTION_SCALE) as u32;
    let pixels = sums.into_iter().map(|sum| (sum / cell) as u8).collect();
    (small_width, small_height, pixels)
}

fn luma(rgb: &[u8]) -> u32 {
    (u32::from(rgb[0]) * 19_595 + u32::from(rgb[1]) * 38_470 + u32::from(rgb[2]) * 7_471 + 0x8000)
        >> 16
}

/// The lines of one frame worth comparing.
#[derive(Debug)]
struct Lines {
    lines: Vec<String>,
}

impl Lines {
    fn from_occurrences(occurrences: &[RawOccurrence]) -> Self {
        Self {
            lines: occurrences
                .iter()
                .filter(|occurrence| occurrence.confidence.unwrap_or(0.0) >= MIN_CONFIDENCE)
                .filter_map(|occurrence| comparable(&occurrence.text))
                .collect(),
        }
    }

    /// Whether `current` holds enough lines this frame does not.
    fn has_new_text(&self, current: &Lines) -> bool {
        let known = self
            .lines
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        let known_chars = self
            .lines
            .iter()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let (mut lines, mut words) = (0, 0);
        for line in &current.lines {
            if known.contains(line.as_str()) {
                continue;
            }
            let chars = line.chars().collect::<Vec<_>>();
            let seen = self
                .lines
                .iter()
                .zip(&known_chars)
                .any(|(other, other_chars)| {
                    other.contains(line.as_str())
                        || line.contains(other.as_str())
                        || same_line(&chars, other_chars)
                });
            if !seen {
                lines += 1;
                words += word_units(line);
            }
        }
        lines >= MIN_NEW_LINES || words >= MIN_NEW_WORDS
    }
}

/// True for every Unicode combining mark (`Mn`, `Mc`, `Me`), including marks with
/// canonical combining class 0 such as Thai `U+0E47`, `U+0E4C`, `U+0E4E` and
/// Indic/Myanmar vowel signs.
pub(crate) fn is_combining_mark(c: char) -> bool {
    matches!(
        get_general_category(c),
        GeneralCategory::NonspacingMark
            | GeneralCategory::SpacingMark
            | GeneralCategory::EnclosingMark
    )
}

/// True for precomposed Korean Hangul syllables (`U+AC00..=U+D7A3`).
///
/// `comparable()` applies NFC before calling `line_metrics()`, so NFD Hangul Jamo
/// composes into this range while compatibility Jamo (e.g. `ㅋㅋㅋ`) stays outside it.
fn is_hangul_syllable(c: char) -> bool {
    matches!(c, '\u{AC00}'..='\u{D7A3}')
}

/// Effective `(word_units, equivalent_length)` for a normalized `comparable` line.
///
/// Computed in integer arithmetic over non-combining base characters plus single
/// spaces between tokens, using floor division:
/// - Spaced Latin/Cyrillic/Indic tokens: 1 word per token (`20/20`), `1.0x` base chars (`10/10`)
/// - Korean Hangul eojeols (`U+AC00..=U+D7A3`): `1.4` words per Hangul-bearing eojeol
///   (`28/20`), scaling at `0.3` words/syllable (`6/20`) for fused runs of 5+ syllables,
///   and `2.0x` length (`20/10`) per syllable
/// - CJK/Kana unspaced runs: 1 word per 2 chars (`10/20`), `2.0x` length (`20/10`)
/// - Thai/Lao unspaced runs: 1 word per 4 base chars (`5/20`), `1.2x` length (`12/10`)
/// - Myanmar/Khmer unspaced runs: 1 word per 2.5 base chars (`8/20`), `2.0x` length (`20/10`)
///
/// Pure English and NFC spaced Latin evaluate to the exact token and char counts.
fn line_metrics(line: &str) -> (usize, usize) {
    if line.is_empty() {
        return (0, 0);
    }
    let mut words_twentieths = 0_usize;
    let mut len_tenths = 0_usize;
    let mut tokens = 0_usize;
    for token in line.split(' ') {
        if token.is_empty() {
            continue;
        }
        tokens += 1;
        let (mut spaced, mut hangul, mut cjk, mut thai, mut myanmar) =
            (0_usize, 0_usize, 0_usize, 0_usize, 0_usize);
        for c in token.chars() {
            if is_combining_mark(c) {
                continue;
            }
            if is_hangul_syllable(c) {
                hangul += 1;
            } else {
                match script_class(c) {
                    ScriptClass::Spaced => spaced += 1,
                    ScriptClass::Cjk => cjk += 1,
                    ScriptClass::ThaiLao => thai += 1,
                    ScriptClass::MyanmarKhmer => myanmar += 1,
                }
            }
        }
        let spaced_or_hangul = if hangul > 0 {
            (hangul * 6).max(28)
        } else if spaced > 0 {
            20
        } else {
            0
        };
        words_twentieths += spaced_or_hangul + cjk * 10 + thai * 5 + myanmar * 8;
        len_tenths += spaced * 10 + hangul * 20 + cjk * 20 + thai * 12 + myanmar * 20;
    }
    len_tenths += tokens.saturating_sub(1) * 10;
    (words_twentieths / 20, len_tenths / 10)
}

fn word_units(line: &str) -> usize {
    line_metrics(line).0
}

/// Lowercased NFC words without punctuation (retaining all Unicode combining marks
/// attached to their base word characters), kept when long enough to mean something
/// and not a clock.
fn comparable(text: &str) -> Option<String> {
    let normalized: String = text.nfc().flat_map(char::to_lowercase).nfc().collect();
    let mut line = String::with_capacity(normalized.len());
    let mut in_word = false;
    let mut pending_space = false;
    for c in normalized.chars() {
        if is_combining_mark(c) {
            if in_word {
                line.push(c);
            }
        } else if c.is_alphanumeric() || c == '_' {
            if pending_space {
                line.push(' ');
                pending_space = false;
            }
            line.push(c);
            in_word = true;
        } else if in_word {
            in_word = false;
            pending_space = true;
        }
    }
    let (words, length) = line_metrics(&line);
    let long_enough = (words >= 3 && length >= 10) || length >= 14;
    (long_enough && !is_clock(&line)).then_some(line)
}

/// `12 45`, `12 45 30`, `12 45 pm`, `12 45pm`, localized meridiem/time-unit
/// clocks (`上午10 45 30`, `午前10 45 30`, `오전 10 45 30`, `10 45 30 น`,
/// `၁၀ ၄၅ ၃၀ နံနက်`), or a bare number (ASCII or Unicode decimal digits).
fn is_clock(line: &str) -> bool {
    const PREFIX_MARKERS: &[&str] = &[
        "上午",
        "下午",
        "午前",
        "午後",
        "오전",
        "오후",
        "နံနက်",
        "ညနေ",
        "पूर्वाह्न",
        "अपराह्न",
    ];
    const SUFFIX_MARKERS: &[&str] = &[
        "am",
        "pm",
        "오전",
        "오후",
        "น",
        "နံနက်",
        "ညနေ",
        "पूर्वाह्न",
        "अपराह्न",
    ];
    let digits = |part: &str, sizes: &[usize]| {
        let mut count = 0_usize;
        for c in part.chars() {
            if get_general_category(c) != GeneralCategory::DecimalNumber {
                return false;
            }
            count += 1;
        }
        sizes.contains(&count)
    };
    let base = PREFIX_MARKERS
        .iter()
        .find_map(|prefix| {
            line.strip_prefix(prefix)
                .map(|rest| rest.trim_start_matches(' '))
        })
        .or_else(|| {
            SUFFIX_MARKERS.iter().find_map(|suffix| {
                line.strip_suffix(suffix)
                    .map(|rest| rest.trim_end_matches(' '))
            })
        })
        .unwrap_or(line);
    let parts = base.split(' ').collect::<Vec<_>>();
    match parts.as_slice() {
        [number] => {
            let count = number.chars().count();
            base.len() == line.len() && count > 0 && digits(number, &[count])
        }
        [hour, minute] => digits(hour, &[1, 2]) && digits(minute, &[2]),
        [hour, minute, second] => {
            digits(hour, &[1, 2]) && digits(minute, &[2]) && digits(second, &[2])
        }
        _ => false,
    }
}

/// Character similarity, `2 * LCS / (len a + len b)`, at or above [`SAME_LINE_RATIO`].
fn same_line(a: &[char], b: &[char]) -> bool {
    let total = (a.len() + b.len()) as f64;
    if total == 0.0 || 200.0 * a.len().min(b.len()) as f64 / total < SAME_LINE_RATIO {
        return false;
    }
    200.0 * common_subsequence(a, b) as f64 / total >= SAME_LINE_RATIO
}

fn common_subsequence(a: &[char], b: &[char]) -> usize {
    let mut previous = vec![0_usize; b.len() + 1];
    let mut current = vec![0_usize; b.len() + 1];
    for left in a {
        for (index, right) in b.iter().enumerate() {
            current[index + 1] = if left == right {
                previous[index] + 1
            } else {
                previous[index + 1].max(current[index])
            };
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;

    use super::{Lines, MAX_CHECKS, TextGate, comparable, is_clock};
    use crate::WinnowVerdict::{BelowThreshold, Kept};
    use crate::decode::RgbFrame;
    use crate::screen_ocr::{OcrFailure, OcrWorker, OcrWorkerFactory, RawOccurrence};

    /// Answers each read with the next page of lines, and counts reads.
    #[derive(Clone, Default)]
    struct Pages(Rc<RefCell<PageState>>);

    #[derive(Default)]
    struct PageState {
        pages: VecDeque<Vec<&'static str>>,
        reads: usize,
    }

    impl Pages {
        fn new(pages: &[&[&'static str]]) -> Self {
            Self(Rc::new(RefCell::new(PageState {
                pages: pages.iter().map(|page| page.to_vec()).collect(),
                reads: 0,
            })))
        }

        fn reads(&self) -> usize {
            self.0.borrow().reads
        }
    }

    impl OcrWorker for Pages {
        fn recognize(&mut self, _png: &[u8]) -> Result<Vec<RawOccurrence>, OcrFailure> {
            let mut state = self.0.borrow_mut();
            state.reads += 1;
            let page = state.pages.pop_front().ok_or(OcrFailure::Runtime)?;
            Ok(page
                .into_iter()
                .enumerate()
                .map(|(order, text)| RawOccurrence {
                    line_order: order as u32,
                    text: text.to_owned(),
                    confidence: Some(0.99),
                    geometry: Vec::new(),
                    recurrence: 0,
                })
                .collect())
        }
    }

    impl OcrWorkerFactory for Pages {
        fn recipe_id(&mut self) -> String {
            "pages".to_owned()
        }

        fn create(&mut self) -> Result<Option<Box<dyn OcrWorker>>, OcrFailure> {
            Ok(Some(Box::new(self.clone())))
        }
    }

    fn screen(shade: u8) -> RgbFrame {
        RgbFrame::new(64, 64, vec![shade; 64 * 64 * 3]).expect("frame")
    }

    const INBOX: [&str; 3] = [
        "Weekly planning notes from the design review",
        "Your build is ready to test on your devices",
        "Receipt for your order of paper towels",
    ];
    const NEW_ROWS: [&str; 4] = [
        "Can you look at the draft before Friday",
        "The meeting moved to the small conference room",
        "Reminder: library books are due on Tuesday",
        "Thanks again for dinner last night, it was lovely",
    ];

    #[test]
    fn new_rows_under_the_hash_threshold_keep_a_frame_and_a_still_screen_reads_nothing() {
        let next: Vec<&str> = INBOX.iter().chain(&NEW_ROWS).copied().collect();
        let mut pages = Pages::new(&[&next, &INBOX]);
        let reads = pages.clone();
        let mut gate = TextGate::new(&mut pages);
        assert!(!gate.frame(0.0, &screen(10), Kept));
        // A still screen is never read, however long it stays.
        for second in 1..600 {
            assert!(!gate.frame(f64::from(second), &screen(10), BelowThreshold));
        }
        assert_eq!(reads.reads(), 0);
        // Something moved; the next eligible frame is read and compared with the kept one.
        assert!(gate.frame(600.0, &screen(200), BelowThreshold));
        assert_eq!(reads.reads(), 2);
    }

    #[test]
    fn the_same_lines_split_or_misread_are_not_new() {
        let anchor = Lines {
            lines: [
                "the quarterly report is attached for your review today",
                "please send the signed copy back",
            ]
            .map(|line| comparable(line).expect("comparable"))
            .to_vec(),
        };
        let current = Lines {
            lines: [
                "the quarterly report is attached",
                "for your review today",
                "please send the signed c0py back",
                "the quarterly report is attached for your review today",
            ]
            .iter()
            .filter_map(|line| comparable(line))
            .collect(),
        };
        assert!(!anchor.has_new_text(&current));
        let fresh = Lines {
            lines: NEW_ROWS
                .iter()
                .filter_map(|line| comparable(line))
                .collect(),
        };
        assert!(anchor.has_new_text(&fresh));
    }

    #[test]
    fn a_short_new_message_is_new_text_and_a_line_or_two_of_chrome_is_not() {
        let lines = |rows: &[&str]| Lines {
            lines: rows.iter().filter_map(|line| comparable(line)).collect(),
        };
        let anchor = lines(&INBOX);
        // A three-line reply, or one line of ten words, is a message worth describing.
        let reply: Vec<&str> = INBOX.iter().chain(&NEW_ROWS[..3]).copied().collect();
        assert!(anchor.has_new_text(&lines(&reply)));
        let one_line: Vec<&str> = INBOX
            .iter()
            .copied()
            .chain(["Running about ten minutes late, start the call without me"])
            .collect();
        assert!(anchor.has_new_text(&lines(&one_line)));
        // Two short new labels are not.
        let chrome: Vec<&str> = INBOX
            .iter()
            .copied()
            .chain(["Updated just now", "Syncing your files"])
            .collect();
        assert!(!anchor.has_new_text(&lines(&chrome)));
    }

    #[test]
    fn checks_stop_at_the_cap_on_a_screen_that_never_settles() {
        let pages = vec![&INBOX[..]; 2 * MAX_CHECKS];
        let mut pages = Pages::new(&pages);
        let reads = pages.clone();
        let mut gate = TextGate::new(&mut pages);
        assert!(!gate.frame(0.0, &screen(0), Kept));
        for second in 1..3_600 {
            let shade = if second % 2 == 0 { 0 } else { 255 };
            assert!(!gate.frame(f64::from(second), &screen(shade), BelowThreshold));
        }
        // One read of the kept frame, then one per check.
        assert_eq!(reads.reads(), MAX_CHECKS + 1);
    }

    #[test]
    fn clocks_and_short_fragments_are_not_compared() {
        for clock in ["10 45", "9 05 pm", "10 45 30", "10 45am", "2026"] {
            assert!(is_clock(clock), "{clock}");
        }
        assert!(!is_clock("10 45 meeting with the team"));
        assert_eq!(comparable("10:45 PM"), None);
        assert_eq!(comparable("File  Edit"), None);
        assert_eq!(
            comparable("Re: The Plan, v2!").as_deref(),
            Some("re the plan v2")
        );
    }
    #[test]
    fn a_carried_anchor_keeps_a_first_frame_with_new_text_and_drops_the_same_text() {
        let carried = INBOX.map(|text| RawOccurrence {
            line_order: 0,
            text: text.to_owned(),
            confidence: Some(0.99),
            geometry: Vec::new(),
            recurrence: 0,
        });
        let next: Vec<&str> = INBOX.iter().chain(&NEW_ROWS).copied().collect();
        let mut pages = Pages::new(&[&next, &INBOX]);
        let reads = pages.clone();
        {
            // The first frame of the video is read at once and holds four new rows.
            let mut gate = TextGate::carried(&mut pages, &carried);
            assert!(gate.frame(0.0, &screen(10), BelowThreshold));
            assert_eq!(reads.reads(), 1);
        }
        let mut gate = TextGate::carried(&mut pages, &carried);
        assert!(!gate.frame(0.0, &screen(10), BelowThreshold));
        // Nothing moved after that read, so a still screen is not read again.
        for second in 1..600 {
            assert!(!gate.frame(f64::from(second), &screen(10), BelowThreshold));
        }
        assert_eq!(reads.reads(), 2);
    }

    #[test]
    fn combining_marks_stay_attached_across_indic_thai_and_myanmar_scripts() {
        // Thai CCC == 0 Mn marks: U+0E47 (MAITAIKHU in เป็น / ก็), U+0E4C (THANTHAKHAT
        // in การ์ตูน / เวอร์ชัน), U+0E4E (YAMAKKAN), alongside tone marks U+0E48..=U+0E4B.
        let thai = "เอกสารนี้เป็นเวอร์ชันล่าสุดสำหรับการ์ตูนก็ใช้ได้๎";
        let norm_th = comparable(thai).expect("thai line with CCC==0 marks");
        assert_eq!(norm_th, thai);
        assert!(!norm_th.contains(' '), "Thai marks must not split words");
        assert!(norm_th.contains('\u{0E47}'));
        assert!(norm_th.contains('\u{0E4C}'));
        assert!(norm_th.contains('\u{0E4E}'));

        // Devanagari (hi): virama (U+094D), nukta (U+093C), Mn/Mc vowel matras.
        let hindi = "कृपया शुक्रवार से पहले फ़ाइल और मसौदा देख लें।";
        let norm_hi = comparable(hindi).expect("hindi line");
        assert_eq!(norm_hi.split(' ').count(), 9, "got: {norm_hi:?}");
        assert!(norm_hi.contains("शुक्रवार"));
        assert!(norm_hi.contains("मसौदा"));

        // Telugu (te): virama (U+0C4D), vowel signs, anusvara (U+0C02).
        let telugu = "దయచేసి శుక్రవారం లోపు డ్రాఫ్ట్ చూడగలరా?";
        let norm_te = comparable(telugu).expect("telugu line");
        assert_eq!(norm_te.split(' ').count(), 5, "got: {norm_te:?}");
        assert!(norm_te.contains("డ్రాఫ్ట్"));

        // Myanmar (my): virama (U+1039 in ပစ္စည်း), asat (U+103A), medial consonants, vowel signs.
        let myanmar = "သောကြာနေ့မတိုင်ခင်ပစ္စည်းမူကြမ်းကိုကြည့်ပေးနိုင်မလား။";
        let norm_my = comparable(myanmar).expect("myanmar line");
        assert_eq!(norm_my, "သောကြာနေ့မတိုင်ခင်ပစ္စည်းမူကြမ်းကိုကြည့်ပေးနိုင်မလား");
        assert!(
            norm_my.contains('\u{1039}'),
            "Myanmar virama U+1039 must be preserved: {norm_my:?}"
        );
        assert!(!norm_my.contains(' '), "Myanmar marks must not split words");

        // Standalone combining marks without a base character (including
        // Other_Alphabetic matras such as U+093E/U+0C3E/U+0E31/U+102C where
        // char::is_alphanumeric() is true) are never emitted and never inflate length.
        assert_eq!(
            comparable(
                "\u{0E47}\u{0E4C}\u{0E4E}\u{094D}\u{0C4D}\u{103A}\u{093E}\u{0C3E}\u{0E31}\u{102C}"
            ),
            None
        );
        assert_eq!(
            comparable("Review \u{093E} the \u{0C3E} design \u{0E31} notes \u{102C}"),
            Some("review the design notes".to_owned())
        );
        assert_eq!(
            comparable("\u{093E}\u{094D}Review the design notes"),
            Some("review the design notes".to_owned())
        );
        assert_eq!(
            comparable(
                "a \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} \u{093E} b"
            ),
            None
        );

        // NFD and NFC accented European Latin normalize to the same comparable line.
        assert_eq!(
            comparable("Review the cafe\u{0301} design notes"),
            comparable("Review the café design notes")
        );
    }

    #[test]
    fn unspaced_scripts_promote_meaningful_scrolls_and_reject_noise_and_clocks() {
        let lines = |rows: &[&str]| Lines {
            lines: rows.iter().filter_map(|line| comparable(line)).collect(),
        };

        // Toolbar icons, short 2-item menus, and localized seconds-bearing clocks are rejected.
        for noise in [
            "文件",
            "收件箱",
            "文件 编辑",
            "刚刚更新",
            "ไฟล์",
            "ไฟล์ แก้ไข",
            "กล่องขาเข้า",
            "ဖိုင်",
            "ဖိုင် တည်းဖြတ်",
            "ဝင်စာပုံး",
            "फ़ाइल संपादित",
            "फ़ाइलें संपादित",
            "ఫైల్ సవరించు",
            "ఫైల్ సెట్టింగ్లు",
            "12:45:30 PM",
            "上午10:45:30",
            "10:45:30 น.",
            "၁၀:၄၅:၃၀ နံနက်",
            "१२३४५६७८९०१२३४",
        ] {
            assert_eq!(
                comparable(noise),
                None,
                "should reject noise/clock: {noise}"
            );
        }

        // Simplified Chinese (zh-Hans): 3 short messages (9-12 Han chars) AND 1 longer line promote;
        // 2 short chrome lines and static anchor lines do not.
        let zh_anchor = lines(&[
            "本周设计评审会议纪要整理",
            "版本构建已经准备好在设备上测试",
            "订单收据已发送至你的邮箱",
        ]);
        let zh_three_rows = lines(&[
            "本周设计评审会议纪要整理",
            "周五前能帮我看一下草稿吗",
            "会议改到小会议室了",
            "提醒：图书馆的书周二到期",
        ]);
        assert!(zh_anchor.has_new_text(&zh_three_rows));
        let zh_one_line = lines(&[
            "本周设计评审会议纪要整理",
            "我大概晚到十分钟，你们可以先开始开会不用等我",
        ]);
        assert!(zh_anchor.has_new_text(&zh_one_line));
        let zh_chrome = lines(&[
            "本周设计评审会议纪要整理",
            "刚刚更新完成",
            "正在同步你的文件",
        ]);
        assert!(!zh_anchor.has_new_text(&zh_chrome));
        assert!(!zh_anchor.has_new_text(&zh_anchor));

        // Thai (th): 3 short lines AND 1 longer line promote; 2 short chrome lines do not.
        let th_anchor = lines(&[
            "บันทึกการวางแผนประจำสัปดาห์จากการรีวิวดีไซน์",
            "บิลด์ของคุณพร้อมทดสอบบนอุปกรณ์แล้ว",
        ]);
        let th_three_rows = lines(&[
            "ช่วยดูร่างก่อนวันศุกร์ได้ไหม",
            "การประชุมย้ายไปห้องเล็กแล้ว",
            "เป็นยังไงบ้างครับวันนี้",
        ]);
        assert!(th_anchor.has_new_text(&th_three_rows));
        let th_one_line = lines(&[
            "บันทึกการวางแผนประจำสัปดาห์จากการรีวิวดีไซน์",
            "เดี๋ยวสายสักสิบนาที เริ่มประชุมไปก่อนได้เลยนะไม่ต้องรอ",
        ]);
        assert!(th_anchor.has_new_text(&th_one_line));
        let th_chrome = lines(&[
            "บันทึกการวางแผนประจำสัปดาห์จากการรีวิวดีไซน์",
            "อัปเดตเมื่อสักครู่",
            "กำลังซิงค์ไฟล์ของคุณ",
        ]);
        assert!(!th_anchor.has_new_text(&th_chrome));

        // Burmese (my): 3 short lines AND 1 longer line promote; 2 short chrome lines do not.
        let my_anchor = lines(&[
            "ဒီဇိုင်းသုံးသပ်ချက်မှအပတ်စဉ်စီမံကိန်းမှတ်စုများ",
            "သင့်စက်ပစ္စည်းများပေါ်တွင်စမ်းသပ်ရန်တည်ဆောက်မှုအဆင်သင့်ဖြစ်ပြီ",
        ]);
        let my_three_rows = lines(&[
            "သောကြာနေ့မတိုင်ခင်မူကြမ်းကိုကြည့်ပေးနိုင်မလား",
            "အစည်းအဝေးကိုအခန်းငယ်သို့ရွှေ့လိုက်ပြီ",
            "ဒီနေ့အစီအစဉ်ဘယ်လိုရှိလဲ",
        ]);
        assert!(my_anchor.has_new_text(&my_three_rows));
        let my_one_line = lines(&[
            "ဒီဇိုင်းသုံးသပ်ချက်မှအပတ်စဉ်စီမံကိန်းမှတ်စုများ",
            "ဆယ်မိနစ်လောက်နောက်ကျမယ် ကျွန်တော့်ကိုမစောင့်ဘဲအစည်းအဝေးစလိုက်ပါ",
        ]);
        assert!(my_anchor.has_new_text(&my_one_line));
        let my_chrome = lines(&[
            "ဒီဇိုင်းသုံးသပ်ချက်မှအပတ်စဉ်စီမံကိန်းမှတ်စုများ",
            "ခုလေးတင်အပ်ဒိတ်လုပ်ပြီး",
            "သင့်ဖိုင်များကိုစင့်ခ်လုပ်နေသည်",
        ]);
        assert!(!my_anchor.has_new_text(&my_chrome));

        // Spaced Hindi (hi) & Telugu (te): 1 long line promotes; 2 short chrome lines do not.
        let hi_anchor = lines(&["डिज़ाइन समीक्षा से साप्ताहिक योजना नोट्स"]);
        let hi_one_line = lines(&[
            "डिज़ाइन समीक्षा से साप्ताहिक योजना नोट्स",
            "मैं लगभग दस मिनट देरी से आऊंगा, मेरे बिना कॉल शुरू कर दें",
        ]);
        assert!(hi_anchor.has_new_text(&hi_one_line));
        let hi_chrome = lines(&[
            "डिज़ाइन समीक्षा से साप्ताहिक योजना नोट्स",
            "अभी अपडेट किया गया",
            "फ़ाइलें सिंक हो रही हैं",
        ]);
        assert!(!hi_anchor.has_new_text(&hi_chrome));

        let te_anchor = lines(&["డిజైన్ సమీక్ష నుండి వారపు ప్రణాళిక గమనికలు"]);
        let te_one_line = lines(&[
            "డిజైన్ సమీక్ష నుండి వారపు ప్రణాళిక గమనికలు",
            "నేను దాదాపు పది నిమిషాలు ఆలస్యంగా వస్తాను, నన్ను వేచి ఉండకుండా కాల్ ప్రారంభించండి",
        ]);
        assert!(te_anchor.has_new_text(&te_one_line));
        let te_chrome = lines(&[
            "డిజైన్ సమీక్ష నుండి వారపు ప్రణాళిక గమనికలు",
            "ఇప్పుడే అప్డేట్ చేయబడింది",
            "మీ ఫైళ్లను సింక్ చేస్తోంది",
        ]);
        assert!(!te_anchor.has_new_text(&te_chrome));
    }

    #[test]
    fn text_gate_promotes_scrolled_unspaced_chinese_frame_below_hash_threshold() {
        let anchor_page = &["本周设计评审会议纪要整理", "版本构建已经准备好在设备上测试"];
        let scrolled_page = &[
            "本周设计评审会议纪要整理",
            "周五前能帮我看一下草稿吗",
            "会议改到小会议室了",
            "提醒：图书馆的书周二到期",
        ];
        let mut pages = Pages::new(&[scrolled_page, anchor_page]);
        let mut gate = TextGate::new(&mut pages);
        assert!(!gate.frame(0.0, &screen(10), Kept));
        assert!(gate.frame(10.0, &screen(200), BelowThreshold));
    }

    #[test]
    fn korean_short_messages_promote_and_noise_and_chrome_do_not() {
        use unicode_normalization::UnicodeNormalization;

        let lines = |rows: &[&str]| Lines {
            lines: rows.iter().filter_map(|line| comparable(line)).collect(),
        };

        let nfd_message: String = "회의실 바꿨어요".nfd().collect();
        for message in [
            "회의실 바꿨어요",
            "초안 좀 봐주세요",
            "지금 출발할게요",
            nfd_message.as_str(),
            "회의실바꿨어요",
            "Slack에서 확인해줘",
        ] {
            assert!(
                comparable(message).is_some(),
                "short Korean message should be comparable: {message}"
            );
        }

        for noise in [
            "파일",
            "편집",
            "설정",
            "받은편지함",
            "파일 편집",
            "파일 설정",
            "새 메시지",
            "v2 설정",
            "항목 선택됨",
            "업데이트 완료",
            "ㅋㅋㅋㅋㅋㅋㅋ",
        ] {
            assert_eq!(comparable(noise), None, "should reject noise: {noise}");
        }

        let ko_anchor = lines(&[
            "주간 디자인 리뷰 회의 메모 정리",
            "기기에서 테스트할 빌드가 준비되었습니다",
        ]);
        let ko_three_rows = lines(&[
            "주간 디자인 리뷰 회의 메모 정리",
            "회의실 바꿨어요",
            "초안 좀 봐주세요",
            "지금 출발할게요",
        ]);
        assert!(ko_anchor.has_new_text(&ko_three_rows));

        for one_line in [
            "십분 정도 늦을 것 같아요 먼저 시작해 주세요",
            "10분 정도 늦을 것 같아요 먼저 시작해 주세요",
            "10분 정도 늦을 것 같아요 먼저 시작해주세요",
        ] {
            let current = lines(&["주간 디자인 리뷰 회의 메모 정리", one_line]);
            assert!(
                ko_anchor.has_new_text(&current),
                "1-line Korean message should promote: {one_line}"
            );
        }

        for chrome in [
            ["방금 업데이트됨", "내 파일을 동기화하는 중"],
            ["방금 업데이트되었습니다", "파일을 동기화하고 있습니다"],
        ] {
            let current = lines(&["주간 디자인 리뷰 회의 메모 정리", chrome[0], chrome[1]]);
            assert!(
                !ko_anchor.has_new_text(&current),
                "2-line Korean chrome should not promote: {chrome:?}"
            );
        }
        assert!(!ko_anchor.has_new_text(&ko_anchor));

        let anchor_page = &[
            "주간 디자인 리뷰 회의 메모 정리",
            "기기에서 테스트할 빌드가 준비되었습니다",
        ];
        let scrolled_page = &[
            "주간 디자인 리뷰 회의 메모 정리",
            "회의실 바꿨어요",
            "초안 좀 봐주세요",
            "지금 출발할게요",
        ];
        let mut pages = Pages::new(&[scrolled_page, anchor_page]);
        let mut gate = TextGate::new(&mut pages);
        assert!(!gate.frame(0.0, &screen(10), Kept));
        assert!(gate.frame(10.0, &screen(200), BelowThreshold));
    }

    #[test]
    fn korean_and_japanese_clocks_are_rejected() {
        use unicode_normalization::UnicodeNormalization;

        let nfd_clock: String = "오전 10:45:30".nfd().collect();
        for clock in [
            "오후 10:45",
            "오전10:45:30",
            "오전 10:45:30",
            "10:45:30 오후",
            nfd_clock.as_str(),
            "午前10:45:30",
            "午後 10:45",
        ] {
            assert_eq!(comparable(clock), None, "should reject clock: {clock}");
        }
        for clock in [
            "오전 10 45 30",
            "오후 10 45",
            "오전10 45",
            "10 45 30 오후",
            "午前10 45 30",
            "午後 10 45",
        ] {
            assert!(is_clock(clock), "should recognize clock: {clock}");
        }
        assert!(!is_clock("오전 10 45 팀 회의 시작해요"));
        assert!(!is_clock("午前10 45から会議を始めます"));
        assert!(comparable("오전 10:45 팀 회의 시작해요").is_some());
        assert!(comparable("午前10:45から会議を始めます").is_some());
    }
}
