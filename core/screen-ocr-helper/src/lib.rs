// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub mod packs;
pub mod protocol;
pub mod recipe;
mod worker;

use std::path::PathBuf;

pub fn run_from_args() -> Result<(), WorkerFailure> {
    let options = WorkerOptions::parse(std::env::args_os().skip(1)).map_err(|_| WorkerFailure)?;
    let recipe = recipe::Recipe::load().map_err(|_| WorkerFailure)?;
    worker::run(options, recipe).map_err(|_| WorkerFailure)
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct WorkerOptions {
    pub asset_dir: PathBuf,
    pub runtime_root: PathBuf,
    pub runtime_library: PathBuf,
    pub pack: Option<PackOverrideOptions>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PackOverrideOptions {
    pub pack_id: String,
    pub pack_dir: PathBuf,
}

impl WorkerOptions {
    fn parse(args: impl Iterator<Item = std::ffi::OsString>) -> Result<Self, WorkerError> {
        let mut asset_dir = None;
        let mut runtime_root = None;
        let mut runtime_library = None;
        let mut pack_id = None;
        let mut pack_dir = None;
        let mut args = args;
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--asset-dir") if asset_dir.is_none() => {
                    asset_dir = args.next().map(PathBuf::from);
                }
                Some("--runtime-root") if runtime_root.is_none() => {
                    runtime_root = args.next().map(PathBuf::from);
                }
                Some("--runtime-library") if runtime_library.is_none() => {
                    runtime_library = args.next().map(PathBuf::from);
                }
                Some("--pack-id") if pack_id.is_none() => {
                    let value = args
                        .next()
                        .and_then(|raw| raw.into_string().ok())
                        .filter(|value| !value.is_empty())
                        .ok_or(WorkerError::Startup)?;
                    pack_id = Some(value);
                }
                Some("--pack-dir") if pack_dir.is_none() => {
                    let value = args
                        .next()
                        .filter(|raw| !raw.is_empty())
                        .map(PathBuf::from)
                        .ok_or(WorkerError::Startup)?;
                    pack_dir = Some(value);
                }
                _ => return Err(WorkerError::Startup),
            }
        }
        let pack = match (pack_id, pack_dir) {
            (None, None) => None,
            (Some(pack_id), Some(pack_dir)) => Some(PackOverrideOptions { pack_id, pack_dir }),
            _ => return Err(WorkerError::Startup),
        };
        match (asset_dir, runtime_root, runtime_library) {
            (Some(asset_dir), Some(runtime_root), Some(runtime_library)) => Ok(Self {
                asset_dir,
                runtime_root,
                runtime_library,
                pack,
            }),
            _ => Err(WorkerError::Startup),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkerError {
    Startup,
    Protocol,
    FatalRequest,
}

#[derive(Clone, Copy, Debug)]
pub struct WorkerFailure;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    fn parse(args: &[&str]) -> Result<WorkerOptions, WorkerError> {
        WorkerOptions::parse(args.iter().map(OsString::from))
    }

    #[test]
    fn worker_options_parses_bundled_and_pack_modes_and_enforces_pair() {
        let bundled = parse(&[
            "--asset-dir",
            "/assets",
            "--runtime-root",
            "/runtime",
            "--runtime-library",
            "/runtime/libort.so",
        ])
        .unwrap();
        assert_eq!(bundled.pack, None);

        let with_pack = parse(&[
            "--asset-dir",
            "/assets",
            "--runtime-root",
            "/runtime",
            "--runtime-library",
            "/runtime/libort.so",
            "--pack-id",
            "te",
            "--pack-dir",
            "/cache/g-1234",
        ])
        .unwrap();
        assert_eq!(
            with_pack.pack,
            Some(PackOverrideOptions {
                pack_id: "te".into(),
                pack_dir: PathBuf::from("/cache/g-1234"),
            })
        );

        // Passing only one half of the pack pair must fail closed.
        assert_eq!(
            parse(&[
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--pack-id",
                "te",
            ]),
            Err(WorkerError::Startup)
        );
        assert_eq!(
            parse(&[
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--pack-dir",
                "/cache/g-1234",
            ]),
            Err(WorkerError::Startup)
        );
        // Empty pack_id or duplicate flags fail closed.
        assert_eq!(
            parse(&[
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--pack-id",
                "",
                "--pack-dir",
                "/cache/g-1234",
            ]),
            Err(WorkerError::Startup)
        );
        assert_eq!(
            parse(&[
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--pack-id",
                "te",
                "--pack-id",
                "th",
                "--pack-dir",
                "/cache/g-1234",
            ]),
            Err(WorkerError::Startup)
        );
    }
}
