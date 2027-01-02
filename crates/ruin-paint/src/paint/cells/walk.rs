//! What a frame's list puts in each cell, and the list its colors are drawn from: the page's own, on the grid, with a
//! mark in place of each character and line.

use super::lines::{Gaps, Joint, Weight};
use super::{CELL, Lines, Mark, Underline};
use crate::paint::*;
use crate::style::cells::HEAVY;
use crate::text::{CellChar, cells_of};
use ruin_css::sort::Sort as _;

/// Where a character's baseline is in its row, in pixels: what the grid's font says.
const BASELINE: f32 = 13.0;

/// The thickest a line through text is, in pixels.
const LINE: f32 = 2.5;

/// Corners no bigger than this are a cell's, which can't be cut.
const SMALL: f32 = 12.0;

pub(crate) struct Walked {
    pub list: DisplayList,
    pub marks: Vec<Mark>,
    pub lines: Vec<Lines>,
}

/// Whole cells: columns `c0` up to `c1`, rows `r0` up to `r1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Area {
    c0: i32,
    r0: i32,
    c1: i32,
    r1: i32,
}

/// The nearest whole cell to `v` cells; what's nearly halfway goes up, however its sums were rounded.
fn whole(v: f32) -> i32 {
    (v + 0.5 + 1.0 / 256.0).floor() as i32
}

impl Area {
    /// The cells nearest to `r`.
    fn near(r: Rect) -> Area {
        Area {
            c0: whole(r.x / CELL.0),
            r0: whole(r.y / CELL.1),
            c1: whole((r.x + r.w) / CELL.0),
            r1: whole((r.y + r.h) / CELL.1),
        }
    }

    /// The cells wholly inside `r`.
    fn inside(r: Rect) -> Area {
        const E: f32 = 1.0 / 64.0;
        Area {
            c0: (r.x / CELL.0 - E).ceil() as i32,
            r0: (r.y / CELL.1 - E).ceil() as i32,
            c1: ((r.x + r.w) / CELL.0 + E).floor() as i32,
            r1: ((r.y + r.h) / CELL.1 + E).floor() as i32,
        }
    }

    fn rect(self) -> Rect {
        Rect::new(
            self.c0 as f32 * CELL.0,
            self.r0 as f32 * CELL.1,
            (self.c1 - self.c0).max(0) as f32 * CELL.0,
            (self.r1 - self.r0).max(0) as f32 * CELL.1,
        )
    }

    fn is_empty(self) -> bool {
        self.c0 >= self.c1 || self.r0 >= self.r1
    }

    fn meets(self, o: Area) -> bool {
        self.c0 < o.c1 && o.c0 < self.c1 && self.r0 < o.r1 && o.r0 < self.r1
    }

    fn cut(self, o: Area) -> Area {
        Area {
            c0: self.c0.max(o.c0),
            r0: self.r0.max(o.r0),
            c1: self.c1.min(o.c1),
            r1: self.r1.min(o.r1),
        }
    }
}

/// The list with its transitions at their values of the time, and what only moves folded in, to the nearest pixel:
/// a scroller on its way is a part of a cell off, which is rounded with what it holds. The page is `scroll` rows up.
fn settled(list: &DisplayList, scroll: usize) -> DisplayList {
    let mut now = DisplayList {
        cmds: list.cmds.clone(),
        glyphs: list.glyphs.clone(),
        tracks: Vec::new(),
        animated: Vec::new(),
        ..*list
    };
    let mut tied = list.animated.as_slice();
    while let Some(&(cmd, _)) = tied.first() {
        let count = tied.partition_point(|&(c, _)| c == cmd);
        let (bindings, rest) = tied.split_at(count);
        tied = rest;
        if let Some(c) = now.cmds.get_mut(cmd as usize) {
            *c = animated_tracks(c, &list.tracks, bindings, list.time);
        }
    }
    for c in &mut now.cmds {
        if let Cmd::PushTransform(t) = c
            && vector::is_translation(t)
        {
            (t[4], t[5]) = (t[4].round(), t[5].round());
        }
    }
    if scroll > 0 {
        let up = Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, 0.0, scroll as f32 * -CELL.1]);
        now.cmds.insert(0, up);
        now.cmds.push(Cmd::PopTransform);
    }
    now.flattened()
}

/// The cell each glyph of a run in the grid's font is in, from `at` (the run's origin through its transforms).
fn cell_of(p: [f32; 2]) -> (i32, i32) {
    (whole(p[0] / CELL.0), whole((p[1] - BASELINE) / CELL.1))
}

/// Whether text in `font` is the grid's.
fn on_grid(engine: &TextEngine, font: FontId) -> bool {
    engine.cell_char(font, u32::from(b' ')).is_some()
}

/// The cells of the text and the borders of `list`, which what's behind them is brought to.
fn placed(list: &DisplayList, engine: &TextEngine) -> (Vec<Area>, Vec<Area>) {
    let (mut texts, mut borders) = (Vec::new(), Vec::new());
    for c in &list.cmds {
        match c {
            Cmd::Glyphs {
                font, origin, glyphs, ..
            } if on_grid(engine, *font) => {
                let mut row: Option<Area> = None;
                for g in list.run(*glyphs) {
                    let (c, r) = cell_of([origin[0] + g.x, origin[1] + g.y]);
                    match &mut row {
                        Some(a) if a.r0 == r => (a.c0, a.c1) = (a.c0.min(c), a.c1.max(c + 1)),
                        _ => {
                            texts.extend(row.take());
                            row = Some(Area {
                                c0: c,
                                r0: r,
                                c1: c + 1,
                                r1: r + 1,
                            });
                        }
                    }
                }
                texts.extend(row);
            }
            Cmd::Border { outer, .. } => borders.push(Area::near(outer.rect)),
            _ => {}
        }
    }
    texts.order_by_key(|a| (a.r0, a.c0));
    texts.dedup();
    (texts, borders)
}

struct Walk<'a> {
    engine: &'a TextEngine,
    columns: i32,
    rows: i32,
    out: Vec<Cmd>,
    marks: Vec<Mark>,
    lines: Vec<Lines>,
    /// The clips open, each inside those around it.
    clips: Vec<Area>,
    /// The transforms open that aren't folded, each through those around it.
    through: Vec<vector::Transform>,
    /// How many groups are open that what's in them may show through, or not show at all.
    faded: usize,
    texts: Vec<Area>,
    borders: Vec<Area>,
}

/// `list`'s characters and lines on a screen of `columns` by `rows`, and the list their colors are drawn from.
pub(crate) fn walk(list: &DisplayList, engine: &TextEngine, (columns, rows): (usize, usize), scroll: usize) -> Walked {
    let list = settled(list, scroll);
    let (texts, borders) = placed(&list, engine);
    let screen = Area {
        c0: 0,
        r0: 0,
        c1: columns as i32,
        r1: rows as i32,
    };
    let mut w = Walk {
        engine,
        columns: columns as i32,
        rows: rows as i32,
        out: Vec::with_capacity(list.cmds.len()),
        marks: vec![Mark::None; columns * rows],
        lines: vec![Lines::default(); columns * rows],
        clips: vec![screen],
        through: Vec::new(),
        faded: 0,
        texts,
        borders,
    };
    let mut second = false;
    for c in &list.cmds {
        // A double border comes as two, one in the other.
        if std::mem::take(&mut second) && matches!(c, Cmd::Border { .. }) {
            continue;
        }
        match c {
            Cmd::Border {
                outer,
                widths,
                colors,
                dash,
                ..
            } => second = w.border(outer, widths, colors, dash),
            Cmd::Glyphs {
                font,
                color,
                blur,
                origin,
                glyphs,
                ..
            } if on_grid(engine, *font) => {
                if *blur == 0.0 {
                    w.text(*font, *color, *origin, list.run(*glyphs));
                }
            }
            c => {
                if let Cmd::Glyphs {
                    size,
                    color,
                    blur: 0.0,
                    stroke: 0.0,
                    origin,
                    glyphs,
                    ..
                } = c
                {
                    w.letters(*size, *color, *origin, list.run(*glyphs));
                }
                w.other(c);
            }
        }
    }
    Walked {
        list: DisplayList {
            size: (columns as f32 * CELL.0, rows as f32 * CELL.1),
            cmds: w.out,
            ..list
        },
        marks: w.marks,
        lines: w.lines,
    }
}

/// The bounds of `r` through `t`.
fn through(t: &vector::Transform, r: Rect) -> Rect {
    let b = vector::bounds(t, [r.x, r.y, r.x + r.w, r.y + r.h]);
    Rect::new(b[0], b[1], b[2] - b[0], b[3] - b[1])
}

/// How long the wave `path` is, if it's a curly underline's: curves from its start, each back to the line.
fn wave(path: &vector::Path) -> Option<f32> {
    let mut end = 0.0;
    for s in path.segs() {
        match s {
            vector::Seg::Move([0.0, 0.0]) => {}
            vector::Seg::Quad(_, [x, 0.0]) => end = *x,
            _ => return None,
        }
    }
    (end > 0.0).then_some(end)
}

fn fill(rect: Rect, color: Color) -> Cmd {
    Cmd::Fill {
        shape: RRect::new(rect, [0.0; 4]),
        paint: Paint::Solid(color),
        joins: [false; 4],
    }
}

/// Whether nothing shows through `paint`.
fn opaque(paint: &Paint) -> bool {
    match paint {
        Paint::Solid(c) => c.a >= 1.0,
        Paint::Linear { stops, tile, .. } | Paint::Radial { stops, tile, .. } | Paint::Conic { stops, tile, .. } => {
            tile.is_none() && stops.iter().all(|s| s.color.a >= 1.0)
        }
    }
}

fn bytes(c: Color) -> [u8; 3] {
    [c.r, c.g, c.b].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

impl Walk<'_> {
    fn clip(&self) -> Area {
        *self.clips.last().expect("the screen")
    }

    fn index(&self, column: i32, row: i32) -> usize {
        (row * self.columns + column) as usize
    }

    /// Whether a cell shows what's drawn now.
    fn shows(&self, column: i32, row: i32) -> bool {
        let c = self.clip();
        (c.c0..c.c1).contains(&column) && (c.r0..c.r1).contains(&row)
    }

    /// Puts `mark` in a cell, over what was there: half a wide character left goes too.
    fn put(&mut self, column: i32, row: i32, mark: Mark) {
        let i = self.index(column, row);
        if self.marks[i] == Mark::Rest && mark != Mark::Rest && column > 0 {
            self.marks[i - 1] = Mark::None;
        }
        if matches!(self.marks[i], Mark::Char { width: 2, .. }) && column + 1 < self.columns {
            self.marks[i + 1] = Mark::None;
        }
        self.marks[i] = mark;
    }

    /// A run of the grid's text.
    fn text(&mut self, font: FontId, color: Color, origin: [f32; 2], glyphs: &[GlyphPos]) {
        if color.a <= 0.0 {
            return;
        }
        let through = self.through.last().copied();
        let seen = through.map(|_| bytes(color));
        // The cell of the last character, for the marks after it, and the cells to draw a mark across.
        let mut last: Option<(i32, i32)> = None;
        let mut band: Option<Area> = None;
        for g in glyphs {
            let Some(CellChar { char, bold, italic }) = self.engine.cell_char(font, g.glyph) else {
                continue;
            };
            let p = [origin[0] + g.x, origin[1] + g.y];
            let (column, row) = match through {
                // The baseline's place in its row is the row's, wherever the transform took it.
                Some(t) => {
                    let top = vector::apply(&t, [p[0], p[1] - BASELINE]);
                    (whole(top[0] / CELL.0), whole(top[1] / CELL.1))
                }
                None => cell_of(p),
            };
            let width = cells_of(char);
            if width == 0 || self.joins(last, char) {
                self.add(last, char);
                continue;
            }
            last = None;
            let fits = column + width as i32 <= self.columns && self.shows(column, row);
            if !fits {
                continue;
            }
            last = Some((column, row));
            self.put(
                column,
                row,
                Mark::Char {
                    char,
                    marks: None,
                    width: width as u8,
                    bold,
                    italic,
                    color: seen,
                },
            );
            if width == 2 {
                self.put(column + 1, row, Mark::Rest);
            }
            if char == ' ' || char == '\u{a0}' || seen.is_some() {
                continue;
            }
            let end = column + width as i32;
            match &mut band {
                Some(b) if b.r0 == row && b.c1 == column => b.c1 = end,
                b => {
                    let now = Area {
                        c0: column,
                        r0: row,
                        c1: end,
                        r1: row + 1,
                    };
                    let done = b.replace(now);
                    self.out.extend(done.map(|b| mark_across(b, color)));
                }
            }
        }
        self.out.extend(band.map(|b| mark_across(b, color)));
    }

    /// A run of text that's bigger than a cell, which is drawn as a picture of itself.
    fn letters(&mut self, size: f32, color: Color, origin: [f32; 2], glyphs: &[GlyphPos]) {
        if color.a < 1.0 || self.faded > 0 || !self.through.is_empty() {
            return;
        }
        for g in glyphs {
            // As far as a letter goes, about: past it there's nothing in its color to find.
            let (x, y) = (origin[0] + g.x, origin[1] + g.y);
            let around = Rect::new(x - 0.25 * size, y - size, 1.5 * size, 1.4 * size);
            let a = Area::near(around).cut(self.clip());
            for row in a.r0..a.r1 {
                for column in a.c0..a.c1 {
                    if self.marks[self.index(column, row)] == Mark::None {
                        self.put(column, row, Mark::Letters(bytes(color)));
                    }
                }
            }
        }
    }

    /// Whether `c` is the second half of a flag, whose first is in the cell `last`.
    fn joins(&self, last: Option<(i32, i32)>, c: char) -> bool {
        let half = |c: char| ('\u{1f1e6}'..='\u{1f1ff}').contains(&c);
        half(c)
            && last.is_some_and(|(column, row)| {
                matches!(&self.marks[self.index(column, row)], Mark::Char { char, marks: None, .. } if half(*char))
            })
    }

    /// Adds a mark to the character in the cell `last`, but for what tells a terminal how to draw it: they don't
    /// agree on that, and the page has said how wide it is.
    fn add(&mut self, last: Option<(i32, i32)>, c: char) {
        let format = matches!(c as u32,
            0xad | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfe00..=0xfe0f | 0xfeff
            | 0x1f3fb..=0x1f3ff | 0xe0000..=0xe0fff | 0x20e3);
        let Some((column, row)) = last.filter(|_| !format) else {
            return;
        };
        let i = self.index(column, row);
        let flag = cells_of(c) > 0;
        if let Mark::Char { marks, width, .. } = &mut self.marks[i] {
            let mut s = marks.take().map_or_else(String::new, String::from);
            s.push(c);
            *marks = Some(s.into());
            if flag {
                *width = 2;
            }
        }
        if flag && column + 1 < self.columns {
            self.marks[i + 1] = Mark::Rest;
        }
    }

    /// A box's border, or its outline: a line through the middle of the cells along it. Returns whether it's the
    /// outer of two rings, whose inner comes next.
    fn border(&mut self, outer: &RRect, widths: &[f32; 4], colors: &[Rgba8; 4], dash: &[Dash; 4]) -> bool {
        let on = |side: usize| widths[side] > 0.0 && !colors[side].is_transparent();
        let a = Area::near(outer.rect);
        if a.is_empty() || !self.through.is_empty() {
            return false;
        }
        let cell = |side: usize| if side.is_multiple_of(2) { CELL.1 } else { CELL.0 };
        let share = (0..4)
            .filter(|&s| widths[s] > 0.0)
            .map(|s| widths[s] / cell(s))
            .fold(0.0, f32::max);
        // A groove's or ridge's rings are half its width, a double line's a third.
        let two = share > 0.0 && share < 0.75 && widths.iter().all(|&w| w == 0.0 || w > 1.5);
        let double = two && share < 0.4;
        let joint = |side: usize, to: [bool; 4]| Joint {
            to,
            weight: match () {
                () if double => Weight::Double,
                () if share > 1.0 && widths[side] >= cell(side) + 0.5 * HEAVY => Weight::Heavy,
                () => Weight::Light,
            },
            gaps: match dash[side] {
                Dash::Solid => Gaps::None,
                Dash::Dashed => Gaps::Dashed,
                Dash::Dotted => Gaps::Dotted,
            },
            round: outer.radii.iter().any(|&r| r > 0.0),
        };
        let (top, right, bottom, left) = (on(0), on(1), on(2), on(3));
        for (side, row) in [(0, a.r0), (2, a.r1 - 1)] {
            if !on(side) {
                continue;
            }
            for column in a.c0..a.c1 {
                let (first, last) = (column == a.c0, column == a.c1 - 1);
                // The corners turn; an end with no side to turn into goes on to the cell's edge.
                let to = [false, !last || !right, false, !first || !left];
                self.line(column, row, joint(side, to));
            }
            let y = row as f32 * CELL.1 + 6.0;
            let x0 = a.c0 as f32 * CELL.0 + if left { 3.0 } else { 0.0 };
            let x1 = a.c1 as f32 * CELL.0 - if right { 3.0 } else { 0.0 };
            self.out
                .push(fill(Rect::new(x0, y, x1 - x0, 4.0), colors[side].color()));
        }
        for (side, column) in [(3, a.c0), (1, a.c1 - 1)] {
            if !on(side) {
                continue;
            }
            for row in a.r0..a.r1 {
                let (first, last) = (row == a.r0, row == a.r1 - 1);
                let to = [!first || !top, false, !last || !bottom, false];
                self.line(column, row, joint(side, to));
            }
            let x = column as f32 * CELL.0 + 3.0;
            let y0 = a.r0 as f32 * CELL.1 + if top { 10.0 } else { 0.0 };
            let y1 = a.r1 as f32 * CELL.1 - if bottom { 10.0 } else { 0.0 };
            self.out
                .push(fill(Rect::new(x, y0, 2.0, (y1 - y0).max(0.0)), colors[side].color()));
        }
        two
    }

    /// A line through a cell: joined to those already there, over any character.
    fn line(&mut self, column: i32, row: i32, joint: Joint) {
        if !self.shows(column, row) {
            return;
        }
        let i = self.index(column, row);
        let joint = match self.marks[i] {
            Mark::Line(was) => was.and(joint),
            _ => joint,
        };
        self.put(column, row, Mark::Line(joint));
    }

    /// Everything but the grid's text and borders: drawn as it is, but for what's brought to the grid.
    fn other(&mut self, c: &Cmd) {
        match c {
            Cmd::Fill { shape, paint, joins } => {
                if self.through_text(shape.rect, paint) {
                    return;
                }
                let area = Area::near(shape.rect);
                // What's behind text or in a border is as many cells as they are; the rest is drawn as it is, to a
                // part of a cell.
                let held = self.through.is_empty()
                    && (self.borders.contains(&area) || self.texts.iter().any(|t| t.meets(area)));
                let shape = match held {
                    true => RRect::new(area.rect(), [0.0; 4]),
                    false => *shape,
                };
                if self.faded == 0
                    && self.through.is_empty()
                    && opaque(paint)
                    && shape.radii.iter().all(|&r| r <= SMALL)
                {
                    self.cover(Area::inside(shape.rect));
                }
                if shape.rect.w > 0.0 && shape.rect.h > 0.0 {
                    self.out.push(Cmd::Fill {
                        shape,
                        paint: paint.clone(),
                        joins: *joins,
                    });
                }
            }
            // A curly underline.
            Cmd::Path {
                transform,
                style: vector::PathStyle::Stroke(s),
                brush: Brush::Solid(color),
                path,
            } if s.width <= LINE
                && vector::is_translation(transform)
                && wave(path).is_some_and(|w| self.curly(transform, w, *color)) => {}
            // It hides what a border's own pixels don't cover, of which a line's cells have none.
            Cmd::SeamUnderlay(_) => {}
            Cmd::PushClip(shape) => {
                let area = Area::near(shape.rect);
                let shape = match self.through.is_empty() && shape.radii.iter().all(|&r| r <= SMALL) {
                    true => RRect::new(area.rect(), [0.0; 4]),
                    false => *shape,
                };
                let clip = match self.through.last() {
                    Some(t) => self.clip().cut(Area::near(through(t, shape.rect))),
                    None => self.clip().cut(area),
                };
                self.clips.push(clip);
                self.out.push(Cmd::PushClip(shape));
            }
            Cmd::PushClipPath(_) => {
                self.clips.push(self.clip());
                self.out.push(c.clone());
            }
            Cmd::PopClip => {
                if self.clips.len() > 1 {
                    self.clips.pop();
                }
                self.out.push(Cmd::PopClip);
            }
            Cmd::PushTransform(t) => {
                let t = match self.through.last() {
                    Some(around) => vector::concat(around, t),
                    None => *t,
                };
                self.through.push(t);
                self.out.push(c.clone());
            }
            Cmd::PopTransform => {
                self.through.pop();
                self.out.push(Cmd::PopTransform);
            }
            c => {
                match c {
                    Cmd::PushLayer { .. }
                    | Cmd::PushOpacity { .. }
                    | Cmd::PushFilter(_)
                    | Cmd::PushMask { .. }
                    | Cmd::PushProjection(_) => self.faded += 1,
                    Cmd::PopLayer | Cmd::PopOpacity | Cmd::PopFilter | Cmd::PopMask | Cmd::PopProjection => {
                        self.faded = self.faded.saturating_sub(1);
                    }
                    _ => {}
                }
                self.out.push(c.clone());
            }
        }
    }

    /// Takes what's in the cells of `a` out of them: something opaque was drawn over it.
    fn cover(&mut self, a: Area) {
        let a = a.cut(self.clip());
        for row in a.r0..a.r1 {
            for column in a.c0..a.c1 {
                self.put(column, row, Mark::None);
                let i = self.index(column, row);
                self.lines[i] = Lines::default();
            }
        }
    }

    /// Whether a fill is a line under or through text, which is then drawn as the terminal's own.
    fn through_text(&mut self, rect: Rect, paint: &Paint) -> bool {
        if rect.h > LINE || rect.w < CELL.0 * 0.5 || !self.through.is_empty() {
            return false;
        }
        let (color, dash) = match paint {
            Paint::Solid(c) => (*c, None),
            Paint::Linear {
                start,
                end,
                stops,
                repeat: true,
                ..
            } => (stops[0].color, Some(0.5 * (end[0] - start[0]))),
            _ => return false,
        };
        let row = (rect.y / CELL.1).floor() as i32;
        let area = Area {
            c0: whole(rect.x / CELL.0),
            r0: row,
            c1: whole((rect.x + rect.w) / CELL.0),
            r1: row + 1,
        };
        if !self.texts.iter().any(|t| t.meets(area)) {
            return false;
        }
        let within = rect.y - row as f32 * CELL.1;
        let under = match dash {
            None => Underline::Single,
            Some(on) if on > rect.h * 1.5 => Underline::Dashed,
            Some(_) => Underline::Dotted,
        };
        self.each_line(area, color, |l| match within {
            // The two of a double line are a pixel each side of where one is.
            y if y >= BASELINE - 0.5 && l.under == Underline::Single && under == Underline::Single => {
                l.under = Underline::Double;
            }
            y if y >= BASELINE - 0.5 => l.under = under,
            y if y > 4.0 => l.strike = true,
            // A line over text has no character of its own.
            _ => {}
        });
        true
    }

    /// Whether a wave is a curly underline of text.
    fn curly(&mut self, t: &vector::Transform, width: f32, color: Color) -> bool {
        let row = ((t[5] - 1.0) / CELL.1).floor() as i32;
        let area = Area {
            c0: whole(t[4] / CELL.0),
            r0: row,
            c1: whole((t[4] + width) / CELL.0),
            r1: row + 1,
        };
        let text = self.texts.iter().any(|t| t.meets(area));
        if text {
            self.each_line(area, color, |l| l.under = Underline::Curly);
        }
        text
    }

    fn each_line(&mut self, area: Area, color: Color, set: impl Fn(&mut Lines)) {
        let a = area.cut(self.clip());
        for column in a.c0..a.c1 {
            for row in a.r0..a.r1.min(self.rows) {
                let i = self.index(column, row);
                set(&mut self.lines[i]);
                if self.lines[i].under != Underline::None {
                    self.lines[i].under_color = Some(bytes(color));
                }
            }
        }
    }
}

/// The mark a run of characters' color is read back from.
fn mark_across(a: Area, color: Color) -> Cmd {
    let r = a.rect();
    fill(Rect::new(r.x + 2.0, r.y + 6.0, r.w - 4.0, 4.0), color)
}
