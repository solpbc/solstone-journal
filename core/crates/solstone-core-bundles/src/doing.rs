// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the background work is at right now, for when it ends in the middle of
//! it. Something in a bundle can do that to it each time, and then somebody has
//! to notice, or nothing else would ever get done.

use std::collections::BTreeMap;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::Ordering;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::disk;
use crate::next::{DAY, Facts, Todo};
use crate::place::Place;
use crate::workspace::{Done, Rest, Wait, WorkError, Workspace, read_json, write_private_json};

const DOING: &str = "doing.json";
const TRIED: &str = "tried.json";
const ASKING: &str = "asking.json";
/// It's given up after this many ends in a row that got nothing further.
const MOST: u32 = 5;
/// Nobody is asked about a file again that ended everything this often.
const MOST_ASKED: u32 = 2;
/// The code of something that was given up for that.
pub const KEPT_FAILING: &str = "kept_failing";

/// `doing.json`
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Doing {
    /// None when it ended in order, or was asked to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    now: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    ended: BTreeMap<String, Times>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Times {
    /// How far it was when it began.
    far: u64,
    times: u32,
}

/// `asking.json`. Files are known by their SHA-256 here.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Asking {
    /// The version that asks. Another one may do better.
    by: String,
    now: Option<String>,
    ended: BTreeMap<String, u32>,
}

/// `tried.json`
#[derive(Debug, Default, Serialize, Deserialize)]
struct Tried(BTreeMap<String, Then>);

#[derive(Debug, Serialize, Deserialize)]
struct Then {
    at: String,
    mounts: u64,
    /// The version that tried.
    by: String,
}

impl Then {
    fn is_still_so(&self, facts: &Facts) -> bool {
        let at: Option<Timestamp> = self.at.parse().ok();
        let is_recent = at.is_some_and(|at| facts.now.duration_since(at).abs() < DAY);
        is_recent && self.mounts == facts.since.mounts && self.by == env!("CARGO_PKG_VERSION")
    }
}

impl Workspace<'_> {
    /// How far something is. It's another number whenever it got further, and
    /// that's all it says.
    pub fn how_far(&self, todo: &Todo) -> u64 {
        let mut far = DefaultHasher::new();
        match todo {
            Todo::List(id) => {
                let folder = self.folder.join(id);
                // Knowing which file it was that ended everything is further.
                for file in ["mark.json", "trouble.json"] {
                    fs::read(folder.join(file)).ok().hash(&mut far);
                }
            }
            Todo::Save { bundle, .. } => {
                let pieces = self.folder.join(bundle).join("pieces");
                crate::saved::done(&pieces).ok().hash(&mut far);
            }
            Todo::Check(id) => {
                let place = self.place(id).ok();
                let check = place
                    .as_ref()
                    .and_then(|place: &Place| place.check.as_ref());
                check.map(crate::check::Progress::far).hash(&mut far);
            }
            Todo::Out(id) => self.how_far_out(id).hash(&mut far),
            Todo::TakeIn(id) => {
                let place = self.place(id).ok();
                let coming = place.as_ref().and_then(|place| place.coming.as_ref());
                coming.map(|coming| (coming.done, coming.of)).hash(&mut far);
                place.map(|place| place.holds.len()).hash(&mut far);
            }
            Todo::ReadRest(id) => {
                let place = self.place(id).ok();
                let reading = place.as_ref().and_then(|place| place.reading.as_ref());
                reading.map(|read| (read.done, read.of)).hash(&mut far);
                place.map(|place| place.unlisted.len()).hash(&mut far);
            }
            // With the next recovery key it's another thing to do.
            Todo::Renew(_) => self.prints().ok().and_then(|of| of.now).hash(&mut far),
            Todo::Clear(_)
            | Todo::Import { .. }
            | Todo::Sort(_)
            | Todo::Tidy(_)
            | Todo::Index(_) => {}
        }
        far.finish()
    }

    /// Writes down that this is next. False when it ended everything so often
    /// that it isn't tried again, and then somebody has to say so.
    pub fn begins(&self, what: &str, far: u64) -> Done<bool> {
        let mut doing = self.doing();
        if let Some(was) = doing.now.take() {
            let times = doing.ended.entry(was).or_default();
            times.times += 1;
        }
        let times = doing.ended.entry(what.to_owned()).or_default();
        if times.far != far {
            *times = Times { far, times: 0 };
        }
        // It still counts when this is false, until somebody has said so and
        // it's over.
        let goes_on = times.times < MOST;
        doing.now = goes_on.then(|| what.to_owned());
        doing
            .ended
            .retain(|of, times| times.times > 0 || of == what);
        write_private_json(&self.folder.join(DOING), &doing)?;
        Ok(goes_on)
    }

    /// Whether the work in the background is at this right now. It's still said
    /// for a moment after that was cut off.
    pub fn is_at(&self, todo: &Todo) -> bool {
        self.doing().now == Some(format!("{todo:?}"))
    }

    /// It's over, whatever came of it.
    pub fn is_over(&self, what: &str) -> Done<()> {
        let mut doing = self.doing();
        doing.now = None;
        doing.ended.remove(what);
        match doing == Doing::default() {
            true => drop(disk::remove(&self.folder.join(DOING))?),
            false => write_private_json(&self.folder.join(DOING), &doing)?,
        }
        Ok(())
    }

    /// Whoever runs this was asked to end. If it has no time to do that in
    /// order, that's nobody's fault, and no file's either.
    pub fn was_asked_to_end(&self) -> Done<()> {
        let mut doing = self.doing();
        if doing.now.take().is_some() {
            write_private_json(&self.folder.join(DOING), &doing)?;
        }
        let mut asking = self.asking()?;
        if asking.now.take().is_some() {
            self.keep_asking(&asking)?;
        }
        Ok(())
    }

    /// Whoever asks an importer about a file says so first. False when that
    /// ended everything twice already.
    pub fn asks_about(&self, file: &str) -> Done<bool> {
        let mut asking = self.asking()?;
        if let Some(was) = asking.now.take() {
            *asking.ended.entry(was).or_default() += 1;
        }
        let times = asking.ended.get(file).copied().unwrap_or(0);
        let is_asked = times < MOST_ASKED;
        // Asked to end already, it may not get to hear the answer.
        let counts = is_asked && !self.stop.load(Ordering::Relaxed);
        asking.now = counts.then(|| file.to_owned());
        self.keep_asking(&asking)?;
        Ok(is_asked)
    }

    /// They said something about it, or that they can't.
    pub fn was_answered(&self) -> Done<()> {
        let mut asking = self.asking()?;
        if let Some(file) = asking.now.take() {
            // Whatever ended everything back then, it wasn't this.
            asking.ended.remove(&file);
        }
        self.keep_asking(&asking)
    }

    fn asking(&self) -> Done<Asking> {
        let asking: Asking = self.kept(ASKING)?;
        let by = env!("CARGO_PKG_VERSION");
        Ok(match asking.by == by {
            true => asking,
            false => Asking {
                by: by.to_owned(),
                ..Asking::default()
            },
        })
    }

    /// There can be thousands of them, and after a power cut this can be gone.
    /// So nothing waits for the disk.
    fn keep_asking(&self, asking: &Asking) -> Done<()> {
        let path = self.folder.join(ASKING);
        if asking.now.is_none() && asking.ended.is_empty() {
            return Ok(disk::remove(&path).map(drop)?);
        }
        let bytes = serde_json::to_vec(asking).map_err(std::io::Error::from)?;
        Ok(fs::write(path, bytes)?)
    }

    /// Leaves these alone for a day, unless something is mounted, the journal is
    /// another version or the owner asks for anything.
    pub fn were_tried(&self, todo: &[Todo], facts: &Facts) -> Done<()> {
        if todo.is_empty() {
            return Ok(());
        }
        let mut tried: Tried = self.kept(TRIED)?;
        tried.0.retain(|_, then| then.is_still_so(facts));
        let then = |todo: &Todo| {
            let then = Then {
                at: facts.now.to_string(),
                mounts: facts.since.mounts,
                by: env!("CARGO_PKG_VERSION").to_owned(),
            };
            (self.tried_as(todo), then)
        };
        tried.0.extend(todo.iter().map(then));
        self.keep(TRIED, &tried)
    }

    fn tried_as(&self, todo: &Todo) -> String {
        match todo {
            Todo::Renew(_) => format!("{todo:?} {:x}", self.how_far(todo)),
            _ => format!("{todo:?}"),
        }
    }

    /// Nothing counts as tried any more.
    pub fn try_again(&self) -> Done<()> {
        disk::remove(&self.folder.join(TRIED))?;
        Ok(())
    }

    /// What's left without what was tried already.
    pub fn untried(&self, todo: Vec<Todo>, facts: &Facts) -> Vec<Todo> {
        let tried: Tried = self.kept(TRIED).unwrap_or_default();
        let is_new = |todo: &Todo| {
            let then = tried.0.get(&self.tried_as(todo));
            !then.is_some_and(|then| then.is_still_so(facts))
        };
        todo.into_iter().filter(is_new).collect()
    }

    fn doing(&self) -> Doing {
        read_json(&self.folder.join(DOING)).unwrap_or_default()
    }

    /// Leaves it for the owner. False when there's no record that could say so.
    pub fn give_up(&self, todo: &Todo) -> Done<bool> {
        let code = || KEPT_FAILING.to_owned();
        let rest = || Rest::Waiting(Wait::Failed { code: code() });
        let (Todo::List(id) | Todo::Save { bundle: id, .. }) = todo else {
            match todo {
                Todo::Check(place) => {
                    let _lease = self.lease()?;
                    self.no_check(place, Some(code()))?;
                }
                Todo::Renew(place) => {
                    let _lease = self.lease()?;
                    self.wasnt_renewed(place, self.prints()?.now, code())?;
                    // That's said, and only leaving it alone for a while ends it.
                    return Ok(false);
                }
                Todo::Out(id) => self.give_up_out(id, code())?,
                Todo::TakeIn(place) => {
                    let _lease = self.lease()?;
                    self.stops_coming(place, rest())?;
                }
                Todo::ReadRest(place) => {
                    let _lease = self.lease()?;
                    self.stops_reading(place, rest())?;
                }
                _ => return Ok(false),
            }
            return Ok(true);
        };
        let _lease = self.lease()?;
        if self.is_finished(id) {
            return Ok(true);
        }
        let mut job = self.job(id).map_err(|_| WorkError::Damaged)?;
        match &mut job.saving {
            Some(saving) if job.rest == Rest::Listed => saving.rest = rest(),
            _ => job.rest = rest(),
        }
        self.write(id, "job.json", &job)?;
        Ok(true)
    }
}
