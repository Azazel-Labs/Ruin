//! The small box that says something at a place in the text, such as that there's no definition. Ported from VS Code's
//! `messageController.ts` (see `code/editor/LICENSE`).

use super::*;
use crate::document::{KeyOutcome, User};
use crate::layout::Rect;

const MARKUP: &str = r#"<ruin-code-message role="alert"><ruin-code-message-text></ruin-code-message-text><ruin-code-message-arrow></ruin-code-message-arrow></ruin-code-message>"#;

/// How far the box is from its line, which is where its arrow is, and how far it starts before its place.
const ARROW: f32 = 8.0;
const BEFORE: f32 = 6.0;

/// How many lines the mouse may be away from it, or from where it was at first.
const AWAY: usize = 3;

/// The box of one editor.
#[derive(Default)]
pub(super) struct Shown {
    nodes: Option<(NodeId, NodeId)>,
    /// Someone was in the editor when it was shown, and it goes when they leave.
    here: bool,
    /// The lines that the mouse may be on.
    within: Option<Range<usize>>,
}

impl Document {
    /// Says at the cursor of editor `i` that what someone tried would change text that's only to be read.
    pub(super) fn refuse_edit(&mut self, i: usize) -> KeyOutcome {
        let view = &mut self.code.list[i];
        view.editor.show_notice(view.caret(), "Cannot edit in read-only editor");
        view.reveal = Some(Reveal::Near);
        KeyOutcome::Caret(view.node)
    }

    /// `user`'s mouse is at `at`, which is enough for the message of editor `i` to go when that's far from it.
    pub(super) fn point_by_message(&mut self, i: usize, at: (f32, f32)) {
        let view = &self.code.list[i];
        let Some(place) = view.editor.notice().map(|notice| notice.place) else {
            return;
        };
        let Some(line) = self.point_in_code(view, at).map(|pointed| pointed.line()) else {
            return;
        };
        let view = &mut self.code.list[i];
        let within = (view.message.within).get_or_insert(place.line.saturating_sub(AWAY)..line + AWAY + 1);
        if !within.contains(&line) {
            view.editor.close_notice();
        }
    }

    /// Has the box say what the editor does. Says whether that changed anything.
    pub(super) fn sync_message(&mut self, view: &mut View) -> bool {
        let here = User::ALL
            .iter()
            .any(|&user| self.focused(user).is_some_and(|n| self.tree.is_inside(n, view.node)));
        if view.editor.notice().is_some() && view.message.here && !here {
            view.editor.close_notice();
        }
        let Some(notice) = view.editor.notice() else {
            (view.message.here, view.message.within) = (false, None);
            let root = view.message.nodes.map(|nodes| nodes.0);
            return root.is_some_and(|root| self.set_class(root, "on", false).changed());
        };
        view.message.here = here;
        let Some((root, text)) = view.message.nodes.or_else(|| {
            let root = self.insert_own(view.boxes.space, MARKUP)?;
            Some((root, self.part(root, "ruin-code-message-text")?))
        }) else {
            return false;
        };
        view.message.nodes = Some((root, text));
        self.set_class(root, "on", true).changed() | self.set_text(text, &notice.text).changed()
    }

    /// Puts the box by its place: over the line, or under it when there's no room.
    pub(super) fn place_message(&mut self, view: &View) -> Option<bool> {
        let place = view.editor.notice()?.place;
        let (root, _) = view.message.nodes?;
        let at = self.code_place_in_sight(view, place);
        let mut changed = self.set_class(root, "away", at.is_none()).changed();
        let Some(at) = at else { return Some(changed) };
        let window = self.window_rect()?;
        let drawn = self.drawn_rect(root)?;
        let over = at.y - ARROW - drawn.h;
        let under = over < window.y;
        changed |= self.set_class(root, "under", under).changed();
        let x = (at.x - BEFORE).min(window.right() - drawn.w).max(window.x);
        let y = if under { at.bottom() + ARROW } else { over };
        Some(changed | self.move_to(root, (x, y)))
    }

    /// The part of the page that the window shows.
    pub(super) fn window_rect(&self) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        let (sx, sy) = self.page_scroll;
        Some(Rect::new(sx, sy, frame.viewport.width, frame.viewport.height))
    }

    /// Where a place in the text is drawn, as [`Document::code_place_rect`] says, when its line isn't scrolled out of view.
    pub(super) fn code_place_in_sight(&self, view: &View, place: Place) -> Option<Rect> {
        let inside = self.drawn_rect(view.boxes.scroll)?;
        let seen = |r: &Rect| r.y + r.h / 2.0 > inside.y && r.y + r.h / 2.0 < inside.bottom();
        self.code_place_rect(view, place).filter(seen)
    }

    pub(super) fn is_in_message(&self, node: NodeId) -> bool {
        let has = |view: &View| {
            view.message
                .nodes
                .is_some_and(|(root, _)| self.tree.is_inside(node, root))
        };
        self.code.list.iter().any(has)
    }

    /// The box that says something at a place in code editor `node`, while it does.
    pub(in crate::document) fn open_message(&self, node: NodeId) -> Option<NodeId> {
        let view = self.code_view_of(node)?;
        view.editor.notice()?;
        view.message.nodes.map(|(root, _)| root)
    }
}
