// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use std::sync::OnceLock;
use unic_langid::LanguageIdentifier;

#[allow(dead_code, clippy::all)]
mod compiled {
    include!("../../../../i18n/generated/windows-app/rust/journal-windows-app/api.rs");
}

pub(crate) const ENGLISH: &str = "en-US";
const AVAILABLE: &[&str] = include!(concat!(env!("OUT_DIR"), "/languages.rs"));

pub(crate) fn non_english_locale_for(tag: &str) -> Option<&str> {
    (tag != ENGLISH).then_some(tag)
}

fn filter_bare_zh_after_non_hans(requested: &[LanguageIdentifier]) -> Vec<LanguageIdentifier> {
    let mut block_bare_zh = false;
    let mut filtered = Vec::with_capacity(requested.len());
    for id in requested {
        if id.language.as_str() == "zh" {
            let is_bare = id.script.is_none() && id.region.is_none();
            if is_bare && block_bare_zh {
                continue;
            }
            let mut maximized = id.clone();
            maximized.maximize();
            if maximized.script.is_some_and(|s| s.as_str() != "Hans") {
                block_bare_zh = true;
            }
        }
        filtered.push(id.clone());
    }
    filtered
}

fn canonical(mut tag: LanguageIdentifier) -> LanguageIdentifier {
    // Indonesian is `in` in older Java, Android and system settings.
    if tag.language.as_str() == "in" {
        tag.language = "id".parse().expect("Indonesian language");
    }
    tag
}

fn negotiate(preferred: &[String], available_tags: &[&str]) -> String {
    let parsed: Vec<LanguageIdentifier> = preferred
        .iter()
        .filter_map(|s| s.parse().ok())
        .map(canonical)
        .collect();
    let requested = filter_bare_zh_after_non_hans(&parsed);
    let available: Vec<LanguageIdentifier> = available_tags
        .iter()
        .map(|s| s.parse().expect("catalog language"))
        .collect();
    let fallback = ENGLISH.parse().expect("English language tag");
    negotiate_languages(
        &requested,
        &available,
        Some(&fallback),
        NegotiationStrategy::Lookup,
    )[0]
    .to_string()
}

pub fn locale() -> &'static str {
    static TAG: OnceLock<String> = OnceLock::new();
    TAG.get_or_init(|| negotiate(&preferred_languages(), AVAILABLE))
}

pub fn text(key: &str) -> String {
    strings(key, &[])
}

pub fn strings(key: &str, args: &[(&str, &str)]) -> String {
    let values: Vec<_> = args
        .iter()
        .map(|&(name, value)| (name, compiled::Value::String(value)))
        .collect();
    render(key, &values)
}

pub fn byte_count(count: u16) -> String {
    render(
        "size.bytes",
        &[("quantity", compiled::Value::Cardinal(i64::from(count)))],
    )
}

fn is_rtl_locale(tag: &str) -> bool {
    let Ok(id) = tag.parse::<LanguageIdentifier>() else {
        return false;
    };
    if let Some(script) = id.script {
        return matches!(
            script.as_str(),
            "Arab" | "Hebr" | "Syrc" | "Thaa" | "Nkoo" | "Adlm" | "Rohg" | "Mand" | "Samr"
        );
    }
    matches!(
        id.language.as_str(),
        "ar" | "ckb" | "dv" | "fa" | "he" | "iw" | "ji" | "ps" | "sd" | "ug" | "ur" | "yi"
    )
}

fn render(key: &str, values: &[(&str, compiled::Value<'_>)]) -> String {
    render_for_locale(locale(), key, values)
}

fn render_for_locale(tag: &str, key: &str, values: &[(&str, compiled::Value<'_>)]) -> String {
    compiled::render_dotted_with_options(
        tag,
        &format!("journal.windows.{key}"),
        values,
        is_rtl_locale(tag),
    )
    .unwrap_or_else(|error| panic!("Windows journal app catalog {key}: {error:?}"))
}

#[cfg(windows)]
fn preferred_languages() -> Vec<String> {
    use windows::System::UserProfile::GlobalizationPreferences;
    if let Ok(languages) = GlobalizationPreferences::Languages()
        && let Ok(size) = languages.Size()
    {
        let result: Vec<String> = (0..size)
            .filter_map(|i| languages.GetAt(i).ok().map(|s| s.to_string_lossy()))
            .collect();
        if !result.is_empty() {
            return result;
        }
    }
    use windows::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    // Settings can change between the size and fill calls. Retry with a newly
    // sized buffer; never treat a partial MULTI_SZ as the user's complete list.
    for _ in 0..3 {
        let mut count = 0;
        let mut length = 0;
        // SAFETY: the first call measures the buffer, and the second supplies that many UTF-16 units.
        unsafe {
            if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut length)
                .is_err()
            {
                break;
            }
            let mut buffer = vec![0u16; length as usize];
            if GetUserPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                &mut count,
                Some(windows::core::PWSTR(buffer.as_mut_ptr())),
                &mut length,
            )
            .is_ok()
            {
                return buffer
                    .split(|c| *c == 0)
                    .filter(|s| !s.is_empty())
                    .filter_map(|s| String::from_utf16(s).ok())
                    .collect();
            }
        }
    }
    Vec::new()
}

#[cfg(not(windows))]
fn preferred_languages() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::{
        AVAILABLE, ENGLISH, compiled, is_rtl_locale, negotiate, non_english_locale_for,
        render_for_locale,
    };

    #[test]
    fn traditional_chinese_blocks_trailing_bare_zh_fallthrough() {
        let supported = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
        ];
        let prefs = |tags: &[&str]| tags.iter().map(|t| (*t).to_string()).collect::<Vec<_>>();
        for (input, expected) in [
            (&["zh-TW", "zh", "en-US"][..], "en-US"),
            (&["zh-HK", "zh-TW", "zh", "en-US"][..], "en-US"),
            (&["zh-MO", "zh", "en-US"][..], "en-US"),
            (&["zh-Hant", "zh", "de"][..], "de"),
            (&["zh-Hant-CN", "zh", "en-US"][..], "en-US"),
            (&["zh-Latn", "zh", "en-US"][..], "en-US"),
            (&["zh-TW", "zh-CN"][..], "zh-Hans"),
            (&["zh-CN", "zh", "en-US"][..], "zh-Hans"),
            (&["zh-Hans-TW", "zh", "en-US"][..], "zh-Hans"),
            (&["zh", "en-US"][..], "zh-Hans"),
        ] {
            assert_eq!(negotiate(&prefs(input), supported), expected, "{input:?}");
        }
        let with_hant = &["en-US", "zh-Hans", "zh-Hant"];
        assert_eq!(
            negotiate(&prefs(&["zh-TW", "zh", "en-US"]), with_hant),
            "zh-Hant"
        );
    }

    #[test]
    fn any_portuguese_preference_reads_brazilian() {
        let supported = &["en-US", "es-419", "pt-BR"];
        let prefs = |tags: &[&str]| tags.iter().map(|t| (*t).to_string()).collect::<Vec<_>>();
        for input in [
            &["pt"][..],
            &["pt-BR"][..],
            &["pt-PT", "en-US"][..],
            &["pt-AO"][..],
            &["pt-MZ"][..],
        ] {
            assert_eq!(negotiate(&prefs(input), supported), "pt-BR", "{input:?}");
        }
        assert_eq!(negotiate(&prefs(&["pt-PT"]), &["en-US"]), "en-US");
    }

    #[test]
    fn indonesian_and_its_old_code_read_indonesian_and_malay_does_not() {
        let supported = &["en-US", "de", "id"];
        let prefs = |tags: &[&str]| tags.iter().map(|t| (*t).to_string()).collect::<Vec<_>>();
        for (input, expected) in [
            (&["id"][..], "id"),
            (&["id-ID", "en-US"][..], "id"),
            (&["in"][..], "id"),
            (&["in-ID"][..], "id"),
            (&["ms-MY", "id-ID"][..], "id"),
            (&["ms-MY"][..], "en-US"),
        ] {
            assert_eq!(negotiate(&prefs(input), supported), expected, "{input:?}");
        }
    }

    #[test]
    fn japanese_and_korean_negotiate_to_packaged_locales() {
        let supported = &["en-US", "de", "ja", "ko"];
        let prefs = |tags: &[&str]| tags.iter().map(|t| (*t).to_string()).collect::<Vec<_>>();
        for (input, expected) in [
            (&["ja"][..], "ja"),
            (&["ja-JP", "en-US"][..], "ja"),
            (&["ko"][..], "ko"),
            (&["ko-KR", "en-US"][..], "ko"),
            (&["tr-TR", "ja-JP"][..], "ja"),
            (&["tr-TR", "ko-KR"][..], "ko"),
            (&["tr-TR"][..], "en-US"),
        ] {
            assert_eq!(negotiate(&prefs(input), supported), expected, "{input:?}");
        }
    }

    #[test]
    fn marathi_negotiates_to_its_packaged_locale() {
        let supported = &["en-US", "hi", "mr"];
        let prefs = |tags: &[&str]| tags.iter().map(|t| (*t).to_string()).collect::<Vec<_>>();
        for (input, expected) in [
            (&["mr"][..], "mr"),
            (&["mr-IN", "en-US"][..], "mr"),
            (&["mr-Deva-IN"][..], "mr"),
            (&["tr-TR", "mr-IN"][..], "mr"),
            (&["hi-IN", "mr-IN"][..], "hi"),
            (&["tr-TR"][..], "en-US"),
        ] {
            assert_eq!(negotiate(&prefs(input), supported), expected, "{input:?}");
        }
    }

    #[test]
    fn vietnamese_negotiates_to_its_packaged_locale() {
        let supported = &["en-US", "fr", "vi"];
        let prefs = |tags: &[&str]| tags.iter().map(|t| (*t).to_string()).collect::<Vec<_>>();
        for (input, expected) in [
            (&["vi"][..], "vi"),
            (&["vi-VN", "en-US"][..], "vi"),
            (&["vi-Latn-VN"][..], "vi"),
            (&["tr-TR", "vi-VN"][..], "vi"),
            (&["fr-FR", "vi-VN"][..], "fr"),
            (&["tr-TR"][..], "en-US"),
        ] {
            assert_eq!(negotiate(&prefs(input), supported), expected, "{input:?}");
        }
    }

    #[test]
    fn non_english_locale_for_omits_english_and_keeps_other_tags() {
        assert_eq!(non_english_locale_for(ENGLISH), None);
        assert_eq!(non_english_locale_for("en-XA"), Some("en-XA"));
        assert_eq!(non_english_locale_for("es-419"), Some("es-419"));
        assert_eq!(non_english_locale_for("te"), Some("te"));
    }

    #[test]
    fn ltr_and_rtl_locales_control_bidi_isolation() {
        for ltr in [
            "en-US", "en-XA", "es-419", "de", "fr", "hi", "it", "my", "te", "te-IN", "th",
            "zh-Hans", "ja", "ar-Latn", "sd-Deva", "sd-DEVA", "ug-Latn", "pa-Guru", "", "bad_tag",
        ] {
            assert!(!is_rtl_locale(ltr), "expected LTR for {ltr:?}");
        }
        for rtl in [
            "ar", "ar-SA", "ar_EG", "ckb", "dv", "fa", "he", "HE-il", "iw", "ji", "ps", "sd", "ug",
            "ur", "yi", "pa-Arab", "pa-arab", "pa-ARAB", "ms-Arab", "und-Arab", "en-Hebr",
            "en-hebr", "und-Syrc", "und-Thaa", "und-Nkoo", "und-Adlm", "und-Rohg", "und-Mand",
            "und-Samr",
        ] {
            assert!(is_rtl_locale(rtl), "expected RTL for {rtl:?}");
        }
    }

    #[test]
    fn compiled_bundle_isolating_matches_locale_direction() {
        const KEY: &str = "error.journal.response";
        const FULL_ID: &str = "journal.windows.error.journal.response";
        let args = &[("status", compiled::Value::String("502"))];
        let expected_plain = compiled::render_dotted_with_options(ENGLISH, FULL_ID, args, false)
            .expect("plain en-US render");
        let rendered = render_for_locale(ENGLISH, KEY, args);
        assert_eq!(rendered, expected_plain);
        assert!(!rendered.contains('\u{2068}') && !rendered.contains('\u{2069}'));

        for ltr in ["te", "es-419", "en-XA", "sd-Deva"] {
            let out =
                compiled::render_dotted_with_options(ENGLISH, FULL_ID, args, is_rtl_locale(ltr))
                    .expect("LTR render");
            assert!(
                !out.contains('\u{2068}') && !out.contains('\u{2069}'),
                "LTR locale {ltr:?} emitted bidi isolate marks: {out:?}"
            );
        }
        for rtl in ["ar", "HE-il", "pa-Arab"] {
            let out =
                compiled::render_dotted_with_options(ENGLISH, FULL_ID, args, is_rtl_locale(rtl))
                    .expect("RTL render");
            assert!(
                out.contains('\u{2068}') && out.contains('\u{2069}'),
                "RTL locale {rtl:?} omitted bidi isolate marks: {out:?}"
            );
        }
    }

    #[test]
    fn every_packaged_windows_app_locale_initializes_and_renders_on_a_small_stack() {
        const FULL_ID: &str = "journal.windows.error.journal.response";
        assert!(!AVAILABLE.is_empty());
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let args = &[("status", compiled::Value::String("502"))];
                for &locale in AVAILABLE {
                    for isolate in [false, true] {
                        let rendered = compiled::render_dotted_with_options(
                            locale, FULL_ID, args, isolate,
                        )
                        .unwrap_or_else(|error| {
                            panic!("windows app catalog {locale} (isolate={isolate}): {error:?}")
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
