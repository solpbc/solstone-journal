// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One outstanding body batch per mailbox lock. Until the intent exists
//! only private staging files exist. A rename consumes each staged file
//! exactly once, so replay never recreates a transcript removed by its owner.

use std::fs;

use super::*;
use crate::attachment_sync::sync_directory;
use solstone_core_format::{content::segment_items::live_parent, segment};

const INTENT: &str = "landing.json";
const NOTICE: &str = "publishing.json";
const TRANSCRIPT: &str = "conversation_transcript.jsonl";

fn storage(err: impl std::fmt::Display) -> EmailError {
    EmailError::Storage(err.to_string())
}

fn staging(root: &Path) -> PathBuf {
    store::config_dir(root).join("landing")
}

#[derive(Serialize, Deserialize)]
pub(super) struct Batch {
    pub landed: Vec<LandedRecord>,
    pub parents: Vec<ParentLinkRecord>,
    pub run: SyncRunRecord,
}

impl Batch {
    fn segments(&self, root: &Path) -> Result<Vec<CreatedEmailSegment>> {
        let mut seen = BTreeSet::new();
        let mut result = Vec::new();
        for rec in &self.landed {
            if !segment::is_date_key(&rec.day)
                || segment::segment_key(&rec.segment).as_deref() != Some(&rec.segment)
                || rec.segment_rel != format!("{}/{EMAIL_STREAM}/{}", rec.day, rec.segment)
                || rec.run_id != self.run.id
                || !self.run.segments.contains(&rec.segment_rel)
            {
                return Err(storage("invalid email landing coordinate"));
            }
            if seen.insert(&rec.segment_rel) {
                result.push(CreatedEmailSegment {
                    day: rec.day.clone(),
                    segment: rec.segment.clone(),
                    file: root
                        .join("chronicle")
                        .join(&rec.segment_rel)
                        .join(TRANSCRIPT),
                    attachment_files: Vec::new(),
                    transcript_created: true,
                });
            }
        }
        if result.is_empty()
            || !is_valid_run_id(&self.run.id)
            || self.parents.iter().any(|p| {
                !self.landed.iter().any(|r| {
                    r.key == p.sent_key
                        && r.segment_rel == p.segment_rel
                        && r.day == p.day
                        && r.segment == p.segment
                })
            })
        {
            return Err(storage("invalid email landing batch"));
        }
        Ok(result)
    }

    pub(super) fn stage(&self, root: &Path, transcripts: &[String]) -> Result<()> {
        let dir = staging(root);
        store::ensure_private_dir(&dir)?;
        for (i, body) in transcripts.iter().enumerate() {
            atomic_replace(
                dir.join(i.to_string()),
                body.as_bytes(),
                AtomicWriteOptions::default(),
            )
            .map_err(storage)?;
        }
        atomic_replace(
            store::config_dir(root).join(INTENT),
            &serde_json::to_vec(self).map_err(storage)?,
            AtomicWriteOptions::default(),
        )
        .map_err(storage)
    }

    fn verify(&self, path: &Path, seg: &CreatedEmailSegment) -> Result<()> {
        let raw = fs::read_to_string(path).map_err(storage)?;
        let mut lines = raw.lines();
        let header: Value =
            serde_json::from_str(lines.next().unwrap_or_default()).map_err(storage)?;
        if header.get("run_id").and_then(Value::as_str) != Some(self.run.id.as_str()) {
            return Err(storage("email landing run mismatch"));
        }
        for rec in self
            .landed
            .iter()
            .filter(|r| r.day == seg.day && r.segment == seg.segment)
        {
            let line = lines
                .next()
                .ok_or_else(|| storage("missing email landing row"))?;
            let row: Value = serde_json::from_str(line).map_err(storage)?;
            if row["email"]["key"].as_str() != Some(&rec.key)
                || hex_sha256(line.as_bytes()) != rec.sha256
            {
                return Err(storage("email landing row mismatch"));
            }
        }
        if lines.next().is_some() {
            return Err(storage("extra email landing rows"));
        }
        Ok(())
    }

    pub(super) fn finish(
        &self,
        root: &Path,
        landed: &[LandedRecord],
        parents: &[ParentLinkRecord],
        runs: &[SyncRunRecord],
    ) -> Result<()> {
        let dir = staging(root);
        for (i, seg) in self.segments(root)?.iter().enumerate() {
            let staged = dir.join(i.to_string());
            let target = seg.file.parent().expect("segment directory");
            let pending = staged.try_exists().map_err(storage)?;
            if pending {
                fs::create_dir_all(target).map_err(storage)?;
            }
            let _lock =
                solstone_core_journal_io::hold_lock(target, Default::default()).map_err(storage)?;
            if target
                .join("tombstone.json")
                .try_exists()
                .map_err(storage)?
            {
                // Owner removal wins, including a cut after the rename.
                if pending {
                    fs::remove_file(&staged).map_err(storage)?;
                }
            } else if !pending {
                self.verify(&seg.file, seg)?;
            } else {
                self.verify(&staged, seg)?;
                if seg.file.try_exists().map_err(storage)? {
                    if fs::read(&seg.file).map_err(storage)?
                        != fs::read(&staged).map_err(storage)?
                    {
                        return Err(storage("email landing coordinate in use"));
                    }
                    fs::remove_file(&staged).map_err(storage)?;
                } else {
                    fs::rename(&staged, &seg.file).map_err(storage)?;
                }
            }
            sync_directory(target)?;
            if pending {
                sync_directory(&dir)?;
            }
        }
        store::write_landed(root, landed)?;
        store::write_parent_links(root, parents)?;
        store::write_runs(root, runs)?;
        let config = store::config_dir(root);
        fs::rename(config.join(INTENT), config.join(NOTICE)).map_err(storage)?;
        sync_directory(&config)?;
        cleanup(root)
    }
}

fn cleanup(root: &Path) -> Result<()> {
    let dir = staging(root);
    if dir.try_exists().map_err(storage)? {
        fs::remove_dir_all(dir).map_err(storage)?;
    }
    Ok(())
}

fn read(root: &Path, name: &str) -> Result<Option<Batch>> {
    match fs::read(store::config_dir(root).join(name)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(storage),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(storage(e)),
    }
}

pub(super) fn recover(root: &Path) -> Result<()> {
    let Some(batch) = read(root, INTENT)? else {
        return cleanup(root);
    };
    let mut landed = store::read_landed(root)?;
    let mut parents = store::read_parent_links(root)?;
    let mut runs = store::read_runs(root)?;
    for rec in &batch.landed {
        if let Some(existing) = landed
            .iter()
            .find(|r| r.key == rec.key && r.segment_rel == rec.segment_rel)
        {
            if existing != rec {
                return Err(storage("conflicting email landing"));
            }
        } else {
            landed.push(rec.clone());
        }
    }
    for link in &batch.parents {
        if !parents.contains(link) {
            parents.push(link.clone());
        }
    }
    // A run can span many batches. Only coordinates accounted for by
    // the prior ledger and this batch may become run deletion targets.
    let mut segments = BTreeSet::new();
    let mut count = 0;
    for record in landed.iter().filter(|r| r.run_id == batch.run.id) {
        count += 1;
        segments.insert(&record.segment_rel);
    }
    if count != batch.run.messages
        || segments.len() != batch.run.segments.len()
        || segments != batch.run.segments.iter().collect()
        || landed
            .iter()
            .any(|r| r.run_id != batch.run.id && segments.contains(&r.segment_rel))
        || runs.iter().filter(|r| r.id == batch.run.id).any(|r| {
            r != &batch.run
                && (r.synced_at != batch.run.synced_at
                    || r.range_label != batch.run.range_label
                    || !batch.run.segments.starts_with(&r.segments)
                    || r.messages.checked_add(batch.landed.len()) != Some(count)
                    || r.segments
                        .iter()
                        .any(|s| batch.landed.iter().any(|b| &b.segment_rel == s)))
        })
    {
        return Err(storage("conflicting email run"));
    }
    upsert_run_record(&mut runs, &batch.run);
    batch.finish(root, &landed, &parents, &runs)
}

pub(super) fn publish(
    root: &Path,
    run: &str,
    segments: &[CreatedEmailSegment],
    hook: Option<BatchPublishHook<'_>>,
) -> Result<()> {
    if let Some(publish) = hook
        && !segments.is_empty()
        && publish(run, segments)?
    {
        crate::attachment_sync::acknowledge(root, segments)?;
    }
    fs::remove_file(store::config_dir(root).join(NOTICE)).map_err(storage)
}

pub(super) fn replay(root: &Path, hook: Option<BatchPublishHook<'_>>) -> Result<()> {
    recover(root)?;
    if let Some(batch) = read(root, NOTICE)? {
        let mut segments = batch.segments(root)?;
        segments.retain(|s| s.file.parent().is_some_and(live_parent));
        publish(root, &batch.run.id, &segments, hook)?;
    }
    crate::attachment_sync::replay_notices(root, hook)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_reuses_coordinates_across_every_ledger_and_publication_cut() {
        let day = "20261202".to_owned();
        let segment = "120301_300".to_owned();
        let rel = format!("{day}/{EMAIL_STREAM}/{segment}");
        let run = SyncRunRecord {
            id: "email-1".into(),
            synced_at: Timestamp::now().to_string(),
            range_label: None,
            messages: 1,
            segments: vec![rel.clone()],
        };
        let rec = LandedRecord {
            copy_digest: None,
            mailbox_id: None,
            key: "one".into(),
            run_id: run.id.clone(),
            day: day.clone(),
            segment: segment.clone(),
            segment_rel: rel.clone(),
            landed_at: run.synced_at.clone(),
            sha256: hex_sha256(br#"{"email":{"key":"one"}}"#),
        };
        let parent = ParentLinkRecord {
            parent_key: "parent".into(),
            parent_gm_msgid: None,
            parent_email_id: None,
            parent_message_id: None,
            parent_mailbox: None,
            parent_uid_validity: 0,
            parent_uid: 0,
            sent_key: rec.key.clone(),
            day,
            segment,
            segment_rel: rel.clone(),
        };
        let batch = Batch {
            landed: vec![rec],
            parents: vec![parent],
            run,
        };
        let body = "{\"run_id\":\"email-1\"}\n{\"email\":{\"key\":\"one\"}}\n";
        for damage in ["missing", "truncated", "wrong run", "installed"] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let path = staging(root).join("0");
            batch.stage(root, &[body.into()]).unwrap();
            match damage {
                "missing" => fs::remove_file(path).unwrap(),
                "truncated" => fs::write(path, &body[..25]).unwrap(),
                "wrong run" => fs::write(path, body.replace("email-1", "email-2")).unwrap(),
                _ => {
                    let dir = root.join("chronicle").join(&rel);
                    fs::create_dir_all(&dir).unwrap();
                    fs::remove_file(path).unwrap();
                    fs::write(dir.join(TRANSCRIPT), body.replace("one", "two")).unwrap();
                }
            }
            assert!(recover(root).is_err(), "{damage}");
            assert!(store::config_dir(root).join(INTENT).exists());
            assert!(store::read_landed(root).unwrap().is_empty());
            assert!(store::read_parent_links(root).unwrap().is_empty());
            assert!(store::read_runs(root).unwrap().is_empty());
        }
        for extra in [true, false] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            batch.stage(root, &[body.into()]).unwrap();
            let mut damaged = read(root, INTENT).unwrap().unwrap();
            if extra {
                damaged
                    .run
                    .segments
                    .push(format!("20261202/{EMAIL_STREAM}/120800_300"));
            } else {
                damaged.run.messages += 1;
            }
            fs::write(
                store::config_dir(root).join(INTENT),
                serde_json::to_vec(&damaged).unwrap(),
            )
            .unwrap();
            assert!(recover(root).is_err());
            assert!(store::read_runs(root).unwrap().is_empty());
            assert!(!root.join("chronicle").join(&rel).exists());
        }
        for cut in 0..=5 {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            let dir = root.join("chronicle").join(&rel);
            batch.stage(root, &[body.into()]).unwrap();
            if cut >= 1 {
                fs::create_dir_all(&dir).unwrap();
                fs::rename(staging(root).join("0"), dir.join(TRANSCRIPT)).unwrap();
            }
            if cut >= 2 {
                store::write_landed(root, &batch.landed).unwrap();
            }
            if cut >= 3 {
                store::write_parent_links(root, &batch.parents).unwrap();
            }
            if cut >= 4 {
                store::write_runs(root, std::slice::from_ref(&batch.run)).unwrap();
            }
            if cut == 5 {
                fs::remove_file(dir.join(TRANSCRIPT)).unwrap();
                fs::write(dir.join("tombstone.json"), "{}").unwrap();
            }
            if cut == 0 {
                let path = store::config_dir(root).join("landed.jsonl");
                fs::write(&path, "corrupt").unwrap();
                assert!(recover(root).is_err());
                assert_eq!(fs::read_to_string(&path).unwrap(), "corrupt");
                assert!(!dir.exists());
                fs::remove_file(path).unwrap();
            }
            recover(root).unwrap();
            recover(root).unwrap();
            let failed = replay(root, Some(&|_, _| Err(storage("publish interrupted"))));
            assert_eq!(failed.is_err(), cut != 5);
            let calls = std::cell::Cell::new(0);
            let hook = |id: &str, batch: &[CreatedEmailSegment]| {
                calls.set(calls.get() + 1);
                assert_eq!(id, "email-1");
                assert_eq!(batch.len(), 1);
                assert_eq!(batch[0].file, dir.join(TRANSCRIPT));
                assert_eq!(fs::read_to_string(&batch[0].file).unwrap(), body);
                Ok(true)
            };
            for _ in 0..2 {
                replay(root, Some(&hook)).unwrap();
            }
            assert_eq!(calls.get(), usize::from(cut != 5));
            assert_eq!(dir.join(TRANSCRIPT).exists(), cut != 5);
            assert_eq!(store::read_landed(root).unwrap(), batch.landed);
            assert_eq!(store::read_parent_links(root).unwrap(), batch.parents);
            assert_eq!(
                store::read_runs(root).unwrap(),
                std::slice::from_ref(&batch.run)
            );
        }
    }
}
