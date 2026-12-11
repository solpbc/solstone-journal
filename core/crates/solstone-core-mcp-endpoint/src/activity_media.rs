// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Fail-closed MCP projection of live-resolved, kind- and facet-scope-checked
//! activity media links onto existing `solstone://media/*` resource routes.
//!
//! Raw `media` and `media_corrections` are unconditionally stripped on the wire
//! by `clean_activity_record_for_wire_with_owner`. An agent sees a link only when:
//! 1. The referenced still resolves live against disk with matching `source_sha256`
//!    (not trashed, replaced, `library_photo_is_private`, or `category_ignored`).
//! 2. The connection grants the still's own category:
//!    - `photo` -> `AdmittedCategory::Photos`
//!    - `screenshot` -> `AdmittedCategory::ScreenText` AND `AdmittedCategory::Screenshots`
//! 3. The still's own segment facets satisfy the connection's scope (`ChosenFacets`
//!    via `live_allows` or `may_see::segment_scope == Some(true)`).
//! 4. The existing `resources/read` route can actually serve bytes for this still
//!    (e.g., `image_transcript.md` / `screenshot_transcript.md` exists on disk, or
//!    device screenshot stream is bound to `source == "screenshots"`).
//!
//! When zero links are admissible, callers omit the `"media"` key completely (zero
//! hidden-count hint). When `clock.trusted == false` (`upload_fallback`), `captured_at`
//! is omitted so an upload clock is never presented as capture time.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_facets::{
    ActivityMediaCache, ActivityMediaCorrectionAction, read_activity_media_corrections,
    read_activity_media_links, sort_activity_media_links,
};
use solstone_core_indexer_query::AdmittedCategory;
use solstone_core_segment::visual_still::{VisualStillKind, VisualStillResolution};

use crate::dispatch::{DispatchPrincipal, boundary, codec, live_allows, segment_reference};
use crate::permissions::ConnectionReadSnapshot;
use crate::references::{EntryReference, ReferenceTarget, SegmentReference};

/// Project grant-checked, live-resolved media handles for one admitted activity record.
pub(crate) fn project_activity_media(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    record: &Map<String, Value>,
    cache: &mut ActivityMediaCache,
) -> Vec<Value> {
    let allow_photos = snapshot.categories.contains(&AdmittedCategory::Photos);
    let allow_screenshots = snapshot.categories.contains(&AdmittedCategory::ScreenText)
        && snapshot.categories.contains(&AdmittedCategory::Screenshots);
    if !allow_photos && !allow_screenshots {
        return Vec::new();
    }

    let mut links = read_activity_media_links(record);
    if links.is_empty() {
        return Vec::new();
    }
    sort_activity_media_links(&mut links);

    let removed_keys: BTreeSet<_> = read_activity_media_corrections(record)
        .into_iter()
        .filter(|c| c.action == ActivityMediaCorrectionAction::Removed)
        .map(|c| c.key)
        .collect();

    let query_boundary = boundary(snapshot, None, None);
    let mut seen_keys = BTreeSet::new();
    let mut seen_shas = BTreeSet::new();
    let mut projected = Vec::new();

    for link in links {
        if solstone_core_format::content::segment_items::social_stream(&link.r#ref.stream)
            && !snapshot.categories.contains(&AdmittedCategory::Social)
        {
            continue;
        }
        let key = link.r#ref.key();
        if removed_keys.contains(&key) || !seen_keys.insert(key.clone()) {
            continue;
        }
        match link.r#ref.kind {
            VisualStillKind::Photo if !allow_photos => continue,
            VisualStillKind::Screenshot if !allow_screenshots => continue,
            _ => {}
        }

        let VisualStillResolution::Live(obs) = cache.resolve(journal_root, &link.r#ref).clone()
        else {
            continue;
        };
        if let Some(sha) = obs.r#ref.source_sha256.as_ref()
            && !seen_shas.insert(sha.clone())
        {
            continue;
        }

        let (reference, resource_uri) = match obs.r#ref.kind {
            VisualStillKind::Photo => {
                if !obs.has_description_md {
                    continue;
                }
                let entry_path = format!(
                    "{}/{}/{}/image_transcript.md",
                    obs.r#ref.day, obs.r#ref.stream, obs.r#ref.segment
                );
                if !live_allows(
                    journal_root,
                    &query_boundary,
                    &entry_path,
                    Some(&obs.r#ref.stream),
                ) {
                    continue;
                }
                if !crate::source_release::check_indexed_source_release(journal_root, &entry_path) {
                    continue;
                }
                let Ok(token) = codec().mint(
                    principal.connection,
                    snapshot.generation,
                    ReferenceTarget::Entry(EntryReference {
                        day: obs.r#ref.day.clone(),
                        stream: obs.r#ref.stream.clone(),
                        path: entry_path,
                        idx: 0,
                        row_id: 0,
                        activity_proof: None,
                        record_identity: None,
                        markdown_fingerprint: None,
                        source_digest: None,
                        byte_offset: None,
                    }),
                ) else {
                    continue;
                };
                let uri = format!("solstone://media/entry/{token}");
                (token, uri)
            }
            VisualStillKind::Screenshot if obs.r#ref.stream == "import.image" => {
                if !obs.has_description_md {
                    continue;
                }
                let entry_path = format!(
                    "{}/{}/{}/screenshot_transcript.md",
                    obs.r#ref.day, obs.r#ref.stream, obs.r#ref.segment
                );
                if !live_allows(
                    journal_root,
                    &query_boundary,
                    &entry_path,
                    Some(&obs.r#ref.stream),
                ) {
                    continue;
                }
                if !crate::source_release::check_indexed_source_release(journal_root, &entry_path) {
                    continue;
                }
                let Ok(token) = codec().mint(
                    principal.connection,
                    snapshot.generation,
                    ReferenceTarget::Entry(EntryReference {
                        day: obs.r#ref.day.clone(),
                        stream: obs.r#ref.stream.clone(),
                        path: entry_path,
                        idx: 0,
                        row_id: 0,
                        activity_proof: None,
                        record_identity: None,
                        markdown_fingerprint: None,
                        source_digest: None,
                        byte_offset: None,
                    }),
                ) else {
                    continue;
                };
                let uri = format!("solstone://media/entry/{token}");
                (token, uri)
            }
            VisualStillKind::Screenshot => {
                // `screen_picture::moment` serves screenshot bytes only when the stream is bound
                // to the `screenshots` source (`source == "screenshots"`). Never emit a dead URI.
                if !obs.bound_screenshots_source {
                    continue;
                }
                if crate::may_see::segment_scope(
                    journal_root,
                    snapshot,
                    &obs.r#ref.day,
                    &obs.r#ref.stream,
                    &obs.r#ref.segment,
                ) != Some(true)
                {
                    continue;
                }
                if !crate::source_release::check_segment_transcript_release(
                    journal_root,
                    &obs.r#ref.day,
                    &obs.r#ref.stream,
                    &obs.r#ref.segment,
                ) {
                    continue;
                }
                let Ok(token) = segment_reference(
                    journal_root,
                    principal,
                    snapshot,
                    SegmentReference {
                        day: obs.r#ref.day.clone(),
                        stream: obs.r#ref.stream.clone(),
                        segment: obs.r#ref.segment.clone(),
                        version: 0,
                        source_index: None,
                        byte_offset: None,
                        statement_ordinal: None,
                        message: None,
                    },
                ) else {
                    continue;
                };
                let uri = format!("solstone://media/screen/{token}?offset_ms=0");
                (token, uri)
            }
        };

        let mut item = Map::new();
        item.insert("kind".to_owned(), json!(obs.r#ref.kind.as_str()));
        item.insert("relation".to_owned(), json!(link.relation.as_str()));
        if obs.clock.trusted
            && let Some(iso) = obs.clock.captured_at_iso.as_deref()
        {
            item.insert("captured_at".to_owned(), json!(iso));
        }
        item.insert("reference".to_owned(), json!(reference));
        item.insert("resource_uri".to_owned(), json!(resource_uri));
        projected.push(Value::Object(item));
    }

    projected
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Cursor;

    use sha2::{Digest, Sha256};
    use solstone_core_indexer_query::ConnectionScope;
    use solstone_core_segment::photo_observation::{
        AttributedText, PHOTO_OBSERVATION_SCHEMA, PhotoObservation, PhotoObservationSource,
        PhotoObservationState, PhotoObservationTime, PhotoTimePrecision, PhotoTimeProvenance,
        write_photo_observation,
    };

    use crate::permissions::{ConnectionReadSnapshot, PermissionStore, ReadPermission, ReadScope};
    use crate::resources::{
        ParsedResourceUri, ResourceError, dispatch_authenticated_resource_read, parse_resource_uri,
    };

    fn tiny_png() -> Vec<u8> {
        let img = image::RgbImage::from_pixel(4, 4, image::Rgb([180, 120, 60]));
        let mut out = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    fn tiny_jpg() -> Vec<u8> {
        let img = image::RgbImage::from_pixel(4, 4, image::Rgb([60, 120, 180]));
        let mut out = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Jpeg)
            .unwrap();
        out
    }

    fn snapshot_with(
        categories: impl IntoIterator<Item = AdmittedCategory>,
        scope: ConnectionScope,
    ) -> ConnectionReadSnapshot {
        ConnectionReadSnapshot {
            generation: 1,
            categories: categories.into_iter().collect(),
            scope,
            places_precision: None,
        }
    }

    #[test]
    fn mcp_activity_media_enforces_kind_scope_upload_fallback_and_roundtrips() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let day = "20261115";
        fs::create_dir_all(root.join("config")).unwrap();
        fs::create_dir_all(root.join("streams")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"},"facets":{"work":{"title":"Work"},"personal":{"title":"Personal"}}}"#,
        )
        .unwrap();
        fs::write(
            root.join("streams/screenshots.json"),
            r#"{"name":"screenshots","kind":"observer","host":null,"platform":null,"created_at":1780315200,"last_day":null,"last_segment":null,"seq":1,"source":"screenshots","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
        )
        .unwrap();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root, "personal", "Personal", "", "", "", None).unwrap();

        // 1. Work photo (trusted clock + image_transcript.md)
        let jpg = tiny_jpg();
        let jpg_sha = format!("{:x}", Sha256::digest(&jpg));
        let p_dir = root.join(format!("chronicle/{day}/photos/140500_1"));
        fs::create_dir_all(p_dir.join("talents")).unwrap();
        fs::write(p_dir.join("original.jpg"), &jpg).unwrap();
        fs::write(p_dir.join("image_transcript.md"), "# photo\n").unwrap();
        fs::write(p_dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
        fs::write(
            p_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            r#"{"status":"kept"}"#,
        )
        .unwrap();
        write_photo_observation(
            &p_dir,
            &PhotoObservation {
                schema: PHOTO_OBSERVATION_SCHEMA,
                observation_revision: 1,
                source: PhotoObservationSource {
                    day: day.into(),
                    stream: "photos".into(),
                    segment: "140500_1".into(),
                    artifact_selector: "original.jpg".into(),
                    source_sha256: Some(jpg_sha.clone()),
                    asset_id: None,
                    import_id: None,
                    original_filename: None,
                    retained_original_selector: None,
                    retained_original_sha256: None,
                },
                width: Some(4),
                height: Some(4),
                format: Some("jpeg".into()),
                time: PhotoObservationTime {
                    captured_at: Some("2026-11-15T14:05:00Z".into()),
                    placed_at: "2026-11-15T14:05:00".into(),
                    utc_offset_seconds: Some(0),
                    tz: None,
                    precision: PhotoTimePrecision::Second,
                    provenance: PhotoTimeProvenance::LibraryMetadata,
                    time_source: "capture".into(),
                },
                state: PhotoObservationState::Ready,
                state_reason: None,
                retry_count: 0,
                owner_caption: None,
                description: Some(AttributedText::model("board")),
                visible_text: None,
                belonging_class: None,
                faces: vec![],
                faces_checked: true,
                updated_at: "2026-11-15T14:05:02Z".into(),
            },
        )
        .unwrap();

        // 2. Personal photo (cross-facet under work-only ChosenFacets!)
        let p_priv = root.join(format!("chronicle/{day}/photos/140600_1"));
        fs::create_dir_all(p_priv.join("talents")).unwrap();
        let mut jpg2 = jpg.clone();
        jpg2.push(0);
        let jpg2_sha = format!("{:x}", Sha256::digest(&jpg2));
        fs::write(p_priv.join("original.jpg"), &jpg2).unwrap();
        fs::write(p_priv.join("image_transcript.md"), "# photo\n").unwrap();
        fs::write(
            p_priv.join("talents/facets.json"),
            r#"[{"facet":"personal"}]"#,
        )
        .unwrap();
        fs::write(
            p_priv.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            r#"{"status":"kept"}"#,
        )
        .unwrap();
        write_photo_observation(
            &p_priv,
            &PhotoObservation {
                schema: PHOTO_OBSERVATION_SCHEMA,
                observation_revision: 1,
                source: PhotoObservationSource {
                    day: day.into(),
                    stream: "photos".into(),
                    segment: "140600_1".into(),
                    artifact_selector: "original.jpg".into(),
                    source_sha256: Some(jpg2_sha.clone()),
                    asset_id: None,
                    import_id: None,
                    original_filename: None,
                    retained_original_selector: None,
                    retained_original_sha256: None,
                },
                width: Some(4),
                height: Some(4),
                format: Some("jpeg".into()),
                time: PhotoObservationTime {
                    captured_at: None,
                    placed_at: "2026-11-15T14:06:00".into(),
                    utc_offset_seconds: None,
                    tz: None,
                    precision: PhotoTimePrecision::Unknown,
                    provenance: PhotoTimeProvenance::UploadFallback,
                    time_source: "upload_fallback".into(),
                },
                state: PhotoObservationState::Ready,
                state_reason: None,
                retry_count: 0,
                owner_caption: Some(AttributedText::owner("receipt")),
                description: None,
                visible_text: None,
                belonging_class: None,
                faces: vec![],
                faces_checked: true,
                updated_at: "2026-11-15T14:06:02Z".into(),
            },
        )
        .unwrap();

        // 3. Work device screenshot bound to screenshots source.
        let png = tiny_png();
        let png_sha = format!("{:x}", Sha256::digest(&png));
        let s_dir = root.join(format!("chronicle/{day}/screenshots/140700_1"));
        fs::create_dir_all(s_dir.join("talents")).unwrap();
        fs::write(s_dir.join("screenshot_screen.png"), &png).unwrap();
        fs::write(s_dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
        fs::write(
            s_dir.join("ingest.json"),
            r#"{"cid":"dev","meta":{"screenshot":{"v":1,"captured_at":"2026-11-15T14:07:00Z","taken_from":"platform"}}}"#,
        )
        .unwrap();
        fs::write(
            s_dir.join("screenshot_screen.jsonl"),
            "{\"timestamp\":0.0,\"analysis\":{\"visual_description\":\"terminal\"}}\n",
        )
        .unwrap();

        let rec = json!({
            "id": "a1",
            "title": "sync",
            "media": [
                {"ref":{"day":day,"stream":"photos","segment":"140500_1","kind":"photo","artifact_selector":"original.jpg","source_sha256":jpg_sha,"observation_revision":1},"relation":"artifact_shown","origin":"auto_talent","evidence":[],"rank":1,"policy_version":"activity-media-v1","packet_fingerprint":"f","linked_at":"2026-11-15T15:00:00Z"},
                {"ref":{"day":day,"stream":"photos","segment":"140600_1","kind":"photo","artifact_selector":"original.jpg","source_sha256":jpg2_sha,"observation_revision":1},"relation":"material_reviewed","origin":"auto_talent","evidence":[],"rank":2,"policy_version":"activity-media-v1","packet_fingerprint":"f","linked_at":"2026-11-15T15:00:00Z"},
                {"ref":{"day":day,"stream":"screenshots","segment":"140700_1","kind":"screenshot","artifact_selector":"screenshot_screen.png","source_sha256":png_sha,"observation_revision":1},"relation":"artifact_shown","origin":"auto_talent","evidence":[],"rank":3,"policy_version":"activity-media-v1","packet_fingerprint":"f","linked_at":"2026-11-15T15:00:00Z"}
            ],
            "media_corrections": []
        })
        .as_object()
        .unwrap()
        .clone();

        // Raw fields stripped on wire cleaning.
        let cleaned =
            crate::tools::activities::clean_activity_record_for_wire_with_owner(rec.clone(), None);
        assert!(cleaned.get("media").is_none());
        assert!(cleaned.get("media_corrections").is_none());

        let principal = DispatchPrincipal {
            connection: "conn_test",
            agent_identity: "agent-test",
        };
        let mut cache = ActivityMediaCache::new();

        // Facets-only -> 0 media entries.
        let s_facets = snapshot_with([AdmittedCategory::Facets], ConnectionScope::WholeJournal);
        assert!(project_activity_media(root, principal, &s_facets, &rec, &mut cache).is_empty());

        // ScreenText without Screenshots -> 0 screenshots.
        let s_st = snapshot_with(
            [AdmittedCategory::Facets, AdmittedCategory::ScreenText],
            ConnectionScope::WholeJournal,
        );
        assert!(project_activity_media(root, principal, &s_st, &rec, &mut cache).is_empty());

        // Photos only (WholeJournal) -> 2 photos; upload_fallback photo MUST omit captured_at.
        let s_pho = snapshot_with(
            [AdmittedCategory::Facets, AdmittedCategory::Photos],
            ConnectionScope::WholeJournal,
        );
        let pho_out = project_activity_media(root, principal, &s_pho, &rec, &mut cache);
        assert_eq!(pho_out.len(), 2);
        assert!(pho_out[0].get("captured_at").is_some());
        assert!(pho_out[1].get("captured_at").is_none());

        // ChosenFacets("work") + Photos + ScreenText + Screenshots -> excludes personal photo.
        let work_id = solstone_core_facets::admit_activity_destination(root, "work").unwrap();
        let s_work = snapshot_with(
            [
                AdmittedCategory::Facets,
                AdmittedCategory::Photos,
                AdmittedCategory::ScreenText,
                AdmittedCategory::Screenshots,
            ],
            ConnectionScope::ChosenFacets {
                ids: std::collections::BTreeSet::from([work_id.clone()]),
            },
        );
        let work_out = project_activity_media(root, principal, &s_work, &rec, &mut cache);
        assert_eq!(work_out.len(), 2);
        let photo_uri = work_out[0]["resource_uri"].as_str().unwrap();
        let shot_uri = work_out[1]["resource_uri"].as_str().unwrap();
        assert!(photo_uri.starts_with("solstone://media/entry/"));
        assert!(shot_uri.ends_with("?offset_ms=0"));
        assert!(matches!(
            parse_resource_uri(photo_uri).unwrap(),
            ParsedResourceUri::Entry { .. }
        ));
        assert!(matches!(
            parse_resource_uri(shot_uri).unwrap(),
            ParsedResourceUri::Screen { offset_ms: 0, .. }
        ));

        // Round-trip both projected URIs through authenticated resources/read.
        PermissionStore::open(root)
            .set_permission(
                principal.connection,
                ReadPermission {
                    categories: vec![
                        "facets".to_owned(),
                        "photos".to_owned(),
                        "screen_text".to_owned(),
                        "screenshots".to_owned(),
                    ],
                    scope: ReadScope::Facets { ids: vec![work_id] },
                },
            )
            .unwrap();
        let now = jiff::Timestamp::now();
        let photo_res = dispatch_authenticated_resource_read(root, principal, photo_uri, now)
            .expect("photo resource_uri must round-trip under matching grant");
        assert!(!photo_res.bytes.is_empty());
        let shot_res = dispatch_authenticated_resource_read(root, principal, shot_uri, now)
            .expect("screenshot resource_uri must round-trip under matching grant");
        assert!(!shot_res.bytes.is_empty());

        // Revoking screenshots denies the already-issued screenshot URI.
        PermissionStore::open(root)
            .set_permission(
                principal.connection,
                ReadPermission {
                    categories: vec!["facets".to_owned(), "photos".to_owned()],
                    scope: ReadScope::WholeJournal,
                },
            )
            .unwrap();
        let denied = dispatch_authenticated_resource_read(root, principal, shot_uri, now);
        assert!(matches!(
            denied,
            Err(ResourceError::KindDenied(AdmittedCategory::Screenshots))
                | Err(ResourceError::KindDenied(AdmittedCategory::ScreenText))
                | Err(ResourceError::PermissionDenied(_))
        ));
    }
}
