// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One-shot selection over a complete, locally deduplicated export.
//! The client retains the mapping from ordinals to members and original bytes.

pub mod session;

use std::collections::BTreeMap;
use std::path::Path;

use sha2::{Digest, Sha256};
use solstone_core_format::photo_collection::{
    CandidateAuthorship, CandidateLocation, CaptureTimeEvidence, CloudAvailability, DeliveryMode,
    PREVIEW_512_MAX_BYTES, PhotoCollectionRef, RenditionIdentity, RenditionKind, is_sha256_hex,
};
use solstone_core_segment::photo_receipt::{JournalPhotoReceiptStore, ReceiptAliasKey};

use crate::MAX_FOLDER_BATCH_CANDIDATES;
use crate::collections::{normalize_local_iso_for_import, photo_time_provenance};
use crate::evidence::{adapt_capture_time, adapt_location};
use crate::geo::GeoResolver;
use crate::raw::{
    CollectionCopyRequest, CollectionPhotoMetadata, CollectionPhotoReceiptOutcome, PhotoCopyError,
    receive_scoped_photo,
};
use crate::selection::{
    PhotoSelectionOutput, SelectionCandidate, UndatedPolicy, select_candidates,
};
use crate::types::{OwnerCorrections, SelectionConfig};

#[derive(Default, Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct TakeoutStill {
    pub capture_time: CaptureTimeEvidence,
    pub location: Option<CandidateLocation>,
    pub shared: bool,
    pub edited: bool,
    pub favorite: bool,
    #[serde(default)]
    pub hidden: bool,
    pub screenshot: bool,
}

impl TakeoutStill {
    fn candidate(&self, ordinal: usize) -> SelectionCandidate {
        SelectionCandidate {
            id: ordinal.to_string(),
            cloud_id: None,
            media_type: "photo".into(),
            capture_time: adapt_capture_time(&self.capture_time, false),
            location: adapt_location(self.location.as_ref()),
            authorship: if self.shared {
                CandidateAuthorship::Shared
            } else {
                CandidateAuthorship::PersonalCollection
            },
            anchors_own_context: false,
            hidden: self.hidden,
            screenshot: self.screenshot,
            rejected_rating: false,
            base_owner_marks: if self.favorite {
                vec!["favorite".into()]
            } else {
                vec![]
            },
            correction_album_ids: vec![],
            burst_identifier: None,
            represents_burst: false,
            burst_selection: None,
            availability: CloudAvailability::LocalAvailable,
            exclusion_detail: None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum InventoryError {
    BatchSize,
    OutOfSequence,
    ExceedsTotal,
    Incomplete,
}

pub struct TakeoutInventory {
    total: usize,
    rows: Vec<TakeoutStill>,
}

impl TakeoutInventory {
    #[must_use]
    pub fn new(total: usize) -> Self {
        Self {
            total,
            rows: Vec::new(),
        }
    }

    pub fn append(&mut self, offset: usize, batch: &[TakeoutStill]) -> Result<(), InventoryError> {
        if !(1..=MAX_FOLDER_BATCH_CANDIDATES).contains(&batch.len()) {
            return Err(InventoryError::BatchSize);
        }
        if offset != self.rows.len() {
            return Err(InventoryError::OutOfSequence);
        }
        if batch.len() > self.total - offset {
            return Err(InventoryError::ExceedsTotal);
        }
        self.rows.extend_from_slice(batch);
        Ok(())
    }

    /// Decisions are in selector order. Each decision ID is the decimal input
    /// ordinal, including references from collapsed shots to their winner.
    fn finish(
        &self,
        config: &SelectionConfig,
        owner_zone: &str,
        resolver: &GeoResolver,
    ) -> Result<PhotoSelectionOutput, InventoryError> {
        if self.rows.len() != self.total {
            return Err(InventoryError::Incomplete);
        }
        let candidates: Vec<_> = self
            .rows
            .iter()
            .enumerate()
            .map(|(i, still)| still.candidate(i))
            .collect();
        Ok(select_candidates(
            &candidates,
            config,
            &OwnerCorrections::default(),
            UndatedPolicy::LeaveOutForReview,
            owner_zone,
            resolver,
        ))
    }

    /// Seal this inventory under a journal-allocated import and paired sender.
    pub fn seal(
        self,
        import_id: String,
        submitter: String,
        config: &SelectionConfig,
        owner_zone: &str,
        resolver: &GeoResolver,
    ) -> Result<TakeoutPlan, InventoryError> {
        let output = self.finish(config, owner_zone, resolver)?;
        let mut wanted = BTreeMap::new();
        let exclusions = crate::selection::aggregate_left_out_buckets(
            output
                .decisions
                .iter()
                .filter(|d| d.decision != crate::types::DecisionKind::Keep)
                .map(|d| &d.reason),
        );
        for decision in output.decisions {
            if decision.decision != crate::types::DecisionKind::Keep {
                continue;
            }
            let ordinal = decision.id.parse::<usize>().expect("generated ordinal");
            let still = &self.rows[ordinal];
            let location = adapt_location(still.location.as_ref());
            let metadata = CollectionPhotoMetadata {
                time_provenance: photo_time_provenance(&decision, &still.capture_time),
                captured_at: decision.captured_at,
                local_iso: decision
                    .local_iso
                    .as_deref()
                    .map(normalize_local_iso_for_import),
                timezone: decision.timezone.or_else(|| Some(owner_zone.to_owned())),
                latitude: location.as_ref().map(|l| l.latitude),
                longitude: location.as_ref().map(|l| l.longitude),
                horizontal_accuracy_m: location.and_then(|l| l.horizontal_accuracy_m),
                ..Default::default()
            };
            wanted.insert(
                ordinal,
                ChosenStill {
                    metadata,
                    captured_ts: decision.captured_ts,
                    edited: still.edited,
                    receipt: None,
                },
            );
        }
        Ok(TakeoutPlan {
            exclusions,
            import_id,
            submitter,
            wanted,
        })
    }
}

struct ChosenStill {
    captured_ts: f64,
    metadata: CollectionPhotoMetadata,
    edited: bool,
    receipt: Option<(String, String, CollectionPhotoReceiptOutcome)>,
}

/// Retain only the selected subset while the client supplies reduced copies.
pub struct TakeoutPlan {
    exclusions: crate::types::LeftOutBreakdown,
    import_id: String,
    submitter: String,
    wanted: BTreeMap<usize, ChosenStill>,
}

impl TakeoutPlan {
    pub fn pending(&self) -> impl Iterator<Item = usize> + '_ {
        self.wanted
            .iter()
            .filter(|(_, s)| s.receipt.is_none())
            .map(|(ordinal, _)| *ordinal)
    }

    pub fn receive(
        &mut self,
        journal: &Path,
        ordinal: usize,
        original_sha256: &str,
        jpeg: &[u8],
    ) -> Result<CollectionPhotoReceiptOutcome, PhotoCopyError> {
        let chosen = self
            .wanted
            .get_mut(&ordinal)
            .ok_or_else(|| PhotoCopyError::NotWanted("unselected ordinal".into()))?;
        if !is_sha256_hex(original_sha256) || jpeg.len() as u64 > PREVIEW_512_MAX_BYTES {
            return Err(PhotoCopyError::Invalid("invalid selected copy".into()));
        }
        let preview = format!("{:x}", Sha256::digest(jpeg));
        if let Some((original, received, outcome)) = &chosen.receipt {
            return if original == original_sha256 && *received == preview {
                Ok(outcome.clone())
            } else {
                Err(PhotoCopyError::Invalid("changed copy on replay".into()))
            };
        }
        let ordinal = ordinal.to_string();
        let alias = ReceiptAliasKey::ImportRecord {
            import_id: self.import_id.clone(),
            member_path: ordinal.clone(),
        };
        let store = JournalPhotoReceiptStore::new(journal);
        // A run scope only. No collection registration, leases or watchers.
        let scope = PhotoCollectionRef::Library {
            collection_id: format!("import-{}", self.import_id),
            provider: "google-takeout".into(),
        };
        let request = CollectionCopyRequest {
            collection: &scope,
            submitter_cid: &self.submitter,
            device_name: None,
            candidate_id: &ordinal,
            submitter_local_id: None,
            cloud_id: None,
            wanted_revision: None,
            delivery_mode: DeliveryMode::Preview512,
            rendition: RenditionIdentity {
                rendition_kind: if chosen.edited {
                    RenditionKind::Edited
                } else {
                    RenditionKind::Preview
                },
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            sender_original_sha256: Some(original_sha256),
            facet: None,
            folder_event_link: None,
            conditional_face_check: false,
            bytes: jpeg,
            submitted_filename: solstone_core_format::content::LIBRARY_PHOTO_RAW,
        };
        let outcome =
            receive_scoped_photo(journal, &request, &chosen.metadata, &store, Some(alias))?;
        chosen.receipt = Some((original_sha256.to_owned(), preview, outcome.clone()));
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::select_folder_candidates;
    use crate::selection::PhotoDecision;
    use crate::types::DecisionKind;
    use solstone_core_format::photo_collection::{
        CaptureTimePrecision, CaptureTimeProvenance, CaptureTimeQualification,
        FolderInterpretation, FolderPhotoCandidate,
    };

    fn still(second: u8) -> TakeoutStill {
        TakeoutStill {
            capture_time: CaptureTimeEvidence::ExactInstant {
                instant: format!("2020-01-02T00:01:{second:02}Z"),
                recorded_offset_seconds: Some(-3600),
                precision: CaptureTimePrecision::Second,
                provenance: CaptureTimeProvenance::Sidecar,
            },
            ..Default::default()
        }
    }

    fn select(rows: &[TakeoutStill], size: usize, config: &SelectionConfig) -> Vec<PhotoDecision> {
        let mut run = TakeoutInventory::new(rows.len());
        for (i, batch) in rows.chunks(size).enumerate() {
            run.append(i * size, batch).unwrap();
        }
        run.finish(config, "UTC", GeoResolver::shared())
            .unwrap()
            .decisions
    }

    fn by_ordinal(mut decisions: Vec<PhotoDecision>) -> Vec<PhotoDecision> {
        decisions.sort_by_key(|d| d.id.parse::<usize>().unwrap());
        for (i, decision) in decisions.iter().enumerate() {
            assert_eq!(decision.id, i.to_string());
        }
        decisions
    }

    #[test]
    fn selects_across_batches_and_preserves_input_ordinals() {
        let rows = [
            still(8),
            TakeoutStill {
                favorite: true,
                ..still(2)
            },
            TakeoutStill {
                hidden: true,
                ..still(4)
            },
            TakeoutStill {
                screenshot: true,
                ..still(1)
            },
        ];
        let folders: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| FolderPhotoCandidate {
                candidate_id: i.to_string(),
                media_type: "photo".into(),
                capture_time: row.capture_time.clone(),
                favorite: row.favorite,
                hidden: row.hidden,
                screenshot: row.screenshot,
                ..Default::default()
            })
            .collect();
        for gap in [10.0, 1.0] {
            let config = SelectionConfig {
                collapse_gap_seconds: gap,
                ..Default::default()
            };
            let decisions = select(&rows, 1, &config);
            assert_eq!(decisions, select(&rows, rows.len(), &config));
            let folder = select_folder_candidates(
                &folders,
                FolderInterpretation::PersonalPhotoCollection,
                &config,
                &OwnerCorrections::default(),
                "UTC",
                GeoResolver::shared(),
            );
            assert_eq!(decisions, folder.decisions);
            let d = by_ordinal(decisions);
            assert_eq!(d.len(), rows.len());
            if gap > 6.0 {
                assert_eq!(d[0].decision, DecisionKind::LeftOut);
                assert_eq!(d[0].collapsed_into.as_deref(), Some("1"));
            } else {
                assert_eq!(d[0].decision, DecisionKind::Keep);
            }
            assert_eq!(d[1].decision, DecisionKind::Keep);
            assert_eq!(d[1].local_date.as_deref(), Some("2020-01-01"));
            assert_eq!(d[2].reason, "hidden");
            assert_eq!(d[3].reason, "screenshot");
        }
    }

    #[test]
    fn personal_and_favorite_items_do_not_anchor_shared_checks() {
        let rows = [
            still(1),
            TakeoutStill {
                shared: true,
                ..still(17)
            },
            TakeoutStill {
                shared: true,
                favorite: true,
                ..still(35)
            },
        ];
        let d = by_ordinal(select(&rows, 2, &SelectionConfig::default()));
        assert_eq!(d[0].authorship, CandidateAuthorship::PersonalCollection);
        assert_eq!(d[0].decision, DecisionKind::Keep);
        assert_eq!(d[1].decision, DecisionKind::LeftOut);
        assert_eq!(d[1].reason, "cloud_shared_album");
        assert!(d[1].near_moment_id.is_none());
        assert_eq!(d[2].authorship, CandidateAuthorship::Shared);
        assert!(d[2].admitted_via_owner_mark);
        assert_eq!(d[2].owner_marks, ["favorite"]);
        assert_eq!(d[2].decision, DecisionKind::Keep);
    }

    #[test]
    fn civil_time_requires_valid_location_to_resolve_and_marks_cannot_supply_dates() {
        let civil = |local: &str, latitude: Option<f64>| TakeoutStill {
            capture_time: CaptureTimeEvidence::LocalWallTime {
                local: local.into(),
                precision: CaptureTimePrecision::Second,
                provenance: CaptureTimeProvenance::EmbeddedExif,
            },
            location: latitude.map(|latitude| CandidateLocation {
                latitude,
                longitude: f64::default(),
                horizontal_accuracy_m: None,
                altitude: None,
            }),
            favorite: true,
            ..Default::default()
        };
        let wall = "2020-02-29T01:02:03";
        let rows = [
            civil(wall, None),
            civil(wall, Some(91.0)),
            civil(wall, Some(0.0)),
            civil("2020-02-30T01:02:03", None),
            TakeoutStill {
                favorite: true,
                ..Default::default()
            },
        ];
        let d = by_ordinal(select(&rows, 2, &SelectionConfig::default()));
        for item in &d[..2] {
            assert_eq!(
                item.time_qualification,
                CaptureTimeQualification::LocalWithoutOffset
            );
            assert_eq!(item.local_date.as_deref(), Some("2020-02-29"));
            assert!(item.captured_at.is_none());
        }
        assert_eq!(
            d[2].time_qualification,
            CaptureTimeQualification::ResolvedFromLocation
        );
        assert!(d[2].captured_at.is_some());
        for item in &d[3..] {
            assert_eq!(item.decision, DecisionKind::LeftOut);
            assert_eq!(item.reason, "missing_capture_date");
        }
    }

    #[test]
    fn rejects_gaps_overruns_and_partial_runs() {
        let mut run = TakeoutInventory::new(2);
        let rows = [still(1), still(2)];
        assert_eq!(run.append(0, &[]), Err(InventoryError::BatchSize));
        assert_eq!(
            run.append(usize::MAX, &rows),
            Err(InventoryError::OutOfSequence)
        );
        run.append(0, &rows[..1]).unwrap();
        assert_eq!(
            run.append(0, &rows[..1]),
            Err(InventoryError::OutOfSequence)
        );
        assert_eq!(run.append(1, &rows), Err(InventoryError::ExceedsTotal));
        assert_eq!(
            run.finish(&SelectionConfig::default(), "UTC", GeoResolver::shared())
                .unwrap_err(),
            InventoryError::Incomplete
        );
        let n = MAX_FOLDER_BATCH_CANDIDATES;
        let rows = vec![TakeoutStill::default(); n + 1];
        let mut run = TakeoutInventory::new(n);
        assert_eq!(run.append(0, &rows), Err(InventoryError::BatchSize));
        run.append(0, &rows[..n]).unwrap();
        let result = run
            .finish(&SelectionConfig::default(), "UTC", GeoResolver::shared())
            .unwrap();
        assert_eq!(result.decisions.len(), n);
        assert!(
            result
                .decisions
                .iter()
                .all(|d| d.decision == DecisionKind::LeftOut)
        );
    }
}
