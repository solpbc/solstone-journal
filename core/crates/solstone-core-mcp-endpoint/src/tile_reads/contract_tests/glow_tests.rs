// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use std::fs;
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

const OP: &str = "journal.v1.glows";
const ID: &str = "12345678-abcd-4abc-8def-113456789012";

fn dates() -> Value {
    json!({"from":"2026-10-10","to":"2026-10-10"})
}

pub(super) fn seed(root: &Path, typed: &str, voice: bool) -> PathBuf {
    let day = "20261010";
    let stream = "phone_glow";
    let key = "120000_60";
    let dir = root.join("chronicle").join(day).join(stream).join(key);
    let receipts = root.join("config/glow/received");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(&receipts).unwrap();
    let mut media = vec![json!({"kind":"front","file":"glow-1.gframe","at_ms":2000})];
    if voice {
        media.insert(0, json!({"kind":"voice","file":"glow-0.gwav","at_ms":0}));
    }
    let manifest = json!({
        "id":ID,"source":"glow","owner":true,"opened_at":"2026-10-10T12:00:00Z",
        "duration_ms":60000,"text":typed,"text_at_ms":3000,"typing_ms":[[2500,3000]],"media":media
    })
    .to_string();
    let mut files = vec![];
    let mut add = |name: &str, text: &str| {
        fs::write(dir.join(name), text).unwrap();
        files.push(
            json!({"written":name,"sha256":format!("{:x}",Sha256::digest(text)),"size":text.len()}),
        );
    };
    add("glow.json", &manifest);
    add("glow-1.gframe", "camera");
    let reading = |raw: &str, handler: &str, text: &str| {
        let path = dir.join(raw).with_extension("gtext");
        let header =
            json!({"raw":raw,"_solstone_processing":{"state":"analyzed","handler":handler}});
        fs::write(path, format!("{header}\n{}\n", json!({"text":text}))).unwrap();
    };
    if voice {
        add("glow-0.gwav", "audio");
        reading("glow-0.gwav", "transcribe", "I heard a skylark.");
    }
    reading("glow-1.gframe", "depict", "cameracaption");
    let event = json!({
        "record_type":"device_ingest","day":day,"stream":stream,"segment":key,
        "source":"glow","cid":"phone","files":files
    });
    fs::write(dir.join("events.jsonl"), event.to_string()).unwrap();
    fs::write(
        receipts.join(ID),
        json!({"day":day,"stream":stream,"key":key,"done":true,"cid":"phone"}).to_string(),
    )
    .unwrap();
    dir
}

#[test]
fn voice_coverage_and_camera_isolation() {
    with_journal(|ctx| {
        let root = ctx.journal_root;
        let read = || get(ctx, "glows", dates());
        let dir = seed(root, "", false);
        assert_eq!(
            solstone_core_segment::glow::lines(&dir).unwrap()[0].text,
            "cameracaption"
        );
        assert_eq!(read()["coverage"], "no_data");
        seed(root, "", true);
        let voice = dir.join("glow-0.gtext");
        let spoken = fs::read(&voice).unwrap();
        fs::remove_file(&voice).unwrap();
        assert_eq!(read()["coverage"], "partial");
        seed(root, "sketchbook", true);
        fs::remove_file(&voice).unwrap();
        let pending = read();
        assert_eq!(pending["coverage"], "partial");
        assert_eq!(
            pending["items"],
            json!([{"day":"2026-10-10","text":"sketchbook"}])
        );
        let state = |state: &str| {
            let header = json!({"raw":"glow-0.gwav","_solstone_processing":{"state":state,"handler":"transcribe"}});
            fs::write(&voice, header.to_string()).unwrap();
        };
        state("failed");
        assert_eq!(read(), pending);
        state("empty");
        assert_eq!(read()["coverage"], "exact");
        fs::write(&voice, spoken).unwrap();
        let page = read();
        assert_eq!(page["coverage"], "exact");
        assert_eq!(page["returned"], 2);
        assert_eq!(page["items"][0]["text"], "I heard a skylark.");
        let report = solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        assert_eq!(report.failed, 0);
        let lines = get(ctx, "transcriptLines", dates()).to_string();
        assert!(lines.contains("standup words"));
        let search = |term: &str| {
            let mut params = dates();
            params["q"] = json!(term);
            get(ctx, "search", params)
        };
        assert_ne!(search("standup")["returned"], 0);
        for word in ["skylark", "sketchbook", "cameracaption"] {
            assert!(!lines.contains(word));
            assert_eq!(search(word)["returned"], 0);
        }
    });
}

#[test]
fn ordinary_history_does_not_consume_the_glow_budget() {
    with_journal(|ctx| {
        let day = ctx.journal_root.join("chronicle/20261010");
        let stream = day.join("unrelated");
        fs::create_dir_all(&stream).unwrap();
        // Earlier segments exceed the transcript reader's scan limit.
        for t in 0..4097 {
            let name = format!("{:02}{:02}{:02}_1", t / 3600, t / 60 % 60, t % 60);
            fs::create_dir(stream.join(name)).unwrap();
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&stream, fs::Permissions::from_mode(0o000)).unwrap();
        }
        seed(ctx.journal_root, "sketchbook", true);
        let mut p = dates();
        p["limit"] = json!(1);
        let page = get(ctx, "glows", p);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&stream, fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert_eq!(page["coverage"], "exact");
        assert_eq!(page["returned"], 1);
        assert_eq!(page["has_more"], true);
        assert_eq!(page["items"][0]["text"], "I heard a skylark.");
    });
}

#[test]
fn paging_and_visibility() {
    with_journal(|ctx| {
        let words = "🌿中".repeat(8000);
        let dir = seed(ctx.journal_root, &words, false);
        let first = get(ctx, "glows", dates());
        assert_eq!(first["coverage"], "exact");
        assert_eq!(first["has_more"], true);
        let mut p = dates();
        p["cursor"] = first["next_cursor"].clone();
        let last = get(ctx, "glows", p.clone());
        assert_eq!(last["has_more"], false);
        let mut combined = String::new();
        for page in [&first, &last] {
            for row in page["items"].as_array().unwrap() {
                let text = row["text"].as_str().unwrap();
                assert!(text.len() <= 8192);
                assert!(row.get("truncated").is_none());
                combined.push_str(text);
            }
        }
        assert_eq!(combined, words);
        let mut changed = p.clone();
        changed["from"] = json!("2026-10-09");
        assert_eq!(
            call(ctx, OP, changed)["error"]["code"],
            "expired_continuation"
        );
        let mut other = ctx.session.clone();
        other.session_id.push('x');
        let other = Context {
            session: &other,
            cancelled: ctx.cancelled.clone(),
            ..*ctx
        };
        assert_eq!(
            call(&other, OP, p.clone())["error"]["code"],
            "expired_continuation"
        );
        for bad in [
            json!({}),
            json!({"from":"2026-10-10","to":"2026-12-12"}),
            json!({"from":"2025-10-09","to":"2026-10-10"}),
            json!({"from":"2026-10-10","to":"2026-10-10","facet":"work"}),
        ] {
            assert_eq!(call(ctx, OP, bad)["error"]["code"], "invalid");
        }
        // Remove the source after collection but before the release pass.
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        let counting = Context {
            cancelled: Arc::new(move || {
                seen.fetch_add(1, Ordering::Relaxed);
                false
            }),
            ..*ctx
        };
        let q = Query::parse(&counting, "glows", dates().as_object().unwrap()).unwrap();
        assert!(!collect(&counting, &q).unwrap().rows.is_empty());
        let fence = calls.swap(0, Ordering::Relaxed);
        let removing = Context {
            cancelled: Arc::new(move || {
                if calls.fetch_add(1, Ordering::Relaxed) == fence {
                    fs::write(dir.join("tombstone.json"), "{}").unwrap();
                }
                false
            }),
            ..*ctx
        };
        assert_eq!(
            call(&removing, OP, dates())["error"]["code"],
            "not_available"
        );
        assert_eq!(call(ctx, OP, p)["error"]["code"], "expired_continuation");
        assert_eq!(get(ctx, "glows", dates())["coverage"], "no_data");
    });
}

#[test]
fn glows_tile_read_surfaces_watch_tapped_notes_and_honors_permission() {
    with_journal(|ctx| {
        let root = ctx.journal_root;
        let day = "20261010";
        let stream = "watch_glow";
        let key = "130000_1";
        let id = "00000000-0000-4000-8000-000000000099";
        let dir = root.join("chronicle").join(day).join(stream).join(key);
        let receipts = root.join("config/glow/received");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(&receipts).unwrap();
        let manifest = json!({
            "id": id,
            "source": "glow",
            "device": "watch",
            "owner": true,
            "opened_at": "2026-10-10T13:00:00Z",
            "duration_ms": 0,
            "text": "",
            "text_at_ms": null,
            "typing_ms": [],
            "notes": [{
                "id": "11111111-1111-4111-8111-111111111099",
                "at_ms": 0,
                "text": "Meet Maya at the trailhead.",
                "category": "moment",
                "parts": ["moment", "i_m_with"],
                "word": {"kind": "person", "value": "Maya"}
            }],
            "media": []
        })
        .to_string();
        fs::write(dir.join("glow.json"), &manifest).unwrap();
        let event = json!({
            "record_type": "device_ingest",
            "day": day,
            "segment": key,
            "stream": stream,
            "source": "watch-glow",
            "cid": "phone",
            "files": [{
                "written": "glow.json",
                "size": manifest.len(),
                "sha256": format!("{:x}", Sha256::digest(manifest.as_bytes()))
            }]
        });
        fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
        fs::write(
            receipts.join(id),
            json!({"done": true, "day": day, "stream": stream, "key": key, "cid": "phone"})
                .to_string(),
        )
        .unwrap();

        let answer = get(ctx, "glows", dates());
        assert_eq!(answer["coverage"], "exact", "{answer}");
        assert_eq!(
            answer["items"],
            json!([{"day": "2026-10-10", "text": "Meet Maya at the trailhead."}]),
            "{answer}"
        );

        // Non-glows tile reads (`transcriptLines`, `search`) must never surface watch-tapped notes.
        let report = solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        assert_eq!(report.failed, 0);
        let lines = get(ctx, "transcriptLines", dates()).to_string();
        assert!(!lines.contains("trailhead") && !lines.contains("Maya"));
        let mut search_params = dates();
        search_params["q"] = json!("trailhead");
        assert_eq!(get(ctx, "search", search_params)["returned"], 0);

        // Trashing the watch glow hides it from `journal.v1.glows`.
        fs::write(dir.join("tombstone.json"), "{}").unwrap();
        assert_eq!(get(ctx, "glows", dates())["coverage"], "no_data");
    });
}
