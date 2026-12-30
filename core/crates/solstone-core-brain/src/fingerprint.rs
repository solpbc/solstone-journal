// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use hmac::{Hmac, Mac};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::fixture::local_contract;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintError(pub String);

impl fmt::Display for FingerprintError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for FingerprintError {}

/// The configured active provider and model, with an optional resolved lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneResolution {
    pub lane: Option<String>,
    pub provider: String,
    pub model: Option<String>,
}

/// Inputs that Python normalizes before canonical JSON encoding.
#[derive(Debug, Clone)]
pub enum CanonicalInput {
    Json(Value),
    Tuple(Vec<CanonicalInput>),
    Path(PathBuf),
    Object(Vec<(String, CanonicalInput)>),
}

#[derive(Debug, Clone)]
enum CanonicalValue {
    Null,
    Bool(bool),
    Integer(String),
    Float(f64),
    String(String),
    Array(Vec<CanonicalValue>),
    Object(BTreeMap<String, CanonicalValue>),
}

impl CanonicalInput {
    fn normalize(&self) -> Result<CanonicalValue, FingerprintError> {
        self.normalize_with_array_order(false)
    }

    fn normalize_preserving_array_order(&self) -> Result<CanonicalValue, FingerprintError> {
        self.normalize_with_array_order(true)
    }

    fn normalize_with_array_order(
        &self,
        preserve_array_order: bool,
    ) -> Result<CanonicalValue, FingerprintError> {
        match self {
            Self::Json(value) => normalize_json(value, preserve_array_order),
            Self::Tuple(values) => normalize_sequence(values, preserve_array_order),
            Self::Path(path) => Ok(CanonicalValue::String(path.display().to_string())),
            Self::Object(values) => {
                let mut normalized = BTreeMap::new();
                for (key, value) in values {
                    normalized.insert(
                        key.to_string(),
                        value.normalize_with_array_order(preserve_array_order)?,
                    );
                }
                Ok(CanonicalValue::Object(normalized))
            }
        }
    }
}

fn normalize_json(
    value: &Value,
    preserve_array_order: bool,
) -> Result<CanonicalValue, FingerprintError> {
    match value {
        Value::Null => Ok(CanonicalValue::Null),
        Value::Bool(value) => Ok(CanonicalValue::Bool(*value)),
        Value::String(value) => Ok(CanonicalValue::String(value.clone())),
        Value::Number(number) if number.is_i64() || number.is_u64() => {
            Ok(CanonicalValue::Integer(number.to_string()))
        }
        Value::Number(number) => number
            .as_f64()
            .filter(|value| value.is_finite())
            .map(CanonicalValue::Float)
            .ok_or_else(|| FingerprintError("unsupported non-finite float".to_owned())),
        Value::Array(values) => {
            let inputs = values
                .iter()
                .cloned()
                .map(CanonicalInput::Json)
                .collect::<Vec<_>>();
            normalize_sequence(&inputs, preserve_array_order)
        }
        Value::Object(values) => {
            let mut normalized = BTreeMap::new();
            for (key, value) in values {
                normalized.insert(
                    key.to_string(),
                    normalize_json(value, preserve_array_order)?,
                );
            }
            Ok(CanonicalValue::Object(normalized))
        }
    }
}

fn normalize_sequence(
    values: &[CanonicalInput],
    preserve_array_order: bool,
) -> Result<CanonicalValue, FingerprintError> {
    let mut normalized = values
        .iter()
        .map(|value| value.normalize_with_array_order(preserve_array_order))
        .collect::<Result<Vec<_>, _>>()?;
    if !preserve_array_order {
        normalized.sort_by_cached_key(canonical_value_json);
    }
    Ok(CanonicalValue::Array(normalized))
}

/// Matches Python's recursive normalization and compact, ASCII JSON output.
pub fn canonical_json(input: &CanonicalInput) -> Result<String, FingerprintError> {
    Ok(canonical_value_json(&input.normalize()?))
}

/// The SHA-256 digest of Python-compatible canonical JSON.
pub fn canonical_fingerprint(input: &CanonicalInput) -> Result<String, FingerprintError> {
    Ok(fingerprint_sha256(&canonical_json(input)?))
}

/// Matches [`canonical_json`] but preserves JSON-array and tuple order.
pub fn canonical_json_preserving_array_order(
    input: &CanonicalInput,
) -> Result<String, FingerprintError> {
    Ok(canonical_value_json(
        &input.normalize_preserving_array_order()?,
    ))
}

/// The SHA-256 digest of canonical JSON that preserves JSON-array and tuple order.
pub fn canonical_fingerprint_preserving_array_order(
    input: &CanonicalInput,
) -> Result<String, FingerprintError> {
    Ok(fingerprint_sha256(&canonical_json_preserving_array_order(
        input,
    )?))
}

pub fn fingerprint_sha256(canonical_json: &str) -> String {
    hex_digest(Sha256::digest(canonical_json.as_bytes()))
}

pub(crate) fn hmac_sha256(key: &[u8], canonical_json: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts arbitrary-length keys");
    mac.update(canonical_json.as_bytes());
    hex_digest(mac.finalize().into_bytes())
}

fn hex_digest(bytes: impl AsRef<[u8]>) -> String {
    let mut output = String::with_capacity(bytes.as_ref().len() * 2);
    for byte in bytes.as_ref() {
        use std::fmt::Write;
        write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
    }
    output
}

fn canonical_value_json(value: &CanonicalValue) -> String {
    match value {
        CanonicalValue::Null => "null".to_owned(),
        CanonicalValue::Bool(value) => value.to_string(),
        CanonicalValue::Integer(value) => value.clone(),
        CanonicalValue::Float(value) => python_float(*value),
        CanonicalValue::String(value) => quote_ascii(value),
        CanonicalValue::Array(values) => {
            let body = values
                .iter()
                .map(canonical_value_json)
                .collect::<Vec<_>>()
                .join(",");
            format!("[{body}]")
        }
        CanonicalValue::Object(values) => {
            let body = values
                .iter()
                .map(|(key, value)| format!("{}:{}", quote_ascii(key), canonical_value_json(value)))
                .collect::<Vec<_>>()
                .join(",");
            format!("{{{body}}}")
        }
    }
}

fn quote_ascii(value: &str) -> String {
    let mut result = String::with_capacity(value.len() + 2);
    result.push('"');
    for character in value.chars() {
        match character {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\u{08}' => result.push_str("\\b"),
            '\u{0c}' => result.push_str("\\f"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            character if character <= '\u{1f}' => {
                use std::fmt::Write;
                write!(&mut result, "\\u{:04x}", character as u32).expect("String write");
            }
            character if character.is_ascii() => result.push(character),
            character => {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    use std::fmt::Write;
                    write!(&mut result, "\\u{unit:04x}").expect("String write");
                }
            }
        }
    }
    result.push('"');
    result
}

/// Python's repr(float) spelling used by json.dumps: shortest-roundtrip digits,
/// a decimal point for integral finite floats, and signed two-digit exponents.
fn python_float(value: f64) -> String {
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0.0".to_owned()
        } else {
            "0.0".to_owned()
        };
    }

    let mut buffer = ryu::Buffer::new();
    let raw = buffer.format_finite(value);
    let negative = raw.starts_with('-');
    let body = raw.strip_prefix('-').unwrap_or(raw);
    let (coefficient, exponent) = match body.split_once(['e', 'E']) {
        Some((coefficient, exponent)) => (
            coefficient,
            exponent.parse::<i32>().expect("ryu exponent is an i32"),
        ),
        None => (body, 0),
    };
    let decimal_at = coefficient
        .find('.')
        .map_or(coefficient.len(), |position| position) as i32
        + exponent;
    let digits = coefficient.replace('.', "");
    let first = digits
        .find(|character: char| character != '0')
        .expect("nonzero finite floats contain a nonzero digit");
    let significant = &digits[first..];
    let scientific_exponent = decimal_at - first as i32 - 1;
    let sign = if negative { "-" } else { "" };

    if !(-4..16).contains(&scientific_exponent) {
        let tail = &significant[1..];
        let mantissa = if tail.is_empty() {
            significant.to_owned()
        } else {
            format!("{}.{}", &significant[..1], tail)
        };
        return format!(
            "{sign}{mantissa}e{}{magnitude:02}",
            if scientific_exponent < 0 { '-' } else { '+' },
            magnitude = scientific_exponent.unsigned_abs()
        );
    }

    let decimal = decimal_at - first as i32;
    let mut fixed = if decimal <= 0 {
        format!(
            "0.{}{}",
            "0".repeat(decimal.unsigned_abs() as usize),
            significant
        )
    } else if decimal as usize >= significant.len() {
        format!(
            "{}{}",
            significant,
            "0".repeat(decimal as usize - significant.len())
        )
    } else {
        format!(
            "{}.{}",
            &significant[..decimal as usize],
            &significant[decimal as usize..]
        )
    };
    if !fixed.contains('.') {
        fixed.push_str(".0");
    }
    format!("{sign}{fixed}")
}

pub fn is_cloud_byo_provider(provider: &str) -> bool {
    local_contract()
        .brain_state
        .cloud_byo_providers
        .iter()
        .any(|candidate| candidate == provider)
}

pub fn derive_active_brain_lane(config: &Map<String, Value>) -> LaneResolution {
    let (provider, model) = active_config(config);
    if provider == "none" {
        return LaneResolution {
            lane: Some("none".to_owned()),
            provider,
            model,
        };
    }
    if is_cloud_byo_provider(&provider) {
        LaneResolution {
            lane: Some("byo-cloud".to_owned()),
            provider,
            model,
        }
    } else if provider == "local" {
        let endpoint = local_endpoint(config);
        match endpoint.state.as_str() {
            "missing" => LaneResolution {
                lane: Some("bundled".to_owned()),
                provider,
                model,
            },
            "partial" => LaneResolution {
                lane: None,
                provider,
                model,
            },
            _ if spp_provenance_matches(config, &endpoint) => LaneResolution {
                lane: Some("spp".to_owned()),
                provider,
                model,
            },
            _ if confidential_block(config).is_some() => LaneResolution {
                lane: None,
                provider,
                model,
            },
            _ => LaneResolution {
                lane: Some("byo-endpoint".to_owned()),
                provider,
                model,
            },
        }
    } else {
        LaneResolution {
            lane: None,
            provider,
            model,
        }
    }
}

/// The model an owner's thinking talks to on `lane`, for owner-facing identity.
///
/// On the endpoint lanes (`byo-endpoint`, `spp`) generation sends the
/// endpoint's `served_model_id`; the configured active model keeps the bundled
/// default there and is never sent. Every other lane sends the configured
/// model. The fingerprint and the stored record keep the configured model.
pub fn owner_identity_model(
    config: &Map<String, Value>,
    lane: Option<&str>,
    model: Option<&str>,
) -> Option<String> {
    if matches!(lane, Some("byo-endpoint" | "spp")) {
        let endpoint = local_endpoint(config);
        if !endpoint.served_model_id.is_empty() {
            return Some(endpoint.served_model_id);
        }
    }
    model.map(str::to_owned)
}

/// The 7-field bundled-runtime object published as `desired_fingerprint_sha256`.
#[derive(Debug, Clone, PartialEq)]
pub struct BundledRuntimeDesired {
    pub json: Value,
    pub sha256: String,
}

/// Sole constructor for the bundled-runtime desired fingerprint.
pub fn bundled_runtime_desired_fingerprint(
    backend: &str,
    model_id: &str,
    artifact_target_fingerprint_sha256: &str,
    binary_path: Option<&str>,
    model_path: &str,
    projector_path: Option<&str>,
) -> Result<BundledRuntimeDesired, FingerprintError> {
    let json = json!({
        "provider": "local",
        "backend": backend,
        "model_id": model_id,
        "artifact_target_fingerprint_sha256": artifact_target_fingerprint_sha256,
        "binary_path": binary_path,
        "model_path": model_path,
        "projector_path": projector_path,
    });
    Ok(BundledRuntimeDesired {
        sha256: canonical_fingerprint(&CanonicalInput::Json(json.clone()))?,
        json,
    })
}

pub fn build_active_brain_fingerprint(
    config: &Map<String, Value>,
    hmac_key: &[u8],
    bundled_runtime: Option<Value>,
    journal: Option<&Path>,
) -> Result<Option<String>, FingerprintError> {
    let resolution = derive_active_brain_lane(config);
    let lane = resolution
        .lane
        .ok_or_else(|| FingerprintError("configuration_invalid".to_owned()))?;
    let provider = resolution.provider;
    let model = resolution.model.unwrap_or_default();
    let mut components = Map::new();
    components.insert(
        "schema_version".to_owned(),
        Value::from(local_contract().brain_state.fingerprint_schema_version),
    );
    components.insert("lane".to_owned(), Value::String(lane.clone()));
    components.insert(
        "active".to_owned(),
        Value::Object(Map::from_iter([
            ("provider".to_owned(), Value::String(provider.clone())),
            ("model".to_owned(), Value::String(model)),
        ])),
    );

    if lane == "byo-cloud" {
        if provider == "chatgpt" {
            let Some(journal_path) = journal else {
                return Err(FingerprintError("configuration_invalid".to_owned()));
            };
            let identity = match solstone_core_chatgpt_auth::account_identity(journal_path) {
                Ok(id) => id,
                // The sign-in may be fine, so nothing is known, and nothing needs fixing.
                Err(solstone_core_chatgpt_auth::CredentialError::StoreUnavailable) => {
                    return Err(FingerprintError("probe_internal_error".to_owned()));
                }
                Err(_) => {
                    return Err(FingerprintError("configuration_invalid".to_owned()));
                }
            };
            let canonical_id = json!({
                "client_id": identity.client_id,
                "sign_in_id": identity.sign_in_id,
                "subject": identity.subject,
            });
            let canonical_text = canonical_json(&CanonicalInput::Json(canonical_id))?;
            components.insert(
                "cloud_credential".to_owned(),
                Value::String(hmac_sha256(hmac_key, &canonical_text)),
            );
        } else {
            components.insert(
                "cloud_credential".to_owned(),
                local_contract()
                    .brain_state
                    .provider_env_by_name
                    .get(&provider)
                    .and_then(|name| {
                        config
                            .get("env")
                            .and_then(Value::as_object)
                            .and_then(|env| env.get(name))
                    })
                    .and_then(Value::as_str)
                    .filter(|credential| !credential.is_empty())
                    .map(|credential| Value::String(hmac_sha256(hmac_key, credential)))
                    .unwrap_or(Value::Null),
            );
        }
    }
    if lane == "byo-endpoint" || lane == "spp" {
        let local = local_endpoint(config);
        let mut endpoint = Map::new();
        endpoint.insert("base_url".to_owned(), Value::String(local.base_url));
        endpoint.insert(
            "served_model_id".to_owned(),
            Value::String(local.served_model_id),
        );
        endpoint.insert(
            "credential".to_owned(),
            if local.credential.as_deref().is_none_or(str::is_empty) {
                Value::Null
            } else {
                Value::String(hmac_sha256(
                    hmac_key,
                    local.credential.as_deref().unwrap_or(""),
                ))
            },
        );
        components.insert("local_endpoint".to_owned(), Value::Object(endpoint));
    }
    if lane == "spp" {
        let confidential = confidential_block(config)
            .ok_or_else(|| FingerprintError("confidential_unavailable".to_owned()))?;
        let mut provenance = confidential.clone();
        provenance.remove("prior_active");
        provenance.remove("prior_local_endpoint");
        let wrapped = Value::Object(Map::from_iter([(
            "value".to_owned(),
            Value::Object(provenance),
        )]));
        let text = canonical_json(&CanonicalInput::Json(wrapped))?;
        components.insert(
            "confidential".to_owned(),
            Value::String(hmac_sha256(hmac_key, &text)),
        );
    }
    if lane == "bundled" {
        components.insert(
            "bundled_runtime".to_owned(),
            bundled_runtime
                .ok_or_else(|| FingerprintError("local_runtime_state_unavailable".to_owned()))?,
        );
    }
    canonical_fingerprint(&CanonicalInput::Json(Value::Object(components))).map(Some)
}

fn active_config(config: &Map<String, Value>) -> (String, Option<String>) {
    let active = config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("active"))
        .and_then(Value::as_object);
    let Some(active) = active else {
        return ("none".to_owned(), None);
    };
    let Some(provider) = active
        .get("provider")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return ("none".to_owned(), None);
    };
    if provider == "none" {
        return ("none".to_owned(), None);
    }
    let model = active
        .get("model")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        // Only the bundled local model has a built-in default. A cloud provider
        // with no owner-chosen model has no model: generation refuses it as
        // `model_missing`, and the fingerprint must describe what is sent.
        .or_else(|| match provider {
            "local" => Some("local/qwen3.5-4b".to_owned()),
            "anthropic" | "google" | "openai" | "chatgpt" => None,
            _ => Some(String::new()),
        });
    (provider.to_owned(), model)
}

struct LocalEndpoint {
    state: String,
    base_url: String,
    served_model_id: String,
    credential: Option<String>,
}

fn local_endpoint(config: &Map<String, Value>) -> LocalEndpoint {
    let local = config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("local"))
        .and_then(Value::as_object);
    let endpoint_url = local
        .and_then(|local| local.get("endpoint_url"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let served_model_id = local
        .and_then(|local| local.get("served_model_id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let state = if endpoint_url.is_empty() && served_model_id.is_empty() {
        "missing"
    } else if endpoint_url.is_empty() || served_model_id.is_empty() {
        "partial"
    } else {
        "complete"
    };
    LocalEndpoint {
        state: state.to_owned(),
        base_url: normalize_endpoint_url(endpoint_url),
        served_model_id: served_model_id.to_owned(),
        credential: local
            .and_then(|local| local.get("credential"))
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}

fn confidential_block(config: &Map<String, Value>) -> Option<&Map<String, Value>> {
    config
        .get("services")
        .and_then(Value::as_object)
        .and_then(|services| services.get("confidential"))
        .and_then(Value::as_object)
}

fn spp_provenance_matches(config: &Map<String, Value>, endpoint: &LocalEndpoint) -> bool {
    if endpoint.state != "complete" || endpoint.credential.is_none() {
        return false;
    }
    let Some(block) = confidential_block(config) else {
        return false;
    };
    let Some(block_url) = block.get("endpoint_url").and_then(Value::as_str) else {
        return false;
    };
    let Some(block_model) = block.get("served_model_id").and_then(Value::as_str) else {
        return false;
    };
    let Some(block_fingerprint) = block
        .get("credential_fingerprint_sha256")
        .and_then(Value::as_str)
    else {
        return false;
    };
    normalize_endpoint_url(block_url) == endpoint.base_url
        && block_model == endpoint.served_model_id
        && block_fingerprint == sha256_text(endpoint.credential.as_deref().unwrap_or(""))
}

/// The base URL an owner's endpoint is called at and fingerprinted by. A pasted
/// `HTTPS://` is the same scheme in lowercase, and the `/v1` is added per call.
pub fn normalize_endpoint_url(value: &str) -> String {
    let trimmed = value.trim_end_matches('/');
    let base = trimmed
        .strip_suffix("/v1")
        .unwrap_or(trimmed)
        .trim_end_matches('/');
    match base.split_once("://") {
        Some((scheme, rest))
            if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") =>
        {
            format!("{}://{rest}", scheme.to_ascii_lowercase())
        }
        _ => base.to_owned(),
    }
}

fn sha256_text(value: &str) -> String {
    hex_digest(Sha256::digest(value.as_bytes()))
}

/// Version stored beside a credential-binding HMAC. Integer `1` only.
pub const CREDENTIAL_BINDING_VERSION: i64 = 1;

/// HMAC over the managed provider id and the credential that was sent.
pub fn managed_credential_binding_hmac(key: &[u8; 32], provider: &str, credential: &str) -> String {
    let mut material = String::from("solstone-credential-binding/v1\0");
    material.push_str(provider);
    material.push('\0');
    material.push_str(credential);
    hmac_sha256(key, &material)
}

/// HMAC over a custom endpoint base URL and its credential, or an empty credential.
pub fn endpoint_credential_binding_hmac(
    key: &[u8; 32],
    base_url: &str,
    credential_or_empty: &str,
) -> String {
    let mut material = String::from("solstone-endpoint-binding/v1\0");
    material.push_str(base_url);
    material.push('\0');
    material.push_str(credential_or_empty);
    hmac_sha256(key, &material)
}

/// How a stored `key_validation` entry relates to the credential now configured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredCredentialBinding {
    /// No binding fields. Legacy validation objects are unbound.
    Unbound,
    /// `provider_key_invalid` bound to this credential under version 1.
    Matches,
    /// A readable result that does not reject this credential.
    DoesNotReject,
    /// A `provider_key_invalid` claim whose binding cannot be checked.
    Corrupt,
}

/// Classify one stored validation entry against the credential HMAC it should carry.
pub fn classify_stored_binding(
    entry: Option<&Value>,
    key: Option<&[u8; 32]>,
    expected_hmac: Option<&str>,
) -> StoredCredentialBinding {
    let Some(object) = entry.and_then(Value::as_object) else {
        return StoredCredentialBinding::Unbound;
    };
    let version = object.get("binding_version");
    let hmac = object.get("credential_hmac");
    if version.is_none() && hmac.is_none() {
        return StoredCredentialBinding::Unbound;
    }
    if object.get("reason_code").and_then(Value::as_str) != Some("provider_key_invalid") {
        return StoredCredentialBinding::DoesNotReject;
    }
    if key.is_none() {
        return StoredCredentialBinding::Corrupt;
    }
    let Some(version) = version.and_then(Value::as_i64) else {
        return StoredCredentialBinding::Corrupt;
    };
    if version != CREDENTIAL_BINDING_VERSION {
        return StoredCredentialBinding::Corrupt;
    }
    let Some(stored) = hmac
        .and_then(Value::as_str)
        .filter(|value| is_binding_hmac(value))
    else {
        return StoredCredentialBinding::Corrupt;
    };
    match expected_hmac {
        Some(expected) if stored == expected => StoredCredentialBinding::Matches,
        _ => StoredCredentialBinding::DoesNotReject,
    }
}

/// Record version 1 and the credential HMAC on one validation object.
pub fn attach_credential_binding(entry: &mut Map<String, Value>, hmac_hex: &str) {
    entry.insert(
        "binding_version".to_owned(),
        Value::Number(serde_json::Number::from(CREDENTIAL_BINDING_VERSION)),
    );
    entry.insert(
        "credential_hmac".to_owned(),
        Value::String(hmac_hex.to_owned()),
    );
}

/// Remove binding fields from one validation object, or from each provider object in a map.
pub fn strip_credential_binding(value: &mut Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    object.remove("binding_version");
    object.remove("credential_hmac");
    object.remove("credential_observation_id");
    object.remove("rejection_marker_id");
    for child in object.values_mut() {
        if let Some(child) = child.as_object_mut() {
            child.remove("binding_version");
            child.remove("credential_hmac");
            child.remove("credential_observation_id");
            child.remove("rejection_marker_id");
        }
    }
}

/// Base URL and credential used to bind a custom endpoint, from the local reader.
///
/// The credential is empty when the config omits it. Callers must not treat that
/// empty value as a configured secret.
pub(crate) fn endpoint_binding_parts(config: &Map<String, Value>) -> (String, String) {
    let endpoint = local_endpoint(config);
    let credential = endpoint.credential.filter(|value| !value.is_empty());
    (endpoint.base_url, credential.unwrap_or_default())
}

fn is_binding_hmac(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::{
        CanonicalInput, canonical_fingerprint, canonical_fingerprint_preserving_array_order,
        canonical_json, canonical_json_preserving_array_order, derive_active_brain_lane,
        owner_identity_model,
    };
    use serde_json::{Value, json};

    #[test]
    fn owner_identity_names_the_model_the_wire_carries() {
        let identity = |config: Value| {
            let config = config.as_object().unwrap().clone();
            let resolution = derive_active_brain_lane(&config);
            (
                resolution.lane.clone(),
                owner_identity_model(
                    &config,
                    resolution.lane.as_deref(),
                    resolution.model.as_deref(),
                ),
            )
        };
        let bundled =
            json!({"providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"}}});
        assert_eq!(
            identity(bundled),
            (Some("bundled".into()), Some("local/qwen3.5-4b".into()))
        );
        let endpoint = json!({"providers":{
            "active":{"provider":"local","model":"local/qwen3.5-4b"},
            "local":{"endpoint_url":"https://example.invalid/v1","served_model_id":"owner-model"}}});
        assert_eq!(
            identity(endpoint),
            (Some("byo-endpoint".into()), Some("owner-model".into()))
        );
        let cloud = json!({"providers":{"active":{"provider":"openai","model":"gpt"},
            "local":{"endpoint_url":"https://example.invalid/v1","served_model_id":"owner-model"}}});
        assert_eq!(
            identity(cloud),
            (Some("byo-cloud".into()), Some("gpt".into()))
        );
    }

    #[test]
    fn formats_python_float_boundaries() {
        assert_eq!(
            canonical_json(&CanonicalInput::Json(json!(1e-7))).unwrap(),
            "1e-07"
        );
        assert_eq!(
            canonical_json(&CanonicalInput::Json(json!(1e22))).unwrap(),
            "1e+22"
        );
        assert_eq!(
            canonical_json(&CanonicalInput::Json(json!(-0.0))).unwrap(),
            "-0.0"
        );
        assert_eq!(
            canonical_json(&CanonicalInput::Json(json!(1.0))).unwrap(),
            "1.0"
        );
    }

    #[test]
    fn ordered_fingerprint_changes_when_array_order_changes() {
        let first = CanonicalInput::Json(json!(["first", "second"]));
        let second = CanonicalInput::Json(json!(["second", "first"]));

        assert_eq!(
            canonical_fingerprint(&first).unwrap(),
            canonical_fingerprint(&second).unwrap()
        );
        assert_ne!(
            canonical_fingerprint_preserving_array_order(&first).unwrap(),
            canonical_fingerprint_preserving_array_order(&second).unwrap()
        );
    }

    #[test]
    fn ordered_canonical_json_still_sorts_object_keys() {
        let first = CanonicalInput::Json(json!({"b": [2, 1], "a": "first"}));
        let second = CanonicalInput::Json(json!({"a": "first", "b": [2, 1]}));

        assert_eq!(
            canonical_json_preserving_array_order(&first).unwrap(),
            canonical_json_preserving_array_order(&second).unwrap()
        );
    }

    #[test]
    fn ordered_fingerprint_preserves_tuple_order() {
        let first = CanonicalInput::Tuple(vec![
            CanonicalInput::Json(json!("first")),
            CanonicalInput::Json(json!("second")),
        ]);
        let second = CanonicalInput::Tuple(vec![
            CanonicalInput::Json(json!("second")),
            CanonicalInput::Json(json!("first")),
        ]);

        assert_eq!(
            canonical_fingerprint(&first).unwrap(),
            canonical_fingerprint(&second).unwrap()
        );
        assert_ne!(
            canonical_fingerprint_preserving_array_order(&first).unwrap(),
            canonical_fingerprint_preserving_array_order(&second).unwrap()
        );
    }

    #[test]
    fn is_cloud_byo_provider_matches_known_providers() {
        assert!(super::is_cloud_byo_provider("openai"));
        assert!(super::is_cloud_byo_provider("anthropic"));
        assert!(super::is_cloud_byo_provider("google"));
        assert!(super::is_cloud_byo_provider("chatgpt"));
        assert!(!super::is_cloud_byo_provider("local"));
        assert!(!super::is_cloud_byo_provider("none"));
        assert!(!super::is_cloud_byo_provider("unknown"));
    }
}
