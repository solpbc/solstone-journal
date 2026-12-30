// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One bounded inventory per journal router. Only confirmation creates an import.
use super::*;
use crate::{
    geo::parse_utc_ts,
    holding::{decision_in_window_ts, resolve_range_bounds},
    types::RangeSpec,
};
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_format::photo_collection::CaptureTimeProvenance;
use solstone_core_import::takeout_photos::{PhotoImport, Previous, ResultKind, ReviewedSelection};
use std::{
    collections::BTreeSet,
    path::PathBuf,
    time::{Duration, Instant},
};

pub const IDLE: Duration = Duration::from_secs(1800);
const MAX_STILLS: usize = 150_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    version: u8,
    #[serde(default)]
    run: Option<String>,
    review_id: Option<String>,
    action: Action,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Start {
        total: usize,
        fingerprint: String,
        local: LocalCounts,
    },
    Batch {
        offset: usize,
        rows: Vec<TakeoutStill>,
    },
    Seal,
    Claim,
    Copy {
        ordinal: usize,
        original_sha256: String,
        jpeg: String,
    },
    Finish,
    Cancel,
    Status,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Invalid,
    Conflict,
    Expired,
    Retry,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalCounts {
    duplicates: u32,
    unsupported: u32,
    unreadable: u32,
    metadata_errors: u32,
    trashed: u32,
    ambiguous: u32,
    input_kind: String,
    has_tgz: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewAction {
    pub run_id: String,
    pub action: String,
    pub range: Option<String>,
}

struct Active {
    root: PathBuf,
    sender: String,
    token: String,
    pairing: String,
    review_id: String,
    previous: Option<Previous>,
    local: LocalCounts,
    review: Option<Review>,
    updated: Instant,
    fingerprint: String,
    inventory: Option<TakeoutInventory>,
    plan: Option<TakeoutPlan>,
    anchor: i64,

    history: Option<PhotoImport>,
}

#[derive(Default)]
pub struct Session(Option<Active>);

fn valid(row: &TakeoutStill) -> bool {
    match &row.capture_time {
        CaptureTimeEvidence::ExactInstant {
            instant,
            provenance,
            ..
        } => {
            instant.len() <= 48
                && matches!(
                    provenance,
                    CaptureTimeProvenance::Sidecar | CaptureTimeProvenance::EmbeddedExif
                )
        }
        CaptureTimeEvidence::LocalWallTime {
            local, provenance, ..
        } => local.len() <= 32 && *provenance == CaptureTimeProvenance::EmbeddedExif,
        CaptureTimeEvidence::Missing => true,
    }
}

impl Session {
    /// Returns the remaining idle lifetime for the router's expiry task.
    pub fn expire(&mut self) -> Option<Duration> {
        let idle = self.0.as_ref()?.updated.elapsed();
        if idle >= IDLE {
            self.0 = None;
            None
        } else {
            Some(IDLE - idle)
        }
    }

    pub fn origin(&self) -> Option<(&str, &str)> {
        self.0
            .as_ref()
            .map(|a| (a.sender.as_str(), a.pairing.as_str()))
    }
    pub fn apply(
        &mut self,
        root: &Path,
        sender: &str,
        pairing: &str,
        request: Request,
        mut new_token: impl FnMut() -> Option<String>,
    ) -> Result<Value, Failure> {
        if request.version != 2 || sender.is_empty() || pairing.is_empty() {
            return Err(Failure::Invalid);
        }
        self.expire();
        if let Action::Start {
            total,
            fingerprint,
            local,
        } = request.action
        {
            if self.0.is_some() {
                return Err(Failure::Conflict);
            }
            if total > MAX_STILLS
                || !is_sha256_hex(&fingerprint)
                || request.review_id.is_some()
                || !matches!(local.input_kind.as_str(), "archives" | "folder")
                || [
                    local.duplicates,
                    local.unsupported,
                    local.unreadable,
                    local.metadata_errors,
                    local.trashed,
                    local.ambiguous,
                ]
                .into_iter()
                .any(|n| n > 1_000_000)
            {
                return Err(Failure::Invalid);
            }
            let resume = request.run.is_some();
            let token = request
                .run
                .or_else(&mut new_token)
                .filter(|s| is_sha256_hex(s))
                .ok_or(Failure::Invalid)?;
            let review_id = new_token()
                .filter(|s| is_sha256_hex(s))
                .ok_or(Failure::Retry)?;
            let previous = if resume {
                Some(
                    PhotoImport::inspect(root, &history_key(&token, pairing))
                        .map_err(|_| Failure::Retry)?
                        .ok_or(Failure::Expired)?,
                )
            } else {
                None
            };
            let reply = json!({"run":token,"review_id":review_id});
            self.0 = Some(Active {
                pairing: pairing.into(),
                review_id,
                local,
                previous,
                review: None,
                root: root.to_owned(),
                sender: sender.into(),
                token,
                updated: Instant::now(),
                fingerprint,
                inventory: Some(TakeoutInventory::new(total)),
                plan: None,
                anchor: 0,
                history: None,
            });
            return Ok(reply);
        }
        let active = self
            .0
            .as_mut()
            .filter(|a| {
                a.root == root
                    && a.sender == sender
                    && a.pairing == pairing
                    && Some(&a.token) == request.run.as_ref()
                    && Some(&a.review_id) == request.review_id.as_ref()
            })
            .ok_or(Failure::Expired)?;
        if active.review.is_none() || active.history.is_some() {
            active.updated = Instant::now();
        }
        let reply = match request.action {
            Action::Start { .. } => unreachable!(),
            Action::Batch { offset, rows } => {
                if !rows.iter().all(valid) {
                    return Err(Failure::Invalid);
                }
                active
                    .inventory
                    .as_mut()
                    .ok_or(Failure::Conflict)?
                    .append(offset, &rows)
                    .map_err(|_| Failure::Conflict)?;
                json!({"next":offset+rows.len()})
            }
            Action::Seal => {
                let inventory = active.inventory.as_ref().ok_or(Failure::Conflict)?;
                if inventory.rows.len() != inventory.total {
                    return Err(Failure::Conflict);
                }
                let plan = active
                    .inventory
                    .take()
                    .unwrap()
                    .seal(
                        String::new(),
                        sender.into(),
                        &SelectionConfig::default(),
                        &crate::holding::owner_zone_name(root),
                        GeoResolver::shared(),
                    )
                    .map_err(|_| Failure::Invalid)?;
                let empty = plan.wanted.is_empty();
                active.seal(
                    plan,
                    Timestamp::now().as_second(),
                    new_token().ok_or(Failure::Retry)?,
                )?;
                let summary = active.summary()?;
                if empty {
                    self.0 = None;
                }
                summary
            }
            Action::Status => {
                let review = active.review.as_ref().ok_or(Failure::Conflict)?;
                if review.cancelled {
                    self.0 = None;
                    json!({"review":"cancelled"})
                } else if review.confirmed {
                    let mut value = active.summary()?;
                    value["review"] = json!("approved");
                    value
                } else {
                    json!({"review":"waiting"})
                }
            }
            Action::Claim => active.claim()?,
            Action::Copy {
                ordinal,
                original_sha256,
                jpeg,
            } => active.copy(ordinal, &original_sha256, &jpeg)?,
            Action::Finish => {
                let history = active.history.as_mut().ok_or(Failure::Conflict)?;
                if history.receipts().count()
                    != active.plan.as_ref().ok_or(Failure::Conflict)?.wanted.len()
                {
                    return Err(Failure::Conflict);
                }
                history.finish().map_err(|_| Failure::Retry)?;
                let summary = active.summary()?;
                self.0 = None;
                summary
            }
            Action::Cancel => {
                self.0 = None;
                json!({"cancelled":true})
            }
        };
        Ok(reply)
    }
}

mod review;
use review::Review;
fn history_key(token: &str, pairing: &str) -> String {
    format!("{:x}", Sha256::digest(format!("{token}:{pairing}")))
}

impl Active {
    fn summary(&self) -> Result<Value, Failure> {
        let plan = self.plan.as_ref().ok_or(Failure::Conflict)?;
        let days: BTreeSet<_> = plan
            .wanted
            .values()
            .filter_map(|s| s.metadata.local_iso.as_deref()?.get(..10))
            .collect();
        let mut pending: BTreeSet<_> = plan.wanted.keys().copied().collect();
        let (mut received, mut linked, mut left_out, mut suppressed) = (0, 0, 0, 0);
        let mut count = |i: usize, result: &ResultKind| -> Result<(), Failure> {
            if !pending.remove(&i) {
                return Err(Failure::Conflict);
            }
            match result {
                ResultKind::Received => received += 1,
                ResultKind::Linked => linked += 1,
                ResultKind::LeftOut => left_out += 1,
                ResultKind::Suppressed => suppressed += 1,
            }
            Ok(())
        };
        if let Some(history) = &self.history {
            for (i, r) in history.receipts() {
                count(i, r)?;
            }
        } else if let Some(old) = &self.previous {
            for (i, r) in old.receipts() {
                count(i, r)?;
            }
        }
        Ok(
            json!({"selected":plan.wanted.len(),"days":days.len(),"pending":pending,
            "import_id":self.history.as_ref().map(PhotoImport::id).or_else(||self.previous.as_ref().map(|p|p.id.as_str())),
            "complete":plan.wanted.is_empty()||self.history.as_ref().is_some_and(PhotoImport::complete)||self.previous.as_ref().is_some_and(|p|p.complete),
            "received":received,"linked":linked,"left_out":left_out,"suppressed":suppressed}),
        )
    }

    fn claim(&mut self) -> Result<Value, Failure> {
        let review = self
            .review
            .as_ref()
            .filter(|r| r.confirmed && !r.cancelled)
            .ok_or(Failure::Conflict)?;
        let plan = self.plan.as_mut().ok_or(Failure::Conflict)?;
        if self.history.is_none() {
            let selection = review::selection(plan, &self.fingerprint, &review.range, self.anchor);
            let history = PhotoImport::open(
                &self.root,
                &history_key(&self.token, &self.pairing),
                &selection,
                self.previous.as_ref(),
            )
            .map_err(|_| Failure::Retry)?
            .ok_or(Failure::Expired)?;
            plan.import_id = history.id().into();
            self.history = Some(history);
        }
        self.summary()
    }
    fn copy(&mut self, ordinal: usize, original: &str, encoded: &str) -> Result<Value, Failure> {
        let history = self.history.as_mut().ok_or(Failure::Conflict)?;
        let plan = self.plan.as_mut().ok_or(Failure::Conflict)?;
        if !plan.wanted.contains_key(&ordinal)
            || !is_sha256_hex(original)
            || encoded.len() > 3 * 1024 * 1024
        {
            return Err(Failure::Invalid);
        }
        let jpeg = crate::keep::decode_copy_jpeg_base64(encoded).map_err(|_| Failure::Invalid)?;
        if jpeg.len() as u64 > PREVIEW_512_MAX_BYTES || jpeg.is_empty() {
            return Err(Failure::Invalid);
        }
        let mut hash = Sha256::new();
        hash.update(original.as_bytes());
        hash.update(&jpeg);
        let proof = format!("{:x}", hash.finalize());
        let result = history
            .deliver(ordinal, proof, || {
                let outcome = plan
                    .receive(&self.root, ordinal, original, &jpeg)
                    .map_err(|e| e.to_string())?;
                Ok(match outcome {
                    CollectionPhotoReceiptOutcome::Received { coordinate, .. } => {
                        (ResultKind::Received, Some(coordinate))
                    }
                    CollectionPhotoReceiptOutcome::AlreadyReceived {
                        coordinate,
                        linked_existing: true,
                        ..
                    } => (ResultKind::Linked, Some(coordinate)),
                    CollectionPhotoReceiptOutcome::AlreadyReceived { .. } => {
                        (ResultKind::LeftOut, None)
                    }
                    CollectionPhotoReceiptOutcome::SuppressedByOwner { .. } => {
                        (ResultKind::Suppressed, None)
                    }
                })
            })
            .map_err(|_| Failure::Retry)?;
        Ok(json!({"ordinal":ordinal,"result":result}))
    }
}

#[cfg(test)]
mod tests;
