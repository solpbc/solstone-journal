// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Direct, backend-agnostic runners for two-stage daily Experience detection
//! (`run_detect_day`) and Experience composition with 1-shot corrective
//! retry (`run_compose_experience`). Shared by `solstone journal experiences`,
//! `journal think --experience`, and tests.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_facets::{ExperienceRecord, apply_partly_composed_experience, get_experience};
use solstone_core_generate::{ContentPart, GenerateExecutor, GenerateRequest, GenerateResponse};
use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
use solstone_core_talent_config::TalentConfig;

use super::compose::{
    ComposeAudit, ComposeDraft, apply_deterministic_repair_for_language, build_composer_packet,
    build_corrective_retry_suffix,
};
use super::detect::{
    DetectedCandidate, Stage1AAudit, Stage1ACandidateFile, Stage1BAudit,
    candidates_to_upsert_inputs, postprocess_stage1a_facet, postprocess_stage1b_verdicts,
    render_stage1a_facet_digest, render_stage1b_arbitration_packet, replace_detected_experiences,
    stage1a_candidate_path,
};
use super::prefilter::load_day_multi_facet_pool;

/// Outcome of `run_detect_day`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DetectDayResult {
    pub day: String,
    pub facets_scanned: Vec<String>,
    pub stage1a_candidates: usize,
    pub stage1a_audits: Vec<(String, Stage1AAudit)>,
    pub stage1b_audit: Option<Stage1BAudit>,
    /// Experiences this run created or changed.
    pub committed: Vec<CommittedExperienceRef>,
    /// Existing Experiences that already held a kept candidate whole; nothing was written.
    #[serde(default)]
    pub already_current: Vec<CommittedExperienceRef>,
    /// Kept candidates of which nothing was written and no Experience detection may grow
    /// holds whole (a muted Experience, an owner hold or exclusion, an Experience the owner
    /// edited or shared, or the cross-midnight guard). A candidate only partly kept out is in
    /// `committed`.
    #[serde(default)]
    pub withheld: usize,
    pub composed: Vec<ComposeRunResult>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compose_errors: Vec<String>,
}

/// Summary of one detected Experience persisted by `run_detect_day`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CommittedExperienceRef {
    pub primary_facet: String,
    pub anchor_day: String,
    pub id: String,
    pub path: String,
}

/// Outcome of `run_compose_experience`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ComposeRunResult {
    pub primary_facet: String,
    pub anchor_day: String,
    pub id: String,
    pub retried: bool,
    pub repaired: bool,
    pub audit: ComposeAudit,
    pub experience: ExperienceRecord,
}

fn load_named_talent(
    talent_root: &Path,
    apps_root: &Path,
    name: &str,
) -> Result<(TalentConfig, Value), String> {
    let configs = solstone_core_talent_config::discover(talent_root, apps_root)
        .map_err(|e| format!("discover talents: {e}"))?;
    let cfg = configs.into_iter().find(|c| c.key == name).ok_or_else(|| {
        format!(
            "shipped talent `{name}` not found under {}",
            talent_root.display()
        )
    })?;
    let schema_name = cfg
        .metadata
        .get("schema")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("talent `{name}` missing schema declaration"))?;
    let schema_path = talent_root.join(schema_name);
    let schema_text = fs::read_to_string(&schema_path)
        .map_err(|e| format!("read schema {}: {e}", schema_path.display()))?;
    let schema: Value = serde_json::from_str(&schema_text)
        .map_err(|e| format!("parse schema {}: {e}", schema_path.display()))?;
    Ok((cfg, schema))
}

const CANCELLED: &str = "generate cancelled";

fn call_json_generate(
    generate: &dyn GenerateExecutor,
    talent: &str,
    prompt_body: &str,
    schema: &Value,
    temperature: f64,
    max_output_tokens: u32,
) -> Result<Value, String> {
    let req = GenerateRequest {
        id: None,
        // The step's own name, as the supervisor's runs log it.
        context: talent.to_owned(),
        contents: vec![ContentPart::Text {
            text: prompt_body.to_owned(),
        }],
        overflow_text: None,
        system_instruction: None,
        temperature,
        max_output_tokens: u64::from(max_output_tokens),
        timeout_s: None,
        json_output: true,
        json_schema: Some(schema.clone()),
        attempt_index: 0,
        exclusive_admission: false,
        transport_retries: None,
    };
    let resp = generate
        .execute(&req)
        .map_err(|e| format!("generate failed: {e}"))?;
    let text = match resp {
        GenerateResponse::Generated(ok) => ok.text,
        GenerateResponse::Refused(refused) => {
            let code = refused
                .reason_code
                .as_ref()
                .map(|c| c.as_wire())
                .unwrap_or("unknown");
            return Err(format!("generate refused ({code}): {}", refused.detail));
        }
        GenerateResponse::Cancelled => return Err(CANCELLED.to_owned()),
    };
    parse_json_lenient(&text)
}

fn parse_json_lenient(raw: &str) -> Result<Value, String> {
    let trimmed = raw.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Ok(v);
    }
    // Strip accidental markdown fence if a backend ignored strict JSON mode.
    if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest.split_once('\n').map(|(_, body)| body).unwrap_or(rest);
        let unwrapped = after_lang
            .trim_end()
            .strip_suffix("```")
            .unwrap_or(after_lang)
            .trim();
        if let Ok(v) = serde_json::from_str::<Value>(unwrapped) {
            return Ok(v);
        }
    }
    if let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}'))
        && start < end
        && let Ok(v) = serde_json::from_str::<Value>(&trimmed[start..=end])
    {
        return Ok(v);
    }
    Err(format!(
        "model did not return valid JSON (len={}): {}",
        trimmed.len(),
        super::prefilter::truncate_chars(trimmed, 160)
    ))
}

/// Run the full two-stage daily Experience detector (`experiences_detect_facet`
/// Stage 1A per active facet -> solo pre-gate & gap/shift splitting ->
/// `experiences_detect` Stage 1B -> commit + `OwnerAsk`), and optionally compose immediately.
pub fn run_detect_day(
    journal: &Path,
    day: &str,
    facets_filter: Option<&[String]>,
    compose_after: bool,
    generate: &dyn GenerateExecutor,
    talent_root: &Path,
    apps_root: &Path,
) -> Result<DetectDayResult, String> {
    let (cfg_1a, schema_1a) =
        load_named_talent(talent_root, apps_root, "experiences_detect_facet")?;
    let (cfg_1b, schema_1b) = load_named_talent(talent_root, apps_root, "experiences_detect")?;

    let temp_1a = cfg_1a
        .metadata
        .get("temperature")
        .and_then(Value::as_f64)
        .unwrap_or(0.2);
    let temp_1b = cfg_1b
        .metadata
        .get("temperature")
        .and_then(Value::as_f64)
        .unwrap_or(0.1);
    let max_out_1a = cfg_1a
        .metadata
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(3072);
    let max_out_1b = cfg_1b
        .metadata
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(2560);

    let overhead_1a = solstone_core_tokens::count(&cfg_1a.body)
        .saturating_add(solstone_core_tokens::count(&schema_1a.to_string()))
        .saturating_add(512);
    let overhead_1b = solstone_core_tokens::count(&cfg_1b.body)
        .saturating_add(solstone_core_tokens::count(&schema_1b.to_string()))
        .saturating_add(512);

    let pool = load_day_multi_facet_pool(journal, day, facets_filter)?;
    let facets_scanned: Vec<String> = pool.facets.keys().cloned().collect();
    let mut all_candidates: Vec<DetectedCandidate> = Vec::new();
    let mut stage1a_audits = Vec::new();

    for facet in &facets_scanned {
        let Some((digest, _)) = render_stage1a_facet_digest(
            &pool,
            facet,
            &pool.open_prev_experiences,
            max_out_1a,
            overhead_1a,
        ) else {
            continue;
        };
        let prompt = cfg_1a.body.replace("$facet_digest", &digest);
        let raw = call_json_generate(
            generate,
            "experiences_detect_facet",
            &prompt,
            &schema_1a,
            temp_1a,
            max_out_1a,
        )
        .map_err(|e| format!("experiences_detect_facet {facet}: {e}"))?;
        // Only a real answer counts as "found nothing": an empty answer
        // replaces the facet's untouched automatic Experiences.
        if !raw.get("experiences").is_some_and(Value::is_array) {
            return Err(format!(
                "experiences_detect_facet {facet}: answer has no experiences array"
            ));
        }
        let (cands, audit) = postprocess_stage1a_facet(&raw, &pool, facet);

        // Persist Stage 1A intermediate artifact under chronicle/<day>/health/experience-candidates/<facet>.json.
        let cand_path = stage1a_candidate_path(journal, day, facet)?;
        if let Some(parent) = cand_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let envelope = Stage1ACandidateFile {
            version: 1,
            day: day.to_owned(),
            facet: facet.clone(),
            candidates: cands.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec_pretty(&envelope) {
            let mut out = bytes;
            out.push(b'\n');
            let _ = atomic_replace(&cand_path, &out, AtomicWriteOptions { mode: Some(0o600) });
        }

        stage1a_audits.push((facet.clone(), audit));
        all_candidates.extend(cands);
    }

    let stage1a_candidates = all_candidates.len();
    let examined_facets: Vec<String> = stage1a_audits.iter().map(|(f, _)| f.clone()).collect();
    if all_candidates.is_empty() {
        // Stage 1A examined these facets and found nothing: that result
        // replaces their untouched automatic Experiences, as an all-rejecting
        // Stage 1B does below.
        if !examined_facets.is_empty() {
            let now_iso = solstone_core_time::utc_z(
                jiff::Timestamp::now(),
                solstone_core_time::Precision::Secs,
            );
            replace_detected_experiences(journal, day, &examined_facets, &[], &now_iso)?;
        }
        return Ok(DetectDayResult {
            day: day.to_owned(),
            facets_scanned,
            stage1a_candidates: 0,
            stage1a_audits,
            stage1b_audit: None,
            committed: Vec::new(),
            already_current: Vec::new(),
            withheld: 0,
            composed: Vec::new(),
            compose_errors: Vec::new(),
        });
    }

    all_candidates.sort_by(|a, b| {
        a.started_at
            .cmp(&b.started_at)
            .then_with(|| a.primary_facet.cmp(&b.primary_facet))
            .then_with(|| a.title_hint.cmp(&b.title_hint))
    });
    let packet_1b =
        render_stage1b_arbitration_packet(&pool, &mut all_candidates, max_out_1b, overhead_1b);
    let prompt_1b = cfg_1b.body.replace("$candidates_packet", &packet_1b);
    let raw_1b = call_json_generate(
        generate,
        "experiences_detect",
        &prompt_1b,
        &schema_1b,
        temp_1b,
        max_out_1b,
    )
    .map_err(|e| format!("experiences_detect: {e}"))?;
    if !raw_1b.get("verdicts").is_some_and(Value::is_array) {
        return Err("experiences_detect: answer has no verdicts array".to_owned());
    }
    let (accepted, stage1b_audit) = postprocess_stage1b_verdicts(&raw_1b, &all_candidates);

    let now_iso =
        solstone_core_time::utc_z(jiff::Timestamp::now(), solstone_core_time::Precision::Secs);
    let upsert_inputs = candidates_to_upsert_inputs(&accepted);
    let applied =
        replace_detected_experiences(journal, day, &examined_facets, &upsert_inputs, &now_iso)?;
    let to_refs = |rows: Vec<(String, String, String, String)>| -> Vec<CommittedExperienceRef> {
        rows.into_iter()
            .map(
                |(primary_facet, anchor_day, id, path)| CommittedExperienceRef {
                    primary_facet,
                    anchor_day,
                    id,
                    path,
                },
            )
            .collect()
    };
    let committed = to_refs(applied.written);
    let already_current = to_refs(applied.current);

    let mut composed = Vec::new();
    let mut compose_errors = Vec::new();
    if compose_after {
        for item in &committed {
            match run_compose_experience(
                journal,
                &item.primary_facet,
                &item.anchor_day,
                &item.id,
                generate,
                talent_root,
                apps_root,
            ) {
                Ok(res) => composed.push(res),
                Err(err) => compose_errors.push(format!(
                    "{}/{}/{}: {err}",
                    item.primary_facet, item.anchor_day, item.id
                )),
            }
        }
    }

    Ok(DetectDayResult {
        day: day.to_owned(),
        facets_scanned,
        stage1a_candidates,
        stage1a_audits,
        stage1b_audit: Some(stage1b_audit),
        committed,
        already_current,
        withheld: applied.withheld,
        composed,
        compose_errors,
    })
}

/// Run the Experience Composer (`experience_compose`) for one Experience with
/// grounded locations, clamped moment timestamps, humanized channels, hard
/// deterministic post-hooks, 1-shot corrective retry, and durable commit respecting `owner_holds`.
///
/// Only an answer with everything that saving it would replace is used. Without one this is
/// an error, and the Experience stays as it was.
pub fn run_compose_experience(
    journal: &Path,
    facet: &str,
    anchor_day: &str,
    exp_id: &str,
    generate: &dyn GenerateExecutor,
    talent_root: &Path,
    apps_root: &Path,
) -> Result<ComposeRunResult, String> {
    let experience = get_experience(journal, facet, anchor_day, exp_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("experience not found: {facet}/{anchor_day}/{exp_id}"))?;
    if experience.hidden {
        return Err(format!("experience is muted: {exp_id}"));
    }

    let (cfg, schema) = load_named_talent(talent_root, apps_root, "experience_compose")?;
    let temp = cfg
        .metadata
        .get("temperature")
        .and_then(Value::as_f64)
        .unwrap_or(0.2);
    let max_out = cfg
        .metadata
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(4096);
    let overhead = solstone_core_tokens::count(&cfg.body)
        .saturating_add(solstone_core_tokens::count(&schema.to_string()))
        .saturating_add(768);

    let packet = build_composer_packet(journal, &experience, max_out, overhead)?;
    if packet.act_entries.is_empty() {
        return Err(format!(
            "experience {exp_id} has no live constituent activities to compose"
        ));
    }

    let base_prompt = cfg.body.replace("$experience_packet", &packet.prompt_text);
    let raw_1 = call_json_generate(
        generate,
        "experience_compose",
        &base_prompt,
        &schema,
        temp,
        max_out,
    )?;
    let mut draft = ComposeDraft::read(&raw_1, &packet);

    let retried = draft.audit.needs_retry;
    if retried {
        let retry_prompt = format!(
            "{}{}",
            base_prompt,
            build_corrective_retry_suffix(&draft.audit, &packet.owner.preferred)
        );
        match call_json_generate(
            generate,
            "experience_compose",
            &retry_prompt,
            &schema,
            0.1,
            max_out,
        ) {
            Ok(raw_2) => {
                let corrected = ComposeDraft::read(&raw_2, &packet);
                if draft.gives_way_to(&corrected) {
                    draft = corrected;
                }
            }
            Err(error) if error == CANCELLED => return Err(error),
            // The first answer is still there to use.
            Err(_) => {}
        }
    }
    if !draft.complete {
        return Err(
            "experience_compose: the answer was incomplete, so it wasn't saved. \
             recompose the experience to try again"
                .to_owned(),
        );
    }
    let ComposeDraft {
        mut composed,
        audit,
        ..
    } = draft;

    let mut repaired = false;
    if audit.needs_retry {
        let before = composed.clone();
        apply_deterministic_repair_for_language(
            &mut composed,
            &packet.owner.preferred,
            packet.output_language.as_deref(),
        );
        repaired = composed != before;
    }

    let now_iso =
        solstone_core_time::utc_z(jiff::Timestamp::now(), solstone_core_time::Precision::Secs);
    let updated =
        apply_partly_composed_experience(journal, &experience, &packet.rewrite, composed, &now_iso)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("experience changed while it was being composed: {exp_id}"))?;

    Ok(ComposeRunResult {
        primary_facet: updated.primary_facet.clone(),
        anchor_day: updated.anchor_day.clone(),
        id: updated.id.clone(),
        retried,
        repaired,
        audit,
        experience: updated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use solstone_core_format::content::experiences::ActivityRef;
    use solstone_core_generate::{ClientError, GeneratedResponse};
    use std::path::PathBuf;

    const DAY: &str = "20260704";

    struct Answer(&'static str);

    impl GenerateExecutor for Answer {
        fn execute(&self, _: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text: self.0.to_owned(),
                model: "invented-model".to_owned(),
                usage: json!({}),
                finish_reason: "stop".to_owned(),
                thinking: None,
                schema_validation: None,
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: Vec::new(),
            })))
        }
    }

    /// Answers from a fixed script in call order; past its end, refuses at the output ceiling.
    struct Script(std::sync::atomic::AtomicUsize, &'static [&'static str]);

    impl GenerateExecutor for Script {
        fn execute(&self, req: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            let n = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            match self.1.get(n) {
                Some(text) => Answer(text).execute(req),
                None => Ok(GenerateResponse::Refused(
                    solstone_core_generate::RefusedResponse {
                        id: None,
                        reason: solstone_core_generate::RefusalReason::IncompleteJson,
                        reason_code: Some(solstone_core_generate::ReasonCodeValue::Known(
                            solstone_core_generate::ReasonCode::new("incomplete_json_length")
                                .unwrap(),
                        )),
                        retryable: false,
                        blocking: false,
                        reset_at_ms: None,
                        provider: None,
                        detail: "the model reached its output ceiling".to_owned(),
                    },
                )),
            }
        }
    }

    /// Records each call's context, then answers as the script it wraps.
    struct Recording<'a>(&'a Script, std::sync::Mutex<Vec<String>>);

    impl GenerateExecutor for Recording<'_> {
        fn execute(&self, req: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            self.1.lock().unwrap().push(req.context.clone());
            self.0.execute(req)
        }
    }

    fn payload(part: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../payload/solstone")
            .join(part)
    }

    /// One facet with four calls, all held by one untouched automatic Experience.
    fn journal_with_whole_day() -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let mut lines = String::new();
        for i in 0..4 {
            let row = json!({
                "id": format!("call-{i}"), "activity": "call", "stream": "mobile",
                "segments": [format!("12{i:02}00_60")],
                "description": "A call about the quarterly plan.",
            });
            lines.push_str(&row.to_string());
            lines.push('\n');
        }
        let activities = root.join("facets/work/activities");
        fs::create_dir_all(&activities).unwrap();
        fs::write(activities.join(format!("{DAY}.jsonl")), lines).unwrap();
        let id = solstone_core_facets::upsert_detected_experience(
            root,
            "work",
            DAY,
            None,
            "Whole day",
            None,
            (0..4)
                .map(|i| ActivityRef {
                    day: DAY.to_owned(),
                    stream: "mobile".to_owned(),
                    id: format!("call-{i}"),
                    facet: None,
                })
                .collect(),
            "2026-07-04T12:00:00",
            "2026-07-04T12:04:00",
            "2026-07-04T23:00:00Z",
        )
        .unwrap()
        .unwrap()
        .id;
        (dir, id)
    }

    fn detect(root: &Path, answer: &'static str) -> Result<DetectDayResult, String> {
        run_detect_day(
            root,
            DAY,
            None,
            false,
            &Answer(answer),
            &payload("talent"),
            &payload("apps"),
        )
    }

    fn ids(root: &Path) -> Vec<String> {
        solstone_core_facets::load_experiences(root, "work", DAY, true)
            .unwrap()
            .into_iter()
            .map(|row| row.id)
            .collect()
    }

    #[test]
    fn an_empty_answer_replaces_the_untouched_whole_day() {
        let (dir, whole_day) = journal_with_whole_day();
        assert_eq!(ids(dir.path()), vec![whole_day]);
        let result = detect(dir.path(), r#"{"experiences": []}"#).unwrap();
        assert_eq!(result.stage1a_candidates, 0);
        assert_eq!(result.stage1a_audits.len(), 1, "the facet was examined");
        assert!(ids(dir.path()).is_empty());
    }

    #[test]
    fn an_empty_answer_counts_even_when_its_candidate_file_cannot_be_saved() {
        let (dir, whole_day) = journal_with_whole_day();
        assert_eq!(ids(dir.path()), vec![whole_day]);
        let in_the_way = stage1a_candidate_path(dir.path(), DAY, "work").unwrap();
        fs::create_dir_all(in_the_way.join("folder")).unwrap();
        detect(dir.path(), r#"{"experiences": []}"#).unwrap();
        assert!(in_the_way.is_dir());
        assert!(ids(dir.path()).is_empty());
    }

    #[test]
    fn a_malformed_answer_is_an_error_and_changes_nothing() {
        let (dir, whole_day) = journal_with_whole_day();
        assert!(detect(dir.path(), "{}").is_err());
        assert_eq!(ids(dir.path()), vec![whole_day]);
    }

    fn detect_with(
        root: &Path,
        script: &'static [&'static str],
    ) -> Result<DetectDayResult, String> {
        run_detect_day(
            root,
            DAY,
            None,
            false,
            &Script(Default::default(), script),
            &payload("talent"),
            &payload("apps"),
        )
    }

    #[test]
    fn a_rerun_that_finds_the_same_experience_reports_it_already_in_place() {
        const FOUND: &str = r#"{"experiences": [{"topic_anchor": "quarterly plan", "title_hint": "Quarterly plan calls", "category": "meeting_or_call", "extends_experience_id": null, "activity_handles": ["WO01", "WO02", "WO03", "WO04"]}]}"#;
        const KEEP_ALL: &str = r#"{"verdicts": []}"#;
        let (dir, _) = journal_with_whole_day();
        let root = dir.path();
        detect(root, r#"{"experiences": []}"#).unwrap();
        assert!(ids(root).is_empty());

        // First run: the experience is written.
        let first = detect_with(root, &[FOUND, KEEP_ALL]).unwrap();
        assert_eq!(first.stage1b_audit.as_ref().map(|a| a.kept), Some(1));
        assert_eq!(first.committed.len(), 1);
        assert!(first.already_current.is_empty());
        assert_eq!(first.withheld, 0);
        let id = first.committed[0].id.clone();
        assert_eq!(ids(root), vec![id.clone()]);

        // Same answer again: nothing is written, and the run says the experience is there.
        let again = detect_with(root, &[FOUND, KEEP_ALL]).unwrap();
        assert_eq!(again.stage1b_audit.as_ref().map(|a| a.kept), Some(1));
        assert!(again.committed.is_empty());
        assert_eq!(
            again
                .already_current
                .iter()
                .map(|r| r.id.clone())
                .collect::<Vec<_>>(),
            vec![id.clone()]
        );
        assert_eq!(again.withheld, 0);
        assert_eq!(ids(root), vec![id.clone()]);

        // Once the owner edits it, a candidate holding only part of it is held back.
        // (A muted experience's activities never reach Stage 1A at all.)
        const FOUND_THREE: &str = r#"{"experiences": [{"topic_anchor": "quarterly plan", "title_hint": "Quarterly plan calls", "category": "meeting_or_call", "extends_experience_id": null, "activity_handles": ["WO01", "WO02", "WO03"]}]}"#;
        solstone_core_facets::update_experience_direct(
            root,
            "work",
            DAY,
            &id,
            solstone_core_facets::ExperienceDirectPatch {
                title: Some("Mine".to_owned()),
                summary: None,
                locations: None,
                moments: None,
                release_holds: Vec::new(),
                note: None,
                expected_revision: None,
            },
            "owner:update",
            "2026-07-04T23:50:00Z",
        )
        .unwrap();
        let edited = detect_with(root, &[FOUND_THREE, KEEP_ALL]).unwrap();
        assert_eq!(edited.stage1b_audit.as_ref().map(|a| a.kept), Some(1));
        assert!(edited.committed.is_empty());
        assert!(edited.already_current.is_empty());
        assert_eq!(edited.withheld, 1);
        assert_eq!(ids(root), vec![id]);
    }

    #[test]
    fn one_row_two_candidates_reach_is_reported_once_as_written() {
        let refs = |ids: &[&str]| -> Vec<ActivityRef> {
            ids.iter()
                .map(|id| ActivityRef {
                    day: DAY.to_owned(),
                    stream: "mobile".to_owned(),
                    id: (*id).to_owned(),
                    facet: None,
                })
                .collect()
        };
        let input = |ids: &[&str]| crate::experiences::detect::DetectedExperienceCommit {
            primary_facet: "work".to_owned(),
            anchor_day: DAY.to_owned(),
            title_hint: "Calls".to_owned(),
            category: None,
            started_at: "2026-07-04T12:00:00".to_owned(),
            ended_at: "2026-07-04T12:04:00".to_owned(),
            activities: refs(ids),
            extends_experience_id: None,
        };
        for order in [
            vec![input(&["call-0", "call-1"]), input(&["call-0"])],
            vec![input(&["call-0"]), input(&["call-0", "call-1"])],
        ] {
            let dir = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(dir.path(), "work", "Work", "", "", "", None)
                .unwrap();
            let applied =
                replace_detected_experiences(dir.path(), DAY, &[], &order, "2026-07-04T23:00:00Z")
                    .unwrap();
            assert_eq!(applied.written.len(), 1, "{applied:?}");
            assert!(applied.current.is_empty(), "{applied:?}");
            assert_eq!(applied.withheld, 0);
            assert_eq!(ids(dir.path()), vec![applied.written[0].2.clone()]);
        }

        // A row reported in place and then absorbed by a later candidate is not reported.
        let dir = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(dir.path(), "work", "Work", "", "", "", None).unwrap();
        let first = replace_detected_experiences(
            dir.path(),
            DAY,
            &[],
            &[input(&["call-0"]), input(&["call-1", "call-2"])],
            "2026-07-04T23:00:00Z",
        )
        .unwrap();
        assert_eq!(first.written.len(), 2);
        // The two-activity row outranks the one-activity row and absorbs it.
        let pair = first.written[1].clone();
        let applied = replace_detected_experiences(
            dir.path(),
            DAY,
            &[],
            &[
                input(&["call-0"]),
                input(&["call-1", "call-2"]),
                input(&["call-0", "call-1"]),
            ],
            "2026-07-04T23:10:00Z",
        )
        .unwrap();
        assert_eq!(applied.written, vec![pair], "{applied:?}");
        assert!(applied.current.is_empty(), "{applied:?}");
        assert_eq!(ids(dir.path()), vec![applied.written[0].2.clone()]);
    }

    #[test]
    fn a_refused_call_names_the_stage_it_stopped_at() {
        let (dir, whole_day) = journal_with_whole_day();
        let root = dir.path();
        solstone_core_facets::create_facet(root, "home", "Home", "", "", "", None).unwrap();
        let row = json!({
            "id": "dinner", "activity": "meal", "stream": "mobile",
            "segments": ["190000_60"], "description": "Dinner at home.",
        });
        let activities = root.join("facets/home/activities");
        fs::create_dir_all(&activities).unwrap();
        fs::write(activities.join(format!("{DAY}.jsonl")), format!("{row}\n")).unwrap();

        // Facets run in name order: `home` answers, then `work` reaches the ceiling.
        let err = detect_with(root, &[r#"{"experiences": []}"#]).unwrap_err();
        assert!(err.contains("experiences_detect_facet work:"), "{err}");
        assert!(!err.contains("home"), "{err}");
        assert!(err.contains("incomplete_json_length"), "{err}");
        assert_eq!(ids(root), vec![whole_day.clone()]);

        // Both facets answer; the comparison across facets reaches the ceiling.
        const FOUND: &str = r#"{"experiences": [{"topic_anchor": "quarterly plan", "title_hint": "Quarterly plan calls", "category": "meeting_or_call", "extends_experience_id": null, "activity_handles": ["WO01", "WO02", "WO03", "WO04"]}]}"#;
        let err = detect_with(root, &[r#"{"experiences": []}"#, FOUND]).unwrap_err();
        assert!(err.starts_with("experiences_detect:"), "{err}");
        assert!(!err.contains("work") && !err.contains("home"), "{err}");
        assert!(err.contains("incomplete_json_length"), "{err}");
        assert_eq!(ids(root), vec![whole_day]);
    }

    #[test]
    fn each_call_is_logged_under_its_own_step() {
        let (dir, _) = journal_with_whole_day();
        const FOUND: &str = r#"{"experiences": [{"topic_anchor": "quarterly plan", "title_hint": "Quarterly plan calls", "category": "meeting_or_call", "extends_experience_id": null, "activity_handles": ["WO01", "WO02", "WO03", "WO04"]}]}"#;
        let script = Script(Default::default(), &[FOUND]);
        let recording = Recording(&script, Default::default());
        let err = run_detect_day(
            dir.path(),
            DAY,
            None,
            false,
            &recording,
            &payload("talent"),
            &payload("apps"),
        )
        .unwrap_err();
        assert!(err.starts_with("experiences_detect:"), "{err}");
        assert_eq!(
            *recording.1.lock().unwrap(),
            vec!["experiences_detect_facet", "experiences_detect"]
        );

        let script = Script(Default::default(), &[r#"{"title": "x"}"#]);
        let recording = Recording(&script, Default::default());
        call_json_generate(
            &recording,
            "experience_compose",
            "prompt",
            &json!({}),
            0.2,
            64,
        )
        .unwrap();
        assert_eq!(*recording.1.lock().unwrap(), vec!["experience_compose"]);
    }

    #[test]
    fn compose_runner_rejects_destructive_retry_and_leaves_repaired_false_when_unchanged() {
        let (dir, exp_id) = journal_with_whole_day();
        const PASS_1: &str = r#"{"title":"Quarterly planning","summary":"Alex worked through quarterly milestones across several sessions and wrapped up planning.","locations":[],"people_refs":[],"moments":[{"started_at":"2026-08-08T09:00:00Z","ended_at":"2026-08-08T09:30:00Z","summary":"Alex worked through quarterly milestones across several sessions and wrapped up planning.","activity_handles":["WO01"],"segment_refs":[],"media_refs":[]}]}"#;
        // Pass 2 tries to silence single_moment_duplicates_summary by dropping moments to [].
        const DESTRUCTIVE_PASS_2: &str = r#"{"title":"Quarterly planning","summary":"Alex worked through quarterly milestones across several sessions and wrapped up planning.","locations":[],"people_refs":[],"moments":[]}"#;
        let script = Script(Default::default(), &[PASS_1, DESTRUCTIVE_PASS_2]);
        let report = run_compose_experience(
            dir.path(),
            "work",
            DAY,
            &exp_id,
            &script,
            &payload("talent"),
            &payload("apps"),
        )
        .unwrap();
        assert!(report.retried);
        assert!(
            !report.repaired,
            "repaired must stay false when deterministic repair made no change"
        );
        assert!(report.audit.single_moment_duplicates_summary);
        let stored = solstone_core_facets::load_experiences(dir.path(), "work", DAY, false)
            .unwrap()
            .into_iter()
            .find(|e| e.id == exp_id)
            .unwrap();
        assert_eq!(
            stored.moments.len(),
            1,
            "destructive empty-moments retry must not overwrite valid pass 1"
        );
    }

    /// Answers as the script it wraps, records what each call was given to read,
    /// and lets something else happen while it answers.
    struct Meanwhile<'a, F> {
        script: &'a Script,
        given: std::sync::Mutex<Vec<String>>,
        happens: F,
    }

    impl<F: Fn() + Send + Sync> GenerateExecutor for Meanwhile<'_, F> {
        fn execute(&self, req: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            self.given
                .lock()
                .unwrap()
                .push(format!("{:?}", req.contents));
            (self.happens)();
            self.script.execute(req)
        }
    }

    #[test]
    fn an_experience_that_changes_while_it_is_composed_is_still_owed_and_composed_as_it_is_next() {
        const WORDS: &str = r#"{"title":"Quarterly planning","summary":"Alex went over the quarterly plan in several calls.","locations":[],"people_refs":[],"moments":[{"started_at":"2026-07-04T12:00:00Z","ended_at":"2026-07-04T12:01:00Z","summary":"Alex opened the plan.","activity_handles":["ACT1"],"segment_refs":[],"media_refs":[]}]}"#;
        let (dir, exp_id) = journal_with_whole_day();
        let root = dir.path();
        let read = || {
            solstone_core_facets::get_experience(root, "work", DAY, &exp_id)
                .unwrap()
                .unwrap()
        };
        let owed = || {
            solstone_core_facets::experience_needs_composition(root, "work", DAY, &exp_id, 1)
                .unwrap()
        };
        let compose = |generate: &dyn GenerateExecutor| {
            run_compose_experience(
                root,
                "work",
                DAY,
                &exp_id,
                generate,
                &payload("talent"),
                &payload("apps"),
            )
        };
        assert!(owed());

        let script = Script(Default::default(), &[WORDS, WORDS]);
        let first = Meanwhile {
            script: &script,
            given: Default::default(),
            happens: || {
                let mut activities = read().activities;
                if activities.len() < 4 {
                    return;
                }
                solstone_core_facets::mutate_experience_activities(
                    root,
                    "work",
                    DAY,
                    &exp_id,
                    solstone_core_facets::ExperienceActivitiesMutation {
                        remove: activities.pop().into_iter().collect(),
                        ..Default::default()
                    },
                    "owner",
                    "2026-07-05T08:00:00Z",
                )
                .unwrap();
            },
        };
        assert!(compose(&first).is_err());
        assert!(first.given.lock().unwrap()[0].contains("ACT4"));
        let changed = read();
        assert_eq!(changed.activities.len(), 3);
        assert_eq!(changed.title, "Whole day", "none of it was written");
        assert_eq!(changed.composed_at, None);
        assert!(owed());

        let script = Script(Default::default(), &[WORDS, WORDS]);
        let next = Meanwhile {
            script: &script,
            given: Default::default(),
            happens: || {},
        };
        compose(&next).unwrap();
        assert!(!next.given.lock().unwrap()[0].contains("ACT4"));
        assert_eq!(read().title, "Quarterly planning");
        assert!(!owed());
    }

    /// A complete answer. The other answers here are this one with something wrong.
    fn answer() -> Value {
        json!({
            "title": "Quarterly planning",
            "summary": "Alex went over the quarterly plan in several calls.",
            "locations": [],
            "people_refs": [],
            "moments": [{
                "started_at": "2026-07-04T12:00:00Z",
                "ended_at": "2026-07-04T12:01:00Z",
                "summary": "Alex opened the plan.",
                "activity_handles": ["ACT1"],
                "segment_refs": [],
                "media_refs": [],
            }],
        })
    }

    fn answer_with(field: &str, value: Value) -> Value {
        let mut answer = answer();
        answer[field] = value;
        answer
    }

    fn answer_without(field: &str) -> Value {
        let mut answer = answer();
        answer.as_object_mut().unwrap().remove(field);
        answer
    }

    /// Compose `exp_id` from `answers` in order; the model refuses any call past them.
    fn compose_from(
        root: &Path,
        exp_id: &str,
        answers: &[Value],
    ) -> (Result<ComposeRunResult, String>, usize) {
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let model = |req: &GenerateRequest| {
            let n = calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            match answers.get(n) {
                Some(answer) => {
                    let mut response = Answer("").execute(req)?;
                    if let GenerateResponse::Generated(generated) = &mut response {
                        generated.text = answer.to_string();
                    }
                    Ok(response)
                }
                None => Script(Default::default(), &[]).execute(req),
            }
        };
        let result = run_compose_experience(
            root,
            "work",
            DAY,
            exp_id,
            &model,
            &payload("talent"),
            &payload("apps"),
        );
        (result, calls.into_inner())
    }

    /// `journal_with_whole_day`, with its Experience already written up.
    fn journal_with_written_experience() -> (tempfile::TempDir, String) {
        let (dir, exp_id) = journal_with_whole_day();
        let (first, _) = compose_from(dir.path(), &exp_id, &[answer()]);
        let mut update = solstone_core_facets::ComposedExperienceUpdate {
            title: "Plan review".to_owned(),
            summary: "Alex reviewed the plan at the harbor office.".to_owned(),
            locations: vec!["Harbor office".to_owned()],
            entity_refs: Vec::new(),
            moments: first.unwrap().experience.moments,
            started_at: None,
            ended_at: None,
        };
        update.moments[0].summary = "Alex marked up the first page.".to_owned();
        let current = solstone_core_facets::get_experience(dir.path(), "work", DAY, &exp_id)
            .unwrap()
            .unwrap();
        solstone_core_facets::apply_composed_experience(
            dir.path(),
            &current,
            update,
            "2026-07-05T08:00:00Z",
        )
        .unwrap()
        .unwrap();
        (dir, exp_id)
    }

    fn work_bytes(root: &Path) -> Vec<u8> {
        fs::read(root.join(format!("facets/work/experiences/{DAY}.jsonl"))).unwrap()
    }

    #[test]
    fn an_answer_missing_something_the_experience_holds_changes_nothing() {
        let mut wordless = answer();
        wordless["moments"][0]
            .as_object_mut()
            .unwrap()
            .remove("summary");
        let mut wrong = Vec::new();
        for (case, incomplete) in [
            ("nothing", json!({})),
            ("no title", answer_without("title")),
            ("no summary", answer_without("summary")),
            ("no moments", answer_without("moments")),
            ("moments not a list", answer_with("moments", json!("none"))),
            ("a moment without words", wordless),
            ("no locations", answer_without("locations")),
            (
                "a location not in words",
                answer_with("locations", json!([null])),
            ),
        ] {
            let (dir, exp_id) = journal_with_written_experience();
            let before = work_bytes(dir.path());
            let (result, calls) = compose_from(dir.path(), &exp_id, &[incomplete]);
            if result.is_ok() || work_bytes(dir.path()) != before {
                wrong.push(format!("{case}: saved"));
            }
            // Asked for once more, and still incomplete.
            if calls != 2 {
                wrong.push(format!("{case}: {calls} calls"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn an_answer_that_found_no_moments_or_locations_is_saved() {
        let (dir, exp_id) = journal_with_written_experience();
        let (result, _) = compose_from(dir.path(), &exp_id, &[answer_with("moments", json!([]))]);
        let saved = result.unwrap().experience;
        assert_eq!(saved.title, "Quarterly planning");
        assert!(saved.moments.is_empty());
        assert!(saved.locations.is_empty());
    }

    #[test]
    fn places_the_owner_set_or_cleared_stay_whatever_the_answer_says() {
        let stored = |root: &Path, exp_id: &str| {
            solstone_core_facets::get_experience(root, "work", DAY, exp_id)
                .unwrap()
                .unwrap()
        };
        // The answer names a place the activities support, so it would be saved.
        let answers = [
            (
                "a place",
                answer_with("locations", json!(["Quarterly plan"])),
            ),
            ("no place", answer()),
        ];
        for (case, answer) in answers {
            for theirs in [
                vec!["Harbor office".to_owned(), "Pier 4".to_owned()],
                vec![],
            ] {
                let (dir, exp_id) = journal_with_written_experience();
                let root = dir.path();
                solstone_core_facets::update_experience_direct(
                    root,
                    "work",
                    DAY,
                    &exp_id,
                    solstone_core_facets::ExperienceDirectPatch {
                        title: None,
                        summary: None,
                        locations: Some(theirs.clone()),
                        moments: None,
                        release_holds: Vec::new(),
                        note: None,
                        expected_revision: None,
                    },
                    "owner:update",
                    "2026-07-05T09:00:00Z",
                )
                .unwrap();
                assert_eq!(stored(root, &exp_id).locations, theirs, "{case}");
                let before = work_bytes(root);

                let (refused, _) = compose_from(root, &exp_id, &[answer_without("locations")]);
                assert!(refused.is_err(), "{case}: {theirs:?}");
                assert_eq!(work_bytes(root), before, "{case}: {theirs:?}");

                let (saved, _) = compose_from(root, &exp_id, std::slice::from_ref(&answer));
                assert_eq!(saved.unwrap().experience.title, "Quarterly planning");
                assert_eq!(stored(root, &exp_id).locations, theirs, "{case}");

                detect(root, r#"{"experiences": []}"#).unwrap();
                assert_eq!(stored(root, &exp_id).locations, theirs, "{case}");
            }
        }

        // One whose places the owner never touched takes the answer's.
        let (dir, exp_id) = journal_with_written_experience();
        let place = answer_with("locations", json!(["Quarterly plan"]));
        let (saved, _) = compose_from(dir.path(), &exp_id, &[place]);
        assert_eq!(saved.unwrap().experience.locations, vec!["Quarterly plan"]);
    }

    /// Asks for a correction: it speaks as the owner.
    fn needs_correction(mut answer: Value) -> Value {
        answer["title"] = json!("Quarterly calls");
        answer["summary"] = json!("I went over the quarterly plan in several calls.");
        answer
    }

    #[test]
    fn an_incomplete_correction_leaves_the_first_answer_standing() {
        for field in ["moments", "locations"] {
            let (dir, exp_id) = journal_with_written_experience();
            let first = needs_correction(answer_with("moments", json!([])));
            let (result, calls) =
                compose_from(dir.path(), &exp_id, &[first, answer_without(field)]);
            assert_eq!(calls, 2, "{field}");
            assert_eq!(
                result.unwrap().experience.title,
                "Quarterly calls",
                "{field}"
            );
        }
    }

    #[test]
    fn a_complete_correction_makes_up_for_an_incomplete_first_answer() {
        let first = || needs_correction(answer_without("locations"));

        let (dir, exp_id) = journal_with_written_experience();
        let (result, calls) = compose_from(dir.path(), &exp_id, &[first(), answer()]);
        assert_eq!(calls, 2);
        assert_eq!(result.unwrap().experience.title, "Quarterly planning");

        let (dir, exp_id) = journal_with_written_experience();
        let before = work_bytes(dir.path());
        let (refused, calls) = compose_from(dir.path(), &exp_id, &[first()]);
        assert_eq!(calls, 2);
        assert!(refused.is_err());
        assert_eq!(work_bytes(dir.path()), before);
    }

    #[test]
    fn detection_keeps_what_it_found_when_the_write_up_is_incomplete() {
        const FOUND: &str = r#"{"experiences": [{"topic_anchor": "quarterly plan", "title_hint": "Quarterly plan calls", "category": "meeting_or_call", "extends_experience_id": null, "activity_handles": ["WO01", "WO02", "WO03", "WO04"]}]}"#;
        let (dir, _) = journal_with_whole_day();
        let root = dir.path();
        detect(root, r#"{"experiences": []}"#).unwrap();
        let result = run_detect_day(
            root,
            DAY,
            None,
            true,
            &Script(Default::default(), &[FOUND, r#"{"verdicts": []}"#, "{}"]),
            &payload("talent"),
            &payload("apps"),
        )
        .unwrap();
        let id = &result.committed[0].id;
        assert!(result.composed.is_empty());
        assert_eq!(result.compose_errors.len(), 1);
        assert!(result.compose_errors[0].contains(id));
        assert_eq!(ids(root), vec![id.clone()]);
        assert!(
            solstone_core_facets::experience_needs_composition(root, "work", DAY, id, 1).unwrap()
        );
    }

    /// The daily run's way of writing `exp_id`, from its input to the stored row.
    fn compose_as_the_daily_run_does(root: &Path, exp_id: &str, model: &dyn GenerateExecutor) {
        let config = json!({"prompt": "$experience_packet", "max_output_tokens": 1024,
            "day": DAY, "facet": "work", "experience_id": exp_id});
        let mut prepared = crate::PreparedTalent::new(
            "experience_compose".to_owned(),
            config.as_object().unwrap().clone(),
        );
        let context = crate::ExecutionContext {
            journal: root.to_path_buf(),
        };
        let state = crate::experiences::compose::build_compose(&mut prepared, &context).unwrap();
        let hook = crate::contract::resolve_hook("experience_compose").unwrap();
        let outcome = crate::generate_and_write(
            &mut prepared,
            &context,
            model,
            &mut Vec::new(),
            Some((hook, state)),
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(outcome, crate::RuntimeOutcome::Finished { .. }));
    }

    const ECHOED: &str = r#"{"title":"Quarterly planning","summary":"Alex went over the quarterly plan in several calls.","locations":[],"people_refs":[],"moments":[{"started_at":"2026-07-04T12:00:00Z","ended_at":"2026-07-04T12:01:00Z","summary":"Alex went over the quarterly plan in several calls.","activity_handles":["ACT1"],"segment_refs":[],"media_refs":[]}]}"#;
    const CLEAN: &str = r#"{"title":"Planning calls","summary":"Alex went over the quarterly plan in several calls.","locations":[],"people_refs":[],"moments":[{"started_at":"2026-07-04T12:00:00Z","ended_at":"2026-07-04T12:01:00Z","summary":"Alex opened the plan.","activity_handles":["ACT1"],"segment_refs":[],"media_refs":[]}]}"#;
    const NO_MOMENTS: &str = r#"{"title":"Planning calls","summary":"Alex went over the quarterly plan in several calls.","locations":[],"people_refs":[]}"#;

    /// Answers as the script it wraps, with ten tokens in and one out each time,
    /// and keeps the text of every request.
    struct Counted(Script, std::sync::Mutex<Vec<String>>);

    impl Counted {
        fn new(answers: &'static [&'static str]) -> Self {
            Self(Script(Default::default(), answers), Default::default())
        }
    }

    impl GenerateExecutor for Counted {
        fn execute(&self, req: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            self.1.lock().unwrap().push(format!("{:?}", req.contents));
            let mut response = self.0.execute(req);
            if let Ok(GenerateResponse::Generated(answer)) = &mut response {
                answer.usage = json!({"input_tokens":10,"output_tokens":1,"total_tokens":11});
            }
            response
        }
    }

    /// The daily run's compose stage over the input the ordinary preparation makes.
    fn daily_compose(
        root: &Path,
        exp_id: &str,
        model: &dyn GenerateExecutor,
        cancellation: &solstone_core_generate::Cancellation,
    ) -> crate::RuntimeOutcome {
        let config = json!({"user_instruction": "Write it.\n$experience_packet",
            "max_output_tokens": 1024, "day": DAY, "facet": "work", "experience_id": exp_id});
        let mut prepared = crate::PreparedTalent::new(
            "experience_compose".to_owned(),
            config.as_object().unwrap().clone(),
        );
        let context = crate::ExecutionContext {
            journal: root.to_path_buf(),
        };
        let state = crate::experiences::compose::build_compose(&mut prepared, &context).unwrap();
        crate::experiences::compose::apply_prompt_override_compose(&mut prepared, &state).unwrap();
        let hook = crate::contract::resolve_hook("experience_compose").unwrap();
        crate::generate_and_write(
            &mut prepared,
            &context,
            model,
            &mut Vec::new(),
            Some((hook, state)),
            cancellation,
        )
    }

    #[test]
    fn a_draft_that_needs_correcting_is_sent_back_with_the_correction() {
        for (first, second, title) in [
            (ECHOED, CLEAN, "Planning calls"),
            (NO_MOMENTS, CLEAN, "Planning calls"),
            (ECHOED, NO_MOMENTS, "Quarterly planning"),
        ] {
            for daily in [false, true] {
                let (dir, exp_id) = journal_with_whole_day();
                let answers: &'static [&'static str] = Box::leak(Box::new([first, second]));
                let model = Counted::new(answers);
                if daily {
                    let outcome = daily_compose(
                        dir.path(),
                        &exp_id,
                        &model,
                        &solstone_core_generate::Cancellation::never(),
                    );
                    let crate::RuntimeOutcome::Finished { usage, .. } = outcome else {
                        panic!("{outcome:?}");
                    };
                    let usage = usage.unwrap();
                    assert_eq!(usage["input_tokens"], 20, "{usage}");
                    assert_eq!(usage["output_tokens"], 2, "{usage}");
                } else {
                    let report = run_compose_experience(
                        dir.path(),
                        "work",
                        DAY,
                        &exp_id,
                        &model,
                        &payload("talent"),
                        &payload("apps"),
                    )
                    .unwrap();
                    assert!(report.retried);
                }
                let asked = model.1.lock().unwrap();
                assert_eq!(asked.len(), 2, "daily {daily}");
                assert_ne!(asked[0], asked[1], "daily {daily}");
                assert!(asked[1].contains("CORRECTION REQUIRED"), "daily {daily}");
                let stored = solstone_core_facets::get_experience(dir.path(), "work", DAY, &exp_id)
                    .unwrap()
                    .unwrap();
                assert_eq!(stored.title, title, "daily {daily}");
                assert_eq!(stored.moments.len(), 1, "daily {daily}");
            }
        }
    }

    #[test]
    fn a_stop_during_the_correction_saves_nothing() {
        let (dir, exp_id) = journal_with_whole_day();
        let before = solstone_core_facets::get_experience(dir.path(), "work", DAY, &exp_id)
            .unwrap()
            .unwrap();
        let script = Script(Default::default(), &[ECHOED, CLEAN]);
        let stopped = std::sync::atomic::AtomicBool::new(false);
        struct Stops<'a>(&'a Script, &'a std::sync::atomic::AtomicBool);
        impl GenerateExecutor for Stops<'_> {
            fn execute(&self, req: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
                let answer = self.0.execute(req);
                if self.0.0.load(std::sync::atomic::Ordering::SeqCst) == 2 {
                    self.1.store(true, std::sync::atomic::Ordering::SeqCst);
                    return Ok(GenerateResponse::Cancelled);
                }
                answer
            }
        }
        let is_stopped = || stopped.load(std::sync::atomic::Ordering::SeqCst);
        let outcome = daily_compose(
            dir.path(),
            &exp_id,
            &Stops(&script, &stopped),
            &solstone_core_generate::Cancellation::from_fn(&is_stopped),
        );
        assert!(
            matches!(outcome, crate::RuntimeOutcome::Cancelled),
            "{outcome:?}"
        );
        let after = solstone_core_facets::get_experience(dir.path(), "work", DAY, &exp_id)
            .unwrap()
            .unwrap();
        assert_eq!(after.title, before.title);
        assert!(after.moments.is_empty());
    }

    #[test]
    fn a_person_seen_only_on_an_unrelated_screen_is_not_in_the_experience() {
        let (dir, _) = journal_with_whole_day();
        let root = dir.path();
        for (id, name) in [("mina", "Mina Park"), ("tom", "Tom Reyes")] {
            let folder = root.join("entities").join(id);
            fs::create_dir_all(&folder).unwrap();
            fs::write(
                folder.join("entity.json"),
                json!({"id":id,"name":name,"type":"Person"}).to_string(),
            )
            .unwrap();
        }
        let person = |id: &str, name: &str, source: &str| json!([{"name":name,"entity_id":id,"role":"attendee","source":source}]);
        let rows = [
            json!({"id":"talk","activity":"meeting","stream":"watch-audio","segments":["130000_600"],
                "description":"Mina Park went over the bridge inspection photos.",
                "participation":person("mina","Mina Park","voice")}),
            json!({"id":"desk","activity":"meeting","stream":"desktop","segments":["130100_300"],
                "description":"Tom Reyes sent an expired billing invoice alert.",
                "participation":person("tom","Tom Reyes","voice")}),
        ];
        let day = root.join(format!("facets/work/activities/{DAY}.jsonl"));
        let mut lines = fs::read_to_string(&day).unwrap();
        for row in &rows {
            lines.push_str(&format!("{row}\n"));
        }
        fs::write(&day, lines).unwrap();
        let experience = solstone_core_facets::upsert_detected_experience(
            root,
            "work",
            DAY,
            None,
            "Bridge call",
            None,
            [("watch-audio", "talk"), ("desktop", "desk")]
                .map(|(stream, id)| ActivityRef {
                    day: DAY.to_owned(),
                    stream: stream.to_owned(),
                    id: id.to_owned(),
                    facet: None,
                })
                .to_vec(),
            "2026-07-04T13:00:00",
            "2026-07-04T13:10:00",
            "2026-07-04T23:00:00Z",
        )
        .unwrap()
        .unwrap();
        let packet = build_composer_packet(root, &experience, 4096, 0).unwrap();
        assert!(!packet.prompt_text.contains("Tom Reyes"));
        assert_eq!(
            packet
                .corroborated_people
                .iter()
                .map(|person| person.entity_id.as_str())
                .collect::<Vec<_>>(),
            ["mina"]
        );
    }

    #[test]
    fn a_moment_of_an_activity_that_could_not_be_read_outlives_the_rewrite() {
        const CALLS: &str = r#"{"title":"Quarterly planning","summary":"Alex went over the quarterly plan in several calls.","locations":[],"people_refs":[],"moments":[{"started_at":"2026-07-04T12:00:00Z","ended_at":"2026-07-04T12:01:00Z","summary":"Alex opened the plan.","activity_handles":["ACT1"],"segment_refs":[],"media_refs":[]},{"started_at":"2026-07-04T12:02:00Z","ended_at":"2026-07-04T12:03:00Z","summary":"Alex asked about the budget.","activity_handles":["ACT3"],"segment_refs":[],"media_refs":[]}]}"#;
        const WITHOUT_THE_THIRD: &str = r#"{"title":"Planning calls","summary":"Alex went over the plan.","locations":[],"people_refs":[],"moments":[{"started_at":"2026-07-04T12:00:00Z","ended_at":"2026-07-04T12:01:00Z","summary":"Alex read the plan aloud.","activity_handles":["ACT1"],"segment_refs":[],"media_refs":[]}]}"#;
        for (daily, deleted) in [false, true].into_iter().flat_map(|daily| {
            [None, Some("mobile"), Some("laptop")].map(|deleted| (daily, deleted))
        }) {
            let (dir, exp_id) = journal_with_whole_day();
            let root = dir.path();
            let write = |model: &dyn GenerateExecutor| {
                if daily {
                    compose_as_the_daily_run_does(root, &exp_id, model);
                } else {
                    let (talent, apps) = (payload("talent"), payload("apps"));
                    run_compose_experience(root, "work", DAY, &exp_id, model, &talent, &apps)
                        .unwrap();
                }
            };
            let read = || {
                solstone_core_facets::get_experience(root, "work", DAY, &exp_id)
                    .unwrap()
                    .unwrap()
            };
            write(&Answer(CALLS));
            let first = read();
            assert_eq!(first.moments.len(), 2);
            assert_eq!(first.moments[1].activity_refs[0].id, "call-2");

            // Its line is damaged as the words are asked for, and whole again before
            // they are there. A tombstone alone simulates an older delete which
            // skipped the damaged day. Only the mobile stream was involved.
            let day = root.join(format!("facets/work/activities/{DAY}.jsonl"));
            let whole = fs::read_to_string(&day).unwrap();
            let mut lines: Vec<&str> = whole.lines().collect();
            lines[2] = &lines[2][..20];
            fs::write(&day, lines.join("\n")).unwrap();
            let script = Script(Default::default(), &[WITHOUT_THE_THIRD]);
            let model = Meanwhile {
                script: &script,
                given: Default::default(),
                happens: || {
                    if let Some(stream) = deleted {
                        let place = root.join(format!("chronicle/{DAY}/{stream}/120200_60"));
                        fs::create_dir_all(&place).unwrap();
                        fs::write(place.join("tombstone.json"), "{}").unwrap();
                    }
                    fs::write(&day, &whole).unwrap();
                },
            };
            write(&model);

            let after = read();
            assert_eq!(after.title, "Planning calls");
            assert_eq!(after.moments[0].summary, "Alex read the plan aloud.");
            let stays = if deleted == Some("mobile") {
                &[]
            } else {
                &first.moments[1..]
            };
            assert_eq!(after.moments[1..], *stays, "{daily}, {deleted:?}");
            assert_eq!(after.activities, first.activities);
        }
    }
}
