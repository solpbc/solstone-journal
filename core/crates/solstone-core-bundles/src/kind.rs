// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::entry::{Format, Kind};
use crate::tarball;

/// How much of a file's start [`format`] looks at.
pub(crate) const HEAD: u64 = 512;

pub(crate) fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub(crate) fn extension(path: &str) -> Option<String> {
    let (stem, extension) = name(path).rsplit_once('.')?;
    (!stem.is_empty() && extension.len() <= 12).then(|| extension.to_ascii_lowercase())
}

/// What a file is, from its name. Containers are told by [`format`] instead.
pub(crate) fn kind(path: &str) -> Kind {
    // Macs add these beside the real files, under the same names.
    if name(path).starts_with("._") {
        return Kind::Other;
    }
    match extension(path).as_deref().unwrap_or_default() {
        "jpg" | "jpeg" | "jpe" | "jfif" | "png" | "gif" | "heic" | "heif" | "hif" | "avif"
        | "webp" | "tif" | "tiff" | "bmp" | "jxl" | "jp2" | "psd" | "svg" | "svgz" | "dng"
        | "raw" | "cr2" | "cr3" | "crw" | "nef" | "nrw" | "arw" | "srf" | "sr2" | "orf" | "rw2"
        | "raf" | "pef" | "srw" | "x3f" => Kind::Photo,
        "mp4" | "m4v" | "mov" | "avi" | "mkv" | "webm" | "mts" | "m2ts" | "mpg" | "mpeg"
        | "mpe" | "vob" | "wmv" | "asf" | "flv" | "3gp" | "3g2" | "mod" | "tod" | "dv" | "ogv"
        | "insv" => Kind::Video,
        "mp3" | "m4a" | "m4b" | "aac" | "wav" | "aif" | "aiff" | "flac" | "ogg" | "oga"
        | "opus" | "wma" | "amr" | "caf" | "mid" | "midi" | "ape" => Kind::Audio,
        "pdf" | "doc" | "docx" | "docm" | "dot" | "dotx" | "rtf" | "txt" | "md" | "odt"
        | "pages" | "wpd" | "wps" | "xls" | "xlsx" | "xlsm" | "xltx" | "csv" | "tsv" | "ods"
        | "numbers" | "ppt" | "pptx" | "pptm" | "potx" | "ppsx" | "pps" | "odp" | "key"
        | "epub" | "mobi" | "azw" | "azw3" | "djvu" | "html" | "htm" | "mht" | "mhtml" | "xps"
        | "oxps" | "odg" => Kind::Document,
        "eml" | "emlx" | "mbox" | "mbx" | "msg" | "pst" | "ost" | "olm" | "dbx" => Kind::Mail,
        _ => Kind::Other,
    }
}

/// Files that are really a zip or gzip underneath and are one thing to the
/// person who has them: office files, books, apps, projects.
fn one_file(extension: &str) -> bool {
    matches!(
        extension,
        "docx"
            | "docm"
            | "dotx"
            | "dotm"
            | "xlsx"
            | "xlsm"
            | "xlsb"
            | "xltx"
            | "xltm"
            | "pptx"
            | "pptm"
            | "potx"
            | "potm"
            | "ppsx"
            | "ppsm"
            | "vsdx"
            | "odt"
            | "ods"
            | "odp"
            | "odg"
            | "odf"
            | "odb"
            | "ott"
            | "ots"
            | "otp"
            | "sxw"
            | "sxc"
            | "sxi"
            | "pages"
            | "numbers"
            | "key"
            | "epub"
            | "kfx"
            | "cbz"
            | "xps"
            | "oxps"
            | "idml"
            | "indd"
            | "jar"
            | "war"
            | "ear"
            | "apk"
            | "apkm"
            | "xapk"
            | "aab"
            | "aar"
            | "ipa"
            | "appx"
            | "msix"
            | "whl"
            | "egg"
            | "nupkg"
            | "vsix"
            | "xpi"
            | "crx"
            | "sketch"
            | "fig"
            | "afdesign"
            | "xd"
            | "kra"
            | "ora"
            | "procreate"
            | "3mf"
            | "usdz"
            | "kmz"
            | "mscz"
            | "gpx"
            | "svgz"
            | "emz"
            | "wmz"
            | "als"
            | "prproj"
            | "blend"
            | "dia"
            | "band"
    )
}

/// The container a file is, if it's one. `head` is its first [`HEAD`] bytes.
///
/// The bytes decide. A name that promises a container whose bytes aren't there
/// still counts, so that a damaged zip is reported as a damaged zip.
pub(crate) fn format(head: &[u8], path: &str) -> Option<Format> {
    let extension = extension(path).unwrap_or_default();
    if one_file(&extension) {
        return None;
    }
    let is = |magic: &[u8]| head.starts_with(magic);
    if is(b"PK\x03\x04") || is(b"PK\x05\x06") || is(b"PK\x07\x08") {
        return Some(Format::Zip);
    }
    if is(&[0x1f, 0x8b, 8]) {
        return Some(Format::Gzip);
    }
    if is(b"BZh") && matches!(head.get(4..10), Some(b"1AY&SY" | b"\x17rE8P\x90")) {
        return Some(Format::Bzip2);
    }
    if is(&[0xfd, b'7', b'z', b'X', b'Z', 0]) {
        return Some(Format::Xz);
    }
    if is(&[0x28, 0xb5, 0x2f, 0xfd]) {
        return Some(Format::Zstd);
    }
    if tarball::is_header(head) {
        return Some(Format::Tar);
    }
    if is(b"7z\xbc\xaf\x27\x1c") || is(b"Rar!\x1a\x07") || is(b"MSCF\0\0\0\0") {
        return Some(Format::Other);
    }
    // What a Mac adds beside a file has that file's name, and not its bytes.
    if name(path).starts_with("._") {
        return None;
    }
    Some(match extension.as_str() {
        "zip" => Format::Zip,
        "tar" => Format::Tar,
        "gz" | "tgz" => Format::Gzip,
        "bz2" | "tbz" | "tbz2" => Format::Bzip2,
        "xz" | "txz" => Format::Xz,
        "zst" | "tzst" => Format::Zstd,
        "7z" | "rar" | "iso" | "dmg" | "vhd" | "vhdx" | "vmdk" | "vdi" | "qcow2" | "sit"
        | "sitx" | "hqx" | "lzh" | "lha" | "ace" | "cab" | "cpio" | "lz4" | "lzma" | "lz"
        | "lzo" | "z" | "wim" | "sparseimage" | "e01" | "001" => Format::Other,
        z if z.len() == 3 && z.starts_with('z') && z[1..].bytes().all(|b| b.is_ascii_digit()) => {
            Format::Other
        }
        _ => return None,
    })
}

/// Whether a file with this name can be looked inside, if its bytes agree.
pub fn opens(name: &str) -> bool {
    format(&[], name).is_some_and(|format| format != Format::Other)
}

/// What a single compressed file is called once it's unpacked, and whether
/// that name says it's a tar.
pub(crate) fn unpacked_name(path: &str) -> (String, bool) {
    let name = name(path);
    let inside = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => {
            match extension.to_ascii_lowercase().as_str() {
                "gz" | "bz2" | "xz" | "zst" => stem.to_owned(),
                "tgz" | "tbz" | "tbz2" | "txz" | "tzst" => format!("{stem}.tar"),
                _ => name.to_owned(),
            }
        }
        _ => name.to_owned(),
    };
    let tar = extension(&inside).as_deref() == Some("tar");
    (inside, tar)
}

/// What a container's name decides about how it's read, beyond its bytes. That
/// goes for a single compressed file, whose name says what's in it. The same
/// bytes under another name can turn out to hold more.
pub(crate) fn read_as(path: &str, format: Format) -> String {
    if matches!(format, Format::Zip | Format::Tar | Format::Other) {
        return String::new();
    }
    let (inside, _) = unpacked_name(path);
    let hidden = if inside.starts_with("._") { "._" } else { "" };
    format!("{hidden}.{}", extension(&inside).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_can_be_looked_inside_by_its_name() {
        for name in ["a.zip", "A.TGZ", "b.tar.gz", "c.tar", "mail.mbox.gz"] {
            assert!(opens(name), "{name}");
        }
        for name in ["c.7z", "d.jpg", "e.docx", "._a.zip", "notes", "f.iso"] {
            assert!(!opens(name), "{name}");
        }
    }
}
