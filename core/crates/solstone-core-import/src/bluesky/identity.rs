// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_oauth::{
    atproto::DpopKeyPair,
    atproto_client::{
        self as at, ATPROTO_SCOPE, AuthorizationStart, DEFAULT_PLC_DIRECTORY, ResolvedIdentity,
        SystemHandleDns,
    },
    callback::{CallbackPolicy, ValidatedCallback, is_allowed_hosted_redirect_uri},
    ssrf::OAuthHttpClient,
    store::now_unix_secs,
};

/// This attempt owns its key until exchange. Nothing in it is serializable or written to disk.
pub struct Proof {
    pending: at::PendingAuthorization,
    key: DpopKeyPair,
    handle: Option<String>,
}

impl Proof {
    pub fn begin(
        http: &dyn OAuthHttpClient,
        handle: &str,
        redirect: &str,
    ) -> Result<Self, &'static str> {
        if !is_allowed_hosted_redirect_uri(redirect) {
            return Err("redirect_uri");
        }
        let identity = at::resolve_identity(http, &SystemHandleDns, handle, DEFAULT_PLC_DIRECTORY)
            .map_err(|e| match e {
                at::AtprotoClientError::InvalidIdentifier => "invalid_handle",
                at::AtprotoClientError::HandleMismatch => "identity_mismatch",
                _ => "account_unavailable",
            })?;
        let server =
            at::discover_auth_server(http, &identity.pds).map_err(|_| "pds_unreachable")?;
        let key = DpopKeyPair::generate().map_err(|_| "unavailable")?;
        let pending = at::begin_authorization(
            http,
            &AuthorizationStart {
                server: &server,
                client_id: "https://solstone.app/oauth-client-metadata.json",
                redirect_uri: redirect,
                scope: ATPROTO_SCOPE,
                login_hint: Some(handle),
                expected_did: Some(&identity.did),
                dpop_key: &key,
                now_unix: now_unix_secs(),
            },
        )
        .map_err(|_| "pds_unreachable")?;
        Ok(Self {
            pending,
            key,
            handle: identity.handle,
        })
    }

    pub fn authorize_url(&self) -> &str {
        &self.pending.authorize_url
    }
    pub fn policy(&self) -> CallbackPolicy {
        CallbackPolicy::new(&self.pending.state, &self.pending.redirect_uri)
            .with_expected_issuer(&self.pending.issuer, true)
    }
    pub fn finish(
        self,
        http: &dyn OAuthHttpClient,
        callback: &ValidatedCallback,
    ) -> Result<ResolvedIdentity, &'static str> {
        if callback.state != self.pending.state {
            return Err("state");
        }
        let session = at::complete_authorization(
            http,
            &self.pending,
            &callback.code,
            callback.issuer.as_deref(),
            &self.key,
            now_unix_secs(),
            DEFAULT_PLC_DIRECTORY,
        )
        .map_err(|e| match e {
            at::AtprotoClientError::ScopeMissingAtproto => "scope_mismatch",
            at::AtprotoClientError::IssuerMismatch
            | at::AtprotoClientError::SubjectMissing
            | at::AtprotoClientError::SubjectMismatch
            | at::AtprotoClientError::SubjectServerMismatch => "identity_mismatch",
            _ => "account_unavailable",
        })?;
        verify_scope(&session.tokens.scopes)?;
        Ok(ResolvedIdentity {
            did: session.did,
            pds: session.pds,
            handle: self.handle,
        })
    }
}

fn verify_scope(granted: &[String]) -> Result<(), &'static str> {
    if granted == [ATPROTO_SCOPE] {
        Ok(())
    } else {
        Err("scope_mismatch")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_proof_requires_the_exact_base_grant() {
        assert!(verify_scope(&["atproto".into()]).is_ok());
        assert_eq!(verify_scope(&[]), Err("scope_mismatch"));
        assert_eq!(
            verify_scope(&["atproto".into(), "transition:generic".into()]),
            Err("scope_mismatch")
        );
    }
}
