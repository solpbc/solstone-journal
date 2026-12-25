// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Saved review and one publication for all selected product folders.

use super::{SourceSeams, source_failed, success};
use crate::cli_argv::{ImportFacet, RegistryDispatch};
use crate::import_publication::{ImportFinish, ImportTerminalInput, finish_import_attempt};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_import::cli_render::CliRun;
use solstone_core_import::size::{BulkReviewWork, Recording};
use solstone_core_import::text::TextCreated;
use solstone_core_import_sources::takeout::{
    self, Archive, keep, keep_plan,
    plan::{self, PlannedAsset, ProductPlan},
};
use solstone_core_import_sources::{facebook, image, linkedin, save};
use solstone_core_journal_io::{
    AtomicWriteOptions, LockOptions, atomic_replace, contained_path, create_directory_with_mode,
    hold_lock,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

#[path = "blog_original.rs"]
mod blog_original;

type Outcome<T> = Result<T, String>;
fn message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub(crate) type ProductInputs<R> = (Vec<ProductPlan>, R);

pub(super) fn takeout(
    dispatch: &RegistryDispatch,
    journal: &Path,
) -> Outcome<ProductInputs<impl FnMut(&PlannedAsset) -> io::Result<Vec<u8>> + use<>>> {
    let mut archive = Archive::open(&dispatch.media).map_err(message)?;
    let zone = solstone_core_journal_config::owner_zone(journal);
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(zone.clone())
        .date();
    let mut container = ProductPlan::new("google_takeout");
    let mut plans = Vec::new();
    if takeout::keep::claims(&mut archive)
        && keep_plan::yes_no(&mut container, &dispatch.bulk_selection, "product", true)
            .map_err(message)?
    {
        plans.push(
            keep_plan::plan(
                &mut archive,
                journal,
                &dispatch.bulk_selection,
                &zone,
                today,
            )
            .map_err(message)?,
        );
    }
    let mut supported = vec!["Keep"];
    if solstone_core_import_sources::old_blogs::claims_blogger(&mut archive) {
        supported.push("Blogger");
        plans.push(
            solstone_core_import_sources::old_blogs::plan_blogger_group(
                &mut archive,
                journal,
                &dispatch.bulk_selection,
                &zone,
                today,
            )
            .map_err(message)?,
        );
    }
    let others = takeout::other_products(&archive, &supported);
    if !others.is_empty() {
        if others.contains("Calendar") {
            container.lines.push(keep_plan::copy("calendar"));
        }
        container.lines.push(keep_plan::detail(
            "other",
            &keep_plan::sample(&others.into_iter().collect::<Vec<_>>()),
        ));
    }
    plans.insert(0, container);
    // The reader has its own bounded decoding pass after discovery and planning.
    let mut reader = Archive::open(&dispatch.media).map_err(message)?;
    Ok((plans, move |asset: &PlannedAsset| {
        reader.read(&asset.member, keep::MAX_ATTACHMENT)
    }))
}

fn audio_request(
    d: &RegistryDispatch,
    journal: &Path,
    asset: &PlannedAsset,
    input: &Path,
) -> crate::audio::AudioImportRequest {
    let at = asset
        .at
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal));
    crate::audio::AudioImportRequest {
        source_media: input.into(),
        journal_root: journal.into(),
        day: solstone_core_time::day_key(at.date()),
        base_timestamp: at.datetime(),
        source_instant: Some(asset.at),
        import_id: d.timestamp.clone(),
        stream: "import.audio".into(),
        facet: match &d.facet {
            ImportFacet::Facet(name) => Some(name.clone()),
            _ => None,
        },
        setting: None,
        wait_for_processing: false,
        stall_timeout: Duration::from_secs(30),
        stall_audio_factor: 1.0,
        poll_interval: Duration::from_millis(250),
    }
}

// Google Keep voice clips use both the raw AMR and 3GPP containers.
// Normalize speech to the same PCM format the journal's transcription path reads.
fn speech_input(path: &Path) -> Outcome<PathBuf> {
    use solstone_core_observe_audio::{SAMPLE_RATE, UnitDecoder, audio_to_wav_bytes};
    use std::io::{Seek, SeekFrom, Write};
    if !path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        ["amr", "awb", "3gp", "3gpp"]
            .iter()
            .any(|v| s.eq_ignore_ascii_case(v))
    }) {
        return Ok(path.to_owned());
    }
    let out = path.with_extension("wav");
    let mut decoder = UnitDecoder::open(path).map_err(message)?;
    let mut wav = fs::File::create(&out).map_err(message)?;
    wav.write_all(&audio_to_wav_bytes(&[], SAMPLE_RATE).map_err(message)?)
        .map_err(message)?;
    let mut bytes = 0u32;
    while let Some(samples) = decoder.pull(SAMPLE_RATE as usize).map_err(message)? {
        if !solstone_core_import::work_continues() {
            return Err(keep_plan::copy("pending"));
        }
        let encoded = audio_to_wav_bytes(&samples, SAMPLE_RATE).map_err(message)?;
        let pcm = &encoded[44..];
        bytes = bytes
            .checked_add(pcm.len() as u32)
            .filter(|n| u64::from(*n) <= keep::MAX_ATTACHMENT)
            .ok_or("voice recording exceeds the decoded limit")?;
        wav.write_all(pcm).map_err(message)?;
    }
    if bytes == 0 {
        return Err("empty voice recording".to_owned());
    }
    wav.seek(SeekFrom::Start(4)).map_err(message)?;
    wav.write_all(&(bytes + 36).to_le_bytes())
        .map_err(message)?;
    wav.seek(SeekFrom::Start(40)).map_err(message)?;
    wav.write_all(&bytes.to_le_bytes()).map_err(message)?;
    Ok(out)
}
struct Review {
    keep_container: bool,
    size: Value,
    placements: BTreeSet<Recording>,
    // Keep each verified file in a private directory until the transaction has been prepared.
    _temp: tempfile::TempDir,
    inputs: BTreeMap<String, PathBuf>,
    speech: BTreeMap<String, PathBuf>,
    omitted: BTreeSet<String>,
}

fn review(
    d: &RegistryDispatch,
    journal: &Path,
    plans: &[ProductPlan],
    mut read: impl FnMut(&PlannedAsset) -> io::Result<Vec<u8>>,
) -> Outcome<Review> {
    let temp = tempfile::tempdir().map_err(message)?;
    let shadow = temp.path().join("placements");
    let zone = solstone_core_journal_config::owner_zone(journal);
    if let Some(name) = zone.iana_name() {
        put(
            &shadow.join("config/journal.json"),
            json!({"identity":{"timezone":name}}).to_string().as_bytes(),
        )?;
    }
    let mut seeded = BTreeSet::new();
    let mut inputs = BTreeMap::new();
    let mut speech = BTreeMap::new();
    let mut omitted = BTreeSet::new();
    let mut size = plan::size(plans);
    let mut extra = 0;
    let mut available = true;
    let mut lines = Vec::new();
    let mut choices = Vec::new();
    let mut any = false;
    for p in plans {
        lines.extend(p.lines.iter().chain(&p.asides).cloned());
        choices.extend(p.choices.iter().cloned());
        any |= !p.files.is_empty() || !p.assets.is_empty() || p.settles;
        for asset in &p.assets {
            if !inputs.contains_key(&asset.digest) {
                let bytes = read(asset).map_err(message)?;
                if format!("{:x}", Sha256::digest(&bytes)) != asset.digest {
                    return Err(keep_plan::copy("stale"));
                }
                let dir = temp.path().join(&asset.digest);
                fs::create_dir(&dir).map_err(message)?;
                let path = dir.join(super::held_file_name(&asset.file_name));
                fs::write(&path, bytes).map_err(message)?;
                inputs.insert(asset.digest.clone(), path);
            }
            if !asset.process {
                continue;
            }
            let path = &inputs[&asset.digest];
            let at = asset
                .at
                .to_zoned_datetime(zone.clone())
                .strftime("%Y%m%d_%H%M%S")
                .to_string();
            let projection = match asset.media {
                keep::Media::Image => {
                    let day = solstone_core_time::day_key(
                        asset.at.to_zoned_datetime(zone.clone()).date(),
                    );
                    if seeded.insert((day.clone(), "import.image")) {
                        seed_day(journal, &shadow, &day, "import.image")?;
                    }
                    image::preview_size(path, &shadow, &zone, Some(&at), None).map_err(message)
                }
                keep::Media::Audio => speech_input(path).and_then(|prepared| {
                    let real = crate::audio::preview(&audio_request(d, journal, asset, &prepared))
                        .map_err(message)?;
                    if real.recordings.is_empty() {
                        return Err(keep_plan::detail("media_failed", &asset.file_name));
                    }
                    for day in real.days() {
                        if seeded.insert((day.to_owned(), "import.audio")) {
                            seed_day(journal, &shadow, day, "import.audio")?;
                        }
                    }
                    let size = crate::audio::preview(&audio_request(d, &shadow, asset, &prepared))
                        .map_err(message)?;
                    speech.insert(asset.digest.clone(), prepared);
                    Ok(size)
                }),
            };
            match projection {
                Ok(projection) => {
                    for r in &projection.recordings {
                        let dir = shadow
                            .join("chronicle")
                            .join(&r.day)
                            .join(&r.stream)
                            .join(&r.segment);
                        create_directory_with_mode(&dir, 0o700).map_err(message)?;
                    }
                    extra += projection.recordings.len();
                    size.recordings.extend(projection.recordings);
                }
                Err(_) => {
                    available = false;
                    omitted.insert(asset.digest.clone());
                    lines.push(keep_plan::detail("media_failed", &asset.file_name));
                }
            }
        }
    }
    if !available {
        let mut omissions = ProductPlan::new("media");
        available = keep_plan::yes_no(&mut omissions, &d.bulk_selection, "partial", false)
            .map_err(message)?;
        if !choices.iter().any(|choice| choice["key"] == "partial") {
            choices.extend(omissions.choices);
        }
        any = plans.iter().any(|p| {
            !p.files.is_empty()
                || p.settles
                || p.assets
                    .iter()
                    .any(|a| a.keep_original || !omitted.contains(&a.digest))
        });
    }
    let work = BulkReviewWork {
        changed_segments: size.recordings.len() - never_thought_about(plans),
        attachment_thoughts: extra + plans.iter().map(|p| p.thoughts).sum::<usize>(),
    };
    let entries: usize = plans.iter().map(|p| p.entries).sum();
    let mut value: Value = serde_json::from_str(&size.render(true)).map_err(message)?;
    value["entries"] = json!(entries);
    value["bulk_choices"] = json!(choices);
    let elsewhere: usize = plans.iter().map(|plan| plan.elsewhere).sum();
    if elsewhere > 0 {
        value["bulk_elsewhere"] = json!(elsewhere);
    }
    value["review_lines"] = json!(lines);
    if available {
        value["estimated_thoughts"] = json!(work.estimated_thoughts());
    }
    let digest = plan::digest(plans, &d.bulk_selection).map_err(message)?;
    let keep_container = if d.source.name() == "old_blogs" {
        solstone_core_import::read_provenance(journal, &d.timestamp)
            .map_err(message)?
            .and_then(|m| m.get("bulk_keep_original").and_then(Value::as_bool))
            .unwrap_or(false)
    } else {
        false
    };
    let needs_original = if keep_container {
        let hash = solstone_core_import::hash_source(&d.media).map_err(message)?;
        !blog_original::already_kept(journal, hash.as_str())?
    } else {
        false
    };
    let retention_only = needs_original && plans.iter().any(|p| p.skipped > 0);
    let pictures = plans
        .iter()
        .flat_map(|p| &p.pictures)
        .fold(0u64, |sum, picture| sum.saturating_add(picture.size));
    // Free space changes from minute to minute, so it is not in the digest.
    let fits = facebook::pictures_fit(journal, pictures).map_err(message)?;
    if !fits {
        lines.push(solstone_core_cli_copy::text(
            "journal.cli.importer.facebook.picturesnoroom",
        ));
        value["review_lines"] = json!(lines);
    }
    let answered = available && fits && plans.iter().all(|p| p.ready);
    value["ready"] = json!(answered && (any || retention_only));
    // An unanswered question can still bring something in, whatever else is ready.
    let waiting = choices
        .iter()
        .any(|choice| choice["options"].is_array() && choice["selected"] == "");
    value["nothing_new"] = json!(answered && !waiting && !any && !retention_only);
    let thinking = solstone_core_import::size::thinking_settings(journal)?;
    value["plan_digest"] = json!(format!(
        "{:x}",
        Sha256::digest(
            serde_json::to_vec(&(
                digest,
                &size,
                extra,
                available,
                keep_container,
                needs_original,
                thinking.digest,
                &omitted
            ))
            .map_err(message)?
        )
    ));
    Ok(Review {
        keep_container,
        size: value,
        placements: size.recordings,
        inputs,
        speech,
        omitted,
        _temp: temp,
    })
}

pub(crate) fn dispatch_products<R>(
    mut dispatch: RegistryDispatch,
    journal: &Path,
    seams: &SourceSeams<'_>,
    build: impl Fn(&RegistryDispatch, &Path) -> Outcome<(Vec<ProductPlan>, R)>,
) -> (CliRun, Option<String>)
where
    R: FnMut(&PlannedAsset) -> io::Result<Vec<u8>>,
{
    let mut selected = None;
    let source = dispatch.source.name();
    let result = (|| {
        let staged_id = solstone_core_import::snapshot::staged_id(journal, &dispatch.media);
        if let Some(id) = &staged_id {
            dispatch.timestamp.clone_from(id);
        }
        if dispatch.dry_run {
            let (plans, read) = build(&dispatch, journal)?;
            let reviewed = review(&dispatch, journal, &plans, read)?;
            return Ok(format!("{}\n", reviewed.size));
        }
        let root = journal.join("imports");
        create_directory_with_mode(&root, 0o700).map_err(message)?;
        let _guard =
            hold_lock(root.join(".takeout.lock"), LockOptions::default()).map_err(message)?;
        // Finish any already-confirmed transaction before computing live identities.
        if let Some(prior) = recover(journal, &dispatch.timestamp)?
            && prior.id == dispatch.timestamp
        {
            selected = Some(prior.id);
            return Ok(prior.summary);
        }
        let meta = solstone_core_import::read_provenance(journal, &dispatch.timestamp)
            .map_err(message)?
            .ok_or_else(|| keep_plan::copy("stale"))?;
        if staged_id.is_some() {
            let record = &root.join(&dispatch.timestamp);
            let preview = meta
                .get("preview")
                .ok_or_else(|| keep_plan::copy("stale"))?;
            let relative = preview["relative"]
                .as_str()
                .ok_or_else(|| keep_plan::copy("stale"))?;
            if beneath(record, Path::new(relative))?
                != fs::canonicalize(&dispatch.media).map_err(message)?
                || !preview["token"].is_string()
                || meta.get("source_hint").and_then(Value::as_str) != Some(source)
            {
                return Err(keep_plan::copy("stale"));
            }
            solstone_core_import::snapshot::verify(
                &dispatch.media,
                preview["digest"]
                    .as_str()
                    .ok_or_else(|| keep_plan::copy("stale"))?,
            )
            .map_err(message)?;
        }
        let expected = meta
            .get("preview")
            .and_then(|v| v["size"]["plan_digest"].as_str())
            .ok_or_else(|| keep_plan::copy("stale"))?
            .to_owned();
        let (plans, read) = build(&dispatch, journal)?;
        let reviewed = review(&dispatch, journal, &plans, read)?;
        if reviewed.size["ready"] != true || reviewed.size["plan_digest"] != expected {
            return Err(keep_plan::copy("stale"));
        }
        let reservations = reservations(&plans);
        for entry in fs::read_dir(&root).map_err(message)? {
            let entry = entry.map_err(message)?;
            let other = entry.file_name();
            let Some(other) = other.to_str() else {
                continue;
            };
            if !entry.file_type().map_err(message)?.is_dir()
                || other == dispatch.timestamp
                || !solstone_core_import::import_trash::is_import_id(other)
            {
                continue;
            }
            if let Some(intent) = read_intent(journal, other)?
                && !intent.reservations.is_disjoint(&reservations)
            {
                recover(journal, other)?;
                return Err(keep_plan::copy("stale"));
            }
        }
        let requested = dispatch.timestamp.clone();
        let hash = solstone_core_import::hash_source(&dispatch.media).map_err(message)?;
        if meta.get("source_hash").and_then(Value::as_str) != Some(hash.as_str()) {
            return Err(keep_plan::copy("stale"));
        }
        solstone_core_import::bind_exact_import_record(journal, &requested).map_err(message)?;
        selected = Some(requested.clone());
        if super::refuse_if_live_running(journal, &requested, dispatch.source).is_some() {
            return Err(keep_plan::copy("pending"));
        }
        let facts = solstone_core_import::admit_running_attempt(
            journal,
            &requested,
            super::now_ms(),
            Some(source),
        )
        .map_err(message)?;
        let generation = facts.generation;
        let _attempt = ReleaseAttempt(journal, &requested);
        // A process can stop before a prepared transaction has an intent.
        // This lease and the absent intent establish that these private stages are abandoned.
        for entry in fs::read_dir(root.join(&requested)).map_err(message)? {
            let entry = entry.map_err(message)?;
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(".takeout-stage-")
                && entry.file_type().map_err(message)?.is_dir()
            {
                fs::remove_dir_all(entry.path()).map_err(message)?;
            }
        }
        let result = prepare(&dispatch, journal, seams, &plans, &reviewed, generation);
        let mut intent = match result {
            Ok(intent) => intent,
            Err(error) => {
                finish_import_attempt(
                    journal,
                    &requested,
                    generation,
                    source,
                    ImportTerminalInput::Failed(&[]),
                )
                .map_err(message)?;
                return Err(error);
            }
        };
        commit(journal, &mut intent)?;
        Ok(format!("{}\n", intent.summary))
    })();
    (
        match result {
            Ok(body) => success(body),
            Err(e) => source_failed(source, &e),
        },
        selected,
    )
}

/// Segments holding only a list of connections, which no model reads.
fn never_thought_about(plans: &[ProductPlan]) -> usize {
    plans
        .iter()
        .flat_map(|plan| plan.files.iter().map(move |file| (plan.source, file)))
        .filter(|(_, file)| {
            file.name == solstone_core_format::content::segment_items::CONNECTIONS_PASSAGE
        })
        .map(|(source, file)| (source, &file.day, &file.segment))
        .collect::<BTreeSet<_>>()
        .len()
}

const INTENT: &str = ".takeout-commit.json";
const MARK: &str = ".takeout-owner";
fn put(path: &Path, bytes: &[u8]) -> Outcome<()> {
    create_directory_with_mode(path.parent().ok_or("missing directory")?, 0o700)
        .map_err(message)?;
    atomic_replace(path, bytes, AtomicWriteOptions { mode: Some(0o600) }).map_err(message)
}
fn beneath(root: &Path, path: &Path) -> Outcome<PathBuf> {
    let relative = path
        .to_str()
        .ok_or("invalid import path")?
        .replace(std::path::MAIN_SEPARATOR, "/");
    contained_path(root, &relative).map_err(message)
}
#[derive(Serialize, Deserialize)]
struct Output {
    day: String,
    stream: String,
    segment: String,
    files: BTreeSet<String>,
}
#[derive(Serialize, Deserialize)]
struct Intent {
    id: String,
    generation: u64,
    predecessor: Option<u64>,
    #[serde(default)]
    needs_review: bool,
    source: String,
    reservations: BTreeSet<String>,
    digest: String,
    stage: String,
    media: PathBuf,
    outputs: Vec<Output>,
    receipts: Vec<String>,
    entries: u64,
    summary: String,
    audio: Vec<crate::audio::EmbeddedAudioInstall>,
}
fn payload(journal: &Path, i: &Intent) -> Outcome<PathBuf> {
    if !solstone_core_import::import_trash::is_import_id(&i.id)
        || !i.stage.starts_with(".takeout-stage-")
        || i.stage.contains(['/', '\\'])
    {
        return Err("invalid product transaction".into());
    }
    beneath(journal, &Path::new("imports").join(&i.id).join(&i.stage))
}
fn coordinate(o: &Output) -> Outcome<PathBuf> {
    if !solstone_core_format::segment::is_date_key(&o.day)
        || solstone_core_format::segment::segment_key(&o.segment).as_ref() != Some(&o.segment)
        || !(solstone_core_format::content::segment_items::chat_stream(&o.stream)
            || o.stream.strip_prefix("import.").is_some_and(|s| {
                !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
            }))
    {
        return Err("invalid product placement".into());
    }
    Ok(Path::new("chronicle")
        .join(&o.day)
        .join(&o.stream)
        .join(&o.segment))
}

struct ReleaseAttempt<'a>(&'a Path, &'a str);
impl Drop for ReleaseAttempt<'_> {
    fn drop(&mut self) {
        solstone_core_import::release_attempt(self.0, self.1);
    }
}
fn reservations(plans: &[ProductPlan]) -> BTreeSet<String> {
    plans
        .iter()
        .flat_map(|p| {
            p.records
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|r| r["identity"].as_str())
                .map(|id| format!("{}:{id}", p.source))
        })
        .collect()
}
fn read_intent(journal: &Path, id: &str) -> Outcome<Option<Intent>> {
    let path = solstone_core_import::staging::import_directory(journal, id)
        .map_err(message)?
        .join(INTENT);
    match fs::read(path) {
        Ok(bytes) => {
            let i: Intent = serde_json::from_slice(&bytes).map_err(message)?;
            if i.id != id {
                return Err(keep_plan::copy("stale"));
            }
            Ok(Some(i))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(message(e)),
    }
}
fn recover(journal: &Path, id: &str) -> Outcome<Option<Intent>> {
    let Some(mut intent) = read_intent(journal, id)? else {
        return Ok(None);
    };
    let _attempt = ReleaseAttempt(journal, id);
    commit(journal, &mut intent)?;
    Ok(Some(intent))
}

fn add_outputs(
    stage: &Path,
    installed: &[PathBuf],
    outputs: &mut BTreeMap<(String, String, String), BTreeSet<String>>,
) -> Outcome<()> {
    for file in installed {
        let rel = file
            .strip_prefix(stage.join("chronicle"))
            .map_err(message)?;
        let parts: Vec<_> = rel
            .iter()
            .map(|s| s.to_str().ok_or("invalid product filename"))
            .collect::<Result<_, _>>()?;
        if let [day, stream, segment, name] = parts.as_slice() {
            outputs
                .entry((day.to_string(), stream.to_string(), segment.to_string()))
                .or_default()
                .insert(name.to_string());
        }
    }
    Ok(())
}

// Existing live coordinates are occupied during allocation in the private journal.
// Only directory names are mirrored. No other journal contents enter the staging area.
fn seed_day(journal: &Path, stage: &Path, day: &str, stream: &str) -> Outcome<()> {
    let rel = Path::new("chronicle").join(day).join(stream);
    let src = beneath(journal, &rel)?;
    let dest = beneath(stage, &rel)?;
    let listing = match fs::read_dir(src) {
        Ok(l) => l,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(message(e)),
    };
    create_directory_with_mode(&dest, 0o700).map_err(message)?;
    for entry in listing {
        let name = entry.map_err(message)?.file_name();
        let key = name.to_string_lossy();
        if solstone_core_format::segment::segment_key(&key).is_some() {
            let blocker = dest.join(name);
            if !blocker.try_exists().map_err(message)? {
                fs::create_dir(blocker).map_err(message)?;
            }
        }
    }
    Ok(())
}
fn prepare(
    d: &RegistryDispatch,
    journal: &Path,
    seams: &SourceSeams<'_>,
    plans: &[ProductPlan],
    review: &Review,
    generation: u64,
) -> Outcome<Intent> {
    let dir = journal.join("imports").join(&d.timestamp);
    let temp = tempfile::Builder::new()
        .prefix(".takeout-stage-")
        .tempdir_in(&dir)
        .map_err(message)?;
    let canonical_stage = fs::canonicalize(temp.path()).map_err(message)?;
    let stage = canonical_stage.as_path();
    let zone = solstone_core_journal_config::owner_zone(journal);
    if let Some(zone_name) = zone.iana_name() {
        put(
            &stage.join("config/journal.json"),
            json!({"identity":{"timezone":zone_name}})
                .to_string()
                .as_bytes(),
        )?;
    }
    let mut outputs = BTreeMap::new();
    let mut receipts = Vec::new();
    let mut asset_receipts = BTreeMap::<&str, Vec<Value>>::new();
    let mut lines = Vec::new();
    let mut content = Vec::new();
    let mut audio = Vec::new();
    let mut seeded = BTreeSet::new();
    let mut retained = BTreeSet::new();
    let receipt_rel = Path::new("imports").join(&d.timestamp);
    let receipt_dir = stage.join(&receipt_rel);
    for plan in plans {
        if !plan.metadata.is_null() {
            let name = format!("takeout-meta-{}.json", plan.source);
            put(
                &receipt_dir.join(&name),
                &serde_json::to_vec(&plan.metadata).map_err(message)?,
            )?;
            receipts.push(name);
        }
        if !plan.records.as_array().is_some_and(Vec::is_empty) {
            let name = format!("takeout-{}.json", plan.source);
            let mut records = plan.records.clone();
            if let Some(rows) = records.as_array_mut() {
                for row in rows {
                    if let Some(assets) = row["assets"].as_array_mut() {
                        assets.retain(|v| {
                            v.as_str()
                                .is_none_or(|digest| !review.omitted.contains(digest))
                        });
                    }
                }
            }
            put(
                &receipt_dir.join(&name),
                &serde_json::to_vec(&records).map_err(message)?,
            )?;
            receipts.push(name);
        }
        for item in &plan.items {
            serde_json::to_writer(&mut content, item).map_err(message)?;
            content.push(b'\n');
        }
        lines.extend(plan.lines.iter().cloned());
        for f in &plan.files {
            let rel = Path::new("chronicle")
                .join(&f.day)
                .join(&plan.stream)
                .join(&f.segment)
                .join(&f.name);
            let path = beneath(stage, &rel)?;
            create_directory_with_mode(path.parent().ok_or("missing segment directory")?, 0o700)
                .map_err(message)?;
            save::write_segment_private(&path, f.contents.as_bytes(), f.display_receipt.as_deref())
                .map_err(message)?;
            add_outputs(stage, &[path], &mut outputs)?;
        }
        // Not outputs: the segment is announced by its text, and the planner
        // asks for each picture to be read once the segment is live.
        facebook::stage_pictures(
            &d.media,
            &plan.pictures,
            &stage.join("chronicle"),
            &plan.stream,
        )
        .map_err(message)?;
        for asset in &plan.assets {
            let path = &review.inputs[&asset.digest];
            let name = super::held_file_name(&asset.file_name);
            let relative = Path::new(&asset.digest).join(&name);
            if asset.keep_original {
                asset_receipts.entry(plan.source).or_default().push(json!({"digest":asset.digest,"at":asset.at.as_microsecond(),"original":format!("originals/{}/{}",asset.digest,name)}));
            }
            if asset.keep_original && retained.insert(relative.clone()) {
                solstone_core_import::originals::preserve_original(
                    stage,
                    &d.timestamp,
                    path,
                    &relative,
                    &asset.digest,
                )?;
                receipts.push(format!("originals/{}/{}", asset.digest, name));
            }
            if !asset.process || review.omitted.contains(&asset.digest) {
                continue;
            }
            let stamp = asset.at.to_zoned_datetime(zone.clone());
            let day = solstone_core_time::day_key(stamp.date());
            let stream = match asset.media {
                keep::Media::Image => "import.image",
                keep::Media::Audio => "import.audio",
            };
            if seeded.insert((day.clone(), stream)) {
                seed_day(journal, stage, &day, stream)?;
            }
            match asset.media {
                keep::Media::Image => {
                    let at = stamp.strftime("%Y%m%d_%H%M%S").to_string();
                    let prepared = if plan.photos {
                        image::prepare_undescribed_image(path, &zone, &at)
                    } else {
                        image::prepare_image(path, seams.image, &zone, Some(&at), None)
                    }
                    .map_err(|e| format!("{} {e}", keep_plan::detail("media_failed", &name)))?;
                    let publication = &solstone_core_import::publish::NativePublicationOperations;
                    let image = if plan.photos {
                        image::stage_image_at(
                            &prepared,
                            stage,
                            stamp.datetime(),
                            publication,
                            &d.timestamp,
                        )
                    } else if matches!(
                        prepared.description,
                        image::DescriptionOutcome::Unavailable { .. }
                    ) {
                        return Err(keep_plan::detail("media_failed", &name));
                    } else {
                        image::install_image_at(
                            &prepared,
                            stage,
                            stamp.datetime(),
                            publication,
                            Some((&d.timestamp, &name)),
                        )
                    }
                    .map_err(message)?;
                    let proof = image
                        .files_created
                        .iter()
                        .filter_map(|p| p.strip_prefix(stage).ok())
                        .filter(|p| {
                            p.ends_with("image_transcript.md")
                                || p.ends_with("screenshot_transcript.md")
                        })
                        .collect::<Vec<_>>();
                    asset_receipts.entry(plan.source).or_default().push(
                        json!({"digest":asset.digest,"at":asset.at.as_microsecond(),"files":proof}),
                    );
                    add_outputs(stage, &image.files_created, &mut outputs)?;
                }
                keep::Media::Audio => {
                    let path = &review.speech[&asset.digest];
                    let projected = crate::audio::preview(&audio_request(d, journal, asset, path))
                        .map_err(message)?;
                    for day in projected.days() {
                        if seeded.insert((day.to_owned(), stream)) {
                            seed_day(journal, stage, day, stream)?;
                        }
                    }
                    let install = crate::audio::import_embedded_audio_sync(audio_request(
                        d, stage, asset, path,
                    ))
                    .map_err(|e| format!("{} {e}", keep_plan::detail("media_failed", &name)))?
                    .ok_or_else(|| keep_plan::detail("media_failed", &name))?;
                    if install.created.len() != projected.recordings.len() {
                        return Err(keep_plan::detail("media_failed", &name));
                    }
                    let proof = install
                        .created
                        .iter()
                        .map(|s| {
                            Path::new("chronicle")
                                .join(&s.day)
                                .join(&s.stream)
                                .join(&s.segment)
                        })
                        .collect::<Vec<_>>();
                    asset_receipts.entry(plan.source).or_default().push(json!({"digest":asset.digest,"at":asset.at.as_microsecond(),"segments":proof}));
                    add_outputs(stage, &install.files_created, &mut outputs)?;
                    audio.push(install);
                }
            }
        }
    }
    for p in plans {
        for a in &p.assets {
            if review.omitted.contains(&a.digest) {
                lines.push(keep_plan::detail("missing", &a.file_name));
            }
        }
    }
    for (source, mut rows) in asset_receipts {
        for row in &mut rows {
            row["import_id"] = json!(d.timestamp);
        }
        let name = format!("takeout-media-{source}.json");
        put(
            &receipt_dir.join(&name),
            &serde_json::to_vec(&rows).map_err(message)?,
        )?;
        receipts.push(name);
    }
    let entries: u64 = plans.iter().map(|p| p.entries as u64).sum();
    let messages: u64 = plans
        .iter()
        .filter(|p| {
            matches!(
                p.source,
                facebook::MESSENGER
                    | facebook::instagram::MESSAGES
                    | linkedin::MESSAGES
                    | "whatsapp"
            )
        })
        .map(|p| p.entries as u64)
        .sum();
    let source = d.source.name();
    for (key, count) in [("messagesadded", messages), ("added", entries - messages)] {
        if count == 0
            && (key == "messagesadded" || matches!(source, "facebook" | "instagram" | "whatsapp"))
        {
            continue;
        }
        let count = count.to_string();
        lines.insert(
            0,
            match source {
                "telegram" | "whatsapp" => solstone_core_cli_copy::strings(
                    "journal.cli.importer.facebook.messagesadded",
                    [("value", count.as_str())],
                ),
                "instagram" => solstone_core_cli_copy::strings(
                    &format!("journal.cli.importer.facebook.{key}"),
                    [("value", count.as_str())],
                ),
                "facebook" | "linkedin" | "mem" => solstone_core_cli_copy::strings(
                    &format!("journal.cli.importer.{source}.{key}"),
                    [("value", count.as_str())],
                ),
                _ => keep_plan::detail("added", &count),
            },
        );
    }
    if !retained.is_empty() {
        lines.push(keep_plan::detail("retained", &retained.len().to_string()));
    }
    if review.keep_container {
        lines.push(solstone_core_cli_copy::text(
            "journal.cli.importer.blog.kept",
        ));
    }
    let summary = lines.join("\n");
    put(&receipt_dir.join("finish.txt"), summary.as_bytes())?;
    put(&receipt_dir.join("content_manifest.jsonl"), &content)?;
    receipts.extend([
        "finish.txt".to_owned(),
        "content_manifest.jsonl".to_owned(),
        "manifest.json".to_owned(),
    ]);
    let outputs = outputs
        .into_iter()
        .map(|((day, stream, segment), files)| Output {
            day,
            stream,
            segment,
            files,
        })
        .collect::<Vec<_>>();
    let actual: BTreeSet<_> = outputs
        .iter()
        .map(|o| Recording {
            day: o.day.clone(),
            stream: o.stream.clone(),
            segment: o.segment.clone(),
        })
        .collect();
    if actual != review.placements {
        return Err(keep_plan::copy("stale"));
    }
    let mut days = BTreeSet::new();
    let mut paths = Vec::new();
    let digest = review.size["plan_digest"]
        .as_str()
        .ok_or("missing review")?
        .to_owned();
    for o in &outputs {
        let rel = coordinate(o)?;
        let live = beneath(journal, &rel)?;
        if live.try_exists().map_err(message)? {
            return Err(keep_plan::copy("stale"));
        }
        put(&stage.join(&rel).join(MARK), d.timestamp.as_bytes())?;
        days.insert(o.day.clone());
        paths.extend(o.files.iter().map(|f| live.join(f).display().to_string()));
    }
    let hash = solstone_core_import::hash_source(&d.media).map_err(message)?;
    if d.source.name() == "old_blogs" {
        solstone_core_import::originals::capture_choice(journal, &d.timestamp, d.source.name())?;
        solstone_core_import::originals::preserve_unstaged_choice(
            journal,
            &d.timestamp,
            &d.media,
            hash.as_str(),
        )?;
    }
    solstone_core_import::write_manifest(&solstone_core_import::ManifestWriteRequest {
        journal_root: stage,
        import_id: &d.timestamp,
        source_type: d.source.name(),
        source_hash: &hash,
        entry_count: entries,
        days_affected: &days.into_iter().collect::<Vec<_>>(),
        files_created: &paths,
        imported_via: "native",
        link_id: None,
        observer_handle: None,
        raw_retention: None,
        span: None,
    })
    .map_err(message)?;
    let intent = Intent {
        id: d.timestamp.clone(),
        generation,
        predecessor: None,
        needs_review: false,
        source: d.source.name().to_owned(),
        reservations: reservations(plans),
        digest,
        stage: stage.file_name().unwrap().to_string_lossy().into_owned(),
        media: d.media.clone(),
        outputs,
        receipts,
        entries,
        summary,
        audio,
    };
    put(
        &dir.join(INTENT),
        &serde_json::to_vec(&intent).map_err(message)?,
    )?;
    let _stage = temp.keep();
    Ok(intent)
}

/// Whether a segment this import put in the journal isn't there now: the owner has taken it
/// out. Asked before its lock is taken, which a deleted segment refuses.
fn taken_out(journal: &Path, i: &Intent, stage: &Path, o: &Output) -> Outcome<bool> {
    let rel = coordinate(o)?;
    let dest = beneath(journal, &rel)?;
    let transit = dest.with_file_name(format!(".takeout-{}-{}", i.id, o.segment));
    Ok(
        fs::read(dest.join(MARK)).ok().as_deref() != Some(i.id.as_bytes())
            && !transit.try_exists().map_err(message)?
            && !beneath(stage, &rel)?.try_exists().map_err(message)?,
    )
}

// A normal image or audio import can win a coordinate after preview. Return only
// directories owned by this unpublished transaction to its private stage. The
// durable flag makes interruption during this reversal retryable.
fn withdraw_placements(journal: &Path, i: &Intent, stage: &Path) -> Outcome<()> {
    for o in &i.outputs {
        let rel = coordinate(o)?;
        let staged = beneath(stage, &rel)?;
        if staged.try_exists().map_err(message)? || taken_out(journal, i, stage, o)? {
            continue;
        }
        let dest = beneath(journal, &rel)?;
        let parent = dest.parent().ok_or("missing segment parent")?;
        let _lock = solstone_core_segment::output_attempt::SegmentMutation::acquire(
            &dest,
            LockOptions::default(),
        )
        .map_err(message)?;
        let transit = parent.join(format!(".takeout-{}-{}", i.id, o.segment));
        for path in [&dest, &transit] {
            if fs::read(path.join(MARK)).ok().as_deref() == Some(i.id.as_bytes()) {
                fs::rename(path, &staged).map_err(message)?;
                break;
            }
        }
    }
    finish_import_attempt(
        journal,
        &i.id,
        i.generation,
        &i.source,
        ImportTerminalInput::Failed(&[]),
    )
    .map_err(message)?;
    fs::remove_file(journal.join("imports").join(&i.id).join(INTENT)).map_err(message)?;
    fs::remove_dir_all(stage).map_err(message)?;
    Err(keep_plan::copy("stale"))
}

/// Whether an attempt has stopped short: interrupted, or ended as completed
/// with its files not published because a day's marker couldn't be written, say.
fn stopped_short(journal: &Path, id: &str, facts: &solstone_core_import::AttemptFacts) -> bool {
    match facts.state {
        solstone_core_import::AttemptState::Running => false,
        solstone_core_import::AttemptState::Unconfirmed => true,
        solstone_core_import::AttemptState::Completed => {
            solstone_core_import::project_import_result(journal, id).status
                != solstone_core_import::ProjectionStatus::Success
        }
    }
}

fn commit(journal: &Path, i: &mut Intent) -> Outcome<()> {
    let stage = payload(journal, i)?;
    let mut created = Vec::new();
    let mut index_only = Vec::new();
    let metadata = solstone_core_import::read_provenance(journal, &i.id)
        .map_err(message)?
        .ok_or("missing import")?;
    let mut facts = match solstone_core_import::read_attempt_facts(&metadata) {
        solstone_core_import::AttemptRead::Present(f)
            if f.generation == i.generation
                || (Some(f.generation) == i.predecessor && stopped_short(journal, &i.id, &f)) =>
        {
            f
        }
        _ => return Err(keep_plan::copy("stale")),
    };
    if i.needs_review {
        return withdraw_placements(journal, i, &stage);
    }
    if stopped_short(journal, &i.id, &facts) {
        if facts.generation == i.generation {
            i.predecessor = Some(facts.generation);
            i.generation = facts
                .generation
                .checked_add(1)
                .ok_or("generation overflow")?;
            put(
                &journal.join("imports").join(&i.id).join(INTENT),
                &serde_json::to_vec(i).map_err(message)?,
            )?;
        }
        facts = solstone_core_import::admit_running_attempt(
            journal,
            &i.id,
            super::now_ms(),
            Some(&i.source),
        )
        .map_err(message)?;
        if facts.generation != i.generation {
            return Err(keep_plan::copy("stale"));
        }
    }
    let generation = facts.generation;
    if facts.state == solstone_core_import::AttemptState::Running {
        solstone_core_import::resume_running_attempt(journal, &i.id).map_err(message)?;
    }
    for o in &i.outputs {
        let rel = coordinate(o)?;
        let dest = beneath(journal, &rel)?;
        let parent = dest.parent().ok_or("missing segment parent")?;
        // The rest of this import stays.
        if taken_out(journal, i, &stage, o)? {
            continue;
        }
        create_directory_with_mode(parent, 0o700).map_err(message)?;
        let mutation = solstone_core_segment::output_attempt::SegmentMutation::acquire(
            &dest,
            LockOptions::default(),
        )
        .map_err(message)?;
        let transit = parent.join(format!(".takeout-{}-{}", i.id, o.segment));
        let ours = fs::read(dest.join(MARK)).ok().as_deref() == Some(i.id.as_bytes());
        if dest.try_exists().map_err(message)? && !ours {
            if facts.state != solstone_core_import::AttemptState::Running {
                return Err(keep_plan::copy("stale"));
            }
            i.needs_review = true;
            put(
                &journal.join("imports").join(&i.id).join(INTENT),
                &serde_json::to_vec(i).map_err(message)?,
            )?;
            drop(mutation);
            return withdraw_placements(journal, i, &stage);
        }
        if !dest.try_exists().map_err(message)? {
            if !transit.try_exists().map_err(message)? {
                fs::rename(beneath(&stage, &rel)?, &transit).map_err(message)?;
            }
            solstone_core_journal_io::staged::publish_durable_directory(&transit, &dest)
                .map_err(message)?;
        }
        if fs::read(dest.join(MARK)).map_err(message)? != i.id.as_bytes() {
            return Err(keep_plan::copy("stale"));
        }
        for (index, f) in o.files.iter().enumerate() {
            let path = beneath(journal, &rel.join(f))?;
            if index > 0 {
                index_only.push(path);
                continue;
            }
            created.push(TextCreated {
                day: o.day.clone(),
                segment: o.segment.clone(),
                stream: o.stream.clone(),
                hints: save::named_stream_hints(o.stream.trim_start_matches("import.")),
                path,
            });
        }
    }
    let rel = Path::new("imports").join(&i.id);
    for name in &i.receipts {
        let receipt = rel.join(name);
        let source = beneath(&stage, &receipt)?;
        let dest = beneath(journal, &receipt)?;
        if source.try_exists().map_err(message)? {
            create_directory_with_mode(dest.parent().unwrap(), 0o700).map_err(message)?;
            fs::rename(source, dest).map_err(message)?;
        } else if !dest.is_file() {
            return Err("missing product receipt".into());
        }
    }
    if facts.state != solstone_core_import::AttemptState::Completed
        && crate::import_publication::finish_import_attempt_indexing(
            journal,
            &i.id,
            generation,
            &i.source,
            ImportTerminalInput::Success(&created),
            &index_only,
        )
        .map_err(message)?
            != ImportFinish::Applied
    {
        return Err(keep_plan::copy("stale"));
    }
    let complete = solstone_core_import::project_import_result(journal, &i.id);
    if complete.status != solstone_core_import::ProjectionStatus::Success {
        return Err(keep_plan::copy("pending"));
    }
    for stream in i.outputs.iter().map(|o| &o.stream).collect::<BTreeSet<_>>() {
        solstone_core_segment::record_unbound_source(
            journal,
            stream,
            stream.trim_start_matches("import."),
        )
        .map_err(message)?;
    }
    crate::audio::finalize_embedded_audio(journal, &i.audio).map_err(message)?;
    solstone_core_import::originals::discard_finished_upload(
        journal,
        &i.id,
        &i.media,
        generation,
        solstone_core_import::originals::always_discards(&i.source),
    )?;
    fs::remove_file(journal.join("imports").join(&i.id).join(INTENT)).map_err(message)?;
    fs::remove_dir_all(stage).map_err(message)?;
    Ok(())
}

#[cfg(test)]
#[path = "bulk_product_tests.rs"]
mod tests;
