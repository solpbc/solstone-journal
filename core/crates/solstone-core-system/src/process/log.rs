// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{self, Write};
#[cfg(any(unix, windows))]
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
#[cfg(any(unix, windows))]
use std::sync::{Arc, Mutex};

use jiff::ZonedDateTime;
use solstone_core_journal_io::{
    JournalRoot,
    operational_log::{OplogFormat, OplogWriter, create_oplog_at},
};

#[cfg(any(unix, windows))]
use super::events::{OutputStream, ProcessEvent, ProcessEventSink};

const CHRONICLE_DIR: &str = "chronicle";

/// Per-day operational-log writer bound to one canonical `oplog--` leaf.
pub struct DailyLogWriter {
    journal_root: PathBuf,
    reference: String,
    name: String,
    pinned: bool,
    current_day: String,
    writer: OplogWriter,
}

impl DailyLogWriter {
    /// Open an operational writer rooted under `chronicle/<day>/health/`.
    ///
    /// A supplied day pins historical/batch work to that day and disables
    /// midnight rollover; `None` follows the local day and rolls at midnight.
    pub fn new(
        journal_root: impl Into<PathBuf>,
        reference: impl Into<String>,
        name: impl Into<String>,
        day: Option<String>,
    ) -> io::Result<Self> {
        let journal_root = journal_root.into();
        let reference = reference.into();
        let name = name.into();
        validate_component("reference", &reference)?;
        validate_component("name", &name)?;

        let (pinned, current_day, instant) = match day {
            Some(day) => {
                validate_day(&day)?;
                let instant = noon_in_local_fixed_offset(&day)?;
                (true, day, instant)
            }
            None => {
                let instant = ZonedDateTime::now();
                (false, solstone_core_time::day_key(instant.date()), instant)
            }
        };
        let writer = open_writer(&journal_root, &name, &reference, &instant)?;
        Ok(Self {
            journal_root,
            reference,
            name,
            pinned,
            current_day,
            writer,
        })
    }

    /// The canonical path recorded by this writer's admitted leaf.
    pub fn path(&self) -> PathBuf {
        self.journal_root
            .join(CHRONICLE_DIR)
            .join(&self.current_day)
            .join("health")
            .join(self.writer.leaf_name())
    }

    /// Keep drain threads alive: rollover and write I/O errors are best effort.
    pub fn write(&mut self, message: &str) {
        if !self.pinned {
            let instant = ZonedDateTime::now();
            let day_now = solstone_core_time::day_key(instant.date());
            if day_now != self.current_day {
                // Open before closing: a failure leaves the old lease and writer
                // usable, so the next drain retries the rollover.
                if let Ok(new_writer) =
                    open_writer(&self.journal_root, &self.name, &self.reference, &instant)
                {
                    let old_writer = std::mem::replace(&mut self.writer, new_writer);
                    self.current_day = day_now;
                    drop(old_writer);
                }
            }
        }
        // Output drains intentionally swallow disk-full/write failures.
        let _ = self.writer.write_all(message.as_bytes());
        let _ = self.writer.flush();
    }
}

/// Drain one supervised child output stream line by line into the daily
/// operational log and optional lifecycle event sink until EOF, I/O error, or
/// invalid UTF-8.
#[cfg(any(unix, windows))]
pub(crate) fn drain_output<R>(
    reader: R,
    stream: OutputStream,
    writer: Arc<Mutex<DailyLogWriter>>,
    sink: Option<Arc<dyn ProcessEventSink>>,
    reference: String,
    name: String,
    pid: u32,
) where
    R: Read,
{
    let mut reader = BufReader::new(reader);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let clean = line.trim_end_matches('\n').to_owned();
                let formatted = format_log_line(&name, stream, &clean);
                if let Ok(mut writer) = writer.lock() {
                    writer.write(&formatted);
                }
                if let Some(sink) = sink.as_ref() {
                    sink.emit(ProcessEvent::Line {
                        reference: reference.clone(),
                        name: name.clone(),
                        pid,
                        stream,
                        line: clean,
                    });
                }
            }
        }
    }
}

#[cfg(any(unix, windows))]
pub(crate) fn format_log_line(name: &str, stream: OutputStream, line: &str) -> String {
    let stream = match stream {
        OutputStream::Stdout => "stdout",
        OutputStream::Stderr => "stderr",
    };
    format!(
        "{} [{name}:{stream}] {line}\n",
        // why: milliseconds and the UTC offset let a line be matched against a
        // paired device's own log, which no local second-resolution stamp can.
        ZonedDateTime::now().strftime("%Y-%m-%dT%H:%M:%S%.3f%:z")
    )
}

fn open_writer(
    root: &std::path::Path,
    source: &str,
    run: &str,
    instant: &ZonedDateTime,
) -> io::Result<OplogWriter> {
    let root = JournalRoot::open(root).map_err(oplog_io)?;
    create_oplog_at(root, source, run, OplogFormat::Log, instant).map_err(oplog_io)
}

fn oplog_io(error: impl std::error::Error) -> io::Error {
    io::Error::other(error.to_string())
}

fn noon_in_local_fixed_offset(day: &str) -> io::Result<ZonedDateTime> {
    let day = solstone_core_time::parse_day(day).ok_or_else(invalid_day)?;
    let offset = ZonedDateTime::now().offset();
    offset
        .to_timestamp(day.at(12, 0, 0, 0))
        .map(|noon| solstone_core_time::at_offset(noon, offset))
        .map_err(|_| invalid_day())
}

fn validate_component(kind: &str, value: &str) -> io::Result<()> {
    if value.is_empty() || value.contains('/') || value.contains('\\') || value == ".." {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid operational log {kind}: path separators and '..' are not allowed"),
        ));
    }
    Ok(())
}

fn validate_day(day: &str) -> io::Result<()> {
    validate_component("day", day)?;
    solstone_core_time::parse_day(day)
        .map(|_| ())
        .ok_or_else(invalid_day)
}

fn invalid_day() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "invalid operational log day: expected YYYYMMDD",
    )
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn rejects_path_components_before_opening_operational_logs() {
        for (reference, name, day) in [
            ("../reference", "process", None),
            ("reference", "../process", None),
            ("reference", "process", Some("../day")),
            ("reference", "process", Some("not-a-day")),
        ] {
            let root = tempfile::tempdir().unwrap();
            let error =
                match DailyLogWriter::new(root.path(), reference, name, day.map(str::to_owned)) {
                    Ok(_) => panic!("unsafe component must be rejected"),
                    Err(error) => error,
                };
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert!(!root.path().join(CHRONICLE_DIR).exists());
        }
    }

    #[test]
    fn ac19_rollover_open_failure_retains_old_handle_for_retry() {
        let root = tempfile::tempdir().unwrap();
        let mut writer =
            DailyLogWriter::new(root.path(), "ref", "process", Some("19990101".to_owned()))
                .expect("old-day writer");
        writer.pinned = false;
        let today = solstone_core_time::day_key(ZonedDateTime::now().date());
        fs::write(
            root.path().join(CHRONICLE_DIR).join(&today),
            "not a directory",
        )
        .expect("block new day directory");
        writer.write("old handle remains usable\n");
        assert_eq!(writer.current_day, "19990101");
        assert!(
            fs::read_to_string(writer.path())
                .expect("old log")
                .contains("old handle")
        );
    }

    #[test]
    fn same_source_writers_and_restart_are_distinct_canonical_leaves() {
        let root = tempfile::tempdir().unwrap();
        let mut first =
            DailyLogWriter::new(root.path(), "run", "source", Some("20260807".to_owned()))
                .expect("first writer");
        let mut second =
            DailyLogWriter::new(root.path(), "run", "source", Some("20260807".to_owned()))
                .expect("second writer");
        first.write("first\n");
        second.write("second\n");
        drop(first);
        drop(second);
        let mut restarted =
            DailyLogWriter::new(root.path(), "run", "source", Some("20260807".to_owned()))
                .expect("restarted writer");
        restarted.write("restart\n");
        let health = root.path().join("chronicle/20260807/health");
        let leaves = fs::read_dir(&health)
            .expect("health")
            .map(|entry| entry.expect("entry"))
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("oplog--"))
            .collect::<Vec<_>>();
        assert_eq!(leaves.len(), 3);
        assert!(leaves.iter().all(|entry| {
            entry.path().is_file()
                && !fs::symlink_metadata(entry.path())
                    .expect("metadata")
                    .file_type()
                    .is_symlink()
        }));
    }

    #[test]
    fn historical_writer_stays_in_its_requested_partition() {
        let root = tempfile::tempdir().unwrap();
        let mut writer =
            DailyLogWriter::new(root.path(), "run", "source", Some("19990101".to_owned()))
                .expect("pinned writer");
        writer.write("historical\n");
        assert!(
            writer
                .path()
                .starts_with(root.path().join("chronicle/19990101/health"))
        );
        assert!(
            !root
                .path()
                .join("chronicle")
                .join(solstone_core_time::day_key(ZonedDateTime::now().date()))
                .join("health")
                .exists()
        );
    }
}

#[cfg(all(test, any(unix, windows)))]
mod output_drain_tests {
    use std::collections::VecDeque;
    use std::fs;
    use std::io::{self, Cursor, Read};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use super::{DailyLogWriter, drain_output, format_log_line};
    use crate::operational_log_parse::parse_health_log_row;
    use crate::process::{OutputStream, ProcessEvent, ProcessEventSink};

    #[derive(Default)]
    struct Collector(Mutex<Vec<ProcessEvent>>);

    impl ProcessEventSink for Collector {
        fn emit(&self, event: ProcessEvent) {
            self.0.lock().expect("collector lock").push(event);
        }
    }

    fn assert_anchored_log_prefix(raw: &str, name: &str, stream: &str, message: &str) {
        let bytes = raw.as_bytes();
        let digits = |range: std::ops::Range<usize>| {
            bytes
                .get(range)
                .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
        };
        assert!(
            bytes.len() >= 30
                && digits(0..4)
                && bytes[4] == b'-'
                && digits(5..7)
                && bytes[7] == b'-'
                && digits(8..10)
                && bytes[10] == b'T'
                && digits(11..13)
                && bytes[13] == b':'
                && digits(14..16)
                && bytes[16] == b':'
                && digits(17..19)
                && bytes[19] == b'.'
                && digits(20..23)
                && matches!(bytes[23], b'+' | b'-')
                && digits(24..26)
                && bytes[26] == b':'
                && digits(27..29)
                && bytes[29] == b' ',
            "line does not begin with YYYY-MM-DDTHH:MM:SS.ddd±HH:MM: {raw:?}"
        );
        assert_eq!(&raw[30..], format!("[{name}:{stream}] {message}"));
    }

    fn pinned_writer(
        root: &std::path::Path,
        reference: &str,
        name: &str,
    ) -> (Arc<Mutex<DailyLogWriter>>, PathBuf) {
        let writer = DailyLogWriter::new(root, reference, name, Some("20260807".to_owned()))
            .expect("pinned writer");
        let path = writer.path();
        (Arc::new(Mutex::new(writer)), path)
    }

    #[test]
    fn a_supervised_line_round_trips_through_the_log_parser() {
        for (service, stream, stream_label, message) in [
            ("spl", OutputStream::Stdout, "stdout", "spl service: ready"),
            (
                "spl",
                OutputStream::Stderr,
                "stderr",
                "spl service: connected",
            ),
            (
                "maintenance:backup",
                OutputStream::Stderr,
                "stderr",
                "backup: tick",
            ),
        ] {
            let line = format_log_line(service, stream, message);
            assert!(
                line.ends_with('\n'),
                "formatted line must end in LF: {line:?}"
            );
            assert_anchored_log_prefix(&line[..line.len() - 1], service, stream_label, message);
            let row = parse_health_log_row(&line).expect("the parser reads the line");
            assert_eq!(row.service, service);
            assert_eq!(row.stream, stream_label);
            assert_eq!(row.message, message);
            assert_anchored_log_prefix(&row.raw, service, stream_label, message);
        }
    }

    #[test]
    fn drain_output_handles_empty_input_without_writing_or_emitting() {
        let root = tempfile::tempdir().expect("tempdir");
        let (writer, path) = pinned_writer(root.path(), "empty-ref", "svc");
        let initial_bytes = fs::read(&path).expect("initial oplog header");
        let collector = Arc::new(Collector::default());

        drain_output(
            Cursor::new(Vec::<u8>::new()),
            OutputStream::Stdout,
            writer,
            Some(collector.clone()),
            "empty-ref".to_owned(),
            "svc".to_owned(),
            42,
        );

        assert!(collector.0.lock().expect("collector").is_empty());
        assert_eq!(
            fs::read(&path).expect("log file"),
            initial_bytes,
            "empty input must append zero bytes beyond the oplog header"
        );
    }

    #[test]
    fn drain_output_handles_both_streams_cr_preservation_blank_and_unterminated_lines() {
        let root = tempfile::tempdir().expect("tempdir");
        let (writer, path) = pinned_writer(root.path(), "drain-ref", "worker");
        let initial_stdout = fs::read_to_string(&path).expect("initial stdout oplog header");
        let collector = Arc::new(Collector::default());

        drain_output(
            Cursor::new(b"win\r\n\ntail".to_vec()),
            OutputStream::Stdout,
            Arc::clone(&writer),
            Some(collector.clone()),
            "drain-ref".to_owned(),
            "worker".to_owned(),
            77,
        );

        let events = collector.0.lock().expect("collector").clone();
        assert_eq!(
            events,
            vec![
                ProcessEvent::Line {
                    reference: "drain-ref".to_owned(),
                    name: "worker".to_owned(),
                    pid: 77,
                    stream: OutputStream::Stdout,
                    line: "win\r".to_owned(),
                },
                ProcessEvent::Line {
                    reference: "drain-ref".to_owned(),
                    name: "worker".to_owned(),
                    pid: 77,
                    stream: OutputStream::Stdout,
                    line: String::new(),
                },
                ProcessEvent::Line {
                    reference: "drain-ref".to_owned(),
                    name: "worker".to_owned(),
                    pid: 77,
                    stream: OutputStream::Stdout,
                    line: "tail".to_owned(),
                },
            ]
        );

        let full_stdout = fs::read_to_string(&path).expect("read stdout log");
        let raw_stdout = full_stdout
            .strip_prefix(&initial_stdout)
            .expect("stdout log must keep initial oplog header");
        assert!(raw_stdout.ends_with('\n'));
        let rows: Vec<&str> = raw_stdout[..raw_stdout.len() - 1].split('\n').collect();
        assert_eq!(rows.len(), 3, "raw stdout log: {raw_stdout:?}");
        assert_anchored_log_prefix(rows[0], "worker", "stdout", "win\r");
        assert!(
            raw_stdout.contains("] win\r\n"),
            "CR before LF must survive on disk: {raw_stdout:?}"
        );
        assert_anchored_log_prefix(rows[1], "worker", "stdout", "");
        assert_anchored_log_prefix(rows[2], "worker", "stdout", "tail");

        let (stderr_writer, stderr_path) = pinned_writer(root.path(), "drain-err", "worker");
        let initial_stderr = fs::read_to_string(&stderr_path).expect("initial stderr oplog header");
        drain_output(
            Cursor::new(b"stderr-no-sink\n".to_vec()),
            OutputStream::Stderr,
            stderr_writer,
            None,
            "drain-err".to_owned(),
            "worker".to_owned(),
            78,
        );
        let full_stderr = fs::read_to_string(&stderr_path).expect("read stderr log");
        let raw_stderr = full_stderr
            .strip_prefix(&initial_stderr)
            .expect("stderr log must keep initial oplog header");
        assert!(raw_stderr.ends_with('\n'));
        assert_anchored_log_prefix(
            &raw_stderr[..raw_stderr.len() - 1],
            "worker",
            "stderr",
            "stderr-no-sink",
        );

        let (stderr_event_writer, _) = pinned_writer(root.path(), "drain-err-ev", "worker");
        let stderr_collector = Arc::new(Collector::default());
        drain_output(
            Cursor::new(b"stderr-with-sink\n".to_vec()),
            OutputStream::Stderr,
            stderr_event_writer,
            Some(stderr_collector.clone()),
            "drain-err-ev".to_owned(),
            "worker".to_owned(),
            79,
        );
        assert_eq!(
            *stderr_collector.0.lock().expect("stderr collector"),
            vec![ProcessEvent::Line {
                reference: "drain-err-ev".to_owned(),
                name: "worker".to_owned(),
                pid: 79,
                stream: OutputStream::Stderr,
                line: "stderr-with-sink".to_owned(),
            }]
        );
    }

    #[test]
    fn drain_output_stops_on_read_error_after_prior_lines() {
        struct ScriptedReader {
            chunks: VecDeque<io::Result<Vec<u8>>>,
            read_after_error: Arc<AtomicBool>,
            errored: bool,
        }

        impl Read for ScriptedReader {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if self.errored {
                    self.read_after_error.store(true, Ordering::SeqCst);
                }
                match self.chunks.pop_front() {
                    None => Ok(0),
                    Some(Ok(bytes)) => {
                        let count = bytes.len().min(buf.len());
                        buf[..count].copy_from_slice(&bytes[..count]);
                        if count < bytes.len() {
                            self.chunks.push_front(Ok(bytes[count..].to_vec()));
                        }
                        Ok(count)
                    }
                    Some(Err(err)) => {
                        self.errored = true;
                        Err(err)
                    }
                }
            }
        }

        let root = tempfile::tempdir().expect("tempdir");
        let (writer, path) = pinned_writer(root.path(), "err-ref", "svc");
        let collector = Arc::new(Collector::default());
        let read_after_error = Arc::new(AtomicBool::new(false));
        let reader = ScriptedReader {
            chunks: VecDeque::from([
                Ok(b"first\n".to_vec()),
                Err(io::Error::other("simulated pipe read failure")),
                Ok(b"after-error\n".to_vec()),
            ]),
            read_after_error: Arc::clone(&read_after_error),
            errored: false,
        };

        drain_output(
            reader,
            OutputStream::Stdout,
            writer,
            Some(collector.clone()),
            "err-ref".to_owned(),
            "svc".to_owned(),
            81,
        );

        assert!(
            !read_after_error.load(Ordering::SeqCst),
            "drain must stop immediately after a read error"
        );
        let events = collector.0.lock().expect("collector");
        assert_eq!(
            *events,
            vec![ProcessEvent::Line {
                reference: "err-ref".to_owned(),
                name: "svc".to_owned(),
                pid: 81,
                stream: OutputStream::Stdout,
                line: "first".to_owned(),
            }]
        );
        let content = fs::read_to_string(&path).expect("log content");
        assert!(content.contains("[svc:stdout] first\n"));
        assert!(!content.contains("after-error"));
    }

    #[test]
    fn drain_output_stops_on_invalid_utf8_after_prior_lines() {
        let root = tempfile::tempdir().expect("tempdir");
        let (writer, path) = pinned_writer(root.path(), "utf8-ref", "svc");
        let collector = Arc::new(Collector::default());

        drain_output(
            Cursor::new(b"before\n\xff\xfe\nafter\n".to_vec()),
            OutputStream::Stderr,
            writer,
            Some(collector.clone()),
            "utf8-ref".to_owned(),
            "svc".to_owned(),
            82,
        );

        let events = collector.0.lock().expect("collector");
        assert_eq!(
            *events,
            vec![ProcessEvent::Line {
                reference: "utf8-ref".to_owned(),
                name: "svc".to_owned(),
                pid: 82,
                stream: OutputStream::Stderr,
                line: "before".to_owned(),
            }]
        );
        let content = fs::read_to_string(&path).expect("log content");
        assert!(content.contains("[svc:stderr] before\n"));
        assert!(!content.contains("after"));
    }

    #[test]
    fn drain_output_releases_writer_lock_before_emit() {
        struct LockProbingSink {
            writer: Arc<Mutex<DailyLogWriter>>,
            log_path: PathBuf,
            observations: Mutex<Vec<(bool, bool, String)>>,
        }

        impl ProcessEventSink for LockProbingSink {
            fn emit(&self, event: ProcessEvent) {
                if let ProcessEvent::Line { line, .. } = event {
                    let lock_free = self.writer.try_lock().is_ok();
                    let on_disk = fs::read_to_string(&self.log_path)
                        .is_ok_and(|content| content.contains(&format!("] {line}\n")));
                    self.observations
                        .lock()
                        .expect("observations")
                        .push((lock_free, on_disk, line));
                }
            }
        }

        let root = tempfile::tempdir().expect("tempdir");
        let (writer, path) = pinned_writer(root.path(), "lock-ref", "svc");
        let sink = Arc::new(LockProbingSink {
            writer: Arc::clone(&writer),
            log_path: path,
            observations: Mutex::new(Vec::new()),
        });

        drain_output(
            Cursor::new(b"alpha\nbeta\n".to_vec()),
            OutputStream::Stdout,
            writer,
            Some(sink.clone()),
            "lock-ref".to_owned(),
            "svc".to_owned(),
            83,
        );

        let observations = sink.observations.lock().expect("observations");
        assert_eq!(
            *observations,
            vec![
                (true, true, "alpha".to_owned()),
                (true, true, "beta".to_owned()),
            ]
        );
    }

    #[test]
    fn drain_output_emits_lines_when_writer_lock_is_poisoned() {
        let root = tempfile::tempdir().expect("tempdir");
        let (writer, path) = pinned_writer(root.path(), "poison-ref", "svc");
        let initial_bytes = fs::read(&path).expect("initial oplog header");
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = writer.lock().expect("lock before poison");
            panic!("intentional poison for drain resilience test");
        }));
        assert!(
            writer.is_poisoned(),
            "precondition: writer mutex must be poisoned"
        );

        let collector = Arc::new(Collector::default());
        drain_output(
            Cursor::new(b"still-emitted\nsecond-line\n".to_vec()),
            OutputStream::Stderr,
            writer,
            Some(collector.clone()),
            "poison-ref".to_owned(),
            "svc".to_owned(),
            84,
        );

        assert_eq!(
            fs::read(&path).expect("log file"),
            initial_bytes,
            "poisoned writer must not append bytes via into_inner"
        );
        assert_eq!(
            *collector.0.lock().expect("collector"),
            vec![
                ProcessEvent::Line {
                    reference: "poison-ref".to_owned(),
                    name: "svc".to_owned(),
                    pid: 84,
                    stream: OutputStream::Stderr,
                    line: "still-emitted".to_owned(),
                },
                ProcessEvent::Line {
                    reference: "poison-ref".to_owned(),
                    name: "svc".to_owned(),
                    pid: 84,
                    stream: OutputStream::Stderr,
                    line: "second-line".to_owned(),
                },
            ]
        );
    }
}
