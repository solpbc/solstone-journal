// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Permanent documented divergence for the frozen settings corpus after the
//! sol-initiated settings pane is removed. The corpus cannot be regenerated.

use serde_json::Value;

const REQUIRED_PROBE_KINDS: [(&str, usize); 5] = [
    ("PUT sol_voice.partial", 2),
    ("PUT sol_voice.unknown-key", 2),
    ("PUT sol_voice.not-object", 6),
    ("GET api/sol_voice", 6),
    ("GET api/sol_voice/throttled", 6),
];

/// Permanent documented divergence, introduced 2026-08-20, with no expiry
/// condition: the frozen settings corpus permanently records the deleted
/// sol-initiated settings pane. The corpus CANNOT be regenerated, so the
/// fixture is a frozen record and the divergence is absorbed here instead.
/// Narrowness is the safeguard: it is keyed to five named probe kinds and
/// two payload object keys. Never generalize this into a rule over `/api/`
/// prefixes, and never retire it.
pub fn apply_permanent_sol_initiated_settings_divergence(expected: &mut Value) {
    for (kind, count) in REQUIRED_PROBE_KINDS {
        assert_eq!(
            count_keys(expected, kind),
            count,
            "frozen settings corpus contains {count} {kind} probes"
        );
    }
    strip_probe_keys(expected);
    strip_payload_keys(expected);
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced by the 2026-09-10 support-client
/// excision. The frozen corpus contains exactly two support mutation probes
/// and retained support objects throughout its captured config projections.
/// Remove only that named probe and object key; never generalize this rule.
pub fn apply_permanent_support_settings_divergence(expected: &mut Value) {
    assert_eq!(
        count_keys(expected, "POST support.toggle"),
        2,
        "frozen settings corpus contains exactly two support mutation probes"
    );
    strip_named_key(expected, "POST support.toggle");
    strip_named_key(expected, "support");
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced by the 2026-10-03 journal-mark
/// naming decision. The frozen corpus contains two journal rename mutation
/// probes and five empty-journal-name refusal probes expecting "Journal name cannot be empty".
/// Because section "journal" is no longer writable, those five probes now
/// refuse with "Unknown section: journal" while the corrupt-config phase probe
/// continues to fail with 500 corrupt_config. The projected "journal" config
/// section is removed from all captured responses.
pub fn apply_permanent_journal_name_settings_divergence(expected: &mut Value) {
    assert_eq!(
        count_keys(expected, "POST journal.rename"),
        2,
        "frozen settings corpus contains exactly two journal rename mutation probes"
    );
    strip_named_key(expected, "POST journal.rename");
    assert_eq!(
        count_keys(expected, "POST config.empty-journal-name"),
        6,
        "frozen settings corpus contains exactly six empty-journal-name refusal probes"
    );
    update_empty_journal_name_probes(expected);
    strip_named_key(expected, "journal");
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced by the 2026-10-10 deferred-processing
/// gate restore. The frozen corpus captured "POST processing.valid" writing the
/// default gate (02:00-06:00 window on, display sleep off) beside the mode. The
/// handler now writes only the supplied fields, and the reader supplies those
/// same defaults for an absent gate, so the effective settings are unchanged.
/// Remove only that exact default gate from that named probe's normalized
/// response and saved config; never generalize this rule.
pub fn apply_permanent_processing_default_gate_divergence(expected: &mut Value) {
    const PROBE: &str = "POST processing.valid";
    let default_gate = serde_json::json!({
        "display_powersave": {"enabled": false},
        "time_window": {"enabled": true, "end": "06:00", "start": "02:00"}
    });
    assert_eq!(
        count_keys(expected, PROBE),
        2,
        "frozen settings corpus contains exactly two processing.valid mutation probes"
    );
    for collection in ["mutations", "mutations_malformed"] {
        let probe = &mut expected[collection][PROBE];
        for pointer in ["/normalized/config/processing", "/config_after/processing"] {
            let processing = probe
                .pointer_mut(pointer)
                .and_then(Value::as_object_mut)
                .expect("captured processing section");
            assert_eq!(
                processing.remove("gate"),
                Some(default_gate.clone()),
                "{collection} {PROBE} {pointer} captured the default gate"
            );
        }
    }
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-12-26, with no expiry
/// condition. The frozen corpus captured each settings log page giving the next
/// older day as its `next_cursor`, though a cursor asks for the days before it,
/// so loading older days skipped every other one. A page with an older day now
/// gives its own day. Keyed to the seven captured pages that have one; a page
/// with none still gives null. Never generalize this rule.
pub fn apply_permanent_log_cursor_divergence(expected: &mut Value) {
    const PAGES: [&str; 7] = [
        "GET api/logs",
        "GET api/logs?cursor=20260899",
        "GET api/logs?cursor=20260813",
        "GET api/logs?cursor=20260812",
        "GET api/facet/work-life/logs",
        "GET api/facet/work-life/logs?cursor=20260814",
        "GET api/facet/work-life/logs?cursor=20260812",
    ];
    for page in PAGES {
        let body = &mut expected["phases"]["populated"][page]["normalized"];
        let day = body["day"].clone();
        assert!(
            day.is_string()
                && body["next_cursor"].is_string()
                && body["next_cursor"].as_str() < day.as_str(),
            "frozen settings corpus gives {page} the next older day"
        );
        body["next_cursor"] = day;
    }
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-11-18, with no expiry
/// condition. The frozen corpus captured a custom activity added to a facet
/// that stored no activities: it stored the custom alone, and so the facet
/// stopped showing every default activity it had shown but the three always-on
/// ones. A custom add there now stores the facet's defaults first, bare and in
/// their order, then the custom, so the facet keeps showing what it showed.
/// Keyed to the one file `ac13` produces by two custom adds on a new facet. The
/// populated phase's tree and its read probes stay as frozen: a journal storing
/// customs alone is a real one, which added them before. Never generalize this.
pub fn permanent_custom_add_keeps_shown_defaults(path: &str, expected: &str) -> String {
    const PATH: &str = "facets/work-life/activities/activities.jsonl";
    if path != PATH {
        return expected.to_owned();
    }
    assert!(
        expected.starts_with("{\"id\": \"deep_work\", \"custom\": true"),
        "frozen settings corpus stores the first custom alone in {PATH}"
    );
    let defaults: Vec<Value> =
        serde_json::from_str(include_str!("../assets/default_activities.json"))
            .expect("default activities");
    let bare = defaults
        .iter()
        .map(|record| format!("{{\"id\": {}}}\n", record["id"]))
        .collect::<String>();
    format!("{bare}{expected}")
}

/// Permanent narrow divergence introduced 2026-11-21: a facet's emoji is no
/// longer guessed into a Lucide icon. The frozen corpus captured the muted
/// facet (🔇, no icon chosen) with a guessed `icon_svg` in exactly two
/// listings; a facet with no chosen icon now reads `icon_svg: null`. Facets
/// with a chosen icon keep theirs. Never generalize this rule.
pub fn apply_permanent_facet_emoji_icon_divergence(expected: &mut Value) {
    let phase = &mut expected["phases"]["populated"];
    let mut changed = 0;
    for case in ["GET api/facets/muted", "GET api/facets?all=true"] {
        let facets = phase[case]["normalized"]["facets"]
            .as_array_mut()
            .expect("captured facet listing");
        for facet in facets {
            if facet["icon"] == "" && facet["icon_svg"].is_string() {
                assert_eq!(
                    facet["emoji"], "🔇",
                    "{case} guessed only the muted facet's icon"
                );
                facet["icon_svg"] = Value::Null;
                changed += 1;
            }
        }
    }
    assert_eq!(changed, 2, "frozen settings corpus guessed two facet icons");
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-11-21: facet listings now carry
/// each facet's `description` so Settings can show descriptions and flag
/// missing ones on multi-facet journals without N extra reads. Applies only to
/// the three populated facet listings in the frozen corpus.
pub fn apply_permanent_facet_description_divergence(expected: &mut Value) {
    let phase = &mut expected["phases"]["populated"];
    let mut changed = 0;
    for case in [
        "GET api/facets",
        "GET api/facets/muted",
        "GET api/facets?all=true",
    ] {
        let facets = phase[case]["normalized"]["facets"]
            .as_array_mut()
            .expect("captured facet listing");
        for facet in facets {
            let desc = match facet["name"].as_str() {
                Some("work-life") => "Work Life desc",
                Some("zeta-project") => "Zeta Project desc",
                Some("muted-thing") => "Muted Thing desc",
                other => panic!("{case} held unexpected corpus facet {other:?}"),
            };
            facet
                .as_object_mut()
                .expect("facet record object")
                .insert("description".to_owned(), Value::String(desc.to_owned()));
            changed += 1;
        }
    }
    assert_eq!(changed, 6, "frozen settings corpus lists six facet records");
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-11-22: Plaud sync moved from a
/// legacy `env.PLAUD_ACCESS_TOKEN` string to an OAuth sign-in stored at
/// `config/plaud-sign-in.json`. The frozen `tokened` phase carries only the
/// retired `env.PLAUD_ACCESS_TOKEN` field and no OAuth sign-in, so `GET api/sync`
/// in that one phase now reports `plaud.available: false`. Never generalize this.
pub fn apply_permanent_plaud_oauth_sync_availability_divergence(expected: &mut Value) {
    let available = expected
        .pointer_mut("/phases/tokened/GET api~1sync/normalized/plaud/available")
        .expect("frozen tokened GET api/sync plaud.available");
    assert_eq!(
        *available,
        Value::Bool(true),
        "frozen tokened GET api/sync captured legacy PLAUD_ACCESS_TOKEN availability"
    );
    *available = Value::Bool(false);
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-11-24: `GET api/storage` now
/// reports original-file custody honestly across four mutually exclusive counts
/// (`segments_with_raw`, `segments_purged`, `segments_missing_unrecorded`,
/// `segments_damaged_zero_byte`) rather than labeling any segment without raw
/// media as intentionally purged. In the frozen `populated` fixture,
/// `chronicle/20260810/tmux/100000_300` has `audio.jsonl` without an
/// `original_deleted` provenance event, so it moves from `segments_purged` to
/// `segments_missing_unrecorded`; the other four non-corrupt phases gain the
/// two zero-valued custody counts. Never generalize this rule.
pub fn apply_permanent_storage_custody_summary_divergence(expected: &mut Value) {
    let mut updated = 0;
    for phase in ["established", "malformed", "populated", "rich", "tokened"] {
        let summary = expected
            .pointer_mut(&format!(
                "/phases/{phase}/GET api~1storage/normalized/summary"
            ))
            .and_then(Value::as_object_mut)
            .unwrap_or_else(|| panic!("frozen {phase} GET api/storage summary"));
        if phase == "populated" {
            assert_eq!(
                summary.get("segments_purged"),
                Some(&Value::from(1)),
                "frozen populated GET api/storage miscounted unrecorded missing original as purged"
            );
            summary.insert("segments_purged".to_owned(), Value::from(0));
            summary.insert("segments_missing_unrecorded".to_owned(), Value::from(1));
        } else {
            summary.insert("segments_missing_unrecorded".to_owned(), Value::from(0));
        }
        summary.insert("segments_damaged_zero_byte".to_owned(), Value::from(0));
        updated += 1;
    }
    assert_eq!(
        updated, 5,
        "frozen settings corpus has five non-corrupt storage phases"
    );
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-12-06: per-stream retention
/// entries shadow the global rule rather than inheriting global
/// `raw_media_days`, so omitted `per_stream.<name>.raw_media_days` projects as
/// `null` instead of copying the global value (which previously armed
/// effectively-kept `"days"` streams on read-modify-write and blocked writes
/// when global `raw_media_days` was malformed). Applies only to the four frozen
/// `GET api/storage` cases whose stored `per_stream.tmux` omits
/// `raw_media_days`.
pub fn apply_permanent_per_stream_raw_media_days_divergence(expected: &mut Value) {
    let mut updated = 0;
    for (phase, captured) in [
        ("malformed", Value::from("ninety")),
        ("populated", Value::from(90)),
        ("rich", Value::from(90)),
        ("tokened", Value::from(90)),
    ] {
        let tmux = expected
            .pointer_mut(&format!(
                "/phases/{phase}/GET api~1storage/normalized/retention/per_stream/tmux"
            ))
            .and_then(Value::as_object_mut)
            .unwrap_or_else(|| panic!("frozen {phase} GET api/storage per_stream.tmux"));
        assert_eq!(
            tmux.get("raw_media_days"),
            Some(&captured),
            "frozen {phase} GET api/storage copied global raw_media_days onto per_stream.tmux"
        );
        tmux.insert("raw_media_days".to_owned(), Value::Null);
        updated += 1;
    }
    assert_eq!(
        updated, 4,
        "frozen settings corpus has four phases with per_stream.tmux omitting raw_media_days"
    );
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-11-24: generic settings
/// operation refusals now direct the owner to `journal status` instead of the
/// retired `health dashboard` wording. Applies only to the seven captured
/// `settings_operation_failed` `detail` strings in the frozen corpus.
pub fn apply_permanent_status_rename_refusal_divergence(expected: &mut Value) {
    const CAPTURED: &str =
        "something went wrong \u{2014} try again, and if it persists, check the health dashboard";
    let current = solstone_core_convey_http::window_catalog::text(
        solstone_core_convey_http::window_catalog::ENGLISH,
        "journal.window.settings.http.detail.status",
    );
    let mut changed = 0;
    for pointer in [
        "/mutations/POST prune-logs.dry-run/normalized/detail",
        "/mutations_malformed/POST prune-logs.dry-run/normalized/detail",
        "/phases/established/POST config.no-body/normalized/detail",
        "/phases/malformed/POST config.no-body/normalized/detail",
        "/phases/populated/POST config.no-body/normalized/detail",
        "/phases/rich/POST config.no-body/normalized/detail",
        "/phases/tokened/POST config.no-body/normalized/detail",
    ] {
        let slot = expected
            .pointer_mut(pointer)
            .unwrap_or_else(|| panic!("missing frozen settings refusal {pointer}"));
        assert_eq!(*slot, Value::String(CAPTURED.to_owned()), "{pointer}");
        *slot = Value::String(current.clone());
        changed += 1;
    }
    assert_eq!(changed, 7);
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-12-13: settings owner copy now
/// uses plain lowercase labels for `parakeet-cpp` and vision category defaults
/// (group `"screen analysis"` and lowercase extraction guidance) and displays
/// consistent `KB`/`MB`/`GB` byte-unit labels instead of `KiB`/`MiB`/`GiB`.
/// Applies only to the five frozen `GET api/transcribe` phases, the one frozen
/// `populated` `GET api/storage` summary, and the nine frozen vision cases.
pub fn apply_permanent_settings_copy_and_units_divergence(expected: &mut Value) {
    let parakeet_cpp_label = solstone_core_convey_http::window_catalog::text(
        solstone_core_convey_http::window_catalog::ENGLISH,
        "journal.window.settings.transcribe.backend.label.local.on.this.computer.linux.and.windows",
    );
    let mut transcribe_updated = 0;
    for phase in ["established", "malformed", "populated", "rich", "tokened"] {
        let label = expected
            .pointer_mut(&format!(
                "/phases/{phase}/GET api~1transcribe/normalized/backends/1/label"
            ))
            .unwrap_or_else(|| panic!("frozen {phase} GET api/transcribe backends[1].label"));
        assert_eq!(
            *label,
            Value::String("parakeet.cpp - local processing (linux and windows)".to_owned()),
            "frozen {phase} GET api/transcribe captured legacy parakeet.cpp label"
        );
        *label = Value::String(parakeet_cpp_label.clone());
        transcribe_updated += 1;
    }
    assert_eq!(transcribe_updated, 5);

    let raw_media_human = expected
        .pointer_mut("/phases/populated/GET api~1storage/normalized/summary/raw_media_human")
        .expect("frozen populated GET api/storage raw_media_human");
    assert_eq!(
        *raw_media_human,
        Value::String("6.0 KiB".to_owned()),
        "frozen populated GET api/storage captured KiB label"
    );
    *raw_media_human = Value::String("6.1 KB".to_owned());

    let vision_extractions = [
        (
            "browsing",
            "extract when visiting distinctly different websites or search results",
        ),
        (
            "calendar",
            "extract when the visible date range, event detail, availability grid, booking page, or scheduling workflow changes",
        ),
        (
            "code",
            "extract when viewing different repositories, files, or switching between editor and browser",
        ),
        ("gaming", ""),
        (
            "media",
            "keep one frame only; video playback doesn't benefit from reading text",
        ),
        (
            "meeting",
            "extract when shared content type changes (screen share vs participant grid) or meeting platform differs",
        ),
        (
            "messaging",
            "extract when conversation partner, channel, or messaging app changes",
        ),
        (
            "productivity",
            "extract when a different app or service is shown",
        ),
        (
            "reading",
            "extract when viewing a different document, article, or PDF",
        ),
        (
            "social",
            "extract when the platform, feed context, or visible thread changes",
        ),
        (
            "terminal",
            "extract when showing distinctly different content (code diffs, logs, or documentation)",
        ),
    ];
    let vision_pointers = [
        "/phases/established/GET api~1vision/normalized/category_defaults",
        "/phases/malformed/GET api~1vision/normalized/category_defaults",
        "/phases/populated/GET api~1vision/normalized/category_defaults",
        "/phases/rich/GET api~1vision/normalized/category_defaults",
        "/phases/tokened/GET api~1vision/normalized/category_defaults",
        "/mutations/PUT vision.max-extractions/normalized/category_defaults",
        "/mutations/PUT vision.redact-trims-blanks/normalized/category_defaults",
        "/mutations_malformed/PUT vision.max-extractions/normalized/category_defaults",
        "/mutations_malformed/PUT vision.redact-trims-blanks/normalized/category_defaults",
    ];
    let mut vision_updated = 0;
    for pointer in vision_pointers {
        let categories = expected
            .pointer_mut(pointer)
            .and_then(Value::as_object_mut)
            .unwrap_or_else(|| panic!("missing frozen vision defaults {pointer}"));
        for (name, extraction) in vision_extractions {
            let entry = categories
                .get_mut(name)
                .and_then(Value::as_object_mut)
                .unwrap_or_else(|| panic!("missing frozen category {name} at {pointer}"));
            assert_eq!(
                entry.get("group"),
                Some(&Value::String("Screen Analysis".to_owned())),
                "frozen {pointer}/{name} captured title-case Screen Analysis group"
            );
            entry.insert(
                "group".to_owned(),
                Value::String("screen analysis".to_owned()),
            );
            entry.insert(
                "extraction".to_owned(),
                Value::String(extraction.to_owned()),
            );
        }
        // Added after the frozen capture.
        let added = categories.insert(
            "system".to_owned(),
            serde_json::json!({
                "extraction": "extract when a different settings page is shown; a home screen or empty desktop rarely needs it",
                "group": "screen analysis",
                "importance": "low",
                "label": "system",
            }),
        );
        assert!(added.is_none(), "frozen {pointer} already carries system");
        vision_updated += 1;
    }
    assert_eq!(vision_updated, 9);
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-12-22: the memory text in the
/// frozen `GET api/state` answers names the journal's computer, because the
/// person reading it may be on another device. The capture says "this machine".
/// Applies only to four `install_copy` strings in the five frozen phases.
pub fn apply_permanent_journal_computer_copy_divergence(expected: &mut Value) {
    const MEMORY_COPY: [&str; 4] = [
        "STT_DETECTED_MEMORY_TEMPLATE",
        "STT_DETECTED_MEMORY_UNKNOWN",
        "STT_EXPLICIT_LOCAL_LOW_TEMPLATE",
        "STT_NO_LOCAL_STT_RECOVERY",
    ];
    for phase in ["established", "malformed", "populated", "rich", "tokened"] {
        for key in MEMORY_COPY {
            let copy = expected
                .pointer_mut(&format!(
                    "/phases/{phase}/GET api~1state/normalized/install_copy/{key}"
                ))
                .unwrap_or_else(|| panic!("frozen {phase} GET api/state {key}"));
            let captured = copy.as_str().expect("frozen memory text");
            assert_eq!(
                captured.matches("this machine").count(),
                1,
                "frozen {phase} GET api/state {key} says \"this machine\" once"
            );
            *copy = Value::String(captured.replace("this machine", "your journal's computer"));
        }
    }
    recompute_case_digests(expected);
}

/// Permanent narrow divergence introduced 2026-12-28 and reworded since: a speech pack
/// transcribes every language that has one and Parakeet the rest, so both local engines are
/// described as the two together, and the first is named for both.
/// Applies only to the two `description` strings and the first `label` in the five frozen phases.
pub fn apply_permanent_speech_pack_engine_description_divergence(expected: &mut Value) {
    const DESCRIPTION: &str = "runs on your journal's computer. a language that has a speech pack uses it. Parakeet transcribes the other European languages, and can step in when a European language's pack isn't ready.";
    const LABEL: &str = "speech packs and Parakeet - local processing";
    for phase in ["established", "malformed", "populated", "rich", "tokened"] {
        for backend in 0..2 {
            let description = expected
                .pointer_mut(&format!(
                    "/phases/{phase}/GET api~1transcribe/normalized/backends/{backend}/description"
                ))
                .unwrap_or_else(|| panic!("frozen {phase} GET api/transcribe engine {backend}"));
            assert!(
                description
                    .as_str()
                    .expect("frozen engine description")
                    .starts_with("on-device speech recognition via "),
                "frozen {phase} GET api/transcribe engine {backend}"
            );
            *description = Value::String(DESCRIPTION.to_owned());
        }
        *expected
            .pointer_mut(&format!(
                "/phases/{phase}/GET api~1transcribe/normalized/backends/0/label"
            ))
            .unwrap_or_else(|| panic!("frozen {phase} GET api/transcribe label")) =
            Value::String(LABEL.to_owned());
    }
    recompute_case_digests(expected);
}

fn update_empty_journal_name_probes(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if let Some(probe) = map.get_mut("POST config.empty-journal-name")
                && let Some(probe_map) = probe.as_object_mut()
                && probe_map.get("status") == Some(&Value::from(400))
                && let Some(normalized) = probe_map.get_mut("normalized")
                && let Some(norm_map) = normalized.as_object_mut()
            {
                norm_map.insert(
                    "detail".to_owned(),
                    Value::String("Unknown section: journal".to_owned()),
                );
            }
            for child in map.values_mut() {
                update_empty_journal_name_probes(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                update_empty_journal_name_probes(child);
            }
        }
        _ => {}
    }
}

fn count_keys(value: &Value, key: &str) -> usize {
    match value {
        Value::Object(map) => {
            usize::from(map.contains_key(key))
                + map
                    .values()
                    .map(|child| count_keys(child, key))
                    .sum::<usize>()
        }
        Value::Array(items) => items.iter().map(|child| count_keys(child, key)).sum(),
        _ => 0,
    }
}

fn strip_probe_keys(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for (kind, _) in REQUIRED_PROBE_KINDS {
                map.remove(kind);
            }
            for child in map.values_mut() {
                strip_probe_keys(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                strip_probe_keys(child);
            }
        }
        _ => {}
    }
}

fn strip_named_key(value: &mut Value, key: &str) {
    match value {
        Value::Object(map) => {
            map.remove(key);
            for child in map.values_mut() {
                strip_named_key(child, key);
            }
        }
        Value::Array(items) => {
            for child in items {
                strip_named_key(child, key);
            }
        }
        _ => {}
    }
}

fn strip_payload_keys(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("sol_voice");
            map.remove("sol_voice_copy");
            for child in map.values_mut() {
                strip_payload_keys(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                strip_payload_keys(child);
            }
        }
        _ => {}
    }
}

fn recompute_case_digests(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for child in map.values_mut() {
                recompute_case_digests(child);
            }
            if map.contains_key("digest")
                && let Some(normalized) = map.get("normalized")
            {
                let digest = crate::corpus::digest(normalized);
                map.insert("digest".to_owned(), Value::String(digest));
            }
        }
        Value::Array(items) => {
            for child in items {
                recompute_case_digests(child);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::apply_permanent_sol_initiated_settings_divergence;
    use serde_json::json;

    #[test]
    fn permanent_sol_initiated_settings_divergence_requires_exact_probe_counts() {
        for (case, mut expected) in [
            ("zero", json!({})),
            (
                "extra",
                json!({
                    "PUT sol_voice.partial": {},
                    "PUT sol_voice.unknown-key": {},
                    "PUT sol_voice.not-object": {},
                    "GET api/sol_voice": {},
                    "GET api/sol_voice/throttled": {},
                    "nested": {
                        "PUT sol_voice.partial": {},
                        "PUT sol_voice.unknown-key": {},
                        "PUT sol_voice.not-object": {},
                        "GET api/sol_voice": {},
                        "GET api/sol_voice/throttled": {},
                        "again": {
                            "PUT sol_voice.not-object": {},
                            "GET api/sol_voice": {},
                            "GET api/sol_voice/throttled": {},
                            "overflow": { "PUT sol_voice.partial": {} }
                        }
                    }
                }),
            ),
        ] {
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    apply_permanent_sol_initiated_settings_divergence(&mut expected);
                }))
                .is_err(),
                "{case} probe counts must fail the narrow divergence"
            );
        }
    }
}
