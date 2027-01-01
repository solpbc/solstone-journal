// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Before a journal that Parakeet has transcribed moves to a speech pack, look once at whether its
//! owner also speaks a language only Parakeet hears. A pack is told one language and writes
//! nonsense for those, where Parakeet hears all of its languages without being told.
//!
//! It reads the journal's own recent transcripts, on this computer, and keeps one language tag.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::sync::{Arc, LazyLock};

use serde::Deserialize;
use serde_json::{Map, Value};
use solstone_core_journal_config::read_journal_config_bound;
use solstone_core_journal_config::speech_language::{
    LanguageFoundIn, ReleaseCatalog, ResolvedSpeechLanguage, TRANSCRIBE_LANGUAGE_CHECK_KEY,
    TRANSCRIBE_LANGUAGE_KEY, is_parakeet_language, language_check_mark, only_parakeet_hears,
};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::paths::{PathOrDay, day_dirs, read_day_segments};
use whatlang::{Detector, Lang};

use super::router::{journal_language, language_check_is_due};

/// How many of the newest days with transcripts are read.
const DAYS: usize = 60;
/// Shorter statements say too little for the detector.
const WORDS: usize = 6;
/// A recording counts when this many of its statements, and a third of them, are in a language
/// only Parakeet hears. Real speech comes in stretches and a detector's mistakes are scattered.
const STATEMENTS: usize = 3;
/// This many such recordings settle it.
const RECORDINGS: usize = 2;
/// No transcript of one recording is near this.
const MAX_TRANSCRIPT_BYTES: u64 = 64 * 1024 * 1024;

/// What a look at the journal's transcripts came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LanguageCheck {
    /// Already looked into, nothing to look at yet, or no pack would take the language.
    NotDue,
    /// Looked into and written down, with the language found if there was one.
    Done(Option<&'static str>),
    /// Something couldn't be read or saved. The journal stays on Parakeet until a later look.
    Unfinished,
}

/// Look, and write down the answer. The owner's transcripts are read without holding any lock.
pub(super) fn check_spoken_language(
    root: &Arc<JournalRoot>,
    catalog: &ReleaseCatalog,
    lock_options: LockOptions,
) -> LanguageCheck {
    let Ok(read) = read_journal_config_bound(root.as_ref()) else {
        return LanguageCheck::Unfinished;
    };
    let empty = Map::new();
    let config = read.config.as_ref().unwrap_or(&empty);
    let spoken = journal_language(Some(config));
    if !language_check_is_due(Some(config), catalog, &spoken) {
        return LanguageCheck::NotDue;
    }
    let Ok(seen) = look_through(root.canonical_path()) else {
        return LanguageCheck::Unfinished;
    };
    if seen.transcripts == 0 && !super::setup_is_complete(config) {
        return LanguageCheck::NotDue;
    }
    let outcome = write_down(root, catalog, lock_options, &spoken, seen.language());
    if let LanguageCheck::Done(found) = outcome {
        log::info!(
            "looked at the language of {} statements in {} transcripts: {}",
            seen.statements,
            seen.transcripts,
            found.unwrap_or("nothing only Parakeet hears")
        );
    }
    outcome
}

/// Save what was found for a journal that spoke `spoken` when the look began.
fn write_down(
    root: &Arc<JournalRoot>,
    catalog: &ReleaseCatalog,
    lock_options: LockOptions,
    spoken: &ResolvedSpeechLanguage,
    found: Option<&'static str>,
) -> LanguageCheck {
    let root_for_checkpoint = Arc::clone(root);
    let checkpoint = move || {
        root_for_checkpoint
            .revalidate_canonical_binding()
            .map_err(|_| "journal_binding_mismatch".to_owned())
    };
    let saved = mutate_journal_config_at_root_checked(root, lock_options, &checkpoint, |config| {
        // The owner may have chosen a language while the transcripts were read.
        if !language_check_is_due(Some(config), catalog, spoken)
            || journal_language(Some(config)) != *spoken
        {
            return JournalConfigMutation {
                changed: false,
                value: LanguageCheck::NotDue,
            };
        }
        let transcribe = config
            .entry("transcribe".to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        let Some(transcribe) = transcribe.as_object_mut() else {
            return JournalConfigMutation {
                changed: false,
                value: LanguageCheck::Unfinished,
            };
        };
        if let Some(tag) = found {
            transcribe.insert(TRANSCRIBE_LANGUAGE_KEY.to_owned(), tag.into());
        }
        transcribe.insert(
            TRANSCRIBE_LANGUAGE_CHECK_KEY.to_owned(),
            language_check_mark(found.map(|tag| (tag, LanguageFoundIn::Recordings))),
        );
        JournalConfigMutation {
            changed: true,
            value: LanguageCheck::Done(found),
        }
    });
    saved.map_or(LanguageCheck::Unfinished, |saved| saved.value)
}

#[derive(Default)]
struct Seen {
    transcripts: usize,
    statements: usize,
    /// Recordings that count, and how many statements of each language they hold.
    recordings: usize,
    languages: BTreeMap<&'static str, usize>,
}

impl Seen {
    fn language(&self) -> Option<&'static str> {
        if self.recordings < RECORDINGS {
            return None;
        }
        self.languages
            .iter()
            .max_by_key(|(_, statements)| **statements)
            .map(|(tag, _)| *tag)
    }

    fn add(&mut self, transcript: Vec<Option<&'static str>>) {
        self.transcripts += 1;
        self.statements += transcript.len();
        let long = transcript.len();
        let only_parakeet: Vec<_> = transcript.into_iter().flatten().collect();
        if only_parakeet.len() < STATEMENTS || only_parakeet.len() * 3 < long {
            return;
        }
        self.recordings += 1;
        for tag in only_parakeet {
            *self.languages.entry(tag).or_default() += 1;
        }
    }
}

/// An error means a folder of recordings couldn't be listed, and nobody knows what it holds. A
/// recording or transcript that can't be read is passed over.
fn look_through(journal_root: &Path) -> Result<Seen, ()> {
    let mut days: Vec<_> = day_dirs(journal_root)
        .map_err(|_| ())?
        .into_iter()
        .collect();
    days.sort_unstable_by(|left, right| right.0.cmp(&left.0));
    let mut seen = Seen::default();
    let mut days_with_transcripts = 0;
    for (_, day) in days {
        let before = seen.transcripts;
        let found = read_day_segments(journal_root, PathOrDay::Directory(&day), |_| true)
            .map_err(|_| ())?;
        if !found.unread.is_empty() {
            return Err(());
        }
        for segment in found.segments {
            for entry in fs::read_dir(segment.path()).into_iter().flatten().flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .is_some_and(|extension| extension == "jsonl")
                    && let Some(transcript) = read_transcript(&path)
                {
                    seen.add(transcript);
                }
            }
        }
        if seen.language().is_some() {
            break;
        }
        days_with_transcripts += usize::from(seen.transcripts > before);
        if days_with_transcripts == DAYS {
            break;
        }
    }
    Ok(seen)
}

#[derive(Deserialize)]
struct Header {
    backend: String,
    speech_provenance: Option<Provenance>,
}

#[derive(Deserialize)]
struct Provenance {
    spoken_tag: Option<String>,
}

#[derive(Deserialize)]
struct Statement {
    text: Option<String>,
}

/// What language each long statement of one transcript is in, where that is one only Parakeet
/// hears. `None` for anything Parakeet didn't write: here, or as confidential processing.
fn read_transcript(path: &Path) -> Option<Vec<Option<&'static str>>> {
    if !fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    let mut lines = BufReader::new(File::open(path).ok()?.take(MAX_TRANSCRIPT_BYTES)).lines();
    let header: Header = serde_json::from_str(&lines.next()?.ok()?).ok()?;
    if !matches!(
        header.backend.as_str(),
        "parakeet" | "parakeet-cpp" | "confidential"
    ) || header
        .speech_provenance
        .and_then(|provenance| provenance.spoken_tag)
        .is_some_and(|tag| !is_parakeet_language(&tag))
    {
        return None;
    }
    Some(
        lines
            .map_while(Result::ok)
            .filter_map(|line| serde_json::from_str::<Statement>(&line).ok()?.text)
            .filter(|text| text.split_whitespace().nth(WORDS - 1).is_some())
            .map(|text| heard_only_by_parakeet(&text))
            .collect(),
    )
}

/// The language of `text`, when the detector is sure of it and only Parakeet hears it.
fn heard_only_by_parakeet(text: &str) -> Option<&'static str> {
    static DETECTOR: LazyLock<Detector> =
        LazyLock::new(|| Detector::with_allowlist(LANGUAGES.map(|(lang, _)| lang).to_vec()));
    // The detector doesn't know Maltese, whose letters no other of these languages has.
    if text.chars().filter(|c| "ħġċĦĠĊ".contains(*c)).count() >= 2 {
        return Some("mt");
    }
    let detected = DETECTOR.detect(text).filter(|info| info.is_reliable())?;
    LANGUAGES
        .iter()
        .find(|(lang, _)| *lang == detected.lang())
        .map(|(_, tag)| *tag)
        .filter(|tag| only_parakeet_hears(tag))
}

/// Every language Parakeet covers that the detector knows.
const LANGUAGES: [(Lang, &str); 24] = [
    (Lang::Bul, "bg"),
    (Lang::Ces, "cs"),
    (Lang::Dan, "da"),
    (Lang::Deu, "de"),
    (Lang::Ell, "el"),
    (Lang::Eng, "en-US"),
    (Lang::Est, "et"),
    (Lang::Fin, "fi"),
    (Lang::Fra, "fr"),
    (Lang::Hrv, "hr"),
    (Lang::Hun, "hu"),
    (Lang::Ita, "it"),
    (Lang::Lav, "lv"),
    (Lang::Lit, "lt"),
    (Lang::Nld, "nl"),
    (Lang::Pol, "pl"),
    (Lang::Por, "pt"),
    (Lang::Ron, "ro"),
    (Lang::Rus, "ru"),
    (Lang::Slk, "sk"),
    (Lang::Slv, "sl"),
    (Lang::Spa, "es-419"),
    (Lang::Swe, "sv"),
    (Lang::Ukr, "uk"),
];

#[cfg(test)]
mod tests {
    use serde_json::json;
    use solstone_core_journal_config::speech_language::PICKER_EUROPEAN_TAGS;
    use tempfile::TempDir;

    use super::super::test_computer::{read_config, write_config};
    use super::*;

    /// One sentence in each language Parakeet covers.
    const SENTENCES: [(&str, &str); 25] = [
        (
            "en-US",
            "We walked along the river before breakfast and talked about the garden.",
        ),
        (
            "de",
            "Wir sind vor dem Frühstück am Fluss entlang gegangen und haben über den Garten gesprochen.",
        ),
        (
            "es-419",
            "Antes del desayuno caminamos junto al río y hablamos mucho sobre el jardín.",
        ),
        (
            "fr",
            "Avant le petit déjeuner, nous avons marché au bord de la rivière et parlé du jardin.",
        ),
        (
            "it",
            "Prima di colazione abbiamo camminato lungo il fiume e parlato del giardino.",
        ),
        (
            "nl",
            "Voor het ontbijt hebben we langs de rivier gelopen en over de tuin gepraat.",
        ),
        (
            "pl",
            "Przed śniadaniem poszliśmy wzdłuż rzeki i rozmawialiśmy o ogrodzie.",
        ),
        (
            "pt",
            "Antes do café da manhã caminhamos ao longo do rio e conversamos sobre o jardim.",
        ),
        (
            "el",
            "Πριν από το πρωινό περπατήσαμε δίπλα στο ποτάμι και μιλήσαμε για τον κήπο.",
        ),
        ("sv", SWEDISH),
        (
            "da",
            "Før morgenmaden gik vi langs åen og talte om haven og om hvad vi skulle lave i weekenden.",
        ),
        ("cs", CZECH),
        (
            "sk",
            "Pred raňajkami sme išli popri rieke a rozprávali sme sa o záhrade a o počasí.",
        ),
        (
            "sl",
            "Pred zajtrkom smo šli ob reki in se pogovarjali o vrtu in o vremenu.",
        ),
        (
            "hr",
            "Prije doručka smo šetali uz rijeku i razgovarali o tome što ćemo posaditi u vrtu sljedećeg proljeća.",
        ),
        (
            "hu",
            "Reggeli előtt a folyó mentén sétáltunk, és a kertről meg az időjárásról beszélgettünk.",
        ),
        (
            "et",
            "Enne hommikusööki jalutasime jõe ääres ja rääkisime aiast ning ilmast.",
        ),
        (
            "fi",
            "Ennen aamiaista kävelimme joen vartta pitkin ja juttelimme puutarhasta ja säästä.",
        ),
        (
            "lv",
            "Pirms brokastīm mēs gājām gar upi un runājām par dārzu un laikapstākļiem.",
        ),
        (
            "lt",
            "Prieš pusryčius ėjome palei upę ir kalbėjomės apie sodą ir orą.",
        ),
        (
            "ro",
            "Înainte de micul dejun am mers de-a lungul râului și am vorbit despre grădină.",
        ),
        (
            "bg",
            "Преди закуска се разходихме край реката и говорихме за градината и времето.",
        ),
        (
            "ru",
            "Перед завтраком мы гуляли вдоль реки, обсуждали сад и думали, что бы ещё посадить этой весной.",
        ),
        (
            "uk",
            "Перед сніданком ми гуляли вздовж річки й розмовляли про сад і про погоду.",
        ),
        (
            "mt",
            "Qabel il-kolazzjon imxejna ħdejn ix-xmara u tkellimna dwar il-ġnien u t-temp.",
        ),
    ];
    const ENGLISH: &str = SENTENCES[0].1;
    const SWEDISH: &str =
        "Före frukosten gick vi längs ån och pratade om trädgården och om vädret.";
    const CZECH: &str = "Před snídaní jsme šli podél řeky a povídali si o zahradě a o počasí.";

    struct Journal {
        root: TempDir,
        recordings: u32,
    }

    impl Journal {
        fn new(config: &Value) -> Self {
            let root = tempfile::tempdir().unwrap();
            write_config(root.path(), config);
            Self {
                root,
                recordings: 0,
            }
        }

        /// A recording with these statements. Forty fill a day.
        fn record(&mut self, backend: &str, statements: &[&str]) {
            let (day, minute) = (self.recordings / 40, self.recordings % 40);
            self.recordings += 1;
            let segment = self.root.path().join(format!(
                "chronicle/202611{:02}/field/12{minute:02}00_60",
                day + 1
            ));
            fs::create_dir_all(&segment).unwrap();
            let lines: Vec<String> = std::iter::once(json!({"backend": backend}))
                .chain(statements.iter().map(|text| json!({"text": text})))
                .map(|line| line.to_string())
                .collect();
            fs::write(segment.join("mic_audio.jsonl"), lines.join("\n")).unwrap();
        }

        fn check(&self) -> LanguageCheck {
            check_spoken_language(&self.open(), &catalog(), LockOptions::default())
        }

        fn open(&self) -> Arc<JournalRoot> {
            Arc::new(JournalRoot::open(self.root.path()).unwrap())
        }

        fn transcribe(&self) -> Value {
            read_config(self.root.path())["transcribe"].clone()
        }
    }

    fn catalog() -> ReleaseCatalog {
        ReleaseCatalog::for_target("linux", "x86_64")
    }

    fn in_use() -> Value {
        json!({"setup": {"completed_at": 1_790_000_000.0}})
    }

    #[test]
    fn one_sentence_is_enough_to_tell_what_only_parakeet_hears() {
        let mut covered: Vec<_> = SENTENCES.iter().map(|(tag, _)| *tag).collect();
        covered.sort_unstable();
        let mut expected = PICKER_EUROPEAN_TAGS;
        expected.sort_unstable();
        assert_eq!(covered, expected);
        let mistaken: Vec<_> = SENTENCES
            .iter()
            .map(|(tag, sentence)| (*tag, heard_only_by_parakeet(sentence)))
            .filter(|(tag, heard)| *heard != Some(*tag).filter(|tag| only_parakeet_hears(tag)))
            .collect();
        assert_eq!(mistaken, []);
    }

    #[test]
    fn a_few_swedish_recordings_among_many_english_ones_keep_the_journal_on_parakeet() {
        let mut journal = Journal::new(&in_use());
        for _ in 0..200 {
            journal.record("parakeet", &[ENGLISH; 10]);
        }
        journal.record("parakeet", &[SWEDISH; 3]);
        journal.record("parakeet", &[ENGLISH, ENGLISH, SWEDISH, SWEDISH, SWEDISH]);
        assert_eq!(journal.check(), LanguageCheck::Done(Some("sv")));
        assert_eq!(
            journal.transcribe(),
            json!({
                "language": "sv",
                "language_check": {"version": 1, "found": "sv", "from": "recordings"}
            })
        );
        assert_eq!(journal.check(), LanguageCheck::NotDue, "it looks once");
    }

    #[test]
    fn scattered_or_single_finds_settle_nothing() {
        // The detector's mistakes are spread out, one to a recording.
        let mut scattered = Journal::new(&in_use());
        for _ in 0..8 {
            scattered.record("parakeet", &[ENGLISH, ENGLISH, ENGLISH, SWEDISH]);
        }
        // Three of them, but a small part of a long recording.
        scattered.record("parakeet", &[&[SWEDISH; 3][..], &[ENGLISH; 7]].concat());
        scattered.record("parakeet", &[&[SWEDISH; 3][..], &[ENGLISH; 7]].concat());
        // Too short to say anything.
        scattered.record("parakeet", &["Hej på dig du"; 9]);
        scattered.record("parakeet", &["Hej på dig du"; 9]);

        let mut single = Journal::new(&in_use());
        single.record("parakeet", &[SWEDISH; 9]);
        single.record("parakeet", &[ENGLISH; 9]);

        for journal in [scattered, single] {
            assert_eq!(journal.check(), LanguageCheck::Done(None));
            assert_eq!(
                journal.transcribe(),
                json!({"language_check": {"version": 1, "found": null}})
            );
        }
    }

    #[test]
    fn only_what_parakeet_wrote_counts_here_or_as_confidential_processing() {
        for (backend, found) in [
            ("parakeet", Some("sv")),
            ("parakeet-cpp", Some("sv")),
            ("confidential", Some("sv")),
            ("additional-local:cohere-nano-ext-r1-en", None),
            ("gemini", None),
        ] {
            let mut journal = Journal::new(&in_use());
            journal.record(backend, &[SWEDISH; 3]);
            journal.record(backend, &[SWEDISH; 3]);
            assert_eq!(journal.check(), LanguageCheck::Done(found), "{backend}");
        }
    }

    #[test]
    fn a_language_chosen_before_settings_listed_them_all_is_looked_into_and_a_later_one_is_not() {
        let mut early = in_use();
        early["transcribe"] = json!({"language": "de"});
        let mut journal = Journal::new(&early);
        journal.record("parakeet", &[CZECH; 3]);
        journal.record("parakeet", &[CZECH; 3]);

        let spoken = journal_language(early.as_object());
        let mut chosen = in_use();
        chosen["transcribe"] = json!({"language": "de", "language_check": {"found": null}});
        let mut changed = in_use();
        changed["transcribe"] = json!({"language": "fr"});
        for saved_meanwhile in [&chosen, &changed] {
            write_config(journal.root.path(), saved_meanwhile);
            let outcome = write_down(
                &journal.open(),
                &catalog(),
                LockOptions::default(),
                &spoken,
                Some("cs"),
            );
            assert_eq!(outcome, LanguageCheck::NotDue);
            assert_eq!(journal.transcribe(), saved_meanwhile["transcribe"]);
        }

        write_config(journal.root.path(), &early);
        assert_eq!(journal.check(), LanguageCheck::Done(Some("cs")));
    }

    #[test]
    fn a_look_that_cannot_finish_writes_nothing_and_is_due_again() {
        let journal = Journal::new(&in_use());
        fs::write(journal.root.path().join("chronicle"), b"not a directory").unwrap();
        assert_eq!(journal.check(), LanguageCheck::Unfinished);
        assert!(!read_config(journal.root.path()).contains_key("transcribe"));
        fs::remove_file(journal.root.path().join("chronicle")).unwrap();
        assert_eq!(journal.check(), LanguageCheck::Done(None));
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_listed_is_not_taken_to_hold_nothing() {
        use std::os::unix::fs::PermissionsExt;

        // The administrator account reads a folder whatever its mode.
        if nix::unistd::geteuid().is_root() {
            return;
        }
        let mut journal = Journal::new(&in_use());
        journal.record("parakeet", &[SWEDISH; 3]);
        journal.record("parakeet", &[SWEDISH; 3]);
        let root = journal.root.path();
        let day = day_dirs(root).unwrap().into_values().next().unwrap();
        let found = read_day_segments(root, PathOrDay::Directory(&day), |_| true).unwrap();
        let recording = found.segments[0].path().to_path_buf();
        let stream = recording.parent().unwrap().to_path_buf();
        assert_eq!(stream.parent(), Some(day.as_path()));
        let allow = |folder: &Path, mode| {
            fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
        };
        for folder in [&day, &stream] {
            allow(folder, 0o000);
            let outcome = journal.check();
            allow(folder, 0o755);
            assert_eq!(outcome, LanguageCheck::Unfinished, "{folder:?}");
            assert!(!read_config(root).contains_key("transcribe"), "{folder:?}");
        }

        // One recording that can't be read holds nothing up.
        journal.record("parakeet", &[SWEDISH; 3]);
        allow(&recording, 0o000);
        let outcome = journal.check();
        allow(&recording, 0o755);
        assert_eq!(outcome, LanguageCheck::Done(Some("sv")));
    }

    #[test]
    fn a_journal_still_being_set_up_is_looked_into_only_when_it_holds_speech() {
        let mut journal = Journal::new(&json!({}));
        assert_eq!(journal.check(), LanguageCheck::NotDue);
        assert!(read_config(journal.root.path()).is_empty());
        journal.record("parakeet", &[SWEDISH; 3]);
        journal.record("parakeet", &[SWEDISH; 3]);
        assert_eq!(journal.check(), LanguageCheck::Done(Some("sv")));
    }
}
