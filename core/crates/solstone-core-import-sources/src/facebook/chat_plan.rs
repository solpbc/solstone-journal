// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which Messenger chats to bring in, and who the owner is in them.

use std::io;

use solstone_core_format::content::segment_items::MESSENGER_PREFIX;

use super::MESSENGER;
use super::messages::Chats;
use super::plan::detail;
use crate::chats::{
    Chat, Days, Kept, Place, Reach, Rules, by_words, called, owner, reach, write_chats,
};
use crate::takeout::plan::ProductPlan;

pub(super) const MESSENGER_CHATS: Rules = Rules {
    product: MESSENGER,
    prefix: MESSENGER_PREFIX,
    judge: by_words,
    ids: false,
    own: None,
};

/// One plan for each stream written to. `lead` is the plan whose choices and
/// lines the review shows, and `rows` is what the journal holds. Returns whether
/// every chat file could be read.
pub(super) fn plan(
    found: Chats,
    profile: Option<String>,
    rows: Vec<Kept>,
    at: &Place<'_>,
    lead: &mut ProductPlan,
) -> io::Result<(Vec<ProductPlan>, bool)> {
    let Chats { chats, unreadable } = found;
    if chats.is_empty() && unreadable.is_empty() {
        return Ok((Vec::new(), true));
    }
    let reach = reach(&MESSENGER_CHATS, lead, at.selection, at.today)?;
    if matches!(reach, Reach::Nothing) {
        lead.lines.push(detail("chats", &chats.len().to_string()));
        return Ok((Vec::new(), true));
    }
    let whole = unreadable.is_empty();
    // These paths hold people's names.
    lead.asides
        .extend(unreadable.iter().map(|path| detail("unreadable", path)));
    if chats.is_empty() {
        return Ok((Vec::new(), whole));
    }
    let owner = owner(&MESSENGER_CHATS, lead, at.selection, &chats, profile)?;
    let (Some(owner), Reach::From(from)) = (owner, reach) else {
        lead.ready = false;
        return Ok((Vec::new(), whole));
    };

    // `None` is earlier than any day.
    let days = Days {
        from: from.max(at.from),
        through: at.through,
    };

    let (mut unwritten, mut mine) = (0, Vec::new());
    for chat in chats {
        if chat.people.iter().filter(|name| **name == owner).count() > 1 {
            lead.asides
                .push(detail("twoyou", &called(&MESSENGER_CHATS, &chat, &owner)));
        } else if !chat.senders.contains(&owner) {
            unwritten += 1;
        } else {
            mine.push(chat);
        }
    }

    // One ZIP can hold both downloads. The encrypted chats are matched against
    // the others as if those had already been brought in.
    let passes = [false, true]
        .map(|encrypted| mine.iter().filter(|c| c.encrypted == encrypted).collect())
        .into();
    let plans = write_chats(&MESSENGER_CHATS, &owner, passes, rows, days, at, lead)?;
    let total = |count: fn(&Chat) -> usize| mine.iter().map(count).sum::<usize>();
    for (key, count) in [
        ("notyours", unwritten),
        ("unsent", total(|chat| chat.unsent)),
        ("wordless", total(|chat| chat.wordless)),
        ("messagesundated", total(|chat| chat.undated)),
    ] {
        if count > 0 {
            lead.lines.push(detail(key, &count.to_string()));
        }
    }
    Ok((plans, whole))
}
