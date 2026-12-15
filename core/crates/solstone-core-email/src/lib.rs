// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Email source: structurally read-only IMAP4rev1/rev2 client (Gmail and
//! general IMAP), regenerable multi-folder header cache, deterministic
//! selection with versioned re-reach, two-signal quote/signature/forward
//! extraction, and selective sync into
//! `chronicle/<day>/import.email/<key>/conversation_transcript.jsonl`.

#![forbid(unsafe_code)]

pub mod attachment_parts;
pub mod attachment_sync;
pub mod cache;
pub mod choice;
pub mod discovery;
pub mod error;
pub mod extract;
pub mod folders;
pub mod gmail;
pub mod gmail_sign_in;
pub mod headers;
pub mod html;
pub mod imap;
pub mod microsoft;
pub mod microsoft_sign_in;
pub mod model;
pub mod oauth;
pub mod reconcile;
pub mod select;
pub mod sign_in;
pub mod store;
pub mod sync;
pub mod text;
mod tls;

#[cfg(test)]
mod tests;
