// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::env;
use std::path::{Path, PathBuf};

use super::parse_region;

/// The user service and a terminal can inherit different locales. Prefer
/// persistent choices shared across launches, then the process date locale.
pub fn host_region() -> Option<&'static str> {
    let home = env::home_dir();
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home.as_ref().map(|path| path.join(".config")));
    let paths = [
        config.map(|dir| dir.join("locale.conf")),
        home.as_ref().map(|dir| dir.join(".i18n")),
        home.map(|dir| dir.join(".pam_environment")),
        Some(PathBuf::from("/etc/locale.conf")),
        Some(PathBuf::from("/etc/default/locale")),
    ];
    paths
        .iter()
        .flatten()
        .find_map(|path| file_region(path))
        .or_else(|| process_region(|key| env::var(key).ok()))
}

fn file_region(path: &Path) -> Option<&'static str> {
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > 64 * 1024 {
        return None;
    }
    settings_region(&std::fs::read_to_string(path).ok()?)
}

fn settings_region(settings: &str) -> Option<&'static str> {
    // Only literal locale assignments. Never evaluate shell or PAM expressions.
    ["LC_TIME", "LANG"].into_iter().find_map(|key| {
        settings.lines().rev().find_map(|line| {
            let assignment = line.trim().strip_prefix(key)?;
            let value = assignment.strip_prefix('=').or_else(|| {
                assignment
                    .strip_prefix(char::is_whitespace)?
                    .trim_start()
                    .strip_prefix("DEFAULT=")
            })?;
            locale_region(value.split_whitespace().next()?.trim_matches(['"', '\'']))
        })
    })
}

fn process_region(read: impl Fn(&str) -> Option<String>) -> Option<&'static str> {
    ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .find_map(|key| locale_region(&read(key)?))
}

fn locale_region(raw: &str) -> Option<&'static str> {
    let tag = raw.split(['.', '@']).next()?.replace('_', "-");
    let locale = tag.parse::<icu_locale_core::Locale>().ok()?;
    parse_region(locale.id.region?.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_prefer_time_and_preserve_the_actual_country() {
        assert_eq!(
            settings_region("LC_TIME=\"es_MX.UTF-8\"\nLANG=en_US.UTF-8"),
            Some("MX")
        );
        assert_eq!(
            settings_region("# LC_TIME=ar_EG\nLC_TIMEDEFAULT=ar_EG\nLANG='en_US.UTF-8'"),
            Some("US")
        );
        assert_eq!(settings_region("LC_TIME DEFAULT=ar_EG.UTF-8"), Some("EG"));
        assert_eq!(
            settings_region("LC_MESSAGES=ar_EG\nLANG=$(echo en_US)"),
            None
        );
    }

    #[test]
    fn only_an_explicit_date_region_suggests_a_country() {
        for raw in [
            "",
            "C",
            "C.UTF-8",
            "POSIX",
            "en",
            "es-419",
            "en_ZZ",
            "en-u-ca-gregory",
        ] {
            assert_eq!(locale_region(raw), None, "{raw}");
        }
        assert_eq!(locale_region("zh_Hant_TW.UTF-8@calendar"), Some("TW"));
        let resolve = |all: &str, time: &str| {
            process_region(|key| {
                Some(
                    match key {
                        "LC_ALL" => all,
                        "LC_TIME" => time,
                        "LANG" => "en_US.UTF-8",
                        _ => unreachable!(),
                    }
                    .to_owned(),
                )
            })
        };
        assert_eq!(resolve("ar-EG", "es-MX"), Some("EG"));
        assert_eq!(resolve("C", "es-MX"), Some("MX"));
        assert_eq!(resolve("", "en"), Some("US"));
    }
}
