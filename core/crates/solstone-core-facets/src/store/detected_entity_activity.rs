// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read models derived from day-scoped detected-entity records.

use std::collections::HashMap;
use std::path::Path;

use jiff::Timestamp;
use jiff::civil::Date;
use serde_json::{Map, Value, json};
use solstone_core_entity::hidden_names::{
    HiddenBy, HiddenName, HiddenNames, HideUndecidable, facet_hidden_keys, hidden_name_key,
    read_hidden_names,
};
#[cfg(all(test, not(feature = "full-tests")))]
use solstone_core_entity_matching::EntityNameMatchOutcome;
#[cfg(all(test, feature = "full-tests"))]
use solstone_core_entity_matching::MatchTier;
use solstone_core_entity_matching::{EntityNameCandidate, ExclusionKeys};
#[cfg(all(test, feature = "full-tests"))]
use solstone_core_entity_matching::{EntityNameMatchOutcome, find_matching_entity_detailed};
use solstone_core_journal_io::{DirEntryKind, contained_path, list_dir_entries};

use super::detected_entities::{read_detected_entities, read_detected_entities_strict};
use super::error::{FacetEntityWriteError, FacetStoreError};
use super::facet_entities::list_scoped_facet_entities;
use super::relationship_scans::enrich_relationship_with_journal;

#[cfg(all(test, feature = "full-tests"))]
const FUZZY_THRESHOLD: f64 = 90.0;

/// Whether an attached-entity match is confident enough to drop a detection from
/// the owner's review list.
///
/// **The deciding tier decides, not whether the outcome was single or ambiguous.**
///
/// A high-confidence tier (exact, case-insensitive, email, slug) suppresses, and
/// that holds for an ambiguity too: two attached entities colliding on an exact
/// name means the detected name genuinely *is* attached, the open question is
/// only which one it is. That question belongs to the ambiguity and
/// merge-candidate surfaces, not to a list whose contract is "names no attached
/// entity covers."
///
/// A heuristic tier (first-word, token-subset, prefix, fuzzy) does **not**
/// suppress, and this is the correction: those tiers are a *guess*, and hiding a
/// row on a guess removes it from the one surface where the owner could notice
/// the mistake. Suppression is invisible by construction — unlike a false merge,
/// it leaves no wrong record to find. Measured at 9.5% of distinct detection
/// names in a 30-day window before this changed.
#[cfg(all(test, not(feature = "full-tests")))]
fn suppresses_detection(outcome: &EntityNameMatchOutcome) -> bool {
    match outcome {
        EntityNameMatchOutcome::Matched { tier, .. }
        | EntityNameMatchOutcome::Ambiguous { tier, .. } => tier.is_high_confidence(),
        EntityNameMatchOutcome::NoMatch => false,
    }
}

/// A facet's recent detections, as the Entities page lists them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DetectedRecent {
    /// Names no attached or hidden entity covers and the owner hasn't hidden,
    /// one row per type and name, newest first.
    pub detected: Vec<Value>,
    /// Every name the owner hid in the facet, in the order they were hidden,
    /// with its type, count and last day from the recent rows (null when it
    /// wasn't detected recently). Names a hidden entity keeps hidden are not
    /// here: they are reached through the entity.
    pub hidden: Vec<Value>,
}

/// Load recent detections: names attached and hidden entities cover leave
/// the list, and the owner's hidden names come back separately. When what
/// the facet hides can't be read, nothing is listed and the error says so.
pub fn load_detected_entities_recent(
    journal_root: &Path,
    facet_dir: &str,
    days: i64,
) -> Result<DetectedRecent, FacetEntityWriteError> {
    load_detected_entities_recent_at(journal_root, facet_dir, days, Timestamp::now())
}

/// [`load_detected_entities_recent`] relative to an explicit instant.
pub fn load_detected_entities_recent_at(
    journal_root: &Path,
    facet_dir: &str,
    days: i64,
    now: Timestamp,
) -> Result<DetectedRecent, FacetEntityWriteError> {
    let hidden_names = match read_hidden_names(journal_root, facet_dir) {
        HiddenNames::Damaged { path, detail } => {
            return Err(HideUndecidable::HiddenNames { path, detail }.into());
        }
        HiddenNames::Absent => Vec::new(),
        HiddenNames::Present(names) => names,
    };
    let hides = facet_hidden_keys(journal_root, facet_dir)?;
    let keys = ExclusionKeys::from_candidates(&exclusion_candidates(journal_root, facet_dir)?);
    let today = now
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
        .date();
    let cutoff = cutoff_day(today, days);
    let mut verdicts: HashMap<String, Verdict> = HashMap::new();
    let mut detected: Vec<Value> = Vec::new();
    let mut detected_indices: HashMap<(String, String), usize> = HashMap::new();
    let hidden_keys: Vec<String> = hidden_names.iter().map(HiddenName::key).collect();
    let mut hidden_seen: Vec<Option<(String, u64, String)>> = vec![None; hidden_names.len()];

    for day in detected_days(journal_root, facet_dir)?.into_iter().rev() {
        if day < cutoff {
            continue;
        }
        for entity in read_detected_entities(journal_root, facet_dir, &day)? {
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let entity_type = entity
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let verdict = *verdicts.entry(name.clone()).or_insert_with(|| {
                if keys.contains(&name) {
                    return Verdict::Covered;
                }
                match hides.hidden_by(&name) {
                    Some(HiddenBy::Owner) => Verdict::OwnerHidden,
                    Some(HiddenBy::Entity(_)) => Verdict::Covered,
                    None => Verdict::Shown,
                }
            });
            match verdict {
                Verdict::Covered => continue,
                Verdict::OwnerHidden => {
                    let key = hidden_name_key(&name);
                    if let Some(index) = hidden_keys.iter().position(|hidden| *hidden == key) {
                        let seen = hidden_seen[index]
                            .get_or_insert_with(|| (entity_type.to_owned(), 0, day.clone()));
                        seen.1 += 1;
                    }
                    continue;
                }
                Verdict::Shown => {}
            }
            if let Some(&index) = detected_indices.get(&(entity_type.to_owned(), name.clone())) {
                let existing = &mut detected[index];
                let count = existing
                    .get("count")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                existing["count"] = Value::from(count + 1);
                continue;
            }
            detected_indices.insert((entity_type.to_owned(), name.clone()), detected.len());
            detected.push(Value::Object(Map::from_iter([
                ("type".to_owned(), Value::String(entity_type.to_owned())),
                ("name".to_owned(), Value::String(name)),
                (
                    "description".to_owned(),
                    entity
                        .get("description")
                        .cloned()
                        .unwrap_or_else(|| Value::String(String::new())),
                ),
                ("count".to_owned(), Value::from(1)),
                ("last_seen".to_owned(), Value::String(day.clone())),
            ])));
        }
    }
    let hidden = hidden_names
        .into_iter()
        .zip(hidden_seen)
        .map(|(entry, seen)| {
            let (entity_type, count, last_seen) = match seen {
                Some((entity_type, count, day)) => (
                    Value::String(entity_type),
                    Value::from(count),
                    Value::String(day),
                ),
                None => (Value::Null, Value::Null, Value::Null),
            };
            json!({
                "name": entry.name,
                "type": entity_type,
                "count": count,
                "last_seen": last_seen,
                "hidden_at": entry.hidden_at,
            })
        })
        .collect();
    Ok(DetectedRecent { detected, hidden })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    /// An attached entity, or a hidden one, covers the name.
    Covered,
    /// The owner hid the name.
    OwnerHidden,
    Shown,
}

/// Return every detected name at or after `since`, preserving duplicate rows.
pub fn iter_detected_entity_names_since(
    journal_root: &Path,
    since: &str,
) -> Result<Vec<(String, String, String)>, FacetEntityWriteError> {
    iter_detected_entity_names_since_with_reader(journal_root, since, None, read_detected_entities)
}

/// Read one detected-day file strictly, returning names in source-row order.
pub fn read_detected_entity_names_strict(
    journal_root: &Path,
    facet_dir: &str,
    day: &str,
) -> Result<Vec<String>, FacetEntityWriteError> {
    read_detected_entities_strict(journal_root, facet_dir, day).map(|entities| {
        entities
            .into_iter()
            .map(|entity| {
                entity
                    .get("name")
                    .and_then(Value::as_str)
                    .expect("strict detected reader requires a name")
                    .trim()
                    .to_owned()
            })
            .collect()
    })
}

/// Return every strictly-valid detected name at or after `since`, optionally within one facet.
pub fn iter_detected_entity_names_since_strict(
    journal_root: &Path,
    since: &str,
    facet: Option<&str>,
) -> Result<Vec<(String, String, String)>, FacetEntityWriteError> {
    iter_detected_entity_names_since_with_reader(
        journal_root,
        since,
        facet,
        read_detected_entities_strict,
    )
}

fn iter_detected_entity_names_since_with_reader(
    journal_root: &Path,
    since: &str,
    requested_facet: Option<&str>,
    reader: fn(&Path, &str, &str) -> Result<Vec<Value>, FacetEntityWriteError>,
) -> Result<Vec<(String, String, String)>, FacetEntityWriteError> {
    let mut files = Vec::new();
    let facet_dirs = if let Some(facet) = requested_facet {
        vec![facet.to_owned()]
    } else {
        let facets = contained_path(journal_root, "facets")
            .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
        list_dir_entries(&facets)
            .map_err(FacetStoreError::from)?
            .into_iter()
            .filter(|facet| facet.kind == DirEntryKind::Directory)
            .map(|facet| facet.name.to_string_lossy().into_owned())
            .collect()
    };
    for facet_dir in facet_dirs {
        for day in detected_days(journal_root, &facet_dir)? {
            if day.as_str() >= since {
                files.push((facet_dir.clone(), day));
            }
        }
    }
    files.sort();

    let mut names = Vec::new();
    for (facet, day) in files {
        for entity in reader(journal_root, &facet, &day)? {
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim();
            if !name.is_empty() {
                names.push((name.to_owned(), facet.clone(), day.clone()));
            }
        }
    }
    Ok(names)
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn exclusion_tier(
    journal_root: &Path,
    facet_dir: &str,
    detected_name: &str,
) -> Result<Option<MatchTier>, FacetEntityWriteError> {
    Ok(
        match find_matching_entity_detailed(
            detected_name,
            &exclusion_candidates(journal_root, facet_dir)?,
            FUZZY_THRESHOLD,
        ) {
            EntityNameMatchOutcome::Matched { tier, .. }
            | EntityNameMatchOutcome::Ambiguous { tier, .. } => Some(tier),
            EntityNameMatchOutcome::NoMatch => None,
        },
    )
}

pub(crate) fn cutoff_day(local_today: Date, days: i64) -> String {
    solstone_core_time::day_key(
        local_today
            .checked_sub(jiff::Span::new().days(days))
            .expect("cutoff day is a real date"),
    )
}

fn exclusion_candidates(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Vec<EntityNameCandidate>, FacetEntityWriteError> {
    let mut candidates = Vec::new();
    // Every attached link covers its entity's names, a hidden one included: a
    // hidden entity is reached through the entity, never as a detection.
    // Hidden entities' detached links are covered by `facet_hidden_keys`.
    for entity in list_scoped_facet_entities(journal_root, facet_dir, false, true)? {
        let enriched =
            enrich_relationship_with_journal(&entity.relationship, Some(&entity.identity));
        let Some(name) = enriched
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
        else {
            continue;
        };
        candidates.push(EntityNameCandidate {
            id: enriched
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or(Some(entity.entity_id)),
            name: name.to_owned(),
            aka: string_values(enriched.get("aka")),
            emails: string_values(enriched.get("emails")),
        });
    }
    Ok(candidates)
}

pub(crate) fn detected_days(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Vec<String>, FacetEntityWriteError> {
    let directory = contained_path(journal_root, &format!("facets/{facet_dir}/entities"))
        .map_err(|error| FacetEntityWriteError::FacetStore(error.into()))?;
    let mut days: Vec<_> = list_dir_entries(&directory)
        .map_err(FacetStoreError::from)?
        .into_iter()
        .filter(|entry| entry.kind == DirEntryKind::File)
        .filter_map(|entry| {
            let stem = entry.path.file_stem()?.to_str()?;
            (entry
                .path
                .extension()
                .and_then(|extension| extension.to_str())
                == Some("jsonl")
                && stem.len() == 8
                && stem.chars().all(|character| character.is_ascii_digit()))
            .then(|| stem.to_owned())
        })
        .collect();
    days.sort();
    Ok(days)
}

/// Reference to an entity link in a facet for detected activity lookup.
pub struct DetectedLinkRef<'a> {
    pub relationship_dir: &'a str,
    pub entity_dir: &'a str,
    pub entity_id: &'a str,
    /// Best YYYYMMDD already known from last_seen and source_day.
    /// Caller has already dropped days later than today.
    pub established_day: Option<&'a str>,
}

/// Look up detected activity days for entity links in one facet.
pub fn load_detected_link_days(
    journal_root: &Path,
    facet_dir: &str,
    links: &[DetectedLinkRef<'_>],
    today: &str,
) -> Result<HashMap<String, String>, FacetEntityWriteError> {
    if links.is_empty() {
        return Ok(HashMap::new());
    }

    let days = detected_days(journal_root, facet_dir)?;
    if days.is_empty() {
        return Ok(HashMap::new());
    }

    // Any of the three names can refer to more than one relationship.
    // Visit each name's matches only on its newest day.
    let mut by_id: HashMap<&str, Vec<&str>> = HashMap::new();
    for link in links {
        for key in [link.relationship_dir, link.entity_dir, link.entity_id] {
            by_id.entry(key).or_default().push(link.relationship_dir);
        }
    }
    let mut detected: HashMap<String, String> = HashMap::new();
    let mut pending = links;
    for stem in days.iter().rev() {
        if stem.as_str() > today {
            continue;
        }

        // A link settled for this day is settled for every older day too.
        // This only stops the scan. A file opened for another link still
        // contributes matches for links with an established day.
        while let Some((link, rest)) = pending.split_first()
            && (detected.contains_key(link.relationship_dir)
                || link.established_day.is_some_and(|est| est >= stem.as_str()))
        {
            pending = rest;
        }
        if pending.is_empty() {
            break;
        }

        let rows = match read_detected_entities(journal_root, facet_dir, stem) {
            Ok(rows) => rows,
            Err(error) => {
                log::warn!(
                    "skipped unreadable detected-entity day file facet={facet_dir} day={stem}: {error}"
                );
                continue;
            }
        };

        for row in &rows {
            let Some(id) = row.get("id").and_then(Value::as_str) else {
                continue;
            };
            if let Some(folders) = by_id.remove(id) {
                for folder in folders {
                    detected
                        .entry(folder.to_owned())
                        .or_insert_with(|| stem.clone());
                }
            }
        }
    }

    Ok(detected)
}

fn string_values(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

// Classified ROUTINE, not full: `not(feature = "full-tests")` is the sanctioned
// form in this crate for a test that must run on every `make ci` (the
// CI topology check forbids an unclassified `#[cfg(test)]` here, and
// `unit_tests.rs` is the existing precedent). These are pure-logic assertions
// with no filesystem, so they belong on the routine leg: the behaviour they pin
// is what an owner sees, and it should not wait for `ci-full` to be checked.
#[cfg(all(test, not(feature = "full-tests")))]
mod suppression_tests {
    use super::{ExclusionKeys, suppresses_detection};
    use solstone_core_entity_matching::{
        EntityNameCandidate, EntityNameMatchOutcome, MatchTier, find_matching_entity_detailed,
    };

    #[test]
    fn indexed_exclusion_agrees_with_matcher_tiers() {
        let candidates = vec![
            EntityNameCandidate {
                id: Some("sunstone-app".into()),
                name: "Sunstone App".into(),
                aka: vec!["Sunstone".into()],
                emails: vec!["Team@Solpbc.Org".into()],
            },
            EntityNameCandidate {
                id: None,
                name: "Solstone".into(),
                aka: vec!["Sunstone".into()],
                emails: vec![],
            },
        ];
        let keys = ExclusionKeys::from_candidates(&candidates);
        for name in [
            "Sunstone App",
            "sunstone app",
            "Sunstone",
            "sunstone-app",
            "Team@Solpbc.Org",
            "team@solpbc.org",
            "Solstone",
            "solstone",
            "Sunston",
            "Unrelated Person",
            "",
        ] {
            let expected =
                suppresses_detection(&find_matching_entity_detailed(name, &candidates, 90.0));
            assert_eq!(keys.contains(name), expected, "{name}");
        }
    }

    fn matched(tier: MatchTier) -> EntityNameMatchOutcome {
        EntityNameMatchOutcome::Matched {
            candidate_index: 0,
            tier,
        }
    }

    fn ambiguous(tier: MatchTier) -> EntityNameMatchOutcome {
        EntityNameMatchOutcome::Ambiguous {
            tier,
            candidate_indices: vec![0, 1],
        }
    }

    #[test]
    fn only_a_high_confidence_match_suppresses_a_detection() {
        for tier in [
            MatchTier::Exact,
            MatchTier::CaseInsensitive,
            MatchTier::Email,
            MatchTier::Slug,
        ] {
            assert!(
                suppresses_detection(&matched(tier)),
                "{tier:?} is high confidence and should suppress"
            );
        }

        for tier in [
            MatchTier::FirstWord,
            MatchTier::TokenSubset,
            MatchTier::Prefix,
            MatchTier::Fuzzy,
        ] {
            assert!(
                !suppresses_detection(&matched(tier)),
                "{tier:?} is a heuristic guess and must not hide the detection"
            );
        }
    }

    #[test]
    fn ambiguity_follows_its_deciding_tier_too() {
        // A high-confidence ambiguity means the name genuinely IS attached and
        // only "which one" is open -- that belongs to the ambiguity and
        // merge-candidate surfaces, so the row still suppresses here.
        for tier in [
            MatchTier::Exact,
            MatchTier::CaseInsensitive,
            MatchTier::Email,
            MatchTier::Slug,
        ] {
            assert!(
                suppresses_detection(&ambiguous(tier)),
                "an exact-key collision at {tier:?} is still an attached name"
            );
        }

        // A heuristic ambiguity is a guess that could not even pick a winner.
        for tier in [
            MatchTier::FirstWord,
            MatchTier::TokenSubset,
            MatchTier::Prefix,
            MatchTier::Fuzzy,
        ] {
            assert!(
                !suppresses_detection(&ambiguous(tier)),
                "a heuristic ambiguity at {tier:?} must reach the owner"
            );
        }
    }

    #[test]
    fn no_match_does_not_suppress() {
        assert!(!suppresses_detection(&EntityNameMatchOutcome::NoMatch));
    }

    #[test]
    fn detections_reach_all_matching_links_until_the_whole_facet_is_resolved() {
        use super::{DetectedLinkRef, load_detected_link_days};

        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("facets/team/entities");
        std::fs::create_dir_all(&dir).unwrap();
        let row = r#"{"id":"shared","type":"Person"}"#;
        for day in ["20260101", "20260102", "20260103"] {
            std::fs::write(dir.join(format!("{day}.jsonl")), row).unwrap();
        }
        let links = [
            DetectedLinkRef {
                relationship_dir: "shared",
                entity_dir: "a",
                entity_id: "a",
                established_day: Some("20260102"),
            },
            DetectedLinkRef {
                relationship_dir: "second",
                entity_dir: "shared",
                entity_id: "b",
                established_day: None,
            },
            DetectedLinkRef {
                relationship_dir: "third",
                entity_dir: "c",
                entity_id: "shared",
                established_day: None,
            },
            DetectedLinkRef {
                relationship_dir: "unseen",
                entity_dir: "unseen",
                entity_id: "unseen",
                established_day: None,
            },
        ];
        let read =
            |n| load_detected_link_days(tmp.path(), "team", &links[..n], "20260102").unwrap();
        assert!(read(1).is_empty());
        for day in ["20260102", "20260101"] {
            let days = read(4);
            assert_eq!(days.len(), 3);
            for key in ["shared", "second", "third"] {
                assert_eq!(days[key], day);
            }
            std::fs::remove_file(dir.join(format!("{day}.jsonl"))).unwrap();
        }
        assert!(read(4).is_empty());
    }

    #[test]
    fn load_detected_link_days_warns_once_for_an_unreadable_file() {
        use std::sync::Mutex;
        use std::sync::Once;

        static WARN_MESSAGES: Mutex<Vec<String>> = Mutex::new(Vec::new());
        static INIT: Once = Once::new();

        struct TestLogger;
        impl log::Log for TestLogger {
            fn enabled(&self, metadata: &log::Metadata) -> bool {
                metadata.level() <= log::Level::Warn
            }
            fn log(&self, record: &log::Record) {
                if record.level() == log::Level::Warn
                    && let Ok(mut msgs) = WARN_MESSAGES.lock()
                {
                    msgs.push(record.args().to_string());
                }
            }
            fn flush(&self) {}
        }

        INIT.call_once(|| {
            let _ = log::set_logger(&TestLogger);
            log::set_max_level(log::LevelFilter::Warn);
        });

        let temporary = tempfile::TempDir::new().unwrap();
        let root = temporary.path();
        let facet = "work";
        let entities_dir = root.join(format!("facets/{facet}/entities"));
        std::fs::create_dir_all(&entities_dir).unwrap();

        let bad_day = "20260920";
        let good_day = "20260910";
        let today = "20260930";

        std::fs::write(entities_dir.join(format!("{bad_day}.jsonl")), [0xff, 0xfe]).unwrap();
        std::fs::write(
            entities_dir.join(format!("{good_day}.jsonl")),
            b"{\"id\":\"ida\",\"name\":\"Ida\",\"type\":\"Person\"}\n",
        )
        .unwrap();

        let links = [super::DetectedLinkRef {
            relationship_dir: "ida",
            entity_dir: "ida",
            entity_id: "ida",
            established_day: None,
        }];

        if let Ok(mut msgs) = WARN_MESSAGES.lock() {
            msgs.clear();
        }

        let result = super::load_detected_link_days(root, facet, &links, today).unwrap();
        assert_eq!(result.get("ida").map(String::as_str), Some(good_day));

        let msgs = WARN_MESSAGES.lock().unwrap();
        let matching_warns = msgs
            .iter()
            .filter(|msg| msg.contains(facet) && msg.contains(bad_day))
            .count();
        assert_eq!(matching_warns, 1);
    }
}
