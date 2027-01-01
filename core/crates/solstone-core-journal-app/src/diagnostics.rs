// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Local diagnostics before a journal exists. Only the static event crosses
//! the file boundary. Never format arguments from the feed, CLI or WebView.

macro_rules! app_warn {
    ($message:literal $(, $arg:expr)* $(,)?) => {
        log::warn!(target: concat!("journal-app:", $message), $message $(, $arg)*)
    };
}

#[cfg(any(windows, all(test, feature = "full-tests")))]
pub(crate) use sink::*;

#[cfg(any(windows, all(test, feature = "full-tests")))]
mod sink {
    use std::fs::{self, OpenOptions};
    use std::io::{self, Write};
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    use log::{Level, Log, Metadata, Record};

    const LIMIT: u64 = 256 * 1024;
    const FILE: &str = "journal-app.log";
    struct Diagnostics;

    pub fn install() {
        if log::set_logger(&Diagnostics).is_ok() {
            log::set_max_level(log::LevelFilter::Info);
        }
    }

    impl Log for Diagnostics {
        fn enabled(&self, meta: &Metadata<'_>) -> bool {
            meta.level() <= Level::Info && meta.target().starts_with("journal-app:")
        }

        fn log(&self, record: &Record<'_>) {
            if !self.enabled(record.metadata()) {
                return;
            }
            #[cfg(test)]
            let Some(dir) = TEST_DIR.with(|d| d.borrow().clone()) else {
                return;
            };
            #[cfg(all(not(test), windows))]
            let dir = {
                // Do not use the preferences fallback to a shared temp directory.
                if !std::env::var_os("LOCALAPPDATA").is_some_and(|p| Path::new(&p).is_absolute()) {
                    return;
                }
                crate::prefs::state_dir()
            };
            let template = &record.target()["journal-app:".len()..];
            let event = template
                .split('{')
                .next()
                .unwrap_or_default()
                .trim_end_matches([' ', ':']);
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            let line = format!(
                "{} {} {}:{} {event}\n",
                now.as_millis(),
                record.level(),
                record.module_path().unwrap_or_default(),
                record.line().unwrap_or_default()
            );
            // A read-only or full volume must not prevent setup or an update.
            let _ = append(&dir, &line);
        }

        fn flush(&self) {}
    }

    fn append(dir: &Path, line: &str) -> io::Result<()> {
        static WRITER: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _writer = WRITER.lock().unwrap_or_else(|e| e.into_inner());
        fs::create_dir_all(dir)?;
        // The installer hook and a second launch can precede the instance guard.
        let guard = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(dir.join("journal-app.log.lock"))?;
        for attempt in 0..=10 {
            match guard.try_lock() {
                Ok(()) => break,
                Err(std::fs::TryLockError::WouldBlock) if attempt < 10 => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err(error) => return Err(io::Error::other(error)),
            }
        }
        let path = dir.join(FILE);
        match fs::metadata(&path) {
            Ok(meta) if meta.len() + line.len() as u64 > LIMIT => {
                fs::rename(&path, dir.join("journal-app.previous.log"))?;
            }
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?
            .write_all(line.as_bytes())
    }

    #[cfg(test)]
    thread_local! {
        static TEST_DIR: std::cell::RefCell<Option<std::path::PathBuf>> = const { std::cell::RefCell::new(None) };
    }

    #[cfg(all(test, feature = "full-tests"))]
    pub fn record_in(dir: &Path) -> std::path::PathBuf {
        install();
        TEST_DIR.with(|d| d.replace(Some(dir.to_owned())));
        dir.join(FILE)
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn diagnostics_before_setup_are_bounded_and_omit_arguments() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("state");
        let path = record_in(&dir);
        let detail = "C:/private/owner https://private/secret?token=1 reply data";
        app_warn!("setup failed: {detail}");
        log::warn!("unrelated {detail}");
        let guard = OpenOptions::new()
            .read(true)
            .write(true)
            .open(dir.join("journal-app.log.lock"))
            .unwrap();
        guard.lock().unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(8));
            drop(guard);
        });
        app_warn!("second launch: {detail}");
        release.join().unwrap();
        let first = fs::read_to_string(&path).unwrap();
        assert_eq!(first.lines().count(), 2);
        assert!(!first.contains("private"));
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(LIMIT)
            .unwrap();
        log::error!(target: "journal-app:window failure", "{detail}");
        assert_eq!(
            dir.join("journal-app.previous.log")
                .metadata()
                .unwrap()
                .len(),
            LIMIT
        );
        let current = fs::read_to_string(&path).unwrap();
        assert!(
            !current.is_empty() && current.len() < LIMIT as usize && !current.contains("private")
        );
        assert!(append(&path, "blocked").is_err());
    }
}
