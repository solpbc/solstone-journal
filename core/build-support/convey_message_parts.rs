// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Cut the generated journal-window catalog into parts, so a page loads the
// messages of the shell and Today first and every other view's when it opens.
// Included by the shell's build script, after `convey_journal_catalog.rs`, and
// by its tests, so both read the generated script the same way.
//
//   /static/messages.js                     the message engine, with no messages
//   /static/messages/<locale>/core.js       the shell's and Today's messages
//   /static/messages/<locale>/<view>.json   one view's messages that core lacks
//   /static/messages/<locale>/rest.json     every message no other part has
//
// The generated catalog names a message's text by its position, so one new
// message renames every later one. A part names it by the message's own name
// instead: no part changes because of a message it doesn't hold, and text can
// never be read under another message's name, whichever build it came from.
//
// Everything here is fail-closed. A generated script in any other form stops
// the build, and so does a message name the build can't work out.

#[allow(dead_code)]
pub const MESSAGE_ENGINE: &str = "/static/messages.js";
#[allow(dead_code)]
pub const CORE_PART: &str = "core";
#[allow(dead_code)]
pub const REST_PART: &str = "rest";
/// The view whose messages are part of core.
#[allow(dead_code)]
pub const CORE_VIEW: &str = "home";
/// The language whose part also carries every message's arguments.
const ARGUMENTS_LOCALE: &str = "en-US";
const MESSAGE_PREFIX: &str = "journal.window.";

type MessageIds = std::collections::BTreeSet<String>;

/// Core is a script, because the shell reads it before it can ask for
/// anything. The rest are data, so a page sees why one didn't arrive.
#[allow(dead_code)]
pub fn message_part_route(locale: &str, part: &str) -> String {
    let kind = if part == CORE_PART { "js" } else { "json" };
    format!("/static/messages/{locale}/{part}.{kind}")
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MessageArgument {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub numeric_style: String,
}

/// One message as the generated script declares it.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GeneratedMessage {
    resource_key: String,
    format_intent: String,
    arguments: Vec<MessageArgument>,
    selector_var: Option<String>,
    inline_selectors: Option<Vec<String>>,
    enum_values: Option<Vec<String>>,
    enum_default: Option<String>,
    variant_keys: Option<std::collections::BTreeMap<String, String>>,
    default_key: Option<String>,
}

/// What a part says about a message besides its text. The engine works out the
/// names of the texts, so they aren't repeated here.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PartMessage<'a> {
    format_intent: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    selector_var: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inline_selectors: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    enum_values: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    enum_default: Option<&'a str>,
    arguments: &'a [MessageArgument],
}

#[derive(serde::Serialize)]
struct PartFile<'a> {
    locale: &'a str,
    part: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    messages: Option<std::collections::BTreeMap<&'a str, PartMessage<'a>>>,
    text: std::collections::BTreeMap<String, &'a str>,
}

impl GeneratedMessage {
    /// The name each of this message's texts has in a part, with the generated
    /// key it replaces: the message's own name, or `name/value` for each value
    /// of an enum.
    fn texts(&self, id: &str) -> Vec<(String, &str)> {
        match (&self.enum_values, &self.variant_keys) {
            (Some(values), Some(keys)) => values
                .iter()
                .map(|value| (format!("{id}/{value}"), keys[value].as_str()))
                .collect(),
            _ => vec![(id.to_owned(), self.resource_key.as_str())],
        }
    }

    fn check(&self, id: &str) -> Result<(), String> {
        let refuse = |what: &str| Err(format!("message {id}: {what}"));
        let is_enum = self.format_intent == "enum";
        if !["text", "cardinal", "enum"].contains(&self.format_intent.as_str()) {
            return refuse("an unknown format intent");
        }
        if !id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.')
        {
            return refuse("a name with a character other than a-z, 0-9 and .");
        }
        if is_enum != self.enum_values.is_some()
            || is_enum != self.enum_default.is_some()
            || is_enum != self.variant_keys.is_some()
            || is_enum != self.default_key.is_some()
        {
            return refuse("enum fields that don't match its format intent");
        }
        if (self.format_intent == "text") == self.selector_var.is_some() {
            return refuse("a selector that doesn't match its format intent");
        }
        if let (Some(values), Some(default), Some(keys), Some(default_key)) = (
            &self.enum_values,
            &self.enum_default,
            &self.variant_keys,
            &self.default_key,
        ) {
            let named: std::collections::BTreeSet<&String> = values.iter().collect();
            if named.len() != values.len() || !named.iter().copied().eq(keys.keys()) {
                return refuse("enum values that don't match their texts");
            }
            if keys.get(default) != Some(default_key) {
                return refuse("an enum default that isn't one of its texts");
            }
        }
        Ok(())
    }
}

/// The generated catalog, read back into messages, and the engine without them.
#[allow(dead_code)]
#[derive(Debug)]
pub struct MessageCatalog {
    pub engine_js: String,
    messages: std::collections::BTreeMap<String, GeneratedMessage>,
    /// Locale, then generated key, then Fluent text.
    text: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
}

/// `(before, body, after)` around the one block that `open` starts.
fn cut_block<'a>(source: &'a str, open: &str) -> Result<(&'a str, &'a str, &'a str), String> {
    const CLOSE: &str = "\n};\n";
    let name = open.trim();
    let (before, rest) = source
        .split_once(open)
        .ok_or_else(|| format!("the generated catalog has no `{name}`"))?;
    if rest.contains(open) {
        return Err(format!("the generated catalog has more than one `{name}`"));
    }
    let (body, after) = rest
        .split_once(CLOSE)
        .ok_or_else(|| format!("the generated catalog never closes `{name}`"))?;
    Ok((before, body, after))
}

fn replace_once(source: &str, from: &str, to: &str) -> Result<String, String> {
    match source.matches(from).count() {
        1 => Ok(source.replacen(from, to, 1)),
        count => Err(format!(
            "the generated message engine has {count} of what the parts replace, not one: {}",
            from.trim().lines().next().unwrap_or_default()
        )),
    }
}

/// The body of a generated object literal as JSON: bare names quoted, trailing
/// commas dropped. Anything else that JSON lacks is refused.
fn literal_to_json(body: &str) -> Result<String, String> {
    let bytes = body.as_bytes();
    let next_after = |mut at: usize| {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        bytes.get(at).copied()
    };
    let mut json = String::with_capacity(body.len() + 2);
    json.push('{');
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        match bytes[at] {
            b'"' => {
                at += 1;
                while bytes.get(at).is_some_and(|b| *b != b'"') {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
                json.push_str(body.get(start..at).ok_or("a string never ends")?);
            }
            b',' => {
                at += 1;
                if !matches!(next_after(at), None | Some(b'}' | b']')) {
                    json.push(',');
                }
            }
            b if b.is_ascii_alphabetic() => {
                while bytes.get(at).is_some_and(u8::is_ascii_alphanumeric) {
                    at += 1;
                }
                let word = &body[start..at];
                if next_after(at) == Some(b':') {
                    json.push_str(&format!("\"{word}\""));
                } else if word == "null" {
                    json.push_str(word);
                } else {
                    return Err(format!("the generated message table has a bare `{word}`"));
                }
            }
            b if b.is_ascii_digit() || b.is_ascii_whitespace() || b"{}[]:-".contains(&b) => {
                at += 1;
                json.push(b as char);
            }
            b => {
                return Err(format!(
                    "the generated message table has an unexpected {:?}",
                    b as char
                ));
            }
        }
    }
    json.push('}');
    Ok(json)
}

/// Whether a Fluent text places another message or a term, which a part might
/// not hold. Quoted text inside a placeable, such as `{ "{name}" }`, is text.
fn refers_to_a_message(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut depth = 0;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'"' if depth > 0 => {
                at += 1;
                while bytes.get(at).is_some_and(|b| *b != b'"') {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
            }
            b'{' => {
                depth += 1;
                let inside = text[at + 1..].trim_start();
                let is_key = inside
                    .strip_prefix('k')
                    .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
                if is_key || inside.starts_with('-') {
                    return true;
                }
            }
            b'}' => depth -= 1,
            _ => {}
        }
        at += 1;
    }
    false
}

/// One locale's Fluent resource, cut into its entries by generated key.
fn catalog_entries(
    locale: &str,
    resource: &str,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    let mut entries = std::collections::BTreeMap::new();
    let mut open: Option<(&str, String)> = None;
    let mut close = |entry: Option<(&str, String)>| -> Result<(), String> {
        let Some((key, text)) = entry else {
            return Ok(());
        };
        let text = text.trim_end_matches('\n');
        if text.is_empty() {
            return Err(format!("{locale}: {key} has no text"));
        }
        if refers_to_a_message(text) {
            return Err(format!("{locale}: {key} refers to another message"));
        }
        if entries.insert(key.to_owned(), text.to_owned()).is_some() {
            return Err(format!("{locale}: {key} appears twice"));
        }
        Ok(())
    };
    for line in resource.split('\n') {
        let key = line.split_once(" = ").map(|(key, _)| key).filter(|key| {
            key.strip_prefix('k').is_some_and(|rest| {
                let (number, variant) = rest.split_once('v').unwrap_or((rest, "0"));
                let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
                digits(number) && digits(variant)
            })
        });
        if let Some(key) = key {
            close(open.take())?;
            open = Some((key, line[key.len() + " = ".len()..].to_owned()));
        } else if line.is_empty() || line.starts_with([' ', '}']) {
            match &mut open {
                Some((_, text)) => {
                    text.push('\n');
                    text.push_str(line);
                }
                None if line.is_empty() => {}
                None => return Err(format!("{locale}: text before the first message")),
            }
        } else {
            return Err(format!(
                "{locale}: an unexpected line in the catalog: {line:?}"
            ));
        }
    }
    close(open.take())?;
    Ok(entries)
}

// The generated engine looks a message up in one parsed resource per locale.
// With parts, texts arrive in pieces, so each is parsed on its own the first
// time it is drawn. The rest of the engine is used exactly as generated.
const GENERATED_GET_BUNDLE: &str = r#"function getBundle(locale, useIsolating) {
  const cacheKey = `${locale}:${useIsolating}`;
  let bundle = BUNDLES.get(cacheKey);
  if (!bundle) {
    const locInfo = LOCALES[locale];
    if (!locInfo) throw new Error(`Unknown locale: ${locale}`);
    const ftlSource = CATALOGS[locale];
    if (ftlSource === undefined) throw new Error(`Unknown catalog: ${locale}`);
    const resource = new FluentResource(ftlSource);
    bundle = new FluentBundle(locInfo.bundleLocale, { useIsolating });
    const errors = bundle.addResource(resource);
    if (errors.length > 0) throw new Error(`FTL errors: ${errors.join(", ")}`);
    BUNDLES.set(cacheKey, bundle);
  }
  return bundle;
}
"#;
const PARTS_GET_BUNDLE: &str = r#"const PARSED = Object.create(null);

function getText(locale, key) {
  const parsed = PARSED[locale] ??= new Map();
  let message = parsed.get(key);
  if (!message) {
    const text = CATALOGS[locale][key];
    if (text === undefined) return undefined;
    const { body } = new FluentResource(`m = ${text}`);
    if (body.length !== 1 || !body[0].value) throw new Error(`FTL error: ${locale} ${key}`);
    message = body[0];
    parsed.set(key, message);
  }
  return message;
}

function getBundle(locale, useIsolating) {
  const cacheKey = `${locale}:${useIsolating}`;
  let entry = BUNDLES.get(cacheKey);
  if (!entry) {
    const locInfo = LOCALES[locale];
    if (!locInfo) throw new Error(`Unknown locale: ${locale}`);
    if (CATALOGS[locale] === undefined) throw new Error(`Unknown catalog: ${locale}`);
    const bundle = new FluentBundle(locInfo.bundleLocale, { useIsolating });
    entry = {
      getMessage: key => getText(locale, key),
      formatPattern: (value, args, errors) => bundle.formatPattern(value, args, errors),
    };
    BUNDLES.set(cacheKey, entry);
  }
  return entry;
}

// Take in one part. English carries each message's arguments; a message it
// lists only as text has none. A message two parts share is the same in both.
function add(part) {
  const { locale, text, messages } = part ?? {};
  if (!Object.hasOwn(LOCALES, locale)) throw new Error(`Unknown locale: ${locale}`);
  if (!text || typeof text !== "object") throw new Error(`Invalid messages: ${locale}`);
  if ((locale === "en-US") !== Boolean(messages)) throw new Error(`Invalid messages: ${locale}`);
  Object.assign(CATALOGS[locale] ??= Object.create(null), text);
  if (!messages) return;
  for (const id of Object.keys(text)) {
    if (!id.includes("/")) MESSAGES[id] ??= { resourceKey: id, formatIntent: "text", arguments: [] };
  }
  for (const [id, message] of Object.entries(messages)) {
    MESSAGES[id] = { resourceKey: id, ...message };
    if (message.formatIntent !== "enum") continue;
    MESSAGES[id].variantKeys = Object.fromEntries(message.enumValues.map(value => [value, `${id}/${value}`]));
    MESSAGES[id].defaultKey = `${id}/${message.enumDefault}`;
  }
}
"#;
const GENERATED_PUBLISH: &str = r#"globalThis.SolstoneI18nBundles["journal-window"] = Object.freeze({render, integer, cardinal, messageIds: Object.freeze(Object.keys(MESSAGES))});
"#;
const PARTS_PUBLISH: &str = r#"(globalThis.__SOLSTONE_I18N_PARTS ?? []).splice(0).forEach(add);
globalThis.SolstoneI18nBundles["journal-window"] = Object.freeze({render, integer, cardinal, add, get messageIds() { return Object.keys(MESSAGES); }});
"#;

/// Read the generated runtime and locale resources into their
/// messages. `expected_locales` are the packaged languages, and the only ones
/// it may hold.
#[allow(dead_code)]
pub fn read_message_catalog(
    source: &str,
    resources: &std::collections::BTreeMap<String, String>,
    expected_locales: &[&str],
) -> Result<MessageCatalog, String> {
    if !source.is_ascii() {
        return Err("the generated catalog must be strictly ASCII".to_owned());
    }
    const RUNTIME_CATALOGS_DECL: &str = "\nconst CATALOGS = ((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))[\"journal-window\"] ??= Object.create(null));\n";
    let (head, rest) = source
        .split_once(RUNTIME_CATALOGS_DECL)
        .filter(|(_, rest)| !rest.contains(RUNTIME_CATALOGS_DECL))
        .ok_or("invalid CATALOGS declaration")?;
    let (middle, table, tail) = cut_block(rest, "\nconst MESSAGES = {\n")?;

    let messages: std::collections::BTreeMap<String, GeneratedMessage> =
        serde_json::from_str(&literal_to_json(table)?)
            .map_err(|error| format!("the generated message table doesn't parse: {error}"))?;
    if messages.len() != table.matches("resourceKey: ").count() {
        return Err("the generated message table names a message twice".to_owned());
    }
    let mut keys = std::collections::BTreeSet::new();
    for (id, message) in &messages {
        message.check(id)?;
        for (_, key) in message.texts(id) {
            if !keys.insert(key.to_owned()) {
                return Err(format!(
                    "message {id}: its text belongs to another message too"
                ));
            }
        }
    }

    let expected: std::collections::BTreeSet<&str> = expected_locales.iter().copied().collect();
    let actual: std::collections::BTreeSet<&str> = resources.keys().map(String::as_str).collect();
    if actual != expected {
        return Err(format!(
            "the generated catalogs are for {actual:?}, not the packaged {expected:?}"
        ));
    }
    let mut text = std::collections::BTreeMap::new();
    for (locale, resource) in resources {
        let entries = catalog_entries(locale, resource)?;
        if !entries.keys().eq(keys.iter()) {
            return Err(format!("{locale}: its texts don't match the message table"));
        }
        text.insert(locale.clone(), entries);
    }

    let engine = format!(
        "{head}\nconst CATALOGS = Object.create(null);\n{middle}\nconst MESSAGES = Object.create(null);\n{tail}"
    );
    let engine = replace_once(&engine, GENERATED_GET_BUNDLE, PARTS_GET_BUNDLE)?;
    let engine_js = replace_once(&engine, GENERATED_PUBLISH, PARTS_PUBLISH)?;
    Ok(MessageCatalog {
        engine_js,
        messages,
        text,
    })
}

impl MessageCatalog {
    #[allow(dead_code)]
    pub fn ids(&self) -> MessageIds {
        self.messages.keys().cloned().collect()
    }

    /// Every message that starts with `prefix`.
    #[allow(dead_code)]
    pub fn ids_under(&self, prefix: &str) -> MessageIds {
        self.messages
            .range(prefix.to_owned()..)
            .map(|(id, _)| id)
            .take_while(|id| id.starts_with(prefix))
            .cloned()
            .collect()
    }

    /// Every message a file can draw, from the names written in it. A name can
    /// be whole, or the start of one the code finishes (`…status.` + state), so
    /// a name also takes in every message under it. `journal.window.` alone
    /// would be all of them, and is refused unless it only tests a string.
    #[allow(dead_code)]
    pub fn named_in(&self, file: &str, source: &str) -> Result<MessageIds, String> {
        let mut found = MessageIds::new();
        let stem = MESSAGE_PREFIX.trim_end_matches('.');
        for (at, _) in source.match_indices(stem) {
            let length = source[at..]
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(source.len() - at);
            let name = &source[at..at + length];
            if name.trim_end_matches('.') == stem {
                let before = source[..at].trim_end_matches(['"', '\'', '`']);
                if before.ends_with("startsWith(") {
                    continue;
                }
                return Err(format!(
                    "{file}: a message name starts from `{MESSAGE_PREFIX}` alone, so the build \
                     can't tell which messages the file draws. Write the prefix out as far as it \
                     is fixed."
                ));
            }
            let under = if self.messages.contains_key(name) {
                found.insert(name.to_owned());
                self.ids_under(&format!("{name}."))
            } else {
                let under = self.ids_under(name);
                if under.is_empty() {
                    return Err(format!(
                        "{file}: no message is named, or starts with, {name}"
                    ));
                }
                under
            };
            found.extend(under);
        }
        Ok(found)
    }

    /// One part's file for one language.
    #[allow(dead_code)]
    pub fn part_file(&self, locale: &str, part: &str, ids: &MessageIds) -> String {
        let texts = &self.text[locale];
        let mut text = std::collections::BTreeMap::new();
        let mut messages = std::collections::BTreeMap::new();
        for id in ids {
            let message = &self.messages[id];
            for (name, key) in message.texts(id) {
                text.insert(name, texts[key].as_str());
            }
            if message.format_intent != "text" || !message.arguments.is_empty() {
                messages.insert(
                    id.as_str(),
                    PartMessage {
                        format_intent: &message.format_intent,
                        selector_var: message.selector_var.as_deref(),
                        inline_selectors: message.inline_selectors.as_deref(),
                        enum_values: message.enum_values.as_deref(),
                        enum_default: message.enum_default.as_deref(),
                        arguments: &message.arguments,
                    },
                );
            }
        }
        let json = ascii_json(&PartFile {
            locale,
            part,
            messages: (locale == ARGUMENTS_LOCALE).then_some(messages),
            text,
        });
        if part == CORE_PART {
            format!("(globalThis.__SOLSTONE_I18N_PARTS ??= []).push({json});\n")
        } else {
            json
        }
    }
}

/// JSON with every character past ASCII escaped, as the generated catalog is.
fn ascii_json(value: &impl serde::Serialize) -> String {
    let json = serde_json::to_string(value).expect("a message part serializes");
    let mut ascii = String::with_capacity(json.len());
    for character in json.chars() {
        if character.is_ascii() {
            ascii.push(character);
        } else {
            for unit in character.encode_utf16(&mut [0; 2]) {
                ascii.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    ascii
}

/// The messages of every part: core, one per other view, and the rest.
#[allow(dead_code)]
pub fn message_parts(
    catalog: &MessageCatalog,
    core: MessageIds,
    views: std::collections::BTreeMap<String, MessageIds>,
) -> Result<std::collections::BTreeMap<String, MessageIds>, String> {
    let mut parts = std::collections::BTreeMap::new();
    let mut placed = core.clone();
    for (view, ids) in views {
        if view == CORE_PART || view == REST_PART {
            return Err(format!("a view can't be called {view}: a message part is"));
        }
        placed.extend(ids.iter().cloned());
        parts.insert(view, ids.difference(&core).cloned().collect());
    }
    parts.insert(REST_PART.to_owned(), &catalog.ids() - &placed);
    parts.insert(CORE_PART.to_owned(), core);
    Ok(parts)
}
