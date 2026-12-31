// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Declarative inventory of journal-downloadable artifacts.

use std::fmt;
use std::sync::LazyLock;

use serde::Serialize;

pub mod fetch_mint;
pub mod fetch_set;
pub mod windows_predecessor;
pub use fetch_mint::{FetchMintError, RuntimeFetchHandle, RuntimeFetchQuery, mint_runtime_fetch};
#[cfg(feature = "runtime-fetch-test")]
pub use fetch_mint::{
    mint_runtime_fetch_for_target, runtime_fetch_handle_fixture, with_runtime_fetch_target,
    without_runtime_fetch_unit,
};
#[cfg(test)]
pub use fetch_set::with_bundled_ids_override;
pub use fetch_set::{
    FetchSetError, RuntimeFetch, bundled_ids, cmp_utf16_code_units, is_ocr_pack_unit,
    is_speech_pack_unit, runtime_fetch_set, unit_id,
};
pub use windows_predecessor::{
    PredecessorAsset, PredecessorGroup, PredecessorRelease, WindowsPredecessor, windows_predecessor,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Platform {
    MacosArm64,
    LinuxX64,
    LinuxArm64,
}

impl Platform {
    pub fn canonical_os(self) -> &'static str {
        match self {
            Self::MacosArm64 => "darwin",
            Self::LinuxX64 | Self::LinuxArm64 => "linux",
        }
    }

    pub fn canonical_arch(self) -> &'static str {
        match self {
            Self::MacosArm64 | Self::LinuxArm64 => "arm64",
            Self::LinuxX64 => "x86_64",
        }
    }
}

/// Resolve a raw `(os, arch)` pair to a shipped [`Platform`].
///
/// Rust spells Apple Silicon `aarch64`; every platform string installers
/// compare against, and the one `install-models` resolves its variant from,
/// spells it `arm64`. Normalizing only the OS and not the arch is why a real
/// Apple Silicon host refused its own supported platform.
///
/// A test that composes the normalizers itself proves they are correct and
/// says nothing about whether the caller uses them -- which is precisely how
/// the arch half stayed unnormalized. Callers must feed this function (or
/// [`canonical_host_pair`]) rather than mapping the two halves independently.
pub fn resolve_host_platform(os: &str, arch: &str) -> Result<Platform, UnsupportedHost> {
    match (os, arch.to_ascii_lowercase().as_str()) {
        ("macos" | "darwin", "aarch64" | "arm64") => Ok(Platform::MacosArm64),
        ("linux", "x86_64" | "amd64" | "x64") => Ok(Platform::LinuxX64),
        ("linux", "aarch64" | "arm64") => Ok(Platform::LinuxArm64),
        _ => Err(UnsupportedHost {
            os: os.to_owned(),
            arch: arch.to_owned(),
        }),
    }
}

/// Identity fall-through for callers that historically forwarded unrecognized
/// `(os, arch)` unchanged. Prefer [`resolve_host_platform`] when the caller
/// should fail closed.
pub fn canonical_host_pair<'a>(os: &'a str, arch: &'a str) -> (&'a str, &'a str) {
    match resolve_host_platform(os, arch) {
        Ok(platform) => (platform.canonical_os(), platform.canonical_arch()),
        Err(_) => (os, arch),
    }
}

/// An `(os, arch)` pair that does not resolve to a shipped [`Platform`].
///
/// Stores the strings as received (arch is not lowercased here) so Display
/// can interpolate them verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedHost {
    pub os: String,
    pub arch: String,
}

impl fmt::Display for UnsupportedHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unsupported host platform: {}/{}", self.os, self.arch)
    }
}

impl std::error::Error for UnsupportedHost {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
// A backend is present only when it discriminates artifacts within a unit.
pub enum Backend {
    Cpu,
    Vulkan,
    Metal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Artifact {
    pub unit: &'static str,
    pub version: &'static str,
    pub filename: &'static str,
    pub sha256: &'static str,
    pub size_bytes: u64,
    /// The URL a future fetch path resolves; this wave resolves upstream.
    pub upstream_url: &'static str,
    pub origin_key: &'static str,
    pub artifact_key: Option<&'static str>,
    pub platform: Option<Platform>,
    pub backend: Option<Backend>,
    pub extracted_binary_sha256: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionError {
    EmptyOrWhitespace,
    MutableRef(String),
}

impl fmt::Display for VersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyOrWhitespace => {
                formatter.write_str("version is empty or contains outer whitespace")
            }
            Self::MutableRef(value) => write!(formatter, "version rejects mutable ref `{value}`"),
        }
    }
}

impl std::error::Error for VersionError {}

/// Reject known mutable refs. This denylist is not a proof that every other
/// version string is immutable.
pub fn check_version(version: &str) -> Result<(), VersionError> {
    if version.trim().is_empty() || version.trim() != version {
        return Err(VersionError::EmptyOrWhitespace);
    }
    match version.to_ascii_lowercase().as_str() {
        "main" | "latest" | "head" | "master" | "develop" | "development" | "trunk" | "default"
        | "stable" | "edge" | "nightly" | "canary" => {
            Err(VersionError::MutableRef(version.to_owned()))
        }
        _ => Ok(()),
    }
}

pub const MLX_QWEN_MODEL_ID: &str = "mlx-community/Qwen3.5-4B-MLX-4bit";
pub const MLX_QWEN_REVISION: &str = "32f3e8ecf65426fc3306969496342d504bfa13f3";

/// `origin_key` convention: downloadable artifacts ordinarily declare
/// `assets/{unit}/{version}/{filename}`. CUDA is intentionally exceptional:
/// its released objects are served under `runtimes/llama-cuda13/<release>/{filename}`.
/// These are declarations only; this crate performs no fetches.
///
/// MLX snapshot rows are retained in the inventory as historical pin
/// references while old journal data remains readable. [`catalog`] includes
/// every inventory row whose unit is not `mlx-snapshot` and includes no
/// `mlx-snapshot` row. Those rows cannot be resolved or advertised by a
/// shipped command.
/// nvattest is excluded because its three archive plus companion-manifest pairs
/// are governed by `nvattest_authority_v1.json` and its own `url_prefix`
/// contract; duplicating them here would be unbound truth.
static ARTIFACTS: &[Artifact] = &[
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: ".gitattributes",
        sha256: "34448b82c17d60fec9b65b1f093c115ddbaadc04beb1b0140b6bfed2e012a930",
        size_bytes: 1570,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/.gitattributes",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/.gitattributes",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "README.md",
        sha256: "49c0a725bdd22705d2d34b93cfe20463b673e3339ce4de8b81a340c05cfef5bc",
        size_bytes: 2273,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/README.md",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/README.md",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "chat_template.jinja",
        sha256: "a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715",
        size_bytes: 7756,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/chat_template.jinja",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/chat_template.jinja",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "config.json",
        sha256: "f3efc81b2ea8d96a45301037d3ccccbcccdef44a961845c87f286aaddbc6eaaa",
        size_bytes: 3366,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/config.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/config.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "model.safetensors",
        sha256: "5fb9acd0246866381cf8c5c354c6db1019f6498eec4ccb4f5edcc71ffeacb2db",
        size_bytes: 3034300695,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/model.safetensors",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/model.safetensors",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "model.safetensors.index.json",
        sha256: "52e534c41f7b97708329c85f762e5882bf48bd5955a422c6ae74eba321e6048a",
        size_bytes: 101944,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/model.safetensors.index.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/model.safetensors.index.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "preprocessor_config.json",
        sha256: "27225450ac9c6529872ee1924fcb0962ff5634834f817040f444118116f4e516",
        size_bytes: 390,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/preprocessor_config.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/preprocessor_config.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "processor_config.json",
        sha256: "14932921ca485d458a04dafd8069fbb0a4505622a48208d19ed247115801385b",
        size_bytes: 1300,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/processor_config.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/processor_config.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "tokenizer.json",
        sha256: "87a7830d63fcf43bf241c3c5242e96e62dd3fdc29224ca26fed8ea333db72de4",
        size_bytes: 19989343,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/tokenizer.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/tokenizer.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "tokenizer_config.json",
        sha256: "e98f1901ac6f0adff67b1d540bfa0c36ac1a0cf59eb72ed78146ef89aafa1182",
        size_bytes: 1139,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/tokenizer_config.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/tokenizer_config.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "video_preprocessor_config.json",
        sha256: "7768af27c1fafa9cc9011c1dc20067e03f8915e03b63504550e11d5066986d13",
        size_bytes: 385,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/video_preprocessor_config.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/video_preprocessor_config.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "vocab.json",
        sha256: "ce99b4cb2983d118806ce0a8b777a35b093e2000a503ebde25853284c9dfa003",
        size_bytes: 6722759,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-4B-MLX-4bit/resolve/32f3e8ecf65426fc3306969496342d504bfa13f3/vocab.json",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/vocab.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model-mlx",
        version: MLX_QWEN_REVISION,
        filename: "LICENSE",
        sha256: "bbedc3fda3305820b977265f01b8619d87570a6739de3a5582c3464840f1e57a",
        size_bytes: 11544,
        upstream_url: "https://huggingface.co/Qwen/Qwen3.5-4B/resolve/851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a/LICENSE",
        origin_key: "assets/local-model-mlx/32f3e8ecf65426fc3306969496342d504bfa13f3/LICENSE",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ced-engine",
        version: "v0.1.0",
        filename: "ced-v0.1.0-lib-linux-cpu-arm64.tar.gz",
        sha256: "a87de0a8b086429aa5d6544a6f881a70e62726d07901734640ac85dbf146181e",
        size_bytes: 720034,
        upstream_url: "https://github.com/localai-org/ced.cpp/releases/download/v0.1.0/ced-v0.1.0-lib-linux-cpu-arm64.tar.gz",
        origin_key: "assets/ced-engine/v0.1.0/ced-v0.1.0-lib-linux-cpu-arm64.tar.gz",
        artifact_key: Some("linux-cpu-arm64"),
        platform: Some(Platform::LinuxArm64),
        backend: Some(Backend::Cpu),
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ced-engine",
        version: "v0.1.0",
        filename: "ced-v0.1.0-lib-linux-cpu-x64.tar.gz",
        sha256: "915e0573bc4e17197a7a893d0eb98e1a851abb64451b2e1a8ad51f5f99040360",
        size_bytes: 788651,
        upstream_url: "https://github.com/localai-org/ced.cpp/releases/download/v0.1.0/ced-v0.1.0-lib-linux-cpu-x64.tar.gz",
        origin_key: "assets/ced-engine/v0.1.0/ced-v0.1.0-lib-linux-cpu-x64.tar.gz",
        artifact_key: Some("linux-cpu-x64"),
        platform: Some(Platform::LinuxX64),
        backend: Some(Backend::Cpu),
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ced-engine",
        version: "v0.1.0",
        filename: "ced-v0.1.0-lib-macos-metal-arm64.tar.gz",
        sha256: "4c913ba0ece1d06ba2210da9fcaee3d8199ca3c62697c331810f224444e4054b",
        size_bytes: 686952,
        upstream_url: "https://github.com/localai-org/ced.cpp/releases/download/v0.1.0/ced-v0.1.0-lib-macos-metal-arm64.tar.gz",
        origin_key: "assets/ced-engine/v0.1.0/ced-v0.1.0-lib-macos-metal-arm64.tar.gz",
        artifact_key: Some("macos-metal-arm64"),
        platform: Some(Platform::MacosArm64),
        backend: Some(Backend::Metal),
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ced-model",
        version: "b5e9a4aad6438763c8da16079d77563fbed35c65",
        filename: "ced-tiny-q8_0.gguf",
        sha256: "48bee4e2fc3cc85d7806e03471db24e77fda6c2a2e81ffe9ef67caebaf2bd674",
        size_bytes: 6211616,
        upstream_url: "https://huggingface.co/mudler/ced-gguf/resolve/b5e9a4aad6438763c8da16079d77563fbed35c65/ced-tiny-q8_0.gguf",
        origin_key: "assets/ced-model/b5e9a4aad6438763c8da16079d77563fbed35c65/ced-tiny-q8_0.gguf",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "llama-server-cuda",
        version: "b12774",
        filename: "llama-b12774-bin-linux-cuda13-amd64-sol1.tar.gz",
        sha256: "7fd3d7c987006e8ff3d7f8070465b6c8fa79ec3224a2cbb4447bf08943a2ea6c",
        size_bytes: 664531542,
        upstream_url: "https://updates.solstone.app/runtimes/llama-cuda13/b12774/llama-b12774-bin-linux-cuda13-amd64-sol1.tar.gz",
        origin_key: "runtimes/llama-cuda13/b12774/llama-b12774-bin-linux-cuda13-amd64-sol1.tar.gz",
        artifact_key: Some("x86_64-unknown-linux-gnu"),
        platform: Some(Platform::LinuxX64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "llama-server-cuda",
        version: "b12774",
        filename: "llama-b12774-bin-linux-cuda13-arm64-sol1.tar.gz",
        sha256: "1471fd4da85fa9b2dd5f285b5c6e20be7c68c7f9d725148d39146cb83b1232dc",
        size_bytes: 775664664,
        upstream_url: "https://updates.solstone.app/runtimes/llama-cuda13/b12774/llama-b12774-bin-linux-cuda13-arm64-sol1.tar.gz",
        origin_key: "runtimes/llama-cuda13/b12774/llama-b12774-bin-linux-cuda13-arm64-sol1.tar.gz",
        artifact_key: Some("aarch64-unknown-linux-gnu"),
        platform: Some(Platform::LinuxArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    // This unit is the mirrored origin namespace, not a claim that the macOS
    // archive launches with the Vulkan backend.
    Artifact {
        unit: "llama-server-vulkan",
        version: "b11669",
        filename: "llama-b11669-bin-macos-arm64.tar.gz",
        sha256: "dbed55493d72bc1ba2babc8770d669c2289b5bc4ee9fb2a4dfc158d45b7d13fd",
        size_bytes: 12191582,
        upstream_url: "https://github.com/ggml-org/llama.cpp/releases/download/b11669/llama-b11669-bin-macos-arm64.tar.gz",
        origin_key: "assets/llama-server-vulkan/b11669/llama-b11669-bin-macos-arm64.tar.gz",
        artifact_key: Some("aarch64-apple-darwin"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "llama-server-vulkan",
        version: "b12774",
        filename: "llama-b12774-bin-ubuntu-vulkan-arm64.tar.gz",
        sha256: "e5023727501802ee7692396cf2a018790bb2f0acf989d8c8964bb44ea2b25c7b",
        size_bytes: 30138118,
        upstream_url: "https://github.com/ggml-org/llama.cpp/releases/download/b12774/llama-b12774-bin-ubuntu-vulkan-arm64.tar.gz",
        origin_key: "assets/llama-server-vulkan/b12774/llama-b12774-bin-ubuntu-vulkan-arm64.tar.gz",
        artifact_key: Some("aarch64-unknown-linux-gnu"),
        platform: Some(Platform::LinuxArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "llama-server-vulkan",
        version: "b12774",
        filename: "llama-b12774-bin-ubuntu-vulkan-x64.tar.gz",
        sha256: "75b7044df1232bd5bc78ffc753f14a5a44d9f3b5c67228b6103705c57084d02d",
        size_bytes: 37166104,
        upstream_url: "https://github.com/ggml-org/llama.cpp/releases/download/b12774/llama-b12774-bin-ubuntu-vulkan-x64.tar.gz",
        origin_key: "assets/llama-server-vulkan/b12774/llama-b12774-bin-ubuntu-vulkan-x64.tar.gz",
        artifact_key: Some("x86_64-unknown-linux-gnu"),
        platform: Some(Platform::LinuxX64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model",
        version: "e87f176479d0855a907a41277aca2f8ee7a09523",
        filename: "Qwen3.5-4B-Q4_K_M.gguf",
        sha256: "00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4",
        size_bytes: 2740937888,
        upstream_url: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
        origin_key: "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "local-model",
        version: "e87f176479d0855a907a41277aca2f8ee7a09523",
        filename: "mmproj-F16.gguf",
        sha256: "cd88edcf8d031894960bb0c9c5b9b7e1fea6ebee02b9f7ce925a00d12891f864",
        size_bytes: 672423616,
        upstream_url: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523/mmproj-F16.gguf",
        origin_key: "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/mmproj-F16.gguf",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Location accuracy: built by scripts/build_location_accuracy_packs.py from
    // the Overture Maps release named in `version`, and fetched only when the
    // owner chooses it in the map app.
    Artifact {
        unit: "location-accuracy",
        version: "overture-2026-11-18.0-r1",
        filename: "containment.slpk",
        sha256: "3e9333969fe1fd8ef1b7d5658492f22b071bf67abc5b6cf89c6e4dfea5738f5f",
        size_bytes: 1003331168,
        upstream_url: "https://overturemaps-us-west-2.s3.us-west-2.amazonaws.com/release/2026-11-18.0/",
        origin_key: "assets/location-accuracy/overture-2026-11-18.0-r1/containment.slpk",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "location-accuracy",
        version: "overture-2026-11-18.0-r1",
        filename: "venues.slpk",
        sha256: "05319fe158bfcd3541d12f886d2905b3a303bf79f1d7091e69b89ae12f64e319",
        size_bytes: 898920965,
        upstream_url: "https://overturemaps-us-west-2.s3.us-west-2.amazonaws.com/release/2026-11-18.0/",
        origin_key: "assets/location-accuracy/overture-2026-11-18.0-r1/venues.slpk",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Decoder.mlmodelc/analytics/coremldata.bin",
        sha256: "4238c4e81ecd0dc94bd7dfbb60f7e2cc824107c1ffe0387b8607b72833dba350",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Decoder.mlmodelc/coremldata.bin",
        sha256: "18647af085d87bd8f3121c8a9b4d4564c1ede038dab63d295b4e745cf2d7fb99",
        size_bytes: 554,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Decoder.mlmodelc/metadata.json",
        sha256: "a39e93cd8371b8ded92635c7804fcd0590f0d1dd9415c6d19a0484be073077d9",
        size_bytes: 3427,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/metadata.json",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Decoder.mlmodelc/model.mil",
        sha256: "ef2a0a281695398a62fde86ac269c68f73d5b578d7ed3b31f2ba91a2d1ea1f35",
        size_bytes: 13110,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/model.mil",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Decoder.mlmodelc/weights/weight.bin",
        sha256: "48adf0f0d47c406c8253d4f7fef967436a39da14f5a65e66d5a4b407be355d41",
        size_bytes: 23604992,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/weights/weight.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Encoder.mlmodelc/analytics/coremldata.bin",
        sha256: "42e638870d73f26b332918a3496ce36793fbb413a81cbd3d16ba01328637a105",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Encoder.mlmodelc/coremldata.bin",
        sha256: "d48034a167a82e88fc3df64f60af963ab3983538271175b8319e7d5720a0fb86",
        size_bytes: 485,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Encoder.mlmodelc/metadata.json",
        sha256: "da24da9cca943fb29d7fa8e376d57fca7cb3aa08ca51b956b0b0e56813f087e9",
        size_bytes: 2921,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/metadata.json",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Encoder.mlmodelc/model.mil",
        sha256: "ed7b19156ca29fa7dfd6891deb9fda4b0e8893f68597c985d135736546a43808",
        size_bytes: 959769,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/model.mil",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Encoder.mlmodelc/weights/weight.bin",
        sha256: "e2020f323703477a5b21d7c2d282c403e371afb5962e79877e3033e73ba6f421",
        size_bytes: 445187200,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/weights/weight.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "JointDecision.mlmodelc/analytics/coremldata.bin",
        sha256: "bc69ef031ed427e888b1f3889d13eb373655edd5ac9927de20b5dae281b636b7",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "JointDecision.mlmodelc/coremldata.bin",
        sha256: "f56ded0404498e666ffcd84dda0c393924fc3581345ad03e41429ff560cb97b6",
        size_bytes: 534,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "JointDecision.mlmodelc/metadata.json",
        sha256: "3044edab5e4ee331d37cef7100074653c944a0e58184ab618aab183a0e0707bc",
        size_bytes: 2936,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/metadata.json",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "JointDecision.mlmodelc/model.mil",
        sha256: "2cb084d7e0dc86ad3ddaa53a9631cdd5d97f19839218845b0e65ca065a4d1a5e",
        size_bytes: 9723,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/model.mil",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "JointDecision.mlmodelc/weights/weight.bin",
        sha256: "4e0e63d840032f7f07ddb1d64446051166281e5491bf22da8a945c41f6eedb3e",
        size_bytes: 12642764,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/weights/weight.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Preprocessor.mlmodelc/analytics/coremldata.bin",
        sha256: "c9beeb989c8d66f8be11df59bc6df277ec76cee404f6865b46243835ef562f6d",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Preprocessor.mlmodelc/coremldata.bin",
        sha256: "dbde3f2300842c1fd51ef3ff948a0bcffe65ffd2dca10707f2509f32c1d65b1d",
        size_bytes: 486,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/coremldata.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Preprocessor.mlmodelc/metadata.json",
        sha256: "2a98699e22d279dd37fa1d238aeb1c6db1df0d6fad687775324157689d8f3acf",
        size_bytes: 2841,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/metadata.json",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Preprocessor.mlmodelc/model.mil",
        sha256: "4b8518a956450fec57f06c2a21bdffc26973f7f1fa6842fb38fe917f896b6b93",
        size_bytes: 28181,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/model.mil",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "Preprocessor.mlmodelc/weights/weight.bin",
        sha256: "129b76e3aeafa8afa3ea76d995b964b145fe83700d579f6ff42c4c38fa0968ea",
        size_bytes: 491072,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/weights/weight.bin",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "config.json",
        sha256: "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
        size_bytes: 2,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/config.json",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/config.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "parakeet_v3_vocab.json",
        sha256: "7ec60e05f1b24480736ec0eed40900f4626bce1fa9a60fd700ec7e2a59198735",
        size_bytes: 151122,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/parakeet_v3_vocab.json",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/parakeet_v3_vocab.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-coreml",
        version: "aed02740059203c4a87495924f685de3722ae9ce",
        filename: "parakeet_vocab.json",
        sha256: "7ec60e05f1b24480736ec0eed40900f4626bce1fa9a60fd700ec7e2a59198735",
        size_bytes: 151122,
        upstream_url: "https://huggingface.co/FluidInference/parakeet-tdt-0.6b-v3-coreml/resolve/aed02740059203c4a87495924f685de3722ae9ce/parakeet_vocab.json",
        origin_key: "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/parakeet_vocab.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    // Core ML conversion of Cohere Transcribe 2 Nano: one model for all of its languages on
    // Apple silicon, declared in `core/distribution/speech-packs/cohere-nano-coreml/recipe.toml`.
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "alignment_tokenizer.json",
        sha256: "f8cc0473d6eddf38289a2084c3a12bbf211911ff95819fe5f3ee43c113bb1587",
        size_bytes: 1639617,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/alignment_tokenizer.json",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/alignment_tokenizer.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_alignment_head.mlmodelc/analytics/coremldata.bin",
        sha256: "80194757ad5bf93ade57a102ee9c1dd9af4537eb0d7090d47fcd88b0c2100f4f",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_alignment_head.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_alignment_head.mlmodelc/coremldata.bin",
        sha256: "3477c0b78200a83872070a506e9dd0ab75118866750d23a3dccd5e35e4960abe",
        size_bytes: 738,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_alignment_head.mlmodelc/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_alignment_head.mlmodelc/metadata.json",
        sha256: "55194e468d8359eb432a81b07a4cabe459aeaac8b75d777457e10eb862c206b3",
        size_bytes: 3485,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_alignment_head.mlmodelc/metadata.json",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_alignment_head.mlmodelc/model.mil",
        sha256: "7574ddbac4741b9bcd635998a5f2f1111e0d191db3e5e971de5c6fc900e54561",
        size_bytes: 55308,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_alignment_head.mlmodelc/model.mil",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_alignment_head.mlmodelc/weights/weight.bin",
        sha256: "f7d7d7f7b0554a406c1955d85b8a018df8e9460b08c18aae1d60f19a93540f2e",
        size_bytes: 53796416,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_alignment_head.mlmodelc/weights/weight.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_cross_kv.mlmodelc/analytics/coremldata.bin",
        sha256: "d0a57fa09e967b8dc6cf4c7eee3f18573851e5fad59f88ec8d9342c87e544393",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_cross_kv.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_cross_kv.mlmodelc/coremldata.bin",
        sha256: "31d91870cebca71a254aaac74d610a9bfb5255a69e35314b0c4acaf1979fdf56",
        size_bytes: 708,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_cross_kv.mlmodelc/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_cross_kv.mlmodelc/metadata.json",
        sha256: "1a6b24a3e0a9061e104950c7cb67f4aba648f8318973b8477b7ed9abc6392bff",
        size_bytes: 4245,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_cross_kv.mlmodelc/metadata.json",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_cross_kv.mlmodelc/model.mil",
        sha256: "3da561cffc85ae35d080fd3183a937de2d68f98b15a1b5904d47cc5bb928ed9f",
        size_bytes: 22127,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_cross_kv.mlmodelc/model.mil",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_cross_kv.mlmodelc/weights/weight.bin",
        sha256: "9bb78b81803bcbf2e4d194dfebf2e84a96359fc56d94404bab3a80b661d328d7",
        size_bytes: 16781184,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_cross_kv.mlmodelc/weights/weight.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_decoder_cache_external_v5_int8.mlmodelc/analytics/coremldata.bin",
        sha256: "d2db31cba9f1bce69328b494634b0e600c0d3edd6839821d4a143357711fafd3",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_decoder_cache_external_v5_int8.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_decoder_cache_external_v5_int8.mlmodelc/coremldata.bin",
        sha256: "a9135d4ea66cc3b0458b91426fd82e574e973ce25ffeb974c14db90043fe8725",
        size_bytes: 1351,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_decoder_cache_external_v5_int8.mlmodelc/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_decoder_cache_external_v5_int8.mlmodelc/metadata.json",
        sha256: "2b476dae224f26b5ce2b997e81d6426283435165667e347132ac453c19870395",
        size_bytes: 11006,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_decoder_cache_external_v5_int8.mlmodelc/metadata.json",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_decoder_cache_external_v5_int8.mlmodelc/model.mil",
        sha256: "96d840cbd1117078d602cf2b6015b641f9369322c4acd78f0f2d3f693aed0f86",
        size_bytes: 186523,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_decoder_cache_external_v5_int8.mlmodelc/model.mil",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_decoder_cache_external_v5_int8.mlmodelc/weights/weight.bin",
        sha256: "1151b9245a6a68e1fd2479805e6032943ba20e9903d53ec54442602010cf728b",
        size_bytes: 75859328,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_decoder_cache_external_v5_int8.mlmodelc/weights/weight.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_encoder_v3.mlmodelc/analytics/coremldata.bin",
        sha256: "c467108ec9242bedfdc18019cd433fd7af1aeaeee579b1ca7282f7cb78cc0287",
        size_bytes: 243,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_encoder_v3.mlmodelc/analytics/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/analytics/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_encoder_v3.mlmodelc/coremldata.bin",
        sha256: "a8a91233101c67e7cf5b20651960075b78cb84ddfefe5ddcbf2ff364c1505192",
        size_bytes: 758,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_encoder_v3.mlmodelc/coremldata.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/coremldata.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_encoder_v3.mlmodelc/metadata.json",
        sha256: "35483b73da322692e7900ed793e8aa8430a89da6bc436f021fee4d32a2e4a5ab",
        size_bytes: 3600,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_encoder_v3.mlmodelc/metadata.json",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/metadata.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_encoder_v3.mlmodelc/model.mil",
        sha256: "f3e39a468d1056b3aaab655dc1d4a56fc51052c50f5ca75c647e4e72e7b1461a",
        size_bytes: 1276775,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_encoder_v3.mlmodelc/model.mil",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/model.mil",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "cohere_encoder_v3.mlmodelc/weights/weight.bin",
        sha256: "6c7432dab450c7ada136c3b7efaceaac68cbddfba32c0cf664b07e79c8229475",
        size_bytes: 359977728,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/cohere_encoder_v3.mlmodelc/weights/weight.bin",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/weights/weight.bin",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "cohere-nano-coreml",
        version: "e7abe35295a4d6e7cea3d8c81655f7223f10b31f",
        filename: "vocab.json",
        sha256: "43439bf10b6818ed8df748a119abd0c8bd8d4d783baf5fa470d3a16903311076",
        size_bytes: 322131,
        upstream_url: "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml/resolve/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/q8/vocab.json",
        origin_key: "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/vocab.json",
        artifact_key: None,
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-model",
        version: "bf0af9f425fa01809cadec671b3cb672709d13e9",
        filename: "tdt-0.6b-v3-q8_0.gguf",
        sha256: "4d69a4a6683f4f2d952bad794c1357ca6eb628027695b4699c5a9ad4cd07d757",
        size_bytes: 940663680,
        upstream_url: "https://huggingface.co/mudler/parakeet-cpp-gguf/resolve/bf0af9f425fa01809cadec671b3cb672709d13e9/tdt-0.6b-v3-q8_0.gguf",
        origin_key: "assets/parakeet-model/bf0af9f425fa01809cadec671b3cb672709d13e9/tdt-0.6b-v3-q8_0.gguf",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: ".gitattributes",
        sha256: "34448b82c17d60fec9b65b1f093c115ddbaadc04beb1b0140b6bfed2e012a930",
        size_bytes: 1570,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/.gitattributes",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/.gitattributes",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "README.md",
        sha256: "0452c172aef10c9112d6c4fd39d2cc6a2bc2e5bdea201f8eced8008de1385ef9",
        size_bytes: 2088,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/README.md",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/README.md",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "chat_template.jinja",
        sha256: "a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715",
        size_bytes: 7756,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/chat_template.jinja",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/chat_template.jinja",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "config.json",
        sha256: "19082a0ef21dee3840a8bab56ee5325ead177085285c63ea47e79a204a566a53",
        size_bytes: 3331,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/config.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "model-00001-of-00002.safetensors",
        sha256: "0dcb3cdba0f43743875c861792685da5266aebcb58f7c0e345b9cd090bb0d289",
        size_bytes: 5339522525,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/model-00001-of-00002.safetensors",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/model-00001-of-00002.safetensors",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "model-00002-of-00002.safetensors",
        sha256: "5abf861e7a13e7af805105270b2648634b41fda02238ae8ee1bd64628acce9b1",
        size_bytes: 5087069898,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/model-00002-of-00002.safetensors",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/model-00002-of-00002.safetensors",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "model.safetensors.index.json",
        sha256: "87d95b037f57d101448b262059b7d28d65d55f60231100cdb1827d7cd44202cd",
        size_bytes: 123593,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/model.safetensors.index.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/model.safetensors.index.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "preprocessor_config.json",
        sha256: "27225450ac9c6529872ee1924fcb0962ff5634834f817040f444118116f4e516",
        size_bytes: 390,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/preprocessor_config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/preprocessor_config.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "processor_config.json",
        sha256: "14932921ca485d458a04dafd8069fbb0a4505622a48208d19ed247115801385b",
        size_bytes: 1300,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/processor_config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/processor_config.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "tokenizer.json",
        sha256: "87a7830d63fcf43bf241c3c5242e96e62dd3fdc29224ca26fed8ea333db72de4",
        size_bytes: 19989343,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/tokenizer.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/tokenizer.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "tokenizer_config.json",
        sha256: "e98f1901ac6f0adff67b1d540bfa0c36ac1a0cf59eb72ed78146ef89aafa1182",
        size_bytes: 1139,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/tokenizer_config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/tokenizer_config.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "video_preprocessor_config.json",
        sha256: "7768af27c1fafa9cc9011c1dc20067e03f8915e03b63504550e11d5066986d13",
        size_bytes: 385,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/video_preprocessor_config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/video_preprocessor_config.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "84f7c2deea248d8df56240f88102def51c7ed5d6",
        filename: "vocab.json",
        sha256: "ce99b4cb2983d118806ce0a8b777a35b093e2000a503ebde25853284c9dfa003",
        size_bytes: 6722759,
        upstream_url: "https://huggingface.co/mlx-community/Qwen3.5-9B-MLX-8bit/resolve/84f7c2deea248d8df56240f88102def51c7ed5d6/vocab.json",
        origin_key: "assets/mlx-snapshot/mlx-community-Qwen3.5-9B-MLX-8bit/84f7c2deea248d8df56240f88102def51c7ed5d6/vocab.json",
        artifact_key: Some("mlx-community/Qwen3.5-9B-MLX-8bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: ".gitattributes",
        sha256: "34448b82c17d60fec9b65b1f093c115ddbaadc04beb1b0140b6bfed2e012a930",
        size_bytes: 1570,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/.gitattributes",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/.gitattributes",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "README.md",
        sha256: "7f1ab1fb69c8fe2109e3eddf4ab98c8c3fb88a09406cad917944a3dc5490f232",
        size_bytes: 737,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/README.md",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/README.md",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "chat_template.jinja",
        sha256: "36e3a42e5cf14cd0020e72d92e1fdd9970f59b82170e421f0cbe1bb42bead3f0",
        size_bytes: 17466,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/chat_template.jinja",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/chat_template.jinja",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "config.json",
        sha256: "a64883e3afd8e8b76e7370ba1b288f6f2dc9a0e071337c9eddb420b747555209",
        size_bytes: 33381,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/config.json",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "generation_config.json",
        sha256: "d4226bbe3117d2d253ba4609720ba82c6c4ce4627a9a6ae05387c78983ac03de",
        size_bytes: 208,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/generation_config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/generation_config.json",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "model-00001-of-00003.safetensors",
        sha256: "6a6cba167e5c630a69b527b2b095c0da623507511e43c05a57c5527d9b66fa0d",
        size_bytes: 5275612587,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model-00001-of-00003.safetensors",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model-00001-of-00003.safetensors",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "model-00002-of-00003.safetensors",
        sha256: "922461e4da8c9e3ae2dc5e4f0ccedf5a0259f1e81d3ebda20b3af39e28118f33",
        size_bytes: 5296718232,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model-00002-of-00003.safetensors",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model-00002-of-00003.safetensors",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "model-00003-of-00003.safetensors",
        sha256: "2e92af87837744c385101b71883b4af898be7a6ce03e5babca475899a8268347",
        size_bytes: 5036507755,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model-00003-of-00003.safetensors",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model-00003-of-00003.safetensors",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "model.safetensors.index.json",
        sha256: "5455e83705bbdd4e3702c7d4f9d49d4900e84533036628f74500538075dd5c80",
        size_bytes: 176940,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model.safetensors.index.json",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/model.safetensors.index.json",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "processor_config.json",
        sha256: "50c9cf588f1bda1c93d92ec69b03011bf101cc6867c6415fe5f07f1c87e49e72",
        size_bytes: 627,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/processor_config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/processor_config.json",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "tokenizer.json",
        sha256: "cc8d3a0ce36466ccc1278bf987df5f71db1719b9ca6b4118264f45cb627bfe0f",
        size_bytes: 32169626,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/tokenizer.json",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/tokenizer.json",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "mlx-snapshot",
        version: "efbeee6e582ebfd06abc9d65e90839c4b5d2116b",
        filename: "tokenizer_config.json",
        sha256: "90c3a3ba5bf53818383a58e1a776cbcacd2a038d4812eaa373e1522f2d06f3df",
        size_bytes: 2095,
        upstream_url: "https://huggingface.co/mlx-community/gemma-4-26b-a4b-it-4bit/resolve/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/tokenizer_config.json",
        origin_key: "assets/mlx-snapshot/mlx-community-gemma-4-26b-a4b-it-4bit/efbeee6e582ebfd06abc9d65e90839c4b5d2116b/tokenizer_config.json",
        artifact_key: Some("mlx-community/gemma-4-26b-a4b-it-4bit"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    // restic backs the BYO backup engine. POSIX packages ship
    // lib/solstone-restic/restic. darwin-amd64 stays a catalog row and is not
    // a ship target.
    Artifact {
        unit: "restic",
        version: "0.19.0",
        filename: "restic_0.19.0_darwin_amd64.bz2",
        sha256: "c9d9a71234bc0955fdba6da93cc9375f8793ec1e1cbce77a91014d536a969148",
        size_bytes: 10511173,
        upstream_url: "https://github.com/restic/restic/releases/download/v0.19.0/restic_0.19.0_darwin_amd64.bz2",
        origin_key: "assets/restic/0.19.0/restic_0.19.0_darwin_amd64.bz2",
        artifact_key: Some("darwin-amd64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "restic",
        version: "0.19.0",
        filename: "restic_0.19.0_darwin_arm64.bz2",
        sha256: "1475397bf759ef4be16a77b19dec650bdbfec00d2cacd82005553411cdd37997",
        size_bytes: 9724848,
        upstream_url: "https://github.com/restic/restic/releases/download/v0.19.0/restic_0.19.0_darwin_arm64.bz2",
        origin_key: "assets/restic/0.19.0/restic_0.19.0_darwin_arm64.bz2",
        artifact_key: Some("darwin-arm64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "restic",
        version: "0.19.0",
        filename: "restic_0.19.0_linux_amd64.bz2",
        sha256: "13176fe6d89d4357947a2cd107218ab2873a5f9d8e1ac2d4cd1c8e07e6839c21",
        size_bytes: 10097738,
        upstream_url: "https://github.com/restic/restic/releases/download/v0.19.0/restic_0.19.0_linux_amd64.bz2",
        origin_key: "assets/restic/0.19.0/restic_0.19.0_linux_amd64.bz2",
        artifact_key: Some("linux-amd64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "restic",
        version: "0.19.0",
        filename: "restic_0.19.0_linux_arm64.bz2",
        sha256: "e522ce6bf748d753fee8093e8ec59359972cf5b6bc65fc7c7cf38ae952351d91",
        size_bytes: 9040587,
        upstream_url: "https://github.com/restic/restic/releases/download/v0.19.0/restic_0.19.0_linux_arm64.bz2",
        origin_key: "assets/restic/0.19.0/restic_0.19.0_linux_arm64.bz2",
        artifact_key: Some("linux-arm64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // restic-erase: BEGIN (written from its build receipt)
    // The journal's restic helper: restic 0.19.0 with one patch
    // (core/distribution/restic-erase), built by sol pbc. POSIX packages ship
    // lib/solstone-restic/restic-erase beside restic.
    Artifact {
        unit: "restic-erase",
        version: "0.19.0-sol3",
        filename: "restic-erase_0.19.0-sol3_darwin_arm64.bz2",
        sha256: "fb257d4daca700a6c066c2d11656f691f32e1a743eb8dbcf4a2dfadb9d512ad9",
        size_bytes: 9770318,
        upstream_url: "https://updates.solstone.app/assets/restic-erase/0.19.0-sol3/restic-erase_0.19.0-sol3_darwin_arm64.bz2",
        origin_key: "assets/restic-erase/0.19.0-sol3/restic-erase_0.19.0-sol3_darwin_arm64.bz2",
        artifact_key: Some("darwin-arm64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "restic-erase",
        version: "0.19.0-sol3",
        filename: "restic-erase_0.19.0-sol3_linux_amd64.bz2",
        sha256: "72d1f12d9419532159c2982720b58568524af7555e8f1972be62b612cc5ed098",
        size_bytes: 10138580,
        upstream_url: "https://updates.solstone.app/assets/restic-erase/0.19.0-sol3/restic-erase_0.19.0-sol3_linux_amd64.bz2",
        origin_key: "assets/restic-erase/0.19.0-sol3/restic-erase_0.19.0-sol3_linux_amd64.bz2",
        artifact_key: Some("linux-amd64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "restic-erase",
        version: "0.19.0-sol3",
        filename: "restic-erase_0.19.0-sol3_linux_arm64.bz2",
        sha256: "6b8468850779e7f312b26fc4033ccfbcaf62e5b52a623d99ae8a09ab63e58e7c",
        size_bytes: 9069813,
        upstream_url: "https://updates.solstone.app/assets/restic-erase/0.19.0-sol3/restic-erase_0.19.0-sol3_linux_arm64.bz2",
        origin_key: "assets/restic-erase/0.19.0-sol3/restic-erase_0.19.0-sol3_linux_arm64.bz2",
        artifact_key: Some("linux-arm64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // restic-erase: END
    // parakeet-lib: BEGIN (written from its build receipt)
    // Controlled Linux shared-library builds of parakeet.cpp v0.6.1 with the
    // five shared patches (core/distribution/parakeet-lib), built by sol pbc.
    // Linux packages ship lib/solstone-parakeet/{cpu,vulkan}/libparakeet.so.
    Artifact {
        unit: "parakeet-lib",
        version: "v0.6.1-sol1",
        filename: "parakeet-v0.6.1-sol1-lib-linux-cpu-x64.tar.gz",
        sha256: "5546b42763cdf8188caa67ae2e40bfc9216a055ce25dd27180ea3500192a6d02",
        size_bytes: 1_195_533,
        upstream_url: "https://updates.solstone.app/assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-cpu-x64.tar.gz",
        origin_key: "assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-cpu-x64.tar.gz",
        artifact_key: Some("linux-cpu-x64"),
        platform: Some(Platform::LinuxX64),
        backend: Some(Backend::Cpu),
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-lib",
        version: "v0.6.1-sol1",
        filename: "parakeet-v0.6.1-sol1-lib-linux-vulkan-x64.tar.gz",
        sha256: "b1c13363cbc7402e682eaa357ce9e4226eb360d1c3f4dc5b444a7592d987b569",
        size_bytes: 18_293_312,
        upstream_url: "https://updates.solstone.app/assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-vulkan-x64.tar.gz",
        origin_key: "assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-vulkan-x64.tar.gz",
        artifact_key: Some("linux-vulkan-x64"),
        platform: Some(Platform::LinuxX64),
        backend: Some(Backend::Vulkan),
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-lib",
        version: "v0.6.1-sol1",
        filename: "parakeet-v0.6.1-sol1-lib-linux-cpu-arm64.tar.gz",
        sha256: "51a379f867b85813cfc7c14afbee152081d207faf074b4505661e2a16e32f691",
        size_bytes: 1_074_713,
        upstream_url: "https://updates.solstone.app/assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-cpu-arm64.tar.gz",
        origin_key: "assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-cpu-arm64.tar.gz",
        artifact_key: Some("linux-cpu-arm64"),
        platform: Some(Platform::LinuxArm64),
        backend: Some(Backend::Cpu),
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "parakeet-lib",
        version: "v0.6.1-sol1",
        filename: "parakeet-v0.6.1-sol1-lib-linux-vulkan-arm64.tar.gz",
        sha256: "8d9a297a07cdc87f606dc43b5d329c01e1a9eafa5cb4328984744b6bdc19174e",
        size_bytes: 18_127_135,
        upstream_url: "https://updates.solstone.app/assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-vulkan-arm64.tar.gz",
        origin_key: "assets/parakeet-lib/v0.6.1-sol1/parakeet-v0.6.1-sol1-lib-linux-vulkan-arm64.tar.gz",
        artifact_key: Some("linux-vulkan-arm64"),
        platform: Some(Platform::LinuxArm64),
        backend: Some(Backend::Vulkan),
        extracted_binary_sha256: None,
    },
    // parakeet-lib: END
    // rclone is the operated backup tier's append-only transport (restic
    // reaches the hosted repository through `rclone serve restic --stdio
    // --append-only`). POSIX packages ship lib/solstone-rclone/rclone.
    // osx-amd64 stays a catalog row and is not a ship target. Windows rclone
    // stays on its archive pin.
    Artifact {
        unit: "rclone",
        version: "1.74.4",
        filename: "rclone-v1.74.4-osx-amd64.zip",
        sha256: "4188aa84043d7a6240912923f47639a9d2da21f3b40a521c065c8d92e66563f6",
        size_bytes: 32663033,
        upstream_url: "https://github.com/rclone/rclone/releases/download/v1.74.4/rclone-v1.74.4-osx-amd64.zip",
        origin_key: "assets/rclone/1.74.4/rclone-v1.74.4-osx-amd64.zip",
        artifact_key: Some("darwin-amd64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "rclone",
        version: "1.74.4",
        filename: "rclone-v1.74.4-osx-arm64.zip",
        sha256: "c2100e2d4a4b3be04c55cd45380cafe7647e1ad772bb055f52f00876ed701167",
        size_bytes: 30390226,
        upstream_url: "https://github.com/rclone/rclone/releases/download/v1.74.4/rclone-v1.74.4-osx-arm64.zip",
        origin_key: "assets/rclone/1.74.4/rclone-v1.74.4-osx-arm64.zip",
        artifact_key: Some("darwin-arm64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "rclone",
        version: "1.74.4",
        filename: "rclone-v1.74.4-linux-amd64.zip",
        sha256: "fe435e0c36228e7c2f116a8701f01127bb1f694005fc11d1f27186c8bca4115d",
        size_bytes: 29357100,
        upstream_url: "https://github.com/rclone/rclone/releases/download/v1.74.4/rclone-v1.74.4-linux-amd64.zip",
        origin_key: "assets/rclone/1.74.4/rclone-v1.74.4-linux-amd64.zip",
        artifact_key: Some("linux-amd64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "rclone",
        version: "1.74.4",
        filename: "rclone-v1.74.4-linux-arm64.zip",
        sha256: "97685285c9ad6a0cf17d5844115d2a67245af6444db672187074bd9c358de419",
        size_bytes: 26712053,
        upstream_url: "https://github.com/rclone/rclone/releases/download/v1.74.4/rclone-v1.74.4-linux-arm64.zip",
        origin_key: "assets/rclone/1.74.4/rclone-v1.74.4-linux-arm64.zip",
        artifact_key: Some("linux-arm64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional IndicConformer 600M INT8 external-weights speech model pack (`r1`).
    // Flat content-addressed generation members built from
    // `core/distribution/speech-packs/indic-600m-ext2-r1/recipe.toml`, admitted
    // strictly for freshly qualified desktop targets.
    Artifact {
        unit: "speech-indic-600m-ext2",
        version: "r1",
        filename: "indic-conformer-600m.int8.weights",
        sha256: "27dfadda9f0c738eae113128054a8be5f278786f34544ef6be1c2b731a567a52",
        size_bytes: 656665408,
        upstream_url: "https://updates.solstone.app/assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
        origin_key: "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-indic-600m-ext2",
        version: "r1",
        filename: "hi.int8.onnx",
        sha256: "c1b481f49eb35d3a8a2ab093eaa83acf39d9e79fd77cd693432b9dbb9d283ef2",
        size_bytes: 1971905,
        upstream_url: "https://updates.solstone.app/assets/speech-indic-600m-ext2/r1/hi.int8.onnx",
        origin_key: "assets/speech-indic-600m-ext2/r1/hi.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-indic-600m-ext2",
        version: "r1",
        filename: "te.int8.onnx",
        sha256: "5c8bba0e068280e48ad58afaee94fb81b4afd11a8cea170f2a14955f42fb4a78",
        size_bytes: 1971905,
        upstream_url: "https://updates.solstone.app/assets/speech-indic-600m-ext2/r1/te.int8.onnx",
        origin_key: "assets/speech-indic-600m-ext2/r1/te.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-indic-600m-ext2",
        version: "r1",
        filename: "tokens.txt",
        sha256: "d4130fcac3d8300b5c225070b01a23487087835465b6898ea5ebf7023e7e55b4",
        size_bytes: 68875,
        upstream_url: "https://updates.solstone.app/assets/speech-indic-600m-ext2/r1/tokens.txt",
        origin_key: "assets/speech-indic-600m-ext2/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-indic-600m-ext2",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "8997c43d46e21fc6236feaf4442cf32d95480c8e0392c7e9e76a2f3cdcf34bcf",
        size_bytes: 2121,
        upstream_url: "https://updates.solstone.app/assets/speech-indic-600m-ext2/r1/NOTICE.txt",
        origin_key: "assets/speech-indic-600m-ext2/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional Mandarin Chinese/English X-ASR-zh-en Zipformer-2 INT8 speech model pack (`r1`).
    // Flat content-addressed generation members built from
    // `core/distribution/speech-packs/x-asr-zh-en-ext2-r1/recipe.toml`, admitted
    // strictly for qualified desktop targets.
    Artifact {
        unit: "speech-x-asr-zh-en-ext2",
        version: "r1",
        filename: "encoder.int8.weights",
        sha256: "c95b686fb701cd67de679888b0ba81bd43008f558f7918c0e62e8b55fbe13097",
        size_bytes: 157161472,
        upstream_url: "https://updates.solstone.app/assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.weights",
        origin_key: "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-x-asr-zh-en-ext2",
        version: "r1",
        filename: "encoder.int8.onnx",
        sha256: "42eac892d4d8381b7339354555c2be849f3382c303ff3879d02e2c10d6c0a2b9",
        size_bytes: 3913225,
        upstream_url: "https://updates.solstone.app/assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.onnx",
        origin_key: "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-x-asr-zh-en-ext2",
        version: "r1",
        filename: "decoder.onnx",
        sha256: "72f47405d3c1033bebccbef82f90071e7b4ba3e71b9c986f2b74244b25723aed",
        size_bytes: 11309084,
        upstream_url: "https://updates.solstone.app/assets/speech-x-asr-zh-en-ext2/r1/decoder.onnx",
        origin_key: "assets/speech-x-asr-zh-en-ext2/r1/decoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-x-asr-zh-en-ext2",
        version: "r1",
        filename: "joiner.int8.onnx",
        sha256: "aedb7fa697b2ab43f20499826fff7c997eea7d67db77be97769aeeeb726e63b3",
        size_bytes: 2581422,
        upstream_url: "https://updates.solstone.app/assets/speech-x-asr-zh-en-ext2/r1/joiner.int8.onnx",
        origin_key: "assets/speech-x-asr-zh-en-ext2/r1/joiner.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-x-asr-zh-en-ext2",
        version: "r1",
        filename: "tokens.txt",
        sha256: "b818a60878b9aae978cbb8ad594acbd403d76d1af2e31ef4197c84e2dbdba27c",
        size_bytes: 58806,
        upstream_url: "https://updates.solstone.app/assets/speech-x-asr-zh-en-ext2/r1/tokens.txt",
        origin_key: "assets/speech-x-asr-zh-en-ext2/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-x-asr-zh-en-ext2",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "5a8ca6a0f1e541d7aa5a74d0a5f1fba4956044d8e7371f5729ea6eeba792c640",
        size_bytes: 12849,
        upstream_url: "https://updates.solstone.app/assets/speech-x-asr-zh-en-ext2/r1/NOTICE.txt",
        origin_key: "assets/speech-x-asr-zh-en-ext2/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional Thai Pathumma ASR RNNT 0.6B INT8 external-weights speech model pack (`r1`).
    // Flat content-addressed generation members built from
    // `core/distribution/speech-packs/pathumma-0.6b-ext2-r1/recipe.toml`, admitted
    // strictly for qualified desktop targets.
    Artifact {
        unit: "speech-pathumma-0.6b-ext2",
        version: "r1",
        filename: "encoder.int8.weights",
        sha256: "280265377cf9314cd54d7cab7421fdfd65846e4256f937d10977ac72f135ba7e",
        size_bytes: 650874624,
        upstream_url: "https://updates.solstone.app/assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights",
        origin_key: "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-pathumma-0.6b-ext2",
        version: "r1",
        filename: "encoder.int8.onnx",
        sha256: "a970970a4d9b82b74907965bed4e903f01fc87ae43a5d74c785910b739b90c17",
        size_bytes: 1649504,
        upstream_url: "https://updates.solstone.app/assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx",
        origin_key: "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-pathumma-0.6b-ext2",
        version: "r1",
        filename: "decoder.onnx",
        sha256: "a22183778ff2507af77dbd2ef5eace6d0fb97e88551ae6b376ebc1fc2a3d9891",
        size_bytes: 31505103,
        upstream_url: "https://updates.solstone.app/assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx",
        origin_key: "assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-pathumma-0.6b-ext2",
        version: "r1",
        filename: "joiner.onnx",
        sha256: "14f334a81b37a67ae8043f5597c85b5a80c4e840b1788a8ea7f05f078fb3baac",
        size_bytes: 9520292,
        upstream_url: "https://updates.solstone.app/assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx",
        origin_key: "assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-pathumma-0.6b-ext2",
        version: "r1",
        filename: "tokens.txt",
        sha256: "4db0575d9abb9b053b4c1c4211865968e90c694fa4dfd9c21f0626d55b1dc94d",
        size_bytes: 31888,
        upstream_url: "https://updates.solstone.app/assets/speech-pathumma-0.6b-ext2/r1/tokens.txt",
        origin_key: "assets/speech-pathumma-0.6b-ext2/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-pathumma-0.6b-ext2",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "f41a34a4005ccda6d8a682cfbbc0455632892c3d64fdff125b3990ada2c49d6f",
        size_bytes: 2193,
        upstream_url: "https://updates.solstone.app/assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt",
        origin_key: "assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional Burmese Nara SAR INT8 external-weights speech model pack (`r1`).
    // Flat content-addressed generation members built from
    // `core/distribution/speech-packs/nara-sar-ext2-r1/recipe.toml`, admitted
    // strictly for qualified desktop targets.
    Artifact {
        unit: "speech-nara-sar-ext2",
        version: "r1",
        filename: "acoustic.int8.weights",
        sha256: "77f05e00ef85ce75cc096ef6117fd2bbfeba06cba00b75694d1d43e889826b68",
        size_bytes: 364348964,
        upstream_url: "https://updates.solstone.app/assets/speech-nara-sar-ext2/r1/acoustic.int8.weights",
        origin_key: "assets/speech-nara-sar-ext2/r1/acoustic.int8.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-nara-sar-ext2",
        version: "r1",
        filename: "acoustic.int8.onnx",
        sha256: "42b4ad99dbab5265766fcf5755b65a7845d41818d48933d0268a3ea3aef795d6",
        size_bytes: 1585941,
        upstream_url: "https://updates.solstone.app/assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx",
        origin_key: "assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-nara-sar-ext2",
        version: "r1",
        filename: "tokens.txt",
        sha256: "a245e53cf3f019600f8fbf22b682b8af53b8a82b143cf63bee8cf80eafdab223",
        size_bytes: 86820,
        upstream_url: "https://updates.solstone.app/assets/speech-nara-sar-ext2/r1/tokens.txt",
        origin_key: "assets/speech-nara-sar-ext2/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-nara-sar-ext2",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "3124cacd0de7722b905f056cf40cfa00aabff92f8b342bc616dc3213e42eec6c",
        size_bytes: 16999,
        upstream_url: "https://updates.solstone.app/assets/speech-nara-sar-ext2/r1/NOTICE.txt",
        origin_key: "assets/speech-nara-sar-ext2/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional Indonesian Perkutut INT8 external-weights speech model pack (`r1`).
    // Flat content-addressed generation members built from
    // `core/distribution/speech-packs/perkutut-0.6b-ext2-r1/recipe.toml`, admitted
    // strictly for qualified desktop targets.
    Artifact {
        unit: "speech-perkutut-0.6b-ext2",
        version: "r1",
        filename: "encoder.weights",
        sha256: "889acfb386d3ac8cc719f3903c81087bafb3acda5b33fa894559d3531c1e9a1c",
        size_bytes: 878346240,
        upstream_url: "https://updates.solstone.app/assets/speech-perkutut-0.6b-ext2/r1/encoder.weights",
        origin_key: "assets/speech-perkutut-0.6b-ext2/r1/encoder.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-perkutut-0.6b-ext2",
        version: "r1",
        filename: "encoder.int8.onnx",
        sha256: "fc488548a2444337c914bdd7d30aafd6e8a544cf79a6ac49f512fadd1a25e05e",
        size_bytes: 3288710,
        upstream_url: "https://updates.solstone.app/assets/speech-perkutut-0.6b-ext2/r1/encoder.int8.onnx",
        origin_key: "assets/speech-perkutut-0.6b-ext2/r1/encoder.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-perkutut-0.6b-ext2",
        version: "r1",
        filename: "decoder.onnx",
        sha256: "b139150ba31268f305048a5a044797d4309f21d6a627b940174468112985bab7",
        size_bytes: 47233744,
        upstream_url: "https://updates.solstone.app/assets/speech-perkutut-0.6b-ext2/r1/decoder.onnx",
        origin_key: "assets/speech-perkutut-0.6b-ext2/r1/decoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-perkutut-0.6b-ext2",
        version: "r1",
        filename: "joiner.onnx",
        sha256: "38530a10fee225c02dd6dd4fb858b357e8b6d5206894e0aff4f7172274ebb196",
        size_bytes: 25286331,
        upstream_url: "https://updates.solstone.app/assets/speech-perkutut-0.6b-ext2/r1/joiner.onnx",
        origin_key: "assets/speech-perkutut-0.6b-ext2/r1/joiner.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-perkutut-0.6b-ext2",
        version: "r1",
        filename: "tokens.txt",
        sha256: "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d",
        size_bytes: 93939,
        upstream_url: "https://updates.solstone.app/assets/speech-perkutut-0.6b-ext2/r1/tokens.txt",
        origin_key: "assets/speech-perkutut-0.6b-ext2/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-perkutut-0.6b-ext2",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "a70ce45e307bf02b87786dcce3e8ae3bd7032fdd80a3c005c83db04d778e26b0",
        size_bytes: 2759,
        upstream_url: "https://updates.solstone.app/assets/speech-perkutut-0.6b-ext2/r1/NOTICE.txt",
        origin_key: "assets/speech-perkutut-0.6b-ext2/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional Japanese Haas INT8 external-weights speech model pack (`r1`).
    // Flat content-addressed generation members built from
    // `core/distribution/speech-packs/ja-haas-r1/recipe.toml`, admitted
    // strictly for qualified desktop targets.
    Artifact {
        unit: "speech-ja-haas",
        version: "r1",
        filename: "encoder.weights",
        sha256: "a9a3c43c6d4a730bb46779774110aa142f9bc6bc7266dbe6c573d1146b6ebac7",
        size_bytes: 651853824,
        upstream_url: "https://updates.solstone.app/assets/speech-ja-haas/r1/encoder.weights",
        origin_key: "assets/speech-ja-haas/r1/encoder.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ja-haas",
        version: "r1",
        filename: "encoder.int8.onnx",
        sha256: "d4a50ac9dd5bdbf2e77e52ce6e3e79525c3222bc87c34bf64640c9bfd099fdad",
        size_bytes: 3237878,
        upstream_url: "https://updates.solstone.app/assets/speech-ja-haas/r1/encoder.int8.onnx",
        origin_key: "assets/speech-ja-haas/r1/encoder.int8.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ja-haas",
        version: "r1",
        filename: "decoder.onnx",
        sha256: "e1c540f15878287724500e91ae0ac26ee0f0162004b93a877409c6489f42b35b",
        size_bytes: 15788473,
        upstream_url: "https://updates.solstone.app/assets/speech-ja-haas/r1/decoder.onnx",
        origin_key: "assets/speech-ja-haas/r1/decoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ja-haas",
        version: "r1",
        filename: "joiner.onnx",
        sha256: "15cec32313a957ae46388e4b81af23f23034e0fbd55075182b69433497633514",
        size_bytes: 12337456,
        upstream_url: "https://updates.solstone.app/assets/speech-ja-haas/r1/joiner.onnx",
        origin_key: "assets/speech-ja-haas/r1/joiner.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ja-haas",
        version: "r1",
        filename: "tokens.txt",
        sha256: "7f06fda102527fb16346928553fd3360824c46dbf3d5af54f1196df3a6cdabba",
        size_bytes: 166415,
        upstream_url: "https://updates.solstone.app/assets/speech-ja-haas/r1/tokens.txt",
        origin_key: "assets/speech-ja-haas/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ja-haas",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "fd2678edda3f43dd9aeb2ff6727fd302dc2ca042fbc8944ff3b0cc9619703006",
        size_bytes: 14360,
        upstream_url: "https://updates.solstone.app/assets/speech-ja-haas/r1/NOTICE.txt",
        origin_key: "assets/speech-ja-haas/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional native `solstone-speech-worker` runtime archives (`speech-worker-v2`).
    // Keyed by immutable archive SHA-256 so later signed rebuilds keep SPCH v1 and
    // coexist with older pins (`speech-worker-v1` remains intact on origin for rollback).
    // All five qualified desktop targets are admitted; mobile targets remain excluded.
    Artifact {
        unit: "speech-worker",
        version: "38eccc29c5b0c91f6b276e113b3ec8d2c0499d0ebba9519be9f65363fa641b76",
        filename: "speech-worker-v2-linux-x86_64.tar.zst",
        sha256: "38eccc29c5b0c91f6b276e113b3ec8d2c0499d0ebba9519be9f65363fa641b76",
        size_bytes: 10863882,
        upstream_url: "https://updates.solstone.app/assets/speech-worker/38eccc29c5b0c91f6b276e113b3ec8d2c0499d0ebba9519be9f65363fa641b76/speech-worker-v2-linux-x86_64.tar.zst",
        origin_key: "assets/speech-worker/38eccc29c5b0c91f6b276e113b3ec8d2c0499d0ebba9519be9f65363fa641b76/speech-worker-v2-linux-x86_64.tar.zst",
        artifact_key: Some("linux-x86_64"),
        platform: Some(Platform::LinuxX64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker",
        version: "703aa090df98f69d7e0877f6e24d29189053ce68d6bb09f94fe5801608aa8ddf",
        filename: "speech-worker-v2-linux-aarch64.tar.zst",
        sha256: "703aa090df98f69d7e0877f6e24d29189053ce68d6bb09f94fe5801608aa8ddf",
        size_bytes: 9856919,
        upstream_url: "https://updates.solstone.app/assets/speech-worker/703aa090df98f69d7e0877f6e24d29189053ce68d6bb09f94fe5801608aa8ddf/speech-worker-v2-linux-aarch64.tar.zst",
        origin_key: "assets/speech-worker/703aa090df98f69d7e0877f6e24d29189053ce68d6bb09f94fe5801608aa8ddf/speech-worker-v2-linux-aarch64.tar.zst",
        artifact_key: Some("linux-aarch64"),
        platform: Some(Platform::LinuxArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker",
        version: "adc6e4612e37c6614c14a02b0312c81f012bb8c56a7948a07a9e648dfb31f709",
        filename: "speech-worker-v2-macos-arm64.tar.zst",
        sha256: "adc6e4612e37c6614c14a02b0312c81f012bb8c56a7948a07a9e648dfb31f709",
        size_bytes: 7338619,
        upstream_url: "https://updates.solstone.app/assets/speech-worker/adc6e4612e37c6614c14a02b0312c81f012bb8c56a7948a07a9e648dfb31f709/speech-worker-v2-macos-arm64.tar.zst",
        origin_key: "assets/speech-worker/adc6e4612e37c6614c14a02b0312c81f012bb8c56a7948a07a9e648dfb31f709/speech-worker-v2-macos-arm64.tar.zst",
        artifact_key: Some("macos-arm64"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker",
        version: "a06ec1684aa80d13626628ff85af259808830f3ca6ad1542a818018e2ffb69d4",
        filename: "speech-worker-v2-windows-x86_64.zip",
        sha256: "a06ec1684aa80d13626628ff85af259808830f3ca6ad1542a818018e2ffb69d4",
        size_bytes: 4980168,
        upstream_url: "https://updates.solstone.app/assets/speech-worker/a06ec1684aa80d13626628ff85af259808830f3ca6ad1542a818018e2ffb69d4/speech-worker-v2-windows-x86_64.zip",
        origin_key: "assets/speech-worker/a06ec1684aa80d13626628ff85af259808830f3ca6ad1542a818018e2ffb69d4/speech-worker-v2-windows-x86_64.zip",
        artifact_key: Some("windows-x86_64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker",
        version: "b2c284293fb4c4f29b81f97d37d0bb72924927889cf579549392d3147cf46580",
        filename: "speech-worker-v2-windows-aarch64.zip",
        sha256: "b2c284293fb4c4f29b81f97d37d0bb72924927889cf579549392d3147cf46580",
        size_bytes: 4938674,
        upstream_url: "https://updates.solstone.app/assets/speech-worker/b2c284293fb4c4f29b81f97d37d0bb72924927889cf579549392d3147cf46580/speech-worker-v2-windows-aarch64.zip",
        origin_key: "assets/speech-worker/b2c284293fb4c4f29b81f97d37d0bb72924927889cf579549392d3147cf46580/speech-worker-v2-windows-aarch64.zip",
        artifact_key: Some("windows-aarch64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ko-nano-ext",
        version: "r1",
        filename: "encoder.onnx",
        sha256: "437c6ba204c81ebe835f00068abdcb8923339e5587f9eef00f529cba8795caa4",
        size_bytes: 7529384,
        upstream_url: "https://updates.solstone.app/assets/speech-ko-nano-ext/r1/encoder.onnx",
        origin_key: "assets/speech-ko-nano-ext/r1/encoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ko-nano-ext",
        version: "r1",
        filename: "decoder.onnx",
        sha256: "a3b91754c919559b0c961073636b7a910b9c06f0a5c1dd0c26af9f869665c9ba",
        size_bytes: 708678,
        upstream_url: "https://updates.solstone.app/assets/speech-ko-nano-ext/r1/decoder.onnx",
        origin_key: "assets/speech-ko-nano-ext/r1/decoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ko-nano-ext",
        version: "r1",
        filename: "model.weights",
        sha256: "98335e2e6039e376c54d62128a52436b141274b10fa3f8433a3c42efb5393c5f",
        size_bytes: 999522304,
        upstream_url: "https://updates.solstone.app/assets/speech-ko-nano-ext/r1/model.weights",
        origin_key: "assets/speech-ko-nano-ext/r1/model.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ko-nano-ext",
        version: "r1",
        filename: "tokens.txt",
        sha256: "21ab6cd6f8e45f78021764f2e904e66434ff3a82508463a7f0a218eada320899",
        size_bytes: 207432,
        upstream_url: "https://updates.solstone.app/assets/speech-ko-nano-ext/r1/tokens.txt",
        origin_key: "assets/speech-ko-nano-ext/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ko-nano-ext",
        version: "r1",
        filename: "alignment.json",
        sha256: "f8cc0473d6eddf38289a2084c3a12bbf211911ff95819fe5f3ee43c113bb1587",
        size_bytes: 1639617,
        upstream_url: "https://updates.solstone.app/assets/speech-ko-nano-ext/r1/alignment.json",
        origin_key: "assets/speech-ko-nano-ext/r1/alignment.json",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-ko-nano-ext",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "fc402915789de32a4f00cecec4b49043994a9ab60f0c8f70df20d65ac9c04599",
        size_bytes: 13014,
        upstream_url: "https://updates.solstone.app/assets/speech-ko-nano-ext/r1/NOTICE.txt",
        origin_key: "assets/speech-ko-nano-ext/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional Vietnamese pack (`r1`): the Korean pack's model files with the two
    // language labels in tokens.txt exchanged, from
    // `core/distribution/speech-packs/vi-nano-ext-r1/recipe.toml`.
    Artifact {
        unit: "speech-vi-nano-ext",
        version: "r1",
        filename: "encoder.onnx",
        sha256: "437c6ba204c81ebe835f00068abdcb8923339e5587f9eef00f529cba8795caa4",
        size_bytes: 7529384,
        upstream_url: "https://updates.solstone.app/assets/speech-vi-nano-ext/r1/encoder.onnx",
        origin_key: "assets/speech-vi-nano-ext/r1/encoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-vi-nano-ext",
        version: "r1",
        filename: "decoder.onnx",
        sha256: "a3b91754c919559b0c961073636b7a910b9c06f0a5c1dd0c26af9f869665c9ba",
        size_bytes: 708678,
        upstream_url: "https://updates.solstone.app/assets/speech-vi-nano-ext/r1/decoder.onnx",
        origin_key: "assets/speech-vi-nano-ext/r1/decoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-vi-nano-ext",
        version: "r1",
        filename: "model.weights",
        sha256: "98335e2e6039e376c54d62128a52436b141274b10fa3f8433a3c42efb5393c5f",
        size_bytes: 999522304,
        upstream_url: "https://updates.solstone.app/assets/speech-vi-nano-ext/r1/model.weights",
        origin_key: "assets/speech-vi-nano-ext/r1/model.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-vi-nano-ext",
        version: "r1",
        filename: "tokens.txt",
        sha256: "3e321387c9f0de513e1d46d4e43812c42ddb888ccff9f4ea9bd375bb2a5565d0",
        size_bytes: 207432,
        upstream_url: "https://updates.solstone.app/assets/speech-vi-nano-ext/r1/tokens.txt",
        origin_key: "assets/speech-vi-nano-ext/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-vi-nano-ext",
        version: "r1",
        filename: "alignment.json",
        sha256: "f8cc0473d6eddf38289a2084c3a12bbf211911ff95819fe5f3ee43c113bb1587",
        size_bytes: 1639617,
        upstream_url: "https://updates.solstone.app/assets/speech-vi-nano-ext/r1/alignment.json",
        origin_key: "assets/speech-vi-nano-ext/r1/alignment.json",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-vi-nano-ext",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "d22b5744594582e38eb010bafbbe522e4ba0fedda7ab09a915938e5ce33ab0a7",
        size_bytes: 13181,
        upstream_url: "https://updates.solstone.app/assets/speech-vi-nano-ext/r1/NOTICE.txt",
        origin_key: "assets/speech-vi-nano-ext/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional Cohere Transcribe 2 Nano pack (`r1`), one model for all of its languages: the
    // Korean pack's model files, unchanged, from
    // `core/distribution/speech-packs/cohere-nano-ext-r1/recipe.toml`.
    Artifact {
        unit: "speech-cohere-nano-ext",
        version: "r1",
        filename: "encoder.onnx",
        sha256: "437c6ba204c81ebe835f00068abdcb8923339e5587f9eef00f529cba8795caa4",
        size_bytes: 7529384,
        upstream_url: "https://updates.solstone.app/assets/speech-cohere-nano-ext/r1/encoder.onnx",
        origin_key: "assets/speech-cohere-nano-ext/r1/encoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-cohere-nano-ext",
        version: "r1",
        filename: "decoder.onnx",
        sha256: "a3b91754c919559b0c961073636b7a910b9c06f0a5c1dd0c26af9f869665c9ba",
        size_bytes: 708678,
        upstream_url: "https://updates.solstone.app/assets/speech-cohere-nano-ext/r1/decoder.onnx",
        origin_key: "assets/speech-cohere-nano-ext/r1/decoder.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-cohere-nano-ext",
        version: "r1",
        filename: "model.weights",
        sha256: "98335e2e6039e376c54d62128a52436b141274b10fa3f8433a3c42efb5393c5f",
        size_bytes: 999522304,
        upstream_url: "https://updates.solstone.app/assets/speech-cohere-nano-ext/r1/model.weights",
        origin_key: "assets/speech-cohere-nano-ext/r1/model.weights",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-cohere-nano-ext",
        version: "r1",
        filename: "tokens.txt",
        sha256: "21ab6cd6f8e45f78021764f2e904e66434ff3a82508463a7f0a218eada320899",
        size_bytes: 207432,
        upstream_url: "https://updates.solstone.app/assets/speech-cohere-nano-ext/r1/tokens.txt",
        origin_key: "assets/speech-cohere-nano-ext/r1/tokens.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-cohere-nano-ext",
        version: "r1",
        filename: "alignment.json",
        sha256: "f8cc0473d6eddf38289a2084c3a12bbf211911ff95819fe5f3ee43c113bb1587",
        size_bytes: 1639617,
        upstream_url: "https://updates.solstone.app/assets/speech-cohere-nano-ext/r1/alignment.json",
        origin_key: "assets/speech-cohere-nano-ext/r1/alignment.json",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-cohere-nano-ext",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "67e8d45ff1851a205640bebb6be6dec7a751cc70fa38e3e9bb29ac489679c200",
        size_bytes: 12992,
        upstream_url: "https://updates.solstone.app/assets/speech-cohere-nano-ext/r1/NOTICE.txt",
        origin_key: "assets/speech-cohere-nano-ext/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker-ko",
        version: "285b4472e0144f00700f62f23dc803bb696a900d4212d59dd511f6e53039245e",
        filename: "speech-worker-v4-linux-x86_64.tar.zst",
        sha256: "285b4472e0144f00700f62f23dc803bb696a900d4212d59dd511f6e53039245e",
        size_bytes: 12786074,
        upstream_url: "https://updates.solstone.app/assets/speech-worker-ko/285b4472e0144f00700f62f23dc803bb696a900d4212d59dd511f6e53039245e/speech-worker-v4-linux-x86_64.tar.zst",
        origin_key: "assets/speech-worker-ko/285b4472e0144f00700f62f23dc803bb696a900d4212d59dd511f6e53039245e/speech-worker-v4-linux-x86_64.tar.zst",
        artifact_key: Some("linux-x86_64"),
        platform: Some(Platform::LinuxX64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker-ko",
        version: "5ef5cca27a3bc715cfc87cfc6ea782d31fd67b5fa8538b3981a97d9fe557f9a2",
        filename: "speech-worker-v4-linux-aarch64.tar.zst",
        sha256: "5ef5cca27a3bc715cfc87cfc6ea782d31fd67b5fa8538b3981a97d9fe557f9a2",
        size_bytes: 10869524,
        upstream_url: "https://updates.solstone.app/assets/speech-worker-ko/5ef5cca27a3bc715cfc87cfc6ea782d31fd67b5fa8538b3981a97d9fe557f9a2/speech-worker-v4-linux-aarch64.tar.zst",
        origin_key: "assets/speech-worker-ko/5ef5cca27a3bc715cfc87cfc6ea782d31fd67b5fa8538b3981a97d9fe557f9a2/speech-worker-v4-linux-aarch64.tar.zst",
        artifact_key: Some("linux-aarch64"),
        platform: Some(Platform::LinuxArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker-ko",
        version: "66cc3415b0273fb1e9dd84ea22f2094a7eeb6fe839328ee85c40c4a53427524b",
        filename: "speech-worker-v3-macos-arm64.tar.zst",
        sha256: "66cc3415b0273fb1e9dd84ea22f2094a7eeb6fe839328ee85c40c4a53427524b",
        size_bytes: 8213234,
        upstream_url: "https://updates.solstone.app/assets/speech-worker-ko/66cc3415b0273fb1e9dd84ea22f2094a7eeb6fe839328ee85c40c4a53427524b/speech-worker-v3-macos-arm64.tar.zst",
        origin_key: "assets/speech-worker-ko/66cc3415b0273fb1e9dd84ea22f2094a7eeb6fe839328ee85c40c4a53427524b/speech-worker-v3-macos-arm64.tar.zst",
        artifact_key: Some("macos-arm64"),
        platform: Some(Platform::MacosArm64),
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker-ko",
        version: "eef117fd0a90b096199355dc2ef4a576cad7b9cbde1463a976a975dabe8e9a88",
        filename: "speech-worker-v4-windows-x86_64.zip",
        sha256: "eef117fd0a90b096199355dc2ef4a576cad7b9cbde1463a976a975dabe8e9a88",
        size_bytes: 5399105,
        upstream_url: "https://updates.solstone.app/assets/speech-worker-ko/eef117fd0a90b096199355dc2ef4a576cad7b9cbde1463a976a975dabe8e9a88/speech-worker-v4-windows-x86_64.zip",
        origin_key: "assets/speech-worker-ko/eef117fd0a90b096199355dc2ef4a576cad7b9cbde1463a976a975dabe8e9a88/speech-worker-v4-windows-x86_64.zip",
        artifact_key: Some("windows-x86_64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "speech-worker-ko",
        version: "2e4ca2e9b12a29418c8c1e98d2211e04b12f8754952d0ff75850874de0eca30b",
        filename: "speech-worker-v4-windows-aarch64.zip",
        sha256: "2e4ca2e9b12a29418c8c1e98d2211e04b12f8754952d0ff75850874de0eca30b",
        size_bytes: 5332816,
        upstream_url: "https://updates.solstone.app/assets/speech-worker-ko/2e4ca2e9b12a29418c8c1e98d2211e04b12f8754952d0ff75850874de0eca30b/speech-worker-v4-windows-aarch64.zip",
        origin_key: "assets/speech-worker-ko/2e4ca2e9b12a29418c8c1e98d2211e04b12f8754952d0ff75850874de0eca30b/speech-worker-v4-windows-aarch64.zip",
        artifact_key: Some("windows-aarch64"),
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    // Optional on-demand regional CPU recognizer packs (`r1`).
    // Flat content-addressed generation members declared in `core/screen-ocr-helper/packs.toml`,
    // admitted strictly for desktop targets (mobile targets remain excluded).
    Artifact {
        unit: "ocr-ppocrv5-devanagari",
        version: "r1",
        filename: "recognizer.onnx",
        sha256: "cb789212ce96c69d3e74728ae4309d179281d68cb3945d0616b67cafab41c986",
        size_bytes: 7912311,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx",
        origin_key: "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-devanagari",
        version: "r1",
        filename: "dictionary.txt",
        sha256: "09c7440bfc5477e5c41052304b6b185aff8c4a5e8b2b4c23c1c706f6fe1ee9fc",
        size_bytes: 1943,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-devanagari/r1/dictionary.txt",
        origin_key: "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-devanagari",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "5721c7c0eeb42e4c376233527ae567887b4655c71d9fdf44fd84106417c0146c",
        size_bytes: 842,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt",
        origin_key: "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-devanagari",
        version: "r1",
        filename: "Apache-2.0.txt",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        size_bytes: 11358,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt",
        origin_key: "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-te",
        version: "r1",
        filename: "recognizer.onnx",
        sha256: "8238bfc46d4cffe720ed6706e3842802467343497428693ff2bfb4e6b3caa36b",
        size_bytes: 7898759,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-te/r1/recognizer.onnx",
        origin_key: "assets/ocr-ppocrv5-te/r1/recognizer.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-te",
        version: "r1",
        filename: "dictionary.txt",
        sha256: "42f83f5d3fdb50778e4fa5b66c58d99a59ab7792151c5e74f34b8ffd7b61c9d6",
        size_bytes: 1831,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-te/r1/dictionary.txt",
        origin_key: "assets/ocr-ppocrv5-te/r1/dictionary.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-te",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "d51fe2241a9283e783eea2cab46a86986652a08ab4dd7966f8442a5bf445df02",
        size_bytes: 822,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-te/r1/NOTICE.txt",
        origin_key: "assets/ocr-ppocrv5-te/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-te",
        version: "r1",
        filename: "Apache-2.0.txt",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        size_bytes: 11358,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-te/r1/Apache-2.0.txt",
        origin_key: "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-th",
        version: "r1",
        filename: "recognizer.onnx",
        sha256: "27618be66018f8598ac0a526a593f9f1cebf794e7eded93428e8fb016e537f5f",
        size_bytes: 7891015,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-th/r1/recognizer.onnx",
        origin_key: "assets/ocr-ppocrv5-th/r1/recognizer.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-th",
        version: "r1",
        filename: "dictionary.txt",
        sha256: "57f5406f94bb6688fb7077f7be65f08bbd71cecf48c01ea26c522cb5c4836b7a",
        size_bytes: 1767,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-th/r1/dictionary.txt",
        origin_key: "assets/ocr-ppocrv5-th/r1/dictionary.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-th",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "e5e63986c8fc46792231f715add76216349528562561574e794658bd1ac72ef5",
        size_bytes: 820,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-th/r1/NOTICE.txt",
        origin_key: "assets/ocr-ppocrv5-th/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-th",
        version: "r1",
        filename: "Apache-2.0.txt",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        size_bytes: 11358,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-th/r1/Apache-2.0.txt",
        origin_key: "assets/ocr-ppocrv5-th/r1/Apache-2.0.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-burmese",
        version: "r1",
        filename: "recognizer.onnx",
        sha256: "bd4acd7e759799003a2c26955e28d4ab1a7e12e0e4426cfc85e181cd904a12c8",
        size_bytes: 2280294,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-burmese/r1/recognizer.onnx",
        origin_key: "assets/ocr-solstone-burmese/r1/recognizer.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-burmese",
        version: "r1",
        filename: "dictionary.txt",
        sha256: "04d29c9a7735b116ee0a6f7aaee08f5512581c8528e0c922e6586bdf3911cb4a",
        size_bytes: 549,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-burmese/r1/dictionary.txt",
        origin_key: "assets/ocr-solstone-burmese/r1/dictionary.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-burmese",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "4690e9b79317f98c529cc0cd45094d0a2419b1f69b8e9399c5a805b670a3aa6d",
        size_bytes: 757,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-burmese/r1/NOTICE.txt",
        origin_key: "assets/ocr-solstone-burmese/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-burmese",
        version: "r1",
        filename: "Apache-2.0.txt",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        size_bytes: 11358,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-burmese/r1/Apache-2.0.txt",
        origin_key: "assets/ocr-solstone-burmese/r1/Apache-2.0.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-vietnamese",
        version: "r1",
        filename: "recognizer.onnx",
        sha256: "9b6f27f4e6ead1fa266c43dbb20a375dc02deb1870c2fc4e1dc570bb6eaee530",
        size_bytes: 2311722,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-vietnamese/r1/recognizer.onnx",
        origin_key: "assets/ocr-solstone-vietnamese/r1/recognizer.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-vietnamese",
        version: "r1",
        filename: "dictionary.txt",
        sha256: "57722435e07e3b48dede6753fe982ece6520431f29864afb5b02b2b88f667fe8",
        size_bytes: 852,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-vietnamese/r1/dictionary.txt",
        origin_key: "assets/ocr-solstone-vietnamese/r1/dictionary.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-vietnamese",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "75fb401481ff4b7556672283f35794c8d23e323484dea8b7db1227cd844a1f30",
        size_bytes: 808,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-vietnamese/r1/NOTICE.txt",
        origin_key: "assets/ocr-solstone-vietnamese/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-solstone-vietnamese",
        version: "r1",
        filename: "Apache-2.0.txt",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        size_bytes: 11358,
        upstream_url: "https://updates.solstone.app/assets/ocr-solstone-vietnamese/r1/Apache-2.0.txt",
        origin_key: "assets/ocr-solstone-vietnamese/r1/Apache-2.0.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-korean",
        version: "r1",
        filename: "recognizer.onnx",
        sha256: "92f0b7785e64fc9090106a241cf4c1eb97472824558272751b88a2a4476d3a08",
        size_bytes: 13418787,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-korean/r1/recognizer.onnx",
        origin_key: "assets/ocr-ppocrv5-korean/r1/recognizer.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-korean",
        version: "r1",
        filename: "dictionary.txt",
        sha256: "a88071c68c01707489baa79ebe0405b7beb5cca229f4fc94cc3ef992328802d7",
        size_bytes: 47451,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-korean/r1/dictionary.txt",
        origin_key: "assets/ocr-ppocrv5-korean/r1/dictionary.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-korean",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "fd74cc780a33cd0ed8b7d10655238f5be79a67ffc06da7612331b1c4df21be47",
        size_bytes: 833,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-korean/r1/NOTICE.txt",
        origin_key: "assets/ocr-ppocrv5-korean/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv5-korean",
        version: "r1",
        filename: "Apache-2.0.txt",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        size_bytes: 11358,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt",
        origin_key: "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv6-japanese",
        version: "r1",
        filename: "recognizer.onnx",
        sha256: "5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634",
        size_bytes: 21159378,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv6-japanese/r1/recognizer.onnx",
        origin_key: "assets/ocr-ppocrv6-japanese/r1/recognizer.onnx",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv6-japanese",
        version: "r1",
        filename: "dictionary.txt",
        sha256: "b5f2bfe2bdd9448429e3e82b51c789775d9b42f2403d082b00662eb77e401c5d",
        size_bytes: 74947,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv6-japanese/r1/dictionary.txt",
        origin_key: "assets/ocr-ppocrv6-japanese/r1/dictionary.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv6-japanese",
        version: "r1",
        filename: "NOTICE.txt",
        sha256: "4c1cedb3ec31184bd5f1a8881cea5bc719559b20b9fea2260c24938546c787f3",
        size_bytes: 818,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv6-japanese/r1/NOTICE.txt",
        origin_key: "assets/ocr-ppocrv6-japanese/r1/NOTICE.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
    Artifact {
        unit: "ocr-ppocrv6-japanese",
        version: "r1",
        filename: "Apache-2.0.txt",
        sha256: "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
        size_bytes: 11358,
        upstream_url: "https://updates.solstone.app/assets/ocr-ppocrv6-japanese/r1/Apache-2.0.txt",
        origin_key: "assets/ocr-ppocrv6-japanese/r1/Apache-2.0.txt",
        artifact_key: None,
        platform: None,
        backend: None,
        extracted_binary_sha256: None,
    },
];

static VALIDATED: LazyLock<()> = LazyLock::new(|| {
    for artifact in ARTIFACTS {
        if let Err(error) = check_version(artifact.version) {
            panic!(
                "invalid asset version for {}/{}: {error}",
                artifact.unit, artifact.filename
            );
        }
    }
});

static PRODUCTION_CATALOG: LazyLock<Vec<Artifact>> = LazyLock::new(|| filter_artifacts(ARTIFACTS));

fn filter_artifacts(artifacts: &[Artifact]) -> Vec<Artifact> {
    artifacts
        .iter()
        .filter(|&artifact| artifact.unit != "mlx-snapshot")
        .cloned()
        .collect()
}

#[cfg(test)]
fn override_inventory() -> Option<&'static [Artifact]> {
    tests::current_inventory_override()
}

#[cfg(not(test))]
fn override_inventory() -> Option<&'static [Artifact]> {
    None
}

fn inventory() -> &'static [Artifact] {
    override_inventory().unwrap_or(ARTIFACTS)
}

#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn inventory_for_tests() -> &'static [Artifact] {
    ARTIFACTS
}

fn shipped_view(inventory: &'static [Artifact]) -> &'static [Artifact] {
    if std::ptr::eq(inventory, ARTIFACTS) {
        &PRODUCTION_CATALOG
    } else {
        Box::leak(filter_artifacts(inventory).into_boxed_slice())
    }
}

pub fn catalog() -> &'static [Artifact] {
    LazyLock::force(&VALIDATED);
    shipped_view(inventory())
}

pub fn resolve(
    unit: &str,
    platform: Option<Platform>,
    backend: Option<Backend>,
) -> Vec<&'static Artifact> {
    catalog()
        .iter()
        .filter(|artifact| {
            artifact.unit == unit && artifact.platform == platform && artifact.backend == backend
        })
        .collect()
}

pub fn assets_json() -> String {
    serde_json::to_string(catalog()).expect("static artifact catalog serializes")
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeSet;

    use super::*;

    thread_local! {
        static INVENTORY_OVERRIDE: Cell<Option<&'static [Artifact]>> = const { Cell::new(None) };
    }

    /// The payload ships the helper `build.py` builds: a version bump there
    /// without new rows here (or the reverse) ships a helper nobody qualified.
    #[test]
    fn restic_erase_rows_are_the_build_version() {
        let build = include_str!("../../../distribution/restic-erase/build.py");
        let version = build
            .lines()
            .find_map(|line| line.strip_prefix("VERSION = \""))
            .and_then(|rest| rest.strip_suffix('"'))
            .expect("build.py names its VERSION");
        let rows: Vec<_> = catalog()
            .iter()
            .filter(|a| a.unit == "restic-erase")
            .collect();
        assert!(!rows.is_empty());
        for row in rows {
            assert_eq!(row.version, version, "{}", row.filename);
            assert!(row.filename.contains(version), "{}", row.filename);
        }
    }

    /// The payload ships the Linux `libparakeet.so` archives `build.py` builds.
    #[test]
    fn parakeet_lib_rows_are_the_build_version() {
        let build = include_str!("../../../distribution/parakeet-lib/build.py");
        let version = build
            .lines()
            .find_map(|line| line.strip_prefix("CATALOG_VERSION = \""))
            .and_then(|rest| rest.strip_suffix('"'))
            .expect("build.py names its CATALOG_VERSION");
        let rows: Vec<_> = catalog()
            .iter()
            .filter(|a| a.unit == "parakeet-lib")
            .collect();
        assert_eq!(rows.len(), 4);
        for row in rows {
            assert_eq!(row.version, version, "{}", row.filename);
            assert!(row.filename.contains(version), "{}", row.filename);
            assert_eq!(row.extracted_binary_sha256, None, "{}", row.filename);
        }
    }

    /// Parse bound `(filename, origin_key, size_bytes, sha256)` tuples from a
    /// committed speech-pack `recipe.toml` without adding test-only crate deps.
    fn parse_recipe_members(recipe: &str) -> BTreeSet<(String, String, u64, String)> {
        let mut members = BTreeSet::new();
        for block in recipe.split("[[members]]").skip(1) {
            let mut filename = None;
            let mut origin_key = None;
            let mut size_bytes = None;
            let mut sha256 = None;
            for raw_line in block.lines() {
                let line = raw_line.trim();
                if line.starts_with("[[") || line.starts_with('[') {
                    break;
                }
                if let Some(rest) = line.strip_prefix("filename = \"") {
                    filename = rest.strip_suffix('"').map(str::to_owned);
                } else if let Some(rest) = line.strip_prefix("origin_key = \"") {
                    origin_key = rest.strip_suffix('"').map(str::to_owned);
                } else if let Some(rest) = line.strip_prefix("size_bytes = ") {
                    size_bytes = rest.trim().parse::<u64>().ok();
                } else if let Some(rest) = line.strip_prefix("sha256 = \"") {
                    sha256 = rest.strip_suffix('"').map(str::to_owned);
                }
            }
            let tuple = (
                filename.expect("member filename"),
                origin_key.expect("member origin_key"),
                size_bytes.expect("member size_bytes"),
                sha256.expect("member sha256"),
            );
            assert!(
                members.insert(tuple),
                "duplicate [[members]] entry in recipe.toml"
            );
        }
        members
    }

    /// Optional speech pack and speech-worker catalog rows stay pinned to all
    /// five committed pack recipes (bound per-member tuples) and to archive-digest
    /// immutable `speech-worker-v2` helper keys for qualified desktop targets only.
    #[test]
    fn speech_pack_rows_match_recipe_and_exclude_unqualified_targets() {
        let packs: [(&str, usize, &str); 9] = [
            (
                "speech-indic-600m-ext2",
                5,
                include_str!("../../../distribution/speech-packs/indic-600m-ext2-r1/recipe.toml"),
            ),
            (
                "speech-x-asr-zh-en-ext2",
                6,
                include_str!("../../../distribution/speech-packs/x-asr-zh-en-ext2-r1/recipe.toml"),
            ),
            (
                "speech-pathumma-0.6b-ext2",
                6,
                include_str!(
                    "../../../distribution/speech-packs/pathumma-0.6b-ext2-r1/recipe.toml"
                ),
            ),
            (
                "speech-nara-sar-ext2",
                4,
                include_str!("../../../distribution/speech-packs/nara-sar-ext2-r1/recipe.toml"),
            ),
            (
                "speech-perkutut-0.6b-ext2",
                6,
                include_str!(
                    "../../../distribution/speech-packs/perkutut-0.6b-ext2-r1/recipe.toml"
                ),
            ),
            (
                "speech-cohere-nano-ext",
                6,
                include_str!("../../../distribution/speech-packs/cohere-nano-ext-r1/recipe.toml"),
            ),
            (
                "speech-ko-nano-ext",
                6,
                include_str!("../../../distribution/speech-packs/ko-nano-ext-r1/recipe.toml"),
            ),
            (
                "speech-vi-nano-ext",
                6,
                include_str!("../../../distribution/speech-packs/vi-nano-ext-r1/recipe.toml"),
            ),
            (
                "speech-ja-haas",
                6,
                include_str!("../../../distribution/speech-packs/ja-haas-r1/recipe.toml"),
            ),
        ];
        for (unit, expected_len, recipe) in packs {
            let recipe_members = parse_recipe_members(recipe);
            assert_eq!(
                recipe_members.len(),
                expected_len,
                "{unit} recipe member count"
            );
            let pack_rows: Vec<_> = catalog().iter().filter(|a| a.unit == unit).collect();
            assert_eq!(pack_rows.len(), expected_len, "{unit} catalog row count");
            let mut catalog_members = BTreeSet::new();
            for row in &pack_rows {
                assert_eq!(row.version, "r1", "{unit}/{}", row.filename);
                assert_eq!(
                    row.upstream_url,
                    format!("https://updates.solstone.app/{}", row.origin_key),
                    "{unit}/{}",
                    row.filename
                );
                assert_eq!(row.artifact_key, None, "{unit}/{}", row.filename);
                assert_eq!(row.platform, None, "{unit}/{}", row.filename);
                assert!(
                    catalog_members.insert((
                        row.filename.to_owned(),
                        row.origin_key.to_owned(),
                        row.size_bytes,
                        row.sha256.to_owned(),
                    )),
                    "duplicate catalog row in {unit}"
                );
            }
            assert_eq!(
                catalog_members, recipe_members,
                "{unit} catalog rows must match bound recipe [[members]] tuples verbatim"
            );
        }

        let worker_rows: Vec<_> = catalog()
            .iter()
            .filter(|a| a.unit == "speech-worker")
            .collect();
        let keys: BTreeSet<_> = worker_rows.iter().filter_map(|a| a.artifact_key).collect();
        assert_eq!(
            keys,
            BTreeSet::from([
                "linux-x86_64",
                "linux-aarch64",
                "macos-arm64",
                "windows-x86_64",
                "windows-aarch64",
            ]),
            "all five qualified desktop helpers must be pinned and mobile targets excluded"
        );
        for row in &worker_rows {
            let key = row.artifact_key.expect("speech-worker artifact_key");
            assert_eq!(
                row.version, row.sha256,
                "speech-worker version must be immutable archive digest for {}",
                row.filename
            );
            assert!(
                row.filename.starts_with("speech-worker-v2-"),
                "speech-worker catalog row must pin v2 archive: {}",
                row.filename
            );
            assert_eq!(
                row.origin_key,
                format!("assets/speech-worker/{}/{}", row.sha256, row.filename),
                "{}",
                row.filename
            );
            assert_eq!(
                row.upstream_url,
                format!("https://updates.solstone.app/{}", row.origin_key),
                "{}",
                row.filename
            );
            let expected_platform = match key {
                "linux-x86_64" => Some(Platform::LinuxX64),
                "linux-aarch64" => Some(Platform::LinuxArm64),
                "macos-arm64" => Some(Platform::MacosArm64),
                "windows-x86_64" | "windows-aarch64" => None,
                other => panic!("unexpected speech-worker artifact_key {other}"),
            };
            assert_eq!(row.platform, expected_platform, "{key}");
        }
    }

    pub(super) fn current_inventory_override() -> Option<&'static [Artifact]> {
        INVENTORY_OVERRIDE.with(|cell| cell.get())
    }

    struct InventoryOverrideGuard {
        previous: Option<&'static [Artifact]>,
    }

    impl Drop for InventoryOverrideGuard {
        fn drop(&mut self) {
            INVENTORY_OVERRIDE.with(|cell| cell.set(self.previous));
        }
    }

    fn with_inventory_override<T>(fixture: &'static [Artifact], f: impl FnOnce() -> T) -> T {
        let previous = INVENTORY_OVERRIDE.with(|cell| cell.replace(Some(fixture)));
        let _guard = InventoryOverrideGuard { previous };
        f()
    }

    static SANDWICH: [Artifact; 3] = [
        Artifact {
            unit: "test-fixture-prefix",
            version: "v0.1.0",
            filename: "test-prefix-fixture.bin",
            sha256: "0000000000000000000000000000000000000000000000000000000000000000",
            size_bytes: 1,
            upstream_url: "https://example.invalid/fixture",
            origin_key: "assets/fixture",
            artifact_key: None,
            platform: None,
            backend: None,
            extracted_binary_sha256: None,
        },
        Artifact {
            unit: "mlx-snapshot",
            version: "v0.1.0",
            filename: "test-mlx-fixture.bin",
            sha256: "0000000000000000000000000000000000000000000000000000000000000000",
            size_bytes: 1,
            upstream_url: "https://example.invalid/fixture",
            origin_key: "assets/fixture",
            artifact_key: None,
            platform: None,
            backend: None,
            extracted_binary_sha256: None,
        },
        Artifact {
            unit: "test-fixture-suffix",
            version: "v0.1.0",
            filename: "test-suffix-fixture.bin",
            sha256: "0000000000000000000000000000000000000000000000000000000000000000",
            size_bytes: 1,
            upstream_url: "https://example.invalid/fixture",
            origin_key: "assets/fixture",
            artifact_key: None,
            platform: None,
            backend: None,
            extracted_binary_sha256: None,
        },
    ];

    #[test]
    fn catalog_includes_non_mlx_rows_on_both_sides_of_mlx_snapshot() {
        with_inventory_override(&SANDWICH, || {
            let rows = catalog();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].unit, "test-fixture-prefix");
            assert_eq!(rows[0].filename, "test-prefix-fixture.bin");
            assert_eq!(rows[1].unit, "test-fixture-suffix");
            assert_eq!(rows[1].filename, "test-suffix-fixture.bin");
            assert!(rows.iter().all(|artifact| artifact.unit != "mlx-snapshot"));
        });
    }

    #[test]
    fn catalog_equals_every_inventory_row_whose_unit_is_not_mlx_snapshot() {
        let expected = ARTIFACTS
            .iter()
            .filter(|artifact| artifact.unit != "mlx-snapshot")
            .cloned()
            .collect::<Vec<_>>();
        let actual = catalog().to_vec();
        assert_eq!(actual, expected);
        assert!(
            actual
                .iter()
                .all(|artifact| artifact.unit != "mlx-snapshot")
        );
    }

    #[test]
    fn resolve_mlx_snapshot_is_empty() {
        assert!(resolve("mlx-snapshot", None, None).is_empty());
        assert!(resolve("mlx-snapshot", Some(Platform::MacosArm64), None).is_empty());
    }

    #[test]
    fn assets_json_emits_no_mlx_snapshot_row() {
        let decoded: Vec<serde_json::Value> = serde_json::from_str(&assets_json()).unwrap();
        assert!(decoded.iter().all(|row| row["unit"] != "mlx-snapshot"));
    }

    /// The Core ML pack's rows are its recipe's members, pinned to one upstream
    /// revision and mirrored file for file.
    #[test]
    fn cohere_nano_coreml_rows_match_the_recipe() {
        const UPSTREAM: &str =
            "https://huggingface.co/FluidInference/cohere-transcribe-2.0-nano-coreml";
        let recipe = parse_recipe_members(include_str!(
            "../../../distribution/speech-packs/cohere-nano-coreml/recipe.toml"
        ));
        let rows: Vec<_> = catalog()
            .iter()
            .filter(|artifact| artifact.unit == "cohere-nano-coreml")
            .collect();
        assert_eq!(rows.len(), 22);
        let mut members = BTreeSet::new();
        for row in &rows {
            assert_eq!(row.version, rows[0].version);
            assert_eq!(row.platform, Some(Platform::MacosArm64));
            assert_eq!((row.artifact_key, row.backend), (None, None));
            assert_eq!(
                row.origin_key,
                format!("assets/{}/{}/{}", row.unit, row.version, row.filename)
            );
            assert_eq!(
                row.upstream_url,
                format!("{UPSTREAM}/resolve/{}/q8/{}", row.version, row.filename)
            );
            assert!(members.insert((
                row.filename.to_owned(),
                row.origin_key.to_owned(),
                row.size_bytes,
                row.sha256.to_owned(),
            )));
        }
        assert_eq!(members, recipe);
        assert_eq!(
            rows.iter().map(|row| row.size_bytes).sum::<u64>(),
            509_944_000
        );
    }

    #[test]
    fn parakeet_coreml_rows_have_the_installer_shape() {
        let rows = catalog()
            .iter()
            .filter(|artifact| artifact.unit == "parakeet-coreml")
            .collect::<Vec<_>>();
        assert!(!rows.is_empty());

        // The invariants are uniqueness and a single shared revision across the
        // unit. ⛔ Not the row count and not the revision itself: both move
        // whenever the model is legitimately repinned.
        let filenames = rows
            .iter()
            .map(|artifact| artifact.filename)
            .collect::<BTreeSet<_>>();
        assert_eq!(filenames.len(), rows.len());
        let revision = rows[0].version;
        for artifact in rows {
            assert_eq!(artifact.version, revision);
            assert_eq!(artifact.platform, Some(Platform::MacosArm64));
            assert_eq!(artifact.artifact_key, None);
            assert_eq!(artifact.backend, None);
            assert_eq!(
                artifact.origin_key,
                format!(
                    "assets/{}/{}/{}",
                    artifact.unit, artifact.version, artifact.filename
                )
            );
        }
    }

    #[test]
    fn selectors_return_complete_file_sets_without_ordering_contracts() {
        let local = resolve("local-model", None, None);
        assert_eq!(local.len(), 2);
        assert_eq!(
            local
                .iter()
                .map(|artifact| artifact.filename)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["Qwen3.5-4B-Q4_K_M.gguf", "mmproj-F16.gguf"])
        );
        assert!(resolve("local-model", Some(Platform::MacosArm64), None).is_empty());
        assert_eq!(
            resolve("llama-server-cuda", Some(Platform::LinuxX64), None).len(),
            1
        );
        assert!(resolve("missing", None, None).is_empty());
    }

    #[test]
    fn versions_reject_each_mutable_or_blank_form() {
        for version in [
            "",
            "   ",
            " v0.1.0",
            "v0.1.0 ",
            "main",
            "LATEST",
            "HEAD",
            "master",
            "develop",
            "development",
            "trunk",
            "default",
            "stable",
            "edge",
            "nightly",
            "canary",
        ] {
            assert!(
                check_version(version).is_err(),
                "{version:?} must be rejected"
            );
        }
    }

    #[test]
    fn immutable_versions_pass_the_denylist() {
        for version in [
            "v0.1.0",
            "b10068",
            "v0.5.0",
            "v0.1.0-solpbc.5",
            "b5e9a4aad6438763c8da16079d77563fbed35c65",
            "e87f176479d0855a907a41277aca2f8ee7a09523",
            "bf0af9f425fa01809cadec671b3cb672709d13e9",
            "aed02740059203c4a87495924f685de3722ae9ce",
            "c3dc0c037df499f5503545247df6618415fca643",
        ] {
            assert_eq!(check_version(version), Ok(()));
        }
    }

    #[test]
    fn json_round_trips_every_row() {
        let decoded: Vec<serde_json::Value> = serde_json::from_str(&assets_json()).unwrap();
        let expected = serde_json::to_value(catalog())
            .unwrap()
            .as_array()
            .unwrap()
            .to_vec();
        assert_eq!(decoded, expected);
    }

    #[test]
    fn origin_keys_follow_the_mirror_convention_with_only_cuda_exception() {
        let exceptions: Vec<_> = catalog()
            .iter()
            .filter(|artifact| artifact.unit == "llama-server-cuda")
            .collect();
        assert_eq!(exceptions.len(), 2);

        for artifact in catalog() {
            if artifact.unit == "llama-server-cuda" {
                continue;
            }
            assert_eq!(
                artifact.origin_key,
                format!(
                    "assets/{}/{}/{}",
                    artifact.unit, artifact.version, artifact.filename
                )
            );
        }

        for artifact in exceptions {
            assert_eq!(
                artifact.origin_key,
                format!(
                    "runtimes/llama-cuda13/{}/{}",
                    artifact.version, artifact.filename
                )
            );
        }
    }

    #[test]
    fn resolve_host_platform_maps_every_supported_spelling() {
        let cases = [
            ("macos", "aarch64", Platform::MacosArm64, "darwin", "arm64"),
            ("macos", "arm64", Platform::MacosArm64, "darwin", "arm64"),
            ("darwin", "aarch64", Platform::MacosArm64, "darwin", "arm64"),
            ("darwin", "arm64", Platform::MacosArm64, "darwin", "arm64"),
            ("linux", "x86_64", Platform::LinuxX64, "linux", "x86_64"),
            ("linux", "amd64", Platform::LinuxX64, "linux", "x86_64"),
            ("linux", "x64", Platform::LinuxX64, "linux", "x86_64"),
            ("linux", "aarch64", Platform::LinuxArm64, "linux", "arm64"),
            ("linux", "arm64", Platform::LinuxArm64, "linux", "arm64"),
        ];
        for (os, arch, platform, canonical_os, canonical_arch) in cases {
            let resolved = resolve_host_platform(os, arch)
                .unwrap_or_else(|error| panic!("{os}/{arch} must resolve: {error}"));
            assert_eq!(resolved, platform, "{os}/{arch}");
            assert_eq!(resolved.canonical_os(), canonical_os, "{os}/{arch}");
            assert_eq!(resolved.canonical_arch(), canonical_arch, "{os}/{arch}");
        }
    }

    #[test]
    fn canonical_host_pair_canonicalizes_and_falls_through() {
        assert_eq!(canonical_host_pair("macos", "aarch64"), ("darwin", "arm64"));
        assert_eq!(canonical_host_pair("linux", "aarch64"), ("linux", "arm64"));
        assert_eq!(canonical_host_pair("linux", "amd64"), ("linux", "x86_64"));
        assert_eq!(
            canonical_host_pair("windows", "x86_64"),
            ("windows", "x86_64")
        );
        assert_eq!(canonical_host_pair("macos", "x86_64"), ("macos", "x86_64"));
    }

    #[test]
    fn resolve_host_platform_rejects_unresolved_hosts() {
        for (os, arch) in [
            ("windows", "x86_64"),
            ("windows", "aarch64"),
            ("macos", "x86_64"),
            ("darwin", "x86_64"),
            ("Linux", "x86_64"),
        ] {
            assert!(
                resolve_host_platform(os, arch).is_err(),
                "{os}/{arch} must stay unresolved"
            );
        }
    }

    #[test]
    fn unsupported_host_display_contains_raw_os_and_arch() {
        let error = resolve_host_platform("windows", "riscv64").expect_err("unresolved");
        let message = error.to_string();
        assert!(message.contains("windows"), "{message}");
        assert!(message.contains("riscv64"), "{message}");
        assert_eq!(error.os, "windows");
        assert_eq!(error.arch, "riscv64");
    }

    #[test]
    fn running_host_resolves_when_the_platform_is_supported() {
        let os = std::env::consts::OS;
        let arch = std::env::consts::ARCH;
        // env::consts is a compile-time constant, so the macOS assertion is
        // structurally unreachable on a linux host; only the linux branch
        // runs here.
        match (os, arch) {
            ("linux", "x86_64" | "aarch64") | ("macos", "aarch64") => {
                assert!(
                    resolve_host_platform(os, arch).is_ok(),
                    "{os}/{arch} must resolve on a supported running host"
                );
            }
            _ => {}
        }
    }
}
