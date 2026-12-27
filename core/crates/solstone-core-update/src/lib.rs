// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(all(feature = "update-test-origin", not(debug_assertions)))]
compile_error!("update-test-origin is for qualification rigs and never builds optimized");

pub mod advisory;
pub mod auth;
pub mod automatic;
pub mod catalogue;
pub mod command;
pub mod delegate;
pub mod downgrade;
pub mod fetch;
pub mod hold;
pub mod ownership;

use std::cmp::Ordering;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub use catalogue::{
    BootstrapCopy, CatalogueListing, CatalogueRefusal, InstallerCopy, PlatformCatalogue,
    RealPlatformCatalogue, StoredCatalogue,
};
pub use command::{
    CommandMode, CommandParseError, UpdateArgs, parse_args, parse_args_in, render_help,
    render_help_in,
};
pub use delegate::{
    InstallerOutput, InstallerRunner, PlatformInvocation, PlatformInvocationMode,
    RealInstallerRunner, StdinMode, UnattendedInstallerRunner, append_pq_flags,
    build_native_mutation_argv, build_platform_mutation_invocation,
};
pub use downgrade::compare_semver_3part;
pub use fetch::{InstallerFetch, InstallerSource, RealInstallerFetch, download_installer};
pub use hold::{
    HOLD_CONTENTS, HOLD_FILENAME, HoldError, HoldState, read_hold_state, remove_hold, set_hold,
};
pub use ownership::{
    OwnershipResult, PackageProbe, PositiveOwnership, RealPackageProbe, RecordedComponent,
    RouteKind, ServicePolicy, classify_ownership, normalize_executable_path, pending_restart,
    positive_tree_release,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Available,
    NotAvailable,
    Unknown,
    /// A newer journal is installed and starts the next time the journal does.
    Installed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateTarget {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_version: Option<String>,
    pub journal_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentReport {
    pub role: String,
    pub status: String,
    pub route: String,
    pub phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateReport {
    pub availability: Availability,
    pub current: Option<String>,
    pub platform_version: Option<String>,
    pub latest: Option<String>,
    pub latest_platform_version: Option<String>,
    pub lane: Option<String>,
    pub route: Option<String>,
    pub hold: HoldState,
    pub target: Option<UpdateTarget>,
    pub code: Option<String>,
    pub message: Option<String>,
    pub components: Option<Vec<ComponentReport>>,
}

impl UpdateReport {
    pub fn checkout_unknown(hold: HoldState) -> Self {
        Self::checkout_unknown_in(solstone_core_cli_copy::ENGLISH, hold)
    }

    pub fn checkout_unknown_in(locale: &str, hold: HoldState) -> Self {
        Self {
            availability: Availability::Unknown,
            current: None,
            platform_version: None,
            latest: None,
            latest_platform_version: None,
            lane: None,
            route: None,
            hold,
            target: None,
            code: Some("source-checkout".to_owned()),
            message: Some(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.report.checkout",
                &[],
            )),
            components: None,
        }
    }

    pub fn not_owned_unknown(hold: HoldState) -> Self {
        Self::not_owned_unknown_in(solstone_core_cli_copy::ENGLISH, hold)
    }

    pub fn not_owned_unknown_in(locale: &str, hold: HoldState) -> Self {
        Self {
            availability: Availability::Unknown,
            current: None,
            platform_version: None,
            latest: None,
            latest_platform_version: None,
            lane: None,
            route: None,
            hold,
            target: None,
            code: Some("install-not-owned".to_owned()),
            message: Some(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.report.owner.unknown",
                &[],
            )),
            components: None,
        }
    }

    pub fn refusal_unknown(code: &str, message: &str, hold: HoldState) -> Self {
        Self {
            availability: Availability::Unknown,
            current: None,
            platform_version: None,
            latest: None,
            latest_platform_version: None,
            lane: None,
            route: None,
            hold,
            target: None,
            code: Some(code.to_owned()),
            message: Some(message.to_owned()),
            components: None,
        }
    }
}

pub fn compare_platform_versions(a: &str, b: &str) -> Option<Ordering> {
    let (a_base, a_rev) = match a.split_once("-r") {
        Some((base, rev)) => (base, rev.parse::<u64>().ok()?),
        None => (a, 0),
    };
    let (b_base, b_rev) = match b.split_once("-r") {
        Some((base, rev)) => (base, rev.parse::<u64>().ok()?),
        None => (b, 0),
    };

    match compare_semver_3part(a_base, b_base)? {
        Ordering::Equal => Some(a_rev.cmp(&b_rev)),
        other => Some(other),
    }
}

pub fn owner_data_dir() -> Option<std::path::PathBuf> {
    owner_data_dir_from(
        std::env::var_os("XDG_DATA_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

fn owner_data_dir_from(
    xdg: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> Option<std::path::PathBuf> {
    xdg.map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            home.map(std::path::PathBuf::from)
                .filter(|path| path.is_absolute())
                .map(|path| path.join(".local/share"))
        })
        .map(|path| path.join("solstone"))
}

impl UpdateReport {
    pub fn owner_context_unknown() -> Self {
        Self::owner_context_unknown_in(solstone_core_cli_copy::ENGLISH)
    }

    pub fn owner_context_unknown_in(locale: &str) -> Self {
        Self::refusal_unknown(
            "hold-unknown",
            &solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.report.hold.unreadable",
                &[],
            ),
            HoldState::Unknown,
        )
    }
}

pub fn check(
    catalogue: &dyn PlatformCatalogue,
    probe: &dyn PackageProbe,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    os_linux: bool,
    lane_override: Option<&str>,
) -> UpdateReport {
    check_selected_with_listing(
        solstone_core_cli_copy::ENGLISH,
        catalogue,
        probe,
        executable,
        data_dir,
        etc_dir,
        os_linux,
        lane_override,
        None,
        None,
    )
    .0
}

#[allow(clippy::too_many_arguments)]
pub fn check_with_compiled_version(
    catalogue: &dyn PlatformCatalogue,
    probe: &dyn PackageProbe,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    os_linux: bool,
    lane_override: Option<&str>,
    compiled_version: Option<&str>,
) -> UpdateReport {
    check_selected_with_listing(
        solstone_core_cli_copy::ENGLISH,
        catalogue,
        probe,
        executable,
        data_dir,
        etc_dir,
        os_linux,
        lane_override,
        None,
        compiled_version,
    )
    .0
}

/// Refresh `stored` from `source` for this install's lane, and report whether
/// it now holds a verified listing. A copy with no owned install has no lane,
/// so it fetches nothing.
pub fn refresh_stored_catalogue(
    stored: &StoredCatalogue,
    source: &dyn PlatformCatalogue,
    probe: &dyn PackageProbe,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
) -> bool {
    match classify_ownership(executable, data_dir, etc_dir, probe) {
        OwnershipResult::Positive(pos) => stored.refresh(source, &pos.lane),
        _ => false,
    }
}

struct StagedScriptGuard {
    path: std::path::PathBuf,
}

impl Drop for StagedScriptGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn check_persisted_floors(
    data_dir: &Path,
    lane: &str,
    listing: &CatalogueListing,
) -> Result<(), (&'static str, String)> {
    let pin = auth::active_root_pin().map_err(|e| (e.code, e.detail))?;
    let (state_opt, offline_opt) =
        auth::read_state_and_offline_floor(data_dir, &pin).map_err(|e| (e.code, e.detail))?;
    let entry = state_opt
        .as_ref()
        .and_then(|s| s.lane_state(auth::PRODUCT_LINUX_TREE, lane));
    let offline = offline_opt
        .as_ref()
        .and_then(|f| f.lane_entry(auth::PRODUCT_LINUX_TREE, lane));
    if entry.is_none() && offline.is_none() {
        return Ok(());
    }
    let Some(cand_key) = auth::parse_coordinate_tuple(&listing.platform_version) else {
        return Err((
            "catalogue-invalid",
            "catalogue platform version is not canonical".to_owned(),
        ));
    };
    let Some(cand_journal) = auth::parse_semver_tuple(&listing.journal_version) else {
        return Err((
            "catalogue-invalid",
            "catalogue journal version is not canonical".to_owned(),
        ));
    };
    let cand_desktop = listing
        .desktop_version
        .as_deref()
        .and_then(auth::parse_semver_tuple);
    if let Some(entry) = entry {
        if let Some(ref accepted) = entry.accepted_release {
            auth::check_floor_forward(accepted, cand_key, cand_journal, cand_desktop)
                .map_err(|e| (e.code, e.detail))?;
        }
        if let Some(ref installed) = entry.installed_release {
            auth::check_floor_forward(installed, cand_key, cand_journal, cand_desktop)
                .map_err(|e| (e.code, e.detail))?;
        }
    }
    if let Some(offline) = offline {
        auth::check_floor_forward(
            &offline.as_release_floor(),
            cand_key,
            cand_journal,
            cand_desktop,
        )
        .map_err(|e| (e.code, e.detail))?;
    }
    Ok(())
}

fn requested_version_is_below_floor(
    pos: &PositiveOwnership,
    data_dir: &Path,
    lane: &str,
    requested: &str,
    compiled_version: Option<&str>,
) -> Result<bool, (&'static str, String)> {
    let Some((req_ver, req_rev)) = auth::parse_coordinate_tuple(requested) else {
        return Err((
            "version-invalid",
            format!("requested version {requested:?} is not canonical"),
        ));
    };
    let has_rev = requested.contains("-r");
    let effective_journal = match compiled_version {
        Some(compiled)
            if compare_semver_3part(compiled, &pos.current_journal_version)
                == Some(Ordering::Greater) =>
        {
            compiled
        }
        _ => pos.current_journal_version.as_str(),
    };
    if let Some(cur_j) = auth::parse_semver_tuple(effective_journal)
        && req_ver < cur_j
    {
        return Ok(true);
    }
    if has_rev
        && let Some(ref cur_plat) = pos.current_platform_version
        && let Some(cur_key) = auth::parse_coordinate_tuple(cur_plat)
        && (req_ver, req_rev) < cur_key
    {
        return Ok(true);
    }
    let pin = auth::active_root_pin().map_err(|e| (e.code, e.detail))?;
    let (state_opt, offline_opt) =
        auth::read_state_and_offline_floor(data_dir, &pin).map_err(|e| (e.code, e.detail))?;
    if let Some(ref state) = state_opt
        && let Some(entry) = state.lane_state(auth::PRODUCT_LINUX_TREE, lane)
    {
        for floor in [
            entry.accepted_release.as_ref(),
            entry.installed_release.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            if req_ver < floor.journal_version {
                return Ok(true);
            }
            if has_rev && (req_ver, req_rev) < floor.key() {
                return Ok(true);
            }
        }
    }
    if let Some(ref offline_floor) = offline_opt
        && let Some(offline) = offline_floor.lane_entry(auth::PRODUCT_LINUX_TREE, lane)
    {
        if req_ver < offline.version {
            return Ok(true);
        }
        if has_rev && (req_ver, req_rev) < offline.key() {
            return Ok(true);
        }
    }
    Ok(false)
}

#[allow(clippy::too_many_arguments)]
fn check_selected_with_listing(
    locale: &str,
    catalogue: &dyn PlatformCatalogue,
    probe: &dyn PackageProbe,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    os_linux: bool,
    lane_override: Option<&str>,
    version: Option<&str>,
    compiled_version: Option<&str>,
) -> (UpdateReport, Option<CatalogueListing>) {
    let hold = read_hold_state(data_dir);

    if !os_linux {
        return (
            UpdateReport::refusal_unknown(
                "non-linux",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.linux",
                    &[],
                ),
                HoldState::Unknown,
            ),
            None,
        );
    }

    if hold == HoldState::Unknown {
        return (
            UpdateReport::refusal_unknown(
                "hold-unknown",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.hold.unreadable",
                    &[],
                ),
                hold,
            ),
            None,
        );
    }
    let ownership = ownership::classify_ownership_in(locale, executable, data_dir, etc_dir, probe);
    let pos = match ownership {
        OwnershipResult::SourceCheckout => {
            return (UpdateReport::checkout_unknown_in(locale, hold), None);
        }
        OwnershipResult::NotOwned => {
            return (UpdateReport::not_owned_unknown_in(locale, hold), None);
        }
        OwnershipResult::Refusal { code, message } => {
            return (UpdateReport::refusal_unknown(&code, &message, hold), None);
        }
        OwnershipResult::Positive(pos) => pos,
    };

    let lane = lane_override.unwrap_or(&pos.lane);

    // The signed catalogue is verified in-process; checking runs nothing.
    let listing = match catalogue.listing_for(locale, lane, version) {
        Ok(listing) => listing,
        Err(refusal) => {
            return (
                UpdateReport {
                    code: Some(refusal.code.to_owned()),
                    message: Some(refusal.message),
                    ..base_report(&pos, hold, lane)
                },
                None,
            );
        }
    };
    let latest_journal = listing.journal_version.clone();
    let latest_platform = listing.platform_version.clone();
    let latest_desktop = listing.desktop_version.clone();

    let version_matches = match version {
        None => true,
        Some(v) if v == latest_platform => true,
        Some(v) if !v.contains("-r") && v == latest_journal => true,
        Some(_) => false,
    };
    if compare_platform_versions(&latest_platform, &latest_platform).is_none()
        || compare_semver_3part(&latest_journal, &latest_journal).is_none()
        || latest_desktop
            .as_deref()
            .is_some_and(|v| compare_semver_3part(v, v).is_none())
        || !version_matches
    {
        return (
            UpdateReport::refusal_unknown(
                "catalogue-invalid",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.catalogue.invalid",
                    &[],
                ),
                hold,
            ),
            None,
        );
    }

    if let Err((code, detail)) = check_persisted_floors(data_dir, lane, &listing) {
        return (
            UpdateReport {
                availability: Availability::Unknown,
                latest: Some(latest_journal),
                latest_platform_version: Some(latest_platform),
                code: Some(code.to_owned()),
                message: Some(detail),
                ..base_report(&pos, hold, lane)
            },
            None,
        );
    }

    if pos.route_kind == RouteKind::NativeTree {
        let effective_journal = match compiled_version {
            Some(compiled)
                if compare_semver_3part(compiled, &pos.current_journal_version)
                    == Some(Ordering::Greater) =>
            {
                compiled
            }
            _ => pos.current_journal_version.as_str(),
        };
        if matches!(
            compare_semver_3part(&latest_journal, effective_journal),
            Some(Ordering::Less) | None
        ) {
            return (
                UpdateReport {
                    availability: Availability::Unknown,
                    current: Some(pos.current_journal_version),
                    platform_version: None,
                    latest: Some(latest_journal),
                    latest_platform_version: Some(latest_platform),
                    lane: Some(lane.to_owned()),
                    route: Some(pos.route_kind.as_str().to_owned()),
                    hold,
                    target: None,
                    code: Some("downgrade-refused".to_owned()),
                    message: Some(downgrade::DOWNGRADE_REFUSED_MESSAGE.to_owned()),
                    components: None,
                },
                None,
            );
        }
        // Native tree compares journal component version only
        let is_newer = matches!(
            compare_semver_3part(&latest_journal, &pos.current_journal_version),
            Some(Ordering::Greater)
        );

        let (avail, target) = if is_newer {
            (
                Availability::Available,
                Some(UpdateTarget {
                    platform_version: None,
                    journal_version: latest_journal.clone(),
                }),
            )
        } else {
            (Availability::NotAvailable, None)
        };

        (
            UpdateReport {
                availability: avail,
                current: Some(pos.current_journal_version),
                platform_version: None,
                latest: Some(latest_journal),
                latest_platform_version: Some(latest_platform),
                lane: Some(lane.to_owned()),
                route: Some(pos.route_kind.as_str().to_owned()),
                hold,
                target,
                code: None,
                message: None,
                components: None,
            },
            Some(listing),
        )
    } else {
        if automatic::pq_floor_is_downgrade(&pos, &listing, compiled_version) {
            return (
                UpdateReport {
                    availability: Availability::Unknown,
                    current: Some(pos.current_journal_version),
                    platform_version: pos.current_platform_version,
                    latest: Some(latest_journal),
                    latest_platform_version: Some(latest_platform),
                    lane: Some(lane.to_owned()),
                    route: Some(pos.route_kind.as_str().to_owned()),
                    hold,
                    target: None,
                    code: Some("downgrade-refused".to_owned()),
                    message: Some(downgrade::DOWNGRADE_REFUSED_MESSAGE.to_owned()),
                    components: None,
                },
                None,
            );
        }
        // Platform routes compare the recorded platform version and each
        // installed component's version, and treat a pending package receipt as
        // retryable once the listing reaches or supersedes its intended coordinate.
        let is_newer = automatic::platform_update_available(&pos, &listing)
            || pos
                .pending_package_coordinate
                .as_deref()
                .is_some_and(|intended| {
                    matches!(
                        compare_platform_versions(&latest_platform, intended),
                        Some(Ordering::Greater | Ordering::Equal)
                    )
                });

        let (avail, target) = if is_newer {
            (
                Availability::Available,
                Some(UpdateTarget {
                    platform_version: Some(latest_platform.clone()),
                    journal_version: latest_journal.clone(),
                }),
            )
        } else {
            (Availability::NotAvailable, None)
        };

        (
            UpdateReport {
                availability: avail,
                current: Some(pos.current_journal_version),
                platform_version: pos.current_platform_version,
                latest: Some(latest_journal),
                latest_platform_version: Some(latest_platform),
                lane: Some(lane.to_owned()),
                route: Some(pos.route_kind.as_str().to_owned()),
                hold,
                target,
                code: None,
                message: None,
                components: None,
            },
            Some(listing),
        )
    }
}

fn base_report(pos: &PositiveOwnership, hold: HoldState, lane: &str) -> UpdateReport {
    UpdateReport {
        availability: Availability::Unknown,
        current: Some(pos.current_journal_version.clone()),
        platform_version: pos.current_platform_version.clone(),
        latest: None,
        latest_platform_version: None,
        lane: Some(lane.to_owned()),
        route: Some(pos.route_kind.as_str().to_owned()),
        hold,
        target: None,
        code: None,
        message: None,
        components: None,
    }
}

fn component_reports(value: &serde_json::Value) -> Vec<ComponentReport> {
    value["components"]
        .as_object()
        .into_iter()
        .flat_map(|m| m.iter())
        .map(|(name, c)| ComponentReport {
            role: c["role"].as_str().unwrap_or(name).to_owned(),
            status: c["status"].as_str().unwrap_or("unknown").to_owned(),
            route: c["route"].as_str().unwrap_or("unknown").to_owned(),
            phase: c["phase"].as_str().unwrap_or("unknown").to_owned(),
            target_version: c["target_version"].as_str().map(str::to_owned),
        })
        .collect()
}

#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn perform(
    catalogue: &dyn PlatformCatalogue,
    runner: &dyn InstallerRunner,
    fetch: &dyn InstallerFetch,
    probe: &dyn PackageProbe,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    os_linux: bool,
    args: &UpdateArgs,
) -> Result<UpdateReport, (UpdateReport, i32)> {
    perform_in(
        solstone_core_cli_copy::ENGLISH,
        catalogue,
        runner,
        fetch,
        probe,
        executable,
        data_dir,
        etc_dir,
        os_linux,
        args,
    )
}

#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn perform_in(
    locale: &str,
    catalogue: &dyn PlatformCatalogue,
    runner: &dyn InstallerRunner,
    fetch: &dyn InstallerFetch,
    probe: &dyn PackageProbe,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    os_linux: bool,
    args: &UpdateArgs,
) -> Result<UpdateReport, (UpdateReport, i32)> {
    perform_with_compiled_version(
        locale, catalogue, runner, fetch, probe, executable, data_dir, etc_dir, os_linux, args,
        None,
    )
}

#[allow(clippy::too_many_arguments, clippy::result_large_err)]
pub fn perform_with_compiled_version(
    locale: &str,
    catalogue: &dyn PlatformCatalogue,
    runner: &dyn InstallerRunner,
    fetch: &dyn InstallerFetch,
    probe: &dyn PackageProbe,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    os_linux: bool,
    args: &UpdateArgs,
    compiled_version: Option<&str>,
) -> Result<UpdateReport, (UpdateReport, i32)> {
    let hold = read_hold_state(data_dir);
    let refusal =
        |code: &str, message: &str| (UpdateReport::refusal_unknown(code, message, hold), 1);
    if !os_linux {
        return Err(refusal(
            "non-linux",
            &solstone_core_cli_copy::render_for(locale, "journal.cli.sol.update.report.linux", &[]),
        ));
    }
    // Forward-only: refuse --rollback immediately before hold, package, or
    // network checks so zero network requests and zero disk writes happen.
    if args.mode == CommandMode::Rollback {
        return Err(refusal(
            "downgrade-refused",
            downgrade::DOWNGRADE_REFUSED_MESSAGE,
        ));
    }
    let pos = match ownership::classify_ownership_in(locale, executable, data_dir, etc_dir, probe) {
        OwnershipResult::SourceCheckout => {
            return Err((UpdateReport::checkout_unknown_in(locale, hold), 1));
        }
        OwnershipResult::NotOwned => {
            return Err((UpdateReport::not_owned_unknown_in(locale, hold), 1));
        }
        OwnershipResult::Refusal { code, message } => return Err(refusal(&code, &message)),
        OwnershipResult::Positive(pos) => pos,
    };
    let lane = args.lane.as_deref().unwrap_or(&pos.lane);
    let mut report = base_report(&pos, hold, lane);
    // A journal from the journal's own installer, in its default prefix, is
    // updated by the platform installer, which takes it over where it is.
    let moves_to_platform = args.mode == CommandMode::Update
        && pos.route_kind == RouteKind::NativeTree
        && pos.prefix.as_deref().is_some_and(is_standalone_prefix);
    match args.mode {
        CommandMode::Help => return Ok(report),
        // These have their own entry points in `automatic`.
        CommandMode::AutomaticOn
        | CommandMode::AutomaticOff
        | CommandMode::AutomaticStatus
        | CommandMode::Unattended => {
            return Err(refusal(
                "mode-unsupported",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.mode",
                    &[],
                ),
            ));
        }
        CommandMode::Hold | CommandMode::Unhold => {
            let held = args.mode == CommandMode::Hold;
            let result = if held {
                set_hold(data_dir)
            } else {
                remove_hold(data_dir)
            };
            result.map_err(|_| {
                refusal(
                    "hold-failed",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.sol.update.report.hold.save",
                        &[],
                    ),
                )
            })?;
            report.hold = if held {
                HoldState::Held
            } else {
                HoldState::Unheld
            };
            report.message = Some(if held {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.hold.on",
                    &[],
                )
            } else {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.hold.off",
                    &[],
                )
            });
            return Ok(report);
        }
        CommandMode::Check => {
            report = check_selected_with_listing(
                locale,
                catalogue,
                probe,
                executable,
                data_dir,
                etc_dir,
                true,
                args.lane.as_deref(),
                None,
                compiled_version,
            )
            .0;
            let available = match report.availability {
                Availability::Available => true,
                Availability::NotAvailable => false,
                Availability::Unknown | Availability::Installed => return Err((report, 1)),
            };
            let package = pos
                .components
                .iter()
                .any(|c| (c.name == "journal" || c.name == "cli") && c.route != "tree")
                .then(|| probe.has_repo_source(etc_dir));
            report.message = Some(match (available, package) {
                (true, None) => solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.available",
                    &[],
                ),
                (false, None) => solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.current",
                    &[],
                ),
                (true, Some(true)) => solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.available.package.configured",
                    &[],
                ),
                (true, Some(false)) => solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.available.package.add",
                    &[],
                ),
                (false, Some(true)) => solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.current.package.configured",
                    &[],
                ),
                (false, Some(false)) => solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.current.package.add",
                    &[],
                ),
            });
            return Ok(report);
        }
        CommandMode::Rollback => unreachable!("handled above"),
        CommandMode::Update => {}
    }
    if hold == HoldState::Held {
        return Err(refusal(
            "held",
            &solstone_core_cli_copy::render_for(locale, "journal.cli.sol.update.report.held", &[]),
        ));
    }
    if hold == HoldState::Unknown {
        return Err(refusal(
            "hold-unknown",
            &solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.report.hold.changed",
                &[],
            ),
        ));
    }
    if let Some(req_ver) = args.version.as_deref() {
        match requested_version_is_below_floor(&pos, data_dir, lane, req_ver, compiled_version) {
            Ok(true) => {
                return Err(refusal(
                    "downgrade-refused",
                    downgrade::DOWNGRADE_REFUSED_MESSAGE,
                ));
            }
            Ok(false) => {}
            Err((code, detail)) => return Err(refusal(code, &detail)),
        }
    }
    let (checked_report, maybe_listing) = check_selected_with_listing(
        locale,
        catalogue,
        probe,
        executable,
        data_dir,
        etc_dir,
        true,
        Some(lane),
        args.version.as_deref(),
        compiled_version,
    );
    report = checked_report;
    if report.availability == Availability::Unknown {
        return Err((report, 1));
    }
    if args.version.is_none()
        && args.lane.is_none()
        && report.availability == Availability::NotAvailable
        && !moves_to_platform
    {
        report.message = Some(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.report.current",
            &[],
        ));
        return Ok(report);
    }
    let verified_listing = maybe_listing.expect("validated catalogue listing");
    let target_journal = verified_listing.journal_version.clone();

    let Some(ref pq) = verified_listing.pq else {
        return Err(refusal(
            "pq-missing",
            "update authorization metadata is missing.",
        ));
    };
    let pin = auth::active_root_pin().map_err(|e| refusal(e.code, &e.detail))?;
    if let Some(prefix) = pos.prefix.as_deref()
        && let Some((_, tree_dir)) = positive_tree_release(prefix)
    {
        auth::check_installed_payload_digest(data_dir, &pin, lane, &tree_dir)
            .map_err(|e| refusal(e.code, &e.detail))?;
    }

    let source = if pos.route_kind == RouteKind::NativeTree && !moves_to_platform {
        InstallerSource::Native
    } else {
        InstallerSource::Platform
    };
    let (origin_path, expected_length, expected_sha256) = match source {
        InstallerSource::Platform => {
            let Some(ref copy) = verified_listing.installer else {
                return Err(refusal(
                    "installer-unavailable",
                    "verified catalogue does not name a signed installer copy.",
                ));
            };
            let Some(len) = pq.installer_length else {
                return Err(refusal(
                    "pq-missing",
                    "authorized offer does not bind the installer copy length.",
                ));
            };
            (
                format!(
                    "solstone/{lane}/{}/{}",
                    verified_listing.platform_version, copy.filename
                ),
                len,
                copy.sha256.as_str(),
            )
        }
        InstallerSource::Native => {
            let Some(ref copy) = verified_listing.bootstrap else {
                return Err(refusal(
                    "installer-unavailable",
                    "verified catalogue does not name a signed journal bootstrap copy.",
                ));
            };
            let Some(len) = pq.bootstrap_length else {
                return Err(refusal(
                    "pq-missing",
                    "authorized offer does not bind the journal bootstrap copy length.",
                ));
            };
            (
                format!(
                    "solstone-journal/{lane}/{}/{}",
                    verified_listing.journal_version, copy.filename
                ),
                len,
                copy.sha256.as_str(),
            )
        }
    };

    let script_bytes = fetch
        .fetch_verified_bytes(source, &origin_path, expected_length, expected_sha256)
        .map_err(|err| match err {
            fetch::CopyFetchError::Offline => refusal(
                "fetch-failed",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.installer.fetch",
                    &[],
                ),
            ),
            fetch::CopyFetchError::Unavailable => refusal(
                "installer-unavailable",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.installer.fetch",
                    &[],
                ),
            ),
            fetch::CopyFetchError::DigestMismatch => refusal(
                "installer-digest-mismatch",
                "downloaded installer copy does not match its authenticated digest.",
            ),
        })?;
    let (trust_path, offer_path) = auth::resolve_cached_auth_files(
        data_dir,
        lane,
        pq.cached_trust_path.as_deref(),
        pq.cached_offer_path.as_deref(),
        &pq.trust_bytes,
        &pq.offer_bytes,
    )
    .map_err(|e| refusal(e.code, &e.detail))?;
    let staged_script = StagedScriptGuard {
        path: auth::write_staged_bytes(data_dir, "manual-install", &script_bytes)
            .map_err(|e| refusal(e.code, &e.detail))?,
    };
    // Canonicalize the running verifier BEFORE any component can flip `current`.
    let verifier = auth::canonical_verifier_path(executable);
    let pq_ctx = auth::DelegatedPqContext {
        verifier,
        trust: trust_path,
        offer: offer_path,
        state_dir: Some(data_dir.to_path_buf()),
    };
    let invocation = if pos.route_kind == RouteKind::NativeTree && !moves_to_platform {
        let component = pos.components.first().expect("positive native component");
        PlatformInvocation {
            args: build_native_mutation_argv(
                &staged_script.path,
                pos.prefix.as_deref().expect("positive native prefix"),
                &target_journal,
                lane,
                &component.name,
                component.policy,
                &pq_ctx,
            )
            .map_err(|_| {
                refusal(
                    "argv-failed",
                    &solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.sol.update.report.installer.arguments",
                        &[],
                    ),
                )
            })?,
            stdin_mode: StdinMode::Closed,
            components: vec![component.name.clone()],
        }
    } else {
        // On standalone takeover, the platform installer finds the journal in
        // its default prefix, so it gets no prefix of its own.
        let platform_prefix = if moves_to_platform {
            None
        } else {
            pos.platform_prefix.as_deref()
        };
        build_platform_mutation_invocation(
            &staged_script.path,
            &pos.components,
            platform_prefix,
            &verified_listing.platform_version,
            lane,
            PlatformInvocationMode::Manual { yes: args.yes },
            &pq_ctx,
        )
        .map_err(|_| {
            refusal(
                "argv-failed",
                &solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.report.installer.arguments",
                    &[],
                ),
            )
        })?
    };
    let Some(_install_lock) =
        auth::try_acquire_install_lock(data_dir).map_err(|e| refusal(e.code, &e.detail))?
    else {
        return Err(refusal("route-busy", "another update is already running."));
    };
    let prior_pending = auth::record_pending_install(
        data_dir,
        &pin,
        lane,
        auth::PendingInstall {
            coordinate: verified_listing.platform_version.clone(),
            journal_version: verified_listing.journal_version.clone(),
            offer_sha256: pq.offer_sha256.clone(),
            offer_sequence: pq.offer_sequence,
            started_unix: auth::current_now_unix(),
            components: pos.components.iter().map(|c| c.name.clone()).collect(),
        },
    )
    .map_err(|e| refusal(e.code, &e.detail))?;
    let mut components = Vec::new();
    let out = match runner.run(
        Path::new("/bin/sh"),
        &invocation.args,
        invocation.stdin_mode,
    ) {
        Ok(out) => out,
        Err(_) => {
            let _ = auth::restore_pending_install(
                data_dir,
                &pin,
                lane,
                &pq.offer_sha256,
                prior_pending,
            );
            report.availability = Availability::Unknown;
            report.current = None;
            report.platform_version = None;
            report.code = Some("runner-failed".to_owned());
            report.message = Some(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.report.installer.run",
                &[],
            ));
            report.components = Some(components);
            return Err((report, 1));
        }
    };
    let value =
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap_or(serde_json::Value::Null);
    let details = component_reports(&value);
    if details.is_empty() {
        for name in &invocation.components {
            let comp = pos
                .components
                .iter()
                .find(|c| &c.name == name)
                .expect("recorded component");
            components.push(ComponentReport {
                role: name.clone(),
                status: if out.success { "succeeded" } else { "unknown" }.to_owned(),
                route: comp.route.clone(),
                phase: if out.success { "complete" } else { "unknown" }.to_owned(),
                target_version: None,
            });
        }
    } else {
        components.extend(details);
    }
    if !out.success {
        if is_preactivation_refusal(&value) {
            let _ = auth::restore_pending_install(
                data_dir,
                &pin,
                lane,
                &pq.offer_sha256,
                prior_pending,
            );
        }
        report.availability = Availability::Unknown;
        report.current = None;
        report.platform_version = None;
        report.code = Some(
            value["root_code"]
                .as_str()
                .unwrap_or("installer-failed")
                .to_owned(),
        );
        report.message = Some(
            value["message"]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.sol.update.report.installer.failed",
                        &[],
                    )
                }),
        );
        report.components = Some(components);
        return Err((
            report,
            out.exit_code.filter(|c| *c > 0 && *c < 126).unwrap_or(1),
        ));
    }
    if let Some((ver, rev)) = auth::parse_coordinate_tuple(&verified_listing.platform_version)
        && let Some(jver) = auth::parse_semver_tuple(&verified_listing.journal_version)
    {
        let floor = auth::ReleaseFloor {
            coordinate: verified_listing.platform_version.clone(),
            version: ver,
            revision: rev,
            journal_version: jver,
            desktop_version: verified_listing
                .desktop_version
                .as_deref()
                .and_then(auth::parse_semver_tuple),
            offer_sha256: pq.offer_sha256.clone(),
            offer_sequence: pq.offer_sequence,
        };
        let payload = pos
            .prefix
            .as_deref()
            .and_then(auth::measure_installed_payload);
        auth::record_install_completed(data_dir, &pin, lane, floor, payload)
            .map_err(|e| refusal(e.code, &e.detail))?;
    }
    report.current = Some(target_journal);
    report.platform_version = if pos.route_kind == RouteKind::NativeTree && !moves_to_platform {
        None
    } else {
        Some(verified_listing.platform_version)
    };
    report.availability = Availability::NotAvailable;
    report.target = None;
    report.components = Some(components);
    if pos.route_kind != RouteKind::NativeTree || moves_to_platform {
        automatic::record_owner_update(data_dir, report.platform_version.as_deref());
    }
    report.message = Some(if moves_to_platform {
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.report.installer.tookover",
            &[],
        )
    } else {
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.report.installer.updated",
            &[],
        )
    });
    Ok(report)
}

/// The prefix the journal's own installer uses when run by itself:
/// `~/.local/solstone-journal`. The platform installer looks for exactly this
/// one, under the owner's home, and refuses with nothing changed otherwise.
fn is_standalone_prefix(prefix: &Path) -> bool {
    prefix.file_name() == Some(std::ffi::OsStr::new("solstone-journal"))
        && prefix
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == ".local")
}

pub fn render_human(report: &UpdateReport) -> String {
    render_human_in(solstone_core_cli_copy::ENGLISH, report)
}

pub fn render_human_in(locale: &str, report: &UpdateReport) -> String {
    let mut lines = Vec::new();
    if let Some(value) = &report.current {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.sol.update.summary.journal",
            [("value", &(value))],
        ));
    }
    if let Some(value) = &report.platform_version {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.sol.update.summary.platform",
            [("value", &(value))],
        ));
    }
    if let Some(value) = &report.lane {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.sol.update.summary.lane",
            [("value", &(value))],
        ));
    }
    if let Some(value) = &report.route {
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.sol.update.summary.route",
            [("value", &(value))],
        ));
    }
    lines.push(match report.hold {
        HoldState::Held => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.summary.hold.held",
            &[],
        ),
        HoldState::Unheld => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.summary.hold.unheld",
            &[],
        ),
        HoldState::Unknown => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.sol.update.summary.hold.unknown",
            &[],
        ),
    });
    if let Some(target) = &report.target {
        let available = target
            .platform_version
            .as_deref()
            .unwrap_or(&target.journal_version);
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.sol.update.summary.target",
            [
                ("available", &(available)),
                ("journal", &(target.journal_version)),
            ],
        ));
    }
    if let Some(code) = &report.code {
        let message = report.message.clone().unwrap_or_else(|| {
            solstone_core_cli_copy::render_for(locale, "journal.cli.sol.update.report.unknown", &[])
        });
        lines.push(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.sol.update.summary.failure",
            [("code", &(code)), ("message", &(message))],
        ));
    } else if let Some(message) = &report.message {
        lines.push(message.clone());
    }
    format!("{}\n", lines.join("\n"))
}

#[cfg(all(test, feature = "full-tests", target_os = "linux"))]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Mutex;

    struct ScriptedFetch {
        script_path: PathBuf,
        fetch_called: Mutex<bool>,
    }

    const TEST_SCRIPT_BYTES: &[u8] = b"#!/bin/sh\nexit 0\n";

    impl InstallerFetch for ScriptedFetch {
        fn fetch(&self, _source: InstallerSource) -> std::io::Result<PathBuf> {
            *self.fetch_called.lock().unwrap() = true;
            if !self.script_path.exists() {
                let _ = fs::write(&self.script_path, TEST_SCRIPT_BYTES);
            }
            Ok(self.script_path.clone())
        }
    }

    struct ScriptedRunner {
        responses: Mutex<Vec<InstallerOutput>>,
        recorded_args: Mutex<Vec<Vec<OsString>>>,
    }

    impl InstallerRunner for ScriptedRunner {
        fn run(
            &self,
            _program: &Path,
            args: &[OsString],
            _stdin: StdinMode,
        ) -> std::io::Result<InstallerOutput> {
            self.recorded_args.lock().unwrap().push(args.to_vec());
            let mut list = self.responses.lock().unwrap();
            if list.is_empty() {
                Ok(InstallerOutput {
                    success: true,
                    exit_code: Some(0),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                })
            } else {
                Ok(list.remove(0))
            }
        }
    }

    struct Catalogue {
        answer: Result<CatalogueListing, CatalogueRefusal>,
        asked: Mutex<Vec<(String, Option<String>)>>,
    }

    impl PlatformCatalogue for Catalogue {
        fn listing(
            &self,
            lane: &str,
            version: Option<&str>,
        ) -> Result<CatalogueListing, CatalogueRefusal> {
            self.asked
                .lock()
                .unwrap()
                .push((lane.to_owned(), version.map(str::to_owned)));
            self.answer.clone()
        }
    }

    fn listing_with_script(
        platform: &str,
        journal: &str,
        desktop: Option<&str>,
        script_bytes: &[u8],
    ) -> Catalogue {
        let sha = auth::hex(&auth::sha256(script_bytes));
        let len = script_bytes.len() as u64;
        Catalogue {
            answer: Ok(CatalogueListing {
                platform_version: platform.to_owned(),
                journal_version: journal.to_owned(),
                desktop_version: desktop.map(str::to_owned),
                installer: Some(InstallerCopy {
                    filename: "install.sh".to_owned(),
                    sha256: sha.clone(),
                    revision: 24,
                }),
                bootstrap: Some(BootstrapCopy {
                    filename: format!("solstone-journal-{journal}-install.sh"),
                    url: format!(
                        "https://updates.example.test/solstone-journal/release/{journal}/solstone-journal-{journal}-install.sh"
                    ),
                    sha256: sha,
                }),
                pq: Some(auth::VerifiedPqAuthorization {
                    trust_bytes: b"fixture-trust".to_vec(),
                    offer_bytes: b"fixture-offer".to_vec(),
                    offer_sha256: auth::hex(&auth::sha256(b"fixture-offer")),
                    offer_sequence: 1,
                    policy_generation: 1,
                    cached_trust_path: None,
                    cached_offer_path: None,
                    installer_length: Some(len),
                    bootstrap_length: Some(len),
                    advisory_sequence: Some(1),
                    advisory_path: Some(format!("security/advisories/{}.json", "a".repeat(64))),
                    advisory_linux_floor: None,
                    advisory_document: None,
                    advisory_signature: None,
                }),
            }),
            asked: Mutex::new(Vec::new()),
        }
    }

    fn listing(platform: &str, journal: &str) -> Catalogue {
        listing_with_script(platform, journal, None, TEST_SCRIPT_BYTES)
    }

    fn refusing(code: &'static str) -> Catalogue {
        Catalogue {
            answer: Err(CatalogueRefusal {
                code,
                message: format!("{code}."),
            }),
            asked: Mutex::new(Vec::new()),
        }
    }

    struct MockPackageProbe(bool);
    impl PackageProbe for MockPackageProbe {
        fn journal_version(&self, _executable: &Path) -> Option<String> {
            Some("2.0.48".to_owned())
        }
        fn payload_matches(&self, _executable: &Path, _version: &str) -> bool {
            true
        }
        fn owns_journal(&self, _executable: &Path) -> bool {
            self.0
        }
    }

    fn make_tree(prefix: &Path, ver: &str) {
        let digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let entry = format!("{ver}-{}", &digest[..12]);
        let dir = prefix.join("versions").join(&entry);
        fs::create_dir_all(dir.join("bin")).unwrap();
        fs::write(dir.join("bin/solstone"), b"#!/bin/sh\n").unwrap();
        fs::write(dir.join(".archive-sha256"), digest).unwrap();
        fs::write(prefix.join("install-receipt"), format!("schema_version=1\norigin=https://updates.solstone.app\nroute=tree\njournal_version={ver}\nlane=release\nrole=journal\nservice_policy=start\njournal_state=present\nsignature_verification=verified\n")).unwrap();
        let release = format!(
            "product=solstone-journal\nversion={ver}\nupgrade_epoch=journal-v2\nretention_window=3\nstate_reader_min=1.0.0\nstate_reader_max={ver}\n"
        );
        fs::write(dir.join(".release"), release).unwrap();
        #[cfg(unix)]
        {
            let current = prefix.join("current");
            let _ = fs::remove_file(&current);
            std::os::unix::fs::symlink(format!("versions/{entry}"), &current).unwrap();
        }
    }

    #[test]
    fn native_cli_and_no_start_receipts_support_check_and_delegate() {
        // These native receipt values come from distribution/install.sh;
        // package receipts use the distinct skip-service vocabulary.
        for platform in [true, false] {
            for (role, policy) in [
                ("cli", "none"),
                ("journal", "no-start"),
                ("journal", "start"),
            ] {
                let (dir, prefix, data, etc) = fixture();
                let receipt = prefix.join("install-receipt");
                let native = fs::read_to_string(&receipt)
                    .unwrap()
                    .replace("role=journal\n", &format!("role={role}\n"))
                    .replace(
                        "service_policy=start\n",
                        &format!("service_policy={policy}\n"),
                    );
                fs::write(&receipt, native).unwrap();
                let ini = data.join("install.conf");
                if platform {
                    let contents = fs::read_to_string(&ini)
                        .unwrap()
                        .replace("component:journal", &format!("component:{role}"));
                    fs::write(&ini, contents).unwrap();
                } else {
                    fs::remove_file(&ini).unwrap();
                }
                let catalogue = listing("2.0.49-r1", "2.0.49");
                let runner = ScriptedRunner {
                    responses: Mutex::new(vec![response(true, serde_json::json!({}))]),
                    recorded_args: Mutex::new(vec![]),
                };
                let fetch = ScriptedFetch {
                    script_path: dir.path().join("installer.sh"),
                    fetch_called: Mutex::new(false),
                };
                let exe = prefix.join("current/bin/solstone");
                let report = check(
                    &catalogue,
                    &MockPackageProbe(false),
                    &exe,
                    &data,
                    &etc,
                    true,
                    None,
                );
                assert_eq!(
                    report.availability,
                    Availability::Available,
                    "{platform}/{role}/{policy}: {report:?}"
                );
                let args = parse_args(&[OsString::from("--yes")]).unwrap();
                perform(
                    &catalogue,
                    &runner,
                    &fetch,
                    &MockPackageProbe(false),
                    &exe,
                    &data,
                    &etc,
                    true,
                    &args,
                )
                .unwrap();
                let calls = runner.recorded_args.lock().unwrap();
                assert_eq!(calls.len(), 1);
                let mutation = calls.last().unwrap();
                assert_eq!(
                    mutation.contains(&OsString::from("--no-start")),
                    policy != "start"
                );
                let role_flag = if platform { "--components" } else { "--role" };
                assert!(
                    mutation
                        .windows(2)
                        .any(|w| w == [OsString::from(role_flag), OsString::from(role)])
                );
            }
        }
    }

    #[test]
    fn check_returns_available_on_newer_catalogue_version() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.49-r1", "2.0.49");

        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.availability, Availability::Available);
        assert_eq!(rep.latest.as_deref(), Some("2.0.49"));
        assert_eq!(rep.latest_platform_version.as_deref(), Some("2.0.49-r1"));
    }

    #[test]
    fn check_returns_available_on_platform_respin_with_same_journal_version() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.48-r2", "2.0.48");

        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.availability, Availability::Available);
        assert_eq!(rep.latest.as_deref(), Some("2.0.48"));
        assert_eq!(rep.latest_platform_version.as_deref(), Some("2.0.48-r2"));
    }

    #[test]
    fn check_returns_not_available_on_same_catalogue_version() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.48-r1", "2.0.48");

        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.availability, Availability::NotAvailable);
    }

    #[test]
    fn check_refuses_downgrade_when_catalogue_is_older() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r2\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.47-r1", "2.0.47");

        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.availability, Availability::Unknown);
        assert_eq!(rep.code.as_deref(), Some("downgrade-refused"));
    }

    #[test]
    fn check_returns_not_available_for_native_tree_on_same_journal_version_respin() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let receipt = "schema_version=1\norigin=https://updates.solstone.app\njournal_version=2.0.48\nlane=release\nroute=tree\nrole=journal\nservice_policy=start\nsignature_verification=verified\n";
        fs::write(prefix.join("install-receipt"), receipt).unwrap();

        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&etc).unwrap();

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        // Platform revision updated, but journal version is identical (2.0.48)
        let catalogue = listing("2.0.48-r2", "2.0.48");

        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.availability, Availability::NotAvailable);
    }

    #[test]
    fn check_preserves_availability_reporting_when_hold_active() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        set_hold(&data).unwrap(); // Hold active

        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.49-r1", "2.0.49");

        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.hold, HoldState::Held);
        assert_eq!(rep.availability, Availability::Available);
    }

    #[test]
    fn check_returns_unknown_when_the_catalogue_is_refused() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = refusing("signature-invalid");
        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.availability, Availability::Unknown);
        assert_eq!(rep.code.as_deref(), Some("signature-invalid"));
        assert_eq!(rep.current.as_deref(), Some("2.0.48"));
    }

    #[test]
    fn check_returns_unknown_on_malformed_receipt_or_ambiguous_ownership() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("install.conf"), b"bad syntax not ini").unwrap();
        let etc = temp.path().join("etc");

        let exe = PathBuf::from("/usr/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.49-r1", "2.0.49");
        let rep = check(&catalogue, &probe, &exe, &data, &etc, true, None);
        assert_eq!(rep.availability, Availability::Unknown);
        assert!(catalogue.asked.lock().unwrap().is_empty());
    }

    #[test]
    fn perform_refuses_held_or_hold_unknown_before_fetch_or_runner() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        set_hold(&data).unwrap(); // held

        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.49-r1", "2.0.49");
        let runner = ScriptedRunner {
            responses: Mutex::new(Vec::new()),
            recorded_args: Mutex::new(Vec::new()),
        };
        let fetch = ScriptedFetch {
            script_path: temp.path().join("install.sh"),
            fetch_called: Mutex::new(false),
        };

        let args = UpdateArgs {
            mode: CommandMode::Update,
            json: false,
            lane: None,
            version: None,
            yes: false,
        };

        let res = perform(
            &catalogue, &runner, &fetch, &probe, &exe, &data, &etc, true, &args,
        );
        let (err_rep, exit) = res.unwrap_err();
        assert_eq!(exit, 1);
        assert_eq!(err_rep.code.as_deref(), Some("held"));
        assert!(!*fetch.fetch_called.lock().unwrap());
        assert_eq!(runner.recorded_args.lock().unwrap().len(), 0);
        assert!(catalogue.asked.lock().unwrap().is_empty());
    }

    #[test]
    fn perform_plain_not_available_does_not_fetch_or_spawn() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let catalogue = listing("2.0.48-r1", "2.0.48");
        let runner = ScriptedRunner {
            responses: Mutex::new(vec![]),
            recorded_args: Mutex::new(Vec::new()),
        };
        let fetch = ScriptedFetch {
            script_path: temp.path().join("install.sh"),
            fetch_called: Mutex::new(false),
        };

        let args = UpdateArgs {
            mode: CommandMode::Update,
            json: false,
            lane: None,
            version: None,
            yes: false,
        };

        let res = perform(
            &catalogue, &runner, &fetch, &probe, &exe, &data, &etc, true, &args,
        );
        let rep = res.expect("successful plain perform when up to date");
        assert_eq!(rep.availability, Availability::NotAvailable);
        assert_eq!(rep.message.as_deref(), Some("your journal is up to date."));

        assert!(runner.recorded_args.lock().unwrap().is_empty());
        assert!(!*fetch.fetch_called.lock().unwrap());
    }

    #[test]
    fn perform_rollback_always_refuses_forward_only_without_network_or_disk_writes() {
        for (held, package, version) in [
            (false, true, None),
            (true, false, None),
            (false, false, Some("2.0.47-r1")),
            (true, true, Some("2.0.47")),
        ] {
            let temp = tempfile::tempdir().unwrap();
            let prefix = temp.path().join("local");
            make_tree(&prefix, "2.0.48");
            let data = temp.path().join("data");
            fs::create_dir_all(&data).unwrap();
            if held {
                set_hold(&data).unwrap();
            }
            let etc = temp.path().join("etc");
            if package {
                let etc_sol = etc.join("solstone");
                fs::create_dir_all(&etc_sol).unwrap();
                fs::write(
                    etc_sol.join("install.conf"),
                    "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=deb\nphase=complete\nstatus=installed\npackage_name=solstone-journal\npackage_version=2.0.48\nservice_policy=start\n",
                )
                .unwrap();
            } else {
                fs::write(
                    data.join("install.conf"),
                    format!(
                        "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
                        prefix.display()
                    ),
                )
                .unwrap();
            }
            let exe = if package {
                PathBuf::from("/usr/bin/solstone")
            } else {
                prefix.join("current/bin/solstone")
            };
            let catalogue = listing("2.0.47-r1", "2.0.47");
            let runner = ScriptedRunner {
                responses: Mutex::new(Vec::new()),
                recorded_args: Mutex::new(Vec::new()),
            };
            let fetch = ScriptedFetch {
                script_path: temp.path().join("install.sh"),
                fetch_called: Mutex::new(false),
            };
            let args = UpdateArgs {
                mode: CommandMode::Rollback,
                json: false,
                lane: None,
                version: version.map(str::to_owned),
                yes: true,
            };
            let (err_rep, exit) = perform(
                &catalogue,
                &runner,
                &fetch,
                &MockPackageProbe(package),
                &exe,
                &data,
                &etc,
                true,
                &args,
            )
            .unwrap_err();
            assert_eq!(exit, 1);
            assert_eq!(err_rep.code.as_deref(), Some("downgrade-refused"));
            assert!(catalogue.asked.lock().unwrap().is_empty());
            assert!(!*fetch.fetch_called.lock().unwrap());
            assert!(runner.recorded_args.lock().unwrap().is_empty());
            assert!(!data.join("update-auth").exists());
        }
    }

    #[test]
    fn perform_refuses_older_explicit_version_and_altered_manual_installer_bytes() {
        let (dir, prefix, data, etc) = fixture();
        let exe = prefix.join("current/bin/solstone");
        // Lower platform coordinate refuses without touching the catalogue.
        let ini = fs::read_to_string(data.join("install.conf"))
            .unwrap()
            .replace("platform_version=2.0.48-r1", "platform_version=2.0.48-r2");
        fs::write(data.join("install.conf"), ini).unwrap();
        for older in ["2.0.47", "2.0.47-r9", "2.0.48-r1"] {
            let catalogue = listing("2.0.49-r1", "2.0.49");
            let runner = ScriptedRunner {
                responses: Mutex::new(vec![]),
                recorded_args: Mutex::new(vec![]),
            };
            let fetch = ScriptedFetch {
                script_path: dir.path().join("installer.sh"),
                fetch_called: Mutex::new(false),
            };
            let args = parse_args(&["--version", older, "--yes"].map(OsString::from)).unwrap();
            let (rep, exit) = perform(
                &catalogue,
                &runner,
                &fetch,
                &MockPackageProbe(false),
                &exe,
                &data,
                &etc,
                true,
                &args,
            )
            .unwrap_err();
            assert_eq!(exit, 1, "{older}");
            assert_eq!(rep.code.as_deref(), Some("downgrade-refused"), "{older}");
            assert!(catalogue.asked.lock().unwrap().is_empty(), "{older}");
            assert!(runner.recorded_args.lock().unwrap().is_empty(), "{older}");
        }

        // Tampering 1 byte of the fetched manual installer prevents /bin/sh from spawning.
        let tampered_path = dir.path().join("tampered.sh");
        fs::write(&tampered_path, b"#!/bin/sh\nexit 1\n").unwrap();
        let runner = ScriptedRunner {
            responses: Mutex::new(vec![]),
            recorded_args: Mutex::new(vec![]),
        };
        let fetch = ScriptedFetch {
            script_path: tampered_path,
            fetch_called: Mutex::new(false),
        };
        let args = parse_args(&[OsString::from("--yes")]).unwrap();
        let (rep, exit) = perform(
            &listing("2.0.49-r1", "2.0.49"),
            &runner,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &args,
        )
        .unwrap_err();
        assert_eq!(exit, 1);
        assert_eq!(rep.code.as_deref(), Some("installer-digest-mismatch"));
        assert!(runner.recorded_args.lock().unwrap().is_empty());
    }

    #[test]
    fn perform_refuses_missing_pq_and_passes_canonicalized_verifier_path() {
        let (dir, prefix, data, etc) = fixture();
        let exe = prefix.join("current/bin/solstone");
        let canonical = fs::canonicalize(&exe).unwrap();

        let mut no_pq = listing("2.0.49-r1", "2.0.49");
        no_pq.answer.as_mut().unwrap().pq = None;
        let runner = ScriptedRunner {
            responses: Mutex::new(vec![]),
            recorded_args: Mutex::new(vec![]),
        };
        let fetch = ScriptedFetch {
            script_path: dir.path().join("installer.sh"),
            fetch_called: Mutex::new(false),
        };
        let (rep, exit) = perform(
            &no_pq,
            &runner,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &parse_args(&[OsString::from("--yes")]).unwrap(),
        )
        .unwrap_err();
        assert_eq!(exit, 1);
        assert_eq!(rep.code.as_deref(), Some("pq-missing"));
        assert!(runner.recorded_args.lock().unwrap().is_empty());

        perform(
            &listing("2.0.49-r1", "2.0.49"),
            &runner,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &parse_args(&[OsString::from("--yes")]).unwrap(),
        )
        .unwrap();
        let calls = runner.recorded_args.lock().unwrap();
        assert!(calls[0].windows(2).any(|w| {
            w == [
                OsString::from("--pq-verifier"),
                canonical.clone().into_os_string(),
            ]
        }));
    }
    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let prefix = dir.path().join("prefix");
        make_tree(&prefix, "2.0.48");
        let data = dir.path().join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("install.conf"), format!("[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n[component:journal]\nroute=tree\nstatus=installed\n", prefix.display())).unwrap();
        let etc = dir.path().join("etc");
        (dir, prefix, data, etc)
    }
    #[test]
    fn a_refused_catalogue_reaches_the_public_report() {
        let (_dir, prefix, data, etc) = fixture();
        let exe = prefix.join("current/bin/solstone");
        let report = check(
            &refusing("fetch-failed"),
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            None,
        );
        assert_eq!(report.availability, Availability::Unknown);
        assert_eq!(report.code.as_deref(), Some("fetch-failed"));
        assert_eq!(report.message.as_deref(), Some("fetch-failed."));
        assert_eq!(report.lane.as_deref(), Some("release"));
    }
    fn response(success: bool, value: serde_json::Value) -> InstallerOutput {
        InstallerOutput {
            success,
            exit_code: Some(if success { 0 } else { 1 }),
            stdout: serde_json::to_vec(&value).unwrap(),
            stderr: vec![],
        }
    }
    #[test]
    fn explicit_version_and_lane_reach_both_verified_check_and_mutation() {
        let (dir, prefix, data, etc) = fixture();
        let catalogue = listing("2.0.49-r3", "2.0.49");
        let runner = ScriptedRunner {
            responses: Mutex::new(vec![response(
                true,
                serde_json::json!({"components":{"journal":{"role":"journal","status":"succeeded","route":"tree","phase":"complete"}}}),
            )]),
            recorded_args: Mutex::new(vec![]),
        };
        let fetch = ScriptedFetch {
            script_path: dir.path().join("installer.sh"),
            fetch_called: Mutex::new(false),
        };
        let args = parse_args(
            &["--version", "2.0.49-r3", "--lane", "staging", "--yes"].map(OsString::from),
        )
        .unwrap();
        let report = perform(
            &catalogue,
            &runner,
            &fetch,
            &MockPackageProbe(false),
            &prefix.join("current/bin/solstone"),
            &data,
            &etc,
            true,
            &args,
        )
        .unwrap();
        assert_eq!(report.lane.as_deref(), Some("staging"));
        assert_eq!(report.platform_version.as_deref(), Some("2.0.49-r3"));
        assert_eq!(
            *catalogue.asked.lock().unwrap(),
            [("staging".to_owned(), Some("2.0.49-r3".to_owned()))]
        );
        let calls = runner.recorded_args.lock().unwrap();
        assert_eq!(calls.len(), 1);
        for call in calls.iter() {
            assert!(
                call.windows(2)
                    .any(|w| w == [OsString::from("--lane"), OsString::from("staging")])
            );
            assert!(
                call.windows(2)
                    .any(|w| w == [OsString::from("--version"), OsString::from("2.0.49-r3")])
            );
        }
    }
    #[test]
    fn partial_component_object_keeps_earlier_success_and_recovery_details() {
        let (dir, prefix, data, etc) = fixture();
        let receipt = data.join("install.conf");
        let mut contents = fs::read_to_string(&receipt).unwrap();
        contents.push_str(
            "[component:desktop]\nroute=tree\nstatus=installed\nno_start=1\nversion=2.0.48\n",
        );
        fs::write(&receipt, contents).unwrap();
        let catalogue =
            listing_with_script("2.0.49-r1", "2.0.49", Some("2.0.49"), TEST_SCRIPT_BYTES);
        let runner = ScriptedRunner {
            responses: Mutex::new(vec![response(
                false,
                serde_json::json!({
                    "root_code": "fetch-failed",
                    "message": "run solstone update again to resume.",
                    "components": {
                        "journal": {"role": "journal", "status": "succeeded", "route": "tree", "phase": "complete"},
                        "desktop": {"role": "desktop", "status": "failed", "route": "tree", "phase": "download"},
                        "tmux": {"role": "tmux", "status": "unattempted", "route": "tree", "phase": "pending"}
                    }
                }),
            )]),
            recorded_args: Mutex::new(vec![]),
        };
        let fetch = ScriptedFetch {
            script_path: dir.path().join("installer.sh"),
            fetch_called: Mutex::new(false),
        };
        let args = parse_args(&[OsString::from("--yes")]).unwrap();
        let (report, code) = perform(
            &catalogue,
            &runner,
            &fetch,
            &MockPackageProbe(false),
            &prefix.join("current/bin/solstone"),
            &data,
            &etc,
            true,
            &args,
        )
        .unwrap_err();
        assert_ne!(code, 0);
        assert_eq!(report.code.as_deref(), Some("fetch-failed"));
        assert!(report.current.is_none() && report.platform_version.is_none());
        let details = report.components.unwrap();
        assert!(
            details
                .iter()
                .any(|c| c.role == "journal" && c.status == "succeeded")
        );
        assert!(
            details
                .iter()
                .any(|c| c.role == "desktop" && c.status == "failed")
        );
        assert!(
            details
                .iter()
                .any(|c| c.role == "tmux" && c.status == "unattempted")
        );
        let recorded = runner.recorded_args.lock().unwrap();
        assert_eq!(recorded.len(), 1);
        assert!(recorded[0].windows(2).any(|w| {
            w == [
                OsString::from("--no-start-components"),
                OsString::from("desktop"),
            ]
        }));
        let pin = auth::active_root_pin().unwrap();
        let st = auth::read_state(&data, &pin).unwrap().unwrap();
        assert_eq!(
            st.lanes["solstone-linux-tree/release"]
                .pending_install
                .as_ref()
                .map(|p| p.coordinate.as_str()),
            Some("2.0.49-r1")
        );
    }

    #[test]
    fn real_delegate_executes_the_selected_installer_through_its_shell_grammar() {
        let (dir, prefix, data, etc) = fixture();
        let script = dir.path().join("installer.sh");
        let marker = dir.path().join("actual-argv");
        let script_body = format!(
            r#"case "$1" in
--upgrade) printf '%s\n' "$@" > '{}'; printf '%s\n' '{{"components":{{"journal":{{"role":"journal","status":"succeeded","route":"tree","phase":"complete"}}}}}}';;
*) exit 19;;
esac
"#,
            marker.display()
        );
        fs::write(&script, &script_body).unwrap();
        let fetch = ScriptedFetch {
            script_path: script,
            fetch_called: Mutex::new(false),
        };
        let args = parse_args(
            &["--lane", "staging", "--version", "2.0.49-r3", "--yes"].map(OsString::from),
        )
        .unwrap();
        let result = perform(
            &listing_with_script("2.0.49-r3", "2.0.49", None, script_body.as_bytes()),
            &RealInstallerRunner,
            &fetch,
            &MockPackageProbe(false),
            &prefix.join("current/bin/solstone"),
            &data,
            &etc,
            true,
            &args,
        )
        .unwrap();
        assert_eq!(result.platform_version.as_deref(), Some("2.0.49-r3"));
        let actual = fs::read_to_string(marker).unwrap();
        assert!(actual.contains("--lane\nstaging\n") && actual.contains("--version\n2.0.49-r3\n"));
        assert!(actual.contains("--confirm-package-command\n") && actual.contains("--no-path\n"));
    }

    struct SourceFetch {
        script_path: PathBuf,
        sources: Mutex<Vec<InstallerSource>>,
    }

    impl InstallerFetch for SourceFetch {
        fn fetch(&self, source: InstallerSource) -> std::io::Result<PathBuf> {
            self.sources.lock().unwrap().push(source);
            if !self.script_path.exists() {
                let _ = fs::write(&self.script_path, TEST_SCRIPT_BYTES);
            }
            Ok(self.script_path.clone())
        }
    }

    fn standalone_update(
        journal_prefix: &Path,
        catalogue: &Catalogue,
    ) -> (UpdateReport, Vec<InstallerSource>, Vec<Vec<OsString>>) {
        let data = journal_prefix.parent().unwrap().join("data");
        fs::create_dir_all(&data).unwrap();
        let etc = journal_prefix.parent().unwrap().join("etc");
        let runner = ScriptedRunner {
            responses: Mutex::new(vec![response(true, serde_json::json!({}))]),
            recorded_args: Mutex::new(vec![]),
        };
        let fetch = SourceFetch {
            script_path: journal_prefix.parent().unwrap().join("installer.sh"),
            sources: Mutex::new(vec![]),
        };
        let exe = journal_prefix.join("current/bin/solstone");
        let report = perform(
            catalogue,
            &runner,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &parse_args(&[OsString::from("--yes")]).unwrap(),
        )
        .unwrap();
        let sources = fetch.sources.lock().unwrap().clone();
        let calls = runner.recorded_args.lock().unwrap().clone();
        (report, sources, calls)
    }

    #[test]
    fn a_standalone_journal_updates_through_the_platform_installer_even_when_current() {
        for (platform, journal) in [("2.0.49-r1", "2.0.49"), ("2.0.48-r2", "2.0.48")] {
            let home = tempfile::tempdir().unwrap();
            let prefix = home.path().join(".local/solstone-journal");
            make_tree(&prefix, "2.0.48");
            let (report, sources, calls) = standalone_update(&prefix, &listing(platform, journal));
            assert_eq!(sources, vec![InstallerSource::Platform], "{journal}");
            assert_eq!(calls.len(), 1);
            let argv = &calls[0];
            for flag in ["--upgrade", "--json", "--no-path", "--yes"] {
                assert!(argv.contains(&OsString::from(flag)), "{flag} in {argv:?}");
            }
            assert!(
                argv.windows(2)
                    .any(|w| w == [OsString::from("--components"), OsString::from("journal")])
            );
            assert!(
                argv.windows(2)
                    .any(|w| w == [OsString::from("--version"), OsString::from(platform)])
            );
            assert!(
                !argv.contains(&OsString::from("--prefix")),
                "the platform keeps its own prefix: {argv:?}"
            );
            assert_eq!(
                report.message.as_deref(),
                Some(
                    "updated your journal. it now updates with the solstone installer, from where it is."
                )
            );
            assert_eq!(report.platform_version.as_deref(), Some(platform));
        }
    }

    #[test]
    fn a_native_tree_elsewhere_keeps_its_own_installer() {
        let home = tempfile::tempdir().unwrap();
        let prefix = home.path().join("elsewhere/solstone-journal");
        make_tree(&prefix, "2.0.48");
        let (report, sources, calls) = standalone_update(&prefix, &listing("2.0.49-r1", "2.0.49"));
        assert_eq!(sources, vec![InstallerSource::Native]);
        assert!(calls[0].contains(&OsString::from("--prefix")));
        assert_eq!(report.message.as_deref(), Some("updated your journal."));
    }

    #[test]
    fn a_taken_over_journal_updates_in_its_own_prefix_with_the_platform_prefix_on_argv() {
        let home = tempfile::tempdir().unwrap();
        let journal_prefix = home.path().join(".local/solstone-journal");
        let platform_prefix = home.path().join(".local");
        make_tree(&journal_prefix, "2.0.48");
        let data = home.path().join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(
            data.join("install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n[component:journal]\nroute=tree\nstatus=installed\nprefix={}\n",
                platform_prefix.display(),
                journal_prefix.display()
            ),
        )
        .unwrap();
        let exe = journal_prefix.join("current/bin/solstone");
        let etc = home.path().join("etc");
        match classify_ownership(&exe, &data, &etc, &MockPackageProbe(false)) {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformTree);
                assert_eq!(pos.prefix.as_deref(), Some(journal_prefix.as_path()));
                assert_eq!(
                    pos.platform_prefix.as_deref(),
                    Some(platform_prefix.as_path())
                );
            }
            other => panic!("{other:?}"),
        }
        let runner = ScriptedRunner {
            responses: Mutex::new(vec![response(true, serde_json::json!({}))]),
            recorded_args: Mutex::new(vec![]),
        };
        let fetch = SourceFetch {
            script_path: home.path().join("installer.sh"),
            sources: Mutex::new(vec![]),
        };
        perform(
            &listing("2.0.49-r1", "2.0.49"),
            &runner,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &parse_args(&[OsString::from("--yes")]).unwrap(),
        )
        .unwrap();
        let calls = runner.recorded_args.lock().unwrap();
        assert!(calls[0].windows(2).any(|w| w
            == [
                OsString::from("--prefix"),
                platform_prefix.clone().into_os_string()
            ]));
    }

    #[test]
    fn an_unrecorded_package_names_the_step_that_records_it() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let exe = temp.path().join("usr/bin/solstone");
        for (owned, expected) in [(true, Some("install-not-owned")), (false, None)] {
            match classify_ownership(
                &exe,
                &data,
                &temp.path().join("etc"),
                &MockPackageProbe(owned),
            ) {
                OwnershipResult::Refusal { code, message } => {
                    assert_eq!(Some(code.as_str()), expected);
                    assert!(message.contains("sh -s -- --upgrade once"), "{message}");
                }
                OwnershipResult::NotOwned => assert_eq!(expected, None),
                other => panic!("{other:?}"),
            }
        }
    }

    struct RepoProbe {
        journal: &'static str,
        desktop: Option<&'static str>,
    }

    impl PackageProbe for RepoProbe {
        fn owns_journal(&self, _executable: &Path) -> bool {
            true
        }
        fn journal_version(&self, _executable: &Path) -> Option<String> {
            Some(self.journal.to_owned())
        }
        fn payload_matches(&self, _executable: &Path, _version: &str) -> bool {
            true
        }
        fn package_route(&self, _executable: &Path) -> Option<String> {
            Some("rpm".to_owned())
        }
        fn installed_package_version(&self, package_name: &str) -> Option<String> {
            if package_name == "solstone-linux" {
                self.desktop.map(str::to_owned)
            } else {
                None
            }
        }
    }

    #[test]
    fn check_detects_desktop_only_recut_for_repo_package_and_clears_after_upgrade() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(etc.join("yum.repos.d")).unwrap();
        fs::write(
            etc.join("yum.repos.d/solstone.repo"),
            "[solstone]\nbaseurl=https://updates.solstone.app/rpm/release/$basearch\n",
        )
        .unwrap();

        let catalogue = Catalogue {
            answer: Ok(CatalogueListing {
                platform_version: "2.0.76-r2".to_owned(),
                journal_version: "2.0.76".to_owned(),
                desktop_version: Some("2.0.41".to_owned()),
                installer: None,
                bootstrap: None,
                pq: None,
            }),
            asked: Mutex::new(Vec::new()),
        };
        let exe = Path::new("/usr/bin/solstone");

        let before = check(
            &catalogue,
            &RepoProbe {
                journal: "2.0.76",
                desktop: Some("2.0.40"),
            },
            exe,
            &data,
            &etc,
            true,
            None,
        );
        assert_eq!(before.availability, Availability::Available);
        assert_eq!(before.latest_platform_version.as_deref(), Some("2.0.76-r2"));

        let after = check(
            &catalogue,
            &RepoProbe {
                journal: "2.0.76",
                desktop: Some("2.0.41"),
            },
            exe,
            &data,
            &etc,
            true,
            None,
        );
        assert_eq!(after.availability, Availability::NotAvailable);
    }

    #[test]
    fn pending_package_adoption_reports_available_at_same_coordinate() {
        struct PendingAdoptProbe;
        impl PackageProbe for PendingAdoptProbe {
            fn owns_journal(&self, _: &Path) -> bool {
                true
            }
            fn journal_version(&self, _: &Path) -> Option<String> {
                Some("2.0.103".to_owned())
            }
            fn package_route(&self, _: &Path) -> Option<String> {
                Some("deb".to_owned())
            }
            fn package_db_state(
                &self,
                route: &str,
                package_name: &str,
            ) -> Option<ownership::PackageDbState> {
                if route == "deb" && package_name == "solstone-journal" {
                    Some(ownership::PackageDbState::Installed {
                        version: "2.0.103".to_owned(),
                        arch: "amd64".to_owned(),
                    })
                } else {
                    None
                }
            }
        }
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(etc.join("solstone")).unwrap();
        let sha = "a".repeat(64);
        let build = "b".repeat(64);
        fs::write(
            etc.join("solstone/install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\narch=x86_64\nplatform_version=2.0.103-r1\nphase=pending\nintended_platform_version=2.0.103-r1\n\n\
                 [component:journal]\nphase=payload\nstatus=payload\nrole=journal\nroute=deb\nservice_policy=start\npackage_name=solstone-journal\npackage_version=2.0.103\npackage_arch=amd64\nartifact_sha256={sha}\npayload_build_id={build}\n\
                 adopt_prior_role=journal\nadopt_prior_route=deb\nadopt_prior_package_name=solstone-journal\nadopt_prior_package_version=2.0.102\nadopt_prior_package_arch=amd64\n"
            ),
        )
        .unwrap();
        let catalogue = Catalogue {
            answer: Ok(CatalogueListing {
                platform_version: "2.0.103-r1".to_owned(),
                journal_version: "2.0.103".to_owned(),
                desktop_version: None,
                installer: None,
                bootstrap: None,
                pq: None,
            }),
            asked: Mutex::new(Vec::new()),
        };
        let rep = check(
            &catalogue,
            &PendingAdoptProbe,
            Path::new("/usr/bin/solstone"),
            &data,
            &etc,
            true,
            None,
        );
        assert_eq!(rep.availability, Availability::Available);
        assert_eq!(
            rep.target
                .as_ref()
                .and_then(|t| t.platform_version.as_deref()),
            Some("2.0.103-r1")
        );
    }

    #[test]
    fn is_preactivation_refusal_clears_only_zero_mutation_refusals() {
        let pre = serde_json::json!({
            "status": "refusal",
            "root_code": "signature-invalid",
            "components": {
                "journal": {"status": "failed", "phase": "failed"},
                "desktop": {"status": "failed", "phase": "failed"}
            }
        });
        assert!(is_preactivation_refusal(&pre));

        // Extended package-handoff refusal codes require explicit mutation_state == "none".
        let declined_no_state = serde_json::json!({
            "status": "refusal",
            "root_code": "consent-declined",
            "components": {
                "journal": {"status": "failed", "phase": "failed"}
            }
        });
        assert!(!is_preactivation_refusal(&declined_no_state));

        let declined_clean = serde_json::json!({
            "status": "refusal",
            "root_code": "consent-declined",
            "mutation_state": "none",
            "components": {
                "journal": {"status": "unchanged", "phase": "complete"},
                "desktop": {"status": "failed", "phase": "failed"}
            }
        });
        assert!(is_preactivation_refusal(&declined_clean));

        let declined_started = serde_json::json!({
            "status": "refusal",
            "root_code": "consent-declined",
            "mutation_state": "started",
            "components": {
                "journal": {"status": "succeeded", "phase": "complete"},
                "desktop": {"status": "failed", "phase": "failed"}
            }
        });
        assert!(!is_preactivation_refusal(&declined_started));

        let locked_clean = serde_json::json!({
            "status": "refusal",
            "root_code": "package-locked",
            "mutation_state": "none",
            "components": {}
        });
        assert!(is_preactivation_refusal(&locked_clean));

        let ambiguous = serde_json::json!({
            "status": "refusal",
            "root_code": "signature-invalid",
            "mutation_state": "ambiguous",
            "components": {
                "journal": {"status": "failed", "phase": "failed"}
            }
        });
        assert!(!is_preactivation_refusal(&ambiguous));

        let bad_components = serde_json::json!({
            "status": "refusal",
            "root_code": "signature-invalid",
            "mutation_state": "none",
            "components": []
        });
        assert!(!is_preactivation_refusal(&bad_components));

        let partial = serde_json::json!({
            "status": "refusal",
            "root_code": "downgrade-refused",
            "components": {
                "journal": {"status": "succeeded", "phase": "complete"},
                "desktop": {"status": "failed", "phase": "failed"}
            }
        });
        assert!(!is_preactivation_refusal(&partial));

        let interrupted = serde_json::json!({
            "status": "refusal",
            "root_code": "setup-failed",
            "mutation_state": "none",
            "components": {
                "journal": {"status": "failed", "phase": "failed"}
            }
        });
        assert!(!is_preactivation_refusal(&interrupted));

        let missing_status = serde_json::json!({
            "root_code": "signature-invalid",
            "mutation_state": "none",
            "components": {}
        });
        assert!(!is_preactivation_refusal(&missing_status));
    }

    #[test]
    fn install_lock_blocks_competing_run_and_retry_refusal_restores_prior_pending() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_tree(&prefix, "2.0.48");
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");
        let exe = prefix.join("current/bin/solstone");
        let cat = listing("2.0.49-r1", "2.0.49");
        let pin = auth::active_root_pin().unwrap();

        let active_pending = auth::PendingInstall {
            coordinate: "2.0.49-r1".to_owned(),
            journal_version: "2.0.49".to_owned(),
            offer_sha256: auth::hex(&auth::sha256(b"fixture-offer")),
            offer_sequence: 1,
            started_unix: 100,
            components: vec!["journal".to_owned()],
        };
        let guard = auth::try_acquire_install_lock(&data).unwrap().unwrap();
        assert!(
            auth::record_pending_install(&data, &pin, "release", active_pending.clone())
                .unwrap()
                .is_none()
        );
        // Authority state reads remain independent while install.lock is held.
        assert!(auth::read_state(&data, &pin).unwrap().is_some());

        // Competing run for the SAME offer hash returns route-busy without touching pending_install.
        let runner_busy = ScriptedRunner {
            responses: Mutex::new(vec![]),
            recorded_args: Mutex::new(vec![]),
        };
        let fetch = ScriptedFetch {
            script_path: temp.path().join("install.sh"),
            fetch_called: Mutex::new(false),
        };
        let (busy_rep, busy_rc) = perform(
            &cat,
            &runner_busy,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &parse_args(&[OsString::from("--yes")]).unwrap(),
        )
        .unwrap_err();
        assert_eq!(busy_rc, 1);
        assert_eq!(busy_rep.code.as_deref(), Some("route-busy"));
        assert!(runner_busy.recorded_args.lock().unwrap().is_empty());
        assert_eq!(
            auth::read_state(&data, &pin).unwrap().unwrap().lanes["solstone-linux-tree/release"]
                .pending_install
                .as_ref(),
            Some(&active_pending)
        );

        // Simulate active owner interruption (lock released on exit/SIGKILL, pending stays).
        drop(guard);

        // Retry with a newer offer that refuses signature-invalid before activation MUST restore
        // the earlier interrupted marker instead of wiping pending_install to None.
        let prior_interrupted = auth::PendingInstall {
            coordinate: "2.0.49-r1".to_owned(),
            journal_version: "2.0.49".to_owned(),
            offer_sha256: "b".repeat(64),
            offer_sequence: 1,
            started_unix: 100,
            components: vec!["journal".to_owned()],
        };
        let _ = auth::record_pending_install(&data, &pin, "release", prior_interrupted.clone())
            .unwrap();
        let runner_refuse = ScriptedRunner {
            responses: Mutex::new(vec![response(
                false,
                serde_json::json!({
                    "status": "refusal",
                    "root_code": "signature-invalid",
                    "mutation_state": "none",
                    "components": {"journal": {"role": "journal", "status": "failed", "route": "tree", "phase": "failed"}}
                }),
            )]),
            recorded_args: Mutex::new(vec![]),
        };
        let (ref_rep, _) = perform(
            &listing("2.0.50-r1", "2.0.50"),
            &runner_refuse,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &parse_args(&[OsString::from("--yes")]).unwrap(),
        )
        .unwrap_err();
        assert_eq!(ref_rep.code.as_deref(), Some("signature-invalid"));
        assert_eq!(
            auth::read_state(&data, &pin).unwrap().unwrap().lanes["solstone-linux-tree/release"]
                .pending_install
                .as_ref(),
            Some(&prior_interrupted)
        );

        // Partial failure (non-preactivation) MUST keep the new pending_install for retry.
        let runner_partial = ScriptedRunner {
            responses: Mutex::new(vec![response(
                false,
                serde_json::json!({
                    "status": "failure",
                    "root_code": "component-failed",
                    "mutation_state": "partial",
                    "components": {"journal": {"role": "journal", "status": "failed", "route": "tree", "phase": "failed"}}
                }),
            )]),
            recorded_args: Mutex::new(vec![]),
        };
        let (part_rep, _) = perform(
            &listing("2.0.51-r1", "2.0.51"),
            &runner_partial,
            &fetch,
            &MockPackageProbe(false),
            &exe,
            &data,
            &etc,
            true,
            &parse_args(&[OsString::from("--yes")]).unwrap(),
        )
        .unwrap_err();
        assert_eq!(part_rep.code.as_deref(), Some("component-failed"));
        let kept =
            auth::read_state(&data, &pin).unwrap().unwrap().lanes["solstone-linux-tree/release"]
                .pending_install
                .clone()
                .expect("partial failure keeps pending_install");
        assert_eq!(kept.coordinate, "2.0.51-r1");
        assert_ne!(kept, prior_interrupted);
    }

    #[test]
    fn rollback_alone_or_with_live_mode_flag_refuses_without_network_or_mutation() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        let prefix = temp.path().join("prefix");
        make_tree(&prefix, "2.0.48");
        fs::create_dir_all(&data).unwrap();
        fs::write(
            data.join("install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
                prefix.display()
            ),
        )
        .unwrap();
        let exe = prefix.join("current/bin/solstone");
        let conf_before = fs::read(data.join("install.conf")).unwrap();
        let receipt_before = fs::read(prefix.join("install-receipt")).unwrap();

        for argv in [&["--rollback"][..], &["--rollback", "--unhold"][..]] {
            let runner = ScriptedRunner {
                responses: Mutex::new(vec![]),
                recorded_args: Mutex::new(vec![]),
            };
            let fetch = ScriptedFetch {
                script_path: temp.path().join("install.sh"),
                fetch_called: Mutex::new(false),
            };
            let args = parse_args(&argv.iter().map(OsString::from).collect::<Vec<_>>()).unwrap();
            let (rep, rc) = perform(
                &listing("2.0.49-r1", "2.0.49"),
                &runner,
                &fetch,
                &MockPackageProbe(false),
                &exe,
                &data,
                &etc,
                true,
                &args,
            )
            .unwrap_err();
            assert_eq!(rc, 1);
            assert_eq!(rep.code.as_deref(), Some("downgrade-refused"));
            assert!(!*fetch.fetch_called.lock().unwrap());
            assert!(runner.recorded_args.lock().unwrap().is_empty());
            assert_eq!(fs::read(data.join("install.conf")).unwrap(), conf_before);
            assert_eq!(
                fs::read(prefix.join("install-receipt")).unwrap(),
                receipt_before
            );
        }
    }
}

/// Whether an installer refusal JSON proves the run exited before activating
/// any component, so `pending_install` should not be left behind as if an
/// interruption occurred.
pub(crate) fn is_preactivation_refusal(value: &serde_json::Value) -> bool {
    if value["status"].as_str() != Some("refusal") {
        return false;
    }
    let Some(code) = value["root_code"].as_str() else {
        return false;
    };
    let legacy_pre_mutation_code = matches!(
        code,
        "signature-invalid"
            | "digest-mismatch"
            | "downgrade-refused"
            | "downgrade-route-unsupported"
            | "pq-missing"
            | "pq-offer-mismatch"
            | "ownership-unknown"
            | "route-busy"
    );
    let extended_pre_activation_code = matches!(
        code,
        "consent-required"
            | "consent-declined"
            | "privilege-required"
            | "plan-invalid"
            | "stale-plan"
            | "package-unconfigured"
            | "missing-package-tool"
            | "user-session-required"
            | "helper-missing"
            | "archive-missing"
            | "archive-unparseable"
            | "verifier-missing"
            | "package-locked"
            | "lock-dir-symlink"
            | "lock-file-symlink"
            | "stage-owner-invalid"
            | "stage-dir-invalid"
            | "test-flags-forbidden"
    );
    let mutation_state_ok = match value.get("mutation_state") {
        Some(raw) => {
            raw.as_str() == Some("none")
                && (legacy_pre_mutation_code || extended_pre_activation_code)
        }
        None => legacy_pre_mutation_code,
    };
    if !mutation_state_ok {
        return false;
    }
    match value.get("components") {
        None | Some(serde_json::Value::Null) => true,
        Some(serde_json::Value::Object(map)) => map.values().all(|c| {
            let status = c["status"].as_str();
            let phase = c["phase"].as_str();
            if matches!(
                status,
                Some("succeeded" | "installed" | "removed" | "unknown")
            ) {
                return false;
            }
            if status != Some("unchanged")
                && matches!(
                    phase,
                    Some("complete" | "intended" | "payload" | "removed" | "unknown")
                )
            {
                return false;
            }
            true
        }),
        Some(_) => false,
    }
}

#[cfg(all(test, target_os = "linux"))]
mod owner_context_tests {
    use super::*;
    use std::ffi::OsStr;
    #[test]
    fn owner_data_directory_never_falls_back_to_the_working_directory() {
        assert_eq!(owner_data_dir_from(None, None), None);
        assert_eq!(
            owner_data_dir_from(
                Some(OsStr::new("relative")),
                Some(OsStr::new("also-relative"))
            ),
            None
        );
        assert_eq!(
            owner_data_dir_from(Some(OsStr::new("/data")), Some(OsStr::new("/home/owner"))),
            Some("/data/solstone".into())
        );
        assert_eq!(
            owner_data_dir_from(
                Some(OsStr::new("relative")),
                Some(OsStr::new("/home/owner"))
            ),
            Some("/home/owner/.local/share/solstone".into())
        );
    }

    #[test]
    fn persisted_floor_helpers_enforce_offline_offer_floor_and_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("owner");
        let auth_dir = data.join("update-auth");
        std::fs::create_dir_all(&auth_dir).unwrap();
        let floor_path = auth_dir.join("offline-offer-floor.json");
        let digest = "a".repeat(64);
        let floor_json = serde_json::json!({
            "v": 1,
            "lanes": {
                "solstone-linux-tree/release": {
                    "sequence": 11,
                    "offer_sha256": digest,
                    "coordinate": "2.0.103-r2",
                    "version": [2, 0, 103],
                    "revision": 2,
                    "target_path": "solstone-journal/release/2.0.103/solstone-journal-2.0.103-linux-x86_64.tar.gz",
                    "target_sha256": digest,
                    "advisory": {
                        "path": format!("security/advisories/{digest}.json"),
                        "sequence": 1,
                        "length": 128,
                        "sha256": digest,
                    }
                }
            }
        });
        std::fs::write(&floor_path, serde_json::to_vec(&floor_json).unwrap()).unwrap();

        let mk_listing = |plat: &str, jver: &str| CatalogueListing {
            platform_version: plat.to_owned(),
            journal_version: jver.to_owned(),
            desktop_version: None,
            installer: None,
            bootstrap: None,
            pq: None,
        };
        assert_eq!(
            check_persisted_floors(&data, "release", &mk_listing("2.0.102-r9", "2.0.102"))
                .unwrap_err()
                .0,
            "downgrade-refused"
        );
        assert_eq!(
            check_persisted_floors(&data, "release", &mk_listing("2.0.103-r1", "2.0.103"))
                .unwrap_err()
                .0,
            "downgrade-refused"
        );
        check_persisted_floors(&data, "release", &mk_listing("2.0.103-r2", "2.0.103")).unwrap();

        let pos = PositiveOwnership {
            route_kind: RouteKind::NativeTree,
            prefix: Some(dir.path().join("prefix")),
            platform_prefix: None,
            lane: "release".to_owned(),
            current_journal_version: "2.0.102".to_owned(),
            current_platform_version: None,
            pending_package_coordinate: None,
            components: Vec::new(),
        };
        assert!(requested_version_is_below_floor(&pos, &data, "release", "2.0.102", None).unwrap());
        assert!(
            requested_version_is_below_floor(&pos, &data, "release", "2.0.103-r1", None).unwrap()
        );
        assert!(
            !requested_version_is_below_floor(&pos, &data, "release", "2.0.103-r2", None).unwrap()
        );
        assert!(
            !requested_version_is_below_floor(&pos, &data, "release", "2.0.103", None).unwrap()
        );

        std::fs::write(&floor_path, b"{not-valid-json").unwrap();
        assert_eq!(
            check_persisted_floors(&data, "release", &mk_listing("2.0.104-r1", "2.0.104"))
                .unwrap_err()
                .0,
            "pq-state-corrupt"
        );
        assert_eq!(
            requested_version_is_below_floor(&pos, &data, "release", "2.0.104-r1", None)
                .unwrap_err()
                .0,
            "pq-state-corrupt"
        );

        let target = dir.path().join("elsewhere.json");
        std::fs::write(&target, serde_json::to_vec(&floor_json).unwrap()).unwrap();
        std::fs::remove_file(&floor_path).unwrap();
        std::os::unix::fs::symlink(&target, &floor_path).unwrap();
        assert_eq!(
            check_persisted_floors(&data, "release", &mk_listing("2.0.104-r1", "2.0.104"))
                .unwrap_err()
                .0,
            "pq-state-corrupt"
        );
    }
}
