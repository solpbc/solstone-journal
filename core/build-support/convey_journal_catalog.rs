// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Split the generated classic journal-window catalog script into a shared
// runtime (`/static/journal-catalog.js`) and one ASCII catalog script per
// packaged locale (`/static/journal-catalog/<locale>.js`). Included by both
// the shell's build script and its unit tests so both enforce the exact same
// fail-closed grammar.

#[allow(dead_code)]
pub const JOURNAL_CATALOG_RUNTIME: &str = "/static/journal-catalog.js";
#[allow(dead_code)]
pub const JOURNAL_CATALOG_ENGLISH: &str = "/static/journal-catalog/en-US.js";

#[allow(dead_code)]
pub fn journal_catalog_locale_route(locale: &str) -> String {
    format!("/static/journal-catalog/{locale}.js")
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitJournalCatalog {
    pub runtime_js: String,
    pub locales: std::collections::BTreeMap<String, String>,
}

const CATALOGS_OPEN: &str = "\nconst CATALOGS = {\n";
const CATALOGS_CLOSE: &str = "\n};\n";
const RUNTIME_CATALOGS_DECL: &str = "\nconst CATALOGS = ((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))[\"journal-window\"] ??= Object.create(null));\n";

fn is_valid_catalog_locale(locale: &str) -> bool {
    !locale.is_empty()
        && locale
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// Split `i18n/generated/window/classic/journal-window/api.js` into the shared
/// runtime and one per-locale script for each expected packaged locale.
#[allow(dead_code)]
pub fn split_journal_catalog(
    source: &str,
    expected_locales: &[&str],
) -> Result<SplitJournalCatalog, String> {
    if !source.is_ascii() {
        return Err("journal catalog api.js must be strictly ASCII".to_owned());
    }
    let open_start = source
        .find(CATALOGS_OPEN)
        .ok_or_else(|| "journal catalog api.js is missing `const CATALOGS = {`".to_owned())?;
    let body_start = open_start + CATALOGS_OPEN.len();
    if source[body_start..].contains(CATALOGS_OPEN) {
        return Err("journal catalog api.js has multiple `const CATALOGS = {` blocks".to_owned());
    }
    let rel_close = source[body_start..]
        .find(CATALOGS_CLOSE)
        .ok_or_else(|| "journal catalog api.js is missing closing `};` for CATALOGS".to_owned())?;
    let body = &source[body_start..body_start + rel_close];
    if body.is_empty() {
        return Err("journal catalog api.js has an empty CATALOGS block".to_owned());
    }

    let mut locales = std::collections::BTreeMap::new();
    for (index, line) in body.split('\n').enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("/*") {
            return Err(format!(
                "CATALOGS entry line {line_no} is blank or a comment"
            ));
        }
        let entry = trimmed.strip_suffix(',').unwrap_or(trimmed);
        let (key_raw, val_raw) = entry
            .split_once(':')
            .ok_or_else(|| format!("CATALOGS entry line {line_no} is missing `:` separator"))?;
        let key_raw = key_raw.trim();
        let val_raw = val_raw.trim();
        let locale: String = serde_json::from_str(key_raw).map_err(|error| {
            format!("CATALOGS entry line {line_no} has invalid JSON locale key: {error}")
        })?;
        if !is_valid_catalog_locale(&locale) {
            return Err(format!(
                "CATALOGS entry line {line_no} has invalid locale tag {locale:?}"
            ));
        }
        let _: String = serde_json::from_str(val_raw).map_err(|error| {
            format!(
                "CATALOGS entry line {line_no} ({locale}) has invalid JSON string payload: {error}"
            )
        })?;
        let key_json =
            serde_json::to_string(&locale).expect("validated ASCII locale serializes as JSON");
        let locale_js = format!(
            "((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))[\"journal-window\"] ??= Object.create(null))[{key_json}] = {val_raw};\n"
        );
        if !locale_js.is_ascii() {
            return Err(format!(
                "generated catalog script for {locale} is not ASCII"
            ));
        }
        if locales.insert(locale.clone(), locale_js).is_some() {
            return Err(format!("CATALOGS repeats locale {locale:?}"));
        }
    }

    let expected: std::collections::BTreeSet<&str> = expected_locales.iter().copied().collect();
    let actual: std::collections::BTreeSet<&str> = locales.keys().map(String::as_str).collect();
    if actual != expected {
        let missing: Vec<&str> = expected.difference(&actual).copied().collect();
        let extra: Vec<&str> = actual.difference(&expected).copied().collect();
        return Err(format!(
            "CATALOGS locales do not match packaged Rust locales (missing: {missing:?}, extra: {extra:?})"
        ));
    }

    let before = &source[..open_start];
    let after = &source[body_start + rel_close + CATALOGS_CLOSE.len()..];
    let runtime_js = format!("{before}{RUNTIME_CATALOGS_DECL}{after}");
    if !runtime_js.is_ascii() {
        return Err("generated journal-catalog.js runtime is not ASCII".to_owned());
    }

    Ok(SplitJournalCatalog {
        runtime_js,
        locales,
    })
}
