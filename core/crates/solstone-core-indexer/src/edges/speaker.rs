// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;
use solstone_core_entity::IdentityObservation;
use solstone_core_transcripts::{LabelEvidence, label_naming};

use super::candidates::EdgeResolver;
use super::{
    EdgeContext, EdgeError, EdgeRow, EdgeValue, JsonObject, json_truthy, segment_start_ts_ms,
};

/// Immutable speaker view for one edge scan; a new resolver observes entity changes.
pub(super) struct SpeakerEntityIndex {
    admissible_speakers: BTreeSet<String>,
    /// Each effective id's folder. Labels name speakers by id; edges key an
    /// entity by its folder.
    folders_by_id: BTreeMap<String, String>,
    /// The owner's folder, when the journal has one owner.
    owner: Option<String>,
}

pub(crate) fn extract_speaker_edges(
    payload: &JsonObject,
    context: &EdgeContext,
    resolver: &mut EdgeResolver,
) -> Result<Vec<EdgeRow>, EdgeError> {
    let (composite_id, segment) = parse_speaker_label_path(&context.path)?;
    let Some(Value::Array(labels)) = payload.get("labels") else {
        return Ok(Vec::new());
    };

    let named = distinct_named_speakers(labels);
    if named.is_empty() {
        return Ok(Vec::new());
    }

    let ts = segment_start_ts_ms(&context.day, &segment, &resolver.owner_timezone()?)?;
    let entities = resolver.speaker_entities()?;
    let speaker_ids = named
        .into_iter()
        .map(|(id, evidence)| (entities.folder_of(id), evidence))
        .filter(|(folder, evidence)| entities.names(folder, *evidence))
        .map(|(folder, _)| folder)
        .collect::<BTreeSet<_>>();
    Ok(spoke_with_rows(&speaker_ids, context, &composite_id, ts))
}

pub(super) fn build_speaker_entity_index(
    journal: &Path,
    owner: Option<String>,
) -> Result<SpeakerEntityIndex, EdgeError> {
    let mut admissible_speakers = BTreeSet::new();
    for (entity_id, entity) in load_journal_entities(journal)? {
        if is_admissible_speaker_entity(&entity) {
            admissible_speakers.insert(entity_id);
        }
    }
    Ok(SpeakerEntityIndex {
        admissible_speakers,
        folders_by_id: super::candidates::identity_dirs_by_id(journal)
            .map_err(|error| EdgeError::Io(error.to_string()))?,
        owner,
    })
}

fn parse_speaker_label_path(path: &str) -> Result<(String, String), EdgeError> {
    let normalized = path.replace('\\', "/");
    let parts: Vec<&str> = normalized.split('/').collect();
    if parts.len() != 5 || parts[3] != "talents" || parts[4] != "speaker_labels.json" {
        return Err(EdgeError::InvalidJsonPayload {
            source: "speaker labels",
            value_type: "invalid path",
        });
    }
    Ok((parts[..3].join("/"), parts[2].to_string()))
}

fn distinct_named_speakers(labels: &[Value]) -> BTreeSet<(&str, LabelEvidence)> {
    labels
        .iter()
        .filter_map(Value::as_object)
        .filter_map(label_naming)
        .collect()
}

fn spoke_with_rows(
    speaker_ids: &BTreeSet<String>,
    context: &EdgeContext,
    composite_id: &str,
    ts: i64,
) -> Vec<EdgeRow> {
    let speakers: Vec<String> = speaker_ids.iter().cloned().collect();
    let mut rows = Vec::new();
    for left_index in 0..speakers.len() {
        for right in speakers.iter().skip(left_index + 1) {
            rows.push(EdgeRow {
                src: speakers[left_index].clone(),
                dst: right.clone(),
                kind: "spoke-with".to_string(),
                src_name: EdgeValue::Null,
                dst_name: EdgeValue::Null,
                day: Some(context.day.clone()),
                facet: Some(context.facet.clone()),
                source: "speaker".to_string(),
                path: context.path.clone(),
                anchor: Some(composite_id.to_string()),
                label: EdgeValue::Text(String::new()),
                ts: EdgeValue::Int(ts),
                weight: 1,
            });
        }
    }
    rows
}

impl SpeakerEntityIndex {
    /// Write everything extraction reads from this index, in a stable order.
    pub(super) fn describe(&self, text: &mut String) {
        use std::fmt::Write as _;
        let _ = write!(
            text,
            "{:?}{:?}{:?}",
            self.admissible_speakers, self.folders_by_id, self.owner
        );
    }

    /// Whether a label's evidence links the person in `folder`. A match to
    /// another person's voice never names the owner: the line was matched to
    /// someone since merged into them.
    ///
    /// The pages also leave out a line matched to the owner's voice while that
    /// voice isn't confirmed. Links don't ask that. The saved voice is read by
    /// a crate that depends on this one, and nothing brings stored links
    /// current when its file is lost or damaged.
    fn names(&self, folder: &str, evidence: LabelEvidence) -> bool {
        self.admissible_speakers.contains(folder)
            && !(evidence == LabelEvidence::Voice && self.owner.as_deref() == Some(folder))
    }

    /// The folder of the entity a label names by id, or the id itself.
    fn folder_of(&self, id: &str) -> String {
        self.folders_by_id
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_owned())
    }
}

fn load_journal_entities(journal: &Path) -> Result<Vec<(String, JsonObject)>, EdgeError> {
    let entities_dir = journal.join("entities");
    if !entities_dir.exists() {
        return Ok(Vec::new());
    }
    if !entities_dir.is_dir() {
        return Err(EdgeError::Io(format!(
            "{} is not a directory",
            entities_dir.display()
        )));
    }
    let mut entity_files = Vec::new();
    for entry in fs::read_dir(&entities_dir).map_err(|error| {
        EdgeError::Io(format!(
            "entity directory read failed for {}: {error}",
            entities_dir.display()
        ))
    })? {
        let entry = entry.map_err(|error| {
            EdgeError::Io(format!(
                "entity directory entry read failed for {}: {error}",
                entities_dir.display()
            ))
        })?;
        if !entry
            .file_type()
            .map_err(|error| {
                EdgeError::Io(format!(
                    "entity file type read failed for {}: {error}",
                    entry.path().display()
                ))
            })?
            .is_dir()
        {
            continue;
        }
        let entity_id = entry.file_name().to_string_lossy().into_owned();
        // A folder the store can't place inside the journal holds no entity.
        let Ok(entity_file) = solstone_core_entity::entity_identity_path(journal, &entity_id)
        else {
            continue;
        };
        if entity_file.is_file() {
            entity_files.push((entity_id, entity_file));
        }
    }
    entity_files.sort_by(|left, right| left.0.cmp(&right.0));

    // A damaged identity is skipped; one that can't be read stops the build.
    let mut entities = Vec::new();
    for (entity_id, entity_file) in entity_files {
        let observed = solstone_core_entity::observe_entity_identity(journal, &entity_id)
            .map_err(|error| EdgeError::Io(error.to_string()))?;
        match observed {
            IdentityObservation::Present(snapshot) => {
                if let Value::Object(entity) = snapshot.value().clone() {
                    entities.push((entity_id, entity));
                }
            }
            IdentityObservation::Unreadable(detail) => {
                return Err(EdgeError::Io(format!(
                    "entity read failed for {}: {detail}",
                    entity_file.display()
                )));
            }
            IdentityObservation::Absent | IdentityObservation::Malformed(_) => {}
        }
    }
    Ok(entities)
}

// This mirrors `is_admissible_person` for the indexer's raw JSON entities.
pub(super) fn is_admissible_speaker_entity(entity: &JsonObject) -> bool {
    entity.get("type").and_then(Value::as_str) == Some("Person")
        && !json_truthy(entity.get("blocked"))
        && !entity
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(solstone_core_entity::is_placeholder_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::reserve_temp_path;
    use serde_json::json;

    fn temp_root(name: &str) -> std::path::PathBuf {
        reserve_temp_path(&format!("solstone-core-speaker-{name}"))
    }

    fn write_entity(root: &Path, entity_id: &str, value: Value) {
        let path = root.join("entities").join(entity_id).join("entity.json");
        fs::create_dir_all(path.parent().expect("entity path should have parent"))
            .expect("create entity directory");
        fs::write(
            path,
            serde_json::to_string(&value).expect("encode entity json"),
        )
        .expect("write entity");
    }

    #[test]
    fn a_damaged_identity_is_skipped_and_an_unreadable_one_stops_the_build() {
        let root = temp_root("identity-outcomes");
        write_entity(&root, "good", json!({"name":"Good Person","type":"Person"}));
        let damaged = root.join("entities/damaged");
        fs::create_dir_all(&damaged).expect("damaged folder");
        fs::write(damaged.join("entity.json"), "{not json").expect("damaged identity");
        let listed = root.join("entities/listed");
        fs::create_dir_all(&listed).expect("listed folder");
        fs::write(listed.join("entity.json"), "[]").expect("non-object identity");
        let index =
            build_speaker_entity_index(&root, None).expect("damaged identities are skipped");
        assert_eq!(
            index.admissible_speakers,
            BTreeSet::from(["good".to_owned()])
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let unreadable = root.join("entities/unreadable/entity.json");
            fs::create_dir_all(unreadable.parent().expect("parent")).expect("unreadable folder");
            fs::write(&unreadable, "{}").expect("unreadable identity");
            fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000))
                .expect("make unreadable");
            // A process that can still read it (root) has nothing to show here.
            if fs::read(&unreadable).is_err() {
                assert!(build_speaker_entity_index(&root, None).is_err());
            }
            fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600))
                .expect("restore permissions");
        }
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn speaker_entity_snapshot_is_consistent_within_a_scan_and_refreshes_next_scan() {
        let root = temp_root("speaker-snapshot");
        write_entity(&root, "one", json!({"name":"One", "type":"Person"}));
        write_entity(&root, "two", json!({"name":"Two", "type":"Person"}));
        let context = EdgeContext {
            path: "20260808/default/120000_300/talents/speaker_labels.json".into(),
            day: "20260808".into(),
            facet: String::new(),
        };
        let payload = json!({"labels":[{"method":"user_assigned","confidence":"high","speaker":"one"},{"method":"user_assigned","confidence":"high","speaker":"two"}]});
        let extract = |resolver: &mut EdgeResolver| {
            extract_speaker_edges(payload.as_object().unwrap(), &context, resolver).unwrap()
        };
        let mut scan = EdgeResolver::new(&root);
        let first = extract(&mut scan);
        assert_eq!(first.len(), 1);
        write_entity(
            &root,
            "two",
            json!({"name":"Two", "type":"Person", "blocked":true}),
        );
        assert_eq!(
            extract(&mut scan),
            first,
            "one scan must use one speaker-entity view"
        );
        assert!(
            extract(&mut EdgeResolver::new(&root)).is_empty(),
            "a new scan must observe the block"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_speaker_whose_id_is_not_its_folder_gets_its_edges_under_the_folder() {
        let root = temp_root("speaker-folder-keys");
        write_entity(
            &root,
            "a",
            json!({"id":"bee","name":"Bee Person","type":"Person"}),
        );
        write_entity(
            &root,
            "carol",
            json!({"name":"Carol Person","type":"Person"}),
        );
        let composite_id = "20260808/default/120000_300";
        let segment_dir = root.join("chronicle").join(composite_id);
        fs::create_dir_all(&segment_dir).unwrap();
        fs::write(
            segment_dir.join("audio.jsonl"),
            "header\n{\"sentence_id\":1,\"text\":\"I am Bee Person and I saw Carol Person today\"}\n{\"sentence_id\":2,\"text\":\"hello\"}\n",
        )
        .unwrap();
        let payload = json!({"labels":[
            {"method":"user_assigned","confidence":"high","speaker":"bee","sentence_id":1},
            {"method":"user_assigned","confidence":"high","speaker":"carol","sentence_id":2}
        ]});
        let context = EdgeContext {
            path: format!("{composite_id}/talents/speaker_labels.json"),
            day: "20260808".to_owned(),
            facet: String::new(),
        };
        let rows = extract_speaker_edges(
            payload.as_object().unwrap(),
            &context,
            &mut EdgeResolver::new(&root),
        )
        .unwrap();
        let edges = rows
            .iter()
            .map(|row| (row.kind.as_str(), row.src.as_str(), row.dst.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(edges, vec![("spoke-with", "a", "carol")]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn links_take_a_line_from_another_voice_away_from_the_owner_it_was_merged_into() {
        let root = temp_root("speaker-owner-evidence");
        let owner = json!({"id":"me","name":"Owner","type":"Person","is_principal":true});
        write_entity(&root, "owner-folder", owner);
        write_entity(&root, "ada", json!({"name":"Ada","type":"Person"}));
        let context = EdgeContext {
            path: "20260808/default/120000_300/talents/speaker_labels.json".into(),
            day: "20260808".into(),
            facet: String::new(),
        };
        let links = |method: &str| {
            let payload = json!({"labels":[
                {"sentence_id":1,"method":method,"confidence":"high","speaker":"me","attribution_policy":2},
                {"sentence_id":2,"method":"acoustic","confidence":"high","speaker":"ada","attribution_policy":2}
            ]});
            extract_speaker_edges(
                payload.as_object().unwrap(),
                &context,
                &mut EdgeResolver::new(&root),
            )
            .unwrap()
            .into_iter()
            .map(|row| (row.src, row.dst))
            .collect::<Vec<_>>()
        };
        let linked = vec![("ada".to_owned(), "owner-folder".to_owned())];
        assert_eq!(links("user_assigned"), linked);
        // No saved voice here: links don't ask whether it is confirmed.
        assert_eq!(links("owner_centroid"), linked);
        assert!(links("acoustic").is_empty());
        assert!(links("acoustic_cluster").is_empty());
        // With no single owner, they are a person like any other.
        write_entity(
            &root,
            "second",
            json!({"name":"Second","type":"Person","is_principal":true}),
        );
        assert_eq!(links("acoustic"), linked);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn stored_links_depend_on_who_the_owner_is() {
        let root = temp_root("speaker-owner-evidence-key");
        write_entity(&root, "one", json!({"name":"One","type":"Person"}));
        let describe = |owner: Option<&str>| {
            let mut evidence = String::new();
            build_speaker_entity_index(&root, owner.map(str::to_owned))
                .unwrap()
                .describe(&mut evidence);
            evidence
        };
        assert_ne!(describe(None), describe(Some("one")));
        fs::remove_dir_all(root).unwrap();
    }
}
