// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One child process running several recordings, one after another.
//!
//! The first recording is the child's own command. The parent keeps the write end of the
//! child's stdin and sends each later recording as one [`RecordingJob`] line. The child
//! answers on stdout with [`JobStatus`] lines. Closing the pipe asks the child to let go of
//! what it kept and exit; a parent that dies closes it too. Every outcome other than a
//! finished recording is a process exit.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Present in the environment of a child whose stdin is a job pipe.
pub const JOB_PIPE_ENV: &str = "SOLSTONE_RECORDING_JOB_PIPE";

/// The longest job line, with its newline. An empty pipe holds this much on every platform,
/// so sending one to a child that has read the last never blocks.
pub const MAX_JOB_LINE_BYTES: usize = 4_000;

/// One later recording: what its own process would have had as arguments and environment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordingJob {
    pub sequence: u64,
    pub arguments: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub segment_meta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_wait_ms: Option<String>,
}

impl RecordingJob {
    /// The line to send, or `None` when it is too long for the pipe to take at once.
    #[must_use]
    pub fn encode(&self) -> Option<Vec<u8>> {
        let mut line = serde_json::to_vec(self).ok()?;
        line.push(b'\n');
        (line.len() <= MAX_JOB_LINE_BYTES).then_some(line)
    }

    fn decode(line: &str) -> Option<Self> {
        serde_json::from_str(line).ok()
    }
}

/// What a child says about the recording with this sequence number. The recording it was
/// started for is number 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobStatus {
    Started(u64),
    /// The recording succeeded and the child is waiting for another.
    Finished(u64),
}

const STATUS_PREFIX: &str = "solstone-recording-job";

impl JobStatus {
    /// Write the status on a line of its own, whatever was printed before it.
    pub fn write_to(self, output: &mut impl Write) -> io::Result<()> {
        let (word, sequence) = match self {
            Self::Started(sequence) => ("started", sequence),
            Self::Finished(sequence) => ("finished", sequence),
        };
        output.write_all(format!("\n{STATUS_PREFIX} {word} {sequence}\n").as_bytes())?;
        output.flush()
    }

    /// Note for the log how a recording got its speech worker. The parent doesn't read it.
    pub fn write_worker(output: &mut impl Write, warm: bool, open: Duration) -> io::Result<()> {
        let word = if warm { "warm" } else { "cold" };
        let line = format!("\n{STATUS_PREFIX} worker {word} {}ms\n", open.as_millis());
        output.write_all(line.as_bytes())
    }

    /// The status on this output line, when the line is exactly one.
    #[must_use]
    pub fn parse(line: &str) -> Option<Self> {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let (word, sequence) = line
            .strip_prefix(STATUS_PREFIX)?
            .strip_prefix(' ')?
            .split_once(' ')?;
        if !sequence.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let sequence = sequence.parse().ok()?;
        match word {
            "started" => Some(Self::Started(sequence)),
            "finished" => Some(Self::Finished(sequence)),
            _ => None,
        }
    }
}

/// The child's end of a job pipe.
pub struct JobPipe(BufReader<File>);

impl JobPipe {
    /// Read jobs from a pipe that is already in hand.
    #[must_use]
    pub fn new(pipe: File) -> Self {
        Self(BufReader::new(pipe))
    }

    /// Take the pipe this process was offered on stdin, leaving null there. Call it before
    /// starting any other process or thread: a process that inherited the pipe could take a
    /// job from it.
    pub fn take() -> io::Result<Option<Self>> {
        if std::env::var_os(JOB_PIPE_ENV).is_none() {
            return Ok(None);
        }
        take_stdin().map(|file| Some(Self::new(file)))
    }

    /// Wait for the next recording. `None` once the parent has closed the pipe, or sent
    /// something this build can't read, which leaves nothing to do but exit as well.
    pub fn next_job(&mut self) -> Option<RecordingJob> {
        let mut line = String::new();
        match self.0.read_line(&mut line) {
            Ok(read) if read > 0 && line.ends_with('\n') => RecordingJob::decode(&line),
            Ok(_) | Err(_) => None,
        }
    }
}

#[cfg(unix)]
fn take_stdin() -> io::Result<File> {
    use std::os::fd::AsFd;

    let stdin = io::stdin();
    // The copy is close-on-exec, so no process started later holds it.
    let pipe = stdin.as_fd().try_clone_to_owned()?;
    let null = File::open("/dev/null")?;
    nix::unistd::dup2_stdin(&null).map_err(io::Error::from)?;
    Ok(File::from(pipe))
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn take_stdin() -> io::Result<File> {
    use std::os::windows::io::{FromRawHandle, IntoRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Console::{GetStdHandle, STD_INPUT_HANDLE, SetStdHandle};

    // SAFETY: GetStdHandle takes no pointers and only reports a handle.
    let raw = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
    if raw == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    if raw.is_null() {
        return Err(io::Error::other("no standard input"));
    }
    let null = File::open("NUL")?.into_raw_handle();
    // SAFETY: `null` is a live handle whose ownership passes to the process's stdin slot.
    if unsafe { SetStdHandle(STD_INPUT_HANDLE, null) } == 0 {
        let error = io::Error::last_os_error();
        // SAFETY: the slot did not take it, so this is still its only owner.
        drop(unsafe { OwnedHandle::from_raw_handle(null) });
        return Err(error);
    }
    // SAFETY: the parent passed this handle for this process's stdin alone, and the slot no
    // longer names it, so it has one owner. It arrived inheritable.
    let inherited = unsafe { OwnedHandle::from_raw_handle(raw) };
    // std duplicates handles as non-inheritable; dropping the original leaves only that copy.
    let pipe = inherited.try_clone()?;
    Ok(File::from(pipe))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> RecordingJob {
        RecordingJob {
            sequence: 7,
            arguments: vec!["transcribe".into(), "/j/a \"b\"\n한.flac".into()],
            segment_meta: Some("{\"facet\":\"synthetic\"}".into()),
            queue_wait_ms: Some("12".into()),
        }
    }

    #[test]
    fn a_job_is_one_line_and_reads_back() {
        let line = job().encode().expect("fits");
        assert_eq!(line.iter().filter(|byte| **byte == b'\n').count(), 1);
        let text = String::from_utf8(line).expect("utf-8");
        assert_eq!(RecordingJob::decode(&text), Some(job()));
    }

    #[test]
    fn a_job_longer_than_an_empty_pipe_takes_is_refused() {
        let mut long = job();
        long.segment_meta = Some("m".repeat(MAX_JOB_LINE_BYTES));
        assert_eq!(long.encode(), None);
    }

    #[test]
    fn a_status_is_a_whole_line_after_unfinished_output() {
        let mut output = b"50% done".to_vec();
        JobStatus::Started(3).write_to(&mut output).expect("write");
        JobStatus::Finished(3).write_to(&mut output).expect("write");
        let text = String::from_utf8(output).expect("utf-8");
        let found: Vec<_> = text.lines().filter_map(JobStatus::parse).collect();
        assert_eq!(found, [JobStatus::Started(3), JobStatus::Finished(3)]);
    }

    #[test]
    fn ordinary_output_is_not_a_status() {
        for line in [
            "solstone-recording-job worker warm 3ms",
            "",
            "20260101",
            "started 1",
            "solstone-recording-job",
            "solstone-recording-job started",
            "solstone-recording-job started +1",
            "solstone-recording-job started 1 more",
            "solstone-recording-job stopped 1",
            " solstone-recording-job started 1",
            "log: solstone-recording-job started 1",
        ] {
            assert_eq!(JobStatus::parse(line), None, "{line:?}");
        }
    }
}
