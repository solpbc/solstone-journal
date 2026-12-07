// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{FormField, MultipartFile, UploadRequest};
use crate::error::ClientError;
use std::collections::VecDeque;
use std::fmt::Write;
use std::io::{self, Cursor, Read, Take};

pub struct UploadSource {
    reader: Take<Box<dyn Read>>,
}

impl UploadSource {
    pub fn new(reader: impl Read + 'static, length: u64) -> Self {
        let reader: Box<dyn Read> = Box::new(reader);
        Self {
            reader: reader.take(length),
        }
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        let length = bytes.len() as u64;
        Self::new(Cursor::new(bytes), length)
    }
}

impl Read for UploadSource {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.reader.read(buf)?;
        if n == 0 && !buf.is_empty() && self.reader.limit() != 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(n)
    }
}

#[derive(Debug)]
pub enum UploadError {
    Source(io::Error),
    Http(ClientError),
}

impl From<io::Error> for UploadError {
    fn from(error: io::Error) -> Self {
        Self::Source(error)
    }
}
impl From<ClientError> for UploadError {
    fn from(error: ClientError) -> Self {
        Self::Http(error)
    }
}

impl<B> UploadRequest<B> {
    pub(crate) fn map_bodies<T>(
        self,
        mut f: impl FnMut(B) -> io::Result<T>,
    ) -> io::Result<UploadRequest<T>> {
        let files = self
            .files
            .into_iter()
            .map(|file| {
                Ok(MultipartFile {
                    field_name: file.field_name,
                    filename: file.filename,
                    content_type: file.content_type,
                    body: f(file.body)?,
                })
            })
            .collect::<io::Result<_>>()?;
        Ok(UploadRequest {
            files,
            path: self.path,
            data: self.data,
            headers: self.headers,
            boundary: self.boundary,
            policy: self.policy,
        })
    }
}

fn field_headers(data: &[FormField], boundary: &str) -> String {
    let mut text = String::new();
    for field in data {
        write!(
            text,
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n{}\r\n",
            escape_multipart_quoted(&field.name),
            field.value
        )
        .unwrap();
    }
    text
}

fn file_header<B>(file: &MultipartFile<B>, boundary: &str) -> String {
    let mut text = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n",
        escape_multipart_quoted(&file.field_name),
        escape_multipart_quoted(&file.filename)
    );
    if let Some(content_type) = &file.content_type {
        write!(text, "Content-Type: {content_type}\r\n").unwrap();
    }
    text.push_str("\r\n");
    text
}

#[must_use]
pub fn build_multipart_body(
    data: &[FormField],
    files: &[MultipartFile],
    boundary: &str,
) -> Vec<u8> {
    let mut bytes = field_headers(data, boundary).into_bytes();
    for file in files {
        bytes.extend(file_header(file, boundary).bytes());
        bytes.extend_from_slice(&file.body);
        bytes.extend_from_slice(b"\r\n");
    }
    bytes.extend(format!("--{boundary}--\r\n").bytes());
    bytes
}

pub(super) struct MultipartBody {
    parts: VecDeque<UploadSource>,
    pub(super) length: u64,
    pub(super) source_error: Option<io::Error>,
}

impl MultipartBody {
    pub(super) fn new(
        data: &[FormField],
        files: Vec<MultipartFile<UploadSource>>,
        boundary: &str,
    ) -> io::Result<Self> {
        let mut parts = VecDeque::new();
        let mut prefix = field_headers(data, boundary);
        for file in files {
            prefix.push_str(&file_header(&file, boundary));
            parts.push_back(UploadSource::from_bytes(prefix.into_bytes()));
            parts.push_back(file.body);
            prefix = "\r\n".to_string();
        }
        write!(prefix, "--{boundary}--\r\n").unwrap();
        parts.push_back(UploadSource::from_bytes(prefix.into_bytes()));
        let length = parts
            .iter()
            .try_fold(0_u64, |n, p| n.checked_add(p.reader.limit()))
            .ok_or(io::ErrorKind::InvalidInput)?;
        Ok(Self {
            parts,
            length,
            source_error: None,
        })
    }
}

impl Read for MultipartBody {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        while let Some(part) = self.parts.front_mut() {
            match part.read(buf) {
                Ok(0) => {
                    self.parts.pop_front();
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => {
                    let kind = error.kind();
                    self.source_error = Some(error);
                    return Err(kind.into());
                }
                result => return result,
            }
        }
        Ok(0)
    }
}

fn escape_multipart_quoted(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file<B>(body: B) -> MultipartFile<B> {
        MultipartFile {
            field_name: "file".into(),
            filename: "a \"photo\".bin".into(),
            content_type: Some("application/octet-stream".into()),
            body,
        }
    }

    #[test]
    fn streams_exact_framing_and_only_the_measured_bytes() {
        let data = vec![FormField {
            name: "from".into(),
            value: "local".into(),
        }];
        let bytes: Vec<u8> = (0..=255).cycle().take(150_001).collect();
        let expected = build_multipart_body(&data, &[file(bytes.clone()), file(vec![])], "b");
        let length = bytes.len() as u64;
        let source = Cursor::new(bytes).chain(io::repeat(255));
        let files = vec![
            file(UploadSource::new(source, length)),
            file(UploadSource::from_bytes(vec![])),
        ];
        let mut body = MultipartBody::new(&data, files, "b").unwrap();
        assert_eq!(body.length, expected.len() as u64);
        let mut offset = 0;
        let mut buf = [0; 4096];
        loop {
            let count = body.read(&mut buf).unwrap();
            if count == 0 {
                break;
            }
            assert_eq!(&buf[..count], &expected[offset..offset + count]);
            offset += count;
        }
        assert_eq!(offset, expected.len());
    }

    #[test]
    fn truncated_source_fails_before_the_closing_boundary() {
        let source = UploadSource::new(Cursor::new(b"x"), 2);
        let mut body = MultipartBody::new(&[], vec![file(source)], "b").unwrap();
        let mut received = Vec::new();
        assert_eq!(
            body.read_to_end(&mut received).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        assert!(received.ends_with(b"\r\n\r\nx"));
        assert_eq!(
            body.source_error.unwrap().kind(),
            io::ErrorKind::UnexpectedEof
        );
    }
}
