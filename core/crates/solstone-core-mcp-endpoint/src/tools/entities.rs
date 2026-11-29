// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::Deserialize;
use serde_json::Value;

use super::{
    MAX_FACET_BYTES, MAX_OPAQUE_REFERENCE_BYTES, ToolError, normalize_day,
    optional_string_within_limit, search::MAX_LIMIT,
};

pub(crate) struct ValidatedListEntities {
    pub(crate) facet_id: Option<String>,
    pub(crate) day_to: Option<String>,
    pub(crate) limit: usize,
    pub(crate) cursor: Option<String>,
}

pub(crate) struct ValidatedGetEntity {
    pub(crate) reference: String,
    pub(crate) day_to: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListParams {
    #[serde(default)]
    facet: Option<String>,
    #[serde(default)]
    day_to: Option<String>,
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GetParams {
    reference: String,
    #[serde(default)]
    day_to: Option<String>,
}

const fn default_limit() -> usize {
    100
}

pub(crate) fn parse_optional_day_to(value: Option<&Value>) -> Result<Option<String>, ToolError> {
    let Some(value) = value else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let day = value.as_str().ok_or(ToolError::InvalidInput)?.to_owned();
    normalize_day(Some(day))
}

pub(crate) fn validate_list(params: Option<&Value>) -> Result<ValidatedListEntities, ToolError> {
    let params = params.cloned().unwrap_or_else(|| serde_json::json!({}));
    let params =
        serde_json::from_value::<ListParams>(params).map_err(|_| ToolError::InvalidInput)?;
    if !(1..=MAX_LIMIT).contains(&params.limit) {
        return Err(ToolError::InvalidInput);
    }
    if !optional_string_within_limit(&params.facet, MAX_FACET_BYTES) {
        return Err(ToolError::InvalidInput);
    }
    let day_to = normalize_day(params.day_to)?;
    if params
        .cursor
        .as_ref()
        .is_some_and(|value| value.is_empty() || value.len() > MAX_OPAQUE_REFERENCE_BYTES)
    {
        return Err(ToolError::InvalidInput);
    }
    Ok(ValidatedListEntities {
        facet_id: params.facet,
        day_to,
        limit: params.limit,
        cursor: params.cursor,
    })
}

pub(crate) fn validate_get(params: Option<&Value>) -> Result<ValidatedGetEntity, ToolError> {
    let params = params.cloned().ok_or(ToolError::InvalidInput)?;
    let params =
        serde_json::from_value::<GetParams>(params).map_err(|_| ToolError::InvalidInput)?;
    if params.reference.is_empty() || params.reference.len() > MAX_OPAQUE_REFERENCE_BYTES {
        return Err(ToolError::InvalidInput);
    }
    let day_to = normalize_day(params.day_to)?;
    Ok(ValidatedGetEntity {
        reference: params.reference,
        day_to,
    })
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn entities_validators_normalize_optional_day_to_and_reject_bad_values() {
        assert_eq!(validate_list(None).unwrap().day_to, None);
        assert_eq!(
            validate_list(Some(&json!({"day_to": null})))
                .unwrap()
                .day_to,
            None
        );
        assert_eq!(
            validate_list(Some(&json!({"day_to": "2025-07-06"})))
                .unwrap()
                .day_to
                .as_deref(),
            Some("20250706")
        );
        assert_eq!(
            validate_list(Some(&json!({"day_to": "20250706"})))
                .unwrap()
                .day_to
                .as_deref(),
            Some("20250706")
        );
        assert_eq!(
            validate_get(Some(&json!({"reference": "ref-1"})))
                .unwrap()
                .day_to,
            None
        );
        assert_eq!(
            validate_get(Some(&json!({"reference": "ref-1", "day_to": "2025-07-06"})))
                .unwrap()
                .day_to
                .as_deref(),
            Some("20250706")
        );
        assert_eq!(parse_optional_day_to(None), Ok(None));
        assert_eq!(parse_optional_day_to(Some(&Value::Null)), Ok(None));
        assert_eq!(
            parse_optional_day_to(Some(&json!("2025-07-06"))),
            Ok(Some("20250706".to_owned()))
        );
        for bad in [
            json!({"day_to": ""}),
            json!({"day_to": "2025-02-30"}),
            json!({"day_to": "yesterday"}),
            json!({"day_to": 20250706}),
            json!({"day_to": "20250706", "extra": true}),
        ] {
            assert!(validate_list(Some(&bad)).is_err(), "{bad}");
        }
        for bad in [
            json!({"reference": "ref-1", "day_to": ""}),
            json!({"reference": "ref-1", "day_to": "2025-02-30"}),
            json!({"reference": "ref-1", "day_to": 20250706}),
            json!({"reference": "ref-1", "day_to": "20250706", "extra": true}),
        ] {
            assert!(validate_get(Some(&bad)).is_err(), "{bad}");
        }
        for bad_val in [json!(""), json!("2025-02-30"), json!(20250706), json!(true)] {
            assert!(parse_optional_day_to(Some(&bad_val)).is_err(), "{bad_val}");
        }
    }
}
