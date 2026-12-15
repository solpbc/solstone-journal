// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Zero-leak 4-tier email address discovery and curated provider presets.
//!
//! Discovery strictly never calls third-party ISPDB lookup APIs (such as
//! `autoconfig.thunderbird.net`) and never sends the owner's email address or
//! local-part in any HTTP query string:
//! - Tier 0: Offline curated domain presets (consumer, ISP, privacy, bridge,
//!   forwarder, and unsupported early-stop classifications).
//! - Tier 1: System-resolver DNS `MX` (mapped against curated MX suffixes for
//!   custom domains) and RFC 6186 `SRV` (`_imaps._tcp` / `_imap._tcp`).
//! - Tier 2: SSRF-safe domain-only HTTPS probes (`ua-auto-config.<d>` IETF PACC
//!   verified via `_ua-auto-config.<d>` TXT SHA-256, domain-hosted Autoconfig
//!   XML without `?emailaddress=`, and RFC 8414 open public-client OAuth checks).
//! - Tier 3: Manual IMAP entry fallback.

use std::net::IpAddr;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_dns::{MxRecord, SrvLookupOutcome, lookup_mx, lookup_srv, lookup_txt};
use solstone_core_oauth::discovery::{AuthorizationServerMetadata, discover_authorization_server};
use solstone_core_oauth::ssrf::{
    HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError, SsrfHttpsClient,
    classify_unusable_ip, validate_https_url,
};

use crate::error::Result;
use crate::oauth::{
    SCOPE_IMAP, SCOPE_MAIL_INTEROP, SCOPE_OFFLINE_ACCESS, matched_imap_resource,
    select_mail_oauth_scopes, supports_open_public_imap_oauth,
};
use crate::store::{
    DEFAULT_IMPLICIT_TLS_PORT, TlsMode, is_loopback_host, normalize_email_address,
    validate_imap_host,
};

const DNS_TIMEOUT: Duration = Duration::from_secs(4);
const HTTP_TIMEOUT: Duration = Duration::from_secs(4);
const AUTOCONFIG_MAX_BYTES: usize = 64 * 1024;
const PROTON_BRIDGE_HOST: &str = "127.0.0.1";
const PROTON_BRIDGE_PORT: u16 = 1143;

/// High-level UI flow selected by [`discover_email`].
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryKind {
    Gmail,
    Microsoft,
    MicrosoftPersonal,
    MicrosoftWork,
    OauthAndPassword,
    AppPassword,
    Password,
    ProtonBridge,
    SplitChoice,
    Forwarder,
    Unsupported,
    Manual,
}

/// Which discovery tier produced the result.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverySource {
    Preset,
    Mx,
    Srv,
    Pacc,
    Autoconfig,
    Manual,
}

/// Pre-filled IMAP connection coordinates returned by discovery.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ImapSuggestion {
    pub host: String,
    pub port: u16,
    pub tls_mode: TlsMode,
    /// Suggested login username (`""` when the owner must supply a different primary address).
    pub username: String,
    /// When true, the UI visibly prompts the owner for their primary login username
    /// (for example, iCloud+ custom domains require the primary `@icloud.com` address).
    #[serde(default)]
    pub username_required_override: bool,
}

/// Open public-client OAuth details returned when the provider supports CIMD or RFC 7591 DCR.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OAuthSuggestion {
    pub issuer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[serde(default)]
    pub scopes: Vec<String>,
    /// True when the provider's OAuth mail scope grants read-write mailbox authority
    /// (requiring plain disclosure before sign-in).
    pub read_write_scope: bool,
}

/// One branch of a split-brain provider choice (such as Comcast/Xfinity vs Yahoo-migrated
/// or ForwardEmail paid IMAP vs free forwarding).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SplitChoiceOption {
    pub id: String,
    pub kind: DiscoveryKind,
    pub provider_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imap: Option<ImapSuggestion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_code: Option<String>,
}

/// Structured result returned by [`discover_email`] and `POST /app/sources/api/email/discover`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveryResult {
    pub kind: DiscoveryKind,
    pub email: String,
    pub domain: String,
    pub provider_id: String,
    pub provider_name: String,
    pub source: DiscoverySource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imap: Option<ImapSuggestion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oauth: Option<OAuthSuggestion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<SplitChoiceOption>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help_url: Option<String>,
    /// Stable i18n hint token rendered on the connect card (no raw English prose in Rust).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_code: Option<String>,
    /// Stable i18n reason token when `kind == DiscoveryKind::Unsupported`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsupported_reason: Option<String>,
}

/// Injectable DNS + SSRF-safe HTTPS interface so production uses system resolvers
/// and `SsrfHttpsClient` while unit tests run deterministically offline.
pub trait DiscoveryNet {
    fn lookup_mx(&self, domain: &str) -> Vec<MxRecord>;
    fn lookup_srv(&self, qname: &str) -> SrvLookupOutcome;
    fn lookup_txt(&self, qname: &str) -> Vec<String>;
    fn http(&self) -> &dyn OAuthHttpClient;
}

/// Live production [`DiscoveryNet`] backed by `solstone-core-dns` (system OS
/// resolvers only) and `solstone-core-oauth::ssrf::SsrfHttpsClient`.
pub struct LiveDiscoveryNet {
    http: SsrfHttpsClient,
}

impl LiveDiscoveryNet {
    #[must_use]
    pub fn new() -> Self {
        Self {
            http: SsrfHttpsClient::new(),
        }
    }
}

impl Default for LiveDiscoveryNet {
    fn default() -> Self {
        Self::new()
    }
}

impl DiscoveryNet for LiveDiscoveryNet {
    fn lookup_mx(&self, domain: &str) -> Vec<MxRecord> {
        lookup_mx(domain, DNS_TIMEOUT).unwrap_or_default()
    }

    fn lookup_srv(&self, qname: &str) -> SrvLookupOutcome {
        lookup_srv(qname, DNS_TIMEOUT).unwrap_or(SrvLookupOutcome::Empty)
    }

    fn lookup_txt(&self, qname: &str) -> Vec<String> {
        lookup_txt(qname, DNS_TIMEOUT).unwrap_or_default()
    }

    fn http(&self) -> &dyn OAuthHttpClient {
        &self.http
    }
}

/// Discover email connection settings for `raw_email` using the live system
/// resolver and domain-only SSRF-safe HTTPS probes (zero third-party lookups).
pub fn discover_email(raw_email: &str) -> Result<DiscoveryResult> {
    discover_email_with_options(raw_email, crate::microsoft::compiled_sign_in_offered())
}

/// Discover email connection settings for `raw_email` with an explicit Microsoft
/// personal sign-in offer flag.
pub fn discover_email_with_options(
    raw_email: &str,
    microsoft_sign_in_offered: bool,
) -> Result<DiscoveryResult> {
    let net = LiveDiscoveryNet::new();
    discover_email_with_net_and_options(raw_email, &net, microsoft_sign_in_offered)
}

/// Run the full 4-tier zero-leak discovery cascade using `net`.
pub fn discover_email_with(raw_email: &str, net: &dyn DiscoveryNet) -> Result<DiscoveryResult> {
    discover_email_with_net_and_options(
        raw_email,
        net,
        crate::microsoft::compiled_sign_in_offered(),
    )
}

/// Run the full 4-tier zero-leak discovery cascade using `net` and an explicit
/// Microsoft personal sign-in offer flag.
pub fn discover_email_with_net_and_options(
    raw_email: &str,
    net: &dyn DiscoveryNet,
    microsoft_sign_in_offered: bool,
) -> Result<DiscoveryResult> {
    let email = normalize_email_address(raw_email)?;
    let (local, domain) = email
        .split_once('@')
        .expect("normalize_email_address guarantees @");

    // Tier 0: Exact domain & well-known suffix presets (0 network).
    if let Some(hit) = match_tier0_domain(&email, local, domain, microsoft_sign_in_offered) {
        return Ok(hit);
    }

    // Tier 1A: System-resolver MX lookup matched against curated MX suffix rules.
    let mx_records = net.lookup_mx(domain);
    if let Some(hit) = match_mx_records(
        &email,
        local,
        domain,
        &mx_records,
        microsoft_sign_in_offered,
    ) {
        return Ok(hit);
    }

    // Tier 1B: RFC 6186 SRV lookup (`_imaps._tcp.<d>` then `_imap._tcp.<d>`).
    let srv_candidate = probe_srv_candidate(domain, net);

    // Tier 2A: IETF PACC (`_ua-auto-config.<d>` TXT + SHA-256 verified JSON).
    if let Some(pacc) = probe_pacc(&email, local, domain, net) {
        return Ok(pacc);
    }

    // Tier 2B: Domain-hosted Autoconfig XML (WITHOUT `?emailaddress=`).
    let discovered = if let Some(ac) = probe_autoconfig_xml(&email, local, domain, net) {
        Some((DiscoverySource::Autoconfig, ac))
    } else {
        srv_candidate.map(|imap| {
            (
                DiscoverySource::Srv,
                ImapSuggestion {
                    host: imap.0,
                    port: imap.1,
                    tls_mode: imap.2,
                    username: email.clone(),
                    username_required_override: false,
                },
            )
        })
    };

    if let Some((source, imap)) = discovered {
        // Tier 2C: Check whether the discovered server advertises open public-client OAuth
        // (e.g. self-hosted Stalwart) and permits `imap.host` per §3.6.
        if let Some(oauth) = probe_open_oauth_for_host(&imap.host, domain, net.http()) {
            return Ok(DiscoveryResult {
                kind: DiscoveryKind::OauthAndPassword,
                email: email.clone(),
                domain: domain.to_owned(),
                provider_id: "stalwart".to_owned(),
                provider_name: imap.host.clone(),
                source,
                imap: Some(imap),
                oauth: Some(oauth),
                choices: Vec::new(),
                help_url: None,
                hint_code: Some("open_oauth".to_owned()),
                unsupported_reason: None,
            });
        }
        return Ok(DiscoveryResult {
            kind: DiscoveryKind::Password,
            email: email.clone(),
            domain: domain.to_owned(),
            provider_id: match source {
                DiscoverySource::Autoconfig => "autoconfig".to_owned(),
                DiscoverySource::Srv => "srv".to_owned(),
                _ => "imap".to_owned(),
            },
            provider_name: imap.host.clone(),
            source,
            imap: Some(imap),
            oauth: None,
            choices: Vec::new(),
            help_url: None,
            hint_code: None,
            unsupported_reason: None,
        });
    }

    // Tier 3: Manual IMAP fallback.
    let domain_owned = domain.to_owned();
    Ok(DiscoveryResult {
        kind: DiscoveryKind::Manual,
        email,
        domain: domain_owned,
        provider_id: "manual".to_owned(),
        provider_name: String::new(),
        source: DiscoverySource::Manual,
        imap: None,
        oauth: None,
        choices: Vec::new(),
        help_url: None,
        hint_code: None,
        unsupported_reason: None,
    })
}

// ---------------------------------------------------------------------------
// Tier 0: Offline curated domain presets (clean-room primary-source verified)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum UsernameRule {
    FullEmail,
    LocalPart,
    EmptyPromptPrimary,
}

impl UsernameRule {
    fn format(self, email: &str, local: &str) -> (String, bool) {
        match self {
            Self::FullEmail => (email.to_owned(), false),
            Self::LocalPart => (local.to_owned(), false),
            Self::EmptyPromptPrimary => (String::new(), true),
        }
    }
}

fn imap_suggestion(
    host: &str,
    port: u16,
    tls_mode: TlsMode,
    rule: UsernameRule,
    email: &str,
    local: &str,
) -> ImapSuggestion {
    let (username, username_required_override) = rule.format(email, local);
    ImapSuggestion {
        host: host.to_owned(),
        port,
        tls_mode,
        username,
        username_required_override,
    }
}

#[allow(clippy::too_many_arguments)]
fn simple_result(
    kind: DiscoveryKind,
    source: DiscoverySource,
    email: &str,
    domain: &str,
    provider_id: &str,
    provider_name: &str,
    imap: Option<ImapSuggestion>,
    oauth: Option<OAuthSuggestion>,
    help_url: Option<&str>,
    hint_code: Option<&str>,
    unsupported_reason: Option<&str>,
) -> DiscoveryResult {
    DiscoveryResult {
        kind,
        email: email.to_owned(),
        domain: domain.to_owned(),
        provider_id: provider_id.to_owned(),
        provider_name: provider_name.to_owned(),
        source,
        imap,
        oauth,
        choices: Vec::new(),
        help_url: help_url.map(str::to_owned),
        hint_code: hint_code.map(str::to_owned),
        unsupported_reason: unsupported_reason.map(str::to_owned),
    }
}

fn fastmail_oauth_suggestion() -> OAuthSuggestion {
    OAuthSuggestion {
        issuer: "https://api.fastmail.com".to_owned(),
        resource: Some("imap.fastmail.com".to_owned()),
        scopes: vec![
            SCOPE_MAIL_INTEROP.to_owned(),
            SCOPE_OFFLINE_ACCESS.to_owned(),
        ],
        read_write_scope: true,
    }
}

fn soverin_oauth_suggestion() -> OAuthSuggestion {
    OAuthSuggestion {
        issuer: "https://soverin.net".to_owned(),
        resource: None,
        scopes: vec![SCOPE_IMAP.to_owned(), SCOPE_OFFLINE_ACCESS.to_owned()],
        read_write_scope: true,
    }
}

fn comcast_split_result(email: &str, local: &str, domain: &str) -> DiscoveryResult {
    DiscoveryResult {
        kind: DiscoveryKind::SplitChoice,
        email: email.to_owned(),
        domain: domain.to_owned(),
        provider_id: "comcast".to_owned(),
        provider_name: "Comcast Xfinity Mail".to_owned(),
        source: DiscoverySource::Preset,
        imap: None,
        oauth: None,
        choices: vec![
            SplitChoiceOption {
                id: "comcast_xfinity".to_owned(),
                kind: DiscoveryKind::Password,
                provider_name: "Xfinity Mail".to_owned(),
                imap: Some(imap_suggestion(
                    "imap.comcast.net",
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                help_url: Some("https://connect.xfinity.com".to_owned()),
                hint_code: Some("comcast_xfinity".to_owned()),
            },
            SplitChoiceOption {
                id: "comcast_yahoo".to_owned(),
                kind: DiscoveryKind::AppPassword,
                provider_name: "Yahoo Mail (upgraded Xfinity)".to_owned(),
                imap: Some(imap_suggestion(
                    "imap.mail.yahoo.com",
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                help_url: Some("https://login.yahoo.com/account/security".to_owned()),
                hint_code: Some("yahoo_app_password".to_owned()),
            },
        ],
        help_url: Some(
            "https://www.xfinity.com/support/articles/yahoo-email-migration-overview".to_owned(),
        ),
        hint_code: Some("comcast_split".to_owned()),
        unsupported_reason: None,
    }
}

fn forwardemail_split_result(
    email: &str,
    local: &str,
    domain: &str,
    source: DiscoverySource,
) -> DiscoveryResult {
    DiscoveryResult {
        kind: DiscoveryKind::SplitChoice,
        email: email.to_owned(),
        domain: domain.to_owned(),
        provider_id: "forwardemail".to_owned(),
        provider_name: "ForwardEmail".to_owned(),
        source,
        imap: None,
        oauth: None,
        choices: vec![
            SplitChoiceOption {
                id: "forwardemail_paid".to_owned(),
                kind: DiscoveryKind::AppPassword,
                provider_name: "ForwardEmail (paid mailbox)".to_owned(),
                imap: Some(imap_suggestion(
                    "imap.forwardemail.net",
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                help_url: Some(
                    "https://forwardemail.net/en/faq#do-you-support-receiving-email-with-imap"
                        .to_owned(),
                ),
                hint_code: Some("forwardemail_paid".to_owned()),
            },
            SplitChoiceOption {
                id: "forwardemail_free".to_owned(),
                kind: DiscoveryKind::Forwarder,
                provider_name: "ForwardEmail (free forwarding)".to_owned(),
                imap: None,
                help_url: None,
                hint_code: Some("forwarder".to_owned()),
            },
        ],
        help_url: None,
        hint_code: Some("forwardemail_split".to_owned()),
        unsupported_reason: None,
    }
}

/// Curated Microsoft personal consumer domains and regional ccTLDs.
/// Never matches arbitrary vanity TLDs (e.g. `live.agency`).
#[must_use]
pub fn is_microsoft_consumer_domain(domain: &str) -> bool {
    matches!(
        domain,
        "outlook.com"
            | "hotmail.com"
            | "live.com"
            | "msn.com"
            | "windowslive.com"
            | "passport.com"
            | "outlook.co.uk"
            | "outlook.fr"
            | "outlook.de"
            | "outlook.es"
            | "outlook.it"
            | "outlook.jp"
            | "outlook.com.au"
            | "outlook.com.br"
            | "outlook.in"
            | "outlook.ca"
            | "outlook.nl"
            | "outlook.be"
            | "outlook.at"
            | "outlook.ch"
            | "outlook.dk"
            | "outlook.ie"
            | "outlook.pt"
            | "outlook.se"
            | "outlook.sa"
            | "outlook.co.id"
            | "outlook.co.il"
            | "outlook.co.th"
            | "outlook.com.ar"
            | "outlook.com.gr"
            | "outlook.com.tr"
            | "outlook.com.vn"
            | "outlook.cz"
            | "outlook.hu"
            | "outlook.kr"
            | "outlook.lv"
            | "outlook.my"
            | "outlook.ph"
            | "outlook.sg"
            | "outlook.sk"
            | "hotmail.co.uk"
            | "hotmail.fr"
            | "hotmail.de"
            | "hotmail.es"
            | "hotmail.it"
            | "hotmail.co.jp"
            | "hotmail.com.au"
            | "hotmail.com.br"
            | "hotmail.ca"
            | "hotmail.nl"
            | "hotmail.be"
            | "hotmail.ch"
            | "hotmail.dk"
            | "hotmail.fi"
            | "hotmail.no"
            | "hotmail.se"
            | "hotmail.co.za"
            | "hotmail.co.nz"
            | "hotmail.com.ar"
            | "hotmail.com.mx"
            | "hotmail.com.tr"
            | "hotmail.gr"
            | "hotmail.sg"
            | "live.co.uk"
            | "live.fr"
            | "live.de"
            | "live.it"
            | "live.nl"
            | "live.be"
            | "live.ca"
            | "live.com.au"
            | "live.com.mx"
            | "live.com.ar"
            | "live.com.pt"
            | "live.cn"
            | "live.dk"
            | "live.ie"
            | "live.jp"
            | "live.no"
            | "live.se"
            | "live.ru"
            | "live.at"
            | "live.cl"
            | "live.co.za"
            | "live.hk"
            | "live.in"
            | "live.com.sg"
    )
}

fn match_tier0_domain(
    email: &str,
    local: &str,
    domain: &str,
    microsoft_sign_in_offered: bool,
) -> Option<DiscoveryResult> {
    // Gmail / Googlemail
    if matches!(domain, "gmail.com" | "googlemail.com") {
        return Some(simple_result(
            DiscoveryKind::Gmail,
            DiscoverySource::Preset,
            email,
            domain,
            "gmail",
            "Gmail",
            Some(imap_suggestion(
                "imap.gmail.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://myaccount.google.com/apppasswords"),
            None,
            None,
        ));
    }

    // Microsoft personal consumer domains (dedicated Microsoft Graph lane; IMAP basic auth retired)
    if is_microsoft_consumer_domain(domain) {
        let (kind, unsupported_reason) = if microsoft_sign_in_offered {
            (DiscoveryKind::MicrosoftPersonal, None)
        } else {
            (DiscoveryKind::Microsoft, Some("microsoft_oauth_required"))
        };
        return Some(simple_result(
            kind,
            DiscoverySource::Preset,
            email,
            domain,
            "microsoft",
            "Microsoft Outlook",
            None,
            None,
            None,
            None,
            unsupported_reason,
        ));
    }

    // Apple iCloud Mail
    if matches!(domain, "icloud.com" | "me.com" | "mac.com") {
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "icloud",
            "iCloud Mail",
            Some(imap_suggestion(
                "imap.mail.me.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://account.apple.com"),
            Some("icloud_app_password"),
            None,
        ));
    }

    // Yahoo Japan (separate company: LY Corporation, distinct server & local-part login)
    if domain == "yahoo.co.jp" {
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "yahoo_jp",
            "Yahoo! Mail Japan",
            Some(imap_suggestion(
                "imap.mail.yahoo.co.jp",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::LocalPart,
                email,
                local,
            )),
            None,
            None,
            Some("generic_app_password"),
            None,
        ));
    }

    // Yahoo consumer & Yahoo-migrated ISPs (Cox, Frontier)
    if matches!(
        domain,
        "yahoo.com"
            | "ymail.com"
            | "rocketmail.com"
            | "myyahoo.com"
            | "yahoo.co.uk"
            | "yahoo.de"
            | "yahoo.fr"
            | "yahoo.ca"
            | "yahoo.com.au"
            | "yahoo.it"
            | "yahoo.es"
            | "yahoo.in"
            | "yahoo.co.in"
            | "yahoo.com.br"
            | "cox.net"
            | "frontier.com"
            | "frontiernet.net"
    ) {
        let (provider_id, provider_name) = match domain {
            "cox.net" => ("cox", "Cox Mail (Yahoo)"),
            "frontier.com" | "frontiernet.net" => ("frontier", "Frontier Mail (Yahoo)"),
            _ => ("yahoo", "Yahoo Mail"),
        };
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            provider_id,
            provider_name,
            Some(imap_suggestion(
                "imap.mail.yahoo.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://login.yahoo.com/account/security"),
            Some("yahoo_app_password"),
            None,
        ));
    }

    // AOL & Verizon
    if matches!(
        domain,
        "aol.com"
            | "aim.com"
            | "verizon.net"
            | "cs.com"
            | "compuserve.com"
            | "netscape.net"
            | "netscape.com"
    ) {
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "aol",
            if domain == "verizon.net" {
                "Verizon Mail (AOL)"
            } else {
                "AOL Mail"
            },
            Some(imap_suggestion(
                "imap.aol.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://login.aol.com/myaccount/security"),
            Some("aol_app_password"),
            None,
        ));
    }

    // AT&T (all 12 legacy & current domains) -> Secure Mail Key
    if matches!(
        domain,
        "att.net"
            | "sbcglobal.net"
            | "bellsouth.net"
            | "pacbell.net"
            | "ameritech.net"
            | "swbell.net"
            | "currently.com"
            | "flash.net"
            | "nvbell.net"
            | "prodigy.net"
            | "snet.net"
            | "wans.net"
    ) {
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "att",
            "AT&T Mail",
            Some(imap_suggestion(
                "imap.mail.att.net",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://www.att.com/support/article/email-support/KM1240308/"),
            Some("att_secure_mail_key"),
            None,
        ));
    }

    // Comcast / Xfinity split-brain (unmigrated Xfinity vs Yahoo-upgraded)
    if domain == "comcast.net" {
        return Some(comcast_split_result(email, local, domain));
    }

    // Sky UK (Yahoo-backed)
    if domain == "sky.com" {
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "sky_uk",
            "Sky Mail",
            Some(imap_suggestion(
                "imap.tools.sky.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://www.sky.com/help/articles/problems-accessing-sky-yahoo-mail"),
            Some("yahoo_app_password"),
            None,
        ));
    }

    // Rogers CA (Yahoo-backed, app passwords discontinued)
    if domain == "rogers.com" {
        return Some(simple_result(
            DiscoveryKind::Unsupported,
            DiscoverySource::Preset,
            email,
            domain,
            "rogers",
            "Rogers Mail",
            None,
            None,
            None,
            None,
            Some("rogers_no_app_passwords"),
        ));
    }

    // Charter / Spectrum (static-RSA-only TLS rejected by rustls)
    if matches!(
        domain,
        "spectrum.net" | "charter.net" | "twc.com" | "brighthouse.com" | "bresnan.net"
    ) || domain == "rr.com"
        || domain.ends_with(".rr.com")
    {
        return Some(simple_result(
            DiscoveryKind::Unsupported,
            DiscoverySource::Preset,
            email,
            domain,
            "spectrum",
            "Spectrum Mail",
            None,
            None,
            None,
            None,
            Some("spectrum_legacy_tls"),
        ));
    }

    // Fastmail (open public-client OAuth via CIMD/DCR + app password fallback)
    if matches!(
        domain,
        "fastmail.com"
            | "fastmail.fm"
            | "fastmail.us"
            | "fastmail.co.uk"
            | "fastmail.to"
            | "fastmail.jp"
            | "fastmail.de"
            | "fastmail.nl"
            | "fastmail.se"
            | "fastmail.es"
            | "fastmail.fr"
            | "fastmail.cn"
            | "fastmail.tw"
            | "fastmail.org"
            | "fastmail.net"
            | "messagingengine.com"
            | "sent.com"
            | "sent.at"
            | "sent.as"
            | "eml.cc"
            | "fmail.co.uk"
            | "mailbolt.com"
            | "pobox.com"
    ) {
        return Some(simple_result(
            DiscoveryKind::OauthAndPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "fastmail",
            "Fastmail",
            Some(imap_suggestion(
                "imap.fastmail.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            Some(fastmail_oauth_suggestion()),
            Some("https://app.fastmail.com/settings/security/apps"),
            Some("fastmail_plan_and_scope"),
            None,
        ));
    }

    // Zoho Mail personal domains (regional data centers)
    if let Some((imap_host, help_url)) = match domain {
        "zoho.com" | "zohomail.com" => Some(("imap.zoho.com", "https://mail.zoho.com")),
        "zoho.eu" | "zohomail.eu" => Some(("imap.zoho.eu", "https://mail.zoho.eu")),
        "zoho.in" | "zohomail.in" => Some(("imap.zoho.in", "https://mail.zoho.in")),
        "zoho.com.au" | "zohomail.com.au" => Some(("imap.zoho.com.au", "https://mail.zoho.com.au")),
        "zoho.jp" | "zohomail.jp" => Some(("imap.zoho.jp", "https://mail.zoho.jp")),
        "zoho.uk" | "zohomail.uk" => Some(("imap.zoho.uk", "https://mail.zoho.uk")),
        _ => None,
    } {
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "zoho",
            "Zoho Mail",
            Some(imap_suggestion(
                imap_host,
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some(help_url),
            Some("zoho_imap_and_plan"),
            None,
        ));
    }

    // GMX (DACH vs global)
    if matches!(domain, "gmx.net" | "gmx.de" | "gmx.at" | "gmx.ch") {
        return Some(simple_result(
            DiscoveryKind::Password,
            DiscoverySource::Preset,
            email,
            domain,
            "gmx",
            "GMX Mail",
            Some(imap_suggestion(
                "imap.gmx.net",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://hilfe.gmx.net/pop-imap/einschalten.html"),
            Some("gmx_webde_toggle"),
            None,
        ));
    }
    if matches!(
        domain,
        "gmx.com" | "gmx.us" | "gmx.co.uk" | "gmx.fr" | "gmx.es"
    ) {
        return Some(simple_result(
            DiscoveryKind::Password,
            DiscoverySource::Preset,
            email,
            domain,
            "gmx",
            "GMX Mail",
            Some(imap_suggestion(
                "imap.gmx.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://support.gmx.com/pop-imap/imap/index.html"),
            Some("gmx_webde_toggle"),
            None,
        ));
    }

    // WEB.DE (local-part username + IMAP toggle)
    if domain == "web.de" {
        return Some(simple_result(
            DiscoveryKind::Password,
            DiscoverySource::Preset,
            email,
            domain,
            "webde",
            "WEB.DE Mail",
            Some(imap_suggestion(
                "imap.web.de",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::LocalPart,
                email,
                local,
            )),
            None,
            Some("https://hilfe.web.de/pop-imap/einschalten.html"),
            Some("gmx_webde_toggle"),
            None,
        ));
    }

    // mail.com (requires Premium for IMAP + IMAP toggle)
    if matches!(
        domain,
        "mail.com"
            | "email.com"
            | "usa.com"
            | "post.com"
            | "techie.com"
            | "engineer.com"
            | "consultant.com"
            | "dr.com"
            | "writeme.com"
            | "cheerful.com"
            | "myself.com"
            | "iname.com"
            | "europe.com"
            | "asia.com"
            | "accountant.com"
            | "lawyer.com"
            | "musician.org"
            | "photographer.net"
    ) {
        return Some(simple_result(
            DiscoveryKind::Password,
            DiscoverySource::Preset,
            email,
            domain,
            "mail_com",
            "mail.com",
            Some(imap_suggestion(
                "imap.mail.com",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://support.mail.com/pop-imap/imap/index.html"),
            Some("mail_com_premium"),
            None,
        ));
    }

    // Proton Mail -> Local desktop Proton Mail Bridge (`127.0.0.1:1143 STARTTLS`)
    if matches!(
        domain,
        "proton.me" | "protonmail.com" | "protonmail.ch" | "pm.me"
    ) {
        return Some(simple_result(
            DiscoveryKind::ProtonBridge,
            DiscoverySource::Preset,
            email,
            domain,
            "proton",
            "Proton Mail",
            Some(imap_suggestion(
                PROTON_BRIDGE_HOST,
                PROTON_BRIDGE_PORT,
                TlsMode::StartTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            Some("https://proton.me/mail/bridge"),
            Some("proton_bridge"),
            None,
        ));
    }

    // Yandex Mail (two checkboxes + 2-3 hour app password activation delay)
    if matches!(
        domain,
        "yandex.com" | "yandex.ru" | "yandex.by" | "yandex.kz" | "yandex.ua" | "ya.ru"
    ) {
        let host = if domain == "ya.ru" {
            "imap.ya.ru"
        } else {
            "imap.yandex.com"
        };
        return Some(simple_result(
            DiscoveryKind::AppPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "yandex",
            "Yandex Mail",
            Some(imap_suggestion(
                host,
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::LocalPart,
                email,
                local,
            )),
            None,
            Some("https://id.yandex.com/security/app-passwords"),
            Some("yandex_wait"),
            None,
        ));
    }

    // Non-IMAP early-stop providers: Tuta, HEY, Rediffmail Free
    if matches!(
        domain,
        "tuta.com" | "tuta.io" | "tutanota.com" | "tutanota.de" | "tutamail.com" | "keemail.me"
    ) {
        return Some(simple_result(
            DiscoveryKind::Unsupported,
            DiscoverySource::Preset,
            email,
            domain,
            "tuta",
            "Tuta",
            None,
            None,
            None,
            None,
            Some("tuta_no_imap"),
        ));
    }
    if domain == "hey.com" {
        return Some(simple_result(
            DiscoveryKind::Unsupported,
            DiscoverySource::Preset,
            email,
            domain,
            "hey",
            "HEY",
            None,
            None,
            None,
            None,
            Some("hey_no_imap"),
        ));
    }
    if domain == "rediffmail.com" {
        return Some(simple_result(
            DiscoveryKind::Unsupported,
            DiscoverySource::Preset,
            email,
            domain,
            "rediffmail_free",
            "Rediffmail",
            None,
            None,
            None,
            None,
            Some("rediffmail_free_no_imap"),
        ));
    }

    // Forwarding / alias-only consumer domains
    if let Some((provider_id, provider_name)) = match domain {
        "duck.com" => Some(("duck", "DuckDuckGo Email Protection")),
        "privaterelay.appleid.com" => Some(("apple_hide_my_email", "Apple Hide My Email")),
        "mozmail.com" => Some(("firefox_relay", "Firefox Relay")),
        "simplelogin.com" | "simplelogin.co" | "simplelogin.fr" | "slmail.me" | "passmail.net"
        | "passmail.com" | "passinbox.com" | "passfwd.com" | "aleeas.com" | "8alias.com"
        | "8shield.net" | "dralias.com" => Some(("simplelogin", "SimpleLogin")),
        "anonaddy.com" | "anonaddy.me" | "addy.io" | "mailer.me" => Some(("addy", "addy.io")),
        _ => None,
    } {
        return Some(simple_result(
            DiscoveryKind::Forwarder,
            DiscoverySource::Preset,
            email,
            domain,
            provider_id,
            provider_name,
            None,
            None,
            None,
            Some("forwarder"),
            None,
        ));
    }

    // Soverin (open RFC 7591 DCR OAuth + password fallback)
    if domain == "soverin.net" {
        return Some(simple_result(
            DiscoveryKind::OauthAndPassword,
            DiscoverySource::Preset,
            email,
            domain,
            "soverin",
            "Soverin",
            Some(imap_suggestion(
                "imap.soverin.net",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            Some(soverin_oauth_suggestion()),
            None,
            Some("open_oauth"),
            None,
        ));
    }

    // Remaining US ISPs (Optimum, CenturyLink, EarthLink)
    if let Some((id, name, host, rule)) = match domain {
        "optimum.net" => Some((
            "optimum",
            "Optimum Mail",
            "mail.optimum.net",
            UsernameRule::LocalPart,
        )),
        "optonline.net" => Some((
            "optimum",
            "Optimum Mail",
            "mail.optonline.net",
            UsernameRule::LocalPart,
        )),
        "suddenlink.net" => Some((
            "suddenlink",
            "Suddenlink Mail",
            "imap.suddenlink.net",
            UsernameRule::FullEmail,
        )),
        "centurylink.net" | "myctl.net" | "embarqmail.com" | "centurytel.net" => Some((
            "centurylink",
            "CenturyLink Mail",
            "mail.centurylink.net",
            UsernameRule::FullEmail,
        )),
        "earthlink.net" | "mindspring.com" | "peoplepc.com" => Some((
            "earthlink",
            "EarthLink Mail",
            "imap.earthlink.net",
            UsernameRule::FullEmail,
        )),
        _ => None,
    } {
        return Some(simple_result(
            DiscoveryKind::Password,
            DiscoverySource::Preset,
            email,
            domain,
            id,
            name,
            Some(imap_suggestion(
                host,
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                rule,
                email,
                local,
            )),
            None,
            None,
            None,
            None,
        ));
    }

    // Privacy & indie consumer domains (note: Mailbox.org has NO public OAuth)
    if domain.starts_with("posteo.") {
        return Some(simple_result(
            DiscoveryKind::Password,
            DiscoverySource::Preset,
            email,
            domain,
            "posteo",
            "Posteo",
            Some(imap_suggestion(
                "posteo.de",
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            None,
            Some("optional_2fa_app_password"),
            None,
        ));
    }
    if let Some((kind, id, name, host, hint)) = match domain {
        "mailbox.org" => Some((
            DiscoveryKind::Password,
            "mailbox_org",
            "mailbox.org",
            "imap.mailbox.org",
            Some("optional_2fa_app_password"),
        )),
        "runbox.com" | "runbox.no" => Some((
            DiscoveryKind::Password,
            "runbox",
            "Runbox",
            "mail.runbox.com",
            Some("optional_2fa_app_password"),
        )),
        "startmail.com" => Some((
            DiscoveryKind::AppPassword,
            "startmail",
            "StartMail",
            "imap.startmail.com",
            Some("per_device_password"),
        )),
        "mailfence.com" => Some((
            DiscoveryKind::Password,
            "mailfence",
            "Mailfence",
            "imap.mailfence.com",
            Some("paid_imap_plan"),
        )),
        "ik.me" | "ikmail.com" | "etik.com" => Some((
            DiscoveryKind::AppPassword,
            "infomaniak",
            "Infomaniak Mail",
            "mail.infomaniak.com",
            Some("infomaniak_device_password"),
        )),
        "disroot.org" => Some((
            DiscoveryKind::Password,
            "disroot",
            "Disroot",
            "disroot.org",
            None,
        )),
        "riseup.net" => Some((
            DiscoveryKind::Password,
            "riseup",
            "Riseup",
            "mail.riseup.net",
            None,
        )),
        _ => None,
    } {
        return Some(simple_result(
            kind,
            DiscoverySource::Preset,
            email,
            domain,
            id,
            name,
            Some(imap_suggestion(
                host,
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                UsernameRule::FullEmail,
                email,
                local,
            )),
            None,
            None,
            hint,
            None,
        ));
    }

    // Tier 3 regional consumer providers
    if let Some((kind, id, name, host, rule, hint)) = match domain {
        "t-online.de" => Some((
            DiscoveryKind::AppPassword,
            "tonline",
            "T-Online",
            "secureimap.t-online.de",
            UsernameRule::FullEmail,
            Some("generic_app_password"),
        )),
        "orange.fr" | "wanadoo.fr" => Some((
            DiscoveryKind::AppPassword,
            "orange",
            "Orange Mail",
            "imap.orange.fr",
            UsernameRule::FullEmail,
            Some("generic_app_password"),
        )),
        "free.fr" => Some((
            DiscoveryKind::Password,
            "free_fr",
            "Free.fr",
            "imap.free.fr",
            UsernameRule::LocalPart,
            None,
        )),
        "laposte.net" => Some((
            DiscoveryKind::Password,
            "laposte",
            "LaPoste.net",
            "imap.laposte.net",
            UsernameRule::LocalPart,
            None,
        )),
        "libero.it" => Some((
            DiscoveryKind::Password,
            "libero",
            "Libero Mail",
            "imapmail.libero.it",
            UsernameRule::FullEmail,
            Some("optional_2fa_app_password"),
        )),
        "seznam.cz" | "email.cz" | "post.cz" => Some((
            DiscoveryKind::Password,
            "seznam",
            "Seznam Email",
            "imap.seznam.cz",
            UsernameRule::FullEmail,
            Some("optional_2fa_app_password"),
        )),
        "btinternet.com" | "btopenworld.com" => Some((
            DiscoveryKind::Password,
            "bt",
            "BT Mail",
            "mail.btinternet.com",
            UsernameRule::FullEmail,
            None,
        )),
        "virginmedia.com" | "ntlworld.com" | "blueyonder.co.uk" => Some((
            DiscoveryKind::AppPassword,
            "virgin_uk",
            "Virgin Media Mail",
            "imap.virginmedia.com",
            UsernameRule::FullEmail,
            Some("generic_app_password"),
        )),
        "telstra.com" | "bigpond.com" | "bigpond.net.au" => Some((
            DiscoveryKind::AppPassword,
            "telstra",
            "Telstra Mail",
            "imap.telstra.com",
            UsernameRule::FullEmail,
            Some("generic_app_password"),
        )),
        "naver.com" => Some((
            DiscoveryKind::AppPassword,
            "naver",
            "Naver Mail",
            "imap.naver.com",
            UsernameRule::LocalPart,
            Some("imap_toggle_and_app_password"),
        )),
        "daum.net" | "hanmail.net" => Some((
            DiscoveryKind::AppPassword,
            "daum",
            "Daum Mail",
            "imap.daum.net",
            UsernameRule::FullEmail,
            Some("imap_toggle_and_app_password"),
        )),
        "163.com" => Some((
            DiscoveryKind::AppPassword,
            "netease_163",
            "NetEase 163 Mail",
            "imap.163.com",
            UsernameRule::FullEmail,
            Some("imap_toggle_and_app_password"),
        )),
        "126.com" => Some((
            DiscoveryKind::AppPassword,
            "netease_126",
            "NetEase 126 Mail",
            "imap.126.com",
            UsernameRule::FullEmail,
            Some("imap_toggle_and_app_password"),
        )),
        "qq.com" | "foxmail.com" => Some((
            DiscoveryKind::AppPassword,
            "qq",
            "QQ Mail",
            "imap.qq.com",
            UsernameRule::FullEmail,
            Some("imap_toggle_and_app_password"),
        )),
        "mail.ru" | "inbox.ru" | "list.ru" | "bk.ru" => Some((
            DiscoveryKind::AppPassword,
            "mail_ru",
            "Mail.ru",
            "imap.mail.ru",
            UsernameRule::FullEmail,
            Some("generic_app_password"),
        )),
        _ => None,
    } {
        return Some(simple_result(
            kind,
            DiscoverySource::Preset,
            email,
            domain,
            id,
            name,
            Some(imap_suggestion(
                host,
                DEFAULT_IMPLICIT_TLS_PORT,
                TlsMode::ImplicitTls,
                rule,
                email,
                local,
            )),
            None,
            None,
            hint,
            None,
        ));
    }

    None
}

// ---------------------------------------------------------------------------
// Tier 1A: MX suffix routing for custom domains
// ---------------------------------------------------------------------------

fn host_matches_suffix(host: &str, suffix: &str) -> bool {
    host == suffix || host.ends_with(&format!(".{suffix}"))
}

fn match_mx_records(
    email: &str,
    local: &str,
    domain: &str,
    records: &[MxRecord],
    microsoft_sign_in_offered: bool,
) -> Option<DiscoveryResult> {
    for mx in records {
        let ex = mx.exchange.as_str();

        // Google Workspace
        if host_matches_suffix(ex, "google.com") || host_matches_suffix(ex, "googlemail.com") {
            return Some(simple_result(
                DiscoveryKind::Gmail,
                DiscoverySource::Mx,
                email,
                domain,
                "gmail",
                "Google Workspace",
                Some(imap_suggestion(
                    "imap.gmail.com",
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                None,
                Some("https://myaccount.google.com/apppasswords"),
                None,
                None,
            ));
        }

        // Microsoft 365 work/school MX
        if host_matches_suffix(ex, "mail.protection.outlook.com")
            || host_matches_suffix(ex, "outlook.com")
            || host_matches_suffix(ex, "mail.protection.outlook.de")
            || host_matches_suffix(ex, "mail.protection.office365.us")
        {
            let (kind, unsupported_reason) = if microsoft_sign_in_offered {
                (
                    DiscoveryKind::MicrosoftWork,
                    Some("microsoft_work_unsupported"),
                )
            } else {
                (DiscoveryKind::Microsoft, Some("microsoft_oauth_required"))
            };
            return Some(simple_result(
                kind,
                DiscoverySource::Mx,
                email,
                domain,
                "microsoft",
                "Microsoft 365",
                None,
                None,
                None,
                None,
                unsupported_reason,
            ));
        }

        // iCloud+ custom domain -> MUST prompt for primary @icloud.com login!
        if host_matches_suffix(ex, "mail.icloud.com") {
            return Some(simple_result(
                DiscoveryKind::AppPassword,
                DiscoverySource::Mx,
                email,
                domain,
                "icloud_custom_domain",
                "iCloud+ Custom Domain",
                Some(imap_suggestion(
                    "imap.mail.me.com",
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::EmptyPromptPrimary,
                    email,
                    local,
                )),
                None,
                Some("https://account.apple.com"),
                Some("icloud_custom_domain"),
                None,
            ));
        }

        // Fastmail custom domain -> 1-click OAuth or app password (primary login)
        if host_matches_suffix(ex, "messagingengine.com") {
            return Some(simple_result(
                DiscoveryKind::OauthAndPassword,
                DiscoverySource::Mx,
                email,
                domain,
                "fastmail",
                "Fastmail",
                Some(imap_suggestion(
                    "imap.fastmail.com",
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                Some(fastmail_oauth_suggestion()),
                Some("https://app.fastmail.com/settings/security/apps"),
                Some("fastmail_custom_domain"),
                None,
            ));
        }

        // Zoho custom domain -> regional `imappro.zoho.<dc>:993`!
        if let Some((imappro_host, help_url)) = zoho_imappro_from_mx(ex) {
            return Some(simple_result(
                DiscoveryKind::AppPassword,
                DiscoverySource::Mx,
                email,
                domain,
                "zoho_custom",
                "Zoho Mail",
                Some(imap_suggestion(
                    imappro_host,
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                None,
                Some(help_url),
                Some("zoho_imap_and_plan"),
                None,
            ));
        }

        // Proton custom domain -> local desktop Proton Mail Bridge
        if host_matches_suffix(ex, "protonmail.ch") {
            return Some(simple_result(
                DiscoveryKind::ProtonBridge,
                DiscoverySource::Mx,
                email,
                domain,
                "proton",
                "Proton Mail",
                Some(imap_suggestion(
                    PROTON_BRIDGE_HOST,
                    PROTON_BRIDGE_PORT,
                    TlsMode::StartTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                None,
                Some("https://proton.me/mail/bridge"),
                Some("proton_bridge"),
                None,
            ));
        }

        // Non-IMAP custom domains: Tuta & HEY
        if host_matches_suffix(ex, "tutanota.de") {
            return Some(simple_result(
                DiscoveryKind::Unsupported,
                DiscoverySource::Mx,
                email,
                domain,
                "tuta",
                "Tuta",
                None,
                None,
                None,
                None,
                Some("tuta_no_imap"),
            ));
        }
        if host_matches_suffix(ex, "app.hey.com") {
            return Some(simple_result(
                DiscoveryKind::Unsupported,
                DiscoverySource::Mx,
                email,
                domain,
                "hey",
                "HEY",
                None,
                None,
                None,
                None,
                Some("hey_no_imap"),
            ));
        }

        // Charter / Spectrum custom MX
        if host_matches_suffix(ex, "charter.net")
            || host_matches_suffix(ex, "charter.com")
            || host_matches_suffix(ex, "spectrum.net")
        {
            return Some(simple_result(
                DiscoveryKind::Unsupported,
                DiscoverySource::Mx,
                email,
                domain,
                "spectrum",
                "Spectrum Mail",
                None,
                None,
                None,
                None,
                Some("spectrum_legacy_tls"),
            ));
        }

        // Forwarding / alias-only MX services
        if host_matches_suffix(ex, "mx.cloudflare.net") {
            return Some(simple_result(
                DiscoveryKind::Forwarder,
                DiscoverySource::Mx,
                email,
                domain,
                "cloudflare_routing",
                "Cloudflare Email Routing",
                None,
                None,
                None,
                Some("forwarder"),
                None,
            ));
        }
        if host_matches_suffix(ex, "simplelogin.co") {
            return Some(simple_result(
                DiscoveryKind::Forwarder,
                DiscoverySource::Mx,
                email,
                domain,
                "simplelogin",
                "SimpleLogin",
                None,
                None,
                None,
                Some("forwarder"),
                None,
            ));
        }
        if host_matches_suffix(ex, "anonaddy.me") || host_matches_suffix(ex, "addy.io") {
            return Some(simple_result(
                DiscoveryKind::Forwarder,
                DiscoverySource::Mx,
                email,
                domain,
                "addy",
                "addy.io",
                None,
                None,
                None,
                Some("forwarder"),
                None,
            ));
        }
        if host_matches_suffix(ex, "improvmx.com") {
            return Some(simple_result(
                DiscoveryKind::Forwarder,
                DiscoverySource::Mx,
                email,
                domain,
                "improvmx",
                "ImprovMX",
                None,
                None,
                None,
                Some("forwarder"),
                None,
            ));
        }

        // ForwardEmail (Free forwarding vs Paid Enhanced Protection IMAP)
        if host_matches_suffix(ex, "forwardemail.net") {
            return Some(forwardemail_split_result(
                email,
                local,
                domain,
                DiscoverySource::Mx,
            ));
        }

        // Soverin custom domain -> OAuth DCR + password
        if host_matches_suffix(ex, "soverin.net") {
            return Some(simple_result(
                DiscoveryKind::OauthAndPassword,
                DiscoverySource::Mx,
                email,
                domain,
                "soverin",
                "Soverin",
                Some(imap_suggestion(
                    "imap.soverin.net",
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                Some(soverin_oauth_suggestion()),
                None,
                Some("open_oauth"),
                None,
            ));
        }

        // Amazon WorkMail (`inbound-smtp.<region>.amazonaws.com`)
        if let Some(region) = ex
            .strip_prefix("inbound-smtp.")
            .and_then(|rest| rest.strip_suffix(".amazonaws.com"))
            && !region.is_empty()
            && region
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            let host = format!("imap.mail.{region}.awsapps.com");
            return Some(simple_result(
                DiscoveryKind::Password,
                DiscoverySource::Mx,
                email,
                domain,
                "workmail",
                "Amazon WorkMail",
                Some(imap_suggestion(
                    &host,
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                None,
                None,
                None,
                None,
            ));
        }

        // Hosted-domain & privacy/indie MX suffix table
        if let Some((kind, id, name, host, hint)) = match_hosted_mx_suffix(ex) {
            return Some(simple_result(
                kind,
                DiscoverySource::Mx,
                email,
                domain,
                id,
                name,
                Some(imap_suggestion(
                    host,
                    DEFAULT_IMPLICIT_TLS_PORT,
                    TlsMode::ImplicitTls,
                    UsernameRule::FullEmail,
                    email,
                    local,
                )),
                None,
                None,
                hint,
                None,
            ));
        }
    }
    None
}

fn zoho_imappro_from_mx(ex: &str) -> Option<(&'static str, &'static str)> {
    if host_matches_suffix(ex, "zoho.com") {
        Some(("imappro.zoho.com", "https://mail.zoho.com"))
    } else if host_matches_suffix(ex, "zoho.eu") {
        Some(("imappro.zoho.eu", "https://mail.zoho.eu"))
    } else if host_matches_suffix(ex, "zoho.in") {
        Some(("imappro.zoho.in", "https://mail.zoho.in"))
    } else if host_matches_suffix(ex, "zoho.com.au") {
        Some(("imappro.zoho.com.au", "https://mail.zoho.com.au"))
    } else if host_matches_suffix(ex, "zoho.jp") {
        Some(("imappro.zoho.jp", "https://mail.zoho.jp"))
    } else if host_matches_suffix(ex, "zoho.uk") {
        Some(("imappro.zoho.uk", "https://mail.zoho.uk"))
    } else if host_matches_suffix(ex, "zoho.sa") {
        Some(("imappro.zoho.sa", "https://mail.zoho.sa"))
    } else if host_matches_suffix(ex, "zohocloud.ca") {
        Some(("imappro.zohocloud.ca", "https://mail.zohocloud.ca"))
    } else {
        None
    }
}

fn match_hosted_mx_suffix(
    ex: &str,
) -> Option<(
    DiscoveryKind,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
)> {
    if host_matches_suffix(ex, "migadu.com") {
        return Some((
            DiscoveryKind::Password,
            "migadu",
            "Migadu",
            "imap.migadu.com",
            None,
        ));
    }
    if ex == "mailserver.purelymail.com" || host_matches_suffix(ex, "purelymail.com") {
        return Some((
            DiscoveryKind::Password,
            "purelymail",
            "Purelymail",
            "imap.purelymail.com",
            Some("optional_2fa_app_password"),
        ));
    }
    if host_matches_suffix(ex, "mailbox.org") {
        return Some((
            DiscoveryKind::Password,
            "mailbox_org",
            "mailbox.org",
            "imap.mailbox.org",
            Some("optional_2fa_app_password"),
        ));
    }
    if host_matches_suffix(ex, "titan.email") {
        return Some((
            DiscoveryKind::Password,
            "titan",
            "Titan Email",
            "imap.titan.email",
            Some("titan_enable_apps"),
        ));
    }
    if host_matches_suffix(ex, "privateemail.com") {
        return Some((
            DiscoveryKind::Password,
            "namecheap",
            "Namecheap Private Email",
            "mail.privateemail.com",
            Some("optional_2fa_app_password"),
        ));
    }
    if host_matches_suffix(ex, "emailsrvr.com") {
        return Some((
            DiscoveryKind::Password,
            "rackspace",
            "Rackspace Email",
            "secure.emailsrvr.com",
            Some("optional_2fa_app_password"),
        ));
    }
    if host_matches_suffix(ex, "b.hostedemail.com") {
        return Some((
            DiscoveryKind::Password,
            "hover",
            "Hover / OpenSRS Email",
            "mail.b.hostedemail.com",
            None,
        ));
    }
    if host_matches_suffix(ex, "hostedemail.com") {
        return Some((
            DiscoveryKind::Password,
            "hover",
            "Hover / OpenSRS Email",
            "mail.hover.com",
            None,
        ));
    }
    if host_matches_suffix(ex, "ionos.de") || host_matches_suffix(ex, "kundenserver.de") {
        return Some((
            DiscoveryKind::Password,
            "ionos",
            "IONOS Mail",
            "imap.ionos.de",
            None,
        ));
    }
    if host_matches_suffix(ex, "ionos.co.uk") {
        return Some((
            DiscoveryKind::Password,
            "ionos",
            "IONOS Mail",
            "imap.ionos.co.uk",
            None,
        ));
    }
    if host_matches_suffix(ex, "ionos.fr") {
        return Some((
            DiscoveryKind::Password,
            "ionos",
            "IONOS Mail",
            "imap.ionos.fr",
            None,
        ));
    }
    if host_matches_suffix(ex, "ionos.es") {
        return Some((
            DiscoveryKind::Password,
            "ionos",
            "IONOS Mail",
            "imap.ionos.es",
            None,
        ));
    }
    if host_matches_suffix(ex, "ionos.com") || host_matches_suffix(ex, "perfora.net") {
        return Some((
            DiscoveryKind::Password,
            "ionos",
            "IONOS Mail",
            "imap.ionos.com",
            None,
        ));
    }
    if host_matches_suffix(ex, "dreamhost.com") {
        return Some((
            DiscoveryKind::Password,
            "dreamhost",
            "DreamHost Mail",
            "imap.dreamhost.com",
            None,
        ));
    }
    if host_matches_suffix(ex, "mail.ovh.net") {
        return Some((
            DiscoveryKind::Password,
            "ovh",
            "OVHcloud Mail",
            "ssl0.ovh.net",
            None,
        ));
    }
    if host_matches_suffix(ex, "mail.gandi.net") {
        return Some((
            DiscoveryKind::Password,
            "gandi",
            "Gandi Mail",
            "mail.gandi.net",
            None,
        ));
    }
    if host_matches_suffix(ex, "infomaniak.ch") {
        return Some((
            DiscoveryKind::AppPassword,
            "infomaniak",
            "Infomaniak Mail",
            "mail.infomaniak.com",
            Some("infomaniak_device_password"),
        ));
    }
    if host_matches_suffix(ex, "yandex.net") || host_matches_suffix(ex, "yandex.ru") {
        return Some((
            DiscoveryKind::AppPassword,
            "yandex",
            "Yandex 360 Mail",
            "imap.yandex.com",
            Some("yandex_wait"),
        ));
    }
    if host_matches_suffix(ex, "runbox.com") {
        return Some((
            DiscoveryKind::Password,
            "runbox",
            "Runbox",
            "mail.runbox.com",
            Some("optional_2fa_app_password"),
        ));
    }
    if host_matches_suffix(ex, "mailfence.com") {
        return Some((
            DiscoveryKind::Password,
            "mailfence",
            "Mailfence",
            "imap.mailfence.com",
            Some("paid_imap_plan"),
        ));
    }
    if host_matches_suffix(ex, "startmail.com") {
        return Some((
            DiscoveryKind::AppPassword,
            "startmail",
            "StartMail",
            "imap.startmail.com",
            Some("per_device_password"),
        ));
    }
    if host_matches_suffix(ex, "yahoodns.net") {
        return Some((
            DiscoveryKind::AppPassword,
            "yahoo",
            "Yahoo Mail",
            "imap.mail.yahoo.com",
            Some("yahoo_app_password"),
        ));
    }
    None
}

// ---------------------------------------------------------------------------
// Tier 1B: RFC 6186 SRV discovery (`_imaps._tcp` / `_imap._tcp`)
// ---------------------------------------------------------------------------

fn is_safe_remote_imap_host(raw: &str) -> Option<String> {
    let host = validate_imap_host(raw).ok()?;
    if is_loopback_host(&host) {
        return None;
    }
    if let Ok(ip) = host.parse::<IpAddr>()
        && classify_unusable_ip(ip).is_some()
    {
        return None;
    }
    if !host.contains('.') {
        return None;
    }
    Some(host)
}

fn probe_srv_candidate(domain: &str, net: &dyn DiscoveryNet) -> Option<(String, u16, TlsMode)> {
    let imaps_name = format!("_imaps._tcp.{domain}");
    match net.lookup_srv(&imaps_name) {
        SrvLookupOutcome::Records(records) => {
            for rec in records {
                if let Some(host) = is_safe_remote_imap_host(&rec.target) {
                    return Some((host, rec.port, TlsMode::ImplicitTls));
                }
            }
        }
        SrvLookupOutcome::Disabled => {
            // Explicit `.` / port-0 sentinel means IMAPS is disabled; fall through to check `_imap`.
        }
        SrvLookupOutcome::Empty => {}
    }

    let imap_name = format!("_imap._tcp.{domain}");
    if let SrvLookupOutcome::Records(records) = net.lookup_srv(&imap_name) {
        for rec in records {
            if let Some(host) = is_safe_remote_imap_host(&rec.target) {
                return Some((host, rec.port, TlsMode::StartTls));
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Tier 2A: IETF PACC (`draft-ietf-mailmaint-pacc-04`)
// ---------------------------------------------------------------------------

fn parse_pacc_txt_sha256(txt_records: &[String]) -> Option<Vec<u8>> {
    for raw in txt_records {
        let mut is_pacc = false;
        let mut digest_val: Option<&str> = None;
        for part in raw.split(';') {
            let trimmed = part.trim();
            if let Some((k, v)) = trimmed.split_once('=') {
                let k = k.trim();
                let v = v.trim();
                if k.eq_ignore_ascii_case("v") && v.eq_ignore_ascii_case("pacc1") {
                    is_pacc = true;
                } else if k.eq_ignore_ascii_case("h") {
                    digest_val = Some(v);
                }
            }
        }
        if is_pacc
            && let Some(h) = digest_val
            && let Some(bytes) = decode_pacc_sha256(h)
        {
            return Some(bytes);
        }
    }
    None
}

fn decode_pacc_sha256(raw: &str) -> Option<Vec<u8>> {
    let stripped = raw
        .strip_prefix("sha256:")
        .or_else(|| raw.strip_prefix("SHA256:"))
        .unwrap_or(raw)
        .trim();
    // Accept 64-char hex or base64/base64url 32-byte digest.
    if stripped.len() == 64 && stripped.bytes().all(|b| b.is_ascii_hexdigit()) {
        let mut out = Vec::with_capacity(32);
        for chunk in stripped.as_bytes().chunks_exact(2) {
            let s = std::str::from_utf8(chunk).ok()?;
            out.push(u8::from_str_radix(s, 16).ok()?);
        }
        return Some(out);
    }
    decode_base64_any(stripped).filter(|b| b.len() == 32)
}

fn decode_base64_any(input: &str) -> Option<Vec<u8>> {
    let mut vals = Vec::with_capacity(input.len());
    for b in input.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => continue,
            _ => return None,
        };
        vals.push(v);
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    let mut i = 0;
    while i + 1 < vals.len() {
        let a = vals[i];
        let b = vals[i + 1];
        out.push((a << 2) | (b >> 4));
        if i + 2 < vals.len() {
            let c = vals[i + 2];
            out.push((b << 4) | (c >> 2));
            if i + 3 < vals.len() {
                let d = vals[i + 3];
                out.push((c << 6) | d);
            }
        }
        i += 4;
    }
    Some(out)
}

fn probe_pacc(
    email: &str,
    _local: &str,
    domain: &str,
    net: &dyn DiscoveryNet,
) -> Option<DiscoveryResult> {
    let txt = net.lookup_txt(&format!("_ua-auto-config.{domain}"));
    let expected_sha256 = parse_pacc_txt_sha256(&txt)?;
    let url = format!("https://ua-auto-config.{domain}/.well-known/user-agent-configuration.json");
    let req = HttpRequest::get(url)
        .with_timeout(HTTP_TIMEOUT)
        .with_max_body_bytes(AUTOCONFIG_MAX_BYTES);
    let resp = net.http().send(&req).ok()?;
    if resp.status != 200 {
        return None;
    }
    let actual_sha256 = Sha256::digest(&resp.body);
    if actual_sha256.as_slice() != expected_sha256.as_slice() {
        return None;
    }
    let doc: Value = serde_json::from_slice(&resp.body).ok()?;
    let imap = extract_pacc_imap(&doc, email)?;
    let issuer = extract_pacc_oauth_issuer(&doc);
    let oauth = issuer.and_then(|iss| verify_open_oauth_issuer(&iss, &imap.host, net.http()));
    let provider_name = doc
        .get("displayName")
        .or_else(|| doc.get("name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 80)
        .unwrap_or(&imap.host)
        .to_owned();
    let kind = if oauth.is_some() {
        DiscoveryKind::OauthAndPassword
    } else {
        DiscoveryKind::Password
    };
    let hint_code = oauth.as_ref().map(|_| "open_oauth".to_owned());
    Some(DiscoveryResult {
        kind,
        email: email.to_owned(),
        domain: domain.to_owned(),
        provider_id: if oauth.is_some() {
            "pacc_oauth".to_owned()
        } else {
            "pacc".to_owned()
        },
        provider_name,
        source: DiscoverySource::Pacc,
        imap: Some(imap),
        oauth,
        choices: Vec::new(),
        help_url: None,
        hint_code,
        unsupported_reason: None,
    })
}

fn extract_pacc_imap(doc: &Value, email: &str) -> Option<ImapSuggestion> {
    let services = doc.get("services")?;
    let mut best: Option<(u8, ImapSuggestion)> = None;

    let mut consider = |kind: &str, obj: &serde_json::Map<String, Value>| {
        let tls_mode = match kind.to_ascii_lowercase().as_str() {
            "imaps" => TlsMode::ImplicitTls,
            "imap" => TlsMode::StartTls,
            _ => return,
        };
        let Some(raw_host) = obj
            .get("hostname")
            .or_else(|| obj.get("host"))
            .and_then(Value::as_str)
        else {
            return;
        };
        let Some(host) = is_safe_remote_imap_host(raw_host) else {
            return;
        };
        let port = obj
            .get("port")
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok())
            .filter(|&p| p > 0)
            .unwrap_or_else(|| tls_mode.default_port());
        let rank = if tls_mode == TlsMode::ImplicitTls {
            0
        } else {
            1
        };
        if best.as_ref().is_none_or(|(r, _)| rank < *r) {
            best = Some((
                rank,
                ImapSuggestion {
                    host,
                    port,
                    tls_mode,
                    username: email.to_owned(),
                    username_required_override: false,
                },
            ));
        }
    };

    if let Some(arr) = services.as_array() {
        for entry in arr {
            if let Some(obj) = entry.as_object()
                && let Some(kind) = obj
                    .get("type")
                    .or_else(|| obj.get("protocol"))
                    .and_then(Value::as_str)
            {
                consider(kind, obj);
            }
        }
    } else if let Some(map) = services.as_object() {
        for (key, val) in map {
            if let Some(obj) = val.as_object() {
                consider(key, obj);
            }
        }
    }
    best.map(|(_, s)| s)
}

fn extract_pacc_oauth_issuer(doc: &Value) -> Option<String> {
    let auth = doc.get("authentication").and_then(Value::as_object)?;
    for key in ["oauth-public", "oauthPublic", "oauth"] {
        if let Some(issuer) = auth
            .get(key)
            .and_then(|v| v.get("issuer"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| validate_https_url(s).is_ok())
        {
            return Some(issuer.to_owned());
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Tier 2B: Domain-hosted Autoconfig XML (WITHOUT `?emailaddress=`)
// ---------------------------------------------------------------------------

fn probe_autoconfig_xml(
    email: &str,
    local: &str,
    domain: &str,
    net: &dyn DiscoveryNet,
) -> Option<ImapSuggestion> {
    let urls = [
        format!("https://autoconfig.{domain}/mail/config-v1.1.xml"),
        format!("https://{domain}/.well-known/autoconfig/mail/config-v1.1.xml"),
        format!("https://autoconfig.{domain}/.well-known/client-autoconfig.xml"),
    ];
    for url in urls {
        let req = HttpRequest::get(url)
            .with_header("Accept", "application/xml, text/xml;q=0.9")
            .with_timeout(HTTP_TIMEOUT)
            .with_max_body_bytes(AUTOCONFIG_MAX_BYTES);
        let Ok(HttpResponse {
            status: 200, body, ..
        }) = net.http().send(&req)
        else {
            continue;
        };
        let Ok(xml) = std::str::from_utf8(&body) else {
            continue;
        };
        if let Some(suggestion) = parse_autoconfig_imap_xml(xml, email, local) {
            return Some(suggestion);
        }
    }
    None
}

/// Strictly parse `<incomingServer type="imap">...</incomingServer>` from an
/// Autoconfig v1.1 XML document without third-party XML crates.
/// Refuses plaintext (`plain`) servers and loopback/RFC1918/unusable hosts.
pub fn parse_autoconfig_imap_xml(xml: &str, email: &str, local: &str) -> Option<ImapSuggestion> {
    let mut best: Option<(u8, ImapSuggestion)> = None;
    let mut cursor = xml;
    while let Some(start) = find_ascii_ci(cursor, "<incomingserver") {
        let after_open = &cursor[start..];
        let tag_end = after_open.find('>')?;
        let open_tag = &after_open[..tag_end];
        let rest = &after_open[tag_end + 1..];
        let close = find_ascii_ci(rest, "</incomingserver>")?;
        let block = &rest[..close];
        cursor = &rest[close + "</incomingserver>".len()..];

        let is_imap = open_tag.to_ascii_lowercase().contains("type=\"imap\"")
            || open_tag.to_ascii_lowercase().contains("type='imap'");
        if !is_imap {
            continue;
        }
        let Some(raw_host) = xml_tag_text(block, "hostname") else {
            continue;
        };
        let Some(host) = is_safe_remote_imap_host(&raw_host) else {
            continue;
        };
        let raw_socket = xml_tag_text(block, "socketType")
            .unwrap_or_default()
            .to_ascii_uppercase();
        let (tls_mode, rank) = match raw_socket.as_str() {
            "SSL" | "TLS" => (TlsMode::ImplicitTls, 0u8),
            "STARTTLS" => (TlsMode::StartTls, 1u8),
            _ => continue,
        };
        let port = xml_tag_text(block, "port")
            .and_then(|p| p.trim().parse::<u16>().ok())
            .filter(|&p| p > 0)
            .unwrap_or_else(|| tls_mode.default_port());
        let raw_user = xml_tag_text(block, "username").unwrap_or_default();
        let username = match raw_user.trim() {
            "%EMAILLOCALPART%" => local.to_owned(),
            "" | "%EMAILADDRESS%" => email.to_owned(),
            other if !other.contains('%') => other.to_owned(),
            _ => email.to_owned(),
        };
        if best.as_ref().is_none_or(|(r, _)| rank < *r) {
            best = Some((
                rank,
                ImapSuggestion {
                    host,
                    port,
                    tls_mode,
                    username,
                    username_required_override: false,
                },
            ));
        }
    }
    best.map(|(_, s)| s)
}

fn find_ascii_ci(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || n.len() > h.len() {
        return None;
    }
    h.windows(n.len()).position(|w| w.eq_ignore_ascii_case(n))
}

fn xml_tag_text(block: &str, tag: &str) -> Option<String> {
    let open_prefix = format!("<{tag}");
    let start = find_ascii_ci(block, &open_prefix)?;
    let after = &block[start + open_prefix.len()..];
    // Ensure we matched the full element name (followed by `>`, `/`, or whitespace).
    let first = after.as_bytes().first().copied()?;
    if !matches!(first, b'>' | b'/' | b' ' | b'\t' | b'\r' | b'\n') {
        return None;
    }
    let gt = after.find('>')?;
    if after[..gt].trim_end().ends_with('/') {
        return None;
    }
    let content = &after[gt + 1..];
    let close_tag = format!("</{tag}>");
    let end = find_ascii_ci(content, &close_tag)?;
    let raw = content[..end].trim();
    if raw.is_empty() {
        return None;
    }
    Some(decode_basic_xml_entities(raw))
}

fn decode_basic_xml_entities(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

// ---------------------------------------------------------------------------
// Tier 2C: Open public-client OAuth verification (Stalwart / mailmaint)
// ---------------------------------------------------------------------------

fn probe_open_oauth_for_host(
    imap_host: &str,
    domain: &str,
    http: &dyn OAuthHttpClient,
) -> Option<OAuthSuggestion> {
    let candidates = [format!("https://{imap_host}"), format!("https://{domain}")];
    for issuer in candidates {
        if let Some(oauth) = verify_open_oauth_issuer(&issuer, imap_host, http) {
            return Some(oauth);
        }
    }
    None
}

fn verify_open_oauth_issuer(
    issuer: &str,
    imap_host: &str,
    http: &dyn OAuthHttpClient,
) -> Option<OAuthSuggestion> {
    let meta: AuthorizationServerMetadata = discover_authorization_server(http, issuer).ok()?;
    if !supports_open_public_imap_oauth(&meta, imap_host) {
        return None;
    }
    let scopes = select_mail_oauth_scopes(&meta)?;
    let resource = matched_imap_resource(&meta, imap_host);
    Some(OAuthSuggestion {
        issuer: meta.issuer,
        resource,
        scopes,
        read_write_scope: true,
    })
}

/// Convert a [`SsrfFetchError`] to unused check helper for future extensions.
#[allow(dead_code)]
fn _assert_ssrf_err(_: SsrfFetchError) {}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_dns::SrvRecord;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    struct FakeNet {
        mx: BTreeMap<String, Vec<MxRecord>>,
        srv: BTreeMap<String, SrvLookupOutcome>,
        txt: BTreeMap<String, Vec<String>>,
        http: FakeHttp,
    }

    struct FakeHttp {
        routes: BTreeMap<String, HttpResponse>,
        seen_urls: Mutex<Vec<String>>,
    }

    impl FakeNet {
        fn empty() -> Self {
            Self {
                mx: BTreeMap::new(),
                srv: BTreeMap::new(),
                txt: BTreeMap::new(),
                http: FakeHttp {
                    routes: BTreeMap::new(),
                    seen_urls: Mutex::new(Vec::new()),
                },
            }
        }
    }

    impl OAuthHttpClient for FakeHttp {
        fn send(&self, req: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            self.seen_urls.lock().unwrap().push(req.url.clone());
            self.routes
                .get(&req.url)
                .cloned()
                .ok_or(SsrfFetchError::Connect)
        }
    }

    impl DiscoveryNet for FakeNet {
        fn lookup_mx(&self, domain: &str) -> Vec<MxRecord> {
            self.mx.get(domain).cloned().unwrap_or_default()
        }

        fn lookup_srv(&self, qname: &str) -> SrvLookupOutcome {
            self.srv
                .get(qname)
                .cloned()
                .unwrap_or(SrvLookupOutcome::Empty)
        }

        fn lookup_txt(&self, qname: &str) -> Vec<String> {
            self.txt.get(qname).cloned().unwrap_or_default()
        }

        fn http(&self) -> &dyn OAuthHttpClient {
            &self.http
        }
    }

    fn mx(exchange: &str) -> Vec<MxRecord> {
        vec![MxRecord {
            preference: 10,
            exchange: exchange.to_owned(),
        }]
    }

    #[test]
    fn tier0_presets_cover_major_consumer_isp_bridge_unsupported_and_forwarder_domains() {
        let net = FakeNet::empty();

        let gmail = discover_email_with("alice@gmail.com", &net).unwrap();
        assert_eq!(gmail.kind, DiscoveryKind::Gmail);

        let icloud = discover_email_with("alice@icloud.com", &net).unwrap();
        assert_eq!(icloud.kind, DiscoveryKind::AppPassword);
        assert_eq!(icloud.imap.as_ref().unwrap().host, "imap.mail.me.com");

        let att = discover_email_with("alice@sbcglobal.net", &net).unwrap();
        assert_eq!(att.provider_id, "att");
        assert_eq!(att.imap.as_ref().unwrap().host, "imap.mail.att.net");

        let comcast = discover_email_with("alice@comcast.net", &net).unwrap();
        assert_eq!(comcast.kind, DiscoveryKind::SplitChoice);
        assert_eq!(comcast.choices.len(), 2);

        let spectrum = discover_email_with("alice@nyc.rr.com", &net).unwrap();
        assert_eq!(spectrum.kind, DiscoveryKind::Unsupported);
        assert_eq!(
            spectrum.unsupported_reason.as_deref(),
            Some("spectrum_legacy_tls")
        );

        let rogers = discover_email_with("alice@rogers.com", &net).unwrap();
        assert_eq!(rogers.kind, DiscoveryKind::Unsupported);
        assert_eq!(
            rogers.unsupported_reason.as_deref(),
            Some("rogers_no_app_passwords")
        );

        let fastmail = discover_email_with("alice@fastmail.com", &net).unwrap();
        assert_eq!(fastmail.kind, DiscoveryKind::OauthAndPassword);
        assert_eq!(
            fastmail.oauth.as_ref().unwrap().issuer,
            "https://api.fastmail.com"
        );
        assert!(fastmail.oauth.as_ref().unwrap().read_write_scope);

        let proton = discover_email_with("alice@proton.me", &net).unwrap();
        assert_eq!(proton.kind, DiscoveryKind::ProtonBridge);
        assert_eq!(proton.imap.as_ref().unwrap().host, "127.0.0.1");
        assert_eq!(proton.imap.as_ref().unwrap().port, 1143);
        assert_eq!(proton.imap.as_ref().unwrap().tls_mode, TlsMode::StartTls);

        let yandex = discover_email_with("alice@yandex.com", &net).unwrap();
        assert_eq!(yandex.imap.as_ref().unwrap().username, "alice");
        assert_eq!(yandex.hint_code.as_deref(), Some("yandex_wait"));

        let webde = discover_email_with("alice@web.de", &net).unwrap();
        assert_eq!(webde.imap.as_ref().unwrap().username, "alice");

        let tuta = discover_email_with("alice@tuta.com", &net).unwrap();
        assert_eq!(tuta.kind, DiscoveryKind::Unsupported);
        assert_eq!(tuta.unsupported_reason.as_deref(), Some("tuta_no_imap"));

        let hey = discover_email_with("alice@hey.com", &net).unwrap();
        assert_eq!(hey.kind, DiscoveryKind::Unsupported);
        assert_eq!(hey.unsupported_reason.as_deref(), Some("hey_no_imap"));

        let duck = discover_email_with("alice@duck.com", &net).unwrap();
        assert_eq!(duck.kind, DiscoveryKind::Forwarder);

        let mailbox_org = discover_email_with("alice@mailbox.org", &net).unwrap();
        assert_eq!(mailbox_org.kind, DiscoveryKind::Password);
        assert!(mailbox_org.oauth.is_none());

        // Zero HTTP requests made for any Tier 0 domain.
        assert!(net.http.seen_urls.lock().unwrap().is_empty());
    }

    #[test]
    fn tier1_mx_routes_custom_domains_accurately_including_icloud_zoho_imappro_and_forwarders() {
        let mut net = FakeNet::empty();
        net.mx
            .insert("heydingus.example".into(), mx("mx01.mail.icloud.com"));
        net.mx.insert("leptos.example".into(), mx("mx.zoho.eu"));
        net.mx
            .insert("fast.example".into(), mx("in1-smtp.messagingengine.com"));
        net.mx
            .insert("cf.example".into(), mx("route1.mx.cloudflare.net"));
        net.mx
            .insert("fe.example".into(), mx("mx1.forwardemail.net"));
        net.mx.insert("pm.example".into(), mx("mail.protonmail.ch"));
        net.mx.insert(
            "work.example".into(),
            mx("inbound-smtp.us-west-2.amazonaws.com"),
        );

        // iCloud+ custom domain leaves username blank and asks for primary @icloud.com login.
        let icloud = discover_email_with("jarrod@heydingus.example", &net).unwrap();
        assert_eq!(icloud.provider_id, "icloud_custom_domain");
        assert_eq!(icloud.imap.as_ref().unwrap().host, "imap.mail.me.com");
        assert_eq!(icloud.imap.as_ref().unwrap().username, "");
        assert!(icloud.imap.as_ref().unwrap().username_required_override);

        // Zoho custom domain routes to regional `imappro.zoho.eu`.
        let zoho = discover_email_with("dev@leptos.example", &net).unwrap();
        assert_eq!(zoho.provider_id, "zoho_custom");
        assert_eq!(zoho.imap.as_ref().unwrap().host, "imappro.zoho.eu");

        // Fastmail custom domain unlocks 1-click OAuth.
        let fm = discover_email_with("me@fast.example", &net).unwrap();
        assert_eq!(fm.kind, DiscoveryKind::OauthAndPassword);
        assert_eq!(fm.imap.as_ref().unwrap().host, "imap.fastmail.com");

        // Cloudflare Email Routing is flagged as a forwarder.
        let cf = discover_email_with("me@cf.example", &net).unwrap();
        assert_eq!(cf.kind, DiscoveryKind::Forwarder);
        assert_eq!(cf.provider_id, "cloudflare_routing");

        // ForwardEmail offers paid IMAP vs free forwarding split choice.
        let fe = discover_email_with("me@fe.example", &net).unwrap();
        assert_eq!(fe.kind, DiscoveryKind::SplitChoice);
        assert_eq!(fe.choices.len(), 2);

        // Proton custom domain routes to Bridge.
        let pm = discover_email_with("me@pm.example", &net).unwrap();
        assert_eq!(pm.kind, DiscoveryKind::ProtonBridge);

        // Amazon WorkMail extracts region into `imap.mail.<region>.awsapps.com`.
        let wm = discover_email_with("me@work.example", &net).unwrap();
        assert_eq!(
            wm.imap.as_ref().unwrap().host,
            "imap.mail.us-west-2.awsapps.com"
        );
    }

    #[test]
    fn tier2_autoconfig_never_sends_emailaddress_blocks_loopback_and_detects_stalwart_oauth() {
        let mut net = FakeNet::empty();
        // 1. Self-hosted Stalwart discovered via SRV + RFC 8414 open DCR.
        net.srv.insert(
            "_imaps._tcp.stalwart.example".into(),
            SrvLookupOutcome::Records(vec![SrvRecord {
                priority: 10,
                weight: 10,
                port: 993,
                target: "mail.stalwart.example".into(),
            }]),
        );
        net.http.routes.insert(
            "https://mail.stalwart.example/.well-known/oauth-authorization-server".into(),
            HttpResponse {
                status: 200,
                headers: vec![("content-type".into(), "application/json".into())],
                body: br#"{
                    "issuer": "https://mail.stalwart.example",
                    "authorization_endpoint": "https://mail.stalwart.example/auth/authorize",
                    "token_endpoint": "https://mail.stalwart.example/auth/token",
                    "registration_endpoint": "https://mail.stalwart.example/auth/register",
                    "code_challenge_methods_supported": ["S256"],
                    "token_endpoint_auth_methods_supported": ["none"],
                    "scopes_supported": ["urn:ietf:params:oauth:scope:mail", "offline_access"]
                }"#
                .to_vec(),
            },
        );

        let stalwart = discover_email_with("ops@stalwart.example", &net).unwrap();
        assert_eq!(stalwart.kind, DiscoveryKind::OauthAndPassword);
        assert_eq!(
            stalwart.imap.as_ref().unwrap().host,
            "mail.stalwart.example"
        );
        assert_eq!(
            stalwart.oauth.as_ref().unwrap().issuer,
            "https://mail.stalwart.example"
        );

        // 2. Domain-hosted Autoconfig XML with no `?emailaddress=` and loopback-rejection test.
        net.http.routes.insert(
            "https://autoconfig.good.example/mail/config-v1.1.xml".into(),
            HttpResponse {
                status: 200,
                headers: vec![("content-type".into(), "application/xml".into())],
                body: br#"<?xml version="1.0"?>
                <clientConfig version="1.1">
                  <emailProvider id="good.example">
                    <incomingServer type="imap">
                      <hostname>127.0.0.1</hostname>
                      <port>1143</port>
                      <socketType>STARTTLS</socketType>
                    </incomingServer>
                    <incomingServer type="imap">
                      <hostname>imap.good.example</hostname>
                      <port>993</port>
                      <socketType>SSL</socketType>
                      <username>%EMAILLOCALPART%</username>
                    </incomingServer>
                  </emailProvider>
                </clientConfig>"#
                    .to_vec(),
            },
        );
        let good = discover_email_with("owner@good.example", &net).unwrap();
        assert_eq!(good.kind, DiscoveryKind::Password);
        assert_eq!(good.source, DiscoverySource::Autoconfig);
        let imap = good.imap.as_ref().unwrap();
        assert_eq!(imap.host, "imap.good.example");
        assert_eq!(imap.port, 993);
        assert_eq!(imap.username, "owner");

        // Zero-leak invariant: NO request ever contacted thunderbird.net or included emailaddress!
        let seen = net.http.seen_urls.lock().unwrap();
        for url in seen.iter() {
            assert!(
                !url.contains("thunderbird.net"),
                "leaked to third party: {url}"
            );
            assert!(
                !url.contains("emailaddress"),
                "leaked email in query: {url}"
            );
            assert!(!url.contains("owner@"), "leaked owner address: {url}");
        }
    }

    #[test]
    fn pacc_verifies_sha256_before_trusting_configuration_json() {
        let mut net = FakeNet::empty();
        let body = br#"{
            "displayName": "Example Mail",
            "services": {
                "imaps": { "hostname": "imap.pacc.example", "port": 993 }
            }
        }"#;
        let digest: String = Sha256::digest(body)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        net.txt.insert(
            "_ua-auto-config.pacc.example".into(),
            vec![format!("v=pacc1; h=sha256:{digest}")],
        );
        net.http.routes.insert(
            "https://ua-auto-config.pacc.example/.well-known/user-agent-configuration.json".into(),
            HttpResponse {
                status: 200,
                headers: vec![("content-type".into(), "application/json".into())],
                body: body.to_vec(),
            },
        );
        let res = discover_email_with("sam@pacc.example", &net).unwrap();
        assert_eq!(res.source, DiscoverySource::Pacc);
        assert_eq!(res.provider_name, "Example Mail");
        assert_eq!(res.imap.as_ref().unwrap().host, "imap.pacc.example");

        // Corrupt hash -> PACC rejected fail-closed -> falls through to Manual.
        net.txt.insert(
            "_ua-auto-config.pacc.example".into(),
            vec![format!("v=pacc1; h=sha256:{}", "0".repeat(64))],
        );
        let tampered = discover_email_with("sam@pacc.example", &net).unwrap();
        assert_eq!(tampered.kind, DiscoveryKind::Manual);
    }

    #[test]
    #[ignore = "live public DNS/HTTPS read-only discovery smoke test (zero mailboxes touched)"]
    fn live_readonly_discovery_smoke_across_real_public_domains() {
        let cases = [
            (
                "test@fastmail.com",
                DiscoveryKind::OauthAndPassword,
                Some("imap.fastmail.com"),
            ),
            (
                "test@icloud.com",
                DiscoveryKind::AppPassword,
                Some("imap.mail.me.com"),
            ),
            (
                "test@heydingus.net",
                DiscoveryKind::AppPassword,
                Some("imap.mail.me.com"),
            ),
            (
                "test@leptos.dev",
                DiscoveryKind::AppPassword,
                Some("imappro.zoho.com"),
            ),
            (
                "test@yahoo.com",
                DiscoveryKind::AppPassword,
                Some("imap.mail.yahoo.com"),
            ),
            ("test@comcast.net", DiscoveryKind::SplitChoice, None),
            ("test@spectrum.net", DiscoveryKind::Unsupported, None),
            (
                "test@proton.me",
                DiscoveryKind::ProtonBridge,
                Some("127.0.0.1"),
            ),
            ("test@hey.com", DiscoveryKind::Unsupported, None),
            ("test@tuta.com", DiscoveryKind::Unsupported, None),
            (
                "test@soverin.net",
                DiscoveryKind::OauthAndPassword,
                Some("imap.soverin.net"),
            ),
            ("test@ghostty.org", DiscoveryKind::Forwarder, None),
        ];
        for (addr, expected_kind, expected_host) in cases {
            let res = discover_email(addr).expect("discovery should succeed");
            eprintln!(
                "LIVE_DISCOVER {addr} -> kind={:?} source={:?} provider={} host={:?}",
                res.kind,
                res.source,
                res.provider_id,
                res.imap.as_ref().map(|i| (&i.host, i.port, i.tls_mode))
            );
            assert_eq!(res.kind, expected_kind, "kind mismatch for {addr}");
            if let Some(host) = expected_host {
                assert_eq!(
                    res.imap.as_ref().map(|i| i.host.as_str()),
                    Some(host),
                    "host mismatch for {addr}"
                );
            }
        }
    }
}
