// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};

/// One line of a bundle's list.
///
/// A container's own line comes after the lines of what's inside it, because
/// only then is it known how that went. Its `id` is lower than theirs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64,
    /// The container this is in. None at the top of the bundle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u64>,
    /// Where it is inside its container, as text, with `/` between the parts.
    /// It's reported as written and may hold anything, `..` included.
    pub path: String,
    /// The original name's bytes in hex, when they aren't UTF-8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_path: Option<String>,
    pub what: What,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// The space it takes in its container.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stored: Option<u64>,
    /// RFC 3339. Without an offset when the format doesn't record a time zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Its first byte's position in its container, when it's stored there uncompressed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened: Option<Opened>,
    /// The same container was already listed under this id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub same_as: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
    /// Something inside wasn't opened for want of room, depth, memory or
    /// budget, or couldn't be read. The same container met again is worth
    /// opening again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cut: bool,
    /// Its bytes can only be read again with the password of the zip it's in.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub behind_password: bool,
}

impl Entry {
    /// Whether this is a container that was gone through as far as it goes. If
    /// the same one turns up again, it isn't opened again. One that nothing
    /// came out of is worth another try.
    pub(crate) fn is_done(&self) -> bool {
        let opened = matches!(self.opened, Some(Opened::Opened | Opened::ListedOnly));
        let changed = self.problem == Some(Problem::Changed);
        opened && !changed && !self.cut && self.same_as.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    File,
    Folder,
    Link,
    /// Another name for a file stored elsewhere in the same tar.
    HardLink,
    /// A pipe, socket or device. Never opened.
    Special,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Photo,
    Video,
    Audio,
    Document,
    Mail,
    Bundle,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    #[serde(rename = "zip")]
    Zip,
    #[serde(rename = "tar")]
    Tar,
    #[serde(rename = "gz")]
    Gzip,
    #[serde(rename = "bz2")]
    Bzip2,
    #[serde(rename = "xz")]
    Xz,
    #[serde(rename = "zst")]
    Zstd,
    #[serde(rename = "tar.gz")]
    TarGzip,
    #[serde(rename = "tar.bz2")]
    TarBzip2,
    #[serde(rename = "tar.xz")]
    TarXz,
    #[serde(rename = "tar.zst")]
    TarZstd,
    /// Recognized as a container this crate can't open yet.
    #[serde(rename = "other")]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opened {
    Opened,
    /// Its names came through, and none of its contents.
    ListedOnly,
    KeptNotOpened,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    /// It needs a password.
    Locked,
    Damaged,
    /// It's packed in a way this crate has no reader for.
    UnknownFormat,
    TooDeep,
    ExpandsTooFar,
    /// `same_as` says where.
    AlreadyOpened,
    /// It's too big to unpack in the scratch space there is.
    NoRoom,
    /// It kept changing while it was being read.
    Changed,
    CouldNotRead,
    /// A folder that a system keeps for itself on every drive, and it doesn't
    /// open. Nothing of the owner's is in it.
    SystemsOwn,
}
