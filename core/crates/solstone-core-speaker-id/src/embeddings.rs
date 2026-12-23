// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Reader for transcript embedding sidecars written by this crate.

use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use solstone_core_journal_io::zip2_name::Zip2NameFailure;
use solstone_core_npy::{NpyBlob, parse_npy, read_npy_header};

/// Embeddings paired with their statement IDs and durations in on-disk order.
#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddingsFile {
    pub statements: Vec<(i64, Vec<f32>)>,
    pub durations_s: Vec<f64>,
}

/// Failure while reading a present embeddings sidecar.
#[derive(Debug)]
pub enum EmbeddingsError {
    Io {
        path: PathBuf,
        detail: String,
    },
    /// The file is not a zip.
    NotZip(String),
    /// The zip's member names can't be trusted.
    Names(Zip2NameFailure),
    /// A member is there but won't unpack.
    Member(String),
    /// A member unpacks but doesn't hold the array it should.
    Invalid(String),
}

impl fmt::Display for EmbeddingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, detail } => write!(formatter, "{}: {detail}", path.display()),
            Self::Names(failure) => failure.fmt(formatter),
            Self::NotZip(detail) | Self::Member(detail) | Self::Invalid(detail) => {
                formatter.write_str(detail)
            }
        }
    }
}

impl Error for EmbeddingsError {}

const EMBEDDINGS_MEMBER: &str = "embeddings.npy";
const STATEMENT_IDS: &str = "statement_ids.npy";

/// The statement-ids member's name in embeddings files written before 2026-01-16.
const LEGACY_STATEMENT_IDS: &str = "segment_ids.npy";

/// The member every embeddings file has carried since the speaker model changed on 2026-04-24.
const ENCODER_MEMBER: &str = "encoder.npy";

/// Whether a recording's embeddings file was written by the speaker model the
/// journal retired on 2026-04-24.
///
/// Every writer since then records the model in an `encoder` member; files
/// from before it have none. The two models' vectors live in unrelated spaces,
/// so a vector from such a file is never compared with a current one. An absent
/// or unreadable file is not called retired: its readers already handle it.
/// The answer is remembered per file until the file changes.
pub fn from_retired_model(path: &Path) -> bool {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    #[cfg(unix)]
    type Stamp = (u64, u64, i64, i64, u64);
    #[cfg(windows)]
    type Stamp = solstone_core_journal_io::media::FileReadVersion;
    static SEEN: OnceLock<Mutex<HashMap<PathBuf, (Stamp, bool)>>> = OnceLock::new();
    #[cfg(unix)]
    let stamp = {
        use std::os::unix::fs::MetadataExt;
        let Ok(metadata) = std::fs::metadata(path) else {
            return false;
        };
        Some((
            metadata.dev(),
            metadata.ino(),
            metadata.ctime(),
            metadata.ctime_nsec(),
            metadata.len(),
        ))
    };
    #[cfg(windows)]
    let stamp = solstone_core_journal_io::media::cacheable_file_version(path);
    let seen = SEEN.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(stamp) = stamp
        && let Some((known, retired)) = seen.lock().ok().and_then(|seen| seen.get(path).copied())
        && known == stamp
    {
        return retired;
    }
    let retired = File::open(path)
        .ok()
        .and_then(|file| ZipArchive::new(file).ok())
        .and_then(|archive| crate::zip_names::prove_open_zip(archive).ok())
        .is_some_and(|(_, names)| !names.iter().any(|name| name == ENCODER_MEMBER));
    #[cfg(windows)]
    let stamp = stamp.filter(|before| {
        Some(*before) == solstone_core_journal_io::media::cacheable_file_version(path)
    });
    if let Some(stamp) = stamp
        && let Ok(mut seen) = seen.lock()
    {
        seen.insert(path.to_path_buf(), (stamp, retired));
    }
    retired
}

/// Load one embeddings sidecar, treating an absent file or required member as absent data.
pub fn load_embeddings_file(path: &Path) -> Result<Option<EmbeddingsFile>, EmbeddingsError> {
    let Some((mut archive, names)) = open_sidecar(path)? else {
        return Ok(None);
    };
    let Some(embedding_bytes) = optional_member(&mut archive, &names, EMBEDDINGS_MEMBER)? else {
        return Ok(None);
    };
    let Some(statement_id_bytes) = statement_ids_member(&mut archive, &names)? else {
        return Ok(None);
    };
    let embeddings =
        parse_npy(&embedding_bytes).map_err(|error| EmbeddingsError::Invalid(error.to_string()))?;
    let statement_ids = parse_npy(&statement_id_bytes)
        .map_err(|error| EmbeddingsError::Invalid(error.to_string()))?;
    let rows = f32_rows(&embeddings)?;
    let ids = i32_vector(&statement_ids)?;
    if rows.len() != ids.len() {
        return Err(EmbeddingsError::Invalid(
            "embeddings and statement_ids row counts differ".to_owned(),
        ));
    }
    let statement_count = rows.len();
    let durations_s =
        if let Some(duration_bytes) = optional_member(&mut archive, &names, "durations_s.npy")? {
            if let Ok(blob) = parse_npy(&duration_bytes) {
                if blob.descr == "<f4" && !blob.fortran_order && blob.shape.len() == 1 {
                    let parsed = blob
                        .payload
                        .chunks_exact(4)
                        .map(|bytes| {
                            f32::from_le_bytes(bytes.try_into().expect("four-byte chunk")) as f64
                        })
                        .collect::<Vec<_>>();
                    let mut durations = Vec::with_capacity(statement_count);
                    for i in 0..statement_count {
                        durations.push(parsed.get(i).copied().unwrap_or(0.0));
                    }
                    durations
                } else {
                    vec![0.0; statement_count]
                }
            } else {
                vec![0.0; statement_count]
            }
        } else {
            vec![0.0; statement_count]
        };
    Ok(Some(EmbeddingsFile {
        statements: ids
            .into_iter()
            .zip(rows)
            .map(|(id, embedding)| (i64::from(id), embedding))
            .collect(),
        durations_s,
    }))
}

/// The statement IDs [`load_embeddings_file`] would pair with embeddings,
/// without unpacking the embeddings.
pub fn load_statement_ids(path: &Path) -> Result<Option<Vec<i64>>, EmbeddingsError> {
    let Some((mut archive, names)) = open_sidecar(path)? else {
        return Ok(None);
    };
    if member_index(&names, EMBEDDINGS_MEMBER).is_none() {
        return Ok(None);
    }
    let Some(bytes) = statement_ids_member(&mut archive, &names)? else {
        return Ok(None);
    };
    let blob = parse_npy(&bytes).map_err(|error| EmbeddingsError::Invalid(error.to_string()))?;
    Ok(Some(
        i32_vector(&blob)?.into_iter().map(i64::from).collect(),
    ))
}

/// How many embeddings a sidecar holds, read from the member's header alone, so
/// counting every recording's never unpacks a payload.
pub fn count_embedding_rows(path: &Path) -> Result<Option<usize>, EmbeddingsError> {
    let Some((mut archive, names)) = open_sidecar(path)? else {
        return Ok(None);
    };
    let Some(index) = member_index(&names, EMBEDDINGS_MEMBER) else {
        return Ok(None);
    };
    if statement_ids_index(&names).is_none() {
        return Ok(None);
    }
    let mut member = archive
        .by_index(index)
        .map_err(|error| EmbeddingsError::Member(error.to_string()))?;
    let size = member.size();
    let header = read_npy_header(&mut member)
        .map_err(|error| EmbeddingsError::Invalid(error.to_string()))?;
    check_embeddings(&header.descr, header.fortran_order, &header.shape)?;
    let whole = header
        .header_end
        .checked_add(header.payload_len)
        .and_then(|len| u64::try_from(len).ok());
    if whole != Some(size) {
        return Err(EmbeddingsError::Invalid(
            "embeddings.npy is not the length its header gives".to_owned(),
        ));
    }
    Ok(Some(header.shape[0]))
}

/// An open sidecar and its members' proved names, in index order.
type Sidecar = (ZipArchive<File>, Vec<String>);

/// Open a sidecar and prove its member names. An absent file is absent data.
fn open_sidecar(path: &Path) -> Result<Option<Sidecar>, EmbeddingsError> {
    if !path.exists() {
        return Ok(None);
    }
    let file = File::open(path).map_err(|error| EmbeddingsError::Io {
        path: path.to_path_buf(),
        detail: error.to_string(),
    })?;
    let archive =
        ZipArchive::new(file).map_err(|error| EmbeddingsError::NotZip(error.to_string()))?;
    crate::zip_names::prove_open_zip(archive)
        .map(Some)
        .map_err(EmbeddingsError::Names)
}

fn member_index(names: &[String], name: &str) -> Option<usize> {
    names.iter().position(|proved| proved == name)
}

/// Files written before 2026-01-16 name the same ids `segment_ids`.
fn statement_ids_index(names: &[String]) -> Option<usize> {
    member_index(names, STATEMENT_IDS).or_else(|| member_index(names, LEGACY_STATEMENT_IDS))
}

fn statement_ids_member(
    archive: &mut ZipArchive<File>,
    names: &[String],
) -> Result<Option<Vec<u8>>, EmbeddingsError> {
    statement_ids_index(names)
        .map(|index| unpack(archive, index))
        .transpose()
}

fn optional_member(
    archive: &mut ZipArchive<File>,
    names: &[String],
    name: &str,
) -> Result<Option<Vec<u8>>, EmbeddingsError> {
    member_index(names, name)
        .map(|index| unpack(archive, index))
        .transpose()
}

fn unpack(archive: &mut ZipArchive<File>, index: usize) -> Result<Vec<u8>, EmbeddingsError> {
    let mut member = archive
        .by_index(index)
        .map_err(|error| EmbeddingsError::Member(error.to_string()))?;
    let mut bytes = Vec::new();
    member
        .read_to_end(&mut bytes)
        .map_err(|error| EmbeddingsError::Member(error.to_string()))?;
    Ok(bytes)
}

fn check_embeddings(
    descr: &str,
    fortran_order: bool,
    shape: &[usize],
) -> Result<(), EmbeddingsError> {
    if descr != "<f4" || fortran_order || shape.len() != 2 || shape[1] != 256 {
        return Err(EmbeddingsError::Invalid(
            "embeddings.npy must be a C-order (rows, 256) <f4 array".to_owned(),
        ));
    }
    Ok(())
}

fn f32_rows(blob: &NpyBlob<'_>) -> Result<Vec<Vec<f32>>, EmbeddingsError> {
    check_embeddings(&blob.descr, blob.fortran_order, &blob.shape)?;
    Ok(blob
        .payload
        .chunks_exact(4 * 256)
        .map(|row| {
            row.chunks_exact(4)
                .map(|bytes| f32::from_le_bytes(bytes.try_into().expect("four-byte chunk")))
                .collect()
        })
        .collect())
}

fn i32_vector(blob: &NpyBlob<'_>) -> Result<Vec<i32>, EmbeddingsError> {
    if blob.descr != "<i4" || blob.fortran_order || blob.shape.len() != 1 {
        return Err(EmbeddingsError::Invalid(
            "statement_ids.npy must be a C-order one-dimensional <i4 array".to_owned(),
        ));
    }
    Ok(blob
        .payload
        .chunks_exact(4)
        .map(|bytes| i32::from_le_bytes(bytes.try_into().expect("four-byte chunk")))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    static TEST_SEQ: AtomicUsize = AtomicUsize::new(0);

    struct TempTestDir(PathBuf);
    impl TempTestDir {
        fn new() -> Self {
            let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = PathBuf::from("/var/tmp").join(format!(
                "solstone-embeddings-test-{}-{seq}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp dir");
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_test_npz(dir: &TempTestDir, durations: Option<Vec<f32>>) -> PathBuf {
        let payload_path = dir.path().join("payload.f32");
        let mut raw_bytes = Vec::new();
        for _ in 0..2 {
            for col in 0..256 {
                raw_bytes.extend_from_slice(&(col as f32).to_le_bytes());
            }
        }
        fs::write(&payload_path, raw_bytes).unwrap();
        let npz_path = dir.path().join("segment.npz");
        let dur_val = match durations {
            Some(d) => serde_json::json!(d),
            None => serde_json::json!([1.25, 2.5]),
        };
        let request = serde_json::json!({
            "schema": "solstone-speaker-transcript-write-request-v1",
            "output": {
                "jsonl_path": dir.path().join("segment.jsonl"),
                "npz_path": npz_path,
                "redo": true,
            },
            "base_time_us_of_day": 100_000_u64,
            "source": "audio",
            "statements": [
                {"id": 1, "start_offset_us": 0, "text": "one"},
                {"id": 2, "start_offset_us": 1_000_000, "text": "two"},
            ],
            "header": {"raw": "audio.wav", "model": "model", "device": "cpu", "compute_type": "int8"},
            "embeddings": {
                "payload_path": payload_path,
                "payload_format": "raw-f32le-row-major-v1",
                "dtype": "float32-le",
                "shape": [2, 256],
                "byte_count": 2 * 256 * 4,
                "statement_ids": [1, 2],
                "durations_s": dur_val,
                "encoder": "test-encoder",
            }
        });
        crate::writer::write_request(serde_json::to_vec(&request).unwrap().as_slice()).unwrap();
        npz_path
    }

    #[test]
    fn writer_produced_npz_round_trips_durations_and_statements() {
        let dir = TempTestDir::new();
        let npz_path = write_test_npz(&dir, Some(vec![1.5, 3.25]));
        let file = load_embeddings_file(&npz_path).unwrap().expect("loaded");
        assert_eq!(file.statements.len(), 2);
        assert_eq!(file.statements[0].0, 1);
        assert_eq!(file.statements[1].0, 2);
        assert_eq!(file.durations_s, vec![1.5, 3.25]);
    }

    #[test]
    fn missing_durations_member_yields_zero_durations() {
        let dir = TempTestDir::new();
        let npz_path = write_test_npz(&dir, Some(vec![1.5, 3.25]));
        // Re-pack the archive omitting durations_s.npy
        let file = File::open(&npz_path).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let mut members = Vec::new();
        for i in 0..archive.len() {
            let mut member = archive.by_index(i).unwrap();
            if member.name().unwrap() != "durations_s.npy" {
                let mut data = Vec::new();
                member.read_to_end(&mut data).unwrap();
                members.push((member.name().unwrap().into_owned(), data));
            }
        }
        let stripped_path = dir.path().join("stripped.npz");
        let dest = File::create(&stripped_path).unwrap();
        let mut zip_writer = ZipWriter::new(dest);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, data) in members {
            zip_writer.start_file(name, options).unwrap();
            zip_writer.write_all(&data).unwrap();
        }
        zip_writer.finish().unwrap();

        let file = load_embeddings_file(&stripped_path)
            .unwrap()
            .expect("loaded");
        assert_eq!(file.statements.len(), 2);
        assert_eq!(file.durations_s, vec![0.0, 0.0]);
    }

    #[test]
    fn a_file_from_before_2026_01_16_reads_its_segment_ids_as_statement_ids() {
        let dir = TempTestDir::new();
        let rows = (0..2 * 256).map(|v| v as f32).collect::<Vec<_>>();
        let legacy_path = dir.path().join("legacy.npz");
        let mut zip_writer = ZipWriter::new(File::create(&legacy_path).unwrap());
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, data) in [
            (
                "embeddings.npy",
                solstone_core_npy::write_npy(
                    "<f4",
                    "(2, 256)",
                    &rows
                        .iter()
                        .flat_map(|v| v.to_le_bytes())
                        .collect::<Vec<_>>(),
                ),
            ),
            (
                LEGACY_STATEMENT_IDS,
                solstone_core_npy::write_npy(
                    "<i4",
                    "(2,)",
                    &[3_i32, 4]
                        .iter()
                        .flat_map(|v| v.to_le_bytes())
                        .collect::<Vec<_>>(),
                ),
            ),
        ] {
            zip_writer.start_file(name, options).unwrap();
            zip_writer.write_all(&data).unwrap();
        }
        zip_writer.finish().unwrap();

        let file = load_embeddings_file(&legacy_path).unwrap().expect("loaded");
        assert_eq!(
            file.statements
                .iter()
                .map(|(id, _)| *id)
                .collect::<Vec<_>>(),
            vec![3, 4]
        );
        assert_eq!(file.statements[1].1[0], 256.0);
    }

    #[test]
    fn shorter_durations_member_pads_with_zeros() {
        let dir = TempTestDir::new();
        let npz_path = write_test_npz(&dir, Some(vec![1.5, 3.25]));
        // Re-pack with a 1-element durations_s.npy (<f4)
        let file = File::open(&npz_path).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let mut members = Vec::new();
        for i in 0..archive.len() {
            let mut member = archive.by_index(i).unwrap();
            let name = member.name().unwrap().into_owned();
            let mut data = Vec::new();
            member.read_to_end(&mut data).unwrap();
            if name == "durations_s.npy" {
                let single_dur =
                    solstone_core_npy::write_npy("<f4", "(1,)", &4.5_f32.to_le_bytes());
                members.push((name, single_dur));
            } else {
                members.push((name, data));
            }
        }
        let custom_path = dir.path().join("custom.npz");
        let dest = File::create(&custom_path).unwrap();
        let mut zip_writer = ZipWriter::new(dest);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, data) in members {
            zip_writer.start_file(name, options).unwrap();
            zip_writer.write_all(&data).unwrap();
        }
        zip_writer.finish().unwrap();

        let file = load_embeddings_file(&custom_path).unwrap().expect("loaded");
        assert_eq!(file.statements.len(), 2);
        assert_eq!(file.durations_s, vec![4.5, 0.0]);
    }

    #[test]
    fn wrong_dtype_durations_member_yields_zero_durations() {
        let dir = TempTestDir::new();
        let npz_path = write_test_npz(&dir, Some(vec![1.5, 3.25]));
        // Re-pack with an <i4 durations_s.npy
        let file = File::open(&npz_path).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let mut members = Vec::new();
        for i in 0..archive.len() {
            let mut member = archive.by_index(i).unwrap();
            let name = member.name().unwrap().into_owned();
            let mut data = Vec::new();
            member.read_to_end(&mut data).unwrap();
            if name == "durations_s.npy" {
                let wrong_dtype =
                    solstone_core_npy::write_npy("<i4", "(2,)", &[1, 2, 3, 4, 5, 6, 7, 8]);
                members.push((name, wrong_dtype));
            } else {
                members.push((name, data));
            }
        }
        let custom_path = dir.path().join("wrong_dtype.npz");
        let dest = File::create(&custom_path).unwrap();
        let mut zip_writer = ZipWriter::new(dest);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, data) in members {
            zip_writer.start_file(name, options).unwrap();
            zip_writer.write_all(&data).unwrap();
        }
        zip_writer.finish().unwrap();

        let file = load_embeddings_file(&custom_path).unwrap().expect("loaded");
        assert_eq!(file.statements.len(), 2);
        assert_eq!(file.durations_s, vec![0.0, 0.0]);
    }

    #[test]
    fn a_file_without_an_encoder_member_is_from_the_retired_model() {
        let dir = TempTestDir::new();
        let current = write_test_npz(&dir, None);
        assert!(!from_retired_model(&current));

        let legacy = dir.path().join("legacy.npz");
        let mut writer = ZipWriter::new(fs::File::create(&legacy).unwrap());
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for (name, bytes) in [
            (
                "embeddings.npy",
                solstone_core_npy::write_npy("<f4", "(1, 256)", &[0_u8; 1024]),
            ),
            (
                "statement_ids.npy",
                solstone_core_npy::write_npy("<i4", "(1,)", &1_i32.to_le_bytes()),
            ),
        ] {
            writer.start_file(name, options).unwrap();
            writer.write_all(&bytes).unwrap();
        }
        writer.finish().unwrap();
        assert!(from_retired_model(&legacy));
        // The file still loads for every reader that only needs its lines.
        assert!(load_embeddings_file(&legacy).unwrap().is_some());

        // A file rewritten in place by the current model is read again.
        fs::copy(&current, &legacy).unwrap();
        assert!(!from_retired_model(&legacy));

        assert!(!from_retired_model(&dir.path().join("absent.npz")));
        let broken = dir.path().join("broken.npz");
        fs::write(&broken, b"not a zip").unwrap();
        assert!(!from_retired_model(&broken));
    }

    #[test]
    fn load_embeddings_file_refuses_collision_and_unproved() {
        let dir = TempTestDir::new();
        let ok = write_test_npz(&dir, None);
        load_embeddings_file(&ok).unwrap().expect("literal success");

        let collision = dir.path().join("collision.npz");
        fs::write(
            &collision,
            crate::zip_names::fixtures::colliding("embeddings.npy", b"x"),
        )
        .unwrap();
        assert!(matches!(
            load_embeddings_file(&collision),
            Err(EmbeddingsError::Names(_))
        ));
    }

    /// A sidecar of two embeddings, as stored members, with one replaced or removed.
    fn members(change: Option<(&'static str, Option<Vec<u8>>)>) -> Vec<(&'static str, Vec<u8>)> {
        let npy = solstone_core_npy::write_npy;
        let mut members = vec![
            (EMBEDDINGS_MEMBER, npy("<f4", "(2, 256)", &[0; 2 * 256 * 4])),
            (STATEMENT_IDS, npy("<i4", "(2,)", &[7, 0, 0, 0, 9, 0, 0, 0])),
            ("durations_s.npy", npy("<f4", "(2,)", &[0; 8])),
        ];
        if let Some((name, bytes)) = change {
            members.retain(|member| member.0 != name);
            members.extend(bytes.map(|bytes| (name, bytes)));
        }
        members
    }

    fn write_members(path: &Path, members: &[(&'static str, Vec<u8>)]) {
        let mut writer = ZipWriter::new(File::create(path).unwrap());
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for (name, bytes) in members {
            writer.start_file(*name, options).unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap();
    }

    fn change_last_byte_of(path: &Path, name: &str) {
        let last = {
            let mut archive = ZipArchive::new(File::open(path).unwrap()).unwrap();
            let member = archive.by_name(name).unwrap();
            member.data_start().unwrap() + member.compressed_size() - 1
        };
        let mut bytes = fs::read(path).unwrap();
        bytes[usize::try_from(last).unwrap()] ^= 1;
        fs::write(path, bytes).unwrap();
    }

    /// What each reader makes of the file, in a word.
    fn read_three_ways(path: &Path) -> [String; 3] {
        fn word<T>(read: Result<Option<T>, EmbeddingsError>, value: fn(T) -> String) -> String {
            match read {
                Ok(Some(read)) => value(read),
                Ok(None) => "none".to_owned(),
                Err(EmbeddingsError::Io { .. }) => "io".to_owned(),
                Err(EmbeddingsError::NotZip(_)) => "not a zip".to_owned(),
                Err(EmbeddingsError::Names(_)) => "names".to_owned(),
                Err(EmbeddingsError::Member(_)) => "member".to_owned(),
                Err(EmbeddingsError::Invalid(_)) => "invalid".to_owned(),
            }
        }
        [
            word(load_embeddings_file(path), |file| {
                format!(
                    "{:?}",
                    file.statements.iter().map(|row| row.0).collect::<Vec<_>>()
                )
            }),
            word(load_statement_ids(path), |ids| format!("{ids:?}")),
            word(count_embedding_rows(path), |rows| rows.to_string()),
        ]
    }

    #[test]
    fn the_ids_and_the_count_agree_with_the_full_reader_or_never_unpacked_the_damage() {
        let dir = TempTestDir::new();
        let path = dir.path().join("audio.npz");
        assert_eq!(read_three_ways(&path), ["none", "none", "none"]);

        let npy = solstone_core_npy::write_npy;
        for (change, expected) in [
            (None, ["[7, 9]", "[7, 9]", "2"]),
            (Some((EMBEDDINGS_MEMBER, None)), ["none", "none", "none"]),
            (Some((STATEMENT_IDS, None)), ["none", "none", "none"]),
            (
                Some((STATEMENT_IDS, Some(npy("<i8", "(2,)", &[0; 16])))),
                ["invalid", "invalid", "2"],
            ),
            (
                Some((EMBEDDINGS_MEMBER, Some(npy("<f4", "(2, 128)", &[0; 1024])))),
                ["invalid", "[7, 9]", "invalid"],
            ),
            (
                Some((EMBEDDINGS_MEMBER, Some(npy("<f8", "(2, 256)", &[0; 4096])))),
                ["invalid", "[7, 9]", "invalid"],
            ),
            // Three vectors by the header, two in the member.
            (
                Some((EMBEDDINGS_MEMBER, Some(npy("<f4", "(3, 256)", &[0; 2048])))),
                ["invalid", "[7, 9]", "invalid"],
            ),
        ] {
            let shown = format!("{:?}", change.as_ref().map(|(name, _)| name));
            write_members(&path, &members(change));
            assert_eq!(read_three_ways(&path), expected, "{shown}");
        }

        let mut legacy = members(None);
        legacy[1].0 = LEGACY_STATEMENT_IDS;
        write_members(&path, &legacy);
        assert_eq!(read_three_ways(&path), ["[7, 9]", "[7, 9]", "2"]);

        for (name, expected) in [
            (EMBEDDINGS_MEMBER, ["member", "[7, 9]", "2"]),
            (STATEMENT_IDS, ["member", "member", "2"]),
            ("durations_s.npy", ["member", "[7, 9]", "2"]),
        ] {
            write_members(&path, &members(None));
            change_last_byte_of(&path, name);
            assert_eq!(read_three_ways(&path), expected, "{name}");
        }

        fs::write(&path, b"not a zip").unwrap();
        assert_eq!(read_three_ways(&path), ["not a zip"; 3]);
        let untrusted = crate::zip_names::fixtures::colliding(EMBEDDINGS_MEMBER, b"x");
        fs::write(&path, untrusted).unwrap();
        assert_eq!(read_three_ways(&path), ["names"; 3]);
    }
}
