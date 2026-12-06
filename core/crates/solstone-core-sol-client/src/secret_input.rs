// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Secret input helpers (file, stdin, hidden interactive TTY prompt), zeroizing storage,
//! BYO credentials file parsing, and output redaction for host-local recovery/restore CLIs.

use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;

use serde_json::{Map, Value};
use zeroize::{Zeroize, Zeroizing};

/// Maximum size accepted for a recovery key or BYO credentials input file/stream.
const MAX_SECRET_BYTES: u64 = 64 * 1024;

/// A non-empty secret string zeroized on drop and redacted in `Debug`.
///
/// Intentionally does not implement `Display` so secrets cannot be accidentally
/// interpolated into formatted output or error strings.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretString(Zeroizing<String>);

impl SecretString {
    /// Trim surrounding whitespace and construct a `SecretString`, zeroizing `raw`.
    /// Returns `None` if blank.
    #[must_use]
    pub fn from_trimmed(mut raw: String) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            raw.zeroize();
            return None;
        }
        let owned = Zeroizing::new(trimmed.to_owned());
        raw.zeroize();
        Some(Self(owned))
    }

    /// Borrow the raw secret value strictly at the boundary where it is serialized.
    #[must_use]
    pub fn expose(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Where a recovery key should be read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretSource {
    File(PathBuf),
    Stdin,
    Prompt,
}

/// Error kind raised while reading or validating secret input.
///
/// Never carries raw secret bytes or JSON excerpts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretInputError {
    Empty,
    TooLarge,
    NotInteractive,
    Cancelled,
    ReadFailed(String),
    InvalidCredentialsJson,
    InvalidCredentialsField(&'static str),
}

fn read_bounded_utf8<R: Read>(reader: &mut R) -> Result<String, SecretInputError> {
    let mut raw = Zeroizing::new(Vec::new());
    let mut limited = reader.take(MAX_SECRET_BYTES + 1);
    limited
        .read_to_end(&mut raw)
        .map_err(|err| SecretInputError::ReadFailed(err.kind().to_string()))?;
    if raw.len() as u64 > MAX_SECRET_BYTES {
        return Err(SecretInputError::TooLarge);
    }
    let text = String::from_utf8(std::mem::take(&mut *raw)).map_err(|err| {
        let mut bytes = err.into_bytes();
        bytes.zeroize();
        SecretInputError::ReadFailed("invalid utf-8".to_owned())
    })?;
    Ok(text)
}

/// Read a non-empty trimmed secret from a file, stdin reader, or injected hidden prompt.
pub fn read_secret_with<R: Read, F>(
    source: &SecretSource,
    stdin: &mut R,
    prompt_text: &str,
    mut prompt_fn: F,
) -> Result<SecretString, SecretInputError>
where
    F: FnMut(&str) -> Result<String, SecretInputError>,
{
    let raw = match source {
        SecretSource::File(path) => {
            let mut file = fs::File::open(path)
                .map_err(|err| SecretInputError::ReadFailed(err.kind().to_string()))?;
            read_bounded_utf8(&mut file)?
        }
        SecretSource::Stdin => read_bounded_utf8(stdin)?,
        SecretSource::Prompt => prompt_fn(prompt_text)?,
    };
    SecretString::from_trimmed(raw).ok_or(SecretInputError::Empty)
}

/// Read a secret from the real filesystem, `stdin`, or a non-echoing interactive terminal.
pub fn read_secret(
    source: &SecretSource,
    prompt_text: &str,
) -> Result<SecretString, SecretInputError> {
    let mut stdin = io::stdin();
    read_secret_with(source, &mut stdin, prompt_text, read_hidden_tty)
}

/// Parsed BYO recovery credentials file with zeroizing secret fields and redacted `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct ByoCredentialsPayload {
    pub repository: String,
    pub backend: String,
    pub access_id: String,
    pub secret_key: SecretString,
    pub region: Option<String>,
}

impl fmt::Debug for ByoCredentialsPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ByoCredentialsPayload")
            .field("repository", &self.repository)
            .field("backend", &self.backend)
            .field("access_id", &self.access_id)
            .field("secret_key", &"<redacted>")
            .field("region", &self.region)
            .finish()
    }
}

impl ByoCredentialsPayload {
    /// Read and validate a BYO credentials JSON file without leaking secret values on error.
    pub fn from_file(path: &std::path::Path) -> Result<Self, SecretInputError> {
        let mut file = fs::File::open(path)
            .map_err(|err| SecretInputError::ReadFailed(err.kind().to_string()))?;
        let raw = Zeroizing::new(read_bounded_utf8(&mut file)?);
        Self::parse_json(raw.as_str())
    }

    /// Parse a BYO credentials JSON document (`s3` or `b2`) without echoing raw text in errors.
    pub fn parse_json(raw: &str) -> Result<Self, SecretInputError> {
        let mut value: Value =
            serde_json::from_str(raw).map_err(|_| SecretInputError::InvalidCredentialsJson)?;
        let Some(object) = value.as_object_mut() else {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsJson);
        };
        if let Some(kind) = object.get("kind").and_then(Value::as_str)
            && kind.trim() != "byo"
        {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField("kind"));
        }
        let Some(repository) = take_trimmed_string(object, "repository") else {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField("repository"));
        };
        let Some(backend) = take_trimmed_string(object, "backend") else {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField("backend"));
        };
        if backend != "s3" && backend != "b2" {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField("backend"));
        }
        let Some(creds) = object.get_mut("credentials").and_then(Value::as_object_mut) else {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField("credentials"));
        };
        let (access_field, secret_field) = if backend == "b2" {
            ("account_id", "account_key")
        } else {
            ("access_key_id", "secret_access_key")
        };
        let Some(access_id) = take_trimmed_string(creds, access_field) else {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField(access_field));
        };
        let Some(secret_raw) = take_raw_string(creds, secret_field) else {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField(secret_field));
        };
        let Some(secret_key) = SecretString::from_trimmed(secret_raw) else {
            zeroize_json_value(&mut value);
            return Err(SecretInputError::InvalidCredentialsField(secret_field));
        };
        let region = if backend == "s3" {
            take_trimmed_string(creds, "region")
        } else {
            None
        };
        zeroize_json_value(&mut value);
        Ok(Self {
            repository,
            backend,
            access_id,
            secret_key,
            region,
        })
    }

    /// Insert the BYO destination and credentials fields into a recovery-retry JSON payload.
    pub fn apply_to_payload(&self, target: &mut Map<String, Value>) {
        target.insert("kind".to_owned(), Value::String("byo".to_owned()));
        target.insert(
            "repository".to_owned(),
            Value::String(self.repository.clone()),
        );
        target.insert("backend".to_owned(), Value::String(self.backend.clone()));
        let mut creds = Map::new();
        if self.backend == "b2" {
            creds.insert(
                "account_id".to_owned(),
                Value::String(self.access_id.clone()),
            );
            creds.insert(
                "account_key".to_owned(),
                Value::String(self.secret_key.expose().to_owned()),
            );
        } else {
            creds.insert(
                "access_key_id".to_owned(),
                Value::String(self.access_id.clone()),
            );
            creds.insert(
                "secret_access_key".to_owned(),
                Value::String(self.secret_key.expose().to_owned()),
            );
            if let Some(region) = &self.region {
                creds.insert("region".to_owned(), Value::String(region.clone()));
            }
        }
        target.insert("credentials".to_owned(), Value::Object(creds));
    }
}

fn take_raw_string(object: &mut Map<String, Value>, key: &str) -> Option<String> {
    match object.remove(key)? {
        Value::String(text) => Some(text),
        mut other => {
            zeroize_json_value(&mut other);
            None
        }
    }
}

fn take_trimmed_string(object: &mut Map<String, Value>, key: &str) -> Option<String> {
    let mut raw = take_raw_string(object, key)?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        raw.zeroize();
        return None;
    }
    let owned = trimmed.to_owned();
    raw.zeroize();
    Some(owned)
}

fn zeroize_json_value(value: &mut Value) {
    match value {
        Value::String(text) => text.zeroize(),
        Value::Array(items) => {
            for item in items {
                zeroize_json_value(item);
            }
        }
        Value::Object(map) => {
            for (_, entry) in map.iter_mut() {
                zeroize_json_value(entry);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// Replace any occurrence of non-empty secret strings in `text` with `<redacted>`.
#[must_use]
pub fn redact_secrets(text: &str, secrets: &[&str]) -> String {
    let mut cleaned = text.to_owned();
    for secret in secrets {
        if !secret.is_empty() {
            cleaned = cleaned.replace(secret, "<redacted>");
        }
    }
    cleaned
}

/// Reject recovery-key argv flags so secrets are never passed through command lines.
#[must_use]
pub fn is_disallowed_argv_secret_flag(arg: &str) -> bool {
    arg == "--recovery-key" || arg.starts_with("--recovery-key=")
}

/// Pure step for raw-mode character-by-character hidden line input (used on Windows
/// and unit-tested on every platform).
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HiddenKeyStep {
    Continue,
    Submit,
    Cancel,
    TooLarge,
}

#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HiddenKey {
    Char(char),
    Backspace,
    Enter,
    Cancel,
    Ignore,
}

#[cfg(any(windows, test))]
fn map_hidden_char_key(ch: char, ctrl: bool, alt: bool) -> HiddenKey {
    if ctrl && !alt {
        match ch {
            'c' | 'C' | 'd' | 'D' => HiddenKey::Cancel,
            _ => HiddenKey::Ignore,
        }
    } else {
        HiddenKey::Char(ch)
    }
}

#[cfg(any(windows, test))]
fn apply_hidden_key(
    buffer: &mut Zeroizing<String>,
    overflowed: &mut bool,
    key: HiddenKey,
) -> HiddenKeyStep {
    match key {
        HiddenKey::Char(ch) => {
            if !ch.is_control() {
                if *overflowed {
                    return HiddenKeyStep::Continue;
                }
                if (buffer.len().saturating_add(ch.len_utf8()) as u64) > MAX_SECRET_BYTES {
                    buffer.zeroize();
                    *overflowed = true;
                } else {
                    buffer.push(ch);
                }
            }
            HiddenKeyStep::Continue
        }
        HiddenKey::Backspace => {
            if !*overflowed {
                buffer.pop();
            }
            HiddenKeyStep::Continue
        }
        HiddenKey::Enter => {
            if *overflowed {
                HiddenKeyStep::TooLarge
            } else {
                HiddenKeyStep::Submit
            }
        }
        HiddenKey::Cancel => {
            buffer.zeroize();
            *overflowed = false;
            HiddenKeyStep::Cancel
        }
        HiddenKey::Ignore => HiddenKeyStep::Continue,
    }
}

#[cfg(unix)]
fn read_hidden_tty(prompt: &str) -> Result<String, SecretInputError> {
    use std::io::{BufRead, BufReader, IsTerminal, Write};
    use std::os::fd::AsFd;

    struct TermiosGuard<F: AsFd> {
        fd: F,
        saved: rustix::termios::Termios,
    }

    impl<F: AsFd> Drop for TermiosGuard<F> {
        fn drop(&mut self) {
            let _ = rustix::termios::tcsetattr(
                &self.fd,
                rustix::termios::OptionalActions::Now,
                &self.saved,
            );
        }
    }

    fn read_from_tty<F: AsFd + Read, W: Write>(
        tty_in: F,
        tty_out: &mut W,
        prompt: &str,
    ) -> Result<String, SecretInputError> {
        let saved =
            rustix::termios::tcgetattr(&tty_in).map_err(|_| SecretInputError::NotInteractive)?;
        let mut hidden = saved.clone();
        hidden.local_modes.remove(rustix::termios::LocalModes::ECHO);
        rustix::termios::tcsetattr(&tty_in, rustix::termios::OptionalActions::Now, &hidden)
            .map_err(|err| SecretInputError::ReadFailed(err.to_string()))?;
        let mut guard = TermiosGuard { fd: tty_in, saved };
        let _ = write!(tty_out, "{prompt}");
        let _ = tty_out.flush();
        let mut line = Zeroizing::new(String::new());
        let mut reader = BufReader::new(&mut guard.fd);
        let bytes = reader
            .read_line(&mut line)
            .map_err(|err| SecretInputError::ReadFailed(err.kind().to_string()))?;
        let _ = writeln!(tty_out);
        let _ = tty_out.flush();
        drop(guard);
        if bytes == 0 {
            return Err(SecretInputError::Cancelled);
        }
        if line.len() as u64 > MAX_SECRET_BYTES {
            return Err(SecretInputError::TooLarge);
        }
        Ok(std::mem::take(&mut *line))
    }

    if let Ok(tty) = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        && let Ok(mut tty_out) = tty.try_clone()
    {
        return read_from_tty(tty, &mut tty_out, prompt);
    }
    let stdin = io::stdin();
    if !stdin.is_terminal() {
        return Err(SecretInputError::NotInteractive);
    }
    let mut stderr = io::stderr();
    read_from_tty(stdin.lock(), &mut stderr, prompt)
}

#[cfg(windows)]
fn read_hidden_tty(prompt: &str) -> Result<String, SecretInputError> {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
    use std::io::{IsTerminal, Write};

    struct RawModeGuard;

    impl Drop for RawModeGuard {
        fn drop(&mut self) {
            let _ = disable_raw_mode();
        }
    }

    if !io::stdin().is_terminal() {
        return Err(SecretInputError::NotInteractive);
    }
    let mut stderr = io::stderr();
    let _ = write!(stderr, "{prompt}");
    let _ = stderr.flush();
    enable_raw_mode().map_err(|err| SecretInputError::ReadFailed(err.kind().to_string()))?;
    let _guard = RawModeGuard;
    let mut buffer = Zeroizing::new(String::new());
    let mut overflowed = false;
    loop {
        let ev =
            event::read().map_err(|err| SecretInputError::ReadFailed(err.kind().to_string()))?;
        let Event::Key(key_event) = ev else {
            continue;
        };
        if key_event.kind == KeyEventKind::Release {
            continue;
        }
        let ctrl = key_event.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key_event.modifiers.contains(KeyModifiers::ALT);
        let mapped = match key_event.code {
            KeyCode::Esc => HiddenKey::Cancel,
            KeyCode::Enter => HiddenKey::Enter,
            KeyCode::Backspace => HiddenKey::Backspace,
            KeyCode::Char(ch) => map_hidden_char_key(ch, ctrl, alt),
            _ => HiddenKey::Ignore,
        };
        match apply_hidden_key(&mut buffer, &mut overflowed, mapped) {
            HiddenKeyStep::Continue => {}
            HiddenKeyStep::Submit => {
                let _ = writeln!(stderr, "\r");
                let _ = stderr.flush();
                return Ok(std::mem::take(&mut *buffer));
            }
            HiddenKeyStep::Cancel => {
                let _ = writeln!(stderr, "\r");
                let _ = stderr.flush();
                return Err(SecretInputError::Cancelled);
            }
            HiddenKeyStep::TooLarge => {
                let _ = writeln!(stderr, "\r");
                let _ = stderr.flush();
                return Err(SecretInputError::TooLarge);
            }
        }
    }
}

#[cfg(not(any(unix, windows)))]
fn read_hidden_tty(_prompt: &str) -> Result<String, SecretInputError> {
    Err(SecretInputError::NotInteractive)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn secret_string_redacts_debug_and_rejects_whitespace() {
        let secret =
            SecretString::from_trimmed("  ABCD-EFGH-1234-5678 \n".to_owned()).expect("valid");
        assert_eq!(secret.expose(), "ABCD-EFGH-1234-5678");
        let debug = format!("{secret:?}");
        assert_eq!(debug, "<redacted>");
        assert!(!debug.contains("ABCD"));
        assert!(SecretString::from_trimmed("   \t\n".to_owned()).is_none());
    }

    #[test]
    fn read_secret_with_supports_stdin_prompt_and_empty_rejection() {
        let mut cursor = Cursor::new(b"  my-secret-recovery-key \n".to_vec());
        let got = read_secret_with(&SecretSource::Stdin, &mut cursor, "key: ", |_| {
            unreachable!("stdin mode must not prompt")
        })
        .expect("stdin key");
        assert_eq!(got.expose(), "my-secret-recovery-key");

        let mut empty = Cursor::new(b"   \n".to_vec());
        assert_eq!(
            read_secret_with(&SecretSource::Stdin, &mut empty, "key: ", |_| Ok(
                String::new()
            )),
            Err(SecretInputError::Empty)
        );

        let mut prompt_seen = String::new();
        let mut unused = Cursor::new(Vec::new());
        let prompted = read_secret_with(&SecretSource::Prompt, &mut unused, "Key: ", |p| {
            prompt_seen = p.to_owned();
            Ok("prompted-key-999\n".to_owned())
        })
        .expect("prompt key");
        assert_eq!(prompt_seen, "Key: ");
        assert_eq!(prompted.expose(), "prompted-key-999");
    }

    #[test]
    fn byo_credentials_parse_redacts_debug_and_errors() {
        let s3_raw = r#"{
            "kind": "byo",
            "repository": "s3:s3.us-west-2.amazonaws.com/my-bucket/prefix",
            "backend": "s3",
            "credentials": {
                "access_key_id": "AKIAEXAMPLE",
                "secret_access_key": "SUPER-SECRET-S3-VALUE",
                "region": "us-west-2"
            }
        }"#;
        let parsed = ByoCredentialsPayload::parse_json(s3_raw).expect("valid s3");
        let debug = format!("{parsed:?}");
        assert!(!debug.contains("SUPER-SECRET-S3-VALUE"));
        assert!(debug.contains("<redacted>"));
        let mut payload = Map::new();
        parsed.apply_to_payload(&mut payload);
        assert_eq!(payload["kind"], "byo");
        assert_eq!(
            payload["credentials"]["secret_access_key"],
            "SUPER-SECRET-S3-VALUE"
        );

        let b2_raw = r#"{
            "repository": "b2:my-bucket:prefix",
            "backend": "b2",
            "credentials": {
                "account_id": "acct123",
                "account_key": "SUPER-SECRET-B2-VALUE"
            }
        }"#;
        let b2 = ByoCredentialsPayload::parse_json(b2_raw).expect("valid b2");
        assert!(!format!("{b2:?}").contains("SUPER-SECRET-B2-VALUE"));

        let broken = r#"{"secret_access_key": "LEAK-CHECK-XYZ""#;
        let err = ByoCredentialsPayload::parse_json(broken).expect_err("malformed json");
        assert_eq!(err, SecretInputError::InvalidCredentialsJson);
        assert!(!format!("{err:?}").contains("LEAK-CHECK-XYZ"));
    }

    #[test]
    fn redact_secrets_scrubs_all_occurrences() {
        let scrubbed = redact_secrets("failed using k1 and k2 (again k1)", &["k1", "", "k2"]);
        assert_eq!(
            scrubbed,
            "failed using <redacted> and <redacted> (again <redacted>)"
        );
    }

    #[test]
    fn disallowed_argv_flag_detects_bare_and_equals_forms() {
        assert!(is_disallowed_argv_secret_flag("--recovery-key"));
        assert!(is_disallowed_argv_secret_flag("--recovery-key=abc"));
        assert!(!is_disallowed_argv_secret_flag("--recovery-key-file"));
        assert!(!is_disallowed_argv_secret_flag("--recovery-key-stdin"));
    }

    #[test]
    fn hidden_key_state_machine_handles_typing_backspace_submit_and_cancel() {
        let mut buf = Zeroizing::new(String::new());
        let mut overflowed = false;
        assert_eq!(
            apply_hidden_key(&mut buf, &mut overflowed, HiddenKey::Char('a')),
            HiddenKeyStep::Continue
        );
        assert_eq!(
            apply_hidden_key(&mut buf, &mut overflowed, HiddenKey::Char('b')),
            HiddenKeyStep::Continue
        );
        assert_eq!(
            apply_hidden_key(&mut buf, &mut overflowed, HiddenKey::Backspace),
            HiddenKeyStep::Continue
        );
        assert_eq!(
            apply_hidden_key(&mut buf, &mut overflowed, HiddenKey::Ignore),
            HiddenKeyStep::Continue
        );
        assert_eq!(
            apply_hidden_key(&mut buf, &mut overflowed, HiddenKey::Char('c')),
            HiddenKeyStep::Continue
        );
        assert_eq!(
            apply_hidden_key(&mut buf, &mut overflowed, HiddenKey::Enter),
            HiddenKeyStep::Submit
        );
        assert_eq!(buf.as_str(), "ac");
        assert!(!overflowed);
        assert_eq!(
            apply_hidden_key(&mut buf, &mut overflowed, HiddenKey::Cancel),
            HiddenKeyStep::Cancel
        );
        assert!(buf.is_empty());
        assert!(!overflowed);
    }

    #[test]
    fn hidden_key_state_machine_enforces_max_secret_bytes_without_truncating() {
        let cap = usize::try_from(MAX_SECRET_BYTES).expect("MAX_SECRET_BYTES fits usize");

        // Exact cap including a 2-byte UTF-8 character submits cleanly.
        let mut exact = Zeroizing::new("x".repeat(cap - 2));
        let mut overflowed = false;
        assert_eq!(
            apply_hidden_key(&mut exact, &mut overflowed, HiddenKey::Char('é')),
            HiddenKeyStep::Continue
        );
        assert!(!overflowed);
        assert_eq!(exact.len(), cap);
        assert_eq!(
            apply_hidden_key(&mut exact, &mut overflowed, HiddenKey::Enter),
            HiddenKeyStep::Submit
        );

        // Crossing cap from cap - 1 with a 2-byte UTF-8 char latches overflow, clears buffer,
        // ignores trailing 1-byte chars and backspace, and fails with TooLarge on Enter.
        let mut buf = Zeroizing::new("x".repeat(cap - 1));
        let mut over = false;
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Char('é')),
            HiddenKeyStep::Continue
        );
        assert!(over);
        assert!(buf.is_empty());
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Char('a')),
            HiddenKeyStep::Continue
        );
        assert!(buf.is_empty());
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Backspace),
            HiddenKeyStep::Continue
        );
        assert!(over);
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Enter),
            HiddenKeyStep::TooLarge
        );
        assert!(buf.is_empty());

        // Cancel resets overflow so subsequent input submits normally.
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Cancel),
            HiddenKeyStep::Cancel
        );
        assert!(!over);
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Char('o')),
            HiddenKeyStep::Continue
        );
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Char('k')),
            HiddenKeyStep::Continue
        );
        assert_eq!(
            apply_hidden_key(&mut buf, &mut over, HiddenKey::Enter),
            HiddenKeyStep::Submit
        );
        assert_eq!(buf.as_str(), "ok");
    }

    #[test]
    fn map_hidden_char_key_handles_ctrl_casing_and_preserves_altgr() {
        for ch in ['c', 'C', 'd', 'D'] {
            assert_eq!(map_hidden_char_key(ch, true, false), HiddenKey::Cancel);
            // AltGr on Windows reports CONTROL | ALT together.
            assert_eq!(map_hidden_char_key(ch, true, true), HiddenKey::Char(ch));
            assert_eq!(map_hidden_char_key(ch, false, false), HiddenKey::Char(ch));
        }
        assert_eq!(map_hidden_char_key('a', true, false), HiddenKey::Ignore);
        assert_eq!(map_hidden_char_key('v', true, false), HiddenKey::Ignore);
        assert_eq!(map_hidden_char_key('@', true, true), HiddenKey::Char('@'));
        assert_eq!(map_hidden_char_key('Z', false, false), HiddenKey::Char('Z'));
    }
}
