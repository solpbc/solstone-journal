// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Closed, static hook-stage contract.  The runtime is not a plugin host.

use crate::{ExecutionContext, PreparedTalent, RuntimeOutcome, StageError};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StageId {
    Documents,
    Story,
    Pulse,
    MorningBriefing,
    EntityDescribe,
    Participation,
    EntityDetection,
    EntitiesReview,
    EntitySuggest,
    EntityObserver,
    SpeakerAttribution,
    WeeklyReflection,
    PossibleNames,
    ExperiencesDetectFacet,
    ExperiencesDetect,
    ExperienceCompose,
    ActivityMedia,
}

#[derive(Clone, Copy)]
pub struct HookBinding {
    pub hook: &'static str,
    pub stage: StageId,
}

pub type GateFn = fn(&PreparedTalent, &ExecutionContext) -> Result<GateDecision, StageError>;
pub type BuildFn = fn(
    &mut PreparedTalent,
    &ExecutionContext,
    &solstone_core_generate::Cancellation,
) -> Result<PrePostState, RuntimeOutcome>;
pub type PromptOverrideFn = fn(&mut PreparedTalent, &PrePostState) -> Result<(), StageError>;
pub type ParseOutputFn =
    fn(&str, &PreparedTalent, &PrePostState) -> Result<ParsedOutput, StageError>;
pub type CommitFn =
    fn(ParsedOutput, &PreparedTalent, &PrePostState) -> Result<CommitPlan, StageError>;
pub type UnavailableCommitFn =
    fn(&str, &PreparedTalent, &PrePostState) -> Result<CommitPlan, StageError>;
pub type UnavailableBeforeGenerateFn = fn(&PrePostState) -> Option<&'static str>;

/// A pre-generation unavailable selection has its own commit callback. It does
/// not enroll a stage in the independent post-generation fallback contract.
#[derive(Clone, Copy)]
pub struct BeforeGenerateUnavailable {
    pub select: UnavailableBeforeGenerateFn,
    pub commit: UnavailableCommitFn,
}
pub type WriteIntentFn = fn(
    CommitPlan,
    &ExecutionContext,
    &PreparedTalent,
    &solstone_core_generate::Cancellation,
) -> Result<CommitDisposition, StageError>;
pub type OutputOverrideFn = fn(&str, &PreparedTalent, &PrePostState) -> Result<String, StageError>;

#[derive(Clone, Debug, PartialEq)]
pub enum GateDecision {
    Proceed,
    Skip(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrePostState {
    None,
    Pulse(Box<crate::pulse::PulsePreState>),
    MorningBriefing(crate::morning_briefing::MorningBriefingPreState),
    EntityDescribe(crate::entities::describe::EntityDescribePreState),
    EntityDetection(crate::entities::detection::DetectionState),
    EntitiesReview(crate::entities::review::ReviewState),
    EntitySuggest(crate::entities::suggest::SuggestState),
    EntityObserver(crate::entities::observer::ObserverState),
    SpeakerAttribution(crate::speaker_attribution::SpeakerAttributionState),
    WeeklyReflection(crate::weekly_reflection::WeeklyReflectionState),
    PossibleNames(Box<crate::possible_names::PossibleNamesState>),
    ExperiencesDetectFacet(Box<crate::experiences::Stage1APreState>),
    ExperiencesDetect(Box<crate::experiences::Stage1BPreState>),
    ExperienceCompose(Box<crate::experiences::ComposePreState>),
    ActivityMedia(Box<crate::activity_media::ActivityMediaPreState>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParsedOutput {
    Text(String),
    Json(serde_json::Value),
}

#[derive(Clone, Debug, PartialEq)]
pub enum CommitPlan {
    NoOutput,
    Write(crate::writers::WriteIntent),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommitDisposition {
    Written,
    CommittedNoOutput,
    RejectedNoMutation,
}

#[derive(Clone, Copy)]
pub struct CommitSpec {
    pub parse: ParseOutputFn,
    pub commit: CommitFn,
}

#[derive(Clone, Copy)]
pub struct StageSpec {
    pub stage: StageId,
    pub gate: Option<GateFn>,
    pub build: Option<BuildFn>,
    pub prompt_override: Option<PromptOverrideFn>,
    pub commit: Option<CommitSpec>,
    pub unavailable_commit: Option<UnavailableCommitFn>,
    pub unavailable_before_generate: Option<BeforeGenerateUnavailable>,
    pub writes_as_intent: Option<WriteIntentFn>,
    pub output_override: Option<OutputOverrideFn>,
}

pub const HOOK_TABLE: [HookBinding; 17] = [
    HookBinding {
        hook: "documents",
        stage: StageId::Documents,
    },
    HookBinding {
        hook: "story",
        stage: StageId::Story,
    },
    HookBinding {
        hook: "pulse",
        stage: StageId::Pulse,
    },
    HookBinding {
        hook: "morning_briefing",
        stage: StageId::MorningBriefing,
    },
    HookBinding {
        hook: "entities:entity_describe",
        stage: StageId::EntityDescribe,
    },
    HookBinding {
        hook: "participation",
        stage: StageId::Participation,
    },
    HookBinding {
        hook: "entities:detection",
        stage: StageId::EntityDetection,
    },
    HookBinding {
        hook: "entities:entities_review",
        stage: StageId::EntitiesReview,
    },
    HookBinding {
        hook: "entities:entity_suggest",
        stage: StageId::EntitySuggest,
    },
    HookBinding {
        hook: "entities:entity_observer",
        stage: StageId::EntityObserver,
    },
    HookBinding {
        hook: "speaker_attribution",
        stage: StageId::SpeakerAttribution,
    },
    HookBinding {
        hook: "weekly_reflection",
        stage: StageId::WeeklyReflection,
    },
    HookBinding {
        hook: "entities:possible_names",
        stage: StageId::PossibleNames,
    },
    HookBinding {
        hook: "experiences_detect_facet",
        stage: StageId::ExperiencesDetectFacet,
    },
    HookBinding {
        hook: "experiences_detect",
        stage: StageId::ExperiencesDetect,
    },
    HookBinding {
        hook: "experience_compose",
        stage: StageId::ExperienceCompose,
    },
    HookBinding {
        hook: "activity_media",
        stage: StageId::ActivityMedia,
    },
];

pub static DOCUMENTS: StageSpec = StageSpec {
    stage: StageId::Documents,
    gate: Some(crate::documents::gate),
    build: None,
    prompt_override: None,
    commit: None,
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: None,
    output_override: None,
};
pub static STORY: StageSpec = StageSpec {
    stage: StageId::Story,
    gate: None,
    build: None,
    prompt_override: None,
    commit: Some(CommitSpec {
        parse: crate::story::parse,
        commit: crate::story::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: Some(crate::story::output),
};
pub static PULSE: StageSpec = StageSpec {
    stage: StageId::Pulse,
    gate: Some(crate::pulse::gate),
    build: Some(|prepared, context, _| crate::pulse::build(prepared, context)),
    prompt_override: Some(crate::pulse::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::pulse::parse,
        commit: crate::pulse::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: Some(BeforeGenerateUnavailable {
        select: crate::pulse::unavailable_before_generate,
        commit: crate::pulse::unavailable_commit,
    }),
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: Some(crate::pulse::output_override),
};
pub static MORNING_BRIEFING: StageSpec = StageSpec {
    stage: StageId::MorningBriefing,
    gate: Some(crate::morning_briefing::gate),
    build: Some(|prepared, context, _| crate::morning_briefing::build(prepared, context)),
    prompt_override: Some(crate::morning_briefing::apply_prompt_override),
    commit: None,
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: None,
    output_override: None,
};
pub static ENTITY_DESCRIBE: StageSpec = StageSpec {
    stage: StageId::EntityDescribe,
    gate: Some(crate::entities::describe::gate),
    build: Some(|prepared, context, _| crate::entities::describe::build(prepared, context)),
    prompt_override: Some(crate::entities::describe::apply_prompt_override),
    commit: None,
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: None,
    output_override: None,
};
pub static PARTICIPATION: StageSpec = StageSpec {
    stage: StageId::Participation,
    gate: None,
    build: None,
    prompt_override: None,
    commit: Some(CommitSpec {
        parse: crate::participation::parse,
        commit: crate::participation::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static ENTITY_DETECTION: StageSpec = StageSpec {
    stage: StageId::EntityDetection,
    gate: Some(crate::entities::detection::gate),
    build: Some(|prepared, context, cancellation| {
        crate::entities::detection::build_cancellable(prepared, context, cancellation)
    }),
    prompt_override: Some(crate::entities::detection::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::entities::detection::parse,
        commit: crate::entities::detection::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: Some(BeforeGenerateUnavailable {
        select: crate::entities::detection::unavailable_before_generate,
        commit: crate::entities::detection::unavailable_commit,
    }),
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static ENTITIES_REVIEW: StageSpec = StageSpec {
    stage: StageId::EntitiesReview,
    gate: Some(crate::entities::review::gate),
    build: Some(|prepared, context, _| crate::entities::review::build(prepared, context)),
    prompt_override: Some(crate::entities::review::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::entities::review::parse,
        commit: crate::entities::review::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static ENTITY_SUGGEST: StageSpec = StageSpec {
    stage: StageId::EntitySuggest,
    gate: Some(crate::entities::suggest::gate),
    build: Some(|prepared, context, _| crate::entities::suggest::build(prepared, context)),
    prompt_override: Some(crate::entities::suggest::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::entities::suggest::parse,
        commit: crate::entities::suggest::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: Some(BeforeGenerateUnavailable {
        select: crate::entities::suggest::unavailable_before_generate,
        commit: crate::entities::suggest::unavailable_commit,
    }),
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static ENTITY_OBSERVER: StageSpec = StageSpec {
    stage: StageId::EntityObserver,
    gate: Some(crate::entities::observer::gate),
    build: Some(|prepared, context, _| crate::entities::observer::build(prepared, context)),
    prompt_override: Some(crate::entities::observer::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::entities::observer::parse,
        commit: crate::entities::observer::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static SPEAKER_ATTRIBUTION: StageSpec = StageSpec {
    stage: StageId::SpeakerAttribution,
    gate: None,
    build: Some(|prepared, context, cancellation| {
        crate::speaker_attribution::build_cancellable(prepared, context, cancellation)
    }),
    prompt_override: Some(crate::speaker_attribution::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::speaker_attribution::parse,
        commit: crate::speaker_attribution::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static WEEKLY_REFLECTION: StageSpec = StageSpec {
    stage: StageId::WeeklyReflection,
    gate: None,
    build: Some(|prepared, context, _| crate::weekly_reflection::build(prepared, context)),
    prompt_override: Some(crate::weekly_reflection::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::weekly_reflection::parse,
        commit: crate::weekly_reflection::commit,
    }),
    unavailable_commit: Some(crate::weekly_reflection::unavailable_commit),
    unavailable_before_generate: Some(BeforeGenerateUnavailable {
        select: crate::weekly_reflection::unavailable_before_generate,
        commit: crate::weekly_reflection::unavailable_commit,
    }),
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static POSSIBLE_NAMES: StageSpec = StageSpec {
    stage: StageId::PossibleNames,
    gate: None,
    build: Some(crate::possible_names::build),
    prompt_override: Some(crate::possible_names::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::possible_names::parse,
        commit: crate::possible_names::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static ACTIVITY_MEDIA: StageSpec = StageSpec {
    stage: StageId::ActivityMedia,
    gate: None,
    build: Some(crate::activity_media::build),
    prompt_override: Some(crate::activity_media::apply_prompt_override),
    commit: Some(CommitSpec {
        parse: crate::activity_media::parse,
        commit: crate::activity_media::commit,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static EXPERIENCES_DETECT_FACET: StageSpec = StageSpec {
    stage: StageId::ExperiencesDetectFacet,
    gate: None,
    build: Some(|prepared, context, _| {
        crate::experiences::detect::build_stage1a(prepared, context)
    }),
    prompt_override: Some(crate::experiences::detect::apply_prompt_override_stage1a),
    commit: Some(CommitSpec {
        parse: crate::experiences::detect::parse_stage1a,
        commit: crate::experiences::detect::commit_stage1a,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static EXPERIENCES_DETECT: StageSpec = StageSpec {
    stage: StageId::ExperiencesDetect,
    gate: None,
    build: Some(|prepared, context, _| {
        crate::experiences::detect::build_stage1b(prepared, context)
    }),
    prompt_override: Some(crate::experiences::detect::apply_prompt_override_stage1b),
    commit: Some(CommitSpec {
        parse: crate::experiences::detect::parse_stage1b,
        commit: crate::experiences::detect::commit_stage1b,
    }),
    unavailable_commit: None,
    unavailable_before_generate: Some(BeforeGenerateUnavailable {
        select: crate::experiences::detect::unavailable_before_generate_stage1b,
        commit: crate::experiences::detect::unavailable_commit_stage1b,
    }),
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};
pub static EXPERIENCE_COMPOSE: StageSpec = StageSpec {
    stage: StageId::ExperienceCompose,
    gate: None,
    build: Some(|prepared, context, _| {
        crate::experiences::compose::build_compose(prepared, context)
    }),
    prompt_override: Some(crate::experiences::compose::apply_prompt_override_compose),
    commit: Some(CommitSpec {
        parse: crate::experiences::compose::parse_compose,
        commit: crate::experiences::compose::commit_compose,
    }),
    unavailable_commit: None,
    unavailable_before_generate: None,
    writes_as_intent: Some(crate::writers::apply_prepared),
    output_override: None,
};

pub fn resolve_hook(hook: &str) -> Option<&'static StageSpec> {
    let binding = HOOK_TABLE.iter().find(|binding| binding.hook == hook)?;
    Some(match binding.stage {
        StageId::Documents => &DOCUMENTS,
        StageId::Story => &STORY,
        StageId::Pulse => &PULSE,
        StageId::MorningBriefing => &MORNING_BRIEFING,
        StageId::EntityDescribe => &ENTITY_DESCRIBE,
        StageId::Participation => &PARTICIPATION,
        StageId::EntityDetection => &ENTITY_DETECTION,
        StageId::EntitiesReview => &ENTITIES_REVIEW,
        StageId::EntitySuggest => &ENTITY_SUGGEST,
        StageId::EntityObserver => &ENTITY_OBSERVER,
        StageId::SpeakerAttribution => &SPEAKER_ATTRIBUTION,
        StageId::WeeklyReflection => &WEEKLY_REFLECTION,
        StageId::PossibleNames => &POSSIBLE_NAMES,
        StageId::ExperiencesDetectFacet => &EXPERIENCES_DETECT_FACET,
        StageId::ExperiencesDetect => &EXPERIENCES_DETECT,
        StageId::ExperienceCompose => &EXPERIENCE_COMPOSE,
        StageId::ActivityMedia => &ACTIVITY_MEDIA,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;
    use std::ptr;

    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct HookConformanceError {
        missing_declared_hooks: Vec<String>,
        unreferenced_table_hooks: Vec<String>,
    }

    #[derive(Debug, PartialEq, Eq)]
    struct HookCorpusCounts {
        talents: usize,
        hook_declaring_talents: usize,
        pre_post_entries: usize,
        distinct_hooks: usize,
    }

    fn declared_hooks(
        configs: &[solstone_core_talent_config::TalentConfig],
    ) -> (BTreeSet<String>, usize) {
        let mut hooks = BTreeSet::new();
        let mut hook_declaring_talents = 0;
        for config in configs {
            let Some(hook) = config
                .metadata
                .get("hook")
                .and_then(serde_json::Value::as_object)
            else {
                continue;
            };
            hook_declaring_talents += 1;
            for phase in ["pre", "post"] {
                if let Some(name) = hook.get(phase).and_then(serde_json::Value::as_str) {
                    hooks.insert(name.to_owned());
                }
            }
        }
        (hooks, hook_declaring_talents)
    }

    fn check_hook_conformance(
        configs: &[solstone_core_talent_config::TalentConfig],
        bindings: &[HookBinding],
    ) -> Result<HookCorpusCounts, HookConformanceError> {
        let (declared, hook_declaring_talents) = declared_hooks(configs);
        let table = bindings
            .iter()
            .map(|binding| binding.hook.to_owned())
            .collect::<BTreeSet<_>>();
        let missing_declared_hooks: Vec<_> = declared.difference(&table).cloned().collect();
        let unreferenced_table_hooks: Vec<_> = table.difference(&declared).cloned().collect();
        if !missing_declared_hooks.is_empty() || !unreferenced_table_hooks.is_empty() {
            return Err(HookConformanceError {
                missing_declared_hooks,
                unreferenced_table_hooks,
            });
        }
        let pre_post_entries = configs
            .iter()
            .filter_map(|config| config.metadata.get("hook"))
            .filter_map(serde_json::Value::as_object)
            .map(|hook| {
                ["pre", "post"]
                    .into_iter()
                    .filter(|phase| {
                        hook.get(*phase)
                            .and_then(serde_json::Value::as_str)
                            .is_some()
                    })
                    .count()
            })
            .sum();
        Ok(HookCorpusCounts {
            talents: configs.len(),
            hook_declaring_talents,
            pre_post_entries,
            distinct_hooks: declared.len(),
        })
    }

    fn shipped_configs() -> Vec<solstone_core_talent_config::TalentConfig> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("talent runtime crate is nested under the repository root")
            .join("core/payload");
        solstone_core_talent_config::discover(
            &root.join("solstone/talent"),
            &root.join("solstone/apps"),
        )
        .expect("discover shipped talent corpus")
    }

    #[test]
    fn criterion_9_hook_table_is_closed_and_story_is_one_stage() {
        let root = tempfile::tempdir().unwrap();
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        fs::create_dir_all(&talent_root).unwrap();
        fs::create_dir_all(&apps_root).unwrap();
        for name in ["conversation", "work"] {
            fs::write(
                talent_root.join(format!("{name}.md")),
                "{\n\"hook\": {\"post\": \"story\"}\n}\nfixture",
            )
            .unwrap();
        }
        let configs = solstone_core_talent_config::discover(&talent_root, &apps_root).unwrap();
        let stages = ["conversation", "work"].map(|name| {
            let hook = configs
                .iter()
                .find(|config| config.key == name)
                .and_then(|config| config.metadata.get("hook"))
                .and_then(serde_json::Value::as_object)
                .and_then(|hook| hook.get("post"))
                .and_then(serde_json::Value::as_str)
                .unwrap();
            resolve_hook(hook).unwrap()
        });
        assert!(ptr::eq(stages[0], stages[1]));
        assert!(ptr::eq(resolve_hook("documents").unwrap(), &DOCUMENTS));
        assert!(resolve_hook("steward").is_none());
        assert!(resolve_hook("chat_context").is_none());
        assert!(resolve_hook("chat").is_none());
    }

    #[test]
    fn every_sensed_working_or_conversation_kind_has_exactly_one_story() {
        let configs = shipped_configs();
        let stories = configs
            .iter()
            .filter(|config| {
                config
                    .metadata
                    .get("hook")
                    .and_then(|hook| hook.get("post"))
                    .and_then(serde_json::Value::as_str)
                    == Some("story")
            })
            .collect::<Vec<_>>();
        let activities = |name: &str| {
            stories
                .iter()
                .find(|config| config.key == name)
                .and_then(|config| config.metadata.get("activities"))
                .and_then(serde_json::Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        let mut names = stories
            .iter()
            .map(|config| config.key.as_str())
            .collect::<Vec<_>>();
        names.sort_unstable();
        assert_eq!(names, ["conversation", "work"]);
        assert_eq!(
            activities("conversation"),
            ["meeting", "messaging", "email", "social"]
        );
        assert_eq!(
            activities("work"),
            [
                "coding",
                "browsing",
                "reading",
                "terminal",
                "ai_conversation",
                "writing",
                "planning",
                "design",
                "productivity",
            ]
        );

        // A segment activity's kind is Sense's content type. Each kind gets one
        // story or none, and the parked kinds stay without one.
        let sense: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../payload/solstone/talent/sense.schema.json"),
            )
            .unwrap(),
        )
        .unwrap();
        let kinds = sense["properties"]["content_type"]["enum"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(serde_json::Value::as_str)
            .collect::<Vec<_>>();
        for kind in &kinds {
            let owners = stories
                .iter()
                .filter(|config| crate::activity_contract::matches_activity(&config.metadata, kind))
                .count();
            let parked = matches!(*kind, "video" | "media" | "music" | "gaming" | "idle");
            assert_eq!(owners, usize::from(!parked), "{kind}");
        }
        // Story talents list only kinds a segment activity can carry.
        for config in &stories {
            for kind in activities(&config.key) {
                assert!(kinds.contains(&kind), "{} lists {kind}", config.key);
            }
        }
    }

    #[test]
    fn criterion_9_hook_table_conforms_to_the_derived_shipped_corpus() {
        let configs = shipped_configs();
        let counts = check_hook_conformance(&configs, &HOOK_TABLE)
            .expect("every shipped declaration is bound and every binding is shipped");
        println!(
            "derived corpus: {} talents, {} hook talents, {} pre/post entries, {} distinct hooks",
            counts.talents,
            counts.hook_declaring_talents,
            counts.pre_post_entries,
            counts.distinct_hooks,
        );
    }

    #[test]
    fn criterion_9_checker_rejects_a_removed_real_binding() {
        let configs = shipped_configs();
        let removed = HOOK_TABLE[0];
        let bindings = HOOK_TABLE
            .iter()
            .copied()
            .filter(|binding| binding.stage != removed.stage)
            .collect::<Vec<_>>();
        let error = check_hook_conformance(&configs, &bindings)
            .expect_err("removing a real binding must reject the corpus");
        assert!(
            error
                .missing_declared_hooks
                .iter()
                .any(|hook| hook == removed.hook)
        );
    }

    #[test]
    fn criterion_9_checker_rejects_a_fixture_unknown_hook() {
        let root = tempfile::tempdir().unwrap();
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        fs::create_dir_all(&talent_root).unwrap();
        fs::write(
            talent_root.join("fixture.md"),
            "{\n\"hook\": {\"pre\": \"fixture_unknown_hook\"}\n}\nfixture",
        )
        .unwrap();
        let configs = solstone_core_talent_config::discover(&talent_root, &apps_root).unwrap();
        let error = check_hook_conformance(&configs, &HOOK_TABLE)
            .expect_err("an unknown fixture declaration must reject the corpus");
        assert_eq!(error.missing_declared_hooks, ["fixture_unknown_hook"]);
    }
}
