//! The event history of a page on another device, kept here as the device tells of it.

use std::collections::VecDeque;

use super::{Line, TraceView};
use crate::document::TRACE_CAPACITY;
use crate::remote::Happened;

#[derive(Debug, Default)]
pub(super) struct Heard {
    /// Whether the section was shown yet: from then on it's told of what happens, whichever section is shown.
    wanted: bool,
    lines: VecDeque<Line>,
    /// The number the next has.
    next: u64,
    /// How many aren't here any more, or never came, the link being too slow.
    gone: u64,
    /// Whether the panel is to show what's new.
    news: bool,
}

impl TraceView {
    /// Whether to ask the device for what happens in the page, the section being `shown` or not; and brings what it
    /// shows in step. Once a frame.
    pub(crate) fn needs(&mut self, shown: bool) -> bool {
        self.heard.wanted |= shown;
        if self.cleared != self.clear.peek() {
            self.cleared = self.clear.peek();
            self.heard.lines.clear();
            self.heard.gone = 0;
            self.heard.news = true;
        }
        let (selected, filtered, paused) = (self.selected.peek(), self.selected_only.peek(), self.paused.peek());
        let wants = self.heard.wanted && !paused;
        if shown {
            let another = filtered && self.last_selection != selected || self.last_filter != filtered;
            if self.heard.news || another {
                self.heard.news = false;
                (self.last_selection, self.last_filter) = (selected, filtered);
                let picked = |l: &&Line| !filtered || selected.is_some() && l.node == selected;
                self.lines
                    .set(self.heard.lines.iter().filter(picked).cloned().collect());
            }
            self.status.set(format!(
                "{} shown / {} retained; {} discarded{}",
                self.lines.with(Vec::len),
                self.heard.lines.len(),
                self.heard.gone,
                if paused { "; paused" } else { "" }
            ));
        }
        wants
    }

    /// Takes in what happened in the page, oldest first, after `missed` that the link was too slow for.
    pub(crate) fn hear(&mut self, missed: u32, events: Vec<Happened>) {
        // What was on its way when Pause was pressed.
        if self.paused.peek() {
            return;
        }
        let heard = &mut self.heard;
        heard.gone += u64::from(missed);
        for e in events {
            if heard.lines.len() == TRACE_CAPACITY {
                heard.lines.pop_front();
                heard.gone += 1;
            }
            let sequence = heard.next;
            heard.next += 1;
            heard.lines.push_back(Line {
                sequence,
                node: e.node,
                label: format!("#{sequence} {}", e.text),
            });
        }
        heard.news = true;
    }

    /// The page, or the app, is another now: what was heard of the last names elements that aren't in it.
    pub(crate) fn page_gone(&mut self) {
        self.heard.lines.clear();
        self.heard.gone = 0;
        self.heard.news = true;
    }
}
