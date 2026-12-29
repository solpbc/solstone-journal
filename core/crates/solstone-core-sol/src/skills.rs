// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use solstone_core_cli_copy::{ENGLISH, MessageDetail, cli_locale, display, text};
use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use solstone_core_sol_client::command::CommandOutput;

use super::{EXIT_CONFIG, resolve_project_root};

const EXIT_ARGPARSE_USAGE: i32 = 2;
fn usage() -> String {
    format!("{}\n", text("journal.cli.sol.skills.usage"))
}
const ALL_AGENTS: &str = "all";
const PROJECT_MULTI_AGENT: &str = "agents";
const PROJECT_CLAUDE_SKILLS_REL: &str = ".claude/skills";
const PROJECT_AGENTS_SKILLS_REL: &str = ".agents/skills";
use solstone_core_user_skill::{USER_SKILL_AGENTS, USER_SKILL_NAME, UserSkillAgent};
const RETIRED_USER_SKILL_NAME: &str = "sol";
const RETIRED_SOL_USER_SKILL_JSON: &str =
    include_str!("../../../fixtures/native-sol/retired-sol-user-skill-v1.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Agent {
    Claude,
    Codex,
    Gemini,
    Agents,
}

impl Agent {
    fn spec(self) -> UserSkillAgent {
        match self {
            Agent::Claude => USER_SKILL_AGENTS[0],
            Agent::Codex => USER_SKILL_AGENTS[1],
            Agent::Gemini => USER_SKILL_AGENTS[2],
            Agent::Agents => USER_SKILL_AGENTS[3],
        }
    }
}

const USER_AGENT_ORDER: [Agent; 4] = [Agent::Claude, Agent::Codex, Agent::Gemini, Agent::Agents];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AgentSelection {
    All,
    One(Agent),
}

impl AgentSelection {
    fn parse(value: &OsStr) -> Result<Self, String> {
        if value == OsStr::new(ALL_AGENTS) {
            return Ok(Self::All);
        }
        if value == OsStr::new("claude") {
            return Ok(Self::One(Agent::Claude));
        }
        if value == OsStr::new("codex") {
            return Ok(Self::One(Agent::Codex));
        }
        if value == OsStr::new("gemini") {
            return Ok(Self::One(Agent::Gemini));
        }
        if value == OsStr::new(PROJECT_MULTI_AGENT) {
            return Ok(Self::One(Agent::Agents));
        }
        Err(display(
            "journal.cli.sol.skills.agent.invalid",
            [("agent", &(value.to_string_lossy()))],
        ))
    }

    fn user_agents(self) -> (Vec<UserSkillAgent>, bool) {
        match self {
            Self::All => (
                USER_AGENT_ORDER.into_iter().map(Agent::spec).collect(),
                true,
            ),
            Self::One(agent) => (vec![agent.spec()], false),
        }
    }
}

#[derive(Debug, Clone)]
enum SkillsCommand {
    Install(InstallArgs),
    Uninstall(InstallArgs),
    List(ListArgs),
    Help,
}

#[derive(Debug, Clone)]
struct InstallArgs {
    agent: AgentSelection,
    project: Option<OsString>,
}

#[derive(Debug, Clone)]
struct ListArgs {
    project: Option<OsString>,
}

#[derive(Debug, Clone)]
struct RuntimeContext {
    home: PathBuf,
    cwd: PathBuf,
    project_root: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    Error(MessageDetail),
    Installed,
    Noop,
    Removed,
    Replaced,
    SkippedMissingConfig,
    SkippedNothing,
    RemovedRetired,
    RemovedStale,
    WarningRetired,
    WarningExisting,
    WarningConflict,
    WarningUninstallConflict,
    WarningStale,
}

#[derive(Debug, Clone)]
struct ActionRow {
    agent: String,
    skill: String,
    action: Action,
    path: PathBuf,
}

#[derive(Debug, Default)]
struct InstallReport {
    rows: Vec<ActionRow>,
}

impl InstallReport {
    fn error_count(&self) -> usize {
        self.rows
            .iter()
            .filter(|row| matches!(row.action, Action::Error(_)))
            .count()
    }

    fn all_skipped(&self) -> bool {
        !self.rows.is_empty()
            && self
                .rows
                .iter()
                .all(|row| row.action == Action::SkippedMissingConfig)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusState {
    Installed,
    NotInstalled,
    Outdated,
    Conflict,
}

#[derive(Debug)]
struct StatusRow {
    agent: String,
    skill: String,
    state: StatusState,
}

pub(crate) fn run(args: &[OsString]) -> CommandOutput {
    let command = match parse_command(args) {
        Ok(command) => command,
        Err(message) => return usage_error(message),
    };
    if matches!(command, SkillsCommand::Help) {
        return CommandOutput::success(usage());
    }
    let context = match real_context() {
        Ok(context) => context,
        Err(detail) => return failure_output(&detail, i32::from(EXIT_CONFIG)),
    };
    run_with_context(command, &context)
}

fn run_with_context(command: SkillsCommand, context: &RuntimeContext) -> CommandOutput {
    let display_locale = env_setup_display_locale();
    run_with_context_and_display_locale(command, context, display_locale.as_deref())
}

fn run_with_context_and_display_locale(
    command: SkillsCommand,
    context: &RuntimeContext,
    setup_display_locale: Option<&str>,
) -> CommandOutput {
    match execute(command, context, setup_display_locale) {
        Ok(output) => output,
        Err(detail) => failure_output_with_locale(&detail, 1, setup_display_locale),
    }
}

fn execute(
    command: SkillsCommand,
    context: &RuntimeContext,
    setup_display_locale: Option<&str>,
) -> Result<CommandOutput, MessageDetail> {
    match command {
        SkillsCommand::Install(args) => {
            if let Some(project) = args.project {
                let target = resolve_project_target(&project, &context.cwd, &context.home);
                let report = install_project(&context.project_root, &target, args.agent)?;
                Ok(report_output_with_options(
                    report,
                    "install",
                    Some(&target),
                    setup_display_locale,
                ))
            } else {
                let skill_dir = resolve_user_skill(&context.project_root)?;
                let report = install_user(&skill_dir, &context.home, args.agent);
                Ok(report_output_with_options(
                    report,
                    "install",
                    None,
                    setup_display_locale,
                ))
            }
        }
        SkillsCommand::Uninstall(args) => {
            if let Some(project) = args.project {
                let target = resolve_project_target(&project, &context.cwd, &context.home);
                let report = uninstall_project(&context.project_root, &target, args.agent)?;
                Ok(report_output_with_options(
                    report,
                    "uninstall",
                    Some(&target),
                    setup_display_locale,
                ))
            } else {
                let skill_dir = resolve_user_skill(&context.project_root)?;
                let report = uninstall_user(&skill_dir, &context.home, args.agent);
                Ok(report_output_with_options(
                    report,
                    "uninstall",
                    None,
                    setup_display_locale,
                ))
            }
        }
        SkillsCommand::List(args) => {
            let rows = if let Some(project) = args.project {
                let target = resolve_project_target(&project, &context.cwd, &context.home);
                list_project_status(&context.project_root, &target)?
            } else {
                let skill_dir = resolve_user_skill(&context.project_root)?;
                list_user_status(&skill_dir, &context.home)
            };
            Ok(CommandOutput::success(status_output(&rows)))
        }
        SkillsCommand::Help => Ok(CommandOutput::success(usage())),
    }
}

fn real_context() -> Result<RuntimeContext, MessageDetail> {
    let home = solstone_core_user_skill::resolve_user_skill_home()
        .ok_or_else(|| MessageDetail::message("journal.cli.sol.skills.home.missing", []))?;
    let cwd = std::env::current_dir().map_err(|error| {
        MessageDetail::message("journal.cli.sol.skills.cwd.failed", [("error", &error)])
    })?;
    let root = resolve_project_root().map_err(|error| {
        error
            .message_detail()
            .context("journal.cli.sol.skills.payload.failed")
    })?;
    let project_root = canonicalize_project_root_for_skills(root);
    Ok(RuntimeContext {
        home,
        cwd,
        project_root,
    })
}

fn canonicalize_project_root_for_skills(root: PathBuf) -> PathBuf {
    fs::canonicalize(&root).unwrap_or(root)
}

fn parse_command(args: &[OsString]) -> Result<SkillsCommand, String> {
    let Some((command, rest)) = args.split_first() else {
        return Err(text("journal.cli.sol.skills.subcommand.missing"));
    };
    if command == OsStr::new("-h") || command == OsStr::new("--help") {
        return Ok(SkillsCommand::Help);
    }
    if command == OsStr::new("install") {
        return parse_install_args(rest).map(SkillsCommand::Install);
    }
    if command == OsStr::new("uninstall") {
        return parse_install_args(rest).map(SkillsCommand::Uninstall);
    }
    if command == OsStr::new("list") {
        return parse_list_args(rest).map(SkillsCommand::List);
    }
    Err(display(
        "journal.cli.sol.skills.subcommand.invalid",
        [("command_name", &(command.to_string_lossy()))],
    ))
}

fn parse_install_args(args: &[OsString]) -> Result<InstallArgs, String> {
    let mut agent = AgentSelection::All;
    let mut project = None;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == OsStr::new("--agent") {
            index += 1;
            let Some(value) = args.get(index) else {
                return Err(text("journal.cli.sol.skills.agent.required"));
            };
            agent = AgentSelection::parse(value)?;
        } else if let Some(value) = flag_value(arg, "--agent=") {
            agent = AgentSelection::parse(OsStr::new(value))?;
        } else if arg == OsStr::new("--project") {
            if let Some(next) = args.get(index + 1)
                && !next.to_string_lossy().starts_with('-')
            {
                project = Some(next.clone());
                index += 1;
            } else {
                project = Some(OsString::new());
            }
        } else if let Some(value) = flag_value(arg, "--project=") {
            project = Some(OsString::from(value));
        } else {
            return Err(display(
                "journal.cli.sol.skills.argument.invalid",
                [("argument", &(arg.to_string_lossy()))],
            ));
        }
        index += 1;
    }
    Ok(InstallArgs { agent, project })
}

fn parse_list_args(args: &[OsString]) -> Result<ListArgs, String> {
    let mut project = None;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == OsStr::new("--project") {
            if let Some(next) = args.get(index + 1)
                && !next.to_string_lossy().starts_with('-')
            {
                project = Some(next.clone());
                index += 1;
            } else {
                project = Some(OsString::new());
            }
        } else if let Some(value) = flag_value(arg, "--project=") {
            project = Some(OsString::from(value));
        } else {
            return Err(display(
                "journal.cli.sol.skills.argument.invalid",
                [("argument", &(arg.to_string_lossy()))],
            ));
        }
        index += 1;
    }
    Ok(ListArgs { project })
}

fn flag_value<'a>(arg: &'a OsStr, prefix: &str) -> Option<&'a str> {
    arg.to_str()?.strip_prefix(prefix)
}

fn usage_error(message: String) -> CommandOutput {
    CommandOutput {
        stdout: String::new(),
        stderr: format!("{}{message}\n", usage()),
        exit: EXIT_ARGPARSE_USAGE,
    }
}

fn resolve_project_target(value: &OsStr, cwd: &Path, home: &Path) -> PathBuf {
    if value.is_empty() {
        return resolve_non_strict(cwd, cwd, home);
    }
    resolve_non_strict(&expand_user(value, home), cwd, home)
}

fn expand_user(value: &OsStr, home: &Path) -> PathBuf {
    let text = value.to_string_lossy();
    if text == "~" {
        return home.to_path_buf();
    }
    if let Some(rest) = text.strip_prefix("~/") {
        return home.join(rest);
    }
    PathBuf::from(value)
}

fn resolve_non_strict(path: &Path, cwd: &Path, _home: &Path) -> PathBuf {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    let mut cursor = absolute.clone();
    let mut missing = Vec::new();
    while !cursor.exists() {
        let Some(name) = cursor.file_name().map(OsString::from) else {
            break;
        };
        missing.push(name);
        let Some(parent) = cursor.parent() else {
            break;
        };
        cursor = parent.to_path_buf();
    }
    let mut resolved = fs::canonicalize(&cursor).unwrap_or(cursor);
    for name in missing.iter().rev() {
        resolved.push(name);
    }
    resolved
}

fn resolve_user_skill(project_root: &Path) -> Result<PathBuf, MessageDetail> {
    let skill_dir = project_root
        .join("solstone")
        .join("talent")
        .join(USER_SKILL_NAME);
    let skill_file = skill_dir.join("SKILL.md");
    if !skill_file.is_file() {
        return Err(MessageDetail::message(
            "journal.cli.sol.skills.payload.umbrella",
            [("path", &(skill_file.display()))],
        ));
    }
    Ok(skill_dir)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RetiredSkillMatch {
    Absent,
    Match,
    Mismatch,
}

fn retired_sol_user_skill_files() -> &'static BTreeMap<String, String> {
    static FILES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    FILES.get_or_init(|| {
        let fixture: serde_json::Value = serde_json::from_str(RETIRED_SOL_USER_SKILL_JSON)
            .expect("retired sol user skill fixture must be valid JSON");
        fixture["files"]
            .as_array()
            .expect("retired sol user skill fixture files must be an array")
            .iter()
            .map(|entry| {
                (
                    entry["path"]
                        .as_str()
                        .expect("retired skill file path")
                        .to_owned(),
                    entry["sha256"]
                        .as_str()
                        .expect("retired skill file sha256")
                        .to_owned(),
                )
            })
            .collect()
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn resolve_one_symlink_hop(path: &Path) -> PathBuf {
    match fs::read_link(path) {
        Ok(target) if target.is_absolute() => target,
        Ok(target) => path.parent().unwrap_or_else(|| Path::new(".")).join(target),
        Err(_) => path.to_path_buf(),
    }
}

fn matches_retired_sol_user_skill(path: &Path) -> RetiredSkillMatch {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return RetiredSkillMatch::Absent,
        Err(_) => return RetiredSkillMatch::Mismatch,
        Ok(_) => {}
    }
    let resolved = resolve_one_symlink_hop(path);
    let Ok(files) = collect_file_rel_paths(&resolved) else {
        return RetiredSkillMatch::Mismatch;
    };
    let expected = retired_sol_user_skill_files();
    if files.len() != expected.len() {
        return RetiredSkillMatch::Mismatch;
    }
    for rel in files {
        let Some(expected_hash) = expected.get(&rel.to_string_lossy().replace('\\', "/")) else {
            return RetiredSkillMatch::Mismatch;
        };
        let Ok(bytes) = fs::read(resolved.join(&rel)) else {
            return RetiredSkillMatch::Mismatch;
        };
        if sha256_hex(&bytes) != *expected_hash {
            return RetiredSkillMatch::Mismatch;
        }
    }
    RetiredSkillMatch::Match
}

fn cleanup_retired_sol_user_skill(skills_root: &Path, agent: &str, report: &mut InstallReport) {
    let leftover = skills_root.join(RETIRED_USER_SKILL_NAME);
    match matches_retired_sol_user_skill(&leftover) {
        RetiredSkillMatch::Absent => {}
        RetiredSkillMatch::Match => {
            let metadata = fs::symlink_metadata(&leftover);
            let removed = match metadata {
                Ok(metadata) if metadata.file_type().is_dir() => fs::remove_dir_all(&leftover),
                Ok(_) => fs::remove_file(&leftover),
                Err(error) => Err(error),
            };
            match removed {
                Ok(()) => report.rows.push(ActionRow {
                    agent: agent.to_string(),
                    skill: RETIRED_USER_SKILL_NAME.to_string(),
                    action: Action::RemovedRetired,
                    path: leftover,
                }),
                Err(error) => {
                    append_error(
                        &mut report.rows,
                        agent,
                        RETIRED_USER_SKILL_NAME,
                        &leftover,
                        error,
                    );
                }
            }
        }
        RetiredSkillMatch::Mismatch => report.rows.push(ActionRow {
            agent: agent.to_string(),
            skill: RETIRED_USER_SKILL_NAME.to_string(),
            action: Action::WarningRetired,
            path: leftover,
        }),
    }
}

fn install_user(skill_dir: &Path, home: &Path, selection: AgentSelection) -> InstallReport {
    let (selected, default_all) = selection.user_agents();
    let mut report = InstallReport::default();

    let guard = match solstone_core_user_skill::selected_journal_for_install_detailed(home)
        .and_then(|j| solstone_core_user_skill::guard_user_skill_mutation_detailed(home, &j))
    {
        Ok(guard) => guard,
        Err(err) => {
            for spec in selected {
                let target = home.join(spec.skills_dir).join(USER_SKILL_NAME);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Error(err.clone()),
                    path: target,
                });
            }
            return report;
        }
    };

    let mut installed_agents: Vec<&'static str> = Vec::new();
    for spec in selected {
        let config_root = home.join(spec.parent_dir);
        match fs::symlink_metadata(&config_root) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                if default_all && spec.silent_when_default_all {
                    continue;
                }
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: String::new(),
                    action: Action::SkippedMissingConfig,

                    path: config_root,
                });
                continue;
            }
            Err(e) => {
                let error_path = home.join(spec.skills_dir);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: String::new(),
                    action: Action::Error(e.to_string().into()),
                    path: error_path,
                });
                continue;
            }
            Ok(_) => {}
        }

        match fs::metadata(&config_root) {
            Ok(meta) if meta.is_dir() => {
                // Directory root (including symlink pointing to directory)
            }
            Ok(_) => {
                let error_path = home.join(spec.skills_dir);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: String::new(),
                    action: Action::Error(MessageDetail::message(
                        "journal.cli.sol.skills.config.not.directory",
                        [("path", &(config_root.display()))],
                    )),
                    path: error_path,
                });
                continue;
            }
            Err(e) => {
                let error_path = home.join(spec.skills_dir);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: String::new(),
                    action: Action::Error(e.to_string().into()),
                    path: error_path,
                });
                continue;
            }
        }

        let skills_root = home.join(spec.skills_dir);
        let retired_path = skills_root.join(RETIRED_USER_SKILL_NAME);
        let target = skills_root.join(USER_SKILL_NAME);

        if let Err(e) = guard.allows_detailed(&retired_path) {
            report.rows.push(ActionRow {
                agent: spec.name.to_string(),
                skill: RETIRED_USER_SKILL_NAME.to_string(),
                action: Action::Error(e),
                path: retired_path,
            });
            continue;
        }

        if let Err(e) = guard.allows_detailed(&target) {
            report.rows.push(ActionRow {
                agent: spec.name.to_string(),
                skill: USER_SKILL_NAME.to_string(),
                action: Action::Error(e),
                path: target,
            });
            continue;
        }

        cleanup_retired_sol_user_skill(&skills_root, spec.name, &mut report);

        let sync_res = guard.sync_detailed(
            skill_dir,
            &target,
            solstone_core_user_skill::UserSkillMode::Install,
            cli_locale(),
        );
        match sync_res {
            solstone_core_user_skill::UserSkillSync::Installed => {
                installed_agents.push(spec.name);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Installed,
                    path: target,
                });
            }
            solstone_core_user_skill::UserSkillSync::Replaced => {
                installed_agents.push(spec.name);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Replaced,
                    path: target,
                });
            }
            solstone_core_user_skill::UserSkillSync::Unchanged => {
                installed_agents.push(spec.name);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Noop,
                    path: target,
                });
            }
            solstone_core_user_skill::UserSkillSync::Failed(msg) => {
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Error(msg),
                    path: target,
                });
            }
            solstone_core_user_skill::UserSkillSync::Preserved => {
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Error(MessageDetail::message(
                        "journal.cli.sol.skills.target.preserved",
                        [],
                    )),
                    path: target,
                });
            }
            solstone_core_user_skill::UserSkillSync::Ineligible => {
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Error(MessageDetail::message(
                        "journal.cli.sol.skills.target.ineligible",
                        [],
                    )),
                    path: target,
                });
            }
        }
    }
    if !installed_agents.is_empty()
        && let Err(error) =
            solstone_core_user_skill::record_user_skills_installed(&guard, home, &installed_agents)
    {
        for agent in installed_agents {
            report.rows.push(ActionRow {
                agent: agent.to_string(),
                skill: USER_SKILL_NAME.to_string(),
                action: Action::Error(error.to_string().into()),
                path: solstone_core_user_skill::user_skills_state_path(home),
            });
        }
    }
    report
}

fn uninstall_user(skill_dir: &Path, home: &Path, selection: AgentSelection) -> InstallReport {
    let (selected, default_all) = selection.user_agents();
    let mut report = InstallReport::default();

    let guard = match solstone_core_user_skill::selected_journal_for_install_detailed(home)
        .and_then(|j| solstone_core_user_skill::guard_user_skill_mutation_detailed(home, &j))
    {
        Ok(guard) => guard,
        Err(err) => {
            for spec in selected {
                let target = home.join(spec.skills_dir).join(USER_SKILL_NAME);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Error(err.clone()),
                    path: target,
                });
            }
            return report;
        }
    };

    let mut opted_out_agents: Vec<&'static str> = Vec::new();
    for spec in selected {
        let skills_root = home.join(spec.skills_dir);
        let retired_path = skills_root.join(RETIRED_USER_SKILL_NAME);
        if guard.allows_detailed(&retired_path).is_ok() {
            cleanup_retired_sol_user_skill(&skills_root, spec.name, &mut report);
        }
        let parent = home.join(spec.parent_dir);
        if !parent.exists() {
            if default_all && spec.silent_when_default_all {
                continue;
            }
            report.rows.push(ActionRow {
                agent: spec.name.to_string(),
                skill: String::new(),
                action: Action::SkippedMissingConfig,
                path: parent,
            });
            continue;
        }
        let target = skills_root.join(
            skill_dir
                .file_name()
                .unwrap_or_else(|| OsStr::new(USER_SKILL_NAME)),
        );
        if let Err(e) = guard.allows_detailed(&target) {
            report.rows.push(ActionRow {
                agent: spec.name.to_string(),
                skill: USER_SKILL_NAME.to_string(),
                action: Action::Error(e),
                path: target,
            });
            continue;
        }
        match fs::symlink_metadata(&target) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                opted_out_agents.push(spec.name);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::SkippedNothing,
                    path: target,
                });
            }
            Err(error) => {
                append_error(&mut report.rows, spec.name, USER_SKILL_NAME, &target, error)
            }
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() => {
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Error(MessageDetail::message(
                        "journal.cli.sol.skills.remove.directory",
                        [],
                    )),
                    path: target,
                });
            }
            Ok(_) => {
                if let Err(error) = fs::remove_dir_all(&target) {
                    append_error(&mut report.rows, spec.name, USER_SKILL_NAME, &target, error);
                    continue;
                }
                opted_out_agents.push(spec.name);
                report.rows.push(ActionRow {
                    agent: spec.name.to_string(),
                    skill: USER_SKILL_NAME.to_string(),
                    action: Action::Removed,
                    path: target,
                });
            }
        }
    }
    if !opted_out_agents.is_empty()
        && let Err(error) = solstone_core_user_skill::record_user_skills_uninstalled(
            &guard,
            home,
            &opted_out_agents,
        )
    {
        for agent in opted_out_agents {
            report.rows.push(ActionRow {
                agent: agent.to_string(),
                skill: USER_SKILL_NAME.to_string(),
                action: Action::Error(error.to_string().into()),
                path: solstone_core_user_skill::user_skills_state_path(home),
            });
        }
    }
    report
}

fn project_targets(
    target: &Path,
    selection: AgentSelection,
) -> Result<Vec<(&'static str, PathBuf)>, MessageDetail> {
    match selection {
        AgentSelection::All => Ok(vec![
            ("claude", target.join(PROJECT_CLAUDE_SKILLS_REL)),
            (PROJECT_MULTI_AGENT, target.join(PROJECT_AGENTS_SKILLS_REL)),
        ]),
        AgentSelection::One(Agent::Claude) => {
            Ok(vec![("claude", target.join(PROJECT_CLAUDE_SKILLS_REL))])
        }
        AgentSelection::One(Agent::Agents) => Ok(vec![(
            PROJECT_MULTI_AGENT,
            target.join(PROJECT_AGENTS_SKILLS_REL),
        )]),
        AgentSelection::One(agent) => Err(MessageDetail::message(
            "journal.cli.sol.skills.project.agent.v2",
            [("agent", &(agent.spec().name))],
        )),
    }
}

fn project_skill_error(path: PathBuf) -> MessageDetail {
    MessageDetail::message(
        "journal.cli.sol.skills.payload.project",
        [("path", &(path.display()))],
    )
}

fn install_project(
    project_root: &Path,
    target: &Path,
    selection: AgentSelection,
) -> Result<InstallReport, MessageDetail> {
    let sources = solstone_core_skill_state::discover_project_sources_checked(project_root)
        .map_err(project_skill_error)?;
    let source_names = sources
        .iter()
        .filter_map(|source| source.file_name().map(OsString::from))
        .collect::<Vec<_>>();
    let mut report = InstallReport::default();
    for (agent, link_parent) in project_targets(target, selection)? {
        if let Err(error) = fs::create_dir_all(&link_parent) {
            append_error(&mut report.rows, agent, "", &link_parent, error);
            continue;
        }
        for source in &sources {
            install_project_source(agent, project_root, source, &link_parent, &mut report);
        }
        remove_stale_project_links(agent, &link_parent, &source_names, &mut report);
    }
    Ok(report)
}

fn install_project_source(
    agent: &str,
    project_root: &Path,
    source: &Path,
    link_parent: &Path,
    report: &mut InstallReport,
) {
    use solstone_core_skill_state::ProjectRouterEntry;

    let name = source
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or_default();
    let link = link_parent.join(name);
    let classified = match solstone_core_skill_state::classify_project_router_entry(
        project_root,
        link_parent,
        name,
    ) {
        Ok(classified) => classified,
        Err(error) => {
            append_error(&mut report.rows, agent, name, &link, error);
            return;
        }
    };
    match classified.entry {
        ProjectRouterEntry::CurrentLink => report.rows.push(ActionRow {
            agent: agent.to_string(),
            skill: name.to_string(),
            action: Action::Noop,
            path: classified.link,
        }),
        ProjectRouterEntry::OwnedOutdatedLink { .. } => {
            if let Err(error) =
                replace_symlink(Path::new(&classified.expected_target), &classified.link)
            {
                append_error(&mut report.rows, agent, name, &classified.link, error);
                return;
            }
            report.rows.push(ActionRow {
                agent: agent.to_string(),
                skill: name.to_string(),
                action: Action::Replaced,
                path: classified.link,
            });
        }
        ProjectRouterEntry::ForeignLink { .. } => report.rows.push(ActionRow {
            agent: agent.to_string(),
            skill: name.to_string(),
            action: Action::WarningConflict,
            path: classified.link,
        }),
        ProjectRouterEntry::NonSymlink => report.rows.push(ActionRow {
            agent: agent.to_string(),
            skill: name.to_string(),
            action: Action::WarningExisting,
            path: classified.link,
        }),
        ProjectRouterEntry::Missing => {
            if let Err(error) =
                create_symlink(Path::new(&classified.expected_target), &classified.link)
            {
                append_error(&mut report.rows, agent, name, &classified.link, error);
                return;
            }
            report.rows.push(ActionRow {
                agent: agent.to_string(),
                skill: name.to_string(),
                action: Action::Installed,
                path: classified.link,
            });
        }
    }
}

fn remove_stale_project_links(
    agent: &str,
    link_parent: &Path,
    source_names: &[OsString],
    report: &mut InstallReport,
) {
    if !link_parent.is_dir() {
        return;
    }
    let mut links = match sorted_entries(link_parent) {
        Ok(entries) => entries,
        Err(error) => {
            append_error(&mut report.rows, agent, "", link_parent, error);
            return;
        }
    };
    for link in links.drain(..) {
        let name_os = link.file_name().map(OsString::from).unwrap_or_default();
        if source_names.contains(&name_os) {
            continue;
        }
        let name = name_os.to_string_lossy().to_string();
        match fs::symlink_metadata(&link) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                match solstone_core_skill_state::is_retired_project_skill_link(&link)
                    .and_then(|retired| retired.then(|| fs::remove_file(&link)).transpose())
                {
                    Ok(Some(())) => {}
                    Ok(None) => continue,
                    Err(error) => {
                        append_error(&mut report.rows, agent, &name, &link, error);
                        continue;
                    }
                }
                report.rows.push(ActionRow {
                    agent: agent.to_string(),
                    skill: name,
                    action: Action::RemovedStale,
                    path: link,
                });
            }
            Ok(_) => report.rows.push(ActionRow {
                agent: agent.to_string(),
                skill: name,
                action: Action::WarningStale,
                path: link,
            }),
            Err(error) => append_error(&mut report.rows, agent, &name, &link, error),
        }
    }
}

fn uninstall_project(
    project_root: &Path,
    target: &Path,
    selection: AgentSelection,
) -> Result<InstallReport, MessageDetail> {
    use solstone_core_skill_state::ProjectRouterEntry;

    let sources = solstone_core_skill_state::discover_project_sources_checked(project_root)
        .map_err(project_skill_error)?;
    let mut report = InstallReport::default();
    for (agent, link_parent) in project_targets(target, selection)? {
        for source in &sources {
            let name = source
                .file_name()
                .and_then(OsStr::to_str)
                .unwrap_or_default();
            let link = link_parent.join(name);
            let classified = match solstone_core_skill_state::classify_project_router_entry(
                project_root,
                &link_parent,
                name,
            ) {
                Ok(classified) => classified,
                Err(error) => {
                    append_error(&mut report.rows, agent, name, &link, error);
                    continue;
                }
            };
            match classified.entry {
                ProjectRouterEntry::Missing => report.rows.push(ActionRow {
                    agent: agent.to_string(),
                    skill: name.to_string(),
                    action: Action::SkippedNothing,
                    path: classified.link,
                }),
                ProjectRouterEntry::NonSymlink => report.rows.push(ActionRow {
                    agent: agent.to_string(),
                    skill: name.to_string(),
                    action: Action::Error(MessageDetail::message(
                        "journal.cli.sol.skills.remove.symlink",
                        [],
                    )),
                    path: classified.link,
                }),
                ProjectRouterEntry::ForeignLink { .. } => report.rows.push(ActionRow {
                    agent: agent.to_string(),
                    skill: name.to_string(),
                    action: Action::WarningUninstallConflict,
                    path: classified.link,
                }),
                ProjectRouterEntry::CurrentLink | ProjectRouterEntry::OwnedOutdatedLink { .. } => {
                    if let Err(error) = fs::remove_file(&classified.link) {
                        append_error(&mut report.rows, agent, name, &classified.link, error);
                        continue;
                    }
                    report.rows.push(ActionRow {
                        agent: agent.to_string(),
                        skill: name.to_string(),
                        action: Action::Removed,
                        path: classified.link,
                    });
                }
            }
        }
    }
    Ok(report)
}

fn list_user_status(skill_dir: &Path, home: &Path) -> Vec<StatusRow> {
    USER_AGENT_ORDER
        .into_iter()
        .map(|agent| {
            let spec = agent.spec();
            let target = home.join(spec.skills_dir).join(
                skill_dir
                    .file_name()
                    .unwrap_or_else(|| OsStr::new(USER_SKILL_NAME)),
            );
            let state = if target.join("SKILL.md").is_file() {
                StatusState::Installed
            } else {
                StatusState::NotInstalled
            };
            StatusRow {
                agent: spec.name.to_string(),
                skill: USER_SKILL_NAME.to_string(),
                state,
            }
        })
        .collect()
}

fn list_project_status(
    project_root: &Path,
    target: &Path,
) -> Result<Vec<StatusRow>, MessageDetail> {
    use solstone_core_skill_state::RouterSkillLinkState;

    let mut rows = Vec::new();
    for (agent, link_parent) in project_targets(target, AgentSelection::All)? {
        for link in solstone_core_skill_state::inspect_router_skill_links_checked(
            project_root,
            &link_parent,
        )
        .map_err(project_skill_error)?
        {
            let state = match link.state {
                RouterSkillLinkState::Installed => StatusState::Installed,
                RouterSkillLinkState::Outdated => StatusState::Outdated,
                RouterSkillLinkState::Missing => StatusState::NotInstalled,
                RouterSkillLinkState::Foreign => StatusState::Conflict,
            };
            rows.push(StatusRow {
                agent: agent.to_string(),
                skill: link.name,
                state,
            });
        }
    }
    Ok(rows)
}

fn env_setup_display_locale() -> Option<String> {
    std::env::var(solstone_core_skill_state::setup_failure::DISPLAY_LOCALE_ENV).ok()
}

fn setup_failure_receipt(detail: &MessageDetail, display_locale: Option<&str>) -> Option<String> {
    use solstone_core_skill_state::setup_failure::encode;
    let locale = display_locale?;
    if locale.is_empty() || locale == ENGLISH || cli_locale() != ENGLISH {
        return None;
    }
    Some(encode(
        detail.to_string(),
        locale.to_owned(),
        detail.render(locale),
    ))
}

fn setup_warning_receipt(
    conflict_paths: &[PathBuf],
    project: &Path,
    display_locale: Option<&str>,
) -> Option<String> {
    use solstone_core_cli_copy::display_for;
    use solstone_core_skill_state::setup_failure::{SetupSkillWarning, encode_warning};

    let locale = display_locale?;
    if locale.is_empty() || cli_locale() != ENGLISH || conflict_paths.is_empty() {
        return None;
    }
    let paths = conflict_paths
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let command = solstone_core_skill_state::project_install_command(project);
    let source_message = display_for(
        ENGLISH,
        "journal.cli.sol.skills.setup.warning.message",
        [("paths", &paths)],
    );
    let source_fix_hint = display_for(
        ENGLISH,
        "journal.cli.sol.skills.setup.warning.fix",
        [("paths", &paths), ("command", &command)],
    );
    let display_message = display_for(
        locale,
        "journal.cli.sol.skills.setup.warning.message",
        [("paths", &paths)],
    );
    let display_fix_hint = display_for(
        locale,
        "journal.cli.sol.skills.setup.warning.fix",
        [("paths", &paths), ("command", &command)],
    );
    Some(encode_warning(&SetupSkillWarning {
        skills_warning_v1: source_message,
        fix_hint: source_fix_hint,
        locale: locale.to_owned(),
        display_message,
        display_fix_hint,
    }))
}

fn failure_output(detail: &MessageDetail, exit: i32) -> CommandOutput {
    let display_locale = env_setup_display_locale();
    failure_output_with_locale(detail, exit, display_locale.as_deref())
}

fn failure_output_with_locale(
    detail: &MessageDetail,
    exit: i32,
    display_locale: Option<&str>,
) -> CommandOutput {
    CommandOutput {
        stdout: setup_failure_receipt(detail, display_locale).unwrap_or_default(),
        stderr: format!("{}\n", detail.render(cli_locale())),
        exit,
    }
}

fn report_output_with_options(
    report: InstallReport,
    operation: &str,
    project_target: Option<&Path>,
    setup_display_locale: Option<&str>,
) -> CommandOutput {
    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut warnings = Vec::new();
    let mut setup_receipt = None;
    let mut project_conflict_paths = Vec::new();
    let retry_command = project_target
        .map(solstone_core_skill_state::project_install_command)
        .unwrap_or_else(|| "solstone skills install --project .".to_owned());
    for row in &report.rows {
        let line = match &row.action {
            Action::Noop => continue,
            Action::Error(detail) => {
                let line = detail.clone().context_with(
                    "journal.cli.sol.skills.operation.error",
                    [("operation", &operation), ("path", &row.path.display())],
                );
                if stderr.is_empty() {
                    setup_receipt = setup_failure_receipt(&line, setup_display_locale);
                }
                writeln!(stderr, "{}", line.render(cli_locale())).unwrap();
                continue;
            }
            Action::SkippedMissingConfig => display(
                "journal.cli.sol.skills.skip.config",
                [("agent", &(row.agent)), ("path", &(row.path.display()))],
            ),
            Action::SkippedNothing => display(
                "journal.cli.sol.skills.skip.absent",
                [("agent", &(row.agent)), ("skill", &(row.skill))],
            ),
            Action::RemovedRetired => display(
                "journal.cli.sol.skills.remove.retired",
                [
                    ("agent", &(row.agent)),
                    ("skill", &(row.skill)),
                    ("path", &(row.path.display())),
                ],
            ),
            Action::RemovedStale => display(
                "journal.cli.sol.skills.remove.stale",
                [
                    ("agent", &(row.agent)),
                    ("skill", &(row.skill)),
                    ("path", &(row.path.display())),
                ],
            ),
            Action::Removed => display(
                "journal.cli.sol.skills.remove.done",
                [
                    ("agent", &(row.agent)),
                    ("skill", &(row.skill)),
                    ("path", &(row.path.display())),
                ],
            ),
            Action::Installed => display(
                "journal.cli.sol.skills.install.done",
                [
                    ("agent", &(row.agent)),
                    ("skill", &(row.skill)),
                    ("path", &(row.path.display())),
                ],
            ),
            Action::Replaced => display(
                "journal.cli.sol.skills.replace.done",
                [
                    ("agent", &(row.agent)),
                    ("skill", &(row.skill)),
                    ("path", &(row.path.display())),
                ],
            ),
            Action::WarningRetired => {
                warnings.push(display(
                    "journal.cli.sol.skills.warning.retired",
                    [
                        ("agent", &(row.agent)),
                        ("skill", &(row.skill)),
                        ("path", &(row.path.display())),
                    ],
                ));
                continue;
            }
            Action::WarningExisting => {
                if project_target.is_some() && operation == "install" {
                    project_conflict_paths.push(row.path.clone());
                }
                warnings.push(display(
                    "journal.cli.sol.skills.warning.existing",
                    [
                        ("agent", &(row.agent)),
                        ("skill", &(row.skill)),
                        ("path", &(row.path.display())),
                    ],
                ));
                continue;
            }
            Action::WarningConflict => {
                if project_target.is_some() && operation == "install" {
                    project_conflict_paths.push(row.path.clone());
                }
                warnings.push(display(
                    "journal.cli.sol.skills.warning.conflict",
                    [
                        ("agent", &(row.agent)),
                        ("skill", &(row.skill)),
                        ("path", &(row.path.display())),
                        ("command", &retry_command),
                    ],
                ));
                continue;
            }
            Action::WarningUninstallConflict => {
                warnings.push(display(
                    "journal.cli.sol.skills.warning.uninstall.conflict",
                    [
                        ("agent", &(row.agent)),
                        ("skill", &(row.skill)),
                        ("path", &(row.path.display())),
                    ],
                ));
                continue;
            }
            Action::WarningStale => {
                warnings.push(display(
                    "journal.cli.sol.skills.warning.stale",
                    [
                        ("agent", &(row.agent)),
                        ("skill", &(row.skill)),
                        ("path", &(row.path.display())),
                    ],
                ));
                continue;
            }
        };
        writeln!(stdout, "{line}").unwrap();
    }
    if !warnings.is_empty() {
        writeln!(stdout, "{}", text("journal.cli.sol.skills.warnings")).unwrap();
        for line in warnings {
            writeln!(stdout, "{line}").unwrap();
        }
    }
    if report.all_skipped() {
        writeln!(stdout, "{}", text("journal.cli.sol.skills.skip.all")).unwrap();
    }
    if report.error_count() == 0
        && operation == "install"
        && let Some(project) = project_target
        && !project_conflict_paths.is_empty()
    {
        setup_receipt =
            setup_warning_receipt(&project_conflict_paths, project, setup_display_locale);
    }
    CommandOutput {
        stdout: setup_receipt.unwrap_or(stdout),
        stderr,
        exit: if report.error_count() > 0 { 1 } else { 0 },
    }
}

fn status_output(rows: &[StatusRow]) -> String {
    let mut output = format!("{}\n", text("journal.cli.sol.skills.status.header"));
    for row in rows {
        let agent = format!("{:<10}", row.agent);
        let skill = format!("{:<20}", row.skill);
        let key = match row.state {
            StatusState::Installed => "journal.cli.sol.skills.status.installed",
            StatusState::NotInstalled => "journal.cli.sol.skills.status.absent",
            StatusState::Outdated => "journal.cli.sol.skills.status.outdated",
            StatusState::Conflict => "journal.cli.sol.skills.status.conflict",
        };
        let line = display(key, [("agent", &(agent)), ("skill", &(skill))]);
        writeln!(output, "{line}").unwrap();
    }
    output
}

fn append_error(
    rows: &mut Vec<ActionRow>,
    agent: &str,
    skill: &str,
    path: &Path,
    error: io::Error,
) {
    rows.push(ActionRow {
        agent: agent.to_string(),
        skill: skill.to_string(),
        action: Action::Error(error.to_string().into()),
        path: path.to_path_buf(),
    });
}

fn collect_file_rel_paths(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut output = Vec::new();
    collect_file_rel_paths_inner(root, root, &mut output)?;
    output.sort();
    Ok(output)
}

fn collect_file_rel_paths_inner(
    root: &Path,
    dir: &Path,
    output: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in sorted_entries(dir)? {
        let metadata = fs::symlink_metadata(&entry)?;
        if metadata.file_type().is_dir() {
            collect_file_rel_paths_inner(root, &entry, output)?;
            continue;
        }
        if fs::metadata(&entry).is_ok_and(|metadata| metadata.is_file()) {
            output.push(entry.strip_prefix(root).unwrap_or(&entry).to_path_buf());
        }
    }
    Ok(())
}

fn sorted_entries(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}

/// Make the new link beside the old one, then rename it into place, so a
/// failure at either step leaves the old one where it was.
fn replace_symlink(target: &Path, link: &Path) -> io::Result<()> {
    tempfile::Builder::new()
        .prefix(".solstone-link-")
        .make_in(link.parent().unwrap_or(Path::new("")), |staged| {
            create_symlink(target, staged)
        })?
        .into_temp_path()
        .persist(link)
        .map_err(|error| error.error)
}

#[cfg(unix)]
fn create_symlink(target: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(not(unix))]
fn create_symlink(_target: &Path, _link: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        text("journal.cli.sol.skills.symlink.unsupported"),
    ))
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    #[cfg(unix)]
    use serde_json::Value;

    use super::*;

    fn unique_temp(name: &str) -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix(&format!("solstone-core-sol-skills-{name}-"))
            .tempdir()
            .expect("tempdir")
    }

    #[cfg(unix)]
    fn copy_tree_files_for_test(src_dir: &Path, dst_dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dst_dir)?;
        for entry in fs::read_dir(src_dir)? {
            let entry = entry?;
            let path = entry.path();
            let dest = dst_dir.join(entry.file_name());
            if path.is_dir() {
                copy_tree_files_for_test(&path, &dest)?;
            } else {
                fs::copy(&path, &dest)?;
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    fn fixture_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../core/fixtures/native-sol/skills-parity-v1/vectors.json")
    }

    /// The payload root of this checkout — the directory `sol skills install`
    /// resolves to at runtime, which is what these fixtures are standing in for.
    fn source_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .join(solstone_core_journal::CHECKOUT_PAYLOAD_ROOT)
            .canonicalize()
            .expect("source checkout payload root should canonicalize")
    }

    #[cfg(unix)]
    fn subst(text: &str, values: &BTreeMap<String, String>) -> String {
        let mut output = text.to_string();
        let mut replacements = values.iter().collect::<Vec<_>>();
        replacements.sort_by_key(|(token, _value)| std::cmp::Reverse(token.len()));
        for (token, value) in replacements {
            output = output.replace(token, value);
        }
        output
    }

    #[cfg(unix)]
    fn setup_vector(ops: &[Value], values: &BTreeMap<String, String>) {
        for op in ops {
            let kind = op["op"].as_str().expect("setup op should have kind");
            let path = PathBuf::from(subst(
                op["path"].as_str().expect("setup op should have path"),
                values,
            ));
            match kind {
                "mkdir" => fs::create_dir_all(&path).expect("mkdir setup"),
                "write_file" | "mutate_file" => {
                    let content = op["content_b64"]
                        .as_str()
                        .expect("write setup should have content");
                    let bytes = base64_decode(content);
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent).expect("write setup parent");
                    }
                    fs::write(&path, bytes).expect("write setup file");
                }
                "symlink" => {
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent).expect("symlink setup parent");
                    }
                    create_symlink(
                        Path::new(&subst(
                            op["target"].as_str().expect("symlink setup target"),
                            values,
                        )),
                        &path,
                    )
                    .expect("symlink setup");
                }
                "remove" => {
                    if path.is_symlink() || path.is_file() {
                        fs::remove_file(&path).expect("remove file setup");
                    } else if path.is_dir() {
                        fs::remove_dir_all(&path).expect("remove dir setup");
                    }
                }
                "copy_user_skill" => {
                    copy_tree_files_for_test(
                        &source_root().join("solstone/talent/solstone"),
                        &path,
                    )
                    .expect("copy user skill setup");
                }
                "project_links" => {
                    let agent = op.get("agent").and_then(Value::as_str).unwrap_or("all");
                    let project = path;
                    let link_parents = if agent == "claude" {
                        vec![project.join(PROJECT_CLAUDE_SKILLS_REL)]
                    } else {
                        vec![
                            project.join(PROJECT_CLAUDE_SKILLS_REL),
                            project.join(PROJECT_AGENTS_SKILLS_REL),
                        ]
                    };
                    for link_parent in link_parents {
                        fs::create_dir_all(&link_parent).expect("project link parent setup");
                        for name in ["journal", "solstone"] {
                            let source = source_root().join("solstone/talent").join(name);
                            let target = solstone_core_skill_state::expected_link_target(
                                &source,
                                &link_parent,
                            );
                            create_symlink(Path::new(&target), &link_parent.join(name))
                                .expect("project symlink setup");
                        }
                    }
                }
                other => panic!("unknown setup op {other}"),
            }
        }
    }

    #[cfg(unix)]
    fn base64_decode(input: &str) -> Vec<u8> {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut output = Vec::new();
        let mut buffer = 0_u32;
        let mut bits = 0_u8;
        for byte in input.bytes() {
            if byte == b'=' {
                break;
            }
            let value = TABLE
                .iter()
                .position(|candidate| *candidate == byte)
                .expect("fixture base64 should be valid") as u32;
            buffer = (buffer << 6) | value;
            bits += 6;
            while bits >= 8 {
                bits -= 8;
                output.push(((buffer >> bits) & 0xff) as u8);
            }
        }
        output
    }

    // The captured POSIX oracle creates symlinks and records Unix path spellings.
    #[cfg(unix)]
    #[test]
    fn skills_parity_vectors_match_native() {
        let text = fs::read_to_string(fixture_root()).expect("read skills parity vectors");
        let fixture: Value = serde_json::from_str(&text).expect("parse skills parity vectors");
        assert_eq!(fixture["schema"], "native-sol-skills-parity-v1");
        let vectors = fixture["vectors"]
            .as_array()
            .expect("vectors should be array");
        assert_eq!(vectors.len(), 31);

        for vector in vectors {
            let id = vector["id"].as_str().expect("vector id");
            let temp = unique_temp(id);
            let root = source_root();
            let fake_root = temp.path().join("fake-root");
            fs::create_dir_all(fake_root.join("solstone/talent")).expect("fake root setup");
            let mut values = BTreeMap::new();
            values.insert("${PROJECT_ROOT}".to_string(), root.display().to_string());
            values.insert(
                "${TEMP_ROOT}".to_string(),
                temp.path().display().to_string(),
            );
            values.insert("${FAKE_ROOT}".to_string(), fake_root.display().to_string());
            let home = PathBuf::from(subst(vector["home"].as_str().expect("home"), &values));
            let cwd = PathBuf::from(subst(vector["cwd"].as_str().expect("cwd"), &values));
            let project_root = PathBuf::from(subst(
                vector["project_root"].as_str().expect("project_root"),
                &values,
            ));
            fs::create_dir_all(&home).expect("create home");
            fs::create_dir_all(&cwd).expect("create cwd");
            values.insert("${HOME}".to_string(), home.display().to_string());
            values.insert("${CWD}".to_string(), cwd.display().to_string());
            let is_user_install = vector["mode"].as_str() == Some("user")
                && vector["argv"]
                    .as_array()
                    .and_then(|a| a.get(1))
                    .and_then(Value::as_str)
                    == Some("install");
            if is_user_install {
                for agent in [".claude", ".codex", ".gemini"] {
                    let _ = fs::create_dir_all(home.join(agent));
                }
            }
            setup_vector(
                vector["setup"].as_array().expect("setup should be array"),
                &values,
            );
            let args = vector["argv"]
                .as_array()
                .expect("argv should be array")
                .iter()
                .skip(1)
                .map(|item| OsString::from(subst(item.as_str().expect("argv item"), &values)))
                .collect::<Vec<_>>();
            let output = match parse_command(&args) {
                Ok(command) => run_with_context_and_display_locale(
                    command,
                    &RuntimeContext {
                        home: home.clone(),
                        cwd: cwd.clone(),
                        project_root: project_root.clone(),
                    },
                    None,
                ),
                Err(message) => usage_error(message),
            };
            let expected = &vector["expected"];
            assert_eq!(
                output.exit,
                expected["exit"].as_i64().unwrap() as i32,
                "{id} exit"
            );
            assert_eq!(
                output.stdout,
                subst(expected["stdout"].as_str().expect("stdout"), &values),
                "{id} stdout"
            );
            if expected
                .get("compare_stderr")
                .and_then(Value::as_bool)
                .unwrap_or(true)
            {
                assert_eq!(
                    output.stderr,
                    subst(expected["stderr"].as_str().expect("stderr"), &values),
                    "{id} stderr"
                );
            }
            if let Some(links) = expected.get("links").and_then(Value::as_array) {
                for check in links {
                    let link_path = PathBuf::from(subst(
                        check["path"].as_str().expect("expected link path"),
                        &values,
                    ));
                    let actual = fs::read_link(&link_path).unwrap_or_else(|error| {
                        panic!("{id} read_link {}: {error}", link_path.display())
                    });
                    if let Some(target) = check.get("target").and_then(Value::as_str) {
                        assert_eq!(
                            actual,
                            PathBuf::from(subst(target, &values)),
                            "{id} link target at {}",
                            link_path.display()
                        );
                    } else if let Some(skill) =
                        check.get("expected_project_skill").and_then(Value::as_str)
                    {
                        let link_parent = link_path.parent().expect("link parent");
                        let classified = solstone_core_skill_state::classify_project_router_entry(
                            &project_root,
                            link_parent,
                            skill,
                        )
                        .expect("classify expected project skill");
                        assert_eq!(
                            actual,
                            PathBuf::from(classified.expected_target),
                            "{id} upgraded link target at {}",
                            link_path.display()
                        );
                    }
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn installed_user_files_are_0600() {
        use std::os::unix::fs::PermissionsExt;
        let temp = unique_temp("mode");
        let home = temp.path().join("home");
        fs::create_dir_all(home.join(".claude")).expect("create .claude");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };
        let command = parse_command(&[
            OsString::from("install"),
            OsString::from("--agent"),
            OsString::from("claude"),
        ])
        .expect("parse install");

        let output = run_with_context(command, &context);

        assert_eq!(output.exit, 0);
        let mode = fs::metadata(home.join(".claude/skills/solstone/SKILL.md"))
            .expect("installed skill metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn user_reinstall_noop_preserves_inode_and_mtime() {
        use std::os::unix::fs::MetadataExt;
        let temp = unique_temp("user-idempotent");
        let home = temp.path().join("home");
        fs::create_dir_all(home.join(".claude")).expect("create .claude");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };
        let command = parse_command(&[
            OsString::from("install"),
            OsString::from("--agent"),
            OsString::from("claude"),
        ])
        .expect("parse install");
        assert_eq!(run_with_context(command.clone(), &context).exit, 0);
        let file = home.join(".claude/skills/solstone/SKILL.md");
        let before = fs::metadata(&file).expect("before metadata");

        assert_eq!(run_with_context(command, &context).exit, 0);

        let after = fs::metadata(&file).expect("after metadata");
        assert_eq!(before.ino(), after.ino());
        assert_eq!(before.mtime_nsec(), after.mtime_nsec());
        assert_eq!(before.mtime(), after.mtime());
    }

    #[cfg(unix)]
    #[test]
    fn project_reinstall_noop_preserves_readlink_and_lstat_mtime() {
        use std::os::unix::fs::MetadataExt;
        let temp = unique_temp("project-idempotent");
        let project = temp.path().join("project");
        let context = RuntimeContext {
            home: temp.path().join("home"),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };
        let command = parse_command(&[
            OsString::from("install"),
            OsString::from("--project"),
            OsString::from(project.as_os_str()),
            OsString::from("--agent"),
            OsString::from("all"),
        ])
        .expect("parse project install");
        assert_eq!(run_with_context(command.clone(), &context).exit, 0);
        let link = project.join(".claude/skills/journal");
        let before_link = fs::read_link(&link).expect("before readlink");
        let before_meta = fs::symlink_metadata(&link).expect("before lstat");

        assert_eq!(run_with_context(command, &context).exit, 0);

        let after_link = fs::read_link(&link).expect("after readlink");
        let after_meta = fs::symlink_metadata(&link).expect("after lstat");
        assert_eq!(before_link, after_link);
        assert_eq!(before_meta.mtime(), after_meta.mtime());
        assert_eq!(before_meta.mtime_nsec(), after_meta.mtime_nsec());
    }

    #[cfg(unix)]
    #[test]
    fn user_install_replaces_symlink_without_touching_pointed_to_directory() {
        let temp = unique_temp("symlink-replace");
        let home = temp.path().join("home");
        let external = temp.path().join("external");
        fs::create_dir_all(&external).expect("external dir");
        fs::write(external.join("keep.txt"), "keep\n").expect("external content");
        let link = home.join(".claude/skills/solstone");
        fs::create_dir_all(link.parent().unwrap()).expect("link parent");
        create_symlink(&external, &link).expect("setup symlink");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };
        let command = parse_command(&[
            OsString::from("install"),
            OsString::from("--agent"),
            OsString::from("claude"),
        ])
        .expect("parse install");

        let output = run_with_context(command, &context);

        assert_eq!(output.exit, 0);
        assert_eq!(
            fs::read_to_string(external.join("keep.txt")).unwrap(),
            "keep\n"
        );
        assert!(
            !fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(link.join("SKILL.md").is_file());
    }

    #[cfg(unix)]
    #[test]
    fn skills_canonicalizes_symlinked_checkout_root_for_project_links() {
        let temp = unique_temp("symlinked-root");
        let real = temp.path().join("real");
        let linked = temp.path().join("linked");
        fs::create_dir_all(real.join("solstone/talent")).expect("real talent");
        fs::create_dir_all(real.join("solstone/talent/solstone")).expect("real solstone");
        fs::create_dir_all(real.join("solstone/talent/journal")).expect("real journal");
        fs::write(real.join("solstone/talent/solstone/SKILL.md"), "---\n").expect("solstone skill");
        fs::write(real.join("solstone/talent/journal/SKILL.md"), "---\n").expect("journal skill");
        create_symlink(&real, &linked).expect("linked checkout");
        let project = temp.path().join("project");
        let context = RuntimeContext {
            home: temp.path().join("home"),
            cwd: temp.path().to_path_buf(),
            project_root: canonicalize_project_root_for_skills(linked.clone()),
        };
        let command = parse_command(&[
            OsString::from("install"),
            OsString::from("--project"),
            OsString::from(project.as_os_str()),
            OsString::from("--agent"),
            OsString::from("claude"),
        ])
        .expect("parse install");

        let output = run_with_context(command, &context);

        assert_eq!(output.exit, 0);
        let link_target =
            fs::read_link(project.join(".claude/skills/journal")).expect("project journal link");
        let link_target = link_target.to_string_lossy();
        assert!(link_target.contains("real/solstone/talent/journal"));
        assert!(!link_target.contains("linked"));
    }

    #[cfg(any(unix, feature = "full-tests"))]
    fn install_project_at(project: &Path, home: &Path) -> CommandOutput {
        run_with_context(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
            ])
            .expect("parse project install"),
            &RuntimeContext {
                home: home.to_path_buf(),
                cwd: home.to_path_buf(),
                project_root: source_root(),
            },
        )
    }

    /// Every name in a folder, with what a link points at or a file holds.
    #[cfg(unix)]
    fn folder(dir: &Path) -> BTreeMap<OsString, String> {
        sorted_entries(dir)
            .expect("list folder")
            .into_iter()
            .map(|path| {
                let holds = match fs::read_link(&path) {
                    Ok(target) => format!("-> {}", target.display()),
                    Err(_) => fs::read_to_string(&path).expect("read file"),
                };
                (path.file_name().expect("entry name").to_owned(), holds)
            })
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn project_install_removes_only_links_earlier_releases_made() {
        const PACKAGE: &str =
            "../../../.local/share/uv/tools/solstone/lib/python3.12/site-packages";
        let temp = unique_temp("project-kept");
        let home = temp.path().join("home");
        let elsewhere = temp.path().join("elsewhere");
        fs::create_dir_all(elsewhere.join("skill")).expect("neighbor folder");
        fs::write(elsewhere.join("skill.md"), "theirs").expect("neighbor file");
        let project = temp.path().join("project");
        let trees = [
            project.join(PROJECT_CLAUDE_SKILLS_REL),
            project.join(PROJECT_AGENTS_SKILLS_REL),
        ];
        let ours = [
            (
                "entities",
                "../../../solstone/apps/entities/talent/entities".to_string(),
            ),
            ("sol", format!("{PACKAGE}/solstone/talent/sol")),
        ];
        let theirs = [
            ("neighbor", elsewhere.join("skill")),
            ("neighbor-file", elsewhere.join("skill.md")),
            ("neighbor-dangling", elsewhere.join("gone")),
            ("health", elsewhere.join("skill")),
            (
                "support",
                PathBuf::from("../../../fork/solstone/apps/support/talent/support"),
            ),
        ];
        for tree in &trees {
            fs::create_dir_all(tree).expect("skills folder");
            fs::write(tree.join("notes.md"), "notes").expect("regular file");
            for (name, target) in &theirs {
                create_symlink(target, &tree.join(name)).expect("their link");
            }
        }
        let kept = folder(&trees[0]);
        for tree in &trees {
            for (name, target) in &ours {
                create_symlink(Path::new(target), &tree.join(name)).expect("our link");
            }
        }

        let first = install_project_at(&project, &home);
        assert_eq!(first.exit, 0, "{}", first.stderr);
        for agent in ["claude", "agents"] {
            for (name, _target) in &ours {
                assert!(
                    first
                        .stdout
                        .contains(&format!("removed {agent} {name} (stale)")),
                    "{}",
                    first.stdout
                );
            }
        }
        assert_eq!(first.stdout.matches("(stale)").count(), 4);
        for (name, _target) in &theirs {
            assert!(!first.stdout.contains(name), "{}", first.stdout);
        }

        let again = install_project_at(&project, &home);
        assert_eq!(again.exit, 0, "{}", again.stderr);
        assert!(!again.stdout.contains("(stale)"), "{}", again.stdout);

        for tree in &trees {
            let mut now = folder(tree);
            assert!(now.remove(OsStr::new("solstone")).is_some());
            assert!(now.remove(OsStr::new("journal")).is_some());
            assert_eq!(now, kept);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_project_install_keeps_unrelated_links() {
        let temp = unique_temp("project-failed");
        let project = temp.path().join("project");
        let skills = project.join(PROJECT_CLAUDE_SKILLS_REL);
        fs::create_dir_all(&skills).expect("skills folder");
        fs::write(project.join(".agents"), "not a folder").expect("block one agent");
        create_symlink(Path::new("gone"), &skills.join("neighbor")).expect("neighbor");

        let output = install_project_at(&project, temp.path());

        assert_ne!(output.exit, 0);
        assert_eq!(
            fs::read_link(skills.join("neighbor")).expect("neighbor survives"),
            Path::new("gone")
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_link_replacement_leaves_everything_as_it_was() {
        let temp = unique_temp("replace-failed");
        let dir = temp.path();
        create_symlink(Path::new("theirs"), &dir.join("journal")).expect("old link");
        create_symlink(Path::new("sibling"), &dir.join(".solstone-link-x")).expect("sibling");
        fs::create_dir(dir.join("folder")).expect("folder");
        let names = || {
            sorted_entries(dir)
                .expect("list")
                .into_iter()
                .map(|path| (fs::read_link(&path).ok(), path))
                .collect::<Vec<_>>()
        };
        let before = names();

        // A link can't be made to a target with a NUL in it (macOS allows an empty one),
        // and can't be renamed over a folder.
        replace_symlink(Path::new("a\0b"), &dir.join("journal")).expect_err("creation fails");
        assert_eq!(names(), before);
        replace_symlink(Path::new("ours"), &dir.join("folder")).expect_err("rename fails");
        assert_eq!(names(), before);

        replace_symlink(Path::new("ours"), &dir.join("journal")).expect("replacement");
        assert_eq!(
            fs::read_link(dir.join("journal")).expect("new link"),
            Path::new("ours")
        );
        assert_eq!(names().len(), before.len());
    }

    /// Windows can't make project links, so every install there fails. The `journal` link
    /// is to a file because deleting a link to a folder the same way fails there anyway.
    #[cfg(all(windows, feature = "full-tests"))]
    #[test]
    fn a_refused_project_install_keeps_every_link() {
        use std::os::windows::fs::{symlink_dir, symlink_file};
        let temp = unique_temp("project-refused");
        let folder = temp.path().join("skill");
        fs::create_dir(&folder).expect("neighbor folder");
        fs::write(temp.path().join("skill.md"), "theirs").expect("neighbor file");
        let project = temp.path().join("project");
        let trees = [
            project.join(PROJECT_CLAUDE_SKILLS_REL),
            project.join(PROJECT_AGENTS_SKILLS_REL),
        ];
        for tree in &trees {
            fs::create_dir_all(tree).expect("skills folder");
            symlink_dir(&folder, tree.join("neighbor")).expect("neighbor folder link");
            symlink_file(temp.path().join("skill.md"), tree.join("journal")).expect("same name");
            symlink_file(temp.path().join("skill.md"), tree.join("neighbor-file"))
                .expect("neighbor file link");
        }

        let output = install_project_at(&project, temp.path());
        assert_eq!(output.exit, 1, "{}", output.stderr);
        assert!(!output.stdout.contains("removed"), "{}", output.stdout);

        for tree in &trees {
            let names = sorted_entries(tree).expect("list");
            assert_eq!(names.len(), 3, "{names:?}");
            for name in names {
                assert!(fs::read_link(&name).is_ok(), "{name:?}");
            }
        }
    }

    #[test]
    fn row_order_matches_python_contract() {
        let temp = unique_temp("row-order");
        let home = temp.path().join("home");
        fs::create_dir_all(home.join(".claude")).expect("create .claude");
        fs::create_dir_all(home.join(".codex")).expect("create .codex");
        fs::create_dir_all(home.join(".gemini")).expect("create .gemini");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };
        let user = run_with_context(
            parse_command(&[OsString::from("install")]).expect("parse user install"),
            &context,
        );
        assert!(user.stdout.find("claude").unwrap() < user.stdout.find("codex").unwrap());
        assert!(user.stdout.find("codex").unwrap() < user.stdout.find("gemini").unwrap());
        // Project skill links are POSIX symlinks; Windows user copies are covered above.
        #[cfg(unix)]
        let project = temp.path().join("project");
        #[cfg(unix)]
        let output = run_with_context(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
                OsString::from("--agent"),
                OsString::from("claude"),
            ])
            .expect("parse project install"),
            &context,
        );
        #[cfg(unix)]
        assert!(output.stdout.find("journal").unwrap() < output.stdout.find(" solstone ").unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn mixed_writability_regular_file_component_still_installs_writable_agent() {
        let temp = unique_temp("mixed-writability-file-component");
        let home = temp.path().join("home");
        let claude_config = home.join(".claude");
        let claude_skills_root = home.join(".claude/skills");
        let codex_skills_root = home.join(".codex/skills");
        fs::create_dir_all(&home).expect("create home");
        fs::write(&claude_config, "not a directory").expect("create regular file component");
        fs::create_dir_all(&codex_skills_root).expect("create writable codex skills root");
        let skill_dir = source_root().join("solstone/talent/solstone");

        let report = install_user(&skill_dir, &home, AgentSelection::All);

        let error = report
            .rows
            .iter()
            .find(|row| matches!(row.action, Action::Error(_)))
            .expect("expected one structural error row");
        assert_eq!(error.agent, "claude");
        assert_eq!(error.path, claude_skills_root);
        let output = report_output_with_options(report, "install", None, None);
        assert_eq!(output.exit, 1);
        assert!(home.join(".codex/skills/solstone/SKILL.md").is_file());
    }

    fn last_shipped_sol_skill_bytes(relative: &str) -> &'static [u8] {
        match relative {
            "SKILL.md" => {
                include_bytes!("../../../fixtures/native-sol/retired-sol-user-skill/SKILL.md")
            }
            "references/commands.md" => include_bytes!(
                "../../../fixtures/native-sol/retired-sol-user-skill/references/commands.md"
            ),
            other => panic!("unknown retired sol skill file {other}"),
        }
    }

    fn write_last_shipped_sol_skill(dir: &Path) {
        fs::create_dir_all(dir.join("references")).expect("retired skill dirs");
        fs::write(
            dir.join("SKILL.md"),
            last_shipped_sol_skill_bytes("SKILL.md"),
        )
        .expect("write retired SKILL.md");
        fs::write(
            dir.join("references/commands.md"),
            last_shipped_sol_skill_bytes("references/commands.md"),
        )
        .expect("write retired commands.md");
    }

    #[test]
    fn retired_sol_user_skill_classifier_covers_absent_match_and_mismatch() {
        let temp = unique_temp("retired-classifier");
        let missing = temp.path().join("missing");
        assert_eq!(
            matches_retired_sol_user_skill(&missing),
            RetiredSkillMatch::Absent
        );

        let matching = temp.path().join("matching");
        write_last_shipped_sol_skill(&matching);
        assert_eq!(
            matches_retired_sol_user_skill(&matching),
            RetiredSkillMatch::Match
        );

        fs::write(matching.join("extra.txt"), "nope").expect("extra file");
        assert_eq!(
            matches_retired_sol_user_skill(&matching),
            RetiredSkillMatch::Mismatch
        );

        let foreign = temp.path().join("foreign");
        fs::create_dir_all(&foreign).expect("foreign dir");
        fs::write(foreign.join("SKILL.md"), "user skill").expect("foreign skill");
        assert_eq!(
            matches_retired_sol_user_skill(&foreign),
            RetiredSkillMatch::Mismatch
        );
    }

    #[test]
    fn install_user_removes_matching_retired_sol_skill_and_preserves_foreign() {
        let temp = unique_temp("retired-cleanup");
        let home = temp.path().join("home");
        let leftover = home.join(".claude/skills/sol");
        write_last_shipped_sol_skill(&leftover);
        let foreign = home.join(".codex/skills/sol");
        fs::create_dir_all(&foreign).expect("foreign leftover");
        fs::write(foreign.join("notes.md"), "keep").expect("foreign notes");
        let skill_dir = source_root().join("solstone/talent/solstone");
        let report = install_user(&skill_dir, &home, AgentSelection::All);
        assert!(!leftover.exists());
        assert!(foreign.join("notes.md").is_file());
        assert!(home.join(".claude/skills/solstone/SKILL.md").is_file());
        assert!(
            report
                .rows
                .iter()
                .any(|row| { row.skill == "sol" && row.action == Action::RemovedRetired })
        );
        assert!(
            report
                .rows
                .iter()
                .any(|row| { row.skill == "sol" && row.action == Action::WarningRetired })
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn explicit_agent_claude_absent_root_skips() {
        let temp = unique_temp("claude-absent");
        let home = temp.path().join("home");
        fs::create_dir_all(&home).expect("create home");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };
        let command = parse_command(&[
            OsString::from("install"),
            OsString::from("--agent"),
            OsString::from("claude"),
        ])
        .expect("parse install");
        let output = run_with_context(command, &context);
        assert_eq!(output.exit, 0);
        let claude_root = home.join(".claude");
        assert!(!claude_root.exists());
        assert!(
            output
                .stdout
                .contains(&format!("config dir absent at {}", claude_root.display()))
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn agent_all_empty_home_skips_all_with_global_line() {
        let temp = unique_temp("all-empty-home");
        let home = temp.path().join("home");
        fs::create_dir_all(&home).expect("create home");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };
        let command = parse_command(&[
            OsString::from("install"),
            OsString::from("--agent"),
            OsString::from("all"),
        ])
        .expect("parse install");
        let output = run_with_context(command, &context);
        assert_eq!(output.exit, 0);
        assert!(!home.join(".claude").exists());
        assert!(!home.join(".codex").exists());
        assert!(!home.join(".gemini").exists());
        assert!(output.stdout.contains("claude"));
        assert!(output.stdout.contains("codex"));
        assert!(!output.stdout.contains("gemini"));
        assert!(
            output.stdout.contains(
                "no AI coding agent config directories found — skipping skill registration"
            )
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    // The overlap is constructed through a POSIX symlink into the journal.
    #[cfg(unix)]
    #[test]
    fn journal_overlap_through_install_user() {
        let temp = unique_temp("overlap");
        let home = temp.path().join("home");
        fs::create_dir_all(&home).expect("create home");

        let journal = temp.path().join("test_journal");
        fs::create_dir_all(&journal).expect("create journal");
        let marker = journal.join("marker.txt");
        fs::write(&marker, b"marker_data").expect("write marker");

        let config_dir = home.join(".config/solstone");
        fs::create_dir_all(&config_dir).expect("config dir");
        fs::write(
            config_dir.join("config.toml"),
            format!("journal = \"{}\"\n", journal.display()),
        )
        .expect("write config.toml");

        let skill_dir = source_root().join("solstone/talent/solstone");

        // 1. Skill nested in the journal
        let nested_claude = journal.join(".claude");
        fs::create_dir_all(nested_claude.join("skills/solstone")).expect("nested claude");
        let nested_skill_file = nested_claude.join("skills/solstone/SKILL.md");
        fs::write(&nested_skill_file, b"old_nested_skill").expect("old skill");
        let home_nested = temp.path().join("home_nested");
        fs::create_dir_all(&home_nested).expect("home_nested");
        let config_dir_nested = home_nested.join(".config/solstone");
        fs::create_dir_all(&config_dir_nested).expect("config dir nested");
        fs::write(
            config_dir_nested.join("config.toml"),
            format!("journal = \"{}\"\n", journal.display()),
        )
        .expect("write config.toml");
        create_symlink(&nested_claude, &home_nested.join(".claude"))
            .expect("symlink to nested claude");
        let report = install_user(&skill_dir, &home_nested, AgentSelection::One(Agent::Claude));
        assert_eq!(report.error_count(), 1);
        assert_eq!(
            fs::read(&nested_skill_file).expect("read old"),
            b"old_nested_skill"
        );
        assert_eq!(fs::read(&marker).expect("marker"), b"marker_data");

        // 2. Journal nested in skill
        let home_j_in_skill = temp.path().join("home_j_in_skill");
        fs::create_dir_all(home_j_in_skill.join(".claude/skills/solstone/inner_journal"))
            .expect("inner journal");
        let inner_j = home_j_in_skill.join(".claude/skills/solstone/inner_journal");
        let inner_marker = inner_j.join("marker.txt");
        fs::write(&inner_marker, b"inner_marker").expect("inner marker");
        let config_dir_inner = home_j_in_skill.join(".config/solstone");
        fs::create_dir_all(&config_dir_inner).expect("config dir inner");
        fs::write(
            config_dir_inner.join("config.toml"),
            format!("journal = \"{}\"\n", inner_j.display()),
        )
        .expect("write config.toml");
        let report = install_user(
            &skill_dir,
            &home_j_in_skill,
            AgentSelection::One(Agent::Claude),
        );
        assert_eq!(report.error_count(), 1);
        assert_eq!(
            fs::read(&inner_marker).expect("inner marker"),
            b"inner_marker"
        );

        // 3. Same directory: journal is exactly the skill target
        let home_same = temp.path().join("home_same");
        let same_target = home_same.join(".claude/skills/solstone");
        fs::create_dir_all(&same_target).expect("same target");
        let same_marker = same_target.join("marker.txt");
        fs::write(&same_marker, b"same_marker").expect("same marker");
        let config_dir_same = home_same.join(".config/solstone");
        fs::create_dir_all(&config_dir_same).expect("config dir same");
        fs::write(
            config_dir_same.join("config.toml"),
            format!("journal = \"{}\"\n", same_target.display()),
        )
        .expect("write config.toml");
        let report = install_user(&skill_dir, &home_same, AgentSelection::One(Agent::Claude));
        assert_eq!(report.error_count(), 1);
        assert_eq!(fs::read(&same_marker).expect("same marker"), b"same_marker");

        // 4. Symlink alias: skill target is a symlink pointing to journal
        let home_alias = temp.path().join("home_alias");
        fs::create_dir_all(home_alias.join(".claude/skills")).expect("claude skills");
        create_symlink(&journal, &home_alias.join(".claude/skills/solstone"))
            .expect("symlink to journal");
        let config_dir_alias = home_alias.join(".config/solstone");
        fs::create_dir_all(&config_dir_alias).expect("config dir alias");
        fs::write(
            config_dir_alias.join("config.toml"),
            format!("journal = \"{}\"\n", journal.display()),
        )
        .expect("write config.toml");
        let report = install_user(&skill_dir, &home_alias, AgentSelection::One(Agent::Claude));
        assert_eq!(report.error_count(), 1);
        assert_eq!(fs::read(&marker).expect("marker"), b"marker_data");

        // 5. Not-yet-created skills/solstone whose parent config root is a symlink into journal
        let home_sym_root = temp.path().join("home_sym_root");
        fs::create_dir_all(&home_sym_root).expect("home_sym_root");
        let target_in_journal = journal.join("symlink_target_dir");
        fs::create_dir_all(&target_in_journal).expect("target in journal");
        create_symlink(&target_in_journal, &home_sym_root.join(".claude"))
            .expect("symlink config root");
        let config_dir_sym_root = home_sym_root.join(".config/solstone");
        fs::create_dir_all(&config_dir_sym_root).expect("config dir sym root");
        fs::write(
            config_dir_sym_root.join("config.toml"),
            format!("journal = \"{}\"\n", journal.display()),
        )
        .expect("write config.toml");
        let report = install_user(
            &skill_dir,
            &home_sym_root,
            AgentSelection::One(Agent::Claude),
        );
        assert_eq!(report.error_count(), 1);
        assert!(!target_in_journal.join("skills").exists());
        assert_eq!(fs::read(&marker).expect("marker"), b"marker_data");

        // 6. Legitimate skill outside the journal
        let home_legit = temp.path().join("home_legit");
        fs::create_dir_all(home_legit.join(".codex")).expect("codex dir");
        let config_dir_legit = home_legit.join(".config/solstone");
        fs::create_dir_all(&config_dir_legit).expect("config dir legit");
        fs::write(
            config_dir_legit.join("config.toml"),
            format!("journal = \"{}\"\n", journal.display()),
        )
        .expect("write config.toml");
        let report = install_user(&skill_dir, &home_legit, AgentSelection::One(Agent::Codex));
        assert_eq!(report.error_count(), 0);
        assert!(home_legit.join(".codex/skills/solstone/SKILL.md").is_file());
        assert_eq!(fs::read(&marker).expect("marker"), b"marker_data");
    }

    #[cfg(all(test, feature = "full-tests", unix))]
    #[test]
    fn unknown_census_through_install_user() {
        use std::os::unix::fs::PermissionsExt;
        let temp = unique_temp("unknown-census");
        let home = temp.path().join("home");
        fs::create_dir_all(home.join(".claude/skills/solstone")).expect("create skill dir");
        let skill_file = home.join(".claude/skills/solstone/SKILL.md");
        fs::write(&skill_file, b"existing_skill_bytes").expect("write existing");
        let owner = solstone_core_installation_identity::OwnerBase::at_home(
            home.clone(),
            solstone_core_installation_identity::PlatformTag::current(),
        )
        .expect("owner");
        fs::create_dir_all(owner.path()).expect("create owner dir");

        struct ModeRestorer(PathBuf);
        impl Drop for ModeRestorer {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
            }
        }
        let _restorer = ModeRestorer(owner.path());
        fs::set_permissions(owner.path(), fs::Permissions::from_mode(0o000)).expect("chmod 000");

        let skill_dir = source_root().join("solstone/talent/solstone");
        let report = install_user(&skill_dir, &home, AgentSelection::One(Agent::Claude));
        assert_eq!(report.error_count(), 1);
        assert_eq!(
            fs::read(&skill_file).expect("read existing"),
            b"existing_skill_bytes"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(any(target_os = "linux", windows))]
    #[test]
    #[ignore = "subprocess helper"]
    fn admission_child_helper() {
        if std::env::var("SOLSTONE_ADMISSION_CHILD_ROLE").as_deref() != Ok("helper") {
            return;
        }
        #[cfg(windows)]
        let _local_app_data = solstone_core_installation_identity::TestLocalAppData::new(
            std::env::var_os("SOLSTONE_ADMISSION_CHILD_LOCAL_APP_DATA")
                .expect("fixture LocalAppData")
                .into(),
        );
        let exit = crate::run(
            "solstone",
            vec![
                OsString::from("skills"),
                OsString::from("install"),
                OsString::from("--agent"),
                OsString::from("all"),
            ],
        );
        std::process::exit(if exit == std::process::ExitCode::SUCCESS {
            0
        } else {
            1
        });
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(target_os = "linux")]
    #[test]
    fn admission_holds_lock_and_child_fails_overlap() {
        use solstone_core_installation_identity::{
            ArtifactBindingEvidence, JournalToken, LegacyManifestEvidence, OwnerBase, PlatformTag,
            RootToken, SetupAdmissionRequest, admit_setup,
        };
        let temp = unique_temp("admission-test");
        let home = temp.path().join("home");
        fs::create_dir_all(&home).expect("create home");
        let journal = home.join(".claude");
        fs::create_dir_all(&journal).expect("create journal");
        let marker = journal.join("marker.txt");
        fs::write(&marker, b"marker_data").expect("write marker");

        let owner = OwnerBase::at_home(home.clone(), PlatformTag::Linux).expect("owner");
        let root_token = RootToken::from_raw_absolute(b"/mock/root".to_vec()).expect("root token");
        let journal_token =
            JournalToken::from_raw_absolute(journal.as_os_str().as_encoded_bytes().to_vec())
                .expect("journal token");
        let request = SetupAdmissionRequest {
            owner,
            root_token,
            journal_token,
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        };
        let admission = admit_setup(request).expect("admit setup");

        let mut child = std::process::Command::new(std::env::current_exe().expect("test exe"))
            .args([
                "--exact",
                "skills::tests::admission_child_helper",
                "--ignored",
                "--nocapture",
            ])
            .env("SOLSTONE_ADMISSION_CHILD_ROLE", "helper")
            .env("HOME", &home)
            .env("SOLSTONE_JOURNAL", &journal)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn child");

        let start = std::time::Instant::now();
        let timeout = std::time::Duration::from_secs(10);
        let mut status = None;
        while start.elapsed() < timeout {
            if let Some(s) = child.try_wait().expect("try wait") {
                status = Some(s);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if status.is_none() {
            let _ = child.kill();
            let _ = child.wait();
            panic!("child timed out");
        }
        let status = status.expect("child status");
        let output = child.wait_with_output().expect("child output");
        assert_eq!(status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr).contains("overlaps protected journal"));
        drop(admission);

        assert_eq!(fs::read(&marker).expect("marker read"), b"marker_data");
        assert!(!home.join(".claude/skills/solstone").exists());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn admission_holds_lock_while_child_installs_a_separate_skill() {
        use solstone_core_installation_identity::{
            ArtifactBindingEvidence, LegacyManifestEvidence, OwnerBase, PlatformTag,
            SetupAdmissionRequest, admit_setup, journal_token_from_path, root_token_from_path,
        };
        let temp = unique_temp("admission-separate-skill");
        let home = temp.path().join("home");
        let journal = temp.path().join("journal");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::create_dir_all(&journal).unwrap();
        // Windows keeps identity storage in LocalAppData, not under the home folder.
        #[cfg(windows)]
        let _local_app_data = {
            fs::create_dir_all(temp.path().join("local-app-data")).unwrap();
            solstone_core_installation_identity::TestLocalAppData::new(
                temp.path().join("local-app-data"),
            )
        };
        let owner = OwnerBase::at_home(home.clone(), PlatformTag::current()).unwrap();
        let root = source_root();
        let admission = admit_setup(SetupAdmissionRequest {
            owner,
            root_token: root_token_from_path(&root).unwrap(),
            journal_token: journal_token_from_path(&journal).unwrap(),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "skills::tests::admission_child_helper",
                "--ignored",
                "--nocapture",
            ])
            .env("SOLSTONE_ADMISSION_CHILD_ROLE", "helper")
            .env("HOME", &home)
            .env("SOLSTONE_JOURNAL", &journal)
            .env(
                "SOLSTONE_ADMISSION_CHILD_LOCAL_APP_DATA",
                temp.path().join("local-app-data"),
            )
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            if std::time::Instant::now() >= deadline {
                child.kill().unwrap();
                let _ = child.wait();
                panic!("skill installation blocked on the parent's admission");
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            solstone_core_skill_state::user_skill_copy_matches(
                &root.join("solstone/talent/solstone"),
                &home.join(".claude/skills/solstone")
            )
            .unwrap()
        );
        assert!(!home.join(".codex").exists());
        assert!(!home.join(".gemini").exists());
        drop(admission);
    }

    #[test]
    fn user_install_and_uninstall_support_agents_dir_and_persist_state() {
        let temp = unique_temp("user-agents-state");
        let home = temp.path().join("home");
        fs::create_dir_all(home.join(".agents")).expect("create .agents");
        fs::create_dir_all(home.join(".claude")).expect("create .claude");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };

        let install = run_with_context(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--agent"),
                OsString::from("agents"),
            ])
            .expect("parse install agents"),
            &context,
        );
        assert_eq!(install.exit, 0, "stderr: {}", install.stderr);
        assert!(home.join(".agents/skills/solstone/SKILL.md").is_file());
        let state_path = solstone_core_user_skill::user_skills_state_path(&home);
        let state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).expect("read state")).expect("json");
        assert_eq!(state["seeded"], serde_json::json!(["agents"]));
        assert_eq!(state["opted_out"], serde_json::json!([]));

        let listed = run_with_context(
            parse_command(&[OsString::from("list")]).expect("parse list"),
            &context,
        );
        assert_eq!(listed.exit, 0);
        assert!(
            listed.stdout.contains("agents"),
            "stdout: {}",
            listed.stdout
        );

        let uninstall = run_with_context(
            parse_command(&[
                OsString::from("uninstall"),
                OsString::from("--agent"),
                OsString::from("agents"),
            ])
            .expect("parse uninstall agents"),
            &context,
        );
        assert_eq!(uninstall.exit, 0, "stderr: {}", uninstall.stderr);
        assert!(!home.join(".agents/skills/solstone").exists());
        let state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).expect("read state")).expect("json");
        assert_eq!(state["opted_out"], serde_json::json!(["agents"]));

        // Reinstall clears opt-out.
        let reinstall = run_with_context(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--agent"),
                OsString::from("agents"),
            ])
            .expect("parse reinstall agents"),
            &context,
        );
        assert_eq!(reinstall.exit, 0, "stderr: {}", reinstall.stderr);
        let state: serde_json::Value =
            serde_json::from_slice(&fs::read(&state_path).expect("read state")).expect("json");
        assert_eq!(state["seeded"], serde_json::json!(["agents"]));
        assert_eq!(state["opted_out"], serde_json::json!([]));
    }

    #[test]
    fn user_skills_cli_surfaces_corrupt_state_without_clobbering_it() {
        let temp = unique_temp("user-corrupt-state");
        let home = temp.path().join("home");
        fs::create_dir_all(home.join(".claude")).expect("create .claude");
        let state_path = solstone_core_user_skill::user_skills_state_path(&home);
        fs::create_dir_all(state_path.parent().unwrap()).expect("create state dir");
        fs::write(&state_path, b"{corrupt").expect("write corrupt state");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };

        let install = run_with_context(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--agent"),
                OsString::from("claude"),
            ])
            .expect("parse install"),
            &context,
        );
        assert_eq!(install.exit, 1);
        assert!(
            install.stderr.contains("invalid user-skills state")
                || install.stdout.contains("invalid user-skills state"),
            "stdout: {}\nstderr: {}",
            install.stdout,
            install.stderr
        );
        assert_eq!(fs::read(&state_path).unwrap(), b"{corrupt");

        let uninstall = run_with_context(
            parse_command(&[
                OsString::from("uninstall"),
                OsString::from("--agent"),
                OsString::from("claude"),
            ])
            .expect("parse uninstall"),
            &context,
        );
        assert_eq!(uninstall.exit, 1);
        assert_eq!(fs::read(&state_path).unwrap(), b"{corrupt");
    }

    #[test]
    fn user_uninstall_refuses_when_target_overlaps_protected_journal() {
        let temp = unique_temp("user-uninstall-overlap");
        let home = temp.path().join("home");
        let skill_target = home.join(".claude/skills/solstone");
        fs::create_dir_all(&skill_target).expect("create skill target");
        let marker = skill_target.join("marker.txt");
        fs::write(&marker, b"keep-journal").expect("write marker");
        let config_dir = home.join(".config/solstone");
        fs::create_dir_all(&config_dir).expect("create config dir");
        fs::write(
            config_dir.join("config.toml"),
            format!("journal = '{}'\n", skill_target.display()),
        )
        .expect("write config.toml");

        let skill_dir = source_root().join("solstone/talent/solstone");
        let report = uninstall_user(&skill_dir, &home, AgentSelection::One(Agent::Claude));
        assert_eq!(report.error_count(), 1);
        assert_eq!(fs::read(&marker).expect("marker intact"), b"keep-journal");
    }

    #[test]
    fn payload_layout_anchors_match_journal_constants() {
        assert_eq!(
            solstone_core_skill_state::PAYLOAD_LAYOUT_ANCHORS,
            [
                solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
                solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
                solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
            ]
        );
    }

    #[cfg(unix)]
    fn write_versioned_payload(root: &Path) {
        for name in solstone_core_skill_state::ROUTER_SKILL_NAMES {
            let dir = root.join("solstone/talent").join(name);
            fs::create_dir_all(&dir).expect("router skill dir");
            fs::write(dir.join("SKILL.md"), format!("# {name}\n")).expect("router skill md");
        }
        for anchor in solstone_core_skill_state::PAYLOAD_LAYOUT_ANCHORS {
            let path = root.join(anchor);
            fs::create_dir_all(path.parent().unwrap()).expect("anchor parent");
            fs::write(path, "{}\n").expect("anchor file");
        }
    }

    #[cfg(unix)]
    #[test]
    fn uninstall_preserves_other_spellings_of_current_target() {
        let temp = unique_temp("project-spellings");
        let root = temp.path().join("payload");
        write_versioned_payload(&root);
        let project = temp.path().join("project");
        let parent = project.join(PROJECT_CLAUDE_SKILLS_REL);
        fs::create_dir_all(&parent).unwrap();
        let journal = parent.join("journal");
        let sibling = parent.join("solstone");
        let expected = |name: &str| {
            solstone_core_skill_state::expected_link_target(
                &root.join("solstone/talent").join(name),
                &parent,
            )
        };
        let target = expected("journal");
        for variant in [
            format!("{target}/"),
            target.replacen('/', "//", 1),
            target.replacen('/', "/./", 1),
        ] {
            create_symlink(Path::new(&variant), &journal).unwrap();
            create_symlink(Path::new(&expected("solstone")), &sibling).unwrap();
            let report = uninstall_project(&root, &project, AgentSelection::All).unwrap();
            assert!(
                report.rows.iter().any(
                    |row| row.path == journal && row.action == Action::WarningUninstallConflict
                )
            );
            let result = report_output_with_options(report, "uninstall", Some(&project), None);
            assert_eq!(result.exit, 0);
            assert_eq!(
                fs::read_link(&journal).unwrap().as_os_str(),
                OsStr::new(&variant)
            );
            assert_eq!(
                fs::symlink_metadata(&sibling).unwrap_err().kind(),
                io::ErrorKind::NotFound
            );
            fs::remove_file(&journal).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn project_install_and_uninstall_protect_foreign_links_and_upgrade_versioned_roots() {
        let temp = unique_temp("project-collisions-and-upgrades");
        let home = temp.path().join("home");
        fs::create_dir_all(&home).expect("home");

        let prefix = temp.path().join("prefix");
        let v1_root = prefix.join("versions/2.0.123-aaaaaaaaaaaa/share");
        let v2_root = prefix.join("versions/2.0.124-bbbbbbbbbbbb/share");
        write_versioned_payload(&v1_root);
        write_versioned_payload(&v2_root);

        let project = temp.path().join("my journal");
        let claude = project.join(PROJECT_CLAUDE_SKILLS_REL);
        let agents = project.join(PROJECT_AGENTS_SKILLS_REL);
        fs::create_dir_all(&claude).expect("claude skills");
        fs::create_dir_all(&agents).expect("agents skills");

        // Foreign entries across both agent trees + a retired stale link.
        let elsewhere = temp.path().join("elsewhere/skill");
        fs::create_dir_all(&elsewhere).expect("elsewhere");
        create_symlink(&elsewhere, &claude.join("journal")).expect("foreign live journal");
        create_symlink(Path::new("dangling-foreign"), &agents.join("journal"))
            .expect("foreign dangling journal");
        create_symlink(
            Path::new("../../../solstone/apps/entities/talent/entities"),
            &claude.join("entities"),
        )
        .expect("retired stale link");
        assert!(
            fs::symlink_metadata(claude.join("entities"))
                .unwrap()
                .is_symlink()
        );

        // Install from v1: foreign `journal` links survive in both agent trees, `solstone` installs,
        // retired `entities` link is removed, exit is 0 with move-aside + quoted retry guidance.
        let v1_ctx = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: canonicalize_project_root_for_skills(v1_root.clone()),
        };
        let first = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
            ])
            .expect("parse install"),
            &v1_ctx,
            None,
        );
        assert_eq!(first.exit, 0, "stderr: {}", first.stderr);
        assert!(first.stdout.contains("Warnings:"), "{}", first.stdout);
        assert!(first.stdout.contains("aside"), "{}", first.stdout);
        assert!(
            first
                .stdout
                .contains(&solstone_core_skill_state::project_install_command(
                    &resolve_project_target(project.as_os_str(), temp.path(), &home)
                )),
            "{}",
            first.stdout
        );
        assert_eq!(fs::read_link(claude.join("journal")).unwrap(), elsewhere);
        assert_eq!(
            fs::read_link(agents.join("journal")).unwrap(),
            Path::new("dangling-foreign")
        );
        assert_eq!(
            fs::symlink_metadata(claude.join("entities"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotFound
        );
        assert!(
            fs::read_link(claude.join("solstone"))
                .unwrap()
                .to_string_lossy()
                .contains("2.0.123-aaaaaaaaaaaa/share/solstone/talent/solstone")
        );
        assert!(
            fs::read_link(agents.join("solstone"))
                .unwrap()
                .to_string_lossy()
                .contains("2.0.123-aaaaaaaaaaaa/share/solstone/talent/solstone")
        );

        // Repeat install is idempotent and keeps foreign links untouched.
        let repeat = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
            ])
            .expect("parse repeat install"),
            &v1_ctx,
            None,
        );
        assert_eq!(repeat.exit, 0);
        assert!(!repeat.stdout.contains("installed "), "{}", repeat.stdout);
        assert!(!repeat.stdout.contains("replaced "), "{}", repeat.stdout);
        assert_eq!(fs::read_link(claude.join("journal")).unwrap(), elsewhere);
        assert_eq!(
            fs::read_link(agents.join("journal")).unwrap(),
            Path::new("dangling-foreign")
        );

        // Switch to v2 while v1 is still live: owned `solstone` upgrades in claude (P1),
        // foreign `journal` survives.
        let v2_ctx = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: canonicalize_project_root_for_skills(v2_root.clone()),
        };
        let upgrade_live = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
                OsString::from("--agent"),
                OsString::from("claude"),
            ])
            .expect("parse claude upgrade"),
            &v2_ctx,
            None,
        );
        assert_eq!(upgrade_live.exit, 0, "stderr: {}", upgrade_live.stderr);
        assert!(
            upgrade_live.stdout.contains("replaced claude solstone ->"),
            "{}",
            upgrade_live.stdout
        );
        assert!(
            fs::read_link(claude.join("solstone"))
                .unwrap()
                .to_string_lossy()
                .contains("2.0.124-bbbbbbbbbbbb/share/solstone/talent/solstone")
        );

        // Now prune v1 so agents/solstone is genuinely dangling, and upgrade agents via P2.
        fs::remove_dir_all(prefix.join("versions/2.0.123-aaaaaaaaaaaa")).expect("prune v1");
        let list_before = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("list"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
            ])
            .expect("parse list"),
            &v2_ctx,
            None,
        );
        assert_eq!(list_before.exit, 0);
        assert!(
            list_before
                .stdout
                .contains("claude     journal              conflict"),
            "{}",
            list_before.stdout
        );
        assert!(
            list_before
                .stdout
                .contains("claude     solstone             installed"),
            "{}",
            list_before.stdout
        );
        assert!(
            list_before
                .stdout
                .contains("agents     journal              conflict"),
            "{}",
            list_before.stdout
        );
        assert!(
            list_before
                .stdout
                .contains("agents     solstone             outdated"),
            "{}",
            list_before.stdout
        );

        let upgrade_pruned = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
                OsString::from("--agent"),
                OsString::from("agents"),
            ])
            .expect("parse agents upgrade"),
            &v2_ctx,
            None,
        );
        assert_eq!(upgrade_pruned.exit, 0, "stderr: {}", upgrade_pruned.stderr);
        assert!(
            upgrade_pruned
                .stdout
                .contains("replaced agents solstone ->"),
            "{}",
            upgrade_pruned.stdout
        );
        assert!(
            fs::read_link(agents.join("solstone"))
                .unwrap()
                .to_string_lossy()
                .contains("2.0.124-bbbbbbbbbbbb/share/solstone/talent/solstone")
        );

        // Uninstall removes owned links (both current and owned outdated) and preserves foreign links with warning + exit 0.
        fs::remove_file(agents.join("solstone")).unwrap();
        create_symlink(
            Path::new(&solstone_core_skill_state::expected_link_target(
                &v1_root.join("solstone/talent/solstone"),
                &agents,
            )),
            &agents.join("solstone"),
        )
        .expect("dangling v1 link for uninstall");
        assert!(
            fs::symlink_metadata(agents.join("solstone"))
                .unwrap()
                .is_symlink()
        );
        let uninstall = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("uninstall"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
            ])
            .expect("parse uninstall"),
            &v2_ctx,
            None,
        );
        assert_eq!(uninstall.exit, 0, "stderr: {}", uninstall.stderr);
        assert!(
            uninstall.stdout.contains("removed claude solstone ->"),
            "{}",
            uninstall.stdout
        );
        assert!(
            uninstall.stdout.contains("removed agents solstone ->"),
            "{}",
            uninstall.stdout
        );
        assert!(
            uninstall.stdout.contains("Warnings:"),
            "{}",
            uninstall.stdout
        );
        assert!(
            uninstall.stdout.contains("points elsewhere; kept"),
            "{}",
            uninstall.stdout
        );
        for parent in [&claude, &agents] {
            assert_eq!(
                fs::symlink_metadata(parent.join("solstone"))
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::NotFound
            );
        }
        assert_eq!(fs::read_link(claude.join("journal")).unwrap(), elsewhere);
        assert_eq!(
            fs::read_link(agents.join("journal")).unwrap(),
            Path::new("dangling-foreign")
        );

        // Non-symlink on uninstall still errors with exit 1.
        fs::write(claude.join("solstone"), "owner file").expect("non-symlink");
        let uninstall_nonlink = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("uninstall"),
                OsString::from("--project"),
                OsString::from(project.as_os_str()),
                OsString::from("--agent"),
                OsString::from("claude"),
            ])
            .expect("parse uninstall nonlink"),
            &v2_ctx,
            None,
        );
        assert_eq!(uninstall_nonlink.exit, 1);
        assert!(
            uninstall_nonlink
                .stderr
                .contains("refusing to remove non-symlink")
        );
        assert_eq!(
            fs::read_to_string(claude.join("solstone")).unwrap(),
            "owner file"
        );
    }

    #[cfg(unix)]
    #[test]
    fn project_setup_warning_receipt_surfaces_conflicts_and_excludes_stale_and_errors() {
        let temp = unique_temp("setup-warning-receipt");
        let home = temp.path().join("home");
        fs::create_dir_all(&home).expect("home");
        let context = RuntimeContext {
            home: home.clone(),
            cwd: temp.path().to_path_buf(),
            project_root: source_root(),
        };

        // 1. Conflicting symlink -> emits skills_warning_v1 with requested locale, path, and retry; sibling installed.
        let conflict_project = temp.path().join("conflict");
        fs::create_dir_all(conflict_project.join(PROJECT_CLAUDE_SKILLS_REL)).unwrap();
        create_symlink(
            Path::new("owner-target"),
            &conflict_project
                .join(PROJECT_CLAUDE_SKILLS_REL)
                .join("journal"),
        )
        .unwrap();
        let output = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(conflict_project.as_os_str()),
            ])
            .unwrap(),
            &context,
            Some("fr"),
        );
        assert_eq!(output.exit, 0, "stderr: {}", output.stderr);
        let warning = solstone_core_skill_state::setup_failure::decode_warning(&output.stdout)
            .expect("expected skills_warning_v1 receipt");
        assert_eq!(warning.locale, "fr");
        let resolved_conflict =
            resolve_project_target(conflict_project.as_os_str(), temp.path(), &home);
        let expected_path = resolved_conflict
            .join(PROJECT_CLAUDE_SKILLS_REL)
            .join("journal")
            .display()
            .to_string();
        assert!(
            warning.skills_warning_v1.contains(&expected_path),
            "{warning:?}"
        );
        assert!(warning.fix_hint.contains(&expected_path), "{warning:?}");
        assert!(
            warning
                .fix_hint
                .contains(&solstone_core_skill_state::project_install_command(
                    &resolved_conflict
                )),
            "{warning:?}"
        );
        assert!(
            conflict_project
                .join(PROJECT_CLAUDE_SKILLS_REL)
                .join("solstone")
                .is_symlink()
        );
        assert_eq!(
            fs::read_link(
                conflict_project
                    .join(PROJECT_CLAUDE_SKILLS_REL)
                    .join("journal")
            )
            .unwrap(),
            Path::new("owner-target")
        );

        // 2. NonSymlink positive control -> also emits skills_warning_v1.
        let file_project = temp.path().join("file-conflict");
        fs::create_dir_all(file_project.join(PROJECT_CLAUDE_SKILLS_REL)).unwrap();
        fs::write(
            file_project.join(PROJECT_CLAUDE_SKILLS_REL).join("journal"),
            "owner note",
        )
        .unwrap();
        let file_out = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(file_project.as_os_str()),
            ])
            .unwrap(),
            &context,
            Some("en-US"),
        );
        assert_eq!(file_out.exit, 0);
        let file_warning =
            solstone_core_skill_state::setup_failure::decode_warning(&file_out.stdout)
                .expect("NonSymlink conflict emits skills_warning_v1");
        assert_eq!(file_warning.locale, "en-US");
        assert!(file_warning.skills_warning_v1.contains("journal"));

        // 3. WarningStale negative control: owner's non-router directory and file do NOT emit skills_warning_v1.
        let stale_project = temp.path().join("owner-note");
        let custom_skill_dir = stale_project
            .join(PROJECT_CLAUDE_SKILLS_REL)
            .join("my-custom-skill");
        fs::create_dir_all(&custom_skill_dir).unwrap();
        fs::write(custom_skill_dir.join("SKILL.md"), "# custom\n").unwrap();
        fs::write(
            stale_project
                .join(PROJECT_CLAUDE_SKILLS_REL)
                .join("my-own-note"),
            "notes",
        )
        .unwrap();
        let stale_out = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(stale_project.as_os_str()),
            ])
            .unwrap(),
            &context,
            Some("fr"),
        );
        assert_eq!(stale_out.exit, 0);
        assert!(
            solstone_core_skill_state::setup_failure::decode_warning(&stale_out.stdout).is_none(),
            "WarningStale must not emit skills_warning_v1: {}",
            stale_out.stdout
        );

        // 4. Genuine error alongside conflict: exit 1 and no skills_warning_v1 receipt.
        let error_project = temp.path().join("blocked-agents");
        fs::create_dir_all(error_project.join(PROJECT_CLAUDE_SKILLS_REL)).unwrap();
        create_symlink(
            Path::new("owner-target"),
            &error_project
                .join(PROJECT_CLAUDE_SKILLS_REL)
                .join("journal"),
        )
        .unwrap();
        fs::write(error_project.join(".agents"), "file blocking agents dir").unwrap();
        let err_out = run_with_context_and_display_locale(
            parse_command(&[
                OsString::from("install"),
                OsString::from("--project"),
                OsString::from(error_project.as_os_str()),
            ])
            .unwrap(),
            &context,
            Some("en-US"),
        );
        assert_eq!(err_out.exit, 1);
        assert!(
            solstone_core_skill_state::setup_failure::decode_warning(&err_out.stdout).is_none()
        );
        assert!(!err_out.stderr.is_empty());
    }
}
