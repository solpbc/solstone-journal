// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A synthetic sweep in the shape a watch records: mono, one-second pages. The
// clips are cut from it the way the watch cuts its own, so the decoder starts
// cold on each one.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use solstone_core_ogg_opus::{EndMark, RawOggPage, ogg_crc, read_raw_ogg_pages};
use solstone_core_segment::glow;
use std::{
    ops::Range,
    path::PathBuf,
    sync::{atomic::AtomicUsize, mpsc},
    time::Duration,
};

const SWEEP: &[u8] = include_bytes!("../../../fixtures/glow/sweep-12s.opus");
const ID: &str = "db54e2b0-708d-4074-bab8-fd5578e77190";
const PRE_SKIP: usize = 312 / 3;

fn sweep(i: usize) -> f64 {
    use std::f64::consts::PI;
    let t = i as f64 / 16000.;
    0.35 * (2. * PI * (180. * t + 55. * t * t)).sin() * (0.6 + 0.4 * (6. * PI * t).sin())
}
fn pages() -> Vec<RawOggPage> {
    read_raw_ogg_pages(SWEEP, EndMark::Required).unwrap()
}
fn page_bytes(page: &RawOggPage) -> Vec<u8> {
    let mut out = b"OggS\0".to_vec();
    out.push(page.header_type);
    out.extend(page.granule_pos.to_le_bytes());
    out.extend(page.serial.to_le_bytes());
    out.extend(page.page_seq.to_le_bytes());
    out.extend([0; 4]);
    out.push(page.segments.len() as u8);
    out.extend(&page.segments);
    out.extend(&page.payload);
    let crc = ogg_crc(&out);
    out[22..26].copy_from_slice(&crc.to_le_bytes());
    out
}
/// Renumber like the watch's splitter: positions start again at zero.
fn numbered(audio: impl IntoIterator<Item = RawOggPage>) -> Vec<RawOggPage> {
    let mut out = pages()[..2].to_vec();
    let mut position = 0;
    for mut page in audio {
        position += 960 * page.segments.len() as i64;
        page.granule_pos = position;
        page.page_seq = out.len() as u32;
        page.header_type = 0;
        out.push(page);
    }
    out
}
fn joined(pages: &[RawOggPage]) -> Vec<u8> {
    pages.iter().flat_map(page_bytes).collect()
}
/// Whole seconds of the sweep, with no end mark, as a stopped watch leaves it.
fn clip(seconds: Range<usize>) -> Vec<u8> {
    joined(&numbered(pages()[2..14][seconds].to_vec()))
}
/// `seconds` of sound, going round the sweep as often as it takes.
fn long(seconds: usize) -> Vec<u8> {
    let all = pages();
    joined(&numbered((0..seconds).map(|i| all[2 + i % 12].clone())))
}
fn voice(at_ms: u64, bytes: &[u8]) -> Value {
    encoded(at_ms, &STANDARD.encode(bytes))
}
fn encoded(at_ms: u64, data: &str) -> Value {
    json!({"kind":"voice","at_ms":at_ms,"codec":"opus","data":data})
}
fn continues(at_ms: u64, bytes: &[u8]) -> Value {
    let mut item = voice(at_ms, bytes);
    item["continues"] = json!(true);
    item
}
fn note(at_ms: u64) -> Value {
    let line = json!({"id":"8b0c5d3e-2f4a-4b6c-9d7e-0f1a2b3c4d5e","at_ms":at_ms,
        "text":"i feel calm","category":"feel","parts":["feel","calm"]});
    json!({"kind":"notes","data":STANDARD.encode(format!("{line}\n"))})
}

/// A WAV clip marked as a recording, as a phone sends its own long voice.
fn wav_recording(at_ms: u64) -> Value {
    let mut wav = glow::runs::wav_header(32_000);
    wav.resize(44 + 32_000, 1);
    wav.extend(b"LIST\x14\0\0\0glw1samp\x08\0\0\0");
    wav.extend(0u64.to_le_bytes());
    let size = wav.len() as u32 - 8;
    wav[4..8].copy_from_slice(&size.to_le_bytes());
    json!({"kind":"voice","at_ms":at_ms,"data":STANDARD.encode(wav)})
}

struct Phone {
    id: &'static str,
    dir: tempfile::TempDir,
    app: axum::Router,
}
impl Phone {
    fn new() -> Self {
        let dir = root();
        let app = api_router_with(dir.path(), SpyNotifier::succeeding(), Arc::new(|| 1800000000000));
        Self { id: ID, dir, app }
    }
    fn bodies(parts: &[Vec<Value>], duration_ms: u64) -> (Vec<String>, String) {
        let parts: Vec<_> = parts
            .iter()
            .enumerate()
            .map(|(index, items)| {
                json!({"v":1,"source":"glow","id":ID,"index":index,"items":items}).to_string()
            })
            .collect();
        let mut sum = Sha256::new();
        for part in &parts {
            sum.update(Sha256::digest(part));
        }
        let finish = json!({"v":1,"source":"glow","device":"watch","id":ID,"owner":true,
            "opened_at":"2026-12-12T21:14:05.000-07:00","duration_ms":duration_ms,
            "parts":parts.len(),"parts_sha256":format!("{:x}", sum.finalize())})
        .to_string();
        (parts, finish)
    }
    async fn part(&self, body: &str) -> (u16, Value) {
        send(&self.app, basis(CID_A), "part", body).await
    }
    async fn finish(&self, body: &str) -> (u16, Value) {
        send(&self.app, basis(CID_A), "finish", body).await
    }
    /// The status of the first refusal, or of finish.
    async fn glow(&self, parts: &[Vec<Value>], duration_ms: u64) -> u16 {
        let (parts, finish) = Self::bodies(parts, duration_ms);
        for part in &parts {
            let (status, _) = self.part(part).await;
            if status != 201 {
                return status;
            }
        }
        self.finish(&finish).await.0
    }
    fn folder(&self) -> PathBuf {
        let receipt: Value = serde_json::from_slice(
            &std::fs::read(self.dir.path().join("config/glow/received").join(self.id)).unwrap(),
        )
        .unwrap();
        ["day", "stream", "key"].iter().fold(
            self.dir.path().join("chronicle"),
            |path, name| path.join(receipt[name].as_str().unwrap()),
        )
    }
    fn pcm(&self, file: &str) -> Vec<f64> {
        let bytes = std::fs::read(self.folder().join(file)).unwrap();
        assert_eq!(&bytes[..4], b"RIFF");
        bytes[44..]
            .chunks_exact(2)
            .map(|s| f64::from(i16::from_le_bytes([s[0], s[1]])) / 32768.)
            .collect()
    }
    fn incoming(&self) -> PathBuf {
        self.dir
            .path()
            .join("config/glow/incoming")
            .join(format!("{:x}", Sha256::digest(CID_A)))
    }
    /// Counts the parts the decoder is started for.
    fn decodes(&self) -> Arc<AtomicUsize> {
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        crate::glow::pause::on(self.dir.path(), move |point| {
            if point == "decoding" {
                seen.fetch_add(1, Ordering::SeqCst);
            }
        });
        count
    }
    /// What is left beside the stored parts.
    fn decode_directories(&self) -> usize {
        std::fs::read_dir(self.incoming()).map_or(0, |entries| {
            entries
                .filter(|e| e.as_ref().unwrap().file_name() != ID)
                .count()
        })
    }
    fn assert_nothing_stored(&self) {
        assert!(!self.dir.path().join("config/glow/received").join(ID).exists());
        assert_eq!(glow::live(self.dir.path()).count(), 0);
        assert_eq!(self.decode_directories(), 0);
    }
}

/// How well `sound` follows the sweep from sample `from` of the sweep on.
fn likeness(sound: &[f64], from: usize) -> f64 {
    let (mut both, mut a, mut b) = (0., 0., 0.);
    for (i, &heard) in sound.iter().enumerate() {
        let played = sweep(from + i);
        both += heard * played;
        a += heard * heard;
        b += played * played;
    }
    both / (a * b).sqrt()
}

#[tokio::test]
async fn glow_opus_stores_the_sound_that_was_recorded() {
    let phone = Phone::new();
    assert_eq!(phone.glow(&[vec![voice(0, SWEEP)]], 12_000).await, 201);
    let sound = phone.pcm("glow-0.gwav");
    // One millisecond.
    assert!(sound.len().abs_diff(12 * 16000) <= 16, "{}", sound.len());
    let same = likeness(&sound[1600..190_000], 1600);
    assert!(same > 0.99, "{same}");
    let stored = glow::load(&phone.folder()).unwrap();
    assert_eq!(stored.media[0].samples, Some(sound.len() as u64));
    assert_eq!(glow::handler(&phone.folder().join("glow-0.gwav")), Some("transcribe"));

    // One packet short, 20 ms, must not pass the same bar.
    let mut short = pages();
    let page = &mut short[4];
    let lost = usize::from(page.segments.remove(0));
    page.payload.drain(..lost);
    let phone = Phone::new();
    let short = joined(&numbered(short.drain(2..)));
    assert_eq!(phone.glow(&[vec![voice(0, &short)]], 12_000).await, 201);
    let sound = phone.pcm("glow-0.gwav");
    assert!(sound.len().abs_diff(12 * 16000) > 16);
    assert!(likeness(&sound[1600..190_000], 1600) < 0.9);
}

#[tokio::test]
async fn glow_opus_clips_that_continue_are_one_recording() {
    let phone = Phone::new();
    let status = phone
        .glow(
            &[
                vec![voice(0, &clip(0..5))],
                vec![continues(4_960, &clip(5..12)), note(6_000)],
            ],
            12_000,
        )
        .await;
    assert_eq!(status, 201);
    let stored = glow::load(&phone.folder()).unwrap();
    assert_eq!(stored.media.len(), 1);
    assert_eq!(stored.voice_runs().len(), 1);
    let sound = phone.pcm("glow-0.gwav");
    let join = 5 * 16000 - PRE_SKIP;
    assert_eq!(sound.len(), 12 * 16000 - 2 * PRE_SKIP);
    assert!(likeness(&sound[1600..join], 1600) > 0.99);
    // Each clip repeats the header, so the decoder drops its first few
    // milliseconds. The rest follows on at once.
    let after = likeness(&sound[join + 1600..], join + 1600 + PRE_SKIP);
    assert!(after > 0.99, "{after}");
}

#[tokio::test]
async fn glow_opus_a_note_between_two_stretches() {
    let phone = Phone::new();
    let items = [voice(0, &clip(0..2)), voice(3_000, &clip(4..6)), note(2_500)];
    // One item more or less in a part makes no difference to what is stored.
    assert_eq!(phone.glow(&[items.to_vec()], 5_000).await, 201);
    let apart = Phone::new();
    assert_eq!(apart.glow(&items.map(|item| vec![item]), 5_000).await, 201);
    for phone in [&phone, &apart] {
        let stored = glow::load(&phone.folder()).unwrap();
        assert_eq!(stored.notes.len(), 1);
        assert_eq!(
            stored.media.iter().map(|m| m.at_ms).collect::<Vec<_>>(),
            [0, 3_000]
        );
        assert_eq!(stored.voice_runs().len(), 2);
    }
    for file in ["glow-0.gwav", "glow-1.gwav"] {
        assert_eq!(phone.pcm(file), apart.pcm(file));
    }
    // A whole window, the ordinary glow.
    let mut items = vec![voice(0, &long(50))];
    items.extend((1..6).map(|i| continues(i * 50_000 - 40 * i, &long(48))));
    items.push(note(120_000));
    let (one, many) = (Phone::new(), Phone::new());
    assert_eq!(one.glow(&[items.clone()], 290_000).await, 201);
    let parts: Vec<_> = items.into_iter().map(|item| vec![item]).collect();
    assert_eq!(many.glow(&parts, 290_000).await, 201);
    let sound = one.pcm("glow-0.gwav");
    assert_eq!(sound.len(), 290 * 16000 - 6 * PRE_SKIP);
    assert!(sound == many.pcm("glow-0.gwav"));
}

#[tokio::test]
async fn glow_opus_accepts_what_a_stopped_watch_leaves() {
    // The last packet goes on into a page that was never written.
    let mut open = numbered(pages()[2..5].to_vec());
    let last = open.last_mut().unwrap();
    last.segments.push(255);
    last.payload.extend([7; 255]);
    let phone = Phone::new();
    assert_eq!(phone.glow(&[vec![voice(0, &joined(&open))]], 3_000).await, 201);
    assert_eq!(phone.pcm("glow-0.gwav").len(), 3 * 16000 - PRE_SKIP);
}

#[tokio::test]
async fn glow_opus_refuses_what_is_not_one_whole_mono_clip() {
    let good = clip(0..4);
    let changed = |change: &dyn Fn(&mut Vec<RawOggPage>)| {
        let mut pages = numbered(pages()[2..6].to_vec());
        change(&mut pages);
        joined(&pages)
    };
    let mut checksum = good.clone();
    *checksum.last_mut().unwrap() ^= 1;
    let corpus = |name: &str| {
        std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/audio_decode_corpus")
                .join(name),
        )
        .unwrap()
    };
    let wav = {
        let mut wav = glow::runs::wav_header(32_000);
        wav.resize(44 + 32_000, 1);
        wav
    };
    let mut plain = voice(0, &good);
    plain.as_object_mut().unwrap().remove("codec");
    let mut other = voice(0, &good);
    other["codec"] = json!("flac");
    let mut wav_continues = json!({"kind":"voice","at_ms":0,"data":STANDARD.encode(&wav)});
    wav_continues["continues"] = json!(true);
    let one = |bytes: &[u8]| vec![voice(0, bytes)];
    let cases = [
        ("bad checksum", one(&checksum)),
        ("cut last page", one(&good[..good.len() - 9])),
        ("missing page", one(&changed(&|p| drop(p.remove(3))))),
        ("trailing bytes", one(&[good.clone(), vec![0; 9]].concat())),
        ("two streams", one(&[good.clone(), good.clone()].concat())),
        ("other serial", one(&changed(&|p| p[4].serial ^= 1))),
        ("stereo", one(&changed(&|p| p[0].payload[9] = 2))),
        ("mapping", one(&changed(&|p| p[0].payload[18] = 1))),
        ("version", one(&changed(&|p| p[0].payload[8] = 2))),
        ("starts mid-packet", one(&changed(&|p| p[2].header_type = 1))),
        ("no sound", one(&changed(&|p| p.truncate(2)))),
        ("vorbis", one(&corpus("render.ogg"))),
        ("flac", one(&corpus("render.flac"))),
        ("wav marked opus", one(&wav)),
        ("opus not marked", vec![plain]),
        ("other codec", vec![other]),
        ("wav that continues", vec![wav_continues]),
        ("continues nothing", vec![continues(0, &good)]),
        (
            "two codecs",
            vec![
                voice(0, &good),
                json!({"kind":"voice","at_ms":5_000,"data":STANDARD.encode(&wav)}),
            ],
        ),
        (
            "two codecs, both recordings",
            vec![voice(0, &good), wav_recording(5_000)],
        ),
        (
            "two codecs, wav first",
            vec![wav_recording(0), voice(5_000, &good)],
        ),
        ("over a minute", one(&long(61))),
        ("voice after a note", vec![note(0), voice(0, &good)]),
    ];
    for (name, items) in cases {
        let phone = Phone::new();
        assert_eq!(phone.glow(&[items], 70_000).await, 400, "{name}");
        phone.assert_nothing_stored();
    }
    // A page may claim any position. Only its packets count.
    let mut claims_little: Vec<_> = {
        let all = pages();
        numbered((0..61).map(|i| all[2 + i % 12].clone()))
    };
    for page in &mut claims_little[2..] {
        page.granule_pos = 48_000;
    }
    let phone = Phone::new();
    let items = vec![voice(0, &joined(&claims_little))];
    assert_eq!(phone.glow(&[items], 70_000).await, 400);
    phone.assert_nothing_stored();
    // The first voice of the whole glow, which only finish can see.
    let phone = Phone::new();
    let parts = [vec![note(0)], vec![continues(0, &good)]];
    assert_eq!(phone.glow(&parts, 5_000).await, 400);
    phone.assert_nothing_stored();
}

#[tokio::test]
async fn glow_opus_limits_leave_room_for_a_whole_window() {
    // Six clips, 300,020 ms: past the five minutes a window is meant to be.
    let phone = Phone::new();
    let mut items = vec![voice(0, &long(51))];
    items.extend((1..6).map(|i| continues(i * 50_000, &long(50))));
    let parts: Vec<_> = items.into_iter().map(|item| vec![item]).collect();
    assert_eq!(phone.glow(&parts, 300_020).await, 201);
    assert_eq!(
        phone.pcm("glow-0.gwav").len(),
        301 * 16000 - 6 * PRE_SKIP
    );
    // Too long for one clip, or for one part: refused before anything is decoded.
    let mut items = vec![voice(0, &long(60))];
    items.extend((1..8).map(|i| continues(i * 60_000, &long(60))));
    for part in [vec![voice(0, &long(61))], items[..7].to_vec()] {
        let phone = Phone::new();
        let decodes = phone.decodes();
        assert_eq!(phone.glow(&[part], 480_000).await, 400);
        assert_eq!(decodes.load(Ordering::SeqCst), 0);
        phone.assert_nothing_stored();
    }
    // Too long across parts: refused at finish, which stops at the seventh.
    let phone = Phone::new();
    let parts: Vec<_> = items.into_iter().map(|item| vec![item]).collect();
    let (parts, finish) = Phone::bodies(&parts, 480_000);
    for part in &parts {
        assert_eq!(phone.part(part).await.0, 201);
    }
    let decodes = phone.decodes();
    assert_eq!(phone.finish(&finish).await.0, 400);
    assert_eq!(decodes.load(Ordering::SeqCst), 7);
    phone.assert_nothing_stored();
}

#[tokio::test]
async fn glow_opus_a_phone_that_rounds_loses_nothing() {
    let end = (5 * 16000 - PRE_SKIP as u64) / 16;
    for (late, status) in [(0, 201), (1_000, 201), (1_001, 400)] {
        let phone = Phone::new();
        let parts = [vec![voice(0, &clip(0..5))]];
        assert_eq!(phone.glow(&parts, end - late).await, status, "{late}");
        if status == 400 {
            phone.assert_nothing_stored();
            continue;
        }
        let folder = phone.folder();
        assert_eq!(glow::load(&folder).unwrap().duration_ms, end);
        assert!(folder.ends_with("211405_5"), "{folder:?}");
        // What the phone sent still answers for the glow.
        let (_, finish) = Phone::bodies(&parts, end - late);
        assert_eq!(phone.finish(&finish).await.0, 200);
    }
    for (early, status) in [(1_000, 201), (1_001, 400)] {
        let phone = Phone::new();
        let items = vec![voice(0, &clip(0..5)), voice(end - early, &clip(6..8))];
        assert_eq!(phone.glow(&[items], 7_100).await, status, "{early}");
        if status == 201 {
            let stored = glow::load(&phone.folder()).unwrap();
            assert_eq!(stored.media[1].at_ms, end);
            assert_eq!(stored.voice_runs().len(), 2);
        }
    }
}

#[tokio::test]
async fn glow_opus_a_passing_fault_does_not_refuse_the_glow() {
    let phone = Phone::new();
    let (parts, finish) = Phone::bodies(&[vec![voice(0, &clip(0..4))]], 4_000);
    let device = phone.incoming();
    std::fs::create_dir_all(device.parent().unwrap()).unwrap();
    std::fs::write(&device, b"in the way").unwrap();
    assert_eq!(phone.part(&parts[0]).await.0, 503);
    phone.assert_nothing_stored();
    std::fs::remove_file(&device).unwrap();
    // The clip's own directory goes just before it is written, once at each step.
    let failing = Arc::new(AtomicUsize::new(1));
    let left = failing.clone();
    crate::glow::pause::on(phone.dir.path(), move |point| {
        if point == "writing" && left.load(Ordering::SeqCst) > 0 {
            left.fetch_sub(1, Ordering::SeqCst);
            for entry in std::fs::read_dir(&device).unwrap() {
                let path = entry.unwrap().path();
                if path.file_name().unwrap() != ID {
                    std::fs::remove_dir_all(path).unwrap();
                }
            }
        }
    });
    assert_eq!(phone.part(&parts[0]).await.0, 503);
    phone.assert_nothing_stored();
    assert_eq!(phone.part(&parts[0]).await.0, 201);
    // Finish looks twice, so one fault passes unseen and two do not.
    failing.store(2, Ordering::SeqCst);
    assert_eq!(phone.finish(&finish).await.0, 503);
    phone.assert_nothing_stored();
    failing.store(1, Ordering::SeqCst);
    assert_eq!(phone.finish(&finish).await.0, 201);
}
#[tokio::test]
async fn glow_opus_never_decodes_under_the_lock() {
    let phone = Phone::new();
    let root = phone.dir.path().to_owned();
    let (free, seen) = mpsc::channel();
    crate::glow::pause::on(phone.dir.path(), move |point| {
        if point != "decoding" {
            return;
        }
        let (root, taken) = (root.clone(), mpsc::channel());
        std::thread::spawn(move || {
            let lock = solstone_core_segment::hold_source_mutation(&root, "glow");
            let _ = taken.0.send(lock.is_ok());
        });
        let _ = free.send(taken.1.recv_timeout(Duration::from_secs(20)) == Ok(true));
    });
    let parts = [vec![voice(0, &clip(0..4))], vec![continues(4_000, &clip(4..6))]];
    assert_eq!(phone.glow(&parts, 6_000).await, 201);
    let seen: Vec<_> = seen.try_iter().collect();
    // Each part as it arrives, and both again at finish.
    assert_eq!(seen, [true; 4]);
}

#[tokio::test]
async fn glow_opus_a_part_that_arrives_late_is_decoded_on_a_second_look() {
    let parts = [vec![voice(0, &clip(0..4))], vec![continues(4_000, &clip(4..6))]];
    for every_time in [false, true] {
        let phone = Phone::new();
        let (bodies, finish) = Phone::bodies(&parts, 6_000);
        for body in &bodies {
            assert_eq!(phone.part(body).await.0, 201);
        }
        let file = phone.incoming().join(ID).join("1");
        let whole = std::fs::read(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        let mut looks = 0;
        let path = file.clone();
        crate::glow::pause::on(phone.dir.path(), move |point| {
            if point == "prepared" {
                looks += 1;
                let mut bytes = whole.clone();
                if every_time {
                    bytes.extend(vec![b' '; looks]);
                }
                std::fs::write(&path, bytes).unwrap();
            }
        });
        let (status, _) = phone.finish(&finish).await;
        if every_time {
            assert_eq!(status, 503);
            phone.assert_nothing_stored();
        } else {
            assert_eq!(status, 201);
            assert_eq!(
                phone.pcm("glow-0.gwav").len(),
                6 * 16000 - 2 * PRE_SKIP
            );
        }
    }
}

// Marked here too: the ledger guard reads this file without its parent module.
#[cfg(test)]
#[tokio::test]
async fn glow_opus_access_that_ends_during_the_decode_stores_nothing() {
    for at_finish in [false, true] {
        let phone = Phone::new();
        let (parts, finish) = Phone::bodies(&[vec![voice(0, &clip(0..4))]], 4_000);
        if at_finish {
            assert_eq!(phone.part(&parts[0]).await.0, 201);
        }
        let root = phone.dir.path().to_owned();
        crate::glow::pause::on(phone.dir.path(), move |point| {
            if point == "decoding" {
                let _ = AuthorizationLedger::new(&root).remove(CID_A);
            }
        });
        let status = if at_finish {
            phone.finish(&finish).await.0
        } else {
            phone.part(&parts[0]).await.0
        };
        assert_eq!(status, 403);
        phone.assert_nothing_stored();
        assert_eq!(phone.incoming().join(ID).exists(), at_finish);
    }
}

#[tokio::test]
async fn glow_opus_answers_again_without_the_parts() {
    let phone = Phone::new();
    let (parts, finish) = Phone::bodies(&[vec![voice(0, &clip(0..4))]], 4_000);
    // Nothing sent yet, and a day that has not come.
    assert_eq!(
        phone.finish(&finish).await.1["reason_code"],
        "glow_incomplete"
    );
    let ahead = finish.replace("2026-12-12", "2099-12-12");
    assert_eq!(phone.finish(&ahead).await.1["reason_code"], "glow_ahead");
    let (_, receipt) = phone.part(&parts[0]).await;
    assert_eq!(phone.part(&parts[0]).await, (200, receipt.clone()));
    let (status, done) = phone.finish(&finish).await;
    assert_eq!(status, 201);
    assert!(!phone.incoming().join(ID).exists());
    assert_eq!(phone.finish(&finish).await, (200, done.clone()));
    assert_eq!(phone.part(&parts[0]).await, (200, receipt));
    seed_authorized_client(phone.dir.path(), CID_B);
    let other = send(&phone.app, basis(CID_B), "finish", &finish).await;
    assert_eq!(other, (200, done));
    assert_eq!(glow::live(phone.dir.path()).count(), 1);
}

#[tokio::test]
async fn glow_opus_contract_examples_hold() {
    let contract: Value = serde_json::from_str(include_str!(
        "../../../../docs/openapi/client-ingest-contract/fixtures/glow.json"
    ))
    .unwrap();
    let case = contract["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "watch_opus")
        .unwrap();
    let phone = Phone::new();
    for part in case["parts"].as_array().unwrap() {
        assert_eq!(phone.part(part["body"].as_str().unwrap()).await.0, 201);
    }
    assert_eq!(
        phone.finish(case["finish"]["body"].as_str().unwrap()).await.0,
        201
    );
    let id = serde_json::from_str::<Value>(case["finish"]["body"].as_str().unwrap()).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (_, stored) = glow::live(phone.dir.path()).find(|(_, g)| g.id == id).unwrap();
    let voice: Vec<_> = stored
        .media
        .iter()
        .map(|m| json!({"at_ms":m.at_ms,"samples":m.samples}))
        .collect();
    assert_eq!(json!(voice), case["voice"]);
    for clip in contract["opus_accepted"].as_array().unwrap() {
        let phone = Phone::new();
        let parts: Vec<Vec<Value>> = serde_json::from_value(clip["parts"].clone()).unwrap();
        let status = phone
            .glow(&parts, clip["duration_ms"].as_u64().unwrap())
            .await;
        assert_eq!(status, 201, "{}", clip["condition"]);
        let samples = glow::load(&phone.folder()).unwrap().media[0].samples;
        assert_eq!(json!(samples), clip["samples"], "{}", clip["condition"]);
    }
    for case in contract["opus_refused"].as_array().unwrap() {
        let parts: Vec<Vec<Value>> = serde_json::from_value(case["parts"].clone()).unwrap();
        let phone = Phone::new();
        let (parts, finish) = Phone::bodies(&parts, case["duration_ms"].as_u64().unwrap());
        let mut refused_at = "finish";
        let mut answer = (0, Value::Null);
        for part in &parts {
            answer = phone.part(part).await;
            if answer.0 != 201 {
                refused_at = "part";
                break;
            }
        }
        if refused_at == "finish" {
            answer = phone.finish(&finish).await;
        }
        assert_eq!(case["refused_at"], refused_at, "{}", case["condition"]);
        assert_eq!(case["status"], answer.0, "{}", case["condition"]);
        assert_eq!(case["reason_code"], answer.1["reason_code"]);
        phone.assert_nothing_stored();
    }
}

/// What a watch glow leaves is the same whichever way its voice came, so every
/// reader, and the rule that agents never get the sound, holds for both.
#[tokio::test]
async fn glow_opus_leaves_the_same_files_as_wav() {
    let shape = |phone: &Phone| {
        let folder = phone.folder();
        let mut names: Vec<_> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        let mut manifest: Value =
            serde_json::from_slice(&std::fs::read(folder.join("glow.json")).unwrap()).unwrap();
        manifest["media"][0]["samples"].take();
        let header = std::fs::read(folder.join("glow-0.gwav")).unwrap()[8..40].to_vec();
        (names, manifest, header)
    };
    let (opus, wav) = (Phone::new(), Phone::new());
    let parts = [vec![voice(0, &clip(0..2)), note(1_000)]];
    assert_eq!(opus.glow(&parts, 3_000).await, 201);
    assert_eq!(wav.glow(&[vec![wav_recording(0), note(1_000)]], 3_000).await, 201);
    assert_eq!(shape(&opus), shape(&wav));
}

#[tokio::test]
async fn glow_opus_plays_and_reads_past_the_sent_end() {
    let phone = Phone::new();
    let end = (5 * 16000 - PRE_SKIP as u64) / 16;
    assert_eq!(phone.glow(&[vec![voice(0, &clip(0..5))]], end - 900).await, 201);
    let folder = phone.folder();
    let size = std::fs::metadata(folder.join("glow-0.gwav")).unwrap().len();
    let header = json!({"raw":"glow-0.gwav","_solstone_processing":{
        "schema":"solstone.processing.v1","handler":"transcribe","state":"analyzed","input_size":size}});
    let line = json!({"text":"the last word","timing":{"start":(end - 300) as f64 / 1000.}});
    std::fs::write(folder.join("glow-0.gtext"), format!("{header}\n{line}\n")).unwrap();
    let lines = glow::lines(&folder).unwrap();
    assert!(lines.iter().any(|l| l.text == "the last word"), "{}", lines.len());

    let owner = solstone_core_transcripts_web::router(
        phone.dir.path().into(),
        solstone_core_transcripts_web::Clock::system(),
        || axum::response::Response::new(Body::empty()),
    );
    let key = folder
        .strip_prefix(phone.dir.path().join("chronicle"))
        .unwrap()
        .components()
        .map(|part| part.as_os_str().to_str().unwrap())
        .collect::<Vec<_>>()
        .join("/");
    let request = Request::builder()
        .uri(format!("/app/transcripts/api/serve_file/{key}/glow-0.gwav"))
        .body(Body::empty())
        .unwrap();
    let response = owner.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let played = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    assert_eq!(played, std::fs::read(folder.join("glow-0.gwav")).unwrap());
}

#[tokio::test]
async fn glow_opus_a_lost_reply_leaves_one_glow() {
    let mut phone = Phone::new();
    phone.app = api_router_with(
        phone.dir.path(),
        SpyNotifier::fail_next(),
        Arc::new(|| 1800000000000),
    );
    let (parts, finish) = Phone::bodies(&[vec![voice(0, &clip(0..4))]], 4_000);
    assert_eq!(phone.part(&parts[0]).await.0, 201);
    assert_eq!(phone.finish(&finish).await.0, 503);
    let stored = phone.pcm("glow-0.gwav");
    assert_eq!(phone.finish(&finish).await.0, 200);
    assert_eq!(glow::live(phone.dir.path()).count(), 1);
    assert_eq!(phone.pcm("glow-0.gwav"), stored);
}

const GARMIN: [&str; 5] = [
    include_str!("../../../fixtures/glow/garmin/part-0.json"),
    include_str!("../../../fixtures/glow/garmin/part-1.json"),
    include_str!("../../../fixtures/glow/garmin/part-2.json"),
    include_str!("../../../fixtures/glow/garmin/part-3.json"),
    include_str!("../../../fixtures/glow/garmin/finish.json"),
];

/// What the phone's inbox makes of a watch's messages: the glow's id, its parts
/// and its finish, as they are posted.
fn through_the_inbox(messages: &[Vec<u8>]) -> (String, Vec<String>, String) {
    use solstone_core_garmin_glow::{Message, Took, receive, standing};
    const NOW: i64 = 1_780_000_000_000;
    let root = tempfile::tempdir().unwrap();
    let messages: Vec<_> = messages.iter().map(|raw| Message::parse(raw).unwrap()).collect();
    for (n, message) in messages.iter().enumerate() {
        let (took, problems) = receive(root.path(), message, NOW);
        assert!(problems.is_empty());
        let last = n + 1 == messages.len();
        assert_eq!(matches!(took, Took::Glow), last); // whole, so it leaves
    }
    assert!(messages.iter().all(|message| standing(root.path(), message).done));
    let sealed: Vec<_> = std::fs::read_dir(root.path().join("sealed"))
        .unwrap()
        .map(|entry| entry.unwrap())
        .collect();
    assert_eq!(sealed.len(), 1);
    let read = |name: &str| std::fs::read_to_string(sealed[0].path().join("parts").join(name));
    let parts = (0..).map_while(|n| read(&n.to_string()).ok()).collect();
    let id = sealed[0].file_name().into_string().unwrap();
    (id, parts, read("finish").unwrap())
}

/// The messages the watch sent for `GARMIN`, laid out as in its protocol document.
fn garmin_messages() -> Vec<Vec<u8>> {
    let id = |n: u8| {
        let mut id = [0; 16];
        (id[6], id[8], id[15]) = (0x40, 0x80, n);
        id
    };
    let mut messages = Vec::new();
    let mut send = |kind: u8, item: u8, at: u32, length: u32, bytes: &[u8], flags: u8| {
        let parts = bytes.chunks(8192);
        let count = parts.len() as u16;
        for (n, part) in parts.enumerate() {
            let mut raw = b"SLG1\x01".to_vec();
            raw.extend([flags, kind, 0]);
            raw.extend([id(1), id(2), id(item)].concat());
            raw.extend(1_779_999_000_000_i64.to_be_bytes());
            raw.extend((-420_i16).to_be_bytes());
            raw.extend((n as u16).to_be_bytes());
            raw.extend(count.to_be_bytes());
            raw.extend(at.to_be_bytes());
            raw.extend(length.to_be_bytes());
            raw.extend((part.len() as u16).to_be_bytes());
            raw.extend(solstone_core_garmin_glow::tag(part).to_be_bytes());
            raw.extend(part);
            messages.push(raw);
        }
    };
    let clip = |n: usize| {
        let part: Value = serde_json::from_str(GARMIN[n]).unwrap();
        STANDARD.decode(part["items"][0]["data"].as_str().unwrap()).unwrap()
    };
    send(1, 0x10, 0, 4_000, &clip(0), 0);
    let note = br#"{"text":"thinking of Zoe","category":"mind","parts":["mind","thinking"],"word":{"kind":"person","value":"Zoe"}}"#;
    send(2, 0x11, 5_500, 0, note, 0);
    send(1, 0x12, 7_000, 4_000, &clip(1), 0);
    send(1, 0x13, 11_000, 4_000, &clip(2), 64);
    let items = [0x10, 0x11, 0x12, 0x13].map(|n| format!("00000000-0000-4000-8000-{n:012x}"));
    let end = json!({"items":items,"duration":15_250}).to_string();
    send(3, 0x14, 15_250, 0, end.as_bytes(), 0);
    messages
}

/// Both phones keep a watch's messages in the same inbox, so both send this.
#[test]
fn glow_opus_the_inbox_makes_the_same_requests() {
    let (_, parts, finish) = through_the_inbox(&garmin_messages());
    assert_eq!(parts, GARMIN[..4]);
    assert_eq!(finish, GARMIN[4]);
}

/// What the watch app's own test prints, a message a line, all the way in.
#[tokio::test]
async fn glow_opus_what_the_watch_app_sends_becomes_one_glow() {
    let messages: Vec<_> = include_str!("../../../fixtures/glow/garmin/watch-window.txt")
        .lines()
        .map(|line| STANDARD.decode(line).unwrap())
        .collect();
    assert_eq!(
        format!("{:x}", Sha256::digest(messages.concat())),
        "6065e5865007c1fa6461d3d36a6a4ac20234fb098ad2d654a0ddf93c9838d737"
    );
    let (id, parts, finish) = through_the_inbox(&messages);
    let phone = Phone {
        id: Box::leak(id.into_boxed_str()),
        ..Phone::new()
    };
    for part in &parts {
        assert_eq!(phone.part(part).await.0, 201);
    }
    assert_eq!(phone.finish(&finish).await.0, 201);
    let stored = glow::load(&phone.folder()).unwrap();
    assert_eq!(stored.media.len(), 1); // the second clip goes on from the first
    assert_eq!(parts.len(), 3); // both clips and the note
    assert_eq!(stored.notes.len(), 1);
    assert_eq!(stored.duration_ms, 2_000);
}

/// A Garmin window as the Android app sends it: a stretch of voice, a note, and
/// a second stretch the watch cut in two. These are the requests that app's own
/// test makes from the watch's messages, byte for byte. It keeps the same files.
#[tokio::test]
async fn glow_opus_a_garmin_window_from_the_android_app() {
    const SENT: [&str; 5] = GARMIN;
    assert_eq!(
        format!("{:x}", Sha256::digest(SENT.concat())),
        "baeb0f44ced23332fbb5aee1a101f08c3fe39ccb2c60dbad60b98a026639443f"
    );
    let phone = Phone {
        id: "00000000-0000-4000-8000-000000000002",
        ..Phone::new()
    };
    for part in &SENT[..4] {
        assert_eq!(phone.part(part).await.0, 201);
    }
    assert_eq!(phone.finish(SENT[4]).await.0, 201);
    let stored = glow::load(&phone.folder()).unwrap();
    let starts: Vec<_> = stored.media.iter().map(|m| m.at_ms).collect();
    assert_eq!(starts, [0, 7_000]);
    assert_eq!(stored.notes.len(), 1);
    assert_eq!(stored.duration_ms, 15_250);
    let (first, second) = (phone.pcm("glow-0.gwav"), phone.pcm("glow-1.gwav"));
    assert_eq!(first.len(), 4 * 16_000 - PRE_SKIP);
    assert_eq!(second.len(), 8 * 16_000 - 2 * PRE_SKIP);
    assert!(likeness(&first[1600..60_000], 1600) > 0.99);
    // Each clip loses its first few milliseconds, and the rest stays in place.
    let (before, after) = second.split_at(4 * 16_000 - PRE_SKIP);
    assert!(likeness(&before[1600..60_000], 4 * 16_000 + 1600) > 0.99);
    assert!(likeness(&after[1600..60_000], 8 * 16_000 + 1600) > 0.99);
}
