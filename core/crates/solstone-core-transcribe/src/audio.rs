// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Decoded-audio VAD and sound-tagging boundaries.

#[cfg(not(windows))]
use std::env;
use std::io;
#[cfg(not(windows))]
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(not(windows))]
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use solstone_core_observe_audio::{VadResult, write_f32le_exclusive};
#[cfg(not(windows))]
use solstone_core_system::process::{Disposition, LaunchError, launch};
use solstone_core_system_health::sanitize_os_bytes_for_terminal_bounded;

use crate::TranscribeError;
#[cfg(not(windows))]
use crate::resolve_model_asset;

#[cfg(not(windows))]
const VAD_BINARY_NAME: &str = "solstone-core-vad-analyze";
#[cfg(not(windows))]
const VAD_BINARY_ENV: &str = "SOLSTONE_VAD_BINARY";
const REQUEST_SCHEMA: &str = "solstone-vad-request-v2";
const RESPONSE_SCHEMA: &str = "solstone-vad-response-v1";
const ERROR_SCHEMA: &str = "solstone-vad-error-v1";
const SAMPLE_RATE_HZ: f64 = 16_000.0;
pub(crate) const DEFAULT_SPEECH_PAD_SECONDS: f64 = 0.4;
/// Name prefix of the scratch directory that holds one VAD pass's decoded audio.
pub(crate) const VAD_TEMP_PREFIX: &str = "solstone-transcribe-vad-";

#[cfg(all(feature = "embedded", unix))]
pub(crate) struct VadOutcome {
    pub(crate) vad: VadResult,
    pub(crate) boundary_clamped_pad_s: f64,
    pub(crate) speech_pad_s: f64,
}

/// Whether a recording meets the speech floor, restoring outer `speech_pad_ms`
/// lost to `[0, duration]` clamping on short recordings (`< min_speech + 2 * pad`)
/// without altering `>= min_speech + 2 * pad` recordings or relaxing the raw-speech bar.
pub(crate) fn speech_admitted(
    duration_s: f64,
    speech_duration_s: f64,
    boundary_clamped_pad_s: f64,
    speech_pad_s: f64,
    min_speech_seconds: f64,
) -> bool {
    if speech_duration_s >= min_speech_seconds {
        return true;
    }
    if speech_duration_s <= 0.0 || boundary_clamped_pad_s <= 0.0 {
        return false;
    }
    let short_ceiling = min_speech_seconds + 2.0 * speech_pad_s;
    if duration_s >= short_ceiling {
        return false;
    }
    let effective_samples = (speech_duration_s * SAMPLE_RATE_HZ).round()
        + (boundary_clamped_pad_s * SAMPLE_RATE_HZ).round();
    effective_samples / SAMPLE_RATE_HZ >= min_speech_seconds
}

/// Run the sibling VAD helper over decoded mono samples.
pub(crate) fn run_vad(
    audio: &[f32],
    min_speech_seconds: f64,
    #[cfg(windows)] generation: &solstone_core_system::process::ChildLaunchContext,
) -> Result<VadResult, TranscribeError> {
    #[cfg(not(windows))]
    let (model_path, binary) = (
        resolve_model_asset("firered_vad.onnx")?,
        resolve_vad_binary()?,
    );
    #[cfg(windows)]
    let (model_path, binary) = {
        let package =
            solstone_core_local::install::onnx_readiness::verified_windows_onnx_package_detail()
                .map_err(|detail| TranscribeError::VadBinary { detail })?;
        (package.firered_vad_model, package.vad_worker)
    };
    let temporary = tempfile::Builder::new()
        .prefix(VAD_TEMP_PREFIX)
        .tempdir()
        .map_err(|error| TranscribeError::VadTemporary {
            detail: crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error",
                [("error", &(error))],
            ),
        })?;
    let audio_path = temporary.path().join("audio.f32le");

    let write_result =
        write_f32le_exclusive(&audio_path, audio).map_err(|error| TranscribeError::VadTemporary {
            detail: crate::TranscribeDetail::from(&error)
                .context("journal.cli.transcribe.error.vad.write"),
        });
    if let Err(error) = write_result {
        let _ = temporary.close();
        return Err(error);
    }

    let request = vad_request(&audio_path, &model_path, min_speech_seconds)?;
    #[cfg(windows)]
    let temporary = std::sync::Arc::new(temporary);
    #[cfg(windows)]
    let mut resources = crate::windows_onnx::generation_resources(generation);
    #[cfg(windows)]
    resources.retain(temporary.clone());
    let result = invoke_vad_helper(
        &binary,
        &request,
        min_speech_seconds,
        #[cfg(windows)]
        resources,
    );
    // A failed helper run returns its error as is, before the input is released.
    #[cfg(windows)]
    let result = Ok(result?);
    #[cfg(windows)]
    let temporary =
        std::sync::Arc::try_unwrap(temporary).map_err(|_| TranscribeError::VadTemporary {
            detail: crate::TranscribeDetail::message("journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in", []),
        })?;
    let cleanup_result = temporary
        .close()
        .map_err(|error| TranscribeError::VadTemporary {
            detail: crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error",
                [("error", &(error))],
            ),
        });

    match result {
        Err(error) => Err(error),
        Ok(vad) => {
            cleanup_result?;
            Ok(vad)
        }
    }
}

/// Run the same VAD request and response contract in process.
#[cfg(all(feature = "embedded", unix))]
pub(crate) fn run_vad_embedded(
    audio: &[f32],
    min_speech_seconds: f64,
    models: &Path,
    scratch: &Path,
) -> Result<VadResult, TranscribeError> {
    run_vad_embedded_with_admission(audio, min_speech_seconds, models, scratch)
        .map(|outcome| outcome.vad)
}

/// Run the embedded VAD contract and retain boundary-clamped pad metadata for
/// single-unit short-recording admission.
#[cfg(all(feature = "embedded", unix))]
pub(crate) fn run_vad_embedded_with_admission(
    audio: &[f32],
    min_speech_seconds: f64,
    models: &Path,
    scratch: &Path,
) -> Result<VadOutcome, TranscribeError> {
    let model =
        crate::model_assets::verify_digest("firered_vad.onnx", models.join("firered_vad.onnx"))?;
    let temporary = tempfile::Builder::new()
        .prefix(VAD_TEMP_PREFIX)
        .tempdir_in(scratch)
        .map_err(|error| TranscribeError::VadTemporary {
            detail: error.to_string().into(),
        })?;
    let input = temporary.path().join("audio.f32le");
    write_f32le_exclusive(&input, audio).map_err(|error| TranscribeError::VadTemporary {
        detail: error.to_string().into(),
    })?;
    let request = vad_request(&input, &model, min_speech_seconds)?;
    let request = String::from_utf8(request).map_err(|error| TranscribeError::VadTemporary {
        detail: error.to_string().into(),
    })?;
    let response = solstone_core_vad_analyze::run_request(&request).map_err(|error| {
        TranscribeError::VadTemporary {
            detail: error.to_string().into(),
        }
    })?;
    let result = parse_vad_parts(&response.to_string(), Some(min_speech_seconds))
        .map(|(vad, boundary_clamped_pad_s, speech_pad_s)| VadOutcome {
            vad,
            boundary_clamped_pad_s,
            speech_pad_s,
        })
        .map_err(|detail| vad_contract_error(Some(0), response.to_string().as_bytes(), detail));
    temporary
        .close()
        .map_err(|error| TranscribeError::VadTemporary {
            detail: error.to_string().into(),
        })?;
    result
}

/// Sound tagging is intentionally best-effort.
pub(crate) fn tag_audio(
    audio: &[f32],
    journal_path: &Path,
    locale: &str,
) -> (
    Option<Value>,
    Option<solstone_core_local::install::capability_status::CapabilityStatus>,
) {
    solstone_core_sound_tags::tag_audio_in(locale, audio, journal_path)
}

/// Resolve the VAD helper using `SOLSTONE_VAD_BINARY` or the current executable's sibling.
#[cfg(not(windows))]
pub fn resolve_vad_binary() -> Result<PathBuf, TranscribeError> {
    let candidate = vad_binary_candidate_from(env::current_exe(), |name| env::var(name).ok())?;
    if candidate.is_file() {
        Ok(candidate)
    } else {
        Err(TranscribeError::VadBinary {
            detail: crate::TranscribeDetail::message(
                "journal.cli.doctor.vad.missing",
                [("path", &(candidate.display()))],
            ),
        })
    }
}

#[cfg(any(not(windows), test))]
pub(crate) fn vad_binary_candidate_from<F>(
    current_executable: Result<PathBuf, io::Error>,
    lookup_env: F,
) -> Result<PathBuf, TranscribeError>
where
    F: Fn(&str) -> Option<String>,
{
    vad_binary_candidate_from_in(
        current_executable,
        lookup_env,
        solstone_core_cli_copy::ENGLISH,
    )
}

/// Resolve the VAD helper from an executable path and environment lookup.
///
/// `lookup_env` is the single `SOLSTONE_VAD_BINARY` branch shared by transcription
/// and doctor. Pass `install_bin_dir.join("solstone-core")` as the executable to
/// use the journal-host bindir as the sibling directory.
#[cfg(not(windows))]
pub(crate) fn vad_binary_candidate_from_in<F>(
    current_executable: Result<PathBuf, io::Error>,
    lookup_env: F,
    _locale: &str,
) -> Result<PathBuf, TranscribeError>
where
    F: Fn(&str) -> Option<String>,
{
    let executable = current_executable.map_err(|error| TranscribeError::VadBinary {
        detail: crate::TranscribeDetail::message(
            "journal.cli.doctor.vad.executable",
            [("error", &error)],
        ),
    })?;
    let directory = executable
        .parent()
        .ok_or_else(|| TranscribeError::VadBinary {
            detail: crate::TranscribeDetail::message("journal.cli.doctor.vad.parent", []),
        })?;
    Ok(vad_binary_candidate(directory, lookup_env))
}

#[cfg(not(windows))]
fn vad_binary_candidate<F>(base_directory: &Path, lookup_env: F) -> PathBuf
where
    F: Fn(&str) -> Option<String>,
{
    match lookup_env(VAD_BINARY_ENV) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => base_directory.join(VAD_BINARY_NAME),
    }
}

fn vad_request(
    audio_path: &Path,
    model_path: &Path,
    min_speech_seconds: f64,
) -> Result<Vec<u8>, TranscribeError> {
    serde_json::to_vec(&json!({
        "schema": REQUEST_SCHEMA,
        "audio_f32le_path": audio_path,
        "models": { "firered_vad_onnx_path": model_path },
        "min_speech_seconds": min_speech_seconds,
    }))
    .map_err(|error| {
        vad_contract_error(
            None,
            b"",
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error",
                [("error", &(error))],
            ),
        )
    })
}

#[cfg(not(windows))]
fn invoke_vad_helper(
    binary: &Path,
    request: &[u8],
    min_speech_seconds: f64,
) -> Result<VadResult, TranscribeError> {
    let mut authority = launch(
        Disposition::InheritedParentScope,
        || {
            Command::new(binary)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
        },
        Box::new(|child, _timeout| child.kill().map_err(LaunchError::Terminate)),
    )
    .map_err(|error| TranscribeError::VadTemporary {
        detail: crate::TranscribeDetail::from(error).context_with(
            "journal.cli.transcribe.error.vad.launch.failed",
            [("path", &binary.display())],
        ),
    })?;
    authority
        .take_stdin()
        .ok_or_else(|| TranscribeError::VadTemporary {
            detail: crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable",
                [],
            ),
        })?
        .write_all(request)
        .map_err(|error| TranscribeError::VadTemporary {
            detail: crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.could.not.send.vad.request.error",
                [("error", &(error))],
            ),
        })?;
    let output = authority
        .wait_with_output()
        .map_err(|error| TranscribeError::VadTemporary {
            detail: crate::TranscribeDetail::from(error)
                .context("journal.cli.transcribe.error.vad.wait.failed"),
        })?;

    if output.status.success() {
        match json_line(&output.stdout, VadWireLine::Response) {
            Ok(line) => parse_vad_parts(line, Some(min_speech_seconds))
                .map(|(vad, _, _)| vad)
                .map_err(|detail| vad_contract_error(Some(0), &output.stdout, detail)),
            Err(detail) => Err(vad_contract_error(Some(0), &output.stdout, detail)),
        }
    } else if let Some(exit_code) = output.status.code() {
        Err(parse_vad_error(Some(exit_code), &output.stderr))
    } else {
        Err(vad_contract_error(
            None,
            &output.stderr,
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code",
                [],
            ),
        ))
    }
}

#[derive(Clone, Copy)]
enum VadWireLine {
    Response,
    Error,
}

fn json_line(bytes: &[u8], context: VadWireLine) -> Result<&str, crate::TranscribeDetail> {
    let text = std::str::from_utf8(bytes).map_err(|error| match context {
        VadWireLine::Response => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.vad.response.utf8",
            [("error", &(error))],
        ),
        VadWireLine::Error => crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.vad.error.utf8",
            [("error", &(error))],
        ),
    })?;
    let mut lines = text.lines();
    let line = lines
        .next()
        .filter(|line| !line.is_empty())
        .ok_or_else(|| match context {
            VadWireLine::Response => crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.response.empty",
                [],
            ),
            VadWireLine::Error => {
                crate::TranscribeDetail::message("journal.cli.transcribe.error.vad.error.empty", [])
            }
        })?;
    if lines.next().is_some() {
        return Err(match context {
            VadWireLine::Response => crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.response.many",
                [],
            ),
            VadWireLine::Error => {
                crate::TranscribeDetail::message("journal.cli.transcribe.error.vad.error.many", [])
            }
        });
    }
    Ok(line)
}

fn vad_contract_error(
    exit: Option<i32>,
    raw: &[u8],
    detail: crate::TranscribeDetail,
) -> TranscribeError {
    TranscribeError::VadResponse {
        helper_exit_code: exit,
        stderr: sanitize_os_bytes_for_terminal_bounded(raw),
        detail,
    }
}

#[cfg(test)]
fn parse_vad_response(line: &str) -> Result<VadResult, crate::TranscribeDetail> {
    parse_vad_parts(line, None).map(|(vad, _, _)| vad)
}

fn parse_vad_parts(
    line: &str,
    min_speech_seconds: Option<f64>,
) -> Result<(VadResult, f64, f64), crate::TranscribeDetail> {
    let value: Value = serde_json::from_str(line).map_err(|error| {
        crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.vad.vad.response.was.not.json.error",
            [("error", &(error))],
        )
    })?;
    let object = value.as_object().ok_or_else(|| {
        crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.vad.vad.response.must.be.an.object",
            [],
        )
    })?;
    if required_string(object, "schema")? != RESPONSE_SCHEMA {
        return Err(crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema",
            [],
        ));
    }
    let duration_s = required_f64(object, "duration")?;
    let speech_duration_s = required_f64(object, "speech_duration")?;
    let boundary_clamped_pad_s = optional_f64(object, "boundary_clamped_pad_duration", 0.0)?;
    let speech_pad_s = optional_f64(object, "speech_pad_duration", DEFAULT_SPEECH_PAD_SECONDS)?;
    let effective_min = match min_speech_seconds {
        Some(min) => Some(min),
        None => match object.get("min_speech_seconds") {
            None | Some(Value::Null) => None,
            Some(_) => Some(required_f64(object, "min_speech_seconds")?),
        },
    };
    let raw_has_speech = object
        .get("has_speech")
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech",
                [],
            )
        })?;
    let has_speech = raw_has_speech
        || effective_min.is_some_and(|min| {
            speech_admitted(
                duration_s,
                speech_duration_s,
                boundary_clamped_pad_s,
                speech_pad_s,
                min,
            )
        });
    let speech = object
        .get("speech")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.response.has.no.speech.array",
                [],
            )
        })?;
    let speech_segments = speech
        .iter()
        .map(parse_speech_segment)
        .collect::<Result<Vec<_>, _>>()?;

    Ok((
        VadResult {
            duration_s,
            speech_duration_s,
            has_speech,
            speech_segments,
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        },
        boundary_clamped_pad_s,
        speech_pad_s,
    ))
}

fn parse_speech_segment(value: &Value) -> Result<(f64, f64), crate::TranscribeDetail> {
    let object = value.as_object().ok_or_else(|| {
        crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object",
            [],
        )
    })?;
    let start = required_sample_index(object, "start")?;
    let end = required_sample_index(object, "end")?;
    if end < start {
        return Err(crate::TranscribeDetail::message(
            "journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts",
            [],
        ));
    }
    Ok((start as f64 / SAMPLE_RATE_HZ, end as f64 / SAMPLE_RATE_HZ))
}

fn required_string<'a>(
    object: &'a serde_json::Map<String, Value>,
    field: &str,
) -> Result<&'a str, crate::TranscribeDetail> {
    object
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field",
                [("field", &(field))],
            )
        })
}

fn required_f64(
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> Result<f64, crate::TranscribeDetail> {
    object
        .get(field)
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite() && *value >= 0.0)
        .ok_or_else(|| {
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field",
                [("field", &(field))],
            )
        })
}

fn optional_f64(
    object: &serde_json::Map<String, Value>,
    field: &str,
    default: f64,
) -> Result<f64, crate::TranscribeDetail> {
    match object.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_f64()
            .filter(|number| number.is_finite() && *number >= 0.0)
            .ok_or_else(|| {
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field",
                    [("field", &(field))],
                )
            }),
    }
}

fn required_sample_index(
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> Result<usize, crate::TranscribeDetail> {
    object
        .get(field)
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| {
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index",
                [("field", &(field))],
            )
        })
}

fn parse_vad_error(exit: Option<i32>, stderr: &[u8]) -> TranscribeError {
    let Some(exit_code) = exit else {
        return vad_contract_error(
            None,
            stderr,
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code",
                [],
            ),
        );
    };
    let line = match json_line(stderr, VadWireLine::Error) {
        Ok(line) => line,
        Err(detail) => return vad_contract_error(Some(exit_code), stderr, detail),
    };
    let value: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(error) => {
            return vad_contract_error(
                Some(exit_code),
                stderr,
                crate::TranscribeDetail::message(
                    "journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error",
                    [("error", &(error))],
                ),
            );
        }
    };
    let Some(object) = value.as_object() else {
        return vad_contract_error(
            Some(exit_code),
            stderr,
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object",
                [],
            ),
        );
    };
    let (Some(schema), Some(reason), Some(detail)) = (
        object.get("schema").and_then(Value::as_str),
        object.get("reason").and_then(Value::as_str),
        object.get("detail").and_then(Value::as_str),
    ) else {
        return vad_contract_error(
            Some(exit_code),
            stderr,
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail",
                [],
            ),
        );
    };
    if schema != ERROR_SCHEMA || reason.is_empty() || detail.is_empty() {
        return vad_contract_error(
            Some(exit_code),
            stderr,
            crate::TranscribeDetail::message(
                "journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema",
                [],
            ),
        );
    }
    TranscribeError::VadHelper {
        helper_exit_code: exit_code,
        reason: reason.to_owned(),
        detail: detail.into(),
    }
}

#[cfg(windows)]
pub(crate) fn vad_binary_candidate_from_in<F>(
    current_executable: Result<PathBuf, io::Error>,
    _lookup_env: F,
    _locale: &str,
) -> Result<PathBuf, TranscribeError>
where
    F: Fn(&str) -> Option<String>,
{
    let executable = current_executable.map_err(|error| TranscribeError::VadBinary {
        detail: crate::TranscribeDetail::message(
            "journal.cli.doctor.vad.executable",
            [("error", &error)],
        ),
    })?;
    let binary =
        solstone_core_local::install::onnx_readiness::verified_windows_onnx_package_detail()
            .map_err(|detail| TranscribeError::VadBinary { detail })?
            .vad_worker;
    if !executable
        .parent()
        .zip(binary.parent())
        .is_some_and(|(requested, declared)| {
            solstone_core_local::install::windows_member_path::matches_declared_member_path(
                requested, declared,
            )
        })
    {
        return Err(TranscribeError::VadBinary {
            detail: crate::TranscribeDetail::message("journal.cli.doctor.vad.layout", []),
        });
    }
    Ok(binary)
}

#[cfg(windows)]
fn invoke_vad_helper(
    binary: &Path,
    request: &[u8],
    min_speech_seconds: f64,
    resources: solstone_core_system::process::BoundedHelperResources,
) -> Result<VadResult, TranscribeError> {
    use crate::windows_onnx::{
        ONNX_STDERR_LIMIT, ONNX_STDIN_LIMIT, ONNX_STDOUT_LIMIT, OnnxHelper, run_onnx_helper,
    };
    use solstone_core_system::process::BoundedHelperBudget;
    let output = run_onnx_helper(
        OnnxHelper::Vad,
        binary,
        request,
        BoundedHelperBudget {
            timeout: std::time::Duration::from_secs(2400),
            stdin_limit_bytes: ONNX_STDIN_LIMIT,
            stdout_limit_bytes: ONNX_STDOUT_LIMIT,
            stderr_limit_bytes: ONNX_STDERR_LIMIT,
        },
        resources,
    )
    .map_err(|error| TranscribeError::VadTemporary {
        detail: error.into_detail(),
    })?;
    if output.exit_code == 0 {
        json_line(&output.stdout, VadWireLine::Response)
            .and_then(|line| parse_vad_parts(line, Some(min_speech_seconds)))
            .map(|(vad, _, _)| vad)
            .map_err(|detail| vad_contract_error(Some(0), &output.stdout, detail))
    } else {
        Err(parse_vad_error(Some(output.exit_code), &output.stderr))
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    #[cfg(not(windows))]
    use std::path::PathBuf;

    use super::{
        ERROR_SCHEMA, RESPONSE_SCHEMA, parse_vad_error, parse_vad_response,
        vad_binary_candidate_from,
    };
    use crate::TranscribeError;
    use serde_json::json;

    #[cfg(not(windows))]
    use super::{VAD_BINARY_ENV, VAD_BINARY_NAME};

    #[test]
    #[cfg(not(windows))]
    fn vad_binary_env_override_is_used_verbatim() {
        let candidate = vad_binary_candidate_from(
            Ok(PathBuf::from("/runtime/bin/solstone-transcribe")),
            |name| {
                assert_eq!(name, VAD_BINARY_ENV);
                Some("/custom/vad-helper".to_owned())
            },
        )
        .unwrap();

        assert_eq!(candidate, PathBuf::from("/custom/vad-helper"));
    }

    #[test]
    #[cfg(not(windows))]
    fn vad_binary_lookup_uses_current_executable_sibling_directory() {
        let candidate = vad_binary_candidate_from(
            Ok(PathBuf::from("/runtime/bin/solstone-transcribe")),
            |_| None,
        )
        .unwrap();

        assert_eq!(
            candidate,
            PathBuf::from("/runtime/bin").join(VAD_BINARY_NAME)
        );
    }

    #[test]
    fn vad_response_converts_sample_indices_to_seconds() {
        let result = parse_vad_response(
            &json!({
                "schema": RESPONSE_SCHEMA,
                "duration": 2.0,
                "speech_duration": 0.75,
                "has_speech": true,
                "speech": [{"start": 16000, "end": 28000}],
            })
            .to_string(),
        )
        .unwrap();

        assert_eq!(result.duration_s, 2.0);
        assert_eq!(result.speech_duration_s, 0.75);
        assert!(result.has_speech);
        assert_eq!(result.speech_segments, vec![(1.0, 1.75)]);
        assert_eq!(result.noisy_rms, None);
    }

    #[test]
    fn short_recording_boundary_clamped_pad_admission_preserves_long_clip_and_noise_floor() {
        // Standalone 0.50 s recording with 0.30 s raw speech (clamped pad 0.70 s -> 1.20 s >= 1.0).
        let short_speech = super::parse_vad_parts(
            &json!({
                "schema": RESPONSE_SCHEMA,
                "duration": 0.50,
                "min_speech_seconds": 1.0,
                "speech_duration": 0.50,
                "boundary_clamped_pad_duration": 0.70,
                "speech_pad_duration": 0.40,
                "has_speech": false,
                "speech": [{"start": 0, "end": 8000}],
            })
            .to_string(),
            Some(1.0),
        )
        .unwrap()
        .0;
        assert!(short_speech.has_speech);

        // 1.19 s EOF-clamped turn (0.55 s raw speech, 0.95 s padded + 0.40 s clamped right).
        let eof_clamped = super::parse_vad_parts(
            &json!({
                "schema": RESPONSE_SCHEMA,
                "duration": 1.19,
                "min_speech_seconds": 1.0,
                "speech_duration": 0.95,
                "boundary_clamped_pad_duration": 0.40,
                "speech_pad_duration": 0.40,
                "has_speech": false,
                "speech": [{"start": 3840, "end": 19040}],
            })
            .to_string(),
            Some(1.0),
        )
        .unwrap()
        .0;
        assert!(eof_clamped.has_speech);

        // 0.50 s silence stays rejected.
        let silence = super::parse_vad_parts(
            &json!({
                "schema": RESPONSE_SCHEMA,
                "duration": 0.50,
                "min_speech_seconds": 1.0,
                "speech_duration": 0.0,
                "boundary_clamped_pad_duration": 0.0,
                "speech_pad_duration": 0.40,
                "has_speech": false,
                "speech": [],
            })
            .to_string(),
            Some(1.0),
        )
        .unwrap()
        .0;
        assert!(!silence.has_speech);

        // 0.50 s recording with only 0.10 s raw glitch (padded 0.50 + clamped 0.40 = 0.90 < 1.0) stays rejected.
        let glitch = super::parse_vad_parts(
            &json!({
                "schema": RESPONSE_SCHEMA,
                "duration": 0.50,
                "min_speech_seconds": 1.0,
                "speech_duration": 0.50,
                "boundary_clamped_pad_duration": 0.40,
                "speech_pad_duration": 0.40,
                "has_speech": false,
                "speech": [{"start": 0, "end": 8000}],
            })
            .to_string(),
            Some(1.0),
        )
        .unwrap()
        .0;
        assert!(!glitch.has_speech);

        // >= 1.8 s recording with 0.95 s speech touching BOF stays rejected (zero behavior change).
        let long_recording = super::parse_vad_parts(
            &json!({
                "schema": RESPONSE_SCHEMA,
                "duration": 10.0,
                "min_speech_seconds": 1.0,
                "speech_duration": 0.95,
                "boundary_clamped_pad_duration": 0.40,
                "speech_pad_duration": 0.40,
                "has_speech": false,
                "speech": [{"start": 0, "end": 15200}],
            })
            .to_string(),
            Some(1.0),
        )
        .unwrap()
        .0;
        assert!(!long_recording.has_speech);

        // Legacy payload omitting or nulling optional pad fields falls back cleanly.
        let legacy = super::parse_vad_parts(
            &json!({
                "schema": RESPONSE_SCHEMA,
                "duration": 0.50,
                "speech_duration": 0.50,
                "boundary_clamped_pad_duration": null,
                "has_speech": false,
                "speech": [{"start": 0, "end": 8000}],
            })
            .to_string(),
            Some(1.0),
        )
        .unwrap()
        .0;
        assert!(!legacy.has_speech);

        // Present-but-malformed optional pad fields fail contract validation.
        for bad in [json!(-0.1), json!("0.4"), json!(true)] {
            assert!(
                super::parse_vad_parts(
                    &json!({
                        "schema": RESPONSE_SCHEMA,
                        "duration": 0.50,
                        "speech_duration": 0.50,
                        "boundary_clamped_pad_duration": bad,
                        "has_speech": false,
                        "speech": [],
                    })
                    .to_string(),
                    Some(1.0),
                )
                .is_err()
            );
            assert!(
                super::parse_vad_parts(
                    &json!({
                        "schema": RESPONSE_SCHEMA,
                        "duration": 0.50,
                        "speech_duration": 0.50,
                        "speech_pad_duration": bad,
                        "has_speech": false,
                        "speech": [],
                    })
                    .to_string(),
                    Some(1.0),
                )
                .is_err()
            );
        }
    }

    #[test]
    fn vad_usage_error_is_a_driver_failure() {
        let error = helper_error(64);

        assert_eq!(error.exit_code(), 1);
    }

    #[test]
    fn vad_unavailable_error_defers() {
        let error = helper_error(69);

        assert_eq!(error.exit_code(), 69);
    }

    #[test]
    fn vad_tempfail_error_is_retryable() {
        let error = helper_error(75);

        assert_eq!(error.exit_code(), 75);
    }

    fn helper_error(exit_code: i32) -> TranscribeError {
        let error = parse_vad_error(
            Some(exit_code),
            json!({
                "schema": ERROR_SCHEMA,
                "reason": "injected",
                "detail": "injected helper failure",
            })
            .to_string()
            .as_bytes(),
        );
        assert!(matches!(error, TranscribeError::VadHelper { .. }));
        let rendered = error.to_string();
        assert!(
            rendered.contains(&format!("exit {exit_code}")),
            "{rendered}"
        );
        error
    }

    fn assert_retains_exit(error: TranscribeError, exit: i32, stderr_needle: &str) {
        match &error {
            TranscribeError::VadResponse {
                helper_exit_code,
                stderr,
                ..
            } => {
                assert_eq!(*helper_exit_code, Some(exit));
                assert!(
                    stderr.contains(stderr_needle),
                    "stderr {stderr:?} missing {stderr_needle:?}"
                );
            }
            other => panic!("expected VadResponse, got {other:?}"),
        }
        assert_eq!(error.exit_code(), 1);
        let rendered = error.to_string();
        assert_eq!(rendered.lines().count(), 1, "{rendered}");
    }

    #[test]
    fn malformed_vad_stderr_retains_helper_exit_code() {
        assert_retains_exit(parse_vad_error(Some(42), b"not-json"), 42, "not-json");
    }

    #[test]
    fn invalid_utf8_stderr_retains_helper_exit_code() {
        assert_retains_exit(parse_vad_error(Some(7), b"bad\xffstderr"), 7, "\\xff");
    }

    #[test]
    fn empty_stderr_retains_helper_exit_code() {
        let error = parse_vad_error(Some(3), b"");
        assert_retains_exit(error, 3, "");
        let rendered = parse_vad_error(Some(3), b"").to_string();
        assert!(rendered.contains("exit 3"), "{rendered}");
        assert!(
            rendered.contains("VAD error response was empty"),
            "{rendered}"
        );
        assert!(
            !rendered.ends_with(": "),
            "empty stderr must not leave a dangling colon: {rendered}"
        );
        assert_eq!(rendered.lines().count(), 1, "{rendered}");
    }

    #[test]
    fn multiline_stderr_retains_helper_exit_code() {
        assert_retains_exit(parse_vad_error(Some(11), b"one\ntwo\n"), 11, "one");
    }

    #[test]
    fn non_object_json_stderr_retains_helper_exit_code() {
        assert_retains_exit(parse_vad_error(Some(5), b"[1]"), 5, "[1]");
    }

    #[test]
    fn missing_fields_stderr_retains_helper_exit_code() {
        assert_retains_exit(parse_vad_error(Some(8), b"{\"schema\":\"x\"}"), 8, "schema");
    }

    #[test]
    fn schema_invalid_stderr_retains_helper_exit_code() {
        let body = json!({
            "schema": "wrong",
            "reason": "injected",
            "detail": "injected",
        })
        .to_string();
        assert_retains_exit(parse_vad_error(Some(9), body.as_bytes()), 9, "wrong");
    }

    #[test]
    fn signal_termination_has_no_exit_code_and_keeps_stderr() {
        let error = parse_vad_error(None, b"killed\n");
        match &error {
            TranscribeError::VadResponse {
                helper_exit_code,
                stderr,
                detail,
            } => {
                assert_eq!(*helper_exit_code, None);
                assert!(stderr.contains("killed"), "{stderr}");
                assert!(
                    detail
                        .to_string()
                        .contains("terminated without an exit code"),
                    "{detail}"
                );
            }
            other => panic!("expected VadResponse, got {other:?}"),
        }
        assert_eq!(error.exit_code(), 1);
        let rendered = error.to_string();
        assert!(rendered.contains("no exit code"), "{rendered}");
        assert_eq!(rendered.lines().count(), 1, "{rendered}");
    }

    #[test]
    fn hostile_stderr_display_is_one_sanitized_record() {
        let error = parse_vad_error(Some(12), b"bad\n\r\x1b[31mtext");
        let rendered = error.to_string();
        assert_eq!(rendered.lines().count(), 1, "{rendered}");
        assert!(!rendered.contains('\n'), "{rendered:?}");
        assert!(!rendered.contains('\r'), "{rendered:?}");
        assert!(!rendered.contains('\x1b'), "{rendered:?}");
        assert!(rendered.contains("\\n"), "{rendered}");
        assert!(rendered.contains("\\r"), "{rendered}");
        assert!(rendered.contains("\\x1b"), "{rendered}");
    }

    #[test]
    fn oversize_stderr_is_capped_at_2048_scalars() {
        let error = parse_vad_error(Some(4), "a".repeat(3000).as_bytes());
        let TranscribeError::VadResponse { stderr, .. } = &error else {
            panic!("expected VadResponse, got {error:?}");
        };
        assert!(stderr.contains("…[truncated]"), "{stderr}");
        assert!(stderr.chars().count() <= 2048, "{}", stderr.chars().count());
        let rendered = error.to_string();
        assert_eq!(rendered.lines().count(), 1, "{rendered}");
    }

    #[test]
    fn vad_binary_current_executable_failure_is_typed() {
        let error =
            vad_binary_candidate_from(Err(io::Error::other("injected")), |_| None).unwrap_err();

        assert!(matches!(error, TranscribeError::VadBinary { .. }));
        assert_eq!(error.exit_code(), 78);
    }
}
