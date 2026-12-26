//! Children added to or taken out of a box that isn't a scroll container (a feed's lines in a flex column, a
//! text that shows up in an empty element): the box is drawn again whole, with all it holds, in place of the run
//! of commands it drew, as [`redraw`](crate::paint::redraw) draws a box again when what it opens changes, but with
//! another number of boxes and texts in it. The index is renumbered to the new layout around it, and every place
//! after it moves.
//!
//! A box draws itself and all it holds in one run of the list, the boxes and texts it holds being a run of the
//! layout's each (a box lifted out of it by a `z-index`, or out of flow, is drawn where it's lifted to, and isn't
//! in the run). One whose run isn't, or that holds a scroll container (whose window a build makes), or that
//! wasn't drawn, is a rebuild. One that drew nothing goes in at its place, what else is drawn there told to be
//! before it or after it by where it is in the tree the layout's children make.

use super::*;

/// A box, in both layouts, whose children changed and that isn't a scroll container: drawn again whole.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Root {
    /// The box in the old layout and in the new.
    pub(super) old: u32,
    pub(super) new: u32,
    /// How many boxes it is with what it holds, in the old layout and in the new.
    pub(super) boxes: (u32, u32),
    /// Its texts, in the old layout and in the new.
    pub(super) texts: [(u32, u32); 2],
    /// The scroll container's child it's in, in the old units, or [`NO_CMD`] outside any.
    pub(super) unit: u32,
    /// Whether it drew nothing: what it draws now goes in at its place.
    pub(super) empty: bool,
    /// Its commands, `at..end`: where they were in the list, then where they are once the children taken out of
    /// windows are (see [`take`]).
    pub(super) at: u32,
    pub(super) end: u32,
    /// The box of the group it's drawn in (in the new layout once renumbered), and the unit (in the new units).
    pub(super) space: u32,
    pub(super) new_unit: u32,
    /// Whether it's drawn again: it's in no scroll container's child, or in one that's drawn before and after.
    /// One in a child coming into view is drawn with it, and one in a child that isn't drawn draws nothing.
    pub(super) drawn: bool,
}

impl Root {
    pub(super) fn old_texts(&self) -> Range<usize> {
        self.texts[0].0 as usize..self.texts[0].1 as usize
    }

    pub(super) fn new_texts(&self) -> Range<usize> {
        self.texts[1].0 as usize..self.texts[1].1 as usize
    }
}

/// Whether box `i` of `old` and box `j` of `new`, of one element, have children of the same elements, and
/// texts of the same owners styled by the same nodes (a text node added to a paragraph isn't), in the same
/// order.
pub(super) fn same_children(old: &LayoutResult, new: &LayoutResult, i: usize, j: usize) -> bool {
    let (ca, cc) = (old.children(&old.boxes[i]), new.children(&new.boxes[j]));
    ca.len() == cc.len()
        && ca.iter().zip(cc).all(|(&x, &y)| match (x, y) {
            (Item::Box(x), Item::Box(y)) => old.boxes[x].node == new.boxes[y].node,
            (Item::Text(x), Item::Text(y)) => {
                let (a, b) = (&old.texts[x], &new.texts[y]);
                a.owner == b.owner
                    && (Held::ptr_eq(&a.content, &b.content)
                        || a.content
                            .get()
                            .is_some_and(|c| crate::layout::same_nodes(c, &b.content)))
            }
            _ => false,
        })
}

/// Box `i` of `old`, box `j` of `new`, whose children changed, as a box drawn again whole: `None` when it can't
/// be (see the [module](self)). One that drew nothing goes in at its place, when what else is drawn there can be
/// told to be before it or after it, by where it is in the tree of `old`'s `holders` (`near` finds what is).
#[allow(clippy::too_many_arguments)]
pub(super) fn root(
    old: &LayoutResult,
    new: &LayoutResult,
    index: &PaintIndex,
    styles: &Styles,
    near: &mut resize::Near,
    holders: &mut resize::Holders,
    i: usize,
    j: usize,
) -> Option<Root> {
    let (n_old, t_old) = extent(old, i)?;
    let (n_new, t_new) = extent(new, j)?;
    let range = i..i + n_old;
    if index.windows.iter().any(|w| range.contains(&(w.scroller as usize)))
        || index.boxes[range].iter().any(|bc| bc.scroll().is_some())
        || new.boxes[j..j + n_new]
            .iter()
            .any(|b| styles.get(b.node).is_some_and(scrolls))
    {
        return None;
    }
    let unit = index.box_units[i];
    let culled = index.units.get(unit as usize).is_some_and(|u| !u.drawn);
    let bc = &index.boxes[i];
    let empty = !culled && bc.is_painted() && bc.extent().is_empty();
    if !culled && !bc.is_painted() {
        return None;
    }
    if empty {
        let s = bc.extent().start;
        holders.of(old);
        near.find_placed(index, holders, i, s);
        if !resize::told_apart(index, near, i, s) {
            return None;
        }
    }
    let texts = |t: Range<usize>| (t.start as u32, t.end as u32);
    Some(Root {
        old: i as u32,
        new: j as u32,
        boxes: (n_old as u32, n_new as u32),
        texts: [texts(t_old), texts(t_new)],
        unit,
        empty,
        at: NO_CMD,
        end: NO_CMD,
        space: NO_CMD,
        new_unit: NO_CMD,
        drawn: false,
    })
}

/// Whether each root that drew nothing has its place to itself among the roots: two drawn again at one place
/// couldn't be told apart.
pub(super) fn apart(roots: &[Root], index: &PaintIndex) -> bool {
    roots.iter().filter(|r| r.empty).all(|r| {
        let s = index.boxes[r.old as usize].extent().start;
        roots.iter().all(|o| {
            let run = index.boxes[o.old as usize].extent();
            o.old == r.old || !(run.start..=run.end).contains(&s)
        })
    })
}

/// Works out which of `roots` are drawn again, once the new units are (`map` taking an old unit to its new one,
/// `draw` those drawn now that weren't): those in a child that isn't drawn have what they hold put in it, in
/// `culled`. False when a root's child is gone, which can't be.
pub(super) fn settle(
    roots: &mut [Root],
    index: &PaintIndex,
    units: &[Unit],
    map: &[u32],
    draw: &[u32],
    culled: &mut Vec<u32>,
) -> bool {
    for root in roots.iter_mut() {
        let Some(was) = index.units.get(root.unit as usize) else {
            root.drawn = true;
            continue;
        };
        let k = map[root.unit as usize];
        let Some(now) = units.get(k as usize) else {
            return false;
        };
        root.new_unit = k;
        root.drawn = was.drawn && now.drawn;
        if !was.drawn && !draw.contains(&k) {
            culled.push(k);
        }
    }
    true
}

/// The runs of the roots drawn again, where they are in the list now, before a [`cut`] moves them.
pub(super) fn runs(roots: &mut [Root], index: &PaintIndex) {
    for root in roots.iter_mut().filter(|r| r.drawn) {
        let run = index.boxes[root.old as usize].extent();
        (root.at, root.end) = (run.start, run.end);
    }
}

/// Once the commands of the children taken out of windows are cut: where each root drawn again is now, and the
/// group it's drawn in; then what each held is forgotten in `index`, as a fresh build leaves what it doesn't draw.
pub(super) fn take(roots: &mut [Root], index: &mut PaintIndex) {
    for root in roots.iter_mut() {
        let bc = index.boxes[root.old as usize];
        if root.drawn {
            let run = bc.extent();
            (root.at, root.end, root.space) = (run.start, run.end, bc.space);
        }
        let i = root.old as usize;
        redraw::forget(index, i..i + root.boxes.0 as usize, root.old_texts());
    }
}

/// Draws each root that's drawn again in place of its run, from the last, so the places before stay put: the
/// index is the new layout's, but for what the roots hold.
pub(super) fn draw(
    b: &mut Builder<'_>,
    list: &mut DisplayList,
    index: &mut PaintIndex,
    near: &mut resize::Near,
    holders: &mut resize::Holders,
    roots: &mut [Root],
) {
    let layout = b.layout;
    holders.reset();
    roots.sort_unstable_by_key(|r| (r.drawn, r.at));
    for root in roots.iter().rev().take_while(|r| r.drawn) {
        let (s, e) = (root.at, root.end);
        if root.empty {
            holders.of(layout);
            near.find_placed(index, holders, root.new as usize, s);
        }
        b.cmds.clear();
        let (db, dt, sorted) = (index.drawn_boxes.len(), index.drawn_texts.len(), index.node_texts.len());
        let ds = index.scenes.len();
        b.glyphs = std::mem::take(&mut list.glyphs);
        b.index = Some(std::mem::take(index));
        (b.origin, b.space, b.unit) = (PaintIndex::origin(layout, root.space), root.space, root.new_unit);
        b.boxed(root.new as usize);
        *index = b.index.take().expect("the index lent to the builder");
        list.glyphs = std::mem::take(&mut b.glyphs);
        let n = b.cmds.len() as u32;
        let new_boxes = index.drawn_boxes.split_off(db);
        let new_texts = index.drawn_texts.split_off(dt);
        let new_scenes = index.scenes.split_off(ds);
        // What was after it moves past what goes in, then it goes in.
        if root.empty {
            resize::insert(list, index, near, root.new as usize, s, n, &mut []);
        } else {
            resize::replace(list, index, root.new as usize, s, e, n, &mut []);
        }
        for c in list.cmds.splice(s as usize..e as usize, b.cmds.drain(..)) {
            if let Cmd::Glyphs { glyphs, .. } = c {
                index.dead += glyphs.len();
            }
        }
        for &j in &new_boxes {
            index.boxes[j as usize].add(s);
        }
        for &t in &new_texts {
            let range = &mut index.texts[t as usize];
            *range = range.start + s..range.end + s;
        }
        index.drawn_boxes.extend(new_boxes);
        index.drawn_texts.extend(new_texts);
        index.scenes.extend(new_scenes.into_iter().map(|mut d| {
            d.cmds = d.cmds.start + s..d.cmds.end + s;
            d
        }));
        let mut drew = index.node_texts.split_off(sorted);
        drew.sort_unstable();
        drew.dedup();
        for x in drew {
            let at = index.node_texts.partition_point(|&y| y < x);
            if index.node_texts.get(at) != Some(&x) {
                index.node_texts.insert(at, x);
            }
        }
    }
}

/// The runs the roots drawn again drew, where they are in the list now.
pub(super) fn drawn(roots: &[Root], index: &PaintIndex) -> impl Iterator<Item = Range<usize>> {
    roots.iter().filter(|r| r.drawn).filter_map(|r| {
        let bc = &index.boxes[r.new as usize];
        let run = bc.extent();
        (bc.is_painted() && !run.is_empty()).then_some(run.start as usize..run.end as usize)
    })
}
