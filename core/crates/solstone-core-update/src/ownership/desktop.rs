// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The platform's desktop-only tree. Never assert ownership of a journal.

use std::fs;
use std::path::{Path, PathBuf};

use super::{IniFile, RecordedComponent, ServicePolicy, parse_ini_file};
use crate::auth::{
    compiled_linux_arch, hex, parse_coordinate_tuple, parse_semver_tuple,
    stream_regular_file_sha256,
};

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct DesktopInstall {
    pub prefix: PathBuf,
    pub coordinate: String,
    pub version: String,
    pub executable: PathBuf,
    pub component: RecordedComponent,
    pub dual_verified: bool,
    digest: String,
    current_target: String,
    relative: PathBuf,
}

impl DesktopInstall {
    pub fn public(&self) -> PathBuf {
        self.prefix.join("bin/solstone-linux")
    }

    fn parse(ini: &IniFile, version: &str, arch: &str) -> Option<Self> {
        let header = ini.sections.get("solstone")?;
        let app = ini.sections.get("component:desktop")?;
        let prefix = PathBuf::from(header.get("prefix")?);
        let origin = crate::fetch::update_origin().0;
        let coordinate = header.get("platform_version")?;
        let current = prefix.join("opt/solstone/desktop/current");
        let public = prefix.join("bin/solstone-linux");
        let target = app.get("current_target")?;
        let suffix = target.strip_prefix(version)?.strip_prefix('-')?;
        let digest = app.get("executable_sha256")?;
        let archive = app.get("archive_sha256")?;
        let relative = app.get("executable_relpath")?;
        let wrapped = format!("solstone-linux-{version}-linux-{arch}/bin/solstone-linux");
        parse_semver_tuple(version)?;
        if ini.sections.len() != 2
            || header.get("schema_version")? != "1"
            || header.get("phase")? != "complete"
            || !prefix.is_absolute()
            || prefix.parent().is_none()
            || app.get("prefix")? != header.get("prefix")?
            || app.get("role")? != "desktop"
            || !matches!(app.get("no_path")?.as_str(), "0" | "1")
            || app.get("status")? != "installed"
            || app.get("version")? != version
            || app.get("current")? != current.to_str()?
            || app.get("public_path")? != public.to_str()?
            || parse_coordinate_tuple(app.get("platform_version")?)?
                > parse_coordinate_tuple(coordinate)?
            || suffix.len() != 12
            || archive.len() != 64
            || !archive.starts_with(suffix)
            || !archive
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            || digest.len() != 64
            || !digest.bytes().all(|c| c.is_ascii_hexdigit())
            || !(matches!(
                relative.as_str(),
                "bin/solstone-linux" | "usr/bin/solstone-linux" | "solstone-linux"
            ) || relative == &wrapped)
        {
            return None;
        }
        for section in [header, app] {
            let revision = section.get("installer_revision")?;
            if revision.starts_with('0') || !revision.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            if section.get("origin")? != &origin
                || section.get("lane")? != "release"
                || section.get("arch")? != arch
                || section.get("route")? != "tree"
                || !matches!(
                    section.get("verification")?.as_str(),
                    "minisign" | "minisign+ml-dsa-65"
                )
                || revision.parse::<u64>().ok()? < 37
            {
                return None;
            }
        }
        let policy = match app.get("no_start")?.as_str() {
            "0" => ServicePolicy::Start,
            "1" => ServicePolicy::NoStart,
            _ => return None,
        };
        Some(Self {
            executable: current.parent()?.join(target).join(relative),
            component: RecordedComponent {
                name: "desktop".into(),
                route: "tree".into(),
                version: Some(version.into()),
                policy,
            },
            version: version.into(),
            coordinate: coordinate.clone(),
            prefix,
            dual_verified: header.get("verification")? == "minisign+ml-dsa-65"
                && app.get("verification")? == "minisign+ml-dsa-65",
            digest: digest.clone(),
            current_target: target.clone(),
            relative: relative.into(),
        })
    }

    pub fn read(data: &Path, etc: &Path, version: &str) -> Option<Self> {
        let receipt = data.join("install.conf");
        let package = fs::symlink_metadata(etc.join("solstone/install.conf"));
        if !matches!(package, Err(e) if e.kind() == std::io::ErrorKind::NotFound)
            || !fs::symlink_metadata(data).ok()?.is_dir()
            || !fs::symlink_metadata(&receipt).ok()?.is_file()
        {
            return None;
        }
        let install = Self::parse(
            &parse_ini_file(&receipt).ok()?,
            version,
            compiled_linux_arch()?,
        )?;
        for conflict in ["install-receipt", "current"] {
            if !fs::symlink_metadata(install.prefix.join(conflict))
                .is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound)
            {
                return None;
            }
        }
        let current = install.prefix.join("opt/solstone/desktop/current");
        let public = install.public();
        if fs::read_link(&current).ok()?.as_os_str() != install.current_target.as_str()
            || fs::read_link(&public).ok()?.as_os_str()
                != current.join(&install.relative).as_os_str()
            || fs::canonicalize(&public).ok()?.as_os_str() != install.executable.as_os_str()
            || fs::canonicalize(public.parent()?).ok()?.as_os_str() != public.parent()?.as_os_str()
            || hex(&stream_regular_file_sha256(&install.executable, None)
                .ok()?
                .1)
                != install.digest
        {
            return None;
        }
        Some(install)
    }

    pub fn running(exe: &Path, data: &Path, etc: &Path, version: &str) -> Option<Self> {
        let app = Self::read(data, etc, version)?;
        (exe.as_os_str() == app.executable.as_os_str()).then_some(app)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn wrapped_app_receipt_allows_a_recut_but_requires_both_path_flags() {
        let prefix = Path::new(if cfg!(windows) {
            r"C:\example"
        } else {
            "/example"
        });
        let current = prefix.join("opt/solstone/desktop/current");
        let public = prefix.join("bin/solstone-linux");
        let mut ini = IniFile::default();
        let mut header = BTreeMap::<String, String>::new();
        for (key, value) in [
            ("origin", crate::fetch::update_origin().0.as_str()),
            ("prefix", prefix.to_str().unwrap()),
            ("lane", "release"),
            ("arch", "aarch64"),
            ("route", "tree"),
            ("verification", "minisign+ml-dsa-65"),
            ("installer_revision", "37"),
            ("platform_version", "2.0.90-r2"),
        ] {
            header.insert(key.into(), value.into());
        }
        let mut app = header.clone();
        header.insert("phase".into(), "complete".into());
        header.insert("schema_version".into(), "1".into());
        ini.sections.insert("solstone".into(), header);
        for (key, value) in [
            ("role", "desktop"),
            ("version", "2.0.50"),
            ("status", "installed"),
            ("platform_version", "2.0.90-r1"),
            ("no_start", "0"),
            ("no_path", "1"),
            ("current", current.to_str().unwrap()),
            ("public_path", public.to_str().unwrap()),
            ("current_target", "2.0.50-123456abcdef"),
            ("executable_sha256", &"a".repeat(64)),
            ("archive_sha256", &format!("123456abcdef{}", "a".repeat(52))),
            (
                "executable_relpath",
                "solstone-linux-2.0.50-linux-aarch64/bin/solstone-linux",
            ),
        ] {
            app.insert(key.into(), value.into());
        }
        let parse = |i: &IniFile| DesktopInstall::parse(i, "2.0.50", "aarch64");
        ini.sections.insert("component:desktop".into(), app);
        assert!(parse(&ini).unwrap().dual_verified);
        for flag in [
            "no_path",
            "no_start",
            "archive_sha256",
            "installer_revision",
        ] {
            let old = ini
                .sections
                .get_mut("component:desktop")
                .unwrap()
                .remove(flag)
                .unwrap();
            assert!(parse(&ini).is_none());
            ini.sections
                .get_mut("component:desktop")
                .unwrap()
                .insert(flag.into(), "2".into());
            assert!(parse(&ini).is_none());
            ini.sections
                .get_mut("component:desktop")
                .unwrap()
                .insert(flag.into(), old);
        }
    }
}
