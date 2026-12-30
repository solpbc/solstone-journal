// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};
use solstone_core_convey_http::window_catalog::text;

/// Only the producer of a journal-authored reason can attach its identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Reason {
    Unenforceable,
    NoRead,
    PermissionChanged,
    WholePlace,
    PersonOrActivity,
    OutsideScope,
    WeekWhole,
    IndexAbsent,
    IndexUnreadable,
    IndexLocked,
    EmptyIndex,
    NotIndexed,
    FileUnreadable,
    ReferenceMissing,
    AuditUnavailable,
    InvalidArguments,
    OperationConflict,
    OutsidePermission,
    Paused,
    ReceiptUnconfirmed,
    CursorUnavailable,
    OriginalEncoding,
    ResponsePreparation,
    ResponseSerialization,
    OriginalUnconfirmed,
    RecordValidation,
    RecordRead,
    DifferentBytes,
    ReservationPublication,
    ReadTranscripts,
    ReadAudioMedia,
    ReadMessages,
    ReadTransactions,
    ReadHome,
    ReadSocial,
    ReadEntities,
    ReadProfilePics,
    ReadFacets,
    ReadScreenText,
    ReadScreenshots,
    ReadBody,
    ReadWomensHealth,
    ReadNotes,
    ReadDocuments,
    ReadCalendar,
    ReadPlaces,
    ReadPhotos,
    ReadShared,
    MissingEntities,
    MissingFacets,
    MissingTranscripts,
    MissingWeek,
    MissingActivitySource,
    MissingSegment,
    MissingSearch,
    MissingSuggestion,
}

impl Reason {
    /// The English a reason was recorded with before its words changed, so an
    /// older record still reads in today's.
    pub(crate) fn formerly(self) -> Option<&'static str> {
        match self {
            Self::ReferenceMissing => {
                Some("the reference did not resolve to anything this connection may read")
            }
            Self::InvalidArguments => Some("the request's arguments were not valid for this tool"),
            _ => None,
        }
    }

    /// The reason a saved sentence stands for, in a record from before the
    /// reason itself was saved beside it.
    pub(crate) fn from_former(saved: &str) -> Option<Self> {
        [Self::ReferenceMissing, Self::InvalidArguments]
            .into_iter()
            .find(|reason| reason.formerly() == Some(saved))
    }

    pub(crate) fn render(self, locale: &str) -> String {
        if matches!(self, Self::ReadTransactions) {
            return "This connection does not have permission to read transactions.".to_owned();
        }
        let id = match self {
            Self::Unenforceable => "journal.window.agents.activity.reason.unenforceable",
            Self::NoRead => "journal.window.agents.activity.reason.no.read",
            Self::PermissionChanged => "journal.window.agents.activity.reason.permission.changed",
            Self::WholePlace => "journal.window.agents.activity.reason.whole.place",
            Self::PersonOrActivity => "journal.window.agents.activity.reason.person.or.activity",
            Self::OutsideScope => "journal.window.agents.activity.reason.outside.scope",
            Self::WeekWhole => "journal.window.agents.activity.reason.week.whole",
            Self::IndexAbsent => "journal.window.agents.activity.reason.index.absent",
            Self::IndexUnreadable => "journal.window.agents.activity.reason.index.unreadable",
            Self::IndexLocked => "journal.window.agents.activity.reason.index.locked",
            Self::EmptyIndex => "journal.window.agents.activity.reason.empty.index",
            Self::NotIndexed => "journal.window.agents.activity.reason.not.indexed",
            Self::FileUnreadable => "journal.window.agents.activity.reason.file.unreadable",
            Self::ReferenceMissing => "journal.window.agents.activity.reason.reference.missing",
            Self::AuditUnavailable => "journal.window.agents.activity.reason.audit.unavailable",
            Self::InvalidArguments => "journal.window.agents.activity.reason.invalid.arguments",
            Self::OperationConflict => "journal.window.agents.activity.reason.operation.conflict",
            Self::OutsidePermission => "journal.window.agents.activity.reason.outside.permission",
            Self::Paused => "journal.window.agents.activity.reason.paused",
            Self::ReceiptUnconfirmed => "journal.window.agents.activity.reason.receipt.unconfirmed",
            Self::CursorUnavailable => "journal.window.agents.activity.reason.cursor.unavailable",
            Self::OriginalEncoding => "journal.window.agents.activity.reason.original.encoding",
            Self::ResponsePreparation => {
                "journal.window.agents.activity.reason.response.preparation"
            }
            Self::ResponseSerialization => {
                "journal.window.agents.activity.reason.response.serialization"
            }
            Self::OriginalUnconfirmed => {
                "journal.window.agents.activity.reason.original.unconfirmed"
            }
            Self::RecordValidation => "journal.window.agents.activity.reason.record.validation",
            Self::RecordRead => "journal.window.agents.activity.reason.record.read",
            Self::DifferentBytes => "journal.window.agents.activity.reason.different.bytes",
            Self::ReservationPublication => {
                "journal.window.agents.activity.reason.reservation.publication"
            }
            Self::ReadTranscripts => "journal.window.agents.activity.reason.read.transcripts",
            Self::ReadAudioMedia => "journal.window.agents.activity.reason.read.audio.media",
            Self::ReadMessages => "journal.window.agents.activity.reason.read.messages",
            Self::ReadTransactions => "journal.window.agents.activity.reason.read.transactions",
            Self::ReadHome => "journal.window.agents.activity.reason.read.home",
            Self::ReadEntities => "journal.window.agents.activity.reason.read.entities",
            Self::ReadProfilePics => "journal.window.agents.activity.reason.read.profile.pics",
            Self::ReadFacets => "journal.window.agents.activity.reason.read.facets",
            Self::ReadScreenText => "journal.window.agents.activity.reason.read.screen.text",
            Self::ReadScreenshots => "journal.window.agents.activity.reason.read.screenshots",
            Self::ReadBody => "journal.window.agents.activity.reason.read.body",
            Self::ReadWomensHealth => "journal.window.agents.activity.reason.read.womens.health",
            Self::ReadNotes => "journal.window.agents.activity.reason.read.notes",
            Self::ReadDocuments => "journal.window.agents.activity.reason.read.documents",
            Self::ReadCalendar => "journal.window.agents.activity.reason.read.calendar",
            Self::ReadPlaces => "journal.window.agents.activity.reason.read.places",
            Self::ReadSocial => "journal.window.agents.activity.reason.read.social",
            Self::ReadShared => "journal.window.agents.activity.reason.read.shared",
            Self::ReadPhotos => "journal.window.agents.activity.reason.read.photos",
            Self::MissingEntities => "journal.window.agents.activity.reason.missing.entities",
            Self::MissingFacets => "journal.window.agents.activity.reason.missing.facets",
            Self::MissingTranscripts => "journal.window.agents.activity.reason.missing.transcripts",
            Self::MissingWeek => "journal.window.agents.activity.reason.missing.week",
            Self::MissingActivitySource => {
                "journal.window.agents.activity.reason.missing.activity.source"
            }
            Self::MissingSegment => "journal.window.agents.activity.reason.missing.segment",
            Self::MissingSearch => "journal.window.agents.activity.reason.missing.search",
            Self::MissingSuggestion => "journal.window.agents.activity.reason.missing.suggestion",
        };
        text(locale, id)
    }
}
