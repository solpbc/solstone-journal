// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Edit canonical manifests directly. Registry metadata is a projection and
//! cannot reconstruct arbitrary DRISL values or original resource descriptors.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ipld_core::ipld::Ipld;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

use crate::dasl::{self, DaslCid};
use crate::manifest::{
    parse_src_field, validate_car_package, validate_ipld_manifest_with_blobs,
    validate_resource_path,
};
use crate::{
    MAX_ASSET_BYTES, MAX_MCP_TOTAL_BYTES, MAX_RESOURCE_COUNT, RegistryStore, SourceFormat,
    TileError, TilePackageMeta, TileReasonCode, ValidatedPackage,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resource {
    path: String,
    content_type: String,
    content: Option<String>,
    content_base64: Option<String>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    path: String,
    old_text: String,
    new_text: String,
}

#[derive(Default)]
pub struct Changes {
    pub manifest: Option<serde_json::Map<String, Value>>,
    pub resources: Vec<Resource>,
    pub patches: Vec<Patch>,
    pub delete_paths: Vec<String>,
    pub car_base64: Option<String>,
}

fn invalid(detail: &str) -> TileError {
    TileError::new(TileReasonCode::InvalidDrisl, detail)
}

pub fn manifest_json(bytes: &[u8]) -> Result<Value, TileError> {
    fn project(item: Ipld) -> Result<Value, TileError> {
        Ok(match item {
            Ipld::Link(link) => {
                json!({"$link":DaslCid::from_ipld_cid(&link)?.to_canonical_string()})
            }
            Ipld::Bytes(bytes) => json!({"$bytes":STANDARD.encode(bytes)}),
            Ipld::Map(map) => Value::Object(
                map.into_iter()
                    .map(|(k, v)| Ok((k, project(v)?)))
                    .collect::<Result<_, TileError>>()?,
            ),
            Ipld::List(list) => {
                Value::Array(list.into_iter().map(project).collect::<Result<_, _>>()?)
            }
            Ipld::Integer(i) => {
                serde_json::to_value(i).unwrap_or_else(|_| json!({"$integer":i.to_string()}))
            }
            scalar => {
                serde_json::to_value(scalar).map_err(|_| invalid("invalid manifest value"))?
            }
        })
    }
    project(dasl::validate_and_decode_drisl(bytes)?)
}

impl Changes {
    pub fn build(
        self,
        store: &RegistryStore,
        base: Option<&TilePackageMeta>,
        fork: bool,
    ) -> Result<ValidatedPackage, TileError> {
        if let Some(car) = self.car_base64 {
            if fork
                || self.manifest.is_some()
                || !self.resources.is_empty()
                || !self.patches.is_empty()
                || !self.delete_paths.is_empty()
            {
                return Err(invalid(
                    "car_base64 replaces the whole package and cannot accompany a fork or changes",
                ));
            }
            let bytes = STANDARD
                .decode(car)
                .map_err(|_| invalid("invalid car_base64"))?;
            return validate_car_package(&bytes, MAX_MCP_TOTAL_BYTES);
        }
        if self.resources.len() > MAX_RESOURCE_COUNT
            || self.patches.len() > MAX_RESOURCE_COUNT
            || self.delete_paths.len() > MAX_RESOURCE_COUNT
        {
            return Err(invalid(
                "at most 256 resources, patches or deletions per edit",
            ));
        }
        let mut top = BTreeMap::new();
        let mut files = BTreeMap::new();
        if let Some(meta) = base {
            let raw = store.read_manifest_bytes(&meta.manifest_cid)?;
            let Ipld::Map(mut original) = dasl::validate_and_decode_drisl(&raw)? else {
                return Err(invalid("expected a manifest map"));
            };
            let Some(Ipld::Map(entries)) = original.remove("resources") else {
                return Err(invalid("missing resources"));
            };
            top = original;
            files = entries;
            if fork {
                let cid = DaslCid::parse_str(&meta.manifest_cid)?;
                top.insert("prev".into(), Ipld::Link(cid.to_ipld_cid()));
            }
        }
        for path in self.delete_paths {
            if files.remove(&path).is_none() {
                return Err(invalid("delete_paths must name existing files"));
            }
        }
        let mut upserts = BTreeSet::new();
        let mut blocks = BTreeMap::new();
        for file in self.resources {
            validate_resource_path(&file.path)?;
            if !upserts.insert(file.path.clone()) {
                return Err(invalid("duplicate resource path"));
            }
            let data = match (file.content, file.content_base64) {
                (Some(s), None) => s.into_bytes(),
                (None, Some(b)) => STANDARD
                    .decode(b)
                    .map_err(|_| invalid("invalid content_base64"))?,
                _ => return Err(invalid("supply exactly one of content or content_base64")),
            };
            let cid = dasl::raw_cid(&data);
            blocks.insert(cid, data);
            let mut entry = BTreeMap::from([
                ("src".to_owned(), Ipld::Link(cid.to_ipld_cid())),
                ("content-type".to_owned(), Ipld::String(file.content_type)),
            ]);
            for (key, value) in file.headers {
                if entry.insert(key, Ipld::String(value)).is_some() {
                    return Err(invalid("headers cannot replace src or content-type"));
                }
            }
            files.insert(file.path, Ipld::Map(entry));
        }

        // Group by path without changing the order of edits to that file.
        // Keep one buffer per changed file, even for repeated large patches.
        let mut patches: BTreeMap<String, Vec<Patch>> = BTreeMap::new();
        for patch in self.patches {
            patches.entry(patch.path.clone()).or_default().push(patch);
        }
        let mut used = BTreeSet::new();
        let mut total = 0_u64;
        for (path, entry) in &mut files {
            let Ipld::Map(desc) = entry else {
                return Err(invalid("invalid descriptor"));
            };
            let (mut cid, _) = parse_src_field(desc.get("src"))?;
            if let std::collections::btree_map::Entry::Vacant(slot) = blocks.entry(cid) {
                slot.insert(store.read_blob_bytes(&cid.to_canonical_string())?);
            }
            if let Some(changes) = patches.remove(path) {
                let mut text = std::str::from_utf8(&blocks[&cid])
                    .map_err(|_| invalid("patches require UTF-8 text"))?
                    .to_owned();
                for patch in changes {
                    if patch.old_text.is_empty() {
                        return Err(invalid("old_text must not be empty"));
                    }
                    let Some(start) = text.find(&patch.old_text) else {
                        return Err(invalid("old_text has no match"));
                    };
                    if text.rfind(&patch.old_text) != Some(start) {
                        return Err(invalid("old_text matches more than once"));
                    }
                    text.replace_range(start..start + patch.old_text.len(), &patch.new_text);
                    if text.len() > MAX_ASSET_BYTES {
                        return Err(TileError::new(
                            TileReasonCode::AssetTooLarge,
                            "patched file exceeds the asset limit",
                        ));
                    }
                }
                cid = dasl::raw_cid(text.as_bytes());
                let link = Ipld::Link(cid.to_ipld_cid());
                if let Some(Ipld::Map(blob)) = desc.get_mut("src") {
                    blob.insert("ref".into(), link);
                    blob.insert("size".into(), Ipld::Integer(text.len() as i128));
                } else {
                    desc.insert("src".into(), link);
                }
                blocks.insert(cid, text.into_bytes());
            }
            if used.insert(cid) {
                total += blocks[&cid].len() as u64;
                if total > MAX_MCP_TOTAL_BYTES {
                    return Err(TileError::new(
                        TileReasonCode::PackageTooLarge,
                        "tile files exceed 4 MiB",
                    ));
                }
            }
        }
        if !patches.is_empty() {
            return Err(invalid("patch path does not exist"));
        }
        blocks.retain(|cid, _| used.contains(cid));
        for (key, value) in self.manifest.unwrap_or_default() {
            if key == "resources" || (fork && key == "prev") {
                return Err(invalid("reserved manifest key"));
            }
            let field = dasl::atproto_json_to_ipld(&value)?;
            if key == "protocols" && !matches!(field, Ipld::Map(_)) {
                return Err(invalid("protocols must be a map"));
            }
            top.insert(key, field);
        }
        top.insert("resources".into(), Ipld::Map(files));
        let manifest = Ipld::Map(top);
        let bytes = dasl::encode_drisl(&manifest)?;
        validate_ipld_manifest_with_blobs(
            dasl::drisl_cid(&bytes),
            bytes,
            &manifest,
            blocks,
            SourceFormat::InlineMasl,
            MAX_MCP_TOTAL_BYTES,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TileOrigin;

    #[test]
    fn editing_one_shared_blob_preserves_descriptors_and_unknown_drisl() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let cid = dasl::raw_cid(b"one");
        let entry = json!({"content-type":"text/html","src":{"$type":"blob",
            "ref":{"$link":cid.to_canonical_string()},"size":3,"mimeType":"text/html"}});
        let raw = json!({"name":"demo","x":{"nested":[{"$bytes":"AAE="}]},"protocols":{"example":{}},
            "resources":{"/":entry,"/copy":entry}});
        let manifest = dasl::atproto_json_to_ipld(&raw).unwrap();
        let bytes = dasl::encode_drisl(&manifest).unwrap();
        let pkg = validate_ipld_manifest_with_blobs(
            dasl::drisl_cid(&bytes),
            bytes,
            &manifest,
            BTreeMap::from([(cid, b"one".to_vec())]),
            SourceFormat::InlineMasl,
            MAX_MCP_TOTAL_BYTES,
        )
        .unwrap();
        let base = store
            .import_owner_package(
                pkg,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                true,
                1,
            )
            .unwrap()
            .record;
        let changed = Changes {
            patches: vec![Patch {
                path: "/".into(),
                old_text: "one".into(),
                new_text: "three".into(),
            }],
            ..Changes::default()
        }
        .build(&store, Some(&base.active), false)
        .unwrap();
        let mut expected = raw;
        expected["resources"]["/"]["src"]["size"] = json!(5);
        expected["resources"]["/"]["src"]["ref"]["$link"] =
            json!(dasl::raw_cid(b"three").to_canonical_string());
        assert_eq!(manifest_json(&changed.manifest_bytes).unwrap(), expected);
        assert_eq!(changed.blobs.len(), 2);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn fork_respects_the_mcp_limit_even_for_a_valid_owner_tile() {
        use crate::manifest::{
            InlineManifestInput, InlineResourceInput, build_inline_masl_package,
        };
        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let package = build_inline_masl_package(
            InlineManifestInput {
                name: "large".into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html".into(),
                bytes: vec![b'x'; MAX_MCP_TOTAL_BYTES as usize + 1],
                headers: BTreeMap::new(),
            }],
            crate::MAX_TOTAL_BYTES,
        )
        .unwrap();
        let tile = store
            .import_owner_package(
                package,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                true,
                1,
            )
            .unwrap()
            .record;
        let err = Changes::default()
            .build(&store, Some(&tile.active), true)
            .unwrap_err();
        assert_eq!(err.code, TileReasonCode::PackageTooLarge);
    }
}
