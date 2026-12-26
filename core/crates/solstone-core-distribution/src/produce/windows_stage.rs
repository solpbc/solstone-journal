// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Inventory-driven Windows staging from retained admitted input bytes.
//! Publication uses the existing Windows producer leaf; signing remains later.

use solstone_core_installed_payload::WindowsArchitecture;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use super::windows_build::{BuiltWindowsProduct, capture_source, read_bounded};
use super::windows_inputs::AdmittedControlledInput;
use crate::digest::sha256_hex;
use crate::inventory::{
    Entry, Inventory, WindowsNativeComponent, digest_const_hex, load_inventory, load_payload,
};
use crate::record::FileRecord;
use crate::select::ArtifactId;
use crate::windows_payload::{
    WINDOWS_PAYLOAD_MANIFEST, WINDOWS_PAYLOAD_SIGNATURE,
    render_windows_payload_manifest_for_architecture,
};
use crate::windows_pe_closure::{RuntimeEdge, inspect_runtime_closure_for_arch};
use crate::windows_publish::{
    PublishedWindowsPayload, WindowsPublishFailure, assemble_windows_payload,
};

/// A retained input set, keyed by component/output label, never destination.
/// Only dependency admission can supply its members; inventory maps them to paths.
pub struct AdmittedWindowsNativeInputs {
    architecture: WindowsArchitecture,
    members: BTreeMap<(WindowsNativeComponent, String), Vec<u8>>,
}

impl AdmittedWindowsNativeInputs {
    pub fn with_archives(
        mut self,
        inputs: Vec<super::windows_archives::AdmittedArchiveInput>,
    ) -> Result<Self, String> {
        for input in inputs {
            match input.architecture {
                Some(architecture) if architecture == self.architecture => {}
                None if input.component == WindowsNativeComponent::Ffmpeg => {}
                _ => return Err("archive architecture differs from the native input set".into()),
            }
            for (label, bytes) in input.members {
                self.insert(input.component, &label, bytes)?;
            }
        }
        Ok(self)
    }

    pub fn from_controlled(
        inputs: Vec<AdmittedControlledInput>,
        architecture: WindowsArchitecture,
    ) -> Result<Self, String> {
        let mut result = Self {
            architecture,
            members: BTreeMap::new(),
        };
        for input in inputs {
            crate::controlled_build::validate_windows_receipt_architecture(
                input.receipt(),
                architecture,
            )?;
            // These labels are disjoint and the input's constructors have already
            // verified the exact dependency-specific source/configuration/outputs.
            let component = match input.receipt().outputs.as_slice() {
                [engine, loader]
                    if engine.label == "bin/llama-server.exe"
                        && loader.label == "bin/vulkan-1.dll" =>
                {
                    WindowsNativeComponent::Llama
                }
                [output] if output.label == crate::ced_windows::CED_DLL_OUTPUT_LABEL => {
                    WindowsNativeComponent::Ced
                }
                [output]
                    if output.label
                        == crate::onnx_windows_source::ONNX_WINDOWS_DLL_OUTPUT_LABEL =>
                {
                    WindowsNativeComponent::Onnx
                }
                [output]
                    if output.label == crate::parakeet_windows::PARAKEET_LIBRARY_OUTPUT_LABEL =>
                {
                    WindowsNativeComponent::Parakeet
                }
                [output] if output.label == crate::rfdetr_windows::RFDETR_CLI_OUTPUT_LABEL => {
                    WindowsNativeComponent::Rfdetr
                }
                [output] if output.label == crate::nvattest_windows::NVATTEST_EXE_OUTPUT_LABEL => {
                    WindowsNativeComponent::Nvattest
                }
                [output]
                    if architecture == WindowsArchitecture::Aarch64
                        && output.label == crate::openmp_windows::OUTPUT_LABEL =>
                {
                    WindowsNativeComponent::Openmp
                }
                [output]
                    if architecture == WindowsArchitecture::Aarch64
                        && output.label == crate::restic_windows::OUTPUT_LABEL =>
                {
                    WindowsNativeComponent::Restic
                }
                _ => return Err("unsupported controlled Windows input output set".into()),
            };
            for (label, bytes) in input.into_retained_members()? {
                result.insert(component, &label, bytes)?;
            }
        }
        Ok(result)
    }

    fn insert(
        &mut self,
        component: WindowsNativeComponent,
        member: &str,
        bytes: Vec<u8>,
    ) -> Result<(), String> {
        if bytes.is_empty() || self.members.contains_key(&(component, member.into())) {
            return Err(format!(
                "empty or duplicate admitted native member: {component:?}/{member}"
            ));
        }
        self.members.insert((component, member.into()), bytes);
        Ok(())
    }
}

struct PlannedFile<'a> {
    bytes: Cow<'a, [u8]>,
    record: FileRecord,
}

type Plan<'a> = BTreeMap<String, PlannedFile<'a>>;

#[derive(Debug)]
pub struct StagedWindowsPayload {
    pub files: Vec<FileRecord>,
    pub runtime_edges: Vec<RuntimeEdge>,
    pub unsigned_manifest_sha256: String,
}

pub fn refuse_unupdated_windows_predecessor(candidate: &str) -> Result<(), String> {
    solstone_core_assets::windows_predecessor()
        .map_err(str::to_owned)?
        .validate(candidate)
}

/// Consumes live-Cargo evidence, not paths to old binaries or replacement logs.
/// The checkout's canonical inventory and content must still match that build.
/// The Windows command joins every native component through its typed admission.
pub fn stage_windows_payload(
    checkout: &Path,
    product: &BuiltWindowsProduct,
    native: &AdmittedWindowsNativeInputs,
    destination: &Path,
) -> Result<(StagedWindowsPayload, PublishedWindowsPayload), WindowsPublishFailure> {
    let version =
        crate::produce::workspace_version(&checkout.join("core/Cargo.toml")).map_err(|e| {
            WindowsPublishFailure {
                state: crate::windows_publish::PublicationState::NotPublished,
                destination: destination.to_path_buf(),
                retained_stage: None,
                detail: e.to_string(),
            }
        })?;
    refuse_unupdated_windows_predecessor(&version).map_err(|e| WindowsPublishFailure {
        state: crate::windows_publish::PublicationState::NotPublished,
        destination: destination.to_path_buf(),
        retained_stage: None,
        detail: e,
    })?;
    assemble_windows_payload(destination, |stage| {
        if product.evidence().target != native.architecture.rust_triple() {
            return Err(
                "native input architecture differs from the Windows producer target".into(),
            );
        }
        let source = &product.evidence().source;
        if &capture_source(checkout)? != source {
            return Err("staging checkout differs from fresh Cargo source".into());
        }
        let inventory_path = checkout.join("core/distribution/inventory.toml");
        let inventory = load_inventory(&inventory_path).map_err(|e| e.to_string())?;
        let screen_ocr = crate::screen_ocr::prepare_for_inventory(
            checkout,
            &crate::pinned_stage::catalog_input_cache_dir(checkout),
            &inventory,
            native.architecture.target_id(),
            product.artifacts(),
        )?;
        let plan = collect_plan_with_screen_ocr(
            checkout,
            &inventory_path,
            &inventory,
            product.bytes(),
            native,
            product.evidence_bytes(),
            screen_ocr.as_ref(),
        )?;
        if &capture_source(checkout)? != source {
            return Err("staging source changed while capturing content".into());
        }
        let runtime_edges = inspect_plan_runtime_closure(&plan, native.architecture)?;
        let files = write_plan(stage, &plan)?;
        let manifest = render_checked_manifest(
            stage,
            &plan,
            &source.commit,
            &source.lock_sha256,
            native.architecture,
        )?;
        write_new(stage, WINDOWS_PAYLOAD_MANIFEST, &manifest, 0o644)?;
        Ok(StagedWindowsPayload {
            files,
            runtime_edges,
            unsigned_manifest_sha256: sha256_hex(&manifest),
        })
    })
}

fn inspect_plan_runtime_closure(
    plan: &Plan<'_>,
    architecture: WindowsArchitecture,
) -> Result<Vec<RuntimeEdge>, String> {
    inspect_runtime_closure_for_arch(
        plan.iter().filter_map(|(path, file)| {
            let folded = path.to_ascii_lowercase();
            (folded.ends_with(".exe") || folded.ends_with(".dll"))
                .then_some((path.as_str(), file.bytes.as_ref()))
        }),
        architecture,
    )
}

fn render_checked_manifest(
    root: &Path,
    plan: &Plan<'_>,
    commit: &str,
    lock: &str,
    architecture: WindowsArchitecture,
) -> Result<Vec<u8>, String> {
    let bytes = render_windows_payload_manifest_for_architecture(root, commit, lock, architecture)
        .map_err(|e| e.to_string())?;
    let manifest: crate::windows_payload::WindowsPayloadManifest =
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if manifest.files.len() != plan.len()
        || manifest.files.iter().any(|file| {
            !plan.get(&file.path).is_some_and(|expected| {
                file.sha256 == expected.record.digest && file.bytes == expected.bytes.len() as u64
            })
        })
    {
        return Err("unsigned manifest differs from retained staging admission".into());
    }
    Ok(bytes)
}

#[cfg(test)]
fn collect_plan<'a>(
    checkout: &Path,
    inventory_path: &Path,
    inventory: &Inventory,
    products: &'a BTreeMap<ArtifactId, Vec<u8>>,
    native: &'a AdmittedWindowsNativeInputs,
    build_evidence: &'a [u8],
) -> Result<Plan<'a>, String> {
    collect_plan_with_screen_ocr(
        checkout,
        inventory_path,
        inventory,
        products,
        native,
        build_evidence,
        None,
    )
}

fn collect_plan_with_screen_ocr<'a>(
    checkout: &Path,
    inventory_path: &Path,
    inventory: &Inventory,
    products: &'a BTreeMap<ArtifactId, Vec<u8>>,
    native: &'a AdmittedWindowsNativeInputs,
    build_evidence: &'a [u8],
    screen_ocr: Option<&'a crate::screen_ocr::StagedBundle>,
) -> Result<Plan<'a>, String> {
    let target = inventory
        .target
        .iter()
        .find(|target| target.id == native.architecture.target_id())
        .ok_or("missing Windows inventory target")?;
    if target.windows_architecture()? != native.architecture {
        return Err("native inputs differ from the selected inventory architecture".into());
    }
    let mut plan = Plan::new();
    let mut binaries = BTreeSet::new();
    let mut native_members = BTreeSet::new();
    let mut native_dests: BTreeMap<(WindowsNativeComponent, String), Vec<&str>> = BTreeMap::new();
    let mut evidence_selected = false;
    for entry in &inventory.entry {
        match entry {
            Entry::WindowsBuildEvidence {
                dest,
                mode,
                targets,
                ..
            } if targets.iter().any(|t| t == native.architecture.target_id()) => {
                if evidence_selected || build_evidence.is_empty() {
                    return Err("missing or duplicate fresh Cargo evidence mapping".into());
                }
                evidence_selected = true;
                add_file(&mut plan, dest, *mode, Cow::Borrowed(build_evidence))?;
            }
            Entry::ScreenOcr { targets, .. }
                if targets.iter().any(|t| t == native.architecture.target_id()) =>
            {
                let bundle = screen_ocr.ok_or("missing prepared ScreenOcr bundle")?;
                if bundle.target != target.id {
                    return Err("ScreenOcr bundle target mismatch".into());
                }
                if bundle.files.is_empty() {
                    return Err("ScreenOcr bundle escaped its inventory destination".into());
                }
                let expected = crate::screen_ocr::exact_staged_dests(&target.id)?;
                let actual: BTreeSet<String> =
                    bundle.files.iter().map(|f| f.dest.clone()).collect();
                if actual != expected {
                    return Err("ScreenOcr bundle escaped its inventory destination".into());
                }
                for file in &bundle.files {
                    add_file(&mut plan, &file.dest, file.mode, Cow::Borrowed(&file.bytes))?;
                }
            }
            Entry::Bin {
                package,
                bin,
                dest,
                mode,
                lane,
                targets,
                ..
            } if targets.iter().any(|t| t == native.architecture.target_id()) => {
                if inventory.forbidden_bins().contains(bin) {
                    return Err(format!("forbidden Windows binary: {bin}"));
                }
                if package == crate::screen_ocr::HELPER_PACKAGE {
                    let layout = solstone_core_installed_payload::screen_ocr_layout(&target.id)
                        .ok_or("missing screen OCR layout")?;
                    if dest != layout.helper {
                        return Err(format!("unexpected screen OCR helper dest: {dest}"));
                    }
                }
                let id = ArtifactId {
                    package: package.clone(),
                    bin: bin.clone(),
                    triple: target.triple_for_lane(target.lane_for(lane)).into(),
                };
                let bytes = products
                    .get(&id)
                    .ok_or_else(|| format!("missing fresh Cargo binary: {bin}"))?;
                binaries.insert(id);
                add_file(&mut plan, dest, *mode, Cow::Borrowed(bytes))?;
            }
            Entry::WindowsNative {
                component,
                member,
                dest,
                mode,
                targets,
                ..
            } if targets.iter().any(|t| t == native.architecture.target_id()) => {
                let key = (*component, member.clone());
                let bytes = native.members.get(&key).ok_or_else(|| {
                    format!("missing admitted native input: {component:?}/{member}")
                })?;
                let seen = native_dests.entry(key.clone()).or_default();
                seen.push(dest.as_str());
                match seen.len() {
                    1 => {
                        native_members.insert(key);
                        add_file(&mut plan, dest, *mode, Cow::Borrowed(bytes))?;
                    }
                    2 => {
                        if !crate::inventory::is_allowed_msvc_repetition(member, seen[0], seen[1]) {
                            return Err("duplicate native input mapping".into());
                        }
                        add_file(&mut plan, dest, *mode, Cow::Borrowed(bytes))?;
                    }
                    _ => {
                        return Err("duplicate native input mapping".into());
                    }
                }
            }
            Entry::Copy {
                source,
                dest,
                mode,
                targets,
                ..
            } if targets.iter().any(|t| t == native.architecture.target_id()) => {
                let bytes = source_file(checkout, source, 16 * 1024 * 1024)?;
                add_file(&mut plan, dest, *mode, Cow::Owned(bytes))?;
            }
            Entry::ModelAsset {
                source,
                dest,
                mode,
                digest_const,
                digest_source,
                archive_slot,
                targets,
                ..
            } if targets.iter().any(|t| t == native.architecture.target_id()) => {
                if archive_slot.is_some() {
                    return Err("Windows model cannot use a Unix archive slot".into());
                }
                let code = source_file(checkout, digest_source, 4 * 1024 * 1024)?;
                let expected = digest_const_hex(
                    std::str::from_utf8(&code).map_err(|e| e.to_string())?,
                    digest_const,
                )
                .ok_or_else(|| format!("missing model digest: {digest_const}"))?;
                let bytes = source_file(checkout, source, 1024 * 1024 * 1024)?;
                if sha256_hex(&bytes) != expected {
                    return Err(format!("model digest mismatch: {dest}"));
                }
                add_file(&mut plan, dest, *mode, Cow::Owned(bytes))?;
            }
            Entry::PinnedMembers {
                input,
                staged,
                ignored,
                targets,
                ..
            } if targets.iter().any(|t| t == native.architecture.target_id()) => {
                let entry_name = staged
                    .first()
                    .map(|m| m.dest.as_str())
                    .unwrap_or("pinned-members");
                let (bytes, pin, filename) = crate::pinned_stage::resolve_pinned_input(
                    entry_name,
                    checkout,
                    &crate::pinned_stage::catalog_input_cache_dir(checkout),
                    native.architecture.target_id(),
                    input,
                )
                .map_err(|e| e.to_string())?;
                let plans = crate::pinned_stage::plan_pinned_input(
                    entry_name, &bytes, &pin, &filename, staged, ignored,
                )
                .map_err(|e| e.to_string())?;
                let contents = crate::pinned_stage::extract_and_verify_plans(
                    entry_name, &bytes, &filename, &plans,
                )
                .map_err(|e| e.to_string())?;
                for plan_item in plans {
                    let file_bytes = contents.get(&plan_item.inner_path).ok_or_else(|| {
                        format!(
                            "{entry_name}: missing extracted member bytes for {}",
                            plan_item.inner_path
                        )
                    })?;
                    add_file(
                        &mut plan,
                        &plan_item.dest,
                        plan_item.mode,
                        Cow::Owned(file_bytes.clone()),
                    )?;
                }
            }
            Entry::LicenceTree {
                source,
                component,
                targets,
                ..
            } if targets.iter().any(|t| t == native.architecture.target_id()) => {
                let comp = component
                    .as_deref()
                    .ok_or_else(|| format!("licence-tree {source}: missing component"))?;
                let source_dir = checkout.join(source);
                let rel_files =
                    crate::inventory::collect_licence_relative_paths(&source_dir, source)
                        .map_err(|e| e.to_string())?;
                let prefix = format!("share/licenses/{comp}/");
                for rel in rel_files {
                    let dest = format!("{prefix}{rel}");
                    let bytes = std::fs::read(source_dir.join(&rel)).map_err(|e| e.to_string())?;
                    add_file(&mut plan, &dest, 0o644, Cow::Owned(bytes))?;
                }
            }
            Entry::Launcher { targets, .. }
            | Entry::OnnxRuntime { targets, .. }
            | Entry::Pdfium { targets, .. }
            | Entry::PinnedNative { targets, .. }
                if targets.iter().any(|t| t == native.architecture.target_id()) =>
            {
                return Err("Windows inventory selected a Unix staging entry".into());
            }
            _ => {}
        }
    }
    let screen_ocr_selected = inventory.entry.iter().any(|entry| {
        matches!(entry, Entry::ScreenOcr { targets, .. } if targets.iter().any(|t| t == native.architecture.target_id()))
    });
    if screen_ocr_selected {
        let layout =
            solstone_core_installed_payload::screen_ocr_layout(native.architecture.target_id())
                .ok_or("missing screen OCR layout")?;
        let has_helper_bin = inventory.entry.iter().any(|entry| {
            matches!(
                entry,
                Entry::Bin { package, dest, targets, .. }
                    if package == crate::screen_ocr::HELPER_PACKAGE
                        && dest == layout.helper
                        && targets.iter().any(|t| t == native.architecture.target_id())
            )
        });
        if !has_helper_bin {
            return Err("missing screen OCR helper binary entry for Windows".into());
        }
    }
    if binaries.len() != products.len()
        || native_members.len() != native.members.len()
        || (!build_evidence.is_empty() && !evidence_selected)
        || screen_ocr_selected != screen_ocr.is_some()
    {
        return Err("undeclared fresh Cargo or admitted native input".into());
    }
    for relative in load_payload(inventory_path, inventory).map_err(|e| e.to_string())? {
        let source = format!("{}/{relative}", inventory.payload_src_root);
        let bytes = source_file(checkout, &source, 16 * 1024 * 1024)?;
        let dest = super::payload_dest(&inventory.payload_dest_prefix, &relative);
        add_file(&mut plan, &dest, 0o644, Cow::Owned(bytes))?;
    }
    Ok(plan)
}

fn source_file(checkout: &Path, relative: &str, limit: u64) -> Result<Vec<u8>, String> {
    safe_relative(relative)?;
    read_bounded(&join_components(checkout, relative), limit)
}

fn safe_relative(path: &str) -> Result<(), String> {
    if path.is_empty()
        || !path.is_ascii()
        || path.contains(['\\', ':'])
        || path.split('/').any(|part| {
            part.is_empty()
                || matches!(part, "." | "..")
                || part.ends_with([' ', '.'])
                || part.contains(['<', '>', '"', '|', '?', '*'])
        })
    {
        return Err(format!("invalid Windows staging path: {path:?}"));
    }
    for part in path.split('/') {
        let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
        if matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && matches!(stem.as_bytes()[3], b'1'..=b'9'))
            || part.bytes().any(|byte| byte < 32)
        {
            return Err(format!("reserved Windows staging path: {path:?}"));
        }
    }
    Ok(())
}

pub(super) fn join_components(root: &Path, relative: &str) -> PathBuf {
    // Explicit components also work when the native root uses a verbatim prefix.
    relative
        .split('/')
        .fold(root.to_owned(), |path, part| path.join(part))
}

fn add_file<'a>(
    plan: &mut Plan<'a>,
    dest: &str,
    mode: u32,
    bytes: Cow<'a, [u8]>,
) -> Result<(), String> {
    safe_relative(dest)?;
    crate::layout::windows_dest_role(dest).map_err(|e| e.to_string())?;
    if bytes.is_empty()
        || !matches!(mode, 0o644 | 0o755)
        || [WINDOWS_PAYLOAD_MANIFEST, WINDOWS_PAYLOAD_SIGNATURE]
            .iter()
            .any(|p| p.eq_ignore_ascii_case(dest))
    {
        return Err(format!("invalid or reserved Windows staged member: {dest}"));
    }
    let folded = dest.to_ascii_lowercase();
    if plan.keys().any(|prior| {
        let prior = prior.to_ascii_lowercase();
        prior == folded
            || prior.starts_with(&(folded.clone() + "/"))
            || folded.starts_with(&(prior + "/"))
    }) {
        return Err(format!("colliding Windows staged member: {dest}"));
    }
    let record = FileRecord::file(dest, crate::stage::recorded_mode(mode), sha256_hex(&bytes));
    plan.insert(dest.into(), PlannedFile { bytes, record });
    Ok(())
}

fn write_new(root: &Path, dest: &str, bytes: &[u8], mode: u32) -> Result<(), String> {
    let path = join_components(root, dest);
    fs::create_dir_all(path.parent().ok_or("staged member has no parent")?)
        .map_err(|e| e.to_string())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(mode))
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(unix))]
    let _ = mode;
    Ok(())
}

fn write_plan(root: &Path, plan: &Plan<'_>) -> Result<Vec<FileRecord>, String> {
    for (dest, file) in plan {
        write_new(root, dest, &file.bytes, file.record.mode)?;
    }
    let expected = plan
        .values()
        .map(|file| file.record.clone())
        .collect::<Vec<_>>();
    let actual = crate::stage::staged_records(root).map_err(|e| e.to_string())?;
    crate::record::compare_records("retained admission", &expected, "staged", &actual)?;
    Ok(expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::DeliveryClass;
    use crate::windows_payload::WINDOWS_PAYLOAD_TARGET;

    #[test]
    fn build_evidence_uses_inventory_and_retained_bytes_exactly_once() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let mut inventory = load_inventory(&repo.join("core/distribution/inventory.toml")).unwrap();
        inventory
            .entry
            .retain(|entry| matches!(entry, Entry::WindowsBuildEvidence { targets, .. } if targets.iter().any(|target| target == WindowsArchitecture::X86_64.target_id())));
        assert_eq!(inventory.entry.len(), 1);
        let root = tempfile::tempdir().unwrap();
        inventory.payload = "empty.list".into();
        fs::write(root.path().join("empty.list"), b"").unwrap();
        let inventory_path = root.path().join("inventory.toml");
        let products = BTreeMap::new();
        let native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();
        let bytes = b"retained fixture bytes\r\n";
        let plan =
            collect_plan(repo, &inventory_path, &inventory, &products, &native, bytes).unwrap();
        assert_eq!(
            plan["share/provenance/cargo-evidence.json"].bytes.as_ref(),
            bytes
        );
        assert!(collect_plan(repo, &inventory_path, &inventory, &products, &native, &[]).is_err());
        inventory.entry.push(inventory.entry[0].clone());
        assert!(
            collect_plan(repo, &inventory_path, &inventory, &products, &native, bytes).is_err()
        );
        inventory.entry.clear();
        assert!(
            collect_plan(repo, &inventory_path, &inventory, &products, &native, bytes).is_err()
        );
    }

    #[test]
    fn windows_screen_ocr_bundle_is_required_targeted_and_confined_to_inventory_dir() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let inventory_path = repo.join("core/distribution/inventory.toml");
        let mut inventory = load_inventory(&inventory_path).unwrap();
        inventory
            .entry
            .retain(|entry| matches!(entry, Entry::ScreenOcr { .. }));
        assert_eq!(inventory.entry.len(), 1);

        let root = tempfile::tempdir().unwrap();
        inventory.payload = "empty.list".into();
        fs::write(root.path().join("empty.list"), b"").unwrap();
        let fixture_inventory = root.path().join("inventory.toml");
        let products = BTreeMap::new();
        let native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();

        let exact_dests = crate::screen_ocr::exact_staged_dests(WINDOWS_PAYLOAD_TARGET).unwrap();
        let layout =
            solstone_core_installed_payload::screen_ocr_layout(WINDOWS_PAYLOAD_TARGET).unwrap();
        assert_eq!(exact_dests.len(), 16);
        assert!(exact_dests.contains(layout.script_classifier));
        let files = exact_dests
            .iter()
            .map(|dest| crate::screen_ocr::StagedFile {
                dest: dest.clone(),
                mode: 0o644,
                bytes: b"fixture content".to_vec(),
            })
            .collect::<Vec<_>>();
        let bundle = crate::screen_ocr::StagedBundle {
            target: WINDOWS_PAYLOAD_TARGET.into(),
            files,
        };

        // When ScreenOcr is selected on Windows but helper bin is absent, collect_plan_with_screen_ocr refuses.
        assert!(
            collect_plan_with_screen_ocr(
                repo,
                &fixture_inventory,
                &inventory,
                &products,
                &native,
                &[],
                Some(&bundle),
            )
            .is_err()
        );

        // Add the committed helper bin entry.
        let committed_inventory = load_inventory(&inventory_path).unwrap();
        let helper_bin_entry = committed_inventory
            .entry
            .into_iter()
            .find(|entry| {
                matches!(
                    entry,
                    Entry::Bin { package, targets, .. }
                        if package == crate::screen_ocr::HELPER_PACKAGE
                            && targets.iter().any(|t| t == WINDOWS_PAYLOAD_TARGET)
                )
            })
            .expect("helper bin entry in committed inventory");
        inventory.entry.push(helper_bin_entry);

        let helper_id = ArtifactId {
            package: crate::screen_ocr::HELPER_PACKAGE.into(),
            bin: crate::screen_ocr::HELPER_BIN.into(),
            triple: "x86_64-pc-windows-msvc".into(),
        };
        let mut products = BTreeMap::new();
        products.insert(helper_id, b"fixture helper exe".to_vec());

        // When ScreenOcr is selected and helper bin is present, missing bundle refuses.
        assert!(
            collect_plan_with_screen_ocr(
                repo,
                &fixture_inventory,
                &inventory,
                &products,
                &native,
                &[],
                None,
            )
            .is_err()
        );

        // Target mismatch refuses.
        let wrong_target = crate::screen_ocr::StagedBundle {
            target: "linux-x86_64".into(),
            files: bundle.files.clone(),
        };
        assert!(
            collect_plan_with_screen_ocr(
                repo,
                &fixture_inventory,
                &inventory,
                &products,
                &native,
                &[],
                Some(&wrong_target),
            )
            .is_err()
        );

        // Extra dest outside the exact 15-file set refuses.
        let mut extra_files = bundle.files.clone();
        extra_files.push(crate::screen_ocr::StagedFile {
            dest: "lib/other/runtime.dll".into(),
            mode: 0o755,
            bytes: b"fixture runtime".to_vec(),
        });
        let escaped = crate::screen_ocr::StagedBundle {
            target: WINDOWS_PAYLOAD_TARGET.into(),
            files: extra_files,
        };
        assert!(
            collect_plan_with_screen_ocr(
                repo,
                &fixture_inventory,
                &inventory,
                &products,
                &native,
                &[],
                Some(&escaped),
            )
            .is_err()
        );

        // Missing dest from the exact 15-file set refuses.
        let mut missing_files = bundle.files.clone();
        missing_files.pop();
        let incomplete = crate::screen_ocr::StagedBundle {
            target: WINDOWS_PAYLOAD_TARGET.into(),
            files: missing_files,
        };
        assert!(
            collect_plan_with_screen_ocr(
                repo,
                &fixture_inventory,
                &inventory,
                &products,
                &native,
                &[],
                Some(&incomplete),
            )
            .is_err()
        );

        // Exact 15-file bundle succeeds.
        let plan = collect_plan_with_screen_ocr(
            repo,
            &fixture_inventory,
            &inventory,
            &products,
            &native,
            &[],
            Some(&bundle),
        )
        .unwrap();
        assert_eq!(
            plan["lib/solstone-native/solstone-screen-ocr-onnxruntime.dll"]
                .bytes
                .as_ref(),
            b"fixture content"
        );
        assert_eq!(
            plan["lib/solstone-native/solstone-screen-ocr-helper.exe"]
                .bytes
                .as_ref(),
            b"fixture helper exe"
        );
        for file in &bundle.files {
            assert!(plan.contains_key(&file.dest));
        }

        // When ScreenOcr is unselected, bundle is an undeclared input and absence is empty.
        for entry in &mut inventory.entry {
            if let Entry::ScreenOcr { targets, .. } | Entry::Bin { targets, .. } = entry {
                targets.retain(|t| t != WINDOWS_PAYLOAD_TARGET);
            }
        }
        let empty_products = BTreeMap::new();
        assert!(
            collect_plan_with_screen_ocr(
                repo,
                &fixture_inventory,
                &inventory,
                &empty_products,
                &native,
                &[],
                None,
            )
            .unwrap()
            .is_empty()
        );
        assert!(
            collect_plan_with_screen_ocr(
                repo,
                &fixture_inventory,
                &inventory,
                &empty_products,
                &native,
                &[],
                Some(&bundle),
            )
            .is_err()
        );
    }

    fn pe_with_imports(imports: &[&str], is_dll: bool) -> Vec<u8> {
        const PE: usize = 0x80;
        const OPT: usize = PE + 24;
        const RAW: usize = 0x200;
        const RVA: u32 = 0x1000;

        let mut bytes = crate::pe_dependencies::tests::image();
        if !is_dll {
            let mut chars = u16::from_le_bytes(bytes[PE + 22..PE + 24].try_into().unwrap());
            chars &= !0x2000;
            bytes[PE + 22..PE + 24].copy_from_slice(&chars.to_le_bytes());
        }

        let n = imports.len();
        let desc_size = (n + 1) * 20;
        let thunk_offset = desc_size;
        let names_start = thunk_offset + 16;
        let mut cur_name_offset = names_start;

        bytes[RAW + thunk_offset..RAW + thunk_offset + 8]
            .copy_from_slice(&0x8000_0000_0000_0001u64.to_le_bytes());
        bytes[RAW + thunk_offset + 8..RAW + thunk_offset + 16].fill(0);

        for (i, name) in imports.iter().enumerate() {
            let desc = RAW + i * 20;
            bytes[desc..desc + 4].copy_from_slice(&(RVA + thunk_offset as u32).to_le_bytes());
            bytes[desc + 12..desc + 16]
                .copy_from_slice(&(RVA + cur_name_offset as u32).to_le_bytes());
            bytes[desc + 16..desc + 20].copy_from_slice(&(RVA + thunk_offset as u32).to_le_bytes());

            let name_bytes = name.as_bytes();
            bytes[RAW + cur_name_offset..RAW + cur_name_offset + name_bytes.len()]
                .copy_from_slice(name_bytes);
            bytes[RAW + cur_name_offset + name_bytes.len()] = 0;
            cur_name_offset += name_bytes.len() + 1;
        }

        let total_dir_size = cur_name_offset;
        bytes[OPT + 112 + 8..OPT + 112 + 8 + 4].copy_from_slice(&RVA.to_le_bytes());
        bytes[OPT + 116 + 8..OPT + 116 + 8 + 4]
            .copy_from_slice(&(total_dir_size as u32).to_le_bytes());

        bytes
    }

    #[test]
    fn inspect_runtime_closure_admits_screen_ocr_and_native_dlls() {
        let onnxruntime = pe_with_imports(&["kernel32.dll"], true);
        let msvcp140 = pe_with_imports(&["kernel32.dll"], true);
        let vcruntime140 = pe_with_imports(&["kernel32.dll"], true);
        let vcruntime140_1 = pe_with_imports(&["kernel32.dll"], true);
        let msvcp140_1 = pe_with_imports(&["kernel32.dll"], true);
        let ocr_ort = pe_with_imports(
            &[
                "MSVCP140.dll",
                "MSVCP140_1.dll",
                "VCRUNTIME140.dll",
                "VCRUNTIME140_1.dll",
            ],
            true,
        );
        let providers = pe_with_imports(&["VCRUNTIME140.dll", "kernel32.dll"], true);
        let helper = pe_with_imports(&["kernel32.dll"], false);

        let closure = inspect_runtime_closure_for_arch(
            [
                (
                    "lib/solstone-native/onnxruntime.dll",
                    onnxruntime.as_slice(),
                ),
                ("lib/solstone-native/msvcp140.dll", msvcp140.as_slice()),
                (
                    "lib/solstone-native/vcruntime140.dll",
                    vcruntime140.as_slice(),
                ),
                (
                    "lib/solstone-native/vcruntime140_1.dll",
                    vcruntime140_1.as_slice(),
                ),
                ("lib/solstone-native/msvcp140_1.dll", msvcp140_1.as_slice()),
                (
                    "lib/solstone-native/solstone-screen-ocr-onnxruntime.dll",
                    ocr_ort.as_slice(),
                ),
                (
                    "lib/solstone-native/onnxruntime_providers_shared.dll",
                    providers.as_slice(),
                ),
                (
                    "lib/solstone-native/solstone-screen-ocr-helper.exe",
                    helper.as_slice(),
                ),
            ],
            WindowsArchitecture::X86_64,
        );
        assert!(closure.is_ok());
    }

    #[test]
    fn pinned_members_and_licence_tree_in_windows_plan() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let mut inventory = load_inventory(&repo.join("core/distribution/inventory.toml")).unwrap();
        inventory.entry.clear();

        let root = tempfile::tempdir().unwrap();
        let root_path = root.path();

        // 1. PinnedMembers setup: archive with weights.bin
        let weights_content = b"model weights binary data";
        let mut tar_builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_size(weights_content.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        tar_builder
            .append_data(&mut header, "weights.bin", &weights_content[..])
            .unwrap();
        let tar_bytes = tar_builder.into_inner().unwrap();
        let mut gz_encoder =
            flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz_encoder.write_all(&tar_bytes).unwrap();
        let archive_bytes = gz_encoder.finish().unwrap();

        fs::write(root_path.join("ced-weights.tar.gz"), &archive_bytes).unwrap();

        inventory.entry.push(Entry::PinnedMembers {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: None,
            input: crate::inventory::PinnedInput::Inline {
                source: "ced-weights.tar.gz".into(),
                digest: sha256_hex(&archive_bytes),
            },
            staged: vec![crate::inventory::StagedMember {
                relpath: "weights.bin".into(),
                dest: "lib/solstone_journal_models/ced/weights.bin".into(),
                mode: 0o644,
                extracted_sha256: sha256_hex(weights_content),
                identity: None,
            }],
            ignored: vec![],
            targets: vec![WINDOWS_PAYLOAD_TARGET.into()],
        });

        // 2. LicenceTree setup: root/licenses/ced/deps/mod@1.2.3/LICENSE
        let license_dir = root_path.join("licenses/ced");
        let mod_lic_dir = license_dir.join("deps/mod@1.2.3");
        fs::create_dir_all(&mod_lic_dir).unwrap();
        let license_content = b"MIT License for mod@1.2.3";
        fs::write(mod_lic_dir.join("LICENSE"), license_content).unwrap();

        inventory.entry.push(Entry::LicenceTree {
            class: Some(crate::inventory::DeliveryClass::Notice),
            source: "licenses/ced".into(),
            component: Some("ced".into()),
            targets: vec![WINDOWS_PAYLOAD_TARGET.into()],
        });

        inventory.payload = "empty.list".into();
        fs::write(root_path.join("empty.list"), b"").unwrap();
        let inventory_path = root_path.join("inventory.toml");
        let products = BTreeMap::new();
        let native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();

        let plan = collect_plan(
            root_path,
            &inventory_path,
            &inventory,
            &products,
            &native,
            &[],
        )
        .unwrap();

        // Assert PinnedMembers file
        let staged_weights = &plan["lib/solstone_journal_models/ced/weights.bin"];
        assert_eq!(
            staged_weights.record.mode,
            crate::stage::recorded_mode(0o644)
        );
        assert_eq!(staged_weights.bytes.as_ref(), weights_content);

        // Assert LicenceTree file
        let staged_lic = &plan["share/licenses/ced/deps/mod@1.2.3/LICENSE"];
        assert_eq!(staged_lic.record.mode, crate::stage::recorded_mode(0o644));
        assert_eq!(staged_lic.bytes.as_ref(), license_content);

        // Assert PinnedNative targeting Windows is refused
        let mut bad_inventory = inventory.clone();
        bad_inventory.entry.push(Entry::PinnedNative {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: Some("ced".into()),
            input: crate::inventory::PinnedInput::Inline {
                source: "dummy".into(),
                digest: "00".repeat(32),
            },
            dest: "bin/ced.dll".into(),
            mode: 0o755,
            identity: crate::inventory::NativeIdentity {
                os: Some("windows".into()),
                name: Some("ced.dll".into()),
                aliases: vec![],
            },
            targets: vec![WINDOWS_PAYLOAD_TARGET.into()],
        });
        assert!(
            collect_plan(
                root_path,
                &inventory_path,
                &bad_inventory,
                &products,
                &native,
                &[]
            )
            .is_err()
        );
    }

    #[test]
    fn native_inventory_requires_exact_admitted_input_set() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let inventory_path = repo.join("core/distribution/inventory.toml");
        let mut inventory = load_inventory(&inventory_path).unwrap();
        inventory.entry.retain(|entry| {
            matches!(entry,
            Entry::WindowsNative { component: WindowsNativeComponent::Ced, member, targets, .. }
            if member == "bin/ced.dll" && targets.iter().any(|target| target == WINDOWS_PAYLOAD_TARGET))
        });
        assert_eq!(inventory.entry.len(), 1);
        let root = tempfile::tempdir().unwrap();
        inventory.payload = "empty.list".into();
        fs::write(root.path().join("empty.list"), b"").unwrap();
        let inventory_path = root.path().join("inventory.toml");
        let products = BTreeMap::new();
        let mut native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();
        assert!(
            collect_plan(repo, &inventory_path, &inventory, &products, &native, &[])
                .err()
                .unwrap()
                .contains("missing admitted native input")
        );
        native
            .insert(
                WindowsNativeComponent::Ced,
                "bin/ced.dll",
                b"admitted-original".to_vec(),
            )
            .unwrap();
        let plan =
            collect_plan(repo, &inventory_path, &inventory, &products, &native, &[]).unwrap();
        assert_eq!(
            plan["lib/solstone-native/ced.dll"].bytes.as_ref(),
            b"admitted-original"
        );
        drop(plan);
        native
            .insert(WindowsNativeComponent::Ced, "unexpected", b"extra".to_vec())
            .unwrap();
        assert!(
            collect_plan(repo, &inventory_path, &inventory, &products, &native, &[])
                .err()
                .unwrap()
                .contains("undeclared")
        );
    }

    #[test]
    fn windows_staging_refuses_unexpected_files_in_its_fresh_directory() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("unexpected"), b"not in inventory").unwrap();
        let mut plan = Plan::new();
        add_file(
            &mut plan,
            "share/declared",
            0o644,
            Cow::Borrowed(b"admitted"),
        )
        .unwrap();
        assert!(
            write_plan(root.path(), &plan)
                .unwrap_err()
                .contains("unexpected in staged")
        );
    }

    #[test]
    fn manifest_render_cannot_restamp_substituted_staging_bytes() {
        let root = tempfile::tempdir().unwrap();
        let mut plan = Plan::new();
        add_file(
            &mut plan,
            "share/original",
            0o644,
            Cow::Borrowed(b"original"),
        )
        .unwrap();
        write_plan(root.path(), &plan).unwrap();
        render_checked_manifest(
            root.path(),
            &plan,
            &"a".repeat(40),
            &"b".repeat(64),
            WindowsArchitecture::X86_64,
        )
        .unwrap();
        fs::write(root.path().join("share/original"), b"replaced").unwrap();
        assert!(
            render_checked_manifest(
                root.path(),
                &plan,
                &"a".repeat(40),
                &"b".repeat(64),
                WindowsArchitecture::X86_64
            )
            .unwrap_err()
            .contains("retained staging admission")
        );
    }

    #[test]
    fn pe_census_cannot_skip_uppercase_or_mixed_case_images() {
        for path in ["bin/WORKER.EXE", "bin/runtime.DlL"] {
            let mut plan = Plan::new();
            add_file(
                &mut plan,
                "bin/valid.dll",
                0o644,
                Cow::Owned(crate::pe_dependencies::tests::image()),
            )
            .unwrap();
            inspect_plan_runtime_closure(&plan, WindowsArchitecture::X86_64).unwrap();
            add_file(&mut plan, path, 0o644, Cow::Borrowed(b"not a PE image")).unwrap();
            let error =
                inspect_plan_runtime_closure(&plan, WindowsArchitecture::X86_64).unwrap_err();
            assert!(error.contains(path), "{error}");
        }
    }

    #[test]
    fn declared_members_refuse_case_prefix_and_reserved_collisions() {
        let mut plan = Plan::new();
        add_file(
            &mut plan,
            "bin/member.exe",
            0o755,
            Cow::Borrowed(b"original"),
        )
        .unwrap();
        for dest in [
            "bin/MEMBER.exe",
            "bin/member.exe/child",
            "bin",
            "bin/NUL.exe",
            "bin/a:stream",
            WINDOWS_PAYLOAD_MANIFEST,
            "share/provenance/WINDOWS-PAYLOAD.JSON.MINISIG",
        ] {
            assert!(
                add_file(&mut plan, dest, 0o644, Cow::Borrowed(b"other")).is_err(),
                "{dest}"
            );
        }
        assert_eq!(plan.len(), 1);
    }

    #[test]
    fn staging_writes_original_bytes_and_refuses_a_late_member() {
        let root = tempfile::tempdir().unwrap();
        let mut plan = Plan::new();
        add_file(
            &mut plan,
            "share/original",
            0o644,
            Cow::Borrowed(b"original"),
        )
        .unwrap();
        write_plan(root.path(), &plan).unwrap();
        assert_eq!(
            fs::read(root.path().join("share/original")).unwrap(),
            b"original"
        );
        assert!(write_plan(root.path(), &plan).is_err());
        assert_eq!(
            fs::read(root.path().join("share/original")).unwrap(),
            b"original"
        );
    }

    fn nvattest_inventory(repo: &Path, root: &Path) -> (PathBuf, Inventory) {
        let mut inventory = load_inventory(&repo.join("core/distribution/inventory.toml")).unwrap();
        inventory.entry.retain(|entry| match entry {
            Entry::WindowsNative { component, .. } => {
                *component == WindowsNativeComponent::Nvattest
            }
            Entry::Copy { source, .. } => {
                source == crate::nvattest_windows::NVATTEST_NOTICES_BODY_PATH
            }
            _ => false,
        });
        inventory.payload = "empty.list".into();
        fs::write(root.join("empty.list"), b"").unwrap();
        (root.join("inventory.toml"), inventory)
    }

    fn admitted_nvattest(
        repo: &Path,
    ) -> (
        crate::nvattest_windows::test_support::Fixture,
        crate::nvattest_windows::test_support::WrittenInputs,
        AdmittedWindowsNativeInputs,
    ) {
        use super::super::windows_inputs::{
            NvattestInputPaths, admit_nvattest, admit_nvattest_with_pins,
        };
        let fixture = crate::nvattest_windows::test_support::Fixture::new();
        let written = fixture.write_inputs();
        // The build's own CA copy is never what is staged.
        fs::write(
            written.output_root.join("share/ca/ca-bundle.pem"),
            b"output-root copy",
        )
        .unwrap();
        let paths = || NvattestInputPaths {
            receipt: &written.receipt,
            evidence: &written.evidence,
            validation: &written.validation,
            source_archive: &written.source_archive,
            bundle_archive: &written.bundle_archive,
            output_root: &written.output_root,
        };
        // Production admission builds its pins from the committed constants
        // only, so the synthesized archives refuse at their pinned identity.
        let error = admit_nvattest(repo, paths(), fixture.msvc()).unwrap_err();
        assert!(error.starts_with("source-archive"), "{error}");
        let input = admit_nvattest_with_pins(repo, paths(), &fixture.pins, fixture.msvc()).unwrap();
        let native =
            AdmittedWindowsNativeInputs::from_controlled(vec![input], WindowsArchitecture::X86_64)
                .unwrap();
        (fixture, written, native)
    }

    #[test]
    fn nvattest_admits_and_stages_exactly_its_declared_members() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let (fixture, written, native) = admitted_nvattest(repo);
        let root = tempfile::tempdir().unwrap();
        let (inventory_path, inventory) = nvattest_inventory(repo, root.path());
        let products = BTreeMap::new();
        let plan =
            collect_plan(repo, &inventory_path, &inventory, &products, &native, &[]).unwrap();
        let stage = root.path().join("stage");
        fs::create_dir(&stage).unwrap();
        write_plan(&stage, &plan).unwrap();
        let staged = |dest: &str| fs::read(join_components(&stage, dest)).unwrap();
        let expected: BTreeMap<&str, Vec<u8>> = BTreeMap::from([
            (
                "lib/solstone-nvattest/nvattest.exe",
                fixture.output_exe.clone(),
            ),
            (
                "share/ca/ca-bundle.pem",
                crate::nvattest_windows::test_support::FIXTURE_CA.to_vec(),
            ),
            (
                "share/licenses/nvattest/LICENSE",
                crate::nvattest_windows::test_support::FIXTURE_LICENSE.to_vec(),
            ),
            (
                "share/licenses/nvattest/NOTICES.md",
                crate::nvattest_windows::test_support::NOTICES_BODY.to_vec(),
            ),
            (
                "share/provenance/nvattest/receipt.json",
                fs::read(&written.receipt).unwrap(),
            ),
            (
                "share/provenance/nvattest/build-evidence.json",
                fs::read(&written.evidence).unwrap(),
            ),
            (
                "share/provenance/nvattest/validation.log",
                fs::read(&written.validation).unwrap(),
            ),
        ]);
        assert_eq!(
            plan.keys().map(String::as_str).collect::<Vec<_>>(),
            expected.keys().copied().collect::<Vec<_>>()
        );
        for (dest, bytes) in &expected {
            assert_eq!(&staged(dest), bytes, "{dest}");
        }
        // The staged CA is the bundle member compared against the pin.
        assert_eq!(
            sha256_hex(&staged("share/ca/ca-bundle.pem")),
            fixture.pins.ca_bundle.sha256
        );
        assert_eq!(
            sha256_hex(&staged("share/licenses/nvattest/LICENSE")),
            fixture.pins.license.sha256
        );
        // Runtime DLLs are the MSVC component's; the verifier stages none.
        assert!(
            plan.keys()
                .all(|dest| !dest.to_ascii_lowercase().ends_with(".dll"))
        );
    }

    #[test]
    fn nvattest_inventory_requires_the_exact_admitted_member_set() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let (_fixture, _written, native) = admitted_nvattest(repo);
        let root = tempfile::tempdir().unwrap();
        let (inventory_path, inventory) = nvattest_inventory(repo, root.path());
        let products = BTreeMap::new();

        let mut missing = inventory.clone();
        let position = missing
            .entry
            .iter()
            .position(|entry| matches!(entry, Entry::WindowsNative { member, .. } if member == "share/ca/ca-bundle.pem"))
            .unwrap();
        missing.entry.remove(position);
        assert!(
            collect_plan(repo, &inventory_path, &missing, &products, &native, &[])
                .err()
                .unwrap()
                .contains("undeclared")
        );

        let mut extra = inventory.clone();
        extra.entry.push(Entry::WindowsNative {
            class: Some(crate::inventory::DeliveryClass::Component),
            component: WindowsNativeComponent::Nvattest,
            member: "bin/msvcp140.dll".into(),
            dest: "bin/msvcp140.dll".into(),
            mode: 0o644,
            targets: vec![WINDOWS_PAYLOAD_TARGET.into()],
        });
        assert!(
            collect_plan(repo, &inventory_path, &extra, &products, &native, &[])
                .err()
                .unwrap()
                .contains("missing admitted native input: Nvattest/bin/msvcp140.dll")
        );
    }

    #[test]
    fn nvattest_inventory_and_notices_match() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let inventory_path = repo.join("core/distribution/inventory.toml");
        let inventory = load_inventory(&inventory_path).unwrap();
        let nvattest_entries: Vec<_> = inventory
            .entry
            .iter()
            .filter_map(|entry| match entry {
                Entry::WindowsNative {
                    component: WindowsNativeComponent::Nvattest,
                    member,
                    dest,
                    targets,
                    ..
                } if targets
                    .iter()
                    .any(|target| target == WINDOWS_PAYLOAD_TARGET) =>
                {
                    Some((member.as_str(), dest.as_str()))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            nvattest_entries,
            vec![
                ("bin/nvattest.exe", "lib/solstone-nvattest/nvattest.exe"),
                ("share/ca/ca-bundle.pem", "share/ca/ca-bundle.pem"),
                ("LICENSE", "share/licenses/nvattest/LICENSE"),
                ("receipt.json", "share/provenance/nvattest/receipt.json"),
                (
                    "build-evidence.json",
                    "share/provenance/nvattest/build-evidence.json"
                ),
                ("validation.log", "share/provenance/nvattest/validation.log"),
            ]
        );
        let notice_entry = inventory.entry.iter().any(|entry| match entry {
            Entry::Copy { source, dest, .. } => {
                source == "core/distribution/nvattest-windows-NOTICES.md"
                    && dest == "share/licenses/nvattest/NOTICES.md"
            }
            _ => false,
        });
        assert!(notice_entry);
    }

    #[test]
    fn case_colliding_dests_refuse_with_colliding_windows_staged_member() {
        let mut plan = Plan::new();
        add_file(
            &mut plan,
            "lib/solstone-native/ced.dll",
            0o755,
            Cow::Borrowed(b"original"),
        )
        .unwrap();
        let err = add_file(
            &mut plan,
            "lib/solstone-native/CED.dll",
            0o755,
            Cow::Borrowed(b"other"),
        )
        .unwrap_err();
        assert!(
            err.contains("colliding Windows staged member: lib/solstone-native/CED.dll"),
            "{err}"
        );
    }

    #[test]
    fn staging_msvc_repetition_and_duplicate_refusal() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let inventory_path = root.path().join("inventory.toml");
        fs::write(root.path().join("empty.list"), b"").unwrap();

        // 1. the three CRT names copy from one admitted buffer onto both private dests, same bytes
        let mut inventory = load_inventory(&repo.join("core/distribution/inventory.toml")).unwrap();
        inventory.payload = "empty.list".into();
        inventory.entry.retain(|entry| {
            matches!(entry, Entry::WindowsNative { component: WindowsNativeComponent::Msvc, member, targets, .. }
                if targets.iter().any(|target| target == WINDOWS_PAYLOAD_TARGET)
                    && (member == "msvcp140.dll" || member == "vcruntime140.dll" || member == "vcruntime140_1.dll"))
        });
        assert_eq!(inventory.entry.len(), 6);
        let products = BTreeMap::new();
        let mut native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();
        native
            .insert(
                WindowsNativeComponent::Msvc,
                "msvcp140.dll",
                b"msvcp_bytes".to_vec(),
            )
            .unwrap();
        native
            .insert(
                WindowsNativeComponent::Msvc,
                "vcruntime140.dll",
                b"vcruntime_bytes".to_vec(),
            )
            .unwrap();
        native
            .insert(
                WindowsNativeComponent::Msvc,
                "vcruntime140_1.dll",
                b"vcruntime1_bytes".to_vec(),
            )
            .unwrap();

        let plan =
            collect_plan(repo, &inventory_path, &inventory, &products, &native, &[]).unwrap();
        assert_eq!(
            plan["lib/solstone-native/msvcp140.dll"].bytes.as_ref(),
            b"msvcp_bytes"
        );
        assert_eq!(
            plan["lib/solstone-nvattest/msvcp140.dll"].bytes.as_ref(),
            b"msvcp_bytes"
        );
        assert_eq!(
            plan["lib/solstone-native/vcruntime140.dll"].bytes.as_ref(),
            b"vcruntime_bytes"
        );
        assert_eq!(
            plan["lib/solstone-nvattest/vcruntime140.dll"]
                .bytes
                .as_ref(),
            b"vcruntime_bytes"
        );
        assert_eq!(
            plan["lib/solstone-native/vcruntime140_1.dll"]
                .bytes
                .as_ref(),
            b"vcruntime1_bytes"
        );
        assert_eq!(
            plan["lib/solstone-nvattest/vcruntime140_1.dll"]
                .bytes
                .as_ref(),
            b"vcruntime1_bytes"
        );

        // 2. a missing admitted input refuses
        let mut missing_native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();
        missing_native
            .insert(
                WindowsNativeComponent::Msvc,
                "vcruntime140.dll",
                b"vcruntime_bytes".to_vec(),
            )
            .unwrap();
        missing_native
            .insert(
                WindowsNativeComponent::Msvc,
                "vcruntime140_1.dll",
                b"vcruntime1_bytes".to_vec(),
            )
            .unwrap();
        let err = collect_plan(
            repo,
            &inventory_path,
            &inventory,
            &products,
            &missing_native,
            &[],
        )
        .err()
        .unwrap();
        assert!(err.contains("missing admitted native input"), "{err}");

        // 3. an admitted member with no inventory row fails the coverage check
        let mut extra_native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();
        extra_native
            .insert(
                WindowsNativeComponent::Msvc,
                "msvcp140.dll",
                b"msvcp_bytes".to_vec(),
            )
            .unwrap();
        extra_native
            .insert(
                WindowsNativeComponent::Msvc,
                "vcruntime140.dll",
                b"vcruntime_bytes".to_vec(),
            )
            .unwrap();
        extra_native
            .insert(
                WindowsNativeComponent::Msvc,
                "vcruntime140_1.dll",
                b"vcruntime1_bytes".to_vec(),
            )
            .unwrap();
        extra_native
            .insert(
                WindowsNativeComponent::Msvc,
                "vcomp140.dll",
                b"vcomp".to_vec(),
            )
            .unwrap();
        let err = collect_plan(
            repo,
            &inventory_path,
            &inventory,
            &products,
            &extra_native,
            &[],
        )
        .err()
        .unwrap();
        assert_eq!(err, "undeclared fresh Cargo or admitted native input");

        // 4. a second non-CRT dest refuses with "duplicate native input mapping"
        let mut inv_dup_non_crt = inventory.clone();
        inv_dup_non_crt.entry = vec![
            Entry::WindowsNative {
                class: Some(DeliveryClass::Component),
                component: WindowsNativeComponent::Ced,
                member: "bin/ced.dll".into(),
                dest: "lib/solstone-native/ced.dll".into(),
                mode: 0o755,
                targets: vec!["windows-x86_64".into()],
            },
            Entry::WindowsNative {
                class: Some(DeliveryClass::Component),
                component: WindowsNativeComponent::Ced,
                member: "bin/ced.dll".into(),
                dest: "lib/solstone-nvattest/ced.dll".into(),
                mode: 0o755,
                targets: vec!["windows-x86_64".into()],
            },
        ];
        let mut ced_native =
            AdmittedWindowsNativeInputs::from_controlled(vec![], WindowsArchitecture::X86_64)
                .unwrap();
        ced_native
            .insert(WindowsNativeComponent::Ced, "bin/ced.dll", b"ced".to_vec())
            .unwrap();
        let err = collect_plan(
            repo,
            &inventory_path,
            &inv_dup_non_crt,
            &products,
            &ced_native,
            &[],
        )
        .err()
        .unwrap();
        assert_eq!(err, "duplicate native input mapping");

        // 5. a third CRT dest refuses with "duplicate native input mapping"
        let mut inv_third_crt = inventory.clone();
        inv_third_crt.entry.push(Entry::WindowsNative {
            class: Some(DeliveryClass::Component),
            component: WindowsNativeComponent::Msvc,
            member: "msvcp140.dll".into(),
            dest: "lib/solstone-native/msvcp140-third.dll".into(),
            mode: 0o644,
            targets: vec!["windows-x86_64".into()],
        });
        let err = collect_plan(
            repo,
            &inventory_path,
            &inv_third_crt,
            &products,
            &native,
            &[],
        )
        .err()
        .unwrap();
        assert_eq!(err, "duplicate native input mapping");
    }

    #[test]
    fn windows_predecessor_refusal_and_identity() {
        let record = solstone_core_assets::windows_predecessor().unwrap();
        assert!(refuse_unupdated_windows_predecessor(&record.candidate_release).is_ok());
        assert!(refuse_unupdated_windows_predecessor(&record.predecessor.windows_release).is_err());
        assert!(refuse_unupdated_windows_predecessor("999.0.0").is_err());
    }
}

#[cfg(test)]
mod architecture_tests {
    use super::*;
    use crate::produce::windows_archives::AdmittedArchiveInput;

    #[test]
    fn mixed_inventory_selects_only_the_admitted_architecture() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap();
        let mut inventory = load_inventory(&repo.join("core/distribution/inventory.toml")).unwrap();
        inventory
            .entry
            .retain(|entry| matches!(entry, Entry::WindowsBuildEvidence { .. }));
        assert_eq!(inventory.entry.len(), 2);
        for entry in &mut inventory.entry {
            if let Entry::WindowsBuildEvidence { dest, targets, .. } = entry
                && targets
                    .iter()
                    .any(|target| target == WindowsArchitecture::Aarch64.target_id())
            {
                *dest = "share/provenance/arm-cargo.json".into();
            }
        }
        let root = tempfile::tempdir().unwrap();
        inventory.payload = "empty.list".into();
        fs::write(root.path().join("empty.list"), b"").unwrap();
        let products = BTreeMap::new();
        for architecture in WindowsArchitecture::ALL {
            let native =
                AdmittedWindowsNativeInputs::from_controlled(vec![], architecture).unwrap();
            let plan = collect_plan(
                repo,
                &root.path().join("inventory.toml"),
                &inventory,
                &products,
                &native,
                b"original evidence",
            )
            .unwrap();
            let expected = match architecture {
                WindowsArchitecture::X86_64 => "share/provenance/cargo-evidence.json",
                WindowsArchitecture::Aarch64 => "share/provenance/arm-cargo.json",
            };
            assert_eq!(
                plan.keys().map(String::as_str).collect::<Vec<_>>(),
                [expected]
            );
        }
    }

    #[test]
    fn pe_closure_and_manifest_keep_the_selected_architecture() {
        for architecture in WindowsArchitecture::ALL {
            let mut image = crate::pe_dependencies::tests::image();
            let pe = u32::from_le_bytes(image[0x3c..0x40].try_into().unwrap()) as usize;
            image[pe + 4..pe + 6].copy_from_slice(&architecture.pe_machine().to_le_bytes());
            let mut plan = Plan::new();
            add_file(&mut plan, "bin/fixture.dll", 0o644, Cow::Owned(image)).unwrap();
            inspect_plan_runtime_closure(&plan, architecture).unwrap();
            let foreign = WindowsArchitecture::ALL
                .into_iter()
                .find(|other| *other != architecture)
                .unwrap();
            assert!(inspect_plan_runtime_closure(&plan, foreign).is_err());
            let root = tempfile::tempdir().unwrap();
            write_plan(root.path(), &plan).unwrap();
            let bytes = render_checked_manifest(
                root.path(),
                &plan,
                &"a".repeat(40),
                &"b".repeat(64),
                architecture,
            )
            .unwrap();
            let manifest: crate::windows_payload::WindowsPayloadManifest =
                serde_json::from_slice(&bytes).unwrap();
            assert_eq!(manifest.target, architecture.target_id());
        }
    }

    #[test]
    fn retained_binary_inputs_cannot_cross_native_set_architecture() {
        for expected in WindowsArchitecture::ALL {
            let foreign = if expected == WindowsArchitecture::X86_64 {
                WindowsArchitecture::Aarch64
            } else {
                WindowsArchitecture::X86_64
            };
            let input = |architecture| AdmittedArchiveInput {
                architecture: Some(architecture),
                component: WindowsNativeComponent::Msvc,
                members: BTreeMap::from([("fixture.dll".into(), vec![1])]),
            };
            assert!(
                AdmittedWindowsNativeInputs::from_controlled(vec![], expected)
                    .unwrap()
                    .with_archives(vec![input(expected)])
                    .is_ok()
            );
            assert!(
                AdmittedWindowsNativeInputs::from_controlled(vec![], expected)
                    .unwrap()
                    .with_archives(vec![input(foreign)])
                    .is_err()
            );
        }
    }
}
