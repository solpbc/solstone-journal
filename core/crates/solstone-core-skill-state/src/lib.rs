// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only inspection of source-checkout router-skill links.
//!
//! It also compares user-skill directory trees, still read-only.

use solstone_core_cli_copy::{ENGLISH, MessageDetail, display_for};

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

pub mod setup_failure;

pub const ROUTER_SKILL_NAMES: [&str; 2] = ["solstone", "journal"];
pub const USER_SKILL_NAME: &str = "solstone";

/// Canonical payload anchors that identify a live 2.x solstone payload root.
/// Verified against `solstone_core_journal::LAYOUT_*_ANCHOR` by tests in
/// `solstone-core-sol` without widening this crate's dependency graph.
pub const PAYLOAD_LAYOUT_ANCHORS: [&str; 3] = [
    "solstone/talent/journal/contract/bundle.json",
    "solstone/think/contract/layout.json",
    "solstone/think/templates/segment_preamble.md",
];

/// Project skills that earlier releases linked and none links now, with the
/// place each had inside the `solstone` package.
const RETIRED_PROJECT_SKILLS: [(&str, &str); 10] = [
    ("activities", "solstone/apps/activities/talent/activities"),
    ("entities", "solstone/apps/entities/talent/entities"),
    ("health", "solstone/apps/health/talent/health"),
    ("routines", "solstone/talent/routines"),
    ("sol", "solstone/talent/sol"),
    ("speakers", "solstone/apps/speakers/talent/speakers"),
    ("support", "solstone/apps/support/talent/support"),
    ("todos", "solstone/apps/todos/talent/todos"),
    (
        "transcripts",
        "solstone/apps/transcripts/talent/transcripts",
    ),
    ("vit", "solstone/talent/vit"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserSkillAgent {
    pub name: &'static str,
    pub parent_dir: &'static str,
    pub skills_dir: &'static str,
    pub silent_when_default_all: bool,
}

/// Canonical home-directory agent skill targets shared across CLI, startup
/// refresh, setup, and clean uninstall.
pub const USER_SKILL_AGENTS: [UserSkillAgent; 4] = [
    UserSkillAgent {
        name: "claude",
        parent_dir: ".claude",
        skills_dir: ".claude/skills",
        silent_when_default_all: false,
    },
    UserSkillAgent {
        name: "codex",
        parent_dir: ".codex",
        skills_dir: ".codex/skills",
        silent_when_default_all: false,
    },
    UserSkillAgent {
        name: "gemini",
        parent_dir: ".gemini",
        skills_dir: ".gemini/skills",
        silent_when_default_all: true,
    },
    UserSkillAgent {
        name: "agents",
        parent_dir: ".agents",
        skills_dir: ".agents/skills",
        silent_when_default_all: true,
    },
];

pub fn user_skill_paths(home: &Path) -> [PathBuf; 4] {
    USER_SKILL_AGENTS.map(|agent| home.join(agent.skills_dir).join(USER_SKILL_NAME))
}

pub fn user_skills_state_path(home: &Path) -> PathBuf {
    home.join(".config")
        .join("solstone")
        .join("user-skills.json")
}

pub fn user_skills_lock_path(home: &Path) -> PathBuf {
    home.join(".config")
        .join("solstone")
        .join("user-skills.lock")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouterSkillLinkState {
    Installed,
    Outdated,
    Missing,
    Foreign,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectRouterEntry {
    Missing,
    CurrentLink,
    OwnedOutdatedLink { target: PathBuf },
    ForeignLink { target: PathBuf },
    NonSymlink,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRouterClassification {
    pub link: PathBuf,
    pub expected_target: String,
    pub entry: ProjectRouterEntry,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterSkillLink {
    pub name: String,
    pub source: PathBuf,
    pub link: PathBuf,
    pub expected_target: String,
    pub state: RouterSkillLinkState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleRouterSkillLink {
    pub name: OsString,
    pub link: PathBuf,
}

/// Locate the two canonical router-skill source directories.
pub fn discover_project_sources(project_root: &Path) -> Result<Vec<PathBuf>, String> {
    discover_project_sources_checked(project_root).map_err(|path| {
        display_for(
            ENGLISH,
            "journal.cli.sol.skills.project.missing",
            [("path", &(path.display()))],
        )
    })
}

pub fn discover_project_sources_checked(project_root: &Path) -> Result<Vec<PathBuf>, PathBuf> {
    let mut sources = Vec::new();
    for name in ROUTER_SKILL_NAMES {
        let source = project_root.join("solstone").join("talent").join(name);
        let skill_file = source.join("SKILL.md");
        if !skill_file.is_file() {
            return Err(skill_file);
        }
        sources.push(source);
    }
    sources.sort();
    Ok(sources)
}

/// Return the lexical relative target used for project skill symlinks.
pub fn expected_link_target(source: &Path, link_parent: &Path) -> String {
    lexical_relpath(source, link_parent)
}

/// Format `solstone skills install --project <path>` with minimal POSIX shell
/// quoting when `project` contains whitespace or shell metacharacters.
pub fn project_install_command(project: &Path) -> String {
    format!(
        "solstone skills install --project {}",
        shell_quote_arg(&project.display().to_string())
    )
}

fn shell_quote_arg(value: &str) -> String {
    if !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(byte, b'/' | b'.' | b'_' | b'-' | b'+' | b':' | b'@')
        })
    {
        return value.to_owned();
    }
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

/// Classify a single router-skill slot under `link_parent` against the current
/// `project_root`.
///
/// This is the single ownership authority shared across project skill install,
/// uninstall, list, and doctor checks. It preserves foreign or uncertain links
/// and only marks a differing symlink as `OwnedOutdatedLink` when grounded
/// evidence proves an earlier solstone release created it.
pub fn classify_project_router_entry(
    project_root: &Path,
    link_parent: &Path,
    name: &str,
) -> io::Result<ProjectRouterClassification> {
    let norm_project_root = normalize_existing_ancestors(project_root);
    let norm_parent = normalize_existing_ancestors(link_parent);
    let norm_source = norm_project_root.join("solstone").join("talent").join(name);
    let expected_target = expected_link_target(&norm_source, &norm_parent);
    let link = link_parent.join(name);
    let metadata = match fs::symlink_metadata(&link) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(ProjectRouterClassification {
                link,
                expected_target,
                entry: ProjectRouterEntry::Missing,
            });
        }
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_symlink() {
        return Ok(ProjectRouterClassification {
            link,
            expected_target,
            entry: ProjectRouterEntry::NonSymlink,
        });
    }
    let raw_target = fs::read_link(&link)?;
    let entry = if raw_target.as_os_str() == OsStr::new(&expected_target) {
        ProjectRouterEntry::CurrentLink
    } else if is_owned_outdated_project_skill_target(
        &norm_project_root,
        &norm_parent,
        &link,
        name,
        &raw_target,
    ) {
        ProjectRouterEntry::OwnedOutdatedLink { target: raw_target }
    } else {
        ProjectRouterEntry::ForeignLink { target: raw_target }
    };
    Ok(ProjectRouterClassification {
        link,
        expected_target,
        entry,
    })
}

/// Inspect each expected router-skill link without modifying the project.
pub fn inspect_router_skill_links(
    project_root: &Path,
    link_parent: &Path,
) -> Result<Vec<RouterSkillLink>, String> {
    inspect_router_skill_links_checked(project_root, link_parent).map_err(|path| {
        display_for(
            ENGLISH,
            "journal.cli.sol.skills.project.missing",
            [("path", &(path.display()))],
        )
    })
}

pub fn inspect_router_skill_links_checked(
    project_root: &Path,
    link_parent: &Path,
) -> Result<Vec<RouterSkillLink>, PathBuf> {
    discover_project_sources_checked(project_root).map(|sources| {
        let norm_project_root = normalize_existing_ancestors(project_root);
        let norm_parent = normalize_existing_ancestors(link_parent);
        sources
            .into_iter()
            .map(|source| {
                let name = source
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default()
                    .to_owned();
                match classify_project_router_entry(project_root, link_parent, &name) {
                    Ok(classified) => {
                        let state = match classified.entry {
                            ProjectRouterEntry::CurrentLink => RouterSkillLinkState::Installed,
                            ProjectRouterEntry::OwnedOutdatedLink { .. } => {
                                RouterSkillLinkState::Outdated
                            }
                            ProjectRouterEntry::Missing => RouterSkillLinkState::Missing,
                            ProjectRouterEntry::ForeignLink { .. }
                            | ProjectRouterEntry::NonSymlink => RouterSkillLinkState::Foreign,
                        };
                        RouterSkillLink {
                            name,
                            source,
                            link: classified.link,
                            expected_target: classified.expected_target,
                            state,
                        }
                    }
                    Err(_) => {
                        let link = link_parent.join(&name);
                        let norm_source = norm_project_root
                            .join("solstone")
                            .join("talent")
                            .join(&name);
                        let expected_target = expected_link_target(&norm_source, &norm_parent);
                        // Preserve `Missing` when no evidence shows the entry exists
                        // (e.g. unreadable or non-directory parent, which `doctor`
                        // surfaces through `stale_router_skill_links`). Map only an
                        // existing unreadable link entry to `Foreign`.
                        let state = if link.exists() || fs::symlink_metadata(&link).is_ok() {
                            RouterSkillLinkState::Foreign
                        } else {
                            RouterSkillLinkState::Missing
                        };
                        RouterSkillLink {
                            name,
                            source,
                            link,
                            expected_target,
                            state,
                        }
                    }
                }
            })
            .collect()
    })
}

fn is_owned_outdated_project_skill_target(
    norm_project_root: &Path,
    norm_parent: &Path,
    link: &Path,
    name: &str,
    raw_target: &Path,
) -> bool {
    if !ROUTER_SKILL_NAMES.contains(&name) {
        return false;
    }
    let Some(root_segments) = parse_relative_router_skill_root_segments(raw_target, name) else {
        return false;
    };
    let raw_root = PathBuf::from(root_segments.join("/"));
    let target_path = norm_parent.join(raw_target);
    let live_root = norm_parent.join(&raw_root);

    let target_meta = fs::symlink_metadata(&target_path);
    let link_follow = fs::metadata(link);

    // Live target branch: never falls through to dangling-link exceptions.
    if target_meta.is_ok() {
        return is_live_payload_root(&live_root, name)
            || is_live_python_package_root(&root_segments, &live_root, name)
            || is_live_historical_checkout_root(
                &root_segments,
                norm_project_root,
                norm_parent,
                &raw_root,
                &live_root,
                name,
            );
    }

    // Dangling branch: both direct target stat and kernel link follow must be
    // genuinely NotFound (never ELOOP, PermissionDenied, or NotADirectory).
    let genuinely_dangling = matches!(&target_meta, Err(error) if error.kind() == io::ErrorKind::NotFound)
        && matches!(&link_follow, Err(error) if error.kind() == io::ErrorKind::NotFound);
    if !genuinely_dangling {
        return false;
    }

    is_same_versioned_install_prefix(norm_project_root, norm_parent, &raw_root)
        || matches_python_package_root(&root_segments)
        || matches_dangling_historical_checkout_root(
            &root_segments,
            norm_project_root,
            norm_parent,
            &raw_root,
        )
}

/// Parse a relative project-skill symlink target strictly:
/// - UTF-8, no empty segments (no leading `/`, trailing `/`, or `//`)
/// - no `.` (`CurDir`) segments
/// - at least two leading `..` segments, and no `..` after the leading run
/// - ends with exact `solstone/talent/<name>`
fn parse_relative_router_skill_root_segments<'a>(
    raw_target: &'a Path,
    name: &str,
) -> Option<Vec<&'a str>> {
    let raw = raw_target.to_str()?;
    if raw.is_empty() || raw.contains('\\') {
        return None;
    }
    let segments: Vec<&str> = raw.split('/').collect();
    if segments.len() < 5 {
        return None;
    }
    if segments
        .iter()
        .any(|segment| segment.is_empty() || *segment == ".")
    {
        return None;
    }
    if segments[0] != ".." || segments[1] != ".." {
        return None;
    }
    let parent_count = segments
        .iter()
        .take_while(|segment| **segment == "..")
        .count();
    if segments[parent_count..].contains(&"..") {
        return None;
    }
    let tail_start = segments.len() - 3;
    if segments[tail_start..] != ["solstone", "talent", name] {
        return None;
    }
    Some(segments[..tail_start].to_vec())
}

fn is_regular_file_without_inner_symlinks(root: &Path, relative: &str) -> bool {
    let mut current = root.to_path_buf();
    let mut components = relative.split('/').peekable();
    while let Some(part) = components.next() {
        current.push(part);
        let Ok(metadata) = fs::symlink_metadata(&current) else {
            return false;
        };
        if metadata.file_type().is_symlink() {
            return false;
        }
        if components.peek().is_some() {
            if !metadata.is_dir() {
                return false;
            }
        } else if !metadata.is_file() {
            return false;
        }
    }
    true
}

fn is_live_payload_root(live_root: &Path, name: &str) -> bool {
    if !fs::metadata(live_root).is_ok_and(|metadata| metadata.is_dir()) {
        return false;
    }
    let skill_rel = format!("solstone/talent/{name}/SKILL.md");
    is_regular_file_without_inner_symlinks(live_root, &skill_rel)
        && PAYLOAD_LAYOUT_ANCHORS
            .iter()
            .all(|anchor| is_regular_file_without_inner_symlinks(live_root, anchor))
}

fn matches_python_package_root(root_segments: &[&str]) -> bool {
    let len = root_segments.len();
    len >= 5
        && matches!(root_segments[len - 1], "site-packages" | "dist-packages")
        && root_segments[len - 2].starts_with("python")
        && matches!(root_segments[len - 3], "lib" | "lib64")
}

fn is_live_python_package_root(root_segments: &[&str], live_root: &Path, name: &str) -> bool {
    if !matches_python_package_root(root_segments)
        || !fs::metadata(live_root).is_ok_and(|metadata| metadata.is_dir())
    {
        return false;
    }
    let skill_rel = format!("solstone/talent/{name}/SKILL.md");
    is_regular_file_without_inner_symlinks(live_root, "solstone/__init__.py")
        && is_regular_file_without_inner_symlinks(live_root, &skill_rel)
}

fn checkout_root_of_payload(payload_root: &Path) -> Option<PathBuf> {
    if payload_root.file_name() != Some(OsStr::new("payload")) {
        return None;
    }
    let core = payload_root.parent()?;
    if core.file_name() != Some(OsStr::new("core")) {
        return None;
    }
    Some(core.parent()?.to_path_buf())
}

fn is_live_historical_checkout_root(
    root_segments: &[&str],
    norm_project_root: &Path,
    norm_parent: &Path,
    raw_root: &Path,
    live_root: &Path,
    name: &str,
) -> bool {
    let shape_matches = root_segments == ["..", "..", ".."]
        || checkout_root_of_payload(norm_project_root).is_some_and(|checkout_root| {
            normalize_existing_ancestors(&lexical_normalize(&norm_parent.join(raw_root)))
                == checkout_root
        });
    if !shape_matches || !fs::metadata(live_root).is_ok_and(|metadata| metadata.is_dir()) {
        return false;
    }
    let skill_rel = format!("solstone/talent/{name}/SKILL.md");
    is_regular_file_without_inner_symlinks(live_root, "pyproject.toml")
        && pyproject_declares_solstone(&live_root.join("pyproject.toml"))
        && is_regular_file_without_inner_symlinks(live_root, "solstone/__init__.py")
        && is_regular_file_without_inner_symlinks(live_root, &skill_rel)
}

/// Bounded check that a historical checkout's `pyproject.toml` declares the
/// `solstone` package under `[project]`, avoiding independent checkout-root
/// probing while rejecting unrelated Python projects.
fn pyproject_declares_solstone(path: &Path) -> bool {
    use std::io::Read as _;

    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    const LIMIT: usize = 16 * 1024;
    let mut text = String::new();
    if file
        .take(LIMIT as u64 + 1)
        .read_to_string(&mut text)
        .is_err()
        || text.len() > LIMIT
    {
        return false;
    }
    let Ok(document) = text.parse::<toml_edit::DocumentMut>() else {
        return false;
    };
    document
        .get("project")
        .and_then(|project| project.get("name"))
        .and_then(toml_edit::Item::as_str)
        == Some("solstone")
}

fn matches_dangling_historical_checkout_root(
    root_segments: &[&str],
    norm_project_root: &Path,
    norm_parent: &Path,
    raw_root: &Path,
) -> bool {
    if root_segments == ["..", "..", ".."] || root_segments == ["..", "..", "..", "core", "payload"]
    {
        return true;
    }
    checkout_root_of_payload(norm_project_root).is_some_and(|checkout_root| {
        normalize_existing_ancestors(&lexical_normalize(&norm_parent.join(raw_root)))
            == checkout_root
    })
}

fn is_version_digest12_dir(name: &str) -> bool {
    let Some((version, digest)) = name.split_once('-') else {
        return false;
    };
    let mut parts = version.split('.');
    let valid_version = matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(major), Some(minor), Some(patch), None)
            if !major.is_empty()
                && major.bytes().all(|byte| byte.is_ascii_digit())
                && !minor.is_empty()
                && minor.bytes().all(|byte| byte.is_ascii_digit())
                && !patch.is_empty()
                && patch.bytes().all(|byte| byte.is_ascii_digit())
    );
    let valid_digest = digest.len() == 12
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    valid_version && valid_digest
}

fn versioned_install_prefix(payload_root: &Path) -> Option<PathBuf> {
    if payload_root.file_name() != Some(OsStr::new("share")) {
        return None;
    }
    let parent = payload_root.parent()?;
    let parent_name = parent.file_name()?.to_str()?;
    if parent_name == "current" {
        return Some(parent.parent()?.to_path_buf());
    }
    if is_version_digest12_dir(parent_name) {
        let versions = parent.parent()?;
        if versions.file_name() == Some(OsStr::new("versions")) {
            return Some(versions.parent()?.to_path_buf());
        }
    }
    None
}

fn is_same_versioned_install_prefix(
    norm_project_root: &Path,
    norm_parent: &Path,
    raw_root: &Path,
) -> bool {
    let Some(current_prefix) = versioned_install_prefix(norm_project_root) else {
        return false;
    };
    let lexical_old_root =
        normalize_existing_ancestors(&lexical_normalize(&norm_parent.join(raw_root)));
    versioned_install_prefix(&lexical_old_root)
        .is_some_and(|old_prefix| old_prefix == current_prefix)
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut prefix: Option<OsString> = None;
    let mut rooted = false;
    let mut parts: Vec<OsString> = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(value) => prefix = Some(value.as_os_str().to_os_string()),
            Component::RootDir => rooted = true,
            Component::CurDir => {}
            Component::ParentDir => {
                if parts.last().is_some_and(|part| part != "..") {
                    parts.pop();
                } else if !rooted {
                    parts.push(OsString::from(".."));
                }
            }
            Component::Normal(part) => parts.push(part.to_os_string()),
        }
    }
    let mut out = PathBuf::new();
    if let Some(prefix) = prefix {
        out.push(prefix);
    }
    if rooted {
        out.push(std::path::MAIN_SEPARATOR_STR);
    }
    for part in parts {
        out.push(part);
    }
    out
}

fn normalize_existing_ancestors(path: &Path) -> PathBuf {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(path)
    } else {
        path.to_path_buf()
    };
    let lexical = lexical_normalize(&absolute);
    let mut cursor = lexical;
    let mut missing = Vec::new();
    while !cursor.exists() {
        let Some(name) = cursor.file_name().map(OsString::from) else {
            break;
        };
        missing.push(name);
        let Some(parent) = cursor.parent() else {
            break;
        };
        cursor = parent.to_path_buf();
    }
    let mut resolved = fs::canonicalize(&cursor).unwrap_or(cursor);
    for name in missing.iter().rev() {
        resolved.push(name);
    }
    resolved
}

/// Whether a symlink is a project skill link that an earlier release made and
/// no current one does. The one test of ownership for removing or reporting a
/// leftover link: the name and the target must both be ours. The target need
/// not exist.
pub fn is_retired_project_skill_link(link: &Path) -> io::Result<bool> {
    let Some(place) = link.file_name().and_then(retired_project_skill_place) else {
        return Ok(false);
    };
    fs::read_link(link).map(|target| is_retired_project_skill_target(place, &target))
}

fn retired_project_skill_place(name: &OsStr) -> Option<&'static str> {
    RETIRED_PROJECT_SKILLS
        .iter()
        .find(|(retired, _place)| name == *retired)
        .map(|(_retired, place)| *place)
}

/// Every link was written relative to a skills folder two levels down, so it starts
/// by climbing out of both. It pointed into the checkout holding the journal folder,
/// or into the installed Python package. One that only ends the same way is not ours.
fn is_retired_project_skill_target(place: &str, target: &Path) -> bool {
    let Some(root) = target
        .to_str()
        .and_then(|target| target.strip_prefix("../../"))
        .and_then(|target| target.strip_suffix(place))
    else {
        return false;
    };
    root == "../"
        || matches!(
            root.rsplit('/').collect::<Vec<_>>()[..],
            ["", "site-packages" | "dist-packages", python, "lib" | "lib64", ..]
                if python.starts_with("python")
        )
}

/// Enumerate the leftover links of earlier releases, skipping everything else.
pub fn stale_router_skill_links(link_parent: &Path) -> Result<Vec<StaleRouterSkillLink>, String> {
    let mut entries = match fs::read_dir(link_parent) {
        Ok(entries) => entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    entries.sort();
    Ok(entries
        .into_iter()
        .filter_map(|link| {
            let name = link.file_name()?.to_os_string();
            (fs::symlink_metadata(&link).is_ok_and(|metadata| metadata.file_type().is_symlink())
                && is_retired_project_skill_link(&link).unwrap_or(false))
            .then_some(StaleRouterSkillLink { name, link })
        })
        .collect())
}

fn skill_entry_is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_type().is_symlink() || metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Reject linked, reparse and special entries before a user-skill mutation.
/// Equality alone cannot distinguish an old ordinary copy from an unsafe tree.
pub fn validate_user_skill_copy_entries(root: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(root)?;
    if skill_entry_is_link(&metadata) || !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            MessageDetail::message("journal.cli.sol.skills.tree.directory", []),
        ));
    }
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let child = entry.path();
        let metadata = fs::symlink_metadata(&child)?;
        if skill_entry_is_link(&metadata) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                MessageDetail::message("journal.cli.sol.skills.tree.linked", []),
            ));
        }
        if metadata.is_dir() {
            validate_user_skill_copy_entries(&child)?;
        } else if metadata.is_file() {
            // A differing entry set must not hide unreadable owner entries.
            // Stream through a sink instead of retaining another copy in memory.
            io::copy(&mut fs::File::open(&child)?, &mut io::sink())?;
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                MessageDetail::message("journal.cli.sol.skills.tree.special", []),
            ));
        }
    }
    Ok(())
}

/// Match an installed user copy against the complete bundled skill tree.
/// Extra empty directories, links, reparse points and special entries cannot
/// establish ownership. Missing/unreadable reference data is never a match.
pub fn user_skill_copy_matches(bundled: &Path, installed: &Path) -> std::io::Result<bool> {
    fn compare(source: &Path, target: &Path) -> std::io::Result<bool> {
        let source_meta = fs::symlink_metadata(source)?;
        let target_meta = fs::symlink_metadata(target)?;
        if skill_entry_is_link(&source_meta) || skill_entry_is_link(&target_meta) {
            return Ok(false);
        }
        if source_meta.is_file() && target_meta.is_file() {
            return Ok(
                source_meta.len() == target_meta.len() && fs::read(source)? == fs::read(target)?
            );
        }
        if !source_meta.is_dir() || !target_meta.is_dir() {
            return Ok(false);
        }
        fn names(path: &Path) -> std::io::Result<Vec<OsString>> {
            let mut names = fs::read_dir(path)?
                .map(|entry| entry.map(|entry| entry.file_name()))
                .collect::<std::io::Result<Vec<_>>>()?;
            names.sort();
            Ok(names)
        }
        let source_names = names(source)?;
        if source_names != names(target)? {
            return Ok(false);
        }
        for name in source_names {
            if !compare(&source.join(&name), &target.join(&name))? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    let source_meta = fs::symlink_metadata(bundled)?;
    let target_meta = fs::symlink_metadata(installed)?;
    let skill_meta = fs::symlink_metadata(bundled.join("SKILL.md"))?;
    if !source_meta.is_dir()
        || skill_entry_is_link(&source_meta)
        || !skill_meta.is_file()
        || skill_entry_is_link(&skill_meta)
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            MessageDetail::message("journal.cli.sol.skills.tree.reference", []),
        ));
    }
    if !target_meta.is_dir() || skill_entry_is_link(&target_meta) {
        return Ok(false);
    }
    compare(bundled, installed)
}

fn lexical_relpath(target: &Path, base: &Path) -> String {
    let (target_root, target_parts) = lexical_parts(target);
    let (base_root, base_parts) = lexical_parts(base);
    if target_root != base_root {
        return target.to_string_lossy().to_string();
    }
    let mut common = 0;
    while common < target_parts.len()
        && common < base_parts.len()
        && target_parts[common] == base_parts[common]
    {
        common += 1;
    }
    let mut out = PathBuf::new();
    for _ in common..base_parts.len() {
        out.push("..");
    }
    for part in &target_parts[common..] {
        out.push(part);
    }
    if out.as_os_str().is_empty() {
        ".".to_owned()
    } else {
        out.to_string_lossy().to_string()
    }
}

fn lexical_parts(path: &Path) -> (bool, Vec<OsString>) {
    let mut rooted = false;
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => parts.push(prefix.as_os_str().to_os_string()),
            Component::RootDir => rooted = true,
            Component::CurDir => {}
            Component::ParentDir => {
                if parts.last().is_some_and(|part| part != "..") {
                    parts.pop();
                } else {
                    parts.push(OsString::from(".."));
                }
            }
            Component::Normal(part) => parts.push(part.to_os_string()),
        }
    }
    (rooted, parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::fs;

    // This fixture creates POSIX symlinks; Windows user-skill copies are tested separately.
    #[cfg(unix)]
    #[test]
    fn classifies_expected_foreign_and_stale_links() {
        let root = std::env::temp_dir().join(format!("skill-state-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for name in ROUTER_SKILL_NAMES {
            fs::create_dir_all(root.join("solstone/talent").join(name)).unwrap();
            fs::write(
                root.join("solstone/talent").join(name).join("SKILL.md"),
                "x",
            )
            .unwrap();
        }
        let links = root.join("project/.claude/skills");
        fs::create_dir_all(&links).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            expected_link_target(&root.join("solstone/talent/solstone"), &links),
            links.join("solstone"),
        )
        .unwrap();
        for (name, target) in [
            ("old", "elsewhere"),
            ("health", "elsewhere"),
            (
                "entities",
                "../../../solstone/apps/entities/talent/entities",
            ),
        ] {
            std::os::unix::fs::symlink(target, links.join(name)).unwrap();
        }
        let rows = inspect_router_skill_links(&root, &links).unwrap();
        assert!(
            rows.iter()
                .any(|row| row.name == "solstone" && row.state == RouterSkillLinkState::Installed)
        );
        assert_eq!(
            stale_router_skill_links(&links).unwrap(),
            [StaleRouterSkillLink {
                name: "entities".into(),
                link: links.join("entities"),
            }]
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_leftover_link_is_ours_only_by_name_and_target_together() {
        let ours = |name: &str, target: &str| {
            retired_project_skill_place(OsStr::new(name))
                .is_some_and(|place| is_retired_project_skill_target(place, Path::new(target)))
        };
        let uv = "../../../.local/share/uv/tools/solstone/lib/python3.12/site-packages";
        let system = "../../../../../usr/lib/python3/dist-packages";
        for (name, place) in RETIRED_PROJECT_SKILLS {
            assert!(!ROUTER_SKILL_NAMES.contains(&name), "{name}");
            for target in [
                format!("../../../{place}"),
                format!("{uv}/{place}"),
                format!("{system}/{place}"),
                format!("../../.venv/lib64/python3.12/site-packages/{place}"),
                format!("../../../Library/Python/3.12/lib/python/site-packages/{place}"),
            ] {
                assert!(ours(name, &target), "{name} {target}");
                assert!(!ours("neighbor", &target), "{target}");
            }
            for target in [
                place.to_string(),
                format!("../../{place}"),
                format!("../../../../{place}"),
                format!("../../../src/{place}"),
                format!("../../../{place}/more"),
                format!("../../../site-packages/other/{place}"),
                format!("../../../lib/python3.12/my-site-packages/{place}"),
                format!("../../../lib/python3.12/site-packages/my-{place}"),
                format!("../../vendor/site-packages/{place}"),
                format!("../../../vendor/python/site-packages/{place}"),
                format!("../../../lib/other/site-packages/{place}"),
                format!("site-packages/{place}"),
                format!("lib/python3.12/site-packages/{place}"),
                format!("/opt/lib/python3.12/site-packages/{place}"),
                "../../../elsewhere".to_string(),
            ] {
                assert!(!ours(name, &target), "{name} {target}");
            }
        }
        // A real place of ours, under another skill's name.
        assert!(!ours("sol", "../../../solstone/talent/vit"));
    }

    #[test]
    fn lexical_relpath_emits_multi_parent_string() {
        let root = PathBuf::from("/tmp/solstone-root");
        let target = expected_link_target(
            &root.join("solstone/talent/journal"),
            &root.join("scratch/skills-oracle/casework/p/deep/.claude/skills"),
        );
        let path = Path::new(&target);
        assert!(
            path.starts_with(Path::new("..").join("..").join("..")),
            "{target}"
        );
        assert!(
            path.ends_with(Path::new("solstone").join("talent").join("journal")),
            "{target}"
        );
    }

    #[test]
    fn project_install_command_quotes_only_when_needed() {
        assert_eq!(
            project_install_command(Path::new("/home/alice/journal")),
            "solstone skills install --project /home/alice/journal"
        );
        assert_eq!(
            project_install_command(Path::new("/Users/alice/My Journal")),
            "solstone skills install --project '/Users/alice/My Journal'"
        );
        assert_eq!(
            project_install_command(Path::new("/tmp/alice's journal")),
            "solstone skills install --project '/tmp/alice'\"'\"'s journal'"
        );
    }

    #[cfg(unix)]
    fn write_full_payload_root(root: &Path) {
        for name in ROUTER_SKILL_NAMES {
            let dir = root.join("solstone/talent").join(name);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("SKILL.md"), format!("# {name}\n")).unwrap();
        }
        for anchor in PAYLOAD_LAYOUT_ANCHORS {
            let path = root.join(anchor);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "{}\n").unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn classifies_live_dangling_versioned_python_checkout_and_foreign_links() {
        use std::os::unix::fs::symlink;

        let base =
            std::env::temp_dir().join(format!("skill-state-classifier-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let prefix = base.join("prefix");
        let v1_root = prefix.join("versions/2.0.123-aaaaaaaaaaaa/share");
        let v2_root = prefix.join("versions/2.0.124-bbbbbbbbbbbb/share");
        write_full_payload_root(&v1_root);
        write_full_payload_root(&v2_root);
        symlink(
            prefix.join("versions/2.0.124-bbbbbbbbbbbb"),
            prefix.join("current"),
        )
        .unwrap();

        let journal = base.join("journal");
        let links = journal.join(".claude/skills");
        fs::create_dir_all(&links).unwrap();

        // Missing
        assert_eq!(
            classify_project_router_entry(&v2_root, &links, "solstone")
                .unwrap()
                .entry,
            ProjectRouterEntry::Missing
        );

        // Exact current match, including through a different-depth symlinked journal path
        // (mirroring macOS /var -> /private/var depth skew) and symlinked current root.
        let expected_v2 = expected_link_target(&v2_root.join("solstone/talent/solstone"), &links);
        symlink(&expected_v2, links.join("solstone")).unwrap();
        assert_eq!(
            classify_project_router_entry(&v2_root, &links, "solstone")
                .unwrap()
                .entry,
            ProjectRouterEntry::CurrentLink
        );
        let linked_journal = base.join("nested/deeper/linked-journal");
        fs::create_dir_all(linked_journal.parent().unwrap()).unwrap();
        symlink(&journal, &linked_journal).unwrap();
        assert_eq!(
            classify_project_router_entry(
                &v2_root,
                &linked_journal.join(".claude/skills"),
                "solstone"
            )
            .unwrap()
            .entry,
            ProjectRouterEntry::CurrentLink
        );
        assert_eq!(
            classify_project_router_entry(
                &prefix.join("current/share"),
                &linked_journal.join(".claude/skills"),
                "solstone"
            )
            .unwrap()
            .entry,
            ProjectRouterEntry::CurrentLink
        );

        // P1: live earlier 2.x payload root -> OwnedOutdatedLink
        let v1_target = expected_link_target(&v1_root.join("solstone/talent/journal"), &links);
        symlink(&v1_target, links.join("journal")).unwrap();
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::OwnedOutdatedLink { .. }
        ));

        // P1 through `current/share` symlink while live -> OwnedOutdatedLink
        fs::remove_file(links.join("journal")).unwrap();
        let current_target = expected_link_target(
            &prefix.join("current/share/solstone/talent/journal"),
            &links,
        );
        symlink(&current_target, links.join("journal")).unwrap();
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::OwnedOutdatedLink { .. }
        ));

        // P1 rejects inner symlinks inside an otherwise anchored tree
        let inner_symlink_root = base.join("inner-symlink/share");
        write_full_payload_root(&inner_symlink_root);
        let outside = base.join("outside-bundle.json");
        fs::write(&outside, "{}\n").unwrap();
        fs::remove_file(inner_symlink_root.join(PAYLOAD_LAYOUT_ANCHORS[0])).unwrap();
        symlink(&outside, inner_symlink_root.join(PAYLOAD_LAYOUT_ANCHORS[0])).unwrap();
        fs::remove_file(links.join("journal")).unwrap();
        symlink(
            expected_link_target(&inner_symlink_root.join("solstone/talent/journal"), &links),
            links.join("journal"),
        )
        .unwrap();
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::ForeignLink { .. }
        ));

        // P2: same versioned prefix AFTER pruning old version (genuinely dangling)
        fs::remove_dir_all(prefix.join("versions/2.0.123-aaaaaaaaaaaa")).unwrap();
        fs::remove_file(links.join("journal")).unwrap();
        symlink(&v1_target, links.join("journal")).unwrap();
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::OwnedOutdatedLink { .. }
        ));

        // Live unrelated tree at a pruned versioned path WITHOUT anchors MUST NOT qualify via P2
        let fake_v1_skill = v1_root.join("solstone/talent/journal");
        fs::create_dir_all(&fake_v1_skill).unwrap();
        fs::write(fake_v1_skill.join("SKILL.md"), "my custom skill\n").unwrap();
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::ForeignLink { .. }
        ));
        fs::remove_dir_all(prefix.join("versions/2.0.123-aaaaaaaaaaaa")).unwrap();

        // P2 rejects non-VERSION-DIGEST12 folder names and different-prefix versions
        for rejected in [
            expected_link_target(
                &prefix.join("versions/old/share/solstone/talent/journal"),
                &links,
            ),
            expected_link_target(
                &prefix.join("versions/2.0.123-short/share/solstone/talent/journal"),
                &links,
            ),
            expected_link_target(
                &prefix.join("versions/2.0.123-AAAAAAAAAAAA/share/solstone/talent/journal"),
                &links,
            ),
            expected_link_target(
                &base.join(
                    "other-prefix/versions/2.0.123-aaaaaaaaaaaa/share/solstone/talent/journal",
                ),
                &links,
            ),
            // Dangling generic app bundle / FHS / .local/solstone-journal suffix -> Foreign
            "../../../../Applications/Journal.app/Contents/Resources/solstone/talent/journal"
                .to_owned(),
            "../../../../usr/share/solstone/solstone/talent/journal".to_owned(),
            "../../../.local/solstone-journal/share/solstone/talent/journal".to_owned(),
        ] {
            fs::remove_file(links.join("journal")).unwrap();
            symlink(&rejected, links.join("journal")).unwrap();
            assert!(
                matches!(
                    classify_project_router_entry(&v2_root, &links, "journal")
                        .unwrap()
                        .entry,
                    ProjectRouterEntry::ForeignLink { .. }
                ),
                "expected foreign for {rejected}"
            );
        }

        // P2 dangling `current/share` under same prefix -> OwnedOutdatedLink
        fs::remove_file(prefix.join("current")).unwrap();
        symlink(
            prefix.join("versions/2.0.999-cccccccccccc"),
            prefix.join("current"),
        )
        .unwrap();
        fs::remove_file(links.join("journal")).unwrap();
        symlink(&current_target, links.join("journal")).unwrap();
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::OwnedOutdatedLink { .. }
        ));

        // P6 dangling and live Python site-packages / dist-packages
        for py_target in [
            "../../../.local/share/uv/tools/solstone/lib/python3.12/site-packages/solstone/talent/journal",
            "../../.venv/lib64/python3.12/site-packages/solstone/talent/journal",
            "../../../../../usr/lib/python3/dist-packages/solstone/talent/journal",
        ] {
            fs::remove_file(links.join("journal")).unwrap();
            symlink(py_target, links.join("journal")).unwrap();
            assert!(
                matches!(
                    classify_project_router_entry(&v2_root, &links, "journal")
                        .unwrap()
                        .entry,
                    ProjectRouterEntry::OwnedOutdatedLink { .. }
                ),
                "expected owned outdated for dangling {py_target}"
            );
        }
        let live_py_root = journal.join(".venv/lib/python3.12/site-packages");
        let live_py_skill = live_py_root.join("solstone/talent/journal");
        fs::create_dir_all(&live_py_skill).unwrap();
        fs::write(live_py_skill.join("SKILL.md"), "# journal\n").unwrap();
        fs::remove_file(links.join("journal")).unwrap();
        symlink(
            "../../.venv/lib/python3.12/site-packages/solstone/talent/journal",
            links.join("journal"),
        )
        .unwrap();
        // Live without solstone/__init__.py -> Foreign
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::ForeignLink { .. }
        ));
        // Add solstone/__init__.py -> OwnedOutdatedLink
        fs::write(live_py_root.join("solstone/__init__.py"), "").unwrap();
        assert!(matches!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::OwnedOutdatedLink { .. }
        ));

        // P7 historical checkout (dangling and live) including exact 2-parent checkout migration
        let checkout = base.join("checkout");
        let checkout_payload = checkout.join("core/payload");
        write_full_payload_root(&checkout_payload);
        let checkout_links = checkout.join(".claude/skills");
        fs::create_dir_all(&checkout_links).unwrap();
        symlink(
            "../../solstone/talent/journal",
            checkout_links.join("journal"),
        )
        .unwrap();
        assert!(matches!(
            classify_project_router_entry(&checkout_payload, &checkout_links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::OwnedOutdatedLink { .. }
        ));
        // Live checkout tree without solstone pyproject markers -> Foreign; with `[project] name = "solstone"` + `__init__.py` -> OwnedOutdatedLink
        let old_checkout_skill = checkout.join("solstone/talent/journal");
        fs::create_dir_all(&old_checkout_skill).unwrap();
        fs::write(old_checkout_skill.join("SKILL.md"), "# journal\n").unwrap();
        assert!(matches!(
            classify_project_router_entry(&checkout_payload, &checkout_links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::ForeignLink { .. }
        ));
        fs::write(checkout.join("solstone/__init__.py"), "").unwrap();
        let valid = "[project]\nname = 'solstone'\n";
        for document in [
            "[project]\nname = 'unrelated'\ndescription = \"\"\"\nname = 'solstone'\n\"\"\""
                .to_owned(),
            format!("{valid}broken = ["),
            format!("{valid}#{}", "x".repeat(16 * 1024)),
        ] {
            fs::write(checkout.join("pyproject.toml"), document).unwrap();
            assert!(matches!(
                classify_project_router_entry(&checkout_payload, &checkout_links, "journal")
                    .unwrap()
                    .entry,
                ProjectRouterEntry::ForeignLink { .. }
            ));
        }
        fs::write(
            checkout.join("pyproject.toml"),
            "[project]\nname = \"solstone\"\n",
        )
        .unwrap();
        assert!(matches!(
            classify_project_router_entry(&checkout_payload, &checkout_links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::OwnedOutdatedLink { .. }
        ));

        // Exact 3-parent historical dangling checkout shapes
        for hist in [
            "../../../solstone/talent/journal",
            "../../../core/payload/solstone/talent/journal",
        ] {
            fs::remove_file(links.join("journal")).unwrap();
            symlink(hist, links.join("journal")).unwrap();
            assert!(
                matches!(
                    classify_project_router_entry(&v2_root, &links, "journal")
                        .unwrap()
                        .entry,
                    ProjectRouterEntry::OwnedOutdatedLink { .. }
                ),
                "expected owned outdated for {hist}"
            );
        }

        // Strict grammar & negative cases -> ForeignLink
        for bad in [
            "bogus-target",
            "/abs/solstone/talent/journal",
            "../../../solstone/talent/journal/",
            "../.././solstone/talent/journal",
            "../../../foo/../solstone/talent/journal",
            "../../../solstone/talent/solstone",
            "../../../solstone/talent/journal/extra",
            "../../lib/other/site-packages/solstone/talent/journal",
            "../../vendor/python3.12/site-packages/solstone/talent/journal",
        ] {
            fs::remove_file(links.join("journal")).unwrap();
            symlink(bad, links.join("journal")).unwrap();
            assert!(
                matches!(
                    classify_project_router_entry(&v2_root, &links, "journal")
                        .unwrap()
                        .entry,
                    ProjectRouterEntry::ForeignLink { .. }
                ),
                "expected foreign for {bad}"
            );
        }

        // NonSymlink and non-directory parent error preservation
        fs::remove_file(links.join("journal")).unwrap();
        fs::write(links.join("journal"), "plain file").unwrap();
        assert_eq!(
            classify_project_router_entry(&v2_root, &links, "journal")
                .unwrap()
                .entry,
            ProjectRouterEntry::NonSymlink
        );
        let file_parent = base.join("not-a-dir");
        fs::write(&file_parent, "file").unwrap();
        assert!(classify_project_router_entry(&v2_root, &file_parent, "journal").is_err());
        let rows = inspect_router_skill_links(&v2_root, &file_parent).unwrap();
        assert!(
            rows.iter()
                .all(|row| row.state == RouterSkillLinkState::Missing),
            "non-directory parent must not fabricate Foreign/conflict"
        );

        fs::remove_dir_all(base).unwrap();
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod user_copy_tests {
    use super::user_skill_copy_matches;
    use std::fs;
    use std::path::Path;

    fn tree(root: &Path) {
        fs::create_dir_all(root.join("nested/empty")).unwrap();
        fs::write(root.join("SKILL.md"), "published skill\n").unwrap();
        fs::write(root.join("nested/guide.txt"), "published guide\n").unwrap();
    }

    #[test]
    fn user_copy_exact_tree_and_owner_additions() {
        for change in ["none", "bytes", "file", "empty", "kind"] {
            let root = tempfile::tempdir().unwrap();
            let source = root.path().join("source");
            let target = root.path().join("target");
            tree(&source);
            tree(&target);
            match change {
                "bytes" => fs::write(target.join("SKILL.md"), "owner skill\n").unwrap(),
                "file" => fs::write(target.join("owner.txt"), "owner bytes").unwrap(),
                "empty" => fs::create_dir(target.join("owner-empty")).unwrap(),
                "kind" => {
                    fs::remove_file(target.join("nested/guide.txt")).unwrap();
                    fs::create_dir(target.join("nested/guide.txt")).unwrap();
                }
                _ => {}
            }
            assert_eq!(
                user_skill_copy_matches(&source, &target).unwrap(),
                change == "none"
            );
        }
    }

    #[test]
    fn user_copy_invalid_reference_never_proves_ownership() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let target = root.path().join("target");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&target).unwrap();
        assert!(user_skill_copy_matches(&source, &target).is_err());
        fs::create_dir(source.join("SKILL.md")).unwrap();
        assert!(user_skill_copy_matches(&source, &target).is_err());
        assert!(user_skill_copy_matches(&root.path().join("missing"), &target).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn user_copy_links_never_prove_ownership() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let target = root.path().join("target");
        tree(&source);
        tree(&target);
        let external = root.path().join("external");
        fs::write(&external, "published guide\n").unwrap();
        fs::remove_file(target.join("nested/guide.txt")).unwrap();
        symlink(&external, target.join("nested/guide.txt")).unwrap();
        assert!(super::validate_user_skill_copy_entries(&target).is_err());
        assert!(!user_skill_copy_matches(&source, &target).unwrap());
        fs::remove_file(target.join("nested/guide.txt")).unwrap();
        fs::remove_file(source.join("nested/guide.txt")).unwrap();
        symlink(&external, source.join("nested/guide.txt")).unwrap();
        symlink(&external, target.join("nested/guide.txt")).unwrap();
        assert!(!user_skill_copy_matches(&source, &target).unwrap());
        fs::remove_file(source.join("SKILL.md")).unwrap();
        symlink(&external, source.join("SKILL.md")).unwrap();
        assert!(user_skill_copy_matches(&source, &target).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn entry_validation_rejects_special_files_without_reading_them() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let target = root.path().join("target");
        tree(&source);
        tree(&target);
        assert!(super::validate_user_skill_copy_entries(&target).is_ok());
        let result = std::process::Command::new("mkfifo")
            .arg(target.join("pipe"))
            .status()
            .unwrap();
        assert!(result.success());
        assert!(super::validate_user_skill_copy_entries(&target).is_err());
        assert!(!user_skill_copy_matches(&source, &target).unwrap());
    }
}
