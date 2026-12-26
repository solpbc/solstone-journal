// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub mod classifier;
pub mod packs;
pub mod protocol;
pub mod recipe;
mod worker;

use std::collections::BTreeSet;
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
    pub routed_packs: Vec<PackOverrideOptions>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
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
        let mut routed_packs = Vec::new();
        let mut seen_routed_ids = BTreeSet::new();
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
                Some("--routed-pack-id") => {
                    let id = args
                        .next()
                        .and_then(|raw| raw.into_string().ok())
                        .filter(|value| !value.is_empty())
                        .ok_or(WorkerError::Startup)?;
                    let dir_flag = args.next();
                    if dir_flag.as_deref().and_then(std::ffi::OsStr::to_str)
                        != Some("--routed-pack-dir")
                    {
                        return Err(WorkerError::Startup);
                    }
                    let dir = args
                        .next()
                        .filter(|raw| !raw.is_empty())
                        .map(PathBuf::from)
                        .ok_or(WorkerError::Startup)?;
                    if !seen_routed_ids.insert(id.clone())
                        || routed_packs.len() >= protocol::MAX_ROUTED_PACKS
                    {
                        return Err(WorkerError::Startup);
                    }
                    routed_packs.push(PackOverrideOptions {
                        pack_id: id,
                        pack_dir: dir,
                    });
                }
                _ => return Err(WorkerError::Startup),
            }
        }
        let pack = match (pack_id, pack_dir) {
            (None, None) => None,
            (Some(pack_id), Some(pack_dir)) => Some(PackOverrideOptions { pack_id, pack_dir }),
            _ => return Err(WorkerError::Startup),
        };
        if pack.is_some() && !routed_packs.is_empty() {
            return Err(WorkerError::Startup);
        }
        routed_packs.sort_by(|left, right| left.pack_id.cmp(&right.pack_id));
        match (asset_dir, runtime_root, runtime_library) {
            (Some(asset_dir), Some(runtime_root), Some(runtime_library)) => Ok(Self {
                asset_dir,
                runtime_root,
                runtime_library,
                pack,
                routed_packs,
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

    #[test]
    fn worker_options_parses_routed_pack_pairs_sorts_and_rejects_invalid_combinations() {
        let multi = parse(&[
            "--asset-dir",
            "/assets",
            "--runtime-root",
            "/runtime",
            "--runtime-library",
            "/runtime/libort.so",
            "--routed-pack-id",
            "korean",
            "--routed-pack-dir",
            "/cache/g-ko",
            "--routed-pack-id",
            "japanese",
            "--routed-pack-dir",
            "/cache/g-ja",
        ])
        .unwrap();
        assert_eq!(multi.pack, None);
        assert_eq!(
            multi.routed_packs,
            vec![
                PackOverrideOptions {
                    pack_id: "japanese".into(),
                    pack_dir: PathBuf::from("/cache/g-ja"),
                },
                PackOverrideOptions {
                    pack_id: "korean".into(),
                    pack_dir: PathBuf::from("/cache/g-ko"),
                },
            ]
        );

        // Mixing whole-screen --pack-id with --routed-pack-id fails closed.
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
                "--pack-dir",
                "/cache/g-te",
                "--routed-pack-id",
                "korean",
                "--routed-pack-dir",
                "/cache/g-ko",
            ]),
            Err(WorkerError::Startup)
        );

        // Duplicate routed pack IDs, unpaired flags, or bare --routed-pack-dir fail closed.
        for bad in [
            vec![
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--routed-pack-id",
                "korean",
                "--routed-pack-dir",
                "/cache/g-1",
                "--routed-pack-id",
                "korean",
                "--routed-pack-dir",
                "/cache/g-2",
            ],
            vec![
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--routed-pack-id",
                "korean",
            ],
            vec![
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--routed-pack-dir",
                "/cache/g-ko",
            ],
            vec![
                "--asset-dir",
                "/assets",
                "--runtime-root",
                "/runtime",
                "--runtime-library",
                "/runtime/libort.so",
                "--routed-pack-id",
                "korean",
                "--routed-pack-dir",
                "",
            ],
        ] {
            assert_eq!(parse(&bad), Err(WorkerError::Startup), "bad args: {bad:?}");
        }

        // Exceeding MAX_ROUTED_PACKS fails closed.
        let mut too_many = vec![
            "--asset-dir".to_owned(),
            "/assets".to_owned(),
            "--runtime-root".to_owned(),
            "/runtime".to_owned(),
            "--runtime-library".to_owned(),
            "/runtime/libort.so".to_owned(),
        ];
        for i in 0..=protocol::MAX_ROUTED_PACKS {
            too_many.push("--routed-pack-id".to_owned());
            too_many.push(format!("p{i}"));
            too_many.push("--routed-pack-dir".to_owned());
            too_many.push(format!("/cache/g-{i}"));
        }
        assert_eq!(
            WorkerOptions::parse(too_many.into_iter().map(OsString::from)),
            Err(WorkerError::Startup)
        );
    }
}
