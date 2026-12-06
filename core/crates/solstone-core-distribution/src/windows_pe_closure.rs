// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Static dependency closure of the producer's declared PE bytes.
//!
//! This remains a static closure, not a loaded-module census. CED, ONNX
//! Runtime, the Vulkan loader, and PDFium are DllLoadDir images. Do not claim
//! loaded-module precedence. Directory resolution follows the existing
//! win-dll-load policies, never an ambient PATH or an arbitrary matching
//! package basename.
//! https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order

use solstone_core_installed_payload::WindowsArchitecture;
use std::collections::{BTreeMap, BTreeSet};

use crate::inventory::is_allowed_msvc_repetition;
use crate::pe_dependencies::{PeDependencies, inspect_dependencies};
use crate::windows_payload::{
    WINDOWS_CED_LIBRARY, WINDOWS_ONNXRUNTIME_LIBRARY, WINDOWS_PARAKEET_LIBRARY,
    WINDOWS_PDFIUM_LIBRARY, WINDOWS_VULKAN_LOADER,
};

// Explicit Win10/11 system contracts observed in the admitted native inputs.
// An API-set prefix is not admission. New names require an observed import and
// platform qualification; CRT/OpenMP/vendor DLLs remain package dependencies.
const SYSTEM_DLLS: &[&str] = &[
    "advapi32.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    // Configuration Manager device-node APIs imported by the source-built
    // Vulkan loader. Part of supported Windows; never supplied by the payload.
    // https://learn.microsoft.com/en-us/windows/win32/api/cfgmgr32/
    "cfgmgr32.dll",
    "cldapi.dll",
    "combase.dll",
    // Common controls, imported by the journal app's window and its folder
    // picker through the shell and the WebView2 loader. Part of every
    // supported Windows; never supplied by the payload.
    "comctl32.dll",
    // Crypto API, imported by nvattest.exe. Part of every supported Windows;
    // never supplied by the payload.
    "crypt32.dll",
    "dbghelp.dll",
    // DWM, for the journal app's native caption appearance. Present on both
    // supported Windows versions; newer caption attributes remain optional.
    // https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmsetwindowattribute
    "dwmapi.dll",
    "dxgi.dll",
    "gdi32.dll",
    // IP Helper. The journal's pair-link discovery calls
    // `GetAdaptersAddresses` here, the way the Unix build calls `getifaddrs`;
    // it is a system DLL on every supported Windows, alongside ws2_32 below.
    "iphlpapi.dll",
    "kernel32.dll",
    // CNG key storage, imported by the sign-in store's TPM platform key
    // (Microsoft Platform Crypto Provider) on both architectures. A system DLL
    // on every supported Windows; never supplied by the payload.
    // https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/
    "ncrypt.dll",
    "ntdll.dll",
    // COM, for the journal app's folder picker, Start-menu shortcut and
    // WebView2 window. A system DLL on every supported Windows.
    "ole32.dll",
    "oleaut32.dll",
    "secur32.dll",
    "setupapi.dll",
    "shell32.dll",
    // Shell light-weight utilities: the in-memory stream the journal app
    // serves its own pages from. A system DLL on every supported Windows.
    "shlwapi.dll",
    "user32.dll",
    "userenv.dll",
    "ws2_32.dll",
    "api-ms-win-core-path-l1-1-0.dll",
    "api-ms-win-core-synch-l1-2-0.dll",
    "api-ms-win-core-winrt-l1-1-0.dll",
    "api-ms-win-crt-convert-l1-1-0.dll",
    "api-ms-win-crt-environment-l1-1-0.dll",
    "api-ms-win-crt-filesystem-l1-1-0.dll",
    "api-ms-win-crt-heap-l1-1-0.dll",
    "api-ms-win-crt-locale-l1-1-0.dll",
    "api-ms-win-crt-math-l1-1-0.dll",
    "api-ms-win-crt-process-l1-1-0.dll",
    "api-ms-win-crt-runtime-l1-1-0.dll",
    "api-ms-win-crt-stdio-l1-1-0.dll",
    "api-ms-win-crt-string-l1-1-0.dll",
    "api-ms-win-crt-time-l1-1-0.dll",
    "api-ms-win-crt-utility-l1-1-0.dll",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeEdge {
    pub importer: String,
    pub kind: &'static str,
    pub library: String,
    /// None denotes an explicit OS contract, not an inferred system path.
    pub member: Option<String>,
}

/// Preserve the existing x64 operator-helper API. New target-aware builders
/// must supply the trusted architecture to [`inspect_runtime_closure_for_arch`].
pub fn inspect_runtime_closure<'a>(
    members: impl IntoIterator<Item = (&'a str, &'a [u8])>,
) -> Result<Vec<RuntimeEdge>, String> {
    inspect_runtime_closure_for_arch(members, WindowsArchitecture::X86_64)
}

/// Inspect every declared PE, including DLLs that no other member imports.
/// The caller supplies the same retained bytes used to write the staging tree.
/// Inventory membership, source admission, and non-PE files remain its concern.
pub fn inspect_runtime_closure_for_arch<'a>(
    members: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    expected: WindowsArchitecture,
) -> Result<Vec<RuntimeEdge>, String> {
    let mut images = BTreeMap::new();
    let mut basenames: BTreeMap<String, Vec<(&str, &[u8])>> = BTreeMap::new();
    for (path, bytes) in members {
        if !path.is_ascii()
            || path.contains('\\')
            || path.split('/').any(|p| {
                p.is_empty()
                    || matches!(p, "." | "..")
                    || p.ends_with([' ', '.'])
                    || p.contains(':')
            })
        {
            return Err(format!("invalid declared PE path: {path:?}"));
        }
        let lower = path.to_ascii_lowercase();
        let (_, basename) = lower
            .rsplit_once('/')
            .ok_or_else(|| format!("PE must have a declared directory: {path}"))?;
        if is_system_dll(basename, expected) {
            return Err(format!("package PE shadows a system contract: {path}"));
        }
        let seen = basenames.entry(basename.to_owned()).or_default();
        seen.push((path, bytes));
        match seen.len() {
            1 => {}
            2 => {
                let (prior_path, prior_bytes) = seen[0];
                if is_allowed_msvc_repetition(basename, prior_path, path) {
                    if prior_bytes != bytes {
                        return Err(format!(
                            "repeated private CRT bytes differ: {prior_path}, {path}"
                        ));
                    }
                } else {
                    return Err(format!("case-colliding PE basenames: {prior_path}, {path}"));
                }
            }
            _ => {
                let (prior_path, _) = seen[0];
                return Err(format!("case-colliding PE basenames: {prior_path}, {path}"));
            }
        }
        let info = inspect_dependencies(bytes, expected).map_err(|e| format!("{path}: {e}"))?;
        if (basename.ends_with(".dll") && !info.is_dll)
            || (basename.ends_with(".exe") && info.is_dll)
            || !(basename.ends_with(".dll") || basename.ends_with(".exe"))
        {
            return Err(format!("PE kind does not match declared extension: {path}"));
        }
        images.insert(lower, info);
    }
    inspect_edges_for_arch(&images, expected)
}

fn search_directory(path: &str, is_dll: bool) -> Result<&str, String> {
    let (parent, _) = path.rsplit_once('/').ok_or("PE has no package directory")?;
    if parent == "bin" {
        return Ok("bin");
    }
    let pdf_dir = WINDOWS_PDFIUM_LIBRARY.rsplit_once('/').unwrap().0;
    if is_dll && parent == pdf_dir {
        return Ok(parent);
    }
    if parent.starts_with("lib/solstone-") && !parent["lib/solstone-".len()..].contains('/') {
        return Ok(parent);
    }
    Err(format!(
        "no existing loader policy admits PE placement: {path}"
    ))
}

fn is_system_dll(name: &str, expected: WindowsArchitecture) -> bool {
    SYSTEM_DLLS.contains(&name) || (expected == WindowsArchitecture::Aarch64 && name == "psapi.dll")
}

#[cfg(test)]
fn inspect_edges(images: &BTreeMap<String, PeDependencies>) -> Result<Vec<RuntimeEdge>, String> {
    inspect_edges_for_arch(images, WindowsArchitecture::X86_64)
}

fn inspect_edges_for_arch(
    images: &BTreeMap<String, PeDependencies>,
    expected: WindowsArchitecture,
) -> Result<Vec<RuntimeEdge>, String> {
    if images.is_empty() {
        return Err("Windows payload has no declared PE images".into());
    }
    // DllLoadDir covers ordinary imports during the initial load only. A DLL
    // reached that way retains the hosted context for later loads, even when
    // a private executable also imports it. Merely sharing a directory does
    // not establish that context or mean a separate root is already loaded.
    let mut hosted = BTreeSet::new();
    let mut pending: Vec<String> = [
        WINDOWS_CED_LIBRARY,
        WINDOWS_ONNXRUNTIME_LIBRARY,
        WINDOWS_PARAKEET_LIBRARY,
        WINDOWS_VULKAN_LOADER,
        WINDOWS_PDFIUM_LIBRARY,
    ]
    .into_iter()
    .filter(|path| images.get(*path).is_some_and(|image| image.is_dll))
    .map(str::to_owned)
    .collect();
    while let Some(path) = pending.pop() {
        if !hosted.insert(path.clone()) {
            continue;
        }
        let info = &images[&path];
        let directory = search_directory(&path, info.is_dll)?;
        for name in &info.imports {
            let library = crate::pe_dependencies::dll_name(name)?;
            if !is_system_dll(&library, expected) {
                let member = format!("{directory}/{library}");
                if images.get(&member).is_some_and(|image| image.is_dll) {
                    pending.push(member);
                }
            }
        }
    }

    let mut edges = Vec::new();
    for (path, info) in images {
        let directory = search_directory(path, info.is_dll)?;
        for (kind, names) in [
            ("import", &info.imports),
            ("delay-import", &info.delay_imports),
            ("forwarder", &info.forwarders),
        ] {
            for name in names {
                let library = crate::pe_dependencies::dll_name(name)?;
                if hosted.contains(path)
                    && (kind == "delay-import" || kind == "forwarder")
                    && !is_system_dll(&library, expected)
                {
                    return Err(format!(
                        "{path}: unsupported {kind} {library} under DllLoadDir"
                    ));
                }
                let member = if is_system_dll(&library, expected) {
                    None
                } else {
                    let member = format!("{directory}/{library}");
                    if !images.get(&member).is_some_and(|image| image.is_dll) {
                        return Err(format!(
                            "{path}: unresolved {kind} {library} in {directory}"
                        ));
                    }
                    Some(member)
                };
                edges.push(RuntimeEdge {
                    importer: path.clone(),
                    kind,
                    library,
                    member,
                });
            }
        }
    }
    Ok(edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pe_import(name: &str, delayed: bool) -> Vec<u8> {
        let mut bytes = crate::pe_dependencies::tests::with_import(delayed);
        assert!(name.len() < 0x40);
        bytes[0x280..0x2c0].fill(0);
        bytes[0x280..0x280 + name.len()].copy_from_slice(name.as_bytes());
        bytes
    }

    #[test]
    fn legacy_operator_api_preserves_the_x64_architecture_boundary() {
        let mut bytes = crate::pe_dependencies::tests::image();
        let legacy = inspect_runtime_closure([("bin/library.dll", bytes.as_slice())]).unwrap();
        assert_eq!(
            legacy,
            inspect_runtime_closure_for_arch(
                [("bin/library.dll", bytes.as_slice())],
                WindowsArchitecture::X86_64,
            )
            .unwrap()
        );
        bytes[0x84..0x86].copy_from_slice(&0xaa64u16.to_le_bytes());
        assert!(inspect_runtime_closure([("bin/library.dll", bytes.as_slice())]).is_err());
        assert!(
            inspect_runtime_closure_for_arch(
                [("bin/library.dll", bytes.as_slice())],
                WindowsArchitecture::Aarch64,
            )
            .is_ok()
        );
    }

    #[test]
    fn arm_openmp_psapi_contract_does_not_change_the_x64_boundary() {
        for delayed in [false, true] {
            let mut runtime = pe_import("PSAPI.dll", delayed);
            let path = "lib/solstone-native/libomp.dll";
            assert!(
                inspect_runtime_closure([(path, runtime.as_slice())])
                    .unwrap_err()
                    .contains("unresolved")
            );
            runtime[0x84..0x86].copy_from_slice(&0xaa64u16.to_le_bytes());
            let edges = inspect_runtime_closure_for_arch(
                [(path, runtime.as_slice())],
                WindowsArchitecture::Aarch64,
            )
            .unwrap();
            assert_eq!(edges.len(), 1);
            assert_eq!(edges[0].library, "psapi.dll");
            assert_eq!(edges[0].member, None);
            assert!(
                inspect_runtime_closure_for_arch(
                    [("lib/solstone-native/psapi.dll", runtime.as_slice())],
                    WindowsArchitecture::Aarch64,
                )
                .unwrap_err()
                .contains("shadows a system contract")
            );
        }
    }

    #[test]
    fn sign_in_store_ncrypt_is_a_system_contract_on_both_architectures() {
        for (expected, machine) in [
            (WindowsArchitecture::X86_64, 0x8664u16),
            (WindowsArchitecture::Aarch64, 0xaa64u16),
        ] {
            let mut runtime = pe_import("NCRYPT.dll", false);
            runtime[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
            let edges = inspect_runtime_closure_for_arch(
                [("bin/custody.dll", runtime.as_slice())],
                expected,
            )
            .unwrap();
            assert_eq!(edges.len(), 1);
            assert_eq!(edges[0].library, "ncrypt.dll");
            assert_eq!(edges[0].member, None);
            assert!(
                inspect_runtime_closure_for_arch(
                    [("bin/ncrypt.dll", runtime.as_slice())],
                    expected,
                )
                .unwrap_err()
                .contains("shadows a system contract")
            );
        }
    }

    #[test]
    fn native_closure_checks_unreferenced_members_for_both_architectures() {
        for (expected, machine, foreign) in [
            (WindowsArchitecture::X86_64, 0x8664u16, 0xaa64u16),
            (WindowsArchitecture::Aarch64, 0xaa64u16, 0x8664u16),
        ] {
            let mut root = pe_import("worker.dll", false);
            root[0x96..0x98].copy_from_slice(&0x22u16.to_le_bytes());
            let mut worker = crate::pe_dependencies::tests::image();
            let mut unused = worker.clone();
            for bytes in [&mut root, &mut worker, &mut unused] {
                bytes[0x84..0x86].copy_from_slice(&machine.to_le_bytes());
            }
            let edges = inspect_runtime_closure_for_arch(
                [
                    ("bin/app.exe", root.as_slice()),
                    ("bin/worker.dll", worker.as_slice()),
                    ("bin/unused.dll", unused.as_slice()),
                ],
                expected,
            )
            .unwrap();
            assert!(edges.iter().any(|edge| edge.importer == "bin/app.exe"
                && edge.member.as_deref() == Some("bin/worker.dll")));
            unused[0x84..0x86].copy_from_slice(&foreign.to_le_bytes());
            assert!(
                inspect_runtime_closure_for_arch(
                    [
                        ("bin/app.exe", root.as_slice()),
                        ("bin/worker.dll", worker.as_slice()),
                        ("bin/unused.dll", unused.as_slice())
                    ],
                    expected
                )
                .unwrap_err()
                .contains("bin/unused.dll")
            );
        }
    }

    #[test]
    fn hosted_dependency_cannot_delay_load_an_independently_declared_root() {
        let root = pe_import("bridge.dll", false);
        let bridge = pe_import("onnxruntime.dll", true);
        let target = crate::pe_dependencies::tests::image();
        let err = inspect_runtime_closure_for_arch(
            [
                (WINDOWS_CED_LIBRARY, root.as_slice()),
                ("lib/solstone-native/bridge.dll", bridge.as_slice()),
                (WINDOWS_ONNXRUNTIME_LIBRARY, target.as_slice()),
            ],
            WindowsArchitecture::X86_64,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "lib/solstone-native/bridge.dll: unsupported delay-import onnxruntime.dll under DllLoadDir"
        );
    }

    #[test]
    fn deep_hosted_cycles_refuse_delayed_and_forwarded_private_edges() {
        for root in [
            WINDOWS_CED_LIBRARY,
            WINDOWS_ONNXRUNTIME_LIBRARY,
            WINDOWS_VULKAN_LOADER,
            WINDOWS_PDFIUM_LIBRARY,
        ] {
            let directory = root.rsplit_once('/').unwrap().0;
            let leaf = format!("{directory}/aleaf.dll");
            let bridge = format!("{directory}/zbridge.dll");
            assert!(leaf.as_str() < root && leaf < bridge);
            for kind in ["delay-import", "forwarder"] {
                let entries = [
                    (root.into(), image(true, &["zbridge.dll"], &[], &[])),
                    (bridge.clone(), image(true, &["aleaf.dll"], &[], &[])),
                    (
                        leaf.clone(),
                        image(
                            true,
                            &["zbridge.dll"],
                            if kind == "delay-import" {
                                &["sibling.dll"]
                            } else {
                                &[]
                            },
                            if kind == "forwarder" {
                                &["sibling.dll"]
                            } else {
                                &[]
                            },
                        ),
                    ),
                    (
                        format!("{directory}/sibling.dll"),
                        image(true, &[], &[], &[]),
                    ),
                ];
                for reverse in [false, true] {
                    let mut ordered = entries.clone();
                    if reverse {
                        ordered.reverse();
                    }
                    let err = inspect_edges(&ordered.into_iter().collect()).unwrap_err();
                    assert_eq!(
                        err,
                        format!("{leaf}: unsupported {kind} sibling.dll under DllLoadDir")
                    );
                }
            }
        }
    }

    #[test]
    fn unrelated_hosted_root_does_not_classify_private_executable_dependencies() {
        let root = crate::pe_dependencies::tests::image();
        let mut executable = pe_import("bridge.dll", false);
        executable[0x80 + 22..0x80 + 24].copy_from_slice(&0x0022u16.to_le_bytes());
        let bridge = pe_import("sibling.dll", true);
        let sibling = crate::pe_dependencies::tests::image();
        let members = [
            (WINDOWS_CED_LIBRARY, root.as_slice()),
            ("lib/solstone-native/tool.exe", executable.as_slice()),
            ("lib/solstone-native/bridge.dll", bridge.as_slice()),
            ("lib/solstone-native/sibling.dll", sibling.as_slice()),
        ];
        let edges = inspect_runtime_closure_for_arch(members, WindowsArchitecture::X86_64).unwrap();
        assert!(
            edges
                .iter()
                .any(|edge| edge.importer.ends_with("/bridge.dll")
                    && edge.kind == "delay-import"
                    && edge.member.as_deref() == Some("lib/solstone-native/sibling.dll"))
        );

        // Only the hosted root's ordinary edge changes. The executable's
        // application-directory context cannot erase the shared DLL's host.
        let root = pe_import("bridge.dll", false);
        let mut shared = members;
        shared[0].1 = root.as_slice();
        assert!(
            inspect_runtime_closure_for_arch(shared, WindowsArchitecture::X86_64)
                .unwrap_err()
                .contains("unsupported delay-import")
        );
    }

    #[test]
    fn hosted_dependencies_keep_system_late_edges_and_missing_import_refusals() {
        for kind in ["delay-import", "forwarder"] {
            let mut images = BTreeMap::from([
                (
                    WINDOWS_CED_LIBRARY.into(),
                    image(true, &["bridge.dll"], &[], &[]),
                ),
                (
                    "lib/solstone-native/bridge.dll".into(),
                    image(
                        true,
                        &[],
                        if kind == "delay-import" {
                            &["kernel32.dll"]
                        } else {
                            &[]
                        },
                        if kind == "forwarder" {
                            &["kernel32.dll"]
                        } else {
                            &[]
                        },
                    ),
                ),
            ]);
            let edges = inspect_edges(&images).unwrap();
            assert!(
                edges
                    .iter()
                    .any(|edge| edge.kind == kind && edge.member.is_none())
            );
            images
                .get_mut("lib/solstone-native/bridge.dll")
                .unwrap()
                .imports
                .push("missing.dll".into());
            assert!(
                inspect_edges(&images)
                    .unwrap_err()
                    .contains("unresolved import missing.dll")
            );
            images.insert(
                "lib/solstone-other/missing.dll".into(),
                image(true, &[], &[], &[]),
            );
            assert!(
                inspect_edges(&images)
                    .unwrap_err()
                    .contains("unresolved import missing.dll")
            );
        }
    }

    fn image(
        is_dll: bool,
        ordinary: &[&str],
        delayed: &[&str],
        forwarded: &[&str],
    ) -> PeDependencies {
        PeDependencies {
            is_dll,
            imports: ordinary.iter().map(|s| (*s).into()).collect(),
            delay_imports: delayed.iter().map(|s| (*s).into()).collect(),
            forwarders: forwarded.iter().map(|s| (*s).into()).collect(),
        }
    }

    #[test]
    fn every_dependency_kind_requires_a_declared_dll() {
        for kind in 0..3 {
            let mut dependencies = [Vec::new(), Vec::new(), Vec::new()];
            dependencies[kind].push("engine.dll");
            let mut images = BTreeMap::from([(
                "bin/app.exe".into(),
                image(false, &dependencies[0], &dependencies[1], &dependencies[2]),
            )]);
            assert!(inspect_edges(&images).unwrap_err().contains("unresolved"));
            images.insert(
                "bin/engine.dll".into(),
                image(true, &["kernel32.dll"], &[], &[]),
            );
            let edges = inspect_edges(&images).unwrap();
            assert!(
                edges
                    .iter()
                    .any(|e| e.member.as_deref() == Some("bin/engine.dll"))
            );
            // An executable with the same key is not a DLL closure.
            images.get_mut("bin/engine.dll").unwrap().is_dll = false;
            assert!(inspect_edges(&images).is_err());
        }
    }

    #[test]
    fn transitive_and_unreferenced_dlls_are_checked_without_recursion() {
        let mut images = BTreeMap::from([
            ("bin/app.exe".into(), image(false, &["a.dll"], &[], &[])),
            ("bin/a.dll".into(), image(true, &["b.dll"], &[], &[])),
            ("bin/b.dll".into(), image(true, &["a.dll"], &[], &[])),
        ]);
        assert!(inspect_edges(&images).is_ok()); // A cycle is finite because each PE is inspected once.
        images.insert(
            "bin/unused.dll".into(),
            image(true, &["missing.dll"], &[], &[]),
        );
        assert!(inspect_edges(&images).unwrap_err().contains("unused.dll"));
    }

    #[test]
    fn private_library_policies_do_not_search_arbitrary_package_directories() {
        let mut images = BTreeMap::from([
            (
                WINDOWS_ONNXRUNTIME_LIBRARY.into(),
                image(true, &["vcruntime140.dll"], &[], &[]),
            ),
            (
                "lib/solstone-native/vcruntime140.dll".into(),
                image(true, &["kernel32.dll"], &[], &[]),
            ),
        ]);
        assert!(inspect_edges(&images).is_ok());
        images.insert(
            WINDOWS_PDFIUM_LIBRARY.into(),
            image(true, &["vcruntime140.dll"], &[], &[]),
        );
        assert!(
            inspect_edges(&images)
                .unwrap_err()
                .contains("lib/solstone-core-pdf")
        );
        images.remove("lib/solstone-native/vcruntime140.dll");
        images.insert(
            "lib/elsewhere/vcruntime140.dll".into(),
            image(true, &[], &[], &[]),
        );
        assert!(inspect_edges(&images).is_err());
    }

    #[test]
    fn vulkan_loader_is_app_local_while_configuration_manager_is_system() {
        let mut images = BTreeMap::from([
            (
                "lib/solstone-native/llama-server.exe".into(),
                image(false, &["vulkan-1.dll"], &[], &[]),
            ),
            (
                "lib/solstone-native/vulkan-1.dll".into(),
                image(true, &["cfgmgr32.dll", "vcruntime140.dll"], &[], &[]),
            ),
            (
                "lib/solstone-native/vcruntime140.dll".into(),
                image(true, &["kernel32.dll"], &[], &[]),
            ),
        ]);
        let edges = inspect_edges(&images).unwrap();
        assert!(
            edges
                .iter()
                .any(|e| e.member.as_deref() == Some("lib/solstone-native/vulkan-1.dll"))
        );
        assert!(
            edges
                .iter()
                .any(|e| e.library == "cfgmgr32.dll" && e.member.is_none())
        );
        images.remove("lib/solstone-native/vulkan-1.dll");
        assert!(inspect_edges(&images).is_err());
    }

    #[test]
    fn unknown_api_sets_and_vendor_runtime_names_are_never_system() {
        for name in [
            "api-ms-win-invented-l1-1-0.dll",
            "ext-ms-win-invented-l1-1-0.dll",
            "vcruntime140.dll",
            "vcomp140.dll",
            "opencl.dll",
            "vulkan-1.dll",
            "directml.dll",
        ] {
            let images = BTreeMap::from([("bin/app.exe".into(), image(false, &[name], &[], &[]))]);
            assert!(
                inspect_edges(&images).unwrap_err().contains("unresolved"),
                "{name}"
            );
        }
    }

    #[test]
    fn malformed_image_os_shadow_and_duplicate_basename_refuse() {
        assert!(
            inspect_runtime_closure_for_arch(
                [("bin/app.exe", b"MZ".as_slice())],
                WindowsArchitecture::X86_64
            )
            .is_err()
        );
        assert!(
            inspect_runtime_closure_for_arch(
                [("bin/kernel32.dll", b"MZ".as_slice())],
                WindowsArchitecture::X86_64
            )
            .unwrap_err()
            .contains("shadows")
        );
        let bytes = crate::pe_dependencies::tests::image();
        assert!(
            inspect_runtime_closure_for_arch(
                [
                    ("bin/worker.dll", bytes.as_slice()),
                    ("lib/elsewhere/WORKER.DLL", bytes.as_slice())
                ],
                WindowsArchitecture::X86_64
            )
            .unwrap_err()
            .contains("case-colliding")
        );
        assert!(
            inspect_runtime_closure_for_arch(
                [("bin/worker.dll", bytes.as_slice())],
                WindowsArchitecture::X86_64
            )
            .is_ok()
        );
        assert!(
            inspect_runtime_closure_for_arch(
                [("bin/worker.exe", bytes.as_slice())],
                WindowsArchitecture::X86_64
            )
            .unwrap_err()
            .contains("kind")
        );
    }

    #[test]
    fn component_directory_searches_itself() {
        let tool = "lib/solstone-x/tool.exe";
        let images = BTreeMap::from([(tool.into(), image(false, &["kernel32.dll"], &[], &[]))]);
        assert!(inspect_edges(&images).is_ok());

        let images_bad = BTreeMap::from([(tool.into(), image(false, &["custom.dll"], &[], &[]))]);
        assert!(inspect_edges(&images_bad).is_err());
    }

    #[test]
    fn identical_byte_crt_pair_and_edge_resolution() {
        let bytes = crate::pe_dependencies::tests::image();
        let closure = inspect_runtime_closure_for_arch(
            [
                ("lib/solstone-native/vcruntime140.dll", bytes.as_slice()),
                ("lib/solstone-nvattest/vcruntime140.dll", bytes.as_slice()),
            ],
            WindowsArchitecture::X86_64,
        )
        .unwrap();
        assert!(closure.is_empty());

        let images = BTreeMap::from([
            (
                "lib/solstone-native/llama-server.exe".into(),
                image(false, &["vcruntime140.dll"], &[], &[]),
            ),
            (
                "lib/solstone-native/vcruntime140.dll".into(),
                image(true, &["kernel32.dll"], &[], &[]),
            ),
            (
                "lib/solstone-nvattest/vcruntime140.dll".into(),
                image(true, &["kernel32.dll"], &[], &[]),
            ),
        ]);
        let edges = inspect_edges(&images).unwrap();
        assert!(edges.iter().any(|e| {
            e.importer == "lib/solstone-native/llama-server.exe"
                && e.member.as_deref() == Some("lib/solstone-native/vcruntime140.dll")
        }));
    }

    #[test]
    fn differing_crt_bytes_refuse() {
        let bytes = crate::pe_dependencies::tests::image();
        let mut diff_bytes = bytes.clone();
        diff_bytes.push(0);
        let err = inspect_runtime_closure_for_arch(
            [
                ("lib/solstone-native/vcruntime140.dll", bytes.as_slice()),
                (
                    "lib/solstone-nvattest/vcruntime140.dll",
                    diff_bytes.as_slice(),
                ),
            ],
            WindowsArchitecture::X86_64,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "repeated private CRT bytes differ: lib/solstone-native/vcruntime140.dll, lib/solstone-nvattest/vcruntime140.dll"
        );
    }

    #[test]
    fn duplicate_basename_in_other_private_directory_refuses() {
        let bytes = crate::pe_dependencies::tests::image();
        let err = inspect_runtime_closure_for_arch(
            [
                ("lib/solstone-native/vcruntime140.dll", bytes.as_slice()),
                ("lib/solstone-other/vcruntime140.dll", bytes.as_slice()),
            ],
            WindowsArchitecture::X86_64,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "case-colliding PE basenames: lib/solstone-native/vcruntime140.dll, lib/solstone-other/vcruntime140.dll"
        );
    }

    #[test]
    fn third_path_crt_collision_refuses() {
        let bytes = crate::pe_dependencies::tests::image();
        let err = inspect_runtime_closure_for_arch(
            [
                ("lib/solstone-native/vcruntime140.dll", bytes.as_slice()),
                ("lib/solstone-nvattest/vcruntime140.dll", bytes.as_slice()),
                ("lib/solstone-other/vcruntime140.dll", bytes.as_slice()),
            ],
            WindowsArchitecture::X86_64,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "case-colliding PE basenames: lib/solstone-native/vcruntime140.dll, lib/solstone-other/vcruntime140.dll"
        );
    }

    #[test]
    fn dllloaddir_refuses_non_system_delay_import_even_if_sibling_present() {
        let images = BTreeMap::from([
            (
                "lib/solstone-native/ced.dll".into(),
                image(true, &[], &["sibling.dll"], &[]),
            ),
            (
                "lib/solstone-native/sibling.dll".into(),
                image(true, &[], &[], &[]),
            ),
        ]);
        let err = inspect_edges(&images).unwrap_err();
        assert_eq!(
            err,
            "lib/solstone-native/ced.dll: unsupported delay-import sibling.dll under DllLoadDir"
        );
    }

    #[test]
    fn private_exe_resolves_sibling_delay_import() {
        let images = BTreeMap::from([
            (
                "lib/solstone-native/llama-server.exe".into(),
                image(false, &[], &["sibling.dll"], &[]),
            ),
            (
                "lib/solstone-native/sibling.dll".into(),
                image(true, &["kernel32.dll"], &[], &[]),
            ),
        ]);
        let edges = inspect_edges(&images).unwrap();
        assert!(edges.iter().any(|e| {
            e.importer == "lib/solstone-native/llama-server.exe"
                && e.kind == "delay-import"
                && e.member.as_deref() == Some("lib/solstone-native/sibling.dll")
        }));
    }

    #[test]
    fn dllloaddir_refuses_parakeet_non_system_delay_import_and_forwarder_on_both_arches() {
        for arch in [WindowsArchitecture::X86_64, WindowsArchitecture::Aarch64] {
            let delay_images = BTreeMap::from([
                (
                    WINDOWS_PARAKEET_LIBRARY.into(),
                    image(true, &[], &["sibling.dll"], &[]),
                ),
                (
                    "lib/solstone-native/sibling.dll".into(),
                    image(true, &[], &[], &[]),
                ),
            ]);
            let err = inspect_edges_for_arch(&delay_images, arch).unwrap_err();
            assert_eq!(
                err,
                "lib/solstone-native/parakeet.dll: unsupported delay-import sibling.dll under DllLoadDir",
                "{arch:?}"
            );

            let forwarder_images = BTreeMap::from([
                (
                    WINDOWS_PARAKEET_LIBRARY.into(),
                    image(true, &[], &[], &["sibling.dll"]),
                ),
                (
                    "lib/solstone-native/sibling.dll".into(),
                    image(true, &[], &[], &[]),
                ),
            ]);
            let err = inspect_edges_for_arch(&forwarder_images, arch).unwrap_err();
            assert_eq!(
                err,
                "lib/solstone-native/parakeet.dll: unsupported forwarder sibling.dll under DllLoadDir",
                "{arch:?}"
            );
        }
    }
}
