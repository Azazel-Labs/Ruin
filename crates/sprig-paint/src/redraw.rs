//! A patch that changes what a box opens, or whether it's drawn at all (a transform that comes or goes as a
//! transition starts or ends, the layer of a fade that starts or ends, a box faded in from nothing): the box and
//! what it holds are drawn again where they go, their old commands cut, and every place in the index after them
//! moved, as a fresh build would have them, rather than the list being built again.
//!
//! A box draws itself and what it holds in one run of the list: one that was drawn is drawn again in place of
//! that run. One that wasn't goes right after the drawn item before it among its parent's children, or else
//! where its parent's children start; everything else drawn at that place must be told to be before it or after
//! it (as [`resize`] tells them apart for a decor that had no commands), or else the list is built again.

use super::*;

/// A box a patch draws again whole, with what it holds: box `i` and the `boxes` after it, the texts `texts`,
/// the run of commands it drew, `at..end` (empty where one that drew nothing goes), and the space it's drawn in.
/// One that drew nothing goes in as its parent's child `order`, the box `parent`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Redraw {
    i: u32,
    boxes: u32,
    texts: (u32, u32),
    at: u32,
    end: u32,
    space: u32,
    parent: u32,
    order: u32,
}

impl Redraw {
    /// Whether box `j` is drawn again with it.
    #[inline]
    pub(crate) fn holds(&self, j: usize) -> bool {
        (self.i as usize..(self.i + self.boxes) as usize).contains(&j)
    }

    /// Whether text `t` is drawn again with it.
    #[inline]
    pub(crate) fn holds_text(&self, t: usize) -> bool {
        (self.texts.0 as usize..self.texts.1 as usize).contains(&t)
    }
}

/// Queues box `i` to be drawn again whole, with what it holds. `None` when it can't be: it's a scroll
/// container's child (drawn when in its window), or what it holds isn't a run of boxes and texts.
pub(crate) fn queue(redraws: &mut Vec<Redraw>, index: &PaintIndex, layout: &LayoutResult, i: usize) -> Option<()> {
    if index.box_units.get(i) != Some(&NO_CMD) {
        return None;
    }
    let (boxes, texts) = splice::extent(layout, i)?;
    redraws.push(Redraw {
        i: i as u32,
        boxes: boxes as u32,
        texts: (texts.start as u32, texts.end as u32),
        at: NO_CMD,
        end: NO_CMD,
        space: NO_CMD,
        parent: NO_CMD,
        order: 0,
    });
    Some(())
}

/// Finds where each of `redraws` goes, before anything is written: false when one can't be drawn again in place
/// (it holds a scroll container, or what's at the place it goes can't be told apart), or two meet. Those drawn
/// again with another are dropped.
pub(crate) fn plan(
    index: &PaintIndex,
    near: &mut resize::Near,
    layout: &LayoutResult,
    tree: &Tree,
    styles: &Styles,
    redraws: &mut Vec<Redraw>,
) -> bool {
    redraws.sort_unstable_by_key(|r| (r.i, std::cmp::Reverse(r.boxes)));
    let mut last = None;
    redraws.retain(|r| {
        let inside = last.is_some_and(|l: Redraw| l.holds(r.i as usize));
        if !inside {
            last = Some(*r);
        }
        !inside
    });
    for r in redraws.iter_mut() {
        let i = r.i as usize;
        // A scroll container's children are drawn by its window, which a build makes: one held, now or
        // before, is a rebuild.
        let range = i..i + r.boxes as usize;
        if index.windows.iter().any(|w| range.contains(&(w.scroller as usize)))
            || layout.boxes[range]
                .iter()
                .any(|b| styles.get(b.node).is_some_and(scrolls))
        {
            return false;
        }
        let bc = &index.boxes[i];
        if bc.is_painted() {
            let run = bc.extent();
            if run.is_empty() {
                return false;
            }
            (r.at, r.end, r.space) = (run.start, run.end, bc.space);
        } else {
            let Some((at, space, parent, order)) = place(index, layout, tree, i) else {
                return false;
            };
            near.find_placed(layout, tree, i);
            if !resize::told_apart(index, near, i, at) {
                return false;
            }
            (r.at, r.end, r.space, r.parent, r.order) = (at, at, space, parent, order);
        }
    }
    // In the order they're drawn, and [`apply`] draws them from the last: of two at one place, the one that had
    // commands there first, then the one that goes in before it. Those that go in at one place are children of
    // one parent with nothing drawn between them, drawn together in their order; others there can't be told
    // apart.
    redraws.sort_unstable_by_key(|r| (r.at, r.end, r.order));
    redraws.windows(2).all(|w| {
        let together = w[0].at == w[0].end && w[1].at == w[1].end && w[0].at == w[1].at;
        w[0].end <= w[1].at && (!together || w[0].parent == w[1].parent)
    })
}

/// Where box `i`, which drew nothing, goes, the space it's drawn in, its parent, and which of its parent's
/// children it is: right after the drawn item before it among them, or where they start. `None` when its parent
/// isn't drawn, or draws its children in a scroll container's window, or doesn't hold it among its children (it's
/// drawn somewhere else).
fn place(index: &PaintIndex, layout: &LayoutResult, tree: &Tree, i: usize) -> Option<(u32, u32, u32, u32)> {
    let p = tree.ancestors(layout.boxes[i].node).find_map(|a| layout.box_index(a))?;
    let pc = &index.boxes[p];
    if !pc.is_painted() || index.box_units[p] != NO_CMD || index.window(p).is_some() {
        return None;
    }
    let children = layout.children(&layout.boxes[p]);
    let k = children.iter().position(|&c| c == Item::Box(i))?;
    let before = children[..k].iter().rev().find_map(|&c| match c {
        Item::Box(j) => index.boxes[j].is_painted().then(|| index.boxes[j].extent().end),
        Item::Text(t) => index.drawn_texts.contains(&(t as u32)).then(|| index.texts[t].end),
    });
    let at = before.unwrap_or(pc.content_end + u32::from(pc.scroll().is_some()));
    let space = if pc.group().is_some() { p as u32 } else { pc.space };
    Some((at, space, p as u32, k as u32))
}

/// Draws each of `redraws`, which [`plan`] placed, again: from the last, so the places before stay put. Records
/// the splice in `index` for [`PaintIndex::take_splice`]; `changed`, commands changed in place before, move too
/// (those cut go).
pub(crate) fn apply(
    b: &mut Builder<'_>,
    list: &mut DisplayList,
    index: &mut PaintIndex,
    near: &mut resize::Near,
    redraws: &[Redraw],
    changed: &mut Vec<Range<usize>>,
) {
    let (layout, tree) = (b.layout, b.tree);
    let mut edit = std::mem::take(&mut index.edit);
    edit.cut.clear();
    edit.added.clear();
    let mut draws_only = true;
    for r in redraws.iter().filter(|r| r.end > r.at) {
        let run = r.at as usize..r.end as usize;
        draws_only &= Cmd::splice_in_groups(&list.cmds[run.clone()]);
        edit.cut.push(run);
    }
    // The builder's own commands and glyphs (the patch's, written already) are kept aside while it draws into
    // the list's.
    let (cmds, glyphs) = (std::mem::take(&mut b.cmds), std::mem::take(&mut b.glyphs));
    let mut k = redraws.len();
    while k > 0 {
        // The last, and those that go in at its place with it.
        let r = redraws[k - 1];
        let (i, s, e) = (r.i as usize, r.at, r.end);
        let mut first = k - 1;
        while s == e && first > 0 && redraws[first - 1].at == s && redraws[first - 1].end == s {
            first -= 1;
        }
        let together = &redraws[first..k];
        k = first;
        if s == e {
            near.find_placed(layout, tree, i);
        }
        for r in together {
            let i = r.i as usize;
            forget(index, i..i + r.boxes as usize, r.texts.0 as usize..r.texts.1 as usize);
        }
        let (db, dt, sorted) = (index.drawn_boxes.len(), index.drawn_texts.len(), index.node_texts.len());
        b.glyphs = std::mem::take(&mut list.glyphs);
        b.index = Some(std::mem::take(index));
        for r in together {
            (b.origin, b.space, b.unit) = (PaintIndex::origin(layout, r.space), r.space, NO_CMD);
            b.boxed(r.i as usize);
        }
        *index = b.index.take().expect("the index lent to the builder");
        list.glyphs = std::mem::take(&mut b.glyphs);
        let n = b.cmds.len() as u32;
        let new_boxes = index.drawn_boxes.split_off(db);
        let new_texts = index.drawn_texts.split_off(dt);
        // What was there before moves past it, then it goes in.
        if s == e {
            resize::insert(list, index, near, i, s, n, changed);
        } else {
            changed.retain(|c| c.end <= s as usize || c.start >= e as usize);
            resize::replace(list, index, i, s, e, n, changed);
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
        let mut drew = index.node_texts.split_off(sorted);
        drew.sort_unstable();
        drew.dedup();
        for x in drew {
            let at = index.node_texts.partition_point(|&y| y < x);
            if index.node_texts.get(at) != Some(&x) {
                index.node_texts.insert(at, x);
            }
        }
        // Those added after it (drawn before, from the last) move with what's after it.
        let by = i64::from(n) - i64::from(e - s);
        for a in edit.added.iter_mut() {
            *a = (a.start as i64 + by) as usize..(a.end as i64 + by) as usize;
        }
        if n > 0 {
            let run = s as usize..(s + n) as usize;
            draws_only &= Cmd::splice_in_groups(&list.cmds[run.clone()]);
            edit.added.push(run);
        }
    }
    (b.cmds, b.glyphs) = (cmds, glyphs);
    edit.cut.sort_unstable_by_key(|r| r.start);
    edit.added.sort_unstable_by_key(|r| r.start);
    splice::merge_touching(&mut edit.cut);
    splice::merge_touching(&mut edit.added);
    index.edit = edit;
    // A splice a renderer can't take (a layer, mask or canvas cut or added) is a list built anew, to it.
    index.edit_ok = draws_only;
    index.edit_whole = !draws_only;
    debug_assert!(index.places_hold(&list.cmds), "a redraw keeps every box's places");
}

/// Puts where the boxes `boxes` and texts `texts` were in the index back to its defaults, as a fresh build
/// leaves what it doesn't draw.
fn forget(index: &mut PaintIndex, boxes: Range<usize>, texts: Range<usize>) {
    let PaintIndex {
        boxes: box_cmds,
        drawn_boxes,
        texts: text_cmds,
        drawn_texts,
        keys,
        run_ranges,
        text_space,
        glyph_room,
        node_texts,
        dead,
        ..
    } = index;
    drawn_boxes.retain(|&j| !boxes.contains(&(j as usize)));
    for bc in &mut box_cmds[boxes] {
        *bc = BoxCmds::default();
    }
    drawn_texts.retain(|&t| {
        let out = texts.contains(&(t as usize));
        if out {
            let t = t as usize;
            let runs = std::mem::replace(&mut run_ranges[t], 0..0);
            if runs != STALE_RUNS {
                *dead += runs.len();
            }
            text_cmds[t] = 0..0;
            keys[t] = NO_KEY;
            text_space[t] = (NO_CMD, false);
            glyph_room[t] = 0;
        }
        !out
    });
    node_texts.retain(|&(_, t)| !texts.contains(&(t as usize)));
}
