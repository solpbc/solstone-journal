// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deferred analysis settings and pure gate evaluation.
use jiff::civil::Time;
use serde_json::{Map, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeWindowSettings {
    pub enabled: bool,
    pub start: Time,
    pub end: Time,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayPowersaveSettings {
    pub enabled: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateSettings {
    pub time_window: TimeWindowSettings,
    pub display_powersave: DisplayPowersaveSettings,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessingSettings {
    pub deferred: bool,
    pub gate: GateSettings,
    pub unload_when_idle: bool,
    pub pause_on_battery: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayPowersaveReading {
    pub available: bool,
    pub asleep: bool,
    pub debounced: bool,
}
impl DisplayPowersaveReading {
    pub const UNAVAILABLE: Self = Self {
        available: false,
        asleep: false,
        debounced: false,
    };
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConditionState {
    pub enabled: bool,
    pub available: bool,
    pub open: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateState {
    pub open: bool,
    pub time_window: ConditionState,
    pub display_powersave: ConditionState,
}

impl ProcessingSettings {
    /// Whether an off-hours rule can ever open on this host.
    pub fn has_usable_rule(self, display_supported: bool) -> bool {
        let window = self.gate.time_window;
        (window.enabled && window.start != window.end)
            || (self.gate.display_powersave.enabled && display_supported)
    }
}

pub fn evaluate_time_window(settings: TimeWindowSettings, now: Time) -> ConditionState {
    let open = if settings.start < settings.end {
        now >= settings.start && now < settings.end
    } else if settings.start > settings.end {
        now >= settings.start || now < settings.end
    } else {
        false
    };
    ConditionState {
        enabled: settings.enabled,
        available: true,
        open,
    }
}
pub fn evaluate_display_powersave(
    settings: DisplayPowersaveSettings,
    reading: DisplayPowersaveReading,
) -> ConditionState {
    if !settings.enabled {
        return ConditionState {
            enabled: false,
            available: false,
            open: false,
        };
    }
    ConditionState {
        enabled: true,
        available: reading.available,
        open: reading.asleep && reading.debounced,
    }
}
pub fn evaluate_drain_gate(
    settings: ProcessingSettings,
    now: Time,
    reading: DisplayPowersaveReading,
) -> GateState {
    let time_window = evaluate_time_window(settings.gate.time_window, now);
    let display_powersave = evaluate_display_powersave(settings.gate.display_powersave, reading);
    GateState {
        open: [time_window, display_powersave]
            .into_iter()
            .any(|condition| condition.enabled && condition.available && condition.open),
        time_window,
        display_powersave,
    }
}
pub fn derive_drain_state(
    settings: ProcessingSettings,
    gate: &GateState,
    no_engine: bool,
) -> &'static str {
    if no_engine {
        "no_engine"
    } else if !settings.deferred {
        "realtime"
    } else if gate.open {
        "window_open"
    } else if [gate.time_window, gate.display_powersave]
        .into_iter()
        .any(|condition| condition.enabled && condition.available)
    {
        "waiting_for_window"
    } else {
        "no_active_condition"
    }
}

pub fn processing_settings(config: &Map<String, Value>) -> Result<ProcessingSettings, String> {
    validate_processing(config.get("processing"))?;
    let processing = config.get("processing").and_then(Value::as_object);
    let gate = processing
        .and_then(|value| value.get("gate"))
        .and_then(Value::as_object);
    let window = gate
        .and_then(|value| value.get("time_window"))
        .and_then(Value::as_object);
    let display = gate
        .and_then(|value| value.get("display_powersave"))
        .and_then(Value::as_object);
    Ok(ProcessingSettings {
        deferred: processing
            .and_then(|value| value.get("mode"))
            .and_then(Value::as_str)
            == Some("deferred"),
        gate: GateSettings {
            time_window: TimeWindowSettings {
                enabled: window
                    .and_then(|value| value.get("enabled"))
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
                start: parse_time(
                    window
                        .and_then(|value| value.get("start"))
                        .and_then(Value::as_str),
                )
                .unwrap_or_else(|| Time::constant(2, 0, 0, 0)),
                end: parse_time(
                    window
                        .and_then(|value| value.get("end"))
                        .and_then(Value::as_str),
                )
                .unwrap_or_else(|| Time::constant(6, 0, 0, 0)),
            },
            display_powersave: DisplayPowersaveSettings {
                enabled: display
                    .and_then(|value| value.get("enabled"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            },
        },
        unload_when_idle: processing
            .and_then(|value| value.get("unload_when_idle"))
            .and_then(Value::as_bool)
            .unwrap_or(true),
        pause_on_battery: processing
            .and_then(|value| value.get("pause_on_battery"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

fn parse_time(value: Option<&str>) -> Option<Time> {
    value.and_then(|value| Time::strptime("%H:%M", value).ok())
}

/// Structured validation failures for the `processing` settings section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessingValidationError {
    NotObject,
    HistoryConfirmedNotBoolean,
    InvalidMode,
    UnloadWhenIdleNotBoolean,
    PauseOnBatteryNotBoolean,
    GateNotObject,
    ConditionNotObject(&'static str),
    ConditionEnabledNotBoolean(&'static str),
    TimeWindowFieldFormat(&'static str),
}

impl std::fmt::Display for ProcessingValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotObject => f.write_str("processing must be an object"),
            Self::HistoryConfirmedNotBoolean => {
                f.write_str("processing history_confirmed must be a boolean")
            }
            Self::InvalidMode => f.write_str("processing mode must be realtime or deferred"),
            Self::UnloadWhenIdleNotBoolean => {
                f.write_str("processing unload_when_idle must be a boolean")
            }
            Self::PauseOnBatteryNotBoolean => {
                f.write_str("processing pause_on_battery must be a boolean")
            }
            Self::GateNotObject => f.write_str("processing gate must be an object"),
            Self::ConditionNotObject(name) => write!(f, "{name} must be an object"),
            Self::ConditionEnabledNotBoolean(name) => {
                write!(f, "{name}.enabled must be a boolean")
            }
            Self::TimeWindowFieldFormat(key) => write!(f, "time_window.{key} must be HH:MM"),
        }
    }
}

impl std::error::Error for ProcessingValidationError {}

/// Reject malformed supplied fields with a typed failure, while absent fields retain their defaults.
pub fn validate_processing_typed(value: Option<&Value>) -> Result<(), ProcessingValidationError> {
    let Some(value) = value else { return Ok(()) };
    let obj = value
        .as_object()
        .ok_or(ProcessingValidationError::NotObject)?;
    if obj
        .get("history_confirmed")
        .is_some_and(|value| !value.is_boolean())
    {
        return Err(ProcessingValidationError::HistoryConfirmedNotBoolean);
    }
    if obj
        .get("unload_when_idle")
        .is_some_and(|value| !value.is_boolean())
    {
        return Err(ProcessingValidationError::UnloadWhenIdleNotBoolean);
    }
    if obj
        .get("pause_on_battery")
        .is_some_and(|value| !value.is_boolean())
    {
        return Err(ProcessingValidationError::PauseOnBatteryNotBoolean);
    }
    if let Some(mode) = obj.get("mode")
        && !matches!(mode.as_str(), Some("realtime" | "deferred"))
    {
        return Err(ProcessingValidationError::InvalidMode);
    }
    if let Some(gate) = obj.get("gate") {
        let gate = gate
            .as_object()
            .ok_or(ProcessingValidationError::GateNotObject)?;
        for name in ["time_window", "display_powersave"] {
            if let Some(condition) = gate.get(name) {
                let condition = condition
                    .as_object()
                    .ok_or(ProcessingValidationError::ConditionNotObject(name))?;
                if condition
                    .get("enabled")
                    .is_some_and(|value| !value.is_boolean())
                {
                    return Err(ProcessingValidationError::ConditionEnabledNotBoolean(name));
                }
                if name == "time_window" {
                    for key in ["start", "end"] {
                        if let Some(value) = condition.get(key)
                            && (value.as_str().is_none_or(|s| s.len() != 5)
                                || parse_time(value.as_str()).is_none())
                        {
                            return Err(ProcessingValidationError::TimeWindowFieldFormat(key));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Reject malformed supplied fields, while absent fields retain their defaults.
pub fn validate_processing(value: Option<&Value>) -> Result<(), String> {
    validate_processing_typed(value).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_off_hours_rule_must_be_able_to_open_on_this_host() {
        let mut settings = processing_settings(&Map::new()).unwrap();
        settings.gate.display_powersave.enabled = false;
        settings.gate.time_window.enabled = true;
        settings.gate.time_window.end = settings.gate.time_window.start;
        assert!(!settings.has_usable_rule(true));
        settings.gate.display_powersave.enabled = true;
        assert!(!settings.has_usable_rule(false));
        assert!(settings.has_usable_rule(true));
        settings.gate.time_window.end = jiff::civil::time(12, 0, 0, 0);
        assert!(settings.has_usable_rule(false));
    }

    #[test]
    fn processing_windows_are_half_open_wrap_midnight_and_equal_means_closed() {
        for (start, end, samples) in [
            (
                "02:00",
                "06:00",
                [
                    ("01:59", false),
                    ("02:00", true),
                    ("05:59", true),
                    ("06:00", false),
                ],
            ),
            (
                "22:00",
                "02:00",
                [
                    ("21:59", false),
                    ("22:00", true),
                    ("01:59", true),
                    ("02:00", false),
                ],
            ),
            (
                "02:00",
                "02:00",
                [
                    ("00:00", false),
                    ("02:00", false),
                    ("12:00", false),
                    ("23:59", false),
                ],
            ),
        ] {
            let settings = TimeWindowSettings {
                enabled: true,
                start: parse_time(Some(start)).unwrap(),
                end: parse_time(Some(end)).unwrap(),
            };
            for (at, expected) in samples {
                assert_eq!(
                    evaluate_time_window(settings, parse_time(Some(at)).unwrap()).open,
                    expected,
                    "{start}–{end} at {at}"
                );
            }
        }
    }

    #[test]
    fn processing_gate_is_or_and_unavailable_or_disabled_never_opens_it() {
        let mut settings = processing_settings(&Map::new()).unwrap();
        settings.deferred = true;
        settings.gate.display_powersave.enabled = true;
        let noon = parse_time(Some("12:00")).unwrap();
        let asleep = DisplayPowersaveReading {
            available: true,
            asleep: true,
            debounced: true,
        };
        assert!(evaluate_drain_gate(settings, noon, asleep).open);
        assert!(
            !evaluate_drain_gate(
                settings,
                noon,
                DisplayPowersaveReading {
                    debounced: false,
                    ..asleep
                }
            )
            .open
        );
        assert!(
            !evaluate_drain_gate(
                settings,
                noon,
                DisplayPowersaveReading {
                    available: false,
                    ..asleep
                }
            )
            .open
        );
        assert!(
            evaluate_drain_gate(
                settings,
                parse_time(Some("03:00")).unwrap(),
                DisplayPowersaveReading::UNAVAILABLE
            )
            .open
        );
        settings.gate.time_window.enabled = false;
        settings.gate.display_powersave.enabled = false;
        let gate = evaluate_drain_gate(settings, noon, asleep);
        assert!(!gate.open);
        assert_eq!(
            derive_drain_state(settings, &gate, false),
            "no_active_condition"
        );
        settings.deferred = false;
        assert_eq!(derive_drain_state(settings, &gate, false), "realtime");
    }

    #[test]
    fn processing_settings_refuse_invalid_fields_but_keep_partial_defaults() {
        for value in [
            json!({"mode":"later"}),
            json!({"mode":true}),
            json!({"unload_when_idle":"yes"}),
            json!({"pause_on_battery":1}),
            json!({"gate":null}),
            json!({"gate":{"time_window":{"enabled":1}}}),
            json!({"gate":{"time_window":{"start":"25:00"}}}),
            json!({"gate":{"time_window":{"end":"2:00"}}}),
        ] {
            assert!(validate_processing(Some(&value)).is_err(), "{value}");
        }
        // The retired history rest is ignored wherever an older config left it.
        let retired = json!({"confidential_history_rest_seconds":"30"});
        assert!(validate_processing(Some(&retired)).is_ok());
        let config =
            json!({"processing":{"mode":"deferred","gate":{"time_window":{"start":"23:00"}}}});
        let settings = processing_settings(config.as_object().unwrap()).unwrap();
        assert!(settings.deferred);
        assert!(settings.unload_when_idle);
        assert!(!settings.pause_on_battery);
        assert_eq!(
            settings.gate.time_window.start,
            parse_time(Some("23:00")).unwrap()
        );
        assert_eq!(
            settings.gate.time_window.end,
            parse_time(Some("06:00")).unwrap()
        );
        let custom = json!({"processing":{"unload_when_idle":false,"pause_on_battery":true}});
        let custom_settings = processing_settings(custom.as_object().unwrap()).unwrap();
        assert!(!custom_settings.unload_when_idle);
        assert!(custom_settings.pause_on_battery);
    }
}
