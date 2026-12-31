// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{Read, Seek};
use std::path::Path;
use std::sync::Arc;

type Stop = Arc<dyn Fn() -> bool + Send + Sync>;

/// Count cumulative input, including probing and rereads after a seek.
struct FrameInput {
    file: std::fs::File,
    left: usize,
}

impl Read for FrameInput {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.left == 0 {
            return Err(std::io::Error::other("frame input limit"));
        }
        let count = buf.len().min(self.left);
        let n = self.file.read(&mut buf[..count])?;
        self.left -= n;
        Ok(n)
    }
}

impl Seek for FrameInput {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        self.file.seek(pos)
    }
}

use ffmpeg_next as ffmpeg;

use crate::error::GrabFailure;

/// Demuxers this call site reads; every other demuxer compiled into FFmpeg is refused.
const INPUT_FORMATS: &str = "matroska,mov";

/// Opens a local media file, restricted to [`INPUT_FORMATS`] and the `file` protocol.
fn open_input(path: &Path) -> Result<ffmpeg::format::context::Input, ffmpeg::Error> {
    let mut options = ffmpeg::Dictionary::new();
    options.set("protocol_whitelist", "file");
    options.set("format_whitelist", INPUT_FORMATS);
    ffmpeg::format::input_with_dictionary(path, options)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RgbFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[cfg(feature = "test-hooks")]
pub(crate) fn decode_frames(
    path: &Path,
    ids: &[i64],
) -> Result<Vec<Option<RgbFrame>>, GrabFailure> {
    decode_frames_in(solstone_core_cli_copy::ENGLISH, path, ids)
}

pub(crate) fn decode_frames_in(
    locale: &str,
    path: &Path,
    ids: &[i64],
) -> Result<Vec<Option<RgbFrame>>, GrabFailure> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if crate::reader::screen_still(path) {
        use image::ImageDecoder;
        let decode = || -> image::ImageResult<_> {
            let mut decoder = image::ImageReader::open(path)?
                .with_guessed_format()?
                .into_decoder()?;
            let turn = decoder
                .orientation()
                .unwrap_or(image::metadata::Orientation::NoTransforms);
            let mut picture = image::DynamicImage::from_decoder(decoder)?;
            picture.apply_orientation(turn);
            Ok(picture.into_rgb8())
        };
        let rgb = decode().map_err(|error| decode_error(locale, error))?;
        let frame = RgbFrame {
            width: rgb.width(),
            height: rgb.height(),
            pixels: rgb.into_raw(),
        };
        return Ok(ids
            .iter()
            .map(|id| (*id == 1).then(|| frame.clone()))
            .collect());
    }
    ffmpeg::init().map_err(|error| {
        GrabFailure::runtime(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.grab.error.decoder.init",
            [("error", &error)],
        ))
    })?;
    let input = open_input(path).map_err(|error| decode_error(locale, error))?;
    let mut scaler = None;
    let mut results = vec![None; ids.len()];
    let mut decoded_index = 0_i64;
    visit_frames(locale, input, None, |frame, _| {
        decoded_index += 1;
        for (position, _) in ids
            .iter()
            .enumerate()
            .filter(|(_, id)| **id == decoded_index)
        {
            results[position] = Some(to_rgb(locale, &frame, &mut scaler)?);
        }
        Ok(results.iter().all(Option::is_some))
    })?;
    Ok(results)
}

/// The frame on screen at a segment-relative timestamp, read only from the
/// admitted recording. The selected frame starts at or before the requested
/// time; the next presentation timestamp ends that frame's interval.
pub fn frame_at(
    file: std::fs::File,
    offset_ms: u32,
) -> Result<Option<(u64, image::RgbImage)>, GrabFailure> {
    extract_frame(file, offset_ms, None)
}

/// A tile may stop waiting while an unindexed recording is decoding.
pub fn frame_at_bounded(
    file: std::fs::File,
    offset_ms: u32,
    cancelled: Stop,
) -> Result<Option<(u64, image::RgbImage)>, GrabFailure> {
    extract_frame(file, offset_ms, Some(cancelled))
}

fn extract_frame(
    file: std::fs::File,
    offset_ms: u32,
    cancelled: Option<Stop>,
) -> Result<Option<(u64, image::RgbImage)>, GrabFailure> {
    if cancelled.as_ref().is_some_and(|stop| stop()) {
        return Ok(None);
    }
    let locale = solstone_core_cli_copy::ENGLISH;
    ffmpeg::init().map_err(|error| decode_error(locale, error))?;
    let io = if cancelled.is_some() {
        ffmpeg::format::context::StreamIo::from_read_seek(FrameInput {
            file,
            left: 64 * 1024 * 1024,
        })
    } else {
        ffmpeg::format::context::StreamIo::from_read_seek(file)
    }
    .map_err(|error| decode_error(locale, error))?;
    let mut options = ffmpeg::Dictionary::new();
    options.set("format_whitelist", INPUT_FORMATS);
    options.set("protocol_whitelist", "");
    let mut input = if let Some(stop) = cancelled.clone() {
        options.set("probesize", "2097152");
        options.set("analyzeduration", "1000000");
        ffmpeg::format::input_from_stream_with_interrupt(io, None, Some(options), move || stop())
    } else {
        ffmpeg::format::input_from_stream(io, None, Some(options))
    }
    .map_err(|error| decode_error(locale, error))?;
    let wanted_us = i64::from(offset_ms) * 1000;
    let video = input
        .streams()
        .best(ffmpeg::media::Type::Video)
        .ok_or_else(|| {
            GrabFailure::runtime(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.grab.error.decode.no.video",
                &[],
            ))
        })?;
    let duration_us = if video.duration() > 0 {
        use ffmpeg::Rescale;
        let start_pts = video.start_time().max(0);
        video
            .duration()
            .saturating_add(start_pts)
            .rescale(video.time_base(), (1, 1_000_000))
    } else {
        input.duration()
    };
    if duration_us > 0 && wanted_us >= duration_us {
        return Ok(None);
    }
    // Seek to a keyframe at or before the moment. Unindexed recordings still
    // work with the ordinary linear decode from their beginning.
    if offset_ms > 0 {
        let _ = input.seek(wanted_us, ..wanted_us);
    }
    let mut selected = None;
    visit_frames(locale, input, cancelled, |frame, base| {
        let seconds = frame.pts().expect("visit_frames checks pts") as f64 * f64::from(base);
        if seconds * 1000.0 > f64::from(offset_ms) + 0.000_001 {
            return Ok(true);
        }
        selected = Some(((seconds * 1000.0).round() as u64, frame));
        Ok(false)
    })?;
    let Some((actual, frame)) = selected else {
        return Ok(None);
    };
    let rgb = to_rgb(locale, &frame, &mut None)?;
    let image = image::RgbImage::from_raw(rgb.width, rgb.height, rgb.pixels)
        .ok_or_else(|| GrabFailure::runtime("invalid RGB frame"))?;
    Ok(Some((actual, image)))
}

fn visit_frames(
    locale: &str,
    mut input: ffmpeg::format::context::Input,
    cancelled: Option<Stop>,
    mut visit: impl FnMut(ffmpeg::frame::Video, ffmpeg::Rational) -> Result<bool, GrabFailure>,
) -> Result<(), GrabFailure> {
    let stream = input
        .streams()
        .best(ffmpeg::media::Type::Video)
        .ok_or_else(|| {
            GrabFailure::runtime(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.grab.error.decode.no.video",
                &[],
            ))
        })?;
    let index = stream.index();
    let base = stream.time_base();
    let context = ffmpeg::codec::context::Context::from_parameters(stream.parameters())
        .map_err(|error| decode_error(locale, error))?;
    let decoder = context.decoder();
    let mut decoder = if cancelled.is_some() {
        let mut options = ffmpeg::Dictionary::new();
        options.set("max_pixels", "16777216");
        options.set("threads", "1");
        decoder
            .codec()
            .or_else(|| ffmpeg::decoder::find(decoder.id()))
            .ok_or(ffmpeg::Error::DecoderNotFound)
            .and_then(|codec| decoder.open_as_with(codec, options))
            .and_then(|opened| opened.video())
    } else {
        decoder.video()
    }
    .map_err(|error| decode_error(locale, error))?;
    let mut packets = 0;
    let mut frames = 0;
    let within = |width: u32, height: u32| u64::from(width) * u64::from(height) <= 16_777_216;
    if cancelled.is_some() && !within(decoder.width(), decoder.height()) {
        return Err(GrabFailure::runtime("frame too large"));
    }
    loop {
        if let Some(stop) = &cancelled {
            packets += 1;
            if stop() || packets > 4096 {
                return Err(GrabFailure::runtime("frame read stopped"));
            }
        }
        let mut packet = ffmpeg::Packet::empty();
        let eof = match packet.read(&mut input) {
            Ok(()) if packet.stream() != index => continue,
            Ok(()) => {
                decoder
                    .send_packet(&packet)
                    .map_err(|error| decode_error(locale, error))?;
                false
            }
            Err(ffmpeg::Error::Eof) => {
                decoder
                    .send_eof()
                    .map_err(|error| decode_error(locale, error))?;
                true
            }
            Err(error) => return Err(decode_error(locale, error)),
        };
        loop {
            let mut frame = ffmpeg::frame::Video::empty();
            match decoder.receive_frame(&mut frame) {
                Ok(()) => {
                    if let Some(stop) = &cancelled {
                        frames += 1;
                        if stop() || frames > 512 || !within(frame.width(), frame.height()) {
                            return Err(GrabFailure::runtime("frame read stopped"));
                        }
                    }
                    if frame.pts().is_some() && visit(frame, base)? {
                        return Ok(());
                    }
                }
                Err(ffmpeg::Error::Other { errno }) if errno == ffmpeg::error::EAGAIN => break,
                Err(ffmpeg::Error::Eof) => return Ok(()),
                Err(error) => return Err(decode_error(locale, error)),
            }
        }
        if eof {
            return Ok(());
        }
    }
}

fn to_rgb(
    locale: &str,
    frame: &ffmpeg::frame::Video,
    scaler: &mut Option<ffmpeg::software::scaling::context::Context>,
) -> Result<RgbFrame, GrabFailure> {
    let mut rgb = ffmpeg::frame::Video::empty();
    rgb_scaler_for(scaler, frame)
        .and_then(|s| s.run(frame, &mut rgb))
        .map_err(|error| decode_error(locale, error))?;
    copy_rgb(&rgb).ok_or_else(|| {
        GrabFailure::runtime(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.grab.error.decode.invalid.rgb",
            &[],
        ))
    })
}

fn rgb_scaler_for<'a>(
    slot: &'a mut Option<ffmpeg::software::scaling::context::Context>,
    decoded: &ffmpeg::frame::Video,
) -> Result<&'a mut ffmpeg::software::scaling::context::Context, ffmpeg::Error> {
    let matches_frame = slot.as_ref().is_some_and(|scaler| {
        let input = scaler.input();
        input.format == decoded.format()
            && input.width == decoded.width()
            && input.height == decoded.height()
    });
    if !matches_frame {
        *slot = Some(ffmpeg::software::scaling::context::Context::get(
            decoded.format(),
            decoded.width(),
            decoded.height(),
            ffmpeg::format::Pixel::RGB24,
            decoded.width(),
            decoded.height(),
            ffmpeg::software::scaling::flag::Flags::BILINEAR,
        )?);
    }
    slot.as_mut().ok_or(ffmpeg::Error::Bug)
}

fn copy_rgb(frame: &ffmpeg::frame::Video) -> Option<RgbFrame> {
    let width = usize::try_from(frame.width()).ok()?;
    let height = usize::try_from(frame.height()).ok()?;
    let row = width.checked_mul(3)?;
    if frame.planes() == 0 || frame.stride(0) < row {
        return None;
    }
    let data = frame.data(0);
    let needed = frame.stride(0).checked_mul(height)?;
    if data.len() < needed {
        return None;
    }
    let mut pixels = Vec::with_capacity(row.checked_mul(height)?);
    for offset in (0..height).map(|row_index| row_index * frame.stride(0)) {
        pixels.extend_from_slice(data.get(offset..offset + row)?);
    }
    Some(RgbFrame {
        width: frame.width(),
        height: frame.height(),
        pixels,
    })
}

fn decode_error(locale: &str, error: impl std::fmt::Display) -> GrabFailure {
    GrabFailure::runtime(solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.grab.error.decode.video",
        [("error", &error)],
    ))
}

#[test]
fn seeking_does_not_reset_frame_input_limit() {
    use std::io::Write;
    let mut input = FrameInput {
        file: tempfile::tempfile().unwrap(),
        left: 5,
    };
    input.file.write_all(b"abcd").unwrap();
    input.rewind().unwrap();
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes).unwrap();
    assert_eq!(&bytes, b"abcd");
    input.rewind().unwrap();
    assert_eq!(input.read(&mut bytes).unwrap(), 1);
    assert!(input.read(&mut bytes).is_err());
}
