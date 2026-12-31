//! One player's input among a game's pages. macroquad gives each page all of it, so they tell each other here what they
//! took: a page updated later in the frame is behind those before it.

use std::cell::RefCell;

use ruin::{Document, FocusDomain, Takes};

use super::{Event, typing};

#[derive(Default)]
struct Shared {
    /// The pages updated so far in this frame: one that comes again begins the next.
    seen: Vec<u64>,
    /// Which of the frame's events pages took, from the last one back: a page that's new has fewer than the others.
    taken: Vec<bool>,
    /// The page the player is typing in.
    typing: Option<u64>,
    /// One page has the player's focus: a click on one's field ends the typing in another's.
    focus: FocusDomain,
}

thread_local! {
    static SHARED: RefCell<Shared> = RefCell::default();
}

/// What the pages before this one left of a frame's events, and what this one takes of them.
#[derive(Default)]
pub(crate) struct Left {
    /// Whether each of the events is taken, in their order.
    taken: Vec<bool>,
    /// The player is typing in another page.
    pub typed_elsewhere: bool,
}

impl Left {
    /// Begins the update of `page`, which has `events`.
    pub fn begin(page: u64, doc: &mut Document, events: usize) -> Left {
        SHARED.with_borrow_mut(|s| {
            if s.seen.contains(&page) {
                s.seen.clear();
                s.taken.clear();
            }
            s.seen.push(page);
            doc.join_focus_domain(&s.focus);
            Left {
                taken: (0..events)
                    .map(|i| s.taken.get(events - 1 - i) == Some(&true))
                    .collect(),
                typed_elsewhere: s.typing.is_some_and(|t| t != page),
            }
        })
    }

    pub fn is_taken(&self, event: usize) -> bool {
        self.taken.get(event) == Some(&true)
    }

    pub fn take(&mut self, event: usize) {
        if let Some(taken) = self.taken.get_mut(event) {
            *taken = true;
        }
    }

    /// Ends the update of `page`, for those behind it. One that's a window leaves them no key.
    pub fn end(mut self, page: u64, doc: &Document, shown: bool, events: &[Event]) {
        if shown && doc.takes() == Takes::Everywhere {
            for (taken, event) in self.taken.iter_mut().zip(events) {
                *taken |= matches!(event, Event::Key { .. } | Event::Char(_));
            }
        }
        SHARED.with_borrow_mut(|s| {
            let events = self.taken.len();
            s.taken.resize(s.taken.len().max(events), false);
            for (i, taken) in self.taken.into_iter().enumerate() {
                s.taken[events - 1 - i] |= taken;
            }
            if shown && typing(doc) {
                s.typing = Some(page);
            } else if s.typing == Some(page) {
                s.typing = None;
            }
        });
    }
}

/// `page` is gone.
pub(crate) fn forget(page: u64) {
    // Quitting drops thread locals too, in an order of its own.
    let _ = SHARED.try_with(|s| {
        let mut s = s.borrow_mut();
        s.seen.retain(|p| *p != page);
        s.typing = s.typing.filter(|t| *t != page);
    });
}
