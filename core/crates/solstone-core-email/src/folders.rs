// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! IMAP folder discovery helpers: RFC 3501 Modified UTF-7 decoding, personal
//! `NAMESPACE` scoping, RFC 6154 `SPECIAL-USE` + localized top-level role
//! classification, and deterministic multi-folder scan planning.

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::error::{EmailError, Result};

/// Canonical role of an IMAP mailbox.
#[derive(
    Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "snake_case")]
pub enum FolderRole {
    Inbox,
    Sent,
    Drafts,
    Trash,
    Junk,
    Archive,
    All,
    Flagged,
    Important,
    NonMail,
    #[default]
    Other,
}

impl FolderRole {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Sent => "sent",
            Self::Drafts => "drafts",
            Self::Trash => "trash",
            Self::Junk => "junk",
            Self::Archive => "archive",
            Self::All => "all",
            Self::Flagged => "flagged",
            Self::Important => "important",
            Self::NonMail => "non_mail",
            Self::Other => "other",
        }
    }

    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "inbox" => Self::Inbox,
            "sent" => Self::Sent,
            "drafts" => Self::Drafts,
            "trash" => Self::Trash,
            "junk" => Self::Junk,
            "archive" => Self::Archive,
            "all" => Self::All,
            "flagged" => Self::Flagged,
            "important" => Self::Important,
            "non_mail" => Self::NonMail,
            _ => Self::Other,
        }
    }
}

/// How a folder's role was determined.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RoleSource {
    SpecialUse,
    NameMatch,
    ManualOverride,
    #[default]
    None,
}

/// Optional `LIST-STATUS` counters returned inline with `LIST`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FolderStatus {
    pub exists: Option<u32>,
    pub uid_validity: Option<u32>,
    pub uid_next: Option<u32>,
}

/// One raw `LIST`/`XLIST` response entry before classification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawListedFolder {
    /// Exact mailbox name bytes/string as listed by the server (`path_as_listed`).
    /// Always reuse this verbatim for `EXAMINE` and `STATUS`.
    pub wire_name: String,
    pub delimiter: Option<char>,
    pub attrs: Vec<String>,
    pub status: Option<FolderStatus>,
}

/// One classified IMAP folder in the owner's mailbox hierarchy.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListedFolder {
    pub wire_name: String,
    pub display_name: String,
    pub delimiter: Option<char>,
    pub attrs: Vec<String>,
    pub role: FolderRole,
    pub role_source: RoleSource,
    pub selectable: bool,
    pub status: Option<FolderStatus>,
}

/// One RFC 2342 `NAMESPACE` entry `(prefix, delimiter)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamespaceEntry {
    pub prefix: String,
    pub delimiter: Option<char>,
}

/// Parsed RFC 2342 `NAMESPACE` response split into personal vs shared trees.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Namespaces {
    pub personal: Vec<NamespaceEntry>,
    pub other_users: Vec<NamespaceEntry>,
    pub shared: Vec<NamespaceEntry>,
}

/// Decode an RFC 3501 §5.1.3 Modified UTF-7 mailbox name into UTF-8.
///
/// Guards against already-UTF-8 strings and falls back softly on malformed
/// `&...` sequences instead of dropping or corrupting the display name.
#[must_use]
pub fn decode_mutf7(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_owned();
    }
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'&' {
            // Preserve valid UTF-8 characters verbatim when a server sends UTF-8
            // alongside `&` or without `UTF8=ACCEPT`.
            let ch = raw[i..].chars().next().unwrap_or('\u{FFFD}');
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let start = i;
        i += 1;
        if i < bytes.len() && bytes[i] == b'-' {
            out.push('&');
            i += 1;
            continue;
        }
        let b64_start = i;
        while i < bytes.len() && bytes[i] != b'-' && mutf7_b64_val(bytes[i]).is_some() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'-' {
            // Malformed or unterminated `&...`: emit literal `&` and continue scanning
            // from the next byte so any later valid `&...` or `&-` sequence still decodes.
            out.push('&');
            i = start + 1;
            continue;
        }
        let encoded = &bytes[b64_start..i];
        i += 1; // consume closing '-'
        if let Some(decoded) = decode_mutf7_b64_utf16(encoded) {
            out.push_str(&decoded);
        } else {
            out.push_str(&raw[start..i]);
        }
    }
    out
}

fn mutf7_b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b',' => Some(63),
        _ => None,
    }
}

fn decode_mutf7_b64_utf16(encoded: &[u8]) -> Option<String> {
    if encoded.is_empty() {
        return None;
    }
    let mut raw_bytes = Vec::with_capacity((encoded.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for &b in encoded {
        let v = mutf7_b64_val(b)?;
        buf = (buf << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            raw_bytes.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    // Leftover padding bits must be zero and decoded byte length must be even (UTF-16BE).
    if bits > 0 && (buf & ((1u32 << bits) - 1)) != 0 {
        return None;
    }
    if !raw_bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = raw_bytes
        .chunks_exact(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16(&units).ok()
}

/// Normalize a folder segment for localized matching:
/// NFKC normalization, strip BiDi controls U+200E/U+200F (preserving U+200B),
/// full Unicode lowercasing, and trim whitespace.
#[must_use]
fn normalize_folder_token(s: &str) -> String {
    s.nfkc()
        .filter(|&c| c != '\u{200e}' && c != '\u{200f}')
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn is_non_selectable(attrs: &[String]) -> bool {
    attrs
        .iter()
        .any(|a| a.eq_ignore_ascii_case("\\Noselect") || a.eq_ignore_ascii_case("\\NonExistent"))
}

fn role_from_attrs(attrs: &[String]) -> Option<FolderRole> {
    for attr in attrs {
        if attr.eq_ignore_ascii_case("\\Sent") {
            return Some(FolderRole::Sent);
        }
        if attr.eq_ignore_ascii_case("\\Drafts") {
            return Some(FolderRole::Drafts);
        }
        if attr.eq_ignore_ascii_case("\\Trash") {
            return Some(FolderRole::Trash);
        }
        if attr.eq_ignore_ascii_case("\\Junk") || attr.eq_ignore_ascii_case("\\Spam") {
            return Some(FolderRole::Junk);
        }
        if attr.eq_ignore_ascii_case("\\Archive") {
            return Some(FolderRole::Archive);
        }
        if attr.eq_ignore_ascii_case("\\All") || attr.eq_ignore_ascii_case("\\AllMail") {
            return Some(FolderRole::All);
        }
        if attr.eq_ignore_ascii_case("\\Flagged") {
            return Some(FolderRole::Flagged);
        }
        if attr.eq_ignore_ascii_case("\\Important") {
            return Some(FolderRole::Important);
        }
    }
    None
}

fn is_in_other_or_shared(wire_name: &str, namespaces: &Namespaces) -> bool {
    if wire_name.eq_ignore_ascii_case("INBOX") {
        return false;
    }
    namespaces
        .other_users
        .iter()
        .chain(namespaces.shared.iter())
        .any(|ns| !ns.prefix.is_empty() && wire_name.starts_with(&ns.prefix))
}

fn matches_personal_namespace(wire_name: &str, namespaces: &Namespaces) -> bool {
    if wire_name.eq_ignore_ascii_case("INBOX") {
        return true;
    }
    if is_in_other_or_shared(wire_name, namespaces) {
        return false;
    }
    if namespaces.personal.is_empty() {
        return true;
    }
    namespaces
        .personal
        .iter()
        .any(|ns| ns.prefix.is_empty() || wire_name.starts_with(&ns.prefix))
}

/// Strip the matching personal namespace prefix (or an unadvertised `INBOX<delim>`
/// prefix) and return `(relative_path, depth)`.
fn strip_personal_prefix<'a>(
    display_name: &'a str,
    delimiter: Option<char>,
    namespaces: &Namespaces,
) -> (&'a str, usize) {
    let mut rel = display_name;
    let mut stripped_ns = false;
    for ns in &namespaces.personal {
        if !ns.prefix.is_empty()
            && let Some(rest) = rel.strip_prefix(&ns.prefix)
        {
            rel = rest;
            stripped_ns = true;
            break;
        }
    }
    if !stripped_ns && let Some(d) = delimiter {
        let inbox_prefix_len = "INBOX".len() + d.len_utf8();
        if rel.len() > inbox_prefix_len
            && rel.is_char_boundary(5)
            && rel[..5].eq_ignore_ascii_case("INBOX")
            && rel[5..].starts_with(d)
        {
            rel = &rel[inbox_prefix_len..];
        }
    }
    if let Some(d) = delimiter {
        rel = rel.trim_start_matches(d);
    }
    let depth = delimiter.map_or(0, |d| rel.matches(d).count());
    (rel, depth)
}

/// Generic mail nouns stripped only in the relaxed single-remaining-token pass
/// (matching `"Sent Mail"` while rejecting `"Sent to clients"`).
const GENERIC_MAIL_WORDS: &[&str] = &[
    "mail",
    "mails",
    "email",
    "e-mail",
    "message",
    "messages",
    "msg",
    "msgs",
    "item",
    "items",
    "folder",
    "box",
    "element",
    "elemente",
    "objekt",
    "objekte",
    "nachrichten",
    "éléments",
    "elements",
    "elementos",
    "mensajes",
    "correos",
    "posta",
    "messaggi",
    "berichten",
    "wiadomości",
    "wiadomosci",
    "zprávy",
    "zpravy",
    "письма",
    "сообщения",
    "элементы",
    "アイテム",
    "メール",
    "邮件",
    "郵件",
    "편지함",
    "öğeler",
    "ogeler",
];

fn exact_role_match(norm: &str, host: Option<&str>) -> Option<FolderRole> {
    if norm == "outbox" && host.is_some_and(|h| h.eq_ignore_ascii_case("imap.laposte.net")) {
        return Some(FolderRole::Sent);
    }
    match norm {
        // Sent (~15+ languages)
        "sent"
        | "sent items"
        | "sent messages"
        | "sent mail"
        | "sent-mail"
        | "sent_mail"
        | "sentbox"
        | "gesendet"
        | "gesendete"
        | "gesendete objekte"
        | "gesendete elemente"
        | "gesendete nachrichten"
        | "envoyés"
        | "envoyes"
        | "envoyé"
        | "messages envoyés"
        | "messages envoyes"
        | "éléments envoyés"
        | "elements envoyes"
        | "enviados"
        | "elementos enviados"
        | "mensajes enviados"
        | "enviadas"
        | "itens enviados"
        | "posta inviata"
        | "inviata"
        | "inviati"
        | "messaggi inviati"
        | "verzonden"
        | "verzonden items"
        | "verzonden berichten"
        | "wysłane"
        | "wyslane"
        | "odeslaná pošta"
        | "odeslana posta"
        | "odeslané"
        | "отправленные"
        | "отправленные письма"
        | "надіслані"
        | "送信済み"
        | "送信済みアイテム"
        | "送信済みメール"
        | "已发送"
        | "已发送邮件"
        | "寄件備份"
        | "已傳送"
        | "보낸 편지함"
        | "보낸편지함"
        | "보낸 메일함"
        | "skickat"
        | "skickade"
        | "sendt"
        | "sendte elementer"
        | "lähetetyt"
        | "lahetetyt"
        | "gönderilmiş öğeler"
        | "gönderilenler"
        | "gonderilenler"
        | "απεσταλμένα"
        | "elküldött"
        | "elküldött elemek" => Some(FolderRole::Sent),

        // Drafts
        "draft" | "drafts" | "entwürfe" | "entwuerfe" | "entwurfe" | "brouillons"
        | "borradores" | "rascunhos" | "bozze" | "concepten" | "szkice" | "robocze"
        | "koncepty" | "черновики" | "чернетки" | "下書き" | "草稿" | "草稿箱" | "임시 보관함"
        | "임시보관함" | "utkast" | "kladder" | "luonnokset" | "taslaklar" | "πρόχειρα"
        | "piszkozatok" => Some(FolderRole::Drafts),

        // Trash
        "trash"
        | "deleted"
        | "deleted items"
        | "deleted messages"
        | "bin"
        | "wastebasket"
        | "papierkorb"
        | "gelöscht"
        | "geloscht"
        | "gelöschte elemente"
        | "gelöschte objekte"
        | "corbeille"
        | "éléments supprimés"
        | "elements supprimes"
        | "papelera"
        | "elementos eliminados"
        | "lixeira"
        | "itens excluídos"
        | "cestino"
        | "posta eliminata"
        | "prullenbak"
        | "verwijderde items"
        | "kosz"
        | "elementy usunięte"
        | "koš"
        | "odstraněná pošta"
        | "корзина"
        | "удалённые"
        | "удаленные"
        | "кошик"
        | "ゴミ箱"
        | "ごみ箱"
        | "削除済みアイテム"
        | "已删除"
        | "已删除邮件"
        | "垃圾桶"
        | "刪除的郵件"
        | "휴지통"
        | "지운 편지함"
        | "papperskorgen"
        | "borttaget"
        | "papirkurv"
        | "slettet"
        | "slettede elementer"
        | "roskakori"
        | "poistetut"
        | "çöp kutusu"
        | "silinmiş öğeler"
        | "κάδος απορριμμάτων"
        | "törölt elemek"
        | "kuka" => Some(FolderRole::Trash),

        // Junk / Spam
        "junk"
        | "junk mail"
        | "junk email"
        | "junk e-mail"
        | "spam"
        | "bulk"
        | "bulk mail"
        | "spamverdacht"
        | "unerwünscht"
        | "courrier indésirable"
        | "courrier indesirable"
        | "indésirables"
        | "indesirables"
        | "pourriel"
        | "correo no deseado"
        | "correo basura"
        | "basura"
        | "lixo electrónico"
        | "lixo eletronico"
        | "lixo"
        | "posta indesiderata"
        | "indesiderata"
        | "ongewenst"
        | "ongewenste e-mail"
        | "wiadomości-śmieci"
        | "wiadomosci-smieci"
        | "nevyžádaná pošta"
        | "спам"
        | "нежелательная почта"
        | "迷惑メール"
        | "垃圾邮件"
        | "垃圾郵件"
        | "스팸"
        | "스팸메일함"
        | "skräp"
        | "skräppost"
        | "søppelpost"
        | "nettsøppel"
        | "uønsket mail"
        | "roskaposti"
        | "önemsiz"
        | "önemsiz e-posta"
        | "ανεπιθύμητα"
        | "levélszemét" => Some(FolderRole::Junk),

        // Archive
        "archive" | "archives" | "archiv" | "archivo" | "arquivo" | "archivio" | "archief"
        | "archiwum" | "архив" | "архів" | "アーカイブ" | "归档" | "存档" | "封存" | "보관함"
        | "arkiv" | "arkisto" | "arşiv" | "archívum" => Some(FolderRole::Archive),

        // All Mail (non-Gmail servers that expose an unattributed All Mail folder)
        "all mail" | "all messages" => Some(FolderRole::All),

        // Exchange / groupware non-mail folders exposed over IMAP
        "calendar"
        | "contacts"
        | "tasks"
        | "notes"
        | "journal"
        | "sync issues"
        | "conversation history"
        | "rss feeds"
        | "rss subscriptions"
        | "suggested contacts"
        | "clutter" => Some(FolderRole::NonMail),

        _ => None,
    }
}

fn role_from_localized_name(
    rel_path: &str,
    depth: usize,
    host: Option<&str>,
) -> Option<FolderRole> {
    if depth == 0 {
        let norm = normalize_folder_token(rel_path);
        if let Some(role) = exact_role_match(&norm, host) {
            return Some(role);
        }
        // Relaxed tier (ImapFlow pattern): strip generic mail words and accept
        // ONLY when exactly 1 non-generic token remains and matches a role.
        let remaining: Vec<&str> = norm
            .split(|c: char| c.is_whitespace() || matches!(c, '-' | '_' | '.'))
            .filter(|t| !t.is_empty() && !GENERIC_MAIL_WORDS.contains(t))
            .collect();
        if remaining.len() == 1 {
            return exact_role_match(remaining[0], host);
        }
        return None;
    }

    // For nested folders, only propagate Exchange `Sync Issues/*` non-mail exclusion
    // so arbitrary subfolders like `Archive/2020/Sent` never hijack Sent.
    let top = rel_path.split(['/', '.']).next().unwrap_or("");
    if matches!(
        exact_role_match(&normalize_folder_token(top), host),
        Some(FolderRole::NonMail)
    ) {
        return Some(FolderRole::NonMail);
    }
    None
}

/// Classify all listed IMAP mailboxes using personal `NAMESPACE` scoping,
/// unconditional RFC 6154 / `XLIST` attribute parsing, localized top-level
/// name fallback, and an optional persisted Sent override.
#[must_use]
pub fn classify_folders(
    raw: Vec<RawListedFolder>,
    namespaces: &Namespaces,
    utf8_enabled: bool,
    host: Option<&str>,
    sent_override: Option<&str>,
) -> Vec<ListedFolder> {
    let mut out = Vec::new();
    let override_norm = sent_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(normalize_folder_token);

    for item in raw {
        if !matches_personal_namespace(&item.wire_name, namespaces) {
            continue;
        }
        let selectable = !is_non_selectable(&item.attrs);
        let display_name = if utf8_enabled {
            item.wire_name.clone()
        } else {
            decode_mutf7(&item.wire_name)
        };

        let mut role = FolderRole::Other;
        let mut role_source = RoleSource::None;

        if item.wire_name.eq_ignore_ascii_case("INBOX") {
            role = FolderRole::Inbox;
            role_source = RoleSource::SpecialUse;
        } else if let Some(attr_role) = role_from_attrs(&item.attrs) {
            role = attr_role;
            role_source = RoleSource::SpecialUse;
        } else if selectable {
            let (rel, depth) = strip_personal_prefix(&display_name, item.delimiter, namespaces);
            if let Some(name_role) = role_from_localized_name(rel, depth, host) {
                role = name_role;
                role_source = RoleSource::NameMatch;
            }
        }

        if selectable
            && let Some(ref ov) = override_norm
            && (normalize_folder_token(&item.wire_name) == *ov
                || normalize_folder_token(&display_name) == *ov)
        {
            role = FolderRole::Sent;
            role_source = RoleSource::ManualOverride;
        }

        out.push(ListedFolder {
            wire_name: item.wire_name,
            display_name,
            delimiter: item.delimiter,
            attrs: item.attrs,
            role,
            role_source,
            selectable,
            status: item.status,
        });
    }

    // If any folder carries an authoritative `\Sent` attribute (and no manual
    // override was set), keep all `\Sent` folders (handling multi-client accounts
    // with e.g. both `Sent` and `Sent Messages`). Nothing extra to strip because
    // we are read-only and want full sent-mail recall.
    out
}

/// Produce the deterministic ordered list of selectable mailboxes to scan.
///
/// - On **Gmail** (`is_gmail == true`), returns only the `\All` mailbox (or
///   `Err(EmailError::AllMailHidden)` when hidden), preserving Gmail's single
///   all-messages + `X-GM-LABELS` fast path.
/// - On **general IMAP** (`is_gmail == false`), excludes non-selectable folders,
///   `\Trash`, `\Junk`, `\Drafts`, `\All` (non-Gmail All Mail duplicates without
///   labels), `\Flagged`, `\Important`, and Exchange non-mail containers, and
///   orders: all `Sent` folders first, then `Inbox`, then `Archive`, then other
///   personal folders sorted by wire name.
pub fn plan_scan_folders(folders: &[ListedFolder], is_gmail: bool) -> Result<Vec<ListedFolder>> {
    if is_gmail {
        let all_mail = folders
            .iter()
            .find(|f| {
                f.selectable && f.role == FolderRole::All && f.role_source == RoleSource::SpecialUse
            })
            .cloned()
            .ok_or(EmailError::AllMailHidden)?;
        return Ok(vec![all_mail]);
    }

    let mut sent = Vec::new();
    let mut inbox = Vec::new();
    let mut archive = Vec::new();
    let mut other = Vec::new();

    for f in folders {
        if !f.selectable {
            continue;
        }
        match f.role {
            FolderRole::Sent => sent.push(f.clone()),
            FolderRole::Inbox => inbox.push(f.clone()),
            FolderRole::Archive => archive.push(f.clone()),
            FolderRole::Other => other.push(f.clone()),
            // Non-Gmail excluded roles: skip Drafts, Trash, Junk, virtual All,
            // Flagged, Important, and non-mail Exchange containers.
            FolderRole::Drafts
            | FolderRole::Trash
            | FolderRole::Junk
            | FolderRole::All
            | FolderRole::Flagged
            | FolderRole::Important
            | FolderRole::NonMail => {}
        }
    }

    sent.sort_by(|a, b| a.wire_name.cmp(&b.wire_name));
    inbox.sort_by(|a, b| a.wire_name.cmp(&b.wire_name));
    archive.sort_by(|a, b| a.wire_name.cmp(&b.wire_name));
    other.sort_by(|a, b| a.wire_name.cmp(&b.wire_name));

    let mut plan = Vec::with_capacity(sent.len() + inbox.len() + archive.len() + other.len());
    plan.extend(sent);
    plan.extend(inbox);
    plan.extend(archive);
    plan.extend(other);
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(name: &str, delim: Option<char>, attrs: &[&str]) -> RawListedFolder {
        RawListedFolder {
            wire_name: name.to_owned(),
            delimiter: delim,
            attrs: attrs.iter().map(|s| (*s).to_owned()).collect(),
            status: None,
        }
    }

    #[test]
    fn decodes_mutf7_and_preserves_utf8_and_malformed_inputs() {
        assert_eq!(decode_mutf7("INBOX.Entw&APw-rfe"), "INBOX.Entwürfe");
        assert_eq!(decode_mutf7("R&D &- D"), "R&D & D");
        assert_eq!(decode_mutf7("&ZeVnLIqe-"), "日本語");
        assert_eq!(decode_mutf7("Gesendet"), "Gesendet");
        // Malformed unterminated shift stays intact rather than panicking or truncating.
        assert_eq!(decode_mutf7("Bad&ABC"), "Bad&ABC");
        assert_eq!(
            decode_mutf7("Already UTF-8 Entwürfe"),
            "Already UTF-8 Entwürfe"
        );
    }

    #[test]
    fn classifies_german_inbox_prefix_and_skips_shared_and_nonexistent() {
        let ns = Namespaces {
            personal: vec![NamespaceEntry {
                prefix: "INBOX.".into(),
                delimiter: Some('.'),
            }],
            other_users: vec![NamespaceEntry {
                prefix: "Other.".into(),
                delimiter: Some('.'),
            }],
            shared: vec![NamespaceEntry {
                prefix: "Shared.".into(),
                delimiter: Some('.'),
            }],
        };
        let list = vec![
            raw("INBOX", Some('.'), &[]),
            raw("INBOX.Gesendet", Some('.'), &[]),
            raw("INBOX.Entw&APw-rfe", Some('.'), &[]),
            raw("INBOX.Papierkorb", Some('.'), &[]),
            raw("INBOX.Spamverdacht", Some('.'), &[]),
            raw("INBOX.Archiv", Some('.'), &[]),
            raw("INBOX.Archiv.Sent", Some('.'), &[]),
            raw("INBOX.Projects", Some('.'), &["\\NonExistent"]),
            raw("Shared.Team.Sent", Some('.'), &["\\Sent"]),
            raw("INBOX.Sent to clients", Some('.'), &[]),
        ];
        let classified = classify_folders(list, &ns, false, None, None);
        assert!(!classified.iter().any(|f| f.wire_name == "Shared.Team.Sent"));
        let role_of = |name: &str| {
            classified
                .iter()
                .find(|f| f.wire_name == name)
                .map(|f| (f.role, f.selectable, f.display_name.clone()))
        };
        assert_eq!(
            role_of("INBOX"),
            Some((FolderRole::Inbox, true, "INBOX".into()))
        );
        assert_eq!(
            role_of("INBOX.Gesendet"),
            Some((FolderRole::Sent, true, "INBOX.Gesendet".into()))
        );
        assert_eq!(
            role_of("INBOX.Entw&APw-rfe"),
            Some((FolderRole::Drafts, true, "INBOX.Entwürfe".into()))
        );
        assert_eq!(
            role_of("INBOX.Papierkorb"),
            Some((FolderRole::Trash, true, "INBOX.Papierkorb".into()))
        );
        assert_eq!(
            role_of("INBOX.Spamverdacht"),
            Some((FolderRole::Junk, true, "INBOX.Spamverdacht".into()))
        );
        assert_eq!(
            role_of("INBOX.Archiv"),
            Some((FolderRole::Archive, true, "INBOX.Archiv".into()))
        );
        // Subfolder `INBOX.Archiv.Sent` must NOT hijack Sent role.
        assert_eq!(
            role_of("INBOX.Archiv.Sent"),
            Some((FolderRole::Other, true, "INBOX.Archiv.Sent".into()))
        );
        // `\NonExistent` without `\Noselect` is non-selectable.
        assert_eq!(
            role_of("INBOX.Projects"),
            Some((FolderRole::Other, false, "INBOX.Projects".into()))
        );
        // Multi-word non-generic folder is not hijacked by relaxed token matching.
        assert_eq!(
            role_of("INBOX.Sent to clients"),
            Some((FolderRole::Other, true, "INBOX.Sent to clients".into()))
        );

        let plan = plan_scan_folders(&classified, false).unwrap();
        let names: Vec<&str> = plan.iter().map(|f| f.wire_name.as_str()).collect();
        // Sent first, then INBOX, then Archive, then Other; Drafts/Trash/Junk/NonExistent excluded.
        assert_eq!(
            names,
            vec![
                "INBOX.Gesendet",
                "INBOX",
                "INBOX.Archiv",
                "INBOX.Archiv.Sent",
                "INBOX.Sent to clients",
            ]
        );
    }

    #[test]
    fn skips_non_gmail_all_mail_and_keeps_multiple_sent_folders() {
        let list = vec![
            raw("INBOX", Some('/'), &[]),
            raw("Sent", Some('/'), &["\\Sent"]),
            raw("Sent Messages", Some('/'), &["\\Sent"]),
            raw("All Mail", Some('/'), &["\\All"]),
            raw("Starred", Some('/'), &["\\Flagged"]),
            raw("Drafts", Some('/'), &["\\Drafts"]),
            raw("Archive", Some('/'), &["\\Archive"]),
        ];
        let classified = classify_folders(list, &Namespaces::default(), true, None, None);
        let plan = plan_scan_folders(&classified, false).unwrap();
        let names: Vec<&str> = plan.iter().map(|f| f.wire_name.as_str()).collect();
        assert_eq!(names, vec!["Sent", "Sent Messages", "INBOX", "Archive"]);
    }

    #[test]
    fn laposte_outbox_is_host_scoped_and_manual_override_wins() {
        let list = vec![
            raw("INBOX", Some('/'), &[]),
            raw("OUTBOX", Some('/'), &[]),
            raw("Outgoing_2025", Some('/'), &[]),
        ];
        let generic = classify_folders(list.clone(), &Namespaces::default(), true, None, None);
        assert_eq!(
            generic
                .iter()
                .find(|f| f.wire_name == "OUTBOX")
                .unwrap()
                .role,
            FolderRole::Other
        );
        let laposte = classify_folders(
            list.clone(),
            &Namespaces::default(),
            true,
            Some("imap.laposte.net"),
            None,
        );
        assert_eq!(
            laposte
                .iter()
                .find(|f| f.wire_name == "OUTBOX")
                .unwrap()
                .role,
            FolderRole::Sent
        );
        let overridden = classify_folders(
            list,
            &Namespaces::default(),
            true,
            None,
            Some("Outgoing_2025"),
        );
        let ov = overridden
            .iter()
            .find(|f| f.wire_name == "Outgoing_2025")
            .unwrap();
        assert_eq!(ov.role, FolderRole::Sent);
        assert_eq!(ov.role_source, RoleSource::ManualOverride);
    }
}
