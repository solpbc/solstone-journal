// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Finding something to bring in, and handing it over.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::State;
use axum::response::Response;
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_bundles::{Ask, Handed, Looked, Looks, new_id, opens, usual, whole};

use crate::Archive;
use crate::answer::{Answer, Asked, No, act, body, read};
use crate::bundles::{Page, Records, in_list, last, with_next};
use crate::owner::{OwnBundle, name};
use crate::setup::{DRIVE, Seen};

/// How long the names and sizes are gone through, and how long that can take
/// with a drive that has to spin up first.
const LOOK: Duration = Duration::from_secs(7);
pub(crate) const LOOK_MOST: Duration = Duration::from_secs(10);
const DOWNLOADS: &str = "Downloads";
/// One link after the other, as many as the system follows.
const MOST_LINKS: usize = 40;

#[derive(Debug, Deserialize)]
pub(crate) struct At {
    at: Option<String>,
    #[serde(default)]
    after: usize,
    limit: Option<usize>,
}

/// Something in a folder.
struct Found {
    name: String,
    /// Where its folder was asked for, and where that really is.
    path: PathBuf,
    real: PathBuf,
    is_folder: bool,
}

/// One folder, or where to start.
pub(crate) async fn browse(State(archive): State<Arc<Archive>>, Asked(at): Asked<At>) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let Some(folder) = at.at else {
            return Ok(archive.starts());
        };
        let folder = absolute(&folder)?;
        let page = Page::new(at.after, at.limit);
        let shown = text(&folder);
        let (asked, until) = (folder.clone(), Instant::now() + DRIVE);
        let volumes = archive.tools.disks.mounts();
        let found = archive.really(&folder, until).and_then(|(real, line)| {
            archive.of_drive(&line, left(until), move |_| {
                let (all, hidden) = names_in(&asked, &real, &volumes)?;
                let (all, next) = page.of(all);
                let all: Vec<_> = all.into_iter().map(entry).collect();
                Ok::<_, std::io::Error>((all, hidden, next))
            })
        });
        let mut out = json!({"at": shown});
        if let Some(up) = folder.parent() {
            out["up"] = json!(text(up));
        }
        let Some(found) = found else {
            out["quiet"] = true.into();
            return Ok(out);
        };
        let (entries, hidden, next) = found.map_err(|_| No::now("cannot_open"))?;
        out["entries"] = entries.into();
        out["hidden"] = hidden.into();
        Ok(with_next(out, next))
    })
    .await
}

fn text(path: &Path) -> Option<String> {
    usual(path).to_str().map(str::to_owned)
}

pub(crate) fn left(until: Instant) -> Duration {
    until.saturating_duration_since(Instant::now())
}

/// A path as it was typed or picked. One that isn't from the top means nothing
/// here.
pub(crate) fn absolute(said: &str) -> Answer<PathBuf> {
    let path = PathBuf::from(said);
    match path.is_absolute() && !said.contains('\0') {
        true => Ok(whole(&path)),
        false => Err(No::wrong()),
    }
}

/// Folders first, by name. Names that start with a dot are only counted. So are
/// links to another volume: following one would wait for that volume too, and
/// it can be picked by itself.
fn names_in(folder: &Path, real: &Path, volumes: &[PathBuf]) -> std::io::Result<(Vec<Found>, u64)> {
    let (mut all, mut hidden) = (Vec::new(), 0);
    let here = volume_of(volumes, real);
    for entry in fs::read_dir(real)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            hidden += 1;
            continue;
        }
        let (real, what) = (entry.path(), entry.file_type()?);
        if what.is_symlink() && !stays_on(&here, volumes, &real) {
            hidden += 1;
            continue;
        }
        // What a link leads to is what gets picked.
        let what = match what.is_symlink() {
            true => fs::metadata(&real).ok().map(|there| there.file_type()),
            false => Some(what),
        };
        // Neither is anything to bring in.
        let Some(what) = what.filter(|what| what.is_dir() || what.is_file()) else {
            continue;
        };
        let is_folder = what.is_dir();
        all.push(Found {
            name,
            path: folder.join(entry.file_name()),
            real,
            is_folder,
        });
    }
    all.sort_by_cached_key(|found| {
        (
            !found.is_folder,
            found.name.to_lowercase(),
            found.name.clone(),
        )
    });
    Ok((all, hidden))
}

/// What something is mounted on, going by its path.
fn volume_of(volumes: &[PathBuf], path: &Path) -> PathBuf {
    let around = volumes.iter().filter(|volume| path.starts_with(volume));
    let nearest = around.max_by_key(|volume| volume.components().count());
    let top = || path.ancestors().last().unwrap_or(path).to_path_buf();
    nearest.cloned().unwrap_or_else(top)
}

/// The way to something, link by link. It's known what the next step asks
/// before that's asked.
struct Way {
    at: PathBuf,
    left: Vec<OsString>,
    links: usize,
}

impl Way {
    fn to(path: &Path) -> Self {
        let (at, left) = (PathBuf::new(), Self::steps(path));
        Self { at, left, links: 0 }
    }

    /// The last one first.
    fn steps(path: &Path) -> Vec<OsString> {
        let steps = path.components().rev();
        steps.map(|step| step.as_os_str().to_owned()).collect()
    }

    fn next(&self) -> Option<PathBuf> {
        let (step, mut at) = (self.left.last()?, self.at.clone());
        match step.to_str() {
            Some("..") => drop(at.pop()),
            Some(".") => {}
            // The first step of a whole path takes the place of all before it.
            _ => at.push(step),
        }
        Some(at)
    }

    /// Goes on for as long as this lets it. Whether it got there.
    fn goes(&mut self, may: impl Fn(&Path) -> bool) -> bool {
        while let Some(next) = self.next() {
            if !may(&next) || self.links > MOST_LINKS {
                return false;
            }
            self.at = next;
            self.left.pop();
            if let Some(to) = leads_to(&self.at) {
                self.links += 1;
                self.at.pop();
                self.left.extend(Self::steps(&to));
            }
        }
        true
    }
}

fn leads_to(link: &Path) -> Option<PathBuf> {
    let to = fs::read_link(link).ok()?;
    // On Windows, a folder that a volume is mounted on is a link to its name.
    let is_mounted = cfg!(windows) && to.to_string_lossy().contains("Volume{");
    (!is_mounted).then(|| whole(&to))
}

/// Whether a link leads to something on this same volume. No other one is asked
/// about anything on the way but the ones that this one is mounted in.
fn stays_on(here: &Path, volumes: &[PathBuf], link: &Path) -> bool {
    let mut way = Way::to(link);
    way.goes(|next| here.starts_with(volume_of(volumes, next)))
        && volume_of(volumes, &way.at) == here
}

fn entry(found: Found) -> Value {
    let mut out = json!({
        "name": found.name, "what": if found.is_folder { "folder" } else { "file" },
    });
    // One that isn't text can't be asked for. The folder it's in can.
    if let Some(path) = text(&found.path) {
        out["path"] = path.into();
    }
    if !found.is_folder {
        if let Ok(there) = fs::metadata(&found.real) {
            out["size"] = there.len().into();
        }
        if opens(&found.name) {
            out["opens"] = true.into();
        }
    }
    out
}

impl Archive {
    /// What its owner calls a drive. None when nothing is there, as with the
    /// letter of a slot for cards.
    fn called(self: &Arc<Self>, drive: &Path) -> Option<String> {
        if cfg!(not(windows)) {
            return Some(last(drive));
        }
        let of = drive.to_path_buf();
        let told = self.of_drive(drive, DRIVE, move |workspace| {
            of.is_dir().then(|| workspace.name_of(&of))
        });
        told.unwrap_or_else(|| Some(last(drive)))
    }

    /// The drives, the owner's own folder and what was downloaded.
    fn starts(self: &Arc<Self>) -> Value {
        let named = |name: String, path: &Path, is: &str| json!({"name": name, "path": text(path), "what": "folder", "is": is});
        let start = |path: &Path, is: &str| named(last(path), path, is);
        let drives = self.workspace().drives();
        let drives = drives
            .iter()
            .filter_map(|drive| Some(named(in_list(&self.called(drive)?, drive), drive, "drive")));
        let mut all: Vec<_> = drives.collect();
        if let Some(home) = &self.tools.home {
            let home = whole(home);
            all.push(start(&home, "home"));
            let downloads = home.join(DOWNLOADS);
            let until = Instant::now() + DRIVE;
            let is_there = self
                .really(&downloads, until)
                .and_then(|(real, line)| self.of_drive(&line, left(until), move |_| real.is_dir()));
            if is_there == Some(true) {
                all.push(start(&downloads, "downloads"));
            }
        }
        json!({"entries": all, "hidden": 0})
    }

    /// What something is mounted on, going by its path. Whatever that is, one
    /// that doesn't answer holds up nothing else.
    pub(crate) fn volume_of(&self, path: &Path) -> PathBuf {
        volume_of(&self.tools.disks.mounts(), path)
    }

    /// Where something really is, and the volume that's on. Each volume on the
    /// way is asked in its own line. None when one of them says nothing.
    pub(crate) fn really(
        self: &Arc<Self>,
        path: &Path,
        until: Instant,
    ) -> Option<(PathBuf, PathBuf)> {
        let volumes = self.tools.disks.mounts();
        let mut way = Way::to(path);
        while let Some(next) = way.next() {
            if way.links > MOST_LINKS {
                // It leads nowhere, and whoever opens it is told so.
                return Some((path.to_path_buf(), volume_of(&volumes, path)));
            }
            let line = volume_of(&volumes, &next);
            let (here, volumes) = (line.clone(), volumes.clone());
            way = self.of_drive(&line, left(until), move |_| {
                way.goes(|next| volume_of(&volumes, next) == here);
                way
            })?;
        }
        let line = volume_of(&volumes, &way.at);
        Some((way.at, line))
    }

    /// What was picked, when that makes sense.
    pub(crate) fn picked(&self, source: &Source) -> Answer<Picked> {
        match (&source.drive, &source.paths) {
            (Some(drive), None) => {
                let drive = self.drive(drive)?;
                Ok(Picked {
                    paths: vec![drive.folder.clone()],
                    drive: Some(drive),
                })
            }
            (None, Some(paths)) if !paths.is_empty() => {
                let paths = paths.iter().map(|path| absolute(path));
                Ok(Picked {
                    paths: paths.collect::<Answer<_>>()?,
                    drive: None,
                })
            }
            _ => Err(No::wrong()),
        }
    }

    fn isnt_a_place(&self, paths: &[PathBuf]) -> Answer<()> {
        let workspace = self.workspace();
        for path in paths {
            if workspace.place_around(path)?.is_some() {
                return Err(No::now("a_place"));
            }
        }
        Ok(())
    }

    /// A look at it. None when the drive says nothing.
    pub(crate) fn look(self: &Arc<Self>, picked: Picked, most: Duration) -> Answer<Option<Looked>> {
        let Picked { paths, drive } = picked;
        let until = Instant::now() + LOOK_MOST;
        let (mut real, mut lines) = (Vec::new(), BTreeSet::new());
        for path in &paths {
            let Some((path, line)) = self.really(path, until) else {
                return Ok(None);
            };
            real.push(path);
            lines.insert(line);
        }
        self.isnt_a_place(&real)?;
        // In one line, so that a drive that hangs holds up only itself.
        let (Some(line), None) = (lines.pop_first(), lines.pop_first()) else {
            return Err(No::now("on_two_drives"));
        };
        let looked = self.of_drive(&line, left(until), {
            let volume = line.clone();
            move |workspace| match workspace.has_a_lost_place(&volume)? {
                true => Ok(None),
                false => workspace.look(&real, most).map(Some),
            }
        });
        let Some(looked) = looked.transpose()? else {
            return Ok(None);
        };
        let mut looked = looked.ok_or_else(|| No::now("a_place"))?;
        if let (Some(drive), [volume]) = (drive, looked.volumes.as_mut_slice()) {
            *volume = drive.still(volume.take())?;
        }
        Ok(Some(looked))
    }
}

/// The same, once it's known where that is.
pub(crate) struct Picked {
    paths: Vec<PathBuf>,
    drive: Option<Seen>,
}

/// What to bring in: a whole drive, or something on this computer.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct Source {
    drive: Option<String>,
    paths: Option<Vec<String>>,
}

pub(crate) async fn look(State(archive): State<Arc<Archive>>, bytes: Bytes) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let picked = archive.picked(&body(&bytes)?)?;
        let Some(looked) = archive.look(picked, LOOK)? else {
            return Ok(json!({"quiet": true}));
        };
        let records = Records::of(archive)?;
        let already = records.same_as(&looked.paths, &looked.volumes, looked.what, |_| true);
        let mut out = json!({
            "name": looked.name, "what": looked.what, "files": looked.files,
            "bytes": looked.bytes, "more": looked.more, "room": records.room(archive, looked.bytes),
        });
        if !looked.missing.is_empty() {
            out["missing"] = looked.missing.into();
        }
        if !looked.parts.is_empty() {
            let parts = looked.parts.into_iter();
            let parts = parts.map(|(name, have)| json!({"name": name, "have": have}));
            out["parts"] = parts.collect();
        }
        if let Some(already) = already {
            out["already"] = already.into();
        }
        Ok(out)
    })
    .await
}

impl Records {
    /// Whether that many bytes would fit where they'd go. They take a little
    /// more there, and it's only said for the owner to go by.
    fn room(&self, archive: &Archive, bytes: u64) -> Value {
        let Some(place) = self.places.first() else {
            return Value::Null;
        };
        let top = place.top.clone().filter(|_| place.there);
        let Some(top) = top else {
            return json!({"place": place.id, "there": false});
        };
        let (disks, on) = (Arc::clone(&archive.tools.disks), top.clone());
        let free = archive.lines.ask(&top, DRIVE, move || disks.free(&on).ok());
        match free.flatten() {
            Some(free) => {
                // What's on its way there takes its room first.
                let to_come: u64 = self.to_come(&place.id);
                let fits = bytes <= free.saturating_sub(to_come);
                json!({"place": place.id, "free": free, "fits": fits})
            }
            None => json!({"place": place.id}),
        }
    }

    /// The bytes that still go to a place for the bundles there are.
    fn to_come(&self, place: &str) -> u64 {
        let all = self.on_way.iter().filter_map(|bundle| {
            let (to, done) = match &bundle.saving {
                Some(saving) => (saving.place.as_str(), saving.done.bytes),
                None => (place, 0),
            };
            (to == place).then(|| bundle.counts.bytes.saturating_sub(done))
        });
        all.sum()
    }
}

#[derive(Debug, Deserialize)]
struct Take {
    #[serde(flatten)]
    source: Source,
    name: Option<String>,
    #[serde(default)]
    as_is: bool,
    #[serde(default)]
    again: bool,
    /// The ones that were only on a lost drive, or that are damaged.
    instead_of: Option<Instead>,
}

/// What's taken out of a lost drive is one folder with many of them in it.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Instead {
    One(String),
    Many(Vec<String>),
}

/// Takes it on. Asked twice, it's the same bundle.
pub(crate) async fn take_on(State(archive): State<Arc<Archive>>, bytes: Bytes) -> Response {
    act(archive, move |archive| {
        archive.is_on()?;
        let take: Take = body(&bytes)?;
        let own = take.name.as_deref().map(name).transpose()?;
        let picked = archive.picked(&take.source)?;
        // Only what it is, and not how much.
        let looked = archive.look(picked, Duration::ZERO)?;
        let looked = looked.ok_or_else(|| No::now("quiet"))?;
        let _writing = archive.writing();
        let records = Records::of(archive)?;
        let same = |is_one: &dyn Fn(&str) -> bool| {
            records.same_as(&looked.paths, &looked.volumes, looked.what, is_one)
        };
        let instead_of = match take.instead_of {
            Some(of) => {
                let all = match of {
                    Instead::One(lost) => vec![lost],
                    Instead::Many(all) => all,
                };
                match all.iter().find(|id| !records.is_to_come_again(id)) {
                    Some(other) if records.is_there(other) => return Err(No::now("not_lost")),
                    Some(other) => return Err(records.no_such(other)),
                    None => all,
                }
            }
            // From the same source, it's for those without anybody saying so.
            None => records.to_come_again_from(&looked.paths, &looked.volumes, looked.what),
        };
        let is_one = |id: &str| !take.again || records.is_only_read(id);
        if let Some(id) = same(&is_one) {
            archive.is_instead_of(&records, &id, instead_of)?;
            return Ok(json!({"id": id}));
        }
        let handed = Handed {
            id: new_id()?,
            paths: looked.paths,
            name: own,
            as_is: take.as_is,
            replaces: None,
            volumes: looked.volumes,
        };
        archive.hands(handed, looked.name, looked.what, instead_of)
    })
    .await
}

impl Archive {
    /// Writes down that it's to be a bundle. Whoever calls this is writing.
    pub(crate) fn hands(
        &self,
        handed: Handed,
        otherwise: String,
        from: Looks,
        instead_of: Vec<String>,
    ) -> Answer<Value> {
        let id = handed.id.clone();
        let own = OwnBundle {
            name: handed.name.clone(),
            looked: Some(otherwise),
            from: Some(from),
            asked: Some(Timestamp::now().to_string()),
            instead_of,
        };
        self.says(|owner| owner.bundles.insert(id.clone(), own))?;
        if let Err(no) = self.wants(&Ask::TakeOn(handed)) {
            // Nothing will come of it, so nothing is known of it either.
            let _ = self.says(|owner| owner.bundles.remove(&id));
            return Err(no);
        }
        Ok(json!({"id": id}))
    }

    /// The same for one that's there already.
    fn is_instead_of(&self, records: &Records, id: &str, lost: Vec<String>) -> Answer<()> {
        let own = records.owner.bundles.get(id);
        let known = own.map_or(&[][..], |own| &own.instead_of);
        let more: Vec<_> = lost.into_iter().filter(|id| !known.contains(id)).collect();
        if more.is_empty() {
            return Ok(());
        }
        self.says(|owner| {
            let own = owner.bundles.entry(id.to_owned()).or_default();
            own.instead_of.extend(more);
        })
    }
}

/// The last part of a name, for a file in a folder.
pub(crate) fn file_name(path: &str) -> &str {
    let name = Path::new(path).file_name().and_then(OsStr::to_str);
    name.unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_in_a_folder() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        fs::create_dir(at("b")).unwrap();
        fs::create_dir(at("A")).unwrap();
        fs::write(at("c.txt"), "c").unwrap();
        fs::write(at("a.ZIP"), "a").unwrap();
        fs::write(at(".hidden"), "h").unwrap();
        let (all, hidden) = names_in(folder.path(), folder.path(), &[]).unwrap();
        let names: Vec<_> = all.iter().map(|found| found.name.as_str()).collect();
        assert_eq!(names, ["A", "b", "a.ZIP", "c.txt"]);
        assert_eq!(hidden, 1);
        let shown: Vec<_> = all.into_iter().map(entry).collect();
        assert_eq!(shown[0]["what"], "folder");
        assert_eq!(shown[2]["opens"], true);
        assert_eq!(shown[3]["size"], 1);
        assert!(shown[3].get("opens").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_what_it_leads_to() {
        // A Mac's own folder for them is behind a link.
        let within = std::env::temp_dir().canonicalize().unwrap();
        let folder = tempfile::tempdir_in(within).unwrap();
        let folder = folder.path();
        let at = |name: &str| folder.join(name);
        fs::create_dir(at("there")).unwrap();
        std::os::unix::fs::symlink(at("there"), at("a link")).unwrap();
        let link = |to: &Path, name: &str| std::os::unix::fs::symlink(to, at(name)).unwrap();
        link(&at("nowhere"), "broken");
        let (all, hidden) = names_in(folder, folder, &[]).unwrap();
        let all: Vec<_> = all
            .iter()
            .map(|found| (found.name.as_str(), found.is_folder))
            .collect();
        assert_eq!(all, [("a link", true), ("there", true)]);
        assert_eq!(hidden, 0);
        // What they lead to isn't even looked at when it's somewhere else,
        // whichever way they lead there.
        fs::remove_file(at("broken")).unwrap();
        fs::create_dir(at("there/drive")).unwrap();
        link(&at("there/drive"), "drive");
        link(Path::new("there/../there/drive"), "around");
        link(&at("drive"), "by another");
        link(&at("around/more"), "in it");
        link(&at("itself"), "itself");
        let volumes = [at("there/drive")];
        let (all, hidden) = names_in(folder, folder, &volumes).unwrap();
        assert_eq!((all.len(), hidden), (2, 5));
    }

    #[test]
    fn only_a_whole_path_is_one() {
        assert!(absolute("Downloads").is_err());
        assert!(absolute("").is_err());
        assert!(absolute("/a\0b").is_err());
        #[cfg(unix)]
        assert!(absolute("/home/sam").is_ok());
    }

    /// However it's typed, it's compared and shown in one way.
    #[cfg(windows)]
    #[test]
    fn a_path_on_windows() {
        for (said, is, shown) in [
            (r"E:\", r"\\?\E:\", r"E:\"),
            (r"E:\a/b", r"\\?\E:\a\b", r"E:\a\b"),
            (r"\\?\E:\a.", r"\\?\E:\a.", r"E:\a."),
            (r"\\home\all\a", r"\\?\UNC\home\all\a", r"\\home\all\a"),
        ] {
            let path = absolute(said).unwrap();
            assert_eq!(path.as_os_str(), is);
            assert_eq!(text(&path).unwrap(), shown);
        }
        assert!(absolute("E:a").is_err());
        assert!(absolute(r"\a").is_err());
        let volumes = [whole(Path::new(r"E:\")), whole(Path::new(r"E:\in\it"))];
        for (path, on) in [
            (r"E:\a", r"\\?\E:\"),
            (r"E:\in\it\a", r"\\?\E:\in\it\"),
            (r"Z:\a", r"\\?\Z:\"),
        ] {
            assert_eq!(volume_of(&volumes, &whole(Path::new(path))), Path::new(on));
        }
    }
}
