// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Spawned-binary reachability coverage for the native journal importer.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use serde_json::Value;
use solstone_core_removals::{Action, Surface};
use solstone_core_segment::SUPERVISOR_MESSAGE;
use tempfile::TempDir;
use zip::write::SimpleFileOptions;

const GRAMMAR: &str = include_str!("../../../fixtures/import_reference_grammar.json");
const ORACLE: &str = include_str!("../../../fixtures/import_cli_help_oracle.json");
const TOP_LEVEL_USAGE: &str = "solstone-core --version";

#[derive(Clone, Copy)]
enum Input {
    Audio,
    Text,
    Ics,
    Vault,
    Pdf,
    Image,
    Archive,
    Claude,
    Chatgpt,
    Gemini,
    AppleExport,
    Oura,
}

#[derive(Clone, Copy)]
enum Invocation {
    GenericAudio,
    GenericAudioDryRun,
    GenericText,
    GenericAutoTimestamp,
    UnclassifiedMedia,
    Structured { source: &'static str, input: Input },
    ListImporters,
    ListImportersJson,
    Backends,
    RetiredObsidianSync,
    RetiredObsidianSource,
    UnrecognisedNotesFolder,
    SyncPlaudSave,
    ConnectUnknown,
}

impl Invocation {
    fn writes_journal_state(self) -> bool {
        matches!(
            self,
            Self::Structured {
                source: "document" | "image" | "journal_archive",
                ..
            }
        )
    }
}

#[derive(Clone, Copy)]
enum Stream {
    Stdout,
    Stderr,
}

struct Expected {
    exit: i32,
    stream: Stream,
    identifies: &'static str,
}

struct ModeCase {
    name: &'static str,
    invocations: &'static [(Invocation, Expected)],
}

const MODE_CASES: &[ModeCase] = &[
    ModeCase {
        name: "generic media",
        invocations: &[
            // The preview runs first, on a pristine journal: it reaches the audio
            // body's size preview, and the import after it proves it recorded nothing.
            (
                Invocation::GenericAudioDryRun,
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "1 segment across 1 day\n",
                },
            ),
            (
                Invocation::GenericAudio,
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "Generic audio import complete: segments=1 files_created=1\n",
                },
            ),
            (
                Invocation::GenericText,
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "Generic text import complete",
                },
            ),
            (
                Invocation::GenericAutoTimestamp,
                Expected {
                    exit: 1,
                    stream: Stream::Stderr,
                    identifies: "Could not detect timestamp",
                },
            ),
            (
                Invocation::UnclassifiedMedia,
                Expected {
                    exit: 1,
                    stream: Stream::Stderr,
                    identifies: "could not tell what kind of export this is; name it with --source",
                },
            ),
        ],
    },
    ModeCase {
        name: "structured sources",
        invocations: &[
            (
                Invocation::Structured {
                    source: "ics",
                    input: Input::Ics,
                },
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "2 segments across 2 days\n",
                },
            ),
            (
                Invocation::Structured {
                    source: "document",
                    input: Input::Pdf,
                },
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "document import complete: entries_written=1",
                },
            ),
            (
                Invocation::Structured {
                    source: "image",
                    input: Input::Image,
                },
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "image import complete: entries_written=1",
                },
            ),
            (
                Invocation::Structured {
                    source: "journal_archive",
                    input: Input::Archive,
                },
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "journal_archive import complete: segments_copied=1",
                },
            ),
            (
                Invocation::Structured {
                    source: "chatgpt",
                    input: Input::Chatgpt,
                },
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "1 segment across 1 day\n",
                },
            ),
            (
                Invocation::Structured {
                    source: "claude",
                    input: Input::Claude,
                },
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "1 segment across 1 day\n",
                },
            ),
            (
                Invocation::Structured {
                    source: "gemini",
                    input: Input::Gemini,
                },
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "1 segment across 1 day\n",
                },
            ),
        ],
    },
    ModeCase {
        name: "apple native return",
        invocations: &[(
            Invocation::Structured {
                source: "apple_health",
                input: Input::AppleExport,
            },
            Expected {
                exit: 0,
                stream: Stream::Stdout,
                identifies: "\"source\":\"apple_health\"",
            },
        )],
    },
    ModeCase {
        name: "oura file refusal",
        invocations: &[(
            Invocation::Structured {
                source: "oura",
                input: Input::Oura,
            },
            Expected {
                exit: 1,
                stream: Stream::Stderr,
                identifies: "Oura body data imports through sync; use solstone journal importer --sync oura",
            },
        )],
    },
    ModeCase {
        name: "importer listing",
        invocations: &[
            (
                Invocation::ListImporters,
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "File importers:",
                },
            ),
            (
                Invocation::ListImportersJson,
                Expected {
                    exit: 0,
                    stream: Stream::Stdout,
                    identifies: "\"journal_archive\"",
                },
            ),
        ],
    },
    ModeCase {
        name: "backends",
        invocations: &[(
            Invocation::Backends,
            Expected {
                exit: 0,
                stream: Stream::Stdout,
                identifies: "Syncable backends:",
            },
        )],
    },
    ModeCase {
        name: "sync",
        invocations: &[
            (
                Invocation::RetiredObsidianSync,
                Expected {
                    exit: 1,
                    stream: Stream::Stderr,
                    identifies: "importing a folder of notes is gone",
                },
            ),
            (
                Invocation::RetiredObsidianSource,
                Expected {
                    exit: 1,
                    stream: Stream::Stderr,
                    identifies: "importing a folder of notes is gone",
                },
            ),
            (
                Invocation::UnrecognisedNotesFolder,
                Expected {
                    exit: 1,
                    stream: Stream::Stderr,
                    identifies: "could not tell what kind of export this is",
                },
            ),
            (
                Invocation::SyncPlaudSave,
                Expected {
                    exit: 1,
                    stream: Stream::Stderr,
                    identifies: "Plaud credential is not configured",
                },
            ),
        ],
    },
    ModeCase {
        name: "connect",
        invocations: &[(
            Invocation::ConnectUnknown,
            Expected {
                exit: 1,
                stream: Stream::Stderr,
                identifies: "Unknown connect backend: unknown",
            },
        )],
    },
];

struct Inputs {
    audio: PathBuf,
    text: PathBuf,
    ics: PathBuf,
    vault: PathBuf,
    pdf: PathBuf,
    image: PathBuf,
    archive: PathBuf,
    claude: PathBuf,
    chatgpt: PathBuf,
    gemini: PathBuf,
    apple_export: PathBuf,
    oura: PathBuf,
}

impl Inputs {
    fn create(journal: &TempDir) -> Self {
        let directory = journal.path().join("inputs");
        fs::create_dir_all(&directory).expect("input directory");
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let audio = directory.join("audio.m4a");
        fs::copy(
            root.join("tests/fixtures/audio/aac_single_track.m4a"),
            &audio,
        )
        .expect("copy audio fixture");
        let text = directory.join("transcript.txt");
        fs::write(&text, "A short imported transcript.").expect("text input");
        let ics = directory.join("calendar.ics");
        fs::write(&ics, "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nDTSTART:20260311T120000Z\r\nCREATED:20260311T120000Z\r\nATTENDEE;CN=Taylor:mailto:taylor@example.com\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nDTSTART:20260312T120000Z\r\nCREATED:20260312T120000Z\r\nATTENDEE;CN=Taylor:mailto:taylor@example.com\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").expect("ICS input");
        let vault = directory.join("vault");
        fs::create_dir(&vault).expect("vault directory");
        fs::create_dir(vault.join(".obsidian")).expect("vault marker");
        fs::write(vault.join("2026-03-11.md"), "# Daily\n[[Topic]]\n").expect("daily note");
        fs::write(vault.join("Topic.md"), "# Topic\n").expect("topic note");
        fs::write(vault.join("Other.md"), "# Other\n").expect("other note");
        let pdf = directory.join("document.pdf");
        fs::copy(root.join("core/fixtures/pdf_corpus/text.pdf"), &pdf).expect("copy PDF fixture");
        let image = directory.join("image.png");
        image::RgbaImage::new(1, 1)
            .save(&image)
            .expect("image input");
        // Images and PDFs are claimed by their content now; no importer claims this.
        fs::write(directory.join("unclassified.bin"), b"not an export")
            .expect("unclassified input");
        let archive = directory.join("archive.zip");
        write_zip(
            &archive,
            &[(
                "archive/chronicle/20260311/120000_60/value",
                b"archive import",
            )],
        );
        let claude = directory.join("claude.zip");
        write_zip(&claude, &[("conversations.json", br#"[{"created_at":"2026-03-11T12:00:00","chat_messages":[{"sender":"human","text":"Hello","created_at":"2026-03-11T12:00:00"},{"sender":"assistant","text":"Hi","created_at":"2026-03-11T12:01:00"}]}]"#)]);
        let chatgpt = directory.join("chatgpt.zip");
        write_zip(&chatgpt, &[("conversations.json", br#"[{"mapping":{"root":{"message":{"author":{"role":"user"},"content":{"parts":["Hello"]},"create_time":1773230400.0},"parent":null}},"current_node":"root"}]"#)]);
        let gemini = directory.join("gemini.zip");
        write_zip(&gemini, &[("Takeout/My Activity/Gemini Apps/MyActivity.json", br#"[{"time":"2026-03-11T12:00:00Z","subtitles":[{"value":"prompt"}],"products":["Gemini"],"header":"Gemini"}]"#)]);
        let apple_export = directory.join("apple_health.zip");
        fs::copy(
            root.join("tests/fixtures/importers/health/apple_health_synthetic.zip"),
            &apple_export,
        )
        .expect("copy Apple export");
        let oura = directory.join("daily_sleep.json");
        fs::copy(
            root.join("core/fixtures/body-source/inputs/oura/daily_sleep.json"),
            &oura,
        )
        .expect("copy Oura input");
        Self {
            audio,
            text,
            ics,
            vault,
            pdf,
            image,
            archive,
            claude,
            chatgpt,
            gemini,
            apple_export,
            oura,
        }
    }

    fn path(&self, input: Input) -> &Path {
        match input {
            Input::Audio => &self.audio,
            Input::Text => &self.text,
            Input::Ics => &self.ics,
            Input::Vault => &self.vault,
            Input::Pdf => &self.pdf,
            Input::Image => &self.image,
            Input::Archive => &self.archive,
            Input::Claude => &self.claude,
            Input::Chatgpt => &self.chatgpt,
            Input::Gemini => &self.gemini,
            Input::AppleExport => &self.apple_export,
            Input::Oura => &self.oura,
        }
    }
}

impl Invocation {
    fn args(self, inputs: &Inputs) -> Vec<String> {
        match self {
            Self::GenericAudio => vec![
                path(inputs.path(Input::Audio)),
                "20260311_120000".to_owned(),
            ],
            Self::GenericAudioDryRun => vec![
                "--dry-run".to_owned(),
                path(inputs.path(Input::Audio)),
                "20260311_120000".to_owned(),
            ],
            Self::GenericText => vec![path(inputs.path(Input::Text)), "20260311_120000".to_owned()],
            Self::GenericAutoTimestamp => vec![path(inputs.path(Input::Text))],
            Self::UnclassifiedMedia => vec![
                "--timestamp".to_owned(),
                "20260311_120000".to_owned(),
                path(&inputs.path(Input::Image).with_file_name("unclassified.bin")),
            ],
            Self::Structured { source, input } => {
                let mut args = vec![
                    "--source".to_owned(),
                    source.to_owned(),
                    "--timestamp".to_owned(),
                    "20260311_120000".to_owned(),
                    path(inputs.path(input)),
                ];
                if matches!(source, "ics" | "claude" | "chatgpt" | "gemini") {
                    args.push("--dry-run".to_owned());
                }
                if source == "apple_health" {
                    args.extend(["--dry-run".to_owned(), "--json".to_owned()]);
                }
                args
            }
            Self::ListImporters => vec!["--list-importers".to_owned()],
            Self::ListImportersJson => vec!["--list-importers".to_owned(), "--json".to_owned()],
            Self::Backends => vec!["--backends".to_owned()],
            Self::RetiredObsidianSync => vec![
                "--sync".to_owned(),
                "obsidian".to_owned(),
                "--path".to_owned(),
                path(inputs.path(Input::Vault)),
            ],
            Self::RetiredObsidianSource => vec![
                "--source".to_owned(),
                "obsidian".to_owned(),
                path(inputs.path(Input::Vault)),
            ],
            Self::UnrecognisedNotesFolder => vec![
                "--timestamp".to_owned(),
                "20260311_120000".to_owned(),
                path(inputs.path(Input::Vault)),
            ],
            Self::SyncPlaudSave => {
                vec!["--sync".to_owned(), "plaud".to_owned(), "--save".to_owned()]
            }
            Self::ConnectUnknown => vec!["--connect".to_owned(), "unknown".to_owned()],
        }
    }
}

fn write_zip(path: &Path, members: &[(&str, &[u8])]) {
    let file = File::create(path).expect("create zip");
    let mut writer = zip::ZipWriter::new(file);
    for (name, bytes) in members {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .expect("zip member");
        writer.write_all(bytes).expect("zip content");
    }
    writer.finish().expect("finish zip");
}

fn path(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn run(args: &[&str], journal: &TempDir) -> Output {
    run_in_column(
        SupervisorColumn::GatePassed,
        &args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(),
        journal,
    )
}

#[derive(Clone, Copy)]
enum SupervisorColumn {
    GatePassed,
    SolstoneDown,
    SpawnedUnavailable,
}

impl SupervisorColumn {
    fn fixture_name(self) -> &'static str {
        match self {
            Self::GatePassed => "gate_passed",
            Self::SolstoneDown => "solstone_down",
            Self::SpawnedUnavailable => "supervisor_spawned",
        }
    }

    fn configure(self, command: &mut Command) {
        match self {
            Self::GatePassed => {
                command
                    .env("SOL_SKIP_SUPERVISOR_CHECK", "1")
                    .env_remove("SOL_SUPERVISOR_SPAWNED");
            }
            Self::SolstoneDown => {
                command
                    .env_remove("SOL_SKIP_SUPERVISOR_CHECK")
                    .env_remove("SOL_SUPERVISOR_SPAWNED");
            }
            Self::SpawnedUnavailable => {
                command
                    .env_remove("SOL_SKIP_SUPERVISOR_CHECK")
                    .env("SOL_SUPERVISOR_SPAWNED", "1");
            }
        }
    }
}

fn run_in_column(column: SupervisorColumn, args: &[String], journal: &TempDir) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_solstone-core"));
    command
        .arg("importer")
        .args(args)
        .env("SOLSTONE_JOURNAL", journal.path())
        .env("SOLSTONE_CORE_PDF_LIBRARY", pdfium_library())
        .env_remove("PLAUD_ACCESS_TOKEN");
    column.configure(&mut command);
    command.output().expect("run importer")
}

fn pdfium_library() -> PathBuf {
    let (target, filename) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => ("linux-x86_64", "libpdfium.so"),
        ("linux", "aarch64") => ("linux-aarch64", "libpdfium.so"),
        ("macos", "aarch64") => ("macos-arm64", "libpdfium.dylib"),
        (os, arch) => panic!("unsupported PDFium test host: {os}/{arch}"),
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join("target/pdfium-runtime-link")
        .join(target)
        .join(filename);
    assert!(
        path.is_file(),
        "PDFium runtime is not staged; run make check-rust-pdf-stage"
    );
    let worker = PathBuf::from(env!("CARGO_BIN_EXE_solstone-core"))
        .parent()
        .expect("core binary parent")
        .join("solstone-core-pdf");
    assert!(
        worker.is_file(),
        "PDF worker is not built; run cargo build --manifest-path core/Cargo.toml -p solstone-core-pdf --locked"
    );
    path
}

fn run_case(
    case: &ModeCase,
    journal: &TempDir,
    inputs: &Inputs,
) -> Vec<(&'static Expected, Output)> {
    case.invocations
        .iter()
        .map(|(invocation, expected)| {
            let isolated_journal = invocation
                .writes_journal_state()
                .then(|| TempDir::new().expect("pristine journal"));
            let target_journal = isolated_journal.as_ref().unwrap_or(journal);
            let _processing = matches!(invocation, Invocation::GenericAudio)
                .then(|| AudioProcessingCompleter::start(target_journal.path()));
            (
                expected,
                run_in_column(
                    SupervisorColumn::GatePassed,
                    &invocation.args(inputs),
                    target_journal,
                ),
            )
        })
        .collect()
}

#[test]
fn every_mode_has_its_promised_observable_and_reaches_dispatch() {
    let journal = TempDir::new().expect("journal");
    let inputs = Inputs::create(&journal);
    let mut top_level_failures = Vec::new();
    for case in MODE_CASES {
        for (expected, output) in run_case(case, &journal, &inputs) {
            assert_eq!(output.status.code(), Some(expected.exit), "{}", case.name);
            let payload = match expected.stream {
                Stream::Stdout => String::from_utf8_lossy(&output.stdout),
                Stream::Stderr => String::from_utf8_lossy(&output.stderr),
            };
            assert!(
                payload.contains(expected.identifies),
                "{}: {payload}",
                case.name
            );
            let quiet = match expected.stream {
                Stream::Stdout => &output.stderr,
                Stream::Stderr => &output.stdout,
            };
            assert!(quiet.is_empty(), "{} wrote to both streams", case.name);
            if output.status.code() == Some(64)
                || String::from_utf8_lossy(&output.stderr).contains(TOP_LEVEL_USAGE)
            {
                top_level_failures.push(format!(
                    "=== {} ===\nexit={:?}\nstdout:\n{}stderr:\n{}",
                    case.name,
                    output.status.code(),
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr),
                ));
            }
        }
    }
    assert!(
        top_level_failures.is_empty(),
        "{}",
        top_level_failures.join("\n")
    );
}

#[test]
fn journal_archive_remerge_reports_already_present() {
    let journal = TempDir::new().expect("journal");
    let inputs = Inputs::create(&journal);
    let args = Invocation::Structured {
        source: "journal_archive",
        input: Input::Archive,
    }
    .args(&inputs);

    let first = run_in_column(SupervisorColumn::GatePassed, &args, &journal);
    assert_eq!(first.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&first.stdout).contains("segments_copied=1"));
    assert!(first.stderr.is_empty());

    let second = run_in_column(SupervisorColumn::GatePassed, &args, &journal);
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(
        second.stdout,
        b"journal_archive import did not merge anything: archive content is already present\n"
    );
    assert!(second.stderr.is_empty());
}

#[test]
fn journal_archive_import_queues_a_scan_without_a_supervisor() {
    let journal = TempDir::new().expect("journal");
    let inputs = Inputs::create(&journal);
    let args = Invocation::Structured {
        source: "journal_archive",
        input: Input::Archive,
    }
    .args(&inputs);
    let output = Command::new(env!("CARGO_BIN_EXE_solstone-core"))
        .arg("importer")
        .args(&args)
        .env("SOLSTONE_JOURNAL", journal.path())
        .env("SOL_SKIP_SUPERVISOR_CHECK", "1")
        .env_remove("SOL_SUPERVISOR_SPAWNED")
        .output()
        .expect("run journal_archive importer");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let work = solstone_core_indexer_store::todo::inspect(journal.path()).expect("work list");
    assert_eq!(work.pending, 1);
    assert_eq!(work.keys, ["@scan-full"]);
    assert!(!journal.path().join("indexer/journal.sqlite").exists());
}

#[test]
fn document_import_writes_the_transcript_and_keeps_no_original_by_default() {
    let journal = TempDir::new().expect("journal");
    let inputs = Inputs::create(&journal);
    let output = run_in_column(
        SupervisorColumn::GatePassed,
        &Invocation::Structured {
            source: "document",
            input: Input::Pdf,
        }
        .args(&inputs),
        &journal,
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let chronicle = journal.path().join("chronicle");
    let transcript = find_named_file(&chronicle, "document_transcript.md")
        .expect("installed document transcript");
    let segment = transcript.parent().expect("transcript segment");
    assert_eq!(
        segment.parent().and_then(Path::file_name),
        Some("import.document".as_ref())
    );
    assert!(transcript.starts_with(&chronicle));
    assert!(
        find_named_file(&chronicle, "original.pdf").is_none(),
        "a new import keeps what was read from it, not the original"
    );
}

/// Each saving source's own export shape, carrying a word no other input uses.
fn saving_source_input(source: &str, directory: &Path) -> PathBuf {
    match source {
        "chatgpt" => {
            let path = directory.join("chatgpt.zip");
            write_zip(&path, &[("conversations.json", br#"[{"title":"Harbour","mapping":{"root":{"message":{"author":{"role":"user"},"content":{"parts":["where is the lighthouse"]},"create_time":1773230400.0},"parent":null}},"current_node":"root"}]"#)]);
            path
        }
        "claude" => {
            let path = directory.join("claude.zip");
            write_zip(&path, &[("conversations.json", br#"[{"name":"Harbour","created_at":"2026-03-11T12:00:00Z","chat_messages":[{"sender":"human","text":"where is the lighthouse","created_at":"2026-03-11T12:00:00Z"}]}]"#)]);
            path
        }
        "gemini" => {
            let path = directory.join("gemini.zip");
            write_zip(&path, &[("Takeout/My Activity/Gemini Apps/MyActivity.json", br#"[{"time":"2026-03-11T12:00:00Z","subtitles":[{"value":"where is the lighthouse"}],"header":"Gemini"}]"#)]);
            path
        }
        "ics" => {
            let path = directory.join("calendar.ics");
            fs::write(&path, "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:Harbour walk\r\nDESCRIPTION:meet at the lighthouse\r\nDTSTART:20260315T100000Z\r\nCREATED:20260311T120000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").expect("calendar input");
            path
        }
        other => panic!("no saving input for {other}"),
    }
}

#[test]
fn text_sources_save_content_the_journal_can_find() {
    for source in ["chatgpt", "claude", "gemini", "ics"] {
        let journal = TempDir::new().expect("journal");
        let input = saving_source_input(source, journal.path());
        // No --source: an export is recognised by its content.
        let output = run(&["--timestamp", "20260311_120000", &path(&input)], &journal);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{source}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains(&format!("{source} import complete")),
            "{source}"
        );

        // A calendar event is found on the day it was stored and again on
        // the day it happens; every other source saves one passage.
        let finds = if source == "ics" { 2 } else { 1 };
        assert_eq!(
            search_streams(&journal, "lighthouse"),
            vec![format!("import.{source}"); finds],
            "{source}"
        );
    }
}

/// Import one Daylio entry through the program.
fn import_daylio(journal: &TempDir, stamp: &str, day: &str, time: &str, words: &str) {
    let input = journal.path().join(format!("{stamp}.csv"));
    let header = "full_date,date,weekday,time,mood,activities,note_title,note";
    let row = format!("2026-04-{day},April {day},Tuesday,{time},good,work,Title,{words}");
    fs::write(&input, format!("{header}\n{row}\n")).expect("export");
    let output = run(
        &["--source", "daylio", "--timestamp", stamp, &path(&input)],
        journal,
    );
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{error}");
}

/// Run the hourly trash timer through the program, and say how it exited.
fn trash_timer(journal: &TempDir) -> (Option<i32>, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_solstone-core"));
    command
        .args(["maintenance", "run", "trash:erase"])
        .env("SOLSTONE_JOURNAL", journal.path());
    SupervisorColumn::GatePassed.configure(&mut command);
    let output = command.output().expect("run the trash timer");
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    (output.status.code(), error)
}

/// What an entry's file can hold that can't be read as an entry: no JSON, and
/// its place without its words.
const DAMAGED_ENTRIES: [&str; 2] = [
    "{",
    r#"{"day":"20260407","segment":"091500_300","import_id":"20260407_110000"}"#,
];

#[test]
fn a_daylio_recovery_that_stopped_is_finished_by_the_trash_timer() {
    let journal = TempDir::new().expect("journal");
    let root = journal.path();
    import_daylio(&journal, "20260407_100000", "07", "09:15", "First");
    let note = find_named_file(&root.join("chronicle"), "note_transcript.md").expect("note");
    let written = fs::read(&note).expect("note");

    let imports = solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    );
    let entries = root.join("config/daylio-imports/entries");
    for damage in DAMAGED_ENTRIES.map(Some).into_iter().chain([None]) {
        let item = imports
            .trash(root, "20260407_100000", Action::ImportDelete, Surface::Cli)
            .expect("delete");
        assert!(!note.exists());
        // Nothing in this process can write Daylio's notes, so its recovery stops part way.
        solstone_core_trash::attach(root, &[&imports], &item.id, Action::Recover, Surface::Cli)
            .expect_err("a recovery that stops");
        let state = || {
            solstone_core_trash::item(root, &item.id)
                .expect("trash")
                .map(|item| item.state)
        };
        assert_eq!(state(), Some(solstone_core_trash::State::Attaching));

        // A folder that isn't there isn't one with no entries, however often it's tried.
        let away = root.join("entries-away");
        fs::rename(&entries, &away).expect("entries");
        for _ in 0..2 {
            let (exit, error) = trash_timer(&journal);
            assert_eq!(exit, Some(1), "{error}");
            assert_eq!(state(), Some(solstone_core_trash::State::Attaching));
            assert_eq!(fs::read(&note).expect("note"), written);
        }
        fs::rename(&away, &entries).expect("entries");

        // An entry that can't be read doesn't hold it, and the note keeps its words.
        let damaged = entries.join("damaged.json");
        if let Some(damage) = damage {
            fs::write(&damaged, damage).expect("damaged entry");
        }
        let (exit, error) = trash_timer(&journal);
        assert_eq!(exit, Some(0), "{damage:?}: {error}");
        assert_eq!(state(), None);
        assert_eq!(fs::read(&note).expect("note"), written, "{damage:?}");
        if damage.is_some() {
            fs::remove_file(&damaged).expect("damaged entry");
        }
    }
    import_daylio(&journal, "20260408_100000", "08", "09:15", "Next");
}

#[test]
fn a_daylio_delete_that_stopped_keeps_the_words_of_an_entry_it_cannot_read() {
    let journal = TempDir::new().expect("journal");
    let root = journal.path();
    // Two imports with an entry each in the same five minutes, so in one note.
    import_daylio(&journal, "20260407_100000", "07", "09:15", "First");
    import_daylio(&journal, "20260407_110000", "07", "09:18", "Second");
    let note = find_named_file(&root.join("chronicle"), "note_transcript.md").expect("note");
    let words = || {
        let note = fs::read_to_string(&note).expect("note");
        ["First", "Second"].map(|words| note.contains(words))
    };
    assert_eq!(words(), [true, true]);

    // Nothing in this process can write Daylio's notes, so its delete stops part way.
    solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(root, "20260407_100000", Action::ImportDelete, Surface::Cli)
    .expect_err("a delete that stops");
    let moving = || solstone_core_trash::moving(root).expect("trash").len();
    assert_eq!((moving(), words()), (1, [true, true]));

    let entries = root.join("config/daylio-imports/entries");
    let second = fs::read_dir(&entries)
        .expect("entries")
        .map(|entry| entry.expect("entry").path())
        .find(|path| fs::read_to_string(path).is_ok_and(|entry| entry.contains("Second")))
        .expect("the second import's entry");
    let whole = fs::read(&second).expect("entry");
    for damage in DAMAGED_ENTRIES {
        fs::write(&second, damage).expect("damaged entry");
        let (exit, error) = trash_timer(&journal);
        assert_eq!(exit, Some(1), "{damage}: {error}");
        assert_eq!((moving(), words()), (1, [true, true]), "{damage}");
    }
    fs::write(&second, whole).expect("entry");

    // Nor is a folder that isn't there one with no entries.
    let away = root.join("entries-away");
    fs::rename(&entries, &away).expect("entries");
    let (exit, error) = trash_timer(&journal);
    assert_eq!(exit, Some(1), "{error}");
    assert_eq!((moving(), words()), (1, [true, true]));
    fs::rename(&away, &entries).expect("entries");

    let (exit, error) = trash_timer(&journal);
    assert_eq!(exit, Some(0), "{error}");
    assert_eq!((moving(), words()), (0, [false, true]));
}

fn search_streams(journal: &TempDir, query: &str) -> Vec<String> {
    solstone_core_indexer_store::todo::drain_now(journal.path()).expect("drain saved publications");
    let search = Command::new(env!("CARGO_BIN_EXE_solstone-core"))
        .args(["indexer", "search", query, "--json", "--journal"])
        .arg(journal.path())
        .output()
        .expect("run search");
    assert_eq!(search.status.code(), Some(0), "search {query}");
    let found: Value = serde_json::from_slice(&search.stdout).expect("search JSON");
    found["results"]
        .as_array()
        .expect("search results")
        .iter()
        .map(|result| {
            result["metadata"]["stream"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

fn find_named_file(root: &Path, name: &str) -> Option<PathBuf> {
    let Ok(entries) = fs::read_dir(root) else {
        return None;
    };
    entries.filter_map(Result::ok).find_map(|entry| {
        let path = entry.path();
        if path.file_name().is_some_and(|file_name| file_name == name) {
            Some(path)
        } else if path.is_dir() {
            find_named_file(&path, name)
        } else {
            None
        }
    })
}

struct AudioProcessingCompleter {
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}

impl AudioProcessingCompleter {
    fn start(journal: &Path) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let chronicle = journal.join("chronicle");
        let worker = thread::spawn(move || {
            while !worker_stop.load(Ordering::Acquire) {
                // The import can move the segment between finding the file and
                // reading it; the next pass finds it where it went.
                if let Some(audio) = find_named_file(&chronicle, "imported_audio.m4a")
                    && let Ok(metadata) = fs::metadata(&audio)
                {
                    let input_size = metadata.len();
                    if let Err(error) = fs::write(
                        audio.with_extension("jsonl"),
                        format!(
                            "{{\"_solstone_processing\":{{\"schema\":\"solstone.processing.v1\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":{input_size}}}}}\n"
                        ),
                    ) {
                        assert_eq!(
                            error.kind(),
                            std::io::ErrorKind::NotFound,
                            "write completed processing record: {error}"
                        );
                    }
                }
                thread::sleep(Duration::from_millis(10));
            }
        });
        Self {
            stop,
            worker: Some(worker),
        }
    }
}

impl Drop for AudioProcessingCompleter {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.worker
            .take()
            .expect("processing completer worker")
            .join()
            .expect("processing completer worker panicked");
    }
}

#[test]
fn list_importers_json_uses_the_grammar_fixture_as_its_oracle() {
    let journal = TempDir::new().expect("journal");
    let output = run(&["--list-importers", "--json"], &journal);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let actual: Value = serde_json::from_slice(&output.stdout).expect("importer JSON");
    let grammar: Value = serde_json::from_str(GRAMMAR).expect("grammar fixture");
    assert_eq!(actual, grammar["importers"]);
}

#[test]
fn list_and_backend_human_forms_match_the_usable_oracle_cases() {
    let journal = TempDir::new().expect("journal");
    let oracle: Value = serde_json::from_str(ORACLE).expect("help oracle");
    for (args, case) in [
        (&["--list-importers"][..], "gate_passed/list_importers"),
        (&["--backends"][..], "gate_passed/backends"),
    ] {
        let output = run(args, &journal);
        assert_eq!(output.status.code(), Some(0), "{case}");
        assert!(output.stderr.is_empty(), "{case}");
        assert_eq!(
            String::from_utf8(output.stdout).expect("stdout"),
            oracle["cases"][case]["stdout"]
                .as_str()
                .expect("oracle stdout"),
            "{case}"
        );
    }
}

#[test]
#[ignore = "help_long and help_short await a corrected help-oracle capture"]
fn help_fidelity_is_fixture_exact_when_the_capture_is_corrected() {
    let oracle: Value = serde_json::from_str(ORACLE).expect("help oracle");
    for column in [SupervisorColumn::GatePassed, SupervisorColumn::SolstoneDown] {
        for case in ["help_long", "help_short"] {
            let fixture_case = format!("{}/{case}", column.fixture_name());
            let expected = &oracle["cases"][&fixture_case];
            let args = expected["argv"]
                .as_array()
                .expect("fixture argv")
                .iter()
                .map(|value| value.as_str().expect("fixture argv string").to_owned())
                .collect::<Vec<_>>();
            let journal = TempDir::new().expect("journal");
            let output = run_in_column(column, &args, &journal);
            assert_eq!(
                output.status.code(),
                expected["exit"].as_i64().map(|code| code as i32),
                "{fixture_case}"
            );
            assert_eq!(
                output.stdout,
                expected["stdout"]
                    .as_str()
                    .expect("fixture stdout")
                    .as_bytes(),
                "{fixture_case}"
            );
            assert_eq!(
                output.stderr,
                expected["stderr"]
                    .as_str()
                    .expect("fixture stderr")
                    .as_bytes(),
                "{fixture_case}"
            );
        }
    }
}

#[test]
fn down_supervisor_reaches_the_shared_unavailable_refusal() {
    let journal = TempDir::new().expect("journal");
    let output = run_in_column(
        SupervisorColumn::SolstoneDown,
        &["--list-importers".to_owned()],
        &journal,
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, format!("{SUPERVISOR_MESSAGE}\n").as_bytes());
}

#[test]
fn down_supervisor_unknown_option_is_a_parse_error() {
    let journal = TempDir::new().expect("journal");
    let output = run_in_column(
        SupervisorColumn::SolstoneDown,
        &["--nonsense".to_owned()],
        &journal,
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unrecognized arguments: --nonsense"));
}

#[test]
fn gate_passed_unknown_option_is_a_parse_error() {
    let journal = TempDir::new().expect("journal");
    let output = run(&["--nonsense"], &journal);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unrecognized arguments: --nonsense"));
}

#[test]
fn surplus_positionals_are_rejected_loudly() {
    let journal = TempDir::new().expect("journal");
    let output = run(&["a.m4a", "20260311_120000", "b.m4a"], &journal);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unrecognized arguments: b.m4a"));
}

#[test]
fn generic_force_bypasses_the_wired_manifest_deduplication() {
    let journal = TempDir::new().expect("journal");
    let inputs = Inputs::create(&journal);
    let source_hash = solstone_core_import::hash_source(inputs.path(Input::Audio))
        .expect("hash audio")
        .into_inner();
    let import = journal.path().join("imports/existing");
    fs::create_dir_all(&import).expect("import directory");
    fs::write(
        import.join("manifest.json"),
        format!(r#"{{"source_hash":"{source_hash}","entry_count":1}}"#),
    )
    .expect("manifest");

    let args = Invocation::GenericAudio.args(&inputs);
    let skipped = run_in_column(SupervisorColumn::GatePassed, &args, &journal);
    assert_eq!(skipped.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&skipped.stdout)
            .starts_with("Import skipped: this file was already imported")
    );
    assert!(skipped.stderr.is_empty());

    let mut forced = vec!["--force".to_owned()];
    forced.extend(args.clone());
    let _processing = AudioProcessingCompleter::start(journal.path());
    let imported = run_in_column(SupervisorColumn::GatePassed, &forced, &journal);
    assert_eq!(imported.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&imported.stdout).contains("Generic audio import complete:"));
    assert!(imported.stderr.is_empty());

    // The import records itself: with the seeded record gone, the same file still skips.
    fs::remove_dir_all(&import).expect("remove seeded import");
    let again = run_in_column(SupervisorColumn::GatePassed, &args, &journal);
    assert_eq!(again.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&again.stdout)
            .starts_with("Import skipped: this file was already imported"),
        "{}",
        String::from_utf8_lossy(&again.stdout)
    );
}

#[test]
fn spawned_unavailable_importer_is_silent() {
    let journal = TempDir::new().expect("journal");
    let output = run_in_column(
        SupervisorColumn::SpawnedUnavailable,
        &["file".to_owned()],
        &journal,
    );
    assert_eq!(output.status.code(), Some(75));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

fn run_importer_locale(args: &[&str], journal: &TempDir, locale: &str) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_solstone-core"));
    command
        .arg("importer")
        .args(args)
        .env("SOLSTONE_JOURNAL", journal.path())
        .env("SOL_SKIP_SUPERVISOR_CHECK", "1")
        .env("SOLSTONE_LOCALE", locale)
        .env_remove("SOL_SUPERVISOR_SPAWNED")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANG")
        .env_remove("PLAUD_ACCESS_TOKEN");
    command.output().expect("run importer")
}

#[test]
fn json_mode_keeps_stdout_single_value_and_isolates_desktop_notices_and_locale() {
    let journal = TempDir::new().expect("journal");
    let pears = journal.path().join("pears.txt");
    fs::write(&pears, "Synthetic pears in the garden.\n").expect("write pears");
    let pears_arg = path(&pears);

    // 1. --backends --json emits one compact JSON array with empty stderr.
    let backends_en = run_importer_locale(&["--backends", "--json"], &journal, "en-US");
    assert_eq!(backends_en.status.code(), Some(0));
    assert!(
        backends_en.stderr.is_empty(),
        "stderr={}",
        String::from_utf8_lossy(&backends_en.stderr)
    );
    let backends_json: Value = serde_json::from_slice(&backends_en.stdout).expect("backends JSON");
    let expected_backends: Vec<&str> = solstone_core_import::cli_render::sync_backends().collect();
    assert_eq!(backends_json, serde_json::json!(expected_backends));

    // 2. Fresh deterministic-only skip emits single JSON on stdout and empty stderr
    //    (non-announcing skip preview writes nothing to stderr).
    let skip_en = run_importer_locale(
        &[&pears_arg, "--deterministic-only", "--json"],
        &journal,
        "en-US",
    );
    assert_eq!(skip_en.status.code(), Some(0));
    assert!(
        skip_en.stderr.is_empty(),
        "stderr={}",
        String::from_utf8_lossy(&skip_en.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&skip_en.stdout).expect("skip JSON"),
        serde_json::json!({
            "status": "skipped",
            "reason": "no_deterministic_match"
        })
    );

    // 3. Seeded already-imported audio skips via the shared path with JSON stdout and empty stderr.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let audio = journal.path().join("clip.m4a");
    fs::copy(
        root.join("tests/fixtures/audio/aac_single_track.m4a"),
        &audio,
    )
    .expect("copy audio");
    let audio_hash = solstone_core_import::hash_source(&audio)
        .expect("hash audio")
        .into_inner();
    let import_dir = journal.path().join("imports/seeded-audio");
    fs::create_dir_all(&import_dir).expect("create seeded import dir");
    fs::write(
        import_dir.join("manifest.json"),
        format!(r#"{{"source_hash":"{audio_hash}","entry_count":1}}"#),
    )
    .expect("write manifest");
    let audio_skip = run_importer_locale(
        &[&path(&audio), "--timestamp", "20261211_131314", "--json"],
        &journal,
        "en-US",
    );
    assert_eq!(audio_skip.status.code(), Some(0));
    assert!(
        audio_skip.stderr.is_empty(),
        "stderr={}",
        String::from_utf8_lossy(&audio_skip.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&audio_skip.stdout).expect("audio skip JSON"),
        serde_json::json!({
            "status": "skipped",
            "reason": "already_imported"
        })
    );

    // 4. Generic text completion routes announcing preview JSON to stderr and keeps
    //    stdout as a single parseable completion JSON object.
    let text_en = run_importer_locale(
        &[&pears_arg, "--timestamp", "20261211_131314", "--json"],
        &journal,
        "en-US",
    );
    assert_eq!(
        text_en.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&text_en.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&text_en.stdout).expect("text completion JSON"),
        serde_json::json!({
            "status": "completed",
            "source": "text",
            "segments": 1,
            "untimed": false,
            "warnings": []
        })
    );
    let preview_stderr: Value =
        serde_json::from_slice(&text_en.stderr).expect("announcing preview JSON on stderr");
    assert_eq!(preview_stderr["schema"], "solstone.import.size.v1");
    assert_eq!(preview_stderr["recordings"], 1);

    // 5. --force day-change notice routes to stderr without corrupting stdout JSON.
    let force_journal = TempDir::new().expect("force journal");
    let note = force_journal.path().join("same.txt");
    fs::write(&note, "Same synthetic note.\n").expect("write note");
    let old = solstone_core_import::validate_timestamp("20260101_120000").expect("old stamp");
    solstone_core_import::bind_import_record(force_journal.path(), &old, Some(&note))
        .expect("bind prior import");
    let forced = run_importer_locale(
        &[
            &path(&note),
            "--timestamp",
            "20260201_120000",
            "--force",
            "--json",
        ],
        &force_journal,
        "en-US",
    );
    assert_eq!(
        forced.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&forced.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&forced.stdout).expect("forced text JSON"),
        serde_json::json!({
            "status": "completed",
            "source": "text",
            "segments": 1,
            "untimed": false,
            "warnings": []
        })
    );
    let forced_stderr = String::from_utf8_lossy(&forced.stderr);
    assert!(
        forced_stderr.contains("previous import used 20260101")
            && forced_stderr.contains("will use 20260201"),
        "expected force day notice on stderr: {forced_stderr}"
    );

    // 6. Locale negative twin (human mode localizes in fr) + JSON byte-identity in fr.
    let fr_journal = TempDir::new().expect("fr journal");
    let fr_pears = fr_journal.path().join("pears.txt");
    fs::write(&fr_pears, "Synthetic pears in the garden.\n").expect("write fr pears");
    let fr_pears_arg = path(&fr_pears);

    let backends_en_human = run_importer_locale(&["--backends"], &fr_journal, "en-US");
    assert_eq!(backends_en_human.status.code(), Some(0));
    let backends_fr_human = run_importer_locale(&["--backends"], &fr_journal, "fr");
    assert_eq!(backends_fr_human.status.code(), Some(0));
    assert_ne!(backends_fr_human.stdout, backends_en_human.stdout);
    let backends_fr_json = run_importer_locale(&["--backends", "--json"], &fr_journal, "fr");
    assert_eq!(backends_fr_json.status.code(), Some(0));
    assert!(backends_fr_json.stderr.is_empty());
    assert_eq!(backends_fr_json.stdout, backends_en.stdout);

    let skip_en_human = run_importer_locale(
        &[&fr_pears_arg, "--deterministic-only"],
        &fr_journal,
        "en-US",
    );
    assert_eq!(skip_en_human.status.code(), Some(0));
    let skip_fr_human =
        run_importer_locale(&[&fr_pears_arg, "--deterministic-only"], &fr_journal, "fr");
    assert_eq!(skip_fr_human.status.code(), Some(0));
    assert_ne!(skip_fr_human.stdout, skip_en_human.stdout);
    let skip_fr_json = run_importer_locale(
        &[&fr_pears_arg, "--deterministic-only", "--json"],
        &fr_journal,
        "fr",
    );
    assert_eq!(skip_fr_json.status.code(), Some(0));
    assert!(skip_fr_json.stderr.is_empty());
    assert_eq!(skip_fr_json.stdout, skip_en.stdout);

    let text_en_human = run_importer_locale(
        &[&fr_pears_arg, "--timestamp", "20261211_131314"],
        &fr_journal,
        "en-US",
    );
    assert_eq!(text_en_human.status.code(), Some(0));
    let text_fr_human = run_importer_locale(
        &[&fr_pears_arg, "--timestamp", "20261211_131314"],
        &fr_journal,
        "fr",
    );
    assert_eq!(text_fr_human.status.code(), Some(0));
    assert_ne!(text_fr_human.stdout, text_en_human.stdout);
    let text_fr_json = run_importer_locale(
        &[&fr_pears_arg, "--timestamp", "20261211_131314", "--json"],
        &fr_journal,
        "fr",
    );
    assert_eq!(text_fr_json.status.code(), Some(0));
    assert_eq!(text_fr_json.stdout, text_en.stdout);
}
