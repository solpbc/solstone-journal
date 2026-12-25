// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure request, lane, response, and usage-log logic for the generate wire.

mod anthropic;
mod broker;
mod bundled;
pub mod chatgpt;
#[cfg(all(test, feature = "full-tests"))]
mod cloud_reply_tests;
mod confidential;
mod credential_binding;
mod dispatch;
mod endpoint;
mod google;
mod incomplete_answer;
mod lane;
mod openai;
mod output_language;
pub mod overrides;
mod pool;
mod refusal;
mod request;
mod schema_prep;
mod schema_validation;
pub mod session;
mod thinking;
mod token_log;
mod transport;
mod validation;

pub use anthropic::{
    AnthropicFailure, AnthropicResult, AnthropicTransport, UreqAnthropicTransport,
    anthropic_generate,
};
#[cfg(any(unix, windows))]
pub use broker::ConfidentialBroker;
pub use broker::broker_socket_path;
pub use bundled::{
    BundledError, LOCAL_MODEL_ID, bundled_generate, bundled_generate_with_authority, bundled_input,
};
pub use chatgpt::{ChatGptFailure, ChatGptResult, chatgpt_generate};
#[cfg(not(windows))]
pub use confidential::confidential_generate_in_package;
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub use confidential::test_support;
pub use confidential::{ConfidentialResult, confidential_generate};
pub use dispatch::{
    GenerateCallContext, respond, respond_with_config, respond_with_context,
    respond_with_mobile_local_timeout,
};
pub use endpoint::{
    ENDPOINT_SERVED_WINDOW_CACHE_TTL, EndpointFailure, EndpointGenerated, EndpointResult,
    EndpointRuntime, EndpointTransport, EndpointTransportError, OverflowDecision,
    UreqEndpointTransport, endpoint_generate, endpoint_generate_with, endpoint_overflow_decision,
};
pub use google::{
    GoogleFailure, GoogleResult, GoogleTransport, UreqGoogleTransport, google_generate,
};
pub use lane::{LaneOutcome, resolve_lane};
pub use openai::{
    OpenAiFailure, OpenAiResult, OpenAiTransport, UreqOpenAiTransport, openai_generate,
};
#[cfg(feature = "test-hooks")]
pub use pool::{ConfidentialChannelPool, PoolClock, SystemPoolClock};
pub use refusal::refusal_for;
pub use request::parse_one_shot_request;
pub use schema_prep::{anthropic_schema_violations, prepare_provider_schema};
pub use schema_validation::{SchemaValidationResult, validate_schema_with_annotations};
pub use session::{SessionConfig, SessionHost, SessionOutcome, run_session};
pub use thinking::{BYO_THINKING_BUDGET_KEY, BYO_THINKING_BUDGETS, Thinking, byo_thinking};
pub use token_log::{
    record_generate_usage, record_generate_usage_with_provider, record_usage, usage_for_log,
};
pub use validation::{
    CloudGenerated, FACET_DESCRIPTION_CONTEXT, PRIVATE_GLOW_WORDS_CONTEXT,
    ProviderResultAssessment, ProviderResultView, SanitizedFinishReason, ValidationFailure,
    assess_provider_result,
};
