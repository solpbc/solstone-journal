// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::fault::Fault;
use crate::target::ftl::{compact_enum_variant_key, compact_message_key, generate_bundle_ftl};
use crate::target::model::TargetBundle;
use std::fs;
use std::path::Path;

pub fn generate_esm_target(
    bundle: &TargetBundle,
    dest_dir: &Path,
    vendor_src_dir: &Path,
) -> Result<(), Vec<Fault>> {
    validate_bundle(bundle)?;

    let esm_root = dest_dir.join("esm");
    let bundle_dir = esm_root.join(&bundle.id);
    fs::create_dir_all(&bundle_dir).map_err(|_| vec![Fault::catalog("io-error")])?;

    // 1. Copy vendored fluent-js tree to esm/vendor/fluent-bundle/
    let vendor_dest = esm_root.join("vendor").join("fluent-bundle");
    if !vendor_dest.exists() {
        fs::create_dir_all(&vendor_dest).map_err(|_| vec![Fault::catalog("io-error")])?;
        copy_dir_recursive(vendor_src_dir, &vendor_dest)
            .map_err(|_| vec![Fault::catalog("io-error")])?;
    }

    // 2. Generate .ftl for each locale and catalogs.mjs
    let mut catalogs_mjs = String::new();
    catalogs_mjs.push_str("// SPDX-License-Identifier: AGPL-3.0-only\n");
    catalogs_mjs.push_str("// Copyright (c) 2026 sol pbc\n\n");
    catalogs_mjs.push_str("export const CATALOGS = {\n");
    for loc in &bundle.locales {
        let ftl_content = generate_bundle_ftl(bundle, &loc.tag).map_err(|f| vec![f])?;
        let ftl_path = bundle_dir.join(format!("{}.ftl", loc.tag));
        fs::write(&ftl_path, ftl_content.as_bytes())
            .map_err(|_| vec![Fault::catalog("io-error")])?;
        catalogs_mjs.push_str(&format!(
            "  {}: {},\n",
            serde_json::to_string(&loc.tag).unwrap(),
            serde_json::to_string(&ftl_content).unwrap()
        ));
    }
    catalogs_mjs.push_str("};\n");
    let catalogs_path = bundle_dir.join("catalogs.mjs");
    fs::write(&catalogs_path, catalogs_mjs.as_bytes())
        .map_err(|_| vec![Fault::catalog("io-error")])?;

    // 3. Generate api.mjs
    let mut api_code = generate_esm_api_code(bundle)?;
    api_code.push_str(NEGOTIATE_ACCEPT_LANGUAGE_JS);
    let api_path = bundle_dir.join("api.mjs");
    fs::write(&api_path, api_code.as_bytes()).map_err(|_| vec![Fault::catalog("io-error")])?;

    Ok(())
}

pub(super) fn validate_bundle(bundle: &TargetBundle) -> Result<(), Vec<Fault>> {
    let mut faults = Vec::new();
    for msg in &bundle.messages {
        let has_locale_formatted = msg
            .meta
            .arguments
            .iter()
            .any(|a| a.numeric_style == Some(crate::vocab::NumericStyle::LocaleFormatted));
        if has_locale_formatted {
            for loc in &bundle.locales {
                if !crate::locale::is_standard_formatting_locale(&loc.tag) {
                    faults.push(Fault::new("locale-formatted", &loc.tag, &msg.id));
                }
            }
        }
    }
    if !faults.is_empty() {
        return Err(faults);
    }

    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let file_name = entry.file_name();
        let dest_child = dst.join(&file_name);
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &dest_child)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), dest_child)?;
        } else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "unsupported vendored file kind",
            ));
        }
    }
    Ok(())
}

pub(super) fn generate_esm_api_code(bundle: &TargetBundle) -> Result<String, Vec<Fault>> {
    generate_js_api_code(bundle, false)
}

pub(super) fn generate_compact_js_api_code(bundle: &TargetBundle) -> Result<String, Vec<Fault>> {
    generate_js_api_code(bundle, true)
}

fn generate_js_api_code(bundle: &TargetBundle, compact_keys: bool) -> Result<String, Vec<Fault>> {
    let mut s = String::new();
    s.push_str("// SPDX-License-Identifier: AGPL-3.0-only\n");
    s.push_str("// Copyright (c) 2026 sol pbc\n\n");
    s.push_str(
        "import { FluentBundle, FluentResource } from \"../vendor/fluent-bundle/index.js\";\n",
    );
    s.push_str("import { CATALOGS } from \"./catalogs.mjs\";\n\n");

    s.push_str("export function cardinal(val) { return { type: \"cardinal\", value: val }; }\n");
    s.push_str("export function integer(val) { return { type: \"integer\", value: val }; }\n\n");

    // Metadata table
    s.push_str("const LOCALES = {\n");
    for loc in &bundle.locales {
        let card = loc.cardinal.as_deref().unwrap_or("und");
        // Number formatting takes the locale; a plural family's id is not one.
        let bundle_locale = if crate::locale::is_standard_formatting_locale(&loc.tag) {
            crate::locale::formatting_tag(&loc.tag)
        } else if card == "ar" {
            card
        } else {
            loc.tag.split('-').next().unwrap_or("und")
        };
        s.push_str(&format!(
            "  \"{}\": {{ bundleLocale: \"{}\", cardinal: \"{}\" }},\n",
            loc.tag, bundle_locale, card
        ));
    }
    s.push_str("};\n\n");

    // The category functions for the families these locales declare.
    s.push_str("const CATEGORIES = {\n");
    let mut seen = Vec::new();
    for loc in &bundle.locales {
        if let Some(id) = loc.cardinal.as_deref()
            && !seen.contains(&id)
            && let Some(family) = crate::plural::family(id)
        {
            seen.push(id);
            s.push_str(&format!(
                "  \"{}\": (n) => {},\n",
                id,
                family.javascript_expression()
            ));
        }
    }
    s.push_str("};\n\n");

    s.push_str("const MESSAGES = {\n");
    for (msg_idx, msg) in bundle.messages.iter().enumerate() {
        let base_key = if compact_keys {
            compact_message_key(msg_idx)
        } else {
            msg.resource_key.clone()
        };
        s.push_str(&format!("  \"{}\": {{\n", msg.id));
        s.push_str(&format!("    resourceKey: \"{base_key}\",\n"));
        s.push_str(&format!(
            "    formatIntent: \"{}\",\n",
            msg.meta.format_intent.as_str()
        ));
        if msg.meta.format_intent == crate::vocab::FormatIntent::Cardinal
            && let Some(sel) = &msg.meta.selector
        {
            s.push_str(&format!("    selectorVar: \"{}\",\n", sel.name));
        }
        let inline_selectors = msg.inline_selectors();
        if !inline_selectors.is_empty() {
            s.push_str(&format!(
                "    inlineSelectors: {},\n",
                serde_json::to_string(&inline_selectors).unwrap()
            ));
        }
        if msg.meta.format_intent == crate::vocab::FormatIntent::Enum
            && let Some(sel) = &msg.meta.selector
        {
            s.push_str(&format!("    selectorVar: \"{}\",\n", sel.name));
            s.push_str("    enumValues: [");
            for (i, v) in sel.enum_values.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                s.push_str(&format!("\"{}\"", v));
            }
            s.push_str("],\n");
            let def = sel
                .enum_default
                .as_deref()
                .ok_or_else(|| vec![Fault::new("enum-variant", "*", &msg.id)])?;
            s.push_str(&format!("    enumDefault: \"{}\",\n", def));
            s.push_str("    variantKeys: {\n");
            for (var_idx, val) in sel.enum_values.iter().enumerate() {
                let var_key = if compact_keys {
                    compact_enum_variant_key(msg_idx, var_idx)
                } else {
                    crate::target::model::enum_variant_resource_key(&msg.resource_key, val)
                };
                s.push_str(&format!("      \"{}\": \"{}\",\n", val, var_key));
            }
            s.push_str("    },\n");
            let def_key = if compact_keys {
                let def_idx = sel
                    .enum_values
                    .iter()
                    .position(|v| v == def)
                    .ok_or_else(|| vec![Fault::new("enum-variant", "*", &msg.id)])?;
                compact_enum_variant_key(msg_idx, def_idx)
            } else {
                crate::target::model::enum_variant_resource_key(&msg.resource_key, def)
            };
            s.push_str(&format!("    defaultKey: \"{}\",\n", def_key));
        }
        s.push_str("    arguments: [\n");
        for arg in &msg.meta.arguments {
            let min_str = arg
                .min
                .map(|m| format!("{}", m))
                .unwrap_or_else(|| "null".to_string());
            let max_str = arg
                .max
                .map(|m| format!("{}", m))
                .unwrap_or_else(|| "null".to_string());
            let num_style = match arg.numeric_style {
                Some(crate::vocab::NumericStyle::LocaleFormatted) => "\"locale-formatted\"",
                _ => "\"ungrouped\"",
            };
            s.push_str(&format!(
                "      {{ name: \"{}\", type: \"{}\", min: {}, max: {}, numericStyle: {} }},\n",
                arg.name,
                arg.arg_type.as_str(),
                min_str,
                max_str,
                num_style
            ));
        }
        s.push_str("    ],\n");
        s.push_str("  },\n");
    }
    s.push_str("};\n\n");

    s.push_str("const BUNDLES = new Map();\n\n");
    s.push_str("function getBundle(locale, useIsolating) {\n");
    s.push_str(
        "  const cacheKey = `${locale}:${useIsolating}`;\n  let bundle = BUNDLES.get(cacheKey);\n",
    );
    s.push_str("  if (!bundle) {\n");
    s.push_str("    const locInfo = LOCALES[locale];\n");
    s.push_str("    if (!locInfo) throw new Error(`Unknown locale: ${locale}`);\n");
    s.push_str("    const ftlSource = CATALOGS[locale];\n");
    s.push_str("    if (ftlSource === undefined) throw new Error(`Unknown catalog: ${locale}`);\n");
    s.push_str("    const resource = new FluentResource(ftlSource);\n");
    s.push_str("    bundle = new FluentBundle(locInfo.bundleLocale, { useIsolating });\n");
    s.push_str("    const errors = bundle.addResource(resource);\n");
    s.push_str(
        "    if (errors.length > 0) throw new Error(`FTL errors: ${errors.join(\", \")}`);\n",
    );
    s.push_str("    BUNDLES.set(cacheKey, bundle);\n");
    s.push_str("  }\n");
    s.push_str("  return bundle;\n");
    s.push_str("}\n\n");

    s.push_str("export function render(locale, messageId, args = [], { useIsolating = true } = {}) {\n  if (typeof useIsolating !== \"boolean\") throw new Error(\"Expected boolean useIsolating\");\n");
    s.push_str("  const locInfo = LOCALES[locale];\n");
    s.push_str("  if (!locInfo) throw new Error(`Unknown locale: ${locale}`);\n\n");

    s.push_str("  const msgInfo = MESSAGES[messageId];\n");
    s.push_str("  if (!msgInfo) throw new Error(`Unknown message: ${messageId}`);\n\n");

    // Check duplicate args
    s.push_str("  const seen = new Set();\n");
    s.push_str("  for (const [k] of args) {\n");
    s.push_str("    if (seen.has(k)) throw new Error(`Duplicate argument: ${k}`);\n");
    s.push_str("    seen.add(k);\n");
    s.push_str("  }\n\n");

    // Check declared args
    s.push_str("  const declaredMap = new Map(msgInfo.arguments.map(a => [a.name, a]));\n");
    s.push_str("  for (const [k] of args) {\n");
    s.push_str("    if (!declaredMap.has(k)) throw new Error(`Unknown argument: ${k}`);\n");
    s.push_str("  }\n");
    s.push_str("  for (const k of declaredMap.keys()) {\n");
    s.push_str("    if (!seen.has(k)) throw new Error(`Missing argument: ${k}`);\n");
    s.push_str("  }\n\n");

    // Type and range check
    s.push_str("  const fArgs = {};\n");
    s.push_str("  let selectedVariant = msgInfo.enumDefault || null;\n\n");
    s.push_str("  for (const [k, v] of args) {\n");
    s.push_str("    const spec = declaredMap.get(k);\n");
    s.push_str("    if (spec.type === \"string\") {\n");
    s.push_str("      if (typeof v !== \"string\") throw new Error(`Expected string for ${k}`);\n");
    s.push_str("      if (msgInfo.formatIntent === \"enum\" && msgInfo.selectorVar === k) {\n");
    s.push_str("        if (msgInfo.enumValues.includes(v)) {\n");
    s.push_str("          selectedVariant = v;\n");
    s.push_str("        } else {\n");
    s.push_str("          selectedVariant = msgInfo.enumDefault;\n");
    s.push_str("        }\n");
    s.push_str("      }\n");
    s.push_str("      fArgs[k] = v;\n");
    s.push_str("    } else if (spec.type === \"boolean\") {\n");
    s.push_str(
        "      if (typeof v !== \"boolean\") throw new Error(`Expected boolean for ${k}`);\n",
    );
    s.push_str("      fArgs[k] = v ? \"true\" : \"false\";\n");
    s.push_str("    } else if (spec.type === \"integer\") {\n");
    s.push_str("      if (v && typeof v === \"object\" && v.type === \"cardinal\") throw new Error(`Expected integer, got cardinal for ${k}`);\n");
    s.push_str("      const num = (v && typeof v === \"object\" && v.type === \"integer\") ? v.value : v;\n");
    s.push_str("      if (typeof num !== \"number\" && typeof num !== \"bigint\") throw new Error(`Expected number for ${k}`);\n");
    s.push_str("      if (typeof num === \"number\" && (!Number.isFinite(num) || !Number.isInteger(num))) throw new Error(`Expected integer number for ${k}`);\n");
    s.push_str("      const nVal = BigInt(num);\n");
    s.push_str("      const minVal = spec.min !== null ? BigInt(spec.min) : -9007199254740991n;\n");
    s.push_str("      const maxVal = spec.max !== null ? BigInt(spec.max) : 9007199254740991n;\n");
    s.push_str("      const effMin = minVal < -9007199254740991n ? -9007199254740991n : minVal;\n");
    s.push_str("      const effMax = maxVal > 9007199254740991n ? 9007199254740991n : maxVal;\n");
    s.push_str(
        "      if (nVal < effMin || nVal > effMax) throw new Error(`Out of range for ${k}`);\n",
    );
    s.push_str("      fArgs[k] = Number(nVal);\n");
    s.push_str("    } else if (spec.type === \"cardinal\") {\n");
    s.push_str("      if (v && typeof v === \"object\" && v.type === \"integer\") throw new Error(`Expected cardinal, got integer for ${k}`);\n");
    s.push_str("      const num = (v && typeof v === \"object\" && v.type === \"cardinal\") ? v.value : v;\n");
    s.push_str("      if (typeof num !== \"number\" && typeof num !== \"bigint\") throw new Error(`Expected number for ${k}`);\n");
    s.push_str("      if (typeof num === \"number\" && (!Number.isFinite(num) || !Number.isInteger(num))) throw new Error(`Expected integer number for ${k}`);\n");
    s.push_str("      const nVal = BigInt(num);\n");
    s.push_str("      const minVal = spec.min !== null ? BigInt(spec.min) : -2147483648n;\n");
    s.push_str("      const maxVal = spec.max !== null ? BigInt(spec.max) : 2147483647n;\n");
    s.push_str("      const effMin = minVal < -2147483648n ? -2147483648n : minVal;\n");
    s.push_str("      const effMax = maxVal > 2147483647n ? 2147483647n : maxVal;\n");
    s.push_str(
        "      if (nVal < effMin || nVal > effMax) throw new Error(`Out of range for ${k}`);\n",
    );
    s.push_str("      fArgs[k] = Number(nVal);\n");
    s.push_str("    }\n");
    s.push_str("  }\n\n");

    s.push_str("  if (msgInfo.formatIntent === \"cardinal\") {\n");
    s.push_str("    const select = CATEGORIES[locInfo.cardinal];\n");
    s.push_str(&format!(
        "    fArgs.{} = select ? select(Math.abs(fArgs[msgInfo.selectorVar])) : \"other\";\n",
        crate::plural::CATEGORY_ARGUMENT
    ));
    if bundle
        .messages
        .iter()
        .any(|msg| !msg.inline_selectors().is_empty())
    {
        s.push_str(&format!("    for (const name of msgInfo.inlineSelectors || []) {{\n      fArgs[\"{}-\" + name] = select ? select(Math.abs(fArgs[name])) : \"other\";\n    }}\n", crate::plural::CATEGORY_ARGUMENT));
    }
    s.push_str("  }\n\n");
    s.push_str("  const bundle = getBundle(locale, useIsolating);\n\n");
    s.push_str("  const targetKey = msgInfo.formatIntent === \"enum\" ? (msgInfo.variantKeys[selectedVariant] || msgInfo.defaultKey) : msgInfo.resourceKey;\n");
    s.push_str("  const message = bundle.getMessage(targetKey);\n");
    s.push_str(
        "  if (!message || !message.value) throw new Error(`Message not found: ${targetKey}`);\n\n",
    );

    s.push_str("  const formatErrors = [];\n");
    s.push_str("  const output = bundle.formatPattern(message.value, fArgs, formatErrors);\n");
    s.push_str("  if (formatErrors.length > 0) throw new Error(`Format error: ${formatErrors.join(\", \")}`);\n");
    s.push_str("  return output;\n");
    s.push_str("}\n");

    Ok(s)
}

const NEGOTIATE_ACCEPT_LANGUAGE_JS: &str = r#"
const DEFAULT_LOCALE_FALLBACK = "en-US";
const Q_VALUE_RE = /^(?:0(?:\.[0-9]{0,3})?|1(?:\.0{0,3})?)$/;
const ES_419_REGIONS = new Set([
  "AR", "BO", "BR", "BZ", "CL", "CO", "CR", "CU", "DO", "EC", "GT", "HN",
  "JP", "MX", "NI", "PA", "PE", "PR", "PY", "SV", "US", "UY", "VE",
]);
const SIBLING_LOCALES = {
  "es": "es-419",
  "es-es": "es-419",
  "es-latn": "es-419",
  "es-latn-es": "es-419",
};

function parseLocaleTag(tag) {
  if (typeof tag !== "string") return null;
  const trimmed = tag.trim();
  if (!trimmed || trimmed === "*") return null;
  try {
    const normalized = trimmed.replace(/_/g, "-");
    const loc = new Intl.Locale(normalized);
    if (!loc.language || loc.language.toLowerCase() === "und") return null;
    const max = loc.maximize();
    return {
      rawLower: trimmed.toLowerCase(),
      normalizedLower: normalized.toLowerCase(),
      baseLower: loc.baseName.toLowerCase(),
      lang: loc.language.toLowerCase(),
      script: loc.script ? loc.script.toLowerCase() : "",
      region: loc.region ? loc.region.toUpperCase() : "",
      maxScript: max.script ? max.script.toLowerCase() : "",
    };
  } catch {
    return null;
  }
}

function parseAcceptLanguageHeader(header) {
  if (typeof header !== "string" || !header.trim()) return [];
  const entries = [];
  const parts = header.split(",");
  for (let index = 0; index < parts.length; index++) {
    const rawPart = parts[index].trim();
    if (!rawPart) continue;
    const segments = rawPart.split(";");
    const tag = segments[0].trim();
    if (!tag || tag === "*") continue;
    let q = 1;
    let sawQ = false;
    let valid = true;
    for (let i = 1; i < segments.length; i++) {
      const param = segments[i].trim();
      if (!param) { valid = false; break; }
      const eq = param.indexOf("=");
      if (eq === -1) { valid = false; break; }
      const name = param.slice(0, eq);
      const value = param.slice(eq + 1);
      if ((name !== "q" && name !== "Q") || sawQ || !Q_VALUE_RE.test(value)) {
        valid = false;
        break;
      }
      sawQ = true;
      q = Number(value);
    }
    if (!valid || !(q > 0)) continue;
    entries.push({ tag, q, index });
  }
  entries.sort((a, b) => (b.q - a.q) || (a.index - b.index));
  return entries;
}

function compilePackagedLocales(packaged) {
  const list = [];
  const byLower = new Map();
  for (const item of packaged) {
    if (typeof item !== "string" || !item) continue;
    const lower = item.toLowerCase();
    if (byLower.has(lower)) continue;
    byLower.set(lower, item);
    list.push({ tag: item, lower, parsed: parseLocaleTag(item) });
  }
  return { list, byLower };
}

function matchSingleLocale(rawTag, compiled, state) {
  const trimmed = rawTag.trim();
  if (!trimmed || trimmed === "*") return null;
  const parsed = parseLocaleTag(trimmed);
  if (!parsed) return null;
  if (parsed.baseLower === "zh" && state.blockBareZh) return null;

  const exact =
    compiled.byLower.get(parsed.rawLower) ||
    compiled.byLower.get(parsed.normalizedLower) ||
    compiled.byLower.get(parsed.baseLower);
  if (exact) return exact;

  const { lang, region, maxScript, baseLower } = parsed;

  if (lang === "zh") {
    if (region) {
      const regionLower = region.toLowerCase();
      const byRegion = compiled.list.find(
        (e) =>
          e.parsed &&
          e.parsed.lang === "zh" &&
          e.parsed.region === region &&
          e.parsed.maxScript === maxScript &&
          e.parsed.baseLower === `zh${e.parsed.script ? `-${e.parsed.script}` : ""}-${regionLower}`
      );
      if (byRegion) return byRegion.tag;
    }
    if (maxScript === "hans") {
      return compiled.byLower.get("zh") || compiled.byLower.get("zh-hans") || null;
    }
    const byScript = compiled.list.find(
      (e) =>
        e.parsed &&
        e.parsed.lang === "zh" &&
        e.parsed.script === maxScript &&
        !e.parsed.region &&
        e.parsed.baseLower === `zh-${maxScript}`
    );
    if (byScript) return byScript.tag;
    state.blockBareZh = true;
    return null;
  }

  if (region) {
    const regionLower = region.toLowerCase();
    const byRegion = compiled.list.find(
      (e) =>
        e.parsed &&
        e.parsed.lang === lang &&
        e.parsed.region === region &&
        e.parsed.maxScript === maxScript &&
        e.parsed.baseLower === `${lang}${e.parsed.script ? `-${e.parsed.script}` : ""}-${regionLower}`
    );
    if (byRegion) return byRegion.tag;
  }

  if (lang === "es" && maxScript === "latn" && region && ES_419_REGIONS.has(region)) {
    const latam = compiled.byLower.get("es-419");
    if (latam) return latam;
  }

  if (parsed.script) {
    const byScript = compiled.list.find(
      (e) =>
        e.parsed &&
        e.parsed.lang === lang &&
        e.parsed.script === parsed.script &&
        !e.parsed.region &&
        e.parsed.baseLower === `${lang}-${parsed.script}`
    );
    if (byScript) return byScript.tag;
  }

  const byLang = compiled.list.find(
    (e) =>
      e.parsed &&
      e.parsed.lang === lang &&
      !e.parsed.script &&
      !e.parsed.region &&
      e.parsed.baseLower === lang &&
      e.parsed.maxScript === maxScript
  );
  if (byLang) return byLang.tag;

  const sibling = SIBLING_LOCALES[baseLower];
  if (sibling) {
    const target = compiled.byLower.get(sibling);
    if (target) return target;
  }

  // Brazilian Portuguese is the only Portuguese we write, so every Latin-script
  // Portuguese preference reads it unless a closer catalog is packaged.
  if (lang === "pt" && maxScript === "latn") {
    const brazilian = compiled.byLower.get("pt-br");
    if (brazilian) return brazilian;
  }

  if (lang === "en" && maxScript === "latn") {
    const enUs = compiled.byLower.get("en-us");
    if (enUs) return enUs;
  }

  return null;
}

export function negotiateAcceptLanguage(header, packaged = Object.keys(LOCALES), options = {}) {
  const fallback =
    options && options.fallback !== undefined ? options.fallback : DEFAULT_LOCALE_FALLBACK;
  if (typeof header !== "string") return fallback;
  if (
    packaged == null ||
    typeof packaged === "string" ||
    typeof packaged[Symbol.iterator] !== "function"
  ) {
    return fallback;
  }
  const compiled = compilePackagedLocales(packaged);
  if (compiled.list.length === 0) return fallback;
  const preferences = parseAcceptLanguageHeader(header);
  const state = { blockBareZh: false };
  for (const pref of preferences) {
    const matched = matchSingleLocale(pref.tag, compiled, state);
    if (matched !== null) return matched;
  }
  return fallback;
}
"#;
