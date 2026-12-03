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
