// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_convey_http::window_catalog::{strings, text};

use std::path::PathBuf;

use axum::{body::Bytes, response::Response};
use serde_json::{Map, Value, json};
use solstone_core_journal_config::{
    IDENTITY_REGION_KEY, REGIONS, configured_region_from_config, host_region, parse_region,
    week_start_for_region,
};
use solstone_core_journal_config_write::{
    BoundConfigRefusal, JournalConfigMutation, LockError, LockOptions, mutate_journal_config,
    mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::ExistingParentLockError;
use solstone_core_journal_io::whole_journal_restore::TargetUseOwner;
use solstone_core_system::stt_backend_choice::{SttRuntimeKind, stt_host_policy};

use crate::{
    http::{
        config_busy, invalid_config_value, json_response, missing_request_body,
        missing_required_field, owner_voice_consent_required, settings_operation_failed,
    },
    ocr_packs::OcrPacksService,
    request_body::{JsonBody, json_body},
    speech_packs::{
        SpeechPacksService, begin_bound_speech_use,
        drive_waiting_intents_after_auto_download_enabled, hold_speech_pack_policy_lock,
        revalidate_root, speech_error,
    },
};

// Compatibility-only declaration retained by the 2026-09-10 support-client
// excision decision. These stored keys are neither projected nor writable.
#[allow(dead_code)]
const RETIRED_SUPPORT_CONFIG_KEYS: &[&str] =
    &["enabled", "proactive", "anonymous_feedback", "portal_url"];

pub async fn get(locale: &str, journal_root: PathBuf) -> Response {
    let config = solstone_core_journal_config::read_journal_config(&journal_root)
        .expect("session gate handled corrupt config")
        .config
        .unwrap_or_default();
    match project_public_config(config) {
        Ok(config) => json_response(Value::Object(config)),
        Err(()) => settings_operation_failed(locale),
    }
}

/// `GET /app/settings/api/journal-language`: what the language picker offers.
pub async fn journal_language(locale: &str, journal_root: PathBuf) -> Response {
    let Ok(read) = solstone_core_journal_config::read_journal_config(&journal_root) else {
        return settings_operation_failed(locale);
    };
    json_response(profile_choices(
        &read.config.unwrap_or_default(),
        solstone_core_journal_config::packaged_locales(),
        host_region(),
    ))
}

fn profile_choices(
    config: &Map<String, Value>,
    packaged: &[&'static str],
    device: Option<&str>,
) -> Value {
    let mut choices = journal_language_choice(config, packaged);
    let first = |code: &str| week_start_for_region(code).to_sunday_zero_offset();
    let days: Map<_, _> = REGIONS
        .iter()
        .map(|code| (code.to_string(), json!(first(code))))
        .collect();
    choices["region"] = json!({
        "selected": configured_region_from_config(config),
        "device": device,
        "automatic": first(device.unwrap_or_default()),
        "days": days,
    });
    choices
}

/// Use the configured language for recognition even when generated text stays
/// in English. Keep the picker hidden on English-only builds.
fn journal_language_choice(config: &Map<String, Value>, packaged: &[&'static str]) -> Value {
    // Each is named in its own language, never translated: an owner finds theirs
    // by the name they read it in.
    let options: Vec<Value> = solstone_core_journal_config::LANGUAGES
        .iter()
        .filter(|language| packaged.contains(&language.tag))
        .map(|language| {
            let mut option = json!({ "tag": language.tag, "name": language.native_name });
            if let Some(portal) = solstone_core_journal_config::portal_language(language.tag) {
                option["portal_language"] = portal.into();
            }
            if speech_would_wait(language.tag) {
                option["speech_waits"] = true.into();
            }
            option
        })
        .collect();
    if options.len() < 2 {
        return json!({ "options": [], "selected": "en-US" });
    }
    let selected =
        solstone_core_journal_config::configured_language_from_config_for(config, packaged)
            .unwrap_or("en-US");
    json!({ "options": options, "selected": selected })
}

/// Whether picking this journal language would make new recordings wait: speech in it isn't
/// offered yet.
fn speech_would_wait(tag: &str) -> bool {
    solstone_core_journal_config::speech_language::ReleaseCatalog::default()
        .waits_until_offered(tag)
}

fn processing_validation_detail(
    locale: &str,
    error: solstone_core_journal_config::processing::ProcessingValidationError,
) -> String {
    use solstone_core_journal_config::processing::ProcessingValidationError;
    match error {
        ProcessingValidationError::NotObject => text(
            locale,
            "journal.window.settings.config.detail.processing.not.object",
        ),
        ProcessingValidationError::HistoryConfirmedNotBoolean => text(
            locale,
            "journal.window.settings.config.detail.processing.history.confirmed.boolean",
        ),
        ProcessingValidationError::InvalidMode => text(
            locale,
            "journal.window.settings.config.detail.processing.mode.invalid",
        ),
        ProcessingValidationError::UnloadWhenIdleNotBoolean => text(
            locale,
            "journal.window.settings.config.detail.processing.unload.when.idle.boolean",
        ),
        ProcessingValidationError::PauseOnBatteryNotBoolean => text(
            locale,
            "journal.window.settings.config.detail.processing.pause.on.battery.boolean",
        ),
        ProcessingValidationError::GateNotObject => text(
            locale,
            "journal.window.settings.config.detail.processing.gate.not.object",
        ),
        ProcessingValidationError::ConditionNotObject(name) => strings(
            locale,
            "journal.window.settings.config.detail.processing.condition.not.object",
            [("name", name)],
        ),
        ProcessingValidationError::ConditionEnabledNotBoolean(name) => strings(
            locale,
            "journal.window.settings.config.detail.processing.condition.enabled.boolean",
            [("name", name)],
        ),
        ProcessingValidationError::TimeWindowFieldFormat(key) => strings(
            locale,
            "journal.window.settings.config.detail.processing.time.window.format",
            [("key", key)],
        ),
    }
}

/// A partial update keeps the other condition and its unspecified fields.
fn merge_processing(target: &mut Map<String, Value>, patch: &Map<String, Value>) {
    for key in [
        "mode",
        "history_confirmed",
        "unload_when_idle",
        "pause_on_battery",
    ] {
        if let Some(value) = patch.get(key) {
            target.insert(key.into(), value.clone());
        }
    }
    if let Some(gate_patch) = patch.get("gate").and_then(Value::as_object) {
        let gate = target.entry("gate").or_insert_with(|| json!({}));
        if !gate.is_object() {
            *gate = json!({});
        }
        let gate = gate.as_object_mut().expect("object");
        for (name, condition_patch) in gate_patch {
            if !matches!(name.as_str(), "time_window" | "display_powersave") {
                continue;
            }
            let condition = gate.entry(name.clone()).or_insert_with(|| json!({}));
            if !condition.is_object() {
                *condition = json!({});
            }
            let condition = condition.as_object_mut().expect("object");
            for (key, value) in condition_patch.as_object().expect("validated condition") {
                condition.insert(key.clone(), value.clone());
            }
        }
    }
}

/// The write closure's refusal when voice-only transcription is turned on without consent.
const OWNER_VOICE_CONSENT_REFUSAL: &str = "owner voice consent required";

/// The face pass runs in describe on desktop journals only; a phone journal never offers it.
pub(crate) const FACES_AVAILABLE: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Off, then the three budgets an owner can choose on the "your own model" lane.
const BYO_THINKING_BUDGETS: [u64; 4] = [0, 8192, 16384, 32768];

fn normalize_identity_language(value: &Value, packaged: &[&'static str]) -> Option<Value> {
    let raw = value.as_str()?.trim();
    if raw.is_empty() {
        return Some(Value::String(String::new()));
    }
    packaged
        .iter()
        .copied()
        .find(|tag| tag.eq_ignore_ascii_case(raw))
        .map(|tag| Value::String(tag.to_owned()))
}

enum NormalizedTranscribeLanguage {
    Clear,
    Set(String),
}

fn normalize_transcribe_language_with(
    value: &Value,
    catalog: &solstone_core_journal_config::speech_language::ReleaseCatalog,
    os: &str,
    arch: &str,
    active_lane: solstone_core_journal_config::speech_language::ActiveSpeechLane,
    hosted_caps: &solstone_core_system::speech_routing::HostedSpeechCapabilities,
) -> Result<NormalizedTranscribeLanguage, ()> {
    use solstone_core_journal_config::speech_language::{
        CanonicalizeOutcome, canonicalize_speech_language,
    };
    match value {
        Value::Null => Ok(NormalizedTranscribeLanguage::Clear),
        Value::String(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(NormalizedTranscribeLanguage::Clear);
            }
            let CanonicalizeOutcome::Known { canonical, .. } =
                canonicalize_speech_language(trimmed)
            else {
                return Err(());
            };
            let hosted_admits = solstone_core_system::speech_routing::hosted_admits_catalog_tag(
                catalog,
                hosted_caps,
                canonical,
            );
            let Some(availability) =
                catalog.evaluate(canonical, os, arch, active_lane, hosted_admits)
            else {
                return Err(());
            };
            if !availability.is_selectable() {
                return Err(());
            }
            Ok(NormalizedTranscribeLanguage::Set(canonical.to_owned()))
        }
        _ => Err(()),
    }
}

pub(crate) async fn update_with_speech_packs_and_ocr(
    locale: &str,
    journal_root: PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    speech_packs: SpeechPacksService,
    ocr_packs: OcrPacksService,
    body: Bytes,
) -> Response {
    update_inner(
        locale,
        journal_root,
        target_use,
        lock_options,
        body,
        solstone_core_journal_config::packaged_locales(),
        speech_packs,
        ocr_packs,
    )
    .await
}

#[cfg(test)]
async fn update_with_packaged(
    locale: &str,
    journal_root: PathBuf,
    lock_options: LockOptions,
    body: Bytes,
    packaged: &[&'static str],
) -> Response {
    let target_use = TargetUseOwner::new(&journal_root);
    update_inner(
        locale,
        journal_root,
        target_use,
        lock_options,
        body,
        packaged,
        SpeechPacksService::dark(),
        OcrPacksService::dark(false),
    )
    .await
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
async fn update_with_packaged_and_speech(
    locale: &str,
    journal_root: PathBuf,
    lock_options: LockOptions,
    body: Bytes,
    packaged: &[&'static str],
    speech_catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    hosted_caps: solstone_core_system::speech_routing::HostedSpeechCapabilities,
    os: &'static str,
    arch: &'static str,
) -> Response {
    let target_use = TargetUseOwner::new(&journal_root);
    let mut service = SpeechPacksService::dark();
    service.catalog = speech_catalog;
    service.hosted_caps = hosted_caps;
    service.os = os;
    service.arch = arch;
    update_inner(
        locale,
        journal_root,
        target_use,
        lock_options,
        body,
        packaged,
        service,
        OcrPacksService::dark(false),
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn update_inner(
    locale: &str,
    journal_root: PathBuf,
    target_use: TargetUseOwner,
    lock_options: LockOptions,
    body: Bytes,
    packaged: &[&'static str],
    speech_packs: SpeechPacksService,
    ocr_packs: OcrPacksService,
) -> Response {
    let JsonBody::Value(request) = json_body(body) else {
        return missing_request_body(locale);
    };
    let Some(request) = request.as_object() else {
        return invalid_config_value(
            locale,
            text(
                locale,
                "journal.window.settings.config.detail.request.must.be.an.object",
            ),
        );
    };
    if request.is_empty() {
        return missing_request_body(locale);
    }
    // Only the settings page's confirmation step sends this; it is never stored.
    let owner_voice_consent = request.get("owner_voice_consent") == Some(&Value::Bool(true));
    let mut section = request
        .get("section")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let mut data = request
        .get("data")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if let (Some(section), Some(key), Some(value)) = (
        section.as_deref(),
        request.get("key").and_then(Value::as_str),
        request.get("value"),
    ) && data.is_empty()
    {
        data.insert(key.to_owned(), value.clone());
        let _ = section;
    }
    if section.is_none()
        && let Some(identity) = request.get("identity").and_then(Value::as_object)
    {
        section = Some("identity".to_owned());
        data = identity.clone();
    }
    let Some(section) = section else {
        return missing_required_field(
            locale,
            text(
                locale,
                "journal.window.settings.config.detail.no.section.specified",
            ),
        );
    };
    let allowed: &[&str] = match section.as_str() {
        "identity" => &[
            "name",
            "preferred",
            "bio",
            "pronouns",
            "aliases",
            "email_addresses",
            "timezone",
            IDENTITY_REGION_KEY,
            solstone_core_journal_config::IDENTITY_LANGUAGE_KEY,
        ],
        "transcribe" => &[
            "backend",
            "preserve_all",
            "confidential_audio",
            "owner_voice_only",
            solstone_core_journal_config::speech_language::TRANSCRIBE_LANGUAGE_KEY,
            solstone_core_journal_config::speech_language::TRANSCRIBE_SPEECH_PACKS_KEY,
        ],
        "ocr" => &[solstone_core_journal_config::ocr_packs::OCR_PACKS_KEY],
        "env" => &["PLAUD_ACCESS_TOKEN"],
        // Photo suggestions for people, from faces in meetings.
        "faces" => &["enabled"],
        "processing" => &[],
        // The "your own model" thinking budget: one value for the lane.
        "providers" => &["byo_thinking_budget"],
        // Days before the trash erases what is put in it from now on.
        "trash" => &[
            solstone_core_trash::ERASE_AFTER_DAYS_KEY,
            solstone_core_trash::ERASE_FROM_BACKUPS_KEY,
        ],
        _ => {
            return invalid_config_value(
                locale,
                strings(
                    locale,
                    "journal.window.settings.config.detail.unknown.section",
                    [("section", &section)],
                ),
            );
        }
    };
    if section == "transcribe" {
        if let Some(error) = data.get("backend").and_then(|value| {
            backend_validation_error_on(locale, value, std::env::consts::OS, std::env::consts::ARCH)
        }) {
            return invalid_config_value(locale, error);
        }
        if let Some(device) = data
            .get("parakeet-cpp")
            .and_then(Value::as_object)
            .and_then(|nested| nested.get("device"))
            && !matches!(device.as_str(), Some("auto" | "cpu"))
        {
            // The transcribe stage refuses any other value at run time.
            return invalid_config_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.config.detail.transcribe.parakeet.cpp.device.must.be",
                ),
            );
        }
        for key in ["preserve_all", "confidential_audio", "owner_voice_only"] {
            if data.contains_key(key) && !data[key].is_boolean() {
                return invalid_config_value(
                    locale,
                    strings(
                        locale,
                        "journal.window.settings.config.detail.transcribe.boolean",
                        [("field", &format!("transcribe.{key}"))],
                    ),
                );
            }
        }
        if let Some(speech_packs) =
            data.get(solstone_core_journal_config::speech_language::TRANSCRIBE_SPEECH_PACKS_KEY)
        {
            let Some(obj) = speech_packs.as_object() else {
                return invalid_config_value(
                    locale,
                    text(
                        locale,
                        "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                    ),
                );
            };
            // Only `auto_download` is writable via generic Settings config PUT; per-language
            // opt-out changes must go through explicit speech-pack install/cancel/remove actions
            // so switching settings can never silently lift an opt-out.
            for (k, v) in obj {
                if k
                    != solstone_core_journal_config::speech_language::SPEECH_PACKS_AUTO_DOWNLOAD_KEY
                    || !v.is_boolean()
                {
                    return invalid_config_value(
                        locale,
                        text(
                            locale,
                            "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                        ),
                    );
                }
            }
        }
    }
    if section == "ocr"
        && let Some(ocr_packs_val) =
            data.get(solstone_core_journal_config::ocr_packs::OCR_PACKS_KEY)
    {
        let Some(obj) = ocr_packs_val.as_object() else {
            return invalid_config_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                ),
            );
        };
        // Only `auto_download` is writable via generic Settings config PUT; per-pack
        // opt-out changes must go through explicit OCR-pack install/cancel/remove routes.
        for (k, v) in obj {
            if k != solstone_core_journal_config::ocr_packs::OCR_PACKS_AUTO_DOWNLOAD_KEY
                || !v.is_boolean()
            {
                return invalid_config_value(
                    locale,
                    text(
                        locale,
                        "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                    ),
                );
            }
        }
    }
    if section == "faces"
        && let Some(enabled) = data.get("enabled")
    {
        if !enabled.is_boolean() {
            return invalid_config_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.config.detail.faces.enabled.must.be.a.boolean",
                ),
            );
        }
        if enabled == &Value::Bool(true) && !FACES_AVAILABLE {
            return invalid_config_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.config.detail.photo.suggestions.run.only.in.a",
                ),
            );
        }
    }
    if section == "providers"
        && data.get("byo_thinking_budget").is_some_and(|value| {
            !value
                .as_u64()
                .is_some_and(|budget| BYO_THINKING_BUDGETS.contains(&budget))
        })
    {
        return invalid_config_value(
            locale,
            text(
                locale,
                "journal.window.settings.config.detail.providers.byo.thinking.budget.must.be",
            ),
        );
    }
    if section == "identity" {
        for key in ["name", "preferred"] {
            if let Some(raw) = data.get(key).and_then(Value::as_str) {
                match solstone_core_journal_config::validate_owner_name(raw) {
                    Ok(_) | Err(solstone_core_journal_config::OwnerNameError::Empty) => {}
                    Err(solstone_core_journal_config::OwnerNameError::PathShaped) => {
                        return invalid_config_value(
                            locale,
                            text(
                                locale,
                                "journal.window.settings.config.detail.owner.name.must.not.be.a",
                            ),
                        );
                    }
                    Err(solstone_core_journal_config::OwnerNameError::ControlChars) => {
                        return invalid_config_value(
                            locale,
                            text(
                                locale,
                                "journal.window.settings.config.detail.owner.name.invalid",
                            ),
                        );
                    }
                    Err(solstone_core_journal_config::OwnerNameError::Placeholder) => {
                        return invalid_config_value(
                            locale,
                            text(
                                locale,
                                "journal.window.settings.config.detail.owner.name.placeholder",
                            ),
                        );
                    }
                }
            }
        }
    }
    if section == "identity"
        && let Some(timezone) = data.get("timezone")
        && !timezone.as_str().is_some_and(|zone| {
            zone.trim().is_empty() || solstone_core_journal_config::parse_zone(zone).is_some()
        })
    {
        return invalid_config_value(
            locale,
            text(
                locale,
                "journal.window.settings.config.detail.home.timezone.must.be.a.name",
            ),
        );
    }
    let normalized_language = if section == "identity"
        && let Some(language) = data.get(solstone_core_journal_config::IDENTITY_LANGUAGE_KEY)
    {
        let Some(canonical) = normalize_identity_language(language, packaged) else {
            return invalid_config_value(
                locale,
                text(
                    locale,
                    "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                ),
            );
        };
        Some(canonical)
    } else {
        None
    };
    if section == "processing"
        && let Err(error) = solstone_core_journal_config::processing::validate_processing_typed(
            Some(&Value::Object(data.clone())),
        )
    {
        return invalid_config_value(locale, processing_validation_detail(locale, error));
    }
    if section == solstone_core_trash::SETTINGS_SECTION
        && let Some(days) = data.get(solstone_core_trash::ERASE_AFTER_DAYS_KEY)
        && !days.as_u64().is_some_and(|days| {
            (u64::from(solstone_core_trash::MIN_ERASE_AFTER_DAYS)
                ..=u64::from(solstone_core_trash::MAX_ERASE_AFTER_DAYS))
                .contains(&days)
        })
    {
        return invalid_config_value(
            locale,
            strings(
                locale,
                "journal.window.settings.config.detail.erase.window.days",
                [
                    (
                        "min",
                        &solstone_core_trash::MIN_ERASE_AFTER_DAYS.to_string(),
                    ),
                    (
                        "max",
                        &solstone_core_trash::MAX_ERASE_AFTER_DAYS.to_string(),
                    ),
                ],
            ),
        );
    }
    if section == solstone_core_trash::SETTINGS_SECTION
        && data
            .get(solstone_core_trash::ERASE_FROM_BACKUPS_KEY)
            .is_some_and(|value| !value.is_boolean())
    {
        return invalid_config_value(
            locale,
            text(
                locale,
                "journal.window.settings.config.detail.also.removing.erased.things.from.backups",
            ),
        );
    }
    let mut data_for_write = data.clone();
    if section == "identity"
        && let Some(value) = data_for_write.get_mut(IDENTITY_REGION_KEY)
        && !value.is_null()
    {
        let Some(code) = value.as_str().and_then(parse_region) else {
            return crate::http::invalid_config_field(
                locale,
                Some(IDENTITY_REGION_KEY),
                text(locale, "journal.window.settings.region.invalid"),
            );
        };
        *value = code.into();
    }
    if let Some(canonical) = normalized_language {
        data_for_write.insert(
            solstone_core_journal_config::IDENTITY_LANGUAGE_KEY.to_owned(),
            canonical,
        );
    }
    let section_for_write = section.clone();
    let touches_speech_packs = section == "transcribe"
        && data_for_write.contains_key(
            solstone_core_journal_config::speech_language::TRANSCRIBE_SPEECH_PACKS_KEY,
        );

    let ConfigMutationValues {
        config,
        changed_fields,
        previous_identity_names,
        previous_identity_emails,
        old_identity_language,
        new_identity_language,
        old_ocr_auto_download,
        new_ocr_auto_download,
        ..
    } = if touches_speech_packs {
        let locale_owned = locale.to_owned();
        let journal_root_blocking = journal_root.clone();
        let blocking_result = tokio::task::spawn_blocking(move || -> ConfigBlockingResult {
            let (_target_guard, root) =
                begin_bound_speech_use(&target_use, &journal_root_blocking)?;
            let policy_lock = hold_speech_pack_policy_lock(&root, lock_options)?;
            revalidate_root(&root)?;
            let serving_binding =
                solstone_core_system::speech_routing::journal_binding_id_for(root.canonical_path());
            crate::speech_packs::materialize_pending_cold_cancel_receipts(
                &root,
                &serving_binding,
                &speech_packs,
                lock_options,
            )?;
            let root_for_checkpoint = std::sync::Arc::clone(&root);
            let checkpoint = move || {
                root_for_checkpoint
                    .revalidate_canonical_binding()
                    .map_err(|_| "journal_binding_mismatch".to_owned())
            };
            let tx =
                mutate_journal_config_at_root_checked(&root, lock_options, &checkpoint, |config| {
                    apply_settings_config_mutation(
                        config,
                        &locale_owned,
                        &section_for_write,
                        allowed,
                        &data_for_write,
                        owner_voice_consent,
                        &speech_packs.catalog,
                        &speech_packs.hosted_caps,
                        speech_packs.os,
                        speech_packs.arch,
                    )
                })
                .map_err(|error| {
                    if root.revalidate_canonical_binding().is_err() {
                        return Box::new(speech_error(
                            axum::http::StatusCode::CONFLICT,
                            "journal_binding_mismatch",
                            "This settings view is showing a different journal.",
                            "journal root binding changed during config write",
                        ));
                    }
                    Box::new(match error {
                        BoundConfigRefusal::Lock(ExistingParentLockError::Timeout(_)) => {
                            config_busy(&locale_owned)
                        }
                        _ => settings_operation_failed(&locale_owned),
                    })
                })?;
            let values = match tx.value {
                Ok(values) => values,
                Err(error) if error == OWNER_VOICE_CONSENT_REFUSAL => {
                    return Err(Box::new(owner_voice_consent_required(&locale_owned)));
                }
                Err(error) => return Err(Box::new(invalid_config_value(&locale_owned, error))),
            };
            if values.old_auto_download != values.new_auto_download {
                revalidate_root(&root)?;
                speech_packs
                    .control
                    .on_auto_download_changed(&serving_binding, values.new_auto_download);
                // Release ONLY L2 policy lock while keeping L1 `_target_guard` held so
                // `ensure_demand` acquires L2 cleanly without self-deadlock and restore stays
                // fenced across waiting-intent scans and wakes.
                drop(policy_lock);
                if values.new_auto_download {
                    drive_waiting_intents_after_auto_download_enabled(&root, &speech_packs);
                }
            } else {
                drop(policy_lock);
            }
            Ok(values)
        })
        .await;
        match blocking_result {
            Ok(Ok(values)) => values,
            Ok(Err(response)) => return *response,
            Err(_) => return settings_operation_failed(locale),
        }
    } else {
        let speech_catalog = speech_packs.catalog;
        let hosted_caps = speech_packs.hosted_caps;
        let os = speech_packs.os;
        let arch = speech_packs.arch;
        let result = mutate_journal_config(&journal_root, lock_options, move |config| {
            apply_settings_config_mutation(
                config,
                locale,
                &section_for_write,
                allowed,
                &data_for_write,
                owner_voice_consent,
                &speech_catalog,
                &hosted_caps,
                os,
                arch,
            )
        });
        match result {
            Ok(value) => match value.value {
                Ok(values) => values,
                Err(error) if error == OWNER_VOICE_CONSENT_REFUSAL => {
                    return owner_voice_consent_required(locale);
                }
                Err(error) => return invalid_config_value(locale, error),
            },
            Err(error) => {
                return match error {
                    solstone_core_journal_config_write::ConfigMutationError::Lock(
                        LockError::Timeout(_),
                    ) => config_busy(locale),
                    _ => settings_operation_failed(locale),
                };
            }
        }
    };
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if (section == "transcribe"
        && ["confidential_audio", "backend", "language", "speech_packs"]
            .iter()
            .any(|key| changed_fields.contains_key(*key)))
        || (section == "identity" && old_identity_language != new_identity_language)
    {
        let journal_root = journal_root.clone();
        tokio::task::spawn_blocking(move || {
            solstone_core_system::speech_routing::ask_to_recheck_waiting_speech(&journal_root)
        });
    }
    if section == "identity" && old_identity_language != new_identity_language {
        ocr_packs.backend.on_language_changed(
            &journal_root,
            old_identity_language.as_deref(),
            new_identity_language.as_deref(),
        );
    }
    if section == "ocr" && old_ocr_auto_download != new_ocr_auto_download {
        ocr_packs
            .backend
            .on_auto_download_changed(&journal_root, new_ocr_auto_download);
    }
    if section == "identity"
        && solstone_core_entity::sync_configured_principal(
            &journal_root,
            &previous_identity_names,
            &previous_identity_emails,
        )
        .is_err()
    {
        return settings_operation_failed(locale);
    }
    // Calendar days and connection times follow the zone: a full pass brings
    // them current now rather than at the daily check.
    if changed_fields.contains_key("timezone")
        && let Err(error) = solstone_core_indexer_store::todo::enqueue_token(
            &journal_root,
            solstone_core_indexer_store::todo::Token::ScanFull,
        )
    {
        log::warn!(target: "solstone::indexer", "search pass after a zone change not queued: {error}");
    }
    if !changed_fields.is_empty() {
        let owner_voice_enabled = changed_fields
            .get("owner_voice_only")
            .is_some_and(|change| change["new"] == Value::Bool(true));
        let log_fields = if section == "env" {
            changed_fields
                .keys()
                .map(|key| (key.clone(), json!({"old":"***","new":"***"})))
                .collect::<Map<_, _>>()
        } else {
            changed_fields
        };
        let mut log_body = json!({"changed_fields": log_fields});
        if section == "transcribe" && owner_voice_consent && owner_voice_enabled {
            log_body["consent"] = json!("owner_confirmed");
        }
        if let Err(error) = solstone_core_facets::append_action_log(
            &journal_root,
            None,
            "app",
            "settings",
            &format!("{section}_update"),
            log_body,
        ) {
            let saved: Vec<_> = log_fields.keys().map(String::as_str).collect();
            return crate::http::history_unconfirmed(locale, &saved, &saved, false, error);
        }
    }
    let key_validation = config
        .get("service_key_validation")
        .and_then(Value::as_object)
        .and_then(|values| values.get("plaud"))
        .cloned()
        .map(|value| json!({"plaud": value}))
        .unwrap_or_else(|| json!({}));
    match project_public_config(config.clone()) {
        Ok(public) => json_response(
            json!({"config": public, "key_validation": key_validation, "success": true}),
        ),
        Err(()) => settings_operation_failed(locale),
    }
}

type ConfigBlockingResult = Result<ConfigMutationValues, Box<Response>>;

struct ConfigMutationValues {
    config: Map<String, Value>,
    changed_fields: Map<String, Value>,
    old_auto_download: bool,
    new_auto_download: bool,
    old_identity_language: Option<String>,
    new_identity_language: Option<String>,
    old_ocr_auto_download: bool,
    new_ocr_auto_download: bool,
    previous_identity_names: Vec<String>,
    previous_identity_emails: Vec<String>,
}

/// Asking for the service gives up a local engine picked before: that engine
/// would keep the audio here and leave the owner's choice without effect.
fn give_up_local_engine(
    transcribe: &mut Map<String, Value>,
    asked: &Map<String, Value>,
) -> Option<Value> {
    let local = matches!(
        transcribe.get("backend").and_then(Value::as_str),
        Some("parakeet" | "parakeet-cpp")
    );
    (local
        && asked.get("confidential_audio") == Some(&Value::Bool(true))
        && !asked.contains_key("backend"))
    .then(|| transcribe.remove("backend"))
    .flatten()
}

#[allow(clippy::too_many_arguments)]
fn apply_settings_config_mutation(
    config: &mut Map<String, Value>,
    locale: &str,
    section_for_write: &str,
    allowed: &[&str],
    data_for_write: &Map<String, Value>,
    owner_voice_consent: bool,
    speech_catalog: &solstone_core_journal_config::speech_language::ReleaseCatalog,
    hosted_caps: &solstone_core_system::speech_routing::HostedSpeechCapabilities,
    os: &str,
    arch: &str,
) -> JournalConfigMutation<Result<ConfigMutationValues, String>> {
    let (previous_identity_names, previous_identity_emails) = if section_for_write == "identity" {
        solstone_core_entity::extract_identity_names_and_emails_from_config(Some(config))
    } else {
        (Vec::new(), Vec::new())
    };
    let old_auto_download =
        solstone_core_journal_config::speech_language::read_journal_speech_pack_policy(config)
            .auto_download;
    let old_identity_language =
        solstone_core_journal_config::configured_language_from_config(config)
            .map(ToOwned::to_owned);
    let old_ocr_auto_download =
        solstone_core_journal_config::ocr_packs::read_journal_ocr_pack_policy(config).auto_download;
    let transcribe_language_change = if section_for_write == "transcribe"
        && let Some(raw_lang) = data_for_write
            .get(solstone_core_journal_config::speech_language::TRANSCRIBE_LANGUAGE_KEY)
    {
        let mut effective_config = config.clone();
        {
            let transcribe_obj = effective_config
                .entry("transcribe".to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            if let Some(obj) = transcribe_obj.as_object_mut() {
                for key in ["backend", "confidential_audio"] {
                    if let Some(value) = data_for_write.get(key) {
                        obj.insert(key.to_owned(), value.clone());
                    }
                }
                give_up_local_engine(obj, data_for_write);
            }
        }
        let active_lane = solstone_core_system::speech_routing::speech_lane(
            Some(&effective_config),
            raw_lang.as_str().unwrap_or_default(),
            os,
            arch,
        );
        match normalize_transcribe_language_with(
            raw_lang,
            speech_catalog,
            os,
            arch,
            active_lane,
            hosted_caps,
        ) {
            Ok(change) => Some(change),
            Err(()) => {
                return JournalConfigMutation {
                    changed: false,
                    value: Err(text(
                        locale,
                        "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                    )),
                };
            }
        }
    } else {
        None
    };
    let target = config
        .entry(section_for_write.to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(target) = target.as_object_mut() else {
        return JournalConfigMutation {
            changed: false,
            value: Err(text(
                locale,
                "journal.window.settings.config.detail.section.must.be.an.object",
            )),
        };
    };
    let mut changed = false;
    let mut changed_fields = Map::new();
    // Turning voice-only transcription on needs the owner's confirmation, decided here
    // against the stored value so concurrent writes cannot slip past it.
    if section_for_write == "transcribe"
        && data_for_write.get("owner_voice_only") == Some(&Value::Bool(true))
        && target.get("owner_voice_only") != Some(&Value::Bool(true))
        && !owner_voice_consent
    {
        return JournalConfigMutation {
            changed: false,
            value: Err(OWNER_VOICE_CONSENT_REFUSAL.to_owned()),
        };
    }
    if section_for_write == "processing" {
        let before = Value::Object(target.clone());
        let mut proposed = target.clone();
        merge_processing(&mut proposed, data_for_write);
        if let Err(error) = solstone_core_journal_config::processing::validate_processing_typed(
            Some(&Value::Object(proposed.clone())),
        ) {
            return JournalConfigMutation {
                changed: false,
                value: Err(processing_validation_detail(locale, error)),
            };
        }
        *target = proposed;
        changed = before != Value::Object(target.clone());
        if changed {
            changed_fields.insert(
                "processing".to_owned(),
                json!({"old": before, "new": Value::Object(target.clone())}),
            );
        }
    } else {
        for key in allowed {
            if section_for_write == "transcribe"
                && *key == solstone_core_journal_config::speech_language::TRANSCRIBE_LANGUAGE_KEY
            {
                if let Some(change) = transcribe_language_change.as_ref() {
                    match change {
                        NormalizedTranscribeLanguage::Clear => {
                            if let Some(old) = target.remove(*key) {
                                changed_fields
                                    .insert((*key).to_owned(), json!({"old": old, "new": null}));
                                changed = true;
                            }
                        }
                        NormalizedTranscribeLanguage::Set(canonical) => {
                            let new_value = Value::String(canonical.clone());
                            let old = target.get(*key).cloned();
                            if old.as_ref() != Some(&new_value) {
                                changed_fields.insert(
                                    (*key).to_owned(),
                                    json!({"old": old, "new": new_value}),
                                );
                                changed = true;
                            }
                            target.insert((*key).to_owned(), new_value);
                        }
                    }
                    // The owner chose with every language on offer, so nothing looks into it
                    // again, and a language the journal found for itself is now their choice.
                    use solstone_core_journal_config::speech_language as speech;
                    let mark = speech::TRANSCRIBE_LANGUAGE_CHECK_KEY;
                    if changed_fields.contains_key(*key) || !target.contains_key(mark) {
                        target.insert(mark.to_owned(), speech::language_check_mark(None));
                        changed = true;
                    }
                }
                continue;
            }
            if section_for_write == "transcribe"
                && *key
                    == solstone_core_journal_config::speech_language::TRANSCRIBE_SPEECH_PACKS_KEY
            {
                if let Some(auto_download) = data_for_write
                    .get(*key)
                    .and_then(Value::as_object)
                    .and_then(|obj| {
                        obj.get(
                            solstone_core_journal_config::speech_language::SPEECH_PACKS_AUTO_DOWNLOAD_KEY,
                        )
                    })
                    .and_then(Value::as_bool)
                {
                    let old = target.get(*key).cloned();
                    let synthetic =
                        Map::from_iter([("transcribe".to_owned(), Value::Object(target.clone()))]);
                    let mut policy = match solstone_core_system::speech_routing::read_journal_speech_pack_policy_strict(&synthetic) {
                        Ok(policy) => policy,
                        Err(_) => {
                            return JournalConfigMutation {
                                changed: false,
                                value: Err(text(
                                    locale,
                                    "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                                )),
                            };
                        }
                    };
                    policy.auto_download = auto_download;
                    if solstone_core_journal_config::speech_language::apply_journal_speech_pack_policy(
                        target,
                        &policy,
                    ) {
                        changed_fields.insert(
                            (*key).to_owned(),
                            json!({"old": old, "new": target.get(*key).cloned()}),
                        );
                        changed = true;
                    }
                }
                continue;
            }
            if section_for_write == "ocr"
                && *key == solstone_core_journal_config::ocr_packs::OCR_PACKS_KEY
            {
                if let Some(auto_download) = data_for_write
                    .get(*key)
                    .and_then(Value::as_object)
                    .and_then(|obj| {
                        obj.get(
                            solstone_core_journal_config::ocr_packs::OCR_PACKS_AUTO_DOWNLOAD_KEY,
                        )
                    })
                    .and_then(Value::as_bool)
                {
                    let old = target.get(*key).cloned();
                    let synthetic = Map::from_iter([(
                        solstone_core_journal_config::ocr_packs::OCR_SECTION_KEY.to_owned(),
                        Value::Object(target.clone()),
                    )]);
                    let mut policy = match solstone_core_journal_config::ocr_packs::read_journal_ocr_pack_policy_strict(&synthetic) {
                        Ok(policy) => policy,
                        Err(_) => {
                            return JournalConfigMutation {
                                changed: false,
                                value: Err(text(
                                    locale,
                                    "journal.window.settings.http.invalid.config.value.that.setting.couldn.t.be.saved",
                                )),
                            };
                        }
                    };
                    policy.auto_download = auto_download;
                    let mut wrapped = synthetic;
                    if solstone_core_journal_config::ocr_packs::apply_journal_ocr_pack_policy(
                        &mut wrapped,
                        &policy,
                    ) {
                        match wrapped
                            .remove(solstone_core_journal_config::ocr_packs::OCR_SECTION_KEY)
                            .and_then(|v| match v {
                                Value::Object(map) => Some(map),
                                _ => None,
                            }) {
                            Some(updated_ocr) => *target = updated_ocr,
                            None => target.clear(),
                        }
                        changed_fields.insert(
                            (*key).to_owned(),
                            json!({"old": old, "new": target.get(*key).cloned()}),
                        );
                        changed = true;
                    }
                }
                continue;
            }
            if let Some(value) = data_for_write.get(*key) {
                if section_for_write == "identity" && *key == IDENTITY_REGION_KEY && value.is_null()
                {
                    if let Some(old) = target.remove(*key) {
                        changed_fields.insert((*key).to_owned(), json!({"old": old, "new": null}));
                        changed = true;
                    }
                    continue;
                }
                let old = target.get(*key).cloned();
                if old.as_ref() != Some(value) {
                    changed_fields.insert((*key).to_owned(), json!({"old": old, "new": value}));
                    changed = true;
                }
                target.insert((*key).to_owned(), value.clone());
            }
        }
        if section_for_write == "transcribe" {
            if let Some(old) = give_up_local_engine(target, data_for_write) {
                changed_fields.insert("backend".to_owned(), json!({"old": old, "new": null}));
                changed = true;
            }
            for backend in ["parakeet", "parakeet-cpp"] {
                if let Some(nested) = data_for_write.get(backend).and_then(Value::as_object) {
                    let inner = target
                        .entry(backend.to_owned())
                        .or_insert_with(|| Value::Object(Map::new()))
                        .as_object_mut()
                        .expect("created object");
                    for (key, value) in nested {
                        if ["model_version", "device", "timeout_sec"].contains(&key.as_str()) {
                            let old = inner.get(key).cloned();
                            if old.as_ref() != Some(value) {
                                changed_fields.insert(
                                    format!("{backend}.{key}"),
                                    json!({"old": old, "new": value}),
                                );
                                changed = true;
                            }
                            inner.insert(key.clone(), value.clone());
                        }
                    }
                }
            }
        }
    }
    if section_for_write == "env"
        && data_for_write.contains_key("PLAUD_ACCESS_TOKEN")
        && let Some(validation) = config
            .get_mut("service_key_validation")
            .and_then(Value::as_object_mut)
    {
        changed |= validation.remove("plaud").is_some();
    }
    if section_for_write == "ocr"
        && config
            .get(solstone_core_journal_config::ocr_packs::OCR_SECTION_KEY)
            .and_then(Value::as_object)
            .is_some_and(Map::is_empty)
    {
        config.remove(solstone_core_journal_config::ocr_packs::OCR_SECTION_KEY);
    }
    let new_auto_download =
        solstone_core_journal_config::speech_language::read_journal_speech_pack_policy(config)
            .auto_download;
    let new_identity_language =
        solstone_core_journal_config::configured_language_from_config(config)
            .map(ToOwned::to_owned);
    let new_ocr_auto_download =
        solstone_core_journal_config::ocr_packs::read_journal_ocr_pack_policy(config).auto_download;
    JournalConfigMutation {
        changed,
        value: Ok(ConfigMutationValues {
            config: config.clone(),
            changed_fields,
            old_auto_download,
            new_auto_download,
            old_identity_language,
            new_identity_language,
            old_ocr_auto_download,
            new_ocr_auto_download,
            previous_identity_names,
            previous_identity_emails,
        }),
    }
}

/// Top-level `config/journal.json` sections that hold credentials or private
/// service state and must never appear in public settings responses.
const REDACTED_CONFIG_SECTIONS: &[&str] = &[
    solstone_core_journal_config::dashboard_lock::SECTION,
    "service_key_validation",
    "support",
    "email",
    "granola",
    "garmin",
    "providers",
    "oura",
    "backup",
    "services",
    "voice",
];

pub fn project_public_config(mut config: Map<String, Value>) -> Result<Map<String, Value>, ()> {
    let validation = config
        .get("service_key_validation")
        .and_then(Value::as_object)
        .and_then(|values| values.get("plaud"))
        .cloned();
    for section in REDACTED_CONFIG_SECTIONS {
        config.remove(*section);
    }
    if let Some(value) = validation {
        config.insert("key_validation".to_owned(), json!({"plaud": value}));
    }
    let env = config.get("env").and_then(Value::as_object);
    config.insert(
        "env".to_owned(),
        json!({"PLAUD_ACCESS_TOKEN": env.and_then(|values| values.get("PLAUD_ACCESS_TOKEN")).is_some_and(truthy)}),
    );
    if let Some(journal) = config.get_mut("journal").and_then(Value::as_object_mut) {
        journal.remove("name");
        if journal.is_empty() {
            config.remove("journal");
        }
    }
    let convey = config
        .entry("convey".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(convey) = convey else {
        return Err(());
    };
    convey.remove("secret");
    convey.remove("password_hash");
    convey.remove("password");
    if let Some(transcribe) = config.get("transcribe").cloned() {
        config.insert(
            "transcribe".to_owned(),
            project_transcribe(transcribe, false),
        );
    }
    // Project portable ocr.packs policy ONLY when non-default so frozen English corpus
    // digests stay byte-identical.
    if config.contains_key(solstone_core_journal_config::ocr_packs::OCR_SECTION_KEY) {
        let ocr_policy =
            solstone_core_journal_config::ocr_packs::read_journal_ocr_pack_policy(&config);
        if ocr_policy.is_default() {
            config.remove(solstone_core_journal_config::ocr_packs::OCR_SECTION_KEY);
        } else {
            config.insert(
                solstone_core_journal_config::ocr_packs::OCR_SECTION_KEY.to_owned(),
                json!({
                    "packs": {
                        "auto_download": ocr_policy.auto_download,
                        "disabled_packs": ocr_policy.disabled_list(),
                    }
                }),
            );
        }
    }
    // An unset switch on a computer stays unset; a phone journal always says
    // it can't run photo suggestions, so its page offers no switch.
    if let Some(faces) = project_faces(config.get("faces"), FACES_AVAILABLE) {
        config.insert("faces".to_owned(), faces);
    }
    config.insert(
        "runtime_env".to_owned(),
        json!({"PLAUD_ACCESS_TOKEN": std::env::var_os("PLAUD_ACCESS_TOKEN").is_some_and(|value| !value.is_empty())}),
    );
    Ok(config)
}

/// The switch as every face reader takes it: on unless the owner turned it
/// off, and any stored value other than `true` or `false` reads as off.
/// `available` says whether this journal runs the face pass at all. A
/// computer's journal that never set it projects nothing, and the page reads
/// that absence as on.
fn project_faces(faces: Option<&Value>, available: bool) -> Option<Value> {
    if faces.is_none() && available {
        return None;
    }
    let enabled = available
        && match faces.and_then(|f| f.get("enabled")) {
            None => true,
            Some(value) => value == &Value::Bool(true),
        };
    let photo_match_enabled = available
        && match faces.and_then(|f| f.get("photo_match_enabled")) {
            None => true,
            Some(value) => value == &Value::Bool(true),
        };
    let mut obj = Map::new();
    obj.insert("enabled".to_owned(), Value::Bool(enabled));
    obj.insert("available".to_owned(), Value::Bool(available));
    if available {
        obj.insert(
            "photo_match_enabled".to_owned(),
            Value::Bool(photo_match_enabled),
        );
    }
    Some(Value::Object(obj))
}

/// A known backend this host cannot run. A mac has no parakeet.cpp server, so
/// saving that backend there would leave the journal with no transcription.
fn backend_refusal_on(backend: &str, os: &str) -> Option<&'static str> {
    (backend == "parakeet-cpp" && matches!(os, "macos" | "darwin"))
        .then_some("journal.window.settings.config.detail.macos.backend")
}

fn embedded_speech_on(os: &str, arch: &str) -> bool {
    stt_host_policy(os, arch).runtime_kind == Some(SttRuntimeKind::MobileEmbeddedCpp)
}

fn backend_validation_error_on(
    locale: &str,
    value: &Value,
    os: &str,
    arch: &str,
) -> Option<String> {
    let backend = value.as_str().unwrap_or_default();
    let embedded = embedded_speech_on(os, arch);
    if !matches!(backend, "parakeet" | "parakeet-cpp") && !(embedded && backend == "confidential") {
        let allowed = if embedded {
            "parakeet, parakeet-cpp, confidential"
        } else {
            "parakeet, parakeet-cpp"
        };
        return Some(strings(
            locale,
            "journal.window.settings.config.detail.backend",
            [("backend", backend), ("allowed", allowed)],
        ));
    }
    backend_refusal_on(backend, os).map(|id| text(locale, id))
}

pub fn project_transcribe(value: Value, include_confidential_audio: bool) -> Value {
    project_transcribe_on(
        value,
        include_confidential_audio,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

fn project_transcribe_on(
    value: Value,
    include_confidential_audio: bool,
    os: &str,
    arch: &str,
) -> Value {
    let Some(values) = value.as_object() else {
        return json!({});
    };
    let mut projected = Map::new();
    for (key, value) in values {
        match key.as_str() {
            "parakeet" | "parakeet-cpp" => {
                if let Some(nested) = value.as_object() {
                    let allowed: &[&str] = if key == "parakeet" {
                        &["model_version", "device", "timeout_sec"]
                    } else {
                        &["device"]
                    };
                    projected.insert(
                        key.clone(),
                        Value::Object(
                            nested
                                .iter()
                                .filter(|(nested_key, _)| allowed.contains(&nested_key.as_str()))
                                .map(|(nested_key, nested_value)| {
                                    (nested_key.clone(), nested_value.clone())
                                })
                                .collect(),
                        ),
                    );
                }
            }
            "backend" | "preserve_all" | "confidential_audio" | "min_speech_seconds"
                if !value.is_object() =>
            {
                projected.insert(key.clone(), value.clone());
            }
            // Preserve any stored explicit spoken-language tag verbatim on read without
            // silently coercing to English; omit when absent or blank so frozen corpus digests
            // stay byte-identical.
            k if k == solstone_core_journal_config::speech_language::TRANSCRIBE_LANGUAGE_KEY => {
                if let Some(raw) = value.as_str()
                    && !raw.trim().is_empty()
                {
                    projected.insert(key.clone(), Value::String(raw.to_owned()));
                }
            }
            // Project portable speech_packs policy ONLY when non-default so frozen corpus digests
            // for legacy/default journals stay byte-identical.
            k if k
                == solstone_core_journal_config::speech_language::TRANSCRIBE_SPEECH_PACKS_KEY =>
            {
                let policy =
                    solstone_core_journal_config::speech_language::read_journal_speech_pack_policy(
                        &Map::from_iter([("transcribe".to_owned(), Value::Object(values.clone()))]),
                    );
                if !policy.is_default() {
                    projected.insert(
                        key.clone(),
                        json!({
                            "auto_download": policy.auto_download,
                            "suppressed_languages": policy.suppressed_list(),
                        }),
                    );
                }
            }
            // Only a JSON `true` is on, as the transcriber reads it.
            "owner_voice_only" => {
                projected.insert(key.clone(), Value::Bool(value == &Value::Bool(true)));
            }
            _ => {}
        }
    }
    // A mobile owner can choose confidential speech explicitly. An unset backend
    // must stay unset so the page does not present a manufactured local choice.
    if !embedded_speech_on(os, arch)
        && !matches!(
            projected.get("backend").and_then(Value::as_str),
            Some("parakeet" | "parakeet-cpp")
        )
    {
        projected.insert("backend".to_owned(), Value::String("parakeet".to_owned()));
    }
    if include_confidential_audio {
        projected.insert(
            "confidential_audio".to_owned(),
            Value::Bool(values.get("confidential_audio").map(truthy).unwrap_or(true)),
        );
    }
    // A local engine the owner picked keeps audio here, whatever the flag says.
    // Mobile pages read that from the engine itself.
    if !embedded_speech_on(os, arch)
        && matches!(
            values.get("backend").and_then(Value::as_str),
            Some("parakeet" | "parakeet-cpp")
        )
    {
        projected.insert("confidential_audio".to_owned(), Value::Bool(false));
    }
    Value::Object(projected)
}

pub fn truthy(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => false,
        Value::Bool(true) => true,
        Value::Number(number) => number.as_f64().is_none_or(|number| number != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(values) => !values.is_empty(),
        Value::Object(values) => !values.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_mac_refuses_the_parakeet_cpp_backend() {
        assert!(super::backend_refusal_on("parakeet-cpp", "macos").is_some());
        assert!(super::backend_refusal_on("parakeet", "macos").is_none());
        assert!(super::backend_refusal_on("parakeet-cpp", "linux").is_none());
        assert!(super::backend_refusal_on("parakeet-cpp", "windows").is_none());
    }

    #[test]
    fn only_embedded_mobile_hosts_admit_the_confidential_speech_backend() {
        for os in ["android", "ios"] {
            for arch in ["aarch64", "arm64"] {
                for backend in ["parakeet", "parakeet-cpp", "confidential"] {
                    assert!(
                        super::backend_validation_error_on(
                            solstone_core_convey_http::window_catalog::ENGLISH,
                            &json!(backend),
                            os,
                            arch
                        )
                        .is_none(),
                        "{os}/{arch}: {backend}"
                    );
                }
                for value in [json!("unknown"), json!(null), json!(true), json!(1)] {
                    assert!(
                        super::backend_validation_error_on(
                            solstone_core_convey_http::window_catalog::ENGLISH,
                            &value,
                            os,
                            arch
                        )
                        .is_some(),
                        "{os}/{arch}: {value}"
                    );
                }
            }
        }
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
            ("macos", "aarch64"),
            ("android", "x86_64"),
            ("ios", "x86_64"),
        ] {
            assert!(
                super::backend_validation_error_on(
                    solstone_core_convey_http::window_catalog::ENGLISH,
                    &json!("confidential"),
                    os,
                    arch
                )
                .is_some(),
                "{os}/{arch}"
            );
            assert!(
                super::backend_validation_error_on(
                    solstone_core_convey_http::window_catalog::ENGLISH,
                    &json!("parakeet"),
                    os,
                    arch
                )
                .is_none(),
                "{os}/{arch}"
            );
            assert_eq!(
                super::backend_validation_error_on(
                    solstone_core_convey_http::window_catalog::ENGLISH,
                    &json!("parakeet-cpp"),
                    os,
                    arch
                )
                .is_some(),
                os == "macos",
                "{os}/{arch}"
            );
        }
    }

    #[test]
    fn mobile_speech_projection_preserves_the_optional_backend_without_changing_input() {
        for os in ["android", "ios"] {
            for arch in ["aarch64", "arm64"] {
                for include_confidential_audio in [false, true] {
                    for backend in [
                        None,
                        Some("parakeet"),
                        Some("parakeet-cpp"),
                        Some("confidential"),
                    ] {
                        let mut raw = json!({});
                        if let Some(backend) = backend {
                            raw["backend"] = json!(backend);
                        }
                        let projected = super::project_transcribe_on(
                            raw.clone(),
                            include_confidential_audio,
                            os,
                            arch,
                        );
                        assert_eq!(projected.get("backend"), raw.get("backend"), "{os}/{arch}");
                        assert!(raw.get("confidential_audio").is_none());
                        assert_eq!(
                            projected.get("confidential_audio"),
                            include_confidential_audio.then_some(&json!(true)),
                            "{os}/{arch}"
                        );
                    }
                    let projected = super::project_transcribe_on(
                        json!({"backend":"confidential", "confidential_audio":false}),
                        include_confidential_audio,
                        os,
                        arch,
                    );
                    assert_eq!(projected["backend"], "confidential");
                    assert_eq!(projected["confidential_audio"], false);
                }
            }
        }
    }

    #[test]
    fn desktop_speech_projection_keeps_its_existing_local_backend_default() {
        for (os, arch) in [
            ("linux", "x86_64"),
            ("linux", "aarch64"),
            ("windows", "x86_64"),
            ("windows", "aarch64"),
            ("macos", "aarch64"),
        ] {
            for include_confidential_audio in [false, true] {
                for (raw, expected) in [
                    (json!({}), "parakeet"),
                    (json!({"backend":"confidential"}), "parakeet"),
                    (json!({"backend":"parakeet"}), "parakeet"),
                    (json!({"backend":"parakeet-cpp"}), "parakeet-cpp"),
                ] {
                    let projected =
                        super::project_transcribe_on(raw, include_confidential_audio, os, arch);
                    assert_eq!(projected["backend"], expected, "{os}/{arch}");
                }
            }
        }
    }

    /// One choice, whichever view it is made on: the service while the owner
    /// asks for it, and this computer once they pick an engine on it.
    #[tokio::test]
    async fn where_speech_is_processed_is_one_choice() {
        let root = crate::test_support::phase_root("established");
        let path = root.path().join("config/journal.json");
        let store = |transcribe: serde_json::Value| {
            let mut config: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            config["transcribe"] = transcribe;
            std::fs::write(&path, config.to_string()).unwrap();
        };
        // What the page reads, which leaves out a flag that isn't stored.
        let shown = |config: &serde_json::Value| {
            super::project_public_config(config.as_object().unwrap().clone()).unwrap()["transcribe"]
                .get("confidential_audio")
                .cloned()
                .unwrap_or(json!(true))
        };
        for engine in ["parakeet", "parakeet-cpp"] {
            assert_eq!(shown(&json!({"transcribe": {"backend": engine}})), false);
        }
        assert_eq!(shown(&json!({"transcribe": {}})), true);
        let save = |data: serde_json::Value| {
            let root = root.path().to_path_buf();
            let path = path.clone();
            async move {
                let response = super::update_with_packaged_and_speech(
                    solstone_core_convey_http::window_catalog::ENGLISH,
                    root,
                    solstone_core_journal_config_write::LockOptions::default(),
                    axum::body::Bytes::from(
                        json!({"section": "transcribe", "data": data}).to_string(),
                    ),
                    &["en-US"],
                    solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
                    solstone_core_system::speech_routing::HostedSpeechCapabilities::production_default(),
                    "linux",
                    "x86_64",
                )
                .await;
                assert_eq!(response.status(), axum::http::StatusCode::OK);
                let stored: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
                let sent = shown(&stored);
                (stored["transcribe"].clone(), sent)
            }
        };
        store(json!({"backend": "parakeet-cpp", "confidential_audio": true}));
        // Saving something else leaves the choice as it is.
        let (stored, sent) = save(json!({"preserve_all": true})).await;
        assert_eq!(stored["backend"], "parakeet-cpp");
        assert_eq!(sent, false);
        let (stored, sent) = save(json!({"confidential_audio": true})).await;
        assert!(stored.get("backend").is_none(), "{stored}");
        assert_eq!(sent, true);
        let (stored, sent) = save(json!({"confidential_audio": false})).await;
        assert_eq!(stored["confidential_audio"], false);
        assert_eq!(sent, false);
        save(json!({"confidential_audio": true})).await;
        let (stored, sent) = save(json!({"backend": "parakeet"})).await;
        assert_eq!(stored["backend"], "parakeet");
        assert_eq!(sent, false);
        // A page that names both means the engine it names.
        let (stored, sent) = save(json!({"confidential_audio": true})).await;
        assert!(stored.get("backend").is_none());
        assert_eq!(sent, true);
        // Backend validation uses the actual host even with a test speech catalog.
        let engine = if cfg!(target_os = "macos") {
            "parakeet"
        } else {
            "parakeet-cpp"
        };
        let (stored, sent) = save(json!({"backend": engine, "confidential_audio": true})).await;
        assert_eq!(stored["backend"], engine);
        assert_eq!(sent, false);
    }

    #[tokio::test]
    async fn a_parakeet_cpp_device_the_stage_would_refuse_is_not_saved() {
        let root = crate::test_support::phase_root("established");
        let before = std::fs::read(root.path().join("config/journal.json")).expect("config");
        for (device, status) in [("cuda", 400), ("auto", 200)] {
            let body =
                json!({"section": "transcribe", "data": {"parakeet-cpp": {"device": device}}});
            let response = crate::test_support::shell_router(root.path())
                .oneshot(
                    Request::put("/app/settings/api/config")
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status().as_u16(), status, "{device}");
            if status == 400 {
                assert_eq!(
                    std::fs::read(root.path().join("config/journal.json")).expect("config"),
                    before
                );
            }
        }
    }

    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use serde_json::json;
    use tower::ServiceExt;

    fn files_containing(root: &std::path::Path, needle: &str) -> usize {
        let mut count = 0;
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if std::fs::read_to_string(&path).is_ok_and(|text| text.contains(needle)) {
                    count += 1;
                }
            }
        }
        count
    }

    async fn send(
        root: &std::path::Path,
        method: &str,
        body: serde_json::Value,
    ) -> (u16, serde_json::Value) {
        let request = Request::builder()
            .method(method)
            .uri("/app/settings/api/config")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = crate::test_support::shell_router(root)
            .oneshot(request)
            .await
            .unwrap();
        let status = response.status().as_u16();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
        )
    }

    #[tokio::test]
    async fn turning_voice_only_on_needs_the_confirmation_on_every_route() {
        let root = crate::test_support::phase_root("established");
        let path = root.path().join("config/journal.json");
        for method in ["PUT", "POST"] {
            for consent in [None, Some(json!(false)), Some(json!("true"))] {
                let before = std::fs::read(&path).unwrap();
                let mut body = json!({"section": "transcribe", "data": {"owner_voice_only": true}});
                if let Some(consent) = consent {
                    body["owner_voice_consent"] = consent;
                }
                let (status, response) = send(root.path(), method, body).await;
                assert_eq!(status, 403, "{method}");
                assert_eq!(response["reason_code"], "owner_voice_consent_required");
                assert!(!response.to_string().contains("owner_voice_consent\""));
                assert_eq!(std::fs::read(&path).unwrap(), before);
            }
            let (status, _) = send(
                root.path(),
                method,
                json!({"section": "transcribe", "key": "owner_voice_only", "value": true}),
            )
            .await;
            assert_eq!(status, 403, "key/value form on {method}");
        }
        for value in [json!("true"), json!(1), serde_json::Value::Null] {
            let before = std::fs::read(&path).unwrap();
            let (status, _) = send(
                root.path(),
                "PUT",
                json!({"section": "transcribe", "data": {"owner_voice_only": value}, "owner_voice_consent": true}),
            )
            .await;
            assert_eq!(status, 400, "{value}");
            assert_eq!(std::fs::read(&path).unwrap(), before);
        }

        let (status, response) = send(
            root.path(),
            "PUT",
            json!({"section": "transcribe", "data": {"owner_voice_only": true}, "owner_voice_consent": true}),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(response["config"]["transcribe"]["owner_voice_only"], true);
        let stored = std::fs::read_to_string(&path).unwrap();
        assert!(stored.contains("owner_voice_only"));
        assert!(!stored.contains("owner_voice_consent"));
        assert_eq!(files_containing(root.path(), "owner_confirmed"), 1);

        // Already on: re-saving needs no confirmation and records none.
        let (status, _) = send(
            root.path(),
            "PUT",
            json!({"section": "transcribe", "data": {"owner_voice_only": true}}),
        )
        .await;
        assert_eq!(status, 200);
        // Turning it off needs none either.
        let (status, response) = send(
            root.path(),
            "PUT",
            json!({"section": "transcribe", "data": {"owner_voice_only": false}}),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(response["config"]["transcribe"]["owner_voice_only"], false);
        let (status, _) = send(
            root.path(),
            "PUT",
            json!({"section": "transcribe", "data": {"backend": "parakeet"}, "owner_voice_consent": true}),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(files_containing(root.path(), "owner_confirmed"), 1);
    }

    #[tokio::test]
    async fn photo_suggestions_turn_off_and_on_as_an_ordinary_setting() {
        let root = crate::test_support::phase_root("established");
        let path = root.path().join("config/journal.json");
        for value in [json!("false"), json!(0), serde_json::Value::Null] {
            let before = std::fs::read(&path).unwrap();
            let (status, _) = send(
                root.path(),
                "PUT",
                json!({"section": "faces", "data": {"enabled": value}}),
            )
            .await;
            assert_eq!(status, 400, "{value}");
            assert_eq!(std::fs::read(&path).unwrap(), before);
        }
        for value in [false, true, false] {
            let (status, response) = send(
                root.path(),
                "PUT",
                json!({"section": "faces", "data": {"enabled": value}}),
            )
            .await;
            assert_eq!(status, 200);
            assert_eq!(response["config"]["faces"]["enabled"], value);
            let stored: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(stored["faces"], json!({"enabled": value}));
        }
    }

    #[test]
    fn photo_suggestions_are_on_unless_turned_off_and_say_where_they_run() {
        for (value, on) in [
            (json!({"enabled": true}), true),
            (json!({"enabled": false}), false),
            (json!({"enabled": "true"}), false),
            (json!({"enabled": 1}), false),
            (json!({}), true),
            (serde_json::Value::Null, true),
        ] {
            assert_eq!(
                super::project_faces(Some(&value), true),
                Some(json!({"enabled": on, "available": true, "photo_match_enabled": true})),
                "{value}"
            );
        }
        assert_eq!(super::project_faces(None, true), None);
        assert_eq!(
            super::project_faces(None, false),
            Some(json!({"enabled": false, "available": false}))
        );
        assert_eq!(
            super::project_faces(
                Some(&json!({"enabled": true, "photo_match_enabled": true})),
                true
            ),
            Some(json!({"enabled": true, "available": true, "photo_match_enabled": true}))
        );
        assert_eq!(
            super::project_faces(
                Some(&json!({"enabled": true, "photo_match_enabled": false})),
                true
            ),
            Some(json!({"enabled": true, "available": true, "photo_match_enabled": false}))
        );
        assert_eq!(
            super::project_faces(
                Some(&json!({"enabled": true, "photo_match_enabled": "true"})),
                true
            ),
            Some(json!({"enabled": true, "available": true, "photo_match_enabled": false}))
        );
        assert_eq!(
            super::project_faces(
                Some(&json!({"enabled": true, "photo_match_enabled": true})),
                false
            ),
            Some(json!({"enabled": false, "available": false}))
        );
    }

    #[test]
    fn the_projection_reads_only_json_true_as_on() {
        for (value, on) in [
            (json!(true), true),
            (json!(false), false),
            (json!("true"), false),
            (json!(1), false),
            (serde_json::Value::Null, false),
        ] {
            let projected = super::project_transcribe(json!({"owner_voice_only": value}), false);
            assert_eq!(projected["owner_voice_only"], json!(on), "{value}");
        }
        assert!(
            super::project_transcribe(json!({}), false)
                .get("owner_voice_only")
                .is_none()
        );
    }

    #[tokio::test]
    async fn processing_gate_roundtrips_partial_updates_and_rejects_invalid_without_writing() {
        let root = crate::test_support::phase_root("established");
        let path = root.path().join("config/journal.json");
        for (patch, status) in [
            (
                json!({"mode":"deferred","gate":{"time_window":{"start":"23:00","end":"05:00","enabled":true},"display_powersave":{"enabled":true}}}),
                200,
            ),
            (json!({"gate":{"time_window":{"end":"04:00"}}}), 200),
            (json!({"gate":{"time_window":{"start":"25:00"}}}), 400),
            (json!({"mode":"unknown"}), 400),
            (json!({"history_confirmed":true}), 200),
            (json!({"history_confirmed":"true"}), 400),
            (json!({"gate":{"display_powersave":{"enabled":"yes"}}}), 400),
        ] {
            let before = std::fs::read(&path).unwrap();
            let response = crate::test_support::shell_router(root.path())
                .oneshot(
                    Request::put("/app/settings/api/config")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({"section":"processing","data":patch}).to_string(),
                        ))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status().as_u16(), status, "{patch}");
            if status == 400 {
                assert_eq!(std::fs::read(&path).unwrap(), before);
            }
        }
        let response = crate::test_support::shell_router(root.path())
            .oneshot(
                Request::get("/app/settings/api/config")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        let public: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(public["processing"]["history_confirmed"], true);
        assert_eq!(
            public["processing"]["gate"]["time_window"]["start"],
            "23:00"
        );
        assert_eq!(public["processing"]["gate"]["time_window"]["end"], "04:00");
        assert_eq!(
            public["processing"]["gate"]["display_powersave"]["enabled"],
            true
        );
        let config = solstone_core_journal_config::read_journal_config(root.path())
            .unwrap()
            .config
            .unwrap();
        let settings =
            solstone_core_journal_config::processing::processing_settings(&config).unwrap();
        assert!(settings.deferred);
        assert!(
            solstone_core_journal_config::processing::evaluate_drain_gate(
                settings,
                jiff::civil::Time::constant(23, 30, 0, 0),
                solstone_core_journal_config::processing::DisplayPowersaveReading::UNAVAILABLE
            )
            .open
        );
    }

    #[tokio::test]
    async fn the_byo_thinking_budget_saves_only_a_value_processing_reads() {
        let root = crate::test_support::phase_root("established");
        let config_path = root.path().join("config/journal.json");
        for (budget, status) in [
            (json!(4096), 400),
            (json!("8192"), 400),
            (json!(16384), 200),
        ] {
            let before = std::fs::read(&config_path).expect("config");
            let body = json!({"section": "providers", "data": {"byo_thinking_budget": budget}});
            let response = crate::test_support::shell_router(root.path())
                .oneshot(
                    Request::put("/app/settings/api/config")
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status().as_u16(), status, "{budget}");
            let after: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&config_path).expect("config"))
                    .expect("JSON");
            if status == 400 {
                assert_eq!(std::fs::read(&config_path).expect("config"), before);
            } else {
                let mut expected: serde_json::Value =
                    serde_json::from_slice(&before).expect("JSON");
                expected["providers"]["byo_thinking_budget"] = budget;
                assert_eq!(after, expected);
            }
        }
    }

    #[tokio::test]
    async fn ac4_rich_config_preserves_future_section_and_exact_keys() {
        let root = crate::test_support::phase_root("rich");
        let response = crate::test_support::shell_router(root.path())
            .oneshot(
                Request::get("/app/settings/api/config")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        let config: serde_json::Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(config["some_future_section"], json!({"kept": true, "n": 7}));
        let mut keys = config
            .as_object()
            .expect("config object")
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        keys.sort();
        let mut expected =
            crate::test_support::corpus()["phases"]["rich"]["GET api/config"]["normalized"]
                .as_object()
                .expect("recorded config")
                .keys()
                .cloned()
                .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(keys, expected);
    }

    #[tokio::test]
    async fn leftover_agent_object_survives_config_get() {
        let root = crate::test_support::established_root();
        let leftover = json!({
            "name": "Ada",
            "name_status": "chosen",
            "named_date": "2026-01-02",
            "sibling": true,
        });
        let config_path = root.path().join("config/journal.json");
        let mut config: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).expect("config")).expect("JSON");
        config["agent"] = leftover.clone();
        std::fs::write(
            &config_path,
            serde_json::to_vec(&config).expect("config JSON"),
        )
        .expect("config writes");
        let before = std::fs::read(&config_path).expect("before");

        let response = crate::test_support::shell_router(root.path())
            .oneshot(
                Request::get("/app/settings/api/config")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(body["agent"], leftover);
        assert_eq!(std::fs::read(&config_path).expect("after"), before);
    }

    #[tokio::test]
    async fn non_object_convey_returns_the_settings_operation_failure() {
        let root = crate::test_support::established_root();
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup": {"completed_at": 1},
                "convey": "not an object",
            }))
            .expect("config JSON"),
        )
        .expect("config writes");
        let response = crate::test_support::shell_router(root.path())
            .oneshot(
                Request::get("/app/settings/api/config")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(
            response.status(),
            axum::http::StatusCode::INTERNAL_SERVER_ERROR
        );
        let body: serde_json::Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(body["reason_code"], "settings_operation_failed");
        assert_eq!(
            body["detail"],
            solstone_core_convey_http::window_catalog::text(
                solstone_core_convey_http::window_catalog::ENGLISH,
                "journal.window.settings.http.detail.status",
            )
        );
    }

    async fn post_identity(
        root: &std::path::Path,
        body: serde_json::Value,
    ) -> (axum::http::StatusCode, serde_json::Value) {
        let response = crate::test_support::shell_router(root)
            .oneshot(
                Request::post("/app/settings/api/config")
                    .body(Body::from(serde_json::to_vec(&body).expect("body")))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let body: serde_json::Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        (status, body)
    }

    fn identity_field(root: &std::path::Path, key: &str) -> Option<String> {
        let config: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.join("config/journal.json")).expect("config"),
        )
        .expect("config JSON");
        config["identity"][key].as_str().map(str::to_owned)
    }

    #[tokio::test]
    async fn agent_section_is_unknown_and_leaves_disk_unchanged() {
        let root = crate::test_support::established_root();
        let leftover = json!({
            "name": "Ada",
            "name_status": "chosen",
            "named_date": "2026-01-02",
            "sibling": true,
        });
        let config_path = root.path().join("config/journal.json");
        let mut config: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).expect("config")).expect("JSON");
        config["agent"] = leftover.clone();
        std::fs::write(
            &config_path,
            serde_json::to_vec(&config).expect("config JSON"),
        )
        .expect("config writes");
        let before = std::fs::read(&config_path).expect("before");

        let response = crate::test_support::shell_router(root.path())
            .oneshot(
                Request::put("/app/settings/api/config")
                    .body(Body::from(
                        serde_json::to_vec(&json!({"section":"agent","data":{"name":"Nova"}}))
                            .expect("body"),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let body: serde_json::Value = serde_json::from_slice(
            &to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");

        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "invalid_config_value");
        assert_eq!(body["detail"], "Unknown section: agent");
        assert_eq!(std::fs::read(&config_path).expect("after"), before);
        let after: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).expect("after JSON"))
                .expect("JSON");
        assert_eq!(after["agent"], leftover);
    }

    #[test]
    fn region_choices_keep_the_device_separate_from_a_saved_country_and_language() {
        let empty = serde_json::Map::new();
        let automatic = super::profile_choices(&empty, &["en-US"], None);
        assert_eq!(automatic["region"]["automatic"], 1);
        assert!(automatic["region"]["selected"].is_null());
        assert!(automatic["region"]["device"].is_null());
        let config = json!({"identity": {"language": "es-419", "region": "EG"}});
        let choices = super::profile_choices(config.as_object().unwrap(), &["en-US"], Some("US"));
        let region = &choices["region"];
        assert_eq!(region["device"], "US");
        assert_eq!(region["selected"], "EG");
        assert_eq!(region["automatic"], 0);
        for (code, day) in [("US", 0), ("ES", 1), ("EG", 6), ("MV", 5)] {
            assert_eq!(region["days"][code], day);
        }
    }

    #[tokio::test]
    async fn region_writes_are_explicit_validated_atomic_and_resettable() {
        for method in ["POST", "PUT"] {
            let root = crate::test_support::established_root();
            let path = root.path().join("config/journal.json");
            let patch = |region| json!({"section": "identity", "data": {"region": region}});
            let (status, saved) = send(
                root.path(),
                method,
                json!({
                    "identity": {"region": " eg ", "timezone": "Europe/Madrid"}
                }),
            )
            .await;
            assert_eq!(status, 200, "{saved}");
            assert_eq!(saved["config"]["identity"]["region"], "EG");
            let before = std::fs::read(&path).unwrap();
            for bad in [
                json!("ZZ"),
                json!(""),
                json!("es-419"),
                json!(1),
                json!(false),
            ] {
                let mut body = patch(bad);
                body["data"]["timezone"] = json!("UTC");
                let (status, error) = send(root.path(), method, body).await;
                assert_eq!(status, 400, "{error}");
                assert_eq!(error["reason_code"], "invalid_config_value");
                assert_eq!(error["field"], "region");
                assert_eq!(std::fs::read(&path).unwrap(), before);
            }
            let (_, read) = send(root.path(), "GET", json!({})).await;
            assert_eq!(read["identity"]["region"], "EG");
            for _ in 0..2 {
                let (status, saved) =
                    send(root.path(), method, patch(serde_json::Value::Null)).await;
                assert_eq!(status, 200, "{saved}");
                let disk: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
                assert!(disk["identity"].get("region").is_none());
                assert_eq!(disk["identity"]["timezone"], "Europe/Madrid");
                assert!(saved["config"]["identity"].get("region").is_none());
            }
        }
    }

    #[tokio::test]
    async fn identity_name_refuses_a_path_shaped_value() {
        for name in ["~/x", "a/b", "a\\b"] {
            let root = crate::test_support::established_root();
            let (status, body) = post_identity(
                root.path(),
                json!({"section":"identity","data":{"name":name}}),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{name}");
            assert_eq!(body["reason_code"], "invalid_config_value");
            assert_eq!(identity_field(root.path(), "name"), None);
        }
    }

    #[tokio::test]
    async fn identity_name_accepts_a_benign_value() {
        let root = crate::test_support::established_root();
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"name":"Ada"}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(identity_field(root.path(), "name").as_deref(), Some("Ada"));
        let principal = solstone_core_entity::read_journal_principal(root.path())
            .unwrap()
            .expect("profile save creates the owner Person");
        assert_eq!(principal["name"], "Ada");
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"name":"Ada"}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(
            solstone_core_entity::load_all_journal_entities(root.path())
                .unwrap()
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn identity_write_preserves_existing_language_on_disk_and_in_projection() {
        let root = crate::test_support::established_root();
        let config_path = root.path().join("config/journal.json");
        let mut raw: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();
        raw.as_object_mut()
            .unwrap()
            .entry("identity")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap()
            .insert("language".into(), json!("th"));
        std::fs::write(&config_path, serde_json::to_string_pretty(&raw).unwrap()).unwrap();

        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"preferred":"Mina","timezone":"Asia/Bangkok"}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(
            identity_field(root.path(), "language").as_deref(),
            Some("th")
        );
        assert_eq!(
            identity_field(root.path(), "preferred").as_deref(),
            Some("Mina")
        );

        let saved: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();
        let projected = super::project_public_config(saved).expect("public projection succeeds");
        assert_eq!(projected["identity"]["language"], json!("th"));
    }

    #[test]
    fn picking_a_journal_language_says_when_recordings_would_wait() {
        for (tag, waits) in [
            ("ko", false),
            ("ja", false),
            ("mr", true),
            ("vi", false),
            ("en-US", false),
            ("de", false),
            ("te", false),
            ("zh-Hans", false),
        ] {
            assert_eq!(super::speech_would_wait(tag), waits, "{tag}");
        }
    }

    #[test]
    fn the_language_picker_gives_the_portal_its_own_name_for_a_language() {
        let choice =
            super::journal_language_choice(&serde_json::Map::new(), &["en-US", "vi", "zh-Hans"]);
        assert_eq!(
            choice["options"],
            json!([
                { "tag": "en-US", "name": "English" },
                { "tag": "vi", "name": "tiếng Việt" },
                { "tag": "zh-Hans", "name": "中文（简体）", "portal_language": "zh-hans" },
            ])
        );
    }

    #[test]
    fn the_language_picker_keeps_packaged_recognition_languages_independent_of_writing() {
        let all_languages = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr", "pt-BR", "id",
            "ja", "ko", "mr", "vi",
        ];
        let empty = serde_json::Map::new();
        let english_only = super::journal_language_choice(&empty, &["en-US"]);
        assert_eq!(english_only["options"], json!([]));
        assert_eq!(english_only["selected"], json!("en-US"));

        let choice = super::journal_language_choice(&empty, all_languages);
        let tags: Vec<&str> = choice["options"]
            .as_array()
            .expect("options")
            .iter()
            .map(|option| option["tag"].as_str().expect("tag"))
            .collect();
        assert_eq!(
            tags,
            [
                "en-US", "id", "de", "es-419", "fr", "it", "pt-BR", "vi", "mr", "hi", "te", "th",
                "my", "zh-Hans", "ja", "ko"
            ]
        );
        assert_eq!(choice["selected"], json!("en-US"));

        for (tag, output) in [
            ("th", Some("th")),
            ("pt-BR", Some("pt-BR")),
            ("id", Some("id")),
            ("ja", Some("ja")),
            ("ko", Some("ko")),
            ("mr", Some("mr")),
            ("vi", Some("vi")),
            ("my", None),
        ] {
            let cfg = json!({ "identity": { "language": tag } });
            let cfg = cfg.as_object().expect("object");
            assert_eq!(
                super::journal_language_choice(cfg, all_languages)["selected"],
                tag
            );
            assert_eq!(
                solstone_core_journal_config::output_language_from_config_for(cfg, all_languages),
                output
            );
        }
        let my = json!({ "identity": { "language": "my-MM" } });
        let my = my.as_object().expect("object");
        let available = super::journal_language_choice(my, &["en-US", "my"]);
        assert_eq!(available["options"][1]["tag"], "my");
        assert_eq!(available["selected"], "my");
        let absent = super::journal_language_choice(my, &["en-US", "th"]);
        assert_eq!(absent["options"][1]["tag"], "th");
        assert_eq!(absent["selected"], "en-US");
    }

    #[tokio::test]
    async fn identity_language_validates_against_packaged_locales_and_allows_clearing() {
        use super::{LockOptions, update_with_packaged};
        use axum::body::Bytes;
        use serde_json::Value;
        let root = crate::test_support::established_root();
        let all_ten = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
        ];
        // Under English-only packaging: `en-US` (canonicalized) and `""` succeed;
        // un-packaged draft locales and non-strings are refused with 400 invalid_config_value.
        for (input, expected) in [("en-us", "en-US"), ("en-US", "en-US"), ("  ", "")] {
            let resp = update_with_packaged(
                "en-US",
                root.path().to_path_buf(),
                LockOptions::default(),
                Bytes::from(json!({"section":"identity","data":{"language":input}}).to_string()),
                &["en-US"],
            )
            .await;
            assert_eq!(resp.status(), axum::http::StatusCode::OK, "{input}");
            assert_eq!(
                identity_field(root.path(), "language").as_deref(),
                Some(expected)
            );
        }
        for rejected in [
            json!("th"),
            json!("zh-Hans"),
            json!("xx-NOPE"),
            json!(null),
            json!(true),
            json!(42),
            json!([]),
            json!({}),
        ] {
            let resp = update_with_packaged(
                "en-US",
                root.path().to_path_buf(),
                LockOptions::default(),
                Bytes::from(json!({"section":"identity","data":{"language":rejected}}).to_string()),
                &["en-US"],
            )
            .await;
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::BAD_REQUEST,
                "{rejected:?}"
            );
            let body = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
                .await
                .unwrap();
            let parsed: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(parsed["reason_code"], "invalid_config_value");
        }

        // Once all 10 locales are packaged, PUT/POST accepts canonicalized packaged tags
        // and still rejects un-packaged or non-canonical regional tags.
        for (input, expected) in [
            ("th", "th"),
            ("zh-hans", "zh-Hans"),
            ("ES-419", "es-419"),
            ("hi", "hi"),
            ("", ""),
        ] {
            let resp = update_with_packaged(
                "en-US",
                root.path().to_path_buf(),
                LockOptions::default(),
                Bytes::from(json!({"section":"identity","data":{"language":input}}).to_string()),
                all_ten,
            )
            .await;
            assert_eq!(resp.status(), axum::http::StatusCode::OK, "{input}");
            assert_eq!(
                identity_field(root.path(), "language").as_deref(),
                Some(expected)
            );
        }
        for rejected in [json!("ja"), json!("zh-TW"), json!("en-GB"), json!("xx")] {
            let resp = update_with_packaged(
                "en-US",
                root.path().to_path_buf(),
                LockOptions::default(),
                Bytes::from(json!({"section":"identity","data":{"language":rejected}}).to_string()),
                all_ten,
            )
            .await;
            assert_eq!(
                resp.status(),
                axum::http::StatusCode::BAD_REQUEST,
                "{rejected:?}"
            );
        }

        // Also exercise real PUT /app/settings/api/config route end-to-end.
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"language":"en-US"}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        for accepted in ["th", "ja", "ko", "mr", "vi"] {
            let (status, _) = post_identity(
                root.path(),
                json!({"section":"identity","data":{"language":accepted}}),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::OK, "{accepted}");
            assert_eq!(
                identity_field(root.path(), "language").as_deref(),
                Some(accepted),
                "{accepted}"
            );
        }
        for rejected in ["ar", "zh-TW"] {
            let (status, body) = post_identity(
                root.path(),
                json!({"section":"identity","data":{"language":rejected}}),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{rejected}");
            assert_eq!(body["reason_code"], "invalid_config_value", "{rejected}");
        }
    }

    #[tokio::test]
    async fn identity_preferred_refuses_a_path_shaped_value() {
        for name in ["~/x", "a/b", "a\\b"] {
            let root = crate::test_support::established_root();
            let (status, body) = post_identity(
                root.path(),
                json!({"section":"identity","data":{"preferred":name}}),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{name}");
            assert_eq!(body["reason_code"], "invalid_config_value");
            assert_eq!(identity_field(root.path(), "preferred"), None);
        }
    }

    #[tokio::test]
    async fn identity_preferred_accepts_a_benign_value() {
        let root = crate::test_support::established_root();
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"preferred":"Ada"}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(
            identity_field(root.path(), "preferred").as_deref(),
            Some("Ada")
        );
    }

    #[tokio::test]
    async fn identity_path_shaped_write_is_refused_for_every_request_shape() {
        for body in [
            json!({"section":"identity","data":{"name":"~/x"}}),
            json!({"section":"identity","key":"preferred","value":"a/b"}),
            json!({"identity":{"name":"a\\b"}}),
        ] {
            let root = crate::test_support::established_root();
            let (status, response) = post_identity(root.path(), body.clone()).await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{body}");
            assert_eq!(response["reason_code"], "invalid_config_value");
            assert_eq!(identity_field(root.path(), "name"), None);
            assert_eq!(identity_field(root.path(), "preferred"), None);
        }
    }

    #[tokio::test]
    async fn identity_refuses_control_chars_and_placeholders_without_mutating_principal() {
        let root = crate::test_support::established_root();
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"name":"Ada Lovelace","preferred":"Ada"}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let before = solstone_core_entity::read_journal_principal(root.path())
            .unwrap()
            .unwrap();

        for bad in [
            "Ada\0Lovelace",
            "Ada\nLovelace",
            "Owner",
            "User",
            "Speaker 1",
        ] {
            let (status, body) = post_identity(
                root.path(),
                json!({"section":"identity","data":{"preferred":bad}}),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{bad:?}");
            assert_eq!(body["reason_code"], "invalid_config_value", "{bad:?}");
        }
        assert_eq!(
            identity_field(root.path(), "preferred").as_deref(),
            Some("Ada")
        );
        assert_eq!(
            solstone_core_entity::read_journal_principal(root.path()).unwrap(),
            Some(before)
        );
    }

    #[tokio::test]
    async fn identity_profile_rename_syncs_existing_principal_in_place() {
        let root = crate::test_support::established_root();
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"name":"Jane Doe","preferred":"jdoe","email_addresses":["old@example.org"]}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let initial = solstone_core_entity::read_journal_principal(root.path())
            .unwrap()
            .unwrap();
        let original_id = initial["id"].as_str().unwrap().to_owned();
        assert_eq!(initial["name"], "jdoe");

        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"name":"Jane Smith","preferred":"Jane","aliases":["Jay"],"email_addresses":["jane@example.org"]}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let updated = solstone_core_entity::read_journal_principal(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(updated["id"], original_id);
        assert_eq!(updated["name"], "Jane");
        assert_eq!(updated["aka"], json!(["Jane Smith", "Jay"]));
        assert_eq!(updated["emails"], json!(["jane@example.org"]));

        // Clearing all configured name fields saves and leaves the established principal intact.
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"name":"","preferred":"","aliases":[]}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(
            solstone_core_entity::read_journal_principal(root.path())
                .unwrap()
                .unwrap()["name"],
            "Jane"
        );
    }

    #[tokio::test]
    async fn unrelated_profile_fields_save_on_empty_name_journal() {
        let root = crate::test_support::established_root();
        let (status, _) = post_identity(
            root.path(),
            json!({"section":"identity","data":{"timezone":"America/Denver","bio":"builder"}}),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(
            identity_field(root.path(), "timezone").as_deref(),
            Some("America/Denver")
        );
    }

    #[tokio::test]
    async fn ac5_tokened_config_masks_token_and_live_responses_never_leak_it() {
        for (phase, expected) in [("tokened", true), ("rich", false)] {
            let root = crate::test_support::phase_root(phase);
            let router = crate::test_support::shell_router(root.path());
            let config = router
                .clone()
                .oneshot(
                    Request::get("/app/settings/api/config")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            let body: serde_json::Value = serde_json::from_slice(
                &to_bytes(config.into_body(), usize::MAX)
                    .await
                    .expect("body"),
            )
            .expect("JSON");
            assert_eq!(body["env"]["PLAUD_ACCESS_TOKEN"], expected, "{phase}");
            for name in crate::test_support::corpus()["phases"][phase]
                .as_object()
                .expect("phase")
                .keys()
                .filter(|name| name.starts_with("GET "))
            {
                let response = router
                    .clone()
                    .oneshot(
                        Request::get(crate::test_support::request_path(name))
                            .body(Body::empty())
                            .expect("request"),
                    )
                    .await
                    .expect("response");
                let bytes = to_bytes(response.into_body(), usize::MAX)
                    .await
                    .expect("body");
                let text = String::from_utf8_lossy(&bytes);
                assert!(
                    !text.contains("plaud-token-MUST-NOT-LEAK"),
                    "{phase} {name}"
                );
                assert!(!text.contains("MUST-NOT-LEAK"), "{phase} {name}");
            }
        }
    }

    #[tokio::test]
    async fn config_loads_journal_name_projection_omits_it_and_section_journal_write_refused() {
        let root = crate::test_support::phase_root("rich");
        let raw_disk: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.path().join("config/journal.json")).expect("raw config"),
        )
        .expect("JSON");
        assert_eq!(raw_disk["journal"]["name"], "Analytical Engine");

        let router = crate::test_support::shell_router(root.path());
        let get_response = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/config")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(get_response.status(), axum::http::StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(
            &to_bytes(get_response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert!(body.get("journal").is_none());

        let put_response = router
            .oneshot(
                Request::put("/app/settings/api/config")
                    .body(Body::from(
                        serde_json::to_vec(&json!({
                            "section": "journal",
                            "data": { "name": "Difference Engine" }
                        }))
                        .expect("body"),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(put_response.status(), axum::http::StatusCode::BAD_REQUEST);
        let put_body: serde_json::Value = serde_json::from_slice(
            &to_bytes(put_response.into_body(), usize::MAX)
                .await
                .expect("body"),
        )
        .expect("JSON");
        assert_eq!(put_body["reason_code"], "invalid_config_value");
        assert_eq!(put_body["detail"], "Unknown section: journal");

        let after_disk: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.path().join("config/journal.json")).expect("after config"),
        )
        .expect("JSON");
        assert_eq!(after_disk["journal"]["name"], "Analytical Engine");
    }

    #[test]
    fn processing_validation_messages_preserve_english_and_localize_for_packaged_locales() {
        use solstone_core_convey_http::window_catalog::{ENGLISH, packaged_locale};
        use solstone_core_journal_config::processing::ProcessingValidationError;

        let cases = [
            (
                ProcessingValidationError::NotObject,
                "processing must be an object",
            ),
            (
                ProcessingValidationError::HistoryConfirmedNotBoolean,
                "processing history_confirmed must be a boolean",
            ),
            (
                ProcessingValidationError::InvalidMode,
                "processing mode must be realtime or deferred",
            ),
            (
                ProcessingValidationError::GateNotObject,
                "processing gate must be an object",
            ),
            (
                ProcessingValidationError::ConditionNotObject("time_window"),
                "time_window must be an object",
            ),
            (
                ProcessingValidationError::ConditionEnabledNotBoolean("display_powersave"),
                "display_powersave.enabled must be a boolean",
            ),
            (
                ProcessingValidationError::TimeWindowFieldFormat("start"),
                "time_window.start must be HH:MM",
            ),
        ];
        let private = packaged_locale(Some("en-XA"));
        for (error, expected_english) in cases {
            assert_eq!(
                super::processing_validation_detail(ENGLISH, error),
                expected_english
            );
            if private != ENGLISH {
                assert_ne!(
                    super::processing_validation_detail(private, error),
                    expected_english
                );
            }
        }
    }

    fn credential_seeded_config() -> (
        serde_json::Map<String, serde_json::Value>,
        Vec<&'static str>,
    ) {
        let sentinels = vec![
            "oura-client-id-SECRET",
            "oura-client-secret-SECRET",
            "oura-access-token-SECRET",
            "oura-refresh-token-SECRET",
            "backup-daily-key-SECRET",
            "backup-recovery-key-SECRET",
            "backup-s3-key-id-SECRET",
            "backup-s3-secret-key-SECRET",
            "backup-pending-hmac-SECRET",
            "services-account-id-SECRET",
            "services-fingerprint-SECRET",
            "services-prior-local-cred-SECRET",
            "services-attempt-detail-SECRET",
            "voice-openai-key-SECRET",
            "email-app-password-SECRET",
            "granola-api-key-SECRET",
            "garmin-api-key-SECRET",
            "providers-local-cred-SECRET",
            "env-plaud-token-SECRET",
            "env-openai-key-SECRET",
            "env-anthropic-key-SECRET",
            "env-google-key-SECRET",
            "convey-secret-SECRET",
            "convey-password-hash-SECRET",
            "dashboard-pin-verifier-SECRET",
            "convey-password-SECRET",
        ];
        let value = json!({
            "setup": { "completed_at": 1_700_000_000_000_i64 },
            "identity": { "name": "Ada Lovelace", "preferred": "Ada", "bio": "mathematician" },
            "some_future_section": { "kept": true },
            "dashboard_lock": { "verifier": "dashboard-pin-verifier-SECRET" },
            "service_key_validation": {
                "plaud": { "valid": true },
                "other": { "valid": false }
            },
            "support": { "portal_url": "https://support.example.org" },
            "oura": {
                "client_id": "oura-client-id-SECRET",
                "client_secret": "oura-client-secret-SECRET",
                "tokens": {
                    "access_token": "oura-access-token-SECRET",
                    "refresh_token": "oura-refresh-token-SECRET",
                    "token_type": "Bearer",
                    "expires_at": 1_800_000_000_i64
                }
            },
            "backup": {
                "enabled": true,
                "daily_key": "backup-daily-key-SECRET",
                "recovery_key": "backup-recovery-key-SECRET",
                "destination": {
                    "kind": "s3",
                    "bucket": "example-bucket",
                    "credentials": {
                        "access_key_id": "backup-s3-key-id-SECRET",
                        "secret_access_key": "backup-s3-secret-key-SECRET"
                    }
                },
                "pending_key_revocation": {
                    "old_key_hmac": "backup-pending-hmac-SECRET"
                }
            },
            "services": {
                "confidential": {
                    "account_id": "services-account-id-SECRET",
                    "endpoint_url": "https://confidential.example.org",
                    "credential_fingerprint_sha256": "services-fingerprint-SECRET",
                    "prior_local_endpoint": {
                        "url": "http://127.0.0.1:8080/v1",
                        "credential": "services-prior-local-cred-SECRET"
                    }
                },
                "confidential_attempt": {
                    "detail": "services-attempt-detail-SECRET"
                }
            },
            "voice": {
                "openai_api_key": "voice-openai-key-SECRET",
                "model": "gpt-realtime",
                "brain_model": "haiku"
            },
            "granola": {
                "api_key": "granola-api-key-SECRET"
            },
            "email": {
                "provider": "gmail",
                "account": "ada@example.com",
                "app_password": "email-app-password-SECRET"
            },
            "garmin": {
                "api_key": "garmin-api-key-SECRET",
                "key_expires_on": "2027-02-22"
            },
            "providers": {
                "local": {
                    "url": "http://127.0.0.1:8080/v1",
                    "credential": "providers-local-cred-SECRET"
                }
            },
            "env": {
                "PLAUD_ACCESS_TOKEN": "env-plaud-token-SECRET",
                "OPENAI_API_KEY": "env-openai-key-SECRET",
                "ANTHROPIC_API_KEY": "env-anthropic-key-SECRET",
                "GOOGLE_API_KEY": "env-google-key-SECRET"
            },
            "convey": {
                "bind": "127.0.0.1",
                "secret": "convey-secret-SECRET",
                "password_hash": "convey-password-hash-SECRET",
                "password": "convey-password-SECRET"
            }
        });
        (value.as_object().expect("config object").clone(), sentinels)
    }

    #[test]
    fn project_public_config_strips_all_credential_bearing_sections() {
        let (raw, sentinels) = credential_seeded_config();
        let projected = super::project_public_config(raw).expect("projection succeeds");
        let serialized = serde_json::to_string(&projected).expect("JSON");

        for sentinel in &sentinels {
            assert!(
                !serialized.contains(sentinel),
                "projected config leaked {sentinel}"
            );
        }
        assert!(!serialized.contains("SECRET"));
        for section in [
            "dashboard_lock",
            "oura",
            "backup",
            "services",
            "voice",
            "email",
            "granola",
            "garmin",
            "providers",
            "support",
            "service_key_validation",
        ] {
            assert!(
                projected.get(section).is_none(),
                "projected config retained redacted section {section}"
            );
        }
        assert_eq!(projected["env"], json!({"PLAUD_ACCESS_TOKEN": true}));
        assert_eq!(
            projected["key_validation"],
            json!({"plaud": {"valid": true}})
        );
        assert_eq!(projected["convey"], json!({"bind": "127.0.0.1"}));
        assert_eq!(projected["identity"]["name"], "Ada Lovelace");
        assert_eq!(projected["some_future_section"], json!({"kept": true}));

        // Malformed (non-object) shapes in redacted sections must still fail closed.
        let malformed = json!({
            "oura": "malformed-oura-SECRET",
            "email": "malformed-email-SECRET",
            "garmin": "malformed-garmin-SECRET",
            "backup": ["malformed-backup-SECRET"],
            "services": "malformed-services-SECRET",
            "voice": ["malformed-voice-SECRET"],
            "identity": { "name": "Ada" }
        })
        .as_object()
        .expect("object")
        .clone();
        let projected_malformed =
            super::project_public_config(malformed).expect("malformed projection succeeds");
        let malformed_text = serde_json::to_string(&projected_malformed).expect("JSON");
        assert!(!malformed_text.contains("SECRET"));
        for section in ["oura", "email", "garmin", "backup", "services", "voice"] {
            assert!(projected_malformed.get(section).is_none());
        }
    }

    #[tokio::test]
    async fn settings_api_config_redacts_secrets_across_get_put_and_post_without_clobbering_disk() {
        let root = crate::test_support::established_root();
        let (seeded, sentinels) = credential_seeded_config();
        let config_path = root.path().join("config/journal.json");
        std::fs::write(
            &config_path,
            serde_json::to_vec(&seeded).expect("seeded JSON"),
        )
        .expect("write seeded config");

        let router = crate::test_support::shell_router(root.path());

        let get_response = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/config")
                    .body(Body::empty())
                    .expect("GET request"),
            )
            .await
            .expect("GET response");
        assert_eq!(get_response.status(), axum::http::StatusCode::OK);
        let get_bytes = to_bytes(get_response.into_body(), usize::MAX)
            .await
            .expect("GET body");
        let get_text = String::from_utf8_lossy(&get_bytes);
        let get_json: serde_json::Value = serde_json::from_slice(&get_bytes).expect("GET JSON");

        let put_response = router
            .clone()
            .oneshot(
                Request::put("/app/settings/api/config")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"section": "identity", "data": {"preferred": "Augusta"}})
                            .to_string(),
                    ))
                    .expect("PUT request"),
            )
            .await
            .expect("PUT response");
        assert_eq!(put_response.status(), axum::http::StatusCode::OK);
        let put_bytes = to_bytes(put_response.into_body(), usize::MAX)
            .await
            .expect("PUT body");
        let put_text = String::from_utf8_lossy(&put_bytes);
        let put_json: serde_json::Value = serde_json::from_slice(&put_bytes).expect("PUT JSON");
        assert_eq!(put_json["config"]["identity"]["preferred"], "Augusta");

        let post_response = router
            .clone()
            .oneshot(
                Request::post("/app/settings/api/config")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"section": "identity", "data": {"bio": "analyst"}}).to_string(),
                    ))
                    .expect("POST request"),
            )
            .await
            .expect("POST response");
        assert_eq!(post_response.status(), axum::http::StatusCode::OK);
        let post_bytes = to_bytes(post_response.into_body(), usize::MAX)
            .await
            .expect("POST body");
        let post_text = String::from_utf8_lossy(&post_bytes);
        let post_json: serde_json::Value = serde_json::from_slice(&post_bytes).expect("POST JSON");
        assert_eq!(post_json["config"]["identity"]["bio"], "analyst");

        for (label, text, config_obj) in [
            ("GET", get_text.as_ref(), &get_json),
            ("PUT", put_text.as_ref(), &put_json["config"]),
            ("POST", post_text.as_ref(), &post_json["config"]),
        ] {
            for sentinel in &sentinels {
                assert!(!text.contains(sentinel), "{label} leaked {sentinel}");
            }
            assert!(!text.contains("SECRET"), "{label} leaked a secret sentinel");
            for section in [
                "oura",
                "backup",
                "services",
                "voice",
                "email",
                "granola",
                "garmin",
                "providers",
            ] {
                assert!(
                    config_obj.get(section).is_none(),
                    "{label} returned redacted section {section}"
                );
            }
        }

        // Direct writes to redacted sections remain refused and leak nothing.
        for section in ["oura", "email", "garmin", "backup", "services", "voice"] {
            let refused = router
                .clone()
                .oneshot(
                    Request::put("/app/settings/api/config")
                        .header("content-type", "application/json")
                        .body(Body::from(
                            json!({"section": section, "data": {"overwrite": true}}).to_string(),
                        ))
                        .expect("refused PUT"),
                )
                .await
                .expect("refused response");
            assert_eq!(
                refused.status(),
                axum::http::StatusCode::BAD_REQUEST,
                "PUT {section} must be refused"
            );
            let refused_bytes = to_bytes(refused.into_body(), usize::MAX)
                .await
                .expect("refused body");
            let refused_text = String::from_utf8_lossy(&refused_bytes);
            assert!(!refused_text.contains("SECRET"));
        }

        // Stored credentials on disk remain intact after GET/PUT/POST.
        let on_disk: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).expect("disk config"))
                .expect("disk JSON");
        for section in [
            "dashboard_lock",
            "oura",
            "backup",
            "services",
            "voice",
            "email",
            "granola",
            "garmin",
            "providers",
        ] {
            assert_eq!(
                on_disk.get(section),
                seeded.get(section),
                "disk section {section} was altered"
            );
        }
        assert_eq!(on_disk["identity"]["preferred"], "Augusta");
        assert_eq!(on_disk["identity"]["bio"], "analyst");
    }

    /// Audio that stays here again can turn what waited for the service into words.
    #[tokio::test]
    async fn changing_where_audio_is_transcribed_has_waiting_recordings_looked_at_again() {
        use solstone_core_callosum::{CallosumSocketConnection, CallosumSocketServer};
        use solstone_core_system::speech_routing::{
            SPEECH_PACK_DEMAND_EVENT, SPEECH_PACK_DEMAND_TRACT,
        };
        use std::time::Duration;

        let root = crate::test_support::established_root();
        std::fs::create_dir_all(root.path().join("health")).unwrap();
        let settings = root.path().join("config/journal.json");
        let mut config: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
        config["services"] = json!({"confidential": {}});
        config["transcribe"] = json!({"confidential_audio": true});
        std::fs::write(&settings, config.to_string()).unwrap();
        let socket = root.path().join("health/callosum.sock");
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(socket.clone());
        let bus = CallosumSocketServer::bind(&socket).await.unwrap();
        let mut heard = CallosumSocketConnection::new(&socket, serde_json::Map::new());
        heard.start();
        while bus.client_count() != 1 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let change = async |data: serde_json::Value| {
            let response = super::update_with_packaged(
                solstone_core_convey_http::window_catalog::ENGLISH,
                root.path().to_path_buf(),
                solstone_core_journal_config_write::LockOptions::default(),
                axum::body::Bytes::from(json!({"section": "transcribe", "data": data}).to_string()),
                &["en-US"],
            )
            .await;
            assert_eq!(response.status(), axum::http::StatusCode::OK, "{data}");
        };
        change(json!({"confidential_audio": false})).await;
        let hint = tokio::time::timeout(Duration::from_secs(5), heard.next_message())
            .await
            .expect("the coordinator is asked to look again")
            .unwrap();
        assert_eq!(hint.tract, SPEECH_PACK_DEMAND_TRACT);
        assert_eq!(hint.event, SPEECH_PACK_DEMAND_EVENT);
        // Nothing else in the section moves where audio goes.
        change(json!({"preserve_all": true})).await;
        let other = tokio::time::timeout(Duration::from_millis(200), heard.next_message()).await;
        assert!(other.is_err(), "{other:?}");
        heard.stop().await;
        bus.stop().await;
    }

    #[tokio::test]
    async fn transcribe_language_is_refused_until_offered_and_clearing_it_removes_the_key() {
        use solstone_core_journal_config::speech_language::ReleaseCatalog;
        use solstone_core_system::speech_routing::HostedSpeechCapabilities;

        let root = crate::test_support::established_root();
        let config_path = root.path().join("config/journal.json");
        let before = std::fs::read(&config_path).expect("initial config");

        // Dark catalog refuses additional spoken language with 400 and zero disk mutation.
        let dark_resp = super::update_with_packaged_and_speech(
            solstone_core_convey_http::window_catalog::ENGLISH,
            root.path().to_path_buf(),
            solstone_core_journal_config_write::LockOptions::default(),
            axum::body::Bytes::from(
                json!({"section": "transcribe", "data": {"language": "te"}}).to_string(),
            ),
            &["en-US"],
            ReleaseCatalog::dark(),
            HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .await;
        assert_eq!(dark_resp.status(), axum::http::StatusCode::BAD_REQUEST);
        assert_eq!(
            std::fs::read(&config_path).expect("unchanged config"),
            before
        );

        // A catalog that offers Telugu accepts the canonicalized alias "te-IN" -> "te".
        let offered_catalog = ReleaseCatalog::with_offered(&["te"]);
        let set_resp = super::update_with_packaged_and_speech(
            solstone_core_convey_http::window_catalog::ENGLISH,
            root.path().to_path_buf(),
            solstone_core_journal_config_write::LockOptions::default(),
            axum::body::Bytes::from(
                json!({"section": "transcribe", "data": {"language": "te-IN"}}).to_string(),
            ),
            &["en-US"],
            offered_catalog.clone(),
            HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .await;
        assert_eq!(set_resp.status(), axum::http::StatusCode::OK);
        let stored: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(stored["transcribe"]["language"], "te");

        // Clearing via null or "" removes the key completely (never writes Value::Null).
        let clear_resp = super::update_with_packaged_and_speech(
            solstone_core_convey_http::window_catalog::ENGLISH,
            root.path().to_path_buf(),
            solstone_core_journal_config_write::LockOptions::default(),
            axum::body::Bytes::from(
                json!({"section": "transcribe", "data": {"language": null}}).to_string(),
            ),
            &["en-US"],
            offered_catalog,
            HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .await;
        assert_eq!(clear_resp.status(), axum::http::StatusCode::OK);
        let cleared: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert!(
            cleared["transcribe"]
                .as_object()
                .unwrap()
                .get("language")
                .is_none(),
            "clearing transcribe.language must remove key instead of writing null"
        );
        let projected_cleared = super::project_transcribe(cleared["transcribe"].clone(), true);
        assert!(
            projected_cleared
                .as_object()
                .unwrap()
                .get("language")
                .is_none()
        );

        // Imported/migrated unsupported tag is preserved verbatim on read without coercion.
        let projected_imported = super::project_transcribe(json!({"language": "ja"}), true);
        assert_eq!(projected_imported["language"], "ja");

        // Portable speech_packs.auto_download persists sibling-preservingly; changing language NEVER
        // clears suppressed_languages; generic config PUT refuses writing suppressed_languages.
        solstone_core_system::speech_routing::suppress_journal_speech_language(
            root.path(),
            solstone_core_journal_config_write::LockOptions::default(),
            "te",
        )
        .expect("record opt-out");

        // Generic PUT cannot clear or edit suppressed_languages directly.
        let bad_sp = super::update_with_packaged_and_speech(
            solstone_core_convey_http::window_catalog::ENGLISH,
            root.path().to_path_buf(),
            solstone_core_journal_config_write::LockOptions::default(),
            axum::body::Bytes::from(
                json!({
                    "section": "transcribe",
                    "data": {"speech_packs": {"suppressed_languages": []}}
                })
                .to_string(),
            ),
            &["en-US"],
            ReleaseCatalog::with_offered(&["te"]),
            HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .await;
        assert_eq!(bad_sp.status(), axum::http::StatusCode::BAD_REQUEST);

        // Toggling auto_download to false and switching language to te preserves suppressed_languages:["te"].
        let sp_resp = super::update_with_packaged_and_speech(
            solstone_core_convey_http::window_catalog::ENGLISH,
            root.path().to_path_buf(),
            solstone_core_journal_config_write::LockOptions::default(),
            axum::body::Bytes::from(
                json!({
                    "section": "transcribe",
                    "data": {
                        "language": "te",
                        "speech_packs": {"auto_download": false}
                    }
                })
                .to_string(),
            ),
            &["en-US"],
            ReleaseCatalog::with_offered(&["te"]),
            HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .await;
        assert_eq!(sp_resp.status(), axum::http::StatusCode::OK);
        let after_sp: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(after_sp["transcribe"]["language"], "te");
        assert_eq!(
            after_sp["transcribe"]["speech_packs"]["auto_download"],
            false
        );
        assert_eq!(
            after_sp["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["te"])
        );

        // Switching spoken language back to en-US and then to te again still NEVER clears opt-out!
        for lang in ["en-US", "de", "te"] {
            let switch_resp = super::update_with_packaged_and_speech(
                solstone_core_convey_http::window_catalog::ENGLISH,
                root.path().to_path_buf(),
                solstone_core_journal_config_write::LockOptions::default(),
                axum::body::Bytes::from(
                    json!({"section": "transcribe", "data": {"language": lang}}).to_string(),
                ),
                &["en-US"],
                ReleaseCatalog::with_offered(&["te"]),
                HostedSpeechCapabilities::production_default(),
                "linux",
                "x86_64",
            )
            .await;
            assert_eq!(switch_resp.status(), axum::http::StatusCode::OK);
        }
        let after_switches: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(
            after_switches["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["te"])
        );
        assert_eq!(
            after_switches["transcribe"]["speech_packs"]["auto_download"],
            false
        );

        // Explicit install lifts opt-out; setting auto_download back to true prunes speech_packs.
        solstone_core_system::speech_routing::clear_journal_speech_language_suppression(
            root.path(),
            solstone_core_journal_config_write::LockOptions::default(),
            "te",
        )
        .expect("explicit install lifts opt-out");
        let reset_auto = super::update_with_packaged_and_speech(
            solstone_core_convey_http::window_catalog::ENGLISH,
            root.path().to_path_buf(),
            solstone_core_journal_config_write::LockOptions::default(),
            axum::body::Bytes::from(
                json!({
                    "section": "transcribe",
                    "data": {"speech_packs": {"auto_download": true}}
                })
                .to_string(),
            ),
            &["en-US"],
            ReleaseCatalog::with_offered(&["te"]),
            HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .await;
        assert_eq!(reset_auto.status(), axum::http::StatusCode::OK);
        let pruned: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert!(
            pruned["transcribe"]
                .as_object()
                .unwrap()
                .get("speech_packs")
                .is_none(),
            "returning to default policy must omit speech_packs"
        );
    }
}
