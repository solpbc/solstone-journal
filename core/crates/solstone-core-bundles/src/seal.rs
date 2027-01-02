// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sealing, with `age`. The official program opens everything this makes.

use std::io::{self, BufRead, Read, Write};
use std::sync::{Arc, Mutex, PoisonError};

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

#[cfg(any(test, feature = "full-tests"))]
thread_local! {
    static TRIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// For tests: how many times this thread tried to open a list.
#[cfg(feature = "full-tests")]
#[doc(hidden)]
pub fn lists_tried() -> usize {
    TRIES.get()
}

/// The most that's spent on opening a list somebody else can have written.
const MOST_COST: u8 = 18;
/// How a file starts that only a passphrase opens.
pub(crate) const LIST: &[u8] = b"age-encryption.org/v1\n-> scrypt ";
/// The space a sealed file's header can take. Ours are under 2 KiB.
const HEADER: usize = 16 * 1024;

/// What came of trying to open something. Each try is slow on purpose, and a
/// question about one drive comes back to the same lists again and again. It
/// holds what was opened, so nothing keeps it longer than such a question.
#[derive(Clone, Default)]
pub(crate) struct Tries(Arc<Mutex<Vec<Try>>>);

struct Try {
    /// Of the secret.
    print: String,
    /// Of every byte of what it was tried on.
    sealed: [u8; 32],
    came: Came,
}

/// None when it was sealed with something else, and none in that when it was
/// this and isn't whole.
type Came = Option<Option<SecretString>>;

impl Tries {
    const MOST: usize = 32;
    const MOST_TEXT: usize = 4 << 20;

    fn on(&self, secret: &SecretString, sealed: &[u8]) -> Came {
        let print = print_of(secret.expose_secret());
        let sha256: [u8; 32] = Sha256::digest(sealed).into();
        let is_it = |one: &&Try| one.print == print && one.sealed == sha256;
        if let Some(one) = self.all().iter().find(is_it) {
            return one.came.clone();
        }
        // Not while it's locked, or others would wait for it.
        let came = came_of(secret, sealed);
        let long = |one: &Try| {
            let text = one.came.iter().flatten();
            text.map(|text| text.expose_secret().len()).sum::<usize>()
        };
        let mut all = self.all();
        all.push(Try {
            print,
            sealed: sha256,
            came: came.clone(),
        });
        while all.len() > Self::MOST || all.iter().map(long).sum::<usize>() > Self::MOST_TEXT {
            all.remove(0);
        }
        came
    }

    fn all(&self) -> std::sync::MutexGuard<'_, Vec<Try>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What opens a list of keys. It's worked out from the recovery key, one way,
/// in steps that can be done by hand.
#[derive(Clone)]
pub struct Secret {
    now: SecretString,
    /// From recovery keys before this one, the last one first. They open what
    /// was sealed then, and nothing is sealed with them any more.
    earlier: Vec<SecretString>,
    /// Somebody typed one in for what this is for now.
    has_typed: bool,
    /// How many of them are this journal's own. The typed one comes after those.
    own: usize,
    tried: Option<Tries>,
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
            has_typed: false,
            own: 0,
            tried: None,
        }
    }

    /// Knows what came of it when the journal's own were tried before.
    pub(crate) fn that_tried(self, tried: Option<&Tries>) -> Self {
        let tried = tried.cloned();
        Self { tried, ..self }
    }

    /// The same, for a journal that had others before. They're in the order
    /// they were replaced in.
    pub(crate) fn after(mut self, earlier: Vec<EarlierSecret>) -> Self {
        let others = earlier.into_iter().rev().map(|one| one.secret);
        let others = others.filter(|secret| secret != self.now.expose_secret());
        self.earlier = others.map(SecretString::from).collect();
        self.own = self.earlier.len();
        self
    }

    /// The same, for a drive that another journal used. What was sealed there
    /// with this opens too, and nothing is ever sealed with it, or known
    /// about it later.
    pub(crate) fn with_typed(mut self, typed: SecretString) -> Self {
        self.tried = None;
        let is_it = |secret: &SecretString| secret.expose_secret() == typed.expose_secret();
        if !self.all().any(is_it) {
            self.earlier.push(typed);
        }
        self.has_typed = true;
        self
    }

    /// For [`Secret::with_typed`].
    pub(crate) fn typed(&self) -> &SecretString {
        &self.now
    }

    pub(crate) fn has_typed(&self) -> bool {
        self.has_typed
    }

    /// Whether it's the print of one of this journal's own.
    pub(crate) fn is_own(&self, print: &str) -> bool {
        let mut own = self.all().take(1 + self.own);
        own.any(|secret| print_of(secret.expose_secret()) == print)
    }

    /// One was replaced before the other was, or before the one of now.
    pub(crate) fn is_before(&self, one: &str, other: &str) -> bool {
        let print = |secret: &SecretString| print_of(secret.expose_secret());
        let at = |of: &str| self.earlier.iter().position(|secret| print(secret) == of);
        at(one).is_some_and(|one| at(other).is_none_or(|other| one > other))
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
        self.all().any(|secret| self.came(secret, sealed).is_some())
    }

    /// None when it isn't ours, or isn't whole.
    pub(crate) fn unlock(&self, sealed: &[u8]) -> Option<SecretString> {
        Some(self.opened(sealed)?.0)
    }

    /// The same, and the print of what it was sealed with.
    pub(crate) fn opened(&self, sealed: &[u8]) -> Option<(SecretString, String)> {
        let came = |secret| Some((self.came(secret, sealed)?, secret));
        let (text, secret) = self.all().find_map(came)?;
        Some((text?, print_of(secret.expose_secret())))
    }

    fn came(&self, secret: &SecretString, sealed: &[u8]) -> Came {
        match &self.tried {
            Some(tried) => tried.on(secret, sealed),
            None => came_of(secret, sealed),
        }
    }
}

fn came_of(secret: &SecretString, sealed: &[u8]) -> Came {
    let mut opened = begin(secret, sealed)?;
    let mut text = String::new();
    let read = opened.read_to_string(&mut text);
    let text = SecretString::from(text);
    Some(read.is_ok().then_some(text))
}

fn begin<'a>(secret: &SecretString, sealed: &'a [u8]) -> Option<impl Read + use<'a>> {
    #[cfg(any(test, feature = "full-tests"))]
    TRIES.set(TRIES.get() + 1);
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
    open(identities(keys), from)
}

/// The same. None for a piece that's whole enough to say that it's for another
/// key.
pub(crate) fn open_if_for<'k, R: BufRead>(
    keys: impl IntoIterator<Item = &'k Key>,
    from: R,
) -> io::Result<Option<StreamReader<R>>> {
    match try_to_open(identities(keys), from) {
        Err(age::DecryptError::NoMatchingKeys) => Ok(None),
        opened => opened.map(Some).map_err(invalid),
    }
}

fn identities<'k>(
    keys: impl IntoIterator<Item = &'k Key>,
) -> impl Iterator<Item = &'k dyn age::Identity> {
    keys.into_iter().map(|key| &key.0 as &dyn age::Identity)
}

fn open<'k, R: BufRead>(
    with: impl IntoIterator<Item = &'k dyn age::Identity>,
    from: R,
) -> io::Result<StreamReader<R>> {
    try_to_open(with, from).map_err(invalid)
}

fn try_to_open<'k, R: BufRead>(
    with: impl IntoIterator<Item = &'k dyn age::Identity>,
    mut from: R,
) -> Result<StreamReader<R>, age::DecryptError> {
    // Junk can look like a header that never ends, or whose last line doesn't,
    // and all of it would be kept.
    let start = from.fill_buf()?;
    let start = &start[..start.len().min(HEADER)];
    let last = start.windows(5).position(|bytes| bytes == b"\n--- ");
    if !last.is_some_and(|last| start[last + 1..].contains(&b'\n')) {
        return Err(age::DecryptError::InvalidHeader);
    }
    age::Decryptor::new_buffered(from)?.decrypt(with.into_iter())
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

    #[test]
    fn nothing_is_tried_twice() {
        let (before, now) = (RECOVERY_KEY.replace('Z', "Y"), Secret::new(RECOVERY_KEY));
        let locked = Secret::new(&before).lock(&"the keys".to_owned().into());
        let locked = locked.unwrap();
        let until = EarlierSecret {
            until: 1,
            secret: solstone_core_backup::bundle_secret(&before),
        };
        let (tried, began) = (Tries::default(), TRIES.get());
        for _ in 0..3 {
            let both = now.clone().after(vec![until.clone()]);
            let both = both.that_tried(Some(&tried));
            assert_eq!(both.unlock(&locked).unwrap().expose_secret(), "the keys");
            assert!(both.fits(&locked));
        }
        assert_eq!(TRIES.get() - began, 2);
        // One byte more, and it's something else.
        let more = [&*locked, b"A"].concat();
        let both = now.after(vec![until]).that_tried(Some(&tried));
        assert!(both.unlock(&more).is_none() && both.fits(&more));
        assert_eq!(TRIES.get() - began, 4);
        for one in 0..100 {
            assert!(!both.fits(&[one]));
        }
        assert_eq!(tried.all().len(), Tries::MOST);
        // Nobody gets to know what a typed one opens.
        assert!(both.with_typed("typed".to_owned().into()).tried.is_none());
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
        // It says so itself, and one that's damaged says nothing.
        let is_for = |key: &Key, sealed: &[u8]| {
            let opened = open_if_for([key], sealed);
            opened.map(|opened| opened.is_some())
        };
        assert!(is_for(&one, &sealed).unwrap() && !is_for(&other, &sealed).unwrap());
        for cut in [0, 10, 100] {
            assert!(is_for(&other, &sealed[..cut]).is_err(), "{cut}");
        }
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
