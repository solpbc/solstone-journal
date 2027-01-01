// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::env;
use std::path::{Path, PathBuf};

use super::parse_region;

/// The user service and a terminal can inherit different locales. Prefer
/// persistent choices shared across launches, then the process date locale.
pub fn host_region() -> Option<&'static str> {
    settings_files()
        .iter()
        .find_map(|path| settings_region(&read_settings(path)?))
        .or_else(|| process_region(|key| env::var(key).ok()))
}

/// Every language these settings name. All of them count, so their order only breaks ties.
pub(crate) fn linux_locale_languages() -> Vec<String> {
    let mut languages = process_languages(|key| env::var(key).ok());
    for path in settings_files() {
        languages.extend(settings_languages(
            &read_settings(&path).unwrap_or_default(),
        ));
    }
    languages
}

fn settings_files() -> Vec<PathBuf> {
    let home = env::home_dir();
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home.as_ref().map(|path| path.join(".config")));
    [
        config.map(|dir| dir.join("locale.conf")),
        home.as_ref().map(|dir| dir.join(".i18n")),
        home.map(|dir| dir.join(".pam_environment")),
        Some(PathBuf::from("/etc/locale.conf")),
        Some(PathBuf::from("/etc/default/locale")),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn read_settings(path: &Path) -> Option<String> {
    let meta = path.metadata().ok()?;
    if !meta.is_file() || meta.len() > 64 * 1024 {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

fn settings_region(settings: &str) -> Option<&'static str> {
    ["LC_TIME", "LANG"]
        .into_iter()
        .find_map(|key| assigned(settings, key).find_map(locale_region))
}

/// The values a settings file gives `key`, last one first. Only literal assignments: shell and PAM
/// expressions are never evaluated.
fn assigned<'a>(settings: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> {
    settings.lines().rev().filter_map(move |line| {
        let assignment = line.trim().strip_prefix(key)?;
        let value = assignment.strip_prefix('=').or_else(|| {
            assignment
                .strip_prefix(char::is_whitespace)?
                .trim_start()
                .strip_prefix("DEFAULT=")
        })?;
        Some(value.split_whitespace().next()?.trim_matches(['"', '\'']))
    })
}

/// `LANGUAGE` lists several, separated by colons. The others name one.
const LANGUAGE_KEYS: [&str; 4] = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"];

fn settings_languages(settings: &str) -> Vec<String> {
    LANGUAGE_KEYS
        .into_iter()
        .filter_map(|key| assigned(settings, key).next())
        .flat_map(locale_languages)
        .collect()
}

fn process_languages(read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    LANGUAGE_KEYS
        .into_iter()
        .filter_map(read)
        .flat_map(|value| locale_languages(&value))
        .collect()
}

fn locale_languages(value: &str) -> Vec<String> {
    value
        .split(':')
        .filter_map(|name| name.split(['.', '@']).next())
        .filter(|name| !matches!(*name, "" | "C" | "POSIX") && !name.contains('$'))
        .map(|name| name.replace('_', "-"))
        .collect()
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
    fn locale_settings_name_their_languages() {
        assert_eq!(locale_languages("sv_SE.UTF-8"), ["sv-SE"]);
        assert_eq!(locale_languages("sv:en_US"), ["sv", "en-US"]);
        for none in ["", "C", "C.UTF-8", "POSIX", "$(locale)"] {
            assert!(locale_languages(none).is_empty(), "{none}");
        }
        assert_eq!(
            settings_languages("LANG=en_US.UTF-8\nLANG=cs_CZ.UTF-8\nLANGUAGE=\"sk:en\""),
            ["sk", "en", "cs-CZ"]
        );
        assert_eq!(
            process_languages(|key| (key == "LANG").then(|| "lv_LV.UTF-8".to_owned())),
            ["lv-LV"]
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
