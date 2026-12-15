// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{OFF, StartupResult, install};
use std::{collections::BTreeMap, ffi::OsString};

pub(in crate::door) fn inherited(
    env: impl Fn(&str) -> Option<OsString>,
) -> StartupResult<install::GuardFields> {
    let mut fields = BTreeMap::new();
    for key in [
        "SOLSTONE_INSTALLATION_NAMESPACE",
        "SOLSTONE_INSTALLATION_ID",
        "SOLSTONE_INSTALLATION_GENERATION",
        "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
    ] {
        fields.insert(
            key.into(),
            env(key).ok_or(OFF)?.into_string().map_err(|_| OFF)?,
        );
    }
    install::parse_service_guard_environment(&fields)
        .ok()
        .flatten()
        .ok_or(OFF)
}

pub(in crate::door) fn jid(value: &str) -> StartupResult<[u8; 16]> {
    let hex = value.replace('-', "");
    if !hex.is_ascii() || hex.len() != 32 {
        return Err(OFF);
    }
    let mut out = [0; 16];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| OFF)?;
    }
    Ok(out)
}
