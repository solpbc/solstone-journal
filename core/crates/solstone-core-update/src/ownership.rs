// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use solstone_core_journal::resolve_checkout_root_from_executable_dir;

pub(crate) mod desktop;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackageDbState {
    Installed { version: String, arch: String },
    Unconfigured { version: String, arch: String },
    Absent,
}

pub trait PackageProbe: Send + Sync {
    fn owns_journal(&self, executable: &Path) -> bool;
    fn journal_version(&self, _executable: &Path) -> Option<String> {
        None
    }
    fn payload_matches(&self, _executable: &Path, _version: &str) -> bool {
        false
    }
    fn package_route(&self, _executable: &Path) -> Option<String> {
        None
    }
    fn installed_package_version(&self, _package_name: &str) -> Option<String> {
        None
    }
    fn package_db_state(&self, _route: &str, _package_name: &str) -> Option<PackageDbState> {
        None
    }
    fn has_repo_source(&self, etc_dir: &Path) -> bool {
        has_repo_config_file(etc_dir) || self.installed_package_version("solstone").is_some()
    }
}

pub fn normalize_executable_path(executable: &Path) -> PathBuf {
    if !executable.exists()
        && let Some(raw) = executable.to_str()
        && let Some(stripped) = raw.strip_suffix(" (deleted)")
    {
        let candidate = PathBuf::from(stripped);
        if candidate.exists() {
            return candidate;
        }
    }
    executable.to_path_buf()
}

pub fn normalize_package_semver(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let without_epoch = trimmed.split_once(':').map_or(trimmed, |(_, rest)| rest);
    let core = without_epoch
        .split_once('-')
        .map_or(without_epoch, |(ver, _)| ver);
    crate::compare_semver_3part(core, core).map(|_| core.to_owned())
}

fn is_regular_non_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|meta| !meta.file_type().is_symlink() && meta.file_type().is_file())
}

fn repo_config_paths(etc_dir: &Path) -> [PathBuf; 4] {
    [
        etc_dir.join("apt/sources.list.d/solstone.sources"),
        etc_dir.join("apt/sources.list.d/solstone.list"),
        etc_dir.join("yum.repos.d/solstone.repo"),
        etc_dir.join("zypp/repos.d/solstone.repo"),
    ]
}

fn has_repo_config_file(etc_dir: &Path) -> bool {
    repo_config_paths(etc_dir)
        .iter()
        .any(|path| is_regular_non_symlink(path))
}

fn repo_lane(etc_dir: &Path) -> String {
    for path in repo_config_paths(etc_dir) {
        if is_regular_non_symlink(&path)
            && let Ok(contents) = fs::read_to_string(&path)
        {
            if contents.contains("/apt/staging") || contents.contains("/rpm/staging") {
                return "staging".to_owned();
            }
            if contents.contains("/apt/dev") || contents.contains("/rpm/dev") {
                return "dev".to_owned();
            }
            return "release".to_owned();
        }
    }
    "release".to_owned()
}

pub struct RealPackageProbe;

impl PackageProbe for RealPackageProbe {
    fn journal_version(&self, executable: &Path) -> Option<String> {
        use solstone_core_installed_payload::{code, posix};
        let executable = normalize_executable_path(executable);
        let executable = fs::canonicalize(executable).ok()?;
        let root = posix::bin_parent_root(&executable)?;
        let relative = executable.strip_prefix(&root).ok()?.to_str()?;
        let target = solstone_core_installed_payload::compiled_target();
        let compiled = env!("CARGO_PKG_VERSION");
        match posix::InstalledPackage::admit(&root, compiled, target) {
            Ok(package) => package.member(relative).ok().map(|_| compiled.to_owned()),
            Err(refusal) if refusal.code == code::RESTART_TO_FINISH_UPDATE => {
                let (_, on_disk) = refusal.versions.as_deref()?;
                crate::compare_semver_3part(on_disk, on_disk)?;
                let package = posix::InstalledPackage::admit(&root, on_disk, target).ok()?;
                package.member(relative).ok().map(|_| on_disk.clone())
            }
            Err(_) => None,
        }
    }
    fn payload_matches(&self, executable: &Path, version: &str) -> bool {
        use solstone_core_installed_payload::posix;
        if version != env!("CARGO_PKG_VERSION") {
            return false;
        }
        let executable = normalize_executable_path(executable);
        let Ok(executable) = fs::canonicalize(executable) else {
            return false;
        };
        let Some(root) = posix::bin_parent_root(&executable) else {
            return false;
        };
        // POSIX promotion embeds this manifest in release archives.
        // Ownership checks its identity and executable digest; the installer
        // remains responsible for authenticating release inputs.
        let Ok(package) = posix::InstalledPackage::admit(
            &root,
            version,
            solstone_core_installed_payload::compiled_target(),
        ) else {
            return false;
        };
        let Ok(relative) = executable.strip_prefix(&root) else {
            return false;
        };
        relative
            .to_str()
            .is_some_and(|path| package.member(path).is_ok())
    }

    fn owns_journal(&self, executable: &Path) -> bool {
        self.package_route(executable).is_some()
    }

    fn package_route(&self, executable: &Path) -> Option<String> {
        let executable = normalize_executable_path(executable);
        if let Ok(output) = std::process::Command::new("/usr/bin/dpkg-query")
            .arg("-S")
            .arg(&executable)
            .output()
            && output.status.success()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            if text.lines().any(|line| {
                line.split_once(": ").is_some_and(|(package, path)| {
                    (package == "solstone-journal"
                        || package
                            .split_once(':')
                            .is_some_and(|(name, _)| name == "solstone-journal"))
                        && Path::new(path) == executable
                })
            }) {
                return Some("deb".to_owned());
            }
        }
        if let Ok(output) = std::process::Command::new("/usr/bin/rpm")
            .args(["-qf", "--queryformat", "%{NAME}\n"])
            .arg(&executable)
            .output()
            && output.status.success()
            && String::from_utf8_lossy(&output.stdout).trim() == "solstone-journal"
        {
            return Some("rpm".to_owned());
        }
        None
    }

    fn installed_package_version(&self, package_name: &str) -> Option<String> {
        if let Ok(output) = std::process::Command::new("/usr/bin/dpkg-query")
            .args(["-W", "-f=${Status}\t${Version}\n", package_name])
            .output()
            && output.status.success()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if let Some((status, ver)) = line.split_once('\t')
                    && status.trim() == "install ok installed"
                    && let Some(clean) = normalize_package_semver(ver)
                {
                    return Some(clean);
                }
            }
        }
        if let Ok(output) = std::process::Command::new("/usr/bin/rpm")
            .args(["-q", "--queryformat", "%{VERSION}\n", package_name])
            .output()
            && output.status.success()
        {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(first) = text.lines().next()
                && let Some(clean) = normalize_package_semver(first)
            {
                return Some(clean);
            }
        }
        None
    }

    fn package_db_state(&self, route: &str, package_name: &str) -> Option<PackageDbState> {
        match route {
            "deb" => {
                let output = std::process::Command::new("/usr/bin/dpkg-query")
                    .args([
                        "-W",
                        "-f=${Status}\t${Version}\t${Architecture}\n",
                        package_name,
                    ])
                    .output()
                    .ok()?;
                if output.status.code() == Some(1) {
                    return Some(PackageDbState::Absent);
                }
                if !output.status.success() {
                    return None;
                }
                let text = String::from_utf8_lossy(&output.stdout);
                let mut lines = text.lines().filter(|line| !line.is_empty());
                let line = lines.next()?;
                if lines.next().is_some() {
                    return None;
                }
                let mut parts = line.split('\t');
                let status = parts.next()?.trim();
                let version = parts.next()?.trim();
                let arch = parts.next()?.trim();
                if parts.next().is_some() || version.is_empty() || arch.is_empty() {
                    return None;
                }
                match status {
                    "install ok installed" => Some(PackageDbState::Installed {
                        version: version.to_owned(),
                        arch: arch.to_owned(),
                    }),
                    "install ok unpacked"
                    | "install ok half-configured"
                    | "install ok triggers-awaited"
                    | "install ok triggers-pending" => Some(PackageDbState::Unconfigured {
                        version: version.to_owned(),
                        arch: arch.to_owned(),
                    }),
                    "deinstall ok config-files" => Some(PackageDbState::Absent),
                    _ => None,
                }
            }
            "rpm" => {
                let output = std::process::Command::new("/usr/bin/rpm")
                    .args([
                        "-q",
                        "--queryformat",
                        "%{VERSION}-%{RELEASE}\t%{ARCH}\n",
                        package_name,
                    ])
                    .output()
                    .ok()?;
                if output.status.code() == Some(1) {
                    return Some(PackageDbState::Absent);
                }
                if !output.status.success() {
                    return None;
                }
                let text = String::from_utf8_lossy(&output.stdout);
                let mut lines = text.lines().filter(|line| !line.is_empty());
                let line = lines.next()?;
                if lines.next().is_some() {
                    return None;
                }
                let (version, arch) = line.split_once('\t')?;
                let version = version.trim();
                let arch = arch.trim();
                if version.is_empty() || arch.is_empty() || arch.contains('\t') {
                    return None;
                }
                Some(PackageDbState::Installed {
                    version: version.to_owned(),
                    arch: arch.to_owned(),
                })
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteKind {
    PlatformTree,
    PlatformPackage,
    PlatformMixed,
    NativeTree,
}

impl RouteKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PlatformTree => "platform-tree",
            Self::PlatformPackage => "platform-package",
            Self::PlatformMixed => "platform-mixed",
            Self::NativeTree => "native-tree",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServicePolicy {
    Start,
    NoStart,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedComponent {
    pub name: String,
    pub route: String,
    pub policy: ServicePolicy,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositiveOwnership {
    pub route_kind: RouteKind,
    /// Where the journal's tree lives, when the journal is a tree install.
    pub prefix: Option<PathBuf>,
    /// The platform installer's own prefix for its tree components. It differs
    /// from `prefix` for a journal the platform took over from the journal's
    /// own installer, which stays where it was installed.
    pub platform_prefix: Option<PathBuf>,
    pub lane: String,
    pub current_journal_version: String,
    pub current_platform_version: Option<String>,
    /// Target coordinate when the package receipt is pending completion.
    pub pending_package_coordinate: Option<String>,
    pub components: Vec<RecordedComponent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnershipResult {
    SourceCheckout,
    Positive(PositiveOwnership),
    NotOwned,
    Refusal { code: String, message: String },
}

#[derive(Debug, Default)]
struct IniFile {
    sections: BTreeMap<String, BTreeMap<String, String>>,
}

fn parse_ini_file(path: &Path) -> Result<IniFile, String> {
    parse_ini_file_in(solstone_core_cli_copy::ENGLISH, path)
}

fn parse_ini_file_in(locale: &str, path: &Path) -> Result<IniFile, String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut sections = BTreeMap::new();
    let mut current_section: Option<String> = None;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix('[') {
            let section_name = rest
                .strip_suffix(']')
                .ok_or_else(|| {
                    solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.sol.update.receipt.section.unclosed",
                        &[],
                    )
                })?
                .trim();
            if sections.contains_key(section_name) {
                return Err(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.sol.update.receipt.section.duplicate",
                    [("section", &(section_name))],
                ));
            }
            sections.insert(section_name.to_owned(), BTreeMap::new());
            current_section = Some(section_name.to_owned());
        } else if let Some((key, val)) = trimmed.split_once('=') {
            let sec_name = current_section.as_ref().ok_or_else(|| {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.receipt.key.outside",
                    &[],
                )
            })?;
            let sec_map = sections.get_mut(sec_name).expect("section exists");
            let k = key.trim().to_owned();
            let v = val.trim().to_owned();
            if sec_map.contains_key(&k) {
                return Err(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.sol.update.receipt.section.key.duplicate",
                    [("key", &(k)), ("section", &(sec_name))],
                ));
            }
            sec_map.insert(k, v);
        } else {
            return Err(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.sol.update.receipt.line.invalid",
                [("line", &(trimmed))],
            ));
        }
    }

    Ok(IniFile { sections })
}

pub fn positive_tree_release(prefix: &Path) -> Option<(String, PathBuf)> {
    let versions_dir = prefix.join("versions");
    let versions_meta = fs::symlink_metadata(&versions_dir).ok()?;
    if !versions_meta.is_dir() || versions_meta.file_type().is_symlink() {
        return None;
    }

    let current_link = prefix.join("current");
    let current_meta = fs::symlink_metadata(&current_link).ok()?;
    if !current_meta.file_type().is_symlink() {
        return None;
    }

    let link_target = fs::read_link(&current_link).ok()?;
    let target_path = if link_target.is_absolute() {
        link_target
    } else {
        prefix.join(link_target)
    };

    let target_path = fs::canonicalize(target_path).ok()?;
    if target_path.parent()? != fs::canonicalize(&versions_dir).ok()? {
        return None;
    }
    let dest_meta = fs::symlink_metadata(&target_path).ok()?;
    if !dest_meta.is_dir() || dest_meta.file_type().is_symlink() {
        return None;
    }

    let entry_name = target_path.file_name()?.to_str()?;
    if entry_name.is_empty() || entry_name == "." || entry_name == ".." {
        return None;
    }

    let release_file = target_path.join(".release");
    let release_meta = fs::symlink_metadata(&release_file).ok()?;
    if !release_meta.file_type().is_file() || release_meta.file_type().is_symlink() {
        return None;
    }

    let sha_file = target_path.join(".archive-sha256");
    let sha_meta = fs::symlink_metadata(&sha_file).ok()?;
    if !sha_meta.file_type().is_file() || sha_meta.file_type().is_symlink() {
        return None;
    }

    let recorded_digest = fs::read_to_string(&sha_file).ok()?.trim().to_owned();
    if recorded_digest.len() != 64 || !recorded_digest.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }

    let digest12 = &recorded_digest[..12];
    let suffix = format!("-{digest12}");
    let version_part = entry_name.strip_suffix(&suffix)?;

    let release_content = fs::read_to_string(&release_file).ok()?;
    let mut release_version = None;
    for line in release_content.lines() {
        if let Some((k, v)) = line.split_once('=')
            && k.trim() == "version"
        {
            release_version = Some(v.trim().to_owned());
        }
    }

    let version = release_version?;
    if version != version_part {
        return None;
    }

    Some((version, target_path))
}

/// The journal an update installed beside this running one, when this process
/// runs an older retained version of the same owned tree. The newer version
/// starts the next time the journal does. Only what is shown depends on this.
pub fn pending_restart(executable: &Path, data_dir: &Path, running: &str) -> Option<String> {
    let ini = parse_ini_file(&data_dir.join("install.conf")).ok()?;
    let header = ini.sections.get("solstone")?;
    if header.get("route").map(String::as_str) != Some("tree")
        || header.get("phase").map(String::as_str) != Some("complete")
    {
        return None;
    }
    let journal = ini
        .sections
        .get("component:journal")
        .or_else(|| ini.sections.get("component:cli"))?;
    if journal.get("route").map(String::as_str) != Some("tree")
        || journal.get("status").map(String::as_str) != Some("installed")
    {
        return None;
    }
    let prefix = PathBuf::from(journal.get("prefix").or_else(|| header.get("prefix"))?);
    if !prefix.is_absolute() {
        return None;
    }
    let (installed, current) = positive_tree_release(&prefix)?;
    let versions = fs::canonicalize(prefix.join("versions")).ok()?;
    let executable = fs::canonicalize(normalize_executable_path(executable)).ok()?;
    let bin = executable.parent()?;
    let version_dir = bin.parent()?;
    if bin.file_name()? != "bin" || version_dir.parent()? != versions || version_dir == current {
        return None;
    }
    (crate::compare_semver_3part(&installed, running) == Some(std::cmp::Ordering::Greater))
        .then_some(installed)
}

fn executable_matches_prefix(executable: &Path, prefix: &Path) -> bool {
    let Some((_, dest)) = positive_tree_release(prefix) else {
        return false;
    };
    let Ok(executable) = fs::canonicalize(executable) else {
        return false;
    };
    executable.parent() == Some(dest.join("bin").as_path())
}

pub(crate) fn parse_install_receipt(path: &Path) -> Result<BTreeMap<String, String>, String> {
    parse_install_receipt_in(solstone_core_cli_copy::ENGLISH, path)
}

pub(crate) fn parse_install_receipt_in(
    locale: &str,
    path: &Path,
) -> Result<BTreeMap<String, String>, String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut map = BTreeMap::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim().to_owned();
            let val = v.trim().to_owned();
            if map.contains_key(&key) {
                return Err(solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.sol.update.receipt.key.duplicate",
                    [("key", &(key))],
                ));
            }
            map.insert(key, val);
        } else {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.line.pair",
                &[],
            ));
        }
    }
    Ok(map)
}

fn normalize_component_section(sec_name: &str) -> Option<&str> {
    let comp = sec_name.strip_prefix("component:")?;
    if ["journal", "cli", "desktop", "tmux"].contains(&comp) {
        Some(comp)
    } else {
        None
    }
}

pub fn classify_ownership(
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    probe: &dyn PackageProbe,
) -> OwnershipResult {
    classify_ownership_in(
        solstone_core_cli_copy::ENGLISH,
        executable,
        data_dir,
        etc_dir,
        probe,
    )
}

pub fn classify_ownership_in(
    locale: &str,
    executable: &Path,
    data_dir: &Path,
    etc_dir: &Path,
    probe: &dyn PackageProbe,
) -> OwnershipResult {
    let normalized = normalize_executable_path(executable);
    let executable = normalized.as_path();

    // 1. Ancestry checkout detection
    let exe_dir = executable.parent().unwrap_or(executable);
    if resolve_checkout_root_from_executable_dir(exe_dir).is_some() {
        return OwnershipResult::SourceCheckout;
    }

    let tree_receipt_path = data_dir.join("install.conf");
    let pkg_receipt_path = etc_dir.join("solstone/install.conf");

    // Symlink checks on receipts
    if let Ok(meta) = fs::symlink_metadata(&tree_receipt_path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return OwnershipResult::Refusal {
            code: "ownership-unknown".to_owned(),
            message: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.user.file",
                &[],
            ),
        };
    }

    if let Ok(meta) = fs::symlink_metadata(&pkg_receipt_path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return OwnershipResult::Refusal {
            code: "ownership-unknown".to_owned(),
            message: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.package.file",
                &[],
            ),
        };
    }

    let tree_ini = if tree_receipt_path.is_file() {
        match parse_ini_file_in(locale, &tree_receipt_path) {
            Ok(ini) => Some(ini),
            Err(e) => {
                return OwnershipResult::Refusal {
                    code: "ownership-unknown".to_owned(),
                    message: solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.sol.update.receipt.user.malformed",
                        [("detail", &(e))],
                    ),
                };
            }
        }
    } else {
        None
    };

    let pkg_ini = if pkg_receipt_path.is_file() {
        match parse_ini_file_in(locale, &pkg_receipt_path) {
            Ok(ini) => Some(ini),
            Err(e) => {
                return OwnershipResult::Refusal {
                    code: "ownership-unknown".to_owned(),
                    message: solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.sol.update.receipt.package.malformed",
                        [("detail", &(e))],
                    ),
                };
            }
        }
    } else {
        None
    };

    // Validate allowlisted section names
    let check_sections = |ini: &IniFile| -> Option<OwnershipResult> {
        for sec in ini.sections.keys() {
            if sec == "solstone" {
                continue;
            }
            if normalize_component_section(sec).is_none() {
                return Some(OwnershipResult::Refusal {
                    code: "ownership-unknown".to_owned(),
                    message: solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.sol.update.receipt.section.unknown",
                        [("section", &(sec))],
                    ),
                });
            }
        }
        None
    };

    if let Some(ref ini) = tree_ini
        && let Some(r) = check_sections(ini)
    {
        return r;
    }
    if let Some(ref ini) = pkg_ini
        && let Some(r) = check_sections(ini)
    {
        return r;
    }

    for ini in [&tree_ini, &pkg_ini].into_iter().flatten() {
        let valid = ini.sections.get("solstone").is_some_and(|header| {
            header.get("schema_version").map(String::as_str) == Some("1")
                && header.get("origin").map(String::as_str)
                    == Some(crate::fetch::update_origin().0.as_str())
                && header
                    .get("lane")
                    .is_some_and(|lane| ["release", "staging", "dev"].contains(&lane.as_str()))
                && header
                    .get("platform_version")
                    .is_some_and(|v| crate::compare_platform_versions(v, v).is_some())
        });
        if !valid {
            return OwnershipResult::Refusal {
                code: "ownership-unknown".to_owned(),
                message: solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.receipt.incomplete",
                    &[],
                ),
            };
        }
    }

    let pkg_has_pending_section = pkg_ini.as_ref().is_some_and(|ini| {
        ini.sections.iter().any(|(name, section)| {
            name != "solstone"
                && (section.get("status").map(String::as_str) != Some("installed")
                    || section.get("phase").map(String::as_str) != Some("complete"))
        })
    });
    if let Some(ref ini) = pkg_ini {
        let header = &ini.sections["solstone"];
        let plat_ver = header
            .get("platform_version")
            .map(String::as_str)
            .unwrap_or("");
        let header_phase_valid = match (
            header.get("phase").map(String::as_str),
            header.get("intended_platform_version").map(String::as_str),
        ) {
            (None | Some("complete"), None) => !pkg_has_pending_section,
            (Some("pending"), Some(intended)) => matches!(
                crate::compare_platform_versions(intended, plat_ver),
                Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
            ),
            _ => false,
        };
        if !header_phase_valid {
            return OwnershipResult::Refusal {
                code: "ownership-unknown".to_owned(),
                message: solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.receipt.incomplete",
                    &[],
                ),
            };
        }
    }

    let tree_header_allows_pending = tree_ini.as_ref().is_some_and(|ini| {
        ini.sections.get("solstone").is_some_and(|hdr| {
            hdr.get("route").map(String::as_str) == Some("tree")
                && matches!(
                    hdr.get("phase").map(String::as_str),
                    Some("complete" | "pending")
                )
        })
    });
    for (is_tree_ini, ini) in [(true, tree_ini.as_ref()), (false, pkg_ini.as_ref())] {
        let Some(ini) = ini else {
            continue;
        };
        for (name, section) in &ini.sections {
            if name == "solstone" {
                continue;
            }
            let status_installed = section.get("status").map(String::as_str) == Some("installed");
            let pending_tree_journal = is_tree_ini
                && tree_header_allows_pending
                && is_pending_platform_tree_journal(name, section);
            let pending_pkg = !is_tree_ini
                && is_valid_pending_package_section(name, section)
                && pending_package_matches_db(name, section, executable, probe);
            let valid = pending_tree_journal
                || pending_pkg
                || (status_installed
                    && match section.get("route").map(String::as_str) {
                        Some("deb" | "rpm") => {
                            section.get("phase").map(String::as_str) == Some("complete")
                                && matches!(
                                    section.get("service_policy").map(String::as_str),
                                    Some("start" | "skip-service")
                                )
                        }
                        Some("tree") => true,
                        _ => false,
                    });
            if !valid {
                return OwnershipResult::Refusal {
                    code: "ownership-unknown".to_owned(),
                    message: solstone_core_cli_copy::render_for(
                        locale,
                        "journal.cli.sol.update.receipt.incomplete",
                        &[],
                    ),
                };
            }
        }
    }

    // Check for ambiguous journal & cli in same receipt or across receipts
    let has_tree_journal = tree_ini
        .as_ref()
        .is_some_and(|i| i.sections.contains_key("component:journal"));
    let has_tree_cli = tree_ini
        .as_ref()
        .is_some_and(|i| i.sections.contains_key("component:cli"));

    let has_pkg_journal = pkg_ini
        .as_ref()
        .is_some_and(|i| i.sections.contains_key("component:journal"));
    let has_pkg_cli = pkg_ini
        .as_ref()
        .is_some_and(|i| i.sections.contains_key("component:cli"));

    let any_journal = has_tree_journal || has_pkg_journal;
    let any_cli = has_tree_cli || has_pkg_cli;

    if any_journal && any_cli {
        return OwnershipResult::Refusal {
            code: "source-ambiguous".to_owned(),
            message: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.duplicate.roles",
                &[],
            ),
        };
    }

    // Double claim of the same component across receipts
    if let (Some(t), Some(p)) = (&tree_ini, &pkg_ini) {
        for comp in ["journal", "cli", "desktop", "tmux"] {
            let t_has = t.sections.contains_key(&format!("component:{comp}"))
                || t.sections.contains_key(comp);
            let p_has = p.sections.contains_key(&format!("component:{comp}"))
                || p.sections.contains_key(comp);
            if t_has && p_has {
                return OwnershipResult::Refusal {
                    code: "ownership-unknown".to_owned(),
                    message: solstone_core_cli_copy::display_for(
                        locale,
                        "journal.cli.sol.update.receipt.claimed.twice",
                        [("component", &(comp))],
                    ),
                };
            }
        }
    }

    if let (Some(tree), Some(package)) = (&tree_ini, &pkg_ini) {
        let tree = &tree.sections["solstone"];
        let package = &package.sections["solstone"];
        if ["lane", "platform_version"]
            .iter()
            .any(|key| tree.get(*key) != package.get(*key))
        {
            return OwnershipResult::Refusal {
                code: "ownership-unknown".to_owned(),
                message: solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.receipt.incomplete",
                    &[],
                ),
            };
        }
    }

    // Check positive platform package
    let pkg_ownership = classify_platform_package(executable, pkg_ini.as_ref(), probe);

    // Check positive platform tree
    let tree_ownership = classify_platform_tree(executable, tree_ini.as_ref(), probe);

    // If both tree and package components exist -> platform-mixed
    if let (Some(t_res), Some(p_res)) = (tree_ownership.as_ref(), pkg_ownership.as_ref()) {
        let mut mixed_components = t_res.components.clone();
        mixed_components.extend(p_res.components.clone());

        let journal_ver = if !t_res.current_journal_version.is_empty() {
            t_res.current_journal_version.clone()
        } else {
            p_res.current_journal_version.clone()
        };

        let plat_ver = t_res
            .current_platform_version
            .clone()
            .or_else(|| p_res.current_platform_version.clone());

        return OwnershipResult::Positive(PositiveOwnership {
            route_kind: RouteKind::PlatformMixed,
            prefix: t_res.prefix.clone(),
            platform_prefix: t_res.platform_prefix.clone(),
            lane: t_res.lane.clone(),
            current_journal_version: journal_ver,
            current_platform_version: plat_ver,
            pending_package_coordinate: p_res
                .pending_package_coordinate
                .clone()
                .or_else(|| pkg_ini.as_ref().and_then(package_pending_coordinate)),
            components: mixed_components,
        });
    }

    if let Some(t_res) = tree_ownership {
        // Check if there are other components in pkg_ini
        if let Some(ref p) = pkg_ini {
            let mut other_pkg_comps = Vec::new();
            for comp in ["desktop", "tmux"] {
                let sec_name = format!("component:{comp}");
                if let Some(sec) = p.sections.get(&sec_name)
                    && (sec.get("status").map(String::as_str) == Some("installed")
                        || is_valid_pending_package_section(&sec_name, sec))
                {
                    let policy = if sec.get("service_policy").map(|s| s.as_str()) == Some("start") {
                        ServicePolicy::Start
                    } else {
                        ServicePolicy::NoStart
                    };
                    let route = sec
                        .get("route")
                        .cloned()
                        .unwrap_or_else(|| "deb".to_owned());
                    let version = normalized_package_component_version(comp, &route, sec, probe);
                    other_pkg_comps.push(RecordedComponent {
                        name: comp.to_owned(),
                        route,
                        policy,
                        version,
                    });
                }
            }
            if !other_pkg_comps.is_empty() {
                let mut comps = t_res.components;
                comps.extend(other_pkg_comps);
                return OwnershipResult::Positive(PositiveOwnership {
                    route_kind: RouteKind::PlatformMixed,
                    prefix: t_res.prefix,
                    platform_prefix: t_res.platform_prefix,
                    lane: t_res.lane,
                    current_journal_version: t_res.current_journal_version,
                    current_platform_version: t_res.current_platform_version,
                    pending_package_coordinate: package_pending_coordinate(p),
                    components: comps,
                });
            }
        }

        return OwnershipResult::Positive(t_res);
    }

    if let Some(p_res) = pkg_ownership {
        // Check if there are other components in tree_ini
        if let Some(ref t) = tree_ini {
            let mut other_tree_comps = Vec::new();
            let prefix = t
                .sections
                .get("solstone")
                .and_then(|s| s.get("prefix"))
                .map(PathBuf::from);
            for comp in ["desktop", "tmux"] {
                if let Some(sec) = t.sections.get(&format!("component:{comp}"))
                    && sec.get("status").map(|s| s.as_str()) == Some("installed")
                {
                    let policy = if sec.get("no_start").map(|s| s.as_str()) == Some("1") {
                        ServicePolicy::NoStart
                    } else {
                        ServicePolicy::Start
                    };
                    other_tree_comps.push(RecordedComponent {
                        name: comp.to_owned(),
                        route: "tree".to_owned(),
                        policy,
                        version: sec.get("version").cloned(),
                    });
                }
            }
            if !other_tree_comps.is_empty() {
                let mut comps = p_res.components;
                comps.extend(other_tree_comps);
                return OwnershipResult::Positive(PositiveOwnership {
                    route_kind: RouteKind::PlatformMixed,
                    prefix: prefix.clone(),
                    platform_prefix: prefix,
                    lane: p_res.lane,
                    current_journal_version: p_res.current_journal_version,
                    current_platform_version: p_res.current_platform_version,
                    pending_package_coordinate: p_res.pending_package_coordinate,
                    components: comps,
                });
            }
        }

        return OwnershipResult::Positive(p_res);
    }

    // Check positive standalone native-tree
    if let Some(native_res) = classify_native_tree(locale, executable, tree_ini.as_ref(), probe) {
        return native_res;
    }

    if tree_ini.is_none()
        && pkg_ini.is_none()
        && probe.has_repo_source(etc_dir)
        && let Some(repo_res) = classify_repo_package(executable, etc_dir, probe)
    {
        return OwnershipResult::Positive(repo_res);
    }

    // A package installed without the solstone installer has no receipt. The
    // installer checks its files against the signed release and records it.
    if probe.owns_journal(executable) {
        return OwnershipResult::Refusal {
            code: "install-not-owned".to_owned(),
            message: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.unrecorded",
                &[],
            ),
        };
    }

    OwnershipResult::NotOwned
}

/// What `solstone update` says for a package the solstone installer has not
/// recorded: the one command that records it.
pub const UNRECORDED_PACKAGE_MESSAGE: &str = "this journal was installed from a package without the solstone installer, so solstone update can't update it yet. run curl -fsSL https://solstone.app/install.sh | sh -s -- --upgrade once. it checks the installed files against the signed release, and solstone update updates it after that.";

fn is_valid_package_executable(executable: &Path) -> bool {
    let canon_exe = fs::canonicalize(executable).ok();
    let valid_path = canon_exe.as_deref() == Some(Path::new("/usr/bin/solstone"))
        || canon_exe.as_deref() == Some(Path::new("/usr/bin/journal"))
        || canon_exe.as_deref() == Some(Path::new("/bin/solstone"))
        || canon_exe.as_deref() == Some(Path::new("/bin/journal"))
        || executable == Path::new("/usr/bin/solstone")
        || executable == Path::new("/usr/bin/journal")
        || executable == Path::new("/bin/solstone")
        || executable == Path::new("/bin/journal");

    valid_path || executable.parent() == Some(Path::new("/usr/bin"))
}

fn classify_repo_package(
    executable: &Path,
    etc_dir: &Path,
    probe: &dyn PackageProbe,
) -> Option<PositiveOwnership> {
    if !is_valid_package_executable(executable) || !probe.owns_journal(executable) {
        return None;
    }
    let journal_ver = probe.journal_version(executable)?;
    let route = probe
        .package_route(executable)
        .unwrap_or_else(|| "deb".to_owned());
    let lane = repo_lane(etc_dir);

    let mut components = vec![RecordedComponent {
        name: "journal".to_owned(),
        route: route.clone(),
        policy: ServicePolicy::Start,
        version: Some(journal_ver.clone()),
    }];

    if let Some(desktop_ver) = probe.installed_package_version("solstone-linux") {
        components.push(RecordedComponent {
            name: "desktop".to_owned(),
            route,
            policy: ServicePolicy::NoStart,
            version: Some(desktop_ver),
        });
    }

    Some(PositiveOwnership {
        route_kind: RouteKind::PlatformPackage,
        prefix: None,
        platform_prefix: None,
        lane,
        current_journal_version: journal_ver,
        current_platform_version: None,
        pending_package_coordinate: None,
        components,
    })
}

fn is_lower_hex64(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn expected_package_for_section(section_name: &str) -> Option<(&'static str, &'static str)> {
    match section_name {
        "component:journal" => Some(("journal", "solstone-journal")),
        "component:cli" => Some(("cli", "solstone-journal")),
        "component:desktop" => Some(("desktop", "solstone-linux")),
        "component:tmux" => Some(("tmux", "solstone-tmux")),
        _ => None,
    }
}

fn package_pending_coordinate(ini: &IniFile) -> Option<String> {
    let header = ini.sections.get("solstone")?;
    let has_pending_section = ini.sections.iter().any(|(name, sec)| {
        name != "solstone"
            && (sec.get("status").map(String::as_str) != Some("installed")
                || sec.get("phase").map(String::as_str) != Some("complete"))
    });
    if header.get("phase").map(String::as_str) == Some("pending") || has_pending_section {
        header
            .get("intended_platform_version")
            .or_else(|| header.get("platform_version"))
            .cloned()
    } else {
        None
    }
}

fn is_valid_pending_package_section(name: &str, section: &BTreeMap<String, String>) -> bool {
    let Some((expected_role, expected_pkg_name)) = expected_package_for_section(name) else {
        return false;
    };
    let phase = section.get("phase").map(String::as_str);
    let status = section.get("status").map(String::as_str);
    if !matches!(
        (phase, status),
        (Some("intended"), Some("intended")) | (Some("payload"), Some("payload"))
    ) {
        return false;
    }
    let Some(route) = section.get("route").map(String::as_str) else {
        return false;
    };
    if !matches!(route, "deb" | "rpm") {
        return false;
    }
    if section.get("role").map(String::as_str) != Some(expected_role) {
        return false;
    }
    if !matches!(
        section.get("service_policy").map(String::as_str),
        Some("start" | "skip-service")
    ) {
        return false;
    }
    if section.get("package_name").map(String::as_str) != Some(expected_pkg_name) {
        return false;
    }
    if !section
        .get("package_version")
        .is_some_and(|v| !v.is_empty())
        || !section.get("package_arch").is_some_and(|v| !v.is_empty())
    {
        return false;
    }
    if !section
        .get("artifact_sha256")
        .is_some_and(|s| is_lower_hex64(s))
        || !section
            .get("payload_build_id")
            .is_some_and(|s| is_lower_hex64(s))
    {
        return false;
    }
    const PRIOR_KEYS: [&str; 8] = [
        "prior_role",
        "prior_route",
        "prior_service_policy",
        "prior_package_name",
        "prior_package_version",
        "prior_package_arch",
        "prior_artifact_sha256",
        "prior_payload_build_id",
    ];
    const ADOPT_PRIOR_KEYS: [&str; 5] = [
        "adopt_prior_role",
        "adopt_prior_route",
        "adopt_prior_package_name",
        "adopt_prior_package_version",
        "adopt_prior_package_arch",
    ];
    let prior_count = PRIOR_KEYS
        .iter()
        .filter(|key| section.contains_key(**key))
        .count();
    let adopt_count = ADOPT_PRIOR_KEYS
        .iter()
        .filter(|key| section.contains_key(**key))
        .count();
    match (prior_count, adopt_count) {
        (0, 0) => true,
        (8, 0) => {
            section.get("prior_role").map(String::as_str) == Some(expected_role)
                && section.get("prior_route").map(String::as_str) == Some(route)
                && matches!(
                    section.get("prior_service_policy").map(String::as_str),
                    Some("start" | "skip-service")
                )
                && section.get("prior_package_name").map(String::as_str) == Some(expected_pkg_name)
                && section
                    .get("prior_package_version")
                    .is_some_and(|v| !v.is_empty())
                && section
                    .get("prior_package_arch")
                    .is_some_and(|v| !v.is_empty())
                && section
                    .get("prior_artifact_sha256")
                    .is_some_and(|s| is_lower_hex64(s))
                && section
                    .get("prior_payload_build_id")
                    .is_some_and(|s| is_lower_hex64(s))
        }
        (0, 5) => {
            section.get("adopt_prior_role").map(String::as_str) == Some(expected_role)
                && section.get("adopt_prior_route").map(String::as_str) == Some(route)
                && section.get("adopt_prior_package_name").map(String::as_str)
                    == Some(expected_pkg_name)
                && section
                    .get("adopt_prior_package_version")
                    .is_some_and(|v| !v.is_empty())
                && section
                    .get("adopt_prior_package_arch")
                    .is_some_and(|v| !v.is_empty())
        }
        _ => false,
    }
}

fn pending_package_matches_db(
    name: &str,
    section: &BTreeMap<String, String>,
    executable: &Path,
    probe: &dyn PackageProbe,
) -> bool {
    let Some((expected_role, expected_pkg_name)) = expected_package_for_section(name) else {
        return false;
    };
    let Some(route) = section.get("route").map(String::as_str) else {
        return false;
    };
    let Some(phase) = section.get("phase").map(String::as_str) else {
        return false;
    };
    let Some(target_ver) = section.get("package_version").map(String::as_str) else {
        return false;
    };
    let Some(target_arch) = section.get("package_arch").map(String::as_str) else {
        return false;
    };
    let Some(db_state) = probe.package_db_state(route, expected_pkg_name) else {
        return false;
    };
    let db_version = match (phase, &db_state) {
        ("payload", PackageDbState::Installed { version, arch })
            if version == target_ver && arch == target_arch =>
        {
            version.as_str()
        }
        ("intended", PackageDbState::Installed { version, arch })
            if version == target_ver && arch == target_arch =>
        {
            version.as_str()
        }
        ("intended", PackageDbState::Unconfigured { version, arch })
            if route == "deb" && version == target_ver && arch == target_arch =>
        {
            version.as_str()
        }
        ("intended", PackageDbState::Installed { version, arch })
            if section.get("prior_package_version").map(String::as_str)
                == Some(version.as_str())
                && section.get("prior_package_arch").map(String::as_str) == Some(arch.as_str()) =>
        {
            version.as_str()
        }
        ("intended", PackageDbState::Installed { version, arch })
            if section
                .get("adopt_prior_package_version")
                .map(String::as_str)
                == Some(version.as_str())
                && section.get("adopt_prior_package_arch").map(String::as_str)
                    == Some(arch.as_str()) =>
        {
            version.as_str()
        }
        _ => return false,
    };
    if expected_role == "journal" || expected_role == "cli" {
        if !is_valid_package_executable(executable) || !probe.owns_journal(executable) {
            return false;
        }
        let Some(live_journal_ver) = probe.journal_version(executable) else {
            return false;
        };
        let Some(norm_db_ver) = normalize_package_semver(db_version) else {
            return false;
        };
        if live_journal_ver != norm_db_ver {
            return false;
        }
    }
    true
}

fn normalized_package_component_version(
    comp: &str,
    route: &str,
    section: &BTreeMap<String, String>,
    probe: &dyn PackageProbe,
) -> Option<String> {
    let pkg_name = match comp {
        "desktop" => "solstone-linux",
        "tmux" => "solstone-tmux",
        _ => section.get("package_name").map(String::as_str)?,
    };
    if let Some(state) = probe.package_db_state(route, pkg_name) {
        match state {
            PackageDbState::Installed { version, .. }
            | PackageDbState::Unconfigured { version, .. } => {
                return Some(normalize_package_semver(&version).unwrap_or(version));
            }
            PackageDbState::Absent => {}
        }
    }
    if let Some(live) = probe.installed_package_version(pkg_name) {
        return Some(normalize_package_semver(&live).unwrap_or(live));
    }
    if section.get("status").map(String::as_str) == Some("installed") {
        return section
            .get("package_version")
            .map(|raw| normalize_package_semver(raw).unwrap_or_else(|| raw.clone()));
    }
    section
        .get("prior_package_version")
        .or_else(|| section.get("adopt_prior_package_version"))
        .or_else(|| section.get("package_version"))
        .map(|raw| normalize_package_semver(raw).unwrap_or_else(|| raw.clone()))
}

fn classify_platform_package(
    executable: &Path,
    pkg_ini: Option<&IniFile>,
    probe: &dyn PackageProbe,
) -> Option<PositiveOwnership> {
    let ini = pkg_ini?;
    let (journal_sec_name, journal_sec) = if let Some(sec) = ini.sections.get("component:journal") {
        ("component:journal", sec)
    } else {
        ("component:cli", ini.sections.get("component:cli")?)
    };

    let route = journal_sec.get("route")?;
    if route != "deb" && route != "rpm" {
        return None;
    }
    let journal_pending = is_valid_pending_package_section(journal_sec_name, journal_sec);
    let journal_complete = journal_sec.get("phase").map(String::as_str) == Some("complete")
        && journal_sec.get("status").map(String::as_str) == Some("installed");
    if !journal_complete && !journal_pending {
        return None;
    }
    if journal_sec.get("package_name").map(|s| s.as_str()) != Some("solstone-journal") {
        return None;
    }

    if !is_valid_package_executable(executable) {
        return None;
    }

    if !probe.owns_journal(executable) {
        return None;
    }

    let lane = ini
        .sections
        .get("solstone")
        .and_then(|s| s.get("lane"))
        .cloned()
        .unwrap_or_else(|| "release".to_owned());

    let recorded_plat_ver = ini
        .sections
        .get("solstone")
        .and_then(|s| s.get("platform_version"))
        .cloned();
    let pending_package_coordinate = package_pending_coordinate(ini);

    let journal_ver = probe.journal_version(executable)?;
    let live_desktop = probe.installed_package_version("solstone-linux");

    // The catalogue records a package's own version (rpm `2.0.78-1`, deb `2.0.78`),
    // while the live versions are plain semver, so both sides compare normalized.
    let recorded_package_ver =
        |raw: &String| normalize_package_semver(raw).unwrap_or_else(|| raw.clone());
    let recorded_journal_ver = journal_sec
        .get("package_version")
        .map(recorded_package_ver)
        .or_else(|| {
            recorded_plat_ver
                .as_deref()
                .map(|v| v.rsplit_once("-r").map_or(v, |(core, _)| core).to_owned())
        });
    let journal_advanced = recorded_journal_ver.is_some_and(|rec| rec != journal_ver);
    let desktop_advanced = ini
        .sections
        .get("component:desktop")
        .and_then(|s| s.get("package_version"))
        .map(recorded_package_ver)
        .zip(live_desktop.as_ref())
        .is_some_and(|(rec, live)| &rec != live);
    let plat_ver = if pending_package_coordinate.is_some() {
        recorded_plat_ver
    } else if journal_advanced || desktop_advanced {
        None
    } else {
        recorded_plat_ver
    };

    let policy = match journal_sec.get("service_policy").map(|s| s.as_str()) {
        Some("start") => ServicePolicy::Start,
        _ => ServicePolicy::NoStart,
    };

    let comp_name = if ini.sections.contains_key("component:cli") {
        "cli"
    } else {
        "journal"
    };

    let mut components = vec![RecordedComponent {
        name: comp_name.to_owned(),
        route: route.clone(),
        policy,
        version: Some(journal_ver.clone()),
    }];

    for comp in ["desktop", "tmux"] {
        let sec_name = format!("component:{comp}");
        if let Some(sec) = ini.sections.get(&sec_name)
            && (sec.get("status").map(String::as_str) == Some("installed")
                || is_valid_pending_package_section(&sec_name, sec))
        {
            let comp_policy = match sec.get("service_policy").map(|s| s.as_str()) {
                Some("start") => ServicePolicy::Start,
                _ => ServicePolicy::NoStart,
            };
            let comp_route = sec.get("route").cloned().unwrap_or_else(|| route.clone());
            let version = normalized_package_component_version(comp, &comp_route, sec, probe);
            components.push(RecordedComponent {
                name: comp.to_owned(),
                route: comp_route,
                policy: comp_policy,
                version,
            });
        }
    }

    if !ini.sections.contains_key("component:desktop")
        && let Some(desktop_ver) = live_desktop
    {
        components.push(RecordedComponent {
            name: "desktop".to_owned(),
            route: route.clone(),
            policy: ServicePolicy::NoStart,
            version: Some(desktop_ver),
        });
    }

    Some(PositiveOwnership {
        route_kind: RouteKind::PlatformPackage,
        prefix: None,
        platform_prefix: None,
        lane,
        current_journal_version: journal_ver,
        current_platform_version: plat_ver,
        pending_package_coordinate,
        components,
    })
}

fn is_pending_platform_tree_journal(name: &str, section: &BTreeMap<String, String>) -> bool {
    let expected_role = match name {
        "component:journal" => "journal",
        "component:cli" => "cli",
        _ => return false,
    };
    section.get("status").map(String::as_str) == Some("pending")
        && section.get("route").map(String::as_str) == Some("tree")
        && section.get("role").map(String::as_str) == Some(expected_role)
        && section
            .get("version")
            .is_some_and(|v| crate::auth::parse_semver_tuple(v).is_some())
        && section
            .get("prior_version")
            .is_some_and(|v| crate::auth::parse_semver_tuple(v).is_some())
}

fn classify_platform_tree(
    executable: &Path,
    tree_ini: Option<&IniFile>,
    probe: &dyn PackageProbe,
) -> Option<PositiveOwnership> {
    let ini = tree_ini?;
    let sol_sec = ini.sections.get("solstone")?;

    if sol_sec.get("route").map(|s| s.as_str()) != Some("tree") {
        return None;
    }
    if !matches!(
        sol_sec.get("phase").map(|s| s.as_str()),
        Some("complete" | "pending")
    ) {
        return None;
    }

    let platform_prefix = PathBuf::from(sol_sec.get("prefix")?);
    if !platform_prefix.is_absolute() {
        return None;
    }

    let (journal_key, journal_sec) = if let Some(sec) = ini.sections.get("component:journal") {
        ("component:journal", sec)
    } else {
        ("component:cli", ini.sections.get("component:cli")?)
    };

    if journal_sec.get("route").map(|s| s.as_str()) != Some("tree") {
        return None;
    }
    let pending_journal = is_pending_platform_tree_journal(journal_key, journal_sec);
    if journal_sec.get("status").map(|s| s.as_str()) != Some("installed") && !pending_journal {
        return None;
    }
    // A journal the platform took over from the journal's own installer keeps
    // the prefix it was installed in, recorded on its own section.
    let prefix = journal_sec
        .get("prefix")
        .map(PathBuf::from)
        .unwrap_or_else(|| platform_prefix.clone());
    if !prefix.is_absolute() {
        return None;
    }

    let (journal_ver, _dest) = positive_tree_release(&prefix)?;
    if pending_journal {
        let target_v = journal_sec.get("version").map(String::as_str);
        let prior_v = journal_sec.get("prior_version").map(String::as_str);
        if target_v != Some(journal_ver.as_str()) && prior_v != Some(journal_ver.as_str()) {
            return None;
        }
    }

    if !executable_matches_prefix(executable, &prefix)
        || !probe.payload_matches(executable, &journal_ver)
    {
        return None;
    }

    if probe.owns_journal(executable) {
        return None;
    }

    let lane = sol_sec
        .get("lane")
        .cloned()
        .unwrap_or_else(|| "release".to_owned());

    let plat_ver = sol_sec.get("platform_version").cloned();

    let comp_name = if ini.sections.contains_key("component:cli") {
        "cli"
    } else {
        "journal"
    };

    let native_receipt = parse_install_receipt(&prefix.join("install-receipt")).ok()?;
    if native_receipt
        .get("signature_verification")
        .map(String::as_str)
        != Some("verified")
    {
        return None;
    }
    if native_receipt.get("role").map(String::as_str) != Some(comp_name) {
        return None;
    }
    let policy = native_tree_policy(&native_receipt)?;

    let mut components = vec![RecordedComponent {
        name: comp_name.to_owned(),
        route: "tree".to_owned(),
        policy,
        version: Some(journal_ver.clone()),
    }];

    for comp in ["desktop", "tmux"] {
        if let Some(sec) = ini.sections.get(&format!("component:{comp}"))
            && sec.get("status").map(|s| s.as_str()) == Some("installed")
        {
            let comp_policy = if sec.get("no_start").map(|s| s.as_str()) == Some("1") {
                ServicePolicy::NoStart
            } else {
                ServicePolicy::Start
            };
            components.push(RecordedComponent {
                name: comp.to_owned(),
                route: "tree".to_owned(),
                policy: comp_policy,
                version: sec.get("version").cloned(),
            });
        }
    }

    Some(PositiveOwnership {
        route_kind: RouteKind::PlatformTree,
        prefix: Some(prefix),
        platform_prefix: Some(platform_prefix),
        lane,
        current_journal_version: journal_ver,
        current_platform_version: plat_ver,
        pending_package_coordinate: None,
        components,
    })
}

// Native tree receipts and platform package receipts have different policy
// vocabularies. Preserve the native role/policy pairs written by install.sh.
fn native_tree_policy(receipt: &BTreeMap<String, String>) -> Option<ServicePolicy> {
    match (
        receipt.get("role").map(String::as_str),
        receipt.get("service_policy").map(String::as_str),
    ) {
        (Some("journal"), Some("start")) => Some(ServicePolicy::Start),
        (Some("journal"), Some("no-start")) | (Some("cli"), Some("none")) => {
            Some(ServicePolicy::NoStart)
        }
        _ => None,
    }
}

fn classify_native_tree(
    locale: &str,
    executable: &Path,
    tree_ini: Option<&IniFile>,
    probe: &dyn PackageProbe,
) -> Option<OwnershipResult> {
    if let Some(ini) = tree_ini
        && (ini.sections.contains_key("component:journal")
            || ini.sections.contains_key("component:cli"))
    {
        return None;
    }

    let mut prefix_cand = None;
    for anc in executable.ancestors() {
        if anc.file_name().map(|n| n == "bin").unwrap_or(false)
            && let Some(parent) = anc.parent()
        {
            if parent.file_name().map(|n| n == "current").unwrap_or(false) {
                prefix_cand = parent.parent();
                break;
            } else if parent
                .parent()
                .and_then(|p| p.file_name())
                .map(|n| n == "versions")
                .unwrap_or(false)
            {
                prefix_cand = parent.parent().and_then(|p| p.parent());
                break;
            }
        }
    }

    let prefix = prefix_cand?;
    let receipt_path = prefix.join("install-receipt");
    if let Ok(meta) = fs::symlink_metadata(&receipt_path) {
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return Some(OwnershipResult::Refusal {
                code: "ownership-unknown".to_owned(),
                message: solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.sol.update.receipt.native.file",
                    &[],
                ),
            });
        }
    } else {
        return None;
    }

    let receipt = match parse_install_receipt_in(locale, &receipt_path) {
        Ok(r) => r,
        Err(e) => {
            return Some(OwnershipResult::Refusal {
                code: "ownership-unknown".to_owned(),
                message: solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.sol.update.receipt.native.malformed",
                    [("detail", &(e))],
                ),
            });
        }
    };

    if receipt.get("schema_version").map(|s| s.as_str()) != Some("1") {
        return Some(OwnershipResult::Refusal {
            code: "ownership-unknown".to_owned(),
            message: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.native.schema",
                &[],
            ),
        });
    }

    if receipt.get("route").map(|s| s.as_str()) != Some("tree") {
        return Some(OwnershipResult::Refusal {
            code: "ownership-unknown".to_owned(),
            message: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.native.route",
                &[],
            ),
        });
    }

    let (tree_ver, _dest) = positive_tree_release(prefix)?;
    if !executable_matches_prefix(executable, prefix)
        || !probe.payload_matches(executable, &tree_ver)
        || receipt.get("signature_verification").map(String::as_str) != Some("verified")
    {
        return None;
    }
    let receipt_ver = receipt.get("journal_version")?;
    if &tree_ver != receipt_ver {
        return Some(OwnershipResult::Refusal {
            code: "ownership-unknown".to_owned(),
            message: solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.sol.update.receipt.native.version",
                &[],
            ),
        });
    }

    if receipt.get("origin").map(String::as_str) != Some(crate::fetch::update_origin().0.as_str()) {
        return None;
    }
    let lane = receipt.get("lane")?.clone();
    if !["release", "staging", "dev"].contains(&lane.as_str()) {
        return None;
    }

    let policy = native_tree_policy(&receipt)?;

    let role = receipt.get("role")?.clone();
    if !["journal", "cli"].contains(&role.as_str()) {
        return None;
    }

    Some(OwnershipResult::Positive(PositiveOwnership {
        route_kind: RouteKind::NativeTree,
        prefix: Some(prefix.to_path_buf()),
        platform_prefix: None,
        lane,
        current_journal_version: tree_ver,
        current_platform_version: None,
        pending_package_coordinate: None,
        components: vec![RecordedComponent {
            name: role,
            route: "tree".to_owned(),
            policy,
            version: Some(receipt_ver.clone()),
        }],
    }))
}

#[cfg(all(test, feature = "full-tests", target_os = "linux"))]
mod tests {
    use super::*;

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

    fn make_valid_tree(prefix: &Path, ver: &str) {
        let digest64 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let digest12 = &digest64[..12];
        let entry = format!("{ver}-{digest12}");
        let ver_dir = prefix.join("versions").join(&entry);
        fs::create_dir_all(ver_dir.join("bin")).unwrap();

        fs::write(ver_dir.join(".archive-sha256"), digest64).unwrap();
        fs::write(prefix.join("install-receipt"), format!("schema_version=1\norigin=https://updates.solstone.app\nroute=tree\njournal_version={ver}\nlane=release\nrole=journal\nservice_policy=start\njournal_state=present\nsignature_verification=verified\n")).unwrap();
        let release_text = format!(
            "product=solstone-journal\nversion={ver}\ntarget=linux-x86_64\ncommit=abc\nlock_sha256=123\nupgrade_epoch=2026-08-epoch\nretention_window=3\nstate_reader_min=1.0.0\nstate_reader_max={ver}\n"
        );
        fs::write(ver_dir.join(".release"), release_text).unwrap();

        fs::write(ver_dir.join("bin/solstone"), b"#!/bin/sh\n").unwrap();

        #[cfg(unix)]
        {
            let current = prefix.join("current");
            std::os::unix::fs::symlink(format!("versions/{entry}"), &current).unwrap();
        }
    }

    #[test]
    fn native_receipt_role_policy_mismatches_refuse_ownership() {
        for (role, policy) in [
            ("cli", "start"),
            ("journal", "none"),
            ("journal", "skip-service"),
        ] {
            let temp = tempfile::tempdir().unwrap();
            let prefix = temp.path().join("local");
            make_valid_tree(&prefix, "2.0.48");
            let receipt = prefix.join("install-receipt");
            let contents = fs::read_to_string(&receipt)
                .unwrap()
                .replace("role=journal\n", &format!("role={role}\n"))
                .replace(
                    "service_policy=start\n",
                    &format!("service_policy={policy}\n"),
                );
            fs::write(receipt, contents).unwrap();
            let res = classify_ownership(
                &prefix.join("current/bin/solstone"),
                &temp.path().join("data"),
                &temp.path().join("etc"),
                &MockPackageProbe(false),
            );
            assert!(
                !matches!(res, OwnershipResult::Positive(_)),
                "{role}/{policy}"
            );
        }
    }

    #[test]
    fn ownership_identifies_source_checkout_ancestry() {
        // Use repo root or current executable dir inside checkout
        let exe =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../core/target/debug/solstone");
        let data = tempfile::tempdir().unwrap();
        let etc = tempfile::tempdir().unwrap();
        let probe = MockPackageProbe(false);

        let res = classify_ownership(&exe, data.path(), etc.path(), &probe);
        assert_eq!(res, OwnershipResult::SourceCheckout);
    }

    #[test]
    fn ownership_positively_classifies_platform_tree() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_valid_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();

        let etc = temp.path().join("etc");
        fs::create_dir_all(&etc).unwrap();

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let res = classify_ownership(&exe, &data, &etc, &probe);
        match res {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformTree);
                assert_eq!(pos.current_journal_version, "2.0.48");
                assert_eq!(pos.current_platform_version.as_deref(), Some("2.0.48-r1"));
                assert_eq!(pos.components.len(), 1);
                assert_eq!(pos.components[0].name, "journal");
                assert_eq!(pos.components[0].policy, ServicePolicy::Start);
            }
            other => panic!("expected positive platform tree, got {other:?}"),
        }
    }

    #[test]
    fn ownership_positively_classifies_platform_package() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();

        let etc = temp.path().join("etc");
        let etc_sol = etc.join("solstone");
        fs::create_dir_all(&etc_sol).unwrap();

        let ini = "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=deb\nphase=complete\nstatus=installed\npackage_name=solstone-journal\npackage_version=2.0.48\nservice_policy=start\n";
        fs::write(etc_sol.join("install.conf"), ini).unwrap();

        let exe = PathBuf::from("/usr/bin/solstone");
        let probe = MockPackageProbe(true);

        let res = classify_ownership(&exe, &data, &etc, &probe);
        match res {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformPackage);
                assert_eq!(pos.current_journal_version, "2.0.48");
                assert_eq!(pos.current_platform_version.as_deref(), Some("2.0.48-r1"));
                assert_eq!(pos.components[0].route, "deb");
                assert_eq!(pos.components[0].policy, ServicePolicy::Start);
            }
            other => panic!("expected positive platform package, got {other:?}"),
        }
    }

    #[test]
    fn ownership_positively_classifies_platform_mixed() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_valid_tree(&prefix, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let tree_ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), tree_ini).unwrap();

        let etc = temp.path().join("etc");
        let etc_sol = etc.join("solstone");
        fs::create_dir_all(&etc_sol).unwrap();
        let pkg_ini = "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\nplatform_version=2.0.48-r1\n\n[component:desktop]\nrole=desktop\nroute=deb\nphase=complete\nstatus=installed\npackage_name=solstone-desktop\npackage_version=2.0.48\nservice_policy=skip-service\n";
        fs::write(etc_sol.join("install.conf"), pkg_ini).unwrap();

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let res = classify_ownership(&exe, &data, &etc, &probe);
        match res {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformMixed);
                assert_eq!(pos.components.len(), 2);
                assert_eq!(pos.components[0].name, "journal");
                assert_eq!(pos.components[1].name, "desktop");
            }
            other => panic!("expected positive platform mixed, got {other:?}"),
        }
    }

    #[test]
    fn ownership_positively_classifies_standalone_native_tree() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_valid_tree(&prefix, "2.0.48");

        let receipt = "schema_version=1\norigin=https://updates.solstone.app\njournal_version=2.0.48\nlane=release\nroute=tree\nrole=journal\nservice_policy=start\nsignature_verification=verified\n";
        fs::write(prefix.join("install-receipt"), receipt).unwrap();

        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&etc).unwrap();

        let exe = prefix.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let res = classify_ownership(&exe, &data, &etc, &probe);
        match res {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::NativeTree);
                assert_eq!(pos.current_journal_version, "2.0.48");
                assert_eq!(pos.current_platform_version, None);
            }
            other => panic!("expected native tree, got {other:?}"),
        }
    }

    #[test]
    fn ownership_refuses_when_receipt_is_symlink() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();

        let etc = temp.path().join("etc");
        fs::create_dir_all(&etc).unwrap();

        let target = temp.path().join("other.conf");
        fs::write(&target, b"[solstone]\n").unwrap();

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&target, data.join("install.conf")).unwrap();
            let exe = PathBuf::from("/usr/bin/solstone");
            let probe = MockPackageProbe(false);
            let res = classify_ownership(&exe, &data, &etc, &probe);
            match res {
                OwnershipResult::Refusal { code, .. } => assert_eq!(code, "ownership-unknown"),
                other => panic!("expected refusal, got {other:?}"),
            }
        }
    }

    #[test]
    fn ownership_refuses_when_executable_path_disagrees_with_prefix() {
        let temp = tempfile::tempdir().unwrap();
        let prefix1 = temp.path().join("prefix1");
        let prefix2 = temp.path().join("prefix2");
        make_valid_tree(&prefix1, "2.0.48");
        make_valid_tree(&prefix2, "2.0.48");

        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nno_start=0\n",
            prefix1.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();

        let etc = temp.path().join("etc");
        fs::create_dir_all(&etc).unwrap();

        // Executable is in prefix2, which disagrees with prefix1
        let exe = prefix2.join("current/bin/solstone");
        let probe = MockPackageProbe(false);

        let res = classify_ownership(&exe, &data, &etc, &probe);
        assert_eq!(res, OwnershipResult::NotOwned);
    }

    #[test]
    fn ownership_refuses_ambiguous_journal_and_cli_double_claim() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix=/tmp\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\n\n[component:cli]\nrole=cli\nroute=tree\nstatus=installed\n";
        fs::write(data.join("install.conf"), ini).unwrap();

        let etc = temp.path().join("etc");
        fs::create_dir_all(&etc).unwrap();

        let exe = PathBuf::from("/usr/bin/solstone");
        let probe = MockPackageProbe(false);

        let res = classify_ownership(&exe, &data, &etc, &probe);
        match res {
            OwnershipResult::Refusal { code, .. } => assert_eq!(code, "source-ambiguous"),
            other => panic!("expected source-ambiguous refusal, got {other:?}"),
        }
    }

    #[test]
    fn ownership_refuses_unallowlisted_component_names() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix=/tmp\nlane=release\nplatform_version=2.0.48-r1\n\n[component:unknown_plugin]\nrole=unknown_plugin\nroute=tree\nstatus=installed\n";
        fs::write(data.join("install.conf"), ini).unwrap();

        let etc = temp.path().join("etc");
        fs::create_dir_all(&etc).unwrap();

        let exe = PathBuf::from("/usr/bin/solstone");
        let probe = MockPackageProbe(false);

        let res = classify_ownership(&exe, &data, &etc, &probe);
        match res {
            OwnershipResult::Refusal { code, .. } => assert_eq!(code, "ownership-unknown"),
            other => panic!("expected ownership-unknown refusal, got {other:?}"),
        }
    }

    struct RepoPackageProbe {
        journal_ver: &'static str,
        desktop_ver: Option<&'static str>,
        route: &'static str,
    }

    impl PackageProbe for RepoPackageProbe {
        fn owns_journal(&self, _executable: &Path) -> bool {
            true
        }
        fn journal_version(&self, _executable: &Path) -> Option<String> {
            Some(self.journal_ver.to_owned())
        }
        fn payload_matches(&self, _executable: &Path, _version: &str) -> bool {
            true
        }
        fn package_route(&self, _executable: &Path) -> Option<String> {
            Some(self.route.to_owned())
        }
        fn installed_package_version(&self, package_name: &str) -> Option<String> {
            if package_name == "solstone-linux" {
                self.desktop_ver.map(str::to_owned)
            } else {
                None
            }
        }
    }

    #[test]
    fn ownership_positively_classifies_bare_repo_package_and_discovers_desktop() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(etc.join("apt/sources.list.d")).unwrap();
        fs::write(
            etc.join("apt/sources.list.d/solstone.sources"),
            "Types: deb\nURIs: https://updates.solstone.app/apt/release\nSuites: solstone\nComponents: main\n",
        )
        .unwrap();

        let exe = PathBuf::from("/usr/bin/solstone");
        let probe = RepoPackageProbe {
            journal_ver: "2.0.76",
            desktop_ver: Some("2.0.40"),
            route: "deb",
        };

        let res = classify_ownership(&exe, &data, &etc, &probe);
        match res {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformPackage);
                assert_eq!(pos.lane, "release");
                assert_eq!(pos.current_journal_version, "2.0.76");
                assert_eq!(pos.current_platform_version, None);
                assert_eq!(pos.components.len(), 2);
                assert_eq!(pos.components[0].name, "journal");
                assert_eq!(pos.components[0].route, "deb");
                assert_eq!(pos.components[0].version.as_deref(), Some("2.0.76"));
                assert_eq!(pos.components[1].name, "desktop");
                assert_eq!(pos.components[1].route, "deb");
                assert_eq!(pos.components[1].version.as_deref(), Some("2.0.40"));
            }
            other => panic!("expected positive repo package ownership, got {other:?}"),
        }
    }

    #[test]
    fn ownership_clears_stale_platform_version_after_out_of_band_package_upgrade() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(etc.join("solstone")).unwrap();

        let ini = "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\nplatform_version=2.0.76-r1\n\n[component:journal]\nrole=journal\nroute=deb\nphase=complete\nstatus=installed\npackage_name=solstone-journal\npackage_version=2.0.76\nservice_policy=start\n\n[component:desktop]\nrole=desktop\nroute=deb\nphase=complete\nstatus=installed\npackage_name=solstone-linux\npackage_version=2.0.40\nservice_policy=skip-service\n";
        fs::write(etc.join("solstone/install.conf"), ini).unwrap();

        let usr_bin = temp.path().join("usr/bin");
        fs::create_dir_all(&usr_bin).unwrap();
        let real_exe = usr_bin.join("solstone");
        fs::write(&real_exe, b"#!/bin/sh\n").unwrap();
        let deleted_exe = PathBuf::from(format!("{} (deleted)", real_exe.display()));
        assert_eq!(normalize_executable_path(&deleted_exe), real_exe);
        assert_eq!(
            normalize_package_semver("1:2.0.41-1"),
            Some("2.0.41".to_owned())
        );

        let probe = RepoPackageProbe {
            journal_ver: "2.0.76",
            desktop_ver: Some("2.0.41"),
            route: "deb",
        };
        let res = classify_ownership(Path::new("/usr/bin/solstone"), &data, &etc, &probe);
        match res {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.current_platform_version, None);
                assert_eq!(pos.components[1].version.as_deref(), Some("2.0.41"));
            }
            other => panic!("expected positive ownership after upgrade, got {other:?}"),
        }
    }

    #[test]
    fn ownership_keeps_platform_version_when_rpm_package_revisions_match_live_versions() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(etc.join("solstone")).unwrap();

        let ini = "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\nplatform_version=2.0.78-r1\n\n[component:journal]\nrole=journal\nroute=rpm\nphase=complete\nstatus=installed\npackage_name=solstone-journal\npackage_version=2.0.78-1\nservice_policy=start\n\n[component:desktop]\nrole=desktop\nroute=rpm\nphase=complete\nstatus=installed\npackage_name=solstone-linux\npackage_version=2.0.42-1\nservice_policy=skip-service\n";
        fs::write(etc.join("solstone/install.conf"), ini).unwrap();

        let probe = RepoPackageProbe {
            journal_ver: "2.0.78",
            desktop_ver: Some("2.0.42"),
            route: "rpm",
        };
        match classify_ownership(Path::new("/usr/bin/solstone"), &data, &etc, &probe) {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.current_platform_version.as_deref(), Some("2.0.78-r1"));
                assert_eq!(pos.components[1].version.as_deref(), Some("2.0.42"));
            }
            other => panic!("expected positive rpm package ownership, got {other:?}"),
        }

        let probe = RepoPackageProbe {
            journal_ver: "2.0.78",
            desktop_ver: None,
            route: "rpm",
        };
        match classify_ownership(Path::new("/usr/bin/solstone"), &data, &etc, &probe) {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.components[1].version.as_deref(), Some("2.0.42"));
            }
            other => panic!("expected positive rpm package ownership, got {other:?}"),
        }
    }

    #[test]
    fn classify_platform_tree_allows_pending_header_when_journal_is_installed() {
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_valid_tree(&prefix, "2.0.49");
        let data = temp.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let ini = format!(
            "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=pending\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nstatus=installed\nversion=2.0.49\nno_start=0\n\n[component:desktop]\nrole=desktop\nroute=tree\nstatus=installed\nversion=2.0.70\nno_start=1\n",
            prefix.display()
        );
        fs::write(data.join("install.conf"), ini).unwrap();
        let etc = temp.path().join("etc");
        let exe = prefix.join("current/bin/solstone");
        match classify_ownership(&exe, &data, &etc, &MockPackageProbe(false)) {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformTree);
                assert_eq!(pos.current_platform_version.as_deref(), Some("2.0.48-r1"));
                assert_eq!(pos.components.len(), 2);
                assert_eq!(pos.components[1].policy, ServicePolicy::NoStart);
            }
            other => panic!("expected resumable platform tree ownership, got {other:?}"),
        }
        // pending_restart still requires phase=complete so UI does not announce completion early.
        assert_eq!(pending_restart(&exe, &data, "2.0.48"), None);
    }

    #[test]
    fn classify_platform_tree_resumes_only_validated_pending_journal_upgrade() {
        let etc_dir = tempfile::tempdir().unwrap();
        for live_ver in ["2.0.48", "2.0.49"] {
            let temp = tempfile::tempdir().unwrap();
            let prefix = temp.path().join("local");
            make_valid_tree(&prefix, live_ver);
            let data = temp.path().join("data");
            fs::create_dir_all(&data).unwrap();
            let ini = format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nprefix={}\nversion=2.0.49\nprior_version=2.0.48\nstatus=pending\n\n[component:desktop]\nrole=desktop\nroute=tree\nstatus=installed\nversion=2.0.70\nno_start=1\n",
                prefix.display(),
                prefix.display()
            );
            fs::write(data.join("install.conf"), ini).unwrap();
            let exe = prefix.join("current/bin/solstone");
            match classify_ownership(&exe, &data, etc_dir.path(), &MockPackageProbe(false)) {
                OwnershipResult::Positive(pos) => {
                    assert_eq!(pos.route_kind, RouteKind::PlatformTree);
                    assert_eq!(pos.current_journal_version, live_ver);
                    assert_eq!(pos.current_platform_version.as_deref(), Some("2.0.48-r1"));
                    assert_eq!(pos.components.len(), 2);
                }
                other => panic!("live_ver={live_ver}: expected positive ownership, got {other:?}"),
            }
        }

        // Empty prior_version (first-time incomplete install), mismatched live version, and pending desktop refuse.
        for (live_ver, prior_v, desk_status) in [
            ("2.0.48", "", "installed"),
            ("2.0.47", "2.0.48", "installed"),
            ("2.0.48", "2.0.48", "pending"),
        ] {
            let temp = tempfile::tempdir().unwrap();
            let prefix = temp.path().join("local");
            make_valid_tree(&prefix, live_ver);
            let data = temp.path().join("data");
            fs::create_dir_all(&data).unwrap();
            let ini = format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=complete\nprefix={}\nlane=release\nplatform_version=2.0.48-r1\n\n[component:journal]\nrole=journal\nroute=tree\nprefix={}\nversion=2.0.49\nprior_version={}\nstatus=pending\n\n[component:desktop]\nrole=desktop\nroute=tree\nstatus={}\nversion=2.0.70\nno_start=1\n",
                prefix.display(),
                prefix.display(),
                prior_v,
                desk_status
            );
            fs::write(data.join("install.conf"), ini).unwrap();
            let exe = prefix.join("current/bin/solstone");
            match classify_ownership(&exe, &data, etc_dir.path(), &MockPackageProbe(false)) {
                OwnershipResult::Refusal { code, .. } if code == "ownership-unknown" => {}
                OwnershipResult::NotOwned if live_ver == "2.0.47" => {}
                other => {
                    panic!("({live_ver},{prior_v},{desk_status}): expected refusal, got {other:?}")
                }
            }
        }
    }

    struct DbAwareProbe {
        journal_owned: bool,
        journal_ver: Option<String>,
        route: String,
        db: BTreeMap<(String, String), Option<PackageDbState>>,
    }

    impl PackageProbe for DbAwareProbe {
        fn owns_journal(&self, _executable: &Path) -> bool {
            self.journal_owned
        }
        fn journal_version(&self, _executable: &Path) -> Option<String> {
            self.journal_ver.clone()
        }
        fn package_route(&self, _executable: &Path) -> Option<String> {
            self.journal_owned.then(|| self.route.clone())
        }
        fn installed_package_version(&self, package_name: &str) -> Option<String> {
            match self
                .db
                .get(&(self.route.clone(), package_name.to_owned()))
                .and_then(Clone::clone)
            {
                Some(PackageDbState::Installed { version, .. }) => {
                    normalize_package_semver(&version)
                }
                _ => None,
            }
        }
        fn package_db_state(&self, route: &str, package_name: &str) -> Option<PackageDbState> {
            self.db
                .get(&(route.to_owned(), package_name.to_owned()))
                .and_then(Clone::clone)
        }
    }

    #[test]
    fn pending_package_receipt_requires_positive_db_agreement_and_preserves_desktop() {
        let sha_old = "a".repeat(64);
        let sha_new = "b".repeat(64);
        let build_old = "c".repeat(64);
        let build_new = "d".repeat(64);
        let exe = Path::new("/usr/bin/solstone");

        // 1. Journal complete at 2.0.103, desktop pending intended at 2.0.65 (DB holds prior 2.0.64).
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(etc.join("solstone")).unwrap();
        fs::write(
            etc.join("solstone/install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\narch=x86_64\nplatform_version=2.0.102-r1\nphase=pending\nintended_platform_version=2.0.103-r1\nverification=minisign+ml-dsa-65\ninstaller_revision=25\n\n\
                 [component:journal]\nphase=complete\nstatus=installed\nrole=journal\nroute=deb\nservice_policy=start\npackage_name=solstone-journal\npackage_version=2.0.103\npackage_arch=amd64\nartifact_sha256={sha_new}\npayload_build_id={build_new}\n\n\
                 [component:desktop]\nphase=intended\nstatus=intended\nrole=desktop\nroute=deb\nservice_policy=skip-service\npackage_name=solstone-linux\npackage_version=2.0.65-1\npackage_arch=amd64\nartifact_sha256={sha_new}\npayload_build_id={build_new}\n\
                 prior_role=desktop\nprior_route=deb\nprior_service_policy=skip-service\nprior_package_name=solstone-linux\nprior_package_version=2.0.64-1\nprior_package_arch=amd64\nprior_artifact_sha256={sha_old}\nprior_payload_build_id={build_old}\n"
            ),
        )
        .unwrap();
        let mut db = BTreeMap::new();
        db.insert(
            ("deb".to_owned(), "solstone-journal".to_owned()),
            Some(PackageDbState::Installed {
                version: "2.0.103".to_owned(),
                arch: "amd64".to_owned(),
            }),
        );
        db.insert(
            ("deb".to_owned(), "solstone-linux".to_owned()),
            Some(PackageDbState::Installed {
                version: "2.0.64-1".to_owned(),
                arch: "amd64".to_owned(),
            }),
        );
        let probe = DbAwareProbe {
            journal_owned: true,
            journal_ver: Some("2.0.103".to_owned()),
            route: "deb".to_owned(),
            db: db.clone(),
        };
        match classify_ownership(exe, &data, &etc, &probe) {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformPackage);
                assert_eq!(pos.current_platform_version.as_deref(), Some("2.0.102-r1"));
                assert_eq!(
                    pos.pending_package_coordinate.as_deref(),
                    Some("2.0.103-r1")
                );
                assert_eq!(pos.components.len(), 2);
                let desk = pos
                    .components
                    .iter()
                    .find(|c| c.name == "desktop")
                    .expect("pending desktop retained");
                assert_eq!(desk.version.as_deref(), Some("2.0.64"));
            }
            other => panic!("expected positive ownership with pending desktop, got {other:?}"),
        }

        // 2. DB mismatch on pending section MUST return ownership-unknown, NOT install-not-owned.
        let mut bad_db = db.clone();
        bad_db.insert(
            ("deb".to_owned(), "solstone-linux".to_owned()),
            Some(PackageDbState::Installed {
                version: "2.0.60-1".to_owned(),
                arch: "amd64".to_owned(),
            }),
        );
        let bad_probe = DbAwareProbe {
            journal_owned: true,
            journal_ver: Some("2.0.103".to_owned()),
            route: "deb".to_owned(),
            db: bad_db,
        };
        match classify_ownership(exe, &data, &etc, &bad_probe) {
            OwnershipResult::Refusal { code, .. } => assert_eq!(code, "ownership-unknown"),
            other => panic!("expected ownership-unknown refusal, got {other:?}"),
        }

        // 3. Payload phase refuses unconfigured or prior DB states; accepts installed target.
        fs::write(
            etc.join("solstone/install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\narch=x86_64\nplatform_version=2.0.102-r1\nphase=pending\nintended_platform_version=2.0.103-r1\n\n\
                 [component:journal]\nphase=payload\nstatus=payload\nrole=journal\nroute=deb\nservice_policy=start\npackage_name=solstone-journal\npackage_version=2.0.103\npackage_arch=amd64\nartifact_sha256={sha_new}\npayload_build_id={build_new}\n\
                 adopt_prior_role=journal\nadopt_prior_route=deb\nadopt_prior_package_name=solstone-journal\nadopt_prior_package_version=2.0.102\nadopt_prior_package_arch=amd64\n"
            ),
        )
        .unwrap();
        let mut unconf_db = BTreeMap::new();
        unconf_db.insert(
            ("deb".to_owned(), "solstone-journal".to_owned()),
            Some(PackageDbState::Unconfigured {
                version: "2.0.103".to_owned(),
                arch: "amd64".to_owned(),
            }),
        );
        match classify_ownership(
            exe,
            &data,
            &etc,
            &DbAwareProbe {
                journal_owned: true,
                journal_ver: Some("2.0.103".to_owned()),
                route: "deb".to_owned(),
                db: unconf_db,
            },
        ) {
            OwnershipResult::Refusal { code, .. } => assert_eq!(code, "ownership-unknown"),
            other => panic!("payload with unconfigured DB must refuse, got {other:?}"),
        }

        // Journal version disagreeing with DB also refuses ownership-unknown (not install-not-owned).
        match classify_ownership(
            exe,
            &data,
            &etc,
            &DbAwareProbe {
                journal_owned: true,
                journal_ver: Some("2.0.102".to_owned()),
                route: "deb".to_owned(),
                db: db.clone(),
            },
        ) {
            OwnershipResult::Refusal { code, .. } => assert_eq!(code, "ownership-unknown"),
            other => panic!("journal_version mismatch must refuse, got {other:?}"),
        }

        // Exact payload match succeeds.
        match classify_ownership(exe, &data, &etc, &probe) {
            OwnershipResult::Positive(pos) => {
                assert_eq!(
                    pos.pending_package_coordinate.as_deref(),
                    Some("2.0.103-r1")
                );
            }
            other => panic!("expected positive payload resume, got {other:?}"),
        }

        // 4. Header phase=complete with pending section refuses ownership-unknown.
        fs::write(
            etc.join("solstone/install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\narch=x86_64\nplatform_version=2.0.103-r1\nphase=complete\n\n\
                 [component:journal]\nphase=payload\nstatus=payload\nrole=journal\nroute=deb\nservice_policy=start\npackage_name=solstone-journal\npackage_version=2.0.103\npackage_arch=amd64\nartifact_sha256={sha_new}\npayload_build_id={build_new}\n"
            ),
        )
        .unwrap();
        match classify_ownership(exe, &data, &etc, &probe) {
            OwnershipResult::Refusal { code, .. } => assert_eq!(code, "ownership-unknown"),
            other => panic!("phase=complete with pending section must refuse, got {other:?}"),
        }
    }

    #[test]
    fn mixed_route_normalizes_rpm_desktop_version_and_propagates_pending_coordinate() {
        let sha_old = "a".repeat(64);
        let sha_new = "b".repeat(64);
        let build_old = "c".repeat(64);
        let build_new = "d".repeat(64);
        let temp = tempfile::tempdir().unwrap();
        let prefix = temp.path().join("local");
        make_valid_tree(&prefix, "2.0.103");
        let data = temp.path().join("data");
        let etc = temp.path().join("etc");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(etc.join("solstone")).unwrap();
        fs::write(
            data.join("install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nroute=tree\nphase=pending\nprefix={}\nlane=release\nplatform_version=2.0.102-r1\n\n\
                 [component:journal]\nrole=journal\nroute=tree\nprefix={}\nversion=2.0.103\nstatus=installed\nno_start=0\n",
                prefix.display(),
                prefix.display()
            ),
        )
        .unwrap();
        fs::write(
            etc.join("solstone/install.conf"),
            format!(
                "[solstone]\nschema_version=1\norigin=https://updates.solstone.app\nlane=release\narch=x86_64\nplatform_version=2.0.102-r1\nphase=pending\nintended_platform_version=2.0.103-r1\n\n\
                 [component:desktop]\nphase=intended\nstatus=intended\nrole=desktop\nroute=rpm\nservice_policy=skip-service\npackage_name=solstone-linux\npackage_version=2.0.65-1\npackage_arch=x86_64\nartifact_sha256={sha_new}\npayload_build_id={build_new}\n\
                 prior_role=desktop\nprior_route=rpm\nprior_service_policy=skip-service\nprior_package_name=solstone-linux\nprior_package_version=2.0.64-1\nprior_package_arch=x86_64\nprior_artifact_sha256={sha_old}\nprior_payload_build_id={build_old}\n"
            ),
        )
        .unwrap();
        let mut db = BTreeMap::new();
        db.insert(
            ("rpm".to_owned(), "solstone-linux".to_owned()),
            Some(PackageDbState::Installed {
                version: "2.0.64-1".to_owned(),
                arch: "x86_64".to_owned(),
            }),
        );
        struct TreeWithRpmProbe(BTreeMap<(String, String), Option<PackageDbState>>);
        impl PackageProbe for TreeWithRpmProbe {
            fn owns_journal(&self, _: &Path) -> bool {
                false
            }
            fn payload_matches(&self, _: &Path, _: &str) -> bool {
                true
            }
            fn package_db_state(&self, route: &str, pkg: &str) -> Option<PackageDbState> {
                self.0
                    .get(&(route.to_owned(), pkg.to_owned()))
                    .and_then(Clone::clone)
            }
        }
        let exe = prefix.join("current/bin/solstone");
        match classify_ownership(&exe, &data, &etc, &TreeWithRpmProbe(db)) {
            OwnershipResult::Positive(pos) => {
                assert_eq!(pos.route_kind, RouteKind::PlatformMixed);
                assert_eq!(
                    pos.pending_package_coordinate.as_deref(),
                    Some("2.0.103-r1")
                );
                let desk = pos
                    .components
                    .iter()
                    .find(|c| c.name == "desktop")
                    .expect("pending rpm desktop included");
                assert_eq!(desk.version.as_deref(), Some("2.0.64"));
                assert_eq!(
                    crate::compare_semver_3part("2.0.65", desk.version.as_deref().unwrap()),
                    Some(std::cmp::Ordering::Greater)
                );
                assert_eq!(
                    crate::compare_semver_3part("2.0.63", desk.version.as_deref().unwrap()),
                    Some(std::cmp::Ordering::Less)
                );
            }
            other => panic!("expected positive PlatformMixed ownership, got {other:?}"),
        }
    }
}
