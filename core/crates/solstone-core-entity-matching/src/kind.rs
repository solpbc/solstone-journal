// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a name was said of, and which kinds of entity never answer to each
//! other's names.
//!
//! A person and a place can share a name and are still two things: a friend
//! called Austin isn't the city. So a name known to be a person's is matched
//! with every place left out of the candidates, and a place's with every
//! person left out. They're left out before matching, not refused after it:
//! otherwise the city takes the exact match and "Austin" no longer finds
//! Austin Rivera by first name.

use crate::matcher::{EntityNameCandidate, PoliteCandidateMeta};
use crate::slug::entity_slug;

/// The type of a place that came up in the journal.
pub const PLACE_TYPE: &str = "Place";

const PERSON_TYPE: &str = "Person";
const COMPANY_TYPE: &str = "Company";

/// The type a stored or detected entity `"type"` means. An older entry can have
/// none, which is a person, or say "Organization", the word a company is shown
/// as. Anything the journal doesn't know is left as written.
///
/// For comparing, listing and counting only: it doesn't say who can have a
/// voice or who the owner is, which need a saved `"Person"`.
pub fn canonical_entity_type(entity_type: Option<&str>) -> &str {
    let written = entity_type.map(str::trim).unwrap_or_default();
    if written.is_empty() {
        PERSON_TYPE
    } else if written.eq_ignore_ascii_case("Organization") {
        COMPANY_TYPE
    } else {
        [PERSON_TYPE, COMPANY_TYPE, PLACE_TYPE, "Project", "Tool"]
            .into_iter()
            .find(|known| known.eq_ignore_ascii_case(written))
            .unwrap_or(written)
    }
}

/// How the id of a new place ends. No name's slug ends this way: a slug joins
/// its words with one underscore, and one cut to length ends in a digest.
const PLACE_ID_ENDING: &str = "__place";

/// How the id of a new person ends when a place already has the plain slug,
/// as one the owner made a place does.
const PERSON_ID_ENDING: &str = "__person";

/// The id a new entity of this name and type is saved under: the name's slug,
/// marked when it's a place. A friend called Austin and the city then never
/// want the same id, and nothing written about one under the plain slug, saved
/// or not, can come to stand for the other. Empty when the name has no slug.
///
/// An entity whose type is changed later keeps its id, so an id alone doesn't
/// say what an entity is.
pub fn entity_id_for(name: &str, entity_type: Option<&str>) -> String {
    let slug = entity_slug(name);
    if !slug.is_empty() && entity_type_is_place(entity_type) {
        slug + PLACE_ID_ENDING
    } else {
        slug
    }
}

/// The id a new entity takes when one it can't be already has `own`: a person's
/// then says it's a person's, as a place's always says it's a place's. An `own`
/// that already says so stays as it is.
pub fn id_beside(own: &str, entity_type: Option<&str>) -> String {
    if !own.is_empty() && entity_type_is_person(entity_type) && typed_id_slug(own).is_none() {
        format!("{own}{PERSON_ID_ENDING}")
    } else {
        own.to_owned()
    }
}

/// The ids an entity of this name and type may be saved under, its own first. A
/// company and a place of one name are the same kind of thing and find each
/// other. None when the name has no slug.
pub fn ids_for_name(name: &str, entity_type: Option<&str>) -> Vec<String> {
    let slug = entity_slug(name);
    if slug.is_empty() {
        return Vec::new();
    }
    let place = format!("{slug}{PLACE_ID_ENDING}");
    if entity_type_is_person(entity_type) {
        let beside_a_place = format!("{slug}{PERSON_ID_ENDING}");
        vec![slug, beside_a_place]
    } else if entity_type_is_place(entity_type) {
        vec![place, slug]
    } else {
        vec![slug, place]
    }
}

/// Whether `id` is one a new place was given, the next free one included. Says
/// nothing about what the entity is now: its type does.
pub fn is_place_id(id: &str) -> bool {
    slug_before(id, PLACE_ID_ENDING).is_some()
}

/// The slug of the name an `id` that says its entity's type was made from.
pub fn typed_id_slug(id: &str) -> Option<&str> {
    slug_before(id, PLACE_ID_ENDING).or_else(|| slug_before(id, PERSON_ID_ENDING))
}

fn slug_before<'a>(id: &'a str, ending: &str) -> Option<&'a str> {
    let (slug, rest) = id.split_once(ending)?;
    let numbered = rest.strip_prefix('_').is_some_and(|number| {
        !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
    });
    (!slug.is_empty() && entity_slug(slug) == slug && (rest.is_empty() || numbered)).then_some(slug)
}

/// The entity id that `text`, an id or a name, is written as: its slug, unless
/// it's already an id that says its type, which a slug would flatten into
/// another.
pub fn written_entity_id(text: &str) -> String {
    if typed_id_slug(text).is_some() {
        text.to_owned()
    } else {
        entity_slug(text)
    }
}

/// The slug an entity's id answers to: the id itself, or for one that says its
/// type the slug of the name.
pub fn id_name_slug(entity_id: &str) -> &str {
    entity_id
        .strip_suffix(PLACE_ID_ENDING)
        .or_else(|| entity_id.strip_suffix(PERSON_ID_ENDING))
        .filter(|slug| !slug.is_empty())
        .unwrap_or(entity_id)
}

/// Whether a stored or detected entity `"type"` denotes a `Person`, treating
/// absent or blank legacy `"type"` values as `Person` consistently across
/// polite guards, hide/exclusion sets, and [`PoliteCandidateMeta`].
pub fn entity_type_is_person(entity_type: Option<&str>) -> bool {
    canonical_entity_type(entity_type) == PERSON_TYPE
}

/// Whether a stored or detected entity `"type"` denotes a place.
pub fn entity_type_is_place(entity_type: Option<&str>) -> bool {
    canonical_entity_type(entity_type) == PLACE_TYPE
}

/// Whether one type is a person's and the other a place's, so one name shared
/// by the two is two entities.
pub fn types_apart(a: Option<&str>, b: Option<&str>) -> bool {
    (entity_type_is_person(a) && entity_type_is_place(b))
        || (entity_type_is_place(a) && entity_type_is_person(b))
}

/// Whether one thing could be saved as either type: the same type, or a
/// company and a place, which a business with an address is both of.
pub fn same_kind(a: Option<&str>, b: Option<&str>) -> bool {
    let company_or_place =
        |t: Option<&str>| matches!(canonical_entity_type(t), COMPANY_TYPE | PLACE_TYPE);
    same_type(a, b) || (company_or_place(a) && company_or_place(b))
}

fn same_type(a: Option<&str>, b: Option<&str>) -> bool {
    canonical_entity_type(a).to_lowercase() == canonical_entity_type(b).to_lowercase()
}

/// How far something of type `found` is from a name said of `asked`, where
/// several share the name: the same type, then two that are neither a
/// person's, then the rest. `None` when they're apart.
pub fn type_distance(asked: Option<&str>, found: Option<&str>) -> Option<u8> {
    if types_apart(asked, found) {
        None
    } else if same_type(asked, found) {
        Some(0)
    } else if !entity_type_is_person(asked) && !entity_type_is_person(found) {
        Some(1)
    } else {
        Some(2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind {
    Person,
    Place,
    Thing,
    Unknown,
}

/// What is known about the thing a name was said of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NameOf {
    kind: Kind,
    polite: bool,
}

impl NameOf {
    /// A person's name: matched with no place among the candidates.
    pub const PERSON: Self = Self {
        kind: Kind::Person,
        polite: true,
    };
    /// A place's name: matched with no person among the candidates.
    pub const PLACE: Self = Self {
        kind: Kind::Place,
        polite: false,
    };
    /// The name of anything else: matched against every candidate.
    pub const THING: Self = Self {
        kind: Kind::Thing,
        polite: false,
    };
    /// Nothing says what the name is of. It's matched against every candidate,
    /// and one a place and a person both answer to is a tie between them.
    pub const UNKNOWN: Self = Self {
        kind: Kind::Unknown,
        polite: true,
    };

    /// The name of an entity stored or detected with `entity_type`. An absent
    /// or blank type is a person's, as it is for the entity itself.
    pub fn typed(entity_type: Option<&str>) -> Self {
        if entity_type_is_person(entity_type) {
            Self::PERSON
        } else if entity_type_is_place(entity_type) {
            Self::PLACE
        } else {
            Self::THING
        }
    }

    /// The same name, matched only as it's written: `"田中さん"` never finds
    /// `"田中"`.
    pub fn as_written(self) -> Self {
        Self {
            polite: false,
            ..self
        }
    }

    /// Whether Layer A polite matching may find this name.
    pub fn allows_polite(self) -> bool {
        self.polite
    }

    /// Whether nothing says what the name is of.
    pub fn is_unknown(self) -> bool {
        self.kind == Kind::Unknown
    }

    /// Whether a candidate can't be what this name was said of, so it's left
    /// out before anything is matched.
    pub fn leaves_out(self, candidate: PoliteCandidateMeta) -> bool {
        (self.leaves_out_places() && candidate.is_place)
            || (self.leaves_out_people() && candidate.is_person)
    }

    /// Whether a candidate is on the other side of the line between people and
    /// everything else. Nothing is, for a name of unknown kind.
    pub fn is_across(self, candidate: PoliteCandidateMeta) -> bool {
        match self.kind {
            Kind::Person => !candidate.is_person,
            Kind::Place | Kind::Thing => candidate.is_person,
            Kind::Unknown => false,
        }
    }

    pub(crate) fn leaves_out_places(self) -> bool {
        self.kind == Kind::Person
    }

    pub(crate) fn leaves_out_people(self) -> bool {
        self.kind == Kind::Place
    }
}

/// `candidates` with everything `asked` leaves out blanked. A blank candidate
/// matches nothing and keeps its position, so an index into the result is an
/// index into the caller's own list.
pub(crate) fn blank_left_out(
    candidates: &[EntityNameCandidate],
    meta: &[PoliteCandidateMeta],
    asked: NameOf,
) -> Vec<EntityNameCandidate> {
    candidates
        .iter()
        .enumerate()
        .map(|(index, candidate)| {
            if meta.get(index).is_some_and(|meta| asked.leaves_out(*meta)) {
                EntityNameCandidate {
                    id: None,
                    name: String::new(),
                    aka: Vec::new(),
                    emails: Vec::new(),
                }
            } else {
                candidate.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_never_wants_an_id_a_name_can_have() {
        let long = "Lower Harbour Street Market ".repeat(12);
        for name in [
            "Austin",
            "Café Luna",
            "Austin Place",
            "austin__place",
            "千葉",
            &long,
        ] {
            let place = entity_id_for(name, Some("Place"));
            assert_eq!(id_name_slug(&place), entity_slug(name), "{name}");
            for other in [
                "Austin",
                "Austin Place",
                "austin__place",
                "Austin  Place",
                &place,
                &long,
            ] {
                assert_ne!(place, entity_slug(other), "{name} / {other}");
            }
            for other_type in [
                None,
                Some(""),
                Some("Person"),
                Some("Company"),
                Some("Tool"),
            ] {
                assert_eq!(entity_id_for(name, other_type), entity_slug(name));
            }
        }
        for (id, place) in [
            ("austin__place", true),
            ("austin__place_2", true),
            ("austin__person", false),
            ("austin__person_2", false),
        ] {
            assert_eq!(is_place_id(id), place, "{id}");
            assert_eq!(typed_id_slug(id), Some("austin"), "{id}");
            assert_eq!(written_entity_id(id), id);
            assert_eq!(id_beside(id, Some("Person")), id);
        }
        for id in [
            "austin",
            "austin_place",
            "__place",
            "austin__place_x",
            "Austin__place",
            "austin_person",
            "__person",
        ] {
            assert_eq!(typed_id_slug(id), None, "{id}");
            assert_eq!(written_entity_id(id), entity_slug(id));
        }
        assert_eq!(entity_id_for("🙂", Some("Place")), "");
        assert_eq!(id_name_slug("__place"), "__place");
        assert_eq!(id_name_slug("austin_place"), "austin_place");
    }

    #[test]
    fn a_person_beside_a_place_has_an_id_that_says_so() {
        let beside = id_beside("austin", Some("Person"));
        assert_eq!(beside, "austin__person");
        assert_eq!(id_name_slug(&beside), "austin");
        assert_eq!(ids_for_name("Austin", Some("Person")), ["austin", &*beside]);
        for name in ["Austin Person", "austin__person"] {
            assert_ne!(entity_slug(name), beside);
        }
        // Nothing else is kept apart by its type, so nothing else says it here.
        for other in ["Company", "Tool", "Place"] {
            assert_eq!(id_beside("austin", Some(other)), "austin");
            assert!(!ids_for_name("Austin", Some(other)).contains(&beside));
        }
        assert_eq!(id_beside("", Some("Person")), "");
    }

    #[test]
    fn an_older_entry_reads_as_the_type_it_means() {
        for (stored, meant) in [
            (None, "Person"),
            (Some(" "), "Person"),
            (Some("ORGANIZATION"), "Company"),
            (Some("tool"), "Tool"),
            (Some(" Book "), "Book"),
        ] {
            assert_eq!(canonical_entity_type(stored), meant, "{stored:?}");
        }
        let person = [None, Some(""), Some("  "), Some("person"), Some("Person")];
        let company = [
            Some("Organization"),
            Some(" organization "),
            Some("Company"),
        ];
        for group in [&person[..], &company[..]] {
            for a in group {
                for b in group {
                    assert!(same_kind(*a, *b), "{a:?} {b:?}");
                    assert_eq!(type_distance(*a, *b), Some(0), "{a:?} {b:?}");
                }
            }
        }
        for blank in person {
            for other in [
                Some("Organization"),
                Some("Company"),
                Some("Tool"),
                Some("Place"),
            ] {
                assert!(!same_kind(blank, other), "{blank:?} {other:?}");
            }
        }
        // A business with an address is still read as either.
        assert!(same_kind(Some("Organization"), Some("Place")));
        assert_eq!(type_distance(Some("Organization"), Some("Tool")), Some(1));
    }

    #[test]
    fn only_a_person_and_a_place_are_apart() {
        let types = [
            None,
            Some(""),
            Some("person"),
            Some("Place"),
            Some("Company"),
            Some("Tool"),
        ];
        for a in types {
            for b in types {
                let person = |t: Option<&str>| matches!(t, None | Some("" | "person"));
                let expected =
                    (person(a) && b == Some("Place")) || (a == Some("Place") && person(b));
                assert_eq!(types_apart(a, b), expected, "{a:?} {b:?}");
            }
        }
    }
}
