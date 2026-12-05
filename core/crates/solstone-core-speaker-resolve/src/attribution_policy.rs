// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Final per-statement acoustic policy applied after candidate generation.

use std::path::Path;

use crate::layer1::{Label, VoiceScores};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Profile {
    AppleWatch,
    Unfamiliar,
}

pub(crate) fn profile(
    segment: &Path,
    day: &str,
    stream: &str,
    key: &str,
    raw: Option<&str>,
) -> Profile {
    let Some(raw) = raw else {
        return Profile::Unfamiliar;
    };
    if Path::new(raw).file_name().and_then(|part| part.to_str()) != Some(raw) {
        return Profile::Unfamiliar;
    }
    let Ok(file_meta) = std::fs::symlink_metadata(segment.join(raw)) else {
        return Profile::Unfamiliar;
    };
    if !file_meta.is_file() {
        return Profile::Unfamiliar;
    }
    let Ok(report) = solstone_core_callosum::read_device_ingest_events(segment) else {
        return Profile::Unfamiliar;
    };
    if report.unparseable != 0 || report.unrecognized != 0 {
        return Profile::Unfamiliar;
    }
    let mut witness = None;
    for record in report.records {
        if record.day != day
            || record.stream != stream
            || record.segment != key
            || record.outcome != "accepted"
        {
            continue;
        }
        for file in &record.files {
            let path = Path::new(&file.written);
            if file.written != raw
                || !matches!(
                    path.extension().and_then(|ext| ext.to_str()),
                    Some("ogg" | "m4a" | "flac" | "wav" | "mp3" | "mp4" | "opus" | "aac")
                )
            {
                continue;
            }
            if record.record_version != 1
                || record.protocol_version != 3
                || record.cid.trim().is_empty()
                || file.size != file_meta.len()
                || record.source != "watch-audio"
                || record.meta.get("platform").and_then(|value| value.as_str()) != Some("watchos")
                || file.size == 0
                || file.sha256.len() != 64
                || !file.sha256.bytes().all(|c| c.is_ascii_hexdigit())
            {
                return Profile::Unfamiliar;
            }
            let signature = (record.cid.clone(), file.sha256.clone());
            if witness.as_ref().is_some_and(|seen| seen != &signature) {
                return Profile::Unfamiliar;
            }
            witness = Some(signature);
        }
    }
    if witness.is_some() {
        Profile::AppleWatch
    } else {
        Profile::Unfamiliar
    }
}

pub(crate) fn classify(
    label: &mut Label,
    scores: Option<&VoiceScores>,
    profile: Profile,
    open: bool,
    gallery_complete: bool,
) {
    let Some(proposal) = label.speaker.take() else {
        return;
    };
    let scores = if gallery_complete { scores } else { None };
    let (matched, tentative) = match (label.method.as_deref(), scores) {
        (Some("owner_centroid"), Some(scores)) => {
            let (floor, margin) = match profile {
                Profile::AppleWatch => (0.55, 0.05),
                Profile::Unfamiliar => (0.70, 0.44),
            };
            let lead = scores.owner - scores.best;
            (
                scores.owner >= floor && lead >= margin,
                scores.owner >= 0.43 && lead >= 0.05,
            )
        }
        (Some("acoustic" | "acoustic_cluster"), Some(scores))
            if scores.best_guest.as_ref() == Some(&proposal) =>
        {
            let lead = scores.best - scores.runner_up.max(scores.owner);
            let (floor, margin) = match profile {
                Profile::AppleWatch if !open => (0.55, 0.10),
                _ => (0.70, 0.25),
            };
            let strong = (open || label.confidence.as_deref() == Some("high"))
                && scores.best >= floor
                && lead >= margin;
            let possible = if open {
                scores.best >= 0.36 && lead >= 0.20
            } else {
                scores.best >= 0.22 && lead >= 0.10
            };
            (strong, possible)
        }
        _ => (false, false),
    };
    if matched
        && label.owner_margin_declined != Some(true)
        && label.acoustic_margin_declined != Some(true)
    {
        label.speaker = Some(proposal);
        label.confidence = Some("high".into());
    } else if tentative {
        label.candidate = Some(proposal);
        label.confidence = Some("medium".into());
    } else {
        label.method = None;
        label.confidence = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proposed(id: &str, method: &str, confidence: &str) -> Label {
        Label {
            sentence_id: 1,
            speaker: Some(id.into()),
            candidate: None,
            method: Some(method.into()),
            confidence: Some(confidence.into()),
            owner_margin_declined: None,
            acoustic_margin_declined: None,
        }
    }

    #[test]
    fn an_unfamiliar_microphone_can_match_suggest_or_decline_either_person() {
        for (owner, guest, expected) in [
            (0.85, 0.25, "match"),
            (0.55, 0.25, "maybe"),
            (0.44, 0.43, "unknown"),
        ] {
            let scores = VoiceScores {
                owner,
                best_guest: Some("guest".into()),
                best: guest,
                runner_up: 0.0,
            };
            let mut row = proposed("owner", "owner_centroid", "high");
            classify(&mut row, Some(&scores), Profile::Unfamiliar, false, true);
            assert_eq!(
                (row.speaker.as_deref(), row.candidate.as_deref()),
                match expected {
                    "match" => (Some("owner"), None),
                    "maybe" => (None, Some("owner")),
                    _ => (None, None),
                }
            );
        }
        for (guest, runner_up, expected) in [
            (0.85, 0.30, "match"),
            (0.50, 0.10, "maybe"),
            (0.85, 0.75, "unknown"),
        ] {
            let scores = VoiceScores {
                owner: 0.15,
                best_guest: Some("guest".into()),
                best: guest,
                runner_up,
            };
            let mut row = proposed("guest", "acoustic_cluster", "medium");
            classify(&mut row, Some(&scores), Profile::Unfamiliar, true, true);
            assert_eq!(
                (row.speaker.as_deref(), row.candidate.as_deref()),
                match expected {
                    "match" => (Some("guest"), None),
                    "maybe" => (None, Some("guest")),
                    _ => (None, None),
                }
            );
        }
    }

    #[test]
    fn an_unreadable_known_rival_cannot_make_a_name_or_suggestion() {
        let scores = VoiceScores {
            owner: 0.9,
            best_guest: None,
            best: f32::NEG_INFINITY,
            runner_up: f32::NEG_INFINITY,
        };
        let mut row = proposed("owner", "owner_centroid", "high");
        classify(&mut row, Some(&scores), Profile::AppleWatch, false, false);
        assert!(row.speaker.is_none() && row.candidate.is_none());
    }

    #[test]
    fn a_watch_receipt_binds_the_capture_platform_and_selected_file() {
        let root = tempfile::tempdir().unwrap();
        let receipt = |platform: &str, outcome: &str, name: &str| {
            serde_json::json!({
            "record_type":"device_ingest","record_version":1,"protocol_version":3,
            "outcome":outcome,"cid":format!("sha256:{}", "1".repeat(64)),"source":"watch-audio","stream":"relay",
            "day":"20260901","segment":"100000_60","meta":{"platform":platform},
            "files":[{"submitted":name,"written":name,"size":32,"sha256":"a".repeat(64)}],
        }).to_string()
        };
        std::fs::write(root.path().join("audio.ogg"), [0; 32]).unwrap();
        let check = |events: Vec<String>| {
            std::fs::write(root.path().join("events.jsonl"), events.join("\n")).unwrap();
            profile(
                root.path(),
                "20260901",
                "relay",
                "100000_60",
                Some("audio.ogg"),
            )
        };
        assert_eq!(
            check(vec![
                receipt("watchos", "accepted", "audio.ogg"),
                receipt("garmin", "duplicate", "audio.ogg")
            ]),
            Profile::AppleWatch
        );
        assert_eq!(
            check(vec![receipt("garmin", "accepted", "audio.ogg")]),
            Profile::Unfamiliar
        );
        assert_eq!(
            check(vec![receipt("watchos", "accepted", "screen.mp4")]),
            Profile::Unfamiliar
        );
        assert_eq!(
            check(vec![
                receipt("watchos", "accepted", "audio.ogg"),
                receipt("garmin", "accepted", "audio.ogg")
            ]),
            Profile::Unfamiliar
        );
    }
}
