// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The volumes of a Windows computer, and the disks that they're on. None of
//! this needs an administrator.

use std::fs::{File, OpenOptions};
use std::io;
use std::mem::{offset_of, size_of};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{
    ERROR_MORE_DATA, ERROR_NO_MORE_FILES, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    BusType1394, BusTypeAta, BusTypeAtapi, BusTypeMmc, BusTypeNvme, BusTypeRAID, BusTypeSCM,
    BusTypeSas, BusTypeSata, BusTypeScsi, BusTypeSd, BusTypeUfs, BusTypeUsb,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_NAME_OPENED, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, FindFirstVolumeW, FindNextVolumeW, FindVolumeClose,
    GetFinalPathNameByHandleW, GetVolumeInformationW, GetVolumePathNamesForVolumeNameW,
    MOVEFILE_WRITE_THROUGH, MoveFileExW, STORAGE_BUS_TYPE, VOLUME_NAME_GUID,
};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SetErrorMode};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    DISK_EXTENT, IOCTL_STORAGE_GET_HOTPLUG_INFO, IOCTL_STORAGE_QUERY_PROPERTY,
    PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR, STORAGE_HOTPLUG_INFO, STORAGE_PROPERTY_QUERY,
    StorageDeviceProperty, VOLUME_DISK_EXTENTS,
};

/// `windows-sys` doesn't have this one.
const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x0056_0000;
/// `FILE_READ_ONLY_VOLUME`, and that's in a part that we don't need otherwise.
const READ_ONLY_VOLUME: u32 = 0x0008_0000;
/// The longest name of a volume, with its end.
const NAME: usize = 64;
/// The longest path, with its end.
const LONGEST: usize = 32_768;

/// How a disk is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsDiskKind {
    /// It can be unplugged.
    External,
    Internal,
    /// It's a real disk, and it can be either of these.
    Either,
    /// Something is in front of it, and it can share its disks with others. None
    /// of those can be unplugged.
    Behind,
    /// It's a file, a part of others, or on another computer.
    Virtual,
}

/// A disk of this computer, by the number that Windows gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowsDisk {
    pub number: u32,
    pub kind: WindowsDiskKind,
}

/// What a volume says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsVolume {
    /// What the owner calls it. Empty when they never named it.
    pub label: String,
    /// It's made with its file system. Two volumes can have the same.
    pub serial: u32,
    pub is_read_only: bool,
    /// As Windows writes it, like `NTFS` and `exFAT`.
    pub file_system: String,
}

fn with_end(text: &Path) -> Vec<u16> {
    text.as_os_str().encode_wide().chain([0]).collect()
}

fn up_to_end(text: &[u16]) -> String {
    let end = text.iter().position(|unit| *unit == 0);
    String::from_utf16_lossy(&text[..end.unwrap_or(text.len())])
}

/// Opens something only to ask about it, which everybody may.
fn ask_about(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .access_mode(0)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
}

/// The name of the volume that an existing path is really on, as this computer
/// gave it: `\\?\Volume{…}\`. No two volumes have the same. An error for a
/// folder that's on another computer.
pub fn windows_volume_name(path: &Path) -> io::Result<String> {
    let file = ask_about(path)?;
    let mut name = vec![0_u16; LONGEST];
    // SAFETY: `name` is writable for its length, and the handle stays open for the
    // synchronous call.
    #[allow(unsafe_code)]
    let length = unsafe {
        GetFinalPathNameByHandleW(
            file.as_raw_handle(),
            name.as_mut_ptr(),
            name.len() as u32,
            VOLUME_NAME_GUID | FILE_NAME_OPENED,
        )
    };
    if length == 0 {
        return Err(io::Error::last_os_error());
    }
    let name = up_to_end(&name);
    let end = name.find("}\\").ok_or(io::ErrorKind::Unsupported)?;
    Ok(name[..end + 2].to_owned())
}

/// What the volume that an existing path is on says about itself.
pub fn windows_volume(path: &Path) -> io::Result<WindowsVolume> {
    let name = with_end(Path::new(&windows_volume_name(path)?));
    let (mut label, mut serial, mut flags) = ([0_u16; 261], 0_u32, 0_u32);
    let mut file_system = [0_u16; 261];
    // SAFETY: `name` ends with a null, and the outputs are writable for the
    // lengths that are given. The one that's left may be null.
    #[allow(unsafe_code)]
    let answered = unsafe {
        GetVolumeInformationW(
            name.as_ptr(),
            label.as_mut_ptr(),
            label.len() as u32,
            &mut serial,
            null_mut(),
            &mut flags,
            file_system.as_mut_ptr(),
            file_system.len() as u32,
        )
    };
    if answered == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(WindowsVolume {
        label: up_to_end(&label),
        serial,
        is_read_only: flags & READ_ONLY_VOLUME != 0,
        file_system: up_to_end(&file_system),
    })
}

struct Volumes(HANDLE);

impl Drop for Volumes {
    fn drop(&mut self) {
        // SAFETY: it was opened by `FindFirstVolumeW`, and is closed only here.
        #[allow(unsafe_code)]
        unsafe {
            FindVolumeClose(self.0);
        }
    }
}

/// Everywhere that a volume of this computer can be seen: letters, and folders
/// that one is mounted on. A letter can have no disk in it.
pub fn windows_volume_paths() -> io::Result<Vec<PathBuf>> {
    let mut name = [0_u16; NAME];
    // SAFETY: `name` is writable for its length.
    #[allow(unsafe_code)]
    let first = unsafe { FindFirstVolumeW(name.as_mut_ptr(), NAME as u32) };
    if first == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let (volumes, mut paths) = (Volumes(first), Vec::new());
    loop {
        // One can go while it's asked about.
        paths.extend(paths_of(&name).unwrap_or_default());
        // SAFETY: the search is open, and `name` is writable for its length.
        #[allow(unsafe_code)]
        let another = unsafe { FindNextVolumeW(volumes.0, name.as_mut_ptr(), NAME as u32) };
        if another == 0 {
            let error = io::Error::last_os_error();
            return match error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                true => Ok(paths),
                false => Err(error),
            };
        }
    }
}

fn paths_of(name: &[u16; NAME]) -> io::Result<Vec<PathBuf>> {
    let (mut paths, mut length) = (vec![0_u16; 1024], 0_u32);
    loop {
        // SAFETY: `name` ends with a null, and `paths` is writable for its length.
        #[allow(unsafe_code)]
        let answered = unsafe {
            GetVolumePathNamesForVolumeNameW(
                name.as_ptr(),
                paths.as_mut_ptr(),
                paths.len() as u32,
                &mut length,
            )
        };
        if answered != 0 {
            break;
        }
        let error = io::Error::last_os_error();
        let more = length as usize > paths.len() && length as usize <= 1 << 20;
        if error.raw_os_error() != Some(ERROR_MORE_DATA as i32) || !more {
            return Err(error);
        }
        paths.resize(length as usize, 0);
    }
    let paths = paths.split(|unit| *unit == 0);
    let paths = paths.take_while(|path| !path.is_empty());
    Ok(paths
        .map(|path| std::ffi::OsString::from_wide(path).into())
        .collect())
}

/// Gives a file or a folder another name on the same volume, and never one that
/// something has already. The paths have to be whole ones.
pub fn windows_rename_new(from: &Path, to: &Path) -> io::Result<()> {
    let (from, to) = (with_end(from), with_end(to));
    // SAFETY: both end with a null, and nothing is kept of them.
    #[allow(unsafe_code)]
    let renamed = unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) };
    match renamed {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

/// The disks that an existing path is on. A volume can be on more than one.
pub fn windows_disks(path: &Path) -> io::Result<Vec<WindowsDisk>> {
    let name = windows_volume_name(path)?;
    // With the last one, this is the folder at its top, and not the volume.
    let volume = ask_about(Path::new(name.trim_end_matches('\\')))?;
    let mut parts =
        [0_u8; offset_of!(VOLUME_DISK_EXTENTS, Extents) + 32 * size_of::<DISK_EXTENT>()];
    let length = ask(
        &volume,
        IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
        &[],
        &mut parts,
    )?;
    let parts = &parts[..length];
    let count = number(parts, offset_of!(VOLUME_DISK_EXTENTS, NumberOfDiskExtents))?;
    let mut disks: Vec<WindowsDisk> = Vec::new();
    for n in 0..count as usize {
        let part = offset_of!(VOLUME_DISK_EXTENTS, Extents) + n * size_of::<DISK_EXTENT>();
        let number = number(parts, part + offset_of!(DISK_EXTENT, DiskNumber))?;
        if disks.iter().all(|disk| disk.number != number) {
            let kind = kind_of(number)?;
            disks.push(WindowsDisk { number, kind });
        }
    }
    Ok(disks)
}

fn kind_of(number_of_disk: u32) -> io::Result<WindowsDiskKind> {
    let disk = ask_about(Path::new(&format!(r"\\.\PhysicalDrive{number_of_disk}")))?;
    let mut asked = [0_u8; size_of::<STORAGE_PROPERTY_QUERY>()];
    for (at, what) in [
        (
            offset_of!(STORAGE_PROPERTY_QUERY, PropertyId),
            StorageDeviceProperty,
        ),
        (
            offset_of!(STORAGE_PROPERTY_QUERY, QueryType),
            PropertyStandardQuery,
        ),
    ] {
        asked[at..at + 4].copy_from_slice(&what.to_ne_bytes());
    }
    let mut about = [0_u8; 4096];
    let length = ask(&disk, IOCTL_STORAGE_QUERY_PROPERTY, &asked, &mut about)?;
    let about = &about[..length];
    let bus = number(about, offset_of!(STORAGE_DEVICE_DESCRIPTOR, BusType))?;
    let bus = STORAGE_BUS_TYPE::from_ne_bytes(bus.to_ne_bytes());
    let has_cards = about[offset_of!(STORAGE_DEVICE_DESCRIPTOR, RemovableMedia)] != 0;
    // Not every disk answers this.
    let mut plugs = [0_u8; size_of::<STORAGE_HOTPLUG_INFO>()];
    let said = ask(&disk, IOCTL_STORAGE_GET_HOTPLUG_INFO, &[], &mut plugs);
    let can_go = said.is_ok() && plugs[offset_of!(STORAGE_HOTPLUG_INFO, DeviceHotplug)] != 0;
    Ok(kind(bus, has_cards, can_go))
}

/// A Thunderbolt drive is on the same bus as one that's built in, and says that
/// it can go. But so do some that are built in.
#[allow(non_upper_case_globals)]
fn kind(bus: STORAGE_BUS_TYPE, has_cards: bool, can_go: bool) -> WindowsDiskKind {
    match bus {
        BusTypeUsb | BusType1394 => WindowsDiskKind::External,
        BusTypeSd | BusTypeMmc if has_cards => WindowsDiskKind::External,
        BusTypeAta | BusTypeNvme | BusTypeSas | BusTypeSata if can_go => WindowsDiskKind::Either,
        BusTypeAta | BusTypeAtapi | BusTypeMmc | BusTypeNvme | BusTypeSCM | BusTypeSas
        | BusTypeSata | BusTypeSd | BusTypeUfs => WindowsDiskKind::Internal,
        BusTypeRAID | BusTypeScsi => WindowsDiskKind::Behind,
        _ => WindowsDiskKind::Virtual,
    }
}

/// An empty slot for cards is an error then, and not a window that waits for
/// somebody to put one in. That's for this whole program.
pub fn windows_asks_nobody() {
    // SAFETY: it takes a number, and changes nothing but how errors are shown.
    #[allow(unsafe_code)]
    unsafe {
        SetErrorMode(SetErrorMode(SEM_FAILCRITICALERRORS) | SEM_FAILCRITICALERRORS);
    }
}

/// An error when the answer didn't get as far as this.
fn number(answer: &[u8], at: usize) -> io::Result<u32> {
    let bytes = answer
        .get(at..at + 4)
        .and_then(|bytes| bytes.try_into().ok());
    bytes
        .map(u32::from_ne_bytes)
        .ok_or_else(|| io::ErrorKind::InvalidData.into())
}

/// Asks a device something, and gives the length of the answer.
fn ask(device: &File, what: u32, with: &[u8], answer: &mut [u8]) -> io::Result<usize> {
    let mut length = 0_u32;
    // SAFETY: both buffers are live for their lengths for the synchronous call, and
    // what's in them is only read as bytes.
    #[allow(unsafe_code)]
    let answered = unsafe {
        DeviceIoControl(
            device.as_raw_handle(),
            what,
            with.as_ptr().cast(),
            with.len() as u32,
            answer.as_mut_ptr().cast(),
            answer.len() as u32,
            &mut length,
            null_mut(),
        )
    };
    match answered {
        0 => Err(io::Error::last_os_error()),
        _ => Ok((length as usize).min(answer.len())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_folder_is_on() {
        let temporary = tempfile::tempdir().unwrap();
        let nested = temporary.path().join("child");
        std::fs::create_dir(&nested).unwrap();
        let name = windows_volume_name(temporary.path()).unwrap();
        assert!(
            name.starts_with(r"\\?\Volume{") && name.ends_with("}\\"),
            "{name}"
        );
        assert_eq!(windows_volume_name(&nested).unwrap(), name);
        assert_eq!(
            windows_volume(&nested).unwrap(),
            windows_volume(temporary.path()).unwrap()
        );
        let disks = windows_disks(&nested).unwrap();
        assert!(!disks.is_empty());
        assert_eq!(disks, windows_disks(temporary.path()).unwrap());
        assert!(windows_volume_name(&temporary.path().join("none")).is_err());

        // It's one of those that can be seen.
        let paths = windows_volume_paths().unwrap();
        let same = |path: &PathBuf| windows_volume_name(path).is_ok_and(|other| other == name);
        assert!(paths.iter().any(same), "{paths:?}");
    }

    #[test]
    fn a_name_that_is_taken_stays_taken() {
        let temporary = tempfile::tempdir().unwrap();
        let at = |name: &str| temporary.path().canonicalize().unwrap().join(name);
        std::fs::write(at("one"), "one").unwrap();
        std::fs::write(at("two"), "two").unwrap();
        std::fs::create_dir(at("folder")).unwrap();
        for taken in ["two", "TWO", "folder"] {
            let error = windows_rename_new(&at("one"), &at(taken)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists, "{taken}");
        }
        assert_eq!(std::fs::read(at("two")).unwrap(), b"two");
        windows_rename_new(&at("one"), &at("three.")).unwrap();
        windows_rename_new(&at("folder"), &at("another")).unwrap();
        assert!(at("three.").is_file() && at("another").is_dir());
    }

    #[test]
    fn which_disks_can_be_unplugged() {
        use WindowsDiskKind::{Behind, Either, External, Internal, Virtual};
        for (bus, has_cards, can_go, wants) in [
            (BusTypeUsb, false, false, External),
            (BusTypeSd, true, false, External),
            // That's the disk of a small laptop.
            (BusTypeMmc, false, false, Internal),
            (BusTypeNvme, false, false, Internal),
            (BusTypeNvme, false, true, Either),
            // Many desktops say this of every disk that they have.
            (BusTypeSata, false, true, Either),
            (BusTypeSata, false, false, Internal),
            (BusTypeRAID, false, false, Behind),
            (BusTypeScsi, false, true, Behind),
            (
                windows_sys::Win32::Storage::FileSystem::BusTypeSpaces,
                false,
                false,
                Virtual,
            ),
            (
                windows_sys::Win32::Storage::FileSystem::BusTypeFileBackedVirtual,
                false,
                true,
                Virtual,
            ),
        ] {
            assert_eq!(kind(bus, has_cards, can_go), wants, "{bus}");
        }
    }
}
