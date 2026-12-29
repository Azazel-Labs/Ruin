//! Transforms that change from frame to frame: what patches and builds saw of how each moved and zoomed, by which the
//! builds after make those that change again and again (a map panned and zoomed) ones a patch can change alone.

use super::*;
use ruin_css::sort::Sort as _;

/// The instances and records last uploaded, and the atlas epoch their glyphs are from, if all are: a full build
/// moves a glyph run's instances from there when the run only moved by whole pixels.
#[derive(Default)]
pub(crate) struct Prev {
    pub(crate) hot: Vec<Hot>,
    pub(crate) records: Vec<CmdRecord>,
    pub(crate) epoch: Option<u32>,
    /// By transform, in the order they're opened, how a patch changed it ([`MOVED`], [`ZOOMED`];
    /// `RenderCore::xf_moved`), and by the commands that opened them, which a list of another length goes by.
    pub(crate) moved: Vec<u8>,
    pub(crate) moved_by: Option<MarksByCmd>,
    /// By transform, likewise, the scale its programs were cut for, or are to be ([`XfInfo::cut`];
    /// `RenderCore::xf_cut`).
    pub(crate) cuts: Vec<f32>,
    /// The last list's transforms, by the commands that opened them, in order; and how many more commands it had.
    pub(crate) were: Vec<Was>,
    pub(crate) shift: isize,
}

/// A transform a changed list changed: its command, the command it was, its record, and how it changed ([`moved_how`]).
pub(crate) type ChangedMove = (usize, usize, usize, u8);

/// A transform of the last list's: the command that opened it, its [`XfInfo::trail`] and the scale it was at, and its
/// own matrix.
pub(crate) struct Was {
    cmd: u32,
    trail: [f32; 2],
    at: f32,
    local: vector::Transform,
}

impl Was {
    /// Those of `xf_info`, in order.
    pub(crate) fn all(xf_info: &[XfInfo]) -> Vec<Was> {
        let mut were: Vec<Was> = xf_info
            .iter()
            .filter(|x| x.cmd != NO_PUSH)
            .map(|x| Was {
                cmd: x.cmd,
                trail: x.trail,
                at: crate::paint::edges::max_scale(&x.xf.fwd),
                local: x.local,
            })
            .collect();
        were.order_by_key(|w| w.cmd);
        were
    }
}

impl Prev {
    /// The last list's transforms that the one command `cmd` opens may be: the same command's, and that of the command
    /// as far from the list's end.
    fn were(&self, cmd: usize) -> [Option<&Was>; 2] {
        let find = |c: isize| {
            let c = u32::try_from(c).ok()?;
            let i = self.were.binary_search_by_key(&c, |w| w.cmd).ok()?;
            Some(&self.were[i])
        };
        [find(cmd as isize), find(cmd as isize + self.shift)]
    }

    /// How the transform `x`, just built, changed from the last list's ([`moved_how`]): 0 for one that's as it was or
    /// that a transition moves, [`NEW`] for one that wasn't there.
    pub(crate) fn changed(&self, x: &XfInfo) -> u8 {
        if self.were.is_empty() || x.cmd == NO_PUSH || x.moving {
            return 0;
        }
        let were = self.were(x.cmd as usize);
        if were.iter().flatten().any(|w| w.local == x.local) {
            return 0;
        }
        were.iter()
            .flatten()
            .next()
            .map_or(NEW, |w| moved_how(&w.local, &x.local))
    }

    /// How a patch changed the transform command `cmd` opens, the `k`th this build opens, before it was built.
    pub(crate) fn moved(&self, cmd: usize, k: usize) -> u8 {
        match &self.moved_by {
            Some(by) if by.shift != 0 => by.get(cmd as u32),
            _ => self.moved.get(k).copied().unwrap_or(0),
        }
    }

    /// The scale the transform command `cmd` opens, the `k`th this build opens, was cut for, or is to be (0 for
    /// none): a build keeps it while it holds.
    pub(crate) fn cut(&self, cmd: usize, k: usize) -> f32 {
        match &self.moved_by {
            Some(by) if by.shift != 0 => by.cut(cmd as u32),
            _ => self.cuts.get(k).copied().unwrap_or(0.0),
        }
    }

    /// The [`XfInfo::trail`] of the transform command `cmd` opens at `scale`: the one it had last (that of the same
    /// command's, or failing one, of the command as far from the list's end), moved on by the scale it had then where
    /// it scales otherwise now.
    pub(crate) fn trail(&self, cmd: usize, scale: f32) -> [f32; 2] {
        let [same, shifted] = self.were(cmd);
        let Some(&Was {
            trail: [was, then], at, ..
        }) = same.or(shifted)
        else {
            return [0.0; 2];
        };
        if (scale - at).abs() > at * 1e-5 {
            [then, at]
        } else {
            [was, then]
        }
    }
}

/// Marks by transform (`RenderCore::xf_moved`, `xf_seen`) for a list of another length than the one they were made
/// for: each transform's are those of the last list's opened by the same command, or by the command as far from
/// the list's end (what a list changed in one place keeps). One that's either (what changed was just before it)
/// has the marks of both.
#[derive(Debug)]
pub(crate) struct MarksByCmd {
    /// The commands of the last list that opened a marked transform, in order, its marks, and its cut
    /// ([`Prev::cut`]).
    at: Vec<(u32, u8, f32)>,
    /// How many more commands the last list had.
    pub(crate) shift: isize,
}

impl MarksByCmd {
    pub(crate) fn new(xf_info: &[XfInfo], marks: &[u8], cuts: &[f32], shift: isize) -> MarksByCmd {
        let mut at: Vec<(u32, u8, f32)> = xf_info
            .iter()
            .zip(marks)
            .enumerate()
            .filter(|(_, (x, m))| **m != 0 && x.cmd != NO_PUSH)
            .map(|(k, (x, &m))| (x.cmd, m, cuts.get(k).copied().unwrap_or(0.0)))
            .collect();
        at.order_by_key(|&(cmd, ..)| cmd);
        MarksByCmd { at, shift }
    }

    /// The marks and the cut of the transform command `c` opened in the last list (none for one that didn't).
    fn find(&self, c: isize) -> Option<(u8, f32)> {
        u32::try_from(c)
            .ok()
            .and_then(|c| self.at.binary_search_by_key(&c, |&(cmd, ..)| cmd).ok())
            .map(|i| (self.at[i].1, self.at[i].2))
    }

    /// The marks of the transform command `cmd` opens.
    pub(crate) fn get(&self, cmd: u32) -> u8 {
        if cmd == NO_PUSH {
            return 0;
        }
        let marks = |c: isize| self.find(c).map_or(0, |(m, _)| m);
        marks(cmd as isize) | marks(cmd as isize + self.shift)
    }

    /// The cut of the transform command `cmd` opens ([`Prev::cut`]): that of the same command's, or failing one, of
    /// the command as far from the list's end.
    pub(crate) fn cut(&self, cmd: u32) -> f32 {
        if cmd == NO_PUSH {
            return 0.0;
        }
        let cut = |c: isize| self.find(c).map_or(0.0, |(_, cut)| cut);
        let same = cut(cmd as isize);
        if same > 0.0 {
            same
        } else {
            cut(cmd as isize + self.shift)
        }
    }
}

impl RenderCore {
    /// Picks the scale the build after cuts the programs inside transform `k` for, which a patch zoomed past what
    /// they were made for, from where the zoom is going ([`crate::paint::edges::cut_toward`]): built zoomed, it then
    /// patches as far as their programs hold. (A transform that doesn't scale evenly has none.)
    pub(crate) fn recut(&mut self, k: usize) {
        let info = &self.xf_info[k];
        let Some(scale) = crate::paint::edges::even_scale(&info.xf.fwd) else {
            return;
        };
        let cut = crate::paint::edges::cut_toward(info.trail, scale);
        if self.xf_cut.len() <= k {
            self.xf_cut.resize(k + 1, 0.0);
        }
        self.xf_cut[k] = cut;
    }

    /// Notes in `marks` that transform command `i` (its record `k`) changed where a patch couldn't change it.
    pub(crate) fn mark_moved(&mut self, marks: &mut Vec<u8>, i: usize, k: usize, cmds: usize, how: u8) {
        if self.changing.len() < cmds {
            self.changing.resize(cmds, false);
        }
        self.changing[i] = true;
        if marks.len() <= k {
            marks.resize(k + 1, 0);
        }
        marks[k] |= how;
    }

    /// Builds loose (see [`XfInfo::loose`]) the transforms in `marks` that the patch before couldn't change in place
    /// either: one set each frame (a map panned or zoomed) likely changes again, one changed once (a page restyled,
    /// a HUD scaled to fit its window) likely doesn't, and is built as a fresh frame builds it.
    pub(crate) fn promote_moves(&mut self, marks: Vec<u8>) {
        let xforms = self.xf_info.len().max(marks.len());
        if self.xf_moved.len() < xforms {
            self.xf_moved.resize(xforms, 0);
        }
        for (k, &how) in marks.iter().enumerate() {
            self.xf_moved[k] |= match self.xf_seen.get(k) {
                None | Some(0) => 0,
                // New and changed once: likely a marker being moved, but not known to zoom.
                Some(&NEW) => how & MOVED,
                Some(_) => how,
            };
        }
        self.xf_seen = marks;
    }

    /// Whether the transforms in `ranges` of `list`, which changed (command `i` was `was(i)` in the list last drawn),
    /// can't be changed by rewriting their records alone, which every path inside would be drawn again for: they've
    /// zoomed past what was made for them, say. Found before a patch or a splice draws what changed with them, as the
    /// build in its place draws it all. It's then as if a patch had moved them and failed: the build after cuts them for
    /// where they're going.
    pub(crate) fn outgrows_transform(
        &mut self,
        list: &DisplayList,
        ranges: &[Range<usize>],
        was: impl Fn(usize) -> Option<usize>,
    ) -> Option<RenderFallback> {
        // Kept from frame to frame: every row of a list that scrolls is one, though none zooms.
        let mut moves = std::mem::take(&mut self.changed_moves);
        moves.clear();
        let why = if self.any_zooms(list, ranges, was, &mut moves) {
            self.outgrown(list, &mut moves)
        } else {
            None
        };
        self.changed_moves = moves;
        why
    }

    /// Whether command `i`, a transform last drawn, zooms as `now`: a patch looks closer only when one does.
    pub(crate) fn zoomed(&self, i: usize, now: &vector::Transform) -> bool {
        let info = self.records.get(i).and_then(|r| self.xf_info.get(r.first as usize));
        info.is_some_and(|info| moved_how(&info.local, now) & ZOOMED != 0)
    }

    /// Whether any transform in `ranges` zoomed, for [`Self::outgrows_transform`], with those that changed in `moves`.
    fn any_zooms(
        &self,
        list: &DisplayList,
        ranges: &[Range<usize>],
        was: impl Fn(usize) -> Option<usize>,
        moves: &mut Vec<ChangedMove>,
    ) -> bool {
        let changed = |r: &Range<usize>| {
            let cmds = list.cmds.get(r.clone()).unwrap_or_default();
            (r.start..).zip(cmds)
        };
        for (i, cmd) in ranges.iter().flat_map(changed) {
            let Cmd::PushTransform(t) = cmd else {
                continue;
            };
            let Some((j, rec)) = was(i).and_then(|j| Some((j, self.records.get(j)?))) else {
                continue;
            };
            let k = rec.first as usize;
            let Some(info) = self.xf_info.get(k) else {
                return false;
            };
            // Where a transition has one is up to the clock: the patch sees to it.
            if motion_of(list, i).is_some() || info.moving || info.h.is_some() || info.sheet {
                return false;
            }
            if info.local != *t {
                moves.push((i, j, k, moved_how(&info.local, t)));
            }
        }
        moves.iter().any(|m| m.3 & ZOOMED != 0)
    }

    /// Whether what `moves` holds outgrew what was made for it, for [`Self::outgrows_transform`].
    fn outgrown(&mut self, list: &DisplayList, moves: &mut [ChangedMove]) -> Option<RenderFallback> {
        moves.order_by_key(|m| m.2);
        let local = |k: usize| {
            let m = moves.binary_search_by_key(&k, |m| m.2).ok()?;
            match list.cmds[moves[m].0] {
                Cmd::PushTransform(t) => Some(t),
                _ => None,
            }
        };
        // Those that moved, and those inside them, in the order they were opened: each after the one it's in.
        let mut now: FastMap<usize, Xf> = FastMap::default();
        let mut past = Vec::new();
        for k in moves[0].2..self.xf_info.len() {
            let info = &self.xf_info[k];
            let (own, outer) = (local(k), now.get(&(info.parent as usize)));
            if k == 0 || (own.is_none() && outer.is_none()) {
                continue;
            }
            let info = XfInfo {
                local: own.unwrap_or(info.local),
                ..*info
            };
            let xf = compose_info(outer.unwrap_or(&self.xf_info[info.parent as usize].xf), &info);
            if !info.scales_within(&xf) {
                past.push(k);
            }
            now.insert(k, xf);
        }
        let first = *past.first()?;
        let mover = moves.iter().find(|m| m.2 == first).unwrap_or(&moves[0]);
        self.fallback_cmd = Some(mover.0 as u32);
        if mover.2 != first {
            past.push(mover.2);
        }
        for (&k, &xf) in &now {
            let info = &mut self.xf_info[k];
            if info.xf.fwd[..4] != xf.fwd[..4] {
                info.trail = [info.trail[1], crate::paint::edges::max_scale(&info.xf.fwd)];
            }
            info.xf = xf;
        }
        let mut marks = Vec::new();
        for &(i, j, k, how) in moves.iter() {
            if let Cmd::PushTransform(t) = list.cmds[i] {
                self.xf_info[k].local = t;
            }
            self.mark_moved(&mut marks, j, k, self.records.len(), how);
        }
        for k in past {
            self.recut(k);
        }
        self.promote_moves(marks);
        Some(RenderFallback::TransformZoomed)
    }

    /// A patch that couldn't patch a changed transform, and may have given up before it reached every one (a map's,
    /// then its pin's): those after it changed too, so the build that follows makes them loose as well, and the
    /// next frame patches.
    pub(crate) fn mark_unvisited_moves(&mut self, marks: &mut Vec<u8>, list: &DisplayList) {
        let visit = std::mem::take(&mut self.patch_visit);
        for i in visit.iter().flat_map(|r| r.clone()) {
            let (Some(Cmd::PushTransform(t)), Some(rec)) = (list.cmds.get(i), self.records.get(i)) else {
                continue;
            };
            let k = rec.first as usize;
            if let Some(info) = self
                .xf_info
                .get(k)
                .filter(|info| motion_of(list, i).is_none() && info.local != *t)
            {
                let how = moved_how(&info.local, t);
                self.mark_moved(marks, i, k, list.cmds.len(), how);
            }
        }
        self.patch_visit = visit;
    }
}

/// How transform `now` changed from `was`: [`MOVED`] alone when it only moved, with [`ZOOMED`] when it scaled, turned
/// or slanted too.
pub(crate) fn moved_how(was: &vector::Transform, now: &vector::Transform) -> u8 {
    if was[..4] == now[..4] { MOVED } else { MOVED | ZOOMED }
}
