// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Unit and controlled-loopback tests for `solstone-core-speech-component`.

#![cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]

use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use std::time::Duration;

use solstone_core_journal_io::{LockOptions, hold_lock};
use solstone_core_speech_wire::{
    AdapterKind, COMPONENT_MANIFEST_FILENAME, COMPONENT_MANIFEST_SCHEMA, ComponentMember,
    ComponentMemberRole, HelperProtocol, PROTOCOL_VERSION, SpeechComponentManifest, sha256_hex,
};
use tempfile::tempdir;

use crate::extract::{ExtractError, extract_and_verify_archive};
use crate::paths::{fetch_archive_path, install_lock_path, use_lock_path};
use crate::*;

struct SampleComponent {
    spec: SpeechComponentSpec,
    manifest_bytes: Vec<u8>,
    files: BTreeMap<String, (Vec<u8>, bool)>,
}

fn build_sample_component(target: &str, with_notices_subdir: bool, tag: &str) -> SampleComponent {
    let is_windows = target.starts_with("windows-");
    let worker_name = if is_windows {
        "solstone-speech-worker.exe"
    } else {
        "solstone-speech-worker"
    };
    let ort_name = if is_windows {
        "onnxruntime.dll"
    } else if target.starts_with("macos-") {
        "libonnxruntime.1.31.0.dylib"
    } else {
        "libonnxruntime.so.1.31.0"
    };
    let notice_prefix = if with_notices_subdir { "notices/" } else { "" };

    let mut files: BTreeMap<String, (Vec<u8>, bool)> = BTreeMap::new();
    files.insert(
        worker_name.to_owned(),
        (format!("worker-binary-{target}-{tag}").into_bytes(), true),
    );
    files.insert(
        ort_name.to_owned(),
        (
            format!("ort-shared-lib-{target}-{tag}").into_bytes(),
            !is_windows,
        ),
    );
    if is_windows {
        files.insert(
            "vcruntime140.dll".to_owned(),
            (format!("msvc-crt-{tag}").into_bytes(), false),
        );
    }
    files.insert(
        format!("{notice_prefix}LICENSE.txt"),
        (format!("AGPL-3.0-only {tag}\n").into_bytes(), false),
    );
    files.insert(
        format!("{notice_prefix}THIRD-PARTY-NOTICES.txt"),
        (format!("Notices {tag}\n").into_bytes(), false),
    );
    files.insert(
        format!("{notice_prefix}SOURCE-DIRECTIONS.md"),
        (format!("Source directions {tag}\n").into_bytes(), false),
    );

    let mut manifest_files = Vec::new();
    for (path, (bytes, executable)) in &files {
        let role = if path == worker_name {
            ComponentMemberRole::WorkerExecutable
        } else if path == ort_name {
            ComponentMemberRole::OnnxRuntimeLibrary
        } else if path == "vcruntime140.dll" {
            ComponentMemberRole::CrtRuntimeLibrary
        } else if path.ends_with("LICENSE.txt") {
            ComponentMemberRole::License
        } else if path.ends_with("THIRD-PARTY-NOTICES.txt") {
            ComponentMemberRole::ThirdPartyNotices
        } else {
            ComponentMemberRole::SourceDirections
        };
        manifest_files.push(ComponentMember {
            role,
            path: path.clone(),
            bytes: bytes.len() as u64,
            sha256: sha256_hex(bytes),
            executable: *executable,
        });
    }

    let manifest = SpeechComponentManifest {
        schema: COMPONENT_MANIFEST_SCHEMA.to_owned(),
        component_id: "solstone-speech-worker".to_owned(),
        target: target.to_owned(),
        helper_protocol: HelperProtocol::SpeechWorkerV1,
        protocol_version: PROTOCOL_VERSION,
        adapters: vec![AdapterKind::SherpaNemoCtcV1],
        worker_version: format!("0.1.0-{tag}"),
        sherpa_onnx_version: "1.12.23".to_owned(),
        onnxruntime_version: "1.31.0".to_owned(),
        min_os: "test-os".to_owned(),
        compiler: "rustc-test".to_owned(),
        provider: "cpu".to_owned(),
        enabled_ops: "minimal".to_owned(),
        compressed_bytes: None,
        files: manifest_files,
    };

    let manifest_bytes = serde_json::to_vec_pretty(&manifest).expect("serialize manifest");
    let spec = SpeechComponentSpec::from_manifest_json(&manifest_bytes).expect("valid spec");
    SampleComponent {
        spec,
        manifest_bytes,
        files,
    }
}

fn write_installed_component(data_root: &Path, sample: &SampleComponent) {
    let dir = sample.spec.component_dir(data_root);
    fs::create_dir_all(&dir).expect("create component dir");
    fs::write(
        dir.join(COMPONENT_MANIFEST_FILENAME),
        &sample.manifest_bytes,
    )
    .expect("manifest");
    for (rel, (bytes, executable)) in &sample.files {
        let dest = dir.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(&dest, bytes).expect("write member");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if *executable { 0o755 } else { 0o644 };
            fs::set_permissions(&dest, fs::Permissions::from_mode(mode)).expect("chmod");
        }
        #[cfg(not(unix))]
        let _ = executable;
    }
}

fn write_bound_partial(
    data_root: &Path,
    archive_sha256: &str,
    total_size: u64,
    format: ComponentArchiveFormat,
    prefix: &[u8],
) {
    let dest = fetch_archive_path(data_root, archive_sha256, format);
    let parent = dest.parent().expect("parent");
    fs::create_dir_all(parent).expect("create fetch parent");
    let name = dest.file_name().and_then(|n| n.to_str()).expect("utf8");
    let partial = parent.join(format!(".{name}.{archive_sha256}.part"));
    let meta = partial.with_extension("part.json");
    fs::write(&partial, prefix).expect("write partial");
    let binding = serde_json::json!({
        "sha256": archive_sha256,
        "size_bytes": total_size,
        "destination_name": name,
        "representation": "identity",
    });
    fs::write(&meta, serde_json::to_vec(&binding).expect("json")).expect("write binding");
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn build_tar_bytes(sample: &SampleComponent, explicit_notices_dir: bool) -> Vec<u8> {
    let mut tar_buf = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_buf);
        let mut mhdr = tar::Header::new_gnu();
        mhdr.set_size(sample.manifest_bytes.len() as u64);
        mhdr.set_mode(0o644);
        mhdr.set_cksum();
        builder
            .append_data(
                &mut mhdr,
                COMPONENT_MANIFEST_FILENAME,
                sample.manifest_bytes.as_slice(),
            )
            .expect("append manifest");

        if explicit_notices_dir {
            let mut dhdr = tar::Header::new_gnu();
            dhdr.set_entry_type(tar::EntryType::Directory);
            dhdr.set_size(0);
            dhdr.set_mode(0o755);
            dhdr.set_cksum();
            builder
                .append_data(&mut dhdr, "notices/", std::io::empty())
                .expect("append notices dir");
        }

        for (rel, (bytes, executable)) in &sample.files {
            let mut hdr = tar::Header::new_gnu();
            hdr.set_size(bytes.len() as u64);
            hdr.set_mode(if *executable { 0o755 } else { 0o644 });
            hdr.set_cksum();
            builder
                .append_data(&mut hdr, rel, bytes.as_slice())
                .expect("append member");
        }
        builder.finish().expect("finish tar");
    }
    tar_buf
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn compress_zst_with_checksum(tar_bytes: &[u8]) -> Vec<u8> {
    ruzstd::encoding::compress_to_vec(tar_bytes, ruzstd::encoding::CompressionLevel::Fastest)
}

/// Craft a minimal valid RFC 8878 single-frame Zstandard stream using uncompressed
/// raw blocks (optionally omitting the XXH64 content checksum).
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn build_raw_zst_frame_without_checksum(payload: &[u8], window_descriptor: u8) -> Vec<u8> {
    let mut out = Vec::new();
    // Magic number: 0xFD2FB528 little-endian
    out.extend_from_slice(&[0x28, 0xB5, 0x2F, 0xFD]);
    // Frame_Header_Descriptor: Single_Segment=0, Content_Checksum=0, Dict_ID=0
    out.push(0x00);
    // Window_Descriptor
    out.push(window_descriptor);
    // Emit payload in <= 128 KiB raw blocks (block_type = 0).
    let max_block = 128 * 1024usize;
    let chunks: Vec<&[u8]> = if payload.is_empty() {
        vec![&[]]
    } else {
        payload.chunks(max_block).collect()
    };
    for (idx, chunk) in chunks.iter().enumerate() {
        let is_last = u32::from(idx + 1 == chunks.len());
        let block_size = u32::try_from(chunk.len()).expect("block len");
        let hdr = is_last | (block_size << 3);
        out.extend_from_slice(&hdr.to_le_bytes()[..3]);
        out.extend_from_slice(chunk);
    }
    out
}

fn build_zip_bytes(sample: &SampleComponent, explicit_notices_dir: bool) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let file_opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o644);
        writer
            .start_file(COMPONENT_MANIFEST_FILENAME, file_opts)
            .expect("start manifest");
        writer
            .write_all(&sample.manifest_bytes)
            .expect("write manifest");

        if explicit_notices_dir {
            let dir_opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .unix_permissions(0o755);
            writer
                .add_directory("notices/", dir_opts)
                .expect("add notices dir");
        }

        for (rel, (bytes, executable)) in &sample.files {
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .unix_permissions(if *executable { 0o755 } else { 0o644 });
            writer.start_file(rel, opts).expect("start member");
            writer.write_all(bytes).expect("write member");
        }
        writer.finish().expect("finish zip");
    }
    cursor.into_inner()
}

#[cfg(all(
    feature = "full-tests",
    feature = "runtime-fetch-test",
    any(target_os = "linux", target_os = "macos")
))]
fn build_host_archive(sample: &SampleComponent) -> Vec<u8> {
    let tar = build_tar_bytes(sample, false);
    compress_zst_with_checksum(&tar)
}

#[cfg(all(feature = "full-tests", feature = "runtime-fetch-test", windows))]
fn build_host_archive(sample: &SampleComponent) -> Vec<u8> {
    build_zip_bytes(sample, false)
}

fn host_target_str() -> &'static str {
    host_component_target().expect("desktop test target")
}

fn other_target_str() -> &'static str {
    if host_target_str() == "linux-x86_64" {
        "macos-arm64"
    } else {
        "linux-x86_64"
    }
}

#[test]
fn spec_validation_and_fetch_handle_guards() {
    let sample = build_sample_component(host_target_str(), false, "v1");
    assert_eq!(
        sample.spec.manifest_sha256(),
        sha256_hex(&sample.manifest_bytes)
    );
    assert_eq!(
        sample.spec.manifest_raw_bytes_len(),
        sample.manifest_bytes.len() as u64
    );

    // Reject empty and oversized manifests.
    assert_eq!(
        SpeechComponentSpec::from_manifest_json(b""),
        Err("speech_runtime_manifest_pin_invalid")
    );
    let oversized =
        vec![b' '; (solstone_core_speech_wire::MAX_COMPONENT_MANIFEST_BYTES + 1) as usize];
    assert_eq!(
        SpeechComponentSpec::from_manifest_json(&oversized),
        Err("speech_runtime_manifest_pin_invalid")
    );

    // Reject unknown target.
    let mut bad_manifest = sample.spec.manifest().clone();
    bad_manifest.target = "freebsd-x86_64".to_owned();
    let bad_bytes = serde_json::to_vec(&bad_manifest).expect("json");
    assert_eq!(
        SpeechComponentSpec::from_manifest_json(&bad_bytes),
        Err("speech_runtime_manifest_pin_invalid")
    );

    // Reject invalid archive pins (zero size, uppercase hex, bad length).
    let good_sha = "a".repeat(64);
    let upper_sha = "A".repeat(64);
    assert_eq!(
        sample.spec.clone().with_archive_pin(0, good_sha.clone()),
        Err("speech_runtime_manifest_pin_invalid")
    );
    assert_eq!(
        sample.spec.clone().with_archive_pin(1024, upper_sha),
        Err("speech_runtime_manifest_pin_invalid")
    );
    assert_eq!(
        sample.spec.clone().with_archive_pin(1024, "short"),
        Err("speech_runtime_manifest_pin_invalid")
    );
    let pinned = sample
        .spec
        .clone()
        .with_archive_pin(2048, good_sha.clone())
        .expect("valid archive pin");
    assert_eq!(pinned.archive_bytes(), Some(2048));
    assert_eq!(pinned.archive_sha256(), Some(good_sha.as_str()));

    // Reject compressed_bytes conflict.
    let mut cb_manifest = sample.spec.manifest().clone();
    cb_manifest.compressed_bytes = Some(4096);
    let cb_bytes = serde_json::to_vec(&cb_manifest).expect("json");
    let cb_spec = SpeechComponentSpec::from_manifest_json(&cb_bytes).expect("cb spec");
    assert_eq!(
        cb_spec.with_archive_pin(2048, good_sha),
        Err("speech_runtime_manifest_pin_invalid")
    );

    #[cfg(feature = "runtime-fetch-test")]
    {
        let ext = sample.spec.archive_format().extension();
        let valid_key: &'static str =
            Box::leak(format!("components/speech-worker/test{ext}").into_boxed_str());
        let good_h = solstone_core_assets::runtime_fetch_handle_fixture(
            "speech-worker",
            valid_key,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            4096,
        );
        assert_eq!(sample.spec.validate_fetch_handle(&good_h), Ok(()));

        // Reject uppercase SHA, wrong extension, and origin_key traversal/injection.
        let bad_cases = [
            (
                valid_key,
                "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB",
                4096,
            ),
            (
                "components/speech-worker/test.tar.gz",
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("../escape/test{ext}").into_boxed_str()) as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("/abs/test{ext}").into_boxed_str()) as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("a\\b{ext}").into_boxed_str()) as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("https://evil/test{ext}").into_boxed_str()) as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("components/evil#frag{ext}").into_boxed_str()) as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("components/evil?q=1{ext}").into_boxed_str()) as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("components/user@host/test{ext}").into_boxed_str())
                    as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                Box::leak(format!("components/evil space{ext}").into_boxed_str()) as &'static str,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                4096,
            ),
            (
                valid_key,
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                0,
            ),
        ];
        for (key, sha, sz) in bad_cases {
            let h =
                solstone_core_assets::runtime_fetch_handle_fixture("speech-worker", key, sha, sz);
            assert_eq!(
                sample.spec.validate_fetch_handle(&h),
                Err("speech_runtime_manifest_pin_invalid"),
                "expected refusal for key={key} sha={sha} sz={sz}"
            );
        }
    }
}

#[test]
fn inspect_and_plan_empty_host_zero_writes_and_partial_without_handle() {
    let tmp = tempdir().expect("tempdir");
    let data_root = tmp.path().join("data");
    let cache_root = tmp.path().join("cache");
    fs::create_dir_all(&data_root).expect("data_root");

    let archive_sha = "c".repeat(64);
    let archive_len = 10_852_023u64;
    let sample = build_sample_component(host_target_str(), false, "cold");
    let spec = sample
        .spec
        .clone()
        .with_archive_pin(archive_len, archive_sha.clone())
        .expect("pin");

    let installer = SpeechComponentInstaller::new();
    let plan = installer.plan(&data_root, &spec, None, Some(&cache_root));
    assert_eq!(plan.status, ComponentInspectStatus::Absent);
    assert_eq!(plan.archive_bytes, Some(archive_len));
    assert_eq!(plan.retained_partial_bytes, 0);
    assert_eq!(plan.incremental_network_bytes, Some(archive_len));
    assert_eq!(plan.unpacked_bytes, spec.unpacked_bytes());
    assert_eq!(
        plan.required_disk_bytes,
        archive_len + spec.unpacked_bytes() + COMPONENT_DISK_HEADROOM_BYTES
    );
    assert!(plan.required_disk_bytes > archive_len);
    assert!(!data_root.join(COMPONENTS_SUBDIR).exists());
    assert!(!cache_root.exists());

    // Seed a bound partial and verify `plan()` with `fetch_handle == None` detects it cleanly.
    let partial_prefix = vec![0x42u8; 4096];
    write_bound_partial(
        &data_root,
        &archive_sha,
        archive_len,
        spec.archive_format(),
        &partial_prefix,
    );
    let resumed_plan = installer.plan(&data_root, &spec, None, Some(&cache_root));
    assert_eq!(resumed_plan.status, ComponentInspectStatus::Absent);
    assert_eq!(resumed_plan.retained_partial_bytes, 4096);
    assert_eq!(
        resumed_plan.incremental_network_bytes,
        Some(archive_len - 4096)
    );
    assert_eq!(
        resumed_plan.required_disk_bytes,
        (archive_len - 4096) + spec.unpacked_bytes() + COMPONENT_DISK_HEADROOM_BYTES
    );
    assert!(!components_root(&data_root).join(".locks").exists());
}

#[test]
fn inspect_classifies_installed_and_repairable_tamper_variants() {
    let tmp = tempdir().expect("tempdir");
    let data_root = tmp.path().join("data");
    let cache_root = tmp.path().join("cache");
    fs::create_dir_all(&data_root).expect("data_root");

    let sample = build_sample_component(host_target_str(), false, "tamper");
    let spec = sample
        .spec
        .clone()
        .with_archive_pin(4096, "d".repeat(64))
        .expect("pin");
    write_installed_component(&data_root, &sample);

    let installer = SpeechComponentInstaller::new();
    let plan = installer.plan(&data_root, &spec, None, Some(&cache_root));
    assert!(matches!(plan.status, ComponentInspectStatus::Installed(_)));
    assert_eq!(plan.incremental_network_bytes, Some(0));
    assert_eq!(plan.required_disk_bytes, 0);

    // 1) Re-formatted manifest (identical JSON, different raw bytes SHA-256).
    let dir = spec.component_dir(&data_root);
    let compact = serde_json::to_vec(spec.manifest()).expect("compact json");
    assert_ne!(compact, sample.manifest_bytes);
    fs::write(dir.join(COMPONENT_MANIFEST_FILENAME), compact).expect("rewrite manifest");
    assert_eq!(
        installer.inspect(&data_root, &spec, Some(&cache_root)),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_manifest_mismatch",
            repairable: true,
        }
    );
    fs::write(
        dir.join(COMPONENT_MANIFEST_FILENAME),
        &sample.manifest_bytes,
    )
    .expect("restore");

    // 2) Single-byte same-size tamper inside worker binary.
    let worker_name = spec
        .manifest()
        .files
        .iter()
        .find(|m| m.role == ComponentMemberRole::WorkerExecutable)
        .expect("worker")
        .path
        .clone();
    let worker_path = dir.join(&worker_name);
    let mut worker_bytes = fs::read(&worker_path).expect("read worker");
    worker_bytes[0] ^= 0xFF;
    fs::write(&worker_path, &worker_bytes).expect("tamper worker");
    assert_eq!(
        installer.inspect(&data_root, &spec, Some(&cache_root)),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_component_invalid",
            repairable: true,
        }
    );
    worker_bytes[0] ^= 0xFF;
    fs::write(&worker_path, &worker_bytes).expect("restore worker");

    // 3) Unix missing execute permission on executable member.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&worker_path, fs::Permissions::from_mode(0o644)).expect("chmod 644");
        assert_eq!(
            installer.inspect(&data_root, &spec, Some(&cache_root)),
            ComponentInspectStatus::Invalid {
                code: "speech_runtime_component_invalid",
                repairable: true,
            }
        );
        fs::set_permissions(&worker_path, fs::Permissions::from_mode(0o755)).expect("chmod 755");
    }

    // 4) Extra undeclared file inside component dir.
    fs::write(dir.join("rogue.txt"), b"rogue").expect("write rogue");
    assert_eq!(
        installer.inspect(&data_root, &spec, Some(&cache_root)),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_component_invalid",
            repairable: true,
        }
    );
    fs::remove_file(dir.join("rogue.txt")).expect("rm rogue");

    // 5) Missing member.
    fs::remove_file(&worker_path).expect("rm worker");
    assert_eq!(
        installer.inspect(&data_root, &spec, Some(&cache_root)),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_component_invalid",
            repairable: true,
        }
    );

    // 6) Plain file instead of directory at `<manifest_sha256>`.
    fs::remove_dir_all(&dir).expect("rm dir");
    fs::write(&dir, b"not-a-dir").expect("write file at target");
    assert_eq!(
        installer.inspect(&data_root, &spec, Some(&cache_root)),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_component_invalid",
            repairable: true,
        }
    );
}

#[test]
fn inspect_rejects_structural_mismatches_and_allows_symlinked_os_parent() {
    let tmp = tempdir().expect("tempdir");
    let data_root = tmp.path().join("data");
    fs::create_dir_all(&data_root).expect("data_root");

    // Wrong target.
    let wrong = build_sample_component(other_target_str(), false, "wrong");
    assert_eq!(
        inspect_component(&data_root, &wrong.spec, None),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_target_mismatch",
            repairable: false,
        }
    );

    let sample = build_sample_component(host_target_str(), false, "roots");

    // Relative data_root.
    assert_eq!(
        inspect_component(Path::new("relative/data"), &sample.spec, None),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_roots_overlap",
            repairable: false,
        }
    );

    // cache_root == components_root and cache_root inside `.staging`.
    let comp_root = components_root(&data_root);
    assert_eq!(
        inspect_component(&data_root, &sample.spec, Some(&comp_root)),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_roots_overlap",
            repairable: false,
        }
    );
    assert_eq!(
        inspect_component(&data_root, &sample.spec, Some(&comp_root.join(".staging"))),
        ComponentInspectStatus::Invalid {
            code: "speech_runtime_roots_overlap",
            repairable: false,
        }
    );

    // Case-varied overlap on APFS/NTFS.
    #[cfg(any(target_os = "macos", windows))]
    {
        let upper_cache = data_root
            .join("COMPONENTS")
            .join("SPEECH-WORKER")
            .join("Sub");
        assert_eq!(
            inspect_component(&data_root, &sample.spec, Some(&upper_cache)),
            ComponentInspectStatus::Invalid {
                code: "speech_runtime_roots_overlap",
                repairable: false,
            }
        );
    }

    // Unix symlink checks: symlinked `components` ancestor, symlinked `cache_root`,
    // and symlinked OS parent ABOVE `data_root` (simulating macOS `/var -> /private/var`).
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        // Symlinked cache_root rejected consistently pre-download.
        let real_cache = tmp.path().join("real-cache");
        let link_cache = tmp.path().join("link-cache");
        fs::create_dir_all(&real_cache).expect("real_cache");
        symlink(&real_cache, &link_cache).expect("symlink cache");
        assert_eq!(
            inspect_component(&data_root, &sample.spec, Some(&link_cache)),
            ComponentInspectStatus::Invalid {
                code: "speech_runtime_roots_overlap",
                repairable: false,
            }
        );

        // Symlinked `components` ancestor rejected.
        let decoys = tmp.path().join("decoy-components");
        fs::create_dir_all(&decoys).expect("decoys");
        symlink(&decoys, data_root.join(COMPONENTS_SUBDIR)).expect("symlink components");
        assert_eq!(
            inspect_component(&data_root, &sample.spec, Some(&real_cache)),
            ComponentInspectStatus::Invalid {
                code: "speech_runtime_ancestor_symlink",
                repairable: false,
            }
        );

        // Symlinked OS parent ABOVE `data_root` and `cache_root` MUST succeed!
        let real_parent = tmp.path().join("private-var");
        let link_parent = tmp.path().join("var-link");
        fs::create_dir_all(real_parent.join("data")).expect("real data");
        fs::create_dir_all(real_parent.join("cache")).expect("real cache");
        symlink(&real_parent, &link_parent).expect("symlink parent");
        assert_eq!(
            inspect_component(
                &link_parent.join("data"),
                &sample.spec,
                Some(&link_parent.join("cache"))
            ),
            ComponentInspectStatus::Absent
        );
    }
}

#[test]
fn acquire_use_lease_absent_shared_and_exclusive_contention() {
    let tmp = tempdir().expect("tempdir");
    let data_root = tmp.path().join("data");
    let cache_root = tmp.path().join("cache");
    fs::create_dir_all(&data_root).expect("data_root");

    let sample = build_sample_component(host_target_str(), false, "lease");

    // Absent component fails with speech_runtime_missing and creates zero `.locks/`.
    assert_eq!(
        acquire_use_lease(&data_root, &sample.spec, Some(&cache_root)).unwrap_err(),
        "speech_runtime_missing"
    );
    assert!(!data_root.join(COMPONENTS_SUBDIR).exists());

    // Valid component: two concurrent shared leases succeed simultaneously.
    write_installed_component(&data_root, &sample);
    let (v1, lease1) =
        acquire_use_lease(&data_root, &sample.spec, Some(&cache_root)).expect("lease1");
    let (v2, lease2) =
        acquire_use_lease(&data_root, &sample.spec, Some(&cache_root)).expect("lease2");
    assert_eq!(v1.root, v2.root);
    assert_eq!(lease1.manifest_sha256(), sample.spec.manifest_sha256());
    let expected_sidecar = components_root(&data_root)
        .join(".locks")
        .join(format!("{}.use.lock", sample.spec.manifest_sha256()));
    assert!(
        expected_sidecar.is_file(),
        "expected sidecar at {}",
        expected_sidecar.display()
    );
    drop(lease1);
    drop(lease2);

    // Exclusive C2 lock causes acquire_use_lease_with_timeout to return speech_runtime_busy.
    let c2_target = use_lock_path(&data_root, sample.spec.manifest_sha256());
    let excl = hold_lock(
        &c2_target,
        LockOptions {
            timeout: Duration::ZERO,
            ..LockOptions::default()
        },
    )
    .expect("hold exclusive C2");
    assert_eq!(
        acquire_use_lease_with_timeout(&data_root, &sample.spec, Some(&cache_root), Duration::ZERO)
            .unwrap_err(),
        "speech_runtime_busy"
    );
    drop(excl);

    // Once exclusive C2 drops, shared lease succeeds again.
    let (_v3, _lease3) = acquire_use_lease(&data_root, &sample.spec, Some(&cache_root))
        .expect("lease after excl drop");
}

#[test]
fn removing_a_component_takes_every_trace_of_it_and_nothing_else() {
    let tmp = tempdir().expect("tempdir");
    let data_root = tmp.path().join("data");
    let old = build_sample_component(host_target_str(), false, "old");
    let old = SampleComponent {
        spec: old
            .spec
            .clone()
            .with_archive_pin(4_096, "a".repeat(64))
            .expect("archive pin"),
        ..old
    };
    let kept = build_sample_component(host_target_str(), false, "kept");
    let root = components_root(&data_root);

    assert_eq!(
        remove_component(&data_root, &old.spec),
        Ok(ComponentRemoval::Absent)
    );
    assert!(!data_root.exists(), "an absent component creates nothing");

    write_installed_component(&data_root, &kept);
    let kept_fetch = root.join(".fetch").join("b".repeat(16));
    let kept_staging = root
        .join(".staging")
        .join(format!("{}-1", kept.spec.manifest_sha256()));
    fs::create_dir_all(&kept_fetch).expect("kept fetch");
    fs::create_dir_all(&kept_staging).expect("kept staging");

    let archive = fetch_archive_path(&data_root, &"a".repeat(64), old.spec.archive_format());
    let staged = root
        .join(".staging")
        .join(format!("{}-7-8-9", old.spec.manifest_sha256()));
    let write_partial = || {
        fs::create_dir_all(archive.parent().expect("parent")).expect("fetch dir");
        fs::write(archive.with_extension("part"), b"half").expect("partial");
    };
    let write_staged = || {
        fs::create_dir_all(staged.join("notices")).expect("staged dir");
        fs::write(staged.join("notices/LICENSE.txt"), b"x").expect("staged file");
    };
    let write_installed = || write_installed_component(&data_root, &old);
    // Each trace is enough on its own to be found and removed.
    for write in [
        &write_partial as &dyn Fn(),
        &write_staged as &dyn Fn(),
        &write_installed as &dyn Fn(),
    ] {
        write();
        assert_eq!(
            remove_component(&data_root, &old.spec),
            Ok(ComponentRemoval::Removed)
        );
        assert!(!archive.parent().expect("parent").exists());
        assert!(!staged.exists());
        assert!(!old.spec.component_dir(&data_root).exists());
    }

    assert!(matches!(
        inspect_component(&data_root, &kept.spec, None),
        ComponentInspectStatus::Installed(_)
    ));
    assert!(kept_fetch.exists());
    assert!(kept_staging.exists());
}

#[test]
fn a_component_in_use_or_being_installed_is_not_removed() {
    let tmp = tempdir().expect("tempdir");
    let data_root = tmp.path().join("data");
    let sample = build_sample_component(host_target_str(), false, "busy");
    write_installed_component(&data_root, &sample);
    let installed = || {
        matches!(
            inspect_component(&data_root, &sample.spec, None),
            ComponentInspectStatus::Installed(_)
        )
    };

    let (_verified, lease) =
        acquire_use_lease(&data_root, &sample.spec, None).expect("shared lease");
    assert_eq!(
        remove_component(&data_root, &sample.spec),
        Ok(ComponentRemoval::InUse)
    );
    assert!(installed());
    drop(lease);

    let install = hold_lock(
        install_lock_path(&data_root),
        LockOptions {
            timeout: Duration::ZERO,
            ..LockOptions::default()
        },
    )
    .expect("install lock");
    assert_eq!(
        remove_component(&data_root, &sample.spec),
        Ok(ComponentRemoval::InUse)
    );
    assert!(installed());
    drop(install);

    assert_eq!(
        remove_component(&data_root, &sample.spec),
        Ok(ComponentRemoval::Removed)
    );
    assert!(!installed());
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn tar_zst_extractor_happy_paths_flat_and_notices() {
    let tmp = tempdir().expect("tempdir");

    // 1) Flat layout.
    let flat = build_sample_component(host_target_str(), false, "flat");
    let flat_zst = compress_zst_with_checksum(&build_tar_bytes(&flat, false));
    let flat_arch = tmp.path().join("flat.tar.zst");
    let flat_stage = tmp.path().join("stage-flat");
    fs::write(&flat_arch, flat_zst).expect("write flat");
    fs::create_dir_all(&flat_stage).expect("stage flat");
    let v = extract_and_verify_archive(&flat_arch, &flat_stage, &flat.spec, &|| false)
        .expect("flat extract ok");
    assert_eq!(v.manifest, *flat.spec.manifest());
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&v.worker_executable)
                .expect("stat")
                .permissions()
                .mode()
                & 0o777,
            0o755
        );
        assert_eq!(
            fs::metadata(flat_stage.join("LICENSE.txt"))
                .expect("stat")
                .permissions()
                .mode()
                & 0o777,
            0o644
        );
    }

    // 2) `notices/` subdir WITH explicit `notices/` dir entry AND WITHOUT explicit dir entry.
    let nested = build_sample_component(host_target_str(), true, "nested");
    for (label, explicit_dir) in [("with_dir", true), ("without_dir", false)] {
        let zst = compress_zst_with_checksum(&build_tar_bytes(&nested, explicit_dir));
        let arch = tmp.path().join(format!("{label}.tar.zst"));
        let stage = tmp.path().join(format!("stage-{label}"));
        fs::write(&arch, zst).expect("write");
        fs::create_dir_all(&stage).expect("stage");
        let verified = extract_and_verify_archive(&arch, &stage, &nested.spec, &|| false)
            .expect("nested extract ok");
        assert_eq!(verified.manifest, *nested.spec.manifest());
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn tar_zst_extractor_rejects_security_framing_and_bomb_faults() {
    let tmp = tempdir().expect("tempdir");
    let sample = build_sample_component(host_target_str(), false, "sec");
    let valid_tar = build_tar_bytes(&sample, false);
    let valid_zst = compress_zst_with_checksum(&valid_tar);

    let run_expect_err =
        |name: &str, bytes: &[u8], spec: &SpeechComponentSpec, expected: ExtractError| {
            let arch = tmp.path().join(format!("{name}.tar.zst"));
            let stage = tmp.path().join(format!("stage-{name}"));
            fs::write(&arch, bytes).expect("write archive");
            fs::create_dir_all(&stage).expect("stage dir");
            let err = extract_and_verify_archive(&arch, &stage, spec, &|| false).unwrap_err();
            assert_eq!(err, expected, "case {name}");
        };

    // 1) Checksum-less valid zstd frame (Content_Checksum_flag == 0) MUST fail closed.
    let no_cksum = build_raw_zst_frame_without_checksum(&valid_tar, 0x00);
    run_expect_err(
        "no_checksum_frame",
        &no_cksum,
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 2) Corrupted XXH64 checksum bitflip.
    let mut bad_crc = valid_zst.clone();
    let last = bad_crc.len() - 1;
    bad_crc[last] ^= 0x01;
    run_expect_err(
        "bitflip_xxh64",
        &bad_crc,
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 3) Zstd window bomb (> 16 MiB window descriptor: 0xC0 -> 1 << (10 + 24) = 16 GiB?
    // Use window_descriptor = 0x70 => exponent 14 => 1 << 24 = 16 MiB; 0x80 => exponent 16 => 64 MiB!).
    let huge_win = build_raw_zst_frame_without_checksum(b"abc", 0x80);
    run_expect_err(
        "window_bomb_64mib",
        &huge_win,
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 4) Skippable zstd frame (0x184D2A50) before or after data frame.
    let mut skip_before = vec![0x50, 0x2A, 0x4D, 0x18, 0x00, 0x00, 0x00, 0x00];
    skip_before.extend_from_slice(&valid_zst);
    run_expect_err(
        "skippable_before",
        &skip_before,
        &sample.spec,
        ExtractError::Corrupt,
    );

    let mut skip_after = valid_zst.clone();
    skip_after.extend_from_slice(&[0x50, 0x2A, 0x4D, 0x18, 0x00, 0x00, 0x00, 0x00]);
    run_expect_err(
        "skippable_after",
        &skip_after,
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 5) Second concatenated valid zstd frame (single-frame enforcement).
    let mut two_frames = valid_zst.clone();
    two_frames.extend_from_slice(&compress_zst_with_checksum(b""));
    run_expect_err(
        "two_frames",
        &two_frames,
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 6) Trailing garbage after frame EOF.
    let mut trailing = valid_zst.clone();
    trailing.push(0x99);
    run_expect_err(
        "trailing_byte",
        &trailing,
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 7) Non-zero byte inside tar EOF padding.
    let mut dirty_pad_tar = valid_tar.clone();
    dirty_pad_tar.extend_from_slice(&[0u8; 1024]);
    let pad_len = dirty_pad_tar.len();
    dirty_pad_tar[pad_len - 1] = 0x55;
    run_expect_err(
        "nonzero_tar_padding",
        &compress_zst_with_checksum(&dirty_pad_tar),
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 8) Excessive tar zero padding (> MAX_TAR_TRAILING_ZERO_BYTES) & outer stream cap bomb.
    let mut huge_zero_tar = valid_tar.clone();
    huge_zero_tar.extend_from_slice(&vec![0u8; (MAX_TAR_TRAILING_ZERO_BYTES + 8192) as usize]);
    run_expect_err(
        "excessive_tar_zero_padding",
        &compress_zst_with_checksum(&huge_zero_tar),
        &sample.spec,
        ExtractError::Corrupt,
    );

    // 9) Outer max_decoded_bytes stream cap outside member Read::take (oversized PAX header).
    {
        let mut pax_tar = Vec::new();
        {
            let mut b = tar::Builder::new(&mut pax_tar);
            let huge_pax_val = vec![b'x'; (MAX_TAR_TRAILING_ZERO_BYTES + 128 * 1024) as usize];
            let mut phdr = tar::Header::new_ustar();
            phdr.set_entry_type(tar::EntryType::XHeader);
            phdr.set_size(huge_pax_val.len() as u64);
            phdr.set_cksum();
            b.append_data(&mut phdr, "PaxHeaders.0/x", huge_pax_val.as_slice())
                .expect("pax");
            b.finish().expect("finish");
        }
        run_expect_err(
            "outer_pax_stream_cap",
            &compress_zst_with_checksum(&pax_tar),
            &sample.spec,
            ExtractError::Corrupt,
        );
    }

    // 10) Cancellation checked genuinely inside EOF zero-padding drain (after all files exist).
    {
        let mut padded_tar = valid_tar.clone();
        padded_tar.extend_from_slice(&[0u8; 32_768]);
        let arch = tmp.path().join("cancel_pad.tar.zst");
        let stage = tmp.path().join("stage-cancel-pad");
        fs::write(&arch, compress_zst_with_checksum(&padded_tar)).expect("write");
        fs::create_dir_all(&stage).expect("stage");
        let calls_after_all_files = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let stage_for_cb = stage.clone();
        let expected_files: Vec<(String, u64)> = std::iter::once((
            COMPONENT_MANIFEST_FILENAME.to_owned(),
            sample.manifest_bytes.len() as u64,
        ))
        .chain(
            sample
                .files
                .iter()
                .map(|(rel, (bytes, _))| (rel.clone(), bytes.len() as u64)),
        )
        .collect();
        let calls_ref = std::sync::Arc::clone(&calls_after_all_files);
        let err = extract_and_verify_archive(&arch, &stage, &sample.spec, &|| {
            let all_written = expected_files.iter().all(|(rel, expected_len)| {
                fs::metadata(stage_for_cb.join(rel))
                    .map(|m| m.len() == *expected_len)
                    .unwrap_or(false)
            });
            if all_written {
                // Allow tar's own 2-block EOF read to finish first, then cancel inside padding drain.
                let n = calls_ref.fetch_add(1, std::sync::atomic::Ordering::AcqRel) + 1;
                n >= 3
            } else {
                false
            }
        })
        .unwrap_err();
        assert_eq!(err, ExtractError::Cancelled);
        assert!(
            calls_after_all_files.load(std::sync::atomic::Ordering::Acquire) >= 3,
            "cancel must fire during EOF padding drain after all members were written"
        );
    }

    // 11) Symlink, hardlink, FIFO, XGlobalHeader, unexpected `notices/` dir, `../` traversal,
    //     absolute path, backslash path, undeclared member, duplicate member, member SHA mismatch.
    let build_with_extra = |inject: &dyn Fn(&mut tar::Builder<&mut Vec<u8>>)| -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut buf);
            let mut mhdr = tar::Header::new_gnu();
            mhdr.set_size(sample.manifest_bytes.len() as u64);
            mhdr.set_mode(0o644);
            mhdr.set_cksum();
            builder
                .append_data(
                    &mut mhdr,
                    COMPONENT_MANIFEST_FILENAME,
                    sample.manifest_bytes.as_slice(),
                )
                .expect("manifest");
            inject(&mut builder);
            for (rel, (bytes, executable)) in &sample.files {
                let mut hdr = tar::Header::new_gnu();
                hdr.set_size(bytes.len() as u64);
                hdr.set_mode(if *executable { 0o755 } else { 0o644 });
                hdr.set_cksum();
                builder
                    .append_data(&mut hdr, rel, bytes.as_slice())
                    .expect("member");
            }
            builder.finish().expect("finish");
        }
        compress_zst_with_checksum(&buf)
    };

    run_expect_err(
        "symlink_entry",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(tar::EntryType::Symlink);
            h.set_size(0);
            b.append_link(&mut h, "evil-link", "/etc/passwd").unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );
    run_expect_err(
        "hardlink_entry",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(tar::EntryType::Link);
            h.set_size(0);
            b.append_link(&mut h, "evil-hard", COMPONENT_MANIFEST_FILENAME)
                .unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );
    run_expect_err(
        "fifo_entry",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(tar::EntryType::Fifo);
            h.set_size(0);
            h.set_cksum();
            b.append_data(&mut h, "evil-fifo", std::io::empty())
                .unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );
    run_expect_err(
        "xglobal_header",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_ustar();
            h.set_entry_type(tar::EntryType::XGlobalHeader);
            let data = b"11 foo=bar\n";
            h.set_size(data.len() as u64);
            h.set_cksum();
            b.append_data(&mut h, "pax_global_header", &data[..])
                .unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );
    run_expect_err(
        "unexpected_notices_dir",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(tar::EntryType::Directory);
            h.set_size(0);
            h.set_cksum();
            b.append_data(&mut h, "notices/", std::io::empty()).unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );
    run_expect_err(
        "undeclared_file",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_gnu();
            h.set_size(4);
            h.set_cksum();
            b.append_data(&mut h, "extra.bin", &b"evil"[..]).unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );
    run_expect_err(
        "case_colliding_member",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_gnu();
            h.set_size(4);
            h.set_cksum();
            b.append_data(&mut h, "license.txt", &b"evil"[..]).unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );
    run_expect_err(
        "backslash_path",
        &build_with_extra(&|b| {
            let mut h = tar::Header::new_gnu();
            h.set_size(4);
            h.set_cksum();
            b.append_data(&mut h, "notices\\evil.txt", &b"evil"[..])
                .unwrap();
        }),
        &sample.spec,
        ExtractError::Corrupt,
    );

    // Raw-header traversal (`../escape`) & absolute path (`/etc/escape`) bypassing tar::Builder checks.
    for (label, raw_name) in [
        ("parent_traversal", b"../escape.bin" as &[u8]),
        ("abs_path", b"/abs.bin"),
    ] {
        let mut raw_tar = Vec::new();
        let mut hdr = tar::Header::new_gnu();
        hdr.set_entry_type(tar::EntryType::Regular);
        hdr.set_size(4);
        hdr.set_mode(0o644);
        hdr.as_mut_bytes()[..raw_name.len()].copy_from_slice(raw_name);
        hdr.as_mut_bytes()[raw_name.len()] = 0;
        hdr.set_cksum();
        raw_tar.extend_from_slice(hdr.as_bytes());
        let mut block = [0u8; 512];
        block[..4].copy_from_slice(b"evil");
        raw_tar.extend_from_slice(&block);
        raw_tar.extend_from_slice(&[0u8; 1024]);
        run_expect_err(
            label,
            &compress_zst_with_checksum(&raw_tar),
            &sample.spec,
            ExtractError::Corrupt,
        );
    }

    // Duplicate and non-zero-sized `notices/` directory on a nested-notices spec.
    let nested = build_sample_component(host_target_str(), true, "nested-neg");
    {
        let mut buf = Vec::new();
        {
            let mut b = tar::Builder::new(&mut buf);
            for _ in 0..2 {
                let mut dhdr = tar::Header::new_gnu();
                dhdr.set_entry_type(tar::EntryType::Directory);
                dhdr.set_size(0);
                dhdr.set_cksum();
                b.append_data(&mut dhdr, "notices/", std::io::empty())
                    .unwrap();
            }
            b.finish().unwrap();
        }
        run_expect_err(
            "dup_notices_dir",
            &compress_zst_with_checksum(&buf),
            &nested.spec,
            ExtractError::Corrupt,
        );
    }

    // Missing member & member SHA mismatch & manifest raw-byte mismatch.
    {
        let mut missing_sample = build_sample_component(host_target_str(), false, "missing-m");
        missing_sample.files.remove("LICENSE.txt");
        run_expect_err(
            "missing_member",
            &compress_zst_with_checksum(&build_tar_bytes(&missing_sample, false)),
            &missing_sample.spec,
            ExtractError::Corrupt,
        );
    }
    {
        let mut bad_sha = build_sample_component(host_target_str(), false, "bad-sha");
        bad_sha.files.get_mut("LICENSE.txt").unwrap().0[0] ^= 0xFF;
        run_expect_err(
            "member_sha_mismatch",
            &compress_zst_with_checksum(&build_tar_bytes(&bad_sha, false)),
            &bad_sha.spec,
            ExtractError::Corrupt,
        );
    }
    {
        let mut bad_m = build_sample_component(host_target_str(), false, "bad-manifest");
        bad_m.manifest_bytes = serde_json::to_vec(bad_m.spec.manifest()).expect("compact");
        run_expect_err(
            "manifest_size_and_sha_mismatch",
            &compress_zst_with_checksum(&build_tar_bytes(&bad_m, false)),
            &bad_m.spec,
            ExtractError::Corrupt,
        );
    }
}

#[test]
fn zip_extractor_happy_paths_and_all_security_faults() {
    let tmp = tempdir().expect("tempdir");

    // 1) Happy path: realistic Windows component (flat + nested notices without explicit dir).
    let win_flat = build_sample_component("windows-x86_64", false, "win-flat");
    let arch = tmp.path().join("win-flat.zip");
    let stage = tmp.path().join("stage-win-flat");
    fs::write(&arch, build_zip_bytes(&win_flat, false)).expect("write zip");
    fs::create_dir_all(&stage).expect("stage");
    let v = extract_and_verify_archive(&arch, &stage, &win_flat.spec, &|| false)
        .expect("win flat zip ok");
    assert_eq!(v.manifest, *win_flat.spec.manifest());

    let win_nested = build_sample_component("windows-aarch64", true, "win-nested");
    let n_arch = tmp.path().join("win-nested.zip");
    let n_stage = tmp.path().join("stage-win-nested");
    fs::write(&n_arch, build_zip_bytes(&win_nested, false)).expect("write nested zip");
    fs::create_dir_all(&n_stage).expect("stage");
    let nv = extract_and_verify_archive(&n_arch, &n_stage, &win_nested.spec, &|| false)
        .expect("win nested zip without explicit notices/ dir ok");
    assert_eq!(nv.manifest, *win_nested.spec.manifest());

    let run_expect_corrupt = |name: &str, bytes: &[u8], spec: &SpeechComponentSpec| {
        let p = tmp.path().join(format!("{name}.zip"));
        let s = tmp.path().join(format!("stage-{name}"));
        fs::write(&p, bytes).expect("write");
        fs::create_dir_all(&s).expect("stage");
        assert_eq!(
            extract_and_verify_archive(&p, &s, spec, &|| false).unwrap_err(),
            ExtractError::Corrupt,
            "zip case {name}"
        );
    };

    // Helper building a zip with custom entry injection.
    type ZipInject<'a> = &'a dyn Fn(&mut zip::ZipWriter<&mut Cursor<Vec<u8>>>);
    let build_custom_zip = |inject: ZipInject<'_>| -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut cursor);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .unix_permissions(0o644);
            w.start_file(COMPONENT_MANIFEST_FILENAME, opts).unwrap();
            w.write_all(&win_flat.manifest_bytes).unwrap();
            inject(&mut w);
            for (rel, (bytes, executable)) in &win_flat.files {
                let o = zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated)
                    .unix_permissions(if *executable { 0o755 } else { 0o644 });
                w.start_file(rel, o).unwrap();
                w.write_all(bytes).unwrap();
            }
            w.finish().unwrap();
        }
        cursor.into_inner()
    };

    // Symlink entry.
    run_expect_corrupt(
        "zip_symlink",
        &build_custom_zip(&|w| {
            let o = zip::write::SimpleFileOptions::default().unix_permissions(0o120_777);
            w.add_symlink("evil-link", "/etc/passwd", o).unwrap();
        }),
        &win_flat.spec,
    );

    // Non-regular Unix S_IFMT (FIFO: 0o010_644) patched directly into central-directory
    // version_made_by OS byte (System::Unix = 3) and external_file_attributes upper 16 bits
    // (since ZipWriter writes System::Dos on Windows and masks S_IFMT to regular).
    {
        let mut raw = build_zip_bytes(&win_flat, false);
        let mut patched = false;
        for i in 0..raw.len().saturating_sub(46) {
            if &raw[i..i + 4] == b"PK\x01\x02" {
                raw[i + 5] = 3; // System::Unix so unix_mode() decodes upper 16 bits on Windows too
                let ext_attrs = (0o010_644u32) << 16;
                raw[i + 38..i + 42].copy_from_slice(&ext_attrs.to_le_bytes());
                patched = true;
                break;
            }
        }
        assert!(
            patched,
            "must patch central directory external_file_attributes"
        );
        run_expect_corrupt("zip_unix_fifo_mode", &raw, &win_flat.spec);
    }

    // Traversal, backslash, drive-letter, absolute path, unexpected `notices/` dir, undeclared file.
    for (label, bad_path) in [
        ("zip_parent", "../evil.dll"),
        ("zip_abs", "/evil.dll"),
        ("zip_backslash", "notices\\evil.txt"),
        ("zip_drive", "C:evil.dll"),
        ("zip_undeclared", "extra.dll"),
    ] {
        run_expect_corrupt(
            label,
            &build_custom_zip(&|w| {
                let o = zip::write::SimpleFileOptions::default().unix_permissions(0o644);
                w.start_file(bad_path, o).unwrap();
                w.write_all(b"evil").unwrap();
            }),
            &win_flat.spec,
        );
    }
    run_expect_corrupt(
        "zip_unexpected_notices_dir",
        &build_custom_zip(&|w| {
            let o = zip::write::SimpleFileOptions::default();
            w.add_directory("notices/", o).unwrap();
        }),
        &win_flat.spec,
    );

    // Non-vacuous duplicate `notices/` directory on a complete valid `win_nested` ZIP
    // (patch equal-length `notice2/` -> `notices/` in local + central headers).
    {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut cursor);
            let file_opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .unix_permissions(0o644);
            w.start_file(COMPONENT_MANIFEST_FILENAME, file_opts)
                .unwrap();
            w.write_all(&win_nested.manifest_bytes).unwrap();
            let dir_opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .unix_permissions(0o755);
            w.add_directory("notices/", dir_opts).unwrap();
            w.add_directory("notice2/", dir_opts).unwrap();
            for (rel, (bytes, executable)) in &win_nested.files {
                let o = zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated)
                    .unix_permissions(if *executable { 0o755 } else { 0o644 });
                w.start_file(rel, o).unwrap();
                w.write_all(bytes).unwrap();
            }
            w.finish().unwrap();
        }
        let mut raw = cursor.into_inner();
        let needle = b"notice2/";
        let mut hits = 0usize;
        for i in 0..raw.len().saturating_sub(needle.len()) {
            if &raw[i..i + needle.len()] == needle {
                raw[i..i + needle.len()].copy_from_slice(b"notices/");
                hits += 1;
            }
        }
        assert_eq!(
            hits, 2,
            "must patch both local and central header for notice2/"
        );
        run_expect_corrupt("zip_dup_notices", &raw, &win_nested.spec);
    }

    // Non-vacuous duplicate regular file (`LICENSE.txt`) on complete valid `win_flat` ZIP.
    {
        let mut raw = build_custom_zip(&|w| {
            let o = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .unix_permissions(0o644);
            w.start_file("LICENS2.txt", o).unwrap();
            w.write_all(b"shadowed license payload").unwrap();
        });
        let needle = b"LICENS2.txt";
        let mut hits = 0usize;
        for i in 0..raw.len().saturating_sub(needle.len()) {
            if &raw[i..i + needle.len()] == needle {
                raw[i..i + needle.len()].copy_from_slice(b"LICENSE.txt");
                hits += 1;
            }
        }
        assert_eq!(
            hits, 2,
            "must patch both local and central header for LICENS2.txt"
        );
        run_expect_corrupt("zip_dup_regular_file", &raw, &win_flat.spec);
    }

    // Prepended polyglot data (non-zero archive offset) on complete valid `win_flat` ZIP.
    {
        let mut raw = b"POLYGLOT".to_vec();
        raw.extend_from_slice(&build_zip_bytes(&win_flat, false));
        run_expect_corrupt("zip_prepended_prefix_offset", &raw, &win_flat.spec);
    }

    // Entry-count bomb (> expected + 2).
    run_expect_corrupt(
        "zip_entry_count_bomb",
        &build_custom_zip(&|w| {
            let o = zip::write::SimpleFileOptions::default();
            for i in 0..5 {
                w.start_file(format!("junk-{i}.txt"), o).unwrap();
                w.write_all(b"x").unwrap();
            }
        }),
        &win_flat.spec,
    );

    // Missing member & member SHA mismatch & manifest mismatch.
    {
        let mut bad = build_sample_component("windows-x86_64", false, "win-bad-sha");
        bad.files.get_mut("LICENSE.txt").unwrap().0[0] ^= 0xFF;
        run_expect_corrupt("zip_bad_sha", &build_zip_bytes(&bad, false), &bad.spec);
    }
    {
        let mut missing = build_sample_component("windows-x86_64", false, "win-miss");
        missing.files.remove("vcruntime140.dll");
        run_expect_corrupt(
            "zip_missing",
            &build_zip_bytes(&missing, false),
            &missing.spec,
        );
    }

    // Non-UTF-8 raw filename bytes in ZIP header (patch a valid filename byte to 0xFF).
    {
        let mut raw = build_zip_bytes(&win_flat, false);
        let needle = b"LICENSE.txt";
        let mut patched = 0usize;
        for i in 0..raw.len().saturating_sub(needle.len()) {
            if &raw[i..i + needle.len()] == needle {
                raw[i] = 0xFF;
                patched += 1;
            }
        }
        assert!(
            patched >= 2,
            "expected local + central directory filename matches"
        );
        run_expect_corrupt("zip_non_utf8_name", &raw, &win_flat.spec);
    }

    // Encrypted entry flag (GPBF bit 0) set in local & central directory headers.
    {
        let mut raw = build_zip_bytes(&win_flat, false);
        // Set bit 0 on first local header (offset 6) and first central dir header (PK\x01\x02 + 8).
        raw[6] |= 0x01;
        for i in 0..raw.len().saturating_sub(10) {
            if &raw[i..i + 4] == b"PK\x01\x02" {
                raw[i + 8] |= 0x01;
                break;
            }
        }
        run_expect_corrupt("zip_encrypted_flag", &raw, &win_flat.spec);
    }

    // Unsupported compression method (e.g. method 99) patched into local + central directory.
    {
        let mut raw = build_zip_bytes(&win_flat, false);
        raw[8] = 99;
        raw[9] = 0;
        for i in 0..raw.len().saturating_sub(12) {
            if &raw[i..i + 4] == b"PK\x01\x02" {
                raw[i + 10] = 99;
                raw[i + 11] = 0;
                break;
            }
        }
        run_expect_corrupt("zip_unsupported_method", &raw, &win_flat.spec);
    }

    // Forged ZIP header uncompressed size bomb: central/local header declares exact
    // `expected_len` for `LICENSE.txt` while the deflated stream actually expands to
    // `expected_len + 4096` bytes, proving `Read::take(expected_len + 1)` stops it!
    {
        let expected_len = win_flat.files["LICENSE.txt"].0.len() as u32;
        let mut bomb = build_sample_component("windows-x86_64", false, "win-flat");
        let inflated_len = (expected_len as usize) + 4096;
        let mut inflated_payload = win_flat.files["LICENSE.txt"].0.clone();
        inflated_payload.resize(inflated_len, b'A');
        bomb.files
            .insert("LICENSE.txt".to_owned(), (inflated_payload, false));
        let mut raw = build_zip_bytes(&bomb, false);
        let inflated_le = (inflated_len as u32).to_le_bytes();
        let expected_le = expected_len.to_le_bytes();
        // Patch uncompressed_size in local header (offset +22) and central dir (offset +24)
        // for the LICENSE.txt entry.
        let mut patched = 0usize;
        for i in 0..raw.len().saturating_sub(46) {
            if &raw[i..i + 4] == b"PK\x03\x04" && raw[i + 22..i + 26] == inflated_le {
                raw[i + 22..i + 26].copy_from_slice(&expected_le);
                patched += 1;
            } else if &raw[i..i + 4] == b"PK\x01\x02" && raw[i + 24..i + 28] == inflated_le {
                raw[i + 24..i + 28].copy_from_slice(&expected_le);
                patched += 1;
            }
        }
        assert_eq!(patched, 2, "must patch local and central uncompressed size");
        run_expect_corrupt("zip_forged_size_bomb", &raw, &win_flat.spec);
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(feature = "runtime-fetch-test")]
mod loopback_tests {
    use super::*;
    use std::io::{self, BufRead, BufReader};
    use std::net::{TcpListener, TcpStream};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier, Condvar, Mutex};
    use std::thread;

    use solstone_core_artifact_download::{
        ArchiveError, FetchReceipt, RuntimeFetchLoopback, download_runtime_fetch_with_receipt,
        with_runtime_fetch_loopback,
    };
    use solstone_core_assets::{RuntimeFetchHandle, runtime_fetch_handle_fixture};

    use crate::paths::install_lock_path;

    enum ServerMode {
        Normal,
        DropAfter(usize),
        IgnoreRange200,
        RedirectExternal(&'static str),
        Status503,
        StallUntilSignal {
            send_before_stall: usize,
            entered: Arc<(Mutex<bool>, Condvar)>,
            release: Arc<(Mutex<bool>, Condvar)>,
        },
    }

    struct TestServer {
        base_url: String,
        hits: Arc<AtomicUsize>,
        stop: Arc<AtomicBool>,
        join: Option<thread::JoinHandle<()>>,
    }

    impl TestServer {
        fn start(expected_path: String, payload: Vec<u8>, mode: Arc<Mutex<ServerMode>>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
            listener.set_nonblocking(true).expect("nonblocking");
            let addr = listener.local_addr().expect("local addr");
            let base_url = format!("http://{addr}");
            let hits = Arc::new(AtomicUsize::new(0));
            let stop = Arc::new(AtomicBool::new(false));
            let hits_c = Arc::clone(&hits);
            let stop_c = Arc::clone(&stop);

            let join = thread::spawn(move || {
                while !stop_c.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            let _ = stream.set_nonblocking(false);
                            hits_c.fetch_add(1, Ordering::AcqRel);
                            let p = payload.clone();
                            let ep = expected_path.clone();
                            let m = Arc::clone(&mode);
                            thread::spawn(move || handle_conn(stream, &ep, &p, &m));
                        }
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            });

            Self {
                base_url,
                hits,
                stop,
                join: Some(join),
            }
        }

        fn loopback(&self) -> RuntimeFetchLoopback {
            RuntimeFetchLoopback {
                base_url: self.base_url.clone(),
                allowed_hosts: vec!["127.0.0.1".to_owned()],
                allow_http: true,
            }
        }

        fn hit_count(&self) -> usize {
            self.hits.load(Ordering::Acquire)
        }
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            if let Some(j) = self.join.take() {
                let _ = j.join();
            }
        }
    }

    fn handle_conn(
        mut stream: TcpStream,
        expected_path: &str,
        payload: &[u8],
        mode: &Arc<Mutex<ServerMode>>,
    ) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut req_line = String::new();
        if reader.read_line(&mut req_line).is_err() {
            return;
        }
        let path = req_line.split_whitespace().nth(1).unwrap_or("");
        let mut range_start: Option<usize> = None;
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        break;
                    }
                    if let Some(rest) = trimmed
                        .strip_prefix("Range: bytes=")
                        .or_else(|| trimmed.strip_prefix("range: bytes="))
                        && let Some((start_s, _)) = rest.split_once('-')
                    {
                        range_start = start_s.parse::<usize>().ok();
                    }
                }
            }
        }

        if path != expected_path {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            return;
        }

        enum Action {
            Normal,
            DropAfter(usize),
            IgnoreRange200,
            Redirect(&'static str),
            Status503,
            Stall {
                send_before_stall: usize,
                entered: Arc<(Mutex<bool>, Condvar)>,
                release: Arc<(Mutex<bool>, Condvar)>,
            },
        }
        let action = match &*mode.lock().expect("mode") {
            ServerMode::Normal => Action::Normal,
            ServerMode::DropAfter(n) => Action::DropAfter(*n),
            ServerMode::IgnoreRange200 => Action::IgnoreRange200,
            ServerMode::RedirectExternal(loc) => Action::Redirect(loc),
            ServerMode::Status503 => Action::Status503,
            ServerMode::StallUntilSignal {
                send_before_stall,
                entered,
                release,
            } => Action::Stall {
                send_before_stall: *send_before_stall,
                entered: Arc::clone(entered),
                release: Arc::clone(release),
            },
        };

        match action {
            Action::Redirect(loc) => {
                let resp =
                    format!("HTTP/1.1 302 Found\r\nLocation: {loc}\r\nContent-Length: 0\r\n\r\n");
                let _ = stream.write_all(resp.as_bytes());
            }
            Action::Status503 => {
                let _ = stream
                    .write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n");
            }
            Action::DropAfter(n) => {
                let cut = n.min(payload.len());
                let hdr = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                    payload.len()
                );
                let _ = stream.write_all(hdr.as_bytes());
                let _ = stream.write_all(&payload[..cut]);
                let _ = stream.flush();
            }
            Action::IgnoreRange200 => {
                let hdr = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                    payload.len()
                );
                let _ = stream.write_all(hdr.as_bytes());
                let _ = stream.write_all(payload);
                let _ = stream.flush();
            }
            Action::Normal => {
                if let Some(start) = range_start
                    && start > 0
                    && start < payload.len()
                {
                    let slice = &payload[start..];
                    let hdr = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {}-{}/{}\r\nContent-Length: {}\r\n\r\n",
                        start,
                        payload.len() - 1,
                        payload.len(),
                        slice.len()
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                    let _ = stream.write_all(slice);
                    let _ = stream.flush();
                } else {
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                        payload.len()
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                    let _ = stream.write_all(payload);
                    let _ = stream.flush();
                }
            }
            Action::Stall {
                send_before_stall,
                entered,
                release,
            } => {
                let cut = send_before_stall.min(payload.len());
                let hdr = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                    payload.len()
                );
                let _ = stream.write_all(hdr.as_bytes());
                let _ = stream.write_all(&payload[..cut]);
                let _ = stream.flush();
                {
                    let (lock, cv) = &*entered;
                    *lock.lock().expect("entered") = true;
                    cv.notify_all();
                }
                {
                    let (lock, cv) = &*release;
                    let mut g = lock.lock().expect("release");
                    while !*g {
                        let (next, _) =
                            cv.wait_timeout(g, Duration::from_millis(50)).expect("wait");
                        g = next;
                    }
                }
                let _ = stream.write_all(&payload[cut..]);
                let _ = stream.flush();
            }
        }
    }

    fn leak_str(s: String) -> &'static str {
        Box::leak(s.into_boxed_str())
    }

    fn make_handle(
        spec: &SpeechComponentSpec,
        archive_bytes: &[u8],
        tag: &str,
    ) -> (String, RuntimeFetchHandle) {
        let ext = spec.archive_format().extension();
        let origin_key = format!("components/speech-worker/speech-worker-{tag}{ext}");
        let sha = sha256_hex(archive_bytes);
        let handle = runtime_fetch_handle_fixture(
            "speech-worker",
            leak_str(origin_key.clone()),
            leak_str(sha),
            archive_bytes.len() as u64,
        );
        (format!("/{origin_key}"), handle)
    }

    fn build_large_sample_component(
        target: &str,
        tag: &str,
        payload_bytes: usize,
    ) -> SampleComponent {
        let mut s = build_sample_component(target, false, tag);
        // Make worker payload deterministic incompressible-ish bytes so compressed
        // archive reliably exceeds 128 KiB (allowing clean R = 65_536 tests!).
        let mut blob = Vec::with_capacity(payload_bytes);
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        for _ in 0..payload_bytes {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            blob.push((state >> 56) as u8);
        }
        let worker_name = if target.starts_with("windows-") {
            "solstone-speech-worker.exe"
        } else {
            "solstone-speech-worker"
        };
        s.files.insert(worker_name.to_owned(), (blob, true));

        let mut manifest_files = Vec::new();
        for (path, (bytes, executable)) in &s.files {
            let role = if path == worker_name {
                ComponentMemberRole::WorkerExecutable
            } else if path.contains("onnxruntime") {
                ComponentMemberRole::OnnxRuntimeLibrary
            } else if path == "vcruntime140.dll" {
                ComponentMemberRole::CrtRuntimeLibrary
            } else if path.ends_with("LICENSE.txt") {
                ComponentMemberRole::License
            } else if path.ends_with("THIRD-PARTY-NOTICES.txt") {
                ComponentMemberRole::ThirdPartyNotices
            } else {
                ComponentMemberRole::SourceDirections
            };
            manifest_files.push(ComponentMember {
                role,
                path: path.clone(),
                bytes: bytes.len() as u64,
                sha256: sha256_hex(bytes),
                executable: *executable,
            });
        }
        let mut manifest = s.spec.manifest().clone();
        manifest.files = manifest_files;
        let manifest_bytes = serde_json::to_vec_pretty(&manifest).expect("manifest json");
        let spec = SpeechComponentSpec::from_manifest_json(&manifest_bytes).expect("valid spec");
        SampleComponent {
            spec,
            manifest_bytes,
            files: s.files,
        }
    }

    #[test]
    fn loopback_cold_install_progress_and_metered_cache_hit() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data_root");

        let sample = build_sample_component(host_target_str(), false, "cold-http");
        let archive = build_host_archive(&sample);
        let (path, handle) = make_handle(&sample.spec, &archive, "cold-http");
        let mode = Arc::new(Mutex::new(ServerMode::Normal));
        let server = TestServer::start(path, archive.clone(), mode);
        let installer = SpeechComponentInstaller::with_loopback(server.loopback());

        let events = Arc::new(Mutex::new(Vec::<ComponentInstallProgress>::new()));
        let events_cb = Arc::clone(&events);
        let out = installer.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle.clone(),
            is_metered: false,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: Some(Arc::new(move |ev| {
                events_cb.lock().expect("events").push(ev);
            })),
        });

        match out {
            ComponentInstallOutcome::Installed {
                verified,
                cache_hit,
                network_bytes_transferred,
            } => {
                assert!(!cache_hit);
                assert_eq!(network_bytes_transferred, archive.len() as u64);
                assert_eq!(verified.manifest, *sample.spec.manifest());
            }
            other => panic!("expected Installed, got {other:?}"),
        }
        assert_eq!(server.hit_count(), 1);

        // Verify completed archive payload removed while installed dir & lock exist.
        let fetch_file =
            fetch_archive_path(&data_root, handle.sha256(), sample.spec.archive_format());
        assert!(
            !fetch_file.exists(),
            "completed payload file should be cleaned"
        );

        // Verify monotonic progress and all 5 lifecycle phases.
        let evs = events.lock().expect("events");
        let phases: Vec<ComponentInstallPhase> = evs.iter().map(|e| e.phase).collect();
        assert!(phases.contains(&ComponentInstallPhase::Downloading));
        assert!(phases.contains(&ComponentInstallPhase::VerifyingArchive));
        assert!(phases.contains(&ComponentInstallPhase::Extracting));
        assert!(phases.contains(&ComponentInstallPhase::VerifyingInstalled));
        assert!(phases.contains(&ComponentInstallPhase::Publishing));
        let mut prev_dl = 0u64;
        for ev in evs.iter() {
            assert!(ev.bytes_downloaded >= prev_dl);
            assert!(ev.bytes_downloaded <= archive.len() as u64);
            prev_dl = ev.bytes_downloaded;
        }

        // Second call (even metered!) hits cache with 0 HTTP requests and 0 network bytes.
        let second = installer.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle,
            is_metered: true,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        });
        assert!(matches!(
            second,
            ComponentInstallOutcome::Installed {
                cache_hit: true,
                network_bytes_transferred: 0,
                ..
            }
        ));
        assert_eq!(server.hit_count(), 1);
    }

    #[test]
    fn loopback_interrupted_206_resume_and_staging_orphan_recovery() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data_root");

        let sample = build_large_sample_component(host_target_str(), "resume206", 160 * 1024);
        let archive = build_host_archive(&sample);
        assert!(archive.len() > 100_000, "archive should exceed 100 KiB");
        let cut = 65_536usize;
        let (path, handle) = make_handle(&sample.spec, &archive, "resume206");

        let mode = Arc::new(Mutex::new(ServerMode::DropAfter(cut)));
        let server = TestServer::start(path, archive.clone(), Arc::clone(&mode));
        let installer = SpeechComponentInstaller::with_loopback(server.loopback());

        // First attempt drops mid-body -> fails cleanly while retaining bound `.part`.
        let first = installer.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle.clone(),
            is_metered: false,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        });
        assert!(!matches!(first, ComponentInstallOutcome::Installed { .. }));

        // Plan BOTH with handle and without handle (`with_archive_pin`) reports exact partial `cut`.
        let pinned_spec = sample
            .spec
            .clone()
            .with_archive_pin(archive.len() as u64, handle.sha256())
            .expect("pin");
        let p_with = installer.plan(&data_root, &sample.spec, Some(&handle), Some(&cache_root));
        let p_without = installer.plan(&data_root, &pinned_spec, None, Some(&cache_root));
        assert_eq!(p_with.retained_partial_bytes, cut as u64);
        assert_eq!(p_without.retained_partial_bytes, cut as u64);
        assert_eq!(
            p_with.incremental_network_bytes,
            Some((archive.len() - cut) as u64)
        );
        assert_eq!(
            p_without.incremental_network_bytes,
            Some((archive.len() - cut) as u64)
        );

        // Pre-seed orphaned `.staging/orphan-old/` dir (with a read-only file!).
        let orphan = components_root(&data_root)
            .join(".staging")
            .join("orphan-old");
        fs::create_dir_all(&orphan).expect("orphan dir");
        let ro_file = orphan.join("stale.bin");
        fs::write(&ro_file, b"leftover").expect("orphan file");
        let mut perms = fs::metadata(&ro_file).expect("stat").permissions();
        perms.set_readonly(true);
        let _ = fs::set_permissions(&ro_file, perms);

        // Switch server to normal 206 resume and finish.
        *mode.lock().expect("mode") = ServerMode::Normal;
        let events = Arc::new(Mutex::new(Vec::<ComponentInstallProgress>::new()));
        let events_cb = Arc::clone(&events);
        let second = installer.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle,
            is_metered: false,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: Some(Arc::new(move |ev| {
                events_cb.lock().expect("events").push(ev);
            })),
        });
        match second {
            ComponentInstallOutcome::Installed {
                cache_hit,
                network_bytes_transferred,
                ..
            } => {
                assert!(!cache_hit);
                assert_eq!(network_bytes_transferred, (archive.len() - cut) as u64);
            }
            other => panic!("expected Installed on 206 resume, got {other:?}"),
        }
        assert!(!orphan.exists(), "orphaned staging dir must be swept");
        let evs = events.lock().expect("events");
        assert!(
            evs.iter()
                .any(|e| e.phase == ComponentInstallPhase::Downloading
                    && e.resumed_bytes == cut as u64),
            "expected resumed_bytes == {cut} in progress events"
        );
    }

    #[test]
    fn loopback_200_fallback_counts_the_whole_archive_even_when_its_first_block_matches_the_partial()
     {
        // In the first case the server sends one body byte and holds the rest
        // until progress reports it, so the first block is exactly as long as
        // the partial it replaces.
        for (label, partial_len, held) in
            [("matching_block", 1usize, true), ("small_4k", 4_096, false)]
        {
            let tmp = tempdir().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            fs::create_dir_all(&data_root).expect("data_root");

            let sample = build_large_sample_component(host_target_str(), label, 160 * 1024);
            let archive = build_host_archive(&sample);
            assert!(archive.len() > 100_000);
            let (path, handle) = make_handle(&sample.spec, &archive, label);

            // Pre-seed valid bound partial of `partial_len`.
            write_bound_partial(
                &data_root,
                handle.sha256(),
                archive.len() as u64,
                sample.spec.archive_format(),
                &archive[..partial_len],
            );

            // Server ignores Range and replies 200 OK full body!
            let release = Arc::new((Mutex::new(false), Condvar::new()));
            let mode = Arc::new(Mutex::new(if held {
                ServerMode::StallUntilSignal {
                    send_before_stall: partial_len,
                    entered: Arc::new((Mutex::new(false), Condvar::new())),
                    release: Arc::clone(&release),
                }
            } else {
                ServerMode::IgnoreRange200
            }));
            let server = TestServer::start(path, archive.clone(), mode);
            let installer = SpeechComponentInstaller::with_loopback(server.loopback());

            let events = Arc::new(Mutex::new(Vec::<ComponentInstallProgress>::new()));
            let events_cb = Arc::clone(&events);
            let out = installer.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: Some(Arc::new(move |ev| {
                    events_cb.lock().expect("events").push(ev);
                    let (lock, cv) = &*release;
                    *lock.lock().expect("release") = true;
                    cv.notify_all();
                })),
            });
            match out {
                ComponentInstallOutcome::Installed {
                    cache_hit,
                    network_bytes_transferred,
                    ..
                } => {
                    assert!(!cache_hit, "case {label}");
                    assert_eq!(
                        network_bytes_transferred,
                        archive.len() as u64,
                        "200 OK fallback must account full wire size for case {label}"
                    );
                }
                other => panic!("case {label}: expected Installed, got {other:?}"),
            }
            let evs = events.lock().expect("events");
            if held {
                assert_eq!(evs[0].phase, ComponentInstallPhase::Downloading);
                assert_eq!(evs[0].bytes_downloaded, partial_len as u64);
            }
            assert!(
                evs.iter()
                    .filter(|e| e.phase == ComponentInstallPhase::Downloading)
                    .all(|e| e.resumed_bytes == 0),
                "case {label}: 200 OK fallback must report resumed_bytes == 0"
            );
        }
    }

    #[test]
    fn a_complete_archive_on_disk_needs_no_network_when_fetching_is_allowed() {
        let sample = build_sample_component(host_target_str(), false, "on-disk");
        let archive = build_host_archive(&sample);
        let size = archive.len() as u64;
        let (path, handle) = make_handle(&sample.spec, &archive, "on-disk");
        let server = TestServer::start(
            path,
            archive.clone(),
            Arc::new(Mutex::new(ServerMode::Normal)),
        );

        // The archive is either in place already or a complete partial that
        // still has to be published.
        for promoted in [false, true] {
            let tmp = tempdir().expect("tempdir");
            let seed = |name: &str| {
                let data_root = tmp.path().join(name);
                let dest =
                    fetch_archive_path(&data_root, handle.sha256(), sample.spec.archive_format());
                if promoted {
                    write_bound_partial(
                        &data_root,
                        handle.sha256(),
                        size,
                        sample.spec.archive_format(),
                        &archive,
                    );
                } else {
                    fs::create_dir_all(dest.parent().expect("parent")).expect("fetch dir");
                    fs::write(&dest, &archive).expect("write archive");
                }
                (data_root, dest)
            };

            let (_, dest) = seed("downloader");
            let fetched = with_runtime_fetch_loopback(server.loopback(), || {
                download_runtime_fetch_with_receipt(&handle, &dest, |_| {}, &|| false)
            })
            .expect("downloader");
            assert_eq!(
                fetched,
                FetchReceipt {
                    published: promoted,
                    resumed_bytes: size,
                    transferred_bytes: 0,
                }
            );

            let (_, dest) = seed("transport");
            let mut seen = Vec::new();
            let receipt = LoopbackFetchTransport::new(server.loopback())
                .download_cancellable(
                    &handle,
                    &dest,
                    &mut |received, resumed| seen.push((received, resumed)),
                    &|| false,
                )
                .expect("transport");
            assert_eq!(
                receipt,
                DownloadReceipt {
                    downloaded_from_network: false,
                    resumed_bytes: size,
                    wire_bytes_transferred: 0,
                },
                "promoted {promoted}"
            );
            assert_eq!(seen, [(size, size)], "promoted {promoted}");

            let (data_root, _) = seed("installer");
            let out = SpeechComponentInstaller::with_loopback(server.loopback()).ensure_installed(
                ComponentInstallRequest {
                    data_root,
                    cache_root: tmp.path().join("cache"),
                    spec: sample.spec.clone(),
                    fetch_handle: handle.clone(),
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: Arc::new(AtomicBool::new(false)),
                    on_progress: None,
                },
            );
            assert!(
                matches!(
                    out,
                    ComponentInstallOutcome::Installed {
                        cache_hit: true,
                        network_bytes_transferred: 0,
                        ..
                    }
                ),
                "promoted {promoted}: {out:?}"
            );
        }
        assert_eq!(server.hit_count(), 0);
    }

    #[test]
    fn offline_complete_part_publishes_with_zero_network_even_when_metered() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data_root");

        let sample = build_sample_component(host_target_str(), false, "complete-part");
        let archive = build_host_archive(&sample);
        let (path, handle) = make_handle(&sample.spec, &archive, "complete-part");

        // Pre-seed complete `.part` + `.part.json` (not yet renamed to `archive.<ext>`).
        write_bound_partial(
            &data_root,
            handle.sha256(),
            archive.len() as u64,
            sample.spec.archive_format(),
            &archive,
        );

        let mode = Arc::new(Mutex::new(ServerMode::Status503));
        let server = TestServer::start(path, archive.clone(), mode);
        let installer = SpeechComponentInstaller::with_loopback(server.loopback());

        let out = installer.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle,
            is_metered: true,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        });
        assert!(matches!(
            out,
            ComponentInstallOutcome::Installed {
                cache_hit: true,
                network_bytes_transferred: 0,
                ..
            }
        ));
        assert_eq!(server.hit_count(), 0);
    }

    #[test]
    fn concurrent_shared_demand_withdrawal_zero_double_count_and_reentrant_progress() {
        // Part A: Claimant 1 cancels while server is parked on barrier; Claimant 2 succeeds.
        {
            let tmp = tempdir().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            fs::create_dir_all(&data_root).expect("data_root");

            let sample = build_sample_component(host_target_str(), false, "shared-cancel");
            let archive = build_host_archive(&sample);
            let (path, handle) = make_handle(&sample.spec, &archive, "shared-cancel");

            let entered = Arc::new((Mutex::new(false), Condvar::new()));
            let release = Arc::new((Mutex::new(false), Condvar::new()));
            let mode = Arc::new(Mutex::new(ServerMode::StallUntilSignal {
                send_before_stall: 128,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            }));
            let server = TestServer::start(path, archive.clone(), mode);
            let installer = SpeechComponentInstaller::with_loopback(server.loopback());

            let cancel1 = Arc::new(AtomicBool::new(false));
            let cancel2 = Arc::new(AtomicBool::new(false));

            let i1 = installer.clone();
            let d1 = data_root.clone();
            let c1 = cache_root.clone();
            let s1 = sample.spec.clone();
            let h1 = handle.clone();
            let flag1 = Arc::clone(&cancel1);
            let t1 = thread::spawn(move || {
                i1.ensure_installed(ComponentInstallRequest {
                    data_root: d1,
                    cache_root: c1,
                    spec: s1,
                    fetch_handle: h1,
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: flag1,
                    on_progress: None,
                })
            });

            // Wait until Thread 1's physical worker is parked inside the HTTP response.
            {
                let (lock, cv) = &*entered;
                let mut g = lock.lock().expect("entered");
                while !*g {
                    g = cv.wait(g).expect("wait entered");
                }
            }

            // Thread 2 coalesces onto the same active job (with re-entrant progress check!).
            let i2 = installer.clone();
            let i2_prog = installer.clone();
            let d2 = data_root.clone();
            let d2_prog = data_root.clone();
            let c2 = cache_root.clone();
            let s2 = sample.spec.clone();
            let s2_prog = sample.spec.clone();
            let h2 = handle.clone();
            let flag2 = Arc::clone(&cancel2);
            let t2 = thread::spawn(move || {
                i2.ensure_installed(ComponentInstallRequest {
                    data_root: d2,
                    cache_root: c2,
                    spec: s2,
                    fetch_handle: h2,
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: flag2,
                    on_progress: Some(Arc::new(move |_| {
                        // Re-entrant inspect/plan inside progress callback must never deadlock.
                        let _ = i2_prog.inspect(&d2_prog, &s2_prog, None);
                    })),
                })
            });

            // Give Thread 2 a brief moment to register its claimant on the active job.
            while installer.max_active_job_claimants() < 2 {
                thread::sleep(Duration::from_millis(5));
            }

            // Cancel Claimant 1 while server is STILL parked -> Thread 1 MUST return Cancelled
            // BEFORE `release` is signaled!
            cancel1.store(true, Ordering::Release);
            let out1 = t1.join().expect("join t1");
            assert_eq!(out1, ComponentInstallOutcome::Cancelled);

            // Now release the server -> Thread 2 completes the single HTTP transfer!
            {
                let (lock, cv) = &*release;
                *lock.lock().expect("release") = true;
                cv.notify_all();
            }
            let out2 = t2.join().expect("join t2");
            assert!(matches!(
                out2,
                ComponentInstallOutcome::Installed {
                    cache_hit: false,
                    network_bytes_transferred,
                    ..
                } if network_bytes_transferred == archive.len() as u64
            ));
            assert_eq!(server.hit_count(), 1);
        }

        // Part B: Two concurrent non-cancelling claimants -> 1 HTTP GET, zero double-counting.
        {
            let tmp = tempdir().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            fs::create_dir_all(&data_root).expect("data_root");

            let sample = build_sample_component(host_target_str(), false, "no-double");
            let archive = build_host_archive(&sample);
            let (path, handle) = make_handle(&sample.spec, &archive, "no-double");

            let entered = Arc::new((Mutex::new(false), Condvar::new()));
            let release = Arc::new((Mutex::new(false), Condvar::new()));
            let mode = Arc::new(Mutex::new(ServerMode::StallUntilSignal {
                send_before_stall: 128,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            }));
            let server = TestServer::start(path, archive.clone(), mode);
            let installer = SpeechComponentInstaller::with_loopback(server.loopback());

            let spawn_caller = || {
                let i = installer.clone();
                let d = data_root.clone();
                let c = cache_root.clone();
                let s = sample.spec.clone();
                let h = handle.clone();
                thread::spawn(move || {
                    i.ensure_installed(ComponentInstallRequest {
                        data_root: d,
                        cache_root: c,
                        spec: s,
                        fetch_handle: h,
                        is_metered: false,
                        allow_metered: false,
                        repair_corrupt: false,
                        additional_same_volume_disk_bytes: 0,
                        cancel: Arc::new(AtomicBool::new(false)),
                        on_progress: None,
                    })
                })
            };

            let t1 = spawn_caller();
            {
                let (lock, cv) = &*entered;
                let mut g = lock.lock().expect("entered");
                while !*g {
                    g = cv.wait(g).expect("wait entered");
                }
            }
            let t2 = spawn_caller();
            while installer.max_active_job_claimants() < 2 {
                thread::sleep(Duration::from_millis(5));
            }
            {
                let (lock, cv) = &*release;
                *lock.lock().expect("release") = true;
                cv.notify_all();
            }

            let o1 = t1.join().expect("o1");
            let o2 = t2.join().expect("o2");
            let (b1, b2) = match (o1, o2) {
                (
                    ComponentInstallOutcome::Installed {
                        cache_hit: false,
                        network_bytes_transferred: b1,
                        ..
                    },
                    ComponentInstallOutcome::Installed {
                        cache_hit: false,
                        network_bytes_transferred: b2,
                        ..
                    },
                ) => (b1, b2),
                other => panic!("expected two Installed(cache_hit: false), got {other:?}"),
            };
            assert_eq!(b1 + b2, archive.len() as u64);
            assert!(
                b1 == 0 || b2 == 0,
                "secondary coalesced caller must report 0 wire bytes"
            );
            assert_eq!(server.hit_count(), 1);
        }
    }

    struct GatedCancelThenSuccessTransport {
        archive: Vec<u8>,
        first_entered: Arc<(Mutex<bool>, Condvar)>,
        allow_first_exit: Arc<(Mutex<bool>, Condvar)>,
        call_num: AtomicUsize,
    }

    impl ComponentFetchTransport for GatedCancelThenSuccessTransport {
        fn download_cancellable(
            &self,
            _handle: &RuntimeFetchHandle,
            destination: &Path,
            on_progress: &mut dyn FnMut(u64, u64),
            cancelled: &dyn Fn() -> bool,
        ) -> Result<DownloadReceipt, ArchiveError> {
            let n = self.call_num.fetch_add(1, Ordering::AcqRel);
            if n == 0 {
                {
                    let (lock, cv) = &*self.first_entered;
                    *lock.lock().expect("entered") = true;
                    cv.notify_all();
                }
                while !cancelled() {
                    thread::sleep(Duration::from_millis(5));
                }
                // Hold the dying cancelled worker on C1 until Retry has entered!
                {
                    let (lock, cv) = &*self.allow_first_exit;
                    let mut g = lock.lock().expect("exit");
                    while !*g {
                        let (next, _) =
                            cv.wait_timeout(g, Duration::from_millis(20)).expect("wait");
                        g = next;
                    }
                }
                return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled").into());
            }
            fs::write(destination, &self.archive)?;
            on_progress(self.archive.len() as u64, 0);
            Ok(DownloadReceipt {
                downloaded_from_network: true,
                resumed_bytes: 0,
                wire_bytes_transferred: self.archive.len() as u64,
            })
        }
    }

    struct PanickingTransport;
    impl ComponentFetchTransport for PanickingTransport {
        fn download_cancellable(
            &self,
            _handle: &RuntimeFetchHandle,
            _destination: &Path,
            _on_progress: &mut dyn FnMut(u64, u64),
            _cancelled: &dyn Fn() -> bool,
        ) -> Result<DownloadReceipt, ArchiveError> {
            panic!("simulated transport panic");
        }
    }

    #[test]
    fn cancel_retry_eviction_isolation_and_worker_panic_safety() {
        // Part A: Immediate Retry during dying cancelled worker unwind must NOT coalesce onto it.
        {
            let tmp = tempdir().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            fs::create_dir_all(&data_root).expect("data_root");

            let sample = build_sample_component(host_target_str(), false, "cancel-retry");
            let archive = build_host_archive(&sample);
            let (_path, handle) = make_handle(&sample.spec, &archive, "cancel-retry");

            let first_entered = Arc::new((Mutex::new(false), Condvar::new()));
            let allow_first_exit = Arc::new((Mutex::new(false), Condvar::new()));
            let transport = Arc::new(GatedCancelThenSuccessTransport {
                archive: archive.clone(),
                first_entered: Arc::clone(&first_entered),
                allow_first_exit: Arc::clone(&allow_first_exit),
                call_num: AtomicUsize::new(0),
            });
            let installer =
                SpeechComponentInstaller::with_providers(transport, Arc::new(OsDiskSpaceProvider));

            let cancel1 = Arc::new(AtomicBool::new(false));
            let i1 = installer.clone();
            let d1 = data_root.clone();
            let c1 = cache_root.clone();
            let s1 = sample.spec.clone();
            let h1 = handle.clone();
            let f1 = Arc::clone(&cancel1);
            let t1 = thread::spawn(move || {
                i1.ensure_installed(ComponentInstallRequest {
                    data_root: d1,
                    cache_root: c1,
                    spec: s1,
                    fetch_handle: h1,
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: f1,
                    on_progress: None,
                })
            });

            {
                let (lock, cv) = &*first_entered;
                let mut g = lock.lock().expect("entered");
                while !*g {
                    g = cv.wait(g).expect("wait");
                }
            }

            // Cancel sole claimant -> dying job is evicted from `active_jobs` while worker still holds C1.
            cancel1.store(true, Ordering::Release);
            while installer.active_job_count() > 0 {
                thread::sleep(Duration::from_millis(5));
            }

            // Start immediate Retry BEFORE allowing dying worker to unwind!
            let i2 = installer.clone();
            let d2 = data_root.clone();
            let c2 = cache_root.clone();
            let s2 = sample.spec.clone();
            let h2 = handle.clone();
            let t2 = thread::spawn(move || {
                i2.ensure_installed(ComponentInstallRequest {
                    data_root: d2,
                    cache_root: c2,
                    spec: s2,
                    fetch_handle: h2,
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: Arc::new(AtomicBool::new(false)),
                    on_progress: None,
                })
            });

            // Wait until Retry has registered its OWN fresh job in `active_jobs`, then release worker 1.
            while installer.active_job_count() == 0 {
                thread::sleep(Duration::from_millis(5));
            }
            {
                let (lock, cv) = &*allow_first_exit;
                *lock.lock().expect("exit") = true;
                cv.notify_all();
            }

            assert_eq!(t1.join().expect("t1"), ComponentInstallOutcome::Cancelled);
            assert!(matches!(
                t2.join().expect("t2"),
                ComponentInstallOutcome::Installed { .. }
            ));
        }

        // Part B: Panicking worker unblocks waiter cleanly instead of deadlocking.
        {
            let tmp = tempdir().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            fs::create_dir_all(&data_root).expect("data_root");

            let sample = build_sample_component(host_target_str(), false, "panic-safe");
            let archive = build_host_archive(&sample);
            let (_path, handle) = make_handle(&sample.spec, &archive, "panic-safe");
            let installer = SpeechComponentInstaller::with_providers(
                Arc::new(PanickingTransport),
                Arc::new(OsDiskSpaceProvider),
            );
            let out = installer.ensure_installed(ComponentInstallRequest {
                data_root,
                cache_root,
                spec: sample.spec,
                fetch_handle: handle,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert_eq!(
                out,
                ComponentInstallOutcome::Failed("speech_runtime_installer_panicked")
            );
        }
    }

    #[test]
    fn per_claimant_metering_and_repair_authority_isolation() {
        // Part A: Metered caller must not coalesce onto an active allow_metered download.
        {
            let tmp = tempdir().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            fs::create_dir_all(&data_root).expect("data_root");

            let sample = build_sample_component(host_target_str(), false, "meter-iso");
            let archive = build_host_archive(&sample);
            let (path, handle) = make_handle(&sample.spec, &archive, "meter-iso");

            let entered = Arc::new((Mutex::new(false), Condvar::new()));
            let release = Arc::new((Mutex::new(false), Condvar::new()));
            let mode = Arc::new(Mutex::new(ServerMode::StallUntilSignal {
                send_before_stall: 64,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            }));
            let server = TestServer::start(path, archive.clone(), mode);
            let installer = SpeechComponentInstaller::with_loopback(server.loopback());

            let i1 = installer.clone();
            let d1 = data_root.clone();
            let c1 = cache_root.clone();
            let s1 = sample.spec.clone();
            let h1 = handle.clone();
            let t1 = thread::spawn(move || {
                i1.ensure_installed(ComponentInstallRequest {
                    data_root: d1,
                    cache_root: c1,
                    spec: s1,
                    fetch_handle: h1,
                    is_metered: true,
                    allow_metered: true,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: Arc::new(AtomicBool::new(false)),
                    on_progress: None,
                })
            });

            {
                let (lock, cv) = &*entered;
                let mut g = lock.lock().expect("entered");
                while !*g {
                    g = cv.wait(g).expect("wait");
                }
            }

            // Caller 2 has is_metered=true, allow_metered=false -> MUST refuse MeteredBlocked immediately!
            let out2 = installer.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle.clone(),
                is_metered: true,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert_eq!(out2, ComponentInstallOutcome::MeteredBlocked);

            {
                let (lock, cv) = &*release;
                *lock.lock().expect("release") = true;
                cv.notify_all();
            }
            assert!(matches!(
                t1.join().expect("t1"),
                ComponentInstallOutcome::Installed { .. }
            ));
        }

        // Part B: repair_corrupt=false caller must not coalesce onto an active repair_corrupt=true job.
        {
            let tmp = tempdir().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            fs::create_dir_all(&data_root).expect("data_root");

            let sample = build_sample_component(host_target_str(), false, "repair-iso");
            write_installed_component(&data_root, &sample);
            // Tamper manifest on disk so it is repairable-invalid.
            fs::write(
                sample
                    .spec
                    .component_dir(&data_root)
                    .join(COMPONENT_MANIFEST_FILENAME),
                b"corrupt",
            )
            .expect("corrupt");

            let archive = build_host_archive(&sample);
            let (path, handle) = make_handle(&sample.spec, &archive, "repair-iso");
            let entered = Arc::new((Mutex::new(false), Condvar::new()));
            let release = Arc::new((Mutex::new(false), Condvar::new()));
            let mode = Arc::new(Mutex::new(ServerMode::StallUntilSignal {
                send_before_stall: 64,
                entered: Arc::clone(&entered),
                release: Arc::clone(&release),
            }));
            let server = TestServer::start(path, archive.clone(), mode);
            let installer = SpeechComponentInstaller::with_loopback(server.loopback());

            let i1 = installer.clone();
            let d1 = data_root.clone();
            let c1 = cache_root.clone();
            let s1 = sample.spec.clone();
            let h1 = handle.clone();
            let t1 = thread::spawn(move || {
                i1.ensure_installed(ComponentInstallRequest {
                    data_root: d1,
                    cache_root: c1,
                    spec: s1,
                    fetch_handle: h1,
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: true,
                    additional_same_volume_disk_bytes: 0,
                    cancel: Arc::new(AtomicBool::new(false)),
                    on_progress: None,
                })
            });

            {
                let (lock, cv) = &*entered;
                let mut g = lock.lock().expect("entered");
                while !*g {
                    g = cv.wait(g).expect("wait");
                }
            }

            let out2 = installer.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert_eq!(
                out2,
                ComponentInstallOutcome::Failed("speech_runtime_manifest_mismatch")
            );

            {
                let (lock, cv) = &*release;
                *lock.lock().expect("release") = true;
                cv.notify_all();
            }
            assert!(matches!(
                t1.join().expect("t1"),
                ComponentInstallOutcome::Installed { .. }
            ));
        }
    }

    #[test]
    fn cross_instance_c1_contention_cancel_and_race_winner_cache_hit() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(components_root(&data_root).join(".locks")).expect("locks");

        let sample = build_sample_component(host_target_str(), false, "c1-race");
        let archive = build_host_archive(&sample);
        let (path, handle) = make_handle(&sample.spec, &archive, "c1-race");
        let mode = Arc::new(Mutex::new(ServerMode::Normal));
        let server = TestServer::start(path, archive.clone(), mode);

        // Part A: Hold C1 externally; cancelling blocked installer returns Cancelled with 0 HTTP.
        let c1_target = install_lock_path(&data_root);
        let c1_guard = hold_lock(
            &c1_target,
            LockOptions {
                timeout: Duration::ZERO,
                ..LockOptions::default()
            },
        )
        .expect("hold C1");

        let inst_cancel = SpeechComponentInstaller::with_loopback(server.loopback());
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let f_clone = Arc::clone(&cancel_flag);
        let d_clone = data_root.clone();
        let c_clone = cache_root.clone();
        let s_clone = sample.spec.clone();
        let h_clone = handle.clone();
        let t_cancel = thread::spawn(move || {
            inst_cancel.ensure_installed(ComponentInstallRequest {
                data_root: d_clone,
                cache_root: c_clone,
                spec: s_clone,
                fetch_handle: h_clone,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: f_clone,
                on_progress: None,
            })
        });

        thread::sleep(Duration::from_millis(60));
        cancel_flag.store(true, Ordering::Release);
        assert_eq!(
            t_cancel.join().expect("join"),
            ComponentInstallOutcome::Cancelled
        );
        assert_eq!(server.hit_count(), 0);

        // Part B: While C1 is held, start Installer 2 (independent instance -> blocks on C1).
        // Publish `<manifest_sha256>` directly before releasing C1 -> Installer 2 MUST observe
        // the race winner under C1 and return cache_hit=true, 0 wire bytes, 0 HTTP requests!
        let inst_waiter = SpeechComponentInstaller::with_loopback(server.loopback());
        let barrier = Arc::new(Barrier::new(2));
        let b_clone = Arc::clone(&barrier);
        let d2 = data_root.clone();
        let c2 = cache_root.clone();
        let s2 = sample.spec.clone();
        let h2 = handle.clone();
        let t_waiter = thread::spawn(move || {
            b_clone.wait();
            inst_waiter.ensure_installed(ComponentInstallRequest {
                data_root: d2,
                cache_root: c2,
                spec: s2,
                fetch_handle: h2,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            })
        });
        barrier.wait();
        // Wait until Installer 2 has entered its active_jobs worker (waiting on C1).
        thread::sleep(Duration::from_millis(60));
        write_installed_component(&data_root, &sample);
        drop(c1_guard);

        assert!(matches!(
            t_waiter.join().expect("join waiter"),
            ComponentInstallOutcome::Installed {
                cache_hit: true,
                network_bytes_transferred: 0,
                ..
            }
        ));
        assert_eq!(server.hit_count(), 0);
    }

    #[test]
    fn error_mappings_corrupt_archive_corrupt_member_origin_offline_wrong_target() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data_root");

        let sample = build_sample_component(host_target_str(), false, "errs");
        let valid_archive = build_host_archive(&sample);

        // 1) Tampered archive bytes (mismatched SHA vs handle).
        let (path1, handle1) = make_handle(&sample.spec, &valid_archive, "tampered-arch");
        let mut tampered = valid_archive.clone();
        tampered[0] ^= 0xFF;
        let server1 = TestServer::start(path1, tampered, Arc::new(Mutex::new(ServerMode::Normal)));
        let inst1 = SpeechComponentInstaller::with_loopback(server1.loopback());
        assert_eq!(
            inst1.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle1,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Failed("speech_runtime_archive_mismatch")
        );
        assert!(!sample.spec.component_dir(&data_root).exists());

        // 2) Valid-SHA archive containing corrupt member -> speech_runtime_archive_corrupt.
        let mut bad_member = build_sample_component(host_target_str(), false, "errs");
        bad_member.files.get_mut("LICENSE.txt").unwrap().0[0] ^= 0xFF;
        let corrupt_member_archive = build_host_archive(&bad_member);
        let (path2, handle2) = make_handle(&sample.spec, &corrupt_member_archive, "bad-member");
        let server2 = TestServer::start(
            path2,
            corrupt_member_archive,
            Arc::new(Mutex::new(ServerMode::Normal)),
        );
        let inst2 = SpeechComponentInstaller::with_loopback(server2.loopback());
        assert_eq!(
            inst2.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle2,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Failed("speech_runtime_archive_corrupt")
        );
        assert!(!sample.spec.component_dir(&data_root).exists());

        // 3) 302 redirect to disallowed external host -> speech_runtime_origin_refused.
        let (path3, handle3) = make_handle(&sample.spec, &valid_archive, "redir");
        let server3 = TestServer::start(
            path3,
            valid_archive.clone(),
            Arc::new(Mutex::new(ServerMode::RedirectExternal(
                "https://evil.example/archive.bin",
            ))),
        );
        let inst3 = SpeechComponentInstaller::with_loopback(server3.loopback());
        assert_eq!(
            inst3.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle3,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Failed("speech_runtime_origin_refused")
        );

        // 4) HTTP 503 -> Offline("speech_runtime_download_offline").
        let (path4, handle4) = make_handle(&sample.spec, &valid_archive, "offline503");
        let server4 = TestServer::start(
            path4,
            valid_archive.clone(),
            Arc::new(Mutex::new(ServerMode::Status503)),
        );
        let inst4 = SpeechComponentInstaller::with_loopback(server4.loopback());
        assert_eq!(
            inst4.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle4,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Offline("speech_runtime_download_offline")
        );

        // 5) Wrong target spec -> 0 HTTP requests and 0 directories created on clean root.
        let clean_root = tmp.path().join("clean-wrong-target");
        fs::create_dir_all(&clean_root).expect("clean_root");
        let wrong = build_sample_component(other_target_str(), false, "wrong-t");
        let (path5, handle5) = make_handle(&wrong.spec, &valid_archive, "wrong-t");
        let server5 = TestServer::start(
            path5,
            valid_archive,
            Arc::new(Mutex::new(ServerMode::Normal)),
        );
        let inst5 = SpeechComponentInstaller::with_loopback(server5.loopback());
        assert_eq!(
            inst5.ensure_installed(ComponentInstallRequest {
                data_root: clean_root.clone(),
                cache_root: cache_root.clone(),
                spec: wrong.spec,
                fetch_handle: handle5,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Failed("speech_runtime_target_mismatch")
        );
        assert_eq!(server5.hit_count(), 0);
        assert!(!clean_root.join(COMPONENTS_SUBDIR).exists());
    }

    struct MockDiskSpace {
        available: Mutex<Option<u64>>,
        same_vol: Option<bool>,
        staging_dir_bonus: Option<(PathBuf, u64)>,
    }

    impl ComponentDiskSpaceProvider for MockDiskSpace {
        fn available_bytes(&self, _path: &Path) -> io::Result<u64> {
            let base = (*self.available.lock().expect("avail"))
                .ok_or_else(|| io::Error::other("disk query unavailable"))?;
            if let Some((ref orphan_dir, bonus)) = self.staging_dir_bonus
                && !orphan_dir.exists()
            {
                return Ok(base.saturating_add(bonus));
            }
            Ok(base)
        }

        fn same_volume(&self, _a: &Path, _b: &Path) -> io::Result<bool> {
            self.same_vol
                .ok_or_else(|| io::Error::other("volume unknown"))
        }
    }

    #[test]
    fn deterministic_disk_space_thresholds_none_cross_volume_and_staging_unblock() {
        let tmp = tempdir().expect("tempdir");
        let sample = build_sample_component(host_target_str(), false, "disk");
        let archive = build_host_archive(&sample);
        let (path, handle) = make_handle(&sample.spec, &archive, "disk");
        let server = TestServer::start(
            path,
            archive.clone(),
            Arc::new(Mutex::new(ServerMode::Normal)),
        );

        let comp_req =
            (archive.len() as u64) + sample.spec.unpacked_bytes() + COMPONENT_DISK_HEADROOM_BYTES;
        let model_req = 5_000_000u64;

        // 1) available_bytes == Err (None) fails closed with 0 writes/locks/HTTP.
        {
            let data_root = tmp.path().join("d-none");
            let cache_root = tmp.path().join("c-none");
            fs::create_dir_all(&data_root).expect("dir");
            let inst = SpeechComponentInstaller::with_loopback_and_disk_space(
                server.loopback(),
                Arc::new(MockDiskSpace {
                    available: Mutex::new(None),
                    same_vol: Some(true),
                    staging_dir_bonus: None,
                }),
            );
            let out = inst.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root,
                spec: sample.spec.clone(),
                fetch_handle: handle.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: model_req,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert_eq!(
                out,
                ComponentInstallOutcome::LowDisk {
                    free_space_bytes: None,
                    required_space_bytes: comp_req + model_req,
                }
            );
            assert!(!data_root.join(COMPONENTS_SUBDIR).exists());
            assert_eq!(server.hit_count(), 0);
        }

        // 2) Same-volume (Some(true)) & unknown-volume (None): free == required - 1 fails;
        //    free == required succeeds.
        for (label, same_vol) in [("same", Some(true)), ("unknown", None)] {
            let data_root = tmp.path().join(format!("d-{label}"));
            let cache_root = tmp.path().join(format!("c-{label}"));
            fs::create_dir_all(&data_root).expect("dir");
            let total_req = comp_req + model_req;
            let mock = Arc::new(MockDiskSpace {
                available: Mutex::new(Some(total_req - 1)),
                same_vol,
                staging_dir_bonus: None,
            });
            let inst = SpeechComponentInstaller::with_loopback_and_disk_space(
                server.loopback(),
                Arc::clone(&mock) as Arc<dyn ComponentDiskSpaceProvider>,
            );
            let tight = inst.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: model_req,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert_eq!(
                tight,
                ComponentInstallOutcome::LowDisk {
                    free_space_bytes: Some(total_req - 1),
                    required_space_bytes: total_req,
                }
            );
            assert!(!data_root.join(COMPONENTS_SUBDIR).exists());

            *mock.available.lock().expect("avail") = Some(total_req);
            let ok = inst.ensure_installed(ComponentInstallRequest {
                data_root,
                cache_root,
                spec: sample.spec.clone(),
                fetch_handle: handle.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: model_req,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert!(matches!(ok, ComponentInstallOutcome::Installed { .. }));
        }

        // 3) Separate volume (Some(false)): ignores `additional_same_volume_disk_bytes`.
        {
            let data_root = tmp.path().join("d-sep");
            let cache_root = tmp.path().join("c-sep");
            fs::create_dir_all(&data_root).expect("dir");
            let inst = SpeechComponentInstaller::with_loopback_and_disk_space(
                server.loopback(),
                Arc::new(MockDiskSpace {
                    available: Mutex::new(Some(comp_req)),
                    same_vol: Some(false),
                    staging_dir_bonus: None,
                }),
            );
            let ok = inst.ensure_installed(ComponentInstallRequest {
                data_root,
                cache_root,
                spec: sample.spec.clone(),
                fetch_handle: handle.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: u64::MAX / 2,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert!(matches!(ok, ComponentInstallOutcome::Installed { .. }));
        }

        // 4) Orphaned `.staging/` cleanup frees enough space under C1 to unblock tight disk!
        {
            let data_root = tmp.path().join("d-unblock");
            let cache_root = tmp.path().join("c-unblock");
            let orphan = components_root(&data_root)
                .join(".staging")
                .join("crashed-old");
            fs::create_dir_all(&orphan).expect("orphan");
            fs::write(orphan.join("junk.bin"), b"junk").expect("junk");

            let inst = SpeechComponentInstaller::with_loopback_and_disk_space(
                server.loopback(),
                Arc::new(MockDiskSpace {
                    available: Mutex::new(Some(comp_req - 1024)),
                    same_vol: Some(true),
                    staging_dir_bonus: Some((orphan.clone(), 4096)),
                }),
            );
            let ok = inst.ensure_installed(ComponentInstallRequest {
                data_root,
                cache_root,
                spec: sample.spec,
                fetch_handle: handle,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert!(matches!(ok, ComponentInstallOutcome::Installed { .. }));
            assert!(!orphan.exists());
        }
    }

    #[test]
    fn generation_preservation_use_lease_busy_and_explicit_repair() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data_root");

        // Pre-seed two valid generations: v0 (sibling that must always stay untouched) and v1.
        let v0 = build_sample_component(host_target_str(), false, "gen-v0");
        let v1 = build_sample_component(host_target_str(), false, "gen-v1");
        let v2 = build_sample_component(host_target_str(), false, "gen-v2");
        write_installed_component(&data_root, &v0);
        write_installed_component(&data_root, &v1);

        let v1_archive = build_host_archive(&v1);
        let v2_archive = build_host_archive(&v2);
        let (path_v1, handle_v1) = make_handle(&v1.spec, &v1_archive, "gen-v1");
        let (path_v2, handle_v2) = make_handle(&v2.spec, &v2_archive, "gen-v2");

        // Install v2 alongside v0 and v1: both v0 and v1 remain untouched and verified.
        let server_v2 = TestServer::start(
            path_v2,
            v2_archive,
            Arc::new(Mutex::new(ServerMode::Normal)),
        );
        let inst_v2 = SpeechComponentInstaller::with_loopback(server_v2.loopback());
        assert!(matches!(
            inst_v2.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: v2.spec.clone(),
                fetch_handle: handle_v2,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Installed { .. }
        ));
        assert!(matches!(
            inspect_component(&data_root, &v0.spec, Some(&cache_root)),
            ComponentInspectStatus::Installed(_)
        ));
        assert!(matches!(
            inspect_component(&data_root, &v1.spec, Some(&cache_root)),
            ComponentInspectStatus::Installed(_)
        ));

        // Acquire ComponentUseLease on valid v1, THEN tamper v1 on disk while leased.
        let (_verified_v1, lease_v1) =
            acquire_use_lease(&data_root, &v1.spec, Some(&cache_root)).expect("lease v1");
        fs::write(
            v1.spec.component_dir(&data_root).join("LICENSE.txt"),
            b"tampered!",
        )
        .expect("tamper v1");

        let server_v1 = TestServer::start(
            path_v1,
            v1_archive,
            Arc::new(Mutex::new(ServerMode::Normal)),
        );
        let inst_v1 = SpeechComponentInstaller::with_loopback(server_v1.loopback());

        // 1) repair_corrupt=false fails closed with 0 HTTP requests.
        assert_eq!(
            inst_v1.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: v1.spec.clone(),
                fetch_handle: handle_v1.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Failed("speech_runtime_component_invalid")
        );
        assert_eq!(server_v1.hit_count(), 0);

        // 2) repair_corrupt=true while leased returns Busy with 0 HTTP requests.
        assert_eq!(
            inst_v1.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: v1.spec.clone(),
                fetch_handle: handle_v1.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: true,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Busy
        );
        assert_eq!(server_v1.hit_count(), 0);

        // 3) Drop lease -> explicit repair quarantines damaged v1 into `.damaged/`,
        //    atomically publishes verified v1, and preserves valid siblings v0 & v2!
        drop(lease_v1);
        assert!(matches!(
            inst_v1.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: v1.spec.clone(),
                fetch_handle: handle_v1,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: true,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Installed { .. }
        ));
        assert_eq!(server_v1.hit_count(), 1);
        assert!(matches!(
            inspect_component(&data_root, &v0.spec, Some(&cache_root)),
            ComponentInspectStatus::Installed(_)
        ));
        assert!(matches!(
            inspect_component(&data_root, &v1.spec, Some(&cache_root)),
            ComponentInspectStatus::Installed(_)
        ));
        assert!(matches!(
            inspect_component(&data_root, &v2.spec, Some(&cache_root)),
            ComponentInspectStatus::Installed(_)
        ));
        assert!(
            components_root(&data_root)
                .join(".damaged")
                .read_dir()
                .expect("damaged dir")
                .next()
                .is_some(),
            "damaged dir should hold quarantined copy"
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_external_sharing_lock_on_damaged_dir_maps_to_busy() {
        use std::os::windows::fs::OpenOptionsExt;

        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data_root");

        let sample = build_sample_component(host_target_str(), false, "win-share");
        write_installed_component(&data_root, &sample);
        let dir = sample.spec.component_dir(&data_root);
        let target_file = dir.join("LICENSE.txt");
        fs::write(&target_file, b"tampered").expect("tamper");

        // Hold an external non-shared open file handle inside the damaged directory
        // (share_mode = 0) so `fs::rename` fails with ERROR_SHARING_VIOLATION / ACCESS_DENIED.
        let _held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&target_file)
            .expect("open exclusive handle");

        let archive = build_host_archive(&sample);
        let (path, handle) = make_handle(&sample.spec, &archive, "win-share");
        let server = TestServer::start(path, archive, Arc::new(Mutex::new(ServerMode::Normal)));
        let inst = SpeechComponentInstaller::with_loopback(server.loopback());

        assert_eq!(
            inst.ensure_installed(ComponentInstallRequest {
                data_root,
                cache_root,
                spec: sample.spec,
                fetch_handle: handle,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: true,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            }),
            ComponentInstallOutcome::Busy
        );
    }

    #[test]
    fn busy_io_error_classification_respects_platform_semantics() {
        let perm = io::Error::new(io::ErrorKind::PermissionDenied, "perm");
        #[cfg(windows)]
        assert!(crate::installer::is_busy_io_error(&perm));
        #[cfg(not(windows))]
        assert!(!crate::installer::is_busy_io_error(&perm));
        assert!(crate::installer::is_busy_io_error(&io::Error::new(
            io::ErrorKind::WouldBlock,
            "would block"
        )));
    }

    #[cfg(unix)]
    #[test]
    fn owned_subdir_symlinks_are_rejected_without_following_targets() {
        let tmp = tempdir().expect("tempdir");
        let sample = build_sample_component(host_target_str(), false, "own-sym");
        let archive = build_host_archive(&sample);
        let (path, handle) = make_handle(&sample.spec, &archive, "own-sym");
        let server = TestServer::start(path, archive, Arc::new(Mutex::new(ServerMode::Normal)));
        let inst = SpeechComponentInstaller::with_loopback(server.loopback());

        for subdir in [".locks", ".fetch", ".staging"] {
            let case_root = tmp.path().join(format!("case-{subdir}"));
            let data_root = case_root.join("data");
            let cache_root = case_root.join("cache");
            let decoy = case_root.join("decoy");
            fs::create_dir_all(components_root(&data_root)).expect("comp root");
            fs::create_dir_all(&cache_root).expect("cache");
            fs::create_dir_all(&decoy).expect("decoy");
            std::os::unix::fs::symlink(&decoy, components_root(&data_root).join(subdir))
                .expect("symlink owned subdir");

            let out = inst.ensure_installed(ComponentInstallRequest {
                data_root: data_root.clone(),
                cache_root: cache_root.clone(),
                spec: sample.spec.clone(),
                fetch_handle: handle.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert_eq!(
                out,
                ComponentInstallOutcome::Failed("speech_runtime_ancestor_symlink"),
                "symlinked {subdir} must fail closed"
            );
            assert!(
                fs::read_dir(&decoy).expect("decoy dir").next().is_none(),
                "installer must never write into symlinked {subdir} target"
            );
        }

        // Symlinked `.damaged` during explicit repair must also fail closed without writing to decoy.
        {
            let case_root = tmp.path().join("case-damaged");
            let data_root = case_root.join("data");
            let cache_root = case_root.join("cache");
            let decoy = case_root.join("decoy");
            fs::create_dir_all(&cache_root).expect("cache");
            fs::create_dir_all(&decoy).expect("decoy");
            write_installed_component(&data_root, &sample);
            fs::write(
                sample.spec.component_dir(&data_root).join("LICENSE.txt"),
                b"tampered",
            )
            .expect("tamper");
            std::os::unix::fs::symlink(&decoy, components_root(&data_root).join(".damaged"))
                .expect("symlink .damaged");

            let out = inst.ensure_installed(ComponentInstallRequest {
                data_root,
                cache_root,
                spec: sample.spec.clone(),
                fetch_handle: handle.clone(),
                is_metered: false,
                allow_metered: false,
                repair_corrupt: true,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            });
            assert_eq!(
                out,
                ComponentInstallOutcome::Failed("speech_runtime_ancestor_symlink")
            );
            assert!(fs::read_dir(&decoy).expect("decoy dir").next().is_none());
        }

        // Symlinked `.locks` during `acquire_use_lease` must fail closed without creating locks in decoy.
        {
            let case_root = tmp.path().join("case-lease-locks");
            let data_root = case_root.join("data");
            let cache_root = case_root.join("cache");
            let decoy = case_root.join("decoy");
            fs::create_dir_all(&cache_root).expect("cache");
            fs::create_dir_all(&decoy).expect("decoy");
            write_installed_component(&data_root, &sample);
            std::os::unix::fs::symlink(&decoy, components_root(&data_root).join(".locks"))
                .expect("symlink .locks");
            assert_eq!(
                acquire_use_lease(&data_root, &sample.spec, Some(&cache_root)).unwrap_err(),
                "speech_runtime_ancestor_symlink"
            );
            assert!(fs::read_dir(&decoy).expect("decoy dir").next().is_none());
        }
    }

    #[test]
    fn coalescing_enforces_second_claimant_disk_budget_even_when_staging_dir_exists() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data");
        fs::create_dir_all(&cache_root).expect("cache");

        let sample = build_sample_component(host_target_str(), false, "coal-disk");
        let archive = build_host_archive(&sample);
        let archive_len = archive.len() as u64;
        let (path, handle) = make_handle(&sample.spec, &archive, "coal-disk");
        let plan = SpeechComponentInstaller::new().plan(
            &data_root,
            &sample.spec,
            Some(&handle),
            Some(&cache_root),
        );
        let extra_model_bytes = 50 * 1024 * 1024u64;
        // Enough for Claimant 1 (`additional = 0`), NOT enough for Claimant 2 (`+50 MiB`).
        let free_bytes = plan.required_disk_bytes.saturating_add(1024 * 1024);
        let disk = Arc::new(MockDiskSpace {
            available: Mutex::new(Some(free_bytes)),
            same_vol: Some(true),
            staging_dir_bonus: None,
        });

        // Gate Claimant 1 mid-download so we deterministically create a live `.staging/` entry
        // while Claimant 1's active job is in `active_jobs`, then send Claimant 2.
        let entered = Arc::new((Mutex::new(false), Condvar::new()));
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        let mode = Arc::new(Mutex::new(ServerMode::StallUntilSignal {
            send_before_stall: (archive.len() / 2).max(1),
            entered: Arc::clone(&entered),
            release: Arc::clone(&release),
        }));
        let server = TestServer::start(path, archive, mode);
        let inst = SpeechComponentInstaller::with_loopback_and_disk_space(
            server.loopback(),
            disk as Arc<dyn ComponentDiskSpaceProvider>,
        );

        let inst1 = inst.clone();
        let d1 = data_root.clone();
        let c1 = cache_root.clone();
        let s1 = sample.spec.clone();
        let h1 = handle.clone();
        let t1 = thread::spawn(move || {
            inst1.ensure_installed(ComponentInstallRequest {
                data_root: d1,
                cache_root: c1,
                spec: s1,
                fetch_handle: h1,
                is_metered: false,
                allow_metered: false,
                repair_corrupt: false,
                additional_same_volume_disk_bytes: 0,
                cancel: Arc::new(AtomicBool::new(false)),
                on_progress: None,
            })
        });

        {
            let (lock, cvar) = &*entered;
            let mut started = lock.lock().expect("entered lock");
            while !*started {
                let (next, res) = cvar
                    .wait_timeout(started, Duration::from_secs(5))
                    .expect("wait entered");
                assert!(!res.timed_out(), "claimant 1 did not reach download hold");
                started = next;
            }
        }
        // Simulate Claimant 1 having created a live `.staging/` dir while still active.
        fs::create_dir_all(components_root(&data_root).join(".staging/live-job"))
            .expect("create live staging entry");

        // Claimant 2 requires +50 MiB more than free space: must get LowDisk, NEVER coalesce!
        let out2 = inst.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle,
            is_metered: false,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: extra_model_bytes,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        });
        // Claimant 1 may have already flushed a valid partial prefix to `.part`,
        // reducing Claimant 2's remaining archive disk need by up to `archive_len`.
        assert!(
            matches!(
                out2,
                ComponentInstallOutcome::LowDisk {
                    free_space_bytes: Some(f),
                    required_space_bytes,
                } if f == free_bytes
                    && required_space_bytes > free_bytes
                    && required_space_bytes <= plan.required_disk_bytes + extra_model_bytes
                    && required_space_bytes
                        >= plan.required_disk_bytes.saturating_sub(archive_len) + extra_model_bytes
            ),
            "expected LowDisk for Claimant 2, got {out2:?}"
        );

        {
            let (lock, cvar) = &*release;
            *lock.lock().expect("release lock") = true;
            cvar.notify_all();
        }
        assert!(matches!(
            t1.join().expect("join t1"),
            ComponentInstallOutcome::Installed { .. }
        ));
    }

    #[test]
    fn metered_offline_only_enforced_across_lost_partial_shared_jobs_and_valid_offline_hit() {
        let tmp = tempdir().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        fs::create_dir_all(&data_root).expect("data");
        fs::create_dir_all(&cache_root).expect("cache");

        let sample = build_sample_component(host_target_str(), false, "metered-offline");
        let archive = build_host_archive(&sample);
        let archive_sha = sha256_hex(&archive);
        let (path, handle) = make_handle(&sample.spec, &archive, "metered-offline");
        let mode = Arc::new(Mutex::new(ServerMode::Normal));
        let server = TestServer::start(path, archive.clone(), mode);
        let inst = SpeechComponentInstaller::with_loopback(server.loopback());

        // Helper to seed a complete bound `.part` + `.part.json` so `plan()` sees 0 incremental bytes.
        let archive_dest =
            fetch_archive_path(&data_root, &archive_sha, sample.spec.archive_format());
        let fetch_dir = archive_dest.parent().expect("fetch parent");
        let archive_name = archive_dest
            .file_name()
            .and_then(|n| n.to_str())
            .expect("archive name");
        let partial_path = fetch_dir.join(format!(".{archive_name}.{archive_sha}.part"));
        let binding_path = partial_path.with_extension("part.json");
        let seed_complete_partial = |bytes: &[u8]| {
            fs::create_dir_all(fetch_dir).expect("fetch dir");
            fs::write(&partial_path, bytes).expect("write .part");
            let binding = serde_json::json!({
                "sha256": archive_sha,
                "size_bytes": archive.len() as u64,
                "destination_name": archive_name,
                "representation": "identity",
            });
            fs::write(&binding_path, serde_json::to_vec(&binding).unwrap()).expect("write binding");
        };

        // 1. Two shared metered/no-override callers admitted on a 0-byte complete-partial plan,
        //    queued behind C1, while the complete partial vanishes BEFORE C1 is acquired:
        //    BOTH must receive MeteredBlocked with ZERO HTTP requests!
        seed_complete_partial(&archive);
        let pre_plan = inst.plan(&data_root, &sample.spec, Some(&handle), Some(&cache_root));
        assert_eq!(pre_plan.incremental_network_bytes, Some(0));

        let c1_path = install_lock_path(&data_root);
        fs::create_dir_all(c1_path.parent().expect("locks parent")).expect("locks dir");
        let c1_guard = hold_lock(&c1_path, LockOptions::default()).expect("hold C1");

        let spawn_metered_offline = |inst: SpeechComponentInstaller| {
            let d = data_root.clone();
            let c = cache_root.clone();
            let s = sample.spec.clone();
            let h = handle.clone();
            thread::spawn(move || {
                inst.ensure_installed(ComponentInstallRequest {
                    data_root: d,
                    cache_root: c,
                    spec: s,
                    fetch_handle: h,
                    is_metered: true,
                    allow_metered: false,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: Arc::new(AtomicBool::new(false)),
                    on_progress: None,
                })
            })
        };

        let t1 = spawn_metered_offline(inst.clone());
        let t2 = spawn_metered_offline(inst.clone());

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while inst.max_active_job_claimants() < 2 && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            inst.active_job_count(),
            1,
            "two metered/no-override callers should coalesce on one offline-only job"
        );
        assert_eq!(inst.max_active_job_claimants(), 2);

        // Delete the complete partial while BOTH callers are queued on C1!
        fs::remove_file(&partial_path).expect("remove .part");
        fs::remove_file(&binding_path).expect("remove .part.json");
        drop(c1_guard);

        assert_eq!(
            t1.join().expect("join t1"),
            ComponentInstallOutcome::MeteredBlocked
        );
        assert_eq!(
            t2.join().expect("join t2"),
            ComponentInstallOutcome::MeteredBlocked
        );
        assert_eq!(
            server.hit_count(),
            0,
            "lost complete partial on metered/no-override shared job MUST spend 0 HTTP requests"
        );

        // 1b. Mixed-permission concurrency: a network-capable caller (`allow_metered=true`) and an
        //     offline-only caller (`is_metered=true, allow_metered=false`) both enter while C1 is
        //     held and a complete partial exists. They MUST stay partitioned so when the
        //     network-capable caller cancels and the partial disappears, the offline-only caller
        //     still returns MeteredBlocked with 0 HTTP requests!
        seed_complete_partial(&archive);
        let c1_guard_mixed = hold_lock(&c1_path, LockOptions::default()).expect("hold C1 mixed");
        let net_cancel = Arc::new(AtomicBool::new(false));
        let net_cancel_thread = Arc::clone(&net_cancel);
        let t_net = {
            let inst = inst.clone();
            let d = data_root.clone();
            let c = cache_root.clone();
            let s = sample.spec.clone();
            let h = handle.clone();
            thread::spawn(move || {
                inst.ensure_installed(ComponentInstallRequest {
                    data_root: d,
                    cache_root: c,
                    spec: s,
                    fetch_handle: h,
                    is_metered: true,
                    allow_metered: true,
                    repair_corrupt: false,
                    additional_same_volume_disk_bytes: 0,
                    cancel: net_cancel_thread,
                    on_progress: None,
                })
            })
        };
        let t_off = spawn_metered_offline(inst.clone());

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while inst.active_job_count() < 2 && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(
            inst.active_job_count(),
            2,
            "offline-only and network-capable callers must partition into distinct jobs"
        );
        net_cancel.store(true, Ordering::Release);
        fs::remove_file(&partial_path).expect("remove .part mixed");
        fs::remove_file(&binding_path).expect("remove .part.json mixed");
        drop(c1_guard_mixed);

        assert_eq!(
            t_net.join().expect("join t_net"),
            ComponentInstallOutcome::Cancelled
        );
        assert_eq!(
            t_off.join().expect("join t_off"),
            ComponentInstallOutcome::MeteredBlocked
        );
        assert_eq!(
            server.hit_count(),
            0,
            "withdrawn network caller must never authorize HTTP for offline-only sibling"
        );

        // 2. Corrupted same-size complete partial while queued on C1 -> MeteredBlocked, 0 HTTP!
        let mut corrupt_archive = archive.clone();
        corrupt_archive[0] ^= 0xff;
        seed_complete_partial(&corrupt_archive);
        let corrupt_out = inst.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle.clone(),
            is_metered: true,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        });
        assert_eq!(corrupt_out, ComponentInstallOutcome::MeteredBlocked);
        assert_eq!(
            server.hit_count(),
            0,
            "corrupt complete partial on metered/no-override MUST NOT trigger HTTP fallback"
        );

        // 3. Valid complete partial offline completion (`is_metered=true, allow_metered=false`)
        //    -> Installed { cache_hit: true, network_bytes_transferred: 0 } with 0 HTTP!
        seed_complete_partial(&archive);
        let offline_complete = inst.ensure_installed(ComponentInstallRequest {
            data_root: data_root.clone(),
            cache_root: cache_root.clone(),
            spec: sample.spec.clone(),
            fetch_handle: handle.clone(),
            is_metered: true,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        });
        assert!(
            matches!(
                offline_complete,
                ComponentInstallOutcome::Installed {
                    cache_hit: true,
                    network_bytes_transferred: 0,
                    ..
                }
            ),
            "expected offline completion from verified .part, got {offline_complete:?}"
        );
        assert_eq!(server.hit_count(), 0);

        // 4. Valid offline cache hit (`is_metered=true, allow_metered=false`) on already-published
        //    component -> Installed { cache_hit: true, network_bytes_transferred: 0 } with 0 HTTP!
        let cache_hit_out = inst.ensure_installed(ComponentInstallRequest {
            data_root,
            cache_root,
            spec: sample.spec,
            fetch_handle: handle,
            is_metered: true,
            allow_metered: false,
            repair_corrupt: false,
            additional_same_volume_disk_bytes: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            on_progress: None,
        });
        assert!(
            matches!(
                cache_hit_out,
                ComponentInstallOutcome::Installed {
                    cache_hit: true,
                    network_bytes_transferred: 0,
                    ..
                }
            ),
            "expected offline cache hit, got {cache_hit_out:?}"
        );
        assert_eq!(server.hit_count(), 0);
    }
}
