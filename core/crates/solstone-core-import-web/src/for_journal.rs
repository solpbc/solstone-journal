// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What adds a file can say which journal it is for, in `for_journal`. The
//! journal at an address can change while a page is open, and a browser can send
//! a request a second time by itself, so a journal that isn't the one named says
//! no before it keeps or looks up anything. A request that names none is taken as
//! it always was: other apps and older pages send none.
//!
//! The name goes in the body only. It is the owner's lasting identity, so it is
//! in no address, header, reply or log line.

use std::path::Path;

use axum::extract::Multipart;
use axum::extract::multipart::Field;
use axum::response::Response;
use serde_json::Value;
use solstone_core_journal_io::JournalRoot;
use solstone_core_sol_link::committed::answering_name;

use crate::http::error;
use crate::mobile_import_contract::ImportReasonCode;
use crate::multipart;

pub(crate) const FIELD: &str = "for_journal";

fn is_named(root: &Path, name: &str) -> bool {
    JournalRoot::open(root).is_ok_and(|root| answering_name(&root) == name)
}

/// The refusal, when this JSON request is for another journal. Any value that
/// can't be a name is refused too.
pub(crate) fn refused(root: &Path, data: &Value) -> Option<Response> {
    let named = data.get(FIELD)?;
    let here = named.as_str().is_some_and(|name| is_named(root, name));
    (!here).then(refusal)
}

/// The same for a form's own field.
pub(crate) async fn is_here(root: &Path, field: Field<'_>) -> bool {
    match multipart::bounded(field).await.map(String::from_utf8) {
        Ok(Ok(name)) => is_named(root, &name),
        _ => false,
    }
}

/// Reads what is left of a form and keeps none of it, then refuses. An answer
/// ahead of the body closes the connection under it. The page then sees a cut
/// and no answer, and a browser may send the whole request again.
pub(crate) async fn refuse_rest(mut form: Multipart) -> Response {
    while let Ok(Some(mut field)) = form.next_field().await {
        while let Ok(Some(_)) = field.chunk().await {}
    }
    refusal()
}

fn refusal() -> Response {
    let code = ImportReasonCode::AnotherJournal;
    error(
        code.status(),
        "journal.window.import.window.explanation.failed.to.save.import",
        code.as_wire(),
        "the request is for another journal".to_owned(),
        None,
    )
}
