// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

mod inventory;

use serde_json::Value;
use solstone_core_cli_copy::{ENGLISH, Value as CatalogValue, render_for};
use solstone_core_sol_client::aggregate::{self, InventoryEntry};
use solstone_core_sol_client::command::CommandOutput;

const ROOT_CONTRACT_JSON: &str = include_str!("../../../fixtures/native-sol/root-contract-v1.json");

#[must_use]
pub fn render_root_help() -> String {
    render_root_help_for(ENGLISH)
}

#[must_use]
pub fn render_root_help_for(locale: &str) -> String {
    let text = |id: &str| render_for(locale, id, &[]);
    let contract = root_contract();
    let mut output = String::new();
    push_line(&mut output, &text("journal.cli.sol.help.title"));
    output.push('\n');
    push_line(&mut output, &text("journal.cli.sol.usage"));
    output.push('\n');
    if let Some(groups) = contract["access_groups"].as_array() {
        let max_cmd_len = groups
            .iter()
            .filter_map(|group| group["commands"].as_array())
            .flatten()
            .filter_map(Value::as_str)
            .map(str::len)
            .max()
            .unwrap_or(0);
        for group in groups {
            push_line(
                &mut output,
                &text(
                    group["heading_message"]
                        .as_str()
                        .expect("root command group has a catalog heading"),
                ),
            );
            if let Some(commands) = group["commands"].as_array() {
                for command in commands {
                    let name = command.as_str().unwrap_or_default();
                    if let Some(desc_id) = root_command_description_id(name) {
                        let pad = max_cmd_len.saturating_sub(name.len()) + 2;
                        push_line(
                            &mut output,
                            &format!("  {name}{:pad$}{}", "", text(desc_id)),
                        );
                    } else {
                        push_line(&mut output, &format!("  {name}"));
                    }
                }
            }
            output.push('\n');
        }
    }
    push_line(&mut output, &text("journal.cli.sol.help.apps"));
    for group in root_call_groups() {
        push_line(&mut output, &format!("  call {group}"));
    }
    output.push('\n');
    output
}

fn root_command_description_id(command: &str) -> Option<&'static str> {
    match command {
        "about" => Some("journal.cli.sol.help.desc.about"),
        "status" => Some("journal.cli.sol.help.desc.status"),
        "call" => Some("journal.cli.sol.help.desc.call"),
        "import" => Some("journal.cli.sol.help.desc.import"),
        "mcp" => Some("journal.cli.sol.help.desc.mcp"),
        "journal" => Some("journal.cli.sol.help.desc.journal"),
        "update" => Some("journal.cli.sol.help.desc.update"),
        "skills" => Some("journal.cli.sol.help.desc.skills"),
        "link" => Some("journal.cli.sol.help.desc.link"),
        _ => None,
    }
}

#[must_use]
pub fn render_call_root_help() -> String {
    render_call_root_help_for(ENGLISH)
}

#[must_use]
pub fn render_call_root_help_for(locale: &str) -> String {
    let mut output = usage(locale, "solstone call <app> <verb> [args...]");
    output.push_str("\n\n");
    push_line(
        &mut output,
        &render_for(locale, "journal.cli.sol.help.section.commands", &[]),
    );
    for group in root_call_groups() {
        push_line(&mut output, &format!("  {group}"));
    }
    output
}

#[must_use]
pub fn render_sol_call_help(args: &[String]) -> Option<CommandOutput> {
    render_sol_call_help_for(ENGLISH, args)
}

#[must_use]
pub fn render_sol_call_help_for(locale: &str, args: &[String]) -> Option<CommandOutput> {
    if args.is_empty() {
        return Some(CommandOutput::success(render_call_root_help_for(locale)));
    }
    if args.len() == 1 && is_help(args[0].as_str()) {
        return Some(CommandOutput::success(render_call_root_help_for(locale)));
    }
    if args.iter().any(|arg| arg == "--") {
        return None;
    }
    if args.len() < 2 || !is_help(args.last()?.as_str()) {
        return None;
    }
    let path = &args[..args.len() - 1];
    if let Some(entry) = leaf_for_path("sol-call", path) {
        return Some(CommandOutput::success(render_leaf_help_for(
            locale,
            &format!("solstone call {}", path.join(" ")),
            entry,
        )));
    }
    if is_sol_call_group(path) {
        return Some(CommandOutput::success(render_group_help_for(locale, path)));
    }
    None
}

#[must_use]
pub fn render_link_help(args: &[String]) -> Option<CommandOutput> {
    render_link_help_for(ENGLISH, args)
}

#[must_use]
pub fn render_link_help_for(locale: &str, args: &[String]) -> Option<CommandOutput> {
    if !args.is_empty() && !(args.len() == 1 && is_help(args[0].as_str())) {
        return None;
    }
    let path = vec![String::from("link")];
    if !is_surface_group("sol-link", &path) {
        return None;
    }
    Some(CommandOutput::success(render_surface_group_help_for(
        locale,
        "sol-link",
        "solstone link",
        &path,
    )))
}

#[must_use]
pub fn render_top_level_help(command: &str, args: &[String]) -> Option<CommandOutput> {
    render_top_level_help_for(ENGLISH, command, args)
}

#[must_use]
pub fn render_top_level_help_for(
    locale: &str,
    command: &str,
    args: &[String],
) -> Option<CommandOutput> {
    if args.len() != 1 || !is_help(args[0].as_str()) {
        return None;
    }
    let surface = match command {
        "import" => "sol-import",
        "status" => "sol-status",
        _ => return None,
    };
    let entry = leaf_for_path(surface, &[command.to_string()])?;
    Some(CommandOutput::success(render_leaf_help_for(
        locale,
        &format!("solstone {command}"),
        entry,
    )))
}

#[must_use]
pub fn render_leaf_help(invocation: &str, entry: &InventoryEntry) -> String {
    render_leaf_help_for(ENGLISH, invocation, entry)
}

#[must_use]
pub fn render_leaf_help_for(locale: &str, invocation: &str, entry: &InventoryEntry) -> String {
    let mut output = String::new();
    push_line(
        &mut output,
        &usage(locale, &format!("{invocation} [args...]")),
    );
    output.push('\n');
    push_line(&mut output, &inventory::description(locale, entry));
    if entry.operation_id == "settings.identity.set" {
        push_line(
            &mut output,
            &render_for(locale, "journal.cli.sol.settings.region.help", &[]),
        );
    }
    output.push('\n');
    push_line(
        &mut output,
        &render_for(
            locale,
            "journal.cli.sol.help.authority",
            &[("path", CatalogValue::String(entry.authority_path))],
        ),
    );
    push_line(
        &mut output,
        &render_for(
            locale,
            "journal.cli.sol.help.operation",
            &[("operation", CatalogValue::String(entry.operation_id))],
        ),
    );

    let params = visible_params(entry);
    let arguments = params
        .iter()
        .filter(|param| param["kind"].as_str() == Some("argument"))
        .collect::<Vec<_>>();
    let options = params
        .iter()
        .filter(|param| param["kind"].as_str() == Some("option"))
        .collect::<Vec<_>>();
    if !arguments.is_empty() {
        output.push('\n');
        push_line(
            &mut output,
            &render_for(locale, "journal.cli.sol.help.section.arguments", &[]),
        );
        for param in arguments {
            push_line(&mut output, &format!("  {}", format_param(locale, param)));
        }
    }
    if !options.is_empty() {
        output.push('\n');
        push_line(
            &mut output,
            &render_for(locale, "journal.cli.sol.help.section.options", &[]),
        );
        for param in options {
            push_line(&mut output, &format!("  {}", format_param(locale, param)));
        }
    }
    output
}

#[must_use]
pub fn render_group_help(path: &[String]) -> String {
    render_group_help_for(ENGLISH, path)
}

#[must_use]
pub fn render_group_help_for(locale: &str, path: &[String]) -> String {
    render_surface_group_help_for(
        locale,
        "sol-call",
        &format!("solstone call {}", path.join(" ")),
        path,
    )
}

#[must_use]
pub fn render_surface_group_help(surface: &str, invocation: &str, path: &[String]) -> String {
    render_surface_group_help_for(ENGLISH, surface, invocation, path)
}

#[must_use]
pub fn render_surface_group_help_for(
    locale: &str,
    surface: &str,
    invocation: &str,
    path: &[String],
) -> String {
    let mut output = String::new();
    push_line(
        &mut output,
        &usage(locale, &format!("{invocation} <command> [args...]")),
    );
    output.push('\n');
    push_line(
        &mut output,
        &render_for(locale, "journal.cli.sol.help.section.commands", &[]),
    );
    for child in immediate_children(surface, path) {
        let mut line = format!("  {}", child.name);
        if let Some(entry) = child.entry {
            let help = inventory::description(locale, entry);
            line.push_str(&format!("{:width$}{}", "", help, width = child.padding));
        }
        push_line(&mut output, &line);
    }
    output
}

#[must_use]
pub fn is_sol_call_group(path: &[String]) -> bool {
    is_surface_group("sol-call", path)
}

fn is_surface_group(surface: &str, path: &[String]) -> bool {
    if path.is_empty() || leaf_for_path(surface, path).is_some() {
        return false;
    }
    aggregate::entries()
        .iter()
        .filter(|entry| entry.surface == surface)
        .any(|entry| is_strict_prefix(path, entry.path))
}

fn root_contract() -> Value {
    serde_json::from_str(ROOT_CONTRACT_JSON)
        .expect("native sol root contract fixture is valid JSON")
}

fn root_call_groups() -> Vec<String> {
    root_contract()["call_groups"]
        .as_array()
        .expect("root contract call_groups is an array")
        .iter()
        .map(|value| {
            value
                .as_str()
                .expect("root contract call group is a string")
                .to_string()
        })
        .collect()
}

fn leaf_for_path(surface: &str, path: &[String]) -> Option<&'static InventoryEntry> {
    let borrowed = path.iter().map(String::as_str).collect::<Vec<_>>();
    inventory::entries()
        .iter()
        .find(|entry| entry.surface == surface && entry.path == borrowed.as_slice())
}

fn visible_params(entry: &InventoryEntry) -> Vec<Value> {
    serde_json::from_str::<Vec<Value>>(entry.params_json)
        .expect("generated params_json is valid")
        .into_iter()
        .filter(|param| !param["hidden"].as_bool().unwrap_or(false))
        .collect()
}

fn usage(locale: &str, syntax: &str) -> String {
    render_for(
        locale,
        "journal.cli.sol.help.command.usage",
        &[("syntax", CatalogValue::String(syntax))],
    )
}

fn format_param(locale: &str, param: &Value) -> String {
    let spellings = format_spellings(param);
    let name = param["name"].as_str().unwrap_or("");
    let type_name = param["type"].as_str().unwrap_or("value");
    let syntax = if param["is_flag"].as_bool().unwrap_or(false) {
        spellings
    } else {
        format!("{spellings} <{name}:{type_name}>")
    };
    let required = param["required"].as_bool().unwrap_or(false);
    let multiple = param["multiple"].as_bool().unwrap_or(false);
    let count = param["count"].as_bool().unwrap_or(false);
    let shape = match (required, multiple, count) {
        (false, false, false) => "plain",
        (false, false, true) => "count",
        (false, true, false) => "multiple",
        (false, true, true) => "multiple_count",
        (true, false, false) => "required",
        (true, false, true) => "required_count",
        (true, true, false) => "required_multiple",
        (true, true, true) => "required_multiple_count",
    };
    let default = (!param["default"].is_null()).then(|| value_label(&param["default"]));
    let flag = (!param["flag_value"].is_null() && string_values(param, "secondary").is_empty())
        .then(|| value_label(&param["flag_value"]));
    let id = match (default.is_some(), flag.is_some()) {
        (false, false) if shape == "plain" => return syntax,
        (false, false) => "journal.cli.sol.help.parameter",
        (true, false) => "journal.cli.sol.help.parameter.default",
        (false, true) => "journal.cli.sol.help.parameter.flag",
        (true, true) => "journal.cli.sol.help.parameter.default.flag",
    };
    let mut args = vec![
        ("syntax", CatalogValue::String(&syntax)),
        ("shape", CatalogValue::String(shape)),
    ];
    if let Some(value) = &default {
        args.push(("default_value", CatalogValue::String(value)));
    }
    if let Some(value) = &flag {
        args.push(("flag_value", CatalogValue::String(value)));
    }
    render_for(locale, id, &args)
}

fn format_spellings(param: &Value) -> String {
    let options = string_values(param, "options");
    let secondary = string_values(param, "secondary");
    match (options.is_empty(), secondary.is_empty()) {
        (false, false) => format!("{} / {}", options.join(", "), secondary.join(", ")),
        (false, true) => options.join(", "),
        (true, false) => secondary.join(", "),
        (true, true) => String::new(),
    }
}

#[cfg(test)]
fn all_spellings(param: &Value) -> Vec<&str> {
    let mut spellings = string_values(param, "options");
    spellings.extend(string_values(param, "secondary"));
    spellings
}

fn string_values<'a>(param: &'a Value, key: &str) -> Vec<&'a str> {
    param[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

fn value_label(value: &Value) -> String {
    match value {
        Value::String(text) => text.to_string(),
        _ => value.to_string(),
    }
}

#[derive(Debug)]
struct Child {
    name: String,
    entry: Option<&'static InventoryEntry>,
    padding: usize,
}

fn immediate_children(surface: &str, path: &[String]) -> Vec<Child> {
    let mut names: Vec<String> = Vec::new();
    for entry in aggregate::entries()
        .iter()
        .filter(|entry| entry.surface == surface)
    {
        if entry.path.len() <= path.len() || !path_matches(path, entry.path) {
            continue;
        }
        let child = entry.path[path.len()].to_string();
        if !names.contains(&child) {
            names.push(child);
        }
    }
    let max_len = names.iter().map(String::len).max().unwrap_or(0);
    names
        .into_iter()
        .map(|name| {
            let child_path = path
                .iter()
                .cloned()
                .chain(std::iter::once(name.clone()))
                .collect::<Vec<_>>();
            let entry = leaf_for_path(surface, &child_path);
            Child {
                padding: max_len.saturating_sub(name.len()) + 2,
                name,
                entry,
            }
        })
        .collect()
}

fn path_matches(path: &[String], candidate: &[&str]) -> bool {
    path.len() <= candidate.len()
        && path
            .iter()
            .zip(candidate.iter())
            .all(|(left, right)| left == right)
}

fn is_strict_prefix(path: &[String], candidate: &[&str]) -> bool {
    path.len() < candidate.len() && path_matches(path, candidate)
}

fn is_help(value: &str) -> bool {
    matches!(value, "-h" | "--help" | "help")
}

fn push_line(output: &mut String, line: &str) {
    output.push_str(line);
    output.push('\n');
}

#[cfg(test)]
fn validate_call_groups(groups: &[String], entries: &[InventoryEntry]) -> Result<(), String> {
    use std::collections::BTreeSet;

    let mut seen = BTreeSet::new();
    for group in groups {
        if !seen.insert(group.as_str()) {
            return Err(format!("duplicate call group `{group}`"));
        }
    }

    let sol_call_entries = entries
        .iter()
        .filter(|entry| entry.surface == "sol-call" && !entry.path.is_empty())
        .collect::<Vec<_>>();

    let mut expected_groups = BTreeSet::new();
    for entry in &sol_call_entries {
        expected_groups.insert(entry.path[0]);
    }

    for group in groups {
        let matching = sol_call_entries
            .iter()
            .filter(|entry| entry.path[0] == group.as_str())
            .collect::<Vec<_>>();
        if matching.is_empty() {
            return Err(format!(
                "advertised call group `{group}` has no sol-call inventory entries"
            ));
        }
        let has_dispatchable_child = matching
            .iter()
            .any(|entry| entry.path.len() >= 2 && matches!(entry.entry_type, "http" | "local"));
        let has_moved_stub_leaf = matching
            .iter()
            .any(|entry| entry.path.len() == 1 && entry.entry_type == "moved-stub");
        if !has_dispatchable_child && !has_moved_stub_leaf {
            return Err(format!(
                "advertised call group `{group}` has no dispatchable sol-call command or moved-stub compatibility entry"
            ));
        }
    }

    for expected in expected_groups {
        if !seen.contains(expected) {
            return Err(format!(
                "sol-call inventory group `{expected}` is missing from root call_groups"
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DispatchSeams, Outcome, dispatch_sol_call_with_seams, evaluate_args};
    use solstone_core_sol_client::seam::ScriptedHttpTransport;
    use std::collections::{BTreeMap, BTreeSet};
    use std::ffi::OsString;

    fn synthetic_entry(
        surface: &'static str,
        path: &'static [&'static str],
        entry_type: &'static str,
    ) -> InventoryEntry {
        InventoryEntry {
            surface,
            path,
            kind: "command",
            help: "synthetic",
            authority_path: "synthetic/authority.toml",
            params_json: "[]",
            entry_type,
            operation_id: "synthetic.op",
            method: None,
            route: None,
            contract_operation_id: None,
            handler: "synthetic",
            resident: false,
        }
    }

    #[test]
    fn status_top_level_help_is_inventory_driven() {
        let output = render_top_level_help("status", &["--help".to_string()])
            .expect("status top-level help");

        assert_eq!(output.stderr, "");
        assert_eq!(output.exit, 0);
        assert!(output.stdout.contains("Usage: solstone status [args...]"));
        assert!(output.stdout.contains("Show journal network status."));
        assert!(
            output
                .stdout
                .contains("Authority: core/native-sol/think/native/status/authority.toml")
        );
        assert!(output.stdout.contains("Operation: status.top_level"));
    }

    #[test]
    fn root_call_groups_match_sol_call_inventory_and_render_help() {
        let groups = root_call_groups();
        assert!(!groups.is_empty(), "root call_groups must not be empty");
        validate_call_groups(&groups, aggregate::entries())
            .expect("root call_groups must match sol-call inventory");
        assert!(groups.contains(&"journal".to_string()));
        assert!(!groups.contains(&"import".to_string()));

        for group in &groups {
            let output = render_sol_call_help_for(ENGLISH, &[group.clone(), "--help".to_string()])
                .unwrap_or_else(|| panic!("expected help output for call group `{group}`"));
            assert_eq!(output.exit, 0, "group `{group}` help exit");
            assert!(output.stderr.is_empty(), "group `{group}` help stderr");
            assert!(!output.stdout.is_empty(), "group `{group}` help stdout");
        }
    }

    #[test]
    fn validate_call_groups_rejects_drift_in_both_directions() {
        let base_groups = root_call_groups();
        let base_entries = aggregate::entries();

        let mut with_phantom = base_groups.clone();
        with_phantom.push("import".to_string());
        let phantom_err = validate_call_groups(&with_phantom, base_entries)
            .expect_err("phantom call group must fail validation");
        assert!(phantom_err.contains("import"), "{phantom_err}");

        let without_body = base_groups
            .iter()
            .filter(|group| group.as_str() != "body")
            .cloned()
            .collect::<Vec<_>>();
        let omitted_err = validate_call_groups(&without_body, base_entries)
            .expect_err("omitted inventory group must fail validation");
        assert!(omitted_err.contains("body"), "{omitted_err}");

        let mut with_duplicate = base_groups.clone();
        with_duplicate.push("journal".to_string());
        let dup_err = validate_call_groups(&with_duplicate, base_entries)
            .expect_err("duplicate call group must fail validation");
        assert!(dup_err.contains("journal"), "{dup_err}");

        let mut entries_with_bare_http = base_entries.to_vec();
        entries_with_bare_http.push(synthetic_entry("sol-call", &["orphan"], "http"));
        let mut groups_with_orphan = base_groups.clone();
        groups_with_orphan.push("orphan".to_string());
        let bare_err = validate_call_groups(&groups_with_orphan, &entries_with_bare_http)
            .expect_err("non-moved-stub bare leaf must fail validation");
        assert!(bare_err.contains("orphan"), "{bare_err}");

        let mut entries_with_nondispatchable = base_entries.to_vec();
        entries_with_nondispatchable.push(synthetic_entry(
            "sol-call",
            &["ghost", "run"],
            "retired",
        ));
        let mut groups_with_ghost = base_groups;
        groups_with_ghost.push("ghost".to_string());
        let nondispatchable_err =
            validate_call_groups(&groups_with_ghost, &entries_with_nondispatchable)
                .expect_err("group with only non-dispatchable leaves must fail validation");
        assert!(
            nondispatchable_err.contains("ghost"),
            "{nondispatchable_err}"
        );
    }

    #[test]
    fn root_and_call_help_omit_call_import_in_english_and_es_419() {
        let expected_groups = root_call_groups();
        let en_root = render_root_help_for(ENGLISH);
        let es_root = render_root_help_for("es-419");
        assert_ne!(es_root, en_root, "es-419 root help must localize");

        for (locale, text) in [(ENGLISH, &en_root), ("es-419", &es_root)] {
            assert!(
                !text.lines().any(|line| line.trim() == "call import"),
                "{locale} root help must not advertise `call import`:\n{text}"
            );
            assert!(
                text.lines().any(|line| line.starts_with("  import  ")),
                "{locale} root help must preserve top-level `import`:\n{text}"
            );
            let apps_heading =
                format!("{}\n", render_for(locale, "journal.cli.sol.help.apps", &[]));
            let apps_section = text
                .split(&apps_heading)
                .nth(1)
                .unwrap_or_else(|| panic!("missing apps heading in {locale} root help:\n{text}"));
            let rendered_groups = apps_section
                .lines()
                .filter(|line| !line.is_empty())
                .map(|line| {
                    line.strip_prefix("  call ")
                        .unwrap_or_else(|| panic!("unexpected apps line `{line}` in {locale}"))
                        .to_string()
                })
                .collect::<Vec<_>>();
            assert_eq!(rendered_groups, expected_groups, "{locale} root call order");
        }

        let en_call = render_call_root_help_for(ENGLISH);
        let es_call = render_call_root_help_for("es-419");
        assert_ne!(es_call, en_call, "es-419 call help must localize");

        for (label, text) in [("en-US", &en_call), ("es-419", &es_call)] {
            assert!(
                !text.lines().any(|line| line.trim() == "import"),
                "{label} call help must not advertise `import`:\n{text}"
            );
            let rendered_groups = text
                .lines()
                .filter_map(|line| line.strip_prefix("  "))
                .map(str::to_string)
                .collect::<Vec<_>>();
            assert_eq!(rendered_groups, expected_groups, "{label} call group order");
        }
    }

    #[test]
    fn import_and_navigate_discovery_and_unsupported_call_import_behavior() {
        let import_help = render_top_level_help("import", &["--help".to_string()])
            .expect("top-level import --help");
        assert_eq!(import_help.exit, 0);
        assert!(import_help.stderr.is_empty());
        assert!(
            import_help
                .stdout
                .contains("Usage: solstone import [args...]")
        );

        let journal_import_help = render_sol_call_help(&[
            "journal".to_string(),
            "import".to_string(),
            "--help".to_string(),
        ])
        .expect("call journal import --help");
        assert_eq!(journal_import_help.exit, 0);
        assert!(journal_import_help.stderr.is_empty());
        assert!(
            journal_import_help
                .stdout
                .contains("Usage: solstone call journal import [args...]")
        );

        let navigate_help = render_sol_call_help(&["navigate".to_string(), "--help".to_string()])
            .expect("call navigate --help");
        assert_eq!(navigate_help.exit, 0);
        assert!(navigate_help.stderr.is_empty());
        assert!(
            navigate_help
                .stdout
                .contains("Usage: solstone call navigate [args...]")
        );

        assert!(render_sol_call_help(&["import".to_string(), "--help".to_string()]).is_none());
        assert_eq!(
            evaluate_args(&[OsString::from("call"), OsString::from("import")]),
            Outcome::Unsupported {
                args: vec![OsString::from("import")],
            }
        );

        let env = BTreeMap::from([("SOLSTONE_LOCALE".to_string(), "es-419".to_string())]);
        let transport = ScriptedHttpTransport::new(vec![]);
        let seams = || DispatchSeams {
            transport: &transport,
            clock: None,
            files: None,
            build_identity: None,
            client_item_ids: None,
            notification_sink: None,
        };
        let expected_en = format!(
            "{}\n",
            render_for(ENGLISH, "journal.cli.sol.dispatch.unsupported.command", &[])
        );
        let expected_es = format!(
            "{}\n",
            render_for(
                "es-419",
                "journal.cli.sol.dispatch.unsupported.command",
                &[]
            )
        );
        assert_ne!(expected_es, expected_en);

        let json_out = dispatch_sol_call_with_seams(
            &["import".to_string(), "--json".to_string()],
            &env,
            "",
            seams(),
        );
        assert_eq!(json_out.exit, 64);
        assert!(json_out.stdout.is_empty());
        assert_eq!(json_out.stderr, expected_en);

        let localized_out =
            dispatch_sol_call_with_seams(&["import".to_string()], &env, "", seams());
        assert_eq!(localized_out.exit, 64);
        assert!(localized_out.stdout.is_empty());
        assert_eq!(localized_out.stderr, expected_es);
    }

    #[test]
    fn link_group_help_is_inventory_driven() {
        let output = render_link_help(&[]).expect("bare link help");

        assert_eq!(output.stderr, "");
        assert_eq!(output.exit, 0);
        assert!(
            output
                .stdout
                .contains("Usage: solstone link <command> [args...]")
        );
        assert!(output.stdout.contains("  join"));
        assert!(
            output
                .stdout
                .contains("join a solstone with a short code or pair link")
        );
        assert!(output.stdout.contains("  serve"));
        assert!(
            output
                .stdout
                .contains("serve a paired journal over the local link bridge")
        );

        let flag_output = render_link_help(&["--help".to_string()]).expect("flagged link help");
        assert_eq!(flag_output, output);
    }

    #[test]
    fn every_positive_inventory_leaf_renders_declared_metadata() {
        let mut seen = BTreeSet::new();
        let mut scanned = 0;
        let mut secondary_scanned = 0;
        for entry in aggregate::entries() {
            if !matches!(entry.surface, "sol-call" | "sol-import" | "sol-link") {
                continue;
            }
            scanned += 1;
            let key = (entry.surface, entry.path);
            assert!(seen.insert(key), "duplicate inventory path: {key:?}");
            let invocation = if entry.surface == "sol-call" {
                format!("solstone call {}", entry.path.join(" "))
            } else {
                format!("solstone {}", entry.path.join(" "))
            };
            let output = render_leaf_help(&invocation, entry);
            assert!(output.contains(entry.help), "missing help for {key:?}");
            assert!(
                output.contains(entry.authority_path),
                "missing authority path for {key:?}"
            );
            assert!(
                output.contains(entry.operation_id),
                "missing operation id for {key:?}"
            );
            let params = serde_json::from_str::<Vec<Value>>(entry.params_json).unwrap();
            for param in params {
                let spellings = all_spellings(&param);
                if param["hidden"].as_bool().unwrap_or(false) {
                    for spelling in spellings {
                        assert!(
                            !output.contains(spelling),
                            "hidden metadata leaked for {key:?}: {spelling}"
                        );
                    }
                    continue;
                }
                secondary_scanned += string_values(&param, "secondary").len();
                for spelling in spellings {
                    assert!(
                        output.contains(spelling),
                        "missing option spelling for {key:?}: {spelling}"
                    );
                }
                if param["required"].as_bool().unwrap_or(false) {
                    assert!(
                        output.contains("required"),
                        "missing required indicator for {key:?}"
                    );
                }
                if !param["default"].is_null() {
                    assert!(
                        output.contains("default:"),
                        "missing default indicator for {key:?}"
                    );
                }
            }
        }
        assert!(scanned > 0, "positive inventory scan was empty");
        assert!(secondary_scanned > 0, "secondary alias scan was empty");
    }

    #[test]
    fn every_group_renders_immediate_membership() {
        let mut groups = BTreeSet::new();
        for entry in aggregate::entries()
            .iter()
            .filter(|entry| entry.surface == "sol-call")
        {
            for depth in 1..entry.path.len() {
                let path = entry.path[..depth]
                    .iter()
                    .map(|item| item.to_string())
                    .collect::<Vec<_>>();
                if is_sol_call_group(&path) {
                    groups.insert(path);
                }
            }
        }
        assert!(!groups.is_empty(), "group scan was empty");
        for group in groups {
            let output = render_group_help(&group);
            assert!(
                !output.contains("Authority:"),
                "group help fabricated authority line for {group:?}"
            );
            for child in immediate_children("sol-call", &group) {
                assert!(
                    output.contains(&format!("  {}", child.name)),
                    "missing group child {child:?} in {group:?}"
                );
                if let Some(entry) = child.entry {
                    assert!(
                        output.contains(entry.help),
                        "missing child help for {child:?} in {group:?}"
                    );
                }
            }
        }
    }
}
