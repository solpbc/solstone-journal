// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::Deserialize;
use serde_json::Value;

use super::{
    MAX_FACET_BYTES, MAX_OPAQUE_REFERENCE_BYTES, ToolError, normalize_day,
    optional_string_within_limit, search::MAX_LIMIT,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum EntityNotesOrder {
    Oldest,
    #[default]
    Newest,
}

impl EntityNotesOrder {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Oldest => "oldest",
            Self::Newest => "newest",
        }
    }

    pub(crate) fn parse(raw: &str) -> Result<Self, ToolError> {
        match raw {
            "oldest" => Ok(Self::Oldest),
            "newest" => Ok(Self::Newest),
            _ => Err(ToolError::InvalidInput),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct EntityBatchOptions {
    pub(crate) include_photo: bool,
    pub(crate) all_facets: bool,
    pub(crate) notes_order: EntityNotesOrder,
}

impl Default for EntityBatchOptions {
    fn default() -> Self {
        Self {
            include_photo: true,
            all_facets: false,
            notes_order: EntityNotesOrder::default(),
        }
    }
}

pub(crate) struct ValidatedListEntities {
    pub(crate) facet_id: Option<String>,
    pub(crate) day_to: Option<String>,
    pub(crate) query: Option<String>,
    pub(crate) include_summary: bool,
    pub(crate) limit: usize,
    pub(crate) cursor: Option<String>,
}

pub(crate) struct ValidatedGetEntity {
    pub(crate) reference: String,
    pub(crate) day_to: Option<String>,
    pub(crate) include_photo: bool,
    pub(crate) all_facets: bool,
    pub(crate) notes_order: EntityNotesOrder,
    pub(crate) cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListParams {
    #[serde(default)]
    facet: Option<String>,
    #[serde(default)]
    day_to: Option<String>,
    #[serde(default)]
    query: Option<String>,
    #[serde(default)]
    include_summary: bool,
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
    #[serde(default = "default_true")]
    include_photo: bool,
    #[serde(default)]
    all_facets: bool,
    #[serde(default)]
    notes_order: Option<String>,
    #[serde(default)]
    cursor: Option<String>,
}

const fn default_limit() -> usize {
    100
}

const fn default_true() -> bool {
    true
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

pub(crate) fn parse_optional_bool(value: Option<&Value>, default: bool) -> Result<bool, ToolError> {
    let Some(value) = value else {
        return Ok(default);
    };
    if value.is_null() {
        return Ok(default);
    }
    value.as_bool().ok_or(ToolError::InvalidInput)
}

pub(crate) fn parse_optional_notes_order(
    value: Option<&Value>,
) -> Result<EntityNotesOrder, ToolError> {
    let Some(value) = value else {
        return Ok(EntityNotesOrder::default());
    };
    if value.is_null() {
        return Ok(EntityNotesOrder::default());
    }
    let raw = value.as_str().ok_or(ToolError::InvalidInput)?;
    EntityNotesOrder::parse(raw)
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
    if !optional_string_within_limit(&params.query, MAX_FACET_BYTES) {
        return Err(ToolError::InvalidInput);
    }
    let query = match params.query {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(ToolError::InvalidInput);
            }
            Some(trimmed.to_owned())
        }
        None => None,
    };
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
        query,
        include_summary: params.include_summary,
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
    let notes_order = match params.notes_order.as_deref() {
        Some(raw) => EntityNotesOrder::parse(raw)?,
        None => EntityNotesOrder::default(),
    };
    if params
        .cursor
        .as_ref()
        .is_some_and(|value| value.is_empty() || value.len() > MAX_OPAQUE_REFERENCE_BYTES)
    {
        return Err(ToolError::InvalidInput);
    }
    Ok(ValidatedGetEntity {
        reference: params.reference,
        day_to,
        include_photo: params.include_photo,
        all_facets: params.all_facets,
        notes_order,
        cursor: params.cursor,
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

    #[test]
    fn entities_validators_parse_summary_photo_all_facets_order_and_cursor() {
        let default_list = validate_list(None).unwrap();
        assert!(!default_list.include_summary);
        let summary_list = validate_list(Some(&json!({"include_summary": true}))).unwrap();
        assert!(summary_list.include_summary);
        assert!(validate_list(Some(&json!({"include_summary": "yes"}))).is_err());

        assert_eq!(default_list.query, None);
        assert_eq!(
            validate_list(Some(&json!({"query": null}))).unwrap().query,
            None
        );
        assert_eq!(
            validate_list(Some(&json!({"query": "  Alice  "})))
                .unwrap()
                .query
                .as_deref(),
            Some("Alice")
        );
        let exact_max = "a".repeat(MAX_FACET_BYTES);
        assert_eq!(
            validate_list(Some(&json!({"query": exact_max})))
                .unwrap()
                .query
                .as_deref(),
            Some(exact_max.as_str())
        );
        let padded_over = format!(" {} ", "a".repeat(MAX_FACET_BYTES));
        let over_max = "a".repeat(MAX_FACET_BYTES + 1);
        for bad in [
            json!({"query": ""}),
            json!({"query": "   \t\n "}),
            json!({"query": over_max}),
            json!({"query": padded_over}),
            json!({"query": 42}),
            json!({"query": true}),
        ] {
            assert!(validate_list(Some(&bad)).is_err(), "{bad}");
        }

        let default_get = validate_get(Some(&json!({"reference": "ref-1"}))).unwrap();
        assert!(default_get.include_photo);
        assert!(!default_get.all_facets);
        assert_eq!(default_get.notes_order, EntityNotesOrder::Newest);
        assert_eq!(default_get.cursor, None);

        let custom_get = validate_get(Some(&json!({
            "reference": "ref-1",
            "include_photo": false,
            "all_facets": true,
            "notes_order": "oldest",
            "cursor": "cur-1",
        })))
        .unwrap();
        assert!(!custom_get.include_photo);
        assert!(custom_get.all_facets);
        assert_eq!(custom_get.notes_order, EntityNotesOrder::Oldest);
        assert_eq!(custom_get.cursor.as_deref(), Some("cur-1"));

        assert_eq!(
            validate_get(Some(&json!({"reference": "ref-1", "notes_order": null})))
                .unwrap()
                .notes_order,
            EntityNotesOrder::Newest
        );
        for bad in [
            json!({"reference": "ref-1", "include_photo": "false"}),
            json!({"reference": "ref-1", "all_facets": 1}),
            json!({"reference": "ref-1", "notes_order": "recent"}),
            json!({"reference": "ref-1", "notes_order": ""}),
            json!({"reference": "ref-1", "cursor": ""}),
        ] {
            assert!(validate_get(Some(&bad)).is_err(), "{bad}");
        }

        assert_eq!(parse_optional_bool(None, true), Ok(true));
        assert_eq!(parse_optional_bool(Some(&Value::Null), false), Ok(false));
        assert_eq!(parse_optional_bool(Some(&json!(false)), true), Ok(false));
        assert!(parse_optional_bool(Some(&json!("true")), false).is_err());

        assert_eq!(
            parse_optional_notes_order(None),
            Ok(EntityNotesOrder::Newest)
        );
        assert_eq!(
            parse_optional_notes_order(Some(&Value::Null)),
            Ok(EntityNotesOrder::Newest)
        );
        assert_eq!(
            parse_optional_notes_order(Some(&json!("oldest"))),
            Ok(EntityNotesOrder::Oldest)
        );
        assert_eq!(
            parse_optional_notes_order(Some(&json!("newest"))),
            Ok(EntityNotesOrder::Newest)
        );
        assert!(parse_optional_notes_order(Some(&json!("desc"))).is_err());
    }
}
