// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner view of a single recording. Only this view attaches playback links.
use serde_json::{Value, json};
use solstone_core_segment::glow::{Glow, output};
use std::{fs, path::Path};

pub(super) fn detail(dir: &Path, day: &str, stream: &str, key: &str, glow: &Glow) -> Value {
    let mut items = vec![];
    let mut audio = false;
    let mut camera = false;
    for item in &glow.media {
        let raw = dir.join(&item.file);
        let url = raw.is_file().then(|| {
            format!(
                "/app/transcripts/api/serve_file/{day}/{stream}/{key}/{}",
                item.file
            )
        });
        let voice = item.kind == "voice";
        audio |= voice;
        camera |= !voice;
        let file = output(&raw);
        let contents = fs::symlink_metadata(&file)
            .ok()
            .filter(|m| m.is_file())
            .and_then(|_| fs::read_to_string(&file).ok())
            .unwrap_or_default();
        let mut rows = contents
            .lines()
            .filter_map(|row| serde_json::from_str::<Value>(row).ok());
        let header = rows.next().unwrap_or_default();
        let record = &header["_solstone_processing"];
        let status = match record["state"].as_str() {
            Some("analyzed") => "analyzed",
            Some("empty") => "empty",
            Some("failed") => "failed",
            _ => "pending",
        };
        let at = item.at_ms;
        let mut lines = 0;
        if status == "analyzed" {
            for row in rows {
                let Some(text) = row["text"].as_str().filter(|s| !s.trim().is_empty()) else {
                    continue;
                };
                if voice {
                    let seek = solstone_core_segment::glow::seek_ms(&row);
                    items.push(json!({"modality":"voice","owner":true,"at_ms":at.saturating_add(seek),"text":text,"audio_url":url,"seek_ms":seek,"state":status}));
                } else {
                    items.push(json!({"modality":"frame","lens":item.kind,"at_ms":at,"description":text,"image_url":url,"state":status}));
                }
                lines += 1;
            }
        }
        if lines == 0 {
            let status = if status == "analyzed" {
                "failed"
            } else {
                status
            };
            items.push(if voice{json!({"modality":"voice","owner":true,"at_ms":at,"audio_url":url,"seek_ms":0,"state":status})}
          else{json!({"modality":"frame","lens":item.kind,"at_ms":at,"image_url":url,"state":status})});
        }
    }
    if let Some(at) = glow.text_at_ms
        && !glow.text.is_empty()
    {
        items.push(json!({"modality":"typed","owner":true,"at_ms":at,"text":glow.text}));
    }
    items.sort_by_key(|row| row["at_ms"].as_u64());
    json!({"segment_key":key,"kind":"glow","stream":stream,"day":day,
     "glow":{"id":glow.id,"opened_at":glow.opened_at,"duration_ms":glow.duration_ms,"items":items},
     "parts":{"audio":audio,"camera_frames":camera,"typed_words":!glow.text.is_empty()},
     "taught_voice":solstone_core_speaker_resolve::glow::taught_voice(dir,glow),"taught_face":solstone_core_entity::faceprints::glow::taught_face(dir,glow),
     "chunks":[],"audio_file":null,"video_files":[],"image_files":[],"md_files":[],"data_state":{"glow":"available"}})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glow_orders_clips_and_preserves_readings_after_expiry() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let glow: Glow = serde_json::from_value(json!({
            "source":"glow","owner":true,"id":"test","opened_at":"2026-11-10T00:00:00.000+00:00",
            "duration_ms":74000,"text":"final","typing_ms":[[5,69000]],"text_at_ms":69000,
            "media":[{"kind":"voice","file":"glow-2.gwav","at_ms":69000},
                {"kind":"rear","file":"glow-1.gframe","at_ms":500},
                {"kind":"voice","file":"glow-0.gwav","at_ms":0}]
        }))
        .unwrap();
        fs::write(dir.join("glow-2.gtext"),"{\"_solstone_processing\":{\"state\":\"analyzed\"}}\n{\"timing\":{\"start\":2.0,\"end\":2.8},\"text\":\"spoken\"}").unwrap();
        fs::write(
            dir.join("glow-1.gtext"),
            "{\"_solstone_processing\":{\"state\":\"analyzed\"}}\n{\"text\":\"river\"}",
        )
        .unwrap();
        fs::write(
            dir.join("glow-0.gtext"),
            "{\"_solstone_processing\":{\"state\":\"empty\"}}",
        )
        .unwrap();
        fs::write(dir.join("glow-2.gwav"), b"fixture").unwrap();
        let view = || detail(dir, "20261110", "phone", "000000_74", &glow);
        let value = view();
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
        assert_eq!(value["glow"]["items"][3]["text"], "spoken");
        assert!(value["glow"]["items"][3]["audio_url"].is_null());
    }
}
