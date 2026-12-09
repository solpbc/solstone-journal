// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(test)]
#[allow(clippy::module_inception)]
mod tests {
    use crate::catalog::LoadedCatalog;
    use crate::locale::LocaleRegistry;
    use crate::target::cases::TestCase;
    use crate::target::model::{Target, enum_variant_resource_key};
    use crate::target::publish::publish;
    use crate::target::readers::{
        read_android_xml, read_gettext_po, read_webextension_json, read_xcstrings,
    };
    use crate::vocab::Channel;
    use std::fs;
    use std::path::Path;
    use std::path::PathBuf;
    #[cfg(feature = "full-tests")]
    use std::process::Command;

    struct TestDirectory {
        root: PathBuf,
        output: PathBuf,
    }
    impl TestDirectory {
        fn new(label: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            loop {
                let root = std::env::temp_dir().join(format!(
                    "i18n-target-test-{}-{}-{}",
                    std::process::id(),
                    label,
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&root) {
                    Ok(()) => {
                        let output = root.join("output");
                        return Self { root, output };
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("create owned test directory: {e}"),
                }
            }
        }
        fn path(&self) -> &Path {
            &self.output
        }
    }
    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[cfg(feature = "full-tests")]
    fn find_fluent_bundle_rlib() -> Option<PathBuf> {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe()
            && let Some(parent) = exe.parent()
        {
            candidates.push(parent.to_path_buf());
        }
        if let Some(target_dir) = std::env::var_os("CARGO_TARGET_DIR")
            && !target_dir.is_empty()
        {
            candidates.push(PathBuf::from(target_dir).join("debug/deps"));
        }
        candidates.push(manifest_dir.join("target/debug/deps"));
        candidates.push(
            manifest_dir
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .join("target/debug/deps"),
        );
        for dir in &candidates {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("libfluent_bundle-") && name.ends_with(".rlib") {
                        return Some(entry.path());
                    }
                }
            }
        }
        None
    }

    #[cfg(feature = "full-tests")]
    fn build_combo_bundle(catalog: &LoadedCatalog) -> crate::target::model::TargetBundle {
        let mut msg_map = std::collections::HashMap::new();
        msg_map.insert(
            "en-x-synth".to_string(),
            crate::admit::ParsedMessage {
                id: "synth.test.combo".to_string(),
                branches: vec![
                    crate::model::Branch {
                        key: Some("box".to_string()),
                        default: true,
                        pattern: vec![
                            crate::model::PatternElement {
                                kind: crate::model::ElementKind::Text,
                                value: "box ".to_string(),
                            },
                            crate::model::PatternElement {
                                kind: crate::model::ElementKind::Arg,
                                value: "name".to_string(),
                            },
                        ],
                    },
                    crate::model::Branch {
                        key: Some("bag".to_string()),
                        default: false,
                        pattern: vec![
                            crate::model::PatternElement {
                                kind: crate::model::ElementKind::Text,
                                value: "bag ".to_string(),
                            },
                            crate::model::PatternElement {
                                kind: crate::model::ElementKind::Arg,
                                value: "name".to_string(),
                            },
                        ],
                    },
                ],
                selector_var: Some("kind".to_string()),
            },
        );

        let combo_msg = crate::target::model::TargetMessage {
            id: "synth.test.combo".to_string(),
            resource_key: "mcombo".to_string(),
            meta: crate::metadata::MessageMetadata {
                description: "Combo test".to_string(),
                context: "Test".to_string(),
                surfaces: vec!["test".to_string()],
                bundles: vec!["combo-app".to_string()],
                arguments: vec![
                    crate::model::ArgumentSpec {
                        name: "kind".to_string(),
                        arg_type: crate::vocab::ScalarType::String,
                        numeric_style: None,
                        min: None,
                        max: None,
                    },
                    crate::model::ArgumentSpec {
                        name: "name".to_string(),
                        arg_type: crate::vocab::ScalarType::String,
                        numeric_style: None,
                        min: None,
                        max: None,
                    },
                ],
                format_intent: crate::vocab::FormatIntent::Enum,
                selector: Some(crate::model::SelectorSpec {
                    name: "kind".to_string(),
                    selector_type: "enum".to_string(),
                    enum_values: vec!["box".to_string(), "bag".to_string()],
                    enum_default: Some("box".to_string()),
                }),
                protected_slots: vec![],
                source_revision: "".to_string(),
                max_length: 100,
                risk: crate::vocab::Risk::Routine,
                auto_merge: false,
                approval: None,
                webextension: false,
            },
            translations: msg_map,
        };

        let loc_entry = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en-x-synth")
            .unwrap()
            .clone();

        crate::target::model::TargetBundle {
            id: "combo-app".to_string(),
            locales: vec![loc_entry],
            messages: vec![combo_msg],
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn test_rust_generated_api_compilation_and_execution() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_rust_api_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            out_dir,
        )
        .unwrap();

        // Also generate combo bundle to test enum kind followed by string name
        let combo_bundle = build_combo_bundle(&catalog);
        crate::target::rust::generate_rust_target(&combo_bundle, out_dir).unwrap();

        let rlib = find_fluent_bundle_rlib().expect("fluent_bundle rlib must exist in deps");
        let bundle_dir = out_dir.join("rust/target-operator");

        let runner_src = r#"
mod api;
use api::*;

fn main() {
    // 1. Reversed args
    let r1 = render_dotted("en-x-synth", "synth.notes.span", &[("count", Value::Cardinal(10000))]).unwrap();
    assert_eq!(r1, "tr span other \u{2068}10000\u{2069}");

    // 2. Boolean
    let r2 = render_dotted("en-x-synth", "synth.notes.gate", &[("open", Value::Boolean(true))]).unwrap();
    assert_eq!(r2, "tr gate \u{2068}true\u{2069}");

    // 3. Enum kind selects on kind
    let r3 = render_dotted("en-x-synth", "synth.notes.choice", &[("kind", Value::String("bag"))]).unwrap();
    assert_eq!(r3, "kind-bag");

    // 4. MessageId
    let r4 = render("en-x-synth", MessageId::m73796e74682e6e6f7465732e6c6162656c, &[("name", Value::String("Alice"))]).unwrap();
    assert_eq!(r4, "tr label \u{2068}Alice\u{2069}");

    // Byte-preserving adoption disables added isolation without stripping
    // isolation characters deliberately supplied inside an argument.
    let plain = render_dotted_with_options("en-x-synth", "synth.notes.label", &[("name", Value::String("\u{2068}Alice\u{2069}"))], false).unwrap();
    assert_eq!(plain, "tr label \u{2068}Alice\u{2069}");

    // 5. Unknown dotted id
    let err_dotted = render_dotted("en-x-synth", "unknown.dotted.id", &[]).unwrap_err();
    assert_eq!(err_dotted, RenderError::UnknownMessage);

    // 6. Wrong type
    let err_type = render_dotted("en-x-synth", "synth.notes.label", &[("name", Value::Integer(42))]).unwrap_err();
    assert_eq!(err_type, RenderError::InvalidArgumentType("name".to_string()));

    // 7. Out of range
    let err_range = render_dotted("en-x-synth", "synth.notes.group", &[("n", Value::Integer(9999999999999999))]).unwrap_err();
    assert_eq!(err_range, RenderError::OutOfRange("n".to_string()));

    // 8. Global bounds when min/max are absent
    let ok_bound = render_dotted("en-x-synth", "synth.notes.wide", &[("n", Value::Integer(9007199254740991))]).unwrap();
    assert!(ok_bound.contains("9007199254740991"));
    let err_bound = render_dotted("en-x-synth", "synth.notes.wide", &[("n", Value::Integer(9007199254740992))]).unwrap_err();
    assert_eq!(err_bound, RenderError::OutOfRange("n".to_string()));

    // 9. {x} isolated by U+2068 and U+2069
    assert!(r1.contains('\u{2068}'));
    assert!(r1.contains('\u{2069}'));
}
"#;

        let runner_rs = bundle_dir.join("main.rs");
        fs::write(&runner_rs, runner_src.as_bytes()).unwrap();

        let bin_path = bundle_dir.join("test_bin");
        let deps_dir = rlib.parent().unwrap();
        let compile_status = Command::new("rustc")
            .arg("--edition=2024")
            .arg("-D")
            .arg("warnings")
            .arg("-L")
            .arg(deps_dir)
            .arg("--extern")
            .arg(format!("fluent_bundle={}", rlib.display()))
            .arg("-o")
            .arg(&bin_path)
            .arg(&runner_rs)
            .status()
            .expect("Failed to invoke rustc");
        assert!(compile_status.success(), "rustc compilation failed");

        let run_status = Command::new(&bin_path)
            .status()
            .expect("Failed to execute test binary");
        assert!(run_status.success(), "test binary execution failed");

        // Compile and run combo bundle test
        let combo_dir = out_dir.join("rust/combo-app");
        let combo_runner_src = r#"
mod api;
use api::*;

fn main() {
    // Enum kind followed by string name (selects on kind)
    let r1 = render_dotted("en-x-synth", "synth.test.combo", &[("kind", Value::String("bag")), ("name", Value::String("Alice"))]).unwrap();
    assert_eq!(r1, "bag \u{2068}Alice\u{2069}");

    // Reversed args: string name followed by enum kind
    let r2 = render_dotted("en-x-synth", "synth.test.combo", &[("name", Value::String("Alice")), ("kind", Value::String("bag"))]).unwrap();
    assert_eq!(r2, "bag \u{2068}Alice\u{2069}");
}
"#;
        let combo_runner_rs = combo_dir.join("main.rs");
        fs::write(&combo_runner_rs, combo_runner_src.as_bytes()).unwrap();
        let combo_bin_path = combo_dir.join("test_bin");
        let compile_combo = Command::new("rustc")
            .arg("--edition=2024")
            .arg("-D")
            .arg("warnings")
            .arg("-L")
            .arg(deps_dir)
            .arg("--extern")
            .arg(format!("fluent_bundle={}", rlib.display()))
            .arg("-o")
            .arg(&combo_bin_path)
            .arg(&combo_runner_rs)
            .status()
            .expect("Failed to invoke rustc for combo");
        assert!(
            compile_combo.success(),
            "rustc compilation failed for combo"
        );

        let run_combo = Command::new(&combo_bin_path)
            .status()
            .expect("Failed to execute combo test binary");
        assert!(run_combo.success(), "combo test binary execution failed");

        let _ = fs::remove_dir_all(out_dir);
    }

    #[test]
    fn test_variant_keys_not_history() {
        let parent = "mchoice";
        let k_box_cap = enum_variant_resource_key(parent, "Box");
        let k_box_low = enum_variant_resource_key(parent, "box");
        let k_in_bag_hyphen = enum_variant_resource_key(parent, "in-bag");
        let k_in_bag_under = enum_variant_resource_key(parent, "in_bag");

        let mut set = std::collections::HashSet::new();
        set.insert(k_box_cap.clone());
        set.insert(k_box_low.clone());
        set.insert(k_in_bag_hyphen.clone());
        set.insert(k_in_bag_under.clone());
        assert_eq!(set.len(), 4, "Four variant keys must be distinct");

        let history_content = fs::read_to_string("fixtures/targets/history.json").unwrap();
        assert!(!history_content.contains(&k_box_cap));
        assert!(!history_content.contains(&k_box_low));
        assert!(!history_content.contains(&k_in_bag_hyphen));
        assert!(!history_content.contains(&k_in_bag_under));
    }

    #[test]
    fn test_direct_fluent_bundle_read() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_fluent_read_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            out_dir,
        )
        .unwrap();

        let ftl_path = out_dir.join("rust/target-operator/en-x-synth.ftl");
        let content = fs::read_to_string(&ftl_path).unwrap();
        let res = fluent_bundle::FluentResource::try_new(content).expect("FTL must parse");
        let lang = "en".parse().unwrap();
        let mut bundle = fluent_bundle::FluentBundle::new(vec![lang]);
        bundle
            .add_resource(res)
            .expect("Resource must add to bundle");

        let msg = bundle
            .get_message("m73796e74682e6e6f7465732e616e63686f72")
            .expect("anchor msg");
        let pattern = msg.value().expect("msg value");
        let mut errs = vec![];
        let val = bundle.format_pattern(pattern, None, &mut errs);
        assert!(errs.is_empty());
        assert_eq!(val, "tr-synth-anchor");

        let _ = fs::remove_dir_all(out_dir);
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn test_rust_local_collision_control() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_rust_local_collision_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);

        let branches = vec![
            crate::model::Branch {
                key: Some("Box".to_string()),
                default: true,
                pattern: vec![
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Text,
                        value: "Box branch ".to_string(),
                    },
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Arg,
                        value: "a_b".to_string(),
                    },
                ],
            },
            crate::model::Branch {
                key: Some("box".to_string()),
                default: false,
                pattern: vec![
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Text,
                        value: "box branch ".to_string(),
                    },
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Arg,
                        value: "a_b".to_string(),
                    },
                ],
            },
            crate::model::Branch {
                key: Some("in-bag".to_string()),
                default: false,
                pattern: vec![
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Text,
                        value: "in-bag branch ".to_string(),
                    },
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Arg,
                        value: "a_b".to_string(),
                    },
                ],
            },
            crate::model::Branch {
                key: Some("in_bag".to_string()),
                default: false,
                pattern: vec![
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Text,
                        value: "in_bag branch ".to_string(),
                    },
                    crate::model::PatternElement {
                        kind: crate::model::ElementKind::Arg,
                        value: "a_b".to_string(),
                    },
                ],
            },
        ];

        let mut translations = std::collections::HashMap::new();
        translations.insert(
            "en-x-synth".to_string(),
            crate::admit::ParsedMessage {
                id: "synth.test.shadow".to_string(),
                branches,
                selector_var: Some("a-b".to_string()),
            },
        );

        let message = crate::target::model::TargetMessage {
            id: "synth.test.shadow".to_string(),
            resource_key: "mshadow".to_string(),
            meta: crate::metadata::MessageMetadata {
                description: "Shadow control".to_string(),
                context: "Test".to_string(),
                surfaces: vec!["test".to_string()],
                bundles: vec!["shadow-app".to_string()],
                arguments: vec![
                    crate::model::ArgumentSpec {
                        name: "a-b".to_string(),
                        arg_type: crate::vocab::ScalarType::String,
                        numeric_style: None,
                        min: None,
                        max: None,
                    },
                    crate::model::ArgumentSpec {
                        name: "a_b".to_string(),
                        arg_type: crate::vocab::ScalarType::String,
                        numeric_style: None,
                        min: None,
                        max: None,
                    },
                ],
                format_intent: crate::vocab::FormatIntent::Enum,
                selector: Some(crate::model::SelectorSpec {
                    name: "a-b".to_string(),
                    selector_type: "enum".to_string(),
                    enum_values: vec![
                        "Box".to_string(),
                        "box".to_string(),
                        "in-bag".to_string(),
                        "in_bag".to_string(),
                    ],
                    enum_default: Some("Box".to_string()),
                }),
                protected_slots: vec![],
                source_revision: "".to_string(),
                max_length: 100,
                risk: crate::vocab::Risk::Routine,
                auto_merge: false,
                approval: None,
                webextension: false,
            },
            translations,
        };

        let loc_entry = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en-x-synth")
            .unwrap()
            .clone();

        let bundle = crate::target::model::TargetBundle {
            id: "shadow-app".to_string(),
            locales: vec![loc_entry],
            messages: vec![message],
        };

        // Assert 4 _v{hex} ids in generated FTL and absent from history.json
        let ftl = crate::target::ftl::generate_bundle_ftl(&bundle, "en-x-synth").unwrap();
        let history_str = fs::read_to_string("fixtures/targets/history.json").unwrap();
        let k_box_cap = enum_variant_resource_key("mshadow", "Box");
        let k_box_low = enum_variant_resource_key("mshadow", "box");
        let k_in_bag_dash = enum_variant_resource_key("mshadow", "in-bag");
        let k_in_bag_under = enum_variant_resource_key("mshadow", "in_bag");

        for key in [&k_box_cap, &k_box_low, &k_in_bag_dash, &k_in_bag_under] {
            assert!(
                ftl.contains(key),
                "Generated FTL must contain variant key {}",
                key
            );
            assert!(
                !history_str.contains(key),
                "history.json must not contain variant key {}",
                key
            );
        }

        // Generate Rust API and compile with rustc
        crate::target::rust::generate_rust_target(&bundle, out_dir).unwrap();
        let app_dir = out_dir.join("rust/shadow-app");
        let rlib = find_fluent_bundle_rlib().expect("fluent_bundle rlib must exist in deps");

        let runner_src = r#"
mod api;
use api::*;

fn main() {
    let rendered = render_dotted("en-x-synth", "synth.test.shadow", &[("a-b", Value::String("box")), ("a_b", Value::String("kept"))]).unwrap();
    assert!(rendered.contains("box branch"), "Expected 'box branch', got: {}", rendered);
    assert!(rendered.contains("kept"), "Expected 'kept', got: {}", rendered);
    assert!(!rendered.contains("Box branch"), "Must not select default 'Box branch'");
}
"#;
        let runner_rs = app_dir.join("main.rs");
        fs::write(&runner_rs, runner_src.as_bytes()).unwrap();

        let bin_path = app_dir.join("test_bin");
        let deps_dir = rlib.parent().unwrap();
        let compile_status = Command::new("rustc")
            .arg("--edition=2024")
            .arg("-D")
            .arg("warnings")
            .arg("-L")
            .arg(deps_dir)
            .arg("--extern")
            .arg(format!("fluent_bundle={}", rlib.display()))
            .arg("-o")
            .arg(&bin_path)
            .arg(&runner_rs)
            .status()
            .expect("Failed to invoke rustc");
        assert!(
            compile_status.success(),
            "rustc compilation failed for shadow control"
        );

        let run_status = Command::new(&bin_path)
            .status()
            .expect("Failed to execute shadow control binary");
        assert!(run_status.success(), "shadow control test execution failed");

        let _ = fs::remove_dir_all(out_dir);
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn test_node_api_mjs() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_node_api_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Esm],
            out_dir,
        )
        .unwrap();

        // Verify private-use tag with locale-formatted faults locale-formatted at generate time
        let loc_synth = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en-x-synth")
            .unwrap()
            .clone();

        let formatted_bundle_private = crate::target::model::TargetBundle {
            id: "target-formatted-private".to_string(),
            locales: vec![loc_synth],
            messages: vec![crate::target::model::TargetMessage {
                id: "synth.test.formatted".to_string(),
                resource_key: "mformatted".to_string(),
                meta: crate::metadata::MessageMetadata {
                    description: "Formatted test".to_string(),
                    context: "Test".to_string(),
                    surfaces: vec!["test".to_string()],
                    bundles: vec!["target-formatted-private".to_string()],
                    arguments: vec![crate::model::ArgumentSpec {
                        name: "n".to_string(),
                        arg_type: crate::vocab::ScalarType::Integer,
                        numeric_style: Some(crate::vocab::NumericStyle::LocaleFormatted),
                        min: None,
                        max: None,
                    }],
                    format_intent: crate::vocab::FormatIntent::Text,
                    selector: None,
                    protected_slots: vec![],
                    source_revision: "".to_string(),
                    max_length: 100,
                    risk: crate::vocab::Risk::Routine,
                    auto_merge: false,
                    approval: None,
                    webextension: false,
                },
                translations: {
                    let mut map = std::collections::HashMap::new();
                    map.insert(
                        "en-x-synth".to_string(),
                        crate::admit::ParsedMessage {
                            id: "synth.test.formatted".to_string(),
                            branches: vec![crate::model::Branch {
                                key: None,
                                default: true,
                                pattern: vec![
                                    crate::model::PatternElement {
                                        kind: crate::model::ElementKind::Text,
                                        value: "formatted ".to_string(),
                                    },
                                    crate::model::PatternElement {
                                        kind: crate::model::ElementKind::Arg,
                                        value: "n".to_string(),
                                    },
                                ],
                            }],
                            selector_var: None,
                        },
                    );
                    map
                },
            }],
        };

        let esm_private_err = crate::target::esm::generate_esm_target(
            &formatted_bundle_private,
            out_dir,
            Path::new("vendor/fluent-js"),
        )
        .unwrap_err();
        assert!(
            esm_private_err
                .iter()
                .any(|f| f.rule == "locale-formatted" && f.locale == "en-x-synth")
        );
        assert!(!out_dir.join("esm/target-formatted-private").exists());

        // Construct standard formatting bundle with en-IN and en
        let loc_en_in = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en-IN")
            .unwrap()
            .clone();
        let loc_en = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en")
            .unwrap()
            .clone();

        let formatted_bundle = crate::target::model::TargetBundle {
            id: "target-formatted".to_string(),
            locales: vec![loc_en_in, loc_en],
            messages: vec![crate::target::model::TargetMessage {
                id: "synth.test.formatted".to_string(),
                resource_key: "mformatted".to_string(),
                meta: crate::metadata::MessageMetadata {
                    description: "Formatted test".to_string(),
                    context: "Test".to_string(),
                    surfaces: vec!["test".to_string()],
                    bundles: vec!["target-formatted".to_string()],
                    arguments: vec![crate::model::ArgumentSpec {
                        name: "n".to_string(),
                        arg_type: crate::vocab::ScalarType::Integer,
                        numeric_style: Some(crate::vocab::NumericStyle::LocaleFormatted),
                        min: None,
                        max: None,
                    }],
                    format_intent: crate::vocab::FormatIntent::Text,
                    selector: None,
                    protected_slots: vec![],
                    source_revision: "".to_string(),
                    max_length: 100,
                    risk: crate::vocab::Risk::Routine,
                    auto_merge: false,
                    approval: None,
                    webextension: false,
                },
                translations: {
                    let mut map = std::collections::HashMap::new();
                    let parsed = crate::admit::ParsedMessage {
                        id: "synth.test.formatted".to_string(),
                        branches: vec![crate::model::Branch {
                            key: None,
                            default: true,
                            pattern: vec![
                                crate::model::PatternElement {
                                    kind: crate::model::ElementKind::Text,
                                    value: "formatted ".to_string(),
                                },
                                crate::model::PatternElement {
                                    kind: crate::model::ElementKind::Arg,
                                    value: "n".to_string(),
                                },
                            ],
                        }],
                        selector_var: None,
                    };
                    map.insert("en-IN".to_string(), parsed.clone());
                    map.insert("en".to_string(), parsed);
                    map
                },
            }],
        };

        // Assert generate_rust_target returns locale-formatted
        let rust_err =
            crate::target::rust::generate_rust_target(&formatted_bundle, out_dir).unwrap_err();
        assert!(
            rust_err
                .iter()
                .any(|f| f.rule == "locale-formatted" && f.message_id == "synth.test.formatted")
        );
        assert!(!out_dir.join("rust/target-formatted").exists());

        crate::target::esm::generate_esm_target(
            &formatted_bundle,
            out_dir,
            Path::new("vendor/fluent-js"),
        )
        .unwrap();

        // Vendoring must preserve source and license bytes, including reference URLs.
        let vendor_source = Path::new("vendor/fluent-js");
        let vendor_output = out_dir.join("esm/vendor/fluent-bundle");
        assert!(vendor_output.is_dir());
        for entry in fs::read_dir(vendor_source).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                assert_eq!(
                    fs::read(entry.path()).unwrap(),
                    fs::read(vendor_output.join(entry.file_name())).unwrap()
                );
            }
        }

        // Check generated api.mjs contains no node: import and no useIsolating: false
        let api_files = [
            out_dir.join("esm/target-operator/api.mjs"),
            out_dir.join("esm/target-plural/api.mjs"),
            out_dir.join("esm/target-formatted/api.mjs"),
        ];
        for f in &api_files {
            let code = fs::read_to_string(f).unwrap();
            assert!(!code.contains("node:"), "File {:?} contains node:", f);
            assert!(
                !code.contains("useIsolating: false"),
                "File {:?} contains useIsolating: false",
                f
            );
        }

        let script_path = out_dir.join("test_runner.mjs");
        let script_code = r#"
import { render as renderOp } from "./esm/target-operator/api.mjs";
import { render as renderPlural } from "./esm/target-plural/api.mjs";
import { render as renderFormatted } from "./esm/target-formatted/api.mjs";
import { CATALOGS } from "./esm/target-plural/catalogs.mjs";
import { FluentBundle, FluentResource } from "./esm/vendor/fluent-bundle/index.js";
import assert from "node:assert";

// 1. Reversed name renders with U+2068 and U+2069 around the value
const r1 = renderOp("en-x-synth", "synth.notes.label", [["name", "Alice"]]);
assert.strictEqual(r1, "tr label \u2068Alice\u2069");

// 2. Ungrouped 10000 contains the digits 10000 and no grouping character
const rGroup = renderOp("en-x-synth", "synth.notes.group", [["n", 10000]]);
assert(rGroup.includes("10000"), "Ungrouped 10000 must contain 10000");
assert(!rGroup.includes(","), "Ungrouped 10000 must have no grouping comma");
assert(!rGroup.includes("."), "Ungrouped 10000 must have no grouping dot");

// 3. A constructed locale-formatted integer 10000000 in en-IN and en
const rIn = renderFormatted("en-IN", "synth.test.formatted", [["n", 10000000]]);
assert(rIn.includes("1,00,00,000"), `en-IN must format 10000000 as 1,00,00,000, got ${rIn}`);

const rEn = renderFormatted("en", "synth.test.formatted", [["n", 10000000]]);
assert(rEn.includes("10,000,000"), `en must format 10000000 as 10,000,000, got ${rEn}`);

// 4. Arabic count 3 on synth.notes.forms contains tr-other (omitted few falls through to that locale's other)
const rAr3 = renderPlural("ar", "synth.notes.forms", [["count", 3]]);
assert(rAr3.includes("tr-other"), "Arabic count 3 should fall through to tr-other");

// 5. This shared Arabic fixture declares -100..100. Check the endpoints
// against the real Fluent reader and refuse values outside that contract.
const rArMin = renderPlural("ar", "synth.notes.forms", [["count", -100]]);
assert(rArMin.includes("-100"), "Arabic lower bound must preserve signed digits");
for (const count of [-2147483648, -101, 101, 2147483647]) {
    assert.throws(() => renderPlural("ar", "synth.notes.forms", [["count", count]]));
}

const directResource = new FluentResource(CATALOGS["ar"]);
const directBundle = new FluentBundle("ar");
directBundle.addResource(directResource);
const directMsg = directBundle.getMessage("m73796e74682e6e6f7465732e666f726d73");
const directVal = directBundle.formatPattern(directMsg.value, { count: -100, i18nCategory: "other" });
assert.strictEqual(rArMin, directVal, "Arabic endpoint render must match direct FluentBundle.formatPattern");

// 6. Unmatched enum unknown selects kind-box
const rDef = renderOp("en-x-synth", "synth.notes.choice", [["kind", "unknown"]]);
assert.strictEqual(rDef, "kind-box");

// 7. 1.5 for an integer throws
assert.throws(() => {
    renderOp("en-x-synth", "synth.notes.group", [["n", 1.5]]);
});

// Also assert NaN, Infinity, and out-of-range bounds throw
assert.throws(() => {
    renderOp("en-x-synth", "synth.notes.group", [["n", NaN]]);
});
assert.throws(() => {
    renderOp("en-x-synth", "synth.notes.group", [["n", Infinity]]);
});

// 8. Generated api.mjs contains no node: import and no useIsolating: false (verified above)
"#;
        fs::write(&script_path, script_code.as_bytes()).unwrap();

        let status = Command::new("node")
            .arg(&script_path)
            .status()
            .expect("Failed to invoke node");
        assert!(status.success(), "Node test runner failed");

        let _ = fs::remove_dir_all(out_dir);
    }

    #[test]
    fn test_own_readers_and_webextension() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_own_readers_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);
        let all_targets = [
            Target::Rust,
            Target::Esm,
            Target::Apple,
            Target::Android,
            Target::Webextension,
            Target::Gettext,
        ];
        publish(&catalog, Channel::Development, None, &all_targets, out_dir).unwrap();

        let cases_path = out_dir.join("cases.json");
        let cases_str = fs::read_to_string(&cases_path).unwrap();
        let cases_json: serde_json::Value = serde_json::from_str(&cases_str).unwrap();
        let cases_arr = cases_json["cases"].as_array().unwrap();

        let apple_dir = out_dir.join("apple");
        let android_dir = out_dir.join("android");
        let webext_dir = out_dir.join("webextension");
        let gettext_dir = out_dir.join("gettext");

        for c in cases_arr {
            let case = TestCase {
                target: c["target"].as_str().unwrap().to_string(),
                bundle: c["bundle"].as_str().unwrap().to_string(),
                locale: c["locale"].as_str().unwrap().to_string(),
                folder: c["folder"].as_str().map(|s| s.to_string()),
                message_id: c["message_id"].as_str().unwrap().to_string(),
                resource_key: c["resource_key"].as_str().unwrap().to_string(),
                adapter_call: c["own_reader_call"].as_str().unwrap().to_string(),
                inputs: c["inputs"].as_object().unwrap().clone(),
                expected: c["logical_expected"].as_str().unwrap().to_string(),
                expected_exact: c["expected"].is_string(),
                call_contract: c["call_contract"].clone(),
                own_reader: c["own_reader"].as_str().unwrap().to_string(),
                platform_reader: c["platform_reader"].as_str().unwrap().to_string(),
                cardinal: c["cardinal"].as_str().map(|s| s.to_string()),
            };

            assert_eq!(case.platform_reader, "pending");

            match case.target.as_str() {
                "apple" => {
                    let actual = read_xcstrings(&apple_dir, &case).unwrap();
                    assert_eq!(
                        actual, case.expected,
                        "Failed apple case: {:?}",
                        case.adapter_call
                    );
                }
                "android" => {
                    let actual = read_android_xml(&android_dir, &case).unwrap();
                    assert_eq!(
                        actual, case.expected,
                        "Failed android case: {:?}",
                        case.adapter_call
                    );
                }
                "webextension" => {
                    assert_eq!(case.folder.as_deref(), Some("en"));
                    if case.message_id == "synth.notes.chrome" {
                        assert!(case.adapter_call.contains("getManifest"));
                        assert!(case.adapter_call.contains("__MSG_"));
                    }
                    let actual = read_webextension_json(&webext_dir, &case).unwrap();
                    assert_eq!(
                        actual, case.expected,
                        "Failed webextension case: {:?}",
                        case.adapter_call
                    );
                }
                "gettext" => {
                    let actual = read_gettext_po(&gettext_dir, &case).unwrap();
                    assert_eq!(
                        actual, case.expected,
                        "Failed gettext case: {:?}",
                        case.adapter_call
                    );
                }
                _ => {}
            }
        }

        // WebExtension inspection:
        let messages_json_path =
            out_dir.join("webextension/target-chrome/_locales/en/messages.json");
        let msg_content = fs::read_to_string(&messages_json_path).unwrap();
        let msg_obj: serde_json::Value = serde_json::from_str(&msg_content).unwrap();
        let chrome_entry = &msg_obj["m73796e74682e6e6f7465732e6368726f6d65"];
        let raw_message = chrome_entry["message"].as_str().unwrap();
        assert_eq!(raw_message, "$SAFE$");
        let ph_content = chrome_entry["placeholders"]["safe"]["content"]
            .as_str()
            .unwrap();
        assert_eq!(ph_content, "Chrome literal %n and %1$s slot $NAME$");
        assert!(ph_content.contains("$NAME$"));
        assert!(ph_content.contains("%1$s"));
        assert!(ph_content.contains("%n"));
        assert!(!ph_content.contains("$$"));

        // Android qualifiers inspection:
        assert!(
            out_dir
                .join("android/target-operator/values-en-rXA/strings.xml")
                .exists()
        );
        assert!(
            out_dir
                .join("android/target-operator/values-en-rXB/strings.xml")
                .exists()
        );
        assert!(
            out_dir
                .join("android/target-operator/values-en/strings.xml")
                .exists()
        );
        assert!(
            out_dir
                .join("android/target-operator/values/strings.xml")
                .exists()
        );
        assert!(
            out_dir
                .join("android/target-plural/values-ar/strings.xml")
                .exists()
        );

        for entry in fs::read_dir(out_dir.join("android/target-operator"))
            .unwrap()
            .flatten()
        {
            let name = entry.file_name().to_string_lossy().to_string();
            assert!(
                !name.contains("b+"),
                "Private-use fixtures must keep their explicit native projections: {}",
                name
            );
        }

        // Lone % storage inspection:
        let po_content =
            fs::read_to_string(out_dir.join("gettext/target-operator/en-x-synth.po")).unwrap();
        assert!(po_content.contains("msgctxt \"synth.notes.percent\""));
        assert!(po_content.contains("msgstr \"%%\""));
        assert!(!po_content.contains("msgstr \"%\"\n"));

        let xcstrings_content =
            fs::read_to_string(out_dir.join("apple/target-operator.xcstrings")).unwrap();
        let xc_json: serde_json::Value = serde_json::from_str(&xcstrings_content).unwrap();
        let percent_res_key = crate::history::compute_resource_key("synth.notes.percent");
        assert_eq!(
            xc_json["strings"][&percent_res_key]["localizations"]["en-x-synth"]["stringUnit"]["value"],
            "%%"
        );

        let android_xml_content =
            fs::read_to_string(out_dir.join("android/target-operator/values-en-rXA/strings.xml"))
                .unwrap();
        assert!(android_xml_content.contains(&format!(
            "<string name=\"{}\">\"%%\"</string>",
            percent_res_key
        )));
        assert!(
            !android_xml_content
                .contains(&format!("<string name=\"{}\">%</string>", percent_res_key))
        );

        // Backslash escaping inspection:
        let shell_res_key = crate::history::compute_resource_key("synth.notes.shell");
        let shell_xml_line = android_xml_content
            .lines()
            .find(|l| l.contains(&format!("<string name=\"{}\">", shell_res_key)))
            .expect("synth.notes.shell string in android XML");
        assert!(
            shell_xml_line.contains(r"\\"),
            "Published shell string XML must store backslash doubled"
        );
        assert!(
            !shell_xml_line.contains(r" \ "),
            "Published shell string XML must not contain single raw backslash"
        );

        let shell_case = cases_arr
            .iter()
            .find(|c| c["target"] == "android" && c["message_id"] == "synth.notes.shell")
            .expect("synth.notes.shell android case");
        let shell_exp = shell_case["expected"].as_str().unwrap();
        assert!(
            shell_exp.contains(r" \ "),
            "Own-reader expected string must contain one literal backslash"
        );
        assert!(
            !shell_exp.contains(r" \\ "),
            "Own-reader expected string must not contain doubled backslash"
        );

        let _ = fs::remove_dir_all(out_dir);
    }

    #[test]
    fn test_anchors() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_anchors_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            out_dir,
        )
        .unwrap();

        let cases_path = out_dir.join("cases.json");
        let cases_str = fs::read_to_string(&cases_path).unwrap();
        let cases_json: serde_json::Value = serde_json::from_str(&cases_str).unwrap();
        let cases_arr = cases_json["cases"].as_array().unwrap();

        let mut found_percent = false;
        let mut found_10000 = false;
        let mut found_min_i32 = false;
        let mut found_ar_3_tr_other = false;
        let mut found_kind_box = false;
        let mut found_shell_slots = false;

        for c in cases_arr {
            let msg_id = c["message_id"].as_str().unwrap();
            let exp = c["expected"].as_str().unwrap();
            let loc = c["locale"].as_str().unwrap();

            if msg_id == "synth.notes.percent" && exp == "%" {
                found_percent = true;
            }
            if msg_id == "synth.notes.group" && exp == "tr group \u{2068}10000\u{2069}" {
                found_10000 = true;
            }
            if msg_id == "synth.notes.span" && exp.contains("-2147483648") {
                found_min_i32 = true;
            }
            if msg_id == "synth.notes.forms"
                && loc == "ar"
                && c["inputs"]["count"] == 3
                && exp == "tr-other \u{2068}3\u{2069}"
            {
                found_ar_3_tr_other = true;
            }
            if msg_id == "synth.notes.choice" && exp == "kind-box" {
                found_kind_box = true;
            }
            if msg_id == "synth.notes.shell"
                && exp.contains(" \n\t ")
                && exp.contains(" --flag={val}% ")
                && exp.contains("--opt")
                && exp.contains("TOKEN")
                && exp.contains("https://example.invalid/shell")
                && exp.contains("MARK")
            {
                found_shell_slots = true;
            }
        }

        assert!(found_percent, "Anchor %");
        assert!(found_10000, "Anchor 10000");
        assert!(found_min_i32, "Anchor -2147483648");
        assert!(
            found_ar_3_tr_other,
            "Anchor tr-other for Arabic few-count 3"
        );
        assert!(found_kind_box, "Anchor kind-box");
        assert!(found_shell_slots, "Anchor protected slots");

        let _ = fs::remove_dir_all(out_dir);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn omitting_cases_replaces_the_matrix_and_preserves_reader_validation() {
        let mut catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            None,
        )
        .unwrap();
        let out = TestDirectory::new("omit-cases");
        let locales = vec!["en-x-synth".to_owned()];
        let publish = |catalog: &LoadedCatalog, include_cases| {
            crate::target::publish::publish_with_cases_option(
                catalog,
                Channel::Development,
                &locales,
                &[Target::Rust],
                out.path(),
                include_cases,
            )
        };
        publish(&catalog, true).unwrap();
        let matrix = out.path().join("cases.json");
        let ftl = out.path().join("rust/target-operator/en-x-synth.ftl");
        let original = fs::read(&ftl).unwrap();
        assert!(matrix.is_file());
        publish(&catalog, false).unwrap();
        assert!(!matrix.exists());
        assert_eq!(fs::read(&ftl).unwrap(), original);

        // The emitter can write an empty pattern, but the Fluent reader rejects it.
        catalog
            .translations
            .get_mut("en-x-synth")
            .unwrap()
            .get_mut("synth.notes.anchor")
            .unwrap()
            .branches[0]
            .pattern
            .clear();
        for include_cases in [false, true] {
            let faults = publish(&catalog, include_cases).unwrap_err();
            assert_eq!(faults[0].rule, "resource-format");
            assert_eq!(fs::read(&ftl).unwrap(), original);
            assert!(!matrix.exists());
        }
    }

    #[test]
    fn test_publish_safety_matrix_and_canary() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();

        // 1. Canary in unmarked directory
        let owned_unmarked_dir = TestDirectory::new("test_safety_unmarked_dir");
        let unmarked_dir = owned_unmarked_dir.path();
        let _ = fs::remove_dir_all(unmarked_dir);
        fs::create_dir_all(unmarked_dir).unwrap();
        let canary_file = unmarked_dir.join("canary.txt");
        fs::write(&canary_file, b"canary data").unwrap();

        let err = publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            unmarked_dir,
        )
        .unwrap_err();
        assert_eq!(err[0].rule, "destination-unmarked");
        assert!(canary_file.exists(), "Canary file must survive");
        assert_eq!(fs::read(&canary_file).unwrap(), b"canary data");
        let _ = fs::remove_dir_all(unmarked_dir);

        // 2. Symlink destination
        let owned_real_dir = TestDirectory::new("test_safety_real_dir");
        let real_dir = owned_real_dir.path();
        let _ = fs::remove_dir_all(real_dir);
        fs::create_dir_all(real_dir).unwrap();
        let owned_symlink_dest = TestDirectory::new("test_safety_symlink_dir");
        let symlink_dest = owned_symlink_dest.path();
        let _ = fs::remove_file(symlink_dest);
        std::os::unix::fs::symlink(real_dir, symlink_dest).unwrap();

        let err_link = publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            symlink_dest,
        )
        .unwrap_err();
        assert_eq!(err_link[0].rule, "destination-link");
        assert!(
            symlink_dest
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
        let _ = fs::remove_file(symlink_dest);
        let _ = fs::remove_dir_all(real_dir);

        // 3. Overlap destination
        let err_overlap_same = publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            cat_dir,
        )
        .unwrap_err();
        assert_eq!(err_overlap_same[0].rule, "destination-overlap");
        let sub_dest = cat_dir.join("sub_out");
        let err_overlap_sub = publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            &sub_dest,
        )
        .unwrap_err();
        assert_eq!(err_overlap_sub[0].rule, "destination-overlap");

        // 4. Marker directory replaced and production drops excluded locales
        let owned_out_dir = TestDirectory::new("test_safety_marker_replace_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);

        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            out_dir,
        )
        .unwrap();
        assert!(out_dir.join("i18n-catalog-targets").exists());
        assert!(out_dir.join("rust/target-plural/ar.ftl").exists());

        let catalog_prod =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Production, None).unwrap();
        publish(
            &catalog_prod,
            Channel::Production,
            None,
            &[Target::Rust],
            out_dir,
        )
        .unwrap();
        assert!(out_dir.join("i18n-catalog-targets").exists());
        assert!(!out_dir.join("rust/target-plural").exists());

        let _ = fs::remove_dir_all(out_dir);
    }

    #[test]
    fn test_matrix_and_channel_exclusion() {
        let registry = LocaleRegistry::embedded().unwrap();
        let b_a = registry
            .bundles
            .iter()
            .find(|b| b.id == "target-a")
            .unwrap();
        assert_eq!(b_a.locales, vec!["en-x-l1", "en-x-l2"]);
        let b_b = registry
            .bundles
            .iter()
            .find(|b| b.id == "target-b")
            .unwrap();
        assert_eq!(b_b.locales, vec!["en-x-l2", "en-x-l3"]);

        let l_test = registry
            .locales
            .iter()
            .find(|l| l.tag == "en-x-test")
            .unwrap();
        assert!(l_test.is_eligible_for_channel(Channel::Development));
        assert!(!l_test.is_eligible_for_channel(Channel::Production));

        let l_ar = registry.locales.iter().find(|l| l.tag == "ar").unwrap();
        assert!(l_ar.is_eligible_for_channel(Channel::Development));
        assert!(!l_ar.is_eligible_for_channel(Channel::Production));
    }

    #[test]
    fn native_locale_grammars_admit_supported_forms_and_refuse_unloadable_names() {
        use crate::locale::{validate_android_qualifier, validate_webextension_folder};
        for q in [
            "b+en",
            "b+car",
            "b+es+419",
            "b+zh+Hans",
            "b+zh+Hant+TW",
            "b+sr+Latn+RS",
            "b+pa+Arab",
            "b+az+Arab",
            "b+fil+PH",
            "b+de+1901",
            "b+sl+rozaj",
            "b+sl+Latn+SI+rozaj",
            "pt-rBR",
        ] {
            assert!(validate_android_qualifier(q), "{q}");
        }
        for q in [
            "b+",
            "b++es",
            "b+e",
            "b+es+",
            "b+es+41",
            "b+es+419+",
            "b+zh+hans",
            "b+sr+RS+Latn",
            "b+en+USA",
            "b+en+US+u+nu+latn",
            "b+en+x+test",
            "b+sl+rozaj+1994",
            "b+en+US/../GB",
            "b+éé",
            "b+en+abcdefghij",
            "car",
        ] {
            assert!(!validate_android_qualifier(q), "{q}");
        }
        for folder in ["en", "fil", "en_US", "pt_BR", "es_419", "zh_CN", "zh_TW"] {
            assert!(validate_webextension_folder(folder), "{folder}");
        }
        for folder in [
            "",
            "es-419",
            "es_41",
            "es_4190",
            "es_001",
            "en_Us",
            "zh_Hant",
            "sr_Latn",
            "zh_Hans_CN",
            "en_US_extra",
            "en/US",
            "../en",
            "zz",
        ] {
            assert!(!validate_webextension_folder(folder), "{folder}");
        }
        let mut registry: serde_json::Value =
            serde_json::from_str(include_str!("../../locales.json")).unwrap();
        for (field, value, rule) in [
            ("android_qualifier", "b+es+41", "locale-qualifier"),
            ("webextension_folder", "zh_Hant", "webextension-folder"),
        ] {
            registry["locales"][0][field] = value.into();
            assert_eq!(
                LocaleRegistry::load(&registry.to_string())
                    .unwrap_err()
                    .rule,
                rule
            );
            registry["locales"][0]
                .as_object_mut()
                .unwrap()
                .remove(field);
        }
    }

    #[test]
    fn numeric_region_registry_compiles_and_publishes_every_target() {
        // An isolated source fixture proves native names without adding a launch
        // language or editing any real catalog or embedded registry.
        let owned = TestDirectory::new("numeric-region");
        let root = owned.root.join("catalog");
        fs::create_dir_all(root.join("source")).unwrap();
        fs::create_dir(root.join("meta")).unwrap();
        fs::write(root.join("catalog.json"), r#"{"catalog_version":1,"label":"Synthetic locale projection","history":true,"source_locale":"es-419"}"#).unwrap();
        fs::write(
            root.join("source/es-419.ftl"),
            "synth.notes.chrome = Chrome literal %n and %1$s slot { $var_name }\n",
        )
        .unwrap();
        fs::copy(
            "fixtures/targets/meta/synth.notes.chrome.json",
            root.join("meta/synth.notes.chrome.json"),
        )
        .unwrap();
        fs::copy("fixtures/targets/history.json", root.join("history.json")).unwrap();
        fs::copy(
            "fixtures/targets/source-lock.json",
            root.join("source-lock.json"),
        )
        .unwrap();
        let registry = LocaleRegistry::load(r#"{
            "locales":[{"tag":"es-419","tier":"source","purpose":"ordinary","cardinal":"one-many",
                "development":"released","production":"released","description":"Synthetic locale projection",
                "android_qualifier":"b+es+419","webextension_folder":"es_419"}],
            "namespaces":[{"namespace":"synth.notes","owner":"synth"}],
            "bundles":[{"id":"target-chrome","locales":["es-419"]}]
        }"#).unwrap();
        let catalog =
            LoadedCatalog::load_with_registry(&root, Channel::Production, None, registry).unwrap();
        publish(
            &catalog,
            Channel::Production,
            None,
            &[
                Target::Rust,
                Target::Esm,
                Target::Classic,
                Target::Apple,
                Target::Android,
                Target::Webextension,
                Target::Gettext,
            ],
            owned.path(),
        )
        .unwrap();
        for path in [
            "android/target-chrome/values-b+es+419/strings.xml",
            "webextension/target-chrome/_locales/es_419/messages.json",
            "rust/target-chrome/es-419.ftl",
            "esm/target-chrome/es-419.ftl",
            "gettext/target-chrome/es-419.po",
        ] {
            assert!(owned.path().join(path).is_file(), "{path}");
        }
        let apple: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(owned.path().join("apple/target-chrome.xcstrings")).unwrap(),
        )
        .unwrap();
        let key = crate::history::compute_resource_key("synth.notes.chrome");
        assert!(apple["strings"][key]["localizations"]["es-419"].is_object());
        let rust = fs::read_to_string(owned.path().join("rust/target-chrome/api.rs")).unwrap();
        assert!(rust.contains("es-419"));
        let classic =
            fs::read_to_string(owned.path().join("classic/target-chrome/api.js")).unwrap();
        assert!(classic.contains("es-419"));
    }

    #[test]
    fn test_android_qualifier_validation_and_resolution() {
        use crate::locale::{LocaleEntry, validate_android_qualifier};
        use crate::target::android::resolve_android_qualifier;
        use crate::target::model::TargetBundle;

        // validate_android_qualifier
        assert!(validate_android_qualifier("en"));
        assert!(validate_android_qualifier("ar"));
        assert!(validate_android_qualifier("eng"));
        assert!(validate_android_qualifier("en-rXA"));
        assert!(validate_android_qualifier("en-rXB"));
        assert!(validate_android_qualifier("en-rUS"));
        assert!(validate_android_qualifier("es-rES"));

        assert!(!validate_android_qualifier("en-x-synth"));
        assert!(validate_android_qualifier("b+en"));
        assert!(!validate_android_qualifier("values-en"));
        assert!(!validate_android_qualifier("en-rus"));
        assert!(!validate_android_qualifier("EN"));
        assert!(!validate_android_qualifier("en-rUSA"));
        assert!(!validate_android_qualifier(""));
        assert!(!validate_android_qualifier("en-r"));

        // LocaleRegistry::load rejects invalid present android_qualifier
        let invalid_json = r#"{
            "locales": [{
                "tag": "en-x-synth",
                "tier": "release",
                "purpose": "ordinary",
                "development": "released",
                "production": "released",
                "android_qualifier": "invalid_qualifier",
                "description": "test"
            }],
            "namespaces": [],
            "bundles": []
        }"#;
        let err = LocaleRegistry::load(invalid_json).unwrap_err();
        assert_eq!(err.rule, "locale-qualifier");

        // resolve_android_qualifier
        let reg = LocaleRegistry::embedded().unwrap();
        let synth_loc = reg.locales.iter().find(|l| l.tag == "en-x-synth").unwrap();
        assert_eq!(resolve_android_qualifier(synth_loc).unwrap(), "en-rXA");

        let chrome_loc = reg.locales.iter().find(|l| l.tag == "en-x-chrome").unwrap();
        assert_eq!(resolve_android_qualifier(chrome_loc).unwrap(), "en-rXB");

        let en_loc = reg.locales.iter().find(|l| l.tag == "en").unwrap();
        assert_eq!(resolve_android_qualifier(en_loc).unwrap(), "en");

        let ar_loc = reg.locales.iter().find(|l| l.tag == "ar").unwrap();
        assert_eq!(resolve_android_qualifier(ar_loc).unwrap(), "ar");

        let unresolvable = LocaleEntry {
            tag: "en-x-custom".to_string(),
            tier: crate::vocab::LocaleTier::Release,
            purpose: crate::vocab::LocalePurpose::Ordinary,
            development: crate::vocab::ReleaseState::Released,
            production: crate::vocab::ReleaseState::Released,
            description: "test".to_string(),
            cardinal: None,
            webextension_folder: None,
            android_qualifier: None,
        };
        let err_unres = resolve_android_qualifier(&unresolvable).unwrap_err();
        assert_eq!(err_unres.rule, "locale-qualifier");

        for (tag, expected) in [
            ("es-419", "b+es+419"),
            ("zh-Hans", "b+zh+Hans"),
            ("zh-Hant", "b+zh+Hant"),
            ("sr-Latn", "b+sr+Latn"),
            ("pa-Arab", "b+pa+Arab"),
            ("az-Arab", "b+az+Arab"),
            ("pt-BR", "pt-rBR"),
            ("car", "b+car"),
        ] {
            let mut entry = unresolvable.clone();
            entry.tag = tag.into();
            assert_eq!(resolve_android_qualifier(&entry).unwrap(), expected);
        }

        let mut alias_a = unresolvable.clone();
        alias_a.android_qualifier = Some("en-rUS".into());
        let mut alias_b = unresolvable.clone();
        alias_b.tag = "en-US".into();
        alias_b.android_qualifier = Some("b+en+US".into());
        let aliases = TargetBundle {
            id: "aliases".into(),
            locales: vec![alias_a, alias_b],
            messages: vec![],
        };
        let out = TestDirectory::new("aliases");
        let faults = crate::target::android::generate_android_target(&aliases, out.path(), "en")
            .unwrap_err();
        assert_eq!(faults[0].rule, "locale-qualifier");
        assert!(!out.path().exists());

        // Collision detection in generate_android_target
        let mut loc_dup1 = unresolvable.clone();
        loc_dup1.tag = "en-x-d1".to_string();
        loc_dup1.android_qualifier = Some("en-rXA".to_string());
        let mut loc_dup2 = unresolvable.clone();
        loc_dup2.tag = "en-x-d2".to_string();
        loc_dup2.android_qualifier = Some("en-rXA".to_string());

        let bundle = TargetBundle {
            id: "collision-app".to_string(),
            locales: vec![loc_dup1, loc_dup2],
            messages: vec![],
        };
        let owned_out_dir = TestDirectory::new("test_android_collision_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);
        let err_col =
            crate::target::android::generate_android_target(&bundle, out_dir, "en").unwrap_err();
        assert_eq!(err_col[0].rule, "locale-qualifier");
        assert!(
            !out_dir.exists(),
            "Target directory must not be created on collision"
        );
    }

    #[test]
    fn test_apple_ungrouped_numbers_and_cardinal_contract() {
        use crate::metadata::MessageMetadata;
        use crate::model::{ElementKind, PatternElement};
        use crate::target::model::{Target, TargetMessage};
        use crate::vocab::{FormatIntent, NumericStyle, ScalarType};

        // Message with string argument 'name' then cardinal argument 'count'
        let mut meta = MessageMetadata {
            description: "Contract test".to_string(),
            context: "test".to_string(),
            surfaces: vec![],
            bundles: vec!["apple-app".to_string()],
            arguments: vec![
                crate::model::ArgumentSpec {
                    name: "name".to_string(),
                    arg_type: ScalarType::String,
                    numeric_style: None,
                    min: None,
                    max: None,
                },
                crate::model::ArgumentSpec {
                    name: "count".to_string(),
                    arg_type: ScalarType::Cardinal,
                    numeric_style: Some(NumericStyle::Ungrouped),
                    min: None,
                    max: None,
                },
            ],
            format_intent: FormatIntent::Cardinal,
            max_length: 100,
            source_revision: "rev".to_string(),
            risk: crate::vocab::Risk::Routine,
            auto_merge: false,
            approval: None,
            protected_slots: vec![],
            selector: Some(crate::model::SelectorSpec {
                name: "count".to_string(),
                selector_type: "cardinal".to_string(),
                enum_values: vec![],
                enum_default: None,
            }),
            webextension: false,
        };

        let msg = TargetMessage {
            id: "test.apple.contract".to_string(),
            resource_key: "mapplecontract".to_string(),
            meta: meta.clone(),
            translations: std::collections::HashMap::new(),
        };

        // Render template for branch: name is %1$@, count is selector so branch display is %3$@ (N=2, N+1=3)
        let branch_elements = vec![
            PatternElement {
                kind: ElementKind::Arg,
                value: "name".to_string(),
            },
            PatternElement {
                kind: ElementKind::Text,
                value: " has ".to_string(),
            },
            PatternElement {
                kind: ElementKind::Arg,
                value: "count".to_string(),
            },
            PatternElement {
                kind: ElementKind::Text,
                value: " items".to_string(),
            },
        ];

        let tmpl =
            crate::target::apple::render_apple_template(&branch_elements, &msg, true).unwrap();
        assert_eq!(tmpl, "\u{2068}%1$@\u{2069} has \u{2068}%3$@\u{2069} items");

        // Format adapter call: name is "Alice", count is 5 -> extra display arg "5" appended at end
        let mut inputs = serde_json::Map::new();
        inputs.insert("name".to_string(), serde_json::json!("Alice"));
        inputs.insert("count".to_string(), serde_json::json!(5));

        let call = crate::target::cases::format_adapter_call(
            Target::Apple,
            "apple-app",
            "en",
            &msg,
            &inputs,
        );
        assert_eq!(
            call,
            "String(format:locale:arguments: \"mapplecontract\", 1:String(\"Alice\"), 2:Int64(5), 3:String(\"5\"))"
        );

        // Test ungrouped integer in text intent
        meta.format_intent = FormatIntent::Text;
        meta.selector = None;
        meta.arguments = vec![crate::model::ArgumentSpec {
            name: "n".to_string(),
            arg_type: ScalarType::Integer,
            numeric_style: Some(NumericStyle::Ungrouped),
            min: None,
            max: None,
        }];
        let int_msg = TargetMessage {
            id: "test.apple.ungrouped".to_string(),
            resource_key: "mungrouped".to_string(),
            meta: meta.clone(),
            translations: std::collections::HashMap::new(),
        };
        let int_elements = vec![PatternElement {
            kind: ElementKind::Arg,
            value: "n".to_string(),
        }];
        let tmpl_int =
            crate::target::apple::render_apple_template(&int_elements, &int_msg, false).unwrap();
        assert_eq!(tmpl_int, "\u{2068}%1$@\u{2069}");

        let mut int_inputs = serde_json::Map::new();
        int_inputs.insert("n".to_string(), serde_json::json!(2147483648_i64));
        let int_call = crate::target::cases::format_adapter_call(
            Target::Apple,
            "apple-app",
            "en",
            &int_msg,
            &int_inputs,
        );
        assert_eq!(
            int_call,
            "String(format:locale:arguments: \"mungrouped\", 1:String(\"2147483648\"))"
        );

        // Test locale-formatted integer
        meta.arguments[0].numeric_style = Some(NumericStyle::LocaleFormatted);
        let loc_msg = TargetMessage {
            id: "test.apple.locale_int".to_string(),
            resource_key: "mlocaleint".to_string(),
            meta: meta.clone(),
            translations: std::collections::HashMap::new(),
        };
        let tmpl_loc =
            crate::target::apple::render_apple_template(&int_elements, &loc_msg, false).unwrap();
        assert_eq!(tmpl_loc, "\u{2068}%1$lld\u{2069}");
        let loc_call = crate::target::cases::format_adapter_call(
            Target::Apple,
            "apple-app",
            "en",
            &loc_msg,
            &int_inputs,
        );
        assert_eq!(
            loc_call,
            "String(format:locale:arguments: \"mlocaleint\", 1:Int64(2147483648))"
        );
    }

    #[test]
    fn android_default_prefers_selected_source_over_earlier_test_locale() {
        let mut catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            None,
        )
        .unwrap();
        let mut source = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en")
            .unwrap()
            .clone();
        source.tag = "en-US".into();
        source.android_qualifier = Some("en-rUS".into());
        let mut translated = source.clone();
        translated.tag = "en-GB".into();
        translated.android_qualifier = Some("en-rGB".into());
        let id = "synth.notes.anchor";
        let translated_message = catalog.translations["en-x-synth"][id].clone();
        catalog.config.source_locale = "en-US".into();
        catalog.registry.locales = vec![source, translated];
        catalog.registry.bundles = vec![crate::locale::BundleEntry {
            id: "source-default".into(),
            locales: vec!["en-US".into(), "en-GB".into()],
        }];
        catalog.source_messages.retain(|key, _| key == id);
        catalog.metadata.retain(|key, _| key == id);
        catalog.metadata.get_mut(id).unwrap().bundles = vec!["source-default".into()];
        catalog.translations = std::collections::HashMap::from([
            ("en-US".into(), catalog.source_messages.clone()),
            (
                "en-GB".into(),
                std::collections::HashMap::from([(id.into(), translated_message)]),
            ),
        ]);
        let owned = TestDirectory::new("android-source-default");
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Android],
            owned.path(),
        )
        .unwrap();
        let cell = owned.path().join("android/source-default");
        let source_bytes = fs::read_to_string(cell.join("values-en-rUS/strings.xml")).unwrap();
        let translated_bytes = fs::read_to_string(cell.join("values-en-rGB/strings.xml")).unwrap();
        assert!(source_bytes.contains("\"anchor-plain\""));
        assert!(translated_bytes.contains("\"tr-synth-anchor\""));
        assert_ne!(source_bytes, translated_bytes);
        assert_eq!(
            fs::read_to_string(cell.join("values/strings.xml")).unwrap(),
            source_bytes
        );
        catalog.config.source_locale = "en".into();
        let fallback = TestDirectory::new("android-unselected-source-default");
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Android],
            fallback.path(),
        )
        .unwrap();
        let fallback_cell = fallback.path().join("android/source-default");
        assert_eq!(
            fs::read_to_string(fallback_cell.join("values/strings.xml")).unwrap(),
            translated_bytes
        );
        assert!(!fallback_cell.join("values-en").exists());
    }

    #[test]
    fn test_android_default_values_table_walk() {
        use crate::target::model::{TargetBundle, TargetMessage};

        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_android_default_values_dev_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);

        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Android],
            out_dir,
        )
        .unwrap();

        // 1. Development channel:
        // target-operator: 'en' sorts first -> values/ is byte-for-byte copy of values-en/
        let dev_def_bytes =
            fs::read(out_dir.join("android/target-operator/values/strings.xml")).unwrap();
        let dev_en_bytes =
            fs::read(out_dir.join("android/target-operator/values-en/strings.xml")).unwrap();
        assert_eq!(dev_def_bytes, dev_en_bytes);

        // target-plural: single locale 'ar' -> values/ is byte-for-byte copy of values-ar/
        let plural_def_bytes =
            fs::read(out_dir.join("android/target-plural/values/strings.xml")).unwrap();
        let plural_ar_bytes =
            fs::read(out_dir.join("android/target-plural/values-ar/strings.xml")).unwrap();
        assert_eq!(plural_def_bytes, plural_ar_bytes);

        // synth-app: single locale 'en-x-synth' (qualifier en-rXA) -> values/ is byte-for-byte copy of values-en-rXA/
        let synth_loc = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en-x-synth")
            .unwrap()
            .clone();
        let mut synth_translations = std::collections::HashMap::new();
        synth_translations.insert(
            "en-x-synth".to_string(),
            catalog.translations["en-x-synth"]["synth.notes.percent"].clone(),
        );
        let single_msg = TargetMessage {
            id: "synth.notes.percent".to_string(),
            resource_key: crate::history::compute_resource_key("synth.notes.percent"),
            meta: catalog.metadata["synth.notes.percent"].clone(),
            translations: synth_translations,
        };
        let single_bundle = TargetBundle {
            id: "synth-app".to_string(),
            locales: vec![synth_loc],
            messages: vec![single_msg],
        };
        let owned_single_out = TestDirectory::new("test_android_single_synth_out");
        let single_out = owned_single_out.path();
        let _ = fs::remove_dir_all(single_out);
        crate::target::android::generate_android_target(&single_bundle, single_out, "en").unwrap();

        let synth_def_bytes =
            fs::read(single_out.join("android/synth-app/values/strings.xml")).unwrap();
        let synth_rxa_bytes =
            fs::read(single_out.join("android/synth-app/values-en-rXA/strings.xml")).unwrap();
        assert_eq!(synth_def_bytes, synth_rxa_bytes);
        let _ = fs::remove_dir_all(single_out);

        // 2. Resource-table walk:
        // Own-reader table evidence, not AAPT2.
        for bundle_id in ["target-operator", "synth-app", "target-plural"] {
            let bundle_dir = out_dir.join("android").join(bundle_id);
            if !bundle_dir.exists() {
                continue;
            }
            let default_xml = fs::read_to_string(bundle_dir.join("values/strings.xml")).unwrap();

            for entry in fs::read_dir(&bundle_dir).unwrap().flatten() {
                let dir_name = entry.file_name().to_string_lossy().to_string();
                if dir_name.starts_with("values-") {
                    let xml_content = fs::read_to_string(entry.path().join("strings.xml")).unwrap();
                    for part in xml_content.split("name=\"").skip(1) {
                        let name = part.split('"').next().unwrap();
                        let target_name_attr = format!("name=\"{}\"", name);
                        assert!(
                            default_xml.contains(&target_name_attr),
                            "Bundle {} values/strings.xml missing resource name {}",
                            bundle_id,
                            name
                        );

                        if let Some(pos) = default_xml.find(&format!("<string name=\"{}\">", name))
                        {
                            let rest =
                                &default_xml[pos + format!("<string name=\"{}\">", name).len()..];
                            let end = rest.find("</string>").expect("closing string tag");
                            let val = &rest[..end];
                            assert!(
                                !val.is_empty(),
                                "Resource {} in values/ has empty content",
                                name
                            );
                        } else if let Some(pos) =
                            default_xml.find(&format!("<plurals name=\"{}\">", name))
                        {
                            let rest = &default_xml[pos..];
                            let end = rest.find("</plurals>").expect("closing plurals tag");
                            let val = &rest[..end];
                            assert!(
                                val.contains("<item"),
                                "Plurals resource {} in values/ has no items",
                                name
                            );
                        }
                    }
                }
            }
        }
        let _ = fs::remove_dir_all(out_dir);

        // 3. Production channel:
        // 'en' is withheld, so for target-operator en-x-chrome sorts first -> values/ is byte copy of values-en-rXB/
        let owned_out_dir_prod = TestDirectory::new("test_android_default_values_prod_out");
        let out_dir_prod = owned_out_dir_prod.path();
        let _ = fs::remove_dir_all(out_dir_prod);
        let catalog_prod =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Production, None).unwrap();
        publish(
            &catalog_prod,
            Channel::Production,
            None,
            &[Target::Android],
            out_dir_prod,
        )
        .unwrap();

        let prod_def_bytes =
            fs::read(out_dir_prod.join("android/target-operator/values/strings.xml")).unwrap();
        let prod_rxb_bytes =
            fs::read(out_dir_prod.join("android/target-operator/values-en-rXB/strings.xml"))
                .unwrap();
        assert_eq!(prod_def_bytes, prod_rxb_bytes);

        let prod_def_str = String::from_utf8(prod_def_bytes).unwrap();
        assert!(
            prod_def_str.contains("tr-chrome-anchor"),
            "values/strings.xml must contain tr-chrome-anchor from en-x-chrome"
        );

        let _ = fs::remove_dir_all(out_dir_prod);
    }

    #[test]
    fn test_android_constructed_bundle_integer_styles_and_bidi() {
        use crate::metadata::MessageMetadata;
        use crate::model::{ElementKind, PatternElement};
        use crate::target::model::{Target, TargetMessage};
        use crate::vocab::{FormatIntent, NumericStyle, ScalarType};

        let mut meta = MessageMetadata {
            description: "Android integer style test".to_string(),
            context: "test".to_string(),
            surfaces: vec![],
            bundles: vec!["android-app".to_string()],
            arguments: vec![crate::model::ArgumentSpec {
                name: "num".to_string(),
                arg_type: ScalarType::Integer,
                numeric_style: Some(NumericStyle::LocaleFormatted),
                min: None,
                max: None,
            }],
            format_intent: FormatIntent::Text,
            max_length: 100,
            source_revision: "rev".to_string(),
            risk: crate::vocab::Risk::Routine,
            auto_merge: false,
            approval: None,
            protected_slots: vec![],
            selector: None,
            webextension: false,
        };

        // 1. Locale-formatted integer
        let loc_msg = TargetMessage {
            id: "test.android.locale_int".to_string(),
            resource_key: "mlocaleint".to_string(),
            meta: meta.clone(),
            translations: std::collections::HashMap::new(),
        };
        let elements = vec![
            PatternElement {
                kind: ElementKind::Text,
                value: "Items: ".to_string(),
            },
            PatternElement {
                kind: ElementKind::Arg,
                value: "num".to_string(),
            },
        ];

        let tmpl_loc =
            crate::target::android::render_android_template(&elements, &loc_msg).unwrap();
        assert_eq!(tmpl_loc, "\"Items: \u{2068}%1$s\u{2069}\"");
        assert!(!tmpl_loc.contains("%1$d"));

        let mut inputs = serde_json::Map::new();
        inputs.insert("num".to_string(), serde_json::json!(1000));
        let loc_call = crate::target::cases::format_adapter_call(
            Target::Android,
            "android-app",
            "en",
            &loc_msg,
            &inputs,
        );
        assert!(
            loc_call.contains("formatIntegerLocale(1000, \"en\")"),
            "Adapter call must name formatIntegerLocale: {}",
            loc_call
        );

        // 2. Ungrouped integer
        meta.arguments[0].numeric_style = Some(NumericStyle::Ungrouped);
        let ungr_msg = TargetMessage {
            id: "test.android.ungrouped_int".to_string(),
            resource_key: "mungroupedint".to_string(),
            meta: meta.clone(),
            translations: std::collections::HashMap::new(),
        };

        let tmpl_ungr =
            crate::target::android::render_android_template(&elements, &ungr_msg).unwrap();
        assert_eq!(tmpl_ungr, "\"Items: \u{2068}%1$s\u{2069}\"");
        assert!(!tmpl_ungr.contains("%1$d"));

        let ungr_call = crate::target::cases::format_adapter_call(
            Target::Android,
            "android-app",
            "en",
            &ungr_msg,
            &inputs,
        );
        assert!(
            !ungr_call.contains("formatIntegerLocale"),
            "Adapter call must not contain formatIntegerLocale: {}",
            ungr_call
        );
        assert_eq!(ungr_call, "getString(R.string.mungroupedint, 1000)");
    }

    #[test]
    fn test_webextension_constructed_bundle_manifest_safety() {
        use crate::admit::ParsedMessage;
        use crate::locale::LocaleEntry;
        use crate::metadata::MessageMetadata;
        use crate::model::{Branch, ElementKind, PatternElement, ProtectedSlotSpec};
        use crate::target::cases::TestCase;
        use crate::target::model::{Target, TargetBundle, TargetMessage};
        use crate::vocab::{
            FormatIntent, LocalePurpose, LocaleTier, ProtectedSlotKind, ReleaseState, Risk,
        };

        let loc_entry = LocaleEntry {
            tag: "en".to_string(),
            tier: LocaleTier::Release,
            purpose: LocalePurpose::Ordinary,
            development: ReleaseState::Released,
            production: ReleaseState::Released,
            description: "test".to_string(),
            cardinal: None,
            webextension_folder: Some("en".to_string()),
            android_qualifier: None,
        };

        let slot = ProtectedSlotSpec {
            name: "NAME".to_string(),
            kind: ProtectedSlotKind::MarkWord,
            value: "$NAME$".to_string(),
        };

        let meta = MessageMetadata {
            description: "Manifest safety test".to_string(),
            context: "test".to_string(),
            surfaces: vec![],
            bundles: vec!["webext-app".to_string()],
            arguments: vec![],
            format_intent: FormatIntent::Text,
            max_length: 200,
            source_revision: "rev".to_string(),
            risk: Risk::Routine,
            auto_merge: false,
            approval: None,
            protected_slots: vec![slot],
            selector: None,
            webextension: true,
        };

        let mut translations = std::collections::HashMap::new();
        translations.insert(
            "en".to_string(),
            ParsedMessage {
                id: "test.webext.manifest".to_string(),
                branches: vec![Branch {
                    key: None,
                    default: true,
                    pattern: vec![
                        PatternElement {
                            kind: ElementKind::Text,
                            value: "Special $1 and $$ and %1$s and %n with slot ".to_string(),
                        },
                        PatternElement {
                            kind: ElementKind::Slot,
                            value: "NAME".to_string(),
                        },
                    ],
                }],
                selector_var: None,
            },
        );

        let msg = TargetMessage {
            id: "test.webext.manifest".to_string(),
            resource_key: "mwebextmanifest".to_string(),
            meta,
            translations,
        };

        let bundle = TargetBundle {
            id: "webext-app".to_string(),
            locales: vec![loc_entry],
            messages: vec![msg.clone()],
        };

        let owned_out_dir = TestDirectory::new("test_webext_manifest_out");
        let out_dir = owned_out_dir.path();
        let _ = fs::remove_dir_all(out_dir);

        crate::target::webextension::generate_webextension_target(&bundle, out_dir).unwrap();

        let messages_json_path = out_dir.join("webextension/webext-app/_locales/en/messages.json");
        let raw_json_str = fs::read_to_string(&messages_json_path).unwrap();
        let parsed_json: serde_json::Value = serde_json::from_str(&raw_json_str).unwrap();

        let entry = &parsed_json["mwebextmanifest"];
        assert_eq!(entry["message"].as_str().unwrap(), "$SAFE$");

        let expected_content = "Special $1 and $$ and %1$s and %n with slot $NAME$";
        let actual_content = entry["placeholders"]["safe"]["content"].as_str().unwrap();
        assert_eq!(actual_content, expected_content);
        assert!(actual_content.contains("$1"));
        assert!(actual_content.contains("$$"));
        assert!(actual_content.contains("%1$s"));
        assert!(actual_content.contains("%n"));
        assert!(actual_content.contains("$NAME$"));
        assert!(!actual_content.contains("$$$$"));

        // Verify read_webextension_json reader
        let case = TestCase {
            target: "webextension".to_string(),
            bundle: "webext-app".to_string(),
            locale: "en".to_string(),
            folder: Some("en".to_string()),
            message_id: msg.id.clone(),
            resource_key: msg.resource_key.clone(),
            adapter_call: crate::target::cases::format_adapter_call(
                Target::Webextension,
                "webext-app",
                "en",
                &msg,
                &serde_json::Map::new(),
            ),
            inputs: serde_json::Map::new(),
            expected: expected_content.to_string(),
            own_reader: "read_webextension_json".to_string(),
            expected_exact: true,
            call_contract: serde_json::Value::Null,
            platform_reader: "pending".to_string(),
            cardinal: None,
        };

        let reader_result =
            crate::target::readers::read_webextension_json(&out_dir.join("webextension"), &case)
                .unwrap();
        assert_eq!(reader_result, expected_content);

        let _ = fs::remove_dir_all(out_dir);
    }

    #[test]
    fn test_apple_cardinal_selector_order_and_substitutions() {
        use crate::admit::ParsedMessage;
        use crate::locale::LocaleEntry;
        use crate::metadata::MessageMetadata;
        use crate::model::{ArgumentSpec, Branch, ElementKind, PatternElement, SelectorSpec};
        use crate::target::apple::generate_apple_target;
        use crate::target::cases::TestCase;
        use crate::target::model::{Target, TargetBundle, TargetMessage};
        use crate::vocab::{
            FormatIntent, LocalePurpose, LocaleTier, NumericStyle, ReleaseState, Risk, ScalarType,
        };

        let loc_entry = LocaleEntry {
            tag: "en".to_string(),
            tier: LocaleTier::Release,
            purpose: LocalePurpose::Ordinary,
            development: ReleaseState::Released,
            production: ReleaseState::Released,
            description: "test".to_string(),
            cardinal: Some("en".to_string()),
            webextension_folder: None,
            android_qualifier: None,
        };

        // Arguments in order: a (string), n (integer locale-formatted), count (cardinal locale-formatted)
        let args_locale = vec![
            ArgumentSpec {
                name: "a".to_string(),
                arg_type: ScalarType::String,
                numeric_style: None,
                min: None,
                max: None,
            },
            ArgumentSpec {
                name: "n".to_string(),
                arg_type: ScalarType::Integer,
                numeric_style: Some(NumericStyle::LocaleFormatted),
                min: None,
                max: None,
            },
            ArgumentSpec {
                name: "count".to_string(),
                arg_type: ScalarType::Cardinal,
                numeric_style: Some(NumericStyle::LocaleFormatted),
                min: None,
                max: None,
            },
        ];

        // Pattern: { $n } / { $a } / { $count }
        let pattern = vec![
            PatternElement {
                kind: ElementKind::Arg,
                value: "n".to_string(),
            },
            PatternElement {
                kind: ElementKind::Text,
                value: " / ".to_string(),
            },
            PatternElement {
                kind: ElementKind::Arg,
                value: "a".to_string(),
            },
            PatternElement {
                kind: ElementKind::Text,
                value: " / ".to_string(),
            },
            PatternElement {
                kind: ElementKind::Arg,
                value: "count".to_string(),
            },
        ];

        let branches = vec![
            Branch {
                key: Some("one".to_string()),
                default: false,
                pattern: pattern.clone(),
            },
            Branch {
                key: Some("other".to_string()),
                default: true,
                pattern: pattern.clone(),
            },
        ];

        let meta_loc = MessageMetadata {
            description: "Selector order test".to_string(),
            context: "test".to_string(),
            surfaces: vec![],
            bundles: vec!["apple-app".to_string()],
            arguments: args_locale,
            format_intent: FormatIntent::Cardinal,
            max_length: 100,
            source_revision: "rev".to_string(),
            risk: Risk::Routine,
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

        let mut translations_loc = std::collections::HashMap::new();
        translations_loc.insert(
            "en".to_string(),
            ParsedMessage {
                id: "test.apple.selector_order".to_string(),
                branches: branches.clone(),
                selector_var: Some("count".to_string()),
            },
        );

        let msg_loc = TargetMessage {
            id: "test.apple.selector_order".to_string(),
            resource_key: "mselectororder".to_string(),
            meta: meta_loc.clone(),
            translations: translations_loc,
        };

        let bundle_loc = TargetBundle {
            id: "apple-app".to_string(),
            locales: vec![loc_entry.clone()],
            messages: vec![msg_loc.clone()],
        };

        let out_dir = std::env::temp_dir().join("test_apple_selector_order_out");
        let _ = fs::remove_dir_all(&out_dir);

        generate_apple_target(&bundle_loc, &out_dir, "en").unwrap();

        let xcstrings_path = out_dir.join("apple/apple-app.xcstrings");
        let xcstrings_content = fs::read_to_string(&xcstrings_path).unwrap();
        let xc_json: serde_json::Value = serde_json::from_str(&xcstrings_content).unwrap();

        // 1. Locale-formatted count:
        let loc = &xc_json["strings"]["mselectororder"]["localizations"]["en"];
        assert_eq!(loc["stringUnit"]["value"], "%#@quantity@");
        assert!(
            loc.get("variations").is_none(),
            "Must have no top-level variations sibling"
        );

        let quantity = &loc["substitutions"]["quantity"];
        assert_eq!(quantity["formatSpecifier"], "lld");
        assert_eq!(quantity["argNum"], 3, "argNum is 3, not 2");

        let one_val = quantity["variations"]["plural"]["one"]["stringUnit"]["value"]
            .as_str()
            .unwrap();
        // one variation contains FSI-wrapped %1$@ (a), %2$lld (n), and %3$lld (count)
        assert_eq!(
            one_val,
            "\u{2068}%2$lld\u{2069} / \u{2068}%1$@\u{2069} / \u{2068}%3$lld\u{2069}"
        );
        assert!(one_val.contains("\u{2068}%1$@\u{2069}"));
        assert!(one_val.contains("\u{2068}%2$lld\u{2069}"));
        assert!(one_val.contains("\u{2068}%3$lld\u{2069}"));

        let mut inputs = serde_json::Map::new();
        inputs.insert("a".to_string(), serde_json::json!("ACTOR"));
        inputs.insert("n".to_string(), serde_json::json!(10000));
        inputs.insert("count".to_string(), serde_json::json!(1));

        let call_loc = crate::target::cases::format_adapter_call(
            Target::Apple,
            "apple-app",
            "en",
            &msg_loc,
            &inputs,
        );
        assert_eq!(
            call_loc,
            "String(format:locale:arguments: \"mselectororder\", 1:String(\"ACTOR\"), 2:Int64(10000), 3:Int64(1))"
        );

        let case_loc = TestCase {
            target: "apple".to_string(),
            bundle: "apple-app".to_string(),
            locale: "en".to_string(),
            folder: None,
            message_id: msg_loc.id.clone(),
            resource_key: msg_loc.resource_key.clone(),
            adapter_call: call_loc.clone(),
            inputs: inputs.clone(),
            expected: "\u{2068}10000\u{2069} / \u{2068}ACTOR\u{2069} / \u{2068}1\u{2069}"
                .to_string(),
            own_reader: "read_xcstrings".to_string(),
            expected_exact: true,
            call_contract: serde_json::Value::Null,
            platform_reader: "pending".to_string(),
            cardinal: None,
        };
        let reader_res_loc =
            crate::target::readers::read_xcstrings(&out_dir.join("apple"), &case_loc).unwrap();
        assert_eq!(
            reader_res_loc,
            "\u{2068}10000\u{2069} / \u{2068}ACTOR\u{2069} / \u{2068}1\u{2069}"
        );

        // 2. Ungrouped count, same order, n still locale-formatted:
        let mut meta_ungr = meta_loc.clone();
        meta_ungr.arguments[2].numeric_style = Some(NumericStyle::Ungrouped);

        let mut translations_ungr = std::collections::HashMap::new();
        translations_ungr.insert(
            "en".to_string(),
            ParsedMessage {
                id: "test.apple.selector_order_ungrouped".to_string(),
                branches: branches.clone(),
                selector_var: Some("count".to_string()),
            },
        );

        let msg_ungr = TargetMessage {
            id: "test.apple.selector_order_ungrouped".to_string(),
            resource_key: "mselectororderungrouped".to_string(),
            meta: meta_ungr,
            translations: translations_ungr,
        };

        let bundle_ungr = TargetBundle {
            id: "apple-app".to_string(),
            locales: vec![loc_entry],
            messages: vec![msg_ungr.clone()],
        };

        let _ = fs::remove_dir_all(&out_dir);
        generate_apple_target(&bundle_ungr, &out_dir, "en").unwrap();

        let xcstrings_content_ungr = fs::read_to_string(&xcstrings_path).unwrap();
        let xc_json_ungr: serde_json::Value =
            serde_json::from_str(&xcstrings_content_ungr).unwrap();

        let loc_ungr = &xc_json_ungr["strings"]["mselectororderungrouped"]["localizations"]["en"];
        assert_eq!(loc_ungr["stringUnit"]["value"], "%#@quantity@");
        assert!(
            loc_ungr.get("variations").is_none(),
            "Must have no top-level variations sibling"
        );

        let quantity_ungr = &loc_ungr["substitutions"]["quantity"];
        assert_eq!(quantity_ungr["formatSpecifier"], "lld");
        assert_eq!(quantity_ungr["argNum"], 3, "argNum is still 3");

        let one_val_ungr = quantity_ungr["variations"]["plural"]["one"]["stringUnit"]["value"]
            .as_str()
            .unwrap();
        // variation contains %2$lld and %4$@, not a top-level variations object
        assert_eq!(
            one_val_ungr,
            "\u{2068}%2$lld\u{2069} / \u{2068}%1$@\u{2069} / \u{2068}%4$@\u{2069}"
        );
        assert!(one_val_ungr.contains("\u{2068}%2$lld\u{2069}"));
        assert!(one_val_ungr.contains("\u{2068}%4$@\u{2069}"));

        let call_ungr = crate::target::cases::format_adapter_call(
            Target::Apple,
            "apple-app",
            "en",
            &msg_ungr,
            &inputs,
        );
        assert_eq!(
            call_ungr,
            "String(format:locale:arguments: \"mselectororderungrouped\", 1:String(\"ACTOR\"), 2:Int64(10000), 3:Int64(1), 4:String(\"1\"))"
        );

        let case_ungr = TestCase {
            target: "apple".to_string(),
            bundle: "apple-app".to_string(),
            locale: "en".to_string(),
            folder: None,
            message_id: msg_ungr.id.clone(),
            resource_key: msg_ungr.resource_key.clone(),
            adapter_call: call_ungr.clone(),
            inputs: inputs.clone(),
            expected: "\u{2068}10000\u{2069} / \u{2068}ACTOR\u{2069} / \u{2068}1\u{2069}"
                .to_string(),
            own_reader: "read_xcstrings".to_string(),
            expected_exact: true,
            call_contract: serde_json::Value::Null,
            platform_reader: "pending".to_string(),
            cardinal: None,
        };
        let reader_res_ungr =
            crate::target::readers::read_xcstrings(&out_dir.join("apple"), &case_ungr).unwrap();
        assert_eq!(
            reader_res_ungr,
            "\u{2068}10000\u{2069} / \u{2068}ACTOR\u{2069} / \u{2068}1\u{2069}"
        );

        let _ = fs::remove_dir_all(&out_dir);
    }
    #[test]
    fn rust_generates_arabic_quantities_above_one_hundred() {
        let catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            Some("ar"),
        )
        .unwrap();
        let id = "synth.notes.forms";
        let message = crate::target::model::TargetMessage {
            id: id.into(),
            resource_key: crate::history::compute_resource_key(id),
            meta: catalog.metadata[id].clone(),
            translations: std::collections::HashMap::from([(
                "ar".into(),
                catalog.translations["ar"][id].clone(),
            )]),
        };
        let mut bundle = crate::target::model::TargetBundle {
            id: "range-control".into(),
            messages: vec![message],
            locales: vec![
                catalog
                    .registry
                    .locales
                    .iter()
                    .find(|l| l.tag == "ar")
                    .unwrap()
                    .clone(),
            ],
        };
        let owned = TestDirectory::new("arabic-range");
        bundle.messages[0].meta.arguments[0].min = Some(-1000.0);
        bundle.messages[0].meta.arguments[0].max = Some(1000.0);
        crate::target::rust::generate_rust_target(&bundle, owned.path()).unwrap();
        let api = fs::read_to_string(owned.path().join("rust/range-control/api.rs")).unwrap();
        assert!(api.contains("n % 100 >= 3 && n % 100 <= 10"), "{api}");
    }

    /// Admits one locale's translation of a cardinal message against a family.
    fn admit_forms(family: &str, translation: &str) -> Result<(), Vec<crate::fault::Fault>> {
        let catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            Some("ar"),
        )
        .unwrap();
        let id = "synth.notes.forms";
        let mut message = crate::admit::parse_ftl_resource(
            &format!("{id} = {{ $count ->\n{translation}\n}}\n"),
            "xx",
        )?
        .messages
        .remove(id)
        .unwrap();
        let source = crate::admit::parse_ftl_resource(
            &format!("{id} = {{ $count ->\n    [one] one\n   *[other] {{ $count }}\n}}\n"),
            "en",
        )?
        .messages
        .remove(id)
        .unwrap();
        crate::admit::validate_admitted_message(
            &mut message,
            &catalog.metadata[id],
            "xx",
            false,
            Some(&source),
            crate::plural::family(family),
        )
    }

    fn fault_rules(result: Result<(), Vec<crate::fault::Fault>>) -> Vec<String> {
        result
            .unwrap_err()
            .into_iter()
            .map(|fault| fault.rule.to_string())
            .collect()
    }

    #[test]
    fn a_translation_writes_the_branches_its_family_selects() {
        // Other-only: the English [one] is neither required nor able to show.
        admit_forms("other", "   *[other] { $count }").unwrap();
        assert_eq!(
            fault_rules(admit_forms(
                "other",
                "    [one] one\n   *[other] { $count }"
            )),
            ["cardinal-branch-unreachable"]
        );
        // A family with [one] still has to carry the source's.
        assert_eq!(
            fault_rules(admit_forms("en", "   *[other] { $count }")),
            ["cardinal-branch-missing"]
        );
        // Every category the family selects needs its own form.
        assert_eq!(
            fault_rules(admit_forms(
                "east-slavic",
                "    [one] one\n    [many] many { $count }\n   *[other] { $count }"
            )),
            ["cardinal-branch-missing"]
        );
        // A category outside the family never shows, whichever family it is.
        assert_eq!(
            fault_rules(admit_forms(
                "en",
                "    [one] one\n    [few] few { $count }\n   *[other] { $count }"
            )),
            ["cardinal-branch-unreachable"]
        );
        admit_forms(
            "east-slavic",
            "    [one] one\n    [few] few { $count }\n    [many] many { $count }\n   *[other] { $count }",
        )
        .unwrap();
    }

    #[test]
    fn an_exact_number_branch_is_refused_in_every_family() {
        // A sentence for zero alone is its own message: gettext, Android and
        // Apple have no exact-number branch to carry it.
        for family in ["en", "other", "ar"] {
            let result = admit_forms(family, "    [0] none\n   *[other] { $count }");
            assert!(result.is_err(), "{family}");
        }
    }

    #[test]
    fn gettext_writes_one_form_per_family_category() {
        let catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            Some("ar"),
        )
        .unwrap();
        let id = "synth.notes.forms";
        let mut message = catalog.translations["ar"][id].clone();
        message.branches.retain(|branch| branch.default);
        let bundle = crate::target::model::TargetBundle {
            id: "forms".into(),
            messages: vec![crate::target::model::TargetMessage {
                id: id.into(),
                resource_key: crate::history::compute_resource_key(id),
                meta: catalog.metadata[id].clone(),
                translations: std::collections::HashMap::from([("ru".into(), message)]),
            }],
            locales: vec![crate::locale::LocaleEntry {
                tag: "ru".into(),
                tier: crate::vocab::LocaleTier::Release,
                purpose: crate::vocab::LocalePurpose::Ordinary,
                development: crate::vocab::ReleaseState::Released,
                production: crate::vocab::ReleaseState::Released,
                description: "test".into(),
                cardinal: Some("east-slavic".into()),
                webextension_folder: None,
                android_qualifier: None,
            }],
        };
        let owned = TestDirectory::new("gettext-forms");
        crate::target::gettext::generate_gettext_target(&bundle, owned.path()).unwrap();
        let mut po = String::new();
        for entry in fs::read_dir(owned.path().join("gettext").join("forms")).unwrap() {
            po.push_str(&fs::read_to_string(entry.unwrap().path()).unwrap());
        }
        assert!(po.contains("Plural-Forms: nplurals=3;"), "{po}");
        assert!(
            po.contains("msgstr[2]") && !po.contains("msgstr[3]"),
            "{po}"
        );
    }

    #[test]
    fn inline_cardinal_selectors_keep_each_quantity_independent() {
        use crate::admit::{parse_ftl_resource, validate_admitted_message};
        use crate::target::model::{Target, TargetBundle, TargetMessage};
        use std::collections::HashMap;

        let fixture = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            Some("ar"),
        )
        .unwrap();
        let source_id = "synth.notes.forms";
        let mut meta = fixture.metadata[source_id].clone();
        meta.arguments.retain(|arg| arg.name == "count");
        let mut other_arg = meta.arguments[0].clone();
        other_arg.name = "days".into();
        meta.arguments.push(other_arg);
        meta.protected_slots.clear();
        let id = "synth.notes.independent";
        let ftl = format!(
            "{id} = {{ $count ->\n    [one] match on {{ $days ->\n        [one] one day\n       *[other] multiple days\n    }}\n   *[other] matches on {{ $days ->\n        [one] one day\n       *[other] multiple days\n    }}\n}}\n"
        );
        let parse = |body: &str| {
            parse_ftl_resource(body, "en")
                .unwrap()
                .messages
                .remove(id)
                .unwrap()
        };
        let family = crate::plural::family("en").unwrap();
        let mut source = parse(&ftl);
        validate_admitted_message(&mut source, &meta, "en", true, None, Some(family)).unwrap();
        let mut rewritten = parse(&ftl.replace("one day", "a day"));
        validate_admitted_message(
            &mut rewritten,
            &meta,
            "en",
            false,
            Some(&source),
            Some(family),
        )
        .unwrap();
        assert_ne!(
            crate::freshness::compute_source_hash(&source),
            crate::freshness::compute_source_hash(&rewritten)
        );
        let mut missing = parse(&format!(
            "{id} = {{ $count ->\n    [one] match on {{ $days }}\n   *[other] matches on {{ $days }}\n}}\n"
        ));
        let faults = validate_admitted_message(
            &mut missing,
            &meta,
            "en",
            false,
            Some(&source),
            Some(family),
        )
        .unwrap_err();
        assert!(faults.iter().any(|fault| fault.rule == "selector-identity"));

        let locale = fixture
            .registry
            .locales
            .iter()
            .find(|loc| loc.tag == "en")
            .unwrap()
            .clone();
        let bundle = TargetBundle {
            id: "independent".into(),
            messages: vec![TargetMessage {
                id: id.into(),
                resource_key: crate::history::compute_resource_key(id),
                meta,
                translations: HashMap::from([("en".into(), source)]),
            }],
            locales: vec![locale],
        };
        let cases = crate::target::cases::generate_cases(
            &[bundle],
            &[Target::Rust, Target::Classic],
            Channel::Production,
        )
        .unwrap();
        for target in ["rust", "classic"] {
            let cases = cases["cases"].as_array().unwrap();
            let expected = |count, days| {
                let case = cases
                    .iter()
                    .find(|case| {
                        case["target"] == target
                            && case["inputs"]["count"] == count
                            && case["inputs"]["days"] == days
                    })
                    .unwrap();
                case["logical_expected"]
                    .as_str()
                    .unwrap()
                    .replace(['\u{2068}', '\u{2069}'], "")
            };
            assert_eq!(expected(1, 0), "match on multiple days");
            assert_eq!(expected(0, 1), "matches on one day");
        }
    }

    /// The selection in every generated reader, for every family, against the table.
    #[cfg(feature = "full-tests")]
    #[test]
    fn every_family_selects_alike_in_rust_esm_and_gettext() {
        let catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            Some("ar"),
        )
        .unwrap();
        let id = "synth.notes.forms";
        let meta = {
            let mut meta = catalog.metadata[id].clone();
            for arg in &mut meta.arguments {
                arg.min = None;
                arg.max = None;
            }
            meta
        };
        let mut translations = std::collections::HashMap::new();
        let mut locales = Vec::new();
        for family in crate::plural::FAMILIES {
            let tag = format!("en-x-{}", family.id);
            let mut branches = String::new();
            for category in family.categories() {
                if category != "other" {
                    branches.push_str(&format!("    [{category}] {category}\n"));
                }
            }
            branches.push_str("   *[other] other\n");
            let message = crate::admit::parse_ftl_resource(
                &format!("{id} = {{ $count ->\n{branches}}}\n"),
                &tag,
            )
            .unwrap()
            .messages
            .remove(id)
            .unwrap();
            translations.insert(tag.clone(), message);
            locales.push(crate::locale::LocaleEntry {
                tag,
                tier: crate::vocab::LocaleTier::Release,
                purpose: crate::vocab::LocalePurpose::Ordinary,
                development: crate::vocab::ReleaseState::Released,
                production: crate::vocab::ReleaseState::Released,
                description: "test".into(),
                cardinal: Some(family.id.into()),
                webextension_folder: None,
                android_qualifier: None,
            });
        }
        let bundle = crate::target::model::TargetBundle {
            id: "families".into(),
            messages: vec![crate::target::model::TargetMessage {
                id: id.into(),
                resource_key: crate::history::compute_resource_key(id),
                meta,
                translations,
            }],
            locales,
        };
        let owned = TestDirectory::new("every-family");
        let out = owned.path();
        crate::target::rust::generate_rust_target(&bundle, out).unwrap();
        crate::target::esm::generate_esm_target(&bundle, out, Path::new("vendor/fluent-js"))
            .unwrap();
        let probes: Vec<i64> = (-3..=210)
            .chain([
                1000,
                1001,
                1000000,
                1000001,
                2000000,
                2147483647,
                -2147483648,
            ])
            .collect();
        let tags: Vec<String> = bundle.locales.iter().map(|l| l.tag.clone()).collect();
        let list = probes
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let rlib = find_fluent_bundle_rlib().expect("fluent_bundle rlib must exist in deps");
        let dir = out.join("rust/families");
        let tag_list = tags
            .iter()
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(", ");
        fs::write(
            dir.join("main.rs"),
            format!(
                r#"mod api;
fn main() {{
    for tag in [{tag_list}] {{
        for n in [{list}_i64] {{
            let text = api::render_dotted(tag, "{id}", &[("count", api::Value::Cardinal(n))]).unwrap();
            println!("{{tag}} {{n}} {{text}}");
        }}
    }}
}}
"#
            ),
        )
        .unwrap();
        let bin = dir.join("bin");
        let compiled = Command::new("rustc")
            .arg("--edition=2024")
            .arg("-L")
            .arg(rlib.parent().unwrap())
            .arg("--extern")
            .arg(format!("fluent_bundle={}", rlib.display()))
            .arg("-o")
            .arg(&bin)
            .arg(dir.join("main.rs"))
            .status()
            .unwrap();
        assert!(compiled.success());
        let rust_output = Command::new(&bin).output().unwrap();
        assert!(rust_output.status.success());

        let forms: Vec<String> = crate::plural::FAMILIES
            .iter()
            .map(|family| {
                format!("[\"en-x-{}\", n => ({})]", family.id, {
                    let forms = family.gettext_plural_forms();
                    let start = forms.find("plural=").unwrap() + "plural=".len();
                    forms[start..].trim_end_matches(';').to_owned()
                })
            })
            .collect();
        let script = out.join("run.mjs");
        fs::write(
            &script,
            format!(
                r#"const api = await import({api:?});
const forms = new Map([{forms}]);
for (const tag of {tags:?}) {{
  for (const n of [{list}]) {{
    const text = api.render(tag, "{id}", [["count", api.cardinal(n)]]);
    console.log(`${{tag}} ${{n}} ${{text}} ${{forms.get(tag)(Math.abs(n))}}`);
  }}
}}
"#,
                api = out.join("esm/families/api.mjs").display().to_string(),
                forms = forms.join(", "),
            ),
        )
        .unwrap();
        let esm_output = Command::new("node").arg(&script).output().unwrap();
        assert!(
            esm_output.status.success(),
            "{}",
            String::from_utf8_lossy(&esm_output.stderr)
        );

        let rust_lines = String::from_utf8(rust_output.stdout).unwrap();
        let esm_lines = String::from_utf8(esm_output.stdout).unwrap();
        let mut compared = 0;
        for (rust_line, esm_line) in rust_lines.lines().zip(esm_lines.lines()) {
            let rust: Vec<&str> = rust_line.split(' ').collect();
            let esm: Vec<&str> = esm_line.split(' ').collect();
            assert_eq!(rust[..3], esm[..3]);
            let family = crate::plural::family(rust[0].strip_prefix("en-x-").unwrap()).unwrap();
            let count: i64 = rust[1].parse().unwrap();
            let expected = family.category(count);
            assert_eq!(rust[2], expected, "{rust_line}");
            let form: usize = esm[3].parse().unwrap();
            assert_eq!(family.categories()[form], expected, "gettext {esm_line}");
            compared += 1;
        }
        assert_eq!(compared, tags.len() * probes.len());
    }

    #[test]
    fn android_preserves_protected_internal_whitespace_and_single_escape_pass() {
        let catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/runtime-contract"),
            Channel::Production,
            None,
        )
        .unwrap();
        let id = "synth.notes.spacesprobe";
        let message = crate::target::model::TargetMessage {
            id: id.into(),
            resource_key: crate::history::compute_resource_key(id),
            meta: catalog.metadata[id].clone(),
            translations: std::collections::HashMap::from([(
                "en-x-synth".into(),
                catalog.translations["en-x-synth"][id].clone(),
            )]),
        };
        let bundle = crate::target::model::TargetBundle {
            id: "synth-app".into(),
            messages: vec![message],
            locales: vec![
                catalog
                    .registry
                    .locales
                    .iter()
                    .find(|l| l.tag == "en-x-synth")
                    .unwrap()
                    .clone(),
            ],
        };
        let owned = TestDirectory::new("android-whitespace");
        crate::target::android::generate_android_target(&bundle, owned.path(), "en").unwrap();
        let case = TestCase {
            target: "android".into(),
            bundle: bundle.id.clone(),
            locale: "en-x-synth".into(),
            folder: Some("en-rXA".into()),
            message_id: id.into(),
            resource_key: crate::history::compute_resource_key(id),
            adapter_call: String::new(),
            inputs: serde_json::Map::new(),
            expected: "begin  \t\rend / \\n &lt; %".into(),
            expected_exact: true,
            call_contract: serde_json::Value::Null,
            own_reader: "android-xml".into(),
            platform_reader: "pending".into(),
            cardinal: None,
        };
        assert_eq!(
            read_android_xml(&owned.path().join("android"), &case).unwrap(),
            "begin  \t\rend / \\n &lt; %"
        );
    }

    #[test]
    fn generated_samples_stay_inside_positive_and_negative_contracts() {
        let catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/runtime-contract"),
            Channel::Production,
            None,
        )
        .unwrap();
        let id = "synth.notes.mixedprobe";
        let mut message = crate::target::model::TargetMessage {
            id: id.into(),
            resource_key: crate::history::compute_resource_key(id),
            meta: catalog.metadata[id].clone(),
            translations: std::collections::HashMap::from([(
                "en-x-synth".into(),
                catalog.translations["en-x-synth"][id].clone(),
            )]),
        };
        for (min, max, want) in [(Some(5.0), Some(10.0), 5), (None, Some(-2.0), -2)] {
            let arg = message
                .meta
                .arguments
                .iter_mut()
                .find(|a| a.name == "n")
                .unwrap();
            arg.min = min;
            arg.max = max;
            let bundle = crate::target::model::TargetBundle {
                id: "synth-app".into(),
                messages: vec![message.clone()],
                locales: vec![
                    catalog
                        .registry
                        .locales
                        .iter()
                        .find(|l| l.tag == "en-x-synth")
                        .unwrap()
                        .clone(),
                ],
            };
            let cases = crate::target::cases::generate_cases(
                &[bundle],
                &[Target::Rust, Target::Apple],
                Channel::Production,
            )
            .unwrap();
            for case in cases["cases"].as_array().unwrap() {
                assert_eq!(case["inputs"]["n"], want);
            }
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn classic_script_matches_independent_runtime_goldens() {
        let catalog = crate::catalog::LoadedCatalog::load_and_validate(
            std::path::Path::new("fixtures/runtime-contract"),
            crate::vocab::Channel::Development,
            None,
        )
        .unwrap();
        let output = TestDirectory::new("classic-runtime");
        crate::target::publish(
            &catalog,
            crate::vocab::Channel::Development,
            None,
            &[crate::target::Target::Classic],
            output.path(),
        )
        .unwrap();
        let status = std::process::Command::new("node")
            .arg("verify-classic.mjs")
            .arg(output.path())
            .arg("fixtures/runtime-contract/expected-esm.json")
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn esm_negotiate_accept_language_matches_shared_vectors_and_stays_out_of_classic() {
        let catalog = crate::catalog::LoadedCatalog::load_and_validate(
            std::path::Path::new("fixtures/runtime-contract"),
            crate::vocab::Channel::Development,
            None,
        )
        .unwrap();
        let output = TestDirectory::new("esm-negotiate-vectors");
        crate::target::publish(
            &catalog,
            crate::vocab::Channel::Development,
            None,
            &[crate::target::Target::Esm, crate::target::Target::Classic],
            output.path(),
        )
        .unwrap();

        let esm_api = output.path().join("esm/synth-app/api.mjs");
        let classic_api = output.path().join("classic/synth-app/api.js");
        let esm_src = fs::read_to_string(&esm_api).unwrap();
        let classic_src = fs::read_to_string(&classic_api).unwrap();
        assert!(esm_src.contains("export function negotiateAcceptLanguage("));
        assert!(
            !classic_src.contains("negotiateAcceptLanguage"),
            "classic bundle must not embed negotiateAcceptLanguage"
        );

        let fixture_path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/locale-negotiation-vectors.json");
        let runner = r#"
import assert from "node:assert/strict";
import fs from "node:fs";
import { pathToFileURL } from "node:url";

const apiPath = process.env.ESM_API_PATH;
const fixturePath = process.env.VECTORS_PATH;
const { negotiateAcceptLanguage } = await import(pathToFileURL(apiPath).href);
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
const sets = fixture.packaged_sets;

for (const row of fixture.single_tag) {
  const actual = negotiateAcceptLanguage(row.tag, sets[row.packaged]);
  assert.equal(actual, row.expected, `single_tag tag=${JSON.stringify(row.tag)} set=${row.packaged}`);
}

for (const row of fixture.accept_language) {
  const actual = negotiateAcceptLanguage(row.header, sets[row.packaged]);
  assert.equal(actual, row.expected, `accept_language header=${JSON.stringify(row.header)} set=${row.packaged}`);
}

for (const row of fixture.fallback_null) {
  const actual = negotiateAcceptLanguage(row.header, sets[row.packaged], { fallback: null });
  assert.equal(actual, row.expected, `fallback_null header=${JSON.stringify(row.header)} set=${row.packaged}`);
}

// Exhaustive AA..ZZ check for canonical Spanish regions mapping to es-419 (excluding sibling ES).
const actualRegions = [];
for (let a = 65; a <= 90; a++) {
  for (let b = 65; b <= 90; b++) {
    const region = String.fromCharCode(a, b);
    if (region === "ES") continue;
    let canonical = null;
    try {
      canonical = new Intl.Locale(`es-${region}`).region;
    } catch {
      continue;
    }
    if (canonical !== region) continue;
    const got = negotiateAcceptLanguage(`es-${region}`, ["en-US", "es-419"]);
    if (got === "es-419") actualRegions.push(region);
  }
}
assert.deepEqual(
  actualRegions,
  fixture.es_419_regions,
  `es_419_regions parity: actual=${JSON.stringify(actualRegions)} expected=${JSON.stringify(fixture.es_419_regions)}`
);

// Options and defensive input contracts.
assert.equal(negotiateAcceptLanguage("zz", sets.all_ten, { fallback: "fr" }), "fr");
assert.equal(negotiateAcceptLanguage("zz", sets.all_ten, { fallback: undefined }), "en-US");
assert.equal(negotiateAcceptLanguage("e", "en-US"), "en-US");
assert.equal(negotiateAcceptLanguage("e", "en-US", { fallback: null }), null);
assert.equal(negotiateAcceptLanguage("de", null), "en-US");
assert.equal(negotiateAcceptLanguage("de", null, { fallback: null }), null);
assert.equal(negotiateAcceptLanguage("de", []), "en-US");
assert.equal(negotiateAcceptLanguage("de", [], { fallback: null }), null);
assert.equal(negotiateAcceptLanguage("my-MM", new Set(["en-US", "my"])), "my");
assert.equal(negotiateAcceptLanguage(123, sets.all_ten), "en-US");
assert.equal(negotiateAcceptLanguage({}, sets.all_ten, { fallback: null }), null);
assert.equal(negotiateAcceptLanguage("zz"), "en-US");
assert.equal(negotiateAcceptLanguage("zz", undefined, { fallback: null }), null);
"#;

        let runner_path = output.path().join("verify-negotiate.mjs");
        fs::write(&runner_path, runner.as_bytes()).unwrap();
        let out = std::process::Command::new("node")
            .arg(&runner_path)
            .env("ESM_API_PATH", &esm_api)
            .env("VECTORS_PATH", &fixture_path)
            .output()
            .expect("spawn node to run ESM negotiateAcceptLanguage vectors");
        assert!(
            out.status.success(),
            "node ESM vector check failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn test_deflate_roundtrip_and_rfc1951_rejection() {
        use crate::target::deflate::{compress_deflate, decompress_deflate};

        // 1. Empty input.
        let empty = compress_deflate(b"").unwrap();
        assert_eq!(decompress_deflate(&empty).unwrap(), b"");

        // 2. Short literal-only inputs.
        for sample in [&b"a"[..], &b"hello"[..], &b"0123456789a"[..]] {
            let packed = compress_deflate(sample).unwrap();
            assert_eq!(decompress_deflate(&packed).unwrap(), sample);
        }

        // 3. Overlapping RLE matches (d=1 and d=3) plus max match length 258 (code 285).
        let rle_a = vec![b'A'; 4096];
        let packed_rle_a = compress_deflate(&rle_a).unwrap();
        assert!(packed_rle_a.len() < 128, "RLE must compress tightly");
        assert_eq!(decompress_deflate(&packed_rle_a).unwrap(), rle_a);

        let rle_3: Vec<u8> = b"xyz".iter().copied().cycle().take(3000).collect();
        let packed_rle_3 = compress_deflate(&rle_3).unwrap();
        assert_eq!(decompress_deflate(&packed_rle_3).unwrap(), rle_3);

        // Exact length-258 repeat (symbol 285).
        let mut len258 = Vec::with_capacity(600);
        len258.extend_from_slice(b"HEAD");
        len258.extend(std::iter::repeat_n(b'Z', 259));
        len258.extend_from_slice(b"TAIL");
        let packed_258 = compress_deflate(&len258).unwrap();
        assert_eq!(decompress_deflate(&packed_258).unwrap(), len258);

        // 4. Exact 32,768-byte DEFLATE window boundary (distance codes 28-29) and >32,768 bytes.
        let mut window_exact = Vec::with_capacity(34_000);
        window_exact.extend_from_slice(b"UNIQUE_MARKER_32768_START_0123456789");
        let mut state = 0x1234_5678_u32;
        while window_exact.len() < 32_768 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            window_exact.push((state >> 24) as u8);
        }
        window_exact.extend_from_slice(b"UNIQUE_MARKER_32768_START_0123456789");
        window_exact.extend_from_slice(b"TAIL_BYTES");
        let packed_exact = compress_deflate(&window_exact).unwrap();
        assert_eq!(decompress_deflate(&packed_exact).unwrap(), window_exact);

        let mut beyond_window = Vec::with_capacity(40_000);
        beyond_window.extend_from_slice(b"OUT_OF_WINDOW_TOKEN_ABCDEFGHIJ");
        let mut state2 = 0x9e37_79b9_u32;
        while beyond_window.len() < 34_000 {
            state2 = state2.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            beyond_window.push((state2 >> 24) as u8);
        }
        beyond_window.extend_from_slice(b"OUT_OF_WINDOW_TOKEN_ABCDEFGHIJ");
        let packed_beyond = compress_deflate(&beyond_window).unwrap();
        assert_eq!(decompress_deflate(&packed_beyond).unwrap(), beyond_window);

        // 5. Incompressible pseudo-random >64 KiB (exercises stored blocks and multi-block stream).
        let mut rand_buf = Vec::with_capacity(70_000);
        let mut rng = 0xCAFE_BABE_1234_5678_u64;
        for _ in 0..70_000 {
            rng = rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            rand_buf.push((rng >> 56) as u8);
        }
        let packed_rand = compress_deflate(&rand_buf).unwrap();
        assert_eq!(decompress_deflate(&packed_rand).unwrap(), rand_buf);

        // 6. Multi-block compressible stream with matches crossing block boundaries (>140 KiB).
        let mut multi = Vec::with_capacity(150_000);
        for i in 0..2400 {
            multi.extend_from_slice(
                format!("k{i} = localized entry {i} with shared prefix and payload {{ $val }}\n")
                    .as_bytes(),
            );
        }
        let packed_multi = compress_deflate(&multi).unwrap();
        assert!(packed_multi.len() < multi.len() / 4);
        assert_eq!(decompress_deflate(&packed_multi).unwrap(), multi);

        // 7. Fibonacci-like skewed symbol frequencies forcing length-limited Huffman (<=15 / <=7).
        let mut fib_data = Vec::new();
        let mut a = 1usize;
        let mut b = 1usize;
        for sym in 0u8..26 {
            let count = a.min(8000);
            fib_data.extend(std::iter::repeat_n(sym, count));
            let next = a.saturating_add(b);
            a = b;
            b = next;
        }
        let packed_fib = compress_deflate(&fib_data).unwrap();
        assert_eq!(decompress_deflate(&packed_fib).unwrap(), fib_data);

        // 8. Multibyte UTF-8 across scripts (deterministic output on repeat calls).
        let ftl = concat!(
            "k0 = Hallo Welt { $name }\n",
            "k1 = Hola mundo { $name }\n",
            "k2 = Bonjour le monde { $name }\n",
            "k3 = नमस्ते दुनिया { $name }\n",
            "k4 = Ciao mondo { $name }\n",
            "k5 = မင်္ဂလာပါ { $name }\n",
            "k6 = నమస్కారం { $name }\n",
            "k7 = สวัสดีชาวโลก { $name }\n",
            "k8 = 你好世界 { $name }\n",
        )
        .repeat(40);
        let packed_ftl_1 = compress_deflate(ftl.as_bytes()).unwrap();
        let packed_ftl_2 = compress_deflate(ftl.as_bytes()).unwrap();
        assert_eq!(
            packed_ftl_1, packed_ftl_2,
            "DEFLATE compression must be deterministic"
        );
        assert_eq!(decompress_deflate(&packed_ftl_1).unwrap(), ftl.as_bytes());

        // 9. Committed external RFC 1951 vectors (no runtime tool shell-out; poison-safe):
        // Stored empty + non-empty, fixed Huffman, dynamic Huffman (zlib level 6),
        // non-byte-aligned stored + zero-len stored, 0-code distance tree,
        // single-length-1 distance tree, and cross-table code-length RLE.
        assert_eq!(decompress_deflate(&[1, 0, 0, 255, 255]).unwrap(), b"");
        let stored_hello = [
            1, 27, 0, 228, 255, 104, 101, 108, 108, 111, 32, 115, 116, 111, 114, 101, 100, 32, 100,
            101, 102, 108, 97, 116, 101, 32, 119, 111, 114, 108, 100, 33,
        ];
        assert_eq!(
            decompress_deflate(&stored_hello).unwrap(),
            b"hello stored deflate world!"
        );
        let fixed_short = [
            203, 72, 205, 201, 201, 87, 72, 203, 172, 72, 77, 81, 200, 40, 77, 75, 203, 77, 204,
            83, 200, 192, 34, 102, 104, 100, 108, 98, 10, 0,
        ];
        assert_eq!(
            decompress_deflate(&fixed_short).unwrap(),
            b"hello fixed huffman hello fixed huffman 12345"
        );
        let dynamic_zlib_raw = concat!(
            "k0 = alpha beta gamma delta epsilon zeta eta theta!\n",
            "k1 = alpha beta gamma delta kappa lambda mu nu xi!\n",
            "k2 = omicron pi rho sigma tau upsilon phi chi psi omega!\n",
            "k3 = alpha gamma epsilon eta iota lambda nu omicron rho tau phi psi!\n",
            "k4 = beta delta zeta theta kappa mu xi pi sigma upsilon chi omega!\n",
            "k5 = alpha beta delta epsilon zeta theta kappa lambda mu nu xi pi!\n",
        );
        let dynamic_zlib = [
            117, 144, 75, 14, 195, 32, 12, 5, 247, 57, 197, 235, 13, 250, 93, 246, 48, 78, 130,
            130, 21, 8, 40, 1, 169, 202, 233, 107, 151, 16, 181, 85, 187, 48, 2, 129, 231, 141, 25,
            143, 184, 131, 92, 180, 132, 214, 36, 194, 64, 222, 19, 122, 227, 100, 111, 226, 194,
            46, 76, 88, 245, 66, 43, 89, 89, 15, 205, 120, 250, 223, 51, 82, 140, 4, 71, 190, 237,
            9, 62, 99, 202, 120, 176, 180, 156, 165, 37, 120, 238, 102, 225, 69, 198, 108, 3, 22,
            30, 164, 45, 81, 70, 222, 130, 162, 101, 116, 82, 114, 148, 199, 102, 208, 172, 203,
            158, 85, 98, 170, 148, 6, 115, 72, 123, 150, 4, 85, 190, 194, 21, 27, 11, 74, 32, 87,
            129, 188, 84, 139, 228, 186, 15, 179, 249, 122, 181, 84, 175, 226, 84, 125, 212, 165,
            122, 220, 62, 103, 254, 241, 67, 239, 192, 175, 15, 16, 244, 161, 121, 2,
        ];
        assert_eq!(dynamic_zlib[0] & 7, 5, "vector must be BFINAL=1 BTYPE=10");
        assert_eq!(
            decompress_deflate(&dynamic_zlib).unwrap(),
            dynamic_zlib_raw.as_bytes()
        );
        // RFC 1951 §3.2.7: 0-code distance tree, single-length-1 distance tree, cross-table CL RLE.
        let zero_dist_tree = [5, 192, 1, 9, 0, 0, 0, 128, 160, 109, 245, 127, 148, 116, 3];
        assert_eq!(decompress_deflate(&zero_dist_tree).unwrap(), b"ABAB");
        let single_dist_tree = [13, 192, 1, 9, 0, 0, 0, 128, 160, 109, 253, 63, 149, 198];
        assert_eq!(decompress_deflate(&single_dist_tree).unwrap(), b"AAAA");
        let cross_table_rle = [13, 195, 5, 1, 0, 0, 0, 128, 160, 109, 254, 63, 133, 213, 0];
        assert_eq!(decompress_deflate(&cross_table_rle).unwrap(), b"AAAA");
        // Non-byte-aligned stored block (after a 10-bit non-final fixed EOB block) + zero-len stored block.
        let non_aligned_stored = [
            0x02, 0x00, 0x00, 0x00, 0xff, 0xff, 0x01, 0x02, 0x00, 0xfd, 0xff, b'o', b'k',
        ];
        assert_eq!(decompress_deflate(&non_aligned_stored).unwrap(), b"ok");

        // 10. Malformed and bomb rejection tests (AC2):
        struct Bits {
            out: Vec<u8>,
            acc: u64,
            n: u32,
        }
        impl Bits {
            fn new() -> Self {
                Self {
                    out: Vec::new(),
                    acc: 0,
                    n: 0,
                }
            }
            fn push(&mut self, val: u32, bits: u32) {
                self.acc |= (val as u64 & ((1u64 << bits) - 1)) << self.n;
                self.n += bits;
                while self.n >= 8 {
                    self.out.push((self.acc & 0xff) as u8);
                    self.acc >>= 8;
                    self.n -= 8;
                }
            }
            fn finish(mut self) -> Vec<u8> {
                if self.n > 0 {
                    self.out.push((self.acc & 0xff) as u8);
                }
                self.out
            }
        }

        // a) Empty / truncated stream.
        assert!(decompress_deflate(&[]).is_err());
        assert!(decompress_deflate(&[0x01, 0x02, 0x00]).is_err());
        // b) Missing BFINAL (non-final stored block then EOF).
        assert!(decompress_deflate(&[0x00, 0x00, 0x00, 0xff, 0xff]).is_err());
        // c) Reserved block type btype=3.
        assert!(decompress_deflate(&[0x07]).is_err());
        // d) Stored LEN != !NLEN.
        assert!(decompress_deflate(&[0x01, 0x02, 0x00, 0x00, 0x00, b'a', b'b']).is_err());
        // e) HLIT > 29 (hlit_raw = 30 -> 287 symbols > 286).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(2, 2);
            b.push(30, 5);
            b.push(0, 5);
            b.push(0, 4);
            b.push(0, 12);
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // f) HDIST > 29 (hdist_raw = 30 -> 31 symbols > 30).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(2, 2);
            b.push(0, 5);
            b.push(30, 5);
            b.push(0, 4);
            b.push(0, 12);
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // g) Missing EOB (litlen[256] == 0): litlen[65]=1, litlen[66]=1, litlen[256]=0.
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(2, 2);
            b.push(0, 5); // hlit=257
            b.push(0, 5); // hdist=1
            b.push(14, 4); // hclen=18
            let cl_order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1];
            for s in cl_order {
                let l = match s {
                    18 => 1,
                    0 | 1 => 2,
                    _ => 0,
                };
                b.push(l, 3);
            }
            b.push(0, 1);
            b.push(65 - 11, 7); // 0..64 = 0
            b.push(0b11, 2); // 65 = len 1
            b.push(0b11, 2); // 66 = len 1
            b.push(0, 1);
            b.push(138 - 11, 7); // 67..204 = 0
            b.push(0, 1);
            b.push(52 - 11, 7); // 205..256 = 0 (256=EOB is 0!)
            b.push(0b01, 2); // dist[0] = 0
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // h) Oversubscribed CL tree (3 codes of length 1).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(2, 2);
            b.push(0, 5);
            b.push(0, 5);
            b.push(0, 4); // hclen=4
            b.push(1, 3);
            b.push(1, 3);
            b.push(1, 3);
            b.push(0, 3);
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // i) Illegal incomplete CL tree (single code of length 2 -> unused space > 0).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(2, 2);
            b.push(0, 5);
            b.push(0, 5);
            b.push(0, 4); // hclen=4
            b.push(2, 3);
            b.push(0, 3);
            b.push(0, 3);
            b.push(0, 3);
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // j) Code-length repeat 16 at index 0 (no previous length).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(2, 2);
            b.push(0, 5);
            b.push(0, 5);
            b.push(0, 4); // hclen=4: [16, 17, 18, 0]
            b.push(1, 3); // sym 16 -> 0 (1b)
            b.push(0, 3);
            b.push(0, 3);
            b.push(1, 3); // sym 0 -> 1 (1b)
            b.push(0, 1); // emit sym 16 at index 0!
            b.push(0, 2); // extra
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // k) RLE overflow past hlit + hdist (258 total, emit 138 + 138 = 276).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(2, 2);
            b.push(0, 5); // hlit=257
            b.push(0, 5); // hdist=1 -> total 258
            b.push(0, 4); // hclen=4: [16, 17, 18, 0]
            b.push(0, 3);
            b.push(0, 3);
            b.push(1, 3); // sym 18 -> 0 (1b)
            b.push(1, 3); // sym 0 -> 1 (1b)
            b.push(0, 1);
            b.push(127, 7); // 138 zeros
            b.push(0, 1);
            b.push(127, 7); // +138 = 276 > 258!
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // l) Fixed-Huffman illegal lit/len symbols 286 and 287 (8-bit codes 0b11000110 and 0b11000111).
        for sym_code in [0b1100_0110u32, 0b1100_0111u32] {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(1, 2); // fixed
            let rev8 = (sym_code as u8).reverse_bits() as u32;
            b.push(rev8, 8);
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // m) Fixed-Huffman illegal distance symbols 30 and 31 (5-bit codes 30 and 31).
        for dist_sym in [30u32, 31u32] {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(1, 2); // fixed
            b.push((113u8).reverse_bits() as u32, 8); // 'A'
            b.push(0b100_0000, 7); // sym 257 (len=3)
            let rev5 = ((dist_sym as u8).reverse_bits() >> 3) as u32;
            b.push(rev5, 5);
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // n) Distance exceeding output length (dist=2 when only 1 byte emitted).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(1, 2); // fixed
            b.push((113u8).reverse_bits() as u32, 8); // 'A'
            b.push(0b100_0000, 7); // sym 257 (len=3)
            b.push((1u8.reverse_bits() >> 3) as u32, 5); // dist sym 1 => dist=2 > out.len()=1
            assert!(decompress_deflate(&b.finish()).is_err());
        }
        // o) Trailing unconsumed bytes after final block.
        assert!(decompress_deflate(&[1, 0, 0, 255, 255, 0x00]).is_err());
        // p) Stored >64 MiB bomb (rejected cleanly without exceeding MAX_OUT).
        {
            let mut stored_bomb = Vec::new();
            let block_len: u16 = 65_535;
            let nlen: u16 = !block_len;
            for i in 0..1026 {
                stored_bomb.push(if i == 1025 { 1 } else { 0 });
                stored_bomb.extend_from_slice(&block_len.to_le_bytes());
                stored_bomb.extend_from_slice(&nlen.to_le_bytes());
                stored_bomb.resize(stored_bomb.len() + block_len as usize, b'x');
            }
            assert!(decompress_deflate(&stored_bomb).is_err());
        }
        // q) Compressed >64 MiB bomb (small DEFLATE stream expanding past 64 MiB).
        {
            let mut b = Bits::new();
            b.push(1, 1);
            b.push(1, 2); // fixed
            b.push((113u8).reverse_bits() as u32, 8); // 'A'
            let sym285_rev = (197u8).reverse_bits() as u32;
            for _ in 0..265_000 {
                b.push(sym285_rev, 8);
                b.push(0, 5); // dist sym 0 -> dist=1
            }
            b.push(0, 7); // EOB
            assert!(decompress_deflate(&b.finish()).is_err());
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn test_deflate_bidirectional_node_zlib_interop() {
        use crate::target::deflate::{compress_deflate, decompress_deflate};

        let samples: Vec<Vec<u8>> = vec![
            b"".to_vec(),
            b"short".to_vec(),
            vec![b'Q'; 5000],
            "k0 = Hallo { $n }\nk1 = မင်္ဂလာပါ { $n }\nk2 = 你好 { $n }\n"
                .repeat(120)
                .into_bytes(),
            (0u32..40_000)
                .map(|i| (i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) >> 24) as u8)
                .collect(),
        ];

        let dir = TestDirectory::new("deflate-node-interop");
        fs::create_dir_all(dir.path()).unwrap();

        // Direction 1: our compress_deflate -> Node zlib.inflateRawSync.
        for (idx, raw) in samples.iter().enumerate() {
            let compressed = compress_deflate(raw).unwrap();
            let raw_path = dir.path().join(format!("raw_{idx}.bin"));
            let comp_path = dir.path().join(format!("comp_{idx}.deflate"));
            fs::write(&raw_path, raw).unwrap();
            fs::write(&comp_path, &compressed).unwrap();
            let out = Command::new("node")
                .arg("-e")
                .arg(
                    "import fs from 'node:fs'; import zlib from 'node:zlib'; \
                     const raw = fs.readFileSync(process.argv[1]); \
                     const comp = fs.readFileSync(process.argv[2]); \
                     const dec = zlib.inflateRawSync(comp); \
                     if (!dec.equals(raw)) process.exit(2);",
                )
                .arg(&raw_path)
                .arg(&comp_path)
                .output()
                .expect("spawn node for inflateRawSync");
            assert!(
                out.status.success(),
                "node inflateRawSync rejected sample {idx}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }

        // Direction 2: Node zlib.deflateRawSync (levels 0, 1, 6, 9, Z_FIXED, Z_HUFFMAN_ONLY) -> our decompress_deflate.
        for (idx, raw) in samples.iter().enumerate() {
            let raw_path = dir.path().join(format!("raw_{idx}.bin"));
            for mode in ["l0", "l1", "l6", "l9", "fixed", "huff"] {
                let comp_path = dir.path().join(format!("node_{idx}_{mode}.deflate"));
                let out = Command::new("node")
                    .arg("-e")
                    .arg(
                        "import fs from 'node:fs'; import zlib from 'node:zlib'; \
                         const raw = fs.readFileSync(process.argv[1]); \
                         const mode = process.argv[2]; \
                         const opts = mode === 'l0' ? { level: 0 } \
                           : mode === 'l1' ? { level: 1 } \
                           : mode === 'l6' ? { level: 6 } \
                           : mode === 'l9' ? { level: 9 } \
                           : mode === 'fixed' ? { strategy: zlib.constants.Z_FIXED } \
                           : { strategy: zlib.constants.Z_HUFFMAN_ONLY }; \
                         fs.writeFileSync(process.argv[3], zlib.deflateRawSync(raw, opts));",
                    )
                    .arg(&raw_path)
                    .arg(mode)
                    .arg(&comp_path)
                    .output()
                    .expect("spawn node for deflateRawSync");
                assert!(
                    out.status.success(),
                    "node deflateRawSync failed on sample {idx} mode {mode}: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
                let node_bytes = fs::read(&comp_path).unwrap();
                let decoded = decompress_deflate(&node_bytes).unwrap_or_else(|()| {
                    panic!("decompress_deflate failed for sample {idx} mode {mode}")
                });
                assert_eq!(
                    decoded, *raw,
                    "round-trip mismatch for sample {idx} mode {mode}"
                );
            }
        }
    }

    #[test]
    fn test_rust_api_structure_table_driven_and_single_deflate_embed() {
        use crate::target::deflate::decompress_deflate;

        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_rust_api_structure");
        let out_dir = owned_out_dir.path();
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            out_dir,
        )
        .unwrap();

        let bundle_dir = out_dir.join("rust/target-operator");
        let api_rs = fs::read_to_string(bundle_dir.join("api.rs")).unwrap();
        assert!(
            api_rs.contains("fn prepare_message("),
            "generated api.rs must provide a single table-driven fn prepare_message"
        );
        assert_eq!(
            api_rs.matches("fn prepare_").count(),
            1,
            "generated api.rs must use table-driven prepare_message with zero per-message fn prepare_* functions"
        );
        assert!(
            !api_rs.contains("include_str!"),
            "generated api.rs must embed compressed .ftl.deflate via include_bytes!, not raw include_str!"
        );
        assert!(
            !api_rs.contains(".ftl.lz4"),
            "generated api.rs must not reference legacy .ftl.lz4 artifacts"
        );
        let deflate_embeds = api_rs.matches(".ftl.deflate").count();
        let locale_count = catalog.registry.locales.len();
        assert!(
            deflate_embeds >= 1 && deflate_embeds <= locale_count,
            "expected at most one .ftl.deflate embed per locale (found {deflate_embeds}, locales {locale_count})"
        );
        // Raw .ftl remains on disk alongside .ftl.deflate for inspection and locale discovery.
        assert!(bundle_dir.join("en-x-synth.ftl").is_file());
        assert!(bundle_dir.join("en-x-synth.ftl.deflate").is_file());
        assert!(!bundle_dir.join("en-x-synth.ftl.lz4").exists());
        // Embedded .ftl.deflate decodes to compact k{i} / k{i}v{j} keys.
        let compact_bytes =
            decompress_deflate(&fs::read(bundle_dir.join("en-x-synth.ftl.deflate")).unwrap())
                .unwrap();
        let compact_ftl = String::from_utf8(compact_bytes).unwrap();
        assert!(compact_ftl.contains("k0 = "));
        assert!(
            !compact_ftl.contains("m73796e74682e"),
            "compressed Rust FTL must use compact keys rather than hex resource keys"
        );
    }

    #[test]
    fn test_classic_compact_keys_and_esm_hex_keys_pin() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_classic_compact_esm_hex");
        let out_dir = owned_out_dir.path();
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Classic, Target::Esm],
            out_dir,
        )
        .unwrap();

        let classic_js =
            fs::read_to_string(out_dir.join("classic/target-operator/api.js")).unwrap();
        assert!(
            classic_js.is_ascii(),
            "classic api.js must remain pure ASCII"
        );
        assert!(
            classic_js.contains("k0 = "),
            "classic api.js must embed compact k{{i}} FTL keys"
        );
        assert!(
            !classic_js.contains("m73796e74682e"),
            "classic api.js must not embed hex m<hex> resource keys"
        );
        assert!(
            classic_js.contains("synth.notes.anchor"),
            "classic api.js messageIds must preserve dotted message IDs"
        );

        let esm_mjs = fs::read_to_string(out_dir.join("esm/target-operator/api.mjs")).unwrap();
        let esm_ftl =
            fs::read_to_string(out_dir.join("esm/target-operator/en-x-synth.ftl")).unwrap();
        assert!(
            esm_mjs.contains("m73796e74682e") && esm_ftl.contains("m73796e74682e"),
            "ESM target must retain its m<hex> key scheme"
        );
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn test_reordered_enum_branches_compact_keys_rust_and_classic() {
        let cat_dir = Path::new("fixtures/targets");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let loc_entry = catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en-x-synth")
            .unwrap()
            .clone();

        // Branches appear in REVERSE order relative to selector.enum_values (["first", "second", "third"]).
        let mut translations = std::collections::HashMap::new();
        translations.insert(
            "en-x-synth".to_string(),
            crate::admit::ParsedMessage {
                id: "synth.test.reorder".to_string(),
                selector_var: Some("kind".to_string()),
                branches: vec![
                    crate::model::Branch {
                        key: Some("third".to_string()),
                        default: false,
                        pattern: vec![crate::model::PatternElement {
                            kind: crate::model::ElementKind::Text,
                            value: "branch-third".to_string(),
                        }],
                    },
                    crate::model::Branch {
                        key: Some("second".to_string()),
                        default: true,
                        pattern: vec![crate::model::PatternElement {
                            kind: crate::model::ElementKind::Text,
                            value: "branch-second".to_string(),
                        }],
                    },
                    crate::model::Branch {
                        key: Some("first".to_string()),
                        default: false,
                        pattern: vec![crate::model::PatternElement {
                            kind: crate::model::ElementKind::Text,
                            value: "branch-first".to_string(),
                        }],
                    },
                ],
            },
        );
        let bundle = crate::target::model::TargetBundle {
            id: "reorder-app".to_string(),
            locales: vec![loc_entry],
            messages: vec![crate::target::model::TargetMessage {
                id: "synth.test.reorder".to_string(),
                resource_key: "mreorder".to_string(),
                meta: crate::metadata::MessageMetadata {
                    description: "Reordered enum branches".to_string(),
                    context: "Test".to_string(),
                    surfaces: vec!["test".to_string()],
                    bundles: vec!["reorder-app".to_string()],
                    arguments: vec![crate::model::ArgumentSpec {
                        name: "kind".to_string(),
                        arg_type: crate::vocab::ScalarType::String,
                        numeric_style: None,
                        min: None,
                        max: None,
                    }],
                    format_intent: crate::vocab::FormatIntent::Enum,
                    selector: Some(crate::model::SelectorSpec {
                        name: "kind".to_string(),
                        selector_type: "enum".to_string(),
                        enum_values: vec![
                            "first".to_string(),
                            "second".to_string(),
                            "third".to_string(),
                        ],
                        enum_default: Some("second".to_string()),
                    }),
                    protected_slots: vec![],
                    source_revision: "".to_string(),
                    max_length: 100,
                    risk: crate::vocab::Risk::Routine,
                    auto_merge: false,
                    approval: None,
                    webextension: false,
                },
                translations,
            }],
        };

        let owned_out = TestDirectory::new("test_reordered_enum_compact");
        let out_dir = owned_out.path();
        crate::target::rust::generate_rust_target(&bundle, out_dir).unwrap();
        crate::target::classic::generate_classic_target(
            &bundle,
            out_dir,
            Path::new("vendor/fluent-js"),
        )
        .unwrap();

        // 1. Verify Rust target compiles and resolves every enum value + default fallback accurately.
        let rlib = find_fluent_bundle_rlib().expect("fluent_bundle rlib must exist in deps");
        let rust_dir = out_dir.join("rust/reorder-app");
        let runner_src = r#"
mod api;
use api::*;
fn main() {
    assert_eq!(render_dotted("en-x-synth", "synth.test.reorder", &[("kind", Value::String("first"))]).unwrap(), "branch-first");
    assert_eq!(render_dotted("en-x-synth", "synth.test.reorder", &[("kind", Value::String("second"))]).unwrap(), "branch-second");
    assert_eq!(render_dotted("en-x-synth", "synth.test.reorder", &[("kind", Value::String("third"))]).unwrap(), "branch-third");
    assert_eq!(render_dotted("en-x-synth", "synth.test.reorder", &[("kind", Value::String("other"))]).unwrap(), "branch-second");
}
"#;
        let runner_rs = rust_dir.join("main.rs");
        fs::write(&runner_rs, runner_src.as_bytes()).unwrap();
        let bin_path = rust_dir.join("reorder_bin");
        let compile = Command::new("rustc")
            .arg("--edition=2024")
            .arg("-D")
            .arg("warnings")
            .arg("-L")
            .arg(rlib.parent().unwrap())
            .arg("--extern")
            .arg(format!("fluent_bundle={}", rlib.display()))
            .arg("-o")
            .arg(&bin_path)
            .arg(&runner_rs)
            .output()
            .expect("invoke rustc for reordered enum test");
        assert!(
            compile.status.success(),
            "rustc failed:\n{}",
            String::from_utf8_lossy(&compile.stderr)
        );
        let exec = Command::new(&bin_path).output().expect("run reorder_bin");
        assert!(
            exec.status.success(),
            "reorder_bin failed:\n{}",
            String::from_utf8_lossy(&exec.stderr)
        );

        // 2. Verify Classic JS target resolves every enum value + default fallback accurately.
        let classic_api = out_dir.join("classic/reorder-app/api.js");
        let node_out = Command::new("node")
            .arg("-e")
            .arg(
                "import fs from 'node:fs'; import vm from 'node:vm'; import assert from 'node:assert/strict'; \
                 const ctx = { globalThis: {} }; ctx.globalThis = ctx; \
                 vm.runInNewContext(fs.readFileSync(process.argv[1], 'utf8'), ctx); \
                 const api = ctx.SolstoneI18nBundles['reorder-app']; \
                 assert.equal(api.render('en-x-synth', 'synth.test.reorder', [['kind', 'first']]), 'branch-first'); \
                 assert.equal(api.render('en-x-synth', 'synth.test.reorder', [['kind', 'second']]), 'branch-second'); \
                 assert.equal(api.render('en-x-synth', 'synth.test.reorder', [['kind', 'third']]), 'branch-third'); \
                 assert.equal(api.render('en-x-synth', 'synth.test.reorder', [['kind', 'other']]), 'branch-second');",
            )
            .arg(&classic_api)
            .output()
            .expect("run node classic reordered enum check");
        assert!(
            node_out.status.success(),
            "classic reordered enum check failed:\n{}",
            String::from_utf8_lossy(&node_out.stderr)
        );
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn test_rust_runtime_contract_expected_json_precedence_and_inline_selectors() {
        let cat_dir = Path::new("fixtures/runtime-contract");
        let catalog =
            LoadedCatalog::load_and_validate(cat_dir, Channel::Development, None).unwrap();
        let owned_out_dir = TestDirectory::new("test_rust_runtime_contract");
        let out_dir = owned_out_dir.path();
        publish(
            &catalog,
            Channel::Development,
            None,
            &[Target::Rust],
            out_dir,
        )
        .unwrap();

        let expected_path = cat_dir.join("expected-rust.json");
        let expected_doc: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&expected_path).unwrap()).unwrap();
        let cases = expected_doc["cases"].as_array().unwrap();

        let mut runner = String::from("mod api;\nuse api::*;\n\nfn main() {\n");
        let mut float_conversion_rejects = 0usize;
        let mut boolean_string_type_case = 0usize;

        for (case_idx, case) in cases.iter().enumerate() {
            let locale = case["locale"].as_str().unwrap();
            let msg_id = case["message_id"].as_str().unwrap();
            let args = case["arguments"].as_array().unwrap();
            let expected_err = case
                .get("expected_error")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);

            let mut arg_exprs = Vec::new();
            let mut unrepresentable_float = false;
            for pair in args {
                let arr = pair.as_array().unwrap();
                let name = arr[0].as_str().unwrap();
                let raw_val = &arr[1];
                let expr = if let Some(s) = raw_val.as_str() {
                    if msg_id == "synth.notes.mixedprobe" && name == "open" && s == "true" {
                        boolean_string_type_case += 1;
                    }
                    format!("({name:?}, Value::String({s:?}))")
                } else if let Some(b) = raw_val.as_bool() {
                    format!("({name:?}, Value::Boolean({b}))")
                } else if let Some(obj) = raw_val.as_object() {
                    let ty = obj["type"].as_str().unwrap();
                    let num = &obj["value"];
                    if let Some(i) = num.as_i64() {
                        match ty {
                            "integer" => format!("({name:?}, Value::Integer({i}_i64))"),
                            "cardinal" => format!("({name:?}, Value::Cardinal({i}_i64))"),
                            other => panic!("unexpected numeric wrapper type {other}"),
                        }
                    } else {
                        assert!(
                            expected_err,
                            "case {case_idx} has non-integer JSON value {num} but expected_error is false"
                        );
                        unrepresentable_float = true;
                        float_conversion_rejects += 1;
                        break;
                    }
                } else {
                    panic!("unexpected argument JSON in case {case_idx}: {raw_val}");
                };
                arg_exprs.push(expr);
            }

            if unrepresentable_float {
                continue;
            }

            let args_literal = format!("&[{}]", arg_exprs.join(", "));
            if expected_err {
                if msg_id == "synth.notes.mixedprobe"
                    && args
                        .iter()
                        .any(|p| p[0].as_str() == Some("open") && p[1].as_str() == Some("true"))
                {
                    runner.push_str(&format!(
                        "    assert_eq!(render_dotted({locale:?}, {msg_id:?}, {args_literal}), Err(RenderError::InvalidArgumentType(\"open\".to_string())), \"case {case_idx}\");\n"
                    ));
                } else {
                    runner.push_str(&format!(
                        "    assert!(render_dotted({locale:?}, {msg_id:?}, {args_literal}).is_err(), \"case {case_idx} expected error\");\n"
                    ));
                }
            } else {
                let expected_text = case["expected"].as_str().unwrap();
                runner.push_str(&format!(
                    "    assert_eq!(render_dotted({locale:?}, {msg_id:?}, {args_literal}).unwrap(), {expected_text:?}, \"case {case_idx}\");\n"
                ));
            }
        }

        // Verify exact counts of special expected-rust.json fixtures.
        assert_eq!(
            float_conversion_rejects, 2,
            "expected exactly two non-integer float fixtures (1.25 and 1.5)"
        );
        assert_eq!(
            boolean_string_type_case, 1,
            "expected boolean string negative case (\"open\", \"true\") to execute in compiled api.rs"
        );

        // Explicit error precedence: DuplicateArgument -> UnknownLocale -> UnknownArgument -> declaration-order arg checks.
        runner.push_str(
            r#"
    // DuplicateArgument precedes UnknownLocale and UnknownArgument.
    assert_eq!(
        render_dotted("zz-QQ", "synth.notes.mixedprobe", &[("dup", Value::Integer(1)), ("dup", Value::Integer(2))]),
        Err(RenderError::DuplicateArgument("dup".to_string()))
    );
    // UnknownLocale precedes UnknownArgument and MissingArgument.
    assert_eq!(
        render_dotted("zz-QQ", "synth.notes.mixedprobe", &[("bogus", Value::Integer(1))]),
        Err(RenderError::UnknownLocale)
    );
    // UnknownArgument precedes MissingArgument.
    assert_eq!(
        render_dotted("en-x-synth", "synth.notes.mixedprobe", &[("bogus", Value::Integer(1))]),
        Err(RenderError::UnknownArgument("bogus".to_string()))
    );
    // Declaration-order MissingArgument / InvalidArgumentType / OutOfRange (mixedprobe declares: name, open, n).
    assert_eq!(
        render_dotted("en-x-synth", "synth.notes.mixedprobe", &[("open", Value::Boolean(true)), ("name", Value::String("ok"))]),
        Err(RenderError::MissingArgument("n".to_string()))
    );
    assert_eq!(
        render_dotted("en-x-synth", "synth.notes.mixedprobe", &[("n", Value::Integer(9007199254740992)), ("open", Value::String("bad")), ("name", Value::String("ok"))]),
        Err(RenderError::InvalidArgumentType("open".to_string()))
    );
    assert_eq!(
        render_dotted("en-x-synth", "synth.notes.mixedprobe", &[("n", Value::Integer(9007199254740992)), ("open", Value::Boolean(true)), ("name", Value::String("ok"))]),
        Err(RenderError::OutOfRange("n".to_string()))
    );
    // Enum unknown variant falls back to default_key.
    assert_eq!(
        render_dotted("en-x-synth", "synth.notes.enumprobe", &[("a-b", Value::String("not-listed")), ("a_b", Value::String("second"))]).unwrap(),
        "upper \u{2068}not-listed\u{2069} / \u{2068}second\u{2069}"
    );
}
"#,
        );

        let bundle_dir = out_dir.join("rust/synth-app");
        let runner_rs = bundle_dir.join("main.rs");
        fs::write(&runner_rs, runner.as_bytes()).unwrap();
        let bin_path = bundle_dir.join("runtime_contract_bin");
        let rlib = find_fluent_bundle_rlib().expect("fluent_bundle rlib must exist in deps");
        let deps_dir = rlib.parent().unwrap();
        let compile = Command::new("rustc")
            .arg("--edition=2024")
            .arg("-D")
            .arg("warnings")
            .arg("-L")
            .arg(deps_dir)
            .arg("--extern")
            .arg(format!("fluent_bundle={}", rlib.display()))
            .arg("-o")
            .arg(&bin_path)
            .arg(&runner_rs)
            .output()
            .expect("invoke rustc for runtime-contract");
        assert!(
            compile.status.success(),
            "rustc failed:\n{}",
            String::from_utf8_lossy(&compile.stderr)
        );
        let exec = Command::new(&bin_path)
            .output()
            .expect("execute runtime-contract binary");
        assert!(
            exec.status.success(),
            "runtime-contract binary failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&exec.stdout),
            String::from_utf8_lossy(&exec.stderr)
        );

        // Multi-quantity inline_selectors cardinal message test (compiling real targets catalog).
        let targets_catalog = LoadedCatalog::load_and_validate(
            Path::new("fixtures/targets"),
            Channel::Development,
            None,
        )
        .unwrap();
        let loc_en = targets_catalog
            .registry
            .locales
            .iter()
            .find(|l| l.tag == "en-x-synth")
            .unwrap()
            .clone();
        let mut translations = std::collections::HashMap::new();
        let inline_ftl = "synth.test.two = { $a ->\n    [one] one { $a } and { $b ->\n        [one] one { $b }\n       *[other] many { $b }\n    }\n   *[other] many { $a } and { $b ->\n        [one] one { $b }\n       *[other] many { $b }\n    }\n}\n";
        let parsed = crate::admit::parse_ftl_resource(inline_ftl, "en-x-synth").unwrap();
        translations.insert(
            "en-x-synth".to_string(),
            parsed.messages.get("synth.test.two").unwrap().clone(),
        );
        let inline_bundle = crate::target::model::TargetBundle {
            id: "inline-plural-app".to_string(),
            locales: vec![loc_en],
            messages: vec![crate::target::model::TargetMessage {
                id: "synth.test.two".to_string(),
                resource_key: "mtwo".to_string(),
                meta: crate::metadata::MessageMetadata {
                    description: "Two cardinals".to_string(),
                    context: "Test".to_string(),
                    surfaces: vec!["test".to_string()],
                    bundles: vec!["inline-plural-app".to_string()],
                    arguments: vec![
                        crate::model::ArgumentSpec {
                            name: "a".to_string(),
                            arg_type: crate::vocab::ScalarType::Cardinal,
                            numeric_style: None,
                            min: None,
                            max: None,
                        },
                        crate::model::ArgumentSpec {
                            name: "b".to_string(),
                            arg_type: crate::vocab::ScalarType::Cardinal,
                            numeric_style: None,
                            min: None,
                            max: None,
                        },
                    ],
                    format_intent: crate::vocab::FormatIntent::Cardinal,
                    selector: Some(crate::model::SelectorSpec {
                        name: "a".to_string(),
                        selector_type: "cardinal".to_string(),
                        enum_values: vec![],
                        enum_default: None,
                    }),
                    protected_slots: vec![],
                    source_revision: "".to_string(),
                    max_length: 120,
                    risk: crate::vocab::Risk::Routine,
                    auto_merge: false,
                    approval: None,
                    webextension: false,
                },
                translations,
            }],
        };
        crate::target::rust::generate_rust_target(&inline_bundle, out_dir).unwrap();
        let inline_dir = out_dir.join("rust/inline-plural-app");
        let inline_runner = r#"
mod api;
use api::*;

fn main() {
    let r11 = render_dotted_with_options("en-x-synth", "synth.test.two", &[("a", Value::Cardinal(1)), ("b", Value::Cardinal(1))], false).unwrap();
    assert_eq!(r11, "one 1 and one 1");
    let r12 = render_dotted_with_options("en-x-synth", "synth.test.two", &[("a", Value::Cardinal(1)), ("b", Value::Cardinal(2))], false).unwrap();
    assert_eq!(r12, "one 1 and many 2");
    let r21 = render_dotted_with_options("en-x-synth", "synth.test.two", &[("a", Value::Cardinal(2)), ("b", Value::Cardinal(1))], false).unwrap();
    assert_eq!(r21, "many 2 and one 1");
    let r25 = render_dotted_with_options("en-x-synth", "synth.test.two", &[("a", Value::Cardinal(2)), ("b", Value::Cardinal(5))], false).unwrap();
    assert_eq!(r25, "many 2 and many 5");
}
"#;
        let inline_rs = inline_dir.join("main.rs");
        fs::write(&inline_rs, inline_runner.as_bytes()).unwrap();
        let inline_bin = inline_dir.join("inline_bin");
        let compile_inline = Command::new("rustc")
            .arg("--edition=2024")
            .arg("-D")
            .arg("warnings")
            .arg("-L")
            .arg(deps_dir)
            .arg("--extern")
            .arg(format!("fluent_bundle={}", rlib.display()))
            .arg("-o")
            .arg(&inline_bin)
            .arg(&inline_rs)
            .output()
            .expect("invoke rustc for inline_selectors");
        assert!(
            compile_inline.status.success(),
            "rustc inline_selectors failed:\n{}",
            String::from_utf8_lossy(&compile_inline.stderr)
        );
        let exec_inline = Command::new(&inline_bin)
            .output()
            .expect("execute inline_selectors binary");
        assert!(
            exec_inline.status.success(),
            "inline_selectors binary failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&exec_inline.stdout),
            String::from_utf8_lossy(&exec_inline.stderr)
        );

        // Corrupt UTF-8 and corrupt DEFLATE bytes inside .ftl.deflate: argument errors must
        // still precede FormatFailed, and valid arguments must surface RenderError::FormatFailed.
        for (label, payload) in [
            ("bad-utf8", vec![0x01, 0x02, 0x00, 0xfd, 0xff, 0xff, 0xfe]),
            ("bad-deflate", vec![0xff, 0xff]),
        ] {
            let bad_dir = out_dir.join(format!("rust/inline-plural-app-{label}"));
            fs::create_dir_all(&bad_dir).unwrap();
            fs::copy(inline_dir.join("api.rs"), bad_dir.join("api.rs")).unwrap();
            fs::write(bad_dir.join("en-x-synth.ftl.deflate"), &payload).unwrap();
            let bad_runner = r#"
mod api;
use api::*;

fn main() {
    // Argument validation precedes bundle FormatFailed.
    assert_eq!(
        render_dotted("en-x-synth", "synth.test.two", &[("a", Value::Cardinal(1))]),
        Err(RenderError::MissingArgument("b".to_string()))
    );
    assert_eq!(
        render_dotted("en-x-synth", "synth.test.two", &[("a", Value::String("x")), ("b", Value::Cardinal(1))]),
        Err(RenderError::InvalidArgumentType("a".to_string()))
    );
    // Valid arguments surface FormatFailed from corrupt compressed FTL or invalid UTF-8.
    assert_eq!(
        render_dotted("en-x-synth", "synth.test.two", &[("a", Value::Cardinal(1)), ("b", Value::Cardinal(1))]),
        Err(RenderError::FormatFailed)
    );
}
"#;
            let bad_rs = bad_dir.join("main.rs");
            fs::write(&bad_rs, bad_runner.as_bytes()).unwrap();
            let bad_bin = bad_dir.join("bad_bin");
            let compile_bad = Command::new("rustc")
                .arg("--edition=2024")
                .arg("-D")
                .arg("warnings")
                .arg("-L")
                .arg(deps_dir)
                .arg("--extern")
                .arg(format!("fluent_bundle={}", rlib.display()))
                .arg("-o")
                .arg(&bad_bin)
                .arg(&bad_rs)
                .output()
                .expect("invoke rustc for corrupt-deflate test");
            assert!(
                compile_bad.status.success(),
                "rustc {label} failed:\n{}",
                String::from_utf8_lossy(&compile_bad.stderr)
            );
            let exec_bad = Command::new(&bad_bin)
                .output()
                .expect("execute corrupt-deflate binary");
            assert!(
                exec_bad.status.success(),
                "{label} binary failed:\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&exec_bad.stdout),
                String::from_utf8_lossy(&exec_bad.stderr)
            );
        }
    }
}
