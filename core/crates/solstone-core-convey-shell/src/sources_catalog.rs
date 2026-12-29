// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared read-only discovery catalog (`GET /app/sources/api/catalog`).
//!
//! Powers the Concept 1A `"add to your journal"` discovery band on `/app/sources/`
//! and the universal `+ add more` sheet across all native apps from one Rust
//! source of truth, server-localized via `ResponseLocale` with zero disk writes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use axum::extract::Extension;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_import_web::ImportRouteSlot;
use solstone_core_photos_library::{
    PhotosCatalogState, folder_photos_needs_attention, photos_catalog_status,
};
use solstone_core_settings_web::{
    CatalogSyncState, CatalogSyncStatus, GARMIN_AVAILABLE, bluesky_catalog_summary,
    email_catalog_status, email_microsoft_sign_in_offered, garmin_catalog_status_for,
    granola_catalog_status, plaud_catalog_status,
};
use solstone_core_sol_link::client_description::{StoredClientDescription, current_display_label};
use solstone_core_sol_link::client_description_store::read_descriptions;
use solstone_core_sol_link::client_status::{
    ClientAssessment, ClientInspection, inspect_clients_at,
};
use solstone_core_sol_link::source_declarations;

use crate::JournalRoot;
use crate::window_catalog::{response_locale, text};

const CATALOG_VERSION: u32 = 1;

/// Own-capture delivery channels whose carried kinds map to individual sources.
const OWN_CAPTURE_SOURCES: [&str; 3] = ["", "mobile", "mobile-segment"];

/// Canonical display ordering for active device source slugs.
const CANONICAL_DEVICE_SOURCE_ORDER: [&str; 15] = [
    "audio",
    "screen",
    "location",
    "calendar",
    "camera",
    "safari",
    "watch",
    "terminal",
    "browsers",
    "codex",
    "claude_code",
    "obsidian",
    "screenshots",
    "folders",
    "glow",
];

#[derive(Clone, Copy)]
struct DeviceSourceSpec {
    slug: &'static str,
    name_key: &'static str,
    desc_key: &'static str,
    icon: &'static str,
    platforms: &'static [&'static str],
    scope_key: &'static str,
    synonyms: &'static [&'static str],
}

/// Real shipped native device sources matching the cross-platform source
/// inventory plus desktop synced folders.
const DEVICE_SOURCES: &[DeviceSourceSpec] = &[
    DeviceSourceSpec {
        slug: "audio",
        name_key: "journal.window.sources.source.or.date.unit.label.audio",
        desc_key: "journal.window.sources.catalog.device.audio.desc",
        icon: "mic",
        platforms: &["ios", "ipados", "android", "macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.all.apps",
        synonyms: &["microphone", "voice", "sound", "recordings", "ambient"],
    },
    DeviceSourceSpec {
        slug: "screen",
        name_key: "journal.window.sources.source.or.date.unit.label.screen",
        desc_key: "journal.window.sources.catalog.device.screen.desc",
        icon: "monitor",
        platforms: &["ios", "ipados", "android", "macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.all.apps",
        synonyms: &["display", "apps", "windows", "activity"],
    },
    DeviceSourceSpec {
        slug: "location",
        name_key: "journal.window.sources.source.or.date.unit.label.location",
        desc_key: "journal.window.sources.catalog.device.location.desc",
        icon: "map-pin",
        platforms: &["ios", "ipados", "android"],
        scope_key: "journal.window.sources.catalog.scope.mobile",
        synonyms: &["places", "gps", "visits", "map", "travel"],
    },
    DeviceSourceSpec {
        slug: "calendar",
        name_key: "journal.window.sources.source.or.date.unit.label.calendar",
        desc_key: "journal.window.sources.catalog.device.calendar.desc",
        icon: "calendar",
        platforms: &["ios", "ipados", "android"],
        scope_key: "journal.window.sources.catalog.scope.mobile",
        synonyms: &[
            "events",
            "schedule",
            "meetings",
            "apple calendar",
            "google calendar",
            "ics",
        ],
    },
    DeviceSourceSpec {
        slug: "camera",
        name_key: "journal.window.sources.source.or.date.unit.label.camera",
        desc_key: "journal.window.sources.catalog.device.camera.desc",
        icon: "camera",
        platforms: &["android"],
        scope_key: "journal.window.sources.catalog.scope.android",
        synonyms: &["photos", "pictures", "android"],
    },
    DeviceSourceSpec {
        slug: "safari",
        name_key: "journal.window.sources.catalog.device.safari.name",
        desc_key: "journal.window.sources.catalog.device.safari.desc",
        icon: "globe",
        platforms: &["ios", "ipados"],
        scope_key: "journal.window.sources.catalog.scope.ios",
        synonyms: &["browser", "web", "pages", "reading", "ios"],
    },
    DeviceSourceSpec {
        slug: "watch",
        name_key: "journal.window.sources.source.or.date.unit.label.watch",
        desc_key: "journal.window.sources.catalog.device.watch.desc",
        icon: "watch",
        platforms: &["ios", "android"],
        scope_key: "journal.window.sources.catalog.scope.iphone.android",
        synonyms: &[
            "apple watch",
            "wear os",
            "garmin",
            "wrist",
            "voice",
            "recordings",
        ],
    },
    DeviceSourceSpec {
        slug: "terminal",
        name_key: "journal.window.sources.source.or.date.unit.label.terminal",
        desc_key: "journal.window.sources.catalog.device.terminal.desc",
        icon: "terminal",
        platforms: &["macos", "linux"],
        scope_key: "journal.window.sources.catalog.scope.mac.linux",
        synonyms: &["shell", "cli", "tmux", "command line", "coding"],
    },
    DeviceSourceSpec {
        slug: "browsers",
        name_key: "journal.window.sources.source.or.date.unit.label.browsers",
        desc_key: "journal.window.sources.catalog.device.browsers.desc",
        icon: "globe",
        platforms: &["macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.desktop",
        synonyms: &[
            "chrome", "safari", "firefox", "edge", "arc", "brave", "web", "pages",
        ],
    },
    DeviceSourceSpec {
        slug: "codex",
        name_key: "Codex",
        desc_key: "journal.window.sources.catalog.category.ai.chats",
        icon: "terminal",
        platforms: &["macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.desktop",
        synonyms: &["ai", "chat", "code"],
    },
    DeviceSourceSpec {
        slug: "claude_code",
        name_key: "Claude Code",
        desc_key: "journal.window.sources.catalog.category.ai.chats",
        icon: "terminal",
        platforms: &["macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.desktop",
        synonyms: &["ai", "chat", "code"],
    },
    DeviceSourceSpec {
        slug: "obsidian",
        name_key: "journal.window.sources.source.or.date.unit.label.obsidian",
        desc_key: "journal.window.sources.catalog.device.obsidian.desc",
        icon: "book-open",
        platforms: &["ios", "ipados", "android", "macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.all.apps",
        synonyms: &["vault", "markdown", "notes", "md", "wiki"],
    },
    DeviceSourceSpec {
        slug: "screenshots",
        name_key: "journal.window.sources.source.or.date.unit.label.screenshots",
        desc_key: "journal.window.sources.catalog.device.screenshots.desc",
        icon: "image",
        platforms: &["ios", "ipados", "android", "macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.all.apps",
        synonyms: &["screen grabs", "images", "pictures"],
    },
    DeviceSourceSpec {
        slug: "folders",
        name_key: "journal.window.sources.source.or.date.unit.label.folders",
        desc_key: "journal.window.sources.catalog.device.folders.desc",
        icon: "folder",
        platforms: &["ios", "ipados", "android", "macos", "windows", "linux"],
        scope_key: "journal.window.sources.catalog.scope.all.apps",
        synonyms: &["files", "directory", "local folders", "documents"],
    },
];

pub(crate) fn router(import_route: Option<Arc<ImportRouteSlot>>) -> Router {
    Router::new().route(
        "/app/sources/api/catalog",
        get(
            move |locale: Option<Extension<ResponseLocale>>,
                  root: Extension<Arc<JournalRoot>>,
                  basis: Extension<AccessBasis>,
                  fixed_clock: Option<Extension<crate::FixedClock>>| {
                api_catalog(locale, root, basis, fixed_clock, import_route.clone())
            },
        ),
    )
}

async fn api_catalog(
    locale: Option<Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    fixed_clock: Option<Extension<crate::FixedClock>>,
    import_route: Option<Arc<ImportRouteSlot>>,
) -> Response {
    match basis {
        AccessBasis::Localhost | AccessBasis::LinkedDevice { .. } => {}
        AccessBasis::PairingPeer { .. } => {
            return error_envelope(
                "owner_required",
                "Forbidden",
                "Open this from your journal or a paired device to view sources.",
                StatusCode::FORBIDDEN,
            )
            .into_response();
        }
    }
    let locale = response_locale(locale);
    let now = fixed_clock
        .and_then(|Extension(clock)| clock.0)
        .unwrap_or_else(jiff::Timestamp::now);
    match tokio::task::spawn_blocking(move || {
        build_catalog_payload(
            &root.0,
            import_route.as_deref(),
            locale,
            now,
            GARMIN_AVAILABLE,
            email_microsoft_sign_in_offered(),
        )
    })
    .await
    {
        Ok(payload) => Json(payload).into_response(),
        Err(_) => error_envelope(
            "catalog_read_failed",
            "Internal Server Error",
            "catalog read task failed",
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
    }
}

// Only journal-offered formats can become local discovery hints. The picker
// accepts additional files, and a single conversations.json needs both readers.
fn import_discovery(importers: &[Value]) -> Value {
    let offered = |slug: &str| importers.iter().any(|row| row["slug"] == slug);
    let takeout = |product: &str| {
        importers.iter().any(|row| {
            row["slug"] == "google_takeout"
                && row["family"].as_array().is_some_and(|family| {
                    family.iter().all(Value::is_string)
                        && family.iter().any(|member| member == product)
                })
        })
    };
    let formats: Vec<_> = [
        ("keep", takeout("Google Keep")),
        ("blogger", takeout("Blogger")),
        ("gemini", offered("gemini")),
        ("health", offered("apple_health")),
        ("journal", offered("apple_journal")),
        ("enex", offered("evernote")),
        ("chat", offered("chatgpt") && offered("claude")),
    ]
    .into_iter()
    .filter_map(|(kind, enabled)| enabled.then_some(kind))
    .collect();
    json!({"version": 1, "formats": formats})
}

pub(crate) fn build_catalog_payload(
    root: &Path,
    import_route: Option<&ImportRouteSlot>,
    locale: &str,
    now: jiff::Timestamp,
    garmin_available: bool,
    microsoft_email_offered: bool,
) -> Value {
    let on_phone = import_route.is_some();
    let syncs = build_syncs(root, locale, now, garmin_available, microsoft_email_offered);
    let repairs_count = syncs
        .iter()
        .filter(|sync| sync["status"].as_str() == Some("attention"))
        .count()
        + folder_photos_needs_attention(root)
        + crate::folders_source::non_photo_folders_needs_attention(root);
    let staged_reviews =
        solstone_core_import_web::catalog_staged_reviews(root, import_route, locale);
    let active_uploads_count = solstone_core_import_web::active_uploads_count(root);
    let categories = solstone_core_import_web::catalog_categories(locale);
    let importers = solstone_core_import_web::catalog_importers(locale, on_phone);
    let (devices, devices_unavailable, active_by_source) = build_devices(root, now);
    let device_sources = build_device_sources(locale, &active_by_source);

    let mut payload = json!({
        "version": CATALOG_VERSION,
        "waiting": {
            "repairs_count": repairs_count,
            "staged_reviews": staged_reviews,
            "active_uploads_count": active_uploads_count,
        },
        "syncs": syncs,
        "categories": categories,
        "importers": importers,
        "devices": devices,
        "devices_unavailable": devices_unavailable,
        "device_sources": device_sources,
    });
    if !on_phone {
        payload["import_discovery"] = import_discovery(&importers);
        #[cfg(feature = "host")]
        {
            payload["takeout_photos"] = json!({"version":2,"mode":"in_place","review":"dashboard"});
        }
    }
    payload
}

fn sync_wire_status(state: CatalogSyncState) -> &'static str {
    match state {
        CatalogSyncState::Connected => "connected",
        CatalogSyncState::SettingUp => "setting_up",
        CatalogSyncState::Paused => "paused",
        CatalogSyncState::Attention => "attention",
        CatalogSyncState::Disconnected => "disconnected",
        CatalogSyncState::Available => "available",
        CatalogSyncState::Off => "off",
    }
}

fn is_auth_attention_code(slug: &str, code: Option<&str>) -> bool {
    let Some(code) = code.map(str::trim) else {
        return false;
    };
    match slug {
        "email" => {
            matches!(
                code,
                "auth"
                    | "auth_failed"
                    | "reauth"
                    | "reauth_required"
                    | "password"
                    | "oauth"
                    | "token_expired"
                    | "sign_in_lost"
                    | "sign_in_memory_only"
                    | "credentials"
                    | "gmail_reauth"
            ) || code.contains("auth")
                || code.contains("sign_in")
                || code.contains("password")
                || code.contains("token")
        }
        "granola" => matches!(code, "key" | "invalid_key" | "access"),
        "plaud" => matches!(code, "auth" | "credentials_unreadable"),
        "oura" => matches!(code, "auth"),
        "garmin" => matches!(code, "key" | "invalid_key" | "access"),
        "home-assistant" => matches!(code, "login" | "changed"),
        "lunchmoney" => matches!(code, "token" | "changed"),
        _ => false,
    }
}

fn sync_status_label(locale: &str, slug: &str, status: &CatalogSyncStatus) -> String {
    let key = match status.state {
        CatalogSyncState::Connected => "journal.window.sources.catalog.sync.status.connected",
        CatalogSyncState::SettingUp => "journal.window.sources.catalog.sync.status.setting.up",
        CatalogSyncState::Paused => "journal.window.sources.catalog.sync.status.paused",
        CatalogSyncState::Disconnected => "journal.window.sources.catalog.sync.status.disconnected",
        CatalogSyncState::Available => "journal.window.sources.catalog.sync.status.available",
        CatalogSyncState::Off => "journal.window.sources.catalog.sync.status.off",
        CatalogSyncState::Attention => {
            if slug == "garmin" && status.attention_code.as_deref() == Some("key_expiring") {
                "journal.window.sources.catalog.sync.status.attention.expiring"
            } else if is_auth_attention_code(slug, status.attention_code.as_deref()) {
                "journal.window.sources.catalog.sync.status.attention"
            } else {
                "journal.window.sources.catalog.sync.status.attention.check"
            }
        }
    };
    text(locale, key)
}

fn sync_entry(
    locale: &str,
    slug: &str,
    name_key: &str,
    desc_key: &str,
    icon: &str,
    synonyms: &[&str],
    status: &CatalogSyncStatus,
) -> Value {
    let mut entry = json!({
        "slug": slug,
        "name": text(locale, name_key),
        "description": text(locale, desc_key),
        "icon": icon,
        "status": sync_wire_status(status.state),
        "status_label": sync_status_label(locale, slug, status),
        "href": format!("/app/sources/{slug}"),
        "synonyms": synonyms,
    });
    if let Some(code) = status.attention_code.as_deref()
        && let Some(obj) = entry.as_object_mut()
    {
        obj.insert("attention_code".to_owned(), json!(code));
    }
    entry
}

fn build_syncs(
    root: &Path,
    locale: &str,
    now: jiff::Timestamp,
    garmin_available: bool,
    microsoft_email_offered: bool,
) -> Vec<Value> {
    let mut syncs = Vec::with_capacity(6);

    let email = email_catalog_status(root);
    let email_synonyms: &[&str] = if microsoft_email_offered {
        &[
            "gmail",
            "outlook",
            "hotmail",
            "live",
            "msn",
            "microsoft",
            "imap",
            "mail",
            "inbox",
            "messages",
        ]
    } else {
        &["gmail", "imap", "mail", "inbox", "messages"]
    };
    syncs.push(sync_entry(
        locale,
        "email",
        "journal.window.sources.email.title",
        "journal.window.sources.catalog.sync.email.desc",
        "mail",
        email_synonyms,
        &email,
    ));

    let (bluesky_state, bluesky_attention_code, _bluesky_needs_attention) =
        bluesky_catalog_summary(root);
    let bluesky = CatalogSyncStatus {
        state: bluesky_state,
        attention_code: bluesky_attention_code,
    };
    syncs.push(sync_entry(
        locale,
        "bluesky",
        "journal.window.sources.bluesky.name",
        "journal.window.sources.bluesky.catalog.desc",
        "message-circle",
        &[
            "atmosphere",
            "atproto",
            "at protocol",
            "bsky",
            "standard.site",
            "whitewind",
            "articles",
            "posts",
            "replies",
            "likes",
            "reposts",
            "social",
        ],
        &bluesky,
    ));

    let (state, attention_code, _) =
        solstone_core_settings_web::home_assistant_catalog_summary(root);
    syncs.push(sync_entry(
        locale,
        "home-assistant",
        "journal.window.sources.ha.name",
        "journal.window.sources.ha.description",
        "house",
        &[
            "home assistant",
            "home automation",
            "presence",
            "doorbell",
            "doors",
            "locks",
            "alarm",
            "smart home",
        ],
        &CatalogSyncStatus {
            state,
            attention_code,
        },
    ));
    let (state, attention_code, _) = solstone_core_settings_web::lunchmoney_catalog_summary(root);
    syncs.push(sync_entry(
        locale,
        "lunchmoney",
        "journal.window.sources.lunchmoney.name",
        "journal.window.sources.lunchmoney.description",
        "book-open",
        &[
            "lunch money",
            "transactions",
            "finance",
            "bank",
            "cash",
            "cards",
        ],
        &CatalogSyncStatus {
            state,
            attention_code,
        },
    ));
    let photos = photos_catalog_status(root);
    let mapped_photos = CatalogSyncStatus {
        state: match photos.state {
            PhotosCatalogState::Connected => CatalogSyncState::Connected,
            PhotosCatalogState::SettingUp => CatalogSyncState::SettingUp,
            PhotosCatalogState::Paused => CatalogSyncState::Paused,
            PhotosCatalogState::Attention => CatalogSyncState::Attention,
            PhotosCatalogState::Disconnected => CatalogSyncState::Disconnected,
            PhotosCatalogState::Available => CatalogSyncState::Available,
            PhotosCatalogState::Off => CatalogSyncState::Off,
        },
        attention_code: photos.attention_reason,
    };
    syncs.push(sync_entry(
        locale,
        "photos",
        "journal.window.sources.photos.title",
        "journal.window.sources.catalog.sync.photos.desc",
        "image",
        &[
            "apple photos",
            "camera roll",
            "pictures",
            "icloud",
            "library",
            "photo library",
            "mac photos",
            "photos app",
        ],
        &mapped_photos,
    ));

    let granola = granola_catalog_status(root);
    syncs.push(sync_entry(
        locale,
        "granola",
        "journal.window.sources.syncs.provider.granola",
        "journal.window.sources.catalog.sync.granola.desc",
        "file-text",
        &["meetings", "notes", "transcripts"],
        &granola,
    ));

    if solstone_core_settings_web::OURA_AVAILABLE {
        syncs.push(sync_entry(
            locale,
            "oura",
            "journal.window.sources.oura.name",
            "journal.window.sources.oura.description",
            "heart",
            &["ring", "sleep", "body"],
            &solstone_core_settings_web::oura_catalog_status(root),
        ));
    }

    let plaud = plaud_catalog_status(root);
    syncs.push(sync_entry(
        locale,
        "plaud",
        "journal.window.sources.syncs.provider.plaud",
        "journal.window.sources.catalog.sync.plaud.desc",
        "mic",
        &["recorder", "voice", "audio", "transcripts"],
        &plaud,
    ));

    if let Some(garmin) = garmin_catalog_status_for(root, garmin_available, now) {
        syncs.push(sync_entry(
            locale,
            "garmin",
            "journal.window.sources.syncs.provider.garmin",
            "journal.window.sources.catalog.sync.garmin.desc",
            "watch",
            &["watch", "workouts", "running", "fitness", "sleep", "body"],
            &garmin,
        ));
    }

    syncs
}

fn kind_word(platform: &str, device_type: Option<&str>) -> &'static str {
    let device_type = device_type.map(str::trim).map(str::to_ascii_lowercase);
    match platform {
        "macos" => "mac",
        "ios" if device_type.as_deref() == Some("phone") => "iphone",
        "ios" | "ipados" if device_type.as_deref() == Some("tablet") => "ipad",
        "ios" => "iphone",
        "ipados" => "ipad",
        "android" if device_type.as_deref() == Some("phone") => "phone",
        "android" if device_type.as_deref() == Some("tablet") => "tablet",
        "android" => "phone",
        "windows" | "linux" => match device_type.as_deref() {
            Some("phone") => "phone",
            Some("tablet") => "tablet",
            _ => "computer",
        },
        "watchos" => "watch",
        _ => "",
    }
}

/// Normalize raw `source_delivery` / `carried_kinds` / `source_declarations` keys
/// into the single canonical device-source slug vocabulary shared by
/// `devices[].active_sources` and `device_sources[].active_on`.
fn canonical_device_source_slug(raw_key: &str, platform: &str) -> Option<String> {
    let trimmed = raw_key.trim().to_ascii_lowercase();
    if matches!(trimmed.as_str(), "" | "mobile" | "mobile-segment" | "share") {
        return None;
    }
    let normalized = match trimmed.as_str() {
        "glow" | "watch-glow" if !cfg!(feature = "glow-dev") => return None,
        "glow" | "watch-glow" => "glow",
        "audio" => "audio",
        "screen" => "screen",
        "location" => "location",
        "calendar" => "calendar",
        "camera" => "camera",
        "safari" => "safari",
        "browser" | "browsers" => {
            if matches!(platform, "ios" | "ipados") {
                "safari"
            } else {
                "browsers"
            }
        }
        "watch" | "watch-audio" => "watch",
        "terminal" | "tmux" => "terminal",
        "obsidian" => "obsidian",
        "screenshots" => "screenshots",
        "folder" | "folders" => "folders",
        _ => return Some(trimmed),
    };
    Some(normalized.to_owned())
}

fn active_sources_for_client(
    root: &Path,
    client: &ClientAssessment,
    platform: &str,
    declaration: Option<&source_declarations::Declaration>,
) -> Vec<String> {
    let mut found = BTreeSet::new();

    if let Some(decl) = declaration {
        for entry in &decl.sources {
            if matches!(
                entry.state,
                source_declarations::State::On
                    | source_declarations::State::Paused
                    | source_declarations::State::NeedsAttention
            ) && let Some(slug) = canonical_device_source_slug(&entry.source, platform)
            {
                found.insert(slug);
            }
        }
    }

    for (raw_source, row) in &client.source_delivery {
        if row.last_accepted_ingest_at.is_none() {
            continue;
        }
        if OWN_CAPTURE_SOURCES.contains(&raw_source.as_str()) {
            if let Some(segment) = row.last_accepted_segment.as_ref() {
                for kind in solstone_core_ingest::carried_kinds(
                    root,
                    &client.cid,
                    raw_source,
                    &segment.day,
                    &segment.name,
                ) {
                    if let Some(slug) = canonical_device_source_slug(kind.as_str(), platform) {
                        found.insert(slug);
                    }
                }
            }
            continue;
        }
        if let Some(slug) = canonical_device_source_slug(raw_source, platform) {
            found.insert(slug);
        }
    }

    let mut ordered = Vec::with_capacity(found.len());
    for canonical in CANONICAL_DEVICE_SOURCE_ORDER {
        if found.remove(canonical) {
            ordered.push(canonical.to_owned());
        }
    }
    ordered.extend(found);
    ordered
}

fn build_devices(
    root: &Path,
    now: jiff::Timestamp,
) -> (Vec<Value>, bool, BTreeMap<String, Vec<String>>) {
    let descriptions = match read_descriptions(root) {
        Ok(descriptions) => descriptions,
        Err(_) => {
            log::warn!("sources catalog could not read client descriptions");
            return (Vec::new(), true, BTreeMap::new());
        }
    };
    let declarations = source_declarations::read(root).unwrap_or_default();
    let now_ms = now.as_millisecond();
    match inspect_clients_at(root, now_ms) {
        ClientInspection::Empty { clients, .. } | ClientInspection::Ready { clients, .. } => {
            let mut active_by_source: BTreeMap<String, Vec<String>> = BTreeMap::new();
            let devices = clients
                .iter()
                .map(|client| {
                    let stored: Option<&StoredClientDescription> = descriptions.get(&client.cid);
                    let label = current_display_label(&client.client_entry, stored);
                    let reported = stored.and_then(|s| s.reported.as_ref());
                    let platform = reported
                        .and_then(|r| r.platform.as_deref())
                        .map(str::trim)
                        .map(str::to_ascii_lowercase)
                        .unwrap_or_default();
                    let device_type = reported.and_then(|r| r.device_type.as_deref());
                    let kind = kind_word(&platform, device_type);
                    let active_sources = active_sources_for_client(
                        root,
                        client,
                        &platform,
                        declarations.get(&client.cid),
                    );
                    for slug in &active_sources {
                        active_by_source
                            .entry(slug.clone())
                            .or_default()
                            .push(client.cid.clone());
                    }
                    json!({
                        "client_id": client.cid,
                        "label": label,
                        "platform": platform,
                        "kind": kind,
                        "last_seen_at": client.last_seen_at,
                        "active_sources": active_sources,
                    })
                })
                .collect();
            (devices, false, active_by_source)
        }
        ClientInspection::LedgerUnavailable { reason, .. } => {
            log::warn!("sources catalog could not read authorization ledger: {reason:?}");
            (Vec::new(), true, BTreeMap::new())
        }
    }
}

fn build_device_sources(
    locale: &str,
    active_by_source: &BTreeMap<String, Vec<String>>,
) -> Vec<Value> {
    let sources = DEVICE_SOURCES.iter().map(|spec| {
        let active_on = active_by_source.get(spec.slug).cloned().unwrap_or_default();
        json!({
            "slug": spec.slug,
            "name": match spec.slug {"codex"|"claude_code"=>spec.name_key.to_owned(),_=>text(locale, spec.name_key)},
            "description": text(locale, spec.desc_key),
            "icon": spec.icon,
            "platforms": spec.platforms,
            "scope_label": text(locale, spec.scope_key),
            "synonyms": spec.synonyms,
            "active_on": active_on,
        })
    });
    #[cfg(feature = "glow-dev")]
    let sources = sources.chain(std::iter::once(json!({
        "slug": "glow",
        "name": text(locale, "journal.window.sources.catalog.device.glow.name"),
        "description": text(locale, "journal.window.sources.catalog.device.glow.desc"),
        "icon": "sun",
        "platforms": ["ios", "ipados", "android", "macos", "windows", "linux"],
        "scope_label": text(locale, "journal.window.sources.catalog.scope.all.apps"),
        "synonyms": ["voice", "camera", "notes", "thoughts"],
        "active_on": active_by_source.get("glow").cloned().unwrap_or_default(),
    })));
    sources.collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    use axum::Extension;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use serde_json::{Value, json};
    use solstone_core_convey_http::coalesce::ResponseLocale;
    use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
    use solstone_core_convey_http::window_catalog::ENGLISH;
    use solstone_core_import_web::ImportRouteSlot;
    use solstone_core_sol_link::source_declarations::{self, Source, State};
    use tower::ServiceExt;

    use super::{build_catalog_payload, router};
    use crate::JournalRoot;

    fn fresh_journal() -> tempfile::TempDir {
        let dir = tempfile::TempDir::new().expect("journal root");
        fs::create_dir_all(dir.path().join("config")).expect("config dir");
        fs::write(
            dir.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1767225600}}"#,
        )
        .expect("journal config");
        dir
    }

    fn catalog_app(root: &Path, import_route: Option<Arc<ImportRouteSlot>>) -> axum::Router {
        router(import_route).layer(Extension(Arc::new(JournalRoot(root.to_path_buf()))))
    }

    async fn get_catalog(
        app: axum::Router,
        basis: AccessBasis,
        locale: Option<&'static str>,
    ) -> (StatusCode, Value) {
        let mut req = Request::get("/app/sources/api/catalog")
            .body(Body::empty())
            .expect("request");
        req.extensions_mut().insert(basis);
        if let Some(locale) = locale {
            req.extensions_mut().insert(ResponseLocale(locale));
        }
        let resp = app.oneshot(req).await.expect("response");
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX)
            .await
            .expect("body bytes");
        let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, value)
    }

    fn seed_staged_review(root: &Path, id: &str, hint: &str, preview: Option<Value>) {
        let dir = root.join("imports").join(id);
        fs::create_dir_all(&dir).expect("staged dir");
        let file = dir.join("export.zip");
        fs::write(&file, b"PK\x03\x04test").expect("payload");
        let source_hash = "a".repeat(64);
        let file_path = file.to_string_lossy().into_owned();
        let mut meta = json!({
            "import_id": id,
            "original_filename": "export.zip",
            "file_path": file_path,
            "file_size": 8,
            "source_hash": source_hash,
            "source_timestamp": id,
            "source_hint": hint,
            "confirmation_required": true,
            "saved_start": {
                "version": 1,
                "import_id": id,
                "source_hash": source_hash,
                "file_path": file_path,
                "file_size": 8,
                "consumed": false,
            },
        })
        .as_object()
        .cloned()
        .expect("meta object");
        if let Some(preview) = preview {
            meta.insert("preview".to_owned(), preview);
        }
        fs::write(
            dir.join("import.json"),
            serde_json::to_vec(&meta).expect("serialize meta"),
        )
        .expect("write import.json");
    }

    fn discovery_vectors() -> Value {
        serde_json::from_str(include_str!(
            "../../../../contracts/desktop-import/v1.vectors.json"
        ))
        .expect("desktop discovery contract")
    }

    #[test]
    fn discovery_requires_offered_formats_and_both_chat_readers() {
        for case in discovery_vectors()["projections"].as_array().unwrap() {
            assert_eq!(
                super::import_discovery(case["importers"].as_array().unwrap()),
                json!({"version": 1, "formats": case["formats"]}),
                "{case}"
            );
        }
    }

    #[tokio::test]
    async fn discovery_is_independent_of_locale_and_absent_from_embedded_catalog() {
        let journal = fresh_journal();
        let app = catalog_app(journal.path(), None);
        let linked = || AccessBasis::LinkedDevice {
            cid: LinkedDeviceCid::try_from(
                "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .unwrap(),
            carrier: Carrier::Direct,
            leaf_spki: vec![0x30, 0x00],
        };
        let de = crate::window_catalog::packaged_locale(Some("de"));
        assert_ne!(de, ENGLISH);
        let (status, german) = get_catalog(app.clone(), linked(), Some(de)).await;
        assert_eq!(status, StatusCode::OK);
        let (status, english) = get_catalog(app, linked(), Some(ENGLISH)).await;
        assert_eq!(status, StatusCode::OK);
        assert_ne!(english["categories"], german["categories"]);
        for body in [&english, &german] {
            assert_eq!(body["version"], 1);
            assert_eq!(body["import_discovery"], discovery_vectors()["desktop"]);
            #[cfg(feature = "host")]
            assert_eq!(
                body["takeout_photos"],
                json!({"version":2,"mode":"in_place","review":"dashboard"})
            );
        }
        let embedded = catalog_app(journal.path(), Some(Arc::new(ImportRouteSlot::new())));
        let (status, mobile) = get_catalog(embedded, linked(), None).await;
        assert_eq!(status, StatusCode::OK);
        assert!(mobile.get("import_discovery").is_none());
        assert!(mobile.get("takeout_photos").is_none());
    }

    #[tokio::test]
    async fn catalog_auth_allows_localhost_and_linked_device_and_forbids_pairing_peer() {
        let journal = fresh_journal();
        let app = catalog_app(journal.path(), None);

        let (local_status, local_body) =
            get_catalog(app.clone(), AccessBasis::Localhost, None).await;
        assert_eq!(local_status, StatusCode::OK);
        assert_eq!(local_body["version"], 1);

        let cid = LinkedDeviceCid::try_from(
            "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .expect("valid cid");
        let (linked_status, linked_body) = get_catalog(
            app.clone(),
            AccessBasis::LinkedDevice {
                cid,
                carrier: Carrier::Direct,
                leaf_spki: vec![0x30, 0x00],
            },
            None,
        )
        .await;
        assert_eq!(linked_status, StatusCode::OK);
        assert_eq!(linked_body["version"], 1);

        let (peer_status, peer_body) = get_catalog(
            app,
            AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            },
            None,
        )
        .await;
        assert_eq!(peer_status, StatusCode::FORBIDDEN);
        assert_eq!(peer_body["reason_code"], "owner_required");
        assert_eq!(peer_body["error"], "Forbidden");
    }

    #[tokio::test]
    async fn catalog_schema_importers_and_mobile_capability_gates() {
        let journal = fresh_journal();
        let now = jiff::Timestamp::from_second(1_796_400_000).expect("timestamp");
        let desktop = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);

        assert_eq!(desktop["version"], 1);
        assert_eq!(desktop["waiting"]["repairs_count"], 0);
        assert_eq!(desktop["waiting"]["active_uploads_count"], 0);
        assert_eq!(desktop["waiting"]["staged_reviews"], json!([]));
        assert_eq!(desktop["devices_unavailable"], false);
        assert_eq!(desktop["devices"], json!([]));

        // Photos is always present (available on an empty journal); Garmin hides when unavailable.
        let syncs = desktop["syncs"].as_array().expect("syncs array");
        let sync_slugs: Vec<&str> = syncs
            .iter()
            .filter_map(|row| row["slug"].as_str())
            .collect();
        assert!(sync_slugs.contains(&"email"));
        assert!(sync_slugs.contains(&"home-assistant"));
        assert!(sync_slugs.contains(&"bluesky"));
        assert!(sync_slugs.contains(&"granola"));
        assert!(sync_slugs.contains(&"plaud"));
        let bluesky_row = syncs.iter().find(|r| r["slug"] == "bluesky").unwrap();
        assert_eq!(bluesky_row["status"], "available");
        assert_eq!(bluesky_row["icon"], "message-circle");
        assert_eq!(bluesky_row["href"], "/app/sources/bluesky");
        assert!(
            !bluesky_row["status_label"]
                .as_str()
                .unwrap_or("")
                .is_empty()
        );
        assert!(!bluesky_row["name"].as_str().unwrap_or("").is_empty());
        assert!(!bluesky_row["description"].as_str().unwrap_or("").is_empty());
        let bsky_syns: Vec<&str> = bluesky_row["synonyms"]
            .as_array()
            .expect("bluesky synonyms")
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert!(bsky_syns.contains(&"atmosphere"));
        assert!(bsky_syns.contains(&"standard.site"));
        assert!(bsky_syns.contains(&"whitewind"));
        assert_eq!(sync_slugs.iter().filter(|&&s| s == "photos").count(), 1);
        let photos_row = syncs.iter().find(|r| r["slug"] == "photos").unwrap();
        assert_eq!(photos_row["status"], "available");
        assert_eq!(photos_row["href"], "/app/sources/photos");
        assert!(!sync_slugs.contains(&"garmin"));

        // Generic catch-alls excluded from importers[]; old_blogs & google_takeout families intact.
        let importers = desktop["importers"].as_array().expect("importers array");
        let importer_slugs: Vec<&str> = importers
            .iter()
            .filter_map(|row| row["slug"].as_str())
            .collect();
        for catchall in ["document", "image", "recording", "quick"] {
            assert!(!importer_slugs.contains(&catchall), "excluded {catchall}");
        }
        assert!(importer_slugs.contains(&"apple_health"));

        let apple_health = importers
            .iter()
            .find(|row| row["slug"] == "apple_health")
            .expect("apple_health on desktop");
        assert_eq!(apple_health["heavy_desktop"], true);

        let old_blogs = importers
            .iter()
            .find(|row| row["slug"] == "old_blogs")
            .expect("old_blogs");
        assert_eq!(old_blogs["icon"], "rss");
        assert_eq!(
            old_blogs["family"],
            json!([
                "WordPress",
                "Blogger",
                "Tumblr",
                "LiveJournal",
                "Dreamwidth"
            ])
        );

        let takeout = importers
            .iter()
            .find(|row| row["slug"] == "google_takeout")
            .expect("google_takeout");
        assert_eq!(takeout["family"], json!(["Google Keep", "Blogger"]));

        // Categories wire slugs match importer categories.
        let category_slugs: Vec<&str> = desktop["categories"]
            .as_array()
            .expect("categories")
            .iter()
            .filter_map(|row| row["slug"].as_str())
            .collect();
        assert!(category_slugs.contains(&"popular"));
        assert!(category_slugs.contains(&"all"));

        // Embedded mobile (import_route present) omits apple_health.
        let route = Arc::new(ImportRouteSlot::new());
        let mobile =
            build_catalog_payload(journal.path(), Some(&route), ENGLISH, now, false, false);
        let mobile_slugs: Vec<&str> = mobile["importers"]
            .as_array()
            .expect("mobile importers")
            .iter()
            .filter_map(|row| row["slug"].as_str())
            .collect();
        assert!(!mobile_slugs.contains(&"apple_health"));
        assert!(mobile_slugs.contains(&"day_one"));
    }

    #[tokio::test]
    async fn catalog_honors_response_locale_while_keeping_wire_slugs_stable() {
        let journal = fresh_journal();
        let app = catalog_app(journal.path(), None);

        let (en_status, en) = get_catalog(app.clone(), AccessBasis::Localhost, Some(ENGLISH)).await;
        assert_eq!(en_status, StatusCode::OK);

        let alt_locale = solstone_core_convey_http::window_catalog::packaged_locale(Some("en-XA"));
        let (alt_status, alt) = get_catalog(app, AccessBasis::Localhost, Some(alt_locale)).await;
        assert_eq!(alt_status, StatusCode::OK);

        // Wire slugs and category slugs stay invariant across locales.
        let en_sync_slugs: Vec<_> = en["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["slug"].as_str().unwrap())
            .collect();
        let alt_sync_slugs: Vec<_> = alt["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["slug"].as_str().unwrap())
            .collect();
        assert_eq!(en_sync_slugs, alt_sync_slugs);

        let en_imp_cats: Vec<_> = en["importers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["slug"].clone(), r["categories"].clone()))
            .collect();
        let alt_imp_cats: Vec<_> = alt["importers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["slug"].clone(), r["categories"].clone()))
            .collect();
        assert_eq!(en_imp_cats, alt_imp_cats);

        let en_email_name = en["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "email")
            .unwrap()["name"]
            .as_str()
            .unwrap();
        let alt_email_name = alt["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "email")
            .unwrap()["name"]
            .as_str()
            .unwrap();
        assert_eq!(
            alt_email_name,
            crate::window_catalog::text(alt_locale, "journal.window.sources.email.title")
        );

        let en_day_one_desc = en["importers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "day_one")
            .unwrap()["description"]
            .as_str()
            .unwrap();
        let alt_day_one_desc = alt["importers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "day_one")
            .unwrap()["description"]
            .as_str()
            .unwrap();
        assert_eq!(
            alt_day_one_desc,
            crate::window_catalog::text(
                alt_locale,
                "journal.window.import.source.day.one.description"
            )
        );
        if alt_locale != ENGLISH {
            assert_ne!(en_email_name, alt_email_name);
            assert_ne!(en_day_one_desc, alt_day_one_desc);
        }
    }

    #[test]
    fn catalog_matches_badges_attention_parity_and_handles_corrupt_or_expiring_sync_states() {
        let now = jiff::Timestamp::from_second(1_796_400_000).expect("timestamp");

        // 1. Disconnected Granola with stale error stays available and repairs_count == 0.
        let j1 = fresh_journal();
        fs::create_dir_all(j1.path().join("imports")).unwrap();
        fs::write(
            j1.path().join("imports/granola-source.json"),
            serde_json::to_vec(&json!({ "error": "stale error from before disconnect" })).unwrap(),
        )
        .unwrap();
        let p1 = build_catalog_payload(j1.path(), None, ENGLISH, now, false, false);
        let granola1 = p1["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "granola")
            .unwrap();
        assert_eq!(granola1["status"], "available");
        assert_eq!(p1["waiting"]["repairs_count"], 0);
        assert!(!solstone_core_settings_web::granola_needs_attention(
            j1.path()
        ));

        // 2. Connected Granola with corrupt state.json reports attention and repairs_count == 1.
        let j2 = fresh_journal();
        fs::write(
            j2.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": 1767225600 },
                "granola": { "api_key": "grn_test_key" }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::create_dir_all(j2.path().join("imports")).unwrap();
        fs::write(j2.path().join("imports/granola-source.json"), b"{corrupt").unwrap();
        let p2 = build_catalog_payload(j2.path(), None, ENGLISH, now, false, false);
        let granola2 = p2["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "granola")
            .unwrap();
        assert_eq!(granola2["status"], "attention");
        assert_eq!(p2["waiting"]["repairs_count"], 1);
        assert!(solstone_core_settings_web::granola_needs_attention(
            j2.path()
        ));

        // 3. Photos visible with corrupt selection/decisions.json stays O(1), returns cleanly,
        //    and matches photos_needs_attention.
        let j3 = fresh_journal();
        let photos_sel = j3.path().join("config/photos-library/selection");
        fs::create_dir_all(&photos_sel).unwrap();
        fs::write(
            j3.path().join("config/photos-library/state.json"),
            br#"{"last_error":"storage busy"}"#,
        )
        .unwrap();
        fs::write(photos_sel.join("decisions.json"), b"{not valid json").unwrap();
        let p3 = build_catalog_payload(j3.path(), None, ENGLISH, now, false, false);
        let photos3 = p3["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "photos")
            .expect("photos visible");
        let expected_attention = solstone_core_photos_library::photos_needs_attention(j3.path());
        assert_eq!(
            photos3["status"] == "attention",
            expected_attention,
            "photos catalog attention must match photos_needs_attention"
        );

        // 4. Garmin key expiring soon sets attention and uses expiring status label.
        let j4 = fresh_journal();
        let expiring_date = (now + jiff::SignedDuration::from_hours(48))
            .strftime("%Y-%m-%d")
            .to_string();
        fs::write(
            j4.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": 1767225600 },
                "garmin": {
                    "api_key": "gk_test_key",
                    "key_expires_on": expiring_date
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let p4 = build_catalog_payload(j4.path(), None, ENGLISH, now, true, false);
        let garmin4 = p4["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "garmin")
            .expect("garmin shown when enabled");
        assert_eq!(garmin4["status"], "attention");
        assert_eq!(
            garmin4["status_label"],
            crate::window_catalog::text(
                ENGLISH,
                "journal.window.sources.catalog.sync.status.attention.expiring"
            )
        );
        assert_eq!(p4["waiting"]["repairs_count"], 1);

        // 5. Explicit photos_library.enabled: false keeps one Photos entry with status "off"
        //    and repairs_count == 0; turned_off.json reports status "disconnected".
        let j5 = fresh_journal();
        fs::write(
            j5.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": { "completed_at": 1767225600 },
                "photos_library": { "enabled": false }
            }))
            .unwrap(),
        )
        .unwrap();
        let p5 = build_catalog_payload(j5.path(), None, ENGLISH, now, false, false);
        let p5_photos: Vec<_> = p5["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["slug"] == "photos")
            .collect();
        assert_eq!(p5_photos.len(), 1);
        assert_eq!(p5_photos[0]["status"], "off");
        assert_eq!(
            p5_photos[0]["status_label"],
            crate::window_catalog::text(ENGLISH, "journal.window.sources.catalog.sync.status.off")
        );
        assert_eq!(p5["waiting"]["repairs_count"], 0);
        assert!(!solstone_core_photos_library::photos_needs_attention(
            j5.path()
        ));

        let j6 = fresh_journal();
        fs::create_dir_all(j6.path().join("config/photos")).unwrap();
        fs::write(
            j6.path().join("config/photos/turned_off.json"),
            br#"{"turned_off_at":"2026-12-01T00:00:00Z"}"#,
        )
        .unwrap();
        let p6 = build_catalog_payload(j6.path(), None, ENGLISH, now, false, false);
        let p6_photos = p6["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["slug"] == "photos")
            .expect("photos entry present when turned off");
        assert_eq!(p6_photos["status"], "disconnected");
        assert_eq!(p6["waiting"]["repairs_count"], 0);
    }

    #[test]
    fn catalog_reports_waiting_staged_reviews_nullable_counts_and_active_uploads() {
        let journal = fresh_journal();
        let now = jiff::Timestamp::from_second(1_796_400_000).expect("timestamp");

        // Pre-preview staged review (days/thoughts null) and post-preview staged review.
        seed_staged_review(journal.path(), "20261204_100000", "day_one", None);
        seed_staged_review(
            journal.path(),
            "20261204_100500",
            "google_takeout",
            Some(json!({ "size": { "days": 5, "estimated_thoughts": 12 } })),
        );

        // One open partial upload under imports/.uploads/<upload_id>/meta.json.
        let upload_id = "550e8400-e29b-41d4-a716-446655440000";
        let upload_dir = journal.path().join("imports/.uploads").join(upload_id);
        fs::create_dir_all(&upload_dir).unwrap();
        fs::write(upload_dir.join("payload.part"), vec![0_u8; 50]).unwrap();
        let now_ms = jiff::Timestamp::now().as_millisecond();
        fs::write(
            upload_dir.join("meta.json"),
            serde_json::to_vec(&json!({
                "schema_version": 1,
                "upload_id": upload_id,
                "client_item_id": "item-open-1",
                "filename": "archive.zip",
                "original_filename": "archive.zip",
                "mime_type": "application/zip",
                "total_bytes": 100,
                "next_offset": 50,
                "sha256": null,
                "sha256_midstate_hex": "0".repeat(64),
                "sha256_blocks_bytes": 0,
                "sha256_tail_hex": "",
                "created_at_ms": now_ms - 1_000,
                "last_activity_at_ms": now_ms,
                "expires_at_ms": now_ms + 3_600_000,
                "imported_via": "browser",
                "device_noun": "browser",
                "source_hint": null,
                "data": {}
            }))
            .unwrap(),
        )
        .unwrap();

        let payload = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        assert_eq!(payload["waiting"]["active_uploads_count"], 1);
        let reviews = payload["waiting"]["staged_reviews"]
            .as_array()
            .expect("staged_reviews array");
        assert_eq!(reviews.len(), 2);

        let takeout = reviews
            .iter()
            .find(|r| r["id"] == "20261204_100500")
            .expect("takeout review");
        assert_eq!(takeout["source"], "google_takeout");
        assert_eq!(takeout["href"], "/app/import/20261204_100500");
        assert_eq!(takeout["days"], 5);
        assert_eq!(takeout["thoughts"], 12);

        let day_one = reviews
            .iter()
            .find(|r| r["id"] == "20261204_100000")
            .expect("day_one review");
        assert_eq!(day_one["source"], "day_one");
        assert!(day_one["days"].is_null());
        assert!(day_one["thoughts"].is_null());
    }

    #[test]
    fn catalog_normalizes_device_source_aliases_merges_declarations_and_flags_unavailable_ledger() {
        let journal = fresh_journal();
        let now = jiff::Timestamp::from_second(1_796_400_000).expect("timestamp");
        let mac_cid = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
        let ios_cid = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

        let link = journal.path().join("link");
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("authorized_clients.json"),
            serde_json::to_vec(&json!([
                {
                    "fingerprint": mac_cid,
                    "device_label": "work mac",
                    "paired_at": "2026-08-13T00:00:00Z",
                    "instance_id": "mac-inst",
                    "role": "observer",
                    "network": "home",
                    "kind": "cert"
                },
                {
                    "fingerprint": ios_cid,
                    "device_label": "my iphone",
                    "paired_at": "2026-08-13T00:00:00Z",
                    "instance_id": "ios-inst",
                    "role": "observer",
                    "network": "home",
                    "kind": "cert"
                }
            ]))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            solstone_core_sol_link::client_description_store::client_descriptions_path(
                journal.path(),
            ),
            serde_json::to_vec(&json!({
                mac_cid: {
                    "protocol_version": 1,
                    "revision": 1,
                    "owner_label": null,
                    "updated_at": "2026-12-04T10:00:00Z",
                    "reported": {
                        "name": "work mac",
                        "platform": "macos",
                        "device_type": "computer",
                        "app_id": null,
                        "app_version": null
                    }
                },
                ios_cid: {
                    "protocol_version": 1,
                    "revision": 1,
                    "owner_label": null,
                    "updated_at": "2026-12-04T10:00:00Z",
                    "reported": {
                        "name": "my iphone",
                        "platform": "ios",
                        "device_type": "phone",
                        "app_id": null,
                        "app_version": null
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            link.join("devices.json"),
            serde_json::to_vec(&json!({
                mac_cid: {
                    "last_seen_at": "2026-12-04T10:00:00Z",
                    "sources": {
                        "tmux": { "last_accepted_ingest_at": "2026-12-04T09:50:00Z" },
                        "browser": { "last_accepted_ingest_at": "2026-12-04T09:51:00Z" },
                        "folder": { "last_accepted_ingest_at": "2026-12-04T09:52:00Z" }
                    }
                },
                ios_cid: {
                    "last_seen_at": "2026-12-04T10:00:00Z",
                    "sources": {
                        "browser": { "last_accepted_ingest_at": "2026-12-04T09:50:00Z" },
                        "watch-audio": { "last_accepted_ingest_at": "2026-12-04T09:51:00Z" }
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();

        // Declared-only sources: audio (On) and obsidian (Paused) should appear; undeclared location stays inactive.
        source_declarations::replace(
            journal.path(),
            ios_cid,
            vec![
                Source {
                    source: "audio".to_owned(),
                    state: State::On,
                    detail: None,
                },
                Source {
                    source: "obsidian".to_owned(),
                    state: State::Paused,
                    detail: None,
                },
            ],
            "2026-12-04T10:00:00Z".to_owned(),
        )
        .unwrap();

        let payload = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        assert_eq!(payload["devices_unavailable"], false);
        let devices = payload["devices"].as_array().unwrap();
        let mac = devices
            .iter()
            .find(|d| d["client_id"] == mac_cid)
            .expect("mac device");
        assert_eq!(mac["kind"], "mac");
        assert_eq!(
            mac["active_sources"],
            json!(["terminal", "browsers", "folders"])
        );

        let ios = devices
            .iter()
            .find(|d| d["client_id"] == ios_cid)
            .expect("ios device");
        assert_eq!(ios["kind"], "iphone");
        assert_eq!(
            ios["active_sources"],
            json!(["audio", "safari", "watch", "obsidian"])
        );

        let device_sources = payload["device_sources"].as_array().unwrap();
        let active_on = |slug: &str| -> &Value {
            &device_sources
                .iter()
                .find(|s| s["slug"] == slug)
                .unwrap_or_else(|| panic!("missing device_source {slug}"))["active_on"]
        };
        assert_eq!(active_on("terminal"), &json!([mac_cid]));
        assert_eq!(active_on("browsers"), &json!([mac_cid]));
        assert_eq!(active_on("folders"), &json!([mac_cid]));
        assert_eq!(active_on("safari"), &json!([ios_cid]));
        assert_eq!(active_on("watch"), &json!([ios_cid]));
        assert_eq!(active_on("audio"), &json!([ios_cid]));
        assert_eq!(active_on("obsidian"), &json!([ios_cid]));
        assert_eq!(active_on("location"), &json!([]));

        // Unreadable authorization ledger sets devices_unavailable = true while syncs/importers succeed.
        fs::write(link.join("authorized_clients.json"), b"{corrupt").unwrap();
        let degraded = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        assert_eq!(degraded["devices_unavailable"], true);
        assert_eq!(degraded["devices"], json!([]));
        assert!(!degraded["importers"].as_array().unwrap().is_empty());
    }

    #[test]
    fn catalog_waiting_repairs_count_tracks_folder_photos_needs_attention() {
        let journal = fresh_journal();
        let now = jiff::Timestamp::from_second(1_796_400_000).expect("timestamp");
        let cid = "sha256:cccc111111111111111111111111111111111111111111111111111111111111";
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config").join("journal.json"),
            br#"{"folder_photos":{"enabled":true}}"#,
        )
        .unwrap();
        let store = solstone_core_photos_library::default_photo_receipt_store(journal.path());
        solstone_core_photos_library::folder_scan_start(
            journal.path(),
            cid,
            solstone_core_photos_library::FolderScanStartRequest {
                folder_id: "f-cat-attn".to_owned(),
                scan_id: Some("sc-1".to_owned()),
                activate: true,
                display_name: Some("Drive".to_owned()),
                device_name: Some("Linux".to_owned()),
                device_kind: Some("linux".to_owned()),
                access_state: "authorized".to_owned(),
                total_items: 0,
                interpretation: Some(
                    solstone_core_format::photo_collection::FolderInterpretation::Mixed,
                ),
                keep_originals: Some(false),
                facet: None,
                recognized_export: None,
            },
        )
        .unwrap();
        // Unplugged drive (`volume_offline`) stays calm and does not increment repairs_count.
        solstone_core_photos_library::folder_update_status(
            journal.path(),
            cid,
            solstone_core_photos_library::FolderStatusUpdateRequest {
                folder_id: "f-cat-attn".to_owned(),
                access_state: Some("unavailable".to_owned()),
                attention_code: Some("volume_offline".to_owned()),
                ..Default::default()
            },
            store.as_ref(),
        )
        .unwrap();
        let offline = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        assert_eq!(offline["waiting"]["repairs_count"], 0);

        // Genuine permission loss (`grant_lost`) increments repairs_count when enabled.
        solstone_core_photos_library::folder_update_status(
            journal.path(),
            cid,
            solstone_core_photos_library::FolderStatusUpdateRequest {
                folder_id: "f-cat-attn".to_owned(),
                access_state: Some("denied".to_owned()),
                attention_code: Some("grant_lost".to_owned()),
                ..Default::default()
            },
            store.as_ref(),
        )
        .unwrap();

        let on = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        assert_eq!(on["waiting"]["repairs_count"], 1);

        fs::write(
            journal.path().join("config").join("journal.json"),
            br#"{"folder_photos":{"enabled":false}}"#,
        )
        .unwrap();
        let off = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        assert_eq!(off["waiting"]["repairs_count"], 0);
    }

    #[cfg(feature = "host")]
    #[test]
    fn catalog_counts_non_photo_folder_attention_without_double_counting_photo_folders() {
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
        use solstone_core_sol_link::source_declarations::{self, Source, State};

        let journal = fresh_journal();
        let root = journal.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"folder_photos":{"enabled":true}}"#,
        )
        .unwrap();
        let now = jiff::Timestamp::from_second(1_796_400_000).expect("timestamp");
        let cid = "sha256:4444444444444444444444444444444444444444444444444444444444444444";
        AuthorizationLedger::new(root)
            .add(ClientEntry::new(
                cid,
                "studio",
                "2026-11-20T00:00:00Z",
                "inst-2",
                ClientRole::Roleless,
            ))
            .unwrap();
        let folder_dir = root.join("config/folders/f-notes");
        fs::create_dir_all(&folder_dir).unwrap();
        fs::write(
            folder_dir.join("folder.json"),
            serde_json::to_vec(&json!({
                "v": 1,
                "id": "notes-5555",
                "name": "Notes",
                "facet": null,
                "kinds": ["notes"],
                "devices": { cid: "2026-11-27T17:00:00Z" },
                "last_synced_at": "2026-11-27T17:00:00Z",
                "event_count": 1
            }))
            .unwrap(),
        )
        .unwrap();
        source_declarations::replace(
            root,
            cid,
            vec![Source {
                source: "folder".to_owned(),
                state: State::NeedsAttention,
                detail: Some("notes-5555".to_owned()),
            }],
            "2026-11-27T17:05:00Z".to_owned(),
        )
        .unwrap();

        let one = build_catalog_payload(root, None, ENGLISH, now, false, false);
        assert_eq!(one["waiting"]["repairs_count"], 1);

        // Adding photo-collection attention on the same folder still yields 1, not 2.
        let store = solstone_core_photos_library::default_photo_receipt_store(root);
        solstone_core_photos_library::folder_update_status(
            root,
            cid,
            solstone_core_photos_library::FolderStatusUpdateRequest {
                folder_id: "notes-5555".to_owned(),
                display_name: Some("Notes".to_owned()),
                device_name: Some("studio".to_owned()),
                device_kind: Some("linux".to_owned()),
                access_state: Some("denied".to_owned()),
                attention_code: Some("grant_lost".to_owned()),
                ..Default::default()
            },
            store.as_ref(),
        )
        .unwrap();
        let deduped = build_catalog_payload(root, None, ENGLISH, now, false, false);
        assert_eq!(deduped["waiting"]["repairs_count"], 1);
    }

    #[test]
    fn catalog_glow_device_source_is_localized_ordered_and_feature_gated() {
        let journal = fresh_journal();
        let now = jiff::Timestamp::from_second(1_796_400_000).expect("timestamp");
        let cid = "sha256:3333333333333333333333333333333333333333333333333333333333333333";
        let link = journal.path().join("link");
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("authorized_clients.json"),
            serde_json::to_vec(&json!([{
                "fingerprint": cid,
                "device_label": "my iphone",
                "paired_at": "2026-08-13T00:00:00Z",
                "instance_id": "ios-inst",
                "role": "observer",
                "network": "home",
                "kind": "cert"
            }]))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            link.join("devices.json"),
            serde_json::to_vec(&json!({
                cid: {
                    "last_seen_at": "2026-12-04T10:00:00Z",
                    "sources": {
                        "aaa_custom": { "last_accepted_ingest_at": "2026-12-04T09:50:00Z" },
                        "glow": { "last_accepted_ingest_at": "2026-12-04T09:52:00Z" }
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let payload = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        let device_sources = payload["device_sources"].as_array().unwrap();
        let glow_card = device_sources.iter().find(|s| s["slug"] == "glow");
        let device = payload["devices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["client_id"] == cid)
            .expect("device entry");
        let active_sources: Vec<&str> = device["active_sources"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();

        if cfg!(feature = "glow-dev") {
            let card = glow_card.expect("glow device_source card present when glow-dev is enabled");
            assert_eq!(
                card["name"].as_str(),
                Some(
                    super::text(ENGLISH, "journal.window.sources.catalog.device.glow.name")
                        .as_str()
                )
            );
            assert_eq!(
                card["description"].as_str(),
                Some(
                    super::text(ENGLISH, "journal.window.sources.catalog.device.glow.desc")
                        .as_str()
                )
            );
            let synonyms: Vec<&str> = card["synonyms"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .collect();
            assert!(
                !synonyms.is_empty(),
                "glow synonyms populated for discovery search"
            );
            assert!(synonyms.contains(&"voice") && synonyms.contains(&"thoughts"));
            assert_eq!(card["active_on"], json!([cid]));
            // Canonical order places glow ahead of unlisted keys like aaa_custom.
            assert_eq!(active_sources, vec!["glow", "aaa_custom"]);
        } else {
            assert!(
                glow_card.is_none(),
                "glow card omitted when glow-dev is off"
            );
            assert_eq!(active_sources, vec!["aaa_custom"]);
        }

        // Watch-glow alone folds into the canonical "glow" source when glow-dev is enabled,
        // and stays completely hidden when glow-dev is off.
        let watch_journal = fresh_journal();
        let watch_link = watch_journal.path().join("link");
        fs::create_dir_all(&watch_link).unwrap();
        fs::write(
            watch_link.join("authorized_clients.json"),
            serde_json::to_vec(&json!([{
                "fingerprint": cid,
                "device_label": "my iphone",
                "paired_at": "2026-08-13T00:00:00Z",
                "instance_id": "ios-inst",
                "role": "observer",
                "network": "home",
                "kind": "cert"
            }]))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            watch_link.join("devices.json"),
            serde_json::to_vec(&json!({
                cid: {
                    "last_seen_at": "2026-12-04T10:00:00Z",
                    "sources": {
                        "watch-glow": { "last_accepted_ingest_at": "2026-12-04T09:53:00Z" }
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let watch_payload =
            build_catalog_payload(watch_journal.path(), None, ENGLISH, now, false, false);
        let watch_device = watch_payload["devices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["client_id"] == cid)
            .expect("watch device entry");
        let watch_active: Vec<&str> = watch_device["active_sources"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if cfg!(feature = "glow-dev") {
            assert_eq!(watch_active, vec!["glow"]);
            let card = watch_payload["device_sources"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["slug"] == "glow")
                .expect("glow card");
            assert_eq!(card["active_on"], json!([cid]));
        } else {
            assert!(watch_active.is_empty(), "{watch_active:?}");
        }
    }

    #[tokio::test]
    async fn email_catalog_description_and_outlook_synonyms_follow_offer_flag() {
        let journal = fresh_journal();
        let now = jiff::Timestamp::from_second(1_767_225_600).unwrap();

        let dark = build_catalog_payload(journal.path(), None, ENGLISH, now, false, false);
        let dark_email = dark["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["slug"] == "email")
            .expect("email sync row");
        assert_eq!(
            dark_email["description"].as_str(),
            Some(super::text(ENGLISH, "journal.window.sources.catalog.sync.email.desc").as_str())
        );
        let dark_synonyms: Vec<&str> = dark_email["synonyms"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for base in ["gmail", "imap", "mail", "inbox", "messages"] {
            assert!(dark_synonyms.contains(&base), "missing base synonym {base}");
        }
        for ms in ["outlook", "hotmail", "live", "msn", "microsoft"] {
            assert!(
                !dark_synonyms.contains(&ms),
                "unexpected Microsoft synonym {ms} while dark"
            );
        }

        let offered = build_catalog_payload(journal.path(), None, ENGLISH, now, false, true);
        let offered_email = offered["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["slug"] == "email")
            .expect("email sync row");
        assert_eq!(offered_email["description"], dark_email["description"]);
        let offered_synonyms: Vec<&str> = offered_email["synonyms"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for expected in [
            "gmail",
            "outlook",
            "hotmail",
            "live",
            "msn",
            "microsoft",
            "imap",
            "mail",
            "inbox",
            "messages",
        ] {
            assert!(
                offered_synonyms.contains(&expected),
                "missing synonym {expected} when Outlook is offered"
            );
        }

        for tag in ["de", "es-419"] {
            let loc = crate::window_catalog::packaged_locale(Some(tag));
            let localized = build_catalog_payload(journal.path(), None, loc, now, false, true);
            let email_row = localized["syncs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["slug"] == "email")
                .expect("localized email sync row");
            assert_eq!(
                email_row["description"].as_str(),
                Some(super::text(loc, "journal.window.sources.catalog.sync.email.desc").as_str())
            );
            assert_ne!(email_row["description"], dark_email["description"]);
        }

        let app = catalog_app(journal.path(), None);
        let (status, route_body) = get_catalog(app, AccessBasis::Localhost, Some(ENGLISH)).await;
        assert_eq!(status, StatusCode::OK);
        let route_email = route_body["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["slug"] == "email")
            .expect("route email sync row");
        let expected_from_flag = build_catalog_payload(
            journal.path(),
            None,
            ENGLISH,
            now,
            super::GARMIN_AVAILABLE,
            super::email_microsoft_sign_in_offered(),
        );
        let expected_email = expected_from_flag["syncs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["slug"] == "email")
            .expect("expected email sync row");
        assert_eq!(route_email["synonyms"], expected_email["synonyms"]);
        assert_eq!(route_email["description"], expected_email["description"]);
    }

    #[test]
    fn is_auth_attention_code_classifies_home_assistant_and_lunchmoney_auth_faults() {
        assert!(super::is_auth_attention_code(
            "home-assistant",
            Some("login")
        ));
        assert!(super::is_auth_attention_code(
            "home-assistant",
            Some("changed")
        ));
        assert!(!super::is_auth_attention_code(
            "home-assistant",
            Some("offline")
        ));
        assert!(super::is_auth_attention_code("lunchmoney", Some("token")));
        assert!(super::is_auth_attention_code("lunchmoney", Some("changed")));
        assert!(!super::is_auth_attention_code(
            "lunchmoney",
            Some("limited")
        ));
    }
}
