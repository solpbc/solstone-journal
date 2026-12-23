// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use solstone_core_tiles::{
    RegistryStore, TileHandleCodec, TileOrigin, TileSessionTable,
    envelope::{DenyAllRecordResolver, dispatch_raw_message},
    manifest::*,
};

#[cfg(feature = "glow-dev")]
mod glow_tests;

fn with_journal(f: impl FnOnce(&Context<'_>)) {
    let journal = crate::may_see_tests::journal();
    let root = journal.path();
    let bytes = include_bytes!("../../../../../contracts/tiles/journal-v1/v1.tile");
    assert_eq!(
        format!("{:x}", Sha256::digest(bytes)),
        "6beb5384c1fac71355faa64ddf3fe037e6d7846f3dae34688adb73203a094172"
    );
    let pkg = validate_car_package(bytes, 1024 * 1024).unwrap();
    let tile = RegistryStore::new(root)
        .import_owner_package(
            pkg,
            TileOrigin::OwnerFile {
                filename_hint: None,
            },
            false,
            false,
            1,
        )
        .unwrap()
        .record;
    let sess = TileSessionTable::new()
        .open(root, &tile.tile_id, 1)
        .unwrap();
    let codec = TileHandleCodec::ephemeral().unwrap();
    f(&Context {
        journal_root: root,
        session: &sess,
        codec: &codec,
        cancelled: std::sync::Arc::new(|| false),
        now: "2026-12-11T12:00:00Z".parse().unwrap(),
    });
}
fn call(ctx: &Context<'_>, op: &str, params: Value) -> Value {
    let request = json!({"id":"\u{1}".repeat(128),"proto":"solstone.journal.tile","v":1,"op":op,"params":params});
    let reply = dispatch_raw_message(
        &serde_json::to_vec(&request).unwrap(),
        ctx,
        &Journal,
        &DenyAllRecordResolver,
    )
    .unwrap()
    .tile_reply;
    if op != "journal.v1.media" {
        assert!(size(&reply).unwrap() <= DEFAULT_PAGE_BYTES)
    }
    reply
}
fn get(ctx: &Context<'_>, op: &str, p: Value) -> Value {
    let v = call(ctx, &format!("journal.v1.{op}"), p);
    assert_eq!(v["ok"], true, "{op}: {v}");
    v["result"].clone()
}

#[test]
fn live_vectors() {
    with_journal(|ctx| {
        let golden: Vec<Value> = serde_json::from_str(include_str!(
            "../../../../../contracts/tiles/journal-v1/vectors.json"
        ))
        .unwrap();
        let golden: Vec<_> = golden
            .into_iter()
            .filter(|row| cfg!(feature = "glow-dev") || row["op"] != "journal.v1.glows")
            .collect();
        assert_eq!(golden.len(), OPS.len());
        let d = json!({"from":"2026-10-10","to":"2026-10-10"});
        for (op, expected) in OPS.iter().zip(golden) {
            let name = op.strip_prefix("journal.v1.").unwrap();
            #[cfg(feature = "glow-dev")]
            if name == "glows" {
                glow_tests::seed(ctx.journal_root, "Bring the sketchbook.", true);
            }
            let mut p = match name {
                "facets" | "entities" => json!({}),
                "entity" | "media" => {
                    json!({"ref":get(ctx,"entities",json!({}))["items"][0]["ref"]})
                }
                _ => d.clone(),
            };
            if name == "activityRollup" {
                p["group_by"] = json!("day")
            }
            if name == "search" {
                p["q"] = json!("standup")
            }
            let result = get(ctx, name, p.clone());
            let mut actual = json!({"op":op,"params":p,"result":result});
            let contract = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../contracts/tiles/journal-v1")
                .join(format!("{name}.schema.json"));
            let schema: Value = serde_json::from_slice(&std::fs::read(contract).unwrap()).unwrap();
            let validator = jsonschema::validator_for(&schema).unwrap();
            validator.validate(&actual).unwrap();
            let mut invalid = actual.clone();
            invalid["params"]["raw"] = json!(true);
            assert!(!validator.is_valid(&invalid));
            replace_tokens(&mut actual);
            assert_eq!(actual, expected);
        }
    });
}

#[test]
fn glows_discovery_matches_dispatch() {
    with_journal(|ctx| {
        let name = "journal.v1.glows";
        let ready = call(ctx, "sys.discover", json!({}));
        let capabilities = &ready["result"]["capabilities"];
        assert_eq!(
            capabilities["ops"]
                .as_array()
                .unwrap()
                .contains(&json!(name)),
            cfg!(feature = "glow-dev")
        );
        let reply = call(ctx, name, json!({"from":"2026-10-10","to":"2026-10-10"}));
        if cfg!(feature = "glow-dev") {
            assert_eq!(capabilities["features"][name], "available");
            assert_eq!(reply["result"]["coverage"], "no_data");
        } else {
            assert!(capabilities["features"].get(name).is_none());
            assert_eq!(reply["error"]["code"], "not_available");
        }
    });
}

#[test]
fn continuations_and_handles() {
    with_journal(|ctx| {
        let mut p = json!({"from":"2026-10-10","to":"2026-10-10","limit":1});
        let first = get(ctx, "transcriptLines", p.clone());
        assert_eq!(first["has_more"], true, "{first}");
        let h = first["items"][0]["open_handle"].as_str().unwrap();
        assert!(Journal.record(ctx, h).is_some());
        let cursor = &first["next_cursor"];
        assert!(Journal.record(ctx, cursor.as_str().unwrap()).is_none());
        assert!(reference(ctx, h).is_err());
        p["cursor"] = cursor.clone();
        assert_ne!(
            first["items"][0]["text"],
            get(ctx, "transcriptLines", p.clone())["items"][0]["text"]
        );
        let mut other = ctx.session.clone();
        other.session_id.push('x');
        let ctx2 = Context {
            session: &other,
            cancelled: ctx.cancelled.clone(),
            ..*ctx
        };
        assert!(Journal.record(&ctx2, h).is_none());
        assert_eq!(
            call(&ctx2, "journal.v1.transcriptLines", p.clone())["error"]["code"],
            "expired_continuation"
        );
        let target = Journal.record(ctx, h).unwrap();
        let Target::Recording {
            day,
            stream,
            segment,
            ..
        } = target
        else {
            panic!()
        };
        std::fs::remove_file(
            ctx.journal_root
                .join(crate::source_release::segment_rel_dir(
                    &day, &stream, &segment,
                ))
                .join("audio.jsonl"),
        )
        .unwrap();
        assert!(Journal.record(ctx, h).is_none());
        assert_eq!(
            call(ctx, "journal.v1.transcriptLines", p)["error"]["code"],
            "expired_continuation"
        );
    });
}
#[test]
fn escaped_byte_limit_and_admission() {
    with_journal(|ctx| {
        let path = ctx.journal_root.join("facets/health/facet.json");
        let mut v: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        v["description"] = json!("漢🪨\"\\\n".repeat(10000));
        std::fs::write(path, v.to_string()).unwrap();
        let result = get(ctx, "facets", json!({}));
        assert_eq!(result["items"][0]["truncated"], true);
        assert_eq!(result["coverage"], "partial");
        for params in [
            json!({"from":"2026-10-11","to":"2026-10-10"}),
            json!({"from":"2026-10-10","to":"2026-12-12"}),
            json!({"from":"2026-10-10","to":"2026-10-10","raw":true}),
        ] {
            assert_eq!(
                call(ctx, "journal.v1.activities", params)["error"]["code"],
                "invalid"
            );
        }
    });
}

fn replace_tokens(v: &mut Value) {
    match v {
        Value::Array(items) => items.iter_mut().for_each(replace_tokens),
        Value::Object(map) => {
            for (key, value) in map {
                if matches!(
                    key.as_str(),
                    "ref" | "open_handle" | "latest_open_handle" | "screen_ref" | "next_cursor"
                ) {
                    assert!(value.as_str().unwrap().len() > 32);
                    *value = json!(format!("@{key}"));
                } else {
                    replace_tokens(value)
                }
            }
        }
        _ => {}
    }
}
#[test]
fn live_photo_and_surviving_day() {
    with_journal(|ctx| {
        let d = ctx
            .journal_root
            .join("chronicle/20261010/import.image/130000_300");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("stream.json"), "{}").unwrap();
        std::fs::write(d.join("image_transcript.md"), "A blue square").unwrap();
        let img = image::RgbImage::from_fn(512, 512, |x, y| {
            image::Rgb([(x * y) as u8, (x * 57 + y * 21) as u8, (x ^ y) as u8])
        });
        img.save(d.join("original.jpg")).unwrap();
        let report =
            solstone_core_indexer_store::scan::scan_journal(ctx.journal_root, true).unwrap();
        assert_eq!(report.failed, 0);
        let params = json!({"from":"2026-10-10","to":"2026-10-10"});
        let photos = get(ctx, "photos", params.clone());
        assert_eq!(photos["returned"], 1, "{photos}");
        let item = &photos["items"][0];
        let h = item["open_handle"].as_str().unwrap();
        assert!(matches!(Journal.record(ctx, h), Some(Target::Day { .. })));
        let reference = &item["ref"];
        assert!(Journal.record(ctx, reference.as_str().unwrap()).is_none());
        let media = get(ctx, "media", json!({"ref":reference,"max_bytes":16000}));
        let bytes = STANDARD
            .decode(media["bytes_b64"].as_str().unwrap())
            .unwrap();
        assert!(bytes.len() <= 16000 && media["eof"] == true);
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert!(decoded.width() <= 320 && decoded.height() <= 320);
        for variant in ["full", "audio"] {
            assert_eq!(
                get(ctx, "media", json!({"ref":reference,"variant":variant}))["state"],
                "unsupported"
            )
        }
        std::fs::remove_file(d.join("image_transcript.md")).unwrap();
        assert!(Journal.record(ctx, h).is_none());
        assert_eq!(
            call(ctx, "journal.v1.media", json!({"ref":reference}))["error"]["code"],
            "not_available"
        );
        assert_eq!(get(ctx, "photos", params.clone())["returned"], 0);
        assert_ne!(get(ctx, "transcriptLines", params)["returned"], 0);
    });
}

#[test]
fn independent_read_permits_and_closed_session() {
    with_journal(|ctx| {
        let permits: Vec<_> = (0..4).map(|_| ctx.session.begin_read().unwrap()).collect();
        assert!(ctx.session.begin_read().is_none());
        let mut sessions = TileSessionTable::new();
        let other = sessions
            .open(ctx.journal_root, &ctx.session.tile_id, 1000)
            .unwrap();
        let permit = other.begin_read().unwrap();
        sessions.close(&other.session_id);
        assert!(
            sessions
                .verify_live(ctx.journal_root, &other.session_id, 1001)
                .is_err()
        );
        drop(permit);
        drop(permits);
        assert!(ctx.session.begin_read().is_some());
    });
}
#[test]
fn equal_search_hits_do_not_share_authority() {
    with_journal(|ctx| {
        let base = ctx.journal_root.join("chronicle/20261010/desk");
        let text = "sameword";
        for name in ["130000_300", "140000_300"] {
            let dir = base.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("audio.jsonl"),
                format!(
                    "{}\n{}\n",
                    json!({"source":"recording"}),
                    json!({"start":"00:00:01","text":text})
                ),
            )
            .unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(ctx.journal_root, true).unwrap();
        let r = get(
            ctx,
            "search",
            json!({"q":text,"from":"2026-10-10","to":"2026-10-10"}),
        );
        assert_eq!(r["returned"], 2);
        let live = || {
            r["items"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|v| {
                    Journal
                        .record(ctx, v["open_handle"].as_str().unwrap())
                        .is_some()
                })
                .count()
        };
        assert_eq!(live(), 2);
        std::fs::remove_file(base.join("140000_300/audio.jsonl")).unwrap();
        assert_eq!(live(), 1);
    });
}
#[test]
fn participants_and_identity_filters_use_the_same_admission() {
    with_journal(|ctx| {
        let root = ctx.journal_root;
        for id in ["friend", "retired"] {
            let path = root.join("entities").join(id);
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(
                path.join("entity.json"),
                json!({"id":id,"name":"Alice Example","type":"Person","blocked":id=="retired"})
                    .to_string(),
            )
            .unwrap();
            let link = root.join("facets/work/entities").join(id);
            std::fs::create_dir_all(&link).unwrap();
            std::fs::write(
                link.join("entity.json"),
                json!({"entity_id":id}).to_string(),
            )
            .unwrap();
        }
        let record = json!({"title":"Gathering","id":"gathering","activity":"meeting","stream":"desk","segments":["110000_300"],"created_at":2,"participation":[{"name":"Alice Example","entity_id":"alice","role":"attendee"},{"name":"Alice Example","entity_id":"friend","role":"heard"},{"name":"Private","entity_id":"retired","role":"attendee"},{"name":"Missing","entity_id":"missing","role":"heard"}]});
        std::fs::write(
            root.join("facets/work/activities/20261010.jsonl"),
            format!("{record}\n"),
        )
        .unwrap();
        let mut p = json!({"from":"2026-10-10","to":"2026-10-10","entity":"friend"});
        let r = get(ctx, "activities", p.clone());
        assert_eq!(r["returned"], 1);
        assert_eq!(r["items"][0]["participant_ids"], json!(["alice", "friend"]));
        assert_eq!(
            r["items"][0]["participants"],
            json!(["Alice Example", "Alice Example"])
        );
        p["entity"] = json!("retired");
        assert_eq!(get(ctx, "activities", p)["returned"], 0);
        let co = get(
            ctx,
            "coPresence",
            json!({"from":"2026-10-10","to":"2026-10-10"}),
        );
        assert_eq!(co["people"].as_array().unwrap().len(), 2, "{co}");
        assert_eq!(co["edges"][0]["activities"], 1);
    });
}

#[test]
fn live_notes_survive_only_while_the_same_content_exists() {
    use std::fs;
    with_journal(|ctx| {
        let root = ctx.journal_root;
        let notes = root.join("facets/work/entities/alice/observations.jsonl");
        fs::write(
            &notes,
            "{\"content\":\"current\"}\n{\"content\":\"obsolete\"}\n",
        )
        .unwrap();
        let base = root.join("chronicle/20261010/import.text");
        for name in ["130000_300", "140000_300"] {
            let d = base.join(name);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join("note_transcript.md"), "cobalt tide").unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        let person = get(ctx, "entities", json!({"q":"alice"}));
        let detail = || get(ctx, "entity", json!({"ref":person["items"][0]["ref"]}));
        let find = || {
            get(
                ctx,
                "search",
                json!({"from":"2026-10-10","to":"2026-10-10","q":"cobalt"}),
            )
        };
        assert_eq!(detail()["notes_page"]["returned"], 2);
        assert_eq!(find()["returned"], 2);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |mode| {
                let one = base.join("140000_300");
                fs::set_permissions(one, fs::Permissions::from_mode(mode)).unwrap();
            };
            assert_eq!(find()["coverage"], "exact");
            mode(0o000);
            let part = find();
            mode(0o755);
            assert_eq!(
                (&part["returned"], &part["coverage"]),
                (&json!(1), &json!("partial"))
            );
        }
        fs::write(&notes, "{\"content\":\"current\"}\n").unwrap();
        fs::write(base.join("130000_300/note_transcript.md"), "replacement").unwrap();
        let r = detail();
        assert_eq!(r["notes_page"]["returned"], 1);
        assert!(!r.to_string().contains("obsolete"));
        assert_eq!(find()["returned"], 1);
        fs::remove_file(&notes).unwrap();
        assert_eq!(detail()["notes_page"]["returned"], 0);
    });
}

#[test]
fn wake_day_keeps_source_sleep_stages_and_visit() {
    use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows};
    use std::fs;
    with_journal(|ctx| {
        let root = ctx.journal_root;
        let window = root.join("chronicle/20261009/import.apple_health/230000_3600");
        fs::create_dir_all(&window).unwrap();
        let start = "2026-10-09 23:40:00 -0600";
        let mid = "2026-10-10 00:10:00 -0600";
        let end = "2026-10-10 00:15:00 -0600";
        let mut rows = vec![];
        for (id, label, a, z) in [
            ("night", "sleep", start, end),
            ("stage1", "asleep core", start, mid),
            ("stage2", "asleep unspecified", mid, end),
        ] {
            let mut r = BodyRow::new(
                if id == "night" {
                    RowKind::Experience
                } else {
                    RowKind::Stage
                },
                id.into(),
                "apple_health",
                "HKCategoryTypeIdentifierSleepAnalysis",
                label.into(),
            );
            if id == "night" {
                r.experience = Some("sleep".into())
            } else {
                r.of = Some("night".into())
            }
            r.start = Some(a.into());
            r.end = Some(z.into());
            r.by = Some("Second Watch".into());
            rows.push(r);
        }
        fs::write(window.join("body.jsonl"), encode_rows(&rows)).unwrap();
        fs::write(window.join("stream.json"), "{}").unwrap();
        let range = json!({"from":"2026-10-10","to":"2026-10-10"});
        let day = get(ctx, "bodyDays", range.clone());
        let night = &day["items"][0]["nights"][0];
        assert_eq!(night["recorded_by"], "Second Watch", "{day}");
        assert_eq!(
            night["stages_seconds"],
            json!({"core":1800,"unspecified":300})
        );
        let body = window.join("body.jsonl");
        let mut damaged = fs::read(&body).unwrap();
        damaged.extend_from_slice(b"\n{bad\n\xff\n");
        fs::write(body, damaged).unwrap();
        let mixed = get(ctx, "bodyDays", range.clone());
        assert_eq!(mixed["coverage"], "partial", "{mixed}");
        assert_eq!(&mixed["items"][0]["nights"][0], night);
        let d = root.join("chronicle/20261010/phone_mobile-segment/070000_300");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("location.jsonl"),concat!(
            r#"{"accuracy":"full","fix_count":0,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#,"\n",
            r#"{"arrival":"2026-10-10T13:00:00Z","departure":"2026-10-10T14:00:00Z","h_acc":40,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#,"\n"
        )).unwrap();
        solstone_core_location::reconcile_journal(
            root,
            &mut solstone_core_location::Reconciler::default(),
        )
        .unwrap();
        assert_eq!(get(ctx, "places", range)["returned"], 1);
    });
}

/// A stay is a row on each day it covers and one visit, though a page of seven
/// days ends inside it.
#[test]
fn a_stay_over_several_nights_is_one_visit() {
    use std::fs;
    with_journal(|ctx| {
        let root = ctx.journal_root;
        for (segment, ends) in [
            (
                "20261009/phone_mobile-segment/120000_300",
                ("2026-10-05T18:00:00Z", "2026-10-09T18:00:00Z"),
            ),
            (
                "20261010/phone_mobile-segment/120000_300",
                ("2026-10-10T17:00:00Z", "2026-10-10T18:00:00Z"),
            ),
        ] {
            let dir = root.join("chronicle").join(segment);
            fs::create_dir_all(&dir).unwrap();
            let line = json!({"arrival":ends.0,"departure":ends.1,"h_acc":40,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"});
            fs::write(dir.join("location.jsonl"), format!(
                "{}\n{line}\n",
                r#"{"accuracy":"full","fix_count":0,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#
            )).unwrap();
        }
        solstone_core_location::reconcile_journal(
            root,
            &mut solstone_core_location::Reconciler::default(),
        )
        .unwrap();
        let params = json!({"from":"2026-10-01","to":"2026-10-10"});
        let result = get(ctx, "places", params.clone());
        let ends: Vec<_> = (result["items"].as_array().unwrap().iter())
            .map(|row| {
                let text = |field: &str| row[field].as_str().unwrap_or_default().to_owned();
                (text("day"), text("start_day"), text("end_day"))
            })
            .collect();
        let row =
            |day: &str, start: &str, end: &str| (day.to_owned(), start.to_owned(), end.to_owned());
        let mut expected = vec![
            row("2026-10-05", "", "2026-10-09"),
            row("2026-10-06", "2026-10-05", "2026-10-09"),
            row("2026-10-07", "2026-10-05", "2026-10-09"),
            row("2026-10-08", "2026-10-05", "2026-10-09"),
            row("2026-10-09", "2026-10-05", ""),
            row("2026-10-10", "", ""),
        ];
        let mut ends = ends;
        ends.sort();
        expected.sort();
        assert_eq!(ends, expected);
        let places = result["places"].as_array().unwrap();
        assert_eq!(places.len(), 1, "{result}");
        assert_eq!(places[0]["visits"], 2);
        let schema: Value = serde_json::from_str(include_str!(
            "../../../../../contracts/tiles/journal-v1/places.schema.json"
        ))
        .unwrap();
        let actual = json!({"op":"journal.v1.places","params":params,"result":result});
        jsonschema::validator_for(&schema)
            .unwrap()
            .validate(&actual)
            .unwrap();
    });
}

#[test]
fn reader_cancellation_and_paired_truncation() {
    with_journal(|ctx| {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let cancel = move || count.fetch_add(1, Ordering::Relaxed) >= 3;
        let stopped = Context {
            cancelled: std::sync::Arc::new(cancel),
            ..*ctx
        };
        let r = call(
            &stopped,
            "journal.v1.coPresence",
            json!({"from":"2026-10-01","to":"2026-10-10"}),
        );
        assert_eq!(r["error"]["code"], "temporary_failure");
        assert!(calls.load(Ordering::Relaxed) >= 4);
        let mut item = json!({"participants":["Alice","Bob"],"participant_ids":["a","b"]});
        assert!(shorten(&mut item));
        assert_eq!(item["participants"], json!(["Alice"]));
        assert_eq!(item["participant_ids"], json!(["a"]));
    });
}

#[test]
fn thumbnail_sources_have_live_authority() {
    use solstone_core_entity::faceprints as fp;
    use std::fs;
    const DAY: &str = "20261010";
    const STREAM: &str = "desk";
    with_journal(|ctx| {
        let root = ctx.journal_root;
        let config = root.join("config/journal.json");
        fs::write(&config, r#"{"faces":{"enabled":true}}"#).unwrap();
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
            .encode_image(&image::RgbImage::from_pixel(
                200,
                200,
                image::Rgb([30, 60, 90]),
            ))
            .unwrap();
        let encoder = fp::Encoder {
            id: "synthetic".into(),
            sha256: "0".repeat(64),
            width: 128,
        };
        let faces: Vec<_> = (0..5)
            .map(|i| {
                let mut embedding = vec![0.; 128];
                embedding[0] = 0.8;
                embedding[i + 1] = 0.6;
                let key = fp::FaceKey {
                    day: DAY.into(),
                    stream: STREAM.into(),
                    stream_layout: "named".into(),
                    segment_key: format!("{i:06}_300"),
                    source_name: "screen.webm".into(),
                    frame_id: i as u64,
                    face_idx: 0,
                };
                let crop = format!(
                    "{}-crops/{i}-0-test.jpg",
                    fp::accumulation::source_prefix("screen.webm")
                );
                let path = fp::crop_path(root, &key, &crop).unwrap();
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, &jpeg).unwrap();
                fp::Face {
                    embedding,
                    metadata: fp::Metadata {
                        schema_version: 1,
                        key,
                        activities: BTreeSet::new(),
                        source: fp::Source::Anchored,
                        label_text: None,
                        quality: i as f32 / 10.,
                        det_score: 1.,
                        face_w: 100.,
                        category: "meeting".into(),
                        crop: Some(crop),
                        added_at: "now".into(),
                        rejected: false,
                    },
                }
            })
            .collect();
        let coordinate = json!(["work", DAY, "beta-photo"]).to_string();
        fp::reconcile(
            root,
            &coordinate,
            &encoder,
            &std::collections::BTreeMap::from([("alice".into(), faces.clone())]),
        )
        .unwrap();
        fp::choose(root, "alice", &faces[4].metadata.key).unwrap();

        let projection = fp::entity_directory(root, "alice").unwrap().join(fp::PHOTO);
        fs::remove_file(&projection).unwrap();
        let alice = get(ctx, "entities", json!({"q":"alice"}));
        let person = &alice["items"][0]["ref"];
        assert_eq!(
            get(ctx, "media", json!({"ref":person}))["state"],
            "ok",
            "{alice}"
        );
        assert!(!projection.exists());
        fp::choose(root, "alice", &faces[3].metadata.key).unwrap();
        assert_ne!(
            call(ctx, "journal.v1.media", json!({"ref":person}))["result"]["state"],
            "ok"
        );
        let changed = get(ctx, "entities", json!({"q":"alice"}));
        let person = &changed["items"][0]["ref"];
        assert_eq!(get(ctx, "media", json!({"ref":person}))["state"], "ok");
        fs::write(&config, r#"{"faces":{"enabled":false}}"#).unwrap();
        assert_ne!(
            call(ctx, "journal.v1.media", json!({"ref":person}))["result"]["state"],
            "ok"
        );
        fs::write(&config, r#"{"faces":{"enabled":true}}"#).unwrap();
        assert_eq!(get(ctx, "media", json!({"ref":person}))["state"], "ok");
        let record = json!({"title":"Gathering","id":"gathering","activity":"meeting","stream":"desk","segments":["110000_300"],"created_at":2,"participation":[{"name":"Alice Example","entity_id":"alice","role":"attendee"}]});
        fs::write(
            root.join("facets/work/activities/20261010.jsonl"),
            format!("{record}\n"),
        )
        .unwrap();
        let roster_photo = || {
            get(
                ctx,
                "coPresence",
                json!({"from":"2026-10-10","to":"2026-10-10"}),
            )["people"][0]["has_photo"]
                .clone()
        };
        assert_eq!(roster_photo(), true);
        let removed = root.join(fp::segment_relative(&faces[3].metadata.key).unwrap());
        fs::write(removed.join("tombstone.json"), "{}").unwrap();
        assert_eq!(roster_photo(), false);
        assert_ne!(
            call(ctx, "journal.v1.media", json!({"ref":person}))["result"]["state"],
            "ok"
        );
        assert_eq!(
            get(ctx, "entities", json!({"q":"alice"}))["items"][0]["has_photo"],
            false
        );
        fp::choose(root, "alice", &faces[4].metadata.key).unwrap();
        assert_eq!(roster_photo(), true);
        let sibling = get(ctx, "entities", json!({"q":"alice"}));
        assert_eq!(
            get(ctx, "media", json!({"ref":sibling["items"][0]["ref"]}))["state"],
            "ok"
        );
        let mut stream: Value =
            serde_json::from_slice(&fs::read(root.join("streams/phone_calendar.json")).unwrap())
                .unwrap();
        stream["source"] = json!("screenshots");
        stream["name"] = json!("desk");
        fs::write(root.join("streams/desk.json"), stream.to_string()).unwrap();
        let d = root.join("chronicle/20261010/desk/090000_300");
        fs::write(
            d.join("audio.jsonl"),
            format!(
                "{}\n{}\n",
                json!({"source":"recording"}),
                json!({"start":"09:00:02","text":"screen"})
            ),
        )
        .unwrap();
        let frame = d.join("screenshot_screen.jpg");
        fs::write(&frame, &jpeg).unwrap();
        assert!(indexed::encode_jpeg_within(&jpeg, 45056).is_some());
        let sof = jpeg.windows(2).position(|b| b == [0xff, 0xc0]).unwrap();
        jpeg[sof + 5..sof + 9].copy_from_slice(&[0x4e, 0x20, 0x4e, 0x20]);
        assert!(indexed::encode_jpeg_within(&jpeg, 45056).is_none());
        assert!(
            solstone_core_grab::frame_at_bounded(
                tempfile::tempfile().unwrap(),
                0,
                std::sync::Arc::new(|| true)
            )
            .unwrap()
            .is_none()
        );
        let r = get(
            ctx,
            "transcriptLines",
            json!({"from":"2026-10-10","to":"2026-10-10"}),
        );
        let screen = &r["items"][0]["screen_ref"];
        assert!(screen.is_string());
        assert_eq!(get(ctx, "media", json!({"ref":screen}))["state"], "ok");
        fs::remove_file(&frame).unwrap();
        assert_eq!(
            call(ctx, "journal.v1.media", json!({"ref":screen}))["error"]["code"],
            "not_available"
        );
    });
}
