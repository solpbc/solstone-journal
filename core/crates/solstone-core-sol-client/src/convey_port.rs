// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared `SOLSTONE_CONVEY_PORT` resolution for local CLI commands.

use crate::transport::UreqHttpTransport;

/// Default local port when `SOLSTONE_CONVEY_PORT` is unset.
pub const DEFAULT_CONVEY_PORT: i64 = 5015;
/// Environment variable overriding the local journal port.
pub const SOLSTONE_CONVEY_PORT_ENV: &str = "SOLSTONE_CONVEY_PORT";
/// Exit code used across CLI entry points for invalid configuration values (`EX_CONFIG`).
pub const EXIT_CONFIG: u8 = 78;

/// Resolved local transport target parsed from `SOLSTONE_CONVEY_PORT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedConveyPort {
    pub port: i64,
    pub explicit: bool,
}

impl ResolvedConveyPort {
    /// Open the standard local client transport (preferring the account socket unless an
    /// explicit TCP port was configured via `SOLSTONE_CONVEY_PORT`).
    #[must_use]
    pub fn transport(self) -> UreqHttpTransport {
        UreqHttpTransport::for_environment(self.port, self.explicit)
    }
}

/// Resolve `SOLSTONE_CONVEY_PORT` using a caller-supplied environment lookup.
///
/// Returns a localized owner-facing message on invalid values (caller exits with [`EXIT_CONFIG`]).
pub fn resolve_convey_port_with(
    lookup: impl FnOnce(&str) -> Option<String>,
    locale: &str,
) -> Result<ResolvedConveyPort, String> {
    match lookup(SOLSTONE_CONVEY_PORT_ENV) {
        None => Ok(ResolvedConveyPort {
            port: DEFAULT_CONVEY_PORT,
            explicit: false,
        }),
        Some(value) => match value.parse::<i64>() {
            Ok(port) if (1..=65535).contains(&port) => Ok(ResolvedConveyPort {
                port,
                explicit: true,
            }),
            _ => Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.client.port.invalid",
                &[],
            )),
        },
    }
}

/// Resolve `SOLSTONE_CONVEY_PORT` from the process environment.
pub fn resolve_convey_port(locale: &str) -> Result<ResolvedConveyPort, String> {
    resolve_convey_port_with(|key| std::env::var(key).ok(), locale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_5015_implicit_when_unset() {
        let resolved = resolve_convey_port_with(|_| None, solstone_core_cli_copy::ENGLISH)
            .expect("unset port should succeed");
        assert_eq!(
            resolved,
            ResolvedConveyPort {
                port: DEFAULT_CONVEY_PORT,
                explicit: false,
            }
        );
    }

    #[test]
    fn accepts_valid_explicit_port_bounds() {
        for raw in ["1", "5015", "8080", "65535"] {
            let resolved = resolve_convey_port_with(
                |key| {
                    assert_eq!(key, SOLSTONE_CONVEY_PORT_ENV);
                    Some(raw.to_owned())
                },
                solstone_core_cli_copy::ENGLISH,
            )
            .expect("valid port");
            assert_eq!(resolved.port, raw.parse::<i64>().expect("int"));
            assert!(resolved.explicit);
        }
    }

    #[test]
    fn rejects_invalid_ports_with_catalog_error() {
        for raw in ["", "0", "-1", "65536", "abc", "5015 "] {
            let err =
                resolve_convey_port_with(|_| Some(raw.to_owned()), solstone_core_cli_copy::ENGLISH)
                    .expect_err("invalid port must fail");
            assert!(!err.trim().is_empty(), "raw={raw:?}");
        }
    }
}
