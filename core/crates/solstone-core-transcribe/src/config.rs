// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Transcription configuration extracted from the journal's JSON object.

use std::path::Path;
use std::time::Duration;

use solstone_core_journal_config::{ConfigLoadError, JournalConfigRead, read_journal_config};
use solstone_core_system::stt_backend_choice::{STT_BACKENDS, configured_stt_backend};

/// Read the journal configuration used by the transcription stage.
pub(crate) fn read_transcribe_config(
    journal_path: &Path,
) -> Result<JournalConfigRead, ConfigLoadError> {
    read_journal_config(journal_path)
}

/// Read and validate the journal's optional transcription backend.
///
/// An invalid configured value is a hard error: silently treating it as
/// unset could execute a different privacy or resource lane than the journal
/// says it selected.
#[cfg(test)]
pub(crate) fn transcribe_backend(config: &JournalConfigRead) -> Result<Option<&str>, String> {
    transcribe_backend_in(solstone_core_cli_copy::ENGLISH, config)
}

pub(crate) fn transcribe_backend_in<'a>(
    locale: &str,
    config: &'a JournalConfigRead,
) -> Result<Option<&'a str>, String> {
    config.config.as_ref().map_or(Ok(None), |config| {
        configured_stt_backend(config).map_err(|_| {
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.config.backend",
                [("backends", &(STT_BACKENDS.join(", ")))],
            )
        })
    })
}

/// Whether confidential audio handling is enabled for transcription.
pub(crate) fn confidential_audio_enabled(config: &JournalConfigRead) -> bool {
    config
        .config
        .as_ref()
        .and_then(|root| root.get("transcribe"))
        .and_then(|transcribe| transcribe.as_object())
        .and_then(|transcribe| transcribe.get("confidential_audio"))
        .is_none_or(|value| value.as_bool().unwrap_or(false))
}

/// Whether voice-only transcription is on: only a JSON `true` turns it on.
pub(crate) fn owner_voice_only(config: &JournalConfigRead) -> bool {
    config
        .config
        .as_ref()
        .and_then(|root| root.get("transcribe"))
        .and_then(|transcribe| transcribe.get("owner_voice_only"))
        .is_some_and(|value| value == &serde_json::Value::Bool(true))
}

/// Minimum detected speech duration before processing continues.
pub(crate) fn min_speech_seconds(config: &JournalConfigRead) -> f64 {
    config
        .config
        .as_ref()
        .and_then(|root| root.get("transcribe"))
        .and_then(|transcribe| transcribe.as_object())
        .and_then(|transcribe| transcribe.get("min_speech_seconds"))
        .and_then(|value| value.as_f64())
        .unwrap_or(1.0)
}

/// Optional Parakeet C++ device preference.
pub(crate) fn parakeet_cpp_device(config: &JournalConfigRead) -> Option<String> {
    config
        .config
        .as_ref()
        .and_then(|root| root.get("transcribe"))
        .and_then(|transcribe| transcribe.as_object())
        .and_then(|transcribe| transcribe.get("parakeet-cpp"))
        .and_then(|parakeet| parakeet.as_object())
        .and_then(|parakeet| parakeet.get("device"))
        .and_then(|value| value.as_str())
        .map(str::to_owned)
}

/// CoreML Parakeet model version, falling back to the helper's v3 default.
pub(crate) fn parakeet_coreml_model_version(config: &JournalConfigRead) -> String {
    parakeet_coreml_value(config, "model_version")
        .filter(|value| *value == "v3")
        .unwrap_or("v3")
        .to_owned()
}

/// CoreML Parakeet helper deadline, falling back to 120 seconds for invalid values.
pub(crate) fn parakeet_coreml_timeout(config: &JournalConfigRead) -> Duration {
    parakeet_coreml_config(config)
        .and_then(|parakeet| parakeet.get("timeout_sec"))
        .and_then(|value| value.as_f64())
        .filter(|value| value.is_finite() && *value > 0.0)
        .map(Duration::from_secs_f64)
        .unwrap_or(Duration::from_secs(120))
}

fn parakeet_coreml_value<'a>(config: &'a JournalConfigRead, key: &str) -> Option<&'a str> {
    parakeet_coreml_config(config)
        .and_then(|parakeet| parakeet.get(key))
        .and_then(|value| value.as_str())
}

fn parakeet_coreml_config(
    config: &JournalConfigRead,
) -> Option<&serde_json::Map<String, serde_json::Value>> {
    config
        .config
        .as_ref()
        .and_then(|root| root.get("transcribe"))
        .and_then(|transcribe| transcribe.as_object())
        .and_then(|transcribe| transcribe.get("parakeet"))
        .and_then(|parakeet| parakeet.as_object())
}

#[cfg(test)]
mod tests {
    use super::{
        confidential_audio_enabled, min_speech_seconds, parakeet_coreml_model_version,
        parakeet_coreml_timeout, parakeet_cpp_device, read_transcribe_config, transcribe_backend,
    };
    use solstone_core_journal_config::JournalConfigRead;
    use std::fs;

    #[test]
    fn reads_absent_journal_config() {
        let temporary = tempfile::tempdir().unwrap();

        assert!(
            read_transcribe_config(temporary.path())
                .unwrap()
                .config
                .is_none()
        );
    }

    #[test]
    fn reads_present_journal_config() {
        let config = read_config("{\"confidential_audio\":false}");

        assert!(!confidential_audio_enabled(&config));
    }

    #[test]
    fn configured_backend_accepts_known_values_and_rejects_invalid_values() {
        assert_eq!(
            transcribe_backend(&read_config(r#"{"backend":"parakeet"}"#)).unwrap(),
            Some("parakeet")
        );
        assert!(transcribe_backend(&read_config(r#"{"backend":"cloud"}"#)).is_err());
        assert!(transcribe_backend(&read_config(r#"{"backend":7}"#)).is_err());
        assert_eq!(transcribe_backend(&read_config("{}")).unwrap(), None);
    }

    #[test]
    fn confidential_audio_defaults_true_and_invalid_values_fail_closed() {
        assert!(confidential_audio_enabled(&config(None)));
        assert!(!confidential_audio_enabled(&config(Some("false"))));
        assert!(!confidential_audio_enabled(&config(Some("\"enabled\""))));
    }

    #[test]
    fn min_speech_seconds_uses_valid_nondefault_and_rejects_invalid_values() {
        assert_eq!(min_speech_seconds(&config(None)), 1.0);
        assert_eq!(
            min_speech_seconds(&config_with("min_speech_seconds", "2.75")),
            2.75
        );
        assert_eq!(
            min_speech_seconds(&config_with("min_speech_seconds", "\"2.75\"")),
            1.0
        );
    }

    #[test]
    fn parakeet_cpp_device_reads_only_its_device_key() {
        assert_eq!(parakeet_cpp_device(&config(None)), None);
        assert_eq!(
            parakeet_cpp_device(&config_with_parakeet_cpp("\"gpu\"")),
            Some("gpu".to_owned())
        );
        assert_eq!(parakeet_cpp_device(&config_with_parakeet_cpp("1")), None);

        let config = read_config(
            r#"{"parakeet":{"device":"cpu","timeout_sec":10},"parakeet-cpp":{"timeout_sec":20}}"#,
        );
        assert_eq!(parakeet_cpp_device(&config), None);
    }

    #[test]
    fn parakeet_coreml_values_read_only_their_keys_and_validate_defaults() {
        let config = read_config(
            r#"{"parakeet":{"model_version":"v3","cache_dir":"/tmp/coreml-cache","timeout_sec":2.5},"parakeet-cpp":{"device":"cpu"}}"#,
        );

        assert_eq!(parakeet_coreml_model_version(&config), "v3");
        assert_eq!(parakeet_coreml_timeout(&config).as_millis(), 2_500);

        let legacy_v2 = read_config(r#"{"parakeet":{"model_version":"v2"}}"#);
        assert_eq!(parakeet_coreml_model_version(&legacy_v2), "v3");

        let invalid = read_config(
            r#"{"parakeet":{"model_version":"v1","cache_dir":"","timeout_sec":"zero"}}"#,
        );
        assert_eq!(parakeet_coreml_model_version(&invalid), "v3");
        assert_eq!(parakeet_coreml_timeout(&invalid).as_secs(), 120);
    }

    fn config(confidential_audio: Option<&str>) -> JournalConfigRead {
        let field = confidential_audio
            .map(|value| format!("\"confidential_audio\":{value}"))
            .unwrap_or_default();
        read_config(&format!("{{{field}}}"))
    }

    fn config_with(key: &str, value: &str) -> JournalConfigRead {
        read_config(&format!("{{\"{key}\":{value}}}"))
    }

    fn config_with_parakeet_cpp(device: &str) -> JournalConfigRead {
        read_config(&format!("{{\"parakeet-cpp\":{{\"device\":{device}}}}}"))
    }

    fn read_config(transcribe: &str) -> JournalConfigRead {
        let temporary = tempfile::tempdir().unwrap();
        let config_directory = temporary.path().join("config");
        fs::create_dir_all(&config_directory).unwrap();
        fs::write(
            config_directory.join("journal.json"),
            format!("{{\"transcribe\":{transcribe}}}"),
        )
        .unwrap();
        read_transcribe_config(temporary.path()).unwrap()
    }
}
