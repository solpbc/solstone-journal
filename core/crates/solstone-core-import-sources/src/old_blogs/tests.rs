// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

#[test]
fn wxr_reads_namespace_aliased_posts_and_separate_replies() {
    let blog=read_xml(&br#"<rss xmlns:w="https://wordpress.org/export/1.2/" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><w:wxr_version>1.2</w:wxr_version><w:base_blog_url>https://example.org</w:base_blog_url><item><w:post_type>post</w:post_type><w:post_id>7</w:post_id><title>camp</title><content:encoded><![CDATA[<p>ferry home</p>]]></content:encoded><w:post_date_gmt>2008-04-01 00:01:00</w:post_date_gmt><w:status>private</w:status><w:post_password>example</w:post_password><w:comment><w:comment_id>7</w:comment_id><w:comment_author>Guest</w:comment_author><w:comment_content>yes &amp; yes</w:comment_content></w:comment></item></channel></rss>"#[..]).unwrap();
    assert_eq!(blog.id, "https://example.org");
    assert_eq!(blog.entries[0].date, "2008-04-01T00:01:00Z");
    assert_eq!(blog.entries[0].status, "private");
    assert!(blog.entries[0].body.contains("ferry home"));
    assert_eq!(blog.entries[0].fields["password-protected"], "true");
    assert_eq!(blog.entries[1].post, "7");
    assert_eq!(blog.entries[1].body, "yes & yes");
    assert_eq!(blog.entries[1].author, "Guest");
}

#[test]
fn modern_blogger_keeps_a_post_shaped_comment_id_and_parent() {
    let blog=read_xml(&br#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:b="http://schemas.google.com/blogger/2018"><id>tag:blogger.com,1999:blog-100</id><entry><id>tag:blogger.com,1999:blog-100.post-22</id><b:type>COMMENT</b:type><b:parent>tag:blogger.com,1999:blog-100.post-3</b:parent><content type="text">hello</content></entry><entry><id>tag:blogger.com,1999:blog-100.post-3</id><b:type>POST</b:type><b:status>DRAFT</b:status><b:created>2008-04-02T01:00:00Z</b:created><published>2008-04-03T01:00:00Z</published></entry></feed>"#[..]).unwrap();
    assert_eq!(blog.entries[0].kind, "comment");
    assert_eq!(blog.entries[0].post, blog.entries[1].id);
    assert_eq!(blog.entries[1].date, "2008-04-02T01:00:00Z");
}

#[test]
fn recognizes_monthly_csv_and_preserves_embedded_newlines() {
    let blog = monthly::csv(
        &b"itemid,eventtime,event,current_mood\n123,2004-04-12 12:00:00,\"x,y\na\",cheerful\n"[..],
    )
    .unwrap();
    assert_eq!(blog.entries[0].body, "x,y\na");
    assert_eq!(blog.entries[0].fields["current_mood"], "cheerful");
    assert!(monthly::csv(&b"date,event\n1,2\n"[..]).is_err());
    assert!(read_xml(&b"<rss><channel><item/></channel></rss>"[..]).is_err());
    assert!(read_xml(&b"<livejournal><entry><eventtime>2004</eventtime><event>x</event><comment/></entry></livejournal>"[..]).is_err());
}

#[test]
fn official_monthly_xml_keeps_both_clocks_and_the_owners_fields() {
    let export = br#"<livejournal><entry>
        <itemid>395</itemid><eventtime>2003-04-08 23:45:00</eventtime>
        <logtime>2003-04-09 00:03:00</logtime><subject>ferry</subject>
        <event>&lt;p&gt;fog &amp;amp; water&lt;/p&gt;</event>
        <security>usemask</security><allowmask>4</allowmask>
        <current_music>engine noise</current_music><current_mood>sleepy</current_mood>
        </entry></livejournal>"#;
    let blog = read_xml(&export[..]).unwrap();
    assert_eq!(blog.entries.len(), 1);
    let entry = &blog.entries[0];
    assert_eq!(entry.id, "395");
    assert_eq!(entry.local_date, "2003-04-08T23:45:00");
    assert_eq!(entry.fields["logtime"], "2003-04-09 00:03:00");
    assert_eq!(entry.status, "usemask");
    assert_eq!(entry.fields["allowmask"], "4");
    assert_eq!(entry.fields["current_music"], "engine noise");
    assert_eq!(entry.fields["current_mood"], "sleepy");
    assert!(entry.body.contains("fog & water"));
}

fn post(id: &str) -> Entry {
    Entry {
        id: id.into(),
        kind: "post".into(),
        date: "2007-04-01T01:30:00Z".into(),
        modified: "2007-04-02T12:00:00Z".into(),
        title: format!("Post {id}"),
        body: "ferry".into(),
        ..Entry::default()
    }
}
fn group(entries: Vec<Entry>) -> Blog {
    Blog {
        platform: "wordpress",
        id: "https://example.test/diary".into(),
        title: "Diary".into(),
        entries,
        ..Blog::default()
    }
}
fn preview(
    journal: &Path,
    opts: &BTreeMap<String, String>,
    blog: Blog,
) -> crate::takeout::plan::ProductPlan {
    let zone = jiff::tz::TimeZone::get("America/Denver").unwrap();
    let mut planner =
        plan::Planner::new(journal, opts, &zone, "2026-12-03".parse().unwrap()).unwrap();
    planner.add(blog, "test", false, |_| Ok(None)).unwrap();
    planner.finish().unwrap()
}
fn make_live(journal: &Path, p: &crate::takeout::plan::ProductPlan, id: &str) {
    use std::fs;
    let dir = journal.join("imports").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("takeout-old_blogs.json"),
        serde_json::to_vec(&p.records).unwrap(),
    )
    .unwrap();
    let coordinates: Vec<_> = p
        .files
        .iter()
        .map(|f| {
            serde_json::json!({
                "day":f.day, "segment":f.segment, "stream":"import.old_blogs",
                "outcome":{"status":"bound","prev_day":null,"prev_segment":null,"seq":1}
            })
        })
        .collect();
    let publication = serde_json::json!({"schema":"solstone.import.publication.v1","status":"success",
        "segments":coordinates,"indexing":{"published":[],"declined":[],"errored":[]},"day_markers":[]});
    fs::write(
        dir.join("imported.json"),
        serde_json::to_vec(&publication).unwrap(),
    )
    .unwrap();
    fs::write(
        dir.join("import.json"),
        serde_json::to_vec(&serde_json::json!({"timestamp":id,"source_type":"old_blogs"})).unwrap(),
    )
    .unwrap();
    for f in &p.files {
        let seg = journal
            .join("chronicle")
            .join(&f.day)
            .join("import.old_blogs")
            .join(&f.segment);
        fs::create_dir_all(&seg).unwrap();
        fs::write(seg.join(&f.name), &f.contents).unwrap();
    }
}
#[test]
fn scoped_revisions_and_undated_replies_survive_independent_imports() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let opts = BTreeMap::new();
    let reply = Entry {
        id: "1".into(),
        kind: "comment".into(),
        post: "1".into(),
        author: "Guest".into(),
        body: "home safe".into(),
        ..Entry::default()
    };
    let entries = vec![reply.clone(), post("1"), post("2")];
    let first = preview(root, &opts, group(entries.clone()));
    let key = first
        .choices
        .iter()
        .find_map(|c| c["key"].as_str().filter(|s| s.ends_with("_comments")))
        .unwrap();
    let off = BTreeMap::from([(key.to_owned(), "no".to_owned())]);
    let first = preview(root, &off, group(entries.clone()));
    assert!(first.ready);
    assert_eq!(first.files.len(), 1);
    assert_eq!(first.files[0].day, "20070331");
    assert_eq!(first.entries, 2);
    make_live(root, &first, "20261201_120000");
    let second = preview(root, &opts, group(vec![reply.clone()]));
    assert_eq!(second.entries, 1);
    assert_eq!(second.items[0]["entry"]["author"], "Guest");
    assert_eq!(second.items[0]["source_us"], serde_json::Value::Null);
    assert_ne!(second.files[0].segment, first.files[0].segment);
    make_live(root, &second, "20261202_120000");
    let duplicate = preview(root, &opts, group(entries));
    assert!(duplicate.files.is_empty());
    assert_eq!(duplicate.skipped, 3);
    let mut update = post("1");
    update.body = "a second crossing".into();
    update.modified = "2008-02-01T01:00:00Z".into();
    let newer = preview(root, &opts, group(vec![update]));
    assert_eq!(newer.items[0]["revision"], true);
    make_live(root, &newer, "20261203_120000");
    let mut stale = post("1");
    stale.body = "older partial copy".into();
    assert_eq!(preview(root, &opts, group(vec![stale])).entries, 0);
    let mut foreign = group(vec![post("1")]);
    foreign.id = "https://elsewhere.test".into();
    assert_eq!(preview(root, &opts, foreign).entries, 1);
    std::fs::remove_file(root.join("imports/20261202_120000/imported.json")).unwrap();
    let restored = preview(root, &opts, group(vec![reply, post("1")]));
    assert_eq!(restored.entries, 1);
    assert_eq!(restored.items[0]["type"], "comment");
}

#[test]
fn floating_clocks_and_missing_monthly_identity_hold_review() {
    let dir = tempfile::tempdir().unwrap();
    let make = || Blog {
        platform: "livejournal",
        entries: vec![Entry {
            id: "1".into(),
            kind: "post".into(),
            local_date: "2024-11-03T01:30:00".into(),
            body: "awake".into(),
            ..Entry::default()
        }],
        ..Blog::default()
    };
    let mut opts = BTreeMap::new();
    let p = preview(dir.path(), &opts, make());
    assert!(!p.ready);
    let field = |suffix: &str| {
        p.choices
            .iter()
            .filter_map(|c| c["key"].as_str())
            .find(|key| key.ends_with(suffix))
            .unwrap()
            .to_string()
    };
    opts.insert(field("_platform"), "dreamwidth".into());
    let name = field("_name");
    opts.insert(name, "night diary".into());
    let p = preview(dir.path(), &opts, make());
    let key = p
        .choices
        .iter()
        .find_map(|v| v["key"].as_str().filter(|s| s.ends_with("_clock")))
        .unwrap()
        .to_owned();
    assert!(!p.ready);
    opts.insert(key.clone(), "earlier".into());
    let early = preview(dir.path(), &opts, make());
    assert!(early.ready);
    opts.insert(key, "later".into());
    let late = preview(dir.path(), &opts, make());
    assert_eq!(
        late.items[0]["source_us"].as_i64().unwrap()
            - early.items[0]["source_us"].as_i64().unwrap(),
        3_600_000_000
    );
}

#[test]
fn skipping_comments_excludes_their_floating_clocks_from_review() {
    let tmp = tempfile::tempdir().unwrap();
    let reply = Entry {
        id: "2".into(),
        post: "1".into(),
        kind: "comment".into(),
        local_date: "2021-11-07T01:30:00".into(),
        ..Entry::default()
    };
    let entries = vec![post("1"), reply];
    let on = preview(tmp.path(), &BTreeMap::new(), group(entries.clone()));
    let comments = on
        .choices
        .iter()
        .filter_map(|c| c["key"].as_str())
        .find(|k| k.ends_with("_comments"))
        .unwrap();
    assert!(!on.ready);
    let off = preview(
        tmp.path(),
        &BTreeMap::from([(comments.into(), "no".into())]),
        group(entries),
    );
    assert!(off.ready);
    assert_eq!(off.entries, 1);
    assert!(
        !off.choices
            .iter()
            .filter_map(|c| c["key"].as_str())
            .any(|k| k.ends_with("_zone") || k.ends_with("_clock"))
    );
}

#[test]
fn tumblr_only_reads_post_references_and_keeps_private_conversations_out() {
    use crate::zip_names::fixtures::{ascii, build_zip};
    use tempfile::TempDir;
    let dir = TempDir::new().unwrap();
    let post=br#"<html><body><h1>ferry</h1><p>before dark</p><img src="../../media/88_0.gif" alt="harbour"><img src="../../messages/hidden/88_0.gif"><div id="footer"><span id="timestamp">April 2nd, 2010 9:13pm</span></div></body></html>"#;
    let inner = build_zip(&[ascii("html/88.html", post), ascii("/style.css", b"")]);
    let bytes=b"GIF89a\x01\x00\x01\x00\x80\x00\x00\xff\xff\xff\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";
    let file = dir.path().join("upload.part");
    std::fs::write(
        &file,
        build_zip(&[
            ascii("posts.zip", &inner),
            ascii("media/88_0.gif", bytes),
            ascii("messages/hidden/88_0.gif", b"private"),
            ascii("media/other.gif", b"other"),
        ]),
    )
    .unwrap();
    let zone = jiff::tz::TimeZone::UTC;
    let day = "2026-12-03".parse().unwrap();
    let (first, _) = plan_standalone(&file, dir.path(), &BTreeMap::new(), &zone, day).unwrap();
    let key = first[0].choices[0]["key"].as_str().unwrap();
    let opts = BTreeMap::from([
        (key.to_owned(), "ferry".into()),
        ("blog_partial".to_owned(), "yes".into()),
    ]);
    let (plans, mut read) = plan_standalone(&file, dir.path(), &opts, &zone, day).unwrap();
    let plan = &plans[0];
    assert!(plan.ready);
    assert_eq!(plan.entries, 1);
    assert_eq!(plan.assets.len(), 1);
    assert_eq!(read(&plan.assets[0]).unwrap(), bytes);
    assert!(plan.lines.iter().any(|l| l.contains("message files")));
    assert_eq!(plan.items[0]["media_digests"].as_object().unwrap().len(), 1);
}

#[test]
fn atom_xhtml_preserves_mixed_text_and_relative_order() {
    let feed=br#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:b="http://schemas.google.com/blogger/2018"><entry><id>1</id><b:type>POST</b:type><content type="xhtml"><div xmlns="http://www.w3.org/1999/xhtml">before <b>middle</b> after &amp; more</div></content></entry></feed>"#;
    let body = &read_xml(&feed[..]).unwrap().entries[0].body;
    assert!(body.find("before").unwrap() < body.find("middle").unwrap());
    assert!(body.find("middle").unwrap() < body.find("after").unwrap());
    assert!(body.contains("& more"));
}

fn wxr(url: &str, title: &str, items: &str) -> Vec<u8> {
    let url_tag = if url.is_empty() {
        String::new()
    } else {
        format!("<wp:base_blog_url>{url}</wp:base_blog_url>")
    };
    let title_tag = if title.is_empty() {
        String::new()
    } else {
        format!("<title>{title}</title>")
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:wp="http://wordpress.org/export/1.2/" xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:excerpt="http://wordpress.org/export/1.2/excerpt/" xmlns:dc="http://purl.org/dc/elements/1.1/"><channel>{title_tag}{url_tag}<wp:wxr_version>1.2</wp:wxr_version>{items}</channel></rss>"#
    )
    .into_bytes()
}

fn wxr_post(id: &str, title: &str, date_gmt: &str, body: &str) -> String {
    format!(
        r#"<item><wp:post_type>post</wp:post_type><wp:post_id>{id}</wp:post_id><title>{title}</title><dc:creator>Pat</dc:creator><wp:post_date_gmt>{date_gmt}</wp:post_date_gmt><wp:status>publish</wp:status><category>travel</category><content:encoded><![CDATA[<p>{body}</p>]]></content:encoded></item>"#
    )
}

fn wxr_attachment(id: &str, parent: &str, url: &str, caption: &str) -> String {
    format!(
        r#"<item><wp:post_type>attachment</wp:post_type><wp:post_id>{id}</wp:post_id><wp:post_parent>{parent}</wp:post_parent><wp:attachment_url>{url}</wp:attachment_url><title>photo {id}</title><excerpt:encoded>{caption}</excerpt:encoded></item>"#
    )
}

#[test]
fn wordpress_zip_merges_multipart_chunks_bom_attachments_and_omissions() {
    use crate::zip_names::fixtures::{ascii, build_zip};
    use std::io::Cursor;

    let mut bom_part = vec![0xef, 0xbb, 0xbf];
    bom_part.extend_from_slice(&wxr(
        " https://example.wordpress.com/ ",
        "   ",
        &format!(
            "{}<item><wp:post_type>nav_menu_item</wp:post_type><wp:post_id>90</wp:post_id></item>",
            wxr_post("1", "first crossing", "2012-04-01 08:00:00", "clear skies")
        ),
    ));
    let mut overflow_items = String::new();
    for i in 0..70 {
        overflow_items.push_str(&format!(
            "<item><wp:post_type>custom_{i:02}</wp:post_type><wp:post_id>{}</wp:post_id></item>",
            1000 + i
        ));
    }
    let second_part = wxr(
        "https://example.wordpress.com",
        "  Harbour Notes  ",
        &format!(
            "{}{}{overflow_items}",
            wxr_post("2", "second crossing", "2012-04-02 09:30:00", "calm sea"),
            "<item><wp:post_type>nav_menu_item</wp:post_type><wp:post_id>91</wp:post_id></item>"
        ),
    );
    // Attachment-only chunk (zero posts/pages) referencing a post in part 0.
    let attach_part = wxr(
        "https://example.wordpress.com/",
        "",
        &wxr_attachment("50", "1", "https://example.wordpress.com/a.jpg", "dock"),
    );

    let archive = build_zip(&[
        ascii("export/site.000.xml", &bom_part),
        ascii("export/site.001.XML", &second_part),
        ascii("site.002.xml", &attach_part),
        ascii("__MACOSX/export/._site.000.xml", b"junk"),
        ascii("export/.DS_Store", b"junk"),
    ]);
    let blog = read_zip_with_limits(Cursor::new(&archive), MAX_EXPORT_BYTES, MAX_ENTRIES).unwrap();
    assert_eq!(blog.platform, "wordpress");
    assert_eq!(blog.id, "https://example.wordpress.com");
    assert_eq!(blog.title, "Harbour Notes");
    assert_eq!(blog.entries.len(), 2);
    assert_eq!(blog.attachments["1"].len(), 1);
    assert_eq!(blog.omitted["nav_menu_item"], 2);
    assert!(blog.omitted.contains_key("other"));
    assert_eq!(blog.omitted.values().sum::<usize>(), 72);

    let tmp = tempfile::tempdir().unwrap();
    let zip_path = tmp.path().join("wp-export.zip");
    std::fs::write(&zip_path, &archive).unwrap();
    assert!(claims_path(&zip_path));
    assert!(
        crate::registry::claims(solstone_core_import::RegistrySource::OldBlogs, &zip_path).unwrap()
    );

    let zone = jiff::tz::TimeZone::UTC;
    let today = "2026-12-05".parse().unwrap();
    let (plans, _) =
        plan_standalone(&zip_path, tmp.path(), &BTreeMap::new(), &zone, today).unwrap();
    assert!(
        !plans[0].ready,
        "omitted non-post item types must hold review"
    );
    assert_eq!(plans[0].entries, 2);
    assert!(
        !plans[0]
            .lines
            .iter()
            .any(|l| l.contains(&review::copy("unplacedmedia")))
    );

    let confirmed = BTreeMap::from([("blog_partial".to_owned(), "yes".to_owned())]);
    let (plans, mut read_asset) =
        plan_standalone(&zip_path, tmp.path(), &confirmed, &zone, today).unwrap();
    assert!(plans[0].ready);
    assert!(plans[0].assets.is_empty());
    assert!(plans[0].items.iter().any(|item| {
        item["entry"]["id"] == "1"
            && item["entry"]["linked_attachments"]
                .as_array()
                .unwrap()
                .len()
                == 1
    }));
    let dummy = crate::takeout::plan::PlannedAsset {
        member: crate::takeout::Member::from_index(0, 0),
        file_name: "a.jpg".into(),
        digest: String::new(),
        at: jiff::Timestamp::UNIX_EPOCH,
        media: crate::takeout::keep::Media::Image,
        keep_original: false,
        process: false,
    };
    assert!(read_asset(&dummy).is_err());
}

#[test]
fn wordpress_zip_matches_standalone_identity_and_handles_duplicate_attachments() {
    use crate::zip_names::fixtures::{ascii, build_zip};

    let post_xml = wxr_post("7", "ferry", "2011-05-10 12:00:00", "salt air");
    let att_xml = wxr_attachment("70", "7", "https://example.org/p.jpg", "bow");
    let orphan_xml = wxr_attachment("99", "999", "https://example.org/orphan.jpg", "stray");

    // Standalone file with UTF-8 BOM, whitespace-padded blog URL, and duplicated attachment.
    let mut standalone_bytes = vec![0xef, 0xbb, 0xbf];
    standalone_bytes.extend_from_slice(&wxr(
        "  https://example.org/  ",
        "Log",
        &format!("{post_xml}{att_xml}{att_xml}"),
    ));

    // Overlapping ZIP chunks repeating the identical post + attachment, plus one unmatched attachment.
    let chunk_a = wxr(
        "https://example.org",
        "Log",
        &format!("{post_xml}{att_xml}"),
    );
    let chunk_b = wxr(
        "https://example.org/",
        "Log",
        &format!("{post_xml}{att_xml}{orphan_xml}"),
    );
    let overlap_zip = build_zip(&[ascii("a.xml", &chunk_a), ascii("b.xml", &chunk_b)]);
    let clean_zip = build_zip(&[ascii("only.xml", &chunk_a)]);

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let xml_path = root.join("standalone.xml");
    let overlap_path = root.join("overlap.zip");
    let clean_path = root.join("clean.zip");
    std::fs::write(&xml_path, &standalone_bytes).unwrap();
    std::fs::write(&overlap_path, &overlap_zip).unwrap();
    std::fs::write(&clean_path, &clean_zip).unwrap();

    let zone = jiff::tz::TimeZone::UTC;
    let today = "2026-12-05".parse().unwrap();
    let opts = BTreeMap::new();

    // Overlapping identical post + attachment deduplicates cleanly while keeping real unplacedmedia.
    let (overlap_plans, _) = plan_standalone(&overlap_path, root, &opts, &zone, today).unwrap();
    assert_eq!(overlap_plans[0].entries, 1);
    assert_eq!(overlap_plans[0].skipped, 1);
    assert_eq!(
        overlap_plans[0].items[0]["entry"]["linked_attachments"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let unplaced_label = format!("{} (1)", review::copy("unplacedmedia"));
    assert!(
        overlap_plans[0].lines.iter().any(|l| l == &unplaced_label),
        "{:?}",
        overlap_plans[0].lines
    );

    // Import standalone BOM XML first, then re-import clean ZIP -> zero entries, zero conflicts, zero unplacedmedia.
    let (standalone_plans, _) = plan_standalone(&xml_path, root, &opts, &zone, today).unwrap();
    assert!(standalone_plans[0].ready);
    assert_eq!(standalone_plans[0].entries, 1);
    make_live(root, &standalone_plans[0], "20261205_010000");

    let (repeat_zip, _) = plan_standalone(&clean_path, root, &opts, &zone, today).unwrap();
    assert_eq!(repeat_zip[0].entries, 0);
    assert_eq!(repeat_zip[0].skipped, 1);
    assert!(!repeat_zip[0].choices.iter().any(|c| {
        c["key"]
            .as_str()
            .is_some_and(|k| k.starts_with("blog_conflict_"))
    }));
    assert!(
        !repeat_zip[0]
            .lines
            .iter()
            .any(|l| l.contains(&review::copy("unplacedmedia"))),
        "re-imported post with matched attachment must not report unplacedmedia: {:?}",
        repeat_zip[0].lines
    );

    // Conflicting versions of the same post ID across ZIP chunks trigger explicit variant choice.
    let edited = wxr(
        "https://example.org",
        "Log",
        &wxr_post("7", "ferry", "2011-05-10 12:00:00", "heavy fog"),
    );
    let conflict_path = root.join("conflict.zip");
    std::fs::write(
        &conflict_path,
        build_zip(&[ascii("a.xml", &chunk_a), ascii("b.xml", &edited)]),
    )
    .unwrap();
    let (conflict_plans, _) = plan_standalone(&conflict_path, root, &opts, &zone, today).unwrap();
    assert!(!conflict_plans[0].ready);
    assert!(conflict_plans[0].choices.iter().any(|c| {
        c["key"]
            .as_str()
            .is_some_and(|k| k.starts_with("blog_variant_"))
    }));
}

#[test]
fn wordpress_zip_empty_blog_url_prompts_for_name_matching_standalone() {
    use crate::zip_names::fixtures::{ascii, build_zip};

    let tmp = tempfile::tempdir().unwrap();
    let zone = jiff::tz::TimeZone::UTC;
    let today = "2026-12-05".parse().unwrap();
    let p1 = wxr(
        "   ",
        "Untitled",
        &wxr_post("1", "a", "2011-01-01 00:00:00", "one"),
    );
    let p2 = wxr(
        "///",
        "Untitled",
        &wxr_post("2", "b", "2011-01-02 00:00:00", "two"),
    );
    let zip_path = tmp.path().join("nameless.zip");
    let xml_path = tmp.path().join("nameless.xml");
    std::fs::write(
        &zip_path,
        build_zip(&[ascii("0.xml", &p1), ascii("1.xml", &p2)]),
    )
    .unwrap();
    std::fs::write(&xml_path, &p1).unwrap();

    for path in [&zip_path, &xml_path] {
        let (plans, _) = plan_standalone(path, tmp.path(), &BTreeMap::new(), &zone, today).unwrap();
        assert!(!plans[0].ready);
        assert!(
            plans[0]
                .choices
                .iter()
                .any(|c| c["key"].as_str().is_some_and(|k| k.ends_with("_name")))
        );
    }
}

#[test]
fn posts_xml_routes_between_wordpress_and_tumblr_without_double_charging_budget() {
    use crate::zip_names::fixtures::{ascii, build_zip};
    use std::io::Cursor;

    for member_name in ["posts.xml", "posts/posts.xml"] {
        let mut wp_posts = vec![0xef, 0xbb, 0xbf];
        wp_posts.extend_from_slice(&wxr(
            "https://example.org",
            "Blog",
            &wxr_post("1", "one", "2012-01-01 00:00:00", &"a".repeat(600)),
        ));
        let wp_second = wxr(
            "https://example.org",
            "Blog",
            &wxr_post("2", "two", "2012-01-02 00:00:00", "short"),
        );
        // Tight cumulative budget: fits both once, fails if member_name were charged twice.
        let total = (wp_posts.len() + wp_second.len()) as u64;
        let wp_zip = build_zip(&[
            ascii(member_name, &wp_posts),
            ascii("extra.xml", &wp_second),
        ]);
        let blog = read_zip_with_limits(Cursor::new(&wp_zip), total, MAX_ENTRIES).unwrap();
        assert_eq!(blog.platform, "wordpress");
        assert_eq!(blog.entries.len(), 2);

        let tumblr_ok = br#"<?xml version="1.0" encoding="UTF-8"?><tumblr version="1.0"><posts><post id="42" unix-timestamp="1521158400" tumblelog="harbour"><regular-title>fog</regular-title><regular-body>quiet</regular-body></post></posts></tumblr>"#;
        let tumblr_zip = build_zip(&[
            ascii(member_name, tumblr_ok),
            ascii("media/extra.gif", b"GIF89a"),
        ]);
        let blog =
            read_zip_with_limits(Cursor::new(&tumblr_zip), MAX_EXPORT_BYTES, MAX_ENTRIES).unwrap();
        assert_eq!(blog.platform, "tumblr");
        assert_eq!(blog.entries.len(), 1);

        let tumblr_bad = br#"<tumblr version="1.0"><posts><post/></posts></tumblr>"#;
        let bad_zip = build_zip(&[ascii(member_name, tumblr_bad)]);
        let err =
            read_zip_with_limits(Cursor::new(&bad_zip), MAX_EXPORT_BYTES, MAX_ENTRIES).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(
            err.to_string().contains("ambiguous Tumblr post identity"),
            "unexpected error: {err}"
        );
    }
}

#[test]
fn wordpress_zip_rejects_invalid_mixed_ambiguous_oversized_and_unsafe_archives() {
    use crate::zip_names::fixtures::{Member, UTF8_FLAG, ascii, build_zip, unproved};
    use std::io::{Cursor, Write};

    let valid_a = wxr(
        "https://a.example",
        "A",
        &wxr_post("1", "one", "2013-01-01 00:00:00", "alpha"),
    );
    let valid_a2 = wxr(
        "https://a.example",
        "A",
        &wxr_post("2", "two", "2013-01-02 00:00:00", "beta"),
    );
    let valid_b = wxr(
        "https://b.example",
        "B",
        &wxr_post("2", "two", "2013-01-02 00:00:00", "beta"),
    );
    let valid_empty_id = wxr(
        "",
        "A",
        &wxr_post("2", "two", "2013-01-02 00:00:00", "beta"),
    );
    let empty_wxr = wxr("https://a.example", "A", "");
    let generic_rss = b"<rss><channel><title>feed</title></channel></rss>";
    let blogger_atom = br#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:b="http://schemas.google.com/blogger/2018"><id>tag:blogger.com,1999:blog-1</id></feed>"#;
    let truncated = &valid_a[..valid_a.len() / 2];

    let colliding_xml = build_zip(&[
        Member {
            name: vec![0x82, b'.', b'x', b'm', b'l'],
            flags: 0,
            extra: Vec::new(),
            data: valid_a.clone(),
        },
        Member {
            name: "é.xml".as_bytes().to_vec(),
            flags: UTF8_FLAG,
            extra: Vec::new(),
            data: valid_a2.clone(),
        },
    ]);

    let mut symlink_zip = build_zip(&[ascii("link.xml", &valid_a)]);
    let cd_pos = symlink_zip
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .unwrap();
    symlink_zip[cd_pos + 4..cd_pos + 6].copy_from_slice(&0x0314_u16.to_le_bytes());
    symlink_zip[cd_pos + 38..cd_pos + 42].copy_from_slice(&(0o120777_u32 << 16).to_le_bytes());
    assert_eq!(
        ZipArchive::new(Cursor::new(&symlink_zip))
            .unwrap()
            .by_index(0)
            .unwrap()
            .unix_mode(),
        Some(0o120777)
    );

    let mut deflated_buf = Vec::new();
    {
        let mut writer = zip::ZipWriter::new(Cursor::new(&mut deflated_buf));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        writer.start_file("part.xml", opts).unwrap();
        writer.write_all(&valid_a).unwrap();
        writer.finish().unwrap();
    }
    let def_cd = deflated_buf
        .windows(4)
        .position(|w| w == b"PK\x01\x02")
        .unwrap();
    deflated_buf[22..26].copy_from_slice(&10_u32.to_le_bytes());
    deflated_buf[def_cd + 24..def_cd + 28].copy_from_slice(&10_u32.to_le_bytes());
    assert_eq!(
        ZipArchive::new(Cursor::new(&deflated_buf))
            .unwrap()
            .by_index(0)
            .unwrap()
            .size(),
        10
    );

    let cases: &[(&str, Vec<u8>)] = &[
        (
            "mixed txt",
            build_zip(&[ascii("a.xml", &valid_a), ascii("readme.txt", b"hi")]),
        ),
        (
            "mixed sql",
            build_zip(&[ascii("a.xml", &valid_a), ascii("db.sql", b"SELECT 1;")]),
        ),
        (
            "truncated chunk",
            build_zip(&[ascii("a.xml", &valid_a), ascii("b.xml", truncated)]),
        ),
        (
            "generic rss chunk",
            build_zip(&[ascii("a.xml", &valid_a), ascii("b.xml", generic_rss)]),
        ),
        (
            "blogger atom chunk",
            build_zip(&[ascii("a.xml", &valid_a), ascii("b.xml", blogger_atom)]),
        ),
        (
            "metadata only",
            build_zip(&[
                ascii("__MACOSX/._a.xml", &valid_a),
                ascii(".DS_Store", b"x"),
            ]),
        ),
        (
            "multiple blogs",
            build_zip(&[ascii("a.xml", &valid_a), ascii("b.xml", &valid_b)]),
        ),
        (
            "mixed empty id",
            build_zip(&[ascii("a.xml", &valid_a), ascii("b.xml", &valid_empty_id)]),
        ),
        ("zero posts", build_zip(&[ascii("empty.xml", &empty_wxr)])),
        (
            "root style.css",
            build_zip(&[ascii("/style.css", b""), ascii("a.xml", &valid_a)]),
        ),
        ("unproved extra", unproved("a.xml", &valid_a)),
        ("colliding xml", colliding_xml),
        ("traversal", build_zip(&[ascii("../x.xml", &valid_a)])),
        ("windows drive", build_zip(&[ascii("C:x.xml", &valid_a)])),
        ("control char", build_zip(&[ascii("a\x01.xml", &valid_a)])),
        ("symlink mode", symlink_zip),
        ("spoofed size", deflated_buf),
    ];

    let tmp = tempfile::tempdir().unwrap();
    for (label, bytes) in cases {
        let err = read_zip_with_limits(Cursor::new(bytes), MAX_EXPORT_BYTES, MAX_ENTRIES)
            .expect_err(&format!("{label} should fail"));
        assert_eq!(err.kind(), io::ErrorKind::InvalidData, "{label}: {err}");
        assert!(
            !err.to_string().contains("Tumblr"),
            "{label} should use neutral wording, got: {err}"
        );
        let path = tmp.path().join(format!("{}.zip", label.replace(' ', "_")));
        std::fs::write(&path, bytes).unwrap();
        assert!(!claims_path(&path), "{label} must not be claimed");
    }

    let pair = build_zip(&[ascii("a.xml", &valid_a), ascii("b.xml", &valid_a2)]);
    let err = read_zip_with_limits(
        Cursor::new(&pair),
        (valid_a.len() + valid_a2.len() - 1) as u64,
        MAX_ENTRIES,
    )
    .unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    assert!(!err.to_string().contains("Tumblr"), "{err}");

    let err = read_zip_with_limits(Cursor::new(&pair), MAX_EXPORT_BYTES, 1).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    assert!(!err.to_string().contains("Tumblr"), "{err}");
}
