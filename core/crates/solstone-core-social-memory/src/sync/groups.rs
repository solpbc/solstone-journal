// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::{
    ATGRP_ABOUT_COLLECTION, ATGRP_MEMBERS_SPACE_TYPE, ATGRP_MEMBERSHIP_COLLECTION,
    ATGRP_META_SPACE_TYPE, ATGRP_POLICY_TYPE, ATGRP_SPACE_COLLECTION,
};

const POLICY_ERROR: Error = Error(
    403,
    "journal.window.facets.experiences.error.verify.read.space",
);
const ROSTER_ERROR: Error = Error(
    502,
    "journal.window.facets.experiences.error.verify.member.space",
);
const HANDLE_BUDGET: usize = 8;
pub(super) const SIGN_IN: Error =
    Error(401, "journal.window.facets.experiences.error.group.sign.in");

pub(super) fn reference(authority: &str, kind: &str) -> String {
    format!("at:space/{authority}/{kind}/self")
}

fn value<'a>(writer: &'a Writer, collection: &str) -> Option<&'a Value> {
    writer
        .entries
        .get(&format!("{collection}/self"))?
        .value
        .as_ref()
        .filter(|v| v["$type"] == collection)
}

pub(super) fn policy(writer: &Writer) -> Option<&Value> {
    value(writer, "com.atproto.space.policy")?.get("policy")
}

type Grants = BTreeMap<String, (bool, bool)>;

fn valid_role(role: &str) -> bool {
    (3..=64).contains(&role.len()) && role.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

fn flag(obj: &Value, name: &str) -> Result<bool, Error> {
    obj.get(name)
        .map_or(Ok(false), |v| v.as_bool().ok_or(POLICY_ERROR))
}

fn grants(policy: &Value, allow_public: bool) -> Result<Grants, Error> {
    if policy["$type"] != ATGRP_POLICY_TYPE || (flag(policy, "publicRead")? && !allow_public) {
        return Err(POLICY_ERROR);
    }
    let rows = policy["grants"]
        .as_array()
        .filter(|v| v.len() <= 100)
        .ok_or(POLICY_ERROR)?;
    let mut result = Grants::new();
    for row in rows {
        let role = row["role"]
            .as_str()
            .filter(|s| valid_role(s))
            .ok_or(POLICY_ERROR)?;
        let rights = (flag(row, "read")?, flag(row, "write")?);
        if result.insert(role.into(), rights).is_some() {
            return Err(POLICY_ERROR);
        }
    }
    Ok(result)
}

pub(super) struct AuthoritySpace {
    space: String,
    writer: Writer,
}

pub(super) struct AuthorityCheckpoints {
    authority: String,
    roster: AuthoritySpace,
    meta: AuthoritySpace,
}

impl AuthorityCheckpoints {
    pub(super) fn save(self, root: &Path) -> Result<(), Error> {
        self.roster.save(root, &self.authority)?;
        self.meta.save(root, &self.authority)?;
        Ok(())
    }
}

impl AuthoritySpace {
    pub(super) fn read(
        root: &Path,
        net: &Net,
        session: &Session<'_>,
        authority: &str,
        kind: &str,
    ) -> Result<Self, Error> {
        let space = reference(authority, kind);
        let access = authorize(session, &space, &net.plc).map_err(|e| match e {
            SpaceError::DelegationRejected { status: 401, .. } => SIGN_IN,
            SpaceError::DelegationRejected {
                status: 400..=403,
                ref error,
            } if error.as_deref().is_some_and(|code| {
                matches!(
                    code,
                    "InsufficientScope"
                        | "ScopeMissing"
                        | "ScopeMissingError"
                        | "InvalidScope"
                        | "ExpiredToken"
                )
            }) =>
            {
                SIGN_IN
            }
            other @ SpaceError::DelegationRejected {
                status: 400..=403, ..
            } => match crate::cli::groups_grant(root, session.did) {
                Ok(true) => other.into(),
                Ok(false) => SIGN_IN,
                Err(err) => err,
            },
            SpaceError::Rejected { status: 403, .. } => Error(
                403,
                "journal.window.facets.experiences.error.account.member.space",
            ),
            SpaceError::Rejected {
                error: Some(ref code),
                ..
            } if matches!(
                code.as_str(),
                "AccountNotAuthorized" | "NotAuthorized" | "AppNotAuthorized"
            ) =>
            {
                Error(
                    403,
                    "journal.window.facets.experiences.error.account.member.space",
                )
            }
            SpaceError::Rejected {
                status: 404 | 410, ..
            } => Error(404, "journal.window.facets.experiences.error.find.link"),
            SpaceError::Rejected {
                error: Some(ref code),
                ..
            } if matches!(code.as_str(), "SpaceNotFound" | "SpaceDeleted") => {
                Error(404, "journal.window.facets.experiences.error.find.link")
            }
            other => other.into(),
        })?;
        let mut snap = load_checkpoint(root, &space);
        snap.writers.retain(|did, _| did == authority);
        let host = Peer {
            http: net.http.as_ref(),
            access: &access,
            space: &space,
            did: authority,
            pds: &access.authority_pds,
        };
        sync_writer(
            net,
            &host,
            authority,
            &mut snap,
            authority,
            &mut BTreeMap::new(),
        )?;
        Self::from_snapshot(space, authority, kind, snap)
    }

    fn from_snapshot(
        space: String,
        authority: &str,
        kind: &str,
        mut snap: Snapshot,
    ) -> Result<Self, Error> {
        let writer = snap.writers.remove(authority).ok_or(POLICY_ERROR)?;
        grants(
            policy(&writer).ok_or(POLICY_ERROR)?,
            kind == ATGRP_META_SPACE_TYPE,
        )?;
        Ok(Self { space, writer })
    }

    fn save(self, root: &Path, authority: &str) -> Result<(), Error> {
        let snapshot = Snapshot {
            writers: BTreeMap::from([(authority.to_owned(), self.writer)]),
            ..Default::default()
        };
        store::write_compact(&checkpoint(root, &self.space), &snapshot)?;
        Ok(())
    }

    fn discover(&self, authority: &str) -> Result<String, Error> {
        let mut spaces = BTreeSet::new();
        for (path, entry) in &self.writer.entries {
            let Some((ATGRP_SPACE_COLLECTION, key)) = path.split_once('/') else {
                continue;
            };
            let Some(v) = &entry.value else { continue };
            if !tid(key) || v["$type"] != ATGRP_SPACE_COLLECTION {
                continue;
            }
            if let Some(space) = v["space"].as_str()
                && space_authority(space).ok() == Some(authority)
                && experience_ref(space)
            {
                spaces.insert(space);
            }
        }
        match spaces.len() {
            0 => Err(Error(
                404,
                "journal.window.facets.experiences.error.group.no.listing",
            )),
            1 => Ok((*spaces.first().expect("one verified space")).into()),
            _ => Err(Error(
                409,
                "journal.window.facets.experiences.error.group.choose.space",
            )),
        }
    }
}

pub(super) fn experience_ref(space: &str) -> bool {
    let mut parts = space.rsplit('/');
    parts.next().is_some_and(tid) && parts.next() == Some(EXPERIENCE_SPACE_TYPE)
}

pub(super) fn validate_input(input: &str) -> Result<(), Error> {
    let invalid = Error(
        400,
        "journal.window.facets.experiences.error.invite.valid.space.address",
    );
    if input.starts_with("at:") {
        let did = space_authority(input).map_err(|_| invalid)?;
        if experience_ref(input)
            || [ATGRP_META_SPACE_TYPE, ATGRP_MEMBERS_SPACE_TYPE]
                .iter()
                .any(|k| reference(did, k) == input)
        {
            return Ok(());
        }
        return Err(Error(
            400,
            "journal.window.facets.experiences.error.invite.name.shared.memory.space",
        ));
    }
    if is_atproto_did(input)
        || solstone_core_oauth::atproto_client::normalize_handle(input).is_some()
    {
        return Ok(());
    }
    Err(invalid)
}

pub(super) fn target(
    root: &Path,
    net: &Net,
    session: &Session<'_>,
    input: &str,
) -> Result<(String, Option<AuthoritySpace>), Error> {
    let invalid = Error(
        400,
        "journal.window.facets.experiences.error.invite.valid.space.address",
    );
    let authority = if input.starts_with("at:") {
        let did = space_authority(input).map_err(|_| invalid)?;
        if experience_ref(input) {
            return Ok((input.into(), None));
        }
        if ![ATGRP_META_SPACE_TYPE, ATGRP_MEMBERS_SPACE_TYPE]
            .iter()
            .any(|k| reference(did, k) == input)
        {
            return Err(Error(
                400,
                "journal.window.facets.experiences.error.invite.name.shared.memory.space",
            ));
        }
        did.to_owned()
    } else if is_atproto_did(input) {
        input.into()
    } else {
        let handle = solstone_core_oauth::atproto_client::normalize_handle(input).ok_or(invalid)?;
        resolve_identity(net.http.as_ref(), net.dns.as_ref(), &handle, &net.plc)
            .map_err(|err| match err {
                AtprotoClientError::HandleNotResolved | AtprotoClientError::InvalidIdentifier => {
                    Error(404, "journal.window.facets.experiences.error.find.link")
                }
                _ => Error(
                    502,
                    "journal.window.facets.experiences.error.verify.account",
                ),
            })?
            .did
    };
    let members = AuthoritySpace::read(root, net, session, &authority, ATGRP_MEMBERS_SPACE_TYPE)?;
    Ok((members.discover(&authority)?, Some(members)))
}

fn audience(writer: &Writer, grants: &Grants) -> Result<BTreeMap<String, (bool, bool)>, Error> {
    let mut rights = BTreeMap::new();
    for (path, entry) in &writer.entries {
        let Some((ATGRP_MEMBERSHIP_COLLECTION, did)) = path.split_once('/') else {
            continue;
        };
        let v = entry.value.as_ref().ok_or(ROSTER_ERROR)?;
        if !is_atproto_did(did) || v["$type"] != ATGRP_MEMBERSHIP_COLLECTION {
            return Err(ROSTER_ERROR);
        }
        let roles = v["roles"]
            .as_array()
            .filter(|r| r.len() <= 100)
            .ok_or(ROSTER_ERROR)?;
        let mut effective = (false, false);
        for role in roles {
            let role = role
                .as_str()
                .filter(|s| valid_role(s))
                .ok_or(ROSTER_ERROR)?;
            if let Some(&(r, w)) = grants.get(role) {
                effective.0 |= r;
                effective.1 |= w;
            }
        }
        rights.insert(did.into(), effective);
    }
    Ok(rights)
}

fn name<'a>(writer: &'a Writer, collection: &str, field: &str) -> Option<&'a str> {
    value(writer, collection)?[field]
        .as_str()
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().count() <= 120)
}

fn resolve_audience(
    audience: BTreeMap<String, (bool, bool)>,
    old: Option<&Link>,
    mut lookup: impl FnMut(&str) -> Option<String>,
) -> (Vec<Member>, Option<String>) {
    let mut handles: BTreeMap<_, _> = old
        .into_iter()
        .flat_map(|l| &l.members)
        .filter(|m| m.handle != m.did)
        .map(|m| (m.did.clone(), m.handle.clone()))
        .collect();
    let mut unresolved: Vec<&String> = Vec::new();
    let mut cached: Vec<&String> = Vec::new();
    for (did, (read, _)) in &audience {
        if !*read {
            continue;
        }
        if handles.contains_key(did) {
            cached.push(did);
        } else {
            unresolved.push(did);
        }
    }
    let cursor = old.and_then(|l| l.member_lookup_after.as_ref());
    let mut remaining = HANDLE_BUDGET;
    let mut last = None;
    // Prioritize unresolved DIDs first (rotating so offline peers cannot starve others),
    // then spend any spare budget refreshing cached handles so handle changes converge.
    if !unresolved.is_empty() {
        let start = cursor.map_or(0, |after| unresolved.partition_point(|did| *did <= after));
        for did in unresolved[start..]
            .iter()
            .chain(&unresolved[..start])
            .take(remaining)
            .copied()
        {
            if let Some(handle) = lookup(did) {
                handles.insert(did.clone(), handle);
            }
            last = Some(did.clone());
            remaining -= 1;
        }
    }
    if remaining > 0 && !cached.is_empty() {
        let start = cursor.map_or(0, |after| cached.partition_point(|did| *did <= after));
        for did in cached[start..]
            .iter()
            .chain(&cached[..start])
            .take(remaining)
            .copied()
        {
            match lookup(did) {
                Some(handle) => {
                    handles.insert(did.clone(), handle);
                }
                None => {
                    handles.remove(did);
                }
            }
            last = Some(did.clone());
        }
    }
    let members = audience
        .into_iter()
        .filter(|(_, (read, _))| *read)
        .map(|(did, (_, can_share))| {
            let handle = handles.remove(&did).unwrap_or_else(|| did.clone());
            Member {
                did,
                name: handle.clone(),
                handle,
                can_share,
            }
        })
        .collect();
    (members, last)
}

pub(super) struct Context<'a, 'b> {
    pub root: &'a Path,
    pub net: &'a Net,
    pub session: &'a Session<'b>,
}

impl Context<'_, '_> {
    pub(super) fn link(
        &self,
        space: &str,
        id: &str,
        snap: &Snapshot,
        old: Option<&Link>,
        roster: Option<AuthoritySpace>,
    ) -> Result<(Link, Option<AuthorityCheckpoints>), Error> {
        let authority = space_authority(space)?;
        let writer = snap.writers.get(authority).ok_or(POLICY_ERROR)?;
        let (link, checkpoints) =
            if let Some(policy) = policy(writer).filter(|p| p["$type"] == ATGRP_POLICY_TYPE) {
                let rules = grants(policy, false)?;
                let roster = match roster {
                    Some(v) => v,
                    None => AuthoritySpace::read(
                        self.root,
                        self.net,
                        self.session,
                        authority,
                        ATGRP_MEMBERS_SPACE_TYPE,
                    )?,
                };
                let mut audience = audience(&roster.writer, &rules)?;
                let Some((true, can_write)) = audience.remove(self.session.did) else {
                    return Err(Error(
                        403,
                        "journal.window.facets.experiences.error.account.member.space",
                    ));
                };
                audience.remove(authority);
                let meta = AuthoritySpace::read(
                    self.root,
                    self.net,
                    self.session,
                    authority,
                    ATGRP_META_SPACE_TYPE,
                )?;
                let name = name(writer, ABOUT_COLLECTION, "name")
                    .or_else(|| name(&meta.writer, ATGRP_ABOUT_COLLECTION, "displayName"))
                    .map(String::from)
                    .or_else(|| crate::cli::verified_handle(self.net, authority))
                    .unwrap_or_else(|| authority.into());
                let (members, member_lookup_after) = resolve_audience(audience, old, |did| {
                    crate::cli::verified_handle(self.net, did)
                });
                let moderation = moderation(writer, Some(&roster.writer), space);
                let link = Link {
                    id: id.into(),
                    account: self.session.did.into(),
                    space: space.into(),
                    kind: "group".into(),
                    name,
                    handle: None,
                    role: if can_write { "writer" } else { "reader" }.into(),
                    members,
                    invited_at: None,
                    pending: false,
                    policy_kind: ATGRP_POLICY_TYPE.into(),
                    audience_unverified: false,
                    member_lookup_after,
                    access_lost: false,
                    suspended_writers: snap.suspended.clone(),
                    moderation,
                };
                (
                    link,
                    Some(AuthorityCheckpoints {
                        authority: authority.into(),
                        roster,
                        meta,
                    }),
                )
            } else {
                let mut link = metadata(self.net, space, self.session.did, id, snap)?;
                link.moderation = moderation(writer, None, space);
                (link, None)
            };
        if serde_json::to_vec(&link)
            .map(|b| b.len())
            .unwrap_or(usize::MAX)
            > links::MAX_LINK_BYTES
        {
            return Err(ROSTER_ERROR);
        }
        Ok((link, checkpoints))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::Entry;
    use serde_json::json;

    fn put(writer: &mut Writer, key: &str, v: Value) {
        writer.entries.insert(
            key.into(),
            Entry {
                cid: String::new(),
                value: Some(v),
            },
        );
    }

    #[test]
    fn missing_group_delegation_asks_for_sign_in_before_reading_any_repo() {
        use crate::space::tests::Routes;
        use solstone_core_oauth::atproto::DpopKeyPair;

        let root = tempfile::tempdir().unwrap();
        let http = std::sync::Arc::new(Routes::new(vec![(
            "https://pds.test/xrpc/com.atproto.space.getDelegationToken",
            403,
            json!({"error":"InsufficientScope"}),
        )]));
        let net = Net::for_test(http.clone());
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: http.as_ref(),
            did: "did:plc:owner",
            pds: "https://pds.test",
            access_token: "test",
            dpop_key: &key,
            now_unix: 1,
            nonce: Default::default(),
        };
        let result = AuthoritySpace::read(
            root.path(),
            &net,
            &session,
            "did:plc:group",
            ATGRP_MEMBERS_SPACE_TYPE,
        );
        assert!(matches!(result, Err(Error(401, message)) if message == SIGN_IN.1));
        assert_eq!(http.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn role_union_counts_all_readers_even_without_confirmations() {
        let policy = json!({"$type":ATGRP_POLICY_TYPE,"grants":[{"role":"reader","read":true},{"role":"editor","write":true}]});
        let rules = grants(&policy, false).unwrap();
        let mut roster = Writer::default();
        put(
            &mut roster,
            "org.atgrp.membership/did:plc:reader",
            json!({"$type":ATGRP_MEMBERSHIP_COLLECTION,"roles":["reader"]}),
        );
        put(
            &mut roster,
            "org.atgrp.membership/did:plc:editor",
            json!({"$type":ATGRP_MEMBERSHIP_COLLECTION,"roles":["reader","editor"]}),
        );
        let members = audience(&roster, &rules).unwrap();
        assert_eq!(members["did:plc:reader"], (true, false));
        assert_eq!(members["did:plc:editor"], (true, true));
        put(
            &mut roster,
            "org.atgrp.membership/did:plc:unknown",
            json!({"$type":ATGRP_MEMBERSHIP_COLLECTION}),
        );
        assert!(audience(&roster, &rules).is_err());
    }

    #[test]
    fn unresolved_handles_rotate_within_budget_and_keep_every_reader() {
        let rights: BTreeMap<_, _> = (0..20)
            .map(|n| (format!("did:plc:reader{n:02}"), (true, false)))
            .collect();
        let (members, last) = resolve_audience(rights.clone(), None, |_| None);
        assert_eq!(members.len(), rights.len());
        assert_eq!(last.as_deref(), Some("did:plc:reader07"));
        let prior: Link = serde_json::from_value(json!({
            "id":"group", "account":"did:plc:owner", "space":"at:space/did:plc:group/app.solstone.memory.shared/3n2wamhgx6k2n",
            "name":"Readers", "kind":"group","role":"reader","pending":false,"members":members,"member_lookup_after":last
        })).unwrap();
        let (members, last) =
            resolve_audience(rights, Some(&prior), |did| Some(format!("{did}.test")));
        assert_eq!(last.as_deref(), Some("did:plc:reader15"));
        assert_eq!(
            members.iter().filter(|m| m.handle != m.did).count(),
            HANDLE_BUDGET
        );
        // Once every member has a cached handle, spare budget refreshes stale handles.
        let small: BTreeMap<_, _> = [("did:plc:alice".into(), (true, true))]
            .into_iter()
            .collect();
        let cached_link: Link = serde_json::from_value(json!({
            "id":"group", "account":"did:plc:owner", "space":"at:space/did:plc:group/app.solstone.memory.shared/3n2wamhgx6k2n",
            "name":"Readers", "kind":"group","role":"writer","pending":false,
            "members":[{"did":"did:plc:alice","name":"old.test","handle":"old.test","can_share":true}]
        })).unwrap();
        let (refreshed, _) =
            resolve_audience(small, Some(&cached_link), |_| Some("new.test".into()));
        assert_eq!(refreshed[0].handle, "new.test");
    }

    #[test]
    fn only_meta_allows_public_read_and_malformed_grants_are_refused() {
        let p = json!({"$type":ATGRP_POLICY_TYPE,"publicRead":true,"grants":[]});
        assert!(grants(&p, true).is_ok());
        assert_eq!(grants(&p, false).unwrap_err().0, 403);
        for rules in [
            json!([{"role":".."}]),
            json!([{"role":"member","read":1}]),
            json!([{"role":"member"},{"role":"member"}]),
            json!([{"role":"Admin"}]),
            json!([{"role":"xy"}]),
            json!([{"role":"a".repeat(65)}]),
            json!(vec![json!({"role":"member"}); 101]),
        ] {
            assert_eq!(
                grants(&json!({"$type":ATGRP_POLICY_TYPE,"grants":rules}), true)
                    .unwrap_err()
                    .0,
                403
            );
        }
    }

    #[test]
    fn discovery_filters_by_authority_and_requires_one_distinct_memory_space() {
        let did = "did:plc:group";
        let mut members = AuthoritySpace {
            space: reference(did, ATGRP_MEMBERS_SPACE_TYPE),
            writer: Writer::default(),
        };
        let make = |did: &str, key: &str| format!("at:space/{did}/{EXPERIENCE_SPACE_TYPE}/{key}");
        let first = make(did, "3n2wamhgx6k2n");
        let mut add = |slot: &str, target: String| {
            put(
                &mut members.writer,
                &format!("org.atgrp.space/{slot}"),
                json!({"$type":ATGRP_SPACE_COLLECTION,"space":target}),
            )
        };
        add("3n2wamhgx6k2o", make("did:plc:else", "3n2wamhgx6k2n"));
        assert_eq!(members.discover(did).unwrap_err().0, 404);
        put(
            &mut members.writer,
            "org.atgrp.space/3n2wamhgx6k2n",
            json!({"$type":ATGRP_SPACE_COLLECTION,"space":first}),
        );
        assert_eq!(members.discover(did).unwrap(), first);
        put(
            &mut members.writer,
            "org.atgrp.space/3n2wamhgx6k2p",
            json!({"$type":ATGRP_SPACE_COLLECTION,"space":make(did,"3n2wamhgx6k2p")}),
        );
        assert_eq!(members.discover(did).unwrap_err().0, 409);
    }

    #[test]
    fn metadata_uses_only_the_group_writer_in_a_verified_snapshot() {
        let group = "did:plc:group";
        let reader = "did:plc:reader";
        let mut authority = Writer::default();
        let mut peer = Writer::default();
        let policy_path = "com.atproto.space.policy/self";
        for (writer, label, role) in [
            (&mut authority, "Riders", "member"),
            (&mut peer, "Other", "guest"),
        ] {
            put(
                writer,
                policy_path,
                json!({"$type":"com.atproto.space.policy","policy":{"$type":ATGRP_POLICY_TYPE,"grants":[{"role":role,"read":true}]}}),
            );
            put(
                writer,
                "org.atgrp.about/self",
                json!({"$type":ATGRP_ABOUT_COLLECTION,"displayName":label}),
            );
            put(
                writer,
                "app.solstone.memory.about/self",
                json!({"$type":ABOUT_COLLECTION,"name":label}),
            );
            put(
                writer,
                &format!("{ATGRP_MEMBERSHIP_COLLECTION}/{reader}"),
                json!({"$type":ATGRP_MEMBERSHIP_COLLECTION,"roles":[role]}),
            );
        }
        put(
            &mut peer,
            "com.atproto.label.record/label",
            json!({"$type":crate::LABEL_COLLECTION,"uri":reader,"val":"!takedown"}),
        );
        let make_snapshot = |a, b| Snapshot {
            writers: BTreeMap::from([(group.to_owned(), a), (reader.to_owned(), b)]),
            ..Default::default()
        };
        for (snapshot, label, role, hidden) in [
            (
                make_snapshot(authority.clone(), peer.clone()),
                "Riders",
                "member",
                false,
            ),
            (make_snapshot(peer, authority), "Other", "guest", true),
        ] {
            let data = AuthoritySpace::from_snapshot(
                reference(group, ATGRP_MEMBERS_SPACE_TYPE),
                group,
                ATGRP_MEMBERS_SPACE_TYPE,
                snapshot,
            )
            .unwrap();
            let rules = grants(policy(&data.writer).unwrap(), false).unwrap();
            assert_eq!(rules.keys().collect::<Vec<_>>(), [role]);
            assert_eq!(
                audience(&data.writer, &rules).unwrap()[reader],
                (true, false)
            );
            assert_eq!(
                name(&data.writer, ATGRP_ABOUT_COLLECTION, "displayName"),
                Some(label)
            );
            assert_eq!(name(&data.writer, ABOUT_COLLECTION, "name"), Some(label));
            assert_eq!(
                moderation(&data.writer, None, &data.space).hides(
                    &data.space,
                    reader,
                    "record",
                    "cid"
                ),
                hidden
            );
        }
    }

    #[test]
    fn group_host_space_not_found_maps_to_404_not_502() {
        use crate::space::tests::Routes;
        use solstone_core_oauth::atproto::DpopKeyPair;

        let root = tempfile::tempdir().unwrap();
        let http = std::sync::Arc::new(Routes::new(vec![
            (
                "https://pds.test/xrpc/com.atproto.space.getDelegationToken",
                200,
                json!({"token":"deleg"}),
            ),
            (
                "https://plc.test/did:plc:group",
                200,
                json!({"id":"did:plc:group","service":[{"id":"#atproto_pds","type":"AtprotoPersonalDataServer","serviceEndpoint":"https://group.test"}]}),
            ),
            (
                "https://group.test/xrpc/com.atproto.space.authorizeSpaceSync",
                400,
                json!({"error":"SpaceNotFound"}),
            ),
        ]));
        let net = Net::for_test(http);
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: net.http.as_ref(),
            did: "did:plc:owner",
            pds: "https://pds.test",
            access_token: "test",
            dpop_key: &key,
            now_unix: 1,
            nonce: Default::default(),
        };
        let err = AuthoritySpace::read(
            root.path(),
            &net,
            &session,
            "did:plc:group",
            ATGRP_MEMBERS_SPACE_TYPE,
        )
        .err()
        .expect("SpaceNotFound fails");
        assert_eq!(err.0, 404);
    }

    #[test]
    fn moderation_respects_scope_writer_cid_and_expiration() {
        let space = "at:space/did:plc:group/app.solstone.memory.shared/3n2wamhgx6k2n";
        let did = "did:plc:peer";
        let path = "app.solstone.memory.experience/3n2wamhgx6k2o";
        let uri = format!("{space}/{did}/{path}");
        let first_cid = "bafyreigzgrhazmmij5kv2t4g5mbs3z2dpuufjvbf3ix7e4liphntcntog4";
        let second_cid = "bafyreie6ernxk35yc7c6ayhbn3ftfeeblx4nacuz2dieqdlis4zjvkpedu";
        let mut authority = Writer::default();
        let mut members = Writer::default();
        let label = |uri: &str| json!({"$type":crate::LABEL_COLLECTION,"val":"!takedown","cts":"2026-01-01T00:00:00Z","uri":uri});
        let mut pinned = label(&uri);
        pinned["cid"] = first_cid.into();
        put(&mut authority, "com.atproto.label.record/one", pinned);
        let mut bogus_cid = label(&uri);
        bogus_cid["cid"] = "not-a-valid-cid".into();
        put(&mut authority, "com.atproto.label.record/bogus", bogus_cid);
        put(
            &mut authority,
            "com.atproto.label.record/wrongcol",
            label(&format!("{space}/{did}/app.solstone.memory.about/self")),
        );
        put(&mut members, "com.atproto.label.record/two", label(&uri));
        let m = moderation(&authority, Some(&members), space);
        assert!(m.hides(space, did, path, first_cid));
        assert!(!m.hides(space, did, path, second_cid));
        put(&mut members, "com.atproto.label.record/three", label(did));
        assert!(moderation(&authority, Some(&members), space).hides(space, did, path, second_cid));
        let mut expired = label(did);
        expired["exp"] = "2000-01-01T00:00:00Z".into();
        put(&mut members, "com.atproto.label.record/three", expired);
        assert!(!moderation(&authority, Some(&members), space).hides(space, did, path, second_cid));
        authority.entries.clear();
        assert!(!moderation(&authority, Some(&members), space).hides(space, did, path, first_cid));
    }

    #[test]
    fn memberspace_link_respects_max_link_bytes() {
        use crate::space::tests::Routes;
        use solstone_core_oauth::atproto::DpopKeyPair;

        let root = tempfile::tempdir().unwrap();
        let authority = "did:plc:peer";
        let owner = "did:plc:owner";
        let space = format!("at:space/{authority}/{EXPERIENCE_SPACE_TYPE}/3n2wamhgx6k2n");
        let plc_doc = (
            "https://plc.test/did:plc:peer",
            200,
            json!({"id":authority,"service":[{"id":"#atproto_pds","type":"AtprotoPersonalDataServer","serviceEndpoint":"https://peer.test"}]}),
        );
        let http = std::sync::Arc::new(Routes::new(vec![plc_doc.clone(), plc_doc]));
        let net = Net::for_test(http.clone());
        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: http.as_ref(),
            did: owner,
            pds: "https://owner.test",
            access_token: "test",
            dpop_key: &key,
            now_unix: 1,
            nonce: Default::default(),
        };
        let ctx = Context {
            root: root.path(),
            net: &net,
            session: &session,
        };

        let mut writer = Writer::default();
        put(
            &mut writer,
            "com.atproto.space.policy/self",
            json!({
                "$type": "com.atproto.space.policy",
                "policy": {
                    "$type": "com.atproto.memberspace.policy",
                    "publishMembers": true,
                    "publishPolicy": true
                }
            }),
        );
        put(
            &mut writer,
            &format!("com.atproto.memberspace.member/{owner}"),
            json!({
                "$type": "com.atproto.memberspace.member",
                "read": true,
                "write": true
            }),
        );

        let small_snap = Snapshot {
            writers: BTreeMap::from([(authority.to_owned(), writer.clone())]),
            ..Default::default()
        };
        let (ok_link, checkpoints) = ctx
            .link(&space, "link-small", &small_snap, None, None)
            .expect("normal memberspace link fits");
        assert!(checkpoints.is_none());
        assert_eq!(ok_link.role, "writer");

        let cids: Vec<String> = (0u8..16).map(|n| photo::raw_cid(&[n])).collect();
        let pad = "a".repeat(480);
        for rec in 0..1400usize {
            let uri = format!(
                "{space}/did:web:p{rec:04}.{pad}.example/{EXPERIENCE_COLLECTION}/3n2wamhgx6k2n"
            );
            for (ci, cid) in cids.iter().enumerate() {
                put(
                    &mut writer,
                    &format!("com.atproto.label.record/l{rec:04}-{ci:02}"),
                    json!({
                        "$type": crate::LABEL_COLLECTION,
                        "val": "!takedown",
                        "cts": "2026-01-01T00:00:00Z",
                        "uri": uri,
                        "cid": cid
                    }),
                );
            }
        }
        assert!(
            serde_json::to_vec(&moderation(&writer, None, &space))
                .unwrap()
                .len()
                > links::MAX_LINK_BYTES
        );
        let big_snap = Snapshot {
            writers: BTreeMap::from([(authority.to_owned(), writer)]),
            ..Default::default()
        };
        let err = ctx
            .link(&space, "link-big", &big_snap, None, None)
            .err()
            .expect("oversized memberspace link must be rejected");
        assert!(matches!(err, Error(502, message) if message == ROSTER_ERROR.1));
    }
}
