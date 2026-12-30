// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Canonical resolution of the configured local inference endpoint.

use serde_json::{Map, Value};
pub use solstone_core_brain::normalize_endpoint_url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalEndpointResolution {
    Bundled,
    Byo(ByoEndpoint),
}

#[derive(Clone, PartialEq, Eq)]
pub struct ByoEndpoint {
    pub base_url: String,
    pub served_model_id: String,
    pub credential: Option<String>,
    pub is_confidential: bool,
    pub is_bundled: bool,
}

impl std::fmt::Debug for ByoEndpoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ByoEndpoint")
            .field("base_url", &self.base_url)
            .field("served_model_id", &self.served_model_id)
            .field(
                "credential",
                &self.credential.as_ref().map(|_| "[redacted]"),
            )
            .field("is_confidential", &self.is_confidential)
            .field("is_bundled", &self.is_bundled)
            .finish()
    }
}

pub fn resolve_local_endpoint(config: &Map<String, Value>) -> LocalEndpointResolution {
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
    if endpoint_url.is_empty() || served_model_id.is_empty() {
        return LocalEndpointResolution::Bundled;
    }

    LocalEndpointResolution::Byo(ByoEndpoint {
        base_url: normalize_endpoint_url(endpoint_url),
        served_model_id: served_model_id.to_owned(),
        credential: local
            .and_then(|local| local.get("credential"))
            .and_then(Value::as_str)
            .filter(|credential| !credential.is_empty())
            .map(ToOwned::to_owned),
        is_confidential: confidential_provisioned(config),
        is_bundled: false,
    })
}

/// Whether confidential processing is set up. This says nothing about which
/// provider is active, and an empty object counts.
pub fn confidential_provisioned(config: &Map<String, Value>) -> bool {
    config
        .get("services")
        .and_then(Value::as_object)
        .and_then(|services| services.get("confidential"))
        .is_some_and(Value::is_object)
}

/// Whether an endpoint's address and model are both saved. This says nothing
/// about which provider is active. Confidential processing saves its own
/// address and model in the same place, so both facts can hold at once.
pub fn endpoint_configured(config: &Map<String, Value>) -> bool {
    matches!(
        resolve_local_endpoint(config),
        LocalEndpointResolution::Byo(_)
    )
}

pub fn active_provider_is_local(config: &Map<String, Value>) -> bool {
    config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("active"))
        .and_then(Value::as_object)
        .and_then(|active| active.get("provider"))
        .and_then(Value::as_str)
        == Some("local")
}

pub fn bundled_local_model_holds_gpu(config: &Map<String, Value>) -> bool {
    active_provider_is_local(config)
        && matches!(
            resolve_local_endpoint(config),
            LocalEndpointResolution::Bundled
        )
}

pub fn served_window_from_models_response(data: &Value, served_model_id: &str) -> Option<u32> {
    let models = data.get("data")?.as_array()?;
    let model = models.iter().find(|model| {
        model
            .as_object()
            .and_then(|model| model.get("id"))
            .and_then(Value::as_str)
            == Some(served_model_id)
    })?;
    model
        .as_object()?
        .get("max_model_len")
        .and_then(Value::as_u64)
        .and_then(|window| u32::try_from(window).ok())
}

/// The base URL for an address the owner entered, or `None` when it isn't an
/// `http` or `https` address with a host.
pub fn validate_and_normalize_endpoint_url(value: &str) -> Option<String> {
    let url = normalize_endpoint_url(value.trim());
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    (!rest.is_empty() && !rest.starts_with('/')).then_some(url)
}

/// Where a call to an endpoint goes.
#[derive(PartialEq, Eq)]
struct Destination<'a> {
    https: bool,
    user_info: Option<&'a str>,
    host: String,
    port: u16,
    path: &'a str,
}

fn destination(url: &str) -> Option<Destination<'_>> {
    let (https, rest) = match url.strip_prefix("https://") {
        Some(rest) => (true, rest),
        None => (false, url.strip_prefix("http://")?),
    };
    let (authority, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let (user_info, host_port) = match authority.rsplit_once('@') {
        Some((user_info, host_port)) => (Some(user_info), host_port),
        None => (None, authority),
    };
    // A bracketed IPv6 host has colons of its own.
    let port_at = host_port
        .rfind(':')
        .filter(|colon| host_port.rfind(']').is_none_or(|bracket| bracket < *colon));
    let (host, port) = match port_at {
        Some(colon) => (&host_port[..colon], host_port[colon + 1..].parse().ok()?),
        None => (host_port, if https { 443 } else { 80 }),
    };
    (!host.is_empty()).then(|| Destination {
        https,
        user_info,
        host: host.to_ascii_lowercase(),
        port,
        path,
    })
}

/// Whether two spellings of an endpoint's address send a call to the same place.
/// The case of the host and scheme doesn't matter, and neither does a default
/// port that is written out.
pub fn same_endpoint_destination(left: &str, right: &str) -> bool {
    let left = normalize_endpoint_url(left.trim());
    let right = normalize_endpoint_url(right.trim());
    match (destination(&left), destination(&right)) {
        (Some(left), Some(right)) => left == right,
        _ => left == right,
    }
}

/// The `host:port` an endpoint URL connects to, with the scheme's default port
/// when the URL names none.
pub fn endpoint_socket_target(url: &str) -> Option<String> {
    let url = normalize_endpoint_url(url.trim());
    let Destination { host, port, .. } = destination(&url)?;
    Some(format!("{host}:{port}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sha2::{Digest, Sha256};
    use solstone_core_brain::{build_active_brain_fingerprint, derive_active_brain_lane};

    use super::*;

    fn config(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    fn local_config(endpoint_url: Value, served_model_id: Value) -> Value {
        json!({
            "providers": {
                "active": {"provider": "local"},
                "local": {
                    "endpoint_url": endpoint_url,
                    "served_model_id": served_model_id,
                },
            },
        })
    }

    #[test]
    fn the_address_called_and_the_address_fingerprinted_are_one_address() {
        let endpoint = |url: &str| config(local_config(json!(url), json!("served")));
        let entered = endpoint("HTTPS://Models.Example/Team/v1/");
        let LocalEndpointResolution::Byo(called) = resolve_local_endpoint(&entered) else {
            panic!("an endpoint");
        };
        assert_eq!(called.base_url, "https://Models.Example/Team");
        let fingerprint = |config: &Map<String, Value>| {
            build_active_brain_fingerprint(config, &[7; 32], None, None)
                .unwrap()
                .expect("a fingerprint")
        };
        assert_eq!(
            fingerprint(&entered),
            fingerprint(&endpoint(&called.base_url))
        );
        assert_ne!(
            fingerprint(&entered),
            fingerprint(&endpoint("https://models.example/Other"))
        );
    }

    #[test]
    fn an_entered_address_needs_a_web_scheme_and_a_host() {
        for (entered, base_url) in [
            (" HTTPS://Models.Example/v1/ ", "https://Models.Example"),
            ("http://127.0.0.1:8080", "http://127.0.0.1:8080"),
        ] {
            assert_eq!(
                validate_and_normalize_endpoint_url(entered).as_deref(),
                Some(base_url)
            );
        }
        for entered in [
            "",
            "ftp://example.invalid",
            "https:///v1",
            "https://",
            "models.example",
        ] {
            assert_eq!(
                validate_and_normalize_endpoint_url(entered),
                None,
                "{entered}"
            );
        }
    }

    #[test]
    fn an_endpoint_url_names_the_host_and_port_it_connects_to() {
        for (url, target) in [
            (
                "https://bedrock-runtime.us-east-1.amazonaws.com/openai",
                Some("bedrock-runtime.us-east-1.amazonaws.com:443"),
            ),
            ("http://mybox.local:8000/v1", Some("mybox.local:8000")),
            ("http://127.0.0.1", Some("127.0.0.1:80")),
            ("http://[::1]:8080/x", Some("[::1]:8080")),
            ("https://[::1]", Some("[::1]:443")),
            ("https://user:pw@host.example/v1", Some("host.example:443")),
            ("HTTPS://host.example/v1", Some("host.example:443")),
            ("ftp://host.example", None),
            ("https:///v1", None),
        ] {
            assert_eq!(endpoint_socket_target(url).as_deref(), target, "{url}");
        }
    }

    #[test]
    fn incomplete_endpoint_configuration_resolves_to_bundled() {
        for (endpoint_url, served_model_id) in [
            (json!(""), json!("")),
            (json!("   "), json!("served")),
            (json!("https://endpoint"), json!("\t")),
        ] {
            let mut value = local_config(endpoint_url, served_model_id);
            value["services"] = json!({"confidential": {}});
            assert_eq!(
                resolve_local_endpoint(&config(value)),
                LocalEndpointResolution::Bundled
            );
        }
    }

    #[test]
    fn saved_confidential_and_saved_endpoint_are_separate_facts() {
        let endpoint = |url: Value, model: Value| json!({"local": {"endpoint_url": url, "served_model_id": model}});
        let saved = || endpoint(json!(" https://endpoint "), json!(" served "));
        for (name, value, provisioned, configured) in [
            ("nothing saved", json!({}), false, false),
            (
                "confidential alone",
                json!({"services": {"confidential": {"account_id": "a"}}}),
                true,
                false,
            ),
            (
                "an empty confidential object",
                json!({"services": {"confidential": {}}}),
                true,
                false,
            ),
            (
                "confidential that isn't an object",
                json!({"services": {"confidential": true}}),
                false,
                false,
            ),
            (
                "an endpoint alone",
                json!({"providers": saved()}),
                false,
                true,
            ),
            (
                "both",
                json!({"providers": saved(), "services": {"confidential": {}}}),
                true,
                true,
            ),
            (
                "a blank address beside confidential",
                json!({
                    "providers": endpoint(json!(" \t"), json!("served")),
                    "services": {"confidential": {}},
                }),
                true,
                false,
            ),
            (
                "empty fields",
                json!({"providers": endpoint(json!(""), json!(""))}),
                false,
                false,
            ),
            (
                "a blank model",
                json!({"providers": endpoint(json!("https://endpoint"), json!("\n"))}),
                false,
                false,
            ),
            (
                "a model that isn't text",
                json!({"providers": endpoint(json!("https://endpoint"), json!(1))}),
                false,
                false,
            ),
            (
                "a model with no address",
                json!({"providers": {"local": {"served_model_id": "served"}}}),
                false,
                false,
            ),
            (
                "an address with no model",
                json!({"providers": {"local": {"endpoint_url": "https://endpoint"}}}),
                false,
                false,
            ),
            (
                "an endpoint while another provider is active",
                json!({"providers": {
                    "active": {"provider": "anthropic", "model": "m"},
                    "local": {"endpoint_url": "https://endpoint", "served_model_id": "served"},
                }}),
                false,
                true,
            ),
        ] {
            let config = config(value);
            assert_eq!(confidential_provisioned(&config), provisioned, "{name}");
            assert_eq!(endpoint_configured(&config), configured, "{name}");
        }
    }

    #[test]
    fn served_window_requires_a_matching_model_and_integer_window() {
        for (data, expected) in [
            (
                json!({"data": [{"id": "served", "max_model_len": 4096}]}),
                Some(4096),
            ),
            (
                json!({"data": [{"id": "other", "max_model_len": 4096}]}),
                None,
            ),
            (
                json!({"data": [{"id": "served", "max_model_len": true}]}),
                None,
            ),
            (
                json!({"data": [{"id": "served", "max_model_len": "4096"}]}),
                None,
            ),
            (
                json!({"data": {"id": "served", "max_model_len": 4096}}),
                None,
            ),
        ] {
            assert_eq!(
                served_window_from_models_response(&data, "served"),
                expected
            );
        }
    }

    #[test]
    fn canonical_resolution_and_brain_lane_mapping_are_explicit() {
        #[derive(Debug, Clone, Copy)]
        enum ExpectedResolution {
            Bundled,
            Byo,
            Confidential,
        }

        let credential_fingerprint = format!("{:x}", Sha256::digest(b"credential"));
        let cases = vec![
            (
                "both empty",
                local_config(json!(""), json!("")),
                ExpectedResolution::Bundled,
                Some("bundled"),
            ),
            (
                "both set",
                local_config(json!("https://endpoint"), json!("served")),
                ExpectedResolution::Byo,
                Some("byo-endpoint"),
            ),
            (
                "whitespace only",
                local_config(json!(" \t "), json!("\n")),
                ExpectedResolution::Bundled,
                Some("bundled"),
            ),
            (
                "trailing slash",
                local_config(json!("https://endpoint/v1/"), json!("served")),
                ExpectedResolution::Byo,
                Some("byo-endpoint"),
            ),
            (
                "endpoint set and served model empty",
                local_config(json!("https://endpoint"), json!("")),
                ExpectedResolution::Bundled,
                None,
            ),
            (
                "endpoint empty and served model set",
                local_config(json!(""), json!("served")),
                ExpectedResolution::Bundled,
                None,
            ),
            (
                "matching confidential provenance",
                json!({
                    "providers": {
                        "active": {"provider": "local"},
                        "local": {
                            "endpoint_url": "https://endpoint/v1/",
                            "served_model_id": "served",
                            "credential": "credential",
                        },
                    },
                    "services": {"confidential": {
                        "endpoint_url": "https://endpoint",
                        "served_model_id": "served",
                        "credential_fingerprint_sha256": credential_fingerprint,
                    }},
                }),
                ExpectedResolution::Confidential,
                Some("spp"),
            ),
            (
                "mismatched confidential provenance",
                json!({
                    "providers": {
                        "active": {"provider": "local"},
                        "local": {
                            "endpoint_url": "https://endpoint",
                            "served_model_id": "served",
                            "credential": "credential",
                        },
                    },
                    "services": {"confidential": {
                        "endpoint_url": "https://other-endpoint",
                        "served_model_id": "served",
                        "credential_fingerprint_sha256": credential_fingerprint,
                    }},
                }),
                ExpectedResolution::Confidential,
                None,
            ),
            (
                "non-string endpoint URL",
                local_config(json!(42), json!("served")),
                ExpectedResolution::Bundled,
                None,
            ),
        ];

        for (name, value, expected_resolution, expected_brain_lane) in cases {
            let config = config(value);
            let resolution = resolve_local_endpoint(&config);
            match expected_resolution {
                ExpectedResolution::Bundled => {
                    assert_eq!(resolution, LocalEndpointResolution::Bundled, "{name}");
                }
                ExpectedResolution::Byo => match resolution {
                    LocalEndpointResolution::Byo(endpoint) => {
                        assert!(!endpoint.is_confidential, "{name}");
                        if name == "trailing slash" {
                            assert_eq!(endpoint.base_url, "https://endpoint", "{name}");
                        }
                    }
                    LocalEndpointResolution::Bundled => panic!("{name}: expected BYO"),
                },
                ExpectedResolution::Confidential => match resolution {
                    LocalEndpointResolution::Byo(endpoint) => {
                        assert!(endpoint.is_confidential, "{name}");
                    }
                    LocalEndpointResolution::Bundled => panic!("{name}: expected confidential BYO"),
                },
            }
            assert_eq!(
                derive_active_brain_lane(&config).lane.as_deref(),
                expected_brain_lane,
                "{name}"
            );
        }
    }
    #[test]
    fn endpoint_debug_redacts_populated_credential() {
        let endpoint = ByoEndpoint {
            base_url: "http://127.0.0.1:8080".into(),
            served_model_id: "model".into(),
            credential: Some("private-token-42".into()),
            is_confidential: false,
            is_bundled: true,
        };
        let debug = format!("{endpoint:?}");
        assert!(!debug.contains("private-token-42"));
        assert!(debug.contains("[redacted]"));
    }

    #[test]
    fn bundled_local_model_holds_gpu_cases() {
        let config_local_no_endpoint = config(json!({
            "providers": {
                "active": {"provider": "local"}
            }
        }));
        assert!(active_provider_is_local(&config_local_no_endpoint));
        assert!(bundled_local_model_holds_gpu(&config_local_no_endpoint));

        let config_local_byo = config(json!({
            "providers": {
                "active": {"provider": "local"},
                "local": {
                    "endpoint_url": "http://127.0.0.1:8080",
                    "served_model_id": "custom-model"
                }
            }
        }));
        assert!(active_provider_is_local(&config_local_byo));
        assert!(!bundled_local_model_holds_gpu(&config_local_byo));

        let config_cloud_bundled = config(json!({
            "providers": {
                "active": {"provider": "google"}
            }
        }));
        assert!(!active_provider_is_local(&config_cloud_bundled));
        assert!(!bundled_local_model_holds_gpu(&config_cloud_bundled));

        let config_empty = Map::new();
        assert!(!active_provider_is_local(&config_empty));
        assert!(!bundled_local_model_holds_gpu(&config_empty));

        let confidential_bundled = config(json!({
            "providers": { "active": {"provider": "local"} },
            "services": { "confidential": {} }
        }));
        assert!(bundled_local_model_holds_gpu(&confidential_bundled));
        let confidential_byo = config(json!({
            "providers": {
                "active": {"provider": "local"},
                "local": {
                    "endpoint_url": "http://127.0.0.1:8080",
                    "served_model_id": "custom-model"
                }
            },
            "services": { "confidential": {} }
        }));
        assert!(!bundled_local_model_holds_gpu(&confidential_byo));
    }

    #[test]
    fn bundled_local_model_holds_gpu_cloud_provider_launchable_does_not_hold() {
        let config_cloud_bundled = config(json!({
            "providers": {
                "active": {"provider": "google"}
            }
        }));
        assert!(!bundled_local_model_holds_gpu(&config_cloud_bundled));
    }

    #[test]
    fn bundled_local_model_holds_gpu_present_config_without_active_provider_does_not_hold() {
        let config_present_no_provider = config(json!({
            "providers": {
                "active": {}
            }
        }));
        assert_eq!(
            resolve_local_endpoint(&config_present_no_provider),
            LocalEndpointResolution::Bundled
        );
        assert!(!active_provider_is_local(&config_present_no_provider));
        assert!(!bundled_local_model_holds_gpu(&config_present_no_provider));
    }
}
