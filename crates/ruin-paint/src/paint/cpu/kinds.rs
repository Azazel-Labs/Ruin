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
/// What nests other than clips, transforms and opacity, which are opened again around a command alone
/// ([`Opened`]): a list with none is drawn command by command, each inside those around it alone.
pub(super) const TANGLES: u8 = 32;

/// No command: what a command outside every other has as its parent.
const NONE: u32 = u32::MAX;

/// The kinds of each of a list's commands, as bits, and how many commands have each.
#[derive(Default)]
pub(super) struct Kinds {
    of: Vec<u8>,
    count: [u32; 6],
    /// For each command, the clip, transform or opacity that holds it most closely ([`NONE`] if none does), while
    /// `shaped`: worked out again once what nests changed. Empty if what nests doesn't pair up.
    parents: Vec<u32>,
    shaped: bool,
    /// Whether what nests changed, in the list counted last.
    reshaped: bool,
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
    if k & NESTS != 0 && plain(cmd).is_none() && !matches!(cmd, Cmd::PopClip | Cmd::PopTransform | Cmd::PopOpacity) {
        k |= TANGLES;
    }
    k
}

/// What closes `cmd`, if it's a clip, transform or opacity opening.
fn plain(cmd: &Cmd) -> Option<Cmd> {
    match cmd {
        Cmd::PushClip(_) | Cmd::PushClipPath(_) => Some(Cmd::PopClip),
        Cmd::PushTransform(_) => Some(Cmd::PopTransform),
        Cmd::PushOpacity { .. } => Some(Cmd::PopOpacity),
        _ => None,
    }
}

impl Kinds {
    /// Counts `list`'s commands: with `changed`, only those in it again, the others being as the list drawn last
    /// had them; if that list had another length, all of them.
    pub(super) fn count(&mut self, list: &DisplayList, changed: Option<&[Range<usize>]>) {
        let n = list.cmds.len();
        match changed.filter(|_| self.of.len() == n) {
            Some(ranges) => {
                self.reshaped = false;
                for i in ranges.iter().flat_map(|r| r.start.min(n)..r.end.min(n)) {
                    let was = self.of[i];
                    self.take(was, -1);
                    self.of[i] = kinds(&list.cmds[i]);
                    self.take(self.of[i], 1);
                    self.reshaped |= (was | self.of[i]) & NESTS != 0;
                }
                self.shaped &= !self.reshaped;
            }
            None => {
                (self.shaped, self.reshaped) = (false, true);
                self.of.clear();
                self.of.extend(list.cmds.iter().map(kinds));
                self.count = [0; 6];
                for k in 0..self.of.len() {
                    self.take(self.of[k], 1);
                }
            }
        }
    }

    /// The next list's commands aren't in the last one's places: they're all counted.
    pub(super) fn forget(&mut self) {
        self.of.clear();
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

    /// Whether the commands of `list` (counted) that `changed` are drawn each inside the clips, transforms and
    /// opacity around it alone ([`Opened`]): nothing else nests, what nests pairs up, and none of those changed.
    pub(super) fn plain(&mut self, list: &DisplayList, changed: &[bool]) -> bool {
        if self.reshaped || self.any(TANGLES) || changed.iter().zip(&self.of).any(|(&c, &k)| c && k & NESTS != 0) {
            return false;
        }
        if !self.shaped {
            self.shape(list);
        }
        self.parents.len() == list.cmds.len()
    }

    /// Works out each command's parent ([`Kinds::parents`]).
    fn shape(&mut self, list: &DisplayList) {
        self.shaped = true;
        self.parents.clear();
        let mut open: Vec<u32> = Vec::new();
        for (i, cmd) in list.cmds.iter().enumerate() {
            self.parents.push(open.last().copied().unwrap_or(NONE));
            if plain(cmd).is_some() {
                open.push(i as u32);
            } else if closes(cmd) {
                // What closes must close what's open, and nothing else.
                match open.pop().and_then(|o| plain(&list.cmds[o as usize])) {
                    Some(c) if std::mem::discriminant(&c) == std::mem::discriminant(cmd) => {}
                    _ => return self.parents.clear(),
                }
            }
        }
    }
}

/// The clips, transforms and opacity open in a raster ([`Kinds::plain`]): those around each command, opened in
/// turn, as the walk through every command would have them open there.
#[derive(Default)]
pub(super) struct Opened {
    /// What's open, outermost first, and the commands around the one to open to, innermost first.
    open: Vec<u32>,
    around: Vec<u32>,
    /// How many of what's open are opacity.
    pub(super) fading: usize,
}

impl Opened {
    /// Opens in `r` what's around command `i` of `list`, as `kinds` has it, closing what isn't.
    pub(super) fn to(
        &mut self,
        i: usize,
        (list, kinds): (&DisplayList, &Kinds),
        r: &mut Raster,
        engine: &mut dyn GlyphSource,
    ) {
        self.around.clear();
        let mut p = kinds.parents[i];
        while p != NONE {
            self.around.push(p);
            p = kinds.parents[p as usize];
        }
        let kept = (self.open.iter().zip(self.around.iter().rev()))
            .take_while(|(a, b)| a == b)
            .count();
        while self.open.len() > kept {
            self.close(list, r, engine);
        }
        for k in (0..self.around.len() - kept).rev() {
            let o = self.around[k] as usize;
            match drawn_at(list, o) {
                Some(cmd) => self.open(o, &cmd, list, r, engine),
                None => self.open(o, &list.cmds[o], list, r, engine),
            }
            self.open.push(o as u32);
        }
    }

    /// Closes all that's open in `r`.
    pub(super) fn close_all(&mut self, list: &DisplayList, r: &mut Raster, engine: &mut dyn GlyphSource) {
        while !self.open.is_empty() {
            self.close(list, r, engine);
        }
    }

    fn open(&mut self, i: usize, cmd: &Cmd, list: &DisplayList, r: &mut Raster, engine: &mut dyn GlyphSource) {
        // Opacity fades what's drawn, which then covers nothing whole: the raster measures through clips and
        // transforms alone.
        match cmd {
            Cmd::PushOpacity { .. } => self.fading += 1,
            _ => r.draw(list, i, cmd, engine),
        }
    }

    fn close(&mut self, list: &DisplayList, r: &mut Raster, engine: &mut dyn GlyphSource) {
        let Some(o) = self.open.pop() else { return };
        match plain(&list.cmds[o as usize]) {
            Some(Cmd::PopOpacity) => self.fading -= 1,
            Some(c) => r.cmd(&c, &list.glyphs, engine),
            None => {}
        }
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
        let shape = RRect::new(crate::paint::Rect::new(0.0, 0.0, 10.0, 10.0), [0.0; 4]);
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
