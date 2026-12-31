// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A read-only Home Assistant source. Only selected state changes become journal files.
mod discovery;
mod login;
mod moments;
mod network;
mod store;
mod sync;

pub use login::{Preview, SignIn};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
pub use store::{configured, disconnect, pause, status};
pub use sync::sync;

pub(crate) use store::trash;
pub(crate) const PREFIX: &str = "import.home-assistant.";
const FILE: &str = "home_transcript.md";
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Address,
    Trust,
    Changed,
    Offline,
    Unsupported,
    Response,
    History,
    StoreUnavailable,
    Login,
    Cancelled,
    Selection,
    Date,
    Storage,
    Busy,
    Large,
}
impl Error {
    pub fn code(self) -> &'static str {
        match self {
            Self::Address => "address",
            Self::Trust => "trust",
            Self::Changed => "changed",
            Self::Offline => "offline",
            Self::Unsupported => "unsupported",
            Self::Response => "response",
            Self::History => "history",
            Self::StoreUnavailable => "sign_in_store_unavailable",
            Self::Login => "login",
            Self::Cancelled => "cancelled",
            Self::Date => "date",
            Self::Selection => "selection",
            Self::Storage => "storage",
            Self::Busy => "busy",
            Self::Large => "large",
        }
    }
}
impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}
fn digest(v: &str) -> String {
    format!("{:x}", Sha256::digest(v.as_bytes()))
}
fn field<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}
fn now() -> i64 {
    jiff::Timestamp::now().as_microsecond()
}
fn stamp(t: i64) -> Result<String> {
    Ok(jiff::Timestamp::from_microsecond(t)
        .map_err(|_| Error::Response)?
        .to_string())
}
fn micros(s: &str) -> Result<i64> {
    Ok(solstone_core_time::parse_rfc3339(s)
        .map_err(|_| Error::Response)?
        .timestamp()
        .as_microsecond())
}
