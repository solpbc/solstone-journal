// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
#![allow(clippy::disallowed_methods, clippy::unwrap_used)]
use super::*;
use panel::{CrossEntity, OwnerBootstrap, State, panel};

fn encoder() -> Encoder {
    Encoder {
        id: "synthetic".into(),
        sha256: "0".repeat(64),
        width: WIDTH,
    }
}
fn face(i: usize) -> Face {
    let mut embedding = vec![0.; WIDTH];
    embedding[0] = 0.8;
    embedding[i + 1] = 0.6;
    Face {
        embedding,
        metadata: Metadata {
            schema_version: 1,
            key: FaceKey {
                day: "20261101".into(),
                stream: "screen".into(),
                stream_layout: "named".into(),
                segment_key: format!("{i:06}_300"),
                source_name: "screen.webm".into(),
                frame_id: i as u64,
                face_idx: 0,
            },
            activities: BTreeSet::from(["activity".into()]),
            source: Source::Anchored,
            label_text: None,
            quality: i as f32 / 10.,
            det_score: 1.,
            face_w: 100.,
            category: "meeting".into(),
            crop: None,
            added_at: "now".into(),
            rejected: false,
        },
    }
}
fn pool(n: usize) -> Vec<Face> {
    (0..n).map(face).collect()
}
fn run(f: &[Face]) -> panel::Panel {
    panel(
        f,
        &FacesState::default(),
        false,
        None,
        None,
        OwnerBootstrap::MeetingsOnly,
    )
}

#[test]
fn support_floor_requires_three_rows_two_segments_and_two_anchors() {
    assert_eq!(run(&pool(2)).state, State::Hidden);
    let mut f = pool(3);
    for v in &mut f {
        v.metadata.key.segment_key = "one".into();
    }
    assert_eq!(run(&f).state, State::Hidden);
    let mut f = pool(3);
    f[1].metadata.source = Source::Box;
    f[2].metadata.source = Source::Box;
    assert_eq!(run(&f).state, State::Hidden);
    f[1].metadata.source = Source::Anchored;
    assert_eq!(run(&f).state, State::Possible);
}
#[test]
fn state_split_and_quality_default_use_the_look_count() {
    assert_eq!(run(&pool(3)).state, State::Possible);
    assert_eq!(run(&pool(4)).state, State::Possible);
    let f = pool(5);
    let p = run(&f);
    assert_eq!(p.state, State::Suggested);
    assert_eq!(p.default, Some(f[4].metadata.key.clone()));
}
#[test]
fn looks_collapse_only_across_segments_and_rejection_removes_similar_rows() {
    let mut f = pool(3);
    f[1].embedding = f[0].embedding.clone();
    assert_eq!(run(&f).state, State::Hidden);
    f[1].metadata.key.segment_key = f[0].metadata.key.segment_key.clone();
    assert_eq!(run(&f).state, State::Possible);
    let mut f = pool(5);
    f[4].embedding = f[0].embedding.clone();
    f[4].metadata.rejected = true;
    let p = run(&f);
    assert_eq!(p.state, State::Possible);
    assert!(!p.faces.contains(&f[0].metadata.key));
}
#[test]
fn owner_exclusion_does_not_exclude_the_principal_and_centroid_uses_anchor_pool() {
    let f = pool(5);
    let mut owner = vec![0.; WIDTH];
    owner[0] = 1.;
    assert_eq!(
        panel(
            &f,
            &FacesState::default(),
            false,
            Some(&owner),
            None,
            OwnerBootstrap::MeetingsOnly,
        )
        .state,
        State::Hidden
    );
    assert_eq!(
        panel(
            &f,
            &FacesState::default(),
            true,
            Some(&owner),
            None,
            OwnerBootstrap::MeetingsOnly,
        )
        .state,
        State::Suggested
    );
    let mut f = pool(4);
    f[3].metadata.source = Source::Box;
    f[3].embedding[0] = -0.8;
    let c = panel::owner_centroid(&f).unwrap();
    let expected = panel::centroid(&f[..3].iter().collect::<Vec<_>>()).unwrap();
    assert_eq!(c, expected);
    for f in &mut f {
        f.metadata.source = Source::Box;
    }
    assert!(panel::owner_centroid(&f).is_some());
}
#[test]
fn ranking_takes_distinct_segments_before_filling_and_stops_at_six() {
    let mut f = pool(8);
    f[7].metadata.key.segment_key = f[6].metadata.key.segment_key.clone();
    let p = run(&f);
    assert_eq!(p.faces.len(), 6);
    assert_eq!(p.faces[0], f[7].metadata.key);
    assert!(!p.faces.contains(&f[6].metadata.key));
}
#[test]
fn confirmed_anchor_beats_a_larger_other_cluster_and_survives_empty_evidence() {
    let mut f = pool(3);
    for i in 3..8 {
        let mut other = face(i);
        other.embedding[0] = -0.8;
        f.push(other);
    }
    let chosen = ChosenPhoto {
        face: f[0].clone(),
        encoder: encoder(),
        chosen_at: "now".into(),
        jpeg: vec![1, 2, 3],
    };
    let mut s = FacesState::default();
    s.decision.photo = Some(chosen);
    let p = panel(&f, &s, false, None, None, OwnerBootstrap::MeetingsOnly);
    assert_eq!(p.state, State::Confirmed);
    assert!(p.faces.iter().all(|k| k.frame_id < 3));
    let p = panel(
        &[],
        &s,
        false,
        None,
        Some(CrossEntity {
            contested: true,
            exclusivity_drop: true,
        }),
        OwnerBootstrap::MeetingsOnly,
    );
    assert_eq!(p.state, State::Confirmed);
    assert!(p.default.is_some());
}
#[test]
fn cross_entity_input_hides_unconfirmed_panels() {
    for c in [
        CrossEntity {
            contested: true,
            exclusivity_drop: false,
        },
        CrossEntity {
            contested: false,
            exclusivity_drop: true,
        },
    ] {
        assert_eq!(
            panel(
                &pool(5),
                &FacesState::default(),
                false,
                None,
                Some(c),
                OwnerBootstrap::MeetingsOnly,
            )
            .state,
            State::Hidden
        );
    }
}
#[test]
fn dismissal_waits_for_a_new_look_instead_of_a_new_observation() {
    let mut f = pool(5);
    let mut s = FacesState::default();
    s.decision.dismissed_at = Some("now".into());
    s.decision.dismissed_looks = f.iter().map(|f| f.embedding.clone()).collect();
    assert_eq!(
        panel(&f, &s, false, None, None, OwnerBootstrap::MeetingsOnly).state,
        State::Dismissed
    );
    assert_eq!(
        panel(&[], &s, false, None, None, OwnerBootstrap::MeetingsOnly).state,
        State::Dismissed
    );
    assert_eq!(
        panel(&f[..2], &s, false, None, None, OwnerBootstrap::MeetingsOnly).state,
        State::Dismissed
    );
    let mut duplicate = f[0].clone();
    duplicate.metadata.key.frame_id = 100;
    f.push(duplicate);
    assert_eq!(
        panel(&f, &s, false, None, None, OwnerBootstrap::MeetingsOnly).state,
        State::Dismissed
    );
    f.push(face(6));
    assert_eq!(
        panel(&f, &s, false, None, None, OwnerBootstrap::MeetingsOnly).state,
        State::Suggested
    );
}

fn photo_face(i: usize, with_crop: bool) -> Face {
    let mut f = face(i);
    f.metadata.source = Source::Photo;
    f.metadata.category = "photo".into();
    f.metadata.key = FaceKey {
        day: "20261102".into(),
        stream: "photos".into(),
        stream_layout: "named".into(),
        segment_key: format!("14{i:04}_0"),
        source_name: "original.jpg".into(),
        frame_id: 0,
        face_idx: 0,
    };
    f.metadata.crop = with_crop.then(|| {
        format!(
            "{}-crops/0-0-{i}.jpg",
            accumulation::source_prefix("original.jpg")
        )
    });
    f
}

#[test]
fn glow_bootstrap_unlocks_possible_only_for_principal_with_cropped_photos() {
    let photos: Vec<Face> = (0..8).map(|i| photo_face(i, true)).collect();
    let p = panel(
        &photos,
        &FacesState::default(),
        true,
        None,
        None,
        OwnerBootstrap::GlowVerified,
    );
    assert_eq!(p.state, State::Possible);
    assert_eq!(p.default, None);
    assert_eq!(p.looks, 0);
    assert_eq!(p.faces.len(), panel::PANEL_SIZE);
    // Quality-descending ranking puts the highest-quality photo first.
    assert_eq!(p.faces[0], photos[7].metadata.key);

    // Even a single cropped photo unlocks Possible for a Glow-verified principal.
    let one = panel(
        &photos[..1],
        &FacesState::default(),
        true,
        None,
        None,
        OwnerBootstrap::GlowVerified,
    );
    assert_eq!(one.state, State::Possible);
    assert_eq!(one.default, None);
    assert_eq!(one.faces, vec![photos[0].metadata.key.clone()]);

    // Negative controls: MeetingsOnly, non-principal, crop-less photo, and cross-entity flags all stay Hidden.
    assert_eq!(
        panel(
            &photos,
            &FacesState::default(),
            true,
            None,
            None,
            OwnerBootstrap::MeetingsOnly,
        )
        .state,
        State::Hidden
    );
    assert_eq!(
        panel(
            &photos,
            &FacesState::default(),
            false,
            None,
            None,
            OwnerBootstrap::GlowVerified,
        )
        .state,
        State::Hidden
    );
    let cropless = vec![photo_face(0, false), photo_face(1, false)];
    assert_eq!(
        panel(
            &cropless,
            &FacesState::default(),
            true,
            None,
            None,
            OwnerBootstrap::GlowVerified,
        )
        .state,
        State::Hidden
    );
    for cross in [
        CrossEntity {
            contested: true,
            exclusivity_drop: false,
        },
        CrossEntity {
            contested: false,
            exclusivity_drop: true,
        },
    ] {
        assert_eq!(
            panel(
                &photos,
                &FacesState::default(),
                true,
                None,
                Some(cross),
                OwnerBootstrap::GlowVerified,
            )
            .state,
            State::Hidden
        );
    }
}

#[test]
fn glow_bootstrap_reject_dismiss_novel_photo_and_dismissed_meetings_guard() {
    let mut photos = vec![photo_face(0, true), photo_face(1, true)];
    // Rejecting one photo excludes it and any look-similar copy; rejecting the last hides the panel.
    let mut near_dup = photo_face(2, true);
    near_dup.embedding = photos[0].embedding.clone();
    photos.push(near_dup);
    photos[0].metadata.rejected = true;
    let p = panel(
        &photos,
        &FacesState::default(),
        true,
        None,
        None,
        OwnerBootstrap::GlowVerified,
    );
    assert_eq!(p.state, State::Possible);
    assert_eq!(p.faces, vec![photos[1].metadata.key.clone()]);
    photos[1].metadata.rejected = true;
    assert_eq!(
        panel(
            &photos,
            &FacesState::default(),
            true,
            None,
            None,
            OwnerBootstrap::GlowVerified,
        )
        .state,
        State::Hidden
    );

    // Dismissing a 0-meeting Glow-unlocked principal stays Dismissed until a novel distinct photo arrives.
    let mut active_photos = vec![photo_face(0, true), photo_face(1, true)];
    let mut s = FacesState::default();
    s.decision.dismissed_at = Some("now".into());
    s.decision.dismissed_looks = active_photos.iter().map(|f| f.embedding.clone()).collect();
    assert_eq!(
        panel(
            &active_photos,
            &s,
            true,
            None,
            None,
            OwnerBootstrap::GlowVerified,
        )
        .state,
        State::Dismissed
    );
    let mut dup_photo = photo_face(2, true);
    dup_photo.embedding = active_photos[0].embedding.clone();
    active_photos.push(dup_photo);
    assert_eq!(
        panel(
            &active_photos,
            &s,
            true,
            None,
            None,
            OwnerBootstrap::GlowVerified,
        )
        .state,
        State::Dismissed
    );
    active_photos.push(photo_face(3, true));
    let woke = panel(
        &active_photos,
        &s,
        true,
        None,
        None,
        OwnerBootstrap::GlowVerified,
    );
    assert_eq!(woke.state, State::Possible);
    assert_eq!(woke.default, None);

    // Dismissed meetings guard: when meeting looks already meet SUGGESTED_LOOKS and were dismissed,
    // a new distinct photo must NOT wake dismissed meeting faces into Suggested / non-null default.
    let mut meetings_and_photo = pool(5);
    let mut dismissed_meetings = FacesState::default();
    dismissed_meetings.decision.dismissed_at = Some("now".into());
    dismissed_meetings.decision.dismissed_looks = meetings_and_photo
        .iter()
        .map(|f| f.embedding.clone())
        .collect();
    meetings_and_photo.push(photo_face(10, true));
    let guarded = panel(
        &meetings_and_photo,
        &dismissed_meetings,
        true,
        None,
        None,
        OwnerBootstrap::GlowVerified,
    );
    assert_eq!(guarded.state, State::Dismissed);
    assert_eq!(guarded.default, None);
}

#[test]
fn glow_removal_hides_unconfirmed_photo_siblings_while_keeping_confirmed_or_dismissed_state() {
    let photos = vec![photo_face(0, true), photo_face(1, true)];
    let chosen = ChosenPhoto {
        face: photos[0].clone(),
        encoder: encoder(),
        chosen_at: "now".into(),
        jpeg: vec![1, 2, 3],
    };
    let mut confirmed_state = FacesState::default();
    confirmed_state.decision.photo = Some(chosen);

    // While Glow is live, both the confirmed photo and its unconfirmed sibling appear in the picker.
    let with_glow = panel(
        &photos,
        &confirmed_state,
        true,
        None,
        None,
        OwnerBootstrap::GlowVerified,
    );
    assert_eq!(with_glow.state, State::Confirmed);
    assert_eq!(with_glow.default, Some(photos[0].metadata.key.clone()));
    assert!(with_glow.faces.contains(&photos[1].metadata.key));

    // After Glow removal (`MeetingsOnly`), Confirmed survives with `default = Some(chosen)`,
    // while unconfirmed photo sibling B is excluded from `panel.faces`.
    let without_glow = panel(
        &photos,
        &confirmed_state,
        true,
        None,
        None,
        OwnerBootstrap::MeetingsOnly,
    );
    assert_eq!(without_glow.state, State::Confirmed);
    assert_eq!(without_glow.default, Some(photos[0].metadata.key.clone()));
    assert!(!without_glow.faces.contains(&photos[1].metadata.key));

    // Explicit Dismissed state stays Dismissed after Glow removal; undoing it returns to Hidden.
    let mut dismissed_state = FacesState::default();
    dismissed_state.decision.dismissed_at = Some("now".into());
    dismissed_state.decision.dismissed_looks = photos.iter().map(|f| f.embedding.clone()).collect();
    assert_eq!(
        panel(
            &photos,
            &dismissed_state,
            true,
            None,
            None,
            OwnerBootstrap::MeetingsOnly,
        )
        .state,
        State::Dismissed
    );
    dismissed_state.decision.dismissed_at = None;
    assert_eq!(
        panel(
            &photos,
            &dismissed_state,
            true,
            None,
            None,
            OwnerBootstrap::MeetingsOnly,
        )
        .state,
        State::Hidden
    );
}
#[test]
fn mapping_uses_resolved_participation_and_the_absent_principal_but_refuses_ambiguity() {
    let person = |id: &str, name: &str, principal: bool| crate::JournalEntity {
        id: id.into(),
        value: serde_json::json!({"type":"Person","name":name,"is_principal":principal,"aka":["tile alias"]}),
    };
    let mut people = vec![
        person("owner", "Synthetic Owner", true),
        person("a", "Person A", false),
    ];
    let participation = vec![serde_json::json!({"name":"Meeting Name","entity_id":"a"})];
    assert_eq!(
        accumulation::participant_entity("synthetic owner (host)", &participation, &people),
        Some("owner".into())
    );
    assert_eq!(
        accumulation::participant_entity("meeting name", &participation, &people),
        Some("a".into())
    );
    assert_eq!(
        accumulation::participant_entity("tile alias", &participation, &people),
        None
    );
    people[0].value["aka"] = serde_json::json!([]);
    assert_eq!(
        accumulation::participant_entity("tile alias", &participation, &people),
        Some("a".into())
    );
    assert_eq!(
        accumulation::participant_entity("Person A", &[], &people),
        None
    );
}
#[test]
fn codec_is_self_describing_and_refuses_mismatched_shapes_or_duplicate_keys() {
    let a = Archive {
        envelope: Archive::empty(encoder()).envelope,
        faces: pool(3),
    };
    assert_eq!(codec::read(&codec::write(&a).unwrap()).unwrap(), a);
    let mut bad = a.clone();
    bad.envelope.encoder.width = 256;
    assert!(codec::write(&bad).is_err());
    let mut bad = a.clone();
    bad.faces.push(bad.faces[0].clone());
    assert!(codec::write(&bad).is_err());
    let mut bad = a;
    bad.faces[0].embedding[0] = f32::NAN;
    assert!(codec::write(&bad).is_err());
}

#[cfg(feature = "full-tests")]
mod disk {
    use super::*;
    use std::{fs, path::Path};
    fn entity(root: &Path, id: &str) {
        let dir = root.join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("entity.json"),
            serde_json::to_vec(&serde_json::json!({"id":id,"name":id,"type":"Person"})).unwrap(),
        )
        .unwrap();
    }
    fn publish(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
        let binding = solstone_core_journal_io::JournalRoot::open(dir).unwrap();
        storage::publish(dir, &binding, name, bytes)
    }
    fn save(root: &Path, id: &str, faces: Vec<Face>) {
        let _trust = crate::hold_entity_trust_lock(root).unwrap();
        let dir = root.join("entities").join(id);
        let binding = solstone_core_journal_io::JournalRoot::open(&dir).unwrap();
        storage::save_archive(
            &dir,
            &binding,
            &Archive {
                envelope: Archive::empty(encoder()).envelope,
                faces,
            },
        )
        .unwrap();
    }
    fn choose_fixture(root: &Path) -> String {
        entity(root, "a");
        let mut f = face(0);
        let crop = format!(
            "{}-crops/synthetic.jpg",
            accumulation::source_prefix(&f.metadata.key.source_name)
        );
        let path = crop_path(root, &f.metadata.key, &crop).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"synthetic jpeg").unwrap();
        f.metadata.crop = Some(crop);
        let key = f.metadata.key.clone();
        save(root, "a", vec![f]);
        choose(root, "a", &key).unwrap()
    }
    #[test]
    fn dismiss_after_choose_removes_photo_and_undo_restores_it() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        choose_fixture(root);
        let photo = root.join("entities").join("a").join(PHOTO);
        assert_eq!(fs::read(&photo).unwrap(), b"synthetic jpeg");
        let token = dismiss(root, "a").unwrap();
        assert!(load(root, "a").unwrap().1.decision.photo.is_none());
        assert!(!photo.exists());
        assert_eq!(confirmed_photo(root, "a").unwrap(), None);
        undo(root, "a", &token).unwrap();
        assert_eq!(fs::read(&photo).unwrap(), b"synthetic jpeg");
        assert_eq!(
            confirmed_photo(root, "a").unwrap(),
            Some(b"synthetic jpeg".to_vec())
        );
    }
    #[test]
    fn undo_choose_to_none_removes_photo() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let token = choose_fixture(root);
        let photo = root.join("entities").join("a").join(PHOTO);
        assert!(photo.is_file());
        undo(root, "a", &token).unwrap();
        assert!(load(root, "a").unwrap().1.decision.photo.is_none());
        assert!(!photo.exists());
        assert_eq!(confirmed_photo(root, "a").unwrap(), None);
    }
    /// A crash between the owner's choice and its copy leaves `photo.jpg` wrong
    /// or behind. Reading a photo changes nothing; the face pass, which runs
    /// anyway, puts the copy right for everyone, with or without faces.
    #[test]
    fn the_face_pass_puts_photo_copies_right_and_reading_one_does_not() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let folder = |id: &str| root.join("entities").join(id);
        choose_fixture(root);
        for id in ["no_state", "no_choice", "damaged", "thing"] {
            entity(root, id);
        }
        fs::write(
            folder("thing").join("entity.json"),
            br#"{"id":"thing","name":"Thing","type":"Tool","blocked":true}"#,
        )
        .unwrap();
        let no_choice = serde_json::to_vec(&FacesState::default()).unwrap();
        fs::write(folder("no_choice").join(STATE), no_choice).unwrap();
        fs::write(folder("damaged").join(STATE), b"{").unwrap();
        let config = |enabled: bool| {
            fs::create_dir_all(root.join("config")).unwrap();
            let config = serde_json::json!({"faces": {"enabled": enabled}});
            fs::write(root.join("config/journal.json"), config.to_string()).unwrap();
        };
        for copy in [None, Some(b"stale jpeg")] {
            let photo = folder("a").join(PHOTO);
            match copy {
                Some(bytes) => fs::write(&photo, bytes).unwrap(),
                None => fs::remove_file(&photo).unwrap(),
            }
            for id in ["no_state", "no_choice", "damaged", "thing"] {
                fs::write(folder(id).join(PHOTO), b"stale jpeg").unwrap();
            }
            let chosen = Some(b"synthetic jpeg".to_vec());
            assert_eq!(confirmed_photo(root, "a").unwrap(), chosen);
            assert_eq!(confirmed_photo(root, "no_state").unwrap(), None);
            assert_eq!(confirmed_photo(root, "no_choice").unwrap(), None);
            config(false);
            cross::reconcile(root).unwrap();
            assert_eq!(fs::read(&photo).ok().as_deref(), copy.map(|b| &b[..]));
            assert!(folder("no_state").join(PHOTO).is_file());

            config(true);
            // An interrupted merge puts off the rest of the pass, not this.
            let recovery = root.join("health/entity-merge-recovery");
            fs::create_dir_all(&recovery).unwrap();
            cross::reconcile(root).unwrap_err();
            fs::remove_dir_all(&recovery).unwrap();
            assert_eq!(fs::read(&photo).unwrap(), b"synthetic jpeg");
            for id in ["no_state", "no_choice", "thing"] {
                assert!(!folder(id).join(PHOTO).exists(), "{id}");
            }
            assert!(folder("damaged").join(PHOTO).is_file(), "nobody can tell");
        }
    }
    #[test]
    fn reconciliation_refreshes_evidence_preserves_rejection_and_shared_activity_references() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        entity(root, "a");
        entity(root, "b");
        let f = face(0);
        let key = f.metadata.key.clone();
        let want = std::collections::BTreeMap::from([("a".into(), vec![f.clone()])]);
        assert_eq!(reconcile(root, "one", &encoder(), &want).unwrap(), 1);
        assert_eq!(reconcile(root, "one", &encoder(), &want).unwrap(), 0);
        reconcile(root, "two", &encoder(), &want).unwrap();
        let token = reject(root, "a", &key).unwrap();
        let mut newer = f;
        newer.metadata.crop = Some("new.jpg".into());
        reconcile(
            root,
            "one",
            &encoder(),
            &std::collections::BTreeMap::from([("b".into(), vec![newer.clone()])]),
        )
        .unwrap();
        assert_eq!(load(root, "a").unwrap().0.unwrap().faces.len(), 1);
        reconcile(root, "two", &encoder(), &std::collections::BTreeMap::new()).unwrap();
        assert!(load(root, "a").unwrap().0.unwrap().faces.is_empty());
        reconcile(
            root,
            "one",
            &encoder(),
            &std::collections::BTreeMap::from([("a".into(), vec![newer])]),
        )
        .unwrap();
        let a = load(root, "a").unwrap().0.unwrap();
        assert!(a.faces[0].metadata.rejected);
        assert_eq!(a.faces[0].metadata.crop.as_deref(), Some("new.jpg"));
        undo(root, "a", &token).unwrap();
        assert!(
            !load(root, "a").unwrap().0.unwrap().faces[0]
                .metadata
                .rejected
        );
        let mut wrong = encoder();
        wrong.id = "other".into();
        assert!(reconcile(root, "one", &wrong, &want).is_err());
    }
    #[test]
    fn removal_distinguishes_stream_layout_and_preserves_confirmed_state_and_undo() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        entity(root, "a");
        let mut f = face(0);
        f.metadata.key.stream = "_default".into();
        let mut direct = f.clone();
        direct.metadata.key.stream_layout = "direct".into();
        save(root, "a", vec![f.clone(), direct.clone()]);
        let chosen = |face: Face, jpeg: Vec<u8>| ChosenPhoto {
            face,
            encoder: encoder(),
            chosen_at: "now".into(),
            jpeg,
        };
        let mut state = FacesState::default();
        state.decision.photo = Some(chosen(f, vec![1]));
        state.last = Some(Undo {
            token: "last".into(),
            decision: Decision {
                photo: Some(chosen(direct.clone(), vec![2])),
                ..Decision::default()
            },
        });
        publish(
            &root.join("entities").join("a"),
            STATE,
            &serde_json::to_vec(&state).unwrap(),
        )
        .unwrap();
        assert_eq!(
            remove_segment_rows(root, &segment_relative(&direct.metadata.key).unwrap()).unwrap(),
            1
        );
        assert_eq!(load(root, "a").unwrap().0.unwrap().faces.len(), 1);
        assert_eq!(confirmed_photo(root, "a").unwrap(), Some(vec![1]));
        undo(root, "a", "last").unwrap();
        assert_eq!(confirmed_photo(root, "a").unwrap(), Some(vec![2]));
    }
    #[test]
    fn clear_settles_merge_before_images_before_erasing_face_material() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        entity(root, "a");
        save(root, "a", pool(3));
        let _trust = crate::hold_entity_trust_lock(root).unwrap();
        let mut rollback = crate::store::merge_rollback::MergeRollback::begin(root).unwrap();
        rollback.capture(root, "entities/a").unwrap();
        rollback.checkpoint(root).unwrap();
        drop(rollback);
        assert!(crate::entity_merge_recovery_pending(root));
        // Clearing needs photos of people off, and they are on by default.
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            br#"{"faces":{"enabled":false}}"#,
        )
        .unwrap();
        accumulation::clear(root, solstone_core_removals::Surface::Cli).unwrap();
        assert!(!crate::entity_merge_recovery_pending(root));
        crate::recover_interrupted_entity_merge(root).unwrap();
        assert!(load(root, "a").unwrap().0.is_none());
        assert!(root.join("entities/a/entity.json").is_file());
    }
    #[test]
    fn merge_carries_rows_rejection_photo_and_rolls_back_the_new_phase() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        entity(root, "source");
        entity(root, "target");
        let mut f = face(0);
        f.metadata.rejected = true;
        save(root, "source", vec![f.clone()]);
        save(root, "target", pool(2));
        let mut state = FacesState::default();
        state.decision.photo = Some(ChosenPhoto {
            face: f,
            encoder: encoder(),
            chosen_at: "now".into(),
            jpeg: vec![7, 8],
        });
        publish(
            &root.join("entities").join("source"),
            STATE,
            &serde_json::to_vec(&state).unwrap(),
        )
        .unwrap();
        let voice = crate::EncoderIdentity {
            id: "test".into(),
            sha256: "0".repeat(64),
            width: 256,
        };
        let before = fs::read(root.join("entities").join("target").join(ARCHIVE)).unwrap();
        let result = crate::store::merge::commit_entity_merge_with_injector(
            root,
            "source",
            "target",
            crate::EntityMergeOptions::default(),
            &voice,
            Some(&|phase, _| phase == "faceprints"),
        );
        assert!(result.is_err());
        assert_eq!(
            fs::read(root.join("entities").join("target").join(ARCHIVE)).unwrap(),
            before
        );
        assert!(root.join("entities").join("source").exists());
        crate::commit_entity_merge(
            root,
            "source",
            "target",
            crate::EntityMergeOptions::default(),
            &voice,
        )
        .unwrap();
        assert!(!root.join("entities").join("source").exists());
        let (a, s) = load(root, "target").unwrap();
        assert_eq!(a.unwrap().faces.len(), 2);
        assert!(s.decision.photo.is_some());
        assert_eq!(confirmed_photo(root, "target").unwrap(), Some(vec![7, 8]));
    }
    #[test]
    fn merge_keeps_none_of_these_from_either_side() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        entity(root, "source");
        entity(root, "target");
        save(root, "source", vec![face(0)]);
        save(root, "target", vec![face(1)]);
        let mut dismissed = FacesState::default();
        dismissed.decision.dismissed_at = Some("2026-11-01T00:00:00Z".into());
        dismissed.decision.dismissed_looks = vec![face(0).embedding];
        publish(
            &root.join("entities").join("source"),
            STATE,
            &serde_json::to_vec(&dismissed).unwrap(),
        )
        .unwrap();
        let voice = crate::EncoderIdentity {
            id: "test".into(),
            sha256: "0".repeat(64),
            width: 256,
        };
        crate::commit_entity_merge(
            root,
            "source",
            "target",
            crate::EntityMergeOptions::default(),
            &voice,
        )
        .unwrap();
        let (_, s) = load(root, "target").unwrap();
        assert_eq!(
            s.decision.dismissed_at.as_deref(),
            Some("2026-11-01T00:00:00Z")
        );
        assert_eq!(s.decision.dismissed_looks, vec![face(0).embedding]);
        assert!(s.decision.photo.is_none());
    }

    #[test]
    fn clear_scrubs_photo_observation_faces_in_live_chronicle_and_trash() {
        struct DummyHold;
        impl solstone_core_trash::Hold for DummyHold {
            fn check(&self) -> std::result::Result<(), String> {
                Ok(())
            }
        }
        struct DummyKind;
        impl solstone_core_trash::Kind for DummyKind {
            fn handles(&self, _: &solstone_core_removals::Unit) -> bool {
                true
            }
            fn hold<'a>(
                &'a self,
                _: &Path,
                _: &solstone_core_trash::Item,
            ) -> std::result::Result<Box<dyn solstone_core_trash::Hold + 'a>, String> {
                Ok(Box::new(DummyHold))
            }
            fn present(&self, _: &Path, _: &str) -> bool {
                true
            }
            fn references(
                &self,
                _: &Path,
                _: &solstone_core_trash::Item,
                _: solstone_core_trash::Change,
                _: &[String],
            ) -> std::result::Result<(), String> {
                Ok(())
            }
        }

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            br#"{"faces":{"enabled":false}}"#,
        )
        .unwrap();
        std::fs::create_dir_all(root.join("entities")).unwrap();

        let make_obs = |day: &str, seg: &str| {
            serde_json::json!({
                "schema": 1,
                "observation_revision": 1,
                "source": {
                    "day": day,
                    "stream": "photos",
                    "segment": seg,
                    "artifact_selector": "original.jpg"
                },
                "time": {
                    "placed_at": format!("{}-{}-{}T12:00:00", &day[0..4], &day[4..6], &day[6..8]),
                    "precision": "second",
                    "provenance": "library_metadata",
                    "time_source": "capture"
                },
                "state": "ready",
                "retry_count": 0,
                "description": { "text": "sunny park", "attribution": "model" },
                "faces": [{
                    "entity_id": "person_a",
                    "face_idx": 0,
                    "bbox": [1.0, 2.0, 30.0, 40.0],
                    "det_score": 0.98,
                    "similarity": 0.87,
                    "margin": 0.14
                }],
                "faces_checked": true,
                "updated_at": "2026-11-19T12:00:00Z"
            })
        };

        // 1. Live photo segment in chronicle/
        let live_seg = root.join("chronicle/20261119/photos/120000_0");
        std::fs::create_dir_all(&live_seg).unwrap();
        std::fs::write(
            live_seg.join("photo_observation.json"),
            serde_json::to_vec_pretty(&make_obs("20261119", "120000_0")).unwrap(),
        )
        .unwrap();

        // 2. Trashed photo segment in trash/
        let trash_seg = root.join("chronicle/20261118/photos/090000_0");
        std::fs::create_dir_all(&trash_seg).unwrap();
        std::fs::write(
            trash_seg.join("photo_observation.json"),
            serde_json::to_vec_pretty(&make_obs("20261118", "090000_0")).unwrap(),
        )
        .unwrap();
        let trashed_item = solstone_core_trash::detach(
            root,
            &DummyKind,
            solstone_core_removals::Unit::Segment {
                day: "20261118".into(),
                stream: "photos".into(),
                segment: "090000_0".into(),
            },
            solstone_core_removals::Action::SegmentDelete,
            solstone_core_removals::Surface::Cli,
            vec!["chronicle/20261118/photos/090000_0".into()],
        )
        .unwrap();

        let count = accumulation::clear(
            root,
            solstone_core_removals::Surface::Web {
                page: solstone_core_removals::Page::Settings,
            },
        )
        .unwrap();
        assert!(
            count >= 2,
            "expected both live and trashed photo observations scrubbed, got {count}"
        );

        let live_after: serde_json::Value = serde_json::from_slice(
            &std::fs::read(live_seg.join("photo_observation.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(live_after["faces"], serde_json::json!([]));
        assert_eq!(live_after["faces_checked"], serde_json::json!(false));
        assert_eq!(live_after["observation_revision"], serde_json::json!(2));
        let live_updated = live_after["updated_at"].as_str().unwrap().to_owned();
        assert!(
            live_updated.as_str() > "2026-11-19T12:00:00Z",
            "expected live updated_at to advance, got {live_updated}"
        );
        assert_eq!(
            live_after["description"]["text"],
            serde_json::json!("sunny park")
        );

        let trashed_obs = solstone_core_trash::held_file(
            root,
            &trashed_item.id,
            "chronicle/20261118/photos/090000_0/photo_observation.json",
        )
        .unwrap();
        let trashed_after: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&trashed_obs).unwrap()).unwrap();
        assert_eq!(trashed_after["faces"], serde_json::json!([]));
        assert_eq!(trashed_after["faces_checked"], serde_json::json!(false));
        assert_eq!(trashed_after["observation_revision"], serde_json::json!(2));
        let trashed_updated = trashed_after["updated_at"].as_str().unwrap().to_owned();
        assert!(
            trashed_updated.as_str() > "2026-11-19T12:00:00Z",
            "expected trashed updated_at to advance, got {trashed_updated}"
        );
        assert_eq!(
            trashed_after["description"]["text"],
            serde_json::json!("sunny park")
        );

        // Repeat clear is a no-op: neither observation bumps past revision 2.
        let second_count = accumulation::clear(
            root,
            solstone_core_removals::Surface::Web {
                page: solstone_core_removals::Page::Settings,
            },
        )
        .unwrap();
        assert_eq!(second_count, 0);
        let live_again: serde_json::Value = serde_json::from_slice(
            &std::fs::read(live_seg.join("photo_observation.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(live_again["observation_revision"], serde_json::json!(2));
        assert_eq!(
            live_again["updated_at"].as_str(),
            Some(live_updated.as_str())
        );
        let trashed_again: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&trashed_obs).unwrap()).unwrap();
        assert_eq!(trashed_again["observation_revision"], serde_json::json!(2));
        assert_eq!(
            trashed_again["updated_at"].as_str(),
            Some(trashed_updated.as_str())
        );
    }

    #[test]
    fn bounded_trust_tries_honour_their_wait_and_tell_busy_from_failed() {
        use crate::TrustLockError;
        use photo_match::{IndexLoadError, try_load_meeting_face_index};
        use std::path::PathBuf;
        use std::sync::mpsc;
        use std::thread;
        use std::time::{Duration, Instant};

        // Hold trust on another thread, through the coordinator or through a
        // separate file descriptor as another process would, for `hold`.
        fn hold(root: &Path, raw: bool, hold: Duration) -> thread::JoinHandle<()> {
            let root = PathBuf::from(root);
            let (held, acquired) = mpsc::channel();
            let holder = thread::spawn(move || {
                if raw {
                    let _lock = crate::hold_entity_trust_lock_raw_for_test(&root).unwrap();
                    held.send(()).unwrap();
                    thread::sleep(hold);
                } else {
                    let _trust = crate::hold_entity_trust_lock(&root).unwrap();
                    held.send(()).unwrap();
                    thread::sleep(hold);
                }
            });
            acquired.recv().unwrap();
            holder
        }

        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        entity(root, "a");
        save(root, "a", pool(3));
        let wait = Duration::from_millis(250);
        let bound = wait + Duration::from_millis(100);

        for raw in [false, true] {
            let holder = hold(root, raw, Duration::from_secs(2));
            let started = Instant::now();
            assert!(matches!(
                crate::try_hold_entity_trust_lock(root, wait),
                Err(TrustLockError::Busy)
            ));
            assert!(
                started.elapsed() <= bound,
                "raw={raw}: {:?}",
                started.elapsed()
            );
            let started = Instant::now();
            assert_eq!(
                try_load_meeting_face_index(root, wait),
                Err(IndexLoadError::Busy)
            );
            assert!(
                started.elapsed() <= bound,
                "raw={raw}: {:?}",
                started.elapsed()
            );
            holder.join().unwrap();

            // A holder that lets go partway through the wait yields the lock.
            let holder = hold(root, raw, Duration::from_millis(100));
            assert!(
                crate::try_hold_entity_trust_lock(root, wait).is_ok(),
                "raw={raw}"
            );
            holder.join().unwrap();
            let holder = hold(root, raw, Duration::from_millis(100));
            assert!(try_load_meeting_face_index(root, wait).is_ok(), "raw={raw}");
            holder.join().unwrap();
        }

        assert!(crate::try_hold_entity_trust_lock(root, Duration::ZERO).is_ok());
        assert!(try_load_meeting_face_index(root, Duration::ZERO).is_ok());
        let outer = crate::hold_entity_trust_lock(root).unwrap();
        let started = Instant::now();
        let inner = crate::try_hold_entity_trust_lock(root, wait).unwrap();
        assert!(started.elapsed() < Duration::from_millis(50));
        drop(inner);
        drop(outer);

        // A roster whose people disagree on the face encoder cannot be read.
        entity(root, "b");
        let mut other = encoder();
        other.id = "other".into();
        let dir = root.join("entities").join("b");
        let binding = solstone_core_journal_io::JournalRoot::open(&dir).unwrap();
        {
            let _trust = crate::hold_entity_trust_lock(root).unwrap();
            storage::save_archive(
                &dir,
                &binding,
                &Archive {
                    envelope: Archive::empty(other).envelope,
                    faces: pool(3),
                },
            )
            .unwrap();
        }
        assert!(matches!(
            try_load_meeting_face_index(root, wait),
            Err(IndexLoadError::Failed(_))
        ));
    }

    #[test]
    fn archive_only_faceprint_ops_skip_non_holder_entity_reads() {
        use crate::store::test_counters::test_instrumentation as counters;
        use serde_json::json;
        use std::collections::BTreeMap;

        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"faces":{"enabled":true}}"#,
        )
        .unwrap();

        entity(root, "holder");
        for i in 0..25 {
            entity(root, &format!("extra_{i:02}"));
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            root.join("entities/holder"),
            root.join("entities/holder_symlink"),
        )
        .unwrap();

        // Create live photo segment directories so `load` retains `Source::Photo` rows.
        for seg in ["120000_0", "120001_0"] {
            fs::create_dir_all(root.join("chronicle/20261101/photos").join(seg)).unwrap();
        }
        let photo_face = |seg: &str, idx: usize, extra_coord: &str| {
            let mut f = face(idx);
            f.metadata.source = Source::Photo;
            f.metadata.key = FaceKey {
                day: "20261101".into(),
                stream: "photos".into(),
                stream_layout: "named".into(),
                segment_key: seg.into(),
                source_name: "original.jpg".into(),
                frame_id: 0,
                face_idx: idx,
            };
            f.metadata.activities = BTreeSet::from([extra_coord.to_owned()]);
            f
        };
        let personal_0 = serde_json::to_string(&["personal", "20261101", "p0"]).unwrap();
        let personal_1 = serde_json::to_string(&["personal", "20261101", "p1"]).unwrap();
        let meeting_coord = serde_json::to_string(&["work", "20261101", "m1"]).unwrap();
        let mut meeting_face = face(0);
        meeting_face.metadata.activities = BTreeSet::from([meeting_coord.clone()]);

        save(
            root,
            "holder",
            vec![
                meeting_face,
                photo_face("120000_0", 1, &personal_0),
                photo_face("120001_0", 2, &personal_1),
            ],
        );

        // Empty batch sync performs zero listings and zero reads.
        counters::reset_test_counters();
        assert_eq!(
            sync_photo_face_activities(root, &BTreeMap::new()).unwrap(),
            0
        );
        assert_eq!(counters::entities_dir_listing_count(), 0);
        assert_eq!(counters::identity_read_count(), 0);

        // Batch photo facet sync scans only the 1 archive holder (ignoring symlink and 25 non-holders).
        let work_0 = serde_json::to_string(&["work", "20261101", "w0"]).unwrap();
        let work_1 = serde_json::to_string(&["work", "20261101", "w1"]).unwrap();
        let replace_work = |coord: &String| {
            BTreeMap::from([(
                ("work".to_owned(), "20261101".to_owned()),
                PhotoFacetCoordinates::Replace(BTreeSet::from([coord.clone()])),
            )])
        };
        let updates = BTreeMap::from([
            (
                "chronicle/20261101/photos/120000_0".to_owned(),
                replace_work(&work_0),
            ),
            (
                "chronicle/20261101/photos/120001_0".to_owned(),
                replace_work(&work_1),
            ),
        ]);
        counters::reset_test_counters();
        assert_eq!(sync_photo_face_activities(root, &updates).unwrap(), 2);
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert_eq!(counters::identity_read_count(), 1);

        let loaded = load(root, "holder").unwrap().0.unwrap();
        let coords_for = |seg: &str| {
            loaded
                .faces
                .iter()
                .find(|f| f.metadata.key.segment_key == seg)
                .unwrap()
                .metadata
                .activities
                .clone()
        };
        assert_eq!(
            coords_for("120000_0"),
            BTreeSet::from([personal_0.clone(), work_0.clone()])
        );
        assert_eq!(
            coords_for("120001_0"),
            BTreeSet::from([personal_1.clone(), work_1.clone()])
        );

        // A day with unreadable lines removes only the coordinates its
        // readable rows account for, and keeps the rest.
        let work_2 = serde_json::to_string(&["work", "20261101", "w2"]).unwrap();
        let readable = BTreeMap::from([(
            "chronicle/20261101/photos/120000_0".to_owned(),
            BTreeMap::from([(
                ("work".to_owned(), "20261101".to_owned()),
                PhotoFacetCoordinates::Readable {
                    coordinates: BTreeSet::from([work_2.clone()]),
                    removable: BTreeSet::from([work_0.clone(), work_2.clone()]),
                },
            )]),
        )]);
        sync_photo_face_activities(root, &readable).unwrap();
        let unknown_work = serde_json::to_string(&["work", "20261101", "unknown"]).unwrap();
        let with_unknown = BTreeMap::from([(
            "chronicle/20261101/photos/120001_0".to_owned(),
            BTreeMap::from([(
                ("work".to_owned(), "20261101".to_owned()),
                PhotoFacetCoordinates::Readable {
                    coordinates: BTreeSet::from([unknown_work.clone()]),
                    removable: BTreeSet::from([work_1.clone()]),
                },
            )]),
        )]);
        sync_photo_face_activities(root, &with_unknown).unwrap();
        let loaded = load(root, "holder").unwrap().0.unwrap();
        let coords_for = |seg: &str| {
            loaded
                .faces
                .iter()
                .find(|f| f.metadata.key.segment_key == seg)
                .unwrap()
                .metadata
                .activities
                .clone()
        };
        assert_eq!(
            coords_for("120000_0"),
            BTreeSet::from([personal_0.clone(), work_2.clone()])
        );
        assert_eq!(
            coords_for("120001_0"),
            BTreeSet::from([personal_1.clone(), unknown_work.clone()])
        );

        // `activity_coordinates` reads only the 1 archive holder.
        counters::reset_test_counters();
        let coords = activity_coordinates(root).unwrap();
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert_eq!(counters::identity_read_count(), 1);
        assert!(coords.contains(&meeting_coord));
        assert!(coords.contains(&work_2));
        assert!(coords.contains(&personal_1));

        // Non-meeting `reconcile_activity` removes stale meeting coordinates without reading non-holders.
        counters::reset_test_counters();
        let non_meeting = json!({"id": "m1", "activity": "writing"})
            .as_object()
            .unwrap()
            .clone();
        accumulation::reconcile_activity(root, "work", "20261101", &non_meeting).unwrap();
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert_eq!(counters::identity_read_count(), 1);
        let after_reconcile = load(root, "holder").unwrap().0.unwrap();
        assert_eq!(after_reconcile.faces.len(), 2);
        assert!(
            after_reconcile
                .faces
                .iter()
                .all(|f| f.metadata.source == Source::Photo)
        );

        // `remove_photo_rows` and `remove_segment_rows` each read only the 1 archive holder.
        counters::reset_test_counters();
        assert_eq!(
            remove_photo_rows(root, "chronicle/20261101/photos/120000_0").unwrap(),
            1
        );
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert_eq!(counters::identity_read_count(), 1);

        counters::reset_test_counters();
        assert_eq!(
            remove_segment_rows(root, "chronicle/20261101/photos/120001_0").unwrap(),
            1
        );
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert_eq!(counters::identity_read_count(), 1);
        assert!(load(root, "holder").unwrap().0.unwrap().faces.is_empty());
    }
}
