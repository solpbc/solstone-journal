// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a drive says about itself, and what it really gave back.

use std::collections::BTreeMap;
#[cfg(not(windows))]
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use solstone_core_journal_io::atomic::sync_file;
use solstone_core_journal_io::{PathError, remove_contained_tree};
#[cfg(windows)]
use solstone_core_journal_io::{
    WindowsDisk, WindowsDiskKind, windows_disks, windows_volume, windows_volume_name,
    windows_volume_paths,
};

use crate::place::DriveKind;

/// What Windows wants to hear before it opens a folder.
#[cfg(windows)]
pub(crate) const BACKUP_SEMANTICS: u32 = 0x0200_0000;
/// Opens a link there, and not what it leads to.
#[cfg(windows)]
pub(crate) const OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// A path the way that Windows itself writes it when nothing is left out, as
/// in `\\?\C:\`. Only this way can a name end with a dot, or be longer than it
/// once could. Everything that's compared is written like this.
pub fn whole(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let mut parts = path.components();
        if let Some(Component::Prefix(prefix)) = parts.next() {
            let start = match prefix.kind() {
                Prefix::Disk(letter) => format!(r"\\?\{}:\", char::from(letter)),
                Prefix::UNC(computer, share) => {
                    let (computer, share) = (computer.to_string_lossy(), share.to_string_lossy());
                    format!(r"\\?\UNC\{computer}\{share}\")
                }
                _ => return path.to_path_buf(),
            };
            let mut all = PathBuf::from(start).into_os_string();
            let parts = parts.filter(|part| !matches!(part, Component::RootDir));
            for (n, part) in parts.enumerate() {
                if n > 0 {
                    all.push("\\");
                }
                all.push(part);
            }
            return all.into();
        }
    }
    path.to_path_buf()
}

/// The same path the way that people write it.
pub fn usual(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let mut parts = path.components();
        if let Some(Component::Prefix(prefix)) = parts.next() {
            let start = match prefix.kind() {
                Prefix::VerbatimDisk(letter) => format!("{}:", char::from(letter)),
                Prefix::VerbatimUNC(computer, share) => {
                    let (computer, share) = (computer.to_string_lossy(), share.to_string_lossy());
                    format!(r"\\{computer}\{share}")
                }
                _ => return path.to_path_buf(),
            };
            let mut all = std::ffi::OsString::from(start);
            all.push(parts.as_path());
            return all.into();
        }
    }
    path.to_path_buf()
}

/// What a read past the cache has to start at, and be a multiple of.
const BLOCK: usize = 4096;
const CHUNK: usize = 1 << 20;
/// What's asked of a drive at a time. A spinning one loses a turn between two
/// of these, so many small ones would take most of the time.
const LONG: usize = 8 << 20;

/// Since when something is being asked of a drive, for everything that is right
/// now.
static ASKED: Mutex<BTreeMap<u64, Instant>> = Mutex::new(BTreeMap::new());

/// Something is being asked of a drive for as long as there's one of these.
pub(crate) struct Asking(u64);

pub(crate) fn asking() -> Asking {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let this = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    asked.insert(this, Instant::now());
    Asking(this)
}

impl Drop for Asking {
    fn drop(&mut self) {
        let mut asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
        asked.remove(&self.0);
    }
}

/// For how long a drive hasn't answered this process. None when nothing is
/// being asked.
pub fn no_answer_for() -> Option<Duration> {
    let asked = ASKED.lock().unwrap_or_else(PoisonError::into_inner);
    asked.values().next().map(Instant::elapsed)
}

/// Reads a file from the drive itself. A computer keeps what it wrote in
/// memory, and would say yes to a drive that lost it.
pub(crate) struct PastCache {
    file: File,
    /// Longer than a chunk, so that one can start where it has to.
    buffer: Vec<u8>,
    start: usize,
    /// What's left of the last chunk.
    from: usize,
    to: usize,
    at: u64,
    length: u64,
}

impl PastCache {
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let _asking = asking();
        let file = open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let buffer = vec![0; LONG + BLOCK];
        let start = buffer.as_ptr().align_offset(BLOCK);
        if start > BLOCK {
            return Err(io::ErrorKind::Unsupported.into());
        }
        Ok(Self {
            file,
            buffer,
            start,
            from: 0,
            to: 0,
            at: 0,
            length: metadata.len(),
        })
    }

    pub(crate) fn len(&self) -> u64 {
        self.length
    }

    fn fill(&mut self) -> io::Result<()> {
        let _asking = asking();
        let longest = self.buffer.len() - BLOCK;
        let chunk = &mut self.buffer[self.start..self.start + longest];
        let n = read_at(&self.file, chunk, self.at)?;
        self.at += n as u64;
        (self.from, self.to) = (self.start, self.start + n);
        // Only the last read can end in the middle of a block.
        if !n.is_multiple_of(BLOCK) && self.at < self.length {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(())
    }
}

/// Something of a source, from its drive and not from memory. Not every file
/// system has a way to do that, and then it's read the ordinary way.
pub(crate) fn from_drive(path: &Path) -> io::Result<Box<dyn Read>> {
    let first = PastCache::open(path).and_then(|mut file| file.fill().map(|()| file));
    match first {
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
            ) =>
        {
            Ok(Box::new(crate::walk::open(path)?.0))
        }
        first => Ok(Box::new(first?)),
    }
}

impl Read for PastCache {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if self.from == self.to && self.at < self.length {
            self.fill()?;
        }
        let n = bytes.len().min(self.to - self.from);
        bytes[..n].copy_from_slice(&self.buffer[self.from..self.from + n]);
        self.from += n;
        Ok(n)
    }
}

#[cfg(target_os = "linux")]
fn open(path: &Path) -> io::Result<File> {
    use rustix::fs::{Advice, OFlags, fadvise};
    use std::os::unix::fs::OpenOptionsExt;
    let flags = OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::DIRECT;
    let mut options = OpenOptions::new();
    options.read(true).custom_flags(flags.bits().cast_signed());
    let file = options.open(path)?;
    // Some file systems read a small or a packed file the ordinary way all the
    // same. So what's in memory of it is let go of too.
    fadvise(&file, 0, None, Advice::DontNeed)?;
    Ok(file)
}

#[cfg(target_vendor = "apple")]
fn open(path: &Path) -> io::Result<File> {
    use rustix::fs::{OFlags, fcntl_nocache};
    use std::os::unix::fs::OpenOptionsExt;
    let flags = OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let mut options = OpenOptions::new();
    options.read(true).custom_flags(flags.bits().cast_signed());
    let file = options.open(path)?;
    // What some other program read of it since the drive was plugged in still
    // comes from memory. That was on the drive then, and what we write isn't
    // kept there.
    fcntl_nocache(&file, true)?;
    Ok(file)
}

#[cfg(windows)]
fn open(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const NO_BUFFERING: u32 = 0x2000_0000;
    let mut options = OpenOptions::new();
    let flags = NO_BUFFERING | OPEN_REPARSE_POINT;
    options.read(true).custom_flags(flags).open(path)
}

#[cfg(not(any(target_os = "linux", target_vendor = "apple", windows)))]
fn open(_: &Path) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(unix)]
fn read_at(file: &File, bytes: &mut [u8], at: u64) -> io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, bytes, at)
}

#[cfg(windows)]
fn read_at(file: &File, bytes: &mut [u8], at: u64) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(file, bytes, at)
}

/// Puts a file on a drive. When this is done, the drive says it has it.
pub(crate) fn write(path: &Path, contents: impl Read) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let coming = coming(path);
    // An older one can only be ours, and half done.
    remove(&coming)?;
    if let Err(error) = patiently(|| make(&coming)).and_then(|file| fill(file, contents)) {
        // On a full drive that's worth a lot.
        let _ = remove(&coming);
        return Err(error);
    }
    if let Err(error) = patiently(|| fs::rename(&coming, path)) {
        let _ = remove(&coming);
        return Err(error);
    }
    // FAT only writes a name down together with its file.
    #[cfg(windows)]
    patiently(|| OpenOptions::new().write(true).open(path)?.sync_all())?;
    sync_folder(folder)
}

/// On Windows, nothing can be renamed or removed while another program has it
/// open, and some look into every new file for a moment.
pub(crate) fn patiently<T>(does: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let is_in_use = |error: &io::Error| {
        const IN_USE: [i32; 2] = [32, 33];
        error.kind() == io::ErrorKind::PermissionDenied
            || error
                .raw_os_error()
                .is_some_and(|code| IN_USE.contains(&code))
    };
    while_it_is(is_in_use, does)
}

fn while_it_is<T>(
    _so: impl Fn(&io::Error) -> bool,
    mut does: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    #[cfg(windows)]
    for wait in [10, 50, 200, 500, 1000] {
        match does() {
            Err(error) if _so(&error) => std::thread::sleep(Duration::from_millis(wait)),
            done => return done,
        }
    }
    does()
}

/// Removes a folder when everything in it was removed already. Some of that can
/// still have its name then.
pub(crate) fn remove_folder(folder: &Path) -> io::Result<()> {
    let has_something = |error: &io::Error| error.kind() == io::ErrorKind::DirectoryNotEmpty;
    while_it_is(has_something, || patiently(|| fs::remove_dir(folder)))
}

/// Removes one of our own folders in what was taken out, and everything in it.
/// No link leads out of `around`.
#[expect(
    clippy::disallowed_methods,
    reason = "system-internal: our own folder, and Archive still has what's in it"
)]
pub(crate) fn remove_tree(around: &Path, folder: &Path) -> io::Result<()> {
    let has_something = |error: &io::Error| error.kind() == io::ErrorKind::DirectoryNotEmpty;
    let remove = || {
        remove_contained_tree(around, folder).map_err(|error| match error {
            PathError::Io { source, .. } => source,
            other => io::Error::other(other.to_string()),
        })
    };
    while_it_is(has_something, || patiently(remove))
}

/// The computer takes a lot in one go and the drive needs its time for it, and
/// nobody can stop while they wait for that. So it's never more than this.
const UNTIL_SAFE: usize = 16 << 20;

/// On some Windows drives, what was removed there keeps its name for as long as
/// another program has it open.
fn make(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

fn fill(mut file: File, mut contents: impl Read) -> io::Result<()> {
    let_anyone_read(&file, 0o644);
    // On a Mac, reading past the cache still finds what writing left in it.
    #[cfg(target_vendor = "apple")]
    rustix::fs::fcntl_nocache(&file, true)?;
    let mut chunk = vec![0; CHUNK];
    let mut waiting = 0;
    loop {
        let n = match contents.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let _asking = asking();
        file.write_all(&chunk[..n])?;
        waiting += n;
        if waiting >= UNTIL_SAFE {
            file.sync_data()?;
            waiting = 0;
        }
    }
    let _asking = asking();
    sync_file(&file)
}

/// Everything on a drive is sealed or meant to be seen, and whoever gets it
/// back can be another user, on another computer. What we make is private
/// unless it's said. Some file systems don't know any of this, and that's fine.
fn let_anyone_read(file: &File, mode: u32) {
    #[cfg(unix)]
    let _ = file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(mode));
    #[cfg(not(unix))]
    let _ = (file, mode);
}

/// The same for a folder that was just made, and never for what a link in its
/// place leads to.
pub(crate) fn let_anyone_in(folder: &Path) {
    #[cfg(unix)]
    {
        use rustix::fs::{Mode, OFlags, open};
        let only_it = OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        if let Ok(folder) = open(folder, only_it, Mode::empty()) {
            let_anyone_read(&File::from(folder), 0o755);
        }
    }
    #[cfg(not(unix))]
    let _ = folder;
}

/// The name a file has until all of it is there.
pub(crate) fn coming(path: &Path) -> PathBuf {
    path.with_extension("part")
}

/// Whether it was there. It's fine when it wasn't.
pub(crate) fn remove(path: &Path) -> io::Result<bool> {
    match patiently(|| fs::remove_file(path)) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Makes the names in a folder safe. Some file systems have no way to ask for
/// that, and then it's the reading back that tells.
#[cfg(unix)]
pub(crate) fn sync_folder(folder: &Path) -> io::Result<()> {
    sync_open(&File::open(folder)?)
}

#[cfg(unix)]
fn sync_open(folder: &File) -> io::Result<()> {
    match folder.sync_all() {
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
            ) =>
        {
            Ok(())
        }
        done => done,
    }
}

/// Makes everything on the drive safe that isn't yet.
pub(crate) fn flush(folder: &Path) -> io::Result<()> {
    let _asking = asking();
    #[cfg(target_os = "linux")]
    return flush_around(&File::open(folder)?);
    #[cfg(not(target_os = "linux"))]
    sync_folder(folder)
}

/// The same for the drive that an open folder is on. With FAT and exFAT, the
/// first of these gives the drive everything, and doesn't tell it to write it
/// down. Only the second does.
#[cfg(target_os = "linux")]
pub(crate) fn flush_around(folder: &File) -> io::Result<()> {
    let _asking = asking();
    rustix::fs::syncfs(folder)?;
    sync_open(folder)
}

/// On Windows a file takes along its name, and the folders that it's in. What
/// was only renamed or removed is another thing. NTFS writes that down by
/// itself, in the right order. FAT and exFAT don't, and there only the folder
/// at the top of a drive can be asked for it, for the whole drive.
#[cfg(windows)]
pub(crate) fn sync_folder(folder: &Path) -> io::Result<()> {
    let _asking = asking();
    let volume = match windows_volume(folder) {
        // Another computer's folder can't be asked. Each file there was.
        Err(_) if is_on_another_computer(folder) => return Ok(()),
        volume => volume?,
    };
    if volume.file_system.contains("FAT") {
        return open_to_sync(Path::new(&windows_volume_name(folder)?))?.sync_all();
    }
    match open_to_sync(folder).and_then(|folder| folder.sync_all()) {
        // Not everybody may ask for this, and it isn't needed.
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Ok(()),
        done => done,
    }
}

#[cfg(windows)]
fn is_on_another_computer(folder: &Path) -> bool {
    use std::path::{Component, Prefix};
    let Ok(folder) = fs::canonicalize(folder) else {
        return false;
    };
    let Some(Component::Prefix(on)) = folder.components().next() else {
        return false;
    };
    matches!(on.kind(), Prefix::VerbatimUNC(..) | Prefix::UNC(..))
}

/// Whether somebody may put something in a folder. Nothing is written for this.
#[cfg(windows)]
pub(crate) fn can_write(folder: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    const ADD_FILES_AND_FOLDERS: u32 = 2 | 4;
    let mut options = OpenOptions::new();
    options.access_mode(ADD_FILES_AND_FOLDERS);
    options.custom_flags(BACKUP_SEMANTICS);
    options.open(folder).is_ok()
}

#[cfg(windows)]
fn open_to_sync(folder: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    let mut options = OpenOptions::new();
    options.write(true).custom_flags(BACKUP_SEMANTICS);
    options.open(folder)
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn sync_folder(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Where systems mount parts of themselves.
const THEIRS: [&str; 10] = [
    "/boot", "/dev", "/efi", "/etc", "/nix", "/proc", "/snap", "/sys", "/usr", "/var",
];
/// What some of them have in there all the same.
const OURS: [&str; 2] = ["/var/home", "/var/mnt"];

/// The disks that are plugged in.
pub trait Disks {
    /// Whether somebody would call this volume a drive.
    fn is_drive(&self, volume: &Path) -> bool {
        let name = volume.file_name().and_then(|name| name.to_str());
        let is_hidden = name.is_some_and(|name| name.starts_with('.'));
        let is_in = |folders: &[&str]| folders.iter().any(|folder| volume.starts_with(folder));
        !is_hidden && (!is_in(&THEIRS) || is_in(&OURS))
    }

    /// Whether two folders share a disk. None when that can't be told.
    fn share(&self, one: &Path, other: &Path) -> Option<bool>;

    /// The bytes that still fit where this folder is.
    fn free(&self, folder: &Path) -> io::Result<u64>;

    /// All the bytes that the volume has.
    fn size(&self, folder: &Path) -> io::Result<u64> {
        solstone_core_journal_io::disk_space::total_disk_bytes(folder)
    }

    /// Whether it's plugged in or built in. None when that can't be told.
    fn kind(&self, _: &Path) -> Option<DriveKind> {
        None
    }

    /// The folders that drives are mounted on.
    fn volumes(&self) -> Vec<PathBuf>;

    /// What its owner calls a drive, when that isn't the name of the folder that
    /// it's mounted on.
    fn name(&self, _: &Path) -> Option<String> {
        None
    }

    /// The longest file that fits there, when a disk that gets a longer one only
    /// says that it's full.
    fn longest(&self, _: &Path) -> Option<u64> {
        None
    }

    /// The same, and everything else that's mounted, like a folder that's on
    /// some other computer.
    fn mounts(&self) -> Vec<PathBuf> {
        self.volumes()
    }

    /// What the volume that a folder is on calls itself, and no other one does.
    /// None when it says nothing.
    fn volume(&self, _: &Path) -> Option<String> {
        None
    }

    /// Takes the time a system needs to notice that a drive was pulled out.
    #[doc(hidden)]
    fn settle(&self) {}

    /// For tests: what's about to be done, or was. An error is the drive's own.
    #[doc(hidden)]
    fn step(&self, _: Step, _: &Path) -> io::Result<()> {
        Ok(())
    }
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Something of the source is read.
    Source,
    /// A piece's name is on record.
    Named,
    Write,
    Written,
    /// A piece is read from the drive.
    Read,
    /// A piece was read back, and that's on record.
    Confirmed,
    Remove,
    /// The journal gets the new list of keys.
    OwnKeys,
    /// The place's record says it has the batch.
    Recorded,
    /// The batch is in the journal.
    Moved,
    /// It's looked what's there, where things are taken out to.
    Look,
    /// Something is made, renamed or removed there.
    Make,
    /// What's there is about to be made safe.
    Sync,
    /// It is now.
    Synced,
    /// What came out goes on record.
    Noted,
}

/// The disks of this computer.
pub struct ThisComputer;

impl Disks for ThisComputer {
    fn settle(&self) {
        std::thread::sleep(std::time::Duration::from_secs(5));
    }

    #[cfg(not(windows))]
    fn share(&self, one: &Path, other: &Path) -> Option<bool> {
        in_common(&disks_under(one)?, &disks_under(other)?)
    }

    #[cfg(windows)]
    fn share(&self, one: &Path, other: &Path) -> Option<bool> {
        windows::share(&windows_disks(one).ok()?, &windows_disks(other).ok()?)
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        solstone_core_journal_io::disk_space::available_disk_bytes(folder)
    }

    #[cfg(target_os = "linux")]
    fn volumes(&self) -> Vec<PathBuf> {
        let mounts = fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        linux::volumes(&mounts)
    }

    #[cfg(target_os = "linux")]
    fn mounts(&self) -> Vec<PathBuf> {
        let mounts = fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
        linux::mounts(&mounts).map(|(over, _)| over).collect()
    }

    #[cfg(windows)]
    fn volumes(&self) -> Vec<PathBuf> {
        let volumes = windows_volume_paths().unwrap_or_default();
        volumes.iter().map(|volume| whole(volume)).collect()
    }

    #[cfg(windows)]
    fn name(&self, folder: &Path) -> Option<String> {
        windows::name(folder, &windows_volume(folder).ok()?.label)
    }

    #[cfg(windows)]
    fn kind(&self, folder: &Path) -> Option<DriveKind> {
        windows::kind(&windows_disks(folder).ok()?)
    }

    /// All of this is from the drive itself. What Windows calls it is another
    /// name in every port.
    #[cfg(windows)]
    fn volume(&self, folder: &Path) -> Option<String> {
        let volume = windows_volume(folder).ok()?;
        let size = self.size(folder).ok()?;
        let (kind, serial) = (volume.file_system, volume.serial);
        (serial != 0).then(|| format!("{kind} {serial:08x} {size}"))
    }

    #[cfg(windows)]
    fn longest(&self, folder: &Path) -> Option<u64> {
        let kind = windows_volume(folder).ok()?.file_system;
        matches!(&*kind, "FAT" | "FAT32").then_some(u32::MAX.into())
    }

    #[cfg(not(any(target_os = "linux", windows)))]
    fn volumes(&self) -> Vec<PathBuf> {
        let volumes = fs::read_dir("/Volumes").into_iter().flatten().flatten();
        volumes.map(|volume| volume.path()).collect()
    }

    #[cfg(target_os = "linux")]
    fn kind(&self, folder: &Path) -> Option<DriveKind> {
        linux::kind(&disks_under(folder)?)
    }

    #[cfg(target_os = "macos")]
    fn kind(&self, folder: &Path) -> Option<DriveKind> {
        let volume = about(&device_of(folder)?)?;
        match volume.get("Internal")?.as_boolean()? {
            true => Some(DriveKind::Internal),
            false => Some(DriveKind::External),
        }
    }

    #[cfg(target_os = "linux")]
    fn volume(&self, folder: &Path) -> Option<String> {
        let mounts = fs::read_to_string("/proc/self/mountinfo").ok()?;
        let on = linux::mounted(&mounts, &fs::canonicalize(folder).ok()?)?;
        let device = fs::canonicalize(on.from).ok()?;
        let mut names = fs::read_dir("/dev/disk/by-uuid").ok()?.flatten();
        let name = names.find(|name| fs::canonicalize(name.path()).is_ok_and(|to| to == device))?;
        // Different parts of it can be mounted, like `/` and `/home`.
        let part = on.part.trim_end_matches('/');
        Some(format!("{}{part}", name.file_name().to_string_lossy()))
    }

    #[cfg(target_os = "macos")]
    fn volume(&self, folder: &Path) -> Option<String> {
        let volume = about(&device_of(folder)?)?;
        Some(volume.get("VolumeUUID")?.as_string()?.to_owned())
    }
}

/// One that was pulled out doesn't say any more what it was on.
#[cfg(not(windows))]
fn in_common(one: &BTreeSet<String>, other: &BTreeSet<String>) -> Option<bool> {
    let known = !one.is_empty() && !other.is_empty();
    known.then(|| !one.is_disjoint(other))
}

/// The names of the whole disks that a folder is really on. None are left when
/// they were pulled out, and the folder can still be there after that.
#[cfg(target_os = "linux")]
pub(crate) fn disks_under(folder: &Path) -> Option<BTreeSet<String>> {
    linux::disks_under(folder, 0)
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// One disk can be made of others, and those of others again.
    const DEEPEST: usize = 8;

    pub(super) fn disks_under(folder: &Path, depth: usize) -> Option<BTreeSet<String>> {
        let volume = fs::metadata(folder).ok()?.dev();
        let (major, minor) = (rustix::fs::major(volume), rustix::fs::minor(volume));
        let listed = PathBuf::from(format!("/sys/dev/block/{major}:{minor}"));
        let mut disks = BTreeSet::new();
        if listed.exists() {
            whole(&listed, depth, &mut disks)?;
            return Some(disks);
        }
        let mut all = fs::read_dir("/sys/dev/block").ok()?;
        if major != 0 && all.next().is_some() {
            // It's a disk's number, and the others are listed.
            return Some(disks);
        }
        // btrfs gives a number of its own that no disk has.
        let mounts = fs::read_to_string("/proc/self/mountinfo").ok()?;
        let on = mounted(&mounts, &fs::canonicalize(folder).ok()?)?;
        if on.kind != "btrfs" {
            return None;
        }
        let device = match fs::canonicalize(&on.from) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                // In a container, `/dev` can be without any of the disks.
                let mut listed = fs::read_dir("/sys/block").ok()?.flatten();
                if listed.any(|disk| Path::new("/dev").join(disk.file_name()).exists()) {
                    return Some(disks);
                }
                on.from
            }
            device => device.ok()?,
        };
        let device = device.file_name()?;
        for volume in fs::read_dir("/sys/fs/btrfs").ok()?.flatten() {
            let devices = volume.path().join("devices");
            if devices.join(device).exists() {
                for device in fs::read_dir(devices).ok()? {
                    whole(&device.ok()?.path(), depth, &mut disks)?;
                }
                return Some(disks);
            }
        }
        None
    }

    /// Adds the whole disks that a device is on.
    pub(super) fn whole(device: &Path, depth: usize, disks: &mut BTreeSet<String>) -> Option<()> {
        if depth > DEEPEST {
            return None;
        }
        let device = match fs::canonicalize(device) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(()),
            device => device.ok()?,
        };
        if device.join("partition").exists() {
            return whole(device.parent()?, depth + 1, disks);
        }
        // An image that's a file on some other disk.
        if let Ok(image) = fs::read_to_string(device.join("loop/backing_file")) {
            let image = PathBuf::from(image.trim_end_matches('\n'));
            disks.extend(disks_under(image.parent()?, depth + 1)?);
            return Some(());
        }
        let mut under = fs::read_dir(device.join("slaves")).ok()?.peekable();
        if under.peek().is_none() {
            if device.join("dm").exists() {
                // What it was made of is gone.
                return Some(());
            }
            disks.insert(device.file_name()?.to_str()?.to_owned());
            return Some(());
        }
        for device in under {
            whole(&device.ok()?.path(), depth + 1, disks)?;
        }
        Some(())
    }

    /// It's plugged in when that's how any of its disks is connected.
    pub(super) fn kind(disks: &BTreeSet<String>) -> Option<DriveKind> {
        let mut kind = None;
        for disk in disks {
            let device = fs::canonicalize(Path::new("/sys/class/block").join(disk)).ok()?;
            let is_usb = |part: &std::ffi::OsStr| part.to_string_lossy().starts_with("usb");
            // A Thunderbolt drive is on the same bus as one that's built in,
            // and the system knows which ports lead out of the computer.
            let is_out = |at: &Path| {
                let says = fs::read_to_string(at.join("removable"));
                says.is_ok_and(|says| says.trim() == "removable")
            };
            if device.iter().any(is_usb) || device.ancestors().any(is_out) {
                return Some(DriveKind::External);
            }
            kind = Some(DriveKind::Internal);
        }
        kind
    }

    /// Where disks are mounted, and nothing that isn't a disk.
    pub(super) fn volumes(mounts: &str) -> Vec<PathBuf> {
        let disks = self::mounts(mounts).filter(|(_, from)| from.starts_with("/dev/"));
        disks.map(|(over, _)| over).collect()
    }

    /// Where everything is mounted, and what from.
    pub(super) fn mounts(mounts: &str) -> impl Iterator<Item = (PathBuf, &str)> {
        mounts.lines().filter_map(|line| {
            let (one, other) = line.split_once(" - ")?;
            let over = unescaped(one.split(' ').nth(4)?);
            Some((over.into(), other.split(' ').nth(1)?))
        })
    }

    /// What a path is on.
    #[derive(Debug, PartialEq)]
    pub(super) struct Mounted {
        /// The kind of file system.
        pub(super) kind: String,
        pub(super) from: PathBuf,
        /// The folder in there that's mounted. `/` is all of it.
        pub(super) part: String,
    }

    pub(super) fn mounted(mounts: &str, path: &Path) -> Option<Mounted> {
        let mut found: Option<(usize, Mounted)> = None;
        for line in mounts.lines() {
            let (one, other) = line.split_once(" - ")?;
            let mut one = one.split(' ').skip(3);
            let (part, over) = (unescaped(one.next()?), unescaped(one.next()?));
            let mut other = other.split(' ');
            let (kind, from) = (other.next()?.to_owned(), unescaped(other.next()?).into());
            let depth = Path::new(&over).components().count();
            // The last one over the same folder is the one that's seen.
            let nearer = found.as_ref().is_none_or(|(known, _)| depth >= *known);
            if nearer && path.starts_with(&over) {
                found = Some((depth, Mounted { kind, from, part }));
            }
        }
        found.map(|(_, on)| on)
    }

    /// Spaces and such are written as `\040` there.
    fn unescaped(text: &str) -> String {
        let mut parts = text.split('\\');
        let mut out = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let code = part
                .get(..3)
                .and_then(|code| u8::from_str_radix(code, 8).ok());
            match code {
                Some(code) if code.is_ascii() => {
                    out.push(char::from(code));
                    out.push_str(&part[3..]);
                }
                _ => {
                    out.push('\\');
                    out.push_str(part);
                }
            }
        }
        out
    }
}

#[cfg(target_os = "macos")]
fn device_of(folder: &Path) -> Option<String> {
    let volume = rustix::fs::statfs(folder).ok()?;
    let from: Vec<u8> = volume
        .f_mntfromname
        .iter()
        .map(|c| c.cast_unsigned())
        .collect();
    let from = std::ffi::CStr::from_bytes_until_nul(&from).ok()?;
    let device = from.to_str().ok()?.strip_prefix("/dev/")?;
    Some(device.to_owned())
}

/// `diskutil` knows what a volume is really on, and nothing else says it.
#[cfg(target_os = "macos")]
fn disks_under(folder: &Path) -> Option<BTreeSet<String>> {
    let device = device_of(folder)?;
    let volume = about(&device)?;
    let under = match volume.get("APFSPhysicalStores") {
        Some(stores) => stores
            .as_array()?
            .iter()
            .map(|store| store.as_dictionary()?.get("APFSPhysicalStore")?.as_string())
            .collect::<Option<Vec<_>>>()?,
        None => vec![device.as_str()],
    };
    let mut disks = BTreeSet::new();
    for device in under {
        let disk = about(device)?;
        let disk = disk.get("ParentWholeDisk")?.as_string()?.to_owned();
        if !is_its_own(&about(&disk)?)? {
            return None;
        }
        disks.insert(disk);
    }
    Some(disks).filter(|disks| !disks.is_empty())
}

/// An image can be a file on any disk, and one that others make up doesn't say
/// which. The disk that's built into a Mac with Apple's chip is neither
/// `Virtual` nor `Physical`, but `Unknown`. Then it counts when it's connected
/// like a real one.
#[cfg(target_os = "macos")]
fn is_its_own(whole: &plist::Dictionary) -> Option<bool> {
    /// The names in `IOStorageProtocolCharacteristics.h`, without `Virtual
    /// Interface`.
    const CONNECTED: [&str; 12] = [
        "ATA",
        "ATAPI",
        "Apple Fabric",
        "Fibre Channel Interface",
        "FireWire",
        "PCI",
        "PCI-Express",
        "SAS",
        "SATA",
        "SCSI Parallel Interface",
        "Secure Digital",
        "USB",
    ];
    let bus = whole.get("BusProtocol").and_then(|bus| bus.as_string());
    Some(match whole.get("VirtualOrPhysical")?.as_string()? {
        "Physical" => bus != Some("Disk Image"),
        "Unknown" => bus.is_some_and(|bus| CONNECTED.contains(&bus)),
        _ => false,
    })
}

#[cfg(target_os = "macos")]
fn about(device: &str) -> Option<plist::Dictionary> {
    let mut ask = std::process::Command::new("/usr/sbin/diskutil");
    let said = ask.args(["info", "-plist", device]).output().ok()?;
    let said = plist::Value::from_reader_xml(&said.stdout[..]).ok()?;
    said.into_dictionary()
}

#[cfg(windows)]
mod windows {
    use super::*;
    use WindowsDiskKind::{Behind, External, Internal, Virtual};
    use std::path::{Component, Prefix};

    /// It's plugged in when any of its disks is.
    pub(super) fn kind(disks: &[WindowsDisk]) -> Option<DriveKind> {
        if disks.iter().any(|disk| disk.kind == External) {
            return Some(DriveKind::External);
        }
        let is_built_in = |disk: &WindowsDisk| matches!(disk.kind, Internal | Behind);
        let all = !disks.is_empty() && disks.iter().all(is_built_in);
        all.then_some(DriveKind::Internal)
    }

    /// An image can be a file on any disk, and a pool can be on all of them. Two
    /// disks behind something can be parts of the same ones, and one can be a
    /// file on any that's built in.
    pub(super) fn share(one: &[WindowsDisk], other: &[WindowsDisk]) -> Option<bool> {
        if one.is_empty() || other.is_empty() {
            return None;
        }
        let is_in_both = |disk: &WindowsDisk| other.iter().any(|same| same.number == disk.number);
        if one.iter().any(is_in_both) {
            return Some(true);
        }
        let has = |kind| one.iter().chain(other).any(|disk| disk.kind == kind);
        let all_plugged_in = |disks: &[WindowsDisk]| disks.iter().all(|disk| disk.kind == External);
        let is_apart = all_plugged_in(one) || all_plugged_in(other) || !has(Behind);
        (is_apart && !has(Virtual)).then_some(false)
    }

    /// Without one of its own, it's the letter.
    pub(super) fn name(folder: &Path, label: &str) -> Option<String> {
        let mut parts = folder.components();
        let letter = match parts.next()? {
            Component::Prefix(prefix) => match prefix.kind() {
                Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => char::from(letter),
                _ => return None,
            },
            _ => return None,
        };
        // It's mounted on a folder, which has a name.
        if parts.any(|part| matches!(part, Component::Normal(_))) {
            return None;
        }
        Some(match label.trim() {
            "" => format!("{letter}:"),
            label => label.to_owned(),
        })
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn disks_under(_: &Path) -> Option<BTreeSet<String>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only what's built in and the image were read from a Mac so far.
    #[cfg(target_os = "macos")]
    #[test]
    fn only_disks_of_their_own_can_be_told_apart() {
        for (kind, bus, is_so) in [
            ("Unknown", "Apple Fabric", true),
            ("Virtual", "Disk Image", false),
            ("Physical", "USB", true),
            ("Physical", "", true),
            ("Physical", "Disk Image", false),
            ("Unknown", "USB", true),
            ("Unknown", "Disk Image", false),
            ("Unknown", "Virtual Interface", false),
            ("Unknown", "", false),
            ("Virtual", "USB", false),
        ] {
            let mut whole = plist::Dictionary::new();
            whole.insert("VirtualOrPhysical".into(), kind.into());
            if !bus.is_empty() {
                whole.insert("BusProtocol".into(), bus.into());
            }
            assert_eq!(is_its_own(&whole), Some(is_so), "{kind} {bus}");
        }
        assert_eq!(is_its_own(&plist::Dictionary::new()), None);
    }

    /// What there was stays, and nothing is left of what didn't get all the way.
    #[test]
    fn a_write_that_fails_leaves_nothing() {
        struct Failing;
        impl Read for Failing {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::StorageFull.into())
            }
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.age");
        write(&path, &b"old"[..]).unwrap();
        let failed = write(&path, (&b"new"[..]).chain(Failing));
        assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::StorageFull);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    /// Some programs look into every new file for a moment.
    #[cfg(windows)]
    #[test]
    fn a_file_that_somebody_has_open() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.age");
        let held = || {
            fs::write(&path, "old").unwrap();
            let mut options = OpenOptions::new();
            options.read(true).share_mode(0).open(&path).unwrap()
        };
        let file = held();
        let lets_go = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(file);
        });
        write(&path, &b"new"[..]).unwrap();
        lets_go.join().unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");

        // It gives up in the end, and then nothing has changed.
        let file = held();
        write(&path, &b"new"[..]).unwrap_err();
        remove(&path).unwrap_err();
        drop(file);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
        assert!(remove(&path).unwrap() && !path.exists());
    }

    /// Whoever picks it would have their only copy next to the original.
    #[cfg(windows)]
    #[test]
    fn the_systems_own_disk_isnt_called_external() {
        let system = std::env::var("SystemDrive").unwrap();
        let top = PathBuf::from(format!(r"{system}\"));
        assert_ne!(ThisComputer.kind(&top), Some(DriveKind::External));
        let windows = std::env::var_os("SystemRoot").unwrap();
        assert_eq!(ThisComputer.share(&top, Path::new(&windows)), Some(true));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_doesnt_open_what_it_leads_to() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let (one, other) = (folder.path().join("one"), folder.path().join("other"));
        for path in [&one, &other] {
            fs::create_dir(path).unwrap();
            fs::set_permissions(path, PermissionsExt::from_mode(0o700)).unwrap();
        }
        let link = folder.path().join("link");
        std::os::unix::fs::symlink(&other, &link).unwrap();
        let_anyone_in(&one);
        let_anyone_in(&link);
        let mode = |path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&one), mode(&other)), (0o755, 0o700));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_disk_that_was_pulled_out_is_none() {
        let system = tempfile::tempdir().unwrap();
        let device = |name: &str| {
            let device = system.path().join(name);
            fs::create_dir_all(device.join("slaves")).unwrap();
            device
        };
        let made_of = |device: &Path, name: &str| {
            let other = Path::new("../..").join(name);
            std::os::unix::fs::symlink(other, device.join("slaves").join(name)).unwrap();
        };
        let under = |device: &Path| {
            let mut disks = BTreeSet::new();
            let told = linux::whole(device, 0, &mut disks);
            told.map(|()| disks.into_iter().collect::<Vec<_>>())
        };
        let (stick, sealed) = (device("sdb"), device("dm-1"));
        fs::create_dir(sealed.join("dm")).unwrap();
        made_of(&sealed, "sdb");
        assert_eq!(under(&stick), Some(vec!["sdb".to_owned()]));
        assert_eq!(under(&sealed), Some(vec!["sdb".to_owned()]));
        // The system takes it off its list, and then what led to it.
        fs::remove_dir_all(&stick).unwrap();
        assert_eq!(under(&sealed), Some(vec![]));
        fs::remove_file(sealed.join("slaves/sdb")).unwrap();
        assert_eq!(under(&sealed), Some(vec![]));
    }

    /// What's wrong here is a drive that isn't one, and never the other way
    /// around.
    #[cfg(windows)]
    #[test]
    fn two_disks_of_a_windows_computer() {
        use WindowsDiskKind::{Behind, Either, External, Internal, Virtual};
        let disk = |(number, kind)| WindowsDisk { number, kind };
        for (one, other, wants) in [
            ((0, Internal), (0, Internal), Some(true)),
            ((0, Internal), (1, External), Some(false)),
            ((0, Internal), (1, Internal), Some(false)),
            ((0, Internal), (1, Either), Some(false)),
            // Two that a controller made of the same disks.
            ((0, Behind), (1, Behind), None),
            ((0, Internal), (1, Behind), None),
            ((0, Behind), (1, External), Some(false)),
            ((0, Internal), (1, Virtual), None),
            ((0, External), (1, Virtual), None),
        ] {
            let (one, other) = ([disk(one)], [disk(other)]);
            assert_eq!(windows::share(&one, &other), wants, "{one:?} {other:?}");
            assert_eq!(windows::share(&other, &one), wants, "{other:?} {one:?}");
        }
        assert_eq!(windows::share(&[], &[disk((0, Internal))]), None);

        let kind = |kinds: &[WindowsDiskKind]| {
            let disks = (0..).zip(kinds.iter().copied()).map(disk);
            windows::kind(&disks.collect::<Vec<_>>())
        };
        assert_eq!(kind(&[Internal, External]), Some(DriveKind::External));
        assert_eq!(kind(&[Internal, Behind]), Some(DriveKind::Internal));
        for not_known in [&[][..], &[Either], &[Virtual], &[Internal, Either]] {
            assert_eq!(kind(not_known), None, "{not_known:?}");
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn a_disk_that_isnt_known_says_nothing() {
        let disks = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        let (one, two, none) = (disks(&["sda"]), disks(&["sda", "sdb"]), disks(&[]));
        assert_eq!(in_common(&one, &two), Some(true));
        assert_eq!(in_common(&one, &disks(&["sdc"])), Some(false));
        assert_eq!(in_common(&one, &none), None);
        assert_eq!(in_common(&none, &one), None);
    }

    #[test]
    fn what_was_written_comes_back() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("piece.age");
        for length in [0, 1, 4095, 4096, 4097, CHUNK, LONG, LONG + 1, 3 * LONG - 7] {
            let contents: Vec<_> = (0..length).map(|n| (n % 251) as u8).collect();
            write(&path, &contents[..]).unwrap();
            let mut back = PastCache::open(&path).unwrap();
            assert_eq!(back.len(), length as u64);
            let mut all = Vec::new();
            back.read_to_end(&mut all).unwrap();
            assert!(all == contents, "{length}");
            let mut first = from_drive(&path).unwrap();
            assert_eq!(first.read(&mut [0]).unwrap(), length.min(1));
            fs::remove_file(&path).unwrap();
        }
    }

    #[test]
    fn what_a_half_written_one_leaves() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("piece.age");
        fs::write(coming(&path), "half").unwrap();
        write(&path, &b"whole"[..]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"whole");
        assert!(!coming(&path).exists());
        remove(&path).unwrap();
        remove(&path).unwrap();
        // A link in its place isn't written through.
        #[cfg(unix)]
        {
            let other = folder.path().join("other");
            fs::write(&other, "other").unwrap();
            std::os::unix::fs::symlink(&other, coming(&path)).unwrap();
            write(&path, &b"again"[..]).unwrap();
            assert_eq!(fs::read(&other).unwrap(), b"other");
            remove(&path).unwrap();
            std::os::unix::fs::symlink(&other, &path).unwrap();
            assert!(PastCache::open(&path).is_err());
        }
    }

    /// Only that it's the same for one folder. Which disks a computer has is
    /// tried by hand.
    #[test]
    fn a_folder_shares_a_disk_with_itself() {
        let here = tempfile::tempdir().unwrap();
        let share = ThisComputer.share(here.path(), here.path());
        assert_ne!(share, Some(false));
        #[cfg(target_os = "linux")]
        assert_eq!(ThisComputer.share(Path::new("/proc"), here.path()), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn what_a_path_is_mounted_from() {
        let mounts = "\
22 1 0:20 / / rw shared:1 - btrfs /dev/mapper/root rw,subvolid=5
30 22 0:20 /home /home rw - btrfs /dev/mapper/root rw
41 22 8:17 / /mnt/old\\040drive rw - exfat /dev/sdb1 rw
42 22 0:44 / /mnt/share rw - nfs4 server:/share rw
43 41 8:33 / /mnt/old\\040drive rw - ext4 /dev/sdc1 rw";
        let on = |path: &str| linux::mounted(mounts, Path::new(path)).unwrap();
        assert_eq!(on("/mnt/old drive/a").from, Path::new("/dev/sdc1"));
        assert_eq!(on("/mnt/old drive2").kind, "btrfs");
        assert_eq!(on("/mnt/share/a").kind, "nfs4");
        // Two parts of one disk.
        let (all, home) = (on("/etc"), on("/home/me"));
        assert_eq!(all.from, Path::new("/dev/mapper/root"));
        assert_eq!((home.from, home.kind), (all.from, all.kind));
        assert_eq!((&*all.part, &*home.part), ("/", "/home"));
        let drive = Path::new("/mnt/old drive");
        let volumes = linux::volumes(mounts);
        assert_eq!(volumes, [Path::new("/"), Path::new("/home"), drive, drive]);
    }
}
