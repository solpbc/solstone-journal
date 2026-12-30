// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::content::screen_text::redact_inline;
use crate::folder::{
    StoredFolderActivity, extract_folder_screen_text, extract_non_folder_screen_text,
    join_folder_and_screen_text, render_folder_activity_markdown, sort_folder_events,
};
use crate::markdown::literal_text;

const DAY_MS: i64 = 24 * 60 * 60 * 1_000;
const AT_MS: i64 = 1_800_000_000_000;

fn event(kind: FolderEventKind, path: &str, second: i64) -> StoredFolderEvent {
    StoredFolderEvent {
        key: format!("{second}-{path}"),
        event: kind,
        path: path.to_owned(),
        previous_path: None,
        at: String::new(),
        at_ms: AT_MS + second * 1_000,
        offset_ms: second * 1_000,
        observed_at_ms: Some(AT_MS + second * 1_000 + 400),
        already_there: None,
        file_type: None,
        size: None,
        modified_at_ms: Some(AT_MS + second * 1_000),
        created_at_ms: None,
        platform: None,
        content_hash: None,
        origin_url: None,
        downloaded_by: None,
        source_app: None,
        kind: None,
        landed_file: None,
    }
}

fn added(path: &str, second: i64, size: u64) -> StoredFolderEvent {
    StoredFolderEvent {
        size: Some(size),
        ..event(FolderEventKind::Added, path, second)
    }
}

fn renamed(from: &str, to: &str, second: i64) -> StoredFolderEvent {
    StoredFolderEvent {
        previous_path: Some(from.to_owned()),
        ..event(FolderEventKind::Renamed, to, second)
    }
}

fn activity(events: Vec<StoredFolderEvent>) -> StoredFolderActivity {
    StoredFolderActivity {
        v: 1,
        folder_id: "docs".into(),
        folder_name: "Documents".into(),
        owner_facet: None,
        events,
    }
}

/// The rendered lines with their escaping taken off.
fn lines(events: Vec<StoredFolderEvent>) -> Vec<String> {
    render_folder_activity_markdown(&activity(events))
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .map(plain)
        .collect()
}

fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        out.push(if ch == '\\' {
            chars.next().unwrap_or(ch)
        } else {
            ch
        });
    }
    out.replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

#[test]
fn a_file_has_one_say_however_many_events_it_had() {
    use FolderEventKind::{Changed, Removed};
    let edit = |path: &str, second, size| StoredFolderEvent {
        size: Some(size),
        ..event(Changed, path, second)
    };
    assert_eq!(
        lines(vec![added("a.pdf", 1, 1_000), edit("a.pdf", 2, 3_000)]),
        ["added a.pdf (3 KB)"]
    );
    assert_eq!(
        lines(vec![edit("a.pdf", 1, 1_000), edit("a.pdf", 2, 2_000)]),
        ["edited a.pdf (2 KB)"]
    );
    assert_eq!(
        lines(vec![event(Removed, "a.pdf", 1), added("a.pdf", 2, 5_000)]),
        ["added a.pdf (5 KB)"]
    );
    assert_eq!(
        lines(vec![edit("a.pdf", 1, 1_000), event(Removed, "a.pdf", 2)]),
        ["removed a.pdf (1 KB)"]
    );
    assert_eq!(
        lines(vec![renamed("a.pdf", "b.pdf", 1), edit("b.pdf", 2, 4_000)]),
        ["renamed a.pdf -> b.pdf (4 KB)"]
    );
    assert_eq!(
        lines(vec![
            renamed("a.pdf", "b.pdf", 1),
            event(Removed, "b.pdf", 2),
            added("b.pdf", 3, 6_000)
        ]),
        ["added b.pdf (6 KB)"]
    );
}

#[test]
fn a_file_that_came_back_is_not_gone() {
    use FolderEventKind::Removed;
    // The copy that came back was last changed before the removal.
    let mut gone = event(Removed, "x.zip", 120);
    gone.observed_at_ms = Some(AT_MS + 120_000);
    let mut back = added("x.zip", 60, 7_000);
    back.observed_at_ms = Some(AT_MS + 180_000);
    assert_eq!(lines(vec![back, gone.clone()]), ["added x.zip (7 KB)"]);
    // It came back with its contents.
    let mut landed = added("x.zip", 180, 7_000);
    landed.landed_file = Some("document_transcript.md".into());
    assert_eq!(
        lines(vec![gone.clone(), landed.clone()]),
        ["added x.zip (7 KB)"]
    );
    // And it went after its contents landed.
    landed.offset_ms = 0;
    landed.at_ms = AT_MS;
    landed.observed_at_ms = Some(AT_MS);
    assert_eq!(
        lines(vec![landed, gone]),
        ["added x.zip (7 KB)", "removed x.zip"]
    );
}

#[test]
fn a_file_that_was_already_there_is_told_by_when_it_last_changed() {
    let told = |change: fn(&mut StoredFolderEvent)| {
        let mut file = added("a.pdf", 1, 1_000);
        change(&mut file);
        folder_rows(&[file])[0].verb
    };
    use FolderVerb::{Added, LastChanged};
    // The app's word comes first, both ways.
    assert_eq!(told(|file| file.already_there = Some(true)), LastChanged);
    assert_eq!(
        told(|file| {
            file.already_there = Some(false);
            file.observed_at_ms = Some(file.at_ms + 900 * DAY_MS);
        }),
        Added
    );
    // Then how long after its own date the app saw it.
    assert_eq!(
        told(|file| file.observed_at_ms = Some(file.at_ms + DAY_MS + 1)),
        LastChanged
    );
    assert_eq!(
        told(|file| file.observed_at_ms = Some(file.at_ms + DAY_MS)),
        Added
    );
    // Then, for a record that kept neither, whether its time is its own date.
    assert_eq!(told(|file| file.observed_at_ms = None), LastChanged);
    assert_eq!(
        told(|file| {
            file.observed_at_ms = None;
            file.modified_at_ms = Some(file.at_ms - 1);
        }),
        Added
    );
    // A file that landed with its contents is told the same way.
    assert_eq!(
        told(|file| {
            file.already_there = Some(true);
            file.landed_file = Some("document_transcript.md".into());
        }),
        LastChanged
    );
}

#[test]
fn one_window_can_hold_files_that_were_there_and_files_that_arrived() {
    let mut old = added("old.zip", 1, 1_000);
    old.already_there = Some(true);
    assert_eq!(
        lines(vec![old, added("new.zip", 2, 2_000)]),
        ["last changed old.zip (1 KB)", "added new.zip (2 KB)"]
    );
}

#[test]
fn names_carry_sizes_up_to_eight_files_and_stay_up_to_sixty_four() {
    let files = |count: i64| -> Vec<StoredFolderEvent> {
        (0..count)
            .map(|n| added(&format!("prints/shirt-{n:03}.svg"), n % 60, 1_000))
            .collect()
    };
    let eight = lines(files(8));
    assert_eq!(eight.len(), 1);
    assert!(
        eight[0].starts_with("added 8 files in prints: shirt-000.svg (1 KB), shirt-001.svg (1 KB)"),
        "{eight:?}"
    );
    let nine = lines(files(9));
    assert!(
        nine[0].starts_with(
            "added 9 files in prints (all .svg, 9 KB): shirt-000.svg, shirt-001.svg, "
        ),
        "{nine:?}"
    );
    let most = lines(files(64));
    assert!((0..64).all(|n| most[0].contains(&format!("shirt-{n:03}.svg"))));
    assert_eq!(
        lines(files(65)),
        ["added 65 files in prints (all .svg, 65 KB)"]
    );
}

#[test]
fn loose_files_keep_their_names_beside_a_large_subfolder() {
    let mut events: Vec<_> = (0..60)
        .map(|n| added(&format!("invoice-{n:02}.pdf"), 1, 1_000))
        .collect();
    events.extend((0..40).map(|n| added(&format!("unzipped/part-{n:02}.pdf"), 2, 1_000)));
    let told = lines(events);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("added 100 files (all .pdf, 100 KB): invoice-00.pdf, "));
    assert!((0..60).all(|n| told[0].contains(&format!("invoice-{n:02}.pdf"))));
    assert!(told[0].ends_with("; in unzipped (40)"), "{told:?}");
}

#[test]
fn a_package_is_a_line_and_the_files_outside_it_get_their_own() {
    let mut events: Vec<_> = (0..4_200)
        .map(|n| {
            added(
                &format!("map/node_modules/pkg-{:03}/{n}.js", n / 14),
                3,
                10_000,
            )
        })
        .collect();
    events.push(added("map/package.json", 2, 1_000));
    events.push(added("map/src/main.ts", 2, 2_000));
    assert_eq!(
        lines(events),
        [
            "added 2 files in map: package.json (1 KB), src/main.ts (2 KB)",
            "added 4,200 files in map/node_modules (all .js, 42.0 MB): in pkg-000 (14), \
             pkg-001 (14), pkg-002 (14), pkg-003 (14), pkg-004 (14), pkg-005 (14) and 294 more folders",
        ]
    );
}

#[test]
fn a_moved_tree_is_one_move() {
    let events: Vec<_> = (0..20)
        .map(|n| {
            let inner = ["cad", "photos", "notes"][n % 3];
            renamed(
                &format!("active/kiosk/{inner}/{n:02}.psd"),
                &format!("2025/kiosk/{inner}/{n:02}.psd"),
                1,
            )
        })
        .collect();
    let told = lines(events.clone());
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0]
            .starts_with("moved 20 files from active/kiosk to 2025/kiosk (all .psd): cad/00.psd, "),
        "{told:?}"
    );
    let rows = folder_rows(&events);
    let group = rows[0].group.as_ref().unwrap();
    assert_eq!(group.from_folder.as_deref(), Some("active/kiosk"));
    assert_eq!(group.folder, "2025/kiosk");
    assert_eq!(
        lines(vec![
            renamed("a.zip", "archive/a.zip", 1),
            renamed("b.zip", "archive/b.zip", 1)
        ]),
        ["moved 2 files from Documents to archive: a.zip, b.zip"]
    );
}

#[test]
fn a_move_from_the_top_folder_names_it_as_the_heading_does() {
    let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let split = format!("{}\u{2028}{}", &secret[..12], &secret[12..]);
    let mut wrong = Vec::new();
    for (name, shown) in [
        ("Fish & Chips [old]", "Fish & Chips [old]"),
        // Long plain names look like tokens to the guess from length.
        (
            "Tax-Return-2025-Supporting-Documents",
            "Tax-Return-2025-Supporting-Documents",
        ),
        (secret, "[REDACTED]"),
        (split.as_str(), "[REDACTED]"),
    ] {
        let mut moved = activity(vec![
            renamed("a.zip", "archive/a.zip", 1),
            renamed("b.zip", "archive/b.zip", 1),
        ]);
        moved.folder_name = name.to_owned();
        let text = render_folder_activity_markdown(&moved);
        let told = plain(&text);
        let expected = format!(
            "## 00:01 · Folder: {shown}\n- moved 2 files from {shown} to archive: a.zip, b.zip\n"
        );
        if told != expected {
            wrong.push(format!("{name:?} is told as {told:?}, not {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn no_name_a_device_sent_starts_a_new_line() {
    for separator in ['\u{2028}', '\u{2029}'] {
        let odd = |text: &str| text.replace('~', &separator.to_string());
        let secret = "ghp_abcdefgh~ijklmnopqrstuvwxyz0123456789";
        let mut download = added(&odd("plans~/no~tes.pdf"), 1, 1_000);
        download.kind = Some(odd("PDF~document"));
        download.origin_url = Some(odd("https://files.example/~get"));
        download.source_app = Some(odd("Brow~ser"));
        let mut moves: Vec<_> = (0..12)
            .map(|n| {
                renamed(
                    &odd(&format!("ol~d/{n}.o~ne")),
                    &odd(&format!("ne~w/{n}.o~ne")),
                    70,
                )
            })
            .collect();
        moves.push(download);
        moves.push(renamed(&odd("fir~st.txt"), &odd("seco~nd.txt"), 130));
        moves.push(added(&odd(&format!("trips/{secret}")), 200, 1_000));
        let mut told = activity(moves);
        told.folder_name = odd("My~ files");
        let text = render_folder_activity_markdown(&told);
        assert!(!text.contains(['\u{2028}', '\u{2029}']), "{text:?}");
        assert!(!text.contains("ijklmnop"), "{text:?}");
        let shown = plain(&text);
        for part in ["Folder: My files", "notes.pdf", "first.txt", "second.txt"] {
            assert!(shown.contains(part), "{part}: {shown}");
        }
    }
}

#[test]
fn renames_are_listed_until_there_are_many() {
    let clips = |count: usize| -> Vec<StoredFolderEvent> {
        (0..count)
            .map(|n| {
                renamed(
                    &format!("trip/MVI_{n}.MOV"),
                    &format!("trip/lake-{n}.mov"),
                    1,
                )
            })
            .collect()
    };
    assert_eq!(lines(clips(3)).len(), 3);
    assert_eq!(
        lines(clips(4)),
        [
            "renamed 4 files in trip: MVI_0.MOV -> lake-0.mov, MVI_1.MOV -> lake-1.mov, \
          MVI_2.MOV -> lake-2.mov, MVI_3.MOV -> lake-3.mov"
        ]
    );
}

#[test]
fn a_file_whose_contents_landed_keeps_its_own_row() {
    let mut landed = added("report.pdf", 1, 1_000);
    landed.kind = Some("documents".into());
    landed.landed_file = Some("document_transcript.md".into());
    let mut events = vec![landed];
    // Its later removal is a second event on the same path, and doesn't hide it.
    events.push(event(FolderEventKind::Removed, "report.pdf", 2));
    events.extend((0..9).map(|n| added(&format!("{n}.zip"), 3, 1_000)));
    let told = lines(events.clone());
    assert_eq!(told.len(), 3, "{told:?}");
    assert_eq!(told[0], "added report.pdf (1 KB, documents)");
    assert_eq!(told[1], "removed report.pdf");
    assert_eq!(folder_file_counts(&events), (10, 1));
}

#[test]
fn downloads_keep_where_they_came_from() {
    let from = |n: usize, host: &str| StoredFolderEvent {
        origin_url: Some(format!("https://{host}/get/{n}")),
        downloaded_by: Some("Firefox".into()),
        ..added(&format!("{n}.iso"), 1, 1_000)
    };
    let few = lines(vec![from(0, "a.example"), from(1, "b.example")]);
    assert_eq!(
        few,
        [
            "added 2 files: 0.iso (1 KB) from https://a.example/get/0 via Firefox, \
          1.iso (1 KB) from https://b.example/get/1 via Firefox"
        ]
    );
    let many: Vec<_> = (0..9)
        .map(|n| from(n, ["a.example", "b.example"][n % 2]))
        .collect();
    assert!(lines(many)[0].starts_with(
        "added 9 files (all .iso, 9 KB) from a.example, b.example via Firefox: 0.iso"
    ));
    // One download among many isn't where the group came from.
    let mut one: Vec<_> = (0..9)
        .map(|n| added(&format!("{n}.iso"), 1, 1_000))
        .collect();
    one[3] = from(3, "a.example");
    let told = lines(one);
    assert!(
        told[0].starts_with("added 9 files (all .iso, 9 KB): 0.iso, "),
        "{told:?}"
    );
    assert!(told[0].contains("3.iso from a.example, 4.iso"), "{told:?}");
    let scattered: Vec<_> = (0..9).map(|n| from(n, &format!("{n}.example"))).collect();
    assert!(lines(scattered)[0].starts_with("added 9 files (all .iso, 9 KB) via Firefox: "));
}

#[test]
fn a_group_claims_only_what_is_true_of_its_files() {
    let mut events: Vec<_> = ["a.json", "b.json", "c.ts", "d.md"]
        .map(|name| added(name, 1, 1_000))
        .to_vec();
    let group = |events: &[StoredFolderEvent]| folder_rows(events)[0].group.clone().unwrap();
    assert_eq!(folder_rows(&events)[0].size, Some(4_000));
    assert!(group(&events).extensions.is_empty(), "half isn't most");
    events[2].path = "c.json".into();
    assert_eq!(group(&events).extensions, [".json"]);
    assert!(!group(&events).one_extension);
    events[3].size = None;
    assert_eq!(folder_rows(&events)[0].size, None);
}

#[test]
fn a_secret_is_masked_and_takes_no_other_name_with_it() {
    let names = ["statement.pdf", "receipt.pdf", "notes.pdf"];
    for folder in ["1Password", "Work/passwords", "passwd"] {
        let events = names
            .iter()
            .map(|name| added(&format!("{folder}/{name}"), 1, 1_000))
            .collect();
        let told = lines(events);
        assert!(names.iter().all(|name| told[0].contains(name)), "{told:?}");
        assert!(told[0].contains(folder), "{told:?}");
    }
    let mut beside: Vec<_> = (0..9)
        .map(|n| added(&format!("{n}.pdf"), 1, 1_000))
        .collect();
    beside.push(added("0-password.pdf", 1, 1_000));
    let told = lines(beside);
    assert!(
        (0..9).all(|n| told[0].contains(&format!("{n}.pdf"))),
        "{told:?}"
    );

    // Long plain names look like tokens once they're away from their path.
    let long = "Tax-Return-2025-Supporting-Documents";
    assert_ne!(redact_inline(long), long);
    let mut events: Vec<_> = (0..70)
        .map(|n| added(&format!("{long}/{long}-{}/{n}.pdf", n % 2), 1, 1_000))
        .collect();
    assert_eq!(
        lines(events.clone()),
        [format!(
            "added 70 files in {long} (all .pdf, 70 KB): in {long}-0 (35), {long}-1 (35)"
        )]
    );
    events.truncate(2);
    events[0].path = format!("{long}/{long}");
    events[1].path = format!("{long}/a.pdf");
    let told = lines(events);
    assert!(told[0].contains(&format!("in {long}: ")), "{told:?}");

    let mut typed = added("backup.ghp_abcdefghijklmnopqrstuvwxyz0123456789", 1, 1_000);
    typed.file_type = Some("ghp_abcdefghijklmnopqrstuvwxyz0123456789".into());
    typed.source_app = Some("ghp_abcdefghijklmnopqrstuvwxyz0123456789".into());
    assert!(!lines(vec![typed])[0].contains("abcdefghijklmnop"));

    let token = "sk-proj-abcdefghijklmnopqrstuvwxyz0123456789ABCDEF";
    assert!(!redact_inline(token).contains("abcdefghijklmnop"));
    for count in [1, 3, 12] {
        let mut events: Vec<_> = (0..count)
            .map(|n| added(&format!("{n}.pdf"), 1, 1_000))
            .collect();
        events[0].path = format!("{token}.txt");
        events[0].origin_url = Some("https://files.example/a?token=secret123456".into());
        let told = lines(events).join("\n");
        assert!(!told.contains("abcdefghijklmnop"), "{told}");
        assert!(!told.contains("secret123456"), "{told}");
    }
}

#[test]
fn a_record_stored_before_these_fields_reads_and_writes_back_unchanged() {
    let stored = r#"{"v":1,"folder_id":"docs","folder_name":"Documents","events":[{"key":"k","event":"added","path":"a.pdf","at":"2021-06-04T12:00:00-06:00","at_ms":1622829600000,"offset_ms":0,"size":1000,"modified_at_ms":1622829600000}]}"#;
    let record: StoredFolderActivity = serde_json::from_str(stored).unwrap();
    assert_eq!(serde_json::to_string(&record).unwrap(), stored);
    assert_eq!(lines(record.events), ["last changed a.pdf (1 KB)"]);
}

#[test]
fn grouped_text_and_recognized_text_come_apart_as_they_were_joined() {
    let events = (0..30)
        .map(|n| added(&format!("set/{n}.svg"), n * 9, 1_000))
        .collect();
    let folder = render_folder_activity_markdown(&activity(events));
    let text = "text recognized from your screens.\n\n## 00:00 · code\n- Hello\n";
    let joined = join_folder_and_screen_text(&folder, text);
    assert_eq!(extract_folder_screen_text(&joined), folder);
    assert_eq!(extract_non_folder_screen_text(&joined), text.trim());
}

/// Many made-up windows: nothing is dropped, doubled or miscounted.
#[test]
fn every_file_is_in_one_row_and_small_groups_name_them_all() {
    let mut seed = 0x2026_1228_u64;
    let mut roll = |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    let folders = ["", "a", "a/b", "a/b/c", "d", "1Password", "d/e f"];
    for _ in 0..400 {
        let count = 1 + roll(150);
        let mut events: Vec<_> = (0..count)
            .map(|_| {
                let folder = folders[roll(folders.len() as u64) as usize];
                let name = format!("n{}.{}", roll(120), ["pdf", "zip", "h"][roll(3) as usize]);
                let path = if folder.is_empty() {
                    name
                } else {
                    format!("{folder}/{name}")
                };
                let second = roll(300) as i64;
                match roll(5) {
                    0 => event(FolderEventKind::Removed, &path, second),
                    1 => event(FolderEventKind::Changed, &path, second),
                    2 => renamed(&format!("from/{}", base(&path)), &path, second),
                    3 => renamed(&format!("{path}.old"), &path, second),
                    _ => added(&path, second, roll(1_000_000)),
                }
            })
            .collect();
        sort_folder_events(&mut events);
        let rows = folder_rows(&events);
        let mut told: Vec<&str> = rows
            .iter()
            .flat_map(|row| &row.members)
            .map(|member| events[member.event].path.as_str())
            .collect();
        told.sort_unstable();
        let mut paths: Vec<&str> = events.iter().map(|event| event.path.as_str()).collect();
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(told, paths);
        assert_eq!(folder_file_counts(&events), (paths.len(), 0));
        assert!(
            rows.iter()
                .all(|row| row.group.is_some() == (row.members.len() > 1))
        );

        let text = render_folder_activity_markdown(&activity(events.clone()));
        assert_eq!(text.matches("\n- ").count(), rows.len());
        for row in rows
            .iter()
            .filter(|row| row.members.len() <= SEARCHABLE_NAMES)
        {
            for member in &row.members {
                let name = literal_text(&redact_inline(base(&events[member.event].path)));
                assert!(text.contains(&name), "{name} is missing from {text}");
            }
        }
    }
}
