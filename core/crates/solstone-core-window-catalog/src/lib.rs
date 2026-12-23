// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Render packaged journal-window messages.

#[cfg(not(pseudo_locale_window))]
#[allow(clippy::all, dead_code)]
mod compiled {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../i18n/generated/window/rust/journal-window/api.rs"
    ));
}

#[cfg(all(pseudo_locale_window, not(debug_assertions)))]
compile_error!("pseudo_locale_window must never be compiled into release builds");

#[cfg(pseudo_locale_window)]
#[allow(clippy::all, dead_code)]
mod compiled {
    include!(concat!(env!("OUT_DIR"), "/pseudo_window/api.rs"));
}

mod locale;
pub use locale::{message_locale_from_env, negotiate_locale};

pub const ENGLISH: &str = "en-US";

pub use compiled::Value;

pub fn packaged_locales() -> &'static [&'static str] {
    const LOCALES: &[&str] = include!(concat!(env!("OUT_DIR"), "/locales.rs"));
    LOCALES
}

pub fn packaged_locale(requested: Option<&str>) -> &'static str {
    negotiate_locale(requested, packaged_locales())
}

pub fn cli_locale() -> &'static str {
    message_locale_from_env(|key| std::env::var(key).ok(), packaged_locale)
}

pub fn text(locale: &str, id: &str) -> String {
    render(locale, id, &[])
}

/// A tentative speaker in a text transcript. Where the translation begins with
/// the name, retain a leading question mark even if the transcript is clipped.
pub fn tentative_speaker(locale: &str, name: &str, is_owner: bool) -> String {
    if is_owner {
        return text(
            locale,
            "journal.window.transcripts.speaker.chip.maybe.owner",
        );
    }
    let label = strings(
        locale,
        "journal.window.transcripts.speaker.chip.maybe.name",
        [("speaker_name", name)],
    );
    retain_tentative_prefix(label, name)
}

fn retain_tentative_prefix(label: String, name: &str) -> String {
    if label
        .trim_start_matches([' ', '\u{2068}'])
        .starts_with(name)
    {
        format!("? {label}")
    } else {
        label
    }
}

pub fn screen_category_label(locale: &str, name: &str) -> Option<String> {
    let id = match name {
        "browsing" => "journal.window.settings.vision.category.label.browsing",
        "calendar" => "journal.window.settings.vision.category.label.calendar",
        "code" => "journal.window.settings.vision.category.label.code",
        "gaming" => "journal.window.settings.vision.category.label.gaming",
        "media" => "journal.window.settings.vision.category.label.media",
        "meeting" => "journal.window.settings.vision.category.label.meeting",
        "messaging" => "journal.window.settings.vision.category.label.messaging",
        "productivity" => "journal.window.settings.vision.category.label.productivity",
        "reading" => "journal.window.settings.vision.category.label.reading",
        "social" => "journal.window.settings.vision.category.label.social",
        "system" => "journal.window.settings.vision.category.label.system",
        "terminal" => "journal.window.settings.vision.category.label.terminal",
        _ => return None,
    };
    Some(text(locale, id))
}

pub fn strings<const N: usize>(locale: &str, id: &str, args: [(&str, &str); N]) -> String {
    render(
        locale,
        id,
        &args.map(|(name, value)| (name, Value::String(value))),
    )
}

/// One list for a sentence, such as "phone, laptop". The message owns the comma
/// and the space. The items lose the isolation marks it adds, so a list reads
/// the same in a terminal; the sentence it goes into isolates it whole.
pub fn list<T: AsRef<str>>(locale: &str, items: &[T]) -> String {
    let Some((first, rest)) = items.split_first() else {
        return String::new();
    };
    rest.iter().fold(first.as_ref().to_owned(), |joined, next| {
        let next = next.as_ref();
        strings(
            locale,
            "journal.window.shared.list.next",
            [("items", &joined), ("next", next)],
        )
        .replacen(&format!("\u{2068}{joined}\u{2069}"), &joined, 1)
        .replacen(&format!("\u{2068}{next}\u{2069}"), next, 1)
    })
}

/// Resolve message IDs in a trusted copy table while preserving its keys.
pub fn resolve_table(locale: &str, table: &mut serde_json::Value) {
    match table {
        serde_json::Value::String(value)
            if value.starts_with("journal.window.") || value.starts_with("!journal.window.") =>
        {
            *value = text(locale, value);
        }
        serde_json::Value::Array(values) => {
            for value in values {
                resolve_table(locale, value);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values_mut() {
                resolve_table(locale, value);
            }
        }
        _ => {}
    }
}

pub fn render(locale: &str, id: &str, arguments: &[(&str, Value<'_>)]) -> String {
    let (locale, id) = id
        .strip_prefix('!')
        .map_or((locale, id), |id| (ENGLISH, id));
    let mut result = compiled::render_dotted_with_options(locale, id, arguments, locale != ENGLISH);
    if matches!(result, Err(compiled::RenderError::UnknownLocale)) {
        result = compiled::render_dotted_with_options(ENGLISH, id, arguments, false);
    }
    result.unwrap_or_else(|error| panic!("window catalog message {id} for {locale}: {error:?}"))
}

pub fn language_tag(locale: &str) -> &str {
    if locale == ENGLISH { "en" } else { locale }
}

pub fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn html(locale: &str, id: &str) -> String {
    escape_html(&text(locale, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_joins_every_item() {
        assert_eq!(list::<&str>(ENGLISH, &[]), "");
        assert_eq!(list(ENGLISH, &["phone"]), "phone");
        assert_eq!(
            list(ENGLISH, &["phone", "laptop", "watch"]),
            "phone, laptop, watch"
        );
        assert_eq!(
            list("fr", &["phone", "phone", "watch"]),
            "phone, phone, watch"
        );
    }

    #[test]
    fn tentative_names_stay_tentative_in_clipped_terminal_text() {
        assert_eq!(tentative_speaker(ENGLISH, "Mina", false), "maybe Mina?");
        assert_eq!(tentative_speaker(ENGLISH, "Mina", true), "maybe you?");
        // The production journal currently packages English only. Exercise
        // the name-first form used by the draft Burmese catalog directly.
        let name_first = "\u{2068}Mina\u{2069} ဖြစ်နိုင်သလား။";
        assert!(retain_tentative_prefix(name_first.to_owned(), "Mina").starts_with("? "));
    }

    #[cfg(pseudo_locale_window)]
    #[test]
    fn pseudo_locale_window_renders_bracketed_with_fixed_marks() {
        fn assert_bracketed_clean(s: impl AsRef<str>, allowed: &[&str]) {
            let s = s.as_ref();
            assert!(s.contains('\u{27e6}') && s.contains('\u{27e7}'), "{s:?}");
            let mut rest = String::new();
            let mut depth = 0usize;
            for ch in s.chars() {
                if ch == '\u{27e6}' {
                    depth += 1;
                    rest.push(' ');
                } else if ch == '\u{27e7}' {
                    depth = depth.saturating_sub(1);
                    rest.push(' ');
                } else if depth == 0 {
                    rest.push(ch);
                }
            }
            assert_eq!(depth, 0, "unbalanced brackets: {s:?}");
            for token in rest.split(|c: char| !c.is_ascii_alphanumeric()) {
                if token.len() >= 2 && !allowed.contains(&token) {
                    panic!("unbracketed token {token:?} in {s:?}");
                }
            }
        }
        let label = text(
            ENGLISH,
            "journal.window.agents.permission.kind.screen.text.label",
        );
        assert_bracketed_clean(label, &[]);
        let fit = text(ENGLISH, "journal.setup.fits.app.term");
        assert!(fit.contains("solstone"), "fixed mark missing: {fit:?}");
        assert_bracketed_clean(fit, &["solstone"]);
    }

    #[cfg(not(pseudo_locale_window))]
    #[test]
    fn the_packaged_catalog_renders_on_a_small_stack() {
        // Windows debug executables have a 1 MiB main stack. Cold-initialize and
        // render every packaged locale (including the largest scripts) for both
        // isolation modes inside a 512 KiB stack thread.
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                assert_eq!(
                    text(
                        ENGLISH,
                        "journal.window.agents.permission.kind.screen.text.label"
                    ),
                    "screen text"
                );
                assert_eq!(
                    strings(
                        ENGLISH,
                        "journal.window.shared.api.request.failed.http",
                        [("http_status", "502")]
                    ),
                    "Request failed (HTTP 502)"
                );
                let locales = packaged_locales();
                assert!(!locales.is_empty());
                for &locale in locales {
                    for isolate in [false, true] {
                        let rendered = compiled::render_dotted_with_options(
                            locale,
                            "journal.window.shared.api.request.failed.http",
                            &[("http_status", Value::String("502"))],
                            isolate,
                        )
                        .unwrap_or_else(|error| {
                            panic!("window catalog {locale} (isolate={isolate}): {error:?}")
                        });
                        assert!(
                            rendered.contains("502"),
                            "expected status in {locale} (isolate={isolate}): {rendered:?}"
                        );
                    }
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
