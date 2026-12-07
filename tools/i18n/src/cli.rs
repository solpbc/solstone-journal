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

pub fn run<I>(args: I) -> i32
where
    I: IntoIterator<Item = OsString>,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|s| s.to_string_lossy().to_string())
        .collect();

    if args.len() < 2 {
        print_usage();
        return 1;
    }

    match args[1].as_str() {
        "--help" | "-h" | "help" => {
            print_usage();
            0
        }
        "compile" => run_compile(&args[2..]),
        "emit" => run_emit(&args[2..]),
        "history" => run_history(&args[2..]),
        "retire" => run_retire(&args[2..]),
        "lock" => run_lock(&args[2..]),
        "pseudo" => run_pseudo(&args[2..]),
        "coverage" => run_coverage(&args[2..]),
        "status" => run_status(&args[2..]),
        "import" => run_import(&args[2..]),
        "export" => run_export(&args[2..]),
        "targets" => run_targets(&args[2..]),
        unknown => {
            eprintln!("Unknown command: {}", unknown);
            print_usage();
            1
        }
    }
}

fn print_usage() {
    println!(
        "i18n-catalog - Compiler, validator, and packager for translation catalogs\n\n\
         USAGE:\n\
         i18n-catalog <COMMAND> [OPTIONS]\n\n\
         COMMANDS:\n\
         compile <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale]\n\
         emit <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale] --out <file>\n\
         history <catalog>\n\
         retire <catalog> --id <id> [--replacement <id>]\n\
         lock <catalog> [--acknowledge <locale> [--id <id> | --ids-file <path>]]\n\
         pseudo <catalog> --out <dir>\n\
         coverage <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale]\n\
         status <catalog> --locale <tag> [--ids-file <path>] [--json]\n\
         import <bundle> --dest <dir>\n\
         export <catalog> --out <dir>\n\
         targets <catalog> --channel <development|production> [--locale <tag>...] [--fallback-stale] --out <dir> [--no-cases] --target <rust|esm|classic|apple|android|webextension|gettext> [--target ...]\n"
    );
}

fn run_compile(args: &[String]) -> i32 {
    let (catalog_dir, channel, locales, fallback_stale) = match parse_channel_and_locale_args(args)
    {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}", e);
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
                eprintln!("{}", f);
            }
            1
        }
    }
}

fn run_emit(args: &[String]) -> i32 {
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
            eprintln!("Missing required --out argument");
            return 1;
        }
    };

    let (catalog_dir, channel, locales, fallback_stale) = match parse_channel_and_locale_args(&rest)
    {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}", e);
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
                eprintln!("{}", f);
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
                eprintln!("{}", f);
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
            eprintln!("Serialization error: {}", e);
            return 1;
        }
    };
    ir_json.push('\n');

    if let Err(f) = atomic_write_file(&out_path, ir_json.as_bytes()) {
        eprintln!("{}", f);
        return 1;
    }

    0
}

fn run_history(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("Usage: i18n-catalog history <catalog>");
        return 1;
    }
    let catalog_dir = Path::new(&args[0]);
    if let Err(f) = update_history(catalog_dir) {
        for fault in f {
            eprintln!("{}", fault);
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

fn run_retire(args: &[String]) -> i32 {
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
            eprintln!("Missing catalog directory");
            return 1;
        }
    };
    let target_id = match id_to_retire {
        Some(id) => id,
        None => {
            eprintln!("Missing --id parameter");
            return 1;
        }
    };

    let history_path = catalog_path.join("history.json");
    let mut reg = match HistoryRegistry::load_from_file(&history_path) {
        Ok(r) => r,
        Err(f) => {
            eprintln!("{}", f);
            return 1;
        }
    };

    if let Some(rep) = &replacement_id {
        let ns = rep.rsplit_once('.').map(|(p, _)| p).unwrap_or("");
        if let Err(rule) = validate_message_id(rep, ns) {
            eprintln!("*:*:{}", rule);
            return 1;
        }
        if rep == &target_id {
            eprintln!("*:*:invalid-replacement");
            return 1;
        }
        if let Some(r_rec) = reg.records.iter().find(|r| &r.id == rep)
            && r_rec.tombstone
        {
            eprintln!("*:*:tombstone-reuse");
            return 1;
        }
    }

    let record = match reg.records.iter_mut().find(|r| r.id == target_id) {
        Some(r) => r,
        None => {
            eprintln!("*:*:message-not-found");
            return 1;
        }
    };

    record.tombstone = true;
    record.replacement = replacement_id;

    if let Err(f) = reg.save_to_file(&history_path) {
        eprintln!("{}", f);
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

fn run_lock(args: &[String]) -> i32 {
    let mut stderr = io::stderr();
    let registry = match LocaleRegistry::embedded() {
        Ok(r) => r,
        Err(f) => {
            let _ = writeln!(stderr, "{}", f);
            return 1;
        }
    };
    run_lock_with(args, &registry, &mut stderr)
}

pub(crate) fn run_lock_with(
    args: &[String],
    registry: &LocaleRegistry,
    stderr: &mut dyn Write,
) -> i32 {
    let mut catalog_dir = None;
    let mut ack_locale = None;
    let mut scoped_ids: Option<HashSet<String>> = None;
    let mut ids_files: Vec<PathBuf> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        if args[i] == "--acknowledge" && i + 1 < args.len() {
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
                "Usage: i18n-catalog lock <catalog> [--acknowledge <locale> [--id <id> | --ids-file <path>]]"
            );
            return 1;
        }
    }

    let catalog_dir = match catalog_dir {
        Some(d) => d,
        None => {
            let _ = writeln!(
                stderr,
                "Usage: i18n-catalog lock <catalog> [--acknowledge <locale> [--id <id> | --ids-file <path>]]"
            );
            return 1;
        }
    };

    if (scoped_ids.is_some() || !ids_files.is_empty()) && ack_locale.is_none() {
        let _ = writeln!(stderr, "--id and --ids-file require --acknowledge <locale>");
        return 1;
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

    let existing_lock = if lock_path.exists() {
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
        lock_version: 1,
        messages: new_messages,
    };

    if let Err(f) = lock.save_to_file(&lock_path) {
        let _ = writeln!(stderr, "{}", f);
        return 1;
    }

    0
}

fn run_pseudo(args: &[String]) -> i32 {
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
            eprintln!("Missing catalog directory");
            return 1;
        }
    };
    let out_path = match out_dir {
        Some(p) => p,
        None => {
            eprintln!("Missing --out argument");
            return 1;
        }
    };

    let loaded = match LoadedCatalog::load_source(&cat_path) {
        Ok(c) => c,
        Err(faults) => {
            for f in faults {
                eprintln!("{}", f);
            }
            return 1;
        }
    };

    if let Err(f) = write_pseudo_locales(&loaded.source_messages, &out_path) {
        eprintln!("{}", f);
        return 1;
    }

    0
}

fn run_coverage(args: &[String]) -> i32 {
    let (catalog_dir, channel, locales, fallback_stale) = match parse_channel_and_locale_args(args)
    {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}", e);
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
                eprintln!("{}", f);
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
                eprintln!("{}", f);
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

    print!("{}", report.format_stdout());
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

fn run_status(args: &[String]) -> i32 {
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    let registry = match LocaleRegistry::embedded() {
        Ok(r) => r,
        Err(f) => {
            let _ = writeln!(stderr, "{}", f);
            return 1;
        }
    };
    run_status_with(args, &registry, &mut stdout, &mut stderr)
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
            "Usage: i18n-catalog status <catalog> --locale <tag> [--ids-file <path>] [--json]"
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

fn run_import(args: &[String]) -> i32 {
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
            eprintln!("Missing bundle directory");
            return 1;
        }
    };
    let dest_path = match dest_dir {
        Some(p) => p,
        None => {
            eprintln!("Missing --dest directory");
            return 1;
        }
    };

    if let Err(f) = import_bundle(&bundle_path, &dest_path) {
        eprintln!("{}", f);
        return 1;
    }
    0
}

fn run_export(args: &[String]) -> i32 {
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
            eprintln!("Missing catalog directory");
            return 1;
        }
    };
    let out_path = match out_dir {
        Some(p) => p,
        None => {
            eprintln!("Missing --out directory");
            return 1;
        }
    };

    if let Err(f) = export_bundle(&cat_path, &out_path) {
        eprintln!("{}", f);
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

fn run_targets(args: &[String]) -> i32 {
    let registry = match LocaleRegistry::embedded() {
        Ok(r) => r,
        Err(fault) => {
            eprintln!("{}", fault);
            return 1;
        }
    };
    run_targets_with(args, &registry)
}

pub(crate) fn run_targets_with(args: &[String], registry: &LocaleRegistry) -> i32 {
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
                        eprintln!("Unknown channel: {}", other);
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
                        eprintln!("Unknown target: {}", args[i + 1]);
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
                eprintln!("Unknown argument: {}", other);
                return 1;
            }
        }
    }

    let cat_path = match catalog_dir {
        Some(p) => p,
        None => {
            eprintln!("Missing catalog directory");
            return 1;
        }
    };
    let ch = match channel {
        Some(c) => c,
        None => {
            eprintln!("Missing required --channel argument");
            return 1;
        }
    };
    let out_path = match out_dir {
        Some(p) => p,
        None => {
            eprintln!("Missing required --out argument");
            return 1;
        }
    };
    if targets.is_empty() {
        eprintln!("At least one --target is required");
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
                eprintln!("{}", f);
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
            eprintln!("{}", f);
        }
        return 1;
    }

    0
}
