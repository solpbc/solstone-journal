// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the share sheet sends when the owner goes from one person to another, from
//! the case its own page test uses, under the check a first share gets.

use serde_json::Value;
use solstone_core_facets::HydratedExperience;

use crate::experience::Mask;

#[test]
fn the_next_person_is_sent_only_leave_outs_the_experience_still_has() {
    let case: Value = serde_json::from_str(include_str!(
        "../../solstone-core-facets-web/tests/fixtures/share_with_another_person.json"
    ))
    .unwrap();
    let experience: HydratedExperience =
        serde_json::from_value(case["experience"].clone()).unwrap();
    let accepted = |mask: &Value| {
        let mask: Mask = serde_json::from_value(mask.clone()).unwrap();
        mask.validate_with_existing(&experience, None)
    };
    assert!(accepted(&case["posted"]));
    for (kind, gone) in case["gone"].as_object().unwrap() {
        for one in gone.as_array().unwrap() {
            let mut kept = case["posted"].clone();
            kept[kind].as_array_mut().unwrap().push(one.clone());
            assert!(!accepted(&kept), "{kind} {one}");
        }
    }
}
