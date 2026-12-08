// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Apple PhotoKit input adapter for the shared source-neutral photo selector.
//!
//! All Apple PhotoKit smart-album subtype checks, iCloud Shared Album checks,
//! smart-album drift validation, and projection back to the legacy
//! [`AssetDecision`] persistence shape live here so [`crate::selection`] stays
//! completely source-neutral.

use std::collections::{BTreeMap, BTreeSet};

use solstone_core_format::photo_collection::{
    CandidateAuthorship, CaptureTimePrecision, CloudAvailability,
};

use crate::geo::{GeoResolver, parse_rfc3339_timestamp, parse_utc_ts};
use crate::selection::{
    CandidateCaptureTime, SelectionCandidate, UndatedPolicy, canonical_sha256, select_candidates,
};
use crate::types::{
    ALBUM_CLOUD_SHARED, ALBUM_REGULAR, AppleSmartAlbumMode, AssetDecision, OwnerCorrections,
    SMART_CAPTURED_BY_ME, SMART_HIDDEN, SMART_RECENTLY_SAVED, SMART_RECENTS, SMART_REFERENCE,
    SMART_SCREENSHOTS, ScanAssetRow, SelectionConfig, SelectionOutput, SelectionSummary,
    SmartAlbumCatalogEntry,
};

/// Raised loudly when Apple's smart-album subtypes drift or disappear.
/// Never silently drops photos on subtype drift.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmartAlbumContractError(pub String);

impl std::fmt::Display for SmartAlbumContractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SmartAlbumContractError {}

/// Check whether an asset belongs to a specific PhotoKit smart album subtype.
#[must_use]
pub fn has_smart_album(row: &ScanAssetRow, subtype: i64) -> bool {
    row.albums
        .iter()
        .any(|a| a.kind == "smart" && a.subtype == subtype)
}

/// Whether the asset is hidden via flag or PhotoKit's Hidden smart album (`205`).
#[must_use]
pub fn is_hidden_asset(row: &ScanAssetRow) -> bool {
    row.hidden || has_smart_album(row, SMART_HIDDEN)
}

/// Return sorted unique user album IDs (`subtype == 2` when `regular_only`).
#[must_use]
pub fn user_album_ids(row: &ScanAssetRow, regular_only: bool) -> Vec<String> {
    let mut set = BTreeSet::new();
    for a in &row.albums {
        if a.kind != "user" {
            continue;
        }
        if regular_only && a.subtype != ALBUM_REGULAR {
            continue;
        }
        set.insert(a.id.clone());
    }
    set.into_iter().collect()
}

/// Whether the asset belongs to an iCloud Shared Album (`subtype == 101`).
#[must_use]
pub fn is_cloud_shared(row: &ScanAssetRow) -> bool {
    row.albums
        .iter()
        .any(|a| a.kind == "user" && a.subtype == ALBUM_CLOUD_SHARED)
}

/// Return deterministic list of owner-mark signals present on this PhotoKit asset.
#[must_use]
pub fn extract_owner_marks(row: &ScanAssetRow, owner_override: bool) -> Vec<String> {
    let mut marks = Vec::new();
    if row.favorite {
        marks.push("favorite".to_owned());
    }
    if row.edited {
        marks.push("edited".to_owned());
    }
    let rating = row.rating.filter(|r| *r > 0.0).or_else(|| {
        row.extended
            .as_ref()
            .and_then(|e| e.rating)
            .filter(|r| *r > 0.0)
    });
    if rating.is_some() {
        marks.push("rating".to_owned());
    }
    if row
        .extended
        .as_ref()
        .and_then(|e| e.caption.as_deref())
        .is_some_and(|c| !c.trim().is_empty())
    {
        marks.push("caption".to_owned());
    }
    if row
        .extended
        .as_ref()
        .is_some_and(|e| e.keywords.iter().any(|k| !k.trim().is_empty()))
    {
        marks.push("keywords".to_owned());
    }
    if !user_album_ids(row, true).is_empty() {
        marks.push("user_album".to_owned());
    }
    if owner_override {
        marks.push("owner_rule".to_owned());
    }
    marks
}

/// Caller context used by [`resolve_smart_album_mode`] so OS 27+ subtype drift
/// still fails loudly while pre-OS-27 Apple libraries use deterministic fallback modes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SmartAlbumContractOptions {
    /// Explicit Apple OS major version reported by the client (e.g. `26`, `27`, `15`).
    pub os_major: Option<u32>,
    /// Explicit Apple client platform (`"ios"`, `"ipados"`, `"macos"`), ASCII lowercase.
    pub client_platform: Option<String>,
    /// Require `'Captured by Me'` (`1000000220`) — set for strict checks and for any
    /// device that has already demonstrated `CapturedByMe` support.
    pub require_captured_by_me: bool,
    /// Require `'Recently Saved'` (`1000000218`) — set for strict checks and for any
    /// device that has already demonstrated `Recently Saved` support.
    pub require_recently_saved: bool,
}

impl SmartAlbumContractOptions {
    /// Strict OS 27+ contract requiring both `'Captured by Me'` and `'Recently Saved'`.
    #[must_use]
    pub const fn strict() -> Self {
        Self {
            os_major: None,
            client_platform: None,
            require_captured_by_me: true,
            require_recently_saved: true,
        }
    }
}

/// Normalize an optional client platform string (`"ios"`, `"ipados"`, `"macos"`).
#[must_use]
pub fn normalize_client_platform(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_ascii_lowercase())
    }
}

/// Whether any scanned row carries `'Captured by Me'` (`1000000220`).
#[must_use]
pub fn rows_contain_captured_by_me(rows: &[ScanAssetRow]) -> bool {
    rows.iter()
        .any(|r| has_smart_album(r, SMART_CAPTURED_BY_ME))
}

/// Whether any scanned row carries `'Recently Saved'` (`1000000218`).
#[must_use]
pub fn rows_contain_recently_saved(rows: &[ScanAssetRow]) -> bool {
    rows.iter()
        .any(|r| has_smart_album(r, SMART_RECENTLY_SAVED))
}

fn is_cloud_shared_effective(row: &ScanAssetRow) -> bool {
    is_cloud_shared(row) || row.source_type.as_deref() == Some("cloud_shared")
}

fn is_itunes_synced(row: &ScanAssetRow) -> bool {
    row.source_type.as_deref() == Some("itunes_synced")
}

/// Fail loudly if Apple renumbers or drops `'Captured by Me'` (`1000000220`)
/// or `'Recently Saved'` (`1000000218`). Never silently drops photos.
pub fn validate_smart_album_contract(
    rows: &[ScanAssetRow],
    smart_catalog: Option<&[SmartAlbumCatalogEntry]>,
) -> Result<(), SmartAlbumContractError> {
    resolve_smart_album_mode(rows, smart_catalog, &SmartAlbumContractOptions::strict()).map(|_| ())
}

/// Validate an Apple PhotoKit smart-album catalog and scanned rows and resolve
/// the highest-fidelity supported [`AppleSmartAlbumMode`].
///
/// Enforces title-to-subtype drift checks across both the smart-album catalog
/// and row memberships, keeps `'Captured by Me'` (`1000000220`) mandatory on
/// OS 27+ (or whenever `SMART_REFERENCE` `1000000221` is present or the device
/// previously reported it), permits `RecentsMinusSaved` (`209` \ `1000000218`)
/// on pre-OS-27 Apple OSes, and permits `RecentsOnly` strictly for explicit
/// `macos` `15..26` clients lacking `1000000218`.
pub fn resolve_smart_album_mode(
    rows: &[ScanAssetRow],
    smart_catalog: Option<&[SmartAlbumCatalogEntry]>,
    opts: &SmartAlbumContractOptions,
) -> Result<AppleSmartAlbumMode, SmartAlbumContractError> {
    let mut seen_smart_subtypes: BTreeMap<i64, BTreeSet<String>> = BTreeMap::new();
    if let Some(catalog) = smart_catalog {
        for entry in catalog {
            let title = entry
                .title
                .as_deref()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            seen_smart_subtypes
                .entry(entry.subtype)
                .or_default()
                .insert(title);
        }
    }

    let check_title_drift =
        |seen: &BTreeMap<i64, BTreeSet<String>>| -> Result<(), SmartAlbumContractError> {
            for (st, titles) in seen {
                if *st != SMART_CAPTURED_BY_ME && titles.contains("captured by me") {
                    return Err(SmartAlbumContractError(format!(
                        "Smart album 'Captured by Me' appeared under unexpected subtype {st} (expected {SMART_CAPTURED_BY_ME})."
                    )));
                }
                if *st != SMART_RECENTLY_SAVED && titles.contains("recently saved") {
                    return Err(SmartAlbumContractError(format!(
                        "Smart album 'Recently Saved' appeared under unexpected subtype {st} (expected {SMART_RECENTLY_SAVED})."
                    )));
                }
                if *st != SMART_RECENTS && titles.contains("recents") {
                    return Err(SmartAlbumContractError(format!(
                        "Smart album 'Recents' appeared under unexpected subtype {st} (expected {SMART_RECENTS})."
                    )));
                }
            }
            Ok(())
        };

    check_title_drift(&seen_smart_subtypes)?;

    let mode = if let Some(catalog) = smart_catalog {
        let subtypes: BTreeSet<i64> = catalog.iter().map(|c| c.subtype).collect();
        let has_cbm = subtypes.contains(&SMART_CAPTURED_BY_ME);
        let has_saved = subtypes.contains(&SMART_RECENTLY_SAVED);
        let has_recents = subtypes.contains(&SMART_RECENTS);
        let has_reference = subtypes.contains(&SMART_REFERENCE);
        let expects_cbm =
            opts.require_captured_by_me || opts.os_major.is_some_and(|v| v >= 27) || has_reference;
        let normalized_platform = opts
            .client_platform
            .as_deref()
            .and_then(normalize_client_platform);
        let allows_recents_only = !expects_cbm
            && !opts.require_recently_saved
            && opts.os_major.is_some_and(|v| (15..26).contains(&v))
            && normalized_platform.as_deref() == Some("macos");

        match (has_cbm, has_saved) {
            (true, true) => AppleSmartAlbumMode::CapturedByMe,
            (true, false) => {
                return Err(SmartAlbumContractError(format!(
                    "Expected smart album subtype {SMART_RECENTLY_SAVED} ('Recently Saved') missing from smart album catalog."
                )));
            }
            (false, true) => {
                if expects_cbm {
                    return Err(SmartAlbumContractError(format!(
                        "Expected smart album subtype {SMART_CAPTURED_BY_ME} ('Captured by Me') missing from smart album catalog."
                    )));
                }
                if !has_recents {
                    return Err(SmartAlbumContractError(format!(
                        "Expected smart album subtype {SMART_RECENTS} ('Recents') missing from smart album catalog."
                    )));
                }
                AppleSmartAlbumMode::RecentsMinusSaved
            }
            (false, false) => {
                if has_recents && allows_recents_only {
                    AppleSmartAlbumMode::RecentsOnly
                } else {
                    return Err(SmartAlbumContractError(format!(
                        "Expected smart album subtype {SMART_CAPTURED_BY_ME} ('Captured by Me') missing from smart album catalog."
                    )));
                }
            }
        }
    } else {
        // Legacy catalog-less inputs always resolve strictly to CapturedByMe.
        AppleSmartAlbumMode::CapturedByMe
    };

    let mut cbm_count = 0usize;
    let mut saved_count = 0usize;
    let mut recents_count = 0usize;
    let mut unexplained_recents_stills = 0usize;
    let mut explained_burst_ids: BTreeSet<&str> = BTreeSet::new();

    for row in rows {
        let mut is_cbm = false;
        let mut is_saved = false;
        let mut is_recents = false;
        let mut is_ss_album = false;
        for a in &row.albums {
            if a.kind == "smart" {
                let title = a.title.as_deref().unwrap_or("").trim().to_ascii_lowercase();
                seen_smart_subtypes
                    .entry(a.subtype)
                    .or_default()
                    .insert(title);
                if a.subtype == SMART_CAPTURED_BY_ME {
                    is_cbm = true;
                } else if a.subtype == SMART_RECENTLY_SAVED {
                    is_saved = true;
                } else if a.subtype == SMART_RECENTS {
                    is_recents = true;
                } else if a.subtype == SMART_SCREENSHOTS {
                    is_ss_album = true;
                }
            }
        }
        if is_cbm {
            cbm_count += 1;
        }
        if is_saved {
            saved_count += 1;
        }
        if is_recents {
            recents_count += 1;
        }
        if mode == AppleSmartAlbumMode::CapturedByMe {
            if !is_cbm
                && is_recents
                && !is_saved
                && !row.hidden
                && row.media_type == "photo"
                && !row.screenshot
                && !is_ss_album
                && !is_cloud_shared(row)
            {
                unexplained_recents_stills += 1;
            }
        } else if row.represents_burst
            && let Some(bid) = row.burst_identifier.as_deref()
        {
            let in_explained_bucket = is_recents
                || (mode == AppleSmartAlbumMode::RecentsMinusSaved && is_saved)
                || is_cloud_shared_effective(row)
                || is_itunes_synced(row);
            if in_explained_bucket {
                explained_burst_ids.insert(bid);
            }
        }
    }

    check_title_drift(&seen_smart_subtypes)?;

    match mode {
        AppleSmartAlbumMode::CapturedByMe => {
            if !rows.is_empty() && cbm_count == 0 && unexplained_recents_stills > 0 {
                return Err(SmartAlbumContractError(format!(
                    "Smart album subtype {SMART_CAPTURED_BY_ME} matched 0 assets while Recents ({SMART_RECENTS}) \
                     contains {unexplained_recents_stills} non-screenshot, non-saved still photos. \
                     Refusing to silently drop photos."
                )));
            }
        }
        AppleSmartAlbumMode::RecentsMinusSaved | AppleSmartAlbumMode::RecentsOnly => {
            if cbm_count > 0 {
                return Err(SmartAlbumContractError(format!(
                    "Smart album subtype {SMART_CAPTURED_BY_ME} ('Captured by Me') appeared on scanned rows \
                     but was missing from smart album catalog."
                )));
            }
            if mode == AppleSmartAlbumMode::RecentsOnly && saved_count > 0 {
                return Err(SmartAlbumContractError(format!(
                    "Smart album subtype {SMART_RECENTLY_SAVED} ('Recently Saved') appeared on scanned rows \
                     but was missing from smart album catalog."
                )));
            }
            if !rows.is_empty() && recents_count == 0 {
                let mut unexplained_user_stills = 0usize;
                for row in rows {
                    let is_saved = has_smart_album(row, SMART_RECENTLY_SAVED);
                    let is_recents = has_smart_album(row, SMART_RECENTS);
                    let is_ss = row.screenshot || has_smart_album(row, SMART_SCREENSHOTS);
                    let is_explained_burst_non_pick = !row.represents_burst
                        && row
                            .burst_identifier
                            .as_deref()
                            .is_some_and(|bid| explained_burst_ids.contains(bid));
                    if !is_hidden_asset(row)
                        && row.media_type == "photo"
                        && !is_ss
                        && !(mode == AppleSmartAlbumMode::RecentsMinusSaved && is_saved)
                        && !is_cloud_shared_effective(row)
                        && !is_itunes_synced(row)
                        && !is_recents
                        && !is_explained_burst_non_pick
                    {
                        unexplained_user_stills += 1;
                    }
                }
                if unexplained_user_stills > 0 {
                    return Err(SmartAlbumContractError(format!(
                        "Smart album subtype {SMART_RECENTS} ('Recents') matched 0 assets while \
                         {unexplained_user_stills} non-screenshot, non-shared still photos exist. \
                         Refusing to silently drop photos."
                    )));
                }
            }
        }
    }

    Ok(mode)
}

/// Preserved Apple PhotoKit flags attached to each adapted candidate so
/// [`select_library_rows`] projects back to the exact legacy [`AssetDecision`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AppleMembershipFlags {
    in_cbm: bool,
    in_saved: bool,
    in_cloud_shared: bool,
}

/// Validate the strict Apple smart-album contract and adapt scanned PhotoKit rows into
/// source-neutral [`SelectionCandidate`] inputs.
pub fn adapt_library_rows(
    rows: &[ScanAssetRow],
    smart_catalog: Option<&[SmartAlbumCatalogEntry]>,
) -> Result<Vec<SelectionCandidate>, SmartAlbumContractError> {
    adapt_library_rows_with_options(rows, smart_catalog, &SmartAlbumContractOptions::strict())
        .map(|(candidates, _)| candidates)
}

/// Validate Apple PhotoKit metadata with explicit OS/device expectations and adapt
/// scanned rows into source-neutral [`SelectionCandidate`] inputs.
pub fn adapt_library_rows_with_options(
    rows: &[ScanAssetRow],
    smart_catalog: Option<&[SmartAlbumCatalogEntry]>,
    opts: &SmartAlbumContractOptions,
) -> Result<(Vec<SelectionCandidate>, AppleSmartAlbumMode), SmartAlbumContractError> {
    let mode = resolve_smart_album_mode(rows, smart_catalog, opts)?;
    let candidates = rows.iter().map(|r| adapt_row_for_mode(r, mode)).collect();
    Ok((candidates, mode))
}

fn adapt_row_for_mode(row: &ScanAssetRow, mode: AppleSmartAlbumMode) -> SelectionCandidate {
    let in_cbm = has_smart_album(row, SMART_CAPTURED_BY_ME);
    let in_saved = has_smart_album(row, SMART_RECENTLY_SAVED);
    let in_recents = has_smart_album(row, SMART_RECENTS);
    let (authorship, anchors_own_context, exclusion_detail) = match mode {
        AppleSmartAlbumMode::CapturedByMe => {
            let in_shared = is_cloud_shared(row);
            // Preserve exact precedence for dual-tagged `in_cbm && in_saved`: `Saved`
            // wins Pass 1 admission/exclusion while `anchors_own_context` tracks `in_cbm`
            // independently for burst representatives, routine places, and ±2 h windows.
            let (auth, detail) = if in_saved {
                (
                    CandidateAuthorship::Saved,
                    Some("In 'Recently Saved' smart album (1000000218)".to_owned()),
                )
            } else if in_cbm {
                (CandidateAuthorship::ConfirmedOwn, None)
            } else if in_shared {
                (
                    CandidateAuthorship::Shared,
                    Some("In iCloud Shared Album (subtype 101), not Captured by Me".to_owned()),
                )
            } else {
                (
                    CandidateAuthorship::NotOwnerCaptured,
                    Some("Not in 'Captured by Me' smart album (1000000220)".to_owned()),
                )
            };
            (auth, in_cbm, detail)
        }
        AppleSmartAlbumMode::RecentsMinusSaved => {
            if in_saved {
                // `anchors_own_context` stays false even when `in_recents && in_saved`
                // and even when owner-marked, so saved items never open ±2 h windows.
                (
                    CandidateAuthorship::Saved,
                    false,
                    Some("In 'Recently Saved' smart album (1000000218)".to_owned()),
                )
            } else if is_cloud_shared_effective(row) {
                (
                    CandidateAuthorship::Shared,
                    false,
                    Some("In iCloud Shared Album (subtype 101)".to_owned()),
                )
            } else if is_itunes_synced(row) {
                (
                    CandidateAuthorship::NotOwnerCaptured,
                    false,
                    Some("Synced from computer (not in device capture library)".to_owned()),
                )
            } else if in_recents {
                (CandidateAuthorship::PersonalCollection, true, None)
            } else {
                (
                    CandidateAuthorship::NotOwnerCaptured,
                    false,
                    Some("Not in 'Recents' smart album (209)".to_owned()),
                )
            }
        }
        AppleSmartAlbumMode::RecentsOnly => {
            if is_cloud_shared_effective(row) {
                (
                    CandidateAuthorship::Shared,
                    false,
                    Some("In iCloud Shared Album (subtype 101)".to_owned()),
                )
            } else if is_itunes_synced(row) {
                (
                    CandidateAuthorship::NotOwnerCaptured,
                    false,
                    Some("Synced from computer (not in device capture library)".to_owned()),
                )
            } else if in_recents {
                (CandidateAuthorship::PersonalCollection, true, None)
            } else {
                (
                    CandidateAuthorship::NotOwnerCaptured,
                    false,
                    Some("Not in 'Recents' smart album (209)".to_owned()),
                )
            }
        }
    };

    let capture_time = match row
        .captured_at
        .as_deref()
        .and_then(|raw| parse_rfc3339_timestamp(raw).map(|ts| (raw.to_owned(), ts)))
    {
        Some((raw, timestamp)) => CandidateCaptureTime::ExactInstant {
            raw,
            timestamp,
            recorded_offset_seconds: None,
            precision: CaptureTimePrecision::Second,
        },
        None => CandidateCaptureTime::Missing {
            legacy_raw: row.captured_at.clone(),
            legacy_ts: parse_utc_ts(row.captured_at.as_deref()),
        },
    };

    SelectionCandidate {
        id: row.id.clone(),
        cloud_id: row.cloud_id.clone(),
        media_type: row.media_type.clone(),
        capture_time,
        location: row.location.clone(),
        authorship,
        anchors_own_context,
        hidden: is_hidden_asset(row),
        screenshot: row.screenshot || has_smart_album(row, SMART_SCREENSHOTS),
        rejected_rating: false,
        base_owner_marks: extract_owner_marks(row, false),
        correction_album_ids: user_album_ids(row, false),
        burst_identifier: row.burst_identifier.clone(),
        represents_burst: row.represents_burst,
        burst_selection: row.burst_selection,
        availability: CloudAvailability::LocalAvailable,
        exclusion_detail,
    }
}

/// Validate strict PhotoKit smart-album metadata, execute the shared source-neutral
/// selector, and project results into the legacy [`SelectionOutput`] shape with
/// identical canonical SHA-256 digests.
pub fn select_library_rows(
    rows: &[ScanAssetRow],
    config: &SelectionConfig,
    corrections: &OwnerCorrections,
    smart_catalog: Option<&[SmartAlbumCatalogEntry]>,
    resolver: &GeoResolver,
) -> Result<SelectionOutput, SmartAlbumContractError> {
    select_library_rows_with_options(
        rows,
        config,
        corrections,
        smart_catalog,
        &SmartAlbumContractOptions::strict(),
        resolver,
    )
    .map(|(out, _)| out)
}

/// Validate PhotoKit smart-album metadata with caller expectations, execute the
/// shared source-neutral selector, and return both [`SelectionOutput`] and the
/// resolved [`AppleSmartAlbumMode`].
pub fn select_library_rows_with_options(
    rows: &[ScanAssetRow],
    config: &SelectionConfig,
    corrections: &OwnerCorrections,
    smart_catalog: Option<&[SmartAlbumCatalogEntry]>,
    opts: &SmartAlbumContractOptions,
    resolver: &GeoResolver,
) -> Result<(SelectionOutput, AppleSmartAlbumMode), SmartAlbumContractError> {
    let (candidates, mode) = adapt_library_rows_with_options(rows, smart_catalog, opts)?;
    let flags_by_id: BTreeMap<&str, AppleMembershipFlags> = rows
        .iter()
        .map(|r| {
            (
                r.id.as_str(),
                AppleMembershipFlags {
                    in_cbm: has_smart_album(r, SMART_CAPTURED_BY_ME),
                    in_saved: has_smart_album(r, SMART_RECENTLY_SAVED),
                    in_cloud_shared: if mode == AppleSmartAlbumMode::CapturedByMe {
                        is_cloud_shared(r)
                    } else {
                        is_cloud_shared_effective(r)
                    },
                },
            )
        })
        .collect();

    let out = select_candidates(
        &candidates,
        config,
        corrections,
        UndatedPolicy::LegacyEpochGroup,
        resolver,
    );

    let decisions: Vec<AssetDecision> = out
        .decisions
        .into_iter()
        .map(|d| {
            let flags = flags_by_id
                .get(d.id.as_str())
                .copied()
                .unwrap_or(AppleMembershipFlags {
                    in_cbm: false,
                    in_saved: false,
                    in_cloud_shared: false,
                });
            AssetDecision {
                id: d.id,
                cloud_id: d.cloud_id,
                media_type: d.media_type,
                captured_at: d.captured_at,
                captured_ts: d.captured_ts,
                local_date: d.local_date,
                local_iso: d.local_iso,
                local_hm: d.local_hm,
                timezone: d.timezone,
                tz_source: d.tz_source,
                utc_offset_seconds: d.utc_offset_seconds,
                coarse_place: d.coarse_place,
                place_cluster_id: d.place_cluster_id,
                away_from_routine: d.away_from_routine,
                in_cbm: flags.in_cbm,
                in_saved: flags.in_saved,
                in_cloud_shared: flags.in_cloud_shared,
                admitted_via_owner_mark: d.admitted_via_owner_mark,
                admitted_via_mark_source: d.admitted_via_mark_source,
                screenshot: d.screenshot,
                owner_marked: d.owner_marked,
                owner_marks: d.owner_marks,
                decision: d.decision,
                reason: d.reason,
                detail: d.detail,
                moment_id: d.moment_id,
                collapsed_into: d.collapsed_into,
                near_moment_id: d.near_moment_id,
            }
        })
        .collect();

    let summary = SelectionSummary {
        decisions_sha256: canonical_sha256(&decisions),
        ..out.summary
    };

    Ok((
        SelectionOutput {
            summary,
            decisions,
            left_out: out.left_out,
            moments: out.moments,
            routine_places: out.routine_places,
        },
        mode,
    ))
}

/// One paired device's persisted scan inventory paired with its own smart-album catalog
/// and OS contract expectations.
#[derive(Clone, Copy, Debug)]
pub struct DeviceScanSlice<'a> {
    pub cid: &'a str,
    pub rows: &'a [ScanAssetRow],
    pub smart_catalog: Option<&'a [SmartAlbumCatalogEntry]>,
    pub opts: &'a SmartAlbumContractOptions,
}

/// Canonical asset ID and the per-device PhotoKit local IDs mapped into it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergedAssetAlias {
    pub canonical_id: String,
    pub cloud_id: Option<String>,
    pub device_local_ids: BTreeMap<String, String>,
}

/// Deterministic output of [`select_multi_device_library_rows`].
#[derive(Clone, Debug)]
pub struct MergedLibrarySelection {
    pub output: SelectionOutput,
    /// One canonical [`ScanAssetRow`] per merged candidate, keyed by `canonical_id`.
    pub merged_rows: Vec<ScanAssetRow>,
    /// Canonical-to-device local-ID aliases for lease routing, copy lookup, and `can_report_gone`.
    pub aliases: BTreeMap<String, MergedAssetAlias>,
    /// Resolved smart-album mode per contributing `cid`.
    pub device_modes: BTreeMap<String, AppleSmartAlbumMode>,
    /// Highest smart-album mode across all contributing devices.
    pub highest_mode: AppleSmartAlbumMode,
}

fn non_empty_cloud_id(raw: Option<&str>) -> Option<&str> {
    raw.filter(|s| !s.is_empty())
}

fn row_metadata_richness(row: &ScanAssetRow) -> usize {
    let mut score = 0usize;
    if let Some(ext) = row.extended.as_ref() {
        if ext.caption.as_deref().is_some_and(|c| !c.trim().is_empty()) {
            score += 4;
        }
        if ext.keywords.iter().any(|k| !k.trim().is_empty()) {
            score += 2;
        }
        if ext.rating.is_some_and(|r| r > 0.0) {
            score += 2;
        }
        if ext
            .original_filename
            .as_deref()
            .is_some_and(|f| !f.trim().is_empty())
        {
            score += 1;
        }
        if ext.camera.as_deref().is_some_and(|c| !c.trim().is_empty()) {
            score += 1;
        }
    }
    if row.rating.is_some_and(|r| r > 0.0) {
        score += 2;
    }
    if row.location.is_some() {
        score += 1;
    }
    score
}

fn fill_missing_extended_metadata(winner: &mut ScanAssetRow, donor: &ScanAssetRow) {
    if winner.location.is_none() && donor.location.is_some() {
        winner.location = donor.location.clone();
    }
    if let Some(donor_ext) = donor.extended.as_ref() {
        match winner.extended.as_mut() {
            None => winner.extended = Some(donor_ext.clone()),
            Some(win_ext) => {
                if win_ext
                    .caption
                    .as_deref()
                    .is_none_or(|s| s.trim().is_empty())
                    && donor_ext
                        .caption
                        .as_deref()
                        .is_some_and(|s| !s.trim().is_empty())
                {
                    win_ext.caption = donor_ext.caption.clone();
                }
                if win_ext.keywords.is_empty() && !donor_ext.keywords.is_empty() {
                    win_ext.keywords = donor_ext.keywords.clone();
                }
                if win_ext.rating.is_none() && donor_ext.rating.is_some() {
                    win_ext.rating = donor_ext.rating;
                }
                if win_ext
                    .original_filename
                    .as_deref()
                    .is_none_or(|s| s.trim().is_empty())
                    && donor_ext
                        .original_filename
                        .as_deref()
                        .is_some_and(|s| !s.trim().is_empty())
                {
                    win_ext.original_filename = donor_ext.original_filename.clone();
                }
                if win_ext
                    .camera
                    .as_deref()
                    .is_none_or(|s| s.trim().is_empty())
                    && donor_ext
                        .camera
                        .as_deref()
                        .is_some_and(|s| !s.trim().is_empty())
                {
                    win_ext.camera = donor_ext.camera.clone();
                }
            }
        }
    }
}

fn membership_flags(row: &ScanAssetRow, mode: AppleSmartAlbumMode) -> AppleMembershipFlags {
    AppleMembershipFlags {
        in_cbm: has_smart_album(row, SMART_CAPTURED_BY_ME),
        in_saved: has_smart_album(row, SMART_RECENTLY_SAVED),
        in_cloud_shared: if mode == AppleSmartAlbumMode::CapturedByMe {
            is_cloud_shared(row)
        } else {
            is_cloud_shared_effective(row)
        },
    }
}

fn disambiguate_local_id(cid_key: &str, local_id: &str, used: &BTreeSet<String>) -> String {
    let base = format!("dev:{cid_key}:{local_id}");
    if !used.contains(&base) {
        return base;
    }
    let mut seq = 2usize;
    loop {
        let candidate = format!("{base}#{seq}");
        if !used.contains(&candidate) {
            return candidate;
        }
        seq += 1;
    }
}

/// Validate and adapt each paired Apple device's scan slice independently with its own
/// smart-album catalog and OS expectations, union distinct devices strictly by exact
/// opaque `cloud_id` (never splitting colon-bearing local identifiers and never joining
/// distinct devices on `local_id` alone), prefer the higher-fidelity mode's adapted
/// authorship (`CapturedByMe > RecentsMinusSaved > RecentsOnly`) on overlap, and execute
/// the shared source-neutral selector once over the merged candidates.
///
/// For a single slice, output and `decisions_sha256` are byte-for-byte identical to
/// [`select_library_rows_with_options`].
pub fn select_multi_device_library_rows<F>(
    slices: &[DeviceScanSlice<'_>],
    config: &SelectionConfig,
    corrections: &OwnerCorrections,
    existing_canonical_by_cloud: &BTreeMap<String, String>,
    existing_canonical_by_device_local: &BTreeMap<(String, String), String>,
    cid_key_fn: F,
    resolver: &GeoResolver,
) -> Result<MergedLibrarySelection, (String, SmartAlbumContractError)>
where
    F: Fn(&str) -> String,
{
    if slices.is_empty() {
        let out = select_candidates(
            &[],
            config,
            corrections,
            UndatedPolicy::LegacyEpochGroup,
            resolver,
        );
        let summary = SelectionSummary {
            decisions_sha256: canonical_sha256(&Vec::<AssetDecision>::new()),
            ..out.summary
        };
        return Ok(MergedLibrarySelection {
            output: SelectionOutput {
                summary,
                decisions: Vec::new(),
                left_out: out.left_out,
                moments: out.moments,
                routine_places: out.routine_places,
            },
            merged_rows: Vec::new(),
            aliases: BTreeMap::new(),
            device_modes: BTreeMap::new(),
            highest_mode: AppleSmartAlbumMode::CapturedByMe,
        });
    }
    if slices.len() == 1 {
        let slice = &slices[0];
        let has_prior_disambiguation = slice.rows.iter().any(|r| {
            existing_canonical_by_device_local
                .get(&(slice.cid.to_owned(), r.id.clone()))
                .is_some_and(|existing| existing.starts_with("dev:"))
        });
        if !has_prior_disambiguation {
            let (output, mode) = select_library_rows_with_options(
                slice.rows,
                config,
                corrections,
                slice.smart_catalog,
                slice.opts,
                resolver,
            )
            .map_err(|err| (slice.cid.to_owned(), err))?;
            let mut aliases = BTreeMap::new();
            for row in slice.rows {
                let mut device_local_ids = BTreeMap::new();
                device_local_ids.insert(slice.cid.to_owned(), row.id.clone());
                aliases.insert(
                    row.id.clone(),
                    MergedAssetAlias {
                        canonical_id: row.id.clone(),
                        cloud_id: row.cloud_id.clone(),
                        device_local_ids,
                    },
                );
            }
            let mut device_modes = BTreeMap::new();
            device_modes.insert(slice.cid.to_owned(), mode);
            return Ok(MergedLibrarySelection {
                output,
                merged_rows: slice.rows.to_vec(),
                aliases,
                device_modes,
                highest_mode: mode,
            });
        }
    }

    struct MergedSlot {
        winner_cid: String,
        winner_mode: AppleSmartAlbumMode,
        winner_richness: usize,
        winner_matches_existing: bool,
        row: ScanAssetRow,
        candidate: SelectionCandidate,
        flags: AppleMembershipFlags,
        cloud_id: Option<String>,
        device_local_ids: BTreeMap<String, String>,
    }

    let mut device_modes = BTreeMap::new();
    let mut highest_mode = AppleSmartAlbumMode::RecentsOnly;
    let mut slots: Vec<MergedSlot> = Vec::new();
    // Exact opaque cloud_id -> first slot indices created by earlier devices.
    // We merge across distinct devices only so duplicate cloud_ids inside a single
    // device's own slice stay preserved.
    let mut cloud_slots: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    // Sort slices deterministically by cid so selection is independent of filesystem order.
    let mut ordered_slices: Vec<&DeviceScanSlice<'_>> = slices.iter().collect();
    ordered_slices.sort_by(|a, b| a.cid.cmp(b.cid));

    for slice in ordered_slices {
        let (adapted, mode) =
            adapt_library_rows_with_options(slice.rows, slice.smart_catalog, slice.opts)
                .map_err(|err| (slice.cid.to_owned(), err))?;
        device_modes.insert(slice.cid.to_owned(), mode);
        if mode > highest_mode {
            highest_mode = mode;
        }
        for (row, candidate) in slice.rows.iter().zip(adapted) {
            let flags = membership_flags(row, mode);
            let richness = row_metadata_richness(row);
            let opaque_cloud = non_empty_cloud_id(row.cloud_id.as_deref());
            let matches_existing = opaque_cloud.is_some_and(|cid_str| {
                existing_canonical_by_cloud
                    .get(cid_str)
                    .is_some_and(|existing_id| existing_id == &row.id)
            }) || existing_canonical_by_device_local
                .get(&(slice.cid.to_owned(), row.id.clone()))
                .is_some_and(|existing_id| existing_id == &row.id);

            if let Some(cloud) = opaque_cloud
                && let Some(indices) = cloud_slots.get(cloud)
                && let Some(&slot_idx) = indices
                    .iter()
                    .find(|&&idx| !slots[idx].device_local_ids.contains_key(slice.cid))
            {
                let slot = &mut slots[slot_idx];
                slot.device_local_ids
                    .insert(slice.cid.to_owned(), row.id.clone());
                let incoming_wins = (mode, matches_existing, richness)
                    > (
                        slot.winner_mode,
                        slot.winner_matches_existing,
                        slot.winner_richness,
                    );
                if incoming_wins {
                    let prev_row = std::mem::replace(&mut slot.row, row.clone());
                    fill_missing_extended_metadata(&mut slot.row, &prev_row);
                    slot.winner_cid = slice.cid.to_owned();
                    slot.winner_mode = mode;
                    slot.winner_richness = richness;
                    slot.winner_matches_existing = matches_existing;
                    slot.candidate = candidate;
                    slot.flags = flags;
                } else {
                    fill_missing_extended_metadata(&mut slot.row, row);
                }
                continue;
            }

            let mut device_local_ids = BTreeMap::new();
            device_local_ids.insert(slice.cid.to_owned(), row.id.clone());
            let slot_idx = slots.len();
            if let Some(cloud) = opaque_cloud {
                cloud_slots
                    .entry(cloud.to_owned())
                    .or_default()
                    .push(slot_idx);
            }
            slots.push(MergedSlot {
                winner_cid: slice.cid.to_owned(),
                winner_mode: mode,
                winner_richness: richness,
                winner_matches_existing: matches_existing,
                row: row.clone(),
                candidate,
                flags,
                cloud_id: row.cloud_id.clone(),
                device_local_ids,
            });
        }
    }

    // Assign canonical IDs: preserve bare `row.id` whenever uncollided across devices,
    // prioritizing higher-fidelity / existing-canonical owners first so collisions
    // never join distinct local assets on `local_id` alone.
    let mut assign_order: Vec<usize> = (0..slots.len()).collect();
    assign_order.sort_by(|&a, &b| {
        let sa = &slots[a];
        let sb = &slots[b];
        sb.winner_matches_existing
            .cmp(&sa.winner_matches_existing)
            .then_with(|| sb.winner_mode.cmp(&sa.winner_mode))
            .then_with(|| sa.winner_cid.cmp(&sb.winner_cid))
            .then_with(|| sa.row.id.cmp(&sb.row.id))
    });
    let mut used_ids: BTreeSet<String> = BTreeSet::new();
    let mut canonical_ids = vec![String::new(); slots.len()];
    for idx in assign_order {
        let desired = &slots[idx].row.id;
        let existing_dev = existing_canonical_by_device_local
            .get(&(slots[idx].winner_cid.clone(), desired.clone()))
            .filter(|id| id.starts_with("dev:") && !used_ids.contains(id.as_str()));
        let assigned = if let Some(prev_dev) = existing_dev {
            prev_dev.clone()
        } else if !used_ids.contains(desired) {
            desired.clone()
        } else {
            disambiguate_local_id(&cid_key_fn(&slots[idx].winner_cid), desired, &used_ids)
        };
        used_ids.insert(assigned.clone());
        canonical_ids[idx] = assigned;
    }

    let mut merged_rows = Vec::with_capacity(slots.len());
    let mut candidates = Vec::with_capacity(slots.len());
    let mut flags_by_id: BTreeMap<String, AppleMembershipFlags> = BTreeMap::new();
    let mut aliases = BTreeMap::new();
    for (mut slot, canonical_id) in slots.into_iter().zip(canonical_ids) {
        slot.row.id = canonical_id.clone();
        slot.candidate.id = canonical_id.clone();
        flags_by_id.insert(canonical_id.clone(), slot.flags);
        aliases.insert(
            canonical_id.clone(),
            MergedAssetAlias {
                canonical_id,
                cloud_id: slot.cloud_id,
                device_local_ids: slot.device_local_ids,
            },
        );
        merged_rows.push(slot.row);
        candidates.push(slot.candidate);
    }

    let out = select_candidates(
        &candidates,
        config,
        corrections,
        UndatedPolicy::LegacyEpochGroup,
        resolver,
    );
    let decisions: Vec<AssetDecision> = out
        .decisions
        .into_iter()
        .map(|d| {
            let flags = flags_by_id
                .get(d.id.as_str())
                .copied()
                .unwrap_or(AppleMembershipFlags {
                    in_cbm: false,
                    in_saved: false,
                    in_cloud_shared: false,
                });
            AssetDecision {
                id: d.id,
                cloud_id: d.cloud_id,
                media_type: d.media_type,
                captured_at: d.captured_at,
                captured_ts: d.captured_ts,
                local_date: d.local_date,
                local_iso: d.local_iso,
                local_hm: d.local_hm,
                timezone: d.timezone,
                tz_source: d.tz_source,
                utc_offset_seconds: d.utc_offset_seconds,
                coarse_place: d.coarse_place,
                place_cluster_id: d.place_cluster_id,
                away_from_routine: d.away_from_routine,
                in_cbm: flags.in_cbm,
                in_saved: flags.in_saved,
                in_cloud_shared: flags.in_cloud_shared,
                admitted_via_owner_mark: d.admitted_via_owner_mark,
                admitted_via_mark_source: d.admitted_via_mark_source,
                screenshot: d.screenshot,
                owner_marked: d.owner_marked,
                owner_marks: d.owner_marks,
                decision: d.decision,
                reason: d.reason,
                detail: d.detail,
                moment_id: d.moment_id,
                collapsed_into: d.collapsed_into,
                near_moment_id: d.near_moment_id,
            }
        })
        .collect();
    let summary = SelectionSummary {
        decisions_sha256: canonical_sha256(&decisions),
        ..out.summary
    };
    Ok(MergedLibrarySelection {
        output: SelectionOutput {
            summary,
            decisions,
            left_out: out.left_out,
            moments: out.moments,
            routine_places: out.routine_places,
        },
        merged_rows,
        aliases,
        device_modes,
        highest_mode,
    })
}
