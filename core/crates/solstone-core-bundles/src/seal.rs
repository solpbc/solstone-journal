// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sealing, with `age`. The official program opens everything this makes.

use std::io::{self, BufRead, Read, Write};

use age::secrecy::{ExposeSecret, SecretString};
use age::stream::{StreamReader, StreamWriter};
use sha2::{Digest, Sha256};
use solstone_core_backup::EarlierSecret;

use crate::meter::hex;

/// What scrypt costs, as a power of two. It guards a random key, so more of it
/// would add nothing.
const COST: u8 = 16;
#[cfg(feature = "full-tests")]
static CHEAP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// For tests that open such a list at every step of something, thousands of
/// times over. It counts for the whole process.
#[cfg(feature = "full-tests")]
#[doc(hidden)]
pub fn lock_lists_cheaply() {
    CHEAP.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn cost() -> u8 {
    #[cfg(feature = "full-tests")]
    if CHEAP.load(std::sync::atomic::Ordering::Relaxed) {
        return 4;
    }
    COST
}

/// The most that's spent on opening a list somebody else can have written.
const MOST_COST: u8 = 18;
/// How a file starts that only a passphrase opens.
pub(crate) const LIST: &[u8] = b"age-encryption.org/v1\n-> scrypt ";
/// The space a sealed file's header can take. Ours are under 2 KiB.
const HEADER: usize = 16 * 1024;

/// What opens a list of keys. It's worked out from the recovery key, one way,
/// in steps that can be done by hand.
#[derive(Clone)]
pub struct Secret {
    now: SecretString,
    /// From recovery keys before this one, the last one first. They open what
    /// was sealed then, and nothing is sealed with them any more.
    earlier: Vec<SecretString>,
}

/// Tells a secret from others, and says nothing about it.
pub(crate) fn print_of(secret: &str) -> String {
    hex(&Sha256::digest(secret)[..16])
}

impl Secret {
    /// Takes a recovery key as the journal keeps it: 64 characters, nothing
    /// between them.
    pub fn new(recovery_key: &str) -> Self {
        Self {
            now: solstone_core_backup::bundle_secret(recovery_key).into(),
            earlier: Vec::new(),
        }
    }

    /// The same, for a journal that had others before. They're in the order
    /// they were replaced in.
    pub(crate) fn after(mut self, earlier: Vec<EarlierSecret>) -> Self {
        let others = earlier.into_iter().rev().map(|one| one.secret);
        let others = others.filter(|secret| secret != self.now.expose_secret());
        self.earlier = others.map(SecretString::from).collect();
        self
    }

    /// Whether that's the key everything is sealed for.
    pub(crate) fn is_of(&self, recovery_key: &str) -> bool {
        self.print() == Self::new(recovery_key).print()
    }

    /// Which one everything is sealed with.
    pub(crate) fn print(&self) -> String {
        print_of(self.now.expose_secret())
    }

    fn all(&self) -> impl Iterator<Item = &SecretString> {
        std::iter::once(&self.now).chain(&self.earlier)
    }

    pub(crate) fn lock(&self, text: &SecretString) -> io::Result<Vec<u8>> {
        let mut to = age::scrypt::Recipient::new(self.now.clone());
        to.set_work_factor(cost());
        let mut sealed = seal(&to, Vec::new())?;
        sealed.write_all(text.expose_secret().as_bytes())?;
        sealed.finish()
    }

    /// Whether it was sealed with this. The rest of it can still be damaged.
    pub(crate) fn fits(&self, sealed: &[u8]) -> bool {
        self.all().any(|secret| begin(secret, sealed).is_some())
    }

    /// None when it isn't ours, or isn't whole.
    pub(crate) fn unlock(&self, sealed: &[u8]) -> Option<SecretString> {
        Some(self.opened(sealed)?.0)
    }

    /// The same, and the print of what it was sealed with.
    pub(crate) fn opened(&self, sealed: &[u8]) -> Option<(SecretString, String)> {
        let begins = |secret| Some((begin(secret, sealed)?, secret));
        let (mut opened, secret) = self.all().find_map(begins)?;
        let mut text = String::new();
        opened.read_to_string(&mut text).ok()?;
        Some((text.into(), print_of(secret.expose_secret())))
    }
}

fn begin<'a>(secret: &SecretString, sealed: &'a [u8]) -> Option<impl Read + use<'a>> {
    let mut with = age::scrypt::Identity::new(secret.clone());
    with.set_max_work_factor(MOST_COST);
    open([&with as &dyn age::Identity], sealed).ok()
}

/// A bundle's own key. Whoever has it can open its pieces, and add to them.
pub(crate) struct Key(age::pq::Identity);

impl Key {
    pub(crate) fn new() -> Self {
        Self(age::pq::Identity::generate())
    }

    pub(crate) fn parse(text: &str) -> Option<Self> {
        text.parse().ok().map(Self)
    }

    pub(crate) fn text(&self) -> SecretString {
        self.0.to_string()
    }

    pub(crate) fn seal<W: Write>(&self, to: W) -> io::Result<StreamWriter<W>> {
        seal(&self.0.to_public(), to)
    }
}

fn seal<W: Write>(to: &dyn age::Recipient, out: W) -> io::Result<StreamWriter<W>> {
    let sealed = age::Encryptor::with_recipients(std::iter::once(to));
    sealed.map_err(io::Error::other)?.wrap_output(out)
}

/// Opens a piece with whichever of the keys fits. Any error means that what's
/// there isn't one of ours, unless reading it failed.
pub(crate) fn open_with<'k, R: BufRead>(
    keys: impl IntoIterator<Item = &'k Key>,
    from: R,
) -> io::Result<StreamReader<R>> {
    open(
        keys.into_iter().map(|key| &key.0 as &dyn age::Identity),
        from,
    )
}

fn open<'k, R: BufRead>(
    with: impl IntoIterator<Item = &'k dyn age::Identity>,
    mut from: R,
) -> io::Result<StreamReader<R>> {
    // Junk can look like a header that never ends, or whose last line doesn't,
    // and all of it would be kept.
    let start = from.fill_buf()?;
    let start = &start[..start.len().min(HEADER)];
    let last = start.windows(5).position(|bytes| bytes == b"\n--- ");
    if !last.is_some_and(|last| start[last + 1..].contains(&b'\n')) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let sealed = age::Decryptor::new_buffered(from).map_err(invalid)?;
    sealed.decrypt(with.into_iter()).map_err(invalid)
}

fn invalid(error: age::DecryptError) -> io::Error {
    match error {
        age::DecryptError::Io(error) => error,
        // Its own words are for people, and in their language.
        _ => io::ErrorKind::InvalidData.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECOVERY_KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ";

    /// From `printf 'solstone archive trial 1\n%s\n' "$KEY" | sha256sum`.
    #[test]
    fn the_secret_is_the_one_made_by_hand() {
        let secret = Secret::new(RECOVERY_KEY);
        assert_eq!(
            secret.now.expose_secret(),
            "6028d0f2b72a3135de3be7ad9944736b7ce6db59dbe1d52daf5702662833be8a"
        );
    }

    #[test]
    fn only_its_own_secret_opens_a_list() {
        let secret = Secret::new(RECOVERY_KEY);
        let locked = secret.lock(&"the keys".to_owned().into()).unwrap();
        assert!(locked.starts_with(LIST));
        let text = secret.unlock(&locked).unwrap();
        assert_eq!(text.expose_secret(), "the keys");
        let other = Secret::new(&RECOVERY_KEY.replace('Z', "Y"));
        assert!(other.unlock(&locked).is_none());
        for (at, fits) in [
            (0, false),
            (30, false),
            (60, false),
            (locked.len() - 1, true),
        ] {
            let mut damaged = locked.clone();
            damaged[at] ^= 1;
            assert!(secret.unlock(&damaged).is_none(), "{at}");
            assert_eq!(secret.fits(&damaged), fits, "{at}");
        }
        assert!(!other.fits(&locked));
        assert!(secret.unlock(&locked[..locked.len() - 1]).is_none());
        assert!(secret.unlock(&[]).is_none());
    }

    /// 2^30 would take a gigabyte of memory and most of a minute.
    #[test]
    fn a_list_that_costs_too_much_to_open() {
        let secret = Secret::new(RECOVERY_KEY);
        let locked = secret.lock(&"the keys".to_owned().into()).unwrap();
        let at = locked
            .windows(4)
            .position(|bytes| bytes == b" 16\n")
            .unwrap();
        let mut costly = locked;
        costly.splice(at + 1..at + 3, *b"30");
        let began = std::time::Instant::now();
        assert!(secret.unlock(&costly).is_none());
        assert!(began.elapsed() < std::time::Duration::from_secs(20));
    }

    #[test]
    fn one_key_opens_its_own_and_no_other() {
        let (one, other) = (Key::new(), Key::new());
        let seal = |key: &Key, text: &[u8]| {
            let mut sealed = key.seal(Vec::new()).unwrap();
            sealed.write_all(text).unwrap();
            sealed.finish().unwrap()
        };
        let open = |keys: &[&Key], sealed: &[u8]| {
            let mut text = Vec::new();
            let mut opened = open_with(keys.iter().copied(), sealed)?;
            opened.read_to_end(&mut text).map(|_| text)
        };
        let sealed = seal(&one, b"letters");
        assert_eq!(open(&[&one], &sealed).unwrap(), b"letters");
        assert_eq!(open(&[&other, &one], &sealed).unwrap(), b"letters");
        assert!(open(&[&other], &sealed).is_err());
        let again = Key::parse(one.text().expose_secret()).unwrap();
        assert_eq!(open(&[&again], &sealed).unwrap(), b"letters");
        assert!(Key::parse("AGE-SECRET-KEY-PQ-1").is_none());
        // The same text is never sealed the same way twice.
        assert_ne!(sealed, seal(&one, b"letters"));
    }

    #[test]
    fn a_header_that_never_ends() {
        for start in ["", "-> mlkem768x25519 ", "--- "] {
            let start = format!("age-encryption.org/v1\n{start}");
            let mut junk = start.as_bytes().chain(io::repeat(b'A')).take(1 << 30);
            let from = io::BufReader::with_capacity(1 << 16, &mut junk);
            let error = open_with(&[Key::new()], from).err().unwrap();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert!((1 << 30) - junk.limit() <= 1 << 16, "{start}");
        }
    }
}
