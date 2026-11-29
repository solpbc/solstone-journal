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
    HydratedExperience, ShareDetailPolicy, get_experience, hydrate_experience,
};
use solstone_core_system::owner_ask;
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
    remove: bool,
    #[serde(default)]
    omitted_photos: usize,
}

impl Share {
    pub fn view(&self) -> Value {
        json!({"link_id":self.link_id,"tier":self.tier,"mask":self.mask,"state":self.state,
        "omitted_photos":self.omitted_photos,"left_out":self.mask.left_out(),"updated_at":self.updated_at})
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
    let signed = crate::cli::DashboardAccount::new(root.to_owned()).status()?["signed_in"] == true;
    let composing = signed && pending(root, address)?;
    Ok(selected
        .into_iter()
        .map(|s| {
            let mut row = s.view();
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

fn pending(root: &Path, address: &Address) -> Result<bool, Error> {
    let asks = owner_ask::read(root).map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.check.experience.being.updated",
        )
    })?;
    Ok(asks.values().any(|ask| {
        ask.experiences.iter().any(|e| {
            e.facet == address.facet
                && e.anchor_day == address.anchor_day
                && e.experience_id == address.exp_id
        })
    }))
}

pub fn put(
    root: &Path,
    address: Address,
    id: &str,
    tier: &str,
    mask: Mask,
) -> Result<Value, Error> {
    let policy = ShareDetailPolicy::parse_tier(tier).ok_or(Error(
        400,
        "journal.window.facets.experiences.error.choose.much.experience.share",
    ))?;
    let _guard = links::lock(root)?;
    let links = links::list(root)?;
    let link = links::find(&links, id)?;
    if link.role == "reader" || link.access_lost {
        return Err(Error(
            403,
            "journal.window.facets.experiences.error.link.sharing.access",
        ));
    }
    let h = hydrate(root, &address)?.ok_or(Error(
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
    if !mask.validate(&h) {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.item.experience.changed.open.share.sheet.again",
        ));
    }
    let approved = ApprovedWords::selected(&mask, &h);
    let mut all = list(root)?;
    let now = Timestamp::now();
    let (idx, is_new) = match all
        .iter()
        .position(|s| s.link_id == id && s.address == address)
    {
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
                remove: false,
                omitted_photos: 0,
            });
            (all.len() - 1, true)
        }
    };
    let s = &mut all[idx];
    s.tier = policy.tier_token().into();
    s.mask = mask;
    s.approved = approved;
    s.state = "updating".into();
    s.remove = false;
    save(root, &all)?;
    if let Err(err) = push(root, link, &mut all[idx]) {
        if is_new && all[idx].digest.is_none() {
            all.remove(idx);
            let _ = save(root, &all);
        }
        return Err(err);
    }
    save(root, &all)?;
    Ok(all[idx].view())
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
    if hide && !s.remove && s.digest.is_none() && s.state == "up_to_date" {
        return Ok(());
    }
    if !hide && pending(root, &s.address)? {
        s.state = "updating".into();
        return Ok(());
    }
    let result = links::network(root, |_, session| {
        if session.did != link.account {
            return Err(Error(
                401,
                "journal.window.facets.experiences.error.sign.account.you.used.link",
            ));
        }
        if hide {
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
            return Ok(());
        }
        write_live(
            root,
            session,
            link,
            s,
            h.as_ref().ok_or(Error(
                404,
                "journal.window.facets.experiences.error.find.experience",
            ))?,
        )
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

fn write_live(
    root: &Path,
    session: &Session<'_>,
    link: &Link,
    s: &mut Share,
    h: &HydratedExperience,
) -> Result<(), Error> {
    s.approved.reconcile(&mut s.mask, h);
    let now = Timestamp::now();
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
    let mut uploads = Uploads::load(root, &link.space, &s.rkey, session.did, session.pds)?;
    let mut omitted = std::collections::BTreeSet::new();
    let Some(mut record) =
        project::<ProjectError>(root, h, tier, &s.mask, created, created, |media| {
            let image = uploads.photo(root, session, media)?;
            if image.is_none() {
                omitted.insert(media.media_ref.clone());
            }
            Ok(image)
        })
        .map_err(|err| err.0)?
    else {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.experience.changed.being.shared",
        ));
    };
    let digest = crate::record::hex(&Sha256::digest(record.to_string().as_bytes()));
    s.omitted_photos = omitted.len();
    if s.digest.as_ref() == Some(&digest) {
        return Ok(());
    }
    record["updatedAt"] = now.to_string().into();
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
                    first_error.get_or_insert(err);
                }
            }
        }
    }
    first_error.map_or(Ok(()), Err)
}
