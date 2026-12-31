// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bundled local generate request, response, and context-budget logic.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::LoopbackAddr;
use crate::admission::{
    AdmissionError, CheckedAdmissionError, acquire_local_slot, acquire_local_slot_checked,
    admission_dir,
};

/// Trusted hosted-call state, never part of the serialized Generate request.
pub struct GenerateControl<'a> {
    pub priority: solstone_core_journal_config::work_priority::WorkPriority,
    pub cancelled: &'a dyn Fn() -> bool,
}
use crate::connect::{ConnectInput, ConnectOutcome, ConnectedServer, connect, props_slots};
use crate::fixture::local_generate;
use crate::plan::Platform;
use crate::tier::{FLOOR_CONTEXT_TOKENS, FLOOR_PARALLEL_SLOTS};

const SAFETY_MARGIN_TOKENS: u32 = 256;
const ESTIMATED_IMAGE_TOKENS: u32 = 2_500;
const OUTPUT_RESERVE_DIVISOR: u32 = 4;
const MIN_COMPLETION_TOKENS: u32 = 256;
const LINUX_TEXT_OVERFLOW_SHRINK_ATTEMPTS: u32 = 8;
const TOKENIZE_TIMEOUT: Duration = Duration::from_secs(5);
const TRUNCATION_MARKER: &str = "[earlier input truncated to fit the on-device model's context]";
const LOCAL_SCHEMA_MAX_ITEMS: u64 = 192;
const CAPACITY_EXHAUSTED_MESSAGE: &str =
    "The local model was busy and could not finish this request. Try again in a moment.";
const CONTEXT_PATTERNS: &[&str] = &[
    "exceeds the available context size",
    "context size has been exceeded",
    "exceeds the context window",
    "maximum context length",
    "longer than the model's context length",
    "context length exceeded",
];

type RebuildContents = Box<dyn Fn(String) -> Value>;

#[derive(Debug, Clone, PartialEq)]
pub struct GenerateError {
    pub reason_code: String,
    pub detail: String,
}

impl GenerateError {
    fn into_failure(self) -> GenerateFailure {
        failure_record(&self.reason_code, self.detail, None)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerateInput {
    pub schema: String,
    pub journal_path: String,
    pub bind_address: LoopbackAddr,
    pub default_model_id: String,
    pub platform: Platform,
    pub contents: Value,
    pub overflow_text: Option<String>,
    pub system_instruction: Option<String>,
    pub temperature: f64,
    pub max_output_tokens: u32,
    pub json_output: bool,
    pub json_schema: Option<Value>,
    pub timeout_s: Option<f64>,
    pub exclusive_admission: bool,
    pub attempt_index: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<u64>,
    /// Tokens the model spent thinking: the server's own count when it reports
    /// one, else an estimate from the thinking text it returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_tokens: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InputBudget {
    pub clipped: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub used_overflow_text: bool,
    pub dropped_chars: usize,
    pub dropped_entries: usize,
    pub budget_tokens: u32,
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RequestBudget {
    pub window: u32,
    pub slots: u32,
    pub estimated_prompt_tokens: u32,
    pub image_tokens: u32,
    pub clamped_max_tokens: u32,
    pub requested_max_output_tokens: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ServerInference {
    pub prompt_eval_ms: Option<f64>,
    pub generation_ms: Option<f64>,
    pub server_total_ms: Option<f64>,
    pub prompt_tokens: Option<f64>,
    pub generated_tokens: Option<f64>,
    pub prompt_cached_tokens: Option<f64>,
    pub selected_slot: Option<f64>,
    pub prompt_cache_state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Inference {
    pub profile: String,
    pub serving_capacity: u32,
    pub capacity_source: String,
    pub admission_slot: Option<u32>,
    pub queue_wait_ms: f64,
    pub client_total_ms: f64,
    pub retry_index: Option<u32>,
    pub outcome: String,
    pub finish_reason: Option<String>,
    pub reason_code: Option<String>,
    pub timed_out: bool,
    pub cancelled: bool,
    pub server: Option<ServerInference>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GenerateSuccess {
    pub schema: String,
    pub outcome: String,
    pub text: String,
    pub model: String,
    pub usage: Option<Usage>,
    pub finish_reason: String,
    pub input_budget: Option<InputBudget>,
    pub request_budget: RequestBudget,
    pub inference: Inference,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GenerateFailure {
    pub schema: String,
    pub outcome: String,
    pub reason_code: Option<String>,
    pub detail: String,
    pub inference: Option<Inference>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenerateResult {
    Success(GenerateSuccess),
    Failure(GenerateFailure),
}

#[derive(Debug, Clone, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

/// Transport seam for deterministic unit tests and the future one-record CLI.
pub trait GenerateTransport {
    fn get(
        &mut self,
        base_url: &str,
        path: &str,
        timeout: Duration,
        auth_token: Option<&str>,
    ) -> Result<HttpResponse, String>;
    fn post_json(
        &mut self,
        base_url: &str,
        path: &str,
        body: &Value,
        timeout: Duration,
        auth_token: Option<&str>,
    ) -> Result<HttpResponse, String>;
}

#[derive(Default)]
pub struct UreqTransport;

impl GenerateTransport for UreqTransport {
    fn get(
        &mut self,
        base_url: &str,
        path: &str,
        timeout: Duration,
        auth_token: Option<&str>,
    ) -> Result<HttpResponse, String> {
        request("get", base_url, path, None, timeout, auth_token)
    }

    fn post_json(
        &mut self,
        base_url: &str,
        path: &str,
        body: &Value,
        timeout: Duration,
        auth_token: Option<&str>,
    ) -> Result<HttpResponse, String> {
        request("post", base_url, path, Some(body), timeout, auth_token)
    }
}

/// Execute the bundled local request using the production readiness probe.
pub fn generate(input: GenerateInput) -> GenerateResult {
    generate_with_authority(input, None)
}

/// Execute the bundled local request with optional runtime authority.
pub fn generate_with_authority(
    input: GenerateInput,
    authority: Option<&mut crate::connect::LocalInferenceAuthority>,
) -> GenerateResult {
    let mut transport = UreqTransport;
    generate_with_transport_and_authority(input, &mut transport, authority)
}

pub fn generate_with_authority_control(
    input: GenerateInput,
    authority: Option<&mut crate::connect::LocalInferenceAuthority>,
    control: &GenerateControl<'_>,
) -> GenerateResult {
    generate_with_transport_and_control(input, &mut UreqTransport, authority, Some(control))
}

/// Execute one direct request, finishing the wake of a model that was unloaded
/// for being idle within the request's own deadline. Every other reason for
/// having no engine is refused as quickly as in [`generate_with_authority`].
///
/// `supervisor_is_ready` answers whether the journal's supervisor is alive and
/// not shutting down.
pub fn generate_through_idle_wake(
    input: GenerateInput,
    authority: Option<&mut crate::connect::LocalInferenceAuthority>,
    supervisor_is_ready: &dyn Fn(&std::path::Path) -> bool,
) -> GenerateResult {
    let journal = std::path::PathBuf::from(&input.journal_path);
    generate_connecting(
        input,
        &mut UreqTransport,
        authority,
        None,
        |connect_input, mut authority, deadline| {
            crate::idle_wake::connect_through_idle_wake(
                &crate::idle_wake::SystemWakeClock,
                deadline,
                || crate::idle_wake::observe(&journal, supervisor_is_ready),
                || {
                    crate::connect::connect_with_authority_until(
                        connect_input.clone(),
                        authority.as_deref_mut(),
                        deadline,
                    )
                },
            )
        },
    )
}

/// Execute with injected readiness and HTTP seams.
pub fn generate_with<T, F>(input: GenerateInput, transport: &mut T, connector: F) -> GenerateResult
where
    T: GenerateTransport,
    F: FnOnce(ConnectInput) -> ConnectOutcome,
{
    let started = Instant::now();
    let contract = local_generate();
    if input.schema != contract.schema_identifiers.input {
        return failure(
            "local_endpoint_contract_failed",
            "unsupported local generate input schema".into(),
            None,
        );
    }
    let connect_input = ConnectInput {
        schema: "solstone-local-connect-input-v1".into(),
        journal_path: input.journal_path.clone(),
        bind_address: input.bind_address,
        default_model_id: input.default_model_id.clone(),
        platform: input.platform,
    };
    let server = match connector(connect_input) {
        ConnectOutcome::Ready { server } => server,
        ConnectOutcome::Loading { reason } => return failure("model_loading", reason, None),
        ConnectOutcome::NotReady { reason } => return connect_failure("model_not_ready", reason),
        ConnectOutcome::Failed { reason } => {
            return connect_failure("local_endpoint_contract_failed", reason);
        }
    };
    generate_with_connected_server_at(input, transport, server, None, started, None)
}

pub(crate) fn generate_with_transport_and_authority<T: GenerateTransport>(
    input: GenerateInput,
    transport: &mut T,
    authority: Option<&mut crate::connect::LocalInferenceAuthority>,
) -> GenerateResult {
    generate_with_transport_and_control(input, transport, authority, None)
}

fn generate_with_transport_and_control<T: GenerateTransport>(
    input: GenerateInput,
    transport: &mut T,
    authority: Option<&mut crate::connect::LocalInferenceAuthority>,
    control: Option<&GenerateControl<'_>>,
) -> GenerateResult {
    generate_connecting(
        input,
        transport,
        authority,
        control,
        crate::connect::connect_with_authority_until,
    )
}

/// `connector` runs once, inside the request's deadline.
fn generate_connecting<T: GenerateTransport>(
    input: GenerateInput,
    transport: &mut T,
    mut authority: Option<&mut crate::connect::LocalInferenceAuthority>,
    control: Option<&GenerateControl<'_>>,
    connector: impl FnOnce(
        ConnectInput,
        Option<&mut crate::connect::LocalInferenceAuthority>,
        Instant,
    ) -> ConnectOutcome,
) -> GenerateResult {
    let started = Instant::now();
    let deadline = started
        .checked_add(request_timeout(&input))
        .unwrap_or(started);
    let contract = local_generate();
    if input.schema != contract.schema_identifiers.input {
        return failure(
            "local_endpoint_contract_failed",
            "unsupported local generate input schema".into(),
            None,
        );
    }
    let connect_input = ConnectInput {
        schema: "solstone-local-connect-input-v1".into(),
        journal_path: input.journal_path.clone(),
        bind_address: input.bind_address,
        default_model_id: input.default_model_id.clone(),
        platform: input.platform,
    };
    let server = match connector(connect_input, authority.as_deref_mut(), deadline) {
        ConnectOutcome::Ready { server } => server,
        ConnectOutcome::Loading { reason } => return failure("model_loading", reason, None),
        ConnectOutcome::NotReady { reason } => return connect_failure("model_not_ready", reason),
        ConnectOutcome::Failed { reason } => {
            return connect_failure("local_endpoint_contract_failed", reason);
        }
    };
    generate_with_connected_server_at(input, transport, server, authority, started, control)
}

fn request_timeout(input: &GenerateInput) -> Duration {
    input
        .timeout_s
        .filter(|s| s.is_finite() && *s >= 0.0)
        .and_then(|s| Duration::try_from_secs_f64(s).ok())
        .unwrap_or(Duration::from_secs(120))
}

#[cfg(test)]
fn generate_with_connected_server<T: GenerateTransport>(
    input: GenerateInput,
    transport: &mut T,
    server: ConnectedServer,
    authority: Option<&mut crate::connect::LocalInferenceAuthority>,
) -> GenerateResult {
    generate_with_connected_server_at(input, transport, server, authority, Instant::now(), None)
}

// All preflight calls share the operation's deadline. On Windows an authorization
// or transport failure is sticky: budget fitting must not convert it to an estimate.
struct PreflightTransport<'a, T> {
    inner: &'a mut T,
    deadline: Instant,
    strict: bool,
    failed: bool,
}
impl<T: GenerateTransport> PreflightTransport<'_, T> {
    fn remaining(&self, cap: Duration) -> Result<Duration, String> {
        if self.failed {
            return Err("local preflight failed".into());
        }
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
            .map(|d| d.min(cap))
            .ok_or_else(|| "local request deadline exceeded".into())
    }
    fn observe(&mut self, result: Result<HttpResponse, String>) -> Result<HttpResponse, String> {
        if self.strict
            && result
                .as_ref()
                .map_or(true, |r| !(200..300).contains(&r.status))
        {
            self.failed = true;
            return Err("local authenticated preflight failed".into());
        }
        result
    }
}
impl<T: GenerateTransport> GenerateTransport for PreflightTransport<'_, T> {
    fn get(
        &mut self,
        base: &str,
        path: &str,
        timeout: Duration,
        auth: Option<&str>,
    ) -> Result<HttpResponse, String> {
        let timeout = self.remaining(timeout)?;
        let result = self.inner.get(base, path, timeout, auth);
        self.observe(result)
    }
    fn post_json(
        &mut self,
        base: &str,
        path: &str,
        body: &Value,
        timeout: Duration,
        auth: Option<&str>,
    ) -> Result<HttpResponse, String> {
        let timeout = self.remaining(timeout)?;
        let result = self.inner.post_json(base, path, body, timeout, auth);
        self.observe(result)
    }
}

fn generate_with_connected_server_at<T: GenerateTransport>(
    input: GenerateInput,
    transport: &mut T,
    server: ConnectedServer,
    mut authority: Option<&mut crate::connect::LocalInferenceAuthority>,
    started: Instant,
    control: Option<&GenerateControl<'_>>,
) -> GenerateResult {
    let contract = local_generate();
    let timeout = request_timeout(&input);
    if input.platform.requires_runtime_authority()
        && authority
            .as_ref()
            .is_none_or(|a| a.token.is_empty() || a.port != server.port)
    {
        return failure(
            "local_endpoint_contract_failed",
            "local provider credentials unavailable".into(),
            None,
        );
    }
    let mut preflight = PreflightTransport {
        inner: transport,
        deadline: started.checked_add(timeout).unwrap_or(started),
        strict: input.platform.requires_runtime_authority(),
        failed: false,
    };

    let mut auth_token = authority.as_ref().map(|a| a.token.clone());
    let mut base_url = server.base_url.clone();
    let retirement = if input.platform == Platform::Ios && control.is_some() {
        authority.as_ref().and_then(|a| a.retirement.clone())
    } else {
        None
    };

    let window = resolve_context_window(&server, &mut preflight, auth_token.as_deref());
    let prepared = if input.platform == Platform::Linux && count_image_parts(&input.contents) == 0 {
        match prepare_exact_text_request(&input, &server, window, |body| {
            count_input_tokens(&mut preflight, &base_url, body, auth_token.as_deref())
        }) {
            Ok(prepared) => prepared,
            Err(error) if error.reason_code == "context_budget_exceeded" => {
                match prepare_linux_text_overflow_fallback(
                    &input,
                    &server,
                    window,
                    &mut preflight,
                    auth_token.as_deref(),
                ) {
                    Ok(prepared) => prepared,
                    Err(error) => return GenerateResult::Failure(error.into_failure()),
                }
            }
            Err(error) => return GenerateResult::Failure(error.into_failure()),
        }
    } else {
        match prepare_bundled_request(&input, &server, window, |text| {
            count_tokens(&mut preflight, &base_url, text, auth_token.as_deref())
        }) {
            Ok(prepared) => prepared,
            Err(error) => return GenerateResult::Failure(error.into_failure()),
        }
    };
    if preflight.failed || Instant::now() >= preflight.deadline {
        log::warn!(
            "local generation unavailable stage=preflight failed={} elapsed_ms={}",
            preflight.failed,
            started.elapsed().as_millis()
        );
        return failure(
            if preflight.failed {
                "local_endpoint_contract_failed"
            } else {
                "local_request_timeout"
            },
            "local authenticated preflight failed".into(),
            None,
        );
    }
    let context_for = |admission_slot, queue_wait_ms, timed_out| InferenceContext {
        server: &server,
        started,
        admission_slot,
        queue_wait_ms,
        request_timeout_ms: timeout.as_secs_f64() * 1000.0,
        attempt_index: input.attempt_index,
        timed_out,
    };

    let permit = match remaining_timeout(started, timeout).and_then(|remaining| {
        let root = admission_dir(std::path::Path::new(&input.journal_path));
        if input.platform == Platform::Ios
            && let Some(control) = control
        {
            let Some(retirement) = retirement.as_ref() else {
                return Err(RemainingTimeout::GenerationRetired);
            };
            let interrupted = || (control.cancelled)() || !retirement.is_live();
            return acquire_local_slot_checked(
                &root,
                1,
                Some(remaining),
                input.exclusive_admission,
                control.priority,
                &interrupted,
                &mut || {},
            )
            .map_err(|error| match error {
                CheckedAdmissionError::Cancelled if !(control.cancelled)() => {
                    RemainingTimeout::GenerationRetired
                }
                CheckedAdmissionError::Cancelled => RemainingTimeout::Cancelled,
                CheckedAdmissionError::Admission(AdmissionError::Timeout) => {
                    RemainingTimeout::AdmissionTimeout
                }
                CheckedAdmissionError::Admission(AdmissionError::Io(error)) => {
                    RemainingTimeout::AdmissionError(error.to_string())
                }
            });
        }
        acquire_local_slot(
            &root,
            server.parallel_slots,
            Some(remaining),
            input.exclusive_admission,
            solstone_core_journal_config::work_priority::WorkPriority::from_environment()
                .map_err(RemainingTimeout::AdmissionError)?,
        )
        .map_err(|error| match error {
            AdmissionError::Timeout => RemainingTimeout::AdmissionTimeout,
            AdmissionError::Io(error) => RemainingTimeout::AdmissionError(error.to_string()),
        })
    }) {
        Ok(permit) => permit,
        Err(RemainingTimeout::Cancelled) => {
            return cancelled_inference(context_for(None, elapsed_ms(started), false));
        }
        Err(RemainingTimeout::GenerationRetired) => {
            return failure(
                "model_not_ready",
                "local model runtime is stopping".into(),
                None,
            );
        }
        Err(RemainingTimeout::AdmissionTimeout) => {
            return failure_with_inference(
                Some("admission_timeout"),
                "Local inference queue exceeded its request deadline.".into(),
                context_for(None, elapsed_ms(started), true),
                "error",
                None,
                None,
            );
        }
        Err(RemainingTimeout::AdmissionError(detail)) => {
            return failure_with_inference(
                None,
                detail,
                context_for(None, elapsed_ms(started), false),
                "error",
                None,
                None,
            );
        }
        Err(RemainingTimeout::PostError(detail)) => {
            return failure_with_inference(
                None,
                detail,
                context_for(None, elapsed_ms(started), false),
                "error",
                None,
                None,
            );
        }
    };
    let admission_slot = permit.slot_index;
    let queue_wait_ms = permit.queue_wait_ms;
    let inference_context = context_for(Some(admission_slot), queue_wait_ms, false);
    let mut permit = Some(permit);
    // The accepted generation may have retired while this call was queued.
    // Never refresh/start a replacement while holding its compute slot.
    if let Some(retirement) = retirement.as_ref() {
        if control.is_some_and(|control| (control.cancelled)()) {
            return cancelled_inference(inference_context);
        }
        if !retirement.is_live() {
            return failure(
                "model_not_ready",
                "local model runtime is stopping".into(),
                None,
            );
        }
    }
    // Hold the permit through interpret and at most one empty_completion retry
    // POST, then release before returning the result.
    let fail_post = |error: RemainingTimeout| match error {
        RemainingTimeout::GenerationRetired => failure(
            "model_not_ready",
            "local model runtime is stopping".into(),
            None,
        ),
        RemainingTimeout::Cancelled => cancelled_inference(inference_context),
        RemainingTimeout::AdmissionTimeout => failure_with_inference(
            Some("admission_timeout"),
            "Local inference request exceeded its deadline before posting.".into(),
            context_for(Some(admission_slot), queue_wait_ms, true),
            "error",
            None,
            None,
        ),
        // A request that used its whole deadline ran out of time; it did not
        // lose its connection, whatever the transport called the error.
        RemainingTimeout::PostError(detail) if remaining_timeout(started, timeout).is_err() => {
            failure_with_inference(
                Some("local_request_timeout"),
                format!("Local inference request exceeded its deadline: {detail}"),
                context_for(Some(admission_slot), queue_wait_ms, true),
                "error",
                None,
                None,
            )
        }
        RemainingTimeout::PostError(detail) => failure_with_inference(
            Some("network_unreachable"),
            detail,
            inference_context,
            "error",
            None,
            None,
        ),
        RemainingTimeout::AdmissionError(detail) => {
            failure_with_inference(None, detail, inference_context, "error", None, None)
        }
    };
    let mut response = match post_completion(
        transport,
        &base_url,
        &prepared.body,
        started,
        timeout,
        auth_token.as_deref(),
    ) {
        Ok(response) => response,
        Err(error) => {
            if matches!(&error, RemainingTimeout::PostError(_)) {
                retire_ambiguous_request(&mut permit, retirement.as_deref());
            }
            return fail_post(error);
        }
    };
    if !(200..300).contains(&response.status) {
        retire_ambiguous_request(&mut permit, retirement.as_deref());
    }
    if !input.platform.requires_runtime_authority()
        && response.status == 401
        && let Some(auth) = authority.as_mut()
        && auth.refresh_if_needed().unwrap_or(false)
    {
        auth_token = Some(auth.token.clone());
        base_url = format!("http://{}:{}", input.bind_address, auth.port);
        match post_completion(
            transport,
            &base_url,
            &prepared.body,
            started,
            timeout,
            auth_token.as_deref(),
        ) {
            Ok(retry) => response = retry,
            Err(error) => return fail_post(error),
        }
    }
    let interpreted = match interpret_completion(&response) {
        CompletionInterpretation::Failed(CompletionError {
            reason_code: Some(reason),
            ..
        }) if reason == "empty_completion" && !input.platform.requires_runtime_authority() => {
            match post_completion(
                transport,
                &base_url,
                &prepared.body,
                started,
                timeout,
                auth_token.as_deref(),
            ) {
                Ok(retry) => interpret_completion(&retry),
                Err(error) => return fail_post(error),
            }
        }
        other => other,
    };
    drop(permit);

    let (parsed_response, server_fields) = match interpreted {
        CompletionInterpretation::Ready {
            parsed,
            server_fields,
        } => (parsed, server_fields),
        CompletionInterpretation::Failed(CompletionError {
            reason_code,
            detail,
            server_fields,
        }) => {
            return failure_with_inference(
                reason_code.as_deref(),
                detail,
                inference_context,
                "error",
                None,
                server_fields,
            );
        }
    };

    GenerateResult::Success(GenerateSuccess {
        schema: contract.schema_identifiers.result.clone(),
        outcome: outcome("success"),
        text: parsed_response.text,
        model: input.default_model_id,
        usage: parsed_response.usage,
        finish_reason: parsed_response.finish_reason.clone(),
        input_budget: prepared.input_budget,
        request_budget: prepared.request_budget,
        inference: inference(
            inference_context,
            "success",
            Some(parsed_response.finish_reason),
            None,
            server_fields,
        ),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreparedRequest {
    pub body: Value,
    pub input_budget: Option<InputBudget>,
    pub request_budget: RequestBudget,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContextWindow {
    pub window: u32,
    pub slots: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactTextCount {
    pub input_tokens: u32,
    pub window: u32,
    pub slots: u32,
}

impl ExactTextCount {
    pub fn completion_room(self) -> u32 {
        self.window
            .saturating_sub(self.input_tokens)
            .saturating_sub(SAFETY_MARGIN_TOKENS)
    }
}

/// Count-only admission result for callers that must plan lossless request batches.
///
/// This uses the same managed bundled-provider body and native count endpoint as
/// [`generate`], but never sends an inference request.
pub fn inspect_exact_text_admission(
    input: &GenerateInput,
) -> Result<ExactTextCount, GenerateError> {
    if !cfg!(target_os = "linux") || count_image_parts(&input.contents) != 0 {
        return Err(failure_error(
            "local_endpoint_contract_failed",
            "Exact text admission is available only for text-only managed Linux requests.".into(),
        ));
    }
    let mut transport = UreqTransport;
    let server = match connect(ConnectInput {
        schema: "solstone-local-connect-input-v1".into(),
        journal_path: input.journal_path.clone(),
        bind_address: input.bind_address,
        default_model_id: input.default_model_id.clone(),
        platform: input.platform,
    }) {
        ConnectOutcome::Ready { server } => server,
        ConnectOutcome::Loading { reason }
        | ConnectOutcome::NotReady { reason }
        | ConnectOutcome::Failed { reason } => {
            return Err(failure_error("local_endpoint_contract_failed", reason));
        }
    };
    let context = resolve_context_window(&server, &mut transport, None);
    let body = build_request_body(
        &server.served_model_id,
        build_messages(&input.contents, input.system_instruction.as_deref()),
        input.temperature,
        input.max_output_tokens,
        input.json_output,
        input.json_schema.as_ref(),
        true,
    );
    let input_tokens =
        count_input_tokens(&mut transport, &server.base_url, &body, None).map_err(|detail| {
            failure_error(
                "local_endpoint_contract_failed",
                format!("Managed local input-token count failed: {detail}"),
            )
        })?;
    Ok(ExactTextCount {
        input_tokens,
        window: context.window,
        slots: context.slots,
    })
}

struct AdmissionOptions {
    requested_max_output_tokens: u32,
    context: ContextWindow,
    input_budget: Option<InputBudget>,
    initial_input_tokens: Option<u32>,
    overflow_reason_code: &'static str,
    overflow_detail: &'static str,
}

fn admit_and_clamp_request_body<F>(
    mut body: Value,
    options: AdmissionOptions,
    mut count: F,
) -> Result<PreparedRequest, GenerateError>
where
    F: FnMut(&Value) -> Result<u32, String>,
{
    let count_body = |body: &Value, count: &mut F| {
        count(body).map_err(|detail| {
            failure_error(
                "local_endpoint_contract_failed",
                format!("Managed local input-token count failed: {detail}"),
            )
        })
    };
    let mut input_tokens = match options.initial_input_tokens {
        Some(tokens) => tokens,
        None => count_body(&body, &mut count)?,
    };
    let mut recounts = 0u8;
    let clamped_max_tokens = loop {
        let required = SAFETY_MARGIN_TOKENS
            .checked_add(MIN_COMPLETION_TOKENS)
            .and_then(|reserve| input_tokens.checked_add(reserve))
            .ok_or_else(|| {
                failure_error(
                    options.overflow_reason_code,
                    "Local request token arithmetic overflowed.".into(),
                )
            })?;
        if required > options.context.window {
            return Err(failure_error(
                options.overflow_reason_code,
                options.overflow_detail.into(),
            ));
        }
        let room = options
            .context
            .window
            .checked_sub(input_tokens)
            .and_then(|room| room.checked_sub(SAFETY_MARGIN_TOKENS))
            .expect("required admission arithmetic checked above");
        let clamped = options.requested_max_output_tokens.min(room);
        if body["max_tokens"].as_u64() == Some(u64::from(clamped)) {
            break clamped;
        }
        if recounts == 4 {
            return Err(failure_error(
                "local_endpoint_contract_failed",
                "Managed local input-token count did not stabilize for the final request body."
                    .into(),
            ));
        }
        body["max_tokens"] = json!(clamped);
        input_tokens = count_body(&body, &mut count)?;
        recounts += 1;
    };
    Ok(PreparedRequest {
        body,
        input_budget: options.input_budget,
        request_budget: RequestBudget {
            window: options.context.window,
            slots: options.context.slots,
            estimated_prompt_tokens: input_tokens,
            image_tokens: 0,
            clamped_max_tokens,
            requested_max_output_tokens: options.requested_max_output_tokens,
        },
    })
}

/// Build an unmodified text request and admit it using the provider's native
/// count of the exact OpenAI chat body. Input is never clipped or reordered.
///
/// Exact text admission is the first-tier admission path for text-only Linux requests.
/// Callers that can trim (such as [`generate_with`]) fall back to [`prepare_bundled_request`]
/// only when this function returns `context_budget_exceeded`. A `local_endpoint_contract_failed`
/// error is terminal and must not fall back. This function itself never trims.
pub fn prepare_exact_text_request<F>(
    input: &GenerateInput,
    server: &ConnectedServer,
    context: ContextWindow,
    mut count: F,
) -> Result<PreparedRequest, GenerateError>
where
    F: FnMut(&Value) -> Result<u32, String>,
{
    if count_image_parts(&input.contents) != 0 {
        return Err(failure_error(
            "local_endpoint_contract_failed",
            "Exact text admission does not cover image input.".into(),
        ));
    }
    let messages = build_messages(&input.contents, input.system_instruction.as_deref());
    let mut body = build_request_body(
        &server.served_model_id,
        messages,
        input.temperature,
        input.max_output_tokens,
        input.json_output,
        input.json_schema.as_ref(),
        true,
    );
    let mut input_budget = None;
    let mut initial_input_tokens = None;
    if let Some(text) = input.overflow_text.as_deref() {
        let alternative = replace_first_text(&input.contents, text)?;
        let raw_tokens = count(&body).map_err(|detail| {
            failure_error(
                "local_endpoint_contract_failed",
                format!("Managed local input-token count failed: {detail}"),
            )
        })?;
        initial_input_tokens = Some(raw_tokens);
        if !full_reply_fits(raw_tokens, 0, input.max_output_tokens, context.window) {
            body = build_request_body(
                &server.served_model_id,
                build_messages(&alternative, input.system_instruction.as_deref()),
                input.temperature,
                input.max_output_tokens,
                input.json_output,
                input.json_schema.as_ref(),
                true,
            );
            let tokens = count(&body).map_err(|detail| {
                failure_error(
                    "local_endpoint_contract_failed",
                    format!("Managed local input-token count failed: {detail}"),
                )
            })?;
            if !full_reply_fits(tokens, 0, input.max_output_tokens, context.window) {
                return Err(failure_error(
                    "context_budget_exceeded",
                    "Alternative local request input exceeds the full reply reservation.".into(),
                ));
            }
            initial_input_tokens = Some(tokens);
            input_budget = Some(overflow_budget(
                None,
                input.max_output_tokens,
                context.window,
            ));
        }
    }
    admit_and_clamp_request_body(
        body,
        AdmissionOptions {
            requested_max_output_tokens: input.max_output_tokens,
            context,
            input_budget,
            initial_input_tokens,
            overflow_reason_code: "context_budget_exceeded",
            overflow_detail: "Unmodified local request input exceeds the model context window.",
        },
        count,
    )
}

/// Build a bundled request from an injected tokenizer, without I/O other than that tokenizer.
pub fn prepare_bundled_request<F>(
    input: &GenerateInput,
    server: &ConnectedServer,
    context: ContextWindow,
    mut count: F,
) -> Result<PreparedRequest, GenerateError>
where
    F: FnMut(&str) -> u32,
{
    let image_tokens = ESTIMATED_IMAGE_TOKENS.saturating_mul(count_image_parts(&input.contents));
    let required = SAFETY_MARGIN_TOKENS + MIN_COMPLETION_TOKENS;
    if context.window.saturating_sub(image_tokens) < required || image_tokens > context.window {
        return Err(failure_error(
            "context_image_overflow",
            "Local request image content exceeds the local model context window.".into(),
        ));
    }
    let effective_window = context.window - image_tokens;
    let fit_window = if input.overflow_text.is_some() {
        context.window
    } else {
        effective_window
    };
    let (fitted_contents, input_budget) = fit_contents_with_overflow(
        &input.contents,
        input.overflow_text.as_deref(),
        input.system_instruction.as_deref(),
        input.max_output_tokens,
        fit_window,
        &mut count,
    )?;
    let messages = build_messages(&fitted_contents, input.system_instruction.as_deref());
    let estimated_prompt_tokens = count(&serialized_message_text(&messages));
    let room = context
        .window
        .saturating_sub(estimated_prompt_tokens)
        .saturating_sub(image_tokens)
        .saturating_sub(SAFETY_MARGIN_TOKENS);
    if context.window < estimated_prompt_tokens + image_tokens + SAFETY_MARGIN_TOKENS
        || room < MIN_COMPLETION_TOKENS
        || (input.overflow_text.is_some() && room < input.max_output_tokens)
    {
        return Err(failure_error(
            "context_fitted_overflow",
            "Local request prompt and image content exceed the local model context window.".into(),
        ));
    }
    let clamped_max_tokens = input.max_output_tokens.min(room);
    let request_budget = RequestBudget {
        window: context.window,
        slots: context.slots,
        estimated_prompt_tokens,
        image_tokens,
        clamped_max_tokens,
        requested_max_output_tokens: input.max_output_tokens,
    };
    Ok(PreparedRequest {
        body: build_request_body(
            &server.served_model_id,
            messages,
            input.temperature,
            clamped_max_tokens,
            input.json_output,
            input.json_schema.as_ref(),
            true,
        ),
        input_budget,
        request_budget,
    })
}

fn prepare_linux_text_overflow_fallback<T: GenerateTransport>(
    input: &GenerateInput,
    server: &ConnectedServer,
    context: ContextWindow,
    transport: &mut T,
    auth_token: Option<&str>,
) -> Result<PreparedRequest, GenerateError> {
    // Exact admission already selected the alternative. A rough text counter
    // must not reverse that decision and begin clipping the original instead.
    let mut selected;
    let used_overflow_text = input.overflow_text.is_some();
    let input = if let Some(text) = input.overflow_text.as_deref() {
        selected = input.clone();
        selected.contents = replace_first_text(&input.contents, text)?;
        &selected
    } else {
        input
    };
    let mut effective = context;
    for attempt in 0..=LINUX_TEXT_OVERFLOW_SHRINK_ATTEMPTS {
        let mut prepared = prepare_bundled_request(input, server, effective, |text| {
            count_tokens(transport, &server.base_url, text, auth_token)
        })?;
        if used_overflow_text {
            prepared.input_budget = Some(overflow_budget(
                prepared.input_budget,
                input.max_output_tokens,
                effective.window,
            ));
        }
        let loud_input_tokens =
            count_input_tokens(transport, &server.base_url, &prepared.body, auth_token).map_err(
                |detail| {
                    failure_error(
                        "local_endpoint_contract_failed",
                        format!(
                            "Managed local input-token recount failed after fallback trim: {detail}"
                        ),
                    )
                },
            )?;
        let reply_reserve = if used_overflow_text {
            input.max_output_tokens.max(MIN_COMPLETION_TOKENS)
        } else {
            MIN_COMPLETION_TOKENS
        };
        let required = SAFETY_MARGIN_TOKENS
            .checked_add(reply_reserve)
            .and_then(|reserve| loud_input_tokens.checked_add(reserve))
            .ok_or_else(|| {
                failure_error(
                    "context_fitted_overflow",
                    "Local request token arithmetic overflowed during fallback recount.".into(),
                )
            })?;
        if required <= context.window {
            return admit_and_clamp_request_body(
                prepared.body,
                AdmissionOptions {
                    requested_max_output_tokens: input.max_output_tokens,
                    context,
                    input_budget: prepared.input_budget,
                    initial_input_tokens: Some(loud_input_tokens),
                    overflow_reason_code: "context_fitted_overflow",
                    overflow_detail: "Local request prompt and image content exceed the local model context window.",
                },
                |body| count_input_tokens(transport, &server.base_url, body, auth_token),
            );
        }
        if attempt == LINUX_TEXT_OVERFLOW_SHRINK_ATTEMPTS {
            return Err(failure_error(
                "context_fitted_overflow",
                "Managed local input-token recount still exceeds the context window after fallback shrink attempts.".into(),
            ));
        }
        // The plain-text tokenizer cannot see fixed chat-body overhead such as
        // the response schema. Feed the exact native recount's overflow back
        // into the fitted window, while forcing material progress when the two
        // tokenizers disagree by only a small amount.
        let overflow = required.saturating_sub(context.window);
        let minimum_shrink = (effective.window / 8).max(1);
        let next = effective
            .window
            .saturating_sub(overflow.max(minimum_shrink));
        if next >= effective.window {
            return Err(failure_error(
                "context_fitted_overflow",
                "Fallback window shrink could not make further progress.".into(),
            ));
        }
        effective.window = next;
    }
    Err(failure_error(
        "context_fitted_overflow",
        "Managed local input-token recount exceeded all shrink attempts.".into(),
    ))
}

pub fn build_request_body(
    model: &str,
    messages: Vec<Value>,
    temperature: f64,
    max_tokens: u32,
    json_output: bool,
    json_schema: Option<&Value>,
    include_qwen_sampling_controls: bool,
) -> Value {
    let mut body = Map::new();
    body.insert("model".into(), Value::String(model.into()));
    body.insert("messages".into(), Value::Array(messages));
    body.insert("temperature".into(), json!(temperature));
    body.insert("max_tokens".into(), json!(max_tokens));
    body.insert("stream".into(), Value::Bool(false));
    if include_qwen_sampling_controls {
        body.insert(
            "chat_template_kwargs".into(),
            json!({"enable_thinking": false}),
        );
        body.insert("top_p".into(), json!(0.8));
        body.insert("top_k".into(), json!(20));
        body.insert("min_p".into(), json!(0.0));
        body.insert("presence_penalty".into(), json!(1.5));
    }
    if let Some(schema) = json_schema {
        body.insert(
            "response_format".into(),
            json!({
                "type": "json_schema",
                "json_schema": {
                    "name": "local_schema",
                    "schema": prepare_local_schema(schema),
                    "strict": true,
                }
            }),
        );
    } else if json_output {
        body.insert("response_format".into(), json!({"type": "json_object"}));
    }
    Value::Object(body)
}

pub fn build_messages(contents: &Value, system_instruction: Option<&str>) -> Vec<Value> {
    let mut messages = Vec::new();
    if let Some(instruction) = system_instruction.filter(|instruction| !instruction.is_empty()) {
        messages.push(json!({"role": "system", "content": instruction}));
    }
    match contents {
        Value::String(text) => messages.push(json!({"role": "user", "content": text})),
        Value::Array(items)
            if items
                .first()
                .and_then(Value::as_object)
                .is_some_and(|item| item.contains_key("role")) =>
        {
            for item in items {
                let item = item.as_object().expect("role-list item checked above");
                let role = item
                    .get("role")
                    .map(python_text)
                    .unwrap_or_else(|| "user".into());
                let content = item
                    .get("content")
                    .map(message_content)
                    .unwrap_or_else(|| Value::String(String::new()));
                messages.push(json!({"role": role, "content": content}));
            }
        }
        Value::Array(_) => {
            messages.push(json!({"role": "user", "content": message_content(contents)}))
        }
        value => messages.push(json!({"role": "user", "content": python_text(value)})),
    }
    messages
}

pub fn prepare_local_schema(schema: &Value) -> Value {
    let mut prepared = schema.clone();
    prepare_schema_node(&mut prepared);
    prepared
}

// The pinned llama-server grammar builder accepts a repetition bound of 1,999
// and rejects 2,000 with its sane-repetitions guard. Large canonical bounds
// remain enforced after generation; omitting only the unsupported wire hint is
// safer than either rejecting the entire request or silently lowering the
// product contract.
const LOCAL_SCHEMA_MAX_REPETITION_EXCLUSIVE: u64 = 2_000;

fn prepare_schema_node(node: &mut Value) {
    match node {
        Value::Object(object) => {
            // `x-truncate` is solstone's own post-hoc-truncation annotation (see
            // solstone-core-generate-wire::schema_validation), not a JSON Schema
            // keyword any provider's structured-output feature could act on; it
            // is never safe to forward. `pattern`/`minLength`/`maxLength` used to
            // be stripped here too, on the assumption the local llama-server
            // couldn't honor them via grammar. Direct measurements against the
            // pinned build (b10068, 571d0d540) show that it does enforce these
            // constraints, except that either length bound is rejected at 2,000
            // or above. Supported bounds therefore pass through, while larger
            // canonical bounds remain enforced by response validation after the
            // unsupported wire hint is omitted. The measured portable subset
            // shared by bundled and endpoint grammar engines excludes bare
            // `\d`/`\w`/`\s` regex
            // shorthand, independently anchored alternatives, and empty
            // alternation branches (write optional content as `^(X)?$`) -- see
            // `shipped_talent_schemas_stay_in_the_portable_local_regex_subset`
            // below for the cheap recurrence guard. Live grammar compilation
            // remains a separate integration proof.
            object.remove("x-truncate");
            for key in ["minLength", "maxLength"] {
                if object
                    .get(key)
                    .and_then(Value::as_u64)
                    .is_some_and(|bound| bound >= LOCAL_SCHEMA_MAX_REPETITION_EXCLUSIVE)
                {
                    object.remove(key);
                }
            }
            let array = matches!(object.get("type"), Some(Value::String(kind)) if kind == "array")
                || matches!(object.get("type"), Some(Value::Array(kinds)) if kinds.iter().any(|kind| kind == "array"));
            if array && !object.contains_key("maxItems") {
                object.insert("maxItems".into(), json!(LOCAL_SCHEMA_MAX_ITEMS));
            }
            for (key, value) in object.iter_mut() {
                if key != "const" && key != "enum" {
                    prepare_schema_node(value);
                }
            }
        }
        Value::Array(values) => values.iter_mut().for_each(prepare_schema_node),
        _ => {}
    }
}

fn post_completion<T: GenerateTransport>(
    transport: &mut T,
    base_url: &str,
    body: &Value,
    started: Instant,
    timeout: Duration,
    auth_token: Option<&str>,
) -> Result<HttpResponse, RemainingTimeout> {
    remaining_timeout(started, timeout).and_then(|remaining| {
        transport
            .post_json(
                base_url,
                "/v1/chat/completions",
                body,
                remaining,
                auth_token,
            )
            .map_err(RemainingTimeout::PostError)
    })
}

struct CompletionError {
    reason_code: Option<String>,
    detail: String,
    server_fields: Option<ServerInference>,
}

enum CompletionInterpretation {
    Ready {
        parsed: ParsedResponse,
        server_fields: Option<ServerInference>,
    },
    Failed(CompletionError),
}

fn interpret_completion(response: &HttpResponse) -> CompletionInterpretation {
    let parsed = serde_json::from_str::<Value>(&response.body);
    let server_fields = parsed.as_ref().ok().map(server_inference);
    if !(200..300).contains(&response.status) {
        let body_lower = response.body.to_ascii_lowercase();
        let error_type = parsed.as_ref().ok().and_then(bundled_error_type);
        let mlx_overflow = response.status == 400
            && error_type == Some("invalid_request_error")
            && parsed
                .as_ref()
                .ok()
                .and_then(|body| body.pointer("/error/message"))
                .and_then(Value::as_str)
                == Some("prepared prompt exceeds the context capacity");
        let reason_code = if mlx_overflow
            || (contains_context_pattern(&body_lower)
                && error_type == Some("exceed_context_size_error"))
        {
            Some("context_server_overflow")
        } else if contains_context_pattern(&body_lower) {
            Some("capacity_exhausted")
        } else {
            None
        };
        let detail = match reason_code {
            Some("context_server_overflow") => {
                "Local request exceeded the model context window after fitting.".into()
            }
            Some("capacity_exhausted") => CAPACITY_EXHAUSTED_MESSAGE.into(),
            _ => format!("Local server returned HTTP {}.", response.status),
        };
        return CompletionInterpretation::Failed(CompletionError {
            reason_code: reason_code.map(str::to_owned),
            detail,
            server_fields,
        });
    }
    let data = match parsed {
        Ok(data) => data,
        Err(error) => {
            return CompletionInterpretation::Failed(CompletionError {
                reason_code: None,
                detail: format!("Local model response was not valid JSON: {error}"),
                server_fields: None,
            });
        }
    };
    match parse_response(&data) {
        Ok(parsed_response) => CompletionInterpretation::Ready {
            parsed: parsed_response,
            server_fields,
        },
        Err((reason_code, detail)) => CompletionInterpretation::Failed(CompletionError {
            reason_code: Some(reason_code),
            detail,
            server_fields,
        }),
    }
}

pub fn parse_response(data: &Value) -> Result<ParsedResponse, (String, String)> {
    let choices = data
        .get("choices")
        .and_then(Value::as_array)
        .ok_or_else(|| ("response_invalid".into(), "No response from model.".into()))?;
    if choices.is_empty() {
        return Err(("empty_completion".into(), "No response from model.".into()));
    }
    let choice = choices[0].as_object().ok_or_else(|| {
        (
            "response_invalid".into(),
            "Malformed model response.".into(),
        )
    })?;
    let (text, thinking_chars) = choice
        .get("message")
        .and_then(Value::as_object)
        .map(separate_thinking)
        .unwrap_or_default();
    let finish_reason = normalize_finish_reason(choice.get("finish_reason"))?;
    Ok(ParsedResponse {
        text,
        usage: extract_usage(data).map(|usage| with_thinking_estimate(usage, thinking_chars)),
        finish_reason,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedResponse {
    pub text: String,
    pub usage: Option<Usage>,
    pub finish_reason: String,
}

pub fn normalize_finish_reason(raw: Option<&Value>) -> Result<String, (String, String)> {
    let raw = raw
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            (
                "response_invalid".into(),
                "Local model response did not include a finish reason.".into(),
            )
        })?;
    let reason = raw.to_ascii_lowercase();
    let normalized = match reason.as_str() {
        "stop" => "stop",
        "length" | "max_tokens" => "max_tokens",
        "content_filter" => "content_filter",
        "tool_calls" | "function_call" => {
            return Err((
                "response_invalid".into(),
                format!("Local model returned unsupported finish reason: {reason}"),
            ));
        }
        _ => {
            return Err((
                "response_invalid".into(),
                format!("Local model returned unknown finish reason: {reason}"),
            ));
        }
    };
    if local_generate()
        .finish_reasons
        .iter()
        .any(|value| value == normalized)
    {
        Ok(normalized.into())
    } else {
        Err((
            "response_invalid".into(),
            "Local result fixture has no finish reason.".into(),
        ))
    }
}

pub fn compute_input_budget(max_output_tokens: u32, window: u32) -> u32 {
    window.saturating_sub(
        max_output_tokens.min(window / OUTPUT_RESERVE_DIVISOR) + SAFETY_MARGIN_TOKENS,
    )
}

pub fn split_entries(block: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut current = String::new();
    for line in block.split_inclusive('\n') {
        if is_entry_header(line) && !current.is_empty() {
            entries.push(std::mem::take(&mut current));
        }
        current.push_str(line);
    }
    if !current.is_empty() {
        entries.push(current);
    }
    entries
}

/// Longest character-suffix of `entry` whose token count fits `available`.
///
/// Returns `None` when not even one character fits.
fn fit_entry_tail<F>(entry: &str, available: u32, count: &mut F) -> Option<String>
where
    F: FnMut(&str) -> u32,
{
    if available == 0 {
        return None;
    }
    let characters = entry.chars().collect::<Vec<_>>();
    let (mut low, mut high) = (0_usize, characters.len());
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        let candidate = characters[characters.len() - middle..]
            .iter()
            .collect::<String>();
        if count(&candidate) <= available {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    (low > 0).then(|| characters[characters.len() - low..].iter().collect())
}

pub fn fit_contents<F>(
    contents: &Value,
    system_instruction: Option<&str>,
    max_output_tokens: u32,
    window: u32,
    count: &mut F,
) -> Result<(Value, Option<InputBudget>), GenerateError>
where
    F: FnMut(&str) -> u32,
{
    fit_contents_at_budget(
        contents,
        system_instruction,
        compute_input_budget(max_output_tokens, window),
        count,
    )
}

fn fit_contents_at_budget<F>(
    contents: &Value,
    system_instruction: Option<&str>,
    budget: u32,
    count: &mut F,
) -> Result<(Value, Option<InputBudget>), GenerateError>
where
    F: FnMut(&str) -> u32,
{
    let (block, preserved, rebuild): (&str, Vec<String>, RebuildContents) = match contents {
        Value::String(block) => (
            block,
            vec![system_instruction.unwrap_or_default().into()],
            Box::new(Value::String),
        ),
        Value::Array(items)
            if items
                .first()
                .and_then(Value::as_object)
                .is_some_and(|item| {
                    !item.contains_key("role")
                        && item.get("type").and_then(Value::as_str) == Some("text")
                        && item.get("text").is_some_and(Value::is_string)
                }) =>
        {
            let block = items[0]["text"]
                .as_str()
                .expect("first text part checked above");
            let mut preserved = vec![system_instruction.unwrap_or_default().into()];
            preserved.extend(
                items[1..]
                    .iter()
                    .filter(|item| image_part(item).is_none())
                    .map(python_text),
            );
            let first = items[0].clone();
            let trailing = items[1..].to_vec();
            (
                block,
                preserved,
                Box::new(move |fitted| {
                    let mut first = first.clone();
                    first["text"] = Value::String(fitted);
                    let mut output = Vec::with_capacity(trailing.len() + 1);
                    output.push(first);
                    output.extend(trailing.clone());
                    Value::Array(output)
                }),
            )
        }
        Value::Array(items) if items.first().is_some_and(Value::is_string) => {
            let block = items[0].as_str().expect("first item checked");
            let mut preserved = vec![system_instruction.unwrap_or_default().into()];
            preserved.extend(
                items[1..]
                    .iter()
                    .filter(|item| image_part(item).is_none())
                    .map(python_text),
            );
            let trailing = items[1..].to_vec();
            (
                block,
                preserved,
                Box::new(move |fitted| {
                    let mut output = Vec::with_capacity(trailing.len() + 1);
                    output.push(Value::String(fitted));
                    output.extend(trailing.clone());
                    Value::Array(output)
                }),
            )
        }
        _ => return Ok((contents.clone(), None)),
    };
    let preserved_tokens = preserved
        .iter()
        .filter(|text| !text.is_empty())
        .map(|text| count(text))
        .sum::<u32>();
    if preserved_tokens >= budget {
        return Err(failure_error(
            "context_preserved_overflow",
            "Local request system instruction and preserved prompt content exceed the model context window.".into(),
        ));
    }
    let entries = dedup_adjacent(split_entries(block));
    let fitted_block = entries.concat();
    if preserved_tokens + count(&fitted_block) <= budget {
        return Ok((rebuild(fitted_block), None));
    }
    let marker = format!("{TRUNCATION_MARKER}\n\n");
    let available = budget
        .saturating_sub(preserved_tokens)
        .saturating_sub(count(&marker));
    let mut running = 0;
    let mut kept_reversed = Vec::new();
    for entry in entries.iter().rev() {
        let tokens = count(entry);
        if running + tokens > available {
            break;
        }
        kept_reversed.push(entry.clone());
        running += tokens;
    }
    kept_reversed.reverse();
    // Entries are kept whole, so a block with no `##` headers is one entry and
    // nothing fits: the prompt would reduce to the truncation marker alone and the
    // model would answer confidently about no content at all. Keep the tail of the
    // most recent entry instead -- the part a reader would keep if forced to cut.
    // Entries are kept whole, so a block with no `##` headers is one entry and
    // nothing fits: the prompt would reduce to the truncation marker alone and the
    // model would answer confidently about no content at all. Keep the tail of the
    // most recent entry instead -- the part a reader would keep if forced to cut.
    let mut partial_dropped_chars = 0;
    if kept_reversed.is_empty()
        && let Some(last) = entries.last()
        && let Some(tail) = fit_entry_tail(last, available, count)
    {
        partial_dropped_chars = last.chars().count() - tail.chars().count();
        kept_reversed.push(tail);
    }
    let dropped_entries = entries.len() - kept_reversed.len();
    let dropped_chars = entries[..dropped_entries]
        .iter()
        .map(|entry| entry.chars().count())
        .sum::<usize>()
        + partial_dropped_chars;
    let mut new_block = marker;
    new_block.push_str(&kept_reversed.concat());
    Ok((
        rebuild(new_block),
        Some(InputBudget {
            clipped: true,
            used_overflow_text: false,
            dropped_chars,
            dropped_entries,
            budget_tokens: budget,
        }),
    ))
}

/// Try the original request with its full reply reserve before replacing its
/// first text part. Fitting and loss counts apply only to the selected text.
pub fn fit_contents_with_overflow<F>(
    contents: &Value,
    overflow_text: Option<&str>,
    system_instruction: Option<&str>,
    max_output_tokens: u32,
    window: u32,
    count: &mut F,
) -> Result<(Value, Option<InputBudget>), GenerateError>
where
    F: FnMut(&str) -> u32,
{
    let Some(text) = overflow_text else {
        return fit_contents(
            contents,
            system_instruction,
            max_output_tokens,
            window,
            count,
        );
    };
    let alternative = replace_first_text(contents, text)?;
    let image_tokens = ESTIMATED_IMAGE_TOKENS.saturating_mul(count_image_parts(contents));
    let mut fits_whole = |candidate: &Value| {
        let messages = build_messages(candidate, system_instruction);
        full_reply_fits(
            count(&serialized_message_text(&messages)),
            image_tokens,
            max_output_tokens,
            window,
        )
    };
    if fits_whole(contents) {
        return Ok((contents.clone(), None));
    }
    if fits_whole(&alternative) {
        return Ok((
            alternative,
            Some(overflow_budget(None, max_output_tokens, window)),
        ));
    }
    let available = full_input_budget(max_output_tokens, window.saturating_sub(image_tokens));
    let mut fit_budget = available;
    // Entry fitting counts preserved parts separately. Recount their complete
    // rendering too, including separators and tokenizer boundary effects.
    for _ in 0..=LINUX_TEXT_OVERFLOW_SHRINK_ATTEMPTS {
        let (fitted, budget) =
            fit_contents_at_budget(&alternative, system_instruction, fit_budget, count)?;
        let tokens = count(&serialized_message_text(&build_messages(
            &fitted,
            system_instruction,
        )));
        if tokens <= available {
            return Ok((
                fitted,
                Some(overflow_budget(budget, max_output_tokens, window)),
            ));
        }
        let next = fit_budget.saturating_sub(tokens - available);
        if next == 0 || next >= fit_budget {
            break;
        }
        fit_budget = next;
    }
    Err(failure_error(
        "context_fitted_overflow",
        "Alternative local request cannot retain the full reply reservation.".into(),
    ))
}

fn full_reply_fits(prompt: u32, images: u32, reply: u32, window: u32) -> bool {
    prompt
        .checked_add(images)
        .and_then(|tokens| tokens.checked_add(reply.max(MIN_COMPLETION_TOKENS)))
        .and_then(|tokens| tokens.checked_add(SAFETY_MARGIN_TOKENS))
        .is_some_and(|tokens| tokens <= window)
}

fn full_input_budget(reply: u32, window: u32) -> u32 {
    window
        .saturating_sub(reply.max(MIN_COMPLETION_TOKENS))
        .saturating_sub(SAFETY_MARGIN_TOKENS)
}

fn overflow_budget(budget: Option<InputBudget>, reply: u32, window: u32) -> InputBudget {
    let mut budget = budget.unwrap_or(InputBudget {
        clipped: false,
        used_overflow_text: false,
        dropped_chars: 0,
        dropped_entries: 0,
        budget_tokens: full_input_budget(reply, window),
    });
    budget.used_overflow_text = true;
    budget
}

fn replace_first_text(contents: &Value, text: &str) -> Result<Value, GenerateError> {
    let mut alternative = contents.clone();
    match &mut alternative {
        Value::String(value) => *value = text.to_owned(),
        Value::Array(parts) => match parts.first_mut() {
            Some(Value::String(value)) => *value = text.to_owned(),
            Some(Value::Object(part))
                if !part.contains_key("role")
                    && part.get("type").and_then(Value::as_str) == Some("text")
                    && part.get("text").is_some_and(Value::is_string) =>
            {
                part.insert("text".to_owned(), json!(text));
            }
            _ => return Err(invalid_overflow_text()),
        },
        _ => return Err(invalid_overflow_text()),
    }
    Ok(alternative)
}

fn invalid_overflow_text() -> GenerateError {
    failure_error(
        "local_endpoint_contract_failed",
        "overflow_text requires the first content part to be text.".into(),
    )
}

fn resolve_context_window<T: GenerateTransport>(
    server: &ConnectedServer,
    transport: &mut T,
    auth_token: Option<&str>,
) -> ContextWindow {
    // Keep ConnectOutcome's established wire shape unchanged: readiness and capacity come from
    // connect(), while this one extra /props read supplies n_ctx for budget fitting.
    if let Ok(response) = transport.get(
        &server.base_url,
        "/props",
        Duration::from_secs(1),
        auth_token,
    ) && response.status == 200
        && let Ok(props) = serde_json::from_str::<Value>(&response.body)
        && let Some(context) = props_context(&props)
    {
        let slots = props_slots(&props).unwrap_or(FLOOR_PARALLEL_SLOTS);
        return ContextWindow {
            window: context / slots,
            slots,
        };
    }
    ContextWindow {
        window: FLOOR_CONTEXT_TOKENS,
        slots: FLOOR_PARALLEL_SLOTS,
    }
}

fn count_tokens<T: GenerateTransport>(
    transport: &mut T,
    base_url: &str,
    text: &str,
    auth_token: Option<&str>,
) -> u32 {
    let response = transport.post_json(
        base_url,
        "/tokenize",
        &json!({"content": text}),
        TOKENIZE_TIMEOUT,
        auth_token,
    );
    response
        .ok()
        .filter(|response| (200..300).contains(&response.status))
        .and_then(|response| serde_json::from_str::<Value>(&response.body).ok())
        .and_then(|body| {
            body.get("tokens")
                .and_then(Value::as_array)
                .map(|tokens| tokens.len())
        })
        .and_then(|tokens| u32::try_from(tokens).ok())
        .unwrap_or_else(|| solstone_core_tokens::count(text))
}

/// Ask the managed provider to count the exact chat-completion body it will
/// receive. There is deliberately no tokenizer or character-count fallback.
pub fn count_input_tokens<T: GenerateTransport>(
    transport: &mut T,
    base_url: &str,
    body: &Value,
    auth_token: Option<&str>,
) -> Result<u32, String> {
    let response = transport.post_json(
        base_url,
        "/v1/chat/completions/input_tokens",
        body,
        TOKENIZE_TIMEOUT,
        auth_token,
    )?;
    if response.status != 200 {
        return Err(format!("HTTP {}", response.status));
    }
    let value = serde_json::from_str::<Value>(&response.body)
        .map_err(|error| format!("invalid JSON: {error}"))?;
    if value.get("object").and_then(Value::as_str) != Some("response.input_tokens") {
        return Err("unexpected count response object".into());
    }
    value
        .get("input_tokens")
        .and_then(Value::as_u64)
        .and_then(|tokens| u32::try_from(tokens).ok())
        .ok_or_else(|| "missing or invalid input_tokens".into())
}

fn request(
    method: &str,
    base_url: &str,
    path: &str,
    body: Option<&Value>,
    timeout: Duration,
    auth_token: Option<&str>,
) -> Result<HttpResponse, String> {
    let config = solstone_core_https::agent_config()
        .proxy(None)
        .http_status_as_error(false)
        .timeout_connect(Some(timeout))
        .timeout_recv_response(Some(timeout))
        .timeout_recv_body(Some(timeout))
        .timeout_global(Some(timeout))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let url = format!("{base_url}{path}");
    let response = match (method, body) {
        ("get", None) => {
            let mut req = agent.get(&url);
            if let Some(token) = auth_token.filter(|t| !t.is_empty()) {
                req = req.header("Authorization", &format!("Bearer {token}"));
            }
            req.call()
        }
        ("post", Some(body)) => {
            let mut req = agent.post(&url).header("Content-Type", "application/json");
            if let Some(token) = auth_token.filter(|t| !t.is_empty()) {
                req = req.header("Authorization", &format!("Bearer {token}"));
            }
            req.send(serde_json::to_string(body).expect("JSON value serializes"))
        }
        _ => unreachable!("generate transport uses GET or JSON POST"),
    }
    .map_err(|error| error.to_string())?;
    let status = response.status().as_u16();
    let body = response
        .into_body()
        .read_to_string()
        .map_err(|error| error.to_string())?;
    Ok(HttpResponse { status, body })
}

fn props_context(props: &Value) -> Option<u32> {
    props
        .get("n_ctx")
        .or_else(|| {
            props
                .get("default_generation_settings")
                .and_then(Value::as_object)
                .and_then(|settings| settings.get("n_ctx"))
        })
        .and_then(value_u32)
        .filter(|value| *value > 0)
}

fn value_u32(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
}

fn model_content_parts(values: &[Value]) -> &[Value] {
    let empty_typed_text = |value: &Value| {
        value.get("role").is_none()
            && value.get("type").and_then(Value::as_str) == Some("text")
            && value.get("text").and_then(Value::as_str) == Some("")
    };
    if values.first().is_some_and(empty_typed_text)
        && values[1..].iter().any(|value| {
            value.as_str().is_some_and(|text| !text.is_empty())
                || (value.get("role").is_none()
                    && value.get("type").and_then(Value::as_str) == Some("text")
                    && value
                        .get("text")
                        .and_then(Value::as_str)
                        .is_some_and(|text| !text.is_empty()))
                || image_part(value).is_some()
        })
    {
        &values[1..]
    } else {
        values
    }
}

fn message_content(value: &Value) -> Value {
    if contains_image(value) {
        Value::Array(content_parts(value))
    } else if value.is_string() {
        value.clone()
    } else if let Value::Array(values) = value {
        Value::String(
            model_content_parts(values)
                .iter()
                .map(python_text)
                .collect::<Vec<_>>()
                .join("\n"),
        )
    } else {
        Value::String(python_text(value))
    }
}

fn content_parts(value: &Value) -> Vec<Value> {
    if let Some((mime_type, data)) = image_part(value) {
        return vec![
            json!({"type": "image_url", "image_url": {"url": format!("data:{mime_type};base64,{data}")}}),
        ];
    }
    if let Value::Array(values) = value {
        return model_content_parts(values)
            .iter()
            .flat_map(content_parts)
            .collect();
    }
    vec![json!({"type": "text", "text": python_text(value)})]
}

fn contains_image(value: &Value) -> bool {
    image_part(value).is_some()
        || match value {
            Value::Object(object) => object.values().any(contains_image),
            Value::Array(values) => values.iter().any(contains_image),
            _ => false,
        }
}

fn image_part(value: &Value) -> Option<(&str, &str)> {
    let object = value.as_object()?;
    (object.get("type")?.as_str()? == "image").then_some((
        object.get("mime_type")?.as_str()?,
        object.get("data")?.as_str()?,
    ))
}

pub fn count_image_parts(value: &Value) -> u32 {
    u32::from(image_part(value).is_some())
        + match value {
            Value::Object(object) => object.values().map(count_image_parts).sum(),
            Value::Array(values) => values.iter().map(count_image_parts).sum(),
            _ => 0,
        }
}

pub fn serialized_message_text(messages: &[Value]) -> String {
    let mut text = Vec::new();
    for message in messages {
        match message.get("content") {
            Some(Value::String(content)) => text.push(content.clone()),
            Some(Value::Array(parts)) => text.extend(parts.iter().filter_map(|part| {
                (part.get("type") == Some(&Value::String("text".into())))
                    .then(|| part.get("text").and_then(Value::as_str).map(str::to_owned))
                    .flatten()
            })),
            _ => {}
        }
    }
    text.join("\n")
}

/// Split a chat message into its visible text and the size of any thinking it
/// carried. A model that thinks on its own returns that thinking either as a
/// separate `reasoning_content` (or `reasoning`) field or inline, as a leading
/// `<think>…</think>` block in `content`. Neither is ever talent output. An
/// unclosed block means the ceiling was reached mid-thought: nothing visible.
pub fn separate_thinking(message: &Map<String, Value>) -> (String, usize) {
    let content = message
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut thinking_chars = ["reasoning_content", "reasoning"]
        .iter()
        .filter_map(|key| message.get(*key).and_then(Value::as_str))
        .map(|text| text.chars().count())
        .max()
        .unwrap_or(0);
    let trimmed = content.trim_start();
    let Some(rest) = trimmed.strip_prefix(THINK_OPEN) else {
        return (content.to_owned(), thinking_chars);
    };
    match rest.split_once(THINK_CLOSE) {
        Some((thought, visible)) => {
            thinking_chars += thought.chars().count();
            (visible.trim_start().to_owned(), thinking_chars)
        }
        None => (String::new(), thinking_chars + rest.chars().count()),
    }
}

/// Fill in reasoning tokens from the thinking text when the server gave no count.
pub fn with_thinking_estimate(mut usage: Usage, thinking_chars: usize) -> Usage {
    if usage.reasoning_tokens.is_none() && thinking_chars > 0 {
        // Only the character count survives, so this stays a rough three characters a token.
        let estimate = u64::try_from(thinking_chars.div_ceil(3)).unwrap_or(u64::MAX);
        usage.reasoning_tokens = Some(if usage.output_tokens > 0 {
            estimate.min(usage.output_tokens)
        } else {
            estimate
        });
    }
    usage
}

const THINK_OPEN: &str = "<think>";
const THINK_CLOSE: &str = "</think>";

pub(crate) fn extract_usage(data: &Value) -> Option<Usage> {
    let usage = data.get("usage")?.as_object()?;
    let input_tokens = integer_or_zero(usage.get("prompt_tokens"));
    let output_tokens = integer_or_zero(usage.get("completion_tokens"));
    let total_tokens = usage
        .get("total_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(input_tokens + output_tokens);
    let cached_tokens = usage
        .get("prompt_tokens_details")
        .and_then(Value::as_object)
        .and_then(|details| details.get("cached_tokens"))
        .and_then(Value::as_u64)
        .filter(|tokens| *tokens != 0);
    let reasoning_tokens = usage
        .get("completion_tokens_details")
        .and_then(Value::as_object)
        .and_then(|details| details.get("reasoning_tokens"))
        .and_then(Value::as_u64)
        .filter(|tokens| *tokens != 0);
    Some(Usage {
        input_tokens,
        output_tokens,
        total_tokens,
        cached_tokens,
        reasoning_tokens,
    })
}

pub(crate) fn integer_or_zero(value: Option<&Value>) -> u64 {
    value.and_then(Value::as_u64).unwrap_or(0)
}

fn bundled_error_type(data: &Value) -> Option<&str> {
    data.get("error")?.as_object()?.get("type")?.as_str()
}

fn contains_context_pattern(text: &str) -> bool {
    CONTEXT_PATTERNS
        .iter()
        .any(|pattern| text.contains(pattern))
}

fn server_inference(data: &Value) -> ServerInference {
    let timings = data.get("timings").and_then(Value::as_object);
    let usage = data.get("usage").and_then(Value::as_object);
    let prompt_details = usage
        .and_then(|usage| usage.get("prompt_tokens_details"))
        .and_then(Value::as_object);
    let cached = timings
        .and_then(|timings| number(timings.get("cache_n")))
        .or_else(|| prompt_details.and_then(|details| number(details.get("cached_tokens"))));
    let selected_slot = number(data.get("id_slot"))
        .or_else(|| number(data.get("slot_id")))
        .or_else(|| timings.and_then(|timings| number(timings.get("slot_id"))));
    let prompt_eval_ms = timings.and_then(|timings| number(timings.get("prompt_ms")));
    let generation_ms = timings.and_then(|timings| number(timings.get("predicted_ms")));
    ServerInference {
        prompt_eval_ms,
        generation_ms,
        server_total_ms: (prompt_eval_ms.is_some() || generation_ms.is_some())
            .then(|| prompt_eval_ms.unwrap_or(0.0) + generation_ms.unwrap_or(0.0)),
        prompt_tokens: usage
            .and_then(|usage| number(usage.get("prompt_tokens")))
            .or_else(|| timings.and_then(|timings| number(timings.get("prompt_n")))),
        generated_tokens: usage
            .and_then(|usage| number(usage.get("completion_tokens")))
            .or_else(|| timings.and_then(|timings| number(timings.get("predicted_n")))),
        prompt_cached_tokens: cached,
        selected_slot,
        prompt_cache_state: if cached.is_some_and(|cached| cached > 0.0) {
            "warm".into()
        } else if cached.is_some() {
            "cold".into()
        } else {
            "unknown".into()
        },
    }
}

fn number(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| match value {
        Value::Number(number) => number.as_f64(),
        _ => None,
    })
}

fn connect_failure(code: &str, detail: String) -> GenerateResult {
    log::warn!("local generation unavailable stage=connect code={code}");
    failure(code, detail, None)
}

fn failure(reason_code: &str, detail: String, inference: Option<Inference>) -> GenerateResult {
    GenerateResult::Failure(failure_record(reason_code, detail, inference))
}

fn failure_error(reason_code: &str, detail: String) -> GenerateError {
    debug_assert!(local_generate().reason_codes.contains_key(reason_code));
    GenerateError {
        reason_code: reason_code.into(),
        detail,
    }
}

fn failure_record(
    reason_code: &str,
    detail: String,
    inference: Option<Inference>,
) -> GenerateFailure {
    debug_assert!(local_generate().reason_codes.contains_key(reason_code));
    GenerateFailure {
        schema: local_generate().schema_identifiers.result.clone(),
        outcome: outcome("failure"),
        reason_code: Some(reason_code.into()),
        detail,
        inference,
    }
}

#[derive(Clone, Copy)]
struct InferenceContext<'a> {
    server: &'a ConnectedServer,
    started: Instant,
    admission_slot: Option<u32>,
    queue_wait_ms: f64,
    request_timeout_ms: f64,
    attempt_index: u32,
    timed_out: bool,
}

fn failure_with_inference(
    reason_code: Option<&str>,
    detail: String,
    context: InferenceContext<'_>,
    inference_outcome: &str,
    finish_reason: Option<String>,
    server_fields: Option<ServerInference>,
) -> GenerateResult {
    // One bounded non-content failure observation. Do not log the failure
    // detail, profile, model/path, request ID, credentials or request contents.
    let timing = failure_timing(context, elapsed_ms(context.started));
    log::warn!(target: "solstone_core_local", "local_inference_failure {timing}");
    if let Some(reason_code) = reason_code {
        debug_assert!(local_generate().reason_codes.contains_key(reason_code));
    }
    GenerateResult::Failure(GenerateFailure {
        schema: local_generate().schema_identifiers.result.clone(),
        outcome: outcome("failure"),
        reason_code: reason_code.map(str::to_owned),
        detail,
        inference: Some(inference(
            context,
            inference_outcome,
            finish_reason,
            reason_code.map(str::to_owned),
            server_fields,
        )),
    })
}

fn retire_ambiguous_request(
    permit: &mut Option<crate::admission::LocalSlotPermit>,
    retirement: Option<&crate::embedded::InferenceRetirement>,
) {
    // A disconnected/failed POST may leave native compute alive. Its exact
    // authority takes the slot before this call returns and retires through
    // the coordinator. Rare interruptions therefore cost a model reload;
    // successful completions preserve the warm generation and Brain choice.
    if let Some(retirement) = retirement {
        retirement.request(permit.take().expect("admitted request owns its permit"));
    }
}

fn cancelled_inference(context: InferenceContext<'_>) -> GenerateResult {
    let mut result = failure_with_inference(
        None,
        "request cancelled".into(),
        context,
        "cancelled",
        None,
        None,
    );
    if let GenerateResult::Failure(failure) = &mut result
        && let Some(inference) = &mut failure.inference
    {
        inference.cancelled = true;
    }
    result
}

fn failure_timing(context: InferenceContext<'_>, client_total_ms: f64) -> Value {
    json!({
        "phase": if context.admission_slot.is_some() { "admitted" } else { "admission" },
        "admission_slot": context.admission_slot,
        "queue_wait_ms": context.queue_wait_ms,
        "client_total_ms": client_total_ms,
        "deadline_ms": context.request_timeout_ms,
        "timed_out": context.timed_out,
        "attempt": context.attempt_index,
    })
}

fn inference(
    context: InferenceContext<'_>,
    outcome_value: &str,
    finish_reason: Option<String>,
    reason_code: Option<String>,
    server_fields: Option<ServerInference>,
) -> Inference {
    Inference {
        profile: context.server.profile.clone(),
        serving_capacity: context.server.parallel_slots,
        capacity_source: context.server.capacity_source.clone(),
        admission_slot: context.admission_slot,
        queue_wait_ms: context.queue_wait_ms,
        client_total_ms: elapsed_ms(context.started),
        retry_index: Some(context.attempt_index),
        outcome: outcome_value.into(),
        finish_reason,
        reason_code,
        timed_out: context.timed_out,
        cancelled: false,
        server: server_fields,
    }
}

enum RemainingTimeout {
    GenerationRetired,
    Cancelled,
    AdmissionTimeout,
    AdmissionError(String),
    PostError(String),
}

fn remaining_timeout(started: Instant, timeout: Duration) -> Result<Duration, RemainingTimeout> {
    timeout
        .checked_sub(started.elapsed())
        .filter(|remaining| !remaining.is_zero())
        .ok_or(RemainingTimeout::AdmissionTimeout)
}

fn elapsed_ms(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1_000.0
}

fn outcome(name: &str) -> String {
    local_generate()
        .outcomes
        .iter()
        .find(|value| value.as_str() == name)
        .cloned()
        .expect("local generate fixture must define required outcome")
}

fn dedup_adjacent(entries: Vec<String>) -> Vec<String> {
    let mut deduped = Vec::new();
    for entry in entries {
        if deduped.last() == Some(&entry) {
            continue;
        }
        deduped.push(entry);
    }
    deduped
}

fn is_entry_header(line: &str) -> bool {
    let mut chars = line.chars();
    let (first, second, third, fourth) = (chars.next(), chars.next(), chars.next(), chars.next());
    first == Some('#')
        && second == Some('#')
        && (third.is_some_and(char::is_whitespace)
            || (third == Some('#') && fourth.is_some_and(char::is_whitespace)))
}

fn python_text(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Null => "None".into(),
        Value::Bool(value) => if *value { "True" } else { "False" }.into(),
        Value::Number(value) => value.to_string(),
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(python_text)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Value::Object(object) => format!(
            "{{{}}}",
            object
                .iter()
                .map(|(key, value)| format!("'{key}': {}", python_text(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn completion(message: Value, finish: &str, usage: Value) -> Value {
        json!({"choices": [{"message": message, "finish_reason": finish}], "usage": usage})
    }

    #[test]
    fn failure_timing_has_only_bounded_operational_fields() {
        let mut server = server();
        server.profile = "private owner path and request content must stay private".into();
        let context = InferenceContext {
            server: &server,
            started: Instant::now(),
            admission_slot: Some(0),
            queue_wait_ms: 25.0,
            request_timeout_ms: 480_000.0,
            attempt_index: 0,
            timed_out: true,
        };
        let value = failure_timing(context, 480_001.0);
        assert_eq!(value["phase"], "admitted");
        assert_eq!(value["queue_wait_ms"], 25.0);
        assert_eq!(value["deadline_ms"], 480_000.0);
        assert_eq!(value["client_total_ms"], 480_001.0);
        assert_eq!(value["timed_out"], true);
        let allowed = [
            "phase",
            "admission_slot",
            "queue_wait_ms",
            "client_total_ms",
            "deadline_ms",
            "timed_out",
            "attempt",
        ];
        assert!(
            value
                .as_object()
                .unwrap()
                .keys()
                .all(|key| allowed.contains(&key.as_str()))
        );
        assert!(!value.to_string().contains("private"));
        let queued = failure_timing(
            InferenceContext {
                admission_slot: None,
                ..context
            },
            10.0,
        );
        assert_eq!(queued["phase"], "admission");
        assert!(queued["admission_slot"].is_null());
    }

    #[test]
    fn a_leading_think_block_is_never_talent_output() {
        let parsed = parse_response(&completion(
            json!({"content": "  <think>plan the answer first</think>\n\n{\"ok\": true}"}),
            "stop",
            json!({"prompt_tokens": 10, "completion_tokens": 40}),
        ))
        .expect("parsed");
        assert_eq!(parsed.text, "{\"ok\": true}");
        assert!(
            parsed
                .usage
                .and_then(|usage| usage.reasoning_tokens)
                .is_some()
        );
    }

    #[test]
    fn an_unclosed_think_block_leaves_nothing_visible() {
        let parsed = parse_response(&completion(
            json!({"content": "<think>still thinking when the ceiling came"}),
            "length",
            json!({"prompt_tokens": 10, "completion_tokens": 64}),
        ))
        .expect("parsed");
        assert_eq!(parsed.text, "");
        assert_eq!(parsed.finish_reason, "max_tokens");
        assert!(
            parsed
                .usage
                .and_then(|usage| usage.reasoning_tokens)
                .is_some_and(|tokens| tokens <= 64)
        );
    }

    #[test]
    fn reasoning_content_is_counted_and_the_server_count_wins() {
        let estimated = parse_response(&completion(
            json!({"content": "answer", "reasoning_content": "abcdefghi"}),
            "stop",
            json!({"prompt_tokens": 10, "completion_tokens": 20}),
        ))
        .expect("parsed");
        assert_eq!(estimated.text, "answer");
        assert_eq!(
            estimated.usage.and_then(|usage| usage.reasoning_tokens),
            Some(3)
        );
        let reported = parse_response(&completion(
            json!({"content": "answer", "reasoning_content": "abcdefghi"}),
            "stop",
            json!({"prompt_tokens": 10, "completion_tokens": 20, "completion_tokens_details": {"reasoning_tokens": 12}}),
        ))
        .expect("parsed");
        assert_eq!(
            reported.usage.and_then(|usage| usage.reasoning_tokens),
            Some(12)
        );
    }

    #[test]
    fn text_without_thinking_is_unchanged() {
        let parsed = parse_response(&completion(
            json!({"content": "plain <think> mention later"}),
            "stop",
            json!({"prompt_tokens": 1, "completion_tokens": 1}),
        ))
        .expect("parsed");
        assert_eq!(parsed.text, "plain <think> mention later");
        assert_eq!(parsed.usage.and_then(|usage| usage.reasoning_tokens), None);
    }

    fn input(contents: Value) -> GenerateInput {
        GenerateInput {
            schema: local_generate().schema_identifiers.input.clone(),
            journal_path: "/unused".into(),
            bind_address: LoopbackAddr::IPV4_LOOPBACK,
            default_model_id: "default".into(),
            platform: Platform::Linux,
            contents,
            overflow_text: None,
            system_instruction: None,
            temperature: 0.3,
            max_output_tokens: 512,
            json_output: false,
            json_schema: None,
            timeout_s: None,
            exclusive_admission: false,
            attempt_index: 0,
        }
    }

    #[test]
    fn direct_generate_keeps_its_default_and_explicit_deadlines() {
        for platform in [Platform::Linux, Platform::Android, Platform::Ios] {
            let mut request = input(json!([]));
            request.platform = platform;
            assert_eq!(request_timeout(&request), Duration::from_secs(120));
            for seconds in [0.0, 0.25, 480.0, 1200.0] {
                request.timeout_s = Some(seconds);
                assert_eq!(request_timeout(&request), Duration::from_secs_f64(seconds));
            }
        }
    }

    fn server() -> ConnectedServer {
        ConnectedServer {
            model_id: "default".into(),
            served_model_id: "served-model".into(),
            port: 8080,
            base_url: "http://127.0.0.1:8080".into(),
            parallel_slots: 2,
            capacity_source: "props".into(),
            profile: "capable".into(),
        }
    }

    #[test]
    fn fixture_vocabulary_is_loaded_from_local_contract() {
        let fixture = local_generate();
        assert_eq!(fixture.schema_version, 1);
        assert_eq!(
            fixture.reason_codes.get("context_image_overflow"),
            Some(&"context_budget_exceeded".into())
        );
        assert!(
            fixture
                .reference_sources
                .iter()
                .any(|source| source.ends_with("local.py"))
        );
        assert_eq!(fixture.prompt_cache_states, ["warm", "cold", "unknown"]);
        assert_eq!(
            fixture.reason_codes.get("local_endpoint_contract_failed"),
            Some(&"local_endpoint_contract_failed".into())
        );
    }

    #[test]
    fn overflow_selection_retains_raw_whole_and_reserves_the_full_reply() {
        let source = "x".repeat(16_000);
        let raw = json!([source, "PROTECTED"]);
        for (window, selected) in [(16_384, true), (32_768, false)] {
            let (contents, budget) = fit_contents_with_overflow(
                &raw,
                Some("compact é"),
                Some("SYSTEM"),
                1_280,
                window,
                &mut |text: &str| text.chars().count() as u32,
            )
            .unwrap();
            assert_eq!(contents[1], "PROTECTED");
            if selected {
                assert_eq!(contents[0], "compact é");
                let budget = budget.unwrap();
                assert!(budget.used_overflow_text);
                assert!(!budget.clipped);
                assert_eq!((budget.dropped_entries, budget.dropped_chars), (0, 0));
            } else {
                assert_eq!(contents, raw);
                assert!(budget.is_none());
            }
        }
        // Adjacent-entry dedup belongs to fitting; an admitted raw request
        // must not be rewritten merely because an alternative exists.
        let raw = json!(["## same\nvalue\n## same\nvalue\n", "PROTECTED"]);
        let (contents, budget) = fit_contents_with_overflow(
            &raw,
            Some("unused"),
            None,
            1_280,
            16_384,
            &mut |text: &str| text.chars().count() as u32,
        )
        .unwrap();
        assert_eq!(contents, raw);
        assert!(budget.is_none());
    }

    #[test]
    fn overflow_fitting_reports_only_alternative_loss_and_keeps_later_parts() {
        let alternative = "é".repeat(20_000);
        let raw = json!(["r".repeat(30_000), "PROTECTED"]);
        let (contents, budget) = fit_contents_with_overflow(
            &raw,
            Some(&alternative),
            None,
            1_280,
            16_384,
            &mut |text: &str| text.chars().count() as u32,
        )
        .unwrap();
        let budget = budget.unwrap();
        assert!(budget.used_overflow_text && budget.clipped);
        assert!(budget.dropped_chars > 0 && budget.dropped_chars < alternative.chars().count());
        assert_eq!(budget.dropped_entries, 0);
        assert_eq!(contents[1], "PROTECTED");
        assert!(contents[0].as_str().unwrap().contains('é'));
        let old_budget = InputBudget {
            clipped: true,
            used_overflow_text: false,
            dropped_chars: 2,
            dropped_entries: 1,
            budget_tokens: 100,
        };
        assert!(
            serde_json::to_value(old_budget)
                .unwrap()
                .get("used_overflow_text")
                .is_none()
        );
    }

    #[test]
    fn overflow_fitting_keeps_full_reply_above_the_old_quarter_reserve() {
        let mut request = input(json!(["r".repeat(6_000), "PROTECTED"]));
        request.overflow_text = Some("é".repeat(5_000));
        request.max_output_tokens = 1_280;
        let prepared = prepare_bundled_request(
            &request,
            &server(),
            ContextWindow {
                window: 2_048,
                slots: 1,
            },
            |text| text.chars().count() as u32,
        )
        .unwrap();
        let budget = prepared.input_budget.unwrap();
        assert!(budget.used_overflow_text && budget.clipped);
        assert_eq!(prepared.body["max_tokens"], 1_280);
        assert!(
            prepared.request_budget.estimated_prompt_tokens + 1_280 + SAFETY_MARGIN_TOKENS <= 2_048
        );
        let shown = prepared.body["messages"][0]["content"].as_str().unwrap();
        assert!(shown.contains('é') && shown.ends_with("\nPROTECTED"));
        assert!(shown.contains(TRUNCATION_MARKER));
    }

    #[test]
    fn exact_overflow_selection_uses_native_counts_before_output_clamping() {
        let mut input = input(json!(["RAW", "PROTECTED"]));
        input.system_instruction = Some("SYSTEM".into());
        input.overflow_text = Some("COMPACT".into());
        input.max_output_tokens = 1_280;
        for (window, expected, count_calls) in [
            (16_384, "COMPACT\nPROTECTED", 2),
            (32_768, "RAW\nPROTECTED", 1),
        ] {
            let mut calls = 0;
            let prepared = prepare_exact_text_request(
                &input,
                &server(),
                ContextWindow { window, slots: 1 },
                |body| {
                    calls += 1;
                    assert_eq!(body["messages"][0]["content"], "SYSTEM");
                    assert_eq!(body["max_tokens"], 1_280);
                    Ok(if body["messages"][1]["content"] == "RAW\nPROTECTED" {
                        15_000
                    } else {
                        100
                    })
                },
            )
            .unwrap();
            assert_eq!(calls, count_calls);
            assert_eq!(prepared.body["messages"][1]["content"], expected);
            assert_eq!(prepared.body["max_tokens"], 1_280);
            assert_eq!(
                prepared
                    .input_budget
                    .as_ref()
                    .is_some_and(|budget| budget.used_overflow_text),
                window == 16_384
            );
        }
    }

    #[test]
    fn exact_text_admission_counts_the_complete_unmodified_body() {
        let source = "first frame\nsecond frame\nthird frame";
        let mut counted_bodies = Vec::new();
        let prepared = prepare_exact_text_request(
            &input(json!(source)),
            &server(),
            ContextWindow {
                window: 1_600,
                slots: 1,
            },
            |body| {
                assert_eq!(body["messages"][0]["content"], source);
                counted_bodies.push(body.clone());
                Ok(1_000)
            },
        )
        .expect("exact body fits");
        assert!(prepared.input_budget.is_none());
        assert_eq!(prepared.body["messages"][0]["content"], source);
        assert_eq!(prepared.body["max_tokens"], 344);
        assert_eq!(prepared.request_budget.estimated_prompt_tokens, 1_000);
        assert_eq!(prepared.request_budget.clamped_max_tokens, 344);
        assert_eq!(counted_bodies.len(), 2);
        assert_eq!(counted_bodies.last(), Some(&prepared.body));
    }

    #[test]
    fn exact_text_admission_refuses_one_token_past_the_minimum_without_fitting() {
        let source = "preserve every byte";
        let error = prepare_exact_text_request(
            &input(json!(source)),
            &server(),
            ContextWindow {
                window: 1_600,
                slots: 1,
            },
            |body| {
                assert_eq!(body["messages"][0]["content"], source);
                Ok(1_089)
            },
        )
        .expect_err("minimum completion no longer fits");
        assert_eq!(error.reason_code, "context_budget_exceeded");
    }

    #[test]
    fn exact_text_admission_has_no_count_fallback() {
        let error = prepare_exact_text_request(
            &input(json!("text")),
            &server(),
            ContextWindow {
                window: 16_384,
                slots: 1,
            },
            |_| Err("native endpoint unavailable".into()),
        )
        .expect_err("failed native count is terminal");
        assert_eq!(error.reason_code, "local_endpoint_contract_failed");
        assert!(error.detail.contains("native endpoint unavailable"));
    }

    #[test]
    fn request_bodies_match_recorded_python_reference() {
        let text = build_request_body(
            "served-model",
            build_messages(&json!("Hello"), None),
            0.3,
            512,
            false,
            None,
            true,
        );
        assert_eq!(
            serde_json::to_string(&text).unwrap(),
            r#"{"model":"served-model","messages":[{"role":"user","content":"Hello"}],"temperature":0.3,"max_tokens":512,"stream":false,"chat_template_kwargs":{"enable_thinking":false},"top_p":0.8,"top_k":20,"min_p":0.0,"presence_penalty":1.5}"#
        );

        let image = json!(["look", {"type":"image","mime_type":"image/png","data":"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4AWP4z8AAAAMBAQDbfS68AAAAAElFTkSuQmCC"}]);
        let image_body = build_request_body(
            "served-model",
            build_messages(&image, None),
            0.2,
            256,
            false,
            None,
            true,
        );
        assert_eq!(
            serde_json::to_string(&image_body).unwrap(),
            r#"{"model":"served-model","messages":[{"role":"user","content":[{"type":"text","text":"look"},{"type":"image_url","image_url":{"url":"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4AWP4z8AAAAMBAQDbfS68AAAAAElFTkSuQmCC"}}]}],"temperature":0.2,"max_tokens":256,"stream":false,"chat_template_kwargs":{"enable_thinking":false},"top_p":0.8,"top_k":20,"min_p":0.0,"presence_penalty":1.5}"#
        );

        let schema = json!({"type":"object","properties":{"tags":{"type":"array","items":{"type":"string","pattern":"^[a-z]+$","minLength":2,"maxLength":10},"x-truncate":true},"literal":{"const":{"pattern":"must-stay"}}}});
        let schema_body = build_request_body(
            "served-model",
            build_messages(&json!("schema"), None),
            0.5,
            128,
            true,
            Some(&schema),
            true,
        );
        assert_eq!(
            serde_json::to_string(&schema_body).unwrap(),
            r#"{"model":"served-model","messages":[{"role":"user","content":"schema"}],"temperature":0.5,"max_tokens":128,"stream":false,"chat_template_kwargs":{"enable_thinking":false},"top_p":0.8,"top_k":20,"min_p":0.0,"presence_penalty":1.5,"response_format":{"type":"json_schema","json_schema":{"name":"local_schema","schema":{"type":"object","properties":{"tags":{"type":"array","items":{"type":"string","pattern":"^[a-z]+$","minLength":2,"maxLength":10},"maxItems":192},"literal":{"const":{"pattern":"must-stay"}}}},"strict":true}}}"#
        );
    }

    // AC: measured directly against the pinned llama-server (b10068,
    // 571d0d540) on fedora. Pattern and supported length bounds pass through;
    // the server accepts 1,999 and rejects 2,000 for both minLength and
    // maxLength, so larger canonical bounds stay exclusively in post-generation
    // validation.
    #[test]
    fn prepare_local_schema_preserves_supported_bounds_and_omits_rejected_repetitions() {
        let schema = json!({
            "type": "object",
            "properties": {
                "time": {"type": "string", "pattern": "^(|([0-1][0-9]|2[0-3]):[0-5][0-9])$", "maxLength": 5},
                "note": {"type": "string", "minLength": 1, "maxLength": 1999},
                "large_minimum": {"type": "string", "minLength": 2000},
                "large_maximum": {"type": "string", "maxLength": 3000}
            }
        });
        let prepared = prepare_local_schema(&schema);
        assert_eq!(
            prepared["properties"]["time"]["pattern"],
            schema["properties"]["time"]["pattern"]
        );
        assert_eq!(prepared["properties"]["time"]["maxLength"], 5);
        assert_eq!(prepared["properties"]["note"]["minLength"], 1);
        assert_eq!(prepared["properties"]["note"]["maxLength"], 1999);
        assert_eq!(
            prepared["properties"]["large_minimum"].get("minLength"),
            None
        );
        assert_eq!(
            prepared["properties"]["large_maximum"].get("maxLength"),
            None
        );
    }

    #[test]
    fn the_engine_holds_every_list_bound_a_shipped_schema_declares() {
        // A list bound is what lets a busy calendar or a crowded segment close
        // its answer inside the talent's output budget; the engine only does
        // that if the bound reaches its grammar.
        let repository_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repository root")
            .to_path_buf();
        fn bounds(node: &Value, path: &str, out: &mut Vec<(String, Value)>) {
            match node {
                Value::Object(object) => {
                    if let Some(bound) = object.get("maxItems") {
                        out.push((path.to_owned(), bound.clone()));
                    }
                    for (key, child) in object {
                        if key != "const" && key != "enum" {
                            bounds(child, &format!("{path}/{key}"), out);
                        }
                    }
                }
                Value::Array(values) => {
                    for (index, child) in values.iter().enumerate() {
                        bounds(child, &format!("{path}/{index}"), out);
                    }
                }
                _ => {}
            }
        }
        for relative in [
            "core/crates/solstone-core-describe-categories/assets/categories/calendar.schema.json",
            "core/payload/solstone/apps/entities/talent/detection.schema.json",
            "core/payload/solstone/talent/sense.schema.json",
            "core/payload/solstone/talent/activity_media.schema.json",
        ] {
            let text = std::fs::read_to_string(repository_root.join(relative)).expect(relative);
            let canonical: Value = serde_json::from_str(&text).expect(relative);
            let mut declared = Vec::new();
            bounds(&canonical, "", &mut declared);
            assert!(!declared.is_empty(), "{relative} declares no list bound");
            let mut sent = Vec::new();
            bounds(&prepare_local_schema(&canonical), "", &mut sent);
            for bound in &declared {
                assert!(
                    sent.contains(bound),
                    "{relative}: {bound:?} does not reach the engine"
                );
            }
            if relative.ends_with("activity_media.schema.json") {
                assert_eq!(
                    sent, declared,
                    "{relative}: every array must declare an explicit bound (no fallback {LOCAL_SCHEMA_MAX_ITEMS})"
                );
            }
        }
    }

    /// The two llama.cpp grammar limits measured 2026-09-21 against the pinned
    /// build (b10068, 571d0d540) on a real GPU host, directly:
    /// `\d`/`\w`/`\s` regex shorthand and a bare backslash-digit class make the
    /// server return `400 failed to parse grammar` outright (reproduced on
    /// `\d\d:\d\d` alone, no alternation involved); a `pattern` shaped as two
    /// independently anchored branches joined by top-level alternation
    /// (`^$|^X$`) parses but silently emits the literal `^`/`$` characters
    /// instead of enforcing either branch (reproduced on `^$|^[0-9][0-9]:...$`
    /// -- the model returned `{"time":"$"}`). Explicit `[0-9]`/`[^ )]` classes
    /// measured clean, 8/8 and 3/3 samples respectively, including against an
    /// adversarial "meeting from 1:00pm to 1:30pm" prompt that had been
    /// reliably producing a time RANGE in production (a morning briefing time
    /// field since removed, found in live triage 2026-09-21).
    ///
    /// A second deployed grammar family, SGLang 0.5.14 with xgrammar 0.2.1,
    /// rejects `^(|X)$` while compiling its EBNF (`Expect element, but got |`).
    /// Both engines accept the equivalent `^(X)?$`. This scanner guards the
    /// measured incompatible shapes; it does not claim to compile a provider
    /// grammar. The ignored live-schema integration test supplies that proof.
    ///
    /// `pattern` now flows unmodified to the local provider (see
    /// `prepare_schema_node` above), so a shipped schema carrying either shape
    /// stops enforcing anything for real owners and, worse, may 400 every
    /// local call that reaches it. This walks every shipped talent schema and
    /// asserts neither shape recurs.
    #[test]
    fn shipped_talent_schemas_stay_in_the_portable_local_regex_subset() {
        let repository_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repository root")
            .to_path_buf();
        // Every schema a model is asked to fill, not only talents': describe
        // categories and the transcript importer's topics reach the same engine.
        let mut schema_dirs = vec![
            repository_root.join("core/payload/solstone/talent"),
            repository_root.join("core/crates/solstone-core-describe-categories/assets/categories"),
            repository_root.join("core/crates/solstone-core-import/src/text_assets"),
        ];
        let apps_dir = repository_root.join("core/payload/solstone/apps");
        if let Ok(entries) = std::fs::read_dir(&apps_dir) {
            for entry in entries.flatten() {
                let talent_dir = entry.path().join("talent");
                if talent_dir.is_dir() {
                    schema_dirs.push(talent_dir);
                }
            }
        }
        let mut schema_files = Vec::new();
        for dir in &schema_dirs {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|ext| ext.to_str()) == Some("json")
                    && path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.ends_with(".schema.json"))
                {
                    schema_files.push(path);
                }
            }
        }
        assert!(
            schema_files.len() >= 3,
            "expected to find the shipped talent schemas from repository root {}, found {}",
            repository_root.display(),
            schema_files.len()
        );

        let mut violations = Vec::new();
        for path in &schema_files {
            let contents = std::fs::read_to_string(path).expect("read schema file");
            let schema: Value = serde_json::from_str(&contents).expect("schema is valid JSON");
            collect_pattern_violations(&schema, &path.display().to_string(), &mut violations);
        }
        assert!(
            violations.is_empty(),
            "shipped talent schema pattern(s) outside the measured portable local grammar \
             subset (see this test's doc comment for the engine matrix):\n{}",
            violations.join("\n")
        );
    }

    fn collect_pattern_violations(node: &Value, path: &str, violations: &mut Vec<String>) {
        match node {
            Value::Object(object) => {
                if let Some(Value::String(pattern)) = object.get("pattern") {
                    if pattern.contains("\\d")
                        || pattern.contains("\\D")
                        || pattern.contains("\\w")
                        || pattern.contains("\\W")
                        || pattern.contains("\\s")
                        || pattern.contains("\\S")
                    {
                        violations.push(format!(
                            "{path}: pattern {pattern:?} uses \\d/\\w/\\s regex shorthand -- \
                             the local grammar engine only supports explicit character classes \
                             (e.g. [0-9], not \\d)"
                        ));
                    }
                    if pattern.contains("$|^") {
                        violations.push(format!(
                            "{path}: pattern {pattern:?} joins two independently anchored \
                             branches with top-level alternation (`X$|^Y`) -- wrap the whole \
                             alternation in one anchor pair instead (`^(X|Y)$`)"
                        ));
                    }
                    if pattern.contains("(|") || pattern.contains("|)") {
                        violations.push(format!(
                            "{path}: pattern {pattern:?} contains an empty alternation branch -- \
                             endpoint grammar engines reject that shape; express optional content \
                             with a quantified non-empty group (`^(X)?$`)"
                        ));
                    }
                }
                for (key, value) in object {
                    if key != "const" && key != "enum" {
                        collect_pattern_violations(value, path, violations);
                    }
                }
            }
            Value::Array(values) => {
                for value in values {
                    collect_pattern_violations(value, path, violations);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn portable_subset_guard_rejects_each_measured_failure_shape() {
        for pattern in [
            r"^\d\d:\d\d$",
            r"^$|^[0-9]+$",
            r"^(|[0-9]+)$",
            r"^([0-9]+|)$",
        ] {
            let schema = json!({"type": "string", "pattern": pattern});
            let mut violations = Vec::new();
            collect_pattern_violations(&schema, "fixture", &mut violations);
            assert_eq!(
                violations.len(),
                1,
                "the portable-subset guard must reject {pattern:?}: {violations:?}"
            );
        }
    }

    #[test]
    fn morning_briefing_schema_and_optional_patterns_prepare_cleanly() {
        let repository_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("repository root");
        let contents = std::fs::read_to_string(
            repository_root.join("core/payload/solstone/talent/morning_briefing.schema.json"),
        )
        .expect("read morning briefing schema");
        let schema: Value = serde_json::from_str(&contents).expect("schema is valid JSON");
        assert_eq!(schema["required"], json!(["yesterday"]));
        assert!(schema["properties"].get("needs_attention").is_none());
        let prepared_briefing = prepare_local_schema(&schema);
        assert_eq!(
            prepared_briefing.pointer("/properties/yesterday/maxItems"),
            Some(&json!(5))
        );

        let pattern_schema = json!({
            "type": "object",
            "properties": {
                "source_id": {
                    "type": "string",
                    "pattern": "^(sol://[^ )]+)?$",
                    "maxLength": 240
                }
            }
        });
        let pattern = pattern_schema
            .pointer("/properties/source_id/pattern")
            .and_then(Value::as_str)
            .unwrap();
        let expression = regex::Regex::new(pattern).expect("pattern compiles");
        for value in ["", "sol://facet/day/item"] {
            assert!(expression.is_match(value), "must accept {value:?}");
        }
        for value in [
            "http://facet/day/item",
            "sol://has space",
            "sol://ends)here",
        ] {
            assert!(!expression.is_match(value), "must reject {value:?}");
        }
        let prepared = prepare_local_schema(&pattern_schema);
        assert_eq!(
            prepared.pointer("/properties/source_id/pattern"),
            pattern_schema.pointer("/properties/source_id/pattern"),
        );
    }

    #[test]
    fn request_body_qwen_controls_require_bundled_or_confidential() {
        let qwen_fields = [
            "chat_template_kwargs",
            "top_p",
            "top_k",
            "min_p",
            "presence_penalty",
        ];
        let non_confidential = build_request_body(
            "served-model",
            build_messages(&json!("Hello"), None),
            0.3,
            512,
            false,
            Some(&json!({"type": "object"})),
            false,
        );
        let non_confidential = non_confidential.as_object().unwrap();
        for field in [
            "model",
            "messages",
            "temperature",
            "max_tokens",
            "stream",
            "response_format",
        ] {
            assert!(non_confidential.contains_key(field), "missing {field}");
        }
        for field in qwen_fields {
            assert!(!non_confidential.contains_key(field), "unexpected {field}");
        }

        // Whether a lane sets this flag is the caller's mapping and is asserted
        // in the endpoint arm, which is where `is_confidential` is in scope.
        let gated = build_request_body(
            "served-model",
            build_messages(&json!("Hello"), None),
            0.3,
            512,
            false,
            None,
            true,
        );
        let gated = gated.as_object().unwrap();
        for field in qwen_fields {
            assert!(gated.contains_key(field), "missing {field}");
        }
    }

    #[test]
    fn finish_reason_normalization_matches_reference() {
        for (raw, expected) in [
            ("stop", "stop"),
            ("length", "max_tokens"),
            ("max_tokens", "max_tokens"),
            ("content_filter", "content_filter"),
        ] {
            assert_eq!(
                normalize_finish_reason(Some(&json!(raw))),
                Ok(expected.into())
            );
        }
        for raw in ["tool_calls", "function_call", "other"] {
            assert!(
                matches!(normalize_finish_reason(Some(&json!(raw))), Err((reason, _)) if reason == "response_invalid")
            );
        }
        assert!(
            matches!(normalize_finish_reason(Some(&json!("  "))), Err((reason, _)) if reason == "response_invalid")
        );
    }

    #[test]
    fn empty_content_with_valid_finish_reason_is_successful() {
        let parsed =
            parse_response(&json!({"choices":[{"message":{"content":""},"finish_reason":"stop"}]}))
                .unwrap();
        assert_eq!(parsed.text, "");
        assert_eq!(parsed.finish_reason, "stop");
        assert!(
            matches!(parse_response(&json!({"choices":[{"message":{"content":""},"finish_reason":""}]})), Err((reason, _)) if reason == "response_invalid")
        );
    }

    #[test]
    fn truncation_marker_and_fitted_contents_match_reference() {
        assert_eq!(
            TRUNCATION_MARKER,
            "[earlier input truncated to fit the on-device model's context]"
        );
        let source = format!("## old\n{}\n## newest\nb\n", "a".repeat(100));
        let (fitted, budget) = fit_contents(&json!(source), None, 256, 448, &mut |text| {
            u32::try_from(text.len()).unwrap()
        })
        .unwrap();
        assert_eq!(
            fitted,
            json!(format!("{TRUNCATION_MARKER}\n\n## newest\nb\n"))
        );
        assert_eq!(budget.unwrap().dropped_entries, 1);
    }

    #[test]
    fn fitting_reserve_rendering_preserves_existing_separators_and_all_empty_input() {
        assert_eq!(
            build_messages(&json!(["A", "", "B"]), None),
            vec![json!({"role":"user","content":"A\n\nB"})]
        );
        let typed_middle = json!(["A", {"type":"text","text":""}, "B"]);
        assert_eq!(
            build_messages(&typed_middle, None),
            vec![json!({"role":"user","content":"A\n{'type': text, 'text': }\nB"})]
        );
        let all_empty = json!([{"type":"text","text":""}, ""]);
        assert_eq!(
            build_messages(&all_empty, None),
            vec![json!({"role":"user","content":"{'type': text, 'text': }\n"})]
        );
        for trailing in [Value::Null, json!(0), json!({"other":"value"})] {
            let contents = json!([{"type":"text","text":""}, trailing]);
            assert_eq!(
                model_content_parts(contents.as_array().unwrap()),
                contents.as_array().unwrap()
            );
        }
        let role_bearing = json!([{"role":"user","type":"text","text":""}, "A"]);
        assert_eq!(
            model_content_parts(role_bearing.as_array().unwrap()),
            role_bearing.as_array().unwrap()
        );
        let image = json!({"type":"image","mime_type":"image/png","data":"AA=="});
        for content in [json!(["A", "", "B"]), typed_middle, json!(["A", image])] {
            let expected = build_messages(&content, Some("system"));
            let mut reserved = content.as_array().unwrap().clone();
            reserved.insert(0, json!({"type":"text","text":""}));
            assert_eq!(
                build_messages(&Value::Array(reserved), Some("system")),
                expected
            );
        }
    }

    /// A block with no `##` headers is a single entry, so keeping entries whole
    /// leaves nothing and the prompt collapses to the marker alone. The model then
    /// answers confidently about no content. Keep the tail of the entry instead.
    #[test]
    fn an_oversized_headerless_block_keeps_its_tail_rather_than_only_the_marker() {
        let source = format!("{}TAIL-KEEP-ME", "a".repeat(8_000));
        // One char per token keeps the arithmetic checkable: budget is
        // 2048 - (min(256, 2048/4) + 256) = 1536, less the marker.
        let (fitted, budget) = fit_contents(&json!(source), None, 256, 2_048, &mut |text| {
            u32::try_from(text.len()).unwrap()
        })
        .unwrap();

        let text = fitted.as_str().expect("fitted block is a string");
        let marker = format!("{TRUNCATION_MARKER}\n\n");
        assert!(text.starts_with(&marker));
        // The newest characters survive rather than the whole entry being dropped.
        assert!(text.ends_with("TAIL-KEEP-ME"), "tail was dropped: {text:?}");
        let kept = text.len() - marker.len();
        let available = 1_536 - marker.len();
        assert!(
            kept > available / 2 && kept <= available,
            "kept {kept} of {available} available"
        );
        let budget = budget.expect("clipped");
        assert!(budget.clipped);
        assert_eq!(budget.dropped_chars, source.chars().count() - kept);
    }

    #[test]
    fn an_oversized_text_part_keeps_its_shape_and_fits_its_text() {
        let source = format!("{}TAIL-KEEP-ME", "a".repeat(8_000));
        let contents = json!([{"type":"text", "text":source, "language":"markdown"}]);
        let (fitted, budget) = fit_contents(&contents, None, 256, 2_048, &mut |text| {
            u32::try_from(text.len()).unwrap()
        })
        .unwrap();

        assert_eq!(fitted[0]["type"], "text");
        assert_eq!(fitted[0]["language"], "markdown");
        let text = fitted[0]["text"].as_str().expect("fitted text part");
        assert!(text.starts_with(&format!("{TRUNCATION_MARKER}\n\n")));
        assert!(text.ends_with("TAIL-KEEP-ME"));
        assert!(budget.is_some_and(|budget| budget.clipped));
    }

    #[test]
    fn fit_contents_excludes_only_direct_trailing_image_parts_from_preserved_budget() {
        let data = "x".repeat(4_096);
        let image = json!({"type":"image","mime_type":"image/png","data":data.clone()});
        let mut count = |text: &str| u32::try_from(text.len()).unwrap();

        let contents = json!(["short", image]);
        let (fitted, budget) = fit_contents(&contents, None, 256, 1_024, &mut count).unwrap();
        assert_eq!(fitted, contents);
        assert_eq!(fitted[1]["data"], data);
        assert_eq!(budget, None);

        let contents = json!(["short", image, "ordinary sibling"]);
        let (fitted, budget) = fit_contents(&contents, None, 256, 1_024, &mut count).unwrap();
        assert_eq!(fitted, contents);
        assert_eq!(budget, None);

        let contents = json!(["short", image, data]);
        assert!(
            matches!(fit_contents(&contents, None, 256, 1_024, &mut count), Err(GenerateError { reason_code, .. }) if reason_code == "context_preserved_overflow")
        );
    }

    #[test]
    fn fit_contents_counts_oversized_non_image_objects_as_preserved_content() {
        let data = "x".repeat(4_096);
        let contents = json!([
            "short",
            {"type":"other","mime_type":"image/png","data":data},
        ]);
        let mut count = |text: &str| u32::try_from(text.len()).unwrap();

        assert!(
            matches!(fit_contents(&contents, None, 256, 1_024, &mut count), Err(GenerateError { reason_code, .. }) if reason_code == "context_preserved_overflow")
        );
    }

    #[test]
    fn bundled_text_first_image_uses_only_the_image_token_estimate() {
        let data = "x".repeat(7_000);
        let request = input(json!([
            "short",
            {"type":"image","mime_type":"image/png","data":data.clone()},
        ]));
        let prepared = prepare_bundled_request(
            &request,
            &server(),
            ContextWindow {
                window: 10_000,
                slots: 1,
            },
            |text| u32::try_from(text.len()).unwrap(),
        )
        .unwrap();

        assert_eq!(prepared.request_budget.image_tokens, ESTIMATED_IMAGE_TOKENS);
        assert_eq!(
            serde_json::to_string(&prepared.body).unwrap(),
            format!(
                r#"{{"model":"served-model","messages":[{{"role":"user","content":[{{"type":"text","text":"short"}},{{"type":"image_url","image_url":{{"url":"data:image/png;base64,{data}"}}}}]}}],"temperature":0.3,"max_tokens":512,"stream":false,"chat_template_kwargs":{{"enable_thinking":false}},"top_p":0.8,"top_k":20,"min_p":0.0,"presence_penalty":1.5}}"#
            )
        );
    }

    #[test]
    fn clamps_completion_and_refuses_fitted_overflow() {
        let mut request = input(json!("short"));
        request.max_output_tokens = 2_000;
        let prepared = prepare_bundled_request(
            &request,
            &server(),
            ContextWindow {
                window: 1_000,
                slots: 1,
            },
            |_| 100,
        )
        .unwrap();
        assert_eq!(prepared.request_budget.clamped_max_tokens, 644);
        assert_eq!(prepared.body["max_tokens"], 644);

        let overflowing = prepare_bundled_request(
            &input(json!("prompt")),
            &server(),
            ContextWindow {
                window: 600,
                slots: 1,
            },
            |_| 400,
        );
        assert!(
            matches!(overflowing, Err(GenerateError { reason_code, .. }) if reason_code == "context_fitted_overflow")
        );
    }

    #[test]
    fn image_and_fitted_overflows_are_distinct() {
        let image = json!([{"type":"image","mime_type":"image/png","data":"x"}]);
        let image_error = prepare_bundled_request(
            &input(image),
            &server(),
            ContextWindow {
                window: 750,
                slots: 1,
            },
            |_| 1,
        );
        let fitted_error = prepare_bundled_request(
            &input(json!("prompt")),
            &server(),
            ContextWindow {
                window: 600,
                slots: 1,
            },
            |_| 400,
        );
        let image_code = match image_error {
            Err(error) => error.reason_code,
            other => panic!("expected image refusal: {other:?}"),
        };
        let fitted_code = match fitted_error {
            Err(error) => error.reason_code,
            other => panic!("expected fitted refusal: {other:?}"),
        };
        assert_eq!(image_code, "context_image_overflow");
        assert_eq!(fitted_code, "context_fitted_overflow");
        assert_ne!(image_code, fitted_code);
        assert_ne!(image_code, "context_server_overflow");
        assert_ne!(fitted_code, "capacity_exhausted");
    }

    #[test]
    fn parseable_shape_errors_are_classified_but_invalid_json_is_not() {
        assert!(
            matches!(parse_response(&json!({"choices":"bad"})), Err((reason, _)) if reason == "response_invalid")
        );
        assert!(serde_json::from_str::<Value>("not json").is_err());
    }

    /// Answers preflight, then holds the completion until its deadline passes
    /// and fails it the way the HTTP client does.
    #[cfg(feature = "full-tests")]
    struct DeadlineTransport {
        completion_error: String,
    }

    #[cfg(feature = "full-tests")]
    impl GenerateTransport for DeadlineTransport {
        fn get(
            &mut self,
            _: &str,
            _: &str,
            _: Duration,
            _: Option<&str>,
        ) -> Result<HttpResponse, String> {
            ok_http(json!({"default_generation_settings":{"n_ctx":16384},"total_slots":1}))
        }

        fn post_json(
            &mut self,
            _: &str,
            path: &str,
            _: &Value,
            timeout: Duration,
            _: Option<&str>,
        ) -> Result<HttpResponse, String> {
            match path {
                "/tokenize" => ok_http(json!({"tokens": [1]})),
                "/v1/chat/completions/input_tokens" => ok_http(json!({
                    "object": "response.input_tokens",
                    "input_tokens": 1,
                })),
                "/v1/chat/completions" => {
                    std::thread::sleep(timeout);
                    Err(self.completion_error.clone())
                }
                other => panic!("unexpected generate POST {other}"),
            }
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn completion_that_outlives_its_deadline_is_a_timeout_not_unreachable() {
        let root = tempfile::tempdir().expect("journal");
        let mut request = input(json!("long reply"));
        request.journal_path = root.path().display().to_string();
        request.timeout_s = Some(0.2);
        let mut transport = DeadlineTransport {
            completion_error: "timeout: global".into(),
        };
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        let GenerateResult::Failure(failure) = result else {
            panic!("expected a timed-out request, got {result:?}");
        };
        assert_eq!(
            failure.reason_code.as_deref(),
            Some("local_request_timeout")
        );
        let inference = failure.inference.expect("inference record");
        assert_eq!(
            inference.reason_code.as_deref(),
            Some("local_request_timeout")
        );
        assert!(inference.timed_out);
    }

    #[test]
    fn empty_choices_array_is_empty_completion() {
        assert_eq!(
            parse_response(&json!({"choices": []})),
            Err(("empty_completion".into(), "No response from model.".into()))
        );
    }

    struct ScriptedTransport {
        props: Option<HttpResponse>,
        completions: std::collections::VecDeque<Result<HttpResponse, String>>,
        completion_posts: usize,
        count_posts: usize,
        input_tokens: u32,
        input_token_queue: std::collections::VecDeque<u32>,
        tokenize_divisor: Option<u32>,
        tokenize_posts: usize,
        count_error: Option<String>,
        count_bodies: Vec<Value>,
        completion_bodies: Vec<Value>,
        auth_tokens: Vec<Option<String>>,
    }

    impl ScriptedTransport {
        fn new(completions: impl IntoIterator<Item = Result<HttpResponse, String>>) -> Self {
            Self {
                props: None,
                completions: completions.into_iter().collect(),
                completion_posts: 0,
                count_posts: 0,
                input_tokens: 1,
                input_token_queue: std::collections::VecDeque::new(),
                tokenize_divisor: None,
                tokenize_posts: 0,
                count_error: None,
                count_bodies: Vec::new(),
                completion_bodies: Vec::new(),
                auth_tokens: Vec::new(),
            }
        }
    }

    impl GenerateTransport for ScriptedTransport {
        fn get(
            &mut self,
            _base_url: &str,
            _path: &str,
            _timeout: Duration,
            _auth_token: Option<&str>,
        ) -> Result<HttpResponse, String> {
            self.props
                .clone()
                .ok_or_else(|| "scripted transport has no /props".into())
        }

        fn post_json(
            &mut self,
            _base_url: &str,
            path: &str,
            body: &Value,
            _timeout: Duration,
            auth_token: Option<&str>,
        ) -> Result<HttpResponse, String> {
            self.auth_tokens.push(auth_token.map(str::to_owned));
            if path == "/v1/chat/completions/input_tokens" {
                self.count_posts += 1;
                self.count_bodies.push(body.clone());
                if let Some(err) = &self.count_error {
                    return Err(err.clone());
                }
                let count = self
                    .input_token_queue
                    .pop_front()
                    .unwrap_or(self.input_tokens);
                return Ok(HttpResponse {
                    status: 200,
                    body: json!({
                        "object": "response.input_tokens",
                        "input_tokens": count,
                    })
                    .to_string(),
                });
            }
            if path == "/tokenize" {
                self.tokenize_posts += 1;
                if let Some(divisor) = self.tokenize_divisor.filter(|&d| d >= 1) {
                    let text = body.get("content").and_then(Value::as_str).unwrap_or("");
                    let token_count = solstone_core_tokens::count(text) / divisor;
                    let tokens = vec![0; token_count as usize];
                    return Ok(HttpResponse {
                        status: 200,
                        body: json!({
                            "tokens": tokens,
                        })
                        .to_string(),
                    });
                }
                return Err("scripted transport tokenize not enabled".into());
            }
            if path != "/v1/chat/completions" {
                return Err("scripted transport has no supported endpoint".into());
            }
            self.completion_posts += 1;
            self.completion_bodies.push(body.clone());
            self.completions
                .pop_front()
                .unwrap_or_else(|| Err("no more scripted completion posts".into()))
        }
    }

    fn ok_http(body: Value) -> Result<HttpResponse, String> {
        Ok(HttpResponse {
            status: 200,
            body: body.to_string(),
        })
    }

    /// Overflow fixtures are sized for a 16,384-token server, so they declare it.
    #[cfg(target_os = "linux")]
    const SERVED_16K: u32 = 16_384;

    #[cfg(target_os = "linux")]
    fn serve_window(transport: &mut ScriptedTransport, window: u32) {
        transport.props = Some(HttpResponse {
            status: 200,
            body: json!({"n_ctx": window, "total_slots": 1}).to_string(),
        });
    }

    #[test]
    fn context_window_uses_live_slots_and_the_same_single_slot_default_as_connect() {
        let mut transport = ScriptedTransport::new([]);
        for (props, window, slots) in [
            (json!({"n_ctx":65536,"total_slots":2}), 32768, 2),
            (
                json!({"default_generation_settings":{"n_ctx":16384}}),
                16384,
                1,
            ),
            (json!({"n_ctx":16384,"total_slots":0}), 16384, 1),
        ] {
            transport.props = Some(HttpResponse {
                status: 200,
                body: props.to_string(),
            });
            let context = resolve_context_window(&server(), &mut transport, None);
            assert_eq!((context.window, context.slots), (window, slots));
        }
        transport.props = None;
        let context = resolve_context_window(&server(), &mut transport, None);
        assert_eq!((context.window, context.slots), (32_768, 1));
    }

    #[test]
    fn mlx_and_llama_context_refusals_share_the_server_overflow_code() {
        // MLX HelperServer's error envelope and llama-server's overflow envelope.
        for body in [
            json!({"error":{"message":"prepared prompt exceeds the context capacity",
                "type":"invalid_request_error","code":"invalid_request_error"}}),
            json!({"error":{"message":"request exceeds the available context size",
                "type":"exceed_context_size_error","n_prompt_tokens":16526,"n_ctx":16384}}),
        ] {
            let response = HttpResponse {
                status: 400,
                body: body.to_string(),
            };
            let CompletionInterpretation::Failed(error) = interpret_completion(&response) else {
                panic!("expected context refusal");
            };
            assert_eq!(
                error.reason_code.as_deref(),
                Some("context_server_overflow")
            );
        }
    }

    #[test]
    fn other_local_errors_keep_their_classification() {
        for (message, expected) in [
            ("messages must not be empty", None),
            ("maximum context length", Some("capacity_exhausted")),
        ] {
            let response = HttpResponse {
                status: 400,
                body: json!({"error":{
                    "message":message,"type":"invalid_request_error","code":"invalid_request_error"
                }})
                .to_string(),
            };
            let CompletionInterpretation::Failed(error) = interpret_completion(&response) else {
                panic!("expected refusal");
            };
            assert_eq!(error.reason_code.as_deref(), expected);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_overflow_falls_back_to_bundled_trim() {
        let mut transport = ScriptedTransport::new([ok_http(json!({
            "choices": [{"message": {"content": "fitted response"}, "finish_reason": "stop"}]
        }))]);
        serve_window(&mut transport, SERVED_16K);
        transport.input_token_queue = std::collections::VecDeque::from([
            SERVED_16K - 511, // exact count overflows
            1_000,            // loud recount of fitted body fits
        ]);
        let root = tempfile::tempdir().expect("journal");
        let huge_transcript = format!(
            "## Entry 1\n{}\n## Entry 2\n{}",
            " a".repeat(10_000),
            " b".repeat(10_000)
        );
        let mut request = input(json!([huge_transcript, "keep this user instruction"]));
        request.journal_path = root.path().display().to_string();
        request.max_output_tokens = 512;
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        let GenerateResult::Success(success) = result else {
            panic!("expected success after fallback trim, got: {result:?}");
        };
        assert!(success.input_budget.is_some());
        assert_eq!(transport.completion_posts, 1);
        assert!(transport.count_posts >= 2);
        let completion_body = &transport.completion_bodies[0];
        let completion_body_str = serde_json::to_string(completion_body).unwrap();
        assert!(completion_body_str.contains(TRUNCATION_MARKER));
        assert!(completion_body_str.contains("keep this user instruction"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_inference_body_is_the_body_admitted_by_native_count() {
        let mut transport = ScriptedTransport::new([ok_http(json!({
            "choices": [{"message": {"content": "hello"}, "finish_reason": "stop"}]
        }))]);
        transport.input_tokens = FLOOR_CONTEXT_TOKENS - 1_000;
        let root = tempfile::tempdir().expect("journal");
        let mut request = input(json!("all source bytes"));
        request.journal_path = root.path().display().to_string();
        request.max_output_tokens = 12_288;
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        assert!(matches!(result, GenerateResult::Success(_)));
        assert_eq!(transport.count_bodies.len(), 2);
        assert_eq!(transport.completion_bodies.len(), 1);
        assert_eq!(
            transport.count_bodies.last(),
            transport.completion_bodies.first()
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_count_failure_does_not_fall_back_to_bundled() {
        let mut transport = ScriptedTransport::new([]);
        transport.count_error = Some("native endpoint unavailable".into());
        let outcome = generate_with(input(json!("small text")), &mut transport, |_| {
            ConnectOutcome::Ready { server: server() }
        });
        let GenerateResult::Failure(failure) = outcome else {
            panic!("expected failure on native count error");
        };
        assert_eq!(
            failure.reason_code.as_deref(),
            Some("local_endpoint_contract_failed")
        );
        assert_eq!(transport.completion_posts, 0);
        assert_eq!(transport.tokenize_posts, 0);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_compact_undercount_shrinks_input_instead_of_the_full_reply() {
        let mut transport = ScriptedTransport::new([ok_http(json!({
            "choices": [{"message": {"content": "compact response"}, "finish_reason": "stop"}]
        }))]);
        serve_window(&mut transport, SERVED_16K);
        transport.tokenize_divisor = Some(4);
        transport.input_token_queue = std::collections::VecDeque::from([
            15_384, // Raw cannot retain 1280 reply tokens.
            15_384, // Whole compact cannot retain them either.
            15_000, // Fitted compact fits a minimum reply, but not 1280.
            14_000, // Shrunk compact now retains the full reply.
        ]);
        let root = tempfile::tempdir().expect("journal");
        let mut request = input(json!([
            format!("RAW_SENTINEL{}", "r1".repeat(32_000)),
            "PROTECTED"
        ]));
        request.overflow_text = Some(format!("COMPACT_SENTINEL{}", "c1".repeat(32_000)));
        request.journal_path = root.path().display().to_string();
        request.max_output_tokens = 1_280;
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        let GenerateResult::Success(success) = result else {
            panic!("{result:?}");
        };
        assert_eq!(transport.completion_posts, 1);
        assert_eq!(transport.count_posts, 4);
        let budget = success.input_budget.unwrap();
        assert!(budget.used_overflow_text && budget.clipped);
        assert!(budget.dropped_chars > 0);
        assert_eq!(success.request_budget.estimated_prompt_tokens, 14_000);
        assert_eq!(success.request_budget.clamped_max_tokens, 1_280);
        let body = &transport.completion_bodies[0];
        assert_eq!(body["max_tokens"], 1_280);
        let shown = body["messages"][0]["content"].as_str().unwrap();
        assert!(shown.contains(TRUNCATION_MARKER));
        assert!(shown.contains("c1"));
        assert!(!shown.contains("RAW_SENTINEL"));
        assert!(shown.ends_with("\nPROTECTED"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_overflow_shrinks_and_reverifies_when_tokenize_undercounts() {
        let mut transport = ScriptedTransport::new([ok_http(json!({
            "choices": [{"message": {"content": "shrunk response"}, "finish_reason": "stop"}]
        }))]);
        serve_window(&mut transport, SERVED_16K);
        transport.tokenize_divisor = Some(4);
        transport.input_token_queue = std::collections::VecDeque::from([
            SERVED_16K - 511, // exact count overflows
            SERVED_16K - 511, // first fitted loud recount still overflows
            1_000,            // second fitted loud recount fits
        ]);
        let root = tempfile::tempdir().expect("journal");
        let huge_transcript = format!(
            "## Entry 1\n{}\n## Entry 2\n{}",
            "x".repeat(30_000),
            "y".repeat(30_000)
        );
        let mut request = input(json!([huge_transcript, "instruction"]));
        request.journal_path = root.path().display().to_string();
        request.max_output_tokens = 512;
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        assert!(matches!(result, GenerateResult::Success(_)));
        assert!(transport.tokenize_posts >= 1);
        assert!(transport.count_posts >= 3);
        assert_eq!(transport.completion_posts, 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_overflow_shrink_loop_is_bounded() {
        let mut transport = ScriptedTransport::new([]);
        serve_window(&mut transport, SERVED_16K);
        transport.tokenize_divisor = Some(4);
        transport.input_tokens = SERVED_16K - 511;
        let huge_transcript = format!(
            "## Entry 1\n{}\n## Entry 2\n{}",
            "x".repeat(30_000),
            "y".repeat(30_000)
        );
        let outcome = generate_with(
            input(json!([huge_transcript, "instruction"])),
            &mut transport,
            |_| ConnectOutcome::Ready { server: server() },
        );
        let GenerateResult::Failure(failure) = outcome else {
            panic!("expected failure when shrink loop exhausts attempts");
        };
        assert_eq!(
            failure.reason_code.as_deref(),
            Some("context_fitted_overflow")
        );
        assert_eq!(transport.completion_posts, 0);
        assert!(transport.count_posts <= LINUX_TEXT_OVERFLOW_SHRINK_ATTEMPTS as usize + 2);
        assert!(transport.tokenize_posts >= 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_overflow_feedback_covers_fixed_chat_body_overhead() {
        let mut transport = ScriptedTransport::new([ok_http(json!({
            "choices": [{"message": {"content": "fitted response"}, "finish_reason": "stop"}]
        }))]);
        serve_window(&mut transport, SERVED_16K);
        transport.tokenize_divisor = Some(4);
        transport.input_token_queue = std::collections::VecDeque::from([
            SERVED_16K - 511,
            25_000,
            19_000,
            16_500,
            15_000,
            15_000,
        ]);
        let root = tempfile::tempdir().expect("journal");
        let huge_transcript = format!(
            "## Entry 1\n{}\n## Entry 2\n{}",
            " x".repeat(40_000),
            " y".repeat(40_000)
        );
        let mut request = input(json!([huge_transcript, "instruction"]));
        request.journal_path = root.path().display().to_string();
        request.max_output_tokens = 512;
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        assert!(matches!(result, GenerateResult::Success(_)));
        assert_eq!(transport.count_posts, 6);
        assert_eq!(transport.completion_posts, 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_overflow_reclamps_max_tokens_when_tokenize_undercounts() {
        let mut transport = ScriptedTransport::new([ok_http(json!({
            "choices": [{"message": {"content": "response"}, "finish_reason": "stop"}]
        }))]);
        // Tokenizer undercounts so fitted prompt estimate is small, but loud recount is 15_000.
        // A 16_384 served window: 15_000 + 256 + 256 = 15_512 <= 16_384.
        // Available room = 16_384 - 15_000 - 256 = 1_128.
        // Requested max output tokens = 4_096. Clamped max tokens must become 1_128.
        serve_window(&mut transport, SERVED_16K);
        transport.tokenize_divisor = Some(4);
        transport.input_token_queue = std::collections::VecDeque::from([
            SERVED_16K - 511, // exact count overflows
            15_000,           // loud recount of fitted body
            15_000,           // count of stabilized body
        ]);
        let root = tempfile::tempdir().expect("journal");
        let huge_transcript = format!(
            "## Entry 1\n{}\n## Entry 2\n{}",
            " x".repeat(40_000),
            " y".repeat(40_000)
        );
        let mut request = input(json!([huge_transcript, "instruction"]));
        request.journal_path = root.path().display().to_string();
        request.max_output_tokens = 4_096;
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        let GenerateResult::Success(success) = result else {
            panic!("expected success after re-clamping, got: {result:?}");
        };
        assert!(success.input_budget.is_some());
        assert_eq!(transport.completion_posts, 1);
        let posted_body = &transport.completion_bodies[0];
        assert_eq!(posted_body["max_tokens"], 1_128);
        let budget = &success.request_budget;
        assert_eq!(budget.estimated_prompt_tokens, 15_000);
        assert_eq!(
            budget.clamped_max_tokens,
            posted_body["max_tokens"].as_u64().unwrap() as u32
        );
        assert_eq!(budget.clamped_max_tokens, 1_128);
        assert_eq!(budget.window, SERVED_16K);
        assert_eq!(budget.requested_max_output_tokens, 4_096);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_text_overflow_preserved_content_is_unfittable() {
        let mut transport = ScriptedTransport::new([]);
        serve_window(&mut transport, SERVED_16K);
        transport.input_tokens = SERVED_16K - 511;
        let huge_preserved = "z".repeat(60_000);
        let outcome = generate_with(
            input(json!(["small transcript", huge_preserved])),
            &mut transport,
            |_| ConnectOutcome::Ready { server: server() },
        );
        let GenerateResult::Failure(failure) = outcome else {
            panic!("expected failure on un-fittable preserved content");
        };
        assert_eq!(
            failure.reason_code.as_deref(),
            Some("context_preserved_overflow")
        );
        assert_eq!(transport.completion_posts, 0);
        assert_eq!(transport.count_posts, 1);
    }

    fn generate_against(
        completions: impl IntoIterator<Item = Result<HttpResponse, String>>,
    ) -> (GenerateResult, usize) {
        let root = tempfile::tempdir().expect("journal");
        let mut request = input(json!("Hello"));
        request.journal_path = root.path().to_str().expect("utf-8 journal path").to_owned();
        let mut transport = ScriptedTransport::new(completions);
        let result = generate_with(request, &mut transport, |_| ConnectOutcome::Ready {
            server: server(),
        });
        (result, transport.completion_posts)
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn ios_generate_cancels_the_shared_queue_without_posting_or_leaving_a_ticket() {
        use solstone_core_journal_config::work_priority::WorkPriority;
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
            mpsc,
        };
        let root = tempfile::tempdir().unwrap();
        let admission = admission_dir(root.path());
        let held = acquire_local_slot(&admission, 1, None, false, WorkPriority::default()).unwrap();
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = cancelled.clone();
        let mut request = input(json!("Hello"));
        request.platform = Platform::Ios;
        request.journal_path = root.path().to_str().unwrap().to_owned();
        let (sent, response) = mpsc::sync_channel(1);
        let worker = std::thread::spawn(move || {
            let mut transport = ScriptedTransport::new([]);
            transport.props = Some(HttpResponse {
                status: 200,
                body: json!({"n_ctx":32768,"total_slots":1}).to_string(),
            });
            transport.tokenize_divisor = Some(1);
            let mut authority =
                crate::connect::LocalInferenceAuthority::new(7, 8080, "secret".into(), None);
            authority.retirement = Some(Arc::new(crate::embedded::InferenceRetirement::default()));
            let result = generate_with_connected_server_at(
                request,
                &mut transport,
                server(),
                Some(&mut authority),
                Instant::now(),
                Some(&GenerateControl {
                    priority: WorkPriority::default(),
                    cancelled: &|| worker_cancelled.load(Ordering::Acquire),
                }),
            );
            sent.send((result, transport.completion_posts)).unwrap();
        });
        let deadline = Instant::now() + Duration::from_secs(2);
        let has_ticket = || {
            std::fs::read_dir(&admission)
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("wait-"))
        };
        while !has_ticket() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(
            has_ticket(),
            "Generate did not reach shared admission after authenticated preflight"
        );
        cancelled.store(true, Ordering::Release);
        let (result, posts) = response.recv_timeout(Duration::from_secs(2)).unwrap();
        worker.join().unwrap();
        assert_eq!(posts, 0);
        let GenerateResult::Failure(failure) = result else {
            panic!("cancelled queue generated")
        };
        assert!(failure.inference.unwrap().cancelled);
        assert!(!has_ticket());
        drop(held);
        assert!(
            acquire_local_slot(
                &admission,
                1,
                Some(Duration::from_secs(1)),
                false,
                WorkPriority::default()
            )
            .is_ok()
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn admitted_disconnect_transfers_the_slot_and_rejects_a_stale_queued_generate() {
        use solstone_core_journal_config::work_priority::WorkPriority;
        use std::path::Path;
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
            mpsc,
        };
        struct Interrupted {
            inner: ScriptedTransport,
            entered: mpsc::SyncSender<()>,
            disconnect: mpsc::Receiver<()>,
        }
        impl GenerateTransport for Interrupted {
            fn get(
                &mut self,
                b: &str,
                p: &str,
                t: Duration,
                a: Option<&str>,
            ) -> Result<HttpResponse, String> {
                self.inner.get(b, p, t, a)
            }
            fn post_json(
                &mut self,
                b: &str,
                p: &str,
                v: &Value,
                t: Duration,
                a: Option<&str>,
            ) -> Result<HttpResponse, String> {
                if p == "/v1/chat/completions" {
                    self.entered.send(()).unwrap();
                    self.disconnect
                        .recv_timeout(Duration::from_secs(2))
                        .unwrap();
                    Err("client connection interrupted".into())
                } else {
                    self.inner.post_json(b, p, v, t, a)
                }
            }
        }
        fn transport() -> ScriptedTransport {
            let mut transport = ScriptedTransport::new([]);
            transport.props = Some(HttpResponse {
                status: 200,
                body: json!({"n_ctx":32768,"total_slots":1}).to_string(),
            });
            transport.tokenize_divisor = Some(1);
            transport
        }
        fn call<T: GenerateTransport>(
            root: &Path,
            retirement: Arc<crate::embedded::InferenceRetirement>,
            refreshes: Arc<AtomicUsize>,
            transport: &mut T,
        ) -> GenerateResult {
            let mut request = input(json!("Hello"));
            request.platform = Platform::Ios;
            request.journal_path = root.display().to_string();
            let mut authority = crate::connect::LocalInferenceAuthority::new(
                7,
                8080,
                "old-attempt-secret".into(),
                Some(Box::new(move |_| {
                    refreshes.fetch_add(1, Ordering::SeqCst);
                    Err("must not refresh inside shared admission".into())
                })),
            );
            authority.retirement = Some(retirement);
            generate_with_connected_server_at(
                request,
                transport,
                server(),
                Some(&mut authority),
                Instant::now(),
                Some(&GenerateControl {
                    priority: WorkPriority::default(),
                    cancelled: &|| false,
                }),
            )
        }
        let root = tempfile::tempdir().unwrap();
        let admission = admission_dir(root.path());
        let retirement = Arc::new(crate::embedded::InferenceRetirement::default());
        let refreshes = Arc::new(AtomicUsize::new(0));
        let (sent_entered, entered) = mpsc::sync_channel(1);
        let (disconnect, disconnected) = mpsc::sync_channel(1);
        let first_root = root.path().to_owned();
        let first_retirement = retirement.clone();
        let first_refresh = refreshes.clone();
        let first = std::thread::spawn(move || {
            call(
                &first_root,
                first_retirement,
                first_refresh,
                &mut Interrupted {
                    inner: transport(),
                    entered: sent_entered,
                    disconnect: disconnected,
                },
            )
        });
        entered.recv_timeout(Duration::from_secs(2)).unwrap();
        let second_root = root.path().to_owned();
        let second_retirement = retirement.clone();
        let second_refresh = refreshes.clone();
        let second = std::thread::spawn(move || {
            let mut transport = transport();
            let result = call(
                &second_root,
                second_retirement,
                second_refresh,
                &mut transport,
            );
            (result, transport.completion_posts)
        });
        let queued = || {
            std::fs::read_dir(&admission)
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with("wait-"))
        };
        let deadline = Instant::now() + Duration::from_secs(2);
        while !queued() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(
            queued(),
            "second call reached admission with its old accepted credential"
        );
        disconnect.send(()).unwrap();
        assert!(matches!(first.join().unwrap(), GenerateResult::Failure(_)));
        assert!(retirement.requested());
        let (result, posts) = second.join().unwrap();
        assert_eq!(posts, 0);
        assert_eq!(refreshes.load(Ordering::SeqCst), 0);
        let GenerateResult::Failure(failure) = result else {
            panic!("stale generation posted")
        };
        assert_eq!(failure.reason_code.as_deref(), Some("model_not_ready"));
        // HTTP has returned, but the owned native join has not acknowledged.
        assert!(
            acquire_local_slot(
                &admission,
                1,
                Some(Duration::from_millis(30)),
                false,
                WorkPriority::default()
            )
            .is_err()
        );
        retirement.confirm_joined();
        assert!(
            acquire_local_slot(
                &admission,
                1,
                Some(Duration::from_secs(1)),
                false,
                WorkPriority::default()
            )
            .is_ok()
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn successful_ios_completion_keeps_the_native_generation_warm() {
        use solstone_core_journal_config::work_priority::WorkPriority;
        use std::sync::Arc;
        let root = tempfile::tempdir().unwrap();
        let retirement = Arc::new(crate::embedded::InferenceRetirement::default());
        let mut request = input(json!("Hello"));
        request.platform = Platform::Ios;
        request.journal_path = root.path().display().to_string();
        let mut transport = ScriptedTransport::new([ok_http(
            json!({"choices":[{"message":{"content":"hello"},"finish_reason":"stop"}]}),
        )]);
        transport.props = Some(HttpResponse {
            status: 200,
            body: json!({"n_ctx":32768,"total_slots":1}).to_string(),
        });
        transport.tokenize_divisor = Some(1);
        let mut authority =
            crate::connect::LocalInferenceAuthority::new(7, 8080, "secret".into(), None);
        authority.retirement = Some(retirement.clone());
        let result = generate_with_connected_server_at(
            request,
            &mut transport,
            server(),
            Some(&mut authority),
            Instant::now(),
            Some(&GenerateControl {
                priority: WorkPriority::default(),
                cancelled: &|| false,
            }),
        );
        assert!(matches!(result, GenerateResult::Success(_)));
        assert!(retirement.is_live());
        assert!(!retirement.requested());
        assert!(
            acquire_local_slot(
                &admission_dir(root.path()),
                1,
                Some(Duration::from_secs(1)),
                false,
                WorkPriority::default()
            )
            .is_ok()
        );
    }

    #[test]
    fn empty_completion_retries_once_and_can_succeed() {
        let (result, posts) = generate_against([
            ok_http(json!({"choices": []})),
            ok_http(json!({
                "choices": [{"message": {"content": "hello"}, "finish_reason": "stop"}]
            })),
        ]);
        let GenerateResult::Success(success) = result else {
            panic!("expected success after retry, got {result:?}");
        };
        assert_eq!(success.text, "hello");
        assert_eq!(success.finish_reason, "stop");
        assert_eq!(posts, 2);
    }

    #[test]
    fn empty_completion_retry_that_is_also_empty_is_final() {
        let (result, posts) = generate_against([
            ok_http(json!({"choices": []})),
            ok_http(json!({"choices": []})),
        ]);
        let GenerateResult::Failure(failure) = result else {
            panic!("expected failure after two empty completions, got {result:?}");
        };
        assert_eq!(failure.reason_code.as_deref(), Some("empty_completion"));
        assert_eq!(posts, 2);
    }

    #[test]
    fn non_array_choices_does_not_retry() {
        let (result, posts) = generate_against([ok_http(json!({"choices": "bad"}))]);
        let GenerateResult::Failure(failure) = result else {
            panic!("expected response_invalid without retry, got {result:?}");
        };
        assert_eq!(failure.reason_code.as_deref(), Some("response_invalid"));
        assert_eq!(posts, 1);
    }

    #[test]
    fn generate_with_authority_refreshes_on_401() {
        let root = tempfile::tempdir().expect("journal");
        let mut request = input(json!("Hello"));
        request.journal_path = root.path().to_str().expect("utf-8 journal path").to_owned();

        let mut transport = ScriptedTransport::new([
            Ok(HttpResponse {
                status: 401,
                body: "unauthorized".into(),
            }),
            ok_http(json!({
                "choices": [{"message": {"content": "refreshed hello"}, "finish_reason": "stop"}]
            })),
        ]);

        let mut auth = crate::connect::LocalInferenceAuthority::new(
            1,
            8080,
            "secret-token-1".into(),
            Some(Box::new(|_| Ok((2, 9090, "secret-token-2".into())))),
        );

        let result =
            generate_with_connected_server(request, &mut transport, server(), Some(&mut auth));

        let GenerateResult::Success(success) = result else {
            panic!("expected success after 401 retry, got {result:?}");
        };
        assert_eq!(success.text, "refreshed hello");
        assert_eq!(auth.generation, 2);
        assert_eq!(auth.port, 9090);
        assert_eq!(auth.token, "secret-token-2");
        assert!(auth.refreshed);
        assert_eq!(transport.completion_posts, 2);
        assert_eq!(transport.auth_tokens.len(), 3); // input_tokens count + 2 completion posts
        assert_eq!(transport.auth_tokens[0], Some("secret-token-1".into()));
        assert_eq!(transport.auth_tokens[1], Some("secret-token-1".into()));
        assert_eq!(transport.auth_tokens[2], Some("secret-token-2".into()));
    }
    struct WindowsPreflight {
        reject: Option<(&'static str, u16)>,
        completions: usize,
        calls: usize,
    }
    impl GenerateTransport for WindowsPreflight {
        fn get(
            &mut self,
            _: &str,
            path: &str,
            _: Duration,
            _: Option<&str>,
        ) -> Result<HttpResponse, String> {
            self.calls += 1;
            if let Some((rejected, status)) = self.reject
                && path == rejected
            {
                return Ok(HttpResponse {
                    status,
                    body: String::new(),
                });
            }
            ok_http(json!({"default_generation_settings":{"n_ctx":16384},"total_slots":1}))
        }
        fn post_json(
            &mut self,
            _: &str,
            path: &str,
            _: &Value,
            _: Duration,
            _: Option<&str>,
        ) -> Result<HttpResponse, String> {
            self.calls += 1;
            if let Some((rejected, status)) = self.reject
                && path == rejected
            {
                return Ok(HttpResponse {
                    status,
                    body: String::new(),
                });
            }
            if path == "/tokenize" {
                return ok_http(json!({"tokens":[1,2]}));
            }
            self.completions += 1;
            ok_http(json!({"choices":[]}))
        }
    }

    #[test]
    fn authority_preflight_auth_refusal_never_posts_inference_and_empty_success_never_replays() {
        for platform in [Platform::Windows, Platform::Android, Platform::Ios] {
            for reject in [
                Some(("/props", 401)),
                Some(("/props", 403)),
                Some(("/tokenize", 401)),
                Some(("/tokenize", 403)),
                None,
            ] {
                let root = tempfile::tempdir().unwrap();
                let mut request = input(json!("private journal context"));
                request.platform = platform;
                request.journal_path = root.path().display().to_string();
                let server = server();
                let mut authority = crate::connect::LocalInferenceAuthority::new(
                    1,
                    server.port,
                    "token".into(),
                    None,
                );
                let mut transport = WindowsPreflight {
                    reject,
                    completions: 0,
                    calls: 0,
                };
                let result = generate_with_connected_server(
                    request,
                    &mut transport,
                    server,
                    Some(&mut authority),
                );
                let GenerateResult::Failure(failure) = result else {
                    panic!("expected rejected preflight or empty completion")
                };
                if reject.is_some() {
                    assert_eq!(
                        failure.reason_code.as_deref(),
                        Some("local_endpoint_contract_failed")
                    );
                }
                assert_eq!(
                    transport.completions,
                    usize::from(reject.is_none()),
                    "{platform:?} {reject:?}"
                );
            }
        }
    }

    #[test]
    fn an_expired_operation_does_not_start_preflight() {
        let mut request = input(json!("private journal context"));
        request.platform = Platform::Windows;
        request.timeout_s = Some(0.0);
        let server = server();
        let mut authority =
            crate::connect::LocalInferenceAuthority::new(1, server.port, "token".into(), None);
        let mut transport = WindowsPreflight {
            reject: None,
            completions: 0,
            calls: 0,
        };
        let result =
            generate_with_connected_server(request, &mut transport, server, Some(&mut authority));
        assert!(matches!(result, GenerateResult::Failure(_)));
        assert_eq!(transport.calls, 0);
    }
}
