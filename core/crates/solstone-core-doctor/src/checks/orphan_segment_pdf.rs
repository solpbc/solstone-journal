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
    let mut orphans = orphan_pdf_paths(&context.journal_path, &chronicle);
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

/// Single-pass walk over `chronicle/` collecting orphaned PDF paths from both
/// layouts: named-stream segments (`<day>/<stream>/<segment>/*.pdf`) and direct
/// default-stream segments (`<day>/<segment>/*.pdf`, plus any depth-3 nested
/// subdirectories matching the prior depth-3 walk). Each segment directory is
/// read once to collect `.pdf` files and check for a sibling `*_transcript.md`.
fn orphan_pdf_paths(journal: &Path, chronicle: &Path) -> Vec<String> {
    let mut orphans = Vec::new();
    let Ok(days) = std::fs::read_dir(chronicle) else {
        return orphans;
    };
    for day_entry in days.filter_map(Result::ok) {
        if !entry_is_dir(&day_entry) {
            continue;
        }
        let Ok(depth1_entries) = std::fs::read_dir(day_entry.path()) else {
            continue;
        };
        for depth1 in depth1_entries.filter_map(Result::ok) {
            if !entry_is_dir(&depth1) {
                continue;
            }
            let is_direct = solstone_core_journal_io::segment_key_os(&depth1.file_name()).is_some();
            let Ok(depth2_entries) = std::fs::read_dir(depth1.path()) else {
                continue;
            };
            let mut direct_pdfs: Vec<PathBuf> = Vec::new();
            let mut direct_has_transcript = false;
            for depth2 in depth2_entries.filter_map(Result::ok) {
                if is_direct {
                    let name = depth2.file_name();
                    if name.to_string_lossy().ends_with("_transcript.md") {
                        direct_has_transcript = true;
                    } else if is_pdf_name(&name) && entry_is_file(&depth2) {
                        direct_pdfs.push(depth2.path());
                    }
                }
                if entry_is_dir(&depth2) {
                    collect_segment_dir_orphans(journal, &depth2.path(), &mut orphans);
                }
            }
            if is_direct && !direct_has_transcript {
                for pdf in direct_pdfs {
                    if let Ok(rel) = pdf.strip_prefix(journal) {
                        orphans.push(rel.display().to_string());
                    }
                }
            }
        }
    }
    orphans
}

fn collect_segment_dir_orphans(journal: &Path, segment_dir: &Path, orphans: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(segment_dir) else {
        return;
    };
    let mut pdfs: Vec<PathBuf> = Vec::new();
    let mut has_transcript = false;
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        if name.to_string_lossy().ends_with("_transcript.md") {
            has_transcript = true;
        } else if is_pdf_name(&name) && entry_is_file(&entry) {
            pdfs.push(entry.path());
        }
    }
    if !has_transcript {
        for pdf in pdfs {
            if let Ok(rel) = pdf.strip_prefix(journal) {
                orphans.push(rel.display().to_string());
            }
        }
    }
}
