// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{
    context::CheckContext,
    vocabulary::{Check, Platform, RunnerResult, Status, make_result},
};
use solstone_core_cli_copy as copy;
pub fn run(context: &CheckContext, check: Check) -> RunnerResult {
    // The router-skill sources are payload, so they are found under the payload
    // root rather than the repository root. On Linux and macOS installed trees
    // (outside a source checkout), fall back to the same executable-relative
    // payload resolver that setup and `solstone skills` use, keeping this
    // fallback local to the skill check and preserving Windows skip behavior.
    let resolved_root;
    let root = if let Some(root) = context.payload_root.as_deref() {
        root
    } else if matches!(context.platform, Platform::Linux | Platform::Darwin)
        && let Some(installed) =
            solstone_core_journal::resolve_installation_root_from_executable_dir(
                &context.install_bin_dir,
            )
    {
        resolved_root = installed;
        resolved_root.as_path()
    } else {
        return Ok(make_result(
            check,
            Status::Skip,
            copy::text("journal.cli.doctor.skill.state.checkout.required"),
            None::<String>,
        ));
    };
    let parents = [
        context.journal_path.join(".claude/skills"),
        context.journal_path.join(".agents/skills"),
    ];
    if parents
        .iter()
        .all(|parent| matches!(parent.try_exists(), Ok(false)))
    {
        return Ok(make_result(
            check,
            Status::Skip,
            copy::text("journal.cli.doctor.skill.state.directories.missing"),
            None::<String>,
        ));
    }
    let mut problems = Vec::new();
    let mut has_installable = false;
    let mut conflict_paths = Vec::new();
    for parent in &parents {
        match solstone_core_skill_state::inspect_router_skill_links(root, parent) {
            Ok(links) => {
                for link in links {
                    match link.state {
                        solstone_core_skill_state::RouterSkillLinkState::Installed => {}
                        solstone_core_skill_state::RouterSkillLinkState::Missing => {
                            has_installable = true;
                            problems.push(copy::display(
                                "journal.cli.doctor.skill.state.link.missing",
                                [("skill", &link.name), ("path", &link.link.display())],
                            ));
                        }
                        solstone_core_skill_state::RouterSkillLinkState::Outdated => {
                            has_installable = true;
                            problems.push(copy::display(
                                "journal.cli.doctor.skill.state.link.outdated",
                                [("skill", &link.name), ("path", &link.link.display())],
                            ));
                        }
                        solstone_core_skill_state::RouterSkillLinkState::Foreign => {
                            conflict_paths.push(link.link.display().to_string());
                            problems.push(copy::display(
                                "journal.cli.doctor.skill.state.link.foreign",
                                [("skill", &link.name), ("path", &link.link.display())],
                            ));
                        }
                    }
                }
                match solstone_core_skill_state::stale_router_skill_links(parent) {
                    Ok(stale_links) => {
                        for stale in stale_links {
                            has_installable = true;
                            problems.push(copy::display(
                                "journal.cli.doctor.skill.state.link.stale",
                                [("path", &stale.link.display())],
                            ));
                        }
                    }
                    Err(error) => {
                        return Ok(make_result(check, Status::Warn, error, None::<String>));
                    }
                }
            }
            Err(error) => return Ok(make_result(check, Status::Warn, error, None::<String>)),
        }
    }
    if problems.is_empty() {
        Ok(make_result(
            check,
            Status::Ok,
            copy::text("journal.cli.doctor.skill.state.links.ready"),
            None::<String>,
        ))
    } else {
        let command = solstone_core_skill_state::project_install_command(&context.journal_path);
        let fix = if conflict_paths.is_empty() {
            copy::display(
                "journal.cli.doctor.skill.state.install.project",
                [("command", &command)],
            )
        } else {
            let paths = conflict_paths.join(", ");
            if has_installable {
                copy::display(
                    "journal.cli.doctor.skill.state.mixed.fix",
                    [("command", &command), ("paths", &paths)],
                )
            } else {
                copy::display(
                    "journal.cli.doctor.skill.state.conflict.fix",
                    [("paths", &paths), ("command", &command)],
                )
            }
        };
        Ok(make_result(
            check,
            Status::Warn,
            problems.join("; "),
            Some(fix),
        ))
    }
}
