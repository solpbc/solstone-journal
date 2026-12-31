// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Cohere Transcribe 2 Nano on Core ML: the pinned model set and the bundled
//! `cohere-coreml-helper` it runs in, reached through
//! [`solstone_core_speech_wire::CoreMlWorkerSession`].
//!
//! Staged: no route selects this backend and no asset catalog installs the
//! model yet. It compiles on Linux too, so its checks run in the routine gate.

use std::path::{Path, PathBuf};
use std::time::Duration;

use solstone_core_speech_wire::{
    COREML_MAX_WINDOW_SAMPLES, CoreMlAdapter, CoreMlDecoderVariant, CoreMlMember,
    CoreMlOpenRequest, CoreMlWorkerSession, PROTOCOL_VERSION, SAMPLE_RATE, SpeechWorkerError,
    SpeechWorkerLimits,
};

/// Upstream repository the model files come from.
pub const MODEL_REPOSITORY: &str = "FluidInference/cohere-transcribe-2.0-nano-coreml";
/// Pinned revision of [`MODEL_REPOSITORY`]; files are its `q8/` folder.
pub const MODEL_REVISION: &str = "e7abe35295a4d6e7cea3d8c81655f7223f10b31f";
/// Profile the helper is opened under.
pub const PROFILE_ID: &str = "cohere-nano-coreml";
/// Environment override for the helper path (development and tests).
pub const HELPER_ENV_KEY: &str = "SOLSTONE_COHERE_COREML_HELPER";
const HELPER_NAME: &str = "cohere-coreml-helper";
const HELPER_RELATIVE: &str = "cohere-coreml-helper";

/// The `v5int8` set with word timestamps: `(relative path, bytes, sha256)`.
pub const MODEL_FILES: [(&str, u64, &str); 22] = [
    (
        "alignment_tokenizer.json",
        1_639_617,
        "f8cc0473d6eddf38289a2084c3a12bbf211911ff95819fe5f3ee43c113bb1587",
    ),
    (
        "cohere_alignment_head.mlmodelc/analytics/coremldata.bin",
        243,
        "80194757ad5bf93ade57a102ee9c1dd9af4537eb0d7090d47fcd88b0c2100f4f",
    ),
    (
        "cohere_alignment_head.mlmodelc/coremldata.bin",
        738,
        "3477c0b78200a83872070a506e9dd0ab75118866750d23a3dccd5e35e4960abe",
    ),
    (
        "cohere_alignment_head.mlmodelc/metadata.json",
        3_485,
        "55194e468d8359eb432a81b07a4cabe459aeaac8b75d777457e10eb862c206b3",
    ),
    (
        "cohere_alignment_head.mlmodelc/model.mil",
        55_308,
        "7574ddbac4741b9bcd635998a5f2f1111e0d191db3e5e971de5c6fc900e54561",
    ),
    (
        "cohere_alignment_head.mlmodelc/weights/weight.bin",
        53_796_416,
        "f7d7d7f7b0554a406c1955d85b8a018df8e9460b08c18aae1d60f19a93540f2e",
    ),
    (
        "cohere_cross_kv.mlmodelc/analytics/coremldata.bin",
        243,
        "d0a57fa09e967b8dc6cf4c7eee3f18573851e5fad59f88ec8d9342c87e544393",
    ),
    (
        "cohere_cross_kv.mlmodelc/coremldata.bin",
        708,
        "31d91870cebca71a254aaac74d610a9bfb5255a69e35314b0c4acaf1979fdf56",
    ),
    (
        "cohere_cross_kv.mlmodelc/metadata.json",
        4_245,
        "1a6b24a3e0a9061e104950c7cb67f4aba648f8318973b8477b7ed9abc6392bff",
    ),
    (
        "cohere_cross_kv.mlmodelc/model.mil",
        22_127,
        "3da561cffc85ae35d080fd3183a937de2d68f98b15a1b5904d47cc5bb928ed9f",
    ),
    (
        "cohere_cross_kv.mlmodelc/weights/weight.bin",
        16_781_184,
        "9bb78b81803bcbf2e4d194dfebf2e84a96359fc56d94404bab3a80b661d328d7",
    ),
    (
        "cohere_decoder_cache_external_v5_int8.mlmodelc/analytics/coremldata.bin",
        243,
        "d2db31cba9f1bce69328b494634b0e600c0d3edd6839821d4a143357711fafd3",
    ),
    (
        "cohere_decoder_cache_external_v5_int8.mlmodelc/coremldata.bin",
        1_351,
        "a9135d4ea66cc3b0458b91426fd82e574e973ce25ffeb974c14db90043fe8725",
    ),
    (
        "cohere_decoder_cache_external_v5_int8.mlmodelc/metadata.json",
        11_006,
        "2b476dae224f26b5ce2b997e81d6426283435165667e347132ac453c19870395",
    ),
    (
        "cohere_decoder_cache_external_v5_int8.mlmodelc/model.mil",
        186_523,
        "96d840cbd1117078d602cf2b6015b641f9369322c4acd78f0f2d3f693aed0f86",
    ),
    (
        "cohere_decoder_cache_external_v5_int8.mlmodelc/weights/weight.bin",
        75_859_328,
        "1151b9245a6a68e1fd2479805e6032943ba20e9903d53ec54442602010cf728b",
    ),
    (
        "cohere_encoder_v3.mlmodelc/analytics/coremldata.bin",
        243,
        "c467108ec9242bedfdc18019cd433fd7af1aeaeee579b1ca7282f7cb78cc0287",
    ),
    (
        "cohere_encoder_v3.mlmodelc/coremldata.bin",
        758,
        "a8a91233101c67e7cf5b20651960075b78cb84ddfefe5ddcbf2ff364c1505192",
    ),
    (
        "cohere_encoder_v3.mlmodelc/metadata.json",
        3_600,
        "35483b73da322692e7900ed793e8aa8430a89da6bc436f021fee4d32a2e4a5ab",
    ),
    (
        "cohere_encoder_v3.mlmodelc/model.mil",
        1_276_775,
        "f3e39a468d1056b3aaab655dc1d4a56fc51052c50f5ca75c647e4e72e7b1461a",
    ),
    (
        "cohere_encoder_v3.mlmodelc/weights/weight.bin",
        359_977_728,
        "6c7432dab450c7ada136c3b7efaceaac68cbddfba32c0cf664b07e79c8229475",
    ),
    (
        "vocab.json",
        322_131,
        "43439bf10b6818ed8df748a119abd0c8bd8d4d783baf5fa470d3a16903311076",
    ),
];

/// The pinned files as open-request members.
#[must_use]
pub fn model_members() -> Vec<CoreMlMember> {
    MODEL_FILES
        .iter()
        .map(|&(path, size_bytes, sha256)| CoreMlMember {
            path: path.to_owned(),
            size_bytes,
            sha256: sha256.to_owned(),
        })
        .collect()
}

/// Session limits: a first-ever open compiles the Neural Engine plan (33 to 37 s on
/// an 8 GB M1), and a window's worst case is 14 model calls when every retry
/// stays capped.
#[must_use]
pub const fn session_limits() -> SpeechWorkerLimits {
    SpeechWorkerLimits {
        startup_timeout: Duration::from_secs(180),
        decode_timeout: Duration::from_secs(60),
        shutdown_timeout: Duration::from_secs(5),
        max_output_bytes: solstone_core_speech_wire::DEFAULT_MAX_OUTPUT_BYTES,
        max_stderr_bytes: 64 * 1024,
    }
}

/// The open request for the pinned model in `model_dir`, spoken in `language_tag`.
pub fn open_request(
    model_dir: &Path,
    language_tag: &str,
) -> Result<CoreMlOpenRequest, SpeechWorkerError> {
    let model_dir = model_dir
        .to_str()
        .filter(|path| model_dir.is_absolute() && !path.is_empty())
        .ok_or(SpeechWorkerError::InvalidPath("model_dir"))?;
    Ok(CoreMlOpenRequest {
        protocol_version: PROTOCOL_VERSION,
        adapter: CoreMlAdapter::FluidaudioCohereV1,
        profile_id: PROFILE_ID.to_owned(),
        model_dir: model_dir.to_owned(),
        model_revision: MODEL_REVISION.to_owned(),
        decoder_variant: CoreMlDecoderVariant::V5int8,
        members: model_members(),
        sample_rate: SAMPLE_RATE,
        max_window_samples: COREML_MAX_WINDOW_SAMPLES,
        language_tag: language_tag.to_owned(),
    })
}

/// Whether every pinned file is present in `model_dir` with its pinned size.
/// A cheap pre-spawn check; the helper verifies every digest before loading.
#[must_use]
pub fn model_dir_ready(model_dir: &Path) -> bool {
    MODEL_FILES.iter().all(|&(path, size, _)| {
        std::fs::symlink_metadata(model_dir.join(path))
            .is_ok_and(|meta| meta.file_type().is_file() && meta.len() == size)
    })
}

/// Open the helper on the pinned model. The helper verifies every file and
/// loads the model before it answers.
pub fn open_session(
    helper: &Path,
    model_dir: &Path,
    language_tag: &str,
    should_cancel: &dyn Fn() -> bool,
) -> Result<CoreMlWorkerSession<()>, SpeechWorkerError> {
    if !model_dir_ready(model_dir) {
        return Err(SpeechWorkerError::VerificationFailed("model_files"));
    }
    let request = open_request(model_dir, language_tag)?;
    CoreMlWorkerSession::open(helper, request, (), session_limits(), should_cancel)
}

/// Find the helper: the override, then beside the running executable
/// (`bin/` in an installed runtime), then a source build in debug builds.
#[must_use]
pub fn resolve_helper_path() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok();
    #[cfg(any(debug_assertions, test))]
    let manifest_directory = Some(Path::new(env!("CARGO_MANIFEST_DIR")));
    #[cfg(not(any(debug_assertions, test)))]
    let manifest_directory: Option<&Path> = None;
    resolve_helper_path_from(
        std::env::var_os(HELPER_ENV_KEY),
        executable.as_deref(),
        manifest_directory,
    )
}

fn resolve_helper_path_from(
    override_value: Option<std::ffi::OsString>,
    executable: Option<&Path>,
    manifest_directory: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(value) = override_value {
        let path = PathBuf::from(value);
        return path.is_absolute().then_some(path);
    }
    if let Some(parent) = executable.and_then(Path::parent) {
        let candidates = [
            parent.join(HELPER_NAME),
            parent.join("bin").join(HELPER_NAME),
            parent
                .parent()
                .map(|root| root.join("bin").join(HELPER_NAME))
                .unwrap_or_default(),
        ];
        if let Some(found) = candidates.into_iter().find(|path| path.is_file()) {
            return Some(found);
        }
    }
    manifest_directory.and_then(|directory| {
        directory
            .ancestors()
            .map(|ancestor| {
                ancestor
                    .join(HELPER_RELATIVE)
                    .join(".build")
                    .join("release")
                    .join(HELPER_NAME)
            })
            .find(|path| path.is_file())
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use solstone_core_speech_wire::validate_coreml_open_request;

    use super::*;

    #[test]
    fn the_pinned_set_is_a_valid_open_request_in_every_language() {
        for tag in solstone_core_speech_wire::COHERE_LANGUAGE_TAGS {
            let request = open_request(Path::new("/models/cohere"), tag).unwrap();
            assert_eq!(validate_coreml_open_request(&request), Ok(()), "{tag}");
        }
        let paths: BTreeSet<_> = MODEL_FILES.iter().map(|(path, _, _)| *path).collect();
        assert_eq!(paths.len(), MODEL_FILES.len());
    }

    /// The open request the Swift helper's tests decode: the Rust side must
    /// keep producing exactly this.
    const OPEN_FIXTURE: &str =
        include_str!("../../cohere-coreml-helper/Tests/Fixtures/open-request.json");

    #[test]
    fn open_request_matches_the_helper_contract_fixture() {
        let produced = serde_json::to_value(
            open_request(Path::new("/models/cohere-nano-coreml"), "en").unwrap(),
        )
        .unwrap();
        let fixture: serde_json::Value = serde_json::from_str(OPEN_FIXTURE).unwrap();
        assert_eq!(produced, fixture);
    }

    /// A `Ready` and two payloads the client decoded from the real helper in a
    /// live run on Apple silicon (English and Japanese text-to-speech audio of
    /// 133,012 and 180,102 samples), kept so the host-side checks stay in step
    /// with what the helper actually sends.
    const READY_FIXTURE: &str =
        include_str!("../../cohere-coreml-helper/Tests/Fixtures/ready-response.json");
    const PAYLOAD_FIXTURES: [(&str, u32); 2] = [
        (
            include_str!("../../cohere-coreml-helper/Tests/Fixtures/decode-payload-en.json"),
            133_012,
        ),
        (
            include_str!("../../cohere-coreml-helper/Tests/Fixtures/decode-payload-ja.json"),
            180_102,
        ),
    ];

    #[test]
    fn helper_ready_and_payload_fixtures_pass_the_host_checks() {
        let request = open_request(Path::new("/models/cohere-nano-coreml"), "en").unwrap();
        let ready: solstone_core_speech_wire::CoreMlReadyResponse =
            serde_json::from_str(READY_FIXTURE).unwrap();
        assert_eq!(
            solstone_core_speech_wire::validate_coreml_ready_response_with_cap(
                &request,
                &ready,
                solstone_core_speech_wire::DEFAULT_MAX_OUTPUT_BYTES
            ),
            Ok(())
        );
        for (fixture, samples_len) in PAYLOAD_FIXTURES {
            let payload: solstone_core_speech_wire::DecodePayload =
                serde_json::from_str(fixture).unwrap();
            assert_eq!(
                solstone_core_speech_wire::validate_decode_payload(&payload, samples_len),
                Ok(())
            );
            assert!(payload.fragments.iter().all(|fragment| {
                fragment.start_sample % 160 == 0 && fragment.end_sample % 160 == 0
            }));
        }
    }

    #[test]
    fn open_request_refuses_relative_dirs_and_other_languages() {
        assert!(open_request(Path::new("models"), "en").is_err());
        let request = open_request(Path::new("/models"), "xx").unwrap();
        assert!(validate_coreml_open_request(&request).is_err());
    }

    #[test]
    fn model_dir_ready_needs_every_file_at_its_size() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!model_dir_ready(dir.path()));
        for &(path, size, _) in &MODEL_FILES[..2] {
            let file = dir.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, vec![0u8; usize::try_from(size).unwrap()]).unwrap();
        }
        assert!(!model_dir_ready(dir.path()));
    }

    #[test]
    fn helper_resolution_prefers_override_then_installed_then_source() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("runtime").join("bin").join("solstone");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        assert_eq!(
            resolve_helper_path_from(Some("/opt/helper".into()), Some(&exe), None),
            Some(PathBuf::from("/opt/helper"))
        );
        assert_eq!(
            resolve_helper_path_from(Some("relative".into()), Some(&exe), None),
            None
        );
        assert_eq!(resolve_helper_path_from(None, Some(&exe), None), None);

        let source = dir.path().join("crate");
        let built = source
            .join(HELPER_RELATIVE)
            .join(".build/release")
            .join(HELPER_NAME);
        std::fs::create_dir_all(built.parent().unwrap()).unwrap();
        std::fs::write(&built, b"").unwrap();
        assert_eq!(
            resolve_helper_path_from(None, Some(&exe), Some(&source)),
            Some(built)
        );

        let installed = exe.parent().unwrap().join(HELPER_NAME);
        std::fs::write(&installed, b"").unwrap();
        assert_eq!(
            resolve_helper_path_from(None, Some(&exe), Some(&source)),
            Some(installed)
        );
    }
}
