//! The field for another name, by the one that something has. [`Editor`] has what's typed in it. Ported from VS Code's
//! `renameWidget.ts` (see `code/editor/LICENSE`).

use super::*;
use crate::code::Command;
use crate::document::focus::FocusFrom;
use crate::document::{Key, KeyOutcome, User};

const MARKUP: &str = r#"<ruin-code-rename><input type="text" aria-label="Rename input. Type new name and press Enter to commit." spellcheck="false" autocomplete="off"></ruin-code-rename>"#;

/// How many letters fit in the field at least, and how many more than the name has.
const LETTERS: f32 = 20.0;
const MORE: f32 = 1.1;

/// The field of one editor.
#[derive(Default)]
pub(super) struct Shown {
    /// The box and the field in it.
    nodes: Option<(NodeId, NodeId)>,
    on: bool,
    /// Who asked for it, and who is in it.
    asked: Option<User>,
    inside: Option<User>,
}

impl Document {
    /// `user` has asked for another name in editor `i`, and is in the field for it once that shows.
    pub(super) fn ask_for_rename(&mut self, user: User, i: usize) {
        self.code.list[i].rename.asked = Some(user);
    }

    /// Shows the field of editor `i` and puts someone in it, or hides it and has them be in the text again, as its editor has
    /// it. Says whether that changed anything.
    pub(super) fn sync_rename(&mut self, i: usize) -> bool {
        let view = &self.code.list[i];
        let (node, on) = (view.node, view.rename.on);
        let (Some(name), false) = (view.editor.renaming().cloned(), self.left_rename(i)) else {
            return on && self.hide_rename(i);
        };
        let Some((root, field)) = self.make_rename(i) else {
            return false;
        };
        let mut changed = false;
        // It's the editor's own when someone typed it.
        if self.value(field) != Some(name.text.as_str()) {
            changed |= self.set_value(field, &name.text).changed();
        }
        if !on {
            let letters = (name.text.chars().count() as f32 * MORE).max(LETTERS).ceil();
            self.set_attr(root, "style", Some(&format!("--ruin-code-name: {letters}ch")));
            self.set_class(root, "on", true);
            let asked = self.code.list[i].rename.asked.take();
            let here = || User::ALL.into_iter().find(|&user| self.focused(user) == Some(node));
            let user = asked.or_else(here);
            if let Some(user) = user {
                self.focus(user, Some(field), FocusFrom::Script);
                self.select(user, name.selected.start, name.selected.end);
            }
            changed = true;
        }
        let inside = User::ALL.into_iter().find(|&user| self.focused(user) == Some(field));
        let rename = &mut self.code.list[i].rename;
        (rename.on, rename.inside) = (true, inside);
        changed
    }

    /// Whether whoever was in the field is elsewhere, which is as good as Escape.
    fn left_rename(&self, i: usize) -> bool {
        let rename = &self.code.list[i].rename;
        let (Some((_, field)), Some(user)) = (rename.nodes, rename.inside) else {
            return false;
        };
        rename.on && self.focused(user) != Some(field)
    }

    fn hide_rename(&mut self, i: usize) -> bool {
        let view = &mut self.code.list[i];
        // What was asked with the name that was typed goes on.
        if view.editor.renaming().is_some() {
            view.editor.stop_renaming();
        }
        let (node, nodes) = (view.node, view.rename.nodes);
        (view.rename.on, view.rename.inside) = (false, None);
        let Some((root, field)) = nodes else { return false };
        for user in User::ALL {
            if self.focused(user) == Some(field) {
                self.focus(user, Some(node), FocusFrom::Script);
            }
        }
        self.set_class(root, "on", false).changed()
    }

    fn make_rename(&mut self, i: usize) -> Option<(NodeId, NodeId)> {
        let view = &self.code.list[i];
        if view.rename.nodes.is_some() {
            return view.rename.nodes;
        }
        let root = self.insert_own(view.boxes.space, MARKUP)?;
        let nodes = (root, self.part(root, "input")?);
        self.code.list[i].rename.nodes = Some(nodes);
        Some(nodes)
    }

    /// Puts the field by the name: under its line, or over it when there's no room.
    pub(super) fn place_rename(&mut self, view: &View) -> Option<bool> {
        let place = view.editor.renaming()?.range.start;
        let (root, _) = view.rename.nodes.filter(|_| view.rename.on)?;
        let at = self.code_place_in_sight(view, place);
        let changed = self.set_class(root, "away", at.is_none()).changed();
        let Some(at) = at else { return Some(changed) };
        let window = self.window_rect()?;
        let drawn = self.drawn_rect(root)?;
        let over = at.bottom() + drawn.h > window.bottom() && at.y - drawn.h >= window.y;
        let x = at.x.min(window.right() - drawn.w).max(window.x);
        let y = if over { at.y - drawn.h } else { at.bottom() };
        Some(changed | self.move_to(root, (x, y)))
    }

    /// What someone typed in `field`, when that's for a name. Says whether it is.
    pub(super) fn rename_changed(&mut self, field: NodeId) -> bool {
        let is = |view: &View| view.rename.nodes.is_some_and(|nodes| nodes.1 == field);
        let Some(i) = self.code.list.iter().position(is) else {
            return false;
        };
        let value = self.value(field).unwrap_or("").to_owned();
        self.code.list[i].editor.set_new_name(&value);
        true
    }

    /// Which code editor `node` is in the field for a name of.
    pub(super) fn rename_box_of(&self, node: NodeId) -> Option<usize> {
        let has = |view: &View| (view.rename.nodes).is_some_and(|nodes| self.tree.is_inside(node, nodes.0));
        self.code.list.iter().position(has)
    }

    /// The code editor that `user` is typing another name in.
    pub(super) fn renaming_code(&self, user: User) -> Option<usize> {
        self.rename_box_of(self.focused(user)?)
    }

    /// The box for another name in code editor `node`, while it's shown.
    pub(in crate::document) fn open_rename_box(&self, node: NodeId) -> Option<NodeId> {
        let rename = &self.code_view_of(node)?.rename;
        rename.nodes.filter(|_| rename.on).map(|nodes| nodes.0)
    }

    /// What a key means in the field, for a host that says what keys do.
    pub(super) fn rename_box_action(&mut self, user: User, key: Key) -> Option<KeyOutcome> {
        let i = self.renaming_code(user)?;
        let command = match key {
            Key::Enter => Command::AcceptRename,
            Key::Escape => Command::CancelRename,
            _ => return None,
        };
        Some(self.run_in_code(user, i, command))
    }
}
