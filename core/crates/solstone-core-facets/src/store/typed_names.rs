// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Ids made from names the owner types: a facet's folder name and a custom
//! activity's id.
//!
//! An id stays ASCII, because folder checks, agents and models read it, and it
//! never changes once it is stored. The name itself is kept as typed, in any
//! script.
//!
//! Segments, the trash and an import from another journal know a facet by its
//! folder name alone. So one name gives one id in every journal, and different
//! names must not share one. Written out in Latin letters they can (事业 and 失业
//! are both "shi ye"), and so can long names cut to fit. An id made either way
//! ends with a digest of the name.
//!
//! What a name gives must never change. The tests hold one id in each script.

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_entity_matching::{entity_slug, normalize_resolution_query};
use solstone_core_format::unspaced::{is_mark, is_unspaced_letter};

use crate::hold_facet_trust_lock;

use super::declaration::{
    DestinationObservation, observe_facet_declaration, observe_facet_destination,
};
use super::error::{FacetStoreError, FacetWriteError};
use super::map::list_declared_facet_names;
use super::retired::{first_free_facet_name, retired_facet_entry};
use super::write::create_facet;

/// The longest id made here. A number can still follow it within the 64 bytes
/// a facet's folder name may take.
const MAX_ID_BYTES: usize = 61;

const DIGEST_DIGITS: usize = 8;

/// How one facet name is compared with another. Case, compatibility forms,
/// invisible characters, and the spaces and punctuation between words don't
/// make a second facet, and neither does a space beside a letter of a script
/// written without them. Everything else in the name does, marks included.
/// Folder names compare the same way.
pub fn facet_name_key(name: &str) -> String {
    let written = visible(name);
    let mut key = String::with_capacity(written.len());
    let mut between_words = false;
    let mut after_unspaced = false;
    for character in written.chars() {
        let mark = is_mark(character);
        if !mark && !character.is_alphanumeric() {
            between_words = true;
            continue;
        }
        let unspaced = is_unspaced_letter(character);
        if between_words && !key.is_empty() && !after_unspaced && !unspaced {
            key.push('-');
        }
        between_words = false;
        if !mark {
            after_unspaced = unspaced;
        }
        key.push(character);
    }
    if key.is_empty() { written } else { key }
}

/// A name with case and compatibility forms folded, one space for any run of
/// them, and nothing the owner can't see.
fn visible(name: &str) -> String {
    normalize_resolution_query(name)
        .replace(is_invisible, "")
        .trim()
        .to_owned()
}

/// Characters that show nothing by themselves (Unicode's default ignorables),
/// and the marks that draw a key or a circle round a symbol. Keyboards add
/// them unasked: many put U+FE0F after an emoji.
fn is_invisible(character: char) -> bool {
    matches!(
        character,
        '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{20dd}'..='\u{20e4}'
            | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}

/// The folder name a facet's title gives. Empty for a title with no letters or
/// digits.
pub fn facet_slug(title: &str) -> String {
    let key = facet_name_key(title);
    if !key.contains(char::is_alphanumeric) {
        return String::new();
    }
    typed_id(&key, &key, '-')
}

/// `words` as an id: as they are when they are ASCII and fit, and otherwise
/// written out in Latin letters, cut to fit, with a digest of `name`.
fn typed_id(words: &str, name: &str, separator: char) -> String {
    if words.is_ascii() && words.len() <= MAX_ID_BYTES {
        return words.to_owned();
    }
    let latin = entity_slug(words).replace('_', &separator.to_string());
    let digest = format!("{:x}", Sha256::digest(name.as_bytes()));
    format!(
        "{}{separator}{}",
        shortened(&latin, separator),
        &digest[..DIGEST_DIGITS]
    )
}

/// Words cut to leave room for a digest, at the end of a word where there is
/// one.
fn shortened(words: &str, separator: char) -> &str {
    let longest = MAX_ID_BYTES - DIGEST_DIGITS - 1;
    if words.len() <= longest {
        return words;
    }
    let cut = &words[..longest];
    let whole = if words[longest..].starts_with(separator) {
        cut
    } else {
        cut.rsplit_once(separator).map_or(cut, |(words, _)| words)
    };
    whole.trim_end_matches(separator)
}

/// The names a journal's facets go by: their titles and their folder names.
#[derive(Debug, Clone, Default)]
pub struct FacetNames(HashMap<String, String>);

impl FacetNames {
    /// Every facet's names, apart from those whose declaration is damaged.
    pub fn read(journal_root: &Path) -> Result<Self, FacetStoreError> {
        let mut names = HashMap::new();
        for folder in list_declared_facet_names(journal_root)? {
            if let Ok(Some(facet)) = observe_facet_declaration(journal_root, &folder) {
                names
                    .entry(facet_name_key(&facet.title))
                    .or_insert_with(|| folder.clone());
            }
            names.entry(facet_name_key(&folder)).or_insert(folder);
        }
        names.remove("");
        Ok(Self(names))
    }

    /// The folder of the facet that goes by `name`: its title, its folder
    /// name, or a name that would give that folder name. A facet keeps the
    /// name it was made with when its title changes, in any script.
    pub fn facet(&self, name: &str) -> Option<&str> {
        self.0
            .get(&facet_name_key(name))
            .or_else(|| self.0.get(&facet_slug(name)))
            .map(String::as_str)
    }
}

/// What came of adding a facet by its title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TitledFacet {
    /// It was created, in this folder.
    Created(String),
    /// This facet already goes by that name.
    Exists(String),
    /// The title gives no folder name: it has no letter to begin one with.
    /// Holds what it gave.
    Unusable(String),
}

/// Create a facet titled `title`, in the folder its title gives. A facet that
/// goes by that name already is that facet, and nothing is written. A folder
/// name that leads to a facet it was merged or renamed into gives way to the
/// next free one. A damaged declaration there may be this very facet, so it
/// refuses. Naming and creating are one step under the facet lock, so two
/// requests at once can't make two facets of one name.
pub fn create_titled_facet(
    journal_root: &Path,
    title: &str,
    description: &str,
    color: &str,
    emoji: &str,
    icon: Option<&str>,
) -> Result<TitledFacet, FacetWriteError> {
    let base = facet_slug(title);
    if !base.starts_with(|first: char| first.is_ascii_lowercase()) {
        return Ok(TitledFacet::Unusable(base));
    }
    let _trust = hold_facet_trust_lock(journal_root)?;
    let names = FacetNames::read(journal_root).map_err(FacetWriteError::Read)?;
    if let Some(facet) = names.facet(title) {
        return Ok(TitledFacet::Exists(facet.to_owned()));
    }
    match observe_facet_destination(journal_root, &base).map_err(FacetWriteError::Read)? {
        DestinationObservation::Absent => {}
        DestinationObservation::Ready { .. }
        | DestinationObservation::LegacyWithoutId { .. }
        | DestinationObservation::InvalidId { .. } => return Ok(TitledFacet::Exists(base)),
        DestinationObservation::Malformed(detail) => {
            return Err(FacetWriteError::DeclarationDamaged { detail });
        }
        DestinationObservation::Unreadable(detail) => {
            return Err(FacetWriteError::DeclarationUnreadable { detail });
        }
    }
    let redirects =
        retired_facet_entry(journal_root, &base)?.is_some_and(|entry| entry.redirects());
    let name = if redirects {
        first_free_facet_name(journal_root, &base)?
    } else {
        base
    };
    create_facet(journal_root, &name, title, description, color, emoji, icon)?;
    Ok(TitledFacet::Created(name))
}

/// The id of the activity named `name` in a facet that stores `rows`: the
/// stored activity of that name, or else an id nothing there has. `is_default`
/// says which ids the default activities have. Only an ASCII name can pick a
/// default.
pub fn activity_id_for_name(
    rows: &[Value],
    name: &str,
    is_default: impl Fn(&str) -> bool,
) -> String {
    let base = activity_slug(name);
    if name.is_ascii() && is_default(&base) {
        return base;
    }
    let written = visible(name);
    let row_id = |row: &Value| row.get("id").and_then(Value::as_str).map(str::to_owned);
    let stored = rows.iter().find_map(|row| {
        let id = row_id(row)?;
        let stored_name = match row.get("name").and_then(Value::as_str) {
            Some(name) => name.to_owned(),
            None => id.replace('_', " "),
        };
        (visible(&stored_name) == written).then_some(id)
    });
    if let Some(id) = stored {
        return id;
    }
    let taken =
        |id: &str| is_default(id) || rows.iter().any(|row| row_id(row).as_deref() == Some(id));
    let mut id = base.clone();
    let mut number = 2;
    while taken(&id) {
        id = format!("{base}_{number}");
        number += 1;
    }
    id
}

fn activity_slug(name: &str) -> String {
    let written = visible(name);
    let slug = if name.is_ascii() {
        name.to_ascii_lowercase()
            .replace(|character: char| !character.is_ascii_alphanumeric(), "_")
            .trim_matches('_')
            .to_owned()
    } else if written.contains(char::is_alphanumeric) {
        typed_id(&facet_name_key(name).replace('-', "_"), &written, '_')
    } else {
        String::new()
    };
    if slug.is_empty() {
        "activity".to_owned()
    } else {
        slug
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use serde_json::json;
    use solstone_core_format::folder::is_valid_facet_slug;

    use super::{
        TitledFacet, activity_id_for_name, create_titled_facet, facet_name_key, facet_slug,
    };

    fn declare(root: &Path, folder: &str, title: &str) {
        crate::create_facet(root, folder, title, "", "", "", None).unwrap();
    }

    fn create(root: &Path, title: &str) -> TitledFacet {
        create_titled_facet(root, title, "", "", "", None).unwrap()
    }

    // A folder name can never change once a facet has it, and a second journal
    // must give the same title the same one. These are the names themselves.
    // Never edit one to make this pass: it would split a facet in two.
    #[test]
    fn a_title_always_gives_the_same_folder_name() {
        let names = [
            ("Work & Home!", "work-home"),
            ("low_light_capture", "low-light-capture"),
            ("Mom's", "mom-s"),
            ("Mom’s", "mom-s"),
            ("Team – Ops", "team-ops"),
            ("✈️ Travel", "travel"),
            ("123 start", "123-start"),
            ("🙂", ""),
            ("！！", ""),
            ("工作", "gong-zuo-bc62d1b6"),
            ("会议A", "hui-yi-a-a202b358"),
            ("仕事", "shi-shi-fb7db808"),
            ("ガーデン", "katen-092649b5"),
            ("직장", "jigjang-fdfb4ffa"),
            ("Café", "cafe-850f7dc4"),
            ("Đời sống", "doi-song-b63e8481"),
            ("Работа", "rabota-4913b122"),
            ("Εργασία", "ergasia-d09c99d4"),
            ("งาน", "ngaan-d1623386"),
            ("ວຽກ", "wnyk-e71b2cc0"),
            ("အလုပ်", "alup-5376dbe5"),
            ("ការងារ", "kaarngaar-f152534e"),
            ("काम", "kaam-07cb6426"),
            ("పని", "pni-8f07a9bf"),
            ("عمل", "ml-f0d323c4"),
            ("עבודה", "bvdh-5aec6794"),
            (
                "Quarterly planning and budget review with the platform team 2026",
                "quarterly-planning-and-budget-review-with-the-ec7674aa",
            ),
            (
                "明年春天全家一起去北海道旅行的计划和准备工作清单",
                "ming-nian-chun-tian-quan-jia-yi-qi-qu-bei-hai-dao-lu-30ff6480",
            ),
        ];
        for (title, folder) in names {
            assert_eq!(facet_slug(title), folder, "{title}");
            if folder.starts_with(|first: char| first.is_ascii_lowercase()) {
                assert!(is_valid_facet_slug(&format!("{folder}-99")), "{folder}");
            }
        }
        for title in ["ᲡᲐᲛᲣᲨᲐᲝ".to_owned(), "a".repeat(90), "工".repeat(90)] {
            let folder = facet_slug(&title);
            assert!(is_valid_facet_slug(&format!("{folder}-99")), "{folder}");
        }
    }

    #[test]
    fn different_names_written_alike_get_different_folder_names() {
        for (one, other) in [
            ("事业", "失业"),
            ("会议A", "授课A"),
            ("ข่าว", "ข้าว"),
            ("bán", "bạn"),
            ("か", "が"),
            ("项目1-2", "项目12"),
            (
                "Quarterly planning and budget review with the platform team 2026",
                "Quarterly planning and budget review with the platform crew 2027",
            ),
            (
                "明年春天全家一起去北海道旅行的计划",
                "明年春天全家一起去北海道旅行的费用",
            ),
        ] {
            assert_ne!(facet_slug(one), facet_slug(other), "{one} {other}");
        }
    }

    #[test]
    fn a_name_is_one_name_however_it_is_typed() {
        for (one, other) in [
            ("会议A", "会议a"),
            ("会议A", "会议 A"),
            ("项目、预算", "项目 预算"),
            ("ＷＯＲＫ", "work"),
            ("Cafe\u{301}", "café"),
            // An emoji's variation selector, joiners, and a zero-width space.
            ("✈\u{fe0f} Travel", "✈ travel"),
            ("సాఫ్ట్\u{200c}వేర్", "సాఫ్ట్వేర్"),
            ("งาน\u{200b}บ้าน", "งานบ้าน"),
            ("Plan 1\u{fe0f}\u{20e3}", "plan 1"),
        ] {
            assert_eq!(facet_name_key(one), facet_name_key(other));
            assert_eq!(facet_slug(one), facet_slug(other), "{one} {other}");
        }
    }

    #[test]
    fn a_facet_goes_by_its_title_and_by_its_folder_name() {
        let root = tempfile::tempdir().unwrap();
        // Folder names an earlier version gave these titles.
        declare(root.path(), "cole", "École");
        declare(root.path(), "work---home", "Work & Home");
        // Facets the owner has since renamed.
        declare(root.path(), "job", "Office");
        let work = facet_slug("工作");
        declare(root.path(), &work, "办公");
        for (title, folder) in [
            ("école", "cole"),
            ("Cole", "cole"),
            ("work-home", "work---home"),
            ("Job", "job"),
            ("办公", work.as_str()),
            ("工作", work.as_str()),
        ] {
            assert_eq!(
                create(root.path(), title),
                TitledFacet::Exists(folder.into())
            );
        }
        assert_eq!(
            create(root.path(), "2026年"),
            TitledFacet::Unusable(facet_slug("2026年"))
        );
        assert_eq!(
            create(root.path(), "！！"),
            TitledFacet::Unusable(String::new())
        );
        assert_eq!(
            create(root.path(), "事业"),
            TitledFacet::Created(facet_slug("事业"))
        );
    }

    #[test]
    fn two_requests_at_once_make_one_facet() {
        let root = tempfile::tempdir().unwrap();
        let made: Vec<TitledFacet> = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| create(root.path(), "工作")))
                .collect();
            threads.into_iter().map(|one| one.join().unwrap()).collect()
        });
        let created = |one: &&TitledFacet| matches!(one, TitledFacet::Created(_));
        assert_eq!(made.iter().filter(created).count(), 1, "{made:?}");
        assert_eq!(
            crate::list_declared_facet_names(root.path()).unwrap().len(),
            1
        );
    }

    #[test]
    fn a_damaged_facet_at_the_name_refuses_and_is_left_as_it_is() {
        let root = tempfile::tempdir().unwrap();
        let folder = facet_slug("工作");
        declare(root.path(), &folder, "工作");
        let declaration = root.path().join(format!("facets/{folder}/facet.json"));
        fs::write(&declaration, b"{broken").unwrap();
        assert!(create_titled_facet(root.path(), "工作", "", "", "", None).is_err());
        assert_eq!(fs::read(&declaration).unwrap(), b"{broken");
    }

    #[test]
    fn an_activity_is_the_stored_one_only_by_name() {
        let is_default = |id: &str| id == "email";
        let rows = [
            // What an earlier version stored for a name in another script.
            json!({"id": "activity", "custom": true, "name": "仕事"}),
            json!({"id": "deep_work", "custom": true, "name": "Focus"}),
            json!({"id": "c", "custom": true, "name": "C++"}),
        ];
        let id = |name: &str| activity_id_for_name(&rows, name, is_default);
        assert_eq!(id("仕事"), "activity");
        assert_eq!(id("focus"), "deep_work");
        assert_eq!(id("Deep Work"), "deep_work_2");
        assert_eq!(id("C#"), "c_2");
        assert_eq!(id("工作"), "gong_zuo_bc62d1b6");
        assert_eq!(id("!!!"), "activity_2");
        assert_eq!(id("Email"), "email");
        assert_ne!(id("Émail"), "email");
        assert_ne!(id("事业"), id("失业"));
    }
}
