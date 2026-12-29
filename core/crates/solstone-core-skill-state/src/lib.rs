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
    Missing,
    Foreign,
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
        sources
            .into_iter()
            .map(|source| {
                let name = source
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default()
                    .to_owned();
                let link = link_parent.join(&name);
                let expected_target = expected_link_target(&source, link_parent);
                let state = if fs::symlink_metadata(&link)
                    .is_ok_and(|metadata| metadata.file_type().is_symlink())
                    && fs::read_link(&link)
                        .is_ok_and(|target| target == Path::new(&expected_target))
                {
                    RouterSkillLinkState::Installed
                } else if link.exists() || fs::symlink_metadata(&link).is_ok() {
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
            })
            .collect()
    })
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
