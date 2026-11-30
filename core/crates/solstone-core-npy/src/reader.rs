// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Minimal general reader for one NPY blob.

use std::error::Error;
use std::fmt;
use std::io::Read;

/// Decoded NPY header and its exact raw payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpyBlob<'a> {
    pub descr: String,
    pub fortran_order: bool,
    pub shape: Vec<usize>,
    pub payload: &'a [u8],
}

/// Failure while decoding an NPY blob.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpyReadError(String);

impl NpyReadError {
    fn invalid(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for NpyReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for NpyReadError {}

/// Decoded NPY header: what the payload holds and how long it must be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpyHeader {
    pub descr: String,
    pub fortran_order: bool,
    pub shape: Vec<usize>,
    /// Bytes from the start of the blob to its first payload byte.
    pub header_end: usize,
    /// Payload length the shape and dtype require.
    pub payload_len: usize,
}

/// Largest header [`read_npy_header`] buffers. Real headers are under 256 bytes.
const MAX_STREAMED_HEADER_LEN: usize = 64 * 1024;

/// Parse a self-contained NPY blob and validate its payload length.
pub fn parse_npy(bytes: &[u8]) -> Result<NpyBlob<'_>, NpyReadError> {
    let header = parse_header(bytes)?;
    let payload = bytes
        .get(header.header_end..)
        .ok_or_else(|| NpyReadError::invalid("missing NPY payload"))?;
    if payload.len() != header.payload_len {
        return Err(NpyReadError::invalid(format!(
            "NPY payload length {} does not match expected {}",
            payload.len(),
            header.payload_len
        )));
    }
    Ok(NpyBlob {
        descr: header.descr,
        fortran_order: header.fortran_order,
        shape: header.shape,
        payload,
    })
}

/// Read only the header from the start of an NPY stream and leave the payload
/// unread, so a large array can be described without inflating it. A caller
/// that knows the blob's length checks it against `header_end + payload_len`.
pub fn read_npy_header(reader: &mut impl Read) -> Result<NpyHeader, NpyReadError> {
    let mut bytes = vec![0_u8; 10];
    reader
        .read_exact(&mut bytes)
        .map_err(|_| NpyReadError::invalid("invalid NPY magic bytes"))?;
    if bytes[6] == 2 || bytes[6] == 3 {
        bytes.resize(12, 0);
        reader
            .read_exact(&mut bytes[10..])
            .map_err(|_| NpyReadError::invalid("truncated NPY header length"))?;
    }
    let (header_start, header_len) = header_span(&bytes)?;
    if header_len > MAX_STREAMED_HEADER_LEN {
        return Err(NpyReadError::invalid("NPY header is too large"));
    }
    bytes.resize(header_start + header_len, 0);
    reader
        .read_exact(&mut bytes[header_start..])
        .map_err(|_| NpyReadError::invalid("truncated NPY header"))?;
    parse_header(&bytes)
}

/// Where the header text starts and how long it is.
fn header_span(bytes: &[u8]) -> Result<(usize, usize), NpyReadError> {
    if bytes.len() < 10 || &bytes[..6] != b"\x93NUMPY" {
        return Err(NpyReadError::invalid("invalid NPY magic bytes"));
    }
    match (bytes[6], bytes[7]) {
        (1, 0) => Ok((10, usize::from(u16::from_le_bytes([bytes[8], bytes[9]])))),
        (2 | 3, 0) => {
            if bytes.len() < 12 {
                return Err(NpyReadError::invalid("truncated NPY header length"));
            }
            let len = usize::try_from(u32::from_le_bytes([
                bytes[8], bytes[9], bytes[10], bytes[11],
            ]))
            .map_err(|_| NpyReadError::invalid("NPY header length is too large"))?;
            Ok((12, len))
        }
        (major, minor) => Err(NpyReadError::invalid(format!(
            "unsupported NPY version {major}.{minor}"
        ))),
    }
}

fn parse_header(bytes: &[u8]) -> Result<NpyHeader, NpyReadError> {
    let (header_start, header_len) = header_span(bytes)?;
    let header_end = header_start
        .checked_add(header_len)
        .ok_or_else(|| NpyReadError::invalid("NPY header length overflow"))?;
    let header = bytes
        .get(header_start..header_end)
        .ok_or_else(|| NpyReadError::invalid("truncated NPY header"))?;
    let header = std::str::from_utf8(header)
        .map_err(|_| NpyReadError::invalid("NPY header is not UTF-8"))?;
    let descr = quoted_field(header, "descr")?;
    let fortran_order = boolean_field(header, "fortran_order")?;
    let shape = shape_field(header)?;
    let elements = shape.iter().try_fold(1_usize, |count, dimension| {
        count
            .checked_mul(*dimension)
            .ok_or_else(|| NpyReadError::invalid("NPY shape element count overflow"))
    })?;
    let item_size = dtype_item_size(&descr)?;
    let payload_len = elements
        .checked_mul(item_size)
        .ok_or_else(|| NpyReadError::invalid("NPY payload length overflow"))?;
    Ok(NpyHeader {
        descr,
        fortran_order,
        shape,
        header_end,
        payload_len,
    })
}

fn quoted_field(header: &str, field: &str) -> Result<String, NpyReadError> {
    let marker = format!("'{field}'");
    let (_, remainder) = header
        .split_once(&marker)
        .ok_or_else(|| NpyReadError::invalid(format!("NPY header is missing {field}")))?;
    let value = remainder
        .strip_prefix(':')
        .map(str::trim_start)
        .ok_or_else(|| NpyReadError::invalid(format!("NPY header has invalid {field}")))?;
    let quote = value
        .chars()
        .next()
        .filter(|character| *character == '\'' || *character == '"')
        .ok_or_else(|| NpyReadError::invalid(format!("NPY header has invalid {field}")))?;
    let value = &value[quote.len_utf8()..];
    let end = value
        .find(quote)
        .ok_or_else(|| NpyReadError::invalid(format!("NPY header has unterminated {field}")))?;
    Ok(value[..end].to_owned())
}

fn boolean_field(header: &str, field: &str) -> Result<bool, NpyReadError> {
    let marker = format!("'{field}'");
    let (_, remainder) = header
        .split_once(&marker)
        .ok_or_else(|| NpyReadError::invalid(format!("NPY header is missing {field}")))?;
    let value = remainder
        .strip_prefix(':')
        .map(str::trim_start)
        .ok_or_else(|| NpyReadError::invalid(format!("NPY header has invalid {field}")))?;
    if value.starts_with("False") {
        Ok(false)
    } else if value.starts_with("True") {
        Ok(true)
    } else {
        Err(NpyReadError::invalid(format!(
            "NPY header has invalid {field}"
        )))
    }
}

fn shape_field(header: &str) -> Result<Vec<usize>, NpyReadError> {
    let marker = "'shape'";
    let (_, remainder) = header
        .split_once(marker)
        .ok_or_else(|| NpyReadError::invalid("NPY header is missing shape"))?;
    let value = remainder
        .strip_prefix(':')
        .map(str::trim_start)
        .ok_or_else(|| NpyReadError::invalid("NPY header has invalid shape"))?;
    let value = value
        .strip_prefix('(')
        .ok_or_else(|| NpyReadError::invalid("NPY shape is not a tuple"))?;
    let end = value
        .find(')')
        .ok_or_else(|| NpyReadError::invalid("NPY shape is unterminated"))?;
    let dimensions = value[..end].trim();
    if dimensions.is_empty() {
        return Ok(Vec::new());
    }
    dimensions
        .split(',')
        .filter(|dimension| !dimension.trim().is_empty())
        .map(|dimension| {
            dimension
                .trim()
                .parse::<usize>()
                .map_err(|_| NpyReadError::invalid("NPY shape has invalid dimension"))
        })
        .collect()
}

fn dtype_item_size(descr: &str) -> Result<usize, NpyReadError> {
    let mut characters = descr.chars();
    let endian = characters
        .next()
        .ok_or_else(|| NpyReadError::invalid("NPY dtype is empty"))?;
    if !matches!(endian, '<' | '>' | '=' | '|') {
        return Err(NpyReadError::invalid("NPY dtype has invalid byte order"));
    }
    let kind = characters
        .next()
        .ok_or_else(|| NpyReadError::invalid("NPY dtype is missing kind"))?;
    let width = characters
        .as_str()
        .parse::<usize>()
        .map_err(|_| NpyReadError::invalid("NPY dtype has invalid width"))?;
    if kind == 'U' {
        width
            .checked_mul(4)
            .ok_or_else(|| NpyReadError::invalid("NPY unicode dtype width overflow"))
    } else {
        if width == 0 {
            return Err(NpyReadError::invalid("NPY dtype has zero width"));
        }
        Ok(width)
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_npy, read_npy_header};
    use crate::write_npy;

    #[test]
    fn reads_a_header_without_its_payload() {
        let payload = vec![0_u8; 3 * 256 * 4];
        let bytes = write_npy("<f4", "(3, 256)", &payload);
        let mut reader = bytes.as_slice();
        let header = read_npy_header(&mut reader).unwrap();
        assert_eq!(header.shape, vec![3, 256]);
        assert_eq!(header.payload_len, payload.len());
        assert_eq!(header.header_end + header.payload_len, bytes.len());
        assert_eq!(reader.len(), payload.len(), "the payload is left unread");
        assert!(read_npy_header(&mut &bytes[..header.header_end - 1]).is_err());
        assert!(read_npy_header(&mut &b"not an npy file"[..]).is_err());
    }

    #[test]
    fn accepts_zero_dimensional_arrays() {
        let bytes = write_npy("<i4", "()", &7_i32.to_le_bytes());
        let blob = parse_npy(&bytes).unwrap();
        assert!(blob.shape.is_empty());
        assert_eq!(blob.payload, 7_i32.to_le_bytes());
    }

    #[test]
    fn rejects_overlong_payloads() {
        let mut bytes = write_npy("<i4", "()", &7_i32.to_le_bytes());
        bytes.push(0);
        assert!(parse_npy(&bytes).is_err());
    }

    #[test]
    fn rejects_short_payloads() {
        let mut bytes = write_npy("<i4", "()", &7_i32.to_le_bytes());
        bytes.pop();
        assert!(parse_npy(&bytes).is_err());
    }
}
