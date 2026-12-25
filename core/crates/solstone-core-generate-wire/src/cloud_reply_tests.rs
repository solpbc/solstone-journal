// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The four personal cloud connections, from the call to the finished response.
//!
//! A cloud call can only be aimed at a local server through the process
//! environment, so each connection's calls run in a child of this test binary
//! while this process answers as the provider.

use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use solstone_core_generate::{
    Cancellation, ContentPart, GenerateRequest, GenerateResponse, encode_one_shot_response,
};

use crate::credential_binding::loopback::read_http;
use crate::overrides::BASE_URL_OVERRIDE_ENV;

const TEST: &str = "cloud_reply_tests::every_connection_finishes_its_replies_the_same_way";
const CONNECTION_ENV: &str = "SOLSTONE_CLOUD_REPLY_CONNECTION";
const JOURNALS_ENV: &str = "SOLSTONE_CLOUD_REPLY_JOURNALS";
const CONNECTIONS: [&str; 4] = ["anthropic", "openai", "google", "chatgpt"];
/// Marks a raw provider reply, so a refusal that repeats one can be told apart.
const REPLY_MODEL: &str = "reply-model";

#[derive(Clone, Copy, PartialEq)]
enum Cancel {
    Never,
    /// While the provider is answering, before anything is recorded.
    WhileWaiting,
    /// Once the usage row is on disk.
    OnceRecorded,
}

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    status: u16,
    text: &'static str,
    at_ceiling: bool,
    usage: bool,
    /// Something is in the way of the usage log.
    log_blocked: bool,
    thinking: bool,
    context: &'static str,
    json: bool,
    /// The answer once its schema has trimmed it.
    trimmed: Option<&'static str>,
    cancel: Cancel,
    /// The finish reason of an answer, or the reason code of a refusal.
    ends: &'static str,
    /// Where Anthropic's reply ends differently.
    anthropic_ends: Option<&'static str>,
    usage_rows: usize,
    unfinished_rows: usize,
}

const ANSWER: Case = Case {
    name: "answer",
    status: 200,
    text: "a finished answer",
    at_ceiling: false,
    usage: true,
    log_blocked: false,
    thinking: false,
    context: "test",
    json: false,
    trimmed: None,
    cancel: Cancel::Never,
    ends: "stop",
    anthropic_ends: None,
    usage_rows: 1,
    unfinished_rows: 0,
};
const BLANK: Case = Case {
    name: "blank",
    text: " ",
    ends: "provider_response_invalid",
    ..ANSWER
};
const FAILED: Case = Case {
    name: "failed",
    status: 500,
    ends: "provider_unavailable",
    usage_rows: 0,
    ..ANSWER
};
const CASES: &[Case] = &[
    ANSWER,
    Case {
        name: "thought-answer",
        thinking: true,
        ..ANSWER
    },
    Case {
        name: "no-usage",
        usage: false,
        anthropic_ends: Some("provider_response_invalid"),
        usage_rows: 0,
        ..ANSWER
    },
    Case {
        name: "blocked-log",
        log_blocked: true,
        usage_rows: 0,
        ..ANSWER
    },
    BLANK,
    Case {
        name: "private-blank",
        context: crate::FACET_DESCRIPTION_CONTEXT,
        ..BLANK
    },
    Case {
        name: "unlogged-blank",
        context: crate::PRIVATE_GLOW_WORDS_CONTEXT,
        usage_rows: 0,
        ..BLANK
    },
    // Only Anthropic returns its thinking, which is how a budget spent on
    // thinking is known when no thinking token count comes back.
    Case {
        name: "thought-to-the-ceiling",
        thinking: true,
        at_ceiling: true,
        anthropic_ends: Some("thinking_consumed_budget"),
        ..BLANK
    },
    Case {
        name: "capped-text",
        at_ceiling: true,
        ends: "max_tokens",
        unfinished_rows: 1,
        ..ANSWER
    },
    Case {
        name: "capped-json",
        text: "{\"answer\": \"cut",
        at_ceiling: true,
        json: true,
        ends: "incomplete_json_length",
        unfinished_rows: 1,
        ..ANSWER
    },
    Case {
        name: "off-schema",
        text: "{}",
        json: true,
        ..ANSWER
    },
    Case {
        name: "over-length",
        text: "{\"answer\":\"longer than allowed\"}",
        json: true,
        trimmed: Some("{\"answer\":\"longer\"}"),
        ..ANSWER
    },
    FAILED,
    Case {
        name: "failed-then-cancelled",
        cancel: Cancel::WhileWaiting,
        ..FAILED
    },
    Case {
        name: "cancelled-while-waiting",
        cancel: Cancel::WhileWaiting,
        ends: "cancelled",
        usage_rows: 0,
        ..ANSWER
    },
    Case {
        name: "cancelled-once-recorded",
        cancel: Cancel::OnceRecorded,
        ends: "cancelled",
        ..ANSWER
    },
];

#[test]
fn every_connection_finishes_its_replies_the_same_way() {
    if let Ok(connection) = std::env::var(CONNECTION_ENV) {
        let journals = std::env::var(JOURNALS_ENV).expect("journals folder");
        for case in CASES {
            call(&connection, case, &Path::new(&journals).join(case.name));
        }
        return;
    }
    for connection in CONNECTIONS {
        let journals = tempfile::tempdir().expect("journals folder");
        let (url, asked) = serve(connection, journals.path());
        let mut calls = Command::new(std::env::current_exe().expect("test binary"));
        calls
            .args(["--exact", TEST, "--nocapture"])
            .env_clear()
            .env(CONNECTION_ENV, connection)
            .env(JOURNALS_ENV, journals.path())
            .env(BASE_URL_OVERRIDE_ENV, url);
        // Windows needs its system directory to start networking.
        #[cfg(windows)]
        calls.env(
            "SystemRoot",
            std::env::var_os("SystemRoot").expect("SystemRoot"),
        );
        let output = calls.output().expect("run the calls");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{connection}: {stderr}");
        assert_eq!(
            stderr.matches("generate token usage log failed").count(),
            CASES.iter().filter(|case| case.log_blocked).count(),
            "{connection}: {stderr}"
        );
        // One request each: nothing here is worth a second paid call.
        assert_eq!(
            *asked.lock().expect("requests"),
            CASES.iter().map(|case| case.name).collect::<Vec<_>>(),
            "{connection}"
        );
        for case in CASES {
            check(connection, case, &journals.path().join(case.name));
        }
    }
}

fn check(connection: &str, case: &Case, journal: &Path) {
    let at = format!("{connection}, {}", case.name);
    let response: Value =
        serde_json::from_slice(&fs::read(journal.join("response")).expect("response"))
            .expect("response JSON");
    let anthropic = connection == "anthropic";
    let ends = case
        .anthropic_ends
        .filter(|_| anthropic)
        .unwrap_or(case.ends);
    match response["outcome"].as_str().expect("outcome") {
        "generated" => {
            assert_eq!(response["finish_reason"], ends, "{at}");
            assert_eq!(response["text"], case.trimmed.unwrap_or(case.text), "{at}");
            assert_eq!(response["model"], REPLY_MODEL, "{at}");
            assert_eq!(response["usage"]["output_tokens"] == 3, case.usage, "{at}");
            assert_eq!(
                response["thinking"].is_object(),
                case.thinking && anthropic,
                "{at}"
            );
            assert!(response.get("hints_applied").is_none(), "{at}");
            let validation = &response["schema_validation"];
            if case.trimmed.is_some() {
                assert_eq!(validation["valid"], true, "{at}");
                assert_eq!(validation["truncated"], json!(["/answer"]), "{at}");
            } else if case.json {
                assert_eq!(validation["valid"], false, "{at}");
                assert_eq!(validation["errors"][0]["constraint"], "required", "{at}");
            } else {
                assert!(validation.is_null(), "{at}");
            }
        }
        "refused" => {
            assert_eq!(response["reason_code"], ends, "{at}");
            assert_eq!(response["provider"], connection, "{at}");
            // The refusal repeats the reply when the provider failed, or when
            // an answer outside a private context was blank.
            let blank = ends == BLANK.ends && case.text == BLANK.text;
            let repeats =
                case.status != 200 || (blank && !crate::validation::private_answer(case.context));
            let detail = response["detail"].as_str().expect("detail");
            assert_eq!(detail.contains(REPLY_MODEL), repeats, "{at}: {detail}");
        }
        other => assert_eq!(other, ends, "{at}"),
    }
    if ends != "cancelled" {
        assert_eq!(response["id"], case.name, "{at}");
    }

    let usage = rows(&journal.join("tokens"));
    assert_eq!(usage.len(), case.usage_rows, "{at}: {usage:?}");
    for row in &usage {
        assert_eq!(row["provider"], connection, "{at}");
        assert_eq!(row["model"], REPLY_MODEL, "{at}");
        assert_eq!(row["context"], case.context, "{at}");
        assert_eq!(row["usage"]["input_tokens"], 5, "{at}");
        assert_eq!(row["usage"]["output_tokens"], 3, "{at}");
    }
    let unfinished = rows(&journal.join(crate::incomplete_answer::INCOMPLETE_ANSWERS_DIR));
    assert_eq!(unfinished.len(), case.unfinished_rows, "{at}");
    for row in &unfinished {
        assert_eq!(row["answer_head"], case.text, "{at}");
    }
}

fn rows(folder: &Path) -> Vec<Value> {
    let Ok(files) = fs::read_dir(folder) else {
        return Vec::new();
    };
    files
        .map(|file| file.expect("day file").path())
        .filter(|path| path.extension().is_some_and(|ending| ending == "jsonl"))
        .flat_map(|path| {
            fs::read_to_string(path)
                .expect("day file")
                .lines()
                .map(|line| serde_json::from_str(line).expect("row"))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Make one call the way a Generate process does, and leave its response in the journal.
fn call(connection: &str, case: &Case, journal: &Path) {
    let config = json!({
        "env": {
            "ANTHROPIC_API_KEY": "test-key",
            "OPENAI_API_KEY": "test-key",
            "GOOGLE_API_KEY": "test-key",
        },
        "providers": {"active": {"provider": connection, "model": "asked-model"}},
    });
    fs::create_dir_all(journal.join("config")).expect("config folder");
    fs::write(
        journal.join("config").join("journal.json"),
        config.to_string(),
    )
    .expect("config");
    if connection == "chatgpt" {
        solstone_core_chatgpt_auth::write_test_credential(journal, true).expect("sign-in");
    }
    if case.log_blocked {
        fs::write(journal.join("tokens"), "").expect("blocked log");
    }
    let request = GenerateRequest {
        id: Some(case.name.into()),
        context: case.context.into(),
        contents: vec![ContentPart::Text {
            text: format!("case <{}>", case.name),
        }],
        system_instruction: None,
        temperature: 0.0,
        max_output_tokens: 64,
        timeout_s: Some(30.0),
        json_output: case.json,
        json_schema: case.json.then(|| {
            json!({
                "type": "object",
                "properties": {"answer": {"type": "string", "maxLength": 6, "x-truncate": true}},
                "required": ["answer"],
                "additionalProperties": false,
            })
        }),
        // A cloud connection honours neither hint, so it reports neither.
        attempt_index: 1,
        exclusive_admission: true,
        overflow_text: None,
        transport_retries: None,
    };
    let (answering, recorded) = (journal.join("answering"), journal.join("tokens"));
    let cancelled = || match case.cancel {
        Cancel::Never => false,
        Cancel::WhileWaiting => answering.exists(),
        Cancel::OnceRecorded => !rows(&recorded).is_empty(),
    };
    let response = crate::respond(
        &request,
        &crate::EndpointRuntime::new(1),
        journal,
        |_| None,
        &Cancellation::from_fn(&cancelled),
    )
    .expect("a response");
    let response = match response {
        GenerateResponse::Cancelled => json!({"outcome": "cancelled"}).to_string(),
        response => encode_one_shot_response(&response).expect("response JSON"),
    };
    fs::write(journal.join("response"), response).expect("response");
}

type Asked = Arc<Mutex<Vec<&'static str>>>;

/// Answer as the provider, each request with the reply of the case it names.
fn serve(connection: &'static str, journals: &Path) -> (String, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("provider");
    let url = format!("http://{}", listener.local_addr().expect("address"));
    let asked = Asked::default();
    let (journals, seen) = (journals.to_owned(), Arc::clone(&asked));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.expect("request");
            let request = read_http(&mut stream).body;
            let case = CASES
                .iter()
                .find(|case| request.contains(&format!("<{}>", case.name)))
                .expect("a known case");
            seen.lock().expect("requests").push(case.name);
            fs::write(journals.join(case.name).join("answering"), "").expect("marker");
            let body = reply(connection, case);
            let _ = write!(
                stream,
                "HTTP/1.1 {} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                case.status,
                body.len()
            );
        }
    });
    (url, asked)
}

fn reply(connection: &str, case: &Case) -> String {
    if case.status != 200 {
        return json!({"error": {"message": REPLY_MODEL}}).to_string();
    }
    let mut body = match connection {
        "anthropic" => json!({
            "model": REPLY_MODEL,
            "content": [{"type": "text", "text": case.text}],
            "stop_reason": if case.at_ceiling { "max_tokens" } else { "end_turn" },
            "usage": {"input_tokens": 5, "output_tokens": 3},
        }),
        "google" => json!({
            "modelVersion": REPLY_MODEL,
            "candidates": [{
                "content": {"parts": [{"text": case.text}]},
                "finishReason": if case.at_ceiling { "MAX_TOKENS" } else { "STOP" },
            }],
            "usageMetadata": {"promptTokenCount": 5, "candidatesTokenCount": 3},
        }),
        _ => json!({
            "model": REPLY_MODEL,
            "status": if case.at_ceiling { "incomplete" } else { "completed" },
            "output": [{"type": "message", "content": [{"type": "output_text", "text": case.text}]}],
            "usage": {"input_tokens": 5, "output_tokens": 3},
        }),
    };
    if !case.usage {
        let fields = body.as_object_mut().expect("reply");
        fields.remove("usage");
        fields.remove("usageMetadata");
    }
    if case.thinking && connection == "anthropic" {
        body["content"]
            .as_array_mut()
            .expect("content")
            .insert(0, json!({"type": "thinking", "thinking": "work"}));
    }
    if connection == "chatgpt" {
        let ending = body["status"].as_str().expect("status").to_owned();
        let item = json!({"type": "response.output_item.done", "item": body["output"][0]});
        let end = json!({"type": format!("response.{ending}"), "response": body});
        return format!("data: {item}\n\ndata: {end}\n\n");
    }
    body.to_string()
}
