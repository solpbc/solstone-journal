// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::admit::parse_ftl_resource;
use crate::bundle::{export_bundle, import_bundle};
use crate::catalog::{
    CatalogConfig, LoadedCatalog, is_restricted_draft_message, load_locale_translations,
};
use crate::coverage::CoverageReport;
use crate::fault::{Fault, sort_faults};
use crate::freshness::{
    LocaleAck, SourceLock, SourceLockMessage, compute_contract_hash, compute_protected_hash,
    compute_source_hash,
};
use crate::history::{
    HistoryRecord, HistoryRegistry, check_registry_integrity, compute_resource_key,
    validate_message_id, verify_history_record_against_metadata,
};
use crate::ir::build_ir;
use crate::locale::{LocaleRegistry, resolve_namespace_owner};
use crate::metadata::MessageMetadata;
use crate::pseudo::write_pseudo_locales;
use crate::publish::atomic_write_file;
use crate::vocab::{Channel, Risk};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

struct SubcommandSpec {
    name: &'static str,
    synopsis: &'static str,
    summary: &'static str,
}

const SUBCOMMANDS: &[SubcommandSpec] = &[
    SubcommandSpec {
        name: "compile",
        synopsis: "compile <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale]",
        summary: "Validate a catalog for the given channel and optional locales",
    },
    SubcommandSpec {
        name: "emit",
        synopsis: "emit <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale] --out <file>",
        summary: "Validate a catalog and emit compiled intermediate JSON to --out",
    },
    SubcommandSpec {
        name: "history",
        synopsis: "history <catalog>",
        summary: "Verify and append new message IDs to history.json",
    },
    SubcommandSpec {
        name: "retire",
        synopsis: "retire <catalog> --id <id> [--replacement <id>]",
        summary: "Tombstone a message ID in history.json with an optional replacement",
    },
    SubcommandSpec {
        name: "lock",
        synopsis: "lock <catalog> [--split | --acknowledge <locale> [--id <id> | --ids-file <path>]]",
        summary: "Update source-lock.json and optionally acknowledge translations",
    },
    SubcommandSpec {
        name: "pseudo",
        synopsis: "pseudo <catalog> --out <dir>",
        summary: "Generate pseudo-locale translation files into --out",
    },
    SubcommandSpec {
        name: "coverage",
        synopsis: "coverage <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale]",
        summary: "Print translation coverage by bundle and locale",
    },
    SubcommandSpec {
        name: "status",
        synopsis: "status <catalog> --locale <tag> [--ids-file <path>] [--json]",
        summary: "Report fresh, stale, invalid, and missing translations for a locale",
    },
    SubcommandSpec {
        name: "import",
        synopsis: "import <bundle> --dest <dir>",
        summary: "Import a translation bundle into --dest",
    },
    SubcommandSpec {
        name: "export",
        synopsis: "export <catalog> --out <dir>",
        summary: "Export a translation bundle from a catalog into --out",
    },
    SubcommandSpec {
        name: "targets",
        synopsis: "targets <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale] --out <dir> [--no-cases] --target <rust|esm|classic|apple|android|webextension|gettext> [--target ...]",
        summary: "Publish compiled target artifacts into --out",
    },
];

fn find_subcommand(name: &str) -> Option<&'static SubcommandSpec> {
    SUBCOMMANDS.iter().find(|spec| spec.name == name)
}

fn subcommand_synopsis(name: &str) -> &'static str {
    find_subcommand(name)
        .expect("registered subcommand")
        .synopsis
}

fn is_help_flag(arg: &str) -> bool {
    matches!(arg, "-h" | "--help")
}

fn has_help_flag(args: &[String]) -> bool {
    args.iter().any(|arg| is_help_flag(arg))
}

pub fn run<I>(args: I) -> i32
where
    I: IntoIterator<Item = OsString>,
{
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    run_with_io(args, &mut stdout, &mut stderr)
}

pub(crate) fn run_with_io<I>(args: I, stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32
where
    I: IntoIterator<Item = OsString>,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|s| s.to_string_lossy().to_string())
        .collect();

    if args.len() < 2 {
        write_usage(stderr);
        return 1;
    }

    let cmd = args[1].as_str();
    let rest = &args[2..];

    match cmd {
        "--help" | "-h" => {
            write_usage(stdout);
            0
        }
        "help" => match rest {
            [] => {
                write_usage(stdout);
                0
            }
            [arg] if is_help_flag(arg) => {
                write_usage(stdout);
                0
            }
            [target] => match find_subcommand(target) {
                Some(spec) => {
                    write_subcommand_usage(stdout, spec);
                    0
                }
                None => {
                    let _ = writeln!(stderr, "Unknown command: {}", target);
                    write_usage(stderr);
                    1
                }
            },
            _ => {
                let _ = writeln!(stderr, "Usage: i18n-catalog help [COMMAND]");
                1
            }
        },
        _ => {
            let Some(spec) = find_subcommand(cmd) else {
                let _ = writeln!(stderr, "Unknown command: {}", cmd);
                write_usage(stderr);
                return 1;
            };

            if has_help_flag(rest) {
                write_subcommand_usage(stdout, spec);
                return 0;
            }

            match cmd {
                "compile" => run_compile(rest, stderr),
                "emit" => run_emit(rest, stderr),
                "history" => run_history(rest, stderr),
                "retire" => run_retire(rest, stderr),
                "lock" => run_lock(rest, stderr),
                "pseudo" => run_pseudo(rest, stderr),
                "coverage" => run_coverage(rest, stdout, stderr),
                "status" => run_status(rest, stdout, stderr),
                "import" => run_import(rest, stderr),
                "export" => run_export(rest, stderr),
                "targets" => run_targets(rest, stderr),
                _ => unreachable!("all SUBCOMMANDS entries are dispatched"),
            }
        }
    }
}

fn write_usage(out: &mut dyn Write) {
    let _ = writeln!(
        out,
        "i18n-catalog - Compiler, validator, and packager for translation catalogs\n\n\
         USAGE:\n  i18n-catalog <COMMAND> [OPTIONS]\n  i18n-catalog help [COMMAND]\n\n\
         COMMANDS:"
    );
    for spec in SUBCOMMANDS {
        let _ = writeln!(out, "  {}", spec.synopsis);
    }
    let _ = writeln!(
        out,
        "\nRun 'i18n-catalog <COMMAND> --help' or 'i18n-catalog help <COMMAND>' for command help."
    );
}

fn write_subcommand_usage(out: &mut dyn Write, spec: &SubcommandSpec) {
    let _ = writeln!(
        out,
        "i18n-catalog {} - {}\n\n\
         USAGE:\n  i18n-catalog {}",
        spec.name, spec.summary, spec.synopsis
    );
}

fn run_compile(args: &[String], stderr: &mut dyn Write) -> i32 {
    let (catalog_dir, channel, locales, fallback_stale) = match parse_channel_and_locale_args(args)
    {
        Ok(v) => v,
        Err(e) => {
            let _ = writeln!(stderr, "{}", e);
            return 1;
        }
    };

    match LoadedCatalog::load_and_validate_for_locales(
        &catalog_dir,
        channel,
        &locales,
        fallback_stale,
    ) {
        Ok(_) => 0,
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            1
        }
    }
}

fn run_emit(args: &[String], stderr: &mut dyn Write) -> i32 {
    let mut out_file = None;
    let mut rest = Vec::new();

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out_file = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }

    let out_path = match out_file {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing required --out argument");
            return 1;
        }
    };

    let (catalog_dir, channel, locales, fallback_stale) = match parse_channel_and_locale_args(&rest)
    {
        Ok(v) => v,
        Err(e) => {
            let _ = writeln!(stderr, "{}", e);
            return 1;
        }
    };

    let catalog = match LoadedCatalog::load_and_validate_for_locales(
        &catalog_dir,
        channel,
        &locales,
        fallback_stale,
    ) {
        Ok(c) => c,
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
    };

    let mut all_bundles = HashSet::new();
    for meta in catalog.metadata.values() {
        for b in &meta.bundles {
            all_bundles.insert(b.clone());
        }
    }
    let all_bundle_names: Vec<String> = all_bundles.into_iter().collect();

    let eligible_locales =
        match catalog
            .registry
            .get_eligible_locales_for(channel, &all_bundle_names, &locales)
        {
            Ok(l) => l,
            Err(f) => {
                let _ = writeln!(stderr, "{}", f);
                return 1;
            }
        };

    let ir = build_ir(
        channel,
        &catalog.config.source_locale,
        &eligible_locales,
        &catalog.source_messages,
        &catalog.metadata,
        &catalog.translations,
        &catalog.registry.get_namespace_owners(),
    );

    let mut ir_json = match serde_json::to_string(&ir) {
        Ok(s) => s,
        Err(e) => {
            let _ = writeln!(stderr, "Serialization error: {}", e);
            return 1;
        }
    };
    ir_json.push('\n');

    if let Err(f) = atomic_write_file(&out_path, ir_json.as_bytes()) {
        let _ = writeln!(stderr, "{}", f);
        return 1;
    }

    0
}

fn run_history(args: &[String], stderr: &mut dyn Write) -> i32 {
    if args.is_empty() {
        let _ = writeln!(
            stderr,
            "Usage: i18n-catalog {}",
            subcommand_synopsis("history")
        );
        return 1;
    }
    let catalog_dir = Path::new(&args[0]);
    if let Err(f) = update_history(catalog_dir) {
        for fault in f {
            let _ = writeln!(stderr, "{}", fault);
        }
        return 1;
    }
    0
}

pub fn update_history(catalog_dir: &Path) -> Result<(), Vec<Fault>> {
    let mut faults = Vec::new();
    let config_path = catalog_dir.join("catalog.json");
    let config_str = match fs::read_to_string(&config_path) {
        Ok(s) => s,
        Err(_) => return Err(vec![Fault::catalog("missing-catalog")]),
    };
    let config: CatalogConfig = match serde_json::from_str(&config_str) {
        Ok(c) => c,
        Err(_) => return Err(vec![Fault::catalog("missing-catalog")]),
    };
    config.validate().map_err(|fault| vec![fault])?;

    let registry = match LocaleRegistry::embedded() {
        Ok(r) => r,
        Err(f) => return Err(vec![f]),
    };
    if !registry.contains_locale(&config.source_locale) {
        return Err(vec![Fault::new(
            "unknown-locale",
            &config.source_locale,
            "*",
        )]);
    }
    let namespace_owners = registry.get_namespace_owners();

    let source_path = catalog_dir
        .join("source")
        .join(format!("{}.ftl", config.source_locale));
    let source_content = match fs::read_to_string(&source_path) {
        Ok(s) => s,
        Err(_) => return Err(vec![Fault::catalog("source-missing")]),
    };
    let mut source_file = parse_ftl_resource(&source_content, &config.source_locale)?;

    let meta_dir = catalog_dir.join("meta");
    let mut meta_map = HashMap::new();
    for id in source_file.messages.keys() {
        let meta_path = meta_dir.join(format!("{}.json", id));
        let meta_content = match fs::read_to_string(&meta_path) {
            Ok(s) => s,
            Err(_) => {
                faults.push(Fault::new("metadata-missing", "*", id));
                continue;
            }
        };
        match MessageMetadata::parse(id, &meta_content) {
            Ok(m) => {
                meta_map.insert(id.clone(), m);
            }
            Err(f) => faults.push(f),
        }
    }

    if !faults.is_empty() {
        sort_faults(&mut faults);
        return Err(faults);
    }

    let history_path = catalog_dir.join("history.json");
    let mut existing_reg = if history_path.is_file() {
        match HistoryRegistry::load_from_file(&history_path) {
            Ok(r) => r,
            Err(f) => return Err(vec![f]),
        }
    } else {
        if config.history {
            return Err(vec![Fault::catalog("history-missing")]);
        }
        HistoryRegistry {
            history_version: 1,
            records: Vec::new(),
        }
    };

    // Check existing records for mutation
    let mut src_ids: Vec<String> = source_file.messages.keys().cloned().collect();
    src_ids.sort();

    // Verify existing registry integrity
    check_registry_integrity(&existing_reg, &mut faults);

    // Verify existing records against their metadata
    for rec in &existing_reg.records {
        if source_file.messages.contains_key(&rec.id) && rec.tombstone {
            faults.push(Fault::new("tombstone-reuse", "*", &rec.id));
        }
        if let Some(meta) = meta_map.get(&rec.id) {
            let ns = rec.id.rsplit_once('.').map(|(p, _)| p).unwrap_or("");
            let owner = resolve_namespace_owner(&namespace_owners, ns).unwrap_or_default();
            verify_history_record_against_metadata(rec, meta, owner, &mut faults);
        }
    }

    if !faults.is_empty() {
        sort_faults(&mut faults);
        return Err(faults);
    }

    for (id, message) in &mut source_file.messages {
        let ns = id.rsplit_once('.').map(|(prefix, _)| prefix).unwrap_or("");
        if let Err(rule) = validate_message_id(id, ns) {
            faults.push(Fault::new(rule, "*", id));
        }
        if resolve_namespace_owner(&namespace_owners, ns).is_none() {
            faults.push(Fault::new("owner-conflict", "*", id));
        }
        if let Err(mut admission) = crate::admit::validate_admitted_message(
            message,
            &meta_map[id],
            &config.source_locale,
            true,
            None,
            registry.cardinal_family(&config.source_locale),
        ) {
            faults.append(&mut admission);
        }
    }
    if !faults.is_empty() {
        sort_faults(&mut faults);
        return Err(faults);
    }

    // Append new IDs
    let existing_ids: HashSet<String> = existing_reg.records.iter().map(|r| r.id.clone()).collect();
    for id in &src_ids {
        if !existing_ids.contains(id) {
            let meta = &meta_map[id];
            let ns = id.rsplit_once('.').map(|(p, _)| p).unwrap_or("");
            let owner = resolve_namespace_owner(&namespace_owners, ns)
                .unwrap_or_default()
                .to_string();
            let resource = compute_resource_key(id);
            existing_reg.records.push(HistoryRecord {
                id: id.clone(),
                resource,
                namespace: ns.to_string(),
                owner,
                tombstone: false,
                replacement: None,
                format_intent: format!("{:?}", meta.format_intent).to_lowercase(),
                arguments: meta.arguments.clone(),
                protected_slots: meta.protected_slots.clone(),
                selector: meta.selector.clone(),
            });
        }
    }

    existing_reg.records.sort_by(|a, b| a.id.cmp(&b.id));

    if let Err(f) = existing_reg.save_to_file(&history_path) {
        return Err(vec![f]);
    }

    Ok(())
}

fn run_retire(args: &[String], stderr: &mut dyn Write) -> i32 {
    let mut catalog_dir = None;
    let mut id_to_retire = None;
    let mut replacement_id = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--id" if i + 1 < args.len() => {
                id_to_retire = Some(args[i + 1].clone());
                i += 2;
            }
            "--replacement" if i + 1 < args.len() => {
                replacement_id = Some(args[i + 1].clone());
                i += 2;
            }
            arg if !arg.starts_with("--") && catalog_dir.is_none() => {
                catalog_dir = Some(PathBuf::from(arg));
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    let catalog_path = match catalog_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing catalog directory");
            return 1;
        }
    };
    let target_id = match id_to_retire {
        Some(id) => id,
        None => {
            let _ = writeln!(stderr, "Missing --id parameter");
            return 1;
        }
    };

    let history_path = catalog_path.join("history.json");
    let mut reg = match HistoryRegistry::load_from_file(&history_path) {
        Ok(r) => r,
        Err(f) => {
            let _ = writeln!(stderr, "{}", f);
            return 1;
        }
    };

    if let Some(rep) = &replacement_id {
        let ns = rep.rsplit_once('.').map(|(p, _)| p).unwrap_or("");
        if let Err(rule) = validate_message_id(rep, ns) {
            let _ = writeln!(stderr, "*:*:{}", rule);
            return 1;
        }
        if rep == &target_id {
            let _ = writeln!(stderr, "*:*:invalid-replacement");
            return 1;
        }
        if let Some(r_rec) = reg.records.iter().find(|r| &r.id == rep)
            && r_rec.tombstone
        {
            let _ = writeln!(stderr, "*:*:tombstone-reuse");
            return 1;
        }
    }

    let record = match reg.records.iter_mut().find(|r| r.id == target_id) {
        Some(r) => r,
        None => {
            let _ = writeln!(stderr, "*:*:message-not-found");
            return 1;
        }
    };

    record.tombstone = true;
    record.replacement = replacement_id;

    if let Err(f) = reg.save_to_file(&history_path) {
        let _ = writeln!(stderr, "{}", f);
        return 1;
    }

    0
}

fn load_ids_file(path: &Path) -> Result<HashSet<String>, String> {
    let content = fs::read_to_string(path)
        .map_err(|_| format!("Cannot read ids file: {}", path.display()))?;
    let mut ids = HashSet::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        ids.insert(trimmed.to_string());
    }
    Ok(ids)
}

fn run_lock(args: &[String], stderr: &mut dyn Write) -> i32 {
    let registry = match LocaleRegistry::embedded() {
        Ok(r) => r,
        Err(f) => {
            let _ = writeln!(stderr, "{}", f);
            return 1;
        }
    };
    run_lock_with(args, &registry, stderr)
}

pub(crate) fn run_lock_with(
    args: &[String],
    registry: &LocaleRegistry,
    stderr: &mut dyn Write,
) -> i32 {
    let mut catalog_dir = None;
    let mut split = false;
    let mut ack_locale = None;
    let mut scoped_ids: Option<HashSet<String>> = None;
    let mut ids_files: Vec<PathBuf> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--split" {
            split = true;
            i += 1;
        } else if args[i] == "--acknowledge" && i + 1 < args.len() {
            ack_locale = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--id" && i + 1 < args.len() {
            scoped_ids
                .get_or_insert_with(HashSet::new)
                .insert(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--ids-file" && i + 1 < args.len() {
            ids_files.push(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if catalog_dir.is_none() && !args[i].starts_with("--") {
            catalog_dir = Some(PathBuf::from(&args[i]));
            i += 1;
        } else {
            let _ = writeln!(
                stderr,
                "Usage: i18n-catalog {}",
                subcommand_synopsis("lock")
            );
            return 1;
        }
    }

    let catalog_dir = match catalog_dir {
        Some(d) => d,
        None => {
            let _ = writeln!(
                stderr,
                "Usage: i18n-catalog {}",
                subcommand_synopsis("lock")
            );
            return 1;
        }
    };

    if (scoped_ids.is_some() || !ids_files.is_empty()) && ack_locale.is_none() {
        let _ = writeln!(stderr, "--id and --ids-file require --acknowledge <locale>");
        return 1;
    }

    if split {
        if ack_locale.is_some() {
            let _ = writeln!(stderr, "--split cannot acknowledge translations");
            return 1;
        }
        let path = catalog_dir.join("source-lock.json");
        if let Err(f) = SourceLock::load_from_file(&path).and_then(|mut lock| {
            lock.lock_version = 2;
            lock.save_to_file(&path)
        }) {
            let _ = writeln!(stderr, "{f}");
            return 1;
        }
        return 0;
    }

    if let Some(ref loc) = ack_locale {
        if !crate::locale::validate_locale_tag(loc) {
            let _ = writeln!(stderr, "{}:*:locale-tag", loc);
            return 1;
        }
        if !registry.contains_locale(loc) {
            let _ = writeln!(stderr, "{}", Fault::new("unknown-locale", loc, "*"));
            return 1;
        }
    }

    for path in &ids_files {
        match load_ids_file(path) {
            Ok(file_ids) => {
                scoped_ids.get_or_insert_with(HashSet::new).extend(file_ids);
            }
            Err(err) => {
                let _ = writeln!(stderr, "{}", err);
                return 1;
            }
        }
    }

    let config_path = catalog_dir.join("catalog.json");
    let config_str = match fs::read_to_string(&config_path) {
        Ok(s) => s,
        Err(_) => {
            let _ = writeln!(stderr, "*:*:missing-catalog");
            return 1;
        }
    };
    let config: CatalogConfig = match serde_json::from_str(&config_str) {
        Ok(c) => c,
        Err(_) => {
            let _ = writeln!(stderr, "*:*:missing-catalog");
            return 1;
        }
    };
    if config.catalog_version != 1 {
        let _ = writeln!(stderr, "*:*:unsupported-version");
        return 1;
    }
    if !crate::locale::validate_locale_tag(&config.source_locale) {
        let _ = writeln!(stderr, "{}:*:locale-tag", config.source_locale);
        return 1;
    }
    if !registry.contains_locale(&config.source_locale) {
        let _ = writeln!(
            stderr,
            "{}",
            Fault::new("unknown-locale", &config.source_locale, "*")
        );
        return 1;
    }

    let source_path = catalog_dir
        .join("source")
        .join(format!("{}.ftl", config.source_locale));
    let source_content = match fs::read_to_string(&source_path) {
        Ok(s) => s,
        Err(_) => {
            let _ = writeln!(stderr, "*:*:source-missing");
            return 1;
        }
    };
    let mut source_file = match parse_ftl_resource(&source_content, &config.source_locale) {
        Ok(f) => f,
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
    };

    let meta_dir = catalog_dir.join("meta");
    let lock_path = catalog_dir.join("source-lock.json");

    let existing_lock = if lock_path.exists() || catalog_dir.join("source-lock.d").exists() {
        match SourceLock::load_from_file(&lock_path) {
            Ok(lock) => Some(lock),
            Err(fault) => {
                let _ = writeln!(stderr, "{}", fault);
                return 1;
            }
        }
    } else {
        None
    };

    let mut sorted_ids: Vec<String> = source_file.messages.keys().cloned().collect();
    sorted_ids.sort();

    let mut meta_map = HashMap::new();
    for id in &sorted_ids {
        let msg = source_file.messages.get_mut(id).unwrap();
        let meta_path = meta_dir.join(format!("{}.json", id));
        let meta_content = match fs::read_to_string(&meta_path) {
            Ok(s) => s,
            Err(_) => {
                let _ = writeln!(stderr, "*:*:metadata-missing");
                return 1;
            }
        };
        let meta = match MessageMetadata::parse(id, &meta_content) {
            Ok(m) => m,
            Err(f) => {
                let _ = writeln!(stderr, "{}", f);
                return 1;
            }
        };

        if let Err(faults) = crate::admit::validate_admitted_message(
            msg,
            &meta,
            &config.source_locale,
            true,
            None,
            registry.cardinal_family(&config.source_locale),
        ) {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
        meta_map.insert(id.clone(), meta);
    }

    // Require an admitted, non-restricted translation for every acknowledged ID,
    // across both draft and release locales (unscoped acknowledges all present
    // translations; --id / --ids-file acknowledges the requested subset).
    let ack_targets: Option<HashSet<String>> = if let Some(ref ack_loc) = ack_locale {
        if !meta_map.is_empty()
            && !registry.any_bundle_contains_locale(
                meta_map
                    .values()
                    .flat_map(|m| m.bundles.iter().map(String::as_str)),
                ack_loc,
            )
        {
            let _ = writeln!(stderr, "{}", Fault::new("locale-channel", ack_loc, "*"));
            return 1;
        }
        let is_draft = registry.is_draft(ack_loc);
        let mut tr_msgs = match load_locale_translations(&catalog_dir.join("translations"), ack_loc)
        {
            Ok(Some(parsed)) => parsed.messages,
            Ok(None) => HashMap::new(),
            Err(faults) => {
                for f in faults {
                    let _ = writeln!(stderr, "{}", f);
                }
                return 1;
            }
        };
        let target_ids: Vec<String> = if let Some(ref explicit) = scoped_ids {
            let mut list: Vec<String> = explicit.iter().cloned().collect();
            list.sort();
            list
        } else {
            let mut list: Vec<String> = tr_msgs.keys().cloned().collect();
            list.sort();
            list
        };

        let mut faults = Vec::new();
        let mut validated = HashSet::new();
        for id in target_ids {
            let Some(src_msg) = source_file.messages.get(&id) else {
                faults.push(Fault::new("unknown-message", ack_loc, &id));
                continue;
            };
            let Some(meta) = meta_map.get(&id) else {
                faults.push(Fault::new("metadata-missing", ack_loc, &id));
                continue;
            };
            let Some(tr_msg) = tr_msgs.get_mut(&id) else {
                faults.push(Fault::new("missing-translation", ack_loc, &id));
                continue;
            };
            if is_restricted_draft_message(meta, ack_loc, is_draft) {
                faults.push(Fault::new("restricted-draft", ack_loc, &id));
                continue;
            }
            if let Err(mut f) = crate::admit::validate_admitted_message(
                tr_msg,
                meta,
                ack_loc,
                false,
                Some(src_msg),
                registry.cardinal_family(ack_loc),
            ) {
                faults.append(&mut f);
                continue;
            }
            validated.insert(id);
        }
        if !faults.is_empty() {
            sort_faults(&mut faults);
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
        Some(validated)
    } else {
        None
    };

    let mut new_messages = Vec::new();

    for id in &sorted_ids {
        let msg = &source_file.messages[id];
        let meta = &meta_map[id];

        let src_hash = compute_source_hash(msg);
        let contract_hash = compute_contract_hash(meta);
        let protected_hash = compute_protected_hash(meta);

        let mut locales = match &existing_lock {
            Some(ex) => match ex.messages.iter().find(|m| &m.id == id) {
                Some(m) => m.locales.clone(),
                None => Vec::new(),
            },
            None => Vec::new(),
        };

        let should_ack = ack_targets
            .as_ref()
            .is_some_and(|targets| targets.contains(id));

        if should_ack && let Some(ref ack_loc) = ack_locale {
            if let Some(ack) = locales.iter_mut().find(|a| &a.locale == ack_loc) {
                ack.source = src_hash.clone();
                ack.contract = contract_hash.clone();
                ack.protected = protected_hash.clone();
            } else {
                locales.push(LocaleAck {
                    locale: ack_loc.clone(),
                    source: src_hash.clone(),
                    contract: contract_hash.clone(),
                    protected: protected_hash.clone(),
                });
            }
        }
        locales.sort_by(|a, b| a.locale.cmp(&b.locale));

        new_messages.push(SourceLockMessage {
            id: id.clone(),
            source: src_hash,
            contract: contract_hash,
            protected: protected_hash,
            locales,
        });
    }

    new_messages.sort_by(|a, b| a.id.cmp(&b.id));

    let mut lock = SourceLock {
        lock_version: existing_lock.as_ref().map_or(1, |lock| lock.lock_version),
        messages: new_messages,
    };

    if let Err(f) = lock.save_to_file(&lock_path) {
        let _ = writeln!(stderr, "{}", f);
        return 1;
    }

    0
}

fn run_pseudo(args: &[String], stderr: &mut dyn Write) -> i32 {
    let mut out_dir = None;
    let mut catalog_dir = None;

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out_dir = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if catalog_dir.is_none() {
            catalog_dir = Some(PathBuf::from(&args[i]));
            i += 1;
        } else {
            i += 1;
        }
    }

    let cat_path = match catalog_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing catalog directory");
            return 1;
        }
    };
    let out_path = match out_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing --out argument");
            return 1;
        }
    };

    let loaded = match LoadedCatalog::load_source(&cat_path) {
        Ok(c) => c,
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
    };

    if let Err(f) = write_pseudo_locales(&loaded.source_messages, &out_path) {
        let _ = writeln!(stderr, "{}", f);
        return 1;
    }

    0
}

fn run_coverage(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let (catalog_dir, channel, locales, fallback_stale) = match parse_channel_and_locale_args(args)
    {
        Ok(v) => v,
        Err(e) => {
            let _ = writeln!(stderr, "{}", e);
            return 1;
        }
    };

    let catalog = match LoadedCatalog::load_and_validate_for_locales(
        &catalog_dir,
        channel,
        &locales,
        fallback_stale,
    ) {
        Ok(c) => c,
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
    };

    let mut all_bundles = HashSet::new();
    for meta in catalog.metadata.values() {
        for b in &meta.bundles {
            all_bundles.insert(b.clone());
        }
    }
    let all_bundle_names: Vec<String> = all_bundles.into_iter().collect();

    let eligible_locales =
        match catalog
            .registry
            .get_eligible_locales_for(channel, &all_bundle_names, &locales)
        {
            Ok(l) => l,
            Err(f) => {
                let _ = writeln!(stderr, "{}", f);
                return 1;
            }
        };

    let mut bundle_locales = HashMap::new();
    for b in &catalog.registry.bundles {
        let mut locs = Vec::new();
        for loc in &b.locales {
            if eligible_locales.contains(loc) {
                locs.push(loc.clone());
            }
        }
        locs.sort();
        bundle_locales.insert(b.id.clone(), locs);
    }

    let mut message_bundles = HashMap::new();
    for (id, meta) in &catalog.metadata {
        message_bundles.insert(id.clone(), meta.bundles.clone());
    }

    let stale_message_ids: HashSet<String> = catalog
        .stale_translations
        .values()
        .flatten()
        .cloned()
        .collect();

    let report = CoverageReport::compute(
        &bundle_locales,
        &message_bundles,
        &catalog.source_messages,
        &catalog.translations,
        &stale_message_ids,
    );

    let _ = write!(stdout, "{}", report.format_stdout());
    0
}

#[derive(Serialize)]
struct LocaleStatusReport {
    locale: String,
    draft: bool,
    total: usize,
    fresh: Vec<String>,
    stale: Vec<String>,
    invalid: Vec<String>,
    unknown_in_translation: Vec<String>,
    excluded_restricted: Vec<String>,
    missing: Vec<String>,
}

fn run_status(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let registry = match LocaleRegistry::embedded() {
        Ok(r) => r,
        Err(f) => {
            let _ = writeln!(stderr, "{}", f);
            return 1;
        }
    };
    run_status_with(args, &registry, stdout, stderr)
}

pub(crate) fn run_status_with(
    args: &[String],
    registry: &LocaleRegistry,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> i32 {
    let mut catalog_dir = None;
    let mut locale = None;
    let mut ids_file = None;
    let mut as_json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--locale" if i + 1 < args.len() => {
                locale = Some(args[i + 1].clone());
                i += 2;
            }
            "--ids-file" if i + 1 < args.len() => {
                ids_file = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--json" => {
                as_json = true;
                i += 1;
            }
            arg if !arg.starts_with("--") && catalog_dir.is_none() => {
                catalog_dir = Some(PathBuf::from(arg));
                i += 1;
            }
            other => {
                let _ = writeln!(stderr, "Unknown argument: {}", other);
                return 1;
            }
        }
    }

    let Some(cat_path) = catalog_dir else {
        let _ = writeln!(
            stderr,
            "Usage: i18n-catalog {}",
            subcommand_synopsis("status")
        );
        return 1;
    };
    let Some(loc) = locale else {
        let _ = writeln!(stderr, "Missing required --locale argument");
        return 1;
    };
    if !crate::locale::validate_locale_tag(&loc) {
        let _ = writeln!(stderr, "{}:*:locale-tag", loc);
        return 1;
    }
    if !registry.contains_locale(&loc) {
        let _ = writeln!(stderr, "{}", Fault::new("unknown-locale", &loc, "*"));
        return 1;
    }

    let filter_ids = match ids_file {
        Some(ref p) => match load_ids_file(p) {
            Ok(ids) => Some(ids),
            Err(err) => {
                let _ = writeln!(stderr, "{}", err);
                return 1;
            }
        },
        None => None,
    };

    let source_cat = match LoadedCatalog::load_source_with_registry(&cat_path, registry.clone()) {
        Ok(c) => c,
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
    };

    if !source_cat.metadata.is_empty()
        && !source_cat.registry.any_bundle_contains_locale(
            source_cat
                .metadata
                .values()
                .flat_map(|m| m.bundles.iter().map(String::as_str)),
            &loc,
        )
    {
        let _ = writeln!(stderr, "{}", Fault::new("locale-channel", &loc, "*"));
        return 1;
    }

    let loc_is_draft = source_cat.registry.is_draft(&loc);
    let mut tr_msgs = match load_locale_translations(&cat_path.join("translations"), &loc) {
        Ok(Some(parsed)) => parsed.messages,
        Ok(None) => HashMap::new(),
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
    };

    let mut unknown_in_translation: Vec<String> = tr_msgs
        .keys()
        .filter(|id| !source_cat.source_messages.contains_key(*id))
        .cloned()
        .collect();
    unknown_in_translation.sort();

    let mut target_ids: Vec<String> = if let Some(ref subset) = filter_ids {
        let mut ids: Vec<String> = subset.iter().cloned().collect();
        ids.sort();
        ids
    } else {
        let mut ids: Vec<String> = source_cat.source_messages.keys().cloned().collect();
        ids.sort();
        ids
    };
    target_ids.sort();

    let mut fresh = Vec::new();
    let mut stale = Vec::new();
    let mut invalid = Vec::new();
    let mut excluded_restricted = Vec::new();
    let mut missing = Vec::new();

    for id in &target_ids {
        let (Some(src_msg), Some(meta)) = (
            source_cat.source_messages.get(id),
            source_cat.metadata.get(id),
        ) else {
            invalid.push(format!("{}:*:unknown-message", id));
            continue;
        };

        if let Some(tr_msg) = tr_msgs.get_mut(id) {
            let mut msg_faults = Vec::new();
            if is_restricted_draft_message(meta, &loc, loc_is_draft) {
                msg_faults.push(Fault::new("restricted-draft", &loc, id));
            }
            if let Err(mut f) = crate::admit::validate_admitted_message(
                tr_msg,
                meta,
                &loc,
                false,
                Some(src_msg),
                source_cat.registry.cardinal_family(&loc),
            ) {
                msg_faults.append(&mut f);
            }
            if !msg_faults.is_empty() {
                sort_faults(&mut msg_faults);
                for f in msg_faults {
                    invalid.push(f.to_string());
                }
                continue;
            }
            let is_stale = match &source_cat.lock {
                Some(l) => {
                    let cur_src = compute_source_hash(src_msg);
                    let cur_contract = compute_contract_hash(meta);
                    let cur_prot = compute_protected_hash(meta);
                    l.check_translation(id, &loc, &cur_src, &cur_contract, &cur_prot)
                        .is_err()
                }
                None => true,
            };
            if is_stale {
                stale.push(id.clone());
            } else {
                fresh.push(id.clone());
            }
        } else if matches!(meta.risk, Risk::Legal | Risk::Statutory) {
            excluded_restricted.push(id.clone());
        } else {
            missing.push(id.clone());
        }
    }

    let has_errors = !invalid.is_empty() || !unknown_in_translation.is_empty() || !stale.is_empty();
    let report = LocaleStatusReport {
        locale: loc,
        draft: loc_is_draft,
        total: target_ids.len(),
        fresh,
        stale,
        invalid,
        unknown_in_translation,
        excluded_restricted,
        missing,
    };

    if as_json {
        match serde_json::to_string_pretty(&report) {
            Ok(out) => {
                let _ = writeln!(stdout, "{}", out);
            }
            Err(err) => {
                let _ = writeln!(stderr, "Serialization error: {}", err);
                return 1;
            }
        }
    } else {
        let _ = writeln!(
            stdout,
            "Locale: {} (draft={})\nTotal: {}\nFresh: {}\nStale: {}\nInvalid: {}\nUnknown: {}\nExcluded (legal/statutory): {}\nMissing: {}",
            report.locale,
            report.draft,
            report.total,
            report.fresh.len(),
            report.stale.len(),
            report.invalid.len(),
            report.unknown_in_translation.len(),
            report.excluded_restricted.len(),
            report.missing.len(),
        );
        for id in &report.stale {
            let _ = writeln!(stdout, "  stale: {}", id);
        }
        for item in &report.invalid {
            let _ = writeln!(stdout, "  invalid: {}", item);
        }
        for id in &report.unknown_in_translation {
            let _ = writeln!(stdout, "  unknown: {}", id);
        }
    }

    if has_errors { 1 } else { 0 }
}

fn run_import(args: &[String], stderr: &mut dyn Write) -> i32 {
    let mut bundle_dir = None;
    let mut dest_dir = None;

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--dest" && i + 1 < args.len() {
            dest_dir = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if bundle_dir.is_none() {
            bundle_dir = Some(PathBuf::from(&args[i]));
            i += 1;
        } else {
            i += 1;
        }
    }

    let bundle_path = match bundle_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing bundle directory");
            return 1;
        }
    };
    let dest_path = match dest_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing --dest directory");
            return 1;
        }
    };

    if let Err(f) = import_bundle(&bundle_path, &dest_path) {
        let _ = writeln!(stderr, "{}", f);
        return 1;
    }
    0
}

fn run_export(args: &[String], stderr: &mut dyn Write) -> i32 {
    let mut catalog_dir = None;
    let mut out_dir = None;

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out_dir = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if catalog_dir.is_none() {
            catalog_dir = Some(PathBuf::from(&args[i]));
            i += 1;
        } else {
            i += 1;
        }
    }

    let cat_path = match catalog_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing catalog directory");
            return 1;
        }
    };
    let out_path = match out_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing --out directory");
            return 1;
        }
    };

    if let Err(f) = export_bundle(&cat_path, &out_path) {
        let _ = writeln!(stderr, "{}", f);
        return 1;
    }
    0
}

fn parse_channel_and_locale_args(
    args: &[String],
) -> Result<(PathBuf, Channel, Vec<String>, bool), String> {
    if args.is_empty() {
        return Err("Missing catalog directory".to_string());
    }

    let catalog_dir = PathBuf::from(&args[0]);
    let mut channel = None;
    let mut locales = Vec::new();
    let mut fallback_stale = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--channel" if i + 1 < args.len() => {
                match args[i + 1].as_str() {
                    "development" => channel = Some(Channel::Development),
                    "production" => channel = Some(Channel::Production),
                    other => return Err(format!("Unknown channel: {}", other)),
                }
                i += 2;
            }
            "--locale" if i + 1 < args.len() => {
                locales.push(args[i + 1].clone());
                i += 2;
            }
            "--fallback-stale" => {
                fallback_stale = true;
                i += 1;
            }
            other => return Err(format!("Unknown argument: {}", other)),
        }
    }

    let ch = channel.ok_or_else(|| "Missing required --channel argument".to_string())?;
    Ok((catalog_dir, ch, locales, fallback_stale))
}

fn run_targets(args: &[String], stderr: &mut dyn Write) -> i32 {
    let registry = match LocaleRegistry::embedded() {
        Ok(r) => r,
        Err(fault) => {
            let _ = writeln!(stderr, "{}", fault);
            return 1;
        }
    };
    run_targets_with_stderr(args, &registry, stderr)
}

#[cfg(test)]
pub(crate) fn run_targets_with(args: &[String], registry: &LocaleRegistry) -> i32 {
    let mut stderr = io::stderr();
    run_targets_with_stderr(args, registry, &mut stderr)
}

fn run_targets_with_stderr(
    args: &[String],
    registry: &LocaleRegistry,
    stderr: &mut dyn Write,
) -> i32 {
    let mut catalog_dir = None;
    let mut channel = None;
    let mut locales = Vec::new();
    let mut out_dir = None;
    let mut targets = Vec::new();
    let mut include_cases = true;
    let mut fallback_stale = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--channel" if i + 1 < args.len() => {
                match args[i + 1].as_str() {
                    "development" => channel = Some(Channel::Development),
                    "production" => channel = Some(Channel::Production),
                    other => {
                        let _ = writeln!(stderr, "Unknown channel: {}", other);
                        return 1;
                    }
                }
                i += 2;
            }
            "--locale" if i + 1 < args.len() => {
                locales.push(args[i + 1].clone());
                i += 2;
            }
            "--fallback-stale" => {
                fallback_stale = true;
                i += 1;
            }
            "--no-cases" => {
                include_cases = false;
                i += 1;
            }
            "--out" if i + 1 < args.len() => {
                out_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--target" if i + 1 < args.len() => {
                match crate::target::Target::parse(&args[i + 1]) {
                    Some(t) => targets.push(t),
                    None => {
                        let _ = writeln!(stderr, "Unknown target: {}", args[i + 1]);
                        return 1;
                    }
                }
                i += 2;
            }
            arg if !arg.starts_with("--") && catalog_dir.is_none() => {
                catalog_dir = Some(PathBuf::from(arg));
                i += 1;
            }
            other => {
                let _ = writeln!(stderr, "Unknown argument: {}", other);
                return 1;
            }
        }
    }

    let cat_path = match catalog_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing catalog directory");
            return 1;
        }
    };
    let ch = match channel {
        Some(c) => c,
        None => {
            let _ = writeln!(stderr, "Missing required --channel argument");
            return 1;
        }
    };
    let out_path = match out_dir {
        Some(p) => p,
        None => {
            let _ = writeln!(stderr, "Missing required --out argument");
            return 1;
        }
    };
    if targets.is_empty() {
        let _ = writeln!(stderr, "At least one --target is required");
        return 1;
    }

    let catalog = match LoadedCatalog::load_with_registry_for_locales(
        &cat_path,
        ch,
        &locales,
        registry.clone(),
        fallback_stale,
    ) {
        Ok(c) => c,
        Err(faults) => {
            for f in faults {
                let _ = writeln!(stderr, "{}", f);
            }
            return 1;
        }
    };

    if let Err(faults) = crate::target::publish::publish_with_cases_option(
        &catalog,
        ch,
        &locales,
        &targets,
        &out_path,
        include_cases,
    ) {
        for f in faults {
            let _ = writeln!(stderr, "{}", f);
        }
        return 1;
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CLI_TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            let pid = std::process::id();
            loop {
                let n = CLI_TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!("i18n-cli-test-{label}-{pid}-{n}"));
                match fs::create_dir(&path) {
                    Ok(()) => return Self { path },
                    Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(err) => panic!("create temp dir {}: {err}", path.display()),
                }
            }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn synth_fixture_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/synth")
    }

    fn copy_dir_recursive(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).expect("create dir");
        for entry in fs::read_dir(src).expect("read dir") {
            let entry = entry.expect("dir entry");
            let from = entry.path();
            let to = dst.join(entry.file_name());
            if entry.file_type().expect("file type").is_dir() {
                copy_dir_recursive(&from, &to);
            } else {
                fs::copy(&from, &to).expect("copy file");
            }
        }
    }

    fn invoke(args: &[&str]) -> (i32, String, String) {
        let mut argv: Vec<OsString> = Vec::with_capacity(args.len() + 1);
        argv.push(OsString::from("i18n-catalog"));
        argv.extend(args.iter().map(OsString::from));
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = run_with_io(argv, &mut stdout, &mut stderr);
        (
            code,
            String::from_utf8(stdout).expect("utf8 stdout"),
            String::from_utf8(stderr).expect("utf8 stderr"),
        )
    }

    #[test]
    fn top_level_help_forms_are_identical_and_list_all_subcommands() {
        let forms: &[&[&str]] = &[
            &["--help"],
            &["-h"],
            &["help"],
            &["help", "--help"],
            &["help", "-h"],
        ];

        let mut baseline: Option<String> = None;
        for form in forms {
            let (code, stdout, stderr) = invoke(form);
            assert_eq!(code, 0, "form {form:?} must exit 0");
            assert!(
                stderr.is_empty(),
                "form {form:?} stderr must be empty: {stderr}"
            );
            for spec in SUBCOMMANDS {
                assert!(
                    stdout.contains(spec.synopsis),
                    "top-level help missing synopsis for {}",
                    spec.name
                );
            }
            if let Some(ref expected) = baseline {
                assert_eq!(&stdout, expected, "form {form:?} differed from --help");
            } else {
                baseline = Some(stdout);
            }
        }
    }

    #[test]
    fn all_subcommands_honor_help_flags_and_help_subcommand() {
        let expected_names: &[(&str, &[&str])] = &[
            ("compile", &["--channel", "--locale", "--fallback-stale"]),
            ("emit", &["--channel", "--out"]),
            ("history", &["<catalog>"]),
            ("retire", &["--id", "--replacement"]),
            ("lock", &["--acknowledge", "--id", "--ids-file"]),
            ("pseudo", &["--out"]),
            ("coverage", &["--channel", "--locale", "--fallback-stale"]),
            ("status", &["--locale", "--ids-file", "--json"]),
            ("import", &["<bundle>", "--dest"]),
            ("export", &["<catalog>", "--out"]),
            ("targets", &["--channel", "--out", "--target"]),
        ];
        assert_eq!(SUBCOMMANDS.len(), expected_names.len());

        let (_, top_level_out, _) = invoke(&["--help"]);

        for (name, required_tokens) in expected_names {
            let spec = find_subcommand(name).expect("registered subcommand");
            let (c_long, out_long, err_long) = invoke(&[name, "--help"]);
            let (c_short, out_short, err_short) = invoke(&[name, "-h"]);
            let (c_cmd, out_cmd, err_cmd) = invoke(&["help", name]);

            assert_eq!(c_long, 0, "{name} --help must exit 0");
            assert_eq!(c_short, 0, "{name} -h must exit 0");
            assert_eq!(c_cmd, 0, "help {name} must exit 0");
            assert!(err_long.is_empty(), "{name} --help stderr: {err_long}");
            assert!(err_short.is_empty(), "{name} -h stderr: {err_short}");
            assert!(err_cmd.is_empty(), "help {name} stderr: {err_cmd}");

            assert_eq!(out_long, out_short, "{name} --help and -h must match");
            assert_eq!(
                out_long, out_cmd,
                "{name} --help and help {name} must match"
            );
            assert_ne!(
                out_long, top_level_out,
                "{name} help must differ from top-level"
            );

            let expected_usage = format!("i18n-catalog {}", spec.synopsis);
            assert!(
                out_long.contains(&expected_usage),
                "{name} help missing synopsis: {out_long}"
            );
            for token in *required_tokens {
                assert!(
                    out_long.contains(token),
                    "{name} help missing token {token}: {out_long}"
                );
            }
            for sibling in SUBCOMMANDS {
                if sibling.name != *name {
                    assert!(
                        !out_long.contains(sibling.synopsis),
                        "{name} help must omit sibling synopsis for {}",
                        sibling.name
                    );
                }
            }
        }
    }

    #[test]
    fn readonly_subcommands_short_circuit_help_before_loading_or_parsing() {
        for name in ["compile", "coverage", "status"] {
            let (_, expected, _) = invoke(&["help", name]);
            for flag in ["--help", "-h"] {
                let (code, stdout, stderr) =
                    invoke(&[name, "/nonexistent/i18n/catalog", "--bogus", flag]);
                assert_eq!(code, 0, "{name} with {flag} must exit 0");
                assert_eq!(
                    stdout, expected,
                    "{name} with {flag} must print subcommand help"
                );
                assert!(stderr.is_empty(), "{name} with {flag} stderr: {stderr}");
            }
        }
    }

    #[test]
    fn mutating_subcommands_do_no_work_on_help_with_negative_twins() {
        let root = TempDir::new("no-work");

        // 1. history: add an unrecorded message so omitting help actually appends to history.json.
        {
            let cat = root.path().join("history-cat");
            copy_dir_recursive(&synth_fixture_dir(), &cat);
            let src_ftl = cat.join("source/en.ftl");
            let mut ftl = fs::read_to_string(&src_ftl).unwrap();
            ftl.push_str("\nsynth.notes.added = Added synthetic sentence.\n");
            fs::write(&src_ftl, ftl).unwrap();
            fs::copy(
                cat.join("meta/synth.notes.plain.json"),
                cat.join("meta/synth.notes.added.json"),
            )
            .unwrap();
            let history_path = cat.join("history.json");
            let before = fs::read(&history_path).unwrap();
            let cat_str = cat.to_str().unwrap();
            let (_, expected, _) = invoke(&["help", "history"]);

            for flag in ["--help", "-h"] {
                let (code, stdout, stderr) = invoke(&["history", cat_str, flag]);
                assert_eq!(code, 0);
                assert_eq!(stdout, expected);
                assert!(stderr.is_empty());
                assert_eq!(
                    fs::read(&history_path).unwrap(),
                    before,
                    "history {flag} mutated history.json"
                );
            }

            let (code, _, stderr) = invoke(&["history", cat_str]);
            assert_eq!(code, 0, "history negative twin failed: {stderr}");
            let after = fs::read(&history_path).unwrap();
            assert_ne!(
                after, before,
                "history negative twin must mutate history.json"
            );
            assert!(String::from_utf8_lossy(&after).contains("synth.notes.added"));
        }

        // 2. retire: real untombstoned ID so omitting help tombstones it in history.json.
        {
            let cat = root.path().join("retire-cat");
            copy_dir_recursive(&synth_fixture_dir(), &cat);
            let history_path = cat.join("history.json");
            let before = fs::read(&history_path).unwrap();
            let cat_str = cat.to_str().unwrap();
            let (_, expected, _) = invoke(&["help", "retire"]);

            for flag in ["--help", "-h"] {
                let (code, stdout, stderr) =
                    invoke(&["retire", cat_str, "--id", "synth.notes.plain", flag]);
                assert_eq!(code, 0);
                assert_eq!(stdout, expected);
                assert!(stderr.is_empty());
                assert_eq!(
                    fs::read(&history_path).unwrap(),
                    before,
                    "retire {flag} mutated history.json"
                );
            }

            let (code, _, stderr) = invoke(&["retire", cat_str, "--id", "synth.notes.plain"]);
            assert_eq!(code, 0, "retire negative twin failed: {stderr}");
            let after = fs::read(&history_path).unwrap();
            assert_ne!(
                after, before,
                "retire negative twin must mutate history.json"
            );
            let reg = HistoryRegistry::load_from_file(&history_path).unwrap();
            assert!(
                reg.records
                    .iter()
                    .any(|r| r.id == "synth.notes.plain" && r.tombstone),
                "retire negative twin must tombstone synth.notes.plain"
            );
        }

        // 3. lock: modify source text so omitting help rewrites source-lock.json.
        {
            let cat = root.path().join("lock-cat");
            copy_dir_recursive(&synth_fixture_dir(), &cat);
            let src_ftl = cat.join("source/en.ftl");
            let ftl = fs::read_to_string(&src_ftl)
                .unwrap()
                .replace("A synthetic sentence.", "An updated synthetic sentence.");
            fs::write(&src_ftl, ftl).unwrap();
            let lock_path = cat.join("source-lock.json");
            let before = fs::read(&lock_path).unwrap();
            let cat_str = cat.to_str().unwrap();
            let (_, expected, _) = invoke(&["help", "lock"]);

            for flag in ["--help", "-h"] {
                let (code, stdout, stderr) = invoke(&["lock", cat_str, flag]);
                assert_eq!(code, 0);
                assert_eq!(stdout, expected);
                assert!(stderr.is_empty());
                assert_eq!(
                    fs::read(&lock_path).unwrap(),
                    before,
                    "lock {flag} mutated source-lock.json"
                );
            }

            let (code, _, stderr) = invoke(&["lock", cat_str]);
            assert_eq!(code, 0, "lock negative twin failed: {stderr}");
            assert_ne!(
                fs::read(&lock_path).unwrap(),
                before,
                "lock negative twin must mutate source-lock.json"
            );
        }

        // 4. emit: nonexistent --out file.
        {
            let cat = root.path().join("emit-cat");
            copy_dir_recursive(&synth_fixture_dir(), &cat);
            let out_file = root.path().join("emitted.json");
            let cat_str = cat.to_str().unwrap();
            let out_str = out_file.to_str().unwrap();
            let (_, expected, _) = invoke(&["help", "emit"]);

            for flag in ["--help", "-h"] {
                let (code, stdout, stderr) = invoke(&[
                    "emit",
                    cat_str,
                    "--channel",
                    "development",
                    "--out",
                    out_str,
                    flag,
                ]);
                assert_eq!(code, 0);
                assert_eq!(stdout, expected);
                assert!(stderr.is_empty());
                assert!(!out_file.exists(), "emit {flag} created output file");
            }

            let (code, _, stderr) = invoke(&[
                "emit",
                cat_str,
                "--channel",
                "development",
                "--out",
                out_str,
            ]);
            assert_eq!(code, 0, "emit negative twin failed: {stderr}");
            assert!(out_file.is_file() && fs::metadata(&out_file).unwrap().len() > 0);
        }

        // 5. pseudo: nonexistent --out dir plus flag-value collisions (--out --help / --out -h).
        {
            let cat = root.path().join("pseudo-cat");
            copy_dir_recursive(&synth_fixture_dir(), &cat);
            let out_dir = root.path().join("pseudo-out");
            let cat_str = cat.to_str().unwrap();
            let out_str = out_dir.to_str().unwrap();
            let (_, expected, _) = invoke(&["help", "pseudo"]);

            for args in [
                vec!["pseudo", cat_str, "--out", out_str, "--help"],
                vec!["pseudo", cat_str, "--out", out_str, "-h"],
                vec!["pseudo", cat_str, "--out", "--help"],
                vec!["pseudo", cat_str, "--out", "-h"],
            ] {
                let (code, stdout, stderr) = invoke(&args);
                assert_eq!(code, 0, "args {args:?}");
                assert_eq!(stdout, expected);
                assert!(stderr.is_empty());
                assert!(!out_dir.exists(), "pseudo created out_dir for {args:?}");
                assert!(!Path::new("--help").exists());
                assert!(!Path::new("-h").exists());
            }

            let (code, _, stderr) = invoke(&["pseudo", cat_str, "--out", out_str]);
            assert_eq!(code, 0, "pseudo negative twin failed: {stderr}");
            assert!(out_dir.is_dir() && fs::read_dir(&out_dir).unwrap().next().is_some());
        }

        // 6. export and 7. import: real exported bundle + flag-value collisions.
        {
            let cat = root.path().join("export-cat");
            copy_dir_recursive(&synth_fixture_dir(), &cat);
            let bundle_dir = root.path().join("exported-bundle");
            let cat_str = cat.to_str().unwrap();
            let bundle_str = bundle_dir.to_str().unwrap();
            let (_, expected_export, _) = invoke(&["help", "export"]);

            for args in [
                vec!["export", cat_str, "--out", bundle_str, "--help"],
                vec!["export", cat_str, "--out", bundle_str, "-h"],
                vec!["export", cat_str, "--out", "--help"],
                vec!["export", cat_str, "--out", "-h"],
            ] {
                let (code, stdout, stderr) = invoke(&args);
                assert_eq!(code, 0, "args {args:?}");
                assert_eq!(stdout, expected_export);
                assert!(stderr.is_empty());
                assert!(!bundle_dir.exists(), "export created dir for {args:?}");
                assert!(!Path::new("--help").exists());
                assert!(!Path::new("-h").exists());
            }

            let (code, _, stderr) = invoke(&["export", cat_str, "--out", bundle_str]);
            assert_eq!(code, 0, "export negative twin failed: {stderr}");
            assert!(bundle_dir.is_dir() && fs::read_dir(&bundle_dir).unwrap().next().is_some());

            let import_dest = root.path().join("imported-cat");
            let dest_str = import_dest.to_str().unwrap();
            let (_, expected_import, _) = invoke(&["help", "import"]);

            for args in [
                vec!["import", bundle_str, "--dest", dest_str, "--help"],
                vec!["import", bundle_str, "--dest", dest_str, "-h"],
                vec!["import", bundle_str, "--dest", "--help"],
                vec!["import", bundle_str, "--dest", "-h"],
            ] {
                let (code, stdout, stderr) = invoke(&args);
                assert_eq!(code, 0, "args {args:?}");
                assert_eq!(stdout, expected_import);
                assert!(stderr.is_empty());
                assert!(!import_dest.exists(), "import created dest for {args:?}");
                assert!(!Path::new("--help").exists());
                assert!(!Path::new("-h").exists());
            }

            let (code, _, stderr) = invoke(&["import", bundle_str, "--dest", dest_str]);
            assert_eq!(code, 0, "import negative twin failed: {stderr}");
            assert!(import_dest.is_dir() && fs::read_dir(&import_dest).unwrap().next().is_some());
        }

        // 8. targets: nonexistent --out dir.
        {
            let cat = root.path().join("targets-cat");
            copy_dir_recursive(&synth_fixture_dir(), &cat);
            let out_dir = root.path().join("targets-out");
            let cat_str = cat.to_str().unwrap();
            let out_str = out_dir.to_str().unwrap();
            let (_, expected, _) = invoke(&["help", "targets"]);

            for flag in ["--help", "-h"] {
                let (code, stdout, stderr) = invoke(&[
                    "targets",
                    cat_str,
                    "--channel",
                    "development",
                    "--out",
                    out_str,
                    "--target",
                    "apple",
                    "--no-cases",
                    flag,
                ]);
                assert_eq!(code, 0);
                assert_eq!(stdout, expected);
                assert!(stderr.is_empty());
                assert!(!out_dir.exists(), "targets {flag} created output dir");
            }

            let (code, _, stderr) = invoke(&[
                "targets",
                cat_str,
                "--channel",
                "development",
                "--out",
                out_str,
                "--target",
                "apple",
                "--no-cases",
            ]);
            assert_eq!(code, 0, "targets negative twin failed: {stderr}");
            assert!(out_dir.is_dir() && fs::read_dir(&out_dir).unwrap().next().is_some());
        }
    }

    #[test]
    fn error_and_negative_controls_write_to_stderr_with_empty_stdout() {
        let root = TempDir::new("errors");
        let cat = root.path().join("cat");
        copy_dir_recursive(&synth_fixture_dir(), &cat);
        let cat_str = cat.to_str().unwrap();

        let (code, stdout, stderr) = invoke(&[]);
        assert_eq!(code, 1);
        assert!(stdout.is_empty(), "no-arg stdout must be empty: {stdout}");
        assert!(stderr.contains("USAGE:"));

        for args in [
            vec!["nope", "--help"],
            vec!["nope", "-h"],
            vec!["help", "nope"],
        ] {
            let (code, stdout, stderr) = invoke(&args);
            assert_eq!(code, 1, "args {args:?}");
            assert!(
                stdout.is_empty(),
                "stdout must be empty for {args:?}: {stdout}"
            );
            assert!(stderr.contains("Unknown command: nope"), "stderr: {stderr}");
            assert!(stderr.contains("USAGE:"), "stderr missing usage: {stderr}");
        }

        for args in [
            vec!["help", "status", "extra"],
            vec!["help", "--help", "extra"],
            vec!["help", "-h", "extra"],
        ] {
            let (code, stdout, stderr) = invoke(&args);
            assert_eq!(code, 1, "args {args:?}");
            assert!(
                stdout.is_empty(),
                "stdout must be empty for {args:?}: {stdout}"
            );
            assert!(
                stderr.contains("Usage: i18n-catalog help [COMMAND]"),
                "stderr: {stderr}"
            );
        }

        for args in [
            vec!["status", "--bogus"],
            vec!["compile", cat_str, "--bogus"],
            vec!["targets", cat_str, "--bogus"],
        ] {
            let (code, stdout, stderr) = invoke(&args);
            assert_eq!(code, 1, "args {args:?}");
            assert!(
                stdout.is_empty(),
                "stdout must be empty for {args:?}: {stdout}"
            );
            assert!(
                stderr.contains("Unknown argument: --bogus"),
                "stderr for {args:?}: {stderr}"
            );
        }
    }

    #[test]
    fn valid_subcommands_with_help_and_dash_h_substrings_in_paths_execute_normally() {
        let root = TempDir::new("valid-controls");
        let cat = root.path().join("i18n-help-h-cat");
        copy_dir_recursive(&synth_fixture_dir(), &cat);
        let cat_str = cat.to_str().unwrap();

        let (code, stdout, stderr) = invoke(&["compile", cat_str, "--channel", "development"]);
        assert_eq!(code, 0, "compile failed: {stderr}");
        assert!(stdout.is_empty());
        assert!(stderr.is_empty());

        let (_, coverage_help, _) = invoke(&["help", "coverage"]);
        let (code, stdout, stderr) = invoke(&["coverage", cat_str, "--channel", "development"]);
        assert_eq!(code, 0, "coverage failed: {stderr}");
        assert!(stderr.is_empty());
        assert!(
            !stdout.is_empty(),
            "coverage must write report to injected stdout"
        );
        assert_ne!(stdout, coverage_help);

        let (code, stdout, stderr) = invoke(&["status", cat_str, "--locale", "en-x-synth"]);
        assert_eq!(code, 0, "status failed: {stderr}");
        assert!(stderr.is_empty());
        assert!(
            stdout.contains("Locale: en-x-synth"),
            "status must write report to injected stdout: {stdout}"
        );
    }
}
