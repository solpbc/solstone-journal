// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

use jiff::tz::TimeZone;
use serde_json::{Value, json};
use tempfile::{NamedTempFile, TempDir};

use super::*;
use crate::zip_names::fixtures::{Member, UTF8_FLAG, ascii, build_zip, extra_7075};

const POSTS: &str = "your_facebook_activity/posts/your_posts__check_ins__photos_and_videos_1.json";
const CHAT: &str = "your_facebook_activity/messages/inbox/ada_12/message_1.json";
const COPY: &str = "your_facebook_activity/messages/e2ee_cutover/ada_12/message_1.json";
const A: &str = "your_facebook_activity/posts/media/a.jpg";
const B: &str = "your_facebook_activity/posts/media/b.jpg";
const C: &str = "your_facebook_activity/messages/inbox/ada_12/photos/c.jpg";
/// 2017-07-14T02:40:00Z.
const T: i64 = 1_500_000_000;

fn post(at: i64, uris: &[&str]) -> Value {
    let data: Vec<Value> = uris
        .iter()
        .map(|uri| json!({"media": {"uri": uri}}))
        .collect();
    json!({"timestamp": at, "data": [{"post": "hello"}], "attachments": [{"data": data}]})
}

fn chat(uris: &[&str]) -> Vec<u8> {
    let photos: Vec<Value> = uris.iter().map(|uri| json!({"uri": uri})).collect();
    json!({"participants": [{"name": "Ada"}, {"name": "Robin"}], "title": "Ada",
        "messages": [{"sender_name": "Robin", "timestamp_ms": T * 1000, "photos": photos}]})
    .to_string()
    .into_bytes()
}

fn saved(members: &[Member]) -> NamedTempFile {
    let mut file = NamedTempFile::new().unwrap();
    std::io::Write::write_all(&mut file, &build_zip(members)).unwrap();
    file
}

fn zipped(files: &[(&str, &[u8])]) -> NamedTempFile {
    saved(
        &files
            .iter()
            .map(|(name, data)| ascii(name, data))
            .collect::<Vec<_>>(),
    )
}

fn words(posts: &[Value]) -> Vec<u8> {
    json!(posts).to_string().into_bytes()
}

struct Desk {
    folder: TempDir,
    made: usize,
}

impl Desk {
    fn new() -> Self {
        Self {
            folder: tempfile::tempdir().unwrap(),
            made: 0,
        }
    }

    fn add(
        &mut self,
        waiting: &std::path::Path,
        added: &NamedTempFile,
        dates: &[(&str, &str)],
    ) -> Result<(PathBuf, usize), NotCombined> {
        self.made += 1;
        let to = self.folder.path().join(format!("{}.zip", self.made));
        let before = std::fs::read(waiting).unwrap();
        let selection = dates
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        let done = combine(waiting, added.path(), &to, &selection, &TimeZone::UTC).unwrap();
        assert_eq!(
            std::fs::read(waiting).unwrap(),
            before,
            "the waiting file changed"
        );
        assert_eq!(to.exists(), done.is_ok());
        done.map(|pictures| (to, pictures))
    }
}

fn members(path: &std::path::Path) -> BTreeMap<String, Vec<u8>> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    (0..zip.len())
        .map(|index| {
            let mut entry = zip.by_index(index).unwrap();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            (entry.name().unwrap().into_owned(), bytes)
        })
        .collect()
}

#[cfg(feature = "full-tests")]
#[test]
fn only_empty_pictures_bypass_an_unreadable_volume() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join("missing").join("folder");
    let expected = solstone_core_journal_io::available_disk_bytes(&missing).unwrap_err();
    assert_eq!(expected.kind(), std::io::ErrorKind::NotFound);
    assert!(pictures_fit(&missing, 0).unwrap());
    let error = pictures_fit(&missing, 1).unwrap_err();
    assert_eq!(error.raw_os_error(), expected.raw_os_error());

    let one = zipped(&[(POSTS, &words(&[post(T, &[A])]))]);
    let two = zipped(&[(A, b"picture")]);
    let to = missing.join("combined.zip");
    let error = combine(
        one.path(),
        two.path(),
        &to,
        &BTreeMap::new(),
        &TimeZone::UTC,
    )
    .unwrap_err();
    assert_eq!(error.raw_os_error(), expected.raw_os_error());
    assert!(!to.exists());
}

#[test]
fn parts_added_in_either_order_give_what_one_zip_would() {
    let posts = words(&[post(T, &[A, B])]);
    // The second copy of the chat names a picture the first does not.
    let (first, second) = (chat(&[]), chat(&[C]));
    let texts: [(&str, &[u8]); 3] = [(POSTS, &posts), (CHAT, &first), (COPY, &second)];
    let one = zipped(&texts);
    let two = zipped(&[(A, b"picture a"), (C, b"picture c")]);
    let three = zipped(&[(B, b"picture b"), ("your_facebook_activity/x.mp4", b"film")]);
    let mut whole: Vec<(&str, &[u8])> = texts.to_vec();
    whole.extend([(A, &b"picture a"[..]), (B, b"picture b"), (C, b"picture c")]);
    let whole = members(zipped(&whole).path());

    for (then, last, counts) in [(&two, &three, (2, 1)), (&three, &two, (1, 2))] {
        let mut desk = Desk::new();
        let (half, added) = desk.add(one.path(), then, &[]).unwrap();
        assert_eq!(added, counts.0);
        let (all, added) = desk.add(&half, last, &[]).unwrap();
        assert_eq!(added, counts.1);
        assert_eq!(members(&all), whole);
        assert!(Export::open(&all).unwrap().unwrap().refusal().is_none());
    }
}

#[test]
fn a_picture_with_no_extension_comes_from_another_zip() {
    const PLAIN: &str = "your_facebook_activity/posts/media/1234567890";
    let posts = words(&[post(T, &[PLAIN])]);
    let (one, two) = (zipped(&[(POSTS, &posts)]), zipped(&[(PLAIN, b"picture d")]));
    let mut desk = Desk::new();
    let (all, added) = desk.add(one.path(), &two, &[]).unwrap();
    assert_eq!(added, 1);
    let whole = zipped(&[(POSTS, &posts), (PLAIN, b"picture d")]);
    assert_eq!(members(&all), members(whole.path()));
}

#[test]
fn a_zip_that_brings_nothing_says_which_kind_it_is() {
    let posts = words(&[post(T, &[A])]);
    let one = zipped(&[(POSTS, &posts)]);
    let two = zipped(&[(A, b"picture a")]);
    let mut desk = Desk::new();
    let (half, _) = desk.add(one.path(), &two, &[]).unwrap();
    let mut why = |zip: &NamedTempFile| desk.add(&half, zip, &[]).unwrap_err();
    assert_eq!(why(&two), NotCombined::AlreadyThere);
    assert_eq!(why(&zipped(&[(B, b"another")])), NotCombined::NoneWanted);
    assert_eq!(
        why(&zipped(&[(
            "your_facebook_activity/posts/media/a.mp4",
            b"film"
        )])),
        NotCombined::NoneWanted
    );
}

#[test]
fn an_unusable_zip_is_refused_with_its_reason() {
    let posts = words(&[post(T, &[A, B])]);
    let one = zipped(&[(POSTS, &posts)]);
    let mut not_zip = NamedTempFile::new().unwrap();
    std::io::Write::write_all(&mut not_zip, b"not a zip").unwrap();
    let mut desk = Desk::new();
    let mut why = |zip: &NamedTempFile| desk.add(one.path(), zip, &[]).unwrap_err();
    assert_eq!(why(&not_zip), NotCombined::Unreadable);
    for records in [
        "your_facebook_activity/comments_and_reactions/comments.json",
        "your_facebook_activity/events/your_events.json",
        "wrapper/posts/your_posts_1.json",
        "messages/Ada Example_3.json",
        CHAT,
    ] {
        let zip = zipped(&[(A, b"picture a"), (records, b"[]")]);
        assert_eq!(why(&zip), NotCombined::HoldsRecords, "{records}");
    }
    let huge = NamedTempFile::new().unwrap();
    huge.as_file()
        .set_len(super::archive::MAX_ARCHIVE + 1)
        .unwrap();
    assert_eq!(why(&huge), NotCombined::TooLarge);
    let encrypted = br#"{"participants": ["Ada", "Me"], "threadName": "Ada", "messages": []}"#;
    for name in ["messages/Ada Example_3.json", "Ada Example_3.json"] {
        let zip = zipped(&[(name, encrypted), ("media/a.jpg", b"picture a")]);
        assert_eq!(why(&zip), NotCombined::EncryptedChats, "{name}");
    }
    let (left, right) = (format!("left/{A}"), format!("right/{B}"));
    assert_eq!(
        why(&zipped(&[(&left, b"a"), (&right, b"b")])),
        NotCombined::SeveralFolders
    );
}

#[test]
fn only_wanted_pictures_are_copied_and_take_the_waiting_folder() {
    let posts = words(&[post(
        T,
        &[
            A,
            "https://example.com/z.jpg",
            "../out.jpg",
            "Failed to download media",
        ],
    )]);
    let inside = format!("facebook-one/{POSTS}");
    let one = zipped(&[(&inside, &posts)]);
    let (there, cookie) = (
        format!("facebook-two/{A}"),
        "facebook-two/security_and_login_information/browser_cookies.json",
    );
    let two = zipped(&[
        (&there, b"picture a"),
        (cookie, b"secret"),
        ("Failed to download media", b"no"),
    ]);
    let mut desk = Desk::new();
    let (made, added) = desk.add(one.path(), &two, &[]).unwrap();
    assert_eq!(added, 1);
    let names: Vec<String> = members(&made).into_keys().collect();
    assert_eq!(names, [format!("facebook-one/{A}"), inside]);
}

#[test]
fn a_damaged_picture_waits_for_a_good_copy() {
    let posts = words(&[post(T, &[A, B])]);
    let one = zipped(&[(POSTS, &posts)]);
    let mut bytes = build_zip(&[ascii(A, b"picture a"), ascii(B, b"picture b")]);
    let at = bytes.windows(9).position(|w| w == b"picture a").unwrap();
    bytes[at] = b'P';
    let mut two = NamedTempFile::new().unwrap();
    std::io::Write::write_all(&mut two, &bytes).unwrap();
    let mut desk = Desk::new();
    let (half, added) = desk.add(one.path(), &two, &[]).unwrap();
    assert_eq!(added, 1);
    assert!(!members(&half).contains_key(A));
    let good = zipped(&[(A, b"picture a")]);
    let (all, _) = desk.add(&half, &good, &[]).unwrap();
    assert_eq!(members(&all)[A], b"picture a");

    // One whose only wanted picture is damaged brings nothing.
    let only = words(&[post(T, &[A])]);
    let one = zipped(&[(POSTS, &only)]);
    assert_eq!(
        desk.add(one.path(), &two, &[]).unwrap_err(),
        NotCombined::Unreadable
    );
}

#[test]
fn chosen_dates_limit_what_is_copied() {
    let posts = words(&[post(T, &[A]), post(T + 86_400, &[B])]);
    let one = zipped(&[(POSTS, &posts)]);
    let two = zipped(&[(A, b"picture a"), (B, b"picture b")]);
    let mut desk = Desk::new();
    let (made, added) = desk
        .add(one.path(), &two, &[("from", "2017-07-15")])
        .unwrap();
    assert_eq!(added, 1);
    assert!(members(&made).contains_key(B));
}

#[test]
fn a_unicode_path_field_never_breaks_the_new_file() {
    let posts = words(&[post(T, &[A])]);
    let one = zipped(&[(POSTS, &posts)]);
    let two = saved(&[Member {
        name: b"plain.jpg".to_vec(),
        flags: UTF8_FLAG,
        extra: extra_7075(b"plain.jpg", A.as_bytes(), None),
        data: b"picture a".to_vec(),
    }]);
    let mut desk = Desk::new();
    let (made, added) = desk.add(one.path(), &two, &[]).unwrap();
    assert_eq!(added, 1);
    assert_eq!(members(&made)[A], b"picture a");
}

#[test]
fn a_zip_with_only_a_profile_and_pictures_can_be_added() {
    let posts = words(&[post(T, &[A])]);
    let one = zipped(&[(POSTS, &posts)]);
    let profile = "personal_information/profile_information/profile_information.json";
    let two = zipped(&[(A, b"picture a"), (profile, b"{}")]);
    let mut desk = Desk::new();
    let (both, added) = desk.add(one.path(), &two, &[]).unwrap();
    assert_eq!(added, 1);
    assert_eq!(members(&both).into_keys().collect::<Vec<_>>(), [A, POSTS]);
}

#[test]
fn a_zip_with_an_albums_pictures_and_its_list_supplies_them() {
    let list = |uri: &str| {
        json!({"name": "Holiday", "photos": [{"uri": uri, "creation_timestamp": T}]})
            .to_string()
            .into_bytes()
    };
    let album = "your_facebook_activity/posts/album/0.json";
    let (posts, first, other) = (words(&[post(T, &[A])]), list(B), list(C));
    let waiting = zipped(&[(POSTS, &posts), (album, &first), (A, b"picture a")]);
    let added = zipped(&[(album, &other), (B, b"picture b"), (C, b"picture c")]);
    let mut desk = Desk::new();
    let (made, pictures) = desk.add(waiting.path(), &added, &[]).unwrap();
    assert_eq!(pictures, 1);
    let made = members(&made);
    assert_eq!(made[B], b"picture b");
    assert!(!made.contains_key(C));
    assert_eq!(made[album], first);
}
