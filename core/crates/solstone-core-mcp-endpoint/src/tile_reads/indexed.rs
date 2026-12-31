// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::photo_picture;
use base64::{Engine, engine::general_purpose::STANDARD};
use image::ImageDecoder;
use solstone_core_indexer_query::{ConnectionSearchRequest, search_connection_with_admissions};
use solstone_core_indexer_store::classification::{FacetDeclarationSet, classify_source};
use solstone_core_segment::photo_observation;
use solstone_core_tiles::MAX_THUMBNAIL_RAW_BYTES;

/// Reproduce the indexer's coordinates from live, contained bytes. A stale
/// match is never evidence that a deleted snippet is still visible.
pub(super) fn live_chunks(path: &str, bytes: &[u8]) -> Option<Vec<String>> {
    use solstone_core_format::content::{ContentResolution, classify, produce_chunks};
    let ContentResolution::Indexed(family) = classify(path) else {
        return None;
    };
    let text = std::str::from_utf8(bytes).ok()?;
    Some(
        produce_chunks(family, path, text)
            .chunks
            .into_iter()
            .map(|chunk| chunk.content.trim().to_owned())
            .collect(),
    )
}

fn live_match(root: &Path, path: &str, bytes: &[u8], idx: i64, text: &str, calendar: bool) -> bool {
    if calendar {
        use solstone_core_indexer_store::calendar::{IndexedCalendarDisplay, display_stamp};
        return IndexedCalendarDisplay::load(
            root,
            path,
            &display_stamp(bytes),
            "en",
            std::iter::once(idx),
        )
        .is_some_and(|rows| rows.get(idx, text).is_some());
    }
    live_chunks(path, bytes)
        .is_some_and(|chunks| chunks.get(idx as usize).is_some_and(|v| v == text))
}

pub(super) fn read(ctx: &Context<'_>, q: &Query, p: &Policy) -> Read<Batch> {
    let root = ctx.journal_root;
    use AdmittedCategory::*;
    let mut b = Batch::default();
    let photos = q.op == "photos";
    let mut search_policy = p.clone();
    search_policy.categories = if photos {
        BTreeSet::from([Photos])
    } else {
        BTreeSet::from([Notes, Calendar, Documents, Messages, Transcripts, Facets])
    };
    let boundary = dispatch::boundary(&search_policy, None, q.facet.as_deref());
    let decl = FacetDeclarationSet::from_journal(root).map_err(failed)?;
    let possible = crate::possible_names::ConnectionPossibleNames::new(root, p);
    let mut speech = solstone_core_transcripts::SpeechLineCache::default();
    let voices = solstone_core_talent_runtime::agent_speakers(root);
    let today =
        solstone_core_time::parse_day(&dispatch::owner_today_day_key(root)).ok_or_else(missing)?;
    let mut req = ConnectionSearchRequest {
        query: q.q.clone().unwrap_or_default(),
        limit: 100,
        day_from: Some(q.from.clone()),
        day_to: Some(q.to.clone()),
        ..Default::default()
    };
    if let Some(id) = &q.entity
        && !crate::tools::speaker_counts::visible_people(root, p, q.facet.as_deref())
            .map_err(failed)?
            .contains_key(id)
    {
        return Err(missing());
    }
    let mut seen = BTreeSet::new();
    let body_days = crate::body_source::BodyDayEntries::default();
    for page in 0..10 {
        check(ctx)?;
        let response = search_connection_with_admissions(
            root,
            &boundary,
            &req,
            today,
            possible.admission(),
            crate::body_source::body_entry_admission(
                root,
                p,
                Default::default(),
                body_days.clone(),
            ),
            None,
        )
        .map_err(failed)?;
        b.partial |= !response.coverage_complete
            || response.degraded.is_some()
            || (!photos && !response.speech_transcripts_indexed);
        let more = response.results.len() >= req.limit;
        let relevance = response.order == solstone_core_indexer_query::Order::Relevance;
        for hit in response.results {
            check(ctx)?;
            let m = hit.metadata;
            let path = &m.path;
            let day = &m.day;
            req.start_after = Some(solstone_core_indexer_query::ConnectionStartAfter {
                day: day.clone(),
                path: path.clone(),
                idx: m.idx,
                score_bits: relevance.then(|| hit.score.to_bits()),
            });
            if day < &q.from || day > &q.to || solstone_core_time::parse_day(day).is_none() {
                continue;
            }
            let class = classify_source(root, path, Some(&m.stream), &decl);
            if !boundary.allows_classification(root, &class)
                || !crate::source_release::check_indexed_source_release(root, path)
            {
                b.partial |= crate::may_see::told_of_unread(p)
                    && crate::source_release::cant_be_opened(root, path);
                continue;
            }
            let category =
                solstone_core_format::content::kinds::agent_indexed_permission(Some(root), path);
            if photos {
                if category != Some(Photos)
                    || !photo_picture::is_photo_description(path)
                    || !seen.insert(path.clone())
                {
                    continue;
                }
                let parts: Vec<_> = path.trim_start_matches("chronicle/").split('/').collect();
                let [d, stream, segment, ..] = parts.as_slice() else {
                    continue;
                };
                if *d != day
                    || !crate::source_release::check_segment_transcript_release(
                        root, day, stream, segment,
                    )
                {
                    continue;
                }
                if *stream == "photos"
                    && photo_observation::library_photo_is_private(
                        &root.join(crate::source_release::segment_rel_dir(day, stream, segment)),
                    )
                {
                    continue;
                }
                if let Some(id) = &q.entity
                    && !photo_observation::read_or_project_photo_observation(
                        root, day, stream, segment,
                    )
                    .is_some_and(|obs| obs.faces.iter().any(|f| &f.entity_id == id))
                {
                    continue;
                }
                let Some(raw) = crate::activity_admit::read_contained_source(root, path) else {
                    continue;
                };
                let text = String::from_utf8_lossy(&raw);
                let title = match photo_picture::photo_preview_from_document(&text, 240) {
                    photo_picture::PhotoDocumentPreview::Description(s) => s,
                    _ => String::new(),
                };
                if q.q.is_some() && !live_match(root, path, &raw, m.idx, &hit.text, false) {
                    b.partial = true;
                    continue;
                }
                let clock = photo_picture::photo_clock_info(root, path);
                let version = photo_picture::photo_version(root, path);
                b.push(Row::new(json!({"day":iso(day)?,"title":title,"time":clock.time,"facet_ids":class.facet_ids,"has_thumb":version.is_some()})).day(day).source(Source::Photo(path.clone(),version)));
                continue;
            }
            let mut text = hit.text;
            let kind = match category {
                Some(Notes) => "notes",
                Some(Calendar) => "calendar",
                Some(Documents) => "documents",
                Some(Messages) => "messages",
                Some(Transcripts)
                    if solstone_core_format::content::is_audio_transcript_path(path) =>
                {
                    let Some(dir) = dispatch::speech_segment_dir(root, path) else {
                        continue;
                    };
                    let Some(line) = speech.resolve_line(
                        root,
                        path,
                        m.idx,
                        &text,
                        voices.as_ref(),
                        possible.labels(&dir).as_ref(),
                    ) else {
                        continue;
                    };
                    text = line.text;
                    "transcripts"
                }
                Some(Facets) if crate::experiences::parse_experience_path(path).is_some() => {
                    let Some((record, _, _, _)) =
                        crate::experiences::live_experience_for_indexed_hit(root, p, path, m.idx)
                    else {
                        continue;
                    };
                    text = experience_text(&record);
                    "experiences"
                }
                _ => continue,
            };
            let Some(live) = crate::activity_admit::read_contained_source(root, path) else {
                continue;
            };
            if matches!(kind, "notes" | "documents" | "messages" | "calendar")
                && !live_match(root, path, &live, m.idx, &text, kind == "calendar")
            {
                b.partial = true;
                continue;
            }
            let proof = digest(&(
                path,
                m.idx,
                hit.row_id,
                Sha256::digest(&live).to_vec(),
                &text,
            ))?;
            let snippet: String = text.chars().take(240).collect();
            let mut row = Row::new(json!({"day":iso(day)?,"snippet":snippet,"kind":kind})).day(day);
            row.proof = Some(proof);
            b.push(row);
        }
        if !more {
            break;
        }
        if page == 9 {
            b.partial = true
        }
    }
    Ok(b)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Media {
    #[serde(rename = "ref")]
    reference: String,
    variant: Option<String>,
    display: Option<String>,
    offset_ms: Option<u32>,
    byte_offset: Option<usize>,
    max_bytes: Option<usize>,
}

pub(super) fn media(ctx: &Context<'_>, params: &Map<String, Value>) -> Read<Value> {
    let req: Media =
        serde_json::from_value(Value::Object(params.clone())).map_err(|_| invalid())?;
    let ticket = reference(ctx, &req.reference)?;
    let row = resolve(ctx, &ticket)?;
    if req.variant.as_deref().is_some_and(|v| v != "thumb")
        || req.byte_offset.unwrap_or(0) != 0
        || req.offset_ms.is_some()
        || req.display.is_some()
        || row.source.is_none()
    {
        return Ok(json!({"state":"unsupported","eof":true}));
    }
    let root = ctx.journal_root;
    let raw = match row.source.ok_or_else(missing)? {
        Source::Photo(path, Some(_)) => photo_picture::read_photo(root, &path),
        Source::Photo(_, None) => None,
        Source::Person(None) => None,
        Source::Person(Some((folder, facet, hash))) => directory::chosen(root, &folder, &facet)
            .and_then(|(actual, bytes)| (actual == hash).then_some(bytes)),
        Source::Screen {
            day,
            stream,
            segment,
            offset,
            display,
            version,
        } => {
            let path = crate::source_release::segment_rel_dir(&day, &stream, &segment);
            let dir = crate::screen_picture::open(root, Path::new(&path)).ok_or_else(missing)?;
            let name = std::ffi::OsStr::new(&display);
            dir.read_versioned(name, |file, actual| {
                if actual != version || (ctx.cancelled)() {
                    return None;
                }
                if display.starts_with("screenshot_screen.")
                    && solstone_core_segment::is_screenshots_stream(root, &stream)
                {
                    use std::io::Read as _;
                    let mut bytes = Vec::new();
                    file.take(64 * 1024 * 1024 + 1)
                        .read_to_end(&mut bytes)
                        .ok()?;
                    return (bytes.len() <= 64 * 1024 * 1024).then_some(bytes);
                }
                let (_, frame) = solstone_core_grab::frame_at_bounded(
                    file.try_clone().ok()?,
                    offset,
                    ctx.cancelled.clone(),
                )
                .ok()??;
                let mut encoded = vec![];
                image::codecs::jpeg::JpegEncoder::new(&mut encoded)
                    .encode_image(&frame)
                    .ok()?;
                Some(encoded)
            })
            .map_err(|_| missing())?
        }
    };
    let limit = req
        .max_bytes
        .unwrap_or(MAX_THUMBNAIL_RAW_BYTES)
        .min(MAX_THUMBNAIL_RAW_BYTES);
    let picture = raw.and_then(|bytes| encode_jpeg_within(&bytes, limit));
    resolve(ctx, &ticket)?;
    let Some((bytes, width, height)) = picture else {
        return Ok(json!({"state":"unavailable","eof":true}));
    };
    Ok(
        json!({"state":"ok","mime":"image/jpeg","width":width,"height":height,"served":"thumb","bytes_b64":STANDARD.encode(&bytes),"total_bytes":bytes.len(),"eof":true}),
    )
}

pub(super) fn encode_jpeg_within(bytes: &[u8], limit: usize) -> Option<(Vec<u8>, u32, u32)> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    if decoder.total_bytes() > 128 * 1024 * 1024 {
        return None;
    }
    let orientation = decoder.orientation().ok();
    let mut image = image::DynamicImage::from_decoder(decoder).ok()?;
    if let Some(o) = orientation {
        image.apply_orientation(o)
    }
    for (edge, quality) in [
        (320, 78),
        (320, 62),
        (256, 60),
        (192, 54),
        (128, 46),
        (64, 40),
    ] {
        if image.width().max(image.height()) > edge {
            image = image.thumbnail(edge, edge)
        }
        let mut jpeg = vec![];
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, quality)
            .encode_image(&image.to_rgb8())
            .ok()?;
        if jpeg.len() <= limit {
            return Some((jpeg, image.width(), image.height()));
        }
    }
    None
}

/// The narrative text of an Experience, without its `locations[]`.
fn experience_text(record: &solstone_core_facets::ExperienceRecord) -> String {
    let mut parts = Vec::new();
    if !record.title.trim().is_empty() {
        parts.push(record.title.trim());
    }
    if !record.summary.trim().is_empty() {
        parts.push(record.summary.trim());
    }
    for m in &record.moments {
        if !m.summary.trim().is_empty() {
            parts.push(m.summary.trim());
        }
    }
    parts.join(" ")
}
