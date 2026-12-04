// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashSet;
use std::io::{self, Cursor, Read};

use super::{
    Column, Diary, DiaryRow, FileError, Layout, Limit, MAX_DETECT_BYTES, MAX_FIELD_BYTES,
    MAX_FILE_BYTES, MAX_RECORD_BYTES, MAX_ROWS, RowFailure,
};

const MODERN_REQUIRED: [&str; 8] = [
    "full_date",
    "date",
    "weekday",
    "time",
    "mood",
    "activities",
    "note_title",
    "note",
];

const LEGACY_REQUIRED: [&str; 7] = [
    "year",
    "date",
    "weekday",
    "time",
    "mood",
    "activities",
    "note",
];

const ENGLISH_MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

pub(crate) fn truncate_sample(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_owned()
}

/// Detect whether the provided bytes begin with a complete, valid Daylio CSV header.
///
/// Looks only at the initial [`MAX_DETECT_BYTES`]. Returns `false` if the header is
/// incomplete within that prefix, unrecognized, blank, duplicated, or invalid UTF-8.
#[must_use]
pub fn detects(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    let probe_len = bytes.len().min(MAX_DETECT_BYTES);
    let probe = &bytes[..probe_len];

    // The header record must finish inside the probed prefix.
    let has_terminator = probe.iter().any(|&b| b == b'\n' || b == b'\r');
    if !has_terminator && bytes.len() > MAX_DETECT_BYTES {
        return false;
    }

    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(false)
        .from_reader(Cursor::new(probe));

    let mut record = csv::ByteRecord::new();
    match rdr.read_byte_record(&mut record) {
        Ok(true) => parse_header_layout(&record).is_ok(),
        _ => false,
    }
}

fn parse_header_layout(record: &csv::ByteRecord) -> Result<(Layout, Vec<String>), FileError> {
    if record.is_empty() {
        return Err(FileError::UnrecognizedHeader);
    }
    let mut headers = Vec::with_capacity(record.len());
    let mut seen = HashSet::new();

    for (index, field) in record.iter().enumerate() {
        let field = if index == 0 && field.starts_with(b"\xef\xbb\xbf") {
            &field[3..]
        } else {
            field
        };
        let s = std::str::from_utf8(field).map_err(|_| FileError::BrokenStructure)?;
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err(FileError::BlankHeader { index });
        }
        if !seen.insert(trimmed.to_owned()) {
            return Err(FileError::DuplicateHeader { index });
        }
        headers.push(trimmed.to_owned());
    }

    // Modern check: contains all modern required headers (exact lowercase, no case-folding)
    let has_all_modern = MODERN_REQUIRED
        .iter()
        .all(|&req| headers.iter().any(|h| h == req));
    if has_all_modern {
        let mut extras = Vec::new();
        for h in &headers {
            if !MODERN_REQUIRED.contains(&h.as_str()) {
                extras.push(h.clone());
            }
        }
        return Ok((Layout::Modern, extras));
    }

    // Legacy check: exactly the 7 legacy headers, no extras
    if headers.len() == LEGACY_REQUIRED.len()
        && LEGACY_REQUIRED
            .iter()
            .all(|&req| headers.iter().any(|h| h == req))
    {
        return Ok((Layout::Legacy, Vec::new()));
    }

    Err(FileError::UnrecognizedHeader)
}

struct CountingReader<R> {
    inner: R,
    bytes_read: u64,
    limit_hit: bool,
    quote_count: usize,
}

impl<R: Read> CountingReader<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            bytes_read: 0,
            limit_hit: false,
            quote_count: 0,
        }
    }
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.bytes_read = self.bytes_read.saturating_add(n as u64);
        for &b in &buf[..n] {
            if b == b'"' {
                self.quote_count = self.quote_count.saturating_add(1);
            }
        }
        if self.bytes_read > MAX_FILE_BYTES {
            self.limit_hit = true;
            return Err(io::Error::other("file size limit exceeded"));
        }
        Ok(n)
    }
}

/// Read a Daylio CSV export into a [`Diary`].
///
/// Enforces file, record, field, and row ceilings. Accumulates recoverable row
/// failures into [`Diary::failures`]. Non-recoverable errors or ceiling violations
/// halt and return [`FileError`].
pub fn read_diary<R: Read>(reader: R) -> Result<Diary, FileError> {
    let mut counting = CountingReader::new(reader);
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(false)
        .from_reader(&mut counting);

    let mut record = csv::ByteRecord::new();

    // Read header row
    match rdr.read_byte_record(&mut record) {
        Ok(true) => {}
        Ok(false) => return Err(FileError::Empty),
        Err(_) => {
            if counting.limit_hit {
                return Err(FileError::Limit(Limit::File));
            }
            return Err(FileError::BrokenStructure);
        }
    }

    if record.as_slice().len() > MAX_RECORD_BYTES {
        return Err(FileError::Limit(Limit::Record));
    }
    for field in record.iter() {
        if field.len() > MAX_FIELD_BYTES {
            return Err(FileError::Limit(Limit::Field));
        }
    }

    let (layout, extra_columns) = parse_header_layout(&record)?;
    let header_len = record.len();

    let header_names: Vec<String> = record
        .iter()
        .enumerate()
        .map(|(i, field)| {
            let field = if i == 0 && field.starts_with(b"\xef\xbb\xbf") {
                &field[3..]
            } else {
                field
            };
            std::str::from_utf8(field).unwrap_or("").trim().to_owned()
        })
        .collect();

    let col_index = |name: &str| -> Option<usize> { header_names.iter().position(|h| h == name) };

    let full_date_idx = col_index("full_date");
    let year_idx = col_index("year");
    let date_idx = col_index("date").expect("date column exists in recognized header");
    let weekday_idx = col_index("weekday").expect("weekday column exists in recognized header");
    let time_idx = col_index("time").expect("time column exists in recognized header");
    let mood_idx = col_index("mood").expect("mood column exists in recognized header");
    let activities_idx =
        col_index("activities").expect("activities column exists in recognized header");
    let title_idx = col_index("note_title");
    let note_idx = col_index("note").expect("note column exists in recognized header");

    let extra_indices: Vec<(String, usize)> = extra_columns
        .iter()
        .map(|name| {
            let idx = col_index(name).expect("extra column index exists");
            (name.clone(), idx)
        })
        .collect();

    let mut rows = Vec::new();
    let mut failures = Vec::new();
    let mut data_record_number: u64 = 0;

    loop {
        match rdr.read_byte_record(&mut record) {
            Ok(true) => {
                data_record_number = data_record_number.saturating_add(1);
                if data_record_number > MAX_ROWS as u64 {
                    return Err(FileError::Limit(Limit::Rows));
                }
                if record.as_slice().len() > MAX_RECORD_BYTES {
                    return Err(FileError::Limit(Limit::Record));
                }
                for field in record.iter() {
                    if field.len() > MAX_FIELD_BYTES {
                        return Err(FileError::Limit(Limit::Field));
                    }
                }

                // Check field count
                if record.len() != header_len {
                    failures.push(RowFailure::FieldCount {
                        record: data_record_number,
                        expected: header_len,
                        actual: record.len(),
                    });
                    continue;
                }

                // UTF-8 validation
                let mut field_strings = Vec::with_capacity(record.len());
                for field in record.iter() {
                    let s = match std::str::from_utf8(field) {
                        Ok(valid) => valid,
                        Err(_) => {
                            return Err(FileError::InvalidUtf8 {
                                record: data_record_number,
                            });
                        }
                    };
                    field_strings.push(s);
                }

                // Parse date
                let civil_date = match layout {
                    Layout::Modern => {
                        let full_date_str = field_strings[full_date_idx.unwrap()];
                        match parse_iso_date(full_date_str) {
                            Some(d) => d,
                            None => {
                                failures.push(RowFailure::LocalDate {
                                    record: data_record_number,
                                    column: Column::FullDate,
                                });
                                continue;
                            }
                        }
                    }
                    Layout::Legacy => {
                        let year_str = field_strings[year_idx.unwrap()];
                        let year: i32 = match year_str.trim().parse() {
                            Ok(y) => y,
                            Err(_) => {
                                failures.push(RowFailure::LocalDate {
                                    record: data_record_number,
                                    column: Column::Year,
                                });
                                continue;
                            }
                        };
                        let date_str = field_strings[date_idx];
                        match parse_legacy_date(year, date_str) {
                            Some(d) => d,
                            None => {
                                failures.push(RowFailure::LocalDate {
                                    record: data_record_number,
                                    column: Column::Date,
                                });
                                continue;
                            }
                        }
                    }
                };

                // Parse time
                let time_str = field_strings[time_idx];
                let civil_time = match parse_clock_time(time_str) {
                    Some(t) => t,
                    None => {
                        failures.push(RowFailure::LocalTime {
                            record: data_record_number,
                        });
                        continue;
                    }
                };

                // Raw source display labels
                let display_date = field_strings[date_idx].to_owned();
                let display_weekday = field_strings[weekday_idx].to_owned();
                let display_clock = field_strings[time_idx].to_owned();

                // Extract fields (raw, untrimmed)
                let mood = field_strings[mood_idx].to_owned();
                let activities = field_strings[activities_idx].to_owned();
                let title = title_idx
                    .map(|idx| field_strings[idx].to_owned())
                    .unwrap_or_default();
                let body = field_strings[note_idx].to_owned();

                let mut extras = Vec::with_capacity(extra_indices.len());
                for (name, idx) in &extra_indices {
                    extras.push((name.clone(), field_strings[*idx].to_owned()));
                }
                extras.sort_by(|a, b| a.0.cmp(&b.0));

                let sample_title = truncate_sample(&title, 240);
                let sample_mood = truncate_sample(&mood, 240);
                let sample_activities = truncate_sample(&activities, 240);
                let sample_body = truncate_sample(&body, 240);

                rows.push(DiaryRow {
                    record: data_record_number,
                    civil_date,
                    civil_time,
                    display_date,
                    display_weekday,
                    display_clock,
                    mood,
                    activities,
                    title,
                    body,
                    extras,
                    sample_title,
                    sample_mood,
                    sample_activities,
                    sample_body,
                });
            }
            Ok(false) => break,
            Err(_) => {
                if counting.limit_hit {
                    return Err(FileError::Limit(Limit::File));
                }
                return Err(FileError::BrokenStructure);
            }
        }
    }

    if data_record_number == 0 {
        return Err(FileError::Empty);
    }

    if !counting.quote_count.is_multiple_of(2) {
        return Err(FileError::BrokenStructure);
    }

    Ok(Diary {
        layout,
        rows,
        failures,
        extra_columns,
    })
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn parse_iso_date(raw: &str) -> Option<String> {
    let s = raw.trim();
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 {
        return None;
    }
    let year: i32 = parts[0].parse().ok()?;
    let month: u32 = parts[1].parse().ok()?;
    let day: u32 = parts[2].parse().ok()?;

    if !(1..=12).contains(&month) {
        return None;
    }
    if day == 0 || day > days_in_month(year, month) {
        return None;
    }

    let sign = if year < 0 { "-" } else { "" };
    Some(format!(
        "{sign}{:04}-{month:02}-{day:02}",
        year.unsigned_abs()
    ))
}

fn parse_legacy_date(year: i32, raw: &str) -> Option<String> {
    let s = raw.trim();
    let mut parts = s.split_whitespace();
    let month_name = parts.next()?.to_ascii_lowercase();
    let day_str = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let month = ENGLISH_MONTHS.iter().position(|&m| m == month_name)? as u32 + 1;
    let day: u32 = day_str.parse().ok()?;

    if day == 0 || day > days_in_month(year, month) {
        return None;
    }

    let sign = if year < 0 { "-" } else { "" };
    Some(format!(
        "{sign}{:04}-{month:02}-{day:02}",
        year.unsigned_abs()
    ))
}

fn parse_clock_time(raw: &str) -> Option<String> {
    let s = raw.trim();
    // Seconds are rejected: count colons
    if s.chars().filter(|&c| c == ':').count() != 1 {
        return None;
    }

    // Check for AM/PM suffix: e.g. "8:05 AM", "12:00 PM"
    if s.ends_with("AM")
        || s.ends_with("am")
        || s.ends_with("PM")
        || s.ends_with("pm")
        || s.ends_with("Am")
        || s.ends_with("Pm")
        || s.ends_with("aM")
        || s.ends_with("pM")
    {
        let (time_part, ampm_part) = s.split_once(' ')?;
        let ampm = ampm_part.to_ascii_uppercase();
        if ampm != "AM" && ampm != "PM" {
            return None;
        }
        let (h_str, m_str) = time_part.split_once(':')?;
        let h: u32 = h_str.parse().ok()?;
        let m: u32 = m_str.parse().ok()?;
        if h == 0 || h > 12 || m > 59 {
            return None;
        }
        let canonical_h = match (h, ampm.as_str()) {
            (12, "AM") => 0,
            (12, "PM") => 12,
            (h, "AM") => h,
            (h, "PM") => h + 12,
            _ => return None,
        };
        return Some(format!("{canonical_h:02}:{m:02}"));
    }

    // 24-hour clock: "H:MM" or "HH:MM"
    let (h_str, m_str) = s.split_once(':')?;
    let h: u32 = h_str.parse().ok()?;
    let m: u32 = m_str.parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some(format!("{h:02}:{m:02}"))
}
