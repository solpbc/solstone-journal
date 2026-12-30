// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Top-level dispatch for source bodies that depend on the import contract.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[path = "bulk_product.rs"]
pub(crate) mod bulk_product;

use crate::cli_argv::RegistryDispatch;
use crate::import_publication::{
    ImportFinish, ImportTerminalInput, ImportTerminalSeams, finish_import_attempt,
    finish_import_attempt_indexing, finish_import_attempt_with,
};
use serde_json::Map;
use solstone_core_import::cli_render::CliRun;
use solstone_core_import::projection::AudioGap;
use solstone_core_import::publish::NativePublicationOperations;
use solstone_core_import::{
    AttemptFacts, AttemptState, BoundImport, ImportError, ImportResult, RegistrySource, cli_render,
};
use solstone_core_import_sources::archive::{
    ArchiveMergeOptions, ArchiveMergeResult, FullReindexRequester, ReindexStatus, RetryDisposition,
    merge_journal_archive, validate_archive_preflight,
};
use solstone_core_import_sources::note_transcript::PlannedFile;
use solstone_core_import_sources::{
    ImportSourcesError, MergeMutationState, apple_journal, apple_notes, day_one, document,
    evernote, image, save, strava,
};
use solstone_core_journal_io::{DEFAULT_LOCK_TIMEOUT, LockError, LockOptions, hold_lock};

/// Asks the indexer to scan the journal. Desktop and embedded callers pass the
/// same implementation; it does not start a process.
pub struct IndexScan {
    pub journal: PathBuf,
}

impl FullReindexRequester for IndexScan {
    fn request_full_reindex(&self) -> Result<bool, String> {
        solstone_core_indexer_store::todo::enqueue_token(
            &self.journal,
            solstone_core_indexer_store::todo::Token::ScanFull,
        )
        .map(|()| true)
        .map_err(|error| error.to_string())
    }
}

pub(crate) struct SourceSeams<'a> {
    pub pdf: &'a dyn document::PdfWorker,
    pub model: &'a dyn document::DocumentModelClient,
    pub image: &'a dyn image::WireClient,
    pub reindex: &'a dyn FullReindexRequester,
}

#[cfg(test)]
const PDF_WORKER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(90);

#[cfg(test)]
pub fn run(dispatch: RegistryDispatch, journal: &Path) -> CliRun {
    run_bound(dispatch, journal).0
}

/// Run a social export import. `encrypted` offers the chats in a separate
/// download of encrypted Messenger chats.
fn run_social(
    dispatch: RegistryDispatch,
    journal: &Path,
    seams: &SourceSeams<'_>,
    encrypted: bool,
) -> (CliRun, Option<String>) {
    bulk_product::dispatch_products(dispatch, journal, seams, |dispatch, journal| {
        let zone = solstone_core_journal_config::owner_zone(journal);
        let today = jiff::Timestamp::now()
            .to_zoned_datetime(zone.clone())
            .date();
        let (media, chosen) = (&dispatch.media, &dispatch.bulk_selection);
        let id = &dispatch.timestamp;
        let plans = if dispatch.source == RegistrySource::Instagram {
            solstone_core_import_sources::facebook::instagram::plan(
                media, journal, chosen, &zone, today, id,
            )
        } else if dispatch.source == RegistrySource::Whatsapp {
            solstone_core_import_sources::whatsapp::plan(media, journal, chosen, &zone, today, id)
        } else if dispatch.source == RegistrySource::Facebook {
            solstone_core_import_sources::facebook::plan(
                media, journal, chosen, &zone, today, id, encrypted,
            )
        } else if dispatch.source == RegistrySource::Telegram {
            solstone_core_import_sources::telegram::plan(media, journal, chosen, &zone, today, id)
        } else {
            solstone_core_import_sources::linkedin::plan(media, journal, chosen, &zone, today, id)
        }
        .map_err(|error| error.to_string())?;
        Ok((
            plans,
            |_: &solstone_core_import_sources::takeout::plan::PlannedAsset| {
                Err(std::io::Error::from(std::io::ErrorKind::NotFound))
            },
        ))
    })
}

/// Run one registry import and return the directory id when one was claimed.
///
/// Dry-run and preview return `None` and do not allocate. The id is the
/// selected directory, which can differ from the source timestamp.
pub(crate) fn run_with_seams(
    dispatch: RegistryDispatch,
    journal: &Path,
    seams: &SourceSeams<'_>,
) -> (CliRun, Option<String>) {
    if !solstone_core_import::work_continues() {
        return (
            failure(format!(
                "{}\n",
                solstone_core_cli_copy::text("journal.cli.importer.error.stopped")
            )),
            None,
        );
    }
    if dispatch.source == RegistrySource::GoogleTakeout {
        return bulk_product::dispatch_products(dispatch, journal, seams, bulk_product::takeout);
    }
    if matches!(
        dispatch.source,
        RegistrySource::Facebook
            | RegistrySource::Linkedin
            | RegistrySource::Instagram
            | RegistrySource::Telegram
            | RegistrySource::Whatsapp
    ) {
        return run_social(
            dispatch,
            journal,
            seams,
            !solstone_core_import::held::ENCRYPTED_MESSENGER,
        );
    }
    if dispatch.source == RegistrySource::Mem {
        return bulk_product::dispatch_products(dispatch, journal, seams, |dispatch, journal| {
            let zone = solstone_core_journal_config::owner_zone(journal);
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(zone.clone())
                .date();
            solstone_core_import_sources::mem::plan(&dispatch.media, journal, &zone, today)
                .map_err(|error| error.to_string())
        });
    }
    if dispatch.source == RegistrySource::OldBlogs {
        return bulk_product::dispatch_products(dispatch, journal, seams, |dispatch, journal| {
            let zone = solstone_core_journal_config::owner_zone(journal);
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(zone.clone())
                .date();
            solstone_core_import_sources::old_blogs::plan_standalone(
                &dispatch.media,
                journal,
                &dispatch.bulk_selection,
                &zone,
                today,
            )
            .map_err(|error| error.to_string())
        });
    }
    if dispatch.dry_run {
        if dispatch.source == RegistrySource::DayOne {
            let zone = solstone_core_journal_config::owner_zone(journal);
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(zone.clone())
                .date();
            let cli = match day_one::plan(
                journal,
                &dispatch.media,
                &zone,
                today,
                &dispatch.bulk_selection,
            ) {
                Ok(plan) if dispatch.json => success(format!("{}\n", plan.projection)),
                Ok(plan) => success(format!("{}\n", plan.review_text())),
                Err(err) => source_failed("day_one", &err),
            };
            return (cli, None);
        }
        if dispatch.source == RegistrySource::Daylio {
            let journal_zone = solstone_core_journal_config::owner_zone(journal);
            let journal_zone_name = journal_zone.iana_name().unwrap_or("UTC");
            let file = match std::fs::File::open(&dispatch.media) {
                Ok(f) => f,
                Err(e) => return (source_failed("daylio", &e.to_string()), None),
            };
            let diary = match solstone_core_import_sources::daylio::read_diary(file) {
                Ok(d) => d,
                Err(e) => return (source_failed("daylio", &e.to_string()), None),
            };
            let ledger = match crate::daylio_entries::load_daylio_ledger(journal) {
                Ok(l) => l,
                Err(e) => return (source_failed("daylio", &e), None),
            };
            let locale = solstone_core_cli_copy::cli_locale();
            let parsed_selection = match crate::daylio_entries::parse_daylio_selection(
                &dispatch.bulk_selection,
                &diary,
                &ledger,
                locale,
            ) {
                Ok(s) => s,
                Err(e) => {
                    if dispatch.json
                        && solstone_core_import::snapshot::staged_id(journal, &dispatch.media)
                            .is_some()
                        && let Some(held) = crate::daylio_entries::held_time_selection(
                            &dispatch.bulk_selection,
                            &diary,
                            &ledger,
                            locale,
                            journal_zone_name,
                        )
                    {
                        return (success(format!("{held}\n")), None);
                    }
                    return (source_failed("daylio", &e), None);
                }
            };
            let source_zone = if !parsed_selection.source_zone_str.is_empty() {
                match solstone_core_import_sources::import_zone(&parsed_selection.source_zone_str) {
                    Ok(z) => z,
                    Err(_) => {
                        let err = solstone_core_window_catalog::render(
                            locale,
                            "journal.window.import.daylio.zone.unknown",
                            &[(
                                "zone",
                                solstone_core_window_catalog::Value::String(
                                    &parsed_selection.source_zone_str,
                                ),
                            )],
                        );
                        return (source_failed("daylio", &err), None);
                    }
                }
            } else {
                journal_zone.clone()
            };
            let source_zone_name = source_zone.iana_name().unwrap_or("UTC");

            let plan_request = solstone_core_import_sources::daylio::PlanRequest {
                source_zone: &source_zone,
                source_zone_name,
                journal_zone: &journal_zone,
                journal_zone_name,
                date_range: parsed_selection.date_range,
                records: None,
                omit: parsed_selection.omit.clone(),
                fold_choices: parsed_selection.fold_choices,
                choices: parsed_selection.choices,
                ledger: &ledger,
            };

            let plan = match solstone_core_import_sources::daylio::plan(&diary, &plan_request) {
                Ok(p) => p,
                Err(e) => return (source_failed("daylio", &e.to_string()), None),
            };

            let snapshots =
                match crate::daylio_entries::snapshot_window_hashes(journal, &plan.files) {
                    Ok(s) => s,
                    Err(e) => return (source_failed("daylio", &e.to_string()), None),
                };
            let settings = match solstone_core_import::size::thinking_settings(journal) {
                Ok(s) => s,
                Err(e) => return (source_failed("daylio", &e), None),
            };
            let plan_digest = crate::daylio_entries::compute_daylio_plan_digest(
                &plan,
                &settings.digest,
                &dispatch.bulk_selection,
                &snapshots,
            );

            let keep_original = solstone_core_import::snapshot::staged_id(journal, &dispatch.media)
                .as_deref()
                .or_else(|| {
                    if solstone_core_import::validate_timestamp(&dispatch.timestamp).is_ok() {
                        Some(dispatch.timestamp.as_str())
                    } else {
                        None
                    }
                })
                .and_then(|id| solstone_core_import::read_import_metadata(journal, id).ok())
                .and_then(|m| {
                    m.get("bulk_keep_original")
                        .and_then(serde_json::Value::as_bool)
                })
                .unwrap_or(false);

            let mut projection = crate::daylio_entries::project_daylio_size(
                &diary,
                &plan,
                &plan_request,
                &dispatch.bulk_selection,
                keep_original,
                &plan_digest,
                locale,
            );
            projection["window_snapshots"] = serde_json::to_value(&snapshots).unwrap_or_default();

            let cli = if dispatch.json {
                success(format!("{}\n", projection))
            } else {
                let lines = projection["review_lines"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str())
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                success(format!("{}\n", lines))
            };
            return (cli, None);
        }
        if dispatch.source == RegistrySource::Evernote {
            return (
                match evernote_preview(&dispatch) {
                    Ok(body) => success(body),
                    Err(error) => failure(format!(
                        "{}\n",
                        solstone_core_cli_copy::display(
                            "journal.cli.importer.registry.preview.failed",
                            [("error", &error)],
                        )
                    )),
                },
                None,
            );
        }
        return (
            match preview_size(&dispatch, journal, seams) {
                Ok(size) => success(size.render(dispatch.json)),
                Err(error) => failure(format!(
                    "{}\n",
                    solstone_core_cli_copy::display(
                        "journal.cli.importer.registry.preview.failed",
                        [("error", &error)],
                    )
                )),
            },
            None,
        );
    }
    let mut selected = None;
    let cli = match dispatch.source {
        RegistrySource::Ics
        | RegistrySource::Claude
        | RegistrySource::Chatgpt
        | RegistrySource::Gemini => run_save(dispatch, journal, &mut selected),
        RegistrySource::Document => run_document(dispatch, journal, &mut selected, seams),
        RegistrySource::Image => run_image(dispatch, journal, &mut selected, seams),
        RegistrySource::JournalArchive => run_archive(dispatch, journal, &mut selected, seams),
        RegistrySource::Strava => run_strava(dispatch, journal, &mut selected),
        RegistrySource::Evernote => run_evernote(dispatch, journal, &mut selected, seams),
        RegistrySource::AppleNotes => run_apple_notes(dispatch, journal, &mut selected, seams),
        RegistrySource::AppleJournal | RegistrySource::DayOne => {
            run_entry_journal(dispatch, journal, &mut selected, seams)
        }
        RegistrySource::GoogleTakeout => unreachable!("handled by reviewed dispatch"),
        RegistrySource::OldBlogs => unreachable!("handled by reviewed blog dispatch"),
        RegistrySource::Mem => unreachable!("handled by reviewed Mem dispatch"),
        RegistrySource::Facebook
        | RegistrySource::Linkedin
        | RegistrySource::Instagram
        | RegistrySource::Telegram
        | RegistrySource::Whatsapp => {
            unreachable!("handled by reviewed social dispatch")
        }
        RegistrySource::Daylio => run_daylio(dispatch, journal, &mut selected, seams),
        RegistrySource::AppleHealth | RegistrySource::Oura => {
            unreachable!("resolver preempts body")
        }
    };
    (cli, selected)
}

fn preview_size(
    dispatch: &RegistryDispatch,
    journal: &Path,
    seams: &SourceSeams<'_>,
) -> Result<solstone_core_import::size::ImportSize, String> {
    let zone = solstone_core_journal_config::owner_zone(journal);
    if let Some(rendered) = save::render(
        dispatch.source,
        &dispatch.media,
        &dispatch.timestamp,
        &zone,
        None,
    ) {
        let rendered = rendered?;
        if !dispatch.force && already_saved(journal, &dispatch.media) {
            return Ok(solstone_core_import::size::ImportSize {
                skipped: rendered.files.len(),
                ..Default::default()
            });
        }
        return save::preview_size(journal, &rendered);
    }
    match dispatch.source {
        RegistrySource::Image => image::preview_size(
            &dispatch.media,
            journal,
            &zone,
            dispatch.owner_timestamp.as_deref(),
            dispatch.fallback_timestamp.as_deref(),
        )
        .map_err(|error| error.to_string()),
        RegistrySource::JournalArchive => {
            solstone_core_import_sources::archive::preview_size(&dispatch.media, journal)
                .map_err(|error| error.to_string())
        }
        RegistrySource::Document => {
            if document::has_pdf(&dispatch.media) {
                seams.pdf.prepare()?;
            }
            document::preview_size(
                document::DocumentPreviewRequest {
                    source: &dispatch.media,
                    password: None,
                    now: SystemTime::now(),
                    zone,
                    owner_timestamp: dispatch.owner_timestamp.as_deref(),
                    fallback_timestamp: dispatch.fallback_timestamp.as_deref(),
                },
                journal,
                dispatch.force,
                seams.pdf,
            )
        }
        RegistrySource::Strava => {
            let zone = strava::read_zone_record(journal).map_err(|error| error.to_string())?;
            let workouts = strava::read_workouts(&dispatch.media, strava::DEFAULT_LIST_CAP)
                .map_err(|error| error.to_string())?;
            let placement = strava::place(journal, &workouts.workouts, zone, None)
                .map_err(|error| error.to_string())?;
            let mut recordings: std::collections::BTreeSet<_> = placement
                .publish
                .into_iter()
                .map(|tile| solstone_core_import::size::Recording {
                    day: tile.day,
                    stream: "import.strava".to_owned(),
                    segment: tile.segment,
                })
                .collect();
            for tile in &placement.tiles {
                if let strava::TileAction::Updated { day, segment, .. } = tile {
                    recordings.insert(solstone_core_import::size::Recording {
                        day: day.clone(),
                        stream: "import.strava".to_owned(),
                        segment: segment.clone(),
                    });
                }
            }
            let listed_moves = match &dispatch.facet {
                crate::cli_argv::ImportFacet::Facet(facet) => crate::strava_convert::listed_moves(
                    journal,
                    &workouts
                        .workouts
                        .iter()
                        .map(|workout| workout.activity_id.to_string())
                        .collect(),
                    facet,
                ),
                _ => None,
            };
            Ok(solstone_core_import::size::ImportSize {
                recordings,
                skipped: placement.counts.stayed_deleted_tiles
                    + placement.counts.no_free_key_tiles
                    + placement.counts.duplicate_identity_tiles,
                listed_moves,
                ..Default::default()
            })
        }
        RegistrySource::AppleNotes => apple_notes::preview_size(&dispatch.media, journal, &zone),
        RegistrySource::AppleJournal => {
            apple_journal::preview_size(&dispatch.media, journal, &zone)
        }
        _ => Err("this source has no manual import preview".to_owned()),
    }
}

fn bind_dispatch(journal: &Path, dispatch: &RegistryDispatch) -> Result<BoundImport, String> {
    let requested = solstone_core_import::validate_timestamp(&dispatch.timestamp)
        .map_err(|error| error.to_string())?;
    if solstone_core_import::size::is_bulk_review_source(Some(dispatch.source.name())) {
        let imports = journal.join("imports");
        if let Some(ref id) = solstone_core_import::snapshot::staged_id(journal, &dispatch.media) {
            let id = id.as_str();
            let import_id =
                solstone_core_import::validate_timestamp(id).map_err(|e| e.to_string())?;
            let meta = solstone_core_import::read_import_metadata(journal, id)
                .map_err(|e| e.to_string())?;
            let preview = meta
                .get("preview")
                .ok_or("review the staged export again")?;
            let relative = preview["relative"]
                .as_str()
                .ok_or("missing reviewed file")?;
            if !solstone_core_import::snapshot::matches_reviewed_path(
                &imports.join(id),
                relative,
                &dispatch.media,
            )? || !preview["token"].is_string()
                || meta.get("source_hint").and_then(serde_json::Value::as_str)
                    != Some(dispatch.source.name())
            {
                return Err("review the staged export again".into());
            }
            solstone_core_import::snapshot::verify(
                &dispatch.media,
                preview["digest"]
                    .as_str()
                    .ok_or("missing reviewed file digest")?,
            )?;
            let source_timestamp = solstone_core_import::validate_timestamp(
                meta.get("source_timestamp")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(requested.as_str()),
            )
            .map_err(|e| e.to_string())?;
            return Ok(BoundImport {
                import_id,
                source_timestamp,
            });
        }
        return solstone_core_import::bind_import_record_where(
            journal,
            &requested,
            Some(dispatch.media.as_path()),
            &|_| false,
        )
        .map_err(|e| e.to_string());
    }
    // An archive timestamp is the attempt id. A second run of that id, including
    // one whose zip bytes differ, is a new generation of the stored record.
    if dispatch.source == RegistrySource::JournalArchive
        && solstone_core_import::read_provenance(journal, requested.as_str())
            .map_err(|error| error.to_string())?
            .is_some()
    {
        return Ok(BoundImport {
            import_id: requested.clone(),
            source_timestamp: requested,
        });
    }
    solstone_core_import::bind_import_record(journal, &requested, Some(dispatch.media.as_path()))
        .map_err(|error| error.to_string())
}

fn claim_dispatch_id(
    journal: &Path,
    dispatch: &mut RegistryDispatch,
    selected: &mut Option<String>,
) -> Result<BoundImport, String> {
    let bound = bind_dispatch(journal, dispatch)?;
    dispatch.timestamp = bound.import_id.as_str().to_owned();
    *selected = Some(bound.import_id.as_str().to_owned());
    Ok(bound)
}

/// Record in awareness that `import_id` finished during this invocation, so Home
/// can offer the finished import and the pulse knows the owner has imported.
///
/// `since_ms` is when the invocation began: an import that finished earlier (a
/// refused re-run, an idempotent no-op) is not recorded again. Best-effort: a
/// failure here is logged and leaves the import successful.
pub fn record_finished_import(journal: &Path, import_id: &str, since_ms: u64) {
    let now =
        jiff::Timestamp::now().to_zoned_datetime(solstone_core_journal_config::owner_zone(journal));
    if let Err(error) = record_finished_import_at(journal, import_id, since_ms, &now) {
        log::warn!("import {import_id} finished but was not recorded in awareness: {error}");
    }
}

fn record_finished_import_at(
    journal: &Path,
    import_id: &str,
    since_ms: u64,
    now: &jiff::ZonedDateTime,
) -> Result<(), String> {
    let projection = solstone_core_import::project_import_result(journal, import_id);
    let finished_now = projection
        .attempt
        .as_ref()
        .and_then(|attempt| attempt.finished_at_ms)
        .is_some_and(|finished| finished >= since_ms);
    if projection.status != solstone_core_import::ProjectionStatus::Success || !finished_now {
        return Ok(());
    }
    let entries = projection
        .entries_written
        .and_then(|count| i64::try_from(count).ok())
        .unwrap_or(0);
    solstone_core_facets::record_import(
        journal,
        &projection.source_type,
        Some(&projection.source_display),
        entries,
        &now.datetime().strftime("%Y%m%dT%H:%M:%S").to_string(),
        &solstone_core_time::day_key(now.date()),
        now.timestamp().as_millisecond(),
    )
    .map(drop)
    .map_err(|error| error.to_string())
}

/// Whether these exact bytes already landed entries through an import still in the
/// journal. An import in the trash or erased has left `imports/`, so its file
/// imports again and comes back.
fn already_saved(journal: &Path, media: &Path) -> bool {
    solstone_core_import::hash_source(media)
        .ok()
        .and_then(|hash| solstone_core_import::find_manifest_by_hash(journal, &hash).ok())
        .and_then(|scan| scan.found)
        // A fixed-key import with part of it deleted takes the same file again:
        // it brings back what was deleted, with no copies.
        .filter(|found| {
            !solstone_core_import::import_trash::reimport_brings_back(journal, &found.path)
        })
        .and_then(|found| {
            found
                .manifest
                .get("entry_count")
                .and_then(serde_json::Value::as_u64)
        })
        .is_some_and(|entries| entries > 0)
}

/// Save a source that renders into text segments: conversation exports, calendars, notes.
///
/// Admit, render, write, then publish and record under the import lock. Segment keys come
/// from the source's own timestamps, so importing the same file again would rewrite the same
/// segments and re-run every day they touch. Unless forced, a file an import still in the
/// journal already brought in is skipped, as the web import refuses it.
fn run_save(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
) -> CliRun {
    let source = dispatch.source;
    let name = source.name();
    if !dispatch.force && already_saved(journal, &dispatch.media) {
        return success(cli_render::resolution_skipped(
            solstone_core_import::SkipReason::AlreadyImported,
            dispatch.json,
        ));
    }
    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(name, &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, source) {
        return refused;
    }
    let import_id = dispatch.timestamp.as_str();
    if let Err(error) = solstone_core_import::originals::capture_choice(journal, import_id, name) {
        log::warn!("import originals setting {name}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text(
                "journal.cli.importer.registry.originals.choice.unreadable"
            )
        ));
    }
    let generation =
        match solstone_core_import::admit_running_attempt(journal, import_id, now_ms(), Some(name))
        {
            Ok(facts) => facts.generation,
            Err(error) => return source_failed(name, &error),
        };
    let finish = |input| finish_import_attempt(journal, import_id, generation, name, input);
    let source_hash = match solstone_core_import::hash_source(&dispatch.media) {
        Ok(hash) => hash,
        Err(error) => {
            let _ = finish(ImportTerminalInput::Failed(&[]));
            return source_failed(name, &error);
        }
    };
    let folder_files = if source == RegistrySource::Gemini && dispatch.media.is_dir() {
        match solstone_core_import::originals::admitted_export_files(
            journal,
            import_id,
            &dispatch.media,
        ) {
            Ok(files) => files,
            Err(error) => {
                let _ = finish(ImportTerminalInput::Failed(&[]));
                log::warn!("Gemini export folder {import_id}: {error}");
                return failure(format!(
                    "{}\n",
                    solstone_core_cli_copy::text(
                        "journal.cli.importer.registry.gemini.folder.unreadable"
                    )
                ));
            }
        }
    } else {
        Vec::new()
    };

    let zone = solstone_core_journal_config::owner_zone(journal);
    let stamp = import_stamp(journal, import_id);
    let rendered = match save::render(source, &dispatch.media, import_id, &zone, Some(&stamp))
        .expect("run_save is only dispatched for sources save renders")
    {
        Ok(rendered) if rendered.files.is_empty() => {
            let _ = finish(ImportTerminalInput::Failed(&[]));
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.found.nothing",
                    [("source", &name)],
                )
            ));
        }
        Ok(rendered) => rendered,
        Err(detail) => {
            let _ = finish(ImportTerminalInput::Failed(&[]));
            return source_failed(name, &detail);
        }
    };
    if let Err(error) = solstone_core_import::originals::preserve_unstaged_choice(
        journal,
        import_id,
        &dispatch.media,
        source_hash.as_str(),
    ) {
        let _ = finish(ImportTerminalInput::Failed(&[]));
        log::warn!("import original copy {import_id}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.keep.failed")
        ));
    }
    let written = save::write_rendered(journal, Some(import_id), &rendered);
    let manifest = match written.error {
        Some(error) => Err(error.to_string()),
        None => write_save_manifest(
            journal,
            import_id,
            &rendered,
            written.entries,
            &written.created,
            &source_hash,
        ),
    };
    if let Err(detail) = manifest {
        let _ = finish(ImportTerminalInput::Failed(&written.created));
        return source_failed(name, &detail);
    }
    let finished = finish_import_attempt_indexing(
        journal,
        import_id,
        generation,
        name,
        ImportTerminalInput::Success(&written.created),
        &written.calendar_files,
    );
    match finished {
        Ok(ImportFinish::Applied) => {}
        Ok(ImportFinish::Stale) => {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.attempt.superseded",
                    [
                        ("source", &name),
                        ("import_id", &import_id),
                        ("generation", &generation),
                    ],
                )
            ));
        }
        Err(error) => return source_failed(name, &error),
    }
    // The terminal record is the authority on whether publication held, not the write.
    let projection = solstone_core_import::project_import_result(journal, import_id);
    if projection.status != solstone_core_import::ProjectionStatus::Success {
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::display(
                "journal.cli.importer.registry.unconfirmed",
                [("source", &name)],
            )
        ));
    }
    if let Err(error) = solstone_core_import::originals::discard_finished_upload(
        journal,
        import_id,
        &dispatch.media,
        generation,
        false,
    ) {
        log::warn!("import original cleanup {name}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.cleanup.failed")
        ));
    }
    if !folder_files.is_empty()
        && let Err(error) = solstone_core_import::originals::discard_folder_members(
            journal,
            import_id,
            generation,
            &folder_files,
            false,
        )
    {
        log::warn!("import original cleanup {name}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.cleanup.failed")
        ));
    }
    success(cli_render::source_import_complete(
        source,
        &ImportResult {
            entries_written: written.entries,
            entities_seeded: 0,
            files_created: written
                .created
                .iter()
                .map(|file| file.path.to_string_lossy().into_owned())
                .collect(),
            errors: Vec::new(),
            summary: written.summary,
            hard_failures: Vec::new(),
            segments: None,
            date_range: projection.date_range,
            merge_summary: None,
            principal_collision: None,
            merge_log_path: None,
            merge_staging_path: None,
            raw_retention: None,
        },
    ))
}

/// The import a save writes calendar notes for, and when it happened: the
/// upload time its own record keeps, or the time its first save recorded
/// there, so every save of one import stamps the same time.
fn import_stamp(
    journal: &Path,
    import_id: &str,
) -> solstone_core_import_sources::ics_notes::ImportStamp {
    let imported_at = solstone_core_import::import_time_ms(journal, import_id, now_ms())
        .ok()
        .and_then(|ms| i64::try_from(ms).ok())
        .and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok());
    solstone_core_import_sources::ics_notes::ImportStamp {
        id: import_id.to_owned(),
        imported_at: imported_at.unwrap_or_else(jiff::Timestamp::now),
    }
}

fn write_save_manifest(
    journal: &Path,
    import_id: &str,
    rendered: &save::RenderedImport,
    entry_count: u64,
    created: &[solstone_core_import::text::TextCreated],
    source_hash: &solstone_core_import::SourceHash,
) -> Result<(), String> {
    let mut days_affected = created
        .iter()
        .map(|file| file.day.clone())
        .collect::<Vec<_>>();
    days_affected.sort();
    days_affected.dedup();
    let files_created = created
        .iter()
        .map(|file| file.path.display().to_string())
        .collect::<Vec<_>>();
    solstone_core_import::write_manifest(&solstone_core_import::ManifestWriteRequest {
        journal_root: journal,
        import_id,
        source_type: rendered.source.name(),
        source_hash,
        entry_count,
        days_affected: &days_affected,
        files_created: &files_created,
        imported_via: "native",
        link_id: None,
        observer_handle: None,
        raw_retention: None,
        span: None,
    })
    .map(|_| ())
    .map_err(|error| error.to_string())
}

fn evernote_preview(dispatch: &RegistryDispatch) -> Result<String, String> {
    let preview = evernote::preview_path(&dispatch.media)?;
    let mut value = serde_json::json!({
        "schema": "solstone.import.evernote.preview.v1",
        "notebook": preview.notebook,
        "lines": preview.lines,
        "ready": preview.ready,
    });
    if let Some(refusal) = preview.refusal {
        value["page_refusal"] = serde_json::json!(refusal);
    }
    Ok(format!("{value}\n"))
}

fn evernote_notebook(journal: &Path, dispatch: &RegistryDispatch) -> String {
    let meta = std::fs::read(
        journal
            .join("imports")
            .join(&dispatch.timestamp)
            .join("import.json"),
    )
    .ok()
    .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    if let Some(name) = meta
        .as_ref()
        .and_then(|value| value.get("notebook"))
        .and_then(|value| value.as_str())
    {
        let name = name.trim();
        if !name.is_empty() {
            return name.to_owned();
        }
    }
    let filename = meta
        .as_ref()
        .and_then(|value| value.get("original_filename"))
        .and_then(|value| value.as_str())
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            dispatch
                .media
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    evernote::proposed_notebook(&filename)
}

fn run_apple_notes(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    seams: &SourceSeams<'_>,
) -> CliRun {
    let source = dispatch.source;
    let name = source.name();
    if !dispatch.force && already_saved(journal, &dispatch.media) {
        return success(cli_render::resolution_skipped(
            solstone_core_import::SkipReason::AlreadyImported,
            dispatch.json,
        ));
    }
    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(name, &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, source) {
        return refused;
    }
    let import_id = dispatch.timestamp.clone();
    let generation = match solstone_core_import::admit_running_attempt(
        journal,
        &import_id,
        now_ms(),
        Some(name),
    ) {
        Ok(facts) => facts.generation,
        Err(error) => return source_failed(name, &error),
    };
    let fail = |detail: String| {
        let _ = finish_import_attempt(
            journal,
            &import_id,
            generation,
            name,
            ImportTerminalInput::Failed(&[]),
        );
        failure(detail)
    };
    let source_hash = match solstone_core_import::hash_source(&dispatch.media) {
        Ok(hash) => hash,
        Err(error) => return fail(source_failed_text(name, &error)),
    };
    let zone = solstone_core_journal_config::owner_zone(journal);
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(zone.clone())
        .date();
    let planned = match apple_notes::plan(journal, &dispatch.media, &zone, today) {
        Ok(plan) => plan,
        Err(error) => return fail(source_failed_text(name, &error)),
    };
    if let Some(refusal) = planned.refusal {
        return fail(format!("{refusal}\n"));
    }

    if let Err(error) = solstone_core_import::originals::capture_choice(journal, &import_id, name) {
        log::warn!("import originals setting {name}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text(
                "journal.cli.importer.registry.originals.choice.unreadable"
            )
        ));
    }

    let container_policy = solstone_core_import::originals::captured_choice(journal, &import_id);
    let mut held = Vec::new();
    let (attachment_segments, attachment_files) = match install_apple_notes_images(
        journal,
        &import_id,
        &zone,
        seams,
        &planned,
        &mut held,
        container_policy.is_some(),
    ) {
        Ok(installed) => installed,
        Err(error) => return fail(source_failed_text(name, &error)),
    };

    let rendered = notes_rendered(
        source,
        "Note",
        planned.skipped,
        &planned.files,
        planned.entries,
        &planned.summary,
    );
    let written = save::write_rendered(journal, Some(&import_id), &rendered);
    if let Some(error) = written.error {
        return fail(source_failed_text(name, &error));
    }

    if let Err(error) = solstone_core_import::originals::preserve_unstaged_choice(
        journal,
        &import_id,
        &dispatch.media,
        source_hash.as_str(),
    ) {
        log::warn!("import original copy {import_id}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.keep.failed")
        ));
    }
    let note_segments = written.created.clone();
    let extra_segments = attachment_segments.clone();
    let extra_files = attachment_files.clone();
    let publish = |input: solstone_core_import::PublicationInput<'_>,
                   ops: &dyn solstone_core_import::PublicationOperations| {
        let mut segments = input.segments.to_vec();
        segments.extend(extra_segments.iter().cloned());
        let mut files = input.files_created.to_vec();
        files.extend(extra_files.iter().cloned());
        solstone_core_import::publish_with_operations(
            solstone_core_import::PublicationInput {
                journal: input.journal,
                import_dir: input.import_dir,
                import_id: input.import_id,
                importer: input.importer,
                revision: input.revision,
                segments: &segments,
                files_created: &files,
                index_only: input.index_only,
                may_write_record: input.may_write_record,
            },
            ops,
        )
    };
    let finished = finish_import_attempt_with(
        journal,
        &import_id,
        generation,
        name,
        ImportTerminalInput::Success(&note_segments),
        ImportTerminalSeams {
            publish_fn: Some(&publish),
            ..ImportTerminalSeams::default()
        },
    );
    match finished {
        Err(error) => return source_failed(name, &error),
        Ok(ImportFinish::Stale) => {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.attempt.superseded",
                    [
                        ("source", &name),
                        ("import_id", &import_id),
                        ("generation", &generation),
                    ],
                )
            ));
        }
        Ok(ImportFinish::Applied) => {}
    }
    if let Err(error) =
        solstone_core_segment::record_unbound_source(journal, apple_notes::STREAM, "apple_notes")
    {
        return source_failed(name, &error);
    }
    let mut days = written
        .created
        .iter()
        .map(|file| file.day.clone())
        .chain(
            attachment_segments
                .iter()
                .map(|segment| segment.day.clone()),
        )
        .collect::<Vec<_>>();
    days.sort();
    days.dedup();
    let mut files_created = written
        .created
        .iter()
        .map(|file| file.path.display().to_string())
        .chain(
            attachment_files
                .iter()
                .map(|path| path.display().to_string()),
        )
        .collect::<Vec<_>>();
    files_created.sort();
    if let Err(error) =
        solstone_core_import::write_manifest(&solstone_core_import::ManifestWriteRequest {
            journal_root: journal,
            import_id: &import_id,
            source_type: "apple_notes",
            source_hash: &source_hash,
            entry_count: written.entries,
            days_affected: &days,
            files_created: &files_created,
            imported_via: "native",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
    {
        return source_failed(name, &error);
    }
    let finish_path = journal.join("imports").join(&import_id).join("finish.txt");
    let finish_display_path = journal
        .join("imports")
        .join(&import_id)
        .join(evernote::copy::FINISH_DISPLAY_FILE);
    let _ = std::fs::remove_file(&finish_display_path);
    if let Err(error) = solstone_core_journal_io::atomic_replace(
        &finish_path,
        written.summary.as_bytes(),
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    ) {
        return source_failed(name, &error);
    }
    if let Some(display_bytes) = planned.finish_display.as_deref()
        && let Err(error) = solstone_core_journal_io::atomic_replace(
            &finish_display_path,
            display_bytes,
            solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
        )
    {
        log::warn!(
            "apple_notes finish display receipt {}: {error}",
            finish_display_path.display()
        );
    }
    if let Err(error) = apple_notes::commit(journal, &planned.updates) {
        return source_failed(name, &error);
    }
    if let Err(error) = solstone_core_import::originals::discard_finished_upload(
        journal,
        &import_id,
        &dispatch.media,
        generation,
        true,
    ) {
        log::warn!("import original cleanup {name}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.cleanup.failed")
        ));
    }
    let projection = solstone_core_import::project_import_result(journal, &import_id);
    success(cli_render::source_import_complete(
        source,
        &ImportResult {
            entries_written: written.entries,
            entities_seeded: 0,
            files_created,
            errors: Vec::new(),
            summary: written.summary,
            hard_failures: Vec::new(),
            segments: None,
            date_range: projection.date_range,
            merge_summary: None,
            principal_collision: None,
            merge_log_path: None,
            merge_staging_path: None,
            raw_retention: None,
        },
    ))
}

/// What the save writes for an import of notes, with one row on the Import page for each
/// recording.
fn notes_rendered(
    source: RegistrySource,
    title: &str,
    skipped: usize,
    files: &[PlannedFile],
    entries: u64,
    summary: &str,
) -> save::RenderedImport {
    save::RenderedImport {
        skipped,
        source,
        files: files
            .iter()
            .map(|file| save::SegmentFile {
                day: file.day.clone(),
                segment: file.segment.clone(),
                name: solstone_core_format::obsidian::NOTE_TRANSCRIPT_FILE.to_owned(),
                contents: file.contents.clone(),
                units: file.units,
                calendar: false,
                display_receipt: file.display_receipt.clone(),
            })
            .collect(),
        items: files
            .iter()
            .map(|file| {
                serde_json::json!({
                    "title": title,
                    "date": file.day,
                    "type": "note",
                    "preview": file.contents.chars().take(200).collect::<String>(),
                    "segments": [{"day": file.day, "key": file.segment}],
                    "display": {"title_fallback": "note"},
                })
            })
            .collect(),
        entries,
        summary: summary.to_owned(),
        previous_text: Default::default(),
        calendar_counts: Default::default(),
    }
}

fn install_apple_notes_images(
    journal: &Path,
    import_id: &str,
    zone: &jiff::tz::TimeZone,
    seams: &SourceSeams<'_>,
    plan: &apple_notes::Plan,
    held: &mut Vec<tempfile::TempDir>,
    container_authoritative: bool,
) -> Result<(Vec<solstone_core_import::CreatedSegment>, Vec<PathBuf>), String> {
    let mut segments = Vec::new();
    let mut files = Vec::new();
    for image_file in &plan.images {
        let path = hold_bytes(held, &image_file.file_name, &image_file.bytes)?;
        let prepared = image::prepare_image(
            &path,
            seams.image,
            zone,
            Some(&image_file.owner_timestamp),
            None,
        )
        .map_err(|error| error.to_string())?;
        let start = prepared.timestamp.datetime();
        if container_authoritative
            && matches!(
                prepared.description,
                image::DescriptionOutcome::Unavailable { .. }
            )
        {
            return Err("couldn't describe an image from this Apple Notes import.".to_owned());
        }
        let attachment =
            container_authoritative.then_some((import_id, image_file.file_name.as_str()));
        let installed = image::install_image_at(
            &prepared,
            journal,
            start,
            &NativePublicationOperations,
            attachment,
        )
        .map_err(|error| error.to_string())?;
        files.extend(installed.files_created);
        segments.push(installed.created_segment);
    }
    Ok((segments, files))
}

fn run_entry_journal(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    seams: &SourceSeams<'_>,
) -> CliRun {
    let source = dispatch.source;
    let name = source.name();
    let is_day_one = source == RegistrySource::DayOne;
    if !is_day_one && !dispatch.force && already_saved(journal, &dispatch.media) {
        return success(cli_render::resolution_skipped(
            solstone_core_import::SkipReason::AlreadyImported,
            dispatch.json,
        ));
    }
    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(name, &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, source) {
        return refused;
    }
    let import_id = dispatch.timestamp.clone();
    // Held to the end of the run, so a delete of one of its entries can't meet it halfway.
    // A second import, or one started during a long delete, waits its turn.
    let lock = if is_day_one {
        solstone_core_retention::recording_trash::DAY_ONE_IMPORT_LOCK
    } else {
        solstone_core_retention::recording_trash::APPLE_JOURNAL_IMPORT_LOCK
    };
    let _source_lock = loop {
        match hold_lock(journal.join(lock), LockOptions::default()) {
            Ok(guard) => break guard,
            Err(LockError::Timeout(_)) if solstone_core_import::work_continues() => {}
            Err(e) => return source_failed(name, &e.to_string()),
        }
    };
    let generation = match solstone_core_import::admit_running_attempt(
        journal,
        &import_id,
        now_ms(),
        Some(name),
    ) {
        Ok(facts) => facts.generation,
        Err(error) => return source_failed(name, &error),
    };
    let fail = |detail: String| {
        let _ = finish_import_attempt(
            journal,
            &import_id,
            generation,
            name,
            ImportTerminalInput::Failed(&[]),
        );
        failure(detail)
    };
    let source_hash = match solstone_core_import::hash_source(&dispatch.media) {
        Ok(hash) => hash,
        Err(error) => return fail(source_failed_text(name, &error)),
    };
    let folder_files = if dispatch.media.is_dir() {
        match solstone_core_import::originals::admitted_export_files(
            journal,
            &import_id,
            &dispatch.media,
        ) {
            Ok(files) => files,
            Err(error) => return fail(source_failed_text(name, &error)),
        }
    } else {
        Vec::new()
    };
    let zone = solstone_core_journal_config::owner_zone(journal);
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(zone.clone())
        .date();
    let (mut planned, mut day_one_records, attachments, counts, mut gaps) = if is_day_one {
        let plan = match day_one::plan(
            journal,
            &dispatch.media,
            &zone,
            today,
            &dispatch.bulk_selection,
        ) {
            Ok(p) => p,
            Err(e) => return fail(source_failed_text(name, &e)),
        };
        match solstone_core_import::read_import_metadata(journal, &import_id) {
            Ok(meta)
                if meta
                    .get("confirmation_required")
                    .and_then(serde_json::Value::as_bool)
                    == Some(true)
                    && meta
                        .get("preview")
                        .and_then(|p| p["size"]["plan_digest"].as_str())
                        != plan.projection["plan_digest"].as_str() =>
            {
                return fail(source_failed_text(
                    name,
                    &"the import changed. review the export again.",
                ));
            }
            Err(e) => return fail(source_failed_text(name, &e.to_string())),
            _ => {}
        }
        (
            plan.notes,
            plan.updates,
            plan.attachments,
            Some(plan.counts),
            plan.gaps,
        )
    } else {
        match apple_journal::plan(journal, &dispatch.media, &zone, today) {
            Ok(plan) => (plan, Vec::new(), Vec::new(), None, Vec::new()),
            Err(error) => return fail(source_failed_text(name, &error)),
        }
    };
    if let Some(refusal) = planned.refusal {
        return fail(format!("{refusal}\n"));
    }

    if let Err(error) = solstone_core_import::originals::capture_choice(journal, &import_id, name) {
        log::warn!("import originals setting {name}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text(
                "journal.cli.importer.registry.originals.choice.unreadable"
            )
        ));
    }

    let container_policy = solstone_core_import::originals::captured_choice(journal, &import_id);
    let (mut attachment_segments, mut attachment_files) = match install_journal_images(
        journal,
        &import_id,
        &zone,
        seams,
        &planned.images,
        solstone_core_import_sources::journal_photo_title::apple_journal_source_key(),
        if container_policy.is_some() {
            JournalPhotoStorage::ExtractWithDescription
        } else {
            JournalPhotoStorage::Standalone
        },
    ) {
        Ok(success) => success,
        Err(e) => return fail(source_failed_text(name, &e)),
    };
    let mut audio_installs = Vec::new();
    let mut audio_gaps = Vec::new();
    let mut unread_audio = Vec::new();
    let mut silent_audio = 0;
    for clip in std::mem::take(&mut planned.audio) {
        let placed =
            install_journal_audio(journal, &import_id, &dispatch, std::slice::from_ref(&clip));
        if placed.no_track {
            silent_audio += 1;
        } else if placed.segments.is_empty() {
            unread_audio.push(clip);
        }
        attachment_segments.extend(placed.segments);
        attachment_files.extend(placed.files);
        audio_installs.extend(placed.installs);
        audio_gaps.extend(placed.gaps.into_iter().map(|gap| AudioGap {
            recording: audio_installs.len(),
            ..gap
        }));
    }
    planned.leave_out_audio(&unread_audio, silent_audio);
    if let Some(mut counts) = counts {
        let mut failed = std::collections::BTreeSet::new();
        let mut silent_videos = std::collections::BTreeSet::new();
        let mut installed = std::collections::BTreeMap::new();
        let mut reader = match day_one::MediaReader::open(&dispatch.media) {
            Ok(r) => r,
            Err(e) => return fail(source_failed_text(name, &e)),
        };
        counts.attachments = 0;
        for asset in &attachments {
            let placement = asset.placement_key();
            let placed = (|| -> Result<_, String> {
                let bytes = reader.read(asset)?;
                let file_name = Path::new(&asset.member)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .ok_or("invalid attachment name")?
                    .to_owned();
                let when = asset.stamp.to_zoned_datetime(zone.clone());
                let owner_timestamp = when.strftime("%Y%m%d_%H%M%S").to_string();
                match asset.kind.as_str() {
                    "image" => install_journal_images(
                        journal,
                        &import_id,
                        &zone,
                        seams,
                        &[apple_journal::PlannedImage {
                            file_name,
                            title: asset.title.clone().unwrap_or_default(),
                            bytes,
                            owner_timestamp,
                        }],
                        solstone_core_import_sources::journal_photo_title::day_one_source_key(),
                        JournalPhotoStorage::Extract,
                    ),
                    "pdf" => {
                        use solstone_core_import_sources::journal_photo_title as titles;
                        // Never the export's generated file name.
                        let title = match asset.title.as_deref().map(str::trim) {
                            Some(title) if !title.is_empty() => title.to_owned(),
                            _ => titles::untitled_photo_title(
                                titles::day_one_source_key(),
                                &when.strftime("%Y-%m-%d").to_string(),
                            ),
                        };
                        install_entry_pdfs(
                            journal,
                            &import_id,
                            seams,
                            &[evernote::PlannedBinary {
                                file_name,
                                title: Some(title),
                                bytes,
                                owner_timestamp,
                            }],
                            &mut Vec::new(),
                            container_policy.is_some(),
                        )
                    }
                    _ => {
                        let JournalAudio {
                            segments,
                            files,
                            installs,
                            gaps,
                            no_track,
                        } = install_journal_audio(
                            journal,
                            &import_id,
                            &dispatch,
                            &[apple_journal::PlannedAudio {
                                file_name,
                                bytes,
                                owner_timestamp,
                                source_instant: asset.stamp,
                                day: when.strftime("%Y%m%d").to_string(),
                                record_key: String::new(),
                            }],
                        );
                        if no_track && asset.kind == "video" {
                            // The caption and reference belong to the note. There
                            // is no audio to retry from these same verified bytes.
                            silent_videos.insert(placement.clone());
                            return Ok((segments, files));
                        }
                        if segments.is_empty() {
                            return Err("the attachment has no readable audio".into());
                        }
                        audio_installs.extend(installs);
                        audio_gaps.extend(gaps.into_iter().map(|gap| AudioGap {
                            recording: audio_installs.len(),
                            ..gap
                        }));
                        Ok((segments, files))
                    }
                }
            })();
            match placed {
                Ok((seg, files)) if !seg.is_empty() => {
                    installed.insert(
                        placement,
                        seg.iter()
                            .map(|s| solstone_core_import::size::Recording {
                                day: s.day.clone(),
                                stream: s.stream.clone(),
                                segment: s.segment.clone(),
                            })
                            .collect::<Vec<_>>(),
                    );
                    attachment_segments.extend(seg);
                    attachment_files.extend(files);
                    counts.attachments += 1;
                }
                Ok(_) if silent_videos.contains(&placement) => {}
                result => {
                    if let Err(error) = result {
                        log::warn!("day_one {} attachment ({import_id}): {error}", asset.kind);
                    }
                    failed.insert(placement);
                }
            }
        }
        for record in &mut day_one_records {
            record.assets.retain_mut(|a| {
                if let Some(placements) = installed.get(&a.placement_key()) {
                    a.placements.clone_from(placements);
                }
                !failed.contains(&a.placement_key())
            });
        }
        day_one::link_recordings(&mut day_one_records, &mut planned.files);
        planned.summary = counts.render(solstone_core_cli_copy::cli_locale());
        planned.finish_display = None;
        if !silent_videos.is_empty() {
            gaps.push(format!(
                "{} · {}",
                day_one::message(
                    "journal.window.transcripts.state.failed.final.no.audio.stream.desc"
                ),
                silent_videos.len()
            ));
        }
        if !failed.is_empty() {
            gaps.push(format!(
                "{} · {}",
                day_one::message("journal.window.import.day.one.damaged"),
                failed.len()
            ));
        }
        for line in &gaps {
            planned.summary.push(' ');
            planned.summary.push_str(line);
        }
    }
    let had_audio = !audio_installs.is_empty();
    let mut rendered = notes_rendered(
        source,
        "Journal Entry",
        planned.skipped,
        &planned.files,
        planned.entries,
        &planned.summary,
    );
    if is_day_one {
        rendered.items = day_one_records
            .iter()
            .map(day_one::Record::content_item)
            .collect();
    }
    let written = save::write_rendered(journal, Some(&import_id), &rendered);
    if let Some(error) = written.error {
        return fail(source_failed_text(name, &error));
    }

    if is_day_one && !written.skipped_deleted.is_empty() {
        // The owner removed a destination after review. Save source identities
        // only for a publication that actually wrote every planned entry.
        return fail(source_failed_text(
            name,
            &day_one::message("journal.window.import.day.one.removed"),
        ));
    }

    if let Err(error) = solstone_core_import::originals::preserve_unstaged_choice(
        journal,
        &import_id,
        &dispatch.media,
        source_hash.as_str(),
    ) {
        log::warn!("import original copy {import_id}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.keep.failed")
        ));
    }
    // A run that brought in no audio, such as a second try, leaves the earlier list.
    if !audio_installs.is_empty()
        && let Err(error) = crate::audio::write_audio_gaps(journal, &import_id, &audio_gaps)
    {
        return fail(source_failed_text(name, &error));
    }
    let note_segments = written.created.clone();
    let extra_segments = attachment_segments.clone();
    let extra_files = attachment_files.clone();
    let publish = |input: solstone_core_import::PublicationInput<'_>,
                   ops: &dyn solstone_core_import::PublicationOperations| {
        let mut segments = input.segments.to_vec();
        segments.extend(extra_segments.iter().cloned());
        let mut files = input.files_created.to_vec();
        files.extend(extra_files.iter().cloned());
        let record = solstone_core_import::publish_with_operations(
            solstone_core_import::PublicationInput {
                journal: input.journal,
                import_dir: input.import_dir,
                import_id: input.import_id,
                importer: input.importer,
                revision: input.revision,
                segments: &segments,
                files_created: &files,
                index_only: input.index_only,
                may_write_record: input.may_write_record,
            },
            ops,
        )?;
        if is_day_one {
            day_one::commit(journal, &day_one_records)
                .map_err(solstone_core_import::PublishError::RecordWrite)?;
        }
        Ok(record)
    };
    let finished = finish_import_attempt_with(
        journal,
        &import_id,
        generation,
        name,
        ImportTerminalInput::Success(&note_segments),
        ImportTerminalSeams {
            publish_fn: Some(&publish),
            ..ImportTerminalSeams::default()
        },
    );
    match finished {
        Err(error) => return source_failed(name, &error),
        Ok(ImportFinish::Stale) => {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.attempt.superseded",
                    [
                        ("source", &name),
                        ("import_id", &import_id),
                        ("generation", &generation),
                    ],
                )
            ));
        }
        Ok(ImportFinish::Applied) => {}
    }
    if let Err(error) = solstone_core_segment::record_unbound_source(
        journal,
        if is_day_one {
            day_one::STREAM
        } else {
            apple_journal::STREAM
        },
        name,
    ) {
        return source_failed(name, &error);
    }
    if had_audio {
        if let Err(error) =
            solstone_core_segment::record_unbound_source(journal, "import.audio", "audio")
        {
            return source_failed(name, &error);
        }
        if let Err(error) = crate::audio::finalize_embedded_audio(journal, &audio_installs) {
            return source_failed(name, &error.to_string());
        }
    }
    let mut days = written
        .created
        .iter()
        .map(|file| file.day.clone())
        .chain(
            attachment_segments
                .iter()
                .map(|segment| segment.day.clone()),
        )
        .collect::<Vec<_>>();
    days.sort();
    days.dedup();
    let mut files_created = written
        .created
        .iter()
        .map(|file| file.path.display().to_string())
        .chain(
            attachment_files
                .iter()
                .map(|path| path.display().to_string()),
        )
        .collect::<Vec<_>>();
    files_created.sort();
    if let Err(error) =
        solstone_core_import::write_manifest(&solstone_core_import::ManifestWriteRequest {
            journal_root: journal,
            import_id: &import_id,
            source_type: name,
            source_hash: &source_hash,
            entry_count: written.entries,
            days_affected: &days,
            files_created: &files_created,
            imported_via: "native",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
    {
        return source_failed(name, &error);
    }
    let finish_path = journal.join("imports").join(&import_id).join("finish.txt");
    let finish_display_path = journal
        .join("imports")
        .join(&import_id)
        .join(evernote::copy::FINISH_DISPLAY_FILE);
    let _ = std::fs::remove_file(&finish_display_path);
    if let Err(error) = solstone_core_journal_io::atomic_replace(
        &finish_path,
        written.summary.as_bytes(),
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    ) {
        return source_failed(name, &error);
    }
    if let Some(display_bytes) = planned.finish_display.as_deref()
        && let Err(error) = solstone_core_journal_io::atomic_replace(
            &finish_display_path,
            display_bytes,
            solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
        )
    {
        log::warn!(
            "apple_journal finish display receipt {}: {error}",
            finish_display_path.display()
        );
    }
    if !is_day_one && let Err(error) = apple_journal::commit(journal, &planned.updates) {
        return source_failed(name, &error);
    }
    if let Err(error) = solstone_core_import::originals::discard_finished_upload(
        journal,
        &import_id,
        &dispatch.media,
        generation,
        !is_day_one,
    ) {
        log::warn!("import original cleanup {name}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.cleanup.failed")
        ));
    }
    if !folder_files.is_empty()
        && let Err(error) = solstone_core_import::originals::discard_folder_members(
            journal,
            &import_id,
            generation,
            &folder_files,
            true,
        )
    {
        log::warn!("import original cleanup {name}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.cleanup.failed")
        ));
    }
    let projection = solstone_core_import::project_import_result(journal, &import_id);
    let mut run = success(cli_render::source_import_complete(
        source,
        &ImportResult {
            entries_written: written.entries,
            entities_seeded: 0,
            files_created,
            errors: Vec::new(),
            summary: written.summary,
            hard_failures: Vec::new(),
            segments: None,
            date_range: projection.date_range,
            merge_summary: None,
            principal_collision: None,
            merge_log_path: None,
            merge_staging_path: None,
            raw_retention: None,
        },
    ));
    run.stderr = crate::audio::audio_gaps_said(
        &solstone_core_import::projection::audio_gaps(journal, &import_id),
        &day_one::message(if is_day_one {
            "journal.window.shared.import.item.source.day.one"
        } else {
            "journal.window.shared.import.item.source.apple.journal"
        }),
    );
    run
}

fn run_daylio(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    _seams: &SourceSeams<'_>,
) -> CliRun {
    use solstone_core_import::daylio_entries::StoredOccurrence;

    crate::daylio_entries::ensure_daylio_recomposer_registered();

    let source = dispatch.source;
    let name = source.name();
    let locale = solstone_core_cli_copy::cli_locale();

    let _source_lock = match crate::daylio_entries::daylio_lock(journal) {
        Ok(guard) => guard,
        Err(e) => return source_failed(name, &e),
    };

    // Before a different import is admitted, reconcile an incomplete marker.
    // If reconcile fails, the new import writes nothing.
    let prior_operation = match crate::daylio_entries::load_daylio_operation_marker(journal) {
        Ok(marker) => marker,
        Err(error) => return source_failed(name, &error),
    };
    if let Some(existing_marker) = prior_operation {
        let is_same_import = solstone_core_import::validate_timestamp(&dispatch.timestamp)
            .ok()
            .is_some_and(|ts| ts.as_str() == existing_marker.import_id.as_str());

        match crate::daylio_entries::reconcile_daylio_operation_marker(
            journal,
            &existing_marker,
            locale,
        ) {
            Ok(receipt_text) => {
                if is_same_import {
                    let projection = solstone_core_import::project_import_result(
                        journal,
                        &existing_marker.import_id,
                    );
                    *selected = Some(existing_marker.import_id.clone());
                    return success(cli_render::source_import_complete(
                        source,
                        &ImportResult {
                            entries_written: (existing_marker.counts.added
                                + existing_marker.counts.edited
                                + existing_marker.counts.moved)
                                as u64,
                            entities_seeded: 0,
                            files_created: Vec::new(),
                            errors: Vec::new(),
                            summary: receipt_text,
                            hard_failures: Vec::new(),
                            segments: None,
                            date_range: projection.date_range,
                            merge_summary: None,
                            principal_collision: None,
                            merge_log_path: None,
                            merge_staging_path: None,
                            raw_retention: None,
                        },
                    ));
                }
                // Only the recorded write went ahead of a recovery.
                if let Err(error) = crate::daylio_entries::refuse_while_moving(journal) {
                    return source_failed(name, &error);
                }
            }
            Err(e) => {
                return source_failed(name, &format!("reconcile failed: {e}"));
            }
        }
    }

    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(name, &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, source) {
        return refused;
    }
    let import_id = dispatch.timestamp.clone();

    let generation = match solstone_core_import::admit_running_attempt(
        journal,
        &import_id,
        now_ms(),
        Some(name),
    ) {
        Ok(facts) => facts.generation,
        Err(error) => return source_failed(name, &error),
    };

    let fail = |detail: String| {
        let _ = finish_import_attempt(
            journal,
            &import_id,
            generation,
            name,
            ImportTerminalInput::Failed(&[]),
        );
        failure(detail)
    };

    let source_hash = match solstone_core_import::hash_source(&dispatch.media) {
        Ok(hash) => hash,
        Err(error) => return fail(source_failed_text(name, &error)),
    };

    let ledger = match crate::daylio_entries::load_daylio_ledger(journal) {
        Ok(l) => l,
        Err(e) => return fail(source_failed_text(name, &e)),
    };

    let file = match std::fs::File::open(&dispatch.media) {
        Ok(f) => f,
        Err(e) => return fail(source_failed_text(name, &e.to_string())),
    };
    let diary = match solstone_core_import_sources::daylio::read_diary(file) {
        Ok(d) => d,
        Err(e) => return fail(source_failed_text(name, &e.to_string())),
    };

    let parsed_selection = match crate::daylio_entries::parse_daylio_selection(
        &dispatch.bulk_selection,
        &diary,
        &ledger,
        locale,
    ) {
        Ok(s) => s,
        Err(e) => return fail(source_failed_text(name, &e)),
    };

    let journal_zone = solstone_core_journal_config::owner_zone(journal);
    let journal_zone_name = journal_zone.iana_name().unwrap_or("UTC");
    let source_zone = if !parsed_selection.source_zone_str.is_empty() {
        match solstone_core_import_sources::import_zone(&parsed_selection.source_zone_str) {
            Ok(z) => z,
            Err(_) => {
                let err = solstone_core_window_catalog::render(
                    locale,
                    "journal.window.import.daylio.zone.unknown",
                    &[(
                        "zone",
                        solstone_core_window_catalog::Value::String(
                            &parsed_selection.source_zone_str,
                        ),
                    )],
                );
                return fail(source_failed_text(name, &err));
            }
        }
    } else {
        journal_zone.clone()
    };
    let source_zone_name = source_zone.iana_name().unwrap_or("UTC");

    let plan_request = solstone_core_import_sources::daylio::PlanRequest {
        source_zone: &source_zone,
        source_zone_name,
        journal_zone: &journal_zone,
        journal_zone_name,
        date_range: parsed_selection.date_range,
        records: None,
        omit: parsed_selection.omit.clone(),
        fold_choices: parsed_selection.fold_choices,
        choices: parsed_selection.choices,
        ledger: &ledger,
    };

    let plan = match solstone_core_import_sources::daylio::plan(&diary, &plan_request) {
        Ok(p) => p,
        Err(e) => return fail(source_failed_text(name, &e.to_string())),
    };

    if !plan.blockers.is_empty() || plan.size.is_none() {
        return fail(format!("{}\n", plan.blockers.join("\n")));
    }

    let current_snapshots =
        match crate::daylio_entries::snapshot_window_hashes(journal, &plan.files) {
            Ok(s) => s,
            Err(e) => return fail(source_failed_text(name, &e.to_string())),
        };
    let settings = match solstone_core_import::size::thinking_settings(journal) {
        Ok(s) => s,
        Err(e) => return fail(source_failed_text(name, &e)),
    };
    let plan_digest_hex = crate::daylio_entries::compute_daylio_plan_digest(
        &plan,
        &settings.digest,
        &dispatch.bulk_selection,
        &current_snapshots,
    );

    let meta = match solstone_core_import::read_import_metadata(journal, &import_id) {
        Ok(meta) => meta,
        Err(error) => return fail(source_failed_text(name, &error.to_string())),
    };
    if meta
        .get("confirmation_required")
        .and_then(serde_json::Value::as_bool)
        == Some(true)
        && meta
            .get("preview")
            .and_then(|preview| preview.get("size"))
            .and_then(|size| size.get("plan_digest"))
            .and_then(serde_json::Value::as_str)
            != Some(plan_digest_hex.as_str())
    {
        let message =
            solstone_core_window_catalog::text(locale, "journal.window.import.daylio.stale");
        return fail(source_failed_text(name, &message));
    }

    let confirmed_counts = crate::daylio_entries::compute_confirmed_counts(&plan, &plan_request);

    if let Err(error) = solstone_core_import::originals::capture_choice(journal, &import_id, name) {
        log::warn!("import originals setting {name}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text(
                "journal.cli.importer.registry.originals.choice.unreadable"
            )
        ));
    }

    let root = journal.join(solstone_core_import::daylio_entries::DAYLIO_ENTRIES_REL);
    let mut existing_import_ids: BTreeMap<String, String> = BTreeMap::new();
    if let Ok(listing) = std::fs::read_dir(&root) {
        for entry in listing.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("json")
                && let Ok(bytes) = std::fs::read(&path)
                && let Ok(stored) = serde_json::from_slice::<StoredOccurrence>(&bytes)
            {
                existing_import_ids.insert(stored.occurrence.id.clone(), stored.import_id);
            }
        }
    }
    let prior_map: BTreeMap<&str, &solstone_core_import::daylio_entries::Occurrence> = ledger
        .occurrences
        .iter()
        .map(|o| (o.id.as_str(), o))
        .collect();

    let mut touched_occurrence_ids: Vec<String> = Vec::new();
    for occ in &plan.next_ledger.occurrences {
        match prior_map.get(occ.id.as_str()) {
            None => {
                touched_occurrence_ids.push(occ.id.clone());
            }
            Some(prior) => {
                let edited = occ.edit_lineage.len() > prior.edit_lineage.len()
                    || occ.fingerprint != prior.fingerprint;
                let moved =
                    occ.journal_day != prior.journal_day || occ.segment_key != prior.segment_key;
                if edited || moved {
                    touched_occurrence_ids.push(occ.id.clone());
                }
            }
        }
    }

    let marker_occurrences = crate::daylio_entries::build_marker_occurrences(
        &existing_import_ids,
        &import_id,
        &plan.next_ledger,
    );
    let marker_planned_files: Vec<crate::daylio_entries::DaylioPlannedFile> = plan
        .files
        .iter()
        .map(|f| crate::daylio_entries::DaylioPlannedFile {
            day: f.day.clone(),
            segment: f.segment.clone(),
            contents: f.contents.clone(),
            display_receipt: f.display_receipt.clone(),
        })
        .collect();

    let marker = crate::daylio_entries::DaylioOperationMarker {
        version: 1,
        import_id: import_id.clone(),
        plan_digest: plan_digest_hex.clone(),
        counts: confirmed_counts,
        stored_occurrences: marker_occurrences,
        planned_files: marker_planned_files,
        touched_occurrence_ids,
    };

    if let Err(error) = solstone_core_import::originals::preserve_unstaged_choice(
        journal,
        &import_id,
        &dispatch.media,
        source_hash.as_str(),
    ) {
        log::warn!("import original copy {import_id}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.keep.failed")
        ));
    }

    if let Err(e) = crate::daylio_entries::write_daylio_operation_marker(journal, &marker) {
        return fail(source_failed_text(name, &e.to_string()));
    }

    let receipt_text =
        match crate::daylio_entries::reconcile_daylio_operation_marker(journal, &marker, locale) {
            Ok(t) => t,
            Err(e) => return fail(source_failed_text(name, &e)),
        };

    let projection = solstone_core_import::project_import_result(journal, &import_id);
    success(cli_render::source_import_complete(
        source,
        &ImportResult {
            entries_written: (confirmed_counts.added
                + confirmed_counts.edited
                + confirmed_counts.moved) as u64,
            entities_seeded: 0,
            files_created: Vec::new(),
            errors: Vec::new(),
            summary: receipt_text,
            hard_failures: Vec::new(),
            segments: None,
            date_range: projection.date_range,
            merge_summary: None,
            principal_collision: None,
            merge_log_path: None,
            merge_staging_path: None,
            raw_retention: None,
        },
    ))
}

enum JournalPhotoStorage {
    Standalone,
    Extract,
    ExtractWithDescription,
}

fn install_journal_images(
    journal: &Path,
    import_id: &str,
    zone: &jiff::tz::TimeZone,
    seams: &SourceSeams<'_>,
    images: &[apple_journal::PlannedImage],
    source_key: &str,
    storage: JournalPhotoStorage,
) -> Result<(Vec<solstone_core_import::CreatedSegment>, Vec<PathBuf>), String> {
    let mut segments = Vec::new();
    let mut files = Vec::new();
    for image_file in images {
        let mut held = Vec::with_capacity(1);
        let path = hold_bytes(&mut held, &image_file.file_name, &image_file.bytes)?;
        let mut prepared = image::prepare_image(
            &path,
            seams.image,
            zone,
            Some(&image_file.owner_timestamp),
            None,
        )
        .map_err(|error| error.to_string())?;
        let cleaned_title = solstone_core_import_sources::journal_photo_title::sanitize_single_line(
            &image_file.title,
        );
        prepared.title = if cleaned_title.is_empty() {
            solstone_core_import_sources::journal_photo_title::untitled_photo_title(
                source_key,
                &solstone_core_import_sources::journal_photo_title::format_iso_day(&prepared.day),
            )
        } else {
            cleaned_title
        };
        let start = prepared.timestamp.datetime();
        if matches!(storage, JournalPhotoStorage::ExtractWithDescription)
            && matches!(
                prepared.description,
                image::DescriptionOutcome::Unavailable { .. }
            )
        {
            return Err("couldn't describe an image from this Apple Journal export.".to_owned());
        }
        let attachment = (!matches!(storage, JournalPhotoStorage::Standalone))
            .then_some((import_id, image_file.file_name.as_str()));
        let installed = image::install_image_at(
            &prepared,
            journal,
            start,
            &NativePublicationOperations,
            attachment,
        )
        .map_err(|error| error.to_string())?;
        files.extend(installed.files_created);
        segments.push(installed.created_segment);
    }
    Ok((segments, files))
}

#[derive(Default)]
struct JournalAudio {
    segments: Vec<solstone_core_import::CreatedSegment>,
    files: Vec<PathBuf>,
    installs: Vec<crate::audio::EmbeddedAudioInstall>,
    gaps: Vec<AudioGap>,
    no_track: bool,
}

fn install_journal_audio(
    journal: &Path,
    import_id: &str,
    dispatch: &RegistryDispatch,
    audio: &[apple_journal::PlannedAudio],
) -> JournalAudio {
    let mut result = JournalAudio::default();
    let facet = match &dispatch.facet {
        crate::cli_argv::ImportFacet::Facet(name) => Some(name.clone()),
        _ => None,
    };
    for clip in audio {
        let mut held = Vec::with_capacity(1);
        let path = match hold_bytes(&mut held, &clip.file_name, &clip.bytes) {
            Ok(path) => path,
            Err(error) => {
                log::warn!(
                    "apple_journal skipping audio clip '{}' ({import_id}): {error}",
                    clip.file_name
                );
                continue;
            }
        };
        let base_timestamp =
            match jiff::civil::DateTime::strptime("%Y%m%d_%H%M%S", &clip.owner_timestamp) {
                Ok(ts) => ts,
                Err(error) => {
                    log::warn!(
                        "apple_journal skipping audio clip '{}' ({import_id}): {error}",
                        clip.file_name
                    );
                    continue;
                }
            };
        let request = crate::audio::AudioImportRequest {
            source_media: path,
            journal_root: journal.to_path_buf(),
            day: clip.day.clone(),
            base_timestamp,
            source_instant: Some(clip.source_instant),
            import_id: import_id.to_owned(),
            stream: "import.audio".to_owned(),
            facet: facet.clone(),
            setting: None,
            wait_for_processing: false,
            stall_timeout: std::time::Duration::from_secs(30),
            stall_audio_factor: 1.0,
            poll_interval: std::time::Duration::from_millis(250),
        };
        match crate::audio::import_embedded_audio_sync(request) {
            Ok(Some(install)) => {
                result.segments.extend(install.created.iter().cloned());
                result.files.extend(install.files_created.iter().cloned());
                result
                    .gaps
                    .extend(install.dropped.iter().map(|part| AudioGap {
                        recording: 1,
                        recorded_at: Some(clip.owner_timestamp.clone()),
                        start_offset_seconds: part.start_offset_seconds,
                        duration_seconds: part.duration_seconds,
                        reason: part.reason.clone(),
                    }));
                result.installs.push(install);
            }
            Ok(None) => result.no_track = true,
            Err(error) => {
                log::warn!(
                    "apple_journal skipping unreadable audio clip '{}' ({import_id}): {error}",
                    clip.file_name
                );
            }
        }
    }
    result
}

fn run_evernote(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    seams: &SourceSeams<'_>,
) -> CliRun {
    let source = dispatch.source;
    let name = source.name();
    if !dispatch.force && already_saved(journal, &dispatch.media) {
        return success(cli_render::resolution_skipped(
            solstone_core_import::SkipReason::AlreadyImported,
            dispatch.json,
        ));
    }
    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(name, &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, source) {
        return refused;
    }
    let import_id = dispatch.timestamp.clone();
    let generation = match solstone_core_import::admit_running_attempt(
        journal,
        &import_id,
        now_ms(),
        Some(name),
    ) {
        Ok(facts) => facts.generation,
        Err(error) => return source_failed(name, &error),
    };
    let fail = |detail: String| {
        let _ = finish_import_attempt(
            journal,
            &import_id,
            generation,
            name,
            ImportTerminalInput::Failed(&[]),
        );
        failure(detail)
    };
    let source_hash = match solstone_core_import::hash_source(&dispatch.media) {
        Ok(hash) => hash,
        Err(error) => return fail(source_failed_text(name, &error)),
    };
    let zone = solstone_core_journal_config::owner_zone(journal);
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(zone.clone())
        .date();
    let notebook = evernote_notebook(journal, &dispatch);
    let planned = match evernote::plan(journal, &dispatch.media, &notebook, &zone, today) {
        Ok(plan) => plan,
        Err(error) => return fail(source_failed_text(name, &error)),
    };
    if let Some(refusal) = planned.refusal {
        return fail(format!("{refusal}\n"));
    }

    if let Err(error) = solstone_core_import::originals::capture_choice(journal, &import_id, name) {
        log::warn!("import originals setting {name}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text(
                "journal.cli.importer.registry.originals.choice.unreadable"
            )
        ));
    }

    let container_policy = solstone_core_import::originals::captured_choice(journal, &import_id);
    let mut held = Vec::new();
    let (attachment_segments, attachment_files) = match install_evernote_attachments(
        journal,
        &import_id,
        &zone,
        seams,
        &planned,
        &mut held,
        container_policy.is_some(),
    ) {
        Ok(installed) => installed,
        Err(error) => {
            return fail(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.evernote.attachments.failed",
                    [("error", &error)],
                )
            ));
        }
    };

    let rendered = notes_rendered(
        source,
        "Note",
        0,
        &planned.files,
        planned.entries,
        &planned.summary,
    );
    let written = save::write_rendered(journal, Some(&import_id), &rendered);
    if let Some(error) = written.error {
        return fail(source_failed_text(name, &error));
    }

    if let Err(error) = solstone_core_import::originals::preserve_unstaged_choice(
        journal,
        &import_id,
        &dispatch.media,
        source_hash.as_str(),
    ) {
        log::warn!("import original copy {import_id}: {error}");
        return fail(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.keep.failed")
        ));
    }
    let note_segments = written.created.clone();
    let extra_segments = attachment_segments.clone();
    let extra_files = attachment_files.clone();
    let publish = |input: solstone_core_import::PublicationInput<'_>,
                   ops: &dyn solstone_core_import::PublicationOperations| {
        let mut segments = input.segments.to_vec();
        segments.extend(extra_segments.iter().cloned());
        let mut files = input.files_created.to_vec();
        files.extend(extra_files.iter().cloned());
        solstone_core_import::publish_with_operations(
            solstone_core_import::PublicationInput {
                journal: input.journal,
                import_dir: input.import_dir,
                import_id: input.import_id,
                importer: input.importer,
                revision: input.revision,
                segments: &segments,
                files_created: &files,
                index_only: input.index_only,
                may_write_record: input.may_write_record,
            },
            ops,
        )
    };
    let finished = finish_import_attempt_with(
        journal,
        &import_id,
        generation,
        name,
        ImportTerminalInput::Success(&note_segments),
        ImportTerminalSeams {
            publish_fn: Some(&publish),
            ..ImportTerminalSeams::default()
        },
    );
    match finished {
        Err(error) => return source_failed(name, &error),
        Ok(ImportFinish::Stale) => {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.attempt.superseded",
                    [
                        ("source", &name),
                        ("import_id", &import_id),
                        ("generation", &generation),
                    ],
                )
            ));
        }
        Ok(ImportFinish::Applied) => {}
    }
    if let Err(error) =
        solstone_core_segment::record_unbound_source(journal, "import.evernote", "evernote")
    {
        return source_failed(name, &error);
    }
    let mut days = written
        .created
        .iter()
        .map(|file| file.day.clone())
        .chain(
            attachment_segments
                .iter()
                .map(|segment| segment.day.clone()),
        )
        .collect::<Vec<_>>();
    days.sort();
    days.dedup();
    let mut files_created = written
        .created
        .iter()
        .map(|file| file.path.display().to_string())
        .chain(
            attachment_files
                .iter()
                .map(|path| path.display().to_string()),
        )
        .collect::<Vec<_>>();
    files_created.sort();
    if let Err(error) =
        solstone_core_import::write_manifest(&solstone_core_import::ManifestWriteRequest {
            journal_root: journal,
            import_id: &import_id,
            source_type: "evernote",
            source_hash: &source_hash,
            entry_count: written.entries,
            days_affected: &days,
            files_created: &files_created,
            imported_via: "native",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })
    {
        return source_failed(name, &error);
    }
    let finish_path = journal.join("imports").join(&import_id).join("finish.txt");
    let finish_display_path = journal
        .join("imports")
        .join(&import_id)
        .join(evernote::copy::FINISH_DISPLAY_FILE);
    let _ = std::fs::remove_file(&finish_display_path);
    if let Err(error) = solstone_core_journal_io::atomic_replace(
        &finish_path,
        written.summary.as_bytes(),
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    ) {
        return source_failed(name, &error);
    }
    if let Some(display_bytes) = planned.finish_display.as_deref()
        && let Err(error) = solstone_core_journal_io::atomic_replace(
            &finish_display_path,
            display_bytes,
            solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
        )
    {
        log::warn!(
            "evernote finish display receipt {}: {error}",
            finish_display_path.display()
        );
    }
    if let Err(error) = evernote::commit(journal, &planned.updates) {
        return source_failed(name, &error);
    }
    if let Err(error) = solstone_core_import::originals::discard_finished_upload(
        journal,
        &import_id,
        &dispatch.media,
        generation,
        false,
    ) {
        log::warn!("import original cleanup {name}: {error}");
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::text("journal.cli.importer.registry.originals.cleanup.failed")
        ));
    }
    let projection = solstone_core_import::project_import_result(journal, &import_id);
    success(cli_render::source_import_complete(
        source,
        &ImportResult {
            entries_written: written.entries,
            entities_seeded: 0,
            files_created,
            errors: Vec::new(),
            summary: written.summary,
            hard_failures: Vec::new(),
            segments: None,
            date_range: projection.date_range,
            merge_summary: None,
            principal_collision: None,
            merge_log_path: None,
            merge_staging_path: None,
            raw_retention: None,
        },
    ))
}

fn install_evernote_attachments(
    journal: &Path,
    import_id: &str,
    zone: &jiff::tz::TimeZone,
    seams: &SourceSeams<'_>,
    plan: &evernote::Plan,
    held: &mut Vec<tempfile::TempDir>,
    container_authoritative: bool,
) -> Result<(Vec<solstone_core_import::CreatedSegment>, Vec<PathBuf>), String> {
    let mut segments = Vec::new();
    let mut files = Vec::new();
    for image_file in &plan.images {
        let path = hold_bytes(held, &image_file.file_name, &image_file.bytes)?;
        let prepared = image::prepare_image(
            &path,
            seams.image,
            zone,
            Some(&image_file.owner_timestamp),
            None,
        )
        .map_err(|error| error.to_string())?;
        let start = prepared.timestamp.datetime();
        if container_authoritative
            && matches!(
                prepared.description,
                image::DescriptionOutcome::Unavailable { .. }
            )
        {
            return Err(format!(
                "couldn't describe the Evernote image {}",
                image_file.file_name
            ));
        }
        let attachment =
            container_authoritative.then_some((import_id, image_file.file_name.as_str()));
        let installed = image::install_image_at(
            &prepared,
            journal,
            start,
            &NativePublicationOperations,
            attachment,
        )
        .map_err(|error| error.to_string())?;
        files.extend(installed.files_created);
        segments.push(installed.created_segment);
    }
    let (more, paths) = install_entry_pdfs(
        journal,
        import_id,
        seams,
        &plan.pdfs,
        held,
        container_authoritative,
    )?;
    segments.extend(more);
    files.extend(paths);
    Ok((segments, files))
}

fn install_entry_pdfs(
    journal: &Path,
    import_id: &str,
    seams: &SourceSeams<'_>,
    pdfs: &[evernote::PlannedBinary],
    held: &mut Vec<tempfile::TempDir>,
    container_authoritative: bool,
) -> Result<(Vec<solstone_core_import::CreatedSegment>, Vec<PathBuf>), String> {
    let mut segments = Vec::new();
    let mut files = Vec::new();
    if pdfs.is_empty() {
        return Ok((segments, files));
    }
    seams.pdf.prepare()?;
    let import_dir = journal.join("imports").join(import_id);
    for pdf in pdfs {
        let path = hold_bytes(held, &pdf.file_name, &pdf.bytes)?;
        let request = document::DocumentImportRequest {
            source: &path,
            journal_root: journal,
            import_dir: &import_dir,
            import_id,
            revision: None,
            password: None,
            force: false,
            now: SystemTime::now(),
            owner_timestamp: Some(&pdf.owner_timestamp),
            fallback_timestamp: None,
        };
        let mut prepared = document::prepare_document_import(&request, seams.pdf, seams.model);
        if !prepared.hard_failures.is_empty() {
            return Err(prepared.hard_failures.join("\n"));
        }
        if let Some(title) = &pdf.title {
            for item in &mut prepared.items {
                item.prepared.retitle(title);
            }
        }
        if prepared.items.is_empty() {
            return Err(prepared
                .errors
                .first()
                .cloned()
                .unwrap_or_else(|| "the document did not come in".to_owned()));
        }
        if container_authoritative {
            for item in &mut prepared.items {
                if !item.prepared.extraction_complete() {
                    return Err(format!(
                        "couldn't extract all pages of the attachment {}",
                        pdf.file_name
                    ));
                }
                item.container_reference = Some((import_id.to_owned(), pdf.file_name.clone()));
            }
        }
        let created = document::install_document_segments(
            &prepared,
            journal,
            &NativePublicationOperations,
            container_authoritative,
        )?;
        for segment in &created {
            files.push(
                journal
                    .join("chronicle")
                    .join(&segment.day)
                    .join(&segment.stream)
                    .join(&segment.segment)
                    .join("document_transcript.md"),
            );
        }
        segments.extend(created);
    }
    Ok((segments, files))
}

/// Holds a file embedded in an export under its own name, in a private temporary
/// directory. The importers title what they bring in after the file's name, so
/// the owner sees the name from the export rather than a temporary one.
fn hold_bytes(
    held: &mut Vec<tempfile::TempDir>,
    file_name: &str,
    bytes: &[u8],
) -> Result<PathBuf, String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let path = directory.path().join(held_file_name(file_name));
    std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
    held.push(directory);
    Ok(path)
}

/// Longest held file name, in bytes: under every supported file system's limit.
const HELD_NAME_MAX_BYTES: usize = 200;

/// The export's file name as one portable file name, the same on every platform:
/// the last path component, with characters Windows refuses replaced, a reserved
/// device name escaped, the length bounded, and an extension always present.
fn held_file_name(file_name: &str) -> String {
    let leaf = file_name
        .rsplit(['/', '\\'])
        .find(|part| !part.trim().is_empty())
        .unwrap_or_default();
    let leaf: String = leaf
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let leaf = leaf.trim_end_matches(['.', ' ']);
    let (stem, extension) = match leaf.rsplit_once('.') {
        Some((stem, extension))
            if !stem.is_empty() && !extension.is_empty() && extension.len() <= 16 =>
        {
            (stem, extension)
        }
        _ => (leaf, "bin"),
    };
    let mut end = stem.len().min(HELD_NAME_MAX_BYTES - extension.len() - 1);
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    let mut stem = stem[..end].to_owned();
    if stem.is_empty() {
        stem.push('_');
    }
    let device = stem.split('.').next().unwrap_or_default().trim_end();
    let reserved = ["CON", "PRN", "AUX", "NUL"]
        .iter()
        .any(|name| device.eq_ignore_ascii_case(name))
        || (device.len() == 4
            && ["COM", "LPT"].iter().any(|name| {
                device
                    .get(..3)
                    .is_some_and(|p| p.eq_ignore_ascii_case(name))
            })
            && device.as_bytes()[3].is_ascii_digit());
    if reserved {
        stem.insert(0, '_');
    }
    format!("{stem}.{extension}")
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn cli_producer_request<'a>(
    journal: &'a Path,
    dispatch: &'a RegistryDispatch,
    generation: u64,
) -> solstone_core_import_sources::NativeProducerRequest<'a> {
    solstone_core_import_sources::NativeProducerRequest {
        journal_root: journal,
        source_path: &dispatch.media,
        import_id: &dispatch.timestamp,
        source: dispatch.source,
        revision: None,
        password: None,
        owner_timestamp: dispatch.owner_timestamp.as_deref(),
        fallback_timestamp: dispatch.fallback_timestamp.as_deref(),
        force: dispatch.force,
        expected_generation: Some(generation),
        heartbeat_interval: None,
    }
}

fn run_document(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    seams: &SourceSeams<'_>,
) -> CliRun {
    let needs_pdf = document::has_pdf(&dispatch.media);
    if needs_pdf {
        if let Err(error) = seams.pdf.prepare() {
            return failure(format!("{error}\n"));
        }
        if let Err(error) = seams.model.prepare() {
            return source_failed(dispatch.source.name(), &error);
        }
    }
    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(dispatch.source.name(), &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, dispatch.source) {
        return refused;
    }
    let started_at_ms = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let facts = match solstone_core_import::admit_running_attempt(
        journal,
        &dispatch.timestamp,
        started_at_ms,
        Some("document"),
    ) {
        Ok(f) => f,
        Err(err) => return source_failed(dispatch.source.name(), &err),
    };
    let publication = NativePublicationOperations;
    let req = cli_producer_request(journal, &dispatch, facts.generation);
    let outcome = match solstone_core_import_sources::run_native_producer(
        req,
        &solstone_core_import_sources::NullWireClient,
        seams.pdf,
        seams.model,
        &publication,
    ) {
        Ok(outcome) => outcome,
        Err(error) => {
            seams.model.finish();
            return source_failed(dispatch.source.name(), &error);
        }
    };
    seams.model.finish();
    let proj = solstone_core_import::project_import_result(journal, &dispatch.timestamp);
    let mut errors = outcome.errors;
    if let Some(err) = proj.error
        && !errors.contains(&err)
    {
        errors.push(err);
    }
    let locale = solstone_core_cli_copy::cli_locale();
    let count_str = outcome.entries_written.to_string();
    let documents = solstone_core_cli_copy::render_for(
        locale,
        "journal.cli.importer.count.pdf.document",
        &[
            (
                "quantity",
                solstone_core_cli_copy::Value::Cardinal(
                    i64::try_from(outcome.entries_written).unwrap_or(i64::MAX),
                ),
            ),
            ("count", solstone_core_cli_copy::Value::String(&count_str)),
        ],
    );
    let result = ImportResult {
        entries_written: outcome.entries_written,
        entities_seeded: 0,
        files_created: outcome
            .files_created
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        errors,
        summary: solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.importer.registry.summary.pdf",
            [("documents", &documents)],
        ),
        hard_failures: Vec::new(),
        segments: None,
        date_range: proj.date_range.clone(),
        merge_summary: None,
        principal_collision: None,
        merge_log_path: None,
        merge_staging_path: None,
        raw_retention: None,
    };
    render_result(dispatch.source, result)
}

fn run_image(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    seams: &SourceSeams<'_>,
) -> CliRun {
    let bound = match claim_dispatch_id(journal, &mut dispatch, selected) {
        Ok(bound) => bound,
        Err(error) => return source_failed(dispatch.source.name(), &error),
    };
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, dispatch.source) {
        return refused;
    }
    let started_at_ms = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let facts = match solstone_core_import::admit_running_attempt(
        journal,
        &dispatch.timestamp,
        started_at_ms,
        Some("image"),
    ) {
        Ok(f) => f,
        Err(err) => return source_failed(dispatch.source.name(), &err),
    };
    let mut req = cli_producer_request(journal, &dispatch, facts.generation);
    req.owner_timestamp = Some(bound.source_timestamp.as_str());
    req.fallback_timestamp = None;
    let outcome = match solstone_core_import_sources::run_native_producer(
        req,
        seams.image,
        seams.pdf,
        seams.model,
        &NativePublicationOperations,
    ) {
        Ok(outcome) => outcome,
        Err(error) => return source_failed(dispatch.source.name(), &error),
    };
    let proj = solstone_core_import::project_import_result(journal, &dispatch.timestamp);
    let mut errors = outcome.errors;
    if let Some(err) = proj.error
        && !errors.contains(&err)
    {
        errors.push(err);
    }
    let result = ImportResult {
        entries_written: outcome.entries_written,
        entities_seeded: 0,
        files_created: outcome
            .files_created
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
        errors,
        summary: solstone_core_cli_copy::text("journal.cli.importer.registry.summary.image"),
        hard_failures: Vec::new(),
        segments: None,
        date_range: proj.date_range.clone(),
        merge_summary: None,
        principal_collision: None,
        merge_log_path: None,
        merge_staging_path: None,
        raw_retention: None,
    };
    render_result(dispatch.source, result)
}

pub type RecordCompletedAttemptFn<'a> = dyn Fn(&Path, &str, u64, u64, Option<u64>, Option<String>) -> Result<AttemptFacts, ImportError>
    + 'a;

pub type RecordUnconfirmedAttemptFn<'a> = dyn Fn(
        &Path,
        &str,
        u64,
        u64,
        Option<String>,
        Option<solstone_core_import::AttemptFailureStage>,
    ) -> Result<AttemptFacts, ImportError>
    + 'a;

pub struct ArchiveTerminalSeams<'a> {
    pub after_admit: Option<&'a (dyn Fn() + 'a)>,
    pub record_completed: &'a RecordCompletedAttemptFn<'a>,
    pub record_unconfirmed: &'a RecordUnconfirmedAttemptFn<'a>,
}

const DEFAULT_ARCHIVE_TERMINAL_SEAMS: ArchiveTerminalSeams<'static> = ArchiveTerminalSeams {
    after_admit: None,
    record_completed: &solstone_core_import::record_completed_attempt_unlocked,
    record_unconfirmed: &solstone_core_import::record_unconfirmed_attempt_unlocked,
};

fn run_archive(
    dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    seams: &SourceSeams<'_>,
) -> CliRun {
    run_archive_with_seams(
        dispatch,
        journal,
        selected,
        &DEFAULT_ARCHIVE_TERMINAL_SEAMS,
        seams.reindex,
    )
}

fn run_archive_with_seams(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    seams: &ArchiveTerminalSeams<'_>,
    reindex: &dyn FullReindexRequester,
) -> CliRun {
    let options = ArchiveMergeOptions {
        working_root: solstone_core_import_sources::archive::archive_merge_working_root(journal),
        ..ArchiveMergeOptions::default()
    };
    if let Err(error) = validate_archive_preflight(&dispatch.media, &options) {
        return archive_failure(dispatch.source, error);
    }
    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(dispatch.source.name(), &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, dispatch.source) {
        return refused;
    }
    let started_at_ms = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let facts = match solstone_core_import::admit_running_attempt(
        journal,
        &dispatch.timestamp,
        started_at_ms,
        Some("journal_archive"),
    ) {
        Ok(f) => f,
        Err(err) => return source_failed(dispatch.source.name(), &err),
    };
    if let Some(hook) = seams.after_admit {
        hook();
    }
    let _import_lock = match solstone_core_import::hold_import_lock(journal, &dispatch.timestamp) {
        Ok(lock) => lock,
        Err(err) => return source_failed(dispatch.source.name(), &err),
    };
    let provenance = match solstone_core_import::read_provenance(journal, &dispatch.timestamp) {
        Ok(Some(p)) => p,
        Ok(None) => {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.archive.missing.provenance",
                    [
                        ("source", &dispatch.source.name()),
                        ("attempt", &dispatch.timestamp),
                    ],
                )
            ));
        }
        Err(err) => return source_failed(dispatch.source.name(), &err),
    };
    let current_facts = match solstone_core_import::get_attempt_facts(&provenance) {
        Some(f) => f,
        None => {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.archive.missing.facts",
                    [
                        ("source", &dispatch.source.name()),
                        ("attempt", &dispatch.timestamp),
                    ],
                )
            ));
        }
    };
    if current_facts.generation != facts.generation || current_facts.state != AttemptState::Running
    {
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::display(
                "journal.cli.importer.registry.attempt.superseded",
                [
                    ("source", &dispatch.source.name()),
                    ("import_id", &dispatch.timestamp),
                    ("generation", &facts.generation),
                ],
            )
        ));
    }
    let merge_result = merge_journal_archive(&dispatch.media, journal, &options, Some(reindex));
    // A merged journal may hold old Strava records again. The merge has let go
    // of its locks, so this waits on nothing of its own.
    if merge_result.is_ok() {
        if let Err(error) = crate::strava_convert::mark_conversion_needed(journal) {
            log::warn!("journal merge: Strava records weren't marked to update: {error}");
        }
        crate::strava_convert::sweep_strava_conversions(journal);
    }
    let finished_at_ms = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let duration_ms = Some(finished_at_ms.saturating_sub(facts.started_at_ms));
    if let Ok(outcome) = &merge_result
        && let Err(err) = solstone_core_import::record_import_results_unlocked(
            journal,
            &dispatch.timestamp,
            archive_merge_results(outcome, &facts.attempt_id),
        )
    {
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::display(
                "journal.cli.importer.registry.archive.record.merge.failed",
                [("source", &dispatch.source.name()), ("error", &err)],
            )
        ));
    }
    match merge_result {
        Ok(outcome) => match outcome.retry_disposition {
            RetryDisposition::Applied => {
                let rec = (seams.record_completed)(
                    journal,
                    &dispatch.timestamp,
                    facts.generation,
                    finished_at_ms,
                    duration_ms,
                    None,
                );
                if let Err(err) = rec {
                    return failure(format!(
                        "{}\n",
                        solstone_core_cli_copy::display(
                            "journal.cli.importer.registry.archive.record.completed.failed",
                            [("source", &dispatch.source.name()), ("error", &err)],
                        )
                    ));
                }
                discard_merged_zip(journal, &dispatch, &outcome);
                let mut text = cli_render::source_archive_merge_complete(
                    dispatch.source,
                    outcome.merge_summary.segments_copied,
                    outcome.merge_summary.imports_copied,
                    outcome.merge_summary.entities_created,
                    outcome.merge_summary.entities_merged,
                    outcome.merge_summary.facets_created,
                    outcome.merge_summary.facets_merged,
                );
                for differs in &outcome.merge_summary.body_zones_differ {
                    text.push_str(&cli_render::body_zones_differ(
                        &differs.source,
                        differs.hours,
                    ));
                }
                if outcome.merge_summary.places_hidden > 0 || outcome.merge_summary.names_hidden > 0
                {
                    text.push('\n');
                    text.push_str(&solstone_core_cli_copy::text(
                        "journal.cli.journal.archive.import.hidden.choices",
                    ));
                }
                if outcome.merge_summary.body_days_hidden > 0 {
                    text.push_str(&cli_render::body_days_hidden(
                        outcome.merge_summary.body_days_hidden,
                    ));
                }
                success(text)
            }
            RetryDisposition::IdempotentNoop => {
                let rec = (seams.record_completed)(
                    journal,
                    &dispatch.timestamp,
                    facts.generation,
                    finished_at_ms,
                    duration_ms,
                    None,
                );
                if let Err(err) = rec {
                    return failure(format!(
                        "{}\n",
                        solstone_core_cli_copy::display(
                            "journal.cli.importer.registry.archive.record.completed.failed",
                            [("source", &dispatch.source.name()), ("error", &err)],
                        )
                    ));
                }
                discard_merged_zip(journal, &dispatch, &outcome);
                success(cli_render::source_archive_already_present(dispatch.source))
            }
            RetryDisposition::Incomplete => {
                let rec = (seams.record_unconfirmed)(
                    journal,
                    &dispatch.timestamp,
                    facts.generation,
                    finished_at_ms,
                    Some(solstone_core_import::IMPORT_UNCONFIRMED_REASON.to_owned()),
                    Some(solstone_core_import::AttemptFailureStage::Publication),
                );
                if let Err(err) = rec {
                    return failure(format!(
                        "{}\n",
                        solstone_core_cli_copy::display(
                            "journal.cli.importer.registry.archive.record.attempt.failed",
                            [("source", &dispatch.source.name()), ("error", &err)],
                        )
                    ));
                }
                failure(cli_render::source_archive_incomplete(
                    dispatch.source,
                    &archive_incomplete_detail(&outcome),
                ))
            }
        },
        Err(error) => {
            let (reason, stage) = match error.mutation_state() {
                MergeMutationState::NotMutated => (
                    solstone_core_import::IMPORT_FAILED_REASON,
                    solstone_core_import::AttemptFailureStage::Execution,
                ),
                MergeMutationState::MayHaveMutated | MergeMutationState::Unknown => (
                    solstone_core_import::IMPORT_UNCONFIRMED_REASON,
                    solstone_core_import::AttemptFailureStage::Publication,
                ),
            };
            let rec = (seams.record_unconfirmed)(
                journal,
                &dispatch.timestamp,
                facts.generation,
                finished_at_ms,
                Some(reason.to_owned()),
                Some(stage),
            );
            if let Err(err) = rec {
                return failure(format!(
                    "{}\n",
                    solstone_core_cli_copy::display(
                        "journal.cli.importer.registry.archive.error.and.record.failed",
                        [
                            ("source", &dispatch.source.name()),
                            ("error", &error),
                            ("record_error", &err),
                        ],
                    )
                ));
            }
            archive_failure(dispatch.source, error)
        }
    }
}

/// What the import detail shows for a merge: its counts, what each part of the archive
/// did, and whether the archive names a different owner. Every run replaces the last.
fn archive_merge_results(
    outcome: &ArchiveMergeResult,
    attempt_id: &str,
) -> Map<String, serde_json::Value> {
    let staged_entities = outcome
        .entity_dispositions
        .iter()
        .filter(|d| d.disposition.is_set_aside())
        .map(|d| solstone_core_import::StagedEntityRecord {
            source_id: d.source_id.clone(),
            source_name: d.source_name.clone(),
            staging_path: d
                .staging_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
        })
        .collect::<Vec<_>>();
    let staged_entities =
        (!staged_entities.is_empty()).then(|| solstone_core_import::StagedEntityList {
            attempt_id: attempt_id.to_owned(),
            entities: staged_entities,
        });
    solstone_core_import::journal_archive_result_metadata(
        outcome.entries_written,
        outcome.entities_seeded,
        serde_json::to_value(&outcome.merge_summary).unwrap_or(serde_json::Value::Null),
        outcome
            .principal_collision
            .as_ref()
            .and_then(|p| serde_json::to_value(p).ok()),
        outcome.decision_log_path.to_string_lossy().into_owned(),
        outcome.staging_path.to_string_lossy().into_owned(),
        &outcome.errors,
        staged_entities,
    )
}

fn archive_incomplete_detail(outcome: &ArchiveMergeResult) -> String {
    if !outcome.errors.is_empty() {
        return outcome.errors.join("; ");
    }
    if let ReindexStatus::NotAccepted { detail } = &outcome.reindex_status {
        return detail.clone();
    }
    format!(
        "segments_skipped={} segments_errored={} entities_staged={}",
        outcome.merge_summary.segments_skipped,
        outcome.merge_summary.segments_errored,
        outcome.merge_summary.entities_staged,
    )
}

/// Thin wrapper over the shared guard in `solstone-core-import`, which the generic audio and
/// text producers also use. One guard, so the two can never disagree about liveness.
fn refuse_if_live_running(
    journal: &Path,
    import_id: &str,
    source: RegistrySource,
) -> Option<CliRun> {
    solstone_core_import::refuse_if_live_running(journal, import_id, source.name())
        .map(|message| failure(format!("{message}\n")))
}

fn render_result(source: RegistrySource, result: ImportResult) -> CliRun {
    if result.hard_failures.is_empty() && (result.entries_written > 0 || result.errors.is_empty()) {
        success(cli_render::source_import_complete(source, &result))
    } else {
        failure(cli_render::source_import_failure(source, &result))
    }
}

fn archive_failure(source: RegistrySource, error: ImportSourcesError) -> CliRun {
    source_failed(source.name(), &error)
}

fn source_failed_text(source: &str, detail: &dyn std::fmt::Display) -> String {
    format!(
        "{}\n",
        solstone_core_cli_copy::display(
            "journal.cli.importer.source.failed",
            [("source", &source), ("detail", detail)],
        )
    )
}

fn source_failed(source: &str, detail: &dyn std::fmt::Display) -> CliRun {
    failure(source_failed_text(source, detail))
}

#[cfg(all(test, not(windows)))]
fn pdf_worker_sibling() -> Result<PathBuf, String> {
    let current = std::env::current_exe().map_err(|error| error.to_string())?;
    let parent = current
        .parent()
        .ok_or_else(|| "current executable has no parent".to_owned())?;
    let path = parent.join(format!("solstone-core-pdf{}", std::env::consts::EXE_SUFFIX));
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!("missing sibling executable {}", path.display()))
    }
}

fn success(stdout: String) -> CliRun {
    CliRun {
        stdout,
        stderr: String::new(),
        exit_code: 0,
    }
}

fn failure(stderr: String) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr,
        exit_code: 1,
    }
}

const STRAVA_RAW_RETENTION: &str = "discard";

/// Releases the pieces an earlier version placed at the wrong time, as deleting
/// their import would: each key keeps a release tombstone and the workout's pieces
/// are written again at the right time. Fails unless every piece is gone.
fn release_misplaced_strava_pieces(
    journal: &Path,
    pieces: &[strava::PlannedTilePublication],
    import_id: &str,
) -> Result<(), String> {
    use solstone_core_retention::tombstone::{RemovalReason, TOMBSTONE_NAME};
    use solstone_core_retention::{Target, door};

    let stream_dir = |day: &str| journal.join("chronicle").join(day).join("import.strava");
    let gone = |piece: &strava::PlannedTilePublication| {
        std::fs::read_dir(stream_dir(&piece.day).join(&piece.segment))
            .map(|entries| {
                let names: Vec<_> = entries
                    .filter_map(|entry| entry.ok().map(|e| e.file_name()))
                    .collect();
                names.len() == 1 && names[0] == TOMBSTONE_NAME
            })
            .unwrap_or(false)
    };
    let targets: Vec<Target> = pieces
        .iter()
        .map(|piece| Target {
            day: piece.day.clone(),
            stream: "import.strava".to_owned(),
            dir: piece.segment.clone(),
        })
        .collect();
    let outcome = door::remove_segments(
        journal,
        &targets,
        &solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
        RemovalReason::ImportRunRelease,
        &format!("strava-repair:{import_id}"),
    );
    // A failed search update does not undo the removal; the chronicle is authoritative.
    let _ = door::notify_index(
        &solstone_core_indexer_store::RetentionIndex::new(journal),
        &outcome,
    );
    if outcome.halted.is_some() || !pieces.iter().all(gone) {
        return Err(solstone_core_cli_copy::text(
            "journal.cli.importer.registry.strava.release.failed",
        ));
    }
    Ok(())
}

/// A Strava tile as an import publishes it.
fn strava_tile_created(day: &str, segment: &str) -> solstone_core_import::text::TextCreated {
    solstone_core_import::text::TextCreated {
        day: day.to_owned(),
        segment: segment.to_owned(),
        stream: "import.strava".to_owned(),
        hints: save::stream_hints(RegistrySource::Strava),
        path: PathBuf::from(format!(
            "chronicle/{day}/import.strava/{segment}/workout.json"
        )),
    }
}

pub(crate) fn run_strava(
    dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
) -> CliRun {
    let media = dispatch.media.clone();
    let requested_id = dispatch.timestamp.clone();
    let run = run_strava_internal(dispatch, journal, selected, None);
    {
        discard_uploaded_download(journal, Path::new(&media));
        let import_id = selected.as_deref().unwrap_or(&requested_id);
        if journal.join("imports").join(import_id).exists()
            && let Err(error) = solstone_core_import::snapshot::discard_download(journal, import_id)
        {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.strava.discard.failed",
                    [("error", &error)],
                )
            ));
        }
    }
    run
}

/// Remove a journal ZIP uploaded through the import page once its merge is
/// recorded: every recording in it is in the journal, or was already. The page
/// merges from a copy it made for the preview, so the upload and every such copy
/// go. One with something the merge left out stays.
fn discard_merged_zip(journal: &Path, dispatch: &RegistryDispatch, outcome: &ArchiveMergeResult) {
    if outcome.merge_summary.left_something_out() {
        return;
    }
    discard_uploaded_download(journal, &dispatch.media);
    if let Err(error) =
        solstone_core_import::snapshot::discard_download(journal, &dispatch.timestamp)
    {
        log::warn!("import: a merged ZIP's upload couldn't be removed: {error}");
    }
}

/// Remove an upload the journal has no more use for: a Strava download, of which
/// only the workout list is ever read, once its run ends, and a journal ZIP once
/// it is merged. The import page stages both under the journal's `imports/`. A
/// file the owner pointed the command at anywhere else is left alone.
fn discard_uploaded_download(journal: &Path, media: &Path) {
    let (Ok(imports), Ok(media)) = (journal.join("imports").canonicalize(), media.canonicalize())
    else {
        return;
    };
    if media.starts_with(&imports)
        && media.is_file()
        && let Err(error) = std::fs::remove_file(&media)
    {
        log::warn!("import: an uploaded file that is done with couldn't be removed: {error}");
    }
}

#[cfg(test)]
#[derive(Default)]
pub struct StravaRunHook<'a> {
    pub fault: Option<&'a strava::ReadFault>,
    pub after_lock: Option<&'a (dyn Fn(&Path) + 'a)>,
    pub before_apply: Option<&'a (dyn Fn(&Path) + 'a)>,
    pub lock_timeout: Option<std::time::Duration>,
    pub stop_before_finish: bool,
    /// The model that reads workouts' words, in place of the journal's own.
    pub(crate) names_model: Option<&'a dyn crate::strava_names::NamesModel>,
}

#[cfg(test)]
pub fn run_strava_hooked(
    dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    hook: Option<&StravaRunHook<'_>>,
) -> CliRun {
    run_strava_internal(dispatch, journal, selected, hook)
}

fn run_strava_internal(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    selected: &mut Option<String>,
    #[cfg(test)] hook: Option<&StravaRunHook<'_>>,
    #[cfg(not(test))] _hook: Option<()>,
) -> CliRun {
    let source = dispatch.source;
    let name = source.name();

    // 1. read_zone_record
    let pre_lock_zone = match strava::read_zone_record(journal) {
        Ok(z) => z,
        Err(e) => return source_failed(name, &e),
    };

    // 2. read_workouts at DEFAULT_LIST_CAP
    let workouts = match strava::read_workouts(&dispatch.media, strava::DEFAULT_LIST_CAP) {
        Ok(w) => w,
        Err(e) => return source_failed(name, &e),
    };

    #[cfg(test)]
    let fault = hook.and_then(|h| h.fault);
    #[cfg(not(test))]
    let fault = None;

    // 3. place as fail-fast
    match strava::place(journal, &workouts.workouts, pre_lock_zone, fault) {
        Ok(_) => {}
        Err(e) => return source_failed(name, &e),
    };

    // 4. dry_run

    // 5. Ignore dispatch.force. No same-file skip.

    // 6. hold_lock
    #[cfg(test)]
    let lock_timeout = hook
        .and_then(|h| h.lock_timeout)
        .unwrap_or(DEFAULT_LOCK_TIMEOUT);
    #[cfg(not(test))]
    let lock_timeout = DEFAULT_LOCK_TIMEOUT;

    let _source_lock = match hold_lock(
        journal.join("imports/.strava"),
        LockOptions {
            timeout: lock_timeout,
            mode: Some(0o600),
            ..LockOptions::default()
        },
    ) {
        Ok(lock) => lock,
        Err(_) => return source_failed(name, &"strava_lock_unavailable"),
    };
    // Nothing of Strava is written while a delete or recovery of a Strava import
    // or workout is part way: what that moves must not meet this run's tiles.
    if let Some(words) = solstone_core_import::body_trash::source_trash_held(journal, "strava", "")
    {
        return source_failed(name, &words);
    }

    #[cfg(test)]
    if let Some(after_lock) = hook.and_then(|h| h.after_lock) {
        after_lock(journal);
    }

    // 7. Re-read the zone record & place again
    let post_lock_zone = match strava::read_zone_record(journal) {
        Ok(z) => z,
        Err(_) => return source_failed(name, &"strava_zone_unrecognised"),
    };
    let placement = match strava::place(journal, &workouts.workouts, post_lock_zone.clone(), fault)
    {
        Ok(p) => p,
        Err(e) => return source_failed(name, &e),
    };

    // 7b. The facet: a muted or missing one the owner chose refuses the run
    // before anything is written.
    let run_facet = match crate::strava_filing::run_facet(journal, &dispatch.facet) {
        Ok(facet) => facet,
        Err(error) => return source_failed(name, &error),
    };
    let legacy_matches = crate::strava_convert::legacy_matches(journal);

    // 8. claim_dispatch_id, refuse_if_live_running, admit_running_attempt
    if let Err(error) = claim_dispatch_id(journal, &mut dispatch, selected) {
        return source_failed(name, &error);
    }
    if let Some(refused) = refuse_if_live_running(journal, &dispatch.timestamp, source) {
        return refused;
    }

    let import_id = dispatch.timestamp.as_str();
    let generation = match solstone_core_import::admit_running_attempt(
        journal,
        import_id,
        now_ms(),
        Some("strava"),
    ) {
        Ok(facts) => facts.generation,
        Err(error) => return source_failed(name, &error),
    };

    let finish = |input| finish_import_attempt(journal, import_id, generation, name, input);

    // 9. create_zone_record if absent
    if post_lock_zone.is_none()
        && let Err(error) = strava::create_zone_record(journal, &placement.zone)
    {
        let _ = finish(ImportTerminalInput::Failed(&[]));
        return source_failed(name, &error);
    }

    // 9b. Release workouts an earlier version placed at the wrong time
    if !placement.release.is_empty()
        && let Err(detail) = release_misplaced_strava_pieces(journal, &placement.release, import_id)
    {
        let _ = finish(ImportTerminalInput::Failed(&[]));
        return source_failed(name, &detail);
    }

    // 10. before_apply callback
    #[cfg(test)]
    if let Some(before_apply) = hook.and_then(|h| h.before_apply) {
        before_apply(journal);
    }

    // 11. apply, then write_rendered
    let rendered = strava::apply(&placement, import_id);
    let written = save::write_rendered(journal, Some(import_id), &rendered);

    // 12. Write error / reconciliation
    let written_keys: HashSet<(String, String)> = written
        .created
        .iter()
        .map(|file| (file.day.clone(), file.segment.clone()))
        .collect();
    let skipped_keys: HashSet<(String, String)> = written.skipped_deleted.iter().cloned().collect();
    let (corrected_counts, planned_publish) = strava::reconcile_written(
        &placement,
        &written_keys,
        &skipped_keys,
        written.error.is_some(),
    );

    let mut publish_slice: Vec<solstone_core_import::text::TextCreated> = Vec::new();
    for p in planned_publish {
        if let Some(c) = written
            .created
            .iter()
            .find(|c| c.day == p.day && c.segment == p.segment)
        {
            publish_slice.push(c.clone());
        } else {
            publish_slice.push(strava_tile_created(&p.day, &p.segment));
        }
    }

    if let Some(save_error) = written.error {
        let _ = finish(ImportTerminalInput::Failed(&publish_slice));
        let count_line = strava::format_count_summary(&corrected_counts);
        return failure(format!(
            "{}{count_line}\n",
            source_failed_text(name, &save_error)
        ));
    }

    // 12b. The facet, before any record: every live tile of the download's
    // workouts takes the chosen one, and each tile that changed is published
    // again so search files it there. A tile is listed as owing that before
    // its facet is written, and taken off once this import is complete, so a
    // run stopped in between leaves it for the next import to publish.
    let is_written = |day: &str, segment: &str| {
        let key = (day.to_owned(), segment.to_owned());
        written_keys.contains(&key) && !skipped_keys.contains(&key)
    };
    let live = crate::strava_filing::live_tiles(journal, &placement, &is_written);
    if let Err(error) = crate::strava_filing::validate_assignments(journal, &live) {
        let _ = finish(ImportTerminalInput::Failed(&publish_slice));
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::display(
                "journal.cli.importer.registry.strava.filing.failed",
                [("source", &name), ("error", &error)],
            )
        ));
    }
    // Records an earlier reading filed become code records first, and every
    // record of a workout in the download goes where its workout now is. Only
    // the owner's answer for this import moves one to another facet.
    let owner_chose = (run_facet.basis == crate::strava_filing::FacetBasis::Chosen)
        .then_some(run_facet.facet.as_deref())
        .flatten();
    let download = live
        .keys()
        .map(ToString::to_string)
        .collect::<BTreeSet<_>>();
    // Counted again now the lock is held. A run never moves more than the
    // owner was shown.
    let would_move = owner_chose.map_or_else(Vec::new, |facet| {
        crate::strava_convert::listed_moves_with_matches(
            journal,
            &download,
            facet,
            Some(&legacy_matches),
        )
    });
    let listed_over = dispatch
        .listed_moves_shown
        .map(|shown| (shown, would_move.len()))
        .filter(|(shown, count)| count > shown);
    let owner_chose = owner_chose.filter(|_| listed_over.is_none());
    let mut conversion = crate::strava_convert::convert_held_with_matches(
        journal,
        &_source_lock,
        crate::strava_convert::ConversionScope {
            chosen: owner_chose.map(|facet| (&download, facet)),
            publishes_tiles: false,
        },
        jiff::Timestamp::now(),
        &legacy_matches,
    );
    let held_back = crate::strava_convert::relocate_download(journal, &live, owner_chose);
    conversion.moves_open = solstone_core_facets::open_body_moves(journal)
        .map_or(1, |open| u64::try_from(open.len()).unwrap_or(u64::MAX));
    let mut list_refiles = |tiles: &[(String, String)]| {
        solstone_core_import::strava_refile::add_strava_refiles(journal, tiles, &_source_lock)
    };
    let filing = match crate::strava_filing::file_strava_workouts(
        journal,
        &live,
        run_facet.facet.as_deref(),
        owner_chose.is_some(),
        &mut list_refiles,
        &legacy_matches,
    ) {
        Ok(filing) => filing,
        Err(error) => {
            let _ = finish(ImportTerminalInput::Failed(&publish_slice));
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.strava.filing.failed",
                    [("source", &name), ("error", &error)],
                )
            ));
        }
    };
    // Tiles an earlier run refiled but was stopped before publishing, while
    // they're still live.
    let earlier_refiles =
        match solstone_core_import::strava_refile::read_strava_refiles(journal, &_source_lock) {
            Ok(listed) => listed,
            Err(error) => {
                log::warn!("{name} import {import_id}: refiled tiles unreadable: {error}");
                BTreeSet::new()
            }
        };
    for (day, segment) in filing.refiled_tiles.iter().chain(&earlier_refiles) {
        let dir = journal
            .join("chronicle")
            .join(day)
            .join(solstone_core_format::content::strava_body::STRAVA_STREAM)
            .join(segment);
        if !dir.join(crate::body_activity::TOMBSTONE).exists()
            && dir
                .join(solstone_core_format::content::strava_body::STRAVA_TILE_FILE)
                .is_file()
            && !publish_slice
                .iter()
                .any(|created| created.day == *day && created.segment == *segment)
        {
            publish_slice.push(strava_tile_created(day, segment));
        }
    }

    // 12c. Each new workout's activity record, on every day the download's
    // workouts are on, still under the Strava lock, and before the import is
    // marked complete, so a run stopped between the two leaves the import
    // unfinished rather than complete with workouts missing their records.
    // The record writer only adds what's missing, so the next import of the
    // download finishes the job. A failure is counted and leaves the import
    // as it is.
    let now = jiff::Timestamp::now();
    let mut days: Vec<&str> = live
        .values()
        .flat_map(|(_, tiles)| tiles.iter().map(|tile| tile.day.as_str()))
        .collect();
    days.sort_unstable();
    days.dedup();
    let mut records = crate::body_activity::RecordCounts::default();
    for day in days {
        let counts = crate::body_activity::write_strava_records_with_matches(
            journal,
            day,
            now,
            &held_back,
            &legacy_matches,
        );
        records.written += counts.written;
        records.refreshed += counts.refreshed;
        records.no_facet += counts.no_facet;
        records.sensed += counts.sensed;
        records.refused.extend(counts.refused);
    }
    for (facet, error) in &records.refused {
        log::warn!("{name} import {import_id}: an activity in {facet} wasn't added: {error}");
    }

    // 13. stop_before_finish
    #[cfg(test)]
    if hook.map(|h| h.stop_before_finish).unwrap_or(false) {
        return success(String::new());
    }

    // 14. No write error: manifest
    let source_hash = match solstone_core_import::hash_source(&dispatch.media) {
        Ok(hash) => hash,
        Err(error) => {
            let _ = finish(ImportTerminalInput::Failed(&[]));
            return source_failed(name, &error);
        }
    };

    let mut days_affected: Vec<String> = placement
        .tiles
        .iter()
        .filter_map(|t| match t {
            strava::TileAction::Created { day, segment, .. } => {
                let key = (day.clone(), segment.clone());
                if written_keys.contains(&key) && !skipped_keys.contains(&key) {
                    Some(day.clone())
                } else {
                    None
                }
            }
            _ => None,
        })
        .collect();
    days_affected.sort();
    days_affected.dedup();

    let manifest_res =
        solstone_core_import::write_manifest(&solstone_core_import::ManifestWriteRequest {
            journal_root: journal,
            import_id,
            source_type: "strava",
            source_hash: &source_hash,
            entry_count: corrected_counts.new_workouts as u64,
            days_affected: &days_affected,
            files_created: &[],
            imported_via: "native",
            link_id: None,
            observer_handle: None,
            raw_retention: Some(STRAVA_RAW_RETENTION),
            span: None,
        });
    if let Err(error) = manifest_res {
        let _ = finish(ImportTerminalInput::Failed(&publish_slice));
        return source_failed(name, &error);
    }

    // 15. finish Success
    match finish(ImportTerminalInput::Success(&publish_slice)) {
        Ok(ImportFinish::Applied) => {}
        Ok(ImportFinish::Stale) => {
            return failure(format!(
                "{}\n",
                solstone_core_cli_copy::display(
                    "journal.cli.importer.registry.attempt.superseded",
                    [
                        ("source", &name),
                        ("import_id", &import_id),
                        ("generation", &generation),
                    ],
                )
            ));
        }
        Err(error) => return source_failed(name, &error),
    }

    let projection = solstone_core_import::project_import_result(journal, import_id);
    if projection.status != solstone_core_import::ProjectionStatus::Success {
        return failure(format!(
            "{}\n",
            solstone_core_cli_copy::display(
                "journal.cli.importer.registry.unconfirmed",
                [("source", &name)],
            )
        ));
    }
    // Published: the refiled tiles no longer owe it.
    let published_refiles = filing
        .refiled_tiles
        .iter()
        .cloned()
        .chain(earlier_refiles)
        .collect::<BTreeSet<_>>();
    if let Err(error) = solstone_core_import::strava_refile::remove_strava_refiles(
        journal,
        &published_refiles,
        &_source_lock,
    ) {
        log::warn!("{name} import {import_id}: refiled tiles not taken off: {error}");
    }

    // 16. The people and gear in the workouts' own words, once the Strava lock
    // is released: model calls hold no lock, and each store write takes it.
    let listed_moved = owner_chose.and_then(|facet| {
        crate::strava_convert::listed_moved_now(journal, &would_move, facet, &held_back)
    });
    drop(_source_lock);
    #[cfg(test)]
    let names = crate::strava_names::record_strava_names(
        journal,
        hook.and_then(|h| h.names_model)
            .unwrap_or(&crate::strava_names::SiblingNamesModel),
        &jiff::Timestamp::now,
    );
    #[cfg(not(test))]
    let names = crate::strava_names::record_strava_names(
        journal,
        &crate::strava_names::SiblingNamesModel,
        &jiff::Timestamp::now,
    );

    let run_summary = crate::strava_summary::StravaRunSummary {
        conversion,
        listed_moved,
        listed_over,
        new_workouts: corrected_counts.new_workouts as u64,
        updated_workouts: corrected_counts.present_updated as u64,
        replaced_workouts: corrected_counts.replaced_workouts as u64,
        facet_title: run_facet.facet.as_deref().and_then(|facet| {
            solstone_core_facets::read_facet_declaration(journal, facet)
                .ok()
                .flatten()
                .map(|declaration| declaration.title)
        }),
        facet: run_facet,
        filing,
        records,
        names,
    };
    let summary_path = journal.join("imports").join(import_id).join("summary.md");
    let summary_doc = run_summary.document();
    let _ = solstone_core_format::stored_markdown::remove_display_receipt(&summary_path);
    match solstone_core_journal_io::atomic_replace(
        &summary_path,
        summary_doc.as_bytes(),
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
    ) {
        Ok(_) => {
            if let Err(error) = summary_doc.save_display_receipt_private(&summary_path) {
                log::warn!(
                    "{name} import {import_id}: its summary display receipt wasn't written: {error}"
                );
            }
            if let Err(error) = solstone_core_indexer_store::todo::enqueue_path(
                journal,
                Path::new(&format!("imports/{import_id}/summary.md")),
            ) {
                log::warn!(
                    "{name} import {import_id}: its summary wasn't queued for search: {error}"
                );
            }
        }
        Err(error) => {
            log::warn!("{name} import {import_id}: its summary wasn't written: {error}");
        }
    }

    let mut summary = strava::format_count_summary(&corrected_counts);
    summary.push(' ');
    summary.push_str(&run_summary.count_keys());
    let owner_z = solstone_core_journal_config::owner_zone(journal);
    if placement.zone.iana_name() != owner_z.iana_name() {
        summary.push_str(&format!(
            " zone={}",
            placement.zone.iana_name().unwrap_or_default()
        ));
    }

    let result = ImportResult {
        entries_written: corrected_counts.new_workouts as u64,
        entities_seeded: 0,
        files_created: vec![],
        errors: Vec::new(),
        summary,
        hard_failures: Vec::new(),
        segments: None,
        date_range: projection.date_range,
        merge_summary: None,
        principal_collision: None,
        merge_log_path: None,
        merge_staging_path: None,
        raw_retention: Some(STRAVA_RAW_RETENTION.to_owned()),
    };
    render_result(source, result)
}

#[cfg(test)]
struct FailingPdf(String);

#[cfg(test)]
impl document::PdfWorker for FailingPdf {
    fn prepare(&self) -> Result<(), String> {
        Err(self.0.clone())
    }

    fn execute(
        &self,
        _request: &document::PdfWorkerRequest,
    ) -> Result<document::PdfPayload, document::WorkerFailure> {
        Err(document::WorkerFailure::Process {
            exit_code: Some(1),
            error: self.0.clone(),
            detail: None,
        })
    }
}

#[cfg(test)]
struct FailingModel(String);

#[cfg(test)]
impl document::DocumentModelClient for FailingModel {
    fn prepare(&self) -> Result<(), String> {
        Err(self.0.clone())
    }

    fn execute(
        &self,
        _request: &solstone_core_generate::GenerateRequest,
    ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError> {
        Err(solstone_core_generate::ClientError::Resolve(self.0.clone()))
    }
}

#[cfg(test)]
enum OwnedPdf {
    #[cfg(not(windows))]
    Ready(document::SystemPdfWorker),
    #[cfg(windows)]
    Ready(document::WindowsPdfWorker),
    Missing(FailingPdf),
}

#[cfg(test)]
impl document::PdfWorker for OwnedPdf {
    fn prepare(&self) -> Result<(), String> {
        match self {
            Self::Ready(worker) => worker.prepare(),
            Self::Missing(worker) => worker.prepare(),
        }
    }

    fn execute(
        &self,
        request: &document::PdfWorkerRequest,
    ) -> Result<document::PdfPayload, document::WorkerFailure> {
        match self {
            Self::Ready(worker) => worker.execute(request),
            Self::Missing(worker) => worker.execute(request),
        }
    }
}

#[cfg(test)]
enum OwnedModel {
    Ready(Box<document::SystemDocumentModelClient>),
    Missing(FailingModel),
}

#[cfg(test)]
impl document::DocumentModelClient for OwnedModel {
    fn prepare(&self) -> Result<(), String> {
        match self {
            Self::Ready(model) => model.prepare(),
            Self::Missing(model) => model.prepare(),
        }
    }

    fn execute(
        &self,
        request: &solstone_core_generate::GenerateRequest,
    ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError> {
        match self {
            Self::Ready(model) => model.execute(request),
            Self::Missing(model) => model.execute(request),
        }
    }

    fn finish(&self) {
        if let Self::Ready(model) = self {
            model.finish();
        }
    }
}

#[cfg(test)]
fn owned_pdf() -> OwnedPdf {
    #[cfg(windows)]
    {
        match document::WindowsPdfWorker::from_verified_package(PDF_WORKER_TIMEOUT) {
            Ok(worker) => OwnedPdf::Ready(worker),
            Err(error) => OwnedPdf::Missing(FailingPdf(error.to_string())),
        }
    }
    #[cfg(not(windows))]
    {
        match pdf_worker_sibling() {
            Ok(path) => OwnedPdf::Ready(document::SystemPdfWorker::new(path, PDF_WORKER_TIMEOUT)),
            Err(error) => OwnedPdf::Missing(FailingPdf(error)),
        }
    }
}

#[cfg(test)]
fn owned_model() -> OwnedModel {
    match solstone_core_generate::OneShotClient::sibling() {
        Ok(client) => OwnedModel::Ready(Box::new(document::SystemDocumentModelClient::new(client))),
        Err(error) => OwnedModel::Missing(FailingModel(error.to_string())),
    }
}

#[cfg(test)]
pub fn run_bound(dispatch: RegistryDispatch, journal: &Path) -> (CliRun, Option<String>) {
    let reindex = IndexScan {
        journal: journal.to_path_buf(),
    };
    match dispatch.source {
        RegistrySource::Document => {
            let pdf = owned_pdf();
            let model = owned_model();
            let image = solstone_core_import_sources::NullWireClient;
            let seams = SourceSeams {
                pdf: &pdf,
                model: &model,
                image: &image,
                reindex: &reindex,
            };
            run_with_seams(dispatch, journal, &seams)
        }
        RegistrySource::Image
        | RegistrySource::GoogleTakeout
        | RegistrySource::Facebook
        | RegistrySource::Instagram
        | RegistrySource::Linkedin
        | RegistrySource::Telegram
        | RegistrySource::Whatsapp
        | RegistrySource::Mem
        | RegistrySource::OldBlogs => {
            let pdf = solstone_core_import_sources::NullPdfWorker;
            let model = solstone_core_import_sources::NullDocumentModelClient;
            let image = image::SystemWireClient;
            let seams = SourceSeams {
                pdf: &pdf,
                model: &model,
                image: &image,
                reindex: &reindex,
            };
            // The encrypted download's tests run while it is held.
            if dispatch.source == RegistrySource::Facebook {
                return run_social(dispatch, journal, &seams, true);
            }
            run_with_seams(dispatch, journal, &seams)
        }
        _ => {
            let pdf = solstone_core_import_sources::NullPdfWorker;
            let model = solstone_core_import_sources::NullDocumentModelClient;
            let image = solstone_core_import_sources::NullWireClient;
            let seams = SourceSeams {
                pdf: &pdf,
                model: &model,
                image: &image,
                reindex: &reindex,
            };
            run_with_seams(dispatch, journal, &seams)
        }
    }
}

#[cfg(test)]
#[path = "strava_run_tests.rs"]
mod strava_run_tests;

#[cfg(test)]
#[path = "evernote_run_tests.rs"]
mod evernote_run_tests;

#[cfg(test)]
#[path = "apple_notes_run_tests.rs"]
mod apple_notes_run_tests;

#[cfg(test)]
#[path = "facebook_run_tests.rs"]
mod facebook_run_tests;

#[cfg(test)]
#[path = "linkedin_run_tests.rs"]
mod linkedin_run_tests;
#[cfg(test)]
#[path = "whatsapp_run_tests.rs"]
mod whatsapp_run_tests;

#[cfg(test)]
#[path = "telegram_run_tests.rs"]
mod telegram_run_tests;

#[cfg(test)]
#[path = "mem_run_tests.rs"]
mod mem_run_tests;

#[cfg(test)]
#[path = "old_blogs_run_tests.rs"]
mod old_blogs_run_tests;

#[cfg(test)]
#[path = "apple_journal_run_tests.rs"]
mod apple_journal_run_tests;

#[cfg(test)]
#[path = "daylio_run_tests.rs"]
mod daylio_run_tests;

#[cfg(test)]
mod tests {
    use std::fs;

    use solstone_core_journal_io::{HealthMarkerKind, HealthMarkerState, read_health_marker};

    use super::*;

    const TINY_PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    fn image_dispatch(image_path: &Path, timestamp: &str) -> RegistryDispatch {
        RegistryDispatch {
            source: RegistrySource::Image,
            media: image_path.to_path_buf(),
            timestamp: timestamp.to_owned(),
            dry_run: false,
            json: false,
            force: false,
            owner_timestamp: Some(timestamp.to_owned()),
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        }
    }

    fn image_time(timestamp: &str) -> (String, String) {
        (timestamp[..8].to_owned(), format!("{}_0", &timestamp[9..]))
    }

    #[test]
    fn an_embedded_file_is_held_under_its_own_name_on_every_platform() {
        let stem = |name: &str| {
            let held = held_file_name(name);
            assert!(Path::new(&held).extension().is_some(), "{held}");
            Path::new(&held)
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        };
        assert_eq!(stem("Resources/PHOTO-42.png"), "PHOTO-42");
        assert_eq!(stem("scans\\page.pdf"), "page");
        assert_eq!(stem("scans/"), "scans");
        assert_eq!(stem("notes"), "notes");
        assert_eq!(stem("10:30 <draft>?.jpg"), "10_30 _draft__");
        assert_eq!(stem("con.png"), "_con");
        assert_eq!(stem("LPT1.jpg"), "_LPT1");
        assert_eq!(stem("Concert.jpg"), "Concert");
        assert_eq!(stem("a€.jpg"), "a€");
        assert_eq!(stem("  "), "_");

        let long = format!("{}.png", "é".repeat(150));
        let held = held_file_name(&long);
        assert!(held.len() <= HELD_NAME_MAX_BYTES && held.ends_with(".png"));
        assert!(held.starts_with("éé"));

        let mut kept = Vec::new();
        for name in [long.as_str(), "", "nul.png"] {
            let path = hold_bytes(&mut kept, name, b"bytes").unwrap();
            assert_eq!(fs::read(&path).unwrap(), b"bytes", "{name:?}");
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            assert!(!file.starts_with(".tmp"), "{file}");
        }
    }

    #[test]
    fn image_publication_advances_stream_and_dirties_the_day_before_success() {
        let journal = tempfile::tempdir().unwrap();
        let img = journal.path().join("sample.png");
        fs::write(&img, TINY_PNG).unwrap();
        let (day, seg) = image_time("20260809_090000");
        let dispatch = image_dispatch(&img, "20260809_090000");

        let run = run(dispatch, journal.path());
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stdout.contains("imported 1 image"));
        assert!(
            journal
                .path()
                .join("chronicle")
                .join(&day)
                .join("import.image")
                .join(&seg)
                .join("stream.json")
                .is_file()
        );
        assert!(matches!(
            read_health_marker(journal.path(), &day, HealthMarkerKind::Stream).unwrap(),
            // Touched when the original is installed and again by publication.
            HealthMarkerState::Versioned { marker, .. } if marker.generation == 2
        ));
    }

    #[test]
    fn image_stream_publication_failure_is_terminal_and_recorded() {
        let journal = tempfile::tempdir().unwrap();
        let img = journal.path().join("sample.png");
        fs::write(&img, TINY_PNG).unwrap();
        let (day, seg) = image_time("20260809_090000");
        fs::create_dir_all(
            journal
                .path()
                .join("chronicle")
                .join(&day)
                .join("import.image")
                .join(&seg)
                .join("stream.json"),
        )
        .unwrap();
        fs::write(
            journal
                .path()
                .join("chronicle")
                .join(&day)
                .join("import.image")
                .join(&seg)
                .join("original.png"),
            TINY_PNG,
        )
        .unwrap();

        let dispatch = image_dispatch(&img, "20260809_090000");
        let run = run(dispatch, journal.path());

        assert_ne!(run.exit_code, 0);
        assert!(run.stderr.contains("image import failed:"));
        assert!(run.stderr.contains("publication failed"), "{}", run.stderr);
        let record: serde_json::Value = serde_json::from_slice(
            &fs::read(journal.path().join("imports/20260809_090000/imported.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(record["status"], "failure");
        assert_eq!(
            record["segments"][0]["outcome"]["status"],
            "failed_at_marker_write"
        );
    }

    #[test]
    fn image_day_marker_blocked_at_install_is_terminal_and_the_original_stays() {
        let journal = tempfile::tempdir().unwrap();
        let img = journal.path().join("sample.png");
        fs::write(&img, TINY_PNG).unwrap();
        let (day, seg) = image_time("20260809_090000");
        fs::create_dir_all(
            journal
                .path()
                .join("chronicle")
                .join(&day)
                .join("health/stream.updated"),
        )
        .unwrap();

        let dispatch = image_dispatch(&img, "20260809_090000");
        let run = run(dispatch, journal.path());

        // The marker is touched as soon as the original is installed, so a blocked marker
        // stops the import there: typed, terminal, and the owner's original is retained.
        // (A marker that fails later, during publication, is covered by the producer test
        // `a_day_marker_that_fails_at_publication_is_terminal_after_the_content_is_installed`.)
        assert_ne!(run.exit_code, 0);
        assert!(
            run.stderr.contains("image import failed:"),
            "{}",
            run.stderr
        );
        assert!(run.stderr.contains("remains installed"), "{}", run.stderr);
        assert!(
            journal
                .path()
                .join("chronicle")
                .join(&day)
                .join("import.image")
                .join(&seg)
                .join("original.png")
                .is_file()
        );
    }

    #[test]
    fn image_publication_lifecycle_success() {
        let journal = tempfile::tempdir().unwrap();
        let image_path = journal.path().join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();

        let dispatch = image_dispatch(&image_path, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        let proj = solstone_core_import::project_import_result(journal.path(), "20260809_090000");
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Success);
    }

    #[test]
    fn a_finished_import_is_recorded_once_in_awareness() {
        let journal = tempfile::tempdir().unwrap();
        let image_path = journal.path().join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();
        let run = run(
            image_dispatch(&image_path, "20260809_090000"),
            journal.path(),
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        let now = solstone_core_time::parse_rfc3339("2026-08-09T19:30:00-06:00").unwrap();

        // An import that finished before this invocation began is not recorded.
        super::record_finished_import_at(journal.path(), "20260809_090000", u64::MAX, &now)
            .unwrap();
        let imports = solstone_core_facets::load_imports(journal.path()).unwrap();
        assert_ne!(imports["has_imported"], true, "{imports}");

        super::record_finished_import_at(journal.path(), "20260809_090000", 0, &now).unwrap();
        let imports = solstone_core_facets::load_imports(journal.path()).unwrap();
        assert_eq!(imports["has_imported"], true);
        assert_eq!(imports["import_count"], 1);
        assert_eq!(imports["last_completed"], "20260809T19:30:00");
        assert!(
            imports["last_result_summary"]
                .as_str()
                .is_some_and(|summary| summary.ends_with("Image")),
            "{imports}"
        );
        assert!(journal.path().join("awareness/20260809.jsonl").is_file());
    }

    #[test]
    fn image_cli_refuses_a_live_running_attempt() {
        let journal = tempfile::tempdir().unwrap();
        let image_path = journal.path().join("test.png");
        fs::write(&image_path, TINY_PNG).unwrap();
        let requested = solstone_core_import::validate_timestamp("20260809_090000").unwrap();
        let bound =
            solstone_core_import::bind_import_record(journal.path(), &requested, Some(&image_path))
                .unwrap();
        assert_eq!(bound.import_id, requested);
        let now_ms = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let facts = solstone_core_import::admit_running_attempt(
            journal.path(),
            "20260809_090000",
            now_ms,
            Some("image"),
        )
        .unwrap();
        assert_eq!(facts.generation, 1);
        assert_eq!(facts.state, solstone_core_import::AttemptState::Running);

        let dispatch = image_dispatch(&image_path, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_ne!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stderr.contains("image import failed:"));
        assert!(run.stderr.contains("already running"), "{}", run.stderr);

        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let after = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(after.generation, 1);
        assert_eq!(after.state, solstone_core_import::AttemptState::Running);
    }

    const OTHER_PNG: &[u8] = &[
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 96, 96, 248, 255, 31,
        0, 3, 2, 1, 255, 230, 119, 11, 174, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];

    fn write_utc_zone(journal: &Path) {
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            br#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
    }

    fn set_mtime(path: &Path, modified: std::time::SystemTime) {
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(modified)
            .unwrap();
    }

    fn chronicle_originals(journal: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut found = Vec::new();
        let chronicle = journal.join("chronicle");
        if !chronicle.exists() {
            return found;
        }
        fn walk(dir: &Path, found: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, found);
                } else if path.file_name().and_then(|name| name.to_str()) == Some("original.png") {
                    found.push((path.clone(), fs::read(&path).unwrap()));
                }
            }
        }
        walk(&chronicle, &mut found);
        found.sort_by(|left, right| left.0.cmp(&right.0));
        found
    }

    #[test]
    fn two_same_time_images_keep_separate_records_and_the_source_day() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let modified = std::time::SystemTime::try_from(
            jiff::civil::date(2026, 6, 16)
                .at(12, 0, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp(),
        )
        .unwrap();
        let first = journal.path().join("first.png");
        let second = journal.path().join("second.png");
        fs::write(&first, TINY_PNG).unwrap();
        fs::write(&second, OTHER_PNG).unwrap();
        set_mtime(&first, modified);
        set_mtime(&second, modified);
        let stamp = "20260616_120000";

        let (first_run, first_id) = run_bound(image_dispatch(&first, stamp), journal.path());
        assert_eq!(first_run.exit_code, 0, "{}", first_run.stderr);
        assert_eq!(first_id.as_deref(), Some(stamp));
        let (second_run, second_id) = run_bound(image_dispatch(&second, stamp), journal.path());
        assert_eq!(second_run.exit_code, 0, "{}", second_run.stderr);
        assert_eq!(second_id.as_deref(), Some("20260616_120001"));

        for id in [stamp, "20260616_120001"] {
            let projection = solstone_core_import::project_import_result(journal.path(), id);
            assert_eq!(
                projection.status,
                solstone_core_import::ProjectionStatus::Success,
                "{id} {projection:?}"
            );
            let metadata = solstone_core_import::read_import_metadata(journal.path(), id).unwrap();
            assert_eq!(metadata["source_timestamp"], stamp);
            assert_eq!(metadata["import_id"], id);
        }
        let photos = chronicle_originals(journal.path());
        assert_eq!(photos.len(), 2, "{photos:?}");
        assert_eq!(photos[0].1, TINY_PNG);
        assert_eq!(photos[1].1, OTHER_PNG);
        assert!(
            photos[0]
                .0
                .ends_with("chronicle/20260616/import.image/120000_0/original.png"),
            "{}",
            photos[0].0.display()
        );
        assert!(
            photos[1]
                .0
                .ends_with("chronicle/20260616/import.image/120001_0/original.png"),
            "{}",
            photos[1].0.display()
        );
        assert!(!journal.path().join("chronicle/20260617").exists());

        let (again, again_id) = run_bound(image_dispatch(&first, stamp), journal.path());
        assert_eq!(again.exit_code, 0, "{}", again.stderr);
        assert_eq!(again_id.as_deref(), Some(stamp));
        assert_eq!(chronicle_originals(journal.path())[0].1, TINY_PNG);
        assert_eq!(
            solstone_core_import::read_import_metadata(journal.path(), stamp).unwrap()["source_hash"],
            solstone_core_import::hash_source(&first).unwrap().as_str()
        );
        assert!(!journal.path().join("imports/20260616_120002").exists());

        let preview_path = journal.path().join("preview.png");
        fs::write(&preview_path, OTHER_PNG).unwrap();
        let mut preview = image_dispatch(&preview_path, stamp);
        preview.dry_run = true;
        let (preview_run, preview_id) = run_bound(preview, journal.path());
        assert_eq!(preview_run.exit_code, 0, "{}", preview_run.stderr);
        assert!(preview_id.is_none());
        assert!(!journal.path().join("imports/20260616_120002").exists());
    }

    fn write_test_archive(dir: &Path, name: &str, members: &[(&str, &[u8])]) -> PathBuf {
        let archive = dir.join(name);
        let mut writer = zip::ZipWriter::new(fs::File::create(&archive).unwrap());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, bytes) in members {
            use std::io::Write;
            writer.start_file(*name, options).unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap();
        archive
    }

    fn archive_dispatch(archive_path: &Path, timestamp: &str) -> RegistryDispatch {
        RegistryDispatch {
            source: RegistrySource::JournalArchive,
            media: archive_path.to_path_buf(),
            timestamp: timestamp.to_owned(),
            dry_run: false,
            json: false,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        }
    }

    fn journal_family_snapshot(root: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
        journal_family_snapshot_except(root, None)
    }

    fn journal_family_snapshot_except(
        root: &Path,
        attempt: Option<&str>,
    ) -> std::collections::BTreeMap<String, Vec<u8>> {
        let mut snapshot = std::collections::BTreeMap::new();
        // Merge evidence is operational state, not a mutation of target content.
        let mut excluded = vec![root.join("imports").join("archive-merge-work")];
        if let Some(attempt) = attempt {
            excluded.push(root.join("imports").join(attempt));
        }
        for family in ["chronicle", "entities", "facets", "imports"] {
            let path = root.join(family);
            if !path.exists() {
                continue;
            }
            fn walk(dir: &Path, files: &mut Vec<PathBuf>, excluded: &[PathBuf]) {
                if let Ok(entries) = fs::read_dir(dir) {
                    for entry in entries.filter_map(Result::ok) {
                        let path = entry.path();
                        if excluded.iter().any(|excluded| path.starts_with(excluded)) {
                            continue;
                        }
                        if path.is_dir() {
                            walk(&path, files, excluded);
                        } else if path.is_file() {
                            files.push(path);
                        }
                    }
                }
            }
            let mut files = Vec::new();
            walk(&path, &mut files, &excluded);
            for entry in files {
                let relative = entry
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                snapshot.insert(relative, fs::read(entry).unwrap());
            }
        }
        snapshot
    }

    #[test]
    fn archive_dry_run_previews_without_admission() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person"}"#,
            )],
        );
        let mut dispatch = archive_dispatch(&archive, "20260809_090000");
        dispatch.dry_run = true;
        let run = run(dispatch, journal.path());
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stdout.contains("segment"));

        // Confirm no attempt was admitted
        let meta =
            solstone_core_import::read_provenance(journal.path(), "20260809_090000").unwrap();
        assert!(meta.is_none());
    }

    #[test]
    fn archive_invalid_fails_preflight_without_admission() {
        let journal = tempfile::tempdir().unwrap();
        let invalid_archive = journal.path().join("invalid.zip");
        fs::write(&invalid_archive, b"not a zip").unwrap();

        let dispatch = archive_dispatch(&invalid_archive, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_ne!(run.exit_code, 0);
        assert!(run.stderr.contains("journal_archive import failed:"));

        // Confirm no attempt was admitted
        let meta =
            solstone_core_import::read_provenance(journal.path(), "20260809_090000").unwrap();
        assert!(meta.is_none());
    }

    #[test]
    fn archive_success_records_completed_attempt() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[
                (
                    "chronicle/20260809/090000_10/stream.json",
                    b"foreign stream data",
                ),
                (
                    "entities/person/entity.json",
                    br#"{"id":"person","name":"Person","type":"Person"}"#,
                ),
            ],
        );
        let dispatch = archive_dispatch(&archive, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stdout.contains("import complete"), "{}", run.stdout);

        // Confirm completed attempt facts are recorded
        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(facts.generation, 1);
        assert_eq!(facts.state, solstone_core_import::AttemptState::Completed);
        assert!(facts.finished_at_ms.is_some());
        assert!(facts.failure_reason.is_none());

        // Confirm source_hint is journal_archive and recognized by RegistrySource
        assert_eq!(
            meta.get("source_hint"),
            Some(&serde_json::Value::String("journal_archive".into()))
        );
        assert_eq!(
            RegistrySource::from_name("journal_archive"),
            Some(RegistrySource::JournalArchive)
        );

        // Confirm no imported.json was created
        assert!(
            !journal
                .path()
                .join("imports/20260809_090000/imported.json")
                .exists()
        );

        // Confirm foreign stream.json was copied with exact bytes
        assert_eq!(
            fs::read(
                journal
                    .path()
                    .join("chronicle/20260809/090000_10/stream.json")
            )
            .unwrap(),
            b"foreign stream data"
        );

        // Confirm projection projects Success
        let proj = solstone_core_import::project_import_result(journal.path(), "20260809_090000");
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Success);
        assert_eq!(proj.source_type, "journal_archive");
    }

    #[test]
    fn archive_idempotent_second_run_is_completed_success() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person"}"#,
            )],
        );
        let dispatch1 = archive_dispatch(&archive, "20260809_090000");
        let run1 = run(dispatch1, journal.path());
        assert_eq!(run1.exit_code, 0, "{}", run1.stderr);

        // Second run on same journal
        let dispatch2 = archive_dispatch(&archive, "20260809_090001");
        let run2 = run(dispatch2, journal.path());
        assert_eq!(run2.exit_code, 0, "{}", run2.stderr);
        assert!(
            run2.stdout.to_lowercase().contains("already present"),
            "{}",
            run2.stdout
        );

        let meta2 =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090001").unwrap();
        let facts2 = solstone_core_import::get_attempt_facts(&meta2).unwrap();
        assert_eq!(facts2.generation, 1);
        assert_eq!(facts2.state, solstone_core_import::AttemptState::Completed);

        let proj2 = solstone_core_import::project_import_result(journal.path(), "20260809_090001");
        assert_eq!(
            proj2.status,
            solstone_core_import::ProjectionStatus::Success
        );
    }

    #[test]
    fn archive_cli_refuses_live_running_attempt() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person"}"#,
            )],
        );
        let now_ms = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let facts = solstone_core_import::admit_running_attempt(
            journal.path(),
            "20260809_090000",
            now_ms,
            Some("journal_archive"),
        )
        .unwrap();
        assert_eq!(facts.generation, 1);
        assert_eq!(facts.state, solstone_core_import::AttemptState::Running);

        let dispatch = archive_dispatch(&archive, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_ne!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stderr.contains("journal_archive import failed:"));
        assert!(run.stderr.contains("already running"), "{}", run.stderr);
    }

    #[test]
    fn archive_merge_incomplete_records_unconfirmed() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("entities/person")).unwrap();
        fs::write(
            journal.path().join("entities/person/entity.json"),
            br#"{"id":"person","name":"Person 1","summary":"Diff 1"}"#,
        )
        .unwrap();

        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person 2","summary":"Diff 2"}"#,
            )],
        );

        let dispatch = archive_dispatch(&archive, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_ne!(run.exit_code, 0, "{}", run.stderr);
        assert!(
            run.stderr.contains("journal_archive import incomplete:"),
            "{}",
            run.stderr
        );

        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(facts.generation, 1);
        assert_eq!(facts.state, solstone_core_import::AttemptState::Unconfirmed);
        assert_eq!(
            facts.failure_reason.as_deref(),
            Some(solstone_core_import::IMPORT_UNCONFIRMED_REASON)
        );

        let proj = solstone_core_import::project_import_result(journal.path(), "20260809_090000");
        assert_eq!(
            proj.status,
            solstone_core_import::ProjectionStatus::Unconfirmed
        );
        assert_eq!(proj.error_stage.as_deref(), Some("publication"));
    }

    #[test]
    fn archive_merge_failure_not_mutated_records_failed() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person"}"#,
            )],
        );
        // Put a regular file at `entities` in journal to cause merge to fail with NotMutated
        fs::write(journal.path().join("entities"), b"blocker").unwrap();
        let before_snapshot = journal_family_snapshot(journal.path());

        let dispatch = archive_dispatch(&archive, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_ne!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stderr.contains("journal_archive import failed:"));

        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(facts.generation, 1);
        assert_eq!(facts.state, solstone_core_import::AttemptState::Unconfirmed);
        assert_eq!(
            facts.failure_reason.as_deref(),
            Some(solstone_core_import::IMPORT_FAILED_REASON)
        );

        let proj = solstone_core_import::project_import_result(journal.path(), "20260809_090000");
        assert_eq!(proj.status, solstone_core_import::ProjectionStatus::Failed);
        assert_eq!(proj.error_stage.as_deref(), Some("execution"));

        let after_snapshot = journal_family_snapshot(journal.path());
        assert_eq!(
            after_snapshot
                .into_iter()
                .filter(|(k, _)| !k.starts_with("imports/20260809_090000"))
                .collect::<std::collections::BTreeMap<_, _>>(),
            before_snapshot
        );
    }

    #[test]
    fn archive_merge_failure_may_have_mutated_records_unconfirmed() {
        let journal = tempfile::tempdir().unwrap();
        // Existing foreign stream.json in chronicle
        fs::create_dir_all(journal.path().join("chronicle/20260809/080000_10")).unwrap();
        fs::write(
            journal
                .path()
                .join("chronicle/20260809/080000_10/stream.json"),
            b"foreign stream data",
        )
        .unwrap();
        // Block stream update marker directory after segment publish
        fs::create_dir_all(
            journal
                .path()
                .join("chronicle/20260809/health/stream.updated"),
        )
        .unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[("chronicle/20260809/120000_60/stream.json", b"stream data")],
        );

        let dispatch = archive_dispatch(&archive, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_ne!(run.exit_code, 0, "{}", run.stderr);

        // Copied chronicle/20260809/120000_60/stream.json bytes equal archive member (b"stream data"). Foreign stream unchanged.
        assert_eq!(
            fs::read(
                journal
                    .path()
                    .join("chronicle/20260809/120000_60/stream.json")
            )
            .unwrap(),
            b"stream data"
        );
        assert_eq!(
            fs::read(
                journal
                    .path()
                    .join("chronicle/20260809/080000_10/stream.json")
            )
            .unwrap(),
            b"foreign stream data"
        );

        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(facts.generation, 1);
        assert_eq!(facts.state, solstone_core_import::AttemptState::Unconfirmed);
        assert_eq!(
            facts.failure_reason.as_deref(),
            Some(solstone_core_import::IMPORT_UNCONFIRMED_REASON)
        );

        let proj = solstone_core_import::project_import_result(journal.path(), "20260809_090000");
        assert_eq!(
            proj.status,
            solstone_core_import::ProjectionStatus::Unconfirmed
        );
        assert_eq!(proj.error_stage.as_deref(), Some("publication"));
    }

    #[test]
    fn archive_supersession_vs_mutating_control() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person"}"#,
            )],
        );

        let before_snapshot = journal_family_snapshot(journal.path());
        let dispatch1 = archive_dispatch(&archive, "20260809_090000");

        // Run 1: superseded right after admission
        let journal_path = journal.path().to_path_buf();
        let superseding_hook = move || {
            let now_ms = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            solstone_core_import::admit_running_attempt(
                &journal_path,
                "20260809_090000",
                now_ms + 10,
                Some("journal_archive"),
            )
            .unwrap();
        };

        let seams = ArchiveTerminalSeams {
            after_admit: Some(&superseding_hook),
            ..DEFAULT_ARCHIVE_TERMINAL_SEAMS
        };
        let run1 = run_archive_with_seams(
            dispatch1,
            journal.path(),
            &mut None,
            &seams,
            &IndexScan {
                journal: journal.path().to_path_buf(),
            },
        );
        assert_ne!(run1.exit_code, 0, "{}", run1.stderr);

        // Verify generation 2 was not overwritten and target data was not mutated
        let meta1 =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts1 = solstone_core_import::get_attempt_facts(&meta1).unwrap();
        assert_eq!(facts1.generation, 2);

        let after_snapshot =
            journal_family_snapshot_except(journal.path(), Some("20260809_090000"));
        assert_eq!(after_snapshot, before_snapshot);
        solstone_core_import::metadata::release_attempt(journal.path(), "20260809_090000");

        // Run 2: control run without supersession hook mutates the target
        let dispatch2 = archive_dispatch(&archive, "20260809_090001");
        let run2 = run(dispatch2, journal.path());
        assert_eq!(run2.exit_code, 0, "{}", run2.stderr);
        assert!(journal.path().join("entities/person/entity.json").exists());
    }

    #[test]
    fn archive_death_after_admit_reads_interrupted() {
        let journal = tempfile::tempdir().unwrap();
        let start_ms = 1_000_000u64;
        solstone_core_import::admit_running_attempt(
            journal.path(),
            "20260809_090000",
            start_ms,
            Some("journal_archive"),
        )
        .unwrap();

        // Held past the wall-clock bound -> still Running: a slow archive is alive.
        let clock_past_bound =
            (start_ms + solstone_core_import::RUNNING_ATTEMPT_BOUND_MS + 500) as f64 / 1000.0;
        let proj_running = solstone_core_import::projection::project_import_result_with_clock(
            journal.path(),
            "20260809_090000",
            clock_past_bound,
        );
        assert_eq!(
            proj_running.status,
            solstone_core_import::ProjectionStatus::Running
        );

        // The producer dies without recording an end -> Unconfirmed at once, inside the bound.
        solstone_core_import::release_attempt(journal.path(), "20260809_090000");
        let clock_inside_bound = (start_ms + 500) as f64 / 1000.0;
        let proj_unconfirmed = solstone_core_import::projection::project_import_result_with_clock(
            journal.path(),
            "20260809_090000",
            clock_inside_bound,
        );
        assert_eq!(
            proj_unconfirmed.status,
            solstone_core_import::ProjectionStatus::Unconfirmed
        );
        assert_eq!(
            proj_unconfirmed.error.as_deref(),
            Some(solstone_core_import::IMPORT_UNCONFIRMED_REASON)
        );
        assert_eq!(proj_unconfirmed.error_stage.as_deref(), Some("interrupted"));
        assert_ne!(
            proj_unconfirmed.error.as_deref(),
            Some("Import never completed")
        );
    }

    #[test]
    fn calendar_notes_carry_the_upload_time_from_the_import_record_not_its_id() {
        let journal = tempfile::tempdir().unwrap();
        for (id, uploaded_ms) in [
            ("20250101_000000", 1_792_500_000_000_i64),
            ("20261020_180000", 1_761_000_000_500_i64),
        ] {
            let dir = journal.path().join("imports").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("import.json"),
                serde_json::to_vec(&serde_json::json!({
                    "task_id": id,
                    "upload_timestamp": uploaded_ms as f64,
                }))
                .unwrap(),
            )
            .unwrap();
            let stamp = import_stamp(journal.path(), id);
            assert_eq!(stamp.id, id);
            assert_eq!(stamp.imported_at.as_millisecond(), uploaded_ms);
        }
        // A record with no upload time keeps the first save's time, so a
        // later save of the same import stamps the same time.
        let legacy = "20240101_000000";
        let dir = journal.path().join("imports").join(legacy);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("import.json"),
            serde_json::to_vec(&serde_json::json!({"task_id": legacy})).unwrap(),
        )
        .unwrap();
        let before = jiff::Timestamp::now();
        let first = import_stamp(journal.path(), legacy);
        assert!(first.imported_at >= before - jiff::SignedDuration::from_secs(1));
        std::thread::sleep(std::time::Duration::from_millis(5));
        let again = import_stamp(journal.path(), legacy);
        assert_eq!(again.imported_at, first.imported_at);
    }

    #[test]
    fn legacy_no_attempt_vs_admitted_row() {
        let journal = tempfile::tempdir().unwrap();
        // Row A: no-attempt archive-shaped row (task_id set, no attempt)
        let row_a_dir = journal.path().join("imports/20260809_080000");
        fs::create_dir_all(&row_a_dir).unwrap();
        let row_a_meta = serde_json::json!({
            "task_id": "20260809_080000",
            "source_type": "journal_archive",
            "source_hint": "journal_archive",
            "upload_timestamp": 1_000_000,
        });
        fs::write(
            row_a_dir.join("import.json"),
            serde_json::to_vec(&row_a_meta).unwrap(),
        )
        .unwrap();

        let clock = 2_000_000.0;
        let proj_a = solstone_core_import::projection::project_import_result_with_clock(
            journal.path(),
            "20260809_080000",
            clock,
        );
        assert_eq!(
            proj_a.status,
            solstone_core_import::ProjectionStatus::Failed
        );
        assert_eq!(proj_a.error.as_deref(), Some("Import never completed"));
        assert_eq!(proj_a.error_stage.as_deref(), Some("timeout"));

        // Row B: admitted completed archive merge (CLI 0, attempt completed, projection Success)
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person"}"#,
            )],
        );
        let dispatch_b = archive_dispatch(&archive, "20260809_090000");
        let run_b = run(dispatch_b, journal.path());
        assert_eq!(run_b.exit_code, 0, "{}", run_b.stderr);

        let meta_b =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts_b = solstone_core_import::get_attempt_facts(&meta_b).unwrap();
        assert_eq!(facts_b.state, solstone_core_import::AttemptState::Completed);

        let proj_b = solstone_core_import::projection::project_import_result_with_clock(
            journal.path(),
            "20260809_090000",
            clock,
        );
        assert_eq!(
            proj_b.status,
            solstone_core_import::ProjectionStatus::Success
        );
        assert!(proj_b.error.is_none());

        // Confirm Row A metadata was not mutated
        let raw_a_bytes = fs::read(row_a_dir.join("import.json")).unwrap();
        let raw_a_val: serde_json::Value = serde_json::from_slice(&raw_a_bytes).unwrap();
        assert!(raw_a_val.get("attempt").is_none());
    }

    #[test]
    fn archive_merge_records_its_results_and_the_owner_identity_warning() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("entities/owner")).unwrap();
        fs::write(
            journal.path().join("entities/owner/entity.json"),
            br#"{"id":"owner","name":"Owner","type":"Person","is_principal":true}"#,
        )
        .unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[
                (
                    "entities/other/entity.json",
                    br#"{"id":"other","name":"Qxjvplmzt","type":"Person","is_principal":true}"#,
                ),
                ("chronicle/20260809/120000_60/stream.json", b"stream data"),
            ],
        );
        let run = run(
            archive_dispatch(&archive, "20260809_090000"),
            journal.path(),
        );

        let projection =
            solstone_core_import::project_import_result(journal.path(), "20260809_090000");
        let collision = projection
            .principal_collision
            .expect("owner identity warning");
        assert_eq!(collision["target_name"], "Owner", "{}", run.stderr);
        assert_eq!(collision["source_name"], "Qxjvplmzt");
        let summary = projection.merge_summary.expect("merge summary");
        assert_eq!(summary["segments_copied"], 1);
        assert!(summary["entities_created"].is_u64());
        assert_eq!(projection.entries_written, Some(1));
        assert_eq!(projection.source_type, "journal_archive");
        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        assert!(meta["merge_log_path"].is_string());
        assert!(meta["merge_staging_path"].is_string());
    }

    #[test]
    fn archive_terminal_recorder_stub_failure() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "chronicle/20260809/090000_10/stream.json",
                b"foreign stream data",
            )],
        );
        let dispatch = archive_dispatch(&archive, "20260809_090000");

        let stubbed_record_completed =
            |path: &Path, _t: &str, _g: u64, _f: u64, _d: Option<u64>, _e: Option<String>| {
                Err(solstone_core_import::ImportError::LockFailed {
                    path: path.to_path_buf(),
                    message: "mock lock failed".into(),
                })
            };

        let seams = ArchiveTerminalSeams {
            record_completed: &stubbed_record_completed,
            ..DEFAULT_ARCHIVE_TERMINAL_SEAMS
        };

        let run = run_archive_with_seams(
            dispatch,
            journal.path(),
            &mut None,
            &seams,
            &IndexScan {
                journal: journal.path().to_path_buf(),
            },
        );
        assert_ne!(run.exit_code, 0, "{}", run.stderr);

        // Content was merged, foreign stream.json bytes unchanged
        assert_eq!(
            fs::read(
                journal
                    .path()
                    .join("chronicle/20260809/090000_10/stream.json")
            )
            .unwrap(),
            b"foreign stream data"
        );

        // imported.json was not created
        assert!(
            !journal
                .path()
                .join("imports/20260809_090000/imported.json")
                .exists()
        );

        // Attempt in import.json remains Running (not completed) because terminal record failed
        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_ne!(facts.state, solstone_core_import::AttemptState::Completed);
        assert_eq!(facts.state, solstone_core_import::AttemptState::Running);
    }

    #[test]
    fn archive_lock_failed_cli_non_zero_and_attempt_failed() {
        let journal = tempfile::tempdir().unwrap();
        let archive = write_test_archive(
            journal.path(),
            "valid.zip",
            &[(
                "entities/person/entity.json",
                br#"{"id":"person","name":"Person","type":"Person"}"#,
            )],
        );

        // Create a directory at the sidecar lockfile location to force archive-merge lock acquisition failure
        fs::create_dir_all(journal.path().join("health/locks/archive-merge.lock")).unwrap();

        let before_snapshot = journal_family_snapshot(journal.path());
        let dispatch = archive_dispatch(&archive, "20260809_090000");
        let run = run(dispatch, journal.path());
        assert_ne!(run.exit_code, 0, "{}", run.stderr);
        let expected_lock_prefix = format!(
            "archive merge lock failed at {}",
            journal.path().join("health/locks/archive-merge").display()
        );
        assert!(
            run.stderr.contains(&expected_lock_prefix),
            "stderr did not contain {:?}; was: {}",
            expected_lock_prefix,
            run.stderr
        );

        // Attempt recorded as failed
        let meta =
            solstone_core_import::read_import_metadata(journal.path(), "20260809_090000").unwrap();
        let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_eq!(facts.state, solstone_core_import::AttemptState::Unconfirmed);
        assert_eq!(
            facts.failure_reason.as_deref(),
            Some(solstone_core_import::IMPORT_FAILED_REASON)
        );

        let after_snapshot = journal_family_snapshot(journal.path());
        assert_eq!(
            after_snapshot
                .into_iter()
                .filter(|(k, _)| !k.starts_with("imports/20260809_090000"))
                .collect::<std::collections::BTreeMap<_, _>>(),
            before_snapshot
        );
    }

    #[test]
    fn cli_producer_request_has_no_heartbeat() {
        let root = Path::new("/tmp/test-journal");
        let media = PathBuf::from("/tmp/sample.png");
        let dispatch = RegistryDispatch {
            source: solstone_core_import::RegistrySource::Image,
            media,
            timestamp: "20260408_120000".to_owned(),
            dry_run: false,
            json: false,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        };
        let req = cli_producer_request(root, &dispatch, 1);
        assert_eq!(req.heartbeat_interval, None);
    }

    fn populate_test_a_target(journal: &Path) {
        fs::create_dir_all(journal.join("entities/ambig-one")).unwrap();
        fs::write(
            journal.join("entities/ambig-one/entity.json"),
            br#"{"id":"ambig-one","name":"Qxjvplmzt","type":"Person"}"#,
        )
        .unwrap();
        fs::create_dir_all(journal.join("entities/ambig-two")).unwrap();
        fs::write(
            journal.join("entities/ambig-two/entity.json"),
            br#"{"id":"ambig-two","name":"Qxjvplmzt","type":"Person"}"#,
        )
        .unwrap();
        fs::create_dir_all(journal.join("entities/id-collision")).unwrap();
        fs::write(
            journal.join("entities/id-collision/entity.json"),
            br#"{"id":"id-collision","name":"Nrmqexist","type":"Person"}"#,
        )
        .unwrap();
        fs::create_dir_all(journal.join("entities/merge-target")).unwrap();
        fs::write(
            journal.join("entities/merge-target/entity.json"),
            br#"{"id":"merge-target","name":"Zzyzxmerge","type":"Person"}"#,
        )
        .unwrap();
        fs::write(
            journal.join("entities/retired.json"),
            br#"{"ids":{"held-aside":{"state":"deleted","dir":"held-aside"}}}"#,
        )
        .unwrap();
    }

    /// A ZIP uploaded through the import page sits under the journal's
    /// `imports/`; its merge copied everything out of it.
    #[test]
    fn an_uploaded_journal_zip_goes_once_its_merge_succeeded_and_only_then() {
        let members: &[(&str, &[u8])] =
            &[("chronicle/20260809/120000_60/audio.flac", b"made-up audio")];
        let journal = tempfile::tempdir().unwrap();
        let upload = |id: &str, members: &[(&str, &[u8])]| {
            let folder = journal.path().join("imports").join(id);
            fs::create_dir_all(&folder).unwrap();
            let zip = write_test_archive(&folder, "made-up.zip", members);
            let record = serde_json::json!({"file_path": zip.to_str().unwrap()});
            fs::write(folder.join("import.json"), record.to_string()).unwrap();
            zip
        };
        // The page merges from the copy it previewed.
        let preview = |uploaded: &Path| {
            let copies = uploaded.with_file_name("preview-a1b2c3");
            fs::create_dir_all(&copies).unwrap();
            let copy = copies.join("made-up.zip");
            fs::copy(uploaded, &copy).unwrap();
            copy
        };
        // One an earlier version merged and left.
        let earlier = upload("20260801_090000", members);

        for id in ["20260809_090000", "20260809_100000"] {
            let uploaded = upload(id, members);
            let copy = preview(&uploaded);
            let run = run(archive_dispatch(&copy, id), journal.path());
            assert_eq!(run.exit_code, 0, "{}", run.stderr);
            assert!(
                !uploaded.exists(),
                "merged, and merged again with nothing new"
            );
            assert!(!copy.parent().unwrap().exists());
            assert!(
                uploaded.with_file_name("import.json").exists(),
                "the import itself stays"
            );
        }
        assert!(earlier.exists());

        // One with an import that wasn't brought in, as this journal has its own.
        let left_out = upload(
            "20260809_140000",
            &[
                ("chronicle/20260809/130000_60/audio.flac", b"made-up audio"),
                ("imports/20260801_090000/import.json", b"{}"),
            ],
        );
        let copy = preview(&left_out);
        let run_again = run(archive_dispatch(&copy, "20260809_140000"), journal.path());
        assert_eq!(run_again.exit_code, 0, "{}", run_again.stderr);
        assert!(left_out.exists());

        // One the owner keeps somewhere else is theirs.
        let elsewhere = tempfile::tempdir().unwrap();
        let own = write_test_archive(elsewhere.path(), "own.zip", members);
        assert_eq!(
            run(archive_dispatch(&own, "20260809_110000"), journal.path()).exit_code,
            0
        );
        assert!(own.exists());

        // A merge that set someone aside, and one that can't be read, may be run again.
        populate_test_a_target(journal.path());
        let staged = upload(
            "20260809_120000",
            &[(
                "entities/ambig-source/entity.json",
                br#"{"id":"ambig-source","name":"Qxjvplmzt","type":"Person"}"#,
            )],
        );
        assert_ne!(
            run(archive_dispatch(&staged, "20260809_120000"), journal.path()).exit_code,
            0
        );
        assert!(staged.exists());
        let folder = journal.path().join("imports/20260809_130000");
        fs::create_dir_all(&folder).unwrap();
        let broken = folder.join("broken.zip");
        fs::write(&broken, b"not a zip").unwrap();
        assert_ne!(
            run(archive_dispatch(&broken, "20260809_130000"), journal.path()).exit_code,
            0
        );
        assert!(broken.exists());
    }

    #[test]
    fn archive_merge_staged_entities_three_runs_test_a() {
        let journal = tempfile::tempdir().unwrap();
        populate_test_a_target(journal.path());
        let import_id = "20260809_090000";

        let archive1_entries: &[(&str, &[u8])] = &[
            (
                "entities/ambig-source/entity.json",
                br#"{"id":"ambig-source","name":"Qxjvplmzt","type":"Person"}"#,
            ),
            (
                "entities/held-aside/entity.json",
                br#"{"id":"held-aside","name":"Hld","type":"Person"}"#,
            ),
            (
                "entities/id-collision/entity.json",
                br#"{"id":"id-collision","name":"","type":"Person"}"#,
            ),
            (
                "entities/merge-source/entity.json",
                br#"{"id":"merge-source","name":"Zzyzxmerge","type":"Person","aka":["Zzyzxextra"]}"#,
            ),
            (
                "entities/create-source/entity.json",
                br#"{"id":"create-source","name":"New","type":"Person"}"#,
            ),
            ("chronicle/20260809/120000_60/stream.json", b"stream data"),
        ];

        let archive1 = write_test_archive(journal.path(), "run1.zip", archive1_entries);
        let run1 = run(archive_dispatch(&archive1, import_id), journal.path());
        assert_eq!(run1.exit_code, 1, "{}", run1.stderr);

        let meta1 = solstone_core_import::read_import_metadata(journal.path(), import_id).unwrap();
        let facts1 = solstone_core_import::get_attempt_facts(&meta1).unwrap();
        assert_eq!(
            facts1.state,
            solstone_core_import::AttemptState::Unconfirmed
        );
        assert_eq!(
            facts1.failure_reason.as_deref(),
            Some(solstone_core_import::IMPORT_UNCONFIRMED_REASON)
        );
        assert_eq!(facts1.attempt_id, format!("{import_id}:1"));

        // Ground truth from clone merge
        let clone_journal = tempfile::tempdir().unwrap();
        populate_test_a_target(clone_journal.path());
        let clone_archive = write_test_archive(clone_journal.path(), "clone.zip", archive1_entries);
        let clone_merge = merge_journal_archive(
            &clone_archive,
            clone_journal.path(),
            &ArchiveMergeOptions::default(),
            None,
        )
        .unwrap();

        let summary1 = meta1.get("merge_summary").unwrap();
        assert_eq!(summary1["entities_staged"], 3);
        assert!(summary1["entities_merged"].as_u64().unwrap() >= 1);
        assert!(summary1["entities_created"].as_u64().unwrap() >= 1);

        let proj1 = solstone_core_import::project_import_result(journal.path(), import_id);
        let staged_proj1 = proj1.staged_entities.expect("projected staged entities");
        assert_eq!(staged_proj1.omitted, 0);

        let staged_dispositions: Vec<_> = clone_merge
            .entity_dispositions
            .iter()
            .filter(|d| d.disposition.is_set_aside())
            .collect();
        assert_eq!(staged_dispositions.len(), 3);
        assert_eq!(staged_dispositions[0].source_id, "ambig-source");
        assert_eq!(
            staged_dispositions[0].disposition,
            solstone_core_import_sources::archive::EntityDispositionKind::StagedAmbiguous
        );
        assert_eq!(staged_dispositions[1].source_id, "held-aside");
        assert_eq!(
            staged_dispositions[1].disposition,
            solstone_core_import_sources::archive::EntityDispositionKind::StagedDeletedHere
        );
        assert_eq!(staged_dispositions[2].source_id, "id-collision");
        assert_eq!(
            staged_dispositions[2].disposition,
            solstone_core_import_sources::archive::EntityDispositionKind::StagedIdCollision
        );
        assert_eq!(staged_proj1.rows.len(), 3);

        for (i, disposition) in staged_dispositions.iter().enumerate() {
            assert_eq!(staged_proj1.rows[i].source_id, disposition.source_id);
            let staged_file_path = PathBuf::from(&staged_proj1.rows[i].staging_path);
            let file_bytes = fs::read(&staged_file_path).unwrap();
            let file_val: serde_json::Value = serde_json::from_slice(&file_bytes).unwrap();
            let expected_label = file_val
                .get("name")
                .and_then(serde_json::Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(&disposition.source_id);
            assert_eq!(staged_proj1.rows[i].source_name, expected_label);
        }

        // Run 2: same import id
        fs::write(
            journal.path().join("entities/retired.json"),
            br#"{"ids":{"z-merged-away":{"state":"merged","dir":"z-merged-away","successor":"survivor"}}}"#,
        )
        .unwrap();
        let archive2 = write_test_archive(
            journal.path(),
            "run2.zip",
            &[
                (
                    "entities/a-staged/entity.json",
                    br#"{"id":"a-staged","name":"Qxjvplmzt","type":"Person"}"#,
                ),
                (
                    "entities/z-merged-away/entity.json",
                    br#"{"id":"z-merged-away","name":"Z","type":"Person"}"#,
                ),
                ("chronicle/20260809/130000_60/stream.json", b"stream data"),
            ],
        );
        let run2 = run(archive_dispatch(&archive2, import_id), journal.path());
        assert_ne!(run2.exit_code, 0, "{}", run2.stderr);
        let meta2 = solstone_core_import::read_import_metadata(journal.path(), import_id).unwrap();
        let facts2 = solstone_core_import::get_attempt_facts(&meta2).unwrap();
        assert_eq!(facts2.attempt_id, format!("{import_id}:2"));
        assert_eq!(
            facts2.failure_reason.as_deref(),
            Some(solstone_core_import::IMPORT_FAILED_REASON)
        );
        let proj2 = solstone_core_import::project_import_result(journal.path(), import_id);
        assert!(proj2.staged_entities.is_none());
        assert_eq!(
            meta2["staged_entities"]["attempt_id"],
            format!("{import_id}:1")
        );

        let runs_dir = journal.path().join("imports/archive-merge-work/runs");
        let mut matching_logs = Vec::new();
        if let Ok(run_entries) = fs::read_dir(runs_dir) {
            for entry in run_entries.flatten() {
                let log_file = entry.path().join("decision-log.jsonl");
                if let Ok(content) = fs::read_to_string(log_file)
                    && content.contains("a-staged")
                {
                    let has_committed_staged = content.lines().any(|line| {
                        serde_json::from_str::<serde_json::Value>(line)
                            .ok()
                            .is_some_and(|row| {
                                row.get("state").and_then(serde_json::Value::as_str)
                                    == Some("committed")
                                    && row
                                        .get("detail")
                                        .and_then(|d| d.get("staged"))
                                        .and_then(serde_json::Value::as_bool)
                                        == Some(true)
                            })
                    });
                    if has_committed_staged {
                        matching_logs.push(entry.path());
                    }
                }
            }
        }
        assert_eq!(
            matching_logs.len(),
            1,
            "exactly one decision-log.jsonl with a-staged and committed staged: true"
        );

        // Run 3: same import id, segment-only archive
        let archive3 = write_test_archive(
            journal.path(),
            "run3.zip",
            &[("chronicle/20260809/090000_10/stream.json", b"stream data")],
        );
        let run3 = run(archive_dispatch(&archive3, import_id), journal.path());
        assert_eq!(run3.exit_code, 0, "{}", run3.stderr);
        let meta3 = solstone_core_import::read_import_metadata(journal.path(), import_id).unwrap();
        let facts3 = solstone_core_import::get_attempt_facts(&meta3).unwrap();
        assert_eq!(facts3.state, solstone_core_import::AttemptState::Completed);
        assert!(meta3.get("staged_entities").is_none());
        let proj3 = solstone_core_import::project_import_result(journal.path(), import_id);
        assert!(proj3.staged_entities.is_none());
    }

    #[test]
    fn archive_merge_staged_unconfirmed_terminal_failure_test_b() {
        let journal = tempfile::tempdir().unwrap();
        populate_test_a_target(journal.path());
        let import_id = "20260809_090000";

        let archive = write_test_archive(
            journal.path(),
            "staged_b.zip",
            &[
                (
                    "entities/ambig-source/entity.json",
                    br#"{"id":"ambig-source","name":"Qxjvplmzt","type":"Person"}"#,
                ),
                (
                    "entities/held-aside/entity.json",
                    br#"{"id":"held-aside","name":"Hld","type":"Person"}"#,
                ),
                (
                    "entities/id-collision/entity.json",
                    br#"{"id":"id-collision","name":"","type":"Person"}"#,
                ),
                (
                    "entities/merge-source/entity.json",
                    br#"{"id":"merge-source","name":"Zzyzxmerge","type":"Person","aka":["Zzyzxextra"]}"#,
                ),
                (
                    "entities/create-source/entity.json",
                    br#"{"id":"create-source","name":"New","type":"Person"}"#,
                ),
                ("chronicle/20260809/120000_60/stream.json", b"stream data"),
            ],
        );
        let dispatch = archive_dispatch(&archive, import_id);

        let stubbed_record_unconfirmed =
            |path: &Path,
             _t: &str,
             _g: u64,
             _f: u64,
             _e: Option<String>,
             _s: Option<solstone_core_import::AttemptFailureStage>| {
                Err(solstone_core_import::ImportError::LockFailed {
                    path: path.to_path_buf(),
                    message: "mock lock failed".into(),
                })
            };

        let seams = ArchiveTerminalSeams {
            record_unconfirmed: &stubbed_record_unconfirmed,
            ..DEFAULT_ARCHIVE_TERMINAL_SEAMS
        };

        let run = run_archive_with_seams(
            dispatch,
            journal.path(),
            &mut None,
            &seams,
            &IndexScan {
                journal: journal.path().to_path_buf(),
            },
        );
        assert_ne!(run.exit_code, 0, "{}", run.stderr);

        let meta = solstone_core_import::read_import_metadata(journal.path(), import_id).unwrap();
        let facts = solstone_core_import::get_attempt_facts(&meta).unwrap();
        assert_ne!(facts.state, solstone_core_import::AttemptState::Completed);

        let proj = solstone_core_import::project_import_result(journal.path(), import_id);
        assert_ne!(proj.status, solstone_core_import::ProjectionStatus::Success);
    }

    #[test]
    fn chat_import_keeps_references_and_releases_only_new_owned_uploads() {
        use solstone_core_import::{hash_source, originals, write_import_metadata};
        use std::io::Write;

        let journal = tempfile::tempdir().unwrap();
        let root = journal.path().canonicalize().unwrap();
        write_utc_zone(&root);
        let install = |id: &str, account: &str, current: bool| {
            let directory = root.join("imports").join(id);
            fs::create_dir_all(&directory).unwrap();
            let upload = directory.join("conversations.zip");
            let mut zip = zip::ZipWriter::new(fs::File::create(&upload).unwrap());
            zip.start_file(
                "conversations.json",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            let claude = account.starts_with("claude-");
            let conversations = [("alpha", 0), ("beta", 1)].map(|(name, offset)| {
                let conversation = format!("{account}-{name}");
                if claude {
                    return serde_json::json!({
                        "uuid": conversation,
                        "url": format!("https://claude.ai/chat/{conversation}"),
                        "name": "Same title",
                        "created_at": "2026-01-02T00:00:00Z",
                        "chat_messages": [{"sender": "human", "text": conversation}],
                    });
                }
                serde_json::json!({
                    "id": conversation,
                    "url": format!("https://chatgpt.com/c/{conversation}"),
                    "title": "Same title",
                    "current_node": name,
                    "mapping": {
                        (name): {"id":name,"parent":null,"message":{
                            "author":{"role":"user"},"content":{"parts":[conversation]},
                            "create_time":1767225600 + offset
                        }}
                    }
                })
            });
            zip.write_all(&serde_json::to_vec(&conversations).unwrap())
                .unwrap();
            zip.finish().unwrap();
            let external = root.join(format!("original-{account}.zip"));
            fs::copy(&upload, &external).unwrap();
            let hash = hash_source(&upload).unwrap();
            let mut metadata = serde_json::json!({
                "import_id": id, "source_timestamp": id, "source_hash": hash.as_str(),
                "original_filename": "conversations.zip", "file_path": upload,
            })
            .as_object()
            .unwrap()
            .clone();
            if current {
                originals::record_staged_upload(&mut metadata, &upload);
            }
            write_import_metadata(&root, id, &metadata).unwrap();
            let snapshot = solstone_core_import::snapshot::create(&root, id, &upload).unwrap();
            let snapshot_path = directory.join(&snapshot.relative);
            metadata.insert(
                "preview".to_owned(),
                serde_json::json!({
                    "source": upload, "relative": snapshot.relative, "digest": snapshot.digest,
                }),
            );
            write_import_metadata(&root, id, &metadata).unwrap();
            snapshot.persist();
            let (run, selected) = run_bound(
                RegistryDispatch {
                    source: if claude {
                        RegistrySource::Claude
                    } else {
                        RegistrySource::Chatgpt
                    },
                    media: snapshot_path.clone(),
                    timestamp: id.to_owned(),
                    dry_run: false,
                    json: false,
                    force: false,
                    owner_timestamp: None,
                    fallback_timestamp: None,
                    facet: Default::default(),
                    listed_moves_shown: None,
                    bulk_selection: Default::default(),
                },
                &root,
            );
            assert_eq!(run.exit_code, 0, "{}", run.stderr);
            assert_eq!(selected.as_deref(), Some(id));
            assert_eq!(hash_source(&external).unwrap(), hash);
            (upload, snapshot_path)
        };

        let (legacy, legacy_preview) = install("20261101_160000", "existing", false);
        let (discarded, discard_preview) = install("20261102_160000", "discard", true);
        assert!(!discarded.exists());
        assert!(!discard_preview.exists());
        let transcript = fs::read_to_string(
            root.join("chronicle/20260101/import.chatgpt/000000_300/conversation_transcript.jsonl"),
        )
        .unwrap();
        let messages: Vec<serde_json::Value> = transcript
            .lines()
            .skip(1)
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        for name in ["alpha", "beta"] {
            let expected = format!("discard-{name}");
            assert!(messages.iter().any(|row| row["text"] == expected
                && row["conversation_id"] == expected
                && row["conversation_url"] == format!("https://chatgpt.com/c/{expected}")));
        }

        originals::set_preference(&root, "chatgpt", true).unwrap();
        let (kept, keep_preview) = install("20261103_160000", "keep", true);
        assert!(kept.is_file());
        assert!(!keep_preview.exists());
        originals::set_preference(&root, "chatgpt", false).unwrap();
        assert!(kept.is_file());
        assert!(legacy.is_file());
        assert!(legacy_preview.is_file());

        let (discarded, preview) = install("20261106_160000", "claude-discard", true);
        assert!(!discarded.exists());
        assert!(!preview.exists());
        let transcript = fs::read_to_string(
            root.join("chronicle/20260102/import.claude/000000_300/conversation_transcript.jsonl"),
        )
        .unwrap();
        for name in ["alpha", "beta"] {
            let reference = format!("claude-discard-{name}");
            assert!(transcript.contains(&format!("\"conversation_id\":\"{reference}\"")));
            assert!(transcript.contains(&format!("https://claude.ai/chat/{reference}")));
        }
        originals::set_preference(&root, "claude", true).unwrap();
        let (kept, preview) = install("20261107_160000", "claude-keep", true);
        assert!(kept.is_file());
        assert!(!preview.exists());

        for (id, keep) in [("20261104_160000", false), ("20261105_160000", true)] {
            let tree = root.join("imports").join(id).join("tree");
            fs::create_dir_all(&tree).unwrap();
            let activity = serde_json::json!([{
                "header": "Gemini Apps", "title": format!("Prompted {id}"),
                "subtitles": [{"value": if keep { "A longer question to keep" } else { "A question" }}],
                "time": "2026-06-01T12:30:00Z", "titleUrl": "https://gemini.google.com/app/source-id"
            }]);
            let json = tree.join("MyActivity.json");
            let attachment = tree.join("export-attachment.png");
            fs::write(&json, activity.to_string()).unwrap();
            fs::write(&attachment, b"an unused export attachment").unwrap();
            let mut metadata = serde_json::json!({
                "import_id": id, "source_timestamp": id, "file_path": tree,
                "source_hash": hash_source(&tree).unwrap().as_str(),
                "folder_snapshot": solstone_core_import::snapshot::fingerprint(&tree).unwrap(),
            })
            .as_object()
            .unwrap()
            .clone();
            originals::record_new_import(&mut metadata);
            write_import_metadata(&root, id, &metadata).unwrap();
            originals::set_preference(&root, "gemini", keep).unwrap();
            let (run, selected) = run_bound(
                RegistryDispatch {
                    source: RegistrySource::Gemini,
                    media: tree.clone(),
                    timestamp: id.to_owned(),
                    dry_run: false,
                    json: false,
                    force: false,
                    owner_timestamp: None,
                    fallback_timestamp: None,
                    facet: Default::default(),
                    listed_moves_shown: None,
                    bulk_selection: Default::default(),
                },
                &root,
            );
            assert_eq!(run.exit_code, 0, "{}", run.stderr);
            assert_eq!(selected.as_deref(), Some(id));
            assert_eq!(json.is_file(), keep);
            assert_eq!(attachment.is_file(), keep);
        }
    }

    #[test]
    fn chat_reimport_at_a_removed_key_brings_it_back_with_full_counts() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());

        // Build ChatGPT export zip
        let zip_path = journal.path().join("chatgpt_export.zip");
        let file = fs::File::create(&zip_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("conversations.json", SimpleFileOptions::default())
            .unwrap();
        let conversations_json = serde_json::json!([
            {
                "title": "Distinct Title A",
                "current_node": "m3",
                "mapping": {
                    "m1": {
                        "id": "m1",
                        "parent": null,
                        "message": {
                            "author": { "role": "user" },
                            "content": { "parts": ["Distinct preview message A"] },
                            "create_time": 1767225600.0
                        }
                    },
                    "m2": {
                        "id": "m2",
                        "parent": "m1",
                        "message": {
                            "author": { "role": "assistant" },
                            "content": { "parts": ["Message A2"] },
                            "create_time": 1767225660.0
                        }
                    },
                    "m3": {
                        "id": "m3",
                        "parent": "m2",
                        "message": {
                            "author": { "role": "user" },
                            "content": { "parts": ["Message A3"] },
                            "create_time": 1767312000.0
                        }
                    }
                }
            },
            {
                "title": "Distinct Title B",
                "current_node": "n2",
                "mapping": {
                    "n1": {
                        "id": "n1",
                        "parent": null,
                        "message": {
                            "author": { "role": "user" },
                            "content": { "parts": ["Message B1"] },
                            "create_time": 1767398400.0
                        }
                    },
                    "n2": {
                        "id": "n2",
                        "parent": "n1",
                        "message": {
                            "author": { "role": "assistant" },
                            "content": { "parts": ["Message B2"] },
                            "create_time": 1767398460.0
                        }
                    }
                }
            }
        ]);
        zip.write_all(conversations_json.to_string().as_bytes())
            .unwrap();
        zip.finish().unwrap();

        let chat_dispatch = |path: &Path, stamp: &str| RegistryDispatch {
            source: RegistrySource::Chatgpt,
            media: path.to_path_buf(),
            timestamp: stamp.to_owned(),
            dry_run: false,
            json: false,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        };

        // Run 1
        let (run1, id1) = run_bound(chat_dispatch(&zip_path, "20260104_100000"), journal.path());
        assert_eq!(run1.exit_code, 0, "{}", run1.stderr);
        let id1 = id1.unwrap();
        let run1_manifest_path = journal
            .path()
            .join(format!("imports/{id1}/content_manifest.jsonl"));
        let run1_manifest_bytes = fs::read(&run1_manifest_path).unwrap();

        // The same file again, while all of its import is here, is skipped and
        // touches nothing.
        let imports_before = fs::read_dir(journal.path().join("imports"))
            .unwrap()
            .count();
        let (skipped, skipped_id) =
            run_bound(chat_dispatch(&zip_path, "20260104_103000"), journal.path());
        assert_eq!(skipped.exit_code, 0, "{}", skipped.stderr);
        assert!(
            skipped.stdout.contains("already imported"),
            "{}",
            skipped.stdout
        );
        assert_eq!(skipped_id, None);
        assert_eq!(
            fs::read_dir(journal.path().join("imports"))
                .unwrap()
                .count(),
            imports_before
        );

        // The owner removes the segment under chronicle/20260101/: only its
        // tombstone stands.
        let day1_dir = journal.path().join("chronicle/20260101/import.chatgpt");
        for entry in fs::read_dir(&day1_dir).unwrap() {
            let seg_dir = entry.unwrap().path();
            if seg_dir.is_dir() {
                for child in fs::read_dir(&seg_dir).unwrap() {
                    let child_path = child.unwrap().path();
                    if child_path.is_file() {
                        fs::remove_file(&child_path).unwrap();
                    }
                }
                fs::write(seg_dir.join("tombstone.json"), b"{}").unwrap();
            }
        }

        // Run 2: part of its import is deleted, so the same file comes through
        // unforced: a fixed-key import brings back what was deleted, no copies.
        let (run2, id2) = run_bound(chat_dispatch(&zip_path, "20260104_110000"), journal.path());
        assert_eq!(run2.exit_code, 0, "{}", run2.stderr);
        let id2 = id2.unwrap();

        // Run 2: what arrives again is new data, so the removed segment comes
        // back at its key and nothing is left out of the counts.
        assert!(run2.stdout.contains("entries_written=5"), "{}", run2.stdout);
        assert!(
            run2.stdout
                .contains("imported 5 messages from 2 conversations across 3 days"),
            "{}",
            run2.stdout
        );
        for entry in fs::read_dir(&day1_dir).unwrap() {
            let seg_dir = entry.unwrap().path();
            if seg_dir.is_dir() {
                assert!(!seg_dir.join("tombstone.json").exists());
                assert!(fs::read_dir(&seg_dir).unwrap().next().is_some());
            }
        }

        let manifest2_meta: serde_json::Value = serde_json::from_slice(
            &fs::read(journal.path().join(format!("imports/{id2}/manifest.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(manifest2_meta["entry_count"], 5);
        let days_affected = manifest2_meta["days_affected"].as_array().unwrap();
        assert_eq!(
            days_affected,
            &vec![
                serde_json::json!("20260101"),
                serde_json::json!("20260102"),
                serde_json::json!("20260103")
            ]
        );
        let files_created = manifest2_meta["files_created"].as_array().unwrap();
        assert_eq!(files_created.len(), 3);

        let run2_manifest_path = journal
            .path()
            .join(format!("imports/{id2}/content_manifest.jsonl"));
        let run2_manifest_content = fs::read_to_string(&run2_manifest_path).unwrap();
        let run2_rows: Vec<&str> = run2_manifest_content.lines().collect();
        assert_eq!(run2_rows.len(), 2);
        assert!(run2_manifest_content.contains("Distinct Title A"));
        assert!(run2_manifest_content.contains("Distinct Title B"));

        // Run 1's manifest bytes are unchanged
        assert_eq!(fs::read(&run1_manifest_path).unwrap(), run1_manifest_bytes);

        // Control journal, no tombstone
        let control_journal = tempfile::tempdir().unwrap();
        write_utc_zone(control_journal.path());
        let (ctrl_run, ctrl_id) = run_bound(
            chat_dispatch(&zip_path, "20260104_100000"),
            control_journal.path(),
        );
        assert_eq!(ctrl_run.exit_code, 0, "{}", ctrl_run.stderr);
        let ctrl_id = ctrl_id.unwrap();

        assert!(
            ctrl_run.stdout.contains("entries_written=5"),
            "{}",
            ctrl_run.stdout
        );
        assert!(
            ctrl_run
                .stdout
                .contains("imported 5 messages from 2 conversations across 3 days"),
            "{}",
            ctrl_run.stdout
        );
        let ctrl_manifest_meta: serde_json::Value = serde_json::from_slice(
            &fs::read(
                control_journal
                    .path()
                    .join(format!("imports/{ctrl_id}/manifest.json")),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(ctrl_manifest_meta["entry_count"], 5);

        let ctrl_manifest_content = fs::read_to_string(
            control_journal
                .path()
                .join(format!("imports/{ctrl_id}/content_manifest.jsonl")),
        )
        .unwrap();
        let ctrl_rows: Vec<&str> = ctrl_manifest_content.lines().collect();
        assert_eq!(ctrl_rows.len(), 2);
    }

    fn strava_dispatch(csv_path: &Path, timestamp: &str) -> RegistryDispatch {
        RegistryDispatch {
            source: RegistrySource::Strava,
            media: csv_path.to_path_buf(),
            timestamp: timestamp.to_owned(),
            dry_run: false,
            json: false,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        }
    }

    fn write_custom_zone(journal: &Path, zone: &str) {
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            format!(r#"{{"identity":{{"timezone":"{zone}"}}}}"#),
        )
        .unwrap();
    }

    pub(super) const HEADER_ENGLISH_103: &str = "Activity ID,Activity Date,Activity Name,Activity Type,Activity Description,Elapsed Time,Distance,Max Heart Rate,Relative Effort,Commute,Activity Private Note,Activity Gear,Filename,Athlete Weight,Bike Weight,Elapsed Time,Moving Time,Distance,Max Speed,Average Speed,Elevation Gain,Elevation Loss,Elevation Low,Elevation High,Max Grade,Average Grade,Average Positive Grade,Average Negative Grade,Max Cadence,Average Cadence,Max Heart Rate,Average Heart Rate,Max Watts,Average Watts,Calories,Max Temperature,Average Temperature,Relative Effort,Total Work,Number of Runs,Uphill Time,Downhill Time,Other Time,Perceived Exertion,Type,Start Time,Weighted Average Power,Power Count,Prefer Perceived Exertion,Perceived Relative Effort,Commute,Total Weight Lifted,From Upload,Grade Adjusted Distance,Weather Observation Time,Weather Condition,Weather Temperature,Apparent Temperature,Dewpoint,Humidity,Weather Pressure,Wind Speed,Wind Gust,Wind Bearing,Precipitation Intensity,Sunrise Time,Sunset Time,Moon Phase,Bike,Gear,Precipitation Probability,Precipitation Type,Cloud Cover,Weather Visibility,UV Index,Weather Ozone,Jump Count,Total Grit,Average Flow,Flagged,Average Elapsed Speed,Dirt Distance,Newly Explored Distance,Newly Explored Dirt Distance,Activity Count,Total Steps,Carbon Saved,Pool Length,Training Load,Intensity,Average Grade Adjusted Pace,Timer Time,Total Cycles,Recovery,With Pet,Competition,Long Run,For a Cause,With Kid,Downhill Distance,Total Sets,Total Reps,Media\n";
    const HEADER_GERMAN_92: &str = "Aktivitäts-ID,Aktivitätsdatum,Name der Aktivität,Aktivitätsart,Aktivitätsbeschreibung,Verstrichene Zeit,Distanz,Max. Herzfrequenz,Relative Leistung,Pendeln,Hinweis zur Privatsphäre für Aktivitäten,Aktivitätsausrüstung,Dateiname,Sportlergewicht,Fahrradgewicht,Verstrichene Zeit,Bewegungszeit,Distanz,Höchstgeschw.,Durchschnittliche Geschwindigkeit,Höhenzunahme,Höhenunterschied,Min. Höhe,Max. Höhe,Max. Steigung,Durchschnittliche Steigung,Durchschnittliche positive Steigung,Durchschnittliche negative Steigung,Max. Tritt-/Schrittfrequenz,Durchschnittliche Trittfrequenz,Max. Herzfrequenz,Durchschnittliche Herzfrequenz,Max. Watt,Durchschnittliche Watt,Kalorien,Max. Temperatur,Durchschnittliche Temperatur,Relative Leistung,Gesamtarbeit,Anzahl Läufe,Bergaufzeit,Bergabzeit,Andere Zeit,Gefühlte Anstrengung,Art,Startzeit,Gewichtete durchschnittliche Leistung,Leistungszahl,Gefühlte Anstrengung verwenden,Gefühlte relative Leistung,Pendeln,Insgesamt gestemmtes Gewicht,Von Upload,Auf Steigung angepasste Distanz,Wetterbeobachtungszeit,Wetterlage,Wetter: Temperatur,Scheinbare Temperatur,Taupunkt,Luftfeuchtigkeit,Wetter: Druck,Windgeschwindigkeit,Windböe,Windrichtung,Niederschlagsintensität,Sonnenaufgangszeit,Sonnenuntergangszeit,Mondphase,Fahrrad,Ausrüstung,Niederschlagswahrscheinlichkeit,Niederschlagsart,Wolkendecke,Wetter: Sichtbarkeit,UV-Index,Wetter: Ozon,Sprunganzahl,Schwierigkeit insgesamt,Durchschnittlicher Flow,Markiert,Durchschnittsgeschwindigkeit im Aufzeichnungszeitraum,Auf Schotter zurückgelegte Distanz,Neu getestete Distanz,Neu getestete Schotterdistanz,Aktivitätsanzahl,Schritte insgesamt,Eingesparte CO₂-Emissionen,Pool-Länge,Trainingsbelastung,Intensität,Durchschnittliches auf Steigung angepasstes Tempo,Medien\n";
    const HEADER_ENGLISH_86: &str = "Activity ID,Activity Date,Activity Name,Activity Type,Activity Description,Elapsed Time,Distance,Max Heart Rate,Relative Effort,Commute,Activity Private Note,Activity Gear,Filename,Athlete Weight,Bike Weight,Elapsed Time,Moving Time,Distance,Max Speed,Average Speed,Elevation Gain,Elevation Loss,Elevation Low,Elevation High,Max Grade,Average Grade,Average Positive Grade,Average Negative Grade,Max Cadence,Average Cadence,Max Heart Rate,Average Heart Rate,Max Watts,Average Watts,Calories,Max Temperature,Average Temperature,Relative Effort,Total Work,Number of Runs,Uphill Time,Downhill Time,Other Time,Perceived Exertion,Type,Start Time,Weighted Average Power,Power Count,Prefer Perceived Exertion,Perceived Relative Effort,Commute,Total Weight Lifted,From Upload,Grade Adjusted Distance,Weather Observation Time,Weather Condition,Weather Temperature,Apparent Temperature,Dewpoint,Humidity,Weather Pressure,Wind Speed,Wind Gust,Wind Bearing,Precipitation Intensity,Sunrise Time,Sunset Time,Moon Phase,Bike,Gear,Precipitation Probability,Precipitation Type,Cloud Cover,Weather Visibility,UV Index,Weather Ozone,Jump Count,Total Grit,Average Flow,Flagged,Average Elapsed Speed,Dirt Distance,Newly Explored Distance,Newly Explored Dirt Distance,Activity Count,Media\n";

    pub(super) fn build_csv(header: &str, rows: &[&[(&str, usize, &str)]]) -> String {
        let cols: Vec<&str> = header.trim_end_matches('\n').split(',').collect();
        let mut out = header.to_owned();

        for row in rows {
            let mut col_occurrences: std::collections::BTreeMap<&str, usize> =
                std::collections::BTreeMap::new();
            let mut line_fields = Vec::with_capacity(cols.len());

            for col in &cols {
                let occ = col_occurrences.entry(col).or_insert(0);
                *occ += 1;
                let cur_occ = *occ;

                let val = row
                    .iter()
                    .find(|(name, o, _)| name == col && *o == cur_occ)
                    .map(|(_, _, v)| *v)
                    .unwrap_or("");
                line_fields.push(val);
            }

            out.push_str(&line_fields.join(","));
            out.push('\n');
        }

        out
    }

    fn make_en_csv_103(rows: &[(&str, &str, &str, u64, f64)]) -> String {
        let row_refs: Vec<Vec<(&str, usize, String)>> = rows
            .iter()
            .map(|(id, date_str, name, elapsed, dist)| {
                vec![
                    ("Activity ID", 1, id.to_string()),
                    ("Activity Date", 1, format!("\"{date_str}\"")),
                    ("Activity Name", 1, (*name).to_string()),
                    ("Activity Type", 1, "Run".to_string()),
                    ("Elapsed Time", 1, "9999".to_string()),
                    ("Elapsed Time", 2, elapsed.to_string()),
                    ("Moving Time", 1, elapsed.to_string()),
                    ("Distance", 1, "99.9".to_string()),
                    ("Distance", 2, dist.to_string()),
                    ("Elevation Gain", 1, "100".to_string()),
                    ("Average Heart Rate", 1, "140".to_string()),
                    ("Max Heart Rate", 1, "999".to_string()),
                    ("Max Heart Rate", 2, "160".to_string()),
                    ("Average Watts", 1, "200".to_string()),
                    ("Weighted Average Power", 1, "210".to_string()),
                    ("Calories", 1, "350".to_string()),
                    ("Commute", 1, "false".to_string()),
                    ("Commute", 2, "true".to_string()),
                    ("Filename", 1, format!("activities/{id}.gpx")),
                ]
            })
            .collect();

        let row_tuples: Vec<Vec<(&str, usize, &str)>> = row_refs
            .iter()
            .map(|r| r.iter().map(|(n, o, v)| (*n, *o, v.as_str())).collect())
            .collect();

        let row_slices: Vec<&[(&str, usize, &str)]> =
            row_tuples.iter().map(|r| r.as_slice()).collect();
        build_csv(HEADER_ENGLISH_103, &row_slices)
    }

    fn make_de_csv_92(rows: &[(&str, &str, &str, u64, &str)]) -> String {
        let row_refs: Vec<Vec<(&str, usize, String)>> = rows
            .iter()
            .map(|(id, date_str, name, elapsed, dist)| {
                let dist_val = if dist.contains(',') && !dist.starts_with('"') {
                    format!("\"{dist}\"")
                } else {
                    (*dist).to_string()
                };
                vec![
                    ("Aktivitäts-ID", 1, id.to_string()),
                    ("Aktivitätsdatum", 1, format!("\"{date_str}\"")),
                    ("Name der Aktivität", 1, (*name).to_string()),
                    ("Aktivitätsart", 1, "Run".to_string()),
                    ("Verstrichene Zeit", 1, "9999".to_string()),
                    ("Verstrichene Zeit", 2, elapsed.to_string()),
                    ("Bewegungszeit", 1, elapsed.to_string()),
                    ("Distanz", 1, "\"10,20\"".to_string()),
                    ("Distanz", 2, dist_val),
                    ("Höhenzunahme", 1, "100".to_string()),
                    ("Durchschnittliche Herzfrequenz", 1, "140".to_string()),
                    ("Max. Herzfrequenz", 1, "999".to_string()),
                    ("Max. Herzfrequenz", 2, "160".to_string()),
                    ("Durchschnittliche Watt", 1, "200".to_string()),
                    (
                        "Gewichtete durchschnittliche Leistung",
                        1,
                        "210".to_string(),
                    ),
                    ("Kalorien", 1, "350".to_string()),
                    ("Pendeln", 1, "false".to_string()),
                    ("Pendeln", 2, "true".to_string()),
                    ("Dateiname", 1, format!("activities/{id}.gpx")),
                ]
            })
            .collect();

        let row_tuples: Vec<Vec<(&str, usize, &str)>> = row_refs
            .iter()
            .map(|r| r.iter().map(|(n, o, v)| (*n, *o, v.as_str())).collect())
            .collect();

        let row_slices: Vec<&[(&str, usize, &str)]> =
            row_tuples.iter().map(|r| r.as_slice()).collect();
        build_csv(HEADER_GERMAN_92, &row_slices)
    }

    #[test]
    fn strava_preview_success_and_date_range() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[
            (
                "101",
                "Aug 10, 2026, 06:30:00 AM",
                "Morning Run",
                300,
                5000.0,
            ),
            (
                "102",
                "Aug 12, 2026, 07:00:00 AM",
                "Morning Ride",
                600,
                15000.0,
            ),
        ]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let mut dispatch = strava_dispatch(&csv_file, "20260812_090000");
        dispatch.dry_run = true;

        let (run, id) = run_bound(dispatch, journal.path());
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(id.is_none());
        assert!(
            run.stdout.contains("3 segments across 2 days"),
            "{}",
            run.stdout
        );
    }

    #[test]
    fn strava_preview_unparseable_date_fails() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[("101", "Not A Date", "Bad Run", 300, 5000.0)]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let mut dispatch = strava_dispatch(&csv_file, "20260812_090000");
        dispatch.dry_run = true;

        let (run, _) = run_bound(dispatch, journal.path());
        assert_ne!(run.exit_code, 0);
        assert!(run.stderr.contains("import preview failed:"));
    }

    #[test]
    fn strava_import_english_single_and_multi_day() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[
            (
                "101",
                "Aug 10, 2026, 06:30:00 AM",
                "Morning Run",
                300,
                5000.0,
            ),
            (
                "102",
                "Aug 11, 2026, 07:00:00 AM",
                "Morning Ride",
                600,
                15000.0,
            ),
        ]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let dispatch = strava_dispatch(&csv_file, "20260811_090000");
        let (run, id) = run_bound(dispatch, journal.path());
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        let import_id = id.unwrap();
        assert!(
            run.stdout
                .contains("strava import complete: entries_written=2")
        );

        // Check chronicle segment files
        let tile_day1 = journal
            .path()
            .join("chronicle/20260810/import.strava/063000_300");
        assert!(tile_day1.join("workout.json").is_file());

        let tile_day2_1 = journal
            .path()
            .join("chronicle/20260811/import.strava/070000_300");
        let tile_day2_2 = journal
            .path()
            .join("chronicle/20260811/import.strava/070500_300");
        assert!(tile_day2_1.join("workout.json").is_file());
        assert!(tile_day2_2.join("workout.json").is_file());

        // Check manifest
        let manifest_path = journal
            .path()
            .join(format!("imports/{import_id}/manifest.json"));
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        assert_eq!(manifest["source_type"], "strava");
        assert_eq!(manifest["entry_count"], 2);
        assert_eq!(manifest["raw_retention"], "discard");
        assert!(manifest["source_hash"].as_str().is_some());
        assert!(journal.path().join("imports/.strava-zone.json").is_file());
    }

    #[test]
    fn strava_import_german_headers_and_dates() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_de_csv_92(&[("201", "10.08.2026, 06:30:00", "Morgenlauf", 300, "5,0")]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let dispatch = strava_dispatch(&csv_file, "20260810_090000");
        let (run, id) = run_bound(dispatch, journal.path());
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(id.is_some());
        assert!(
            run.stdout
                .contains("strava import complete: entries_written=1")
        );

        let tile = journal
            .path()
            .join("chronicle/20260810/import.strava/063000_300");
        assert!(tile.join("workout.json").is_file());
    }

    #[test]
    fn strava_shuffled_rows_produce_identical_placement() {
        let journal1 = tempfile::tempdir().unwrap();
        let journal2 = tempfile::tempdir().unwrap();
        write_utc_zone(journal1.path());
        write_utc_zone(journal2.path());

        let row_a = ("301", "Aug 10, 2026, 06:00:00 AM", "Run A", 300, 5000.0);
        let row_b = ("302", "Aug 10, 2026, 12:00:00 PM", "Run B", 300, 5000.0);
        let row_c = ("303", "Aug 11, 2026, 08:00:00 AM", "Run C", 300, 5000.0);

        let csv1 = journal1.path().join("activities.csv");
        let csv2 = journal2.path().join("activities.csv");

        fs::write(&csv1, make_en_csv_103(&[row_a, row_b, row_c]).as_bytes()).unwrap();
        fs::write(&csv2, make_en_csv_103(&[row_c, row_a, row_b]).as_bytes()).unwrap();

        let (run1, id1) = run_bound(strava_dispatch(&csv1, "20260811_120000"), journal1.path());
        let (run2, id2) = run_bound(strava_dispatch(&csv2, "20260811_120000"), journal2.path());

        assert_eq!(run1.exit_code, 0);
        assert_eq!(run2.exit_code, 0);
        assert_eq!(id1, id2);

        // Verify tiles match
        for key in ["060000_300", "120000_300"] {
            let p1 = journal1
                .path()
                .join("chronicle/20260810/import.strava")
                .join(key)
                .join("workout.json");
            let p2 = journal2
                .path()
                .join("chronicle/20260810/import.strava")
                .join(key)
                .join("workout.json");
            assert_eq!(
                fs::read_to_string(p1).unwrap(),
                fs::read_to_string(p2).unwrap()
            );
        }
    }

    #[test]
    fn strava_reimport_idempotent_and_skips_unchanged() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[(
            "401",
            "Aug 10, 2026, 06:30:00 AM",
            "Morning Run",
            300,
            5000.0,
        )]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        // Run 1
        let (run1, id1) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);
        assert!(run1.stdout.contains("entries_written=1"));
        let id1 = id1.unwrap();

        // Run 2 on same CSV
        let (run2, id2) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(run2.stdout.contains("entries_written=0"));
        let id2 = id2.unwrap();
        assert_ne!(id1, id2);

        // Content of workout.json retains original import_id
        let workout_json: serde_json::Value = serde_json::from_slice(
            &fs::read(
                journal
                    .path()
                    .join("chronicle/20260810/import.strava/063000_300/workout.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(workout_json["import_id"], id1);
    }

    #[test]
    fn strava_reimport_with_tombstone_preserves_deletion() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[
            ("501", "Aug 10, 2026, 06:00:00 AM", "Run 1", 300, 5000.0),
            ("502", "Aug 10, 2026, 12:00:00 PM", "Run 2", 300, 5000.0),
        ]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        // Run 1
        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);

        // Place tombstone on Run 1
        let tile1 = journal
            .path()
            .join("chronicle/20260810/import.strava/060000_300");
        fs::write(tile1.join("tombstone.json"), b"{}").unwrap();

        // Run 2 with expanded CSV
        let content2 = make_en_csv_103(&[
            ("501", "Aug 10, 2026, 06:00:00 AM", "Run 1", 300, 5000.0),
            ("502", "Aug 10, 2026, 12:00:00 PM", "Run 2", 300, 5000.0),
            ("503", "Aug 11, 2026, 08:00:00 AM", "Run 3", 300, 5000.0),
        ]);
        let csv_file2 = journal.path().join("activities2.csv");
        fs::write(&csv_file2, content2.as_bytes()).unwrap();

        let (run2, _) = run_bound(
            strava_dispatch(&csv_file2, "20260811_100000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(run2.stdout.contains("entries_written=1"), "{}", run2.stdout);

        // Run 1 stays deleted (tombstoned), Run 3 is created, no _301 created
        assert!(tile1.join("tombstone.json").is_file());
        assert!(
            !journal
                .path()
                .join("chronicle/20260810/import.strava/060000_301")
                .exists()
        );
        assert!(
            journal
                .path()
                .join("chronicle/20260811/import.strava/080000_300/workout.json")
                .is_file()
        );
    }

    #[test]
    fn strava_cli_connectivity_and_registration() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        fs::write(&csv_file, b"arbitrary").unwrap();

        let lookup_env = |var: &str| {
            if var == "SOL_SKIP_SUPERVISOR_CHECK" {
                Some("1".to_string())
            } else {
                None
            }
        };
        let connectivity = || false;

        let strava_args = vec![
            "--source".to_string(),
            "strava".to_string(),
            csv_file.to_str().unwrap().to_string(),
        ];
        let outcome_strava =
            crate::cli_argv::run_cli_with(&strava_args, journal.path(), lookup_env, connectivity);
        let run = match outcome_strava {
            crate::cli_argv::CliOutcome::Rendered(run) => run,
            crate::cli_argv::CliOutcome::Imported { run, .. } => run,
            crate::cli_argv::CliOutcome::Registry(dispatch) => run(dispatch, journal.path()),
        };
        assert_ne!(run.exit_code, 0);
        assert!(!journal.path().join("imports").exists());

        let ics_file = journal.path().join("test.ics");
        fs::write(&ics_file, b"BEGIN:VCALENDAR\nEND:VCALENDAR\n").unwrap();
        let ics_args = vec![
            "--source".to_string(),
            "ics".to_string(),
            ics_file.to_str().unwrap().to_string(),
        ];
        let outcome_ics =
            crate::cli_argv::run_cli_with(&ics_args, journal.path(), lookup_env, connectivity);
        match outcome_ics {
            crate::cli_argv::CliOutcome::Registry(dispatch) => {
                assert_eq!(dispatch.source, RegistrySource::Ics);
            }
            other => panic!("expected CliOutcome::Registry with Ics, got {:?}", other),
        }

        assert_eq!(
            RegistrySource::from_name("strava"),
            Some(RegistrySource::Strava)
        );
        assert_eq!(RegistrySource::Strava.name(), "strava");
        assert!(
            !solstone_core_import_sources::registry::claims(RegistrySource::Strava, &csv_file)
                .unwrap()
        );
        let real = journal.path().join("real-activities.csv");
        fs::write(
            &real,
            make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0)]).as_bytes(),
        )
        .unwrap();
        assert!(
            solstone_core_import_sources::registry::claims(RegistrySource::Strava, &real).unwrap()
        );
        assert_eq!(RegistrySource::from_name("ics"), Some(RegistrySource::Ics));
    }

    #[test]
    fn strava_keeps_every_field_of_the_owners_workout() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");

        let row: &[(&str, usize, &str)] = &[
            ("Activity ID", 1, "901"),
            ("Activity Date", 1, "\"Aug 10, 2026, 06:30:00 AM\""),
            ("Activity Name", 1, "Sentinel Run"),
            ("Activity Type", 1, "Run"),
            ("Activity Description", 1, "SENTINEL_DESC"),
            ("Activity Private Note", 1, "SENTINEL_NOTE"),
            ("Activity Gear", 1, "SENTINEL_GEAR"),
            ("Media", 1, "SENTINEL_MEDIA"),
            ("Weather Condition", 1, "SENTINEL_WEATHER"),
            ("Distance", 1, "SENTINEL_DIST"),
            ("Distance", 2, "5000"),
            ("Relative Effort", 1, "SENTINEL_EFFORT"),
            ("Elapsed Time", 2, "300"),
            ("Filename", 1, "activities/901.gpx"),
        ];
        let content = build_csv(HEADER_ENGLISH_103, &[row]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let (run, id) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        let import_id = id.unwrap();

        // Every column of the owner's own row is kept, attributed to Strava.
        let tile = fs::read_to_string(
            journal
                .path()
                .join("chronicle/20260810/import.strava/063000_300/workout.json"),
        )
        .unwrap();
        for kept in [
            "SENTINEL_DESC",
            "SENTINEL_NOTE",
            "SENTINEL_GEAR",
            "SENTINEL_MEDIA",
            "SENTINEL_WEATHER",
            "SENTINEL_DIST",
            "SENTINEL_EFFORT",
        ] {
            assert!(tile.contains(kept), "{kept} missing from {tile}");
        }

        assert!(
            !journal
                .path()
                .join(format!("imports/{import_id}/activities.csv"))
                .exists()
        );
        assert!(
            !journal
                .path()
                .join(format!("imports/{import_id}/source"))
                .exists()
        );
    }

    #[test]
    fn strava_error_codes_claim_no_attempts_and_print_code() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());

        // 1. List missing
        let missing_csv = journal.path().join("nonexistent.csv");
        let (run, _) = run_bound(
            strava_dispatch(&missing_csv, "20260810_100001"),
            journal.path(),
        );
        assert_ne!(run.exit_code, 0);
        assert!(run.stderr.contains("strava_list_missing"), "{}", run.stderr);
        assert!(!journal.path().join("imports/20260810_100001").exists());

        // 2. Zip unreadable
        let bad_zip = journal.path().join("bad.zip");
        fs::write(&bad_zip, b"PK\x03\x04corrupted_zip_bytes").unwrap();
        let (run, _) = run_bound(strava_dispatch(&bad_zip, "20260810_100002"), journal.path());
        assert_ne!(run.exit_code, 0);
        assert!(
            run.stderr.contains("strava_zip_unreadable"),
            "{}",
            run.stderr
        );
        assert!(!journal.path().join("imports/20260810_100002").exists());

        // 3. Language unsupported
        let unsupp_csv = journal.path().join("unsupported.csv");
        fs::write(
            &unsupp_csv,
            b"Date,Time,Activity,Steps\n2026-01-01,10:00,Walk,100\n",
        )
        .unwrap();
        let (run, _) = run_bound(
            strava_dispatch(&unsupp_csv, "20260810_100003"),
            journal.path(),
        );
        assert_ne!(run.exit_code, 0);
        assert!(
            run.stderr.contains("strava_language_unsupported"),
            "{}",
            run.stderr
        );
        assert!(!journal.path().join("imports/20260810_100003").exists());

        // 4. Layout unrecognised (3 ways)
        // 4a. Missing kept column (drop Filename)
        let cols_86: Vec<&str> = HEADER_ENGLISH_86.trim_end().split(',').collect();
        let dropped_cols: Vec<&str> = cols_86.into_iter().filter(|c| *c != "Filename").collect();
        let bad_hdr_csv = journal.path().join("bad_hdr.csv");
        fs::write(&bad_hdr_csv, format!("{}\n", dropped_cols.join(","))).unwrap();
        let (run, _) = run_bound(
            strava_dispatch(&bad_hdr_csv, "20260810_100004"),
            journal.path(),
        );
        assert_ne!(run.exit_code, 0);
        assert!(
            run.stderr.contains("strava_layout_unrecognised"),
            "{}",
            run.stderr
        );
        assert!(!journal.path().join("imports/20260810_100004").exists());

        // 4b. Single distance column
        let cols_103: Vec<&str> = HEADER_ENGLISH_103.trim_end().split(',').collect();
        let mut first_dist_dropped = false;
        let mut single_dist_cols = Vec::new();
        for c in cols_103 {
            if c == "Distance" && !first_dist_dropped {
                first_dist_dropped = true;
            } else {
                single_dist_cols.push(c);
            }
        }
        let single_dist_csv = journal.path().join("single_dist.csv");
        fs::write(
            &single_dist_csv,
            format!("{}\n", single_dist_cols.join(",")),
        )
        .unwrap();
        let (run, _) = run_bound(
            strava_dispatch(&single_dist_csv, "20260810_100005"),
            journal.path(),
        );
        assert_ne!(run.exit_code, 0);
        assert!(
            run.stderr.contains("strava_layout_unrecognised"),
            "{}",
            run.stderr
        );
        assert!(!journal.path().join("imports/20260810_100005").exists());

        // 4c. No valid date format across decoded rows
        let bad_dates_csv = journal.path().join("bad_dates.csv");
        let row_bad_date: &[(&str, usize, &str)] = &[
            ("Activity ID", 1, "1"),
            ("Activity Date", 1, "not-a-valid-date"),
            ("Activity Name", 1, "Run"),
            ("Activity Type", 1, "Run"),
            ("Elapsed Time", 2, "300"),
        ];
        fs::write(
            &bad_dates_csv,
            build_csv(HEADER_ENGLISH_103, &[row_bad_date]).as_bytes(),
        )
        .unwrap();
        let (run, _) = run_bound(
            strava_dispatch(&bad_dates_csv, "20260810_100006"),
            journal.path(),
        );
        assert_ne!(run.exit_code, 0);
        assert!(
            run.stderr.contains("strava_layout_unrecognised"),
            "{}",
            run.stderr
        );
        assert!(!journal.path().join("imports/20260810_100006").exists());

        // 5. No workouts (header-only)
        let hdr_only_csv = journal.path().join("hdr_only.csv");
        fs::write(&hdr_only_csv, HEADER_ENGLISH_103.as_bytes()).unwrap();
        let (run, _) = run_bound(
            strava_dispatch(&hdr_only_csv, "20260810_100007"),
            journal.path(),
        );
        assert_ne!(run.exit_code, 0);
        assert!(run.stderr.contains("strava_no_workouts"), "{}", run.stderr);
        assert!(!journal.path().join("imports/20260810_100007").exists());
    }

    #[test]
    fn strava_simultaneous_start_and_timing_collisions() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");

        let content = make_en_csv_103(&[
            ("101", "Aug 10, 2026, 07:00:00 AM", "Run 1", 300, 5000.0),
            ("102", "Aug 10, 2026, 07:00:00 AM", "Run 2", 300, 5000.0),
            (
                "103",
                "Aug 10, 2026, 08:00:00 AM",
                "Long Run",
                3600,
                15000.0,
            ),
            ("104", "Aug 10, 2026, 08:05:00 AM", "Short Run", 300, 1000.0),
        ]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let (run, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);

        let p101 = journal
            .path()
            .join("chronicle/20260810/import.strava/070000_300/workout.json");
        let p102 = journal
            .path()
            .join("chronicle/20260810/import.strava/070000_301/workout.json");
        assert!(p101.is_file());
        assert!(p102.is_file());
        let v101: serde_json::Value = serde_json::from_slice(&fs::read(p101).unwrap()).unwrap();
        let v102: serde_json::Value = serde_json::from_slice(&fs::read(p102).unwrap()).unwrap();
        assert_eq!(v101["activity_id"], 101);
        assert_eq!(v102["activity_id"], 102);

        let p104 = journal
            .path()
            .join("chronicle/20260810/import.strava/080500_301/workout.json");
        assert!(p104.is_file());
        let v104: serde_json::Value = serde_json::from_slice(&fs::read(p104).unwrap()).unwrap();
        assert_eq!(v104["activity_id"], 104);
    }

    #[test]
    fn strava_duplicate_identity_canonical_selection() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());

        let day_dir = journal.path().join("chronicle/20260810/import.strava");
        fs::create_dir_all(day_dir.join("070000_99")).unwrap();
        fs::create_dir_all(day_dir.join("070000_100")).unwrap();

        let make_tile_json = |act_id: u64, name: &str| -> String {
            serde_json::json!({
                "schema": "solstone.import.strava.tile.v1",
                "import_id": "20260810_010000",
                "activity_id": act_id,
                "zone": "UTC",
                "tile": {
                    "index": 0,
                    "count": 1,
                    "start": "2026-08-10T07:00:00+00:00",
                    "end": "2026-08-10T07:05:00+00:00",
                    "seconds": 300
                },
                "workout": {
                    "name": name,
                    "type": "Run",
                    "start": "2026-08-10T07:00:00+00:00",
                    "elapsed_seconds": 300,
                    "moving_seconds": 300,
                    "distance_m": 5000.0,
                    "elevation_gain_m": 100.0,
                    "heart_rate_avg_bpm": 140.0,
                    "heart_rate_max_bpm": 160.0,
                    "power_avg_w": 200.0,
                    "power_weighted_w": 210.0,
                    "calories_kcal": 350.0,
                    "commute": true,
                    "entered_by_hand": false
                }
            })
            .to_string()
        };

        fs::write(
            day_dir.join("070000_99/workout.json"),
            make_tile_json(101, "Old Name"),
        )
        .unwrap();
        fs::write(
            day_dir.join("070000_100/workout.json"),
            make_tile_json(101, "Duplicate Copy"),
        )
        .unwrap();

        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[(
            "101",
            "Aug 10, 2026, 07:00:00 AM",
            "Updated Name",
            300,
            5000.0,
        )]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let (run, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(run.stdout.contains("updated=1"), "{}", run.stdout);

        let v99: serde_json::Value =
            serde_json::from_slice(&fs::read(day_dir.join("070000_99/workout.json")).unwrap())
                .unwrap();
        assert_eq!(v99["workout"]["name"], "Updated Name");

        let v100: serde_json::Value =
            serde_json::from_slice(&fs::read(day_dir.join("070000_100/workout.json")).unwrap())
                .unwrap();
        assert_eq!(v100["workout"]["name"], "Duplicate Copy");
    }

    #[test]
    fn strava_reimport_renamed_and_timing_changed() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");

        // Run 1: initial
        let content1 = make_en_csv_103(&[(
            "101",
            "Aug 10, 2026, 07:00:00 AM",
            "Initial Name",
            300,
            5000.0,
        )]);
        fs::write(&csv_file, content1.as_bytes()).unwrap();
        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);
        assert!(run1.stdout.contains("entries_written=1"));

        // Run 2: renamed -> present_updated, empty days_affected, entries_written=0 / entry_count=0
        let content2 = make_en_csv_103(&[(
            "101",
            "Aug 10, 2026, 07:00:00 AM",
            "Renamed Workout",
            300,
            5000.0,
        )]);
        fs::write(&csv_file, content2.as_bytes()).unwrap();
        let (run2, id2) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(run2.stdout.contains("entries_written=0"));
        assert!(run2.stdout.contains("present_updated=1"));
        let manifest_path2 = journal
            .path()
            .join(format!("imports/{}/manifest.json", id2.as_ref().unwrap()));
        let manifest2: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest_path2).unwrap()).unwrap();
        assert_eq!(manifest2["entry_count"], 0);
        assert_eq!(manifest2["days_affected"], serde_json::json!([]));
        let pub_rec2 = solstone_core_import::publish::read_publication_record(
            &journal
                .path()
                .join(format!("imports/{}", id2.as_ref().unwrap())),
        )
        .unwrap()
        .unwrap();
        // The renamed workout's tile is rewritten and published again, so search
        // reads its new name.
        assert_eq!(pub_rec2.segments.len(), 1);

        // Run 3: timing changed -> present_timing_changed=1
        let content3 = make_en_csv_103(&[(
            "101",
            "Aug 10, 2026, 07:00:00 AM",
            "Renamed Workout",
            600,
            5000.0,
        )]);
        fs::write(&csv_file, content3.as_bytes()).unwrap();
        let (run3, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_120000"),
            journal.path(),
        );
        assert_eq!(run3.exit_code, 0);
        assert!(run3.stdout.contains("present_timing_changed=1"));

        // Run 4: same instant different date format -> unchanged
        let row_diff_fmt: &[(&str, usize, &str)] = &[
            ("Activity ID", 1, "101"),
            ("Activity Date", 1, "\"10 Aug 2026, 07:00:00\""),
            ("Activity Name", 1, "Renamed Workout"),
            ("Activity Type", 1, "Run"),
            ("Elapsed Time", 1, "9999"),
            ("Elapsed Time", 2, "300"),
            ("Moving Time", 1, "300"),
            ("Distance", 1, "99.9"),
            ("Distance", 2, "5000"),
            ("Elevation Gain", 1, "100"),
            ("Average Heart Rate", 1, "140"),
            ("Max Heart Rate", 1, "999"),
            ("Max Heart Rate", 2, "160"),
            ("Average Watts", 1, "200"),
            ("Weighted Average Power", 1, "210"),
            ("Calories", 1, "350"),
            ("Commute", 1, "false"),
            ("Commute", 2, "true"),
            ("Filename", 1, "activities/101.gpx"),
        ];
        let content4 = build_csv(HEADER_ENGLISH_103, &[row_diff_fmt]);
        fs::write(&csv_file, content4.as_bytes()).unwrap();
        let (run4, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_130000"),
            journal.path(),
        );
        assert_eq!(run4.exit_code, 0);
        assert!(run4.stdout.contains("present_unchanged=1"));
    }

    #[test]
    fn strava_tombstone_and_unknown_reason_preservation() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");

        let content = make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 600, 5000.0)]);
        fs::write(&csv_file, content.as_bytes()).unwrap();
        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);

        let tile1 = journal
            .path()
            .join("chronicle/20260810/import.strava/070000_300");
        let tile2 = journal
            .path()
            .join("chronicle/20260810/import.strava/070500_300");
        fs::write(
            tile1.join("tombstone.json"),
            br#"{"reason":"user_deleted"}"#,
        )
        .unwrap();
        fs::write(
            tile2.join("tombstone.json"),
            br#"{"reason":"some_alien_reason"}"#,
        )
        .unwrap();

        let (run2, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(run2.stdout.contains("stayed_deleted=2"));
        assert!(run2.stdout.contains(" deleted=1 "), "{}", run2.stdout);
        assert!(run2.stdout.contains("entries_written=0"));
    }

    /// What deleting a whole import run leaves at a piece's key: only its tombstone.
    fn release_tile(tile: &std::path::Path, reason: &[u8]) {
        for entry in fs::read_dir(tile).unwrap() {
            fs::remove_file(entry.unwrap().path()).unwrap();
        }
        fs::write(tile.join("tombstone.json"), reason).unwrap();
    }

    #[test]
    fn strava_places_a_real_export_row_at_its_utc_instant() {
        // A row from a public Strava export. Its Activity Date is UTC: the weather
        // observation epoch beside it (1754640000, 2025-08-08 08:00:00 UTC) is within
        // the hour of the start, wherever the athlete was.
        let journal = tempfile::tempdir().unwrap();
        write_custom_zone(journal.path(), "America/Denver");
        let csv_file = journal.path().join("activities.csv");
        let row: &[(&str, usize, &str)] = &[
            ("Activity ID", 1, "701"),
            ("Activity Date", 1, "\"Aug 8, 2025, 8:57:33 AM\""),
            ("Activity Name", 1, "Morning Run"),
            ("Activity Type", 1, "Run"),
            ("Elapsed Time", 2, "300"),
            ("Moving Time", 1, "300"),
            ("Distance", 2, "1000"),
            ("Weather Observation Time", 1, "1754640000.0"),
        ];
        fs::write(&csv_file, build_csv(HEADER_ENGLISH_103, &[row]).as_bytes()).unwrap();

        let (run, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run.exit_code, 0, "{}", run.stdout);
        // 08:57:33 UTC is 02:57:33 in Denver (UTC-6 in August).
        let tile = journal
            .path()
            .join("chronicle/20250808/import.strava/025733_300/workout.json");
        let json: serde_json::Value = serde_json::from_slice(&fs::read(tile).unwrap()).unwrap();
        assert_eq!(json["workout"]["start"], "2025-08-08T02:57:33-06:00");
        assert!(
            !journal
                .path()
                .join("chronicle/20250808/import.strava/085733_300")
                .exists()
        );
    }

    fn write_misplaced_strava_tile(day: &Path, key: &str, id: u64, wall: &str, end: &str) {
        fs::create_dir_all(day.join(key)).unwrap();
        let tile = serde_json::json!({
            "schema": "solstone.import.strava.tile.v1",
            "import_id": "20261004_120000",
            "activity_id": id,
            "zone": "America/Denver",
            "tile": { "index": 0, "count": 1, "start": wall, "end": end, "seconds": 300 },
            "workout": { "name": "Run", "type": "Run", "start": wall, "elapsed_seconds": 300, "moving_seconds": 300, "distance_m": 1000.0, "elevation_gain_m": 100.0, "heart_rate_avg_bpm": 140.0, "heart_rate_max_bpm": 160.0, "power_avg_w": 200.0, "power_weighted_w": 210.0, "calories_kcal": 350.0, "commute": true, "entered_by_hand": false }
        });
        fs::write(day.join(key).join("workout.json"), tile.to_string()).unwrap();
    }

    #[test]
    fn strava_replaces_workouts_an_earlier_version_placed_at_the_wrong_time() {
        let journal = tempfile::tempdir().unwrap();
        write_custom_zone(journal.path(), "America/Denver");
        fs::create_dir_all(journal.path().join("imports")).unwrap();
        fs::write(
            journal.path().join("imports/.strava-zone.json"),
            b"{\"zone\":\"America/Denver\"}\n",
        )
        .unwrap();
        // The earlier version read each UTC date as Denver wall time.
        let day = journal.path().join("chronicle/20261004/import.strava");
        write_misplaced_strava_tile(
            &day,
            "130200_300",
            701,
            "2026-10-04T13:02:00-06:00",
            "2026-10-04T13:07:00-06:00",
        );
        write_misplaced_strava_tile(
            &day,
            "230000_300",
            702,
            "2026-10-04T23:00:00-06:00",
            "2026-10-04T23:05:00-06:00",
        );
        // 703 was deleted by the owner at the key it was misplaced to. Importing
        // its download again brings it back, at its right key.
        let day5 = journal.path().join("chronicle/20261005/import.strava");
        fs::create_dir_all(day5.join("020000_300")).unwrap();
        fs::write(
            day5.join("020000_300/tombstone.json"),
            br#"{"reason":"owner_segment_delete","cid":"x"}"#,
        )
        .unwrap();

        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[
            ("701", "Oct 4, 2026, 1:02:00 PM", "Run", 300, 1000.0),
            ("702", "Oct 4, 2026, 11:00:00 PM", "Run", 300, 1000.0),
            ("703", "Oct 5, 2026, 2:00:00 AM", "Run", 300, 1000.0),
        ]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20261005_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0, "{}", run1.stdout);
        assert!(run1.stdout.contains(" replaced=2"), "{}", run1.stdout);
        assert!(run1.stdout.contains("new=1 "), "{}", run1.stdout);
        // Right times: 13:02 UTC is 07:02 in Denver, 23:00 UTC is 17:00.
        let day_dir = journal.path().join("chronicle/20261004/import.strava");
        let moved: serde_json::Value =
            serde_json::from_slice(&fs::read(day_dir.join("070200_300/workout.json")).unwrap())
                .unwrap();
        assert_eq!(moved["workout"]["start"], "2026-10-04T07:02:00-06:00");
        assert!(day_dir.join("170000_300/workout.json").is_file());
        // The misplaced keys are released, never written into again.
        for key in ["130200_300", "230000_300"] {
            let names: Vec<_> = fs::read_dir(day_dir.join(key))
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect();
            assert_eq!(names, ["tombstone.json"], "{key}");
            let stone: serde_json::Value = serde_json::from_slice(
                &fs::read(day_dir.join(key).join("tombstone.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(stone["reason"], "import_run_release");
        }
        // 703 comes back at its right key (02:00 UTC on the 5th is 20:00 on the
        // 4th), and the misplaced key's tombstone is left as the owner left it.
        let back: serde_json::Value =
            serde_json::from_slice(&fs::read(day_dir.join("200000_300/workout.json")).unwrap())
                .unwrap();
        assert_eq!(back["activity_id"], 703);
        assert!(!day_dir.join("200000_301").exists());
        assert!(run1.stdout.contains(" deleted=0 "), "{}", run1.stdout);
        assert!(run1.stdout.contains("stayed_deleted=0 "), "{}", run1.stdout);
        let names: Vec<_> = fs::read_dir(day5.join("020000_300"))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["tombstone.json"]);

        // The same download again changes nothing.
        let (run2, _) = run_bound(
            strava_dispatch(&csv_file, "20261005_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0, "{}", run2.stdout);
        assert!(!run2.stdout.contains("replaced="), "{}", run2.stdout);
        assert!(
            run2.stdout.contains("present_unchanged=3"),
            "{}",
            run2.stdout
        );
        assert!(!day_dir.join("070200_301").exists());
        assert!(!day_dir.join("200000_301").exists());

        // And a workout the owner deletes afterwards comes back at its own key,
        // not one over.
        release_tile(
            &day_dir.join("070200_300"),
            br#"{"reason":"owner_segment_delete","cid":"x"}"#,
        );
        let (run3, _) = run_bound(
            strava_dispatch(&csv_file, "20261005_120000"),
            journal.path(),
        );
        assert_eq!(run3.exit_code, 0, "{}", run3.stdout);
        assert!(day_dir.join("070200_300/workout.json").is_file());
        assert!(!day_dir.join("070200_300/tombstone.json").exists());
        assert!(!day_dir.join("070200_301").exists());
    }

    #[test]
    fn strava_never_keeps_an_uploaded_download() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let content = make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0)]);
        let staged_dir = journal.path().join("imports/20260810_100000");
        fs::create_dir_all(&staged_dir).unwrap();
        let staged = staged_dir.join("activities.csv");
        fs::write(&staged, content.as_bytes()).unwrap();
        let (run1, _) = run_bound(strava_dispatch(&staged, "20260810_100000"), journal.path());
        assert_eq!(run1.exit_code, 0, "{}", run1.stdout);
        assert!(!staged.exists(), "the uploaded download is not kept");
        assert!(
            journal
                .path()
                .join("chronicle/20260810/import.strava/070000_300/workout.json")
                .is_file()
        );

        // A file the owner pointed the command at outside the journal's imports stays.
        let elsewhere = journal.path().join("activities.csv");
        fs::write(&elsewhere, content.as_bytes()).unwrap();
        let (run2, _) = run_bound(
            strava_dispatch(&elsewhere, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(elsewhere.is_file());
    }

    #[test]
    fn strava_brings_a_deleted_workout_back_at_its_key_and_stops_at_a_removal_under_way() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[
            ("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0),
            ("102", "Aug 10, 2026, 09:00:00 AM", "Run", 300, 4000.0),
        ]);
        fs::write(&csv_file, content.as_bytes()).unwrap();
        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);
        let day = journal.path().join("chronicle/20260810/import.strava");
        // 101 released with its import; 102 deleted by the owner.
        release_tile(
            &day.join("070000_300"),
            br#"{"reason":"import_run_release","cid":"x"}"#,
        );
        release_tile(
            &day.join("090000_300"),
            br#"{"reason":"owner_segment_delete","cid":"x"}"#,
        );

        // Importing the download again brings both back where they were: each key
        // holds only its tombstone, which gives way.
        let (run2, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0, "{}", run2.stdout);
        for (key, id) in [("070000_300", 101), ("090000_300", 102)] {
            let tile: serde_json::Value =
                serde_json::from_slice(&fs::read(day.join(key).join("workout.json")).unwrap())
                    .unwrap();
            assert_eq!(tile["activity_id"], id, "{key}");
            assert!(!day.join(key).join("tombstone.json").exists(), "{key}");
        }
        assert!(!day.join("070000_301").exists());
        assert!(!day.join("090000_301").exists());
        assert!(run2.stdout.contains(" deleted=0 "), "{}", run2.stdout);
        assert!(run2.stdout.contains("entries_written=2"), "{}", run2.stdout);

        // Deleted again and imported again, it is back at the same key: keys don't
        // climb with each round.
        release_tile(
            &day.join("090000_300"),
            br#"{"reason":"owner_segment_delete","cid":"x"}"#,
        );
        let (run3, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_120000"),
            journal.path(),
        );
        assert_eq!(run3.exit_code, 0, "{}", run3.stdout);
        assert!(day.join("090000_300/workout.json").is_file());
        assert!(!day.join("090000_301").exists());

        // A removal still under way at the key, staged aside and not yet
        // tombstoned, is no place to write: the probe stops there and the
        // workout stays out.
        fs::rename(day.join("090000_300"), day.join(".removing_090000_300")).unwrap();
        let (run4, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_130000"),
            journal.path(),
        );
        assert_eq!(run4.exit_code, 0, "{}{}", run4.stdout, run4.stderr);
        assert!(run4.stdout.contains("stayed_deleted=1 "), "{}", run4.stdout);
        assert!(!day.join("090000_300").exists());
        assert!(!day.join("090000_301").exists());
    }

    #[test]
    fn strava_takes_back_a_key_holding_only_a_tombstone_and_fails_on_an_unreadable_one() {
        for reason in [
            &br#"{"reason":"import_run_release "}"#[..],
            br#"{"reason":5}"#,
            br#"{"cid":"x"}"#,
            b"not json",
        ] {
            let journal = tempfile::tempdir().unwrap();
            write_utc_zone(journal.path());
            let csv_file = journal.path().join("activities.csv");
            let content =
                make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0)]);
            fs::write(&csv_file, content.as_bytes()).unwrap();
            let (run1, _) = run_bound(
                strava_dispatch(&csv_file, "20260810_100000"),
                journal.path(),
            );
            assert_eq!(run1.exit_code, 0);
            let day = journal.path().join("chronicle/20260810/import.strava");
            release_tile(&day.join("070000_300"), reason);
            let (run2, _) = run_bound(
                strava_dispatch(&csv_file, "20260810_110000"),
                journal.path(),
            );
            assert_eq!(run2.exit_code, 0);
            // Whatever its tombstone says, a key that holds only it is free: the
            // workout comes back there, not one over.
            assert!(
                day.join("070000_300/workout.json").is_file(),
                "{:?}",
                String::from_utf8_lossy(reason)
            );
            assert!(!day.join("070000_300/tombstone.json").exists());
            assert!(!day.join("070000_301").exists());
        }

        // A tombstone that exists but can't be read fails the run, writing nothing.
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0)]);
        fs::write(&csv_file, content.as_bytes()).unwrap();
        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);
        let tile = journal
            .path()
            .join("chronicle/20260810/import.strava/070000_300");
        for entry in fs::read_dir(&tile).unwrap() {
            fs::remove_file(entry.unwrap().path()).unwrap();
        }
        fs::create_dir(tile.join("tombstone.json")).unwrap();
        let (run2, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_ne!(run2.exit_code, 0);
        assert!(
            !journal
                .path()
                .join("chronicle/20260810/import.strava/070000_301")
                .exists()
        );
    }

    #[test]
    fn strava_zone_record_permutations() {
        let journal = tempfile::tempdir().unwrap();
        write_custom_zone(journal.path(), "Asia/Tokyo");
        let csv_file = journal.path().join("activities.csv");
        // 22:00 UTC is 07:00 the next morning in Tokyo.
        let content = make_en_csv_103(&[("101", "Aug 9, 2026, 10:00:00 PM", "Run", 600, 5000.0)]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        // Run 1: seeds zone record Asia/Tokyo
        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);
        let zone_file = journal.path().join("imports/.strava-zone.json");
        assert!(
            fs::read_to_string(&zone_file)
                .unwrap()
                .contains("Asia/Tokyo")
        );

        // Journal identity changes to Denver, but import continues using Tokyo
        let zone_bytes_before = fs::read(&zone_file).unwrap();
        write_custom_zone(journal.path(), "America/Denver");
        let (run2, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(run2.stdout.contains("zone=Asia/Tokyo"), "{}", run2.stdout);
        assert_eq!(fs::read(&zone_file).unwrap(), zone_bytes_before);
        assert!(!journal.path().join("chronicle/20260809").exists());
        assert!(
            fs::read_to_string(&zone_file)
                .unwrap()
                .contains("Asia/Tokyo")
        );

        // Invalid zone in record -> strava_zone_unrecognised
        fs::write(&zone_file, br#"{"zone":"Mars/Olympus"}"#).unwrap();
        let (run3, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_120000"),
            journal.path(),
        );
        assert_ne!(run3.exit_code, 0);
        assert!(
            run3.stderr.contains("strava_zone_unrecognised"),
            "{}",
            run3.stderr
        );

        // Corrupted JSON -> strava_zone_unrecognised
        fs::write(&zone_file, b"not-valid-json").unwrap();
        let (run4, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_130000"),
            journal.path(),
        );
        assert_ne!(run4.exit_code, 0);
        assert!(
            run4.stderr.contains("strava_zone_unrecognised"),
            "{}",
            run4.stderr
        );

        // Delete zone record: seeds from live tiles
        fs::remove_file(&zone_file).unwrap();
        let (run5, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_140000"),
            journal.path(),
        );
        assert_eq!(run5.exit_code, 0);
        assert!(
            fs::read_to_string(&zone_file)
                .unwrap()
                .contains("Asia/Tokyo")
        );

        // Two canonical tiles for workout 101 with different zones -> zone_conflict
        let day_dir = journal.path().join("chronicle/20260810/import.strava");
        let diff_zone_json = serde_json::json!({
            "schema": "solstone.import.strava.tile.v1",
            "import_id": "20260810_010000",
            "activity_id": 101,
            "zone": "America/New_York",
            "tile": {
                "index": 1,
                "count": 2,
                "start": "2026-08-10T08:05:00-04:00",
                "end": "2026-08-10T08:10:00-04:00",
                "seconds": 300
            },
            "workout": {
                "name": "Run",
                "type": "Run",
                "start": "2026-08-10T08:00:00-04:00",
                "elapsed_seconds": 600,
                "moving_seconds": 600,
                "distance_m": 5000.0,
                "elevation_gain_m": 100.0,
                "heart_rate_avg_bpm": 140.0,
                "heart_rate_max_bpm": 160.0,
                "power_avg_w": 200.0,
                "power_weighted_w": 210.0,
                "calories_kcal": 350.0,
                "commute": true,
                "entered_by_hand": false
            }
        });
        fs::write(
            day_dir.join("070500_300/workout.json"),
            diff_zone_json.to_string(),
        )
        .unwrap();
        fs::remove_file(&zone_file).unwrap();
        let (run6, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_150000"),
            journal.path(),
        );
        assert_eq!(run6.exit_code, 0);
        assert!(run6.stdout.contains("zone_conflict=1"));

        // Seeding with two live tiles (Denver lower, Tokyo higher, no record, journal Tokyo)
        let journal_seed = tempfile::tempdir().unwrap();
        write_custom_zone(journal_seed.path(), "Asia/Tokyo");
        let day_dir_seed = journal_seed.path().join("chronicle/20260810/import.strava");
        fs::create_dir_all(day_dir_seed.join("070000_300")).unwrap();
        fs::create_dir_all(day_dir_seed.join("080000_300")).unwrap();
        let tile_denver = serde_json::json!({
            "schema": "solstone.import.strava.tile.v1",
            "import_id": "20260810_010000",
            "activity_id": 201,
            "zone": "America/Denver",
            "tile": { "index": 0, "count": 1, "start": "2026-08-10T07:00:00-06:00", "end": "2026-08-10T07:05:00-06:00", "seconds": 300 },
            "workout": { "name": "Run", "type": "Run", "start": "2026-08-10T07:00:00-06:00", "elapsed_seconds": 300, "moving_seconds": 300, "distance_m": 1000.0, "elevation_gain_m": 0.0, "heart_rate_avg_bpm": null, "heart_rate_max_bpm": null, "power_avg_w": null, "power_weighted_w": null, "calories_kcal": null, "commute": false, "entered_by_hand": false }
        });
        let tile_tokyo = serde_json::json!({
            "schema": "solstone.import.strava.tile.v1",
            "import_id": "20260810_010000",
            "activity_id": 202,
            "zone": "Asia/Tokyo",
            "tile": { "index": 0, "count": 1, "start": "2026-08-10T08:00:00+09:00", "end": "2026-08-10T08:05:00+09:00", "seconds": 300 },
            "workout": { "name": "Run", "type": "Run", "start": "2026-08-10T08:00:00+09:00", "elapsed_seconds": 300, "moving_seconds": 300, "distance_m": 1000.0, "elevation_gain_m": 0.0, "heart_rate_avg_bpm": null, "heart_rate_max_bpm": null, "power_avg_w": null, "power_weighted_w": null, "calories_kcal": null, "commute": false, "entered_by_hand": false }
        });
        fs::write(
            day_dir_seed.join("070000_300/workout.json"),
            tile_denver.to_string(),
        )
        .unwrap();
        fs::write(
            day_dir_seed.join("080000_300/workout.json"),
            tile_tokyo.to_string(),
        )
        .unwrap();
        let csv_seed = journal_seed.path().join("activities.csv");
        let content_seed =
            make_en_csv_103(&[("301", "Aug 10, 2026, 03:00:00 PM", "Run", 300, 1000.0)]);
        fs::write(&csv_seed, content_seed.as_bytes()).unwrap();
        let (run_seed, _) = run_bound(
            strava_dispatch(&csv_seed, "20260810_160000"),
            journal_seed.path(),
        );
        assert_eq!(run_seed.exit_code, 0);
        let seeded_rec =
            fs::read_to_string(journal_seed.path().join("imports/.strava-zone.json")).unwrap();
        assert!(seeded_rec.contains("America/Denver"));

        // New workout's zone and record match
        let new_tile_str = fs::read_to_string(
            journal_seed
                .path()
                .join("chronicle/20260810/import.strava/090000_300/workout.json"),
        )
        .unwrap();
        let new_tile_json: serde_json::Value = serde_json::from_str(&new_tile_str).unwrap();
        assert_eq!(new_tile_json["zone"], "America/Denver");

        // Third journal: zone Asia/Tokyo, no zone record, two live schema-v1 tiles on 20260810.
        // 070000_300 has "zone":"Mars/Olympus". 080000_300 has "zone":"America/Denver".
        // Import one new workout. The created imports/.strava-zone.json contains America/Denver and does not contain Asia/Tokyo.
        let journal_unp = tempfile::tempdir().unwrap();
        write_custom_zone(journal_unp.path(), "Asia/Tokyo");
        let day_dir_unp = journal_unp.path().join("chronicle/20260810/import.strava");
        fs::create_dir_all(day_dir_unp.join("070000_300")).unwrap();
        fs::create_dir_all(day_dir_unp.join("080000_300")).unwrap();
        let tile_mars = serde_json::json!({
            "schema": "solstone.import.strava.tile.v1",
            "import_id": "20260810_010000",
            "activity_id": 201,
            "zone": "Mars/Olympus",
            "tile": { "index": 0, "count": 1, "start": "2026-08-10T07:00:00-06:00", "end": "2026-08-10T07:05:00-06:00", "seconds": 300 },
            "workout": { "name": "Run", "type": "Run", "start": "2026-08-10T07:00:00-06:00", "elapsed_seconds": 300, "moving_seconds": 300, "distance_m": 1000.0, "elevation_gain_m": 0.0, "heart_rate_avg_bpm": null, "heart_rate_max_bpm": null, "power_avg_w": null, "power_weighted_w": null, "calories_kcal": null, "commute": false, "entered_by_hand": false }
        });
        let tile_denver2 = serde_json::json!({
            "schema": "solstone.import.strava.tile.v1",
            "import_id": "20260810_010000",
            "activity_id": 202,
            "zone": "America/Denver",
            "tile": { "index": 0, "count": 1, "start": "2026-08-10T08:00:00-06:00", "end": "2026-08-10T08:05:00-06:00", "seconds": 300 },
            "workout": { "name": "Run", "type": "Run", "start": "2026-08-10T08:00:00-06:00", "elapsed_seconds": 300, "moving_seconds": 300, "distance_m": 1000.0, "elevation_gain_m": 0.0, "heart_rate_avg_bpm": null, "heart_rate_max_bpm": null, "power_avg_w": null, "power_weighted_w": null, "calories_kcal": null, "commute": false, "entered_by_hand": false }
        });
        fs::write(
            day_dir_unp.join("070000_300/workout.json"),
            tile_mars.to_string(),
        )
        .unwrap();
        fs::write(
            day_dir_unp.join("080000_300/workout.json"),
            tile_denver2.to_string(),
        )
        .unwrap();
        let csv_unp = journal_unp.path().join("activities.csv");
        let content_unp =
            make_en_csv_103(&[("301", "Aug 10, 2026, 09:00:00 AM", "Run", 300, 1000.0)]);
        fs::write(&csv_unp, content_unp.as_bytes()).unwrap();
        let (run_unp, _) = run_bound(
            strava_dispatch(&csv_unp, "20260810_160000"),
            journal_unp.path(),
        );
        assert_eq!(run_unp.exit_code, 0);
        let seeded_rec_unp =
            fs::read_to_string(journal_unp.path().join("imports/.strava-zone.json")).unwrap();
        assert!(seeded_rec_unp.contains("America/Denver"));
        assert!(!seeded_rec_unp.contains("Asia/Tokyo"));
    }

    #[test]
    fn strava_partial_failure_and_recovery() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0)]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let target_seg = journal
            .path()
            .join("chronicle/20260810/import.strava/070000_300");
        let blocker_fn = |p: &Path| {
            let seg = p.join("chronicle/20260810/import.strava/070000_300");
            fs::create_dir_all(seg.join("workout.json")).unwrap();
        };
        let hook1 = StravaRunHook {
            fault: None,
            after_lock: None,
            before_apply: Some(&blocker_fn),
            lock_timeout: None,
            stop_before_finish: false,
            names_model: None,
        };
        let mut selected = None;
        let dispatch1 = strava_dispatch(&csv_file, "20260810_100000");
        let run1 = run_strava_hooked(dispatch1, journal.path(), &mut selected, Some(&hook1));
        assert_ne!(run1.exit_code, 0);
        assert!(journal.path().join("imports/.strava-zone.json").is_file());
        assert!(
            !journal
                .path()
                .join("imports/20260810_100000/manifest.json")
                .exists()
        );

        fs::remove_dir_all(&target_seg).unwrap();

        let (run2, id2) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0, "{}", run2.stderr);
        assert!(run2.stdout.contains("entries_written=1"));
        let manifest_path = journal
            .path()
            .join(format!("imports/{}/manifest.json", id2.unwrap()));
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
        assert_eq!(manifest["entry_count"], 1);
    }

    #[test]
    fn strava_stop_before_finish_and_stream_republish() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[
            ("101", "Aug 10, 2026, 07:00:00 AM", "Run 1", 300, 5000.0),
            ("102", "Aug 10, 2026, 08:00:00 AM", "Run 2", 300, 5000.0),
        ]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let hook1 = StravaRunHook {
            fault: None,
            after_lock: None,
            before_apply: None,
            lock_timeout: None,
            stop_before_finish: true,
            names_model: None,
        };
        let mut selected = None;
        let dispatch1 = strava_dispatch(&csv_file, "20260810_100000");
        let run1 = run_strava_hooked(dispatch1, journal.path(), &mut selected, Some(&hook1));
        assert_eq!(run1.exit_code, 0);

        let (run2, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(run2.stdout.contains("republished="));

        let stream_file = journal
            .path()
            .join("chronicle/20260810/import.strava/080000_300/stream.json");
        fs::remove_file(&stream_file).unwrap();
        let (run3, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_120000"),
            journal.path(),
        );
        assert_eq!(run3.exit_code, 0);
        assert!(stream_file.is_file());

        let mid_marker = journal
            .path()
            .join("chronicle/20260810/import.strava/070000_300/stream.json");
        fs::remove_file(&mid_marker).unwrap();
        let (run4, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_130000"),
            journal.path(),
        );
        assert_eq!(run4.exit_code, 0);
        assert!(run4.stdout.contains("marker_missing_in_chain=1"));
    }

    #[test]
    fn strava_dry_run_preview_tokens() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0)]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let mut dispatch_dry = strava_dispatch(&csv_file, "20260810_100000");
        dispatch_dry.dry_run = true;
        let (run_dry, id_dry) = run_bound(dispatch_dry, journal.path());
        assert_eq!(run_dry.exit_code, 0);
        assert!(id_dry.is_none());
        assert!(run_dry.stdout.contains("1 segment across 1 day"));
        assert!(!journal.path().join("chronicle").exists());
        assert!(!journal.path().join("imports").exists());

        let (run_real, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run_real.exit_code, 0);
        assert!(run_real.stdout.contains("new=1 tiles_to_create=1"));
    }

    #[test]
    fn strava_post_lock_faults_and_lock_unavailable() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0)]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let (init, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_090000"),
            journal.path(),
        );
        assert_eq!(init.exit_code, 0);

        for (idx, (fault_kind, expected_code)) in [
            (strava::FaultKind::WorkoutFile, "strava_tile_unreadable"),
            (strava::FaultKind::DayList, "strava_day_unreadable"),
            (strava::FaultKind::OwnerDeleted, "strava_probe_unreadable"),
            (strava::FaultKind::StreamMarker, "strava_marker_unreadable"),
            (
                strava::FaultKind::StreamRecord,
                "strava_stream_record_unreadable",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let fault = strava::ReadFault {
                kind: fault_kind,
                fail_on: 2,
                seen: std::cell::Cell::new(0),
            };
            let hook = StravaRunHook {
                fault: Some(&fault),
                after_lock: None,
                before_apply: None,
                lock_timeout: None,
                stop_before_finish: false,
                names_model: None,
            };
            let mut selected = None;
            let ts = format!("20260810_10000{}", idx);
            let dispatch = strava_dispatch(&csv_file, &ts);
            let run = run_strava_hooked(dispatch, journal.path(), &mut selected, Some(&hook));
            assert_ne!(run.exit_code, 0);
            assert!(
                run.stderr.contains(expected_code),
                "expected {} in {}",
                expected_code,
                run.stderr
            );
            if fault_kind == strava::FaultKind::DayList {
                assert!(
                    run.stderr.contains("20260810"),
                    "expected day in stderr: {}",
                    run.stderr
                );
            }
            assert!(!journal.path().join("imports").join(&ts).exists());
        }

        let plant_unparseable_marker = |p: &Path| {
            let m = p.join("chronicle/20260810/import.strava/070000_300/stream.json");
            fs::write(m, b"not valid json").unwrap();
        };
        let hook_marker = StravaRunHook {
            fault: None,
            after_lock: Some(&plant_unparseable_marker),
            before_apply: None,
            lock_timeout: None,
            stop_before_finish: false,
            names_model: None,
        };
        let mut selected = None;
        let run_marker = run_strava_hooked(
            strava_dispatch(&csv_file, "20260810_110000"),
            journal.path(),
            &mut selected,
            Some(&hook_marker),
        );
        assert_ne!(run_marker.exit_code, 0);
        assert!(
            run_marker.stderr.contains("strava_marker_unparseable"),
            "{}",
            run_marker.stderr
        );

        // Lock unavailable on separate journal
        let journal_lock = tempfile::tempdir().unwrap();
        write_utc_zone(journal_lock.path());
        let csv_file_lock = journal_lock.path().join("activities.csv");
        fs::write(&csv_file_lock, content.as_bytes()).unwrap();

        let hook_lock = StravaRunHook {
            fault: None,
            after_lock: None,
            before_apply: None,
            lock_timeout: Some(std::time::Duration::from_millis(0)),
            stop_before_finish: false,
            names_model: None,
        };
        let _held_lock = solstone_core_journal_io::locking::hold_lock(
            journal_lock.path().join("imports/.strava"),
            solstone_core_journal_io::locking::LockOptions::default(),
        )
        .unwrap();
        let mut selected = None;
        let run_lock = run_strava_hooked(
            strava_dispatch(&csv_file_lock, "20260810_120000"),
            journal_lock.path(),
            &mut selected,
            Some(&hook_lock),
        );
        assert_ne!(run_lock.exit_code, 0);
        assert!(
            run_lock.stderr.contains("strava_lock_unavailable"),
            "{}",
            run_lock.stderr
        );
    }

    #[test]
    fn strava_midnight_spanning_workout_completed() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities.csv");

        let content = make_en_csv_103(&[(
            "101",
            "Aug 10, 2026, 11:58:00 PM",
            "Midnight Run",
            600,
            5000.0,
        )]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let blocker = |p: &Path| {
            let seg = p.join("chronicle/20260811/import.strava/000300_300");
            fs::create_dir_all(seg.join("workout.json")).unwrap();
        };
        let hook1 = StravaRunHook {
            fault: None,
            after_lock: None,
            before_apply: Some(&blocker),
            lock_timeout: None,
            stop_before_finish: false,
            names_model: None,
        };
        let mut selected = None;
        let run1 = run_strava_hooked(
            strava_dispatch(&csv_file, "20260811_010000"),
            journal.path(),
            &mut selected,
            Some(&hook1),
        );
        assert_ne!(run1.exit_code, 0);

        let seg_dplus1 = journal
            .path()
            .join("chronicle/20260811/import.strava/000300_300");
        fs::remove_dir_all(&seg_dplus1).unwrap();

        let (run2, _) = run_bound(
            strava_dispatch(&csv_file, "20260811_020000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);
        assert!(run2.stdout.contains("complete=1"));
    }

    #[test]
    fn strava_zone_persisted_and_locked_on_first_import() {
        let journal = tempfile::tempdir().unwrap();
        write_custom_zone(journal.path(), "America/Denver");
        let csv_file = journal.path().join("activities.csv");
        let content = make_en_csv_103(&[(
            "701",
            "Aug 10, 2026, 06:30:00 AM",
            "Denver Run",
            300,
            5000.0,
        )]);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let (run1, _) = run_bound(
            strava_dispatch(&csv_file, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);

        let zone_record_path = journal.path().join("imports/.strava-zone.json");
        let zone_record_str = fs::read_to_string(&zone_record_path).unwrap();
        assert!(zone_record_str.contains("America/Denver"));

        // Change journal identity timezone to America/New_York
        write_custom_zone(journal.path(), "America/New_York");

        let content2 = make_en_csv_103(&[(
            "702",
            "Aug 11, 2026, 06:30:00 AM",
            "Second Run",
            300,
            5000.0,
        )]);
        let csv_file2 = journal.path().join("activities2.csv");
        fs::write(&csv_file2, content2.as_bytes()).unwrap();

        let (run2, _) = run_bound(
            strava_dispatch(&csv_file2, "20260811_100000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);

        // Zone record remains America/Denver
        let zone_record_str2 = fs::read_to_string(&zone_record_path).unwrap();
        assert_eq!(zone_record_str, zone_record_str2);
    }

    // A 500-workout run takes most of a minute unoptimized, so it runs with the
    // full suite rather than the routine one.
    #[cfg(feature = "full-tests")]
    #[test]
    fn strava_scale_500_workouts() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file = journal.path().join("activities_scale.csv");

        let base_date = jiff::civil::date(2026, 1, 1);
        let mut row_data = Vec::with_capacity(500);
        let mut id_strings = Vec::with_capacity(500);
        let mut date_strings = Vec::with_capacity(500);
        let mut name_strings = Vec::with_capacity(500);

        for i in 1..=500 {
            let cur_date = base_date + jiff::Span::new().days((i % 100) as i64);
            let date_str = cur_date.strftime("%d %b %Y, 07:00:00").to_string();
            let id_str = format!("{}", 1000 + i);
            let name_str = format!("Workout {i}");
            id_strings.push(id_str);
            date_strings.push(date_str);
            name_strings.push(name_str);
        }

        for i in 0..500 {
            row_data.push((
                id_strings[i].as_str(),
                date_strings[i].as_str(),
                name_strings[i].as_str(),
                300,
                5000.0,
            ));
        }

        let content = make_en_csv_103(&row_data);
        fs::write(&csv_file, content.as_bytes()).unwrap();

        let (run, id) = run_bound(
            strava_dispatch(&csv_file, "20260501_120000"),
            journal.path(),
        );

        assert_eq!(run.exit_code, 0, "{}", run.stderr);
        assert!(id.is_some());
        assert!(run.stdout.contains("entries_written=500"));
    }

    #[test]
    fn strava_deleted_head_publication() {
        let journal = tempfile::tempdir().unwrap();
        write_utc_zone(journal.path());
        let csv_file1 = journal.path().join("activities1.csv");
        let content1 = make_en_csv_103(&[
            ("101", "Aug 10, 2026, 07:00:00 AM", "Run", 300, 5000.0),
            ("102", "Aug 10, 2026, 08:00:00 AM", "Run", 300, 5000.0),
        ]);
        fs::write(&csv_file1, content1.as_bytes()).unwrap();

        let (run1, _) = run_bound(
            strava_dispatch(&csv_file1, "20260810_090000"),
            journal.path(),
        );
        assert_eq!(run1.exit_code, 0);

        let stream_head =
            solstone_core_segment::read_stream_record(journal.path(), "import.strava")
                .unwrap()
                .unwrap();
        assert_eq!(stream_head["last_segment"], "080000_300");
        assert_eq!(stream_head["seq"], 2);

        let targets = vec![
            solstone_core_retention::receipt::Target {
                day: "20260810".into(),
                stream: "import.strava".into(),
                dir: "070000_300".into(),
            },
            solstone_core_retention::receipt::Target {
                day: "20260810".into(),
                stream: "import.strava".into(),
                dir: "080000_300".into(),
            },
        ];
        let outcome = solstone_core_retention::door::remove_segments(
            journal.path(),
            &targets,
            "2026-08-10T12:00:00Z",
            solstone_core_retention::tombstone::RemovalReason::OwnerSegmentDelete,
            "sha256:abc",
        );
        assert!(outcome.halted.is_none());

        // A later download holding only a new workout: what the owner deleted
        // isn't in it, so it stays deleted (one that holds it brings it back).
        let csv_file2 = journal.path().join("activities2.csv");
        let content2 = make_en_csv_103(&[("103", "Aug 10, 2026, 09:00:00 AM", "Run", 300, 5000.0)]);
        fs::write(&csv_file2, content2.as_bytes()).unwrap();

        let (run2, _) = run_bound(
            strava_dispatch(&csv_file2, "20260810_100000"),
            journal.path(),
        );
        assert_eq!(run2.exit_code, 0);

        let marker_103_path = journal
            .path()
            .join("chronicle/20260810/import.strava/090000_300/stream.json");
        let marker_103: serde_json::Value =
            serde_json::from_slice(&fs::read(&marker_103_path).unwrap()).unwrap();
        assert_eq!(marker_103["seq"], 3);
        assert_eq!(marker_103["prev_segment"], "080000_300");
        assert_eq!(marker_103["prev_day"], "20260810");

        assert!(
            !journal
                .path()
                .join("chronicle/20260810/import.strava/070000_300/stream.json")
                .exists()
        );
        assert!(
            !journal
                .path()
                .join("chronicle/20260810/import.strava/080000_300/stream.json")
                .exists()
        );

        record_finished_import(journal.path(), "20260810_100000", 0);

        let pub_record = solstone_core_import::publish::read_publication_record(
            &journal.path().join("imports/20260810_100000"),
        )
        .unwrap()
        .unwrap();
        // The new recording still enters paced discovery, even though the
        // stream's head before it was deleted by the owner.
        assert_eq!(pub_record.day_markers.len(), 1);
        assert_eq!(pub_record.day_markers[0].day, "20260810");
        assert!(pub_record.segments.iter().any(|row| {
            row.segment == "090000_300"
                && matches!(
                    row.outcome,
                    solstone_core_import::publish::SegmentBindingOutcome::Bound { .. }
                )
        }));
    }

    #[test]
    fn office_document_preview_and_import_succeed_when_pdf_and_model_seams_fail_prepare() {
        use std::io::{Cursor, Write};
        use zip::CompressionMethod;
        use zip::write::SimpleFileOptions;

        struct BrokenModel;
        impl document::DocumentModelClient for BrokenModel {
            fn prepare(&self) -> Result<(), String> {
                Err("no model binary".to_owned())
            }
            fn execute(
                &self,
                _request: &solstone_core_generate::GenerateRequest,
            ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
            {
                panic!("Office document import must not call model");
            }
        }

        let mut buf = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for (name, data) in [
                (
                    "[Content_Types].xml",
                    &br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#[..],
                ),
                (
                    "_rels/.rels",
                    &br#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#[..],
                ),
                (
                    "word/document.xml",
                    &br#"<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Registry Office import without PDFium.</w:t></w:r></w:p></w:body></w:document>"#[..],
                ),
            ] {
                writer.start_file(name, opts).unwrap();
                writer.write_all(data).unwrap();
            }
            writer.finish().unwrap();
        }
        let journal = tempfile::tempdir().unwrap();
        let docx_path = journal.path().join("memo.docx");
        fs::write(&docx_path, buf.into_inner()).unwrap();

        let dispatch = RegistryDispatch {
            source: RegistrySource::Document,
            media: docx_path,
            timestamp: "20260812_100000".to_owned(),
            dry_run: false,
            json: false,
            owner_timestamp: Some("20260812_100000".to_owned()),
            fallback_timestamp: None,
            force: false,
            facet: crate::cli_argv::ImportFacet::None,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        };
        let pdf = document::UnavailablePdfWorker::new("missing solstone-core-pdf");
        let model = BrokenModel;
        let reindex = IndexScan {
            journal: journal.path().to_path_buf(),
        };
        let seams = SourceSeams {
            pdf: &pdf,
            model: &model,
            image: &solstone_core_import_sources::NullWireClient,
            reindex: &reindex,
        };
        let planned = preview_size(&dispatch, journal.path(), &seams)
            .expect("preview_size for .docx must not require PDFium");
        assert_eq!(planned.recordings.len(), 1);

        let mut selected = None;
        let cli = run_document(dispatch, journal.path(), &mut selected, &seams);
        assert_eq!(
            cli.exit_code, 0,
            "stderr={} stdout={}",
            cli.stderr, cli.stdout
        );
        let seg_dir = journal
            .path()
            .join("chronicle/20260812/import.document/100000_0");
        assert!(seg_dir.join("document_transcript.md").is_file());
        assert!(
            fs::read_to_string(seg_dir.join("document_transcript.md"))
                .unwrap()
                .contains("Registry Office import without PDFium.")
        );
    }

    #[test]
    fn registry_already_saved_skips_preserve_json_flag() {
        let journal = tempfile::tempdir().unwrap();
        let media = journal.path().join("already_saved.export");
        fs::write(&media, b"seeded already-imported payload").unwrap();
        let hash = solstone_core_import::hash_source(&media)
            .unwrap()
            .into_inner();
        let import_dir = journal.path().join("imports/seeded");
        fs::create_dir_all(&import_dir).unwrap();
        fs::write(
            import_dir.join("manifest.json"),
            format!(r#"{{"source_hash":"{hash}","entry_count":1}}"#),
        )
        .unwrap();

        struct UnusedModel;
        impl document::DocumentModelClient for UnusedModel {
            fn prepare(&self) -> Result<(), String> {
                unreachable!("already-saved skip must not prepare model")
            }
            fn execute(
                &self,
                _request: &solstone_core_generate::GenerateRequest,
            ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
            {
                unreachable!("already-saved skip must not execute model")
            }
        }

        let pdf = document::UnavailablePdfWorker::new("unused");
        let model = UnusedModel;
        let reindex = IndexScan {
            journal: journal.path().to_path_buf(),
        };
        let seams = SourceSeams {
            pdf: &pdf,
            model: &model,
            image: &solstone_core_import_sources::NullWireClient,
            reindex: &reindex,
        };

        let make_dispatch = |source: RegistrySource, json: bool| RegistryDispatch {
            source,
            media: media.clone(),
            timestamp: "20261211_131314".to_owned(),
            dry_run: false,
            json,
            owner_timestamp: Some("20261211_131314".to_owned()),
            fallback_timestamp: None,
            force: false,
            facet: crate::cli_argv::ImportFacet::None,
            listed_moves_shown: None,
            bulk_selection: Default::default(),
        };

        for json in [false, true] {
            let mut selected = None;
            let runs = [
                (
                    "run_save",
                    run_save(
                        make_dispatch(RegistrySource::Ics, json),
                        journal.path(),
                        &mut selected,
                    ),
                ),
                (
                    "run_apple_notes",
                    run_apple_notes(
                        make_dispatch(RegistrySource::AppleNotes, json),
                        journal.path(),
                        &mut selected,
                        &seams,
                    ),
                ),
                (
                    "run_entry_journal",
                    run_entry_journal(
                        make_dispatch(RegistrySource::AppleJournal, json),
                        journal.path(),
                        &mut selected,
                        &seams,
                    ),
                ),
                (
                    "run_evernote",
                    run_evernote(
                        make_dispatch(RegistrySource::Evernote, json),
                        journal.path(),
                        &mut selected,
                        &seams,
                    ),
                ),
            ];
            for (label, run) in runs {
                assert_eq!(run.exit_code, 0, "{label} json={json}: {}", run.stderr);
                assert!(run.stderr.is_empty(), "{label} json={json}: {}", run.stderr);
                if json {
                    assert_eq!(
                        serde_json::from_str::<serde_json::Value>(&run.stdout).unwrap_or_else(
                            |e| panic!("{label}: invalid JSON {e}: {}", run.stdout)
                        ),
                        serde_json::json!({
                            "status": "skipped",
                            "reason": "already_imported"
                        }),
                        "{label}"
                    );
                } else {
                    assert!(
                        run.stdout
                            .starts_with("Import skipped: this file was already imported"),
                        "{label}: stdout={}",
                        run.stdout
                    );
                }
            }
        }
    }
}
