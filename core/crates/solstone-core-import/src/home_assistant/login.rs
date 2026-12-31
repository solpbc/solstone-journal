// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use moments::Inventory;
use network::{Client, Home};
use solstone_core_oauth::{
    callback::*, code_challenge_s256, encode_form, random_token, registration::RegistrationMode,
    store::*,
};
use std::time::Duration;

pub struct SignIn {
    pub url: String,
    pub policy: CallbackPolicy,
    home: Home,
    client_id: String,
    verifier: String,
}
pub struct Preview {
    pub(super) home: Home,
    pub(super) inventory: Inventory,
    pub(super) client_id: String,
    tokens: Option<OAuthTokens>,
}
impl Home {
    pub(super) fn reconnect(&self) -> Result<Client> {
        Client::connect(&self.origin, true, Some(self))
    }
}
impl SignIn {
    pub fn start(address: &str, trust: bool) -> Result<(Self, LoopbackListener)> {
        let listener = LoopbackListener::bind(&LoopbackBindSpec::ephemeral(
            LoopbackHost::Ipv4Loopback,
            "/callback",
        ))
        .map_err(|_| Error::Offline)?;
        let proof = Self::for_redirect(address, trust, listener.redirect_uri())?;
        Ok((proof, listener))
    }

    pub fn for_redirect(address: &str, trust: bool, redirect: &str) -> Result<Self> {
        let client_id = if redirect == "solstone://oauth/callback" {
            "https://solstone.app/oauth/mcp-client-metadata.json".to_owned()
        } else if crate::plaud::is_allowed_broker_redirect_uri(redirect)
            && redirect.starts_with("http://127.0.0.1:")
            && redirect.ends_with("/callback")
            && redirect.matches('/').count() == 3
        {
            format!("{}/solstone", redirect.trim_end_matches("/callback"))
        } else {
            return Err(Error::Address);
        };
        let home = Client::connect(address, trust, None)?.home;
        let state = random_token(32).map_err(|_| Error::Storage)?;
        let verifier = random_token(48).map_err(|_| Error::Storage)?;
        let query = encode_form(
            &[
                ("client_id".into(), client_id.clone()),
                ("redirect_uri".into(), redirect.into()),
                ("response_type".into(), "code".into()),
                ("state".into(), state.clone()),
                ("code_challenge".into(), code_challenge_s256(&verifier)),
                ("code_challenge_method".into(), "S256".into()),
            ]
            .into_iter()
            .collect(),
        );
        let url = format!("{}/auth/authorize?{query}", home.origin);
        let policy = CallbackPolicy::new(state, redirect);
        Ok(Self {
            url,
            home,
            client_id,
            policy,
            verifier,
        })
    }

    pub fn finish(
        self,
        root: &Path,
        outcome: CallbackOutcome,
        live: impl Fn() -> bool,
    ) -> Result<Preview> {
        let CallbackOutcome::Accepted(cb) = outcome else {
            return Err(Error::Cancelled);
        };
        if cb.state != self.policy.expected_state {
            return Err(Error::Cancelled);
        }
        let client = self.home.reconnect()?;
        if !live() {
            return Err(Error::Cancelled);
        }
        require_store(root)?;
        let tokens = token(
            &client,
            &[
                ("client_id", &self.client_id),
                ("grant_type", "authorization_code"),
                ("code", &cb.code),
                ("code_verifier", &self.verifier),
                ("redirect_uri", &self.policy.accepted_redirect_uris[0]),
            ],
            None,
        )?;
        let inventory = if live() {
            client.inventory(&tokens.access_token, None, || {
                if live() {
                    Ok(())
                } else {
                    Err(Error::Cancelled)
                }
            })
        } else {
            Err(Error::Cancelled)
        }
        .inspect_err(|_| {
            let _ = revoke(&self.home, &tokens);
        })?;
        Ok(Preview {
            home: self.home,
            inventory,
            client_id: self.client_id,
            tokens: Some(tokens),
        })
    }
}

fn require_store(root: &Path) -> Result<()> {
    solstone_core_oauth::store::require_key_store(root).map_err(|_| Error::StoreUnavailable)
}

fn token(client: &Client, fields: &[(&str, &str)], original: Option<&str>) -> Result<OAuthTokens> {
    let body = client.form("/auth/token", fields)?;
    let parsed = solstone_core_oauth::client::parse_token_response_body(&body, None)
        .map_err(|_| Error::Login)?;
    let refresh = parsed
        .refresh_token
        .or_else(|| original.map(str::to_owned))
        .ok_or(Error::Login)?;
    Ok(OAuthTokens {
        access_token: parsed.access_token,
        refresh_token: Some(refresh),
        token_type: parsed.token_type,
        expires_at: parsed.expires_in.map(|n| now_unix_secs().saturating_add(n)),
        scopes: vec![],
    })
}
fn revoke(home: &Home, tokens: &OAuthTokens) -> Result<()> {
    home.reconnect()?.form(
        "/auth/revoke",
        &[(
            "token",
            tokens.refresh_token.as_deref().ok_or(Error::Login)?,
        )],
    )?;
    Ok(())
}
fn service(id: &str) -> Result<ServiceId> {
    ServiceId::new(format!("home-assistant-{id}")).map_err(|_| Error::Address)
}

impl Drop for Preview {
    fn drop(&mut self) {
        if let Some(tokens) = self.tokens.take()
            && revoke(&self.home, &tokens).is_err()
        {
            log::warn!("Home Assistant could not revoke the unused sign-in");
        }
    }
}
impl Preview {
    pub fn summary(&self) -> Value {
        let people = &self.inventory.people;
        let matches = people.iter().filter(|p| p.matched).collect::<Vec<_>>();
        json!({"state":"choose","people":people.iter().map(|p|json!({"key":p.key,"name":p.name,"id":p.id,"tracked":p.tracked})).collect::<Vec<_>>(),
        "suggested":matches.first().filter(|_|matches.len()==1).map(|p|&p.key),
        "devices":self.inventory.entities.len()-people.len()})
    }
    pub fn confirm(
        &mut self,
        root: &Path,
        existing: Option<&str>,
        key: Option<&str>,
        since: Option<i64>,
    ) -> Result<String> {
        let person = key
            .map(|k| {
                self.inventory
                    .people
                    .iter()
                    .find(|p| p.key == k)
                    .cloned()
                    .ok_or(Error::Selection)
            })
            .transpose()?;
        let id = store::confirm(root, self, existing, person, since)?;
        self.tokens = None;
        Ok(id)
    }
    pub(super) fn save(&self, root: &Path, id: &str) -> Result<()> {
        let sid = service(id)?;
        let _lock = acquire_credential_lock(root, &sid, Duration::from_secs(25))
            .map_err(|_| Error::Busy)?;
        require_store(root)?;
        let mut doc = OAuthCredentialDoc::new(&sid, format!("{}/auth/token", self.home.origin));
        doc.subject = Some(self.inventory.user.clone());
        doc.registration = Some(ClientRegistration {
            client_id: self.client_id.clone(),
            client_secret: None,
            mode: RegistrationMode::Static,
            client_refused: false,
        });
        doc.tokens = self.tokens.clone();
        save_credential_file(root, &sid, &doc)
            .map_err(|_| require_store(root).err().unwrap_or(Error::Storage))
    }
}
pub(super) fn access(
    root: &Path,
    db: &rusqlite::Connection,
    source: &store::Source,
    client: &Client,
    rejected: Option<&str>,
) -> Result<String> {
    store::fence(db, source)?;
    let sid = service(&source.grant)?;
    let _lock =
        acquire_credential_lock(root, &sid, Duration::from_secs(25)).map_err(|_| Error::Busy)?;
    let mut doc = match load_credential_file(root, &sid) {
        LoadResult::Present(doc) => doc,
        LoadResult::Unavailable => return Err(Error::StoreUnavailable),
        LoadResult::Absent => return Err(Error::Login),
        LoadResult::Unreadable => return Err(Error::Storage),
    };
    if doc.token_endpoint != format!("{}/auth/token", client.home.origin)
        || doc.subject.as_deref() != Some(&source.user)
    {
        return Err(Error::Changed);
    }
    let mut t = doc.tokens.take().ok_or(Error::Login)?;
    if rejected == Some(&t.access_token)
        || t.expires_at.is_none_or(|end| end <= now_unix_secs() + 120)
    {
        let client_id = &doc.registration.as_ref().ok_or(Error::Storage)?.client_id;
        require_store(root)?;
        let r = t.refresh_token.as_deref().ok_or(Error::Login)?;
        store::fence(db, source)?;
        t = token(
            client,
            &[
                ("client_id", client_id),
                ("grant_type", "refresh_token"),
                ("refresh_token", r),
            ],
            Some(r),
        )?;
        let tx =
            rusqlite::Transaction::new_unchecked(db, rusqlite::TransactionBehavior::Immediate)?;
        store::fence(&tx, source)?;
        doc.tokens = Some(t.clone());
        save_credential_file(root, &sid, &doc)
            .map_err(|_| require_store(root).err().unwrap_or(Error::Storage))?;
        tx.commit()?;
    }
    Ok(t.access_token)
}
pub(super) fn remove(root: &Path, id: &str) -> Result<()> {
    let sid = service(id)?;
    solstone_core_sign_in_custody::remove(root, &format!("config/{}-sign-in.json", sid.as_str()))
        .map_err(|_| Error::Storage)?;
    Ok(())
}
pub(super) fn forget(root: &Path, id: &str, home: &Home) -> Result<bool> {
    let sid = service(id)?;
    let _lock =
        acquire_credential_lock(root, &sid, Duration::from_secs(25)).map_err(|_| Error::Busy)?;
    let previous = load_credential_file(root, &sid);
    remove(root, id)?;
    Ok(match previous {
        LoadResult::Present(doc) if doc.token_endpoint == format!("{}/auth/token", home.origin) => {
            doc.tokens.is_some_and(|t| revoke(home, &t).is_ok())
        }
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use moments::Person;

    #[test]
    fn preview_confirm_preserves_tokens_on_recoverable_errors_and_succeeds_on_retry() {
        let root = tempfile::tempdir().unwrap();
        let home: Home = serde_json::from_value(json!({
            "origin": "http://127.0.0.1:8123",
            "addr": "127.0.0.1:8123",
            "identity": null
        }))
        .unwrap();
        let mut preview = Preview {
            home,
            inventory: Inventory {
                user: "user-1".into(),
                people: vec![Person {
                    key: "person.alex".into(),
                    id: "person.alex".into(),
                    name: "Alex".into(),
                    matched: true,
                    tracked: true,
                    binding: "b1".into(),
                }],
                entities: vec![],
            },
            client_id: "http://127.0.0.1:41234/solstone".into(),
            tokens: Some(OAuthTokens {
                access_token: "ha-access-secret".into(),
                refresh_token: Some("ha-refresh-secret".into()),
                token_type: "Bearer".into(),
                expires_at: Some(now_unix_secs() + 3600),
                scopes: vec![],
            }),
        };

        // Invalid person key returns Selection without consuming or revoking tokens.
        assert_eq!(
            preview.confirm(root.path(), None, Some("person.missing"), None),
            Err(Error::Selection)
        );
        assert!(preview.tokens.is_some());
        assert!(!root.path().join("config").exists());

        // Future `since` date returns Date without consuming or revoking tokens.
        let future_us = (now_unix_secs() as i64 + 86_400 * 30) * 1_000_000;
        assert_eq!(
            preview.confirm(root.path(), None, Some("person.alex"), Some(future_us)),
            Err(Error::Date)
        );
        assert!(preview.tokens.is_some());

        // Valid retry succeeds and clears in-memory tokens so Drop does not revoke.
        let id = preview
            .confirm(root.path(), None, Some("person.alex"), None)
            .expect("retry confirm should succeed");
        assert!(!id.is_empty());
        assert!(preview.tokens.is_none());
    }
}
