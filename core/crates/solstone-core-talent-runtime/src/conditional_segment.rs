// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Early segment skips whose applicability can be established again.
//! Recovery also requires exact use receipts and the current segment
//! publication/input guards. A prior output has no implicit retirement owner.
//! A prior output is a file this use would write, in its own format: an
//! earlier format's file stays untouched and uncertified beside the skip,
//! just as a written run leaves it beside its new output.

use crate::{
    ExecutionContext, RuntimeOutcome,
    contract::GateDecision,
    prepare::{self, RuntimePaths},
};
use serde_json::{Map, Value};
use solstone_core_journal_io::paths::Segment;

pub(crate) const DETECTION_INPUT_KEY: &str = "_empty_detection_input";

fn request_stream(request: &Map<String, Value>) -> Result<&str, String> {
    match request.get("stream") {
        None => Ok(solstone_core_journal_io::DEFAULT_STREAM),
        Some(Value::String(stream)) if !stream.is_empty() => Ok(stream),
        _ => Err("conditional skip stream is invalid".into()),
    }
}

pub fn skip_is_applicable(
    request: &Map<String, Value>,
    paths: &RuntimePaths,
    context: &ExecutionContext,
    outcome: &RuntimeOutcome,
) -> Result<bool, String> {
    let (name, skip_reason) = match outcome {
        RuntimeOutcome::Skipped {
            stage,
            talent,
            reason,
        } if stage == "documents"
            && talent == "documents"
            && reason == "not a document import segment" =>
        {
            ("documents", reason.as_str())
        }
        RuntimeOutcome::PrepareSkipped { talent, reason }
            if talent == "screen" && reason == "missing_required_percepts" =>
        {
            ("screen", reason.as_str())
        }
        // Documents reads only imported documents. A segment with nothing to
        // read stops in prepare before the stream gate, and is the same no-op.
        RuntimeOutcome::PrepareSkipped { talent, reason } if talent == "documents" => {
            ("documents", reason.as_str())
        }
        RuntimeOutcome::Skipped {
            stage,
            talent,
            reason,
        } if stage == "entities:detection"
            && talent == "entities:detection"
            && matches!(reason.as_str(), "no_candidates" | "no_facets") =>
        {
            ("entities:detection", reason.as_str())
        }
        _ => return Ok(false),
    };
    if request.get("name").and_then(Value::as_str) != Some(name) {
        return Ok(false);
    }
    let coordinate = |key| {
        request
            .get(key)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("conditional skip lacks {key}"))
    };
    let day = coordinate("day")?;
    let stream = request_stream(request)?;
    let key = coordinate("segment")?;
    if let Some(env) = request.get("env") {
        for (field, expected) in [
            ("SOL_DAY", day),
            ("SOL_STREAM", stream),
            ("SOL_SEGMENT", key),
        ] {
            if !(field == "SOL_STREAM"
                && stream == solstone_core_journal_io::DEFAULT_STREAM
                && env.get(field).is_none())
                && env.get(field).and_then(Value::as_str) != Some(expected)
            {
                return Err("conditional skip environment changed".into());
            }
        }
    }
    if let Some(unit) = request.get("_work_unit") {
        let expected = solstone_core_system::work_retry::Unit::Segment {
            day: day.into(),
            stream: stream.into(),
            segment: key.into(),
            talent: name.into(),
            direct: stream == solstone_core_journal_io::DEFAULT_STREAM,
        };
        if serde_json::from_value::<solstone_core_system::work_retry::Unit>(unit.clone())
            .map_err(|e| e.to_string())?
            != expected
        {
            return Err("conditional skip work unit changed".into());
        }
    }
    let segment = Segment::resolve_exact(&context.journal, day, stream, key)
        .map_err(|e| e.to_string())?
        .ok_or("conditional skip segment disappeared")?;
    let output_name = if name == "entities:detection" {
        "_entities_detection"
    } else {
        name
    };
    if name == "entities:detection"
        && (request.get("output").and_then(Value::as_str) != Some("json")
            || !request.contains_key("output_path"))
    {
        return Ok(false);
    }
    if let Some(value) = request.get("output_path") {
        let path =
            std::path::Path::new(value.as_str().ok_or("conditional output path is invalid")?);
        if path.parent() != Some(segment.path().join("talents").as_path())
            || path.file_stem().and_then(|v| v.to_str()) != Some(output_name)
            || !matches!(
                path.extension().and_then(|v| v.to_str()),
                Some("json" | "md")
            )
        {
            return Err("conditional output target changed".into());
        }
        if name == "entities:detection" && path.extension().and_then(|v| v.to_str()) != Some("json")
        {
            return Err("conditional detection output format changed".into());
        }
    }
    if !output_absent(&context.journal, &segment, request, name)? {
        return Ok(false);
    }
    let prepared = prepare::prepare(
        request.clone(),
        paths,
        context,
        prepare::PrepareMode::Preview,
    )
    .map_err(|e| e.to_string())?;
    if name == "documents" {
        let prepare_skip = match outcome {
            RuntimeOutcome::PrepareSkipped { .. } => Some(skip_reason),
            _ => None,
        };
        return Ok(
            prepared.config.get("skip_reason").and_then(Value::as_str) == prepare_skip
                && crate::documents::gate(&prepared, context).map_err(|e| e.to_string())?
                    == GateDecision::Skip("not a document import segment".into()),
        );
    }
    if name == "entities:detection" {
        let expected = request.get(DETECTION_INPUT_KEY).and_then(Value::as_str);
        return Ok(prepared.config.get("skip_reason").is_none()
            && expected.is_some()
            && crate::entities::detection::empty_skip_input_binding(&prepared, context)?
                .is_some_and(|(bound_reason, hash)| {
                    bound_reason == skip_reason && Some(hash.as_str()) == expected
                }));
    }
    Ok(prepared.config.get("skip_reason").and_then(Value::as_str)
        == Some("missing_required_percepts")
        && prepared
            .config
            .get("source_counts")
            .and_then(|c| c.get("percepts"))
            .and_then(Value::as_u64)
            == Some(0)
        && solstone_core_transcripts::screen_inputs_absent(&context.journal, &segment)?)
}

pub(crate) fn validate_skip(
    outcome: RuntimeOutcome,
    request: &Map<String, Value>,
    paths: &RuntimePaths,
    context: &ExecutionContext,
) -> RuntimeOutcome {
    let name = match &outcome {
        RuntimeOutcome::Skipped {
            stage,
            talent,
            reason,
        } if stage == "documents"
            && talent == "documents"
            && reason == "not a document import segment" =>
        {
            "documents"
        }
        RuntimeOutcome::PrepareSkipped { talent, reason }
            if talent == "screen" && reason == "missing_required_percepts" =>
        {
            "screen"
        }
        RuntimeOutcome::Skipped {
            stage,
            talent,
            reason,
        } if stage == "entities:detection"
            && talent == "entities:detection"
            && matches!(reason.as_str(), "no_candidates" | "no_facets") =>
        {
            "entities:detection"
        }
        _ => return outcome,
    };
    match skip_is_applicable(request, paths, context, &outcome) {
        Ok(true) => outcome,
        result => RuntimeOutcome::StageFailed(crate::StageError::new(
            "prepare",
            "conditional_input",
            name,
            result
                .err()
                .unwrap_or_else(|| "conditional input or prior output needs reconciliation".into()),
        )),
    }
}

/// Whether `file` in the segment's `talents/` is this use's own output or
/// derived from it, under any case alias. Screen and documents wrote Markdown
/// until July 2026; that file is not what a JSON use writes or certifies.
/// A request naming no format keeps every extension as its own.
pub fn is_prior_output(request: &Map<String, Value>, name: &str, file: &str) -> bool {
    let extension = match request.get("output_path").and_then(Value::as_str) {
        Some(path) => std::path::Path::new(path)
            .extension()
            .and_then(|v| v.to_str())
            .map(str::to_owned),
        None => request
            .get("output")
            .and_then(Value::as_str)
            .map(|format| solstone_core_talent_config::output_extension(Some(format)).to_owned()),
    };
    let owners: &[&str] = if name == "entities:detection" {
        &[
            "_entities_detection",
            "detection_outcome",
            "entities:detection",
        ]
    } else {
        &[name]
    };
    let folded = file.to_uppercase();
    owners.iter().any(|owner| {
        let owner = match &extension {
            Some(extension) => format!("{owner}.{extension}"),
            None => (*owner).to_owned(),
        }
        .to_ascii_uppercase();
        folded == owner || folded.starts_with(&format!("{owner}."))
    })
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OutputAbsentHookStage {
    AfterSegmentList,
    AfterTalentsList,
}

#[cfg(test)]
type OutputAbsentHook = Box<dyn FnMut(OutputAbsentHookStage)>;

#[cfg(test)]
thread_local! {
    static TEST_OUTPUT_ABSENT_HOOK: std::cell::RefCell<Option<OutputAbsentHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
fn fire_output_absent_hook(stage: OutputAbsentHookStage) {
    TEST_OUTPUT_ABSENT_HOOK.with(|slot| {
        if let Some(callback) = slot.borrow_mut().as_mut() {
            callback(stage);
        }
    });
}

fn output_absent(
    journal: &std::path::Path,
    segment: &Segment,
    request: &Map<String, Value>,
    name: &str,
) -> Result<bool, String> {
    output_absent_with_hooks(journal, segment, request, name, || {}, || {})
}

fn output_absent_with_hooks(
    journal: &std::path::Path,
    segment: &Segment,
    request: &Map<String, Value>,
    name: &str,
    after_segment_list: impl FnOnce(),
    after_talents_list: impl FnOnce(),
) -> Result<bool, String> {
    #[cfg(unix)]
    use solstone_core_journal_io::{
        FlatDirectory as Directory, list_flat_directory_matching as list_matching,
        open_flat_directory_bound as open,
    };
    use solstone_core_journal_io::{FlatDirectoryEntry, JournalEntryKind, JournalRoot};
    #[cfg(windows)]
    use solstone_core_journal_io::{
        WindowsFlatDirectory as Directory, list_windows_flat_directory_matching as list_matching,
        open_windows_flat_directory_bound as open,
    };
    fn acquire(root: &JournalRoot, relative: &std::path::Path) -> Result<Directory, String> {
        root.revalidate().map_err(|e| e.to_string())?;
        let mut parent: Option<Directory> = None;
        let mut diagnostic = root.canonical_path().to_path_buf();
        for part in relative.components() {
            let std::path::Component::Normal(name) = part else {
                return Err("invalid conditional output directory".into());
            };
            parent = Some(
                match &parent {
                    Some(parent) => open(parent, name, &diagnostic),
                    None => open(root, name, &diagnostic),
                }
                .map_err(|e| e.to_string())?
                .ok_or("conditional output directory disappeared")?,
            );
            diagnostic.push(name);
        }
        parent.ok_or("empty conditional output directory".into())
    }
    fn identity(dir: &Directory) -> solstone_core_journal_io::ObjectIdentity {
        #[cfg(unix)]
        {
            dir.identity()
        }
        #[cfg(windows)]
        {
            dir.object_identity()
        }
    }
    fn scan_segment_talents(directory: &Directory) -> Result<Option<FlatDirectoryEntry>, String> {
        let entries = solstone_core_segment::list_segment_inventory(
            directory,
            |name| name.to_str().is_none_or(|s| s.to_uppercase() == "TALENTS"),
            solstone_core_journal_io::UnmatchedEntryPolicy::Skip,
        )?;
        // Native case aliases must never become proof that the canonical owner
        // directory is absent. Refuse noncanonical spellings on every platform.
        let mut canonical = None;
        for entry in entries {
            let spelling = entry
                .name
                .to_str()
                .ok_or("conditional directory name is not UTF-8")?;
            if spelling != "talents" {
                return Err("conditional output directory spelling needs reconciliation".into());
            }
            if canonical.replace(entry).is_some() {
                return Err("conditional output parent changed".into());
            }
        }
        Ok(canonical)
    }
    fn scan_prior_outputs(
        directory: &Directory,
        request: &Map<String, Value>,
        name: &str,
    ) -> Result<Vec<FlatDirectoryEntry>, String> {
        let entries = list_matching(directory, 1024, |entry_name| {
            entry_name
                .to_str()
                .is_none_or(|file| is_prior_output(request, name, file))
        })
        .map_err(|e| e.to_string())?
        .ok_or("conditional output inventory exceeds budget")?;
        for entry in &entries {
            entry
                .name
                .to_str()
                .ok_or("conditional output name is not UTF-8")?;
        }
        Ok(entries)
    }

    let root = JournalRoot::open(journal).map_err(|e| e.to_string())?;
    let relative = segment
        .path()
        .strip_prefix(journal)
        .map_err(|e| e.to_string())?;
    let directory = acquire(&root, relative)?;
    let talents_entry = scan_segment_talents(&directory)?;
    after_segment_list();
    #[cfg(test)]
    fire_output_absent_hook(OutputAbsentHookStage::AfterSegmentList);

    let mut absent = true;
    let talent_directory = if let Some(entry) = talents_entry {
        if entry.kind != JournalEntryKind::Directory {
            return Err("conditional output parent is not a directory".into());
        }
        let child = open(&directory, &entry.name, segment.path())
            .map_err(|e| e.to_string())?
            .ok_or("conditional output parent disappeared")?;
        if !child.matches_entry(&entry) {
            return Err("conditional output parent changed".into());
        }
        let matching_children = scan_prior_outputs(&child, request, name)?;
        absent = matching_children.is_empty();
        after_talents_list();
        #[cfg(test)]
        fire_output_absent_hook(OutputAbsentHookStage::AfterTalentsList);
        Some((child, matching_children))
    } else {
        None
    };

    let rebound = acquire(&root, relative)?;
    if identity(&directory) != identity(&rebound) {
        return Err("conditional output parent changed".into());
    }
    let dir_talents = scan_segment_talents(&directory)?;
    let rebound_talents = scan_segment_talents(&rebound)?;
    let talents_stable = match &talent_directory {
        Some((child, _)) => {
            matches!(&dir_talents, Some(entry) if child.matches_entry(entry))
                && matches!(&rebound_talents, Some(entry) if child.matches_entry(entry))
        }
        None => dir_talents.is_none() && rebound_talents.is_none(),
    };
    if !talents_stable {
        return Err("conditional output parent changed".into());
    }

    if let Some((child, matching_children)) = talent_directory {
        let current = acquire(&root, &relative.join("talents"))?;
        if identity(&child) != identity(&current) {
            return Err("conditional output inventory changed".into());
        }
        let current_from_child = scan_prior_outputs(&child, request, name)?;
        let current_from_rebound = scan_prior_outputs(&current, request, name)?;
        if current_from_child != matching_children || current_from_rebound != matching_children {
            return Err("conditional output inventory changed".into());
        }
    }
    root.revalidate().map_err(|e| e.to_string())?;
    Ok(absent)
}

/// A stored early skip must contain only its request, start and exact finish.
/// Any Generate attempt, error, cancellation or extra terminal refuses it.
#[allow(clippy::too_many_arguments)]
pub fn receipt_is_applicable(
    events: &[Value],
    use_id: &str,
    name: &str,
    day: &str,
    stream: &str,
    segment: &str,
    paths: &RuntimePaths,
    context: &ExecutionContext,
) -> Result<bool, String> {
    let [request, start, finish] = events else {
        return Ok(false);
    };
    let Some(request) = request.as_object() else {
        return Ok(false);
    };
    if request.contains_key("event")
        || request.get("use_id").and_then(Value::as_str) != Some(use_id)
        || request.get("name").and_then(Value::as_str) != Some(name)
        || request.get("day").and_then(Value::as_str) != Some(day)
        || request_stream(request)? != stream
        || request.get("segment").and_then(Value::as_str) != Some(segment)
        || start["event"] != "start"
        || start["name"] != name
        || finish["event"] != "finish"
        || finish["name"] != name
        || finish.get("output").is_some()
    {
        return Ok(false);
    }
    let Some(reason) = finish.get("skip_reason").and_then(Value::as_str) else {
        return Ok(false);
    };
    let outcome = match finish.get("stage") {
        Some(Value::String(stage)) => RuntimeOutcome::Skipped {
            stage: stage.into(),
            talent: name.into(),
            reason: reason.into(),
        },
        None => RuntimeOutcome::PrepareSkipped {
            talent: name.into(),
            reason: reason.into(),
        },
        _ => return Ok(false),
    };
    if name == "entities:detection" {
        let Some(binding) = start.get(DETECTION_INPUT_KEY).and_then(Value::as_str) else {
            return Ok(false);
        };
        let mut request = request.clone();
        request.insert(DETECTION_INPUT_KEY.into(), Value::from(binding));
        skip_is_applicable(&request, paths, context, &outcome)
    } else {
        skip_is_applicable(request, paths, context, &outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use solstone_core_generate::{
        Cancellation, GenerateRequest, GenerateResponse, GeneratedResponse,
    };
    use std::{
        fs,
        sync::atomic::{AtomicUsize, Ordering},
    };

    fn fixture(
        name: &str,
        stream: &str,
    ) -> (
        tempfile::TempDir,
        RuntimePaths,
        ExecutionContext,
        Map<String, Value>,
    ) {
        let root = tempfile::tempdir().unwrap();
        let paths = RuntimePaths {
            talent_root: root.path().join("talent"),
            apps_root: root.path().join("apps"),
            templates_dir: root.path().join("templates"),
        };
        for path in [&paths.talent_root, &paths.apps_root, &paths.templates_dir] {
            fs::create_dir_all(path).unwrap();
        }
        let extra = if name == "entities:detection" {
            r#", "hook":{"pre":"entities:detection"}, "load":{"transcripts":true,"percepts":false,"talents":false}"#
        } else if name == "documents" {
            r#", "hook":{"pre":"documents"}, "load":{"transcripts":true,"percepts":false,"talents":false}"#
        } else {
            r#", "load":{"transcripts":true,"percepts":"required","talents":false}"#
        };
        let talent_file = if name == "entities:detection" {
            paths.apps_root.join("entities/talent/detection.md")
        } else {
            paths.talent_root.join(format!("{name}.md"))
        };
        fs::create_dir_all(talent_file.parent().unwrap()).unwrap();
        fs::write(talent_file, format!("{{\n\"type\":\"generate\",\"schedule\":\"segment\",\"output\":\"json\",\"max_output_tokens\":1024{extra}\n}}\nSegment record")).unwrap();
        let context = ExecutionContext {
            journal: root.path().join("journal"),
        };
        fs::create_dir_all(context.journal.join("config")).unwrap();
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}}}"#,
        )
        .unwrap();
        let day = context.journal.join("chronicle/20260101");
        let directory = if stream == solstone_core_journal_io::DEFAULT_STREAM {
            day
        } else {
            day.join(stream)
        }
        .join("090000_60");
        fs::create_dir_all(directory.join("talents")).unwrap();
        fs::write(
            directory.join("talents/sense.json"),
            if name == "entities:detection" {
                r#"{"density":"active","content_type":"work","entities":[],"facets":[{"facet":"home"}]}"#
            } else { r#"{"density":"active","content_type":"work"}"# },
        )
        .unwrap();
        fs::write(directory.join("audio.jsonl"), "{\"start\":\"00:00:01\",\"text\":\"A sufficiently detailed synthetic meeting about the garden project.\"}\n").unwrap();
        let unit = solstone_core_system::work_retry::Unit::Segment {
            day: "20260101".into(),
            stream: stream.into(),
            segment: "090000_60".into(),
            talent: name.into(),
            direct: stream == solstone_core_journal_io::DEFAULT_STREAM,
        };
        let output_name = if name == "entities:detection" {
            "_entities_detection"
        } else {
            name
        };
        let mut request = json!({"name":name,"use_id":"conditional-use","day":"20260101","stream":stream,"segment":"090000_60","output":"json","output_path":directory.join("talents").join(format!("{output_name}.json")),"_work_unit":unit}).as_object().unwrap().clone();
        if stream == solstone_core_journal_io::DEFAULT_STREAM {
            request.remove("stream");
        }
        (root, paths, context, request)
    }

    fn run(
        request: &Map<String, Value>,
        paths: &RuntimePaths,
        context: &ExecutionContext,
    ) -> (RuntimeOutcome, Vec<Value>, usize) {
        let calls = AtomicUsize::new(0);
        let generate = |_: &GenerateRequest| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text: "{\"summary\":\"A synthetic record.\"}".into(),
                model: "test-model".into(),
                finish_reason: "stop".into(),
                usage: json!({}),
                thinking: None,
                schema_validation: None,
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: vec![],
            })))
        };
        let mut bytes = Vec::new();
        let outcome = crate::execute_request(
            request.clone(),
            paths,
            context,
            &generate,
            &mut bytes,
            &Cancellation::never(),
        );
        crate::emit_outcome(&mut bytes, outcome.clone());
        let mut events = vec![Value::Object(request.clone())];
        events.extend(
            String::from_utf8(bytes)
                .unwrap()
                .lines()
                .map(|line| serde_json::from_str::<Value>(line).unwrap()),
        );
        (outcome, events, calls.load(Ordering::SeqCst))
    }

    #[test]
    fn actual_conditional_skips_have_receipts_and_do_not_accumulate_retry_failures() {
        for (name, stream) in [
            ("entities:detection", "notes"),
            (
                "entities:detection",
                solstone_core_journal_io::DEFAULT_STREAM,
            ),
            ("documents", "notes"),
            ("screen", "notes"),
            ("documents", solstone_core_journal_io::DEFAULT_STREAM),
            ("screen", solstone_core_journal_io::DEFAULT_STREAM),
        ] {
            let (_root, paths, context, request) = fixture(name, stream);
            for _ in 0..6 {
                let (outcome, events, calls) = run(&request, &paths, &context);
                assert_eq!(calls, 0);
                let mut validated = request.clone();
                if name == "entities:detection" {
                    validated.insert(
                        DETECTION_INPUT_KEY.into(),
                        events[1][DETECTION_INPUT_KEY].clone(),
                    );
                }
                assert_eq!(
                    skip_is_applicable(&validated, &paths, &context, &outcome),
                    Ok(true),
                    "{outcome:?}"
                );
                assert_eq!(
                    receipt_is_applicable(
                        &events,
                        "conditional-use",
                        name,
                        "20260101",
                        stream,
                        "090000_60",
                        &paths,
                        &context
                    ),
                    Ok(true),
                    "{events:?}"
                );
            }
            let unit: solstone_core_system::work_retry::Unit =
                serde_json::from_value(request["_work_unit"].clone()).unwrap();
            let record =
                solstone_core_system::work_retry::read(&context.journal, &unit.id().unwrap())
                    .unwrap();
            assert!(
                record.is_none(),
                "clean skip on {name} must not create a work_retry file"
            );
            let input =
                solstone_core_system::work_retry::input::current(&context.journal, &unit).unwrap();
            solstone_core_system::work_retry::observe_held(
                &context.journal,
                &unit,
                "missing_credential",
                &input,
            )
            .unwrap();
            let (outcome, _, calls) = run(&request, &paths, &context);
            assert!(matches!(outcome, RuntimeOutcome::StageFailed(_)));
            assert_eq!(calls, 0);
            assert!(
                solstone_core_system::work_retry::read(&context.journal, &unit.id().unwrap())
                    .unwrap()
                    .unwrap()
                    .held
            );
        }
    }

    #[test]
    fn documents_on_a_segment_with_nothing_to_read_is_a_clean_skip_unless_it_is_an_import() {
        for stream in ["notes", "import.document"] {
            let (_root, paths, context, request) = fixture("documents", stream);
            let segment = context
                .journal
                .join("chronicle/20260101")
                .join(stream)
                .join("090000_60");
            fs::remove_file(segment.join("audio.jsonl")).unwrap();
            let (outcome, events, calls) = run(&request, &paths, &context);
            assert_eq!(calls, 0);
            assert!(
                matches!(
                    &outcome,
                    RuntimeOutcome::PrepareSkipped { talent, reason }
                        if talent == "documents" && reason == "no_input"
                ),
                "{outcome:?}"
            );
            let import = stream == "import.document";
            assert_eq!(
                skip_is_applicable(&request, &paths, &context, &outcome),
                Ok(!import)
            );
            assert_eq!(
                receipt_is_applicable(
                    &events,
                    "conditional-use",
                    "documents",
                    "20260101",
                    stream,
                    "090000_60",
                    &paths,
                    &context
                ),
                Ok(!import),
                "{events:?}"
            );
            let unit: solstone_core_system::work_retry::Unit =
                serde_json::from_value(request["_work_unit"].clone()).unwrap();
            let record =
                solstone_core_system::work_retry::read(&context.journal, &unit.id().unwrap())
                    .unwrap();
            if import {
                // An imported document with no readable text did not finish.
                let record = record.unwrap();
                assert_eq!(record.reason, "talent_unfinished");
                assert_eq!(serde_json::to_value(&record).unwrap()["failure_count"], 1);
                assert!(!record.held);
            } else {
                assert!(record.is_none(), "{record:?}");
            }
        }
    }

    #[test]
    fn clean_documents_and_detection_skips_leave_zero_per_unit_work_retry_files() {
        // Clean `documents` no-input skip on a fresh journal leaves no per-unit records
        // or locks: only the O(1) coordinator lock and an empty `claims/` directory.
        let (_root_doc, paths_doc, context_doc, request_doc) = fixture("documents", "notes");
        let doc_seg = context_doc
            .journal
            .join("chronicle/20260101/notes/090000_60");
        fs::remove_file(doc_seg.join("audio.jsonl")).unwrap();
        let (doc_outcome, _, doc_calls) = run(&request_doc, &paths_doc, &context_doc);
        assert_eq!(doc_calls, 0);
        assert!(matches!(
            doc_outcome,
            RuntimeOutcome::PrepareSkipped { ref talent, ref reason }
                if talent == "documents" && reason == "no_input"
        ));

        // Clean `entities:detection` empty skip on a fresh journal leaves the same
        // O(1) footprint: no per-unit json/lock files, no `records.lock`, empty `claims/`.
        let (_root_det, paths_det, context_det, request_det) =
            fixture("entities:detection", "notes");
        let (det_outcome, det_events, det_calls) = run(&request_det, &paths_det, &context_det);
        assert_eq!(det_calls, 0);
        let mut validated_det = request_det.clone();
        validated_det.insert(
            DETECTION_INPUT_KEY.into(),
            det_events[1][DETECTION_INPUT_KEY].clone(),
        );
        assert_eq!(
            skip_is_applicable(&validated_det, &paths_det, &context_det, &det_outcome),
            Ok(true),
            "{det_outcome:?}"
        );

        for journal in [&context_doc.journal, &context_det.journal] {
            let work_retry = journal.join("health/work-retry");
            let mut names: Vec<String> = fs::read_dir(&work_retry)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            assert_eq!(
                names,
                vec!["claims".to_owned(), "execution-claims.lock".to_owned()],
                "unexpected files in {}",
                work_retry.display()
            );
            assert_eq!(fs::read_dir(work_retry.join("claims")).unwrap().count(), 0);
        }
    }

    #[test]
    fn empty_detection_receipt_requires_exact_use_and_early_terminal() {
        let (_root, paths, context, request) = fixture("entities:detection", "notes");
        let (_, events, calls) = run(&request, &paths, &context);
        assert_eq!(calls, 0);
        let accept = |events: &[Value]| {
            receipt_is_applicable(
                events,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context,
            )
            .unwrap_or(false)
        };
        assert!(accept(&events));
        for field in [
            "use_id",
            "name",
            "day",
            "stream",
            "segment",
            "output",
            "output_path",
        ] {
            let mut changed = events.clone();
            changed[0][field] = json!("changed");
            assert!(!accept(&changed), "{field}");
        }
        for field in ["skip_reason", "stage", "name"] {
            let mut changed = events.clone();
            changed[2][field] = json!("unknown");
            assert!(!accept(&changed), "{field}");
        }
        for reason in ["no_sense", "no_facets", "cancelled"] {
            let mut changed = events.clone();
            changed[2]["skip_reason"] = json!(reason);
            assert!(!accept(&changed), "{reason}");
        }
        for field in ["output_path", "output"] {
            let mut changed = events.clone();
            changed[0].as_object_mut().unwrap().remove(field);
            assert!(!accept(&changed), "missing {field}");
        }
        for field in ["SOL_DAY", "SOL_STREAM", "SOL_SEGMENT"] {
            let mut changed = events.clone();
            changed[0]["env"] =
                json!({"SOL_DAY":"20260101","SOL_STREAM":"notes","SOL_SEGMENT":"090000_60"});
            changed[0]["env"][field] = json!("changed");
            assert!(!accept(&changed), "{field}");
        }
        let mut changed = events.clone();
        changed[0]["_work_unit"]["day"] = json!("20260102");
        assert!(!accept(&changed));
        for event in ["generate_input", "generate", "error", "cancelled", "finish"] {
            let mut changed = events.clone();
            changed.insert(2, json!({"event":event}));
            assert!(!accept(&changed), "{event}");
        }
        let mut changed = events.clone();
        changed[2]["output"] = json!("unexpected");
        assert!(!accept(&changed));
        let mut changed = events.clone();
        changed[1]["name"] = json!("wrong");
        assert!(!accept(&changed));
        for value in [Value::Null, json!("forged"), json!(123), json!({})] {
            let mut changed = events.clone();
            changed[1][DETECTION_INPUT_KEY] = value;
            assert!(!accept(&changed));
        }
        let mut changed = events.clone();
        changed[1]
            .as_object_mut()
            .unwrap()
            .remove(DETECTION_INPUT_KEY);
        assert!(!accept(&changed));
    }

    #[test]
    fn empty_detection_internal_stamp_rechecks_start_boundary_and_discards_caller_value() {
        struct AfterStart<F> {
            bytes: Vec<u8>,
            callback: Option<F>,
        }
        impl<F: FnOnce()> std::io::Write for AfterStart<F> {
            fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
                self.bytes.extend_from_slice(data);
                if self.callback.is_some()
                    && self.bytes.last() == Some(&b'\n')
                    && serde_json::from_slice::<Value>(&self.bytes)
                        .is_ok_and(|v| v["event"] == "start")
                {
                    self.callback.take().unwrap()();
                }
                Ok(data.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        for change in ["unchanged", "sense", "raw", "cancel"] {
            let (_root, paths, context, mut request) = fixture("entities:detection", "notes");
            request.remove("_work_unit");
            request.insert(DETECTION_INPUT_KEY.into(), json!("caller-forged-or-stale"));
            let talents = std::path::Path::new(request["output_path"].as_str().unwrap())
                .parent()
                .unwrap();
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let mut writer = AfterStart {
                bytes: vec![],
                callback: Some(|| {
                    match change {
                "sense" => fs::write(talents.join("sense.json"),r#"{"density":"active","content_type":"changed","entities":[],"facets":[{"facet":"home"}]}"#).unwrap(),
                "raw" => fs::write(talents.parent().unwrap().join("audio.jsonl"),"{\"start\":\"00:00:01\",\"text\":\"Changed source during an empty detection.\"}\n").unwrap(),
                "cancel" => cancel.store(true,Ordering::SeqCst),
                _ => {},
            }
                }),
            };
            let outcome=crate::execute_request(request.clone(),&paths,&context,&|_: &GenerateRequest| -> Result<GenerateResponse,solstone_core_generate::ClientError> { panic!("empty detection must not Generate") },&mut writer,&Cancellation::from_fn(&||cancel.load(Ordering::SeqCst)));
            assert!(writer.callback.is_none());
            let start: Value = serde_json::from_slice(&writer.bytes).unwrap();
            assert!(
                start[DETECTION_INPUT_KEY]
                    .as_str()
                    .is_some_and(|s| s.len() == 64)
            );
            assert_ne!(start[DETECTION_INPUT_KEY], request[DETECTION_INPUT_KEY]);
            if change == "unchanged" {
                assert!(
                    matches!(outcome,RuntimeOutcome::Skipped { ref reason,.. } if reason=="no_candidates")
                );
                crate::emit_outcome(&mut writer, outcome);
                let mut events = vec![Value::Object(request.clone())];
                events.extend(
                    std::str::from_utf8(&writer.bytes)
                        .unwrap()
                        .lines()
                        .map(|s| serde_json::from_str::<Value>(s).unwrap()),
                );
                assert!(
                    receipt_is_applicable(
                        &events,
                        "conditional-use",
                        "entities:detection",
                        "20260101",
                        "notes",
                        "090000_60",
                        &paths,
                        &context
                    )
                    .unwrap()
                );
            } else if change == "cancel" {
                assert!(matches!(outcome, RuntimeOutcome::Cancelled));
            } else {
                assert!(
                    matches!(outcome, RuntimeOutcome::StageFailed(_)),
                    "{change}: {outcome:?}"
                );
            }
        }
    }

    #[test]
    fn empty_detection_receipt_does_not_rebind_changed_empty_sense_or_raw_source() {
        let (_root, paths, context, request) = fixture("entities:detection", "notes");
        let (_, events, _) = run(&request, &paths, &context);
        let accept = || {
            receipt_is_applicable(
                &events,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context,
            )
            .unwrap_or(false)
        };
        assert!(accept());
        let talents = std::path::Path::new(request["output_path"].as_str().unwrap())
            .parent()
            .unwrap();
        let sense = talents.join("sense.json");
        fs::write(&sense, r#"{"density":"active","content_type":"changed","entities":[],"facets":[{"facet":"home"}]}"#).unwrap();
        assert!(
            !accept(),
            "an old no_candidates receipt cannot bind changed empty Sense"
        );
        let (_, current, _) = run(&request, &paths, &context);
        assert!(
            receipt_is_applicable(
                &current,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context
            )
            .unwrap()
        );
        fs::write(talents.parent().unwrap().join("audio.jsonl"), "{\"start\":\"00:00:01\",\"text\":\"A changed source with no newly identified person.\"}\n").unwrap();
        assert!(
            !receipt_is_applicable(
                &current,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context
            )
            .unwrap_or(false)
        );
    }

    #[test]
    fn empty_detection_refuses_malformed_or_changed_sense_and_prior_outputs() {
        let (_root, paths, context, request) = fixture("entities:detection", "notes");
        let (_, events, _) = run(&request, &paths, &context);
        let accept = || {
            receipt_is_applicable(
                &events,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context,
            )
            .unwrap_or(false)
        };
        let talents = std::path::Path::new(request["output_path"].as_str().unwrap())
            .parent()
            .unwrap();
        let sense = talents.join("sense.json");
        let original = fs::read(&sense).unwrap();
        for invalid in [
            json!(null),
            json!({}),
            json!({"entities":null,"facets":[{"facet":"home"}]}),
            json!({"entities":{},"facets":[{"facet":"home"}]}),
            json!({"entities":[1],"facets":[{"facet":"home"}]}),
            json!({"entities":[{"name":"Person"}],"facets":[{"facet":"home"}]}),
            json!({"entities":[],"facets":[]}),
            json!({"entities":[],"facets":[{"facet":"home"},null]}),
            json!({"entities":[],"facets":[{"facet":"home"},{}]}),
            json!({"entities":[],"facets":[{"facet":" "}]}),
        ] {
            fs::write(&sense, invalid.to_string()).unwrap();
            assert!(!accept(), "{invalid}");
        }
        fs::write(&sense, b"malformed").unwrap();
        assert!(!accept());
        fs::remove_file(&sense).unwrap();
        assert!(!accept());
        fs::create_dir(&sense).unwrap();
        assert!(!accept());
        fs::remove_dir(&sense).unwrap();
        fs::write(&sense, vec![b' '; 4 * 1024 * 1024 + 1]).unwrap();
        assert!(!accept());
        fs::write(&sense, &original).unwrap();
        assert!(
            !accept(),
            "restoring bytes does not restore the original input identity"
        );
        let (_, fresh, _) = run(&request, &paths, &context);
        let accept = || {
            receipt_is_applicable(
                &fresh,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context,
            )
            .unwrap_or(false)
        };
        assert!(accept());
        for leaf in [
            "_entities_detection.json",
            "_ENTITIES_DETECTION.JSON",
            "detection_outcome.json",
            "DETECTION_OUTCOME.JSON",
            "detection_outcome.json.sources.json",
        ] {
            let path = talents.join(leaf);
            let old = b"prior owner bytes";
            fs::write(&path, old).unwrap();
            assert!(!accept(), "{leaf}");
            let (outcome, _, calls) = run(&request, &paths, &context);
            assert!(matches!(outcome, RuntimeOutcome::StageFailed(_)));
            assert_eq!(calls, 0);
            assert_eq!(fs::read(&path).unwrap(), old);
            fs::remove_file(path).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn empty_detection_refuses_linked_sense_parent_and_fifo_without_mutation() {
        use std::os::unix::fs::symlink;
        let (_root, paths, context, request) = fixture("entities:detection", "notes");
        let (_, events, _) = run(&request, &paths, &context);
        let accept = || {
            receipt_is_applicable(
                &events,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context,
            )
            .unwrap_or(false)
        };
        assert!(accept());
        let talents = std::path::Path::new(request["output_path"].as_str().unwrap())
            .parent()
            .unwrap();
        let sense = talents.join("sense.json");
        let original = fs::read(&sense).unwrap();
        let backup = talents.join("sense-backup");
        fs::rename(&sense, &backup).unwrap();
        symlink(&backup, &sense).unwrap();
        assert!(!accept());
        assert_eq!(fs::read(&backup).unwrap(), original);
        fs::remove_file(&sense).unwrap();
        nix::unistd::mkfifo(
            &sense,
            nix::sys::stat::Mode::S_IRUSR | nix::sys::stat::Mode::S_IWUSR,
        )
        .unwrap();
        assert!(!accept());
        fs::remove_file(&sense).unwrap();
        fs::rename(&backup, &sense).unwrap();
        let parent = talents.with_file_name("talents-backup");
        fs::rename(talents, &parent).unwrap();
        symlink(&parent, talents).unwrap();
        assert!(!accept());
        assert_eq!(fs::read(parent.join("sense.json")).unwrap(), original);
    }

    #[test]
    fn conditional_receipt_refuses_changed_identity_or_non_early_outcomes() {
        let (_root, paths, context, request) = fixture("screen", "notes");
        let (_, events, _) = run(&request, &paths, &context);
        let accept = |events: &[Value]| {
            receipt_is_applicable(
                events,
                "conditional-use",
                "screen",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context,
            )
            .unwrap_or(false)
        };
        assert!(accept(&events));
        for field in ["use_id", "name", "day", "stream", "segment"] {
            let mut changed = events.clone();
            changed[0][field] = json!("changed");
            assert!(!accept(&changed), "{field}");
        }
        for field in ["skip_reason", "stage", "name"] {
            let mut changed = events.clone();
            changed[2][field] = json!("unknown");
            assert!(!accept(&changed), "{field}");
        }
        for event in ["generate_input", "generate", "error", "cancelled", "finish"] {
            let mut changed = events.clone();
            changed.insert(2, json!({"event":event}));
            assert!(!accept(&changed), "{event}");
        }
        let directory = std::path::Path::new(request["output_path"].as_str().unwrap())
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        for name in [
            "xscreen.jsonl",
            "browser_a.jsonl",
            "x_protected_video.jsonl",
            "x_desktop_activity.jsonl",
            "raw.MP4",
        ] {
            fs::write(directory.join(name), "malformed").unwrap();
            assert!(!accept(&events), "{name}");
            fs::remove_file(directory.join(name)).unwrap();
        }
    }

    #[test]
    fn conditional_skip_refuses_prior_artifacts_including_case_aliases() {
        for name in ["documents", "screen"] {
            for leaf in [
                format!("{name}.json"),
                format!("{name}.JSON").to_ascii_uppercase(),
                format!("{name}.json.lock"),
            ] {
                let (_root, paths, context, request) = fixture(name, "notes");
                let path = std::path::Path::new(request["output_path"].as_str().unwrap())
                    .with_file_name(leaf);
                let old = br#"{"summary":"prior saved output"}"#;
                fs::write(&path, old).unwrap();
                let (outcome, _, calls) = run(&request, &paths, &context);
                assert!(
                    matches!(outcome, RuntimeOutcome::StageFailed(_)),
                    "{name}: {outcome:?}"
                );
                assert_eq!(calls, 0);
                assert_eq!(fs::read(path).unwrap(), old);
            }
        }
    }

    #[test]
    fn conditional_skip_leaves_a_pre_native_markdown_output_in_place() {
        for name in ["documents", "screen"] {
            for stream in ["notes", solstone_core_journal_io::DEFAULT_STREAM] {
                let (_root, paths, context, request) = fixture(name, stream);
                let path = std::path::Path::new(request["output_path"].as_str().unwrap())
                    .with_file_name(format!("{name}.md"));
                let legacy = b"# Earlier record\n\nWritten before this talent wrote JSON.\n";
                fs::write(&path, legacy).unwrap();
                let (outcome, events, calls) = run(&request, &paths, &context);
                assert!(
                    !matches!(outcome, RuntimeOutcome::StageFailed(_)),
                    "{name}: {outcome:?}"
                );
                assert_eq!(calls, 0);
                assert!(
                    receipt_is_applicable(
                        &events,
                        "conditional-use",
                        name,
                        "20260101",
                        stream,
                        "090000_60",
                        &paths,
                        &context
                    )
                    .unwrap(),
                    "{name}"
                );
                assert_eq!(fs::read(&path).unwrap(), legacy);
                assert!(!path.with_extension("json").exists());
            }
        }
    }

    #[test]
    fn conditional_skip_refuses_parent_case_alias_and_ambiguous_population() {
        for name in ["documents", "screen"] {
            for spelling in ["TALENTS", "Talents", "talentſ"] {
                let (_root, paths, context, mut request) = fixture(name, "notes");
                request.remove("_work_unit");
                let original = std::path::Path::new(request["output_path"].as_str().unwrap())
                    .parent()
                    .unwrap();
                let renamed = original.with_file_name(spelling);
                fs::rename(original, &renamed).unwrap();
                let output = renamed.join(format!("{name}.json").to_ascii_uppercase());
                let old = b"prior saved output";
                fs::write(&output, old).unwrap();
                let (outcome, _, calls) = run(&request, &paths, &context);
                assert!(
                    matches!(outcome, RuntimeOutcome::StageFailed(_)),
                    "{spelling}: {outcome:?}"
                );
                assert_eq!(calls, 0);
                assert_eq!(fs::read(&output).unwrap(), old);
                // A second canonical directory cannot erase the uncertainty.
                #[cfg(unix)]
                {
                    match fs::create_dir(original) {
                        Ok(()) => {
                            let (outcome, _, _) = run(&request, &paths, &context);
                            assert!(matches!(outcome, RuntimeOutcome::StageFailed(_)));
                        }
                        // On a case-insensitive filesystem (default APFS) the canonical
                        // name already is the renamed directory, so no second one can exist.
                        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                            use std::os::unix::fs::MetadataExt;
                            assert_eq!(
                                fs::metadata(original).unwrap().ino(),
                                fs::metadata(&renamed).unwrap().ino(),
                                "{spelling}: {error}"
                            );
                        }
                        Err(error) => panic!("{spelling}: {error}"),
                    }
                }
            }
        }
    }

    #[test]
    fn applicable_document_and_screen_generate_and_publish_in_callable_host() {
        for (name, stream) in [("documents", "import.document"), ("screen", "notes")] {
            let (_root, paths, context, request) = fixture(name, stream);
            if name == "screen" {
                let path = std::path::Path::new(request["output_path"].as_str().unwrap())
                    .parent()
                    .unwrap()
                    .parent()
                    .unwrap()
                    .join("x_desktop_activity.jsonl");
                fs::write(path, "{\"v\":1,\"t\":\"desktop_activity\",\"kind\":\"foreground\",\"method\":\"ax\",\"ts\":1000,\"end_ts\":2000,\"app\":\"Synthetic garden planning\"}\n").unwrap();
            }
            let (outcome, events, calls) = run(&request, &paths, &context);
            assert!(
                matches!(
                    outcome,
                    RuntimeOutcome::Finished {
                        disposition: crate::contract::CommitDisposition::Written,
                        ..
                    }
                ),
                "{outcome:?}"
            );
            assert_eq!(calls, 1);
            assert!(std::path::Path::new(request["output_path"].as_str().unwrap()).is_file());
            assert!(
                !receipt_is_applicable(
                    &events,
                    "conditional-use",
                    name,
                    "20260101",
                    stream,
                    "090000_60",
                    &paths,
                    &context
                )
                .unwrap_or(false)
            );
        }
    }

    #[test]
    fn entities_detection_no_facets_skips_cleanly_and_upsert_error_holds_until_retry_succeeds() {
        use solstone_core_system::work_retry;

        // 1. Explicit empty `facets: []` skips cleanly as `no_facets` with zero hold.
        let (_root, paths, context, request) = fixture("entities:detection", "notes");
        let sense_path = context
            .journal
            .join("chronicle/20260101/notes/090000_60/talents/sense.json");
        fs::write(&sense_path, r#"{"facets":[],"entities":[]}"#).unwrap();
        let (outcome, events, calls) = run(&request, &paths, &context);
        assert_eq!(calls, 0);
        assert!(
            matches!(&outcome, RuntimeOutcome::Skipped { reason, .. } if reason == "no_facets"),
            "{outcome:?}"
        );
        assert_eq!(
            receipt_is_applicable(
                &events,
                "conditional-use",
                "entities:detection",
                "20260101",
                "notes",
                "090000_60",
                &paths,
                &context
            ),
            Ok(true)
        );
        let unit: work_retry::Unit = serde_json::from_value(request["_work_unit"].clone()).unwrap();
        let id = unit.id().unwrap();
        assert!(work_retry::read(&context.journal, &id).unwrap().is_none());

        // 2. Malformed Sense is never accepted as a clean `no_facets` skip.
        fs::write(&sense_path, "{").unwrap();
        let (outcome, _, calls) = run(&request, &paths, &context);
        assert_eq!(calls, 0);
        assert!(matches!(outcome, RuntimeOutcome::StageFailed(_)));
        let held_bad_sense = work_retry::read(&context.journal, &id).unwrap().unwrap();
        assert!(held_bad_sense.held);

        // 3. Inline detection whose facet upsert fails writes `detection_outcome.json`,
        // fails the stage, and holds the unit immediately; owner retry after repair clears it.
        let (_root2, paths2, context2, mut req2) = fixture("entities:detection", "notes");
        let sense_path2 = context2
            .journal
            .join("chronicle/20260101/notes/090000_60/talents/sense.json");
        fs::write(
            &sense_path2,
            r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Ada Lovelace","type":"Person","level":"high","facet":"work","context":"Reviewed specs."}]}"#,
        )
        .unwrap();
        let blocker = context2.journal.join("facets/work/entities/20260101.jsonl");
        fs::create_dir_all(&blocker).unwrap();
        let (outcome, _, calls) = run(&req2, &paths2, &context2);
        assert_eq!(calls, 0, "inline path needs zero LLM calls");
        assert!(
            matches!(outcome, RuntimeOutcome::StageFailed(_)),
            "{outcome:?}"
        );
        let outcome_file: Value = serde_json::from_str(
            &fs::read_to_string(sense_path2.parent().unwrap().join("detection_outcome.json"))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(outcome_file["errored"], 1);
        let unit2: work_retry::Unit = serde_json::from_value(req2["_work_unit"].clone()).unwrap();
        let id2 = unit2.id().unwrap();
        let held = work_retry::read(&context2.journal, &id2).unwrap().unwrap();
        assert!(
            held.held,
            "failed entities:detection must be held immediately"
        );

        // Repair the blocking directory, grant an owner retry, and confirm the hold clears.
        fs::remove_dir_all(&blocker).unwrap();
        work_retry::request(&context2.journal, &unit2).unwrap();
        let input2 = work_retry::input::current(&context2.journal, &unit2).unwrap();
        let attempt = work_retry::read(&context2.journal, &id2)
            .unwrap()
            .unwrap()
            .permission(&input2, work_retry::DECLARED_FIXES)
            .unwrap();
        req2.insert(
            "_work_retry".into(),
            serde_json::to_value(&attempt).unwrap(),
        );
        let (outcome, _, calls) = run(&req2, &paths2, &context2);
        assert_eq!(calls, 0);
        assert!(
            matches!(outcome, RuntimeOutcome::Finished { .. }),
            "{outcome:?}"
        );
        let cleared = work_retry::read(&context2.journal, &id2).unwrap().unwrap();
        assert!(!cleared.held, "successful retry must clear the hold");
        let detected =
            solstone_core_facets::read_detected_entities(&context2.journal, "work", "20260101")
                .unwrap();
        assert_eq!(detected.len(), 1);
        assert_eq!(detected[0]["name"], "Ada Lovelace");
    }

    fn run_with_output_absent_hook<T>(
        mut callback: impl FnMut(OutputAbsentHookStage) + 'static,
        op: impl FnOnce() -> T,
    ) -> (T, usize, usize) {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                TEST_OUTPUT_ABSENT_HOOK.with(|slot| *slot.borrow_mut() = None);
            }
        }
        let seg_hits = std::sync::Arc::new(AtomicUsize::new(0));
        let tal_hits = std::sync::Arc::new(AtomicUsize::new(0));
        let seg_counter = seg_hits.clone();
        let tal_counter = tal_hits.clone();
        TEST_OUTPUT_ABSENT_HOOK.with(|slot| {
            assert!(slot.borrow().is_none(), "output_absent hook already active");
            *slot.borrow_mut() = Some(Box::new(move |stage| {
                match stage {
                    OutputAbsentHookStage::AfterSegmentList => {
                        seg_counter.fetch_add(1, Ordering::SeqCst);
                    }
                    OutputAbsentHookStage::AfterTalentsList => {
                        tal_counter.fetch_add(1, Ordering::SeqCst);
                    }
                }
                callback(stage);
            }));
        });
        let _reset = Reset;
        let out = op();
        (
            out,
            seg_hits.load(Ordering::SeqCst),
            tal_hits.load(Ordering::SeqCst),
        )
    }

    fn resolve_fixture_segment(context: &ExecutionContext, stream: &str) -> Segment {
        Segment::resolve_exact(&context.journal, "20260101", stream, "090000_60")
            .unwrap()
            .unwrap()
    }

    #[test]
    fn glow_inventory_preserves_prior_detection() {
        let name = "entities:detection";
        let (_root, _paths, context, request) = fixture(name, "notes");
        let segment = resolve_fixture_segment(&context, "notes");
        solstone_core_segment::glow::populate_media_entries(segment.path());
        let absent = || output_absent(&context.journal, &segment, &request, name);
        assert_eq!(absent(), Ok(true));
        fs::write(
            segment.path().join("talents/_entities_detection.json"),
            "{}",
        )
        .unwrap();
        assert_eq!(absent(), Ok(false));
    }

    #[test]
    fn output_absent_tolerates_benign_concurrent_sibling_churn_across_windows() {
        for (name, stream, prior_file) in [
            ("entities:detection", "notes", "_entities_detection.json"),
            (
                "entities:detection",
                solstone_core_journal_io::DEFAULT_STREAM,
                "_entities_detection.json",
            ),
            ("documents", "notes", "documents.json"),
            (
                "documents",
                solstone_core_journal_io::DEFAULT_STREAM,
                "documents.json",
            ),
            ("screen", "notes", "screen.json"),
            (
                "screen",
                solstone_core_journal_io::DEFAULT_STREAM,
                "screen.json",
            ),
        ] {
            for has_prior in [false, true] {
                // Window 1: after_segment_list — events.jsonl append, unrelated segment file,
                // and sibling write inside talents/ (which bumps talents/ directory mtime).
                let (_root, _paths, context, request) = fixture(name, stream);
                let segment = resolve_fixture_segment(&context, stream);
                let talents = segment.path().join("talents");
                if has_prior {
                    fs::write(talents.join(prior_file), b"{}").unwrap();
                }
                let seg_path = segment.path().to_path_buf();
                let mut seg_fired = false;
                let mut tal_fired = false;
                let result = output_absent_with_hooks(
                    &context.journal,
                    &segment,
                    &request,
                    name,
                    || {
                        seg_fired = true;
                        fs::write(
                            seg_path.join("events.jsonl"),
                            b"{\"event\":\"talent_started\"}\n",
                        )
                        .unwrap();
                        fs::write(seg_path.join(".depict.tmp"), b"scratch").unwrap();
                        fs::write(talents.join("publication.json"), b"{\"ok\":true}").unwrap();
                    },
                    || {
                        tal_fired = true;
                    },
                );
                assert!(seg_fired && tal_fired, "{name}/{stream}/{has_prior}");
                assert_eq!(result, Ok(!has_prior), "{name}/{stream}/{has_prior}");

                // Window 2a: after_talents_list — in-place modification (different byte length)
                // of an existing sibling file in talents/ (talents/ dir mtime stays unchanged,
                // isolating talents/ pass-2 narrowing).
                let (_root, _paths, context, request) = fixture(name, stream);
                let segment = resolve_fixture_segment(&context, stream);
                let talents = segment.path().join("talents");
                let existing_sibling = talents.join("publication.json");
                fs::write(&existing_sibling, b"v1").unwrap();
                if has_prior {
                    fs::write(talents.join(prior_file), b"{}").unwrap();
                }
                let mut seg_fired = false;
                let mut tal_fired = false;
                let result = output_absent_with_hooks(
                    &context.journal,
                    &segment,
                    &request,
                    name,
                    || {
                        seg_fired = true;
                    },
                    || {
                        tal_fired = true;
                        fs::write(&existing_sibling, b"v2-longer-sibling-payload").unwrap();
                    },
                );
                assert!(seg_fired && tal_fired, "{name}/{stream}/{has_prior}");
                assert_eq!(result, Ok(!has_prior), "{name}/{stream}/{has_prior}");

                // Window 2b: after_talents_list — create/replace/remove sibling files in talents/
                // alongside appending events.jsonl.
                let (_root, _paths, context, request) = fixture(name, stream);
                let segment = resolve_fixture_segment(&context, stream);
                let talents = segment.path().join("talents");
                let removable_sibling = talents.join("activity.md.display.lock");
                fs::write(&removable_sibling, b"lock").unwrap();
                if has_prior {
                    fs::write(talents.join(prior_file), b"{}").unwrap();
                }
                let seg_path = segment.path().to_path_buf();
                let mut seg_fired = false;
                let mut tal_fired = false;
                let result = output_absent_with_hooks(
                    &context.journal,
                    &segment,
                    &request,
                    name,
                    || {
                        seg_fired = true;
                    },
                    || {
                        tal_fired = true;
                        fs::write(
                            seg_path.join("events.jsonl"),
                            b"{\"event\":\"talent_finished\"}\n",
                        )
                        .unwrap();
                        fs::remove_file(&removable_sibling).unwrap();
                        let sibling_name = if name == "documents" {
                            "publication.json"
                        } else {
                            "documents.json"
                        };
                        let sibling_tmp = talents.join(format!(".{sibling_name}.tmp"));
                        fs::write(&sibling_tmp, b"{\"tmp\":true}").unwrap();
                        fs::rename(&sibling_tmp, talents.join(sibling_name)).unwrap();
                    },
                );
                assert!(seg_fired && tal_fired, "{name}/{stream}/{has_prior}");
                assert_eq!(result, Ok(!has_prior), "{name}/{stream}/{has_prior}");
            }
        }
    }

    #[test]
    fn entities_detection_run_skips_cleanly_without_hold_under_concurrent_segment_churn() {
        use solstone_core_system::work_retry;

        let (_root, paths, context, request) = fixture("entities:detection", "notes");
        let segment = resolve_fixture_segment(&context, "notes");
        let seg_path = segment.path().to_path_buf();
        let talents = seg_path.join("talents");
        let existing_sibling = talents.join("publication.json");
        fs::write(&existing_sibling, b"v0").unwrap();
        let tick = std::sync::Arc::new(AtomicUsize::new(0));
        let tick_for_hook = tick.clone();

        let ((outcome, _events, calls), seg_hits, tal_hits) = run_with_output_absent_hook(
            move |stage| {
                let n = tick_for_hook.fetch_add(1, Ordering::SeqCst) + 1;
                match stage {
                    OutputAbsentHookStage::AfterSegmentList => {
                        let events = seg_path.join("events.jsonl");
                        let mut body = fs::read_to_string(&events).unwrap_or_default();
                        body.push_str(&format!("{{\"event\":\"talent_started\",\"n\":{n}}}\n"));
                        fs::write(&events, body).unwrap();
                        fs::write(
                            talents.join(format!("sibling_{n}.json")),
                            format!("{{\"n\":{n}}}"),
                        )
                        .unwrap();
                    }
                    OutputAbsentHookStage::AfterTalentsList => {
                        fs::write(
                            &existing_sibling,
                            format!("updated-sibling-payload-{n}-{}", "x".repeat(n * 4)),
                        )
                        .unwrap();
                    }
                }
            },
            || run(&request, &paths, &context),
        );

        // execute_request invokes output_absent during prepare and validate_skip.
        assert_eq!(
            seg_hits, 2,
            "expected output_absent segment hook on both passes"
        );
        assert_eq!(
            tal_hits, 2,
            "expected output_absent talents hook on both passes"
        );
        assert_eq!(calls, 0);
        assert!(
            matches!(
                outcome,
                RuntimeOutcome::Skipped { .. } | RuntimeOutcome::PrepareSkipped { .. }
            ),
            "expected clean skip under benign concurrent churn, got {outcome:?}"
        );
        let unit: work_retry::Unit = serde_json::from_value(request["_work_unit"].clone()).unwrap();
        assert_eq!(
            work_retry::read(&context.journal, &unit.id().unwrap()).unwrap(),
            None,
            "clean skip under benign concurrent churn must not write a work_retry hold"
        );
    }

    #[test]
    fn output_absent_refuses_adversarial_mutations_in_both_windows() {
        // --- AfterSegmentList adversarial window ---
        // 1. Replacing <segment>/ fails closed.
        {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let seg_path = segment.path().to_path_buf();
            let mut fired = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {
                    fired = true;
                    let moved = seg_path.with_file_name("moved_segment");
                    fs::rename(&seg_path, &moved).unwrap();
                    fs::create_dir(&seg_path).unwrap();
                },
                || {},
            );
            assert!(fired);
            assert!(result.is_err());
        }

        // 2. Replacing <segment>/talents/ with a new directory inode fails closed.
        {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let seg_path = segment.path().to_path_buf();
            let talents = seg_path.join("talents");
            let mut fired = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {
                    fired = true;
                    fs::rename(&talents, seg_path.join("moved_talents")).unwrap();
                    fs::create_dir(&talents).unwrap();
                },
                || {},
            );
            assert!(fired);
            assert!(result.is_err());
        }

        // 3. Creating <segment>/talents/ when absent on pass 1 fails closed.
        {
            let (_root, _paths, context, request) = fixture("documents", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let talents = segment.path().join("talents");
            fs::remove_dir_all(&talents).unwrap();
            let mut fired = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "documents",
                || {
                    fired = true;
                    fs::create_dir(&talents).unwrap();
                },
                || {},
            );
            assert!(fired);
            assert!(result.is_err());
        }

        // 4. Non-canonical talents alias in AfterSegmentList: coexisting `talent\u{017f}` (case-sensitive FS; the same entry as `talents` on APFS),
        //    in-place rename `talents` -> `TALENTS` (all FS), and coexisting `TALENTS` (case-sensitive FS).
        for mode in ["long_s", "rename_upper", "coexist_upper"] {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let seg_path = segment.path().to_path_buf();
            let talents = seg_path.join("talents");
            let mut fired = false;
            let mut skipped_case_insensitive = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {
                    fired = true;
                    match mode {
                        "long_s" => match fs::create_dir(seg_path.join("talent\u{017f}")) {
                            Ok(()) => {}
                            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                                skipped_case_insensitive = true;
                            }
                            Err(error) => panic!("{error}"),
                        },
                        "rename_upper" => fs::rename(&talents, seg_path.join("TALENTS")).unwrap(),
                        "coexist_upper" => match fs::create_dir(seg_path.join("TALENTS")) {
                            Ok(()) => {}
                            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                                skipped_case_insensitive = true;
                            }
                            Err(error) => panic!("{error}"),
                        },
                        _ => unreachable!(),
                    }
                },
                || {},
            );
            assert!(fired, "{mode}");
            if !skipped_case_insensitive {
                assert!(result.is_err(), "{mode}: expected Err, got {result:?}");
            }
        }

        // 5. Exceeding >1024 unrelated entries in <segment>/ during AfterSegmentList fails closed.
        {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let seg_path = segment.path().to_path_buf();
            let mut fired = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {
                    fired = true;
                    for idx in 0..1026 {
                        fs::write(seg_path.join(format!("pad_{idx:04}.txt")), b"x").unwrap();
                    }
                },
                || {},
            );
            assert!(fired);
            assert!(result.is_err());
        }

        // --- AfterTalentsList adversarial window ---
        // 6. Creating this talent's own prior output fails closed.
        for (name, created) in [
            ("entities:detection", "_entities_detection.json"),
            ("entities:detection", "DETECTION_OUTCOME.JSON"),
            ("documents", "documents.json"),
            ("screen", "screen.json.lock"),
        ] {
            let (_root, _paths, context, request) = fixture(name, "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let talents = segment.path().join("talents");
            let mut fired = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                name,
                || {},
                || {
                    fired = true;
                    fs::write(talents.join(created), b"{}").unwrap();
                },
            );
            assert!(fired, "{name}/{created}");
            assert!(result.is_err(), "{name}/{created}: {result:?}");
        }

        // 7. Deleting or modifying (different byte length) an existing prior output fails closed.
        for modify in [false, true] {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let prior = segment.path().join("talents/_entities_detection.json");
            fs::write(&prior, b"v1").unwrap();
            let mut fired = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {},
                || {
                    fired = true;
                    if modify {
                        fs::write(&prior, b"v2-longer-prior-output").unwrap();
                    } else {
                        fs::remove_file(&prior).unwrap();
                    }
                },
            );
            assert!(fired, "modify={modify}");
            assert!(result.is_err(), "modify={modify}: {result:?}");
        }

        // 8. Replacing <segment>/ or <segment>/talents/ during AfterTalentsList fails closed.
        for replace_segment in [true, false] {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let seg_path = segment.path().to_path_buf();
            let talents = seg_path.join("talents");
            let mut fired = false;
            let mut prevented_by_os = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {},
                || {
                    fired = true;
                    if replace_segment {
                        let moved = seg_path.with_file_name("moved_seg_2");
                        match fs::rename(&seg_path, &moved) {
                            Ok(()) => fs::create_dir(&seg_path).unwrap(),
                            // Windows NTFS forbids renaming an ancestor while a live handle
                            // stays open on descendant `talents/`.
                            Err(error)
                                if cfg!(windows)
                                    && error.kind() == std::io::ErrorKind::PermissionDenied =>
                            {
                                prevented_by_os = true;
                            }
                            Err(error) => panic!("{error}"),
                        }
                    } else {
                        fs::rename(&talents, seg_path.join("moved_talents")).unwrap();
                        fs::create_dir(&talents).unwrap();
                    }
                },
            );
            assert!(fired, "replace_segment={replace_segment}");
            if !prevented_by_os {
                assert!(result.is_err(), "replace_segment={replace_segment}");
            }
        }

        // 9. Non-canonical talents alias in AfterTalentsList fails closed across all platforms.
        for mode in ["long_s", "rename_upper", "coexist_upper"] {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let seg_path = segment.path().to_path_buf();
            let talents = seg_path.join("talents");
            let mut fired = false;
            let mut skipped_case_insensitive = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {},
                || {
                    fired = true;
                    match mode {
                        "long_s" => match fs::create_dir(seg_path.join("talent\u{017f}")) {
                            Ok(()) => {}
                            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                                skipped_case_insensitive = true;
                            }
                            Err(error) => panic!("{error}"),
                        },
                        "rename_upper" => fs::rename(&talents, seg_path.join("TALENTS")).unwrap(),
                        "coexist_upper" => match fs::create_dir(seg_path.join("TALENTS")) {
                            Ok(()) => {}
                            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                                skipped_case_insensitive = true;
                            }
                            Err(error) => panic!("{error}"),
                        },
                        _ => unreachable!(),
                    }
                },
            );
            assert!(fired, "{mode}");
            if !skipped_case_insensitive {
                assert!(result.is_err(), "{mode}: expected Err, got {result:?}");
            }
        }

        // 10. Exceeding >1024 unrelated entries in <segment>/ or <segment>/talents/ during AfterTalentsList.
        for in_talents in [false, true] {
            let (_root, _paths, context, request) = fixture("entities:detection", "notes");
            let segment = resolve_fixture_segment(&context, "notes");
            let target_dir = if in_talents {
                segment.path().join("talents")
            } else {
                segment.path().to_path_buf()
            };
            let mut fired = false;
            let result = output_absent_with_hooks(
                &context.journal,
                &segment,
                &request,
                "entities:detection",
                || {},
                || {
                    fired = true;
                    for idx in 0..1026 {
                        fs::write(target_dir.join(format!("pad_{idx:04}.txt")), b"x").unwrap();
                    }
                },
            );
            assert!(fired, "in_talents={in_talents}");
            assert!(result.is_err(), "in_talents={in_talents}");
        }

        // 11. Non-UTF-8 entries added during AfterSegmentList or AfterTalentsList (Unix).
        #[cfg(unix)]
        {
            use std::ffi::OsStr;
            use std::os::unix::ffi::OsStrExt;
            let invalid = OsStr::from_bytes(b"bad\xff");
            for (stage, in_talents) in [(0, false), (1, false), (1, true)] {
                let (_root, _paths, context, request) = fixture("entities:detection", "notes");
                let segment = resolve_fixture_segment(&context, "notes");
                let target_dir = if in_talents {
                    segment.path().join("talents")
                } else {
                    segment.path().to_path_buf()
                };
                let mut fired = false;
                let mut skipped_apfs = false;
                let plant = || {
                    fired = true;
                    match fs::write(target_dir.join(invalid), b"x") {
                        Ok(()) => {}
                        Err(error)
                            if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) =>
                        {
                            skipped_apfs = true;
                        }
                        Err(error) => panic!("{error}"),
                    }
                };
                let result = if stage == 0 {
                    output_absent_with_hooks(
                        &context.journal,
                        &segment,
                        &request,
                        "entities:detection",
                        plant,
                        || {},
                    )
                } else {
                    output_absent_with_hooks(
                        &context.journal,
                        &segment,
                        &request,
                        "entities:detection",
                        || {},
                        plant,
                    )
                };
                assert!(fired, "stage={stage} in_talents={in_talents}");
                if !skipped_apfs {
                    assert!(
                        result.is_err(),
                        "stage={stage} in_talents={in_talents}: {result:?}"
                    );
                }
            }
        }
    }
}
