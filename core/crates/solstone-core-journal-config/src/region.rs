// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A journal's week follows its country, independently of the display language.

use std::path::Path;

use jiff::civil::Weekday;
use serde_json::{Map, Value};

use crate::{ConfigLoadError, read_journal_config};

pub const IDENTITY_REGION_KEY: &str = "region";

/// ISO 3166-1 alpha-2 and CLDR's XK. Territories without a firstDay entry
/// inherit the world rule and remain selectable.
pub const REGIONS: &[&str] = &[
    "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AO", "AQ", "AR", "AS", "AT", "AU", "AW", "AX", "AZ",
    "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BL", "BM", "BN", "BO", "BQ", "BR", "BS",
    "BT", "BV", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK", "CL", "CM", "CN",
    "CO", "CR", "CU", "CV", "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EC", "EE",
    "EG", "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR", "GA", "GB", "GD", "GE", "GF",
    "GG", "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GS", "GT", "GU", "GW", "GY", "HK", "HM",
    "HN", "HR", "HT", "HU", "ID", "IE", "IL", "IM", "IN", "IO", "IQ", "IR", "IS", "IT", "JE", "JM",
    "JO", "JP", "KE", "KG", "KH", "KI", "KM", "KN", "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC",
    "LI", "LK", "LR", "LS", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "ME", "MF", "MG", "MH", "MK",
    "ML", "MM", "MN", "MO", "MP", "MQ", "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA",
    "NC", "NE", "NF", "NG", "NI", "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG",
    "PH", "PK", "PL", "PM", "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW",
    "SA", "SB", "SC", "SD", "SE", "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS",
    "ST", "SV", "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO",
    "TR", "TT", "TV", "TW", "TZ", "UA", "UG", "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI",
    "VN", "VU", "WF", "WS", "XK", "YE", "YT", "ZA", "ZM", "ZW",
];

/// Normalize an explicit country code without inferring one from a language.
pub fn parse_region(raw: &str) -> Option<&'static str> {
    let code = raw.trim();
    REGIONS
        .iter()
        .copied()
        .find(|r| r.eq_ignore_ascii_case(code))
}

/// Only an explicit choice belongs in settings.
pub fn configured_region_from_config(config: &Map<String, Value>) -> Option<&'static str> {
    parse_region(config.get("identity")?.get(IDENTITY_REGION_KEY)?.as_str()?)
}

/// Unicode CLDR 49.0.0, cldr-core/supplemental/weekData.json, firstDay.
/// Standard territory entries only. 001 (world) is Monday.
/// Copyright © Unicode, Inc. See licenses/Unicode-3.0.txt.
pub fn week_start_for_region(region: &str) -> Weekday {
    match region {
        "MV" => Weekday::Friday,
        "AF" | "BH" | "DJ" | "DZ" | "EG" | "IQ" | "IR" | "JO" | "KW" | "LY" | "OM" | "QA"
        | "SD" | "SY" => Weekday::Saturday,
        "AG" | "AS" | "BD" | "BR" | "BS" | "BT" | "BW" | "BZ" | "CA" | "CO" | "DM" | "DO"
        | "ET" | "GT" | "GU" | "HK" | "HN" | "ID" | "IL" | "IN" | "IS" | "JM" | "JP" | "KE"
        | "KH" | "KR" | "LA" | "MH" | "MM" | "MO" | "MT" | "MX" | "MZ" | "NI" | "NP" | "PA"
        | "PE" | "PH" | "PK" | "PR" | "PT" | "PY" | "SA" | "SG" | "SV" | "TH" | "TT" | "TW"
        | "UM" | "US" | "VE" | "VI" | "WS" | "YE" | "ZA" | "ZW" => Weekday::Sunday,
        _ => Weekday::Monday,
    }
}

/// For rendering. Writers should use the strict read before publishing a page.
pub fn owner_week_start(journal: &Path) -> Weekday {
    read_owner_week_start(journal).unwrap_or_else(|err| {
        log::warn!("Cannot read journal country, using the device week for display: {err:?}");
        week_start_for_region(host_region().unwrap_or_default())
    })
}

/// Missing settings permit a suggestion. Unreadable settings may hide a choice.
pub fn read_owner_week_start(journal: &Path) -> Result<Weekday, ConfigLoadError> {
    read_week_start(journal, host_region)
}

fn read_week_start(
    journal: &Path,
    host: impl FnOnce() -> Option<&'static str>,
) -> Result<Weekday, ConfigLoadError> {
    let region = read_journal_config(journal)?
        .config
        .as_ref()
        .and_then(configured_region_from_config)
        .or_else(host);
    Ok(week_start_for_region(region.unwrap_or_default()))
}

/// Windows Settings > Country or region, independent of the UI language.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn host_region() -> Option<&'static str> {
    use windows_sys::Win32::Globalization::GetUserDefaultGeoName;

    let mut name = [0u16; 4];
    // SAFETY: the writable buffer holds the specified number of UTF-16 units.
    if unsafe { GetUserDefaultGeoName(name.as_mut_ptr(), name.len() as i32) } == 0 {
        return None;
    }
    let end = name.iter().position(|&unit| unit == 0)?;
    parse_region(&String::from_utf16(&name[..end]).ok()?)
}

/// The user's current regional preference, independent of AppleLanguages.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn host_region() -> Option<&'static str> {
    use core_foundation_sys::base::{CFGetTypeID, CFRelease};
    use core_foundation_sys::locale::{
        CFLocaleCopyCurrent, CFLocaleGetValue, kCFLocaleCountryCode,
    };
    use core_foundation_sys::string::{
        CFStringGetCString, CFStringGetTypeID, kCFStringEncodingASCII,
    };

    let mut code = [0u8; 3];
    // SAFETY: CopyCurrent gives us a retained locale. The borrowed value is
    // type-checked and copied into a bounded buffer before releasing it.
    let copied = unsafe {
        let locale = CFLocaleCopyCurrent();
        if locale.is_null() {
            return None;
        }
        let value = CFLocaleGetValue(locale, kCFLocaleCountryCode);
        let ok = !value.is_null()
            && CFGetTypeID(value) == CFStringGetTypeID()
            && CFStringGetCString(
                value.cast(),
                code.as_mut_ptr().cast(),
                code.len() as isize,
                kCFStringEncodingASCII,
            ) != 0;
        CFRelease(locale.cast());
        ok
    };
    if !copied {
        return None;
    }
    parse_region(std::str::from_utf8(&code[..2]).ok()?)
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub fn host_region() -> Option<&'static str> {
    None
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::host_region;
#[cfg(target_os = "linux")]
pub(crate) use linux::linux_locale_languages;

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn country_choices_and_week_rules_are_independent_of_language() {
        use Weekday::*;
        for (code, day) in [
            ("US", Sunday),
            ("SA", Sunday),
            ("IL", Sunday),
            ("MX", Sunday),
            ("EG", Saturday),
            ("IR", Saturday),
            ("MV", Friday),
            ("GB", Monday),
            ("ES", Monday),
            ("AE", Monday),
            ("XK", Monday),
            ("AQ", Monday),
        ] {
            assert_eq!(parse_region(code), Some(code));
            assert_eq!(week_start_for_region(code), day);
        }
        assert_eq!(parse_region(" mx "), Some("MX"));
        for unknown in ["", "001", "419", "ZZ", "en-US", "USA"] {
            assert_eq!(parse_region(unknown), None);
            assert_eq!(week_start_for_region(unknown), Monday);
        }
    }

    #[test]
    fn upgrades_use_a_suggestion_without_saving_it() {
        let journal = TempDir::new();
        let root = journal.path();
        let path = root.join("config/journal.json");
        let suggested = |region| read_week_start(root, || region).unwrap();
        assert_eq!(suggested(Some("US")), Weekday::Sunday);
        assert!(!path.exists());
        fs::create_dir(root.join("config")).unwrap();
        for identity in [
            json!({"language":"es-419","timezone":"America/Denver"}),
            json!({"region":"ZZ"}),
            json!({"region":123}),
        ] {
            let original = json!({"identity":identity}).to_string();
            fs::write(&path, &original).unwrap();
            assert_eq!(suggested(Some("US")), Weekday::Sunday);
            assert_eq!(suggested(Some("EG")), Weekday::Saturday);
            assert_eq!(suggested(None), Weekday::Monday);
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
        }
    }

    #[test]
    fn reread_the_choice_and_distinguish_reset_from_broken_settings() {
        let journal = TempDir::new();
        let root = journal.path();
        fs::create_dir(root.join("config")).unwrap();
        let path = root.join("config/journal.json");
        for (region, day) in [
            ("US", Weekday::Sunday),
            ("EG", Weekday::Saturday),
            ("ES", Weekday::Monday),
            ("MV", Weekday::Friday),
            ("US", Weekday::Sunday),
        ] {
            fs::write(&path, json!({"identity":{"region":region}}).to_string()).unwrap();
            assert_eq!(owner_week_start(root), day);
            assert_eq!(
                read_week_start(root, || panic!("host should not be consulted")).unwrap(),
                day
            );
        }
        fs::write(&path, "{}").unwrap();
        assert_eq!(
            read_week_start(root, || Some("EG")).unwrap(),
            Weekday::Saturday
        );
        fs::write(&path, "{").unwrap();
        assert!(matches!(
            read_owner_week_start(root),
            Err(ConfigLoadError::Corrupt { .. })
        ));
    }
}
