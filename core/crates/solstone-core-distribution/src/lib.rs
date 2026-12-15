// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub mod acquire;
pub mod apple;
pub mod ar;
pub mod archive;
pub mod archive_census;
pub mod archive_contract;
pub mod archive_seal;
pub mod archive_taxonomy;
pub mod artifact_verify;
pub mod ced_windows;
pub mod ced_windows_arm64;
pub mod ced_windows_source;
pub mod cleanroom;
#[doc(hidden)]
pub mod cli_sign;
pub mod component_evidence;
mod container_seam;
pub mod controlled_build;
pub mod deb;
pub mod dev_package;
pub mod digest;
pub mod elf;
pub mod elf_gcc11;
pub mod elf_zlib;
pub mod ffmpeg_windows;
pub mod import_policy;
pub mod inspect;
pub mod installed_check;
pub mod inventory;
pub mod lanes;
pub mod layout;
pub mod llama_windows_arm64;
pub mod llama_windows_arm64_evidence;
pub mod llama_windows_arm64_generated;
mod llama_windows_capture;
mod llama_windows_config;
pub mod llama_windows_source;
pub mod macho;
pub mod manifest_verify;
pub mod mobile_inputs;
pub mod nvattest_windows;
pub mod nvattest_windows_arm64;
pub mod nvattest_windows_source;
pub mod onnx_runtime;
pub mod onnx_windows;
pub mod onnx_windows_source;
pub mod openmp_windows;
pub mod parakeet_windows;
pub mod parakeet_windows_arm64;
pub mod parakeet_windows_source;
pub mod pdfium;
pub mod pe;
pub mod pe_dependencies;
pub mod pinned_stage;
pub mod produce;
pub mod promote;
pub mod provenance;
pub mod publish;
pub mod record;
pub mod relocate;
mod restic_rclone_stage;
pub mod restic_windows;
pub mod restic_windows_inputs;
pub mod rfdetr_windows;
pub mod rfdetr_windows_arm64;
pub mod rfdetr_windows_source;
pub mod rpm;
pub mod screen_ocr;
pub mod select;
pub mod sign;
pub mod stage;
pub mod tar;
pub mod transparency;
pub use mobile_inputs::{
    RegorusBuildRevisionPin, ToolInputPin, mobile_input_pin, nvattest_input_pin, rclone_input_pin,
    read_test_ca_bundle_pem, regorus_build_revision_pin, restic_input_pin,
};
pub use nvattest_windows::{
    NVATTEST_SDK_REVISION, pinned_ca_bundle_sha256, pinned_regorus_revision,
};
pub use solstone_core_installed_payload::windows_payload;
mod windows_clang;
pub mod windows_pe_closure;
pub mod windows_publish;
pub mod zip;
mod zip_names;

use std::fs;
use std::io;
use std::path::Path;

#[cfg(test)]
use std::collections::BTreeMap;
#[cfg(test)]
use std::path::PathBuf;

use inventory::{
    Inventory, InventoryError, load_inventory, load_payload, repository_inventory_path,
};

const REQUIRED_LAYOUT_PAYLOAD: &[&str] = &[
    "solstone/talent/journal/contract/bundle.json",
    "solstone/think/contract/layout.json",
    "solstone/think/templates/segment_preamble.md",
];

pub fn validate_distribution_inventory(inventory_path: &Path) -> Result<Inventory, InventoryError> {
    let inventory = load_inventory(inventory_path)?;
    let payload = load_payload(inventory_path, &inventory)?;
    let missing = REQUIRED_LAYOUT_PAYLOAD
        .iter()
        .filter(|required| !payload.iter().any(|path| path == **required))
        .copied()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(InventoryError::new(format!(
            "missing required distribution layout anchor:\n  {}",
            missing.join("\n  ")
        )));
    }
    Ok(inventory)
}

pub fn discover_and_validate_inventory(start: &Path) -> Result<Inventory, InventoryError> {
    let path = repository_inventory_path(start).ok_or_else(|| {
        InventoryError::new(format!(
            "could not find core/distribution/inventory.toml from {}",
            start.display()
        ))
    })?;
    validate_distribution_inventory(&path)
}

#[cfg(test)]
#[test]
fn inventory_requires_every_runtime_layout_anchor() {
    let temporary = tempfile::tempdir().expect("temporary inventory");
    let distribution = temporary.path().join("core/distribution");
    let digest_source = temporary
        .path()
        .join("core/crates/solstone-core-local/src/install/rfdetr_install.rs");
    fs::create_dir_all(digest_source.parent().expect("digest-source parent"))
        .expect("create digest-source parent");
    fs::write(
        &digest_source,
        "pub const RFDETR_ENGINE_MACOS_METAL_ARM64_BINARY_SHA256: &str =\n    \"f15d89e24d44245e2288e0d9839e54d4495d6ebf1071e1f906805f2989d18c9e\";\n\
         pub const RFDETR_ENGINE_LINUX_CPU_X64_BINARY_SHA256: &str =\n    \"6f225708e4b9dafc39a085f1323bc426ca037b746b3be9c7c571d9be494306af\";\n\
         pub const RFDETR_ENGINE_LINUX_CPU_ARM64_BINARY_SHA256: &str =\n    \"14c47251ffd61a3ef0dc358c4b6a88d8718c5c3f266f4d79db9ae1440e3b6ecc\";\n",
    )
    .expect("write digest source");
    fs::create_dir_all(&distribution).expect("create distribution fixture");
    let repo_ced = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repo root")
        .join("core/distribution/licenses/ced");
    let dist_ced = distribution.join("licenses/ced");
    fs::create_dir_all(&dist_ced).expect("create ced licenses fixture");
    for entry in fs::read_dir(&repo_ced).expect("read ced licenses") {
        let entry = entry.expect("entry");
        fs::copy(entry.path(), dist_ced.join(entry.file_name())).expect("copy licence file");
    }
    fs::write(
        distribution.join("inventory.toml"),
        include_str!("../../../distribution/inventory.toml"),
    )
    .expect("write inventory");
    let payload = include_str!("../../../distribution/payload.txt")
        .replace("solstone/think/contract/layout.json\n", "");
    fs::write(distribution.join("payload.txt"), payload).expect("write payload");
    fs::create_dir_all(distribution.join("licenses/restic")).expect("create restic license dir");
    fs::write(
        distribution.join("licenses/restic/LICENSE"),
        "restic license",
    )
    .expect("write restic license");
    fs::create_dir_all(distribution.join("licenses/rclone")).expect("create rclone license dir");
    fs::write(
        distribution.join("licenses/rclone/LICENSE"),
        "rclone license",
    )
    .expect("write rclone license");
    let error = validate_distribution_inventory(&distribution.join("inventory.toml"))
        .expect_err("missing anchor must fail");
    assert!(
        error
            .to_string()
            .contains("solstone/think/contract/layout.json")
    );
}

#[derive(Clone, Copy)]
pub struct ContainerMeta<'a> {
    pub version: &'a str,
    pub basename: &'a str,
    pub deb_arch: &'a str,
    pub rpm_arch: &'a str,
}

pub fn write_containers(stage: &Path, out_dir: &Path, meta: ContainerMeta<'_>) -> io::Result<()> {
    fs::create_dir_all(out_dir)?;
    let [tar, deb_name, rpm_name] = inventory::artifact_archives(meta.basename);
    tar::write_tar_gz(stage, &out_dir.join(tar))?;
    deb::write_deb(
        stage,
        &out_dir.join(deb_name),
        deb::DebMeta {
            version: meta.version,
            arch: meta.deb_arch,
        },
    )?;
    rpm::write_rpm(
        stage,
        &out_dir.join(rpm_name),
        rpm::RpmMeta {
            version: meta.version,
            arch: meta.rpm_arch,
        },
    )?;
    Ok(())
}

#[cfg(test)]
#[test]
fn shell_installer_upgrade_policy_matches_release_metadata() {
    let script = include_str!("../../../distribution/install.sh");
    assert!(
        script
            .lines()
            .any(|line| { line == format!("SUPPORTED_UPGRADE_EPOCH={}", inspect::UPGRADE_EPOCH) })
    );
    assert!(script.lines().any(|line| {
        line == format!("SUPPORTED_RETENTION_WINDOW={}", inspect::RETENTION_WINDOW)
    }));
    assert!(
        script.lines().any(|line| {
            line == format!("BOOTSTRAP_REVISION={}", inspect::MIN_BOOTSTRAP_REVISION)
        })
    );
    assert!(script.lines().any(|line| {
        line == format!(
            "BOOTSTRAP_CONTRACT_VERSION={}",
            inspect::BOOTSTRAP_CONTRACT_VERSION
        )
    }));
    assert!(script.lines().any(|line| {
        line == format!("SUPPORTED_STATE_READER_MIN={}", inspect::STATE_READER_MIN)
    }));
}

pub fn helper_runtime_pair() -> (onnx_runtime::TargetSpec, Vec<u8>) {
    onnx_runtime::identity_fixture_wheel()
}

pub fn stage_helper_runtime(
    spec: &onnx_runtime::TargetSpec,
    bytes: &[u8],
) -> Result<onnx_runtime::StagedRuntime, onnx_runtime::StageError> {
    onnx_runtime::stage_from_bytes(spec, bytes)
}

pub fn stage_helper_runtime_from_path(
    spec: &onnx_runtime::TargetSpec,
    path: &Path,
) -> Result<onnx_runtime::StagedRuntime, onnx_runtime::StageError> {
    onnx_runtime::stage_from_path(spec, path)
}

pub fn helper_forbidden_runtime_pair() -> (onnx_runtime::TargetSpec, Vec<u8>) {
    onnx_runtime::forbidden_member_fixture_wheel()
}

pub fn helper_dependency_needles() -> &'static [&'static str] {
    &[elf::HELPER_SONAME, "onnxruntime"]
}

#[cfg(test)]
fn committed_inventory() -> Inventory {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../core/distribution/inventory.toml");
    load_inventory(&path).expect("committed inventory must parse")
}

#[cfg(test)]
#[test]
fn selection_from_default_cargo_output_names_missing_required_and_admitted_forbidden() {
    let inventory = committed_inventory();
    let output = PathBuf::from("/var/tmp/solstone-distribution-default-host-output");
    let artifacts_dir = PathBuf::from("/var/tmp/solstone-distribution-selected-artifacts");
    let _ = fs::remove_dir_all(&output);
    let _ = fs::remove_dir_all(&artifacts_dir);
    fs::create_dir_all(&output).expect("create fixture dir");
    fs::create_dir_all(&artifacts_dir).expect("create artifact dir");

    let forbidden = inventory.forbidden_bins();
    for name in &forbidden {
        fs::write(output.join(name), name.as_bytes()).expect("write stub fixture");
    }

    let target = inventory
        .target
        .iter()
        .find(|item| item.id == "linux-x86_64")
        .expect("linux target");
    let mut artifacts = BTreeMap::new();
    for entry in &inventory.entry {
        let inventory::Entry::Bin {
            package,
            bin,
            lane,
            targets,
            ..
        } = entry
        else {
            continue;
        };
        if !targets.iter().any(|item| item == "linux-x86_64") {
            continue;
        }
        let triple = if lane == "musl-static" {
            target.triple_musl.as_str()
        } else {
            target.triple_gnu.as_str()
        };
        let path = artifacts_dir.join(bin);
        fs::write(&path, bin.as_bytes()).expect("write selected artifact");
        artifacts.insert(
            select::ArtifactId {
                package: package.clone(),
                bin: bin.clone(),
                triple: triple.to_owned(),
            },
            path,
        );
    }

    let selection = select::select_artifacts(&inventory, "linux-x86_64", &artifacts)
        .expect("inventory-driven selection must succeed");
    let stage = PathBuf::from("/var/tmp/solstone-distribution-selected-stage");
    let _ = fs::remove_dir_all(&stage);
    select::stage_selected(&selection, &stage).expect("stage selected");
    let staged = stage::staged_files(&stage).expect("list staged");
    let present_in_output = forbidden
        .iter()
        .filter(|name| output.join(name).is_file())
        .count();
    let leaked = forbidden
        .iter()
        .filter(|name| staged.iter().any(|dest| dest.ends_with(name.as_str())))
        .cloned()
        .collect::<Vec<_>>();
    let _ = fs::remove_dir_all(&output);
    let _ = fs::remove_dir_all(&artifacts_dir);
    let _ = fs::remove_dir_all(&stage);
    assert_eq!(
        present_in_output,
        forbidden.len(),
        "fixture output must contain the full stub set"
    );
    assert!(leaked.is_empty(), "unexpected:\n  {}", leaked.join("\n  "));
    assert!(
        selection
            .admitted
            .contains("solstone-core-speakers-analyze"),
        "missing required:\n  solstone-core-speakers-analyze"
    );
    assert!(
        !selection.admitted.contains("setup-fixture-journal"),
        "admitted forbidden:\n  setup-fixture-journal"
    );
}

// These Linux container fixtures assert POSIX filesystem modes.
#[cfg(all(test, unix))]
#[test]
fn containers_disagree_on_required_entry() {
    let root = PathBuf::from("/var/tmp/solstone-distribution-container-stage");
    let out = PathBuf::from("/var/tmp/solstone-distribution-container-out");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&root).expect("create stage");

    stage::write_staged_file_mode(
        &root,
        "bin/solstone-core-speakers-analyze",
        b"helper",
        0o755,
    )
    .expect("stage helper");
    stage::write_staged_file(
        &root,
        "share/solstone/talent/journal/contract/bundle.json",
        b"{}",
    )
    .expect("stage contract bundle");

    let basename = committed_inventory()
        .artifact
        .render("1.0.22", "linux", "x86_64");
    write_containers(
        &root,
        &out,
        ContainerMeta {
            version: "1.0.22",
            basename: &basename,
            deb_arch: "amd64",
            rpm_arch: "x86_64",
        },
    )
    .expect("write containers");
    let [tar_name, deb_name, rpm_name] = inventory::artifact_archives(&basename);
    let tar_manifest = tar::tar_records(&fs::read(out.join(tar_name)).unwrap()).unwrap();
    let deb_manifest = deb::deb_records(&out.join(&deb_name)).unwrap();
    let rpm_manifest = rpm::rpm_records(&out.join(&rpm_name)).unwrap();
    let control = deb::deb_control_text(&out.join(&deb_name)).unwrap();
    let requires = rpm::rpm_requires(&out.join(&rpm_name)).unwrap();
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&out);
    record::compare_records("tar", &tar_manifest, "deb", &deb_manifest).expect("tar vs deb");
    record::compare_records("tar", &tar_manifest, "rpm", &rpm_manifest).expect("tar vs rpm");
    assert!(control.contains("Architecture: amd64"));
    assert!(control.contains("Package: solstone-journal"));
    assert!(control.contains("Version: 1.0.22"));
    assert!(!control.contains(elf::HELPER_SONAME));
    assert!(!requires.iter().any(|item| item == elf::HELPER_SONAME));
    assert!(tar_manifest.iter().any(
        |record| record.dest.ends_with("solstone-core-speakers-analyze") && record.mode == 0o755
    ));
    let inventory = committed_inventory();
    let x86 = inventory
        .target
        .iter()
        .find(|item| item.id == "linux-x86_64")
        .unwrap();
    let arm = inventory
        .target
        .iter()
        .find(|item| item.id == "linux-aarch64")
        .unwrap();
    assert_eq!(x86.deb_arch, "amd64");
    assert_eq!(x86.rpm_arch, "x86_64");
    assert_eq!(arm.deb_arch, "arm64");
    assert_eq!(arm.rpm_arch, "aarch64");
}

// These Linux container fixtures assert POSIX filesystem modes.
#[cfg(all(test, unix))]
#[test]
fn arch_mapping_modes_and_clean_package_depends() {
    let inventory = committed_inventory();
    let version = env!("CARGO_PKG_VERSION");
    let root = PathBuf::from("/var/tmp/solstone-distribution-arch-stage");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    stage::write_staged_file_mode(&root, "bin/solstone-core", b"core", 0o755).unwrap();
    stage::write_staged_file_mode(&root, "share/LICENSE", b"license", 0o644).unwrap();
    stage::write_staged_file_mode(
        &root,
        "lib/solstone_journal_models/assets/model.bin",
        b"m",
        0o644,
    )
    .unwrap();
    for target in inventory
        .target
        .iter()
        .filter(|target| target.os == inventory::OS_LINUX)
    {
        let out = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-arch-out-{}",
            target.id
        ));
        let _ = fs::remove_dir_all(&out);
        let basename = inventory.artifact.render(version, &target.os, &target.arch);
        write_containers(
            &root,
            &out,
            ContainerMeta {
                version,
                basename: &basename,
                deb_arch: &target.deb_arch,
                rpm_arch: &target.rpm_arch,
            },
        )
        .unwrap();
        let [tar_name, deb_name, rpm_name] = inventory::artifact_archives(&basename);
        let control = deb::deb_control_text(&out.join(&deb_name)).unwrap();
        let requires = rpm::rpm_requires(&out.join(&rpm_name)).unwrap();
        let arch = rpm::rpm_arch(&out.join(&rpm_name)).unwrap();
        assert!(control.contains("Package: solstone-journal"));
        assert!(control.contains(&format!("Version: {version}")));
        assert!(control.contains(&format!("Architecture: {}", target.deb_arch)));
        assert!(
            control
                .split([',', '\n'])
                .any(|item| item.trim() == "libgomp1 (>= 11)")
        );
        assert!(requires.iter().any(|item| item == "libgomp.so.1()(64bit)"));
        let triples = rpm::rpm_require_triples(&out.join(&rpm_name)).unwrap();
        for (want_name, want_flags, want_ver) in [
            ("glibc", 12, "2.34"),
            ("libstdc++.so.6(GLIBCXX_3.4.29)(64bit)", 0, ""),
            ("libc.so.6()(64bit)", 0, ""),
            ("libgcc_s.so.1()(64bit)", 0, ""),
            ("libgomp.so.1()(64bit)", 0, ""),
            ("libstdc++.so.6()(64bit)", 0, ""),
            ("libz.so.1()(64bit)", 0, ""),
        ] {
            assert!(
                triples.iter().any(|(name, flags, ver)| name == want_name
                    && *flags == want_flags
                    && ver == want_ver),
                "rpm require triples missing ({want_name}, {want_flags}, {want_ver})"
            );
        }
        for (_soname, deb_col, rpm_col) in elf::NON_GLIBC_SYSTEM_NEEDED {
            assert!(!deb_col.is_empty(), "deb token must not be empty");
            assert!(!rpm_col.is_empty(), "rpm token must not be empty");
            assert!(
                control
                    .split([',', '\n'])
                    .any(|item| item.trim() == *deb_col),
                "deb control missing {deb_col}"
            );
            assert!(
                triples.iter().any(|(name, _, _)| name == rpm_col),
                "rpm triples missing {rpm_col}"
            );
        }
        assert_eq!(arch, target.rpm_arch);
        match target.id.as_str() {
            "linux-x86_64" => {
                assert_eq!(target.deb_arch, "amd64");
                assert_eq!(target.rpm_arch, "x86_64");
            }
            "linux-aarch64" => {
                assert_eq!(target.deb_arch, "arm64");
                assert_eq!(target.rpm_arch, "aarch64");
            }
            other => panic!("unexpected target {other}"),
        }
        for records in [
            tar::tar_records(&fs::read(out.join(&tar_name)).unwrap()).unwrap(),
            deb::deb_records(&out.join(&deb_name)).unwrap(),
            rpm::rpm_records(&out.join(&rpm_name)).unwrap(),
        ] {
            for record in &records {
                if record.dest.starts_with("bin/") {
                    assert_eq!(record.mode, 0o755, "{}", record.dest);
                } else {
                    assert_eq!(record.mode, 0o644, "{}", record.dest);
                }
            }
        }
        for needle in helper_dependency_needles() {
            assert!(
                !control.contains(needle),
                "deb Depends must not name {needle}"
            );
            assert!(
                !requires.iter().any(|item| item.contains(needle)),
                "rpm requires must not name {needle}"
            );
        }
        let _ = fs::remove_dir_all(&out);
    }
    let _ = fs::remove_dir_all(&root);
}

#[cfg(test)]
#[test]
fn two_constructions_are_byte_identical() {
    let root = PathBuf::from("/var/tmp/solstone-distribution-repro-stage");
    let left = PathBuf::from("/var/tmp/solstone-distribution-repro-left");
    let right = PathBuf::from("/var/tmp/solstone-distribution-repro-right");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&left);
    let _ = fs::remove_dir_all(&right);
    fs::create_dir_all(&root).expect("stage");
    stage::write_staged_file_mode(&root, "bin/solstone-core", b"core", 0o755).unwrap();
    stage::write_staged_file(&root, "share/LICENSE", b"license").unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let basename = committed_inventory()
        .artifact
        .render(version, "linux", "x86_64");
    let meta = ContainerMeta {
        version,
        basename: &basename,
        deb_arch: "amd64",
        rpm_arch: "x86_64",
    };
    write_containers(&root, &left, meta).unwrap();
    write_containers(&root, &right, meta).unwrap();
    inspect::write_sidecars(
        &left,
        "linux",
        &inspect::ReleaseInfo {
            product: "solstone-journal",
            version,
            target: "linux-x86_64",
            commit: "abc",
            lock_sha256: "def",
            archive_chain: None,
        },
        &basename,
    )
    .unwrap();
    inspect::write_sidecars(
        &right,
        "linux",
        &inspect::ReleaseInfo {
            product: "solstone-journal",
            version,
            target: "linux-x86_64",
            commit: "abc",
            lock_sha256: "def",
            archive_chain: None,
        },
        &basename,
    )
    .unwrap();
    for name in inventory::artifact_set(&basename) {
        assert_eq!(
            fs::read(left.join(&name)).unwrap(),
            fs::read(right.join(&name)).unwrap(),
            "{name}"
        );
    }
    assert_eq!(
        inspect::self_inspect(&left, &basename).unwrap(),
        inspect::self_inspect(&right, &basename).unwrap()
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&left);
    let _ = fs::remove_dir_all(&right);
}

#[cfg(test)]
#[test]
fn helper_runtime_sources_are_byte_identical() {
    let (spec, wheel) = helper_runtime_pair();
    let local_dir = PathBuf::from("/var/tmp/solstone-distribution-runtime-local");
    let _ = fs::remove_dir_all(&local_dir);
    fs::create_dir_all(&local_dir).unwrap();
    let wheel_path = local_dir.join("wheel.bin");
    fs::write(&wheel_path, &wheel).unwrap();
    let from_memory = stage_helper_runtime(&spec, &wheel).unwrap();
    let from_path = stage_helper_runtime_from_path(&spec, &wheel_path).unwrap();
    let _ = fs::remove_dir_all(&local_dir);
    assert_eq!(from_memory, from_path);
}

#[cfg(test)]
#[test]
fn lanes_refuse_wrong_or_missing_zig() {
    lanes::check_zig_version("0.16.0").unwrap();
    let missing = lanes::check_zig_version("").unwrap_err().to_string();
    let wrong = lanes::check_zig_version("0.15.0").unwrap_err().to_string();
    assert!(missing.contains("missing required:"));
    assert!(wrong.contains("unexpected:"));
}

#[cfg(test)]
#[test]
fn gnu_lane_sets_host_target_and_wrapper_vars() {
    let inventory = committed_inventory();
    let target = inventory
        .target
        .iter()
        .find(|item| item.id == "linux-x86_64")
        .unwrap();
    let env = lanes::gnu_lane_env(
        target,
        Path::new("/var/tmp/solstone-distribution-wrappers"),
        Path::new("/opt/zig/lib"),
        Path::new("/repo"),
        Some(Path::new("/repo/target/link/linux-x86_64")),
        "x86_64-unknown-linux-gnu",
    )
    .unwrap();
    assert_eq!(
        env.vars
            .get("CARGO_UNSTABLE_TARGET_APPLIES_TO_HOST")
            .unwrap(),
        "true"
    );
    assert_eq!(
        env.vars.get("CARGO_TARGET_APPLIES_TO_HOST").unwrap(),
        "false"
    );
    assert!(
        env.vars
            .contains_key("CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER")
    );
    assert!(env.vars.contains_key("AR_x86_64_unknown_linux_gnu"));
    assert!(env.vars.contains_key("RANLIB_x86_64_unknown_linux_gnu"));
    assert!(
        env.vars
            .contains_key("BINDGEN_EXTRA_CLANG_ARGS_x86_64_unknown_linux_gnu")
    );
    assert!(
        env.vars
            .get(lanes::describe_cc_key())
            .unwrap()
            .contains("x86_64-linux-gnu.2.27")
    );
    let musl = lanes::musl_lane_env(
        target,
        Path::new("/var/tmp/solstone-distribution-wrappers-musl"),
        "x86_64-unknown-linux-gnu",
    )
    .unwrap();
    assert!(
        musl.vars
            .contains_key("CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER")
    );
    assert!(musl.vars.contains_key("AR_x86_64_unknown_linux_musl"));
    assert!(!musl.vars.keys().any(|key| key.contains("RUSTFLAGS")));
    assert_eq!(env.vars.get("ORT_PREFER_DYNAMIC_LINK").unwrap(), "true");
    let wrapper = env.wrappers.values().next().unwrap();
    assert!(wrapper.contains("exec zig"));
    assert!(!env.vars.keys().any(|key| key.contains("RUSTFLAGS")));
}

#[cfg(test)]
#[test]
fn elf_reader_accepts_gnu_and_static_and_rejects_bad_inputs() {
    let gnu = elf::fixture_gnu_dynamic(
        elf::machine_x86_64(),
        "/lib64/ld-linux-x86-64.so.2",
        &[elf::HELPER_SONAME, "libc.so.6"],
        Some(elf::HELPER_RUNPATH),
        elf::GLIBC_CEILING,
    );
    let info = elf::parse_elf(&gnu).expect("parse gnu");
    elf::inspect_gnu_helper(
        &info,
        elf::machine_x86_64(),
        Some(elf::HELPER_RUNPATH),
        &[elf::HELPER_SONAME],
    )
    .unwrap();
    assert_eq!(info.runpath.as_deref(), Some(elf::HELPER_RUNPATH));
    assert!(info.needed.iter().any(|item| item == elf::HELPER_SONAME));

    let high = elf::fixture_gnu_dynamic(
        elf::machine_x86_64(),
        "/lib64/ld-linux-x86-64.so.2",
        &["libc.so.6"],
        None,
        (2, 35),
    );
    assert!(
        elf::admit_elf("high", &high, elf::machine_x86_64(), "lib", None, &[],)
            .unwrap_err()
            .to_string()
            .contains("GLIBC_2.35")
    );

    let musl = elf::fixture_static_musl(elf::machine_x86_64());
    let musl_info = elf::parse_elf(&musl).unwrap();
    elf::inspect_core_family(&musl_info, elf::machine_x86_64()).unwrap();
    assert!(
        elf::inspect_musl_static(&musl_info, elf::machine_aarch64())
            .unwrap_err()
            .to_string()
            .contains("e_machine")
    );
    let committed = elf::committed_gnu_dynamic();
    assert_eq!(committed, gnu.as_slice());
    assert_eq!(elf::committed_static_musl(), musl.as_slice());
    let committed_info = elf::parse_elf(committed).expect("committed gnu");
    elf::inspect_gnu_helper(
        &committed_info,
        elf::machine_x86_64(),
        Some(elf::HELPER_RUNPATH),
        &[elf::HELPER_SONAME],
    )
    .unwrap();

    let wrong_interp = elf::fixture_gnu_dynamic(
        elf::machine_x86_64(),
        "/lib/ld-musl-x86_64.so.1",
        &[elf::HELPER_SONAME],
        Some(elf::HELPER_RUNPATH),
        elf::GLIBC_CEILING,
    );
    assert!(
        elf::inspect_gnu_helper(
            &elf::parse_elf(&wrong_interp).unwrap(),
            elf::machine_x86_64(),
            Some(elf::HELPER_RUNPATH),
            &[elf::HELPER_SONAME],
        )
        .unwrap_err()
        .to_string()
        .contains("PT_INTERP")
    );
    let wrong_runpath = elf::fixture_gnu_dynamic(
        elf::machine_x86_64(),
        "/lib64/ld-linux-x86-64.so.2",
        &[elf::HELPER_SONAME],
        Some("$ORIGIN/../lib/other"),
        elf::GLIBC_CEILING,
    );
    assert!(
        elf::inspect_gnu_helper(
            &elf::parse_elf(&wrong_runpath).unwrap(),
            elf::machine_x86_64(),
            Some(elf::HELPER_RUNPATH),
            &[elf::HELPER_SONAME],
        )
        .unwrap_err()
        .to_string()
        .contains("DT_RUNPATH")
    );
    let wrong_needed = elf::fixture_gnu_dynamic(
        elf::machine_x86_64(),
        "/lib64/ld-linux-x86-64.so.2",
        &["libc.so.6"],
        Some(elf::HELPER_RUNPATH),
        elf::GLIBC_CEILING,
    );
    assert!(
        elf::inspect_gnu_helper(
            &elf::parse_elf(&wrong_needed).unwrap(),
            elf::machine_x86_64(),
            Some(elf::HELPER_RUNPATH),
            &[elf::HELPER_SONAME],
        )
        .unwrap_err()
        .to_string()
        .contains("DT_NEEDED")
    );
    assert!(
        elf::inspect_core_family(&info, elf::machine_x86_64())
            .unwrap_err()
            .to_string()
            .contains("dynamic core-family")
    );

    let mut stripped = gnu.clone();
    // Drop section headers; dynamic info is parsed entirely from PT_DYNAMIC / PT_LOAD.
    stripped[40..48].copy_from_slice(&0_u64.to_le_bytes());
    stripped[60..62].copy_from_slice(&0_u16.to_le_bytes());
    let stripped_info = elf::parse_elf(&stripped).expect("parse stripped gnu");
    assert_eq!(stripped_info, info);
}

#[cfg(test)]
#[test]
fn archive_and_zip_refuse_escapes_and_digest_mismatch() {
    assert_eq!(
        archive::refuse_escape("/abs").unwrap_err(),
        archive::ArchiveEscape::AbsolutePath
    );
    assert_eq!(
        archive::refuse_escape("a/../b").unwrap_err(),
        archive::ArchiveEscape::ParentTraversal
    );
    let (spec, mut wheel) = helper_runtime_pair();
    wheel[0] ^= 1;
    let error = stage_helper_runtime(&spec, &wheel).unwrap_err().to_string();
    assert!(error.contains("missing required:"));
    let (forbidden_spec, forbidden_wheel) = helper_forbidden_runtime_pair();
    let forbidden = stage_helper_runtime(&forbidden_spec, &forbidden_wheel)
        .unwrap_err()
        .to_string();
    assert!(forbidden.contains("unexpected:"));
}

#[cfg(test)]
#[test]
fn provenance_binds_the_cargo_executable_instead_of_debug_sidecars() {
    let cases = [
        (
            "x86_64-pc-windows-msvc",
            "C:/work/x86_64-pc-windows-msvc/release/solstone-core.exe",
            "C:/work/x86_64-pc-windows-msvc/release/solstone_core.pdb",
        ),
        (
            "x86_64-unknown-linux-musl",
            "/work/x86_64-unknown-linux-musl/release/solstone-core",
            "/work/x86_64-unknown-linux-musl/release/solstone-core.debug",
        ),
        (
            "aarch64-apple-darwin",
            "/work/aarch64-apple-darwin/release/solstone-core",
            "/work/aarch64-apple-darwin/release/solstone-core.dSYM",
        ),
    ];
    let native_windows = cfg!(windows).then_some((
        "x86_64-pc-windows-msvc",
        r"C:\work\x86_64-pc-windows-msvc\release\solstone-core.exe",
        r"C:\work\x86_64-pc-windows-msvc\release\solstone_core.pdb",
    ));
    for (triple, executable, sidecar) in cases.into_iter().chain(native_windows) {
        let mut message = serde_json::json!({
            "reason": "compiler-artifact",
            "package_id": "path+file:///repo/core/crates/solstone-core#2.0.0",
            "target": {"name": "solstone-core", "kind": ["bin"]},
            "filenames": [executable, sidecar],
            "executable": executable
        });
        for filenames in [[executable, sidecar], [sidecar, executable]] {
            message["filenames"] = serde_json::json!(filenames);
            let artifacts = provenance::bind_cargo_json(&message.to_string(), triple).unwrap();
            assert_eq!(artifacts.len(), 1);
            let (id, path) = artifacts.first_key_value().unwrap();
            assert_eq!(id.package, "solstone-core");
            assert_eq!(id.triple, triple);
            assert_eq!(path, &PathBuf::from(executable));
        }
        message["executable"] = serde_json::Value::Null;
        assert!(
            provenance::bind_cargo_json(&message.to_string(), triple)
                .unwrap()
                .is_empty()
        );
        message.as_object_mut().unwrap().remove("executable");
        assert!(
            provenance::bind_cargo_json(&message.to_string(), triple)
                .unwrap()
                .is_empty()
        );
        message["executable"] = serde_json::json!("C:/other/solstone-core.exe");
        assert!(provenance::bind_cargo_json(&message.to_string(), triple).is_err());
    }
}

#[cfg(test)]
#[test]
fn provenance_refuses_dirty_stale_and_wrong_commit() {
    assert!(
        provenance::require_clean(true)
            .unwrap_err()
            .to_string()
            .contains("dirty-tree")
    );
    assert!(
        provenance::require_commit("aaa", "bbb")
            .unwrap_err()
            .to_string()
            .contains("mismatched-commit")
    );
    assert!(
        provenance::require_lock("aaa", "bbb")
            .unwrap_err()
            .to_string()
            .contains("stale-lock")
    );
    let json = r#"{"reason":"compiler-artifact","package_id":"solstone-core 1.0.22","target":{"name":"solstone-core","kind":["bin"]},"filenames":["/work/x86_64-unknown-linux-musl/release/solstone-core"],"executable":"/work/x86_64-unknown-linux-musl/release/solstone-core"}"#;
    let artifacts = provenance::bind_cargo_json(json, "x86_64-unknown-linux-musl").unwrap();
    assert_eq!(artifacts.len(), 1);
    assert_eq!(
        artifacts.keys().next().unwrap().triple,
        "x86_64-unknown-linux-musl"
    );
    // A host-layout artifact carries no triple component, so it stays unstamped
    // and `refuse_wrong_triple` rejects it. This is the guard the old
    // substring match provided and the exact-match must not lose.
    let host = r#"{"reason":"compiler-artifact","package_id":"solstone-core 1.0.22","target":{"name":"solstone-core","kind":["bin"]},"filenames":["/work/release/solstone-core"],"executable":"/work/release/solstone-core"}"#;
    let host_artifacts = provenance::bind_cargo_json(host, "x86_64-unknown-linux-musl").unwrap();
    assert_eq!(host_artifacts.keys().next().unwrap().triple, "");
    // And an Apple triple binds, which the substring form could never do.
    let apple = r#"{"reason":"compiler-artifact","package_id":"solstone-core 1.0.22","target":{"name":"solstone-core","kind":["bin"]},"filenames":["/work/aarch64-apple-darwin/release/solstone-core"],"executable":"/work/aarch64-apple-darwin/release/solstone-core"}"#;
    let apple_artifacts = provenance::bind_cargo_json(apple, "aarch64-apple-darwin").unwrap();
    assert_eq!(
        apple_artifacts.keys().next().unwrap().triple,
        "aarch64-apple-darwin"
    );
    let modern = r#"{"reason":"compiler-artifact","package_id":"path+file:///repo/core/crates/solstone-core-journal-bin#1.0.22","target":{"name":"solstone-core-journal","kind":["bin"]},"filenames":["/work/x86_64-unknown-linux-musl/release/solstone-core-journal"],"executable":"/work/x86_64-unknown-linux-musl/release/solstone-core-journal"}"#;
    let modern_artifacts =
        provenance::bind_cargo_json(modern, "x86_64-unknown-linux-musl").unwrap();
    assert_eq!(
        modern_artifacts.keys().next().unwrap().package,
        "solstone-core-journal-bin"
    );
    let ffmpeg_build_script = r#"{"reason":"build-script-executed","package_id":"path+file:///repo/core/vendor/ffmpeg-sys-next#ffmpeg-sys-next@9.0.0","out_dir":"/work/ffmpeg-out"}"#;
    assert_eq!(
        provenance::bind_ffmpeg_build_script_out_dirs(ffmpeg_build_script),
        vec![PathBuf::from("/work/ffmpeg-out")]
    );
}

#[cfg(test)]
#[test]
fn promotion_is_atomic_after_each_successive_write() {
    let prior = b"previous-tree";
    for step in promote::PromoteStep::for_os("linux").expect("linux") {
        let dest = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-promote-dest-{}",
            step.as_str()
        ));
        let work = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-promote-work-{}",
            step.as_str()
        ));
        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&dest).unwrap();
        fs::write(dest.join("marker"), prior).unwrap();
        let before = promote::snapshot_dir(&dest).unwrap();
        let request = promote::PromoteRequest {
            dest: dest.clone(),
            work: work.clone(),
            tree: vec![("bin/solstone-core".into(), b"core".to_vec(), 0o755)],
            version: "1.0.22".into(),
            basename: committed_inventory()
                .artifact
                .render("1.0.22", "linux", "x86_64"),
            os: "linux".into(),
            arch: "linux-x86_64".into(),
            deb_arch: "amd64".into(),
            rpm_arch: "x86_64".into(),
            dirty: false,
            observed: provenance::Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: provenance::Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: Some(step.as_str().to_owned()),
            apple: None,
            inventory: committed_inventory(),
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            archives: Vec::new(),
            stage_mutator: None,
        };
        let result = promote::promote(&request);
        assert!(result.is_err(), "{}", step.as_str());
        let after = promote::snapshot_dir(&dest).unwrap();
        assert_eq!(before, after, "{}", step.as_str());
        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
    }
}

#[cfg(test)]
#[test]
fn macos_missing_archive_chain_refuses_before_signing_and_preserves_destination() {
    let root = tempfile::Builder::new()
        .prefix("solstone-distribution-macos-chain-gate-")
        .tempdir_in("/var/tmp")
        .expect("temporary promotion root");
    let dest = root.path().join("dest");
    let work = root.path().join("work");
    fs::create_dir_all(&dest).expect("create destination");
    fs::write(dest.join("marker"), b"previous-tree").expect("write destination marker");
    let before = promote::snapshot_dir(&dest).expect("snapshot destination");
    let request = promote::PromoteRequest {
        dest: dest.clone(),
        work,
        tree: vec![("bin/solstone-core".into(), b"core".to_vec(), 0o755)],
        version: "1.0.22".into(),
        basename: committed_inventory()
            .artifact
            .render("1.0.22", "macos", "arm64"),
        os: inventory::OS_MACOS.into(),
        arch: "macos-arm64".into(),
        deb_arch: "amd64".into(),
        rpm_arch: "x86_64".into(),
        dirty: false,
        observed: provenance::Provenance {
            commit: "aaa".into(),
            lock_sha256: "bbb".into(),
        },
        expected: provenance::Provenance {
            commit: "aaa".into(),
            lock_sha256: "bbb".into(),
        },
        fail_after: None,
        apple: Some(inventory::Apple {
            team_id: "fixture-team".into(),
            app_identity: "fixture-app".into(),
            notary_profile: "fixture-profile".into(),
            keychain: "fixture.keychain".into(),
            codesign_path: "codesign".into(),
            xcode: "xcode".into(),
            notarytool: "notarytool".into(),
            compatible_notarytools: Vec::new(),
        }),
        inventory: committed_inventory(),
        build_inputs: Vec::new(),
        fail_evidence_install: false,
        archives: Vec::new(),
        stage_mutator: None,
    };

    // This host has no Apple signing toolchain. Reaching the named chain
    // refusal proves promotion stopped before it could try codesign or notarytool.
    let error = promote::promote(&request).expect_err("missing chain refuses before signing");
    assert!(error.message.contains("could not read archive chain"));
    assert_eq!(
        promote::snapshot_dir(&dest).expect("snapshot destination"),
        before
    );
}

#[cfg(test)]
#[test]
fn emitted_basenames_follow_inventory_template_for_both_targets() {
    let inventory = committed_inventory();
    let version = env!("CARGO_PKG_VERSION");
    assert!(
        inventory.artifact.basename.contains("{version}")
            && inventory.artifact.basename.contains("{os}")
            && inventory.artifact.basename.contains("{arch}"),
        "inventory basename must stay a template"
    );
    assert_eq!(
        inventory
            .target
            .iter()
            .filter(|target| target.is_macos())
            .count(),
        1
    );
    for target in inventory
        .target
        .iter()
        .filter(|target| target.os == inventory::OS_LINUX)
    {
        let dest = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-basename-dest-{}",
            target.id
        ));
        let work = PathBuf::from(format!(
            "/var/tmp/solstone-distribution-basename-work-{}",
            target.id
        ));
        let _ = fs::remove_dir_all(&dest);
        let _ = fs::remove_dir_all(&work);
        let basename = inventory.artifact.render(version, &target.os, &target.arch);
        assert_eq!(
            basename,
            format!("solstone-journal-{version}-linux-{}", target.arch)
        );
        promote::promote(&promote::PromoteRequest {
            dest: dest.clone(),
            work,
            tree: vec![("bin/solstone-core".into(), b"core".to_vec(), 0o755)],
            version: version.to_owned(),
            basename: basename.clone(),
            os: target.os.clone(),
            arch: target.id.clone(),
            deb_arch: target.deb_arch.clone(),
            rpm_arch: target.rpm_arch.clone(),
            dirty: false,
            observed: provenance::Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            expected: provenance::Provenance {
                commit: "aaa".into(),
                lock_sha256: "bbb".into(),
            },
            fail_after: None,
            apple: None,
            inventory: inventory.clone(),
            build_inputs: Vec::new(),
            fail_evidence_install: false,
            archives: Vec::new(),
            stage_mutator: None,
        })
        .unwrap();
        let expected = inventory::artifact_set(&basename);
        let mut found = fs::read_dir(&dest)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        found.sort();
        let mut expected_names = expected.to_vec();
        expected_names.sort();
        assert_eq!(found, expected_names, "{}", target.id);
        for name in [
            "tree.tar.gz",
            "tree.deb",
            "tree.rpm",
            ".sha256",
            ".manifest.json",
            ".release",
        ] {
            assert!(
                !found.iter().any(|item| item == name),
                "{} still emits {name}",
                target.id
            );
        }
        let _ = fs::remove_dir_all(&dest);
    }
}

#[cfg(test)]
#[test]
fn select_refuses_wrong_triple_and_missing_required() {
    let inventory = committed_inventory();
    let mut artifacts = BTreeMap::new();
    artifacts.insert(
        select::ArtifactId {
            package: "solstone-core".into(),
            bin: "solstone-core".into(),
            triple: "powerpc-unknown-linux-gnu".into(),
        },
        PathBuf::from("/nope"),
    );
    let error = select::refuse_wrong_triple(&inventory, "linux-x86_64", &artifacts)
        .unwrap_err()
        .to_string();
    assert!(error.contains("powerpc-unknown-linux-gnu"));
    let empty = BTreeMap::new();
    let missing = select::select_artifacts(&inventory, "linux-x86_64", &empty)
        .unwrap_err()
        .to_string();
    assert!(missing.contains("missing required:"));
    let mut extra_artifacts = BTreeMap::new();
    extra_artifacts.insert(
        select::ArtifactId {
            package: "not-in-inventory".into(),
            bin: "not-in-inventory".into(),
            triple: "x86_64-unknown-linux-musl".into(),
        },
        PathBuf::from("/nope"),
    );
    let extra = select::refuse_extra(&inventory, "linux-x86_64", &extra_artifacts)
        .unwrap_err()
        .to_string();
    assert!(extra.contains("admitted forbidden:"));
}

#[cfg(test)]
#[test]
fn helper_runpath_points_at_bundled_library() {
    let gnu = elf::fixture_gnu_dynamic(
        elf::machine_x86_64(),
        "/lib64/ld-linux-x86-64.so.2",
        &[elf::HELPER_SONAME],
        Some(elf::HELPER_RUNPATH),
        elf::GLIBC_CEILING,
    );
    let info = elf::parse_elf(&gnu).unwrap();
    let stage = PathBuf::from("/var/tmp/solstone-distribution-runpath-stage");
    let _ = fs::remove_dir_all(&stage);
    let dest = format!("lib/solstone-core-speakers-analyze/{}", elf::HELPER_SONAME);
    stage::write_staged_file_mode(&stage, &dest, b"lib", 0o755).unwrap();
    let resolved = PathBuf::from("bin")
        .join("..")
        .join("lib")
        .join("solstone-core-speakers-analyze")
        .join(elf::HELPER_SONAME);
    assert!(info.runpath.unwrap().contains("$ORIGIN"));
    assert!(stage.join(&dest).is_file());
    let _ = resolved;
    let _ = fs::remove_dir_all(&stage);
}
