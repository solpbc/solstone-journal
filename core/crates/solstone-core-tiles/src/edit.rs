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
    MAX_ASSET_BYTES, MAX_RESOURCE_COUNT, MAX_TOTAL_BYTES, RegistryStore, SourceFormat, TileError,
    TilePackageMeta, TileReasonCode, ValidatedPackage,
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
            return validate_car_package(&bytes, MAX_TOTAL_BYTES);
        }
        if self.resources.len() > MAX_RESOURCE_COUNT {
            return Err(TileError::new(
                TileReasonCode::TooManyResources,
                format!("tile has more than {MAX_RESOURCE_COUNT} resources"),
            ));
        }
        if self.patches.len() > MAX_RESOURCE_COUNT || self.delete_paths.len() > MAX_RESOURCE_COUNT {
            return Err(invalid(&format!(
                "at most {MAX_RESOURCE_COUNT} patches or deletions per edit"
            )));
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
            if data.len() > MAX_ASSET_BYTES {
                return Err(TileError::new(
                    TileReasonCode::AssetTooLarge,
                    format!("resource {} exceeds {MAX_ASSET_BYTES} bytes", file.path),
                ));
            }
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
        if files.len() > MAX_RESOURCE_COUNT {
            return Err(TileError::new(
                TileReasonCode::TooManyResources,
                format!("tile has more than {MAX_RESOURCE_COUNT} resources"),
            ));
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
                            format!("patched file exceeds {MAX_ASSET_BYTES} bytes"),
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
            used.insert(cid);
            total = total.saturating_add(blocks[&cid].len() as u64);
            if total > MAX_TOTAL_BYTES {
                return Err(TileError::new(
                    TileReasonCode::PackageTooLarge,
                    format!("total resource bytes across paths exceed {MAX_TOTAL_BYTES}"),
                ));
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
            MAX_TOTAL_BYTES,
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
            MAX_TOTAL_BYTES,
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

    #[test]
    fn edit_and_fork_enforce_unified_count_asset_and_per_path_total_limits() {
        const MAX_FILES: usize = 128;
        const ONE_MIB: usize = 1024 * 1024;
        const FOUR_MIB: u64 = 4 * 1024 * 1024;

        let tmp = tempfile::tempdir().unwrap();
        let store = RegistryStore::new(tmp.path());
        let name_manifest = || {
            let mut m = serde_json::Map::new();
            m.insert("name".into(), json!("limits"));
            Some(m)
        };
        let make_res = |path: &str, ct: &str, text: String| Resource {
            path: path.into(),
            content_type: ct.into(),
            content: Some(text),
            content_base64: None,
            headers: BTreeMap::new(),
        };

        // Single-call 128 resources succeeds; 129 returns TooManyResources (not InvalidDrisl).
        let mut res_128 = vec![make_res("/", "text/html", "<h1>ok</h1>".into())];
        for i in 1..MAX_FILES {
            res_128.push(make_res(&format!("/f{i}.txt"), "text/plain", "x".into()));
        }
        let ok_128 = Changes {
            manifest: name_manifest(),
            resources: res_128,
            ..Changes::default()
        }
        .build(&store, None, false)
        .unwrap();
        assert_eq!(ok_128.meta.resources.len(), MAX_FILES);
        let base_128 = store
            .import_owner_package(
                ok_128,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap()
            .record;

        let mut res_129 = vec![make_res("/", "text/html", "<h1>ok</h1>".into())];
        for i in 1..=MAX_FILES {
            res_129.push(make_res(&format!("/f{i}.txt"), "text/plain", "x".into()));
        }
        assert_eq!(
            Changes {
                manifest: name_manifest(),
                resources: res_129,
                ..Changes::default()
            }
            .build(&store, None, false)
            .unwrap_err()
            .code,
            TileReasonCode::TooManyResources
        );

        // Adding 1 new file onto a 128-file base returns TooManyResources on both edit and fork.
        assert_eq!(
            Changes {
                resources: vec![make_res("/extra.txt", "text/plain", "x".into())],
                ..Changes::default()
            }
            .build(&store, Some(&base_128.active), false)
            .unwrap_err()
            .code,
            TileReasonCode::TooManyResources
        );
        assert_eq!(
            Changes {
                resources: vec![make_res("/extra.txt", "text/plain", "x".into())],
                ..Changes::default()
            }
            .build(&store, Some(&base_128.active), true)
            .unwrap_err()
            .code,
            TileReasonCode::TooManyResources
        );

        // Single asset > 1 MiB returns AssetTooLarge.
        assert_eq!(
            Changes {
                manifest: name_manifest(),
                resources: vec![make_res("/", "text/html", "x".repeat(ONE_MIB + 1))],
                ..Changes::default()
            }
            .build(&store, None, false)
            .unwrap_err()
            .code,
            TileReasonCode::AssetTooLarge
        );

        // Repeated 1 MiB blob across 4 paths passes (4 MiB per-path, 1 MiB unique);
        // adding a 5th path with the same blob fails with PackageTooLarge on create, edit, and fork.
        let chunk = "a".repeat(ONE_MIB);
        let ok_4 = Changes {
            manifest: name_manifest(),
            resources: vec![
                make_res("/", "text/html", chunk.clone()),
                make_res("/r1.txt", "text/plain", chunk.clone()),
                make_res("/r2.txt", "text/plain", chunk.clone()),
                make_res("/r3.txt", "text/plain", chunk.clone()),
            ],
            ..Changes::default()
        }
        .build(&store, None, false)
        .unwrap();
        assert_eq!(ok_4.meta.total_bytes, FOUR_MIB);
        assert_eq!(ok_4.blobs.len(), 1);
        let base_4 = store
            .import_owner_package(
                ok_4,
                TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                2,
            )
            .unwrap()
            .record;

        assert_eq!(
            Changes {
                resources: vec![make_res("/r4.txt", "text/plain", chunk.clone())],
                ..Changes::default()
            }
            .build(&store, Some(&base_4.active), false)
            .unwrap_err()
            .code,
            TileReasonCode::PackageTooLarge
        );
        assert_eq!(
            Changes {
                resources: vec![make_res("/r4.txt", "text/plain", chunk)],
                ..Changes::default()
            }
            .build(&store, Some(&base_4.active), true)
            .unwrap_err()
            .code,
            TileReasonCode::PackageTooLarge
        );
    }
}
