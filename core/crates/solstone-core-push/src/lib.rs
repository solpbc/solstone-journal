// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Linked-device push registration routes, durable registry, notification sealing, and test delivery.
//!
//! This crate records linked-device push registrations, seals notification
//! envelopes, and executes push test deliveries to registered devices
//! through the hosted relay (for iOS) or direct Web Push (for Android).

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

pub mod access_highlight;
mod capability;
mod delivery;
mod endpoint;
pub mod envelope;
mod history;
mod model;
pub mod owner_notice;
mod pause;
mod relay;
mod router;
mod store;
#[cfg(test)]
mod test_log;
#[cfg(test)]
mod test_support;
mod vapid;
mod web_push;
pub mod weekly;

pub use history::{
    DescribeEpisode, QuietMemory, current_describe_episodes, has_target,
    notification_listener_count, notifications_changed, notifications_changed_after,
    remember_quiet, sync_external_change, valid_hex_id, withdraw_describe_episodes,
};
pub use router::api_router;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use store::revoke_cid_registrations;
pub use store::{PushStoreError, remove_cid_registrations};

/// Single default-off build decision tying exact `/app/notifications/{id}` sealed opens
/// and the `/api/notifications/changes` `sealed_notice_links` advertisement together.
pub(crate) const SEALED_NOTICE_LINKS: bool = cfg!(feature = "sealed-notice-links");

/// Choose the sealed `open` path for a committed history occurrence.
pub(crate) fn sealed_open_for_occurrence(id: &str, legacy_open: Option<String>) -> Option<String> {
    sealed_open_for_occurrence_with(id, legacy_open, SEALED_NOTICE_LINKS)
}

pub(crate) fn sealed_open_for_occurrence_with(
    id: &str,
    legacy_open: Option<String>,
    enabled: bool,
) -> Option<String> {
    if !enabled {
        return legacy_open;
    }
    if history::valid_hex_id(id) {
        Some(format!("/app/notifications/{id}"))
    } else {
        // Never emit a legacy path while `/changes` advertises matching sealed IDs.
        log::warn!("skipping legacy sealed open for non-hex notification id");
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_open_switch_and_invalid_id_fail_closed() {
        assert_eq!(SEALED_NOTICE_LINKS, cfg!(feature = "sealed-notice-links"));
        let id = "0123456789abcdef0123456789abcdef";
        let legacy = Some("/app/network".to_owned());
        assert_eq!(
            sealed_open_for_occurrence_with(id, legacy.clone(), false),
            legacy
        );
        assert_eq!(
            sealed_open_for_occurrence_with(id, legacy.clone(), true),
            Some(format!("/app/notifications/{id}"))
        );
        assert_eq!(
            sealed_open_for_occurrence_with(id, None, true),
            Some(format!("/app/notifications/{id}"))
        );
        for invalid in [
            "",
            "disk_low:journal",
            "0123456789ABCDEF0123456789ABCDEF",
            "0123456789abcdef",
        ] {
            assert_eq!(
                sealed_open_for_occurrence_with(invalid, legacy.clone(), true),
                None
            );
        }
    }
}
