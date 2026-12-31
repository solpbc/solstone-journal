// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::admit::{ParsedMessage, parse_ftl_resource, validate_admitted_message};
use crate::catalog::LoadedCatalog;
use crate::cli::update_history;
use crate::coverage::{CoverageCell, CoverageReport};
use crate::ir::build_ir;
use crate::locale::{LocaleRegistry, NamespaceEntry, resolve_namespace_owner};
use crate::metadata::MessageMetadata;
use crate::model::{
    ArgumentSpec, Branch, ElementKind, PatternElement, ProtectedSlotSpec, SelectorSpec,
};
use crate::pseudo::{generate_pseudo_ftl, transform_ar_xb, transform_en_xa};
use crate::scalar::{
    CARDINAL_MAX, CARDINAL_MIN, INTEGER_MAX, INTEGER_MIN, check_scalar_value,
    validate_numeric_bounds,
};
use crate::vocab::{Channel, FormatIntent, NumericStyle, ProtectedSlotKind, ScalarType};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let pid = std::process::id();
    loop {
        let count = TEST_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("i18n-test-{}-{}-{}", prefix, pid, count));
        match fs::create_dir(&p) {
            Ok(()) => return p,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("create test directory: {error}"),
        }
    }
}

#[test]
fn stage_collision_preserves_preexisting_directory_and_symlink_target() {
    let root = unique_temp_dir("owned-stage");
    let counter = AtomicU64::new(0);
    let foreign = crate::bundle::staging_path(&root, "bundle", 0);
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"foreign bytes").unwrap();
    let own = crate::bundle::unique_stage_dir(&root, "bundle", &counter).unwrap();
    assert_ne!(own, foreign);
    assert_eq!(counter.load(Ordering::Relaxed), 2);
    assert_eq!(
        fs::read(foreign.join("sentinel")).unwrap(),
        b"foreign bytes"
    );
    #[cfg(unix)]
    {
        let target = root.join("target");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("sentinel"), b"symlink target").unwrap();
        let next = counter.load(Ordering::Relaxed);
        std::os::unix::fs::symlink(&target, crate::bundle::staging_path(&root, "bundle", next))
            .unwrap();
        let _new = crate::bundle::unique_stage_dir(&root, "bundle", &counter).unwrap();
        assert_eq!(counter.load(Ordering::Relaxed), next + 2);
        assert_eq!(
            fs::read(target.join("sentinel")).unwrap(),
            b"symlink target"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn ownership_is_checked_even_without_history() {
    let root = unique_temp_dir("ownership");
    copy_dir_recursive(&fixture_dir(), &root);
    let config_path = root.join("catalog.json");
    let mut config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&config_path).unwrap()).unwrap();
    config["history"] = serde_json::Value::Bool(false);
    fs::write(config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    for dir in ["source", "translations"] {
        for entry in fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            fs::write(
                &path,
                fs::read_to_string(&path)
                    .unwrap()
                    .replace("synth.notes.", "foreign.notes."),
            )
            .unwrap();
        }
    }
    for entry in fs::read_dir(root.join("meta")).unwrap() {
        let path = entry.unwrap().path();
        let name = path
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .replace("synth.notes.", "foreign.notes.");
        fs::rename(&path, root.join("meta").join(name)).unwrap();
    }
    let lock = root.join("source-lock.json");
    fs::write(
        &lock,
        fs::read_to_string(&lock)
            .unwrap()
            .replace("synth.notes.", "foreign.notes."),
    )
    .unwrap();
    let faults = crate::compile(&root, Channel::Production, None).unwrap_err();
    assert!(faults.iter().any(|fault| fault.rule == "owner-conflict"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn root_prefix_ownership_covers_descendant_namespaces_and_respects_overrides() {
    let root = unique_temp_dir("root-prefix-owner");
    copy_dir_recursive(&fixture_dir(), &root);
    let mut registry = LocaleRegistry::embedded().unwrap();
    registry.namespaces = vec![
        NamespaceEntry {
            namespace: "synth".into(),
            owner: "synth".into(),
        },
        NamespaceEntry {
            namespace: "synth.override".into(),
            owner: "override-owner".into(),
        },
    ];
    let owners = registry.get_namespace_owners();
    assert_eq!(resolve_namespace_owner(&owners, "synth"), Some("synth"));
    assert_eq!(
        resolve_namespace_owner(&owners, "synth.notes"),
        Some("synth")
    );
    assert_eq!(
        resolve_namespace_owner(&owners, "synth.notes.deep"),
        Some("synth")
    );
    assert_eq!(
        resolve_namespace_owner(&owners, "synth.override.leaf"),
        Some("override-owner")
    );
    assert_eq!(resolve_namespace_owner(&owners, "foreign.notes"), None);
    LoadedCatalog::load_with_registry(&root, Channel::Production, None, registry).unwrap();
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn excluded_locale_approval_does_not_block_selected_channel() {
    let root = unique_temp_dir("approval-channel");
    copy_dir_recursive(&fixture_dir(), &root);
    let path = root.join("meta/synth.notes.plain.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    meta["approval"]["locale"] = serde_json::Value::String("en-XA".into());
    fs::write(&path, serde_json::to_vec(&meta).unwrap()).unwrap();
    let mut registry = LocaleRegistry::embedded().unwrap();
    registry
        .bundles
        .iter_mut()
        .find(|bundle| bundle.id == "synth-app")
        .unwrap()
        .locales
        .push("en-XA".into());
    let catalog =
        LoadedCatalog::load_with_registry(&root, Channel::Production, None, registry).unwrap();
    assert!(!catalog.translations.contains_key("en-XA"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn selector_argument_types_and_enum_identity_are_consistent() {
    let examples = [
        (
            include_str!("../fixtures/synth/meta/synth.notes.count.json"),
            "string",
        ),
        (
            include_str!("../fixtures/synth/meta/synth.notes.kind.json"),
            "boolean",
        ),
    ];
    for (raw, bad_type) in examples {
        let mut value: serde_json::Value = serde_json::from_str(raw).unwrap();
        value["arguments"][0]["type"] = serde_json::Value::String(bad_type.into());
        for field in ["numeric_style", "min", "max"] {
            value["arguments"][0][field] = serde_json::Value::Null;
        }
        let fault = MessageMetadata::parse("synth.notes.control", &value.to_string()).unwrap_err();
        assert_eq!(fault.rule, "selector-type");
    }
    let mut value: serde_json::Value = serde_json::from_str(examples[1].0).unwrap();
    let values = value["selector"]["enum_values"].as_array_mut().unwrap();
    values.push(values[0].clone());
    let fault = MessageMetadata::parse("synth.notes.control", &value.to_string()).unwrap_err();
    assert_eq!(fault.rule, "duplicate-enum-value");
}

#[test]
fn lock_refresh_preserves_unreadable_or_unsupported_provenance() {
    let root = unique_temp_dir("invalid-lock");
    copy_dir_recursive(&fixture_dir(), &root);
    let path = root.join("source-lock.json");
    let baseline: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let mut unsupported = baseline.clone();
    unsupported["lock_version"] = serde_json::Value::from(999);
    let mut duplicate_message = baseline.clone();
    let messages = duplicate_message["messages"].as_array_mut().unwrap();
    messages.push(messages[0].clone());
    let mut duplicate_ack = baseline;
    let locales = duplicate_ack["messages"][0]["locales"]
        .as_array_mut()
        .unwrap();
    locales.push(locales[0].clone());
    for bytes in [
        b"{ invalid lock".to_vec(),
        serde_json::to_vec(&unsupported).unwrap(),
        serde_json::to_vec(&duplicate_message).unwrap(),
        serde_json::to_vec(&duplicate_ack).unwrap(),
    ] {
        fs::write(&path, &bytes).unwrap();
        assert_eq!(
            crate::cli::run([
                "i18n-catalog".into(),
                "lock".into(),
                root.as_os_str().to_owned()
            ]),
            1
        );
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn registry_refuses_ambiguous_or_missing_locale_membership() {
    let base: serde_json::Value = serde_json::from_str(include_str!("../locales.json")).unwrap();
    for (field, rule) in [
        ("locales", "duplicate-locale"),
        ("bundles", "duplicate-bundle"),
    ] {
        let mut value = base.clone();
        let entries = value[field].as_array_mut().unwrap();
        entries.push(entries[0].clone());
        assert_eq!(
            LocaleRegistry::load(&value.to_string()).unwrap_err().rule,
            rule
        );
    }
    let mut unknown = base.clone();
    unknown["bundles"][0]["locales"] = serde_json::json!(["unknown-locale"]);
    assert_eq!(
        LocaleRegistry::load(&unknown.to_string()).unwrap_err().rule,
        "unknown-locale"
    );
    let mut duplicate = base;
    let tags = duplicate["bundles"][0]["locales"].as_array_mut().unwrap();
    tags.push(tags[0].clone());
    assert_eq!(
        LocaleRegistry::load(&duplicate.to_string())
            .unwrap_err()
            .rule,
        "duplicate-locale-membership"
    );
}

#[test]
fn surfaces_are_required_and_distinct_from_bundle_membership() {
    let base: serde_json::Value = serde_json::from_str(include_str!(
        "../fixtures/synth/meta/synth.notes.plain.json"
    ))
    .unwrap();
    for bad in [
        serde_json::Value::Null,
        serde_json::json!([]),
        serde_json::json!([" "]),
        serde_json::json!(["one", "one"]),
    ] {
        let mut value = base.clone();
        value["surfaces"] = bad;
        assert!(MessageMetadata::parse("synth.notes.plain", &value.to_string()).is_err());
    }
    let meta = MessageMetadata::parse("synth.notes.plain", &base.to_string()).unwrap();
    assert_eq!(meta.surfaces, ["synthetic-fixture"]);
    assert_eq!(meta.bundles, ["synth-app"]);
}

#[test]
fn canonical_source_satisfies_its_locale_without_duplicate_translation_or_ack() {
    let root = unique_temp_dir("source-locale");
    copy_dir_recursive(&fixture_dir(), &root);
    assert!(!root.join("translations/en.ftl").exists());
    let mut registry = LocaleRegistry::embedded().unwrap();
    registry
        .locales
        .iter_mut()
        .find(|locale| locale.tag == "en")
        .unwrap()
        .production = crate::vocab::ReleaseState::Released;
    registry
        .bundles
        .iter_mut()
        .find(|bundle| bundle.id == "synth-app")
        .unwrap()
        .locales
        .push("en".into());
    let catalog =
        LoadedCatalog::load_with_registry(&root, Channel::Production, None, registry).unwrap();
    for (id, source) in &catalog.source_messages {
        assert_eq!(
            crate::freshness::compute_source_hash(source),
            crate::freshness::compute_source_hash(&catalog.translations["en"][id])
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn pseudo_generation_precedes_translation_readiness() {
    let root = unique_temp_dir("pseudo-bootstrap");
    copy_dir_recursive(&fixture_dir(), &root);
    fs::remove_dir_all(root.join("translations")).unwrap();
    assert!(crate::compile(&root, Channel::Production, None).is_err());
    let output = root.join("pseudos");
    assert_eq!(
        crate::cli::run([
            "i18n-catalog".into(),
            "pseudo".into(),
            root.as_os_str().to_owned(),
            "--out".into(),
            output.as_os_str().to_owned()
        ]),
        0
    );
    for locale in ["en-XA", "ar-XB"] {
        let text = fs::read_to_string(output.join(format!("{locale}.ftl"))).unwrap();
        assert!(
            !parse_ftl_resource(&text, locale)
                .unwrap()
                .messages
                .is_empty()
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn history_bootstrap_is_explicit_and_admits_source_before_reserving_ids() {
    let root = unique_temp_dir("history-bootstrap");
    copy_dir_recursive(&fixture_dir(), &root);
    let history = root.join("history.json");
    fs::remove_file(&history).unwrap();
    assert!(
        update_history(&root)
            .unwrap_err()
            .iter()
            .any(|fault| fault.rule == "history-missing")
    );
    assert!(!history.exists());
    let config_path = root.join("catalog.json");
    let mut config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&config_path).unwrap()).unwrap();
    config["history"] = serde_json::Value::Bool(false);
    fs::write(&config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    assert!(
        crate::compile(&root, Channel::Production, None)
            .unwrap_err()
            .iter()
            .any(|fault| fault.rule == "history-required")
    );
    let meta_path = root.join("meta/synth.notes.named.json");
    let original = fs::read(&meta_path).unwrap();
    let mut meta: serde_json::Value = serde_json::from_slice(&original).unwrap();
    meta["arguments"][0]["name"] = serde_json::Value::String("unused".into());
    fs::write(&meta_path, serde_json::to_vec(&meta).unwrap()).unwrap();
    assert!(
        update_history(&root)
            .unwrap_err()
            .iter()
            .any(|fault| fault.rule == "argument-parity")
    );
    assert!(!history.exists());
    fs::write(&meta_path, original).unwrap();
    update_history(&root).unwrap();
    config["history"] = serde_json::Value::Bool(true);
    fs::write(&config_path, serde_json::to_vec(&config).unwrap()).unwrap();
    crate::compile(&root, Channel::Production, None).unwrap();
    fs::remove_dir_all(root).unwrap();
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap().flatten() {
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("synth")
}

#[test]
fn test_fixture_compiles_cleanly() {
    let fix = fixture_dir();
    let res = crate::compile(&fix, Channel::Production, None);
    assert!(res.is_ok(), "Expected fixture to compile: {:?}", res.err());
}

#[test]
fn test_fixture_coverage_denominators() {
    let fix = fixture_dir();
    let cat = LoadedCatalog::load_and_validate(&fix, Channel::Production, None).unwrap();

    let mut bundle_locales = HashMap::new();
    bundle_locales.insert("synth-app".to_string(), vec!["en-x-synth".to_string()]);
    let mut message_bundles = HashMap::new();
    for (id, meta) in &cat.metadata {
        message_bundles.insert(id.clone(), meta.bundles.clone());
    }

    let report = CoverageReport::compute(
        &bundle_locales,
        &message_bundles,
        &cat.source_messages,
        &cat.translations,
        &HashSet::new(),
    );

    assert_eq!(report.messages_den, 8);
    assert_eq!(report.messages_num, 8);
    assert_eq!(report.branches_den, 4);
    assert_eq!(report.branches_num, 4);
    assert_eq!(report.slots_den, 6);
    assert_eq!(report.slots_num, 6);
    assert_eq!(report.cells.len(), 8);
    for cell in &report.cells {
        assert_eq!(cell.bundle, "synth-app");
        assert_eq!(cell.locale, "en-x-synth");
    }
}

#[test]
fn test_coverage_cells_with_two_bundles_and_two_locales() {
    let mut bundle_locales = HashMap::new();
    bundle_locales.insert("bundle-a".to_string(), vec!["loc-1".to_string()]);
    bundle_locales.insert(
        "bundle-b".to_string(),
        vec!["loc-1".to_string(), "loc-2".to_string()],
    );

    let mut message_bundles = HashMap::new();
    message_bundles.insert("msg1".to_string(), vec!["bundle-a".to_string()]);
    message_bundles.insert("msg2".to_string(), vec!["bundle-b".to_string()]);
    message_bundles.insert(
        "msg3".to_string(),
        vec!["bundle-a".to_string(), "bundle-b".to_string()],
    );

    let mut source_messages = HashMap::new();
    source_messages.insert(
        "msg1".to_string(),
        ParsedMessage {
            id: "msg1".to_string(),
            branches: vec![Branch {
                key: None,
                default: true,
                pattern: vec![PatternElement {
                    kind: ElementKind::Text,
                    value: "hello".to_string(),
                }],
            }],
            selector_var: None,
        },
    );
    source_messages.insert(
        "msg2".to_string(),
        ParsedMessage {
            id: "msg2".to_string(),
            branches: vec![
                Branch {
                    key: Some("one".to_string()),
                    default: false,
                    pattern: vec![],
                },
                Branch {
                    key: Some("other".to_string()),
                    default: true,
                    pattern: vec![],
                },
            ],
            selector_var: Some("n".to_string()),
        },
    );
    source_messages.insert(
        "msg3".to_string(),
        ParsedMessage {
            id: "msg3".to_string(),
            branches: vec![Branch {
                key: None,
                default: true,
                pattern: vec![],
            }],
            selector_var: None,
        },
    );

    let mut translations = HashMap::new();
    let mut loc1_map = HashMap::new();
    loc1_map.insert("msg1".to_string(), source_messages["msg1"].clone());
    // In loc-1, msg2 adds a CLDR category [few]
    loc1_map.insert(
        "msg2".to_string(),
        ParsedMessage {
            id: "msg2".to_string(),
            branches: vec![
                Branch {
                    key: Some("one".to_string()),
                    default: false,
                    pattern: vec![],
                },
                Branch {
                    key: Some("few".to_string()),
                    default: false,
                    pattern: vec![],
                },
                Branch {
                    key: Some("other".to_string()),
                    default: true,
                    pattern: vec![],
                },
            ],
            selector_var: Some("n".to_string()),
        },
    );
    loc1_map.insert("msg3".to_string(), source_messages["msg3"].clone());
    translations.insert("loc-1".to_string(), loc1_map);

    let mut loc2_map = HashMap::new();
    loc2_map.insert("msg2".to_string(), source_messages["msg2"].clone());
    loc2_map.insert("msg3".to_string(), source_messages["msg3"].clone());
    translations.insert("loc-2".to_string(), loc2_map);

    let report = CoverageReport::compute(
        &bundle_locales,
        &message_bundles,
        &source_messages,
        &translations,
        &HashSet::new(),
    );

    let expected_cells = vec![
        CoverageCell {
            bundle: "bundle-a".to_string(),
            locale: "loc-1".to_string(),
            message_id: "msg1".to_string(),
        },
        CoverageCell {
            bundle: "bundle-a".to_string(),
            locale: "loc-1".to_string(),
            message_id: "msg3".to_string(),
        },
        CoverageCell {
            bundle: "bundle-b".to_string(),
            locale: "loc-1".to_string(),
            message_id: "msg2".to_string(),
        },
        CoverageCell {
            bundle: "bundle-b".to_string(),
            locale: "loc-1".to_string(),
            message_id: "msg3".to_string(),
        },
        CoverageCell {
            bundle: "bundle-b".to_string(),
            locale: "loc-2".to_string(),
            message_id: "msg2".to_string(),
        },
        CoverageCell {
            bundle: "bundle-b".to_string(),
            locale: "loc-2".to_string(),
            message_id: "msg3".to_string(),
        },
    ];
    assert_eq!(report.cells, expected_cells);
    assert_eq!(report.branches_den, 4);
    assert_eq!(report.branches_num, 4);
    assert!(report.branches_num <= report.branches_den);
}

#[test]
fn test_raw_dotted_fluent_rejected() {
    let raw = "synth.notes.plain = A synthetic sentence.\n";
    let res = fluent_syntax::parser::parse(raw);
    assert!(
        res.is_err(),
        "Raw dotted line should be rejected by Fluent parser"
    );
    let (resource, _errs) = res.unwrap_err();
    assert!(
        resource
            .body
            .iter()
            .any(|entry| matches!(entry, fluent_syntax::ast::Entry::Junk { .. })),
        "Expected Entry::Junk in parse result"
    );
}

#[test]
fn pseudo_catalogs_round_trip_through_the_canonical_profile() {
    let cat = LoadedCatalog::load_and_validate(&fixture_dir(), Channel::Production, None).unwrap();
    for (locale, generated) in [
        (
            "en-XA",
            generate_pseudo_ftl(&cat.source_messages, transform_en_xa),
        ),
        (
            "ar-XB",
            generate_pseudo_ftl(&cat.source_messages, transform_ar_xb),
        ),
    ] {
        let mut parsed = parse_ftl_resource(&generated, locale).unwrap();
        assert_eq!(parsed.messages.len(), cat.source_messages.len());
        for (id, message) in &mut parsed.messages {
            validate_admitted_message(
                message,
                &cat.metadata[id],
                locale,
                false,
                Some(&cat.source_messages[id]),
                None,
            )
            .unwrap();
        }
    }
    let source = parse_ftl_resource(
        "synth.notes.multiline = First\n    second { $name }\n",
        "en",
    )
    .unwrap();
    for transform in [transform_en_xa as fn(&str) -> String, transform_ar_xb] {
        let generated = generate_pseudo_ftl(&source.messages, transform);
        let parsed = parse_ftl_resource(&generated, "en-XA").unwrap();
        assert_eq!(parsed.messages.len(), 1);
        assert!(
            parsed.messages["synth.notes.multiline"].branches[0]
                .pattern
                .iter()
                .any(|element| element.value.contains('\n'))
        );
    }
}

#[test]
fn test_admission_rejection_classes() {
    struct Case {
        ftl: &'static str,
        expected_rule: &'static str,
    }

    let cases = vec![
        Case {
            ftl: "-brand = Solstone\nmsg = Hello\n",
            expected_rule: "term",
        },
        Case {
            ftl: "msg = { other_msg }\n",
            expected_rule: "message-reference",
        },
        Case {
            ftl: "msg = { -brand }\n",
            expected_rule: "rich-text",
        },
        Case {
            ftl: "msg = { { \"nested\" } }\n",
            expected_rule: "rich-text",
        },
        Case {
            ftl: "msg = { NUMBER($val) }\n",
            expected_rule: "function-call",
        },
        Case {
            ftl: "msg = { DATETIME($d, style: \"short\") }\n",
            expected_rule: "function-call",
        },
        Case {
            ftl: "msg = { CALLEE($val) }\n",
            expected_rule: "function-call",
        },
        Case {
            ftl: "msg = Hello\n    .attr = Value\n",
            expected_rule: "attribute",
        },
        Case {
            ftl: "msg = { \"literal\" }\n",
            expected_rule: "literal-placeable",
        },
        Case {
            ftl: "msg = { 42 }\n",
            expected_rule: "literal-placeable",
        },
        Case {
            ftl: "msg = { $count ->\n    [1] one\n   *[other] other\n}\n",
            expected_rule: "exact-number-branch",
        },
        Case {
            ftl: "msg = { $var1 ->\n    [a] { $var2 ->\n        *[x] deep\n    }\n   *[other] other\n}\n",
            expected_rule: "nested-selector",
        },
        Case {
            ftl: "msg = { $var1 ->\n   *[x] one\n} and { $var2 ->\n   *[y] two\n}\n",
            expected_rule: "multiple-selectors",
        },
        Case {
            ftl: "msg = prefix { $var ->\n   *[other] other\n}\n",
            expected_rule: "selector-shape",
        },
        Case {
            ftl: "g@rb@ge = text\n",
            expected_rule: "junk",
        },
        Case {
            ftl: "msg = First\nmsg = Duplicate\n",
            expected_rule: "duplicate-id",
        },
        Case {
            ftl: "msg = { $sel ->\n    [a] one\n    [a] duplicate\n   *[other] def\n}\n",
            expected_rule: "duplicate-branch",
        },
    ];

    for case in cases {
        let res = parse_ftl_resource(case.ftl, "en");
        assert!(
            res.is_err(),
            "Expected error for FTL:\n{}\nGot ok",
            case.ftl
        );
        let faults = res.unwrap_err();
        let expected_msg_id = if case.expected_rule == "junk" || case.expected_rule == "term" {
            "<unparsed>"
        } else {
            "msg"
        };
        assert!(
            faults.iter().any(|f| f.rule == case.expected_rule
                && f.message_id == expected_msg_id
                && f.locale == "en"),
            "Expected fault (rule={}, msg_id={}, locale=en) in faults: {:?} for FTL:\n{}",
            case.expected_rule,
            expected_msg_id,
            faults,
            case.ftl
        );
    }
}

#[test]
fn test_admitted_branch_rules() {
    let mut meta = MessageMetadata {
        description: "d".to_string(),
        context: "c".to_string(),
        surfaces: vec!["synthetic".into()],
        bundles: vec!["b".to_string()],
        arguments: vec![ArgumentSpec {
            name: "count".to_string(),
            arg_type: ScalarType::Cardinal,
            numeric_style: Some(NumericStyle::LocaleFormatted),
            min: None,
            max: None,
        }],
        format_intent: FormatIntent::Cardinal,
        max_length: 100,
        source_revision: "a".repeat(64),
        risk: crate::vocab::Risk::Routine,
        auto_merge: false,
        approval: None,
        protected_slots: vec![],
        selector: Some(SelectorSpec {
            name: "count".to_string(),
            selector_type: "cardinal".to_string(),
            enum_values: vec![],
            enum_default: None,
        }),
        webextension: false,
    };

    // 1. Cardinal default when other is not default
    let mut msg = ParsedMessage {
        id: "test.count".to_string(),
        branches: vec![
            Branch {
                key: Some("one".to_string()),
                default: true,
                pattern: vec![],
            },
            Branch {
                key: Some("other".to_string()),
                default: false,
                pattern: vec![],
            },
        ],
        selector_var: Some("count".to_string()),
    };
    let res = validate_admitted_message(&mut msg, &meta, "en", true, None, None);
    assert_eq!(res.unwrap_err()[0].rule, "cardinal-default");

    // 2. Enum default mismatch
    meta.format_intent = FormatIntent::Enum;
    meta.selector = Some(SelectorSpec {
        name: "kind".to_string(),
        selector_type: "string".to_string(),
        enum_values: vec!["a".to_string(), "b".to_string()],
        enum_default: Some("a".to_string()),
    });
    meta.arguments = vec![ArgumentSpec {
        name: "kind".to_string(),
        arg_type: ScalarType::String,
        numeric_style: None,
        min: None,
        max: None,
    }];
    let mut enum_msg = ParsedMessage {
        id: "test.enum".to_string(),
        branches: vec![
            Branch {
                key: Some("a".to_string()),
                default: false,
                pattern: vec![],
            },
            Branch {
                key: Some("b".to_string()),
                default: true,
                pattern: vec![],
            },
        ],
        selector_var: Some("kind".to_string()),
    };
    let res = validate_admitted_message(&mut enum_msg, &meta, "en", true, None, None);
    assert_eq!(res.unwrap_err()[0].rule, "enum-default");

    // 3. Argument parity for unknown placeholder
    let plain_meta = MessageMetadata {
        description: "d".to_string(),
        context: "c".to_string(),
        surfaces: vec!["synthetic".into()],
        bundles: vec!["b".to_string()],
        arguments: vec![],
        format_intent: FormatIntent::Text,
        max_length: 100,
        source_revision: "a".repeat(64),
        risk: crate::vocab::Risk::Routine,
        auto_merge: false,
        approval: None,
        protected_slots: vec![],
        selector: None,
        webextension: false,
    };
    let mut unknown_arg_msg = ParsedMessage {
        id: "test.plain".to_string(),
        branches: vec![Branch {
            key: None,
            default: true,
            pattern: vec![PatternElement {
                kind: ElementKind::Arg,
                value: "unknown".to_string(),
            }],
        }],
        selector_var: None,
    };
    let res = validate_admitted_message(&mut unknown_arg_msg, &plain_meta, "en", true, None, None);
    assert!(res.unwrap_err().iter().any(|f| f.rule == "argument-parity"));

    // 4. Selector identity when selector variable changes
    let mut wrong_sel_msg = ParsedMessage {
        id: "test.enum".to_string(),
        branches: vec![
            Branch {
                key: Some("a".to_string()),
                default: true,
                pattern: vec![],
            },
            Branch {
                key: Some("b".to_string()),
                default: false,
                pattern: vec![],
            },
        ],
        selector_var: Some("different_var".to_string()),
    };
    let res = validate_admitted_message(&mut wrong_sel_msg, &meta, "en", true, None, None);
    assert!(
        res.unwrap_err()
            .iter()
            .any(|f| f.rule == "selector-identity")
    );

    // 5. Extra enum branch is enum-branch-set
    let mut extra_enum_msg = ParsedMessage {
        id: "test.enum".to_string(),
        branches: vec![
            Branch {
                key: Some("a".to_string()),
                default: true,
                pattern: vec![],
            },
            Branch {
                key: Some("b".to_string()),
                default: false,
                pattern: vec![],
            },
            Branch {
                key: Some("c".to_string()),
                default: false,
                pattern: vec![],
            },
        ],
        selector_var: Some("kind".to_string()),
    };
    let res = validate_admitted_message(&mut extra_enum_msg, &meta, "en", true, None, None);
    assert!(res.unwrap_err().iter().any(|f| f.rule == "enum-branch-set"));
}

#[test]
fn test_protected_slot_rules() {
    // 1. slot-arg-disjoint from metadata
    let json = r#"{"description":"d","context":"c","surfaces":["synthetic"],"bundles":["b"],"arguments":[{"name":"overlap","type":"string"}],"protected_slots":[{"name":"overlap","kind":"command","value":"val"}],"format_intent":"text","max_length":10,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"routine"}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "slot-arg-disjoint"
    );

    let meta = MessageMetadata {
        description: "d".to_string(),
        context: "c".to_string(),
        surfaces: vec!["synthetic".into()],
        bundles: vec!["b".to_string()],
        arguments: vec![ArgumentSpec {
            name: "count".to_string(),
            arg_type: ScalarType::Cardinal,
            numeric_style: Some(NumericStyle::LocaleFormatted),
            min: None,
            max: None,
        }],
        format_intent: FormatIntent::Cardinal,
        max_length: 100,
        source_revision: "a".repeat(64),
        risk: crate::vocab::Risk::Routine,
        auto_merge: false,
        approval: None,
        protected_slots: vec![ProtectedSlotSpec {
            name: "slot1".to_string(),
            kind: ProtectedSlotKind::Command,
            value: "cmd".to_string(),
        }],
        selector: Some(SelectorSpec {
            name: "count".to_string(),
            selector_type: "cardinal".to_string(),
            enum_values: vec![],
            enum_default: None,
        }),
        webextension: false,
    };

    let src = ParsedMessage {
        id: "test.msg".to_string(),
        branches: vec![
            Branch {
                key: Some("one".to_string()),
                default: false,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
            Branch {
                key: Some("other".to_string()),
                default: true,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
        ],
        selector_var: Some("count".to_string()),
    };

    // 2. Dropped slot in translation -> protected-slot-mismatch
    let mut tr_dropped = ParsedMessage {
        id: "test.msg".to_string(),
        branches: vec![
            Branch {
                key: Some("one".to_string()),
                default: false,
                pattern: vec![],
            },
            Branch {
                key: Some("other".to_string()),
                default: true,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
        ],
        selector_var: Some("count".to_string()),
    };
    let res = validate_admitted_message(
        &mut tr_dropped,
        &meta,
        "en-x-synth",
        false,
        Some(&src),
        None,
    );
    assert!(
        res.unwrap_err()
            .iter()
            .any(|f| f.rule == "protected-slot-mismatch")
    );

    // 3. Duplicated slot in translation -> protected-slot-mismatch
    let mut tr_dup = ParsedMessage {
        id: "test.msg".to_string(),
        branches: vec![
            Branch {
                key: Some("one".to_string()),
                default: false,
                pattern: vec![
                    PatternElement {
                        kind: ElementKind::Slot,
                        value: "slot1".to_string(),
                    },
                    PatternElement {
                        kind: ElementKind::Slot,
                        value: "slot1".to_string(),
                    },
                ],
            },
            Branch {
                key: Some("other".to_string()),
                default: true,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
        ],
        selector_var: Some("count".to_string()),
    };
    let res = validate_admitted_message(&mut tr_dup, &meta, "en-x-synth", false, Some(&src), None);
    assert!(
        res.unwrap_err()
            .iter()
            .any(|f| f.rule == "protected-slot-mismatch")
    );

    // 4. Added cardinal branch whose slot multiset differs from source other -> protected-slot-mismatch
    let mut tr_added_mismatch = ParsedMessage {
        id: "test.msg".to_string(),
        branches: vec![
            Branch {
                key: Some("one".to_string()),
                default: false,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
            Branch {
                key: Some("few".to_string()),
                default: false,
                pattern: vec![],
            },
            Branch {
                key: Some("other".to_string()),
                default: true,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
        ],
        selector_var: Some("count".to_string()),
    };
    let res = validate_admitted_message(
        &mut tr_added_mismatch,
        &meta,
        "en-x-synth",
        false,
        Some(&src),
        None,
    );
    assert!(
        res.unwrap_err()
            .iter()
            .any(|f| f.rule == "protected-slot-mismatch")
    );

    // 5. Added cardinal branch that matches source other is accepted
    let mut tr_added_ok = ParsedMessage {
        id: "test.msg".to_string(),
        branches: vec![
            Branch {
                key: Some("one".to_string()),
                default: false,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
            Branch {
                key: Some("few".to_string()),
                default: false,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
            Branch {
                key: Some("other".to_string()),
                default: true,
                pattern: vec![PatternElement {
                    kind: ElementKind::Slot,
                    value: "slot1".to_string(),
                }],
            },
        ],
        selector_var: Some("count".to_string()),
    };
    let res = validate_admitted_message(
        &mut tr_added_ok,
        &meta,
        "en-x-synth",
        false,
        Some(&src),
        None,
    );
    assert!(
        res.is_ok(),
        "Added matching cardinal branch should be accepted: {:?}",
        res.err()
    );
}

#[test]
fn test_scalar_bounds_and_boolean() {
    assert!(
        validate_numeric_bounds(
            ScalarType::Cardinal,
            Some(CARDINAL_MIN as f64),
            Some(CARDINAL_MAX as f64)
        )
        .is_ok()
    );
    assert_eq!(
        validate_numeric_bounds(ScalarType::Cardinal, Some((CARDINAL_MIN - 1) as f64), None)
            .unwrap_err(),
        "numeric-range"
    );
    assert_eq!(
        validate_numeric_bounds(ScalarType::Cardinal, None, Some((CARDINAL_MAX + 1) as f64))
            .unwrap_err(),
        "numeric-range"
    );

    assert!(
        validate_numeric_bounds(
            ScalarType::Integer,
            Some(INTEGER_MIN as f64),
            Some(INTEGER_MAX as f64)
        )
        .is_ok()
    );
    assert_eq!(
        validate_numeric_bounds(ScalarType::Integer, Some((INTEGER_MIN - 1) as f64), None)
            .unwrap_err(),
        "numeric-range"
    );
    assert_eq!(
        validate_numeric_bounds(ScalarType::Integer, None, Some((INTEGER_MAX + 1) as f64))
            .unwrap_err(),
        "numeric-range"
    );

    assert_eq!(
        validate_numeric_bounds(ScalarType::Integer, Some(f64::NAN), None).unwrap_err(),
        "numeric-range"
    );
    assert_eq!(
        validate_numeric_bounds(ScalarType::Integer, Some(f64::INFINITY), None).unwrap_err(),
        "numeric-range"
    );
    assert_eq!(
        validate_numeric_bounds(ScalarType::Integer, Some(10.0), Some(5.0)).unwrap_err(),
        "numeric-range"
    );

    // Boolean is not-a-number
    let val_bool = serde_json::Value::Bool(true);
    assert_eq!(
        check_scalar_value(ScalarType::Cardinal, &val_bool).unwrap_err(),
        "not-a-number"
    );
    assert_eq!(
        check_scalar_value(ScalarType::Integer, &val_bool).unwrap_err(),
        "not-a-number"
    );
    assert_eq!(
        validate_numeric_bounds(ScalarType::Boolean, Some(0.0), Some(1.0)).unwrap_err(),
        "not-a-number"
    );

    let json = r#"{"description":"d","context":"c","surfaces":["synthetic"],"bundles":["b"],"arguments":[{"name":"n","type":"cardinal","numeric_style":"ungrouped","min":true}],"format_intent":"text","max_length":10,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"routine"}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "not-a-number"
    );
}

#[test]
fn test_metadata_validations() {
    let json = r#"{"description":"d","context":"c","surfaces":["synthetic"],"bundles":["b"],"arguments":[],"format_intent":"text","max_length":10,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"routine","extra":1}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "unknown-field"
    );

    let json = r#"{"description":"d","context":"","surfaces":["synthetic"],"bundles":["b"],"arguments":[],"format_intent":"text","max_length":10,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"routine"}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "empty-context"
    );

    let json = r#"{"description":"d","context":"c","surfaces":["synthetic"],"bundles":[],"arguments":[],"format_intent":"text","max_length":10,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"routine"}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "empty-membership"
    );

    let json = r#"{"description":"d","context":"c","surfaces":["synthetic"],"bundles":["b"],"arguments":[],"format_intent":"text","max_length":10,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"routine","approval":true}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "approval-shape"
    );

    let json = r#"{"description":"d","context":"c","surfaces":["synthetic"],"bundles":["b"],"arguments":[],"format_intent":"text","max_length":10,"source_revision":"badhash","risk":"routine"}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "hash-syntax"
    );

    let json = r#"{"description":"d","context":"c","surfaces":["synthetic"],"bundles":["b"],"arguments":[],"format_intent":"text","max_length":0,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"routine"}"#;
    assert_eq!(
        MessageMetadata::parse("m", json).unwrap_err().rule,
        "max-length"
    );

    for high_risk in &["payment", "legal", "statutory", "consent"] {
        let json = format!(
            r#"{{"description":"d","context":"c","surfaces":["synthetic"],"bundles":["b"],"arguments":[],"format_intent":"text","max_length":10,"source_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","risk":"{}","auto_merge":true}}"#,
            high_risk
        );
        assert_eq!(
            MessageMetadata::parse("m", &json).unwrap_err().rule,
            "auto-merge-ineligible",
            "High risk {} should fail auto-merge-ineligible",
            high_risk
        );
    }
}

#[test]
fn test_locale_channel_eligibility() {
    let reg = LocaleRegistry::embedded().unwrap();
    let bundles = vec!["synth-app".to_string()];

    assert!(
        reg.get_eligible_locales(Channel::Production, &bundles, Some("en-x-synth"))
            .is_ok()
    );

    for loc in &["en", "en-x-draft", "en-x-test", "en-XA", "ar-XB"] {
        assert_eq!(
            reg.get_eligible_locales(Channel::Production, &bundles, Some(loc))
                .unwrap_err()
                .rule,
            "locale-channel",
            "Locale {} should be rejected on production",
            loc
        );
    }
}

#[test]
fn test_duplicate_namespace() {
    let json = r#"{
        "locales": [],
        "namespaces": [
            {"namespace": "test.ns", "owner": "owner1"},
            {"namespace": "test.ns", "owner": "owner2"}
        ],
        "bundles": []
    }"#;
    let res = LocaleRegistry::load(json);
    assert_eq!(res.unwrap_err().rule, "duplicate-namespace");
}

#[test]
fn test_two_emits_are_byte_identical() {
    let fix = fixture_dir();
    let temp_dir = unique_temp_dir("emit");
    let temp1 = temp_dir.join("emit1.json");
    let temp2 = temp_dir.join("emit2.json");

    crate::emit(&fix, Channel::Production, None, &temp1).unwrap();
    crate::emit(&fix, Channel::Production, None, &temp2).unwrap();

    let bytes1 = fs::read(&temp1).unwrap();
    let bytes2 = fs::read(&temp2).unwrap();

    assert_eq!(bytes1, bytes2);
    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_ir_roundtrip_preserves_slots() {
    let fix = fixture_dir();
    let temp_dir = unique_temp_dir("slots");
    let temp = temp_dir.join("emit_slots.json");

    crate::emit(&fix, Channel::Production, None, &temp).unwrap();
    let content = fs::read_to_string(&temp).unwrap();
    let ir: serde_json::Value = serde_json::from_str(&content).unwrap();

    let cmd_msg = ir["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "synth.notes.command")
        .unwrap();

    let slots = cmd_msg["protected_slots"].as_array().unwrap();
    let cmd_slot = slots.iter().find(|s| s["name"] == "cmd").unwrap();
    assert_eq!(cmd_slot["value"], "  --{%}\" ");

    let gap_slot = slots.iter().find(|s| s["name"] == "gap").unwrap();
    assert_eq!(gap_slot["value"], " \n ");

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_distinct_history_mutation_rules() {
    let fix = fixture_dir();

    // Helper to run update_history on a mutated copy and assert rule and byte preservation
    let assert_history_fault = |mutate: fn(&Path), expected_rule: &str, expected_msg_id: &str| {
        let temp_cat = unique_temp_dir("hist_mut");
        copy_dir_recursive(&fix, &temp_cat);
        let hist_file = temp_cat.join("history.json");

        mutate(&temp_cat);
        let orig_bytes = fs::read(&hist_file).unwrap();

        let res = update_history(&temp_cat);
        assert!(
            res.is_err(),
            "Expected fault {} for msg {}, got ok",
            expected_rule,
            expected_msg_id
        );
        let faults = res.unwrap_err();
        assert!(
            faults
                .iter()
                .any(|f| f.rule == expected_rule && f.message_id == expected_msg_id),
            "Expected fault (rule={}, msg_id={}) in faults: {:?}",
            expected_rule,
            expected_msg_id,
            faults
        );

        let current_bytes = fs::read(&hist_file).unwrap();
        assert_eq!(
            current_bytes, orig_bytes,
            "history.json must not be modified on fault"
        );
        let _ = fs::remove_dir_all(&temp_cat);
    };

    // 1. signature-mutation: change arg name or type
    assert_history_fault(
        |p| {
            let meta_p = p.join("meta").join("synth.notes.named.json");
            let s = fs::read_to_string(&meta_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["arguments"][0]["name"] = serde_json::json!("renamed");
            fs::write(&meta_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "signature-mutation",
        "synth.notes.named",
    );

    // 2. numeric-range: change min/max only
    assert_history_fault(
        |p| {
            let meta_p = p.join("meta").join("synth.notes.count.json");
            let s = fs::read_to_string(&meta_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["arguments"][0]["min"] = serde_json::json!(10);
            fs::write(&meta_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "numeric-range",
        "synth.notes.count",
    );

    // 3. format-semantic: format_intent or numeric_style change
    assert_history_fault(
        |p| {
            let meta_p = p.join("meta").join("synth.notes.plain.json");
            let s = fs::read_to_string(&meta_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["format_intent"] = serde_json::json!("enum");
            val["arguments"] = serde_json::json!([{"name":"kind","type":"string"}]);
            val["selector"] = serde_json::json!({
                "name": "kind",
                "type": "string",
                "enum_values": ["a", "b"],
                "enum_default": "a"
            });
            fs::write(&meta_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "format-semantic",
        "synth.notes.plain",
    );

    // 4. selector-mutation: selector name or type change
    assert_history_fault(
        |p| {
            let meta_p = p.join("meta").join("synth.notes.kind.json");
            let s = fs::read_to_string(&meta_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["selector"]["name"] = serde_json::json!("renamed_selector");
            val["arguments"][0]["name"] = serde_json::json!("renamed_selector");
            fs::write(&meta_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "selector-mutation",
        "synth.notes.kind",
    );

    // 5. enum-mutation: enum values or default change
    assert_history_fault(
        |p| {
            let meta_p = p.join("meta").join("synth.notes.kind.json");
            let s = fs::read_to_string(&meta_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["selector"]["enum_values"] = serde_json::json!(["box", "bag", "added"]);
            fs::write(&meta_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "enum-mutation",
        "synth.notes.kind",
    );

    // 6. protected-slot-mutation: protected slot name, kind, or value change
    assert_history_fault(
        |p| {
            let meta_p = p.join("meta").join("synth.notes.command.json");
            let s = fs::read_to_string(&meta_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["protected_slots"][0]["value"] = serde_json::json!("mutated_slot_value");
            fs::write(&meta_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "protected-slot-mutation",
        "synth.notes.command",
    );

    // 7. owner-conflict: owner differs from registry
    assert_history_fault(
        |p| {
            let hist_p = p.join("history.json");
            let s = fs::read_to_string(&hist_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["records"][0]["owner"] = serde_json::json!("wrong_owner");
            fs::write(&hist_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "owner-conflict",
        "synth.notes.command",
    );

    // 8. resource-mismatch: stored resource is not lowercase hex of id
    assert_history_fault(
        |p| {
            let hist_p = p.join("history.json");
            let s = fs::read_to_string(&hist_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            val["records"][0]["resource"] = serde_json::json!("bad_resource_hex");
            fs::write(&hist_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "resource-mismatch",
        "synth.notes.command",
    );

    // 9. tombstone-reuse: source id is tombstoned in history
    assert_history_fault(
        |p| {
            let hist_p = p.join("history.json");
            let s = fs::read_to_string(&hist_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            let plain = val["records"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|r| r["id"] == "synth.notes.plain")
                .unwrap();
            plain["tombstone"] = serde_json::json!(true);
            fs::write(&hist_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "tombstone-reuse",
        "synth.notes.plain",
    );

    // 10. id-reuse: two records share an id
    assert_history_fault(
        |p| {
            let hist_p = p.join("history.json");
            let s = fs::read_to_string(&hist_p).unwrap();
            let mut val: serde_json::Value = serde_json::from_str(&s).unwrap();
            let clone_rec = val["records"][0].clone();
            val["records"].as_array_mut().unwrap().push(clone_rec);
            fs::write(&hist_p, serde_json::to_string(&val).unwrap()).unwrap();
        },
        "id-reuse",
        "synth.notes.command",
    );
}

#[test]
fn test_real_tombstone_reuse_on_compile() {
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("tomb_compile");
    copy_dir_recursive(&fix, &temp_cat);

    let hist_file = temp_cat.join("history.json");
    let content = fs::read_to_string(&hist_file).unwrap();
    let mut reg: serde_json::Value = serde_json::from_str(&content).unwrap();
    let plain = reg["records"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == "synth.notes.plain")
        .unwrap();
    plain["tombstone"] = serde_json::json!(true);
    fs::write(&hist_file, serde_json::to_string(&reg).unwrap()).unwrap();

    let res = crate::compile(&temp_cat, Channel::Production, None);
    assert!(res.is_err());
    let faults = res.unwrap_err();
    assert!(
        faults
            .iter()
            .any(|f| f.rule == "tombstone-reuse" && f.message_id == "synth.notes.plain")
    );
    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_history_missing() {
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("hist_miss");
    copy_dir_recursive(&fix, &temp_cat);

    let hist_file = temp_cat.join("history.json");
    fs::remove_file(&hist_file).unwrap();

    let res = crate::compile(&temp_cat, Channel::Production, None);
    assert!(res.is_err());
    let faults = res.unwrap_err();
    assert!(faults.iter().any(|f| f.rule == "history-missing"));
    assert!(
        !hist_file.exists(),
        "history-missing must not create history.json"
    );

    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_reorder_independence() {
    let fix = fixture_dir();
    let cat1 = LoadedCatalog::load_and_validate(&fix, Channel::Production, None).unwrap();
    let eligible = vec!["en-x-synth".to_string()];

    let ir1 = build_ir(
        Channel::Production,
        &cat1.config.source_locale,
        &eligible,
        &cat1.source_messages,
        &cat1.metadata,
        &cat1.translations,
        &cat1.registry.get_namespace_owners(),
    );

    let mut modified_meta = cat1.metadata.clone();
    for meta in modified_meta.values_mut() {
        meta.arguments.reverse();
    }

    let ir2 = build_ir(
        Channel::Production,
        &cat1.config.source_locale,
        &eligible,
        &cat1.source_messages,
        &modified_meta,
        &cat1.translations,
        &cat1.registry.get_namespace_owners(),
    );

    let bytes1 = serde_json::to_string(&ir1).unwrap();
    let bytes2 = serde_json::to_string(&ir2).unwrap();
    assert_eq!(
        bytes1, bytes2,
        "Reordering metadata arguments must not change IR"
    );
}

#[test]
fn test_bundle_export_and_import_contracts() {
    let fix = fixture_dir();
    let temp_export = unique_temp_dir("export");
    let _ = fs::remove_dir_all(&temp_export);
    crate::bundle::export_bundle(&fix, &temp_export).unwrap();

    let temp_dest = unique_temp_dir("dest");
    let canary = temp_dest.join("canary.txt");
    fs::write(&canary, b"initial bytes").unwrap();

    // 1. Valid bundle into existing destination returns destination-exists, canary unchanged
    let res = crate::bundle::import_bundle(&temp_export, &temp_dest);
    assert_eq!(res.unwrap_err().rule, "destination-exists");
    assert_eq!(fs::read(&canary).unwrap(), b"initial bytes");

    // 2. Tampered member returns import-refused even if dest exists, canary unchanged
    let temp_tampered = unique_temp_dir("tampered");
    copy_dir_recursive(&temp_export, &temp_tampered);
    fs::write(temp_tampered.join("source").join("en.ftl"), b"tampered").unwrap();
    let res = crate::bundle::import_bundle(&temp_tampered, &temp_dest);
    assert_eq!(res.unwrap_err().rule, "import-refused");
    assert_eq!(fs::read(&canary).unwrap(), b"initial bytes");

    // 3. Absolute path in lock returns import-refused
    let temp_abs = unique_temp_dir("abs");
    copy_dir_recursive(&temp_export, &temp_abs);
    let lock_path = temp_abs.join("import-lock.json");
    let lock_str = fs::read_to_string(&lock_path).unwrap();
    let abs_lock_str = lock_str.replace("catalog.json", "/catalog.json");
    fs::write(&lock_path, abs_lock_str).unwrap();
    let res = crate::bundle::import_bundle(&temp_abs, &temp_dest);
    assert_eq!(res.unwrap_err().rule, "import-refused");
    assert_eq!(fs::read(&canary).unwrap(), b"initial bytes");

    // 4. Dot-dot path in lock returns import-refused
    let temp_dotdot = unique_temp_dir("dotdot");
    copy_dir_recursive(&temp_export, &temp_dotdot);
    let lock_path = temp_dotdot.join("import-lock.json");
    let lock_str = fs::read_to_string(&lock_path).unwrap();
    let dd_lock_str = lock_str.replace("catalog.json", "../catalog.json");
    fs::write(&lock_path, dd_lock_str).unwrap();
    let res = crate::bundle::import_bundle(&temp_dotdot, &temp_dest);
    assert_eq!(res.unwrap_err().rule, "import-refused");
    assert_eq!(fs::read(&canary).unwrap(), b"initial bytes");

    // 5. Symlink in bundle returns import-refused
    #[cfg(unix)]
    {
        let temp_sym = unique_temp_dir("symlink");
        copy_dir_recursive(&temp_export, &temp_sym);
        let sym_path = temp_sym.join("symlink.txt");
        let _ = std::os::unix::fs::symlink(temp_sym.join("catalog.json"), &sym_path);
        let res = crate::bundle::import_bundle(&temp_sym, &temp_dest);
        assert_eq!(res.unwrap_err().rule, "import-refused");
        assert_eq!(fs::read(&canary).unwrap(), b"initial bytes");
        let _ = fs::remove_dir_all(&temp_sym);
    }

    let _ = fs::remove_dir_all(&temp_export);
    let _ = fs::remove_dir_all(&temp_dest);
    let _ = fs::remove_dir_all(&temp_tampered);
    let _ = fs::remove_dir_all(&temp_abs);
    let _ = fs::remove_dir_all(&temp_dotdot);
}

#[test]
fn test_third_party_notices_match_lock() {
    let lock_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock");
    let lock_content = fs::read_to_string(lock_path).unwrap();
    let notices_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("licenses")
        .join("NOTICES.md");
    let notices_content = fs::read_to_string(notices_path).unwrap();

    let mut current_name = None;
    for line in lock_content.lines() {
        if line.starts_with("name = ") {
            let name = line.trim_start_matches("name = ").trim_matches('"');
            current_name = Some(name.to_string());
        } else if line.starts_with("version = ")
            && let Some(name) = current_name.take()
            && name != "i18n-catalog"
        {
            let version = line.trim_start_matches("version = ").trim_matches('"');
            let needle = format!("{} {}", name, version);
            assert!(
                notices_content.contains(&needle),
                "NOTICES.md missing package entry: {}",
                needle
            );
        }
    }
}

#[test]
fn test_stale_lock_detection() {
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("stale_cat");
    copy_dir_recursive(&fix, &temp_cat);

    let src_path = temp_cat.join("source").join("en.ftl");
    let src_content = fs::read_to_string(&src_path).unwrap();
    let modified = src_content.replace("A synthetic sentence.", "A modified sentence.");
    fs::write(&src_path, modified).unwrap();

    let dev_res = crate::compile(&temp_cat, Channel::Development, None);
    assert!(dev_res.is_err());
    let dev_faults = dev_res.unwrap_err();
    assert!(
        dev_faults
            .iter()
            .any(|f| f.rule == "stale" && f.message_id == "synth.notes.plain"),
        "expected stale on strict development compile, got {dev_faults:?}"
    );

    let prod_res = crate::compile(&temp_cat, Channel::Production, None);
    assert!(prod_res.is_err());
    let prod_faults = prod_res.unwrap_err();
    assert!(
        !prod_faults
            .iter()
            .any(|f| f.rule == "stale" && f.message_id == "synth.notes.plain"),
        "ordinary release row falls back on production instead of faulting stale: {prod_faults:?}"
    );
    assert!(
        prod_faults
            .iter()
            .any(|f| f.rule == "approval-revision" && f.message_id == "synth.notes.plain"),
        "approved row must still fail closed with approval-revision on production: {prod_faults:?}"
    );

    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_missing_catalog_and_memberships() {
    let non_existent = Path::new("/var/tmp/does_not_exist_cat_12345");
    let res = crate::compile(non_existent, Channel::Production, None);
    assert!(res.is_err());
    assert_eq!(res.unwrap_err()[0].rule, "missing-catalog");

    let reg = LocaleRegistry::embedded().unwrap();
    assert_eq!(
        reg.get_eligible_locales(Channel::Production, &[], None)
            .unwrap_err()
            .rule,
        "empty-membership"
    );
    assert_eq!(
        reg.get_eligible_locales(Channel::Production, &["unknown-bundle".to_string()], None)
            .unwrap_err()
            .rule,
        "undeclared-membership"
    );
}

#[test]
fn test_resource_key_fluent_parse() {
    let key = crate::history::compute_resource_key("synth.notes.plain");
    assert!(key.starts_with('m'));
    let ftl = format!("{} = ok\n", key);
    let res = fluent_syntax::parser::parse(ftl.as_str());
    assert!(
        res.is_ok(),
        "Resource key FTL should parse Ok: {:?}",
        res.err()
    );
    let resource = res.unwrap();
    assert!(
        !resource
            .body
            .iter()
            .any(|entry| matches!(entry, fluent_syntax::ast::Entry::Junk { .. })),
        "Resource key FTL should contain no Entry::Junk"
    );
}

#[test]
fn test_encoded_alias_fault() {
    let ftl = "synth__DOT__notes__DOT__plain = Hi.\n";
    let res = parse_ftl_resource(ftl, "en");
    assert!(res.is_err());
    let faults = res.unwrap_err();
    assert!(
        faults.iter().any(|f| f.rule == "encoded-alias"
            && f.message_id == "synth__DOT__notes__DOT__plain"
            && f.locale == "en"),
        "Expected encoded-alias fault, got {:?}",
        faults
    );
}

#[test]
fn test_markup_rules() {
    // <b>rich markup</b> faults
    let res1 = parse_ftl_resource("msg = <b>rich markup</b>\n", "en");
    assert!(res1.is_err());
    assert!(res1.unwrap_err().iter().any(|f| f.rule == "rich-text"));

    // a < b stays text
    let res2 = parse_ftl_resource("msg = a < b\n", "en");
    assert!(res2.is_ok());

    // Protected-slot value with <b> round-trips
    let meta = MessageMetadata {
        description: "d".to_string(),
        context: "c".to_string(),
        surfaces: vec!["synthetic".into()],
        bundles: vec!["b".to_string()],
        arguments: vec![],
        format_intent: FormatIntent::Text,
        max_length: 100,
        source_revision: "a".repeat(64),
        risk: crate::vocab::Risk::Routine,
        auto_merge: false,
        approval: None,
        protected_slots: vec![ProtectedSlotSpec {
            name: "markup".to_string(),
            kind: crate::vocab::ProtectedSlotKind::Whitespace,
            value: "<b>".to_string(),
        }],
        selector: None,
        webextension: false,
    };
    let mut msg = ParsedMessage {
        id: "msg".to_string(),
        branches: vec![Branch {
            key: None,
            default: true,
            pattern: vec![
                PatternElement {
                    kind: ElementKind::Text,
                    value: "Hello ".to_string(),
                },
                PatternElement {
                    kind: ElementKind::Arg,
                    value: "markup".to_string(),
                },
            ],
        }],
        selector_var: None,
    };
    let validate_res = validate_admitted_message(&mut msg, &meta, "en", true, None, None);
    assert!(validate_res.is_ok());
    assert_eq!(msg.branches[0].pattern[1].kind, ElementKind::Slot);
}

#[test]
fn test_missing_and_unknown_translations() {
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("missing_trans_cat");
    copy_dir_recursive(&fix, &temp_cat);

    // Delete one approved message from translations/en-x-synth.ftl:
    // ordinary release locales omit missing-translation, while meta.approval still fails closed.
    let tr_path = temp_cat.join("translations").join("en-x-synth.ftl");
    let tr_content = fs::read_to_string(&tr_path).unwrap();
    let modified_tr = tr_content.replace("synth.notes.plain = SYNTH A synthetic sentence.\n\n", "");
    assert_ne!(tr_content, modified_tr);
    fs::write(&tr_path, modified_tr).unwrap();

    let res = LoadedCatalog::load_and_validate(&temp_cat, Channel::Production, None);
    assert!(res.is_err());
    let faults = res.unwrap_err();
    assert!(
        !faults.iter().any(|f| f.rule == "missing-translation"
            && f.locale == "en-x-synth"
            && f.message_id == "synth.notes.plain"),
        "Unexpected missing-translation fault for ordinary release locale: {:?}",
        faults
    );
    assert!(
        faults.iter().any(|f| f.rule == "approval-revision"
            && f.locale == "en-x-synth"
            && f.message_id == "synth.notes.plain"),
        "Expected approval-revision fault for deleted approved message, got {:?}",
        faults
    );

    // Add an unknown message in translation -> unknown-message
    let unknown_tr = format!("{}\nsynth.notes.unknown = SYNTH Unknown.\n", tr_content);
    fs::write(&tr_path, unknown_tr).unwrap();

    let res2 = LoadedCatalog::load_and_validate(&temp_cat, Channel::Production, None);
    assert!(res2.is_err());
    let faults2 = res2.unwrap_err();
    assert!(
        faults2.iter().any(|f| f.rule == "unknown-message"
            && f.locale == "en-x-synth"
            && f.message_id == "synth.notes.unknown"),
        "Expected unknown-message fault, got {:?}",
        faults2
    );

    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_locale_tag_path_traversal() {
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("locale_tag_cat");
    copy_dir_recursive(&fix, &temp_cat);

    let config_path = temp_cat.join("catalog.json");
    let config_str = fs::read_to_string(&config_path).unwrap();
    let mod_config = config_str.replace(
        "\"source_locale\": \"en\"",
        "\"source_locale\": \"../secret\"",
    );
    fs::write(&config_path, mod_config).unwrap();

    let res = LoadedCatalog::load_and_validate(&temp_cat, Channel::Production, None);
    assert!(res.is_err());
    let faults = res.unwrap_err();
    assert!(
        faults
            .iter()
            .any(|f| f.rule == "locale-tag" && f.locale == "../secret"),
        "Expected locale-tag fault, got {:?}",
        faults
    );

    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_unsupported_versions() {
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("version_cat");
    copy_dir_recursive(&fix, &temp_cat);

    // catalog_version: 2 -> unsupported-version
    let config_path = temp_cat.join("catalog.json");
    let config_str = fs::read_to_string(&config_path).unwrap();
    let mod_config = config_str.replace("\"catalog_version\": 1", "\"catalog_version\": 2");
    fs::write(&config_path, mod_config).unwrap();

    let res = LoadedCatalog::load_and_validate(&temp_cat, Channel::Production, None);
    assert!(res.is_err());
    assert_eq!(res.unwrap_err()[0].rule, "unsupported-version");

    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_duplicate_names_in_metadata() {
    // Conflicting argument type duplicate
    let raw_meta_arg = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [
            { "name": "val", "type": "string" },
            { "name": "val", "type": "boolean" }
        ],
        "format_intent": "text",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": false
    }"#;
    let res1 = MessageMetadata::parse("synth.notes.test", raw_meta_arg);
    assert!(res1.is_err());
    assert_eq!(res1.unwrap_err().rule, "duplicate-argument");

    // Conflicting slot value duplicate
    let raw_meta_slot = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [],
        "format_intent": "text",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": false,
        "protected_slots": [
            { "name": "slot1", "kind": "whitespace", "value": " " },
            { "name": "slot1", "kind": "command", "value": "ls" }
        ]
    }"#;
    let res2 = MessageMetadata::parse("synth.notes.test", raw_meta_slot);
    assert!(res2.is_err());
    assert_eq!(res2.unwrap_err().rule, "duplicate-slot");
}

#[test]
fn test_selector_type_and_intent_checks() {
    // 1. Text with selector -> selector-intent
    let raw_text_sel = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [],
        "format_intent": "text",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": false,
        "selector": { "name": "s", "type": "string" }
    }"#;
    let res1 = MessageMetadata::parse("synth.notes.test", raw_text_sel);
    assert!(res1.is_err());
    assert_eq!(res1.unwrap_err().rule, "selector-intent");

    // 2. Cardinal with enum_values -> selector-intent
    let raw_card_ev = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [{ "name": "count", "type": "cardinal", "numeric_style": "ungrouped" }],
        "format_intent": "cardinal",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": false,
        "selector": { "name": "count", "type": "cardinal", "enum_values": ["a"] }
    }"#;
    let res2 = MessageMetadata::parse("synth.notes.test", raw_card_ev);
    assert!(res2.is_err());
    assert_eq!(res2.unwrap_err().rule, "selector-intent");

    // 3. Enum with non-member default -> enum-default
    let raw_enum_def = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [{ "name": "kind", "type": "string" }],
        "format_intent": "enum",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": false,
        "selector": { "name": "kind", "type": "string", "enum_values": ["a", "b"], "enum_default": "c" }
    }"#;
    let res3 = MessageMetadata::parse("synth.notes.test", raw_enum_def);
    assert!(res3.is_err());
    assert_eq!(res3.unwrap_err().rule, "enum-default");

    // 4. Present enum_values: [1] -> selector-shape
    let raw_bad_ev = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [{ "name": "count", "type": "cardinal", "numeric_style": "ungrouped" }],
        "format_intent": "cardinal",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": false,
        "selector": { "name": "count", "type": "cardinal", "enum_values": [1] }
    }"#;
    let res4 = MessageMetadata::parse("synth.notes.test", raw_bad_ev);
    assert!(res4.is_err());
    assert_eq!(res4.unwrap_err().rule, "selector-shape");
}

#[test]
fn test_approval_record_validations() {
    // Missing locale -> approval-shape
    let raw_missing_loc = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [],
        "format_intent": "text",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": true,
        "approval": {
            "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "translation_revision": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        }
    }"#;
    let res1 = MessageMetadata::parse("synth.notes.plain", raw_missing_loc);
    assert!(res1.is_err());
    assert_eq!(res1.unwrap_err().rule, "approval-shape");

    // Array locale -> approval-shape
    let raw_array_loc = r#"{
        "description": "d",
        "context": "c",
        "surfaces":["synthetic"],"bundles": ["synth-app"],
        "arguments": [],
        "format_intent": "text",
        "max_length": 100,
        "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "risk": "routine",
        "auto_merge": true,
        "approval": {
            "locale": ["en-x-synth"],
            "source_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "translation_revision": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
        }
    }"#;
    let res2 = MessageMetadata::parse("synth.notes.plain", raw_array_loc);
    assert!(res2.is_err());
    assert_eq!(res2.unwrap_err().rule, "approval-shape");
}

#[test]
fn test_freshness_hashing_collision_resistance_and_idempotence() {
    // 1. Text element ";Arg=name" vs argument element "name"
    let msg_text = ParsedMessage {
        id: "m".to_string(),
        branches: vec![Branch {
            key: None,
            default: true,
            pattern: vec![PatternElement {
                kind: ElementKind::Text,
                value: ";Arg=name".to_string(),
            }],
        }],
        selector_var: None,
    };
    let msg_arg = ParsedMessage {
        id: "m".to_string(),
        branches: vec![Branch {
            key: None,
            default: true,
            pattern: vec![PatternElement {
                kind: ElementKind::Arg,
                value: "name".to_string(),
            }],
        }],
        selector_var: None,
    };
    let hash_text = crate::freshness::compute_source_hash(&msg_text);
    let hash_arg = crate::freshness::compute_source_hash(&msg_arg);
    assert_ne!(
        hash_text, hash_arg,
        "Text element and Arg element must hash differently"
    );

    // 2. Two lock writes of an unchanged catalog are byte-identical
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("lock_byte_identical");
    copy_dir_recursive(&fix, &temp_cat);
    let path = temp_cat.join("source-lock.json");
    let original = crate::freshness::SourceLock::load_from_file(&path).unwrap();
    assert!(original.messages.iter().any(|m| !m.locales.is_empty()));

    let cat_str = temp_cat.to_str().unwrap().to_string();
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat_str.clone().into()
        ]),
        0
    );
    let lock_bytes1 = fs::read(&path).unwrap();
    assert_eq!(
        crate::freshness::SourceLock::load_from_file(&path).unwrap(),
        original
    );
    assert!(lock_bytes1.len() < serde_json::to_vec_pretty(&original).unwrap().len());
    assert_eq!(
        crate::cli::run(vec!["i18n-catalog".into(), "lock".into(), cat_str.into()]),
        0
    );
    let lock_bytes2 = fs::read(&path).unwrap();
    assert_eq!(
        lock_bytes1, lock_bytes2,
        "Two lock writes of unchanged catalog must be byte-identical"
    );

    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_freshness_control_flow() {
    let fix = fixture_dir();
    let temp_cat = unique_temp_dir("freshness_ctrl");
    copy_dir_recursive(&fix, &temp_cat);
    let cat_str = temp_cat.to_str().unwrap().to_string();

    // 1. Edit one source line
    let src_path = temp_cat.join("source").join("en.ftl");
    let src_content = fs::read_to_string(&src_path).unwrap();
    let mod_src = src_content.replace("A synthetic sentence.", "A modified sentence.");
    fs::write(&src_path, mod_src).unwrap();

    // 2. Compute new source hash for synth.notes.plain
    let parsed_src =
        crate::admit::parse_ftl_resource(&fs::read_to_string(&src_path).unwrap(), "en").unwrap();
    let plain_msg = parsed_src.messages.get("synth.notes.plain").unwrap();
    let new_src_hash = crate::freshness::compute_source_hash(plain_msg);

    // Update synth.notes.plain.json source_revision and approval source_revision, keep translation_revision unchanged
    let meta_path = temp_cat.join("meta").join("synth.notes.plain.json");
    let meta_str = fs::read_to_string(&meta_path).unwrap();
    let tr_parsed = crate::admit::parse_ftl_resource(
        &fs::read_to_string(temp_cat.join("translations").join("en-x-synth.ftl")).unwrap(),
        "en-x-synth",
    )
    .unwrap();
    let tr_plain = tr_parsed.messages.get("synth.notes.plain").unwrap();
    let tr_hash = crate::freshness::compute_source_hash(tr_plain);

    let mut meta_val: serde_json::Value = serde_json::from_str(&meta_str).unwrap();
    meta_val["source_revision"] = serde_json::Value::String(new_src_hash.clone());
    meta_val["approval"]["source_revision"] = serde_json::Value::String(new_src_hash);
    meta_val["approval"]["translation_revision"] = serde_json::Value::String(tr_hash);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta_val).unwrap()).unwrap();

    // 3. lock refresh (without --acknowledge)
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat_str.clone().into()
        ]),
        0
    );

    // 4. strict development load_and_validate faults stale; production drops stale row and
    // fails closed via approval-revision because synth.notes.plain carries an approval record.
    let dev_res = LoadedCatalog::load_and_validate(&temp_cat, Channel::Development, None);
    assert!(dev_res.is_err());
    let dev_faults = dev_res.unwrap_err();
    assert!(
        dev_faults.iter().any(|f| f.rule == "stale"
            && f.locale == "en-x-synth"
            && f.message_id == "synth.notes.plain"),
        "Expected stale fault on development for en-x-synth and synth.notes.plain, got {:?}",
        dev_faults
    );
    let prod_res = LoadedCatalog::load_and_validate(&temp_cat, Channel::Production, None);
    assert!(prod_res.is_err());
    let prod_faults = prod_res.unwrap_err();
    assert!(
        prod_faults.iter().any(|f| f.rule == "approval-revision"
            && f.locale == "en-x-synth"
            && f.message_id == "synth.notes.plain"),
        "Expected approval-revision fault on production for unacked approved row, got {:?}",
        prod_faults
    );

    // 5. lock --acknowledge en-x-synth
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat_str.into(),
            "--acknowledge".into(),
            "en-x-synth".into(),
        ]),
        0
    );

    // 6. load then succeeds
    let res2 = LoadedCatalog::load_and_validate(&temp_cat, Channel::Production, None);
    assert!(
        res2.is_ok(),
        "Expected load_and_validate to succeed after acknowledge, got {:?}",
        res2.err()
    );

    let _ = fs::remove_dir_all(&temp_cat);
}

#[test]
fn test_pseudo_cli_run() {
    let fix = fixture_dir();
    let temp_out = unique_temp_dir("pseudo_out");
    let _ = fs::remove_dir_all(&temp_out); // ensure it doesn't exist yet

    let args = vec![
        "i18n-catalog".into(),
        "pseudo".into(),
        fix.to_str().unwrap().into(),
        "--out".into(),
        temp_out.to_str().unwrap().into(),
    ];
    let exit_code = crate::cli::run(args.clone());
    assert_eq!(exit_code, 0);

    let source = LoadedCatalog::load_source(&fix).unwrap();
    for locale in ["en-XA", "ar-XB"] {
        let text = fs::read_to_string(temp_out.join(format!("{locale}.ftl"))).unwrap();
        let mut parsed = parse_ftl_resource(&text, locale).unwrap();
        assert_eq!(parsed.messages.len(), source.source_messages.len());
        for (id, message) in &mut parsed.messages {
            validate_admitted_message(
                message,
                &source.metadata[id],
                locale,
                false,
                Some(&source.source_messages[id]),
                None,
            )
            .unwrap();
        }
    }

    // Assert denominators
    let den_str = fs::read_to_string(temp_out.join("denominators.json")).unwrap();
    assert_eq!(
        den_str,
        "{\"messages_den\":8,\"branches_den\":4,\"slots_den\":6}\n"
    );

    // Second call onto that directory is non-zero and does not change the first tree
    let orig_xa = fs::read(temp_out.join("en-XA.ftl")).unwrap();
    let exit_code2 = crate::cli::run(args);
    assert_ne!(exit_code2, 0);
    let after_xa = fs::read(temp_out.join("en-XA.ftl")).unwrap();
    assert_eq!(orig_xa, after_xa);

    let _ = fs::remove_dir_all(&temp_out);
}

fn build_draft_test_catalog(name: &str) -> PathBuf {
    let dir = unique_temp_dir(name);
    fs::create_dir_all(dir.join("source")).unwrap();
    fs::create_dir_all(dir.join("meta")).unwrap();
    fs::create_dir_all(dir.join("translations")).unwrap();

    fs::write(
        dir.join("catalog.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "catalog_version": 1,
            "label": "Draft workflow test catalog",
            "history": false,
            "source_locale": "en-US"
        }))
        .unwrap(),
    )
    .unwrap();

    let source_ftl = "\
link.test.hello = hello world
link.test.second = open your journal
link.test.count = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
link.test.terms = terms of service stay english
link.test.statute = cancel contracts here
";
    fs::write(dir.join("source/en-US.ftl"), source_ftl).unwrap();
    let parsed = parse_ftl_resource(source_ftl, "en-US").unwrap();

    let write_meta = |id: &str, risk: &str, auto_merge: bool, cardinal: bool| {
        let rev = crate::freshness::compute_source_hash(&parsed.messages[id]);
        let mut obj = serde_json::json!({
            "description": "test message",
            "context": "test context",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": [],
            "format_intent": "text",
            "max_length": 120,
            "source_revision": rev,
            "risk": risk,
            "auto_merge": auto_merge
        });
        if cardinal {
            obj["format_intent"] = serde_json::json!("cardinal");
            obj["arguments"] = serde_json::json!([{
                "name": "count",
                "type": "cardinal",
                "numeric_style": "ungrouped",
                "min": 0,
                "max": 1000
            }]);
            obj["selector"] = serde_json::json!({
                "name": "count",
                "type": "cardinal"
            });
        }
        fs::write(
            dir.join("meta").join(format!("{id}.json")),
            serde_json::to_string_pretty(&obj).unwrap(),
        )
        .unwrap();
    };

    write_meta("link.test.hello", "routine", true, false);
    write_meta("link.test.second", "routine", true, false);
    write_meta("link.test.count", "routine", true, true);
    write_meta("link.test.terms", "legal", false, false);
    write_meta("link.test.statute", "statutory", false, false);

    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "history".into(),
            dir.to_str().unwrap().into(),
        ]),
        0
    );
    fs::write(
        dir.join("catalog.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "catalog_version": 1,
            "label": "Draft workflow test catalog",
            "history": true,
            "source_locale": "en-US"
        }))
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            dir.to_str().unwrap().into(),
        ]),
        0
    );
    dir
}

#[test]
fn test_draft_registry_and_formatting_locales() {
    let reg = LocaleRegistry::embedded().unwrap();
    for (tag, cardinal, android_qual, webext) in [
        ("es-419", "one-many", "b+es+419", Some("es_419")),
        ("de", "en", "de", Some("de")),
        ("it", "one-many", "it", Some("it")),
        ("te", "en", "te", Some("te")),
        ("th", "other", "th", Some("th")),
        ("my", "other", "my", None),
        ("hi", "one-zero", "hi", Some("hi")),
        ("fr", "one-zero-many", "fr", Some("fr")),
        ("pt-BR", "one-zero-many", "pt-rBR", Some("pt_BR")),
        ("id", "other", "in", Some("id")),
        ("ja", "other", "ja", Some("ja")),
        ("ko", "other", "ko", Some("ko")),
        ("mr", "en", "mr", Some("mr")),
        ("vi", "other", "vi", Some("vi")),
    ] {
        let entry = reg
            .locales
            .iter()
            .find(|l| l.tag == tag)
            .unwrap_or_else(|| panic!("{tag} registered"));
        assert_eq!(entry.tier, crate::vocab::LocaleTier::Release, "{tag}");
        assert_eq!(
            entry.development,
            crate::vocab::ReleaseState::Released,
            "{tag}"
        );
        assert_eq!(
            entry.production,
            crate::vocab::ReleaseState::Released,
            "{tag}"
        );
        assert_eq!(entry.cardinal.as_deref(), Some(cardinal), "{tag}");
        assert_eq!(
            entry.android_qualifier.as_deref(),
            Some(android_qual),
            "{tag}"
        );
        assert_eq!(entry.webextension_folder.as_deref(), webext, "{tag}");
        assert!(crate::locale::is_standard_formatting_locale(tag), "{tag}");
    }
    assert!(!crate::locale::is_standard_formatting_locale("en-x-synth"));

    let zh = reg
        .locales
        .iter()
        .find(|l| l.tag == "zh-Hans")
        .expect("zh-Hans registered");
    assert_eq!(zh.tier, crate::vocab::LocaleTier::Release);
    assert_eq!(zh.development, crate::vocab::ReleaseState::Released);
    assert_eq!(zh.production, crate::vocab::ReleaseState::Released);
    assert_eq!(zh.cardinal.as_deref(), Some("other"));
    assert_eq!(zh.android_qualifier.as_deref(), Some("b+zh+Hans"));
    assert_eq!(zh.webextension_folder.as_deref(), Some("zh_CN"));
    assert!(!crate::locale::is_standard_formatting_locale("zh-Hans"));

    // Vietnamese writes 0-9 by default on every platform, so no tag names them.
    assert_eq!(crate::locale::formatting_tag("vi"), "vi");

    for bundle_id in [
        "account",
        "PushMessages",
        "link-host",
        "browser",
        "support",
        "transparency",
        "solpbc-org",
        "windows",
        "macos",
        "android-wear",
        "android-phone",
        "ios",
        "linux",
        "website",
        "journal-mac",
        "journal-window",
        "journal-windows-app",
        "journal-cli",
    ] {
        let bundles = vec![bundle_id.to_string()];
        let prod = reg
            .get_eligible_locales(Channel::Production, &bundles, None)
            .unwrap();
        let mut expected_prod = vec![
            "de", "en-US", "es-419", "fr", "hi", "id", "it", "ja", "ko", "mr", "my", "pt-BR", "te",
            "th", "vi", "zh-Hans",
        ];
        // The services portal stays in English for Vietnamese, in every channel.
        if bundle_id == "account" {
            expected_prod.retain(|tag| *tag != "vi");
        }
        assert_eq!(prod, expected_prod, "prod bundle {bundle_id}");
        let dev = reg
            .get_eligible_locales(Channel::Development, &bundles, None)
            .unwrap();
        for tag in [
            "es-419", "de", "it", "te", "th", "my", "hi", "zh-Hans", "fr", "pt-BR",
        ] {
            assert!(
                dev.iter().any(|l| l == tag),
                "dev bundle {bundle_id} missing {tag}: {dev:?}"
            );
        }
        for tag in ["id", "ja", "ko", "mr"] {
            assert!(
                dev.iter().any(|l| l == tag),
                "dev bundle {bundle_id} missing {tag}: {dev:?}"
            );
        }
        assert_eq!(
            dev.iter().any(|l| l == "vi"),
            bundle_id != "account",
            "dev bundle {bundle_id}: {dev:?}"
        );
    }
    for bundle_id in [
        "synth-app",
        "target-a",
        "target-b",
        "target-plural",
        "target-operator",
        "target-chrome",
    ] {
        let dev = reg
            .get_eligible_locales(Channel::Development, &[bundle_id.to_string()], None)
            .unwrap();
        assert!(
            !dev.iter().any(|l| l == "zh-Hans"),
            "test bundle {bundle_id} must not admit zh-Hans: {dev:?}"
        );
        for tag in ["id", "ja", "ko", "mr", "vi"] {
            assert!(
                !dev.iter().any(|l| l == tag),
                "test bundle {bundle_id} must not admit {tag}: {dev:?}"
            );
        }
        assert!(
            !dev.iter().any(|l| l == "pt-BR"),
            "test bundle {bundle_id} must not admit pt-BR: {dev:?}"
        );
    }
}

#[test]
fn test_burmese_and_hindi_development_targets() {
    let cat = build_draft_test_catalog("burmese_hindi_targets");
    let reg = draft_registry(&["my", "hi"]);
    let meta = cat.join("meta/link.test.hello.json");
    let mut sidecar: serde_json::Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
    sidecar["webextension"] = true.into();
    fs::write(meta, serde_json::to_vec(&sidecar).unwrap()).unwrap();

    let targets = |channel: &str, locale: Option<&str>, out: &Path| {
        let mut args = vec![
            cat.to_str().unwrap().to_string(),
            "--channel".to_string(),
            channel.to_string(),
            "--target".to_string(),
            "classic".to_string(),
            "--target".to_string(),
            "webextension".to_string(),
            "--target".to_string(),
            "android".to_string(),
            "--target".to_string(),
            "apple".to_string(),
            "--out".to_string(),
            out.to_str().unwrap().to_string(),
        ];
        if let Some(locale) = locale {
            args.push("--locale".to_string());
            args.push(locale.to_string());
        }
        assert_eq!(crate::cli::run_targets_with(&args, &reg), 0);
    };
    let production = unique_temp_dir("burmese_hindi_production");
    targets("production", None, &production);

    for (locale, fixture) in [
        (
            "my",
            "link.test.hello = မင်္ဂလာပါ\nlink.test.count = { $count ->\n   *[other] { $count } ခု\n}\n",
        ),
        (
            "hi",
            "link.test.hello = नमस्ते\nlink.test.count = { $count ->\n    [one] { $count } वस्तु\n   *[other] { $count } वस्तुएँ\n}\n",
        ),
    ] {
        fs::write(cat.join(format!("translations/{locale}.ftl")), fixture).unwrap();
        let mut err = Vec::new();
        assert_eq!(
            crate::cli::run_lock_with(
                &[
                    cat.to_str().unwrap().to_string(),
                    "--acknowledge".to_string(),
                    locale.to_string(),
                ],
                &reg,
                &mut err,
            ),
            0,
            "{}",
            String::from_utf8_lossy(&err)
        );
    }

    let dev = unique_temp_dir("burmese_hindi_development");
    targets("development", None, &dev);
    let classic = fs::read_to_string(dev.join("classic/link-host/api.js")).unwrap();
    assert!(
        classic.contains(r#""my": { bundleLocale: "my-u-nu-latn", cardinal: "other" }"#),
        "{classic}"
    );
    assert!(
        classic.contains(r#""hi": { bundleLocale: "hi", cardinal: "one-zero" }"#),
        "{classic}"
    );
    let native = dev.join("webextension/link-host/_locales");
    assert!(native.join("en_US/messages.json").is_file());
    let hindi = fs::read_to_string(native.join("hi/messages.json")).unwrap();
    assert!(hindi.contains("नमस्ते"));
    assert!(!native.join("my").exists());
    let cases: serde_json::Value =
        serde_json::from_slice(&fs::read(dev.join("cases.json")).unwrap()).unwrap();
    let cases = cases["cases"].as_array().unwrap();
    assert!(
        cases
            .iter()
            .any(|case| case["target"] == "classic" && case["locale"] == "my")
    );
    assert!(
        !cases
            .iter()
            .any(|case| case["target"] == "webextension" && case["locale"] == "my")
    );
    assert!(
        cases
            .iter()
            .any(|case| case["target"] == "webextension" && case["locale"] == "hi")
    );

    let apple: serde_json::Value =
        serde_json::from_slice(&fs::read(dev.join("apple/link-host.xcstrings")).unwrap()).unwrap();
    let hello_key = crate::history::compute_resource_key("link.test.hello");
    for locale in ["my", "hi"] {
        assert!(
            dev.join(format!("android/link-host/values-{locale}/strings.xml"))
                .is_file()
        );
        assert!(apple["strings"][&hello_key]["localizations"][locale].is_object());
    }

    let my_only = unique_temp_dir("burmese_only_development");
    targets("development", Some("my"), &my_only);
    assert!(my_only.join("classic/link-host/api.js").is_file());
    assert!(!my_only.join("webextension").exists());

    let production_with_drafts = unique_temp_dir("burmese_hindi_withheld");
    targets("production", None, &production_with_drafts);
    for path in [
        "cases.json",
        "classic/link-host/api.js",
        "apple/link-host.xcstrings",
        "android/link-host/values-en-rUS/strings.xml",
        "webextension/link-host/_locales/en_US/messages.json",
    ] {
        assert_eq!(
            fs::read(production.join(path)).unwrap(),
            fs::read(production_with_drafts.join(path)).unwrap(),
            "{path}"
        );
    }
    for dir in [cat, production, dev, my_only, production_with_drafts] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn test_burmese_latin_digits_bundle_locale_in_js_targets() {
    assert_eq!(crate::locale::formatting_tag("my"), "my-u-nu-latn");
    assert_eq!(crate::locale::formatting_tag("mr"), "mr-u-nu-latn");
    assert_eq!(crate::locale::formatting_tag("hi"), "hi");
    assert_eq!(crate::locale::formatting_tag("th"), "th");
    assert_eq!(crate::locale::formatting_tag("en-US"), "en-US");

    let cat = build_draft_test_catalog("burmese_latin_digits_js");
    let reg = draft_registry(&["my", "hi"]);
    let meta = cat.join("meta/link.test.count.json");
    let mut sidecar: serde_json::Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
    sidecar["webextension"] = false.into();
    fs::write(&meta, serde_json::to_vec(&sidecar).unwrap()).unwrap();

    for (locale, fixture) in [
        (
            "my",
            "link.test.hello = မင်္ဂလာပါ\nlink.test.count = { $count ->\n   *[other] { $count } ခု\n}\n",
        ),
        (
            "hi",
            "link.test.hello = नमस्ते\nlink.test.count = { $count ->\n    [one] { $count } वस्तु\n   *[other] { $count } वस्तुएँ\n}\n",
        ),
    ] {
        fs::write(cat.join(format!("translations/{locale}.ftl")), fixture).unwrap();
        let mut err = Vec::new();
        assert_eq!(
            crate::cli::run_lock_with(
                &[
                    cat.to_str().unwrap().to_string(),
                    "--acknowledge".to_string(),
                    locale.to_string(),
                ],
                &reg,
                &mut err,
            ),
            0,
            "{}",
            String::from_utf8_lossy(&err)
        );
    }

    let out = unique_temp_dir("burmese_latin_digits_js_out");
    let args = vec![
        cat.to_str().unwrap().to_string(),
        "--channel".to_string(),
        "development".to_string(),
        "--target".to_string(),
        "esm".to_string(),
        "--target".to_string(),
        "classic".to_string(),
        "--out".to_string(),
        out.to_str().unwrap().to_string(),
    ];
    assert_eq!(crate::cli::run_targets_with(&args, &reg), 0);

    let my_line = r#""my": { bundleLocale: "my-u-nu-latn", cardinal: "other" }"#;
    let hi_line = r#""hi": { bundleLocale: "hi", cardinal: "one-zero" }"#;
    for api in ["esm/link-host/api.mjs", "classic/link-host/api.js"] {
        let text = fs::read_to_string(out.join(api)).unwrap();
        assert!(text.contains(my_line), "{api}");
        assert!(text.contains(hi_line), "{api}");
    }

    let runner = out.join("check_my_digits.mjs");
    fs::write(
        &runner,
        r#"
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";

const mod = await import(pathToFileURL(process.env.ESM_API_PATH).href);
const myText = mod.render("my", "link.test.count", [["count", mod.cardinal(42)]], { useIsolating: false });
assert.equal(myText, "42 ခု", `expected ASCII 0-9 digits in Burmese NUMBER(), got: ${myText}`);
assert.equal(/[\u1040-\u1049]/.test(myText), false, `unexpected Myanmar digits: ${myText}`);
const hiText = mod.render("hi", "link.test.count", [["count", mod.cardinal(42)]], { useIsolating: false });
assert.equal(hiText, "42 वस्तुएँ", hiText);
"#,
    )
    .unwrap();
    let status = std::process::Command::new("node")
        .arg(&runner)
        .env("ESM_API_PATH", out.join("esm/link-host/api.mjs"))
        .output()
        .expect("spawn node to verify Burmese NUMBER() digits");
    assert!(
        status.status.success(),
        "node check failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&status.stdout),
        String::from_utf8_lossy(&status.stderr)
    );

    for dir in [cat, out] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn test_marathi_plural_branches_and_latin_digits_across_targets() {
    // The two nouns share no spelling, so a wrong category shows in the text.
    const ONE: &str = "वही";
    const OTHER: &str = "वह्या";
    let cat = build_draft_test_catalog("marathi_targets");
    let reg = draft_registry(&["mr"]);
    let meta = cat.join("meta/link.test.count.json");
    let mut sidecar: serde_json::Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
    sidecar["webextension"] = false.into();
    fs::write(meta, serde_json::to_vec(&sidecar).unwrap()).unwrap();
    let targets = |channel: &str, names: &[&str], out: &Path| {
        let mut args = vec![
            cat.to_str().unwrap().to_string(),
            "--channel".to_string(),
            channel.to_string(),
            "--out".to_string(),
            out.to_str().unwrap().to_string(),
        ];
        for name in names {
            args.extend(["--target".to_string(), name.to_string()]);
        }
        assert_eq!(crate::cli::run_targets_with(&args, &reg), 0);
    };
    let all = ["rust", "esm", "classic", "apple", "android", "gettext"];
    let before = unique_temp_dir("marathi_production_before");
    targets("production", &all, &before);

    fs::write(
        cat.join("translations/mr.ftl"),
        format!(
            "link.test.hello = नमस्कार\nlink.test.count = {{ $count ->\n    [one] {{ $count }} {ONE}\n   *[other] {{ $count }} {OTHER}\n}}\n"
        ),
    )
    .unwrap();
    let acknowledge = || {
        let args = [cat.to_str().unwrap(), "--acknowledge", "mr"].map(String::from);
        let mut err = Vec::new();
        let code = crate::cli::run_lock_with(&args, &reg, &mut err);
        assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
    };
    acknowledge();

    let dev = unique_temp_dir("marathi_development");
    targets("development", &all, &dev);
    let locale_line = "\"mr\": { bundleLocale: \"mr-u-nu-latn\", cardinal: \"en\" }";
    let burmese_line = "\"my\": { bundleLocale: \"my-u-nu-latn\", cardinal: \"other\" }";
    for api in ["esm/link-host/api.mjs", "classic/link-host/api.js"] {
        let text = fs::read_to_string(dev.join(api)).unwrap();
        assert!(text.contains(locale_line), "{api}");
        assert!(text.contains(burmese_line), "{api}");
        assert_eq!(text.matches("-u-nu-").count(), 2, "{api}");
    }

    let android = fs::read_to_string(dev.join("android/link-host/values-mr/strings.xml")).unwrap();
    let apple = fs::read_to_string(dev.join("apple/link-host.xcstrings")).unwrap();
    let po = fs::read_to_string(dev.join("gettext/link-host/mr.po")).unwrap();
    for (target, text) in [("android", &android), ("apple", &apple), ("gettext", &po)] {
        let one = text.find(ONE).unwrap_or_else(|| panic!("{target} one"));
        let other = text.find(OTHER).unwrap_or_else(|| panic!("{target} other"));
        assert!(one < other, "{target}: one must come first\n{text}");
    }
    assert!(android.contains("quantity=\"one\"") && android.contains("quantity=\"other\""));
    assert!(po.contains("nplurals=2; plural=(n == 1 ? 0 : 1);"), "{po}");

    let after = unique_temp_dir("marathi_production_after");
    targets("production", &all, &after);
    fn collect(root: &Path, dir: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                collect(root, &path, out);
            } else {
                out.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(&path).unwrap(),
                );
            }
        }
    }
    let (mut old, mut new) = Default::default();
    collect(&before, &before, &mut old);
    collect(&after, &after, &mut new);
    assert!(!old.is_empty());
    assert_eq!(
        old.keys().collect::<Vec<_>>(),
        new.keys().collect::<Vec<_>>()
    );
    for (path, bytes) in &old {
        assert_eq!(bytes, &new[path], "{}", path.display());
    }

    // A case takes the smallest count its message allows, so each minimum
    // renders one category in every target.
    let meta = cat.join("meta/link.test.count.json");
    let sidecar = fs::read(&meta).unwrap();
    for (count, want) in [(0, "0 वह्या"), (1, "1 वही"), (2, "2 वह्या")] {
        let mut limited: serde_json::Value = serde_json::from_slice(&sidecar).unwrap();
        limited["arguments"][0]["min"] = count.into();
        fs::write(&meta, serde_json::to_vec(&limited).unwrap()).unwrap();
        // A new minimum is a new message to the catalog's history, so start it over.
        fs::remove_file(cat.join("history.json")).unwrap();
        for history in [false, true] {
            let mut config: serde_json::Value =
                serde_json::from_slice(&fs::read(cat.join("catalog.json")).unwrap()).unwrap();
            config["history"] = history.into();
            fs::write(
                cat.join("catalog.json"),
                serde_json::to_vec(&config).unwrap(),
            )
            .unwrap();
            if !history {
                update_history(&cat).unwrap();
            }
        }
        acknowledge();
        let out = unique_temp_dir("marathi_cases");
        targets("development", &all, &out);
        let cases: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("cases.json")).unwrap()).unwrap();
        let shown: std::collections::BTreeMap<_, _> = cases["cases"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|case| case["locale"] == "mr" && case["message_id"] == "link.test.count")
            .map(|case| {
                assert_eq!(case["inputs"]["count"], count);
                let text = case["logical_expected"].as_str().unwrap();
                let plain = text.replace(['\u{2068}', '\u{2069}'], "");
                (case["target"].as_str().unwrap().to_owned(), plain)
            })
            .collect();
        assert_eq!(shown.keys().collect::<Vec<_>>(), {
            let mut names = all;
            names.sort_unstable();
            names.to_vec()
        });
        for (target, text) in shown {
            assert_eq!(text, want, "{target}");
        }
        fs::remove_dir_all(out).unwrap();
    }

    for dir in [cat, before, dev, after] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn test_vietnamese_draft_has_one_count_form_across_targets() {
    const NOUN: &str = "quyển sổ";
    let cat = build_draft_test_catalog("vietnamese_targets");
    let reg = draft_registry(&["vi"]);
    let meta = cat.join("meta/link.test.count.json");
    let mut sidecar: serde_json::Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
    sidecar["webextension"] = false.into();
    fs::write(meta, serde_json::to_vec(&sidecar).unwrap()).unwrap();
    let all = ["rust", "esm", "classic", "apple", "android", "gettext"];
    let targets = |channel: &str, out: &Path| {
        let mut args = vec![
            cat.to_str().unwrap().to_string(),
            "--channel".to_string(),
            channel.to_string(),
            "--out".to_string(),
            out.to_str().unwrap().to_string(),
        ];
        for name in all {
            args.extend(["--target".to_string(), name.to_string()]);
        }
        assert_eq!(crate::cli::run_targets_with(&args, &reg), 0);
    };
    let before = unique_temp_dir("vietnamese_production_before");
    targets("production", &before);

    // A singular of its own is refused: Vietnamese has nothing to put there.
    let translation = |count: &str| {
        fs::write(
            cat.join("translations/vi.ftl"),
            format!(
                "link.test.hello = Xin chào\nlink.test.count = {{ $count ->\n{count}   *[other] {{ $count }} {NOUN}\n}}\n"
            ),
        )
        .unwrap();
    };
    translation(&format!("    [one] {{ $count }} {NOUN}\n"));
    let refused =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("vi"), reg.clone())
            .unwrap_err();
    assert!(
        refused
            .iter()
            .any(|f| f.locale == "vi" && f.rule == "cardinal-branch-unreachable"),
        "{refused:?}"
    );
    translation("");
    let args = [cat.to_str().unwrap(), "--acknowledge", "vi"].map(String::from);
    let mut err = Vec::new();
    let code = crate::cli::run_lock_with(&args, &reg, &mut err);
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));

    let dev = unique_temp_dir("vietnamese_development");
    targets("development", &dev);
    for api in ["esm/link-host/api.mjs", "classic/link-host/api.js"] {
        let text = fs::read_to_string(dev.join(api)).unwrap();
        let line = "\"vi\": { bundleLocale: \"vi\", cardinal: \"other\" }";
        assert!(text.contains(line), "{api}");
    }
    let android = fs::read_to_string(dev.join("android/link-host/values-vi/strings.xml")).unwrap();
    let items = |quantity: &str| android.matches(&format!("quantity=\"{quantity}\"")).count();
    assert_eq!((items("one"), items("other")), (0, 1), "{android}");
    let po = fs::read_to_string(dev.join("gettext/link-host/vi.po")).unwrap();
    assert!(po.contains("nplurals=1; plural=(0);"), "{po}");
    let cases: serde_json::Value =
        serde_json::from_slice(&fs::read(dev.join("cases.json")).unwrap()).unwrap();
    let mut shown = std::collections::BTreeSet::new();
    for case in cases["cases"].as_array().unwrap() {
        if case["locale"] == "vi" && case["message_id"] == "link.test.count" {
            let text = case["logical_expected"].as_str().unwrap();
            assert!(text.contains(NOUN), "{text}");
            shown.insert(case["target"].as_str().unwrap().to_owned());
        }
    }
    assert_eq!(shown.len(), all.len(), "{shown:?}");

    let after = unique_temp_dir("vietnamese_production_after");
    targets("production", &after);
    for rel in [
        "rust/link-host/api.rs",
        "esm/link-host/api.mjs",
        "esm/link-host/catalogs.mjs",
        "classic/link-host/api.js",
        "apple/link-host.xcstrings",
        "android/link-host/values/strings.xml",
        "cases.json",
    ] {
        assert_eq!(
            fs::read(before.join(rel)).unwrap(),
            fs::read(after.join(rel)).unwrap(),
            "{rel}"
        );
    }
    assert!(!after.join("android/link-host/values-vi").exists());
    for dir in [cat, before, dev, after] {
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn test_thai_other_plural_family_no_space_placeholders_and_targets() {
    let cat = build_draft_test_catalog("thai_other_plural");
    let reg = draft_registry(&["th"]);
    let prod_before = unique_temp_dir("thai_prod_before");
    let prod_after = unique_temp_dir("thai_prod_after");
    let dev_out = unique_temp_dir("thai_dev_out");
    let _ = fs::remove_dir_all(&prod_before);
    let _ = fs::remove_dir_all(&prod_after);
    let _ = fs::remove_dir_all(&dev_out);

    assert_eq!(
        crate::cli::run_targets_with(
            &[
                cat.to_str().unwrap().into(),
                "--channel".into(),
                "production".into(),
                "--target".into(),
                "esm".into(),
                "--out".into(),
                prod_before.to_str().unwrap().into(),
            ],
            &reg,
        ),
        0
    );

    // Thai (`other` family) rejects `[one]` on a cardinal select.
    fs::write(
        cat.join("translations/th.ftl"),
        "link.test.count = { $count ->\n    [one] เชื่อมต่อแล้ว{ $count }อุปกรณ์\n   *[other] เชื่อมต่อแล้ว{ $count }อุปกรณ์\n}\n",
    )
    .unwrap();
    let th_one_bad =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("th"), reg.clone())
            .unwrap_err();
    assert!(
        th_one_bad.iter().any(|f| f.locale == "th"
            && f.message_id == "link.test.count"
            && f.rule == "cardinal-branch-unreachable"),
        "expected th to reject [one], got {th_one_bad:?}"
    );

    // Thai (`other` family) still requires the select wrapper on a cardinal message.
    fs::write(
        cat.join("translations/th.ftl"),
        "link.test.count = เชื่อมต่อแล้ว{ $count }อุปกรณ์\n",
    )
    .unwrap();
    let th_bare_bad =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("th"), reg.clone())
            .unwrap_err();
    assert!(
        th_bare_bad.iter().any(|f| f.locale == "th"
            && f.message_id == "link.test.count"
            && f.rule == "selector-shape"),
        "expected th bare cardinal to fail selector-shape, got {th_bare_bad:?}"
    );

    // Valid Thai with spaceless text around fixed brand marks and placeholders + single `*[other]`.
    fs::write(
        cat.join("translations/th.ftl"),
        "link.test.hello = เปิดsolstoneบนโทรศัพท์\nlink.test.count = { $count ->\n   *[other] เชื่อมต่อแล้ว{ $count }อุปกรณ์\n}\n",
    )
    .unwrap();
    let mut th_err = Vec::new();
    assert_eq!(
        crate::cli::run_lock_with(
            &[
                cat.to_str().unwrap().into(),
                "--acknowledge".into(),
                "th".into(),
            ],
            &reg,
            &mut th_err,
        ),
        0,
        "{}",
        String::from_utf8_lossy(&th_err)
    );

    assert_eq!(
        crate::cli::run_targets_with(
            &[
                cat.to_str().unwrap().into(),
                "--channel".into(),
                "development".into(),
                "--locale".into(),
                "th".into(),
                "--target".into(),
                "esm".into(),
                "--target".into(),
                "rust".into(),
                "--target".into(),
                "classic".into(),
                "--target".into(),
                "android".into(),
                "--target".into(),
                "apple".into(),
                "--target".into(),
                "gettext".into(),
                "--out".into(),
                dev_out.to_str().unwrap().into(),
            ],
            &reg,
        ),
        0
    );
    let th_esm = fs::read_to_string(dev_out.join("esm/link-host/th.ftl")).unwrap();
    assert!(th_esm.contains("เปิดsolstoneบนโทรศัพท์"));
    assert!(th_esm.contains("เชื่อมต่อแล้ว{ NUMBER($count, useGrouping: 0) }อุปกรณ์"));
    assert!(
        dev_out
            .join("android/link-host/values-th/strings.xml")
            .is_file()
    );
    let th_xcstrings = fs::read_to_string(dev_out.join("apple/link-host.xcstrings")).unwrap();
    assert!(th_xcstrings.contains("\"th\":"));
    assert!(th_xcstrings.contains("เปิดsolstoneบนโทรศัพท์"));
    let th_po = fs::read_to_string(dev_out.join("gettext/link-host/th.po")).unwrap();
    assert!(th_po.contains("nplurals=1; plural=(0);"));

    // Production output stays byte-identical with Thai registered and drafted.
    assert_eq!(
        crate::cli::run_targets_with(
            &[
                cat.to_str().unwrap().into(),
                "--channel".into(),
                "production".into(),
                "--target".into(),
                "esm".into(),
                "--out".into(),
                prod_after.to_str().unwrap().into(),
            ],
            &reg,
        ),
        0
    );
    for rel in [
        "esm/link-host/api.mjs",
        "esm/link-host/catalogs.mjs",
        "esm/link-host/en-US.ftl",
        "cases.json",
    ] {
        assert_eq!(
            fs::read(prod_before.join(rel)).unwrap(),
            fs::read(prod_after.join(rel)).unwrap(),
            "production byte drift in {rel}"
        );
    }

    let _ = fs::remove_dir_all(&cat);
    let _ = fs::remove_dir_all(&prod_before);
    let _ = fs::remove_dir_all(&prod_after);
    let _ = fs::remove_dir_all(&dev_out);
}

#[test]
fn test_simplified_chinese_other_plural_no_space_placeholders_and_targets() {
    let cat = build_draft_test_catalog("zh_hans_other_plural");
    let reg = draft_registry(&["zh-Hans"]);
    let meta = cat.join("meta/link.test.hello.json");
    let mut sidecar: serde_json::Value = serde_json::from_slice(&fs::read(&meta).unwrap()).unwrap();
    sidecar["webextension"] = true.into();
    fs::write(&meta, serde_json::to_vec(&sidecar).unwrap()).unwrap();

    let prod_before = unique_temp_dir("zh_hans_prod_before");
    let prod_after = unique_temp_dir("zh_hans_prod_after");
    let dev_full = unique_temp_dir("zh_hans_dev_full");
    let dev_filtered = unique_temp_dir("zh_hans_dev_filtered");
    let han = "打开solstone在手机上。";

    let run_targets = |channel: &str, locale: Option<&str>, out: &Path| {
        let mut args = vec![
            cat.to_str().unwrap().to_string(),
            "--channel".to_string(),
            channel.to_string(),
            "--target".to_string(),
            "esm".to_string(),
            "--target".to_string(),
            "classic".to_string(),
            "--target".to_string(),
            "android".to_string(),
            "--target".to_string(),
            "apple".to_string(),
            "--target".to_string(),
            "gettext".to_string(),
            "--target".to_string(),
            "webextension".to_string(),
            "--out".to_string(),
            out.to_str().unwrap().to_string(),
        ];
        if let Some(locale) = locale {
            args.push("--locale".to_string());
            args.push(locale.to_string());
        }
        assert_eq!(
            crate::cli::run_targets_with(&args, &reg),
            0,
            "targets {channel} {locale:?}"
        );
    };

    run_targets("production", None, &prod_before);

    fs::write(
        cat.join("translations/zh-Hans.ftl"),
        "link.test.count = { $count ->\n    [one] 打开了{ $count }台\n   *[other] 打开了{ $count }台\n}\n",
    )
    .unwrap();
    let one_bad =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("zh-Hans"), reg.clone())
            .unwrap_err();
    assert!(
        one_bad.iter().any(|f| f.locale == "zh-Hans"
            && f.message_id == "link.test.count"
            && f.rule == "cardinal-branch-unreachable"),
        "expected zh-Hans to reject [one], got {one_bad:?}"
    );

    fs::write(
        cat.join("translations/zh-Hans.ftl"),
        "link.test.count = 打开了{ $count }台\n",
    )
    .unwrap();
    let bare_bad =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("zh-Hans"), reg.clone())
            .unwrap_err();
    assert!(
        bare_bad.iter().any(|f| f.locale == "zh-Hans"
            && f.message_id == "link.test.count"
            && f.rule == "selector-shape"),
        "expected zh-Hans bare cardinal to fail selector-shape, got {bare_bad:?}"
    );

    fs::write(
        cat.join("translations/zh-Hans.ftl"),
        format!(
            "link.test.hello = {han}\nlink.test.count = {{ $count ->\n   *[other] 打开了{{ $count }}台\n}}\n"
        ),
    )
    .unwrap();
    let mut zh_err = Vec::new();
    assert_eq!(
        crate::cli::run_lock_with(
            &[
                cat.to_str().unwrap().to_string(),
                "--acknowledge".to_string(),
                "zh-Hans".to_string(),
            ],
            &reg,
            &mut zh_err,
        ),
        0,
        "{}",
        String::from_utf8_lossy(&zh_err)
    );

    let assert_development = |out: &Path| {
        let locale_line = "\"zh-Hans\": { bundleLocale: \"zh\", cardinal: \"other\" }";
        let esm_api = fs::read_to_string(out.join("esm/link-host/api.mjs")).unwrap();
        assert!(
            esm_api.contains(locale_line),
            "esm api missing zh-Hans bundleLocale"
        );
        assert!(!esm_api.contains("bundleLocale: \"zh-Hans\""));
        assert!(!esm_api.contains("bundleLocale: \"other\""));
        let esm_ftl = fs::read_to_string(out.join("esm/link-host/zh-Hans.ftl")).unwrap();
        assert!(esm_ftl.contains(han));
        let classic = fs::read_to_string(out.join("classic/link-host/api.js")).unwrap();
        assert!(
            classic.contains(locale_line),
            "classic api missing zh-Hans bundleLocale"
        );
        let android =
            fs::read_to_string(out.join("android/link-host/values-b+zh+Hans/strings.xml")).unwrap();
        assert!(android.contains(han), "android resource missing Han value");
        let apple: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("apple/link-host.xcstrings")).unwrap())
                .unwrap();
        let hello_key = crate::history::compute_resource_key("link.test.hello");
        let localization = &apple["strings"][&hello_key]["localizations"]["zh-Hans"];
        assert!(
            localization.to_string().contains(han),
            "apple value missing Han: {localization}"
        );
        let native =
            fs::read_to_string(out.join("webextension/link-host/_locales/zh_CN/messages.json"))
                .unwrap();
        assert!(native.contains(han), "zh_CN messages missing Han");
        let po = fs::read_to_string(out.join("gettext/link-host/zh-Hans.po")).unwrap();
        assert!(po.contains("nplurals=1; plural=(0);"));
        assert!(po.contains(han));
    };

    run_targets("development", None, &dev_full);
    assert_development(&dev_full);
    run_targets("development", Some("zh-Hans"), &dev_filtered);
    assert_development(&dev_filtered);

    run_targets("production", None, &prod_after);
    fn collect(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
        let mut out = std::collections::BTreeMap::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(cur) = stack.pop() {
            for entry in fs::read_dir(&cur).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    let rel = path
                        .strip_prefix(dir)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.insert(rel, fs::read(&path).unwrap());
                }
            }
        }
        out
    }
    let before = collect(&prod_before);
    let after = collect(&prod_after);
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        after.keys().collect::<Vec<_>>()
    );
    for (rel, bytes) in &before {
        assert_eq!(
            after.get(rel),
            Some(bytes),
            "production byte drift in {rel}"
        );
        assert!(!rel.contains("zh-Hans"), "{rel}");
        assert!(!rel.contains("zh_CN"), "{rel}");
        assert!(!rel.contains("b+zh"), "{rel}");
    }

    for dir in [cat, prod_before, prod_after, dev_full, dev_filtered] {
        let _ = fs::remove_dir_all(dir);
    }
}

#[test]
fn test_multi_draft_locales_plural_families_and_fallback() {
    let cat = build_draft_test_catalog("multi_draft_locales");
    let reg = draft_registry(&["de", "it", "te"]);
    let dev_out = unique_temp_dir("multi_draft_dev_out");
    let _ = fs::remove_dir_all(&dev_out);

    // German (`en` family) rejects `[many]`, while Italian (`one-many`) requires `[many]`.
    fs::write(
        cat.join("translations/de.ftl"),
        "link.test.count = { $count ->\n    [one] { $count } Gerät\n    [many] { $count } Geräte\n   *[other] { $count } Geräte\n}\n",
    )
    .unwrap();
    let de_bad =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("de"), reg.clone())
            .unwrap_err();
    assert!(
        de_bad
            .iter()
            .any(|f| f.locale == "de" && f.message_id == "link.test.count"),
        "expected de to reject [many], got {de_bad:?}"
    );

    fs::write(
        cat.join("translations/it.ftl"),
        "link.test.count = { $count ->\n    [one] { $count } dispositivo\n   *[other] { $count } dispositivi\n}\n",
    )
    .unwrap();
    let it_bad =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("it"), reg.clone())
            .unwrap_err();
    assert!(
        it_bad
            .iter()
            .any(|f| f.locale == "it" && f.message_id == "link.test.count"),
        "expected it to require [many], got {it_bad:?}"
    );

    // Valid drafts for `de` (sharded) and `it` (single file), while `te` stays absent (falls back to English).
    fs::remove_file(cat.join("translations/de.ftl")).unwrap();
    let de_dir = cat.join("translations/de");
    fs::create_dir_all(&de_dir).unwrap();
    fs::write(
        de_dir.join("unit-a.ftl"),
        "link.test.hello = hallo welt\nlink.test.count = { $count ->\n    [one] { $count } Gerät\n   *[other] { $count } Geräte\n}\n",
    )
    .unwrap();
    fs::write(
        cat.join("translations/it.ftl"),
        "link.test.hello = ciao mondo\nlink.test.count = { $count ->\n    [one] { $count } dispositivo\n    [many] { $count } dispositivi\n   *[other] { $count } dispositivi\n}\n",
    )
    .unwrap();

    for loc in ["de", "it"] {
        let mut err = Vec::new();
        assert_eq!(
            crate::cli::run_lock_with(
                &[
                    cat.to_str().unwrap().into(),
                    "--acknowledge".into(),
                    loc.into(),
                ],
                &reg,
                &mut err,
            ),
            0,
            "{}",
            String::from_utf8_lossy(&err)
        );
    }

    // All three new draft locales lower together on development; `te` falls back cleanly to English.
    assert_eq!(
        crate::cli::run_targets_with(
            &[
                cat.to_str().unwrap().into(),
                "--channel".into(),
                "development".into(),
                "--target".into(),
                "esm".into(),
                "--target".into(),
                "android".into(),
                "--target".into(),
                "apple".into(),
                "--out".into(),
                dev_out.to_str().unwrap().into(),
            ],
            &reg,
        ),
        0
    );
    assert!(
        fs::read_to_string(dev_out.join("esm/link-host/de.ftl"))
            .unwrap()
            .contains("hallo welt")
    );
    assert!(
        fs::read_to_string(dev_out.join("esm/link-host/it.ftl"))
            .unwrap()
            .contains("ciao mondo")
    );
    assert!(
        fs::read_to_string(dev_out.join("esm/link-host/te.ftl"))
            .unwrap()
            .contains("hello world")
    );
    assert!(
        dev_out
            .join("android/link-host/values-de/strings.xml")
            .is_file()
    );
    assert!(
        dev_out
            .join("android/link-host/values-it/strings.xml")
            .is_file()
    );
    assert!(
        dev_out
            .join("android/link-host/values-te/strings.xml")
            .is_file()
    );

    let _ = fs::remove_dir_all(&cat);
    let _ = fs::remove_dir_all(&dev_out);
}

#[test]
fn test_draft_fallback_restricted_guard_and_prod_identity() {
    let cat = build_draft_test_catalog("draft_fallback");
    let reg = draft_registry(&["es-419"]);
    let prod_before = unique_temp_dir("draft_prod_before");
    let prod_after = unique_temp_dir("draft_prod_after");
    let dev_out = unique_temp_dir("draft_dev_out");
    let _ = fs::remove_dir_all(&prod_before);
    let _ = fs::remove_dir_all(&prod_after);
    let _ = fs::remove_dir_all(&dev_out);

    // Production output before any es-419 drafts exist
    assert_eq!(
        crate::cli::run_targets_with(
            &[
                cat.to_str().unwrap().into(),
                "--channel".into(),
                "production".into(),
                "--target".into(),
                "esm".into(),
                "--out".into(),
                prod_before.to_str().unwrap().into(),
            ],
            &reg,
        ),
        0
    );

    // Empty es-419 compiles cleanly on development (all cells fall back to English)
    let loaded_empty =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("es-419"), reg.clone())
            .unwrap();
    assert!(!loaded_empty.translations.contains_key("es-419"));

    // Writing a legal or statutory message into es-419 is refused (restricted-draft)
    fs::write(
        cat.join("translations/es-419.ftl"),
        "link.test.hello = hola mundo\nlink.test.terms = terms of service stay english\nlink.test.statute = cancel contracts here\n",
    )
    .unwrap();
    let restricted_faults =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("es-419"), reg.clone())
            .unwrap_err();
    assert!(
        restricted_faults
            .iter()
            .any(|f| f.rule == "restricted-draft" && f.message_id == "link.test.terms"),
        "expected restricted-draft for legal, got {restricted_faults:?}"
    );
    assert!(
        restricted_faults
            .iter()
            .any(|f| f.rule == "restricted-draft" && f.message_id == "link.test.statute"),
        "expected restricted-draft for statutory, got {restricted_faults:?}"
    );
    let mut bad_err = Vec::new();
    assert_ne!(
        crate::cli::run_lock_with(
            &[
                cat.to_str().unwrap().into(),
                "--acknowledge".into(),
                "es-419".into(),
            ],
            &reg,
            &mut bad_err,
        ),
        0
    );

    // Omitting legal, statutory, and an untranslated cardinal cell compiles and lowers cleanly
    fs::write(
        cat.join("translations/es-419.ftl"),
        "link.test.hello = hola mundo\n",
    )
    .unwrap();
    let mut ok_err = Vec::new();
    assert_eq!(
        crate::cli::run_lock_with(
            &[
                cat.to_str().unwrap().into(),
                "--acknowledge".into(),
                "es-419".into(),
            ],
            &reg,
            &mut ok_err,
        ),
        0,
        "{}",
        String::from_utf8_lossy(&ok_err)
    );

    // Only the translated message receives an es-419 ack in source-lock.json
    let lock = crate::freshness::SourceLock::load_from_file(&cat.join("source-lock.json")).unwrap();
    let acked: Vec<&str> = lock
        .messages
        .iter()
        .filter(|m| m.locales.iter().any(|a| a.locale == "es-419"))
        .map(|m| m.id.as_str())
        .collect();
    assert_eq!(acked, vec!["link.test.hello"]);

    // Development target build emits Spanish for translated cell and English fallback for omitted cells
    assert_eq!(
        crate::cli::run_targets_with(
            &[
                cat.to_str().unwrap().into(),
                "--channel".into(),
                "development".into(),
                "--target".into(),
                "esm".into(),
                "--target".into(),
                "rust".into(),
                "--target".into(),
                "android".into(),
                "--target".into(),
                "apple".into(),
                "--target".into(),
                "gettext".into(),
                "--out".into(),
                dev_out.to_str().unwrap().into(),
            ],
            &reg,
        ),
        0
    );
    let es_ftl = fs::read_to_string(dev_out.join("esm/link-host/es-419.ftl")).unwrap();
    assert!(es_ftl.contains("hola mundo"));
    assert!(es_ftl.contains("terms of service stay english"));
    assert!(es_ftl.contains("cancel contracts here"));
    assert!(es_ftl.contains("open your journal"));
    assert!(
        dev_out
            .join("android/link-host/values-b+es+419/strings.xml")
            .is_file()
    );

    // Production target output is byte-identical after es-419 draft lands
    assert_eq!(
        crate::cli::run_targets_with(
            &[
                cat.to_str().unwrap().into(),
                "--channel".into(),
                "production".into(),
                "--target".into(),
                "esm".into(),
                "--out".into(),
                prod_after.to_str().unwrap().into(),
            ],
            &reg,
        ),
        0
    );
    for rel in [
        "esm/link-host/api.mjs",
        "esm/link-host/catalogs.mjs",
        "esm/link-host/en-US.ftl",
        "cases.json",
    ] {
        assert_eq!(
            fs::read(prod_before.join(rel)).unwrap(),
            fs::read(prod_after.join(rel)).unwrap(),
            "production byte drift in {rel}"
        );
    }

    let _ = fs::remove_dir_all(&cat);
    let _ = fs::remove_dir_all(&prod_before);
    let _ = fs::remove_dir_all(&prod_after);
    let _ = fs::remove_dir_all(&dev_out);
}

#[test]
fn test_sharded_translations_scoped_ack_and_english_edit_staleness() {
    let cat = build_draft_test_catalog("draft_shards_stale");
    let shard_dir = cat.join("translations/es-419");
    fs::create_dir_all(&shard_dir).unwrap();

    // Unit A lands shard-a.ftl and acknowledges only its own ID
    fs::write(
        shard_dir.join("unit-a.ftl"),
        "link.test.hello = hola mundo\n",
    )
    .unwrap();
    let unit_a_ids = cat.join("unit-a.ids");
    fs::write(&unit_a_ids, "link.test.hello\n").unwrap();
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat.to_str().unwrap().into(),
            "--acknowledge".into(),
            "es-419".into(),
            "--ids-file".into(),
            unit_a_ids.to_str().unwrap().into(),
        ]),
        0
    );
    assert!(LoadedCatalog::load_and_validate(&cat, Channel::Development, Some("es-419")).is_ok());

    // Another session edits English for link.test.hello and refreshes source lock WITHOUT --acknowledge es-419
    let old_src = fs::read_to_string(cat.join("source/en-US.ftl")).unwrap();
    let new_src = old_src.replace(
        "link.test.hello = hello world",
        "link.test.hello = hello solstone",
    );
    fs::write(cat.join("source/en-US.ftl"), &new_src).unwrap();
    let parsed_new = parse_ftl_resource(&new_src, "en-US").unwrap();
    let new_rev = crate::freshness::compute_source_hash(&parsed_new.messages["link.test.hello"]);
    let meta_path = cat.join("meta/link.test.hello.json");
    let mut meta_val: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta_val["source_revision"] = serde_json::json!(new_rev);
    fs::write(&meta_path, serde_json::to_string_pretty(&meta_val).unwrap()).unwrap();

    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat.to_str().unwrap().into(),
        ]),
        0
    );

    // Production still compiles cleanly despite stale draft
    assert!(LoadedCatalog::load_and_validate(&cat, Channel::Production, None).is_ok());

    // Strict development compile flags link.test.hello as stale
    let stale_faults =
        LoadedCatalog::load_and_validate(&cat, Channel::Development, Some("es-419")).unwrap_err();
    assert!(
        stale_faults.iter().any(|f| f.rule == "stale"
            && f.locale == "es-419"
            && f.message_id == "link.test.hello"),
        "expected stale fault, got {stale_faults:?}"
    );

    // Unit B lands shard-b.ftl and acknowledges ONLY link.test.second -> unit A stays stale!
    fs::write(
        shard_dir.join("unit-b.ftl"),
        "link.test.second = abre tu diario\n",
    )
    .unwrap();
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat.to_str().unwrap().into(),
            "--acknowledge".into(),
            "es-419".into(),
            "--id".into(),
            "link.test.second".into(),
        ]),
        0
    );

    // link.test.hello MUST still be stale; link.test.second MUST be fresh
    let after_b_faults =
        LoadedCatalog::load_and_validate(&cat, Channel::Development, Some("es-419")).unwrap_err();
    assert_eq!(after_b_faults.len(), 1);
    assert_eq!(after_b_faults[0].rule, "stale");
    assert_eq!(after_b_faults[0].message_id, "link.test.hello");

    // status CLI exits 1 on whole catalog (stale link.test.hello) and 0 scoped to unit-b
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "status".into(),
            cat.to_str().unwrap().into(),
            "--locale".into(),
            "es-419".into(),
            "--json".into(),
        ]),
        1
    );
    let unit_b_ids = cat.join("unit-b.ids");
    fs::write(&unit_b_ids, "link.test.second\nlink.test.terms\n").unwrap();
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "status".into(),
            cat.to_str().unwrap().into(),
            "--locale".into(),
            "es-419".into(),
            "--ids-file".into(),
            unit_b_ids.to_str().unwrap().into(),
        ]),
        0
    );

    // --fallback-stale compiles on development and drops stale draft to English fallback, while refusing production
    assert!(
        LoadedCatalog::load_and_validate_with_options(&cat, Channel::Production, None, true)
            .is_err()
    );
    let dev_fb = LoadedCatalog::load_and_validate_with_options(
        &cat,
        Channel::Development,
        Some("es-419"),
        true,
    )
    .unwrap();
    assert!(!dev_fb.translations["es-419"].contains_key("link.test.hello"));
    assert!(dev_fb.translations["es-419"].contains_key("link.test.second"));
    assert!(dev_fb.stale_translations["es-419"].contains("link.test.hello"));

    // Duplicate ID across shards is rejected
    fs::write(
        shard_dir.join("unit-c.ftl"),
        "link.test.second = duplicado\n",
    )
    .unwrap();
    let dup_faults =
        LoadedCatalog::load_and_validate(&cat, Channel::Development, Some("es-419")).unwrap_err();
    assert!(
        dup_faults
            .iter()
            .any(|f| f.rule == "duplicate-id" && f.message_id == "link.test.second"),
        "expected duplicate-id across shards, got {dup_faults:?}"
    );
    fs::remove_file(shard_dir.join("unit-c.ftl")).unwrap();

    // Both single-file and shard directory for same locale is rejected
    fs::write(cat.join("translations/es-419.ftl"), "link.test.hello = x\n").unwrap();
    let conflict_faults =
        LoadedCatalog::load_and_validate(&cat, Channel::Development, Some("es-419")).unwrap_err();
    assert!(
        conflict_faults
            .iter()
            .any(|f| f.rule == "duplicate-locale-source"),
        "expected duplicate-locale-source, got {conflict_faults:?}"
    );
    fs::remove_file(cat.join("translations/es-419.ftl")).unwrap();

    // Export + import preserves sharded translations
    let exported = unique_temp_dir("draft_shard_export");
    let imported = unique_temp_dir("draft_shard_import");
    let _ = fs::remove_dir_all(&exported);
    let _ = fs::remove_dir_all(&imported);
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "export".into(),
            cat.to_str().unwrap().into(),
            "--out".into(),
            exported.to_str().unwrap().into(),
        ]),
        0
    );
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "import".into(),
            exported.to_str().unwrap().into(),
            "--dest".into(),
            imported.to_str().unwrap().into(),
        ]),
        0
    );
    assert!(imported.join("translations/es-419/unit-a.ftl").is_file());
    assert!(imported.join("translations/es-419/unit-b.ftl").is_file());

    let _ = fs::remove_dir_all(&cat);
    let _ = fs::remove_dir_all(&exported);
    let _ = fs::remove_dir_all(&imported);
}

#[test]
fn test_journal_dev_bundles_exclude_uncommitted_pseudo_and_repeatable_locale_filters() {
    let reg = LocaleRegistry::embedded().unwrap();
    for bundle_id in ["journal-window", "journal-windows-app", "journal-cli"] {
        let locales = reg
            .get_eligible_locales(Channel::Development, &[bundle_id.to_string()], None)
            .unwrap();
        assert!(
            locales.contains(&"en-US".to_string()),
            "{bundle_id}: {locales:?}"
        );
        assert!(
            locales.contains(&"es-419".to_string()),
            "{bundle_id}: {locales:?}"
        );
        assert!(
            !locales.contains(&"en-XA".to_string()),
            "{bundle_id} should not require uncommitted en-XA: {locales:?}"
        );
    }

    // Repeatable --locale filters PushMessages to en-US + es-419 without en-GB test tier
    let push_filtered = reg
        .get_eligible_locales_for(
            Channel::Development,
            &["PushMessages".to_string()],
            &["en-US".to_string(), "es-419".to_string()],
        )
        .unwrap();
    assert_eq!(
        push_filtered,
        vec!["en-US".to_string(), "es-419".to_string()]
    );

    // Exercise repeatable --locale through CLI targets on a draft catalog
    let cat = build_draft_test_catalog("repeatable_locale_cli");
    fs::write(
        cat.join("translations/es-419.ftl"),
        "link.test.hello = hola mundo\n",
    )
    .unwrap();
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat.to_str().unwrap().into(),
            "--acknowledge".into(),
            "es-419".into(),
        ]),
        0
    );
    let out = unique_temp_dir("repeatable_locale_out");
    let _ = fs::remove_dir_all(&out);
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "targets".into(),
            cat.to_str().unwrap().into(),
            "--channel".into(),
            "development".into(),
            "--locale".into(),
            "en-US".into(),
            "--locale".into(),
            "es-419".into(),
            "--target".into(),
            "esm".into(),
            "--out".into(),
            out.to_str().unwrap().into(),
        ]),
        0
    );
    assert!(out.join("esm/link-host/en-US.ftl").is_file());
    assert!(out.join("esm/link-host/es-419.ftl").is_file());
    let _ = fs::remove_dir_all(&cat);
    let _ = fs::remove_dir_all(&out);
}

#[test]
fn locale_registry_requires_cardinal_for_ordinary_non_private_locales() {
    let missing_cardinal = LocaleRegistry::load(
        r#"{
            "locales": [{
                "tag": "th",
                "tier": "draft",
                "purpose": "ordinary",
                "development": "released",
                "production": "withheld",
                "description": "Missing plural family"
            }],
            "namespaces": [],
            "bundles": []
        }"#,
    );
    assert_eq!(
        missing_cardinal.unwrap_err().to_string(),
        "*:*:plural-family"
    );

    let private_use = LocaleRegistry::load(
        r#"{
            "locales": [{
                "tag": "en-x-custom",
                "tier": "draft",
                "purpose": "ordinary",
                "development": "released",
                "production": "withheld",
                "description": "Private-use locale may omit cardinal"
            }],
            "namespaces": [],
            "bundles": []
        }"#,
    );
    assert!(private_use.is_ok());
}

#[test]
fn status_and_lock_reject_unregistered_and_non_bundle_locales() {
    let registry = LocaleRegistry::embedded().unwrap();
    let cat = build_draft_test_catalog("reject_unknown_locales");
    let cat_str = cat.to_str().unwrap().to_string();
    let lock_path = cat.join("source-lock.json");

    let run_status_cap = |args: Vec<String>| -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = crate::cli::run_status_with(&args, &registry, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    };
    let run_lock_cap = |args: Vec<String>| -> (i32, String) {
        let mut err = Vec::new();
        let code = crate::cli::run_lock_with(&args, &registry, &mut err);
        (code, String::from_utf8(err).unwrap())
    };

    let ids_path = cat.join("plain.ids");
    fs::write(&ids_path, "link.test.hello\n").unwrap();
    let missing_ids = cat.join("does-not-exist.ids");

    // 1. Absent source-lock.json must not be created when rejecting unregistered tags.
    let _ = fs::remove_file(&lock_path);
    for tag in ["eo", "zh-hans"] {
        let expected = format!("*:{tag}:unknown-locale\n");
        let (code, err) = run_lock_cap(vec![
            cat_str.clone(),
            "--acknowledge".into(),
            tag.into(),
            "--ids-file".into(),
            missing_ids.to_str().unwrap().into(),
        ]);
        assert_eq!(code, 1);
        assert_eq!(err, expected);
        assert!(!lock_path.exists());
    }

    // Create a valid source-lock.json and snapshot its bytes.
    let (init_code, init_err) = run_lock_cap(vec![cat_str.clone()]);
    assert_eq!(init_code, 0, "unexpected lock error: {init_err}");
    let orig_lock = fs::read(&lock_path).unwrap();

    // 2. Unregistered ("eo") and case-mismatched ("zh-hans") across:
    //    (a) absent translation file, (b) valid plain-text negative twin,
    //    (c) other-only plural translation.
    for tag in ["eo", "zh-hans"] {
        let expected = format!("*:{tag}:unknown-locale\n");
        let tr_path = cat.join(format!("translations/{tag}.ftl"));
        for fixture in [
            None,
            Some("link.test.hello = plain text\n"),
            Some("link.test.count = { $count ->\n   *[other] { $count } items\n}\n"),
        ] {
            match fixture {
                Some(content) => fs::write(&tr_path, content).unwrap(),
                None => {
                    let _ = fs::remove_file(&tr_path);
                }
            }
            for extra in [vec![], vec!["--json".into()]] {
                let mut args = vec![cat_str.clone(), "--locale".into(), tag.into()];
                args.extend(extra);
                let (code, out, err) = run_status_cap(args);
                assert_eq!(code, 1);
                assert_eq!(out, "");
                assert_eq!(err, expected);
            }
        }

        // Plain-text negative twin for lock --acknowledge (unscoped, --id, --ids-file).
        fs::write(&tr_path, "link.test.hello = plain text\n").unwrap();
        for lock_args in [
            vec![cat_str.clone(), "--acknowledge".into(), tag.into()],
            vec![
                cat_str.clone(),
                "--acknowledge".into(),
                tag.into(),
                "--id".into(),
                "link.test.hello".into(),
            ],
            vec![
                cat_str.clone(),
                "--acknowledge".into(),
                tag.into(),
                "--ids-file".into(),
                ids_path.to_str().unwrap().into(),
            ],
        ] {
            let (code, err) = run_lock_cap(lock_args);
            assert_eq!(code, 1);
            assert_eq!(err, expected);
            assert_eq!(fs::read(&lock_path).unwrap(), orig_lock);
        }

        // status rejects unregistered locale even before reading missing --ids-file.
        let (code, out, err) = run_status_cap(vec![
            cat_str.clone(),
            "--locale".into(),
            tag.into(),
            "--ids-file".into(),
            missing_ids.to_str().unwrap().into(),
            "--json".into(),
        ]);
        assert_eq!(code, 1);
        assert_eq!(out, "");
        assert_eq!(err, expected);
    }

    // 3. Globally registered locale absent from catalog bundle ("en-GB" is not in "link-host").
    assert!(registry.contains_locale("en-GB"));
    fs::write(
        cat.join("translations/en-GB.ftl"),
        "link.test.hello = hello\n",
    )
    .unwrap();
    for extra in [vec![], vec!["--json".into()]] {
        let mut args = vec![cat_str.clone(), "--locale".into(), "en-GB".into()];
        args.extend(extra);
        let (code, out, err) = run_status_cap(args);
        assert_eq!(code, 1);
        assert_eq!(out, "");
        assert_eq!(err, "*:en-GB:locale-channel\n");
    }
    let (code, err) = run_lock_cap(vec![
        cat_str.clone(),
        "--acknowledge".into(),
        "en-GB".into(),
    ]);
    assert_eq!(code, 1);
    assert_eq!(err, "*:en-GB:locale-channel\n");
    assert_eq!(fs::read(&lock_path).unwrap(), orig_lock);

    // 4. status rejects unregistered locale even on a catalog with broken source.
    let broken_src = fs::read_to_string(cat.join("source/en-US.ftl")).unwrap();
    fs::write(cat.join("source/en-US.ftl"), "not valid fluent {{{\n").unwrap();
    let (code, out, err) = run_status_cap(vec![
        cat_str.clone(),
        "--locale".into(),
        "eo".into(),
        "--json".into(),
    ]);
    assert_eq!(code, 1);
    assert_eq!(out, "");
    assert_eq!(err, "*:eo:unknown-locale\n");
    fs::write(cat.join("source/en-US.ftl"), broken_src).unwrap();

    // 5. Unregistered source_locale rejected by both lock and update_history.
    let bad_src_cat = unique_temp_dir("reject_unknown_source");
    fs::create_dir_all(bad_src_cat.join("source")).unwrap();
    fs::create_dir_all(bad_src_cat.join("meta")).unwrap();
    fs::write(
        bad_src_cat.join("catalog.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "catalog_version": 1,
            "label": "Unknown source locale",
            "history": true,
            "source_locale": "eo"
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(bad_src_cat.join("source/eo.ftl"), "link.test.hello = hi\n").unwrap();
    let (code, err) = run_lock_cap(vec![bad_src_cat.to_str().unwrap().into()]);
    assert_eq!(code, 1);
    assert_eq!(err, "*:eo:unknown-locale\n");
    assert!(!bad_src_cat.join("source-lock.json").exists());

    let hist_err = update_history(&bad_src_cat).unwrap_err();
    assert_eq!(
        hist_err.iter().map(ToString::to_string).collect::<Vec<_>>(),
        vec!["*:eo:unknown-locale"]
    );
    assert!(!bad_src_cat.join("history.json").exists());

    let _ = fs::remove_dir_all(&cat);
    let _ = fs::remove_dir_all(&bad_src_cat);
}

#[test]
fn other_only_locales_admit_other_only_plurals_in_draft_and_release() {
    use crate::target::{Target, publish};
    use crate::vocab::{LocaleTier, ReleaseState};

    let build_cat = |name: &str, inline: bool| -> PathBuf {
        let dir = unique_temp_dir(name);
        fs::create_dir_all(dir.join("source")).unwrap();
        fs::create_dir_all(dir.join("meta")).unwrap();
        fs::create_dir_all(dir.join("translations")).unwrap();
        let write_config = |history: bool| {
            fs::write(
                dir.join("catalog.json"),
                serde_json::to_string_pretty(&serde_json::json!({
                    "catalog_version": 1,
                    "label": "Other-only plural test catalog",
                    "history": history,
                    "source_locale": "en-US"
                }))
                .unwrap(),
            )
            .unwrap();
        };
        write_config(false);
        let (msg_id, src_ftl) = if inline {
            (
                "link.test.inline",
                "link.test.inline = { $count ->\n    [one] { $count } item on { $days ->\n        [one] { $days } day\n       *[other] { $days } days\n    }\n   *[other] { $count } items on { $days ->\n        [one] { $days } day\n       *[other] { $days } days\n    }\n}\n",
            )
        } else {
            (
                "link.test.count",
                "link.test.count = { $count ->\n    [one] { $count } item\n   *[other] { $count } items\n}\n",
            )
        };
        fs::write(dir.join("source/en-US.ftl"), src_ftl).unwrap();
        let parsed = parse_ftl_resource(src_ftl, "en-US").unwrap();
        let rev = crate::freshness::compute_source_hash(&parsed.messages[msg_id]);
        let mut arguments = vec![serde_json::json!({
            "name": "count",
            "type": "cardinal",
            "numeric_style": "ungrouped",
            "min": 0,
            "max": 1000
        })];
        if inline {
            arguments.push(serde_json::json!({
                "name": "days",
                "type": "cardinal",
                "numeric_style": "ungrouped",
                "min": 0,
                "max": 1000
            }));
        }
        let meta = serde_json::json!({
            "description": "cardinal test message",
            "context": "test context",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": arguments,
            "format_intent": "cardinal",
            "selector": {
                "name": "count",
                "type": "cardinal"
            },
            "max_length": 160,
            "source_revision": rev,
            "risk": "routine",
            "auto_merge": true
        });
        fs::write(
            dir.join(format!("meta/{msg_id}.json")),
            serde_json::to_string_pretty(&meta).unwrap(),
        )
        .unwrap();
        update_history(&dir).unwrap();
        write_config(true);
        dir
    };

    let draft_registry = draft_registry(&["th", "my", "zh-Hans"]);
    let mut release_registry = draft_registry.clone();
    for entry in &mut release_registry.locales {
        if matches!(entry.tag.as_str(), "th" | "my" | "zh-Hans") {
            entry.tier = LocaleTier::Release;
            entry.production = ReleaseState::Released;
        }
    }

    for (label, registry, channel, expect_draft) in [
        ("draft", &draft_registry, Channel::Development, true),
        ("release", &release_registry, Channel::Production, false),
    ] {
        for inline in [false, true] {
            let msg_id = if inline {
                "link.test.inline"
            } else {
                "link.test.count"
            };
            let cat = build_cat(&format!("other_only_{label}_{inline}"), inline);
            let cat_str = cat.to_str().unwrap().to_string();
            let lock_path = cat.join("source-lock.json");

            let mut init_err = Vec::new();
            assert_eq!(
                crate::cli::run_lock_with(std::slice::from_ref(&cat_str), registry, &mut init_err),
                0,
                "init lock failed: {}",
                String::from_utf8_lossy(&init_err)
            );

            for (loc, ok_body, bad_body) in [
                (
                    "th",
                    if inline {
                        "link.test.inline = { $count ->\n   *[other] { $count } รายการใน { $days ->\n       *[other] { $days } วัน\n    }\n}\n"
                    } else {
                        "link.test.count = { $count ->\n   *[other] { $count } รายการ\n}\n"
                    },
                    if inline {
                        "link.test.inline = { $count ->\n   *[other] { $count } รายการใน { $days ->\n        [one] { $days } วัน\n       *[other] { $days } วัน\n    }\n}\n"
                    } else {
                        "link.test.count = { $count ->\n    [one] { $count } รายการ\n   *[other] { $count } รายการ\n}\n"
                    },
                ),
                (
                    "my",
                    if inline {
                        "link.test.inline = { $count ->\n   *[other] { $count } ခု { $days ->\n       *[other] { $days } ရက်\n    }\n}\n"
                    } else {
                        "link.test.count = { $count ->\n   *[other] { $count } ခု\n}\n"
                    },
                    if inline {
                        "link.test.inline = { $count ->\n   *[other] { $count } ခု { $days ->\n        [one] { $days } ရက်\n       *[other] { $days } ရက်\n    }\n}\n"
                    } else {
                        "link.test.count = { $count ->\n    [one] { $count } ခု\n   *[other] { $count } ခု\n}\n"
                    },
                ),
                (
                    "zh-Hans",
                    if inline {
                        "link.test.inline = { $count ->\n   *[other] { $count } 项，共 { $days ->\n       *[other] { $days } 天\n    }\n}\n"
                    } else {
                        "link.test.count = { $count ->\n   *[other] { $count } 项\n}\n"
                    },
                    if inline {
                        "link.test.inline = { $count ->\n   *[other] { $count } 项，共 { $days ->\n        [one] { $days } 天\n       *[other] { $days } 天\n    }\n}\n"
                    } else {
                        "link.test.count = { $count ->\n    [one] { $count } 项\n   *[other] { $count } 项\n}\n"
                    },
                ),
            ] {
                let tr_path = cat.join(format!("translations/{loc}.ftl"));

                // First assert [one] fails closed in status, unscoped lock, scoped lock, and compile.
                fs::write(&tr_path, bad_body).unwrap();
                let before_bad_lock = fs::read(&lock_path).unwrap();
                let mut st_out = Vec::new();
                let mut st_err = Vec::new();
                let st_code = crate::cli::run_status_with(
                    &[
                        cat_str.clone(),
                        "--locale".into(),
                        loc.into(),
                        "--json".into(),
                    ],
                    registry,
                    &mut st_out,
                    &mut st_err,
                );
                assert_eq!(st_code, 1);
                assert_eq!(st_err, b"");
                let st_json: serde_json::Value = serde_json::from_slice(&st_out).unwrap();
                assert_eq!(st_json["draft"], serde_json::json!(expect_draft));
                assert_eq!(
                    st_json["invalid"],
                    serde_json::json!([format!("{msg_id}:{loc}:cardinal-branch-unreachable")])
                );

                for lock_args in [
                    vec![cat_str.clone(), "--acknowledge".into(), loc.into()],
                    vec![
                        cat_str.clone(),
                        "--acknowledge".into(),
                        loc.into(),
                        "--id".into(),
                        msg_id.into(),
                    ],
                ] {
                    let mut l_err = Vec::new();
                    let l_code = crate::cli::run_lock_with(&lock_args, registry, &mut l_err);
                    assert_eq!(
                        l_code, 1,
                        "{label}/{loc} inline={inline} should reject [one]"
                    );
                    assert_eq!(
                        String::from_utf8(l_err).unwrap(),
                        format!("{msg_id}:{loc}:cardinal-branch-unreachable\n")
                    );
                    assert_eq!(fs::read(&lock_path).unwrap(), before_bad_lock);
                }

                let bad_load =
                    LoadedCatalog::load_with_registry(&cat, channel, Some(loc), registry.clone())
                        .unwrap_err();
                let expected_bad = if channel == Channel::Production {
                    vec![format!("{msg_id}:{loc}:cardinal-branch-unreachable")]
                } else {
                    vec![
                        format!("{msg_id}:{loc}:cardinal-branch-unreachable"),
                        format!("{msg_id}:{loc}:stale"),
                    ]
                };
                assert_eq!(
                    bad_load.iter().map(ToString::to_string).collect::<Vec<_>>(),
                    expected_bad,
                    "unexpected faults for {label}/{loc}"
                );

                // Now write valid *[other]-only plural; admit via scoped and unscoped lock, status, compile, and targets.
                fs::write(&tr_path, ok_body).unwrap();
                for lock_args in [
                    vec![
                        cat_str.clone(),
                        "--acknowledge".into(),
                        loc.into(),
                        "--id".into(),
                        msg_id.into(),
                    ],
                    vec![cat_str.clone(), "--acknowledge".into(), loc.into()],
                ] {
                    let mut l_err = Vec::new();
                    let l_code = crate::cli::run_lock_with(&lock_args, registry, &mut l_err);
                    assert_eq!(
                        l_code,
                        0,
                        "{label}/{loc} inline={inline} lock failed: {}",
                        String::from_utf8_lossy(&l_err)
                    );
                }

                let mut ok_out = Vec::new();
                let mut ok_err = Vec::new();
                let ok_code = crate::cli::run_status_with(
                    &[
                        cat_str.clone(),
                        "--locale".into(),
                        loc.into(),
                        "--json".into(),
                    ],
                    registry,
                    &mut ok_out,
                    &mut ok_err,
                );
                assert_eq!(ok_code, 0, "stderr: {}", String::from_utf8_lossy(&ok_err));
                let ok_json: serde_json::Value = serde_json::from_slice(&ok_out).unwrap();
                assert_eq!(ok_json["draft"], serde_json::json!(expect_draft));
                assert_eq!(ok_json["invalid"], serde_json::json!([]));
                assert_eq!(ok_json["fresh"], serde_json::json!([msg_id]));

                let loaded =
                    LoadedCatalog::load_with_registry(&cat, channel, Some(loc), registry.clone())
                        .unwrap_or_else(|e| {
                            panic!("{label}/{loc} inline={inline} load failed: {e:?}")
                        });

                let targets: Vec<Target> = if inline {
                    vec![Target::Rust, Target::Esm, Target::Classic]
                } else {
                    vec![
                        Target::Rust,
                        Target::Esm,
                        Target::Classic,
                        Target::Apple,
                        Target::Android,
                        Target::Gettext,
                        Target::Webextension,
                    ]
                };
                let out_dir = unique_temp_dir(&format!("other_only_out_{label}_{loc}_{inline}"));
                let _ = fs::remove_dir_all(&out_dir);
                publish(&loaded, channel, Some(loc), &targets, &out_dir).unwrap_or_else(|e| {
                    panic!("{label}/{loc} inline={inline} publish failed: {e:?}")
                });
                let _ = fs::remove_dir_all(&out_dir);
            }

            let _ = fs::remove_dir_all(&cat);
        }
    }
}

fn draft_registry(tags: &[&str]) -> LocaleRegistry {
    use crate::vocab::{LocaleTier, ReleaseState};
    let mut reg = LocaleRegistry::embedded().unwrap();
    for entry in &mut reg.locales {
        if tags.contains(&entry.tag.as_str()) {
            entry.tier = LocaleTier::Draft;
            entry.development = ReleaseState::Released;
            entry.production = ReleaseState::Withheld;
        }
    }
    reg
}

fn promoted_registry(tags: &[&str]) -> LocaleRegistry {
    use crate::vocab::{LocaleTier, ReleaseState};
    let mut reg = LocaleRegistry::embedded().unwrap();
    for entry in &mut reg.locales {
        if tags.contains(&entry.tag.as_str()) {
            entry.tier = LocaleTier::Release;
            entry.production = ReleaseState::Released;
        }
    }
    reg
}

fn lock_and_sync_source_revisions(cat: &Path, registry: &LocaleRegistry) {
    let mut err = Vec::new();
    let code = crate::cli::run_lock_with(&[cat.to_str().unwrap().into()], registry, &mut err);
    assert_eq!(code, 0, "lock failed: {}", String::from_utf8_lossy(&err));
    let lock = crate::freshness::SourceLock::load_from_file(&cat.join("source-lock.json")).unwrap();
    for msg in &lock.messages {
        let meta_path = cat.join(format!("meta/{}.json", msg.id));
        let mut meta: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
        meta["source_revision"] = serde_json::Value::String(msg.source.clone());
        fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    }
}

fn init_catalog_shell(prefix: &str) -> PathBuf {
    let dir = unique_temp_dir(prefix);
    fs::create_dir_all(dir.join("source")).unwrap();
    fs::create_dir_all(dir.join("meta")).unwrap();
    fs::create_dir_all(dir.join("translations")).unwrap();
    let cfg = serde_json::json!({
        "catalog_version": 1,
        "label": prefix,
        "source_locale": "en-US",
        "history": false
    });
    fs::write(
        dir.join("catalog.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    )
    .unwrap();
    dir
}

fn enable_catalog_history(dir: &Path) {
    update_history(dir).unwrap();
    let cfg_path = dir.join("catalog.json");
    let mut cfg: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&cfg_path).unwrap()).unwrap();
    cfg["history"] = serde_json::Value::Bool(true);
    fs::write(&cfg_path, serde_json::to_string_pretty(&cfg).unwrap()).unwrap();
}

#[test]
fn test_release_locale_absent_fallback_and_restricted_rules() {
    use crate::target::{Target, publish};

    let cat = init_catalog_shell("rel_absent");
    let cat_str = cat.to_str().unwrap().to_string();
    let zero_hash = "0".repeat(64);
    fs::write(
        cat.join("source/en-US.ftl"),
        concat!(
            "link.test.fresh = Fresh source text\n",
            "link.test.absent = Absent routine English\n",
            "link.test.mode = { $mode ->\n",
            "    [fast] Fast English mode\n",
            "   *[safe] Safe English mode\n",
            "}\n",
            "link.test.count = { $count ->\n",
            "    [one] One English item\n",
            "   *[other] { $count } English items\n",
            "}\n",
            "link.test.terms = Legal terms English\n",
            "link.test.statute = Statutory notice English\n",
        ),
    )
    .unwrap();

    let text_meta = |risk: &str, auto_merge: bool| {
        serde_json::json!({
            "description": "test message",
            "context": "test context",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": [],
            "format_intent": "text",
            "max_length": 120,
            "source_revision": zero_hash,
            "risk": risk,
            "auto_merge": auto_merge
        })
    };
    fs::write(
        cat.join("meta/link.test.fresh.json"),
        serde_json::to_string_pretty(&text_meta("routine", true)).unwrap(),
    )
    .unwrap();
    fs::write(
        cat.join("meta/link.test.absent.json"),
        serde_json::to_string_pretty(&text_meta("routine", true)).unwrap(),
    )
    .unwrap();
    fs::write(
        cat.join("meta/link.test.mode.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "description": "enum message",
            "context": "test context",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": [{"name": "mode", "type": "string"}],
            "format_intent": "enum",
            "selector": {"name": "mode", "type": "string", "enum_values": ["fast", "safe"], "enum_default": "safe"},
            "max_length": 120,
            "source_revision": zero_hash,
            "risk": "routine",
            "auto_merge": true
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        cat.join("meta/link.test.count.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "description": "cardinal message",
            "context": "test context",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": [{"name": "count", "type": "cardinal", "numeric_style": "ungrouped", "min": 0, "max": 1000}],
            "format_intent": "cardinal",
            "selector": {"name": "count", "type": "cardinal"},
            "max_length": 120,
            "source_revision": zero_hash,
            "risk": "routine",
            "auto_merge": true
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        cat.join("meta/link.test.terms.json"),
        serde_json::to_string_pretty(&text_meta("legal", false)).unwrap(),
    )
    .unwrap();
    fs::write(
        cat.join("meta/link.test.statute.json"),
        serde_json::to_string_pretty(&text_meta("statutory", false)).unwrap(),
    )
    .unwrap();

    let draft_reg = draft_registry(&["es-419"]);
    let rel_reg = promoted_registry(&["es-419"]);
    let tr_path = cat.join("translations/es-419.ftl");

    // 1. Entire translations/es-419.ftl absent -> compiles & lowers to targets cleanly on release.
    enable_catalog_history(&cat);
    lock_and_sync_source_revisions(&cat, &rel_reg);
    let loaded_none =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, None, rel_reg.clone())
            .expect("absent release translation file should fall back to English");
    let out_none = unique_temp_dir("rel_absent_none_out");
    let _ = fs::remove_dir_all(&out_none);
    publish(
        &loaded_none,
        Channel::Production,
        None,
        &[Target::Rust, Target::Gettext],
        &out_none,
    )
    .unwrap();
    let po_none = fs::read_to_string(out_none.join("gettext/link-host/es-419.po")).unwrap();
    assert!(po_none.contains("Absent routine English"));
    assert!(po_none.contains("Legal terms English"));
    let _ = fs::remove_dir_all(&out_none);

    // 2. Empty shard directory translations/es-419/ -> compiles & lowers cleanly on release.
    let shard_dir = cat.join("translations/es-419");
    fs::create_dir_all(&shard_dir).unwrap();
    let loaded_empty_dir =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, None, rel_reg.clone())
            .expect("empty release shard dir should fall back to English");
    let out_empty_dir = unique_temp_dir("rel_absent_empty_dir_out");
    let _ = fs::remove_dir_all(&out_empty_dir);
    publish(
        &loaded_empty_dir,
        Channel::Production,
        None,
        &[Target::Gettext],
        &out_empty_dir,
    )
    .unwrap();
    let _ = fs::remove_dir_all(&out_empty_dir);
    fs::remove_dir_all(&shard_dir).unwrap();

    // 3. One fresh sibling + absent ordinary (text, enum, cardinal) + absent legal & statutory.
    fs::write(&tr_path, "link.test.fresh = Texto fresco traducido\n").unwrap();
    let mut err = Vec::new();
    assert_eq!(
        crate::cli::run_lock_with(
            &[cat_str.clone(), "--acknowledge".into(), "es-419".into()],
            &rel_reg,
            &mut err,
        ),
        0,
        "stderr: {}",
        String::from_utf8_lossy(&err)
    );

    // Both Production and Development succeed with 0 faults.
    for channel in [Channel::Production, Channel::Development] {
        let loaded =
            LoadedCatalog::load_with_registry(&cat, channel, Some("es-419"), rel_reg.clone())
                .unwrap_or_else(|e| panic!("{channel:?} failed: {e:?}"));
        assert!(loaded.translations["es-419"].contains_key("link.test.fresh"));
        assert!(!loaded.translations["es-419"].contains_key("link.test.absent"));
        assert!(!loaded.translations["es-419"].contains_key("link.test.terms"));
        assert!(!loaded.translations["es-419"].contains_key("link.test.statute"));
    }

    let loaded_prod =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, None, rel_reg.clone())
            .unwrap();

    // IR omits absent locale translations while retaining the fresh sibling.
    let selected = vec!["en-US".to_string(), "es-419".to_string()];
    let ns_owners = loaded_prod.registry.get_namespace_owners();
    let ir = build_ir(
        Channel::Production,
        &loaded_prod.config.source_locale,
        &selected,
        &loaded_prod.source_messages,
        &loaded_prod.metadata,
        &loaded_prod.translations,
        &ns_owners,
    );
    let fresh_ir = ir
        .messages
        .iter()
        .find(|m| m.id == "link.test.fresh")
        .unwrap();
    assert!(fresh_ir.translations.iter().any(|t| t.locale == "es-419"));
    let absent_ir = ir
        .messages
        .iter()
        .find(|m| m.id == "link.test.absent")
        .unwrap();
    assert!(!absent_ir.translations.iter().any(|t| t.locale == "es-419"));

    // All 7 targets succeed; es-419 output carries English fallback for absent rows + translated fresh sibling.
    let out_all = unique_temp_dir("rel_absent_all7_out");
    let _ = fs::remove_dir_all(&out_all);
    let all_targets = [
        Target::Rust,
        Target::Esm,
        Target::Classic,
        Target::Apple,
        Target::Android,
        Target::Gettext,
        Target::Webextension,
    ];
    publish(
        &loaded_prod,
        Channel::Production,
        None,
        &all_targets,
        &out_all,
    )
    .unwrap();
    let es_po = fs::read_to_string(out_all.join("gettext/link-host/es-419.po")).unwrap();
    assert!(es_po.contains("Texto fresco traducido"));
    assert!(!es_po.contains("msgstr \"Fresh source text\""));
    assert!(es_po.contains("Absent routine English"));
    assert!(es_po.contains("Fast English mode"));
    assert!(es_po.contains("One English item"));
    assert!(es_po.contains("Legal terms English"));
    assert!(es_po.contains("Statutory notice English"));
    let es_android =
        fs::read_to_string(out_all.join("android/link-host/values-b+es+419/strings.xml")).unwrap();
    assert!(es_android.contains("Texto fresco traducido"));
    assert!(es_android.contains("Absent routine English"));
    assert!(es_android.contains("Legal terms English"));
    let _ = fs::remove_dir_all(&out_all);

    // Coverage leaves absent cells uncovered (only 1 of 6 for es-419).
    let mut bundle_locales = HashMap::new();
    bundle_locales.insert("link-host".to_string(), vec!["es-419".to_string()]);
    let msg_bundles: HashMap<String, Vec<String>> = loaded_prod
        .metadata
        .iter()
        .map(|(id, m)| (id.clone(), m.bundles.clone()))
        .collect();
    let cov = CoverageReport::compute(
        &bundle_locales,
        &msg_bundles,
        &loaded_prod.source_messages,
        &loaded_prod.translations,
        &HashSet::new(),
    );
    assert_eq!(cov.messages_num, 1);
    assert_eq!(cov.messages_den, 6);

    // status --json separates missing vs excluded_restricted and exits 0 (no stale/invalid/unknown).
    let mut st_out = Vec::new();
    let mut st_err = Vec::new();
    let st_code = crate::cli::run_status_with(
        &[
            cat_str.clone(),
            "--locale".into(),
            "es-419".into(),
            "--json".into(),
        ],
        &rel_reg,
        &mut st_out,
        &mut st_err,
    );
    assert_eq!(st_code, 0, "stderr: {}", String::from_utf8_lossy(&st_err));
    let st_json: serde_json::Value = serde_json::from_slice(&st_out).unwrap();
    assert_eq!(st_json["draft"], serde_json::json!(false));
    assert_eq!(st_json["fresh"], serde_json::json!(["link.test.fresh"]));
    assert_eq!(
        st_json["missing"],
        serde_json::json!(["link.test.absent", "link.test.count", "link.test.mode"])
    );
    assert_eq!(
        st_json["excluded_restricted"],
        serde_json::json!(["link.test.statute", "link.test.terms"])
    );

    // lock --acknowledge --id <absent> still faults missing-translation.
    let mut ack_err = Vec::new();
    let ack_code = crate::cli::run_lock_with(
        &[
            cat_str.clone(),
            "--acknowledge".into(),
            "es-419".into(),
            "--id".into(),
            "link.test.absent".into(),
        ],
        &rel_reg,
        &mut ack_err,
    );
    assert_ne!(ack_code, 0);
    assert!(
        String::from_utf8_lossy(&ack_err).contains("missing-translation"),
        "expected missing-translation, got {}",
        String::from_utf8_lossy(&ack_err)
    );

    // 4. Present legal/statutory rows keep today's strict rules on release (and draft).
    fs::write(
        &tr_path,
        concat!(
            "link.test.fresh = Texto fresco traducido\n",
            "link.test.terms = Terminos legales traducidos\n",
            "link.test.statute = Aviso legal traducido\n",
        ),
    )
    .unwrap();
    // On draft, still faults restricted-draft.
    let draft_faults =
        LoadedCatalog::load_with_registry(&cat, Channel::Development, Some("es-419"), draft_reg)
            .unwrap_err();
    assert!(
        draft_faults
            .iter()
            .any(|f| f.rule == "restricted-draft" && f.message_id == "link.test.terms")
    );
    assert!(
        draft_faults
            .iter()
            .any(|f| f.rule == "restricted-draft" && f.message_id == "link.test.statute")
    );

    // On release, unacknowledged present legal/statutory faults stale under Production AND Development --fallback-stale.
    for (ch, fb) in [(Channel::Production, false), (Channel::Development, true)] {
        let faults = LoadedCatalog::load_with_registry_options(
            &cat,
            ch,
            Some("es-419"),
            rel_reg.clone(),
            fb,
        )
        .unwrap_err();
        assert!(
            faults
                .iter()
                .any(|f| f.rule == "stale" && f.message_id == "link.test.terms"),
            "expected stale for unacked legal on {ch:?} fb={fb}, got {faults:?}"
        );
        assert!(
            faults
                .iter()
                .any(|f| f.rule == "stale" && f.message_id == "link.test.statute"),
            "expected stale for unacked statutory on {ch:?} fb={fb}, got {faults:?}"
        );
    }

    // Acknowledge present legal/statutory -> compiles cleanly and renders translation.
    err.clear();
    assert_eq!(
        crate::cli::run_lock_with(
            &[cat_str.clone(), "--acknowledge".into(), "es-419".into()],
            &rel_reg,
            &mut err,
        ),
        0,
        "stderr: {}",
        String::from_utf8_lossy(&err)
    );
    let loaded_present = LoadedCatalog::load_with_registry(
        &cat,
        Channel::Production,
        Some("es-419"),
        rel_reg.clone(),
    )
    .unwrap();
    assert!(loaded_present.translations["es-419"].contains_key("link.test.terms"));
    assert!(loaded_present.translations["es-419"].contains_key("link.test.statute"));

    // Invalid present legal translation (unexpected argument) fails closed.
    fs::write(
        &tr_path,
        concat!(
            "link.test.fresh = Texto fresco traducido\n",
            "link.test.terms = Bad { $extra } legal\n",
            "link.test.statute = Aviso legal traducido\n",
        ),
    )
    .unwrap();
    let inv_faults = LoadedCatalog::load_with_registry(
        &cat,
        Channel::Production,
        Some("es-419"),
        rel_reg.clone(),
    )
    .unwrap_err();
    assert!(
        inv_faults
            .iter()
            .any(|f| f.message_id == "link.test.terms" && f.rule != "stale"),
        "expected validation fault on invalid legal, got {inv_faults:?}"
    );
    fs::write(
        &tr_path,
        concat!(
            "link.test.fresh = Texto fresco traducido\n",
            "link.test.terms = Terminos legales traducidos\n",
            "link.test.statute = Aviso legal traducido\n",
        ),
    )
    .unwrap();

    // Edit source for legal & statutory, refresh source_revision + lock (no ack) -> stale fails closed
    // on BOTH Production and Development --fallback-stale.
    let updated_src = fs::read_to_string(cat.join("source/en-US.ftl"))
        .unwrap()
        .replace("Legal terms English", "Legal terms English v2")
        .replace("Statutory notice English", "Statutory notice English v2");
    fs::write(cat.join("source/en-US.ftl"), updated_src).unwrap();
    lock_and_sync_source_revisions(&cat, &rel_reg);
    for (ch, fb) in [(Channel::Production, false), (Channel::Development, true)] {
        let faults = LoadedCatalog::load_with_registry_options(
            &cat,
            ch,
            Some("es-419"),
            rel_reg.clone(),
            fb,
        )
        .unwrap_err();
        assert!(
            faults
                .iter()
                .any(|f| f.rule == "stale" && f.message_id == "link.test.terms"),
            "expected stale for drifted legal on {ch:?} fb={fb}, got {faults:?}"
        );
        assert!(
            faults
                .iter()
                .any(|f| f.rule == "stale" && f.message_id == "link.test.statute"),
            "expected stale for drifted statutory on {ch:?} fb={fb}, got {faults:?}"
        );
    }

    // Re-acknowledge, then set a mismatched approval on present legal -> approval-revision.
    err.clear();
    assert_eq!(
        crate::cli::run_lock_with(
            &[cat_str.clone(), "--acknowledge".into(), "es-419".into()],
            &rel_reg,
            &mut err,
        ),
        0
    );
    let terms_meta_path = cat.join("meta/link.test.terms.json");
    let mut terms_meta: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&terms_meta_path).unwrap()).unwrap();
    terms_meta["approval"] = serde_json::json!({
        "locale": "es-419",
        "source_revision": "f".repeat(64),
        "translation_revision": "e".repeat(64)
    });
    fs::write(
        &terms_meta_path,
        serde_json::to_string_pretty(&terms_meta).unwrap(),
    )
    .unwrap();
    let app_faults =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, Some("es-419"), rel_reg)
            .unwrap_err();
    assert!(
        app_faults
            .iter()
            .any(|f| f.rule == "approval-revision" && f.message_id == "link.test.terms"),
        "expected approval-revision, got {app_faults:?}"
    );

    let _ = fs::remove_dir_all(&cat);
}

#[test]
fn test_release_locale_inline_cardinal_absent_fallback() {
    use crate::target::{Target, publish};

    let cat = init_catalog_shell("rel_inline_absent");
    let zero_hash = "0".repeat(64);
    fs::write(
        cat.join("source/en-US.ftl"),
        concat!(
            "link.test.fresh = Fresh sibling\n",
            "link.test.inline = { $count ->\n",
            "    [one] One file in { $days ->\n",
            "        [one] one day\n",
            "       *[other] { $days } days\n",
            "    }\n",
            "   *[other] { $count } files in { $days ->\n",
            "        [one] one day\n",
            "       *[other] { $days } days\n",
            "    }\n",
            "}\n",
        ),
    )
    .unwrap();
    fs::write(
        cat.join("meta/link.test.fresh.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "description": "fresh text",
            "context": "test",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": [],
            "format_intent": "text",
            "max_length": 80,
            "source_revision": zero_hash,
            "risk": "routine",
            "auto_merge": true
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        cat.join("meta/link.test.inline.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "description": "inline cardinal",
            "context": "test",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": [
                {"name": "count", "type": "cardinal", "numeric_style": "ungrouped", "min": 0, "max": 1000},
                {"name": "days", "type": "cardinal", "numeric_style": "ungrouped", "min": 0, "max": 1000}
            ],
            "format_intent": "cardinal",
            "selector": {"name": "count", "type": "cardinal"},
            "max_length": 160,
            "source_revision": zero_hash,
            "risk": "routine",
            "auto_merge": true
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        cat.join("translations/es-419.ftl"),
        "link.test.fresh = Hermano fresco\n",
    )
    .unwrap();

    let rel_reg = promoted_registry(&["es-419"]);
    enable_catalog_history(&cat);
    lock_and_sync_source_revisions(&cat, &rel_reg);
    let mut err = Vec::new();
    assert_eq!(
        crate::cli::run_lock_with(
            &[
                cat.to_str().unwrap().into(),
                "--acknowledge".into(),
                "es-419".into()
            ],
            &rel_reg,
            &mut err,
        ),
        0
    );

    let loaded =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, Some("es-419"), rel_reg)
            .unwrap();
    let out_dir = unique_temp_dir("rel_inline_absent_out");
    let _ = fs::remove_dir_all(&out_dir);
    publish(
        &loaded,
        Channel::Production,
        Some("es-419"),
        &[Target::Rust, Target::Esm, Target::Classic],
        &out_dir,
    )
    .unwrap();
    let esm = fs::read_to_string(out_dir.join("esm/link-host/es-419.ftl")).unwrap();
    assert!(esm.contains("Hermano fresco"));
    assert!(esm.contains("One file in"));
    let _ = fs::remove_dir_all(&out_dir);
    let _ = fs::remove_dir_all(&cat);
}

#[test]
fn test_release_locale_stale_and_unacked_ordinary_fallback() {
    use crate::target::{Target, publish};

    let cat = init_catalog_shell("rel_stale");
    let cat_str = cat.to_str().unwrap().to_string();
    let zero_hash = "0".repeat(64);
    fs::write(
        cat.join("source/en-US.ftl"),
        concat!(
            "link.test.fresh = Fresh English\n",
            "link.test.drift = Old English drift\n",
            "link.test.unacked = Unacked English source\n",
        ),
    )
    .unwrap();
    for id in ["link.test.fresh", "link.test.drift", "link.test.unacked"] {
        fs::write(
            cat.join(format!("meta/{id}.json")),
            serde_json::to_string_pretty(&serde_json::json!({
                "description": "test",
                "context": "test",
                "surfaces": ["link-host"],
                "bundles": ["link-host"],
                "arguments": [],
                "format_intent": "text",
                "max_length": 120,
                "source_revision": zero_hash,
                "risk": "routine",
                "auto_merge": true
            }))
            .unwrap(),
        )
        .unwrap();
    }

    let rel_reg = promoted_registry(&["es-419"]);
    enable_catalog_history(&cat);
    fs::write(
        cat.join("translations/es-419.ftl"),
        "link.test.fresh = Fresco\nlink.test.drift = Viejo texto obsoleto\n",
    )
    .unwrap();
    lock_and_sync_source_revisions(&cat, &rel_reg);
    let mut err = Vec::new();
    assert_eq!(
        crate::cli::run_lock_with(
            &[cat_str.clone(), "--acknowledge".into(), "es-419".into()],
            &rel_reg,
            &mut err,
        ),
        0
    );

    // Drift link.test.drift without re-ack, and add an unacknowledged translation for link.test.unacked.
    let updated_src = fs::read_to_string(cat.join("source/en-US.ftl"))
        .unwrap()
        .replace("Old English drift", "New English drift");
    fs::write(cat.join("source/en-US.ftl"), updated_src).unwrap();
    fs::write(
        cat.join("translations/es-419.ftl"),
        concat!(
            "link.test.fresh = Fresco\n",
            "link.test.drift = Viejo texto obsoleto\n",
            "link.test.unacked = Texto sin confirmar\n",
        ),
    )
    .unwrap();
    lock_and_sync_source_revisions(&cat, &rel_reg);

    // Production with --fallback-stale is still rejected.
    let fb_prod_err = LoadedCatalog::load_with_registry_options(
        &cat,
        Channel::Production,
        None,
        rel_reg.clone(),
        true,
    )
    .unwrap_err();
    assert_eq!(fb_prod_err[0].rule, "fallback-stale-production");

    // Production without --fallback-stale succeeds, drops stale & unacked to current English source.
    let prod = LoadedCatalog::load_with_registry(&cat, Channel::Production, None, rel_reg.clone())
        .unwrap();
    assert!(prod.translations["es-419"].contains_key("link.test.fresh"));
    assert!(!prod.translations["es-419"].contains_key("link.test.drift"));
    assert!(!prod.translations["es-419"].contains_key("link.test.unacked"));
    assert!(prod.stale_translations["es-419"].contains("link.test.drift"));
    assert!(prod.stale_translations["es-419"].contains("link.test.unacked"));
    assert!(!prod.stale_translations["es-419"].contains("link.test.fresh"));

    let out_dir = unique_temp_dir("rel_stale_out");
    let _ = fs::remove_dir_all(&out_dir);
    publish(
        &prod,
        Channel::Production,
        None,
        &[Target::Gettext],
        &out_dir,
    )
    .unwrap();
    let es_po = fs::read_to_string(out_dir.join("gettext/link-host/es-419.po")).unwrap();
    assert!(es_po.contains("Fresco"));
    assert!(es_po.contains("New English drift"));
    assert!(es_po.contains("Unacked English source"));
    assert!(!es_po.contains("Viejo texto obsoleto"));
    assert!(!es_po.contains("Texto sin confirmar"));
    let _ = fs::remove_dir_all(&out_dir);

    // status --json reports both in stale and exits 1.
    let mut st_out = Vec::new();
    let mut st_err = Vec::new();
    let st_code = crate::cli::run_status_with(
        &[
            cat_str.clone(),
            "--locale".into(),
            "es-419".into(),
            "--json".into(),
        ],
        &rel_reg,
        &mut st_out,
        &mut st_err,
    );
    assert_eq!(st_code, 1);
    let st_json: serde_json::Value = serde_json::from_slice(&st_out).unwrap();
    assert_eq!(
        st_json["stale"],
        serde_json::json!(["link.test.drift", "link.test.unacked"])
    );
    assert_eq!(st_json["fresh"], serde_json::json!(["link.test.fresh"]));

    // Development without --fallback-stale faults stale; with --fallback-stale falls back to English.
    let dev_strict = LoadedCatalog::load_with_registry_options(
        &cat,
        Channel::Development,
        Some("es-419"),
        rel_reg.clone(),
        false,
    )
    .unwrap_err();
    assert!(
        dev_strict
            .iter()
            .any(|f| f.rule == "stale" && f.message_id == "link.test.drift")
    );
    assert!(
        dev_strict
            .iter()
            .any(|f| f.rule == "stale" && f.message_id == "link.test.unacked")
    );

    let dev_fb = LoadedCatalog::load_with_registry_options(
        &cat,
        Channel::Development,
        Some("es-419"),
        rel_reg.clone(),
        true,
    )
    .unwrap();
    assert!(dev_fb.translations["es-419"].contains_key("link.test.fresh"));
    assert!(dev_fb.stale_translations["es-419"].contains("link.test.drift"));
    assert!(dev_fb.stale_translations["es-419"].contains("link.test.unacked"));

    // Approved unacknowledged row still fails closed with approval-revision on Production.
    let tr_parsed = parse_ftl_resource(
        &fs::read_to_string(cat.join("translations/es-419.ftl")).unwrap(),
        "es-419",
    )
    .unwrap();
    let tr_hash = crate::freshness::compute_source_hash(&tr_parsed.messages["link.test.drift"]);
    let drift_meta_path = cat.join("meta/link.test.drift.json");
    let mut drift_meta: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&drift_meta_path).unwrap()).unwrap();
    let cur_src_hash = drift_meta["source_revision"].as_str().unwrap().to_string();
    drift_meta["approval"] = serde_json::json!({
        "locale": "es-419",
        "source_revision": cur_src_hash,
        "translation_revision": tr_hash
    });
    fs::write(
        &drift_meta_path,
        serde_json::to_string_pretty(&drift_meta).unwrap(),
    )
    .unwrap();
    let app_faults =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, None, rel_reg).unwrap_err();
    assert!(
        app_faults
            .iter()
            .any(|f| f.rule == "approval-revision" && f.message_id == "link.test.drift"),
        "expected approval-revision on unacked approved row, got {app_faults:?}"
    );

    let _ = fs::remove_dir_all(&cat);
}

#[test]
fn test_release_webextension_fallback_my_and_fail_closed_negatives() {
    use crate::target::{Target, publish};

    let cat = init_catalog_shell("rel_webext_my");
    let cat_str = cat.to_str().unwrap().to_string();
    let zero_hash = "0".repeat(64);
    fs::write(
        cat.join("source/en-US.ftl"),
        "browser.ext.name = Extension Name\n",
    )
    .unwrap();
    fs::write(
        cat.join("meta/browser.ext.name.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "description": "extension title",
            "context": "manifest",
            "surfaces": ["browser"],
            "bundles": ["browser"],
            "arguments": [],
            "format_intent": "text",
            "max_length": 45,
            "source_revision": zero_hash,
            "risk": "routine",
            "auto_merge": true,
            "webextension": true
        }))
        .unwrap(),
    )
    .unwrap();
    let burmese = "တိုးချဲ့မှု အမည်";
    fs::write(
        cat.join("translations/de.ftl"),
        "browser.ext.name = Erweiterungsname\n",
    )
    .unwrap();
    fs::write(
        cat.join("translations/zh-Hans.ftl"),
        "browser.ext.name = 扩展名称\n",
    )
    .unwrap();
    fs::write(
        cat.join("translations/my.ftl"),
        format!("browser.ext.name = {burmese}\n"),
    )
    .unwrap();

    let rel_reg = promoted_registry(&["de", "zh-Hans", "my"]);
    enable_catalog_history(&cat);
    lock_and_sync_source_revisions(&cat, &rel_reg);
    for loc in ["de", "zh-Hans", "my"] {
        let mut err = Vec::new();
        assert_eq!(
            crate::cli::run_lock_with(
                &[cat_str.clone(), "--acknowledge".into(), loc.into()],
                &rel_reg,
                &mut err,
            ),
            0
        );
    }

    let loaded =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, None, rel_reg.clone())
            .unwrap();
    let out_dir = unique_temp_dir("rel_webext_my_out");
    let _ = fs::remove_dir_all(&out_dir);
    publish(
        &loaded,
        Channel::Production,
        None,
        &[Target::Webextension, Target::Classic],
        &out_dir,
    )
    .unwrap();

    // Positive siblings emitted; my omitted from _locales and webextension cases, retained in classic.
    assert!(
        out_dir
            .join("webextension/browser/_locales/en_US/messages.json")
            .is_file()
    );
    assert!(
        out_dir
            .join("webextension/browser/_locales/de/messages.json")
            .is_file()
    );
    assert!(
        out_dir
            .join("webextension/browser/_locales/zh_CN/messages.json")
            .is_file()
    );
    assert!(!out_dir.join("webextension/browser/_locales/my").exists());

    let cases_json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(out_dir.join("cases.json")).unwrap()).unwrap();
    let webext_locales: HashSet<&str> = cases_json["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["target"] == "webextension")
        .map(|c| c["locale"].as_str().unwrap())
        .collect();
    assert!(webext_locales.contains("en-US"));
    assert!(webext_locales.contains("de"));
    assert!(webext_locales.contains("zh-Hans"));
    assert!(!webext_locales.contains("my"));

    let classic_js = fs::read_to_string(out_dir.join("classic/browser/api.js")).unwrap();
    let burmese_escaped: String = burmese
        .encode_utf16()
        .map(|u| {
            if u < 0x80 {
                char::from(u as u8).to_string()
            } else {
                format!("\\u{u:04x}")
            }
        })
        .collect();
    assert!(classic_js.contains("\"my\""));
    assert!(
        classic_js.contains(&burmese_escaped) || classic_js.contains(burmese),
        "expected Burmese translation in classic/browser/api.js"
    );
    let _ = fs::remove_dir_all(&out_dir);

    // --locale my alone creates no webextension/ directory.
    let loaded_my =
        LoadedCatalog::load_with_registry(&cat, Channel::Production, Some("my"), rel_reg.clone())
            .unwrap();
    let out_my = unique_temp_dir("rel_webext_my_only");
    let _ = fs::remove_dir_all(&out_my);
    publish(
        &loaded_my,
        Channel::Production,
        Some("my"),
        &[Target::Webextension],
        &out_my,
    )
    .unwrap();
    assert!(!out_my.join("webextension").exists());
    let _ = fs::remove_dir_all(&out_my);

    // Negative controls: omitting webextension_folder fails closed for de, zh-Hans (alias-mapped!),
    // en-US (source), en-x-synth (private-use), and en-GB (test).
    for (tag, channel) in [
        ("de", Channel::Production),
        ("zh-Hans", Channel::Production),
        ("en-US", Channel::Production),
    ] {
        let mut bad_reg = rel_reg.clone();
        bad_reg
            .locales
            .iter_mut()
            .find(|l| l.tag == tag)
            .unwrap()
            .webextension_folder = None;
        let bad_loaded =
            LoadedCatalog::load_with_registry(&cat, channel, Some(tag), bad_reg).unwrap();
        let bad_out = unique_temp_dir(&format!("rel_webext_neg_{tag}"));
        let _ = fs::remove_dir_all(&bad_out);
        let faults = publish(
            &bad_loaded,
            channel,
            Some(tag),
            &[Target::Webextension],
            &bad_out,
        )
        .unwrap_err();
        assert!(
            faults
                .iter()
                .any(|f| f.rule == "webextension-folder" && f.locale == tag),
            "expected webextension-folder for {tag}, got {faults:?}"
        );
        let _ = fs::remove_dir_all(&bad_out);
    }

    for tag in ["en-x-synth", "en-GB"] {
        let entry = rel_reg.locales.iter().find(|l| l.tag == tag).unwrap();
        assert!(entry.webextension_folder.is_none());
        assert!(
            !entry.uses_webextension_fallback(),
            "{tag} must not use webextension fallback"
        );
    }

    let _ = fs::remove_dir_all(&cat);
}

#[test]
fn test_test_tier_and_test_purpose_still_require_translations() {
    let cat = init_catalog_shell("test_tier_strict");
    let zero_hash = "0".repeat(64);
    fs::write(cat.join("source/en-US.ftl"), "push.test.ping = Ping\n").unwrap();
    fs::write(
        cat.join("meta/push.test.ping.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "description": "ping",
            "context": "test",
            "surfaces": ["push"],
            "bundles": ["PushMessages"],
            "arguments": [],
            "format_intent": "text",
            "max_length": 40,
            "source_revision": zero_hash,
            "risk": "routine",
            "auto_merge": true
        }))
        .unwrap(),
    )
    .unwrap();

    let mut reg = LocaleRegistry::embedded().unwrap();
    reg.bundles
        .iter_mut()
        .find(|b| b.id == "PushMessages")
        .unwrap()
        .locales
        .push("en-IN".to_string());
    enable_catalog_history(&cat);
    lock_and_sync_source_revisions(&cat, &reg);

    for tag in ["en-GB", "en-IN"] {
        let faults =
            LoadedCatalog::load_with_registry(&cat, Channel::Development, Some(tag), reg.clone())
                .unwrap_err();
        assert!(
            faults
                .iter()
                .any(|f| f.rule == "missing-translation" && f.locale == tag),
            "expected missing-translation for {tag}, got {faults:?}"
        );
    }

    let _ = fs::remove_dir_all(&cat);
}

#[test]
fn split_lock_publishes_only_complete_generations() {
    use crate::bundle::{ImportLock, export_bundle, import_bundle};
    use crate::freshness::SourceLock;
    let root = unique_temp_dir("split");
    let cat = root.join("cat");
    copy_dir_recursive(&fixture_dir(), &cat);
    let path = cat.join("source-lock.json");
    let original = SourceLock::load_from_file(&path).unwrap();
    let mut next = original.clone();
    next.lock_version = 2;
    let (data, paths) = crate::split_lock::stage(&next, &path).unwrap();
    assert_eq!(SourceLock::load_from_file(&path).unwrap(), original);
    assert_eq!(
        crate::cli::run(vec![
            "i18n-catalog".into(),
            "lock".into(),
            cat.as_os_str().into(),
            "--split".into()
        ]),
        0
    );
    assert_eq!(fs::read(&path).unwrap(), data);
    assert_eq!(SourceLock::load_from_file(&path).unwrap(), next);
    let bundle = root.join("bundle");
    export_bundle(&cat, &bundle).unwrap();
    import_bundle(&bundle, &root.join("good")).unwrap();
    assert_eq!(
        SourceLock::load_from_file(&root.join("good/source-lock.json")).unwrap(),
        next
    );
    let outer = bundle.join("import-lock.json");
    let mut manifest: ImportLock = serde_json::from_slice(&fs::read(&outer).unwrap()).unwrap();
    fs::remove_file(bundle.join(&paths[0])).unwrap();
    manifest.members.retain(|m| m.path != paths[0]);
    manifest.manifest_sha256 =
        crate::hexutil::sha256_hex(&serde_json::to_vec(&manifest.members).unwrap());
    fs::write(
        outer,
        format!("{}\n", serde_json::to_string(&manifest).unwrap()),
    )
    .unwrap();
    assert_eq!(
        import_bundle(&bundle, &root.join("bad")).unwrap_err().rule,
        "import-refused"
    );
    assert!(!root.join("bad").exists());
    let mut staged = next.clone();
    staged
        .messages
        .iter_mut()
        .find_map(|m| m.locales.first_mut())
        .unwrap()
        .protected = "0".repeat(64);
    let (future, _) = crate::split_lock::stage(&staged, &path).unwrap();
    assert_eq!(SourceLock::load_from_file(&path).unwrap(), next);
    crate::publish::atomic_write_file(&path, &future).unwrap();
    assert_eq!(SourceLock::load_from_file(&path).unwrap(), staged);
    let mut index: serde_json::Value = serde_json::from_slice(&data).unwrap();
    let duplicate = index["parts"][0].clone();
    index["parts"].as_array_mut().unwrap().push(duplicate);
    fs::write(&path, index.to_string()).unwrap();
    assert_eq!(
        SourceLock::load_from_file(&path).unwrap_err().rule,
        "lock-syntax"
    );
    fs::write(&path, data).unwrap();
    let part: serde_json::Value =
        serde_json::from_slice(&fs::read(cat.join(&paths[0])).unwrap()).unwrap();
    for mutation in ["locale", "unknown", "duplicate"] {
        let mut damaged = part.clone();
        let mut manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        match mutation {
            "locale" => damaged["locale"] = "it".into(),
            "unknown" => damaged["rows"][0]["id"] = "aaa.foreign".into(),
            _ => {
                let row = damaged["rows"][0].clone();
                damaged["rows"].as_array_mut().unwrap().insert(0, row);
                manifest["acknowledgments"] =
                    (manifest["acknowledgments"].as_u64().unwrap() + 1).into();
            }
        }
        let bytes = serde_json::to_vec(&damaged).unwrap();
        let digest = crate::hexutil::sha256_hex(&bytes);
        fs::write(cat.join(format!("source-lock.d/{digest}.json")), bytes).unwrap();
        manifest["parts"][0]["sha256"] = digest.into();
        assert_eq!(
            crate::split_lock::load(&path, &serde_json::to_vec(&manifest).unwrap())
                .unwrap_err()
                .rule,
            "lock-syntax"
        );
    }
    let mut changed = part;
    changed["rows"][0]["contract"] = "0".repeat(64).into();
    fs::write(cat.join(&paths[0]), changed.to_string()).unwrap();
    assert_eq!(
        SourceLock::load_from_file(&path).unwrap_err().rule,
        "lock-syntax"
    );
    fs::remove_file(cat.join(&paths[0])).unwrap();
    assert_eq!(
        SourceLock::load_from_file(&path).unwrap_err().rule,
        "lock-missing"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn split_lock_refreshes_only_the_reviewed_cell() {
    use crate::freshness::{LocaleAck, SourceLock};
    let cat = build_draft_test_catalog("split_scoped");
    let path = cat.join("source-lock.json");
    fs::write(
        cat.join("translations/es-419.ftl"),
        "link.test.hello = hola\nlink.test.second = abre tu diario\n",
    )
    .unwrap();
    let mut expected = SourceLock::load_from_file(&path).unwrap();
    expected.lock_version = 2;
    for m in &mut expected.messages {
        if matches!(m.id.as_str(), "link.test.hello" | "link.test.second") {
            for tag in ["de", "es-419"] {
                m.locales.push(LocaleAck {
                    locale: tag.into(),
                    source: "0".repeat(64),
                    contract: "1".repeat(64),
                    protected: "2".repeat(64),
                });
            }
        }
    }
    expected.save_to_file(&path).unwrap();
    let lock = |args: &[&str]| {
        let mut argv = vec!["i18n-catalog".into(), "lock".into(), cat.as_os_str().into()];
        argv.extend(args.iter().map(std::ffi::OsString::from));
        crate::cli::run(argv)
    };
    assert_eq!(lock(&[]), 0);
    assert_eq!(SourceLock::load_from_file(&path).unwrap(), expected);
    assert_eq!(
        lock(&["--acknowledge", "es-419", "--id", "link.test.hello"]),
        0
    );
    let m = expected
        .messages
        .iter_mut()
        .find(|m| m.id == "link.test.hello")
        .unwrap();
    m.locales[1] = LocaleAck {
        locale: "es-419".into(),
        source: m.source.clone(),
        contract: m.contract.clone(),
        protected: m.protected.clone(),
    };
    assert_eq!(SourceLock::load_from_file(&path).unwrap(), expected);
    fs::remove_file(&path).unwrap();
    assert_ne!(lock(&[]), 0);
    assert!(!path.exists());
    fs::remove_dir_all(cat).unwrap();
}
