// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the speakers pages make of a voice file they can't read. The files
//! themselves are opened by the crates that write them.

use std::path::Path;

use serde_json::Value;
use solstone_core_entity::{VoiceprintArchive, VoiceprintNpzError, VoiceprintOperationError};
use solstone_core_journal_io::zip2_name::Zip2NameFailure;
use solstone_core_speaker_id::embeddings::EmbeddingsError;
use solstone_core_speaker_resolve::owner_centroid::{
    OwnerCentroid, OwnerCentroidError, load_owner_centroid_file,
};

/// A read of a recording's voice file, as the pages answer it. Untrusted
/// member names and a member that won't unpack fail the page; anything else
/// that can't be read is no voice data.
pub(crate) fn recording_for_read<T>(
    loaded: Result<Option<T>, EmbeddingsError>,
) -> Result<Option<T>, Zip2NameFailure> {
    match loaded {
        Ok(file) => Ok(file),
        Err(EmbeddingsError::Names(failure)) => Err(failure),
        Err(EmbeddingsError::Member(detail)) => Err(Zip2NameFailure::Unreadable {
            detail: detail.into(),
        }),
        Err(
            EmbeddingsError::Io { .. } | EmbeddingsError::NotZip(_) | EmbeddingsError::Invalid(_),
        ) => Ok(None),
    }
}

/// The owner's saved voice, with the values a page shows for the fields older
/// files lack. A voice matching would refuse is no saved voice here either;
/// only untrusted member names fail the page.
pub(crate) fn owner_voice_for_read(path: &Path) -> Result<Option<OwnerCentroid>, Zip2NameFailure> {
    match load_owner_centroid_file(path) {
        Ok(voice) => Ok(voice.map(|mut voice| {
            voice.last_refreshed_at.get_or_insert_default();
            voice
                .evidence_tier
                .get_or_insert_with(|| "standard".to_owned());
            voice
        })),
        Err(OwnerCentroidError::Names(failure)) => Err(failure),
        Err(error) => {
            log::warn!("the owner's saved voice can't be read: {error}");
            Ok(None)
        }
    }
}

/// A person's saved voice samples. Only untrusted member names fail the page;
/// any other unreadable file is logged and read as no samples.
pub(crate) fn entity_voiceprints_for_read(
    root: &Path,
    entity_id: &str,
) -> Result<Option<VoiceprintArchive>, Zip2NameFailure> {
    readable(
        entity_id,
        solstone_core_entity::try_load_entity_voiceprints_file(root, entity_id),
    )
}

/// As [`entity_voiceprints_for_read`], for a caller that already holds the
/// entity's folder from one read of every entity.
pub(crate) fn entity_folder_voiceprints_for_read(
    root: &Path,
    folder: &str,
) -> Result<Option<VoiceprintArchive>, Zip2NameFailure> {
    readable(
        folder,
        solstone_core_entity::try_load_entity_voiceprints_in_dir(root, folder),
    )
}

fn readable(
    entity: &str,
    loaded: Result<Option<VoiceprintArchive>, VoiceprintOperationError>,
) -> Result<Option<VoiceprintArchive>, Zip2NameFailure> {
    match loaded {
        Ok(archive) => Ok(archive),
        Err(VoiceprintOperationError::Npz(VoiceprintNpzError::NameProof(failure))) => Err(failure),
        Err(error) => {
            log::warn!("saved voice samples for {entity} can't be read: {error}");
            Ok(None)
        }
    }
}

/// The JSON rows that describe a person's samples.
pub(crate) fn sample_rows(archive: &VoiceprintArchive) -> Vec<Value> {
    archive
        .metadata
        .iter()
        .filter_map(|row| serde_json::from_str(row).ok())
        .collect()
}

/// A person's samples, one vector each.
pub(crate) fn sample_vectors(archive: &VoiceprintArchive) -> Vec<Vec<f32>> {
    archive
        .embeddings
        .chunks_exact(256)
        .map(<[f32]>::to_vec)
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use solstone_core_journal_io::zip2_name::crc32_ieee;

    pub(crate) fn colliding(name: &str, data: &[u8]) -> Vec<u8> {
        const UTF8_FLAG: u16 = 1 << 11;
        let flagged = "é".as_bytes();
        stored_zip(&[
            (name.as_bytes(), UTF8_FLAG, &[], data),
            (&[0x82], 0, &[], b"a"),
            (flagged, UTF8_FLAG, &[], b"b"),
        ])
    }

    type ZipMember<'a> = (&'a [u8], u16, &'a [u8], &'a [u8]);

    fn stored_zip(members: &[ZipMember<'_>]) -> Vec<u8> {
        let mut local = Vec::new();
        let mut offsets = Vec::new();
        for (name, flags, _extra, data) in members {
            offsets.push(local.len() as u32);
            let crc = crc32_ieee(data);
            let size = data.len() as u32;
            local.extend_from_slice(b"PK\x03\x04");
            local.extend_from_slice(&20_u16.to_le_bytes());
            local.extend_from_slice(&flags.to_le_bytes());
            local.extend_from_slice(&[0; 6]);
            local.extend_from_slice(&crc.to_le_bytes());
            local.extend_from_slice(&size.to_le_bytes());
            local.extend_from_slice(&size.to_le_bytes());
            local.extend_from_slice(&(name.len() as u16).to_le_bytes());
            local.extend_from_slice(&0_u16.to_le_bytes());
            local.extend_from_slice(name);
            local.extend_from_slice(data);
        }
        let cd_start = local.len() as u32;
        let mut central = Vec::new();
        for (index, (name, flags, extra, data)) in members.iter().enumerate() {
            let crc = crc32_ieee(data);
            let size = data.len() as u32;
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&20_u16.to_le_bytes());
            central.extend_from_slice(&20_u16.to_le_bytes());
            central.extend_from_slice(&flags.to_le_bytes());
            central.extend_from_slice(&[0; 6]);
            central.extend_from_slice(&crc.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&(extra.len() as u16).to_le_bytes());
            central.extend_from_slice(&0_u16.to_le_bytes());
            central.extend_from_slice(&0_u16.to_le_bytes());
            central.extend_from_slice(&0_u16.to_le_bytes());
            central.extend_from_slice(&0_u32.to_le_bytes());
            central.extend_from_slice(&offsets[index].to_le_bytes());
            central.extend_from_slice(name);
            central.extend_from_slice(extra);
        }
        let mut bytes = local;
        bytes.extend_from_slice(&central);
        let count = members.len() as u16;
        bytes.extend_from_slice(b"PK\x05\x06");
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(&(central.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&cd_start.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes
    }
}
