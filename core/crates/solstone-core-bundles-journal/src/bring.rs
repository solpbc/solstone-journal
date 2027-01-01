// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bringing one file of a bundle into the journal, and which ones that was
//! done with.

use std::fs;
use std::io;

use serde_json::{Map, Value, json};
use solstone_core_bundles::{Ask, WorkError};
use solstone_core_import::read_import_metadata;
use solstone_core_import_web::kept_file::{KeptFile, Staged, stage_kept_file};

use crate::{Bundles, Done, JournalError};

/// An import that's in the journal, as far as bundles go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    pub id: String,
    /// The bundle it came from, and its number there.
    pub from: Option<(String, u64)>,
    pub sha256: Option<String>,
}

/// What the owner wants to have imported, and isn't yet.
const WANTED: &str = "imports.json";

impl Bundles<'_> {
    /// Writes down that the owner wants this one.
    pub(crate) fn want_import(&self, bundle: &str, file: u64) -> Done<()> {
        let mut wanted = self.imports_to_change()?;
        let this = (bundle.to_owned(), file);
        if !wanted.contains(&this) {
            wanted.push(this);
            self.workspace.keep(WANTED, &wanted)?;
        }
        Ok(())
    }

    /// The bundles and the files in them, in the order they were asked for.
    pub fn wanted_imports(&self) -> Done<Vec<(String, u64)>> {
        Ok(self.workspace.kept(WANTED)?)
    }

    fn imports_to_change(&self) -> Done<Vec<(String, u64)>> {
        Ok(self.workspace.kept_to_change(WANTED)?)
    }

    /// Brings in one that's wanted. When that can't be done, it isn't wanted
    /// any more, and it's said why.
    pub(crate) fn import_wanted(&self, bundle: &str, file: u64) -> Done<()> {
        let code = match self.import(bundle, file) {
            Ok(_) => None,
            // It goes on later.
            Err(JournalError::Work(WorkError::Busy)) => return Err(WorkError::Busy.into()),
            Err(JournalError::Work(WorkError::Workspace(error)))
                if error.kind() == io::ErrorKind::Interrupted =>
            {
                return Err(error.into());
            }
            Err(error) => Some(error.to_string()),
        };
        self.no_import(bundle, file, code)
    }

    pub(crate) fn no_import(&self, bundle: &str, file: u64, code: Option<String>) -> Done<()> {
        if let Some(code) = code {
            let bundle = bundle.to_owned();
            self.workspace
                .couldnt(&Ask::Import { bundle, file }, code)?;
        }
        let mut wanted = self.imports_to_change()?;
        wanted.retain(|(of, number)| of != bundle || *number != file);
        Ok(self.workspace.keep(WANTED, &wanted)?)
    }

    /// Takes a file out and hands it to the import step, as if it had been
    /// uploaded. Asked for twice, it's the same import as long as that's there.
    pub fn import(&self, bundle: &str, file: u64) -> Done<Staged> {
        let taken = self.workspace.taken()?;
        let (path, copy) = taken.file("import")?;
        let entry = self.workspace.take(bundle, file, &copy)?;
        drop(copy);
        let name = name(&entry.path).to_owned();
        let from = json!({"bundle": {"id": bundle, "file": file}});
        let staged = stage_kept_file(
            &self.journal,
            KeptFile {
                path,
                name,
                sha256: entry.sha256.unwrap_or_default(),
                item: format!("bundle-{bundle}-{file}"),
                context: from.as_object().cloned().unwrap_or_default(),
            },
        );
        staged.map_err(|not| JournalError::NotStaged {
            code: not.code,
            import: not.import_id,
        })
    }

    /// Every import there is now. One that was removed isn't one of them.
    pub fn imports(&self) -> io::Result<Vec<Import>> {
        let folders = match fs::read_dir(self.journal.join("imports")) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            folders => folders?,
        };
        let mut imports = Vec::new();
        for folder in folders {
            // A stop can leave the hidden folder one was staged in.
            let id = folder?.file_name().into_string().ok();
            let Some(id) = id.filter(|id| !id.starts_with('.')) else {
                continue;
            };
            let Some(about) = read_import_metadata(&self.journal, &id).ok() else {
                continue;
            };
            let from = about
                .get("context")
                .and_then(|context| context.get("bundle"));
            let from = from.and_then(Value::as_object).and_then(place);
            let sha256 = about.get("source_hash").and_then(Value::as_str);
            imports.push(Import {
                id,
                from,
                sha256: sha256.map(str::to_owned),
            });
        }
        Ok(imports)
    }
}

fn place(from: &Map<String, Value>) -> Option<(String, u64)> {
    Some((
        from.get("id")?.as_str()?.to_owned(),
        from.get("file")?.as_u64()?,
    ))
}

/// The last part of a path, however it's written.
pub(crate) fn name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}
