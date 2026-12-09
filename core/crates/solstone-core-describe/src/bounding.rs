// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub const MAX_LINE_CHARS: usize = 2048;
pub const MAX_EXTRACTION_CHARS: usize = 32_768;
use solstone_core_format::stored_markdown::screen_extraction_bound_note;
use std::sync::LazyLock;

static EXTRACTION_BOUND_MARKER: LazyLock<String> = LazyLock::new(|| {
    format!(
        "\n\n{}",
        screen_extraction_bound_note(solstone_core_cli_copy::ENGLISH)
    )
});

pub fn sanitize_markdown(text: &str) -> String {
    text.split('\n')
        .filter(|line| line.chars().count() <= MAX_LINE_CHARS)
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn bound_extraction_markdown(text: &str) -> (String, bool) {
    let mut sanitized = sanitize_markdown(text);
    let mut changed = sanitized != text;
    let budget = MAX_EXTRACTION_CHARS - EXTRACTION_BOUND_MARKER.chars().count();
    if sanitized.chars().count() > budget {
        sanitized = sanitized.chars().take(budget).collect();
        changed = true;
    }
    if changed {
        sanitized.push_str(&EXTRACTION_BOUND_MARKER);
    }
    (sanitized, changed)
}

/// A markdown answer that stopped at its output ceiling. On a single screen
/// that is almost always a loop, so keep what was read: drop the line the stop
/// cut, collapse a run of three or more identical lines to one, close an open
/// code fence, then bound it as usual and mark it. `None` when nothing is left,
/// so a blank or unbroken answer is still refused.
pub(crate) fn bound_ceiling_markdown(text: &str) -> Option<String> {
    let complete = text.rfind('\n').map_or("", |end| &text[..end]);
    let mut kept: Vec<&str> = Vec::new();
    let mut run = 0;
    for line in complete.split('\n') {
        let same = kept
            .last()
            .is_some_and(|last| last.trim_end() == line.trim_end());
        run = if same { run + 1 } else { 1 };
        kept.push(line);
        // A run reaching three collapses back to its first line.
        if run == 3 {
            kept.truncate(kept.len() - 2);
        } else if run > 3 {
            kept.pop();
        }
    }
    let mut collapsed = kept.join("\n");
    if kept
        .iter()
        .filter(|line| line.trim_start().starts_with("```"))
        .count()
        % 2
        == 1
    {
        collapsed.push_str("\n```");
    }
    let sanitized = sanitize_markdown(&collapsed);
    if sanitized.lines().all(|line| {
        let line = line.trim();
        line.is_empty() || line.starts_with("```")
    }) {
        return None;
    }
    let budget = MAX_EXTRACTION_CHARS - EXTRACTION_BOUND_MARKER.chars().count();
    let mut bounded: String = sanitized.chars().take(budget).collect();
    bounded.push_str(&EXTRACTION_BOUND_MARKER);
    Some(bounded)
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use super::{EXTRACTION_BOUND_MARKER, MAX_EXTRACTION_CHARS, bound_extraction_markdown};

    #[test]
    fn drops_overlong_lines_and_marks_result() {
        let text = format!("kept\n{}\nalso kept", "x".repeat(2049));
        assert_eq!(
            bound_extraction_markdown(&text).0,
            format!("kept\nalso kept{}", *EXTRACTION_BOUND_MARKER)
        );
        assert_eq!(
            EXTRACTION_BOUND_MARKER.as_str(),
            "\n\n[solstone: extraction output bounded before journaling - degenerate length sanitized/truncated]"
        );
    }

    #[test]
    fn caps_many_short_lines_independently_of_line_limit() {
        let text = "short line\n".repeat(4000);
        let (bounded, changed) = bound_extraction_markdown(&text);
        assert!(changed);
        assert!(bounded.ends_with(EXTRACTION_BOUND_MARKER.as_str()));
        assert!(bounded.chars().count() <= MAX_EXTRACTION_CHARS);
    }

    #[test]
    fn leaves_healthy_markdown_byte_identical() {
        let text = "# Heading\n\nA short paragraph with café.";
        assert_eq!(bound_extraction_markdown(text), (text.into(), false));
    }
}
