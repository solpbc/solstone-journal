// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether the owner still has their recovery key. They type it on any of their
//! devices, all of it once and two groups of it later on. That it opens what was
//! sealed is something the journal finds out by itself, at every check.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::response::Response;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_backup::{
    BackupError, KEY_GROUPS, KeyAnswer, KeyAsk, KeyTestRefusal, recovery_key_ask,
    recovery_key_test, try_recovery_key,
};
use solstone_core_journal_config::TimeZone;

use crate::Archive;
use crate::answer::{Answer, No, body, read};
use crate::bundles::day;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyState {
    #[default]
    None,
    Untested,
    Tested,
    /// It's time for the next test.
    Due,
    /// It has been for 90 days.
    Overdue,
}

/// How the recovery key stands. All days are the owner's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Key {
    pub(crate) state: KeyState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tested: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) due: Option<String>,
    /// From then on nothing counts until it's done.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) stops: Option<String>,
    /// There's one, and its owner never said that they have it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) unconfirmed: bool,
    /// It was on a screen just before it was tested, so that says little yet.
    #[serde(skip)]
    pub(crate) is_to_be_done_again: bool,
}

impl Key {
    pub(crate) fn of(archive: &Archive, now: Timestamp, zone: &TimeZone) -> Answer<Self> {
        if !archive.workspace().has_a_key()? {
            return Ok(Self {
                unconfirmed: archive.tools.recovery.key()?.is_some(),
                ..Self::default()
            });
        }
        let Some(test) = recovery_key_test(&archive.journal).map_err(unreadable)? else {
            return Ok(Self {
                state: KeyState::Untested,
                ..Self::default()
            });
        };
        let now = now.as_second();
        let state = match test.holds(now) {
            true => KeyState::Tested,
            false if now < test.stops => KeyState::Due,
            false => KeyState::Overdue,
        };
        let day_of = |second| Some(day(Timestamp::from_second(second).ok()?, zone));
        Ok(Self {
            state,
            tested: day_of(test.at),
            due: day_of(test.due),
            stops: day_of(test.stops),
            unconfirmed: false,
            is_to_be_done_again: test.was_on_screen,
        })
    }

    /// Nothing counts without a key that the owner has.
    pub(crate) fn counts(&self) -> bool {
        matches!(self.state, KeyState::Tested | KeyState::Due)
    }
}

/// Its own words can have the path.
pub(crate) fn unreadable(_: BackupError) -> No {
    std::io::Error::from(std::io::ErrorKind::InvalidData).into()
}

pub(crate) fn refused(refusal: KeyTestRefusal) -> No {
    No::now(match refusal {
        KeyTestRefusal::NoKey => "no_recovery_key",
        KeyTestRefusal::NotAsked => "not_asked",
    })
}

fn now() -> i64 {
    Timestamp::now().as_second()
}

pub(crate) async fn asks(State(archive): State<Arc<Archive>>) -> Response {
    read(archive, |archive| {
        let ask = recovery_key_ask(&archive.journal, now()).map_err(unreadable)?;
        Ok(match ask.map_err(refused)? {
            KeyAsk::All => json!({"ask": "all"}),
            KeyAsk::Groups(groups) => {
                json!({"ask": "groups", "groups": groups, "of": KEY_GROUPS})
            }
        })
    })
    .await
}

/// All of it, or groups of it by their numbers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Typed {
    key: Option<String>,
    groups: Option<BTreeMap<u8, String>>,
}

pub(crate) async fn tries(State(archive): State<Arc<Archive>>, given: Bytes) -> Response {
    read(archive, move |archive| -> Answer<Value> {
        let typed = match body(&given)? {
            Typed {
                key: Some(key),
                groups: None,
            } => KeyAnswer::All(key),
            Typed {
                key: None,
                groups: Some(groups),
            } => KeyAnswer::Groups(groups),
            _ => return Err(No::wrong()),
        };
        let tried = try_recovery_key(&archive.journal, &typed, now()).map_err(unreadable)?;
        Ok(json!({"right": tried.map_err(refused)?}))
    })
    .await
}
