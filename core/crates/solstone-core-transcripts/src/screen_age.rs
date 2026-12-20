// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Screen text marked by how long it has been showing, for an activity's story.
//!
//! Every frame reads as a complete screen under its own time, so a line that
//! stays put (an old command in a background terminal, an agent's earlier
//! edit) reads as if it happened at each frame's time. Here a line already
//! shown in an earlier frame of the same capture is marked: "already on screen
//! before this activity began" when it showed in the stream's segment before
//! the activity, otherwise "unchanged since" the time it first showed. Nothing
//! is removed, and new lines read as they always have.
//!
//! A line is aged by its words, with one exception for a command typed again,
//! where the reader asks for it (Sense and an activity's story). Each frame is
//! lined up in order with the frame before it in the same field or pane. When
//! the screen grows past the last line that lines up, above whatever stays at
//! the bottom (a prompt, an input box), a line it grew by is new if the screen
//! scrolled (the top of the frame before is gone) or if its words also show
//! above it. Every other line, including earlier output scrolled back into
//! view or a screen read further down than before without scrolling, keeps the
//! age of its words.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use jiff::SignedDuration;
use jiff::civil::DateTime;
use serde_json::Value;

use super::{Segment, segment_times};

/// The mark on a line that showed before the activity's first segment.
pub(crate) const BEFORE_ACTIVITY: &str = "(already on screen before this activity began) ";
/// The mark on a line that showed before the segment a segment talent reads.
pub(crate) const BEFORE_SEGMENT: &str = "(already on screen before this segment began) ";

/// A line this short (a border, a lone bracket) carries no event worth marking.
const MIN_MARKED_CHARS: usize = 3;

/// Above this many line pairs a frame is aged by its words alone.
const MAX_ALIGNED_PAIRS: usize = 1_000_000;

/// Each line of a frame's field or pane, by the text it shows.
type Shown = Vec<String>;

/// The marked text of every screen capture file in `span`, by path. `prior` is
/// the stream's segment just before the span: its frames only say what was
/// already showing, and a line from it reads `before`. With `terminals` off, a
/// terminal capture's panes are left exactly as written. With `typed_again`, a
/// line typed again below where the screen ran on reads as new.
pub(crate) fn mark_span(
    day: &str,
    prior: Option<&Segment>,
    span: &[Segment],
    is_screen: impl Fn(&str) -> bool,
    before: &'static str,
    terminals: bool,
    typed_again: bool,
) -> BTreeMap<PathBuf, String> {
    let mut marked = BTreeMap::new();
    let Some(activity_start) = span
        .first()
        .and_then(|segment| segment_times(day, &segment.key))
        .map(|(start, _)| start)
    else {
        return marked;
    };
    // First time each line showed, per capture file name.
    let mut first_seen = BTreeMap::<(String, String), DateTime>::new();
    // The last frame of each field or pane, per capture file name.
    let mut previous = BTreeMap::<(String, String), Shown>::new();
    for (index, segment) in prior.into_iter().chain(span).enumerate() {
        let in_span = prior.is_none() || index > 0;
        let Some((start, _)) = segment_times(day, &segment.key) else {
            continue;
        };
        for path in super::sorted_files(&segment.path) {
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !is_screen(name) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let mut ages = Ages {
                file: name.to_owned(),
                first_seen: &mut first_seen,
                previous: &mut previous,
                activity_start,
                at: start,
                mark: in_span,
                before,
                terminals,
                typed_again,
            };
            let mut out = String::with_capacity(text.len());
            for line in text.lines() {
                out.push_str(&ages.record(start, line));
                out.push('\n');
            }
            if in_span {
                marked.insert(path, out);
            }
        }
    }
    marked
}

struct Ages<'a> {
    file: String,
    first_seen: &'a mut BTreeMap<(String, String), DateTime>,
    previous: &'a mut BTreeMap<(String, String), Shown>,
    activity_start: DateTime,
    at: DateTime,
    mark: bool,
    before: &'static str,
    terminals: bool,
    typed_again: bool,
}

impl Ages<'_> {
    /// One JSONL row, marked when it is a frame; any other row as it was.
    fn record(&mut self, segment_start: DateTime, line: &str) -> String {
        let Ok(Value::Object(mut frame)) = serde_json::from_str::<Value>(line) else {
            return line.to_owned();
        };
        let Some(seconds) = frame.get("timestamp").and_then(Value::as_f64) else {
            return line.to_owned();
        };
        let Ok(at) =
            segment_start.checked_add(SignedDuration::from_millis((seconds * 1000.0) as i64))
        else {
            return line.to_owned();
        };
        self.at = at;
        let Some(Value::Object(content)) = frame.get_mut("content") else {
            return line.to_owned();
        };
        let mut seen = Vec::new();
        let mut changed = false;
        for (category, value) in content.iter_mut() {
            match value {
                Value::String(text) => {
                    let marked = self.text(category, text, &mut seen);
                    changed |= marked != *text;
                    *text = marked;
                }
                Value::Object(tmux) if category == "tmux" && self.terminals => {
                    if let Some(Value::Array(panes)) = tmux.get_mut("panes") {
                        for (index, pane) in panes
                            .iter_mut()
                            .filter_map(Value::as_object_mut)
                            .enumerate()
                        {
                            let key = match pane.get("id").and_then(Value::as_str) {
                                Some(id) => format!("tmux pane {id}"),
                                None => format!("tmux pane #{index}"),
                            };
                            if let Some(Value::String(text)) = pane.get_mut("content") {
                                let marked = self.text(&key, text, &mut seen);
                                changed |= marked != *text;
                                *text = marked;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // A line counts as shown once its whole frame is read, so repeats
        // within one frame stay unmarked.
        for line in seen {
            self.first_seen
                .entry((self.file.clone(), line))
                .or_insert(self.at);
        }
        if !changed {
            return line.to_owned();
        }
        serde_json::to_string(&Value::Object(frame)).unwrap_or_else(|_| line.to_owned())
    }

    fn text(&mut self, field: &str, text: &str, seen: &mut Vec<String>) -> String {
        let ends_with_newline = text.ends_with('\n');
        let lines = text.lines().collect::<Vec<_>>();
        // A terminal redraws the same words with different escape codes, so a
        // line is known by the text it shows.
        let shown = lines.iter().map(|line| visible(line)).collect::<Vec<_>>();
        let key = (self.file.clone(), field.to_owned());
        let retyped = self
            .typed_again
            .then(|| self.previous.get(&key))
            .flatten()
            .map(|before| typed_again(before, &shown))
            .unwrap_or_else(|| vec![false; shown.len()]);
        let ages = shown
            .iter()
            .zip(&retyped)
            .map(|(words, &retyped)| {
                if retyped {
                    return Some(self.at);
                }
                self.first_seen
                    .get(&(self.file.clone(), words.clone()))
                    .copied()
            })
            .collect::<Vec<_>>();
        let mut out = lines
            .iter()
            .zip(&shown)
            .zip(&ages)
            .map(|((line, words), age)| {
                let marked = self.mark && words.chars().count() >= MIN_MARKED_CHARS;
                if !marked {
                    return (*line).to_owned();
                }
                match age {
                    Some(age) if *age < self.activity_start => format!("{}{line}", self.before),
                    Some(age) if *age < self.at => {
                        format!("(unchanged since {}) {line}", clock(*age))
                    }
                    _ => (*line).to_owned(),
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        if ends_with_newline {
            out.push('\n');
        }
        seen.extend(shown.iter().cloned());
        if self.typed_again {
            self.previous.insert(key, shown);
        }
        out
    }
}

/// Which lines of `now` are a command typed again: lines the screen grew by
/// since the frame `before`, after the last line that lines up with it and
/// above whatever stays at the bottom (a prompt, an input box, a status line),
/// when the screen scrolled (the top of `before` is gone) or the same words
/// still show above. A screen read further down than before, without
/// scrolling, grows by lines that show nowhere above, so it is left alone.
fn typed_again(before: &Shown, now: &[String]) -> Vec<bool> {
    let mut typed = vec![false; now.len()];
    let substantive = |words: &String| words.chars().count() >= MIN_MARKED_CHARS;
    let matched = align(before, now);
    // How many substantive lines of `before` come after each of its lines.
    let mut after = vec![0usize; before.len() + 1];
    for index in (0..before.len()).rev() {
        after[index] = after[index + 1] + usize::from(substantive(&before[index]));
    }
    let lined = (0..now.len())
        .filter(|&index| substantive(&now[index]))
        .filter_map(|index| matched[index].map(|at| (index, at)))
        .collect::<Vec<_>>();
    let grown = |from: usize| {
        (from + 1..now.len()).any(|index| matched[index].is_none() && substantive(&now[index]))
    };
    // The last line that lines up, with every later line of `before` lined up
    // below it, and something new below it.
    let Some(anchor) = lined
        .iter()
        .enumerate()
        .rev()
        .find(|&(position, &(index, at))| {
            lined.len() - position - 1 == after[at + 1] && grown(index)
        })
        .map(|(_, &(index, _))| index)
    else {
        return typed;
    };
    let scrolled = before
        .iter()
        .position(substantive)
        .is_some_and(|top| !matched.contains(&Some(top)));
    for index in anchor + 1..now.len() {
        typed[index] = matched[index].is_none()
            && substantive(&now[index])
            && (scrolled || now[..index].contains(&now[index]));
    }
    typed
}

/// For each line of `now`, the line of `before` it lines up with, if any: the
/// longest run of equal lines kept in order. A frame too large to line up is
/// left unmatched, and its lines are aged by their words.
fn align(before: &Shown, now: &[String]) -> Vec<Option<usize>> {
    let mut matched = vec![None; now.len()];
    let (rows, cols) = (before.len(), now.len());
    if rows == 0 || cols == 0 || rows.saturating_mul(cols) > MAX_ALIGNED_PAIRS {
        return matched;
    }
    // lengths[i][j]: the longest run in before[i..] and now[j..].
    let mut lengths = vec![vec![0u32; cols + 1]; rows + 1];
    for i in (0..rows).rev() {
        for j in (0..cols).rev() {
            lengths[i][j] = if before[i] == now[j] {
                lengths[i + 1][j + 1] + 1
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < rows && j < cols {
        if before[i] == now[j] {
            matched[j] = Some(i);
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    matched
}

/// The text a line shows: terminal escape sequences removed, outer spaces trimmed.
fn visible(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        match chars.next() {
            // CSI: parameters and intermediates, then one final byte.
            Some('[') => {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            // OSC: up to BEL or ESC \.
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\u{7}' || (c == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            // A charset designation carries one more byte.
            Some('(' | ')') => {
                chars.next();
            }
            _ => {}
        }
    }
    out.trim().to_owned()
}

/// "10:03 PM", as the story's own times read.
fn clock(time: DateTime) -> String {
    time.strftime("%-I:%M %p").to_string()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::TempDir;

    use crate::{
        Sources, TalentSource, cluster_period_for_screen_talent,
        cluster_period_for_terminal_sense_with_memory, cluster_period_with_memory,
        cluster_span_with_memory, cluster_span_with_screen_age_with_memory,
    };

    const DAY: &str = "20260101";

    fn frames(root: &TempDir, segment: &str, file: &str, rows: &[serde_json::Value]) {
        let dir = root
            .path()
            .join("chronicle")
            .join(DAY)
            .join("laptop")
            .join(segment);
        fs::create_dir_all(&dir).unwrap();
        let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
        fs::write(dir.join(file), text).unwrap();
    }

    fn screen(seconds: f64, content: serde_json::Value) -> serde_json::Value {
        json!({"frame_id": 1, "timestamp": seconds, "requests": [],
               "analysis": {"visual_description": "A code editor", "primary": "code", "secondary": "terminal", "overlap": true},
               "content": content})
    }

    fn tmux(seconds: f64, pane: &str) -> serde_json::Value {
        json!({"frame_id": 1, "timestamp": seconds, "requests": [],
               "analysis": {"visual_description": "Terminal session 'kit'", "primary": "tmux", "secondary": "none", "overlap": false},
               "content": {"tmux": {"session": "kit", "window": {"id": "@1", "index": 0, "name": "bash"},
                                    "panes": [{"id": "%1", "index": 0, "active": true, "content": pane}]}}})
    }

    #[test]
    fn a_story_reads_lines_that_stay_on_screen_marked_and_new_lines_as_they_are() {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        frames(
            &root,
            "095500_300",
            file,
            &[screen(30.0, json!({"terminal": "$ chmod 000 notes"}))],
        );
        frames(
            &root,
            "095500_300",
            "tmux_kit_screen.jsonl",
            &[tmux(40.0, "$ mv a b")],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[
                screen(
                    40.0,
                    json!({"code": "fn load() {}", "terminal": "$ chmod 000 notes"}),
                ),
                screen(
                    200.0,
                    json!({"code": "fn load() {}\n    validate()?;", "terminal": "$ chmod 000 notes"}),
                ),
            ],
        );
        frames(
            &root,
            "100000_300",
            "tmux_kit_screen.jsonl",
            &[tmux(10.0, "$ mv a b\n$ ls")],
        );
        frames(
            &root,
            "100500_300",
            "tmux_kit_screen.jsonl",
            // The same words redrawn with other escape codes.
            &[tmux(10.0, "$ mv a b\n\u{1b}[1m$ ls\u{1b}[0m\n$ git status")],
        );
        let sources = Sources {
            transcripts: false,
            percepts: true,
            talents: TalentSource::Disabled,
            voices: None,
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        let span = ["100000_300", "100500_300"];
        let (aged, _, _) = cluster_span_with_screen_age_with_memory(
            root.path(),
            DAY,
            &span,
            &sources,
            Some("laptop"),
        )
        .unwrap();
        let aged = aged.text;
        // Showing before the activity began, on the desktop and in a terminal.
        assert_eq!(
            aged.matches("(already on screen before this activity began) $ chmod 000 notes")
                .count(),
            2,
            "{aged}"
        );
        assert_eq!(
            aged.matches("(already on screen before this activity began) $ mv a b")
                .count(),
            2,
            "{aged}"
        );
        // Unchanged since its first frame in the activity.
        assert!(
            aged.contains("(unchanged since 10:00 AM) fn load() {}"),
            "{aged}"
        );
        assert!(
            aged.contains("(unchanged since 10:00 AM) \\u001b[1m$ ls"),
            "{aged}"
        );
        // New lines read as they are, and the segment before is not read out.
        assert!(aged.contains("\n    validate()?;"), "{aged}");
        assert!(aged.contains("\\n$ git status"), "{aged}");
        assert!(!aged.contains("09:55:30"), "{aged}");

        let (plain, _, _) =
            cluster_span_with_memory(root.path(), DAY, &span, &sources, Some("laptop")).unwrap();
        assert!(
            !plain.text.contains("already on screen") && !plain.text.contains("unchanged since"),
            "{}",
            plain.text
        );
    }

    #[test]
    fn the_screen_record_and_sense_read_desktop_lines_from_the_segment_before_marked_and_terminals_as_they_were()
     {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        frames(
            &root,
            "095500_300",
            file,
            &[screen(30.0, json!({"terminal": "$ chmod 000 notes"}))],
        );
        frames(
            &root,
            "095500_300",
            "tmux_kit_screen.jsonl",
            &[tmux(40.0, "$ mv a b")],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[
                screen(
                    40.0,
                    json!({"code": "fn load() {}", "terminal": "$ chmod 000 notes"}),
                ),
                screen(
                    200.0,
                    json!({"code": "fn load() {}\n    validate()?;", "terminal": "$ chmod 000 notes"}),
                ),
            ],
        );
        frames(
            &root,
            "100000_300",
            "tmux_kit_screen.jsonl",
            &[tmux(10.0, "$ mv a b\n$ ls")],
        );
        let sources = Sources {
            transcripts: false,
            percepts: true,
            talents: TalentSource::Disabled,
            voices: None,
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        let (record, _) = cluster_period_for_screen_talent(
            root.path(),
            DAY,
            "100000_300",
            &sources,
            Some("laptop"),
        );
        let record = record.text;
        assert_eq!(
            record
                .matches("(already on screen before this segment began) $ chmod 000 notes")
                .count(),
            2,
            "{record}"
        );
        assert!(
            record.contains("(unchanged since 10:00 AM) fn load() {}"),
            "{record}"
        );
        assert!(!record.contains("this activity began"), "{record}");
        // The terminal reading marks earlier work itself: its capture is read as written.
        assert!(!record.contains(") $ mv a b"), "{record}");
        // Sense reads the segment with the same marks.
        let (sense, _, _) = cluster_period_for_terminal_sense_with_memory(
            root.path(),
            DAY,
            "100000_300",
            &sources,
            Some("laptop"),
        );
        assert_eq!(
            sense
                .text
                .matches("(already on screen before this segment began) $ chmod 000 notes")
                .count(),
            2,
            "{}",
            sense.text
        );
        assert!(
            sense
                .text
                .contains("(unchanged since 10:00 AM) fn load() {}"),
            "{}",
            sense.text
        );
        assert!(!sense.text.contains(") $ mv a b"), "{}", sense.text);
        let (other, _, _) =
            cluster_period_with_memory(root.path(), DAY, "100000_300", &sources, Some("laptop"));
        assert!(
            !other.text.contains("already on screen") && !other.text.contains("unchanged since"),
            "{}",
            other.text
        );
    }

    fn sense_text(root: &TempDir, segment: &str) -> String {
        let sources = Sources {
            transcripts: false,
            percepts: true,
            talents: TalentSource::Disabled,
            voices: None,
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        cluster_period_for_terminal_sense_with_memory(
            root.path(),
            DAY,
            segment,
            &sources,
            Some("laptop"),
        )
        .0
        .text
    }

    #[test]
    fn a_command_typed_again_below_what_was_showing_reads_as_new() {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        frames(
            &root,
            "095500_300",
            file,
            &[screen(
                40.0,
                json!({"terminal": "$ git pull\nerror: local changes would be overwritten"}),
            )],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[screen(
                60.0,
                json!({"terminal": "$ git pull\nerror: local changes would be overwritten\n$ git stash\nSaved working directory"}),
            )],
        );
        frames(
            &root,
            "100500_300",
            file,
            &[screen(
                30.0,
                json!({"terminal": "$ git pull\nerror: local changes would be overwritten\n$ git stash\nSaved working directory\n$ git pull\nFast-forward"}),
            )],
        );
        let text = sense_text(&root, "100500_300");
        let before = "(already on screen before this segment began) ";
        assert_eq!(
            text.matches(&format!("{before}$ git pull")).count(),
            1,
            "{text}"
        );
        assert!(text.contains(&format!("{before}$ git stash")), "{text}");
        assert!(
            text.contains(&format!(
                "{before}Saved working directory\n$ git pull\nFast-forward"
            )),
            "{text}"
        );
    }

    #[test]
    fn earlier_output_scrolled_back_into_view_stays_marked() {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        frames(
            &root,
            "095500_300",
            file,
            &[screen(
                40.0,
                json!({"terminal": "$ make test\ntest result: ok"}),
            )],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[
                screen(20.0, json!({"terminal": "$ cargo fmt\nformatted 3 files"})),
                screen(200.0, json!({"terminal": "$ make test\ntest result: ok"})),
            ],
        );
        let text = sense_text(&root, "100000_300");
        assert!(
            text.contains("(already on screen before this segment began) $ make test"),
            "{text}"
        );
        assert!(!text.contains(") $ cargo fmt"), "{text}");
    }

    #[test]
    fn a_screen_read_in_another_order_stays_marked() {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        frames(
            &root,
            "095500_300",
            file,
            &[screen(
                40.0,
                json!({"browsing": "Inbox\n$ git push --force origin main\nDraft saved"}),
            )],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[screen(
                30.0,
                json!({"browsing": "Draft saved\nInbox\n$ git push --force origin main"}),
            )],
        );
        let text = sense_text(&root, "100000_300");
        assert!(
            text.contains(
                "(already on screen before this segment began) $ git push --force origin main"
            ),
            "{text}"
        );
    }

    #[test]
    fn a_screen_read_further_down_than_before_stays_marked() {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        frames(
            &root,
            "095500_300",
            file,
            &[
                screen(
                    20.0,
                    json!({"messaging": "Remove the system label\nDone. Removed the label and its style"}),
                ),
                screen(200.0, json!({"messaging": "Remove the system label"})),
            ],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[screen(
                30.0,
                json!({"messaging": "Remove the system label\nDone. Removed the label and its style"}),
            )],
        );
        let text = sense_text(&root, "100000_300");
        assert!(
            text.contains(
                "(already on screen before this segment began) Done. Removed the label and its style"
            ),
            "{text}"
        );
    }

    #[test]
    fn a_command_typed_again_after_the_first_scrolled_off_reads_as_new() {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        frames(
            &root,
            "095500_300",
            file,
            &[screen(
                40.0,
                json!({"terminal": "$ git pull\nerror: local changes would be overwritten"}),
            )],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[screen(
                60.0,
                json!({"terminal": "$ git pull\nerror: local changes would be overwritten\n$ git stash\nSaved working directory"}),
            )],
        );
        frames(
            &root,
            "100500_300",
            file,
            &[screen(
                30.0,
                json!({"terminal": "$ git stash\nSaved working directory\n$ git pull\nFast-forward"}),
            )],
        );
        let text = sense_text(&root, "100500_300");
        assert!(
            text.contains("(already on screen before this segment began) $ git stash"),
            "{text}"
        );
        assert!(
            text.contains("Saved working directory\n$ git pull\nFast-forward"),
            "{text}"
        );
        // The screen write-up keeps reading lines by their words alone.
        let sources = Sources {
            transcripts: false,
            percepts: true,
            talents: TalentSource::Disabled,
            voices: None,
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        let (record, _) = cluster_period_for_screen_talent(
            root.path(),
            DAY,
            "100500_300",
            &sources,
            Some("laptop"),
        );
        assert!(
            record
                .text
                .contains("(already on screen before this segment began) $ git pull"),
            "{}",
            record.text
        );
    }

    fn story_text(root: &TempDir, span: &[&str]) -> String {
        let sources = Sources {
            transcripts: false,
            percepts: true,
            talents: TalentSource::Disabled,
            voices: None,
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        cluster_span_with_screen_age_with_memory(root.path(), DAY, span, &sources, Some("laptop"))
            .unwrap()
            .0
            .text
    }

    #[test]
    fn a_command_typed_again_above_a_prompt_that_stays_reads_as_new() {
        let root = TempDir::new().unwrap();
        let file = "center_DP-1_screen.jsonl";
        let prompt = "kit@box:~/repo$";
        frames(
            &root,
            "095500_300",
            file,
            &[screen(
                40.0,
                json!({"terminal": format!("{prompt} git pull\nerror: local changes would be overwritten\n{prompt}")}),
            )],
        );
        frames(
            &root,
            "100000_300",
            file,
            &[screen(
                60.0,
                json!({"terminal": format!("{prompt} git pull\nerror: local changes would be overwritten\n{prompt} git stash\nSaved working directory\n{prompt}")}),
            )],
        );
        frames(
            &root,
            "100500_300",
            file,
            &[screen(
                30.0,
                json!({"terminal": format!("{prompt} git stash\nSaved working directory\n{prompt} git pull\nFast-forward\n{prompt}")}),
            )],
        );
        let sense = sense_text(&root, "100500_300");
        let segment = "(already on screen before this segment began) ";
        assert!(
            sense.contains(&format!("{segment}{prompt} git stash")),
            "{sense}"
        );
        assert!(
            sense.contains(&format!(
                "{segment}Saved working directory\n{prompt} git pull\nFast-forward"
            )),
            "{sense}"
        );
        let story = story_text(&root, &["100000_300", "100500_300"]);
        let activity = "(already on screen before this activity began) ";
        assert!(
            story.contains(&format!("{activity}{prompt} git pull")),
            "{story}"
        );
        assert!(
            story.contains(&format!(
                "Saved working directory\n{prompt} git pull\nFast-forward"
            )),
            "{story}"
        );
    }
}
