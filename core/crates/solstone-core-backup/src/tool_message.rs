// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the backup tool said went wrong, fit to keep and to show the owner.

use regex::Regex;
use serde_json::Value;

/// The report box holds 4,000 characters.
const LONGEST: usize = 4_000;
const FIRST: usize = 2_000;
const LAST: usize = 1_990;
const RETRY: &str = " returned error, retrying after ";

/// An error of the journal's own, to show the owner and send with a report. Of
/// one that could name a file only what the system called it is left, if it did:
/// a path can tell of a person or a place.
pub fn without_a_path(error: impl ToString) -> Option<String> {
    let text = error.to_string();
    // The system's own words for a disk that fails have a slash in them.
    if !text.replace("Input/output", "").contains(['/', '\\']) {
        return Some(text);
    }
    let (_, code) = text.rsplit_once("(os error ")?;
    let code = code.split_once(')')?.0.parse().ok()?;
    Some(std::io::Error::from_raw_os_error(code).to_string())
}

/// The first error of the system's in what a step that failed kept, by the name
/// the system has for it.
pub fn system_error(kept: &impl std::fmt::Debug) -> Option<String> {
    let kept = format!("{kept:?}");
    let code = Regex::new(r"(?:Os \{ code: |\(os error )(-?[0-9]+)").ok()?;
    let code = code.captures(&kept)?.get(1)?.as_str().parse().ok()?;
    Some(std::io::Error::from_raw_os_error(code).to_string())
}

/// The message in what the tool wrote to stderr, without any of `secrets`.
/// `None` when it said nothing, or when `repository` could hold a key itself.
pub fn tool_message(stderr: &str, secrets: &[String], repository: &str) -> Option<String> {
    if !plain_address(repository) {
        return None;
    }
    // Shortened last: half a secret would match nothing.
    let text = without_queries(&without_secrets(&messages(stderr), secrets)?)?;
    let text = without_frames(&last_retry_only(&text))?;
    let text: String = text
        .chars()
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .collect();
    let text = text.trim();
    (!text.is_empty()).then(|| shortened(text))
}

/// The hosted transport's fixed settings. Taking them for keys refuses any path
/// with "s3" in it, corrupts JSON booleans and blanks words in a message.
/// Unknown names and unexpected values stay protected.
pub fn public_setting(name: &str, value: &str) -> bool {
    matches!(
        (name, value),
        ("RCLONE_CONFIG_SPB_TYPE", "s3")
            | ("RCLONE_CONFIG_SPB_PROVIDER", "Cloudflare")
            | ("RCLONE_CONFIG_SPB_ENV_AUTH", "false")
            | ("RCLONE_CONFIG_SPB_REGION", "auto")
            | ("RCLONE_CONFIG_SPB_NO_CHECK_BUCKET", "true")
            | ("TZ", "UTC")
    )
}

/// A host, a bucket and a folder, and nothing a typed key could hide in.
pub(crate) fn plain_address(repository: &str) -> bool {
    Regex::new(
        r"^(?:s3:(?:https?://)?[A-Za-z0-9.-]+(?::[0-9]+)?(?:/[^@?#%:]*)?|b2:[A-Za-z0-9.-]+(?::[^@?#%:]*)?|rclone:spb:[^@?#%:]*)$",
    )
    .is_ok_and(|plain| plain.is_match(repository))
}

/// JSON records are unwrapped to their message. Other lines stay as they are.
fn messages(stderr: &str) -> String {
    let lines = stderr.lines().filter_map(|line| {
        let Ok(Value::Object(record)) = serde_json::from_str(line.trim()) else {
            return Some(line.to_owned());
        };
        let text = |value: Option<&Value>| value.and_then(Value::as_str).map(str::to_owned);
        match record.get("message_type").and_then(Value::as_str) {
            Some("error") => {
                let message = text(record.get("error").and_then(|error| error.get("message")))?;
                match text(record.get("item")) {
                    Some(item) if !item.is_empty() && !message.contains(&item) => {
                        Some(format!("{item}: {message}"))
                    }
                    _ => Some(message),
                }
            }
            Some("exit_error") => text(record.get("message")),
            _ => None,
        }
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// `None` when a secret can't be looked for, so nothing is kept unclean.
fn without_secrets(text: &str, secrets: &[String]) -> Option<String> {
    let mut secrets: Vec<&str> = secrets
        .iter()
        .map(|secret| secret.trim())
        .filter(|secret| !secret.is_empty())
        .collect();
    // One can start with another.
    secrets.sort_unstable_by_key(|secret| std::cmp::Reverse(secret.len()));
    secrets
        .into_iter()
        .try_fold(text.to_owned(), |text, secret| {
            let spelled: String = secret.chars().map(any_spelling).collect();
            let found = Regex::new(&spelled).ok()?;
            Some(found.replace_all(&text, "[redacted]").into_owned())
        })
}

/// One character as itself, escaped in JSON or percent-encoded. Tools encode
/// some of a key's characters and leave the others, so each is matched alone.
fn any_spelling(character: char) -> String {
    let itself = regex::escape(character.encode_utf8(&mut [0; 4]));
    let mut units = [0; 2];
    let escaped: String = character
        .encode_utf16(&mut units)
        .iter()
        .map(|unit| format!(r"\\u{unit:04x}"))
        .collect();
    let encoded: String = character
        .encode_utf8(&mut [0; 4])
        .bytes()
        .map(|byte| format!("%{byte:02x}"))
        .collect();
    let extra = match character {
        '"' | '\\' => format!(r"\\+{itself}|"),
        ' ' => r"\+|".to_owned(),
        _ => String::new(),
    };
    format!("(?:{extra}{itself}|(?i:{escaped}|{encoded}))")
}

/// An address's query can hold a signature. What follows it is often the cause.
fn without_queries(text: &str) -> Option<String> {
    let query = Regex::new(r#"(://[^\s"?]*)\?[^\s"]*"#).ok()?;
    Some(query.replace_all(text, "$1").into_owned())
}

/// The tool repeats itself while it retries, and its last try says why.
fn last_retry_only(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let last = lines.iter().rposition(|line| line.contains(RETRY));
    let kept = lines
        .iter()
        .enumerate()
        .filter(|(at, line)| Some(*at) == last || !line.contains(RETRY));
    kept.map(|(_, line)| *line).collect::<Vec<_>>().join("\n")
}

/// The tool prints where in its own code it was: a function, and under it a file
/// and line. That says nothing about the cause, and pushes it out of view.
fn without_frames(text: &str) -> Option<String> {
    let place = Regex::new(r"^\s+/\S+\.(?:go|s):[0-9]+$").ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let at_place = |at: usize| lines.get(at).is_some_and(|line| place.is_match(line));
    let kept = (0..lines.len()).filter(|&at| {
        let names_function = !lines[at].contains(char::is_whitespace) && at_place(at + 1);
        !at_place(at) && !names_function
    });
    Some(kept.map(|at| lines[at]).collect::<Vec<_>>().join("\n"))
}

/// `text` cut in the middle to what the report box holds.
pub fn shortened(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    if characters.len() <= LONGEST {
        return text.to_owned();
    }
    let first: String = characters[..FIRST].iter().collect();
    let last: String = characters[characters.len() - LAST..].iter().collect();
    format!("{first}\n…\n{last}")
}

#[cfg(test)]
#[path = "tool_message_tests.rs"]
mod tests;
