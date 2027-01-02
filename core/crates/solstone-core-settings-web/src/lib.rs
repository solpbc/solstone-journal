// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native read routes for the Settings Convey surface.

use std::path::PathBuf;

use axum::{
    Extension, Router,
    routing::{delete, get, post, put},
};
use solstone_core_convey_http::{
    coalesce::ResponseLocale, identity::AccessBasis, window_catalog::response_locale,
};
use solstone_core_journal_io::LockOptions;

/// Normalize a journal root path for process-level `Weak` live-slot registries so symlinked
/// paths (e.g., `/var/folders` vs `/private/var/folders`) match consistently.
pub(crate) fn root_key(root: &std::path::Path) -> PathBuf {
    std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf())
}

/// Normalized catalog sync state shared across journal sync providers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogSyncState {
    Connected,
    SettingUp,
    Paused,
    Attention,
    Disconnected,
    Available,
    Off,
}

/// Read-only sync provider summary for `GET /app/sources/api/catalog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSyncStatus {
    pub state: CatalogSyncState,
    pub attention_code: Option<String>,
}

mod activities;
mod assets;
mod config;
mod convey;
mod email;
pub use email::catalog_status as email_catalog_status;
pub use email::microsoft_sign_in_offered as email_microsoft_sign_in_offered;
pub use email::needs_attention as email_needs_attention;
pub use email::start_sign_in_holder;
mod facets;
mod garmin;
pub use garmin::{
    GARMIN_AVAILABLE, catalog_status_at as garmin_catalog_status_at,
    catalog_status_for as garmin_catalog_status_for, needs_attention as garmin_needs_attention,
    needs_attention_at as garmin_needs_attention_at,
};
mod bluesky;
mod home_assistant;
mod lunchmoney;
pub use bluesky::catalog_summary as bluesky_catalog_summary;
pub use home_assistant::catalog_summary as home_assistant_catalog_summary;
pub use lunchmoney::catalog_summary as lunchmoney_catalog_summary;
mod granola;
pub use granola::catalog_status as granola_catalog_status;
pub use granola::needs_attention as granola_needs_attention;
mod http;
mod icons;
mod keys;
mod logs;
pub mod ocr_packs;
pub use ocr_packs::OcrPacksService;
mod oura;
mod owner_voice;
pub use oura::{
    OURA_AVAILABLE, catalog_status as oura_catalog_status, needs_attention as oura_needs_attention,
};
mod plaud;
pub use plaud::catalog_status as plaud_catalog_status;
pub use plaud::needs_attention as plaud_needs_attention;
mod processing;
mod request_body;
mod retention;
mod retention_executor;
pub mod speech_packs;
pub use speech_packs::SpeechPacksService;
mod state;
mod storage;
mod sync;
mod sync_authority;
pub use sync::{parse_sync_update, source_sync_plaud_available};
pub use sync_authority::{SourceSyncAuthority, SourceSyncDelegate, SourceSyncResponse};
mod transcribe;
mod trash;
mod vision;

pub fn routes(journal_root: PathBuf) -> Router {
    routes_with_lock_options(journal_root, LockOptions::default())
}

pub fn routes_with_target_use(
    journal_root: PathBuf,
    target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
) -> Router {
    routes_with_speech_packs(
        journal_root,
        target_use,
        LockOptions::default(),
        SpeechPacksService::dark(),
    )
}

pub fn routes_with_lock_options(journal_root: PathBuf, config_lock_options: LockOptions) -> Router {
    let target_use =
        solstone_core_journal_io::whole_journal_restore::TargetUseOwner::new(&journal_root);
    routes_with_speech_packs(
        journal_root,
        target_use,
        config_lock_options,
        SpeechPacksService::dark(),
    )
}

pub fn routes_with_speech_packs(
    journal_root: PathBuf,
    target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    config_lock_options: LockOptions,
    speech_packs: SpeechPacksService,
) -> Router {
    routes_with_speech_packs_and_ocr(
        journal_root,
        target_use,
        config_lock_options,
        speech_packs,
        OcrPacksService::dark(false),
    )
}

pub fn routes_with_speech_packs_and_ocr(
    journal_root: PathBuf,
    target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    config_lock_options: LockOptions,
    speech_packs: SpeechPacksService,
    ocr_packs: OcrPacksService,
) -> Router {
    let email_service =
        email::EmailService::live_with_target_use(journal_root.clone(), target_use.clone());
    routes_with_services(
        journal_root,
        target_use,
        config_lock_options,
        email_service,
        speech_packs,
        ocr_packs,
    )
}

#[cfg(test)]
pub(crate) fn routes_with_email_service(
    journal_root: PathBuf,
    config_lock_options: LockOptions,
    email_service: email::EmailService,
) -> Router {
    let target_use =
        solstone_core_journal_io::whole_journal_restore::TargetUseOwner::new(&journal_root);
    routes_with_services(
        journal_root,
        target_use,
        config_lock_options,
        email_service,
        SpeechPacksService::dark(),
        OcrPacksService::dark(false),
    )
}

pub(crate) fn routes_with_services(
    journal_root: PathBuf,
    target_use: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    config_lock_options: LockOptions,
    email_service: email::EmailService,
    speech_packs: SpeechPacksService,
    ocr_packs: OcrPacksService,
) -> Router {
    let config_get_root = journal_root.clone();
    let journal_language_root = journal_root.clone();
    let config_put_root = journal_root.clone();
    let config_put_target = target_use.clone();
    let config_put_speech = speech_packs.clone();
    let config_put_ocr = ocr_packs.clone();
    let config_post_root = journal_root.clone();
    let config_post_target = target_use.clone();
    let config_post_speech = speech_packs.clone();
    let config_post_ocr = ocr_packs.clone();
    let ocr_status_root = journal_root.clone();
    let ocr_status_service = ocr_packs.clone();
    let ocr_notices_root = journal_root.clone();
    let ocr_notices_service = ocr_packs.clone();
    let ocr_install_root = journal_root.clone();
    let ocr_install_target = target_use.clone();
    let ocr_install_service = ocr_packs.clone();
    let ocr_retry_root = journal_root.clone();
    let ocr_retry_target = target_use.clone();
    let ocr_retry_service = ocr_packs.clone();
    let ocr_cancel_root = journal_root.clone();
    let ocr_cancel_target = target_use.clone();
    let ocr_cancel_service = ocr_packs.clone();
    let ocr_remove_root = journal_root.clone();
    let ocr_remove_target = target_use.clone();
    let ocr_remove_service = ocr_packs;
    let convey_root = journal_root.clone();
    let transcribe_root = journal_root.clone();
    let transcribe_speech = speech_packs.clone();
    let speech_install_root = journal_root.clone();
    let speech_install_target = target_use.clone();
    let speech_install_service = speech_packs.clone();
    let speech_cancel_root = journal_root.clone();
    let speech_cancel_target = target_use.clone();
    let speech_cancel_service = speech_packs.clone();
    let speech_retry_root = journal_root.clone();
    let speech_retry_target = target_use.clone();
    let speech_retry_service = speech_packs.clone();
    let speech_remove_root = journal_root.clone();
    let speech_remove_target = target_use.clone();
    let speech_remove_service = speech_packs.clone();
    let speech_rollback_root = journal_root.clone();
    let speech_rollback_target = target_use.clone();
    let speech_rollback_service = speech_packs.clone();
    let speech_notices_root = journal_root.clone();
    let speech_notices_service = speech_packs;
    let processing_root = journal_root.clone();
    let keys_root = journal_root.clone();
    let vision_get_root = journal_root.clone();
    let vision_put_root = journal_root.clone();
    let facets_root = journal_root.clone();
    let muted_facets_root = journal_root.clone();
    let clues_facets_root = journal_root.clone();
    let facet_get_root = journal_root.clone();
    let facet_put_root = journal_root.clone();
    let facet_delete_root = journal_root.clone();
    let facet_create_root = journal_root.clone();
    let facet_rename_root = journal_root.clone();
    let facet_activities_get_root = journal_root.clone();
    let facet_activities_add_root = journal_root.clone();
    let facet_activities_update_root = journal_root.clone();
    let facet_activities_delete_root = journal_root.clone();
    let logs_root = journal_root.clone();
    let facet_logs_root = journal_root.clone();
    let storage_root = journal_root.clone();
    let owner_voice_root = journal_root.clone();
    let storage_config_root = journal_root.clone();
    let maintenance_time_root = journal_root.clone();
    let removals_root = journal_root.clone();
    let trash_list_root = journal_root.clone();
    let trash_recover_root = journal_root.clone();
    let trash_erase_root = journal_root.clone();
    let trash_originals_root = journal_root.clone();
    let trash_empty_root = journal_root.clone();
    let trash_backups_root = journal_root.clone();
    let storage_put_root = journal_root.clone();
    let purge_root = journal_root.clone();
    let prune_logs_root = journal_root.clone();
    let granola_get_root = journal_root.clone();
    let granola_connect_root = journal_root.clone();
    let granola_disconnect_root = journal_root.clone();
    let granola_sync_root = journal_root.clone();
    let garmin_get_root = journal_root.clone();
    let garmin_connect_root = journal_root.clone();
    let garmin_disconnect_root = journal_root.clone();
    let garmin_sync_root = journal_root.clone();
    let garmin_backfill_root = journal_root.clone();
    let garmin_run_preview_root = journal_root.clone();
    let garmin_run_delete_root = journal_root.clone();
    let garmin_body_facet_get_root = journal_root.clone();
    let garmin_body_facet_post_root = journal_root.clone();
    let plaud_get_root = journal_root.clone();
    let plaud_disconnect_root = journal_root.clone();
    let plaud_begin_root = journal_root.clone();
    let plaud_cancel_root = journal_root.clone();
    let plaud_status_root = journal_root.clone();
    let plaud_finish_root = journal_root.clone();
    let plaud_sync_root = journal_root.clone();
    let sync_get_root = journal_root.clone();
    let lunch_routes = lunchmoney::routes(journal_root.clone());
    let home_routes = home_assistant::routes(journal_root.clone());
    let bluesky_routes = bluesky::routes(journal_root.clone());
    let oura_routes = oura::routes(journal_root.clone());
    let sync_put_root = journal_root;
    Router::new()
        .merge(oura_routes)
        .merge(bluesky_routes)
        .merge(home_routes)
        .merge(lunch_routes)
        .route("/app/settings/", get(assets::shell))
        .route(
            "/app/settings/api/granola",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                granola::get(response_locale(locale), granola_get_root.clone())
            })
            .post(move |locale: Option<Extension<ResponseLocale>>, body| {
                granola::connect(response_locale(locale), granola_connect_root.clone(), body)
            })
            .delete(move |locale: Option<Extension<ResponseLocale>>| {
                granola::disconnect(response_locale(locale), granola_disconnect_root.clone())
            }),
        )
        .route(
            "/app/settings/api/granola/sync",
            post(move |locale: Option<Extension<ResponseLocale>>| {
                granola::sync_now(response_locale(locale), granola_sync_root.clone())
            }),
        )
        .route(
            "/app/settings/api/garmin",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                garmin::get(response_locale(locale), garmin_get_root.clone())
            })
            .post(move |locale: Option<Extension<ResponseLocale>>, body| {
                garmin::connect(response_locale(locale), garmin_connect_root.clone(), body)
            })
            .delete(move |locale: Option<Extension<ResponseLocale>>| {
                garmin::disconnect(response_locale(locale), garmin_disconnect_root.clone())
            }),
        )
        .route(
            "/app/settings/api/garmin/sync",
            post(move |locale: Option<Extension<ResponseLocale>>| {
                garmin::sync_now(response_locale(locale), garmin_sync_root.clone())
            }),
        )
        .route(
            "/app/settings/api/garmin/backfill",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                garmin::backfill(response_locale(locale), garmin_backfill_root.clone(), body)
            }),
        )
        .route(
            "/app/settings/api/garmin/runs/{id}/delete",
            get(move |locale: Option<Extension<ResponseLocale>>, path| {
                garmin::run_delete_preview(
                    response_locale(locale),
                    garmin_run_preview_root.clone(),
                    path,
                )
            }),
        )
        .route(
            "/app/settings/api/garmin/runs/{id}",
            delete(
                move |locale: Option<Extension<ResponseLocale>>, path, headers, body| {
                    garmin::run_delete(
                        response_locale(locale),
                        garmin_run_delete_root.clone(),
                        path,
                        headers,
                        body,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/garmin/body-facet",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                garmin::body_facet_get(response_locale(locale), garmin_body_facet_get_root.clone())
            })
            .post(move |locale: Option<Extension<ResponseLocale>>, body| {
                garmin::body_facet_post(
                    response_locale(locale),
                    garmin_body_facet_post_root.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/plaud",
            get(
                move |locale: Option<Extension<ResponseLocale>>,
                      Extension(basis): Extension<AccessBasis>| {
                    plaud::get(response_locale(locale), plaud_get_root.clone(), basis)
                },
            )
            .delete(
                move |locale: Option<Extension<ResponseLocale>>,
                      Extension(basis): Extension<AccessBasis>| {
                    plaud::disconnect(
                        response_locale(locale),
                        plaud_disconnect_root.clone(),
                        basis,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/plaud/sign-in",
            post(
                move |locale: Option<Extension<ResponseLocale>>,
                      Extension(basis): Extension<AccessBasis>,
                      body| {
                    plaud::begin_sign_in(
                        response_locale(locale),
                        plaud_begin_root.clone(),
                        basis,
                        body,
                    )
                },
            )
            .delete(
                move |locale: Option<Extension<ResponseLocale>>,
                      Extension(basis): Extension<AccessBasis>| {
                    plaud::cancel_sign_in(response_locale(locale), plaud_cancel_root.clone(), basis)
                },
            ),
        )
        .route(
            "/app/settings/api/plaud/sign-in/{attempt_id}",
            get(
                move |locale: Option<Extension<ResponseLocale>>,
                      Extension(basis): Extension<AccessBasis>,
                      path| {
                    plaud::sign_in_status(
                        response_locale(locale),
                        plaud_status_root.clone(),
                        basis,
                        path,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/plaud/sign-in/{attempt_id}/finish",
            post(
                move |locale: Option<Extension<ResponseLocale>>,
                      Extension(basis): Extension<AccessBasis>,
                      path,
                      body| {
                    plaud::finish_sign_in(
                        response_locale(locale),
                        plaud_finish_root.clone(),
                        basis,
                        path,
                        body,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/plaud/sync",
            post(
                move |locale: Option<Extension<ResponseLocale>>,
                      Extension(basis): Extension<AccessBasis>,
                      delegate: Option<axum::Extension<SourceSyncDelegate>>| {
                    plaud::sync_now(
                        response_locale(locale),
                        plaud_sync_root.clone(),
                        basis,
                        delegate,
                    )
                },
            ),
        )
        .route("/app/settings/workspace", get(assets::workspace))
        .route("/app/settings/static/settings.js", get(assets::settings_js))
        .route("/app/settings/facets/{slug}", get(assets::shell))
        .route(
            "/app/settings/api/state",
            get(|locale: Option<Extension<ResponseLocale>>| state::get(response_locale(locale))),
        )
        .route(
            "/app/settings/api/config",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                config::get(response_locale(locale), config_get_root.clone())
            })
            .put(move |locale: Option<Extension<ResponseLocale>>, body| {
                config::update_with_speech_packs_and_ocr(
                    response_locale(locale),
                    config_put_root.clone(),
                    config_put_target.clone(),
                    config_lock_options,
                    config_put_speech.clone(),
                    config_put_ocr.clone(),
                    body,
                )
            })
            .post(move |locale: Option<Extension<ResponseLocale>>, body| {
                config::update_with_speech_packs_and_ocr(
                    response_locale(locale),
                    config_post_root.clone(),
                    config_post_target.clone(),
                    config_lock_options,
                    config_post_speech.clone(),
                    config_post_ocr.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/journal-language",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                config::journal_language(response_locale(locale), journal_language_root.clone())
            }),
        )
        .route(
            "/app/settings/api/convey/status",
            get(move || convey::status(convey_root.clone())),
        )
        .route(
            "/app/settings/api/transcribe",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                transcribe::get_with_speech_packs(
                    response_locale(locale),
                    transcribe_root.clone(),
                    transcribe_speech.clone(),
                )
            }),
        )
        .route(
            "/app/settings/api/speech-packs/install",
            post(move |body| {
                speech_packs::install(
                    speech_install_root.clone(),
                    speech_install_target.clone(),
                    config_lock_options,
                    speech_install_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/speech-packs/cancel",
            post(move |body| {
                speech_packs::cancel(
                    speech_cancel_root.clone(),
                    speech_cancel_target.clone(),
                    config_lock_options,
                    speech_cancel_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/speech-packs/retry",
            post(move |body| {
                speech_packs::retry(
                    speech_retry_root.clone(),
                    speech_retry_target.clone(),
                    config_lock_options,
                    speech_retry_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/speech-packs/remove",
            post(move |body| {
                speech_packs::remove(
                    speech_remove_root.clone(),
                    speech_remove_target.clone(),
                    config_lock_options,
                    speech_remove_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/speech-packs/rollback",
            post(move |body| {
                speech_packs::rollback(
                    speech_rollback_root.clone(),
                    speech_rollback_target.clone(),
                    config_lock_options,
                    speech_rollback_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/speech-packs/notices/{tag}",
            get(move |path| {
                speech_packs::notices(
                    speech_notices_root.clone(),
                    speech_notices_service.clone(),
                    path,
                )
            }),
        )
        .route(
            "/app/settings/api/ocr-packs",
            get(move || ocr_packs::status(ocr_status_root.clone(), ocr_status_service.clone())),
        )
        .route(
            "/app/settings/api/ocr-packs/install",
            post(move |body| {
                ocr_packs::install(
                    ocr_install_root.clone(),
                    ocr_install_target.clone(),
                    config_lock_options,
                    ocr_install_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/ocr-packs/retry",
            post(move |body| {
                ocr_packs::retry(
                    ocr_retry_root.clone(),
                    ocr_retry_target.clone(),
                    config_lock_options,
                    ocr_retry_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/ocr-packs/cancel",
            post(move |body| {
                ocr_packs::cancel(
                    ocr_cancel_root.clone(),
                    ocr_cancel_target.clone(),
                    config_lock_options,
                    ocr_cancel_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/ocr-packs/remove",
            post(move |body| {
                ocr_packs::remove(
                    ocr_remove_root.clone(),
                    ocr_remove_target.clone(),
                    config_lock_options,
                    ocr_remove_service.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/ocr-packs/notices/{tag}",
            get(move |path| {
                ocr_packs::notices(ocr_notices_root.clone(), ocr_notices_service.clone(), path)
            }),
        )
        .route(
            "/app/settings/api/transcribe/owner-voice",
            get(move || owner_voice::get(owner_voice_root.clone())),
        )
        .route(
            "/app/settings/api/processing",
            get(move || processing::get(processing_root.clone())),
        )
        .route(
            "/app/settings/api/validate-keys",
            get(keys::get).post(move |locale: Option<Extension<ResponseLocale>>, body| {
                keys::post(
                    response_locale(locale),
                    keys_root.clone(),
                    config_lock_options,
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/vision",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                vision::get(response_locale(locale), vision_get_root.clone())
            })
            .put(move |locale: Option<Extension<ResponseLocale>>, body| {
                vision::update(
                    response_locale(locale),
                    vision_put_root.clone(),
                    config_lock_options,
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/facets",
            get(move |query| facets::list(facets_root.clone(), query)),
        )
        .route(
            "/app/settings/api/facets/muted",
            get(move || facets::muted(muted_facets_root.clone())),
        )
        .route(
            "/app/settings/api/facets/clues",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                facets::clues(response_locale(locale), clues_facets_root.clone())
            }),
        )
        .route(
            "/app/settings/api/facet/{facet_name}",
            get(move |locale: Option<Extension<ResponseLocale>>, path| {
                facets::get_one(response_locale(locale), facet_get_root.clone(), path)
            })
            .put(
                move |locale: Option<Extension<ResponseLocale>>, path, body| {
                    facets::update(response_locale(locale), facet_put_root.clone(), path, body)
                },
            )
            .delete(
                move |locale: Option<Extension<ResponseLocale>>, path, headers, body| {
                    facets::delete(
                        response_locale(locale),
                        facet_delete_root.clone(),
                        path,
                        headers,
                        body,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/facet",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                facets::create(response_locale(locale), facet_create_root.clone(), body)
            }),
        )
        .route(
            "/app/settings/api/facet/{facet_name}/rename",
            post(
                move |locale: Option<Extension<ResponseLocale>>, path, body| {
                    facets::rename(
                        response_locale(locale),
                        facet_rename_root.clone(),
                        path,
                        body,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/activities/defaults",
            get(|locale: Option<Extension<ResponseLocale>>| {
                activities::defaults(response_locale(locale))
            }),
        )
        .route(
            "/app/settings/api/facet/{facet_name}/activities",
            get(move |locale: Option<Extension<ResponseLocale>>, path| {
                activities::for_facet(
                    response_locale(locale),
                    facet_activities_get_root.clone(),
                    path,
                )
            })
            .post(
                move |locale: Option<Extension<ResponseLocale>>, path, body| {
                    activities::add(
                        response_locale(locale),
                        facet_activities_add_root.clone(),
                        path,
                        body,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/facet/{facet_name}/activities/{activity_id}",
            put(
                move |locale: Option<Extension<ResponseLocale>>, path, body| {
                    activities::update(
                        response_locale(locale),
                        facet_activities_update_root.clone(),
                        path,
                        body,
                    )
                },
            )
            .delete(
                move |locale: Option<Extension<ResponseLocale>>, path, body| {
                    activities::remove(
                        response_locale(locale),
                        facet_activities_delete_root.clone(),
                        path,
                        body,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/logs",
            get(move |locale: Option<Extension<ResponseLocale>>, query| {
                logs::journal(response_locale(locale), logs_root.clone(), query)
            }),
        )
        .route(
            "/app/settings/api/facet/{facet_name}/logs",
            get(
                move |locale: Option<Extension<ResponseLocale>>, path, query| {
                    logs::facet(
                        response_locale(locale),
                        facet_logs_root.clone(),
                        path,
                        query,
                    )
                },
            ),
        )
        .route(
            "/app/settings/api/storage/removals",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                storage::removals(response_locale(locale), removals_root.clone())
            }),
        )
        .route(
            "/app/settings/api/trash",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                trash::list(response_locale(locale), trash_list_root.clone())
            }),
        )
        .route(
            "/app/settings/api/trash/recover",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                trash::recover(response_locale(locale), trash_recover_root.clone(), body)
            }),
        )
        .route(
            "/app/settings/api/trash/erase",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                trash::erase(response_locale(locale), trash_erase_root.clone(), body)
            })
            .layer(axum::extract::DefaultBodyLimit::max(trash::SELECTION_LIMIT)),
        )
        .route(
            "/app/settings/api/trash/originals",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                trash::originals(response_locale(locale), trash_originals_root.clone(), body)
            })
            .layer(axum::extract::DefaultBodyLimit::max(trash::SELECTION_LIMIT)),
        )
        .route(
            "/app/settings/api/trash/empty",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                trash::empty(response_locale(locale), trash_empty_root.clone(), body)
            })
            .layer(axum::extract::DefaultBodyLimit::max(trash::SELECTION_LIMIT)),
        )
        .route(
            "/app/settings/api/trash/backups",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                trash::backups(response_locale(locale), trash_backups_root.clone())
            }),
        )
        .route(
            "/app/settings/api/storage/maintenance-time",
            axum::routing::put(move |locale: Option<Extension<ResponseLocale>>, body| {
                storage::set_maintenance_time(
                    response_locale(locale),
                    maintenance_time_root.clone(),
                    body,
                )
            }),
        )
        .route(
            "/app/settings/api/storage/config",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                storage::get_config(response_locale(locale), storage_config_root.clone())
            }),
        )
        .route(
            "/app/settings/api/storage",
            get(move |locale: Option<Extension<ResponseLocale>>| {
                storage::get(response_locale(locale), storage_root.clone())
            })
            .put(move |locale: Option<Extension<ResponseLocale>>, body| {
                retention::update(
                    response_locale(locale),
                    storage_put_root.clone(),
                    config_lock_options,
                    body,
                )
            })
            .layer(solstone_core_convey_http::coalesce::layer()),
        )
        .route(
            "/app/settings/api/storage/list",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                retention::purge(response_locale(locale), purge_root.clone(), body)
            }),
        )
        .route(
            "/app/settings/api/storage/prune-logs",
            post(move |locale: Option<Extension<ResponseLocale>>, body| {
                retention::prune_logs(response_locale(locale), prune_logs_root.clone(), body)
            }),
        )
        .route(
            "/app/settings/api/sync",
            get(
                move |delegate: Option<axum::Extension<SourceSyncDelegate>>| {
                    sync::get_routed(sync_get_root.clone(), delegate)
                },
            )
            .put(
                move |locale: Option<Extension<ResponseLocale>>,
                      delegate: Option<axum::Extension<SourceSyncDelegate>>,
                      body| {
                    sync::update_routed(
                        response_locale(locale),
                        sync_put_root.clone(),
                        delegate,
                        body,
                    )
                },
            ),
        )
        .route("/app/settings/api/icons", get(icons::search))
        .route("/app/settings/api/emojis", get(icons::search_emojis))
        .merge(email::routes_with_service(email_service))
}

#[cfg(test)]
mod corpus;
#[cfg(test)]
mod mutations;
#[cfg(test)]
mod retention_tests;
#[cfg(test)]
mod router_contracts;
#[cfg(test)]
mod settings_corpus_divergence;
#[cfg(test)]
mod speech_packs_tests;
#[cfg(test)]
mod test_support;
