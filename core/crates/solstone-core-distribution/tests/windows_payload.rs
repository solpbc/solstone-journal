// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io::Cursor;

use minisign::KeyPair;
use solstone_core_distribution::controlled_build::{
    BuildConfiguration, BuilderIdentity, CONTROLLED_BUILD_RECEIPT_SCHEMA_V1,
    ControlledBuildReceipt, DependencySource, OutputIdentityEntry, SourceIdentity,
    ValidationReference,
};
use solstone_core_distribution::manifest_verify::install_test_fixture_pin;
use solstone_core_distribution::pe::PeInfo;
use solstone_core_distribution::windows_payload::{
    WINDOWS_CED_LIBRARY, WINDOWS_FIRERED_VAD_MODEL, WINDOWS_ONNXRUNTIME_LIBRARY,
    WINDOWS_PARAKEET_HELPER, WINDOWS_PARAKEET_LIBRARY, WINDOWS_PARAKEET_MODEL,
    WINDOWS_PAYLOAD_MANIFEST, WINDOWS_PAYLOAD_SIGNATURE, WINDOWS_PDFIUM_LIBRARY,
    WINDOWS_PDFIUM_WORKER, WINDOWS_PYANNOTE_MODEL, WINDOWS_RFDETR_WORKER,
    WINDOWS_SPEAKERS_ANALYZE_WORKER, WINDOWS_VAD_ANALYZE_WORKER, WINDOWS_WESPEAKER_MODEL,
    WindowsPayloadRefusal, render_windows_payload_manifest,
    render_windows_payload_manifest_for_architecture, verify_windows_payload,
    verify_windows_payload_for_architecture,
};
use solstone_core_installed_payload::{WindowsArchitecture, compiled_windows_architecture};

const COMMIT: &str = env!("SOLSTONE_DISTRIBUTION_SOURCE_COMMIT");
const LOCK: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary payload root");
    fs::create_dir_all(root.path().join("bin")).expect("bin");
    fs::create_dir_all(root.path().join("lib/solstone-core-pdf")).expect("lib");
    fs::create_dir_all(root.path().join("lib/solstone-native")).expect("native lib");
    fs::create_dir_all(root.path().join("lib/solstone-nvattest")).expect("nvattest lib");
    fs::create_dir_all(root.path().join("lib/solstone_journal_models/assets")).expect("model lib");
    fs::create_dir_all(
        root.path()
            .join("lib/solstone_journal_models/assets/parakeet"),
    )
    .expect("Parakeet model lib");
    fs::create_dir_all(
        root.path()
            .join("lib/solstone_journal_models/assets/rfdetr"),
    )
    .expect("rfdetr model lib");
    fs::write(root.path().join(WINDOWS_CED_LIBRARY), b"ced dll").expect("ced");
    fs::write(root.path().join(WINDOWS_RFDETR_WORKER), b"rfdetr cli").expect("rfdetr cli");
    fs::write(
        root.path()
            .join("lib/solstone_journal_models/assets/rfdetr/rfdetr-nano-f16.gguf"),
        b"rfdetr model",
    )
    .expect("rfdetr model");
    fs::write(root.path().join(WINDOWS_PDFIUM_WORKER), b"pdf worker").expect("pdf worker");
    fs::write(
        root.path().join("lib/solstone-core-pdf/pdfium.dll"),
        b"pdfium dll",
    )
    .expect("pdfium");
    fs::write(
        root.path().join(WINDOWS_SPEAKERS_ANALYZE_WORKER),
        b"speaker worker",
    )
    .expect("speaker worker");
    fs::write(root.path().join(WINDOWS_VAD_ANALYZE_WORKER), b"vad worker").expect("vad worker");
    fs::write(
        root.path().join(WINDOWS_ONNXRUNTIME_LIBRARY),
        b"onnx runtime",
    )
    .expect("onnx runtime");
    fs::write(
        root.path().join(WINDOWS_WESPEAKER_MODEL),
        b"wespeaker model",
    )
    .expect("wespeaker model");
    fs::write(root.path().join(WINDOWS_PYANNOTE_MODEL), b"pyannote model").expect("pyannote model");
    fs::write(
        root.path().join(WINDOWS_FIRERED_VAD_MODEL),
        b"firered model",
    )
    .expect("firered model");
    fs::write(
        root.path().join(WINDOWS_PARAKEET_HELPER),
        b"Parakeet helper",
    )
    .expect("Parakeet helper");
    fs::write(
        root.path().join(WINDOWS_PARAKEET_LIBRARY),
        b"Parakeet library",
    )
    .expect("Parakeet library");
    fs::write(root.path().join(WINDOWS_PARAKEET_MODEL), b"Parakeet model").expect("Parakeet model");
    sign_payload_manifest(root.path());
    root
}

fn keypair() -> &'static KeyPair {
    static KEYPAIR: std::sync::OnceLock<KeyPair> = std::sync::OnceLock::new();
    KEYPAIR.get_or_init(|| KeyPair::generate_unencrypted_keypair().expect("key pair"))
}

fn sign_payload_manifest(root: &std::path::Path) {
    sign_payload_manifest_for_architecture(root, compiled_windows_architecture());
}

fn sign_payload_manifest_for_architecture(
    root: &std::path::Path,
    architecture: WindowsArchitecture,
) {
    sign_payload_manifest_at_commit(root, architecture, COMMIT);
}

fn sign_payload_manifest_at_commit(
    root: &std::path::Path,
    architecture: WindowsArchitecture,
    commit: &str,
) {
    let manifest_path = root.join(WINDOWS_PAYLOAD_MANIFEST);
    let sig_path = root.join(WINDOWS_PAYLOAD_SIGNATURE);
    let _ = fs::remove_file(&manifest_path);
    let _ = fs::remove_file(&sig_path);

    let manifest =
        render_windows_payload_manifest_for_architecture(root, commit, LOCK, architecture)
            .expect("manifest");
    if architecture == compiled_windows_architecture() {
        assert_eq!(
            manifest,
            render_windows_payload_manifest(root, commit, LOCK).expect("native manifest"),
            "the existing API retains the native manifest bytes"
        );
    }
    let kp = keypair();
    let pin = root.join("payload.pub");
    fs::write(&pin, kp.pk.to_box().expect("public box").to_bytes()).expect("pin");
    install_test_fixture_pin(&pin).expect("fixture pin");
    fs::remove_file(&pin).expect("remove fixture pin from payload");
    let signature = minisign::sign(
        Some(&kp.pk),
        &kp.sk,
        Cursor::new(manifest.as_slice()),
        None,
        Some("fixture payload manifest"),
    )
    .expect("signature");
    fs::create_dir_all(manifest_path.parent().expect("manifest parent")).expect("provenance");
    fs::write(&manifest_path, manifest).expect("write manifest");
    fs::write(sig_path, signature.into_string()).expect("write signature");
}

#[test]
fn signed_foreign_architecture_cannot_select_its_own_expected_target() {
    for architecture in WindowsArchitecture::ALL {
        let root = fixture();
        sign_payload_manifest_for_architecture(root.path(), architecture);
        let foreign = if architecture == WindowsArchitecture::X86_64 {
            WindowsArchitecture::Aarch64
        } else {
            WindowsArchitecture::X86_64
        };
        let admitted = verify_windows_payload_for_architecture(root.path(), architecture)
            .expect("explicit expected architecture");
        assert_eq!(admitted.manifest().target, architecture.target_id());
        let refused = verify_windows_payload_for_architecture(root.path(), foreign)
            .expect_err("a valid signature cannot authorize a foreign target");
        assert_eq!(refused.kind, WindowsPayloadRefusal::Target);
        if architecture == compiled_windows_architecture() {
            verify_windows_payload(root.path()).expect("the compiled architecture admits its tree");
        } else {
            assert_eq!(
                verify_windows_payload(root.path()).unwrap_err().kind,
                WindowsPayloadRefusal::Target
            );
        }
    }
}

#[test]
fn signed_windows_payload_is_complete_and_refuses_mutation() {
    let root = fixture();
    let verified = verify_windows_payload(root.path()).expect("valid payload");
    assert_eq!(verified.manifest().source_commit, COMMIT);
    #[cfg(windows)]
    {
        let verbatim_root = root.path().canonicalize().expect("canonical root");
        let ordinary_root = std::path::Path::new(
            verbatim_root
                .to_str()
                .unwrap()
                .strip_prefix(r"\\?\")
                .unwrap(),
        );
        assert_ne!(ordinary_root.as_os_str(), verbatim_root.as_os_str());
        let ordinary = verify_windows_payload(ordinary_root).expect("ordinary payload");
        let verbatim = verify_windows_payload(&verbatim_root).expect("verbatim payload");
        for member in [
            WINDOWS_SPEAKERS_ANALYZE_WORKER,
            WINDOWS_ONNXRUNTIME_LIBRARY,
            WINDOWS_WESPEAKER_MODEL,
        ] {
            let ordinary_path = ordinary.declared_path(member).unwrap();
            let verbatim_path = verbatim.declared_path(member).unwrap();
            assert_ne!(ordinary_path.as_os_str(), verbatim_path.as_os_str());
            assert!(ordinary_path.is_file(), "ordinary inventory join {member}");
            assert!(verbatim_path.is_file(), "verbatim inventory join {member}");
            assert_eq!(
                ordinary_path.canonicalize().unwrap(),
                verbatim_path.canonicalize().unwrap()
            );
        }
    }

    assert_eq!(
        verified
            .declared_path(WINDOWS_CED_LIBRARY)
            .expect("declared CED path"),
        root.path().join(WINDOWS_CED_LIBRARY)
    );
    assert_eq!(
        verified
            .declared_path(WINDOWS_RFDETR_WORKER)
            .expect("declared RF-DETR worker"),
        root.path().join(WINDOWS_RFDETR_WORKER)
    );
    assert_eq!(
        verified
            .declared_path("lib/solstone_journal_models/assets/rfdetr/rfdetr-nano-f16.gguf")
            .expect("declared RF-DETR model"),
        root.path()
            .join("lib/solstone_journal_models/assets/rfdetr/rfdetr-nano-f16.gguf")
    );
    assert_eq!(
        verified.ced_library_path().expect("declared CED engine"),
        root.path().join(WINDOWS_CED_LIBRARY)
    );
    assert_eq!(
        verified
            .pdfium_library_path()
            .expect("declared PDFium engine"),
        root.path().join(WINDOWS_PDFIUM_LIBRARY)
    );
    assert_eq!(
        verified
            .pdfium_worker_path()
            .expect("declared PDFium worker"),
        root.path().join(WINDOWS_PDFIUM_WORKER)
    );
    assert_eq!(
        verified
            .speakers_analyze_worker_path()
            .expect("declared speaker worker"),
        root.path().join(WINDOWS_SPEAKERS_ANALYZE_WORKER)
    );
    assert_eq!(
        verified
            .vad_analyze_worker_path()
            .expect("declared VAD worker"),
        root.path().join(WINDOWS_VAD_ANALYZE_WORKER)
    );
    assert_eq!(
        verified
            .onnxruntime_library_path()
            .expect("declared ONNX Runtime"),
        root.path().join(WINDOWS_ONNXRUNTIME_LIBRARY)
    );
    assert_eq!(
        verified
            .wespeaker_model_path()
            .expect("declared wespeaker model"),
        root.path().join(WINDOWS_WESPEAKER_MODEL)
    );
    assert_eq!(
        verified
            .pyannote_model_path()
            .expect("declared pyannote model"),
        root.path().join(WINDOWS_PYANNOTE_MODEL)
    );
    assert_eq!(
        verified
            .firered_vad_model_path()
            .expect("declared VAD model"),
        root.path().join(WINDOWS_FIRERED_VAD_MODEL)
    );
    assert_eq!(
        verified
            .parakeet_helper_path()
            .expect("declared Parakeet helper"),
        root.path().join(WINDOWS_PARAKEET_HELPER)
    );
    assert_eq!(
        verified
            .parakeet_library_path()
            .expect("declared Parakeet library"),
        root.path().join(WINDOWS_PARAKEET_LIBRARY)
    );
    assert_eq!(
        verified
            .parakeet_model_path()
            .expect("declared Parakeet model"),
        root.path().join(WINDOWS_PARAKEET_MODEL)
    );
    assert!(verified.declared_path("bin/not-admitted.dll").is_err());

    // Decoy check on the verified instance before any mutation:
    fs::write(root.path().join("bin/ced.dll"), b"decoy ced").expect("write decoy CED");
    assert_eq!(
        verified.ced_library_path().expect("declared CED engine"),
        root.path().join(WINDOWS_CED_LIBRARY)
    );
    let missing_decoy = verified
        .declared_path("bin/ced.dll")
        .expect_err("decoy path must be MissingMember");
    assert_eq!(missing_decoy.kind, WindowsPayloadRefusal::MissingMember);
    fs::remove_file(root.path().join("bin/ced.dll")).expect("remove decoy CED");

    fs::write(root.path().join(WINDOWS_CED_LIBRARY), b"changed").expect("change CED");
    assert!(
        verify_windows_payload(root.path())
            .expect_err("changed payload")
            .to_string()
            .contains("digest")
    );
    fs::write(root.path().join(WINDOWS_CED_LIBRARY), b"ced dll").expect("restore CED");

    // Admission hashes every DLL; any other member is hashed when asked for.
    fs::write(root.path().join(WINDOWS_PARAKEET_MODEL), b"Parakeet mode!").expect("change model");
    let admitted = verify_windows_payload(root.path()).expect("same-size model change admitted");
    assert!(
        admitted
            .parakeet_model_path()
            .expect_err("changed model")
            .to_string()
            .contains("digest")
    );
    admitted
        .firered_vad_model_path()
        .expect("an unchanged member is still served");
    fs::write(root.path().join(WINDOWS_PARAKEET_MODEL), b"Parakeet model!").expect("resize");
    assert!(
        verify_windows_payload(root.path())
            .expect_err("resized model")
            .to_string()
            .contains("bytes")
    );
    fs::write(root.path().join(WINDOWS_PARAKEET_MODEL), b"Parakeet model").expect("restore model");

    fs::write(root.path().join("unexpected.dll"), b"unexpected").expect("extra");
    assert!(
        verify_windows_payload(root.path())
            .expect_err("extra payload")
            .to_string()
            .contains("unexpected-member")
    );
    fs::remove_file(root.path().join("unexpected.dll")).expect("remove extra");

    fs::remove_file(root.path().join("lib/solstone-core-pdf/pdfium.dll")).expect("remove PDFium");
    assert!(
        verify_windows_payload(root.path())
            .expect_err("missing payload")
            .to_string()
            .contains("missing-member")
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let source = root.path().join(WINDOWS_CED_LIBRARY);
        let replacement = root.path().join("ced.dll.replacement");
        fs::rename(&source, &replacement).expect("move CED");
        symlink(&replacement, &source).expect("symlink CED");
        assert!(
            verify_windows_payload(root.path())
                .expect_err("symlinked payload")
                .to_string()
                .contains("reparse-or-symlink")
        );
    }
}

#[test]
fn windows_component_evidence_refuses_a_stale_binary_despite_matching_checkout() {
    let root = fixture();
    let out = tempfile::tempdir().unwrap();
    let other_commit = if COMMIT == "0".repeat(40) {
        "1".repeat(40)
    } else {
        "0".repeat(40)
    };
    sign_payload_manifest_at_commit(root.path(), WindowsArchitecture::X86_64, &other_commit);
    let err = solstone_core_distribution::component_evidence::render_windows_component_evidence(
        root.path(),
        &other_commit,
        false,
        None,
        out.path(),
    )
    .unwrap_err();
    assert!(
        err.message.starts_with("producer-commit-mismatch:"),
        "{err}"
    );
    assert_eq!(fs::read_dir(out.path()).unwrap().count(), 0);
}

#[test]
fn windows_component_evidence_error_conditions() {
    let root = fixture();
    let out = tempfile::tempdir().unwrap();

    // dirty true: error is windows-evidence-dirty-tree
    let err = solstone_core_distribution::component_evidence::render_windows_component_evidence(
        root.path(),
        COMMIT,
        true,
        None,
        out.path(),
    )
    .unwrap_err();
    assert_eq!(err.message, "windows-evidence-dirty-tree");

    // valid fixture, observed head "0".repeat(40): error starts with windows-evidence-commit-mismatch:
    let err = solstone_core_distribution::component_evidence::render_windows_component_evidence(
        root.path(),
        &"0".repeat(40),
        false,
        None,
        out.path(),
    )
    .unwrap_err();
    assert!(err.message.starts_with("windows-evidence-commit-mismatch:"));

    // valid fixture, observed head equal to COMMIT, requested_version: Some("0.0.0-not-the-workspace"): error starts with windows-evidence-version-mismatch:
    let err = solstone_core_distribution::component_evidence::render_windows_component_evidence(
        root.path(),
        COMMIT,
        false,
        Some("0.0.0-not-the-workspace"),
        out.path(),
    )
    .unwrap_err();
    assert!(
        err.message
            .starts_with("windows-evidence-version-mismatch:")
    );

    // An Intel payload never renders as ARM: the caller's architecture, not the
    // manifest, selects the verifier.
    let err =
        solstone_core_distribution::component_evidence::render_windows_component_evidence_for_target(
            root.path(),
            COMMIT,
            false,
            None,
            out.path(),
            solstone_core_installed_payload::WindowsArchitecture::Aarch64,
        )
        .unwrap_err();
    assert!(
        err.message.starts_with("verification-failed: target\n"),
        "{}",
        err.message
    );
}

fn sample_controlled_receipt(outputs: &[(&str, &str)]) -> ControlledBuildReceipt {
    ControlledBuildReceipt {
        schema: CONTROLLED_BUILD_RECEIPT_SCHEMA_V1.to_string(),
        source: SourceIdentity {
            product: solstone_core_distribution::provenance::Provenance {
                commit: COMMIT.to_string(),
                lock_sha256: LOCK.to_string(),
            },
            windows_dependency: DependencySource {
                repository: "dep-repo".to_string(),
                revision: "dep-rev".to_string(),
                content_sha256: "0".repeat(64),
            },
        },
        inputs: vec![],
        builder: BuilderIdentity {
            host: "builder-host".to_string(),
            toolchain: "clang-cl".to_string(),
        },
        configuration: BuildConfiguration {
            target_triple: "windows-x86_64".to_string(),
            profile: "release".to_string(),
            flags: vec![],
            network_access_denied: true,
        },
        outputs: outputs
            .iter()
            .map(|(label, pre_sign)| OutputIdentityEntry {
                pre_signing_sha256: (*pre_sign).to_string(),
                label: (*label).to_string(),
                size: 100,
                census: PeInfo {
                    machine: 0x8664,
                    imports: vec![],
                    exports: vec![],
                    debug: None,
                },
            })
            .collect(),
        supporting: vec![],
        validation: ValidationReference {
            description: "val".to_string(),
            sha256: "0".repeat(64),
        },
    }
}

fn setup_evidence_tree(root: &std::path::Path) {
    fs::write(root.join("bin/solstone-core.exe"), b"MZ fixture-id").unwrap();
    fs::create_dir_all(root.join("share/provenance")).unwrap();
    fs::write(
        root.join("share/provenance/cargo-evidence.json"),
        serde_json::json!({
            "target": compiled_windows_architecture().rust_triple(),
            "source":{"commit":COMMIT,"lock_sha256":LOCK},
            "build_inputs":[{"name":"SOLSTONE_MICROSOFT_CLIENT_ID","value":"fixture-id"}]
        })
        .to_string(),
    )
    .unwrap();
    for (comp, outputs) in [
        (
            "ced",
            vec![(
                "bin/ced.dll",
                "1111111111111111111111111111111111111111111111111111111111111111",
            )],
        ),
        (
            "onnx",
            vec![(
                "bin/onnxruntime.dll",
                "2222222222222222222222222222222222222222222222222222222222222222",
            )],
        ),
        (
            "parakeet",
            vec![(
                "bin/parakeet.dll",
                "3333333333333333333333333333333333333333333333333333333333333333",
            )],
        ),
        (
            "rfdetr",
            vec![(
                "bin/rfdetr-cli.exe",
                "4444444444444444444444444444444444444444444444444444444444444444",
            )],
        ),
        (
            "llama",
            vec![
                (
                    "bin/llama-server.exe",
                    "5555555555555555555555555555555555555555555555555555555555555555",
                ),
                (
                    "bin/vulkan-1.dll",
                    "6666666666666666666666666666666666666666666666666666666666666666",
                ),
            ],
        ),
        (
            "nvattest",
            vec![(
                "bin/nvattest.exe",
                "7777777777777777777777777777777777777777777777777777777777777777",
            )],
        ),
    ] {
        let dir = root.join(format!("share/provenance/{comp}"));
        fs::create_dir_all(&dir).unwrap();
        let receipt = sample_controlled_receipt(&outputs);
        fs::write(
            dir.join("receipt.json"),
            serde_json::to_vec(&receipt).unwrap(),
        )
        .unwrap();
    }
    fs::write(
        root.join("lib/solstone-native/llama-server.exe"),
        b"llama server",
    )
    .unwrap();
    fs::write(
        root.join("lib/solstone-native/vulkan-1.dll"),
        b"vulkan loader",
    )
    .unwrap();
    let ced_model_dir = root.join("lib/solstone_journal_models/assets/ced");
    fs::create_dir_all(&ced_model_dir).unwrap();
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    fs::copy(
        repo.join("core/models/assets/ced/ced-tiny-q8_0.gguf"),
        ced_model_dir.join("ced-tiny-q8_0.gguf"),
    )
    .unwrap();
    fs::write(
        root.join("lib/solstone-nvattest/nvattest.exe"),
        b"nvattest verifier",
    )
    .unwrap();
    fs::create_dir_all(root.join("share/ca")).unwrap();
    fs::write(root.join("share/ca/ca-bundle.pem"), b"ca bundle").unwrap();

    // The eight MSVC destinations: 5 under lib/solstone-native/, 3 under lib/solstone-nvattest/
    fs::write(root.join("lib/solstone-native/msvcp140.dll"), b"msvcp140").unwrap();
    fs::write(
        root.join("lib/solstone-native/msvcp140_1.dll"),
        b"msvcp140_1",
    )
    .unwrap();
    fs::write(
        root.join("lib/solstone-native/vcruntime140.dll"),
        b"vcruntime140",
    )
    .unwrap();
    fs::write(
        root.join("lib/solstone-native/vcruntime140_1.dll"),
        b"vcruntime140_1",
    )
    .unwrap();
    fs::write(root.join("lib/solstone-native/vcomp140.dll"), b"vcomp140").unwrap();
    fs::write(root.join("lib/solstone-nvattest/msvcp140.dll"), b"msvcp140").unwrap();
    fs::write(
        root.join("lib/solstone-nvattest/vcruntime140.dll"),
        b"vcruntime140",
    )
    .unwrap();
    fs::write(
        root.join("lib/solstone-nvattest/vcruntime140_1.dll"),
        b"vcruntime140_1",
    )
    .unwrap();
}

#[test]
fn receipt_alone_cannot_declare_build_inputs() {
    let root = fixture();
    setup_evidence_tree(root.path());
    let exe = root.path().join("bin/solstone-core.exe");
    let receipt = root.path().join("share/provenance/cargo-evidence.json");
    let refuse = || {
        sign_payload_manifest(root.path());
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("evidence");
        let result =
            solstone_core_distribution::component_evidence::render_windows_component_evidence(
                root.path(),
                COMMIT,
                false,
                None,
                &dest,
            );
        assert!(result.is_err());
        assert!(!dest.exists());
    };
    fs::remove_file(&exe).unwrap();
    refuse();
    fs::write(&exe, b"MZ other-id").unwrap();
    refuse();
    fs::write(&exe, b"MZ fixture-id").unwrap();
    let mut body: serde_json::Value = serde_json::from_slice(&fs::read(&receipt).unwrap()).unwrap();
    let source = body["source"].take();
    body["source"] = serde_json::json!([COMMIT, LOCK]);
    fs::write(&receipt, body.to_string()).unwrap();
    refuse();
    body["source"] = source;
    body["build_inputs"][0]["name"] = serde_json::json!({"SOLSTONE_MICROSOFT_CLIENT_ID":null});
    fs::write(&receipt, body.to_string()).unwrap();
    refuse();
    body["build_inputs"] = serde_json::json!([["SOLSTONE_MICROSOFT_CLIENT_ID", "fixture-id"]]);
    fs::write(&receipt, body.to_string()).unwrap();
    refuse();
    // Google client IDs and offer switches are refused in Windows Cargo evidence.
    body["build_inputs"] =
        serde_json::json!([{"name": "SOLSTONE_GMAIL_CLIENT_ID", "value": "fixture-id"}]);
    fs::write(&receipt, body.to_string()).unwrap();
    refuse();
    body["build_inputs"] =
        serde_json::json!([{"name": "SOLSTONE_MICROSOFT_SIGN_IN_OFFERED", "value": "1"}]);
    fs::write(receipt, body.to_string()).unwrap();
    refuse();
}

#[test]
fn windows_component_evidence_happy_path() {
    let root = fixture();
    setup_evidence_tree(root.path());

    sign_payload_manifest(root.path());

    let out_dir = tempfile::tempdir().unwrap();
    solstone_core_distribution::component_evidence::render_windows_component_evidence(
        root.path(),
        COMMIT,
        false,
        None,
        out_dir.path(),
    )
    .expect("render_windows_component_evidence succeeds");

    let manifest_path = root.path().join(WINDOWS_PAYLOAD_MANIFEST);
    let manifest_bytes = fs::read(&manifest_path).unwrap();
    let expected_manifest_sha = solstone_core_distribution::digest::sha256_hex(&manifest_bytes);
    let manifest: solstone_core_installed_payload::windows_payload::WindowsPayloadManifest =
        serde_json::from_slice(&manifest_bytes).unwrap();

    let workspace_ver = env!("CARGO_PKG_VERSION");
    let sidecar: serde_json::Value = serde_json::from_slice(
        &fs::read(out_dir.path().join(format!(
            "solstone-journal-{workspace_ver}-windows-x86_64.build-inputs.json"
        )))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        sidecar,
        serde_json::json!({"product":"solstone-journal","version":workspace_ver,"target":"windows-x86_64","build_inputs":[{"name":"SOLSTONE_MICROSOFT_CLIENT_ID","value":"fixture-id"}]})
    );

    let prov_path = out_dir.path().join(
        solstone_core_distribution::component_evidence::provenance_file_name(
            workspace_ver,
            "windows-x86_64",
        ),
    );
    let prov_text = fs::read_to_string(&prov_path).unwrap();
    let prov_file: solstone_core_distribution::component_evidence::ProvenanceFile =
        serde_json::from_str(&prov_text).unwrap();

    assert_eq!(prov_file.basis, "producer-attested");
    assert_eq!(
        prov_file.manifests.payload_manifest_sha256,
        Some(expected_manifest_sha)
    );

    for record in &prov_file.records {
        let manifest_file = manifest
            .files
            .iter()
            .find(|f| f.path == record.path)
            .unwrap_or_else(|| panic!("record path {} not found in manifest", record.path));
        assert_eq!(record.final_sha256, manifest_file.sha256);
    }

    // Parakeet pre-signing sha256 assertion
    let parakeet_rec = prov_file
        .records
        .iter()
        .find(|r| r.id == "parakeet-server" && r.path == "lib/solstone-native/parakeet.dll")
        .expect("parakeet provenance record");
    assert_eq!(
        parakeet_rec.pre_signing_sha256.as_deref(),
        Some("3333333333333333333333333333333333333333333333333333333333333333")
    );
    assert_ne!(
        parakeet_rec.pre_signing_sha256.as_deref(),
        Some(parakeet_rec.final_sha256.as_str())
    );

    // 8 MSVC provenance records assertion
    for (dest, label) in [
        ("lib/solstone-native/msvcp140.dll", "msvcp140.dll"),
        ("lib/solstone-native/msvcp140_1.dll", "msvcp140_1.dll"),
        ("lib/solstone-native/vcruntime140.dll", "vcruntime140.dll"),
        (
            "lib/solstone-native/vcruntime140_1.dll",
            "vcruntime140_1.dll",
        ),
        ("lib/solstone-native/vcomp140.dll", "vcomp140.dll"),
        ("lib/solstone-nvattest/msvcp140.dll", "msvcp140.dll"),
        ("lib/solstone-nvattest/vcruntime140.dll", "vcruntime140.dll"),
        (
            "lib/solstone-nvattest/vcruntime140_1.dll",
            "vcruntime140_1.dll",
        ),
    ] {
        let pin = solstone_core_distribution::produce::windows_archives::MSVC
            .members
            .iter()
            .find(|m| m.label == label)
            .unwrap();
        let msvc_rec = prov_file
            .records
            .iter()
            .find(|r| r.id == "msvc-runtime" && r.path == dest)
            .unwrap_or_else(|| panic!("missing msvc record for {dest}"));
        assert_eq!(msvc_rec.inner_path.as_deref(), Some(pin.path));
        assert_eq!(msvc_rec.extracted_sha256.as_deref(), Some(pin.sha256));
    }

    let comp_path = out_dir.path().join(
        solstone_core_distribution::component_evidence::components_file_name(
            workspace_ver,
            "windows-x86_64",
        ),
    );
    let comp_text = fs::read_to_string(&comp_path).unwrap();
    let comp_file: solstone_core_distribution::component_evidence::ComponentFile =
        serde_json::from_str(&comp_text).unwrap();

    assert!(!comp_file.components.iter().any(|c| c.id == "ffmpeg"));

    // The pinned CED model is named from its catalog row, not a Windows table.
    let ced_row = solstone_core_assets::catalog()
        .iter()
        .find(|a| a.unit == "ced-model" && a.filename == "ced-tiny-q8_0.gguf")
        .expect("ced-model catalog row");
    let ced_model = comp_file
        .components
        .iter()
        .find(|c| c.id == "ced-model")
        .expect("ced-model present");
    assert_eq!(ced_model.version, ced_row.version);
    assert!(
        prov_file
            .records
            .iter()
            .any(|r| r.id == "ced-model" && r.input.sha256 == ced_row.sha256)
    );

    // The CA bundle has no receipt; it is named from the verifier's
    // production pin (`nvattest_windows::production_pins().ca_bundle`).
    const CA_BUNDLE_PIN: &str = "3ff344e30b9b1ed2971044eabb438a08f2e2245ddb5f8ab1a3ad8b63ab4eaf91";
    let ca_record = prov_file
        .records
        .iter()
        .find(|r| r.id == "nvattest" && r.path == "share/ca/ca-bundle.pem")
        .expect("CA bundle provenance record");
    assert_eq!(ca_record.input.name, "ca-bundle.pem");
    assert_eq!(ca_record.input.sha256, CA_BUNDLE_PIN);
    let nvattest = comp_file
        .components
        .iter()
        .find(|c| c.id == "nvattest")
        .expect("nvattest present");
    assert!(
        nvattest
            .members
            .iter()
            .any(|m| m.path == "share/ca/ca-bundle.pem")
    );

    let llama = comp_file
        .components
        .iter()
        .find(|c| c.id == "llama-server")
        .expect("llama-server present");
    let vulkan = comp_file
        .components
        .iter()
        .find(|c| c.id == "vulkan-loader")
        .expect("vulkan-loader present");
    assert_ne!(llama.id, vulkan.id);

    let parakeet_server = comp_file
        .components
        .iter()
        .find(|c| c.id == "parakeet-server")
        .expect("parakeet-server present");
    let parakeet_model = comp_file
        .components
        .iter()
        .find(|c| c.id == "parakeet-model")
        .expect("parakeet-model present");
    assert_ne!(parakeet_server.id, parakeet_model.id);
}

#[test]
fn windows_component_evidence_refusals() {
    // 1. ced receipt absent: unjoined-controlled-output: ced-engine lib/solstone-native/ced.dll
    {
        let root = fixture();
        setup_evidence_tree(root.path());
        fs::remove_file(root.path().join("share/provenance/ced/receipt.json")).unwrap();
        sign_payload_manifest(root.path());
        let out = tempfile::tempdir().unwrap();
        let err =
            solstone_core_distribution::component_evidence::render_windows_component_evidence(
                root.path(),
                COMMIT,
                false,
                None,
                out.path(),
            )
            .unwrap_err();
        assert_eq!(
            err.message,
            "unjoined-controlled-output: ced-engine lib/solstone-native/ced.dll"
        );
    }

    // 2. two outputs labeled bin/ced.dll: ambiguous-controlled-output: ced-engine lib/solstone-native/ced.dll
    {
        let root = fixture();
        setup_evidence_tree(root.path());
        let dir = root.path().join("share/provenance/ced");
        let receipt = sample_controlled_receipt(&[
            (
                "bin/ced.dll",
                "1111111111111111111111111111111111111111111111111111111111111111",
            ),
            (
                "bin/ced.dll",
                "1111111111111111111111111111111111111111111111111111111111111111",
            ),
        ]);
        fs::write(
            dir.join("receipt.json"),
            serde_json::to_vec(&receipt).unwrap(),
        )
        .unwrap();
        sign_payload_manifest(root.path());
        let out = tempfile::tempdir().unwrap();
        let err =
            solstone_core_distribution::component_evidence::render_windows_component_evidence(
                root.path(),
                COMMIT,
                false,
                None,
                out.path(),
            )
            .unwrap_err();
        assert_eq!(
            err.message,
            "ambiguous-controlled-output: ced-engine lib/solstone-native/ced.dll"
        );
    }

    // 3. empty pre_signing_sha256: absent-pre-sign: ced-engine lib/solstone-native/ced.dll
    {
        let root = fixture();
        setup_evidence_tree(root.path());
        let dir = root.path().join("share/provenance/ced");
        let receipt = sample_controlled_receipt(&[("bin/ced.dll", "")]);
        fs::write(
            dir.join("receipt.json"),
            serde_json::to_vec(&receipt).unwrap(),
        )
        .unwrap();
        sign_payload_manifest(root.path());
        let out = tempfile::tempdir().unwrap();
        let err =
            solstone_core_distribution::component_evidence::render_windows_component_evidence(
                root.path(),
                COMMIT,
                false,
                None,
                out.path(),
            )
            .unwrap_err();
        assert_eq!(
            err.message,
            "absent-pre-sign: ced-engine lib/solstone-native/ced.dll"
        );
    }
}

#[test]
#[ignore = "source-origin marker for the native Windows gate"]
fn journal_win_ci_windows_payload_marker() {
    println!("JOURNAL_WIN_CI_TARGET_WINDOWS_PAYLOAD=executed/pass");
}
