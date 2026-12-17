// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner view of a single recording. Only this view attaches playback links.
use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_segment::glow::{Glow, output};
use solstone_core_system_health::DataState;
use std::{fs, path::Path};

pub(crate) fn processing_reason_code(
    dir: &Path,
    glow: &Glow,
    folded_state: DataState,
    item_states: &[DataState],
) -> Option<String> {
    if !crate::segment::reason_code_explains(folded_state.as_str()) {
        return None;
    }
    glow.media
        .iter()
        .zip(item_states.iter().copied())
        .filter(|(_, state)| *state == folded_state)
        .find_map(|(item, _)| {
            let file = output(dir.join(&item.file));
            if !fs::symlink_metadata(&file)
                .ok()
                .is_some_and(|meta| meta.file_type().is_file())
            {
                return None;
            }
            let record = solstone_core_processing_record::read_processing_record_header(&file)?;
            crate::segment::record_reason_code(&record)
        })
}

pub(super) fn detail(
    root: &Path,
    dir: &Path,
    day: &str,
    stream: &str,
    key: &str,
    glow: &Glow,
    now: Timestamp,
) -> Value {
    let original = glow;
    let glow = &original.analysis();
    let runs = original.voice_runs();
    let legacy = std::cell::OnceCell::new();
    let mut items = vec![];
    let mut item_states = Vec::with_capacity(glow.media.len());
    let mut audio = false;
    let mut camera = false;
    for item in &glow.media {
        let raw = dir.join(&item.file);
        let voice = item.kind == "voice";
        let group = runs.iter().position(|r| r[0].file == item.file);
        let joined = group.filter(|&i| runs[i].len() > 1);
        let continues = group.and_then(|i| {
            let next = runs.get(i + 1)?.first()?;
            original.continuous(runs[i].last()?, next).then(|| {
                format!(
                    "/app/transcripts/api/serve_file/{day}/{stream}/{key}/{}",
                    next.file
                )
            })
        });
        let item_state = solstone_core_system_health::glow_item_data_state(dir, item, now);
        let url = fs::symlink_metadata(&raw)
            .ok()
            .is_some_and(|meta| meta.file_type().is_file())
            .then_some(())
            .filter(|_| {
                !item.recording
                    || item_state != DataState::FailedFinal
                    || solstone_core_segment::glow::input(&raw).is_some()
            })
            .filter(|_| {
                joined.is_none() || solstone_core_segment::glow::runs::voice_run(&raw).is_some()
            })
            .map(|_| {
                format!(
                    "/app/transcripts/api/serve_file/{day}/{stream}/{key}/{}",
                    item.file
                )
            });
        audio |= voice;
        camera |= !voice;
        let status = match item_state {
            DataState::Analyzed => "analyzed",
            DataState::Empty => "empty",
            DataState::Failed | DataState::FailedFinal => "failed",
            DataState::Pending | DataState::Analyzing | DataState::Purged | DataState::Absent => {
                "pending"
            }
        };
        let at = item.at_ms;
        let mut lines = 0;
        if item_state == DataState::Analyzed {
            let file = output(&raw);
            let contents = fs::symlink_metadata(&file)
                .ok()
                .filter(|m| m.file_type().is_file())
                .and_then(|_| fs::read_to_string(&file).ok())
                .unwrap_or_default();
            for row in contents
                .lines()
                .skip(1)
                .filter_map(|row| serde_json::from_str::<Value>(row).ok())
            {
                let Some(text) = row["text"].as_str().filter(|s| !s.trim().is_empty()) else {
                    continue;
                };
                if voice {
                    let seek = solstone_core_segment::glow::seek_ms(&row);
                    items.push(json!({"modality":"voice","owner":true,"at_ms":at.saturating_add(seek),"text":text,"audio_url":url,"continues":continues,"seek_ms":seek,"state":status}));
                } else {
                    items.push(json!({"modality":"frame","lens":item.kind,"at_ms":at,"description":text,"image_url":url,"state":status}));
                }
                lines += 1;
            }
        }
        let effective_state = if lines == 0 && item_state == DataState::Analyzed {
            DataState::FailedFinal
        } else {
            item_state
        };
        item_states.push(effective_state);
        if lines == 0
            && let Some(i) = joined
        {
            let stop = runs.get(i + 1).map_or(u64::MAX, |next| next[0].at_ms);
            for line in
                legacy.get_or_init(|| solstone_core_segment::glow::lines(dir).unwrap_or_default())
            {
                if line.channel == "owner spoke" && (at..stop).contains(&line.at_ms) {
                    items.push(json!({"modality":"voice","owner":true,"at_ms":line.at_ms,"text":line.text,"audio_url":url,"continues":continues,"seek_ms":line.at_ms-at,"state":status}));
                    lines += 1;
                }
            }
        }
        if lines == 0 {
            let status = if status == "analyzed" {
                "failed"
            } else {
                status
            };
            items.push(if voice {
                json!({"modality":"voice","owner":true,"at_ms":at,"audio_url":url,"continues":continues,"seek_ms":0,"state":status})
            } else {
                json!({"modality":"frame","lens":item.kind,"at_ms":at,"image_url":url,"state":status})
            });
        }
    }
    if let Some(at) = glow.text_at_ms
        && !glow.text.is_empty()
    {
        items.push(json!({"modality":"typed","owner":true,"at_ms":at,"text":glow.text}));
    }
    items.sort_by_key(|row| row["at_ms"].as_u64());
    let owner_zone = solstone_core_journal_config::owner_zone(root);
    let capture_zone = crate::capture_zone::capture_zone_view(
        day,
        key,
        solstone_core_callosum::read_reported_zone(root, dir),
        &owner_zone,
    );
    let folded_state = solstone_core_system_health::fold_glow_item_states(glow, &item_states);
    let mut payload = json!({"segment_key":key,"kind":"glow","stream":stream,"day":day,
     "capture_zone":capture_zone,
     "glow":{"id":glow.id,"opened_at":glow.opened_at,"duration_ms":glow.duration_ms,"items":items},
     "parts":{"audio":audio,"camera_frames":camera,"typed_words":!glow.text.is_empty()},
     "taught_voice":solstone_core_speaker_resolve::glow::taught_voice(dir,original),"taught_face":solstone_core_entity::faceprints::glow::taught_face(dir,glow),
     "chunks":[],"audio_file":null,"video_files":[],"image_files":[],"md_files":[],"data_state":{"glow":folded_state.as_str()}});
    if let Some(code) = processing_reason_code(dir, glow, folded_state, &item_states) {
        payload["processing_reason_code"] = json!({"glow": code});
    }
    payload
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_processing_record::vocab;

    fn write_owner_timezone(root: &Path, timezone: &str) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            json!({"identity": {"timezone": timezone}}).to_string(),
        )
        .unwrap();
    }

    fn write_gtext(dir: &Path, name: &str, record: Value, body: Option<&str>) {
        let header = json!({"_solstone_processing": record}).to_string();
        let mut content = format!("{header}\n");
        if let Some(line) = body {
            content.push_str(line);
            content.push('\n');
        }
        fs::write(dir.join(name), content).unwrap();
    }

    fn write_ingest_event(dir: &Path, day: &str, stream: &str, key: &str, meta: Value) {
        let event = json!({
            "record_type": "device_ingest",
            "record_version": 1,
            "outcome": "accepted",
            "protocol_version": 3,
            "cid": "cid-glow-test",
            "source": "glow",
            "stream": stream,
            "day": day,
            "segment": key,
            "files": [],
            "meta": meta,
        });
        fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
    }

    fn make_glow(text: &str, media: Value) -> Glow {
        serde_json::from_value(json!({
            "source": "glow",
            "owner": true,
            "id": "test",
            "opened_at": "2026-12-12T14:30:00.000-07:00",
            "duration_ms": 60000,
            "text": text,
            "typing_ms": [],
            "text_at_ms": (!text.is_empty()).then_some(1000),
            "media": media,
        }))
        .unwrap()
    }

    #[test]
    fn glow_orders_clips_and_preserves_readings_after_expiry() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        write_owner_timezone(root, "America/Denver");
        let dir = root.join("chronicle/20261110/phone/000000_74");
        fs::create_dir_all(&dir).unwrap();
        let glow: Glow = serde_json::from_value(json!({
            "source":"glow","owner":true,"id":"test","opened_at":"2026-11-10T00:00:00.000+00:00",
            "duration_ms":74000,"text":"final","typing_ms":[[5,69000]],"text_at_ms":69000,
            "media":[{"kind":"voice","file":"glow-2.gwav","at_ms":69000},
                {"kind":"rear","file":"glow-1.gframe","at_ms":500},
                {"kind":"voice","file":"glow-0.gwav","at_ms":0}]
        }))
        .unwrap();
        fs::write(dir.join("glow-2.gwav"), b"fixture").unwrap();
        write_gtext(
            &dir,
            "glow-2.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_ANALYZED,
                "input_size": b"fixture".len() as u64,
            }),
            Some(r#"{"timing":{"start":2.0,"end":2.8},"text":"spoken"}"#),
        );
        write_gtext(
            &dir,
            "glow-1.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_DEPICT,
                "state": vocab::STATE_ANALYZED,
                "input_size": 12,
            }),
            Some(r#"{"text":"river"}"#),
        );
        write_gtext(
            &dir,
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_EMPTY,
                "input_size": 10,
            }),
            None,
        );
        let now = Timestamp::from_second(1_760_000_000).unwrap();
        let view = || detail(root, &dir, "20261110", "phone", "000000_74", &glow, now);
        let value = view();
        assert_eq!(value["data_state"], json!({"glow": "analyzed"}));
        assert!(value["capture_zone"].is_null());
        let items = &value["glow"]["items"];
        assert_eq!(items[0]["state"], "empty");
        assert_eq!(items[1]["description"], "river");
        assert_eq!(items[2]["text"], "final");
        assert_eq!(items[3]["at_ms"], 71000);
        assert_eq!(items[3]["seek_ms"], 2000);
        assert!(
            items[3]["audio_url"]
                .as_str()
                .unwrap()
                .ends_with("glow-2.gwav")
        );
        fs::remove_file(dir.join("glow-2.gwav")).unwrap();
        let value = view();
        assert_eq!(value["data_state"], json!({"glow": "analyzed"}));
        assert_eq!(value["glow"]["items"][3]["text"], "spoken");
        assert!(value["glow"]["items"][3]["audio_url"].is_null());
    }

    #[test]
    fn glow_detail_reads_capture_zone_from_events_jsonl() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        write_owner_timezone(root, "America/Denver");
        let dir = root.join("chronicle/20261212/phone/143000_60");
        fs::create_dir_all(&dir).unwrap();
        let glow = make_glow("typed note", json!([]));
        let now = Timestamp::from_second(1_760_000_000).unwrap();

        // No events.jsonl -> capture_zone is null.
        let none = detail(root, &dir, "20261212", "phone", "143000_60", &glow, now);
        assert!(none["capture_zone"].is_null());

        // IANA tz preserves place label ("Tokyo").
        write_ingest_event(
            &dir,
            "20261212",
            "phone",
            "143000_60",
            json!({"tz": "Asia/Tokyo", "utc_offset_seconds": 32400}),
        );
        let tokyo = detail(root, &dir, "20261212", "phone", "143000_60", &glow, now);
        assert_eq!(
            tokyo["capture_zone"],
            json!({
                "tz": "Asia/Tokyo",
                "utc_offset_seconds": 32400,
                "label": "Tokyo",
                "differs": true,
            })
        );

        // Offset-only matching winter America/Denver (-07:00) -> differs: false.
        write_ingest_event(
            &dir,
            "20261212",
            "phone",
            "143000_60",
            json!({"utc_offset_seconds": -25200}),
        );
        let matching = detail(root, &dir, "20261212", "phone", "143000_60", &glow, now);
        assert_eq!(
            matching["capture_zone"],
            json!({
                "tz": null,
                "utc_offset_seconds": -25200,
                "label": "UTC-7",
                "differs": false,
            })
        );

        // Same offset-only event when owner timezone is Asia/Tokyo -> differs: true.
        write_owner_timezone(root, "Asia/Tokyo");
        let differing = detail(root, &dir, "20261212", "phone", "143000_60", &glow, now);
        assert_eq!(
            differing["capture_zone"],
            json!({
                "tz": null,
                "utc_offset_seconds": -25200,
                "label": "UTC-7",
                "differs": true,
            })
        );

        // Empty meta -> null.
        write_ingest_event(&dir, "20261212", "phone", "143000_60", json!({}));
        let empty_meta = detail(root, &dir, "20261212", "phone", "143000_60", &glow, now);
        assert!(empty_meta["capture_zone"].is_null());
    }

    #[test]
    fn glow_detail_derives_real_data_state_and_aligns_item_states() {
        let now = Timestamp::now();
        let make_root = || {
            let temp = tempfile::tempdir().unwrap();
            write_owner_timezone(temp.path(), "America/Denver");
            let dir = temp.path().join("chronicle/20261212/phone/143000_60");
            fs::create_dir_all(&dir).unwrap();
            (temp, dir)
        };
        let voice_glow = make_glow(
            "",
            json!([{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}]),
        );

        // 1. Typing-only -> analyzed.
        let (temp, dir) = make_root();
        let typed = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &make_glow("thought", json!([])),
            now,
        );
        assert_eq!(typed["data_state"], json!({"glow": "analyzed"}));
        assert!(typed.get("processing_reason_code").is_none());

        // 2. Pending raw -> both item and data_state pending.
        let (temp, dir) = make_root();
        fs::write(dir.join("glow-0.gwav"), b"raw-audio").unwrap();
        let pending = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(pending["data_state"], json!({"glow": "pending"}));
        assert!(pending.get("processing_reason_code").is_none());
        assert_eq!(pending["glow"]["items"][0]["state"], "pending");

        // 3. Active .analyzing_glow -> data_state analyzing, item pending.
        fs::write(dir.join(".analyzing_glow"), b"{}").unwrap();
        let analyzing = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(analyzing["data_state"], json!({"glow": "analyzing"}));
        assert_eq!(analyzing["glow"]["items"][0]["state"], "pending");

        // 4. Corrupt .analyzing_glow -> BOTH data_state and item failed (no poll spin).
        fs::write(dir.join(".analyzing_glow"), b"{corrupt").unwrap();
        let corrupt = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(corrupt["data_state"], json!({"glow": "failed"}));
        assert_eq!(corrupt["glow"]["items"][0]["state"], "failed");
        fs::remove_file(dir.join(".analyzing_glow")).unwrap();

        // 5. Stale failed .gtext with mismatched input_size -> BOTH item and data_state pending.
        write_gtext(
            &dir,
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": "decode_transient",
                "attempts": 1,
                "input_size": 9999,
            }),
            None,
        );
        let stale_failed = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(stale_failed["data_state"], json!({"glow": "pending"}));
        assert_eq!(stale_failed["glow"]["items"][0]["state"], "pending");

        // 6. Matching retryable failure -> failed; exhausted failure -> failed_final.
        write_gtext(
            &dir,
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": "decode_transient",
                "attempts": 1,
                "input_size": b"raw-audio".len() as u64,
            }),
            None,
        );
        let failed = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(failed["data_state"], json!({"glow": "failed"}));
        assert_eq!(
            failed["processing_reason_code"],
            json!({"glow": "decode_transient"})
        );
        assert_eq!(failed["glow"]["items"][0]["state"], "failed");

        write_gtext(
            &dir,
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_FAILED,
                "reason_code": vocab::REASON_CORRUPT_INPUT,
                "attempts": 3,
                "input_size": b"raw-audio".len() as u64,
            }),
            None,
        );
        let failed_final = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(failed_final["data_state"], json!({"glow": "failed_final"}));
        assert_eq!(
            failed_final["processing_reason_code"],
            json!({"glow": "corrupt_input"})
        );
        assert_eq!(failed_final["glow"]["items"][0]["state"], "failed");

        // Day-list attach_processing_reason_codes emits the same glow reason_code for failed_final
        // when glow-dev is enabled (and stays dark when disabled).
        use sha2::{Digest, Sha256};
        let glow_id = "12345678-abcd-4abc-8def-113456789012";
        let glow_bytes = json!({
            "source": "glow",
            "owner": true,
            "id": glow_id,
            "opened_at": "2026-12-12T14:30:00.000-07:00",
            "duration_ms": 60000,
            "text": "",
            "typing_ms": [],
            "text_at_ms": null,
            "media": [{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}],
        })
        .to_string();
        fs::write(dir.join("glow.json"), &glow_bytes).unwrap();
        let received_dir = temp.path().join("config/glow/received");
        fs::create_dir_all(&received_dir).unwrap();
        fs::write(
            received_dir.join(glow_id),
            json!({
                "day": "20261212",
                "key": "143000_60",
                "stream": "phone",
                "done": true,
                "cid": "cid-glow-test",
            })
            .to_string(),
        )
        .unwrap();
        let event = json!({
            "record_type": "device_ingest",
            "record_version": 1,
            "outcome": "accepted",
            "protocol_version": 3,
            "cid": "cid-glow-test",
            "source": "glow",
            "stream": "phone",
            "day": "20261212",
            "segment": "143000_60",
            "files": [{
                "written": "glow.json",
                "size": glow_bytes.len(),
                "sha256": format!("{:x}", Sha256::digest(glow_bytes.as_bytes())),
            }],
            "meta": {},
        });
        fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
        let mut day_segments = vec![crate::attach::TranscriptSegment {
            key: "143000_60".to_owned(),
            stream: "phone".to_owned(),
            stream_layout: "chronicle",
            start: "14:30".to_owned(),
            end: "14:31".to_owned(),
            types: vec!["glow".to_owned()],
            data_state: std::collections::BTreeMap::from([(
                "glow".to_owned(),
                "failed_final".to_owned(),
            )]),
            think: None,
            item: None,
            conversation_items: Vec::new(),
            processing_reason_code: std::collections::BTreeMap::new(),
            folder: None,
            social_item: None,
        }];
        crate::attach::attach_processing_reason_codes(
            temp.path(),
            "20261212",
            now,
            &mut day_segments,
        );
        if solstone_core_format::GLOW_ENABLED {
            assert_eq!(
                day_segments[0]
                    .processing_reason_code
                    .get("glow")
                    .map(String::as_str),
                Some("corrupt_input")
            );
        } else {
            assert!(day_segments[0].processing_reason_code.is_empty());
        }

        // 7. Header-only analyzed .gtext (zero text rows) -> BOTH item failed & data_state failed_final.
        write_gtext(
            &dir,
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_ANALYZED,
                "input_size": b"raw-audio".len() as u64,
            }),
            None,
        );
        let zero_lines = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(zero_lines["data_state"], json!({"glow": "failed_final"}));
        assert_eq!(zero_lines["glow"]["items"][0]["state"], "failed");

        // 8. All-empty media: empty without text, analyzed with text.
        write_gtext(
            &dir,
            "glow-0.gtext",
            json!({
                "schema": vocab::SCHEMA,
                "handler": vocab::HANDLER_TRANSCRIBE,
                "state": vocab::STATE_EMPTY,
                "input_size": b"raw-audio".len() as u64,
            }),
            None,
        );
        let empty_only = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(empty_only["data_state"], json!({"glow": "empty"}));
        assert_eq!(empty_only["glow"]["items"][0]["state"], "empty");

        let empty_plus_typed = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &make_glow(
                "typed wins",
                json!([{"kind": "voice", "file": "glow-0.gwav", "at_ms": 0}]),
            ),
            now,
        );
        assert_eq!(empty_plus_typed["data_state"], json!({"glow": "analyzed"}));

        // 9. Missing raw + absent .gtext -> url null, item failed, data_state failed_final.
        let (temp, dir) = make_root();
        let missing = detail(
            temp.path(),
            &dir,
            "20261212",
            "phone",
            "143000_60",
            &voice_glow,
            now,
        );
        assert_eq!(missing["data_state"], json!({"glow": "failed_final"}));
        assert_eq!(missing["glow"]["items"][0]["state"], "failed");
        assert!(missing["glow"]["items"][0]["audio_url"].is_null());

        // 10. Unix symlink raw -> url null, item failed, data_state failed_final.
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = tempfile::tempdir().unwrap();
            let target = outside.path().join("outside.gwav");
            fs::write(&target, b"outside-secret").unwrap();
            let (temp, dir) = make_root();
            symlink(&target, dir.join("glow-0.gwav")).unwrap();
            write_gtext(
                &dir,
                "glow-0.gtext",
                json!({
                    "schema": vocab::SCHEMA,
                    "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_ANALYZED,
                    "input_size": b"outside-secret".len() as u64,
                }),
                Some(r#"{"text":"must not read"}"#),
            );
            let sym = detail(
                temp.path(),
                &dir,
                "20261212",
                "phone",
                "143000_60",
                &voice_glow,
                now,
            );
            assert_eq!(sym["data_state"], json!({"glow": "failed_final"}));
            assert_eq!(sym["glow"]["items"][0]["state"], "failed");
            assert!(sym["glow"]["items"][0]["audio_url"].is_null());
        }
    }
}
