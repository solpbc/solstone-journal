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

/// Read one logical stream to its end: every checksum good, no page missing,
/// nothing after the last page.
pub fn read_raw_ogg_pages<R: Read>(
    mut reader: R,
    end: EndMark,
) -> Result<Vec<RawOggPage>, OggError> {
    let mut pages: Vec<RawOggPage> = Vec::new();
    loop {
        let mut header = [0u8; 27];
        let mut first = [0u8; 1];
        match reader.read(&mut first)? {
            0 => break,
            _ => header[0] = first[0],
        }
        let mut fill =
            |buffer: &mut [u8]| reader.read_exact(buffer).map_err(|_| OggError::Malformed);
        fill(&mut header[1..])?;
        if &header[..5] != b"OggS\0" || header[5] & !7 != 0 {
            return Err(OggError::Malformed);
        }
        let header_type = header[5];
        let granule_pos = i64::from_le_bytes(header[6..14].try_into().unwrap());
        let serial = u32::from_le_bytes(header[14..18].try_into().unwrap());
        let page_seq = u32::from_le_bytes(header[18..22].try_into().unwrap());
        if let Some(previous) = pages.last() {
            if previous.header_type & 4 != 0
                || header_type & 2 != 0
                || serial != previous.serial
                || previous.page_seq.checked_add(1) != Some(page_seq)
            {
                return Err(OggError::Malformed);
            }
        } else if header_type != 2 || page_seq != 0 || granule_pos != 0 {
            return Err(OggError::Malformed);
        }
        let mut segments = vec![0u8; usize::from(header[26])];
        fill(&mut segments)?;
        let payload_len: usize = segments.iter().map(|&size| usize::from(size)).sum();
        let mut payload = vec![0u8; payload_len];
        fill(&mut payload)?;
        let expected_crc = u32::from_le_bytes(header[22..26].try_into().unwrap());
        header[22..26].fill(0);
        let mut checked_page = Vec::with_capacity(27 + segments.len() + payload.len());
        checked_page.extend_from_slice(&header);
        checked_page.extend_from_slice(&segments);
        checked_page.extend_from_slice(&payload);
        if ogg_crc(&checked_page) != expected_crc {
            return Err(OggError::Malformed);
        }
        pages.push(RawOggPage {
            header_type,
            granule_pos,
            serial,
            page_seq,
            segments,
            payload,
        });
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

/// A whole mono Ogg Opus stream.
pub struct MonoOpus<'a> {
    /// The stream without a last page that only marks its end. Some recorders
    /// write one with an empty packet on it, which the decoder refuses.
    pub bytes: &'a [u8],
    /// Playable length at 48 kHz, counted from the packets. The pages' own
    /// positions are the sender's claim and are not used here, but the decoder
    /// cuts the sound at the position of an end mark. A last packet that never
    /// finishes is not counted: the decoder never returns it either.
    pub samples: u64,
}

pub fn mono_opus(bytes: &[u8]) -> Option<MonoOpus<'_>> {
    let pages = read_raw_ogg_pages(bytes, EndMark::Optional).ok()?;
    let (head, rest) = pages.split_first()?;
    let id = &head.payload;
    if head.segments.len() != 1
        || id.len() != OPUS_HEAD_BYTES
        || !id.starts_with(b"OpusHead")
        || id[8] != 1
        || id[9] != 1
        || id[18] != 0
    {
        return None;
    }
    let pre_skip = u64::from(u16::from_le_bytes([id[10], id[11]]));
    let mut packet = Vec::new();
    let mut open = false;
    let mut tagged = false;
    let mut samples = 0u64;
    let mut end = bytes.len();
    for (index, page) in rest.iter().enumerate() {
        // A last length of zero can also finish an open packet of 255 bytes.
        let bare = page.segments.is_empty() || (page.segments == [0] && !open);
        if bare && page.header_type & 4 != 0 && index + 1 == rest.len() {
            end -= 27 + page.segments.len();
            break;
        }
        if (page.header_type & 1 != 0) != open || page.segments.is_empty() {
            return None;
        }
        let mut payload = page.payload.as_slice();
        for (index, &size) in page.segments.iter().enumerate() {
            let (data, left) = payload.split_at(usize::from(size));
            payload = left;
            packet.extend_from_slice(data);
            open = size == 255;
            if open {
                continue;
            }
            if tagged {
                samples += u64::try_from(opus_packet_samples(&packet)?).ok()?;
            } else {
                // The comment header ends its page. Audio starts on the next.
                if !packet.starts_with(b"OpusTags") || index + 1 != page.segments.len() {
                    return None;
                }
                tagged = true;
            }
            packet.clear();
        }
    }
    let samples = samples.checked_sub(pre_skip).filter(|&n| n > 0)?;
    Some(MonoOpus {
        bytes: &bytes[..end],
        samples,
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
}
