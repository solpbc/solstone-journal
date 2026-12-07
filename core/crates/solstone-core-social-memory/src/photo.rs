// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{
    links::Error,
    space::{Session, SpaceError},
    store,
};
use image::{DynamicImage, ImageDecoder, ImageError, ImageReader, codecs::jpeg::JpegEncoder};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_facets::HydratedMedia;
use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};
use solstone_core_oauth::atproto_client::XrpcBody;
use std::{collections::BTreeMap, io::Cursor, path::Path};

pub const MAX_JPEG: usize = 2 * 1024 * 1024;

/// Raw codec, SHA-256 multihash, CIDv1.
pub fn raw_cid(bytes: &[u8]) -> String {
    let hash = cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(bytes))
        .expect("32-byte digest");
    cid::Cid::new_v1(0x55, hash).to_string()
}

fn jpeg(bytes: &[u8]) -> Result<Option<(Vec<u8>, u32, u32)>, Error> {
    let error = Error(
        400,
        "journal.window.facets.experiences.error.prepare.photo.sharing",
    );
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| error)?;
    if reader.format().is_none() {
        return Ok(None);
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(192 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = match reader.into_decoder() {
        Ok(decoder) => decoder,
        Err(ImageError::Unsupported(_)) => return Ok(None),
        Err(_) => return Err(error),
    };
    let orientation = decoder.orientation().map_err(|_| error)?;
    let mut pixels = DynamicImage::from_decoder(decoder).map_err(|_| error)?;
    pixels.apply_orientation(orientation);
    for edge in [2048, 1440, 960] {
        let thumb = if pixels.width() > edge || pixels.height() > edge {
            pixels.thumbnail(edge, edge).to_rgb8()
        } else {
            pixels.to_rgb8()
        };
        let mut output = Vec::new();
        JpegEncoder::new_with_quality(&mut output, 84)
            .encode_image(&thumb)
            .map_err(|_| error)?;
        if output.len() <= MAX_JPEG {
            return Ok(Some((output, thumb.width(), thumb.height())));
        }
    }
    Err(error)
}

/// Blobs are reusable only in the same owner's repository on the same host and
/// only after a successful record write binds them. Unbound uploads may expire
/// on the host.
pub struct Uploads {
    record: String,
    can_upload: bool,
    bound: BTreeMap<String, BTreeMap<String, Value>>,
    acquired: BTreeMap<String, Value>,
}

impl Uploads {
    pub fn load(
        journal: &Path,
        space: &str,
        rkey: &str,
        owner: &str,
        pds: &str,
    ) -> Result<Self, store::StoreError> {
        Ok(Self {
            can_upload: crate::cli::photo_grant(journal, owner),
            record: format!("{owner}|{pds}|{space}/{rkey}"),
            bound: store::read(&journal.join("social/sent/blob-cache.json"))?.unwrap_or_default(),
            acquired: BTreeMap::new(),
        })
    }

    pub fn forget_space(journal: &Path, space: &str) -> Result<(), store::StoreError> {
        let path = journal.join("social/sent/blob-cache.json");
        let Some(mut cache) = store::read::<BTreeMap<String, BTreeMap<String, Value>>>(&path)?
        else {
            return Ok(());
        };
        let legacy_prefix = format!("{space}/");
        let scoped_marker = format!("|{space}/");
        let before = cache.len();
        cache.retain(|record, _| {
            !record.starts_with(&legacy_prefix) && !record.contains(&scoped_marker)
        });
        if cache.len() != before {
            store::write(&path, &cache)?;
        }
        Ok(())
    }

    pub fn photo(
        &mut self,
        journal: &Path,
        session: &Session<'_>,
        media: &HydratedMedia,
    ) -> Result<Option<Value>, Error> {
        if !self.can_upload {
            return Ok(None);
        }
        let Some(url) = &media.image_url else {
            return Ok(None);
        };
        let Some(name) = url
            .strip_prefix("/app/transcripts/api/serve_file/")
            .and_then(|s| s.rsplit('/').next())
        else {
            return Ok(None);
        };
        if !matches!(
            name,
            "original.jpg"
                | "original.jpeg"
                | "original.png"
                | "original.webp"
                | "original.screenshot.png"
                | "original.screenshot.jpg"
                | "image.jpg"
                | "image.png"
        ) {
            return Ok(None);
        }
        let Some(dir) = solstone_core_segment::live_segment_dir(
            journal,
            &media.day,
            &media.stream,
            &media.segment,
        ) else {
            return Ok(None);
        };
        if solstone_core_segment::photo_observation::private_library_photo_segment(&dir) {
            return Ok(None);
        }
        let file = dir.join(name);
        let err = Error(
            500,
            "journal.window.facets.experiences.error.read.selected.photo",
        );
        let root = JournalRoot::open(journal).map_err(|_| err)?;
        let Some(source) = read_relative_file_bounded(
            &root,
            file.strip_prefix(journal).map_err(|_| err)?,
            64 * 1024 * 1024,
        )
        .map_err(|_| err)?
        else {
            return Ok(None);
        };
        let Some((bytes, w, h)) = jpeg(&source.bytes)? else {
            return Ok(None);
        };
        let cid = raw_cid(&bytes);
        let key = cid.clone();
        let blob = match self
            .acquired
            .get(&key)
            .or_else(|| self.bound.get(&self.record).and_then(|row| row.get(&key)))
        {
            Some(blob) => blob.clone(),
            None => {
                let body = session.call(
                    "com.atproto.repo.uploadBlob",
                    XrpcBody::Bytes("image/jpeg", &bytes),
                );
                let blob = match body {
                    Ok(body) => body["blob"].clone(),
                    Err(SpaceError::Rejected { status: 401, .. }) => {
                        return Err(Error(
                            401,
                            "journal.window.facets.experiences.error.sign.atmosphere.account.make.change",
                        ));
                    }
                    Err(SpaceError::Rejected {
                        status: 403 | 404 | 501,
                        ..
                    }) => return Ok(None),
                    Err(_) => {
                        return Err(Error(
                            502,
                            "journal.window.facets.experiences.error.confirm.photo.reached.account.host",
                        ));
                    }
                };
                if blob["$type"] != "blob"
                    || blob["ref"]["$link"] != cid
                    || blob["mimeType"] != "image/jpeg"
                    || blob["size"].as_u64() != Some(bytes.len() as u64)
                {
                    return Err(Error(
                        502,
                        "journal.window.facets.experiences.error.account.host.returned.different.photo",
                    ));
                }
                blob
            }
        };
        self.acquired.insert(key, blob.clone());
        let mut encoded = json!({
            "$type": "app.solstone.memory.defs#image",
            "mimeType": "image/jpeg",
            "aspectRatio": {"width": w, "height": h},
            "blob": blob,
        });
        if let Some(alt) = crate::experience::truncate_text(&media.caption, 2000, 20_000) {
            encoded["alt"] = alt.into();
        }
        Ok(Some(encoded))
    }

    pub fn bind(mut self, journal: &Path) -> Result<(), store::StoreError> {
        if self.bound.get(&self.record) == Some(&self.acquired) {
            return Ok(());
        }
        if self.acquired.is_empty() {
            if self.bound.remove(&self.record).is_none() {
                return Ok(());
            }
        } else {
            self.bound.insert(self.record, self.acquired);
        }
        store::write(&journal.join("social/sent/blob-cache.json"), &self.bound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decoding_and_encoding_drops_jpeg_comment_metadata_without_upscaling() {
        let pixels = image::RgbImage::new(16, 8);
        let mut source = Vec::new();
        JpegEncoder::new(&mut source).encode_image(&pixels).unwrap();
        let metadata = b"private camera location";
        let mut comment = vec![0xff, 0xfe];
        comment.extend(((metadata.len() + 2) as u16).to_be_bytes());
        comment.extend(metadata);
        source.splice(2..2, comment);
        let (clean, width, height) = jpeg(&source).unwrap().unwrap();
        assert_eq!((width, height), (16, 8));
        assert!(clean.len() <= MAX_JPEG);
        assert!(!clean.windows(metadata.len()).any(|w| w == metadata));
    }

    #[test]
    fn unknown_image_bytes_omit_cleanly_instead_of_stalling_share() {
        assert!(jpeg(b"not-a-supported-image").unwrap().is_none());
    }

    #[test]
    fn private_library_photo_returns_none_while_kept_and_legacy_resolve() {
        use solstone_core_oauth::atproto::DpopKeyPair;
        use solstone_core_oauth::ssrf::{
            HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError,
        };

        struct FailHttp;
        impl OAuthHttpClient for FailHttp {
            fn send(&self, _request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
                panic!("unexpected HTTP call during offline cached blob test");
            }
        }

        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let pixels = image::RgbImage::new(8, 8);
        let mut raw_jpeg = Vec::new();
        JpegEncoder::new(&mut raw_jpeg)
            .encode_image(&pixels)
            .unwrap();
        let (reencoded, _, _) = jpeg(&raw_jpeg).unwrap().unwrap();
        let cid = raw_cid(&reencoded);
        let cached_blob = json!({
            "$type": "blob",
            "ref": { "$link": cid },
            "mimeType": "image/jpeg",
            "size": reencoded.len()
        });

        let make_seg = |seg: &str, marker: Option<(&str, &[u8])>| {
            let dir = journal.join("chronicle/20261201/photos").join(seg);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("original.jpg"), &raw_jpeg).unwrap();
            if let Some((name, bytes)) = marker {
                std::fs::write(dir.join(name), bytes).unwrap();
            }
            HydratedMedia {
                media_ref: format!("20261201/photos/{seg}"),
                day: "20261201".to_owned(),
                stream: "photos".to_owned(),
                segment: seg.to_owned(),
                kind: "photo".to_owned(),
                caption: "test".to_owned(),
                live: true,
                image_url: Some(format!(
                    "/app/transcripts/api/serve_file/20261201/photos/{seg}/original.jpg"
                )),
                transcript_url: None,
            }
        };

        let key = DpopKeyPair::generate().unwrap();
        let session = Session {
            http: &FailHttp,
            did: "did:plc:example",
            pds: "https://pds.example.test",
            access_token: "token",
            dpop_key: &key,
            now_unix: 1,
            nonce: Default::default(),
        };
        let mut acquired = BTreeMap::new();
        acquired.insert(cid, cached_blob);
        let mut uploads = Uploads {
            record: "r".to_owned(),
            can_upload: true,
            bound: BTreeMap::new(),
            acquired,
        };

        for (seg, marker) in [
            (
                "100000_0",
                (
                    solstone_core_segment::photo_observation::LIBRARY_PHOTO_RESULT,
                    br#"{"status":"pending"}"#.as_slice(),
                ),
            ),
            (
                "100100_0",
                (
                    solstone_core_segment::photo_observation::LIBRARY_PHOTO_RESULT,
                    br#"{"status":"left_out","reason":"noise"}"#.as_slice(),
                ),
            ),
            (
                "100200_0",
                (
                    solstone_core_segment::photo_observation::LIBRARY_PHOTO_INPUT,
                    b"{}".as_slice(),
                ),
            ),
            (
                "100300_0",
                (
                    solstone_core_segment::photo_observation::LIBRARY_PHOTO_READ,
                    b"{}".as_slice(),
                ),
            ),
        ] {
            let media = make_seg(seg, Some(marker));
            assert_eq!(
                uploads.photo(journal, &session, &media).unwrap(),
                None,
                "private seg {seg} must return Ok(None)"
            );
        }

        let kept = make_seg(
            "100400_0",
            Some((
                solstone_core_segment::photo_observation::LIBRARY_PHOTO_RESULT,
                br#"{"status":"kept"}"#,
            )),
        );
        assert!(uploads.photo(journal, &session, &kept).unwrap().is_some());

        let legacy = make_seg("100500_0", None);
        assert!(uploads.photo(journal, &session, &legacy).unwrap().is_some());
    }
}
