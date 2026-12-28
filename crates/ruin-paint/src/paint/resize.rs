//! A patch that changes how many commands a box's decor takes (a background that only shows on hover, a border
//! that goes away): the box's old commands are cut and its new ones spliced in where they were, and every place
//! in the index after them moves, as a fresh build would have them, rather than the list being built again.
//!
//! A decor that had commands is a run of the list, and what comes after it is everything at its end or past it.
//! A decor that had none is a place, and others may be there too: the boxes and texts drawn before it that end
//! there, those it holds that start there, and the boxes it's drawn in, whose decor comes before it and whose
//! outline comes after. Each is told apart, or else the list is built again.
//!
//! A box that drew nothing at all goes in whole at a place (see [`redraw`](crate::paint::redraw)): every box it's drawn
//! in is found in the layout's tree of items ([`Holders`]), so what else is there and draws nothing, an empty box
//! or text that the place alone can't tell, is told by where it is in that tree.

use super::*;
use crate::style::computed::{Position, stacks};

/// A box whose decor a patch draws in another number of commands than it had: box `i`, where its decor was in
/// the list before the patch and how long, and its new commands, `from..from + len` of the builder's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Resize {
    pub(crate) i: u32,
    pub(crate) at: u32,
    pub(crate) was: u32,
    pub(crate) from: u32,
    pub(crate) len: u32,
    pub(crate) radius_len: u32,
}

/// Where something drawn at the place where a box's decor goes in is, against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// Drawn before it: its places there stay before what goes in.
    Before,
    /// Drawn after it (it holds it, or comes later): its places there move past what goes in.
    After,
    /// A box it's drawn in: its decor and content come before the box's, its scrollbars and outline after. A
    /// scroll container's child it's in, the same: its start stays, its end moves.
    Around,
}

/// What's drawn at the place of a box's empty decor, found by [`Near::find`], or of a box that drew nothing,
/// found by [`Near::find_placed`].
#[derive(Clone, Debug, Default)]
pub(crate) struct Near {
    /// The boxes it's drawn in that are sure to be, innermost first: the boxes of its element's ancestors, up to
    /// one drawn where it's lifted to (a `z-index`, or out of flow), past which they may not be.
    around: Vec<u32>,
    /// Whether `around` is all of them.
    whole: bool,
    /// The boxes and texts it holds that are drawn at the place.
    boxes: Vec<u32>,
    texts: Vec<u32>,
    /// For a box placed whole: which child it, or the box of `around` it's in, is of each box of `around`, and
    /// last which of the top-level items.
    branch: Vec<u32>,
    /// What's at the place and draws nothing there, told by where it is among the layout's items.
    told: Vec<(Item, Side)>,
}

/// Where each box and text of a layout is among its items, as a build draws them: the box it's a child of and
/// which child it is, or [`NO_CMD`] and which of the top-level items it is; `None` for one in none. Found from the
/// layout alone, so of an old layout too, whose elements may be gone from the tree.
#[derive(Clone, Debug, Default)]
pub(crate) struct Holders {
    boxes: Vec<Option<(u32, u32)>>,
    texts: Vec<Option<(u32, u32)>>,
    /// Whether they're of the layout [`Holders::of`] was last asked for.
    ready: bool,
}

impl Holders {
    /// Forgets the layout they were of: the next [`Holders::of`] finds them again.
    pub(crate) fn reset(&mut self) {
        self.ready = false;
    }

    /// Finds them in `layout`, unless they were found since the last [`Holders::reset`].
    pub(crate) fn of(&mut self, layout: &LayoutResult) {
        if self.ready {
            return;
        }
        self.ready = true;
        self.boxes.clear();
        self.boxes.resize(layout.boxes.len(), None);
        self.texts.clear();
        self.texts.resize(layout.texts.len(), None);
        let parents = layout
            .boxes
            .iter()
            .enumerate()
            .map(|(p, b)| (p as u32, layout.children(b)));
        for (p, children) in std::iter::once((NO_CMD, layout.root())).chain(parents) {
            for (k, &c) in children.iter().enumerate() {
                let held = Some((p, k as u32));
                match c {
                    Item::Box(j) => self.boxes[j] = held,
                    Item::Text(t) => self.texts[t] = held,
                }
            }
        }
    }

    /// Where `item` is among the layout's items, found by [`Holders::of`].
    pub(crate) fn get(&self, item: Item) -> Option<(u32, u32)> {
        match item {
            Item::Box(j) => self.boxes[j],
            Item::Text(t) => self.texts[t],
        }
    }
}

impl Near {
    /// Finds what's drawn at the place of box `i`'s decor, `s`, which is empty.
    pub(crate) fn find(
        &mut self,
        index: &PaintIndex,
        layout: &LayoutResult,
        tree: &Tree,
        styles: &Styles,
        i: usize,
        s: u32,
    ) {
        // One after a box with a `z-index` of 0 goes up with it, and a stacking context may too (see `ruin::layout`'s
        // paint order).
        let held = |n: NodeId| {
            layout.box_index(n).is_none_or(|b| {
                let holder = tree.ancestors(n).find_map(|a| layout.box_of(a));
                holder.is_some_and(|h| layout.children(h).contains(&Item::Box(b)))
            })
        };
        let lifted = |n: NodeId| {
            styles.get(n).is_some_and(|st| {
                st.z_index.is_some()
                    || st.will_change.z_index()
                    || matches!(st.position, Position::Absolute | Position::Fixed)
                    || ((st.position.positioned() || stacks(st)) && !held(n))
            })
        };
        self.around.clear();
        self.boxes.clear();
        self.texts.clear();
        self.branch.clear();
        self.told.clear();
        let mut node = layout.boxes[i].node;
        self.whole = !lifted(node);
        while self.whole
            && let Some(p) = tree.get(node).and_then(|n| n.parent())
        {
            if let Some(b) = layout.box_index(p) {
                self.around.push(b as u32);
            }
            self.whole = !lifted(p);
            node = p;
        }
        self.inside(index, layout, i, s);
    }

    /// Finds what's drawn at `s`, where box `i`, which drew nothing, goes whole: the boxes it's drawn in are those
    /// that hold it among their children (as `holders`, of `layout`, have them), up to one of the top-level items.
    /// What else is at `s` and draws nothing there is told by where it is among the items: what it holds (that
    /// drew nothing too) after it.
    pub(crate) fn find_placed(&mut self, index: &PaintIndex, holders: &Holders, i: usize, s: u32) {
        self.around.clear();
        self.boxes.clear();
        self.texts.clear();
        self.branch.clear();
        self.told.clear();
        self.whole = false;
        let mut at = Item::Box(i);
        while let Some((p, k)) = holders.get(at) {
            self.branch.push(k);
            if p == NO_CMD {
                self.whole = true;
                break;
            }
            self.around.push(p);
            at = Item::Box(p as usize);
        }
        if !self.whole {
            return;
        }
        for &j in &index.drawn_boxes {
            let bc = &index.boxes[j as usize];
            if j as usize != i && touches(bc, s) && self.box_side(bc, j, s).is_none() {
                self.tell(holders, i, Item::Box(j as usize));
            }
        }
        for &t in &index.drawn_texts {
            let r = &index.texts[t as usize];
            if (r.start == s || r.end == s) && self.text_side(r, t, s).is_none() {
                self.tell(holders, i, Item::Text(t as usize));
            }
        }
        for run in drawn_units(&index.windows) {
            for u in index.units[run].iter().filter(|u| u.drawn) {
                if (u.cmds.start == s || u.cmds.end == s) && self.unit_side(u, i, s).is_none() {
                    self.tell(holders, i, u.item);
                }
            }
        }
    }

    /// Tells where `item`, neither box `i`, placed whole, nor one it's drawn in, is against it in paint order:
    /// after it when it's in it, else before it or after it as the branch it's on among the children of the
    /// innermost box they're both in is.
    fn tell(&mut self, holders: &Holders, i: usize, item: Item) {
        let mut at = item;
        while let Some((p, k)) = holders.get(at) {
            if p as usize == i {
                self.told.push((item, Side::After));
                return;
            }
            let depth = if p == NO_CMD {
                Some(self.around.len())
            } else {
                self.around.iter().position(|&a| a == p)
            };
            let Some(depth) = depth else {
                at = Item::Box(p as usize);
                continue;
            };
            let side = match k.cmp(&self.branch[depth]) {
                std::cmp::Ordering::Less => Side::Before,
                std::cmp::Ordering::Greater => Side::After,
                // On its branch: it's the box placed, or one it's drawn in, which aren't told here.
                std::cmp::Ordering::Equal => return,
            };
            self.told.push((item, side));
            return;
        }
    }

    /// Where `item` was told to be by [`Near::tell`].
    fn told(&self, item: Item) -> Option<Side> {
        self.told.iter().find(|t| t.0 == item).map(|t| t.1)
    }

    /// Adds the boxes and texts box `b` holds that are drawn at `s`, in order, up to the first that draws past
    /// it. Returns whether one did: nothing after it in `b` is at `s` then.
    fn inside(&mut self, index: &PaintIndex, layout: &LayoutResult, b: usize, s: u32) -> bool {
        for &item in layout.children(&layout.boxes[b]) {
            match item {
                Item::Box(j) => {
                    let bc = &index.boxes[j];
                    if !bc.is_painted() || index.culled(j, false) {
                        continue;
                    }
                    if bc.decor.start != s || bc.opens_before_decor() {
                        return true;
                    }
                    self.boxes.push(j as u32);
                    if self.inside(index, layout, j, s) || bc.outline.end != s {
                        return true;
                    }
                }
                Item::Text(t) => {
                    if index.culled(t, true) {
                        continue;
                    }
                    let r = &index.texts[t];
                    if r.start != s {
                        return true;
                    }
                    self.texts.push(t as u32);
                    if r.end != s {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Where box `j` (not the one whose decor goes in) is against the place `s`, which it's at: `None` when that
    /// can't be told.
    fn box_side(&self, bc: &BoxCmds, j: u32, s: u32) -> Option<Side> {
        if self.boxes.contains(&j) {
            return Some(Side::After);
        }
        if self.around.contains(&j) {
            return Some(Side::Around);
        }
        if let Some(side) = self.told(Item::Box(j as usize)) {
            return Some(side);
        }
        // Neither in it nor holding it, a box is drawn wholly before or wholly after it.
        if !self.whole || (bc.decor.start == s && bc.opens_before_decor()) {
            None
        } else if bc.decor.start < s {
            Some(Side::Before)
        } else {
            // Starting there: after it if it draws something, else either.
            (bc.outline.end > s).then_some(Side::After)
        }
    }

    /// Where text `t`, its commands `r`, is against the place `s`, which it's at.
    fn text_side(&self, r: &Range<u32>, t: u32, s: u32) -> Option<Side> {
        if r.start == r.end {
            if self.texts.contains(&t) {
                Some(Side::After)
            } else {
                self.told(Item::Text(t as usize))
            }
        } else if r.start >= s {
            Some(Side::After)
        } else {
            Some(Side::Before)
        }
    }

    /// Where a scroll container's child `unit`, drawn at `s`, is against it, the decor of box `i` going in there.
    fn unit_side(&self, unit: &Unit, i: usize, s: u32) -> Option<Side> {
        match unit.item {
            Item::Box(b) if b == i || self.around.contains(&(b as u32)) => return Some(Side::Around),
            Item::Box(b) if self.boxes.contains(&(b as u32)) => return Some(Side::After),
            Item::Text(t) if self.texts.contains(&(t as u32)) => return Some(Side::After),
            _ => {}
        }
        let c = unit.cmds;
        if !self.whole {
            None
        } else if c.start == c.end {
            self.told(unit.item)
        } else if c.start >= s {
            Some(Side::After)
        } else {
            Some(Side::Before)
        }
    }
}

/// Whether one of box `bc`'s places is `s`.
fn touches(bc: &BoxCmds, s: u32) -> bool {
    [
        bc.decor.start,
        bc.decor.end,
        bc.content_end,
        bc.bars,
        bc.outline.start,
        bc.outline.end,
    ]
    .contains(&s)
}

/// The drawn scroll containers' children, as [`splice`](crate::paint::splice) moves them: of a sorted window, only those
/// in its span may be.
fn drawn_units(windows: &[Window]) -> impl Iterator<Item = Range<usize>> + '_ {
    windows.iter().map(|w| {
        let (a, b) = if w.sorted { w.span } else { (0, w.count) };
        (w.first + a) as usize..(w.first + b) as usize
    })
}

/// Whether box `i`'s decor can take `new`, commands in another number than it has: both only draw, and when it
/// had none, everything else drawn at its place can be told to be before it or after it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn fits(
    list: &DisplayList,
    index: &PaintIndex,
    near: &mut Near,
    layout: &LayoutResult,
    tree: &Tree,
    styles: &Styles,
    i: usize,
    new: &[Cmd],
) -> bool {
    let decor = index.boxes[i].decor;
    if !Cmd::draw_in_groups(&list.cmds[decor.range()]) || !Cmd::draw_in_groups(new) {
        return false;
    }
    if decor.len() > 0 {
        return true;
    }
    near.find(index, layout, tree, styles, i, decor.start);
    told_apart(index, near, i, decor.start)
}

/// Whether everything drawn at the place `s`, where box `i` draws commands now and drew none (its decor, or the
/// box whole when it drew nothing), can be told to be before them or after them, by what `near` found there.
pub(crate) fn told_apart(index: &PaintIndex, near: &Near, i: usize, s: u32) -> bool {
    // A 3D scene's run starts with no box's commands, so what goes in where it starts or ends isn't told apart.
    if index.scene_at(i, s) {
        return false;
    }
    let boxes = index.drawn_boxes.iter().all(|&j| {
        let bc = &index.boxes[j as usize];
        j as usize == i || !touches(bc, s) || near.box_side(bc, j, s).is_some()
    });
    let texts = boxes
        && index.drawn_texts.iter().all(|&t| {
            let r = &index.texts[t as usize];
            (r.start != s && r.end != s) || near.text_side(r, t, s).is_some()
        });
    texts
        && drawn_units(&index.windows).all(|run| {
            index.units[run]
                .iter()
                .filter(|u| u.drawn)
                .all(|u| (u.cmds.start != s && u.cmds.end != s) || near.unit_side(u, i, s).is_some())
        })
}

/// Splices in the decors of `resizes`, each of which [`fits`]: in `list`, their commands from `cmds` in place of
/// those they had, and in `index`, every place moved to where the commands now are. `changed`, commands
/// changed in place before, are moved too. Records the splice in `index` for [`PaintIndex::take_splice`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    near: &mut Near,
    layout: &LayoutResult,
    tree: &Tree,
    styles: &Styles,
    resizes: &mut [Resize],
    cmds: &mut [Cmd],
    changed: &mut [Range<usize>],
) {
    let mut edit = std::mem::take(&mut index.edit);
    edit.cut.clear();
    edit.added.clear();
    edit.cut.extend(
        resizes
            .iter()
            .filter(|r| r.was > 0)
            .map(|r| r.at as usize..(r.at + r.was) as usize),
    );
    edit.cut.sort_unstable_by_key(|r| r.start);
    splice::merge_touching(&mut edit.cut);
    // From the last, so the places before stay put; at one place, a decor that had nothing goes in first (one
    // that had something is after it, then).
    resizes.sort_unstable_by_key(|r| (std::cmp::Reverse(r.at), r.was != 0));
    for r in resizes.iter() {
        let i = r.i as usize;
        let decor = index.boxes[i].decor;
        let new = cmds[r.from as usize..(r.from + r.len) as usize]
            .iter_mut()
            .map(|c| std::mem::replace(c, Cmd::PopTransform));
        for c in list.cmds.splice(decor.range(), new) {
            if let Cmd::Glyphs { glyphs, .. } = c {
                index.dead += glyphs.len();
            }
        }
        if decor.len() == 0 {
            near.find(index, layout, tree, styles, i, decor.start);
            insert(list, index, near, i, decor.start, r.len, changed);
        } else {
            replace(list, index, i, decor.start, decor.end, r.len, changed);
        }
        let bc = &mut index.boxes[i];
        bc.decor.end = bc.decor.start + r.len;
        bc.radius_len = r.radius_len;
    }
    edit.added.extend(
        resizes
            .iter()
            .filter(|r| r.len > 0)
            .map(|r| index.boxes[r.i as usize].decor.range()),
    );
    edit.added.sort_unstable_by_key(|r| r.start);
    splice::merge_touching(&mut edit.added);
    index.edit = edit;
    index.edit_ok = true;
}

/// Moves the places of the index, `list`'s animated commands and `changed` for `n` commands put in at `s`,
/// where box `i`'s empty decor was: by [`Near`], `near` found for it.
pub(crate) fn insert(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    near: &Near,
    i: usize,
    s: u32,
    n: u32,
    changed: &mut [Range<usize>],
) {
    let past = |v: u32| if v > s && v != NO_CMD { v + n } else { v };
    let at = |v: u32| if v >= s && v != NO_CMD { v + n } else { v };
    let PaintIndex {
        boxes,
        drawn_boxes,
        texts,
        drawn_texts,
        units,
        windows,
        scenes,
        ..
    } = index;
    for &j in drawn_boxes.iter() {
        let bc = &mut boxes[j as usize];
        if j as usize == i {
            // Its own places after its decor move; where its decor starts stays.
            shift_box(bc, |v| if v == NO_CMD { v } else { v + n }, true);
            continue;
        }
        let side = if touches(bc, s) { near.box_side(bc, j, s) } else { None };
        debug_assert!(
            !touches(bc, s) || side.is_some(),
            "a box at the place it went in is told apart"
        );
        match side {
            Some(Side::After) => shift_box(bc, at, false),
            Some(Side::Around) => {
                (bc.decor.start, bc.decor.end, bc.content_end) =
                    (past(bc.decor.start), past(bc.decor.end), past(bc.content_end));
                (bc.bars, bc.outline.start, bc.outline.end) = (at(bc.bars), at(bc.outline.start), at(bc.outline.end));
            }
            Some(Side::Before) | None => shift_box(bc, past, false),
        }
    }
    for &t in drawn_texts.iter() {
        let r = &mut texts[t as usize];
        let after = (r.start == s || r.end == s) && near.text_side(r, t, s) == Some(Side::After);
        *r = if after {
            at(r.start)..at(r.end)
        } else {
            past(r.start)..past(r.end)
        };
    }
    // A scene's run is told apart from what goes in (see `told_apart`): it starts and ends past it, or before.
    for d in scenes.iter_mut() {
        d.cmds = past(d.cmds.start)..past(d.cmds.end);
    }
    for run in drawn_units(windows) {
        for u in units[run].iter_mut().filter(|u| u.drawn) {
            let c = u.cmds;
            let side = if c.start == s || c.end == s {
                near.unit_side(u, i, s)
            } else {
                None
            };
            (u.cmds.start, u.cmds.end) = match side {
                Some(Side::After) => (at(c.start), at(c.end)),
                Some(Side::Around) => (past(c.start), at(c.end)),
                Some(Side::Before) | None => (past(c.start), past(c.end)),
            };
        }
    }
    // Commands, not places: those at `s` and past it are after what went in.
    for (c, _) in list.animated.iter_mut() {
        *c = at(*c);
    }
    // Ranges of commands: those from `s` on are after it.
    for r in changed.iter_mut() {
        if r.start >= s as usize {
            *r = r.start + n as usize..r.end + n as usize;
        }
    }
}

/// Moves the places of the index, `list`'s animated commands and `changed` for the commands `s..e`, box `i`'s
/// decor, replaced by `n` others.
pub(crate) fn replace(
    list: &mut DisplayList,
    index: &mut PaintIndex,
    i: usize,
    s: u32,
    e: u32,
    n: u32,
    changed: &mut [Range<usize>],
) {
    let by = i64::from(n) - i64::from(e - s);
    let f = |v: u32| {
        if v >= e && v != NO_CMD {
            (i64::from(v) + by) as u32
        } else {
            v
        }
    };
    let PaintIndex {
        boxes,
        drawn_boxes,
        texts,
        drawn_texts,
        units,
        windows,
        scenes,
        ..
    } = index;
    for &j in drawn_boxes.iter() {
        shift_box(&mut boxes[j as usize], f, j as usize == i);
    }
    for &t in drawn_texts.iter() {
        let r = &mut texts[t as usize];
        *r = f(r.start)..f(r.end);
    }
    for d in scenes.iter_mut() {
        d.cmds = f(d.cmds.start)..f(d.cmds.end);
    }
    for run in drawn_units(windows) {
        for u in units[run].iter_mut().filter(|u| u.drawn) {
            (u.cmds.start, u.cmds.end) = (f(u.cmds.start), f(u.cmds.end));
        }
    }
    // Ties to the commands cut go, as the commands do; the tracks are tied again after the patch.
    list.animated.retain(|&(c, _)| c < s || c >= e);
    for (c, _) in list.animated.iter_mut() {
        *c = f(*c);
    }
    for r in changed.iter_mut() {
        if r.start >= e as usize {
            *r = f(r.start as u32) as usize..f(r.end as u32) as usize;
        }
    }
}

/// Moves each of a box's places by `f`, except where its decor starts when `own` (the box whose decor changed:
/// its decor's end is set after).
fn shift_box(bc: &mut BoxCmds, f: impl Fn(u32) -> u32, own: bool) {
    if !own {
        bc.decor.start = f(bc.decor.start);
    }
    bc.decor.end = f(bc.decor.end);
    bc.content_end = f(bc.content_end);
    bc.bars = f(bc.bars);
    bc.outline.start = f(bc.outline.start);
    bc.outline.end = f(bc.outline.end);
}
