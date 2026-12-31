// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A linked space and its local writer. Persist intended creations before the
//! first network call so a retry can finish the same space.

use crate::{
    ABOUT_COLLECTION, EXPERIENCE_SPACE_TYPE,
    cli::{Net, dashboard_signed},
    space::{Session, SpaceError, put_record},
    store,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;
use solstone_core_journal_io::{FileLock, LockOptions, hold_lock};
use solstone_core_oauth::atproto_client::{AtprotoClientError, XrpcBody, resolve_identity};
use std::{collections::BTreeSet, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Member {
    pub did: String,
    pub name: String,
    pub handle: String,
    pub can_share: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Link {
    pub id: String,
    pub account: String,
    pub space: String,
    pub kind: String,
    pub name: String,
    pub handle: Option<String>,
    pub role: String,
    pub members: Vec<Member>,
    pub invited_at: Option<String>,
    pub pending: bool,
    #[serde(default)]
    pub moderation: crate::received::Moderation,
    #[serde(default)]
    pub policy_kind: String,
    #[serde(default)]
    pub audience_unverified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_lookup_after: Option<String>,
    #[serde(default)]
    pub access_lost: bool,
    #[serde(default)]
    pub suspended_writers: BTreeSet<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Error(pub u16, pub &'static str);

impl From<store::StoreError> for Error {
    fn from(_: store::StoreError) -> Self {
        Self(
            500,
            "journal.window.facets.experiences.error.read.or.save.sharing.settings",
        )
    }
}
impl From<SpaceError> for Error {
    fn from(err: SpaceError) -> Self {
        match err {
            SpaceError::Rejected { status: 401, .. }
            | SpaceError::DelegationRejected { status: 401, .. } => Self(
                401,
                "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
            ),
            _ => Self(
                502,
                "journal.window.facets.experiences.error.confirm.change.account.host",
            ),
        }
    }
}

pub(crate) fn lock(root: &Path) -> Result<FileLock, Error> {
    let dir = root.join("social");
    std::fs::create_dir_all(&dir).map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.open.sharing.settings",
        )
    })?;
    hold_lock(
        solstone_core_facets::experience_shares_lock(root),
        LockOptions::default(),
    )
    .map_err(|_| {
        Error(
            409,
            "journal.window.facets.experiences.error.another.sharing.change.still.progress",
        )
    })
}

pub(crate) const MAX_LINK_BYTES: usize = 2 * 1024 * 1024;
const MAX_LINKS_SAVE_BYTES: usize = 12 * 1024 * 1024;

pub fn list(root: &Path) -> Result<Vec<Link>, Error> {
    Ok(store::read(&root.join("social/links.json"))?.unwrap_or_default())
}
pub(crate) fn save(root: &Path, links: &[Link]) -> Result<(), Error> {
    let encoded = serde_json::to_vec(&links).map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.read.or.save.sharing.settings",
        )
    })?;
    if encoded.len() > MAX_LINKS_SAVE_BYTES {
        return Err(Error(
            413,
            "journal.window.facets.experiences.error.read.or.save.sharing.settings",
        ));
    }
    Ok(store::write_compact(
        &root.join("social/links.json"),
        &links,
    )?)
}

pub(crate) fn network<T>(
    root: &Path,
    action: impl FnOnce(&Net, &Session<'_>) -> Result<T, Error>,
) -> Result<T, Error> {
    let net = Net::from_env().map_err(|_| {
        Error(
            500,
            "journal.window.facets.experiences.error.open.connection",
        )
    })?;
    let signed = dashboard_signed(&net, root)?;
    action(&net, &signed.session(&net))
}

fn resolve_members(
    net: &Net,
    owner: &str,
    handles: &[String],
    write: bool,
) -> Result<Vec<Member>, Error> {
    if handles.is_empty() || handles.len() > 100 {
        return Err(Error(
            400,
            "journal.window.facets.experiences.error.choose.between.one.people",
        ));
    }
    let mut members = Vec::new();
    let mut seen = BTreeSet::new();
    for h in handles {
        let identity =
            resolve_identity(net.http.as_ref(), net.dns.as_ref(), h, &net.plc).map_err(|err| {
                match err {
                    AtprotoClientError::HandleNotResolved
                    | AtprotoClientError::InvalidIdentifier => {
                        Error(404, "journal.window.facets.experiences.error.find.account")
                    }
                    _ => Error(
                        502,
                        "journal.window.facets.experiences.error.verify.account",
                    ),
                }
            })?;
        if identity.did == owner {
            return Err(Error(
                400,
                "journal.window.facets.experiences.error.choose.someone.other.than.own.account",
            ));
        }
        if seen.insert(identity.did.clone()) {
            let handle = identity.handle.unwrap_or_else(|| identity.did.clone());
            members.push(Member {
                did: identity.did,
                name: handle.clone(),
                handle,
                can_share: write,
            });
        }
    }
    Ok(members)
}

fn put_members(session: &Session<'_>, space: &str, members: &[Member]) -> Result<(), SpaceError> {
    let rows: Vec<_> = members
        .iter()
        .map(|m| json!({"did":m.did,"read":true,"write":m.can_share}))
        .collect();
    session.call(
        "com.atproto.memberspace.putMembers",
        XrpcBody::Procedure(&json!({"space":space,"members":rows})),
    )?;
    Ok(())
}

/// Keep the existing policy type, app restrictions and unknown fields. Publishing
/// the policy and member list lets a joining journal verify its audience.
fn publish_audience(session: &Session<'_>, space: &str) -> Result<(), Error> {
    let current = session.call(
        "com.atproto.space.getSpace",
        XrpcBody::Query(&[("space", space)]),
    )?;
    let mut policy = current["policy"].clone();
    if current["space"] != space
        || policy["$type"] != "com.atproto.memberspace.policy"
        || policy["publicRead"] == true
        || policy["publicWrite"] == true
    {
        return Err(Error(
            409,
            "journal.window.facets.experiences.error.space.host.different.access.settings",
        ));
    }
    if policy["publishMembers"] != true || policy["publishPolicy"] != true {
        policy["publishMembers"] = true.into();
        policy["publishPolicy"] = true.into();
        session.call(
            "com.atproto.space.updateSpace",
            XrpcBody::Procedure(&json!({"space":space,"policy":policy})),
        )?;
    }
    Ok(())
}

fn confirm_audience(session: &Session<'_>, space: &str, expected: &[Member]) -> Result<(), Error> {
    let mut actual = std::collections::BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut cursor: Option<String> = None;
    for _ in 0..64 {
        let mut params = vec![("space", space), ("limit", "100")];
        if let Some(c) = cursor.as_deref() {
            params.push(("cursor", c));
        }
        let page = session.call(
            "com.atproto.memberspace.listMembers",
            XrpcBody::Query(&params),
        )?;
        let bad = Error(
            502,
            "journal.window.facets.experiences.error.confirm.access.space",
        );
        let rows = page["members"]
            .as_array()
            .filter(|r| r.len() <= 100)
            .ok_or(bad)?;
        for row in rows {
            let did = row["did"]
                .as_str()
                .filter(|v| solstone_core_oauth::atproto_client::is_atproto_did(v))
                .ok_or(bad)?;
            if row["read"] == true
                && actual
                    .insert(did.to_owned(), row["write"].as_bool().ok_or(bad)?)
                    .is_some()
            {
                return Err(bad);
            }
        }
        match page["cursor"].as_str() {
            Some(c) if !rows.is_empty() && c.len() <= 512 && seen.insert(c.to_owned()) => {
                cursor = Some(c.to_owned())
            }
            None if expected
                .iter()
                .all(|m| actual.get(&m.did) == Some(&m.can_share))
                && actual.len() == expected.len() =>
            {
                return Ok(());
            }
            _ => return Err(bad),
        }
    }
    Err(SpaceError::TooManyPages.into())
}

fn reserve_key(root: &Path) -> Result<String, Error> {
    // Reserving a key is irreversible even if the network response is lost.
    let path = root.join("social/retired-skeys.json");
    let mut used: BTreeSet<String> = store::read(&path)?.unwrap_or_default();
    let key = loop {
        let key = store::new_rkey(Timestamp::now());
        if used.insert(key.clone()) {
            break key;
        }
    };
    store::write(&path, &used)?;
    Ok(key)
}

pub fn create(
    root: &Path,
    group: Option<&str>,
    handles: &[String],
    share_back: bool,
) -> Result<Link, Error> {
    let group = group.map(str::trim);
    if group.is_some_and(|n| n.chars().count() > 120) {
        return Err(Error(
            400,
            "journal.window.facets.experiences.error.choose.group.name.characters.or.fewer",
        ));
    }
    if group.is_some_and(str::is_empty) || group.is_none() && handles.len() != 1 {
        return Err(Error(
            400,
            "journal.window.facets.experiences.error.choose.one.person.or.give.group.name",
        ));
    }
    network(root, |net, session| {
        create_signed(root, net, session, group, handles, share_back)
    })
}

fn create_signed(
    root: &Path,
    net: &Net,
    session: &Session<'_>,
    group: Option<&str>,
    handles: &[String],
    share_back: bool,
) -> Result<Link, Error> {
    let members = resolve_members(net, session.did, handles, group.is_some() || share_back)?;
    let _guard = lock(root)?;
    let mut links = list(root)?;
    let kind = if group.is_some() { "group" } else { "person" };
    let name = group.unwrap_or(&members[0].name);
    let found = links.iter().position(|l| {
        l.account == session.did
            && l.role == "authority"
            && !l.access_lost
            && l.kind == kind
            && if kind == "person" {
                l.members.iter().any(|m| m.did == members[0].did)
            } else {
                l.name == name
                    && l.members.iter().map(|m| &m.did).collect::<BTreeSet<_>>()
                        == members.iter().map(|m| &m.did).collect()
            }
    });
    let idx = match found {
        Some(i) if !links[i].pending => {
            let link = &mut links[i];
            if link.role == "authority" && !link.access_lost {
                publish_audience(session, &link.space)?;
                if group.is_none()
                    && link
                        .members
                        .iter()
                        .find(|m| m.did == members[0].did)
                        .is_some_and(|m| m.can_share != share_back)
                {
                    put_members(session, &link.space, &members)?;
                    link.members = members;
                }
                confirm_audience(session, &link.space, &link.members)?;
                save(root, &links)?;
            }
            return Ok(links.swap_remove(i));
        }
        Some(i) => {
            links[i].handle = group.is_none().then(|| members[0].handle.clone());
            links[i].members = members;
            save(root, &links)?;
            i
        }
        None => {
            let key = reserve_key(root)?;
            let space = format!("at:space/{}/{}/{}", session.did, EXPERIENCE_SPACE_TYPE, key);
            links.push(Link {
                id: key,
                space,
                account: session.did.into(),
                kind: kind.into(),
                name: name.into(),
                handle: group.is_none().then(|| members[0].handle.clone()),
                role: "authority".into(),
                members,
                invited_at: Some(Timestamp::now().to_string()),
                pending: true,
                moderation: Default::default(),
                policy_kind: String::new(),
                audience_unverified: false,
                member_lookup_after: None,
                access_lost: false,
                suspended_writers: BTreeSet::new(),
            });
            save(root, &links)?;
            links.len() - 1
        }
    };
    let link = &links[idx];
    let policy = json!({"$type":"com.atproto.memberspace.policy","publishPolicy":true,"publishMembers":true});
    match session.call(
        "com.atproto.space.createSpace",
        XrpcBody::Procedure(
            &json!({"spaceType":EXPERIENCE_SPACE_TYPE,"skey":link.id,"policy":policy}),
        ),
    ) {
        Ok(body) if body["space"] == link.space => {}
        Err(SpaceError::Rejected { status: 401, .. }) => {
            return Err(Error(
                401,
                "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
            ));
        }
        Err(SpaceError::Rejected {
            error: Some(code), ..
        }) if code == "SpaceAlreadyExists" => {
            publish_audience(session, &link.space)?;
        }
        _ => {
            return Err(Error(
                502,
                "journal.window.facets.experiences.error.confirm.space.created.try.again.finish.linking",
            ));
        }
    }
    if group.is_some() {
        put_record(
            session,
            &link.space,
            ABOUT_COLLECTION,
            "self",
            &json!({"$type":ABOUT_COLLECTION,"name":link.name,"createdAt":link.invited_at}),
        )
        .map_err(|err| match err {
            SpaceError::Rejected { status: 401, .. } => Error(
                401,
                "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
            ),
            _ => Error(
                502,
                "journal.window.facets.experiences.error.space.exists.confirm.group.name",
            ),
        })?;
    }
    put_members(session, &link.space, &link.members).map_err(|err| match err {
        SpaceError::Rejected { status: 401, .. } => Error(
            401,
            "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
        ),
        _ => Error(
            502,
            "journal.window.facets.experiences.error.space.exists.confirm.access",
        ),
    })?;
    confirm_audience(session, &link.space, &link.members)?;
    links[idx].pending = false;
    save(root, &links)?;
    Ok(links.swap_remove(idx))
}

pub(crate) fn find<'a>(links: &'a [Link], id: &str) -> Result<&'a Link, Error> {
    links.iter().find(|l| l.id == id && !l.pending).ok_or(Error(
        404,
        "journal.window.facets.experiences.error.find.link",
    ))
}

pub fn edit_members(
    root: &Path,
    id: &str,
    handles: &[String],
    remove: bool,
) -> Result<Link, Error> {
    network(root, |net, session| {
        let _guard = lock(root)?;
        let mut links = list(root)?;
        let link = links
            .iter_mut()
            .find(|l| l.id == id && !l.pending)
            .ok_or(Error(
                404,
                "journal.window.facets.experiences.error.find.link",
            ))?;
        if link.account != session.did || link.role != "authority" || link.kind != "group" {
            return Err(Error(
                403,
                "journal.window.facets.experiences.error.only.person.started.group.change.members",
            ));
        }
        if remove {
            let raw = handles.first().ok_or(Error(
                400,
                "journal.window.facets.experiences.error.choose.someone.remove",
            ))?;
            let normalized = solstone_core_oauth::atproto_client::normalize_handle(raw)
                .unwrap_or_else(|| raw.trim().to_owned());
            let member_did = link
                .members
                .iter()
                .find(|m| m.did == raw.trim() || m.handle.eq_ignore_ascii_case(&normalized))
                .map(|m| m.did.clone())
                .ok_or(Error(
                    404,
                    "journal.window.facets.experiences.error.find.group.member",
                ))?;
            let space = link.space.clone();
            session.call(
                "com.atproto.memberspace.removeMembers",
                XrpcBody::Procedure(&json!({"space": space, "dids": [&member_did]})),
            )?;
            link.members.retain(|m| m.did != member_did);
            let result = link.clone();
            save(root, &links)?;
            match session.call(
                "com.atproto.space.removeWriter",
                XrpcBody::Procedure(&json!({"space": space, "repo": member_did})),
            ) {
                Ok(_) => {}
                Err(SpaceError::Rejected { status: 401, .. }) => {
                    return Err(Error(
                        401,
                        "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
                    ));
                }
                Err(SpaceError::Rejected {
                    error: Some(code), ..
                }) if matches!(code.as_str(), "RepoNotFound" | "WriterNotFound") => {}
                Err(_) => {
                    return Err(Error(
                        502,
                        "journal.window.facets.experiences.error.access.removed.confirm.shared.memories.came.out.group",
                    ));
                }
            }
            return Ok(result);
        } else {
            let additions = resolve_members(net, session.did, handles, true)?;
            put_members(session, &link.space, &additions)?;
            for m in additions {
                if !link.members.iter().any(|old| old.did == m.did) {
                    link.members.push(m);
                }
            }
        }
        let result = link.clone();
        save(root, &links)?;
        Ok(result)
    })
}

pub fn close(root: &Path, id: &str, leave: bool) -> Result<(), Error> {
    network(root, |_, session| close_signed(root, session, id, leave))
}

fn close_signed(root: &Path, session: &Session<'_>, id: &str, leave: bool) -> Result<(), Error> {
    let _guard = lock(root)?;
    let mut links = list(root)?;
    let link = find(&links, id)?;
    let is_authority = link.role == "authority";
    if link.account != session.did
        || (leave && is_authority)
        || (!leave && !is_authority && link.kind != "person")
    {
        return Err(Error(
            403,
            "journal.window.facets.experiences.error.account.cant.make.change.space",
        ));
    }
    if is_authority {
        match session.call(
            "com.atproto.space.deleteSpace",
            XrpcBody::Procedure(&json!({"space": link.space})),
        ) {
            Ok(_) => {}
            Err(SpaceError::Rejected { status: 401, .. }) => {
                return Err(Error(
                    401,
                    "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
                ));
            }
            Err(SpaceError::Rejected {
                error: Some(code), ..
            }) if matches!(code.as_str(), "SpaceDeleted" | "SpaceNotFound") => {}
            _ => {
                return Err(Error(
                    502,
                    "journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here",
                ));
            }
        }
    } else {
        let has_local_shares = crate::shares::list(root)?
            .iter()
            .any(|s| s.link_id == link.id);
        let skip_remote_clear = link.policy_kind != crate::ATGRP_POLICY_TYPE
            && link.role == "reader"
            && !has_local_shares;
        if !skip_remote_clear {
            match session.call(
                "com.atproto.space.clearRecords",
                XrpcBody::Procedure(&json!({"space": link.space, "repo": session.did})),
            ) {
                Ok(_) => {}
                Err(SpaceError::Rejected { status: 401, .. }) => {
                    return Err(Error(
                        401,
                        "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
                    ));
                }
                Err(SpaceError::Rejected {
                    error: Some(code), ..
                }) if matches!(
                    code.as_str(),
                    "SpaceDeleted" | "SpaceNotFound" | "RepoNotFound"
                ) || ((link.access_lost || (link.role == "reader" && !has_local_shares))
                    && matches!(
                        code.as_str(),
                        "AccountNotAuthorized"
                            | "NotAuthorized"
                            | "ScopeMissingError"
                            | "ScopeMissing"
                            | "InsufficientScope"
                    )) => {}
                _ => {
                    return Err(Error(
                        502,
                        "journal.window.facets.experiences.error.confirm.shared.memories.were.removed.link.still.here",
                    ));
                }
            }
        }
    }
    crate::sync::clear_link_with(root, link, &links)?;
    links.retain(|l| l.id != id);
    save(root, &links)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::space::tests::Routes;
    use serde_json::Value;
    use solstone_core_oauth::atproto::DpopKeyPair;

    #[test]
    fn failed_creation_retries_the_reserved_space_and_an_unknown_handle_creates_nothing() {
        let journal = tempfile::tempdir().unwrap();
        let did = "did:plc:reader";
        let identity = || {
            (
                "https://plc.test/did:plc:reader",
                200,
                json!({"id":did,"service":[{"id":"#atproto_pds","type":"AtprotoPersonalDataServer","serviceEndpoint":"https://reader.test"}]}),
            )
        };
        let net = Net::for_test(std::sync::Arc::new(Routes::new(vec![
            identity(),
            identity(),
        ])));
        let key = DpopKeyPair::generate().unwrap();
        let http = Routes::new(vec![(
            "https://authority.test/xrpc/com.atproto.space.createSpace",
            502,
            json!({"error":"UpstreamFailure"}),
        )]);
        let mut session = Session {
            http: &http,
            did: "did:plc:authority",
            pds: "https://authority.test",
            access_token: "local",
            dpop_key: &key,
            now_unix: 1,
            nonce: Default::default(),
        };
        assert_eq!(
            create_signed(
                journal.path(),
                &net,
                &session,
                None,
                &["absent.test".into()],
                false
            )
            .unwrap_err()
            .0,
            404
        );
        assert!(list(journal.path()).unwrap().is_empty());
        assert_eq!(
            create_signed(journal.path(), &net, &session, None, &[did.into()], false)
                .unwrap_err()
                .0,
            502
        );
        let held = list(journal.path()).unwrap().remove(0);
        assert!(held.pending);
        let retry = Routes::new(vec![
            (
                "https://authority.test/xrpc/com.atproto.space.createSpace",
                400,
                json!({"error":"SpaceAlreadyExists"}),
            ),
            (
                "https://authority.test/xrpc/com.atproto.space.getSpace",
                200,
                json!({"space":held.space,"policy":{"$type":"com.atproto.memberspace.policy","publishPolicy":true,"publishMembers":true}}),
            ),
            (
                "https://authority.test/xrpc/com.atproto.memberspace.putMembers",
                200,
                json!({}),
            ),
            (
                "https://authority.test/xrpc/com.atproto.memberspace.listMembers",
                200,
                json!({"members":[{"did":did,"read":true,"write":false}]}),
            ),
        ]);
        session.http = &retry;
        let link =
            create_signed(journal.path(), &net, &session, None, &[did.into()], false).unwrap();
        assert_eq!(link.id, held.id);
        assert!(!link.pending);
        assert_eq!(list(journal.path()).unwrap().len(), 1);
        assert_ne!(reserve_key(journal.path()).unwrap(), link.id);
    }

    #[test]
    fn policy_updates_preserve_existing_fields_and_check_the_entire_audience() {
        let space = "at:space/did:plc:authority/app.solstone.memory.shared/3n2wamhgx6k2n";
        let did = "did:plc:reader";
        let policy = json!({"$type":"com.atproto.memberspace.policy","allowedApps":["https://app.test"],"futureFlag":true});
        let http = Routes::new(vec![
            (
                "https://authority.test/xrpc/com.atproto.space.getSpace",
                200,
                json!({"space":space,"policy":policy}),
            ),
            (
                "https://authority.test/xrpc/com.atproto.space.updateSpace",
                200,
                json!({}),
            ),
            (
                "https://authority.test/xrpc/com.atproto.memberspace.listMembers",
                200,
                json!({"members":[{"did":did,"read":true,"write":false}],"cursor":did}),
            ),
            (
                "https://authority.test/xrpc/com.atproto.memberspace.listMembers",
                200,
                json!({"members":[]}),
            ),
        ]);
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: &http,
            did: "did:plc:authority",
            pds: "https://authority.test",
            access_token: "local",
            dpop_key: &key,
            now_unix: 1,
            nonce: Default::default(),
        };
        publish_audience(&session, space).unwrap();
        confirm_audience(
            &session,
            space,
            &[Member {
                did: did.into(),
                name: "reader".into(),
                handle: "reader.test".into(),
                can_share: false,
            }],
        )
        .unwrap();
        let requests = http.requests.lock().unwrap();
        let actual: Value = serde_json::from_slice(requests[1].body.as_ref().unwrap()).unwrap();
        let mut expected = policy;
        expected["publishMembers"] = true.into();
        expected["publishPolicy"] = true.into();
        assert_eq!(actual, json!({"space":space,"policy":expected}));
        assert!(requests[3].url.contains("cursor="));
    }

    #[test]
    fn joined_person_link_unlinks_via_clear_records_or_skips_when_reader() {
        let journal = tempfile::tempdir().unwrap();
        let space = "at:space/did:plc:alice/app.solstone.memory.shared/3n2wamhgx6k2n";
        let writer_link = Link {
            id: "joined-writer".into(),
            account: "did:plc:bob".into(),
            space: space.into(),
            kind: "person".into(),
            name: "alice.test".into(),
            handle: Some("alice.test".into()),
            role: "writer".into(),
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
        let reader_link = Link {
            id: "joined-reader".into(),
            role: "reader".into(),
            ..writer_link.clone()
        };
        let group_reader = Link {
            id: "group-reader".into(),
            kind: "group".into(),
            policy_kind: crate::ATGRP_POLICY_TYPE.into(),
            ..reader_link.clone()
        };
        let group_reader_scope_missing = Link {
            id: "group-reader-scope".into(),
            ..group_reader.clone()
        };
        save(
            journal.path(),
            &[
                writer_link,
                reader_link,
                group_reader,
                group_reader_scope_missing,
            ],
        )
        .unwrap();

        let clear = "https://bob.test/xrpc/com.atproto.space.clearRecords";
        let http = Routes::new(vec![
            (clear, 400, json!({"error":"RepoNotFound"})),
            (clear, 200, json!({})),
            (clear, 403, json!({"error":"ScopeMissingError"})),
        ]);
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: &http,
            did: "did:plc:bob",
            pds: "https://bob.test",
            access_token: "local",
            dpop_key: &key,
            now_unix: 1,
            nonce: Default::default(),
        };
        close_signed(journal.path(), &session, "joined-writer", false).unwrap();
        close_signed(journal.path(), &session, "joined-reader", false).unwrap();
        close_signed(journal.path(), &session, "group-reader", true).unwrap();
        close_signed(journal.path(), &session, "group-reader-scope", true).unwrap();
        assert!(list(journal.path()).unwrap().is_empty());
        let requests = http.requests.lock().unwrap();
        assert_eq!(requests.len(), 3);
        for request in requests.iter() {
            assert_eq!(request.url, clear);
            let body: Value = serde_json::from_slice(request.body.as_ref().unwrap()).unwrap();
            assert_eq!(body, json!({"space": space, "repo": session.did}));
        }
    }
}
