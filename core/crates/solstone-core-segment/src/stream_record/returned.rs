// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The place of a segment that a recover put back where its stream ends.
//!
//! When something arrives where a segment was deleted, it takes that place as
//! the stream's last, with a sequence of its own. The deleted segment still has
//! the marker it was written with. Recovered over the newer one, it would leave
//! the record expecting a marker that is no longer there, and nothing could be
//! added to the stream again.

use serde_json::Value;
use solstone_core_journal_io::durability::{ArtifactId, DurableObservation, observe_json_durable};

use super::*;

/// What [`place_returned_tail`] did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReturnedTail {
    /// The segment has the marker of what it replaced.
    Placed,
    /// It isn't its stream's last, or its marker fits already.
    Fits,
    /// Its marker and its stream's record disagree, and nothing shows that this
    /// recover is why. Both stay as they are, for the reason given.
    Left(&'static str),
}

/// Give a segment that a recover has just put back the marker of what stood in
/// its place, when that was the last of its stream. `aside` is where the recover
/// set that aside, whether or not there was anything, and `item` is the trash
/// item it put back.
///
/// Only a recover that moved the whole segment there may call this. A segment
/// that a merge, a sync or a restore put there looks the same, and there the
/// disagreement is real. That is why it writes only what it finds set aside, or
/// the record's own copy of that, and never changes the record.
///
/// The marker names the segment that came before the one replaced. In a stream
/// that isn't bound to a device, that one can name this place again: following
/// markers back can then come round to a segment already seen. Nothing follows
/// them for more than one step today. Whoever does has to stop at a segment they
/// have seen.
pub fn place_returned_tail(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    item: &str,
    aside: &Path,
) -> Result<ReturnedTail, SegmentError> {
    let state_path = stream_record_path(journal, stream);
    // A lock would leave a file, so a stream with no record is passed over first.
    if !path_lexists(&state_path)? {
        return Ok(ReturnedTail::Fits);
    }
    let Ok(returned) = SegmentDir::resolve(journal, day, segment, stream) else {
        return Ok(ReturnedTail::Left("its place has no usable name"));
    };
    let _lock = hold_lock(&state_path, LockOptions::default())?;
    let Ok(Some(record)) = read_typed_stream_record(&state_path) else {
        return Ok(ReturnedTail::Left("its stream's record can't be read"));
    };
    // Agent memories keep a chain of their own.
    if record.kind == Kind::AgentMemory.compat_label() {
        return Ok(ReturnedTail::Fits);
    }
    if record.name != stream {
        return Ok(ReturnedTail::Left("its stream's record has another name"));
    }
    if record.last_day.as_deref() != Some(day) || record.last_segment.as_deref() != Some(segment) {
        return Ok(ReturnedTail::Fits);
    }

    let marker_path = returned.path().join("stream.json");
    // Read as it is: a damaged one stays in its place, and what this version
    // doesn't know stays in it.
    let DurableObservation::Present(Value::Object(mut marker)) =
        observe_json_durable(ArtifactId::SegmentStream, &marker_path)
    else {
        return Ok(ReturnedTail::Left("it has no marker that can be read"));
    };
    let Ok(own) = serde_json::from_value::<StreamMarker>(Value::Object(marker.clone())) else {
        return Ok(ReturnedTail::Left("it has no marker that can be read"));
    };
    if own.stream != stream {
        return Ok(ReturnedTail::Left("its marker names another stream"));
    }
    if own.seq == record.seq {
        return Ok(ReturnedTail::Fits);
    }
    if own.seq == 0 || own.seq > record.seq {
        return Ok(ReturnedTail::Left("its marker isn't an earlier one"));
    }
    let place = match place_set_aside(aside, stream, item, &record) {
        Ok(place) => place,
        Err(reason) => return Ok(ReturnedTail::Left(reason)),
    };
    if place.prev_day.as_deref() == Some(day) && place.prev_segment.as_deref() == Some(segment) {
        return Ok(ReturnedTail::Left("it would follow itself"));
    }
    marker.insert("prev_day".to_owned(), place.prev_day.into());
    marker.insert("prev_segment".to_owned(), place.prev_segment.into());
    marker.insert("seq".to_owned(), place.seq.into());
    write_json(&marker_path, &marker, JsonWriteOptions::default())?;
    Ok(ReturnedTail::Placed)
}

/// The place in the stream of what the recover set aside: from its own marker,
/// or from the record when it had none, or when only the deletion marker of
/// something newer was there.
fn place_set_aside(
    aside: &Path,
    stream: &str,
    item: &str,
    record: &StreamRecord,
) -> Result<StreamAdvance, &'static str> {
    const UNREAD: &str = "what it replaced can't be read";
    match fs::symlink_metadata(aside) {
        Ok(metadata) if metadata.is_dir() => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err("it replaced nothing");
        }
        _ => return Err(UNREAD),
    }
    let recorded = || {
        let marker = record.last_marker.clone();
        marker
            .filter(|marker| marker.seq == record.seq)
            .ok_or("its stream's record doesn't say what was before it")
    };
    let deletion = aside.join("tombstone.json");
    if path_lexists(&deletion).map_err(|_| UNREAD)? {
        let deletion: Value = fs::read(&deletion)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .ok_or(UNREAD)?;
        return match deletion["cid"].as_str() {
            Some(owner) if owner == item => Err("only its own deletion marker was there"),
            Some(_) => recorded(),
            None => Err(UNREAD),
        };
    }
    match observe_json_durable::<StreamMarker>(
        ArtifactId::SegmentStream,
        &aside.join("stream.json"),
    ) {
        DurableObservation::Present(marker) => {
            if marker.stream != stream || marker.seq != record.seq {
                return Err("what it replaced wasn't its stream's last");
            }
            Ok(StreamAdvance {
                prev_day: marker.prev_day,
                prev_segment: marker.prev_segment,
                seq: marker.seq,
            })
        }
        DurableObservation::Absent => recorded(),
        _ => Err(UNREAD),
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::*;
    use crate::test_support::TempDir;

    const DAY: &str = "20260407";
    const PLACE: &str = "090000_300";
    const ITEM: &str = "item-a";
    const CID: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// A stream of three, whose second (`A`) was deleted. `C` took its place, is the
    /// last, and was replaced when `A` was recovered.
    struct Case {
        root: TempDir,
        stream: &'static str,
        /// The newer segment's marker, as it was in the journal.
        newer: Value,
    }

    fn read(path: &Path) -> Value {
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }

    fn write(path: &Path, value: &Value) {
        fs::write(path, value.to_string()).unwrap();
    }

    impl Case {
        fn new(stream: &'static str) -> Self {
            let mut case = Self {
                root: TempDir::new(),
                stream,
                newer: Value::Null,
            };
            for segment in ["080000_300", PLACE, "100000_300"] {
                case.add(segment).unwrap();
            }
            fs::rename(case.place(), case.held()).unwrap();
            case.add(PLACE).unwrap();
            case.newer = read(&case.marker());
            fs::rename(case.place(), case.aside()).unwrap();
            fs::rename(case.held(), case.place()).unwrap();
            assert_eq!(read(&case.marker())["seq"], 2);
            assert_eq!(case.record()["seq"], 4);
            case
        }

        fn unbound() -> Self {
            Self::new("import.evernote")
        }

        /// Add a segment to the stream the way its own writers do.
        fn add(&self, segment: &str) -> Result<StreamAdvance, String> {
            let journal = self.root.path();
            let hints = StreamHints::default();
            if self.stream.starts_with("import.") {
                let folder = SegmentDir::resolve(journal, DAY, segment, self.stream).unwrap();
                fs::create_dir_all(folder.path()).unwrap();
                advance_unbound_stream(journal, self.stream, DAY, segment, hints)
                    .map_err(|error| format!("{error:?}"))
            } else {
                let bound =
                    bind_stream(journal, DAY, segment, self.stream, CID, "", &hints).unwrap();
                fs::create_dir_all(bound.segment.path()).unwrap();
                advance_bound_stream(self.stream, DAY, segment, &bound.segment, hints, CID, "")
                    .map_err(|error| format!("{error:?}"))
            }
        }

        fn place(&self) -> PathBuf {
            SegmentDir::resolve(self.root.path(), DAY, PLACE, self.stream)
                .unwrap()
                .path()
                .to_path_buf()
        }
        fn held(&self) -> PathBuf {
            self.root.path().join("held")
        }
        fn aside(&self) -> PathBuf {
            self.root.path().join("aside")
        }
        fn marker(&self) -> PathBuf {
            self.place().join("stream.json")
        }
        fn record_path(&self) -> PathBuf {
            stream_record_path(self.root.path(), self.stream)
        }
        fn record(&self) -> Value {
            read(&self.record_path())
        }

        fn put_back(&self) -> ReturnedTail {
            place_returned_tail(
                self.root.path(),
                DAY,
                self.stream,
                PLACE,
                ITEM,
                &self.aside(),
            )
            .unwrap()
        }

        /// Every file but the locks, by path.
        fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
            let mut found = BTreeMap::new();
            let mut folders = vec![self.root.path().to_path_buf()];
            while let Some(folder) = folders.pop() {
                for entry in fs::read_dir(folder).unwrap().map(|entry| entry.unwrap()) {
                    let path = entry.path();
                    if entry.file_type().unwrap().is_dir() {
                        folders.push(path);
                    } else if path.extension().is_none_or(|kind| kind != "lock") {
                        found.insert(path.clone(), fs::read(&path).unwrap());
                    }
                }
            }
            found
        }
    }

    fn change(path: &Path, change: impl FnOnce(&mut Value)) {
        let mut value = read(path);
        change(&mut value);
        write(path, &value);
    }

    /// The next two segments go in, and the first names the place that was given back.
    fn the_stream_goes_on(case: &Case) {
        let next = case.add("110000_300").unwrap();
        assert_eq!(
            (next.prev_segment.as_deref(), next.seq),
            (Some(PLACE), 5),
            "{}",
            case.stream
        );
        let last = case.add("120000_300").unwrap();
        assert_eq!(
            (last.prev_segment.as_deref(), last.seq),
            (Some("110000_300"), 6)
        );
    }

    #[test]
    fn a_recovered_segment_takes_the_place_of_the_last_one_it_replaced() {
        for stream in ["import.evernote", "phone"] {
            let case = Case::new(stream);
            // Neither writer takes a lower marker for the last one's.
            case.add("110000_300").unwrap_err();
            let record = fs::read(case.record_path()).unwrap();

            assert_eq!(case.put_back(), ReturnedTail::Placed, "{stream}");
            assert_eq!(read(&case.marker()), case.newer, "{stream}");
            assert_eq!(fs::read(case.record_path()).unwrap(), record, "{stream}");
            // A stop after it leaves nothing more to do.
            let files = case.files();
            assert_eq!(case.put_back(), ReturnedTail::Fits, "{stream}");
            assert_eq!(case.files(), files, "{stream}");
            the_stream_goes_on(&case);
        }
    }

    /// The third segment names the place as the one before it, and the one that took
    /// the place names the third. Both links stay.
    #[test]
    fn the_link_of_the_replaced_segment_comes_back_though_its_path_was_named_before() {
        let case = Case::unbound();
        let third = SegmentDir::resolve(case.root.path(), DAY, "100000_300", case.stream).unwrap();
        let third = third.path().join("stream.json");
        assert_eq!(read(&third)["prev_segment"], PLACE);
        let before = fs::read(&third).unwrap();
        assert_eq!(case.put_back(), ReturnedTail::Placed);
        assert_eq!(read(&case.marker())["prev_segment"], "100000_300");
        assert_eq!(fs::read(&third).unwrap(), before);
    }

    type Change = fn(&Case);

    /// What stood there had no marker to copy, so the record's own copy is used.
    const FROM_THE_RECORD: &[(&str, Change)] = &[
        ("no marker", |case| {
            fs::remove_file(case.aside().join("stream.json")).unwrap();
        }),
        ("another item's deletion marker", |case| {
            fs::remove_file(case.aside().join("stream.json")).unwrap();
            write(
                &case.aside().join("tombstone.json"),
                &json!({"cid": "item-c"}),
            );
        }),
    ];

    #[test]
    fn the_record_gives_the_place_back_when_what_stood_there_has_no_marker() {
        for (name, change) in FROM_THE_RECORD {
            let case = Case::unbound();
            change(&case);
            assert_eq!(case.put_back(), ReturnedTail::Placed, "{name}");
            assert_eq!(read(&case.marker()), case.newer, "{name}");
            the_stream_goes_on(&case);
        }
    }

    /// The segment before the last was moved, which writes the last one's marker
    /// again and not the record.
    #[test]
    fn the_marker_that_was_there_goes_before_the_records_copy() {
        let case = Case::unbound();
        change(&case.aside().join("stream.json"), |marker| {
            marker["prev_segment"] = json!("093000_300");
        });
        assert_eq!(case.put_back(), ReturnedTail::Placed);
        assert_eq!(read(&case.marker())["prev_segment"], "093000_300");
        the_stream_goes_on(&case);
    }

    /// One note each morning at the same time: only the day tells them apart.
    #[test]
    fn a_segment_may_follow_the_one_at_its_time_on_an_earlier_day() {
        let case = Case::unbound();
        change(&case.aside().join("stream.json"), |marker| {
            marker["prev_day"] = json!("20260406");
            marker["prev_segment"] = json!(PLACE);
        });
        assert_eq!(case.put_back(), ReturnedTail::Placed);
        let marker = read(&case.marker());
        assert_eq!(marker["prev_day"], "20260406");
        assert_eq!(marker["prev_segment"], PLACE);
        the_stream_goes_on(&case);
    }

    /// Something is being added to the stream when the recover gets here. What it
    /// saved decides, so the segment isn't the last any more.
    #[test]
    fn an_addition_under_way_is_waited_for() {
        let case = Case::unbound();
        let marker = fs::read(case.marker()).unwrap();
        let adding = hold_lock(case.record_path(), LockOptions::default()).unwrap();
        let (done, waited) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            scope.spawn(|| done.send(case.put_back()).unwrap());
            let early = waited.recv_timeout(std::time::Duration::from_millis(300));
            change(&case.record_path(), |record| {
                record["last_segment"] = json!("110000_300");
                record["seq"] = json!(5);
            });
            drop(adding);
            assert!(early.is_err(), "{early:?}");
            assert_eq!(waited.recv().unwrap(), ReturnedTail::Fits);
        });
        assert_eq!(fs::read(case.marker()).unwrap(), marker);
    }

    /// Each of these alone means that nothing shows this recover to be the cause.
    const IN_THE_WAY: &[(&str, Change)] = &[
        ("nothing was there", |case| {
            fs::rename(case.aside(), case.root.path().join("gone")).unwrap();
        }),
        ("only its own deletion marker", |case| {
            fs::remove_file(case.aside().join("stream.json")).unwrap();
            write(&case.aside().join("tombstone.json"), &json!({"cid": ITEM}));
        }),
        ("its own deletion marker beside a marker", |case| {
            write(&case.aside().join("tombstone.json"), &json!({"cid": ITEM}));
        }),
        ("a deletion marker that says nothing", |case| {
            write(&case.aside().join("tombstone.json"), &json!({}));
        }),
        ("a damaged deletion marker", |case| {
            fs::write(case.aside().join("tombstone.json"), "{").unwrap();
        }),
        ("a file was there", |case| {
            fs::rename(case.aside(), case.root.path().join("gone")).unwrap();
            fs::write(case.aside(), "x").unwrap();
        }),
        ("what was there is of another stream", |case| {
            change(&case.aside().join("stream.json"), |marker| {
                marker["stream"] = json!("import.other");
            });
        }),
        ("what was there wasn't the last", |case| {
            change(&case.aside().join("stream.json"), |marker| {
                marker["seq"] = json!(3);
            });
        }),
        ("what was there has a damaged marker", |case| {
            fs::write(case.aside().join("stream.json"), "{").unwrap();
        }),
        ("what was there names its own place", |case| {
            change(&case.aside().join("stream.json"), |marker| {
                marker["prev_segment"] = json!(PLACE);
            });
        }),
        ("the record has no copy", |case| {
            fs::remove_file(case.aside().join("stream.json")).unwrap();
            change(&case.record_path(), |record| {
                record.as_object_mut().unwrap().remove("last_marker");
            });
        }),
        ("the record's copy is an older one", |case| {
            fs::remove_file(case.aside().join("stream.json")).unwrap();
            change(&case.record_path(), |record| {
                record["last_marker"]["seq"] = json!(3);
            });
        }),
        ("the record has another name", |case| {
            change(&case.record_path(), |record| {
                record["name"] = json!("import.other");
            });
        }),
        ("the record is damaged", |case| {
            fs::write(case.record_path(), "{").unwrap();
        }),
        ("the returned marker is of another stream", |case| {
            change(&case.marker(), |marker| {
                marker["stream"] = json!("import.other");
            });
        }),
        ("the returned marker is a later one", |case| {
            change(&case.marker(), |marker| marker["seq"] = json!(5));
        }),
        ("the returned marker has no number", |case| {
            change(&case.marker(), |marker| marker["seq"] = json!(0));
        }),
        ("the returned marker is damaged", |case| {
            fs::write(case.marker(), "{").unwrap();
        }),
        ("the returned segment has no marker", |case| {
            fs::remove_file(case.marker()).unwrap();
        }),
    ];

    #[test]
    fn a_disagreement_a_recover_did_not_cause_stays_as_it_is() {
        for (name, change) in IN_THE_WAY {
            let case = Case::unbound();
            change(&case);
            let files = case.files();
            let done = case.put_back();
            assert!(matches!(done, ReturnedTail::Left(_)), "{name}: {done:?}");
            assert_eq!(case.files(), files, "{name}");
        }
    }

    /// Nothing is wrong here, or it isn't this step's to say.
    const NOTHING_TO_DO: &[(&str, Change)] = &[
        ("something was added since", |case| {
            change(&case.record_path(), |record| {
                record["last_segment"] = json!("110000_300");
                record["seq"] = json!(5);
            });
        }),
        ("the same time on another day", |case| {
            change(&case.record_path(), |record| {
                record["last_day"] = json!("20260408");
            });
        }),
        ("it was the last all along", |case| {
            fs::rename(case.aside(), case.root.path().join("gone")).unwrap();
            write(&case.marker(), &case.newer);
        }),
        ("an agent's memories", |case| {
            change(&case.record_path(), |record| {
                record["type"] = json!("agent_memory");
                record.as_object_mut().unwrap().remove("kind");
            });
        }),
    ];

    #[test]
    fn a_segment_that_is_not_the_last_or_fits_already_stays_as_it_is() {
        for (name, change) in NOTHING_TO_DO {
            let case = Case::unbound();
            change(&case);
            let files = case.files();
            assert_eq!(case.put_back(), ReturnedTail::Fits, "{name}");
            assert_eq!(case.files(), files, "{name}");
        }
    }

    #[test]
    fn a_stream_with_no_record_gets_neither_one_nor_a_lock() {
        let case = Case::unbound();
        fs::remove_dir_all(case.root.path().join("streams")).unwrap();
        assert_eq!(case.put_back(), ReturnedTail::Fits);
        assert!(!case.root.path().join("streams").exists());
    }

    #[test]
    fn what_this_version_does_not_know_stays_in_the_marker() {
        let case = Case::unbound();
        change(&case.marker(), |marker| {
            marker["later"] = json!({"kept": [1, "two"]});
        });
        assert_eq!(case.put_back(), ReturnedTail::Placed);
        let mut expected = case.newer.clone();
        expected["later"] = json!({"kept": [1, "two"]});
        assert_eq!(read(&case.marker()), expected);
    }

    /// A marker that can't be saved is an error, so that the recover is tried again.
    #[cfg(unix)]
    #[test]
    fn a_marker_that_cannot_be_saved_is_an_error() {
        use std::os::unix::fs::PermissionsExt;
        let case = Case::unbound();
        let mode =
            |mode| fs::set_permissions(case.place(), fs::Permissions::from_mode(mode)).unwrap();
        mode(0o555);
        // Someone who can write anywhere can't have this refused.
        let refused = fs::write(case.place().join("probe"), "").is_err();
        let done = place_returned_tail(
            case.root.path(),
            DAY,
            case.stream,
            PLACE,
            ITEM,
            &case.aside(),
        );
        mode(0o755);
        assert_eq!(done.is_err(), refused);
    }
}
