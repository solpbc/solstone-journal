// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure-Rust ONNX `ModelProto` header inspector for pre-ORT safety checks.
//!
//! Parses protobuf wire fields of an ONNX graph file BEFORE handing it to ONNX
//! Runtime:
//! - Rejects any non-standard operator domain in `ModelProto.opset_import` or
//!   `NodeProto.domain` (only `""` and `"ai.onnx"` permitted).
//! - Rejects `ModelProto.training_info`, `ModelProto.functions`,
//!   `GraphProto.sparse_initializer`, `AttributeProto.sparse_tensor(s)`,
//!   missing/repeated `ModelProto.graph`, duplicate `metadata_props` keys,
//!   duplicate `external_data` keys, and nesting depth `> 16`.
//! - Inspects every `TensorProto` across `GraphProto.initializer`, top-level
//!   and nested `NodeProto` `AttributeProto.t` (field 5) / `AttributeProto.tensors`
//!   (field 10), and nested `AttributeProto.g` (field 6) / `AttributeProto.graphs`
//!   (field 11), verifying every `EXTERNAL` (`data_location == 1`) reference
//!   stays strictly inside an admitted `ExternalWeights` member.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::protocol::{AdapterKind, ModelRole, is_safe_plain_filename};

const MAX_GRAPH_DEPTH: usize = 16;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalDataRef {
    pub location: String,
    pub offset: u64,
    pub length: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OnnxGraphSummary {
    pub ir_version: u64,
    pub opset_imports: Vec<(String, u64)>,
    pub metadata: BTreeMap<String, String>,
    pub external_tensor_count: usize,
    pub external_locations: BTreeSet<String>,
    pub max_external_end_by_location: BTreeMap<String, u64>,
    /// Parsed tensor dimensions of top-level `GraphProto.output[0]` (`Some(v)` for a positive
    /// static `dim_value`, `None` for a symbolic `dim_param` or unspecified dimension), or `None`
    /// when `output[0]` is absent, non-tensor, or unranked.
    pub primary_output_shape: Option<Vec<Option<u32>>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OnnxInspectError {
    pub message: String,
}

impl OnnxInspectError {
    fn new(msg: impl Into<String>) -> Self {
        Self {
            message: msg.into(),
        }
    }
}

impl fmt::Display for OnnxInspectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for OnnxInspectError {}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn read_varint(&mut self) -> Result<u64, OnnxInspectError> {
        let mut result: u64 = 0;
        let mut shift: u32 = 0;
        for _ in 0..10 {
            if self.pos >= self.data.len() {
                return Err(OnnxInspectError::new("truncated varint"));
            }
            let byte = self.data[self.pos];
            self.pos += 1;
            if shift == 63 && byte > 1 {
                return Err(OnnxInspectError::new("varint overflow"));
            }
            result |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
        }
        Err(OnnxInspectError::new("malformed varint"))
    }

    fn read_bytes(&mut self) -> Result<&'a [u8], OnnxInspectError> {
        let len = usize::try_from(self.read_varint()?)
            .map_err(|_| OnnxInspectError::new("length overflow"))?;
        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| OnnxInspectError::new("slice overflow"))?;
        if end > self.data.len() {
            return Err(OnnxInspectError::new("truncated length-delimited field"));
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn skip_field(&mut self, wire_type: u64) -> Result<(), OnnxInspectError> {
        match wire_type {
            0 => {
                let _ = self.read_varint()?;
                Ok(())
            }
            1 => {
                if self.remaining() < 8 {
                    return Err(OnnxInspectError::new("truncated fixed64"));
                }
                self.pos += 8;
                Ok(())
            }
            2 => {
                let _ = self.read_bytes()?;
                Ok(())
            }
            5 => {
                if self.remaining() < 4 {
                    return Err(OnnxInspectError::new("truncated fixed32"));
                }
                self.pos += 4;
                Ok(())
            }
            other => Err(OnnxInspectError::new(format!(
                "unsupported protobuf wire type {other}"
            ))),
        }
    }
}

fn parse_string_entry(bytes: &[u8]) -> Result<(String, String), OnnxInspectError> {
    let mut r = Reader::new(bytes);
    let mut key = String::new();
    let mut value = String::new();
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            (1, 2) => {
                key = std::str::from_utf8(r.read_bytes()?)
                    .map_err(|_| OnnxInspectError::new("non-UTF-8 StringStringEntryProto key"))?
                    .to_owned();
            }
            (2, 2) => {
                value = std::str::from_utf8(r.read_bytes()?)
                    .map_err(|_| OnnxInspectError::new("non-UTF-8 StringStringEntryProto value"))?
                    .to_owned();
            }
            _ => r.skip_field(wt)?,
        }
    }
    Ok((key, value))
}

fn parse_opset_import(bytes: &[u8]) -> Result<(String, u64), OnnxInspectError> {
    let mut r = Reader::new(bytes);
    let mut domain = String::new();
    let mut version = 0u64;
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            (1, 2) => {
                domain = std::str::from_utf8(r.read_bytes()?)
                    .map_err(|_| OnnxInspectError::new("non-UTF-8 opset domain"))?
                    .to_owned();
            }
            (2, 0) => version = r.read_varint()?,
            _ => r.skip_field(wt)?,
        }
    }
    Ok((domain, version))
}

fn parse_tensor_external(bytes: &[u8]) -> Result<Option<ExternalDataRef>, OnnxInspectError> {
    let mut r = Reader::new(bytes);
    let mut data_location: u64 = 0;
    let mut kv: BTreeMap<String, String> = BTreeMap::new();
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // TensorProto.external_data = field 13 (repeated StringStringEntryProto)
            (13, 2) => {
                let (k, v) = parse_string_entry(r.read_bytes()?)?;
                if kv.insert(k, v).is_some() {
                    return Err(OnnxInspectError::new(
                        "duplicate TensorProto external_data key",
                    ));
                }
            }
            // TensorProto.data_location = field 14 (enum: 0=DEFAULT, 1=EXTERNAL)
            (14, 0) => {
                data_location = r.read_varint()?;
            }
            _ => r.skip_field(wt)?,
        }
    }
    if data_location == 0 {
        if !kv.is_empty() {
            return Err(OnnxInspectError::new(
                "external_data entries present with DEFAULT data_location",
            ));
        }
        return Ok(None);
    }
    if data_location != 1 {
        return Err(OnnxInspectError::new(format!(
            "unexpected TensorProto data_location {data_location}"
        )));
    }
    let location = kv
        .get("location")
        .ok_or_else(|| OnnxInspectError::new("external tensor missing location"))?
        .clone();
    let offset = match kv.get("offset") {
        Some(s) => s
            .parse::<u64>()
            .map_err(|_| OnnxInspectError::new("invalid external_data offset"))?,
        None => 0,
    };
    let length = match kv.get("length") {
        Some(s) => Some(
            s.parse::<u64>()
                .map_err(|_| OnnxInspectError::new("invalid external_data length"))?,
        ),
        None => None,
    };
    Ok(Some(ExternalDataRef {
        location,
        offset,
        length,
    }))
}

fn record_external_ref(
    ext: ExternalDataRef,
    summary: &mut OnnxGraphSummary,
) -> Result<(), OnnxInspectError> {
    let end = match ext.length {
        Some(len) => ext
            .offset
            .checked_add(len)
            .ok_or_else(|| OnnxInspectError::new("external_data offset+length overflow"))?,
        None => ext.offset,
    };
    summary.external_tensor_count += 1;
    summary.external_locations.insert(ext.location.clone());
    let entry = summary
        .max_external_end_by_location
        .entry(ext.location)
        .or_insert(0);
    if end > *entry {
        *entry = end;
    }
    Ok(())
}

fn parse_dimension(bytes: &[u8]) -> Result<Option<u32>, OnnxInspectError> {
    let mut r = Reader::new(bytes);
    let mut dim_value: Option<u64> = None;
    let mut has_dim_param = false;
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // TensorShapeProto.Dimension.dim_value = field 1 (int64)
            (1, 0) => {
                dim_value = Some(r.read_varint()?);
            }
            // TensorShapeProto.Dimension.dim_param = field 2 (string)
            (2, 2) => {
                let _param = std::str::from_utf8(r.read_bytes()?)
                    .map_err(|_| OnnxInspectError::new("non-UTF-8 TensorShape dim_param"))?;
                has_dim_param = true;
            }
            _ => r.skip_field(wt)?,
        }
    }
    if dim_value.is_some() && has_dim_param {
        return Err(OnnxInspectError::new(
            "malformed ONNX Dimension carries both dim_value and dim_param",
        ));
    }
    if let Some(raw) = dim_value {
        if raw == 0 || raw > u64::from(u32::MAX) {
            return Err(OnnxInspectError::new(
                "invalid non-positive or out-of-range ONNX dim_value",
            ));
        }
        return Ok(Some(raw as u32));
    }
    Ok(None)
}

fn parse_tensor_shape(bytes: &[u8]) -> Result<Vec<Option<u32>>, OnnxInspectError> {
    let mut r = Reader::new(bytes);
    let mut dims = Vec::new();
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // TensorShapeProto.dim = field 1 (repeated Dimension)
            (1, 2) => dims.push(parse_dimension(r.read_bytes()?)?),
            _ => r.skip_field(wt)?,
        }
    }
    Ok(dims)
}

fn parse_type_proto_tensor_shape(
    bytes: &[u8],
) -> Result<Option<Vec<Option<u32>>>, OnnxInspectError> {
    let mut r = Reader::new(bytes);
    let mut tensor_type_bytes: Option<&[u8]> = None;
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // TypeProto.tensor_type = field 1 (TypeProto.Tensor)
            (1, 2) => tensor_type_bytes = Some(r.read_bytes()?),
            _ => r.skip_field(wt)?,
        }
    }
    let Some(tt) = tensor_type_bytes else {
        return Ok(None);
    };
    let mut tr = Reader::new(tt);
    let mut shape: Option<Vec<Option<u32>>> = None;
    while tr.remaining() > 0 {
        let tag = tr.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // TypeProto.Tensor.shape = field 2 (TensorShapeProto)
            (2, 2) => shape = Some(parse_tensor_shape(tr.read_bytes()?)?),
            _ => tr.skip_field(wt)?,
        }
    }
    Ok(shape)
}

fn parse_value_info_shape(bytes: &[u8]) -> Result<Option<Vec<Option<u32>>>, OnnxInspectError> {
    let mut r = Reader::new(bytes);
    let mut shape: Option<Vec<Option<u32>>> = None;
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // ValueInfoProto.type = field 2 (TypeProto)
            (2, 2) => shape = parse_type_proto_tensor_shape(r.read_bytes()?)?,
            _ => r.skip_field(wt)?,
        }
    }
    Ok(shape)
}

fn parse_graph(
    bytes: &[u8],
    summary: &mut OnnxGraphSummary,
    depth: usize,
) -> Result<(), OnnxInspectError> {
    if depth > MAX_GRAPH_DEPTH {
        return Err(OnnxInspectError::new("ONNX subgraph nesting exceeds limit"));
    }
    let mut r = Reader::new(bytes);
    let mut seen_primary_output = false;
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // GraphProto.initializer = field 5 (repeated TensorProto)
            (5, 2) => {
                if let Some(ext) = parse_tensor_external(r.read_bytes()?)? {
                    record_external_ref(ext, summary)?;
                }
            }
            // GraphProto.output = field 12 (repeated ValueInfoProto)
            (12, 2) => {
                let raw_out = r.read_bytes()?;
                if depth == 0 && !seen_primary_output {
                    // Latch before parsing so a non-tensor or unranked output[0]
                    // can never fall through to output[1].
                    seen_primary_output = true;
                    summary.primary_output_shape = parse_value_info_shape(raw_out)?;
                }
            }
            // GraphProto.sparse_initializer = field 15 (refuse sparse external tensors)
            (15, 2) => {
                return Err(OnnxInspectError::new(
                    "ONNX sparse_initializer is disallowed",
                ));
            }
            // GraphProto.node = field 1
            (1, 2) => {
                parse_node_for_external(r.read_bytes()?, summary, depth)?;
            }
            _ => r.skip_field(wt)?,
        }
    }
    Ok(())
}

fn parse_node_for_external(
    bytes: &[u8],
    summary: &mut OnnxGraphSummary,
    depth: usize,
) -> Result<(), OnnxInspectError> {
    let mut r = Reader::new(bytes);
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // NodeProto.domain = field 7
            (7, 2) => {
                let domain = std::str::from_utf8(r.read_bytes()?)
                    .map_err(|_| OnnxInspectError::new("non-UTF-8 node domain"))?;
                if !domain.is_empty() && domain != "ai.onnx" {
                    return Err(OnnxInspectError::new("disallowed node operator domain"));
                }
            }
            // NodeProto.attribute = field 5 (repeated AttributeProto)
            (5, 2) => {
                parse_attribute_for_external(r.read_bytes()?, summary, depth)?;
            }
            _ => r.skip_field(wt)?,
        }
    }
    Ok(())
}

fn parse_attribute_for_external(
    bytes: &[u8],
    summary: &mut OnnxGraphSummary,
    depth: usize,
) -> Result<(), OnnxInspectError> {
    let mut r = Reader::new(bytes);
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // onnx.proto3 AttributeProto: t = 5, tensors = 10
            (5, 2) | (10, 2) => {
                if let Some(ext) = parse_tensor_external(r.read_bytes()?)? {
                    record_external_ref(ext, summary)?;
                }
            }
            // onnx.proto3 AttributeProto: g = 6, graphs = 11
            (6, 2) | (11, 2) => {
                parse_graph(r.read_bytes()?, summary, depth + 1)?;
            }
            // onnx.proto3 AttributeProto: sparse_tensor = 22, sparse_tensors = 23
            (22, 2) | (23, 2) => {
                return Err(OnnxInspectError::new(
                    "ONNX sparse_tensor attribute is disallowed",
                ));
            }
            _ => r.skip_field(wt)?,
        }
    }
    Ok(())
}

/// Inspect raw ONNX `ModelProto` bytes and verify opset domains and external data bounds
/// against the caller's admitted external-weight member map (`filename -> verified size_bytes`).
pub fn inspect_and_verify_onnx_graph(
    bytes: &[u8],
    admitted_external_sizes: &BTreeMap<String, u64>,
) -> Result<OnnxGraphSummary, OnnxInspectError> {
    let mut summary = OnnxGraphSummary {
        ir_version: 0,
        opset_imports: Vec::new(),
        metadata: BTreeMap::new(),
        external_tensor_count: 0,
        external_locations: BTreeSet::new(),
        max_external_end_by_location: BTreeMap::new(),
        primary_output_shape: None,
    };
    let mut r = Reader::new(bytes);
    let mut graph_count = 0usize;
    while r.remaining() > 0 {
        let tag = r.read_varint()?;
        let field = tag >> 3;
        let wt = tag & 7;
        match (field, wt) {
            // ModelProto.ir_version = field 1
            (1, 0) => summary.ir_version = r.read_varint()?,
            // ModelProto.graph = field 7
            (7, 2) => {
                graph_count += 1;
                if graph_count > 1 {
                    return Err(OnnxInspectError::new(
                        "repeated ModelProto.graph is disallowed",
                    ));
                }
                parse_graph(r.read_bytes()?, &mut summary, 0)?;
            }
            // ModelProto.opset_import = field 8
            (8, 2) => {
                let (domain, version) = parse_opset_import(r.read_bytes()?)?;
                if !domain.is_empty() && domain != "ai.onnx" {
                    return Err(OnnxInspectError::new("disallowed ONNX opset domain"));
                }
                summary.opset_imports.push((domain, version));
            }
            // ModelProto.metadata_props = field 14
            (14, 2) => {
                let (k, v) = parse_string_entry(r.read_bytes()?)?;
                if summary.metadata.insert(k, v).is_some() {
                    return Err(OnnxInspectError::new("duplicate ONNX metadata_props key"));
                }
            }
            // ModelProto.training_info = field 20
            (20, 2) => {
                return Err(OnnxInspectError::new(
                    "ONNX ModelProto.training_info is disallowed",
                ));
            }
            // ModelProto.functions = field 25
            (25, 2) => {
                return Err(OnnxInspectError::new(
                    "ONNX ModelProto.functions is disallowed",
                ));
            }
            _ => r.skip_field(wt)?,
        }
    }
    if graph_count != 1 || summary.ir_version == 0 || summary.opset_imports.is_empty() {
        return Err(OnnxInspectError::new(
            "missing ONNX ir_version, opset_import, or graph",
        ));
    }
    for loc in &summary.external_locations {
        if !is_safe_plain_filename(loc) {
            return Err(OnnxInspectError::new("unsafe ONNX external_data location"));
        }
        let Some(&admitted_size) = admitted_external_sizes.get(loc) else {
            return Err(OnnxInspectError::new(
                "undeclared ONNX external_data location",
            ));
        };
        let max_end = summary
            .max_external_end_by_location
            .get(loc)
            .copied()
            .unwrap_or(0);
        if max_end > admitted_size {
            return Err(OnnxInspectError::new(format!(
                "ONNX external_data range {max_end} exceeds admitted size {admitted_size}"
            )));
        }
    }
    Ok(summary)
}

/// Verify optional `vocab_size` and `subsampling_factor` model metadata expectations.
pub fn verify_expected_model_metadata(
    summary: &OnnxGraphSummary,
    expected_vocab_size: Option<u32>,
    expected_subsampling_factor: Option<u32>,
) -> Result<(), OnnxInspectError> {
    if let Some(expected_vocab) = expected_vocab_size {
        let actual = summary
            .metadata
            .get("vocab_size")
            .and_then(|s| s.parse::<u32>().ok());
        if actual != Some(expected_vocab) {
            return Err(OnnxInspectError::new("model vocab_size mismatch"));
        }
    }
    if let Some(expected_sub) = expected_subsampling_factor {
        let actual = summary
            .metadata
            .get("subsampling_factor")
            .and_then(|s| s.parse::<u32>().ok());
        if actual != Some(expected_sub) {
            return Err(OnnxInspectError::new("model subsampling_factor mismatch"));
        }
    }
    Ok(())
}

/// Verify ONNX graph metadata according to the closed `(AdapterKind, ModelRole)`
/// placement contract:
/// - `SherpaNemoCtcV1` (`Graph`): verifies `vocab_size` and `subsampling_factor`.
/// - `SherpaNemoTransducerV1` (`EncoderGraph`): verifies `vocab_size`,
///   `subsampling_factor`, and non-contradictory NeMo `model_type` if present;
///   `DecoderGraph` and `JoinerGraph` carry empty metadata in NeMo exports.
/// - `SherpaZipformerTransducerV1`: verifies `subsampling_factor` (if specified)
///   and non-contradictory Zipformer/Conformer `model_type` on `EncoderGraph`;
///   verifies `vocab_size` on `DecoderGraph`; `JoinerGraph` requires no vocab key.
/// - `SherpaOmnilingualCtcV1` (`Graph`): unconditionally requires top-level
///   `output[0]` to be rank-3 with static positive `dims[2] <= i32::MAX` (matching
///   the native recognizer's `GetShape()[2]` indexing), checks `dims[2]` (and any
///   present `metadata["vocab_size"]`) against `expected_vocab_size`, rejects
///   contradictory `model_type`, and checks optional `subsampling_factor`.
pub fn verify_adapter_graph_metadata(
    adapter: AdapterKind,
    role: ModelRole,
    summary: &OnnxGraphSummary,
    expected_vocab_size: Option<u32>,
    expected_subsampling_factor: Option<u32>,
) -> Result<(), OnnxInspectError> {
    match (adapter, role) {
        (AdapterKind::SherpaCohereV1, ModelRole::EncoderGraph | ModelRole::DecoderGraph) => {
            let name = if role == ModelRole::EncoderGraph {
                "encoder"
            } else {
                "decoder"
            };
            if summary.metadata.get("model_type").map(String::as_str)
                != Some("cohere-transcribe-2.0-nano")
                || summary.metadata.get("graph_role").map(String::as_str) != Some(name)
                || summary.external_locations.len() != 1
                || summary.opset_imports != [("".to_owned(), 17)]
            {
                return Err(OnnxInspectError::new("invalid Cohere graph metadata"));
            }
            verify_expected_model_metadata(summary, Some(14965), Some(8))?;
            verify_expected_model_metadata(
                summary,
                expected_vocab_size,
                expected_subsampling_factor,
            )
        }
        (AdapterKind::SherpaNemoCtcV1, ModelRole::Graph) => verify_expected_model_metadata(
            summary,
            expected_vocab_size,
            expected_subsampling_factor,
        ),
        (AdapterKind::SherpaOmnilingualCtcV1, ModelRole::Graph) => {
            if let Some(model_type) = summary.metadata.get("model_type")
                && model_type != "omnilingual_asr_ctc"
            {
                return Err(OnnxInspectError::new(
                    "unexpected model_type for omnilingual ctc graph",
                ));
            }
            let Some(dims) = summary.primary_output_shape.as_deref() else {
                return Err(OnnxInspectError::new(
                    "omnilingual ctc graph missing primary tensor output shape",
                ));
            };
            if dims.len() != 3 {
                return Err(OnnxInspectError::new(
                    "omnilingual ctc graph primary output must be rank 3",
                ));
            }
            let Some(actual_vocab) = dims[2] else {
                return Err(OnnxInspectError::new(
                    "omnilingual ctc graph primary output vocab dimension must be static",
                ));
            };
            if actual_vocab > i32::MAX as u32 {
                return Err(OnnxInspectError::new(
                    "omnilingual ctc graph vocab dimension exceeds i32::MAX",
                ));
            }
            if let Some(raw_meta_vocab) = summary.metadata.get("vocab_size")
                && raw_meta_vocab.parse::<u32>().ok() != Some(actual_vocab)
            {
                return Err(OnnxInspectError::new(
                    "omnilingual ctc graph metadata vocab_size mismatch",
                ));
            }
            if let Some(expected_vocab) = expected_vocab_size
                && actual_vocab != expected_vocab
            {
                return Err(OnnxInspectError::new(
                    "omnilingual ctc graph output vocab dimension mismatch",
                ));
            }
            verify_expected_model_metadata(summary, None, expected_subsampling_factor)
        }
        (AdapterKind::SherpaNemoTransducerV1, ModelRole::EncoderGraph) => {
            if let Some(model_type) = summary.metadata.get("model_type")
                && !matches!(
                    model_type.as_str(),
                    "EncDecRNNTBPEModel" | "EncDecHybridRNNTCTCBPEModel"
                )
            {
                return Err(OnnxInspectError::new(
                    "unexpected model_type for nemo transducer encoder",
                ));
            }
            verify_expected_model_metadata(
                summary,
                expected_vocab_size,
                expected_subsampling_factor,
            )
        }
        (AdapterKind::SherpaNemoTransducerV1, ModelRole::DecoderGraph | ModelRole::JoinerGraph) => {
            Ok(())
        }
        (AdapterKind::SherpaZipformerTransducerV1, ModelRole::EncoderGraph) => {
            if let Some(model_type) = summary.metadata.get("model_type")
                && !matches!(
                    model_type.as_str(),
                    "zipformer2" | "zipformer" | "conformer"
                )
            {
                return Err(OnnxInspectError::new(
                    "unexpected model_type for zipformer transducer encoder",
                ));
            }
            verify_expected_model_metadata(summary, None, expected_subsampling_factor)
        }
        (AdapterKind::SherpaZipformerTransducerV1, ModelRole::DecoderGraph) => {
            verify_expected_model_metadata(summary, expected_vocab_size, None)
        }
        (AdapterKind::SherpaZipformerTransducerV1, ModelRole::JoinerGraph) => Ok(()),
        _ => Err(OnnxInspectError::new("unexpected graph role for adapter")),
    }
}
