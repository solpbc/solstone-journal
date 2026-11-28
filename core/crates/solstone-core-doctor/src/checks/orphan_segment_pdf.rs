// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{
    context::CheckContext,
    vocabulary::{Check, RunnerResult, Status, make_result, truncate},
};
use solstone_core_cli_copy as copy;
use std::path::{Path, PathBuf};
pub fn run(context: &CheckContext, check: Check) -> RunnerResult {
    let chronicle = context.journal_path.join("chronicle");
    if !chronicle.is_dir() {
        return Ok(make_result(
            check,
            Status::Skip,
            copy::text("journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable"),
            None::<String>,
        ));
    }
    let mut orphans = pdf_segment_files(&context.journal_path, &chronicle)
        .into_iter()
        .filter(|path| !has_transcript(path.parent().unwrap_or(Path::new(""))))
        .filter_map(|path| {
            path.strip_prefix(&context.journal_path)
                .ok()
                .map(|path| path.display().to_string())
        })
        .collect::<Vec<_>>();
    orphans.sort();
    orphans.dedup();
    if orphans.is_empty() {
        Ok(make_result(
            check,
            Status::Ok,
            copy::text("journal.cli.doctor.orphan.segment.pdf.clear"),
            None::<String>,
        ))
    } else {
        Ok(make_result(
            check,
            Status::Warn,
            context.report_form.counted(
                "journal.cli.doctor.orphan.pdf.found",
                &[("quantity", orphans.len() as u64)],
                &[
                    ("count", &orphans.len()),
                    ("paths", &(truncate(&orphans.join(", "), 360))),
                ],
            ),
            Some(copy::text("journal.cli.doctor.orphan.segment.pdf.repair")),
        ))
    }
}

fn is_pdf_name(name: &std::ffi::OsStr) -> bool {
    Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
}

fn entry_is_dir(entry: &std::fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(ft) if ft.is_dir() => true,
        Ok(ft) if ft.is_symlink() => entry.path().is_dir(),
        _ => false,
    }
}

fn entry_is_file(entry: &std::fs::DirEntry) -> bool {
    match entry.file_type() {
        Ok(ft) if ft.is_file() => true,
        Ok(ft) if ft.is_symlink() => entry.path().is_file(),
        _ => false,
    }
}

/// PDF files held directly in a chronicle segment, in both layouts: a segment
/// under a stream directory (`<day>/<stream>/<segment>/`) and a default-stream
/// segment that sits directly in the day (`<day>/<segment>/`).
fn pdf_segment_files(journal: &Path, chronicle: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Ok(days) = std::fs::read_dir(chronicle) else {
        return files;
    };
    for day_entry in days.filter_map(Result::ok) {
        if !entry_is_dir(&day_entry) {
            continue;
        }
        let day_path = day_entry.path();
        visit_pdfs(&day_path, 1, &mut files);
        if let Ok(segments) = solstone_core_journal_io::iter_segments_skipping_unreadable_streams(
            journal,
            solstone_core_journal_io::PathOrDay::Directory(&day_path),
        ) {
            for segment in segments
                .iter()
                .filter(|segment| segment.stream().is_direct())
            {
                let Ok(entries) = std::fs::read_dir(segment.path()) else {
                    continue;
                };
                for entry in entries.filter_map(Result::ok) {
                    if is_pdf_name(&entry.file_name()) && entry_is_file(&entry) {
                        files.push(entry.path());
                    }
                }
            }
        }
    }
    files
}

fn visit_pdfs(root: &Path, depth: usize, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        if depth == 3 {
            if is_pdf_name(&entry.file_name()) && entry_is_file(&entry) {
                files.push(entry.path());
            }
        } else if entry_is_dir(&entry) {
            visit_pdfs(&entry.path(), depth + 1, files);
        }
    }
}
fn has_transcript(parent: &Path) -> bool {
    std::fs::read_dir(parent).ok().is_some_and(|entries| {
        entries.filter_map(Result::ok).any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .ends_with("_transcript.md")
        })
    })
}
