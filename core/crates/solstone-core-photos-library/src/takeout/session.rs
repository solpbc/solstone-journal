// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One bounded inventory per journal router. Only confirmation creates an import.
use super::*;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_format::photo_collection::CaptureTimeProvenance;
use solstone_core_import::takeout_photos::{PhotoImport, ResultKind};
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
    action: Action,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Action {
    Start {
        total: usize,
        fingerprint: String,
    },
    Batch {
        offset: usize,
        rows: Vec<TakeoutStill>,
    },
    Seal,
    Confirm,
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

struct Active {
    root: PathBuf,
    sender: String,
    token: String,
    resume: bool,
    updated: Instant,
    fingerprint: String,
    inventory: Option<TakeoutInventory>,
    plan: Option<TakeoutPlan>,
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

    pub fn apply(
        &mut self,
        root: &Path,
        sender: &str,
        request: Request,
        new_token: impl FnOnce() -> Option<String>,
    ) -> Result<Value, Failure> {
        if request.version != 1 || sender.is_empty() {
            return Err(Failure::Invalid);
        }
        self.expire();
        if let Action::Start { total, fingerprint } = request.action {
            if self.0.is_some() {
                return Err(Failure::Conflict);
            }
            if total > MAX_STILLS || !is_sha256_hex(&fingerprint) {
                return Err(Failure::Invalid);
            }
            let resume = request.run.is_some();
            let token = request
                .run
                .or_else(new_token)
                .filter(|s| is_sha256_hex(s))
                .ok_or(Failure::Invalid)?;
            let reply = json!({"run":token});
            self.0 = Some(Active {
                root: root.to_owned(),
                sender: sender.into(),
                token,
                resume,
                updated: Instant::now(),
                fingerprint,
                inventory: Some(TakeoutInventory::new(total)),
                plan: None,
                history: None,
            });
            return Ok(reply);
        }
        let active = self
            .0
            .as_mut()
            .filter(|a| {
                a.root == root && a.sender == sender && Some(&a.token) == request.run.as_ref()
            })
            .ok_or(Failure::Expired)?;
        active.updated = Instant::now();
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
                if let Some(inventory) = &active.inventory {
                    if inventory.rows.len() != inventory.total {
                        return Err(Failure::Conflict);
                    }
                    let inventory = active.inventory.take().unwrap();
                    active.plan = Some(
                        inventory
                            .seal(
                                String::new(),
                                sender.into(),
                                &SelectionConfig::default(),
                                GeoResolver::shared(),
                            )
                            .map_err(|_| Failure::Invalid)?,
                    );
                }
                let summary = active.summary()?;
                if active
                    .plan
                    .as_ref()
                    .is_some_and(|plan| plan.wanted.is_empty())
                {
                    self.0 = None;
                }
                summary
            }
            Action::Status => active.summary()?,
            Action::Confirm => active.confirm()?,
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
        if let Some(history) = &self.history {
            for (i, result) in history.receipts() {
                if !pending.remove(&i) {
                    return Err(Failure::Conflict);
                }
                match result {
                    ResultKind::Received => received += 1,
                    ResultKind::Linked => linked += 1,
                    ResultKind::LeftOut => left_out += 1,
                    ResultKind::Suppressed => suppressed += 1,
                }
            }
        }
        Ok(
            json!({"selected":plan.wanted.len(),"days":days.len(),"pending":pending,
            "import_id":self.history.as_ref().map(PhotoImport::id),
            "complete": plan.wanted.is_empty() || self.history.as_ref().is_some_and(PhotoImport::complete),
            "received":received,"linked":linked,"left_out":left_out,"suppressed":suppressed}),
        )
    }

    fn confirm(&mut self) -> Result<Value, Failure> {
        let plan = self.plan.as_mut().ok_or(Failure::Conflict)?;
        if self.history.is_none() && !plan.wanted.is_empty() {
            let mut hash = Sha256::new();
            hash.update(self.fingerprint.as_bytes());
            for (&i, chosen) in &plan.wanted {
                hash.update((i as u64).to_be_bytes());
                hash.update([u8::from(chosen.edited)]);
                hash.update(serde_json::to_vec(&chosen.metadata).map_err(|_| Failure::Invalid)?);
            }
            let selection = format!("{:x}", hash.finalize());
            let key = format!(
                "{:x}",
                Sha256::digest(format!("{}:{}", self.token, self.sender))
            );
            let result =
                PhotoImport::open(&self.root, &key, &selection, plan.wanted.len(), self.resume);
            self.resume = true;
            let history = result.map_err(|_| Failure::Retry)?;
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
