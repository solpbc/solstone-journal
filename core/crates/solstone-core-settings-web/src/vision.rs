// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::PathBuf;

use axum::{body::Bytes, response::Response};
use serde_json::{Map, Value, json};
use solstone_core_convey_http::window_catalog::{strings, text};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockError, LockOptions, mutate_journal_config, object_at,
};

use crate::{
    http::{
        config_busy, invalid_config_value, json_response, missing_request_body,
        settings_operation_failed,
    },
    request_body::{JsonBody, json_body},
};

pub async fn get(locale: &str, journal_root: PathBuf) -> Response {
    let config = solstone_core_journal_config::read_journal_config(&journal_root)
        .expect("session gate handled corrupt config")
        .config
        .unwrap_or_default();
    let describe = config.get("describe").and_then(Value::as_object);
    let registry = solstone_core_describe_categories::category_registry();
    let mut defaults = Map::new();
    for (name, metadata) in registry.as_object().expect("category registry") {
        let extraction = category_default_extraction(
            name,
            metadata
                .get("extraction")
                .and_then(Value::as_str)
                .unwrap_or(""),
        );
        defaults.insert(name.clone(), json!({
            "label": category_label(locale, name, metadata),
            "group": metadata
                .get("group")
                .and_then(Value::as_str)
                .map(str::to_lowercase)
                .unwrap_or_else(|| "screen analysis".to_owned()),
            "extraction": extraction,
            "importance": metadata.get("importance").cloned().unwrap_or_else(|| json!("normal")),
        }));
    }
    json_response(json!({
        "max_extractions": describe.and_then(|value| value.get("max_extractions")).cloned().unwrap_or(json!(20)),
        "redact": describe.and_then(|value| value.get("redact")).cloned().unwrap_or(json!([])),
        "categories": describe.and_then(|value| value.get("categories")).cloned().unwrap_or(json!({})),
        "category_defaults": defaults,
    }))
}

fn category_default_extraction(name: &str, raw: &str) -> String {
    match name {
        "media" => {
            "keep one frame only; video playback doesn't benefit from reading text".to_owned()
        }
        "productivity" => "extract when a different app or service is shown".to_owned(),
        "social" => "extract when the platform, feed context, or visible thread changes".to_owned(),
        "terminal" => {
            "extract when showing distinctly different content (code diffs, logs, or documentation)"
                .to_owned()
        }
        _ => {
            let mut chars = raw.chars();
            match chars.next() {
                Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

fn category_label(locale: &str, name: &str, metadata: &Value) -> Value {
    solstone_core_convey_http::window_catalog::screen_category_label(locale, name)
        .map(Value::String)
        .or_else(|| metadata.get("label").cloned())
        .unwrap_or_else(|| json!(name))
}

const MAX_REDACT_RULES: usize = 50;
const TOO_MANY_RULES: &str =
    "journal.window.settings.vision.detail.redact.may.contain.at.most.rules";
const RULE_UNFIT: &str =
    "journal.window.settings.vision.detail.each.redact.rule.must.be.characters";
const RULES_NOT_A_LIST: &str = "journal.window.settings.vision.detail.redact.must.be.a.list.of";

// Characters, not bytes, so a rule can be as long in any script.
fn redact_rule_fits(rule: &str) -> bool {
    rule.chars().count() <= 200
}

/// One rule added (`to`), taken out (`from`), or changed (both).
struct RedactChange<'a> {
    from: Option<&'a str>,
    to: Option<&'a str>,
}

impl<'a> RedactChange<'a> {
    fn read(sent: &'a Value) -> Option<Self> {
        let side = |name| match sent.get(name)? {
            Value::Null => Some(None),
            Value::String(rule) => Some(Some(rule.as_str())),
            _ => None,
        };
        let change = Self {
            from: side("from")?,
            to: side("to")?,
        };
        let fits = change.to.map_or(change.from.is_some(), |rule| {
            !rule.trim().is_empty() && redact_rule_fits(rule)
        });
        fits.then_some(change)
    }

    /// The list on disk with this change made, or why it can't be. Made twice,
    /// it changes nothing more. `to` is in it even when `from` has gone: a rule
    /// too many is better than one that was typed and lost.
    fn make(&self, held: Option<&Value>) -> Result<Vec<Value>, &'static str> {
        let rules = match held {
            None | Some(Value::Null) => &[][..],
            Some(Value::Array(rules)) => rules,
            Some(_) => return Err(RULES_NOT_A_LIST),
        };
        let at = |side: Option<&str>| {
            rules
                .iter()
                .position(|rule| side.is_some() && rule.as_str() == side)
        };
        let stays = |rule: &&Value| {
            rule.as_str()
                .is_none_or(|rule| Some(rule) != self.from && Some(rule) != self.to)
        };
        let mut made: Vec<Value> = rules.iter().filter(stays).cloned().collect();
        if let Some(to) = self.to {
            let place = at(self.from).or_else(|| at(self.to)).unwrap_or(rules.len());
            made.insert(rules[..place].iter().filter(stays).count(), Value::from(to));
        }
        if made.len() > MAX_REDACT_RULES && made.len() > rules.len() {
            return Err(TOO_MANY_RULES);
        }
        Ok(made)
    }
}

/// A category's entry with only the halves sent changed, or null once nothing is
/// left in it. A half sent as null goes back to its default.
fn changed_category(held: Option<&Value>, sent: &Value) -> Value {
    let mut entry = held.and_then(Value::as_object).cloned().unwrap_or_default();
    for (half, value) in sent.as_object().into_iter().flatten() {
        if value.is_null() {
            entry.remove(half);
        } else {
            entry.insert(half.clone(), value.clone());
        }
    }
    if entry.is_empty() {
        Value::Null
    } else {
        Value::Object(entry)
    }
}

pub async fn update(
    locale: &str,
    journal_root: PathBuf,
    lock_options: LockOptions,
    body: Bytes,
) -> Response {
    let JsonBody::Value(Value::Object(request)) = json_body(body) else {
        return missing_request_body(locale);
    };
    if request.is_empty() {
        return missing_request_body(locale);
    }
    if let Some(value) = request.get("max_extractions")
        && (!value.is_i64()
            || value
                .as_i64()
                .is_none_or(|value| !(5..=100).contains(&value)))
    {
        return invalid_config_value(
            locale,
            text(
                locale,
                "journal.window.settings.vision.detail.max.extractions.must.be.an.integer",
            ),
        );
    }
    let redact = match request.get("redact") {
        Some(Value::Array(values))
            if values.len() <= MAX_REDACT_RULES
                && values
                    .iter()
                    .all(|value| value.as_str().is_some_and(redact_rule_fits)) =>
        {
            Some(
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
                    .map(|value| Value::String(value.to_owned()))
                    .collect::<Vec<_>>(),
            )
        }
        Some(Value::Array(values)) if values.len() > MAX_REDACT_RULES => {
            return invalid_config_value(locale, text(locale, TOO_MANY_RULES));
        }
        Some(Value::Array(_)) => return invalid_config_value(locale, text(locale, RULE_UNFIT)),
        Some(_) => return invalid_config_value(locale, text(locale, RULES_NOT_A_LIST)),
        None => None,
    };
    let redact_change = match request.get("redact_change").map(RedactChange::read) {
        Some(Some(change)) if redact.is_none() => Some(change),
        Some(_) => return invalid_config_value(locale, text(locale, RULE_UNFIT)),
        None => None,
    };
    let registry = solstone_core_describe_categories::category_registry();
    // Whole entries, or one half of an entry and not the other.
    let whole = request.get("categories");
    let change = request.get("category_change");
    if let Some(categories) = whole.or(change) {
        let Some(categories) = categories
            .as_object()
            .filter(|_| whole.is_none() || change.is_none())
        else {
            return invalid_config_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.vision.detail.categories.must.be.an.object",
                ),
            );
        };
        for (name, entry) in categories {
            if registry.get(name).is_none() {
                return invalid_config_value(
                    locale,
                    strings(
                        locale,
                        "journal.window.settings.vision.detail.unknown.category",
                        [("name", name)],
                    ),
                );
            };
            if entry.is_null() && change.is_none() {
                continue;
            }
            // A half this journal doesn't know can't be changed, so none is.
            let known = |key: &String| matches!(key.as_str(), "importance" | "extraction");
            let Some(entry) = entry
                .as_object()
                .filter(|entry| change.is_none() || entry.keys().all(known))
            else {
                return invalid_config_value(
                    locale,
                    text(
                        locale,
                        "journal.window.settings.vision.detail.category.config.must.be.an.object",
                    ),
                );
            };
            let half = |key| {
                entry
                    .get(key)
                    .filter(|value| change.is_none() || !value.is_null())
            };
            if let Some(importance) = half("importance")
                && !matches!(
                    importance.as_str(),
                    Some("high" | "normal" | "low" | "ignore")
                )
            {
                return invalid_config_value(
                    locale,
                    strings(
                        locale,
                        "journal.window.settings.vision.detail.importance",
                        [
                            ("name", name),
                            ("importance", importance.as_str().unwrap_or_default()),
                        ],
                    ),
                );
            }
            if half("extraction").is_some_and(|value| !value.is_string()) {
                return invalid_config_value(
                    locale,
                    strings(
                        locale,
                        "journal.window.settings.vision.detail.extraction",
                        [("name", name)],
                    ),
                );
            }
        }
    }
    let mut refused = None;
    let result = mutate_journal_config(&journal_root, lock_options, |config| {
        // Made from the list as it is now, under the lock: a change sent from an
        // older copy of it can't undo another one.
        let made = redact_change.as_ref().map(|change| {
            change.make(
                config
                    .get("describe")
                    .and_then(|describe| describe.get("redact")),
            )
        });
        let redact = match made {
            Some(Ok(rules)) => Some(rules),
            Some(Err(reason)) => {
                refused = Some(reason);
                return JournalConfigMutation {
                    changed: false,
                    value: Map::new(),
                };
            }
            None => redact.clone(),
        };
        let describe = config
            .entry("describe".to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        let Some(describe) = describe.as_object_mut() else {
            return JournalConfigMutation {
                changed: false,
                value: Map::new(),
            };
        };
        let mut changed = false;
        let mut changed_fields = Map::new();
        if let Some(value) = request.get("max_extractions") {
            if describe.get("max_extractions") != Some(value) {
                changed_fields.insert(
                    "max_extractions".to_owned(),
                    json!({"old": describe.get("max_extractions"), "new": value}),
                );
                changed = true;
            }
            describe.insert("max_extractions".to_owned(), value.clone());
        }
        if let Some(redact) = &redact {
            let value = Value::Array(redact.clone());
            if describe.get("redact") != Some(&value) {
                // The log is searchable text: how many there are, not what they say.
                let old = describe.get("redact").and_then(Value::as_array);
                changed_fields.insert(
                    "redact".to_owned(),
                    json!({"old": old.map_or(0, Vec::len), "new": redact.len()}),
                );
                changed = true;
            }
            describe.insert("redact".to_owned(), value);
        }
        if let Some(categories) = whole.or(change).and_then(Value::as_object) {
            let categories_target = object_at(describe, "categories");
            for (name, value) in categories {
                // Made in the entry as it is now, under the lock, like a rule.
                let made = change.map(|_| changed_category(categories_target.get(name), value));
                let value = made.as_ref().unwrap_or(value);
                match value {
                    Value::Null => {
                        if let Some(old) = categories_target.remove(name) {
                            changed_fields.insert(
                                format!("categories.{name}"),
                                json!({"old": old, "new": Value::Null}),
                            );
                            changed = true;
                        }
                    }
                    Value::Object(values) if !values.is_empty() => {
                        if categories_target.get(name) != Some(value) {
                            changed_fields.insert(
                                format!("categories.{name}"),
                                json!({"old": categories_target.get(name), "new": value}),
                            );
                            changed = true;
                        }
                        categories_target.insert(name.clone(), value.clone());
                    }
                    _ => {}
                }
            }
        }
        JournalConfigMutation {
            changed,
            value: changed_fields,
        }
    });
    if let Some(reason) = refused {
        return invalid_config_value(locale, text(locale, reason));
    }
    match result {
        Ok(transaction) => {
            if !transaction.value.is_empty()
                && solstone_core_facets::append_action_log(
                    &journal_root,
                    None,
                    "app",
                    "settings",
                    "vision_update",
                    json!({"changed_fields": transaction.value}),
                )
                .is_err()
            {
                return settings_operation_failed(locale);
            }
            get(locale, journal_root).await
        }
        Err(solstone_core_journal_config_write::ConfigMutationError::Lock(LockError::Timeout(
            _,
        ))) => config_busy(locale),
        Err(_) => settings_operation_failed(locale),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use serde_json::{Value, json};
    use solstone_core_convey_http::window_catalog::screen_category_label;
    use tower::ServiceExt;

    async fn put(root: &Path, body: Value) -> (u16, Value) {
        let request = Request::put("/app/settings/api/vision")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        let response = crate::test_support::shell_router(root)
            .oneshot(request)
            .await
            .expect("response");
        let status = response.status().as_u16();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, serde_json::from_slice(&bytes).expect("json"))
    }

    fn config(root: &Path) -> Value {
        let bytes = std::fs::read(root.join("config/journal.json")).expect("config");
        serde_json::from_slice(&bytes).expect("json")
    }

    fn action_log(root: &Path) -> String {
        let Ok(days) = std::fs::read_dir(root.join("config/actions")) else {
            return String::new();
        };
        days.map(|day| std::fs::read_to_string(day.expect("day").path()).expect("log"))
            .collect()
    }

    // A journal whose list is this one, whether or not it could be sent.
    fn with_rules(rules: Value) -> tempfile::TempDir {
        let root = crate::test_support::phase_root("rich");
        let mut config = config(root.path());
        config["describe"]["redact"] = rules;
        let path = root.path().join("config/journal.json");
        std::fs::write(path, config.to_string()).expect("config");
        root
    }

    fn many(count: usize) -> Vec<String> {
        (0..count).map(|n| format!("rule {n}")).collect()
    }

    #[tokio::test]
    async fn one_rule_is_changed_in_the_list_the_journal_has() {
        let long = "a".repeat(300);
        for (rules, from, to, made) in [
            // Added, changed in its place, and taken out.
            (json!(["a", "b"]), None, Some("c"), json!(["a", "b", "c"])),
            (
                json!(["a", "b", "c"]),
                Some("b"),
                Some("d"),
                json!(["a", "d", "c"]),
            ),
            (json!(["a", "b", "c"]), Some("b"), None, json!(["a", "c"])),
            (Value::Null, None, Some("a"), json!(["a"])),
            // One that has gone meanwhile: the new words are kept all the same.
            (json!(["a"]), Some("gone"), Some("c"), json!(["a", "c"])),
            (json!(["a"]), Some("gone"), None, json!(["a"])),
            // Equal rules are one rule.
            (json!(["a", "b"]), None, Some("a"), json!(["a", "b"])),
            (
                json!(["a", "b", "c"]),
                Some("c"),
                Some("a"),
                json!(["b", "a"]),
            ),
            (json!(["a", "b", "a"]), Some("a"), None, json!(["b"])),
            (
                json!(["a", "b", "a"]),
                Some("a"),
                Some("c"),
                json!(["c", "b"]),
            ),
            // One that is too long to be sent can still be changed or taken out.
            (
                json!([long, "b"]),
                Some(&long),
                Some("a"),
                json!(["a", "b"]),
            ),
            (json!([long, "b"]), Some(&long), None, json!(["b"])),
        ] {
            let root = with_rules(rules.clone());
            let mut expected = config(root.path());
            // The second time, as a browser can send it, changes nothing more.
            for _ in 0..2 {
                let sent = json!({"redact_change": {"from": from, "to": to}});
                let (status, reply) = put(root.path(), sent).await;
                assert_eq!(
                    (status, &reply["redact"]),
                    (200, &made),
                    "{rules} {from:?} {to:?}"
                );
            }
            expected["describe"]["redact"] = made;
            assert_eq!(config(root.path()), expected);
        }
    }

    #[tokio::test]
    async fn a_list_past_the_limit_can_be_changed_but_not_grow() {
        let root = with_rules(json!(many(52)));
        for (from, to, status, count) in [
            (None, Some("one more"), 400, 52),
            (Some("rule 0"), Some("other words"), 200, 52),
            (Some("rule 1"), None, 200, 51),
        ] {
            let sent = json!({"redact_change": {"from": from, "to": to}});
            assert_eq!(put(root.path(), sent).await.0, status, "{from:?} {to:?}");
            let kept = &config(root.path())["describe"]["redact"];
            assert_eq!(kept.as_array().map(Vec::len), Some(count));
        }
    }

    #[tokio::test]
    async fn a_rule_change_that_cannot_be_kept_is_refused_and_writes_nothing() {
        let file = |root: &Path| std::fs::read(root.join("config/journal.json")).expect("config");
        let full = json!(many(50));
        let change = |sent: Value| json!({"redact_change": sent});
        for (rules, sent) in [
            (&full, change(json!({"from": null, "to": "one more"}))),
            (&full, change(json!({"from": "gone", "to": "one more"}))),
            (
                &full,
                change(json!({"from": "rule 0", "to": "界".repeat(201)})),
            ),
            (&full, change(json!({"from": "rule 0", "to": "  "}))),
            (&full, change(json!({"from": null, "to": null}))),
            // A side left out isn't a rule to take out.
            (&full, change(json!({"from": "rule 0"}))),
            (&full, change(json!({"to": "rule 0"}))),
            (&full, change(json!({"from": 1, "to": "x"}))),
            (&full, change(json!({"from": "rule 0", "to": ["x"]}))),
            (&full, change(json!("rule 0"))),
            (&full, change(Value::Null)),
            (
                &full,
                json!({"redact": [], "redact_change": {"from": "rule 0", "to": null}}),
            ),
            (
                &json!("not a list"),
                change(json!({"from": null, "to": "a"})),
            ),
        ] {
            let root = with_rules(rules.clone());
            let before = file(root.path());
            assert_eq!(put(root.path(), sent.clone()).await.0, 400, "{sent}");
            assert_eq!(file(root.path()), before, "{sent}");
            assert_eq!(action_log(root.path()), "", "{sent}");
        }
    }

    // A journal that has this entry for one kind of screen.
    fn with_category(entry: &Value) -> tempfile::TempDir {
        let root = crate::test_support::phase_root("rich");
        let mut config = config(root.path());
        config["describe"]["categories"] = json!({"gaming": {"importance": "low"}});
        if !entry.is_null() {
            config["describe"]["categories"]["social"] = entry.clone();
        }
        let path = root.path().join("config/journal.json");
        std::fs::write(path, config.to_string()).expect("config");
        root
    }

    #[tokio::test]
    async fn one_half_of_a_category_is_changed_in_the_entry_the_journal_has() {
        let both = json!({"importance": "low", "extraction": "my own words"});
        for (held, sent, made) in [
            (
                &both,
                json!({"importance": "high"}),
                json!({"importance": "high", "extraction": "my own words"}),
            ),
            (
                &both,
                json!({"extraction": "newer"}),
                json!({"importance": "low", "extraction": "newer"}),
            ),
            (
                &both,
                json!({"importance": null}),
                json!({"extraction": "my own words"}),
            ),
            (
                &both,
                json!({"extraction": null}),
                json!({"importance": "low"}),
            ),
            (
                &both,
                json!({"importance": null, "extraction": null}),
                Value::Null,
            ),
            (&both, json!({"importance": "low"}), both.clone()),
            (&both, json!({}), both.clone()),
            (
                &json!({"importance": "low"}),
                json!({"importance": null}),
                Value::Null,
            ),
            (
                &Value::Null,
                json!({"importance": "ignore"}),
                json!({"importance": "ignore"}),
            ),
            (&Value::Null, json!({"importance": null}), Value::Null),
            (
                &json!("not an entry"),
                json!({"importance": "low"}),
                json!({"importance": "low"}),
            ),
            (
                &json!({"importance": "low", "note": "kept"}),
                json!({"importance": null}),
                json!({"note": "kept"}),
            ),
        ] {
            let root = with_category(held);
            let (status, reply) =
                put(root.path(), json!({"category_change": {"social": sent}})).await;
            assert_eq!(status, 200, "{held} {sent}");
            for categories in [
                &reply["categories"],
                &config(root.path())["describe"]["categories"],
            ] {
                assert_eq!(categories["social"], made, "{held} {sent}");
                assert_eq!(categories.get("social").is_some(), !made.is_null());
                assert_eq!(categories["gaming"], json!({"importance": "low"}));
            }
            let log = action_log(root.path());
            assert_eq!(log.is_empty(), *held == made, "{held} {sent}: {log}");
            if !log.is_empty() {
                let entry: Value = serde_json::from_str(log.trim()).expect("one entry");
                let field = &entry["params"]["changed_fields"]["categories.social"];
                assert_eq!((&field["old"], &field["new"]), (held, &made));
            }
        }
    }

    #[tokio::test]
    async fn a_category_is_saved_over_a_list_that_cannot_be_used() {
        for held in [
            Value::Null,
            json!("not a list"),
            json!({"social": "not an entry"}),
        ] {
            for sent in ["categories", "category_change"] {
                let root = with_category(&Value::Null);
                let mut config = config(root.path());
                config["describe"]["categories"] = held.clone();
                let path = root.path().join("config/journal.json");
                std::fs::write(&path, config.to_string()).expect("config");
                let low = json!({"social": {"importance": "low"}});
                assert_eq!(
                    put(root.path(), json!({ sent: low })).await.0,
                    200,
                    "{held}"
                );
                let after = self::config(root.path());
                assert_eq!(after["describe"]["categories"], low, "{held}");
            }
        }
    }

    #[tokio::test]
    async fn a_whole_category_is_still_replaced_and_a_bad_change_leaves_the_file_alone() {
        let both = json!({"importance": "low", "extraction": "my own words"});
        for (sent, made) in [
            (json!({"importance": "high"}), json!({"importance": "high"})),
            (Value::Null, Value::Null),
        ] {
            let root = with_category(&both);
            let sent = json!({"categories": {"social": sent}, "redact_change": {"from": null, "to": "a rule"}});
            assert_eq!(put(root.path(), sent).await.0, 200);
            let describe = &config(root.path())["describe"];
            assert_eq!(describe["categories"]["social"], made);
            assert!(
                describe["redact"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("a rule"))
            );
        }
        for sent in [
            json!({"category_change": "social"}),
            json!({"category_change": {"social": null}}),
            json!({"category_change": {"social": "low"}}),
            json!({"category_change": {"not a category": {"importance": "low"}}}),
            json!({"category_change": {"social": {"importance": "loud"}}}),
            json!({"category_change": {"social": {"importance": 1}}}),
            json!({"category_change": {"social": {"extraction": ["words"]}}}),
            json!({"category_change": {"social": {"importance": "high", "level": "high"}}}),
            json!({"category_change": {"gaming": {"importance": "high"}, "social": {"extraction": 1}}}),
            json!({"category_change": {"social": {"importance": "high"}}, "categories": {}}),
            // The older field takes no null for a half.
            json!({"categories": {"social": {"importance": null}}}),
        ] {
            let root = with_category(&both);
            let file = || std::fs::read(root.path().join("config/journal.json")).expect("config");
            let before = file();
            assert_eq!(put(root.path(), sent.clone()).await.0, 400, "{sent}");
            assert_eq!(file(), before, "{sent}");
            assert_eq!(action_log(root.path()), "", "{sent}");
        }
    }

    #[tokio::test]
    async fn a_rule_is_as_long_in_any_script() {
        let long = "界".repeat(200);
        for sent in [
            json!({"redact_change": {"from": null, "to": long}}),
            json!({"redact": [long]}),
        ] {
            let root = with_rules(json!([]));
            let (status, reply) = put(root.path(), sent).await;
            assert_eq!((status, &reply["redact"]), (200, &json!([long])));
        }
    }

    // The log is searchable text, and a rule can name what it leaves out.
    #[tokio::test]
    async fn the_action_log_says_that_rules_changed_and_not_what_they_say() {
        let root = with_rules(json!(["quartz", "saffron"]));
        for sent in [
            json!({"redact_change": {"from": null, "to": "walnut"}}),
            json!({"redact_change": {"from": "quartz", "to": null}}),
            json!({"redact": ["walnut"]}),
        ] {
            assert_eq!(put(root.path(), sent).await.0, 200);
        }
        let log = action_log(root.path());
        let counts: Vec<Value> = log
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("entry"))
            .map(|entry| entry["params"]["changed_fields"]["redact"].clone())
            .collect();
        assert_eq!(
            counts,
            [
                json!({"old": 2, "new": 3}),
                json!({"old": 3, "new": 2}),
                json!({"old": 2, "new": 1})
            ],
            "{log}"
        );
        for rule in ["quartz", "saffron", "walnut"] {
            assert!(!log.contains(rule), "{log}");
        }
    }

    #[test]
    fn every_screen_category_has_a_catalog_label() {
        for category in solstone_core_describe_categories::CATEGORIES_META.iter() {
            assert!(
                screen_category_label("de", category.name).is_some(),
                "{} has no catalog label",
                category.name
            );
        }
    }
}
