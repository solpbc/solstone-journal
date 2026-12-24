// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io::Write as _;
use std::path::Path;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;

fn tiny_png() -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(2, 2, image::Rgba([220, 140, 40, 255]));
    let mut buf = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut buf, image::ImageFormat::Png)
        .expect("encode png");
    buf.into_inner()
}

fn tiny_jpeg() -> Vec<u8> {
    let img = image::RgbImage::from_pixel(2, 2, image::Rgb([200, 120, 30]));
    let mut buf = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut buf, image::ImageFormat::Jpeg)
        .expect("encode jpeg");
    buf.into_inner()
}

fn fake_heic_bytes() -> Vec<u8> {
    // Authentic ISO Media HEIF/HEVC ftyp box header (matching Apple Journal's exported `.jpeg`).
    let mut data = Vec::new();
    data.extend_from_slice(&24_u32.to_be_bytes());
    data.extend_from_slice(b"ftypheic");
    data.extend_from_slice(&0_u32.to_be_bytes());
    data.extend_from_slice(b"mif1heic");
    data
}

fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
    let file = fs::File::create(path).expect("create zip");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    for (name, bytes) in files {
        writer.start_file(*name, options).expect("start zip file");
        writer.write_all(bytes).expect("write zip bytes");
    }
    writer.finish().expect("finish zip");
}

fn sample_entry_html(photo_src: &str, extra_body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Solstone Export Probe</title></head>
<body>
<div class="pageContainer">
  <div class="pageHeader">Tuesday, December 1, 2026</div>
  <div class="reflectionPrompt">What stood out today?</div>
  <div class="assetGrid">
    <div id="STATE-1" class="gridItem assetType_stateOfMind">
      <div class="stateOfMindLabel">Pleasant</div>
      <div class="stateOfMindContext">Calm</div>
    </div>
    <div id="MAP-1" class="gridItem assetType_genericMap">
      <div class="gridItemOverlayHeader">Boulder, CO</div>
    </div>
    <div id="WORKOUT-1" class="gridItem assetType_motionActivity">
      <div class="activityType">Outdoor Walk</div>
      <div class="activityMetricsDistance">3.2 mi</div>
    </div>
    <div id="AUDIO-1" class="gridItem assetType_audio">
      <audio controls><source src="../Resources/VOICE-1.m4a" type="audio/mp4"></audio>
      <div class="audioDuration">0:14</div>
    </div>
  </div>
  <div class="title">Solstone Export Probe</div>
  <div class='bodyText'>
    <p class="p1"><span class="s1">First paragraph with <a href="https://example.com">a link</a>.</span></p>
    <p class="p2"><span class="s1">&#8203;</span></p>
    <div class="anchoredAttachment leading">
      <div id="PHOTO-1" class="gridItem assetType_photo">
        <img src="{photo_src}" />
      </div>
    </div>
    <p class="p3"><span class="s1">Second paragraph after inline photo.</span></p>
    {extra_body}
  </div>
  <div class="followUpPrompt">Anything to revisit tomorrow?</div>
  <img class="photoBannerIcon" src="../Resources/photos_icon.heic" />
</div>
</body>
</html>"#
    )
}

#[test]
fn fixes_utc_filename_date_bug_strips_chrome_and_handles_heic_in_jpeg() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();
    let zip_path = tmp.path().join("AppleJournalEntries.zip");

    let html = sample_entry_html("../Resources/EC8BD3FA.jpeg", "");
    let index_html = r#"<html><body><a href="Entries/2026-12-02_Solstone_Export_Probe.html">Dec 1, 2026 — Solstone Export Probe</a></body></html>"#;
    // Cocoa timestamp 817879756.8 = 2026-12-02T04:49:16.8Z = 2026-12-01 21:49:16.8 MST (America/Denver).
    let photo_sidecar = br#"{"date":817879756.8001924}"#;
    let voice_sidecar = br#"{"date":817879810.0}"#;
    let heic = fake_heic_bytes();
    let chrome = fake_heic_bytes();
    let fake_m4a = b"ftypM4A dummy-audio-bytes";

    write_zip(
        &zip_path,
        &[
            ("__MACOSX/AppleJournalEntries/._index.html", b"junk"),
            ("AppleJournalEntries/index.html", index_html.as_bytes()),
            (
                "AppleJournalEntries/Entries/2026-12-02_Solstone_Export_Probe.html",
                html.as_bytes(),
            ),
            ("AppleJournalEntries/Resources/EC8BD3FA.jpeg", &heic),
            ("AppleJournalEntries/Resources/EC8BD3FA.json", photo_sidecar),
            ("AppleJournalEntries/Resources/VOICE-1.m4a", fake_m4a),
            ("AppleJournalEntries/Resources/VOICE-1.json", voice_sidecar),
            ("AppleJournalEntries/Resources/photos_icon.heic", &chrome),
        ],
    );

    assert!(claims_path(&zip_path));

    let denver = TimeZone::get("America/Denver").expect("denver tz");
    let today = Date::new(2026, 12, 2).unwrap();
    let planned = plan(&journal, &zip_path, &denver, today).expect("plan");

    assert!(planned.refusal.is_none());
    assert_eq!(planned.entries, 1);
    assert_eq!(planned.heic_skipped, 1);
    assert!(
        planned.images.is_empty(),
        "raw HEIC-in-jpeg must be skipped cleanly"
    );
    assert_eq!(planned.audio.len(), 1);
    assert_eq!(planned.audio[0].file_name, "VOICE-1.m4a");
    assert_eq!(planned.audio[0].day, "20261201");
    assert_eq!(planned.audio[0].owner_timestamp, "20261201_215010");

    // Must land on 2026-12-01 (local pageHeader + sidecar), NOT 2026-12-02 (Apple's UTC filename bug)!
    assert_eq!(planned.files.len(), 1);
    assert_eq!(planned.files[0].day, "20261201");
    let body = &planned.files[0].contents;
    assert!(body.contains("Solstone Export Probe"));
    assert!(body.contains("> What stood out today?"));
    assert!(body.contains("First paragraph with [a link](https://example.com)."));
    assert!(body.contains("Second paragraph after inline photo."));
    assert!(body.contains("> Anything to revisit tomorrow?"));
    assert!(body.contains("- Mood: Pleasant · Calm"));
    assert!(body.contains("- Place: Boulder, CO"));
    assert!(body.contains("- Workout: Outdoor Walk · 3.2 mi"));
    assert!(!body.contains('\u{200B}'));
    assert!(!body.contains("anchoredAttachment"));
    assert!(planned.summary.contains("1 HEIC photo was left out"));
}

#[test]
fn unzipped_folder_with_converted_jpeg_and_media_only_upgrade_on_reimport() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();

    // First import: raw folder where photo is HEIC (skipped), audio is present.
    let folder = tmp.path().join("AppleJournalEntries");
    fs::create_dir_all(folder.join("Entries")).unwrap();
    fs::create_dir_all(folder.join("Resources")).unwrap();

    let html = sample_entry_html("../Resources/EC8BD3FA.heic", "");
    fs::write(
        folder.join("Entries/2026-12-02_Solstone_Export_Probe.html"),
        &html,
    )
    .unwrap();
    fs::write(folder.join("Resources/EC8BD3FA.heic"), fake_heic_bytes()).unwrap();
    fs::write(
        folder.join("Resources/EC8BD3FA.json"),
        br#"{"date":817879756.8001924}"#,
    )
    .unwrap();
    fs::write(folder.join("Resources/VOICE-1.m4a"), b"audio-bytes-1").unwrap();
    fs::write(
        folder.join("Resources/VOICE-1.json"),
        br#"{"date":817879810.0}"#,
    )
    .unwrap();

    assert!(claims_path(&folder));
    let denver = TimeZone::get("America/Denver").expect("denver tz");
    let today = Date::new(2026, 12, 2).unwrap();

    let first = plan(&journal, &folder, &denver, today).expect("first plan");
    assert_eq!(first.entries, 1);
    assert_eq!(first.images.len(), 0);
    assert_eq!(first.audio.len(), 1);
    assert_eq!(first.heic_skipped, 1);

    // Simulate segment publication + state commit.
    let seg_dir = journal
        .join("chronicle")
        .join(&first.files[0].day)
        .join(STREAM)
        .join(&first.files[0].segment);
    fs::create_dir_all(&seg_dir).unwrap();
    fs::write(seg_dir.join("note_transcript.md"), &first.files[0].contents).unwrap();
    commit(&journal, &first.updates).expect("commit first");

    // Second import: same folder now has converted `.jpg` sibling (or Mac-converted `.zip`).
    fs::remove_file(folder.join("Resources/EC8BD3FA.heic")).unwrap();
    fs::write(folder.join("Resources/EC8BD3FA.jpg"), tiny_jpeg()).unwrap();

    let second = plan(&journal, &folder, &denver, today).expect("second plan");
    assert_eq!(second.entries, 0, "unchanged text must not duplicate entry");
    assert_eq!(second.matched, 1);
    assert_eq!(second.files.len(), 0);
    assert_eq!(
        second.audio.len(),
        0,
        "already-imported audio must not duplicate"
    );
    assert_eq!(
        second.images.len(),
        1,
        "newly converted JPEG must come in on upgrade"
    );
    assert_eq!(second.images[0].file_name, "EC8BD3FA.jpg");
    assert_eq!(second.images[0].title, "Solstone Export Probe");
    assert_eq!(second.images[0].owner_timestamp, "20261201_214916");
    assert_eq!(second.heic_skipped, 0);
    assert!(second.finish_display.is_some());

    // Commit upgrade, then third import is a complete no-op.
    commit(&journal, &second.updates).expect("commit second");
    let third = plan(&journal, &folder, &denver, today).expect("third plan");
    assert_eq!(third.entries, 0);
    assert_eq!(third.matched, 1);
    assert!(third.images.is_empty());
    assert!(third.audio.is_empty());
    assert!(third.updates.is_empty());
}

#[test]
fn edits_on_same_day_produce_note_edited_diff_and_png_is_preserved() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();

    let zip1 = tmp.path().join("export1.zip");
    let html1 = sample_entry_html("../Resources/PIC-1.png", "");
    write_zip(
        &zip1,
        &[
            (
                "Entries/2026-12-01_Solstone_Export_Probe.html",
                html1.as_bytes(),
            ),
            ("Resources/PIC-1.png", &tiny_png()),
            ("Resources/PIC-1.json", br#"{"date":817840800.0}"#),
        ],
    );

    let utc = TimeZone::UTC;
    let today = Date::new(2026, 12, 2).unwrap();
    let first = plan(&journal, &zip1, &utc, today).expect("first");
    assert_eq!(first.entries, 1);
    assert_eq!(first.images.len(), 1);
    assert_eq!(first.images[0].file_name, "PIC-1.png");

    let seg_dir = journal
        .join("chronicle")
        .join(&first.files[0].day)
        .join(STREAM)
        .join(&first.files[0].segment);
    fs::create_dir_all(&seg_dir).unwrap();
    fs::write(seg_dir.join("note_transcript.md"), &first.files[0].contents).unwrap();
    commit(&journal, &first.updates).expect("commit");

    let zip2 = tmp.path().join("export2.zip");
    let html2 = sample_entry_html("../Resources/PIC-1.png", "<p>Added evening reflection.</p>");
    write_zip(
        &zip2,
        &[
            (
                "Entries/2026-12-01_Solstone_Export_Probe.html",
                html2.as_bytes(),
            ),
            ("Resources/PIC-1.png", &tiny_png()),
            ("Resources/PIC-1.json", br#"{"date":817840800.0}"#),
        ],
    );
    let second = plan(&journal, &zip2, &utc, today).expect("second");
    assert_eq!(second.entries, 1);
    assert_eq!(second.matched, 1);
    assert!(second.images.is_empty(), "unchanged PNG must dedupe");
    assert_eq!(second.files.len(), 1);
    assert!(
        second.files[0]
            .contents
            .contains("Added evening reflection.")
    );
    assert!(
        second.files[0]
            .contents
            .starts_with(&first.files[0].contents),
        "the edit goes after what the recording already holds"
    );
}

#[test]
fn non_apple_journal_zip_and_symlinks_are_not_claimed() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let other_zip = tmp.path().join("other.zip");
    write_zip(
        &other_zip,
        &[(
            "Entries/hello.html",
            b"<html><body><p>Plain website</p></body></html>",
        )],
    );
    assert!(!claims_path(&other_zip));

    #[cfg(unix)]
    {
        let real_dir = tmp.path().join("real");
        fs::create_dir_all(real_dir.join("Entries")).unwrap();
        let html = sample_entry_html("../Resources/missing.jpg", "");
        fs::write(real_dir.join("Entries/2026-12-01_Entry.html"), &html).unwrap();
        assert!(claims_path(&real_dir));

        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(&real_dir, &link).unwrap();
        assert!(!claims_path(&link), "symlink root must be rejected");
    }
}

#[test]
fn non_ascii_filenames_literal_lt_script_href_and_same_day_photo_entries_hold() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();

    let html_non_ascii = r#"<!DOCTYPE html>
<html><body>
<div class="pageContainer">
  <div class="pageHeader">martes, 1 de diciembre de 2026</div>
  <div class="title">Café Walk</div>
  <div class="bodyText">
    <script>const s = "don't close </div> early";</script>
    <p>Loved it <3 and a < b stayed intact, plus <a href="javascript:alert(1)">blocked</a> and <a href="https://example.com/ok">kept</a>.</p>
  </div>
</div>
</body></html>"#;

    let photo_entry_1 = r#"<!DOCTYPE html>
<html><body>
<div class="pageContainer">
  <div class="pageHeader">1er décembre 2026</div>
  <div class="assetGrid">
    <div class="gridItem assetType_photo"><img src="../Resources/A.png" /></div>
  </div>
</div>
</body></html>"#;

    let photo_entry_2 = r#"<!DOCTYPE html>
<html><body>
<div class="pageContainer">
  <div class="pageHeader">2026년 12월 1일</div>
  <div class="assetGrid">
    <div class="gridItem assetType_photo"><img src="../Resources/B.png" /></div>
  </div>
</div>
</body></html>"#;

    // Entry with unparsed header + 2020 flashback photo must keep its 2026 filename date.
    let flashback_entry = r#"<!DOCTYPE html>
<html><body>
<div class="pageContainer">
  <div class="pageHeader">Unparseable Header</div>
  <div class="assetGrid">
    <div class="gridItem assetType_photo"><img src="../Resources/OLD.png" /></div>
  </div>
  <div class="bodyText"><p>Looking back at an old trip.</p></div>
</div>
</body></html>"#;

    let zip_path = tmp.path().join("edge-cases.zip");
    // 2020-01-01T12:00:00Z in Cocoa seconds: 1577880000 - 978307200 = 599572800.0
    write_zip(
        &zip_path,
        &[
            ("Entries/日記_2026年12月.html", html_non_ascii.as_bytes()),
            (
                "Entries/2026-12-01_Photo_One.html",
                photo_entry_1.as_bytes(),
            ),
            (
                "Entries/2026-12-01_Photo_Two.html",
                photo_entry_2.as_bytes(),
            ),
            (
                "Entries/2026-12-01_Flashback.html",
                flashback_entry.as_bytes(),
            ),
            ("Resources/A.png", &tiny_png()),
            ("Resources/B.png", &tiny_png()),
            ("Resources/OLD.png", &tiny_png()),
            ("Resources/OLD.json", br#"{"date":599572800.0}"#),
        ],
    );

    let utc = TimeZone::UTC;
    let today = Date::new(2026, 12, 2).unwrap();
    let preview = preview_size(&zip_path, &journal, &utc).expect("preview");
    let planned = plan(&journal, &zip_path, &utc, today).expect("plan");

    assert_eq!(
        planned.entries, 4,
        "all 4 same-day entries must be kept without collision"
    );
    assert_eq!(preview.recordings.len(), planned.files.len());
    assert_eq!(
        planned.files.iter().map(|f| f.units).sum::<u64>(),
        4,
        "all 4 same-day entries must appear in segment units"
    );

    // Commit all 4 entries and confirm repeat preview_size matches plan (0 false edits on photo-only entries).
    for file in &planned.files {
        let seg_dir = journal
            .join("chronicle")
            .join(&file.day)
            .join(STREAM)
            .join(&file.segment);
        fs::create_dir_all(&seg_dir).unwrap();
        fs::write(seg_dir.join("note_transcript.md"), &file.contents).unwrap();
    }
    commit(&journal, &planned.updates).expect("commit");
    let preview_again = preview_size(&zip_path, &journal, &utc).expect("preview again");
    assert!(
        preview_again.recordings.is_empty(),
        "photo-only entries must not appear changed on repeat preview"
    );

    let joined: String = planned
        .files
        .iter()
        .map(|f| f.contents.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(joined.contains("Loved it <3 and a < b stayed intact"));
    assert!(joined.contains("[kept](https://example.com/ok)"));
    assert!(!joined.contains("javascript:alert"));
    assert!(!joined.contains("don't close"));
    assert!(
        planned.files.iter().all(|f| f.day == "20261201"),
        "all 4 entries (including Spanish, French, Korean, and flashback) must land on 20261201: {:?}",
        planned.files.iter().map(|f| &f.day).collect::<Vec<_>>()
    );
}

#[test]
fn multi_photo_heic_upgrade_preserves_stable_slot_numbering_across_runs() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let journal = tmp.path().join("journal");
    fs::create_dir_all(&journal).unwrap();

    let folder = tmp.path().join("AppleJournalEntries");
    fs::create_dir_all(folder.join("Entries")).unwrap();
    fs::create_dir_all(folder.join("Resources")).unwrap();

    let html = r#"<!DOCTYPE html>
<html><body>
<div class="pageContainer">
  <div class="pageHeader">Tuesday, December 1, 2026</div>
  <div class="title">Trail Ridge</div>
  <div class="assetGrid">
    <div id="IMG-1" class="gridItem assetType_photo"><img src="../Resources/SLOT-1.png" /></div>
    <div id="IMG-2" class="gridItem assetType_photo"><img src="../Resources/SLOT-2.heic" /></div>
  </div>
</div>
</body></html>"#;
    fs::write(folder.join("Entries/2026-12-01_Trail_Ridge.html"), html).unwrap();
    fs::write(folder.join("Resources/SLOT-1.png"), tiny_png()).unwrap();
    fs::write(folder.join("Resources/SLOT-2.heic"), fake_heic_bytes()).unwrap();

    let utc = TimeZone::UTC;
    let today = Date::new(2026, 12, 2).unwrap();

    // Run 1: slot 1 PNG is ready, slot 2 HEIC is skipped -> slot 1 still gets "(photo 1)".
    let first = plan(&journal, &folder, &utc, today).expect("first plan");
    assert_eq!(first.heic_skipped, 1);
    assert_eq!(first.images.len(), 1);
    assert_eq!(first.images[0].title, "Trail Ridge (photo 1)");

    let seg_dir = journal
        .join("chronicle")
        .join(&first.files[0].day)
        .join(STREAM)
        .join(&first.files[0].segment);
    fs::create_dir_all(&seg_dir).unwrap();
    fs::write(seg_dir.join("note_transcript.md"), &first.files[0].contents).unwrap();
    commit(&journal, &first.updates).expect("commit first");

    // Run 2: converted JPEG for slot 2 arrives -> slot 1 skipped, slot 2 gets "(photo 2)".
    fs::remove_file(folder.join("Resources/SLOT-2.heic")).unwrap();
    fs::write(folder.join("Resources/SLOT-2.jpg"), tiny_jpeg()).unwrap();

    let second = plan(&journal, &folder, &utc, today).expect("second plan");
    assert_eq!(second.heic_skipped, 0);
    assert_eq!(second.images.len(), 1);
    assert_eq!(second.images[0].file_name, "SLOT-2.jpg");
    assert_eq!(second.images[0].title, "Trail Ridge (photo 2)");
}
