// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Issuer for transcript segment links attached to search and fetch responses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use serde_json::{Map, Value, json};
use solstone_core_format::content::{ContentResolution, Family, classify};
use solstone_core_indexer_store::classification::FacetDeclarationSet;
use solstone_core_journal_io::is_day_key;
use solstone_core_journal_io::paths::{PathOrDay, Segment, read_day_segments};
use solstone_core_transcripts::segment_clock;

use crate::dispatch::{DispatchPrincipal, differing_capture_zone, source_label, source_labels};
use crate::permissions::ConnectionReadSnapshot;
use crate::possible_names::ConnectionPossibleNames;
use crate::references::SegmentReference;

pub(crate) trait TranscriptPageCheck {
    fn check_first_page(
        &mut self,
        journal_root: &Path,
        segment: &Segment,
    ) -> Result<Option<u64>, ()>;
}

/// Live first-page checks for one response. Who spoke is resolved once, on the
/// first check, so every link in the response
/// binds the same rendering. Possible names are the ones this connection's
/// `get_transcript` shows, so a link binds the version that read will see.
pub(crate) struct LiveTranscriptPages {
    speakers: Option<Option<solstone_core_transcripts::AgentSpeakers>>,
    categories: BTreeSet<solstone_core_indexer_query::AdmittedCategory>,
    places_precision: Option<solstone_core_format::content::kinds::PlacesPrecision>,
    possible_names: Arc<ConnectionPossibleNames>,
    /// What the owner hid of their body data, read once a body window asks.
    hides: Option<crate::body_source::BodyHides>,
}

impl LiveTranscriptPages {
    pub(crate) fn new(
        possible_names: Arc<ConnectionPossibleNames>,
        snapshot: &ConnectionReadSnapshot,
    ) -> Self {
        Self {
            speakers: None,
            categories: snapshot.categories.clone(),
            places_precision: snapshot.places_precision(),
            possible_names,
            hides: None,
        }
    }

    /// Checks that render who spoke exactly as the caller's own read did.
    pub(crate) fn with_speakers(
        speakers: Option<solstone_core_transcripts::AgentSpeakers>,
        possible_names: Arc<ConnectionPossibleNames>,
        snapshot: &ConnectionReadSnapshot,
    ) -> Self {
        Self {
            speakers: Some(speakers),
            categories: snapshot.categories.clone(),
            places_precision: snapshot.places_precision(),
            possible_names,
            hides: None,
        }
    }

    /// Resolve the journal's agent speakers once per response and reuse them
    /// across segment link checks and indexed speech line display.
    pub(crate) fn speakers(
        &mut self,
        journal_root: &Path,
    ) -> Option<&solstone_core_transcripts::AgentSpeakers> {
        self.speakers
            .get_or_insert_with(|| solstone_core_talent_runtime::agent_speakers(journal_root))
            .as_ref()
    }
}

impl TranscriptPageCheck for LiveTranscriptPages {
    fn check_first_page(
        &mut self,
        journal_root: &Path,
        segment: &Segment,
    ) -> Result<Option<u64>, ()> {
        // The read numbers voices across segments whether or not this one has
        // labels, so the link resolves who spoke the same way on every segment.
        let speakers = self
            .speakers
            .get_or_insert_with(|| solstone_core_talent_runtime::agent_speakers(journal_root))
            .as_ref();
        let possible_names = self.possible_names.labels(segment.path());
        // A link reads as `get_transcript` will: a body window the owner hid
        // gets none, and one holding a hidden night's rows leaves them out.
        let left_out = if solstone_core_segment::is_body_only_segment(segment) {
            let (Ok(identity), Some(day)) = (
                segment.record_identity(),
                segment
                    .path()
                    .parent()
                    .and_then(Path::parent)
                    .and_then(Path::file_name)
                    .and_then(|day| day.to_str()),
            ) else {
                return Ok(None);
            };
            let include_womens_health = self
                .categories
                .contains(&solstone_core_indexer_query::AdmittedCategory::WomensHealth);
            let hides = self
                .hides
                .get_or_insert_with(|| crate::body_source::BodyHides::read(journal_root));
            match hides.shown(
                journal_root,
                day,
                identity.stream,
                segment,
                include_womens_health,
            ) {
                Some(left_out) => left_out,
                None => return Ok(None),
            }
        } else {
            BTreeSet::new()
        };
        match crate::body_source::read_body_aware_page(
            segment,
            None,
            speakers,
            possible_names.as_ref(),
            &left_out,
            &self.categories,
            self.places_precision,
        ) {
            Ok(page) if !page.entries.is_empty() => Ok(Some(page.version.fingerprint())),
            Ok(_)
            | Err(solstone_core_transcripts::SegmentTranscriptReadError::NoPermittedFiles) => {
                Ok(None)
            }
            Err(_) => Err(()),
        }
    }
}

pub(crate) struct LinkSubject<'a> {
    pub path: &'a str,
    /// Chunk index the caller admitted. Links use `activity_record`, not this index.
    #[allow(dead_code)]
    pub idx: i64,
    /// Indexed prose the caller served. Links do not compare it to a fresh render.
    #[allow(dead_code)]
    pub text: &'a str,
    pub segments: Vec<Value>,
    pub more_segments: bool,
    /// Record taken from the activity file after its digest matched the index.
    /// Activity paths without it yield no links. Other paths ignore it.
    pub activity_record: Option<&'a Map<String, Value>>,
}

/// Reusable per-response state for [`issue_segment_links_with_context`].
///
/// Kept separate from `owner_links` ([`crate::journal_links::Recordings`]) so
/// callers that attach entry links after a segment link pass can keep sharing
/// `owner_links` even when [`SegmentLinkContext::new`] returns `None`.
pub(crate) struct SegmentLinkContext {
    transcript_boundary: solstone_core_indexer_query::ConnectionBoundary,
    declarations: FacetDeclarationSet,
    owner_zone: jiff::tz::TimeZone,
    sources: Option<BTreeMap<String, String>>,
    hides: Option<crate::body_source::BodyHides>,
    day_cache: BTreeMap<String, Vec<Segment>>,
}

impl SegmentLinkContext {
    pub(crate) fn new(journal_root: &Path, snapshot: &ConnectionReadSnapshot) -> Option<Self> {
        let transcript_boundary = crate::dispatch::segment_boundary(snapshot, None)?;
        let declarations = FacetDeclarationSet::from_journal(journal_root).ok()?;
        let owner_zone = solstone_core_journal_config::owner_zone(journal_root);
        Some(Self {
            transcript_boundary,
            declarations,
            owner_zone,
            sources: None,
            hides: None,
            day_cache: BTreeMap::new(),
        })
    }

    pub(crate) fn declarations(&self) -> &FacetDeclarationSet {
        &self.declarations
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn issue_segment_links(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    subjects: &mut [LinkSubject<'_>],
    per_result: usize,
    response_budget: usize,
    response_checks: &mut usize,
    checker: &mut dyn TranscriptPageCheck,
) {
    let Some(mut context) = SegmentLinkContext::new(journal_root, snapshot) else {
        return;
    };
    let mut owner_links = crate::journal_links::Recordings::default();
    issue_segment_links_with_context(
        journal_root,
        principal,
        snapshot,
        subjects,
        per_result,
        response_budget,
        response_checks,
        checker,
        &mut context,
        &mut owner_links,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn issue_segment_links_with_context(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    subjects: &mut [LinkSubject<'_>],
    per_result: usize,
    response_budget: usize,
    response_checks: &mut usize,
    checker: &mut dyn TranscriptPageCheck,
    context: &mut SegmentLinkContext,
    owner_links: &mut crate::journal_links::Recordings,
) {
    let transcript_boundary = &context.transcript_boundary;
    let declarations = &context.declarations;
    let owner_zone = &context.owner_zone;
    let sources = &mut context.sources;
    let hides = &mut context.hides;
    let day_cache = &mut context.day_cache;

    for subject in subjects.iter_mut() {
        let candidates = resolve_candidates(journal_root, subject, day_cache);
        let mut subject_checks = 0;
        for (day, candidate) in candidates {
            let Ok(identity) = candidate.record_identity() else {
                continue;
            };
            let Some(clock) = segment_clock(identity.name) else {
                continue;
            };
            // Scope comes first: a segment this connection may not read leaves
            // no trace, not even in `more_segments`. The test is the one a
            // read of the linked segment makes again.
            if crate::may_see::segment_shown_within(
                journal_root,
                transcript_boundary,
                declarations,
                hides.get_or_insert_with(|| crate::body_source::BodyHides::read(journal_root)),
                &day,
                identity.stream,
                identity.name,
                &candidate,
            )
            .is_none()
            {
                continue;
            }
            if !crate::source_release::check_segment_transcript_release(
                journal_root,
                &day,
                identity.stream,
                identity.name,
            ) {
                continue;
            }
            if subject_checks == per_result || *response_checks == response_budget {
                subject.more_segments = true;
                break;
            }
            subject_checks += 1;
            *response_checks += 1;
            if let Ok(Some(version)) = checker.check_first_page(journal_root, &candidate) {
                if !crate::source_release::check_segment_transcript_release(
                    journal_root,
                    &day,
                    identity.stream,
                    identity.name,
                ) {
                    continue;
                }
                let target = SegmentReference {
                    day: day.clone(),
                    stream: identity.stream.to_string(),
                    segment: identity.name.to_string(),
                    version,
                    source_index: None,
                    byte_offset: None,
                    statement_ordinal: None,
                    message: None,
                };
                if let Ok(token) =
                    crate::dispatch::segment_reference(journal_root, principal, snapshot, target)
                {
                    let mut link_val = json!({
                        "time": clock.label,
                        "source": source_label(
                            sources.get_or_insert_with(|| source_labels(journal_root)),
                            identity.stream,
                        ),
                        "reference": token,
                    });
                    if solstone_core_transcripts::transaction_time_unknown(&candidate) {
                        link_val["time"] = json!("");
                        link_val["untimed"] = json!(true);
                    }
                    owner_links.attach(
                        journal_root,
                        &mut link_val,
                        &day,
                        identity.stream,
                        identity.name,
                    );
                    if let Some(zone) = differing_capture_zone(
                        journal_root,
                        owner_zone,
                        &day,
                        identity.name,
                        &candidate,
                    ) {
                        link_val["capture_zone"] = zone;
                    }
                    subject.segments.push(link_val);
                }
            }
        }
    }
}

/// Segments named by an activity record, under the same stream rules as
/// [`resolve_candidates`]. A missing stream stays missing: it is not rewritten
/// to the named stream `default`, and direct segments keep the `_default` identity.
pub(crate) fn activity_segment_candidates(
    journal_root: &Path,
    activity_path: &str,
    record: &Map<String, Value>,
) -> Vec<Segment> {
    let mut day_cache = BTreeMap::new();
    activity_segment_candidates_cached(journal_root, activity_path, record, &mut day_cache)
}

/// Like [`activity_segment_candidates`], reusing `day_cache` across rows so
/// each day directory is scanned at most once per request.
pub(crate) fn activity_segment_candidates_cached(
    journal_root: &Path,
    activity_path: &str,
    record: &Map<String, Value>,
    day_cache: &mut BTreeMap<String, Vec<Segment>>,
) -> Vec<Segment> {
    let subject = LinkSubject {
        path: activity_path,
        idx: 0,
        text: "",
        segments: Vec::new(),
        more_segments: false,
        activity_record: Some(record),
    };
    resolve_candidates(journal_root, &subject, day_cache)
        .into_iter()
        .map(|(_, segment)| segment)
        .collect()
}

fn resolve_candidates(
    journal_root: &Path,
    subject: &LinkSubject<'_>,
    day_cache: &mut BTreeMap<String, Vec<Segment>>,
) -> Vec<(String, Segment)> {
    let rel_path = subject
        .path
        .strip_prefix("chronicle/")
        .unwrap_or(subject.path);
    let parts: Vec<&str> = rel_path.split('/').collect();

    // 1. Segment file: day-rooted path with at least 3 components whose third contains segment_key
    if parts.len() >= 3 && is_day_key(parts[0]) {
        if let Some(filename) = parts.last() {
            if solstone_core_format::content::markdown_transcript_name(filename)
                || *filename == "workout.json"
            {
                return Vec::new();
            }
            if classify(subject.path) == ContentResolution::Indexed(Family::AgentMemory) {
                return Vec::new();
            }
            if subject.path.contains("agent-memory-") && *filename == "note.txt" {
                return Vec::new();
            }
        }
        if solstone_core_format::segment::segment_key(parts[2]).is_some() {
            let day = parts[0];
            let stream = parts[1];
            let seg_name = parts[2];
            if let Some(day_segments) = day_cache.get(day) {
                let found = day_segments.iter().find(|s| {
                    s.record_identity()
                        .map(|id| id.stream == stream && id.name == seg_name)
                        .unwrap_or(false)
                });
                if let Some(segment) = found {
                    return vec![(day.to_string(), segment.clone())];
                }
                return Vec::new();
            }
            let default_stream = solstone_core_journal_io::paths::DEFAULT_STREAM;
            if stream == "health"
                || (stream != default_stream
                    && solstone_core_format::segment::segment_key(stream).is_some())
            {
                return Vec::new();
            }
            let Ok(Some(segment)) = Segment::resolve_exact(journal_root, day, stream, seg_name)
            else {
                return Vec::new();
            };
            if solstone_core_segment::is_calendar_segment(journal_root, &segment)
                || solstone_core_segment::owner_deletion_state(segment.path()).ok()
                    != Some(solstone_core_segment::OwnerDeletionState::Live)
            {
                return Vec::new();
            }
            return vec![(day.to_string(), segment)];
        }
    }

    // 2. Activity file: exactly facets/<facet>/activities/<YYYYMMDD>.jsonl (4 components)
    if parts.len() == 4 && parts[0] == "facets" && parts[2] == "activities" {
        let Some(day) = parts[3].strip_suffix(".jsonl") else {
            return Vec::new();
        };
        if !is_day_key(day) {
            return Vec::new();
        }
        let Some(record) = subject.activity_record else {
            return Vec::new();
        };

        let Some(Value::Array(seg_values)) = record.get("segments") else {
            return Vec::new();
        };
        let keys: Vec<&str> = seg_values.iter().filter_map(Value::as_str).collect();
        if keys.is_empty() {
            return Vec::new();
        }

        let day_segments = get_day_segments(journal_root, day, day_cache);
        let stream_opt = record
            .get("stream")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty());

        let mut candidates: Vec<(String, Segment)> = Vec::new();
        for key in keys {
            if let Some(stream_name) = stream_opt {
                for seg in day_segments {
                    if seg.stream().matches(stream_name) && seg.key() == key {
                        candidates.push((day.to_string(), seg.clone()));
                    }
                }
            } else {
                // With no stream, a body window sharing the key isn't the
                // activity's segment.
                let named_matches: Vec<&Segment> = day_segments
                    .iter()
                    .filter(|s| {
                        s.stream().directory().is_some()
                            && s.name().to_str() == Some(key)
                            && !solstone_core_segment::is_body_only_segment(s)
                    })
                    .collect();
                if !named_matches.is_empty() {
                    for seg in named_matches {
                        candidates.push((day.to_string(), seg.clone()));
                    }
                } else if let Some(flat_seg) = day_segments
                    .iter()
                    .find(|s| s.stream().is_direct() && s.name().to_str() == Some(key))
                {
                    candidates.push((day.to_string(), flat_seg.clone()));
                }
            }
        }

        // Sort candidates by start seconds, record_identity stream (_default for flat), then directory name
        candidates.sort_by(|(_, a), (_, b)| {
            let clock_a = segment_clock(a.name().to_str().unwrap_or(""));
            let clock_b = segment_clock(b.name().to_str().unwrap_or(""));
            let start_a = clock_a.as_ref().map(|c| c.start_seconds).unwrap_or(0);
            let start_b = clock_b.as_ref().map(|c| c.start_seconds).unwrap_or(0);

            let id_a = a.record_identity().ok();
            let id_b = b.record_identity().ok();
            let stream_a = id_a.as_ref().map(|id| id.stream).unwrap_or("");
            let stream_b = id_b.as_ref().map(|id| id.stream).unwrap_or("");
            let name_a = a.name().to_str().unwrap_or("");
            let name_b = b.name().to_str().unwrap_or("");

            start_a
                .cmp(&start_b)
                .then_with(|| stream_a.cmp(stream_b))
                .then_with(|| name_a.cmp(name_b))
        });

        // Drop a later duplicate of the same stream and directory name
        let mut seen = BTreeSet::new();
        candidates.retain(|(_, seg)| {
            if let Ok(id) = seg.record_identity() {
                seen.insert((id.stream.to_string(), id.name.to_string()))
            } else {
                false
            }
        });

        return candidates;
    }

    Vec::new()
}

fn get_day_segments<'a>(
    journal_root: &Path,
    day: &str,
    cache: &'a mut BTreeMap<String, Vec<Segment>>,
) -> &'a [Segment] {
    cache
        .entry(day.to_string())
        .or_insert_with(|| {
            // A calendar segment holds no transcript, so it is never linked.
            // One in a folder that can't be read only goes without its link.
            read_day_segments(journal_root, PathOrDay::Day(day), |_| true)
                .unwrap_or_default()
                .segments
                .into_iter()
                .filter(|segment| {
                    !solstone_core_segment::is_calendar_segment(journal_root, segment)
                })
                .collect()
        })
        .as_slice()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use solstone_core_indexer_query::ConnectionScope;
    use solstone_core_npy::write_npy;
    use solstone_core_transcripts::{AgentSpeakers, VoiceNames};
    use zip::{CompressionMethod, ZipWriter};

    use super::*;
    use crate::permissions::ConnectionReadSnapshot;

    const DAY: &str = "20261030";
    const STREAM: &str = "device";

    /// One segment's transcript and embeddings, one line per `(speaker, axis)`.
    fn segment(root: &Path, key: &str, lines: &[(i64, usize)]) {
        let dir = root.join("chronicle").join(DAY).join(STREAM).join(key);
        fs::create_dir_all(&dir).unwrap();
        let mut jsonl = String::from("{\"raw\":\"audio.m4a\"}\n");
        let mut payload = Vec::new();
        let mut ids = Vec::new();
        for (index, (speaker, axis)) in lines.iter().enumerate() {
            jsonl.push_str(&format!(
                "{{\"start\":\"00:00:{index:02}\",\"speaker\":{speaker},\"text\":\"line\"}}\n"
            ));
            let mut row = vec![0.0_f32; 256];
            row[*axis] = 1.0;
            for value in row {
                payload.extend_from_slice(&value.to_le_bytes());
            }
            ids.extend_from_slice(&(index as i32 + 1).to_le_bytes());
        }
        fs::write(dir.join("audio.jsonl"), jsonl).unwrap();
        let mut zip = ZipWriter::new(fs::File::create(dir.join("audio.npz")).unwrap());
        let options =
            zip::write::SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file("embeddings.npy", options).unwrap();
        zip.write_all(&write_npy(
            "<f4",
            &format!("({}, 256)", lines.len()),
            &payload,
        ))
        .unwrap();
        zip.start_file("statement_ids.npy", options).unwrap();
        zip.write_all(&write_npy("<i4", &format!("({},)", lines.len()), &ids))
            .unwrap();
        zip.finish().unwrap();
    }

    #[test]
    fn a_body_window_never_answers_an_activity_with_no_stream() {
        use solstone_core_segment::body_twins::{Beside, lay};
        let names = |found: Vec<Segment>| {
            found
                .iter()
                .map(|segment| segment.path().to_path_buf())
                .collect::<Vec<_>>()
        };
        let record = json!({"segments": ["100000_300"]});
        let record = record.as_object().unwrap();
        let path = format!("facets/work/activities/{DAY}.jsonl");
        for beside in [
            Beside::Nothing,
            Beside::BodyWindow,
            Beside::DeletedBodyWindow,
            Beside::RetiredCard,
        ] {
            let journal = tempfile::tempdir().unwrap();
            let twins = lay(journal.path(), DAY, "100000_300", &[], beside);
            let found = names(activity_segment_candidates(journal.path(), &path, record));
            let mut expected = vec![twins.capture.clone()];
            if beside == Beside::RetiredCard {
                // An older card isn't a body window: HEAD's answer, both.
                expected.insert(0, twins.neighbour.clone().unwrap());
            }
            assert_eq!(found, expected, "{beside:?}");
            // A direct capture isn't hidden behind a body window.
            fs::remove_dir_all(twins.capture.parent().unwrap()).unwrap();
            let direct = journal
                .path()
                .join("chronicle")
                .join(DAY)
                .join("100000_300");
            fs::create_dir_all(&direct).unwrap();
            let found = names(activity_segment_candidates(journal.path(), &path, record));
            let expected = match beside {
                Beside::RetiredCard => vec![twins.neighbour.clone().unwrap()],
                _ => vec![direct],
            };
            assert_eq!(found, expected, "{beside:?}");
        }
    }

    #[test]
    fn a_link_binds_the_version_a_read_sees_on_a_segment_without_labels() {
        let journal = tempfile::tempdir().unwrap();
        // Diarization swaps the two voices' numbers between back-to-back
        // segments, so the second segment's read renumbers them.
        segment(journal.path(), "100000_300", &[(1, 0), (2, 1)]);
        segment(journal.path(), "100500_300", &[(2, 0), (1, 1)]);
        let segment = Segment::resolve_exact(journal.path(), DAY, STREAM, "100500_300")
            .unwrap()
            .unwrap();
        assert!(!segment.path().join("talents/speaker_labels.json").exists());
        let speakers = AgentSpeakers {
            voices: VoiceNames {
                principal: "owner".to_owned(),
                owner_voice_confirmed: false,
                people: BTreeMap::new(),
                owner_name: None,
            },
            owner: "The owner".to_owned(),
        };
        let snapshot = ConnectionReadSnapshot {
            categories: BTreeSet::from([
                solstone_core_indexer_query::AdmittedCategory::Transcripts,
            ]),
            scope: ConnectionScope::WholeJournal,
            generation: 1,
            places_precision: None,
        };
        let possible_names = ConnectionPossibleNames::new(journal.path(), &snapshot);

        let read = solstone_core_transcripts::read_segment_transcript_page(
            &segment,
            None,
            Some(&speakers),
            possible_names.labels(segment.path()).as_ref(),
        )
        .unwrap();
        let mut checker = LiveTranscriptPages::with_speakers(
            Some(speakers),
            Arc::clone(&possible_names),
            &snapshot,
        );

        assert_eq!(
            checker.check_first_page(journal.path(), &segment),
            Ok(Some(read.version.fingerprint()))
        );
    }

    #[test]
    fn a_link_binds_the_version_a_read_sees_with_the_owners_answers() {
        use sha2::{Digest, Sha256};

        let journal = tempfile::tempdir().unwrap();
        let dir = journal
            .path()
            .join("chronicle")
            .join(DAY)
            .join(STREAM)
            .join("100000_300");
        fs::create_dir_all(dir.join("talents")).unwrap();
        let lines = [
            r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"Let us begin"}"#,
            r#"{"start":"00:00:02","speaker":2,"sentence_id":2,"text":"I will send it"}"#,
        ];
        fs::write(
            dir.join("audio.jsonl"),
            format!("{{\"raw\":\"audio.m4a\"}}\n{}\n", lines.join("\n")),
        )
        .unwrap();
        let answers = |entries: &[(usize, &str)]| {
            let entries = entries
                .iter()
                .map(|(line, speaker)| {
                    let record: Value = serde_json::from_str(lines[line - 1]).unwrap();
                    json!({
                        "source": "audio",
                        "sentence_id": line,
                        "start": record["start"],
                        "text_sha256": format!("{:x}", Sha256::digest(record["text"].as_str().unwrap())),
                        "speaker": speaker,
                        "set_at": "2026-10-31T12:00:00Z",
                    })
                })
                .collect::<Vec<_>>();
            fs::write(
                dir.join("talents/owner_line_labels.json"),
                json!({"version": 1, "entries": entries}).to_string(),
            )
            .unwrap();
        };
        let segment = Segment::resolve_exact(journal.path(), DAY, STREAM, "100000_300")
            .unwrap()
            .unwrap();
        let speakers = AgentSpeakers {
            voices: VoiceNames {
                principal: "owner".to_owned(),
                owner_voice_confirmed: true,
                people: BTreeMap::from([("pat".to_owned(), "Pat".to_owned())]),
                owner_name: None,
            },
            owner: "The owner".to_owned(),
        };
        let snapshot = ConnectionReadSnapshot {
            categories: BTreeSet::from([
                solstone_core_indexer_query::AdmittedCategory::Transcripts,
            ]),
            scope: ConnectionScope::WholeJournal,
            generation: 1,
            places_precision: None,
        };
        let possible_names = ConnectionPossibleNames::new(journal.path(), &snapshot);
        let read = || {
            solstone_core_transcripts::read_segment_transcript_page(
                &segment,
                None,
                Some(&speakers),
                possible_names.labels(segment.path()).as_ref(),
            )
            .unwrap()
        };
        let check = || {
            LiveTranscriptPages::with_speakers(
                Some(speakers.clone()),
                Arc::clone(&possible_names),
                &snapshot,
            )
            .check_first_page(journal.path(), &segment)
        };

        // A segment the journal never attributed.
        let unanswered = read();
        assert_eq!(check(), Ok(Some(unanswered.version.fingerprint())));
        answers(&[(1, "pat")]);
        let answered = read();
        assert_eq!(answered.entries[0].text, "[00:00:01] Pat: Let us begin");
        assert_ne!(answered.version, unanswered.version);
        assert_eq!(check(), Ok(Some(answered.version.fingerprint())));

        // An attributed one.
        fs::write(
            dir.join("talents/speaker_labels.json"),
            json!({"labels":[{"sentence_id":2,"speaker":"owner","method":"owner_centroid","confidence":"high","attribution_policy":2}]})
                .to_string(),
        )
        .unwrap();
        answers(&[(1, "owner"), (2, "pat")]);
        let answered = read();
        assert_eq!(
            answered.entries[0].text,
            "[00:00:01] The owner: Let us begin"
        );
        assert_eq!(answered.entries[1].text, "[00:00:02] Pat: I will send it");
        assert_eq!(check(), Ok(Some(answered.version.fingerprint())));

        // Without answers the read and the link are what they were.
        fs::remove_file(dir.join("talents/speaker_labels.json")).unwrap();
        fs::remove_file(dir.join("talents/owner_line_labels.json")).unwrap();
        assert_eq!(read(), unanswered);
        assert_eq!(check(), Ok(Some(unanswered.version.fingerprint())));
    }

    #[test]
    fn resolve_candidates_direct_segment_skips_day_scan_and_deleted_segments() {
        let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
        let root = journal.path();
        let live = root.join("chronicle/20260304/desk/090000_300");
        let deleted = root.join("chronicle/20260304/desk/100000_300");
        let health = root.join("chronicle/20260304/health/110000_300");
        let seg_shaped_stream = root.join("chronicle/20260304/080000_300/120000_300");
        let cal = root.join("chronicle/20260304/cal/130000_300");
        for dir in [&live, &deleted, &health, &seg_shaped_stream, &cal] {
            fs::create_dir_all(dir).unwrap();
            fs::write(dir.join("audio.jsonl"), "{}\n").unwrap();
        }
        fs::write(deleted.join("tombstone.json"), b"{}").unwrap();
        fs::create_dir_all(root.join("streams")).unwrap();
        fs::write(
            root.join("streams/cal.json"),
            json!({
                "name": "cal",
                "kind": "observer",
                "host": null,
                "platform": null,
                "created_at": 0,
                "last_day": null,
                "last_segment": null,
                "seq": 1,
                "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "source": solstone_core_format::calendar::CALENDAR_SOURCE,
            })
            .to_string(),
        )
        .unwrap();
        let cal_seg = Segment::resolve_exact(root, "20260304", "cal", "130000_300")
            .unwrap()
            .unwrap();
        assert!(solstone_core_segment::is_calendar_segment(root, &cal_seg));

        let mut day_cache = BTreeMap::new();
        let make = |path: &'static str| LinkSubject {
            path,
            idx: 0,
            text: "",
            segments: Vec::new(),
            more_segments: false,
            activity_record: None,
        };
        let found = resolve_candidates(
            root,
            &make("20260304/desk/090000_300/audio.jsonl"),
            &mut day_cache,
        );
        assert_eq!(found.len(), 1);
        assert!(day_cache.is_empty(), "direct lookup must not scan the day");

        for skipped in [
            "20260304/desk/100000_300/audio.jsonl",
            "20260304/health/110000_300/audio.jsonl",
            "20260304/080000_300/120000_300/audio.jsonl",
            "20260304/cal/130000_300/audio.jsonl",
            "20260304/desk/140000_300/audio.jsonl",
        ] {
            assert!(
                resolve_candidates(root, &make(skipped), &mut day_cache).is_empty(),
                "expected empty for {skipped}"
            );
            assert!(day_cache.is_empty());
        }
    }
}
