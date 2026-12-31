// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The languages the journal is written in, and how each is written.

/// A language of the journal.
#[derive(Clone, Copy, Debug)]
pub struct Language {
    pub tag: &'static str,
    /// Its name in an instruction to a model.
    pub english_name: &'static str,
    /// Its name as its readers write it.
    pub native_name: &'static str,
    /// The mark between the hour and the minute where the day has 24 hours, as
    /// browsers write it. Without one, a time is "2:05 PM".
    pub day_clock: Option<char>,
    /// The mark between thousands and the one before decimals.
    pub figure_marks: (char, char),
    /// Whether figures are grouped as India groups them, "12,06,412".
    pub indian_groups: bool,
    /// Whether a weekday or month keeps its capital inside a sentence. The page
    /// does the same (`convey_copy.js`).
    pub dates_keep_capitals: bool,
    /// Whether the services portal has pages in it. Links to the portal name no
    /// other language.
    pub portal_pages: bool,
    /// Whether a model writes in it. What it writes stays English in the others,
    /// until a stronger model is available.
    pub generated_text: bool,
    /// How much more room an answer needs than in English, as a fraction. The
    /// measurements are in `solstone-core-generate-wire`'s `output_language.rs`.
    pub output_budget: (u64, u64),
}

const ENGLISH: Language = Language {
    tag: crate::ENGLISH,
    english_name: "English",
    native_name: "English",
    day_clock: None,
    figure_marks: (',', '.'),
    indian_groups: false,
    dates_keep_capitals: false,
    portal_pages: true,
    generated_text: true,
    output_budget: (1, 1),
};

/// Every language the journal can be packaged in, in the order the language
/// picker lists them. A language says only where it differs from English.
pub const LANGUAGES: [Language; 16] = [
    ENGLISH,
    Language {
        tag: "id",
        english_name: "Indonesian",
        native_name: "Bahasa Indonesia",
        day_clock: Some('.'),
        figure_marks: ('.', ','),
        dates_keep_capitals: true,
        ..ENGLISH
    },
    Language {
        tag: "de",
        english_name: "German",
        native_name: "Deutsch",
        day_clock: Some(':'),
        figure_marks: ('.', ','),
        dates_keep_capitals: true,
        ..ENGLISH
    },
    Language {
        tag: "es-419",
        english_name: "Spanish",
        native_name: "español (Latinoamérica)",
        ..ENGLISH
    },
    Language {
        tag: "fr",
        english_name: "French",
        native_name: "français",
        day_clock: Some(':'),
        figure_marks: ('\u{202f}', ','),
        ..ENGLISH
    },
    Language {
        tag: "it",
        english_name: "Italian",
        native_name: "italiano",
        day_clock: Some(':'),
        figure_marks: ('.', ','),
        ..ENGLISH
    },
    Language {
        tag: "pt-BR",
        english_name: "Brazilian Portuguese",
        native_name: "português (Brasil)",
        day_clock: Some(':'),
        figure_marks: ('.', ','),
        ..ENGLISH
    },
    Language {
        tag: "vi",
        english_name: "Vietnamese",
        native_name: "tiếng Việt",
        day_clock: Some(':'),
        figure_marks: ('.', ','),
        // Its short Sunday is "CN".
        dates_keep_capitals: true,
        portal_pages: false,
        output_budget: (3, 2),
        ..ENGLISH
    },
    Language {
        tag: "mr",
        english_name: "Marathi",
        native_name: "मराठी",
        indian_groups: true,
        output_budget: (3, 1),
        ..ENGLISH
    },
    Language {
        tag: "hi",
        english_name: "Hindi",
        native_name: "हिन्दी",
        indian_groups: true,
        output_budget: (5, 2),
        ..ENGLISH
    },
    Language {
        tag: "te",
        english_name: "Telugu",
        native_name: "తెలుగు",
        indian_groups: true,
        output_budget: (7, 2),
        ..ENGLISH
    },
    Language {
        tag: "th",
        english_name: "Thai",
        native_name: "ไทย",
        day_clock: Some(':'),
        output_budget: (3, 2),
        ..ENGLISH
    },
    Language {
        tag: "my",
        english_name: "Burmese",
        native_name: "မြန်မာ",
        day_clock: Some(':'),
        generated_text: false,
        output_budget: (4, 1),
        ..ENGLISH
    },
    Language {
        tag: "zh-Hans",
        english_name: "Simplified Chinese",
        native_name: "中文（简体）",
        day_clock: Some(':'),
        ..ENGLISH
    },
    Language {
        tag: "ja",
        english_name: "Japanese",
        native_name: "日本語",
        day_clock: Some(':'),
        output_budget: (3, 2),
        ..ENGLISH
    },
    Language {
        tag: "ko",
        english_name: "Korean",
        native_name: "한국어",
        output_budget: (3, 2),
        ..ENGLISH
    },
];

/// The language of this exact tag.
pub fn language(tag: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|language| language.tag == tag)
}

/// The language subtag we use for an older one that settings and systems still
/// send. Indonesian is `in` in older Java, Android and system settings.
pub fn current_language_subtag(subtag: &str) -> &str {
    match subtag {
        "in" => "id",
        current => current,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clock, date_in_sentence, figure, packaged_locales};

    #[test]
    fn every_packaged_language_has_a_row_and_no_other_does() {
        let mut listed = LANGUAGES.map(|language| language.tag).to_vec();
        listed.sort_unstable();
        let mut packaged = packaged_locales().to_vec();
        packaged.sort_unstable();
        assert_eq!(listed, packaged);
    }

    #[test]
    fn every_language_keeps_its_own_way_of_writing() {
        // Name, name in English, five past two in the afternoon, a figure, a
        // date in a sentence, portal pages, generated text, output budget.
        #[rustfmt::skip]
        let expected = [
            ("en-US", "English", "English", "2:05 PM", "1,206,412.5", "mo 14", true, true, (1, 1)),
            ("id", "Bahasa Indonesia", "Indonesian", "14.05", "1.206.412,5", "Mo 14", true, true, (1, 1)),
            ("de", "Deutsch", "German", "14:05", "1.206.412,5", "Mo 14", true, true, (1, 1)),
            ("es-419", "español (Latinoamérica)", "Spanish", "", "1,206,412.5", "mo 14", true, true, (1, 1)),
            ("fr", "français", "French", "14:05", "1\u{202f}206\u{202f}412,5", "mo 14", true, true, (1, 1)),
            ("it", "italiano", "Italian", "14:05", "1.206.412,5", "mo 14", true, true, (1, 1)),
            ("pt-BR", "português (Brasil)", "Brazilian Portuguese", "14:05", "1.206.412,5", "mo 14", true, true, (1, 1)),
            ("vi", "tiếng Việt", "Vietnamese", "14:05", "1.206.412,5", "Mo 14", false, true, (3, 2)),
            ("mr", "मराठी", "Marathi", "", "12,06,412.5", "mo 14", true, true, (3, 1)),
            ("hi", "हिन्दी", "Hindi", "", "12,06,412.5", "mo 14", true, true, (5, 2)),
            ("te", "తెలుగు", "Telugu", "", "12,06,412.5", "mo 14", true, true, (7, 2)),
            ("th", "ไทย", "Thai", "14:05", "1,206,412.5", "mo 14", true, true, (3, 2)),
            ("my", "မြန်မာ", "Burmese", "14:05", "1,206,412.5", "mo 14", true, false, (4, 1)),
            ("zh-Hans", "中文（简体）", "Simplified Chinese", "14:05", "1,206,412.5", "mo 14", true, true, (1, 1)),
            ("ja", "日本語", "Japanese", "14:05", "1,206,412.5", "mo 14", true, true, (3, 2)),
            ("ko", "한국어", "Korean", "", "1,206,412.5", "mo 14", true, true, (3, 2)),
        ];
        assert_eq!(
            expected.map(|(tag, ..)| tag),
            LANGUAGES.map(|language| language.tag)
        );
        for (tag, native, english, time, number, date, portal, generated, budget) in expected {
            let row = language(tag).unwrap();
            assert_eq!(row.native_name, native, "{tag}");
            assert_eq!(row.english_name, english, "{tag}");
            // An empty time is one on a 12-hour clock, in the language's words.
            if time.is_empty() {
                assert!(row.day_clock.is_none(), "{tag}");
                assert!(!clock(tag, 14, 5).contains("14"), "{tag}");
            } else {
                assert_eq!(clock(tag, 14, 5), time, "{tag}");
            }
            assert_eq!(figure(tag, "1,206,412.5"), number, "{tag}");
            assert_eq!(date_in_sentence("Mo 14", tag), date, "{tag}");
            assert_eq!(row.portal_pages, portal, "{tag}");
            assert_eq!(row.generated_text, generated, "{tag}");
            assert_eq!(row.output_budget, budget, "{tag}");
        }
    }

    #[test]
    fn only_a_whole_older_subtag_is_replaced() {
        assert_eq!(current_language_subtag("in"), "id");
        for current in ["id", "inh", "en", "ms", ""] {
            assert_eq!(current_language_subtag(current), current);
        }
    }
}
