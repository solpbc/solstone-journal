// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable choices are saved before writing to a host. A network failure
//! leaves the same operation eligible to retry at the same record key.

use crate::{
    EXPERIENCE_COLLECTION,
    experience::{ApprovedWords, Mask, project},
    links::{self, Error, Link},
    photo::Uploads,
    space::{Session, delete_record, put_record},
    store,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_facets::{
    ActivityRef, HydratedExperience, HydratedMedia, ShareDetailPolicy, get_experience,
    hydrate_experience,
};
use solstone_core_system::owner_ask;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Address {
    pub facet: String,
    pub anchor_day: String,
    pub exp_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Share {
    pub address: Address,
    pub link_id: String,
    pub rkey: String,
    pub tier: String,
    pub mask: Mask,
    approved: ApprovedWords,
    created_at: String,
    updated_at: String,
    state: String,
    digest: Option<String>,
    #[serde(default)]
    put_pending: bool,
    remove: bool,
    #[serde(default)]
    omitted_photos: usize,
    #[serde(default)]
    reviewed_revision: u64,
}

/// What the owner chose in the share sheet.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Selection {
    pub tier: String,
    pub mask: Mask,
    /// The description the sheet showed with each photo that goes, by media ref.
    #[serde(default)]
    pub photo_text: BTreeMap<String, String>,
    #[serde(default)]
    pub reviewed_revision: Option<u64>,
}

fn owned_activity_key(primary: &str, act: &ActivityRef) -> (String, String, String, String) {
    let (day, facet, stream, id) = act.key(primary);
    (
        day.to_owned(),
        facet.to_owned(),
        stream.to_owned(),
        id.to_owned(),
    )
}

fn has_activity(set: &BTreeSet<ActivityRef>, target: &ActivityRef, primary: &str) -> bool {
    let key = target.key(primary);
    set.iter().any(|item| item.key(primary) == key)
}

fn pending_view(h: &HydratedExperience, s: &Share) -> Option<Value> {
    let exp = &h.experience;
    let unreviewed: Vec<_> = exp
        .journal_additions
        .iter()
        .filter(|add| add.revision > s.reviewed_revision)
        .collect();
    if unreviewed.is_empty() {
        return None;
    }
    let primary = &exp.primary_facet;

    let mut seen_acts = BTreeSet::new();
    let mut activities = Vec::new();
    for add in &unreviewed {
        for act_ref in &add.activities {
            let key = owned_activity_key(primary, act_ref);
            if !seen_acts.insert(key.clone()) || has_activity(&s.mask.activities, act_ref, primary)
            {
                continue;
            }
            if let Some(live) = h.hydrated.activities.iter().find(|a| {
                !a.missing && !a.hidden && owned_activity_key(primary, &a.ref_item) == key
            }) {
                activities.push(json!({
                    "ref": live.ref_item,
                    "title": live.title,
                    "started_at": live.started_at,
                    "ended_at": live.ended_at,
                }));
            }
        }
    }

    let mut moment_latest_rev: BTreeMap<&str, u64> = BTreeMap::new();
    for add in &unreviewed {
        for mid in &add.moment_ids {
            moment_latest_rev
                .entry(mid.as_str())
                .and_modify(|r| *r = (*r).max(add.revision))
                .or_insert(add.revision);
        }
    }
    let mut seen_moments = BTreeSet::new();
    let mut moments = Vec::new();
    for add in &unreviewed {
        for mid in &add.moment_ids {
            if !seen_moments.insert(mid.clone()) || s.mask.moments.contains(mid) {
                continue;
            }
            let add_rev = moment_latest_rev.get(mid.as_str()).copied().unwrap_or(0);
            let owner_rev = exp
                .owner_edit_revisions
                .moment_ids
                .get(mid)
                .copied()
                .unwrap_or(0);
            if owner_rev >= add_rev && exp.owner_holds.moment_ids.contains(mid) {
                continue;
            }
            if let Some(m) = exp.moments.iter().find(|m| &m.id == mid) {
                moments.push(json!({
                    "id": m.id,
                    "started_at": m.started_at,
                    "summary": m.summary,
                }));
            }
        }
    }

    let mut seen_media = BTreeSet::new();
    let mut media = Vec::new();
    for add in &unreviewed {
        for mref in &add.media_refs {
            if !seen_media.insert(mref.clone()) || s.mask.media.contains(mref) {
                continue;
            }
            if let Some(item) = h
                .hydrated
                .media
                .iter()
                .find(|m| m.live && m.image_url.is_some() && &m.media_ref == mref)
            {
                media.push(json!({
                    "media_ref": item.media_ref,
                    "alt": item.caption,
                }));
            }
        }
    }

    if activities.is_empty() && moments.is_empty() && media.is_empty() {
        return None;
    }

    Some(json!({
        "since_revision": s.reviewed_revision,
        "activities": activities,
        "moments": moments,
        "media": media,
    }))
}

enum EffectiveExperience {
    Ready(Box<HydratedExperience>),
    Hold,
}

/// Build the experience state that may be published to `s` right now.
///
/// Any journal-made addition (detection fold-in or detection-triggered recompose)
/// with `revision > s.reviewed_revision` is held off the wire — including rewritten
/// title, summary, locations, people, timestamps, and moments ("words wait too").
/// Direct owner edits and deletions still flow live on top of the pre-addition state.
fn effective_for_share(root: &Path, h: &HydratedExperience, s: &Share) -> EffectiveExperience {
    let exp = &h.experience;
    let unreviewed: Vec<_> = exp
        .journal_additions
        .iter()
        .filter(|add| add.revision > s.reviewed_revision)
        .collect();
    if unreviewed.is_empty() {
        return EffectiveExperience::Ready(Box::new(h.clone()));
    }
    let first = unreviewed[0];
    let max_words_rev = unreviewed
        .iter()
        .filter(|add| add.rewrote_words)
        .map(|add| add.revision)
        .max()
        .unwrap_or(0);
    let primary = &exp.primary_facet;
    let pending_act_keys: BTreeSet<_> = unreviewed
        .iter()
        .flat_map(|add| add.activities.iter())
        .map(|act| owned_activity_key(primary, act))
        .collect();

    let pending_media_refs: BTreeSet<&str> = unreviewed
        .iter()
        .flat_map(|add| add.media_refs.iter().map(String::as_str))
        .collect();
    let Some(prior) = first.prior.as_ref() else {
        // Pre-addition snapshot was scrubbed on permanent trash erase. Never leak
        // unreviewed rewritten prose; hold until the owner reviews.
        if max_words_rev > 0 {
            return EffectiveExperience::Hold;
        }
        let pending_moment_ids: BTreeSet<&str> = unreviewed
            .iter()
            .flat_map(|add| add.moment_ids.iter().map(String::as_str))
            .collect();
        let mut rec = exp.clone();
        rec.activities
            .retain(|act| !pending_act_keys.contains(&owned_activity_key(primary, act)));
        rec.moments.retain_mut(|m| {
            if pending_moment_ids.contains(m.id.as_str()) {
                return false;
            }
            m.media_refs
                .retain(|mref| !pending_media_refs.contains(mref.as_str()));
            true
        });
        return EffectiveExperience::Ready(Box::new(hydrate_experience(root, rec, None)));
    };

    let mut rec = exp.clone();
    rec.started_at = prior.started_at.clone();
    rec.ended_at = prior.ended_at.clone();
    rec.title = prior.title.clone();
    rec.summary = prior.summary.clone();
    rec.locations = prior.locations.clone();
    rec.entity_refs = prior.entity_refs.clone();
    rec.moments = prior.moments.clone();
    rec.activities = prior.activities.clone();

    // Honor live activity removals/deletions from the current record.
    let current_act_keys: BTreeSet<_> = exp
        .activities
        .iter()
        .map(|act| owned_activity_key(primary, act))
        .collect();
    rec.activities
        .retain(|act| current_act_keys.contains(&owned_activity_key(primary, act)));

    // Honor owner-added activities (non-pending) added at or after the hold started.
    let owner_revs = &exp.owner_edit_revisions;
    if owner_revs.activities >= first.revision {
        for act in &exp.activities {
            let key = owned_activity_key(primary, act);
            if !pending_act_keys.contains(&key)
                && !rec
                    .activities
                    .iter()
                    .any(|cur| owned_activity_key(primary, cur) == key)
            {
                rec.activities.push(act.clone());
            }
        }
        rec.activities.sort();
    }
    if rec.activities != prior.activities && !rec.activities.is_empty() {
        let (started_at, ended_at) =
            solstone_core_facets::compute_activities_span(root, primary, &rec.activities);
        rec.started_at = started_at;
        rec.ended_at = ended_at;
    }

    let effective_act_keys: BTreeSet<_> = rec
        .activities
        .iter()
        .map(|act| owned_activity_key(primary, act))
        .collect();
    let current_moment_ids: BTreeSet<&str> = exp.moments.iter().map(|m| m.id.as_str()).collect();
    rec.moments.retain_mut(|moment| {
        if owner_revs.moments > max_words_rev && !current_moment_ids.contains(moment.id.as_str()) {
            return false;
        }
        let had_refs = !moment.activity_refs.is_empty();
        moment
            .activity_refs
            .retain(|act| effective_act_keys.contains(&owned_activity_key(primary, act)));
        !had_refs
            || !moment.activity_refs.is_empty()
            || exp.owner_holds.moment_ids.contains(&moment.id)
    });

    // Overlay direct owner edits so the owner's own words still flow live without
    // exposing unreviewed journal-recomposed fields or unreviewed journal-added photos.
    if exp.owner_holds.title && owner_revs.title >= first.revision {
        rec.title = exp.title.clone();
    }
    if exp.owner_holds.summary && owner_revs.summary >= first.revision {
        rec.summary = exp.summary.clone();
    }
    if owner_revs.locations > max_words_rev {
        rec.locations = exp.locations.clone();
    }
    let prior_media_refs: BTreeSet<&str> = prior
        .moments
        .iter()
        .flat_map(|m| m.media_refs.iter().map(String::as_str))
        .collect();
    for moment in &exp.moments {
        if exp.owner_holds.moment_ids.contains(&moment.id)
            && owner_revs.moment_ids.get(&moment.id).copied().unwrap_or(0) >= first.revision
        {
            let mut filtered = moment.clone();
            filtered.media_refs.retain(|mref| {
                prior_media_refs.contains(mref.as_str())
                    || !pending_media_refs.contains(mref.as_str())
            });
            if let Some(slot) = rec.moments.iter_mut().find(|m| m.id == moment.id) {
                *slot = filtered;
            } else {
                rec.moments.push(filtered);
            }
        }
    }
    rec.moments
        .sort_by(|a, b| a.started_at.cmp(&b.started_at).then(a.id.cmp(&b.id)));

    EffectiveExperience::Ready(Box::new(hydrate_experience(root, rec, None)))
}

impl Share {
    pub fn view(&self) -> Value {
        self.view_with(None)
    }

    pub fn view_with(&self, hydrated: Option<&HydratedExperience>) -> Value {
        let pending = hydrated.and_then(|h| pending_view(h, self));
        let revision = hydrated.map_or(self.reviewed_revision, |h| h.experience.revision);
        json!({
            "link_id": self.link_id,
            "tier": self.tier,
            "mask": self.mask,
            "state": self.state,
            "omitted_photos": self.omitted_photos,
            "left_out": self.mask.left_out(),
            "updated_at": self.updated_at,
            "pending": pending,
            "revision": revision,
        })
    }

    pub fn is_live_sent(&self) -> bool {
        !self.remove && self.digest.is_some()
    }
}

pub fn list(root: &Path) -> Result<Vec<Share>, Error> {
    Ok(store::read(&root.join("social/sent/experience-shares.json"))?.unwrap_or_default())
}
fn save(root: &Path, values: &[Share]) -> Result<(), Error> {
    Ok(store::write(
        &root.join("social/sent/experience-shares.json"),
        &values,
    )?)
}

pub(crate) fn forget_link(root: &Path, link: &str) -> Result<(), Error> {
    let mut all = list(root)?;
    all.retain(|s| s.link_id != link);
    save(root, &all)
}

pub fn views(root: &Path, address: &Address) -> Result<Vec<Value>, Error> {
    let selected = list(root)?
        .into_iter()
        .filter(|s| &s.address == address)
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let hydrated = hydrate(root, address)?;
    let signed = crate::cli::DashboardAccount::new(root.to_owned()).status()?["signed_in"] == true;
    let composing = signed && pending_owner_compose(root, address)?;
    Ok(selected
        .into_iter()
        .map(|s| {
            let mut row = s.view_with(hydrated.as_ref());
            if !signed {
                row["state"] = "signin".into();
            } else if composing && !s.remove {
                row["state"] = "updating".into();
            }
            row
        })
        .collect())
}
fn hydrate(root: &Path, address: &Address) -> Result<Option<HydratedExperience>, Error> {
    Ok(
        get_experience(root, &address.facet, &address.anchor_day, &address.exp_id)
            .map_err(|_| {
                Error(
                    400,
                    "journal.window.facets.experiences.error.read.experience",
                )
            })?
            .map(|exp| hydrate_experience(root, exp, None)),
    )
}

fn pending_owner_compose(root: &Path, address: &Address) -> Result<bool, Error> {
    let asks = owner_ask::read(root).map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.check.experience.being.updated",
        )
    })?;
    Ok(asks.values().any(|ask| {
        ask.cause.as_deref() != Some(owner_ask::DETECT_CAUSE)
            && ask.experiences.iter().any(|e| {
                e.facet == address.facet
                    && e.anchor_day == address.anchor_day
                    && e.experience_id == address.exp_id
            })
    }))
}

pub fn put(root: &Path, address: Address, id: &str, choice: Selection) -> Result<Value, Error> {
    put_with(root, address, id, choice, push)
}

fn put_with(
    root: &Path,
    address: Address,
    id: &str,
    choice: Selection,
    deliver: impl FnOnce(&Path, &Link, &mut Share) -> Result<(), Error>,
) -> Result<Value, Error> {
    let _guard = links::lock(root)?;
    let links = links::list(root)?;
    let link = links::find(&links, id)?;
    if link.audience_unverified
        && !link.access_lost
        && link.role != "reader"
        && !crate::cli::groups_grant(root, &link.account)
    {
        return Err(Error(
            401,
            "journal.window.facets.experiences.error.group.sign.in",
        ));
    }
    if link.role == "reader" || link.access_lost || link.audience_unverified {
        return Err(Error(
            403,
            "journal.window.facets.experiences.error.link.sharing.access",
        ));
    }
    let h = shareable(root, &address)?;
    let mut all = list(root)?;
    let (idx, is_new) = stage(root, &mut all, &h, address, id, choice)?;
    save(root, &all)?;
    if let Err(err) = deliver(root, link, &mut all[idx]) {
        if is_new && all[idx].digest.is_none() && !all[idx].put_pending {
            all.remove(idx);
            let _ = save(root, &all);
        }
        return Err(err);
    }
    save(root, &all)?;
    Ok(all[idx].view_with(Some(&h)))
}

fn shareable(root: &Path, address: &Address) -> Result<HydratedExperience, Error> {
    let h = hydrate(root, address)?.ok_or(Error(
        404,
        "journal.window.facets.experiences.error.find.experience",
    ))?;
    if h.experience.hidden
        || !h
            .hydrated
            .activities
            .iter()
            .any(|a| !a.hidden && !a.missing)
    {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.experience.no.visible.activities.share",
        ));
    }
    Ok(h)
}

/// Puts what the owner chose on the share it is for, and says which one that is
/// and whether it is new. Nothing is saved.
fn stage(
    root: &Path,
    all: &mut Vec<Share>,
    h: &HydratedExperience,
    address: Address,
    id: &str,
    choice: Selection,
) -> Result<(usize, bool), Error> {
    let policy = ShareDetailPolicy::parse_tier(&choice.tier).ok_or(Error(
        400,
        "journal.window.facets.experiences.error.choose.much.experience.share",
    ))?;
    let Selection {
        mask,
        photo_text,
        reviewed_revision,
        ..
    } = choice;
    // The words beside a photo can be rewritten while the sheet is open.
    let rewritten = h.hydrated.media.iter().any(|media| {
        photo_text
            .get(&media.media_ref)
            .is_some_and(|shown| *shown != media.caption)
    });
    if rewritten || reviewed_revision.is_some_and(|rev| rev > h.experience.revision) {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again",
        ));
    }
    let existing_pos = all
        .iter()
        .position(|s| s.link_id == id && s.address == address);
    let existing_mask = existing_pos.map(|i| &all[i].mask);
    if !mask.validate_with_existing(h, existing_mask) {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again",
        ));
    }
    let now = Timestamp::now();
    let (idx, is_new) = match existing_pos {
        Some(i) => (i, false),
        None => {
            all.push(Share {
                address,
                link_id: id.to_owned(),
                rkey: store::new_rkey(now),
                tier: String::new(),
                mask: Mask::default(),
                approved: ApprovedWords::default(),
                created_at: now.to_string(),
                updated_at: now.to_string(),
                state: "updating".into(),
                digest: None,
                put_pending: false,
                remove: false,
                omitted_photos: 0,
                reviewed_revision: reviewed_revision.unwrap_or(h.experience.revision),
            });
            (all.len() - 1, true)
        }
    };
    let s = &mut all[idx];
    if !is_new {
        if let Some(rev) = reviewed_revision {
            s.reviewed_revision = s.reviewed_revision.max(rev);
        } else if pending_view(h, s).is_none() {
            s.reviewed_revision = s.reviewed_revision.max(h.experience.revision);
        }
    }
    s.tier = policy.tier_token().into();
    s.mask = mask;
    s.approved = match effective_for_share(root, h, s) {
        EffectiveExperience::Ready(ref effective) => ApprovedWords::selected(&s.mask, effective),
        EffectiveExperience::Hold => ApprovedWords::selected(&s.mask, h),
    }
    .with_photo_text(&photo_text, h);
    s.state = "updating".into();
    s.remove = false;
    Ok((idx, is_new))
}

/// The record this choice would send now, with each picture itself left out.
/// Nothing is sent or saved.
pub fn record(
    root: &Path,
    address: Address,
    id: Option<&str>,
    choice: Selection,
) -> Result<Value, Error> {
    let h = shareable(root, &address)?;
    let photos_go = links::list(root)?
        .iter()
        .find(|link| Some(link.id.as_str()) == id)
        .is_none_or(|link| crate::cli::photo_grant(root, &link.account));
    let mut all = list(root)?;
    let (idx, _) = stage(root, &mut all, &h, address, id.unwrap_or_default(), choice)?;
    let s = &mut all[idx];
    let EffectiveExperience::Ready(h) = effective_for_share(root, &h, s) else {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again",
        ));
    };
    let mut record = compose(root, s, &h, |media| {
        Ok((photos_go && crate::photo::stored(root, media).is_some())
            .then(|| json!({"$type": "app.solstone.memory.defs#image", "mimeType": "image/jpeg"})))
    })?;
    record["updatedAt"] = Timestamp::now().to_string().into();
    Ok(record)
}

/// The record a share comes to, dated as it was first shared. `picture` gives
/// each photo without its description, or nothing for one that can't go.
fn compose(
    root: &Path,
    s: &mut Share,
    h: &HydratedExperience,
    mut picture: impl FnMut(&HydratedMedia) -> Result<Option<Value>, Error>,
) -> Result<Value, Error> {
    s.approved.reconcile(&mut s.mask, h);
    let created = s.created_at.parse().map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.read.share.date",
        )
    })?;
    let tier = ShareDetailPolicy::parse_tier(&s.tier).ok_or(Error(
        500,
        "journal.window.facets.experiences.error.read.share.settings",
    ))?;
    let approved = &s.approved;
    let mut omitted = std::collections::BTreeSet::new();
    let record = project::<ProjectError>(root, h, tier, &s.mask, created, created, |media| {
        let image = picture(media)?;
        if image.is_none() {
            omitted.insert(media.media_ref.clone());
        }
        Ok(image.map(|image| approved.describe(image, media)))
    })
    .map_err(|err| err.0)?
    .ok_or(Error(
        409,
        "journal.window.facets.experiences.error.experience.changed.being.shared",
    ))?;
    s.omitted_photos = omitted.len();
    Ok(record)
}

fn push(root: &Path, link: &Link, s: &mut Share) -> Result<(), Error> {
    let h = hydrate(root, &s.address)?;
    let hide = s.remove
        || h.as_ref().is_none_or(|h| {
            h.experience.hidden
                || !h
                    .hydrated
                    .activities
                    .iter()
                    .any(|a| !a.hidden && !a.missing)
        });
    if !hide && (link.audience_unverified || link.role == "reader") {
        // An existing outgoing share can outlive the owner's ability to update it.
        // Keep it for a later pass while receipt and explicit withdrawal continue.
        s.state = "waiting".into();
        return Ok(());
    }
    if hide && !s.remove && s.digest.is_none() && s.state == "up_to_date" {
        return Ok(());
    }
    if !hide && pending_owner_compose(root, &s.address)? {
        s.state = "updating".into();
        return Ok(());
    }
    let result = links::network(root, |_, session| {
        push_with_session(root, session, link, s, h.as_ref(), hide)
    });
    s.state = match result {
        Ok(()) => "up_to_date",
        Err(Error(401, _)) => "signin",
        Err(Error(502, _)) => "waiting",
        Err(e) => return Err(e),
    }
    .into();
    Ok(())
}

fn push_with_session(
    root: &Path,
    session: &Session<'_>,
    link: &Link,
    s: &mut Share,
    h: Option<&HydratedExperience>,
    hide: bool,
) -> Result<(), Error> {
    if session.did != link.account {
        return Err(Error(
            401,
            "journal.window.facets.experiences.error.sign.account.you.used.link",
        ));
    }
    if hide {
        return delete_remote(root, session, link, s);
    }
    let h = h.ok_or(Error(
        404,
        "journal.window.facets.experiences.error.find.experience",
    ))?;
    let effective = match effective_for_share(root, h, s) {
        EffectiveExperience::Ready(effective) => effective,
        EffectiveExperience::Hold => return Ok(()),
    };
    if !effective
        .hydrated
        .activities
        .iter()
        .any(|a| !a.hidden && !a.missing)
    {
        // All previously reviewed activities were removed while only unreviewed
        // additions remain; retract the remote copy without publishing unreviewed items.
        return delete_remote(root, session, link, s);
    }
    write_live(root, session, link, s, &effective)
}

fn delete_remote(
    root: &Path,
    session: &Session<'_>,
    link: &Link,
    s: &mut Share,
) -> Result<(), Error> {
    match delete_record(session, &link.space, EXPERIENCE_COLLECTION, &s.rkey) {
        Err(crate::space::SpaceError::Rejected {
            error: Some(code), ..
        }) if matches!(
            code.as_str(),
            "RecordNotFound" | "SpaceDeleted" | "SpaceNotFound"
        ) => {}
        result => result?,
    }
    Uploads::load(root, &link.space, &s.rkey, session.did, session.pds)?.bind(root)?;
    s.digest = None;
    s.put_pending = false;
    Ok(())
}

struct ProjectError(Error);

impl From<&'static str> for ProjectError {
    fn from(message: &'static str) -> Self {
        Self(Error(400, message))
    }
}

impl From<Error> for ProjectError {
    fn from(err: Error) -> Self {
        Self(err)
    }
}

fn changed() -> Error {
    Error(
        409,
        "journal.window.facets.experiences.error.experience.changed.being.shared",
    )
}

fn write_live(
    root: &Path,
    session: &Session<'_>,
    link: &Link,
    s: &mut Share,
    h: &HydratedExperience,
) -> Result<(), Error> {
    let now = Timestamp::now();
    let mut uploads = Uploads::load(root, &link.space, &s.rkey, session.did, session.pds)?;
    let mut record = compose(root, s, h, |media| uploads.photo(root, session, media))?;
    let digest = crate::record::hex(&Sha256::digest(record.to_string().as_bytes()));
    if !s.put_pending && s.digest.as_ref() == Some(&digest) {
        return Ok(());
    }
    record["updatedAt"] = now.to_string().into();
    if !s.put_pending {
        // An accepted PUT can lose its acknowledgement. Persist the same record
        // key before sending so a later correction can replace or withdraw it.
        let mut saved = list(root)?;
        let row = saved
            .iter_mut()
            .find(|item| item.link_id == s.link_id && item.rkey == s.rkey)
            .ok_or_else(changed)?;
        row.put_pending = true;
        save(root, &saved)?;
        s.put_pending = true;
    }
    let written = put_record(
        session,
        &link.space,
        EXPERIENCE_COLLECTION,
        &s.rkey,
        &record,
    )?;
    if written.uri
        != format!(
            "{}/{}/{}/{}",
            link.space, session.did, EXPERIENCE_COLLECTION, s.rkey
        )
        || crate::record_content::check_value(&written.cid, &record).is_err()
    {
        return Err(Error(
            502,
            "journal.window.facets.experiences.error.confirm.change.account.host",
        ));
    }
    uploads.bind(root)?;
    s.updated_at = now.to_string();
    s.digest = Some(digest);
    s.put_pending = false;
    Ok(())
}

pub fn delete(root: &Path, address: &Address, id: &str) -> Result<(), Error> {
    let _guard = links::lock(root)?;
    let links = links::list(root)?;
    let link = links::find(&links, id)?;
    let mut all = list(root)?;
    let Some(i) = all
        .iter()
        .position(|s| s.link_id == id && &s.address == address)
    else {
        return Ok(());
    };
    all[i].remove = true;
    all[i].state = "updating".into();
    save(root, &all)?;
    push(root, link, &mut all[i])?;
    let removed = all[i].state == "up_to_date";
    if removed {
        all.remove(i);
    }
    save(root, &all)?;
    if removed {
        Ok(())
    } else if all[i].state == "signin" {
        Err(Error(
            401,
            "journal.window.facets.experiences.error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy",
        ))
    } else {
        Err(Error(
            502,
            "journal.window.facets.experiences.error.will.retry.confirm.shared.copy.removed",
        ))
    }
}

pub fn sync(root: &Path) -> Result<(), Error> {
    if list(root)?.is_empty() {
        return Ok(());
    }
    let _guard = links::lock(root)?;
    let links = links::list(root)?;
    let mut all = list(root)?;
    let mut first_error = None;
    for i in (0..all.len()).rev() {
        if let Some(link) = links
            .iter()
            .find(|l| l.id == all[i].link_id && !l.pending && !l.access_lost)
        {
            match push(root, link, &mut all[i]) {
                Ok(()) => {
                    if all[i].remove && all[i].state == "up_to_date" {
                        all.remove(i);
                    }
                    save(root, &all)?;
                }
                Err(err) => {
                    all[i].state = "waiting".into();
                    save(root, &all)?;
                    first_error.get_or_insert(err);
                }
            }
        }
    }
    first_error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_facets::{
        ComposedExperienceUpdate, ExperienceActivitiesMutation, ExperienceDirectPatch,
        ExperienceMoment, append_activity_record, apply_composed_experience, create_facet,
        mutate_experience_activities, set_experience_hidden, update_experience_direct,
        upsert_detected_experience,
    };
    use solstone_core_oauth::{
        atproto::DpopKeyPair,
        ssrf::{HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError},
    };
    use std::sync::Mutex;

    struct MockSpaceServer {
        lose_put_reply: std::sync::atomic::AtomicBool,
        writes: Mutex<Vec<(String, Value)>>,
        deletes: Mutex<Vec<String>>,
    }

    impl MockSpaceServer {
        fn new() -> Self {
            Self {
                lose_put_reply: Default::default(),
                writes: Mutex::new(Vec::new()),
                deletes: Mutex::new(Vec::new()),
            }
        }

        fn take_writes(&self) -> Vec<(String, Value)> {
            std::mem::take(&mut *self.writes.lock().unwrap())
        }

        fn take_deletes(&self) -> Vec<String> {
            std::mem::take(&mut *self.deletes.lock().unwrap())
        }
    }

    impl OAuthHttpClient for MockSpaceServer {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
            if request.url.ends_with("/xrpc/com.atproto.space.putRecord") {
                let body: Value =
                    serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap();
                let space = body["space"].as_str().unwrap().to_owned();
                let repo = body["repo"].as_str().unwrap();
                let collection = body["collection"].as_str().unwrap();
                let rkey = body["rkey"].as_str().unwrap();
                let record = body["record"].clone();
                let cid = crate::received::experience_cid(&record).unwrap();
                self.writes.lock().unwrap().push((space.clone(), record));
                if self
                    .lose_put_reply
                    .swap(false, std::sync::atomic::Ordering::Relaxed)
                {
                    return Err(SsrfFetchError::Connect);
                }
                let resp = json!({
                    "uri": format!("{space}/{repo}/{collection}/{rkey}"),
                    "cid": cid,
                });
                return Ok(HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: serde_json::to_vec(&resp).unwrap(),
                });
            }
            if request
                .url
                .ends_with("/xrpc/com.atproto.space.deleteRecord")
            {
                let body: Value =
                    serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap();
                let space = body["space"].as_str().unwrap().to_owned();
                self.deletes.lock().unwrap().push(space);
                return Ok(HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: b"{}".to_vec(),
                });
            }
            if request.url.ends_with("/xrpc/com.atproto.repo.uploadBlob") {
                let bytes = request.body.as_deref().unwrap_or_default();
                let cid = crate::photo::raw_cid(bytes);
                let resp = json!({
                    "blob": {
                        "$type": "blob",
                        "ref": {"$link": cid},
                        "mimeType": "image/jpeg",
                        "size": bytes.len(),
                    }
                });
                return Ok(HttpResponse {
                    status: 200,
                    headers: Vec::new(),
                    body: serde_json::to_vec(&resp).unwrap(),
                });
            }
            Err(SsrfFetchError::Connect)
        }
    }

    fn setup_journal() -> (
        tempfile::TempDir,
        Link,
        Link,
        ActivityRef,
        ActivityRef,
        ActivityRef,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .unwrap();

        let add_act = |id: &str, title: &str, seg: &str| {
            let mut row = serde_json::Map::new();
            row.insert("id".into(), json!(id));
            row.insert("stream".into(), json!("watch"));
            row.insert("activity".into(), json!("social"));
            row.insert("title".into(), json!(title));
            row.insert("description".into(), json!(format!("Details of {title}")));
            row.insert("segments".into(), json!([seg]));
            let _ = append_activity_record(root, "personal", "20261120", row).unwrap();
            std::fs::create_dir_all(root.join("chronicle/20261120/watch").join(seg)).unwrap();
            ActivityRef {
                day: "20261120".into(),
                stream: "watch".into(),
                id: id.into(),
                facet: None,
            }
        };
        let a1 = add_act("act_coffee", "Morning coffee", "090000_1800");
        let a2 = add_act("act_clinic", "Doctor visit", "110000_1800");
        let a3 = add_act("act_pharmacy", "Pharmacy stop", "130000_1800");

        // Plant a real tiny JPEG photo segment attached to the detection recompose.
        let photo_dir = root.join("chronicle/20261120/photos/111500_0");
        std::fs::create_dir_all(&photo_dir).unwrap();
        let mut jpeg = Vec::new();
        image::DynamicImage::new_rgb8(2, 2)
            .write_to(
                &mut std::io::Cursor::new(&mut jpeg),
                image::ImageFormat::Jpeg,
            )
            .unwrap();
        std::fs::write(photo_dir.join("original.jpg"), &jpeg).unwrap();
        std::fs::write(photo_dir.join("image_transcript.md"), "Waiting room sign").unwrap();

        let link_a = Link {
            id: "link-a".into(),
            account: "did:plc:owner".into(),
            space: "at:space/did:plc:owner/app.solstone.memory.shared/3n2wamhgx6k2a".into(),
            kind: "person".into(),
            name: "alice.test".into(),
            handle: Some("alice.test".into()),
            role: "authority".into(),
            members: vec![],
            invited_at: None,
            pending: false,
            moderation: Default::default(),
            policy_kind: String::new(),
            audience_unverified: false,
            member_lookup_after: None,
            access_lost: false,
            suspended_writers: BTreeSet::new(),
        };
        let link_b = Link {
            id: "link-b".into(),
            space: "at:space/did:plc:owner/app.solstone.memory.shared/3n2wamhgx6k2b".into(),
            name: "bob.test".into(),
            handle: Some("bob.test".into()),
            ..link_a.clone()
        };
        links::save(root, &[link_a.clone(), link_b.clone()]).unwrap();
        (dir, link_a, link_b, a1, a2, a3)
    }

    fn deliver_for<'a>(
        session: &'a Session<'a>,
    ) -> impl FnOnce(&Path, &Link, &mut Share) -> Result<(), Error> + 'a {
        move |root, link, s| {
            let h = hydrate(root, &s.address)?;
            let hide = s.remove
                || h.as_ref().is_none_or(|h| {
                    h.experience.hidden
                        || !h
                            .hydrated
                            .activities
                            .iter()
                            .any(|a| !a.hidden && !a.missing)
                });
            push_with_session(root, session, link, s, h.as_ref(), hide)?;
            s.state = "up_to_date".into();
            Ok(())
        }
    }

    fn full(mask: Mask, reviewed_revision: Option<u64>) -> Selection {
        Selection {
            tier: "full".into(),
            mask,
            reviewed_revision,
            ..Default::default()
        }
    }

    fn sync_all_with(root: &Path, session: &Session<'_>) {
        let all_links = links::list(root).unwrap();
        let mut all = list(root).unwrap();
        for share in &mut all {
            let link = all_links.iter().find(|l| l.id == share.link_id).unwrap();
            let h = hydrate(root, &share.address).unwrap();
            let hide = share.remove
                || h.as_ref().is_none_or(|h| {
                    h.experience.hidden
                        || !h
                            .hydrated
                            .activities
                            .iter()
                            .any(|a| !a.hidden && !a.missing)
                });
            push_with_session(root, session, link, share, h.as_ref(), hide).unwrap();
            share.state = "up_to_date".into();
        }
        save(root, &all).unwrap();
    }

    #[test]
    fn detection_addition_and_recompose_words_wait_until_reviewed_per_share_and_stale_revision_holds_newer()
     {
        let (dir, link_a, link_b, a1, a2, a3) = setup_journal();
        let root = dir.path();
        let server = MockSpaceServer::new();
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: &server,
            did: "did:plc:owner",
            pds: "https://owner.test",
            access_token: "tok",
            dpop_key: &key,
            now_unix: 100,
            nonce: Default::default(),
        };

        // 1. Auto-detected experience with initial compose.
        let initial = upsert_detected_experience(
            root,
            "personal",
            "20261120",
            None,
            "Morning coffee",
            Some("social_gathering"),
            vec![a1.clone()],
            "2026-11-20T09:00:00",
            "2026-11-20T09:30:00",
            "2026-11-20T10:00:00Z",
        )
        .unwrap()
        .unwrap();
        let composed0 = apply_composed_experience(
            root,
            &solstone_core_facets::get_experience(root, "personal", "20261120", &initial.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: "Morning coffee".into(),
                summary: "Coffee at the cafe.".into(),
                locations: vec!["Cafe".into()],
                entity_refs: vec![],
                moments: vec![ExperienceMoment {
                    id: "m1".into(),
                    started_at: "2026-11-20T09:00:00".into(),
                    ended_at: "2026-11-20T09:30:00".into(),
                    summary: "Met for espresso.".into(),
                    activity_refs: vec![a1.clone()],
                    segment_refs: vec!["20261120/watch/090000_1800".into()],
                    media_refs: vec![],
                }],
                started_at: None,
                ended_at: None,
            },
            "2026-11-20T10:01:00Z",
        )
        .unwrap()
        .unwrap();
        let base_rev = composed0.revision;
        let addr = Address {
            facet: "personal".into(),
            anchor_day: "20261120".into(),
            exp_id: initial.id.clone(),
        };

        // 2. Share with both Link A and Link B at base_rev.
        let view_a = put_with(
            root,
            addr.clone(),
            &link_a.id,
            full(Mask::default(), None),
            deliver_for(&session),
        )
        .unwrap();
        let view_b = put_with(
            root,
            addr.clone(),
            &link_b.id,
            full(Mask::default(), None),
            deliver_for(&session),
        )
        .unwrap();
        assert!(view_a["pending"].is_null());
        assert_eq!(view_a["revision"], base_rev);
        assert!(view_b["pending"].is_null());
        let initial_writes = server.take_writes();
        assert_eq!(initial_writes.len(), 2);
        assert_eq!(initial_writes[0].1["title"], "Morning coffee");
        assert_eq!(initial_writes[0].1["summary"], "Coffee at the cafe.");

        // 3. Detection folds in a2 (Doctor visit) and detection-triggered recompose rewrites
        // title, summary, locations, moments, and adds photo p2.
        let photo_ref = "20261120/photos/111500_0".to_owned();
        upsert_detected_experience(
            root,
            "personal",
            "20261120",
            Some(&initial.id),
            "Morning coffee",
            None,
            vec![a1.clone(), a2.clone()],
            "2026-11-20T09:00:00",
            "2026-11-20T11:30:00",
            "2026-11-20T12:00:00Z",
        )
        .unwrap()
        .unwrap();
        let after_detect_compose = apply_composed_experience(
            root,
            &solstone_core_facets::get_experience(root, "personal", "20261120", &initial.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: "Coffee and Doctor Visit".into(),
                summary: "Coffee followed by a doctor visit.".into(),
                locations: vec!["Cafe".into(), "Clinic".into()],
                entity_refs: vec![],
                moments: vec![
                    ExperienceMoment {
                        id: "m1".into(),
                        started_at: "2026-11-20T09:00:00".into(),
                        ended_at: "2026-11-20T09:30:00".into(),
                        summary: "Met for espresso before clinic.".into(),
                        activity_refs: vec![a1.clone()],
                        segment_refs: vec!["20261120/watch/090000_1800".into()],
                        media_refs: vec![],
                    },
                    ExperienceMoment {
                        id: "m2".into(),
                        started_at: "2026-11-20T11:00:00".into(),
                        ended_at: "2026-11-20T11:30:00".into(),
                        summary: "Checked in at the clinic.".into(),
                        activity_refs: vec![a2.clone()],
                        segment_refs: vec!["20261120/watch/110000_1800".into()],
                        media_refs: vec![photo_ref.clone()],
                    },
                ],
                started_at: Some("2026-11-20T09:00:00".into()),
                ended_at: Some("2026-11-20T11:30:00".into()),
            },
            "2026-11-20T12:01:00Z",
        )
        .unwrap()
        .unwrap();
        let rev_after_a2 = after_detect_compose.revision;

        // Live sync MUST NOT push a2, m2, p2, Clinic, or rewritten title/summary ("words wait too").
        sync_all_with(root, &session);
        assert!(
            server.take_writes().is_empty(),
            "detection addition and recomposed words must stay off the wire until reviewed"
        );

        // Both shares expose pending review matching backend-contract.md.
        let h_now = hydrate(root, &addr).unwrap().unwrap();
        for share in list(root).unwrap() {
            let v = share.view_with(Some(&h_now));
            assert_eq!(v["revision"], rev_after_a2);
            let p = &v["pending"];
            assert_eq!(p["since_revision"], base_rev);
            assert_eq!(p["activities"].as_array().unwrap().len(), 1);
            assert_eq!(p["activities"][0]["ref"]["id"], "act_clinic");
            assert_eq!(p["activities"][0]["title"], "Doctor visit");
            assert_eq!(p["moments"].as_array().unwrap().len(), 2);
            assert_eq!(p["media"].as_array().unwrap().len(), 1);
            assert_eq!(p["media"][0]["media_ref"], photo_ref);
        }

        // 4. Direct owner edit on `title` while pending exists MUST flow live WITHOUT leaking
        // the unreviewed recomposed summary, Clinic, a2, m2, or photo.
        update_experience_direct(
            root,
            "personal",
            "20261120",
            &initial.id,
            ExperienceDirectPatch {
                title: Some("Saturday morning coffee".into()),
                ..Default::default()
            },
            "owner",
            "2026-11-20T12:05:00Z",
        )
        .unwrap();
        sync_all_with(root, &session);
        let owner_edit_writes = server.take_writes();
        assert_eq!(owner_edit_writes.len(), 2);
        for (_, rec) in &owner_edit_writes {
            assert_eq!(rec["title"], "Saturday morning coffee");
            assert_eq!(rec["summary"], "Coffee at the cafe.");
            assert_eq!(rec["activities"].as_array().unwrap().len(), 1);
            assert_eq!(rec["activities"][0]["title"], "Morning coffee");
            assert_eq!(rec["moments"].as_array().unwrap().len(), 1);
            assert_eq!(rec["moments"][0]["summary"], "Met for espresso.");
            assert!(!rec.to_string().contains("Clinic"));
            assert!(!rec.to_string().contains("clinic"));
            assert!(!rec.to_string().contains("Doctor"));
        }
        // The record an owner can look at holds the same back.
        let mut looked = record(
            root,
            addr.clone(),
            Some(&link_a.id),
            full(Mask::default(), None),
        )
        .unwrap();
        let (_, sent) = owner_edit_writes
            .iter()
            .find(|(space, _)| *space == link_a.space)
            .unwrap();
        looked["updatedAt"] = sent["updatedAt"].clone();
        assert_eq!(looked, *sent);

        // 5. Before Link A submits its review of `rev_after_a2`, detection folds in a3 (Pharmacy)
        // and recomposes again -> newer additions arrive!
        upsert_detected_experience(
            root,
            "personal",
            "20261120",
            Some(&initial.id),
            "Morning coffee",
            None,
            vec![a1.clone(), a2.clone(), a3.clone()],
            "2026-11-20T09:00:00",
            "2026-11-20T13:30:00",
            "2026-11-20T13:40:00Z",
        )
        .unwrap()
        .unwrap();
        let after_a3 = apply_composed_experience(
            root,
            &solstone_core_facets::get_experience(root, "personal", "20261120", &initial.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: "Ignored because owner holds title".into(),
                summary: "Coffee, doctor visit, and secret pharmacy stop.".into(),
                locations: vec!["Cafe".into(), "Clinic".into(), "Pharmacy".into()],
                entity_refs: vec![],
                moments: vec![
                    ExperienceMoment {
                        id: "m1".into(),
                        started_at: "2026-11-20T09:00:00".into(),
                        ended_at: "2026-11-20T09:30:00".into(),
                        summary: "Met for espresso before clinic.".into(),
                        activity_refs: vec![a1.clone()],
                        segment_refs: vec!["20261120/watch/090000_1800".into()],
                        media_refs: vec![],
                    },
                    ExperienceMoment {
                        id: "m2".into(),
                        started_at: "2026-11-20T11:00:00".into(),
                        ended_at: "2026-11-20T11:30:00".into(),
                        summary: "Checked in at the clinic.".into(),
                        activity_refs: vec![a2.clone()],
                        segment_refs: vec!["20261120/watch/110000_1800".into()],
                        media_refs: vec![photo_ref.clone()],
                    },
                    ExperienceMoment {
                        id: "m3".into(),
                        started_at: "2026-11-20T13:00:00".into(),
                        ended_at: "2026-11-20T13:30:00".into(),
                        summary: "Picked up prescription at pharmacy.".into(),
                        activity_refs: vec![a3.clone()],
                        segment_refs: vec!["20261120/watch/130000_1800".into()],
                        media_refs: vec![],
                    },
                ],
                started_at: Some("2026-11-20T09:00:00".into()),
                ended_at: Some("2026-11-20T13:30:00".into()),
            },
            "2026-11-20T13:41:00Z",
        )
        .unwrap()
        .unwrap();
        let rev_after_a3 = after_a3.revision;

        // 6. Link A submits a STALE review (`reviewed_revision = rev_after_a2`), leaving `a2`
        // and `photo_ref` UNCHECKED (in mask) and approving `m2`.
        let mut stale_mask = Mask::default();
        stale_mask.activities.insert(a2.clone());
        stale_mask.media.insert(photo_ref.clone());
        let reviewed_a_stale = put_with(
            root,
            addr.clone(),
            &link_a.id,
            full(stale_mask.clone(), Some(rev_after_a2)),
            deliver_for(&session),
        )
        .unwrap();

        // Stale PUT publishes ONLY up to `rev_after_a2`: a3, m3, and "secret pharmacy" stay off!
        let stale_writes = server.take_writes();
        assert_eq!(stale_writes.len(), 1);
        assert_eq!(stale_writes[0].0, link_a.space);
        let wire_a = &stale_writes[0].1;
        assert_eq!(wire_a["title"], "Saturday morning coffee");
        assert_eq!(wire_a["summary"], "Coffee followed by a doctor visit.");
        assert_eq!(wire_a["activities"].as_array().unwrap().len(), 1); // a2 was masked out!
        assert!(!wire_a.to_string().contains("Pharmacy"));
        assert!(!wire_a.to_string().contains("pharmacy"));
        assert!(!wire_a.to_string().contains("prescription"));
        assert!(wire_a["moments"][1].get("media").is_none()); // photo_ref masked out!

        // Newer additions (a3, m3) stay pending for Link A; a2 and photo_ref do NOT re-prompt.
        assert_eq!(reviewed_a_stale["revision"], rev_after_a3);
        assert_eq!(reviewed_a_stale["pending"]["since_revision"], rev_after_a2);
        assert_eq!(
            reviewed_a_stale["pending"]["activities"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            reviewed_a_stale["pending"]["activities"][0]["ref"]["id"],
            "act_pharmacy"
        );
        assert_eq!(
            reviewed_a_stale["pending"]["moments"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(reviewed_a_stale["pending"]["moments"][0]["id"], "m3");
        assert!(
            reviewed_a_stale["pending"]["media"]
                .as_array()
                .unwrap()
                .is_empty()
        );

        // Link B is still completely independent and holds BOTH a2 and a3 off its wire.
        sync_all_with(root, &session);
        assert!(server.take_writes().is_empty());
        let h_latest = hydrate(root, &addr).unwrap().unwrap();
        let share_b = list(root)
            .unwrap()
            .into_iter()
            .find(|s| s.link_id == link_b.id)
            .unwrap();
        let view_b_pending = share_b.view_with(Some(&h_latest));
        assert_eq!(view_b_pending["pending"]["since_revision"], base_rev);
        assert_eq!(
            view_b_pending["pending"]["activities"]
                .as_array()
                .unwrap()
                .len(),
            2
        );

        // 7. Link A finishes reviewing `rev_after_a3`, leaving `a3` and `m3` unchecked in mask.
        let mut final_mask = stale_mask;
        final_mask.activities.insert(a3.clone());
        final_mask.moments.insert("m3".into());
        let reviewed_a_final = put_with(
            root,
            addr.clone(),
            &link_a.id,
            full(final_mask, Some(rev_after_a3)),
            deliver_for(&session),
        )
        .unwrap();
        assert!(reviewed_a_final["pending"].is_null());
        let final_writes = server.take_writes();
        assert_eq!(final_writes.len(), 1);
        assert_eq!(final_writes[0].1["activities"].as_array().unwrap().len(), 1);
        assert_eq!(final_writes[0].1["moments"].as_array().unwrap().len(), 2);

        // 8. Muting the experience immediately deletes even shares that still have pending items.
        set_experience_hidden(
            root,
            "personal",
            "20261120",
            &initial.id,
            true,
            "owner",
            None,
            "2026-11-20T14:00:00Z",
        )
        .unwrap();
        sync_all_with(root, &session);
        let deletes = server.take_deletes();
        assert_eq!(deletes.len(), 2);
        assert!(deletes.contains(&link_a.space));
        assert!(deletes.contains(&link_b.space));
    }

    /// Signs in with leave to upload photos.
    fn allow_photos(root: &Path) {
        use solstone_core_oauth::store::{
            ClientRegistration, OAuthCredentialDoc, OAuthTokens, ServiceId, save_credential_file,
        };
        let service = ServiceId::new("atproto-experiences").unwrap();
        let mut doc = OAuthCredentialDoc::new(&service, "https://auth.test/token");
        doc.subject = Some("did:plc:owner".into());
        doc.registration = Some(ClientRegistration {
            client_id: "http://localhost?x".into(),
            client_secret: None,
            mode: solstone_core_oauth::registration::RegistrationMode::Static,
            client_refused: false,
        });
        doc.tokens = Some(OAuthTokens {
            access_token: "tok".into(),
            refresh_token: None,
            token_type: "DPoP".into(),
            expires_at: None,
            scopes: vec!["blob:image/*".into()],
        });
        save_credential_file(root, &service, &doc).unwrap();
        assert!(crate::cli::photo_grant(root, "did:plc:owner"));
    }

    #[test]
    fn a_photo_goes_with_the_description_the_owner_was_shown_and_no_other() {
        let (dir, link, _, act, _, _) = setup_journal();
        let root = dir.path();
        let server = MockSpaceServer::new();
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: &server,
            did: "did:plc:owner",
            pds: "https://owner.test",
            access_token: "tok",
            dpop_key: &key,
            now_unix: 100,
            nonce: Default::default(),
        };
        let photo = "20261120/photos/111500_0";
        let describe = |text: &str| {
            std::fs::write(
                root.join("chronicle/20261120/photos/111500_0/image_transcript.md"),
                text,
            )
            .unwrap();
        };
        let exp = upsert_detected_experience(
            root,
            "personal",
            "20261120",
            None,
            "Morning coffee",
            None,
            vec![act.clone()],
            "2026-11-20T09:00:00",
            "2026-11-20T09:30:00",
            "2026-11-20T10:00:00Z",
        )
        .unwrap()
        .unwrap();
        apply_composed_experience(
            root,
            &exp,
            ComposedExperienceUpdate {
                title: "Morning coffee".into(),
                summary: "Coffee at the cafe.".into(),
                locations: vec![],
                entity_refs: vec![],
                moments: vec![ExperienceMoment {
                    id: "m1".into(),
                    started_at: "2026-11-20T09:00:00".into(),
                    ended_at: "2026-11-20T09:30:00".into(),
                    summary: "Met for espresso.".into(),
                    activity_refs: vec![act],
                    segment_refs: vec![],
                    media_refs: vec![photo.into()],
                }],
                started_at: None,
                ended_at: None,
            },
            "2026-11-20T10:01:00Z",
        )
        .unwrap()
        .unwrap();
        let address = Address {
            facet: "personal".into(),
            anchor_day: "20261120".into(),
            exp_id: exp.id,
        };
        let shown = |text: &str| Selection {
            photo_text: BTreeMap::from([(photo.into(), text.into())]),
            ..full(Mask::default(), None)
        };
        let share = |choice: Selection| {
            put_with(
                root,
                address.clone(),
                &link.id,
                choice,
                deliver_for(&session),
            )
            .unwrap();
        };
        // The one photo in the only record written since the last look.
        let written = || {
            let mut writes = server.take_writes();
            assert_eq!(writes.len(), 1);
            let record = writes.remove(0).1;
            let image = record["moments"][0]["media"][0].clone();
            assert_eq!(image["blob"]["$type"], "blob", "the photo itself goes");
            (record, image["alt"].clone())
        };

        describe("Quinn by the sign");
        let look = || {
            let choice = shown("Quinn by the sign");
            record(root, address.clone(), Some(&link.id), choice).unwrap()
        };
        // Without leave to upload photos, none goes, so none is listed.
        assert!(!look().to_string().contains("defs#image"));
        allow_photos(root);
        share(shown("Quinn by the sign"));
        let (mut sent, alt) = written();
        assert_eq!(alt, "Quinn by the sign");

        // What the owner can look at before sending is what was sent.
        let mut looked = look();
        assert!(server.take_writes().is_empty());
        for one in [&mut sent, &mut looked] {
            one.as_object_mut().unwrap().remove("updatedAt").unwrap();
            let image = one["moments"][0]["media"][0].as_object_mut().unwrap();
            image.remove("blob");
            image.remove("aspectRatio");
        }
        assert_eq!(looked, sent);

        // The journal writes another one: it isn't sent until it has been shown.
        describe("Alex by the sign");
        sync_all_with(root, &session);
        assert_eq!(written().1, Value::Null);
        sync_all_with(root, &session);
        assert!(server.take_writes().is_empty());
        share(shown("Alex by the sign"));
        assert_eq!(written().1, "Alex by the sign");

        // One rewritten while the sheet was open is refused, not dropped unsaid.
        describe("Robin by the sign");
        let refused = put_with(
            root,
            address.clone(),
            &link.id,
            shown("Alex by the sign"),
            deliver_for(&session),
        );
        assert_eq!(refused.unwrap_err().0, 409);
        assert!(server.take_writes().is_empty());

        // A page that says nothing of what it showed sends the photo alone.
        share(full(Mask::default(), None));
        assert_eq!(written().1, Value::Null);

        // A share from before descriptions were shown.
        share(shown("Robin by the sign"));
        assert_eq!(written().1, "Robin by the sign");
        let path = root.join("social/sent/experience-shares.json");
        let mut saved: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let approved = saved[0]["approved"].as_object_mut().unwrap();
        assert!(approved.remove("photos").is_some());
        std::fs::write(&path, saved.to_string()).unwrap();
        sync_all_with(root, &session);
        assert_eq!(written().1, Value::Null);
    }

    #[test]
    fn a_live_experience_keeps_its_key_after_a_lost_reply_and_its_words_through_speaker_changes() {
        let (dir, link, _, act, _, _) = setup_journal();
        let root = dir.path();
        let server = MockSpaceServer::new();
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: &server,
            did: "did:plc:owner",
            pds: "https://owner.test",
            access_token: "t",
            dpop_key: &key,
            now_unix: 100,
            nonce: Default::default(),
        };
        let initial = upsert_detected_experience(
            root,
            "personal",
            "20261120",
            None,
            "Quinn spoke",
            None,
            vec![act],
            "2026-11-20T09:00:00",
            "2026-11-20T09:30:00",
            "2026-11-20T10:00:00Z",
        )
        .unwrap()
        .unwrap();
        let address = Address {
            facet: "personal".into(),
            anchor_day: "20261120".into(),
            exp_id: initial.id.clone(),
        };
        update_experience_direct(
            root,
            "personal",
            "20261120",
            &initial.id,
            ExperienceDirectPatch {
                summary: Some("My note".into()),
                ..Default::default()
            },
            "owner:update",
            "2026-11-20T10:02:00Z",
        )
        .unwrap();
        server
            .lose_put_reply
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let first = put_with(
            root,
            address,
            &link.id,
            full(Mask::default(), None),
            deliver_for(&session),
        );
        assert!(first.is_err());
        assert!(list(root).unwrap()[0].put_pending);
        assert_eq!(server.take_writes().len(), 1);
        let first_key = list(root).unwrap()[0].rkey.clone();
        let dir = root.join("chronicle/20261120/watch/090000_1800/talents");
        std::fs::create_dir_all(&dir).unwrap();
        let labels = |body: Value| {
            std::fs::write(dir.join("speaker_labels.json"), body.to_string()).unwrap();
        };
        let matched = json!({"sentence_id":1,"speaker":"quinn","confidence":"high","method":"acoustic","attribution_policy":2});
        labels(json!({"attribution_policy":2,"labels":[matched.clone()]}));
        sync_all_with(root, &session);
        let writes = server.take_writes();
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].1["title"], "Quinn spoke");
        assert_eq!(writes[0].1["summary"], "My note");
        assert_eq!(list(root).unwrap()[0].rkey, first_key);
        assert!(!list(root).unwrap()[0].put_pending);
        // The words are shown as stored whatever the speaker labels now say:
        // a speaker change regenerates them, it never withdraws them.
        for (change, write) in [
            (
                "a suggestion",
                Box::new(|| {
                    labels(
                        json!({"attribution_policy":2,"labels":[matched.clone(),{"sentence_id":2,"speaker":null,"candidate":"ada","confidence":"medium","method":"acoustic","attribution_policy":2}]}),
                    )
                }) as Box<dyn Fn()>,
            ),
            (
                "a metadata rewrite",
                Box::new(|| {
                    labels(
                        json!({"labels":[matched.clone()],"attribution_policy":2,"generated_at":"2026-11-21T00:00:00Z"}),
                    )
                }),
            ),
            (
                "an owner answer",
                Box::new(|| {
                    std::fs::write(
                        dir.join("owner_line_labels.json"),
                        json!({"version":1,"entries":[{"source":"audio","sentence_id":1,"start":"00:00:01","text_sha256":"0","speaker":"quinn","set_at":"2026-11-21T00:00:00Z"}]}).to_string(),
                    )
                    .unwrap();
                }),
            ),
            (
                "line 1 demoted",
                Box::new(|| {
                    labels(
                        json!({"attribution_policy":2,"labels":[{"sentence_id":1,"speaker":null,"candidate":"quinn","confidence":"medium","method":"acoustic","attribution_policy":2}]}),
                    )
                }),
            ),
        ] {
            write();
            sync_all_with(root, &session);
            assert!(server.take_writes().is_empty(), "{change}");
            assert!(server.take_deletes().is_empty(), "{change}");
            assert_eq!(list(root).unwrap()[0].rkey, first_key, "{change}");
        }
    }

    #[test]
    fn ordinary_owner_edit_and_owner_recompose_flow_live_without_pending_review() {
        let (dir, link_a, _link_b, a1, a2, _a3) = setup_journal();
        let root = dir.path();
        let server = MockSpaceServer::new();
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: &server,
            did: "did:plc:owner",
            pds: "https://owner.test",
            access_token: "tok",
            dpop_key: &key,
            now_unix: 100,
            nonce: Default::default(),
        };

        let initial = upsert_detected_experience(
            root,
            "personal",
            "20261120",
            None,
            "Morning coffee",
            None,
            vec![a1.clone()],
            "2026-11-20T09:00:00",
            "2026-11-20T09:30:00",
            "2026-11-20T10:00:00Z",
        )
        .unwrap()
        .unwrap();
        let addr = Address {
            facet: "personal".into(),
            anchor_day: "20261120".into(),
            exp_id: initial.id.clone(),
        };
        put_with(
            root,
            addr.clone(),
            &link_a.id,
            full(Mask::default(), None),
            deliver_for(&session),
        )
        .unwrap();
        assert_eq!(server.take_writes().len(), 1);

        // Owner directly edits summary -> flows live immediately.
        update_experience_direct(
            root,
            "personal",
            "20261120",
            &initial.id,
            ExperienceDirectPatch {
                summary: Some("Owner-written summary.".into()),
                ..Default::default()
            },
            "owner",
            "2026-11-20T10:10:00Z",
        )
        .unwrap();
        sync_all_with(root, &session);
        let writes = server.take_writes();
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].1["summary"], "Owner-written summary.");

        // Owner adds a2 themselves + owner-triggered recompose -> flows live without pending.
        mutate_experience_activities(
            root,
            "personal",
            "20261120",
            &initial.id,
            ExperienceActivitiesMutation {
                add: vec![a2.clone()],
                remove: vec![],
                note: None,
            },
            "owner",
            "2026-11-20T11:30:00Z",
        )
        .unwrap();
        apply_composed_experience(
            root,
            &solstone_core_facets::get_experience(root, "personal", "20261120", &initial.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: "Morning coffee and appointment".into(),
                summary: "Ignored because owner holds summary".into(),
                locations: vec!["Cafe".into()],
                entity_refs: vec![],
                moments: vec![ExperienceMoment {
                    id: "m1".into(),
                    started_at: "2026-11-20T11:00:00".into(),
                    ended_at: "2026-11-20T11:30:00".into(),
                    summary: "Owner-added visit.".into(),
                    activity_refs: vec![a2.clone()],
                    segment_refs: vec![],
                    media_refs: vec![],
                }],
                started_at: None,
                ended_at: None,
            },
            "2026-11-20T11:31:00Z",
        )
        .unwrap()
        .unwrap();
        let h_now = hydrate(root, &addr).unwrap().unwrap();
        let share = list(root).unwrap().remove(0);
        assert!(share.view_with(Some(&h_now))["pending"].is_null());
        sync_all_with(root, &session);
        let writes = server.take_writes();
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].1["title"], "Morning coffee and appointment");
        assert_eq!(writes[0].1["activities"].as_array().unwrap().len(), 2);
    }
}
