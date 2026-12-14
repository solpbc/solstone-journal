// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Signal {
    Person,
    Ring,
    Visitor,
    Door,
    Cover,
    Lock,
    BinaryLock,
    Alarm,
    Safety(&'static str),
    Ups,
    Grid,
}

fn classify(id: &str, entry: &Value, attrs: &Value) -> Option<Signal> {
    use Signal::*;
    let platform = field(entry, "platform");
    let key = field(entry, "translation_key");
    let class = field(attrs, "device_class");
    Some(match (id.split_once('.')?.0, class) {
        ("person", _) => Person,
        ("event", "doorbell") => Ring,
        ("binary_sensor", _) if platform == "reolink" && key == "visitor" => Visitor,
        ("binary_sensor", "door" | "garage_door") => Door,
        ("cover", "door" | "garage") => Cover,
        ("lock", _) => Lock,
        ("binary_sensor", "lock") => BinaryLock,
        ("alarm_control_panel", _) => Alarm,
        ("sensor", _) if platform == "nut" && key == "ups_status" => Ups,
        ("binary_sensor", _) if platform == "powerwall" && key == "grid_status" => Grid,
        ("binary_sensor", "moisture") if platform != "rachio" => Safety("moisture"),
        ("binary_sensor", "gas") => Safety("gas"),
        ("binary_sensor", "smoke") => Safety("smoke"),
        ("binary_sensor", "carbon_monoxide") => Safety("carbon monoxide"),
        _ => return None,
    })
}
fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| {
            !c.is_control() && !matches!(*c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
        .take(128)
        .collect::<String>()
        .trim()
        .to_owned()
}
fn literal(s: &str) -> String {
    clean(s)
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace(['\\', '*', '_', '[', ']', '`', '#', '|'], " ")
}

#[derive(Clone, Debug)]
pub(super) struct Entity {
    pub key: String,
    pub id: String,
    pub label: String,
    pub signal: Signal,
    pub current: String,
    pub changed: i64,
    pub binding: Option<String>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub(super) struct Person {
    pub key: String,
    pub id: String,
    pub name: String,
    pub matched: bool,
    pub tracked: bool,
    pub binding: String,
}
pub(super) struct Inventory {
    pub user: String,
    pub people: Vec<Person>,
    pub entities: Vec<Entity>,
}

fn binding(attrs: &Value) -> String {
    digest(&format!(
        "{}:{}",
        field(attrs, "id"),
        field(attrs, "user_id")
    ))
}

pub(super) fn inventory(
    user: String,
    registry: &[Value],
    areas: &[Value],
    devices: &[Value],
    states: &Value,
) -> Result<Inventory> {
    if user.is_empty() || !states.is_object() {
        return Err(Error::Response);
    }
    let areas: HashMap<_, _> = areas
        .iter()
        .map(|a| (field(a, "area_id"), field(a, "name")))
        .collect();
    let devices: HashMap<_, _> = devices
        .iter()
        .map(|d| (field(d, "id"), field(d, "area_id")))
        .collect();
    let mut people = vec![];
    let mut entities = vec![];
    for entry in registry {
        let id = field(entry, "entity_id");
        let row = &states[id];
        let attrs = &row["a"];
        let Some(signal) = classify(id, entry, attrs) else {
            continue;
        };
        if !row["s"].is_string() || field(entry, "id").is_empty() {
            continue;
        }
        let area = entry["area_id"]
            .as_str()
            .or_else(|| devices.get(field(entry, "device_id")).copied())
            .and_then(|a| areas.get(a));
        let name = attrs["friendly_name"].as_str().unwrap_or(id);
        let mut label = clean(name);
        let key = digest(field(entry, "id"));
        if signal == Signal::Person {
            if field(attrs, "id").is_empty() {
                continue;
            }
            people.push(Person {
                key: key.clone(),
                id: id.into(),
                name: label.clone(),
                matched: field(attrs, "user_id") == user,
                tracked: attrs["device_trackers"]
                    .as_array()
                    .is_some_and(|a| !a.is_empty()),
                binding: binding(attrs),
            });
        } else if let Some(area) = area.filter(|s| !s.is_empty() && !name.contains(**s)) {
            label = format!("{label} ({})", clean(area));
        }
        entities.push(Entity {
            key,
            id: id.into(),
            label,
            signal,
            binding: (signal == Signal::Person).then(|| binding(attrs)),
            current: field(row, "s").into(),
            changed: (row["lc"].as_f64().ok_or(Error::Response)? * 1_000_000.0).round() as i64,
        });
    }
    Ok(Inventory {
        user,
        people,
        entities,
    })
}
pub(super) struct Moment {
    pub at: i64,
    pub state: String,
    pub text: String,
}

impl Entity {
    fn normalize(&self, s: &str) -> Option<String> {
        use Signal::*;
        if matches!(s, "unknown" | "unavailable" | "") {
            return None;
        }
        let value = match self.signal {
            Person => match s {
                "home" => "home",
                "not_home" => "away",
                _ => return Some(literal(s)),
            },
            Door | Cover => match s {
                "on" | "open" => "open",
                "off" | "closed" => "closed",
                _ => return None,
            },
            Lock => match s {
                "locked" | "unlocked" | "jammed" => s,
                "open" => "latch released",
                _ => return None,
            },
            BinaryLock => match s {
                "on" => "unlocked",
                "off" => "locked",
                _ => return None,
            },
            Alarm => match s {
                "armed_home"
                | "armed_away"
                | "armed_night"
                | "armed_vacation"
                | "armed_custom_bypass"
                | "disarmed"
                | "triggered" => return Some(s.replace('_', " ")),
                _ => return None,
            },
            Safety(kind) => match s {
                "on" => return Some(format!("{kind} detected")),
                "off" => "clear",
                _ => return None,
            },
            Ups => {
                let words = s.split_whitespace().collect::<Vec<_>>();
                if words.contains(&"TEST") {
                    return None;
                }
                match (words.contains(&"OL"), words.contains(&"OB")) {
                    (true, false) => "on mains power",
                    (false, true) => "on battery",
                    _ => return None,
                }
            }
            Grid => match s {
                "on" => "on grid",
                "off" => "off grid",
                _ => return None,
            },
            Visitor => match s {
                "on" => "ring",
                "off" => "idle",
                _ => return None,
            },
            Ring => return None,
        };
        Some(value.into())
    }

    pub fn translate(&self, rows: &[Value], start: i64, end: i64) -> Result<Vec<Moment>> {
        let mut previous = None;
        let mut out = vec![];
        let mut last = 0;
        for row in rows {
            let mut at = micros(field(row, "last_changed"))?;
            if at < last || at > end || field(row, "entity_id") != self.id {
                return Err(Error::Response);
            }
            last = at;
            if self
                .binding
                .as_ref()
                .is_some_and(|expected| *expected != binding(&row["attributes"]))
            {
                previous = None;
                continue;
            }
            let raw = row["state"].as_str().ok_or(Error::Response)?;
            let state = if self.signal == Signal::Ring {
                if field(&row["attributes"], "event_type") != "ring"
                    || matches!(raw, "unknown" | "unavailable")
                {
                    continue;
                }
                at = micros(raw)?;
                if at > end {
                    return Err(Error::Response);
                }
                if at < start {
                    continue;
                }
                "ring".to_owned()
            } else {
                if matches!(
                    raw,
                    "opening"
                        | "closing"
                        | "locking"
                        | "unlocking"
                        | "pending"
                        | "arming"
                        | "disarming"
                ) {
                    continue;
                }
                let current = self.normalize(raw);
                let old = std::mem::replace(&mut previous, current.clone());
                let (Some(old), Some(next)) = (old, current) else {
                    continue;
                };
                if old == next || at < start || next == "idle" {
                    continue;
                }
                next
            };
            let label = literal(&self.label);
            let text = format!("Home Assistant · {label} · {state}");
            out.push(Moment { at, state, text });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn states(signal: Signal, values: &[&str]) -> Vec<String> {
        let e = Entity {
            signal,
            id: "example".into(),
            key: "fixture".into(),
            label: "front".into(),
            current: String::new(),
            changed: 0,
            binding: None,
        };
        let rows=values.iter().enumerate().map(|(i,v)|json!({"entity_id":"example","last_changed":stamp(i as i64).unwrap(),"state":v})).collect::<Vec<_>>();
        e.translate(&rows, 0, 100)
            .unwrap()
            .into_iter()
            .map(|m| m.state)
            .collect()
    }
    #[test]
    fn reused_person_name_resets_the_baseline() {
        let e = Entity {
            signal: Signal::Person,
            id: "person.a".into(),
            label: "A".into(),
            key: "key".into(),
            current: "home".into(),
            changed: 0,
            binding: Some(binding(&json!({"id":"a","user_id":"x"}))),
        };
        let rows=[("a","home"),("other","work"),("a","not_home"),("a","home")].into_iter().enumerate().map(|(t,(id,state))|json!({"entity_id":e.id,"attributes":{"id":id,"user_id":"x"},"state":state,"last_changed":stamp(t as i64).unwrap()})).collect::<Vec<_>>();
        let changes = e.translate(&rows, 0, 5).unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].at, 3);
    }
    #[test]
    fn known_edges_only() {
        use Signal::*;
        assert_eq!(
            states(
                Person,
                &[
                    "unknown",
                    "home",
                    "home",
                    "not_home",
                    "Studio",
                    "unavailable",
                    "home"
                ]
            ),
            ["away", "Studio"]
        );
        assert_eq!(
            states(
                Ups,
                &[
                    "OL",
                    "OL CHRG",
                    "OB DISCHRG",
                    "OL",
                    "OL OB",
                    "OB",
                    "TEST OB"
                ]
            ),
            ["on battery", "on mains power"]
        );
        assert_eq!(
            states(BinaryLock, &["on", "off", "on"]),
            ["locked", "unlocked"]
        );
        assert_eq!(
            states(Cover, &["closed", "opening", "open", "closing", "closed"]),
            ["open", "closed"]
        );
        assert_eq!(
            states(Safety("moisture"), &["off", "on", "off"]),
            ["moisture detected", "clear"]
        );
        assert_eq!(
            states(Visitor, &["off", "on", "off", "on"]),
            ["ring", "ring"]
        );
        assert_eq!(
            classify(
                "binary_sensor.porch",
                &json!({"platform":"blink"}),
                &json!({"device_class":"motion"})
            ),
            None
        );
        assert_eq!(
            classify(
                "binary_sensor.rain",
                &json!({"platform":"rachio","translation_key":"rain"}),
                &json!({"device_class":"moisture"})
            ),
            None
        );
    }
}
