// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use sha2::{Digest, Sha256};
use solstone_core_top::{
    AnsiTopStyle, BrainHealthState, FrameSample, PlainTopStyle, render_frame, render_frame_in,
    transform_trusted_render,
};

mod support;

const FIXTURE: &str = include_str!("../../../fixtures/top_reference.json");

#[test]
fn all_retained_render_sources_transform_to_approved_digests() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let expected = [
        (
            "empty",
            "b6817fab3ca0d9651bffda8c7eca48949348ab7b2ca24daa6851ed668f14fe85",
        ),
        (
            "one",
            "af39e19c62ed6baedb26f7cc3798fa55566dc3d32436c50b9dabcebf4a5e913e",
        ),
        (
            "full",
            "084c91241e80a0d6f92dde8c01017ab587ea12ec6bfa079ab42f7e8504135b7b",
        ),
        (
            "wide",
            "6052ee8e8e36b8ad485bfa2b732b0d982d13c7e9643d07425ffe242fc0f1002b",
        ),
        (
            "think-failed",
            "1166672137ab25c3ab165f933371a54961a9957f6ae89773f065f91a4d71deea",
        ),
        (
            "brain-supplied",
            "8d312ca8d0655e682da231273803b6a29f86c467f6cd92ce781c45fbb0a6d686",
        ),
        (
            "observe-idle",
            "3b0323aec7036f6c8a5147e224be986c27caf7f6195a636f1c41347eb8d053ab",
        ),
        (
            "observe-tmux-yellow",
            "aaa9f5eb060d2c1f5a983daf3f64f0091e99589972e82253d618008d9dba6030",
        ),
        (
            "observe-tmux-yellow-upper",
            "aaa9f5eb060d2c1f5a983daf3f64f0091e99589972e82253d618008d9dba6030",
        ),
        (
            "last-selected",
            "e64150043b4a6a03007aabd9e4117dbbaeaab1117c809bdb859a3d4b7eeafbec",
        ),
    ];
    for case in fixture["renders"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let width = case["width"].as_u64().unwrap() as usize;
        let expected_render = transform_trusted_render(case["render"].as_str().unwrap(), width);
        let production_render = render_frame(
            &support::state_for_render_case(name),
            FrameSample {
                wall_seconds: 100.0,
                monotonic_seconds: 100.0,
            },
            width,
            &PlainTopStyle,
        );
        assert_eq!(production_render, expected_render, "{name}");
        let actual = format!("{:x}", Sha256::digest(expected_render.as_bytes()));
        assert_eq!(
            Some(actual.as_str()),
            expected
                .iter()
                .find(|(candidate, _)| *candidate == name)
                .map(|(_, digest)| *digest),
            "{name}"
        );
    }
}

#[test]
fn payload_token_spellings_are_not_trusted_framing() {
    let rendered = transform_trusted_render("<BOLD>ab\u{e000}<RED>\u{e001}cd", 9);
    assert_eq!(rendered, "<BOLD>ab<RED>cd");
    assert_eq!(
        transform_trusted_render("<BOLD>ab<RED>cd", 3),
        "<BOLD>ab<RED>c<NORMAL>"
    );
}

#[test]
fn untrusted_state_payloads_remain_inert_tokens() {
    let mut state = support::state_for_render_case("empty");
    state
        .command_queues
        .insert("<RED>abcdef".into(), serde_json::json!(1));
    state.think_running = true;
    state.think_status = [
        ("mode".into(), serde_json::json!("<RED>")),
        ("day".into(), serde_json::json!("<GREEN>")),
        ("segment".into(), serde_json::json!("<YELLOW>")),
        ("agents_total".into(), serde_json::json!(1)),
        ("agents_completed".into(), serde_json::json!(0)),
    ]
    .into();
    let rendered = render_frame(
        &state,
        FrameSample {
            wall_seconds: 100.0,
            monotonic_seconds: 100.0,
        },
        40,
        &PlainTopStyle,
    );
    assert!(rendered.contains("<RED>abcdef ×1"));
    assert!(rendered.contains("[<RED>] <GREEN>/<YELLOW>"));
    assert_eq!(
        transform_trusted_render("<BOLD>\u{e000}<RED>\u{e001}abc", 6),
        "<BOLD><RED>a<NORMAL>"
    );
}

const TOKENS: [&str; 12] = [
    "<HOME>",
    "<CLEAR>",
    "<BOLD>",
    "<DIM>",
    "<CYAN>",
    "<GREEN>",
    "<MAGENTA>",
    "<RED>",
    "<SELECT>",
    "</SELECT>",
    "<YELLOW>",
    "<NORMAL>",
];

fn without_owned_ansi(mut rendered: String) -> String {
    for sequence in [
        "\u{1b}[H",
        "\u{1b}[2J",
        "\u{1b}[1m",
        "\u{1b}[2m",
        "\u{1b}[31m",
        "\u{1b}[32m",
        "\u{1b}[33m",
        "\u{1b}[35m",
        "\u{1b}[36m",
        "\u{1b}[7m",
        "\u{1b}[27m",
        "\u{1b}[0m",
    ] {
        rendered = rendered.replace(sequence, "");
    }
    assert!(!rendered.contains('\u{1b}'), "untrusted ESC reached output");
    rendered
}

fn assert_no_private_markers(rendered: &str) {
    assert!(!rendered.contains(['\u{e000}', '\u{e001}', '\u{e002}', '\u{e003}']));
}

#[test]
fn observe_and_service_payload_tokens_are_literal_and_service_identity_is_raw() {
    for token in TOKENS {
        let payload = format!("x{token}y");
        let mut state = support::state_for_render_case("empty");
        state
            .observe_status
            .insert("mode".into(), serde_json::json!("idle"));
        state
            .observe_status
            .insert("stream".into(), serde_json::json!(payload));
        state.services.push(serde_json::json!({
            "name": payload, "pid": 1, "ref": "service", "uptime_seconds": 0
        }));
        state
            .service_status
            .insert(payload.clone(), ("started".into(), 100.0));
        let rendered = render_frame(
            &state,
            FrameSample {
                wall_seconds: 100.0,
                monotonic_seconds: 100.0,
            },
            512,
            &AnsiTopStyle,
        );
        assert_no_private_markers(&rendered);
        let text = without_owned_ansi(rendered);
        assert!(text.contains(&format!("✓ {payload}")), "{token}: {text:?}");
        assert!(
            text.matches(&payload).count() >= 2,
            "service and Observe should both retain {token}: {text:?}"
        );
    }
}

#[test]
fn every_dynamic_row_family_escapes_private_markers_and_controls() {
    let hostile = "z\u{e000}\u{e001}\u{e002}\u{e003}\u{1b}";
    let mut state = support::state_for_render_case("empty");
    state.services.push(serde_json::json!({
        "name": hostile, "pid": 1, "ref": "service", "uptime_seconds": 0
    }));
    state
        .service_status
        .insert(hostile.into(), ("started".into(), 100.0));
    state.last_log_lines.insert(
        "service".into(),
        serde_json::json!([{"seconds":0}, "stderr", format!("log-{hostile}")]),
    );
    state.running_tasks.insert(
        "task".into(),
        serde_json::json!({"name":hostile,"pid":2,"ref":"task"}),
    );
    state.last_log_lines.insert(
        "task".into(),
        serde_json::json!([{"seconds":0}, "stdout", format!("task-log-{hostile}")]),
    );
    state.finished_tasks.insert(
        "ghost".into(),
        serde_json::json!({"name":hostile,"exit_code":0}),
    );
    state
        .command_queues
        .insert(format!("queue-{hostile}"), serde_json::json!(1));
    state
        .observe_status
        .insert("mode".into(), serde_json::json!("idle"));
    state.observe_status.insert(
        "stream".into(),
        serde_json::json!(format!("observe-{hostile}")),
    );
    state.think_running = true;
    state.think_status = [
        ("mode".into(), serde_json::json!(hostile)),
        ("day".into(), serde_json::json!(hostile)),
        ("segment".into(), serde_json::json!(hostile)),
        ("agents_total".into(), serde_json::json!(1)),
        ("agents_completed".into(), serde_json::json!(0)),
        ("current_agents".into(), serde_json::json!([hostile])),
    ]
    .into();
    state.brain_health_state = BrainHealthState::Available {
        observed_at_monotonic: 100.0,
    };
    state.brain_health = Some(serde_json::json!({"lines":[format!("brain-{hostile}")]}));
    state
        .crashed
        .push(serde_json::json!({"name":hostile,"restart_attempts":1}));

    let rendered = render_frame(
        &state,
        FrameSample {
            wall_seconds: 100.0,
            monotonic_seconds: 100.0,
        },
        512,
        &AnsiTopStyle,
    );
    assert_no_private_markers(&rendered);
    let text = without_owned_ansi(rendered);
    for escaped in ["\\u{e000}", "\\u{e001}", "\\u{e002}", "\\u{e003}", "\\x1b"] {
        assert!(text.contains(escaped), "missing {escaped}: {text:?}");
    }
    for prefix in ["log-z", "task-log-z", "queue-z", "observe-z", "brain-z"] {
        assert!(text.contains(prefix), "missing {prefix}: {text:?}");
    }
}

#[test]
fn operational_log_clipping_never_splits_tokens_or_sanitizer_atoms() {
    for payload in TOKENS.into_iter().chain(["\u{e000}", "\u{1b}"]) {
        let sanitized = match payload {
            "\u{e000}" => "\\u{e000}",
            "\u{1b}" => "\\x1b",
            value => value,
        };
        for available in 0..=sanitized.chars().count() + 1 {
            let mut state = support::state_for_render_case("empty");
            state.services.push(serde_json::json!({
                "name":"svc", "pid":1, "ref":"service", "uptime_seconds":0
            }));
            state.last_log_lines.insert(
                "service".into(),
                serde_json::json!([{"seconds":0}, "stderr", payload]),
            );
            let rendered = render_frame(
                &state,
                FrameSample::default(),
                63 + available,
                &AnsiTopStyle,
            );
            assert_no_private_markers(&rendered);
            let text = without_owned_ansi(rendered);
            let row = text
                .lines()
                .find(|line| line.contains("svc"))
                .expect("service row");
            assert!(
                row.chars().count() <= 63 + available,
                "{payload:?}/{available}: {row:?}"
            );
            if matches!(payload, "\u{e000}" | "\u{1b}")
                && let Some(start) = row.rfind('\\')
            {
                assert_eq!(
                    &row[start..],
                    sanitized,
                    "atom split at {available}: {row:?}"
                );
            }
        }
    }
}

#[test]
fn single_service_footer_matches_empty_and_stays_localized() {
    let sample = FrameSample {
        wall_seconds: 100.0,
        monotonic_seconds: 100.0,
    };
    let empty_state = support::state_for_render_case("empty");
    let one_state = support::state_for_render_case("one");

    let de_empty = render_frame_in("de", &empty_state, sample, 80, &PlainTopStyle);
    let de_one = render_frame_in("de", &one_state, sample, 80, &PlainTopStyle);
    let en_one = render_frame_in("en-US", &one_state, sample, 80, &PlainTopStyle);

    let de_empty_footer = de_empty.lines().last().expect("de empty footer");
    let de_one_footer = de_one.lines().last().expect("de one footer");
    let en_one_footer = en_one.lines().last().expect("en one footer");

    assert_eq!(de_one_footer, de_empty_footer);
    assert_ne!(de_one_footer, en_one_footer);
}

#[test]
fn think_section_renders_duration_only_when_positive_and_omits_dangling_separator() {
    let sample = FrameSample {
        wall_seconds: 100.0,
        monotonic_seconds: 100.0,
    };
    let think_line = |fields: [(&str, serde_json::Value); 2],
                      duration_ms: Option<u64>,
                      failed_names: Option<serde_json::Value>| {
        let mut state = support::state_for_render_case("empty");
        state.think_running = false;
        state.think_last_completed = fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
        if let Some(ms) = duration_ms {
            state
                .think_last_completed
                .insert("duration_ms".to_owned(), serde_json::json!(ms));
        }
        if let Some(names) = failed_names {
            state
                .think_last_completed
                .insert("failed_names".to_owned(), names);
        }
        let rendered = render_frame(&state, sample, 120, &PlainTopStyle);
        rendered
            .lines()
            .skip_while(|line| !line.contains("<BOLD>Think<NORMAL>"))
            .nth(1)
            .expect("think body line")
            .to_owned()
    };

    let absent = think_line(
        [
            ("success", serde_json::json!(3)),
            ("failed", serde_json::json!(0)),
        ],
        None,
        None,
    );
    assert!(!absent.contains("s)"), "absent duration: {absent:?}");
    assert!(!absent.contains(" — "), "absent names: {absent:?}");

    let zero = think_line(
        [
            ("success", serde_json::json!(1)),
            ("failed", serde_json::json!(0)),
        ],
        Some(0),
        None,
    );
    assert!(!zero.contains("s)"), "placeholder zero duration: {zero:?}");

    let one_ms = think_line(
        [
            ("success", serde_json::json!(1)),
            ("failed", serde_json::json!(0)),
        ],
        Some(1),
        None,
    );
    assert!(
        one_ms.contains(" (0s)"),
        "positive sub-second 1ms: {one_ms:?}"
    );

    let half_second = think_line(
        [
            ("success", serde_json::json!(1)),
            ("failed", serde_json::json!(0)),
        ],
        Some(500),
        None,
    );
    assert!(
        half_second.contains(" (0s)"),
        "positive sub-second 500ms: {half_second:?}"
    );

    let one_second = think_line(
        [
            ("success", serde_json::json!(1)),
            ("failed", serde_json::json!(0)),
        ],
        Some(1000),
        None,
    );
    assert!(one_second.contains(" (1s)"), "1000ms: {one_second:?}");

    let legacy = think_line(
        [
            ("success", serde_json::json!(2)),
            ("failed", serde_json::json!(1)),
        ],
        Some(61234),
        Some(serde_json::json!(["agent-x"])),
    );
    assert!(legacy.contains(" (61s) — agent-x"), "legacy: {legacy:?}");

    let failed_without_names = think_line(
        [
            ("success", serde_json::json!(1)),
            ("failed", serde_json::json!(2)),
        ],
        None,
        Some(serde_json::json!([])),
    );
    assert!(
        !failed_without_names.contains(" — "),
        "no dangling separator: {failed_without_names:?}"
    );
    assert!(
        !failed_without_names.contains("s)"),
        "no fabricated duration: {failed_without_names:?}"
    );

    let failed_with_safe_name = think_line(
        [
            ("success", serde_json::json!(1)),
            ("failed", serde_json::json!(2)),
        ],
        None,
        Some(serde_json::json!(["sense"])),
    );
    assert!(
        failed_with_safe_name.ends_with(" — sense"),
        "partial safe names: {failed_with_safe_name:?}"
    );
}
