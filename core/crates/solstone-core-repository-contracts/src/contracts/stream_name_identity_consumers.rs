// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use syn::visit::Visit;

const TARGETS: &[&str] = &[
    "read_stream_record",
    "repair_stream_tail_from_markers",
    "self_heal_stream_tails",
    "advance_unbound_stream",
    "advance_unbound_stream_checked",
    "inspect_stream",
    "rebuild_streams",
    "relocate_segment",
    "relocate_segment_for",
    "is_tail",
    "list_stream_records_tolerant",
    "list_stream_records",
    "list_stream_records_fresh",
    "place_returned_tail",
    "put_back_in_stream",
];

struct TargetIdentVisitor<'a> {
    targets: &'a [&'a str],
    hits: Vec<String>,
}

impl TargetIdentVisitor<'_> {
    fn record_identifier(&mut self, raw: &str) {
        let normalized = raw.strip_prefix("r#").unwrap_or(raw);
        if self.targets.contains(&normalized) {
            self.hits.push(normalized.to_owned());
        }
    }

    fn visit_opaque_token_stream(&mut self, tokens: proc_macro2::TokenStream) {
        for token in tokens {
            match token {
                proc_macro2::TokenTree::Ident(ident) => {
                    self.record_identifier(&ident.to_string());
                }
                proc_macro2::TokenTree::Group(group) => {
                    self.visit_opaque_token_stream(group.stream());
                }
                proc_macro2::TokenTree::Literal(_) | proc_macro2::TokenTree::Punct(_) => {}
            }
        }
    }
}

impl<'ast> Visit<'ast> for TargetIdentVisitor<'_> {
    fn visit_ident(&mut self, ident: &'ast syn::Ident) {
        self.record_identifier(&ident.to_string());
    }

    fn visit_token_stream(&mut self, tokens: &'ast proc_macro2::TokenStream) {
        self.visit_opaque_token_stream(tokens.clone());
    }
}

fn ident_hits_in_file(file: &syn::File, targets: &[&str]) -> Vec<String> {
    let mut visitor = TargetIdentVisitor {
        targets,
        hits: Vec::new(),
    };
    syn::visit::visit_file(&mut visitor, file);
    visitor.hits
}

fn function_mentions_targets_item_fn(function: &syn::ItemFn, targets: &[&str]) -> bool {
    let mut visitor = TargetIdentVisitor {
        targets,
        hits: Vec::new(),
    };
    syn::visit::visit_item_fn(&mut visitor, function);
    !visitor.hits.is_empty()
}

fn function_mentions_targets_impl_fn(function: &syn::ImplItemFn, targets: &[&str]) -> bool {
    let mut visitor = TargetIdentVisitor {
        targets,
        hits: Vec::new(),
    };
    syn::visit::visit_impl_item_fn(&mut visitor, function);
    !visitor.hits.is_empty()
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("core crate has repository parent")
        .to_path_buf()
}

fn collect_source_files(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("production source directory reads") {
        let path = entry.expect("production source entry reads").path();
        if path.is_dir() {
            collect_source_files(&path, files);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("rs") {
            files.push(path);
        }
    }
}

fn crate_src_directories() -> Vec<(String, PathBuf)> {
    let crates_dir = repository_root().join("core/crates");
    let mut crates = fs::read_dir(&crates_dir)
        .expect("core/crates reads")
        .map(|entry| entry.expect("core/crates entry reads").path())
        .filter(|path| path.is_dir())
        .collect::<Vec<_>>();
    crates.sort();
    crates
        .into_iter()
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?.to_owned();
            let src = path.join("src");
            src.is_dir().then_some((name, src))
        })
        .collect()
}

fn relative_crate_path(crate_name: &str, src_root: &Path, file: &Path) -> String {
    let rest = file
        .strip_prefix(src_root)
        .expect("source file lives under crate src");
    let rest = rest
        .iter()
        .map(|component| component.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    format!("{crate_name}/src/{rest}")
}

fn relative_from(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .expect("source file lives under scan root")
        .iter()
        .map(|component| component.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn item_attributes(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Const(item) => &item.attrs,
        syn::Item::Enum(item) => &item.attrs,
        syn::Item::ExternCrate(item) => &item.attrs,
        syn::Item::Fn(item) => &item.attrs,
        syn::Item::ForeignMod(item) => &item.attrs,
        syn::Item::Impl(item) => &item.attrs,
        syn::Item::Macro(item) => &item.attrs,
        syn::Item::Mod(item) => &item.attrs,
        syn::Item::Static(item) => &item.attrs,
        syn::Item::Struct(item) => &item.attrs,
        syn::Item::Trait(item) => &item.attrs,
        syn::Item::TraitAlias(item) => &item.attrs,
        syn::Item::Type(item) => &item.attrs,
        syn::Item::Union(item) => &item.attrs,
        syn::Item::Use(item) => &item.attrs,
        _ => &[],
    }
}

fn attribute_is_test(attribute: &syn::Attribute) -> bool {
    if attribute.path().is_ident("test") {
        return true;
    }
    if !attribute.path().is_ident("cfg") {
        return false;
    }
    attribute
        .parse_args::<syn::Meta>()
        .ok()
        .is_some_and(|meta| meta.path().is_ident("test"))
}

fn strip_test_items(items: Vec<syn::Item>) -> Vec<syn::Item> {
    items
        .into_iter()
        .filter_map(|mut item| {
            if item_attributes(&item).iter().any(attribute_is_test) {
                return None;
            }
            if let syn::Item::Mod(module) = &mut item
                && let Some((_, nested)) = &mut module.content
            {
                *nested = strip_test_items(std::mem::take(nested));
            }
            Some(item)
        })
        .collect()
}

fn classified_production_file(path: &Path, source: &str, targets: &[&str]) -> Option<syn::File> {
    // Raw identifiers and macro tokens also contain the literal target name.
    if !targets.iter().any(|target| source.contains(target)) {
        return None;
    }
    match super::bound_read_race_closure::production_file(source) {
        Ok(file) => Some(file),
        Err(error) => {
            let parsed = syn::parse_file(source)
                .unwrap_or_else(|parse_error| panic!("parse {}: {parse_error}", path.display()));
            let mut stripped = parsed;
            stripped.items = strip_test_items(stripped.items);
            let hits = ident_hits_in_file(&stripped, targets);
            if hits.is_empty() {
                None
            } else {
                panic!(
                    "{}: production classifier failed ({error}) while target identifiers are present: {hits:?}",
                    path.display()
                );
            }
        }
    }
}

fn collect_mentioning_functions(items: &[syn::Item], targets: &[&str], names: &mut Vec<String>) {
    for item in items {
        match item {
            syn::Item::Fn(function) => {
                if function_mentions_targets_item_fn(function, targets) {
                    names.push(function.sig.ident.to_string());
                }
            }
            syn::Item::Impl(implementation) => {
                for impl_item in &implementation.items {
                    if let syn::ImplItem::Fn(function) = impl_item
                        && function_mentions_targets_impl_fn(function, targets)
                    {
                        names.push(function.sig.ident.to_string());
                    }
                }
            }
            syn::Item::Mod(module) => {
                if let Some((_, nested)) = &module.content {
                    collect_mentioning_functions(nested, targets, names);
                }
            }
            _ => {}
        }
    }
}

fn discover_from_files(files: &[(String, PathBuf, String)]) -> BTreeSet<(String, String)> {
    let mut discovered = BTreeSet::new();
    for (relative, path, source) in files {
        let Some(file) = classified_production_file(path, source, TARGETS) else {
            continue;
        };
        let mut names = Vec::new();
        collect_mentioning_functions(&file.items, TARGETS, &mut names);
        for name in names {
            discovered.insert((relative.clone(), name));
        }
    }
    discovered
}

fn load_root_files(root: &Path) -> Vec<(String, PathBuf, String)> {
    let mut files = Vec::new();
    collect_source_files(root, &mut files);
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let source = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
            (relative_from(root, &path), path, source)
        })
        .collect()
}

fn load_workspace_files() -> Vec<(String, PathBuf, String)> {
    let mut loaded = Vec::new();
    for (crate_name, src) in crate_src_directories() {
        let mut files = Vec::new();
        collect_source_files(&src, &mut files);
        files.sort();
        for path in files {
            let source = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
            loaded.push((relative_crate_path(&crate_name, &src, &path), path, source));
        }
    }
    loaded
}

fn expected_consumers() -> BTreeSet<(String, String)> {
    [
        // import publication; unbound stream names are import-created
        ("solstone-core-import/src/publish.rs", "advance_stream"),
        // Archive publication advances its validated, import-created stream.
        (
            "solstone-core-import/src/audio_archive/publish.rs",
            "advance_stream",
        ),
        // Bluesky record landing relocates and repairs only its own unbound
        // import.bluesky.<sha256> stream when an edited record moves dates
        ("solstone-core-import/src/bluesky/landing.rs", "land"),
        // Saved-like recovery reconstructs import.bluesky.<digest> from the
        // validated selection and matches the receipt's unit and path first.
        ("solstone-core-import/src/bluesky/likes.rs", "group"),
        // Strava placement reads the fixed stream name import.strava
        ("solstone-core-import-sources/src/strava.rs", "place"),
        // Apple body repair reads the fixed stream name import.apple_health and
        // moves its record up to its own windows' marker tail
        (
            "solstone-core-import-host/src/body_segments.rs",
            "reconcile_stream",
        ),
        // A recover gives a folder it put back the marker of the one it set
        // aside there; the name is the folder's own
        (
            "solstone-core-segment/src/stream_record/returned.rs",
            "place_returned_tail",
        ),
        (
            "solstone-core-retention/src/recording_trash.rs",
            "put_back_in_stream",
        ),
        (
            "solstone-core-retention/src/recording_trash.rs",
            "references",
        ),
        ("solstone-core-import/src/import_trash.rs", "references"),
        // operator CLI move seam; name comes from the relocation request
        ("solstone-core-segment-cli/src/move.rs", "relocate"),
        // shared forward-pointer resolution; name is the marker/argv stream token
        ("solstone-core-segment-cli/src/read.rs", "resolve_forward"),
        // operator CLI helper; name-keyed tail check
        ("solstone-core-segment-cli/src/read.rs", "is_tail"),
        // Verify the frozen plan under the registry lock. The filename
        // must match the record name, original cid, source and writer chain.
        ("solstone-core-segment/src/continuity.rs", "publish_checked"),
        // relocates a segment and repairs the named stream tail
        ("solstone-core-segment/src/relocate.rs", "relocate_segment"),
        // locale-parameterized relocation entry point behind relocate_segment
        (
            "solstone-core-segment/src/relocate.rs",
            "relocate_segment_for",
        ),
        // unbound by design; no cid/source check
        (
            "solstone-core-segment/src/stream_record.rs",
            "advance_unbound_stream",
        ),
        (
            "solstone-core-segment/src/stream_record.rs",
            "advance_unbound_stream_checked",
        ),
        (
            "solstone-core-segment/src/stream_record.rs",
            "list_stream_records",
        ),
        (
            "solstone-core-segment/src/stream_record.rs",
            "list_stream_records_fresh",
        ),
        // reviewed display-only consumer
        ("solstone-core-home/src/provenance.rs", "load_stream_labels"),
        // reviewed read-only skip-set filter excluding known non-folder streams
        // during folder segment traversal; never binds identity or routes writes
        (
            "solstone-core-convey-shell/src/folder_segments.rs",
            "scan_folder_segments",
        ),
        // reviewed read-only getting-started derivation; binds a stream to a
        // paired client by the record's cid, never by its name
        (
            "solstone-core-home/src/first_minutes.rs",
            "read_first_minutes_with",
        ),
        // inventory listing by filename stem
        (
            "solstone-core-segment/src/stream_repair.rs",
            "list_stream_records_tolerant",
        ),
        // name-keyed read of streams/<name>.json
        (
            "solstone-core-segment/src/stream_repair.rs",
            "read_stream_record",
        ),
        // name-keyed tail repair
        (
            "solstone-core-segment/src/stream_repair.rs",
            "repair_stream_tail_from_markers",
        ),
        // marker-keyed tail rewind and missing-record rebuild; names come from
        // the markers and stream directories, never from a device binding
        (
            "solstone-core-segment/src/stream_repair.rs",
            "self_heal_stream_tails",
        ),
        // daily housekeeping runs the marker-keyed tail self-heal
        (
            "solstone-core-maintenance/src/bodies/self_heal.rs",
            "heal_stream_tails",
        ),
        // settings storage listing; surfaces a record's name field
        ("solstone-core-settings-web/src/storage.rs", "streams"),
        // operator CLI tool; name is the explicit argv, no binding-identity risk
        ("solstone-core-streams-cli/src/lib.rs", "inspect_stream"),
        // operator CLI listing; name is inventory, not binding identity
        ("solstone-core-streams-cli/src/lib.rs", "list_streams"),
        // operator CLI rebuild; reads a marker's stream field then name-keyed repair
        ("solstone-core-streams-cli/src/lib.rs", "rebuild_streams"),
        // operator CLI dispatcher; name is the explicit argv
        (
            "solstone-core-streams-cli/src/lib.rs",
            "run_cli_with_lock_options",
        ),
    ]
    .into_iter()
    .map(|(path, name)| (path.to_owned(), name.to_owned()))
    .collect()
}

#[test]
fn stream_name_identity_consumers_match_the_reviewed_set() {
    let discovered = discover_from_files(&load_workspace_files());
    assert_eq!(discovered, expected_consumers());
}

#[test]
fn unreviewed_stream_tail_repair_caller_is_flagged() {
    let root = tempfile::tempdir().expect("fixture root creates");
    let nested = root.path().join("device/ingest");
    fs::create_dir_all(&nested).expect("nested fixture directory creates");
    fs::write(
        nested.join("repair.rs"),
        "fn rogue_repair(journal: &Path, name: &str, tail: &MarkerTail<'_>) {\n    repair_stream_tail_from_markers(journal, name, tail, LockOptions::default());\n}\n",
    )
    .expect("injected caller writes");

    let reviewed = BTreeSet::from([(
        "reviewed/src/lib.rs".to_owned(),
        "reviewed_repair".to_owned(),
    )]);
    let discovered = discover_from_files(&load_root_files(root.path()));
    let unexpected: BTreeSet<_> = discovered.difference(&reviewed).cloned().collect();
    assert_eq!(
        unexpected,
        BTreeSet::from([(
            "device/ingest/repair.rs".to_owned(),
            "rogue_repair".to_owned()
        )]),
        "scanner must flag an unreviewed repair_stream_tail_from_markers caller: {discovered:?}"
    );
}
