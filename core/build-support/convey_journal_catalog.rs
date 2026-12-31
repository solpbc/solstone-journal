// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[allow(dead_code)]
pub const JOURNAL_CATALOG_RUNTIME: &str = "/static/journal-catalog.js";
#[allow(dead_code)]
pub const JOURNAL_CATALOG_ENGLISH: &str = "/static/journal-catalog/en-US.js";

#[allow(dead_code)]
pub fn journal_catalog_locale_route(locale: &str) -> String {
    format!("/static/journal-catalog/{locale}.js")
}

#[allow(dead_code)]
pub fn catalog_resource(tag: &str, script: &str) -> Result<String, String> {
    let prefix = format!(
        r#"((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))["journal-window"] ??= Object.create(null))["{tag}"] = "#
    );
    let value = script
        .strip_prefix(&prefix)
        .and_then(|s| s.strip_suffix(";\n"))
        .filter(|s| s.is_ascii())
        .ok_or_else(|| format!("invalid catalog script for {tag}"))?;
    serde_json::from_str(value).map_err(|e| format!("invalid catalog text for {tag}: {e}"))
}
