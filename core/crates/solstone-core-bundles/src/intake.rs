// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What was handed over, looked at before anything is written down.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::list::{Locks, Source, is_about_contents, locks};
use crate::walk::{Identity, open};
use crate::workspace::Wait;

/// A source that can be listed.
#[derive(Debug)]
pub(crate) struct Intake {
    pub(crate) source: Source,
    /// The journal is inside the source, so it's left out.
    pub(crate) leaves_out_journal: bool,
    /// Parts of a numbered export that ought to be here and aren't.
    pub(crate) missing: Vec<String>,
    /// The names that can have such a number.
    pub(crate) names: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    NotThere,
    InsideJournal,
}

pub(crate) fn look(paths: &[PathBuf], journal: &Path) -> Result<Intake, Refused> {
    let there = |path: &PathBuf| fs::canonicalize(path).map_err(|_| Refused::NotThere);
    let journal = there(&journal.to_path_buf())?;
    let itself = Identity::of(&journal).map_err(|_| Refused::NotThere)?;
    let mut paths = paths.iter().map(there).collect::<Result<Vec<_>, _>>()?;
    // The same one twice is one.
    let mut seen = BTreeSet::new();
    paths.retain(|path| seen.insert(path.clone()));
    if paths.is_empty() {
        return Err(Refused::NotThere);
    }
    if paths.iter().any(|path| itself.holds(path)) {
        return Err(Refused::InsideJournal);
    }
    let mut folders = paths.iter().filter(|path| path.is_dir());
    let leaves_out_journal =
        folders.any(|folder| Identity::of(folder).is_ok_and(|folder| folder.holds(&journal)));
    let names = match &paths[..] {
        [folder] if folder.is_dir() => names_of_parts(folder),
        files => files.iter().filter_map(|file| name(file)).collect(),
    };
    let missing = missing(&names);
    if paths.iter().all(|path| part(path).is_some()) {
        paths.sort_by_cached_key(|path| part(path));
    }
    let source = match &paths[..] {
        [folder] if folder.is_dir() => Source::Folder(folder.clone()),
        _ => Source::Files(paths),
    };
    Ok(Intake {
        source,
        leaves_out_journal,
        missing,
        names,
    })
}

impl Source {
    /// What has to come before its list is begun, if something is locked. This
    /// opens every file that was handed over. A zip inside a folder comes along
    /// as it is.
    pub(crate) fn locked(&self) -> Option<Wait> {
        let Self::Files(paths) = self else {
            return None;
        };
        let (mut at, mut waits, mut names) = (Vec::new(), None, Vec::new());
        for (number, path) in paths.iter().enumerate().filter(|(_, path)| !path.is_dir()) {
            match locks(path).map(Locks::wait) {
                Ok(Some(wait)) => {
                    at.push(number);
                    waits = Some(wait);
                }
                // Nobody can tell whether this one is.
                Err(error) if is_zip(path) && !is_about_contents(&error) => {
                    names.push(name(path).unwrap_or_default());
                }
                Ok(None) | Err(_) => {}
            }
        }
        match paths.len() {
            _ if !names.is_empty() => Some(Wait::UnreadZips { names }),
            1 => waits,
            _ => waits.map(|_| Wait::LockedWithOthers { at }),
        }
    }
}

fn is_zip(path: &Path) -> bool {
    let ending = path.extension().and_then(OsStr::to_str);
    ending.is_some_and(|ending| ending.eq_ignore_ascii_case("zip"))
}

/// A piece of a Google export: `takeout-20261230T010203Z-001.zip`, or with the
/// export's own number, `takeout-20261230T010203Z-3-001.zip`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Part {
    export: String,
    number: u32,
    /// A browser that already has the name adds ` (1)`.
    copy: u32,
    digits: usize,
    extension: String,
}

impl Part {
    /// What its export is called, with the letters that the file has.
    fn own<'n>(&self, name: &'n str) -> &'n str {
        name.get(..self.export.len()).unwrap_or(name)
    }
}

fn name(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_str()?.to_owned())
}

fn part(path: &Path) -> Option<Part> {
    part_named(&name(path)?)
}

fn part_named(name: &str) -> Option<Part> {
    let (stem, extension) = [".zip", ".tgz", ".tar.gz"].iter().find_map(|extension| {
        let at = name.len().checked_sub(extension.len())?;
        let (stem, end) = (name.get(..at)?, name.get(at..)?);
        end.eq_ignore_ascii_case(extension).then_some((stem, end))
    })?;
    let (stem, copy) = match stem.strip_suffix(')').and_then(|s| s.rsplit_once(" (")) {
        Some((stem, copy)) => (stem, copy.parse().ok()?),
        None => (stem, 0),
    };
    let (export, number) = stem.rsplit_once('-')?;
    let mut fields = export.split('-');
    let date = fields
        .next()
        .filter(|field| field.eq_ignore_ascii_case("takeout"));
    let date = date.and_then(|_| fields.next())?.as_bytes();
    let is_date = date.len() == 16
        && (date[8], date[15]) == (b'T', b'Z')
        && [&date[..8], &date[9..15]]
            .concat()
            .iter()
            .all(u8::is_ascii_digit);
    let is_number = number.len() >= 3 && number.bytes().all(|digit| digit.is_ascii_digit());
    (is_date && is_number).then_some(())?;
    Some(Part {
        export: export.to_ascii_lowercase(),
        number: number.parse().ok()?,
        copy,
        digits: number.len(),
        extension: extension.to_owned(),
    })
}

/// The names in a folder, when it's only there to hold an export's parts.
fn names_of_parts(folder: &Path) -> Vec<String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            return Vec::new();
        };
        if part_named(&name).is_some() {
            names.push(name);
        } else if !name.starts_with('.') && !name.eq_ignore_ascii_case("desktop.ini") {
            return Vec::new();
        }
    }
    names
}

/// The exports these are parts of, and which ones.
pub(crate) fn have(names: &[String]) -> BTreeMap<String, Vec<u32>> {
    let mut exports: BTreeMap<String, (String, BTreeSet<u32>)> = BTreeMap::new();
    for name in names {
        if let Some(part) = part_named(name) {
            let first = || (part.own(name).to_owned(), BTreeSet::new());
            let export = exports.entry(part.export.clone());
            export.or_insert_with(first).1.insert(part.number);
        }
    }
    let all = exports.into_values();
    all.map(|(export, numbers)| (export, numbers.into_iter().collect()))
        .collect()
}

/// The most missing parts that are named. A number can say anything.
const NAMED: usize = 1000;

/// The parts missing between the ones that are here. Nothing says how many an
/// export has, so one that's missing at the end can't be known.
fn missing(names: &[String]) -> Vec<String> {
    let mut exports: BTreeMap<String, Vec<(Part, &String)>> = BTreeMap::new();
    for name in names {
        if let Some(part) = part_named(name) {
            exports
                .entry(part.export.clone())
                .or_default()
                .push((part, name));
        }
    }
    let mut missing = Vec::new();
    for mut parts in exports.into_values() {
        parts.sort();
        let mut next = 1;
        for (part, name) in &parts {
            for number in next..part.number {
                if missing.len() == NAMED {
                    return missing;
                }
                // Named the way the one after it is.
                let export = part.own(name);
                let (digits, extension) = (part.digits, &part.extension);
                missing.push(format!("{export}-{number:0digits$}{extension}"));
            }
            next = part.number.saturating_add(1);
        }
    }
    missing
}

/// The folders of a source that are a drive of their own: what was handed over,
/// and what's up to two folders down, as with one that holds every drive or
/// every user's drives.
///
/// This has to be remembered. Without its drive, a folder like that can still
/// be there, empty, and looks like one that has nothing in it.
pub(crate) fn drives(source: &Source) -> Vec<PathBuf> {
    let mut folders = given(source).to_vec();
    let mut above = 0..0;
    for _ in 0..2 {
        above = above.end..folders.len();
        for n in above.clone() {
            let inside = fs::read_dir(&folders[n]).into_iter().flatten().flatten();
            let inside = inside.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
            folders.extend(inside.map(|entry| entry.path()));
        }
    }
    folders.retain(|folder| is_drive(folder));
    folders
}

pub(crate) fn given(source: &Source) -> &[PathBuf] {
    match source {
        Source::Folder(folder) => std::slice::from_ref(folder),
        Source::Files(files) => files,
    }
}

/// Whether it's on another volume than the folder it's in.
#[cfg(unix)]
pub(crate) fn is_drive(folder: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let volume = |path| fs::metadata(path).map(|metadata| metadata.dev()).ok();
    let around = folder.parent().and_then(volume);
    around.is_some_and(|around| volume(folder).is_some_and(|own| own != around))
}

/// Whether another volume begins here. One with a letter of its own isn't in
/// any folder.
#[cfg(windows)]
pub(crate) fn is_drive(folder: &Path) -> bool {
    let volume = |path| solstone_core_journal_io::windows_volume_name(path).ok();
    let around = folder.parent().map(volume);
    volume(folder).is_some_and(|own| around != Some(Some(own)))
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn is_drive(_: &Path) -> bool {
    false
}

/// Everything that was handed over, as it was when a run began.
pub(crate) struct Whereabouts(Vec<Place>);

struct Place {
    path: PathBuf,
    #[cfg(unix)]
    volume: u64,
    /// What Windows calls it, and what it's called by itself. None on another
    /// computer.
    #[cfg(windows)]
    volume: Option<(String, u32)>,
    /// The disks it was on when the run began. Files can still open from
    /// memory once one is pulled out, and the system doesn't list it any more.
    /// Empty when that had happened before. None for a network drive, and
    /// others that have no disk to list.
    #[cfg(target_os = "linux")]
    disks: Option<std::collections::BTreeSet<String>>,
}

impl Whereabouts {
    /// Fails when something isn't there, or one of the `drives` is only a
    /// folder now.
    pub(crate) fn of(source: &Source, drives: &[PathBuf]) -> io::Result<Self> {
        let given = given(source);
        if given.is_empty() || !drives.iter().all(|folder| is_drive(folder)) {
            return Err(io::ErrorKind::NotFound.into());
        }
        let places = given.iter().chain(drives).cloned().map(Place::of);
        places.collect::<io::Result<_>>().map(Self)
    }

    /// A folder can outlive the drive it was on: the computer remembers it, or
    /// what's left is the empty one the drive was mounted over.
    pub(crate) fn still_there(&self) -> bool {
        self.0.iter().all(Place::still_there)
    }
}

/// The same for a save, which goes on with what is there.
pub(crate) struct Sources(Vec<(PathBuf, Option<Place>)>);

impl Sources {
    /// What `others` names isn't what was handed over.
    pub(crate) fn of(source: &Source, drives: &[PathBuf], others: &[PathBuf]) -> Self {
        let there = |path: &PathBuf| {
            let is_only_a_folder = drives.contains(path) && !is_drive(path);
            match is_only_a_folder || others.contains(path) {
                true => None,
                false => Place::of(path.clone()).ok(),
            }
        };
        let all = given(source).iter().chain(drives);
        Self(all.map(|path| (path.clone(), there(path))).collect())
    }

    /// What was handed over, or a drive in it, that isn't there. One that
    /// comes back during a run is for the next one.
    pub(crate) fn away(&self) -> Vec<PathBuf> {
        let away = self.0.iter().filter(|(_, place)| is_away(place));
        away.map(|(path, _)| path.clone()).collect()
    }

    /// What this file is in.
    pub(crate) fn around(&self, file: &Path) -> impl Iterator<Item = PathBuf> + use<'_> {
        let file = file.to_path_buf();
        let around = self
            .0
            .iter()
            .filter(move |(path, _)| file.starts_with(path));
        around.map(|(path, _)| path.clone())
    }

    /// The one that isn't there and this file is in.
    pub(crate) fn away_with(&self, file: &Path) -> Option<PathBuf> {
        let mut around = self.0.iter().filter(|(path, _)| file.starts_with(path));
        let away = around.find(|(_, place)| is_away(place));
        away.map(|(path, _)| path.clone())
    }
}

fn is_away(place: &Option<Place>) -> bool {
    !place.as_ref().is_some_and(Place::still_there)
}

impl Place {
    fn of(path: PathBuf) -> io::Result<Self> {
        let metadata = fs::metadata(&path)?;
        // Reading its names, or opening it, asks more of the drive than its
        // details do.
        let asked = if metadata.is_dir() {
            fs::read_dir(&path).map(drop)
        } else if metadata.is_file() {
            open(&path).map(drop)
        } else {
            Ok(())
        };
        match asked {
            Err(error) if !is_kept_from_us(&error) => return Err(error),
            _ => {}
        }
        #[cfg(unix)]
        let volume = std::os::unix::fs::MetadataExt::dev(&metadata);
        #[cfg(windows)]
        let volume = {
            use solstone_core_journal_io::{windows_volume, windows_volume_name};
            let name = windows_volume_name(&path).ok();
            name.zip(windows_volume(&path).ok().map(|volume| volume.serial))
        };
        Ok(Self {
            #[cfg(target_os = "linux")]
            disks: crate::disk::disks_under(&path),
            path,
            #[cfg(any(unix, windows))]
            volume,
        })
    }

    fn still_there(&self) -> bool {
        let Ok(now) = Self::of(self.path.clone()) else {
            return false;
        };
        #[cfg(any(unix, windows))]
        if now.volume != self.volume {
            return false;
        }
        #[cfg(target_os = "linux")]
        if let Some(disks) = &self.disks
            && (disks.is_empty() || now.disks != self.disks)
        {
            return false;
        }
        let _ = now;
        true
    }
}

/// It's there. It just can't be read, or not while another program has it open.
fn is_kept_from_us(error: &io::Error) -> bool {
    use io::ErrorKind::{ExecutableFileBusy, PermissionDenied, ResourceBusy, WouldBlock};
    // Windows: another program doesn't share it, or has part of it locked.
    let in_use = cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33));
    let kind = error.kind();
    in_use
        || matches!(
            kind,
            PermissionDenied | ResourceBusy | WouldBlock | ExecutableFileBusy
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gaps(names: &[&str]) -> Vec<String> {
        missing(
            &names
                .iter()
                .map(|&name| name.to_owned())
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn a_gap_in_an_export_is_named() {
        let part = |end: &str| format!("takeout-20261230T010203Z-{end}");
        let gaps = |ends: &[&str]| {
            let names: Vec<_> = ends.iter().map(|end| part(end)).collect();
            missing(&names)
        };
        assert!(gaps(&["001.zip", "002.zip", "003.zip"]).is_empty());
        assert!(gaps(&["003.zip", "001.zip", "002.zip"]).is_empty());
        assert_eq!(gaps(&["001.zip", "003.zip"]), [part("002.zip")]);
        let two = [part("001.zip"), part("004.tgz")];
        assert_eq!(gaps(&["005.tgz", "003.zip", "002.zip"]), two);
        // With the export's own number, and with more digits.
        assert_eq!(gaps(&["3-001.zip", "3-003.zip"]), [part("3-002.zip")]);
        assert_eq!(gaps(&["0002.zip"]), [part("0001.zip")]);
        // Some start at nothing.
        assert!(gaps(&["000.zip", "001.zip"]).is_empty());
        // The browser already had one by that name.
        assert!(gaps(&["001.zip", "002 (1).zip", "003.zip"]).is_empty());
        assert!(gaps(&["001.zip", "001 (1).zip", "002.zip"]).is_empty());
        assert_eq!(gaps(&["4294967295.zip"]).len(), NAMED);
        assert!(gaps(&["4294967296.zip"]).is_empty());
    }

    #[test]
    fn two_exports_arent_one() {
        let (one, other) = ("takeout-20261230T010203Z", "takeout-20250101T000000Z");
        let all = [
            format!("{one}-001.zip"),
            format!("{one}-002.zip"),
            format!("{other}-001.zip"),
            format!("{other}-003.zip"),
        ];
        assert_eq!(missing(&all), [format!("{other}-002.zip")]);
        let both = [(one.to_owned(), vec![1, 2]), (other.to_owned(), vec![1, 3])];
        assert_eq!(have(&all), both.into());
        let shouted = [all[0].clone(), all[1].to_uppercase()];
        assert_eq!(have(&shouted), [(one.to_owned(), vec![1, 2])].into());
    }

    #[test]
    fn other_names_have_no_number() {
        for name in [
            "photos-2019.zip",
            "photos-001.zip",
            "takeout-001.zip",
            "takeout-20261230T010203Z.zip",
            "takeout-20261230T010203Z-01.zip",
            "takeout-20261230T010203Z-00é.zip",
            "takeout-20261230T010203Z-001.rar",
            "takeout-2026123éT01020Z-001.zip",
            "-001.zip",
            ".zip",
            "é.zip",
            "",
        ] {
            assert_eq!(part_named(name), None, "{name}");
        }
        assert!(gaps(&["photos-2019.zip", "photos-2021.zip"]).is_empty());
    }

    #[test]
    fn a_folder_that_only_holds_an_export() {
        let folder = tempfile::tempdir().unwrap();
        let journal = tempfile::tempdir().unwrap();
        for number in [1, 3] {
            let name = format!("takeout-20261230T010203Z-00{number}.zip");
            fs::write(folder.path().join(name), "").unwrap();
        }
        fs::write(folder.path().join(".DS_Store"), "").unwrap();
        let look = || look(&[folder.path().to_path_buf()], journal.path()).unwrap();
        assert_eq!(look().missing, ["takeout-20261230T010203Z-002.zip"]);
        // An old drive can hold a few parts of anything.
        fs::write(folder.path().join("letter.txt"), "").unwrap();
        assert!(look().missing.is_empty());
    }

    #[test]
    fn the_journal_is_never_part_of_a_bundle() {
        let around = tempfile::tempdir().unwrap();
        let journal = around.path().join("journal");
        let (inside, beside) = (journal.join("chronicle"), around.path().join("photos"));
        for folder in [&inside, &beside] {
            fs::create_dir_all(folder).unwrap();
        }
        let look = |path: PathBuf| look(&[path], &journal);
        assert_eq!(look(journal.clone()).unwrap_err(), Refused::InsideJournal);
        assert_eq!(look(inside).unwrap_err(), Refused::InsideJournal);
        let through = beside.join("../journal/chronicle");
        assert_eq!(look(through).unwrap_err(), Refused::InsideJournal);
        let nowhere = around.path().join("nowhere");
        assert_eq!(look(nowhere).unwrap_err(), Refused::NotThere);
        assert!(!look(beside.clone()).unwrap().leaves_out_journal);
        let holds = around.path().to_path_buf();
        assert!(look(holds).unwrap().leaves_out_journal);
        #[cfg(unix)]
        {
            let link = beside.join("link");
            std::os::unix::fs::symlink(&journal, &link).unwrap();
            assert_eq!(look(link).unwrap_err(), Refused::InsideJournal);
        }
    }

    #[test]
    fn the_same_one_twice_is_one() {
        let (folder, journal) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let file = folder.path().join("a.txt");
        fs::write(&file, "a").unwrap();
        let again = folder
            .path()
            .join("../")
            .join(folder.path().file_name().unwrap());
        let twice = look(&[file.clone(), again.join("a.txt")], journal.path()).unwrap();
        let file = fs::canonicalize(file).unwrap();
        assert!(matches!(twice.source, Source::Files(files) if files == [file]));
        let twice = look(&[folder.path().to_path_buf(), again], journal.path()).unwrap();
        assert!(matches!(twice.source, Source::Folder(_)));
    }

    #[test]
    fn a_folder_that_went_isnt_there() {
        let folder = tempfile::tempdir().unwrap();
        let source = Source::Folder(folder.path().to_path_buf());
        let there = Whereabouts::of(&source, &[]).unwrap();
        assert!(there.still_there());
        folder.close().unwrap();
        assert!(!there.still_there());
        assert!(Whereabouts::of(&source, &[]).is_err());
        assert!(Whereabouts::of(&Source::Files(Vec::new()), &[]).is_err());
    }

    /// What's around it can be on a disk that never goes.
    #[test]
    fn each_one_handed_over_has_to_be_there() {
        let around = tempfile::tempdir().unwrap();
        let path = |name: &str| around.path().join(name);
        let all = [path("1"), path("2"), path("3.zip")];
        let there = || {
            for folder in &all[..2] {
                fs::create_dir_all(folder).unwrap();
            }
            fs::write(&all[2], "zip").unwrap();
        };
        there();
        let source = Source::Files(all.to_vec());
        let whereabouts = Whereabouts::of(&source, &[]).unwrap();
        assert!(whereabouts.still_there());
        for gone in &all {
            if gone.is_dir() {
                fs::remove_dir(gone).unwrap();
            } else {
                fs::remove_file(gone).unwrap();
            }
            assert!(!whereabouts.still_there(), "{gone:?}");
            assert!(Whereabouts::of(&source, &[]).is_err(), "{gone:?}");
            there();
        }
        // Another volume under the same name.
        #[cfg(unix)]
        for at in 0..3 {
            let mut other = Whereabouts::of(&source, &[]).unwrap();
            other.0[at].volume += 1;
            assert!(!other.still_there(), "{at}");
        }
        // The system doesn't list its disk any more.
        #[cfg(target_os = "linux")]
        for at in 0..3 {
            let mut other = Whereabouts::of(&source, &[]).unwrap();
            other.0[at].disks = Some(["pulled".to_owned()].into());
            assert!(!other.still_there(), "{at}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_drive_that_is_only_a_folder_now() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().to_path_buf();
        let source = Source::Folder(path.clone());
        assert!(drives(&source).is_empty());
        assert!(Whereabouts::of(&source, &[path]).is_err());
        // On every Unix this one is a volume of its own.
        let dev = PathBuf::from("/dev");
        let whole = Source::Folder(PathBuf::from("/"));
        assert!(drives(&whole).contains(&dev));
        // With something else as well.
        let both = Source::Files(vec![folder.path().to_path_buf(), PathBuf::from("/")]);
        assert!(drives(&both).contains(&dev));
        // One that's two folders down.
        #[cfg(target_os = "linux")]
        assert!(drives(&whole).contains(&PathBuf::from("/dev/pts")));
        let given = Source::Files(vec![dev]);
        let found = drives(&given);
        // It can have more of them inside.
        assert_eq!(found[0], Path::new("/dev"));
        assert!(Whereabouts::of(&given, &found).unwrap().still_there());
    }

    /// It's there, and that's all that's asked here.
    #[cfg(unix)]
    #[test]
    fn a_file_that_cant_be_read_is_there() {
        use std::os::unix::fs::PermissionsExt;
        let around = tempfile::tempdir().unwrap();
        let (file, folder) = (around.path().join("file"), around.path().join("folder"));
        fs::write(&file, "file").unwrap();
        fs::create_dir(&folder).unwrap();
        for path in [&file, &folder] {
            fs::set_permissions(path, fs::Permissions::from_mode(0o000)).unwrap();
        }
        let source = Source::Files(vec![file, folder.clone()]);
        let there = Whereabouts::of(&source, &[]).is_ok_and(|there| there.still_there());
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(there);
    }

    #[test]
    fn a_file_that_another_program_has_open_is_there() {
        for kind in [io::ErrorKind::ResourceBusy, io::ErrorKind::WouldBlock] {
            assert!(is_kept_from_us(&kind.into()));
        }
        assert!(!is_kept_from_us(&io::ErrorKind::NotFound.into()));
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let around = tempfile::tempdir().unwrap();
            let file = around.path().join("mail.mbox");
            fs::write(&file, "mail").unwrap();
            let mut alone = fs::OpenOptions::new();
            let _held = alone.read(true).share_mode(0).open(&file).unwrap();
            assert!(open(&file).is_err());
            let source = Source::Files(vec![file]);
            assert!(Whereabouts::of(&source, &[]).unwrap().still_there());
        }
    }
}
