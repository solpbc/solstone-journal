use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use jiff::tz::TimeZone;

use super::copy;
use super::{
    MAX_EXPORT_BYTES, MAX_RESOURCE_BYTES, Plan, exceeds_export_ceiling, plan, proposed_notebook,
};

const TODAY: Date = jiff::civil::date(2026, 11, 9);

fn journal() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn write_export(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, body).unwrap();
    path
}

fn export(notes: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE en-export SYSTEM \"http://xml.evernote.com/pub/evernote-export4.dtd\">\n\
         <en-export export-date=\"20261109T235638Z\" application=\"Evernote\" version=\"11.41.9\">\n\
         {notes}\n\
         </en-export>\n"
    )
}

fn note(title: &str, created: &str, updated: &str, inner: &str) -> String {
    let created = optional_stamp("created", created);
    let updated = optional_stamp("updated", updated);
    format!(
        "<note><title>{title}</title>{created}{updated}\
         <content><![CDATA[<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <!DOCTYPE en-note SYSTEM \"http://xml.evernote.com/pub/enml2.dtd\">\
         <en-note>{inner}</en-note>]]></content></note>"
    )
}

fn optional_stamp(name: &str, value: &str) -> String {
    if value.is_empty() {
        String::new()
    } else {
        format!("<{name}>{value}</{name}>")
    }
}

fn plan_at(root: &Path, path: &Path, notebook: &str) -> Plan {
    plan(root, path, notebook, &TimeZone::UTC, TODAY).unwrap()
}

fn keep(root: &Path, planned: &Plan) {
    for file in &planned.files {
        let dir = root
            .join("chronicle")
            .join(&file.day)
            .join("import.evernote")
            .join(&file.segment);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("note_transcript.md"), &file.contents).unwrap();
    }
    super::commit(root, &planned.updates).unwrap();
}

fn stored_names(root: &Path, notebook: &str) -> Vec<String> {
    let dir = root
        .join("config")
        .join("evernote-imports")
        .join(super::notebook_id(notebook))
        .join("notes");
    let mut names = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    names.sort();
    names
}

fn md5_hex(bytes: &[u8]) -> String {
    format!("{:x}", md5::compute(bytes))
}

#[test]
fn golden_sample_is_one_note_dated_at_updated() {
    let root = journal();
    let path = write_export(
        root.path(),
        "sample.enex",
        include_str!("golden-sample.enex"),
    );
    let planned = plan_at(root.path(), &path, "Inbox");
    assert!(planned.refusal.is_none());
    assert_eq!(planned.files.len(), 1);
    assert_eq!(planned.entries, 1);
    let file = &planned.files[0];
    assert_eq!(file.day, "20261109");
    assert_eq!(file.segment, "235552_300");
    assert!(file.contents.contains("River walk"), "{}", file.contents);
    assert!(
        file.contents.contains("EvMarkerAlpha7"),
        "{}",
        file.contents
    );
    assert!(file.contents.contains("EvMarkerBeta3"), "{}", file.contents);
    assert!(file.contents.contains("author: sam"), "{}", file.contents);
    assert!(!file.contents.contains("--en-chs"), "{}", file.contents);
    assert!(!file.contents.contains("eyJpc0VtcHR5"), "{}", file.contents);
    assert!(!file.contents.contains("guid"), "{}", file.contents);
    assert_eq!(planned.updates[0].identity_second, "20261109T235401Z");
    assert_eq!(planned.updates[0].time, "20261109T235552Z");
    assert_eq!(planned.updates[0].notebook, "Inbox");
}

#[test]
fn missing_dates_and_a_future_date_stay_out_of_the_record() {
    let root = journal();
    let body = export(&format!(
        "{}{}{}",
        note("Dated", "", "20200101T120000Z", "<div>from created</div>"),
        note("Blank", "", "", "<div>no date</div>"),
        note(
            "Later",
            "29990101T120000Z",
            "29990101T120000Z",
            "<div>not yet</div>"
        ),
    ));
    let path = write_export(root.path(), "dates.enex", &body);
    let planned = plan_at(root.path(), &path, "Inbox");
    assert!(planned.refusal.is_none());
    assert_eq!(planned.files.len(), 1);
    assert_eq!(planned.files[0].day, "20200101");
    assert!(planned.files[0].contents.contains("from created"));
    assert_eq!(planned.updates.len(), 1);
    assert_eq!(planned.updates[0].original_title, "Dated");
    assert!(
        planned.summary.contains(&copy::no_date(1)),
        "{}",
        planned.summary
    );
    assert!(
        planned.summary.contains(&copy::dated_after_today(1)),
        "{}",
        planned.summary
    );
    assert!(!planned.summary.contains("not yet"));
}

#[test]
fn the_same_note_again_writes_nothing_and_an_edit_keeps_the_earlier_memory() {
    let root = journal();
    let first = write_export(
        root.path(),
        "first.enex",
        &export(&note(
            "River",
            "20200101T120000Z",
            "20200101T120000Z",
            "<div>met by the river</div>",
        )),
    );
    let planned = plan_at(root.path(), &first, "Inbox");
    let original = planned.files[0].contents.clone();
    let day = planned.files[0].day.clone();
    let segment = planned.files[0].segment.clone();
    keep(root.path(), &planned);

    let again = write_export(
        root.path(),
        "again.enex",
        &export(&note(
            "River",
            "20200101T120000Z",
            "20200102T120000Z",
            "<div>met by the river</div>",
        )),
    );
    let same = plan_at(root.path(), &again, "Inbox");
    assert!(same.files.is_empty(), "{}", same.summary);
    assert!(
        same.summary.contains(copy::ALREADY_IN_JOURNAL),
        "{}",
        same.summary
    );
    assert_eq!(same.updates.len(), 1);
    assert_eq!(same.updates[0].time, "20200102T120000Z");
    keep(root.path(), &same);

    let edited = write_export(
        root.path(),
        "edited.enex",
        &export(&note(
            "River",
            "20200101T120000Z",
            "20200103T150000Z",
            "<div>met by the river and stayed</div>",
        )),
    );
    let change = plan_at(root.path(), &edited, "Inbox");
    assert_eq!(change.files.len(), 1);
    assert_eq!(change.files[0].day, "20200103");
    assert_ne!(change.files[0].segment, segment);
    assert!(
        change.files[0].contents.contains("edited"),
        "{}",
        change.files[0].contents
    );
    assert!(
        change.files[0].contents.contains("stayed"),
        "{}",
        change.files[0].contents
    );
    let earlier = fs::read_to_string(
        root.path()
            .join("chronicle")
            .join(&day)
            .join("import.evernote")
            .join(&segment)
            .join("note_transcript.md"),
    )
    .unwrap();
    assert_eq!(earlier, original);
    assert!(
        change.updates[0].rendered.contains("stayed"),
        "{}",
        change.updates[0].rendered
    );
    assert_eq!(change.updates[0].day, "20200103");
}

#[test]
fn a_note_missing_from_the_next_file_stays() {
    let root = journal();
    let both = write_export(
        root.path(),
        "both.enex",
        &export(&format!(
            "{}{}",
            note(
                "One",
                "20200101T120000Z",
                "20200101T120000Z",
                "<div>one</div>"
            ),
            note(
                "Two",
                "20200201T120000Z",
                "20200201T120000Z",
                "<div>two</div>"
            ),
        )),
    );
    let planned = plan_at(root.path(), &both, "Inbox");
    assert_eq!(planned.updates.len(), 2);
    keep(root.path(), &planned);
    let names = stored_names(root.path(), "Inbox");
    let only = write_export(
        root.path(),
        "only.enex",
        &export(&note(
            "One",
            "20200101T120000Z",
            "20200101T120000Z",
            "<div>one</div>",
        )),
    );
    let next = plan_at(root.path(), &only, "Inbox");
    assert!(next.files.is_empty());
    assert_eq!(stored_names(root.path(), "Inbox"), names);
}

#[test]
fn the_same_second_keeps_two_notes_and_a_new_title_stays_on_the_key() {
    let root = journal();
    let first = write_export(
        root.path(),
        "pair.enex",
        &export(&format!(
            "{}{}",
            note(
                "Alpha",
                "20200101T120000Z",
                "20200101T120000Z",
                "<div>alpha body</div>"
            ),
            note(
                "Beta",
                "20200101T120000Z",
                "20200101T120000Z",
                "<div>beta body</div>"
            ),
        )),
    );
    let planned = plan_at(root.path(), &first, "Work");
    assert_eq!(planned.updates.len(), 2);
    assert_eq!(
        planned.files.len(),
        1,
        "notes in the same minute share a transcript"
    );
    assert!(planned.files[0].contents.contains("## Alpha"));
    assert!(planned.files[0].contents.contains("## Beta"));
    keep(root.path(), &planned);
    let names = stored_names(root.path(), "Work");
    assert_eq!(names.len(), 2);

    let renamed = write_export(
        root.path(),
        "renamed.enex",
        &export(&note(
            "Beta renamed",
            "20200101T120000Z",
            "20200101T120100Z",
            "<div>beta body</div>",
        )),
    );
    let next = plan_at(root.path(), &renamed, "Work");
    assert!(next.files.is_empty(), "{}", next.summary);
    assert_eq!(next.updates.len(), 1);
    assert_eq!(next.updates[0].last_title, "Beta renamed");
    assert_eq!(next.updates[0].original_title, "Beta");
    assert_eq!(next.updates[0].disambiguator.as_deref(), Some("Beta"));
    keep(root.path(), &next);
    assert_eq!(stored_names(root.path(), "Work"), names);

    let only_beta = write_export(
        root.path(),
        "beta.enex",
        &export(&note(
            "Beta renamed",
            "20200101T120000Z",
            "20200101T120100Z",
            "<div>beta body</div>",
        )),
    );
    let partial = plan_at(root.path(), &only_beta, "Work");
    assert!(partial.files.is_empty());
    assert!(partial.updates.is_empty());
    assert_eq!(stored_names(root.path(), "Work"), names);
}

#[test]
fn split_filenames_propose_one_name_and_the_typed_name_is_stored() {
    assert_eq!(proposed_notebook("Work.enex"), "Work");
    assert_eq!(proposed_notebook("Work (2).enex"), "Work");
    assert_eq!(proposed_notebook("Work part 3.enex"), "Work");
    assert_eq!(proposed_notebook("/tmp/Work (2).ENEX"), "Work");
    let root = journal();
    let path = write_export(
        root.path(),
        "Work (2).enex",
        &export(&note(
            "Page",
            "20200101T120000Z",
            "20200101T120000Z",
            "<div>page</div>",
        )),
    );
    let preview = super::preview_path(&path).unwrap();
    assert_eq!(preview.notebook, "Work");
    assert!(preview.ready);
    let planned = plan_at(root.path(), &path, "Field notes");
    assert_eq!(planned.notebook, "Field notes");
    assert_eq!(planned.updates[0].notebook, "Field notes");
    let stored_dir = planned.updates[0].notebook.clone();
    keep(root.path(), &planned);
    let parent = root
        .path()
        .join("config")
        .join("evernote-imports")
        .join(super::notebook_id("Field notes"));
    assert!(parent.is_dir());
    assert!(!parent.join(&stored_dir).exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let file = parent
            .join("notes")
            .join(stored_names(root.path(), "Field notes")[0].clone());
        let mode = fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}

#[test]
fn a_deleted_note_is_new_beside_a_live_note_in_a_later_export() {
    let root = journal();
    let path = write_export(
        root.path(),
        "note.enex",
        &export(&note(
            "River",
            "20200101T120000Z",
            "20200101T120000Z",
            "<div>met by the river</div>",
        )),
    );
    let planned = plan_at(root.path(), &path, "Inbox");
    keep(root.path(), &planned);
    let dir = root
        .path()
        .join("chronicle")
        .join(&planned.files[0].day)
        .join("import.evernote")
        .join(&planned.files[0].segment);
    fs::remove_dir_all(&dir).unwrap();
    let again = write_export(
        root.path(),
        "again.enex",
        &export(&format!(
            "{}{}",
            note(
                "River",
                "20200101T120000Z",
                "20200104T120000Z",
                "<div>a later sentence</div>"
            ),
            note(
                "Fresh",
                "20200301T120000Z",
                "20200301T120000Z",
                "<div>a new note</div>"
            ),
        )),
    );
    let next = plan_at(root.path(), &again, "Inbox");
    assert_eq!(next.entries, 2);
    assert!(
        next.files
            .iter()
            .any(|file| file.contents.contains("a later sentence"))
    );
    assert!(
        next.files
            .iter()
            .any(|file| file.contents.contains("a new note"))
    );
    assert!(
        next.updates
            .iter()
            .any(|note| note.original_title == "River")
    );
}

#[test]
fn attachments_follow_the_note_or_leave_a_line() {
    let png = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 31, 21, 196, 137,
    ];
    let pdf = b"%PDF-1.4 note";
    let wav = b"RIFF....WAVE";
    let png_hash = md5_hex(&png);
    let pdf_hash = md5_hex(pdf);
    let wav_hash = md5_hex(wav);
    let png_b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, png);
    let pdf_b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, pdf);
    let wav_b64 = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, wav);
    let inner = format!(
        "<div>with files</div><en-media hash=\"{png_hash}\"/><en-media hash=\"{pdf_hash}\"/>\
         <en-media hash=\"{wav_hash}\"/><en-media hash=\"wrong\"/>"
    );
    let resources = format!(
        "<resource><data encoding=\"base64\">{png_b64}</data><mime>image/png</mime><file-name>dot.png</file-name></resource>\
         <resource><data encoding=\"base64\">{pdf_b64}</data><mime>application/pdf</mime><file-name>page.pdf</file-name></resource>\
         <resource><data encoding=\"base64\">{wav_b64}</data><mime>audio/wav</mime><file-name>clip.wav</file-name></resource>\
         <resource><data encoding=\"base64\">QQ==</data><mime>application/octet-stream</mime><file-name>other.bin</file-name></resource>"
    );
    let body = export(&format!(
        "<note><title>Files</title><created>20200101T120000Z</created><updated>20200101T120500Z</updated>\
         <content><![CDATA[<?xml version=\"1.0\"?><en-note>{inner}</en-note>]]></content>{resources}</note>\
         <note><title>Gone</title><created>20200101T120000Z</created><updated>20200101T120500Z</updated>\
         <content><![CDATA[<?xml version=\"1.0\"?><en-note><div>elsewhere</div><en-media hash=\"missing\"/></en-note>]]></content></note>"
    ));
    let root = journal();
    let path = write_export(root.path(), "files.enex", &body);
    let planned = plan_at(root.path(), &path, "Inbox");
    assert_eq!(planned.images.len(), 1);
    assert_eq!(planned.images[0].file_name, "dot.png");
    assert_eq!(planned.images[0].bytes, png.to_vec());
    assert_eq!(planned.images[0].owner_timestamp, "20200101_120500");
    assert_eq!(planned.pdfs.len(), 1);
    assert_eq!(planned.pdfs[0].bytes, pdf.to_vec());
    assert_eq!(planned.pdfs[0].owner_timestamp, "20200101_120500");
    let text = &planned.files[0].contents;
    assert!(text.contains("clip.wav"), "{text}");
    assert!(text.contains(copy::UNMATCHED_ATTACHMENT), "{text}");
    assert!(text.contains(copy::MISSING_ATTACHMENT), "{text}");
    assert!(!text.contains("dot.png"), "{text}");
    assert!(!text.contains("page.pdf"), "{text}");
}

#[test]
fn an_oversized_resource_leaves_the_line_and_not_the_bytes() {
    let root = journal();
    let path = root.path().join("big.enex");
    let mut file = fs::File::create(&path).unwrap();
    write!(
        file,
        "<?xml version=\"1.0\"?><en-export><note><title>Big</title>\
         <created>20200101T120000Z</created><updated>20200101T120000Z</updated>\
         <content><![CDATA[<?xml version=\"1.0\"?><en-note><div>kept</div><en-media hash=\"none\"/></en-note>]]></content>\
         <resource><data encoding=\"base64\">"
    )
    .unwrap();
    let chunk = vec![b'A'; 1024 * 1024];
    let need = MAX_RESOURCE_BYTES / 3 * 4 + 4;
    let mut left = need;
    while left > 0 {
        let take = left.min(chunk.len());
        file.write_all(&chunk[..take]).unwrap();
        left -= take;
    }
    write!(
        file,
        "</data><mime>application/octet-stream</mime><file-name>big.bin</file-name></resource></note></en-export>"
    )
    .unwrap();
    drop(file);
    let planned = plan_at(root.path(), &path, "Inbox");
    assert_eq!(planned.files.len(), 1);
    assert!(planned.files[0].contents.contains("kept"));
    assert!(
        planned.files[0]
            .contents
            .contains(copy::OVERSIZED_ATTACHMENT)
    );
    assert!(planned.images.is_empty());
    assert!(planned.pdfs.is_empty());
}

#[test]
fn encrypted_text_todos_tasks_tables_and_web_clips() {
    let inner = "\
        <div style=\"display:none;--en-chs:&quot;hidden-marker&quot;\">secret-hidden</div>\
        <script>secret-script</script><style>secret-style</style>\
        <div>Visible clip</div>\
        <en-crypt>CIPHERTEXT-SECRET</en-crypt>\
        <div><en-todo/>buy milk</div>\
        <div><en-todo checked=\"true\"/>done</div>\
        <table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table>\
        <div><a href=\"https://example.com/walk\">the river</a></div>";
    let body = export(&format!(
        "<note><title>Rich</title><created>20200101T120000Z</created><updated>20200101T120000Z</updated>\
         <tag>walk</tag>\
         <note-attributes><author>sam</author><source-url>https://example.com/walk</source-url></note-attributes>\
         <content><![CDATA[<?xml version=\"1.0\"?><en-note>{inner}</en-note>]]></content>\
         <task><title>Send the letter</title><taskStatus>open</taskStatus><dueDate>20261201T000000Z</dueDate></task>\
         </note>"
    ));
    let root = journal();
    let path = write_export(root.path(), "rich.enex", &body);
    let planned = plan_at(root.path(), &path, "Inbox");
    let text = &planned.files[0].contents;
    assert!(text.contains("Visible clip"), "{text}");
    assert!(text.contains(copy::ENCRYPTED_LINE), "{text}");
    assert!(!text.contains("CIPHERTEXT-SECRET"), "{text}");
    assert!(!text.contains("secret-hidden"), "{text}");
    assert!(!text.contains("secret-script"), "{text}");
    assert!(!text.contains("hidden-marker"), "{text}");
    assert!(text.contains("- [ ] buy milk"), "{text}");
    assert!(text.contains("- [x] done"), "{text}");
    assert!(
        text.contains("- [ ] Send the letter, due 2026-12-01"),
        "{text}"
    );
    assert!(text.contains("| A | B |"), "{text}");
    assert!(
        text.contains("the river (https://example.com/walk)"),
        "{text}"
    );
    assert!(text.contains("tags: walk"), "{text}");
    assert!(text.contains("author: sam"), "{text}");
    assert!(text.contains("url: https://example.com/walk"), "{text}");
}

#[test]
fn export_1_and_3_still_import() {
    for (name, system) in [
        (
            "one.enex",
            "http://xml.evernote.com/pub/evernote-export.dtd",
        ),
        (
            "three.enex",
            "http://xml.evernote.com/pub/evernote-export3.dtd",
        ),
    ] {
        let body = format!(
            "<?xml version=\"1.0\"?><!DOCTYPE en-export SYSTEM \"{system}\"><en-export>{}</en-export>",
            note(
                "Old",
                "20200101T120000Z",
                "20200101T120000Z",
                "<div>from an older export</div>"
            )
        );
        let root = journal();
        let path = write_export(root.path(), name, &body);
        let planned = plan_at(root.path(), &path, "Inbox");
        assert!(planned.refusal.is_none(), "{name}");
        assert!(planned.files[0].contents.contains("from an older export"));
    }
}

#[test]
fn an_external_entity_does_not_enter_the_note() {
    let root = journal();
    let secret = root.path().join("secret.txt");
    fs::write(&secret, "EvXxeMarker9182").unwrap();
    let path = root.path().join("xxe.enex");
    fs::write(
        &path,
        format!(
            "<?xml version=\"1.0\"?>\n\
             <!DOCTYPE en-export [<!ENTITY boom SYSTEM \"file://{}\">]>\n\
             <en-export><note><title>Safe &boom;</title>\
             <created>20200101T120000Z</created><updated>20200101T120000Z</updated>\
             <content><![CDATA[<?xml version=\"1.0\"?><en-note><div>plain</div></en-note>]]></content>\
             </note></en-export>\n",
            secret.display()
        ),
    )
    .unwrap();
    let planned = plan_at(root.path(), &path, "Inbox");
    let rendered = planned
        .files
        .iter()
        .map(|file| file.contents.clone())
        .collect::<String>();
    assert!(!rendered.contains("EvXxeMarker9182"));
    assert!(!planned.summary.contains("EvXxeMarker9182"));
    if let Some(file) = planned.files.first() {
        assert!(file.contents.contains("plain"), "{}", file.contents);
    }
}

#[test]
fn a_truncated_export_keeps_the_notes_already_ended() {
    let root = journal();
    let body = format!(
        "<?xml version=\"1.0\"?><en-export>{}<note><title>Broken",
        note(
            "Kept",
            "20200101T120000Z",
            "20200101T120000Z",
            "<div>kept</div>"
        )
    );
    let path = write_export(root.path(), "cut.enex", &body);
    let planned = plan_at(root.path(), &path, "Inbox");
    assert!(planned.refusal.is_none());
    assert_eq!(planned.files.len(), 1);
    assert!(planned.files[0].contents.contains("kept"));
    assert!(
        planned.summary.contains("ended early"),
        "{}",
        planned.summary
    );
}

#[test]
fn a_file_that_is_not_an_export_and_an_empty_export_write_nothing() {
    let root = journal();
    let not_export = write_export(root.path(), "notes.txt", "hello");
    let refused = plan_at(root.path(), &not_export, "Inbox");
    assert_eq!(refused.refusal.as_deref(), Some(copy::NOT_AN_EXPORT));
    assert!(refused.files.is_empty());
    let empty = write_export(
        root.path(),
        "empty.enex",
        "<?xml version=\"1.0\"?><en-export></en-export>",
    );
    let none = plan_at(root.path(), &empty, "Inbox");
    assert_eq!(none.refusal.as_deref(), Some(copy::EMPTY_EXPORT));
    assert!(none.files.is_empty());
}

#[test]
fn the_export_ceiling_is_two_gigabytes() {
    assert!(!exceeds_export_ceiling(64 * 1024 * 1024 + 1));
    assert!(!exceeds_export_ceiling(MAX_EXPORT_BYTES));
    assert!(exceeds_export_ceiling(MAX_EXPORT_BYTES + 1));
}

#[test]
fn notes_six_minutes_apart_open_two_transcripts() {
    let root = journal();
    let path = write_export(
        root.path(),
        "span.enex",
        &export(&format!(
            "{}{}",
            note(
                "Early",
                "20200101T120000Z",
                "20200101T120000Z",
                "<div>early</div>"
            ),
            note(
                "Later",
                "20200101T120600Z",
                "20200101T120600Z",
                "<div>later</div>"
            ),
        )),
    );
    let planned = plan_at(root.path(), &path, "Inbox");
    assert_eq!(planned.files.len(), 2);
    assert_eq!(planned.files[0].segment, "120000_300");
    assert_eq!(planned.files[1].segment, "120600_300");
}

#[test]
fn evernote_notes_emit_receipts_and_carry_them_forward_on_append() {
    let root = journal();
    let first_export = write_export(
        root.path(),
        "first.enex",
        &export(&note(
            "Morning",
            "20200101T120000Z",
            "20200101T120000Z",
            "<div>hello</div><en-crypt>SECRET</en-crypt>",
        )),
    );
    let planned = plan_at(root.path(), &first_export, "Inbox");
    assert_eq!(planned.files.len(), 1);
    let file = &planned.files[0];
    let receipt = file
        .display_receipt
        .as_deref()
        .expect("evernote note emits receipt");
    let transcript_path = root
        .path()
        .join("chronicle")
        .join(&file.day)
        .join(super::STREAM)
        .join(&file.segment)
        .join(solstone_core_format::obsidian::NOTE_TRANSCRIPT_FILE);
    fs::create_dir_all(transcript_path.parent().unwrap()).unwrap();
    fs::write(&transcript_path, &file.contents).unwrap();
    let receipt_path =
        solstone_core_format::stored_markdown::display_receipt_path(&transcript_path);
    fs::create_dir_all(receipt_path.parent().unwrap()).unwrap();
    fs::write(&receipt_path, receipt).unwrap();
    super::commit(root.path(), &planned.updates).unwrap();

    // Append an edit into the same segment and confirm both prior and appended spans verify.
    let second_export = write_export(
        root.path(),
        "second.enex",
        &export(&note(
            "Morning",
            "20200101T120000Z",
            "20200101T120200Z",
            "<div>hello world</div><en-crypt>SECRET</en-crypt>",
        )),
    );
    let appended = plan_at(root.path(), &second_export, "Inbox");
    assert_eq!(appended.files.len(), 1);
    let updated_file = &appended.files[0];
    let updated_receipt = updated_file
        .display_receipt
        .as_deref()
        .expect("appended note carries receipt");
    assert!(
        updated_file.contents.starts_with(&file.contents),
        "the edit goes after what the recording already holds"
    );
    fs::write(&transcript_path, &updated_file.contents).unwrap();
    fs::write(&receipt_path, updated_receipt).unwrap();
    let locale = solstone_core_window_catalog::packaged_locale(Some("en-XA"));
    if locale != solstone_core_window_catalog::ENGLISH {
        let projected = solstone_core_format::stored_markdown::project_file(
            root.path(),
            &transcript_path,
            updated_file.contents.trim(),
            locale,
            None,
        )
        .expect("combined receipt verifies");
        assert_ne!(projected, updated_file.contents.trim());
        assert!(projected.contains("hello"));
        assert!(projected.contains("world"));
        assert!(!projected.contains("[encrypted text]"));
        assert!(!projected.contains("(edited)"));
    }

    // Legacy transcript without a receipt keeps its prior bytes untagged and marks only the new entry.
    fs::remove_file(&receipt_path).unwrap();
    let third_export = write_export(
        root.path(),
        "third.enex",
        &export(&note(
            "Morning",
            "20200101T120000Z",
            "20200101T120300Z",
            "<div>hello world again</div><en-crypt>SECRET</en-crypt>",
        )),
    );
    let legacy_appended = plan_at(root.path(), &third_export, "Inbox");
    assert_eq!(legacy_appended.files.len(), 1);
    let legacy_file = &legacy_appended.files[0];
    assert!(legacy_file.display_receipt.is_some());
    fs::write(&transcript_path, &legacy_file.contents).unwrap();
    fs::write(
        &receipt_path,
        legacy_file.display_receipt.as_deref().unwrap(),
    )
    .unwrap();
    assert!(
        solstone_core_format::stored_markdown::index_stamp(
            root.path(),
            &transcript_path,
            &legacy_file.contents
        )
        .is_some()
    );
}

fn first_file(body: &str) -> Plan {
    let root = journal();
    let path = write_export(root.path(), "characters.enex", &export(body));
    plan_at(root.path(), &path, "Inbox")
}

/// The first note's text as it is shown, with Markdown's references read.
fn shown(inner: &str) -> String {
    let planned = first_file(&note(
        "Signs",
        "20200101T120000Z",
        "20200101T120000Z",
        inner,
    ));
    let mut text = String::new();
    for event in pulldown_cmark::Parser::new_ext(
        &planned.files[0].contents,
        pulldown_cmark::Options::ENABLE_TABLES | pulldown_cmark::Options::ENABLE_TASKLISTS,
    ) {
        match event {
            pulldown_cmark::Event::Text(words) | pulldown_cmark::Event::Code(words) => {
                text.push_str(&words);
            }
            pulldown_cmark::Event::Html(html) | pulldown_cmark::Event::InlineHtml(html) => {
                panic!("words read as markup: {html}")
            }
            pulldown_cmark::Event::TaskListMarker(done) => {
                text.push_str(if done { "[x] " } else { "[ ] " });
            }
            _ => text.push('\n'),
        }
    }
    text
}

#[test]
fn a_note_keeps_every_character_its_export_escapes() {
    for (inner, expected) in [
        ("<div>R&amp;D for A&amp;B</div>", "R&D for A&B"),
        ("<div>5 &lt; 6 and 7 &gt; 3</div>", "5 < 6 and 7 > 3"),
        ("<div>Dear &lt;name&gt;, hi</div>", "Dear <name>, hi"),
        ("<div>the &lt;<b>div</b>&gt; tag</div>", "the <div> tag"),
        ("<div>C:\\Users\\&lt;name&gt;</div>", "C:\\Users\\<name>"),
        ("<div><b>C:\\</b>&lt;img src=y&gt;</div>", "C:\\<img src=y>"),
        // Code would show the references as letters.
        (
            "<div>run `git log &lt;branch&gt;`</div>",
            "run `git log <branch>`",
        ),
        (
            "<div>```</div><div>if a &lt; b:</div><div>```</div>",
            "```\nif a < b:\n```",
        ),
        (
            "<div>class A:</div><div><br/></div><div>    def g(self) -&gt; str:</div>",
            "def g(self) -> str:",
        ),
        // An answer under a quoted line isn't part of the quote.
        ("<div>&gt; theirs</div><div>mine</div>", "> theirs\nmine"),
        ("<div>it&apos;s &quot;so&quot;</div>", "it's \"so\""),
        (
            "<div>it&#39;s caf&#233; &#x1F600;</div>",
            "it's caf\u{e9} \u{1F600}",
        ),
        (
            "<div>caf&eacute;&nbsp;&mdash; &euro;5</div>",
            "caf\u{e9}\u{a0}\u{2014} \u{20ac}5",
        ),
        // Read once: what the owner wrote about a reference stays as written.
        (
            "<div>write &amp;amp; or &amp;lt;</div>",
            "write &amp; or &lt;",
        ),
        ("<div>none of &boom; or &#xD800;</div>", "none of  or"),
        (
            "<div><en-todo/>milk &amp; eggs &lt; 5</div>",
            "[ ] milk & eggs < 5",
        ),
        (
            "<div><en-todo checked=\"true\"/>&nbsp;<b>bread</b></div>",
            "[x] bread",
        ),
        (
            "<div><a href=\"https://example.com/?a=1&amp;b=2\">R&amp;D page</a></div>",
            "R&D page (https://example.com/?a=1&b=2)",
        ),
        (
            "<div><a href=\"https://example.com/&lt;x&gt;\">https://example.com/&lt;x&gt;</a> end</div>",
            "https://example.com/<x> end",
        ),
        (
            "<table><tr><td><en-todo/>Call <b>Ann</b>&nbsp;today</td></tr></table>",
            "Call Ann\u{a0}today",
        ),
        (
            "<table><tr><th>A&amp;B</th></tr><tr><td>1 &lt; 2</td></tr></table>",
            "A&B",
        ),
    ] {
        let text = shown(inner);
        assert!(text.contains(expected), "{inner}: {text:?}");
    }
    let text = shown("<table><tr><th>A&amp;B</th></tr><tr><td>1 &lt; 2</td></tr></table>");
    assert!(text.contains("1 < 2"), "{text:?}");
    let hidden =
        shown("<en-crypt>A&amp;SECRET</en-crypt><style>b&gt;SECRET</style><div>seen</div>");
    assert!(
        !hidden.contains("SECRET") && !hidden.contains('&'),
        "{hidden:?}"
    );
}

/// The web view makes a link of a bare address, and takes a backslash into it.
#[test]
fn a_name_in_angle_brackets_after_an_address_stays_words() {
    for (inner, expected) in [
        (
            "<div>GET https://example.com/users/&lt;id&gt;/posts</div>",
            "GET https://example.com/users/&lt;id&gt;/posts",
        ),
        (
            "<div><a href=\"https://example.com/&lt;id&gt;\">the page</a></div>",
            "the page (https://example.com/&lt;id&gt;)",
        ),
        (
            "<div>`https://example.com/&lt;id&gt;`</div>",
            "&grave;https://example.com/&lt;id&gt;&grave;",
        ),
        ("<div>p = &amp;reg_base;</div>", "p = &amp;reg_base;"),
        // Nothing here needs escaping, so its Markdown is still the owner's.
        ("<div>use `ls` for R&amp;D</div>", "use `ls` for R&D"),
    ] {
        let planned = first_file(&note("API", "20200101T120000Z", "20200101T120000Z", inner));
        let text = &planned.files[0].contents;
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn a_title_with_an_address_keeps_its_name_in_angle_brackets() {
    let title = "www.example.com?id=&lt;id&gt; from &lt;1@example.com&gt;";
    let planned = first_file(&note(
        title,
        "20200101T120000Z",
        "20200101T120000Z",
        "<div>x</div>",
    ));
    let text = &planned.files[0].contents;
    assert!(text.contains(&format!("## {title}\n")), "{text}");
}

#[test]
fn a_title_a_tag_a_task_and_a_file_name_keep_their_characters_and_stay_whole() {
    let planned = first_file(
        "<note><title>R&amp;D: it&apos;s &#53; &lt;days&gt;</title>\
         <created>20200101T120000Z</created><updated>20200101T120000Z</updated>\
         <tag>A &amp; B</tag><tag> </tag><tag>caf&#233;</tag>\
         <note-attributes><author>Ann &amp; Lee</author>\
         <source-url>https://example.com/?a=1&amp;b=&lt;img src=y&gt;</source-url></note-attributes>\
         <content><![CDATA[<?xml version=\"1.0\"?><en-note><div>plain</div></en-note>]]></content>\
         <task><title>Call A &amp; B</title><taskStatus>open</taskStatus></task>\
         <resource><data encoding=\"base64\">QQ==</data><mime>application/octet-stream</mime>\
         <resource-attributes><file-name>A &amp; B.bin</file-name></resource-attributes></resource>\
         </note>",
    );
    assert_eq!(planned.updates[0].last_title, "R&D: it's 5 <days>");
    let text = &planned.files[0].contents;
    for expected in [
        "## R&D: it's 5 &lt;days&gt;",
        "tags: A & B, caf\u{e9}",
        "author: Ann & Lee",
        "url: https://example.com/?a=1&b=&lt;img src=y&gt;",
        "- [ ] Call A & B",
        "A & B.bin",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

/// Keep a note as earlier versions did, without the characters its references
/// stand for.
fn keep_without_references(root: &Path, title: &str, body: &str, inner: &str) -> Plan {
    let path = write_export(
        root,
        "kept.enex",
        &export(&note(title, "20200101T120000Z", "20200101T120000Z", inner)),
    );
    let mut planned = plan_at(root, &path, "Inbox");
    for kept in &mut planned.updates {
        kept.original_title = title.to_owned();
        kept.last_title = title.to_owned();
        kept.rendered = body.to_owned();
    }
    keep(root, &planned);
    planned
}

#[test]
fn a_note_kept_without_its_characters_gets_them_back_once_and_never_twice() {
    // The same note, and the note after it changed in Evernote.
    for (again, updated) in [
        ("<div>R&amp;D met</div>", "20200101T120000Z"),
        ("<div>R&amp;D met and stayed</div>", "20200102T120000Z"),
    ] {
        let root = journal();
        keep_without_references(root.path(), "RD", "RD met", "<div>R&amp;D met</div>");
        let path = write_export(
            root.path(),
            "again.enex",
            &export(&note("R&amp;D", "20200101T120000Z", updated, again)),
        );
        let planned = plan_at(root.path(), &path, "Inbox");
        assert_eq!(planned.updates.len(), 1, "{again}");
        assert_eq!(planned.updates[0].original_title, "RD");
        assert_eq!(planned.updates[0].last_title, "R&D");
        assert!(planned.files[0].contents.contains("edited"));
        assert!(planned.files[0].contents.contains("R&D"));
        keep(root.path(), &planned);
        assert_eq!(stored_names(root.path(), "Inbox").len(), 1);
        assert!(plan_at(root.path(), &path, "Inbox").files.is_empty());
    }
}

#[test]
fn an_edit_that_changes_how_a_note_is_stored_holds_only_the_words_that_changed() {
    let steps = "<div>`make` then `make test`</div><div>C:\\logs\\</div>";
    let more = format!("{steps}<div>build -&gt; ship</div>");
    let edit = |first: &str, then: &str| {
        let root = journal();
        let path = export_of(root.path(), first);
        keep(root.path(), &plan_at(root.path(), &path, "Inbox"));
        let path = write_export(
            root.path(),
            "again.enex",
            &export(&note("River", "20200101T120000Z", "20200102T120000Z", then)),
        );
        plan_at(root.path(), &path, "Inbox").files
    };
    let added = edit(steps, &more);
    let text = &added[0].contents;
    assert!(text.contains("build -&gt; ship"), "{text}");
    assert!(!text.contains("make") && !text.contains("logs"), "{text}");
    assert!(!text.contains("removed"), "{text}");
    let taken = edit(&more, steps);
    let text = &taken[0].contents;
    assert!(!text.contains("make") && !text.contains("logs"), "{text}");
    assert!(text.contains("removed 3 words"), "{text}");

    // An older note with code gets back the one sign it lost.
    let inner = "<div>`make` &gt; log</div>";
    let root = journal();
    keep_without_references(root.path(), "River", "`make`  log", inner);
    let planned = plan_at(root.path(), &export_of(root.path(), inner), "Inbox");
    let (_, edit) = planned.files[0].contents.rsplit_once("## River").unwrap();
    assert!(edit.contains("&gt;") && !edit.contains("make"), "{edit}");

    // One that kept a sign as it was written shows no change. Given a new title
    // and then new words, it's still the one note.
    let inner = "<div>build > ship</div>";
    let root = journal();
    keep_without_references(root.path(), "River", "build > ship", inner);
    let again = |title: &str, day: &str, inner: &str| {
        let path = write_export(
            root.path(),
            "again.enex",
            &export(&note(title, "20200101T120000Z", day, inner)),
        );
        let planned = plan_at(root.path(), &path, "Inbox");
        keep(root.path(), &planned);
        planned
    };
    let planned = again("Creek", "20200102T120000Z", inner);
    assert!(planned.files.is_empty(), "{}", planned.summary);
    let planned = again("Creek", "20200103T120000Z", "<div>build > ship it</div>");
    assert!(planned.files[0].contents.contains("edited"));
    assert_eq!(stored_names(root.path(), "Inbox").len(), 1);
}

#[test]
fn spacing_alone_is_not_a_change_to_a_note_already_here() {
    let inner = "<div>&nbsp;</div><div>&nbsp;&nbsp;met by the river&nbsp;</div>";
    let root = journal();
    keep_without_references(root.path(), "River", "met by the river", inner);
    let path = write_export(
        root.path(),
        "again.enex",
        &export(&note(
            "River",
            "20200101T120000Z",
            "20200101T120000Z",
            inner,
        )),
    );
    let planned = plan_at(root.path(), &path, "Inbox");
    assert!(planned.files.is_empty(), "{}", planned.summary);

    // A sign that comes back by itself doesn't open a quote.
    let inner = "<div>temp &gt; 40</div>";
    let root = journal();
    keep_without_references(root.path(), "River", "temp  40", inner);
    let planned = plan_at(root.path(), &export_of(root.path(), inner), "Inbox");
    let text = &planned.files[0].contents;
    assert!(text.contains("&gt;") && !text.contains("\n>"), "{text}");

    // Words that ran together are a change, and come back apart.
    let inner = "<div>met&nbsp;by the river</div>";
    let root = journal();
    keep_without_references(root.path(), "River", "metby the river", inner);
    let planned = plan_at(root.path(), &export_of(root.path(), inner), "Inbox");
    assert_eq!(planned.files.len(), 1);
    let text = &planned.files[0].contents;
    assert!(text.contains("met\u{a0}by"), "{text}");
}

fn export_of(root: &Path, inner: &str) -> PathBuf {
    let stamp = "20200101T120000Z";
    write_export(
        root,
        "again.enex",
        &export(&note("River", stamp, stamp, inner)),
    )
}

fn tagged_note(title: &str, created: &str, updated: &str, tags: &[&str], inner: &str) -> String {
    let tag_xml: String = tags.iter().map(|tag| format!("<tag>{tag}</tag>")).collect();
    format!(
        "<note><title>{title}</title><created>{created}</created><updated>{updated}</updated>\
         {tag_xml}\
         <content><![CDATA[<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <!DOCTYPE en-note SYSTEM \"http://xml.evernote.com/pub/enml2.dtd\">\
         <en-note>{inner}</en-note>]]></content></note>"
    )
}

#[test]
fn evernote_tags_keep_items_apart_past_32_protect_code_spans_and_resume_legacy_receipts() {
    use sha2::{Digest, Sha256};
    use solstone_core_format::obsidian::NOTE_TRANSCRIPT_FILE;
    use solstone_core_format::stored_markdown::{display_receipt_path, project_file};

    let root = journal();

    // 1. Comma-bearing tag stays whole while list separators localize across all four locales.
    let comma_path = write_export(
        root.path(),
        "comma.enex",
        &export(&tagged_note(
            "Notes",
            "20200101T120000Z",
            "20200101T120000Z",
            &["Home", "Work, personal", "Zebra"],
            "<div>plain</div>",
        )),
    );
    let comma_plan = plan_at(root.path(), &comma_path, "Inbox");
    let comma_file = &comma_plan.files[0];
    assert!(
        comma_file
            .contents
            .contains("tags: Home, Work, personal, Zebra"),
        "{}",
        comma_file.contents
    );
    let comma_receipt = comma_file
        .display_receipt
        .as_deref()
        .expect("comma tags receipt");
    let comma_transcript = root
        .path()
        .join("chronicle")
        .join(&comma_file.day)
        .join(super::STREAM)
        .join(&comma_file.segment)
        .join(NOTE_TRANSCRIPT_FILE);
    let comma_receipt_path = display_receipt_path(&comma_transcript);
    fs::create_dir_all(comma_receipt_path.parent().unwrap()).unwrap();
    fs::write(&comma_transcript, &comma_file.contents).unwrap();
    fs::write(&comma_receipt_path, comma_receipt).unwrap();
    for (locale, sep) in [("ja", "、"), ("zh-Hans", "、"), ("my", "၊ "), ("th", " ")] {
        let projected = project_file(
            root.path(),
            &comma_transcript,
            comma_file.contents.trim(),
            locale,
            None,
        )
        .unwrap_or_else(|| panic!("evernote tags in {locale}"));
        let expected = format!("Home{sep}Work, personal{sep}Zebra");
        assert!(projected.contains(&expected), "{locale}: {projected}");
        assert!(
            !projected.contains("Home, Work") && !projected.contains("personal, Zebra"),
            "{locale}: {projected}"
        );
    }

    // 2. 50 tags bind cleanly and localize in ja.
    let fifty: Vec<String> = (1..=50).map(|n| format!("tag-{n:02}")).collect();
    let fifty_refs: Vec<&str> = fifty.iter().map(String::as_str).collect();
    let fifty_path = write_export(
        root.path(),
        "fifty.enex",
        &export(&tagged_note(
            "Many Tags",
            "20200102T120000Z",
            "20200102T120000Z",
            &fifty_refs,
            "<div>body</div>",
        )),
    );
    let fifty_plan = plan_at(root.path(), &fifty_path, "Inbox");
    let fifty_file = &fifty_plan.files[0];
    let fifty_receipt = fifty_file
        .display_receipt
        .as_deref()
        .expect("50-tag note keeps receipt");
    let fifty_transcript = root
        .path()
        .join("chronicle")
        .join(&fifty_file.day)
        .join(super::STREAM)
        .join(&fifty_file.segment)
        .join(NOTE_TRANSCRIPT_FILE);
    let fifty_receipt_path = display_receipt_path(&fifty_transcript);
    fs::create_dir_all(fifty_receipt_path.parent().unwrap()).unwrap();
    fs::write(&fifty_transcript, &fifty_file.contents).unwrap();
    fs::write(&fifty_receipt_path, fifty_receipt).unwrap();
    let fifty_ja = project_file(
        root.path(),
        &fifty_transcript,
        fifty_file.contents.trim(),
        "ja",
        None,
    )
    .expect("50-tag note projects in ja");
    assert!(fifty_ja.contains(&fifty.join("、")), "{fifty_ja}");

    // 3. Code-span protection across tags and benign trailing-& byte-identity.
    let code_path = write_export(
        root.path(),
        "code.enex",
        &export(&tagged_note(
            "Code Tags",
            "20200103T120000Z",
            "20200103T120000Z",
            &["`x", "&lt;c&gt;", "y`"],
            "<div>body</div>",
        )),
    );
    let code_plan = plan_at(root.path(), &code_path, "Inbox");
    let code_file = &code_plan.files[0];
    assert!(
        code_file
            .contents
            .contains("tags: &grave;x, &lt;c&gt;, y&grave;"),
        "{}",
        code_file.contents
    );
    let code_transcript = root
        .path()
        .join("chronicle")
        .join(&code_file.day)
        .join(super::STREAM)
        .join(&code_file.segment)
        .join(NOTE_TRANSCRIPT_FILE);
    let code_receipt_path = display_receipt_path(&code_transcript);
    fs::create_dir_all(code_receipt_path.parent().unwrap()).unwrap();
    fs::write(&code_transcript, &code_file.contents).unwrap();
    fs::write(
        &code_receipt_path,
        code_file.display_receipt.as_deref().unwrap(),
    )
    .unwrap();
    let code_ja = project_file(
        root.path(),
        &code_transcript,
        code_file.contents.trim(),
        "ja",
        None,
    )
    .expect("code tags project in ja");
    assert!(
        code_ja.contains("&grave;x、&lt;c&gt;、y&grave;"),
        "{code_ja}"
    );
    for rendered in [code_file.contents.as_str(), code_ja.as_str()] {
        for event in pulldown_cmark::Parser::new_ext(
            rendered,
            pulldown_cmark::Options::ENABLE_TABLES | pulldown_cmark::Options::ENABLE_TASKLISTS,
        ) {
            assert!(
                !matches!(
                    event,
                    pulldown_cmark::Event::Code(_)
                        | pulldown_cmark::Event::Html(_)
                        | pulldown_cmark::Event::InlineHtml(_)
                ),
                "unexpected markdown event {event:?} in {rendered}"
            );
        }
    }

    let trailing_amp = first_file(&tagged_note(
        "Amp",
        "20200104T120000Z",
        "20200104T120000Z",
        &["a&amp;", "b"],
        "<div>body</div>",
    ));
    assert!(
        trailing_amp.files[0].contents.contains("tags: a&, b"),
        "{}",
        trailing_amp.files[0].contents
    );

    // 4. Re-import dedup holds for pre-change literal_words bytes when out_of_code is true
    // and a non-final tag ends with `\` or `&`.
    for (tags, legacy_tag_line) in [
        (&["a\\", "&lt;c&gt;"][..], "tags: a\\, &lt;c&gt;"),
        (&["a&amp;", "&lt;c&gt;"][..], "tags: a&, &lt;c&gt;"),
    ] {
        let dedup_root = journal();
        let xml = export(&tagged_note(
            "Edge",
            "20200105T120000Z",
            "20200105T120000Z",
            tags,
            "<div>body</div>",
        ));
        let path = write_export(dedup_root.path(), "edge.enex", &xml);
        let mut planned = plan_at(dedup_root.path(), &path, "Inbox");
        planned.updates[0].rendered = format!("body\n\n{legacy_tag_line}");
        keep(dedup_root.path(), &planned);
        let reimported = plan_at(dedup_root.path(), &path, "Inbox");
        assert!(
            reimported.files.is_empty(),
            "expected no edit for {legacy_tag_line}: {:?}",
            reimported.files
        );
    }

    // 5. Mixed Document::resume_existing: legacy v1 joined EvernoteTags receipt + appended
    // new note with separated tags both verify and project cleanly in ja.
    let mix_root = journal();
    let first_xml = export(&tagged_note(
        "First",
        "20200106T120000Z",
        "20200106T120000Z",
        &["Old", "Joined, tag"],
        "<div>first body</div>",
    ));
    let first_path = write_export(mix_root.path(), "first.enex", &first_xml);
    let first_plan = plan_at(mix_root.path(), &first_path, "Inbox");
    let first_file = &first_plan.files[0];
    let mix_transcript = mix_root
        .path()
        .join("chronicle")
        .join(&first_file.day)
        .join(super::STREAM)
        .join(&first_file.segment)
        .join(NOTE_TRANSCRIPT_FILE);
    let mix_receipt_path = display_receipt_path(&mix_transcript);
    fs::create_dir_all(mix_receipt_path.parent().unwrap()).unwrap();
    fs::write(&mix_transcript, &first_file.contents).unwrap();
    // Replace the receipt on disk with an independent legacy v1 joined receipt (single object range).
    let span_start = first_file
        .contents
        .find("tags: Old, Joined, tag")
        .expect("tags line");
    let span_end = span_start + "tags: Old, Joined, tag".len();
    let legacy_sha = format!("{:x}", Sha256::digest(first_file.contents.as_bytes()));
    let legacy_receipt = format!(
        r#"{{"version":1,"source_sha256":"{legacy_sha}","spans":[{{"start":{span_start},"end":{span_end},"copy":{{"message":"imported","copy":{{"kind":"evernote_tags","tags":{{"start":6,"end":22}}}}}}}}]}}"#
    );
    fs::write(&mix_receipt_path, legacy_receipt).unwrap();
    super::commit(mix_root.path(), &first_plan.updates).unwrap();

    // Append a second note with 2+ tags into the same segment via resume_existing.
    let second_xml = export(&tagged_note(
        "Second",
        "20200106T120000Z",
        "20200106T120000Z",
        &["Home", "Work, personal", "Zebra"],
        "<div>second body</div>",
    ));
    let second_path = write_export(mix_root.path(), "second.enex", &second_xml);
    let second_plan = plan_at(mix_root.path(), &second_path, "Inbox");
    assert_eq!(second_plan.files.len(), 1);
    let combined = &second_plan.files[0];
    assert_eq!(combined.segment, first_file.segment);
    assert!(combined.contents.starts_with(&first_file.contents));
    let combined_receipt = combined
        .display_receipt
        .as_deref()
        .expect("mixed legacy + new receipt preserved");
    fs::write(&mix_transcript, &combined.contents).unwrap();
    fs::write(&mix_receipt_path, combined_receipt).unwrap();
    let combined_ja = project_file(
        mix_root.path(),
        &mix_transcript,
        combined.contents.trim(),
        "ja",
        None,
    )
    .expect("mixed legacy + new transcript projects in ja");
    assert!(
        combined_ja.contains("Old, Joined, tag"),
        "legacy joined tags must stay verbatim: {combined_ja}"
    );
    assert!(
        combined_ja.contains("Home、Work, personal、Zebra"),
        "appended tags must localize separator: {combined_ja}"
    );
}
