// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Content kinds are descriptive. Only entries with `permission` are grantable.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{
    AdmittedCategory, ContentUnit, Family, FileFormat, FilePattern, IndexDisposition,
    KindAssignment, body_material, file_spec,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Transcripts,
    AudioMedia,
    Messages,
    Glows,
    Social,
    Transactions,
    TransactionRows,
    Home,
    Notes,
    Documents,
    Screen,
    Body,
    WomensHealth,
    Calendar,
    Places,
    Photos,
    Video,
    Facets,
    Entities,
    ProfilePics,
    Screenshots,
    Shared,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionGroup {
    Everyday,
    Sensitive,
}

impl PermissionGroup {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Everyday => "everyday",
            Self::Sensitive => "sensitive",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KindSpec {
    pub kind: Kind,
    pub stored_word: &'static str,
    pub permission: Option<AdmittedCategory>,
    /// The capitalized spelling accepted by the query boundary, and nowhere else.
    pub query_alias: Option<&'static str>,
    pub permission_copy: Option<PermissionCopy>,
    pub checked_by_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionCopy {
    pub label_id: &'static str,
    pub description_id: &'static str,
}

impl PermissionCopy {
    pub const fn catalog(label_id: &'static str, description_id: &'static str) -> Self {
        Self {
            label_id,
            description_id,
        }
    }

    pub fn render_label(&self, lookup: impl FnOnce(&str) -> String) -> String {
        lookup(self.label_id)
    }

    pub fn render_description(&self, lookup: impl FnOnce(&str) -> String) -> String {
        lookup(self.description_id)
    }
}

const GLOWS_KIND: KindSpec = KindSpec {
    kind: Kind::Glows,
    stored_word: "glows",
    permission: Some(AdmittedCategory::Glows),
    query_alias: Some("Glows"),
    permission_copy: Some(PermissionCopy::catalog(
        "journal.window.agents.permission.kind.glows.label",
        "journal.window.agents.permission.kind.glows.description",
    )),
    checked_by_default: false,
};

const SHARED_KIND: KindSpec = KindSpec {
    kind: Kind::Shared,
    stored_word: "shared",
    permission: Some(AdmittedCategory::Shared),
    query_alias: Some("Shared"),
    permission_copy: Some(PermissionCopy::catalog(
        "journal.window.agents.permission.kind.shared.label",
        "journal.window.agents.permission.kind.shared.description",
    )),
    checked_by_default: false,
};

// Permission order is also the existing consent/default order.
pub const KINDS: &[KindSpec] = &[
    KindSpec {
        kind: Kind::Transcripts,
        stored_word: "transcripts",
        permission: Some(AdmittedCategory::Transcripts),
        query_alias: Some("Transcripts"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.transcripts.label",
            "journal.window.agents.permission.kind.transcripts.description",
        )),
        checked_by_default: true,
    },
    KindSpec {
        kind: Kind::AudioMedia,
        stored_word: "audio_media",
        permission: Some(AdmittedCategory::AudioMedia),
        query_alias: None,
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.audio.media.label",
            "journal.window.agents.permission.kind.audio.media.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Messages,
        stored_word: "messages",
        permission: Some(AdmittedCategory::Messages),
        query_alias: Some("Messages"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.messages.label",
            "journal.window.agents.permission.kind.messages.description",
        )),
        checked_by_default: false,
    },
    #[cfg(feature = "glow-dev")]
    GLOWS_KIND,
    KindSpec {
        kind: Kind::Social,
        stored_word: "social",
        permission: Some(AdmittedCategory::Social),
        query_alias: Some("Social"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.social.label",
            "journal.window.agents.permission.kind.social.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Transactions,
        stored_word: "transactions",
        permission: Some(AdmittedCategory::Transactions),
        query_alias: Some("Transactions"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.transactions.label",
            "journal.window.agents.permission.kind.transactions.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::TransactionRows,
        stored_word: "transaction_rows",
        permission: Some(AdmittedCategory::TransactionRows),
        query_alias: None,
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.transaction.rows.label",
            "journal.window.agents.permission.kind.transaction.rows.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Home,
        stored_word: "home",
        permission: Some(AdmittedCategory::Home),
        query_alias: Some("Home"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.home.label",
            "journal.window.agents.permission.kind.home.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Entities,
        stored_word: "entities",
        permission: Some(AdmittedCategory::Entities),
        query_alias: Some("Entities"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.entities.label",
            "journal.window.agents.permission.kind.entities.description",
        )),
        checked_by_default: true,
    },
    // An option of entities: the picture the journal shows for one. It reads
    // only with entities. ⚠ A grant that holds entities and predates this row
    // keeps profile pics: only `NO_PROFILE_PICS`, written
    // where the owner chooses, takes them away. See `profile_pics_admitted`.
    KindSpec {
        kind: Kind::ProfilePics,
        stored_word: "profile_pics",
        permission: Some(AdmittedCategory::ProfilePics),
        query_alias: None,
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.profile.pics.label",
            "journal.window.agents.permission.kind.profile.pics.description",
        )),
        checked_by_default: true,
    },
    KindSpec {
        kind: Kind::Facets,
        stored_word: "facets",
        permission: Some(AdmittedCategory::Facets),
        query_alias: Some("Facets"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.facets.label",
            "journal.window.agents.permission.kind.facets.description",
        )),
        checked_by_default: true,
    },
    KindSpec {
        kind: Kind::Screen,
        stored_word: "screen_text",
        permission: Some(AdmittedCategory::ScreenText),
        query_alias: Some("ScreenText"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.screen.text.label",
            "journal.window.agents.permission.kind.screen.text.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Screenshots,
        stored_word: "screenshots",
        permission: Some(AdmittedCategory::Screenshots),
        query_alias: None,
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.screenshots.label",
            "journal.window.agents.permission.kind.screenshots.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Body,
        stored_word: "body",
        permission: Some(AdmittedCategory::Body),
        query_alias: Some("Body"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.body.label",
            "journal.window.agents.permission.kind.body.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::WomensHealth,
        stored_word: "womens_health",
        permission: Some(AdmittedCategory::WomensHealth),
        query_alias: None,
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.womens.health.label",
            "journal.window.agents.permission.kind.womens.health.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Notes,
        stored_word: "notes",
        permission: Some(AdmittedCategory::Notes),
        query_alias: Some("Notes"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.notes.label",
            "journal.window.agents.permission.kind.notes.description",
        )),
        checked_by_default: true,
    },
    KindSpec {
        kind: Kind::Documents,
        stored_word: "documents",
        permission: Some(AdmittedCategory::Documents),
        query_alias: Some("Documents"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.documents.label",
            "journal.window.agents.permission.kind.documents.description",
        )),
        checked_by_default: true,
    },
    KindSpec {
        kind: Kind::Calendar,
        stored_word: "calendar",
        permission: Some(AdmittedCategory::Calendar),
        query_alias: Some("Calendar"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.calendar.label",
            "journal.window.agents.permission.kind.calendar.description",
        )),
        checked_by_default: true,
    },
    KindSpec {
        kind: Kind::Places,
        stored_word: "places",
        permission: Some(AdmittedCategory::Places),
        query_alias: Some("Places"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.places.label",
            "journal.window.agents.permission.kind.places.description",
        )),
        checked_by_default: false,
    },
    KindSpec {
        kind: Kind::Photos,
        stored_word: "photos",
        permission: Some(AdmittedCategory::Photos),
        query_alias: Some("Photos"),
        permission_copy: Some(PermissionCopy::catalog(
            "journal.window.agents.permission.kind.photos.label",
            "journal.window.agents.permission.kind.photos.description",
        )),
        checked_by_default: false,
    },
    #[cfg(feature = "social-memory-dev")]
    SHARED_KIND,
    KindSpec {
        kind: Kind::Video,
        stored_word: "video",
        permission: None,
        query_alias: None,
        permission_copy: None,
        checked_by_default: false,
    },
];

/// The stored word an owner's choice writes when entities is allowed and
/// profile pics are not. ⛔ Not a kind and not a permission: it only takes
/// profile pics away from an entities grant.
pub const NO_PROFILE_PICS: &str = "no_profile_pics";

/// Record the owner's profile pics choice in the words they chose. Call it
/// only where the owner chooses (the consent page, the agents app, the CLI),
/// never on a rewrite of a stored grant, so a grant that predates the choice
/// keeps what it was approved with.
pub fn record_profile_pics_choice(words: &mut Vec<String>) {
    words.retain(|word| word != NO_PROFILE_PICS);
    let entities = words.iter().any(|word| word == "entities");
    let pics = words.iter().any(|word| word == "profile_pics");
    if entities && !pics {
        words.push(NO_PROFILE_PICS.to_owned());
    }
}

/// Whether stored grant words admit profile pics: chosen, or held with
/// entities by a grant the choice never reached.
pub fn profile_pics_admitted(words: &[String]) -> bool {
    let has = |wanted: &str| words.iter().any(|word| word == wanted);
    has("profile_pics") || (has("entities") && !has(NO_PROFILE_PICS))
}

/// Stored precision modifiers for the `places` permission.
/// ⛔ Not kinds and not standalone permissions: they sit inside
/// `ReadPermission.categories` alongside `"places"` so older runtimes
/// deserialize `permissions.json` cleanly and ignore unknown words.
pub const PLACES_PRECISION_FULL: &str = "places_full";
pub const PLACES_PRECISION_APPROX: &str = "places_approx";
pub const PLACES_PRECISION_NAMES: &str = "places_names";

/// How much spatial detail a connection with `places` may read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlacesPrecision {
    /// Place names, area names and times only — zero coordinates, zero cells.
    NamesOnly,
    /// H3 resolution-8 (~1 km) cells and cell centres — zero exact coordinates.
    Approx,
    /// Exact coordinates for named places, visits/stays and GPS fixes.
    Full,
}

impl PlacesPrecision {
    #[must_use]
    pub const fn stored_word(self) -> &'static str {
        match self {
            Self::NamesOnly => PLACES_PRECISION_NAMES,
            Self::Approx => PLACES_PRECISION_APPROX,
            Self::Full => PLACES_PRECISION_FULL,
        }
    }

    #[must_use]
    pub const fn wire_value(self) -> &'static str {
        match self {
            Self::NamesOnly => "names",
            Self::Approx => "approx",
            Self::Full => "full",
        }
    }

    #[must_use]
    pub fn from_wire_value(value: &str) -> Option<Self> {
        match value {
            "full" => Some(Self::Full),
            "approx" => Some(Self::Approx),
            "names" => Some(Self::NamesOnly),
            _ => None,
        }
    }
}

#[must_use]
pub fn is_places_precision_word(word: &str) -> bool {
    matches!(
        word,
        PLACES_PRECISION_FULL | PLACES_PRECISION_APPROX | PLACES_PRECISION_NAMES
    )
}

/// Record the owner's places precision choice in the words they chose. Call it
/// only where the owner chooses (the consent page, the agents app, the CLI),
/// never on a passive rewrite of a stored grant, so a grant that predates the
/// choice keeps its safe historical words-only meaning.
pub fn record_places_precision_choice(words: &mut Vec<String>, chosen: Option<PlacesPrecision>) {
    words.retain(|word| !is_places_precision_word(word));
    if words.iter().any(|word| word == "places") {
        words.push(
            chosen
                .unwrap_or(PlacesPrecision::Full)
                .stored_word()
                .to_owned(),
        );
    }
}

/// Effective location precision admitted by stored grant words.
///
/// - Without `"places"`, returns `None` even if stray precision words appear.
/// - Conflicting modifiers fail safer (`NamesOnly` > `Approx` > `Full`).
/// - A legacy bare `"places"` grant (no modifier) stays at `NamesOnly`.
#[must_use]
pub fn places_precision_admitted(words: &[String]) -> Option<PlacesPrecision> {
    let has = |wanted: &str| words.iter().any(|word| word == wanted);
    if !has("places") {
        return None;
    }
    if has(PLACES_PRECISION_NAMES) {
        Some(PlacesPrecision::NamesOnly)
    } else if has(PLACES_PRECISION_APPROX) {
        Some(PlacesPrecision::Approx)
    } else if has(PLACES_PRECISION_FULL) {
        Some(PlacesPrecision::Full)
    } else {
        Some(PlacesPrecision::NamesOnly)
    }
}

pub fn permission_kinds() -> impl Iterator<Item = &'static KindSpec> {
    KINDS.iter().filter(|spec| spec.permission.is_some())
}

pub fn default_permission_words() -> impl Iterator<Item = &'static str> {
    permission_kinds()
        .filter(|spec| spec.checked_by_default)
        .map(|spec| spec.stored_word)
}

pub fn permission_words() -> impl Iterator<Item = &'static str> {
    permission_kinds().map(|spec| spec.stored_word)
}

/// Grants for the "everything" preset include exact location precision.
/// Home moments, raw social media and cross-facet shared material require an explicit choice.
#[must_use]
pub fn everything_permission_words() -> Vec<String> {
    let mut words: Vec<String> = permission_kinds()
        .filter(|spec| !matches!(spec.kind, Kind::Shared | Kind::Social | Kind::Home))
        .map(|spec| spec.stored_word.to_owned())
        .collect();
    record_profile_pics_choice(&mut words);
    record_places_precision_choice(&mut words, Some(PlacesPrecision::Full));
    words
}

impl KindSpec {
    /// The kind this one is an option of, shown under it where an owner chooses.
    pub fn option_of(&self) -> Option<&'static str> {
        match self.kind {
            Kind::AudioMedia => Some("transcripts"),
            Kind::ProfilePics => Some("entities"),
            Kind::Screenshots => Some("screen_text"),
            Kind::WomensHealth => Some("body"),
            Kind::TransactionRows => Some("transactions"),
            _ => None,
        }
    }

    /// Sensitivity grouping shown when an owner chooses permissions.
    #[must_use]
    pub const fn permission_group(&self) -> PermissionGroup {
        match self.kind {
            Kind::Facets
            | Kind::Entities
            | Kind::ProfilePics
            | Kind::Transcripts
            | Kind::AudioMedia
            | Kind::Calendar
            | Kind::Notes
            | Kind::Documents => PermissionGroup::Everyday,
            _ => PermissionGroup::Sensitive,
        }
    }
}

impl AdmittedCategory {
    pub fn as_str(self) -> &'static str {
        self.kind_spec().stored_word
    }

    pub fn kind_spec(self) -> &'static KindSpec {
        if self == Self::Glows {
            return &GLOWS_KIND;
        }
        if self == Self::Shared {
            return &SHARED_KIND;
        }
        permission_kinds()
            .find(|spec| spec.permission == Some(self))
            .expect("every permission has a kind")
    }

    pub fn from_stored_word(word: &str) -> Option<Self> {
        KINDS
            .iter()
            .find(|spec| spec.stored_word == word)
            .and_then(|spec| spec.permission)
    }

    pub fn from_query_token(word: &str) -> Option<Self> {
        KINDS
            .iter()
            .find(|spec| spec.stored_word == word || spec.query_alias == Some(word))
            .and_then(|spec| spec.permission)
    }
}

impl Kind {
    pub fn permission(self) -> Option<AdmittedCategory> {
        KINDS.iter().find(|spec| spec.kind == self)?.permission
    }
}

/// The item shown on the owner dashboard for a supported filed import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DashboardImportItem {
    pub kind: &'static str,
    pub source: &'static str,
}

impl DashboardImportItem {
    pub fn from_file(path: &str) -> Option<Self> {
        Self::from_spec(file_spec(path)?)
    }

    /// Every distinct `(kind, source)` item the registered content patterns can emit.
    pub fn all_registered() -> Vec<Self> {
        let mut items = Vec::new();
        for spec in super::INDEX_FAMILY_PATTERNS {
            if let Some(item) = Self::from_spec(spec)
                && !items.contains(&item)
            {
                items.push(item);
            }
        }
        items
    }

    fn from_spec(spec: &FilePattern) -> Option<Self> {
        // Use the matched registry row, not the input stream, to select the
        // imports this view covers. A chat export can have the same kind and
        // file format as a manual conversation transcript.
        let lane = spec.pattern.split('/').nth(1)?;
        let KindAssignment::Settled(kind) = spec.kind else {
            return None;
        };
        if spec.unit != ContentUnit::Segment {
            return None;
        }
        let source = match (lane, kind, spec.format) {
            (
                "import.text",
                Kind::Notes | Kind::Documents,
                FileFormat::Content(Family::Markdown),
            )
            | ("import.text", Kind::Transcripts, FileFormat::Content(Family::AiChat))
            | ("import.image", Kind::Screen | Kind::Photos, _) => "imported",
            ("import.obsidian", Kind::Notes, _) => "obsidian",
            ("import.evernote", Kind::Notes, _) => "evernote",
            ("import.old_blogs", Kind::Notes, _) => "old_blogs",
            ("import.apple_notes", Kind::Notes, _) => "apple_notes",
            ("import.day_one", Kind::Notes, _) => "day_one",
            ("import.google_keep", Kind::Notes, _) => "google_keep",
            ("import.mem", Kind::Notes, _) => "mem",
            ("import.daylio", Kind::Notes, _) => "daylio",
            ("import.apple_journal", Kind::Notes, _) => "apple_journal",
            ("import.facebook", Kind::Social, _) => "facebook",
            ("import.linkedin", Kind::Social, _) => "linkedin",
            // The document importer writes this row for PDF imports.
            ("import.document", Kind::Documents, _) => "pdf",
            _ => return None,
        };
        Some(Self {
            kind: kind.permission()?.as_str(),
            source,
        })
    }

    /// A descriptive file is the primary identity. An original can supply it
    /// while the import has no description yet, but a conflicting description
    /// cannot be resolved by directory order.
    pub fn from_segment_files<'a>(
        segment: &str,
        names: impl IntoIterator<Item = &'a str>,
    ) -> Option<Self> {
        let mut descriptions = Vec::new();
        let mut originals = Vec::new();
        for name in names {
            let path = format!("{segment}/{name}");
            let Some(spec) = file_spec(&path) else {
                continue;
            };
            let Some(item) = Self::from_spec(spec) else {
                continue;
            };
            if spec.format == FileFormat::Original {
                originals.push(item);
            } else {
                descriptions.push(item);
            }
        }
        let items = if descriptions.is_empty() {
            originals
        } else {
            descriptions
        };
        let item = *items.first()?;
        items.iter().all(|other| *other == item).then_some(item)
    }
}

fn permission_for_spec(
    journal: Option<&Path>,
    path: &str,
    spec: &FilePattern,
) -> Option<AdmittedCategory> {
    let IndexDisposition::Admitted { .. } = spec.disposition else {
        return None;
    };
    if spec.kind == KindAssignment::Settled(Kind::Glows) {
        return crate::GLOW_ENABLED.then_some(AdmittedCategory::Glows);
    }
    if super::segment_items::social_path(path)
        && (!path.contains("/talents/") || super::screen_text::is_screen_text_path(path))
    {
        return Some(AdmittedCategory::Social);
    }
    if super::conversation::unresolved_markdown(path) {
        return Some(AdmittedCategory::Transcripts);
    }
    if body_material::is_body_path(path) {
        return Some(AdmittedCategory::Body);
    }
    if super::screen_text::is_screen_text_path(path) {
        return Some(AdmittedCategory::ScreenText);
    }
    if additional_indexed_permission(path).is_some() {
        return Some(AdmittedCategory::Facets);
    }
    match spec.kind {
        KindAssignment::Settled(kind) | KindAssignment::Legacy(kind) => kind.permission(),
        KindAssignment::ImportSummary => import_summary_permission(journal, path),
        KindAssignment::NotContent => None,
    }
}

/// Effective permission for material that already has an index admission.
///
/// Legacy non-agent fallback when an already-eligible path does not settle a
/// permission on its own. Every agent connection path must call
/// [`agent_indexed_permission`], which fails closed (`None`).
pub fn indexed_permission(
    journal: Option<&Path>,
    path: &str,
    stored: AdmittedCategory,
) -> AdmittedCategory {
    file_spec(path)
        .and_then(|spec| permission_for_spec(journal, path, spec))
        .unwrap_or(stored)
}

/// Effective permission for an indexed path on every agent connection path.
///
/// Fails closed (`None`) for segment topics (which have a separate multi-kind
/// boundary), paths that match no registry row, non-admitted rows, kinds with
/// no permission switch (such as video), non-content rows, and import
/// summaries whose manifest is missing, unreadable or unrecognised.
pub fn agent_indexed_permission(journal: Option<&Path>, path: &str) -> Option<AdmittedCategory> {
    if super::topics::segment_path(path).is_some() {
        return None; // Segment topics have a separate multi-kind boundary.
    }
    let spec = file_spec(path)?;
    permission_for_spec(journal, path, spec)
}

fn import_summary_permission(journal: Option<&Path>, path: &str) -> Option<AdmittedCategory> {
    let journal = journal?;
    let manifest = body_material::import_summary_manifest(journal, path)?;
    use AdmittedCategory as C;
    Some(match manifest["source_type"].as_str()? {
        "apple_health" | "oura" | "garmin" | "strava" => C::Body,
        "obsidian" | "evernote" | "old_blogs" | "apple_notes" | "apple_journal" | "day_one"
        | "daylio" | "kindle" | "mem" => C::Notes,
        // One kind cannot cover an import that also brought in chats, so its
        // summary is shown to no agent.
        source @ ("facebook" | "instagram" | "linkedin")
            if manifest["files_created"].as_array()?.iter().any(|file| {
                let chats = if source == "instagram" {
                    super::segment_items::INSTAGRAM_CHAT_PREFIX
                } else if source == "facebook" {
                    super::segment_items::MESSENGER_PREFIX
                } else {
                    super::segment_items::LINKEDIN_CHAT_PREFIX
                };
                file.as_str().is_none_or(|file| file.contains(chats))
            }) =>
        {
            return None;
        }
        "facebook" | "instagram" | "linkedin" => C::Social,
        "document" => C::Documents,
        "ics" => C::Calendar,
        "image" => C::Photos,
        "chatgpt" | "claude" | "gemini" => C::Facets,
        "text" => body_material::text_summary_permission(journal, path, &manifest)?,
        _ => return None,
    })
}

/// Match an indexed passage to the current summary before applying the
/// current import's grant to it. The index may still contain an earlier job.
pub fn current_import_summary_chunks(
    journal: &Path,
    path: &str,
) -> Option<Vec<crate::chunker::MarkdownChunk>> {
    body_material::summary_import_id(path)?;
    let root = solstone_core_journal_io::JournalRoot::open(journal).ok()?;
    // Use the same 4 MiB bound as live activity prose reads.
    let source = solstone_core_journal_io::read_relative_file_bounded(
        &root,
        Path::new(path),
        4 * 1024 * 1024,
    )
    .ok()??;
    Some(crate::chunker::format_markdown(std::str::from_utf8(&source.bytes).ok()?).chunks)
}

/// Extra access needed in addition to the primary indexed kind.
pub fn additional_indexed_permission(path: &str) -> Option<AdmittedCategory> {
    if super::conversation::unresolved_markdown(path) {
        return Some(AdmittedCategory::Messages);
    }
    path.strip_prefix("reflections/weekly/")
        .filter(|name| name.ends_with(".md") && !name.contains('/'))
        .map(|_| AdmittedCategory::Transcripts)
}

/// The segment reader calls this only for a file already eligible on that
/// route. A producer-marked speech file can have an arbitrary basename.
pub fn segment_file_permission(path: &str) -> AdmittedCategory {
    // Before the social test: a check-in's coordinates are places.
    if path.ends_with("/location.jsonl") {
        return AdmittedCategory::Places;
    }
    if super::segment_items::social_path(path) {
        return AdmittedCategory::Social;
    }
    // A picture sent in a chat is part of the chat.
    if super::segment_items::coordinate(path).is_some()
        && path
            .strip_prefix("chronicle/")
            .unwrap_or(path)
            .split('/')
            .nth(1)
            .is_some_and(super::segment_items::picture_chat_stream)
    {
        return AdmittedCategory::Messages;
    }
    if body_material::is_body_path(path)
        || path.ends_with("/body.jsonl")
        || path.ends_with("/workout.json")
    {
        return AdmittedCategory::Body;
    }
    if super::transactions::is_transaction(path) {
        return AdmittedCategory::Transactions;
    }
    if path.ends_with(".jsonl") {
        if file_spec(path.strip_prefix("chronicle/").unwrap_or(path))
            .is_some_and(|spec| spec.kind == KindAssignment::Settled(Kind::Messages))
        {
            return AdmittedCategory::Messages;
        }
        return AdmittedCategory::Transcripts;
    }
    match path.rsplit('/').next().unwrap_or(path) {
        "note_transcript.md" => AdmittedCategory::Notes,
        "document_transcript.md" => AdmittedCategory::Documents,
        "home_transcript.md" => AdmittedCategory::Home,
        "event_transcript.md" => AdmittedCategory::Calendar,
        "image_transcript.md" => AdmittedCategory::Photos,
        "screenshot_transcript.md" => AdmittedCategory::ScreenText,
        _ => indexed_permission(None, path, AdmittedCategory::Transcripts),
    }
}

/// The permission that opens the picture a description was made from: the one
/// for the posts or the chat it was sent in, and otherwise the `ordinary` one.
pub fn picture_permission(path: &str, ordinary: AdmittedCategory) -> AdmittedCategory {
    match segment_file_permission(path) {
        kind @ (AdmittedCategory::Social | AdmittedCategory::Messages) => kind,
        _ => ordinary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn social_material_requires_its_own_explicit_grant() {
        let coordinate = format!("20261211/import.bluesky.{}/120000_1", "a".repeat(64));
        let image = format!("items/{}/image_transcript.md", "b".repeat(64));
        for file in ["social_transcript.md", &image] {
            let path = format!("{coordinate}/{file}");
            assert_eq!(
                agent_indexed_permission(None, &path),
                Some(AdmittedCategory::Social)
            );
            assert_eq!(segment_file_permission(&path), AdmittedCategory::Social);
        }
        assert_eq!(
            segment_file_permission(&format!("{coordinate}/location.jsonl")),
            AdmittedCategory::Places,
            "a check-in's coordinates are places, not posts"
        );
        assert!(!default_permission_words().any(|word| word == "social"));
        assert_eq!(
            agent_indexed_permission(None, &format!("{coordinate}/social.json")),
            None
        );
    }

    #[test]
    fn a_picture_sent_in_a_chat_needs_messages_and_nothing_else_opens_it() {
        let segment = "20261206/import.facebook_messenger.0123456789ab/101600_300";
        let id = "b".repeat(64);
        for name in ["image_transcript.md", "screenshot_transcript.md"] {
            let path = format!("{segment}/items/{id}/{name}");
            assert_eq!(
                agent_indexed_permission(None, &path),
                Some(AdmittedCategory::Messages)
            );
            assert_eq!(segment_file_permission(&path), AdmittedCategory::Messages);
            let whole = format!("chronicle/{path}");
            assert_eq!(segment_file_permission(&whole), AdmittedCategory::Messages);
        }
        let raw = format!("{segment}/att_{id}.jpg");
        assert_eq!(agent_indexed_permission(None, &raw), None);
        // LinkedIn's messages bring no pictures in.
        let other = format!("20261206/import.linkedin_messages.0123456789ab/101600_300/items/{id}");
        assert_eq!(
            agent_indexed_permission(None, &format!("{other}/image_transcript.md")),
            None
        );
    }

    #[test]
    fn telegram_pictures_and_words_require_messages() {
        let stream = "import.telegram.0123456789ab";
        assert!(super::super::segment_items::thinking_waits_for_attachments(
            stream
        ));
        assert!(!super::super::segment_items::chat_stream(
            "import.telegram.alice"
        ));
        let bad = "20261206/import.telegram.alice/101600_300/conversation_transcript.jsonl";
        assert!(super::super::file_spec(bad).is_none());
        assert_eq!(agent_indexed_permission(None, bad), None);
        let segment = format!("20261206/{stream}/101600_300");
        for file in [
            "conversation_transcript.jsonl".to_owned(),
            format!("items/{}/image_transcript.md", "b".repeat(64)),
        ] {
            let path = format!("{segment}/{file}");
            assert_eq!(
                agent_indexed_permission(None, &path),
                Some(AdmittedCategory::Messages)
            );
            assert_eq!(segment_file_permission(&path), AdmittedCategory::Messages);
        }
    }

    #[test]
    fn shared_memories_are_opt_in_only_in_builds_with_social_memory() {
        let enabled = cfg!(feature = "social-memory-dev");
        assert_eq!(permission_words().any(|word| word == "shared"), enabled);
        assert_eq!(
            AdmittedCategory::from_stored_word("shared").is_some(),
            enabled
        );
        assert!(!default_permission_words().any(|word| word == "shared"));
    }

    #[test]
    fn dashboard_imports_use_the_registered_kind_and_only_the_selected_sources() {
        let registered = DashboardImportItem::all_registered();
        assert!(!registered.is_empty());
        let unique_pairs: std::collections::BTreeSet<(&str, &str)> = registered
            .iter()
            .map(|item| (item.kind, item.source))
            .collect();
        assert_eq!(
            unique_pairs.len(),
            registered.len(),
            "all_registered() must not emit duplicate (kind, source) pairs"
        );
        for (stream, name, permission, source) in [
            (
                "import.text",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "imported",
            ),
            (
                "import.text",
                "document_transcript.md",
                AdmittedCategory::Documents,
                "imported",
            ),
            (
                "import.text",
                "conversation_transcript.jsonl",
                AdmittedCategory::Transcripts,
                "imported",
            ),
            (
                "import.image",
                "screenshot_transcript.md",
                AdmittedCategory::ScreenText,
                "imported",
            ),
            (
                "import.image",
                "image_transcript.md",
                AdmittedCategory::Photos,
                "imported",
            ),
            (
                "import.evernote",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "evernote",
            ),
            (
                "import.apple_notes",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "apple_notes",
            ),
            (
                "import.old_blogs",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "old_blogs",
            ),
            (
                "import.apple_journal",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "apple_journal",
            ),
            (
                "import.day_one",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "day_one",
            ),
            (
                "import.daylio",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "daylio",
            ),
            (
                "import.google_keep",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "google_keep",
            ),
            (
                "import.mem",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "mem",
            ),
            (
                "import.obsidian",
                "note_transcript.md",
                AdmittedCategory::Notes,
                "obsidian",
            ),
            (
                "import.document",
                "document_transcript.md",
                AdmittedCategory::Documents,
                "pdf",
            ),
        ] {
            let segment = format!("20260407/{stream}/123456_300");
            let path = format!("{segment}/{name}");
            let item = DashboardImportItem {
                kind: permission.as_str(),
                source,
            };
            let expected = Some(item);
            assert_eq!(DashboardImportItem::from_file(&path), expected);
            assert_eq!(
                DashboardImportItem::from_segment_files(&segment, [name]),
                expected
            );
            assert!(
                registered.contains(&item),
                "missing {item:?} from DashboardImportItem::all_registered()"
            );
        }

        for (stream, name) in [
            ("import.chatgpt", "conversation_transcript.jsonl"),
            ("import.kindle", "book_transcript.md"),
            ("import.ics", "event_transcript.md"),
            ("import.apple_health", "reading_transcript.md"),
            ("phone", "audio.jsonl"),
            ("phone_obsidian", "note_transcript.md"),
            ("import.text", "imported.md"),
            ("import.text", "unknown_transcript.md"),
            ("import.text", "import_kind.json"),
        ] {
            let path = format!("chronicle/20260407/{stream}/123456_300/{name}");
            assert_eq!(DashboardImportItem::from_file(&path), None, "{path}");
        }
    }

    #[test]
    fn dashboard_segment_prefers_descriptive_material_to_an_original() {
        let segment = "20260407/import.image/123456_0";
        let screenshot =
            DashboardImportItem::from_file(&format!("{segment}/screenshot_transcript.md"));
        assert!(screenshot.is_some());
        assert_eq!(
            DashboardImportItem::from_segment_files(
                segment,
                ["original.png", "screenshot_transcript.md"]
            ),
            screenshot
        );
        assert_eq!(
            DashboardImportItem::from_segment_files(segment, ["original.screenshot.png"]),
            screenshot
        );
        assert_eq!(
            DashboardImportItem::from_segment_files(
                segment,
                ["image_transcript.md", "screenshot_transcript.md"]
            ),
            None
        );
    }

    #[test]
    fn a_social_export_summary_is_social_until_the_import_holds_chats() {
        for (source, chats) in [
            ("facebook", "facebook_messenger"),
            ("instagram", "instagram_messages"),
            ("linkedin", "linkedin_messages"),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let import = journal.path().join("imports/20261203_010000");
            std::fs::create_dir_all(&import).unwrap();
            std::fs::write(import.join("summary.md"), "words").unwrap();
            let shown = |files: serde_json::Value| {
                let mut manifest = serde_json::json!({"source_type": source});
                if !files.is_null() {
                    manifest["files_created"] = files;
                }
                std::fs::write(import.join("imported.json"), manifest.to_string()).unwrap();
                std::fs::write(import.join("manifest.json"), manifest.to_string()).unwrap();
                agent_indexed_permission(Some(journal.path()), "imports/20261203_010000/summary.md")
            };
            let post =
                format!("chronicle/20170714/import.{source}/024000_300/social_transcript.md");
            let chat = format!(
                "chronicle/20170714/import.{chats}.aaaaaaaaaaaa/024000_300/conversation_transcript.jsonl"
            );
            assert_eq!(
                shown(serde_json::json!([post])),
                Some(AdmittedCategory::Social)
            );
            assert_eq!(shown(serde_json::json!([post, chat])), None);
            assert_eq!(shown(serde_json::Value::Null), None);
        }
    }

    #[test]
    fn manual_imports_keep_index_and_segment_permissions_agreeing() {
        use super::super::{ContentUnit, OfferedTo};
        for (stream, file, permission) in [
            ("import.text", "note_transcript.md", AdmittedCategory::Notes),
            (
                "import.text",
                "document_transcript.md",
                AdmittedCategory::Documents,
            ),
            (
                "import.image",
                "screenshot_transcript.md",
                AdmittedCategory::ScreenText,
            ),
            (
                "import.image",
                "image_transcript.md",
                AdmittedCategory::Photos,
            ),
        ] {
            let path = format!("20260407/{stream}/123456_300/{file}");
            let spec = file_spec(&path).unwrap();
            assert_eq!(spec.unit, ContentUnit::Segment);
            assert_eq!(spec.offered_to, OfferedTo::SEARCH_DASHBOARD_AGENT_TALENTS);
            assert_eq!(
                indexed_permission(None, &path, AdmittedCategory::Transcripts),
                permission
            );
            assert_eq!(segment_file_permission(&path), permission);
        }
    }

    #[test]
    fn email_ai_chats_and_coding_sessions_search_under_messages_while_text_imports_stay_excluded() {
        let email_path = "20261118/import.email/101600_300/conversation_transcript.jsonl";
        assert_eq!(
            agent_indexed_permission(None, email_path),
            Some(AdmittedCategory::Messages)
        );
        assert_eq!(
            segment_file_permission(email_path),
            AdmittedCategory::Messages
        );
        for source in [
            "facebook_messenger",
            "instagram_messages",
            "linkedin_messages",
        ] {
            let chat = format!(
                "20170714/import.{source}.{}/024000_300/conversation_transcript.jsonl",
                "a".repeat(12)
            );
            assert_eq!(
                agent_indexed_permission(None, &chat),
                Some(AdmittedCategory::Messages)
            );
            assert_eq!(segment_file_permission(&chat), AdmittedCategory::Messages);
        }
        // A generic text conversation's medium is unresolved; it stays out of agent search.
        let text_path = "20261118/import.text/101600_300/conversation_transcript.jsonl";
        assert_eq!(agent_indexed_permission(None, text_path), None);
        for stream in ["import.chatgpt", "import.claude", "import.gemini", "laptop"] {
            let files = if stream == "laptop" {
                ["claude_code_transcript.jsonl", "codex_transcript.jsonl"]
            } else {
                ["conversation_transcript.jsonl", "imported_audio.jsonl"]
            };
            for name in files {
                let path = format!("20260804/{stream}/120000_300/{name}");
                assert_eq!(segment_file_permission(&path), AdmittedCategory::Messages);
                assert_eq!(
                    segment_file_permission(&format!("chronicle/{path}")),
                    AdmittedCategory::Messages
                );
                assert_eq!(
                    agent_indexed_permission(None, &path),
                    Some(AdmittedCategory::Messages),
                    "{path}"
                );
            }
        }
    }

    #[test]
    fn every_kind_has_the_expected_stored_permission() {
        for spec in KINDS {
            assert_eq!(
                AdmittedCategory::from_stored_word(spec.stored_word),
                spec.permission
            );
            if let Some(permission) = spec.permission {
                assert_eq!(permission.as_str(), spec.stored_word);
                // An option is no material of its own, so search names none.
                if spec.option_of().is_some() {
                    assert_eq!(spec.query_alias, None);
                    continue;
                }
                assert_eq!(
                    AdmittedCategory::from_query_token(spec.query_alias.unwrap()),
                    Some(permission)
                );
                assert_eq!(
                    AdmittedCategory::from_stored_word(spec.query_alias.unwrap()),
                    None
                );
            }
        }
        assert_eq!(
            KINDS
                .iter()
                .map(|spec| (spec.kind, spec.permission.map(AdmittedCategory::as_str)))
                .collect::<Vec<_>>(),
            [
                (Kind::Transcripts, Some("transcripts")),
                (Kind::AudioMedia, Some("audio_media")),
                (Kind::Messages, Some("messages")),
                #[cfg(feature = "glow-dev")]
                (Kind::Glows, Some("glows")),
                (Kind::Social, Some("social")),
                (Kind::Transactions, Some("transactions")),
                (Kind::TransactionRows, Some("transaction_rows")),
                (Kind::Home, Some("home")),
                (Kind::Entities, Some("entities")),
                (Kind::ProfilePics, Some("profile_pics")),
                (Kind::Facets, Some("facets")),
                (Kind::Screen, Some("screen_text")),
                (Kind::Screenshots, Some("screenshots")),
                (Kind::Body, Some("body")),
                (Kind::WomensHealth, Some("womens_health")),
                (Kind::Notes, Some("notes")),
                (Kind::Documents, Some("documents")),
                (Kind::Calendar, Some("calendar")),
                (Kind::Places, Some("places")),
                (Kind::Photos, Some("photos")),
                #[cfg(feature = "social-memory-dev")]
                (Kind::Shared, Some("shared")),
                (Kind::Video, None),
            ]
        );
        assert_eq!(
            default_permission_words().collect::<Vec<_>>(),
            [
                "transcripts",
                "entities",
                "profile_pics",
                "facets",
                "notes",
                "documents",
                "calendar"
            ]
        );
        let everything = everything_permission_words();
        assert_eq!(
            everything.iter().any(|w| w == "glows"),
            cfg!(feature = "glow-dev")
        );
        assert!(!default_permission_words().any(|w| w == "glows"));
        assert!(!default_permission_words().any(|w| w == "home"));
        assert!(!everything.iter().any(|w| w == "home"));
        assert_eq!(
            AdmittedCategory::from_stored_word("glows").is_some(),
            cfg!(feature = "glow-dev")
        );
        for expected in [
            "transcripts",
            "audio_media",
            "messages",
            "transactions",
            "transaction_rows",
            "entities",
            "profile_pics",
            "facets",
            "screen_text",
            "screenshots",
            "body",
            "womens_health",
            "notes",
            "documents",
            "calendar",
            "places",
            "places_full",
            "photos",
        ] {
            assert!(
                everything.iter().any(|word| word == expected),
                "missing {expected} in {everything:?}"
            );
        }
        assert!(
            !everything
                .iter()
                .any(|word| word == "shared" || word == "social")
        );
        assert_eq!(
            AdmittedCategory::Facets.kind_spec().permission_group(),
            PermissionGroup::Everyday
        );
        assert_eq!(
            AdmittedCategory::Body.kind_spec().permission_group(),
            PermissionGroup::Sensitive
        );
        for word in ["video", "Video", "BODY", "Screen", "screen", "unknown"] {
            assert_eq!(AdmittedCategory::from_stored_word(word), None);
            assert_eq!(AdmittedCategory::from_query_token(word), None);
        }
    }

    #[test]
    fn profile_pics_ride_entities_and_only_the_owners_no_takes_them_away() {
        let words = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        // A grant from before the choice keeps them.
        assert!(profile_pics_admitted(&words(&["entities"])));
        assert!(!profile_pics_admitted(&words(&[
            "entities",
            NO_PROFILE_PICS
        ])));
        assert!(profile_pics_admitted(&words(&["entities", "profile_pics"])));
        assert!(!profile_pics_admitted(&words(&["transcripts"])));

        let mut chosen = words(&["entities"]);
        record_profile_pics_choice(&mut chosen);
        assert_eq!(chosen, words(&["entities", NO_PROFILE_PICS]));
        let mut chosen = words(&["entities", "profile_pics", NO_PROFILE_PICS]);
        record_profile_pics_choice(&mut chosen);
        assert_eq!(chosen, words(&["entities", "profile_pics"]));
        let mut chosen = words(&["transcripts", NO_PROFILE_PICS]);
        record_profile_pics_choice(&mut chosen);
        assert_eq!(chosen, words(&["transcripts"]));
        // New connections start with them ticked, under entities.
        assert!(default_permission_words().any(|word| word == "profile_pics"));
        let spec = AdmittedCategory::ProfilePics.kind_spec();
        assert_eq!(spec.option_of(), Some("entities"));
        assert_eq!(AdmittedCategory::from_stored_word(NO_PROFILE_PICS), None);
    }

    #[test]
    fn agent_indexed_permission_fails_closed_for_unknown_excluded_and_switchless_kinds() {
        use super::super::{ContentResolution, FileCondition, OfferedTo, PatternRoot, ScopeBasis};

        // Paths with no registry row, excluded rows (including video and non-content),
        // and excluded rows under a body stream all fail closed.
        for closed in [
            "20260407/default/120000_60/unknown_mystery.md",
            "20260407/default/120000_60/clip.mp4",
            "20260407/import.strava/120000_60/clip.mp4",
            "20260407/import.image/120000_60/import_kind.json",
            "20260407/phone/120000_60/imported.md",
            "20260407/default/120000_60/talents/topics.md",
            "imports/20260407_090000/summary.md",
        ] {
            assert_eq!(agent_indexed_permission(None, closed), None, "{closed}");
        }

        // Even if a registry row were admitted, a kind with no permission switch
        // (such as Kind::Video) or KindAssignment::NotContent fails closed.
        let admitted_video = FilePattern {
            pattern: "*/*/*/*.mp4",
            root: PatternRoot::DayRooted,
            format: FileFormat::Content(Family::Markdown),
            classification: ContentResolution::Indexed(Family::Markdown),
            disposition: IndexDisposition::Admitted {
                category: AdmittedCategory::Transcripts,
                basis: ScopeBasis::SegmentAssigned,
            },
            kind: KindAssignment::Settled(Kind::Video),
            unit: ContentUnit::Segment,
            offered_to: OfferedTo::NONE,
            condition: FileCondition::Path,
            segment: None,
        };
        assert_eq!(
            permission_for_spec(None, "20260407/default/120000_60/clip.mp4", &admitted_video),
            None
        );

        let admitted_not_content = FilePattern {
            kind: KindAssignment::NotContent,
            ..admitted_video
        };
        assert_eq!(
            permission_for_spec(
                None,
                "20260407/import.image/120000_60/import_kind.json",
                &admitted_not_content
            ),
            None
        );

        // Existing admitted paths keep their exact permissions.
        for (path, expected) in [
            (
                "20260407/import.obsidian/120000_60/note_transcript.md",
                AdmittedCategory::Notes,
            ),
            (
                "20260407/agent-memory-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/120000_60/note.txt",
                AdmittedCategory::Notes,
            ),
            ("20260407/body.md", AdmittedCategory::Body),
            (
                "20260407/import.strava/070000_300/talents/activity.md",
                AdmittedCategory::Body,
            ),
            ("20260407/location.md", AdmittedCategory::Places),
            (
                "20260407/default/120000_60/talents/screen_text.md",
                AdmittedCategory::ScreenText,
            ),
            ("20260407/talents/daily.md", AdmittedCategory::Facets),
            (
                "facets/work/activities/20260407.jsonl",
                AdmittedCategory::Facets,
            ),
            (
                "facets/work/entities/20260407.jsonl",
                AdmittedCategory::Entities,
            ),
            ("reflections/weekly/2026-W15.md", AdmittedCategory::Facets),
        ] {
            assert_eq!(
                agent_indexed_permission(None, path),
                Some(expected),
                "{path}"
            );
        }
    }

    #[test]
    fn places_precision_modifiers_fail_safer_and_preserve_legacy_bare_places() {
        let words = |list: &[&str]| list.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        // Without "places", stray modifiers grant nothing.
        assert_eq!(places_precision_admitted(&words(&["transcripts"])), None);
        assert_eq!(
            places_precision_admitted(&words(&["transcripts", PLACES_PRECISION_FULL])),
            None
        );
        // Legacy bare "places" stays at NamesOnly.
        assert_eq!(
            places_precision_admitted(&words(&["places"])),
            Some(PlacesPrecision::NamesOnly)
        );
        assert_eq!(
            places_precision_admitted(&words(&["places", PLACES_PRECISION_NAMES])),
            Some(PlacesPrecision::NamesOnly)
        );
        assert_eq!(
            places_precision_admitted(&words(&["places", PLACES_PRECISION_APPROX])),
            Some(PlacesPrecision::Approx)
        );
        assert_eq!(
            places_precision_admitted(&words(&["places", PLACES_PRECISION_FULL])),
            Some(PlacesPrecision::Full)
        );
        // Conflicting modifiers resolve to the safer/coarser tier.
        assert_eq!(
            places_precision_admitted(&words(&[
                "places",
                PLACES_PRECISION_FULL,
                PLACES_PRECISION_APPROX
            ])),
            Some(PlacesPrecision::Approx)
        );
        assert_eq!(
            places_precision_admitted(&words(&[
                "places",
                PLACES_PRECISION_FULL,
                PLACES_PRECISION_NAMES
            ])),
            Some(PlacesPrecision::NamesOnly)
        );
        // Recording an owner choice defaults to Full when places is ticked and strips when unticked.
        let mut chosen = words(&["places"]);
        record_places_precision_choice(&mut chosen, None);
        assert_eq!(chosen, words(&["places", PLACES_PRECISION_FULL]));
        record_places_precision_choice(&mut chosen, Some(PlacesPrecision::Approx));
        assert_eq!(chosen, words(&["places", PLACES_PRECISION_APPROX]));
        let mut unticked = words(&["transcripts", PLACES_PRECISION_FULL]);
        record_places_precision_choice(&mut unticked, Some(PlacesPrecision::Full));
        assert_eq!(unticked, words(&["transcripts"]));
        // Precision modifiers are never standalone kinds or permissions.
        for word in [
            PLACES_PRECISION_FULL,
            PLACES_PRECISION_APPROX,
            PLACES_PRECISION_NAMES,
        ] {
            assert!(is_places_precision_word(word));
            assert_eq!(AdmittedCategory::from_stored_word(word), None);
            assert_eq!(AdmittedCategory::from_query_token(word), None);
        }
        // Places stays unchecked by default.
        assert!(!default_permission_words().any(|word| word == "places"));
    }

    #[test]
    fn glows_kind_uses_catalog_copy_and_gates_kinds_registration() {
        let spec = AdmittedCategory::Glows.kind_spec();
        assert_eq!(spec.stored_word, "glows");
        assert!(!spec.checked_by_default);
        assert_eq!(spec.permission_group(), PermissionGroup::Sensitive);
        let copy = spec.permission_copy.expect("glows has catalog copy");
        assert_eq!(
            copy.label_id,
            "journal.window.agents.permission.kind.glows.label"
        );
        assert_eq!(
            copy.description_id,
            "journal.window.agents.permission.kind.glows.description"
        );
        assert_eq!(
            copy.render_label(|id| format!("resolved:{id}")),
            "resolved:journal.window.agents.permission.kind.glows.label"
        );
        assert_eq!(
            copy.render_description(|id| format!("resolved:{id}")),
            "resolved:journal.window.agents.permission.kind.glows.description"
        );
        assert_eq!(
            permission_kinds().any(|k| k.stored_word == "glows"),
            cfg!(feature = "glow-dev")
        );
        assert!(!default_permission_words().any(|word| word == "glows"));
        assert_eq!(
            everything_permission_words()
                .iter()
                .any(|word| word == "glows"),
            cfg!(feature = "glow-dev")
        );
    }
}
