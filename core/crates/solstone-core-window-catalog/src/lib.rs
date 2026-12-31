// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Render packaged journal-window messages.

#[cfg(not(pseudo_locale_window))]
#[allow(clippy::all, dead_code)]
mod compiled {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../i18n/generated/window/rust/journal-window/api.rs"
    ));
}

#[cfg(all(pseudo_locale_window, not(debug_assertions)))]
compile_error!("pseudo_locale_window must never be compiled into release builds");

#[cfg(pseudo_locale_window)]
#[allow(clippy::all, dead_code)]
mod compiled {
    include!(concat!(env!("OUT_DIR"), "/pseudo_window/api.rs"));
}

mod locale;
pub use locale::{message_locale_from_env, negotiate_locale};

pub const ENGLISH: &str = "en-US";

pub use compiled::Value;

pub fn packaged_locales() -> &'static [&'static str] {
    const LOCALES: &[&str] = include!(concat!(env!("OUT_DIR"), "/locales.rs"));
    LOCALES
}

pub fn packaged_locale(requested: Option<&str>) -> &'static str {
    negotiate_locale(requested, packaged_locales())
}

pub fn cli_locale() -> &'static str {
    message_locale_from_env(|key| std::env::var(key).ok(), packaged_locale)
}

pub fn text(locale: &str, id: &str) -> String {
    render(locale, id, &[])
}

/// A tentative speaker in a text transcript. Where the translation begins with
/// the name, retain a leading question mark even if the transcript is clipped.
pub fn tentative_speaker(locale: &str, name: &str, is_owner: bool) -> String {
    if is_owner {
        return text(
            locale,
            "journal.window.transcripts.speaker.chip.maybe.owner",
        );
    }
    let label = strings(
        locale,
        "journal.window.transcripts.speaker.chip.maybe.name",
        [("speaker_name", name)],
    );
    retain_tentative_prefix(label, name)
}

fn retain_tentative_prefix(label: String, name: &str) -> String {
    if label
        .trim_start_matches([' ', '\u{2068}'])
        .starts_with(name)
    {
        format!("? {label}")
    } else {
        label
    }
}

pub fn screen_category_label(locale: &str, name: &str) -> Option<String> {
    let id = match name {
        "browsing" => "journal.window.settings.vision.category.label.browsing",
        "calendar" => "journal.window.settings.vision.category.label.calendar",
        "code" => "journal.window.settings.vision.category.label.code",
        "gaming" => "journal.window.settings.vision.category.label.gaming",
        "media" => "journal.window.settings.vision.category.label.media",
        "meeting" => "journal.window.settings.vision.category.label.meeting",
        "messaging" => "journal.window.settings.vision.category.label.messaging",
        "productivity" => "journal.window.settings.vision.category.label.productivity",
        "reading" => "journal.window.settings.vision.category.label.reading",
        "social" => "journal.window.settings.vision.category.label.social",
        "system" => "journal.window.settings.vision.category.label.system",
        "terminal" => "journal.window.settings.vision.category.label.terminal",
        _ => return None,
    };
    Some(text(locale, id))
}

/// Canonical stored activity slugs mapped to their journal-window catalog ids.
/// Shared by Activities (Rust) and Stats (`dashboard.js`, checked by drift test).
pub const KNOWN_ACTIVITY_SLUGS: &[(&str, &str)] = &[
    ("meeting", "journal.window.activity.type.meeting"),
    ("coding", "journal.window.activity.type.coding"),
    ("browsing", "journal.window.activity.type.browsing"),
    ("email", "journal.window.activity.type.email"),
    ("messaging", "journal.window.activity.type.messaging"),
    (
        "ai_conversation",
        "journal.window.activity.type.ai.conversation",
    ),
    ("writing", "journal.window.activity.type.writing"),
    ("reading", "journal.window.activity.type.reading"),
    ("video", "journal.window.activity.type.video"),
    ("media", "journal.window.activity.type.media"),
    ("gaming", "journal.window.activity.type.gaming"),
    ("social", "journal.window.activity.type.social"),
    ("planning", "journal.window.activity.type.planning"),
    ("productivity", "journal.window.activity.type.productivity"),
    ("terminal", "journal.window.activity.type.terminal"),
    ("design", "journal.window.activity.type.design"),
    ("music", "journal.window.activity.type.music"),
    ("idle", "journal.window.activity.type.idle"),
    ("workout", "journal.window.activity.type.workout"),
    ("sleep", "journal.window.activity.type.sleep"),
    ("mindfulness", "journal.window.activity.type.mindfulness"),
    ("nap", "journal.window.activity.type.nap"),
];

/// Display label for a known stored activity slug, or `None` for custom/unknown slugs.
#[must_use]
pub fn activity_type_label(locale: &str, kind: &str) -> Option<String> {
    if matches!(kind, "health_snapshot" | "health snapshot") {
        return Some("Health Snapshot".to_owned());
    }
    KNOWN_ACTIVITY_SLUGS
        .iter()
        .find(|(slug, _)| *slug == kind)
        .map(|(_, id)| text(locale, id))
}

/// Stored entity types, lowercase, mapped to the catalog id of the word for each.
/// A company is any organized group and reads as "organization". So does an older
/// entry stored as one. The page script has the same map (`ENTITY_TYPE_WORDS` in
/// `date_format.js`, checked by a test below).
const ENTITY_TYPE_WORDS: &[(&str, &str)] = &[
    ("person", "journal.window.shared.entity.type.person"),
    ("company", "journal.window.shared.entity.type.company"),
    ("organization", "journal.window.shared.entity.type.company"),
    ("project", "journal.window.shared.entity.type.project"),
    ("tool", "journal.window.shared.entity.type.tool"),
    ("place", "journal.window.shared.entity.type.place"),
    ("other", "journal.window.shared.entity.type.other"),
];

/// What an entity is, in the reader's language. The stored type is an English
/// value; a type there is no word for shows as stored, in lowercase. The page
/// does the same (`JournalFormat.entityType` in `date_format.js`).
#[must_use]
pub fn entity_type_label(locale: &str, stored_type: &str) -> String {
    let kind = stored_type.trim().to_lowercase();
    match ENTITY_TYPE_WORDS.iter().find(|(stored, _)| *stored == kind) {
        Some((_, id)) => text(locale, id),
        None => kind,
    }
}

/// Display label for a Body experience kind (`day.rs` `kind` and `continuing_label`).
/// Never used for `window.rs` `events[i].kind`, which UI code inspects as a machine key.
#[must_use]
pub fn body_experience_kind_label(locale: &str, kind: &str) -> String {
    match kind {
        "workout" => text(locale, "journal.window.body.label.workout"),
        "sleep" => text(locale, "journal.window.home.body.account.sleep"),
        "mindfulness" => text(locale, "journal.window.home.body.account.mindfulness"),
        "nap" => text(locale, "journal.window.body.label.nap"),
        "health snapshot" | "health_snapshot" => "Health Snapshot".to_owned(),
        "experience" => text(locale, "journal.window.body.experience.fallback"),
        _ => kind.to_owned(),
    }
}

/// Display label for a sleep stage row, keyed by stable stage value/type first and
/// canonical stage token second; unrecognized stage labels pass through untouched.
#[must_use]
pub fn body_stage_label(
    locale: &str,
    value: Option<&str>,
    record_type: &str,
    raw_label: &str,
) -> String {
    let from_apple = |token: &str| -> Option<&'static str> {
        match token {
            "HKCategoryValueSleepAnalysisAsleepCore" => {
                Some("journal.window.body.stage.asleep.core")
            }
            "HKCategoryValueSleepAnalysisAsleepDeep" => {
                Some("journal.window.body.stage.asleep.deep")
            }
            "HKCategoryValueSleepAnalysisAsleepREM" => Some("journal.window.body.stage.asleep.rem"),
            "HKCategoryValueSleepAnalysisAsleepUnspecified" => {
                Some("journal.window.body.stage.asleep.unspecified")
            }
            "HKCategoryValueSleepAnalysisAsleep" => Some("journal.window.body.stage.asleep"),
            "HKCategoryValueSleepAnalysisAwake" => Some("journal.window.body.stage.awake"),
            "HKCategoryValueSleepAnalysisInBed" => Some("journal.window.body.stage.in.bed"),
            _ => None,
        }
    };
    if let Some(id) = value
        .and_then(from_apple)
        .or_else(|| from_apple(record_type))
    {
        return text(locale, id);
    }
    if matches!(
        record_type,
        "sleep_stage" | "HKCategoryTypeIdentifierSleepAnalysis"
    ) {
        let normalized = raw_label.trim().to_ascii_lowercase();
        let id = match normalized.as_str() {
            "asleep core" => Some("journal.window.body.stage.asleep.core"),
            "asleep deep" => Some("journal.window.body.stage.asleep.deep"),
            "asleep light" => Some("journal.window.body.stage.asleep.light"),
            "asleep rem" => Some("journal.window.body.stage.asleep.rem"),
            "asleep unspecified" => Some("journal.window.body.stage.asleep.unspecified"),
            "asleep" => Some("journal.window.body.stage.asleep"),
            "awake" => Some("journal.window.body.stage.awake"),
            "in bed" => Some("journal.window.body.stage.in.bed"),
            _ => None,
        };
        if let Some(id) = id {
            return text(locale, id);
        }
    }
    raw_label.to_owned()
}

/// Display label for a body row (experience, sleep stage, reading, count, logged, dated).
/// Keyed off stable `(source, record_type)` and stage value; unknown source labels,
/// custom workouts, and third-party trademarks stay intact.
#[must_use]
pub fn body_display_label(
    locale: &str,
    source: &str,
    is_stage: bool,
    is_experience: bool,
    record_type: &str,
    value: Option<&str>,
    raw_label: &str,
) -> String {
    if is_stage {
        return body_stage_label(locale, value, record_type, raw_label);
    }
    let src = source.trim().to_ascii_lowercase();
    if src == "garmin" {
        match record_type {
            "body_battery" => return "Body Battery".to_owned(),
            "health_snapshot" => return "Health Snapshot".to_owned(),
            _ => {}
        }
    }
    if is_experience {
        let exp_id = match (src.as_str(), record_type, raw_label) {
            ("apple_health", "HKCategoryTypeIdentifierSleepAnalysis", "night")
            | (_, "sleep", "night") => Some("journal.window.body.label.night"),
            ("apple_health", "HKCategoryTypeIdentifierMindfulSession", "session")
            | ("oura", "session", "session") => Some("journal.window.body.label.session"),
            ("oura", "long_sleep", _) => Some("journal.window.body.label.long.sleep"),
            ("oura", "late_nap", _) => Some("journal.window.body.label.late.nap"),
            ("oura" | "garmin", "nap", _) => Some("journal.window.body.label.nap"),
            ("oura" | "garmin", "sleep", _) => Some("journal.window.home.body.account.sleep"),
            _ => None,
        };
        if let Some(id) = exp_id {
            return text(locale, id);
        }
        return raw_label.to_owned();
    }
    let metric_id = match (src.as_str(), record_type) {
        ("apple_health", "HKQuantityTypeIdentifierHeartRate") => {
            Some("journal.window.body.metric.heart.rate")
        }
        ("apple_health", "HKQuantityTypeIdentifierRestingHeartRate") => {
            Some("journal.window.body.metric.resting.heart.rate")
        }
        ("apple_health", "HKQuantityTypeIdentifierWalkingHeartRateAverage") => {
            Some("journal.window.body.metric.walking.heart.rate.average")
        }
        ("apple_health", "HKQuantityTypeIdentifierHeartRateVariabilitySDNN") => {
            Some("journal.window.body.metric.hrv.sdnn")
        }
        ("apple_health", "HKQuantityTypeIdentifierBloodGlucose") => {
            Some("journal.window.body.metric.blood.glucose")
        }
        ("apple_health", "HKQuantityTypeIdentifierOxygenSaturation") => {
            Some("journal.window.body.metric.oxygen.saturation")
        }
        ("apple_health", "HKQuantityTypeIdentifierRespiratoryRate") => {
            Some("journal.window.body.metric.respiratory.rate")
        }
        ("apple_health", "HKQuantityTypeIdentifierBloodPressureSystolic") => {
            Some("journal.window.body.metric.blood.pressure.systolic")
        }
        ("apple_health", "HKQuantityTypeIdentifierBloodPressureDiastolic") => {
            Some("journal.window.body.metric.blood.pressure.diastolic")
        }
        ("apple_health", "HKQuantityTypeIdentifierBodyTemperature") => {
            Some("journal.window.body.metric.body.temperature")
        }
        ("apple_health", "HKQuantityTypeIdentifierBasalBodyTemperature") => {
            Some("journal.window.body.metric.basal.body.temperature")
        }
        ("apple_health", "HKQuantityTypeIdentifierBodyMass") => {
            Some("journal.window.body.metric.body.mass")
        }
        ("apple_health", "HKQuantityTypeIdentifierBodyFatPercentage") => {
            Some("journal.window.body.metric.body.fat.percentage")
        }
        ("apple_health", "HKQuantityTypeIdentifierVO2Max") => {
            Some("journal.window.body.metric.vo2.max")
        }
        ("apple_health", "HKQuantityTypeIdentifierStepCount") => {
            Some("journal.window.body.metric.step.count")
        }
        ("apple_health", "HKQuantityTypeIdentifierDistanceWalkingRunning") => {
            Some("journal.window.body.metric.distance.walking.running")
        }
        ("apple_health", "HKQuantityTypeIdentifierDistanceCycling") => {
            Some("journal.window.body.metric.distance.cycling")
        }
        ("apple_health", "HKQuantityTypeIdentifierDistanceSwimming") => {
            Some("journal.window.body.metric.distance.swimming")
        }
        ("apple_health", "HKQuantityTypeIdentifierFlightsClimbed") => {
            Some("journal.window.body.metric.flights.climbed")
        }
        ("apple_health", "HKCategoryTypeIdentifierHeadache") => {
            Some("journal.window.body.metric.headache")
        }
        ("apple_health", "HKQuantityTypeIdentifierDietaryWater") => {
            Some("journal.window.body.metric.dietary.water")
        }
        ("apple_health", "HKQuantityTypeIdentifierDietaryCaffeine") => {
            Some("journal.window.body.metric.dietary.caffeine")
        }
        ("apple_health", "HKQuantityTypeIdentifierDietaryEnergyConsumed") => {
            Some("journal.window.body.metric.dietary.energy.consumed")
        }
        ("oura", "heartrate") => Some("journal.window.body.metric.heart.rate"),
        ("oura", "daily_readiness") => Some("journal.window.body.metric.daily.readiness"),
        ("oura", "daily_sleep") => Some("journal.window.body.metric.daily.sleep"),
        ("oura", "daily_activity") => Some("journal.window.body.metric.daily.movement"),
        ("oura", "daily_stress") => Some("journal.window.body.metric.daily.stress"),
        ("oura", "daily_resilience") => Some("journal.window.body.metric.daily.resilience"),
        ("oura", "daily_spo2") => Some("journal.window.body.metric.daily.spo2"),
        ("oura", "daily_cardiovascular_age") => {
            Some("journal.window.body.metric.cardiovascular.age")
        }
        ("oura", "vO2_max") => Some("journal.window.body.metric.vo2.max"),
        ("garmin", "heart_rate") => Some("journal.window.body.metric.heart.rate"),
        ("garmin", "resting_heart_rate") => Some("journal.window.body.metric.resting.heart.rate"),
        ("garmin", "hrv_reading") => Some("journal.window.body.metric.hrv"),
        ("garmin", "hrv") => Some("journal.window.body.metric.overnight.hrv"),
        ("garmin", "spo2") => Some("journal.window.body.metric.spo2"),
        ("garmin", "body_mass") => Some("journal.window.body.metric.weight"),
        ("garmin", "hydration") => Some("journal.window.body.metric.hydration"),
        ("garmin", "vo2_max") => Some("journal.window.body.metric.vo2.max"),
        ("garmin", "fitness_age") => Some("journal.window.body.metric.fitness.age"),
        ("garmin", "sleep_scores") => Some("journal.window.body.metric.sleep.scores"),
        ("garmin", "daily_activity") => Some("journal.window.body.metric.daily.summary"),
        ("garmin", "menstrual_cycle_summary") => {
            Some("journal.window.body.metric.menstrual.cycle.summary")
        }
        ("garmin", "menstrual_cycle_dayview") => {
            Some("journal.window.body.metric.menstrual.cycle.day")
        }
        ("garmin", "nutrition") => Some("journal.window.body.metric.nutrition"),
        _ => None,
    };
    metric_id.map_or_else(|| raw_label.to_owned(), |id| text(locale, id))
}

pub fn strings<const N: usize>(locale: &str, id: &str, args: [(&str, &str); N]) -> String {
    render(
        locale,
        id,
        &args.map(|(name, value)| (name, Value::String(value))),
    )
}

const LIST_PROBE_LEFT: &str = "\u{f0000}";
const LIST_PROBE_RIGHT: &str = "\u{f0001}";

fn extract_list_separator<'a>(locale: &str, probed: &'a str) -> Option<&'a str> {
    let sep = probed
        .strip_prefix(LIST_PROBE_LEFT)?
        .strip_suffix(LIST_PROBE_RIGHT)?;
    if sep.contains(LIST_PROBE_LEFT)
        || sep.contains(LIST_PROBE_RIGHT)
        || sep.starts_with('.')
        || (locale == "it" && sep.chars().any(char::is_alphabetic))
    {
        return None;
    }
    Some(sep)
}

fn list_separator(locale: &str) -> Option<String> {
    let probed = strings(
        locale,
        "journal.window.shared.list.next",
        [("items", LIST_PROBE_LEFT), ("next", LIST_PROBE_RIGHT)],
    )
    .replacen(
        &format!("\u{2068}{LIST_PROBE_LEFT}\u{2069}"),
        LIST_PROBE_LEFT,
        1,
    )
    .replacen(
        &format!("\u{2068}{LIST_PROBE_RIGHT}\u{2069}"),
        LIST_PROBE_RIGHT,
        1,
    );
    extract_list_separator(locale, &probed).map(str::to_owned)
}

/// One list for a sentence, such as "phone, laptop". The message owns the comma
/// and the space. The items lose the isolation marks it adds, so a list reads
/// the same in a terminal; the sentence it goes into isolates it whole.
pub fn list<T: AsRef<str>>(locale: &str, items: &[T]) -> String {
    let Some((first, rest)) = items.split_first() else {
        return String::new();
    };
    if rest.is_empty() {
        return first.as_ref().to_owned();
    }
    if let Some(sep) = list_separator(locale) {
        let total = items
            .iter()
            .map(|item| item.as_ref().len())
            .sum::<usize>()
            .saturating_add(sep.len().saturating_mul(rest.len()));
        let mut joined = String::with_capacity(total);
        joined.push_str(first.as_ref());
        for next in rest {
            joined.push_str(&sep);
            joined.push_str(next.as_ref());
        }
        return joined;
    }
    rest.iter().fold(first.as_ref().to_owned(), |joined, next| {
        let next = next.as_ref();
        strings(
            locale,
            "journal.window.shared.list.next",
            [("items", &joined), ("next", next)],
        )
        .replacen(&format!("\u{2068}{joined}\u{2069}"), &joined, 1)
        .replacen(&format!("\u{2068}{next}\u{2069}"), next, 1)
    })
}

/// One list that ends in "and", such as "phone, laptop and watch".
pub fn list_and<T: AsRef<str>>(locale: &str, items: &[T]) -> String {
    match items {
        [] | [_] => list(locale, items),
        [leading @ .., last] => strings(
            locale,
            "journal.window.shared.list.and",
            [("leading", &list(locale, leading)), ("last", last.as_ref())],
        ),
    }
}

/// The languages that write a time of day on a 24-hour clock, as browsers do,
/// and the mark each puts between the hour and the minute.
const TWENTY_FOUR_HOUR: [(&str, char); 10] = [
    ("de", ':'),
    ("fr", ':'),
    ("id", '.'),
    ("it", ':'),
    ("ja", ':'),
    ("my", ':'),
    ("pt-BR", ':'),
    ("th", ':'),
    ("vi", ':'),
    ("zh-Hans", ':'),
];

/// The marks between thousands and before decimals, for the languages that
/// don't write "6,412.5" as English does.
const FIGURE_MARKS: [(&str, char, char); 6] = [
    ("de", '.', ','),
    ("fr", '\u{202f}', ','),
    ("id", '.', ','),
    ("it", '.', ','),
    ("pt-BR", '.', ','),
    ("vi", '.', ','),
];

/// "1,206,412.5" as India groups it: "12,06,412.5".
fn indian_groups(english: &str) -> String {
    let end = english
        .find(|mark: char| !matches!(mark, '-' | ',' | '0'..='9'))
        .unwrap_or(english.len());
    let (whole, rest) = english.split_at(end);
    let digits = whole.chars().filter(char::is_ascii_digit).count();
    let mut shown = String::with_capacity(english.len() + 2);
    let mut left = digits;
    for mark in whole.chars().filter(|mark| *mark != ',') {
        shown.push(mark);
        if mark.is_ascii_digit() {
            left -= 1;
            if left >= 3 && left % 2 == 1 {
                shown.push(',');
            }
        }
    }
    shown + rest
}

/// A figure we wrote in English, such as "6,412.5", with the reader's own marks.
pub fn figure(locale: &str, english: &str) -> String {
    // The page's own scripts group Hindi, Marathi and Telugu this way too.
    if matches!(locale, "hi" | "mr" | "te") && english.contains(',') {
        return indian_groups(english);
    }
    let Some((_, thousands, decimal)) = FIGURE_MARKS.iter().find(|(name, ..)| *name == locale)
    else {
        return english.to_owned();
    };
    english
        .chars()
        .map(|mark| match mark {
            ',' => *thousands,
            '.' => *decimal,
            other => other,
        })
        .collect()
}

/// A time of day on the reader's own clock, such as "2:05 PM" or "14:05".
pub fn clock(locale: &str, hour: i8, minute: i8) -> String {
    let minute = format!("{minute:02}");
    if let Some((_, mark)) = TWENTY_FOUR_HOUR.iter().find(|(name, _)| *name == locale) {
        return format!("{hour}{mark}{minute}");
    }
    let twelve = match hour % 12 {
        0 => 12,
        hour => hour,
    };
    strings(
        locale,
        if hour < 12 {
            "journal.window.body.date.clock.morning"
        } else {
            "journal.window.body.date.clock.afternoon"
        },
        [("hour", &twelve.to_string()), ("minute", &minute)],
    )
}

/// `text` with each time we stored as `2:05 PM` or `02:05 PM` put on the
/// reader's clock. English returns it as it is: stored text is only shown in
/// another language while its English still matches the file.
pub fn stored_clocks(locale: &str, text: &str) -> String {
    if locale == ENGLISH {
        return text.to_owned();
    }
    let mut shown = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(colon) = rest.find(':') {
        let hour_start = rest[..colon]
            .rfind(|c: char| !c.is_ascii_digit())
            .map_or(0, |at| {
                at + rest[at..].chars().next().map_or(1, char::len_utf8)
            });
        let Some((hour, minute, end)) = stored_clock(rest, hour_start, colon) else {
            shown.push_str(&rest[..=colon]);
            rest = &rest[colon + 1..];
            continue;
        };
        shown.push_str(&rest[..hour_start]);
        shown.push_str(&clock(locale, hour, minute));
        rest = &rest[end..];
    }
    shown.push_str(rest);
    shown
}

/// The time written as `H:MM AM` around `colon`, and where it ends.
fn stored_clock(text: &str, start: usize, colon: usize) -> Option<(i8, i8, usize)> {
    let end = colon + 6;
    let hour: i8 = text[start..colon].parse().ok()?;
    let minute: i8 = text
        .get(colon + 1..colon + 3)
        .filter(|minute| minute.bytes().all(|byte| byte.is_ascii_digit()))?
        .parse()
        .ok()?;
    let half = match text.get(colon + 3..end)? {
        " AM" => 0,
        " PM" => 12,
        _ => return None,
    };
    if text[end..].starts_with(|c: char| c.is_alphanumeric()) {
        return None;
    }
    ((1..=12).contains(&hour) && minute < 60).then_some((hour % 12 + half, minute, end))
}

/// Resolve message IDs in a trusted copy table while preserving its keys.
pub fn resolve_table(locale: &str, table: &mut serde_json::Value) {
    match table {
        serde_json::Value::String(value)
            if value.starts_with("journal.window.") || value.starts_with("!journal.window.") =>
        {
            *value = text(locale, value);
        }
        serde_json::Value::Array(values) => {
            for value in values {
                resolve_table(locale, value);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values_mut() {
                resolve_table(locale, value);
            }
        }
        _ => {}
    }
}

pub fn render(locale: &str, id: &str, arguments: &[(&str, Value<'_>)]) -> String {
    let (locale, id) = id
        .strip_prefix('!')
        .map_or((locale, id), |id| (ENGLISH, id));
    let mut result = compiled::render_dotted_with_options(locale, id, arguments, locale != ENGLISH);
    if matches!(result, Err(compiled::RenderError::UnknownLocale)) {
        result = compiled::render_dotted_with_options(ENGLISH, id, arguments, false);
    }
    let message = result
        .unwrap_or_else(|error| panic!("window catalog message {id} for {locale}: {error:?}"));
    match locale {
        "it" => single_stop(&elide_italian(&message)),
        "ko" => join_korean(single_stop(&message)),
        _ => single_stop(&message),
    }
}

/// Korean joins its endings and units to the word before them ("5개월"), and
/// Chrome starts a new line at an isolation mark, which splits that word. So
/// Korean drops the marks, last, once the rules below have used them. Text with
/// right-to-left letters keeps them, to keep its order. The page does the same
/// (`convey_copy.js`).
fn join_korean(message: String) -> String {
    let right_to_left = |c: char| {
        ('\u{590}'..='\u{8ff}').contains(&c)
            || ('\u{fb1d}'..='\u{fdcf}').contains(&c)
            || ('\u{fdf0}'..='\u{fdff}').contains(&c)
            || ('\u{fe70}'..='\u{fefc}').contains(&c)
    };
    if message.contains(right_to_left) {
        message
    } else {
        message.replace(['\u{2068}', '\u{2069}'], "")
    }
}

/// A short date or a time can end in a full stop of its own ("2 déc.", "p. m."),
/// and a sentence that ends on one would then show two. A translation can't drop
/// its stop, as the same slot can hold "today", so the message's is dropped here.
/// Only one right after a filled slot, which closes with an isolation mark, so a
/// value is never changed. The page does the same (`convey_copy.js`).
fn single_stop(message: &str) -> String {
    let mut shown = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(stop) = rest.find(".\u{2069}") {
        // Keep the value's stop and the marks that close its slot.
        let after = rest[stop + 1..].trim_start_matches('\u{2069}');
        shown.push_str(&rest[..rest.len() - after.len()]);
        rest = match after.strip_prefix('.') {
            Some(next) if !next.starts_with(|c: char| c == '.' || c.is_alphanumeric()) => next,
            _ => after,
        };
    }
    shown.push_str(rest);
    shown
}

/// Italian shortens an article before a number that starts with a vowel when
/// spoken: "dell'8 marzo", "dall'11", "all'80%". A translation can't know which
/// number fills a slot, so a message writes the whole article and it is
/// shortened here. Only right before a filled slot, which opens with an
/// isolation mark, so an owner's own words never change. The page does the same
/// (`convey_copy.js`).
fn elide_italian(message: &str) -> String {
    const ARTICLES: [(&str, &str); 12] = [
        ("del", "dell'"),
        ("Del", "Dell'"),
        ("dal", "dall'"),
        ("Dal", "Dall'"),
        ("nel", "nell'"),
        ("Nel", "Nell'"),
        ("sul", "sull'"),
        ("Sul", "Sull'"),
        ("al", "all'"),
        ("Al", "All'"),
        ("il", "l'"),
        ("Il", "L'"),
    ];
    let mut shown = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(slot) = rest.find('\u{2068}') {
        shown.push_str(&rest[..slot]);
        rest = &rest[slot..];
        // A slot filled with another message opens twice.
        let filled = rest.trim_start_matches('\u{2068}');
        if starts_with_vowel_number(filled)
            && let Some(before) = shown.strip_suffix([' ', '\u{a0}'])
            && let Some((kept, short)) = ARTICLES.iter().find_map(|(article, short)| {
                let kept = before.strip_suffix(article)?;
                (!kept.ends_with(char::is_alphanumeric)).then_some((kept.len(), short))
            })
        {
            shown.truncate(kept);
            shown.push_str(short);
        }
        shown.push_str(&rest[..rest.len() - filled.len()]);
        rest = filled;
    }
    shown.push_str(rest);
    shown
}

/// A date inside a sentence. Weekdays and months are lower case there in every
/// language but German and Indonesian, which write their names with a capital,
/// and Vietnamese, whose short Sunday is "CN".
/// The page does the same (`convey_copy.js`).
pub fn date_in_sentence(date: &str, locale: &str) -> String {
    if matches!(locale, "de" | "id" | "vi") {
        date.to_owned()
    } else {
        date.to_lowercase()
    }
}

/// "otto", "ottanta" and "ottocento" all start with 8; "undici" is 11 alone.
fn starts_with_vowel_number(text: &str) -> bool {
    text.starts_with('8')
        || text
            .strip_prefix("11")
            .is_some_and(|after| !after.starts_with(char::is_numeric))
}

pub fn language_tag(locale: &str) -> &str {
    if locale == ENGLISH { "en" } else { locale }
}

pub fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn html(locale: &str, id: &str) -> String {
    escape_html(&text(locale, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indian_locale_figures_are_grouped_as_india_groups_them() {
        for locale in ["hi", "mr", "te"] {
            for (english, shown) in [
                ("0", "0"),
                ("0.5", "0.5"),
                ("999.5", "999.5"),
                ("1,000", "1,000"),
                ("99,999", "99,999"),
                ("100,000", "1,00,000"),
                ("-1,234,567.5", "-12,34,567.5"),
                ("12,345,678 KB", "1,23,45,678 KB"),
            ] {
                assert_eq!(figure(locale, english), shown, "{locale}: {english}");
            }
        }
    }

    #[test]
    fn a_figure_has_the_readers_own_marks() {
        for (locale, shown) in [
            (ENGLISH, "1,206,412.5 KB"),
            ("de", "1.206.412,5 KB"),
            ("es-419", "1,206,412.5 KB"),
            ("fr", "1\u{202f}206\u{202f}412,5 KB"),
            ("id", "1.206.412,5 KB"),
            ("ja", "1,206,412.5 KB"),
            ("hi", "12,06,412.5 KB"),
            ("mr", "12,06,412.5 KB"),
            ("te", "12,06,412.5 KB"),
            ("vi", "1.206.412,5 KB"),
        ] {
            assert_eq!(figure(locale, "1,206,412.5 KB"), shown, "{locale}");
        }
    }

    #[test]
    fn an_entity_type_reads_as_the_page_script_shows_it() {
        for (stored, english, french) in [
            ("Person", "person", "personne"),
            ("Company", "organization", "organisation"),
            ("Organization", "organization", "organisation"),
            (" TOOL ", "tool", "outil"),
            // The owner's own type has no word to translate it with.
            ("Book Club", "book club", "book club"),
            ("", "", ""),
        ] {
            assert_eq!(entity_type_label(ENGLISH, stored), english, "{stored}");
            assert_eq!(entity_type_label("fr", stored), french, "{stored}");
        }
    }

    #[test]
    fn the_page_script_has_the_same_word_for_every_entity_type() {
        let script = include_str!("../../solstone-core-convey-shell/assets/static/date_format.js");
        let (_, map) = script
            .split_once("const ENTITY_TYPE_WORDS = {")
            .expect("the page script's words");
        let (map, _) = map.split_once("};").expect("the end of the words");
        let page = map
            .split(',')
            .filter_map(|entry| entry.trim().split_once(": "))
            .map(|(stored, word)| {
                let word = word.trim_matches('\'');
                (
                    stored.to_owned(),
                    format!("journal.window.shared.entity.type.{word}"),
                )
            })
            .collect::<Vec<_>>();
        let here = ENTITY_TYPE_WORDS
            .iter()
            .map(|(stored, id)| ((*stored).to_owned(), (*id).to_owned()))
            .collect::<Vec<_>>();
        assert_eq!(page, here);
    }

    #[test]
    fn a_list_joins_every_item() {
        assert_eq!(list::<&str>(ENGLISH, &[]), "");
        assert_eq!(list(ENGLISH, &["phone"]), "phone");
        assert_eq!(
            list(ENGLISH, &["phone", "laptop", "watch"]),
            "phone, laptop, watch"
        );
        assert_eq!(
            list("fr", &["phone", "phone", "watch"]),
            "phone, phone, watch"
        );
        // Wrapped templates, leading-dot separators, and Italian alphabetic separators
        // decline the linear fast path so the fold preserves their semantics.
        assert_eq!(
            extract_list_separator(ENGLISH, "\u{27e6}\u{f0000}, \u{f0001}\u{27e7}"),
            None
        );
        assert_eq!(
            extract_list_separator(ENGLISH, "\u{f0000}. \u{f0001}"),
            None
        );
        assert_eq!(extract_list_separator("it", "\u{f0000} e \u{f0001}"), None);
        assert_eq!(
            extract_list_separator("it", "\u{f0000}, \u{f0001}"),
            Some(", ")
        );
        // Items containing the probe sentinels pass through untouched.
        assert_eq!(
            list("ja", &["\u{f0000} first", "\u{f0001} second"]),
            "\u{f0000} first、\u{f0001} second"
        );
    }

    #[cfg(not(pseudo_locale_window))]
    #[test]
    fn a_list_uses_its_linear_separator_for_every_packaged_locale_and_scales() {
        for &locale in packaged_locales() {
            let sep = list_separator(locale)
                .unwrap_or_else(|| panic!("expected linear list separator for {locale}"));
            let two_item = strings(
                locale,
                "journal.window.shared.list.next",
                [("items", "Alpha"), ("next", "Beta")],
            )
            .replacen("\u{2068}Alpha\u{2069}", "Alpha", 1)
            .replacen("\u{2068}Beta\u{2069}", "Beta", 1);
            assert_eq!(format!("Alpha{sep}Beta"), two_item, "{locale}");
            assert_eq!(list(locale, &["Alpha", "Beta"]), two_item, "{locale}");
        }
        let items: Vec<String> = (1..=2_000).map(|n| format!("item-{n}")).collect();
        for (locale, sep) in [
            (ENGLISH, ", "),
            ("ja", "、"),
            ("zh-Hans", "、"),
            ("my", "၊ "),
            ("th", " "),
        ] {
            let joined = list(locale, &items);
            assert_eq!(joined, items.join(sep), "{locale}");
        }
    }

    #[test]
    fn italian_shortens_an_article_before_a_slot_that_starts_with_a_vowel_number() {
        for (written, read) in [
            (
                "dal \u{2068}8 marzo\u{2069}",
                "dall'\u{2068}8 marzo\u{2069}",
            ),
            (
                "del\u{a0}\u{2068}\u{2068}11 marzo\u{2069}\u{2069} al \u{2068}8\u{2069}",
                "dell'\u{2068}\u{2068}11 marzo\u{2069}\u{2069} all'\u{2068}8\u{2069}",
            ),
            ("Il \u{2068}8\u{2069}", "L'\u{2068}8\u{2069}"),
            ("Dal \u{2068}8\u{2069}", "Dall'\u{2068}8\u{2069}"),
            (
                "pieno al \u{2068}80\u{2069}%",
                "pieno all'\u{2068}80\u{2069}%",
            ),
        ] {
            assert_eq!(elide_italian(written), read);
        }
        for same in [
            "il \u{2068}1 marzo\u{2069}",
            "il \u{2068}18 marzo\u{2069}",
            "al \u{2068}110\u{2069}",
            "al \u{2068}118\u{2069}",
            "nota: \u{2068}dal 8 marzo\u{2069}",
            "canal \u{2068}8\u{2069}",
            "il 8 marzo",
            "il \u{2068}",
        ] {
            assert_eq!(elide_italian(same), same);
        }
        // A filled slot opens with the mark the rule looks for.
        let id = "journal.window.thinking.lane.switch.keep.current";
        let shown = strings("it", id, [("current_setup", "8 marzo")]);
        assert!(shown.contains("\u{2068}8 marzo"), "{shown}");
    }

    #[test]
    fn a_values_own_stop_ends_the_sentence() {
        for (written, read) in [
            ("au \u{2068}2 déc.\u{2069}.", "au \u{2068}2 déc.\u{2069}"),
            (
                "\u{2068}\u{2068}2:05 p.m.\u{2069}\u{2069}. otra frase",
                "\u{2068}\u{2068}2:05 p.m.\u{2069}\u{2069} otra frase",
            ),
            (
                "\u{2068}dez.\u{2069}.\u{2068} \u{2069}mais",
                "\u{2068}dez.\u{2069}\u{2068} \u{2069}mais",
            ),
        ] {
            assert_eq!(single_stop(written), read);
        }
        for same in [
            "au \u{2068}23 mai\u{2069}.",
            "\u{2068}2 déc. 2025\u{2069}.",
            "\u{2068}a.\u{2069}.enabled",
            "\u{2068}a.\u{2069}.2",
            "\u{2068}a.\u{2069}...",
            "(\u{2068}2 déc.\u{2069}).",
            "\u{2068}2 déc.\u{2069} .",
            "déc..",
        ] {
            assert_eq!(single_stop(same), same);
        }
    }

    #[test]
    fn korean_keeps_a_value_and_its_ending_in_one_word() {
        for (written, read) in [
            (
                "\u{2068}노트북\u{2069} · \u{2068}5\u{2069}개월 동안",
                "노트북 · 5개월 동안",
            ),
            ("\u{2068}2:05 p.m.\u{2069}. 끝", "2:05 p.m. 끝"),
            // The mark that holds a link's place is not a right-to-left letter.
            ("\u{2068}\u{fdd0}\u{2069}에서", "\u{fdd0}에서"),
        ] {
            assert_eq!(join_korean(single_stop(written)), read);
        }
        // A right-to-left name keeps the marks that keep its order.
        let name = "\u{2068}מחשב\u{2069}에서";
        assert_eq!(join_korean(name.to_owned()), name);
    }

    #[test]
    fn a_rendered_sentence_shows_one_stop_after_a_short_date_or_time() {
        let id = "journal.window.health.integrity.meta.checked.none";
        let french = strings("fr", id, [("when", "mer. 2 déc.")]);
        assert!(french.ends_with("mer. 2 déc.\u{2069}"), "{french}");
        let spanish = strings("es-419", id, [("when", &clock("es-419", 14, 5))]);
        assert!(spanish.ends_with("p. m.\u{2069}"), "{spanish}");
    }

    #[test]
    fn a_date_in_a_sentence_keeps_its_capitals_only_where_the_language_does() {
        assert_eq!(date_in_sentence("Mo., 14. Dez.", "de"), "Mo., 14. Dez.");
        assert_eq!(date_in_sentence("Sen, 14 Des", "id"), "Sen, 14 Des");
        assert_eq!(date_in_sentence("CN, 27 thg 12", "vi"), "CN, 27 thg 12");
        for locale in [ENGLISH, "it", "fr"] {
            assert_eq!(date_in_sentence("Lun 14 Dic", locale), "lun 14 dic");
        }
    }

    #[test]
    fn a_time_of_day_follows_the_readers_clock() {
        let day = [(0, 5), (9, 5), (12, 0), (14, 5)];
        let read = |locale| day.map(|(hour, minute)| clock(locale, hour, minute));
        assert_eq!(
            read(ENGLISH),
            ["12:05 AM", "9:05 AM", "12:00 PM", "2:05 PM"]
        );
        for locale in ["de", "th", "my", "ja", "vi"] {
            assert_eq!(read(locale), ["0:05", "9:05", "12:00", "14:05"], "{locale}");
        }
        assert_eq!(read("id"), ["0.05", "9.05", "12.00", "14.05"]);
        let spanish = clock("es-419", 14, 5).replace(['\u{2068}', '\u{2069}'], "");
        assert!(spanish.starts_with("2:05 "), "{spanish}");
    }

    #[test]
    fn stored_times_move_to_the_readers_clock_and_other_text_stays() {
        let range = "2026-03-01 02:05 PM – 12:30 AM";
        assert_eq!(stored_clocks(ENGLISH, range), range);
        assert_eq!(stored_clocks("ja", range), "2026-03-01 14:05 – 0:30");
        assert_eq!(stored_clocks("de", range), "2026-03-01 14:05 – 0:30");
        assert_eq!(stored_clocks("id", range), "2026-03-01 14.05 – 0.30");
        assert_eq!(
            stored_clocks("fr", "9:00 AM–1:15 PM · Café"),
            "9:00–13:15 · Café"
        );
        for other in [
            "all day", "14:05", "é:05 PM", "13:05 PM", "2:5 PM", "2:05 PMs", "2:05", "2:é5 PM", ":",
        ] {
            assert_eq!(stored_clocks("de", other), other);
        }
    }

    #[test]
    fn tentative_names_stay_tentative_in_clipped_terminal_text() {
        assert_eq!(tentative_speaker(ENGLISH, "Mina", false), "maybe Mina?");
        assert_eq!(tentative_speaker(ENGLISH, "Mina", true), "maybe you?");
        // The production journal currently packages English only. Exercise
        // the name-first form used by the draft Burmese catalog directly.
        let name_first = "\u{2068}Mina\u{2069} ဖြစ်နိုင်သလား။";
        assert!(retain_tentative_prefix(name_first.to_owned(), "Mina").starts_with("? "));
    }

    #[cfg(pseudo_locale_window)]
    #[test]
    fn pseudo_locale_window_renders_bracketed_with_fixed_marks() {
        fn assert_bracketed_clean(s: impl AsRef<str>, allowed: &[&str]) {
            let s = s.as_ref();
            assert!(s.contains('\u{27e6}') && s.contains('\u{27e7}'), "{s:?}");
            let mut rest = String::new();
            let mut depth = 0usize;
            for ch in s.chars() {
                if ch == '\u{27e6}' {
                    depth += 1;
                    rest.push(' ');
                } else if ch == '\u{27e7}' {
                    depth = depth.saturating_sub(1);
                    rest.push(' ');
                } else if depth == 0 {
                    rest.push(ch);
                }
            }
            assert_eq!(depth, 0, "unbalanced brackets: {s:?}");
            for token in rest.split(|c: char| !c.is_ascii_alphanumeric()) {
                if token.len() >= 2 && !allowed.contains(&token) {
                    panic!("unbracketed token {token:?} in {s:?}");
                }
            }
        }
        let label = text(
            ENGLISH,
            "journal.window.agents.permission.kind.screen.text.label",
        );
        assert_bracketed_clean(label, &[]);
        let fit = text(ENGLISH, "journal.setup.fits.app.term");
        assert!(fit.contains("solstone"), "fixed mark missing: {fit:?}");
        assert_bracketed_clean(fit, &["solstone"]);
    }

    #[cfg(not(pseudo_locale_window))]
    #[test]
    fn the_packaged_catalog_renders_on_a_small_stack() {
        // Windows debug executables have a 1 MiB main stack. Cold-initialize and
        // render every packaged locale (including the largest scripts) for both
        // isolation modes inside a 512 KiB stack thread.
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                assert_eq!(
                    text(
                        ENGLISH,
                        "journal.window.agents.permission.kind.screen.text.label"
                    ),
                    "screen text"
                );
                assert_eq!(
                    strings(
                        ENGLISH,
                        "journal.window.shared.api.request.failed.http",
                        [("http_status", "502")]
                    ),
                    "Request failed (HTTP 502)"
                );
                let locales = packaged_locales();
                assert!(!locales.is_empty());
                for &locale in locales {
                    for isolate in [false, true] {
                        let rendered = compiled::render_dotted_with_options(
                            locale,
                            "journal.window.shared.api.request.failed.http",
                            &[("http_status", Value::String("502"))],
                            isolate,
                        )
                        .unwrap_or_else(|error| {
                            panic!("window catalog {locale} (isolate={isolate}): {error:?}")
                        });
                        assert!(
                            rendered.contains("502"),
                            "expected status in {locale} (isolate={isolate}): {rendered:?}"
                        );
                    }
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
