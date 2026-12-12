// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

fn recognizes(extension: &str, data: &[u8]) -> bool {
    recognize(extension, data) == Recognition::Transcript
}

const SLACK: &str = r#"[{"type":"message","ts":"1730000000.000123","user":"A","text":"hi"}]"#;
const PODCAST: &str = r#"{"version":"1.0","segments":[{"startTime":0,"endTime":1,"body":"hi"}]}"#;
const TSV: &str = "start\tend\ttext\n0\t120\tReady.";

#[test]
fn layouts_require_the_matching_extension_and_real_turns() {
    for (ext, input) in [
        (
            "json",
            r#"{"language":"en","text":"hi","segments":[{"start":0,"end":1,"text":"hi"}]}"#,
        ),
        (
            "json",
            r#"{"text":"hi","segments":[{"speaker":"A","start":0,"end":2,"text":"hi"}]}"#,
        ),
        ("json", PODCAST),
        ("json", SLACK),
        (
            "json",
            r#"{"type":"personal_chat","messages":[{"type":"message","date_unixtime":"1730000000","from_id":"user1","text":"hi"}]}"#,
        ),
        ("tsv", TSV),
        (
            "csv",
            "Speaker,Start Time,End Time,Sentence\r\nA,00:01,00:03,\"Hello, \"\"there\"\"\"",
        ),
        (
            "html",
            r#"<div class="page_body chat_page"><div class="history"><div class="message default"><div class="text">Hi</div></div></div></div>"#,
        ),
    ] {
        for candidate in ["json", "csv", "tsv", "html", "txt"] {
            assert_eq!(
                recognizes(candidate, input.as_bytes()),
                candidate == ext,
                "{candidate} {input}"
            );
        }
        assert!(recognizes(ext, format!("\u{feff}{input}").as_bytes()));
    }
    for (ext, input) in [
        ("tsv", "start\tend\ttext\n0\t1\t   "),
        (
            "csv",
            "Speaker,Start Time,End Time,Sentence\nA,00:01,00:03,\"open",
        ),
        ("json", r#"{"rows":[{"text":"hi"}]}"#),
        (
            "json",
            r#"{"type":"personal_chat","messages":[{"type":"message","date_unixtime":"1730000000","text":"hi"}]}"#,
        ),
        ("html", "<p>message history text</p>"),
    ] {
        assert!(!recognizes(ext, input.as_bytes()));
    }
    for version in [".", "1..2", ".2", "2.", "1.a"] {
        assert!(!recognizes(
            "json",
            PODCAST.replace("1.0", version).as_bytes()
        ));
    }
}

#[test]
fn byte_and_depth_limits_apply_before_turn_parsing() {
    for suffix in [0, 0xff] {
        let mut bytes = TSV.as_bytes().to_vec();
        bytes.push(suffix);
        assert!(!recognizes("tsv", &bytes));
    }
    // Exercise the shared byte limit with the first JSON format tried.
    let mut bytes = SLACK.as_bytes().to_vec();
    bytes.resize(MAX_STRUCTURED_EXPORT_BYTES, b' ');
    assert_eq!(recognize("json", &bytes), Recognition::Transcript);
    bytes.push(b' ');
    assert_eq!(recognize("json", &bytes), Recognition::NoMatch);
    for (levels, fits) in [(MAX_JSON_DEPTH - 1, true), (MAX_JSON_DEPTH, false)] {
        let extra = format!(r#""extra":{}0{},"#, "[".repeat(levels), "]".repeat(levels));
        let input = format!("{{{extra}{}", &PODCAST[1..]);
        assert_eq!(recognizes("json", input.as_bytes()), fits);
    }
}

#[test]
fn telegram_offsets_never_invent_an_instant() {
    let time =
        |suffix: &str| parse_telegram_html_title_time(&format!("01.04.2026 11:05:00 UTC{suffix}"));
    for invalid in [
        "+1é1",
        "+-2147483648:0",
        "+00:-1",
        "-2400",
        "+03:00003",
        "+000:03",
        "+01:1",
    ] {
        assert_eq!(time(invalid), None);
        let html = format!(
            r#"<div class="page_body chat_page"><div class="history">
            <div class="message default"><div class="date details" title="01.04.2026 11:05:00 UTC{invalid}"></div>
            <div class="text">Hello</div></div></div></div>"#
        );
        let messages = parse_telegram_html(&html).unwrap();
        assert_eq!(messages[0].text, "Hello");
        assert_eq!(messages[0].timing, StructuredTiming::NoSendInstant);
    }
    for valid in ["+03:00", "+0300", "+3"] {
        assert_eq!(
            time(valid),
            Some(StructuredTiming::Sent(
                "2026-04-01T08:05:00Z".parse().unwrap()
            ))
        );
    }
}

#[test]
fn a_broken_export_cannot_become_an_ordinary_document() {
    let spaced = "Speaker, \"Start Time\", \"End Time\", Sentence\nA,00:01,00:03,Hi";
    assert!(parse_fireflies_csv(spaced).is_none());
    assert_eq!(recognize("csv", spaced.as_bytes()), Recognition::Unreadable);
    for (ext, input) in [
        ("tsv", "start\tend\ttext\n0\t1\t  "),
        (
            "csv",
            "Speaker,Start Time,End Time,Sentence\nA,00:01,00:03,\"open",
        ),
        (
            "html",
            r#"<div class="page_body chat_page"><div class="history"><div class="message default"><div class="text">"#,
        ),
    ] {
        assert_eq!(recognize(ext, input.as_bytes()), Recognition::Unreadable);
        for suffix in [0, 0xff] {
            let mut bytes = input.as_bytes().to_vec();
            bytes.push(suffix);
            assert_eq!(recognize(ext, &bytes), Recognition::Unreadable);
        }
    }
    for (ext, input) in [
        ("tsv", "product\tcount\nbooks\t2"),
        ("csv", "a,b\n1,2"),
        ("html", "<p>message history text</p>"),
    ] {
        assert_eq!(recognize(ext, input.as_bytes()), Recognition::NoMatch);
        for suffix in [0, 0xff] {
            let mut bytes = input.as_bytes().to_vec();
            bytes.push(suffix);
            assert_eq!(recognize(ext, &bytes), Recognition::NoMatch);
        }
    }
}

#[test]
fn a_quoted_header_survives_damage_to_the_following_record() {
    for separator in [
        "\n", "\r", "\r\n", "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        let spaced =
            format!("Speaker, \"Start Time\", \"End Time\", Sentence{separator}A,00:01,00:03,Hi");
        assert_eq!(recognize("csv", spaced.as_bytes()), Recognition::Unreadable);
    }
    // A Unicode separator can also be trimming whitespace inside a
    // strict CSV cell. Neither reader's row boundaries subsume the other.
    let unquoted = "Speaker,\u{2028}Start Time,End Time,Sentence\nA,00:01,00:03,Hi";
    assert_eq!(
        recognize("csv", unquoted.as_bytes()),
        Recognition::Transcript
    );
    assert_eq!(
        recognize("csv", format!("{unquoted}\0").as_bytes()),
        Recognition::Unreadable
    );
    for space in ["\r", "\n", "\r\n", "\u{2028}"] {
        for (index, _) in FIREFLIES_HEADER.iter().enumerate() {
            let mut fields = FIREFLIES_HEADER.map(String::from);
            fields[index] = format!("\"{space}{}{space}\"", fields[index]);
            let header = fields.join(",");
            let input = format!("{header}\nA,00:01,00:03,Hi");
            assert_eq!(recognize("csv", input.as_bytes()), Recognition::Transcript);
            let broken = format!("{header}\nA,00:01,00:03,\"Hi");
            assert_eq!(recognize("csv", broken.as_bytes()), Recognition::Unreadable);
            for suffix in [0, 0xff] {
                let mut bytes = input.as_bytes().to_vec();
                bytes.push(suffix);
                assert_eq!(recognize("csv", &bytes), Recognition::Unreadable);
            }
        }
    }
}
