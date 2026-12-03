// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use axum::extract::multipart::{Field, MultipartError};
use axum::http::StatusCode;
use tempfile::{NamedTempFile, TempPath};
use tokio::io::AsyncWriteExt;

fn active_save_paths() -> &'static Mutex<HashSet<PathBuf>> {
    static ACTIVE: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(HashSet::new()))
}

#[derive(Debug)]
pub(crate) struct ActiveSaveGuard {
    path: PathBuf,
}

impl Drop for ActiveSaveGuard {
    fn drop(&mut self) {
        let mut guard = match active_save_paths().lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.remove(&self.path);
    }
}

pub(crate) fn register_active_save_path(path: &Path) -> ActiveSaveGuard {
    let owned = path.to_path_buf();
    let mut guard = match active_save_paths().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.insert(owned.clone());
    ActiveSaveGuard { path: owned }
}

pub(crate) fn is_active_save_path(path: &Path) -> bool {
    let guard = match active_save_paths().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.contains(path)
}

#[derive(Debug)]
pub(crate) enum SaveStreamError {
    CeilingExceeded,
    LengthLimited,
    Read,
    Io(io::Error),
}

#[derive(Debug)]
pub(crate) struct CountedTemp {
    bytes: u64,
    temp: TempPath,
    active: ActiveSaveGuard,
}

impl CountedTemp {
    pub(crate) fn copy_local(path: &Path, directory: &Path) -> io::Result<Self> {
        let mut temp = tempfile::NamedTempFile::new_in(directory)?;
        let active = register_active_save_path(temp.path());
        let input = std::fs::File::open(path)?;
        let limit = crate::uploads::MAX_UPLOAD_FILE_BYTES;
        if !input.metadata()?.is_file() || input.metadata()?.len() > limit {
            return Err(io::Error::other("choose a regular file up to 4 GiB"));
        }
        let bytes = io::copy(&mut io::Read::take(input, limit + 1), &mut temp)?;
        if bytes > limit {
            return Err(io::Error::other("the file grew beyond 4 GiB while saving"));
        }
        temp.as_file().sync_all()?;
        Ok(Self {
            bytes,
            temp: temp.into_temp_path(),
            active,
        })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.temp
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }

    pub(crate) fn keep(self) -> io::Result<(PathBuf, ActiveSaveGuard)> {
        let Self { temp, active, .. } = self;
        let path = temp.keep().map_err(io::Error::from)?;
        Ok((path, active))
    }
}

pub(crate) fn is_length_limit(error: &MultipartError) -> bool {
    error.status() == StatusCode::PAYLOAD_TOO_LARGE
}

pub(crate) async fn stream_field(
    mut field: Field<'_>,
    directory: &Path,
    ceiling: u64,
) -> Result<CountedTemp, SaveStreamError> {
    let temporary = NamedTempFile::new_in(directory).map_err(SaveStreamError::Io)?;
    let (std_file, temp) = temporary.into_parts();
    let active = register_active_save_path(&temp);
    let mut file = tokio::fs::File::from_std(std_file);
    let mut written = 0_u64;
    let result = async {
        while let Some(chunk) = field.chunk().await.map_err(read_error)? {
            let added = u64::try_from(chunk.len()).map_err(|_| SaveStreamError::CeilingExceeded)?;
            if written.saturating_add(added) > ceiling {
                return Err(SaveStreamError::CeilingExceeded);
            }
            file.write_all(&chunk).await.map_err(SaveStreamError::Io)?;
            written += added;
        }
        file.flush().await.map_err(SaveStreamError::Io)?;
        file.sync_all().await.map_err(SaveStreamError::Io)?;
        Ok(written)
    }
    .await;
    match result {
        Ok(bytes) => {
            drop(file);
            Ok(CountedTemp {
                bytes,
                temp,
                active,
            })
        }
        Err(error) => {
            drop(file);
            drop(temp);
            drop(active);
            Err(error)
        }
    }
}

fn read_error(error: MultipartError) -> SaveStreamError {
    if is_length_limit(&error) {
        SaveStreamError::LengthLimited
    } else {
        SaveStreamError::Read
    }
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::extract::{DefaultBodyLimit, FromRequest, Multipart, Request};
    use tempfile::TempDir;

    use super::{SaveStreamError, stream_field};

    fn multipart_body(payload: &[u8]) -> (String, Vec<u8>) {
        let boundary = "save-stream-test";
        let mut body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\n"
        )
        .into_bytes();
        body.extend_from_slice(payload);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        (format!("multipart/form-data; boundary={boundary}"), body)
    }

    async fn multipart_from(payload: &[u8]) -> Multipart {
        let (content_type, body) = multipart_body(payload);
        let request = Request::builder()
            .header("content-type", content_type)
            .body(Body::from(body))
            .expect("request");
        Multipart::from_request(request, &())
            .await
            .expect("multipart")
    }

    fn temp_dir() -> TempDir {
        let parent = std::fs::canonicalize(std::env::temp_dir()).expect("temp");
        TempDir::new_in(parent).expect("temp")
    }

    #[tokio::test]
    async fn exact_fit_succeeds() {
        let directory = temp_dir();
        let mut multipart = multipart_from(b"12345678").await;
        let field = multipart
            .next_field()
            .await
            .expect("field")
            .expect("present");
        let counted = stream_field(field, directory.path(), 8)
            .await
            .expect("stream");
        assert_eq!(counted.bytes(), 8);
        assert_eq!(std::fs::read(counted.path()).expect("read"), b"12345678");
        assert_eq!(
            std::fs::read_dir(directory.path())
                .expect("dir")
                .flatten()
                .count(),
            1
        );
    }

    #[tokio::test]
    async fn one_byte_over_refuses_and_removes_temp() {
        let directory = temp_dir();
        let mut multipart = multipart_from(b"123456789").await;
        let field = multipart
            .next_field()
            .await
            .expect("field")
            .expect("present");
        let error = stream_field(field, directory.path(), 8)
            .await
            .expect_err("over");
        assert!(matches!(error, SaveStreamError::CeilingExceeded));
        assert_eq!(
            std::fs::read_dir(directory.path())
                .expect("dir")
                .flatten()
                .count(),
            0
        );
    }

    #[tokio::test]
    async fn chunked_length_limit_maps_to_length_limited() {
        let (content_type, body) = multipart_body(&[b'x'; 80]);
        let mut request = Request::builder()
            .header("content-type", content_type)
            .body(Body::from(body))
            .expect("request");
        DefaultBodyLimit::max(16).apply(&mut request);
        let mut multipart = Multipart::from_request(request, &())
            .await
            .expect("multipart");
        let error = multipart
            .next_field()
            .await
            .expect_err("extractor length limit");
        assert!(super::is_length_limit(&error));
        assert!(matches!(
            super::read_error(error),
            SaveStreamError::LengthLimited
        ));
    }

    #[tokio::test]
    async fn a_save_past_64_mib_fits_under_the_evernote_ceiling() {
        let directory = temp_dir();
        let payload = vec![b'x'; 64 * 1024 * 1024 + 1];
        let (content_type, body) = multipart_body(&payload);
        let mut request = Request::builder()
            .header("content-type", content_type)
            .body(Body::from(body))
            .expect("request");
        // The save route lifts the extractor limit to the shared 4 GiB ceiling.
        // This test only checks that stream_field itself accepts a part past 64 MiB.
        DefaultBodyLimit::disable().apply(&mut request);
        let mut multipart = Multipart::from_request(request, &())
            .await
            .expect("multipart");
        let field = multipart
            .next_field()
            .await
            .expect("field")
            .expect("present");
        let ceiling = solstone_core_import_sources::evernote::MAX_EXPORT_BYTES;
        let counted = stream_field(field, directory.path(), ceiling)
            .await
            .expect("a part past 64 MiB streams on this route");
        assert_eq!(counted.bytes(), payload.len() as u64);
    }
}
