// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Past meetings follow the owner's answers about names.
//!
//! The journal asks the owner "is this name that person?" for a facet, and
//! the answer is kept in `entities/ambiguities.jsonl`. A new write honours it
//! at once. The activities already written do not: their people were resolved
//! and judged before the answer existed. Each discovery pass compares the
//! answers as they stand with the ones it last applied, and judges again the
//! activities of that facet that hold the name, with no model call
//! ([`solstone_core_talent_runtime::participation::judge_again`]).
//!
//! It reads the answers rather than hooking the route that saves one, so it
//! follows every way an answer changes: the owner's choice, a choice replaced
//! by another, a person removed (which reopens the question), a person
//! recovered, and an answer the review policy gave on its own.
//!
//! ⛔ An activity whose people the owner edited is never touched.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_entity::RetiredState;
use solstone_core_journal_io::durability::{ArtifactId, artifact};
use solstone_core_talent_runtime::participation::{
    LoggedOutputs, Rejudged, holds_asked, judge_again,
};

const VERSION: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Applied {
    version: u32,
    /// By question: the facet it was asked in, the name asked about, and the
    /// entity the owner said it is.
    answers: BTreeMap<String, Answer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Answer {
    facet: String,
    name: String,
    entity: String,
}

/// What one pass did, for the log and for tests.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Answers that differ from what was last applied.
    pub answers: usize,
    pub judged: usize,
    pub changed: usize,
    /// Answers that could not be applied this time, and will be tried again.
    pub waiting: usize,
}

/// What was last applied. Losing it costs one more pass over the facets that
/// hold an answer, and changes nothing a second time.
fn path(journal: &Path) -> PathBuf {
    journal.join(artifact(ArtifactId::NameAnswersApplied).path)
}

fn read_applied(journal: &Path) -> BTreeMap<String, Answer> {
    std::fs::read(path(journal))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Applied>(&bytes).ok())
        .filter(|applied| applied.version == VERSION)
        .map(|applied| applied.answers)
        .unwrap_or_default()
}

/// The facet answers as the journal holds them now.
fn standing(journal: &Path) -> Result<BTreeMap<String, Answer>, String> {
    // A row that can't be read holds no answer to follow; the entity store's
    // own readers are the ones that report it.
    let rows = solstone_core_entity::read_ambiguities(
        journal,
        solstone_core_entity::MalformedPolicy::Skip,
    )
    .map_err(|error| error.to_string())?;
    let mut answers = BTreeMap::new();
    for row in &rows {
        let text = |field: &str| row.get(field).and_then(Value::as_str);
        let scope = |field: &str| {
            row.get("scope")
                .and_then(|scope| scope.get(field))
                .and_then(Value::as_str)
        };
        // A person saved outside the facet needs a journal question.
        // Revisit only the facets whose activities asked it.
        if scope("kind") == Some("journal")
            && text("status") == Some("resolved")
            && let (Some(id), Some(name), Some(entity)) = (
                text("ambiguity_id"),
                text("normalized_query"),
                text("resolved_entity_id").filter(|entity| !entity.is_empty()),
            )
        {
            for origin in row["origins"].as_array().into_iter().flatten() {
                if origin["name_evidence"] == "possible_person"
                    && origin["lane"] == "talent.participation"
                    && let Some(facet) = origin["facet"].as_str()
                {
                    answers.insert(
                        format!("{id}/{facet}"),
                        Answer {
                            facet: facet.into(),
                            name: name.into(),
                            entity: entity.into(),
                        },
                    );
                }
            }
        }
        if let (Some(id), Some("facet"), Some(facet), Some(name), Some("resolved"), Some(entity)) = (
            text("ambiguity_id"),
            scope("kind"),
            scope("facet"),
            text("normalized_query"),
            text("status"),
            text("resolved_entity_id").filter(|entity| !entity.is_empty()),
        ) {
            answers.insert(
                id.to_owned(),
                Answer {
                    facet: facet.to_owned(),
                    name: name.to_owned(),
                    entity: entity.to_owned(),
                },
            );
        }
    }
    Ok(answers)
}

/// One name whose answer changed: who it was said to be, and who it is now.
#[derive(Debug, Default)]
struct Asked {
    questions: BTreeSet<String>,
    entities: BTreeSet<String>,
    /// Who those were merged into: a meeting written since names them, though
    /// no answer did.
    survivors: BTreeSet<String>,
    /// Set once an activity could not be written: the answer stays unapplied.
    failed: bool,
    /// Whether a person here is retired couldn't be read. Judging without that
    /// could take someone out of a meeting they were in, so no activity is judged.
    untold: bool,
}

/// Apply every answer that changed since the last pass.
pub fn pass(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Outcome, String> {
    let applied = read_applied(journal);
    let answers = standing(journal)?;
    if applied == answers {
        return Ok(Outcome::default());
    }
    // By facet, then by name. Both the answer as it was and as it is count: a
    // name whose answer was taken back is judged again under what holds now.
    let mut changed = BTreeMap::<String, BTreeMap<String, Asked>>::new();
    for (id, answer) in applied
        .iter()
        .filter(|(id, answer)| answers.get(*id) != Some(answer))
        .chain(
            answers
                .iter()
                .filter(|(id, answer)| applied.get(*id) != Some(answer)),
        )
    {
        let asked = changed
            .entry(answer.facet.clone())
            .or_default()
            .entry(answer.name.clone())
            .or_default();
        asked.questions.insert(id.clone());
        asked.entities.insert(answer.entity.clone());
        let mut current = answer.entity.clone();
        for _ in 0..16 {
            match solstone_core_entity::retired_state(journal, &current) {
                Ok(Some(RetiredState::Merged { successor })) => {
                    asked.survivors.insert(successor.clone());
                    current = successor;
                }
                Ok(_) => break,
                // Who a meeting names now can't be told, so the answer waits.
                Err(error) => {
                    log::warn!("name answers: {error}");
                    asked.untold = true;
                    break;
                }
            }
        }
    }
    for asked in changed.values_mut().flat_map(BTreeMap::values_mut) {
        let Asked {
            entities,
            survivors,
            ..
        } = asked;
        survivors.retain(|id| !entities.contains(id));
    }
    let mut outcome = Outcome {
        answers: changed
            .values()
            .flat_map(|names| names.values())
            .flat_map(|asked| &asked.questions)
            .collect::<BTreeSet<_>>()
            .len(),
        ..Outcome::default()
    };
    // Run logs are read only if some record needs one.
    let logs = LoggedOutputs::read(journal);
    let mut now_applied = applied.clone();
    for (facet, names) in &mut changed {
        for day in activity_days(journal, facet) {
            let records =
                match solstone_core_facets::load_activity_records(journal, facet, &day, true) {
                    Ok(records) => records,
                    // A day that can't be read now holds activities no one
                    // judged, so every answer in the facet is tried again.
                    Err(error) => {
                        log::warn!(
                            "name answers: {facet} {day} unreadable, will try again: {error}"
                        );
                        names.values_mut().for_each(|asked| asked.failed = true);
                        continue;
                    }
                };
            for record in &records {
                let (Some(record_id), Some(listed)) = (
                    record.get("id").and_then(Value::as_str),
                    record.get("participation").and_then(Value::as_array),
                ) else {
                    continue;
                };
                for (name, asked) in names.iter_mut().filter(|(_, asked)| !asked.untold) {
                    let survivors = asked
                        .survivors
                        .iter()
                        .map(String::as_str)
                        .collect::<Vec<_>>();
                    let entities = asked
                        .entities
                        .iter()
                        .map(String::as_str)
                        .chain(survivors.iter().copied())
                        .collect::<Vec<_>>();
                    if !listed
                        .iter()
                        .any(|entry| holds_asked(entry, name, &entities))
                    {
                        continue;
                    }
                    checkpoint()?;
                    outcome.judged += 1;
                    match judge_again(
                        journal, facet, &day, record_id, name, &entities, &survivors, &logs,
                    ) {
                        Ok(Rejudged::Changed) => outcome.changed += 1,
                        Ok(_) => {}
                        // A facet that is muted or a lock that is busy now
                        // may not be later. The rest are still judged, and
                        // the answer is tried again on the next pass. Said
                        // once for each name, not once for each activity.
                        Err(error) => {
                            if !asked.failed {
                                log::warn!(
                                    "name answers: {facet} {day} {record_id} not judged, will try again: {error}"
                                );
                            }
                            asked.failed = true;
                        }
                    }
                }
            }
        }
        // Recorded facet by facet, so a pass that is cut short keeps what it
        // finished. A question whose activities could not all be judged
        // stays as it was.
        let before = now_applied.clone();
        for asked in names.values() {
            if asked.failed || asked.untold {
                outcome.waiting += asked.questions.len();
                continue;
            }
            for id in &asked.questions {
                match answers.get(id) {
                    Some(answer) => now_applied.insert(id.clone(), answer.clone()),
                    None => now_applied.remove(id),
                };
            }
        }
        if now_applied != before {
            let path = path(journal);
            std::fs::create_dir_all(path.parent().expect("health parent"))
                .map_err(|error| error.to_string())?;
            solstone_core_journal_io::write_json_checked(
                path,
                &Applied {
                    version: VERSION,
                    answers: now_applied.clone(),
                },
                solstone_core_journal_io::JsonWriteOptions::default(),
                checkpoint,
            )
            .map_err(|error| error.to_string())?;
        }
    }
    log::info!(
        "{}",
        solstone_core_cli_copy::display_for(
            solstone_core_cli_copy::ENGLISH,
            "journal.cli.think.log.name.answers",
            [
                ("answers", &(outcome.answers)),
                ("judged", &(outcome.judged)),
                ("changed", &(outcome.changed)),
                ("waiting", &(outcome.waiting))
            ]
        )
    );
    Ok(outcome)
}

fn activity_days(journal: &Path, facet: &str) -> Vec<String> {
    let mut days = std::fs::read_dir(journal.join("facets").join(facet).join("activities"))
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "jsonl").then(|| path.file_stem()?.to_str().map(str::to_owned))?
        })
        .filter(|day| solstone_core_journal_io::is_day_key(day))
        .collect::<Vec<_>>();
    days.sort_unstable();
    days
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const DAY: &str = "20260101";
    const SEGMENT: &str = "090000_60";

    fn write(path: PathBuf, text: String) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// A facet with one meeting that heard "Ada" before the owner said who
    /// that is: listed under the bare name, not attending.
    fn facet_that_heard_ada(root: &Path, facet: &str) {
        solstone_core_facets::create_facet(root, facet, facet, "", "", "", None).unwrap();
        write(
            root.join(format!("facets/{facet}/entities/{DAY}.jsonl")),
            format!("{}\n", json!({"id":"ada","name":"Ada","type":"Person"})),
        );
        let said = json!([{"name":"Ada","role":"attendee","source":"voice"}]);
        write(
            root.join(format!("facets/{facet}/activities/{DAY}.jsonl")),
            format!(
                "{}\n",
                json!({"id":"meeting","segments":[SEGMENT],
                    "participation":[{"name":"Ada","role":"mentioned","source":"voice","entity_id":"ada"}],
                    "participation_said": said})
            ),
        );
    }

    fn journal() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        for (id, name) in [("ada_lovelace", "Ada Lovelace"), ("ada_byron", "Ada Byron")] {
            write(
                root.join(format!("entities/{id}/entity.json")),
                json!({"id":id,"name":name,"type":"Person"}).to_string(),
            );
        }
        let talents = root.join(format!("chronicle/{DAY}/{SEGMENT}/talents"));
        write(
            talents.join("sense.json"),
            json!({"meeting_detected":true}).to_string(),
        );
        write(
            talents.join("speaker_labels.json"),
            json!({"labels":[]}).to_string(),
        );
        write(talents.join("speakers.json"), json!(["Ada"]).to_string());
        facet_that_heard_ada(root, "work");
        facet_that_heard_ada(root, "home");
        journal
    }

    /// The journal asks who "Ada" is in a facet, and the owner answers.
    fn answer(root: &Path, facet: &str, entity: &str) {
        let scope = json!({"kind":"facet","facet":facet});
        let people =
            ["ada_lovelace", "ada_byron"].map(|id| solstone_core_entity::EntityResolutionEntity {
                id: Some(id.to_owned()),
                name: if id == "ada_lovelace" {
                    "Ada Lovelace"
                } else {
                    "Ada Byron"
                }
                .to_owned(),
                aka: Vec::new(),
                emails: Vec::new(),
                blocked: false,
            });
        solstone_core_entity::record_entity_resolution(
            root,
            "Ada",
            &people,
            scope.clone(),
            json!({"lane":"talent.participation","facet":facet,"day":DAY,"record_id":"meeting","field":"speaker.name"}),
            90.0,
            false,
        )
        .unwrap();
        solstone_core_entity::record_ambiguity_choice(
            root,
            &solstone_core_entity::AmbiguityChoiceRequest {
                scope,
                query: "Ada".to_owned(),
                entity_id: entity.to_owned(),
                origin: None,
            },
            &[solstone_core_entity::AmbiguityChoiceEntity {
                id: entity.to_owned(),
                blocked: false,
            }],
        )
        .unwrap();
    }

    fn listed(root: &Path, facet: &str) -> (String, String) {
        let record = solstone_core_facets::get_activity_record(root, facet, DAY, "meeting")
            .unwrap()
            .unwrap();
        let entry = &record["participation"][0];
        (
            entry["entity_id"].as_str().unwrap_or_default().to_owned(),
            entry["role"].as_str().unwrap_or_default().to_owned(),
        )
    }

    fn run(root: &Path) -> Outcome {
        pass(root, &|| Ok(())).unwrap()
    }

    /// The person the answer named is gone, and who they became can't be read.
    #[test]
    fn an_answer_whose_person_cant_be_told_waits_and_changes_nothing() {
        let journal = journal();
        let root = journal.path();
        answer(root, "work", "ada_lovelace");
        std::fs::remove_dir_all(root.join("entities/ada_lovelace")).unwrap();
        let activities = root.join(format!("facets/work/activities/{DAY}.jsonl"));
        let before = std::fs::read(&activities).unwrap();
        let retired = root.join("entities/retired.json");
        std::fs::write(&retired, "{not json").unwrap();
        let outcome = run(root);
        assert_eq!((outcome.judged, outcome.waiting), (0, 1), "{outcome:?}");
        assert_eq!(std::fs::read(&activities).unwrap(), before);
        std::fs::write(
            &retired,
            json!({"ids":{"ada_lovelace":{"state":"merged","dir":"ada_lovelace","successor":"ada_byron"}}})
                .to_string(),
        )
        .unwrap();
        assert_eq!(run(root).changed, 1);
        assert_eq!(
            listed(root, "work"),
            ("ada_byron".to_owned(), "attendee".to_owned())
        );
    }

    #[test]
    fn a_day_that_cant_be_read_holds_the_answer_and_not_the_other_days() {
        let journal = journal();
        let root = journal.path();
        answer(root, "work", "ada_lovelace");
        // Not a file, so it can't be read. It comes before the day that can.
        let unread = root.join("facets/work/activities/20251231.jsonl");
        std::fs::create_dir_all(&unread).unwrap();
        let outcome = run(root);
        assert_eq!((outcome.changed, outcome.waiting), (1, 1), "{outcome:?}");
        let attending = ("ada_lovelace".to_owned(), "attendee".to_owned());
        assert_eq!(listed(root, "work"), attending);
        // Still waiting, so the next pass looks again.
        assert_eq!(run(root).waiting, 1);
        std::fs::remove_dir(&unread).unwrap();
        assert_eq!(run(root).waiting, 0);
        assert_eq!(run(root), Outcome::default());
        assert_eq!(listed(root, "work"), attending);
    }

    #[test]
    fn a_journal_question_with_an_empty_answer_is_not_an_answer() {
        let journal = journal();
        let root = journal.path();
        write(
            root.join("entities/ambiguities.jsonl"),
            format!(
                "{}\n",
                json!({"ambiguity_id":"a1","status":"resolved","normalized_query":"ada",
                    "resolved_entity_id":"","scope":{"kind":"journal"},
                    "origins":[{"lane":"talent.participation","facet":"work",
                        "name_evidence":"possible_person"}]})
            ),
        );
        assert!(standing(root).unwrap().is_empty());
    }

    #[test]
    fn a_journal_choice_revisits_the_activity_that_asked_about_a_spelling() {
        use solstone_core_entity as entity;
        let journal = journal();
        let root = journal.path();
        write(
            root.join("entities/jose/entity.json"),
            json!({"id":"jose","name":"José","type":"Person"}).to_string(),
        );
        let said =
            json!([{"name":"Jose","role":"mentioned","source":"transcript","entity_id":null}]);
        write(
            root.join(format!("facets/work/activities/{DAY}.jsonl")),
            format!(
                "{}\n",
                json!({"id":"meeting","segments":[SEGMENT],"participation":said,"participation_said":said})
            ),
        );
        let people = entity::load_all_journal_entities(root)
            .unwrap()
            .iter()
            .map(|p| p.resolution_entity())
            .collect::<Vec<_>>();
        let scope = json!({"kind":"journal"});
        entity::record_entity_resolution(root,"Jose",&people,scope.clone(),json!({"lane":"talent.participation","facet":"work","day":DAY,"record_id":"meeting","field":"participation.name"}),90.,false).unwrap();
        entity::record_ambiguity_choice(
            root,
            &entity::AmbiguityChoiceRequest {
                scope,
                query: "Jose".into(),
                entity_id: "jose".into(),
                origin: None,
            },
            &[entity::AmbiguityChoiceEntity {
                id: "jose".into(),
                blocked: false,
            }],
        )
        .unwrap();
        solstone_core_facets::save_facet_entity_link(
            root,
            "work",
            "jose",
            "jose",
            &Default::default(),
        )
        .unwrap();
        assert_eq!(run(root).judged, 1);
        assert_eq!(listed(root, "work").0, "jose");
        assert_eq!(run(root), Outcome::default());
    }

    #[test]
    fn a_past_meeting_follows_each_answer_in_the_facet_it_was_given_in() {
        let journal = journal();
        let root = journal.path();
        let unanswered = ("ada".to_owned(), "mentioned".to_owned());
        // No answers: nothing to do, and nothing written.
        assert_eq!(run(root), Outcome::default());
        assert!(!path(root).exists());

        answer(root, "work", "ada_lovelace");
        assert_eq!(
            run(root),
            Outcome {
                answers: 1,
                judged: 1,
                changed: 1,
                waiting: 0
            }
        );
        assert_eq!(
            listed(root, "work"),
            ("ada_lovelace".to_owned(), "attendee".to_owned())
        );
        // The other facet heard the same name and was not answered for.
        assert_eq!(listed(root, "home"), unanswered);
        // Applied once: the next pass does nothing.
        assert_eq!(run(root), Outcome::default());

        // The owner changes the answer, and the meeting follows it.
        answer(root, "work", "ada_byron");
        assert_eq!(run(root).changed, 1);
        assert_eq!(
            listed(root, "work"),
            ("ada_byron".to_owned(), "attendee".to_owned())
        );
        assert_eq!(listed(root, "home"), unanswered);
    }

    /// The person an answer named was merged into Grace, and a meeting written
    /// since names Grace. Changing the answer moves it.
    #[test]
    fn a_meeting_linked_to_a_survivor_follows_a_changed_answer() {
        let journal = journal();
        let root = journal.path();
        answer(root, "work", "ada_lovelace");
        run(root);
        write(
            root.join("entities/grace/entity.json"),
            json!({"id":"grace","name":"Grace Hopper","type":"Person"}).to_string(),
        );
        std::fs::remove_dir_all(root.join("entities/ada_lovelace")).unwrap();
        let day = root.join(format!("facets/work/activities/{DAY}.jsonl"));
        let written = std::fs::read_to_string(&day)
            .unwrap()
            .replace("ada_lovelace", "grace");
        write(day, written);
        assert_eq!(listed(root, "work").0, "grace");

        // While who was merged can't be read, the answer waits.
        let record = root.join("entities/retired.json");
        answer(root, "work", "ada_byron");
        write(record.clone(), "{not json".to_owned());
        assert_eq!(run(root).waiting, 1);
        assert_eq!(listed(root, "work").0, "grace");

        write(
            record,
            json!({"ids":{"ada_lovelace":{"state":"merged","dir":"ada_lovelace","successor":"grace"}}})
                .to_string(),
        );
        assert_eq!(run(root).changed, 1);
        assert_eq!(
            listed(root, "work"),
            ("ada_byron".to_owned(), "attendee".to_owned())
        );
        assert_eq!(run(root), Outcome::default());
    }

    fn set_muted(root: &Path, facet: &str, muted: bool) {
        let path = root.join(format!("facets/{facet}/facet.json"));
        let mut declaration: Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        declaration["muted"] = json!(muted);
        std::fs::write(path, declaration.to_string()).unwrap();
    }

    #[test]
    fn an_answer_that_cant_be_applied_now_waits_and_is_applied_later() {
        let journal = journal();
        let root = journal.path();
        answer(root, "work", "ada_lovelace");
        set_muted(root, "work", true);

        let held = run(root);
        assert_eq!((held.changed, held.waiting), (0, 1));
        assert_eq!(listed(root, "work").0, "ada");
        // Still waiting on the next pass, not counted as done.
        assert_eq!(run(root).waiting, 1);

        set_muted(root, "work", false);
        let applied = run(root);
        assert_eq!((applied.changed, applied.waiting), (1, 0));
        assert_eq!(
            listed(root, "work"),
            ("ada_lovelace".to_owned(), "attendee".to_owned())
        );
        assert_eq!(run(root), Outcome::default());
    }

    #[test]
    fn a_person_removed_reopens_the_question_and_the_meeting_follows() {
        let journal = journal();
        let root = journal.path();
        answer(root, "work", "ada_lovelace");
        assert_eq!(run(root).changed, 1);
        // What removing the person does to the question: it is open again.
        let rows = root.join("entities/ambiguities.jsonl");
        let reopened = std::fs::read_to_string(&rows)
            .unwrap()
            .lines()
            .map(|line| {
                let mut row: Value = serde_json::from_str(line).unwrap();
                row["status"] = json!("open");
                row["resolved_entity_id"] = Value::Null;
                row["resolved_at"] = Value::Null;
                row.to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(rows, format!("{reopened}\n")).unwrap();

        assert_eq!(run(root).changed, 1);
        // No one answers for the name now: it is the bare name the day
        // detected again, and nothing shows that name attending.
        assert_eq!(
            listed(root, "work"),
            ("ada".to_owned(), "mentioned".to_owned())
        );
        assert_eq!(run(root), Outcome::default());
    }

    #[test]
    fn losing_what_was_applied_costs_one_pass_that_changes_nothing() {
        let journal = journal();
        let root = journal.path();
        answer(root, "work", "ada_lovelace");
        assert_eq!(run(root).changed, 1);
        std::fs::remove_file(path(root)).unwrap();

        assert_eq!(
            run(root),
            Outcome {
                answers: 1,
                judged: 1,
                changed: 0,
                waiting: 0
            }
        );
        assert_eq!(run(root), Outcome::default());
    }
}
