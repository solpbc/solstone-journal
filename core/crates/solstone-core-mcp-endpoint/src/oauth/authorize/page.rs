// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{
    ConsentPreset, ConsentSelection, ConsentStage, OAuthRuntime, RegisteredClient, checked,
    consent_csp, html_escape, html_status_with_csp, parse_redirect_uri, redirect_host_label,
    redirect_origin,
};
use crate::http1::HttpResponse;
use solstone_core_format::content::kinds::{KindSpec, PermissionGroup, PlacesPrecision};
use solstone_core_window_catalog::{self as catalog, Value, html, text};

// This marker only occurs in the renderer's input. Insert escaped owner text
// or the escaped callback host in trusted emphasis markup after escaping the
// surrounding text. Neither the client nor a translation supplies HTML.
const INLINE: &str = "\u{fdd0}";

const CHECK_ICON: &str = r#"<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="20 6 9 17 4 12"/></svg>"#;

const EVERYDAY_ORDER: &[&str] = &[
    "facets",
    "entities",
    "transcripts",
    "calendar",
    "notes",
    "documents",
];

const SENSITIVE_ORDER: &[&str] = &[
    "messages",
    "glows",
    "screen_text",
    "body",
    "places",
    "photos",
    "transactions",
    "home",
    "social",
];

fn inline_html(locale: &str, id: &str, name: &str, escaped: &str) -> String {
    let words = catalog::strings(locale, id, [(name, INLINE)]);
    insert_inline(&words, escaped)
}

fn insert_inline(words: &str, escaped: &str) -> String {
    words
        .split(INLINE)
        .map(catalog::escape_html)
        .collect::<Vec<_>>()
        .join(escaped)
}

fn kind_by_word(word: &str) -> Option<&'static KindSpec> {
    solstone_core_format::content::kinds::permission_kinds().find(|spec| spec.stored_word == word)
}

fn options_of(spec: &KindSpec) -> impl Iterator<Item = &'static KindSpec> {
    let parent = spec.stored_word;
    solstone_core_format::content::kinds::permission_kinds()
        .filter(move |child| child.option_of() == Some(parent))
}

fn kind_label(locale: &str, spec: &KindSpec) -> String {
    let copy = spec
        .permission_copy
        .expect("registered permissions have copy");
    html_escape(&copy.render_label(|id| text(locale, id)))
}

fn kind_description(locale: &str, spec: &KindSpec) -> String {
    let copy = spec
        .permission_copy
        .expect("registered permissions have copy");
    html_escape(&copy.render_description(|id| text(locale, id)))
}

fn render_diff_item(locale: &str, label_html: &str, included: bool) -> String {
    if included {
        format!(
            r#"<span class="diff-item is-on"><span class="diff-icon" aria-hidden="true">&#x2713;</span><span class="sr-only">{} </span><span>{label_html}</span></span>"#,
            html(locale, "journal.window.oauth.receipt.sr.included"),
        )
    } else {
        format!(
            r#"<span class="diff-item is-off"><span class="diff-icon" aria-hidden="true">&#x00d7;</span><span class="sr-only">{} </span><s>{label_html}</s></span>"#,
            html(locale, "journal.window.oauth.receipt.sr.not.included"),
        )
    }
}

fn ordered_top_level_kinds(group: PermissionGroup) -> Vec<&'static KindSpec> {
    let preferred = match group {
        PermissionGroup::Everyday => EVERYDAY_ORDER,
        PermissionGroup::Sensitive => SENSITIVE_ORDER,
    };
    let mut ordered = Vec::new();
    for word in preferred {
        if let Some(spec) = kind_by_word(word)
            && spec.option_of().is_none()
            && spec.permission_group() == group
        {
            ordered.push(spec);
        }
    }
    for spec in solstone_core_format::content::kinds::permission_kinds() {
        if spec.option_of().is_none()
            && spec.permission_group() == group
            && !ordered
                .iter()
                .any(|seen| seen.stored_word == spec.stored_word)
        {
            ordered.push(spec);
        }
    }
    ordered
}

fn extra_label(locale: &str, spec: &KindSpec) -> String {
    match spec.stored_word {
        "audio_media" => html(locale, "journal.window.oauth.receipt.extra.audio"),
        "screenshots" => html(locale, "journal.window.oauth.receipt.extra.screenshots"),
        "womens_health" => html(locale, "journal.window.oauth.receipt.extra.cycle"),
        _ => kind_label(locale, spec),
    }
}

fn render_preset_receipt(locale: &str, is_everything: bool) -> String {
    let preset_words: Vec<String> = if is_everything {
        solstone_core_format::content::kinds::everything_permission_words()
    } else {
        solstone_core_format::content::kinds::default_permission_words()
            .map(str::to_owned)
            .collect()
    };
    let has_word = |word: &str| preset_words.iter().any(|w| w == word);

    let everyday_specs = ordered_top_level_kinds(PermissionGroup::Everyday);
    let sensitive_specs = ordered_top_level_kinds(PermissionGroup::Sensitive);
    let extra_specs: Vec<&'static KindSpec> =
        solstone_core_format::content::kinds::permission_kinds()
            .filter(|spec| spec.option_of().is_some() && !spec.checked_by_default)
            .collect();

    let everyday_items = everyday_specs
        .iter()
        .map(|spec| {
            render_diff_item(
                locale,
                &kind_label(locale, spec),
                has_word(spec.stored_word),
            )
        })
        .collect::<String>();
    let sensitive_items = sensitive_specs
        .iter()
        .map(|spec| {
            render_diff_item(
                locale,
                &kind_label(locale, spec),
                has_word(spec.stored_word),
            )
        })
        .collect::<String>();
    let extra_items = extra_specs
        .iter()
        .map(|spec| {
            render_diff_item(
                locale,
                &extra_label(locale, spec),
                has_word(spec.stored_word),
            )
        })
        .collect::<String>();

    let total_top = everyday_specs.len() + sensitive_specs.len();
    let included_top = everyday_specs
        .iter()
        .chain(sensitive_specs.iter())
        .filter(|spec| has_word(spec.stored_word))
        .count();
    let excluded_top = total_top.saturating_sub(included_top);
    let total_s = total_top.to_string();
    let included_s = included_top.to_string();
    let excluded_s = excluded_top.to_string();
    let count_text = if excluded_top == 0 {
        catalog::escape_html(&catalog::strings(
            locale,
            "journal.window.oauth.receipt.kinds.count.all",
            [("total", total_s.as_str())],
        ))
    } else {
        catalog::escape_html(&catalog::strings(
            locale,
            "journal.window.oauth.receipt.kinds.count.partial",
            [
                ("included", included_s.as_str()),
                ("total", total_s.as_str()),
                ("excluded", excluded_s.as_str()),
            ],
        ))
    };

    let band_status = |specs: &[&'static KindSpec]| -> String {
        let band_total = specs.len();
        let band_included = specs
            .iter()
            .filter(|spec| has_word(spec.stored_word))
            .count();
        if band_included == 0 {
            html(locale, "journal.window.oauth.receipt.status.left.out")
        } else if band_included == band_total {
            html(locale, "journal.window.oauth.receipt.status.included")
        } else {
            let inc = band_included.to_string();
            let tot = band_total.to_string();
            catalog::escape_html(&catalog::strings(
                locale,
                "journal.window.oauth.receipt.status.partial",
                [("included", inc.as_str()), ("total", tot.as_str())],
            ))
        }
    };
    let sensitive_status = band_status(&sensitive_specs);
    let extras_status = band_status(&extra_specs);

    let tiles_row = if cfg!(feature = "tiles-dev") {
        format!(
            r#"<div class="receipt-row"><span class="receipt-k">{tiles_k}</span><span class="receipt-v">{tiles_item}<span class="receipt-note">{tiles_note}</span></span></div>"#,
            tiles_k = html(locale, "journal.window.agents.tiles.permission.heading"),
            tiles_item = render_diff_item(
                locale,
                &html(locale, "journal.window.agents.tiles.permission.label"),
                true,
            ),
            tiles_note = html(locale, "journal.window.oauth.receipt.tiles.note"),
        )
    } else {
        String::new()
    };

    format!(
        r#"<div class="receipt-box"><div class="receipt-row"><span class="receipt-k">{facets_k}</span><span class="receipt-v">{facets_all}<span class="receipt-note">{facets_note}</span></span></div><div class="receipt-row is-stacked"><div class="diff-head"><span class="receipt-k">{kinds_k}</span><span class="diff-count">{count_text}</span></div><div class="diff-band"><p class="diff-band-label"><span>{band_everyday}</span></p><div class="diff-grid">{everyday_items}</div></div><div class="diff-band"><p class="diff-band-label"><span>{band_sensitive}</span><span>{sensitive_status}</span></p><div class="diff-grid">{sensitive_items}</div></div><div class="diff-band"><p class="diff-band-label"><span>{band_extras}</span><span>{extras_status}</span></p><div class="diff-grid is-extras">{extra_items}</div></div></div>{tiles_row}<div class="receipt-row"><span class="receipt-k">{can_save_k}</span><span class="receipt-v">{own_notes}</span></div></div>"#,
        facets_k = html(locale, "journal.window.agents.visible.text.facets"),
        facets_all = html(locale, "journal.window.oauth.receipt.facets.all"),
        facets_note = html(locale, "journal.window.oauth.receipt.facets.note"),
        kinds_k = html(locale, "journal.window.oauth.receipt.kinds"),
        band_everyday = html(locale, "journal.window.oauth.receipt.band.everyday"),
        band_sensitive = html(locale, "journal.window.oauth.receipt.band.sensitive"),
        band_extras = html(locale, "journal.window.oauth.receipt.band.extras"),
        can_save_k = html(locale, "journal.window.oauth.receipt.can.save"),
        own_notes = html(locale, "journal.window.oauth.receipt.own.notes"),
    )
}

fn render_tiles_checkbox(locale: &str, selection: &ConsentSelection) -> String {
    if !cfg!(feature = "tiles-dev") {
        return String::new();
    }
    format!(
        r#"<h2>{heading}</h2><div class="facets-card" data-tiles-permission-card><label class="check-row"><input type="checkbox" name="tiles" value="1"{chk}><span class="check-main"><span class="check-label">{label}</span><span class="check-desc">{desc}</span></span></label></div>"#,
        heading = html(locale, "journal.window.agents.tiles.permission.heading"),
        chk = checked(selection.tiles),
        label = html(locale, "journal.window.agents.tiles.permission.label"),
        desc = html(locale, "journal.window.agents.tiles.permission.description"),
    )
}

fn render_kind_item(locale: &str, spec: &KindSpec, selection: &ConsentSelection) -> String {
    let mut sub = String::new();
    let mut children = options_of(spec).peekable();
    if children.peek().is_some() {
        let rows = children
            .map(|child| {
                format!(
                    r#"<label class="check-row"><input type="checkbox" name="category" value="{word}"{chk}><span class="check-main"><span class="check-label">{label}</span><span class="check-desc">{desc}</span></span></label>"#,
                    word = child.stored_word,
                    chk = checked(selection.categories.iter().any(|w| w == spec.stored_word) && selection.categories.iter().any(|w| w == child.stored_word)),
                    label = kind_label(locale, child),
                    desc = kind_description(locale, child),
                )
            })
            .collect::<String>();
        sub.push_str(&format!(r#"<div class="sub-wrap">{rows}</div>"#));
    }
    if spec.stored_word == "places" {
        let options = [
            (
                PlacesPrecision::Full,
                "journal.window.agents.permission.places.precision.full.label",
                "journal.window.agents.permission.places.precision.full.description",
            ),
            (
                PlacesPrecision::Approx,
                "journal.window.agents.permission.places.precision.approx.label",
                "journal.window.agents.permission.places.precision.approx.description",
            ),
            (
                PlacesPrecision::NamesOnly,
                "journal.window.agents.permission.places.precision.names.label",
                "journal.window.agents.permission.places.precision.names.description",
            ),
        ]
        .into_iter()
        .map(|(tier, label_id, desc_id)| {
            format!(
                r#"<label class="check-row"><input type="radio" name="places_precision" value="{val}"{chk}><span class="check-main"><span class="check-label">{label}</span><span class="check-desc">{desc}</span></span></label>"#,
                val = tier.wire_value(),
                chk = checked(selection.places_precision == tier),
                label = html(locale, label_id),
                desc = html(locale, desc_id),
            )
        })
        .collect::<String>();
        sub.push_str(&format!(
            r#"<fieldset class="sub-wrap"><legend class="sub-legend">{}</legend>{options}</fieldset>"#,
            html(
                locale,
                "journal.window.agents.permission.places.precision.heading"
            )
        ));
    }
    format!(
        r#"<div class="kind-item"><label class="check-row"><input type="checkbox" name="category" value="{word}"{chk}><span class="check-main"><span class="check-label">{label}</span><span class="check-desc">{desc}</span></span></label>{sub}</div>"#,
        word = spec.stored_word,
        chk = checked(selection.categories.iter().any(|w| w == spec.stored_word)),
        label = kind_label(locale, spec),
        desc = kind_description(locale, spec),
    )
}

fn render_grouped_kinds(locale: &str, selection: &ConsentSelection) -> String {
    let everyday = ordered_top_level_kinds(PermissionGroup::Everyday)
        .into_iter()
        .map(|spec| render_kind_item(locale, spec, selection))
        .collect::<String>();
    let sensitive = ordered_top_level_kinds(PermissionGroup::Sensitive)
        .into_iter()
        .map(|spec| render_kind_item(locale, spec, selection))
        .collect::<String>();
    format!(
        r#"<div class="kind-drawer"><p class="group-head">{everyday_head}</p>{everyday}<p class="group-head">{sensitive_head}</p>{sensitive}</div>"#,
        everyday_head = html(locale, "journal.window.oauth.receipt.band.everyday"),
        sensitive_head = html(locale, "journal.window.oauth.receipt.band.sensitive"),
    )
}

/// All-facets checkbox card. Checked hides individual facets via pure CSS `:has()`;
/// unchecking reveals the journal's real declared facets inline. Only rendered after
/// the pairing code has verified.
fn render_facets_checkbox(
    locale: &str,
    oauth: &OAuthRuntime,
    selection: &ConsentSelection,
    agent_escaped: &str,
) -> String {
    let all_checked = selection.scope == "whole_journal";
    let facets =
        solstone_core_facets::list_declared_facet_names(&oauth.journal_root).unwrap_or_default();
    let inner = if facets.is_empty() {
        format!(
            r#"<p class="muted" style="margin:0">{}</p>"#,
            html(locale, "journal.window.oauth.facets.empty.hint")
        )
    } else {
        let pills = facets
            .into_iter()
            .map(|facet| {
                let declaration =
                    solstone_core_facets::read_facet_declaration(&oauth.journal_root, &facet)
                        .ok()
                        .flatten();
                let title = declaration
                    .as_ref()
                    .map(|value| value.title.as_str())
                    .filter(|value| !value.is_empty())
                    .unwrap_or(&facet);
                let color = declaration
                    .as_ref()
                    .map(|value| value.color.as_str())
                    .filter(|value| !value.is_empty())
                    .unwrap_or("#76746b");
                let facet_checked = checked(selection.facets.contains(&facet));
                format!(
                    r#"<label class="facet-pill"><input type="checkbox" name="facet" value="{}"{facet_checked}><span class="facet-dot" style="background:{}" aria-hidden="true"></span><span>{}</span></label>"#,
                    html_escape(&facet),
                    html_escape(color),
                    html_escape(title)
                )
            })
            .collect::<String>();
        format!(
            r#"<p class="facets-title">{}</p><div class="facets-list">{pills}</div>"#,
            inline_html(
                locale,
                "journal.window.oauth.facets.choose.for",
                "client_name",
                agent_escaped
            ),
        )
    };
    format!(
        r#"<h2>{heading}</h2><div class="facets-card"><label class="check-row"><input type="checkbox" name="all_facets" value="1"{chk}><span class="check-main"><span class="check-label">{all_label}</span><span class="check-desc">{all_detail}</span></span></label><div class="facets-box">{inner}</div></div>"#,
        heading = html(locale, "journal.window.agents.visible.text.facets"),
        chk = checked(all_checked),
        all_label = html(locale, "journal.window.oauth.receipt.facets.all"),
        all_detail = html(locale, "journal.window.oauth.facets.all.detail"),
    )
}

fn reconnect_facets_summary(
    locale: &str,
    oauth: &OAuthRuntime,
    selection: &ConsentSelection,
) -> String {
    if selection.scope == "whole_journal" {
        return html(locale, "journal.window.oauth.receipt.facets.all");
    }
    let titles: Vec<String> = selection
        .facets
        .iter()
        .map(|name| {
            solstone_core_facets::read_facet_declaration(&oauth.journal_root, name)
                .ok()
                .flatten()
                .map(|decl| decl.title)
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| name.clone())
        })
        .map(|t| html_escape(&t))
        .collect();
    if titles.is_empty() {
        html(locale, "journal.window.oauth.scope.facets")
    } else {
        titles.join(", ")
    }
}

fn reconnect_kinds_summary(locale: &str, selection: &ConsentSelection) -> String {
    let mut parts = Vec::new();
    for group in [PermissionGroup::Everyday, PermissionGroup::Sensitive] {
        for spec in ordered_top_level_kinds(group) {
            if !selection.categories.iter().any(|w| w == spec.stored_word) {
                continue;
            }
            let label = kind_label(locale, spec);
            if spec.stored_word == "places" {
                let prec_id = match selection.places_precision {
                    PlacesPrecision::Full => {
                        "journal.window.agents.permission.places.precision.full.label"
                    }
                    PlacesPrecision::Approx => {
                        "journal.window.agents.permission.places.precision.approx.label"
                    }
                    PlacesPrecision::NamesOnly => {
                        "journal.window.agents.permission.places.precision.names.label"
                    }
                };
                parts.push(format!("{label} ({})", html(locale, prec_id)));
            } else {
                parts.push(label);
            }
            parts.extend(
                options_of(spec)
                    .filter(|option| selection.categories.iter().any(|w| w == option.stored_word))
                    .map(|option| extra_label(locale, option)),
            );
        }
    }
    parts.join(", ")
}

pub(super) fn consent_page(
    locale: &str,
    client: &RegisteredClient,
    redirect_uri: &str,
    transaction_id: &str,
    oauth: &OAuthRuntime,
    stage: ConsentStage,
    selection: &ConsentSelection,
) -> HttpResponse {
    let parsed = parse_redirect_uri(redirect_uri).ok();
    let host = parsed.as_ref().map(redirect_host_label).unwrap_or_else(|| {
        text(
            locale,
            "journal.window.shared.status.pane.visible.text.unknown",
        )
    });
    let callback_origin = parsed.as_ref().map(redirect_origin);
    let client_label = client
        .client_name
        .as_deref()
        .unwrap_or(client.client_id.as_str());
    let client = html_escape(client_label);
    let return_host = format!("<strong>{}</strong>", html_escape(&host));
    let callback_origin = callback_origin.as_deref();
    let transaction = html_escape(transaction_id);

    let body = match stage {
        ConsentStage::Code { wrong_code } => {
            let wrong = if wrong_code {
                format!(
                    r#"<p class="error" role="alert">{}</p>"#,
                    html(locale, "journal.window.oauth.wrong.code")
                )
            } else {
                String::new()
            };
            format!(
                r#"<div class="step-row"><span class="step-label">{step_one}</span></div><h1>{heading}</h1><p class="sub">{return_to}</p>{wrong}<form method="post" action="/authorize"><input type="hidden" name="transaction_id" value="{transaction}"><label class="field-label" for="pairing-code">{code_heading}</label><p class="muted field-hint">{code_label}</p><input id="pairing-code" class="code-input" type="text" name="pairing_code" placeholder="{placeholder}" autocomplete="one-time-code" autocapitalize="characters" spellcheck="false" required><p class="muted">{code_explanation}</p><div class="cta-row"><button type="submit" class="btn primary">{next}</button></div><p class="muted foot-note">{cancel}</p></form>"#,
                step_one = html(locale, "journal.window.oauth.step.one"),
                heading = inline_html(
                    locale,
                    "journal.window.oauth.connect.heading",
                    "client_name",
                    &client
                ),
                return_to = inline_html(
                    locale,
                    "journal.window.oauth.connect.return",
                    "return_host",
                    &return_host
                ),
                code_heading = html(locale, "journal.window.oauth.code.heading"),
                code_label = html(locale, "journal.window.oauth.code.label"),
                placeholder = html(locale, "journal.window.oauth.code.placeholder"),
                code_explanation = html(locale, "journal.window.oauth.code.explanation"),
                next = html(locale, "journal.window.backup.copy.key.continue"),
                cancel = html(locale, "journal.window.oauth.cancel.before.code"),
            )
        }
        ConsentStage::Choose { incomplete } => {
            let required_key = if cfg!(feature = "tiles-dev") {
                "journal.window.oauth.scope.required.after.code.tiles"
            } else {
                "journal.window.oauth.scope.required.after.code"
            };
            let notice = if incomplete {
                format!(
                    r#"<p class="error" role="alert">{}</p>"#,
                    html(locale, required_key)
                )
            } else {
                String::new()
            };
            let facets_block = render_facets_checkbox(locale, oauth, selection, &client);
            let kinds_block = render_grouped_kinds(locale, selection);
            let tiles_block = render_tiles_checkbox(locale, selection);
            let receipt_everyday = render_preset_receipt(locale, false);
            let receipt_everything = render_preset_receipt(locale, true);
            format!(
                r#"<div class="step-row"><span class="matched">{CHECK_ICON} {matched}</span><span class="step-label">{step_two}</span></div><h1>{choose_heading}</h1><p class="sub">{return_to} {choose_detail}</p>{notice}<form method="post" action="/authorize" class="mode-wrap">{grant_version}<input type="hidden" name="transaction_id" value="{transaction}"><div class="tabs-3" role="radiogroup" aria-label="{preset_label}"><label class="tab-radio"><input type="radio" name="preset" value="everyday"{ev_chk}><span>{preset_everyday}</span></label><label class="tab-radio"><input type="radio" name="preset" value="everything"{all_chk}><span>{preset_everything}</span></label><label class="tab-radio"><input type="radio" name="preset" value="custom"{cust_chk}><span>{preset_custom}</span></label></div><div class="panel-everyday">{receipt_everyday}</div><div class="panel-everything">{receipt_everything}</div><div class="panel-custom">{facets_block}<h2>{kinds_heading}</h2>{kinds_block}{tiles_block}</div><div class="cta-row"><button type="submit" class="btn primary"><span class="cta-everyday">{connect_ev}</span><span class="cta-everything">{connect_all}</span><span class="cta-custom">{connect_cust}</span></button></div><p class="muted foot-note">{cancel}</p></form>"#,
                matched = html(locale, "journal.window.oauth.code.matched"),
                step_two = html(locale, "journal.window.oauth.step.two"),
                choose_heading = inline_html(
                    locale,
                    "journal.window.oauth.scope.choose.heading",
                    "client_name",
                    &client
                ),
                return_to = inline_html(
                    locale,
                    "journal.window.oauth.connect.return",
                    "return_host",
                    &return_host
                ),
                choose_detail = inline_html(
                    locale,
                    "journal.window.oauth.scope.choose.detail",
                    "client_name",
                    &client
                ),
                preset_label = html(locale, "journal.window.oauth.preset.label"),
                ev_chk = checked(selection.preset == ConsentPreset::Everyday),
                all_chk = checked(selection.preset == ConsentPreset::Everything),
                cust_chk = checked(selection.preset == ConsentPreset::Custom),
                preset_everyday = html(locale, "journal.window.oauth.preset.everyday"),
                grant_version = format_args!(
                    r#"<input type="hidden" name="grant_version" value="transaction_rows">{}{}"#,
                    if cfg!(feature = "glow-dev") {
                        r#"<input type="hidden" name="grant_version" value="glows">"#
                    } else {
                        ""
                    },
                    if cfg!(feature = "tiles-dev") {
                        r#"<input type="hidden" name="grant_version" value="tiles">"#
                    } else {
                        ""
                    },
                ),
                preset_everything = html(locale, "journal.window.oauth.preset.everything"),
                preset_custom = html(locale, "journal.window.oauth.preset.custom"),
                kinds_heading = html(locale, "journal.window.oauth.scope.kinds"),
                connect_ev = inline_html(
                    locale,
                    "journal.window.oauth.connect.with.everyday",
                    "client_name",
                    &client
                ),
                connect_all = inline_html(
                    locale,
                    "journal.window.oauth.connect.with.everything",
                    "client_name",
                    &client
                ),
                connect_cust = inline_html(
                    locale,
                    "journal.window.oauth.connect.button",
                    "client_name",
                    &client
                ),
                cancel = html(locale, "journal.window.oauth.cancel.after.code"),
            )
        }
        ConsentStage::Confirm {
            name,
            short_key,
            memory_count,
            live_holder,
            saved,
            incomplete,
        } => {
            let agent = format!("{} · {}", html_escape(&name), html_escape(&short_key));
            let effect = if memory_count == 0 {
                let id = if live_holder {
                    "journal.window.oauth.reconnect.body.live"
                } else {
                    "journal.window.oauth.reconnect.body"
                };
                inline_html(locale, id, "agent_name", &agent)
            } else {
                let id = if live_holder {
                    "journal.window.oauth.reconnect.body.live.memories"
                } else {
                    "journal.window.oauth.reconnect.body.memories"
                };
                let count = memory_count.to_string();
                let words = catalog::render(
                    locale,
                    id,
                    &[
                        ("agent_name", Value::String(INLINE)),
                        (
                            "quantity",
                            Value::Cardinal(i64::try_from(memory_count).unwrap_or(i64::MAX)),
                        ),
                        ("memory_count", Value::String(&count)),
                    ],
                );
                insert_inline(&words, &agent)
            };
            let required_key = if cfg!(feature = "tiles-dev") {
                "journal.window.oauth.scope.required.after.code.tiles"
            } else {
                "journal.window.oauth.scope.required.after.code"
            };
            let notice = if incomplete {
                format!(
                    r#"<p class="error" role="alert">{}</p>"#,
                    html(locale, required_key)
                )
            } else {
                String::new()
            };
            let mut receipt_rows = String::new();
            if let Some(saved) = &saved {
                let current_kinds = reconnect_kinds_summary(locale, saved);
                if !current_kinds.is_empty() {
                    receipt_rows.push_str(&format!(
                        r#"<div class="receipt-row"><span class="receipt-k">{facets_k}</span><span class="receipt-v">{current_facets}</span></div><div class="receipt-row"><span class="receipt-k">{access_k}</span><span class="receipt-v">{current_kinds}</span></div>"#,
                        facets_k = html(locale, "journal.window.agents.visible.text.facets"),
                        current_facets = reconnect_facets_summary(locale, oauth, saved),
                        access_k = html(locale, "journal.window.oauth.reconnect.current.access"),
                    ));
                }
                if cfg!(feature = "tiles-dev") && saved.tiles {
                    receipt_rows.push_str(&format!(
                        r#"<div class="receipt-row"><span class="receipt-k">{tiles_k}</span><span class="receipt-v">{tiles_v}</span></div>"#,
                        tiles_k = html(locale, "journal.window.agents.tiles.permission.heading"),
                        tiles_v = html(locale, "journal.window.agents.tiles.permission.summary"),
                    ));
                }
            }
            let receipt = if receipt_rows.is_empty() {
                String::new()
            } else {
                format!(r#"<div class="receipt-box">{receipt_rows}</div>"#)
            };
            let facets_block = render_facets_checkbox(locale, oauth, selection, &agent);
            let kinds_block = render_grouped_kinds(locale, selection);
            let tiles_block = render_tiles_checkbox(locale, selection);
            let confirm_grant_version = if cfg!(feature = "tiles-dev") {
                r#"<input type="hidden" name="grant_version" value="tiles">"#
            } else {
                ""
            };
            let edit_heading_key = if cfg!(feature = "tiles-dev") {
                "journal.window.oauth.reconnect.edit.heading.all"
            } else {
                "journal.window.oauth.reconnect.edit.heading"
            };
            let open_attr = if saved.is_none() || incomplete {
                " open"
            } else {
                ""
            };
            format!(
                r#"<div class="step-row"><span class="matched">{CHECK_ICON} {matched}</span><span class="step-label">{step_reconnect}</span></div><h1>{heading}</h1><p class="sub">{effect}</p>{notice}{receipt}<form method="post" action="/authorize">{confirm_grant_version}<input type="hidden" name="transaction_id" value="{transaction}"><div class="cta-row"><button type="submit" class="btn primary">{again}</button></div><details class="edit-fold"{open_attr}><summary><span>{edit_heading}</span><span class="sum-link">{edit_action}</span></summary><div class="edit-body">{facets_block}<h2>{kinds_heading}</h2>{kinds_block}{tiles_block}</div></details><p class="muted foot-note">{cancel}</p></form>"#,
                matched = html(locale, "journal.window.oauth.code.matched"),
                step_reconnect = html(locale, "journal.window.oauth.step.two.reconnect"),
                heading = inline_html(
                    locale,
                    "journal.window.oauth.reconnect.heading",
                    "agent_name",
                    &agent
                ),
                again = inline_html(
                    locale,
                    "journal.window.oauth.reconnect.button",
                    "agent_name",
                    &agent
                ),
                edit_heading = inline_html(locale, edit_heading_key, "agent_name", &agent),
                edit_action = html(locale, "journal.window.oauth.reconnect.edit.action"),
                kinds_heading = html(locale, "journal.window.oauth.scope.kinds"),
                cancel = html(locale, "journal.window.oauth.cancel.reconnect"),
            )
        }
    };
    html_status_with_csp(locale, 200, "OK", &body, consent_csp(callback_origin))
}
