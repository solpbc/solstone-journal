// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_convey_http::window_catalog::text;

use solstone_core_removals::{Action, Page, Surface};
use solstone_core_trash::TrashError;
use std::collections::HashMap;
use std::path::PathBuf;

use axum::{
    body::Bytes,
    extract::{Path, Query},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value, json};

use crate::{
    http::{
        facet_not_found, invalid_config_value, invalid_request_value, json_response,
        last_enabled_facet, missing_request_body, missing_required_field,
        retired_facet_names_unreadable, settings_operation_failed,
    },
    icons,
    request_body::{JsonBody, json_body},
};

pub async fn list(journal_root: PathBuf, Query(query): Query<HashMap<String, String>>) -> Response {
    let include_all = matches!(query.get("all").map(String::as_str), Some("true" | "1"));
    let mut rows = facet_entries(&journal_root);
    if !include_all {
        rows.retain(|(_, config)| {
            !config
                .get("muted")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        });
    }
    rows.sort_by_key(|(name, config)| {
        config
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(name)
            .to_ascii_lowercase()
    });
    json_response(
        json!({"facets": rows.into_iter().map(|(name, config)| public_record(&name, &config)).collect::<Vec<_>>() }),
    )
}

pub async fn muted(journal_root: PathBuf) -> Response {
    let facets = facet_entries(&journal_root)
        .into_iter()
        .filter(|(_, config)| {
            config
                .get("muted")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
        .map(|(name, config)| public_record(&name, &config))
        .collect::<Vec<_>>();
    json_response(json!({"facets": facets}))
}

/// Lazy clues roster for Settings > Facets (`telling facets apart` and per-facet
/// `clues` tabs) and Entities facet browse. Kept off `GET /app/settings/api/facets`
/// so first-read facet listing stays declaration-only.
pub async fn clues(locale: &str, journal_root: PathBuf) -> Response {
    let outcome = tokio::task::spawn_blocking(move || {
        solstone_core_facets::clues_roster::compute_facet_clues_roster(&journal_root)
    })
    .await;
    match outcome {
        Ok(Ok(mut roster)) => {
            let sort_by_title =
                |left: &solstone_core_facets::clues_roster::FacetCluesRoster,
                 right: &solstone_core_facets::clues_roster::FacetCluesRoster| {
                    let left_label = if left.title.is_empty() {
                        left.facet.as_str()
                    } else {
                        left.title.as_str()
                    };
                    let right_label = if right.title.is_empty() {
                        right.facet.as_str()
                    } else {
                        right.title.as_str()
                    };
                    left_label
                        .to_ascii_lowercase()
                        .cmp(&right_label.to_ascii_lowercase())
                        .then_with(|| left.facet.cmp(&right.facet))
                };
            roster.facets.sort_by(sort_by_title);
            roster.muted_facets.sort_by(sort_by_title);
            let render_facet = |entry: solstone_core_facets::clues_roster::FacetCluesRoster| {
                let icon_opt = if entry.icon.is_empty() {
                    None
                } else {
                    Some(entry.icon.as_str())
                };
                let title = if entry.title.is_empty() {
                    entry.facet.clone()
                } else {
                    entry.title
                };
                json!({
                    "name": entry.facet,
                    "title": title,
                    "description": entry.description,
                    "color": entry.color,
                    "emoji": entry.emoji,
                    "icon": entry.icon,
                    "icon_svg": icons::svg(icon_opt),
                    "muted": entry.muted,
                    "attached_count": entry.attached_count,
                    "has_principal": entry.has_principal,
                    "listed": entry.listed,
                    "waiting": entry.waiting,
                    "shared": entry.shared,
                })
            };
            let facets = roster
                .facets
                .into_iter()
                .map(render_facet)
                .collect::<Vec<_>>();
            let muted_facets = roster
                .muted_facets
                .into_iter()
                .map(render_facet)
                .collect::<Vec<_>>();
            json_response(json!({
                "cap": roster.cap,
                "active_facet_count": roster.active_facet_count,
                "facets": facets,
                "muted_facets": muted_facets,
            }))
        }
        _ => settings_operation_failed(locale),
    }
}

pub async fn get_one(
    locale: &str,
    journal_root: PathBuf,
    Path(facet_name): Path<String>,
) -> Response {
    let Some(mut config) = facet(&journal_root, &facet_name) else {
        return facet_not_found(locale);
    };
    let config = config.as_object_mut().expect("facet config object");
    // Whether a new facet given this title would be stored under this name, and
    // so hold what the journal has sorted into it.
    let title_gives_name = config
        .get("title")
        .and_then(Value::as_str)
        .is_some_and(|title| solstone_core_facets::facet_slug(title) == facet_name);
    config
        .entry("muted".to_owned())
        .or_insert(Value::Bool(false));
    config.insert(
        "path".to_owned(),
        Value::String(
            journal_root
                .join("facets")
                .join(&facet_name)
                .display()
                .to_string(),
        ),
    );
    json_response(
        json!({"facet": facet_name, "title_gives_name": title_gives_name, "config": config}),
    )
}

pub async fn create(locale: &str, journal_root: PathBuf, body: Bytes) -> Response {
    let JsonBody::Value(Value::Object(data)) = json_body(body) else {
        return missing_request_body(locale);
    };
    let Some(title) = data
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return missing_required_field(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.title.is.required",
            ),
        );
    };
    let emoji = data.get("emoji").and_then(Value::as_str).unwrap_or("📦");
    let color = data
        .get("color")
        .and_then(Value::as_str)
        .unwrap_or("#667eea");
    let description = data
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let icon = data.get("icon").and_then(Value::as_str).map(str::trim);
    if data.get("icon").is_some()
        && (icon.is_none()
            || icon.is_some_and(|icon| !icon.is_empty() && icons::svg(Some(icon)).is_none()))
    {
        return invalid_request_value(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.unknown.lucide.icon",
            ),
        );
    }
    let consent = data
        .get("consent")
        .is_some_and(|value| value.as_bool() == Some(true));
    // The title is what the owner sees, and it stays as typed, in any script.
    // A facet already by that name blocks a new one, and so does a damaged
    // declaration where the new one would go: that is the owner's to repair,
    // never a cue to add a facet over it.
    use solstone_core_facets::{FacetWriteError, TitledFacet};
    match solstone_core_facets::create_titled_facet(
        &journal_root,
        title,
        description,
        color,
        emoji,
        icon,
    ) {
        Ok(TitledFacet::Unusable(_)) => invalid_request_value(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.title.must.start.with.a.letter",
            ),
        ),
        Ok(TitledFacet::Exists(_))
        | Err(
            FacetWriteError::Read(_)
            | FacetWriteError::DeclarationDamaged { .. }
            | FacetWriteError::DeclarationUnreadable { .. },
        ) => invalid_config_value(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.invalid.or.existing.facet.title",
            ),
        ),
        Err(FacetWriteError::RetiredFileDamaged { .. }) => retired_facet_names_unreadable(locale),
        Ok(TitledFacet::Created(slug)) => {
            let mut params = [
                ("title".to_owned(), json!(title)),
                ("emoji".to_owned(), json!(emoji)),
                ("color".to_owned(), json!(color)),
                ("description".to_owned(), json!(description)),
            ]
            .into_iter()
            .collect::<Map<_, _>>();
            if let Some(icon) = icon.filter(|icon| !icon.is_empty()) {
                params.insert("icon".to_owned(), json!(icon));
            }
            if consent {
                params.insert("consent".to_owned(), Value::Bool(true));
            }
            // The facet is made: an error here would have the owner make it again.
            if let Err(error) = solstone_core_facets::append_action_log(
                &journal_root,
                Some(&slug),
                "call",
                "agent",
                "facet_create",
                Value::Object(params),
            ) {
                log::warn!("facet {slug} was created but its history was not written: {error}");
            }
            let mut config = [
                ("title".to_owned(), json!(title)),
                ("description".to_owned(), json!(description)),
                ("color".to_owned(), json!(color)),
                ("emoji".to_owned(), json!(emoji)),
            ]
            .into_iter()
            .collect::<Map<_, _>>();
            if let Some(icon) = icon.filter(|icon| !icon.is_empty()) {
                config.insert("icon".to_owned(), json!(icon));
            }
            let mut response = json_response(json!({"success":true,"facet":slug,"config":config}));
            *response.status_mut() = StatusCode::CREATED;
            response
        }
        Err(_) => settings_operation_failed(locale),
    }
}

pub async fn update(
    locale: &str,
    journal_root: PathBuf,
    Path(facet_name): Path<String>,
    body: Bytes,
) -> Response {
    let JsonBody::Value(Value::Object(data)) = json_body(body) else {
        return missing_request_body(locale);
    };
    if data.is_empty() {
        return missing_request_body(locale);
    }
    // Bind the displayed choice to this declaration through the write. The
    // store's trust lock is reentrant for nested writes on this thread.
    let Ok(_trust) = solstone_core_facets::hold_facet_trust_lock(&journal_root) else {
        return settings_operation_failed(locale);
    };
    let Some(current) = solstone_core_facets::observe_facet_declaration(&journal_root, &facet_name)
        .ok()
        .flatten()
        .and_then(|d| d.value().as_object().cloned())
    else {
        return facet_not_found(locale);
    };
    if data
        .get("title")
        .and_then(Value::as_str)
        .is_some_and(|title| title.trim().is_empty())
    {
        return missing_required_field(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.title.is.required",
            ),
        );
    }
    let title = data
        .get("title")
        .and_then(Value::as_str)
        .or_else(|| current.get("title").and_then(Value::as_str))
        .unwrap_or(&facet_name);
    if let Some(expected) = data.get("expected_id")
        && (!expected.is_string() || current.get("id") != Some(expected))
    {
        return facet_not_found(locale);
    }
    let description = data.get("description").and_then(Value::as_str);
    let color = data
        .get("color")
        .and_then(Value::as_str)
        .or_else(|| current.get("color").and_then(Value::as_str))
        .unwrap_or("");
    let emoji = data
        .get("emoji")
        .and_then(Value::as_str)
        .or_else(|| current.get("emoji").and_then(Value::as_str))
        .unwrap_or("");
    let icon = data
        .get("icon")
        .and_then(Value::as_str)
        .or_else(|| current.get("icon").and_then(Value::as_str));
    if data.get("icon").is_some()
        && (data.get("icon").and_then(Value::as_str).is_none()
            || data
                .get("icon")
                .and_then(Value::as_str)
                .is_some_and(|icon| !icon.is_empty() && icons::svg(Some(icon)).is_none()))
    {
        return invalid_request_value(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.unknown.lucide.icon",
            ),
        );
    }
    let mut changed_fields = Map::new();
    for key in ["title", "description", "color", "emoji", "icon"] {
        let Some(value) = data.get(key).and_then(Value::as_str) else {
            continue;
        };
        // Clearing the icon removes the key. A repeat is no further change.
        let new = (key != "icon" || !value.is_empty()).then_some(value);
        if current.get(key).and_then(Value::as_str) != new {
            changed_fields.insert(key.to_owned(), json!({"old": current.get(key), "new": new}));
        }
    }
    if !changed_fields.is_empty()
        && solstone_core_facets::update_facet(
            &journal_root,
            &facet_name,
            title,
            description,
            color,
            emoji,
            icon,
        )
        .is_err()
    {
        return settings_operation_failed(locale);
    }
    let mut saved: Vec<_> = changed_fields.keys().map(String::as_str).collect();
    let mute = data.get("muted").and_then(Value::as_bool);
    if !saved.is_empty()
        && let Err(error) = solstone_core_facets::append_action_log(
            &journal_root,
            Some(&facet_name),
            "call",
            "agent",
            "facet_update",
            json!({"changed_fields": changed_fields}),
        )
    {
        return crate::http::history_unconfirmed(locale, &saved, &saved, mute.is_some(), error);
    }
    if let Some(muted) = mute {
        match solstone_core_facets::set_facet_muted(&journal_root, &facet_name, muted) {
            Ok(()) => {}
            Err(solstone_core_facets::FacetWriteError::LastEnabledFacet { .. }) => {
                return last_enabled_facet(locale, &saved);
            }
            Err(_) if !saved.is_empty() => {
                let body = json!({
                    "error": text(locale, "journal.window.settings.logs.response.mute"),
                    "reason_code": "settings_operation_failed",
                    "detail": text(locale, "journal.window.settings.http.detail.status"),
                    "saved_fields": saved,
                    "mute": "unconfirmed",
                });
                return (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(body)).into_response();
            }
            Err(_) => return settings_operation_failed(locale),
        }
        if current
            .get("muted")
            .and_then(Value::as_bool)
            .unwrap_or(false)
            != muted
            && let Err(error) = solstone_core_facets::append_action_log(
                &journal_root,
                Some(&facet_name),
                "call",
                "agent",
                if muted { "facet_mute" } else { "facet_unmute" },
                json!({"muted": muted}),
            )
        {
            saved.push("muted");
            return crate::http::history_unconfirmed(locale, &saved, &["muted"], false, error);
        }
    }
    let config = facet(&journal_root, &facet_name).unwrap_or(Value::Null);
    json_response(json!({"success":true,"facet":facet_name,"config":config}))
}

/// A facet delete the journal refused: `reason` is the code the page turns
/// into its words, `error` short words for a client that shows them.
fn delete_refused(locale: &str, status: StatusCode, reason: &str) -> Response {
    let message = match reason {
        "last_facet" => {
            "journal.window.settings.http.last.enabled.facet.your.journal.needs.at.least.one"
        }
        "gone" => "journal.window.settings.http.facet.not.found.that.facet.isn.t.in.your",
        _ => "journal.window.settings.facets.response.delete.busy",
    };
    let error = text(locale, message);
    (
        status,
        axum::Json(json!({"success": false, "reason": reason, "error": error})),
    )
        .into_response()
}

/// Move a facet to the trash; `{"erase": true}` erases it at once.
pub async fn delete(
    locale: &str,
    journal_root: PathBuf,
    Path(facet_name): Path<String>,
    headers: axum::http::HeaderMap,
    body: Bytes,
) -> Response {
    let JsonBody::Value(Value::Object(data)) = json_body(body) else {
        return missing_request_body(locale);
    };
    let Some(consent) = data.get("consent") else {
        return missing_required_field(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.consent.is.required",
            ),
        );
    };
    if consent != &Value::Bool(true) {
        return invalid_request_value(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.consent.must.be.true",
            ),
        );
    }
    let erase = match data.get("erase") {
        None => false,
        Some(Value::Bool(erase)) => *erase,
        Some(_) => {
            return invalid_request_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.facets.detail.erase.must.be.true.or.false",
                ),
            );
        }
    };
    // And remove it from the backups too, as the owner chose with erase now.
    let backups = match data.get("backups") {
        None => false,
        Some(Value::Bool(backups)) => *backups,
        Some(_) => {
            return invalid_request_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.facets.detail.backups.must.be.true.or.false",
                ),
            );
        }
    };
    if facet(&journal_root, &facet_name).is_none() {
        return delete_refused(locale, StatusCode::NOT_FOUND, "gone");
    }
    // The trash re-checks this under the facet lock.
    if solstone_core_facets::observe_declared_facet_inventory(&journal_root)
        .is_ok_and(|inventory| inventory.enabled == [facet_name.as_str()])
    {
        return delete_refused(locale, StatusCode::CONFLICT, "last_facet");
    }
    // No page calls this route yet; the command line does, so the surface is
    // read from the request rather than assumed.
    let surface = Surface::of_request(
        Page::Settings,
        headers
            .get(axum::http::header::USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    );
    let root = journal_root.clone();
    let outcome = tokio::task::spawn_blocking(move || {
        let index = solstone_core_indexer_store::RetentionIndex::new(&root);
        let trashed = solstone_core_facets::facet_trash::Facets::new(&index).trash(
            &root,
            &facet_name,
            Action::FacetDelete,
            surface,
        );
        // Written once the facet has left, and before anything else can fail.
        if matches!(trashed, Ok(_) | Err(TrashError::Unfinished(_)))
            && let Err(error) = solstone_core_facets::append_action_log(
                &root,
                None,
                "call",
                "agent",
                "facet_delete",
                json!({"name": facet_name, "consent": true}),
            )
        {
            log::warn!("facet {facet_name} was deleted but its history was not written: {error}");
        }
        let item = match trashed {
            Ok(item) => item,
            // It left the journal; the trash finishes putting it away.
            Err(TrashError::Unfinished(id)) => {
                solstone_core_trash::item(&root, &id)?.ok_or(TrashError::Unfinished(id))?
            }
            Err(error) => return Err(error),
        };
        let erased = erase
            && match solstone_core_import::trash_kinds::with_kinds(&root, |kinds| {
                solstone_core_trash::erase_with(
                    &root,
                    kinds,
                    &item.id,
                    Action::FacetDelete,
                    surface,
                    None,
                    backups,
                )
            }) {
                Ok(()) => true,
                Err(error) => {
                    log::warn!("trash item {}: erase now was refused: {error}", item.id);
                    false
                }
            };
        // The owner's day it is erased on, for a command line that says the
        // day rather than the time.
        let trash = json!({
            "id": item.id,
            "erase_at": item.erase_at,
            "erase_day": item
                .erase_at()
                .map(|at| solstone_core_journal_config::owner_day(&root, at)),
        });
        Ok((trash, erased))
    })
    .await;
    match outcome {
        Ok(Ok((_, true))) => json_response(json!({"success": true, "erased": true})),
        Ok(Ok((trash, false))) if erase => json_response(json!({
            "success": true,
            "erased": false,
            "erase_failed": true,
            "trash": trash,
        })),
        Ok(Ok((trash, false))) => json_response(json!({
            "success": true,
            "trash": trash,
        })),
        Ok(Err(error)) => match solstone_core_facets::facet_trash::failure_key(&error).as_str() {
            "gone" => delete_refused(locale, StatusCode::NOT_FOUND, "gone"),
            key @ ("last_facet" | "busy") => delete_refused(locale, StatusCode::CONFLICT, key),
            _ => {
                log::warn!("facet delete: {error}");
                settings_operation_failed(locale)
            }
        },
        Err(_) => settings_operation_failed(locale),
    }
}

/// Renaming a facet changes its title. The facet's name, which commands and
/// agent permissions use, never changes.
pub async fn rename(
    locale: &str,
    journal_root: PathBuf,
    Path(facet_name): Path<String>,
    body: Bytes,
) -> Response {
    let JsonBody::Value(Value::Object(data)) = json_body(body) else {
        return missing_request_body(locale);
    };
    let Some(new_title) = data
        .get("new_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return missing_required_field(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.new.name.is.required",
            ),
        );
    };
    if !data.get("consent").is_none_or(Value::is_boolean) {
        return invalid_config_value(
            locale,
            text(
                locale,
                "journal.window.settings.facets.detail.consent.must.be.boolean",
            ),
        );
    }
    let Some(previous) = facet(&journal_root, &facet_name) else {
        return facet_not_found(locale);
    };
    let old_title = previous
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or(&facet_name)
        .to_owned();
    match solstone_core_facets::retitle_facet(&journal_root, &facet_name, new_title) {
        Ok(()) => {
            let mut params = [
                ("old_title".to_owned(), json!(old_title)),
                ("new_title".to_owned(), json!(new_title)),
            ]
            .into_iter()
            .collect::<Map<_, _>>();
            if data
                .get("consent")
                .is_some_and(|value| value.as_bool() == Some(true))
            {
                params.insert("consent".to_owned(), Value::Bool(true));
            }
            // The title has changed either way; a failed audit line must not
            // report the rename as failed.
            let _ = solstone_core_facets::append_action_log(
                &journal_root,
                Some(&facet_name),
                "call",
                "agent",
                "facet_rename",
                Value::Object(params),
            );
            json_response(json!({"success":true,"facet":facet_name,"title":new_title}))
        }
        Err(solstone_core_facets::FacetWriteError::DeclarationMissing { .. }) => {
            facet_not_found(locale)
        }
        Err(_) => settings_operation_failed(locale),
    }
}

/// A facet's declaration, read through the facets store without changing
/// anything. A missing, damaged or non-object declaration reads as no facet.
pub(crate) fn facet(journal_root: &std::path::Path, name: &str) -> Option<Value> {
    solstone_core_facets::observe_facet_declaration(journal_root, name)
        .ok()
        .flatten()
        .map(|declaration| {
            let mut config = declaration.value().clone();
            if config["description"]
                .as_str()
                .is_none_or(|text| text.trim().is_empty())
            {
                config["description_automatic"] = json!(true);
                config["description"] = json!(declaration.description);
            }
            config
        })
}

fn facet_entries(journal_root: &std::path::Path) -> Vec<(String, Value)> {
    solstone_core_facets::list_facet_directories(journal_root)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|name| facet(journal_root, &name).map(|config| (name, config)))
        .collect()
}

fn public_record(name: &str, config: &Value) -> Value {
    let values = config.as_object().cloned().unwrap_or_default();
    let emoji = values.get("emoji").and_then(Value::as_str).unwrap_or("");
    let icon = values.get("icon").and_then(Value::as_str);
    json!({
        "name": name,
        "title": values.get("title").and_then(Value::as_str).unwrap_or(name),
        "description": values.get("description").and_then(Value::as_str).unwrap_or(""),
        "color": values.get("color").and_then(Value::as_str).unwrap_or(""),
        "emoji": emoji,
        "icon": icon.unwrap_or(""),
        "icon_svg": icons::svg(icon),
        "muted": values.get("muted").and_then(Value::as_bool).unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use crate::test_support::{populated_root, shell_router};

    #[tokio::test]
    async fn facet_description_is_only_pinned_by_an_explicit_choice_for_this_identity() {
        let root = populated_root();
        let file = root.path().join("facets/work-life/facet.json");
        let raw = || serde_json::from_slice::<Value>(&fs::read(&file).unwrap()).unwrap();
        let mut initial = raw();
        initial["description"] = json!("");
        initial["id"] = json!("11111111-1111-4111-8111-111111111111");
        initial["description_suggestion"] = json!("design");
        fs::write(&file, initial.to_string()).unwrap();
        let router = shell_router(root.path());
        let call = async |body: Option<Value>, status: u16| {
            let path = "/app/settings/api/facet/work-life";
            let req = if let Some(body) = body {
                Request::put(path)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap()
            } else {
                Request::get(path).body(Body::empty()).unwrap()
            };
            let response = router.clone().oneshot(req).await.unwrap();
            assert_eq!(response.status(), status);
            let result: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            result["config"].clone()
        };
        assert_eq!(call(None, 200).await["description"], "design");
        assert_eq!(
            call(Some(json!({"color":"blue"})), 200).await["description_automatic"],
            true
        );
        call(
            Some(json!({"description":"stale","expected_id":"old"})),
            404,
        )
        .await;
        assert_eq!(raw()["description"], "");
        call(
            Some(json!({"description":"design","expected_id": initial["id"]})),
            200,
        )
        .await;
        let mut refreshed = raw();
        refreshed["description_suggestion"] = json!("illustration");
        fs::write(&file, refreshed.to_string()).unwrap();
        let detail = call(None, 200).await;
        assert_eq!(detail["description"], "design");
        assert_eq!(detail["description_suggestion"], "illustration");
        assert_ne!(detail["description_automatic"], true);
        let auto = call(Some(json!({"description":""})), 200).await;
        assert_eq!(auto["description"], "illustration");
        assert_eq!(auto["description_automatic"], true);
    }

    async fn send(root: &std::path::Path, method: &str, path: &str, body: Value) -> (u16, Value) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = shell_router(root).oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }

    #[tokio::test]
    async fn a_facet_that_was_made_is_reported_made_when_its_history_cant_be_written() {
        let root = populated_root();
        let folder = root.path().join("facets").join("garden");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("logs"), "a file").unwrap();
        let garden = json!({"title": "Garden"});
        let (status, body) = send(root.path(), "POST", "/app/settings/api/facet", garden).await;
        assert_eq!(status, 201, "{body}");
        assert_eq!(body["facet"], "garden");
        assert!(folder.join("facet.json").is_file());
    }

    #[tokio::test]
    async fn muting_a_facet_changes_nothing_else_about_it() {
        let root = populated_root();
        let file = root.path().join("facets/work-life/facet.json");
        let mut facet = json!({"id": "11111111-1111-4111-8111-111111111111", "title": "Work"});
        fs::write(&file, facet.to_string()).unwrap();
        let path = "/app/settings/api/facet/work-life";
        let (status, body) = send(root.path(), "PUT", path, json!({"muted": true})).await;
        assert_eq!(status, 200, "{body}");
        facet["muted"] = json!(true);
        let saved: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(saved, facet);
    }

    #[tokio::test]
    async fn a_blank_title_is_refused_and_changes_nothing() {
        let root = populated_root();
        let file = root.path().join("facets/work-life/facet.json");
        let before = fs::read(&file).unwrap();
        let path = "/app/settings/api/facet/work-life";
        for title in ["", "  "] {
            let change = json!({"title": title, "color": "blue", "muted": true});
            let (status, body) = send(root.path(), "PUT", path, change).await;
            assert_eq!(status, 400, "{title:?}: {body}");
            assert_eq!(body["reason_code"], "missing_required_field");
            assert_eq!(fs::read(&file).unwrap(), before);
        }
    }

    #[tokio::test]
    async fn ac7_populated_facet_route_name_sets_are_distinct() {
        let root = populated_root();
        let router = shell_router(root.path());
        for (path, expected) in [
            (
                "/app/settings/api/facets",
                vec!["work-life", "zeta-project"],
            ),
            (
                "/app/settings/api/facets?all=true",
                vec!["muted-thing", "work-life", "zeta-project"],
            ),
            ("/app/settings/api/facets/muted", vec!["muted-thing"]),
        ] {
            let response = router
                .clone()
                .oneshot(
                    Request::get(path)
                        .body(axum::body::Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            let value: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("JSON");
            let mut names = value["facets"]
                .as_array()
                .expect("facets")
                .iter()
                .filter_map(|row| row["name"].as_str())
                .collect::<Vec<_>>();
            names.sort_unstable();
            let mut expected = expected;
            expected.sort_unstable();
            assert_eq!(names, expected);
        }
    }

    #[tokio::test]
    async fn a_damaged_declaration_reads_as_no_facet_and_is_left_as_it_is() {
        let root = populated_root();
        let declaration = root.path().join("facets/work-life/facet.json");
        fs::write(&declaration, b"[\"not an object\"]").expect("damage the declaration");
        let router = shell_router(root.path());
        // A declaration outside the journal, reachable by a `..` name.
        let outside = root.path().parent().unwrap().join(format!(
            "outside-{}",
            root.path().file_name().unwrap().to_string_lossy()
        ));
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("facet.json"), br#"{"title":"Outside"}"#).unwrap();
        let escape = format!(
            "/app/settings/api/facet/..%2F..%2F{}",
            outside.file_name().unwrap().to_string_lossy()
        );
        for path in ["/app/settings/api/facet/work-life", escape.as_str()] {
            let response = router
                .clone()
                .oneshot(Request::get(path).body(Body::empty()).expect("request"))
                .await
                .expect("response");
            assert_eq!(response.status(), 404, "{path}");
        }
        let response = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/facets")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        let listed: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert!(
            listed["facets"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["name"] != "work-life")
        );
        // Reading never sets the damaged file aside, and creating a facet by
        // the same name is refused rather than written over it.
        for damaged in [&b"[\"not an object\"]"[..], b"{broken"] {
            fs::write(&declaration, damaged).unwrap();
            let response = router
                .clone()
                .oneshot(
                    Request::post("/app/settings/api/facet")
                        .header("content-type", "application/json")
                        .body(Body::from(json!({"title": "Work Life"}).to_string()))
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), 400);
            assert_eq!(fs::read(&declaration).unwrap(), damaged.to_vec());
        }
        fs::remove_dir_all(outside).unwrap();
    }

    #[tokio::test]
    async fn ac10_absent_facet_logs_are_empty_but_facet_and_activities_are_not_found() {
        let root = populated_root();
        let router = shell_router(root.path());
        let logs = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/facet/no-such-facet/logs")
                    .body(axum::body::Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(logs.status(), 200);
        let body: Value =
            serde_json::from_slice(&to_bytes(logs.into_body(), usize::MAX).await.expect("body"))
                .expect("JSON");
        assert_eq!(
            body,
            json!({"day": null, "entries": [], "next_cursor": null})
        );
        for path in [
            "/app/settings/api/facet/no-such-facet",
            "/app/settings/api/facet/no-such-facet/activities",
        ] {
            let response = router
                .clone()
                .oneshot(
                    Request::get(path)
                        .body(axum::body::Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), 404);
            let body: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("JSON");
            assert_eq!(body["reason_code"], "facet_not_found");
        }
    }

    async fn create_titled(root: &std::path::Path, title: &str) -> (u16, Value) {
        let response = shell_router(root)
            .oneshot(
                Request::post("/app/settings/api/facet")
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"title": title}).to_string()))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, serde_json::from_slice(&body).expect("JSON"))
    }

    #[tokio::test]
    async fn a_facet_can_be_named_in_any_script_and_each_name_gets_its_own_facet() {
        let root = populated_root();
        let mut made = std::collections::BTreeSet::new();
        // The last two pairs are different names that are written alike in
        // Latin letters: 事业 with 失业, and the A of 会议A with that of 授课A.
        for title in [
            "仕事",
            "직장",
            "工作",
            "Работа",
            "งาน",
            "事业",
            "失业",
            "会议A",
            "授课A",
        ] {
            let (status, body) = create_titled(root.path(), title).await;
            assert_eq!(status, 201, "{title}: {body}");
            let facet = body["facet"].as_str().expect("facet").to_owned();
            assert!(
                solstone_core_format::folder::is_valid_facet_slug(&facet),
                "{title}: {facet}"
            );
            assert_eq!(body["config"]["title"], title);
            let declared: Value = serde_json::from_slice(
                &fs::read(root.path().join(format!("facets/{facet}/facet.json"))).unwrap(),
            )
            .unwrap();
            assert_eq!(declared["title"], title);
            assert!(made.insert(facet.clone()), "{title} shares {facet}");
        }
        // The same name again is the facet that is already there.
        for title in ["工作", " 工作 ", "会议a"] {
            assert_eq!(create_titled(root.path(), title).await.0, 400, "{title}");
        }
    }

    // Deleting a facet promises its segments to a new one of the same name only
    // when the name gives the folder they were sorted into.
    #[tokio::test]
    async fn a_facet_says_whether_its_title_gives_its_folder_name() {
        let root = populated_root();
        let (_, made) = create_titled(root.path(), "工作").await;
        let made = made["facet"].as_str().expect("facet").to_owned();
        for (folder, title) in [
            // A folder name an earlier version gave this title, and a facet
            // the owner has renamed.
            ("caf", "Café"),
            ("job", "Office"),
            ("home", "Home"),
        ] {
            solstone_core_facets::create_facet(root.path(), folder, title, "", "", "", None)
                .expect("facet");
        }
        for (folder, gives) in [
            (made.as_str(), true),
            ("caf", false),
            ("job", false),
            ("home", true),
        ] {
            let response = shell_router(root.path())
                .oneshot(
                    Request::get(format!("/app/settings/api/facet/{folder}"))
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            let body: Value = serde_json::from_slice(
                &to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("JSON");
            assert_eq!(body["title_gives_name"], gives, "{folder}: {body}");
        }
    }

    #[tokio::test]
    async fn creating_a_facet_asks_search_to_sort_segments_by_facet_again() {
        let root = populated_root();
        let reclassify = || {
            solstone_core_indexer_store::todo::listed_attempts(
                root.path(),
                solstone_core_indexer_store::todo::Token::Reclassify,
            )
            .expect("read the work list")
        };
        assert_eq!(reclassify(), None);
        let response = shell_router(root.path())
            .oneshot(
                Request::post("/app/settings/api/facet")
                    .header("content-type", "application/json")
                    .body(Body::from(json!({"title": "Garden"}).to_string()))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), 201);
        assert!(reclassify().is_some());
    }

    #[tokio::test]
    async fn icon_clear_logs_a_null_new_value() {
        let root = populated_root();
        let response = shell_router(root.path())
            .oneshot(
                Request::put("/app/settings/api/facet/work-life")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"icon":""})).expect("JSON"),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), 200);
        let day = jiff::Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(root.path()))
            .strftime("%Y%m%d")
            .to_string();
        let log = fs::read_to_string(
            root.path()
                .join("facets/work-life/logs")
                .join(format!("{day}.jsonl")),
        )
        .expect("facet log");
        let line = log.lines().last().expect("facet update log");
        let action: Value = serde_json::from_str(line).expect("action JSON");
        assert!(action["params"]["changed_fields"]["icon"]["new"].is_null());
    }

    #[tokio::test]
    async fn clues_route_returns_ranked_listed_shared_and_muted_facets() {
        let root = populated_root();
        let entity_dir = root.path().join("entities/alice");
        fs::create_dir_all(&entity_dir).expect("entity dir");
        fs::write(
            entity_dir.join("entity.json"),
            r#"{"id":"alice","name":"Alice","type":"Person"}"#,
        )
        .expect("identity");
        for (facet, notes) in [("work-life", 3usize), ("zeta-project", 1usize)] {
            let link_dir = root
                .path()
                .join("facets")
                .join(facet)
                .join("entities/alice");
            fs::create_dir_all(&link_dir).expect("link dir");
            fs::write(link_dir.join("entity.json"), r#"{"entity_id":"alice"}"#).expect("link");
            let lines: Vec<String> = (1..=notes)
                .map(|i| format!(r#"{{"id":{i},"content":"note-{i}","observed_at":1000}}"#))
                .collect();
            fs::write(link_dir.join("observations.jsonl"), lines.join("\n") + "\n")
                .expect("observations");
        }

        let response = shell_router(root.path())
            .oneshot(
                Request::get("/app/settings/api/facets/clues")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), 200);
        let body: Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(body["cap"], 20);
        assert_eq!(body["active_facet_count"], 2);
        let facets = body["facets"].as_array().expect("facets");
        let work = facets
            .iter()
            .find(|f| f["name"] == "work-life")
            .expect("work");
        let zeta = facets
            .iter()
            .find(|f| f["name"] == "zeta-project")
            .expect("zeta");
        assert_eq!(work["listed"].as_array().unwrap().len(), 1);
        assert_eq!(work["listed"][0]["entity_id"], "alice");
        assert_eq!(work["listed"][0]["notes"], 3);
        assert_eq!(work["listed"][0]["total_notes"], 4);
        assert_eq!(zeta["listed"].as_array().unwrap().len(), 0);
        assert_eq!(zeta["shared"].as_array().unwrap().len(), 1);
        assert_eq!(zeta["shared"][0]["entity_id"], "alice");
        assert_eq!(zeta["shared"][0]["winner_facet"], "work-life");
        assert_eq!(zeta["shared"][0]["winner_in_top_20"], true);
        let muted = body["muted_facets"].as_array().expect("muted_facets");
        assert_eq!(muted.len(), 1);
        assert_eq!(muted[0]["name"], "muted-thing");
        assert_eq!(muted[0]["muted"], true);
    }
}
