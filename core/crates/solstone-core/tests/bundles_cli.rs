// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the hidden command prints is numbers and codes, whatever is in the
//! files.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};

fn bundles(journal: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_solstone-core"))
        .arg("__bundles")
        .args(args)
        .env("SOLSTONE_JOURNAL", journal)
        .env_remove("RUST_LOG")
        .output()
        .unwrap()
}

/// All of its sheets are the same part. With more than one, its reader warns
/// about that with their names.
fn workbook(path: &Path, sheets: &[&str]) {
    let sheets = sheets.iter().enumerate().map(|(n, name)| {
        let id = n + 1;
        format!(r#"<sheet name="{name}" sheetId="{id}" r:id="rId1"/>"#)
    });
    let sheets = sheets.collect::<String>();
    let xml = "http://schemas.openxmlformats.org";
    let parts = [
        (
            "[Content_Types].xml",
            format!(
                r#"<Types xmlns="{xml}/package/2006/content-types">
                <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
                <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
                <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
                </Types>"#
            ),
        ),
        (
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{xml}/package/2006/relationships">
                <Relationship Id="rId1" Type="{xml}/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
                </Relationships>"#
            ),
        ),
        (
            "xl/workbook.xml",
            format!(
                r#"<workbook xmlns="{xml}/spreadsheetml/2006/main" xmlns:r="{xml}/officeDocument/2006/relationships"><sheets>{sheets}</sheets></workbook>"#
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            format!(
                r#"<Relationships xmlns="{xml}/package/2006/relationships">
                <Relationship Id="rId1" Type="{xml}/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
                </Relationships>"#
            ),
        ),
        (
            "xl/worksheets/sheet1.xml",
            format!(
                r#"<worksheet xmlns="{xml}/spreadsheetml/2006/main"><sheetData>
                <row r="1"><c r="A1" t="inlineStr"><is><t>canary cell</t></is></c></row>
                </sheetData></worksheet>"#
            ),
        ),
    ];
    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, contents) in parts {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(name, options).unwrap();
        zip.write_all(contents.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn a_readers_warnings_go_nowhere() {
    let (journal, source) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let config = journal.path().join("config");
    fs::create_dir(&config).unwrap();
    fs::write(
        config.join("journal.json"),
        r#"{"bundles":{"released":true}}"#,
    )
    .unwrap();
    workbook(&source.path().join("fine.xlsx"), &["canary"]);
    workbook(
        &source.path().join("odd.xlsx"),
        &["canary one", "canary two"],
    );
    let added = bundles(journal.path(), &["add", source.path().to_str().unwrap()]);
    let said = String::from_utf8(added.stdout).unwrap();
    assert_eq!(added.status.code(), Some(0), "{said}");
    assert_eq!(String::from_utf8(added.stderr).unwrap(), "");
    assert!(!said.contains("canary"), "{said}");
    // Both were read, though.
    let bundles = fs::read_dir(journal.path().join("bundles/.workspace")).unwrap();
    let read = bundles
        .filter_map(|bundle| fs::read_to_string(bundle.unwrap().path().join("insides")).ok())
        .collect::<String>();
    assert!(read.contains("canary cell"), "{read}");
    assert!(read.contains("damaged"), "{read}");
}
