// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How everything here answers. A no has a code and never a path or a file's
//! name, because what's refused can end up in a log.

use std::sync::Arc;

use axum::Json;
use axum::extract::{FromRequestParts, Path, Query};
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use solstone_core_bundles::WorkError;
use solstone_core_bundles_journal::JournalError;
use solstone_core_bundles_search::{SearchError, Why};

use crate::Archive;

pub(crate) type Answer<T> = Result<T, No>;

/// Why not.
#[derive(Debug)]
pub(crate) struct No {
    status: StatusCode,
    code: String,
    more: Map<String, Value>,
}

impl No {
    fn with_status(status: StatusCode, code: &str) -> Self {
        Self {
            status,
            code: code_of(code).to_owned(),
            more: Map::new(),
        }
    }

    /// It can't be done as things are.
    pub(crate) fn now(code: &str) -> Self {
        Self::with_status(StatusCode::CONFLICT, code)
    }

    /// The question makes no sense.
    pub(crate) fn wrong() -> Self {
        Self::with_status(StatusCode::BAD_REQUEST, "invalid_request")
    }

    pub(crate) fn missing(code: &str) -> Self {
        Self::with_status(StatusCode::NOT_FOUND, code)
    }

    pub(crate) fn and(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.more.insert(name.to_owned(), value.into());
        self
    }
}

/// The library's codes say what went wrong, and some of these say it in the
/// words of whoever picked a drive.
pub(crate) fn code_of(code: &str) -> &str {
    match code {
        "recovery_key_not_confirmed" => "no_recovery_key",
        "recovery_key_changing" => "key_changing",
        "place_on_journal_disk" => "journals_own",
        "place_disk_unknown" => "cant_tell",
        "place_not_ours" => "not_ours",
        "place_cant_be_checked" => "cant_be_checked",
        "place_not_there" | "drive_changed" => "drive_gone",
        code => code,
    }
}

impl From<WorkError> for No {
    fn from(error: WorkError) -> Self {
        let code = error.to_string();
        match error {
            WorkError::NoSuchBundle | WorkError::NoSuchPlace | WorkError::NoSuchFile => {
                Self::missing(&code)
            }
            WorkError::Workspace(error) if is_full(&error) => Self::now("no_room"),
            WorkError::Workspace(_) => Self::with_status(StatusCode::INTERNAL_SERVER_ERROR, &code),
            WorkError::NoRoom(free_up) => Self::now(&code).and("free_up", free_up),
            _ => Self::now(&code),
        }
    }
}

/// Not even what the owner wants can be written down.
fn is_full(error: &std::io::Error) -> bool {
    use std::io::ErrorKind::{QuotaExceeded, StorageFull};
    matches!(error.kind(), StorageFull | QuotaExceeded)
}

impl From<JournalError> for No {
    fn from(error: JournalError) -> Self {
        match error {
            JournalError::Work(error) => error.into(),
            error => Self::now(&error.to_string()),
        }
    }
}

impl From<SearchError> for No {
    fn from(error: SearchError) -> Self {
        let code = error.to_string();
        match error {
            SearchError::NoSuchBundle | SearchError::NoSuchFile | SearchError::NoPreview => {
                Self::missing(&code)
            }
            SearchError::NotSearched(why) => {
                let (code, free_up) = why_not(why);
                let no = Self::now(code);
                match free_up {
                    Some(free_up) => no.and("free_up", free_up),
                    None => no,
                }
            }
            SearchError::Stopped | SearchError::Failed(_) => {
                Self::with_status(StatusCode::INTERNAL_SERVER_ERROR, &code)
            }
        }
    }
}

impl From<std::io::Error> for No {
    fn from(error: std::io::Error) -> Self {
        WorkError::from(error).into()
    }
}

/// Why a bundle can't be searched, and the bytes that would help.
pub(crate) fn why_not(why: Why) -> (&'static str, Option<u64>) {
    match why {
        Why::NoRecord => ("damaged", None),
        Why::NoRoom { free_up } => ("no_room", Some(free_up)),
        Why::NotNow => ("not_now", None),
        Why::GettingReady => ("getting_ready", None),
    }
}

impl IntoResponse for No {
    fn into_response(self) -> Response {
        let mut body = self.more;
        body.insert("success".to_owned(), false.into());
        body.insert("reason_code".to_owned(), self.code.into());
        (self.status, Json(body)).into_response()
    }
}

/// Answers from the journal's records. Those are files, and reading them would
/// hold up everybody else.
pub(crate) async fn read<T: Serialize + Send + 'static>(
    archive: Arc<Archive>,
    read: impl FnOnce(&Arc<Archive>) -> Answer<T> + Send + 'static,
) -> Response {
    match tokio::task::spawn_blocking(move || read(&archive)).await {
        Ok(Ok(answer)) => Json(answer).into_response(),
        Ok(Err(no)) => no.into_response(),
        Err(_) => failed(),
    }
}

/// Writes something down, and has the work begin.
pub(crate) async fn act(
    archive: Arc<Archive>,
    act: impl FnOnce(&Arc<Archive>) -> Answer<Value> + Send + 'static,
) -> Response {
    let done = tokio::task::spawn_blocking(move || {
        let done = act(&archive)?;
        // Not everything takes work.
        if !archive.workspace().asks()?.is_empty() {
            (archive.tools.begin)();
        }
        Ok::<_, No>(done)
    });
    match done.await {
        Ok(Ok(answer)) => (StatusCode::ACCEPTED, Json(answer)).into_response(),
        Ok(Err(no)) => no.into_response(),
        Err(_) => failed(),
    }
}

pub(crate) fn failed() -> Response {
    No::with_status(StatusCode::INTERNAL_SERVER_ERROR, "failed").into_response()
}

/// What an action answers when there's nothing more to say.
pub(crate) fn done() -> Value {
    json!({"success": true})
}

/// What's named in a path. One that can't be a name is refused like any other
/// question that makes no sense.
pub(crate) struct Named<T>(pub(crate) T);

impl<S: Send + Sync, T: DeserializeOwned + Send> FromRequestParts<S> for Named<T> {
    type Rejection = No;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, No> {
        let named = Path::from_request_parts(parts, state).await;
        named
            .map(|Path(named)| Self(named))
            .map_err(|_| No::wrong())
    }
}

/// What's asked for after a path, and refused the same way.
pub(crate) struct Asked<T>(pub(crate) T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequestParts<S> for Asked<T> {
    type Rejection = No;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, No> {
        let asked = Query::try_from_uri(&parts.uri);
        asked
            .map(|Query(asked)| Self(asked))
            .map_err(|_| No::wrong())
    }
}

/// The body of a request. None at all is the same as an empty one.
pub(crate) fn body<T: DeserializeOwned>(bytes: &[u8]) -> Answer<T> {
    let bytes = match bytes.is_empty() {
        true => b"{}",
        false => bytes,
    };
    serde_json::from_slice(bytes).map_err(|_| No::wrong())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    /// The owner can make room, and can't do anything about the rest.
    #[test]
    fn a_full_disk_says_so() {
        for (kind, status, code) in [
            (ErrorKind::StorageFull, 409, "no_room"),
            (ErrorKind::QuotaExceeded, 409, "no_room"),
            (ErrorKind::PermissionDenied, 500, "workspace_failed"),
        ] {
            let no = No::from(Error::from(kind));
            assert_eq!((no.status.as_u16(), no.code.as_str()), (status, code));
        }
    }
}
