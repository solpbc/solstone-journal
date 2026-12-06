// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_cli_copy as copy;
use solstone_core_service_unit::{
    SERVICE_UNIT_BYTE_LIMIT, expected_service_launchers, is_managed_launchd_plist,
};

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::{
    context::CheckContext,
    vocabulary::{Check, RunnerResult, Status, make_result},
};

const LABEL: &str = "org.solpbc.solstone";
const REPAIR_MANAGED: &str = "journal.cli.doctor.launchd.stale.plist.repair.managed";
const REPAIR_MANUAL: &str = "journal.cli.doctor.launchd.stale.plist.repair.manual";

pub fn run(context: &CheckContext, check: Check) -> RunnerResult {
    let path = context
        .home_dir
        .join("Library/LaunchAgents/org.solpbc.solstone.plist");
    if matches!(
        fs::symlink_metadata(&path).err().map(|error| error.kind()),
        Some(io::ErrorKind::NotFound | io::ErrorKind::NotADirectory)
    ) {
        return Ok(make_result(
            check,
            Status::Skip,
            copy::text("journal.cli.doctor.launchd.stale.plist.absent"),
            None::<String>,
        ));
    }
    let value = match plist::Value::from_file(&path) {
        Ok(value) => value,
        Err(error) => {
            return Ok(make_result(
                check,
                Status::Fail,
                copy::display(
                    "journal.cli.doctor.launchd.stale.plist.invalid",
                    [("error", &error)],
                ),
                Some(manual_repair(&path)),
            )
            .changing_service());
        }
    };
    let executable = value
        .as_dictionary()
        .and_then(|dict| dict.get("ProgramArguments"))
        .and_then(plist::Value::as_array)
        .and_then(|arguments| arguments.first())
        .and_then(plist::Value::as_string);
    let Some(executable) = executable else {
        return Ok(make_result(
            check,
            Status::Fail,
            copy::text("journal.cli.doctor.launchd.stale.plist.arguments.missing"),
            Some(manual_repair(&path)),
        )
        .changing_service());
    };
    let executable = PathBuf::from(executable);
    if !executable.exists() {
        let fix = if is_managed_plist_file(&path) {
            copy::text(REPAIR_MANAGED)
        } else {
            manual_repair(&path)
        };
        return Ok(make_result(
            check,
            Status::Fail,
            copy::display(
                "journal.cli.doctor.launchd.stale.plist.target.missing",
                [("path", &executable.display())],
            ),
            Some(fix),
        )
        .changing_service());
    }
    Ok(make_result(
        check,
        Status::Ok,
        copy::display(
            "journal.cli.doctor.launchd.stale.plist.target.exists",
            [("path", &executable.display())],
        ),
        None::<String>,
    ))
}

fn is_managed_plist_file(path: &Path) -> bool {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return false;
    };
    if !metadata.file_type().is_file() || metadata.len() > SERVICE_UNIT_BYTE_LIMIT {
        return false;
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    let Ok(_) = File::open(path).and_then(|file| {
        file.take(SERVICE_UNIT_BYTE_LIMIT + 1)
            .read_to_end(&mut bytes)
    }) else {
        return false;
    };
    if bytes.len() as u64 > SERVICE_UNIT_BYTE_LIMIT {
        return false;
    }
    let Some(home) = path.ancestors().nth(3) else {
        return false;
    };
    expected_service_launchers(home)
        .iter()
        .any(|launcher| is_managed_launchd_plist(&bytes, launcher, LABEL))
}

fn manual_repair(path: &Path) -> String {
    copy::display(REPAIR_MANUAL, [("path", &path.display())])
}
