// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::tz::Offset;
use serde_json::Value;
use solstone_core_window_catalog::{ENGLISH, entity_type_label, strings, text};

use super::{
    IndexChunk, JsonObject, OccurrenceTimeMs, ProducedChunks, display_value, json_truthy, titleize,
};

const SKIP_FIELDS: &[&str] = &[
    "id",
    "type",
    "name",
    "description",
    "updated_at",
    "attached_at",
    "last_seen",
    "detached",
    "tags",
    "aka",
];

#[allow(dead_code)]
pub(super) fn render(rel: &str, records: &[JsonObject]) -> ProducedChunks {
    render_for_locale(rel, records, ENGLISH)
}

pub(super) fn render_for_locale(rel: &str, records: &[JsonObject], locale: &str) -> ProducedChunks {
    let detected_day = detected_day(rel);
    let chunks = records
        .iter()
        .map(|record| render_record(record, detected_day, locale))
        .collect();
    ProducedChunks {
        chunks,
        agent_override: Some(agent_for_rel(rel).to_string()),
        header: Some(entity_header(rel, records.len())),
        error: None,
        warnings: Vec::new(),
    }
}

fn entity_header(rel: &str, count: usize) -> String {
    let parts: Vec<&str> = rel.split('/').collect();
    let facet = parts
        .windows(3)
        .find_map(|parts| (parts[0] == "facets" && parts[2] == "entities").then_some(parts[1]))
        .unwrap_or("unknown");
    match detected_day(rel) {
        Some(day) => format!(
            "# Detected Entities: {facet} ({}-{}-{})\n\n{count} entities",
            &day[..4],
            &day[4..6],
            &day[6..]
        ),
        None => format!("# Attached Entities: {facet}\n\n{count} entities"),
    }
}

fn detected_day(rel: &str) -> Option<&str> {
    let stem = file_stem(rel);
    (stem.len() == 8 && stem.bytes().all(|byte| byte.is_ascii_digit())).then_some(stem)
}

fn agent_for_rel(rel: &str) -> &'static str {
    let stem = file_stem(rel);
    if !stem.is_empty() && stem.chars().all(|ch| ch.is_ascii_digit()) {
        "entity:detected"
    } else {
        "entity:attached"
    }
}

fn file_stem(rel: &str) -> &str {
    let filename = rel.rsplit(['/', '\\']).next().unwrap_or(rel);
    filename
        .rsplit_once('.')
        .map(|(stem, _extension)| stem)
        .unwrap_or(filename)
}

fn render_record(record: &JsonObject, detected_day: Option<&str>, locale: &str) -> IndexChunk {
    let entity_type = record
        .get("type")
        .map(display_value)
        .unwrap_or_else(|| text(locale, "journal.window.content.entity.type.unknown"));
    let name = record
        .get("name")
        .map(display_value)
        .unwrap_or_else(|| text(locale, "journal.window.content.entity.name.unnamed"));
    let mut lines = vec![format!("### {entity_type}: {name}"), String::new()];

    if let Some(description) = record
        .get("description")
        .filter(|value| json_truthy(Some(value)))
    {
        lines.push(display_value(description));
    } else {
        lines.push(text(
            locale,
            "journal.window.content.entity.description.none",
        ));
    }
    lines.push(String::new());

    append_array_field(
        record,
        "tags",
        "journal.window.content.entity.tags",
        locale,
        &mut lines,
    );
    append_array_field(
        record,
        "aka",
        "journal.window.content.entity.aka",
        locale,
        &mut lines,
    );

    for (key, value) in record {
        if SKIP_FIELDS.contains(&key.as_str()) {
            continue;
        }
        let value_display = match value {
            Value::Array(items) => items
                .iter()
                .map(display_value)
                .collect::<Vec<_>>()
                .join(", "),
            _ => display_value(value),
        };
        lines.push(format!("**{}:** {value_display}", titleize(key)));
    }

    lines.push(String::new());
    IndexChunk {
        content: lines.join("\n"),
        occurrence_time_ms: entity_timestamp(record, detected_day).map(OccurrenceTimeMs),
        source: Some(record.clone()),
        group_offset_ms: None,
    }
}

/// Split one facet entity's indexed text into what its owner reads: the lines
/// that say who it is and what is said about it, then its tags and other names.
///
/// `render_record` writes every other stored field after those as a
/// `**Label:** value` line, and some name the files a note came from. They are
/// left out here and not in the index: a past day's file is never indexed
/// again, and a translation is matched to its row by the row's exact text.
fn owner_lines<'a>(content: &'a str, locale: &str) -> (Vec<&'a str>, Vec<&'a str>) {
    // A row whose translation can't be used is shown in English.
    let labels = [locale, ENGLISH]
        .into_iter()
        .flat_map(|locale| {
            [
                "journal.window.content.entity.tags",
                "journal.window.content.entity.aka",
            ]
            .map(|id| strings(locale, id, [("items", "")]))
        })
        // The bold label, without the marks a language puts around the value.
        .filter_map(|line| Some(line.rsplit_once("**")?.0.to_owned()))
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>();
    let kept = |line: &str| labels.iter().any(|label| line.starts_with(label));
    let filed = ["described_by", "segments"].map(|field| format!("**{}:**", titleize(field)));
    let ours = |line: &str| kept(line) || filed.iter().any(|label| line.starts_with(label));
    let mut said = content.lines().collect::<Vec<_>>();
    // Heading, blank, description, blank, fields. A description can hold a
    // paragraph that looks like a field, so the last such block is the fields,
    // and only when it has a line that the journal writes.
    let fields = (3..said.len())
        .rfind(|&at| {
            said[at - 1].is_empty()
                && (ours(said[at]) || (said[at].starts_with("**") && said[at].contains(":** ")))
        })
        .filter(|&at| said[at..].iter().any(|line| ours(line)))
        .map(|at| said.split_off(at))
        .unwrap_or_default();
    (said, fields.into_iter().filter(|line| kept(line)).collect())
}

/// An entity's heading, `### Company: Acme`, as its owner reads it: what it is
/// in their own words, then its name. The index keeps the stored type.
fn owner_heading(heading: &str, locale: &str) -> String {
    let heading = heading.trim_start_matches('#').trim_start();
    match heading.split_once(": ") {
        Some((stored_type, name)) => {
            format!("{}: {name}", entity_type_label(locale, stored_type))
        }
        None => heading.to_owned(),
    }
}

/// A facet entity's indexed text for its owner, still Markdown.
pub fn owner_facet_entity_text(content: &str, locale: &str) -> String {
    let (lines, fields) = owner_lines(content, locale);
    let mut lines = lines.into_iter();
    let heading = format!(
        "### {}",
        owner_heading(lines.next().unwrap_or_default(), locale)
    );
    std::iter::once(heading.as_str())
        .chain(lines)
        .chain(fields)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_owned()
}

/// The same, as the plain line a search result shows.
pub fn owner_facet_entity_excerpt(content: &str, locale: &str) -> String {
    let (heading, rest) = owner_plain(content, locale);
    std::iter::once(owner_heading(heading, locale))
        .chain(rest)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The same, as a search result sets it out: the name and what it is on the
/// first line, as an entity's own entry has it, then what was said of it.
pub fn owner_facet_entity_lines(content: &str, locale: &str) -> Vec<String> {
    let (heading, rest) = owner_plain(content, locale);
    let heading = heading.trim_start_matches('#').trim_start();
    let named = heading.split_once(": ").map_or_else(
        || heading.to_owned(),
        |(stored_type, name)| format!("{name} ({})", entity_type_label(locale, stored_type)),
    );
    std::iter::once(named)
        .chain(rest)
        .filter(|line| !line.is_empty())
        .collect()
}

/// An entity's heading as it is stored, and the plain words under it.
fn owner_plain<'a>(content: &'a str, locale: &str) -> (&'a str, Vec<String>) {
    let (lines, fields) = owner_lines(content, locale);
    let nothing_said = [locale, ENGLISH]
        .map(|locale| text(locale, "journal.window.content.entity.description.none"));
    let mut lines = lines.into_iter();
    let heading = lines.next().unwrap_or_default();
    let said = lines
        .filter(|line| !line.is_empty() && nothing_said.iter().all(|nothing| line != nothing))
        .collect::<Vec<_>>()
        .join("\n");
    let rest = std::iter::once(said)
        .chain(fields.iter().map(|line| line.replacen("**", "", 2)))
        .collect();
    (heading, rest)
}

/// Whether `rel` is a facet's list of entities, detected or attached.
pub fn is_facet_entity_path(rel: &str) -> bool {
    super::resolve_spec(rel).is_some_and(|spec| spec.family == super::Family::FacetEntity)
}

/// When a facet entity record's activity happened, if it says.
///
/// Links store `updated_at` and `attached_at` as epoch milliseconds or RFC
/// 3339 text, depending on which release wrote them. A record with neither
/// and no day is indexed without a time rather than at a stand-in date.
fn entity_timestamp(record: &JsonObject, detected_day: Option<&str>) -> Option<i64> {
    if let Some(day) = detected_day {
        return day_timestamp(day);
    }
    if let Some(timestamp) = record
        .get("last_seen")
        .and_then(Value::as_str)
        .and_then(day_timestamp)
    {
        return Some(timestamp);
    }
    ["updated_at", "attached_at"]
        .into_iter()
        .find_map(|field| stored_timestamp_ms(record.get(field)))
}

fn stored_timestamp_ms(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => solstone_core_time::parse_rfc3339(text)
            .ok()
            .map(|value| value.timestamp().as_millisecond()),
        _ => None,
    }
}

fn day_timestamp(day: &str) -> Option<i64> {
    solstone_core_time::parse_day(day)
        .and_then(|day| {
            Offset::UTC
                .to_timestamp(day.to_datetime(jiff::civil::Time::midnight()))
                .ok()
        })
        .map(|instant| instant.as_millisecond())
}

fn append_array_field(
    record: &JsonObject,
    key: &str,
    message_id: &str,
    locale: &str,
    lines: &mut Vec<String>,
) {
    let Some(value) = record.get(key).filter(|value| json_truthy(Some(value))) else {
        return;
    };
    let Value::Array(items) = value else {
        return;
    };
    let items = items.iter().map(display_value).collect::<Vec<_>>();
    let joined = solstone_core_window_catalog::list(locale, &items);
    lines.push(strings(locale, message_id, [("items", joined.as_str())]));
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn record(value: Value) -> JsonObject {
        value.as_object().expect("record is an object").clone()
    }

    #[test]
    fn a_link_stamped_with_rfc3339_text_keeps_its_time() {
        let chunk = render_record(
            &record(json!({"name":"Alice","attached_at":"2026-09-27T18:30:00.000000Z"})),
            None,
            ENGLISH,
        );
        assert_eq!(
            chunk.occurrence_time_ms,
            Some(OccurrenceTimeMs(1_790_533_800_000))
        );
    }

    #[test]
    fn an_owner_reads_what_is_said_and_never_where_it_is_filed() {
        let row = record(json!({
            "id": "ada_reyes", "type": "Person", "name": "Ada Reyes",
            "description": "Discussed the porch.\n\n**Next:** paint",
            "tags": ["neighbor"], "aka": ["Addie"],
            "described_by": "20260101/desk/120000_65",
            "segments": ["20260101/desk/120000_65", "20260101/desk/121000_65"],
            "a_later_field": "20260101/desk",
        }));
        let quiet = record(json!({
            "type": "Project", "name": "Shed", "segments": ["20260101/desk/120000_65"],
        }));
        // A row that can't be translated is shown in English to anyone.
        for (written, read) in [
            (ENGLISH, ENGLISH),
            ("fr", "fr"),
            ("zh-Hans", "zh-Hans"),
            (ENGLISH, "fr"),
        ] {
            let indexed = render_record(&row, Some("20260101"), written).content;
            let indexed = indexed.trim();
            let shown = owner_facet_entity_text(indexed, read);
            let excerpt = owner_facet_entity_excerpt(indexed, read);
            for kept in [
                "Ada Reyes",
                "Discussed the porch.",
                "paint",
                "neighbor",
                "Addie",
            ] {
                assert!(shown.contains(kept), "{read}: {shown}");
                assert!(excerpt.contains(kept), "{read}: {excerpt}");
            }
            for stored in ["20260101", "Described By", "Segments", "A Later Field"] {
                assert!(!shown.contains(stored), "{read}: {shown}");
                assert!(!excerpt.contains(stored), "{read}: {excerpt}");
            }
            let indexed = render_record(&quiet, Some("20260101"), written).content;
            assert_eq!(
                owner_facet_entity_excerpt(indexed.trim(), read),
                format!("{}: Shed", entity_type_label(read, "Project"))
            );
        }
        assert_eq!(
            owner_facet_entity_excerpt("### Person: Ada Reyes\n\nPaints.", ENGLISH),
            "person: Ada Reyes · Paints."
        );
        assert_eq!(
            owner_facet_entity_lines("### Person: Ada Reyes\n\nPaints.", ENGLISH),
            ["Ada Reyes (person)", "Paints."]
        );
    }

    #[test]
    fn a_description_that_ends_on_a_bold_label_is_read_to_its_end() {
        let said = "Runs the workshop.\n\n**Next:** call back";
        let row = |more: Value| {
            let mut row = record(json!({
                "id": "ada_reyes", "type": "Person", "name": "Ada Reyes", "description": said,
            }));
            row.extend(record(more));
            row
        };
        for locale in [ENGLISH, "fr"] {
            let shown = |more: Value| {
                let indexed = render_record(&row(more), Some("20260101"), locale).content;
                [
                    owner_facet_entity_text(indexed.trim(), locale),
                    owner_facet_entity_excerpt(indexed.trim(), locale),
                ]
            };
            let filed = json!({
                "described_by": "20260101/desk/120000_65", "segments": ["20260101/desk/120000_65"],
            });
            for more in [json!({}), filed.clone(), json!({"segments": []})] {
                let [text, excerpt] = shown(more);
                assert!(text.ends_with(&format!("\n\n{said}")), "{locale}: {text}");
                assert!(
                    excerpt.ends_with("Runs the workshop.\n**Next:** call back"),
                    "{locale}: {excerpt}"
                );
            }
            let mut tagged = record(filed);
            tagged.insert("tags".into(), json!(["neighbor"]));
            tagged.insert("aka".into(), json!(["Addie"]));
            let [text, excerpt] = shown(Value::Object(tagged));
            for kept in ["**Next:** call back", "neighbor", "Addie"] {
                assert!(text.contains(kept), "{locale}: {text}");
                assert!(excerpt.contains(kept), "{locale}: {excerpt}");
            }
            // The tags and the other names are each set apart from what is said.
            assert_eq!(
                excerpt.matches(" \u{b7} ").count(),
                3,
                "{locale}: {excerpt}"
            );
            for stored in ["Described By", "Segments", "20260101"] {
                assert!(!text.contains(stored), "{locale}: {text}");
                assert!(!excerpt.contains(stored), "{locale}: {excerpt}");
            }
        }
    }

    #[test]
    fn an_owner_reads_a_type_in_their_own_words_and_the_index_keeps_the_stored_one() {
        for (stored, locale, word) in [
            ("Company", ENGLISH, "organization"),
            ("Organization", ENGLISH, "organization"),
            ("Company", "fr", "organisation"),
            ("Organization", "fr", "organisation"),
            // A type the owner made up has no word to translate it with.
            ("Book Club", ENGLISH, "book club"),
            ("Book Club", "fr", "book club"),
        ] {
            let row = record(json!({
                "type": stored, "name": "Acme: Hinges", "description": "Makes hinges.",
            }));
            let indexed = render_record(&row, Some("20260101"), locale).content;
            assert_eq!(
                indexed.trim(),
                format!("### {stored}: Acme: Hinges\n\nMakes hinges.")
            );
            assert_eq!(
                owner_facet_entity_text(indexed.trim(), locale),
                format!("### {word}: Acme: Hinges\n\nMakes hinges.")
            );
            assert_eq!(
                owner_facet_entity_excerpt(indexed.trim(), locale),
                format!("{word}: Acme: Hinges \u{b7} Makes hinges.")
            );
        }
    }

    #[test]
    fn a_link_with_no_activity_is_indexed_without_a_time() {
        let chunk = render_record(&record(json!({"name":"Alice"})), None, ENGLISH);
        assert_eq!(chunk.occurrence_time_ms, None);
    }

    #[test]
    fn array_fields_use_locale_list_separators() {
        let row = record(json!({
            "type": "Person",
            "name": "Ada Reyes",
            "description": "Met at the studio.",
            "tags": ["Home", "Work, personal", "Urgent"],
            "aka": ["Ada", "A. Reyes"],
            "segments": ["s1", "s2"],
        }));
        let english = render_record(&row, Some("20260401"), ENGLISH).content;
        assert!(english.contains("**Tags:** Home, Work, personal, Urgent"));
        assert!(english.contains("**Also known as:** Ada, A. Reyes"));
        assert!(english.contains("**Segments:** s1, s2"));

        for locale in ["ja", "zh-Hans", "my", "th"] {
            let expected_tags =
                solstone_core_window_catalog::list(locale, &["Home", "Work, personal", "Urgent"]);
            let expected_aka = solstone_core_window_catalog::list(locale, &["Ada", "A. Reyes"]);
            let localized = render_record(&row, Some("20260401"), locale).content;
            assert!(
                localized.contains(&expected_tags),
                "{locale}: expected tags \"{expected_tags}\" in:\n{localized}"
            );
            assert!(
                localized.contains(&expected_aka),
                "{locale}: expected aka \"{expected_aka}\" in:\n{localized}"
            );
            assert!(
                !localized.contains("Home, Work, personal"),
                "{locale}: tags must not fall back to English separator:\n{localized}"
            );
            assert!(
                localized.contains("**Segments:** s1, s2"),
                "{locale}: non-owner extra array field stays unchanged:\n{localized}"
            );

            let owner_text = owner_facet_entity_text(localized.trim(), locale);
            let owner_excerpt = owner_facet_entity_excerpt(localized.trim(), locale);
            assert!(
                owner_text.contains(&expected_tags),
                "{locale}: {owner_text}"
            );
            assert!(owner_text.contains(&expected_aka), "{locale}: {owner_text}");
            assert!(!owner_text.contains("Segments"), "{locale}: {owner_text}");
            assert!(
                owner_excerpt.contains(&expected_tags),
                "{locale}: {owner_excerpt}"
            );
            assert!(
                owner_excerpt.contains(&expected_aka),
                "{locale}: {owner_excerpt}"
            );
            assert!(
                !owner_excerpt.contains("Segments"),
                "{locale}: {owner_excerpt}"
            );
        }
    }
}
