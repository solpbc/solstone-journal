// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A cold tar stream. Each archive has an independent key, each frame a
//! unique sequence number. A final authenticated empty frame commits the
//! length, even if a tar reader would accept the prefix as a full archive.
use super::{binding, error, load, recovery};
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Component, Path},
};

const MAGIC: &[u8; 8] = b"SOLPDS01";
const FRAME: usize = 256 * 1024;
struct Frames<F> {
    file: F,
    key: LessSafeKey,
    next: u64,
}
impl<F> Frames<F> {
    fn new(file: F, secret: &str, salt: &[u8]) -> io::Result<Self> {
        let key = recovery::derive(secret, b"solstone/journal/pds-snapshot/aes256gcm/v1", salt)?;
        let raw = UnboundKey::new(&AES_256_GCM, key.as_ref()).map_err(|_| invalid())?;
        Ok(Self {
            file,
            key: LessSafeKey::new(raw),
            next: 0,
        })
    }
    fn nonce(&mut self) -> io::Result<Nonce> {
        let index = self.next;
        self.next = index.checked_add(1).ok_or_else(invalid)?;
        let mut nonce = [0u8; 12];
        nonce[4..].copy_from_slice(&index.to_be_bytes());
        Ok(Nonce::assume_unique_for_key(nonce))
    }
}
fn invalid() -> io::Error {
    error("invalid_snapshot_or_recovery_key")
}

impl<F: Write> Frames<F> {
    fn seal(&mut self, bytes: &[u8]) -> io::Result<()> {
        let nonce = self.nonce()?;
        let mut frame = bytes.to_vec();
        self.key
            .seal_in_place_append_tag(nonce, Aad::from(MAGIC), &mut frame)
            .map_err(|_| invalid())?;
        self.file.write_all(&(frame.len() as u32).to_be_bytes())?;
        self.file.write_all(&frame)
    }
}
impl<F: Write> Write for Frames<F> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = buf.len().min(FRAME);
        if n != 0 {
            self.seal(&buf[..n])?;
        }
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
struct Plain {
    frames: Frames<File>,
    block: io::Cursor<Vec<u8>>,
    complete: bool,
}
impl Read for Plain {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() || self.complete {
            return Ok(0);
        }
        let n = self.block.read(out)?;
        if n != 0 {
            return Ok(n);
        }
        let mut size = [0u8; 4];
        self.frames.file.read_exact(&mut size)?;
        let size = u32::from_be_bytes(size) as usize;
        if !(16..=FRAME + 16).contains(&size) {
            return Err(invalid());
        }
        let mut buf = vec![0; size];
        self.frames.file.read_exact(&mut buf)?;
        let nonce = self.frames.nonce()?;
        let n = self
            .frames
            .key
            .open_in_place(nonce, Aad::from(MAGIC), &mut buf)
            .map_err(|_| invalid())?
            .len();
        if n == 0 {
            if self.frames.file.read(&mut [0])? != 0 {
                return Err(invalid());
            }
            self.complete = true;
            return Ok(0);
        }
        buf.truncate(n);
        self.block = io::Cursor::new(buf);
        self.block.read(out)
    }
}

pub(super) fn backup(
    live: &Path,
    dest: &Path,
    secret: &str,
    settings: &serde_json::Value,
) -> io::Result<()> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    if parent.starts_with(live.parent().unwrap().canonicalize()?) {
        return Err(error("choose_external_destination"));
    }
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    let mut salt = [0u8; 32];
    getrandom::fill(&mut salt).map_err(io::Error::other)?;
    tmp.write_all(MAGIC)?;
    tmp.write_all(&salt)?;
    let mut archive = tar::Builder::new(io::BufWriter::with_capacity(
        FRAME,
        Frames::new(&mut tmp, secret, &salt)?,
    ));
    archive.follow_symlinks(false);
    // Restore accepts regular files only. Encode holes as authenticated
    // zeroes instead of producing a GNU sparse member it would reject.
    archive.sparse(false);
    if !fs::symlink_metadata(live.join("control.json"))?.is_file() {
        return Err(invalid());
    }
    if settings["desktop"].is_object() {
        let mut control = load(&live.join("control.json"))?;
        control["desktop"] = settings["desktop"].clone();
        control["migrations"] = settings["migrations"].clone();
        let bytes = serde_json::to_vec(&control)?;
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o600);
        header.set_cksum();
        archive.append_data(&mut header, "control.json", bytes.as_slice())?;
    } else {
        archive.append_path_with_name(live.join("control.json"), "control.json")?;
    }
    append(&mut archive, live, Path::new("store"))?;
    let mut writer = archive.into_inner()?;
    writer.flush()?;
    writer.get_mut().seal(&[])?;
    drop(writer);
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(dest).map_err(|e| e.error)?;
    Ok(())
}
fn append<W: Write>(out: &mut tar::Builder<W>, root: &Path, dir: &Path) -> io::Result<()> {
    for entry in fs::read_dir(root.join(dir))? {
        let entry = entry?;
        let rel = dir.join(entry.file_name());
        if rel == Path::new("store/.writer") {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            super::directory(&entry.path())?;
            append(out, root, &rel)?;
        } else if kind.is_file() && entry.metadata()?.is_file() {
            out.append_path_with_name(entry.path(), rel)?;
        } else {
            return Err(invalid());
        }
    }
    Ok(())
}
pub(super) fn stage(
    root: &Path,
    src: &Path,
    host: &str,
    secret: &str,
) -> io::Result<tempfile::TempDir> {
    super::fresh(root)?;
    let mut file = File::open(src)?;
    let mut magic = [0u8; 8];
    let mut salt = [0u8; 32];
    file.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(invalid());
    }
    file.read_exact(&mut salt)?;
    let plain = Plain {
        frames: Frames::new(file, secret, &salt)?,
        block: Default::default(),
        complete: false,
    };
    let tmp = tempfile::tempdir_in(root)?;
    fs::create_dir(tmp.path().join("store"))?;
    File::create_new(tmp.path().join("store/.writer"))?;
    let mut archive = tar::Archive::new(plain);
    for item in archive.entries()? {
        let mut entry = item?;
        let rel = entry.path()?.into_owned();
        if !entry.header().entry_type().is_file() ||
            !(rel==Path::new("control.json") || rel.starts_with("store")) ||
            !rel.components().all(|c|matches!(c,Component::Normal(name) if name.to_str().is_some_and(|s|!s.contains([':', '\\'])))){
            return Err(invalid());
        }
        let path = tmp.path().join(rel);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut out = File::create_new(path)?;
        if io::copy(&mut entry, &mut out)? != entry.size() {
            return Err(invalid());
        }
        out.sync_all()?;
    }
    let mut plain = archive.into_inner();
    io::copy(&mut plain, &mut io::sink())?;
    if !plain.complete {
        return Err(invalid());
    }
    super::database(tmp.path())?;
    let control = load(&tmp.path().join("control.json"))?;
    binding(&control, host, &recovery::public(secret)?)?;
    Ok(tmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_authenticated_archive_only() {
        let temp = tempfile::tempdir().unwrap();
        // Match the CLI before SQLite checks every component with NOFOLLOW.
        let root = temp.path().canonicalize().unwrap();
        let dir = root.as_path();
        let key = "A".repeat(64);
        let public = recovery::public(&key).unwrap();
        let input = dir.join("input/live");
        fs::create_dir_all(input.join("store/data")).unwrap();
        super::super::save(
            &input.join("control.json"),
            &serde_json::json!({"host":"a.example","recovery":public}),
        )
        .unwrap();
        use sha2::{Digest, Sha256};
        let db = input.join("store/data/accounts.sqlite");
        let actors = input.join("store/data/actors");
        fs::create_dir(&actors).unwrap();
        let actor = actors.join(format!("{:x}.sqlite", Sha256::digest(b"did:test")));
        let accounts = rusqlite::Connection::open(db).unwrap();
        accounts
            .execute_batch(
                "CREATE TABLE account(did TEXT,state TEXT,signing_key_ref TEXT);
            INSERT INTO account VALUES ('did:test', 'deactivated','file:11111111111111111111111111111111')",
            )
            .unwrap();
        super::super::database(&input).unwrap();
        accounts
            .execute_batch("UPDATE account SET state='active'")
            .unwrap();
        drop(accounts);
        let keys = input.join("store/data/keys");
        fs::create_dir(&keys).unwrap();
        let signing = keys.join("11111111111111111111111111111111.key");
        fs::write(&signing, &public).unwrap();
        assert!(super::super::database(&input).is_err());
        assert!(!actor.exists());
        let repo = rusqlite::Connection::open(actor).unwrap();
        repo.execute_batch("CREATE TABLE commit_obj(rev TEXT,cid TEXT,signature_blob BLOB)")
            .unwrap();
        assert!(super::super::database(&input).is_err());
        repo.execute_batch("INSERT INTO commit_obj VALUES ('a','cid',x'01')")
            .unwrap();
        drop(repo);
        super::super::database(&input).unwrap();
        fs::remove_file(&signing).unwrap();
        assert!(super::super::database(&input).is_err());
        assert!(!signing.exists());
        fs::write(&signing, &public).unwrap();
        let data = vec![17; FRAME + 42];
        fs::write(input.join("store/data/blob"), &data).unwrap();
        // A database or shared-memory file can have unallocated extents.
        let sparse = input.join("store/data/sparse");
        let mut file = File::create_new(&sparse).unwrap();
        file.write_all(b"head").unwrap();
        file.set_len(1024 * 1024).unwrap();
        drop(file);
        let archive = dir.join("snapshot");
        let settings = serde_json::json!({"desktop":{"enabled":true,"plan":{"purpose":"move"}},"migrations":true});
        backup(&input, &archive, &key, &settings).unwrap();
        let bytes = fs::read(&archive).unwrap();
        assert!(backup(&input, &archive, &key, &settings).is_err());
        File::create_new(dir.join("unused")).unwrap();
        assert!(stage(dir, &archive, "b.example", &key).is_err());
        assert!(stage(dir, &archive, "a.example", &"B".repeat(64)).is_err());
        for bad in [
            bytes[..bytes.len() - 1].to_vec(),
            {
                let mut b = bytes.clone();
                b[51] ^= 1;
                b
            },
            {
                let mut b = bytes.clone();
                b.push(0);
                b
            },
        ] {
            fs::write(&archive, bad).unwrap();
            assert!(stage(dir, &archive, "a.example", &key).is_err());
            assert!(!dir.join("live").exists());
        }
        fs::write(&archive, bytes).unwrap();
        let journal = dir.join("adopted");
        fs::create_dir_all(journal.join("config")).unwrap();
        recovery::adopt(&journal, &key).unwrap();
        super::super::execute(&journal, &["init", "a.example", "1234"], "", None).unwrap();
        super::super::execute(&journal, &["restore", archive.to_str().unwrap()], "", None).unwrap();
        solstone_core_backup::clear_backup_config(&journal).unwrap();
        let state = solstone_core_backup::get_backup_config(&journal).unwrap();
        assert_eq!(state["pds_recovery_bound"], true);
        assert_eq!(state["recovery_key"], key);
        let staged = stage(dir, &archive, "a.example", &key).unwrap();
        let restored = super::load(&staged.path().join("control.json")).unwrap();
        assert_eq!(restored["desktop"], settings["desktop"]);
        assert_eq!(restored["migrations"], true);
        fs::rename(staged.path(), dir.join("live")).unwrap();
        assert_eq!(fs::read(dir.join("live/store/data/blob")).unwrap(), data);
        assert_eq!(
            fs::read(dir.join("live/store/data/sparse")).unwrap(),
            fs::read(sparse).unwrap()
        );
        assert!(stage(dir, &archive, "a.example", &key).is_err());
    }
}
