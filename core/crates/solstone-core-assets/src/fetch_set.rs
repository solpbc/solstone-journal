// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-target runtime-fetch set and unit mapping.

use std::cmp::Ordering;
use std::fmt;

use crate::{Artifact, catalog};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeFetch {
    unit: &'static str,
    origin_key: &'static str,
    sha256: &'static str,
    size_bytes: u64,
}

impl RuntimeFetch {
    #[must_use]
    pub fn unit(&self) -> &'static str {
        self.unit
    }

    #[must_use]
    pub fn origin_key(&self) -> &'static str {
        self.origin_key
    }

    #[must_use]
    pub fn sha256(&self) -> &'static str {
        self.sha256
    }

    #[must_use]
    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchSetError {
    UnknownTarget(String),
}

impl fmt::Display for FetchSetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTarget(target) => write!(f, "unknown-target: {target}"),
        }
    }
}

impl std::error::Error for FetchSetError {}

/// Map a catalog or authority unit to its public component ID.
///
/// The only non-identity mapping is `llama-server-vulkan` -> `llama-server`.
#[must_use]
pub fn unit_id(unit: &str) -> Option<&'static str> {
    match unit {
        "llama-server" | "llama-server-vulkan" => Some("llama-server"),
        "local-model"
        | "local-model-mlx"
        | "location-accuracy"
        | "llama-server-cuda"
        | "parakeet-server"
        | "parakeet-lib"
        | "parakeet-model"
        | "parakeet-coreml"
        | "cohere-nano-coreml"
        | "ced-engine"
        | "ced-model"
        | "restic"
        | "restic-erase"
        | "rclone"
        | "nvattest"
        | "speech-indic-600m-ext2"
        | "speech-x-asr-zh-en-ext2"
        | "speech-pathumma-0.6b-ext2"
        | "speech-nara-sar-ext2"
        | "speech-perkutut-0.6b-ext2"
        | "speech-ko-nano-ext"
        | "speech-vi-nano-ext"
        | "speech-ja-haas"
        | "speech-worker"
        | "speech-worker-ko"
        | "ocr-ppocrv5-devanagari"
        | "ocr-ppocrv5-korean"
        | "ocr-ppocrv5-te"
        | "ocr-ppocrv5-th"
        | "ocr-ppocrv6-japanese"
        | "ocr-solstone-burmese"
        | "ocr-solstone-vietnamese" => Some(match unit {
            "local-model" => "local-model",
            "local-model-mlx" => "local-model-mlx",
            "location-accuracy" => "location-accuracy",
            "llama-server-cuda" => "llama-server-cuda",
            "parakeet-server" => "parakeet-server",
            "parakeet-lib" => "parakeet-lib",
            "parakeet-model" => "parakeet-model",
            "parakeet-coreml" => "parakeet-coreml",
            "cohere-nano-coreml" => "cohere-nano-coreml",
            "ced-engine" => "ced-engine",
            "ced-model" => "ced-model",
            "restic" => "restic",
            "restic-erase" => "restic-erase",
            "rclone" => "rclone",
            "nvattest" => "nvattest",
            "speech-indic-600m-ext2" => "speech-indic-600m-ext2",
            "speech-x-asr-zh-en-ext2" => "speech-x-asr-zh-en-ext2",
            "speech-pathumma-0.6b-ext2" => "speech-pathumma-0.6b-ext2",
            "speech-nara-sar-ext2" => "speech-nara-sar-ext2",
            "speech-perkutut-0.6b-ext2" => "speech-perkutut-0.6b-ext2",
            "speech-ko-nano-ext" => "speech-ko-nano-ext",
            "speech-vi-nano-ext" => "speech-vi-nano-ext",
            "speech-ja-haas" => "speech-ja-haas",
            "speech-worker" => "speech-worker",
            "speech-worker-ko" => "speech-worker-ko",
            "ocr-ppocrv5-devanagari" => "ocr-ppocrv5-devanagari",
            "ocr-ppocrv5-korean" => "ocr-ppocrv5-korean",
            "ocr-ppocrv5-te" => "ocr-ppocrv5-te",
            "ocr-ppocrv5-th" => "ocr-ppocrv5-th",
            "ocr-ppocrv6-japanese" => "ocr-ppocrv6-japanese",
            "ocr-solstone-burmese" => "ocr-solstone-burmese",
            "ocr-solstone-vietnamese" => "ocr-solstone-vietnamese",
            _ => unreachable!(),
        }),
        _ => None,
    }
}

const WINDOWS_BUNDLED_IDS: &[&str] = &[
    "llama-server",
    "parakeet-server",
    "parakeet-model",
    "ced-engine",
    "ced-model",
    "restic",
    "rclone",
    "nvattest",
];

/// Compiled bundled catalog-unit IDs per target.
///
/// Linux targets bundle: parakeet-lib, ced-engine, ced-model, restic, restic-erase, rclone,
/// nvattest.
/// macOS bundles: ced-engine, ced-model, restic, restic-erase, rclone, nvattest.
/// Windows bundles: llama-server, parakeet-server, parakeet-model, ced-engine, ced-model,
/// restic, rclone, nvattest.
static COMPILED_BUNDLED_IDS: &[(&str, &[&str])] = &[
    (
        "linux-x86_64",
        &[
            "parakeet-lib",
            "ced-engine",
            "ced-model",
            "restic",
            "restic-erase",
            "rclone",
            "nvattest",
        ],
    ),
    (
        "linux-aarch64",
        &[
            "parakeet-lib",
            "ced-engine",
            "ced-model",
            "restic",
            "restic-erase",
            "rclone",
            "nvattest",
        ],
    ),
    (
        "macos-arm64",
        &[
            "ced-engine",
            "ced-model",
            "restic",
            "restic-erase",
            "rclone",
            "nvattest",
        ],
    ),
    ("windows-x86_64", WINDOWS_BUNDLED_IDS),
    ("windows-aarch64", WINDOWS_BUNDLED_IDS),
];

/// Return compiled bundled catalog IDs for `target`.
#[must_use]
pub fn bundled_ids(target: &str) -> &'static [&'static str] {
    COMPILED_BUNDLED_IDS
        .iter()
        .find(|(t, _)| *t == target)
        .map(|(_, ids)| *ids)
        .unwrap_or(&[])
}

#[cfg(test)]
thread_local! {
    static BUNDLED_OVERRIDE: std::cell::Cell<Option<(&'static str, &'static [&'static str])>> =
        const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub fn with_bundled_ids_override<T>(
    target: &'static str,
    ids: &'static [&'static str],
    f: impl FnOnce() -> T,
) -> T {
    struct Guard(Option<(&'static str, &'static [&'static str])>);
    impl Drop for Guard {
        fn drop(&mut self) {
            BUNDLED_OVERRIDE.with(|cell| cell.set(self.0));
        }
    }
    let prev = BUNDLED_OVERRIDE.with(|cell| cell.replace(Some((target, ids))));
    let _guard = Guard(prev);
    f()
}

fn effective_bundled_ids(target: &str) -> &'static [&'static str] {
    #[cfg(test)]
    {
        if let Some((t, ids)) = BUNDLED_OVERRIDE.with(|cell| cell.get())
            && t == target
        {
            return ids;
        }
    }
    bundled_ids(target)
}

/// Compare strings in UTF-16 code-unit order.
///
/// Example: `"\u{10000}"` (surrogate pair `[0xD800, 0xDC00]`) sorts before
/// `"\u{E000}"` (`[0xE000]`) in UTF-16 code units, whereas in UTF-8 byte
/// order (standard Rust `&str::cmp`), `"\u{E000}"` (`0xEE 0x80 0x80`) sorts
/// before `"\u{10000}"` (`0xF0 0x90 0x80 0x80`).
#[must_use]
pub fn cmp_utf16_code_units(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

const SPEECH_PACK_UNITS: &[&str] = &[
    "speech-indic-600m-ext2",
    "speech-x-asr-zh-en-ext2",
    "speech-pathumma-0.6b-ext2",
    "speech-nara-sar-ext2",
    "speech-perkutut-0.6b-ext2",
    "speech-ko-nano-ext",
    "speech-vi-nano-ext",
    "speech-ja-haas",
];

const OCR_PACK_UNITS: &[&str] = &[
    "ocr-ppocrv5-devanagari",
    "ocr-ppocrv5-korean",
    "ocr-ppocrv5-te",
    "ocr-ppocrv5-th",
    "ocr-ppocrv6-japanese",
    "ocr-solstone-burmese",
    "ocr-solstone-vietnamese",
];

fn push_desktop_ocr_candidates(rows: &mut Vec<RuntimeFetch>) {
    for a in catalog()
        .iter()
        .filter(|row| OCR_PACK_UNITS.contains(&row.unit))
    {
        rows.push(RuntimeFetch {
            unit: a.unit,
            origin_key: a.origin_key,
            sha256: a.sha256,
            size_bytes: a.size_bytes,
        });
    }
}

/// Units an Apple silicon Mac never downloads: Korean and Vietnamese run there on
/// `cohere-nano-coreml` with the helper in the package.
const MACOS_ARM64_REPLACED_SPEECH_UNITS: &[&str] = &[
    "speech-ko-nano-ext",
    "speech-vi-nano-ext",
    "speech-worker-ko",
];

fn push_desktop_speech_candidates(rows: &mut Vec<RuntimeFetch>, target: &str) {
    let replaced =
        |unit: &str| target == "macos-arm64" && MACOS_ARM64_REPLACED_SPEECH_UNITS.contains(&unit);
    for a in catalog()
        .iter()
        .filter(|row| SPEECH_PACK_UNITS.contains(&row.unit) && !replaced(row.unit))
    {
        rows.push(RuntimeFetch {
            unit: a.unit,
            origin_key: a.origin_key,
            sha256: a.sha256,
            size_bytes: a.size_bytes,
        });
    }
    for unit in ["speech-worker", "speech-worker-ko"] {
        if replaced(unit) {
            continue;
        }
        let a = find_runtime_catalog_row(unit, target);
        rows.push(RuntimeFetch {
            unit: a.unit,
            origin_key: a.origin_key,
            sha256: a.sha256,
            size_bytes: a.size_bytes,
        });
    }
}

fn find_runtime_catalog_row(unit: &str, artifact_key: &str) -> &'static Artifact {
    let mut rows = catalog()
        .iter()
        .filter(|row| row.unit == unit && row.artifact_key == Some(artifact_key));
    let row = rows.next().expect("runtime artifact is cataloged");
    assert!(
        rows.next().is_none(),
        "runtime artifact selection is unique"
    );
    row
}

fn find_catalog_row(unit: &str, filename: &str, artifact_key: Option<&str>) -> &'static Artifact {
    catalog()
        .iter()
        .find(|a| {
            a.unit == unit
                && a.filename == filename
                && (artifact_key.is_none() || a.artifact_key == artifact_key)
        })
        .unwrap_or_else(|| panic!("catalog missing {unit}/{filename}"))
}

fn nvattest_row(target: &'static str) -> RuntimeFetch {
    use std::sync::OnceLock;
    static NVAT_CACHE: OnceLock<[(&'static str, &'static str, u64); 3]> = OnceLock::new();
    let entries = NVAT_CACHE.get_or_init(|| {
        let authority = solstone_core_nvattest_authority::parse(
            solstone_core_nvattest_authority::AUTHORITY_JSON,
        )
        .expect("nvattest authority parses");
        let targets = ["linux-x86_64", "linux-aarch64", "macos-arm64"];
        let mut res: [(&'static str, &'static str, u64); 3] = [("", "", 0); 3];
        for (i, &t) in targets.iter().enumerate() {
            let spec = solstone_core_nvattest_authority::artifact_spec(&authority, t)
                .expect("nvattest spec");
            let key = Box::leak(spec.origin_key.into_boxed_str());
            let sha = Box::leak(spec.sha256.into_boxed_str());
            res[i] = (key, sha, spec.size_bytes);
        }
        res
    });
    let (key, sha, size) = match target {
        "linux-x86_64" => entries[0],
        "linux-aarch64" => entries[1],
        "macos-arm64" => entries[2],
        _ => unreachable!(),
    };
    RuntimeFetch {
        unit: "nvattest",
        origin_key: key,
        sha256: sha,
        size_bytes: size,
    }
}

/// Every artifact `target` uses, before the ones its package carries are removed.
pub(crate) fn candidates(target: &str) -> Result<Vec<RuntimeFetch>, FetchSetError> {
    let mut rows = Vec::new();

    match target {
        "android-aarch64" | "ios-aarch64" => {
            for filename in ["Qwen3.5-4B-Q4_K_M.gguf", "mmproj-F16.gguf"] {
                let row = find_catalog_row("local-model", filename, None);
                rows.push(RuntimeFetch {
                    unit: row.unit,
                    origin_key: row.origin_key,
                    sha256: row.sha256,
                    size_bytes: row.size_bytes,
                });
            }
            return Ok(rows);
        }
        "linux-x86_64" => {
            // ced-engine linux-cpu-x64
            let a = find_catalog_row(
                "ced-engine",
                "ced-v0.1.0-lib-linux-cpu-x64.tar.gz",
                Some("linux-cpu-x64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // ced-model
            let a = find_catalog_row("ced-model", "ced-tiny-q8_0.gguf", None);
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // llama-server-vulkan x86_64
            let a = find_runtime_catalog_row("llama-server-vulkan", "x86_64-unknown-linux-gnu");
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // local-model both files
            let a1 = find_catalog_row("local-model", "Qwen3.5-4B-Q4_K_M.gguf", None);
            rows.push(RuntimeFetch {
                unit: a1.unit,
                origin_key: a1.origin_key,
                sha256: a1.sha256,
                size_bytes: a1.size_bytes,
            });
            let a2 = find_catalog_row("local-model", "mmproj-F16.gguf", None);
            rows.push(RuntimeFetch {
                unit: a2.unit,
                origin_key: a2.origin_key,
                sha256: a2.sha256,
                size_bytes: a2.size_bytes,
            });

            // parakeet-model
            let a = find_catalog_row("parakeet-model", "tdt-0.6b-v3-q8_0.gguf", None);
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // rclone linux-amd64
            let a = find_catalog_row(
                "rclone",
                "rclone-v1.74.4-linux-amd64.zip",
                Some("linux-amd64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // restic linux-amd64
            let a = find_catalog_row(
                "restic",
                "restic_0.19.0_linux_amd64.bz2",
                Some("linux-amd64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // nvattest linux-x86_64
            rows.push(nvattest_row("linux-x86_64"));

            // llama-server-cuda x86_64
            let a = find_runtime_catalog_row("llama-server-cuda", "x86_64-unknown-linux-gnu");
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // Optional speech packs + verified native speech-worker (qualified target).
            push_desktop_speech_candidates(&mut rows, "linux-x86_64");
            push_desktop_ocr_candidates(&mut rows);
        }
        "linux-aarch64" => {
            // ced-engine linux-cpu-arm64
            let a = find_catalog_row(
                "ced-engine",
                "ced-v0.1.0-lib-linux-cpu-arm64.tar.gz",
                Some("linux-cpu-arm64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // ced-model
            let a = find_catalog_row("ced-model", "ced-tiny-q8_0.gguf", None);
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // llama-server-vulkan arm64
            let a = find_runtime_catalog_row("llama-server-vulkan", "aarch64-unknown-linux-gnu");
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // local-model both files
            let a1 = find_catalog_row("local-model", "Qwen3.5-4B-Q4_K_M.gguf", None);
            rows.push(RuntimeFetch {
                unit: a1.unit,
                origin_key: a1.origin_key,
                sha256: a1.sha256,
                size_bytes: a1.size_bytes,
            });
            let a2 = find_catalog_row("local-model", "mmproj-F16.gguf", None);
            rows.push(RuntimeFetch {
                unit: a2.unit,
                origin_key: a2.origin_key,
                sha256: a2.sha256,
                size_bytes: a2.size_bytes,
            });

            // parakeet-model
            let a = find_catalog_row("parakeet-model", "tdt-0.6b-v3-q8_0.gguf", None);
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // rclone linux-arm64
            let a = find_catalog_row(
                "rclone",
                "rclone-v1.74.4-linux-arm64.zip",
                Some("linux-arm64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // restic linux-arm64
            let a = find_catalog_row(
                "restic",
                "restic_0.19.0_linux_arm64.bz2",
                Some("linux-arm64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // nvattest linux-aarch64
            rows.push(nvattest_row("linux-aarch64"));

            // llama-server-cuda arm64
            let a = find_runtime_catalog_row("llama-server-cuda", "aarch64-unknown-linux-gnu");
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // Optional speech packs + verified native speech-worker (qualified target).
            push_desktop_speech_candidates(&mut rows, "linux-aarch64");
            push_desktop_ocr_candidates(&mut rows);
        }
        "macos-arm64" => {
            // ced-engine macos-metal-arm64
            let a = find_catalog_row(
                "ced-engine",
                "ced-v0.1.0-lib-macos-metal-arm64.tar.gz",
                Some("macos-metal-arm64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // ced-model
            let a = find_catalog_row("ced-model", "ced-tiny-q8_0.gguf", None);
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // macOS bundles the MLX runtime and downloads only its pinned model.
            for a in catalog().iter().filter(|a| a.unit == "local-model-mlx") {
                rows.push(RuntimeFetch {
                    unit: a.unit,
                    origin_key: a.origin_key,
                    sha256: a.sha256,
                    size_bytes: a.size_bytes,
                });
            }

            // Every Core ML transcription row from the catalog.
            for a in catalog()
                .iter()
                .filter(|a| matches!(a.unit, "parakeet-coreml" | "cohere-nano-coreml"))
            {
                rows.push(RuntimeFetch {
                    unit: a.unit,
                    origin_key: a.origin_key,
                    sha256: a.sha256,
                    size_bytes: a.size_bytes,
                });
            }

            // rclone darwin-arm64
            let a = find_catalog_row(
                "rclone",
                "rclone-v1.74.4-osx-arm64.zip",
                Some("darwin-arm64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // restic darwin-arm64
            let a = find_catalog_row(
                "restic",
                "restic_0.19.0_darwin_arm64.bz2",
                Some("darwin-arm64"),
            );
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // nvattest macos-arm64
            rows.push(nvattest_row("macos-arm64"));

            // Optional speech packs + verified native speech-worker (qualified target).
            push_desktop_speech_candidates(&mut rows, "macos-arm64");
            push_desktop_ocr_candidates(&mut rows);
        }
        "windows-x86_64" | "windows-aarch64" => {
            // ced-model
            let a = find_catalog_row("ced-model", "ced-tiny-q8_0.gguf", None);
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // parakeet-model: the package carries it.
            let a = find_catalog_row("parakeet-model", "tdt-0.6b-v3-q8_0.gguf", None);
            rows.push(RuntimeFetch {
                unit: a.unit,
                origin_key: a.origin_key,
                sha256: a.sha256,
                size_bytes: a.size_bytes,
            });

            // local-model both files: the package carries the runtime, not the
            // model, so the Windows installer downloads both (install.rs).
            let a1 = find_catalog_row("local-model", "Qwen3.5-4B-Q4_K_M.gguf", None);
            rows.push(RuntimeFetch {
                unit: a1.unit,
                origin_key: a1.origin_key,
                sha256: a1.sha256,
                size_bytes: a1.size_bytes,
            });
            let a2 = find_catalog_row("local-model", "mmproj-F16.gguf", None);
            rows.push(RuntimeFetch {
                unit: a2.unit,
                origin_key: a2.origin_key,
                sha256: a2.sha256,
                size_bytes: a2.size_bytes,
            });

            // Optional speech packs + verified native speech-worker (qualified Windows targets).
            push_desktop_speech_candidates(&mut rows, target);
            push_desktop_ocr_candidates(&mut rows);
        }
        _ => return Err(FetchSetError::UnknownTarget(target.to_owned())),
    }

    // Location accuracy is the same data on every target.
    rows.extend(
        catalog()
            .iter()
            .filter(|row| row.unit == "location-accuracy")
            .map(|row| RuntimeFetch {
                unit: row.unit,
                origin_key: row.origin_key,
                sha256: row.sha256,
                size_bytes: row.size_bytes,
            }),
    );

    Ok(rows)
}

/// Compute the per-target runtime-fetch set.
///
/// Returns entries sorted by origin_key according to `cmp_utf16_code_units`.
pub fn runtime_fetch_set(target: &str) -> Result<Vec<RuntimeFetch>, FetchSetError> {
    let mut cand = candidates(target)?;
    let bundled = effective_bundled_ids(target);

    cand.retain(|item| {
        let Some(id) = unit_id(item.unit()) else {
            return true;
        };
        !bundled.contains(&id)
    });

    cand.sort_by(|a, b| cmp_utf16_code_units(a.origin_key(), b.origin_key()));
    Ok(cand)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    const ORACLE_LINUX_X86_64: &[&str] = &[
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/mmproj-F16.gguf",
        "assets/location-accuracy/overture-2026-11-18.0-r1/containment.slpk",
        "assets/location-accuracy/overture-2026-11-18.0-r1/venues.slpk",
        "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt",
        "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-korean/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-korean/r1/dictionary.txt",
        "assets/ocr-ppocrv5-korean/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-te/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-te/r1/dictionary.txt",
        "assets/ocr-ppocrv5-te/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-th/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-th/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-th/r1/dictionary.txt",
        "assets/ocr-ppocrv5-th/r1/recognizer.onnx",
        "assets/ocr-ppocrv6-japanese/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv6-japanese/r1/NOTICE.txt",
        "assets/ocr-ppocrv6-japanese/r1/dictionary.txt",
        "assets/ocr-ppocrv6-japanese/r1/recognizer.onnx",
        "assets/ocr-solstone-burmese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-burmese/r1/NOTICE.txt",
        "assets/ocr-solstone-burmese/r1/dictionary.txt",
        "assets/ocr-solstone-burmese/r1/recognizer.onnx",
        "assets/ocr-solstone-vietnamese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-vietnamese/r1/NOTICE.txt",
        "assets/ocr-solstone-vietnamese/r1/dictionary.txt",
        "assets/ocr-solstone-vietnamese/r1/recognizer.onnx",
        "assets/parakeet-model/bf0af9f425fa01809cadec671b3cb672709d13e9/tdt-0.6b-v3-q8_0.gguf",
        "assets/speech-indic-600m-ext2/r1/NOTICE.txt",
        "assets/speech-indic-600m-ext2/r1/hi.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
        "assets/speech-indic-600m-ext2/r1/te.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/tokens.txt",
        "assets/speech-nara-sar-ext2/r1/NOTICE.txt",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.weights",
        "assets/speech-nara-sar-ext2/r1/tokens.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights",
        "assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/tokens.txt",
        "assets/speech-ja-haas/r1/NOTICE.txt",
        "assets/speech-ja-haas/r1/decoder.onnx",
        "assets/speech-ja-haas/r1/encoder.int8.onnx",
        "assets/speech-ja-haas/r1/encoder.weights",
        "assets/speech-ja-haas/r1/joiner.onnx",
        "assets/speech-ja-haas/r1/tokens.txt",
        "assets/speech-ko-nano-ext/r1/NOTICE.txt",
        "assets/speech-ko-nano-ext/r1/alignment.json",
        "assets/speech-ko-nano-ext/r1/decoder.onnx",
        "assets/speech-ko-nano-ext/r1/encoder.onnx",
        "assets/speech-ko-nano-ext/r1/model.weights",
        "assets/speech-ko-nano-ext/r1/tokens.txt",
        "assets/speech-vi-nano-ext/r1/NOTICE.txt",
        "assets/speech-vi-nano-ext/r1/alignment.json",
        "assets/speech-vi-nano-ext/r1/decoder.onnx",
        "assets/speech-vi-nano-ext/r1/encoder.onnx",
        "assets/speech-vi-nano-ext/r1/model.weights",
        "assets/speech-vi-nano-ext/r1/tokens.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.weights",
        "assets/speech-perkutut-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/tokens.txt",
        "assets/speech-worker-ko/6629a3550250896aee236a5bbd535ce4277af5ec3d64bd858964cb4d9a33c8c5/speech-worker-v3-linux-x86_64.tar.zst",
        "assets/speech-worker/38eccc29c5b0c91f6b276e113b3ec8d2c0499d0ebba9519be9f65363fa641b76/speech-worker-v2-linux-x86_64.tar.zst",
        "assets/speech-x-asr-zh-en-ext2/r1/NOTICE.txt",
        "assets/speech-x-asr-zh-en-ext2/r1/decoder.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.weights",
        "assets/speech-x-asr-zh-en-ext2/r1/joiner.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/tokens.txt",
    ];

    const ORACLE_LINUX_AARCH64: &[&str] = &[
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/mmproj-F16.gguf",
        "assets/location-accuracy/overture-2026-11-18.0-r1/containment.slpk",
        "assets/location-accuracy/overture-2026-11-18.0-r1/venues.slpk",
        "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt",
        "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-korean/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-korean/r1/dictionary.txt",
        "assets/ocr-ppocrv5-korean/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-te/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-te/r1/dictionary.txt",
        "assets/ocr-ppocrv5-te/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-th/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-th/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-th/r1/dictionary.txt",
        "assets/ocr-ppocrv5-th/r1/recognizer.onnx",
        "assets/ocr-ppocrv6-japanese/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv6-japanese/r1/NOTICE.txt",
        "assets/ocr-ppocrv6-japanese/r1/dictionary.txt",
        "assets/ocr-ppocrv6-japanese/r1/recognizer.onnx",
        "assets/ocr-solstone-burmese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-burmese/r1/NOTICE.txt",
        "assets/ocr-solstone-burmese/r1/dictionary.txt",
        "assets/ocr-solstone-burmese/r1/recognizer.onnx",
        "assets/ocr-solstone-vietnamese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-vietnamese/r1/NOTICE.txt",
        "assets/ocr-solstone-vietnamese/r1/dictionary.txt",
        "assets/ocr-solstone-vietnamese/r1/recognizer.onnx",
        "assets/parakeet-model/bf0af9f425fa01809cadec671b3cb672709d13e9/tdt-0.6b-v3-q8_0.gguf",
        "assets/speech-indic-600m-ext2/r1/NOTICE.txt",
        "assets/speech-indic-600m-ext2/r1/hi.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
        "assets/speech-indic-600m-ext2/r1/te.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/tokens.txt",
        "assets/speech-nara-sar-ext2/r1/NOTICE.txt",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.weights",
        "assets/speech-nara-sar-ext2/r1/tokens.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights",
        "assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/tokens.txt",
        "assets/speech-ja-haas/r1/NOTICE.txt",
        "assets/speech-ja-haas/r1/decoder.onnx",
        "assets/speech-ja-haas/r1/encoder.int8.onnx",
        "assets/speech-ja-haas/r1/encoder.weights",
        "assets/speech-ja-haas/r1/joiner.onnx",
        "assets/speech-ja-haas/r1/tokens.txt",
        "assets/speech-ko-nano-ext/r1/NOTICE.txt",
        "assets/speech-ko-nano-ext/r1/alignment.json",
        "assets/speech-ko-nano-ext/r1/decoder.onnx",
        "assets/speech-ko-nano-ext/r1/encoder.onnx",
        "assets/speech-ko-nano-ext/r1/model.weights",
        "assets/speech-ko-nano-ext/r1/tokens.txt",
        "assets/speech-vi-nano-ext/r1/NOTICE.txt",
        "assets/speech-vi-nano-ext/r1/alignment.json",
        "assets/speech-vi-nano-ext/r1/decoder.onnx",
        "assets/speech-vi-nano-ext/r1/encoder.onnx",
        "assets/speech-vi-nano-ext/r1/model.weights",
        "assets/speech-vi-nano-ext/r1/tokens.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.weights",
        "assets/speech-perkutut-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/tokens.txt",
        "assets/speech-worker-ko/59306b1484443103722673ed7e28ff9bf7729a38530348c2d2a26bbccdbf7746/speech-worker-v3-linux-aarch64.tar.zst",
        "assets/speech-worker/703aa090df98f69d7e0877f6e24d29189053ce68d6bb09f94fe5801608aa8ddf/speech-worker-v2-linux-aarch64.tar.zst",
        "assets/speech-x-asr-zh-en-ext2/r1/NOTICE.txt",
        "assets/speech-x-asr-zh-en-ext2/r1/decoder.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.weights",
        "assets/speech-x-asr-zh-en-ext2/r1/joiner.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/tokens.txt",
    ];

    const ORACLE_MACOS_ARM64: &[&str] = &[
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/alignment_tokenizer.json",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/analytics/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/metadata.json",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/model.mil",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_alignment_head.mlmodelc/weights/weight.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/analytics/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/metadata.json",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/model.mil",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_cross_kv.mlmodelc/weights/weight.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/analytics/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/metadata.json",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/model.mil",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_decoder_cache_external_v5_int8.mlmodelc/weights/weight.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/analytics/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/coremldata.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/metadata.json",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/model.mil",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/cohere_encoder_v3.mlmodelc/weights/weight.bin",
        "assets/cohere-nano-coreml/e7abe35295a4d6e7cea3d8c81655f7223f10b31f/vocab.json",
        "assets/location-accuracy/overture-2026-11-18.0-r1/containment.slpk",
        "assets/location-accuracy/overture-2026-11-18.0-r1/venues.slpk",
        "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt",
        "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-korean/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-korean/r1/dictionary.txt",
        "assets/ocr-ppocrv5-korean/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-te/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-te/r1/dictionary.txt",
        "assets/ocr-ppocrv5-te/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-th/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-th/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-th/r1/dictionary.txt",
        "assets/ocr-ppocrv5-th/r1/recognizer.onnx",
        "assets/ocr-ppocrv6-japanese/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv6-japanese/r1/NOTICE.txt",
        "assets/ocr-ppocrv6-japanese/r1/dictionary.txt",
        "assets/ocr-ppocrv6-japanese/r1/recognizer.onnx",
        "assets/ocr-solstone-burmese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-burmese/r1/NOTICE.txt",
        "assets/ocr-solstone-burmese/r1/dictionary.txt",
        "assets/ocr-solstone-burmese/r1/recognizer.onnx",
        "assets/ocr-solstone-vietnamese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-vietnamese/r1/NOTICE.txt",
        "assets/ocr-solstone-vietnamese/r1/dictionary.txt",
        "assets/ocr-solstone-vietnamese/r1/recognizer.onnx",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/analytics/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/metadata.json",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/model.mil",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Decoder.mlmodelc/weights/weight.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/analytics/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/metadata.json",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/model.mil",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Encoder.mlmodelc/weights/weight.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/analytics/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/metadata.json",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/model.mil",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/JointDecision.mlmodelc/weights/weight.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/analytics/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/coremldata.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/metadata.json",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/model.mil",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/Preprocessor.mlmodelc/weights/weight.bin",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/config.json",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/parakeet_v3_vocab.json",
        "assets/parakeet-coreml/aed02740059203c4a87495924f685de3722ae9ce/parakeet_vocab.json",
        "assets/speech-indic-600m-ext2/r1/NOTICE.txt",
        "assets/speech-indic-600m-ext2/r1/hi.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
        "assets/speech-indic-600m-ext2/r1/te.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/tokens.txt",
        "assets/speech-nara-sar-ext2/r1/NOTICE.txt",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.weights",
        "assets/speech-nara-sar-ext2/r1/tokens.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights",
        "assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/tokens.txt",
        "assets/speech-ja-haas/r1/NOTICE.txt",
        "assets/speech-ja-haas/r1/decoder.onnx",
        "assets/speech-ja-haas/r1/encoder.int8.onnx",
        "assets/speech-ja-haas/r1/encoder.weights",
        "assets/speech-ja-haas/r1/joiner.onnx",
        "assets/speech-ja-haas/r1/tokens.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.weights",
        "assets/speech-perkutut-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/tokens.txt",
        "assets/speech-worker/adc6e4612e37c6614c14a02b0312c81f012bb8c56a7948a07a9e648dfb31f709/speech-worker-v2-macos-arm64.tar.zst",
        "assets/speech-x-asr-zh-en-ext2/r1/NOTICE.txt",
        "assets/speech-x-asr-zh-en-ext2/r1/decoder.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.weights",
        "assets/speech-x-asr-zh-en-ext2/r1/joiner.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/tokens.txt",
    ];

    const ORACLE_WINDOWS_X86_64: &[&str] = &[
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/mmproj-F16.gguf",
        "assets/location-accuracy/overture-2026-11-18.0-r1/containment.slpk",
        "assets/location-accuracy/overture-2026-11-18.0-r1/venues.slpk",
        "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt",
        "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-korean/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-korean/r1/dictionary.txt",
        "assets/ocr-ppocrv5-korean/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-te/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-te/r1/dictionary.txt",
        "assets/ocr-ppocrv5-te/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-th/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-th/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-th/r1/dictionary.txt",
        "assets/ocr-ppocrv5-th/r1/recognizer.onnx",
        "assets/ocr-ppocrv6-japanese/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv6-japanese/r1/NOTICE.txt",
        "assets/ocr-ppocrv6-japanese/r1/dictionary.txt",
        "assets/ocr-ppocrv6-japanese/r1/recognizer.onnx",
        "assets/ocr-solstone-burmese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-burmese/r1/NOTICE.txt",
        "assets/ocr-solstone-burmese/r1/dictionary.txt",
        "assets/ocr-solstone-burmese/r1/recognizer.onnx",
        "assets/ocr-solstone-vietnamese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-vietnamese/r1/NOTICE.txt",
        "assets/ocr-solstone-vietnamese/r1/dictionary.txt",
        "assets/ocr-solstone-vietnamese/r1/recognizer.onnx",
        "assets/speech-indic-600m-ext2/r1/NOTICE.txt",
        "assets/speech-indic-600m-ext2/r1/hi.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
        "assets/speech-indic-600m-ext2/r1/te.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/tokens.txt",
        "assets/speech-nara-sar-ext2/r1/NOTICE.txt",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.weights",
        "assets/speech-nara-sar-ext2/r1/tokens.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights",
        "assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/tokens.txt",
        "assets/speech-ja-haas/r1/NOTICE.txt",
        "assets/speech-ja-haas/r1/decoder.onnx",
        "assets/speech-ja-haas/r1/encoder.int8.onnx",
        "assets/speech-ja-haas/r1/encoder.weights",
        "assets/speech-ja-haas/r1/joiner.onnx",
        "assets/speech-ja-haas/r1/tokens.txt",
        "assets/speech-ko-nano-ext/r1/NOTICE.txt",
        "assets/speech-ko-nano-ext/r1/alignment.json",
        "assets/speech-ko-nano-ext/r1/decoder.onnx",
        "assets/speech-ko-nano-ext/r1/encoder.onnx",
        "assets/speech-ko-nano-ext/r1/model.weights",
        "assets/speech-ko-nano-ext/r1/tokens.txt",
        "assets/speech-vi-nano-ext/r1/NOTICE.txt",
        "assets/speech-vi-nano-ext/r1/alignment.json",
        "assets/speech-vi-nano-ext/r1/decoder.onnx",
        "assets/speech-vi-nano-ext/r1/encoder.onnx",
        "assets/speech-vi-nano-ext/r1/model.weights",
        "assets/speech-vi-nano-ext/r1/tokens.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.weights",
        "assets/speech-perkutut-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/tokens.txt",
        "assets/speech-worker-ko/1cb7521b2459f38d04703c1b08d5a72f235569d8372f24fa78fee710c505ce80/speech-worker-v3-windows-x86_64.zip",
        "assets/speech-worker/a06ec1684aa80d13626628ff85af259808830f3ca6ad1542a818018e2ffb69d4/speech-worker-v2-windows-x86_64.zip",
        "assets/speech-x-asr-zh-en-ext2/r1/NOTICE.txt",
        "assets/speech-x-asr-zh-en-ext2/r1/decoder.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.weights",
        "assets/speech-x-asr-zh-en-ext2/r1/joiner.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/tokens.txt",
    ];

    const ORACLE_WINDOWS_AARCH64: &[&str] = &[
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/Qwen3.5-4B-Q4_K_M.gguf",
        "assets/local-model/e87f176479d0855a907a41277aca2f8ee7a09523/mmproj-F16.gguf",
        "assets/location-accuracy/overture-2026-11-18.0-r1/containment.slpk",
        "assets/location-accuracy/overture-2026-11-18.0-r1/venues.slpk",
        "assets/ocr-ppocrv5-devanagari/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-devanagari/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-devanagari/r1/dictionary.txt",
        "assets/ocr-ppocrv5-devanagari/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-korean/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-korean/r1/dictionary.txt",
        "assets/ocr-ppocrv5-korean/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-te/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-te/r1/dictionary.txt",
        "assets/ocr-ppocrv5-te/r1/recognizer.onnx",
        "assets/ocr-ppocrv5-th/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv5-th/r1/NOTICE.txt",
        "assets/ocr-ppocrv5-th/r1/dictionary.txt",
        "assets/ocr-ppocrv5-th/r1/recognizer.onnx",
        "assets/ocr-ppocrv6-japanese/r1/Apache-2.0.txt",
        "assets/ocr-ppocrv6-japanese/r1/NOTICE.txt",
        "assets/ocr-ppocrv6-japanese/r1/dictionary.txt",
        "assets/ocr-ppocrv6-japanese/r1/recognizer.onnx",
        "assets/ocr-solstone-burmese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-burmese/r1/NOTICE.txt",
        "assets/ocr-solstone-burmese/r1/dictionary.txt",
        "assets/ocr-solstone-burmese/r1/recognizer.onnx",
        "assets/ocr-solstone-vietnamese/r1/Apache-2.0.txt",
        "assets/ocr-solstone-vietnamese/r1/NOTICE.txt",
        "assets/ocr-solstone-vietnamese/r1/dictionary.txt",
        "assets/ocr-solstone-vietnamese/r1/recognizer.onnx",
        "assets/speech-indic-600m-ext2/r1/NOTICE.txt",
        "assets/speech-indic-600m-ext2/r1/hi.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/indic-conformer-600m.int8.weights",
        "assets/speech-indic-600m-ext2/r1/te.int8.onnx",
        "assets/speech-indic-600m-ext2/r1/tokens.txt",
        "assets/speech-nara-sar-ext2/r1/NOTICE.txt",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.onnx",
        "assets/speech-nara-sar-ext2/r1/acoustic.int8.weights",
        "assets/speech-nara-sar-ext2/r1/tokens.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-pathumma-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/encoder.int8.weights",
        "assets/speech-pathumma-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-pathumma-0.6b-ext2/r1/tokens.txt",
        "assets/speech-ja-haas/r1/NOTICE.txt",
        "assets/speech-ja-haas/r1/decoder.onnx",
        "assets/speech-ja-haas/r1/encoder.int8.onnx",
        "assets/speech-ja-haas/r1/encoder.weights",
        "assets/speech-ja-haas/r1/joiner.onnx",
        "assets/speech-ja-haas/r1/tokens.txt",
        "assets/speech-ko-nano-ext/r1/NOTICE.txt",
        "assets/speech-ko-nano-ext/r1/alignment.json",
        "assets/speech-ko-nano-ext/r1/decoder.onnx",
        "assets/speech-ko-nano-ext/r1/encoder.onnx",
        "assets/speech-ko-nano-ext/r1/model.weights",
        "assets/speech-ko-nano-ext/r1/tokens.txt",
        "assets/speech-vi-nano-ext/r1/NOTICE.txt",
        "assets/speech-vi-nano-ext/r1/alignment.json",
        "assets/speech-vi-nano-ext/r1/decoder.onnx",
        "assets/speech-vi-nano-ext/r1/encoder.onnx",
        "assets/speech-vi-nano-ext/r1/model.weights",
        "assets/speech-vi-nano-ext/r1/tokens.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/NOTICE.txt",
        "assets/speech-perkutut-0.6b-ext2/r1/decoder.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.int8.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/encoder.weights",
        "assets/speech-perkutut-0.6b-ext2/r1/joiner.onnx",
        "assets/speech-perkutut-0.6b-ext2/r1/tokens.txt",
        "assets/speech-worker-ko/b4abfdd70e322d96f4f505781a7c3e2d2912cf5d4f0794a791e9e9bb0c28cba3/speech-worker-v3-windows-aarch64.zip",
        "assets/speech-worker/b2c284293fb4c4f29b81f97d37d0bb72924927889cf579549392d3147cf46580/speech-worker-v2-windows-aarch64.zip",
        "assets/speech-x-asr-zh-en-ext2/r1/NOTICE.txt",
        "assets/speech-x-asr-zh-en-ext2/r1/decoder.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/encoder.int8.weights",
        "assets/speech-x-asr-zh-en-ext2/r1/joiner.int8.onnx",
        "assets/speech-x-asr-zh-en-ext2/r1/tokens.txt",
    ];

    #[test]
    fn oracle_equality_for_supported_targets() {
        for (target, oracle) in [
            ("linux-x86_64", ORACLE_LINUX_X86_64),
            ("linux-aarch64", ORACLE_LINUX_AARCH64),
            ("macos-arm64", ORACLE_MACOS_ARM64),
            ("windows-x86_64", ORACLE_WINDOWS_X86_64),
            ("windows-aarch64", ORACLE_WINDOWS_AARCH64),
        ] {
            let set = runtime_fetch_set(target).expect("runtime_fetch_set succeeds");
            let keys: Vec<_> = set
                .iter()
                .filter(|f| f.unit() != "local-model-mlx")
                .map(RuntimeFetch::origin_key)
                .collect();
            let mut expected = oracle.to_vec();
            let platform = match target {
                "linux-x86_64" => Some(crate::Platform::LinuxX64),
                "linux-aarch64" => Some(crate::Platform::LinuxArm64),
                _ => None,
            };
            if let Some(platform) = platform {
                for unit in ["llama-server-vulkan", "llama-server-cuda"] {
                    for artifact in crate::resolve(unit, Some(platform), None) {
                        expected.push(artifact.origin_key);
                    }
                }
            }
            expected.sort_by(|a, b| cmp_utf16_code_units(a, b));
            assert_eq!(keys, expected, "mismatch for {target}");
        }
    }

    #[test]
    fn unknown_target_is_rejected() {
        for target in [
            "windows",
            "darwin",
            "invalid",
            "linux",
            "android-x86_64",
            "ios-x86_64",
            "",
        ] {
            let err = runtime_fetch_set(target).expect_err("unknown target rejected");
            assert_eq!(err.to_string(), format!("unknown-target: {target}"));
        }
    }

    #[test]
    fn mobile_fetch_sets_exclude_every_other_catalog_component() {
        let expected = ["Qwen3.5-4B-Q4_K_M.gguf", "mmproj-F16.gguf"]
            .map(|filename| find_catalog_row("local-model", filename, None));
        for target in ["android-aarch64", "ios-aarch64"] {
            let set = runtime_fetch_set(target).unwrap();
            assert_eq!(set.len(), expected.len());
            for row in expected {
                let member = set
                    .iter()
                    .find(|member| member.origin_key() == row.origin_key)
                    .unwrap();
                assert_eq!(member.unit(), "local-model");
                assert_eq!(member.sha256(), row.sha256);
                assert_eq!(member.size_bytes(), row.size_bytes);
            }
        }
    }

    #[test]
    fn packaged_restic_and_rclone_leave_the_fetch_set() {
        // The package ships these members, so the real set omits them. With nothing
        // bundled, each target still composes exactly one catalog candidate.
        let expected = [
            (
                "linux-x86_64",
                "assets/restic/0.19.0/restic_0.19.0_linux_amd64.bz2",
                "assets/rclone/1.74.4/rclone-v1.74.4-linux-amd64.zip",
            ),
            (
                "linux-aarch64",
                "assets/restic/0.19.0/restic_0.19.0_linux_arm64.bz2",
                "assets/rclone/1.74.4/rclone-v1.74.4-linux-arm64.zip",
            ),
            (
                "macos-arm64",
                "assets/restic/0.19.0/restic_0.19.0_darwin_arm64.bz2",
                "assets/rclone/1.74.4/rclone-v1.74.4-osx-arm64.zip",
            ),
        ];
        for (target, restic_key, rclone_key) in expected {
            let set = runtime_fetch_set(target).expect("fetch set");
            assert!(!set.iter().any(|f| f.unit() == "restic"), "{target}");
            assert!(!set.iter().any(|f| f.unit() == "rclone"), "{target}");
            with_bundled_ids_override(target, &[], || {
                let set = runtime_fetch_set(target).expect("fetch set");
                let restic: Vec<_> = set.iter().filter(|f| f.unit() == "restic").collect();
                let rclone: Vec<_> = set.iter().filter(|f| f.unit() == "rclone").collect();
                assert_eq!(restic.len(), 1, "{target}");
                assert_eq!(rclone.len(), 1, "{target}");
                assert_eq!(restic[0].origin_key(), restic_key);
                assert_eq!(rclone[0].origin_key(), rclone_key);
            });
        }
    }

    #[test]
    fn unit_partition_covers_all_entries_cleanly() {
        let local_units = [
            "ced-engine",
            "ced-model",
            "llama-server-vulkan",
            "llama-server-cuda",
            "local-model",
            "local-model-mlx",
            "parakeet-model",
            "parakeet-coreml",
            "cohere-nano-coreml",
        ];
        let backup_units = ["restic", "rclone"];
        let nvattest_units = ["nvattest"];
        let location_units = ["location-accuracy"];
        let speech_units = [
            "speech-indic-600m-ext2",
            "speech-x-asr-zh-en-ext2",
            "speech-pathumma-0.6b-ext2",
            "speech-nara-sar-ext2",
            "speech-perkutut-0.6b-ext2",
            "speech-ko-nano-ext",
            "speech-vi-nano-ext",
            "speech-ja-haas",
            "speech-worker",
            "speech-worker-ko",
        ];
        let ocr_pack_units = [
            "ocr-ppocrv5-devanagari",
            "ocr-ppocrv5-korean",
            "ocr-ppocrv5-te",
            "ocr-ppocrv5-th",
            "ocr-ppocrv6-japanese",
            "ocr-solstone-burmese",
            "ocr-solstone-vietnamese",
        ];

        let set1: BTreeSet<_> = local_units.into_iter().collect();
        let set2: BTreeSet<_> = backup_units.into_iter().collect();
        let set3: BTreeSet<_> = nvattest_units.into_iter().collect();
        let set4: BTreeSet<_> = location_units.into_iter().collect();
        let set5: BTreeSet<_> = speech_units.into_iter().collect();
        let set6: BTreeSet<_> = ocr_pack_units.into_iter().collect();

        assert!(set1.is_disjoint(&set2));
        assert!(set1.is_disjoint(&set3));
        assert!(set2.is_disjoint(&set3));
        assert!(set4.is_disjoint(&set1) && set4.is_disjoint(&set2) && set4.is_disjoint(&set3));
        assert!(
            set5.is_disjoint(&set1)
                && set5.is_disjoint(&set2)
                && set5.is_disjoint(&set3)
                && set5.is_disjoint(&set4)
        );
        assert!(
            set6.is_disjoint(&set1)
                && set6.is_disjoint(&set2)
                && set6.is_disjoint(&set3)
                && set6.is_disjoint(&set4)
                && set6.is_disjoint(&set5)
        );

        for target in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let set = runtime_fetch_set(target).unwrap();
            for item in set {
                let u = item.unit();
                assert!(
                    set1.contains(u)
                        || set2.contains(u)
                        || set3.contains(u)
                        || set4.contains(u)
                        || set5.contains(u)
                        || set6.contains(u),
                    "unexpected unit {u} in {target}"
                );
            }
        }
    }

    #[test]
    fn speech_pack_fetch_set_allows_qualified_desktop_targets_and_denies_mobile() {
        let expected_packs = [
            ("speech-indic-600m-ext2", 5usize),
            ("speech-x-asr-zh-en-ext2", 6usize),
            ("speech-pathumma-0.6b-ext2", 6usize),
            ("speech-nara-sar-ext2", 4usize),
            ("speech-perkutut-0.6b-ext2", 6usize),
            ("speech-ko-nano-ext", 6usize),
            ("speech-vi-nano-ext", 6usize),
            ("speech-ja-haas", 6usize),
        ];
        for qualified in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let set = runtime_fetch_set(qualified).expect("qualified fetch set");
            // Korean and Vietnamese run on Core ML on a Mac, so nothing else serves them there.
            let on_coreml = |unit: &str| {
                qualified == "macos-arm64"
                    && matches!(
                        unit,
                        "speech-ko-nano-ext" | "speech-vi-nano-ext" | "speech-worker-ko"
                    )
            };
            let coreml_count = set
                .iter()
                .filter(|f| f.unit() == "cohere-nano-coreml")
                .count();
            assert_eq!(
                coreml_count,
                if qualified == "macos-arm64" { 22 } else { 0 },
                "{qualified} cohere-nano-coreml members"
            );
            for (unit, expected_count) in expected_packs {
                let expected_count = if on_coreml(unit) { 0 } else { expected_count };
                let pack_count = set.iter().filter(|f| f.unit() == unit).count();
                assert_eq!(
                    pack_count, expected_count,
                    "{qualified} must admit exactly {expected_count} {unit} members"
                );
            }
            for (unit, version) in [("speech-worker", "v2"), ("speech-worker-ko", "v3")] {
                let workers: Vec<_> = set.iter().filter(|f| f.unit() == unit).collect();
                if on_coreml(unit) {
                    assert!(workers.is_empty(), "{qualified} must not admit {unit}");
                    continue;
                }
                assert_eq!(
                    workers.len(),
                    1,
                    "{qualified} must admit exactly its own speech-worker archive"
                );
                assert!(
                    workers[0]
                        .origin_key()
                        .contains(&format!("speech-worker-{version}-{qualified}")),
                    "{qualified} admitted wrong speech-worker key {}",
                    workers[0].origin_key()
                );
            }
        }
        for denied in ["android-aarch64", "ios-aarch64"] {
            let set = runtime_fetch_set(denied).expect("denied fetch set");
            for (unit, _) in expected_packs {
                assert!(
                    !set.iter().any(|f| f.unit() == unit),
                    "{denied} must deny {unit}"
                );
            }
            assert!(
                !set.iter().any(|f| matches!(
                    f.unit(),
                    "speech-worker" | "speech-worker-ko" | "cohere-nano-coreml"
                )),
                "{denied} must deny speech-worker and cohere-nano-coreml"
            );
        }
    }

    #[test]
    fn ocr_packs_fetch_set_allows_desktop_targets_and_denies_mobile() {
        for qualified in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let set = runtime_fetch_set(qualified).expect("qualified fetch set");
            for unit in OCR_PACK_UNITS {
                let count = set.iter().filter(|f| f.unit() == *unit).count();
                assert_eq!(count, 4, "{qualified} must admit all 4 {unit} members");
                assert!(
                    !bundled_ids(qualified).contains(unit),
                    "{qualified} must not bundle {unit}"
                );
            }
        }
        for denied in ["android-aarch64", "ios-aarch64"] {
            let set = runtime_fetch_set(denied).expect("denied fetch set");
            for unit in OCR_PACK_UNITS {
                assert!(
                    !set.iter().any(|f| f.unit() == *unit),
                    "{denied} must deny {unit}"
                );
            }
        }
    }

    #[test]
    fn cmp_utf16_code_units_ordering_oracle() {
        let u10000 = "\u{10000}";
        let ue000 = "\u{E000}";
        // In UTF-16 code units: 0xD800 < 0xE000, so u10000 < ue000.
        assert_eq!(cmp_utf16_code_units(u10000, ue000), Ordering::Less);
        // In UTF-8 bytes (&str cmp): 0xF0 > 0xEE, so u10000 > ue000.
        assert_eq!(u10000.cmp(ue000), Ordering::Greater);
    }

    #[test]
    fn macos_coreml_origin_keys_match_catalog_exact_rows() {
        let set = runtime_fetch_set("macos-arm64").unwrap();
        for unit in ["parakeet-coreml", "cohere-nano-coreml"] {
            let coreml_set_keys: BTreeSet<_> = set
                .iter()
                .filter(|f| f.unit() == unit)
                .map(RuntimeFetch::origin_key)
                .collect();

            let catalog_keys: BTreeSet<_> = catalog()
                .iter()
                .filter(|a| a.unit == unit)
                .map(|a| a.origin_key)
                .collect();

            assert_eq!(coreml_set_keys, catalog_keys, "{unit}");
        }
    }

    #[test]
    fn nvattest_origin_keys_match_authority_spec() {
        let authority = solstone_core_nvattest_authority::parse(
            solstone_core_nvattest_authority::AUTHORITY_JSON,
        )
        .expect("nvattest authority parses");

        for target in ["linux-x86_64", "linux-aarch64", "macos-arm64"] {
            let spec = solstone_core_nvattest_authority::artifact_spec(&authority, target)
                .expect("nvattest spec");
            // The verifier ships in the package, so it is never in the real set; with
            // nothing bundled, its candidate key still composes from the authority.
            let set = runtime_fetch_set(target).expect("fetch set");
            assert!(!set.iter().any(|f| f.unit() == "nvattest"), "{target}");
            let expected_key = format!("providers/nvattest/{}", spec.name);
            with_bundled_ids_override(target, &[], || {
                let set = runtime_fetch_set(target).expect("fetch set");
                let nvat_entries: Vec<_> = set.iter().filter(|f| f.unit() == "nvattest").collect();
                assert_eq!(
                    nvat_entries.len(),
                    1,
                    "expected exactly 1 nvattest candidate for {target}"
                );
                assert_eq!(nvat_entries[0].origin_key(), expected_key);
            });
        }

        for target in ["windows-x86_64", "windows-aarch64"] {
            let win_set = runtime_fetch_set(target).expect("windows fetch set");
            assert!(!win_set.iter().any(|f| f.unit() == "nvattest"));
        }

        for target in [
            "linux-x86_64",
            "linux-aarch64",
            "macos-arm64",
            "windows-x86_64",
            "windows-aarch64",
        ] {
            let set = runtime_fetch_set(target).expect("fetch set");
            for f in set {
                assert_ne!(f.unit(), "mlx-snapshot");
                assert!(!f.origin_key().contains("darwin-amd64"));
                assert!(!f.origin_key().contains("darwin_amd64"));
            }
        }
    }
}
