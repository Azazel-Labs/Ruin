//! What the inspector's sections show of a page on another device, as it's told of it: values, where a page here would be
//! read.

use super::super::*;
use crate::outline::cascade::{CascadeAsk, Link};
use crate::reflector::cost::CostWatch;
use crate::remote::Happened;
use crate::render::FrameReport;

/// What the sections shown need to be told of the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Needs {
    pub(super) cost: CostWatch,
    pub(super) elements: bool,
    pub(super) element: Option<NodeId>,
    /// Whether that element is outlined on the device.
    pub(super) mark: bool,
    pub(super) cascade: Option<CascadeAsk>,
    pub(super) motion: bool,
    pub(super) events: bool,
}

impl Reflector {
    /// What to ask the device for: once a frame, after [`Reflector::update`].
    pub(super) fn needs(&mut self) -> Needs {
        let shown = |name| self.layout.with(|l| sections::shown(l, name));
        Needs {
            elements: shown(sections::ELEMENTS) || shown(sections::PROBLEMS) || self.follow.peek(),
            element: self.selected.peek(),
            cost: self.cost.watch(),
            mark: false,
            cascade: self.cascade.needs(),
            motion: self.motion.needs(),
            events: self.trace.needs(shown(sections::EVENTS)),
        }
    }

    /// The picked element as a selector, once the device said what it is.
    pub(super) fn selected_name(&self) -> Option<String> {
        self.selected.peek()?;
        Some(self.shown.with(|d| d.selector.clone())).filter(|s| !s.is_empty())
    }

    /// Whether picks want what's painted, not what takes the pointer.
    pub(super) fn picks_painted(&self) -> bool {
        self.painted.peek()
    }

    /// Shows the page's elements and problems, and picks the one that has the keyboard when that's followed.
    pub(super) fn show_elements(&mut self, lines: Vec<Line>, problems: Vec<String>, focused: Option<NodeId>) {
        // A page loaded again shares no element with the one before.
        let again = self.all.with(|old| tree::same_places(old, &lines));
        if let Some(again) = again {
            self.carry_over(|n| again.get(&n).copied());
        }
        self.all.set(lines);
        self.found.set(problems);
        if self.follow.peek() {
            self.follow_to(focused);
        } else {
            self.followed = None;
        }
    }

    /// Shows what there is to say of element `node`, if it's still the one picked: with nothing to say, it's gone.
    pub(super) fn show_details(&mut self, node: NodeId, details: Details) {
        if self.selected.peek() != Some(node) {
            return;
        }
        if details.selector.is_empty() {
            self.selected.set(None);
        }
        self.shown.set(details);
    }

    /// Shows the cascade of element `node`, in words, with the elements a value of it comes through.
    pub(super) fn show_cascade(&mut self, node: NodeId, text: String, links: Vec<(NodeId, String)>) {
        if self.selected.peek() == Some(node) {
            let links = links.into_iter().map(|(node, label)| Link { node, label }).collect();
            self.cascade.show_text(text, links);
        }
    }

    /// Shows what moves element `node`, in words.
    pub(super) fn show_motion(&mut self, node: NodeId, text: String) {
        if self.selected.peek() == Some(node) {
            self.motion.show_text(text);
        }
    }

    /// Takes in what happened in the page.
    pub(super) fn show_events(&mut self, missed: u32, events: Vec<Happened>) {
        self.trace.hear(missed, events);
    }

    /// Takes in the reports of the page's frames.
    pub(super) fn show_frames(&mut self, reports: Vec<FrameReport>) {
        self.cost.hear(reports);
    }

    /// Takes a click at (`x`, `y`) of the page as [`Reflector::pick`] does. False when it's the device that has to say
    /// which element is there ([`Reflector::picked`]).
    pub(super) fn pick_elsewhere(&mut self, x: f32, y: f32) -> bool {
        let recorded = self.cost.pick_recorded(x, y);
        if let Some(Some(node)) = recorded {
            self.selected.set(Some(node));
            self.open_to(Some(node));
        }
        self.picking.set(false);
        self.frame.pick(x, y);
        recorded.is_some()
    }

    /// While Pick is on, follows the pointer to (`x`, `y`) of the page as [`Reflector::hover`] does. False when it's the
    /// device that has to say which element is there ([`Reflector::picked`]).
    pub(super) fn hover_elsewhere(&mut self, x: f32, y: f32) -> bool {
        let recorded = self.cost.pick_recorded(x, y);
        if let Some(Some(node)) = recorded {
            self.selected.set(Some(node));
        }
        recorded.is_some()
    }

    /// Picks the element the device says is at the point clicked, or pointed at.
    pub(super) fn picked(&mut self, node: NodeId) {
        let node = match self.widgets.peek() {
            true => self.all.with(|all| tree::widget_of(all, node)).unwrap_or(node),
            false => node,
        };
        self.selected.set(Some(node));
        self.open_to(Some(node));
    }

    /// Where what's picked is on the page, as last told of.
    pub(super) fn highlight_elsewhere(&self) -> Option<Rect> {
        if self.frame.is_open()
            && let Some(quad) = self.frame.highlight()
        {
            return Some(quad);
        }
        self.cost
            .highlight(self.selected.peek())
            .or_else(|| self.selected.peek().and_then(|_| self.shown.with(|d| d.rect)))
    }

    /// The page, or the app, is another now.
    pub(super) fn page_gone(&mut self) {
        self.selected.set(None);
        self.shown.set(Details::default());
        self.all.set(Vec::new());
        self.found.set(Vec::new());
        self.followed = None;
        self.cost.page_gone();
        self.trace.page_gone();
    }
}
