//! What a list's commands are, counted by kind and kept from drawing to drawing: a drawing that changed a few
//! commands counts only those again, rather than going through the whole list to learn what's in it.

use std::ops::Range;

use super::*;

/// What opens or closes, or reads or asks for what's drawn beyond itself: a list with none is drawn command by
/// command, each through the page's own transform and clips alone ([`Kinds::flat`]).
pub(super) const NESTS: u8 = 1;
/// What can't be drawn in bands ([`band::unbandable`]).
pub(super) const UNBANDABLE: u8 = 2;
/// What [`viewport::filter_margin`] pads the page for.
pub(super) const FILTERS: u8 = 4;
/// A projection, which [`Raster::plan`] plans the layers of.
pub(super) const PROJECTS: u8 = 8;
/// An effect, drawn again as the clock moves.
pub(super) const EFFECTS: u8 = 16;

/// The kinds of each of a list's commands, as bits, and how many commands have each.
#[derive(Default)]
pub(super) struct Kinds {
    of: Vec<u8>,
    count: [u32; 5],
}

/// The kinds of `cmd`.
fn kinds(cmd: &Cmd) -> u8 {
    let mut k = 0;
    if opens(cmd)
        || closes(cmd)
        || matches!(
            cmd,
            Cmd::MaskContent | Cmd::Backdrop { .. } | Cmd::Host { .. } | Cmd::Effect { .. }
        )
    {
        k |= NESTS;
    }
    if band::unbandable(cmd) {
        k |= UNBANDABLE;
    }
    if matches!(cmd, Cmd::PushFilter(_) | Cmd::Backdrop { .. }) {
        k |= FILTERS;
    }
    if matches!(cmd, Cmd::PushProjection(_)) {
        k |= PROJECTS;
    }
    if matches!(cmd, Cmd::Effect { .. }) {
        k |= EFFECTS;
    }
    k
}

impl Kinds {
    /// Counts `list`'s commands: with `changed`, only those in it again, the others being as the list drawn last
    /// had them; if that list had another length, all of them.
    pub(super) fn count(&mut self, list: &DisplayList, changed: Option<&[Range<usize>]>) {
        let n = list.cmds.len();
        match changed.filter(|_| self.of.len() == n) {
            Some(ranges) => {
                for i in ranges.iter().flat_map(|r| r.start.min(n)..r.end.min(n)) {
                    self.take(self.of[i], -1);
                    self.of[i] = kinds(&list.cmds[i]);
                    self.take(self.of[i], 1);
                }
            }
            None => {
                self.of.clear();
                self.of.extend(list.cmds.iter().map(kinds));
                self.count = [0; 5];
                for k in 0..self.of.len() {
                    self.take(self.of[k], 1);
                }
            }
        }
    }

    /// Counts a command of kinds `k` in (`by` 1) or out (-1).
    fn take(&mut self, k: u8, by: i32) {
        for (bit, count) in self.count.iter_mut().enumerate() {
            if k & (1 << bit) != 0 {
                *count = count.wrapping_add_signed(by);
            }
        }
    }

    /// Whether any command is of kind `k` (one bit).
    pub(super) fn any(&self, k: u8) -> bool {
        self.count[k.trailing_zeros() as usize] > 0
    }

    /// Whether nothing opens, closes or reads beyond itself ([`NESTS`]).
    pub(super) fn flat(&self) -> bool {
        !self.any(NESTS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counted again where random commands changed, a list's kinds are as counted afresh.
    #[test]
    fn kinds_counted_where_changed_are_as_counted_afresh() {
        let mut x = 0x5be0_cd19u32;
        let mut next = move |n: u32| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x % n
        };
        let shape = RRect::new(crate::Rect::new(0.0, 0.0, 10.0, 10.0), [0.0; 4]);
        let pick = |k: u32| match k {
            0 => Cmd::PushOpacity { opacity: 0.5 },
            1 => Cmd::PopOpacity,
            2 => Cmd::PushFilter(Vec::new().into()),
            3 => Cmd::PopFilter,
            4 => Cmd::PushProjection([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            5 => Cmd::PopProjection,
            6 => Cmd::MaskContent,
            _ => Cmd::Fill {
                shape,
                paint: Paint::Solid(Color::WHITE),
                joins: [false; 4],
            },
        };
        let (mut kept, mut fresh) = (Kinds::default(), Kinds::default());
        let mut flats = 0;
        for round in 0..300 {
            let mut list = DisplayList {
                cmds: (0..12).map(|_| pick(next(8) + next(4) * 8)).collect(),
                ..DisplayList::default()
            };
            kept.count(&list, None);
            for _ in 0..4 {
                let mut changed = Vec::new();
                for _ in 0..next(4) {
                    let i = next(12) as usize;
                    list.cmds[i] = pick(next(8) + next(4) * 8);
                    changed.push(i..(i + 1 + next(2) as usize).min(12));
                }
                kept.count(&list, Some(&changed));
                fresh.count(&list, None);
                assert_eq!((&kept.of, kept.count), (&fresh.of, fresh.count), "round {round}");
                flats += usize::from(kept.flat());
            }
        }
        assert!(flats > 50, "{flats} flat lists");
    }
}
