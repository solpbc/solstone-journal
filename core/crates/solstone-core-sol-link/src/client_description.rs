// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Linked-device description messages and the record kept for each device.
//!
//! A paired app, or the journal on the other end, updates on its own schedule
//! and may be newer than this one. Every type here reads past a field it does
//! not know instead of refusing the whole message; the fields it does know
//! are checked exactly as before. A message field this version does not know
//! is not stored. A stored record's own unknown fields were written by a later
//! version of this journal and are written back as read.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[cfg(feature = "host")]
use crate::ledger::ClientEntry;

/// Reported device metadata from client self-publication.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReportedDescription {
    #[serde(deserialize_with = "required_nullable_string")]
    pub name: Option<String>,
    #[serde(deserialize_with = "required_nullable_string")]
    pub platform: Option<String>,
    #[serde(deserialize_with = "required_nullable_string")]
    pub device_type: Option<String>,
    #[serde(deserialize_with = "required_nullable_string")]
    pub app_id: Option<String>,
    #[serde(deserialize_with = "required_nullable_string")]
    pub app_version: Option<String>,
}

/// Journal-local stored linked-device description record.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredClientDescription {
    pub protocol_version: u32,
    pub revision: u64,
    #[serde(deserialize_with = "required_nullable_reported")]
    pub reported: Option<ReportedDescription>,
    #[serde(deserialize_with = "required_nullable_string")]
    pub owner_label: Option<String>,
    #[serde(deserialize_with = "required_nullable_string")]
    pub updated_at: Option<String>,
    /// Fields a later version wrote. Never interpreted; written back as read.
    #[serde(flatten)]
    pub(crate) extra: BTreeMap<String, serde_json::Value>,
}

impl StoredClientDescription {
    #[must_use]
    pub fn initial() -> Self {
        Self {
            protocol_version: 1,
            revision: 0,
            reported: None,
            owner_label: None,
            updated_at: None,
            extra: BTreeMap::new(),
        }
    }
}

/// Journal identity metadata attached to client description responses.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct JournalIdentityMeta {
    #[serde(deserialize_with = "required_nullable_string")]
    pub name: Option<String>,
    pub version: String,
}

/// HTTP response payload for GET/PUT /api/clients/self and PATCH /api/clients/{cid}/label.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClientDescriptionResponse {
    pub protocol_version: u32,
    pub revision: u64,
    #[serde(deserialize_with = "required_nullable_reported")]
    pub reported: Option<ReportedDescription>,
    #[serde(deserialize_with = "required_nullable_string")]
    pub owner_label: Option<String>,
    pub display_label: String,
    #[serde(deserialize_with = "required_nullable_string")]
    pub updated_at: Option<String>,
    pub journal: JournalIdentityMeta,
}

/// HTTP request payload for PUT /api/clients/self.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PutSelfDescriptionRequest {
    pub protocol_version: u32,
    pub expected_revision: u64,
    #[serde(deserialize_with = "required_reported")]
    pub reported: Option<ReportedDescription>,
}

/// HTTP request payload for PATCH /api/clients/{cid}/label.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PatchClientLabelRequest {
    #[serde(deserialize_with = "required_nullable_string")]
    pub label: Option<String>,
}

fn required_nullable_string<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(deserializer)
}

fn required_nullable_reported<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<ReportedDescription>, D::Error> {
    Option::<ReportedDescription>::deserialize(deserializer)
}

fn required_reported<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<ReportedDescription>, D::Error> {
    ReportedDescription::deserialize(deserializer).map(Some)
}

/// Validate and sanitize a descriptive string field.
pub fn sanitize_string(
    value: Option<String>,
    max_bytes: usize,
) -> Result<Option<String>, &'static str> {
    match value {
        None => Ok(None),
        Some(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().any(char::is_control) {
                return Err("string contains control characters");
            }
            if trimmed.len() > max_bytes {
                return Err("string exceeds maximum byte limit");
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

/// Sanitize all fields in a ReportedDescription.
pub fn sanitize_reported(
    reported: ReportedDescription,
) -> Result<ReportedDescription, &'static str> {
    Ok(ReportedDescription {
        name: sanitize_string(reported.name, 80)?,
        platform: sanitize_string(reported.platform, 64)?,
        device_type: sanitize_string(reported.device_type, 64)?,
        app_id: sanitize_string(reported.app_id, 64)?,
        app_version: sanitize_string(reported.app_version, 64)?,
    })
}

/// Strip an optional `sha256:` prefix (case-insensitively) and take up to `len`
/// ASCII characters for compact display or URL slugs.
#[must_use]
pub fn cid_short_prefix(cid: &str, len: usize) -> String {
    let trimmed = cid.trim();
    let stripped = if trimmed
        .as_bytes()
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"sha256:"))
    {
        trimmed.get(7..).unwrap_or(trimmed)
    } else {
        trimmed
    };
    stripped.chars().take(len).collect()
}

/// 6-character disambiguation suffix for colliding paired-device names.
#[must_use]
pub fn cid_short_6(cid: &str) -> String {
    cid_short_prefix(cid, 6)
}

/// 16-character URL-safe hex slug for `/app/network/devices/{cid_short}`.
#[must_use]
pub fn cid_short_16(cid: &str) -> String {
    cid_short_prefix(cid, 16)
}

/// Compute the effective display label following precedence:
/// 1. owner_label if present and non-empty (no ordinal)
/// 2. reported.name if present and non-empty (no ordinal)
/// 3. ClientEntry pairing fallback (including ordinal)
#[cfg(feature = "host")]
#[must_use]
pub fn current_display_label(
    entry: &ClientEntry,
    stored: Option<&StoredClientDescription>,
) -> String {
    if let Some(owner) = stored
        .and_then(|s| s.owner_label.as_deref())
        .filter(|s| !s.is_empty())
    {
        return owner.to_owned();
    }
    if let Some(reported_name) = stored
        .and_then(|s| s.reported.as_ref())
        .and_then(|r| r.name.as_deref())
        .filter(|s| !s.is_empty())
    {
        return reported_name.to_owned();
    }
    entry.display_label()
}

/// Compute canonical server-side disambiguated labels across all paired devices.
///
/// Precedence per device is `owner_label` -> `reported.name` -> ledger fallback
/// -> `unnamed_fallback` (when trimmed base is empty). Collisions are counted
/// case-insensitively across all entries in `entries`; whenever two or more
/// entries share a non-empty display base, each colliding entry gets ` (cid6)`.
/// When `unnamed_fallback` is empty, unnamed devices stay `""` (never `" (cid6)"`).
#[cfg(feature = "host")]
#[must_use]
pub fn disambiguated_labels(
    entries: &[ClientEntry],
    descriptions: &BTreeMap<String, StoredClientDescription>,
    unnamed_fallback: &str,
) -> BTreeMap<String, String> {
    let fallback = unnamed_fallback.trim();
    let bases: Vec<(&str, String)> = entries
        .iter()
        .map(|entry| {
            let raw = current_display_label(entry, descriptions.get(&entry.fingerprint));
            let trimmed = raw.trim();
            let base = if trimmed.is_empty() {
                fallback.to_owned()
            } else {
                trimmed.to_owned()
            };
            (entry.fingerprint.as_str(), base)
        })
        .collect();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for (_, base) in &bases {
        if !base.is_empty() {
            *counts.entry(base.to_lowercase()).or_insert(0) += 1;
        }
    }
    let mut out = BTreeMap::new();
    for (cid, base) in bases {
        let label =
            if !base.is_empty() && counts.get(&base.to_lowercase()).copied().unwrap_or(0) > 1 {
                let short = cid_short_6(cid);
                if short.is_empty() {
                    base
                } else {
                    format!("{base} ({short})")
                }
            } else {
                base
            };
        out.insert(cid.to_owned(), label);
    }
    out
}

/// Like [`disambiguated_labels`], but keeps truly unnamed devices (`None`) out
/// of display-fallback quoting (used by push/security notices so unnamed apps
/// take the unnamed template rather than quoting `"an unnamed device"`).
#[cfg(feature = "host")]
#[must_use]
pub fn raw_disambiguated_labels(
    entries: &[ClientEntry],
    descriptions: &BTreeMap<String, StoredClientDescription>,
) -> BTreeMap<String, Option<String>> {
    disambiguated_labels(entries, descriptions, "")
        .into_iter()
        .map(|(cid, label)| (cid, (!label.is_empty()).then_some(label)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_sanitization_rules() {
        assert_eq!(sanitize_string(None, 80).unwrap(), None);
        assert_eq!(sanitize_string(Some("".into()), 80).unwrap(), None);
        assert_eq!(sanitize_string(Some("   ".into()), 80).unwrap(), None);
        assert_eq!(
            sanitize_string(Some("  MacBook Pro  ".into()), 80).unwrap(),
            Some("MacBook Pro".into())
        );
        assert!(sanitize_string(Some("bad\nstring".into()), 80).is_err());
        assert!(sanitize_string(Some("bad\x1fstring".into()), 80).is_err());
        assert!(sanitize_string(Some("a".repeat(81)), 80).is_err());
        assert_eq!(
            sanitize_string(Some("a".repeat(80)), 80).unwrap(),
            Some("a".repeat(80))
        );
    }

    #[test]
    fn reported_sanitization_rules() {
        let raw = ReportedDescription {
            name: Some("  My Phone  ".into()),
            platform: Some(" iOS ".into()),
            device_type: Some("phone".into()),
            app_id: Some("solstone".into()),
            app_version: Some("1.0.0".into()),
        };
        let sanitized = sanitize_reported(raw).unwrap();
        assert_eq!(sanitized.name.as_deref(), Some("My Phone"));
        assert_eq!(sanitized.platform.as_deref(), Some("iOS"));
        assert_eq!(sanitized.device_type.as_deref(), Some("phone"));
        assert_eq!(sanitized.app_id.as_deref(), Some("solstone"));
        assert_eq!(sanitized.app_version.as_deref(), Some("1.0.0"));
    }

    #[test]
    fn messages_from_a_newer_peer_are_read_past_their_unknown_fields() {
        let put: PutSelfDescriptionRequest = serde_json::from_str(
            r#"{"protocol_version":1,"expected_revision":3,"later":true,
                "reported":{"name":"Phone","platform":"ios","device_type":null,
                            "app_id":null,"app_version":"9.0","later":{"a":1}}}"#,
        )
        .unwrap();
        assert_eq!((put.protocol_version, put.expected_revision), (1, 3));
        let reported = put.reported.unwrap();
        assert_eq!(reported.name.as_deref(), Some("Phone"));
        assert_eq!(reported.platform.as_deref(), Some("ios"));
        assert_eq!(reported.app_version.as_deref(), Some("9.0"));
        // What is written carries only the fields this version knows.
        assert!(
            serde_json::to_value(&reported)
                .unwrap()
                .get("later")
                .is_none()
        );

        let patch: PatchClientLabelRequest =
            serde_json::from_str(r#"{"label":"Desk","later":1}"#).unwrap();
        assert_eq!(patch.label.as_deref(), Some("Desk"));

        let response: ClientDescriptionResponse = serde_json::from_str(
            r#"{"protocol_version":1,"revision":2,"reported":null,"owner_label":"Desk",
                "display_label":"Desk","updated_at":null,"later":[1],
                "journal":{"name":null,"version":"1.2.3","later":"x"}}"#,
        )
        .unwrap();
        assert_eq!(response.revision, 2);
        assert_eq!(response.owner_label.as_deref(), Some("Desk"));
        assert_eq!(response.journal.version, "1.2.3");

        // A known field that is missing or of the wrong type still refuses.
        for refused in [
            r#"{"protocol_version":1,"expected_revision":0,"later":true}"#,
            r#"{"protocol_version":1,"expected_revision":0,"reported":null}"#,
            r#"{"protocol_version":"1","expected_revision":0,"reported":{"name":null,"platform":null,"device_type":null,"app_id":null,"app_version":null}}"#,
            r#"{"protocol_version":1,"expected_revision":0,"reported":{"name":null,"later":1}}"#,
        ] {
            assert!(
                serde_json::from_str::<PutSelfDescriptionRequest>(refused).is_err(),
                "{refused}"
            );
        }
        assert!(serde_json::from_str::<PatchClientLabelRequest>(r#"{"later":1}"#).is_err());
    }

    #[test]
    fn cid_short_helpers_strip_sha256_case_insensitively() {
        assert_eq!(cid_short_6("sha256:afbd61c6acd11584"), "afbd61");
        assert_eq!(cid_short_6("SHA256:92c4e190b7714a2f"), "92c4e1");
        assert_eq!(
            cid_short_16("sha256:afbd61c6acd11584aaaa"),
            "afbd61c6acd11584"
        );
        assert_eq!(cid_short_6("short"), "short");
        assert_eq!(cid_short_6("🔥🔥"), "🔥🔥");
        assert_eq!(cid_short_6("🔥🔥🔥"), "🔥🔥🔥");
    }

    #[cfg(feature = "host")]
    #[test]
    fn disambiguated_labels_resolve_case_insensitive_collisions_and_preserve_raw_unnamed() {
        use crate::ledger::ClientRole;

        let e1 = ClientEntry::new(
            "sha256:afbd610000000000000000000000000000000000000000000000000000000001",
            "studio",
            "2026-07-29T00:00:00Z",
            "i1",
            ClientRole::Roleless,
        );
        let e2 = ClientEntry::new(
            "sha256:7c10e40000000000000000000000000000000000000000000000000000000002",
            "Studio",
            "2026-06-01T00:00:00Z",
            "i2",
            ClientRole::Roleless,
        );
        let e3 = ClientEntry::new(
            "sha256:92c4e10000000000000000000000000000000000000000000000000000000003",
            "p2p",
            "2026-11-12T00:00:00Z",
            "i3",
            ClientRole::Roleless,
        );
        let e4 = ClientEntry::new(
            "sha256:44b8020000000000000000000000000000000000000000000000000000000004",
            "   ",
            "2026-11-13T00:00:00Z",
            "i4",
            ClientRole::Roleless,
        );
        let e5 = ClientEntry::new(
            "sha256:55c9030000000000000000000000000000000000000000000000000000000005",
            "",
            "2026-11-14T00:00:00Z",
            "i5",
            ClientRole::Roleless,
        );
        let entries = vec![e1.clone(), e2.clone(), e3.clone(), e4.clone(), e5.clone()];
        let mut descs = BTreeMap::new();

        let ui = disambiguated_labels(&entries, &descs, "an unnamed device");
        assert_eq!(ui[&e1.fingerprint], "studio (afbd61)");
        assert_eq!(ui[&e2.fingerprint], "Studio (7c10e4)");
        assert_eq!(ui[&e3.fingerprint], "p2p");
        assert_eq!(ui[&e4.fingerprint], "an unnamed device (44b802)");
        assert_eq!(ui[&e5.fingerprint], "an unnamed device (55c903)");

        let raw = raw_disambiguated_labels(&entries, &descs);
        assert_eq!(raw[&e1.fingerprint].as_deref(), Some("studio (afbd61)"));
        assert_eq!(raw[&e4.fingerprint], None);
        assert_eq!(raw[&e5.fingerprint], None);

        // Renaming e1 resolves the collision on both e1 and e2.
        let mut renamed = StoredClientDescription::initial();
        renamed.owner_label = Some("build box".into());
        descs.insert(e1.fingerprint.clone(), renamed);
        let after = disambiguated_labels(&entries, &descs, "an unnamed device");
        assert_eq!(after[&e1.fingerprint], "build box");
        assert_eq!(after[&e2.fingerprint], "Studio");
    }
}
