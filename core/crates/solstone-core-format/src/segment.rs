// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

/// Sibling name used while removing a journal segment.
pub const STAGED_REMOVAL_PREFIX: &str = ".removing_";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentTimes {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl SegmentTimes {
    /// The time of day these name, if it is one.
    pub(crate) fn clock(self) -> Option<jiff::civil::Time> {
        jiff::civil::Time::new(
            i8::try_from(self.hour).ok()?,
            i8::try_from(self.minute).ok()?,
            i8::try_from(self.second).ok()?,
            0,
        )
        .ok()
    }
}

pub fn is_date_key(value: &str) -> bool {
    value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit())
}

pub fn segment_key(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index + 8 <= bytes.len() {
        if !has_word_boundary_before(bytes, index) || !bytes[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        if !bytes[index..index + 6]
            .iter()
            .all(|byte| byte.is_ascii_digit())
            || bytes[index + 6] != b'_'
        {
            index += 1;
            continue;
        }
        let mut end = index + 7;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end == index + 7 {
            index += 1;
            continue;
        }
        if end == bytes.len() || bytes[end] == b'_' || !is_word_byte(bytes[end]) {
            return Some(value[index..end].to_string());
        }
        index += 1;
    }
    None
}

/// `name` without the segment key a device may put in front of a file name:
/// `143022_300_display_1_screen.jsonl` is `display_1_screen.jsonl`. The mac app
/// names its files this way. The key is the one the device sent, which can differ
/// from the folder the journal filed the segment in, so any leading key is skipped.
pub fn without_segment_prefix(name: &str) -> &str {
    let mut parts = name.splitn(3, '_');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(time), Some(length), Some(rest))
            if time.len() == 6
                && !length.is_empty()
                && !rest.is_empty()
                && time
                    .bytes()
                    .chain(length.bytes())
                    .all(|byte| byte.is_ascii_digit()) =>
        {
            rest
        }
        _ => name,
    }
}

pub fn segment_parse(value: &str) -> Option<SegmentTimes> {
    let name = if value.contains('/') || value.contains('\\') {
        let normalized = value.replace('\\', "/");
        let parts: Vec<&str> = normalized.split('/').collect();
        let mut found = None;
        for (index, part) in parts.iter().enumerate() {
            if is_date_key(part) {
                for candidate in parts.iter().skip(index + 1) {
                    if segment_key(candidate).is_some() {
                        found = Some((*candidate).to_string());
                        break;
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        found?
    } else {
        value.to_string()
    };

    let (time_part, length_part) = name.split_once('_')?;
    if time_part.len() != 6
        || !time_part.bytes().all(|byte| byte.is_ascii_digit())
        || length_part.is_empty()
        || !length_part.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let hour = time_part[0..2].parse::<u8>().ok()?;
    let minute = time_part[2..4].parse::<u8>().ok()?;
    let second = time_part[4..6].parse::<u8>().ok()?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(SegmentTimes {
        hour,
        minute,
        second,
    })
}

/// Clamp a segment end to the final second of its day, matching Python's
/// `segment_parse` rollover rule.
pub fn clamped_segment_end_seconds(start_seconds: u64, length_seconds: u64) -> u64 {
    start_seconds.saturating_add(length_seconds).min(86_399)
}

/// Parse the reference segment spelling and return its start plus its clamped
/// end-of-day seconds. Chronological and display callers share this rollover
/// rule from Python's `segment_parse`.
pub fn segment_start_and_end_seconds(value: &str) -> Option<(SegmentTimes, u64)> {
    let (time, length) = value.split_once('_')?;
    if time.len() != 6
        || !time.bytes().all(|byte| byte.is_ascii_digit())
        || length.is_empty()
        || !length.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let times = segment_parse(value)?;
    let start_seconds =
        u64::from(times.hour) * 3_600 + u64::from(times.minute) * 60 + u64::from(times.second);
    Some((
        times,
        clamped_segment_end_seconds(start_seconds, length.parse().ok()?),
    ))
}

/// Wall-clock bounds used to display and total activity segments on their journal day.
pub fn activity_segment_bounds(segment: &str) -> Option<(u64, u64)> {
    let (start, end) = segment_start_and_end_seconds(segment)?;
    let start =
        u64::from(start.hour) * 3_600 + u64::from(start.minute) * 60 + u64::from(start.second);
    Some((start, end))
}

/// Estimated whole minutes of an activity, with a one-minute minimum.
pub fn estimate_duration_minutes(segments: &[String]) -> u64 {
    let seconds: u64 = segments
        .iter()
        .filter_map(|s| activity_segment_bounds(s))
        .map(|(start, end)| end - start)
        .sum();
    (seconds / 60).max(1)
}

pub fn time_bucket(rel: &str) -> String {
    segment_parse(rel)
        .map(|times| hour_bucket(u32::from(times.hour)))
        .unwrap_or_default()
        .to_string()
}

/// The time-of-day bucket an hour falls in.
pub fn hour_bucket(hour: u32) -> &'static str {
    match hour {
        6..=11 => "morning",
        12..=16 => "afternoon",
        17..=20 => "evening",
        _ => "night",
    }
}

pub fn day_of(rel: &str) -> Option<&str> {
    let (day, _) = rel.split_once('/')?;
    is_date_key(day).then_some(day)
}

fn has_word_boundary_before(bytes: &[u8], index: usize) -> bool {
    if index == 0 {
        return true;
    }
    !is_word_byte(bytes[index - 1]) && is_word_byte(bytes[index])
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leading_segment_key_is_read_past() {
        assert_eq!(
            without_segment_prefix("143022_300_display_1_screen.jsonl"),
            "display_1_screen.jsonl"
        );
        assert_eq!(without_segment_prefix("143022_300_screen"), "screen");
        for name in [
            "display_1_screen",
            "center_DP-3_screen",
            "screen",
            "143022_300.jsonl",
            "143022_300_",
            "14302_300_screen",
        ] {
            assert_eq!(without_segment_prefix(name), name);
        }
    }

    #[test]
    fn segment_key_matches_python_boundary_semantics() {
        assert_eq!(segment_key("143022_300"), Some("143022_300".to_string()));
        assert_eq!(segment_key("123456_1"), Some("123456_1".to_string()));
        assert_eq!(segment_key("123456_12"), Some("123456_12".to_string()));
        assert_eq!(segment_key("143022_60"), Some("143022_60".to_string()));
        assert_eq!(segment_key("123456_3000"), Some("123456_3000".to_string()));
        assert_eq!(
            segment_key("143022_300_summary.txt"),
            Some("143022_300".to_string())
        );
        assert_eq!(
            segment_key("/journal/20250109/143022_300/audio.jsonl"),
            Some("143022_300".to_string())
        );
        assert_eq!(
            segment_key("prefix...123456_300..."),
            Some("123456_300".to_string())
        );
        assert_eq!(segment_key("coding_093000_300"), None);
        assert_eq!(segment_key("abc123456_300"), None);
        assert_eq!(segment_key("invalid"), None);
    }

    #[test]
    fn segment_parse_validates_clock_ranges() {
        assert_eq!(
            segment_parse("20240101/default/123456_300/talents/audio.md"),
            Some(SegmentTimes {
                hour: 12,
                minute: 34,
                second: 56,
            })
        );
        assert_eq!(
            segment_parse("20240102/default/234567_300/talents/audio.md"),
            None
        );
        assert_eq!(
            segment_parse("facets/work/activities/20260214/coding_093000_300/x.md"),
            None
        );
        assert_eq!(
            segment_parse("20240101/default/143022_300_summary.txt/talents/audio.md"),
            None
        );
    }

    #[test]
    fn segment_end_clamps_at_the_end_of_day() {
        assert_eq!(
            segment_start_and_end_seconds("235000_7200"),
            Some((
                SegmentTimes {
                    hour: 23,
                    minute: 50,
                    second: 0,
                },
                86_399,
            ))
        );
    }

    #[test]
    fn time_bucket_matches_python_ranges() {
        assert_eq!(
            time_bucket("20260304/default/090000_300/talents/audio.md"),
            "morning"
        );
        assert_eq!(
            time_bucket("20260304/default/140000_300/talents/audio.md"),
            "afternoon"
        );
        assert_eq!(
            time_bucket("20240101/default/143022_60/talents/audio.md"),
            "afternoon"
        );
        assert_eq!(
            time_bucket("20260304/default/180000_300/talents/audio.md"),
            "evening"
        );
        assert_eq!(
            time_bucket("20260305/default/220000_300/talents/audio.md"),
            "night"
        );
        assert_eq!(
            time_bucket("20240102/default/234567_300/talents/audio.md"),
            ""
        );
        assert_eq!(
            time_bucket("facets/work/activities/20260214/coding_093000_300/x.md"),
            ""
        );
        assert_eq!(
            time_bucket("20240101/default/143022_300_summary.txt/talents/audio.md"),
            ""
        );
    }

    #[test]
    fn day_of_accepts_only_day_rooted_rels() {
        assert_eq!(day_of("20240101/talents/flow.md"), Some("20240101"));
        assert_eq!(day_of("facets/work/news/20240101.md"), None);
        assert_eq!(day_of("20240101"), None);
    }
}
