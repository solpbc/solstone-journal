// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The per-user `~/.config/solstone/config.toml` contract.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use toml_edit::{DocumentMut, Item};

#[derive(Debug)]
pub enum CleanupConfigError {
    Io(io::Error),
    InvalidToml,
    MissingJournal,
    JournalNotString,
    JournalNotAbsolute,
}

impl CleanupConfigError {
    #[must_use]
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::Io(error) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.setup.clean.config.io",
                [("error", error)],
            ),
            Self::InvalidToml => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.config.invalid.toml",
                &[],
            ),
            Self::MissingJournal => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.config.missing.journal",
                &[],
            ),
            Self::JournalNotString => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.config.not.string",
                &[],
            ),
            Self::JournalNotAbsolute => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.clean.config.not.absolute",
                &[],
            ),
        }
    }
}

impl std::fmt::Display for CleanupConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "could not read config: {error}"),
            Self::InvalidToml => formatter.write_str("config is not valid TOML"),
            Self::MissingJournal => formatter.write_str("config has no journal key"),
            Self::JournalNotString => formatter.write_str("config journal value is not a string"),
            Self::JournalNotAbsolute => formatter.write_str("config journal path is not absolute"),
        }
    }
}

impl std::error::Error for CleanupConfigError {}

/// Strictly parse the journal pointer used by clean-uninstall preflight.
pub fn cleanup_journal_from_toml(content: &str) -> Result<PathBuf, CleanupConfigError> {
    let document = content
        .parse::<DocumentMut>()
        .map_err(|_| CleanupConfigError::InvalidToml)?;
    let item = document
        .get("journal")
        .ok_or(CleanupConfigError::MissingJournal)?;
    let value = item
        .as_value()
        .and_then(|value| value.as_str())
        .ok_or(CleanupConfigError::JournalNotString)?;
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err(CleanupConfigError::JournalNotAbsolute);
    }
    Ok(path)
}

/// Read the strict clean-uninstall journal pointer without creating or repairing config.
pub fn read_cleanup_journal(path: &Path) -> Result<Option<PathBuf>, CleanupConfigError> {
    match fs::read_to_string(path) {
        Ok(content) => cleanup_journal_from_toml(&content).map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(CleanupConfigError::Io(error)),
    }
}

static TEMP_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

/// Return the user configuration path below an explicit home directory.
#[must_use]
pub fn config_path(home_dir: &Path) -> PathBuf {
    home_dir
        .join(".config")
        .join("solstone")
        .join("config.toml")
}

/// Return the default journal path below an explicit home directory.
#[must_use]
pub fn default_journal(home_dir: &Path) -> PathBuf {
    home_dir.join("journal")
}

/// Read every top-level string value, failing open for unreadable or invalid TOML.
#[must_use]
pub fn read_user_config(path: &Path) -> BTreeMap<String, String> {
    let Ok(content) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    let Ok(document) = content.parse::<DocumentMut>() else {
        return BTreeMap::new();
    };
    document
        .iter()
        .filter_map(|(key, item)| top_level_string(item).map(|value| (key.to_owned(), value)))
        .collect()
}

fn top_level_string(item: &Item) -> Option<String> {
    item.as_value()?.as_str().map(ToOwned::to_owned)
}

/// Validate an existing config before changing other installation coordinates.
/// Missing config is a fresh installation; unreadable or malformed config is not.
pub fn validate_user_config(path: &Path) -> io::Result<()> {
    read_user_document(path).map(|_| ())
}

fn read_user_document(path: &Path) -> io::Result<DocumentMut> {
    match fs::read_to_string(path) {
        Ok(content) => content
            .parse::<DocumentMut>()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(DocumentMut::new()),
        Err(error) => Err(error),
    }
}

/// Atomically update only the setup-owned journal entry, preserving owner settings.
pub fn write_user_config(path: &Path, journal: &str) -> io::Result<PathBuf> {
    let mut document = read_user_document(path)?;
    document["journal"] = toml_edit::value(journal);
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "user config path must have a parent directory",
        )
    })?;
    fs::create_dir_all(parent)?;

    let content = document.to_string();
    let (temp_path, mut file) = create_temp_file(parent)?;
    let result = (|| {
        file.write_all(content.as_bytes())?;
        file.flush()?;
        drop(file);
        fs::rename(&temp_path, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result.map(|()| path.to_path_buf())
}

/// Snapshot raw `config.toml` bytes before a mutating journal rebind.
///
/// Missing `config.toml` returns `Ok(None)`; any other read error propagates
/// so callers abort pre-mutation instead of mistaking an unreadable file for
/// an absent one during rollback.
pub fn snapshot_user_config(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Atomically restore `config.toml` to a prior [`snapshot_user_config`] result.
pub fn restore_user_config(path: &Path, previous: Option<&[u8]>) -> io::Result<()> {
    let Some(bytes) = previous else {
        return match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        };
    };
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "user config path must have a parent directory",
        )
    })?;
    fs::create_dir_all(parent)?;
    let (temp_path, mut file) = create_temp_file(parent)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

fn create_temp_file(parent: &Path) -> io::Result<(PathBuf, File)> {
    for _ in 0..128 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(".tmp_config{}_{sequence}.toml", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate temporary user config file",
    ))
}

#[cfg(test)]
mod tests {
    use super::{config_path, default_journal, read_user_config, write_user_config};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn cleanup_journal_from_toml_requires_an_absolute_string() {
        use super::{CleanupConfigError, cleanup_journal_from_toml};

        assert!(matches!(
            cleanup_journal_from_toml("journal = ["),
            Err(CleanupConfigError::InvalidToml)
        ));
        assert!(matches!(
            cleanup_journal_from_toml("other = true"),
            Err(CleanupConfigError::MissingJournal)
        ));
        assert!(matches!(
            cleanup_journal_from_toml("journal = 42"),
            Err(CleanupConfigError::JournalNotString)
        ));
        assert!(matches!(
            cleanup_journal_from_toml("journal = \"relative\""),
            Err(CleanupConfigError::JournalNotAbsolute)
        ));
        let journal = std::env::temp_dir().join("journal");
        let config = format!(
            "journal = {}",
            serde_json::to_string(&journal.to_string_lossy()).unwrap()
        );
        assert_eq!(cleanup_journal_from_toml(&config).unwrap(), journal);
        assert_eq!(
            cleanup_journal_from_toml(&format!("{config}\nextra = true")).unwrap(),
            journal
        );
    }

    fn temp_root(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("solstone-core-setup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn config_and_default_paths_are_home_scoped() {
        let home = temp_root("paths");
        assert_eq!(
            config_path(&home),
            home.join(".config/solstone/config.toml")
        );
        assert_eq!(default_journal(&home), home.join("journal"));
    }

    #[test]
    fn fresh_write_is_single_key_and_round_trips_reference_characters() {
        let home = temp_root("fresh");
        let path = config_path(&home);
        write_user_config(&path, r#"/a\b"c"#).unwrap();
        assert_eq!(
            read_user_config(&path).get("journal"),
            Some(&r#"/a\b"c"#.to_owned())
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn journal_update_preserves_owner_toml_and_refuses_malformed_input() {
        let home = temp_root("preserved");
        let path = config_path(&home);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let content = "# owner choice\njournal = \"/old\"\ncount = 3\n[custom]\nenabled = true\nnames = [\"one\", \"two\"]\n";
        fs::write(&path, content).unwrap();
        write_user_config(&path, "/new journal-日誌").unwrap();
        let document = fs::read_to_string(&path)
            .unwrap()
            .parse::<toml_edit::DocumentMut>()
            .unwrap();
        assert_eq!(document["journal"].as_str(), Some("/new journal-日誌"));
        assert_eq!(document["count"].as_integer(), Some(3));
        assert_eq!(document["custom"]["enabled"].as_bool(), Some(true));
        assert_eq!(document["custom"]["names"].as_array().unwrap().len(), 2);
        fs::write(&path, "journal = [").unwrap();
        assert!(write_user_config(&path, "/another").is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "journal = [");
    }

    #[test]
    fn reader_returns_all_top_level_strings_and_ignores_other_values() {
        let home = temp_root("reader");
        let path = config_path(&home);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "journal = \"/one\"\nname = \"two\"\ncount = 3\n").unwrap();
        let config = read_user_config(&path);
        assert_eq!(config.get("journal"), Some(&"/one".to_owned()));
        assert_eq!(config.get("name"), Some(&"two".to_owned()));
        assert!(!config.contains_key("count"));
    }

    #[test]
    fn invalid_or_absent_config_fails_open() {
        let home = temp_root("invalid");
        let path = config_path(&home);
        assert!(read_user_config(&path).is_empty());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "journal = [").unwrap();
        assert!(read_user_config(&path).is_empty());
    }

    #[test]
    fn persisted_match_is_a_noop_for_the_existing_file() {
        let home = temp_root("persisted");
        let path = config_path(&home);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let existing = "journal = \"/already\"\nother = \"keep\"\n";
        fs::write(&path, existing).unwrap();
        let configured = read_user_config(&path);
        assert_eq!(configured.get("journal"), Some(&"/already".to_owned()));
        assert_eq!(fs::read_to_string(&path).unwrap(), existing);
    }
}
