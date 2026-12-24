// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether `restic check` proved that a backup is damaged.
//!
//! restic exits 1 both for damage and for storage it couldn't read, and prints
//! "the repository is damaged" after either. So the exit code and its closing
//! sentences prove nothing: only a line that a failed read can't produce does.
//! A line this doesn't know proves nothing either, and the caller then says the
//! check couldn't tell. The phrases are restic's own, from the bundled version;
//! `fixtures/restic-check` holds its real output for each case.

/// Stored bytes were read whole and are wrong.
const WRONG_CONTENT: [&str; 7] = [
    "ciphertext verification failed",
    // The file doesn't match the hash it is named after, on two reads.
    "invalid data returned",
    "wrong data returned, hash is",
    "unexpected pack id ",
    "pack header size does not match",
    "is not contained in index or position is incorrect",
    "index for pack contains gaps / overlapping blobs",
];

/// A backup names data that no index lists. restic stops before this check
/// unless it loaded every index.
const NOT_INDEXED: [&str; 2] = [" not found in repository", " not found in index"];

/// `locked` is false for a check that can't count on having the repository to
/// itself: it took no lock, or the same restore removed one, which can be the
/// lock of a computer with this one's name that is still working. Another
/// computer may then be cleaning up under it, so data that is gone proves nothing.
pub(crate) fn proves_damage(stderr: &str, locked: bool) -> bool {
    let mut read_failed = false;
    for line in stderr.lines().map(str::trim) {
        if line.is_empty() || not_a_failed_read(line) {
            continue;
        }
        // A lock holds nothing of the owner's.
        if line.contains("<lock/") {
            read_failed = true;
            continue;
        }
        if NOT_INDEXED.iter().any(|proof| line.ends_with(proof)) {
            if locked {
                return true;
            }
            continue;
        }
        if WRONG_CONTENT.iter().any(|proof| line.contains(proof))
            || line.contains("decompressing blob ") && line.contains(" failed: ")
            // Said of a folder listing only once it was read whole.
            || line.starts_with("tree ")
        {
            return true;
        }
        if let Some(pack) = line.strip_prefix("pack ") {
            // The storage listed this file with another size, or two indexes
            // disagree about it.
            if pack.contains(": unexpected file size: got ")
                || pack.contains(" has different data in indexes: ")
            {
                return true;
            }
            // restic says this of every file it didn't see, also when listing
            // them failed. It prints that failure first.
            if pack.ends_with(": does not exist") {
                if locked && !read_failed {
                    return true;
                }
                continue;
            }
        }
        read_failed = true;
    }
    false
}

/// The part of the backup, as "7/52", with the file that clean-up says is wrong.
/// `None` when it failed for another reason, or doesn't name a file. It names one
/// in three ways, and `fixtures/restic-cleanup` holds each. This only says where
/// to look: an outage can print some of these too.
pub(crate) fn part_to_look_at(stderr: &str) -> Option<String> {
    let mut missing = false;
    let mut name = None;
    for line in stderr.lines().map(str::trim) {
        if not_a_failed_read(line) {
            continue;
        }
        name = if let Some(short) = line.strip_prefix("pack ") {
            short.split_once(": calculated size ").map(|(name, _)| name)
        } else if let Some((said, rest)) = line.split_once(" from pack ") {
            let wrong = WRONG_CONTENT.iter().any(|proof| rest.contains(proof))
                || said.contains("decompressing blob ");
            rest.split_once(" failed: ")
                .filter(|_| wrong)
                .map(|(name, _)| name)
        } else {
            missing.then_some(line)
        };
        if name.is_some() {
            break;
        }
        missing = line.starts_with("The index references ")
            && line.ends_with(" which are missing from the repository:");
    }
    // Restic divides its files over the parts by their first byte.
    let first = u8::from_str_radix(name?.get(..2)?, 16).ok()?;
    Some(format!("{}/52", first % 52 + 1))
}

/// A read that failed and then worked or is about to be tried again, or a notice
/// about the check's own cache.
fn not_a_failed_read(line: &str) -> bool {
    line.contains(" returned error, retrying after ")
        || line.contains(" operation successful after ") && line.ends_with(" retries")
        || line.contains("check successful on second attempt")
        || line.contains(", disabling cache: ")
}

#[cfg(test)]
macro_rules! outputs {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_str!(concat!("../fixtures/restic-check/", $name, ".txt")))),*]
    };
}

#[cfg(test)]
mod tests {
    use super::{part_to_look_at, proves_damage};

    #[test]
    fn clean_up_names_the_file_that_is_wrong() {
        for (name, stderr, first) in [
            (
                "a changed file",
                include_str!("../fixtures/restic-cleanup/flipped-data.txt"),
                0xbd,
            ),
            (
                "a changed folder",
                include_str!("../fixtures/restic-cleanup/flipped-tree.txt"),
                0xa6,
            ),
            (
                "a short file",
                include_str!("../fixtures/restic-cleanup/short-pack.txt"),
                0x6a,
            ),
            (
                "a missing file",
                include_str!("../fixtures/restic-cleanup/missing-pack.txt"),
                0x0b,
            ),
        ] {
            let part = format!("{}/52", first % 52 + 1);
            assert_eq!(part_to_look_at(stderr), Some(part), "{name}");
        }
    }

    #[test]
    fn clean_up_that_failed_for_another_reason_names_no_file() {
        for stderr in [
            "",
            "unable to create lock in backend: repository is already locked by PID 7\n",
            "Fatal: decrypting blob <data/108ea9cc> from pack \n",
            "Fatal: load(<data/bdbf94b608>, 100, 0) from pack bdbf94b608 failed: connection reset by peer\n",
            "Fatal: load(<index/a1b2c3>): invalid data returned\n",
            "The index references 1 needed pack files which are missing from the repository:\n",
        ] {
            assert_eq!(part_to_look_at(stderr), None, "{stderr}");
        }
        for (name, stderr) in outputs!["outage-at-start", "outage-mid-check", "wrong-secret"] {
            assert_eq!(part_to_look_at(stderr), None, "{name}");
        }
    }

    #[test]
    fn real_damage_is_proved() {
        for (name, stderr) in outputs![
            "flipped-data",
            "flipped-tree",
            "flipped-index",
            "flipped-snapshot",
            "flipped-config",
            "short-pack",
            "missing-pack",
            "missing-index",
            "missing-pack-without-cache",
        ] {
            assert!(proves_damage(stderr, true), "{name}");
            // Storage that then went away undoes nothing.
            let outage = include_str!("../fixtures/restic-check/outage-mid-check.txt");
            assert!(proves_damage(&[stderr, outage].concat(), true), "{name}");
        }
    }

    #[test]
    fn an_outage_proves_nothing() {
        for (name, stderr) in outputs![
            "outage-at-start",
            "outage-mid-check",
            "outage-while-listing",
            "wrong-secret",
        ] {
            assert!(!proves_damage(stderr, true), "{name}");
        }
        assert!(!proves_damage("", true));
    }

    #[test]
    fn a_pack_that_read_correctly_the_second_time_is_intact() {
        let line = "check successful on second attempt, original error pack ab12 contains 1 \
                    errors: [blob cd34: ciphertext verification failed]\n\
                    Fatal: repository contains errors\n";
        assert!(!proves_damage(line, true));
    }

    /// Built from restic's own formats: no fixture could be made to print them.
    #[test]
    fn kinds_of_damage_that_are_hard_to_make_are_proved() {
        for line in [
            "pack ab12 contains 1 errors: [decompressing blob <data/cd34> from pack ab12 failed: \
             magic number mismatch]",
            "pack ab12 contains 1 errors: [index for pack contains gaps / overlapping blobs]",
            "pack ab12 has different data in indexes: {cd34 ef56}",
            "error for tree cd34:\n  tree cd34ef: file \"a.jpg\" has nil blob list",
            "error for tree cd34:\n  tree cd34ef: dir node \"b\" has no subtree",
            "error for tree cd34:\n  tree cd34ef: failed to decode tree cd34ef: unexpected EOF",
        ] {
            assert!(proves_damage(line, true), "{line}");
            assert!(proves_damage(line, false), "{line}");
        }
    }

    #[test]
    fn a_missing_file_counts_after_a_retry_that_worked() {
        let retry = "List(data) returned error, retrying after 1.2s: connection reset by peer\n";
        let worked = "List(data) operation successful after 1 retries\n";
        let failed = "List(data): connection reset by peer\n";
        let missing = "pack ab12: does not exist\n";
        assert!(proves_damage(&[retry, worked, missing].concat(), true));
        assert!(!proves_damage(&[retry, failed, missing].concat(), true));
    }

    #[test]
    fn without_a_lock_only_wrong_content_counts() {
        for (name, stderr) in outputs!["missing-pack", "missing-index"] {
            assert!(!proves_damage(stderr, false), "{name}");
        }
        for (name, stderr) in outputs!["flipped-data", "short-pack"] {
            assert!(proves_damage(stderr, false), "{name}");
        }
    }

    #[test]
    fn a_broken_lock_is_not_a_broken_backup() {
        let line = "Fatal: invalid lock file: LoadRaw(<lock/ab12cd34ef>): invalid data returned\n";
        assert!(!proves_damage(line, true));
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod native_tests {
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    use super::proves_damage;

    /// The phrases are restic's, so a new version may reword them. Run this with
    /// each one: `fixtures/restic-check` can't notice.
    #[test]
    #[ignore = "requires a native restic executable; set SOLSTONE_NATIVE_RESTIC and run explicitly"]
    fn the_bundled_restic_still_says_what_is_damaged() {
        let restic = std::env::var_os("SOLSTONE_NATIVE_RESTIC").expect("SOLSTONE_NATIVE_RESTIC");
        let run = |repo: &Path, args: &[&str]| {
            Command::new(&restic)
                .env("RESTIC_PASSWORD", "made-up")
                .args(["--no-cache", "-r"])
                .arg(repo)
                .args(args)
                .output()
                .unwrap()
        };
        let largest = |dir: std::path::PathBuf| {
            let mut found = vec![dir];
            let mut files = Vec::new();
            while let Some(dir) = found.pop() {
                for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
                    if entry.path().is_dir() {
                        found.push(entry.path());
                    } else {
                        files.push((entry.metadata().unwrap().len(), entry.path()));
                    }
                }
            }
            files.into_iter().max().unwrap().1
        };
        let rewrite = |path: &Path, bytes: Option<Vec<u8>>| {
            fs::remove_file(path).unwrap();
            if let Some(bytes) = bytes {
                fs::write(path, bytes).unwrap();
            }
        };
        for damage in ["none", "flipped", "short", "missing", "missing index"] {
            let temp = tempfile::tempdir().unwrap();
            let (source, repo) = (temp.path().join("source"), temp.path().join("repo"));
            fs::create_dir(&source).unwrap();
            let bytes = (0..400_000u32).flat_map(|n| n.wrapping_mul(2_654_435_761).to_le_bytes());
            fs::write(source.join("a"), bytes.collect::<Vec<_>>()).unwrap();
            assert!(run(&repo, &["init"]).status.success());
            assert!(
                run(&repo, &["backup", source.to_str().unwrap()])
                    .status
                    .success()
            );
            let pack = largest(repo.join("data"));
            let mut stored = fs::read(&pack).unwrap();
            match damage {
                "none" => {}
                "flipped" => {
                    let middle = stored.len() / 2;
                    stored[middle] ^= 1;
                    rewrite(&pack, Some(stored));
                }
                "short" => {
                    stored.truncate(stored.len() / 2);
                    rewrite(&pack, Some(stored));
                }
                "missing" => rewrite(&pack, None),
                _ => rewrite(&largest(repo.join("index")), None),
            }
            let check = run(&repo, &["check", "--read-data"]);
            let stderr = String::from_utf8_lossy(&check.stderr);
            assert_eq!(
                check.status.success(),
                damage == "none",
                "{damage}: {stderr}"
            );
            assert_eq!(
                proves_damage(&stderr, true),
                damage != "none",
                "{damage}: {stderr}"
            );
        }
    }
}
