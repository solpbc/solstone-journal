// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What Sense is told about imported files and files from a folder the owner chose.
//!
//! A note there is the owner's own. A document or a transcript arrives whole and can be somebody
//! else's, and a small model tells both as the owner's doing unless a rule says otherwise.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_format::content::AdmittedCategory;
use solstone_core_format::folder::{FOLDER_TRANSCRIPT_FILE, is_folder_source_name};

use crate::{JournalOwner, NamedActor};

const FOLDER_DOCUMENT: &str = "- The document here is a file from the owner's folder, and the owner did not write it unless it names the owner as its writer. Begin with `Saved` and ";
pub(crate) const IMPORTED_DOCUMENT: &str = "- The owner saved the imported document. Look for its author's name at the end as well as the start. In the document, 'I' means its writer. Without a byline or signature, attribute it to an unnamed writer. The owner is not the author unless explicitly credited. In English begin with `Saved`. In other languages express that meaning naturally. In either case, ";
const DOCUMENT_RULE: &str = "say whose words they are: `\"Saved Maya Chen's letter asking the council for a crossing.\"`, or `\"Saved an essay by an unnamed writer about learning to sail.\"` when it names nobody. Never say the owner wrote, asked for, submitted or reflected on what is in it. Write `facets[].activity` the same way.\n";

const TRANSCRIPT_RULE: &str = "- The transcript here is a file from the owner's folder, and the owner is not one of its speakers. Begin with `Saved a transcript in which` and name who spoke: `\"Saved a transcript in which Maya Chen asked Tom Ruiz to move the deadline.\"` Never say the owner discussed, reported, agreed to or planned what its speakers did. Write `facets[].activity` the same way.\n";

/// Only standalone imports use the saved-file framing. Attachments retain their sender context.
pub(crate) fn rules(
    journal: &Path,
    composed: &Map<String, Value>,
    source: Option<&str>,
    kinds: Option<&BTreeSet<AdmittedCategory>>,
) -> String {
    let Some(kinds) = kinds else {
        return String::new();
    };
    let folder = source.is_some_and(is_folder_source_name);
    let mut rules = String::new();
    if kinds.contains(&AdmittedCategory::Documents) {
        if folder {
            rules.push_str(FOLDER_DOCUMENT);
        } else if matches!(
            composed.get("stream").and_then(Value::as_str),
            Some("import.text" | "import.document")
        ) {
            rules.push_str(IMPORTED_DOCUMENT);
        } else {
            return rules;
        }
        rules.push_str(DOCUMENT_RULE);
        if !folder {
            rules.push_str("- For the document, copy the same sentence into the relevant facet activity. The writer's requests and experiences belong to the writer, even when unnamed. Keep any separate note distinct.\n");
        }
    }
    if folder
        && kinds.contains(&AdmittedCategory::Transcripts)
        && spoken_by_others(journal, composed)
    {
        rules.push_str(TRANSCRIPT_RULE);
    }
    rules
}

/// Whether the segment's transcript file names everyone who speaks in it, and none of them can be
/// the owner. A model left to check that itself gets it wrong, and telling it so about a call the
/// owner was on would be worse than saying nothing, so any doubt is a no.
fn spoken_by_others(journal: &Path, composed: &Map<String, Value>) -> bool {
    let part = |key: &str| composed.get(key).and_then(Value::as_str);
    let (Some(day), Some(segment)) = (part("day"), part("segment")) else {
        return false;
    };
    let Some(dir) =
        solstone_core_system_health::find_segment_dir(journal, day, segment, part("stream"))
    else {
        return false;
    };
    let Ok(text) = fs::read_to_string(dir.join(FOLDER_TRANSCRIPT_FILE)) else {
        return false;
    };
    let mut speakers = BTreeSet::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        if row.get("folder").is_some() {
            continue;
        }
        let Some(speaker) = row.get("speaker").and_then(Value::as_str) else {
            return false;
        };
        speakers.insert(speaker.trim().to_owned());
    }
    if speakers.is_empty() || !speakers.iter().all(|speaker| is_full_name(speaker)) {
        return false;
    }
    let Ok(owner) = JournalOwner::load(journal) else {
        return false;
    };
    // Without a name for the owner, nobody can be told apart from them.
    if owner.forms.is_empty() {
        return false;
    }
    let owner_words = owner
        .forms
        .iter()
        .flat_map(|form| words(form))
        .collect::<Vec<_>>();
    speakers.iter().all(|speaker| {
        matches!(owner.actor(speaker), NamedActor::Other)
            && !words(speaker).iter().any(|word| {
                owner_words
                    .iter()
                    .any(|own| own.starts_with(word.as_str()) || word.starts_with(own.as_str()))
            })
    })
}

/// A first and last name. One word can be a role ("Host") or a nickname, and "Speaker 2" is no
/// one's name.
fn is_full_name(speaker: &str) -> bool {
    let words = words(speaker);
    words.len() >= 2
        && !speaker.chars().any(char::is_numeric)
        && !words.iter().any(|word| {
            matches!(
                word.as_str(),
                "speaker" | "unknown" | "guest" | "host" | "participant" | "user" | "caller"
            )
        })
}

fn words(name: &str) -> Vec<String> {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() > 1)
        .map(str::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const DAY: &str = "20261214";
    const SEGMENT: &str = "090000_300";
    const STREAM: &str = "laptop_folder_0123456789ab";
    const SOURCE: &str = "folder_0123456789ab";

    fn journal(identity: &Value) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            json!({ "identity": identity }).to_string(),
        )
        .unwrap();
        root
    }

    fn rules_for(
        journal: &Path,
        source: Option<&str>,
        kinds: &[AdmittedCategory],
        speakers: &[Option<&str>],
    ) -> String {
        let dir = journal
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join(SEGMENT);
        fs::create_dir_all(&dir).unwrap();
        let mut rows = format!("{}\n", json!({"folder": {"source": "folder"}}));
        for speaker in speakers {
            let mut row = json!({"start": "00:00:00", "text": "hello", "source": "folder"});
            if let Some(speaker) = speaker {
                row["speaker"] = json!(speaker);
            }
            rows.push_str(&format!("{row}\n"));
        }
        fs::write(dir.join(FOLDER_TRANSCRIPT_FILE), rows).unwrap();
        let composed = json!({"day": DAY, "segment": SEGMENT, "stream": STREAM});
        rules(
            journal,
            composed.as_object().unwrap(),
            source,
            Some(&kinds.iter().copied().collect()),
        )
    }

    #[test]
    fn each_kind_of_folder_file_gets_only_its_own_rule() {
        use AdmittedCategory::{Documents, Notes, Photos, Transcripts};
        let root = journal(&json!({"name": "Robin Vale", "preferred": "Robin"}));
        let others = [Some("Maya Chen"), Some("Tom Ruiz")];
        let of = |kinds: &[AdmittedCategory]| rules_for(root.path(), Some(SOURCE), kinds, &others);
        assert_eq!(of(&[Notes, Photos]), "");
        assert_eq!(
            of(&[Notes, Documents]),
            format!("{FOLDER_DOCUMENT}{DOCUMENT_RULE}")
        );
        assert_eq!(of(&[Notes, Transcripts]), TRANSCRIPT_RULE);
        assert_eq!(
            of(&[Documents, Transcripts]),
            format!("{FOLDER_DOCUMENT}{DOCUMENT_RULE}{TRANSCRIPT_RULE}")
        );
        for source in [
            None,
            Some("screen"),
            Some("obsidian"),
            Some("folder_nothex123456"),
        ] {
            assert_eq!(
                rules_for(root.path(), source, &[Documents, Transcripts], &others),
                "",
                "{source:?}"
            );
        }
    }

    #[test]
    fn a_transcript_the_owner_could_be_in_gets_no_rule() {
        let kinds = [AdmittedCategory::Transcripts];
        let root = journal(&json!({"name": "Robin Vale", "preferred": "Robin"}));
        for speakers in [
            vec![Some("Maya Chen"), Some("Robin Vale")],
            vec![Some("Maya Chen"), Some("robin v.")],
            vec![Some("Maya Chen"), Some("Rob Valentine")],
            vec![Some("Maya Chen"), Some("You")],
            vec![Some("Maya Chen"), Some("Host")],
            vec![Some("Maya Chen"), Some("Speaker 2")],
            vec![Some("Maya Chen"), Some("Unknown Speaker")],
            vec![Some("Maya Chen"), None],
            vec![],
        ] {
            assert_eq!(
                rules_for(root.path(), Some(SOURCE), &kinds, &speakers),
                "",
                "{speakers:?}"
            );
        }
        // Nobody can be told apart from an owner the journal has no name for.
        let unnamed = journal(&json!({}));
        assert_eq!(
            rules_for(unnamed.path(), Some(SOURCE), &kinds, &[Some("Maya Chen")]),
            ""
        );
    }
}
