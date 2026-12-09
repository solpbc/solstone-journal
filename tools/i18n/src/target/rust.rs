// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::fault::Fault;
use crate::target::deflate::{EMITTED_DECOMPRESS_DEFLATE_RS, compress_deflate, decompress_deflate};
use crate::target::ftl::{
    compact_enum_variant_key, compact_message_key, generate_bundle_ftl, generate_compact_bundle_ftl,
};
use crate::target::model::TargetBundle;
use crate::vocab::{FormatIntent, ScalarType};
use fluent_bundle::{FluentBundle, FluentResource};
use std::fs;
use std::path::Path;

pub fn generate_rust_target(bundle: &TargetBundle, dest_dir: &Path) -> Result<(), Vec<Fault>> {
    for msg in &bundle.messages {
        for arg in &msg.meta.arguments {
            if arg.numeric_style == Some(crate::vocab::NumericStyle::LocaleFormatted) {
                return Err(vec![Fault::new("locale-formatted", "*", &msg.id)]);
            }
        }
    }

    let bundle_dir = dest_dir.join("rust").join(&bundle.id);
    fs::create_dir_all(&bundle_dir).map_err(|_| vec![Fault::catalog("io-error")])?;

    // 1. Generate raw .ftl (retained on disk for inspection and locale discovery)
    //    and compact-keyed RFC 1951 DEFLATE .ftl.deflate (embedded once per locale in api.rs).
    for loc in &bundle.locales {
        let ftl_content = generate_bundle_ftl(bundle, &loc.tag).map_err(|f| vec![f])?;
        let ftl_path = bundle_dir.join(format!("{}.ftl", loc.tag));
        fs::write(&ftl_path, ftl_content.as_bytes())
            .map_err(|_| vec![Fault::catalog("io-error")])?;

        let compact_ftl = generate_compact_bundle_ftl(bundle, &loc.tag).map_err(|f| vec![f])?;
        let compressed = compress_deflate(compact_ftl.as_bytes()).map_err(|f| vec![f])?;
        let verified =
            decompress_deflate(&compressed).map_err(|()| vec![Fault::catalog("io-error")])?;
        if verified != compact_ftl.as_bytes() {
            return Err(vec![Fault::catalog("io-error")]);
        }
        verify_compact_ftl_alignment(bundle, &compact_ftl).map_err(|f| vec![f])?;
        let deflate_path = bundle_dir.join(format!("{}.ftl.deflate", loc.tag));
        fs::write(&deflate_path, &compressed).map_err(|_| vec![Fault::catalog("io-error")])?;
    }

    // 2. Generate table-driven api.rs
    let api_code = generate_rust_api_code(bundle).map_err(|f| vec![f])?;
    let api_path = bundle_dir.join("api.rs");
    fs::write(&api_path, api_code.as_bytes()).map_err(|_| vec![Fault::catalog("io-error")])?;

    Ok(())
}

fn verify_compact_ftl_alignment(bundle: &TargetBundle, compact_ftl: &str) -> Result<(), Fault> {
    let resource = FluentResource::try_new(compact_ftl.to_string())
        .map_err(|_| Fault::catalog("resource-format"))?;
    let lang = "en"
        .parse()
        .map_err(|_| Fault::catalog("resource-format"))?;
    let mut check_bundle = FluentBundle::new(vec![lang]);
    check_bundle
        .add_resource(resource)
        .map_err(|_| Fault::catalog("resource-format"))?;
    for (msg_idx, msg) in bundle.messages.iter().enumerate() {
        match msg.meta.format_intent {
            FormatIntent::Text | FormatIntent::Cardinal => {
                let key = compact_message_key(msg_idx);
                if check_bundle.get_message(&key).is_none() {
                    return Err(Fault::catalog("io-error"));
                }
            }
            FormatIntent::Enum => {
                let sel = msg
                    .meta
                    .selector
                    .as_ref()
                    .ok_or_else(|| Fault::catalog("invalid-metadata"))?;
                for var_idx in 0..sel.enum_values.len() {
                    let key = compact_enum_variant_key(msg_idx, var_idx);
                    if check_bundle.get_message(&key).is_none() {
                        return Err(Fault::catalog("io-error"));
                    }
                }
            }
        }
    }
    Ok(())
}

/// The category function for the families this bundle's locales declare.
fn plural_category_fn(bundle: &TargetBundle) -> String {
    let mut s = String::new();
    s.push_str("#[allow(dead_code, unused_parens)]\n");
    s.push_str(
        "fn plural_category(family: Option<&str>, count: i64) -> &'static str {\n    let n = count.unsigned_abs();\n    let _ = n;\n    match family {\n",
    );
    let mut seen = Vec::new();
    for loc in &bundle.locales {
        let Some(id) = loc.cardinal.as_deref() else {
            continue;
        };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        if let Some(family) = crate::plural::family(id) {
            s.push_str(&format!(
                "        Some(\"{}\") => {},\n",
                id,
                family.rust_expression()
            ));
        }
    }
    s.push_str("        _ => \"other\",\n    }\n}\n\n");
    s
}

fn generate_rust_api_code(bundle: &TargetBundle) -> Result<String, Fault> {
    let mut s = String::new();
    s.push_str("// SPDX-License-Identifier: AGPL-3.0-only\n");
    s.push_str("// Copyright (c) 2026 sol pbc\n\n");
    s.push_str("use fluent_bundle::{FluentArgs, FluentResource, FluentValue};\n");
    s.push_str("use fluent_bundle::concurrent::FluentBundle;\n");
    s.push_str("use std::{collections::HashSet, sync::OnceLock};\n\n");

    s.push_str("#[allow(dead_code)]\n");
    s.push_str("#[derive(Clone, Debug, PartialEq)]\n");
    s.push_str("pub enum Value<'a> {\n");
    s.push_str("    String(&'a str),\n");
    s.push_str("    Boolean(bool),\n");
    s.push_str("    Integer(i64),\n");
    s.push_str("    Cardinal(i64),\n");
    s.push_str("}\n\n");

    s.push_str("#[allow(dead_code)]\n");
    s.push_str("#[derive(Clone, Debug, Eq, PartialEq)]\n");
    s.push_str("pub enum RenderError {\n");
    s.push_str("    UnknownLocale,\n");
    s.push_str("    UnknownMessage,\n");
    s.push_str("    MissingArgument(String),\n");
    s.push_str("    UnknownArgument(String),\n");
    s.push_str("    DuplicateArgument(String),\n");
    s.push_str("    InvalidArgumentType(String),\n");
    s.push_str("    OutOfRange(String),\n");
    s.push_str("    FormatFailed,\n");
    s.push_str("}\n\n");

    // MessageId enum
    s.push_str("#[allow(dead_code, non_camel_case_types)]\n");
    s.push_str("#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]\n");
    s.push_str("pub enum MessageId {\n");
    for msg in &bundle.messages {
        s.push_str(&format!("    {},\n", msg.resource_key));
    }
    s.push_str("}\n\n");

    // Single compressed FTL embed per locale shared across isolate=false and isolate=true.
    for (idx, loc) in bundle.locales.iter().enumerate() {
        s.push_str(&format!(
            "static FTL_{idx}: &[u8] = include_bytes!(\"{tag}.ftl.deflate\");\n",
            tag = loc.tag,
        ));
    }
    if !bundle.locales.is_empty() {
        s.push('\n');
    }

    s.push_str(&plural_category_fn(bundle));

    s.push_str(
        "#[allow(dead_code)]\npub fn render_dotted(locale: &str, dotted_id: &str, args: &[(&str, Value)]) -> Result<String, RenderError> { render_dotted_with_options(locale, dotted_id, args, true) }\n\n",
    );
    s.push_str(
        "#[allow(dead_code)]\npub fn render_dotted_with_options(locale: &str, dotted_id: &str, args: &[(&str, Value)], use_isolating: bool) -> Result<String, RenderError> {\n",
    );
    s.push_str("    static IDS: &[(&str, usize)] = &[\n");
    let mut by_name: Vec<(usize, &crate::target::model::TargetMessage)> =
        bundle.messages.iter().enumerate().collect();
    by_name.sort_by_key(|(_, message)| &message.id);
    for (msg_idx, msg) in by_name {
        s.push_str(&format!("        (\"{}\", {msg_idx}),\n", msg.id));
    }
    s.push_str(
        "    ];\n    let pos = IDS.binary_search_by_key(&dotted_id, |(name, _)| *name).map_err(|_| RenderError::UnknownMessage)?;\n    render_index(locale, IDS[pos].1, args, use_isolating)\n}\n\n",
    );

    s.push_str(
        "#[allow(dead_code)]\npub fn render(locale: &str, id: MessageId, args: &[(&str, Value)]) -> Result<String, RenderError> { render_with_options(locale, id, args, true) }\n\n",
    );
    s.push_str(
        "#[allow(dead_code)]\npub fn render_with_options(locale: &str, id: MessageId, args: &[(&str, Value)], use_isolating: bool) -> Result<String, RenderError> {\n    render_index(locale, id as usize, args, use_isolating)\n}\n\n",
    );

    s.push_str(
        "fn render_index(locale: &str, index: usize, args: &[(&str, Value)], use_isolating: bool) -> Result<String, RenderError> {\n",
    );
    s.push_str("    let mut seen = HashSet::new();\n");
    s.push_str("    for (name, _) in args {\n");
    s.push_str("        if !seen.insert(*name) {\n");
    s.push_str("            return Err(RenderError::DuplicateArgument((*name).to_string()));\n");
    s.push_str("        }\n");
    s.push_str("    }\n\n");

    s.push_str("    let (bundle, cardinal_rule) = match (locale, use_isolating) {\n");
    for (idx, loc) in bundle.locales.iter().enumerate() {
        let card_opt = match &loc.cardinal {
            Some(c) => format!("Some(\"{}\")", c),
            None => "None".to_string(),
        };
        for isolate in [false, true] {
            s.push_str(&format!(
                "        (\"{tag}\", {isolate}) => {{\n            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();\n            (BUNDLE.get_or_init(|| load_bundle(FTL_{idx}, {isolate})), {card_opt})\n        }}\n",
                tag = loc.tag,
            ));
        }
    }
    s.push_str("        _ => return Err(RenderError::UnknownLocale),\n");
    s.push_str("    };\n\n");

    s.push_str("    let (res_key, fluent_args) = prepare_message(&MESSAGES[index], args, cardinal_rule)?;\n");
    s.push_str("    let bundle = bundle.as_ref().map_err(Clone::clone)?;\n");
    s.push_str("    let msg = bundle.get_message(res_key).ok_or(RenderError::FormatFailed)?;\n");
    s.push_str("    let pattern = msg.value().ok_or(RenderError::FormatFailed)?;\n");
    s.push_str("    let mut errs = vec![];\n");
    s.push_str(
        "    let formatted = bundle.format_pattern(pattern, Some(&fluent_args), &mut errs);\n",
    );
    s.push_str("    if !errs.is_empty() {\n");
    s.push_str("        return Err(RenderError::FormatFailed);\n");
    s.push_str("    }\n");
    s.push_str("    Ok(formatted.into_owned())\n");
    s.push_str("}\n\n");

    // Table descriptor definitions and compact constructors.
    s.push_str(
        r#"#[allow(dead_code)]
#[derive(Clone, Copy)]
enum ArgType {
    String,
    Boolean,
    Integer,
    Cardinal,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct ArgDesc {
    name: &'static str,
    kind: ArgType,
    min: i64,
    max: i64,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum Intent {
    Text,
    Enum {
        selector_idx: usize,
        variants: &'static [(&'static str, &'static str)],
        default_key: &'static str,
    },
    Cardinal {
        selector_idx: usize,
        inline_selectors: &'static [(&'static str, usize)],
    },
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct MessageDesc {
    key: &'static str,
    args: &'static [ArgDesc],
    intent: Intent,
}

#[allow(dead_code)]
const fn text_msg(key: &'static str, args: &'static [ArgDesc]) -> MessageDesc {
    MessageDesc { key, args, intent: Intent::Text }
}

#[allow(dead_code)]
const fn arg_s(name: &'static str) -> ArgDesc {
    ArgDesc { name, kind: ArgType::String, min: 0, max: 0 }
}

#[allow(dead_code)]
const fn arg_b(name: &'static str) -> ArgDesc {
    ArgDesc { name, kind: ArgType::Boolean, min: 0, max: 0 }
}

#[allow(dead_code)]
const fn arg_i(name: &'static str, min: i64, max: i64) -> ArgDesc {
    ArgDesc { name, kind: ArgType::Integer, min, max }
}

#[allow(dead_code)]
const fn arg_c(name: &'static str, min: i64, max: i64) -> ArgDesc {
    ArgDesc { name, kind: ArgType::Cardinal, min, max }
}

"#,
    );

    const INT_MIN: i64 = -9_007_199_254_740_991;
    const INT_MAX: i64 = 9_007_199_254_740_991;
    const CARD_MIN: i64 = -2_147_483_648;
    const CARD_MAX: i64 = 2_147_483_647;

    s.push_str("static MESSAGES: &[MessageDesc] = &[\n");
    for (msg_idx, msg) in bundle.messages.iter().enumerate() {
        let compact_key = compact_message_key(msg_idx);
        let args_expr = if msg.meta.arguments.is_empty() {
            "&[]".to_string()
        } else {
            let mut parts = Vec::with_capacity(msg.meta.arguments.len());
            for arg in &msg.meta.arguments {
                match arg.arg_type {
                    ScalarType::String => parts.push(format!("arg_s(\"{}\")", arg.name)),
                    ScalarType::Boolean => parts.push(format!("arg_b(\"{}\")", arg.name)),
                    ScalarType::Integer => {
                        let eff_min = arg.min.map(|m| m as i64).unwrap_or(INT_MIN).max(INT_MIN);
                        let eff_max = arg.max.map(|m| m as i64).unwrap_or(INT_MAX).min(INT_MAX);
                        parts.push(format!("arg_i(\"{}\", {eff_min}, {eff_max})", arg.name));
                    }
                    ScalarType::Cardinal => {
                        let eff_min = arg.min.map(|m| m as i64).unwrap_or(CARD_MIN).max(CARD_MIN);
                        let eff_max = arg.max.map(|m| m as i64).unwrap_or(CARD_MAX).min(CARD_MAX);
                        parts.push(format!("arg_c(\"{}\", {eff_min}, {eff_max})", arg.name));
                    }
                }
            }
            format!("&[{}]", parts.join(", "))
        };

        match msg.meta.format_intent {
            FormatIntent::Text => {
                s.push_str(&format!("    text_msg(\"{compact_key}\", {args_expr}),\n"));
            }
            FormatIntent::Enum => {
                let sel = msg
                    .meta
                    .selector
                    .as_ref()
                    .ok_or_else(|| Fault::catalog("invalid-metadata"))?;
                let def_val = sel
                    .enum_default
                    .as_deref()
                    .ok_or_else(|| Fault::new("enum-variant", "*", &msg.id))?;
                let sel_idx = msg
                    .meta
                    .arguments
                    .iter()
                    .position(|a| a.name == sel.name)
                    .ok_or_else(|| Fault::catalog("invalid-metadata"))?;
                let mut variants = Vec::with_capacity(sel.enum_values.len());
                for (var_idx, val) in sel.enum_values.iter().enumerate() {
                    let var_key = compact_enum_variant_key(msg_idx, var_idx);
                    variants.push(format!("(\"{val}\", \"{var_key}\")"));
                }
                let def_idx = sel
                    .enum_values
                    .iter()
                    .position(|v| v == def_val)
                    .ok_or_else(|| Fault::new("enum-variant", "*", &msg.id))?;
                let def_key = compact_enum_variant_key(msg_idx, def_idx);
                s.push_str(&format!(
                    "    MessageDesc {{ key: \"{compact_key}\", args: {args_expr}, intent: Intent::Enum {{ selector_idx: {sel_idx}, variants: &[{}], default_key: \"{def_key}\" }} }},\n",
                    variants.join(", "),
                ));
            }
            FormatIntent::Cardinal => {
                let selector = msg
                    .meta
                    .selector
                    .as_ref()
                    .ok_or_else(|| Fault::catalog("invalid-metadata"))?;
                let sel_idx = msg
                    .meta
                    .arguments
                    .iter()
                    .position(|arg| arg.name == selector.name)
                    .ok_or_else(|| Fault::catalog("invalid-metadata"))?;
                let mut inlines = Vec::new();
                for name in msg.inline_selectors() {
                    let inline_idx = msg
                        .meta
                        .arguments
                        .iter()
                        .position(|arg| arg.name == name)
                        .ok_or_else(|| Fault::catalog("invalid-metadata"))?;
                    let inline_arg = crate::plural::inline_category_argument(name);
                    inlines.push(format!("(\"{inline_arg}\", {inline_idx})"));
                }
                s.push_str(&format!(
                    "    MessageDesc {{ key: \"{compact_key}\", args: {args_expr}, intent: Intent::Cardinal {{ selector_idx: {sel_idx}, inline_selectors: &[{}] }} }},\n",
                    inlines.join(", ")
                ));
            }
        }
    }
    s.push_str("];\n\n");

    s.push_str(&format!(
        r#"fn prepare_message(
    desc: &MessageDesc,
    args: &[(&str, Value)],
    cardinal_rule: Option<&str>,
) -> Result<(&'static str, FluentArgs<'static>), RenderError> {{
    for (name, _) in args {{
        if !desc.args.iter().any(|arg| arg.name == *name) {{
            return Err(RenderError::UnknownArgument((*name).to_string()));
        }}
    }}
    let mut f_args = FluentArgs::new();
    let mut enum_selector: Option<&str> = None;
    let mut numeric_values: Vec<(usize, i64)> = Vec::new();
    let track_numeric = matches!(desc.intent, Intent::Cardinal {{ .. }});

    for (idx, arg) in desc.args.iter().enumerate() {{
        let val = &args
            .iter()
            .find(|(n, _)| *n == arg.name)
            .ok_or_else(|| RenderError::MissingArgument(arg.name.to_string()))?
            .1;
        match arg.kind {{
            ArgType::String => match val {{
                Value::String(s) => {{
                    if matches!(desc.intent, Intent::Enum {{ selector_idx, .. }} if selector_idx == idx) {{
                        enum_selector = Some(*s);
                    }}
                    f_args.set(arg.name, FluentValue::from((*s).to_string()));
                }}
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            }},
            ArgType::Boolean => match val {{
                Value::Boolean(b) => {{
                    f_args.set(arg.name, FluentValue::from(if *b {{ "true" }} else {{ "false" }}));
                }}
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            }},
            ArgType::Integer => match val {{
                Value::Integer(i) => {{
                    if *i < arg.min || *i > arg.max {{
                        return Err(RenderError::OutOfRange(arg.name.to_string()));
                    }}
                    if track_numeric {{
                        numeric_values.push((idx, *i));
                    }}
                    f_args.set(arg.name, FluentValue::from(*i));
                }}
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            }},
            ArgType::Cardinal => match val {{
                Value::Cardinal(c) => {{
                    if *c < arg.min || *c > arg.max {{
                        return Err(RenderError::OutOfRange(arg.name.to_string()));
                    }}
                    if track_numeric {{
                        numeric_values.push((idx, *c));
                    }}
                    f_args.set(arg.name, FluentValue::from(*c));
                }}
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            }},
        }}
    }}

    match desc.intent {{
        Intent::Text => Ok((desc.key, f_args)),
        Intent::Enum {{
            variants,
            default_key,
            ..
        }} => {{
            let selected = enum_selector.ok_or(RenderError::FormatFailed)?;
            let target_key = variants
                .iter()
                .find(|(variant, _)| *variant == selected)
                .map_or(default_key, |(_, key)| *key);
            Ok((target_key, f_args))
        }}
        Intent::Cardinal {{
            selector_idx,
            inline_selectors,
        }} => {{
            let count = numeric_values
                .iter()
                .find(|(idx, _)| *idx == selector_idx)
                .map(|(_, value)| *value)
                .ok_or(RenderError::FormatFailed)?;
            f_args.set("{cat_arg}", plural_category(cardinal_rule, count));
            for (inline_arg, inline_idx) in inline_selectors {{
                let inline_count = numeric_values
                    .iter()
                    .find(|(idx, _)| *idx == *inline_idx)
                    .map(|(_, value)| *value)
                    .ok_or(RenderError::FormatFailed)?;
                f_args.set(*inline_arg, plural_category(cardinal_rule, inline_count));
            }}
            Ok((desc.key, f_args))
        }}
    }}
}}

{inflate_fn}

fn load_bundle(compressed: &[u8], use_isolating: bool) -> Result<FluentBundle<FluentResource>, RenderError> {{
    let ftl = decompress_deflate(compressed)?;
    let lang = "und".parse().map_err(|_| RenderError::FormatFailed)?;
    let mut bundle = FluentBundle::new_concurrent(vec![lang]);
    bundle.set_use_isolating(use_isolating);
    let _ = bundle.add_builtins();
    let resource = FluentResource::try_new(ftl).map_err(|_| RenderError::FormatFailed)?;
    bundle.add_resource(resource).map_err(|_| RenderError::FormatFailed)?;
    Ok(bundle)
}}
"#,
        cat_arg = crate::plural::CATEGORY_ARGUMENT,
        inflate_fn = EMITTED_DECOMPRESS_DEFLATE_RS,
    ));

    Ok(s)
}
