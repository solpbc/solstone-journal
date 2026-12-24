// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(
    clippy::disallowed_methods,
    reason = "test fixtures stage and clear their own scratch imports"
)]

#[cfg(all(unix, not(target_os = "macos")))]
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Map, Value, json};
use solstone_core_import::dedupe::{ManifestSkipReason, ManifestWriteRequest};
use solstone_core_import::staging::{SourceLocation, classify_source_location};
use solstone_core_import::{
    ImportError, SourceHash, find_manifest_by_hash, hash_source, read_import_metadata,
    windowed_source_hash, write_import_metadata, write_manifest,
};

static NEXT_TREE: AtomicUsize = AtomicUsize::new(0);
static CLEANUP_FAILURES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

#[test]
fn source_hash_matches_file_and_directory_oracles() {
    let tree = TempTree::new();
    let file = tree.path().join("file.txt");
    fs::write(&file, b"the owner's words\n").unwrap();
    assert_eq!(
        hash_source(&file).unwrap().as_str(),
        "db7360d06318e2d1f9148fb25cb2922faee93eb0954bee2a3c3600ce283a85f0"
    );

    let directory = tree.path().join("directory");
    fs::create_dir_all(directory.join("sub")).unwrap();
    fs::write(directory.join("a.md"), vec![b'a'; 8]).unwrap();
    fs::write(directory.join("sub/b.md"), vec![b'b'; 10]).unwrap();
    fs::write(directory.join("sub/c.bin"), vec![b'c'; 256]).unwrap();
    assert_eq!(
        hash_source(&directory).unwrap().as_str(),
        "4584c2bd1e437650ec375ae4d773ccb5114465bb0bb6b243bd04b8897c824c50"
    );

    let same_size = tree.path().join("same-size");
    fs::create_dir_all(&same_size).unwrap();
    fs::write(same_size.join("a.md"), vec![b'z'; 8]).unwrap();
    fs::create_dir_all(same_size.join("sub")).unwrap();
    fs::write(same_size.join("sub/b.md"), vec![b'y'; 10]).unwrap();
    fs::write(same_size.join("sub/c.bin"), vec![b'x'; 256]).unwrap();
    assert_eq!(
        hash_source(&same_size).unwrap(),
        hash_source(&directory).unwrap()
    );
}

#[test]
fn directory_hash_uses_component_tuple_order_and_dot_paths() {
    let tree = TempTree::new();
    let discriminating = tree.path().join("discriminating");
    fs::create_dir_all(discriminating.join("sub")).unwrap();
    fs::write(discriminating.join("sub.txt"), b"x").unwrap();
    fs::write(discriminating.join("sub/a.txt"), b"xy").unwrap();
    assert_eq!(
        hash_source(&discriminating).unwrap().as_str(),
        "b4c867b6d93347e772bb59b59be1619e56d895f251b573465b58457677ed572a"
    );

    let dots = tree.path().join("dots");
    fs::create_dir_all(dots.join(".dotdir")).unwrap();
    fs::create_dir_all(dots.join("sub")).unwrap();
    fs::write(dots.join(".dotdir/in.txt"), b"x").unwrap();
    fs::write(dots.join(".hidden"), b"xy").unwrap();
    fs::write(dots.join("a.md"), vec![b'a'; 8]).unwrap();
    fs::write(dots.join("sub/b.md"), vec![b'b'; 10]).unwrap();
    assert_eq!(
        hash_source(&dots).unwrap().as_str(),
        "2f7a064f786450f38df79cb8fff8f7a2fd31305a64030549adf6b85e9830a691"
    );
}

#[cfg(unix)]
#[test]
fn directory_hash_follows_file_links_but_not_directory_links() {
    use std::os::unix::fs::symlink;

    let tree = TempTree::new();
    let directory = tree.path().join("links");
    fs::create_dir_all(directory.join("real")).unwrap();
    fs::write(directory.join("f.md"), vec![b'f'; 5]).unwrap();
    fs::write(directory.join("real/big.bin"), vec![b'b'; 100]).unwrap();
    symlink("real/big.bin", directory.join("link_to_file")).unwrap();
    symlink("real", directory.join("link_to_dir")).unwrap();
    symlink("nope", directory.join("dangling")).unwrap();
    assert_eq!(
        hash_source(&directory).unwrap().as_str(),
        "4a1c562fade8961abbc2834ed9d1c01989b64ef28fcca998dd3b49b446d0ceb9"
    );
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn directory_hash_refuses_the_first_non_utf8_relative_entry_deterministically() {
    use std::os::unix::ffi::OsStringExt;

    let tree = TempTree::new();
    let directory = tree.path().join("bad-names");
    fs::create_dir(&directory).unwrap();
    let first = directory.join(OsString::from_vec(vec![b'a', 0xff]));
    let second = directory.join(OsString::from_vec(vec![b'z', 0x80]));
    fs::write(&second, b"x").unwrap();
    fs::write(&first, b"x").unwrap();
    assert!(matches!(
        hash_source(&directory),
        Err(ImportError::NonUtf8DirectoryEntry { path }) if path == first
    ));

    let root_with_bad_name = tree.path().join(OsString::from_vec(vec![b'r', 0xff]));
    fs::create_dir(&root_with_bad_name).unwrap();
    fs::write(root_with_bad_name.join("good.txt"), b"x").unwrap();
    assert!(hash_source(&root_with_bad_name).is_ok());
}

#[test]
fn directory_hash_accepts_utf8_names_and_is_deterministic_by_name_and_size() {
    let tree = TempTree::new();
    let directory = tree.path().join("utf8-names");
    fs::create_dir(&directory).unwrap();
    fs::write(directory.join("café.md"), b"x").unwrap();
    let original = hash_source(&directory).unwrap();
    assert_eq!(hash_source(&directory).unwrap(), original);

    fs::rename(directory.join("café.md"), directory.join("cafe.md")).unwrap();
    assert_ne!(hash_source(&directory).unwrap(), original);
    fs::write(directory.join("cafe.md"), b"xy").unwrap();
    assert_ne!(hash_source(&directory).unwrap(), original);
}

#[test]
fn empty_sources_hash_empty_but_missing_source_is_typed_error() {
    let tree = TempTree::new();
    let file = tree.path().join("empty");
    let directory = tree.path().join("empty-dir");
    fs::write(&file, b"").unwrap();
    fs::create_dir(&directory).unwrap();
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(hash_source(&file).unwrap().as_str(), empty);
    assert_eq!(hash_source(&directory).unwrap().as_str(), empty);
    assert!(matches!(
        hash_source(&tree.path().join("missing")),
        Err(ImportError::SourceMissing { .. })
    ));
}

#[test]
fn windowed_hash_preserves_open_bounds() {
    let tree = TempTree::new();
    let file = tree.path().join("hello");
    fs::write(&file, b"hello").unwrap();
    assert_eq!(
        windowed_source_hash(&file, Some("2026-01-01"), None)
            .unwrap()
            .as_str(),
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824#window:20260101:open"
    );
}

#[cfg(unix)]
#[test]
fn containment_preserves_the_original_alias_until_resolution() {
    use std::os::unix::fs::symlink;

    let tree = TempTree::new();
    let journal = tree.path().join("journal");
    let staged = journal.join("imports/item/source.txt");
    fs::create_dir_all(staged.parent().unwrap()).unwrap();
    fs::write(&staged, b"staged").unwrap();
    let alias = tree.path().join("cloud-alias");
    symlink(journal.join("imports"), &alias).unwrap();
    let original = alias.join("item/source.txt");
    assert_ne!(original, staged);
    assert!(matches!(
        classify_source_location(&journal, &original).unwrap(),
        SourceLocation::AlreadyInImports { source } if source == staged
    ));
}

#[test]
fn containment_does_not_confuse_an_imports_prefix_sibling_for_imports() {
    let tree = TempTree::new();
    let journal = tree.path().join("journal");
    let sibling_source = journal.join("imports-backup/source.md");
    fs::create_dir_all(sibling_source.parent().unwrap()).unwrap();
    fs::write(&sibling_source, b"owner bytes").unwrap();

    assert!(matches!(
        classify_source_location(&journal, &sibling_source).unwrap(),
        SourceLocation::External { .. }
    ));
}

#[test]
fn metadata_round_trip_keeps_known_and_unknown_fields_in_order() {
    let tree = TempTree::new();
    let journal = tree.path().join("journal");
    fs::create_dir_all(&journal).unwrap();
    let mut record = metadata("source-a");
    record.insert("unknown".to_owned(), json!({"nested": [true, null]}));
    write_import_metadata(&journal, "item", &record).unwrap();
    let loaded = read_import_metadata(&journal, "item").unwrap();
    assert_eq!(loaded, record);
    assert_eq!(
        loaded.keys().collect::<Vec<_>>(),
        record.keys().collect::<Vec<_>>()
    );
    fs::write(journal.join("imports/item/import.json"), b"[]").unwrap();
    assert!(matches!(
        read_import_metadata(&journal, "item"),
        Err(ImportError::MetadataCorrupt { .. })
    ));
}

#[cfg(unix)]
#[test]
fn writing_a_record_follows_a_symlinked_imports_directory() {
    use std::os::unix::fs::symlink;

    let tree = TempTree::new();
    let journal = tree.path().join("journal");
    let elsewhere = tree.path().join("elsewhere");
    fs::create_dir(&journal).unwrap();
    fs::create_dir(&elsewhere).unwrap();
    symlink(&elsewhere, journal.join("imports")).unwrap();
    let record = metadata("source-a");
    write_import_metadata(&journal, "item", &record).unwrap();
    assert!(elsewhere.join("item/import.json").is_file());
    assert_eq!(read_import_metadata(&journal, "item").unwrap(), record);
}

#[cfg(unix)]
#[test]
fn a_symlinked_import_directory_is_neither_moved_nor_discarded() {
    use solstone_core_import::{discard_abandoned_import_records, relocate_import};
    use std::os::unix::fs::symlink;

    let tree = TempTree::new();
    let journal = tree.path().join("journal");
    let target = tree.path().join("target");
    let link = journal.join("imports/item");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("import.json"), b"{}").unwrap();
    fs::create_dir_all(journal.join("imports")).unwrap();
    symlink(&target, &link).unwrap();

    assert!(matches!(
        relocate_import(&journal, "item", "moved"),
        Err(ImportError::ImportDirectoryIsSymlink { path }) if path == link
    ));
    assert!(fs::symlink_metadata(journal.join("imports/moved")).is_err());
    assert!(matches!(
        discard_abandoned_import_records(&journal, "item"),
        Err(ImportError::ImportDirectoryIsSymlink { path }) if path == link
    ));
    assert_eq!(fs::read_link(&link).unwrap(), target);
    assert_eq!(fs::read(target.join("import.json")).unwrap(), b"{}");
}

#[test]
fn manifest_scan_reports_skipped_corruption() {
    let tree = TempTree::new();
    let journal = tree.path().join("journal");
    let hash = SourceHash::new("source-a".to_owned());
    let request = ManifestWriteRequest {
        journal_root: &journal,
        import_id: "good",
        source_type: "audio",
        source_hash: &hash,
        entry_count: 3,
        days_affected: &[],
        files_created: &[],
        imported_via: "cli",
        link_id: None,
        observer_handle: None,
        raw_retention: Some("delete_after_processing"),
        span: None,
    };
    write_manifest(&request).unwrap();
    fs::create_dir_all(journal.join("imports/bad")).unwrap();
    fs::write(journal.join("imports/bad/manifest.json"), b"[]").unwrap();
    let scan = find_manifest_by_hash(&journal, &hash).unwrap();
    assert!(scan.found.is_some());
    assert_eq!(scan.skipped.len(), 1);
    assert_eq!(scan.skipped[0].reason, ManifestSkipReason::WrongJsonShape);
}

fn metadata(source_hash: &str) -> Map<String, Value> {
    let mut record = Map::new();
    record.insert("client_item_id".to_owned(), json!("client"));
    record.insert("source_hash".to_owned(), json!(source_hash));
    record.insert("task_id".to_owned(), json!("task"));
    record
}

struct TempTree {
    path: PathBuf,
}

impl TempTree {
    fn new() -> Self {
        let index = NEXT_TREE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "solstone-core-import-spine-{}-{index}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        if fs::remove_dir_all(&self.path).is_err() {
            CLEANUP_FAILURES.lock().unwrap().push(self.path.clone());
        }
    }
}
