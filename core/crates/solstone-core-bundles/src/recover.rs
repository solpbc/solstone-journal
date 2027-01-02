// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Gets everything back from a drive, with nothing but its folder and the
//! recovery key. The result is what unpacking it by hand gives.
//!
//! What's on the drive can have been made by anyone, so nothing is written
//! outside the target, through a link, or over another file.

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs::{self, File, FileTimes, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use age::secrecy::ExposeSecret;
use serde::Serialize;
use sha2::{Digest, Sha256};

#[cfg(windows)]
use crate::disk;
use crate::disk::{Disks, ThisComputer};
use crate::entry::What;
use crate::keys::Keys;
use crate::meter::{hex, sha256};
use crate::password;
use crate::piece::{Member, Moment, Reader, Type};
use crate::place::Drive;
use crate::saved::{Key, Piece, Print, print};
use crate::seal::{self, Secret};
use crate::walk;
use crate::workspace::{create_private, is_id};

/// The most names that are given of what isn't there.
const NAMED: usize = 1000;
/// The most names that are tried for a file whose own is taken.
const TRIES: u32 = 1000;

#[derive(Debug, thiserror::Error)]
pub enum RecoverError {
    /// There's no list of keys in this folder.
    #[error("nothing_to_recover")]
    Nothing,
    /// Or the start of every list is damaged. That looks the same.
    #[error("wrong_recovery_key")]
    WrongKey,
    /// It's the right key, and no list of keys is whole.
    #[error("keys_damaged")]
    KeysDamaged,
    /// The target has to be new or empty, and not on the drive's own folder.
    #[error("target_not_empty")]
    Target,
    #[error("stopped")]
    Stopped,
    #[error("recover_failed")]
    Failed(#[from] io::Error),
}

/// What came back.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Recovered {
    pub files: u64,
    pub bytes: u64,
    pub folders: u64,
    pub links: u64,
    /// Pieces that couldn't be opened, or not to their end.
    pub damaged_pieces: Vec<String>,
    /// How many files a list has that didn't come back, and their names.
    pub missing: u64,
    pub missing_names: Vec<String>,
    /// How many files, links and dates couldn't be written here.
    pub not_written: u64,
    /// Passwords of zips, for the ones who had them saved here.
    pub passwords: u64,
    /// Bundles whose own list isn't all there, so nobody knows what's missing.
    pub unlisted: Vec<String>,
}

/// Writes everything a drive has into an empty folder.
pub fn recover(
    from: &Path,
    to: &Path,
    recovery_key: &str,
    stop: &AtomicBool,
) -> Result<Recovered, RecoverError> {
    let from = fs::canonicalize(from)?;
    let drive = Drive::to_read(&from, &ThisComputer);
    let secret = Secret::new(recovery_key);
    let Some(keys) = drive.keys(&secret)? else {
        return Err(match drive.has_list_for(&secret)? {
            Some(true) => RecoverError::KeysDamaged,
            Some(false) => RecoverError::WrongKey,
            None if drive.pieces()?.is_empty() => RecoverError::Nothing,
            None => RecoverError::KeysDamaged,
        });
    };
    match fs::read_dir(to).map(|mut inside| inside.next().is_some()) {
        Ok(false) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => create_private(to)?,
        Ok(true) | Err(_) => return Err(RecoverError::Target),
    }
    let to = fs::canonicalize(to)?;
    if to.starts_with(drive.folder(&[])?) {
        return Err(RecoverError::Target);
    }
    let mut target = Target::new(to);
    for name in drive.pieces()? {
        let done = target.piece(&drive, &name, &keys, stop);
        if stop.load(Ordering::Relaxed) {
            return Err(RecoverError::Stopped);
        }
        match done {
            Ok(()) => {}
            Err(Wrong::Piece) => target.back.damaged_pieces.push(name),
            Err(Wrong::Target(error)) => return Err(error.into()),
        }
    }
    target.join_parts();
    target.compare()?;
    target.passwords(&drive, &secret)?;
    Ok(target.finish())
}

enum Wrong {
    /// It's this piece. The next one can be fine.
    Piece,
    /// Nothing more can be written.
    Target(io::Error),
}

/// A split file. Its parts can come in any order.
#[derive(Default)]
struct Split {
    path: Option<Vec<u8>>,
    own: Option<(Moment, u32)>,
    of: u64,
    /// Some of it couldn't be written here.
    failed: bool,
    /// Where each part starts, and how long it is.
    parts: BTreeMap<u64, u64>,
}

struct Target {
    to: PathBuf,
    /// The longest file that the disk takes, when it wouldn't say so itself.
    longest: Option<u64>,
    back: Recovered,
    /// The fingerprint of everything that was written, by its path in there.
    written: HashMap<Key, Vec<Print>>,
    splits: BTreeMap<(String, u64), Split>,
    /// The bundles that turned up.
    bundles: BTreeMap<String, ()>,
    /// Finished at the end, since writing into one changes its date.
    folders: Vec<(PathBuf, Moment, u32)>,
    /// Made at the end, so that nothing is written through one.
    links: Vec<(PathBuf, Vec<u8>)>,
}

impl Target {
    fn new(to: PathBuf) -> Self {
        Self {
            longest: ThisComputer.longest(&to),
            to,
            back: Recovered::default(),
            written: HashMap::new(),
            splits: BTreeMap::new(),
            bundles: BTreeMap::new(),
            folders: Vec::new(),
            links: Vec::new(),
        }
    }

    fn takes(&self, size: u64) -> bool {
        self.longest.is_none_or(|longest| size <= longest)
    }

    fn piece(
        &mut self,
        drive: &Drive<'_>,
        name: &str,
        keys: &Keys,
        stop: &AtomicBool,
    ) -> Result<(), Wrong> {
        let wrong = |_| Wrong::Piece;
        let path = drive.piece(name).map_err(wrong)?;
        let (file, _) = walk::open(&path).map_err(wrong)?;
        let sealed = BufReader::with_capacity(1 << 20, file);
        let keys = keys.all();
        let opened = seal::open_with(&keys, sealed).map_err(wrong)?;
        let mut tar = Reader::new(opened);
        while let Some(member) = tar.next().map_err(wrong)? {
            if stop.load(Ordering::Relaxed) {
                return Ok(());
            }
            self.member(&member, &mut tar)?;
        }
        Ok(())
    }

    fn member(&mut self, member: &Member, from: &mut impl Read) -> Result<(), Wrong> {
        let slash = member.path.iter().position(|byte| *byte == b'/');
        let (bundle, inside) = member.path.split_at(slash.ok_or(Wrong::Piece)?);
        let bundle = std::str::from_utf8(bundle).ok().filter(|id| is_id(id));
        let (bundle, inside) = (bundle.ok_or(Wrong::Piece)?, &inside[1..]);
        self.bundles.insert(bundle.to_owned(), ());
        if let Some(inside) = inside.strip_prefix(b"parts/") {
            return self.part(bundle, inside, member, from);
        }
        let path = self.path(&member.path);
        match member.is {
            // The same twice is from a save that was cut off while it replaced
            // a piece.
            Type::Folder if self.is_known(&member.path, print(None)) => {}
            Type::Link if self.is_known(&member.path, print(Some(&hex(&sha256(&member.link))))) => {
            }
            Type::Folder => {
                // Whatever is there already isn't taken for it.
                if fs::create_dir_all(&path).is_err() {
                    self.back.not_written += 1;
                    return Ok(());
                }
                self.back.folders += 1;
                self.folders.push((path, member.modified, member.mode));
            }
            Type::Link => {
                self.make_room(&path);
                self.links.push((path, member.link.clone()));
            }
            Type::File if !self.takes(member.size) => self.back.not_written += 1,
            Type::File => {
                self.make_room(&path);
                let key = Key::of(&member.path);
                let Some((path, mut file)) = self.create(&path)? else {
                    return Ok(());
                };
                let copied = copy(from, &mut file, member.size);
                let Ok(Some(sha256)) = copied else {
                    drop(file);
                    // Half of it would look like all of it.
                    let _ = fs::remove_file(&path);
                    self.back.not_written += u64::from(copied.is_ok());
                    return copied.map(drop);
                };
                let is = print(Some(&sha256));
                let known = self.written.entry(key).or_default();
                if known.contains(&is) {
                    // The same file twice, from a save that never got to the
                    // end of putting it somewhere else.
                    drop(file);
                    let _ = fs::remove_file(&path);
                    return Ok(());
                }
                known.push(is);
                self.back.not_written +=
                    u64::from(dress(&file, member.modified, member.mode).is_err());
                if !inside.starts_with(b"list/") {
                    self.back.files += 1;
                    self.back.bytes += member.size;
                }
            }
        }
        Ok(())
    }

    /// Whether this was there before. From now on it is.
    fn is_known(&mut self, path: &[u8], is: Print) -> bool {
        let known = self.written.entry(Key::of(path)).or_default();
        let again = known.contains(&is);
        known.push(is);
        again
    }

    /// `<number>/path`, or `<number>/<start>-of-<size>`.
    fn part(
        &mut self,
        bundle: &str,
        inside: &[u8],
        member: &Member,
        from: &mut impl Read,
    ) -> Result<(), Wrong> {
        let inside = std::str::from_utf8(inside).map_err(|_| Wrong::Piece)?;
        let (number, name) = inside.split_once('/').ok_or(Wrong::Piece)?;
        let number: u64 = number.parse().map_err(|_| Wrong::Piece)?;
        let split = (bundle.to_owned(), number);
        if name == "path" {
            let mut path = Vec::new();
            let most = member.size.min(1 << 16);
            from.take(most)
                .read_to_end(&mut path)
                .map_err(|_| Wrong::Piece)?;
            self.splits.entry(split).or_default().path = Some(path);
            return Ok(());
        }
        let numbers = name.split_once("-of-").and_then(|(start, of)| {
            let (start, of): (u64, u64) = (start.parse().ok()?, of.parse().ok()?);
            (start.checked_add(member.size)? <= of).then_some((start, of))
        });
        let (start, of) = numbers.ok_or(Wrong::Piece)?;
        let path = self.whole_of(bundle, number);
        self.make_room(&path);
        let mut options = private_options();
        // The first part makes the file, and only we did when it's there.
        options.create_new(!self.splits.get(&split).is_some_and(|split| split.of > 0));
        let file = match self.takes(of) {
            true => options.open(&path).and_then(|mut file| {
                file.seek(SeekFrom::Start(start))?;
                Ok(file)
            }),
            false => Err(io::ErrorKind::FileTooLarge.into()),
        };
        let copied = match file {
            Ok(mut file) => {
                self.splits.entry(split.clone()).or_default().of = of;
                copy(from, &mut file, member.size)?
            }
            Err(error) if is_final(&error) => return Err(Wrong::Target(error)),
            Err(_) => None,
        };
        let Some(sha256) = copied else {
            let split = self.splits.entry(split).or_default();
            self.back.not_written += u64::from(!split.failed);
            split.failed = true;
            return Ok(());
        };
        let known = self.written.entry(Key::of(&member.path)).or_default();
        known.push(print(Some(&sha256)));
        let split = self.splits.entry(split).or_default();
        split.own = Some((member.modified, member.mode));
        split.parts.insert(start, member.size);
        Ok(())
    }

    /// Where a split file is while its parts come.
    fn whole_of(&self, bundle: &str, number: u64) -> PathBuf {
        let parts = self.to.join(bundle).join("parts");
        parts.join(number.to_string())
    }

    /// Gives every split file that's all there its own name.
    fn join_parts(&mut self) {
        for ((bundle, number), split) in std::mem::take(&mut self.splits) {
            let mut to = 0;
            for (start, size) in &split.parts {
                if *start == to {
                    to += size;
                }
            }
            let path = split.path.filter(|_| to == split.of && split.of > 0);
            let (Some(path), Some((modified, mode))) = (path, split.own) else {
                // What there is of it stays in `parts`.
                continue;
            };
            let from = self.whole_of(&bundle, number);
            let path = self.path(&[bundle.as_bytes(), b"/", &path].concat());
            self.make_room(&path);
            let made = self.create(&path);
            let Ok(Some((path, file))) = made else {
                self.back.not_written += 1;
                continue;
            };
            drop(file);
            let own = fs::rename(&from, &path).and_then(|()| {
                let file = File::options().write(true).open(&path)?;
                dress(&file, modified, mode)
            });
            self.back.not_written += u64::from(own.is_err());
            self.back.files += 1;
            self.back.bytes += split.of;
        }
        let bundles: Vec<_> = self.bundles.keys().cloned().collect();
        for bundle in bundles {
            // It only goes when it's empty.
            let _ = fs::remove_dir(self.to.join(bundle).join("parts"));
        }
    }

    /// Looks up every file that the lists have.
    fn compare(&mut self) -> io::Result<()> {
        for bundle in self.bundles.keys() {
            let folder = self.to.join(bundle).join("list").join("1");
            let of_list = ["contents", "insides", "previews", "pieces"];
            let mut of_list = of_list.map(|name| parts(&folder, name));
            let is_there = |name: &&str| folder.join(name).is_file();
            let has_both = ["bundle.json", "batch.json"].iter().all(is_there);
            if !has_both || of_list.iter().any(|(_, whole)| !whole) {
                self.back.unlisted.push(bundle.clone());
            }
            let names = std::mem::take(&mut of_list[3].0);
            let mut list: Box<dyn Read> = Box::new(io::empty());
            for name in names {
                list = Box::new(list.chain(File::open(folder.join(name))?));
            }
            let mut list = BufReader::new(list);
            let mut line = Vec::new();
            while list.read_until(b'\n', &mut line)? > 0 {
                // One that was cut in two says nothing.
                let piece = serde_json::from_slice::<Piece>(&line);
                line.clear();
                for held in piece.map(|piece| piece.holds).unwrap_or_default() {
                    let path = match &held.part {
                        Some(part) => format!("{}/{}", part.folder(), part.name()).into(),
                        None => held.path(),
                    };
                    let key = Key::of(&[bundle.as_bytes(), b"/", &path].concat());
                    let is = print(held.sha256.as_ref());
                    let there = self.written.get(&key).is_some_and(|all| all.contains(&is));
                    if held.what == What::File && !there {
                        self.back.missing += 1;
                        if self.back.missing_names.len() < NAMED {
                            self.back
                                .missing_names
                                .push(format!("{bundle}/{}", held.path));
                        }
                    }
                }
            }
        }
        // Several parts of one file are one file.
        self.back.missing_names.dedup();
        Ok(())
    }

    /// Each goes next to what it opens.
    fn passwords(&mut self, drive: &Drive<'_>, secret: &Secret) -> io::Result<()> {
        let Ok(bundles) = drive.passwords() else {
            self.back.damaged_pieces.push("passwords".to_owned());
            return Ok(());
        };
        for bundle in bundles {
            let sealed = drive.password(&bundle).ok().flatten();
            let sealed = sealed.unwrap_or_default();
            let Some(password) = password::open(secret, &sealed) else {
                self.back.damaged_pieces.push(format!("passwords/{bundle}"));
                continue;
            };
            let path = self.to.join(&bundle).join("password.txt");
            self.make_room(&path);
            let made = self.create(&path).or_else(|wrong| match wrong {
                Wrong::Target(error) => Err(error),
                Wrong::Piece => Ok(None),
            });
            if let Some((_, mut file)) = made? {
                writeln!(file, "{}", password.text().expose_secret())?;
                self.back.passwords += 1;
            }
        }
        Ok(())
    }

    fn finish(mut self) -> Recovered {
        for (path, link) in std::mem::take(&mut self.links) {
            match make_link(&link, &path) {
                Ok(()) => self.back.links += 1,
                Err(_) => self.back.not_written += 1,
            }
        }
        // The deepest first, or the date of what's around it changes again.
        self.folders.sort_by(|(a, ..), (b, ..)| b.cmp(a));
        for (path, modified, mode) in &self.folders {
            let done = open_folder(path).and_then(|folder| dress(&folder, *modified, *mode));
            self.back.not_written += u64::from(cfg!(unix) && done.is_err());
        }
        self.back
    }

    /// Its own path, made safe for this computer.
    fn path(&self, path: &[u8]) -> PathBuf {
        let parts = path.split(|byte| *byte == b'/');
        let parts = parts.map(|part| safe(part, true));
        self.to.join(parts.collect::<PathBuf>())
    }

    fn make_room(&self, path: &Path) {
        // Creating what goes into it says if this didn't work.
        let _ = path.parent().map(fs::create_dir_all);
    }

    /// A new file with this name, or with a number after it when it's taken.
    fn create(&mut self, path: &Path) -> Result<Option<(PathBuf, File)>, Wrong> {
        for number in 1..TRIES {
            let mut path = path.to_path_buf();
            if number > 1 {
                let mut name = path.file_name().unwrap_or_default().to_owned();
                name.push(format!(" ({number})"));
                path.set_file_name(name);
            }
            match private_options().create_new(true).open(&path) {
                Ok(file) => return Ok(Some((path, file))),
                // Windows has another error when it's a folder.
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists || path.is_dir() => {}
                Err(error) if is_final(&error) => return Err(Wrong::Target(error)),
                Err(_) => break,
            }
        }
        self.back.not_written += 1;
        Ok(None)
    }
}

pub(crate) fn private_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

/// Whether trying the next file is any use.
fn is_final(error: &io::Error) -> bool {
    use io::ErrorKind::{QuotaExceeded, ReadOnlyFilesystem, StorageFull};
    matches!(
        error.kind(),
        StorageFull | QuotaExceeded | ReadOnlyFilesystem
    )
}

/// None when this one can't be written, and others can. A file can be longer
/// than its file system takes.
fn copy(from: &mut impl Read, to: &mut impl Write, size: u64) -> Result<Option<String>, Wrong> {
    let (mut sha256, mut left) = (Sha256::new(), size);
    let mut chunk = vec![0; (1 << 20).min(size as usize)];
    while left > 0 {
        let n = from.read(&mut chunk).map_err(|_| Wrong::Piece)?;
        if n == 0 {
            return Err(Wrong::Piece);
        }
        match to.write_all(&chunk[..n]) {
            Ok(()) => {}
            Err(error) if is_final(&error) => return Err(Wrong::Target(error)),
            Err(_) => return Ok(None),
        }
        sha256.update(&chunk[..n]);
        left -= n as u64;
    }
    Ok(Some(hex(&sha256.finalize())))
}

/// One part of a path. It can't be empty, lead up, or mean something else.
/// Without `any_name`, it's for a disk that only takes what Windows does.
pub(crate) fn safe(part: &[u8], any_name: bool) -> OsString {
    let part = match part {
        b"" | b"." => &b"_"[..],
        b".." => b"__",
        part => part,
    };
    if cfg!(windows) || !any_name {
        return for_windows(&String::from_utf8_lossy(part)).into();
    }
    #[cfg(all(unix, not(target_vendor = "apple")))]
    {
        let kept: Vec<u8> = part.iter().map(|byte| (*byte).max(1)).collect();
        std::os::unix::ffi::OsStringExt::from_vec(kept)
    }
    // A Mac only takes text.
    #[cfg(not(all(unix, not(target_vendor = "apple"))))]
    String::from_utf8_lossy(part).replace('\0', "_").into()
}

fn for_windows(part: &str) -> String {
    let kept = |c: char| {
        if c < ' ' || "<>:\"\\|?*".contains(c) {
            '_'
        } else {
            c
        }
    };
    let mut text: String = part.chars().map(kept).collect();
    if text.ends_with(['.', ' ']) {
        text.push('_');
    }
    // Whatever comes after the first dot, these are devices.
    let name = text
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_uppercase();
    let numbered = |start: &str| {
        let number = name.strip_prefix(start);
        number.is_some_and(|number| number.chars().count() == 1)
    };
    if matches!(&name[..], "CON" | "PRN" | "AUX" | "NUL") || numbered("COM") || numbered("LPT") {
        text.insert(0, '_');
    }
    text
}

/// Its own date and permissions.
pub(crate) fn dress(file: &File, modified: Moment, mode: u32) -> io::Result<()> {
    let (seconds, over) = modified;
    let from = Duration::from_secs(seconds.unsigned_abs());
    let at = match seconds < 0 {
        true => SystemTime::UNIX_EPOCH.checked_sub(from),
        false => SystemTime::UNIX_EPOCH.checked_add(from),
    };
    let at = at.and_then(|at| at.checked_add(Duration::from_nanos(over.into())));
    let at = at.ok_or(io::ErrorKind::InvalidInput)?;
    file.set_times(FileTimes::new().set_modified(at))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(mode & 0o777))?;
    }
    let _ = mode;
    Ok(())
}

pub(crate) fn open_folder(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use rustix::fs::OFlags;
        use std::os::unix::fs::OpenOptionsExt;
        let flags = OFlags::NOFOLLOW | OFlags::DIRECTORY;
        options.custom_flags(flags.bits().cast_signed());
    }
    // Whoever gives it a date has to say so when it's opened.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const LOOK_AND_DATE: u32 = 0x0080 | 0x0100;
        options.access_mode(LOOK_AND_DATE);
        options.custom_flags(disk::BACKUP_SEMANTICS | disk::OPEN_REPARSE_POINT);
    }
    options.open(path)
}

#[cfg(unix)]
pub(crate) fn make_link(to: &[u8], path: &Path) -> io::Result<()> {
    let to = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(to);
    std::os::unix::fs::symlink(to, path)
}

#[cfg(not(unix))]
pub(crate) fn make_link(_: &[u8], _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

/// The parts there are of something in a bundle's list, and whether that's all
/// of them.
fn parts(folder: &Path, name: &str) -> (Vec<String>, bool) {
    let there = fs::read_dir(folder).into_iter().flatten().flatten();
    let there = there.filter_map(|entry| entry.file_name().into_string().ok());
    let is_part = |part: &String| {
        let rest = part.strip_prefix(name);
        rest.is_some_and(|rest| rest.starts_with('-'))
    };
    let mut there: Vec<_> = there.filter(is_part).collect();
    there.sort_unstable();
    let all = there.first().and_then(|part| part.rsplit_once("-of-"));
    let all = all.and_then(|(_, all)| all.parse().ok());
    let whole = all == Some(there.len());
    (there, whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789abcdef0123456789abcdef";

    fn member(path: &str, is: Type, size: usize) -> Member {
        Member {
            path: [ID, "/", path].concat().into(),
            is,
            size: size as u64,
            mode: 0o644,
            modified: (1_000_000_000, 5),
            link: Vec::new(),
        }
    }

    fn put(target: &mut Target, path: &str, contents: &str) -> bool {
        let member = member(path, Type::File, contents.len());
        target.member(&member, &mut contents.as_bytes()).is_ok()
    }

    fn files(folder: &Path) -> Vec<(String, String)> {
        let (mut all, mut open) = (Vec::new(), vec![folder.to_path_buf()]);
        while let Some(at) = open.pop() {
            for entry in fs::read_dir(at).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    open.push(path);
                    continue;
                }
                let name = path.strip_prefix(folder).unwrap().to_str().unwrap();
                let contents = fs::read_to_string(&path).unwrap_or_default();
                all.push((name.replace('\\', "/"), contents));
            }
        }
        all.sort();
        all
    }

    /// Whoever made it had the key, and still doesn't get out of the folder.
    #[test]
    fn nothing_is_written_anywhere_else() {
        let around = tempfile::tempdir().unwrap();
        let to = around.path().join("to");
        fs::create_dir(&to).unwrap();
        fs::write(around.path().join("mine.txt"), "mine").unwrap();
        let mut target = Target::new(to.clone());
        for path in [
            "../../mine.txt",
            "files/../../../mine.txt",
            "/mine.txt",
            "files//a",
            "files/./b",
            "",
            "parts/1/path/../../../../mine.txt",
        ] {
            put(&mut target, path, "theirs");
        }
        for path in ["", "other/a", "../a", "0123/a"] {
            let mut member = member("", Type::File, 1);
            member.path = path.into();
            assert!(target.member(&member, &mut &b"a"[..]).is_err(), "{path}");
        }
        // A folder that turns into a link would lead everything after it away.
        let mut link = member("files/way", Type::Link, 0);
        link.link = around.path().to_str().unwrap().into();
        assert!(target.member(&link, &mut io::empty()).is_ok());
        assert!(put(&mut target, "files/way/mine.txt", "theirs"));
        target.join_parts();
        let back = target.finish();
        assert_eq!((back.links, back.not_written), (0, 1));
        assert_eq!(fs::read(around.path().join("mine.txt")).unwrap(), b"mine");
        let mut there = fs::read_dir(around.path()).unwrap().count();
        there += fs::read_dir(&to).unwrap().count();
        assert_eq!(there, 3);
    }

    #[test]
    fn two_files_with_one_name() {
        let to = tempfile::tempdir().unwrap();
        let mut target = Target::new(to.path().to_path_buf());
        for contents in ["one", "two", "one", "two"] {
            assert!(put(&mut target, "files/a.txt", contents));
        }
        target.join_parts();
        let back = target.finish();
        assert_eq!((back.files, back.not_written), (2, 0));
        let name = |name: &str| format!("{ID}/files/{name}");
        let wanted = [
            (name("a.txt"), "one".into()),
            (name("a.txt (2)"), "two".into()),
        ];
        assert_eq!(files(to.path()), wanted);
    }

    #[test]
    fn parts_in_any_order_and_parts_that_lie() {
        let to = tempfile::tempdir().unwrap();
        let mut target = Target::new(to.path().to_path_buf());
        for (path, contents, taken) in [
            ("parts/1/000000000000003-of-000000000000008", "def", true),
            ("parts/1/path", "files/whole.txt", true),
            ("parts/1/000000000000006-of-000000000000008", "gh", true),
            ("parts/1/path", "files/whole.txt", true),
            ("parts/1/000000000000000-of-000000000000008", "abc", true),
            // One of its parts is gone.
            ("parts/2/path", "files/gone.txt", true),
            ("parts/2/000000000000000-of-000000000000008", "abc", true),
            // Longer than it can be, or no part at all.
            ("parts/3/000000000000006-of-000000000000008", "ghi", false),
            (
                "parts/3/18446744073709551615-of-000000000000008",
                "g",
                false,
            ),
            ("parts/3/nothing", "g", false),
            ("parts/three/path", "g", false),
            ("parts/4", "g", false),
        ] {
            assert_eq!(put(&mut target, path, contents), taken, "{path}");
        }
        target.join_parts();
        let back = target.finish();
        assert_eq!((back.files, back.bytes), (1, 8));
        let name = |name: &str| format!("{ID}/{name}");
        let wanted = [
            (name("files/whole.txt"), "abcdefgh".into()),
            (name("parts/2"), "abc".into()),
        ];
        assert_eq!(files(to.path()), wanted);
        let whole = to.path().join(name("files/whole.txt"));
        let at = SystemTime::UNIX_EPOCH + Duration::new(1_000_000_000, 5);
        let date = fs::metadata(whole).unwrap().modified().unwrap();
        // Windows counts in steps of 100.
        assert!(at.duration_since(date).unwrap() < Duration::from_nanos(100));
    }

    #[test]
    fn half_a_file_isnt_left_as_if_it_were_one() {
        let to = tempfile::tempdir().unwrap();
        let mut target = Target::new(to.path().to_path_buf());
        let half = member("files/a.txt", Type::File, 10);
        assert!(target.member(&half, &mut &b"half"[..]).is_err());
        target.join_parts();
        assert_eq!(target.finish().files, 0);
        assert!(files(to.path()).is_empty());
    }

    /// As FAT does with a file over 4 GiB.
    #[test]
    fn a_file_that_cant_be_written_doesnt_stop_the_next() {
        struct Says(io::ErrorKind);
        impl Write for Says {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(self.0.into())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let copied = |kind| copy(&mut &b"a"[..], &mut Says(kind), 1);
        assert!(matches!(copied(io::ErrorKind::FileTooLarge), Ok(None)));
        let full = copied(io::ErrorKind::StorageFull);
        assert!(matches!(full, Err(Wrong::Target(_))));

        let to = tempfile::tempdir().unwrap();
        let mut target = Target::new(to.path().to_path_buf());
        // In its place there's something that can't be written into.
        fs::create_dir_all(to.path().join(ID).join("parts/1")).unwrap();
        for part in [
            "000000000000000-of-000000000000002",
            "000000000000001-of-000000000000002",
        ] {
            assert!(put(&mut target, &format!("parts/1/{part}"), "a"));
        }
        assert!(put(&mut target, "files/next.txt", "next"));
        target.join_parts();
        let back = target.finish();
        assert_eq!((back.files, back.not_written), (1, 1));
    }

    /// Some disks would only say that they're full, and the next one fits.
    #[test]
    fn a_file_that_is_too_long_here() {
        let to = tempfile::tempdir().unwrap();
        let mut target = Target::new(to.path().to_path_buf());
        target.longest = Some(3);
        assert!(put(&mut target, "files/long.txt", "long"));
        assert!(put(&mut target, "parts/1/path", "files/split.txt"));
        for part in [
            "000000000000000-of-000000000000004",
            "000000000000002-of-000000000000004",
        ] {
            assert!(put(&mut target, &format!("parts/1/{part}"), "ab"));
        }
        assert!(put(&mut target, "files/fits.txt", "abc"));
        target.join_parts();
        let there = |name: &str| to.path().join(ID).join(name).exists();
        assert!(there("files/fits.txt"));
        assert!(!there("files/long.txt") && !there("files/split.txt") && !there("parts"));
        let back = target.finish();
        assert_eq!((back.files, back.not_written), (1, 2));
    }

    #[test]
    fn names_that_mean_something_else_here() {
        for name in ["", ".", "..", "a\0b", "\0"] {
            let safe = safe(name.as_bytes(), true);
            let safe = safe.to_str().unwrap();
            assert!(
                !["", ".", ".."].contains(&safe) && !safe.contains('\0'),
                "{name:?}"
            );
        }
        assert_eq!(
            safe(b"a: \\ b.txt ", true).to_str().unwrap().len(),
            11 + usize::from(cfg!(windows))
        );
        if cfg!(windows) {
            for (name, wanted) in [
                ("con", "_con"),
                ("NUL.txt", "_NUL.txt"),
                ("com1.tar.gz", "_com1.tar.gz"),
                ("LPT\u{b9}", "_LPT\u{b9}"),
                ("com12", "com12"),
                ("a.", "a._"),
                ("a:b?", "a_b_"),
                ("console", "console"),
            ] {
                assert_eq!(safe(name.as_bytes(), true), wanted);
            }
        }
    }
}
