// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Social memory: an owner's journal shares an activity with the people in
//! their life as a record in an atproto space on the owner's own host, keeps
//! the shared copy in step with the activity, and removes it on unshare. A
//! receiving journal keeps what others shared with it apart from its own
//! memories, marked shared and attributed to whoever shared it.
//!
//! Every network hop goes between the journal and atproto hosts: the owner's
//! own PDS, the sharer's PDS and the identity directory. The OAuth client is
//! the loopback form, so signing in fetches no client document from anywhere.
//!
//! The record and space-type names are provisional until the lexicon is
//! published.

#[cfg(feature = "dev-command")]
mod archive;
#[cfg(feature = "dev-command")]
pub mod cli;
pub mod credential;
pub mod dns;
pub mod experience;
#[cfg(feature = "dev-command")]
pub mod links;
#[cfg(feature = "dev-command")]
mod mac;
#[cfg(feature = "dev-command")]
mod photo;
pub mod received;
pub mod record;
mod record_content;
#[cfg(feature = "dev-command")]
mod review;
#[cfg(feature = "rig")]
pub mod rig;
#[cfg(feature = "dev-command")]
pub mod shares;
pub mod space;
pub mod store;
#[cfg(feature = "dev-command")]
pub mod sync;

/// The activity record's collection.
pub const ACTIVITY_COLLECTION: &str = "app.solstone.memory.activity";

/// The space type the journal creates for a share.
pub const SPACE_TYPE: &str = "app.solstone.memory.space";

/// The OAuth scope the journal requests: the atproto base scope; managing
/// spaces it is the authority for and writing activity records into them;
/// and reading spaces others have added this account to.
///
/// Both space permissions name the space type as `*`: a concrete type is
/// resolved against its published declaration when the owner signs in, and
/// the type is not published yet.
pub fn sign_in_scope() -> String {
    format!(
        "atproto space:*?collection={ACTIVITY_COLLECTION}&manage=create&manage=update&manage=delete space:*?authority=*&action=read"
    )
}

/// The collections and space type used for sharing experiences.
pub const EXPERIENCE_COLLECTION: &str = "app.solstone.memory.experience";
pub const ABOUT_COLLECTION: &str = "app.solstone.memory.about";
pub const EXPERIENCE_SPACE_TYPE: &str = "app.solstone.memory.shared";

/// Hosted ATProto OAuth client metadata document and published permission set.
pub const HOSTED_CLIENT_ID: &str = "https://solstone.app/oauth-client-metadata.json";
pub const AUTH_SOCIAL_PERMISSION_SET: &str = "app.solstone.authSocial";

pub const AUTH_GROUPS_PERMISSION_SET: &str = "org.atgrp.authParticipate";
pub const ATGRP_POLICY_TYPE: &str = "org.atgrp.policy";
pub const LABEL_COLLECTION: &str = "com.atproto.label.record";
pub const ATGRP_META_SPACE_TYPE: &str = "org.atgrp.meta";
pub const ATGRP_MEMBERS_SPACE_TYPE: &str = "org.atgrp.members";
pub const ATGRP_INBOX_SPACE_TYPE: &str = "org.atgrp.inbox";
pub const ATGRP_ABOUT_COLLECTION: &str = "org.atgrp.about";
pub const ATGRP_CONFIG_COLLECTION: &str = "org.atgrp.config";
pub const ATGRP_ROLE_COLLECTION: &str = "org.atgrp.role";
pub const ATGRP_MEMBERSHIP_COLLECTION: &str = "org.atgrp.membership";
pub const ATGRP_CONFIRMATION_COLLECTION: &str = "org.atgrp.confirmation";
pub const ATGRP_SPACE_COLLECTION: &str = "org.atgrp.space";
pub const ATGRP_INVITE_COLLECTION: &str = "org.atgrp.invite";

/// Permissions requested by the hosted dashboard client (`HOSTED_CLIENT_ID`).
pub fn experience_sign_in_scope() -> String {
    format!(
        "atproto include:{AUTH_SOCIAL_PERMISSION_SET} include:{AUTH_GROUPS_PERMISSION_SET} blob:image/*"
    )
}

/// Wildcard scope used only against local rehearsal rigs (the `rig` feature)
/// that do not resolve public `_lexicon` DNS records or hosted client metadata.
pub fn experience_loopback_scope() -> String {
    format!(
        "atproto space:*?collection={EXPERIENCE_COLLECTION}&collection={ABOUT_COLLECTION}&manage=create&manage=update&manage=delete space:*?authority=*&action=read space:*?authority=*&collection={EXPERIENCE_COLLECTION} blob:image/*"
    )
}

#[cfg(test)]
mod another_person_tests;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scope_names_no_concrete_space_type() {
        let scope = sign_in_scope();
        assert!(scope.split_whitespace().any(|s| s == "atproto"));
        for space in scope.split_whitespace().filter(|s| s.starts_with("space:")) {
            assert!(space.starts_with("space:*?"), "{space}");
        }
    }

    #[test]
    fn experience_scope_uses_published_permission_set() {
        assert_eq!(
            experience_sign_in_scope(),
            "atproto include:app.solstone.authSocial include:org.atgrp.authParticipate blob:image/*"
        );
    }

    #[test]
    fn received_memories_are_offered_to_no_reader() {
        use solstone_core_format::content::{IndexDisposition, OfferedTo, file_spec};
        for path in [
            "social/received/0123abcd/3lb2abcdefg22.json",
            "social/received/0123abcd/space.json",
            "social/received/0123abcd/writers/abcdef0123/3n2wamhgx6k2n.json",
            "social/sent/shares.json",
        ] {
            let spec = file_spec(path).expect("social paths are registered");
            assert_eq!(spec.pattern, "social/**", "{path}");
            assert_eq!(spec.offered_to, OfferedTo::NONE, "{path}");
            assert_eq!(spec.disposition, IndexDisposition::Excluded, "{path}");
        }
    }
}
