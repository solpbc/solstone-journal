// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_format::content::kinds::permission_words;

const WORDS: [&str; 3] = ["saffronbell", "lunarfjord", "ivorymill"];
const ID: &str = "12345678-abcd-4abc-8def-113456789012";
const DEVICE: &str = "device_glow";

fn seeded() -> tempfile::TempDir {
    let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
    let root = journal.path();
    setup_facets(root);
    let dir = root.join("chronicle").join(DAY).join(DEVICE).join(SEGMENT);
    fs::create_dir_all(dir.join("talents")).unwrap();
    fs::write(dir.join("talents/facets.json"), r#"[{"facet":"alpha"}]"#).unwrap();
    let private = root.join("config/glow");
    fs::create_dir_all(private.join("received")).unwrap();
    fs::create_dir_all(private.join("words")).unwrap();
    fs::write(
        private.join("words/current.json"),
        r#"["privatedictionary"]"#,
    )
    .unwrap();
    fs::write(
        private.join("received").join(ID),
        json!({"day":DAY,"key":SEGMENT,"stream":DEVICE,"done":true,"cid":"cid"}).to_string(),
    )
    .unwrap();
    let bytes=json!({"id":ID,"source":"glow","owner":true,"opened_at":"2026-09-14T09:00:00Z","duration_ms":4000,"text":WORDS[1],"text_at_ms":3000,"typing_ms":[[2000,3000]],"media":[{"kind":"voice","file":"glow-0.gwav","at_ms":0},{"kind":"front","file":"glow-1.gframe","at_ms":1200}]}).to_string();
    fs::write(dir.join("glow.json"), &bytes).unwrap();
    let mut files = vec![];
    for (name, content) in [
        ("glow.json", bytes.as_str()),
        ("glow-0.gwav", "rawglowvoice"),
        ("glow-1.gframe", "rawglowphoto"),
    ] {
        fs::write(dir.join(name), content).unwrap();
        files.push(json!({"written":name,"size":content.len(),"sha256":format!("{:x}",Sha256::digest(content.as_bytes()))}));
    }
    fs::write(dir.join("events.jsonl"),json!({"record_type":"device_ingest","day":DAY,"segment":SEGMENT,"stream":DEVICE,"source":"glow","cid":"cid","files":files}).to_string()).unwrap();
    for (input, handler, text) in [
        ("glow-0.gwav", "transcribe", WORDS[0]),
        ("glow-1.gframe", "depict", WORDS[2]),
    ] {
        let h = json!({"raw":input,"_solstone_processing":{"state":"analyzed","handler":handler}});
        fs::write(
            dir.join(input).with_extension("gtext"),
            format!("{h}\n{}\n", json!({"text":text})),
        )
        .unwrap();
    }
    assert_eq!(solstone_core_segment::glow::chunks(&dir).unwrap().len(), 3);
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    journal
}

fn grant(root: &Path, kinds: Vec<&str>) {
    PermissionStore::open(root)
        .set_permission(
            CONNECTION,
            ReadPermission {
                categories: kinds.into_iter().map(str::to_owned).collect(),
                scope: ReadScope::WholeJournal,
            },
        )
        .unwrap();
}

#[test]
fn glow_topics_are_derived_but_source_grants_remain_independent() {
    use solstone_core_format::content::{AdmittedCategory as Kind, topics};
    let journal = seeded();
    let root = journal.path();
    let dir = root
        .join("chronicle")
        .join(DAY)
        .join(DEVICE)
        .join(SEGMENT)
        .join("talents");
    let text = "## Topics\n\n- meadowstone\n";
    fs::write(dir.join("topics.md"), text).unwrap();
    for (kinds, ordinary, denied) in [
        (vec![Kind::Glows], "transcripts", "notes"),
        (vec![Kind::Glows, Kind::Notes], "notes", "transcripts"),
    ] {
        let proof = topics::provenance(text, Some(&kinds.into_iter().collect()));
        fs::write(dir.join(topics::PROVENANCE_FILE), proof.to_string()).unwrap();
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
        grant(root, vec![ordinary]);
        let result = probe(&journal, "search", json!({"query":"meadowstone"})).unwrap();
        let reference = &result["results"][0]["reference"];
        assert!(!reference.is_null(), "{ordinary} {result}");
        let args = json!({"reference":reference});
        assert!(
            probe(&journal, "fetch", args.clone())
                .unwrap()
                .to_string()
                .contains("meadowstone")
        );
        grant(root, vec![denied, "glows"]);
        assert!(
            probe(&journal, "search", json!({"query":"meadowstone"})).unwrap()["results"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert!(
            !probe(&journal, "fetch", args).is_ok_and(|r| r.to_string().contains("meadowstone"))
        );
    }
}

#[test]
fn glow_activity_shares_derived_entities_but_rechecks_its_sources() {
    let journal = seeded();
    let root = journal.path();
    let dir = root.join("chronicle").join(DAY).join(DEVICE).join(SEGMENT);
    fs::write(
        dir.join("talents/sense.json"),
        r#"{"entities":[{"name":"North Bridge"}]}"#,
    )
    .unwrap();
    for (path, body) in [
        (
            "entities/north_bridge",
            json!({"id":"north_bridge","name":"North Bridge","type":"Work"}),
        ),
        (
            "facets/alpha/entities/north_bridge",
            json!({"entity_id":"north_bridge"}),
        ),
    ] {
        let entity = root.join(path);
        fs::create_dir_all(&entity).unwrap();
        fs::write(entity.join("entity.json"), body.to_string()).unwrap();
    }
    write_activity_line(
        root,
        "alpha",
        DAY,
        "bridge",
        "Bridge planning",
        100,
        Some("writing"),
        Some(&[SEGMENT]),
        None,
        None,
        Some(DEVICE),
        None,
        None,
    );
    for allowed in [false, true, false] {
        grant(
            root,
            permission_words()
                .filter(|s| allowed || *s != "glows")
                .collect(),
        );
        let list = probe(&journal, "list_activities", json!({"day":DAY})).unwrap();
        let row = &list["activities"][0];
        assert_eq!(row["title"], "Bridge planning", "{list}");
        assert!(row.to_string().contains("North Bridge"), "{list}");
        let sources = probe(
            &journal,
            "get_activity_sources",
            json!({"reference":row["reference"]}),
        )
        .unwrap();
        let wire = sources["units"].to_string();
        for word in WORDS {
            assert_eq!(wire.contains(word), allowed, "{sources}");
        }
        assert!(!wire.contains("rawglow") && !wire.contains("privatedictionary"));
    }
}

#[test]
fn glow_tools_only_return_the_three_text_projections() {
    let journal = seeded();
    let root = journal.path();
    let mut hit = json!(null);
    let mut page = json!(null);
    let defaults = ReadPermission::default_whole_journal();
    for (kinds, allowed) in [
        (
            defaults.categories.iter().map(String::as_str).collect(),
            false,
        ),
        (
            permission_words().filter(|s| *s != "glows").collect(),
            false,
        ),
        (vec!["glows"], true),
        (permission_words().collect(), true),
        (
            permission_words().filter(|s| *s != "glows").collect(),
            false,
        ),
    ] {
        grant(root, kinds);
        for word in WORDS {
            let search = probe(&journal, "search", json!({"query":word})).unwrap();
            assert_eq!(
                search["results"].as_array().unwrap().len(),
                usize::from(allowed),
                "{word} {search}"
            );
            if allowed {
                hit = search["results"][0]["reference"].clone();
                let fetched = probe(&journal, "fetch", json!({"reference":hit})).unwrap();
                assert!(
                    fetched.to_string().contains(word) && fetched.to_string().contains("glow"),
                    "{fetched}"
                );
            }
        }
        let list = probe(&journal, "list_transcripts", json!({})).unwrap();
        assert_eq!(
            list["transcripts"].as_array().unwrap().len(),
            usize::from(allowed),
            "{list}"
        );
        if allowed {
            page = list["transcripts"][0]["reference"].clone();
        }
        for tool in crate::registry::TOOLS {
            let args = match tool.wire_name {
                "search" | "recall_memory" => json!({"query":WORDS[0]}),
                "get_transcript" => json!({"reference":page}),
                "fetch" | "get_activity_sources" | "get_entity" => json!({"reference":hit}),
                "get_week" => json!({"week":DAY}),
                "list_activities" => json!({"day":DAY}),
                "save_memory" => json!({"content":"independent","operation_id":"glow-test"}),
                "list_entities" | "list_facets" | "list_transcripts" | "read_tiles" => json!({}),
                "edit_tile" => json!({"tile_id":"glow","path":"../config/glow/words.json"}),
                "suggest_correction" => {
                    json!({"kind":"recording","target":{"reference":hit},"value":{}})
                }
                name => panic!("uncovered tool {name}"),
            };
            let output = crate::dispatch::dispatch_authenticated_tool_call(
                root,
                DispatchPrincipal {
                    connection: CONNECTION,
                    agent_identity: CONNECTION,
                },
                tool.tool_name,
                Some(&args),
                jiff::Timestamp::now(),
            );
            let wire = output
                .map(|out| {
                    assert!(out.images.is_empty());
                    out.value.to_string()
                })
                .unwrap_or_else(|e| format!("{e:?}"));
            for secret in [
                "rawglowvoice",
                "rawglowphoto",
                "privatedictionary",
                ".gwav",
                ".gframe",
            ] {
                assert!(!wire.contains(secret), "{} {wire}", tool.wire_name);
            }
            for word in WORDS {
                if !allowed {
                    assert!(!wire.contains(word), "{} {wire}", tool.wire_name);
                }
                if allowed && tool.wire_name == "get_transcript" {
                    assert!(wire.contains(word) && wire.contains("glow"), "{wire}");
                }
            }
        }
    }
}

#[test]
fn glow_differing_capture_zone_reads_ingest_utc_offset() {
    let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
    let root = journal.path();
    let winter_day = "20261212";
    let dir = root
        .join("chronicle")
        .join(winter_day)
        .join(DEVICE)
        .join(SEGMENT);
    fs::create_dir_all(&dir).unwrap();
    let glow_bytes = json!({
        "id": ID,
        "source": "glow",
        "owner": true,
        "opened_at": "2026-12-12T09:00:00.000-07:00",
        "duration_ms": 4000,
        "text": "winter capture note",
        "text_at_ms": 1000,
        "typing_ms": [[0, 1000]],
        "media": [],
    })
    .to_string();
    fs::write(dir.join("glow.json"), &glow_bytes).unwrap();
    let received_dir = root.join("config/glow/received");
    fs::create_dir_all(&received_dir).unwrap();
    fs::write(
        received_dir.join(ID),
        json!({
            "day": winter_day,
            "key": SEGMENT,
            "stream": DEVICE,
            "done": true,
            "cid": "cid",
        })
        .to_string(),
    )
    .unwrap();
    let event = json!({
        "record_type": "device_ingest",
        "record_version": 1,
        "outcome": "accepted",
        "protocol_version": 3,
        "cid": "cid",
        "source": "glow",
        "stream": DEVICE,
        "day": winter_day,
        "segment": SEGMENT,
        "files": [{
            "submitted": "glow.json",
            "written": "glow.json",
            "size": glow_bytes.len(),
            "sha256": format!("{:x}", Sha256::digest(glow_bytes.as_bytes())),
        }],
        "meta": {"utc_offset_seconds": -25200},
    });
    fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
    let segment =
        solstone_core_journal_io::Segment::resolve_exact(root, winter_day, DEVICE, SEGMENT)
            .unwrap()
            .unwrap();

    let tokyo = solstone_core_time::zone("Asia/Tokyo").unwrap();
    assert_eq!(
        crate::dispatch::differing_capture_zone(root, &tokyo, winter_day, SEGMENT, &segment),
        Some(json!({
            "tz": null,
            "utc_offset_seconds": -25200,
            "label": "UTC-7",
        }))
    );

    let denver = solstone_core_time::zone("America/Denver").unwrap();
    assert_eq!(
        crate::dispatch::differing_capture_zone(root, &denver, winter_day, SEGMENT, &segment),
        None
    );

    // Pin the end-to-end MCP list_transcripts + get_transcript wire contract for Glow capture_zone.
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    grant(root, vec!["glows"]);
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        json!({"identity": {"timezone": "Asia/Tokyo"}}).to_string(),
    )
    .unwrap();
    let listed = probe(&journal, "list_transcripts", json!({"day": winter_day})).unwrap();
    assert_eq!(listed["transcripts"].as_array().unwrap().len(), 1);
    assert_eq!(
        listed["transcripts"][0]["capture_zone"],
        json!({
            "tz": null,
            "utc_offset_seconds": -25200,
            "label": "UTC-7",
        })
    );
    let reference = listed["transcripts"][0]["reference"].clone();
    let fetched = probe(&journal, "get_transcript", json!({"reference": reference})).unwrap();
    assert_eq!(
        fetched["capture_zone"],
        json!({
            "tz": null,
            "utc_offset_seconds": -25200,
            "label": "UTC-7",
        })
    );

    fs::write(
        root.join("config/journal.json"),
        json!({"identity": {"timezone": "America/Denver"}}).to_string(),
    )
    .unwrap();
    let listed_home = probe(&journal, "list_transcripts", json!({"day": winter_day})).unwrap();
    assert!(listed_home["transcripts"][0].get("capture_zone").is_none());
    let fetched_home = probe(
        &journal,
        "get_transcript",
        json!({"reference": listed_home["transcripts"][0]["reference"]}),
    )
    .unwrap();
    assert!(fetched_home.get("capture_zone").is_none());
}

#[test]
fn watch_glow_tapped_notes_respect_glows_permission_and_watch_provenance() {
    let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
    let root = journal.path();
    let watch_stream = "phone_watch_glow";
    let watch_id = "00000000-0000-4000-8000-000000000777";
    let secret_note = "quartzlanternwatchnote";
    let dir = root
        .join("chronicle")
        .join(DAY)
        .join(watch_stream)
        .join(SEGMENT);
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(root.join("config/glow/received")).unwrap();
    fs::create_dir_all(root.join("streams")).unwrap();
    fs::write(
        root.join("streams").join(format!("{watch_stream}.json")),
        json!({
            "name": watch_stream,
            "kind": "device",
            "created_at": 1_757_840_400_u64,
            "seq": 1,
            "cid": "sha256:phone_watch",
            "source": "watch-glow"
        })
        .to_string(),
    )
    .unwrap();
    let manifest = json!({
        "id": watch_id,
        "source": "glow",
        "device": "watch",
        "owner": true,
        "opened_at": "2026-09-14T09:00:00Z",
        "duration_ms": 0,
        "text": "",
        "text_at_ms": null,
        "typing_ms": [],
        "notes": [{
            "id": "11111111-1111-4111-8111-111111111777",
            "at_ms": 0,
            "text": secret_note,
            "category": "mind",
            "parts": ["mind", "good_idea"]
        }],
        "media": []
    })
    .to_string();
    fs::write(dir.join("glow.json"), &manifest).unwrap();
    fs::write(
        root.join("config/glow/received").join(watch_id),
        json!({"done": true, "day": DAY, "stream": watch_stream, "key": SEGMENT, "cid": "sha256:phone_watch"})
            .to_string(),
    )
    .unwrap();
    let event = json!({
        "record_type": "device_ingest",
        "day": DAY,
        "segment": SEGMENT,
        "stream": watch_stream,
        "source": "watch-glow",
        "cid": "sha256:phone_watch",
        "files": [{
            "submitted": "glow.json",
            "written": "glow.json",
            "size": manifest.len(),
            "sha256": format!("{:x}", Sha256::digest(manifest.as_bytes()))
        }]
    });
    fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

    // Without glows permission, watch-tapped notes leak zero words or provenance across search & transcripts.
    let denied_perms: Vec<&str> = permission_words().filter(|s| *s != "glows").collect();
    grant(root, denied_perms);
    let denied_search = probe(&journal, "search", json!({"query": secret_note})).unwrap();
    assert!(
        !denied_search.to_string().contains(secret_note),
        "{denied_search}"
    );
    let denied_list = probe(&journal, "list_transcripts", json!({"day": DAY})).unwrap();
    assert!(
        denied_list["transcripts"].as_array().unwrap().is_empty(),
        "{denied_list}"
    );
    assert!(
        !denied_list.to_string().contains("your watch · glow"),
        "{denied_list}"
    );

    // With glows permission, watch-tapped note appears under "your watch · glow" provenance.
    grant(root, vec!["glows"]);
    let allowed_search = probe(&journal, "search", json!({"query": secret_note})).unwrap();
    assert!(
        allowed_search.to_string().contains(secret_note),
        "{allowed_search}"
    );
    let allowed_list = probe(&journal, "list_transcripts", json!({"day": DAY})).unwrap();
    let list_wire = allowed_list.to_string();
    assert!(list_wire.contains("your watch · glow"), "{list_wire}");
    let reference = allowed_list["transcripts"][0]["reference"].clone();
    let fetched = probe(&journal, "get_transcript", json!({"reference": reference})).unwrap();
    assert!(fetched.to_string().contains(secret_note), "{fetched}");
}
