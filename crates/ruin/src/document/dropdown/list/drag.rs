//! Pointer range selection. A gesture owns its anchor and its immutable pre-drag selection.
use crate::hash::FastSet;
use std::sync::Arc;

use crate::document::{
    Document, NodeId,
    focus::{KeyOutcome, User},
};

#[derive(Debug)]
pub(crate) struct ListDrag {
    pub(crate) node: NodeId,
    anchor: NodeId,
    origin: NodeId,
    multiple: bool,
    /// None replaces the selection; Some adds/removes the range against the starting set.
    toggle: Option<bool>,
    base: FastSet<NodeId>,
}

impl Document {
    pub(crate) fn start_list_drag(&self, user: User, origin: NodeId) -> Option<Arc<ListDrag>> {
        let s = self
            .selects
            .list
            .iter()
            .find(|s| s.list && self.tree.is_inside(origin, s.shown))?;
        if self.attr(s.node, "disabled").is_some() || !self.focus_shown(s.node) {
            return None;
        }
        let &(option, mirror) = s.mirrors.iter().find(|&&(_, m)| self.tree.is_inside(origin, m))?;
        if self.option_disabled(option) || !self.focus_shown(mirror) {
            return None;
        }
        let mods = self.modifiers(user);
        let toggle = (s.multiple && (mods.ctrl || mods.meta)).then(|| !s.picked.contains(&option));
        let anchor = if s.multiple && mods.shift && toggle.is_none() {
            s.anchor[user.index()].unwrap_or(option)
        } else {
            option
        };
        Some(Arc::new(ListDrag {
            node: s.node,
            anchor,
            origin: option,
            multiple: s.multiple,
            toggle,
            base: if toggle.is_some() {
                s.picked.iter().copied().collect()
            } else {
                FastSet::default()
            },
        }))
    }

    /// Updates a captured drag from the live tree and geometry. Returning None cancels it: an edit
    /// may remove/reparent its anchor, disable/hide its select or change the select's shape.
    pub(crate) fn move_list_drag(&mut self, user: User, drag: &ListDrag, x: f32, y: f32) -> Option<(KeyOutcome, f32)> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let i = self.select_index(drag.node)?;
        let s = &self.selects.list[i];
        if !s.list
            || s.multiple != drag.multiple
            || self.attr(s.node, "disabled").is_some()
            || !self.focus_shown(s.node)
            || self.focused(user) != Some(s.node)
        {
            return None;
        }
        let options = self.options_of(s.node);
        let anchor = options.iter().position(|&o| o == drag.anchor)?;
        if !options.contains(&drag.origin) || self.option_disabled(drag.origin) {
            return None;
        }
        let (_, local_y) = self.point_in(s.shown, x, y)?;
        let frame = &self.current.as_ref()?.0;
        let list_box = frame.layout.box_of(s.shown)?;
        let padding = list_box.padding_box();
        let top = padding.y - list_box.rect.y;
        let bottom = top + padding.h;
        let scroll = self.scroll_offset(s.shown).1;
        let mut nearest = None;
        let mut distance = f32::INFINITY;
        let mut available = FastSet::default();
        for &(option, mirror) in &s.mirrors {
            if self.tree.get(option).is_none() || !self.focus_shown(mirror) {
                continue;
            }
            let Some(b) = frame.layout.box_of(mirror) else { continue };
            if !self.option_disabled(option) {
                available.insert(option);
            }
            let row_top = b.rect.y - list_box.rect.y - scroll;
            let row_bottom = row_top + b.rect.h;
            if row_bottom <= top || row_top >= bottom || b.rect.h <= 0.0 {
                continue;
            }
            let d = (local_y - local_y.clamp(row_top, row_bottom)).abs();
            if d < distance {
                distance = d;
                nearest = Some(option);
            }
        }
        // Nothing visible/eligible is not a reason to clear the existing selection.
        let to = nearest?;
        let target = options.iter().position(|&o| o == to)?;
        let picked = options
            .iter()
            .enumerate()
            .filter_map(|(at, &o)| {
                if !drag.multiple && !available.contains(&to) {
                    return s.picked.contains(&o).then_some(o);
                }
                let within = if drag.multiple {
                    (anchor.min(target)..=anchor.max(target)).contains(&at)
                } else {
                    o == to
                };
                let on = match drag.toggle {
                    Some(on) if within && available.contains(&o) => on,
                    Some(_) => drag.base.contains(&o),
                    None => within && available.contains(&o),
                };
                on.then_some(o)
            })
            .collect::<Vec<_>>();
        let node = s.node;
        let range = self.scroll_range(s.shown).map_or(0.0, |r| r.1);
        let speed = if local_y < top && scroll > 0.0 {
            -(30.0 + (top - local_y) * 8.0).min(600.0)
        } else if local_y > bottom && scroll < range {
            (30.0 + (local_y - bottom) * 8.0).min(600.0)
        } else {
            0.0
        };
        let changed = picked != s.picked;
        if changed {
            self.show_picked(i, picked);
        }
        self.selects.list[i].anchor[user.index()] = Some(drag.anchor);
        // Setting active normally scrolls it into view. Pointer selection stays in the visible
        // rows; autoscroll controls the viewport continuously rather than jumping to an endpoint.
        if available.contains(&to) {
            self.set_active_scrolling(i, Some(to), false);
        }
        Some((super::outcome(changed, node), speed))
    }

    pub(crate) fn scroll_list_drag(&mut self, drag: &ListDrag, delta: f32) {
        if let Some(i) = self.select_index(drag.node) {
            self.scroll_by(self.selects.list[i].shown, (0.0, delta));
        }
    }
}
