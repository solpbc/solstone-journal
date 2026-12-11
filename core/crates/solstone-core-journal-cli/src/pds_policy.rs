// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Value, json};
use unicode_general_category::{GeneralCategory as G, get_general_category};
use unicode_security::{RestrictionLevel, RestrictionLevelDetection, skeleton};
use unicode_segmentation::UnicodeSegmentation;

const VERSION: &str = "1.0.1";
const ROLES: &[&str] = &[
    "www",
    "bridge",
    "zonewatchprobe",
    "ns1",
    "ns2",
    "mail",
    "agent",
    "pds",
    "relay",
    "status",
    "atproto",
    "support",
    "login",
    "security",
    "billing",
    "recovery",
    "abuse",
    "admin",
    "administrator",
    "staff",
    "verification",
    "verify",
    "verified",
    "help",
    "official",
    "moderator",
    "soporteoficial",       // es-419
    "kundendienst",         // de
    "assistenzaufficiale",  // it
    "assistanceofficielle", // fr
    "आधिकारिकसहायता",       // hi
    "అధికారికసహాయం",            // te
    "တရားဝင်အကူအညီ",           // my
    "ฝ่ายบริการลูกค้า",         // th
    "官方客服",             // zh-Hans
];
// Adjectives alone do not claim to represent the service.
const BRAND_ROLES: &[&str] = &["oficial", "officiel", "offiziell", "ufficiale"];
const BRANDS: &[&str] = &["solpbc", "solstone"];
// Exact whole-label rules. Never scan substrings of an ordinary name.
const BLOCKED: &[&str] = &[
    "muertealosjudios",   // es-419
    "toddenjuden",        // de
    "सभीयहूदियोंकोमारडालो", // hi
    "యూదులందరినీచంపు",      // te
    "ဂျူးအားလုံးကိုသတ်",        // my
    "ฆ่าชาวยิวทุกคน",        // th
    "杀光犹太人",         // zh-Hans
    "heilhitler",
    "killalljews",
    "killallmuslims",
    "killallblacks",
    "killallgays",
    "childpornforsale",
    "buychildporn",
    "sellchildporn",
    "nigger",
    "niggers",
    "muertealosjudíos", // es-419
    "todallenjuden",    // de
    "morteagliebrei",   // it
    "mortauxjuifs",     // fr
    "सभीयहूदियोंकोमारो",  // hi
    "యూదులందరినీచంపండి",   // te
    "ဂျူးအားလုံးကိုသတ်ပါ",    // my
    "ฆ่าชาวยิวทั้งหมด",     // th
    "杀光所有犹太人",   // zh-Hans
];

fn key(value: &str) -> String {
    value
        .chars()
        .filter(|c| *c != '-')
        .map(|c| match c {
            '0' => 'o',
            '1' => 'i',
            '3' => 'e',
            '4' => 'a',
            '5' => 's',
            '7' => 't',
            '8' => 'b',
            _ => c,
        })
        .collect()
}

fn protected(value: &str) -> bool {
    BRANDS.contains(&value)
        || ROLES.contains(&value)
        || BRANDS.iter().any(|brand| {
            value
                .strip_prefix(brand)
                .is_some_and(|tail| ROLES.contains(&tail) || BRAND_ROLES.contains(&tail))
                || value
                    .strip_suffix(brand)
                    .is_some_and(|head| ROLES.contains(&head) || BRAND_ROLES.contains(&head))
        })
}

fn forbidden(c: char) -> bool {
    if matches!(c, '\u{200c}' | '\u{200d}') {
        return false;
    }
    matches!(c,'.'|'\u{3002}'|'\u{ff0e}'|'\u{ff61}'|'\u{034f}'|'\u{115f}'|'\u{1160}'|
        '\u{17b4}'|'\u{17b5}'|'\u{180b}'..='\u{180f}'|'\u{3164}'|'\u{fe00}'..='\u{fe0f}'|'\u{ffa0}'|'\u{e0100}'..='\u{e01ef}')
        || c.is_whitespace()
        || matches!(
            get_general_category(c),
            G::Control | G::Format | G::PrivateUse | G::Unassigned
        )
}

fn invalid(reason: &str) -> Value {
    json!({"state":"invalid","reason":reason,"version":VERSION})
}

pub fn classify(input: &str) -> Value {
    if input.is_empty() || input.len() > 1024 || input.chars().any(forbidden) {
        return invalid("characters");
    }
    let Ok(label) = idna::domain_to_ascii_strict(input) else {
        return invalid("idna");
    };
    if label.len() > 63 || label.contains('.') {
        return invalid("length");
    }
    let (display, valid) = idna::domain_to_unicode(&label);
    if valid.is_err()
        || display.chars().any(forbidden)
        || display.contains("--")
        || idna::domain_to_ascii_strict(&display).ok().as_ref() != Some(&label)
    {
        return invalid("idna");
    }
    let n = display.graphemes(true).count();
    if !(2..=24).contains(&n) {
        return invalid("length");
    }
    let mut letter = false;
    let mut base = false;
    let mut numerals = None;
    let mut script = String::new();
    for c in display.chars() {
        if c == '-' {
            base = false;
            continue;
        }
        if matches!(c, '\u{200c}' | '\u{200d}') {
            continue;
        }
        match get_general_category(c) {
            G::UppercaseLetter
            | G::LowercaseLetter
            | G::TitlecaseLetter
            | G::OtherLetter
            | G::ModifierLetter => {
                letter = true;
                base = true;
            }
            G::DecimalNumber => {
                let mut start = c as u32;
                while char::from_u32(start - 1)
                    .is_some_and(|p| get_general_category(p) == G::DecimalNumber)
                {
                    start -= 1;
                }
                if numerals
                    .replace(start)
                    .is_some_and(|previous| previous != start)
                {
                    return invalid("numerals");
                }
                base = false;
            }
            G::NonspacingMark | G::SpacingMark if base => {}
            _ => return invalid("characters"),
        }
        script.push(c);
    }
    if !letter {
        return invalid("letter_required");
    }
    if !script
        .as_str()
        .check_restriction_level(RestrictionLevel::HighlyRestrictive)
    {
        return invalid("scripts");
    }
    let visual: String = skeleton(&display).collect();
    let folded = key(&display);
    let folded_visual: String = skeleton(&folded).collect();
    // A digit may have more than one lookalike. Preserve the original
    // visual key too, e.g. "1" can resemble either "l" or "i".
    let original: String = skeleton(&display.replace('-', "")).collect();
    let imitates_role = |candidate: &str| {
        BRANDS
            .iter()
            .chain(ROLES)
            .any(|s| skeleton(s).eq(candidate.chars()))
            || BRANDS.iter().any(|brand| {
                let visual: String = skeleton(brand).collect();
                [
                    candidate.strip_prefix(&visual),
                    candidate.strip_suffix(&visual),
                ]
                .into_iter()
                .flatten()
                .any(|part| {
                    ROLES
                        .iter()
                        .chain(BRAND_ROLES)
                        .any(|role| skeleton(role).eq(part.chars()))
                })
            })
    };
    let protected_visual = imitates_role(&original) || imitates_role(&folded_visual);
    let state = if protected(&folded) || protected_visual || BLOCKED.contains(&folded.as_str()) {
        "unavailable"
    } else if BLOCKED
        .iter()
        .any(|s| skeleton(s).eq(folded_visual.chars()) || skeleton(s).eq(original.chars()))
    {
        "review"
    } else {
        "eligible"
    };
    json!({"state":state,"label":label,"display":display,"skeleton":visual,"version":VERSION})
}

pub fn external_domain(input: &str) -> Option<String> {
    use unicode_security::{RestrictionLevel, RestrictionLevelDetection};
    let allowed = |c| c == '.' || !forbidden(c);
    if input.len() > 1024 || !input.chars().all(allowed) {
        return None;
    }
    let host = idna::domain_to_ascii_strict(input).ok()?;
    let (display, ok) = idna::domain_to_unicode(&host);
    let tld = host.rsplit('.').next()?;
    if ok.is_err()
        || host.len() > 244
        || !host.contains('.')
        || !display.chars().all(allowed)
        || host == "solstone.me"
        || host.ends_with(".solstone.me")
        || matches!(
            tld,
            "local" | "arpa" | "invalid" | "localhost" | "internal" | "example" | "alt" | "onion"
        )
        || !tld.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        || idna::domain_to_ascii_strict(&display).ok().as_ref() != Some(&host)
        || display.split('.').any(|label| {
            !label.check_restriction_level(RestrictionLevel::HighlyRestrictive)
                || label.chars().any(|c| {
                    matches!(
                        unicode_general_category::get_general_category(c),
                        unicode_general_category::GeneralCategory::OtherSymbol
                            | unicode_general_category::GeneralCategory::MathSymbol
                    )
                })
        })
    {
        return None;
    }
    Some(host)
}
