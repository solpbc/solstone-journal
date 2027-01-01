// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One journal's settings and one computer's packs, and the questions they answer together: where
//! a recording is transcribed, and whether this computer needs Parakeet at all.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value};
use solstone_core_journal_config::speech_language::{
    ActiveSpeechLane, PARAKEET_LANGUAGES_WITH_A_PACK, ReleaseCatalog, ResolvedSpeechLanguage,
    SpeechLanguageOrigin, SpeechSelectionInput, explicit_transcribe_language, language_is_checked,
    only_parakeet_hears, raw_identity_language, read_journal_speech_pack_policy,
    resolve_speech_language,
};

use super::readiness::{HostPackReadinessState, HostSpeechReadiness};
use super::{
    HostedSpeechCapabilities, SpeechRouteDecision, SpeechWait, evaluate_speech_route, list_intents,
    pack_demand_for_language, pending_recording, speech_lane, this_computers_packs,
};
use crate::stt_backend_choice::{SttRuntimeKind, stt_host_policy};

/// Why a recording for Parakeet waits on a computer that doesn't have it.
pub const PARAKEET_NOT_INSTALLED: &str = "parakeet_not_installed";

/// The language a waiting recording was bound to, and who chose it.
pub type BoundLanguage<'a> = (&'a str, SpeechLanguageOrigin);

/// Everything that decides where a recording is transcribed.
#[derive(Clone, Copy)]
pub struct SpeechRouter<'a> {
    pub config: Option<&'a Map<String, Value>>,
    pub catalog: &'a ReleaseCatalog,
    pub readiness: &'a dyn HostSpeechReadiness,
    pub hosted_caps: &'a HostedSpeechCapabilities,
    pub os: &'a str,
    pub arch: &'a str,
}

impl SpeechRouter<'_> {
    /// The language this journal speaks.
    pub fn journal_language(&self) -> ResolvedSpeechLanguage {
        self.language_of(None)
    }

    /// The language a recording is in.
    ///
    /// One that waits keeps the language it was bound to, except where that came from the
    /// journal's settings, a pack would have taken it, and the journal has since become one only
    /// Parakeet hears. Parakeet hears the bound language too, and the pack would write nonsense if
    /// the binding was the mistake the new setting corrects.
    pub fn language_of(&self, bound: Option<BoundLanguage<'_>>) -> ResolvedSpeechLanguage {
        let journal = journal_language(self.config);
        let Some((_, origin)) = bound else {
            return journal;
        };
        let recording = resolve_speech_language(SpeechSelectionInput {
            existing_bound_intent: bound,
            ..Default::default()
        });
        if origin != SpeechLanguageOrigin::OwnerCorrection
            && PARAKEET_LANGUAGES_WITH_A_PACK.contains(&recording.tag_str())
            && only_parakeet_hears(journal.tag_str())
        {
            journal
        } else {
            recording
        }
    }

    /// Where a recording is transcribed, and the language that was decided for.
    pub fn route(
        &self,
        bound: Option<BoundLanguage<'_>>,
    ) -> (ResolvedSpeechLanguage, SpeechRouteDecision) {
        let language = self.language_of(bound);
        let lane = speech_lane(self.config, language.tag_str(), self.os, self.arch);
        let decision = self.route_on(lane, &language, bound);
        (language, decision)
    }

    /// [`Self::route`] for a lane the caller settled on.
    pub fn route_on(
        &self,
        lane: ActiveSpeechLane,
        language: &ResolvedSpeechLanguage,
        bound: Option<BoundLanguage<'_>>,
    ) -> SpeechRouteDecision {
        // Nobody has looked yet at whether this journal also holds speech only Parakeet hears.
        let unchecked = lane == ActiveSpeechLane::Local
            && !bound.is_some_and(|(_, origin)| origin == SpeechLanguageOrigin::OwnerCorrection)
            && language_check_is_due(self.config, self.catalog, language);
        if unchecked && self.readiness.parakeet_installed() {
            return SpeechRouteDecision::BaselineLocal { pack: None };
        }
        evaluate_speech_route(
            self.catalog,
            language,
            lane,
            self.os,
            self.arch,
            &self
                .config
                .map(read_journal_speech_pack_policy)
                .unwrap_or_default(),
            self.readiness,
            self.hosted_caps,
            bound.is_some(),
        )
    }

    /// What a recording with this route waits for, if it has to: its pack, or Parakeet on a
    /// computer that doesn't have Parakeet yet.
    pub fn wait_for(&self, route: &SpeechRouteDecision) -> Option<SpeechWait> {
        match route {
            SpeechRouteDecision::Wait(wait) => Some(wait.clone()),
            SpeechRouteDecision::BaselineLocal { .. } if !self.readiness.parakeet_installed() => {
                Some(SpeechWait {
                    state: HostPackReadinessState::NotInstalledAuto,
                    reason_code: PARAKEET_NOT_INSTALLED,
                    demand: None,
                    eligible_for_local_demand: false,
                })
            }
            _ => None,
        }
    }

    /// Whether anything in this journal goes to Parakeet on this computer: new recordings, or one
    /// that is still waiting.
    fn sends_speech_to_parakeet(&self, journal_root: &Path) -> bool {
        let for_parakeet = |bound: Option<BoundLanguage<'_>>| {
            matches!(
                self.route(bound).1,
                SpeechRouteDecision::BaselineLocal { .. }
            )
        };
        for_parakeet(None)
            || list_intents(journal_root).0.iter().any(|record| {
                for_parakeet(Some((&record.language, record.origin)))
                    && pending_recording(journal_root, record).is_some()
            })
    }

    /// Whether the state of a pack this journal could use can't be read right now.
    fn a_pack_is_unreadable(&self) -> bool {
        pack_demand_for_language(self.catalog, self.journal_language().tag_str()).is_some_and(
            |demand| self.readiness.probe(&demand).state == HostPackReadinessState::Unknown,
        )
    }
}

/// The language these settings say the journal speaks.
pub(super) fn journal_language(config: Option<&Map<String, Value>>) -> ResolvedSpeechLanguage {
    resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: config.and_then(explicit_transcribe_language),
        raw_configured_journal_language: config.and_then(raw_identity_language),
        ..Default::default()
    })
}

/// Whether this journal's spoken language still has to be looked into before a pack may take it.
pub(super) fn language_check_is_due(
    config: Option<&Map<String, Value>>,
    catalog: &ReleaseCatalog,
    language: &ResolvedSpeechLanguage,
) -> bool {
    !config.is_some_and(language_is_checked)
        && PARAKEET_LANGUAGES_WITH_A_PACK.contains(&language.tag_str())
        && pack_demand_for_language(catalog, language.tag_str()).is_some()
}

/// How long an owner's `--backend parakeet` keeps Parakeet running on this computer.
const ASKED_FOR_PARAKEET_STANDS: Duration = Duration::from_secs(30 * 60);

fn asked_for_parakeet_mark(journal_root: &Path) -> PathBuf {
    journal_root.join("health").join("parakeet-asked-for")
}

/// Keep Parakeet running for a while, because an owner named it on the command line and this
/// journal may not use it otherwise.
pub fn ask_for_parakeet(journal_root: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(journal_root.join("health"))?;
    std::fs::write(asked_for_parakeet_mark(journal_root), b"")
}

fn parakeet_was_asked_for(journal_root: &Path) -> bool {
    std::fs::metadata(asked_for_parakeet_mark(journal_root))
        .and_then(|mark| mark.modified())
        .is_ok_and(|asked| {
            // A mark from the future is a clock that moved, and it stands no longer than others.
            asked.elapsed().unwrap_or_else(|ahead| ahead.duration()) < ASKED_FOR_PARAKEET_STANDS
        })
}

/// Whether this journal uses Parakeet on this computer, so that it should be fetched and kept
/// running. Settings that can't be read count as a yes: then nobody knows they don't.
pub fn parakeet_needed(journal_root: &Path) -> bool {
    parakeet_needed_on(journal_root, std::env::consts::OS, std::env::consts::ARCH)
}

/// [`parakeet_needed`] for a named computer.
pub fn parakeet_needed_on(journal_root: &Path, os: &str, arch: &str) -> bool {
    if stt_host_policy(os, arch).runtime_kind == Some(SttRuntimeKind::MobileEmbeddedCpp)
        || parakeet_was_asked_for(journal_root)
    {
        return true;
    }
    let catalog = ReleaseCatalog::for_target(os, arch);
    let hosted_caps = HostedSpeechCapabilities::production_default();
    let look = || {
        let Ok(read) = solstone_core_journal_config::read_journal_config(journal_root) else {
            return (true, false);
        };
        let readiness = this_computers_packs(journal_root, &catalog);
        let router = SpeechRouter {
            config: read.config.as_ref(),
            catalog: &catalog,
            readiness: readiness.as_ref(),
            hosted_caps: &hosted_caps,
            os,
            arch,
        };
        let needed = router.sends_speech_to_parakeet(journal_root);
        (needed, needed && router.a_pack_is_unreadable())
    };
    match look() {
        // A pack's state can be unreadable for a moment, which is no reason for a large download.
        (true, true) => {
            std::thread::sleep(Duration::from_millis(500));
            look().0
        }
        (needed, _) => needed,
    }
}

#[cfg(test)]
#[path = "router_tests.rs"]
mod tests;
