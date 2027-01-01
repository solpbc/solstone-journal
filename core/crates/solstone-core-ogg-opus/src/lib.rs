// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Ogg pages and Opus packet lengths, read without a decoder.

use std::io::{self, Read};

const OPUS_HEAD_BYTES: usize = 19;

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < table.len() {
        let mut value = (index as u32) << 24;
        let mut bit = 0;
        while bit < 8 {
            value = (value << 1)
                ^ if value & 0x8000_0000 != 0 {
                    0x04c1_1db7
                } else {
                    0
                };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

const CRC_TABLE: [u32; 256] = crc_table();

pub fn ogg_crc(data: &[u8]) -> u32 {
    let mut crc = 0u32;
    for &byte in data {
        let index = ((crc >> 24) as u8 ^ byte) as usize;
        crc = (crc << 8) ^ CRC_TABLE[index];
    }
    crc
}

#[derive(Clone, Debug)]
pub struct RawOggPage {
    pub header_type: u8,
    pub granule_pos: i64,
    pub serial: u32,
    pub page_seq: u32,
    pub segments: Vec<u8>,
    pub payload: Vec<u8>,
}

impl RawOggPage {
    /// The page as it is stored, with its checksum worked out again.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(27 + self.segments.len() + self.payload.len());
        out.extend_from_slice(b"OggS\0");
        out.push(self.header_type);
        out.extend_from_slice(&self.granule_pos.to_le_bytes());
        out.extend_from_slice(&self.serial.to_le_bytes());
        out.extend_from_slice(&self.page_seq.to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.push(self.segments.len() as u8);
        out.extend_from_slice(&self.segments);
        out.extend_from_slice(&self.payload);
        let crc = ogg_crc(&out);
        out[22..26].copy_from_slice(&crc.to_le_bytes());
        out
    }

    /// An end mark on a page without sound: no packet, or one empty packet.
    /// `open` says a packet is still unfinished, which a length of zero ends.
    fn is_bare_end(&self, open: bool) -> bool {
        self.header_type & 4 != 0 && (self.segments.is_empty() || (self.segments == [0] && !open))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OggError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("not one whole Ogg stream")]
    Malformed,
}

/// Whether the last page must carry the end-of-stream mark. A recorder that is
/// stopped or killed leaves it off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndMark {
    Required,
    Optional,
}

enum PageError {
    Io(io::Error),
    /// The input ends inside the page.
    Cut,
    Bad,
}

impl From<PageError> for OggError {
    fn from(error: PageError) -> Self {
        match error {
            PageError::Io(error) => Self::Io(error),
            PageError::Cut | PageError::Bad => Self::Malformed,
        }
    }
}

/// The next page, with a good checksum, or `None` at the end of the input.
fn read_page<R: Read>(reader: &mut R) -> Result<Option<RawOggPage>, PageError> {
    let mut header = [0u8; 27];
    let mut have = reader.read(&mut header[..1]).map_err(PageError::Io)?;
    if have == 0 {
        return Ok(None);
    }
    while have < header.len() {
        match reader.read(&mut header[have..]) {
            Ok(0) => break,
            Ok(more) => have += more,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    let magic = have.min(5);
    if header[..magic] != b"OggS\0"[..magic] || header[5] & !7 != 0 {
        return Err(PageError::Bad);
    }
    if have < header.len() {
        return Err(PageError::Cut);
    }
    let mut fill = |buffer: &mut [u8]| reader.read_exact(buffer).map_err(|_| PageError::Cut);
    let mut segments = vec![0u8; usize::from(header[26])];
    fill(&mut segments)?;
    let payload_len: usize = segments.iter().map(|&size| usize::from(size)).sum();
    let mut payload = vec![0u8; payload_len];
    fill(&mut payload)?;
    let page = RawOggPage {
        header_type: header[5],
        granule_pos: i64::from_le_bytes(header[6..14].try_into().unwrap()),
        serial: u32::from_le_bytes(header[14..18].try_into().unwrap()),
        page_seq: u32::from_le_bytes(header[18..22].try_into().unwrap()),
        segments,
        payload,
    };
    if page.to_bytes()[22..26] != header[22..26] {
        return Err(PageError::Bad);
    }
    Ok(Some(page))
}

/// Read one logical stream to its end: every checksum good, no page missing,
/// nothing after the last page.
pub fn read_raw_ogg_pages<R: Read>(
    mut reader: R,
    end: EndMark,
) -> Result<Vec<RawOggPage>, OggError> {
    let mut pages: Vec<RawOggPage> = Vec::new();
    while let Some(page) = read_page(&mut reader)? {
        let in_order = match pages.last() {
            Some(previous) => {
                previous.header_type & 4 == 0
                    && page.header_type & 2 == 0
                    && page.serial == previous.serial
                    && previous.page_seq.checked_add(1) == Some(page.page_seq)
            }
            None => page.header_type == 2 && page.page_seq == 0 && page.granule_pos == 0,
        };
        if !in_order {
            return Err(OggError::Malformed);
        }
        pages.push(page);
    }
    let ended = pages.last().ok_or(OggError::Malformed)?.header_type & 4 != 0;
    if !ended && end == EndMark::Required {
        return Err(OggError::Malformed);
    }
    Ok(pages)
}

/// Samples in one Opus packet at 48 kHz.
pub fn opus_packet_samples(packet: &[u8]) -> Option<i64> {
    if packet.is_empty() {
        return None;
    }
    let toc = packet[0];
    let config = (toc >> 3) & 0x1f;
    let frame_count_code = toc & 0x03;

    let frame_samples = if config >= 16 {
        120 << (config & 3)
    } else if config >= 12 {
        480 << (config & 1)
    } else {
        [480, 960, 1920, 2880][usize::from(config & 3)]
    };

    let frame_count = match frame_count_code {
        0 => 1,
        1 | 2 => 2,
        3 => {
            if packet.len() < 2 {
                return None;
            }
            (packet[1] & 0x3f) as i64
        }
        _ => unreachable!(),
    };

    let samples = frame_samples * frame_count;
    (frame_count > 0 && samples <= 5760).then_some(samples)
}

/// The longest glow clip a journal takes, at 48 kHz.
pub const MAX_CLIP: u64 = 60 * 48_000;
/// Longer than any clip of a recording, at 48 kHz: they are five minutes each.
const MAX_RECORDING: u64 = 3_600 * 48_000;
/// The longest Opus packet, at 48 kHz. An encoder trims less than one at the
/// end, so an end mark that asks for more is wrong.
pub const MAX_END_TRIM: u64 = 5_760;

/// A whole mono Ogg Opus stream.
pub struct MonoOpus<'a> {
    /// The stream without a last page that only marks its end. Some recorders
    /// write one with an empty packet on it, which the decoder refuses.
    pub bytes: &'a [u8],
    /// Playable length at 48 kHz, counted from the packets. The pages' own
    /// positions are the sender's claim and are not used here, but the decoder
    /// can drop sound over a wrong one, and cuts it at the position of an end
    /// mark. A last packet that never finishes is not counted: the decoder never
    /// returns it either.
    pub samples: u64,
}

/// The samples to drop at the start of a mono stream, from its first page.
fn mono_pre_skip(head: &RawOggPage) -> Option<u64> {
    let id = &head.payload;
    let mono = head.segments.len() == 1
        && id.len() == OPUS_HEAD_BYTES
        && id.starts_with(b"OpusHead")
        && id[8] == 1
        && id[9] == 1
        && id[18] == 0;
    mono.then(|| u64::from(u16::from_le_bytes([id[10], id[11]])))
}

/// Counts the samples of the packets that end on each page.
#[derive(Default)]
struct Packets {
    packet: Vec<u8>,
    open: bool,
}

impl Packets {
    /// `None` when the page doesn't carry on where the last one stopped, has
    /// no packet, or has one that isn't Opus.
    fn samples(&mut self, page: &RawOggPage) -> Option<u64> {
        if (page.header_type & 1 != 0) != self.open || page.segments.is_empty() {
            return None;
        }
        let mut samples = 0;
        let mut payload = page.payload.as_slice();
        for &size in &page.segments {
            let (data, left) = payload.split_at(usize::from(size));
            payload = left;
            self.packet.extend_from_slice(data);
            self.open = size == 255;
            if !self.open {
                samples += u64::try_from(opus_packet_samples(&self.packet)?).ok()?;
                self.packet.clear();
            }
        }
        Some(samples)
    }
}

/// Where sound starts: on the page after the one that ends the comment header.
fn sound_start(pages: &[RawOggPage]) -> Option<usize> {
    let ends = |page: &RawOggPage| page.segments.iter().any(|&n| n != 255);
    let last = pages.iter().skip(1).position(ends)? + 1;
    let tags = &pages[1..=last];
    let whole = tags.iter().enumerate().all(|(index, page)| {
        let before = page.segments.split_last().map(|(_, before)| before);
        page.header_type & 1 == u8::from(index > 0)
            && before.is_some_and(|before| before.iter().all(|&n| n == 255))
    });
    (whole && tags[0].payload.starts_with(b"OpusTags")).then_some(last + 1)
}

pub fn mono_opus(bytes: &[u8]) -> Option<MonoOpus<'_>> {
    let pages = read_raw_ogg_pages(bytes, EndMark::Optional).ok()?;
    let pre_skip = mono_pre_skip(pages.first()?)?;
    let sound = &pages[sound_start(&pages)?..];
    let mut packets = Packets::default();
    let mut raw = 0;
    let mut end = bytes.len();
    for (index, page) in sound.iter().enumerate() {
        if index + 1 == sound.len() && page.is_bare_end(packets.open) {
            end -= 27 + page.segments.len();
            break;
        }
        raw += packets.samples(page)?;
    }
    let samples = raw.checked_sub(pre_skip).filter(|&n| n > 0)?;
    Some(MonoOpus {
        bytes: &bytes[..end],
        samples,
    })
}

/// What a phone can send of the clip a watch recorded.
#[derive(Debug, PartialEq, Eq)]
pub enum Prepared {
    Sound(Sound),
    /// The recorder stopped before its first page of sound was whole. A page
    /// whose stored length is damaged looks the same.
    NoSound,
    TooLong,
    Unusable,
}

/// A clip the journal takes.
#[derive(Debug, PartialEq, Eq)]
pub struct Sound {
    pub bytes: Vec<u8>,
    /// Playable length at 48 kHz.
    pub samples: u64,
    /// How much of the original's sound came before this, at 48 kHz.
    pub skipped: u64,
    /// No sound is missing before this. `skipped` can be zero without that,
    /// when nothing in the clip says how much was lost.
    pub from_start: bool,
    /// No sound is missing after this. A clip cut off exactly between two pages
    /// can't be told from a whole one.
    pub to_end: bool,
    /// Pages are missing or broken, which a second copy may put right. An
    /// unfinished last page is not damage.
    pub damaged: bool,
}

struct Renumbered {
    bytes: Vec<u8>,
    /// The positions were right already.
    same: bool,
    /// The last packet never finishes.
    open: bool,
}

/// Number the pages from zero, count their positions from the packets, and
/// leave out any end mark. `same` is about the positions: the page reader has
/// already refused pages out of order.
fn renumber(pages: &[RawOggPage], sound: usize) -> Renumbered {
    let mut packets = Packets::default();
    let mut raw = 0;
    let mut right = true;
    let mut out = Vec::new();
    for (index, page) in pages.iter().enumerate() {
        let mut position = 0;
        if index >= sound {
            let here = packets.samples(page).unwrap_or_default();
            raw += here as i64;
            // A page where no packet ends has no position.
            position = if here > 0 { raw } else { -1 };
        }
        // Only an end mark may cut into its last packet.
        let trim = if page.header_type & 4 != 0 {
            MAX_END_TRIM as i64
        } else {
            0
        };
        right &= (position.saturating_sub(trim)..=position).contains(&page.granule_pos);
        let page = RawOggPage {
            header_type: page.header_type & if index == 0 { 2 } else { 1 },
            granule_pos: position,
            page_seq: index as u32,
            ..page.clone()
        };
        out.extend(page.to_bytes());
    }
    Renumbered {
        bytes: out,
        same: right,
        open: packets.open,
    }
}

/// Get a watch's clip ready for the journal. A good clip comes back as it is.
/// From a damaged one, the longest run of whole pages is kept, as a clip of its
/// own.
pub fn prepare(bytes: &[u8]) -> Prepared {
    let Some(clip) = mono_opus(bytes) else {
        let (found, left) = find_pages(bytes);
        if found.is_empty() {
            // Only the start of a first page is a clip that never got going.
            let first = bytes.get(5).is_none_or(|&kind| kind == 2);
            return if first && matches!(left, Some(PageError::Cut)) {
                Prepared::NoSound
            } else {
                Prepared::Unusable
            };
        }
        return longest_run(&found, left.as_ref(), true, MAX_CLIP);
    };
    if clip.samples > MAX_CLIP {
        return Prepared::TooLong;
    }
    let Some(again) = read_raw_ogg_pages(clip.bytes, EndMark::Optional)
        .ok()
        .and_then(|pages| Some(renumber(&pages, sound_start(&pages)?)))
    else {
        return Prepared::Unusable;
    };
    Prepared::Sound(Sound {
        bytes: if again.same {
            bytes.to_vec()
        } else {
            again.bytes
        },
        samples: clip.samples,
        skipped: 0,
        from_start: true,
        to_end: !again.open,
        damaged: false,
    })
}

/// Make the end of a clip playable when its start went somewhere else. `bytes`
/// may begin in the middle of a page. The longest run of whole pages is kept, as
/// a clip of its own behind a header made here. `Sound::skipped` says where in
/// the first clip it begins, and `Sound::damaged` that more was left out than
/// the parts of a page at either end. `None` when no whole page of sound is left.
pub fn prepare_rest(bytes: &[u8]) -> Option<Sound> {
    let at = bytes.windows(4).position(|w| w == b"OggS")?;
    let (mut found, left) = find_pages(&bytes[at..]);
    let serial = found.first()?.page.serial;
    // One channel, nothing to skip, 16 kHz at the microphone.
    let head = *b"OpusHead\x01\x01\0\0\x80\x3e\0\0\0\0\0";
    let tags = *b"OpusTags\0\0\0\0\0\0\0\0";
    let made = |header_type, page_seq, payload: &[u8]| Found {
        follows: true,
        page: RawOggPage {
            header_type,
            granule_pos: 0,
            serial,
            page_seq,
            segments: vec![payload.len() as u8],
            payload: payload.to_vec(),
        },
    };
    found.splice(..0, [made(2, 0, &head), made(0, 1, &tags)]);
    match longest_run(&found, left.as_ref(), false, MAX_RECORDING) {
        Prepared::Sound(sound) => Some(sound),
        _ => None,
    }
}

struct Found {
    /// Nothing was lost between the page before and this one.
    follows: bool,
    page: RawOggPage,
}

/// Every page with a good checksum, and what is left after the last of them.
fn find_pages(bytes: &[u8]) -> (Vec<Found>, Option<PageError>) {
    let mut found: Vec<Found> = Vec::new();
    let mut at = 0;
    let mut lost = None;
    while at < bytes.len() {
        let mut rest = &bytes[at..];
        match read_page(&mut rest) {
            Ok(Some(page)) => {
                let follows = lost.take().is_none()
                    && found.last().is_none_or(|last| {
                        last.page.header_type & 4 == 0
                            && last.page.serial == page.serial
                            && last.page.page_seq.checked_add(1) == Some(page.page_seq)
                    });
                found.push(Found { follows, page });
                at = bytes.len() - rest.len();
            }
            Ok(None) => break,
            Err(error) => {
                let next = bytes[at + 1..].windows(4).position(|w| w == b"OggS");
                // Only the last page can be unfinished. Anything else is damage.
                lost = Some(match lost {
                    None if next.is_none() => error,
                    _ => PageError::Bad,
                });
                at = next.map_or(bytes.len(), |n| at + 1 + n);
            }
        }
    }
    (found, lost)
}

/// `left` is what `find_pages` couldn't read after the last page. `whole` is
/// false when the sound before the first page went somewhere else.
fn longest_run(found: &[Found], left: Option<&PageError>, whole: bool, longest: u64) -> Prepared {
    use Prepared::{NoSound, TooLong, Unusable};
    let broken = matches!(left, Some(PageError::Bad | PageError::Io(_)));
    let ordered = found.iter().all(|f| f.follows);
    let Some(head) = found.first().map(|f| &f.page) else {
        return Unusable;
    };
    let Some(pre_skip) = mono_pre_skip(head).filter(|_| head.header_type == 2) else {
        return Unusable;
    };
    let Some(Found {
        follows,
        page: tags,
    }) = found.get(1)
    else {
        return if broken { Unusable } else { NoSound };
    };
    if !follows || sound_start(&[head.clone(), tags.clone()]) != Some(2) {
        return Unusable;
    }
    let mut sound = &found[2..];
    let mut end_follows = true;
    if let Some((last, before)) = sound.split_last()
        && last.page.is_bare_end(false)
    {
        end_follows = last.follows;
        sound = before;
    }
    if sound.is_empty() {
        return if broken || !ordered {
            Unusable
        } else {
            NoSound
        };
    }

    struct Run {
        pages: std::ops::Range<usize>,
        samples: u64,
        starts_at: u64,
        from_start: bool,
    }
    let mut best: Option<Run> = None;
    let mut run: Option<Run> = None;
    let mut packets = Packets::default();
    let mut counted = 0;
    for (index, Found { follows, page }) in sound.iter().enumerate() {
        if !follows {
            run = None;
        }
        let mut samples = run.as_ref().and_then(|_| packets.samples(page));
        if samples.is_none() {
            // A new run can only start on a page that begins a packet.
            packets = Packets::default();
            samples = (page.header_type & 2 == 0 && page.serial == head.serial)
                .then(|| packets.samples(page))
                .flatten();
            run = samples.map(|here| Run {
                pages: index..index,
                samples: 0,
                // A page's position is where its last whole packet ends.
                starts_at: u64::try_from(page.granule_pos)
                    .ok()
                    .and_then(|end| end.checked_sub(here))
                    .filter(|&at| at <= longest && (index > 0 || !follows || !whole))
                    .unwrap_or(counted),
                from_start: index == 0 && *follows && whole,
            });
        }
        let Some(here) = samples else { continue };
        counted += here;
        if let Some(run) = &mut run {
            run.samples += here;
            run.pages.end = index + 1;
            if best.as_ref().is_none_or(|b| run.samples > b.samples) {
                best = Some(Run {
                    pages: run.pages.clone(),
                    ..*run
                });
            }
        }
    }
    let Some(best) = best else { return Unusable };
    let Some(samples) = best.samples.checked_sub(pre_skip).filter(|&n| n > 0) else {
        return if broken || !ordered {
            Unusable
        } else {
            NoSound
        };
    };
    if samples > longest {
        return TooLong;
    }
    let kept = sound[best.pages.clone()].iter().map(|f| &f.page);
    let pages: Vec<_> = [head, tags].into_iter().chain(kept).cloned().collect();
    let written = renumber(&pages, 2);
    let all = best.pages == (0..sound.len());
    Prepared::Sound(Sound {
        bytes: written.bytes,
        samples,
        skipped: best.starts_at,
        from_start: best.from_start,
        to_end: best.pages.end == sound.len() && end_follows && left.is_none() && !written.open,
        damaged: !all || broken || !ordered,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opus_toc_uses_rfc_frame_sizes_and_rejects_invalid_duration() {
        // Independent RFC 6716 section 3.1 expectations, in samples at 48 kHz.
        let expected = [
            480, 960, 1920, 2880, 480, 960, 1920, 2880, 480, 960, 1920, 2880, 480, 960, 480, 960,
            120, 240, 480, 960, 120, 240, 480, 960, 120, 240, 480, 960, 120, 240, 480, 960,
        ];
        for (config, samples) in expected.into_iter().enumerate() {
            assert_eq!(opus_packet_samples(&[(config as u8) << 3]), Some(samples));
        }
        assert_eq!(opus_packet_samples(&[]), None);
        assert_eq!(opus_packet_samples(&[3, 0]), None);
        assert_eq!(opus_packet_samples(&[3, 13]), None);
        assert_eq!(opus_packet_samples(&[3, 12]), Some(5760));
        assert_eq!(opus_packet_samples(&[3]), None);
    }

    #[test]
    fn ogg_crc_polynomial_includes_the_previously_corrupt_entries() {
        assert_eq!(CRC_TABLE[222], 0x2d15_ebe3);
        assert_eq!(CRC_TABLE[223], 0x29d4_f654);
        assert_eq!(ogg_crc(b"123456789"), 0x89a1_897f);
    }

    fn page(kind: u8, serial: u32, page_seq: u32, segments: &[u8], payload: &[u8]) -> Vec<u8> {
        let mut out = b"OggS\0".to_vec();
        out.push(kind);
        out.extend(0i64.to_le_bytes());
        out.extend(serial.to_le_bytes());
        out.extend(page_seq.to_le_bytes());
        out.extend([0; 4]);
        out.push(segments.len() as u8);
        out.extend(segments);
        out.extend(payload);
        let crc = ogg_crc(&out);
        out[22..26].copy_from_slice(&crc.to_le_bytes());
        out
    }
    fn head(version: u8, channels: u8, mapping: u8) -> [u8; 19] {
        let mut head = *b"OpusHead\0\0\x38\x01\x80\x3e\0\0\0\0\0";
        (head[8], head[9], head[18]) = (version, channels, mapping);
        head
    }

    // The decoder refuses some of these too. The count must not lean on that.
    #[test]
    fn only_one_mono_stream_is_counted() {
        // 960 samples a packet, and a header that skips 312.
        let stream = |head: [u8; 19], serials: [u32; 4]| {
            [
                page(2, serials[0], 0, &[19], &head),
                page(0, serials[1], 1, &[8], b"OpusTags"),
                page(0, serials[2], 2, &[2, 2], &[0x78, 1, 0x78, 1]),
                page(0, serials[3], 3, &[2], &[0x78, 1]),
            ]
            .concat()
        };
        let good = head(1, 1, 0);
        assert_eq!(
            mono_opus(&stream(good, [9; 4])).unwrap().samples,
            3 * 960 - 312
        );
        // An end mark may come on a page of its own, which is left out.
        let plain = stream(good, [9; 4]);
        for last in [page(4, 9, 4, &[], &[]), page(4, 9, 4, &[0], &[])] {
            let ended = [plain.clone(), last].concat();
            let read = mono_opus(&ended).unwrap();
            assert_eq!((read.samples, read.bytes), (3 * 960 - 312, &plain[..]));
        }
        // No other page is empty.
        let hollow = [plain.clone(), page(0, 9, 4, &[], &[])].concat();
        assert!(mono_opus(&hollow).is_none());
        // A length of zero is also how a packet of 255 bytes ends.
        let mut packet = vec![0x78; 255];
        packet[1] = 1;
        let long = [
            page(2, 9, 0, &[19], &good),
            page(0, 9, 1, &[8], b"OpusTags"),
            page(0, 9, 2, &[255], &packet),
            page(5, 9, 3, &[0], &[]),
        ]
        .concat();
        let read = mono_opus(&long).unwrap();
        assert_eq!((read.samples, read.bytes.len()), (960 - 312, long.len()));
        for (name, head, serials) in [
            ("version", head(2, 1, 0), [9; 4]),
            ("channels", head(1, 2, 0), [9; 4]),
            ("mapping", head(1, 1, 1), [9; 4]),
            ("tags of another stream", good, [9, 8, 9, 9]),
            ("sound of another stream", good, [9, 9, 9, 8]),
        ] {
            assert!(mono_opus(&stream(head, serials)).is_none(), "{name}");
        }
    }

    const PACKET: i64 = 960;
    /// Pages of ten 20 ms packets, with the positions a recorder writes.
    fn recorded(pages: usize) -> Vec<RawOggPage> {
        let page =
            |header_type, page_seq, granule_pos, segments: &[u8], payload: &[u8]| RawOggPage {
                header_type,
                granule_pos,
                serial: 9,
                page_seq,
                segments: segments.to_vec(),
                payload: payload.to_vec(),
            };
        let mut out = vec![
            page(2, 0, 0, &[19], &head(1, 1, 0)),
            page(0, 1, 0, &[8], b"OpusTags"),
        ];
        for n in 0..pages {
            let payload: Vec<u8> = (0..10).flat_map(|p| [0x78, 1, n as u8, p]).collect();
            let end = (n as i64 + 1) * 10 * PACKET;
            out.push(page(0, n as u32 + 2, end, &[4; 10], &payload));
        }
        out
    }
    fn joined(pages: &[RawOggPage]) -> Vec<u8> {
        pages.iter().flat_map(RawOggPage::to_bytes).collect()
    }
    fn sound(bytes: &[u8]) -> Sound {
        let Prepared::Sound(sound) = prepare(bytes) else {
            panic!("no sound in it");
        };
        let clip = mono_opus(&sound.bytes).expect("the journal reads it");
        assert_eq!(clip.samples, sound.samples);
        sound
    }
    /// The first packet of sound names the page it came from.
    fn first_page(sound: &Sound) -> u8 {
        read_raw_ogg_pages(&sound.bytes[..], EndMark::Optional).unwrap()[2].payload[2]
    }
    const PAGE: u64 = 10 * PACKET as u64;

    #[test]
    fn a_good_clip_is_sent_as_it_is() {
        let mut pages = recorded(6);
        for mark in [0, 4] {
            pages[7].header_type = mark;
            let bytes = joined(&pages);
            let got = sound(&bytes);
            assert!(got.bytes == bytes && got.to_end && !got.damaged);
            assert_eq!((got.samples, got.skipped), (6 * PAGE - 312, 0));
        }
        // A mark may cut one packet. One that cuts more is taken off.
        pages[7].granule_pos -= MAX_END_TRIM as i64;
        assert_eq!(sound(&joined(&pages)).bytes, joined(&pages));
        for low in [pages[7].granule_pos - 1, 0, -1, i64::MIN] {
            pages[7].granule_pos = low;
            let got = sound(&joined(&pages));
            assert_eq!(got.samples, 6 * PAGE - 312);
            assert!(got.to_end && !got.damaged);
            assert_eq!(got.bytes, joined(&recorded(6)));
        }
        // The decoder drops sound over a wrong position on any page.
        for (at, wrong) in [(2, -1), (4, -200_000), (5, 0), (7, i64::MAX)] {
            let mut pages = recorded(6);
            pages[at].granule_pos = wrong;
            let got = sound(&joined(&pages));
            assert_eq!(got.bytes, joined(&recorded(6)), "{at}");
        }
        // A page inside one long packet has none.
        let mut pages = recorded(1);
        pages[2].segments = vec![255];
        pages[2].payload = [vec![0x78; 2], vec![0; 253]].concat();
        pages[2].granule_pos = -1;
        pages.push(RawOggPage {
            header_type: 1,
            granule_pos: PACKET,
            page_seq: 3,
            segments: vec![0],
            payload: vec![],
            ..pages[2].clone()
        });
        assert_eq!(sound(&joined(&pages)).bytes, joined(&pages));
    }

    #[test]
    fn an_unfinished_last_page_is_cut_off() {
        let pages = recorded(6);
        let whole = joined(&pages[..7]);
        let last = pages[7].to_bytes();
        for length in [1, 4, 26, 27, 30, last.len() - 1] {
            let got = sound(&[&whole[..], &last[..length]].concat());
            assert_eq!(got.bytes, whole, "{length}");
            assert!(!got.to_end && !got.damaged);
        }
        // Damage before it is still damage.
        let mut broken = joined(&pages[..6]);
        let mut page = pages[6].to_bytes();
        page[60] ^= 1;
        broken.extend(page);
        broken.extend(&last[..40]);
        let got = sound(&broken);
        assert!(got.damaged && !got.to_end);
        assert_eq!(got.bytes, joined(&pages[..6]));
    }

    #[test]
    fn the_longest_whole_run_is_kept_from_a_damaged_clip() {
        // (what happened, first page kept, pages kept, reaches the end)
        type Harm = fn(&mut Vec<RawOggPage>);
        let cases: [(&str, Harm, u8, u64, bool); 8] = [
            ("a page lost early", |p| drop(p.remove(3)), 2, 4, true),
            ("the first page lost", |p| drop(p.remove(2)), 1, 5, true),
            (
                "a page sent twice",
                |p| p.insert(3, p[3].clone()),
                1,
                5,
                true,
            ),
            ("a page lost late", |p| drop(p.remove(6)), 0, 4, false),
            (
                "another stream in the middle",
                |p| p[4].serial = 8,
                3,
                3,
                true,
            ),
            (
                "a packet that isn't Opus",
                |p| p[4].payload[..2].copy_from_slice(&[0x7b, 0]),
                3,
                3,
                true,
            ),
            (
                "an end mark in the middle",
                |p| p[5].header_type = 4,
                0,
                4,
                false,
            ),
            (
                "a start inside a packet",
                |p| p[2].header_type = 1,
                1,
                5,
                true,
            ),
        ];
        for (name, harm, first, kept, to_end) in cases {
            let mut pages = recorded(6);
            harm(&mut pages);
            let got = sound(&joined(&pages));
            assert_eq!(first_page(&got), first, "{name}");
            assert_eq!(got.samples, kept * PAGE - 312, "{name}");
            assert_eq!(got.skipped, u64::from(first) * PAGE, "{name}");
            assert_eq!((got.to_end, got.damaged), (to_end, true), "{name}");
            assert_eq!(got.from_start, first == 0, "{name}");
        }
        // A bad checksum, found by its bytes.
        let pages = recorded(6);
        let mut bytes = joined(&pages);
        let at = joined(&pages[..4]).len();
        bytes[at + 50] ^= 0x10;
        let got = sound(&bytes);
        assert_eq!((first_page(&got), got.skipped), (3, 3 * PAGE));
        // A position that can't be right gives way to what was counted.
        for wrong in [0, -1, i64::MAX] {
            let mut pages = recorded(6);
            pages[5].granule_pos = wrong;
            pages.remove(4);
            assert_eq!(sound(&joined(&pages)).skipped, 2 * PAGE, "{wrong}");
        }
    }

    #[test]
    fn what_is_missing_is_never_hidden() {
        // The last page of sound is lost, and an end page without sound is not.
        let mut pages = recorded(6);
        pages.push(RawOggPage {
            header_type: 4,
            page_seq: 8,
            segments: vec![],
            payload: vec![],
            ..pages[7].clone()
        });
        assert!(sound(&joined(&pages)).to_end);
        pages.remove(7);
        let got = sound(&joined(&pages));
        assert!(!got.to_end && got.damaged);
        // An end mark on the comment header.
        let mut pages = recorded(6);
        pages[1].header_type = 4;
        assert_eq!(sound(&joined(&pages)).bytes, joined(&recorded(6)));
        // The first page is lost, and the next can't say where it was.
        let mut pages = recorded(6);
        pages[3].granule_pos = -1;
        pages.remove(2);
        let got = sound(&joined(&pages));
        assert!(!got.from_start && got.to_end && got.skipped == 0);
        // The last packet never finishes.
        let mut pages = recorded(6);
        pages[7].segments.push(255);
        pages[7].payload.extend([0x78; 255]);
        let got = sound(&joined(&pages));
        assert!(got.from_start && !got.to_end && !got.damaged);
        // The same in a clip that has also lost a page.
        pages.remove(3);
        let got = sound(&joined(&pages));
        assert!(got.skipped > 0 && !got.to_end && got.damaged);
    }

    /// Every page names itself, so what was kept can be checked for any damage.
    #[test]
    fn damage_never_moves_or_hides_sound() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut random = move |below: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % below as u64) as usize
        };
        let clean = recorded(6);
        let mut kept = 0;
        for round in 0..20_000 {
            let mut pages = clean.clone();
            for _ in 0..random(3) {
                let at = random(pages.len());
                match random(5) {
                    0 => drop(pages.remove(at)),
                    1 => pages.insert(at, pages[at].clone()),
                    2 => pages[at].header_type = random(8) as u8,
                    3 => pages[at].serial += 1,
                    _ => pages.swap(at, 2),
                }
            }
            let mut bytes = joined(&pages);
            for _ in 0..random(3) {
                if bytes.len() < 2 {
                    break;
                }
                let at = random(bytes.len()).max(1);
                match random(3) {
                    0 => bytes[at] ^= 1 << random(8),
                    1 => bytes.truncate(at),
                    _ => drop(bytes.drain(at..(at + random(200)).min(bytes.len()))),
                }
            }
            if !matches!(prepare(&bytes), Prepared::Sound(_)) {
                continue;
            }
            kept += 1;
            let got = sound(&bytes);
            let pages = read_raw_ogg_pages(&got.bytes[..], EndMark::Optional).unwrap();
            let names: Vec<u8> = pages[2..].iter().map(|p| p.payload[2]).collect();
            assert!(
                names.windows(2).all(|n| n[0] + 1 == n[1]),
                "{round} {names:?}"
            );
            assert_eq!(got.skipped, u64::from(names[0]) * PAGE, "{round}");
            assert!(!got.from_start || names[0] == 0, "{round} {names:?}");
            // Nothing after the last page kept means nothing says more is missing.
            let last = *names.last().unwrap();
            let cut_between = bytes.ends_with(&clean[usize::from(last) + 2].payload);
            assert!(!got.to_end || last == 5 || cut_between, "{round} {names:?}");
            assert!(got.damaged || got.from_start, "{round} {names:?}");
        }
        assert!(kept > 10_000, "{kept}");
    }

    #[test]
    fn a_second_start_mark_costs_no_sound() {
        let mut pages = recorded(6);
        pages[4].header_type = 2;
        assert_eq!(sound(&joined(&pages)).bytes, joined(&recorded(6)));
    }

    #[test]
    fn a_clip_with_nothing_to_send_says_why() {
        let pages = recorded(6);
        let headers = joined(&pages[..2]);
        let first = pages[2].to_bytes();
        for nothing in [
            headers[..10].to_vec(),
            joined(&pages[..1]),
            headers.clone(),
            [&headers[..], &first[..50]].concat(),
        ] {
            assert_eq!(prepare(&nothing), Prepared::NoSound, "{}", nothing.len());
        }
        let mut stereo = recorded(6);
        stereo[0].payload[9] = 2;
        let mut bad = first.clone();
        bad[40] ^= 1;
        for unusable in [
            vec![],
            b"RIFF this is a WAV file, or was".to_vec(),
            b"twenty other bytes..".to_vec(),
            first[..20].to_vec(),
            first[first.len() - 20..].to_vec(),
            joined(&stereo),
            joined(&pages[1..]),
            joined(&pages[2..]),
            [&headers[..], &bad].concat(),
        ] {
            assert_eq!(prepare(&unusable), Prepared::Unusable, "{}", unusable.len());
        }
        // 60 s is 300 of these pages. The samples dropped at the start are free.
        assert_eq!(sound(&joined(&recorded(300))).samples, MAX_CLIP - 312);
        assert_eq!(prepare(&joined(&recorded(301))), Prepared::TooLong);
        let mut long = recorded(303);
        long.remove(2);
        assert_eq!(prepare(&joined(&long)), Prepared::TooLong);
    }

    #[test]
    fn the_end_of_a_clip_plays_without_its_start() {
        const PAGES: usize = 60;
        const WHOLE: u64 = PAGES as u64 * PAGE;
        // Pages cut at every byte from the first sound to the second page's end,
        // and in the middle.
        let mut pages = recorded(PAGES);
        pages[PAGES + 1].header_type = 4;
        let bytes = joined(&pages);
        let starts: Vec<usize> = (0..=pages.len())
            .map(|n| joined(&pages[..n]).len())
            .collect();
        for cut in (starts[2]..=starts[4]).chain([starts[PAGES / 2] + 1, starts[PAGES + 1]]) {
            let got = prepare_rest(&bytes[cut..]).expect("whole pages are left");
            // The first page that is still whole.
            let first = starts.iter().position(|&at| at >= cut).unwrap();
            assert_eq!(got.skipped, (first as u64 - 2) * PAGE, "{cut}");
            assert_eq!(got.skipped + got.samples, WHOLE, "{cut}");
            assert_eq!(first_page(&got), (first - 2) as u8, "{cut}");
            assert!(got.to_end && !got.from_start && !got.damaged, "{cut}");
            // Nothing in it says any more that it was cut.
            assert_eq!(mono_opus(&got.bytes).unwrap().samples, got.samples);
            let again = read_raw_ogg_pages(&got.bytes[..], EndMark::Optional).unwrap();
            assert_eq!(again.last().unwrap().granule_pos, got.samples as i64);
        }
        // A piece missing further on leaves the longer side.
        let holed = [&bytes[starts[10]..starts[20]], &bytes[starts[30] + 7..]].concat();
        let got = prepare_rest(&holed).unwrap();
        assert_eq!((got.skipped, got.damaged), (29 * PAGE, true));
        assert_eq!(got.skipped + got.samples, WHOLE);
        // So does a broken page.
        let mut broken = bytes[starts[10] + 5..].to_vec();
        broken[starts[20] - starts[10] + 60] ^= 1;
        let got = prepare_rest(&broken).unwrap();
        assert!(got.damaged && got.skipped > 9 * PAGE);
        // A last page that never finished doesn't count as more left out.
        let got = prepare_rest(&bytes[starts[10] + 5..starts[40] + 9]).unwrap();
        assert_eq!((got.samples, got.damaged), (29 * PAGE, false));
        assert!(!got.to_end);
        // Nothing whole is left, or it isn't a watch's sound.
        for nothing in [
            &bytes[starts[PAGES + 1] + 1..],
            b"",
            b"any other bytes at all",
            b"OggS",
        ] {
            assert_eq!(prepare_rest(nothing), None);
        }
    }
}
