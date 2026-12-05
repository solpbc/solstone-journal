// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{RegistryDispatch, RegistrySource, run_bound};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, io::Write, path::Path};

const BLOG: &[u8] = br#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:b="http://schemas.google.com/blogger/2018"><id>tag:blogger.com,1999:blog-123</id><entry><id>post-5</id><b:type>POST</b:type><published>2010-01-01T12:00:00Z</published><content type="text">We took the ferry.</content></entry></feed>"#;
fn invoke(
    journal: &Path,
    file: &Path,
    id: &str,
    source: RegistrySource,
    options: &BTreeMap<String, String>,
    dry_run: bool,
) -> super::CliRun {
    run_bound(
        RegistryDispatch {
            media: file.into(),
            source,
            timestamp: id.into(),
            dry_run,
            json: true,
            force: false,
            owner_timestamp: None,
            fallback_timestamp: None,
            facet: Default::default(),
            listed_moves_shown: None,
            bulk_selection: options.clone(),
        },
        journal,
    )
    .0
}
fn inspect(
    journal: &Path,
    file: &Path,
    id: &str,
    source: RegistrySource,
    options: &BTreeMap<String, String>,
) -> Value {
    let result = invoke(journal, file, id, source, options, true);
    assert_eq!(result.exit_code, 0, "{}", result.stderr);
    serde_json::from_str(&result.stdout).unwrap()
}
fn confirm(
    journal: &Path,
    file: &Path,
    id: &str,
    source: RegistrySource,
    size: &Value,
    options: &BTreeMap<String, String>,
) {
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    let meta = json!({"timestamp":id,"source_type":source.name(),"source_hint":source.name(),"file_path":file,"source_hash":solstone_core_import::hash_source(file).unwrap().as_str(),"confirmation_required":true,"bulk_selection":options,"preview":{"size":size}});
    fs::write(dir.join("import.json"), serde_json::to_vec(&meta).unwrap()).unwrap();
}
#[test]
fn old_blogs_mixed_and_standalone_share_one_history_and_keep_separate_streams() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("journal");
    let mixed = dir.path().join("upload.part");
    let single = dir.path().join("upload2.part");
    fs::write(&single, BLOG).unwrap();
    assert!(solstone_core_import_sources::old_blogs::claims_path(
        &single
    ));
    let mut zip = zip::ZipWriter::new(fs::File::create(&mixed).unwrap());
    let opts = zip::write::SimpleFileOptions::default();
    zip.start_file("Takeout/Blogger/Blogs/ferry/feed.atom", opts)
        .unwrap();
    zip.write_all(BLOG).unwrap();
    zip.start_file("Takeout/Keep/sea.json", opts).unwrap();
    zip.write_all(
        br#"{"title":"Sea","textContent":"Blue water","createdTimestampUsec":1500000000000000}"#,
    )
    .unwrap();
    zip.finish().unwrap();
    let id = "20261203_010000";
    let choices = BTreeMap::new();
    let source = RegistrySource::GoogleTakeout;
    let size = inspect(&root, &mixed, id, source, &choices);
    assert_eq!(size["entries"], 2);
    assert_eq!(size["days"], 2);
    let off = BTreeMap::from([("blog_product".to_owned(), "no".to_owned())]);
    let keep_only = inspect(&root, &mixed, id, source, &off);
    assert_eq!(keep_only["entries"], 1);
    assert_ne!(keep_only["plan_digest"], size["plan_digest"]);
    confirm(&root, &mixed, id, source, &keep_only, &off);
    assert_ne!(
        invoke(&root, &mixed, id, source, &choices, false).exit_code,
        0
    );
    assert!(!root.join("chronicle").exists());
    confirm(&root, &mixed, id, source, &size, &choices);
    let saved = invoke(&root, &mixed, id, source, &choices, false);
    assert_eq!(saved.exit_code, 0, "{}", saved.stderr);
    let dir = root.join("imports").join(id);
    let rows = fs::read_to_string(dir.join("content_manifest.jsonl")).unwrap();
    assert!(rows.contains("import.old_blogs") && rows.contains("import.google_keep"));
    assert!(dir.join("takeout-old_blogs.json").is_file());
    let duplicate = inspect(
        &root,
        &single,
        "20261203_020000",
        RegistrySource::OldBlogs,
        &choices,
    );
    assert_eq!(duplicate["entries"], 0);
    assert_eq!(duplicate["estimated_thoughts"], 0);
}

#[test]
fn old_blogs_repeat_can_keep_the_export_once_at_zero_thoughts() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("journal");
    let opts = BTreeMap::new();
    for (id, keep, expected_entries, ready) in [
        ("20261203_030001", false, 1, true),
        ("20261203_030002", true, 0, true),
        ("20261203_030003", true, 0, false),
    ] {
        let import = root.join("imports").join(id);
        fs::create_dir_all(&import).unwrap();
        let file = import.join("diary.atom");
        fs::write(&file, BLOG).unwrap();
        let mut meta = serde_json::Map::from_iter([
            ("source_type".into(), json!("old_blogs")),
            ("source_hint".into(), json!("old_blogs")),
            ("timestamp".into(), json!(id)),
            ("file_path".into(), json!(&file)),
            (
                "source_hash".into(),
                json!(solstone_core_import::hash_source(&file).unwrap().as_str()),
            ),
            ("confirmation_required".into(), json!(true)),
            ("bulk_keep_original".into(), json!(keep)),
        ]);
        solstone_core_import::originals::record_staged_upload(&mut meta, &file);
        fs::write(
            import.join("import.json"),
            serde_json::to_vec(&meta).unwrap(),
        )
        .unwrap();
        let snapshot = solstone_core_import::snapshot::create(&root, id, &file).unwrap();
        let reviewed_file = import.join(&snapshot.relative);
        let preview = |size: &Value| json!({"size":size, "source":file, "relative":snapshot.relative, "digest":snapshot.digest,"token":"reviewed"});
        let size = inspect(&root, &reviewed_file, id, RegistrySource::OldBlogs, &opts);
        assert_eq!(size["ready"], ready, "{size}");
        assert_eq!(size["entries"], expected_entries);
        if expected_entries == 0 {
            assert_eq!(size["estimated_thoughts"], 0);
        }
        if ready {
            meta.insert("preview".into(), preview(&size));
            fs::write(
                import.join("import.json"),
                serde_json::to_vec(&meta).unwrap(),
            )
            .unwrap();
            let run = invoke(
                &root,
                &reviewed_file,
                id,
                RegistrySource::OldBlogs,
                &opts,
                false,
            );
            assert_eq!(run.exit_code, 0, "{}", run.stderr);
            assert_eq!(file.is_file(), keep);
            let receipt = fs::read_to_string(import.join("finish.txt")).unwrap();
            assert_eq!(
                receipt.contains(&solstone_core_cli_copy::text(
                    "journal.cli.importer.blog.kept"
                )),
                keep
            );
        } else {
            use solstone_core_import::import_trash::Imports;
            use solstone_core_removals::{Action, Page, Surface};
            use solstone_core_retention::{NoIndex, made_from::NothingMade};
            let imports = Imports::new(&NoIndex, &NothingMade);
            let surface = || Surface::Web { page: Page::Import };
            let item = imports
                .trash(&root, "20261203_030002", Action::ImportDelete, surface())
                .unwrap();
            let missing = inspect(&root, &reviewed_file, id, RegistrySource::OldBlogs, &opts);
            assert_eq!(missing["ready"], true);
            assert_eq!(missing["entries"], 0);
            assert_eq!(missing["estimated_thoughts"], 0);
            assert_ne!(missing["plan_digest"], size["plan_digest"]);
            meta.insert("preview".into(), preview(&missing));
            fs::write(
                import.join("import.json"),
                serde_json::to_vec(&meta).unwrap(),
            )
            .unwrap();
            solstone_core_trash::attach(&root, &[&imports], &item.id, Action::Recover, surface())
                .unwrap();
            let stale = invoke(
                &root,
                &reviewed_file,
                id,
                RegistrySource::OldBlogs,
                &opts,
                false,
            );
            assert_ne!(stale.exit_code, 0);
            assert!(!import.join("finish.txt").exists());
            assert_eq!(
                inspect(&root, &reviewed_file, id, RegistrySource::OldBlogs, &opts)["ready"],
                false
            );
        }
    }
}

#[test]
fn old_blogs_trashing_a_later_reply_preserves_the_original_post() {
    use solstone_core_import::import_trash::Imports;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};

    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let upload = tmp.path().join("blog.xml");
    let source = RegistrySource::OldBlogs;
    let reply = r#"<entry><id>reply-7</id><b:type>COMMENT</b:type><b:parent>post-5</b:parent><author><name>Rae</name></author><content type="text">Lovely crossing.</content></entry></feed>"#;
    fs::write(
        &upload,
        std::str::from_utf8(BLOG).unwrap().replace("</feed>", reply),
    )
    .unwrap();
    let post_id = "20261203_051000";
    let reply_id = "20261203_051001";
    let next_id = "20261203_051002";
    let on = BTreeMap::new();
    let all = inspect(&journal, &upload, post_id, source, &on);
    assert_eq!(all["entries"], 2);
    let key = all["bulk_choices"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["key"].as_str())
        .find(|k| k.ends_with("_comments"))
        .unwrap();
    let off = BTreeMap::from([(key.to_string(), "no".into())]);
    for (id, opts, kind) in [(post_id, &off, "post"), (reply_id, &on, "comment")] {
        let size = inspect(&journal, &upload, id, source, opts);
        assert_eq!(size["entries"], 1, "{size}");
        confirm(&journal, &upload, id, source, &size, opts);
        let saved = invoke(&journal, &upload, id, source, opts, false);
        assert_eq!(saved.exit_code, 0, "{}", saved.stderr);
        let content = fs::read_to_string(
            journal
                .join("imports")
                .join(id)
                .join("content_manifest.jsonl"),
        )
        .unwrap();
        let row: Value = serde_json::from_str(content.trim()).unwrap();
        assert_eq!(row["type"], kind);
        if kind == "comment" {
            assert_eq!(row["undated_reply"], true);
            assert_eq!(row["entry"]["author"], "Rae");
        }
    }
    let imports = Imports::new(&NoIndex, &NothingMade);
    let surface = || Surface::Web { page: Page::Import };
    let item = imports
        .trash(&journal, reply_id, Action::ImportDelete, surface())
        .unwrap();
    assert_eq!(
        inspect(&journal, &upload, next_id, source, &off)["entries"],
        0
    );
    assert_eq!(
        inspect(&journal, &upload, next_id, source, &on)["entries"],
        1
    );
    solstone_core_trash::attach(&journal, &[&imports], &item.id, Action::Recover, surface())
        .unwrap();
    assert_eq!(
        inspect(&journal, &upload, next_id, source, &on)["entries"],
        0
    );
}

#[test]
fn old_blogs_wordpress_zip_publishes_dedups_keeps_original_and_trashes() {
    use solstone_core_import::import_trash::Imports;
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::{NoIndex, made_from::NothingMade};

    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal");
    let source = RegistrySource::OldBlogs;
    let part0 = br#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:wp="http://wordpress.org/export/1.2/" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>Island</title><wp:base_blog_url>https://island.wordpress.com</wp:base_blog_url><wp:wxr_version>1.2</wp:wxr_version><item><wp:post_type>post</wp:post_type><wp:post_id>10</wp:post_id><title>Morning tide</title><wp:post_date_gmt>2014-06-01 07:00:00</wp:post_date_gmt><content:encoded><![CDATA[<p>Low water.</p>]]></content:encoded></item></channel></rss>"#;
    let part1 = br#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:wp="http://wordpress.org/export/1.2/" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>Island</title><wp:base_blog_url>https://island.wordpress.com/</wp:base_blog_url><wp:wxr_version>1.2</wp:wxr_version><item><wp:post_type>post</wp:post_type><wp:post_id>11</wp:post_id><title>Evening tide</title><wp:post_date_gmt>2014-06-02 19:00:00</wp:post_date_gmt><content:encoded><![CDATA[<p>High water.</p>]]></content:encoded></item><item><wp:post_type>attachment</wp:post_type><wp:post_id>100</wp:post_id><wp:post_parent>10</wp:post_parent><wp:attachment_url>https://island.wordpress.com/tide.jpg</wp:attachment_url><title>tide</title></item></channel></rss>"#;

    let id = "20261205_060000";
    let import_dir = journal.join("imports").join(id);
    fs::create_dir_all(&import_dir).unwrap();
    let zip_file = import_dir.join("island.wordpress.2026-12-05.zip");
    {
        let mut zip = zip::ZipWriter::new(fs::File::create(&zip_file).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("island.wordpress.000.xml", opts).unwrap();
        zip.write_all(part0).unwrap();
        zip.start_file("island.wordpress.001.xml", opts).unwrap();
        zip.write_all(part1).unwrap();
        zip.finish().unwrap();
    }
    assert!(solstone_core_import_sources::old_blogs::claims_path(
        &zip_file
    ));

    let standalone_post10 = br#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:wp="http://wordpress.org/export/1.2/" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>Island</title><wp:base_blog_url>https://island.wordpress.com</wp:base_blog_url><wp:wxr_version>1.2</wp:wxr_version><item><wp:post_type>post</wp:post_type><wp:post_id>10</wp:post_id><title>Morning tide</title><wp:post_date_gmt>2014-06-01 07:00:00</wp:post_date_gmt><content:encoded><![CDATA[<p>Low water.</p>]]></content:encoded></item><item><wp:post_type>attachment</wp:post_type><wp:post_id>100</wp:post_id><wp:post_parent>10</wp:post_parent><wp:attachment_url>https://island.wordpress.com/tide.jpg</wp:attachment_url><title>tide</title></item></channel></rss>"#;
    let standalone = tmp.path().join("part0.xml");
    fs::write(&standalone, standalone_post10).unwrap();

    let mut meta = serde_json::Map::from_iter([
        ("source_type".into(), json!("old_blogs")),
        ("source_hint".into(), json!("old_blogs")),
        ("timestamp".into(), json!(id)),
        ("file_path".into(), json!(&zip_file)),
        (
            "source_hash".into(),
            json!(
                solstone_core_import::hash_source(&zip_file)
                    .unwrap()
                    .as_str()
            ),
        ),
        ("confirmation_required".into(), json!(true)),
        ("bulk_keep_original".into(), json!(true)),
    ]);
    solstone_core_import::originals::record_staged_upload(&mut meta, &zip_file);
    fs::write(
        import_dir.join("import.json"),
        serde_json::to_vec(&meta).unwrap(),
    )
    .unwrap();
    let snapshot = solstone_core_import::snapshot::create(&journal, id, &zip_file).unwrap();
    let reviewed = import_dir.join(&snapshot.relative);

    let opts = BTreeMap::new();
    let size = inspect(&journal, &reviewed, id, source, &opts);
    assert_eq!(size["ready"], true, "{size}");
    assert_eq!(size["entries"], 2);
    assert_eq!(size["days"], 2);
    meta.insert(
        "preview".into(),
        json!({"size":size,"source":zip_file,"relative":snapshot.relative,"digest":snapshot.digest,"token":"reviewed"}),
    );
    fs::write(
        import_dir.join("import.json"),
        serde_json::to_vec(&meta).unwrap(),
    )
    .unwrap();
    let saved = invoke(&journal, &reviewed, id, source, &opts, false);
    assert_eq!(saved.exit_code, 0, "{}", saved.stderr);
    assert!(zip_file.is_file(), "kept original ZIP must remain on disk");
    let rows = fs::read_to_string(import_dir.join("content_manifest.jsonl")).unwrap();
    assert!(rows.contains("Morning tide") && rows.contains("Evening tide"));

    // Standalone part0 re-import skips post 10 as a duplicate across standalone vs ZIP.
    let dup = inspect(&journal, &standalone, "20261205_060001", source, &opts);
    assert_eq!(dup["entries"], 0);
    assert_eq!(dup["estimated_thoughts"], 0);

    // Trash removes both entries; re-inspecting sees them again; restore hides them again.
    let imports = Imports::new(&NoIndex, &NothingMade);
    let surface = || Surface::Web { page: Page::Import };
    let trashed = imports
        .trash(&journal, id, Action::ImportDelete, surface())
        .unwrap();
    assert_eq!(
        inspect(&journal, &standalone, "20261205_060002", source, &opts)["entries"],
        1
    );
    solstone_core_trash::attach(
        &journal,
        &[&imports],
        &trashed.id,
        Action::Recover,
        surface(),
    )
    .unwrap();
    assert_eq!(
        inspect(&journal, &standalone, "20261205_060003", source, &opts)["entries"],
        0
    );
}
