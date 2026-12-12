// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

const PRESETS: [&str; 4] = ["all", "1y", "6m", "30d"];

pub(super) struct Review {
    nonce: String,
    options: Vec<Value>,
    excluded: Value,
    pub(super) range: String,
    pub(super) confirmed: bool,
    pub(super) cancelled: bool,
}

fn cutoff(id: &str, anchor: i64) -> Result<Option<f64>, Failure> {
    if !PRESETS.contains(&id) || anchor <= 0 {
        return Err(Failure::Invalid);
    }
    let instant = Timestamp::from_second(anchor).map_err(|_| Failure::Invalid)?;
    let (_, start, _) = resolve_range_bounds(&RangeSpec::Preset(id.into()), instant)
        .map_err(|_| Failure::Invalid)?;
    Ok(start.as_deref().map(|s| parse_utc_ts(Some(s))))
}

pub(super) fn selection(
    plan: &TakeoutPlan,
    fingerprint: &str,
    range: &str,
    anchor: i64,
) -> Result<ReviewedSelection, Failure> {
    let mut hash = Sha256::new();
    hash.update(fingerprint.as_bytes());
    hash.update(range.as_bytes());
    hash.update(anchor.to_be_bytes());
    for (&i, chosen) in &plan.wanted {
        hash.update((i as u64).to_be_bytes());
        hash.update([u8::from(chosen.edited)]);
        hash.update(serde_json::to_vec(&chosen.metadata).map_err(|_| Failure::Invalid)?);
    }
    Ok(ReviewedSelection {
        range: range.into(),
        anchor,
        digest: format!("{:x}", hash.finalize()),
        total: plan.wanted.len(),
    })
}

fn restrict(plan: &mut TakeoutPlan, id: &str, anchor: i64) -> Result<(), Failure> {
    let start = cutoff(id, anchor)?;
    plan.wanted
        .retain(|_, item| decision_in_window_ts(item.captured_ts, start, None));
    Ok(())
}

impl Active {
    pub(super) fn seal(
        &mut self,
        mut plan: TakeoutPlan,
        now: i64,
        nonce: String,
    ) -> Result<(), Failure> {
        let all = plan.wanted.len();
        if all == 0 {
            if self.previous.is_some() {
                return Err(Failure::Expired);
            }
            self.plan = Some(plan);
            return Ok(());
        }
        let range = if let Some(old) = &self.previous {
            self.anchor = old.selection.anchor;
            let id = &old.selection.range;
            restrict(&mut plan, id, self.anchor)?;
            if plan.wanted.is_empty()
                || selection(&plan, &self.fingerprint, id, self.anchor)? != old.selection
            {
                return Err(Failure::Expired);
            }
            id.clone()
        } else {
            self.anchor = now;
            "all".into()
        };
        let local = &self.local;
        let local_skips = local.duplicates
            + local.trashed
            + local.ambiguous
            + local.unsupported
            + local.unreadable;
        let mut excluded = json!(plan.exclusions.reasons);
        excluded["shared_photos"] = excluded
            .as_object_mut()
            .unwrap()
            .remove("saved_and_shared")
            .unwrap_or(json!(0));
        excluded["locally_collapsed_copies"] = json!(local.duplicates);
        excluded["unsupported_format"] = json!(local.unsupported);
        excluded["unreadable"] = json!(local.unreadable);
        excluded["unreadable_sidecars"] = json!(local.metadata_errors);
        excluded["ambiguous"] = json!(local.ambiguous);
        excluded["rejected"] =
            json!(local.trashed as u64 + excluded["rejected"].as_u64().unwrap_or(0));
        let mut options = Vec::new();
        for id in PRESETS {
            if self.previous.is_some() && range != id {
                continue;
            }
            let start = cutoff(id, self.anchor)?;
            let mut days = BTreeSet::new();
            let mut count = 0usize;
            for item in plan.wanted.values() {
                if !decision_in_window_ts(item.captured_ts, start, None) {
                    continue;
                }
                days.insert(
                    item.metadata
                        .local_iso
                        .as_deref()
                        .and_then(|v| v.get(..10))
                        .ok_or(Failure::Invalid)?,
                );
                count += 1;
            }
            options.push(json!({"id":id,"days":days.len(),"selected_photos":count,
                "earliest_date":days.first(),"latest_date":days.last(),
                "left_out_total":local_skips as usize+plan.exclusions.total+all-count,
                "outside_range":all-count}));
        }
        self.review = Some(Review {
            nonce,
            options,
            range,
            confirmed: false,
            cancelled: false,
            excluded,
        });
        self.plan = Some(plan);
        Ok(())
    }

    fn dashboard(&self) -> Result<Value, Failure> {
        let review = self.review.as_ref().ok_or(Failure::Conflict)?;
        if review.cancelled {
            return Ok(json!({"kind":"cancelled","review_id":self.review_id}));
        }
        if review.confirmed {
            return Ok(
                json!({"kind":"confirmed","review_id":self.review_id,"import_id":self.history.as_ref().map(PhotoImport::id)}),
            );
        }
        let current = review
            .options
            .iter()
            .find(|o| o["id"] == review.range)
            .ok_or(Failure::Invalid)?;
        let mut excluded = review.excluded.clone();
        excluded["total"] = current["left_out_total"].clone();
        excluded["outside_range"] = current["outside_range"].clone();
        let summary = self.summary()?;
        let remaining = if self.previous.is_some() {
            summary["pending"].as_array().ok_or(Failure::Invalid)?.len()
        } else {
            current["selected_photos"]
                .as_u64()
                .ok_or(Failure::Invalid)? as usize
        };
        Ok(
            json!({"kind":"selection_ready","run_id":review.nonce,"review_id":self.review_id,
            "range_options":review.options,"selected_range":review.range,"left_out":excluded,
            "selected_count":current["selected_photos"],"days_count":current["days"],"can_confirm":current["selected_photos"]!=0,
            "earliest_date":current["earliest_date"],"latest_date":current["latest_date"],
            "scanned_total":current["left_out_total"].as_u64().unwrap_or(0)+current["selected_photos"].as_u64().unwrap_or(0),
            "input_kind":self.local.input_kind,"has_tgz":self.local.has_tgz,"locally_collapsed_copies":self.local.duplicates,
            "unsupported_format_items":self.local.unsupported,"unreadable_items":self.local.unreadable,
            "resuming":self.previous.is_some(),"remaining_count":remaining,"received_count":summary["received"],
            "matched_on_receipt":summary["linked"],"suppressed_at_receipt":summary["suppressed"],"left_out_at_receipt":summary["left_out"]}),
        )
    }
}

impl Session {
    pub fn dashboard(&mut self, root: &Path, id: &str) -> Result<Value, Failure> {
        self.expire();
        match &self.0 {
            Some(active)
                if active.root == root && active.review_id == id && active.review.is_some() =>
            {
                active.dashboard()
            }
            _ => Ok(json!({"kind":"idle"})),
        }
    }

    pub fn decide(
        &mut self,
        root: &Path,
        action: ReviewAction,
        next: String,
    ) -> Result<Value, Failure> {
        self.expire();
        let active = self
            .0
            .as_mut()
            .filter(|a| a.root == root)
            .ok_or(Failure::Conflict)?;
        let review = active
            .review
            .as_mut()
            .filter(|r| !r.confirmed && !r.cancelled && r.nonce == action.run_id)
            .ok_or(Failure::Conflict)?;
        match (action.action.as_str(), action.range) {
            ("select_range", Some(id))
                if active.previous.is_none() && PRESETS.contains(&id.as_str()) =>
            {
                review.range = id;
                review.nonce = next;
            }
            ("confirm_import", None) => {
                if !review
                    .options
                    .iter()
                    .any(|o| o["id"] == review.range && o["selected_photos"] != 0)
                {
                    return Err(Failure::Conflict);
                }
                restrict(
                    active.plan.as_mut().ok_or(Failure::Conflict)?,
                    &review.range,
                    active.anchor,
                )?;
                review.confirmed = true;
            }
            ("cancel_run", None) => review.cancelled = true,
            _ => return Err(Failure::Conflict),
        }
        active.updated = Instant::now();
        active.dashboard()
    }
}
