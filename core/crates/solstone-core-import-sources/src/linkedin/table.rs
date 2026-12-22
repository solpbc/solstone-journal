// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reads one CSV file by its column names, whatever their order.

use std::borrow::Cow;

/// Rows above a header: a note, its paragraph and a blank line. More than this
/// is not a header with a note over it.
const HEADER_WITHIN: usize = 10;

#[derive(Debug, Default)]
pub(super) struct Table {
    head: Vec<String>,
    rows: Vec<Vec<String>>,
    /// Rows left out because they do not fit the header or are not text.
    pub unreadable: usize,
}

#[derive(Clone, Copy)]
pub(super) struct Row<'a> {
    head: &'a [String],
    cells: &'a [String],
}

impl Row<'_> {
    /// A column's trimmed text; empty when the export has no such column.
    pub fn get(&self, column: &str) -> &str {
        self.head
            .iter()
            .position(|name| name == column)
            .and_then(|at| self.cells.get(at))
            .map_or("", |cell| cell.trim())
    }
}

/// Text as the owner would read it: one kind of line end, no control characters.
fn clean(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| if c == '\r' { '\n' } else { c })
        .filter(|c| matches!(c, '\n' | '\t') || !c.is_control())
        .collect()
}

fn name(cell: &str) -> String {
    clean(cell).trim().to_lowercase()
}

impl Table {
    /// `None` when no early row has every one of `columns`. `backslash` is for
    /// the one file that writes a quote as `\"`; elsewhere a backslash is text.
    pub fn read(bytes: &[u8], columns: &[&str], backslash: bool) -> Option<Self> {
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let bytes = if backslash {
            Cow::Owned(double_quotes(bytes))
        } else {
            Cow::Borrowed(bytes)
        };
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .from_reader(bytes.as_ref());
        let mut table = Self::default();
        // Split as bytes, so one record that is not text spoils only itself.
        for (at, record) in reader.byte_records().enumerate() {
            let Ok(record) = record else {
                table.unreadable += 1;
                break;
            };
            let cells: Option<Vec<String>> = record
                .iter()
                .map(|cell| std::str::from_utf8(cell).ok().map(clean))
                .collect();
            if table.head.is_empty() {
                let head: Vec<String> = cells.unwrap_or_default().iter().map(|c| name(c)).collect();
                if columns
                    .iter()
                    .all(|column| head.iter().any(|h| h == column))
                {
                    table.head = head;
                } else if at + 1 >= HEADER_WITHIN {
                    return None;
                }
                continue;
            }
            let Some(mut cells) = cells else {
                table.unreadable += 1;
                continue;
            };
            if cells.iter().all(|cell| cell.trim().is_empty()) {
                continue;
            }
            // A trailing comma adds one empty cell to the header or the row.
            while cells.len() > table.head.len() && cells.last().is_some_and(String::is_empty) {
                cells.pop();
            }
            let short = table.head[cells.len().min(table.head.len())..]
                .iter()
                .any(|name| !name.is_empty());
            if short || cells.len() > table.head.len() {
                table.unreadable += 1;
                continue;
            }
            table.rows.push(cells);
        }
        (!table.head.is_empty()).then_some(table)
    }

    pub fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        self.rows.iter().map(|cells| Row {
            head: &self.head,
            cells,
        })
    }
}

/// Rewrite `\"` as `""`. Any other backslash is something the owner typed.
fn double_quotes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes.iter().copied().peekable();
    while let Some(byte) = rest.next() {
        if byte == b'\\' && rest.peek() == Some(&b'"') {
            rest.next();
            out.extend_from_slice(b"\"\"");
        } else {
            out.push(byte);
        }
    }
    out
}
