// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Anthropic Messages API generation.

use std::time::Duration;

use serde_json::{Map, Value, json};
use solstone_core_generate::{ContentPart, GenerateRequest};
use solstone_core_local::HttpResponse;

use crate::endpoint::EndpointTransportError;
use crate::schema_prep::prepare_provider_schema;
use crate::thinking::{
    AnthropicThinking, Thinking, anthropic_candidates, anthropic_refused_thinking, apply_anthropic,
    byo_thinking, shared_ceiling,
};
use crate::transport::{capture_provider_detail, request_timeout};
use crate::validation::CloudGenerated;

const ANTHROPIC_API_KEY_ENV: &str = "ANTHROPIC_API_KEY";
const ANTHROPIC_BASE_URL: &str = "https://api.anthropic.com";
const ANTHROPIC_MESSAGES_PATH: &str = "/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";
const CONTEXT_WINDOW_PATTERNS: &[&str] = &[
    "prompt is too long",
    "maximum context length",
    "context window",
    "context length",
];
const SPENDING_LIMIT_PATTERNS: &[&str] = &[
    "you have reached your specified api usage limits",
    "you have reached your specified workspace api usage limits",
    "your credit balance is too low to access the anthropic api",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnthropicFailure {
    pub reason_code: Option<String>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnthropicResult {
    Generated(CloudGenerated),
    Failed(AnthropicFailure),
}

pub trait AnthropicTransport {
    fn post_json(
        &mut self,
        base_url: &str,
        path: &str,
        body: &Value,
        api_key: &str,
        anthropic_version: &str,
        timeout: Duration,
    ) -> Result<HttpResponse, EndpointTransportError>;
}

#[derive(Default)]
pub struct UreqAnthropicTransport;

impl AnthropicTransport for UreqAnthropicTransport {
    fn post_json(
        &mut self,
        base_url: &str,
        path: &str,
        body: &Value,
        api_key: &str,
        anthropic_version: &str,
        timeout: Duration,
    ) -> Result<HttpResponse, EndpointTransportError> {
        crate::transport::post_json(
            base_url,
            path,
            body,
            &[
                ("x-api-key", api_key),
                ("anthropic-version", anthropic_version),
            ],
            timeout,
        )
    }
}

pub fn anthropic_generate(
    request: &GenerateRequest,
    config: &Map<String, Value>,
) -> AnthropicResult {
    let mut transport = UreqAnthropicTransport;
    anthropic_generate_with(request, config, &mut transport)
}

pub(crate) fn anthropic_generate_admitted(
    request: &GenerateRequest,
    config: &Map<String, Value>,
    process_overrides: bool,
    gate: &crate::credential_binding::ContentGate<'_>,
) -> Result<AnthropicResult, String> {
    let mut unpublished = None;
    let result = if process_overrides {
        anthropic_generate_with_lookup(
            request,
            config,
            &mut UreqAnthropicTransport,
            crate::overrides::non_blank_process_env,
            Some(gate),
            &mut unpublished,
        )
    } else {
        anthropic_generate_with_lookup(
            request,
            config,
            &mut UreqAnthropicTransport,
            |_| None,
            Some(gate),
            &mut unpublished,
        )
    };
    match unpublished {
        Some(error) => Err(error),
        None => Ok(result),
    }
}

fn anthropic_generate_with<T: AnthropicTransport>(
    request: &GenerateRequest,
    config: &Map<String, Value>,
    transport: &mut T,
) -> AnthropicResult {
    let mut unpublished = None;
    let result = anthropic_generate_with_lookup(
        request,
        config,
        transport,
        crate::overrides::non_blank_process_env,
        None,
        &mut unpublished,
    );
    debug_assert!(unpublished.is_none(), "an ungated call does not retain");
    result
}

fn anthropic_generate_with_lookup<T: AnthropicTransport>(
    request: &GenerateRequest,
    config: &Map<String, Value>,
    transport: &mut T,
    env: impl Fn(&str) -> Option<String>,
    gate: Option<&crate::credential_binding::ContentGate<'_>>,
    unpublished: &mut Option<String>,
) -> AnthropicResult {
    let env = &env;
    let Some(api_key) =
        crate::overrides::configured_api_key_with(config, ANTHROPIC_API_KEY_ENV, env)
    else {
        return failure("provider_key_missing");
    };
    let witness =
        gate.and_then(|gate| crate::credential_binding::capture_root_witness(gate.journal));
    if let Some(gate) = gate
        && gate.admit_content
        && !crate::credential_binding::canned_probe(request)
    {
        let binding = match crate::credential_binding::admission_binding(
            gate,
            witness.as_ref(),
            config,
            solstone_core_brain::CredentialHoldTarget::Managed {
                provider: "anthropic",
                credential: &api_key,
            },
        ) {
            Ok(binding) => binding,
            Err(error) => {
                log::warn!("credential admission refused: {error}");
                return failure(if gate.cancellation.is_cancelled() {
                    "request_cancelled"
                } else {
                    "provider_unavailable"
                });
            }
        };
        if crate::credential_binding::managed_admission(
            Some(&api_key),
            request,
            gate.admit_content,
            binding,
        ) == crate::credential_binding::ManagedAdmission::Rejected
        {
            return failure("provider_key_invalid");
        }
    }
    let Some(model) = crate::overrides::configured_model_with(config, env) else {
        return failure("model_missing");
    };
    let base_url = crate::overrides::configured_base_url_with(config, ANTHROPIC_BASE_URL, env);
    let thinking = byo_thinking(config);
    let candidates = anthropic_candidates(thinking);
    let mut step = 0;
    let response = loop {
        let body = request_body(request, &model, thinking, &candidates[step]);
        let response = match transport.post_json(
            &base_url,
            ANTHROPIC_MESSAGES_PATH,
            &body,
            &api_key,
            ANTHROPIC_VERSION,
            request_timeout(request.timeout_s, crate::thinking::cloud_room(thinking)),
        ) {
            Ok(response) => response,
            Err(EndpointTransportError::Connection) => return failure("network_unreachable"),
            Err(EndpointTransportError::Capacity) => return failure("provider_unavailable"),
            Err(EndpointTransportError::ClosedBeforeResponse) => {
                return failure("provider_response_invalid");
            }
            Err(EndpointTransportError::StatusExpired | EndpointTransportError::Other) => {
                return failure("provider_response_invalid");
            }
        };
        // A model that does not take this thinking setting says so; step to the
        // next form rather than failing the talent.
        if step + 1 < candidates.len()
            && anthropic_refused_thinking(response.status, &response.body)
        {
            step += 1;
            continue;
        }
        break response;
    };
    if !(200..300).contains(&response.status) {
        if let Some(gate) = gate {
            crate::credential_binding::note_unpublished_retain(
                crate::credential_binding::retain_managed_rejection(
                    gate,
                    witness.as_ref(),
                    request,
                    "anthropic",
                    ANTHROPIC_API_KEY_ENV,
                    &api_key,
                    response.status,
                    &response.body,
                ),
                unpublished,
            );
        }
        let reason_code = classify_http_failure(response.status, &response.body);
        let detail = capture_provider_detail(&response.body, &api_key);
        return AnthropicResult::Failed(AnthropicFailure {
            reason_code: Some(reason_code.to_owned()),
            detail,
        });
    }
    parse_response(&response.body, &api_key)
}

/// Build the smallest request every Messages API model accepts: model,
/// `max_tokens`, messages and an optional system prompt, plus the thinking
/// configuration being tried. Sampling controls are never sent: a `temperature`
/// is a hard 400 on current models. `max_tokens` carries the thinking room on top
/// of the talent's own visible budget, because thinking shares it.
///
/// A JSON schema goes in `output_config.format`, reduced to what structured output
/// accepts, beside whatever effort the thinking step set. Every step of the thinking
/// ladder carries it, so a model that refuses effort still gets the schema.
pub(crate) fn request_body(
    request: &GenerateRequest,
    model: &str,
    thinking: Thinking,
    candidate: &AnthropicThinking,
) -> Value {
    let content = crate::request::model_content_parts(request)
        .iter()
        .map(|part| match part {
            ContentPart::Text { text } => json!({"type": "text", "text": text}),
            ContentPart::Image { mime_type, data } => {
                json!({"type": "image", "source": {"type": "base64", "media_type": mime_type, "data": data}})
            }
        })
        .collect::<Vec<_>>();
    let mut body = json!({
        "model": model,
        "max_tokens": shared_ceiling(request.max_output_tokens, thinking),
        "messages": [{"role": "user", "content": content}],
    });
    apply_anthropic(&mut body, candidate);
    if let Some(schema) = prepare_provider_schema(request.json_schema.as_ref(), "anthropic") {
        body["output_config"]["format"] = json!({"type": "json_schema", "schema": schema});
    }
    if let Some(system) = &request.system_instruction {
        body["system"] = Value::String(system.clone());
    }
    body
}

fn parse_response(body: &str, secret: &str) -> AnthropicResult {
    let raw_snippet = capture_provider_detail(body, secret);
    let Ok(body) = serde_json::from_str::<Value>(body) else {
        return failure("provider_response_invalid");
    };
    let Some(content) = body.get("content").and_then(Value::as_array) else {
        return failure("provider_response_invalid");
    };
    let Some(model) = body.get("model").and_then(Value::as_str) else {
        return failure("provider_response_invalid");
    };
    let Some(stop_reason) = body.get("stop_reason").and_then(Value::as_str) else {
        return failure("provider_response_invalid");
    };
    let Some(provider_usage) = body.get("usage").and_then(Value::as_object) else {
        return failure("provider_response_invalid");
    };
    let Some(_) = provider_usage.get("input_tokens").and_then(Value::as_u64) else {
        return failure("provider_response_invalid");
    };
    let Some(_) = provider_usage.get("output_tokens").and_then(Value::as_u64) else {
        return failure("provider_response_invalid");
    };

    let mut text = String::new();
    let mut thinking = None;
    for block in content {
        match block.get("type").and_then(Value::as_str) {
            Some("text") => {
                let Some(value) = block.get("text").and_then(Value::as_str) else {
                    return failure("provider_response_invalid");
                };
                text.push_str(value);
            }
            Some("thinking") if thinking.is_none() => thinking = Some(block.clone()),
            _ => {}
        }
    }
    let usage = usage_from_provider(provider_usage);
    AnthropicResult::Generated(CloudGenerated {
        text,
        model: model.to_owned(),
        usage,
        finish_reason: match stop_reason {
            "end_turn" | "stop_sequence" => "stop".to_owned(),
            "max_tokens" => "max_tokens".to_owned(),
            other => other.to_owned(),
        },
        thinking,
        raw_response_snippet: raw_snippet,
    })
}

fn usage_from_provider(provider_usage: &Map<String, Value>) -> Value {
    let mut usage = Map::new();
    for (source, target) in [
        ("input_tokens", "input_tokens"),
        ("output_tokens", "output_tokens"),
        ("cache_creation_input_tokens", "cache_creation_tokens"),
        ("cache_read_input_tokens", "cached_input_tokens"),
    ] {
        if let Some(tokens) = provider_usage.get(source).and_then(Value::as_u64) {
            usage.insert(target.into(), Value::from(tokens));
        }
    }
    if let Some(tokens) = provider_usage
        .get("output_tokens_details")
        .and_then(Value::as_object)
        .and_then(|details| details.get("thinking_tokens"))
        .and_then(Value::as_u64)
        .filter(|tokens| *tokens != 0)
    {
        usage.insert("reasoning_tokens".into(), Value::from(tokens));
    }
    Value::Object(usage)
}

fn classify_http_failure(status: u16, body: &str) -> &'static str {
    match status {
        401 => "provider_key_invalid",
        404 => "model_not_found",
        429 => "provider_quota_exceeded",
        // Anthropic documents a 402 for billing. A spending limit the account
        // holder set, and credit that ran out, arrive as a 400 instead.
        402 => "provider_quota_exceeded",
        400 if is_context_window_error(body) => "context_window_exceeded",
        400 if is_spending_limit_error(body) => "provider_quota_exceeded",
        400 => "provider_request_rejected",
        500..=599 => "provider_unavailable",
        _ => "provider_response_invalid",
    }
}

// This is intentionally a best-effort wording heuristic, matching the BYO endpoint arm's
// context-window handling. The provider's exact messages are not a stable wire contract.
fn is_context_window_error(body: &str) -> bool {
    invalid_request_mentions(body, CONTEXT_WINDOW_PATTERNS)
}

/// The same kind of heuristic, for an account that can't be billed for more.
fn is_spending_limit_error(body: &str) -> bool {
    invalid_request_mentions(body, SPENDING_LIMIT_PATTERNS)
}

fn invalid_request_mentions(body: &str, patterns: &[&str]) -> bool {
    let Ok(body) = serde_json::from_str::<Value>(body) else {
        return false;
    };
    body.get("error")
        .and_then(Value::as_object)
        .filter(|error| error.get("type").and_then(Value::as_str) == Some("invalid_request_error"))
        .and_then(|error| error.get("message").and_then(Value::as_str))
        .map(|message| {
            let message = message.to_ascii_lowercase();
            patterns.iter().any(|pattern| message.contains(pattern))
        })
        .unwrap_or(false)
}

fn failure(reason_code: &str) -> AnthropicResult {
    AnthropicResult::Failed(AnthropicFailure {
        reason_code: Some(reason_code.to_owned()),
        detail: None,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use solstone_core_generate::{
        ContentPart, GenerateResponse, ReasonCodeValue, encode_one_shot_response,
    };

    use super::*;
    use crate::{
        LaneOutcome, ProviderResultView, ValidationFailure, assess_provider_result, refusal_for,
    };

    #[derive(Default)]
    struct StubTransport {
        responses: Vec<Result<HttpResponse, EndpointTransportError>>,
        posts: Vec<Value>,
        api_keys: Vec<String>,
        versions: Vec<String>,
    }

    impl AnthropicTransport for StubTransport {
        fn post_json(
            &mut self,
            _base_url: &str,
            _path: &str,
            body: &Value,
            api_key: &str,
            anthropic_version: &str,
            _timeout: Duration,
        ) -> Result<HttpResponse, EndpointTransportError> {
            self.posts.push(body.clone());
            self.api_keys.push(api_key.to_owned());
            self.versions.push(anthropic_version.to_owned());
            self.responses.remove(0)
        }
    }

    fn request() -> GenerateRequest {
        GenerateRequest {
            id: Some("request".into()),
            context: "context".into(),
            contents: vec![ContentPart::Text {
                text: "hello".into(),
            }],
            system_instruction: Some("system".into()),
            temperature: 0.3,
            max_output_tokens: 4_000,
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
    fn fitting_reserve_does_not_change_anthropic_provider_body() {
        let mut input = request();
        input.contents = vec![
            ContentPart::Text {
                text: "EARLY_RULE".into(),
            },
            ContentPart::Text {
                text: String::new(),
            },
            ContentPart::Text {
                text: "context".into(),
            },
        ];
        for image in [false, true] {
            if image {
                input.contents.push(ContentPart::Image {
                    mime_type: "image/png".into(),
                    data: "AA==".into(),
                });
            }
            let candidate = &anthropic_candidates(Thinking::Off)[0];
            let original = request_body(&input, "model", Thinking::Off, candidate);
            let mut protected = input.clone();
            protected.contents.insert(
                0,
                ContentPart::Text {
                    text: String::new(),
                },
            );
            assert_eq!(
                request_body(&protected, "model", Thinking::Off, candidate).to_string(),
                original.to_string()
            );
            assert_eq!(original["messages"][0]["content"][0]["text"], "EARLY_RULE");
            assert_eq!(original["messages"][0]["content"][1]["text"], "");
            assert_eq!(original["messages"][0]["content"][2]["text"], "context");
        }
    }

    fn config(key: Option<&str>, model: Option<&str>) -> Map<String, Value> {
        let mut env = Map::new();
        if let Some(key) = key {
            env.insert(ANTHROPIC_API_KEY_ENV.into(), Value::String(key.into()));
        }
        let mut active = Map::new();
        active.insert(
            "model".into(),
            Value::String(model.unwrap_or("claude-test-model").into()),
        );
        let mut providers = Map::new();
        providers.insert("active".into(), Value::Object(active));
        let mut config = Map::new();
        config.insert("env".into(), Value::Object(env));
        config.insert("providers".into(), Value::Object(providers));
        config
    }

    fn success_response() -> HttpResponse {
        HttpResponse {
            status: 200,
            body: json!({
                "content": [{"type": "text", "text": "done"}],
                "model": "claude-response-model",
                "stop_reason": "end_turn",
                "usage": {
                    "input_tokens": 12,
                    "output_tokens": 34,
                    "output_tokens_details": {"thinking_tokens": 8}
                }
            })
            .to_string(),
        }
    }

    fn generated(result: AnthropicResult) -> CloudGenerated {
        match result {
            AnthropicResult::Generated(success) => success,
            AnthropicResult::Failed(failure) => panic!("unexpected failure: {failure:?}"),
        }
    }

    #[test]
    fn process_env_key_is_ignored_when_config_key_is_absent() {
        let mut transport = StubTransport::default();
        let mut unpublished = None;
        let result = anthropic_generate_with_lookup(
            &request(),
            &config(None, None),
            &mut transport,
            crate::overrides::lookup_leaks_conventional_keys,
            None,
            &mut unpublished,
        );
        assert!(unpublished.is_none());
        assert_eq!(
            result,
            AnthropicResult::Failed(AnthropicFailure {
                reason_code: Some("provider_key_missing".into()),
                detail: None,
            })
        );
        assert!(transport.posts.is_empty());
    }

    #[test]
    fn configured_key_is_sent_once_as_x_api_key() {
        let mut transport = StubTransport {
            responses: vec![Ok(success_response())],
            ..Default::default()
        };
        let _ = anthropic_generate_with(
            &request(),
            &config(Some("configured-secret"), None),
            &mut transport,
        );
        assert_eq!(transport.api_keys, ["configured-secret"]);
        assert_eq!(transport.versions, [ANTHROPIC_VERSION]);
    }

    #[test]
    fn override_key_is_transport_only_and_not_emitted() {
        let mut transport = StubTransport {
            responses: vec![Ok(success_response())],
            ..Default::default()
        };
        let mut unpublished = None;
        let generated = generated(anthropic_generate_with_lookup(
            &request(),
            &config(None, None),
            &mut transport,
            crate::overrides::lookup_api_key_override,
            None,
            &mut unpublished,
        ));
        assert!(unpublished.is_none());
        assert_eq!(transport.api_keys, ["override-secret"]);
        assert!(
            !serde_json::to_vec(&transport.posts[0])
                .unwrap()
                .windows(b"override-secret".len())
                .any(|window| window == b"override-secret")
        );

        let journal = crate::validation::isolated_journal_dir("anthropic-override");
        let assessment = assess_provider_result(ProviderResultView {
            journal_path: &journal,
            context: "test.generate",
            model: &generated.model,
            text: &generated.text,
            finish_reason: &generated.finish_reason,
            usage: &generated.usage,
            json_output: false,
            raw_response_snippet: None,
            thinking_seen: false,
        });
        assert!(assessment.token_log_error.is_none());
        let token_log =
            fs::read_to_string(&crate::token_log::token_log_files(&journal)[0]).unwrap();
        assert!(!token_log.contains("override-secret"));

        let diagnostic = encode_one_shot_response(&GenerateResponse::Refused(refusal_for(
            &LaneOutcome::AnthropicFailure(AnthropicFailure {
                reason_code: Some("provider_response_invalid".into()),
                detail: None,
            }),
            "anthropic",
            Some("request".into()),
        )))
        .unwrap()
        .into_bytes();
        assert!(
            !diagnostic
                .windows(b"override-secret".len())
                .any(|window| window == b"override-secret")
        );
        let _ = fs::remove_dir_all(journal);
    }

    #[test]
    fn blank_configured_key_refuses_before_post() {
        let mut transport = StubTransport::default();
        let result =
            anthropic_generate_with(&request(), &config(Some("  \t"), None), &mut transport);
        let AnthropicResult::Failed(failure) = result else {
            panic!("blank key must fail");
        };
        assert_eq!(failure.reason_code.as_deref(), Some("provider_key_missing"));
        assert!(transport.posts.is_empty());
        let refusal = refusal_for(
            &LaneOutcome::AnthropicFailure(failure),
            "anthropic",
            Some("request".into()),
        );
        assert_eq!(refusal.detail, crate::refusal::LIVE_PROVIDER_FAILURE_DETAIL);
    }

    #[test]
    fn provider_error_body_never_reaches_refusal_detail() {
        let credential = "configured-secret";
        let mut transport = StubTransport {
            responses: vec![Ok(HttpResponse {
                status: 500,
                body: format!("provider echoed {credential}"),
            })],
            ..Default::default()
        };
        let AnthropicResult::Failed(failure) =
            anthropic_generate_with(&request(), &config(Some(credential), None), &mut transport)
        else {
            panic!("server error must fail");
        };
        let refusal = refusal_for(&LaneOutcome::AnthropicFailure(failure), "anthropic", None);
        assert!(!refusal.detail.contains(credential));
    }

    #[test]
    fn a_turned_down_request_is_not_an_unreadable_answer_and_a_spent_account_is_neither() {
        let invalid = |message: &str| {
            json!({"type": "error", "error": {"type": "invalid_request_error", "message": message}})
                .to_string()
        };
        for (status, body, reason) in [
            (
                400,
                invalid("temperature: range"),
                "provider_request_rejected",
            ),
            (400, "not json".to_owned(), "provider_request_rejected"),
            (
                400,
                invalid(
                    "You have reached your specified API usage limits. You will regain access on 2026-01-01 at 00:00 UTC.",
                ),
                "provider_quota_exceeded",
            ),
            (
                400,
                invalid("You have reached your specified workspace API usage limits."),
                "provider_quota_exceeded",
            ),
            (
                400,
                invalid("Your credit balance is too low to access the Anthropic API."),
                "provider_quota_exceeded",
            ),
            (
                402,
                json!({"type": "error", "error": {"type": "billing_error", "message": "payment"}})
                    .to_string(),
                "provider_quota_exceeded",
            ),
        ] {
            let mut transport = StubTransport {
                responses: vec![Ok(HttpResponse {
                    status,
                    body: body.clone(),
                })],
                ..Default::default()
            };
            let AnthropicResult::Failed(failure) = anthropic_generate_with(
                &request(),
                &config(Some("configured-secret"), None),
                &mut transport,
            ) else {
                panic!("{status} must fail");
            };
            assert_eq!(failure.reason_code.as_deref(), Some(reason), "{body}");
            assert_eq!(failure.detail.as_deref(), Some(body.as_str()));
        }
    }

    #[test]
    fn non_context_window_http_error_body_reaches_refusal_detail() {
        let body = r#"{"error":{"message":"invalid temperature distinctive-400-anthropic"}}"#;
        let mut transport = StubTransport {
            responses: vec![Ok(HttpResponse {
                status: 400,
                body: body.to_owned(),
            })],
            ..Default::default()
        };
        let AnthropicResult::Failed(failure) = anthropic_generate_with(
            &request(),
            &config(Some("configured-secret"), None),
            &mut transport,
        ) else {
            panic!("400 must fail");
        };
        assert_eq!(failure.detail.as_deref(), Some(body));
        let refusal = refusal_for(&LaneOutcome::AnthropicFailure(failure), "anthropic", None);
        assert_eq!(refusal.detail, body);
        assert!(!refusal.detail.contains("fixture"));
        assert_ne!(refusal.detail, crate::refusal::LIVE_PROVIDER_FAILURE_DETAIL);
    }

    #[test]
    fn blank_extracted_text_keeps_distinctive_raw_snippet_on_refusal() {
        let body = json!({
            "content": [{"type": "text", "text": ""}],
            "model": "claude-response-model",
            "stop_reason": "end_turn",
            "usage": {"input_tokens": 12, "output_tokens": 34},
            "distinctive": "blank-visible-anthropic-xyz",
        });
        let generated = generated(parse_response(&body.to_string(), ""));
        assert!(generated.text.trim().is_empty());
        let snippet = generated
            .raw_response_snippet
            .as_deref()
            .expect("raw snippet");
        assert!(snippet.contains("blank-visible-anthropic-xyz"));
        let journal = crate::validation::isolated_journal_dir("anthropic-blank");
        let assessment = assess_provider_result(ProviderResultView {
            journal_path: &journal,
            context: "test.generate",
            model: &generated.model,
            text: &generated.text,
            finish_reason: &generated.finish_reason,
            usage: &generated.usage,
            json_output: false,
            raw_response_snippet: generated.raw_response_snippet.as_deref(),
            thinking_seen: false,
        });
        assert_eq!(
            assessment.failure,
            Some(ValidationFailure::ProviderResponseInvalid {
                raw_response_snippet: generated.raw_response_snippet.clone(),
            })
        );
        let refusal = refusal_for(
            &LaneOutcome::ValidationFailure(assessment.failure.unwrap()),
            "anthropic",
            None,
        );
        assert!(refusal.detail.contains("blank-visible-anthropic-xyz"));
        assert!(!refusal.detail.contains("fixture"));
        let _ = fs::remove_dir_all(journal);
    }

    #[test]
    fn successful_response_extracts_text_model_finish_reason_and_usage() {
        let mut transport = StubTransport {
            responses: vec![Ok(success_response())],
            ..Default::default()
        };
        let success = generated(anthropic_generate_with(
            &request(),
            &config(Some("configured-secret"), None),
            &mut transport,
        ));
        assert_eq!(success.text, "done");
        assert_eq!(success.model, "claude-response-model");
        assert_eq!(success.finish_reason, "stop");
        assert_eq!(
            success.usage,
            json!({"input_tokens": 12, "output_tokens": 34, "reasoning_tokens": 8})
        );
    }

    fn refused(message: &str) -> HttpResponse {
        HttpResponse {
            status: 400,
            body: json!({"type": "error", "error": {"type": "invalid_request_error", "message": message}})
                .to_string(),
        }
    }

    fn post_with(budget: Option<u64>, responses: Vec<HttpResponse>) -> Vec<Value> {
        let mut config = config(Some("configured-secret"), Some("any-owner-model"));
        if let Some(budget) = budget {
            config["providers"]["byo_thinking_budget"] = json!(budget);
        }
        let mut transport = StubTransport {
            responses: responses.into_iter().map(Ok).collect(),
            ..Default::default()
        };
        let _ = anthropic_generate_with(&request(), &config, &mut transport);
        transport.posts
    }

    #[test]
    fn thinking_off_sends_low_effort_and_never_sampling_controls() {
        let posts = post_with(None, vec![success_response()]);
        assert_eq!(posts[0]["model"], "any-owner-model");
        assert_eq!(posts[0]["output_config"], json!({"effort": "low"}));
        assert!(posts[0].get("thinking").is_none());
        assert!(posts[0].get("temperature").is_none());
        assert_eq!(posts[0]["max_tokens"], 4_000 + 1_024);
    }

    #[test]
    fn a_model_without_effort_gets_the_bare_request() {
        let posts = post_with(
            None,
            vec![
                refused("This model does not support the effort parameter."),
                success_response(),
            ],
        );
        assert_eq!(posts.len(), 2);
        assert!(posts[1].get("output_config").is_none());
        assert!(posts[1].get("thinking").is_none());
    }

    #[test]
    fn an_owner_budget_asks_for_adaptive_thinking_then_a_fixed_budget() {
        let posts = post_with(
            Some(16_384),
            vec![
                refused("adaptive thinking is not supported on this model"),
                success_response(),
            ],
        );
        assert_eq!(posts[0]["thinking"], json!({"type": "adaptive"}));
        assert_eq!(posts[0]["output_config"], json!({"effort": "high"}));
        assert_eq!(
            posts[1]["thinking"],
            json!({"type": "enabled", "budget_tokens": 16_384})
        );
        assert!(posts[1].get("output_config").is_none());
        for body in &posts {
            assert_eq!(body["max_tokens"], 4_000 + 16_384);
        }
    }

    #[test]
    fn a_json_schema_rides_every_thinking_step_beside_the_effort() {
        let mut request = request();
        request.json_schema = Some(json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "additionalProperties": false,
            "required": ["items"],
            "properties": {"items": {"type": "array", "maxItems": 3, "items": {"type": "string"}}},
        }));
        let mut transport = StubTransport {
            responses: vec![
                Ok(refused("This model does not support the effort parameter.")),
                Ok(success_response()),
            ],
            ..Default::default()
        };
        let config = config(Some("configured-secret"), Some("any-owner-model"));
        let _ = anthropic_generate_with(&request, &config, &mut transport);
        let reduced = json!({
            "type": "json_schema",
            "schema": {
                "type": "object",
                "additionalProperties": false,
                "required": ["items"],
                "properties": {"items": {"type": "array", "items": {"type": "string"}}},
            },
        });
        assert_eq!(
            transport.posts[0]["output_config"],
            json!({"effort": "low", "format": reduced})
        );
        assert_eq!(
            transport.posts[1]["output_config"],
            json!({"format": reduced})
        );
    }

    #[test]
    fn a_400_about_anything_else_is_not_retried() {
        let posts = post_with(
            None,
            vec![refused("tools.0.name: String should match pattern")],
        );
        assert_eq!(posts.len(), 1);
    }

    #[test]
    fn missing_model_is_refused_before_any_request() {
        let mut config = config(Some("configured-secret"), None);
        config["providers"]["active"]
            .as_object_mut()
            .expect("active is an object")
            .remove("model");
        let mut transport = StubTransport::default();
        let result = anthropic_generate_with(&request(), &config, &mut transport);
        assert_eq!(
            result,
            AnthropicResult::Failed(AnthropicFailure {
                reason_code: Some("model_missing".into()),
                detail: None,
            })
        );
        assert!(transport.posts.is_empty());
    }

    #[test]
    fn thinking_content_blocks_are_preserved_and_optional() {
        let with_thinking = parse_response(
            &json!({
                "content": [
                    {"type": "thinking", "thinking": "plan"},
                    {"type": "text", "text": "done"}
                ],
                "model": "claude-response-model",
                "stop_reason": "end_turn",
                "usage": {"input_tokens": 1, "output_tokens": 2}
            })
            .to_string(),
            "",
        );
        assert_eq!(
            generated(with_thinking).thinking,
            Some(json!({"type": "thinking", "thinking": "plan"}))
        );
        assert!(
            generated(parse_response(&success_response().body, ""))
                .thinking
                .is_none()
        );
    }

    #[test]
    fn failures_map_to_fixture_reason_codes_and_blocking_values() {
        let cases = [
            (
                Ok(HttpResponse {
                    status: 401,
                    body: "{}".into(),
                }),
                "provider_key_invalid",
                true,
            ),
            (
                Ok(HttpResponse {
                    status: 429,
                    body: "{}".into(),
                }),
                "provider_quota_exceeded",
                true,
            ),
            (
                Ok(HttpResponse {
                    status: 400,
                    body: json!({"error": {"type": "invalid_request_error", "message": "prompt is too long"}}).to_string(),
                }),
                "context_window_exceeded",
                false,
            ),
            (
                Err(EndpointTransportError::Connection),
                "network_unreachable",
                false,
            ),
            (
                Ok(HttpResponse {
                    status: 500,
                    body: "{}".into(),
                }),
                "provider_unavailable",
                true,
            ),
        ];
        for (response, expected_code, expected_blocking) in cases {
            let mut transport = StubTransport {
                responses: vec![response],
                ..Default::default()
            };
            let AnthropicResult::Failed(failure) = anthropic_generate_with(
                &request(),
                &config(Some("configured-secret"), None),
                &mut transport,
            ) else {
                panic!("case must fail");
            };
            assert_eq!(failure.reason_code.as_deref(), Some(expected_code));
            let refusal = refusal_for(&LaneOutcome::AnthropicFailure(failure), "anthropic", None);
            assert_eq!(
                refusal.reason_code.as_ref().map(ReasonCodeValue::as_wire),
                Some(expected_code)
            );
            assert_eq!(refusal.blocking, expected_blocking);
        }
    }

    #[test]
    fn unknown_model_and_auth_failures_classify_distinctly() {
        // Shapes captured from the live Messages API.
        assert_eq!(
            classify_http_failure(
                404,
                r#"{"type":"error","error":{"type":"not_found_error","message":"model: solstone-key-check"}}"#
            ),
            "model_not_found"
        );
        assert_eq!(
            classify_http_failure(
                401,
                r#"{"type":"error","error":{"type":"authentication_error","message":"API key is invalid."}}"#
            ),
            "provider_key_invalid"
        );
    }
}
