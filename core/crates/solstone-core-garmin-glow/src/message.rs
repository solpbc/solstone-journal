// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

/// The header's length. The payload follows it.
pub const HEADER: usize = 82;
const MINUTES: i16 = 18 * 60;
/// The start of the year 9999, so that no zone takes a time past it.
const LATEST: i64 = 253_370_764_800_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Voice,
    Note,
    End,
    /// Only asks what the watch may offer.
    Hello,
    /// Asks for a piece of the owner's words.
    Words,
}

/// One message of the Garmin glow format, version 1: a header and one part of one item.
#[derive(Clone, Debug)]
pub struct Message {
    pub kind: Kind,
    pub reply_wanted: bool,
    pub background: bool,
    /// The part, or the piece of the words that is wanted.
    pub part: u16,
    pub parts: u16,
    /// False when the payload was damaged on the way. It still gets an answer.
    pub whole: bool,
    pub item: String,
    pub(crate) session: String,
    pub(crate) window: String,
    pub(crate) continues: bool,
    pub(crate) opened: i64,
    pub(crate) zone: i16,
    pub(crate) at: u32,
    pub(crate) length: u32,
    pub(crate) payload: Vec<u8>,
}

pub(crate) fn uuid(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let cut = |from, to| &hex[from..to];
    format!(
        "{}-{}-{}-{}-{}",
        cut(0, 8),
        cut(8, 12),
        cut(12, 16),
        cut(16, 20),
        cut(20, 32)
    )
}

impl Message {
    /// `None` when it isn't ours to answer.
    pub fn parse(raw: &[u8]) -> Option<Self> {
        if raw.len() < HEADER || raw[..5] != *b"SLG1\x01" {
            return None;
        }
        let kind = match raw[6] {
            1 => Kind::Voice,
            2 => Kind::Note,
            3 => Kind::End,
            4 => Kind::Hello,
            5 => Kind::Words,
            _ => return None,
        };
        let asks = matches!(kind, Kind::Hello | Kind::Words);
        let ids = [&raw[8..24], &raw[24..40], &raw[40..56]];
        if !asks && ids.iter().any(|id| id[6] >> 4 != 4 || id[8] >> 6 != 2) {
            return None;
        }
        let short = |at: usize| u16::from_be_bytes([raw[at], raw[at + 1]]);
        let int = |at: usize| u32::from_be_bytes(raw[at..at + 4].try_into().unwrap());
        let opened = i64::from_be_bytes(raw[56..64].try_into().unwrap());
        let zone = short(64) as i16;
        let (part, parts) = (short(66), short(68));
        if !asks
            && (!(0..LATEST).contains(&opened)
                || !(-MINUTES..=MINUTES).contains(&zone)
                || part >= parts)
        {
            return None;
        }
        let payload = raw[HEADER..].to_vec();
        Some(Self {
            kind,
            reply_wanted: raw[5] & 4 != 0,
            background: raw[5] & 16 != 0,
            continues: raw[5] & 64 != 0,
            part,
            parts,
            whole: payload.len() == usize::from(short(78)) && tag(&payload) == short(80),
            session: uuid(ids[0]),
            window: uuid(ids[1]),
            item: uuid(ids[2]),
            opened,
            zone,
            at: int(70),
            length: int(74),
            payload,
        })
    }
}

/// The watch's own check. It looks at 16 bytes at most.
pub fn tag(bytes: &[u8]) -> u16 {
    let samples = bytes.len().min(16);
    (0..samples).fold(bytes.len() as u16, |tag, k| {
        let at = if samples == 1 {
            0
        } else {
            k * (bytes.len() - 1) / (samples - 1)
        };
        tag.wrapping_mul(33)
            .wrapping_add(u16::from(bytes[at]))
            .wrapping_add(k as u16)
    })
}
