// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared provider dispatch for process and app-owned Generate calls.

use serde_json::{Value, json};
use solstone_core_journal_config::read_journal_config;
use solstone_core_local::LocalInferenceAuthority;
use std::borrow::Cow;
use std::path::Path;

/// Admission and cancellation belonging to one hosted call, never process globals.
pub struct GenerateCallContext<'a> {
    pub priority: solstone_core_journal_config::work_priority::WorkPriority,
    pub cancellation: &'a solstone_core_generate::Cancellation<'a>,
}

/// Resolve the journal's configured lane and run the production Generate policy.
/// The local authority factory is called only for bundled local inference.
///
/// # Errors
/// Returns configuration, response encoding or local-runtime errors. Provider
/// and attestation refusals remain typed Generate responses. A definitive
/// rejection whose journal record could not be published is returned as Err.
pub fn respond(
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    acquire_local_inference_authority: impl FnOnce(&Path) -> Option<LocalInferenceAuthority>,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<solstone_core_generate::GenerateResponse, String> {
    let config = match read_journal_config(journal) {
        Ok(read) => read.config.unwrap_or_default(),
        Err(error) => return Err(format!("could not read journal config: {error}")),
    };
    respond_config(
        request,
        endpoint_runtime,
        journal,
        &config,
        acquire_local_inference_authority,
        true,
        true,
        None,
        &GenerateCallContext {
            priority: solstone_core_journal_config::work_priority::WorkPriority::from_environment(
            )?,
            cancellation,
        },
        Turn::Wait { may_forward: true },
    )
}

/// Run the same dispatch against an explicit owner-selected configuration.
/// Process overrides are ignored. Arbitrary content is admitted and retained
/// for the caller-supplied configuration. The existing exact canned probe is
/// the only exemption.
///
/// # Errors
/// Returns response encoding or local-runtime errors; provider refusals stay typed.
/// A definitive rejection whose journal record could not be published is returned as Err.
pub fn respond_with_config(
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    config: &serde_json::Map<String, Value>,
    acquire_local_inference_authority: impl FnOnce(&Path) -> Option<LocalInferenceAuthority>,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<solstone_core_generate::GenerateResponse, String> {
    respond_config(
        request,
        endpoint_runtime,
        journal,
        config,
        acquire_local_inference_authority,
        false,
        true,
        None,
        &GenerateCallContext {
            priority: solstone_core_journal_config::work_priority::WorkPriority::from_environment(
            )?,
            cancellation,
        },
        // A caller's own configuration is not the supervisor's to serve.
        Turn::Wait { may_forward: false },
    )
}

/// Dispatch an app-owned call with its admitted task priority and owner configuration.
///
/// # Errors
/// Returns configuration, response encoding or local-runtime errors.
pub fn respond_with_context(
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    acquire_local_inference_authority: impl FnOnce(&Path) -> Option<LocalInferenceAuthority>,
    context: &GenerateCallContext<'_>,
) -> Result<solstone_core_generate::GenerateResponse, String> {
    respond_with_mobile_local_timeout(
        request,
        endpoint_runtime,
        journal,
        acquire_local_inference_authority,
        context,
        None,
    )
}

/// Carry a trusted talent allowance to the actual lane selection. The wire
/// request retains its base timeout and exposes no allowance field.
///
/// # Errors
/// Returns invalid-allowance, configuration and provider-dispatch errors.
pub fn respond_with_mobile_local_timeout(
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    acquire_local_inference_authority: impl FnOnce(&Path) -> Option<LocalInferenceAuthority>,
    context: &GenerateCallContext<'_>,
    mobile_local_timeout: Option<std::time::Duration>,
) -> Result<solstone_core_generate::GenerateResponse, String> {
    if mobile_local_timeout.is_some_and(|timeout| {
        timeout.is_zero() || std::time::Duration::try_from_secs_f64(timeout.as_secs_f64()).is_err()
    }) {
        return Err("mobile local timeout is outside the supported range".to_owned());
    }
    let config = read_journal_config(journal)
        .map_err(|error| format!("could not read journal config: {error}"))?
        .config
        .unwrap_or_default();
    respond_config(
        request,
        endpoint_runtime,
        journal,
        &config,
        acquire_local_inference_authority,
        false,
        true,
        mobile_local_timeout,
        context,
        Turn::Wait { may_forward: true },
    )
}

// Bind a private handoff to its selected endpoint without forwarding credentials.
// This is a comparison only. The supervisor still resolves its own settings and
// performs the normal content, channel and attestation checks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConfidentialRoute(pub(crate) [u8; 32]);

impl ConfidentialRoute {
    pub(crate) fn for_endpoint(endpoint: &solstone_core_local::ByoEndpoint) -> Self {
        let mut hash = ring::digest::Context::new(&ring::digest::SHA256);
        for field in [&endpoint.base_url, &endpoint.served_model_id]
            .into_iter()
            .chain(endpoint.credential.iter())
        {
            hash.update(&(field.len() as u64).to_be_bytes());
            hash.update(field.as_bytes());
        }
        let mut route = [0; 32];
        route.copy_from_slice(hash.finish().as_ref());
        Self(route)
    }
}

/// Whether a call still waits for its turn in the journal's call line, or a
/// caller elsewhere already holds that turn for it.
#[derive(Clone, Copy)]
enum Turn {
    /// Wait in the line. A confidential call on the journal's own
    /// configuration may then hand the call to the journal's supervisor.
    Wait { may_forward: bool },
    /// The supervisor serving a confidential call another process has taken
    /// its turn for: waiting again would wait on that caller.
    #[cfg_attr(not(any(unix, windows)), allow(dead_code))]
    Held(ConfidentialRoute),
}

/// Serve a confidential call handed over by a process that already holds its
/// turn in the call line, on this process's one channel.
#[cfg(any(unix, windows))]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn respond_in_held_turn(
    route: ConfidentialRoute,
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    context: &GenerateCallContext<'_>,
) -> Result<solstone_core_generate::GenerateResponse, String> {
    respond_in_held_turn_with_packaged(
        route,
        request,
        endpoint_runtime,
        journal,
        context,
        solstone_core_journal_config::packaged_locales(),
    )
}

#[cfg(any(unix, windows))]
pub(crate) fn respond_in_held_turn_with_packaged(
    route: ConfidentialRoute,
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    context: &GenerateCallContext<'_>,
    packaged: &[&'static str],
) -> Result<solstone_core_generate::GenerateResponse, String> {
    let config = read_journal_config(journal)
        .map_err(|error| format!("could not read journal config: {error}"))?
        .config
        .unwrap_or_default();
    respond_config_with_packaged(
        request,
        endpoint_runtime,
        journal,
        &config,
        |_| None,
        false,
        true,
        None,
        context,
        Turn::Held(route),
        packaged,
    )
}

/// Whether the supervisor, which reads the journal's saved configuration with
/// no process overrides, would choose the same confidential engine.
fn forwardable(config: &serde_json::Map<String, Value>, process_overrides: bool) -> bool {
    use crate::overrides::{
        API_KEY_OVERRIDE_ENV, BASE_URL_OVERRIDE_ENV, MODEL_OVERRIDE_ENV, PROVIDER_OVERRIDE_ENV,
    };
    !process_overrides
        || ([
            API_KEY_OVERRIDE_ENV,
            BASE_URL_OVERRIDE_ENV,
            MODEL_OVERRIDE_ENV,
            PROVIDER_OVERRIDE_ENV,
        ]
        .iter()
        .all(|name| crate::overrides::non_blank_process_env(name).is_none())
            && matches!(
                crate::lane::resolve_lane_with(config, |_| None).1,
                crate::LaneOutcome::ConfidentialEndpoint(_)
            ))
}

/// The owner's provider test and the health check: short calls that report
/// whether an engine answers, not thinking.
fn connection_check(request: &solstone_core_generate::GenerateRequest) -> bool {
    crate::credential_binding::canned_probe(request)
        || request.context == solstone_core_generate::HEALTH_BRAIN_GENERATE_CONTEXT
}

/// Whether this outcome reaches a model; refusals and missing engines do not.
fn calls_a_model(outcome: &crate::LaneOutcome) -> bool {
    matches!(
        outcome,
        crate::LaneOutcome::BundledLocal
            | crate::LaneOutcome::ByoEndpoint(_)
            | crate::LaneOutcome::ConfidentialEndpoint(_)
            | crate::LaneOutcome::Anthropic
            | crate::LaneOutcome::OpenAi
            | crate::LaneOutcome::Google
            | crate::LaneOutcome::ChatGpt
    )
}

#[allow(clippy::too_many_arguments)]
fn respond_config(
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    config: &serde_json::Map<String, Value>,
    acquire_local_inference_authority: impl FnOnce(&Path) -> Option<LocalInferenceAuthority>,
    process_overrides: bool,
    admit_content: bool,
    mobile_local_timeout: Option<std::time::Duration>,
    context: &GenerateCallContext<'_>,
    turn: Turn,
) -> Result<solstone_core_generate::GenerateResponse, String> {
    respond_config_with_packaged(
        request,
        endpoint_runtime,
        journal,
        config,
        acquire_local_inference_authority,
        process_overrides,
        admit_content,
        mobile_local_timeout,
        context,
        turn,
        solstone_core_journal_config::packaged_locales(),
    )
}

#[cfg(test)]
type DispatchCapture = (
    &'static str,
    Vec<(&'static str, solstone_core_generate::GenerateRequest)>,
);

#[cfg(test)]
static DISPATCH_CAPTURE: std::sync::Mutex<Option<DispatchCapture>> = std::sync::Mutex::new(None);

#[cfg(test)]
fn capture_dispatched(
    lane: &'static str,
    request: &solstone_core_generate::GenerateRequest,
    provider: &str,
    request_id: &Option<String>,
) -> Option<solstone_core_generate::GenerateResponse> {
    let mut slot = DISPATCH_CAPTURE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((expected_id, entries)) = slot.as_mut()
        && request.id.as_deref() == Some(*expected_id)
    {
        entries.push((lane, request.clone()));
        return Some(solstone_core_generate::GenerateResponse::Refused(
            crate::refusal_for(
                &crate::LaneOutcome::UnimplementedLane,
                provider,
                request_id.clone(),
            ),
        ));
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn respond_config_with_packaged(
    request: &solstone_core_generate::GenerateRequest,
    endpoint_runtime: &crate::EndpointRuntime,
    journal: &Path,
    config: &serde_json::Map<String, Value>,
    acquire_local_inference_authority: impl FnOnce(&Path) -> Option<LocalInferenceAuthority>,
    process_overrides: bool,
    admit_content: bool,
    mobile_local_timeout: Option<std::time::Duration>,
    context: &GenerateCallContext<'_>,
    turn: Turn,
    packaged: &[&'static str],
) -> Result<solstone_core_generate::GenerateResponse, String> {
    let cancellation = context.cancellation;
    if cancellation.is_cancelled() {
        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
    }
    let gate = crate::credential_binding::ContentGate {
        journal,
        admit_content,
        process_overrides,
        cancellation,
    };
    let request_id = request.id.clone();
    let (provider, outcome) = if process_overrides {
        crate::resolve_lane(config)
    } else {
        crate::lane::resolve_lane_with(config, |_| None)
    };
    if let Turn::Held(expected) = turn
        && !matches!(&outcome, crate::LaneOutcome::ConfidentialEndpoint(current)
            if ConfidentialRoute::for_endpoint(current) == expected)
    {
        return Err("confidential selection changed".into());
    }
    let routed_request = request_for_lane(request, &outcome, mobile_local_timeout);
    let request = routed_request.as_ref();
    // Leaving confidential processing closes its idle connection; a check of
    // another engine is not leaving it.
    if !matches!(outcome, crate::LaneOutcome::ConfidentialEndpoint(_)) && !connection_check(request)
    {
        endpoint_runtime.drain_idle_pool();
    }
    // Own-endpoint save checks must take their turn too: a single-slot server
    // otherwise spends the check's response timeout waiting behind our call.
    // Health refresh holds this turn in its parent, before opening its lease.
    let endpoint_check = matches!(outcome, crate::LaneOutcome::ByoEndpoint(_))
        && connection_check(request)
        && request.context != solstone_core_generate::HEALTH_BRAIN_GENERATE_CONTEXT;
    let _turn = if matches!(turn, Turn::Wait { .. })
        && calls_a_model(&outcome)
        && (!connection_check(request) || endpoint_check)
    {
        match solstone_core_local::admission::wait_for_model_call(
            journal,
            if endpoint_check {
                solstone_core_journal_config::work_priority::WorkPriority::default()
            } else {
                context.priority
            },
            &|| cancellation.is_cancelled(),
        ) {
            Ok(turn) => Some(turn),
            Err(solstone_core_local::admission::CheckedAdmissionError::Cancelled) => {
                return Ok(solstone_core_generate::GenerateResponse::Cancelled);
            }
            // The line orders calls; it is no safety boundary. A journal whose
            // line cannot be opened still makes its call, unordered.
            Err(solstone_core_local::admission::CheckedAdmissionError::Admission(error)) => {
                log::warn!(
                    "model call line is unavailable, so this call runs unordered: {error:?}"
                );
                None
            }
        }
    } else {
        None
    };
    let response = match outcome {
        crate::LaneOutcome::BundledLocal => {
            let outbound = crate::output_language::apply_for(request, config, packaged);
            let request = outbound.as_ref();
            #[cfg(test)]
            if let Some(captured) = capture_dispatched("bundled", request, &provider, &request_id) {
                return Ok(captured);
            }
            let mut authority = acquire_local_inference_authority(journal);
            match crate::bundled::bundled_generate_with_context(
                request,
                journal,
                authority.as_mut(),
                context,
            ) {
                Ok(solstone_core_local::GenerateResult::Success(mut success)) => {
                    if cancellation.is_cancelled() {
                        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
                    }
                    let usage = success
                        .usage
                        .as_ref()
                        .map(serde_json::to_value)
                        .transpose()
                        .map_err(|error| error.to_string())?
                        .unwrap_or_else(|| json!({}));
                    let assessment = crate::validation::assess_provider_result_for(
                        crate::ProviderResultView {
                            journal_path: journal,
                            context: &request.context,
                            model: &success.model,
                            text: &success.text,
                            finish_reason: &success.finish_reason,
                            usage: &usage,
                            json_output: request.json_output,
                            raw_response_snippet: None,
                            thinking_seen: false,
                        },
                        Some(&provider),
                    );
                    if let Some(error) = assessment.token_log_error {
                        eprintln!("generate token usage log failed: {error}");
                    }
                    if let Some(failure) = assessment.failure {
                        solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                            &crate::LaneOutcome::ValidationFailure(failure),
                            &provider,
                            request_id.clone(),
                        ))
                    } else {
                        let schema_validation = apply_schema_validation(
                            &request.context,
                            &mut success.text,
                            request.json_schema.as_ref(),
                        );
                        let response = generated_response(request, success, schema_validation)?;
                        solstone_core_generate::GenerateResponse::Generated(Box::new(response))
                    }
                }
                Ok(solstone_core_local::GenerateResult::Failure(failure)) => {
                    if cfg!(target_os = "ios") && cancellation.is_cancelled() {
                        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
                    }
                    solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                        &crate::LaneOutcome::BundledFailure(Box::new(failure)),
                        &provider,
                        request_id.clone(),
                    ))
                }
                Err(error) => {
                    return Err(format!("bundled local generate is unavailable: {error:?}"));
                }
            }
        }
        crate::LaneOutcome::ByoEndpoint(endpoint) => {
            let outbound = crate::output_language::apply_for(request, config, packaged);
            let request = outbound.as_ref();
            #[cfg(test)]
            if let Some(captured) = capture_dispatched("byo", request, &provider, &request_id) {
                return Ok(captured);
            }
            endpoint_result_response(
                crate::endpoint::endpoint_generate_with_context(
                    request,
                    &endpoint,
                    config,
                    endpoint_runtime,
                    context,
                    Some(&gate),
                )?,
                request,
                journal,
                &provider,
                &provider,
                request_id.clone(),
                cancellation,
            )?
        }
        crate::LaneOutcome::ConfidentialEndpoint(endpoint) => {
            // A Generate process hands its call to the journal's supervisor,
            // which keeps the journal's one confidential connection.
            let forwarded = if matches!(turn, Turn::Wait { may_forward: true })
                && !connection_check(request)
            {
                if cancellation.is_cancelled() {
                    return Ok(solstone_core_generate::GenerateResponse::Cancelled);
                }
                let current = read_journal_config(journal)
                    .map_err(|error| format!("could not read journal config: {error}"))?
                    .config
                    .unwrap_or_default();
                let (_, lane) = if process_overrides {
                    crate::resolve_lane(&current)
                } else {
                    crate::lane::resolve_lane_with(&current, |_| None)
                };
                if !matches!(lane, crate::LaneOutcome::ConfidentialEndpoint(ref saved) if saved == &endpoint)
                {
                    return Err("confidential selection changed".into());
                }
                forwardable(&current, process_overrides)
                    .then(|| {
                        crate::broker::forward(
                            journal,
                            request,
                            context,
                            ConfidentialRoute::for_endpoint(&endpoint),
                        )
                    })
                    .flatten()
            } else {
                None
            };
            if let Some(response) = forwarded {
                response?
            } else {
                let outbound = crate::output_language::apply_for(request, config, packaged);
                let request = outbound.as_ref();
                #[cfg(test)]
                if let Some(captured) =
                    capture_dispatched("confidential", request, &provider, &request_id)
                {
                    return Ok(captured);
                }
                match crate::confidential::confidential_generate_with_context(
                    request,
                    journal,
                    &endpoint,
                    config,
                    endpoint_runtime,
                    context,
                ) {
                    crate::ConfidentialResult::Generated(success) => endpoint_result_response(
                        crate::EndpointResult::Generated(success),
                        request,
                        journal,
                        &provider,
                        "spp",
                        request_id.clone(),
                        cancellation,
                    )?,
                    crate::ConfidentialResult::Failed(failure) => endpoint_result_response(
                        crate::EndpointResult::Failed(failure),
                        request,
                        journal,
                        &provider,
                        &provider,
                        request_id.clone(),
                        cancellation,
                    )?,
                    crate::ConfidentialResult::AttestationNotVerified(detail) => {
                        solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                            &crate::LaneOutcome::AttestationNotVerified(detail),
                            &provider,
                            request_id.clone(),
                        ))
                    }
                    crate::ConfidentialResult::AttestationFailed(detail) => {
                        solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                            &crate::LaneOutcome::AttestationFailed(detail),
                            &provider,
                            request_id.clone(),
                        ))
                    }
                }
            }
        }
        crate::LaneOutcome::Anthropic => {
            let outbound = crate::output_language::apply_for(request, config, packaged);
            let request = outbound.as_ref();
            #[cfg(test)]
            if let Some(captured) = capture_dispatched("anthropic", request, &provider, &request_id)
            {
                return Ok(captured);
            }
            match crate::anthropic::anthropic_generate_admitted(
                request,
                config,
                process_overrides,
                &gate,
            )? {
                crate::AnthropicResult::Generated(mut success) => {
                    if cancellation.is_cancelled() {
                        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
                    }
                    let assessment = crate::validation::assess_provider_result_for(
                        crate::ProviderResultView {
                            journal_path: journal,
                            context: &request.context,
                            model: &success.model,
                            text: &success.text,
                            finish_reason: &success.finish_reason,
                            usage: &success.usage,
                            json_output: request.json_output,
                            raw_response_snippet: success.raw_response_snippet.as_deref(),
                            thinking_seen: success.thinking.is_some(),
                        },
                        Some(&provider),
                    );
                    if let Some(error) = assessment.token_log_error {
                        eprintln!("generate token usage log failed: {error}");
                    }
                    if let Some(failure) = assessment.failure {
                        solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                            &crate::LaneOutcome::ValidationFailure(failure),
                            &provider,
                            request_id.clone(),
                        ))
                    } else {
                        let schema_validation = apply_schema_validation(
                            &request.context,
                            &mut success.text,
                            request.json_schema.as_ref(),
                        );
                        let response =
                            anthropic_generated_response(request, success, schema_validation)?;
                        solstone_core_generate::GenerateResponse::Generated(Box::new(response))
                    }
                }
                crate::AnthropicResult::Failed(failure) => {
                    solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                        &crate::LaneOutcome::AnthropicFailure(failure),
                        &provider,
                        request_id.clone(),
                    ))
                }
            }
        }
        crate::LaneOutcome::OpenAi => {
            let outbound = crate::output_language::apply_for(request, config, packaged);
            let request = outbound.as_ref();
            #[cfg(test)]
            if let Some(captured) = capture_dispatched("openai", request, &provider, &request_id) {
                return Ok(captured);
            }
            match crate::openai::openai_generate_admitted(
                request,
                config,
                process_overrides,
                &gate,
            )? {
                crate::OpenAiResult::Generated(mut success) => {
                    if cancellation.is_cancelled() {
                        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
                    }
                    let assessment = crate::validation::assess_provider_result_for(
                        crate::ProviderResultView {
                            journal_path: journal,
                            context: &request.context,
                            model: &success.model,
                            text: &success.text,
                            finish_reason: &success.finish_reason,
                            usage: &success.usage,
                            json_output: request.json_output,
                            raw_response_snippet: success.raw_response_snippet.as_deref(),
                            thinking_seen: false,
                        },
                        Some(&provider),
                    );
                    if let Some(error) = assessment.token_log_error {
                        eprintln!("generate token usage log failed: {error}");
                    }
                    if let Some(failure) = assessment.failure {
                        solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                            &crate::LaneOutcome::ValidationFailure(failure),
                            &provider,
                            request_id.clone(),
                        ))
                    } else {
                        let schema_validation = apply_schema_validation(
                            &request.context,
                            &mut success.text,
                            request.json_schema.as_ref(),
                        );
                        let response =
                            openai_generated_response(request, success, schema_validation)?;
                        solstone_core_generate::GenerateResponse::Generated(Box::new(response))
                    }
                }
                crate::OpenAiResult::Failed(failure) => {
                    solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                        &crate::LaneOutcome::OpenAiFailure(failure),
                        &provider,
                        request_id.clone(),
                    ))
                }
            }
        }
        crate::LaneOutcome::Google => {
            let outbound = crate::output_language::apply_for(request, config, packaged);
            let request = outbound.as_ref();
            #[cfg(test)]
            if let Some(captured) = capture_dispatched("google", request, &provider, &request_id) {
                return Ok(captured);
            }
            match crate::google::google_generate_admitted(
                request,
                config,
                process_overrides,
                &gate,
            )? {
                crate::GoogleResult::Generated(mut success) => {
                    if cancellation.is_cancelled() {
                        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
                    }
                    let assessment = crate::validation::assess_provider_result_for(
                        crate::ProviderResultView {
                            journal_path: journal,
                            context: &request.context,
                            model: &success.model,
                            text: &success.text,
                            finish_reason: &success.finish_reason,
                            usage: &success.usage,
                            json_output: request.json_output,
                            raw_response_snippet: success.raw_response_snippet.as_deref(),
                            thinking_seen: false,
                        },
                        Some(&provider),
                    );
                    if let Some(error) = assessment.token_log_error {
                        eprintln!("generate token usage log failed: {error}");
                    }
                    if let Some(failure) = assessment.failure {
                        solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                            &crate::LaneOutcome::ValidationFailure(failure),
                            &provider,
                            request_id.clone(),
                        ))
                    } else {
                        let schema_validation = apply_schema_validation(
                            &request.context,
                            &mut success.text,
                            request.json_schema.as_ref(),
                        );
                        let response =
                            google_generated_response(request, success, schema_validation)?;
                        solstone_core_generate::GenerateResponse::Generated(Box::new(response))
                    }
                }
                crate::GoogleResult::Failed(failure) => {
                    solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                        &crate::LaneOutcome::GoogleFailure(failure),
                        &provider,
                        request_id.clone(),
                    ))
                }
            }
        }
        crate::LaneOutcome::ChatGpt => {
            let outbound = crate::output_language::apply_for(request, config, packaged);
            let request = outbound.as_ref();
            let result = if process_overrides {
                #[cfg(test)]
                if let Some(captured) =
                    capture_dispatched("chatgpt_overrides", request, &provider, &request_id)
                {
                    return Ok(captured);
                }
                crate::chatgpt_generate(request, config, journal)
            } else {
                #[cfg(test)]
                if let Some(captured) =
                    capture_dispatched("chatgpt_config", request, &provider, &request_id)
                {
                    return Ok(captured);
                }
                crate::chatgpt::chatgpt_generate_from_config(request, config, journal)
            };
            match result {
                crate::ChatGptResult::Generated(mut success) => {
                    if cancellation.is_cancelled() {
                        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
                    }
                    let assessment = crate::validation::assess_provider_result_for(
                        crate::ProviderResultView {
                            journal_path: journal,
                            context: &request.context,
                            model: &success.model,
                            text: &success.text,
                            finish_reason: &success.finish_reason,
                            usage: &success.usage,
                            json_output: request.json_output,
                            raw_response_snippet: success.raw_response_snippet.as_deref(),
                            thinking_seen: false,
                        },
                        Some(&provider),
                    );
                    if let Some(error) = assessment.token_log_error {
                        eprintln!("generate token usage log failed: {error}");
                    }
                    if let Some(failure) = assessment.failure {
                        solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                            &crate::LaneOutcome::ValidationFailure(failure),
                            &provider,
                            request_id.clone(),
                        ))
                    } else {
                        let schema_validation = apply_schema_validation(
                            &request.context,
                            &mut success.text,
                            request.json_schema.as_ref(),
                        );
                        let response =
                            openai_generated_response(request, success, schema_validation)?;
                        solstone_core_generate::GenerateResponse::Generated(Box::new(response))
                    }
                }
                crate::ChatGptResult::Failed(failure) => {
                    solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                        &crate::LaneOutcome::ChatGptFailure(failure),
                        &provider,
                        request_id.clone(),
                    ))
                }
            }
        }
        crate::LaneOutcome::NoEngine
        | crate::LaneOutcome::AttestationNotVerified(_)
        | crate::LaneOutcome::AttestationFailed(_)
        | crate::LaneOutcome::AttestationStale
        | crate::LaneOutcome::UnimplementedLane => {
            solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                &outcome,
                &provider,
                request_id.clone(),
            ))
        }
        crate::LaneOutcome::BundledFailure(_)
        | crate::LaneOutcome::EndpointFailure(_)
        | crate::LaneOutcome::AnthropicFailure(_)
        | crate::LaneOutcome::OpenAiFailure(_)
        | crate::LaneOutcome::GoogleFailure(_)
        | crate::LaneOutcome::ChatGptFailure(_)
        | crate::LaneOutcome::ValidationFailure(_) => {
            unreachable!("lane resolution cannot return an arm failure")
        }
    };
    if matches!(
        response,
        solstone_core_generate::GenerateResponse::Generated(_)
    ) && cancellation.is_cancelled()
    {
        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
    }
    Ok(response)
}

fn request_for_lane<'a>(
    request: &'a solstone_core_generate::GenerateRequest,
    lane: &crate::LaneOutcome,
    mobile_local_timeout: Option<std::time::Duration>,
) -> Cow<'a, solstone_core_generate::GenerateRequest> {
    if let Some(timeout) = mobile_local_timeout
        && matches!(lane, crate::LaneOutcome::BundledLocal)
    {
        let mut selected = request.clone();
        selected.timeout_s = Some(timeout.as_secs_f64());
        Cow::Owned(selected)
    } else {
        Cow::Borrowed(request)
    }
}

fn endpoint_result_response(
    result: crate::EndpointResult,
    request: &solstone_core_generate::GenerateRequest,
    journal: &std::path::Path,
    provider: &str,
    token_log_provider: &str,
    request_id: Option<String>,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<solstone_core_generate::GenerateResponse, String> {
    if cancellation.is_cancelled() {
        return Ok(solstone_core_generate::GenerateResponse::Cancelled);
    }
    match result {
        crate::EndpointResult::Generated(mut success) => {
            let usage = success
                .usage
                .as_ref()
                .map(serde_json::to_value)
                .transpose()
                .map_err(|error| error.to_string())?
                .unwrap_or_else(|| json!({}));
            let assessment = crate::validation::assess_provider_result_for(
                crate::ProviderResultView {
                    journal_path: journal,
                    context: &request.context,
                    model: &success.model,
                    text: &success.text,
                    finish_reason: &success.finish_reason,
                    usage: &usage,
                    json_output: request.json_output,
                    raw_response_snippet: None,
                    thinking_seen: false,
                },
                Some(token_log_provider),
            );
            if let Some(error) = assessment.token_log_error {
                eprintln!("generate token usage log failed: {error}");
            }
            if let Some(failure) = assessment.failure {
                Ok(solstone_core_generate::GenerateResponse::Refused(
                    crate::refusal_for(
                        &crate::LaneOutcome::ValidationFailure(failure),
                        provider,
                        request_id,
                    ),
                ))
            } else {
                let schema_validation = apply_schema_validation(
                    &request.context,
                    &mut success.text,
                    request.json_schema.as_ref(),
                );
                let response = endpoint_generated_response(request, success, schema_validation)?;
                Ok(solstone_core_generate::GenerateResponse::Generated(
                    Box::new(response),
                ))
            }
        }
        crate::EndpointResult::Failed(failure) => Ok(
            solstone_core_generate::GenerateResponse::Refused(crate::refusal_for(
                &crate::LaneOutcome::EndpointFailure(failure),
                provider,
                request_id,
            )),
        ),
    }
}

fn generated_response(
    request: &solstone_core_generate::GenerateRequest,
    success: solstone_core_local::GenerateSuccess,
    schema_validation: Option<Value>,
) -> Result<solstone_core_generate::GeneratedResponse, String> {
    let usage = success
        .usage
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or_else(|| json!({}));
    let input_budget = success
        .input_budget
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| error.to_string())?;
    let request_budget = serde_json::to_value(&success.request_budget)
        .map(Some)
        .map_err(|error| error.to_string())?;
    let inference = serde_json::to_value(&success.inference)
        .map(Some)
        .map_err(|error| error.to_string())?;
    let hints_applied = applied_hints(request, true, true);
    Ok(solstone_core_generate::GeneratedResponse {
        id: request.id.clone(),
        text: success.text,
        model: success.model,
        usage,
        finish_reason: success.finish_reason,
        thinking: None,
        schema_validation,
        input_budget,
        request_budget,
        inference,
        hints_applied,
    })
}

/// Which request hints the boundary actually applied.
///
/// 🔴 A hint is reported only by a lane that HONOURED it, and the lanes differ:
/// measured, `bundled` reads `exclusive_admission` and the attempt index,
/// `endpoint` reads `exclusive_admission` to size its admission slot, and the
/// four cloud lanes read neither — their only mention of it is a test fixture.
///
/// ⚠ Two wrong rules were tried before this one, and both passed a real test
/// suite. The original reported `exclusive_admission` from every lane, so the
/// cloud lanes claimed an effect they never had. The correction after that keyed
/// off the response carrying an inference block, which is how the Python
/// reference decided it — but that gates on the *shape of the result*, not on
/// what was honoured, and it silenced the endpoint lane, which genuinely does
/// acquire the slot. ⛔ Do not re-derive this from the reference; it
/// under-reported.
fn applied_hints(
    request: &solstone_core_generate::GenerateRequest,
    honours_attempt_index: bool,
    honours_exclusive_admission: bool,
) -> Vec<String> {
    let mut hints = Vec::new();
    if honours_attempt_index && request.attempt_index != 0 {
        hints.push("attempt_index".to_owned());
    }
    if honours_exclusive_admission && request.exclusive_admission {
        hints.push("exclusive_admission".to_owned());
    }
    hints
}

fn endpoint_generated_response(
    request: &solstone_core_generate::GenerateRequest,
    success: crate::EndpointGenerated,
    schema_validation: Option<Value>,
) -> Result<solstone_core_generate::GeneratedResponse, String> {
    let usage = success
        .usage
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or_else(|| json!({}));
    let input_budget = success
        .input_budget
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| error.to_string())?;
    let request_budget = success
        .request_budget
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| error.to_string())?;
    let hints_applied = applied_hints(request, false, true);
    Ok(solstone_core_generate::GeneratedResponse {
        id: request.id.clone(),
        text: success.text,
        model: success.model,
        usage,
        finish_reason: success.finish_reason,
        thinking: None,
        schema_validation,
        input_budget,
        request_budget,
        inference: None,
        hints_applied,
    })
}

fn anthropic_generated_response(
    request: &solstone_core_generate::GenerateRequest,
    success: crate::AnthropicGenerated,
    schema_validation: Option<Value>,
) -> Result<solstone_core_generate::GeneratedResponse, String> {
    let hints_applied = applied_hints(request, false, false);
    Ok(solstone_core_generate::GeneratedResponse {
        id: request.id.clone(),
        text: success.text,
        model: success.model,
        usage: success.usage,
        finish_reason: success.finish_reason,
        thinking: success.thinking,
        schema_validation,
        input_budget: None,
        request_budget: None,
        inference: None,
        hints_applied,
    })
}

fn openai_generated_response(
    request: &solstone_core_generate::GenerateRequest,
    success: crate::OpenAiGenerated,
    schema_validation: Option<Value>,
) -> Result<solstone_core_generate::GeneratedResponse, String> {
    let hints_applied = applied_hints(request, false, false);
    Ok(solstone_core_generate::GeneratedResponse {
        id: request.id.clone(),
        text: success.text,
        model: success.model,
        usage: success.usage,
        finish_reason: success.finish_reason,
        thinking: success.thinking,
        schema_validation,
        input_budget: None,
        request_budget: None,
        inference: None,
        hints_applied,
    })
}

fn google_generated_response(
    request: &solstone_core_generate::GenerateRequest,
    success: crate::GoogleGenerated,
    schema_validation: Option<Value>,
) -> Result<solstone_core_generate::GeneratedResponse, String> {
    let hints_applied = applied_hints(request, false, false);
    Ok(solstone_core_generate::GeneratedResponse {
        id: request.id.clone(),
        text: success.text,
        model: success.model,
        usage: success.usage,
        finish_reason: success.finish_reason,
        thinking: success.thinking,
        schema_validation,
        input_budget: None,
        request_budget: None,
        inference: None,
        hints_applied,
    })
}

fn apply_schema_validation(
    context: &str,
    text: &mut String,
    schema: Option<&Value>,
) -> Option<Value> {
    apply_schema_validation_with_sink(context, text, schema, &mut |line| eprintln!("{line}"))
}

fn apply_schema_validation_with_sink(
    context: &str,
    text: &mut String,
    schema: Option<&Value>,
    emit_line: &mut dyn FnMut(&str),
) -> Option<Value> {
    schema.map(|schema| {
        let result = crate::validate_schema_with_annotations(text, schema);
        *text = result.text;
        if !crate::validation::private_answer(context) {
            log_schema_validation_to(&result.validation, emit_line);
        }
        result.validation
    })
}

/// Schema validation is advisory, so a failure never changes the outcome and is
/// visible only in the response record — which reaches the caller and nothing
/// else.
///
/// ⚠ The reference emitted one operator-visible line per error and the port
/// dropped it. Nothing failed: the record still carried the block, so the
/// contract-level assertions passed and only the diagnostic disappeared. ⛔ On
/// stderr, never stdout — a line on stdout would corrupt the response stream,
/// which is what the test guarding this is named for.
fn log_schema_validation_to(validation: &Value, emit_line: &mut dyn FnMut(&str)) {
    let Some(errors) = validation.get("errors").and_then(Value::as_array) else {
        return;
    };
    for error in errors {
        let path = error.get("path").and_then(Value::as_str).unwrap_or("");
        let constraint = error
            .get("constraint")
            .and_then(Value::as_str)
            .unwrap_or("");
        let message = error.get("message").and_then(Value::as_str).unwrap_or("");
        emit_line(&format!(
            "schema_validation: {path}: {constraint}: {message}"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> solstone_core_generate::GenerateRequest {
        solstone_core_generate::GenerateRequest {
            id: Some("request".into()),
            context: "context".into(),
            contents: Vec::new(),
            system_instruction: None,
            temperature: 0.0,
            max_output_tokens: 1,
            timeout_s: None,
            json_output: false,
            json_schema: None,
            attempt_index: 0,
            exclusive_admission: false,
            overflow_text: None,
            transport_retries: None,
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn cloud_content_waits_for_the_line_but_a_cloud_connection_check_does_not() {
        let journal = std::env::temp_dir().join(format!(
            "solstone-dispatch-line-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&journal).unwrap();
        // An unconfigured cloud key: each call fails at once once it runs.
        let config = json!({"providers":{"active":{"provider":"google"}}});
        let config = config.as_object().unwrap().clone();
        let holder = solstone_core_local::admission::wait_for_model_call(
            &journal,
            solstone_core_journal_config::work_priority::WorkPriority::default(),
            &|| false,
        )
        .unwrap();
        let call = |request: solstone_core_generate::GenerateRequest| {
            let journal = journal.clone();
            let config = config.clone();
            std::thread::spawn(move || {
                respond_with_config(
                    &request,
                    &crate::EndpointRuntime::new(1),
                    &journal,
                    &config,
                    |_| None,
                    &solstone_core_generate::Cancellation::never(),
                )
                .unwrap()
            })
        };
        let mut thinking = request();
        thinking.contents = vec![solstone_core_generate::ContentPart::Text {
            text: "think".into(),
        }];
        // The owner's provider test, exactly as settings sends it.
        let mut probe = request();
        probe.context = "settings.cloud.validate_key".into();
        probe.contents = vec![solstone_core_generate::ContentPart::Text {
            text: crate::credential_binding::CANNED_TEXT.into(),
        }];
        probe.max_output_tokens = 512;
        probe.transport_retries = Some(0);
        assert!(connection_check(&probe));
        let probe = call(probe);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !probe.is_finished() {
            assert!(
                std::time::Instant::now() < deadline,
                "a connection check must not wait in the line"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let checked = probe.join().unwrap();
        let waiting = call(thinking);
        assert!(matches!(
            checked,
            solstone_core_generate::GenerateResponse::Refused(_)
        ));
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(
            !waiting.is_finished(),
            "a call waits while another holds the line"
        );
        drop(holder);
        assert!(matches!(
            waiting.join().unwrap(),
            solstone_core_generate::GenerateResponse::Refused(_)
        ));
        let _ = std::fs::remove_dir_all(journal);
    }

    #[test]
    fn actual_lane_selects_the_mobile_allowance_and_keeps_the_base_request() {
        let credential = "test-credential";
        let confidential = json!({
            "providers": {
                "active": {"provider":"local", "model":"selected"},
                "local": {
                    "endpoint_url":"https://processing.example/v1",
                    "served_model_id":"served",
                    "credential":credential
                }
            },
            "services": {"confidential": {
                "endpoint_url":"https://processing.example",
                "served_model_id":"served",
                "credential_fingerprint_sha256":solstone_core_brain::fingerprint_sha256(credential)
            }}
        });
        assert_eq!(
            solstone_core_brain::derive_active_brain_lane(confidential.as_object().unwrap())
                .lane
                .as_deref(),
            Some("spp")
        );
        let configurations = [
            (
                json!({"providers":{"active":{"provider":"local"}}}),
                "bundled",
            ),
            (
                json!({"providers":{"active":{"provider":"google"}}}),
                "cloud",
            ),
            (
                json!({"providers":{"active":{"provider":"local"},"local":{
                    "endpoint_url":"https://endpoint", "served_model_id":"served"
                }}}),
                "endpoint",
            ),
            (confidential, "confidential"),
            (json!({}), "none"),
        ];
        for base in [None, Some(480.5)] {
            let mut request = request();
            request.timeout_s = base;
            for allowance in [None, Some(std::time::Duration::from_secs(1200))] {
                for (config, expected_lane) in &configurations {
                    let (_, actual_lane) =
                        crate::lane::resolve_lane_with(config.as_object().unwrap(), |_| None);
                    let actual_kind = match &actual_lane {
                        crate::LaneOutcome::BundledLocal => "bundled",
                        crate::LaneOutcome::Google => "cloud",
                        crate::LaneOutcome::ByoEndpoint(_) => "endpoint",
                        crate::LaneOutcome::ConfidentialEndpoint(_) => "confidential",
                        crate::LaneOutcome::NoEngine => "none",
                        lane => panic!("unexpected lane: {lane:?}"),
                    };
                    assert_eq!(actual_kind, *expected_lane);
                    let selected = request_for_lane(&request, &actual_lane, allowance);
                    let mut expected = request.clone();
                    if *expected_lane == "bundled" && allowance.is_some() {
                        expected.timeout_s = Some(1200.0);
                    }
                    assert_eq!(selected.as_ref(), &expected);
                    assert_eq!(request.timeout_s, base);
                }
            }
        }
    }

    #[test]
    fn mobile_allowance_keeps_the_no_provider_refusal_unchanged() {
        let mut request = request();
        request.timeout_s = Some(480.5);
        let runtime = crate::EndpointRuntime::default();
        let context = GenerateCallContext {
            priority: solstone_core_journal_config::work_priority::WorkPriority::default(),
            cancellation: &solstone_core_generate::Cancellation::never(),
        };
        let dispatch = |allowance| {
            respond_config(
                &request,
                &runtime,
                Path::new("unused"),
                &serde_json::Map::new(),
                |_| panic!("no provider must not acquire local authority"),
                false,
                false,
                allowance,
                &context,
                Turn::Wait { may_forward: false },
            )
            .unwrap()
        };
        let without_allowance = dispatch(None);
        assert!(matches!(
            &without_allowance,
            solstone_core_generate::GenerateResponse::Refused(refusal)
                if refusal.reason == solstone_core_generate::RefusalReason::NoEngineConfigured
        ));
        assert_eq!(
            dispatch(Some(std::time::Duration::from_secs(1200))),
            without_allowance
        );
        assert_eq!(request.timeout_s, Some(480.5));
    }

    #[test]
    fn trusted_mobile_allowance_refuses_zero_and_unrepresentable_durations() {
        let request = request();
        let context = GenerateCallContext {
            priority: solstone_core_journal_config::work_priority::WorkPriority::default(),
            cancellation: &solstone_core_generate::Cancellation::never(),
        };
        for duration in [std::time::Duration::ZERO, std::time::Duration::MAX] {
            assert!(
                respond_with_mobile_local_timeout(
                    &request,
                    &crate::EndpointRuntime::default(),
                    Path::new("unused"),
                    |_| panic!("invalid allowance must be refused before local admission"),
                    &context,
                    Some(duration),
                )
                .is_err()
            );
        }
    }

    #[test]
    fn anthropic_generated_response_preserves_thinking_blocks() {
        let request = request();
        let response = anthropic_generated_response(
            &request,
            crate::AnthropicGenerated {
                text: "text".into(),
                model: "model".into(),
                usage: json!({"input_tokens": 1}),
                finish_reason: "stop".into(),
                thinking: Some(json!({"type": "thinking", "thinking": "work"})),
                raw_response_snippet: None,
            },
            None,
        )
        .unwrap();
        assert_eq!(
            response.thinking,
            Some(json!({"type": "thinking", "thinking": "work"}))
        );
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn direct_generate_cancellation_discards_provider_success() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Condvar, Mutex};
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let addr = listener.local_addr().expect("local addr");
        listener.set_nonblocking(true).unwrap();

        struct SyncBarrier {
            entered: Mutex<bool>,
            entered_cvar: Condvar,
            released: Mutex<bool>,
            released_cvar: Condvar,
        }
        let sync_barrier = Arc::new(SyncBarrier {
            entered: Mutex::new(false),
            entered_cvar: Condvar::new(),
            released: Mutex::new(false),
            released_cvar: Condvar::new(),
        });
        let sync_barrier_clone = Arc::clone(&sync_barrier);

        let server_thread = thread::spawn(move || {
            fn accept_request(listener: &TcpListener) -> std::net::TcpStream {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
                loop {
                    match listener.accept() {
                        Ok((stream, _)) => return stream,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            assert!(
                                std::time::Instant::now() < deadline,
                                "provider request did not arrive"
                            );
                            thread::sleep(std::time::Duration::from_millis(5));
                        }
                        Err(error) => panic!("provider accept failed: {error}"),
                    }
                }
            }
            fn read_request(stream: &mut std::net::TcpStream) {
                // Windows inherits nonblocking mode from the listener. The
                // fixture reads a whole request with bounded blocking I/O.
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(std::time::Duration::from_secs(10)))
                    .unwrap();
                let mut header = Vec::new();
                while !header.ends_with(b"\r\n\r\n") {
                    assert!(header.len() < 8192, "bounded fixture request headers");
                    let mut byte = [0];
                    stream.read_exact(&mut byte).unwrap();
                    header.push(byte[0]);
                }
                let header = std::str::from_utf8(&header).unwrap();
                assert!(header.starts_with("POST "));
                let length: usize = header
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse().unwrap())
                    })
                    .expect("fixture request content length");
                assert!(length < 16384, "bounded fixture request body");
                let mut body = vec![0; length];
                stream.read_exact(&mut body).unwrap();
                serde_json::from_slice::<serde_json::Value>(&body).unwrap();
            }
            // First run: provider blocks until released
            let mut stream = accept_request(&listener);
            read_request(&mut stream);
            {
                let mut entered = sync_barrier_clone.entered.lock().unwrap();
                *entered = true;
                sync_barrier_clone.entered_cvar.notify_all();
            }
            {
                let released = sync_barrier_clone.released.lock().unwrap();
                let (released, _) = sync_barrier_clone
                    .released_cvar
                    .wait_timeout_while(released, std::time::Duration::from_secs(10), |released| {
                        !*released
                    })
                    .unwrap();
                assert!(*released, "provider release did not arrive");
            }
            let body = json!({
                "choices": [{"message": {"content": "provider output"}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 5, "completion_tokens": 5, "total_tokens": 10},
            })
            .to_string();
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(body.as_bytes());
            let _ = stream.flush();
            drop(stream);

            // Second run: provider returns success directly
            let mut stream2 = accept_request(&listener);
            read_request(&mut stream2);
            let _ = stream2.write_all(header.as_bytes());
            let _ = stream2.write_all(body.as_bytes());
            let _ = stream2.flush();
            drop(stream2);
        });

        let temp_journal = std::env::temp_dir().join(format!(
            "solstone-generate-wire-dispatch-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&temp_journal);
        std::fs::create_dir_all(&temp_journal).unwrap();
        let journal_path = temp_journal.as_path();
        let config = json!({
            "providers": {
                "active": {"provider": "local"},
                "local": {
                    "endpoint_url": format!("http://{addr}"),
                    "served_model_id": "served",
                    "served_context_window": 4096
                }
            }
        })
        .as_object()
        .unwrap()
        .clone();
        std::fs::create_dir_all(temp_journal.join("config")).unwrap();
        std::fs::write(
            temp_journal.join("config/journal.json"),
            serde_json::to_vec(&config).unwrap(),
        )
        .unwrap();

        let request = solstone_core_generate::GenerateRequest {
            id: Some("req-1".into()),
            context: "test".into(),
            contents: vec![solstone_core_generate::ContentPart::Text {
                text: "hello".into(),
            }],
            system_instruction: None,
            temperature: 0.0,
            max_output_tokens: 16,
            timeout_s: Some(10.0),
            json_output: false,
            json_schema: None,
            attempt_index: 0,
            exclusive_admission: false,
            overflow_text: None,
            transport_retries: None,
        };

        let cancelled = Arc::new(AtomicBool::new(false));
        let cancelled_clone = Arc::clone(&cancelled);

        let req_clone = request.clone();
        let config_clone = config.clone();
        let runtime = crate::EndpointRuntime::default();
        let jpath = journal_path.to_path_buf();
        let client_thread = thread::spawn(move || {
            let check_fn = move || cancelled_clone.load(Ordering::SeqCst);
            let cancellation = solstone_core_generate::Cancellation::from_fn(&check_fn);
            respond_with_config(
                &req_clone,
                &runtime,
                &jpath,
                &config_clone,
                |_| None,
                &cancellation,
            )
        });

        // Wait until provider blocks
        {
            let entered = sync_barrier.entered.lock().unwrap();
            let (entered, _) = sync_barrier
                .entered_cvar
                .wait_timeout_while(entered, std::time::Duration::from_secs(10), |entered| {
                    !*entered
                })
                .unwrap();
            assert!(
                *entered,
                "provider did not receive the cancellation control request"
            );
        }

        // Test cancels
        cancelled.store(true, Ordering::SeqCst);

        // Test releases
        {
            let mut released = sync_barrier.released.lock().unwrap();
            *released = true;
            sync_barrier.released_cvar.notify_all();
        }

        let result = client_thread
            .join()
            .unwrap()
            .expect("respond_with_config ok");
        assert_eq!(result, solstone_core_generate::GenerateResponse::Cancelled);

        // The same fixture without cancel returns the provider success
        let runtime2 = crate::EndpointRuntime::default();
        let success_result = respond_with_config(
            &request,
            &runtime2,
            journal_path,
            &config,
            |_| None,
            &solstone_core_generate::Cancellation::never(),
        )
        .expect("respond_with_config ok");

        let solstone_core_generate::GenerateResponse::Generated(generated) = success_result else {
            panic!("expected Generated response, got {success_result:?}");
        };
        assert_eq!(generated.text, "provider output");

        server_thread.join().unwrap();
        let _ = std::fs::remove_dir_all(&temp_journal);
    }

    fn assert_output_language_clauses(text: &str, label: &str, existing: Option<&str>) {
        assert_eq!(
            text.matches("# output_language").count(),
            1,
            "expected single # output_language block, got: {text:?}"
        );
        assert!(text.contains(label), "missing {label} in {text:?}");
        assert!(
            text.contains(
                "Keep verbatim quotes, source excerpts, visible text transcriptions, and proper names in their original language and script."
            ),
            "missing verbatim-preservation clause in {text:?}"
        );
        assert!(
            text.contains(
                "Keep JSON keys, field names, enum values, and machine-parsed syntax in English."
            ),
            "missing English-syntax clause in {text:?}"
        );
        if let Some(prefix) = existing {
            assert!(
                text.starts_with(&format!("{prefix}\n\n# output_language\n")),
                "existing system instruction not preserved ahead of block: {text:?}"
            );
        } else {
            assert!(
                text.starts_with("# output_language\n"),
                "unexpected leading text: {text:?}"
            );
        }
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn byo_endpoint_loopback_http_carries_output_language_and_preserves_english_bytes() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::{Arc, Mutex};

        const ALL_TEN: &[&str] = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
        ];
        let assert_clauses = assert_output_language_clauses;

        // 1. Live loopback HTTP server for ByoEndpoint verifying real wire JSON for
        //    en-US (byte-identical to baseline without identity.language), th, and hi.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let captured_http: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let captured_http_srv = Arc::clone(&captured_http);
        let server = std::thread::spawn(move || {
            let mut posts_seen = 0usize;
            while posts_seen < 4 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
                let mut header_end = None;
                let mut content_len = 0usize;
                let mut is_post = false;
                loop {
                    let n = stream.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    raw.extend_from_slice(&buf[..n]);
                    if header_end.is_none()
                        && let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n")
                    {
                        header_end = Some(pos + 4);
                        let hdr = String::from_utf8_lossy(&raw[..pos]);
                        is_post = hdr.starts_with("POST ");
                        for line in hdr.lines() {
                            if let Some((k, v)) = line.split_once(':')
                                && k.trim().eq_ignore_ascii_case("content-length")
                            {
                                content_len = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                    if let Some(end) = header_end
                        && raw.len() >= end + content_len
                    {
                        if is_post {
                            let body =
                                String::from_utf8(raw[end..end + content_len].to_vec()).unwrap();
                            captured_http_srv.lock().unwrap().push(body);
                            posts_seen += 1;
                        }
                        break;
                    }
                }
                let resp_body = if is_post {
                    json!({
                        "id": "chatcmpl-1",
                        "model": "test-model",
                        "choices": [{"index": 0, "message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                    })
                } else {
                    json!({"object": "list", "data": [{"id": "test-model"}]})
                }
                .to_string();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    resp_body.len(),
                    resp_body
                );
                let _ = stream.write_all(resp.as_bytes());
            }
        });

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        let runtime = crate::EndpointRuntime::new(1);
        let cancel = solstone_core_generate::Cancellation::never();
        let call_ctx = GenerateCallContext {
            priority: solstone_core_journal_config::work_priority::WorkPriority::default(),
            cancellation: &cancel,
        };
        let make_prose_req = |system: Option<&str>| {
            let mut r = request();
            r.context = "morning_briefing".into();
            r.system_instruction = system.map(str::to_owned);
            r.contents = vec![solstone_core_generate::ContentPart::Text {
                text: "Mina said hello at 09:05.".into(),
            }];
            r
        };
        let byo_cfg = |lang: Option<&str>| {
            let mut obj = json!({
                "providers": {
                    "active": {"provider": "local", "model": "test-model"},
                    "local": {
                        "endpoint_url": format!("http://127.0.0.1:{port}/v1"),
                        "served_model_id": "test-model"
                    }
                }
            });
            if let Some(tag) = lang {
                obj["identity"] = json!({"language": tag});
            }
            obj.as_object().unwrap().clone()
        };

        for (lang, sys) in [
            (None, Some("base")),
            (Some("en-US"), Some("base")),
            (Some("th"), None),
            (Some("hi"), Some("base")),
        ] {
            let cfg = byo_cfg(lang);
            std::fs::write(
                journal.join("config/journal.json"),
                Value::Object(cfg.clone()).to_string(),
            )
            .unwrap();
            let res = respond_config_with_packaged(
                &make_prose_req(sys),
                &runtime,
                journal,
                &cfg,
                |_| None,
                false,
                true,
                None,
                &call_ctx,
                Turn::Wait { may_forward: false },
                ALL_TEN,
            )
            .expect("byo dispatch");
            assert!(
                matches!(res, solstone_core_generate::GenerateResponse::Generated(_)),
                "{lang:?}: {res:?}"
            );
        }
        server.join().unwrap();

        let http_bodies = captured_http.lock().unwrap();
        assert_eq!(http_bodies.len(), 4);
        assert_eq!(
            http_bodies[0], http_bodies[1],
            "en-US wire JSON must be byte-identical to absent language"
        );
        let th_json: Value = serde_json::from_str(&http_bodies[2]).unwrap();
        assert_eq!(th_json["messages"][0]["role"], "system");
        assert_clauses(
            th_json["messages"][0]["content"].as_str().unwrap(),
            "Thai (th)",
            None,
        );
        let th_user = th_json["messages"][1]["content"].as_str().unwrap();
        assert_eq!(th_user.matches("# output_language").count(), 1);
        assert!(th_user.contains("Thai (th)"));
        let hi_json: Value = serde_json::from_str(&http_bodies[3]).unwrap();
        assert_eq!(hi_json["messages"][0]["role"], "system");
        assert_clauses(
            hi_json["messages"][0]["content"].as_str().unwrap(),
            "Hindi (hi)",
            Some("base"),
        );
        let hi_user = hi_json["messages"][1]["content"].as_str().unwrap();
        assert_eq!(hi_user.matches("# output_language").count(), 1);
        assert!(hi_user.contains("Hindi (hi)"));
    }

    #[cfg(all(feature = "full-tests", any(unix, windows)))]
    #[test]
    fn confidential_selection_is_preserved_through_wait_and_handoff() {
        let _serial = crate::broker::TEST_SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        struct Capture;
        impl Drop for Capture {
            fn drop(&mut self) {
                *DISPATCH_CAPTURE.lock().unwrap() = None;
            }
        }
        *DISPATCH_CAPTURE.lock().unwrap() = Some(("selected-call", Vec::new()));
        let _guard = Capture;
        let take = || std::mem::take(&mut DISPATCH_CAPTURE.lock().unwrap().as_mut().unwrap().1);
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let file = journal.join("config/journal.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let selected = json!({
            "providers":{"active":{"provider":"local"},"local":{"endpoint_url":"https://models.example","served_model_id":"model","credential":"test"}},
            "services":{"confidential":{"endpoint_url":"https://models.example","served_model_id":"model","credential_fingerprint_sha256":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"}}
        });
        let switched = json!({"providers":{"active":{"provider":"openai"}}}).to_string();
        let mut call = request();
        call.id = Some("selected-call".into());
        call.contents = vec![solstone_core_generate::ContentPart::Text {
            text: "fixture".into(),
        }];
        let runtime = crate::EndpointRuntime::new(1);
        let context = GenerateCallContext {
            priority: Default::default(),
            cancellation: &solstone_core_generate::Cancellation::never(),
        };
        std::fs::write(&file, selected.to_string()).unwrap();
        let crate::LaneOutcome::ConfidentialEndpoint(endpoint) =
            crate::lane::resolve_lane_with(selected.as_object().unwrap(), |_| None).1
        else {
            panic!()
        };
        let route = ConfidentialRoute::for_endpoint(&endpoint);
        let held = || respond_in_held_turn(route, &call, &runtime, journal, &context);
        let direct = || respond_with_context(&call, &runtime, journal, |_| None, &context);
        held().unwrap();
        direct().unwrap();
        assert_eq!(
            take().iter().map(|entry| entry.0).collect::<Vec<_>>(),
            ["confidential", "confidential"]
        );
        std::fs::write(&file, &switched).unwrap();
        let result = held();
        let calls = take();
        assert!(calls.is_empty(), "unexpected dispatch to {}", calls[0].0);
        assert!(result.is_err());
        let mut different = selected.clone();
        different["providers"]["local"]["served_model_id"] = json!("other");
        std::fs::write(&file, different.to_string()).unwrap();
        assert!(held().is_err());
        assert!(take().is_empty());
        #[cfg(windows)]
        let _namespace = {
            std::fs::create_dir_all(journal.join("health")).unwrap();
            solstone_core_callosum::private_pipe::test_pipe_namespace(&crate::broker_socket_path(
                journal,
            ))
        };
        let _broker = crate::broker::ConfidentialBroker::start(journal).unwrap();
        let handoff = || {
            crate::broker::forward_to_supervisor(journal, &call, &context, route).expect("broker")
        };
        assert!(handoff().is_err());
        std::fs::write(&file, &switched).unwrap();
        assert!(handoff().is_err());
        assert!(take().is_empty());
        std::fs::write(&file, selected.to_string()).unwrap();
        handoff().unwrap();
        assert_eq!(take().len(), 1);
        for replacement in [Some(switched.as_str()), None, Some("{")] {
            std::fs::write(&file, selected.to_string()).unwrap();
            let checks = std::sync::atomic::AtomicUsize::new(0);
            let switch_at_admission = || {
                if checks.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 1 {
                    if let Some(data) = replacement {
                        std::fs::write(&file, data).unwrap()
                    } else {
                        std::fs::remove_file(&file).unwrap()
                    }
                }
                false
            };
            let waiting = GenerateCallContext {
                priority: context.priority,
                cancellation: &solstone_core_generate::Cancellation::from_fn(&switch_at_admission),
            };
            assert!(respond_with_context(&call, &runtime, journal, |_| None, &waiting).is_err());
            assert!(checks.load(std::sync::atomic::Ordering::Relaxed) > 1);
            assert!(held().is_err());
            assert!(take().is_empty());
        }
    }

    #[test]
    fn output_language_reaches_all_seven_lanes_and_single_injects_over_broker() {
        const ALL_TEN: &[&str] = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
        ];

        const CAPTURE_ID: &str = "output-language-capture";

        struct CaptureGuard;
        impl CaptureGuard {
            fn start() -> Self {
                *DISPATCH_CAPTURE
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    Some((CAPTURE_ID, Vec::new()));
                Self
            }
            fn take() -> Vec<(&'static str, solstone_core_generate::GenerateRequest)> {
                DISPATCH_CAPTURE
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .as_mut()
                    .map(|(_, entries)| std::mem::take(entries))
                    .unwrap_or_default()
            }
        }
        impl Drop for CaptureGuard {
            fn drop(&mut self) {
                *DISPATCH_CAPTURE
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            }
        }

        let _serial = crate::broker::TEST_SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _guard = CaptureGuard::start();
        let assert_clauses = assert_output_language_clauses;

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        let runtime = crate::EndpointRuntime::new(1);
        let cancel = solstone_core_generate::Cancellation::never();
        let call_ctx = GenerateCallContext {
            priority: solstone_core_journal_config::work_priority::WorkPriority::default(),
            cancellation: &cancel,
        };
        let make_prose_req = |system: Option<&str>| {
            let mut r = request();
            r.id = Some(CAPTURE_ID.into());
            r.context = "morning_briefing".into();
            r.system_instruction = system.map(str::to_owned);
            r.contents = vec![solstone_core_generate::ContentPart::Text {
                text: "Mina said hello at 09:05.".into(),
            }];
            r
        };

        // Drive all 7 lanes through respond_config_with_packaged (ByoEndpoint,
        // BundledLocal, ConfidentialEndpoint direct, Anthropic, OpenAi, Google,
        // and ChatGpt with both process_overrides=true and false) for synthetic
        // `th` & `hi` journals, then feed each exact dispatched request into its
        // real wire payload builder.
        let confidential_cfg = |lang: &str| {
            json!({
                "identity": {"language": lang},
                "providers": {"active": {"provider": "local"}, "local": {
                    "endpoint_url": "https://127.0.0.1:9",
                    "served_model_id": "model",
                    "credential": "test"
                }},
                "services": {"confidential": {
                    "endpoint_url": "https://127.0.0.1:9",
                    "served_model_id": "model",
                    "credential_fingerprint_sha256":
                        "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
                }}
            })
            .as_object()
            .unwrap()
            .clone()
        };

        for (tag, label, existing) in [
            ("th", "Thai (th)", None),
            ("hi", "Hindi (hi)", Some("Keep it brief.")),
        ] {
            let prose = make_prose_req(existing);
            let english_prose = make_prose_req(existing);
            let cases: Vec<(&'static str, serde_json::Map<String, Value>, bool)> = vec![
                ("byo", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "local", "model": "test-model"}, "local": {"endpoint_url": "http://127.0.0.1:9/v1", "served_model_id": "test-model"}}}).as_object().unwrap().clone(), false),
                ("bundled", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "local"}}}).as_object().unwrap().clone(), false),
                ("confidential", confidential_cfg(tag), false),
                ("anthropic", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "anthropic"}}}).as_object().unwrap().clone(), false),
                ("openai", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "openai"}}}).as_object().unwrap().clone(), false),
                ("google", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "google"}}}).as_object().unwrap().clone(), false),
                ("chatgpt_overrides", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "chatgpt"}}}).as_object().unwrap().clone(), true),
                ("chatgpt_config", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "chatgpt"}}}).as_object().unwrap().clone(), false),
            ];
            for (expected_lane, cfg, process_overrides) in cases {
                let _ = respond_config_with_packaged(
                    &prose,
                    &runtime,
                    journal,
                    &cfg,
                    |_| None,
                    process_overrides,
                    true,
                    None,
                    &call_ctx,
                    Turn::Wait { may_forward: false },
                    ALL_TEN,
                );
                let entries = CaptureGuard::take();
                assert_eq!(entries.len(), 1, "lane {expected_lane} ({tag})");
                assert_eq!(entries[0].0, expected_lane);
                let dispatched = &entries[0].1;
                match expected_lane {
                    "bundled" => {
                        let input = crate::bundled::bundled_input(dispatched, journal).unwrap();
                        assert_clauses(
                            input.system_instruction.as_deref().unwrap(),
                            label,
                            existing,
                        );
                        let en_input =
                            crate::bundled::bundled_input(&english_prose, journal).unwrap();
                        assert_eq!(en_input.system_instruction.as_deref(), existing);
                    }
                    "byo" | "confidential" => {
                        assert_clauses(
                            dispatched.system_instruction.as_deref().unwrap(),
                            label,
                            existing,
                        );
                    }
                    "anthropic" => {
                        let cands =
                            crate::thinking::anthropic_candidates(crate::thinking::Thinking::Off);
                        let body = crate::anthropic::request_body(
                            dispatched,
                            "claude-test",
                            crate::thinking::Thinking::Off,
                            &cands[0],
                        );
                        assert_clauses(body["system"].as_str().unwrap(), label, existing);
                        let en_body = crate::anthropic::request_body(
                            &english_prose,
                            "claude-test",
                            crate::thinking::Thinking::Off,
                            &cands[0],
                        );
                        let en_disp = crate::output_language::apply_for(
                            &english_prose,
                            json!({"identity":{"language":"en-US"}})
                                .as_object()
                                .unwrap(),
                            ALL_TEN,
                        );
                        assert_eq!(
                            en_body,
                            crate::anthropic::request_body(
                                en_disp.as_ref(),
                                "claude-test",
                                crate::thinking::Thinking::Off,
                                &cands[0]
                            )
                        );
                    }
                    "openai" => {
                        let body = crate::openai::request_body(
                            dispatched,
                            "gpt-test",
                            crate::thinking::Thinking::Off,
                            None,
                            crate::openai::RequestBodyMode::OpenAi,
                        );
                        assert_eq!(body["input"][0]["role"], "system");
                        assert_clauses(
                            body["input"][0]["content"][0]["text"].as_str().unwrap(),
                            label,
                            existing,
                        );
                        let en_body = crate::openai::request_body(
                            &english_prose,
                            "gpt-test",
                            crate::thinking::Thinking::Off,
                            None,
                            crate::openai::RequestBodyMode::OpenAi,
                        );
                        let en_disp = crate::output_language::apply_for(
                            &english_prose,
                            json!({"identity":{"language":"en-US"}})
                                .as_object()
                                .unwrap(),
                            ALL_TEN,
                        );
                        assert_eq!(
                            en_body,
                            crate::openai::request_body(
                                en_disp.as_ref(),
                                "gpt-test",
                                crate::thinking::Thinking::Off,
                                None,
                                crate::openai::RequestBodyMode::OpenAi
                            )
                        );
                    }
                    "chatgpt_overrides" | "chatgpt_config" => {
                        let body = crate::openai::request_body(
                            dispatched,
                            "gpt-test",
                            crate::thinking::Thinking::Off,
                            None,
                            crate::openai::RequestBodyMode::ChatGptPlan,
                        );
                        assert_clauses(body["instructions"].as_str().unwrap(), label, existing);
                        let en_body = crate::openai::request_body(
                            &english_prose,
                            "gpt-test",
                            crate::thinking::Thinking::Off,
                            None,
                            crate::openai::RequestBodyMode::ChatGptPlan,
                        );
                        let en_disp = crate::output_language::apply_for(
                            &english_prose,
                            json!({"identity":{"language":"en-US"}})
                                .as_object()
                                .unwrap(),
                            ALL_TEN,
                        );
                        assert_eq!(
                            en_body,
                            crate::openai::request_body(
                                en_disp.as_ref(),
                                "gpt-test",
                                crate::thinking::Thinking::Off,
                                None,
                                crate::openai::RequestBodyMode::ChatGptPlan
                            )
                        );
                    }
                    "google" => {
                        let body = crate::google::request_body(
                            dispatched,
                            "gemini-test",
                            crate::thinking::Thinking::Off,
                            crate::thinking::GoogleThinkingControl::Budget(0),
                        );
                        assert_clauses(
                            body["systemInstruction"]["parts"][0]["text"]
                                .as_str()
                                .unwrap(),
                            label,
                            existing,
                        );
                        let en_body = crate::google::request_body(
                            &english_prose,
                            "gemini-test",
                            crate::thinking::Thinking::Off,
                            crate::thinking::GoogleThinkingControl::Budget(0),
                        );
                        let en_disp = crate::output_language::apply_for(
                            &english_prose,
                            json!({"identity":{"language":"en-US"}})
                                .as_object()
                                .unwrap(),
                            ALL_TEN,
                        );
                        assert_eq!(
                            en_body,
                            crate::google::request_body(
                                en_disp.as_ref(),
                                "gemini-test",
                                crate::thinking::Thinking::Off,
                                crate::thinking::GoogleThinkingControl::Budget(0)
                            )
                        );
                    }
                    other => panic!("unexpected lane {other}"),
                }
            }
        }

        // 3. ConfidentialBroker forwarding injects `# output_language` EXACTLY ONCE
        //    (caller forwards unmodified request; supervisor applies it in respond_in_held_turn).
        #[cfg(any(unix, windows))]
        {
            let broker_journal = tempfile::tempdir().unwrap();
            std::fs::create_dir_all(broker_journal.path().join("config")).unwrap();
            let cfg = confidential_cfg("th");
            std::fs::write(
                broker_journal.path().join("config/journal.json"),
                Value::Object(cfg.clone()).to_string(),
            )
            .unwrap();
            #[cfg(windows)]
            let _namespace = {
                std::fs::create_dir_all(broker_journal.path().join("health")).unwrap();
                solstone_core_callosum::private_pipe::test_pipe_namespace(
                    &crate::broker_socket_path(broker_journal.path()),
                )
            };
            let _broker = crate::broker::ConfidentialBroker::start_with_packaged(
                broker_journal.path(),
                ALL_TEN,
            )
            .unwrap();
            // Simulate a separate caller process in this single-process test.
            let served_before_prose = crate::broker::served_for_test();
            crate::broker::set_serving_for_test(false);
            let _ = respond_config_with_packaged(
                &make_prose_req(Some("Supervisor test.")),
                &runtime,
                broker_journal.path(),
                &cfg,
                |_| None,
                false,
                true,
                None,
                &call_ctx,
                Turn::Wait { may_forward: true },
                ALL_TEN,
            );
            crate::broker::set_serving_for_test(true);
            assert_eq!(
                crate::broker::served_for_test(),
                served_before_prose + 1,
                "broker must actually serve the forwarded prose call"
            );
            let entries = CaptureGuard::take();
            assert_eq!(
                entries.len(),
                1,
                "expected exactly one confidential backend execution via broker"
            );
            assert_eq!(entries[0].0, "confidential");
            assert_clauses(
                entries[0].1.system_instruction.as_deref().unwrap(),
                "Thai (th)",
                Some("Supervisor test."),
            );
            let solstone_core_generate::ContentPart::Text { text: broker_user } =
                entries[0].1.contents.last().unwrap()
            else {
                panic!("expected trailing user text part over broker");
            };
            assert_eq!(
                broker_user.matches("# output_language").count(),
                1,
                "broker must single-inject user suffix: {broker_user:?}"
            );
            assert!(broker_user.contains("Thai (th)"));

            // Non-vacuous broker single-scaling proof: `observe.describe.frame` at 256
            // scales on `th` (1.5x) to 384, which is still <= 512, so a second pass
            // through `apply_for` would double-scale it to 576.
            let mut tight_frame = request();
            tight_frame.id = Some(CAPTURE_ID.into());
            tight_frame.context = "observe.describe.frame".into();
            tight_frame.max_output_tokens = 256;
            tight_frame.system_instruction = Some("Describe this screen.".into());
            tight_frame.contents = vec![solstone_core_generate::ContentPart::Text {
                text: "Analyze this screenshot frame.".into(),
            }];
            let served_before_tight = crate::broker::served_for_test();
            crate::broker::set_serving_for_test(false);
            let _ = respond_config_with_packaged(
                &tight_frame,
                &runtime,
                broker_journal.path(),
                &cfg,
                |_| None,
                false,
                true,
                None,
                &call_ctx,
                Turn::Wait { may_forward: true },
                ALL_TEN,
            );
            crate::broker::set_serving_for_test(true);
            assert_eq!(
                crate::broker::served_for_test(),
                served_before_tight + 1,
                "broker must actually serve the forwarded tight-budget call"
            );
            let broker_entries = CaptureGuard::take();
            assert_eq!(broker_entries.len(), 1);
            assert_eq!(broker_entries[0].0, "confidential");
            assert_eq!(
                broker_entries[0].1.max_output_tokens, 384,
                "broker must scale 256 on th once (384), never twice (576)"
            );
            let conf_ep = solstone_core_local::ByoEndpoint {
                base_url: "https://127.0.0.1:9".into(),
                served_model_id: "model".into(),
                credential: Some("test".into()),
                is_confidential: true,
                is_bundled: false,
            };
            let prepared = crate::endpoint::prepare_endpoint_request(
                &broker_entries[0].1,
                &conf_ep,
                u32::try_from(broker_entries[0].1.max_output_tokens).unwrap(),
                solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
            )
            .expect("broker-forwarded confidential request fits 32,768 window");
            assert_eq!(prepared.body["max_tokens"], json!(384));
        }
    }

    #[test]
    fn non_latin_max_output_tokens_headroom_reaches_all_seven_lanes_and_holds_back_burmese() {
        const ALL_TEN: &[&str] = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
        ];
        const CAPTURE_ID: &str = "output-budget-capture";

        struct CaptureGuard;
        impl CaptureGuard {
            fn start() -> Self {
                *DISPATCH_CAPTURE
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    Some((CAPTURE_ID, Vec::new()));
                Self
            }
            fn take() -> Vec<(&'static str, solstone_core_generate::GenerateRequest)> {
                DISPATCH_CAPTURE
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .as_mut()
                    .map(|(_, entries)| std::mem::take(entries))
                    .unwrap_or_default()
            }
        }
        impl Drop for CaptureGuard {
            fn drop(&mut self) {
                *DISPATCH_CAPTURE
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            }
        }

        let _serial = crate::broker::TEST_SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _guard = CaptureGuard::start();

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        let runtime = crate::EndpointRuntime::new(1);
        let cancel = solstone_core_generate::Cancellation::never();
        let call_ctx = GenerateCallContext {
            priority: solstone_core_journal_config::work_priority::WorkPriority::default(),
            cancellation: &cancel,
        };

        let mut frame_req = request();
        frame_req.id = Some(CAPTURE_ID.into());
        frame_req.context = "observe.describe.frame".into();
        frame_req.max_output_tokens = 256;
        frame_req.system_instruction = Some("Describe this screen.".into());
        frame_req.contents = vec![solstone_core_generate::ContentPart::Text {
            text: "Analyze this screenshot frame.".into(),
        }];

        let confidential_cfg = |lang: &str| {
            json!({
                "identity": {"language": lang},
                "providers": {"active": {"provider": "local"}, "local": {
                    "endpoint_url": "https://127.0.0.1:9",
                    "served_model_id": "model",
                    "credential": "test"
                }},
                "services": {"confidential": {
                    "endpoint_url": "https://127.0.0.1:9",
                    "served_model_id": "model",
                    "credential_fingerprint_sha256":
                        "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
                }}
            })
            .as_object()
            .unwrap()
            .clone()
        };

        for (tag, expected_budget) in [
            ("en-US", 256_u64),
            ("zh-Hans", 256),
            ("my", 256),
            ("th", 384),
            ("hi", 640),
            ("te", 896),
        ] {
            let cases: Vec<(&'static str, serde_json::Map<String, Value>, bool)> = vec![
                ("byo", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "local", "model": "test-model"}, "local": {"endpoint_url": "http://127.0.0.1:9/v1", "served_model_id": "test-model"}}}).as_object().unwrap().clone(), false),
                ("bundled", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "local"}}}).as_object().unwrap().clone(), false),
                ("confidential", confidential_cfg(tag), false),
                ("anthropic", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "anthropic"}}}).as_object().unwrap().clone(), false),
                ("openai", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "openai"}}}).as_object().unwrap().clone(), false),
                ("google", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "google"}}}).as_object().unwrap().clone(), false),
                ("chatgpt_overrides", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "chatgpt"}}}).as_object().unwrap().clone(), true),
                ("chatgpt_config", json!({"identity": {"language": tag}, "providers": {"active": {"provider": "chatgpt"}}}).as_object().unwrap().clone(), false),
            ];
            for (expected_lane, cfg, process_overrides) in cases {
                let _ = respond_config_with_packaged(
                    &frame_req,
                    &runtime,
                    journal,
                    &cfg,
                    |_| None,
                    process_overrides,
                    true,
                    None,
                    &call_ctx,
                    Turn::Wait { may_forward: false },
                    ALL_TEN,
                );
                let entries = CaptureGuard::take();
                assert_eq!(entries.len(), 1, "lane={expected_lane} tag={tag}");
                assert_eq!(entries[0].0, expected_lane);
                let dispatched = &entries[0].1;
                assert_eq!(
                    dispatched.max_output_tokens, expected_budget,
                    "lane={expected_lane} tag={tag}"
                );
                match expected_lane {
                    "bundled" => {
                        let input = crate::bundled::bundled_input(dispatched, journal).unwrap();
                        assert_eq!(
                            u64::from(input.max_output_tokens),
                            expected_budget,
                            "bundled/{tag}"
                        );
                    }
                    "byo" | "confidential" => {
                        let ep = solstone_core_local::ByoEndpoint {
                            base_url: "http://127.0.0.1:9/v1".into(),
                            served_model_id: "test-model".into(),
                            credential: None,
                            is_confidential: expected_lane == "confidential",
                            is_bundled: false,
                        };
                        let prepared = crate::endpoint::prepare_endpoint_request(
                            dispatched,
                            &ep,
                            u32::try_from(dispatched.max_output_tokens).unwrap(),
                            solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
                        )
                        .expect("endpoint request fits 32,768 window");
                        assert_eq!(
                            prepared.body["max_tokens"],
                            json!(expected_budget),
                            "{expected_lane}/{tag}"
                        );
                    }
                    "anthropic" => {
                        let cands =
                            crate::thinking::anthropic_candidates(crate::thinking::Thinking::Off);
                        let body = crate::anthropic::request_body(
                            dispatched,
                            "claude-test",
                            crate::thinking::Thinking::Off,
                            &cands[0],
                        );
                        assert_eq!(
                            body["max_tokens"],
                            json!(crate::thinking::shared_ceiling(
                                expected_budget,
                                crate::thinking::Thinking::Off
                            )),
                            "anthropic/{tag}"
                        );
                    }
                    "openai" => {
                        let body = crate::openai::request_body(
                            dispatched,
                            "gpt-test",
                            crate::thinking::Thinking::Off,
                            None,
                            crate::openai::RequestBodyMode::OpenAi,
                        );
                        assert_eq!(
                            body["max_output_tokens"],
                            json!(crate::thinking::shared_ceiling(
                                expected_budget,
                                crate::thinking::Thinking::Off
                            )),
                            "openai/{tag}"
                        );
                    }
                    "google" => {
                        let body = crate::google::request_body(
                            dispatched,
                            "gemini-test",
                            crate::thinking::Thinking::Off,
                            crate::thinking::GoogleThinkingControl::Budget(0),
                        );
                        assert_eq!(
                            body["generationConfig"]["maxOutputTokens"],
                            json!(crate::thinking::google_ceiling(
                                expected_budget,
                                crate::thinking::Thinking::Off
                            )),
                            "google/{tag}"
                        );
                    }
                    "chatgpt_overrides" | "chatgpt_config" => {
                        // ChatGPT Responses API rejects wire `max_output_tokens`; scaled
                        // `dispatched.max_output_tokens` raises StreamAccumulator's bound.
                        let body = crate::openai::request_body(
                            dispatched,
                            "gpt-test",
                            crate::thinking::Thinking::Off,
                            None,
                            crate::openai::RequestBodyMode::ChatGptPlan,
                        );
                        assert!(
                            body.get("max_output_tokens").is_none(),
                            "{expected_lane}/{tag}"
                        );
                    }
                    other => panic!("unexpected lane {other}"),
                }
            }
        }
    }

    #[test]
    fn scaled_non_latin_ceilings_admit_within_32768_minimum_model_window() {
        let window = solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS;
        assert_eq!(window, 32_768);
        for scaled in [896_u32, 1_024, 1_792, 2_048] {
            let input_budget = solstone_core_local::generate::compute_input_budget(scaled, window);
            assert!(
                input_budget >= 30_000,
                "scaled={scaled} left unexpected small input budget {input_budget}"
            );
        }

        let server = solstone_core_local::connect::ConnectedServer {
            model_id: crate::LOCAL_MODEL_ID.into(),
            served_model_id: crate::LOCAL_MODEL_ID.into(),
            port: 1234,
            base_url: "http://127.0.0.1:1234".into(),
            parallel_slots: 1,
            capacity_source: "test".into(),
            profile: "floor".into(),
        };
        let ctx_win = solstone_core_local::generate::ContextWindow { window, slots: 1 };
        let frame_schema = json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["visual_description", "primary", "secondary", "overlap"],
            "properties": {
                "visual_description": {"type": "string"},
                "primary": {"type": "string", "enum": ["code", "messaging"]},
                "secondary": {"type": "string", "enum": ["code", "messaging", "none"]},
                "overlap": {"type": "boolean"}
            }
        });
        let pulse_schema = json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["title", "one_sentence", "full_details", "needs_you"],
            "properties": {
                "title": {"type": "string"},
                "one_sentence": {"type": "string"},
                "full_details": {"type": "string"},
                "needs_you": {"type": "array", "items": {"type": "string"}}
            }
        });

        // 1. Vision + JSON schema bundled admission (`observe.describe.frame` at te=896 and my=1024).
        let journal = tempfile::tempdir().unwrap();
        for scaled in [896_u64, 1_024] {
            let req = solstone_core_generate::GenerateRequest {
                id: Some("frame:1:attempt:0".into()),
                context: "observe.describe.frame".into(),
                contents: vec![
                    solstone_core_generate::ContentPart::Text {
                        text: "Analyze this screenshot frame.".into(),
                    },
                    solstone_core_generate::ContentPart::Image {
                        mime_type: "image/png".into(),
                        data: "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4AWP4z8AAAAMBAQDbfS68AAAAAElFTkSuQmCC".into(),
                    },
                ],
                system_instruction: Some("Identify primary and secondary categories.".into()),
                temperature: 0.0,
                max_output_tokens: scaled,
                timeout_s: None,
                json_output: true,
                json_schema: Some(frame_schema.clone()),
                attempt_index: 0,
                exclusive_admission: false,
                overflow_text: None,
                transport_retries: None,
            };
            let input = crate::bundled::bundled_input(&req, journal.path()).unwrap();
            let prepared = solstone_core_local::generate::prepare_bundled_request(
                &input,
                &server,
                ctx_win,
                solstone_core_tokens::count,
            )
            .expect("scaled vision request fits 32,768 window");
            assert_eq!(
                u64::from(prepared.request_budget.clamped_max_tokens),
                scaled
            );
            assert_eq!(prepared.body["max_tokens"], json!(scaled));
            assert_eq!(
                prepared.body["response_format"]["json_schema"]["strict"],
                json!(true)
            );

            // Also verify endpoint / SGLang path at 32,768 floor.
            let ep = solstone_core_local::ByoEndpoint {
                base_url: "https://127.0.0.1:9".into(),
                served_model_id: crate::LOCAL_MODEL_ID.into(),
                credential: None,
                is_confidential: true,
                is_bundled: false,
            };
            let ep_prepared = crate::endpoint::prepare_endpoint_request(
                &req,
                &ep,
                u32::try_from(scaled).unwrap(),
                window,
            )
            .expect("scaled endpoint vision request fits 32,768 window");
            assert_eq!(
                u64::from(ep_prepared.request_budget.unwrap().clamped_max_tokens),
                scaled
            );
            assert_eq!(ep_prepared.body["max_tokens"], json!(scaled));
        }

        // 2. Exact-text bundled & endpoint admission (`pulse` at te=1792 and my=2048).
        for scaled in [1_792_u64, 2_048] {
            let req = solstone_core_generate::GenerateRequest {
                id: None,
                context: "pulse".into(),
                contents: vec![solstone_core_generate::ContentPart::Text {
                    text: "Recent completed activity entries for today.".into(),
                }],
                system_instruction: Some("Write the owner's current Pulse JSON.".into()),
                temperature: 0.3,
                max_output_tokens: scaled,
                timeout_s: None,
                json_output: true,
                json_schema: Some(pulse_schema.clone()),
                attempt_index: 0,
                exclusive_admission: false,
                overflow_text: None,
                transport_retries: None,
            };
            let input = crate::bundled::bundled_input(&req, journal.path()).unwrap();
            let exact = solstone_core_local::generate::prepare_exact_text_request(
                &input,
                &server,
                ctx_win,
                |body| Ok(solstone_core_tokens::count(&body.to_string())),
            )
            .expect("scaled pulse exact text request fits 32,768 window");
            assert_eq!(u64::from(exact.request_budget.clamped_max_tokens), scaled);
            assert_eq!(exact.body["max_tokens"], json!(scaled));

            let ep = solstone_core_local::ByoEndpoint {
                base_url: "https://127.0.0.1:9".into(),
                served_model_id: crate::LOCAL_MODEL_ID.into(),
                credential: None,
                is_confidential: true,
                is_bundled: false,
            };
            let ep_prepared = crate::endpoint::prepare_endpoint_request(
                &req,
                &ep,
                u32::try_from(scaled).unwrap(),
                window,
            )
            .expect("scaled endpoint pulse request fits 32,768 window");
            assert_eq!(
                u64::from(ep_prepared.request_budget.unwrap().clamped_max_tokens),
                scaled
            );
            assert_eq!(ep_prepared.body["max_tokens"], json!(scaled));
        }

        // 3. Structured non-Latin JSON schema validation passes cleanly on Telugu payloads.
        let mut te_frame = json!({
            "visual_description": "ఎడమవైపు కోడ్ ఎడిటర్ మరియు కుడివైపు మెసేజింగ్ యాప్ కనిపిస్తున్నాయి.",
            "primary": "code",
            "secondary": "messaging",
            "overlap": false
        })
        .to_string();
        let frame_val =
            apply_schema_validation("observe.describe.frame", &mut te_frame, Some(&frame_schema))
                .expect("frame schema validation result");
        assert_eq!(frame_val["valid"], json!(true));

        let mut te_pulse = json!({
            "title": "రిలీజ్ తనిఖీలు",
            "one_sentence": "ఈ ఉదయం మీరు బిల్డ్ తనిఖీలను పూర్తి చేశారు.",
            "full_details": "09:00 నుండి 10:30 మధ్య మీరు యూనికోడ్ పరీక్షలను పరిశీలించారు.",
            "needs_you": ["గురువారం సమయాన్ని నిర్ధారించండి."]
        })
        .to_string();
        let pulse_val = apply_schema_validation("pulse", &mut te_pulse, Some(&pulse_schema))
            .expect("pulse schema validation result");
        assert_eq!(pulse_val["valid"], json!(true));
    }

    #[test]
    fn private_glow_words_suppresses_schema_validation_stderr_logging() {
        let schema = json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["words"],
            "properties": {
                "words": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "required": ["word", "kind"],
                        "properties": {
                            "word": {"type": "string"},
                            "kind": {"type": "string", "enum": ["moment"]}
                        }
                    }
                }
            }
        });
        let bad_payload =
            r#"{"words":[{"word":"cedar-porch-sentinel","kind":"invalid-kind-sentinel"}]}"#;

        for context in [
            crate::PRIVATE_GLOW_WORDS_CONTEXT,
            crate::FACET_DESCRIPTION_CONTEXT,
        ] {
            let mut private_text = bad_payload.to_owned();
            let mut private_lines = Vec::new();
            let private_validation = apply_schema_validation_with_sink(
                context,
                &mut private_text,
                Some(&schema),
                &mut |line| private_lines.push(line.to_owned()),
            )
            .expect("validation result returned");
            assert_eq!(private_validation["valid"], json!(false));
            assert!(
                private_lines.is_empty(),
                "private {context} must emit zero schema_validation log lines, got: {private_lines:?}"
            );
        }
        let mut normal_text = bad_payload.to_owned();
        let mut normal_lines = Vec::new();
        let normal_validation = apply_schema_validation_with_sink(
            "sense",
            &mut normal_text,
            Some(&schema),
            &mut |line| normal_lines.push(line.to_owned()),
        )
        .expect("validation result returned");
        assert_eq!(normal_validation["valid"], json!(false));
        assert!(
            !normal_lines.is_empty(),
            "normal context must still emit schema_validation lines"
        );
    }
}
