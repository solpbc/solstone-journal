// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use axum::Router;
use serde_json::Value;
use tempfile::TempDir;

static CORPUS: LazyLock<Value> = LazyLock::new(|| {
    let mut corpus = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/convey_settings_corpus.json"
    )))
    .expect("settings corpus");
    crate::settings_corpus_divergence::apply_permanent_sol_initiated_settings_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_support_settings_divergence(&mut corpus);
    crate::settings_corpus_divergence::apply_permanent_journal_name_settings_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_processing_default_gate_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_facet_emoji_icon_divergence(&mut corpus);
    crate::settings_corpus_divergence::apply_permanent_facet_description_divergence(&mut corpus);
    crate::settings_corpus_divergence::apply_permanent_plaud_oauth_sync_availability_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_storage_custody_summary_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_per_stream_raw_media_days_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_status_rename_refusal_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_settings_copy_and_units_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_journal_computer_copy_divergence(
        &mut corpus,
    );
    crate::settings_corpus_divergence::apply_permanent_log_cursor_divergence(&mut corpus);
    crate::settings_corpus_divergence::apply_permanent_speech_pack_engine_description_divergence(
        &mut corpus,
    );
    corpus
});

pub fn corpus() -> Value {
    CORPUS.clone()
}

/// Where a journal keeps its trash.
pub fn trash_dir(root: &Path) -> PathBuf {
    root.join(solstone_core_trash::TRASH_DIR)
}

pub fn established_root() -> TempDir {
    root_with_config(established_config())
}

pub fn phase_root(phase: &str) -> TempDir {
    match phase {
        "established" => established_root(),
        "rich" => root_with_config(rich_config()),
        "tokened" => {
            let mut config = rich_config();
            config["env"]["PLAUD_ACCESS_TOKEN"] =
                Value::String("plaud-token-MUST-NOT-LEAK".to_owned());
            root_with_config(config)
        }
        "populated" => populated_root(),
        "corrupt" => corrupt_root(),
        "malformed" => root_with_config(malformed_config()),
        _ => panic!("known corpus phase: {phase}"),
    }
}

fn root_with_config(config: Value) -> TempDir {
    let root = TempDir::new().expect("temporary journal");
    write_json(root.path(), "config/journal.json", &config);
    root
}

fn established_config() -> Value {
    serde_json::json!({"setup": {"completed_at": 1_700_000_000_000_i64}})
}

fn rich_config() -> Value {
    serde_json::json!({
        "setup": {"completed_at": 1_700_000_000_000_i64},
        "identity": {"name":"Ada Lovelace", "preferred":"Ada", "bio":"first programmer", "pronouns":{"subject":"she","object":"her","possessive":"her","reflexive":"herself"}, "aliases":["ada","AAL"], "email_addresses":["ada@example.org"], "timezone":"Europe/London"},
        "journal":{"name":"Analytical Engine"},
        "support":{"enabled":true,"proactive":false,"anonymous_feedback":true,"portal_url":"https://support.example.org"},
        "env":{"PLAUD_ACCESS_TOKEN":""},
        "transcribe":{"backend":"parakeet","preserve_all":true,"confidential_audio":false,"parakeet":{"model_version":"v3","device":"auto","timeout_sec":120.0},"whisper":{"model":"large-v3"},"not_a_real_key":"should not survive projection"},
        "observe":{"tmux":{"enabled":false,"capture_interval":17}},
        "describe":{"max_extractions":42,"redact":["password","secret"],"categories":{}},
        "retention":{"raw_media":"days","raw_media_days":90,"per_stream":{"tmux":{"raw_media":"processed"}},"journal_logs":{"enabled":true,"days":14}},
        "processing":{},
        "convey":{"secret":"MUST-NOT-LEAK","password_hash":"MUST-NOT-LEAK","password":"MUST-NOT-LEAK","bind":"127.0.0.1"},
        "providers":{"active":{"provider":"unused"}},
        "service_key_validation":{"plaud":{"valid":false,"timestamp":"2026-01-01T00:00:00Z"},"bogus":{"valid":true}},
        "some_future_section":{"kept":true,"n":7}
    })
}

// Valid JSON carrying malformed KNOWN sections. The whole-file gate does not
// fire -- it parses -- so these reach the handlers untouched, which is exactly
// the shape a typed deserializer is tempted to reject outright. Mirrors the
// generator's `malformed` derivation from RICH.
fn malformed_config() -> Value {
    let mut config = rich_config();
    config["retention"]["raw_media"] = Value::String("sometimes".to_owned());
    config["retention"]["raw_media_days"] = Value::String("ninety".to_owned());
    config["observe"]["tmux"]["capture_interval"] = Value::String("five".to_owned());
    config["describe"]["max_extractions"] = Value::Null;
    config["describe"]["redact"] = Value::String("not-a-list".to_owned());
    config["identity"]["aliases"] = serde_json::json!({"not": "a list"});
    config
}

pub fn populated_root() -> TempDir {
    let root = TempDir::new().expect("temporary journal");
    let files = CORPUS["phases"]["populated"]["_journal_tree"]["files"]
        .as_object()
        .expect("populated tree");
    for (relative, value) in files {
        let target = root.path().join(relative);
        fs::create_dir_all(target.parent().expect("parent")).expect("tree parent");
        match value.as_str().expect("tree text") {
            "<BINARY>" if relative.ends_with("audio.flac") => {
                fs::write(target, vec![0_u8; 4096]).expect("audio")
            }
            "<BINARY>" if relative.ends_with("monitor_1_diff.png") => {
                fs::write(target, vec![0_u8; 2048]).expect("screen")
            }
            "<BINARY>" => panic!("unknown binary fixture file: {relative}"),
            text => fs::write(target, text).expect("tree file"),
        }
    }
    root
}

pub fn corrupt_root() -> TempDir {
    let root = TempDir::new().expect("temporary journal");
    fs::create_dir_all(root.path().join("config")).expect("config directory");
    fs::write(
        root.path().join("config/journal.json"),
        "{\"identity\": {\"name\": \"Ada\",\n",
    )
    .expect("corrupt config");
    root
}

pub fn shell_router(root: &Path) -> Router {
    solstone_core_convey_shell::router(root.to_path_buf())
}

pub fn request_path(case: &str) -> String {
    let name = case.strip_prefix("GET ").expect("GET case");
    let translated = match name {
        "api/facet/absent" => "api/facet/no-such-facet",
        "api/facet/absent/logs" => "api/facet/no-such-facet/logs",
        "api/facet/absent/activities" => "api/facet/no-such-facet/activities",
        "api/icons?q=sett" => "api/icons?q=sett&limit=5",
        "api/icons?q=hea" => "api/icons?q=hea&limit=8",
        "api/icons?q=zzzznomatch" => "api/icons?q=zzzznomatch&limit=5",
        other => other,
    };
    format!("/app/settings/{translated}")
}

fn write_json(root: &Path, relative: &str, value: &Value) {
    let target = root.join(relative);
    fs::create_dir_all(target.parent().expect("parent")).expect("directory");
    fs::write(
        target,
        format!("{}\n", serde_json::to_string_pretty(value).expect("JSON")),
    )
    .expect("config");
}
