// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable choices are saved before writing to a host. A network failure
//! leaves the same operation eligible to retry at the same record key.

use crate::{
    EXPERIENCE_COLLECTION,
    experience::{ApprovedWords, Mask, ShownHeading, project},
    links::{self, Error, Link},
    photo::Uploads,
    review::{self, Reviewed},
    space::{Session, delete_record, put_record},
    store,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_facets::{
    ActivityRef, HydratedExperience, HydratedMedia, ShareDetailPolicy, get_experience,
    hydrate_experience, merge_survivors,
};
use solstone_core_system::owner_ask::{self, OwnerAsk};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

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
    // Advances on each owner save, independently of sync and delivery.
    #[serde(default)]
    generation: u64,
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
    /// Made while the journal was still writing the experience, so what it goes on
    /// to write waits for the owner, even when they leave nothing out.
    #[serde(default)]
    unfinished: bool,
    /// One of the activities was hidden at a sync since the owner last looked, so a
    /// heading written meanwhile waits, even once that activity is shown or deleted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hid_one: bool,
    /// Whether an older journal sent something here the owner hadn't seen. `None`
    /// when it was saved by one, and that is still to be worked out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unseen: Option<bool>,
    /// The activities the share sheet had no row for when the owner last looked:
    /// hidden, or not found. Each waits for them once it can be read. `None` when an
    /// older journal saved it, and that is still to be worked out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    unlisted: Option<BTreeSet<ActivityRef>>,
    /// The experience's revision before one of those could be read, once a sync found
    /// one that could. What the journal writes after it waits, whatever becomes of that
    /// activity, until the owner looks again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    came_back: Option<u64>,
    /// The experience's revision at the last sync, or at the look if that was later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    synced_revision: Option<u64>,
}

/// What the owner chose in the share sheet.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Selection {
    /// The share the sheet showed, or "new" for a deliberate first share.
    #[serde(default)]
    pub share_version: Option<String>,
    pub tier: String,
    pub mask: Mask,
    /// Names the sheet showed and kept, keyed by local identity.
    #[serde(default)]
    pub names: BTreeMap<String, (String, String, bool)>,
    /// The description the sheet showed with each photo that goes, by media ref.
    #[serde(default)]
    pub photo_text: BTreeMap<String, String>,
    /// Each heading the sheet showed as one that goes. One it doesn't list waits
    /// when the share leaves something out.
    #[serde(default)]
    pub headings: Vec<ShownHeading>,
    /// Activities available to review in the sheet. An empty list is evidence too.
    pub listed: Option<BTreeSet<ActivityRef>>,
    #[serde(default)]
    pub reviewed_revision: Option<u64>,
}

static NONE: BTreeSet<ActivityRef> = BTreeSet::new();

impl Share {
    fn version(&self) -> String {
        format!("{}:{}:{}", self.rkey, self.generation, self.remove)
    }

    fn reviewed(&self) -> Reviewed<'_> {
        Reviewed {
            tier: &self.tier,
            mask: &self.mask,
            revision: self.reviewed_revision,
            unfinished: self.unfinished,
            hid_one: self.hid_one,
            unseen: self.unseen,
            unlisted: self.unlisted.as_ref().unwrap_or(&NONE),
            came_back: self.came_back,
            synced: self.synced_revision,
            approved: &self.approved,
        }
    }

    /// What each sync finds and has to remember until the owner looks again.
    fn remember(&mut self, root: &Path, h: Option<&HydratedExperience>) {
        if let Some(h) = h {
            self.unseen = Some(self.reviewed().sent_unseen(&h.experience));
            self.hid_one |= review::hides_one(h);
            self.work_out_unlisted(root, h);
            self.came_back = self.reviewed().came_back_after(h);
            self.synced_revision = Some(h.experience.revision);
        }
    }

    fn work_out_unlisted(&mut self, root: &Path, h: &HydratedExperience) {
        if self.unlisted.is_none() {
            self.unlisted = review::unlisted_before(root, h, &self.approved);
        }
    }

    pub fn view_with(&self, root: &Path, hydrated: Option<&HydratedExperience>) -> Value {
        // A share saved before row evidence was stored may be opened before its first sync.
        let before = hydrated
            .filter(|_| self.unlisted.is_none())
            .and_then(|h| review::unlisted_before(root, h, &self.approved));
        let mut review = self.reviewed();
        if let Some(ref rows) = before {
            review.unlisted = rows;
        }
        let pending = hydrated.and_then(|h| review.split(root, h).1);
        let unfound: Vec<_> = hydrated
            .into_iter()
            .flat_map(|h| &h.hydrated.activities)
            .filter(|a| a.missing || a.hidden)
            .map(|a| &a.ref_item)
            .filter(|item| {
                crate::experience::has_activity(review.unlisted, item, &self.address.facet)
                    && !crate::experience::has_activity(
                        &self.mask.activities,
                        item,
                        &self.address.facet,
                    )
            })
            .collect();
        let revision = hydrated.map_or(self.reviewed_revision, |h| h.experience.revision);
        json!({
            "link_id": self.link_id,
            "share_version": self.version(),
            "removing": self.remove,
            "tier": self.tier,
            "mask": self.mask,
            "state": self.state,
            "omitted_photos": self.omitted_photos,
            "left_out": self.mask.left_out(),
            "updated_at": self.updated_at,
            "pending": pending,
            "unfound": unfound,
            "revision": revision,
        })
    }

    /// Whether what the journal is writing goes out as soon as it's written, so
    /// that sending can wait for it.
    fn takes_the_next(&self, h: Option<&HydratedExperience>) -> bool {
        h.is_none_or(|h| !self.reviewed().holds_the_next(h))
    }

    /// Whether it goes only once the journal has written what the owner set off, so the
    /// other person gets it whole. What was deleted doesn't stay there meanwhile.
    fn waits_to_go(&self, root: &Path, h: Option<&HydratedExperience>) -> Result<bool, Error> {
        let wait_for = |ask: &OwnerAsk| owner_started(ask) && !ask.from_trash();
        Ok(!is_cut(h) && self.takes_the_next(h) && composing(root, &self.address, wait_for)?)
    }

    /// Whether "updating" is what to say of it while the journal is writing. What a delete
    /// takes out doesn't wait for that, so when it didn't get through, that is said.
    fn says_updating(&self, h: Option<&HydratedExperience>) -> bool {
        let unsent = matches!(self.state.as_str(), "waiting" | "signin");
        !self.remove && self.takes_the_next(h) && !(unsent && is_cut(h))
    }

    pub fn is_live_sent(&self) -> bool {
        !self.remove && self.digest.is_some()
    }
}

/// Whether something it was made from was deleted since it was last written.
fn is_cut(h: Option<&HydratedExperience>) -> bool {
    h.is_some_and(|h| h.experience.cut_revision.is_some())
}

pub fn list(root: &Path) -> Result<Vec<Share>, Error> {
    let path = root.join("social/sent/experience-shares.json");
    let mut all: Vec<Share> = store::read(&path)?.unwrap_or_default();
    for share in &mut all {
        share.mask.people = merge_survivors(root, &share.mask.people);
    }
    Ok(all)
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
    let composing = signed && composing(root, address, owner_started)?;
    Ok(selected
        .into_iter()
        .map(|s| {
            let mut row = s.view_with(root, hydrated.as_ref());
            if !signed {
                row["state"] = "signin".into();
            } else if composing && s.says_updating(hydrated.as_ref()) {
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

fn owner_started(ask: &OwnerAsk) -> bool {
    ask.cause.as_deref() != Some(owner_ask::DETECT_CAUSE)
}

/// Whether the journal still has this experience to write, for an ask that `counts`.
fn composing(
    root: &Path,
    address: &Address,
    counts: impl Fn(&OwnerAsk) -> bool,
) -> Result<bool, Error> {
    let asks = owner_ask::read(root).map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.check.experience.being.updated",
        )
    })?;
    Ok(asks.values().any(|ask| {
        counts(ask)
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
        && !crate::cli::groups_grant(root, &link.account)?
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
    // Asked before it's read: one that finishes in between is still news.
    let composing = composing(root, &address, |_| true)?;
    let h = shareable(root, &address)?;
    let mut all = list(root)?;
    let (idx, is_new) = stage(root, &mut all, &h, address, id, choice, composing)?;
    save(root, &all)?;
    if let Err(err) = deliver(root, link, &mut all[idx]) {
        if is_new && all[idx].digest.is_none() && !all[idx].put_pending {
            all.remove(idx);
            let _ = save(root, &all);
        }
        return Err(err);
    }
    save(root, &all)?;
    Ok(all[idx].view_with(root, Some(&h)))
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
/// and whether it is new. `composing` says the journal was writing the
/// experience when `h` was read. Nothing is saved.
fn stage(
    root: &Path,
    all: &mut Vec<Share>,
    h: &HydratedExperience,
    address: Address,
    id: &str,
    choice: Selection,
    composing: bool,
) -> Result<(usize, bool), Error> {
    let existing_pos = all
        .iter()
        .position(|s| s.link_id == id && s.address == address);
    // A preview without a recipient has no share to compare. For a save,
    // the links lock covers this check, the write and delivery together.
    if !id.is_empty() {
        let seen = choice.share_version.as_deref().ok_or(Error(
            428,
            "journal.window.facets.experiences.error.share.updated.page",
        ))?;
        let current = existing_pos.map(|i| all[i].version());
        if existing_pos.is_some_and(|i| all[i].remove)
            || seen != current.as_deref().unwrap_or("new")
        {
            return Err(Error(
                412,
                "journal.window.facets.experiences.error.share.changed.review",
            ));
        }
    }
    let listed = choice.listed.as_ref().ok_or(Error(
        428,
        "journal.window.facets.experiences.error.share.updated.page",
    ))?;
    let policy = ShareDetailPolicy::parse_tier(&choice.tier).ok_or(Error(
        400,
        "journal.window.facets.experiences.error.choose.much.experience.share",
    ))?;
    let Selection {
        mask,
        names,
        photo_text,
        headings,
        reviewed_revision,
        ..
    } = choice;
    // The words beside a photo, or a heading, can be rewritten while the sheet is open.
    let primary = &h.experience.primary_facet;
    let rewritten = h.hydrated.media.iter().any(|media| {
        photo_text
            .get(&media.media_ref)
            .is_some_and(|shown| *shown != media.caption)
    });
    let retitled = h.hydrated.activities.iter().any(|a| {
        let mut shown = headings.iter();
        shown.any(|shown| shown.is(a, primary) && shown.title != a.title)
    });
    let renamed = names.iter().any(|(id, (kind, name, sourced))| {
        !h.hydrated.people.iter().chain(&h.hydrated.about).any(|p| {
            p.entity_id == *id
                && p.entity_type == *kind
                && p.name == *name
                && h.hydrated.name_sources.contains_key(id) == *sourced
                && p.name != *id
                && crate::experience::supported(h, &mask, id)
        })
    });
    if renamed
        || rewritten
        || retitled
        || reviewed_revision.is_some_and(|rev| rev > h.experience.revision)
    {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again",
        ));
    }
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
                generation: 0,
                approved: ApprovedWords::default(),
                created_at: now.to_string(),
                updated_at: now.to_string(),
                state: "updating".into(),
                digest: None,
                put_pending: false,
                remove: false,
                omitted_photos: 0,
                reviewed_revision: 0,
                unfinished: false,
                hid_one: false,
                unseen: Some(false),
                unlisted: Some(BTreeSet::new()),
                came_back: None,
                synced_revision: None,
            });
            (all.len() - 1, true)
        }
    };
    let s = &mut all[idx];
    s.generation += 1;
    s.work_out_unlisted(root, h);
    let current = h.experience.revision;
    let mut looked = true;
    if is_new {
        s.reviewed_revision = reviewed_revision.unwrap_or(current);
        s.unfinished = composing || s.reviewed_revision < current;
    } else {
        // What the owner chose is about the revision they were shown: anything
        // later waits again, even if another window has looked at it since.
        if let Some(rev) = reviewed_revision {
            s.reviewed_revision = rev;
        } else if s.reviewed().split(root, h).1.is_none() {
            s.reviewed_revision = current;
        } else {
            looked = false;
        }
        s.unfinished &= composing || s.reviewed_revision < current;
    }
    if s.reviewed_revision == current {
        s.unseen = Some(false);
        s.hid_one = false;
    }
    let mut unlisted = review::unlisted(h, listed);
    if looked && s.reviewed_revision == current {
        s.came_back = None;
        s.synced_revision = Some(current);
    } else {
        unlisted.extend(s.unlisted.take().into_iter().flatten());
    }
    s.unlisted = Some(unlisted);
    s.tier = policy.tier_token().into();
    s.mask = mask;
    // The last visible row on the sheet can disappear just as another
    // returns. Saving an empty review would withdraw the previous share.
    let (ready, _) = s.reviewed().split(root, h);
    if !ready
        .hydrated
        .activities
        .iter()
        .any(|a| !a.hidden && !a.missing)
    {
        return Err(Error(
            412,
            "journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again",
        ));
    }
    s.approved = ApprovedWords::selected(&s.mask, &ready)
        .with_names(names)
        .with_photo_text(&photo_text, h)
        .with_headings(&headings, h);
    s.state = "updating".into();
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
    let composing = composing(root, &address, |_| true)?;
    let h = shareable(root, &address)?;
    let photos_go = links::list(root)?
        .iter()
        .find(|link| Some(link.id.as_str()) == id)
        .map_or(Ok(true), |link| {
            crate::cli::photo_grant(root, &link.account)
        })?;
    let mut all = list(root)?;
    let (idx, _) = stage(
        root,
        &mut all,
        &h,
        address,
        id.unwrap_or_default(),
        choice,
        composing,
    )?;
    let s = &mut all[idx];
    let (h, _) = s.reviewed().split(root, &h);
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
    push_with(root, link, s, |s, h, hide| {
        links::network(root, |_, session| {
            push_with_session(root, session, link, s, h, hide)
        })
    })
}

/// [`push`], with how it is sent left open.
fn push_with(
    root: &Path,
    link: &Link,
    s: &mut Share,
    send: impl FnOnce(&mut Share, Option<&HydratedExperience>, bool) -> Result<(), Error>,
) -> Result<(), Error> {
    let h = hydrate(root, &s.address)?;
    s.remember(root, h.as_ref());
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
    if !hide && s.waits_to_go(root, h.as_ref())? {
        s.state = "updating".into();
        return Ok(());
    }
    s.state = match send(s, h.as_ref(), hide) {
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
    let (effective, _) = s.reviewed().split(root, h);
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
    write_live(root, session, link, s, &effective)?;
    if s.reviewed().sends_all_headings(h) {
        s.approved.headings_sent(&effective);
    }
    Ok(())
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
        } else if links
            .iter()
            .any(|l| l.id == all[i].link_id && l.access_lost)
            && !all[i].remove
            && all[i].digest.is_some()
            && all[i].state != "waiting"
            && is_cut(hydrate(root, &all[i].address).ok().flatten().as_ref())
        {
            // What was deleted can't be taken out of a copy it can't reach.
            all[i].state = "waiting".into();
            save(root, &all)?;
        }
    }
    first_error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    mod facet_merges;
    mod joined_activities;
    mod leave_outs;

    use super::*;
    use solstone_core_facets::{
        ActivityRef, ComposedExperienceUpdate, ExperienceActivitiesMutation, ExperienceDirectPatch,
        ExperienceMoment, append_activity_record, apply_composed_experience, create_facet,
        mutate_experience_activities, set_experience_hidden, update_experience_direct,
        upsert_detected_experience,
    };
    use solstone_core_oauth::{
        atproto::DpopKeyPair,
        ssrf::{HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError},
    };
    use std::{collections::BTreeSet, sync::Mutex};

    struct MockSpaceServer {
        lose_put_reply: std::sync::atomic::AtomicBool,
        lose_delete_reply: std::sync::atomic::AtomicBool,
        writes: Mutex<Vec<(String, Value)>>,
        deletes: Mutex<Vec<String>>,
    }

    impl MockSpaceServer {
        fn new() -> Self {
            Self {
                lose_put_reply: Default::default(),
                lose_delete_reply: Default::default(),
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
                if self
                    .lose_delete_reply
                    .load(std::sync::atomic::Ordering::Relaxed)
                {
                    if self.deletes.lock().unwrap().len() == 1 {
                        return Err(SsrfFetchError::Connect);
                    }
                    return Ok(HttpResponse {
                        status: 400,
                        headers: Vec::new(),
                        body: br#"{"error":"RecordNotFound"}"#.to_vec(),
                    });
                }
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

    /// Every activity's heading as it is now, as the sheet would show it.
    fn headings_now(root: &Path, addr: &Address) -> Vec<ShownHeading> {
        let h = hydrate(root, addr).unwrap().unwrap();
        let activities = h.hydrated.activities.into_iter();
        activities
            .map(|a| ShownHeading {
                activity: a.ref_item,
                title: a.title,
            })
            .collect()
    }

    fn current(root: &Path, address: &Address, id: &str, mut choice: Selection) -> Selection {
        let share = list(root)
            .unwrap()
            .into_iter()
            .find(|s| &s.address == address && s.link_id == id);
        choice.listed.get_or_insert_with(|| {
            hydrate(root, address)
                .unwrap()
                .unwrap()
                .hydrated
                .activities
                .into_iter()
                .filter(|a| !a.hidden && !a.missing)
                .map(|a| a.ref_item)
                .collect()
        });
        choice.share_version = Some(share.map_or_else(|| "new".into(), |s| s.version()));
        choice
    }

    fn full(mask: Mask, reviewed_revision: Option<u64>) -> Selection {
        Selection {
            share_version: Some("new".into()),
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
            push_with(root, link, share, |s, h, hide| {
                push_with_session(root, session, link, s, h, hide)
            })
            .unwrap();
            let state = share.state.as_str();
            assert!(matches!(state, "up_to_date" | "updating"), "{state}");
        }
        all.retain(|share| !(share.remove && share.state == "up_to_date"));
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
            current(root, &addr, &link_a.id, full(Mask::default(), None)),
            deliver_for(&session),
        )
        .unwrap();
        let view_b = put_with(
            root,
            addr.clone(),
            &link_b.id,
            current(root, &addr, &link_b.id, full(Mask::default(), None)),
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
            let v = share.view_with(root, Some(&h_now));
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
            current(root, &addr, &link_a.id, full(Mask::default(), None)),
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
            current(
                root,
                &addr,
                &link_a.id,
                full(stale_mask.clone(), Some(rev_after_a2)),
            ),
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
        let pharmacy = &after_a3.moments[2];
        assert_eq!(
            reviewed_a_stale["pending"]["moments"][0]["id"],
            pharmacy.id.as_str()
        );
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
        let view_b_pending = share_b.view_with(root, Some(&h_latest));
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
        final_mask.moments.insert(pharmacy.id.clone());
        let reviewed_a_final = put_with(
            root,
            addr.clone(),
            &link_a.id,
            Selection {
                headings: headings_now(root, &addr),
                ..current(
                    root,
                    &addr,
                    &link_a.id,
                    full(final_mask, Some(rev_after_a3)),
                )
            },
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
        assert!(crate::cli::photo_grant(root, "did:plc:owner").unwrap());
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
            ..current(root, &address, &link.id, full(Mask::default(), None))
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
        let marker = root.join(".test-locked-keyring");
        std::fs::write(&marker, b"").unwrap();
        let account = crate::cli::DashboardAccount::new(root.to_owned());
        assert_eq!(account.status().unwrap_err().0, 503);
        assert_eq!(
            record(
                root,
                address.clone(),
                Some(&link.id),
                shown("Quinn by the sign")
            )
            .unwrap_err()
            .0,
            503
        );
        assert_eq!(
            crate::cli::groups_grant(root, &link.account).unwrap_err().0,
            503
        );
        std::fs::remove_file(marker).unwrap();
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
        share(current(
            root,
            &address,
            &link.id,
            full(Mask::default(), None),
        ));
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
            address.clone(),
            &link.id,
            current(root, &address, &link.id, full(Mask::default(), None)),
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
        // Written once before it is shared, so what follows is a rewrite.
        let first = ComposedExperienceUpdate {
            title: "Morning coffee".into(),
            summary: "Coffee at the cafe.".into(),
            locations: vec![],
            entity_refs: vec![],
            moments: vec![],
            started_at: None,
            ended_at: None,
        };
        apply_composed_experience(root, &initial, first, "2026-11-20T10:01:00Z")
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
            current(root, &addr, &link_a.id, full(Mask::default(), None)),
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
        assert!(share.view_with(root, Some(&h_now))["pending"].is_null());
        sync_all_with(root, &session);
        let writes = server.take_writes();
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].1["title"], "Morning coffee and appointment");
        assert_eq!(writes[0].1["activities"].as_array().unwrap().len(), 2);
    }
}
