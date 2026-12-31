// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Launch describe for still images. Only camera queries run inside a live worker.
use solstone_core_segment::face_backfill;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub enum Input<'a> {
    Photo(&'a Path),
    Batch(&'a [PathBuf]),
    Camera(&'a Path, &'a dyn Fn() -> bool),
}

#[derive(Debug, PartialEq, Eq)]
pub enum QueryError {
    Busy,
    Failed(String),
}

impl From<String> for QueryError {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}
impl From<std::io::Error> for QueryError {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

pub fn run(
    binary: &Path,
    journal: Option<&Path>,
    crops: bool,
    input: Input<'_>,
) -> Result<Vec<u8>, QueryError> {
    let mut command = Command::new(binary);
    #[cfg(windows)]
    for name in crate::process::launch_only_environment_names() {
        command.env_remove(name);
    }
    #[cfg(unix)]
    crate::process::remove_launch_only_environment(&mut command);
    command.arg(if matches!(input, Input::Batch(_)) {
        face_backfill::PHOTO_QUERY_BATCH_OPTION
    } else {
        face_backfill::PHOTO_QUERY_OPTION
    });
    if crops {
        command.arg(face_backfill::PHOTO_WITH_CROPS_FLAG);
    }
    if let Some(root) = journal {
        command.arg(face_backfill::PHOTO_JOURNAL_FLAG).arg(root);
    }
    match input {
        Input::Batch(paths) => execute(&mut command, Some(paths), None),
        Input::Photo(path) => execute(command.arg(path), None, None),
        Input::Camera(path, stop) => execute(
            command.arg(path),
            None,
            Some((stop, Duration::from_secs(60))),
        ),
    }
}

const CAMERA_LIMIT: u64 = 8 * 1024 * 1024;

fn execute(
    command: &mut Command,
    paths: Option<&[PathBuf]>,
    limit: Option<(&dyn Fn() -> bool, Duration)>,
) -> Result<Vec<u8>, QueryError> {
    let mut child = command
        .stdin(if paths.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    let result = (|| {
        // Start both drains before writing the batch. A helper may answer as
        // it reads and either pipe can fill before the last path is sent.
        let mut stdout = child.stdout.take().unwrap().take(if limit.is_some() {
            CAMERA_LIMIT + 1
        } else {
            u64::MAX
        });
        let mut stderr = child.stderr.take().unwrap();
        let output = std::thread::Builder::new().spawn(move || {
            let mut bytes = Vec::new();
            stdout.read_to_end(&mut bytes).map(|_| bytes)
        })?;
        let diagnostic_limit = if limit.is_some() { 64 * 1024 } else { u64::MAX };
        let errors = std::thread::Builder::new().spawn(move || {
            let mut bytes = Vec::new();
            stderr
                .by_ref()
                .take(diagnostic_limit)
                .read_to_end(&mut bytes)?;
            std::io::copy(&mut stderr, &mut std::io::sink())?;
            Ok::<_, std::io::Error>(bytes)
        })?;
        let written = if let Some(paths) = paths {
            let mut stdin = child.stdin.take().unwrap();
            paths
                .iter()
                .try_for_each(|path| writeln!(stdin, "{}", path.display()))
        } else {
            Ok(())
        };
        let status = if let Some((stop, timeout)) = limit {
            loop {
                if stop() || start.elapsed() >= timeout {
                    return Err(QueryError::Failed("camera face query interrupted".into()));
                }
                if output.is_finished()
                    && errors.is_finished()
                    && let Some(status) = child.try_wait()?
                {
                    break status;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        } else {
            child.wait()?
        };
        let failed = |_| QueryError::Failed("face query unavailable".into());
        let stderr = errors.join().map_err(failed)??;
        let bytes = output.join().map_err(failed)??;
        if status.code() == Some(face_backfill::YIELDED) {
            return Err(QueryError::Busy);
        }
        if !status.success() {
            let detail = String::from_utf8_lossy(&stderr);
            return Err(QueryError::Failed(format!(
                "face query exited {status}: {}",
                detail.trim()
            )));
        }
        written?;
        if limit.is_some() && bytes.len() as u64 > CAMERA_LIMIT {
            return Err(QueryError::Failed(
                "camera face query output too large".into(),
            ));
        }
        Ok(bytes)
    })();
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
#[test]
fn glow_stalled_query_is_reaped_and_can_retry() {
    let start = Instant::now();
    let mut child = Command::new("sh");
    child.args(["-c", "exec sleep 60"]);
    assert!(
        execute(
            &mut child,
            None,
            Some((
                &|| start.elapsed() >= Duration::from_millis(100),
                Duration::from_secs(30)
            ))
        )
        .is_err()
    );
    assert!(start.elapsed() < Duration::from_secs(5));
    let run = |program: &str| {
        execute(
            Command::new("sh").args(["-c", program]),
            None,
            Some((&|| false, Duration::from_millis(500))),
        )
    };
    let start = Instant::now();
    assert!(run("exec sleep 60").is_err());
    assert!(start.elapsed() < Duration::from_secs(5));
    let error = run("printf '%200000s' ' ' ; printf 'fault%9000000s' x >&2; exit 1").unwrap_err();
    assert!(
        matches!(error,QueryError::Failed(message) if message.contains("fault") && message.len()<66_000)
    );
    assert_eq!(run("printf done").unwrap(), b"done");
}
