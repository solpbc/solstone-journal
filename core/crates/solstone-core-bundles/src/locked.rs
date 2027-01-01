// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Files in a zip that only a password opens. There are two ways of locking
//! them that programs use: the one zips have had from the start, which keeps
//! nobody out for long, and AES.

use std::io::{self, Read};

use aes::{Aes128, Aes192, Aes256};
use age::secrecy::{ExposeSecret, ExposeSecretMut, SecretSlice, SecretString};
use ctr::Ctr128LE;
use ctr::cipher::{KeyIvInit, StreamCipher};
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;

use crate::zipfile;

/// What's in front of a file that's locked the old way.
const OLD_HEAD: usize = 12;
/// What's behind one that's locked with AES, and tells whether it's whole.
const PROOF: usize = 10;
/// The two bytes that tell most wrong passwords from the right one.
const HINT: usize = 2;
/// The longest key, and how often the password is turned over to make one.
const LONGEST_KEY: usize = 32;
const TURNS: u32 = 1000;

/// How a file in a zip is locked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lock {
    /// The old way. With the right password, what's in front of the file ends
    /// with one of these.
    Old { ends: [u8; 2] },
    /// AES with a key of this many bytes.
    Aes { key: usize },
    /// Nothing here opens it, whatever the password is.
    Other,
}

impl Lock {
    /// AES, by the number that stands for how long its key is.
    pub(crate) fn aes(strength: u8) -> Self {
        match strength {
            1 => Self::Aes { key: 16 },
            2 => Self::Aes { key: 24 },
            3 => Self::Aes { key: LONGEST_KEY },
            _ => Self::Other,
        }
    }

    pub(crate) fn can_open(self) -> bool {
        self != Self::Other
    }

    /// The bytes it puts in front of the file.
    pub(crate) fn head(self) -> u64 {
        match self {
            Self::Old { .. } => OLD_HEAD as u64,
            Self::Aes { key } => (key / 2 + HINT) as u64,
            Self::Other => 0,
        }
    }

    /// All the bytes it takes, also behind it.
    pub(crate) fn takes(self) -> u64 {
        match self {
            Self::Aes { .. } => self.head() + PROOF as u64,
            _ => self.head(),
        }
    }
}

/// Letters that aren't in English have been written down differently over the
/// years. A zip doesn't say how, and all of it is in the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    Utf8,
    Cp437,
    Windows1252,
}

impl Way {
    const ALL: [Self; 3] = [Self::Utf8, Self::Cp437, Self::Windows1252];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Cp437 => "cp437",
            Self::Windows1252 => "windows-1252",
        }
    }

    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|way| way.name() == name)
    }
}

/// A password, and how it's written down. It can't be printed.
pub struct Password {
    text: SecretString,
    way: Way,
    bytes: SecretSlice<u8>,
}

impl Password {
    /// As today's programs write it.
    pub fn new(text: SecretString) -> Self {
        let bytes = text.expose_secret().as_bytes().to_vec().into();
        let way = Way::Utf8;
        Self { text, way, bytes }
    }

    /// None when it has letters that can't be written down that way.
    pub(crate) fn written(text: &SecretString, way: Way) -> Option<Self> {
        let typed = text.expose_secret();
        let bytes = match way {
            Way::Utf8 => typed.as_bytes().to_vec(),
            Way::Cp437 => zipfile::to_cp437(typed)?,
            Way::Windows1252 => {
                let (bytes, _, lacks_some) = encoding_rs::WINDOWS_1252.encode(typed);
                (!lacks_some).then(|| bytes.into_owned())?
            }
        };
        Some(Self {
            text: text.clone(),
            way,
            bytes: bytes.into(),
        })
    }

    /// In every way that a program can have written it down.
    pub(crate) fn ways(&self) -> Vec<Self> {
        let few = match self.text.expose_secret().is_ascii() {
            true => &Way::ALL[..1],
            false => &Way::ALL[..],
        };
        let all = few.iter().map(|way| Self::written(&self.text, *way));
        all.flatten().collect()
    }

    pub(crate) fn text(&self) -> &SecretString {
        &self.text
    }

    pub(crate) fn way(&self) -> Way {
        self.way
    }
}

/// A file's bytes as they were before it was locked. They can still be packed.
pub(crate) struct Unlocked<R> {
    from: R,
    /// How many are still to come.
    left: u64,
    how: How,
}

enum How {
    Old(Old),
    Aes {
        cipher: Box<dyn StreamCipher>,
        proof: Box<Hmac<Sha1>>,
    },
}

impl<R: Read> Unlocked<R> {
    /// `from` has the `stored` bytes that the zip has for the file. None when
    /// that's surely not its password. When it's not None, it can still be
    /// another one: once in 256 times the old way, and once in 65,536 with AES.
    pub(crate) fn open(
        lock: Lock,
        password: &Password,
        mut from: R,
        stored: u64,
    ) -> io::Result<Option<Self>> {
        let left = stored.checked_sub(lock.takes());
        let left = left.ok_or(io::ErrorKind::InvalidData)?;
        let how = match lock {
            Lock::Other => return Err(io::ErrorKind::Unsupported.into()),
            Lock::Old { ends } => {
                let mut head = [0; OLD_HEAD];
                from.read_exact(&mut head)?;
                let mut keys = Old::new(password.bytes.expose_secret());
                let last = head.iter().fold(0, |_, byte| keys.opens(*byte));
                ends.contains(&last).then_some(How::Old(keys))
            }
            Lock::Aes { key } => {
                let mut head = [0; LONGEST_KEY / 2 + HINT];
                let head = &mut head[..key / 2 + HINT];
                from.read_exact(head)?;
                let (salt, hint) = head.split_at(key / 2);
                let mut made = SecretSlice::from(vec![0; 2 * key + HINT]);
                let made = made.expose_secret_mut();
                pbkdf2::pbkdf2_hmac::<Sha1>(password.bytes.expose_secret(), salt, TURNS, made);
                let (opens, rest) = made.split_at(key);
                let (proves, hints) = rest.split_at(key);
                (hints == hint).then(|| aes(opens, proves)).flatten()
            }
        };
        Ok(how.map(|how| Self { from, left, how }))
    }

    /// Reads what's left of it, and says whether all of it is as it was. The
    /// old way has nothing that tells, so there it's what comes out that does.
    pub(crate) fn proves_whole(mut self) -> io::Result<bool> {
        io::copy(&mut self, &mut io::sink())?;
        let How::Aes { proof, .. } = self.how else {
            return Ok(self.left == 0);
        };
        let mut said = [0; PROOF];
        self.from.read_exact(&mut said)?;
        Ok(self.left == 0 && proof.verify_truncated_left(&said).is_ok())
    }
}

impl<R: Read> Read for Unlocked<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let most = usize::try_from(self.left).map_or(buf.len(), |left| left.min(buf.len()));
        let read = self.from.read(&mut buf[..most])?;
        let bytes = &mut buf[..read];
        match &mut self.how {
            How::Old(keys) => bytes.iter_mut().for_each(|byte| *byte = keys.opens(*byte)),
            How::Aes { cipher, proof } => {
                proof.update(bytes);
                let opened = cipher.try_apply_keystream(bytes);
                opened.map_err(|_| io::ErrorKind::InvalidData)?;
            }
        }
        self.left -= read as u64;
        Ok(read)
    }
}

/// Zips count its blocks from one, with the lowest byte first.
fn aes(opens: &[u8], proves: &[u8]) -> Option<How> {
    let first = 1_u128.to_le_bytes();
    let cipher: Box<dyn StreamCipher> = match opens.len() {
        16 => Box::new(Ctr128LE::<Aes128>::new_from_slices(opens, &first).ok()?),
        24 => Box::new(Ctr128LE::<Aes192>::new_from_slices(opens, &first).ok()?),
        _ => Box::new(Ctr128LE::<Aes256>::new_from_slices(opens, &first).ok()?),
    };
    let proof = Box::new(Hmac::new_from_slice(proves).ok()?);
    Some(How::Aes { cipher, proof })
}

/// The three keys of the old way. Every byte that comes out changes them.
struct Old([u32; 3]);

impl Old {
    fn new(password: &[u8]) -> Self {
        let mut keys = Self([0x1234_5678, 0x2345_6789, 0x3456_7890]);
        password.iter().for_each(|byte| keys.turn(*byte));
        keys
    }

    fn turn(&mut self, byte: u8) {
        let [first, second, third] = &mut self.0;
        *first = crc(*first, byte);
        *second = second.wrapping_add(*first & 0xff);
        *second = second.wrapping_mul(134_775_813).wrapping_add(1);
        *third = crc(*third, second.to_le_bytes()[3]);
    }

    fn opens(&mut self, locked: u8) -> u8 {
        let [low, high, ..] = self.0[2].to_le_bytes();
        let near = u16::from_le_bytes([low | 2, high]);
        let byte = locked ^ near.wrapping_mul(near ^ 1).to_le_bytes()[1];
        self.turn(byte);
        byte
    }
}

/// One step of a CRC-32, without what's done before the first and after the
/// last.
fn crc(so_far: u32, byte: u8) -> u32 {
    const STEPS: [u32; 256] = {
        let mut steps = [0; 256];
        let mut at = 0;
        while at < 256 {
            let mut step = at as u32;
            let mut bit = 0;
            while bit < 8 {
                step = (step >> 1) ^ (0xedb8_8320 * (step & 1));
                bit += 1;
            }
            steps[at] = step;
            at += 1;
        }
        steps
    };
    (so_far >> 8) ^ STEPS[usize::from(so_far.to_le_bytes()[0] ^ byte)]
}
