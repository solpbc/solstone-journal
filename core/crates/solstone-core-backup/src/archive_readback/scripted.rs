// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A scripted restic for tests. No build that ships turns on `test-support`.
//!
//! The running archive writer and reads take only the installed restic. A test
//! puts a script in its place for the one path its [`ScriptedRestic`] holds,
//! for as long as it is held. The child process, its limits and what is made
//! of its answers are the real code.

use std::collections::BTreeSet;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use serde_json::json;

use super::ReadbackError;

/// The repository every script answers for.
pub const REPOSITORY_ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

static HELD: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

// The child gets no environment to speak of, so the script finds its folder
// from its own path. A snapshot is a folder of the files it was given.
const SCRIPT: &str = r#"#!/bin/sh
export PATH=/usr/bin:/bin
here=${0%/*}
printf '%s\n' "$*" >> "$here/log"
printf '%s\n' "$RESTIC_REPOSITORY" >> "$here/repositories"
nth=$(($(cat "$here/ran-$1" 2>/dev/null || echo 0) + 1))
echo "$nth" > "$here/ran-$1"
if [ -e "$here/during-$1-$nth" ]; then . "$here/during-$1-$nth"; fi
if [ -e "$here/hold-$1" ]; then
    : > "$here/holding-$1"
    while [ -e "$here/hold-$1" ]; do sleep 0.02; done
fi
if [ -e "$here/fail-$1" ]; then echo "scripted failure" >&2; exit 1; fi
case "$1" in
version) echo "restic @VERSION@ scripted" ;;
cat) echo '{"version":2,"id":"@REPOSITORY@"}' ;;
backup)
    n=$(($(cat "$here/count" 2>/dev/null || echo 0) + 1))
    echo "$n" > "$here/count"
    id=$(printf '%064x' "$n")
    mkdir "$here/$id"
    printf '{"message_type":"snapshot","id":"%s"}\n' "$id" > "$here/$id.ls"
    for path in "$@"; do
        case "$path" in /*) ;; *) continue ;; esac
        name=${path##*/}
        cp "$path" "$here/$id/$name" || exit 1
        size=$(($(wc -c < "$here/$id/$name")))
        printf '{"message_type":"node","name":"%s","type":"file","path":"%s","size":%s}\n' \
            "$name" "$path" "$size" >> "$here/$id.ls"
    done
    printf '{"message_type":"summary","snapshot_id":"%s"}\n' "$id"
    ;;
# An old record names only the start of the id.
ls) cat "$here/$3"*.ls ;;
dump)
    # dump --target FILE SNAPSHOT PATH
    [ "$2" = --target ] || exit 2
    from=$here/$4/${5##*/}
    if [ -e "$here/changed-dump" ]; then
        # One byte of the same length, so only the digest can tell.
        size=$(($(wc -c < "$from")))
        { head -c $((size - 1)) "$from"; printf '~'; } > "$3"
    else
        cat "$from" > "$3"
    fi
    ;;
*) exit 2 ;;
esac
"#;

/// Holds one scripted restic in place of the installed one.
pub struct ScriptedRestic {
    folder: PathBuf,
    program: PathBuf,
}

impl ScriptedRestic {
    /// Place a script in `folder`, which must exist, and hold its path.
    pub fn place(folder: &Path) -> io::Result<Self> {
        let folder = folder.canonicalize()?;
        let program = folder.join("restic");
        let source = folder.join("restic.source");
        let staging = folder.join("restic.staging");
        std::fs::write(
            &source,
            SCRIPT
                .replace("@VERSION@", super::SUPPORTED_RESTIC_VERSION)
                .replace("@REPOSITORY@", REPOSITORY_ID),
        )?;
        // This process never opens the runnable file for writing. A child that
        // another test thread is starting would hold that open too, and the
        // script would refuse to run ("Text file busy").
        if !Command::new("cp")
            .arg(&source)
            .arg(&staging)
            .status()?
            .success()
        {
            return Err(io::Error::other("the script was not placed"));
        }
        std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o700))?;
        std::fs::rename(&staging, &program)?;
        HELD.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(program.clone());
        Ok(Self { folder, program })
    }

    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Hold the snapshot `id` already, with these paths in it.
    pub fn store(&self, id: &str, files: &[(&str, &[u8])]) -> io::Result<()> {
        std::fs::create_dir(self.folder.join(id))?;
        let mut listing = format!("{}\n", json!({"message_type": "snapshot", "id": id}));
        for (path, bytes) in files {
            let name = path.rsplit('/').next().unwrap_or(path);
            std::fs::write(self.folder.join(id).join(name), bytes)?;
            listing.push_str(&format!(
                "{}\n",
                json!({"message_type": "node", "name": name, "type": "file",
                    "path": path, "size": bytes.len()})
            ));
        }
        std::fs::write(self.folder.join(format!("{id}.ls")), listing)
    }

    /// Every command so far, one line each.
    pub fn log(&self) -> Vec<String> {
        std::fs::read_to_string(self.folder.join("log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// How many times `command` ran.
    pub fn ran(&self, command: &str) -> usize {
        self.log()
            .iter()
            .filter(|line| line.split(' ').next() == Some(command))
            .count()
    }

    /// The repository each command so far was pointed at.
    pub fn repositories(&self) -> Vec<String> {
        std::fs::read_to_string(self.folder.join("repositories"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// Run `shell` inside the script when `command` runs for the `nth` time,
    /// counting from 1. The usual answer follows unless `shell` exits.
    /// `$here` is the script's folder.
    pub fn during(&self, command: &str, nth: usize, shell: &str) -> io::Result<()> {
        std::fs::write(self.folder.join(format!("during-{command}-{nth}")), shell)
    }

    /// From now on `command` fails.
    pub fn fail(&self, command: &str) -> io::Result<()> {
        std::fs::write(self.folder.join(format!("fail-{command}")), b"")
    }

    /// From now on every file reads back with its last byte changed.
    pub fn change_what_is_read_back(&self) -> io::Result<()> {
        std::fs::write(self.folder.join("changed-dump"), b"")
    }

    /// Stop `command` before it answers, until it is killed.
    pub fn hold(&self, command: &str) -> io::Result<()> {
        std::fs::write(self.folder.join(format!("hold-{command}")), b"")
    }

    /// Whether a held `command` has started.
    pub fn holding(&self, command: &str) -> bool {
        self.folder.join(format!("holding-{command}")).exists()
    }
}

impl Drop for ScriptedRestic {
    fn drop(&mut self) {
        HELD.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.program);
    }
}

/// The admitted script: usable only while its path is held.
pub(super) struct ScriptedMember {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl ScriptedMember {
    /// Nothing unless a live [`ScriptedRestic`] holds exactly this path.
    pub(super) fn held(path: &Path) -> Option<Self> {
        if !HELD
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(path)
        {
            return None;
        }
        let found = std::fs::metadata(path).ok()?;
        Some(Self {
            path: path.to_owned(),
            device: found.dev(),
            inode: found.ino(),
        })
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn revalidate(&self) -> Result<(), ReadbackError> {
        match Self::held(&self.path) {
            Some(now) if (now.device, now.inode) == (self.device, self.inode) => Ok(()),
            _ => Err(ReadbackError::ToolChanged),
        }
    }
}
