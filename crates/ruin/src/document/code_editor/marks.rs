//! The cursors, what they have selected, the line and the brackets they're at, and what was found.

use super::rows::MOST_COLORED;
use super::*;
use crate::code::{Place, Selection, SnippetPlace};
use crate::document::field::lines::{Rows, over};
use crate::document::letters;

/// How far from the editor's side a cursor that's brought into view is, in pixels, as in VS Code.
const BESIDE: f32 = 30.0;

/// What's over a line that comes into view near the top, as in VS Code: at least so many lines, and so much of the editor.
const NEAR_TOP: (f32, f32) = (5.0, 0.2);

/// The boxes for them, which are used again as they come and go.
#[derive(Default)]
pub(super) struct Marks {
    current: Vec<NodeId>,
    selected: Vec<NodeId>,
    carets: Vec<NodeId>,
    composing: Vec<NodeId>,
    within: Vec<NodeId>,
    found: Vec<NodeId>,
    at: Vec<NodeId>,
    brackets: Vec<NodeId>,
    places: Vec<NodeId>,
    ends: Vec<NodeId>,
    folded: Vec<NodeId>,
    /// What says after a folded line that there's more.
    pub(super) more: Vec<NodeId>,
    pairs: Pairs,
}

/// With more cursors than this, no brackets are marked, as in VS Code.
const MOST_PAIRS: usize = 100;

/// The brackets to mark, and the text and cursors that they're for.
#[derive(Default)]
struct Pairs {
    of: Option<(u64, Vec<Place>)>,
    brackets: Vec<Range<Place>>,
}

impl Pairs {
    /// Finds them again when the text or a cursor is another. False when that takes more than a frame's work, and the next
    /// one goes on.
    fn sync(&mut self, editor: &mut Editor, selections: &[Selection]) -> bool {
        let mut at = Vec::new();
        if selections.len() <= MOST_PAIRS {
            at.extend(selections.iter().filter(|s| s.is_empty()).map(|s| s.caret));
        }
        let of = Some((editor.version(), at));
        if self.of == of {
            return true;
        }
        self.of = None;
        self.brackets.clear();
        for &place in of.iter().flat_map(|(_, at)| at) {
            match editor.brackets_at(place, MOST_COLORED) {
                Ok(pair) => self
                    .brackets
                    .extend(pair.into_iter().flat_map(|pair| [pair.open, pair.close])),
                Err(_) => return false,
            }
        }
        // Two cursors in one pair mark it once.
        self.brackets.sort_by_key(|range| range.start);
        self.brackets.dedup();
        self.of = of;
        true
    }
}

/// Where one goes, and the style it has.
pub(super) struct Mark {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) style: Option<String>,
}

/// What was found in the lines in view.
#[derive(Default)]
struct Found {
    /// How far down the lines are that are looked in, when that isn't all of them.
    within: Vec<f32>,
    matches: Vec<Range<Place>>,
    /// The one of `matches` that the find box went to.
    at: Option<usize>,
}

impl Found {
    fn of(view: &mut View) -> Found {
        let (Some(first), Some(last)) = (
            view.rows.iter().map(|r| r.line).min(),
            view.rows.iter().map(|r| r.line).max(),
        ) else {
            return Found::default();
        };
        let editor = &mut view.editor;
        if !editor.is_finding() {
            return Found::default();
        }
        let parts = editor.find_within();
        let has = |line: &usize| parts.iter().any(|p| p.start.line <= *line && *line <= p.end.line);
        let within = view.rows.iter().filter(|row| has(&row.line));
        let within = within.map(|row| row.down(view.height)).collect();
        let at = if editor.is_at_match() {
            editor.current_match()
        } else {
            None
        };
        let all = editor.matches();
        let from = all.partition_point(|m| m.end.line < first);
        let to = all.partition_point(|m| m.start.line <= last).max(from);
        Found {
            within,
            matches: all[from..to].to_vec(),
            at: at.and_then(|at| at.checked_sub(from)).filter(|&at| at < to - from),
        }
    }
}

/// The part of `range` that's on `line`, as a mark over the letters there. One that goes on to the next line has `half` a
/// letter more.
pub(super) fn mark_on(text: &Rows<'_>, line: usize, range: &Range<Place>, half: f32) -> Option<(f32, String)> {
    let from = if range.start.line == line { range.start.at } else { 0 };
    let to = if range.end.line == line {
        range.end.at
    } else {
        usize::MAX
    };
    let mut pieces = text.pieces(0, from..to);
    if range.end.line > line {
        let right = text.extent(0)[1];
        pieces.push([right, right + half]);
    }
    let pieces = letters::joined(pieces);
    (!pieces.is_empty()).then(|| over(&pieces))
}

/// Where the places are of the snippet that's being filled in, and where it ends.
fn places(view: &View, frame: &Frame, half: f32) -> [Vec<Mark>; 2] {
    let mut all = [Vec::new(), Vec::new()];
    let places = view.editor.snippet_places();
    for row in view.rows.iter().filter(|_| !places.is_empty()) {
        let on = |p: &&SnippetPlace| p.range.start.line <= row.line && row.line <= p.range.end.line;
        let mut here = places.iter().filter(on).peekable();
        let Some(text) = here.peek().and_then(|_| Rows::of(frame, row.node)) else {
            continue;
        };
        let y = row.down(view.height);
        for place in here {
            let mark = if place.range.is_empty() {
                let (x, ..) = text.caret(place.range.start.at.min(text.shown().len()));
                Some((x, "width: 0".to_owned()))
            } else {
                mark_on(&text, row.line, &place.range, half)
            };
            let style = |(x, style)| Mark {
                x,
                y,
                style: Some(style),
            };
            all[place.is_last as usize].extend(mark.map(style));
        }
    }
    all
}

impl View {
    /// How far down the editor is to be scrolled for `line` to be in view, when it's scrolled by `y` now and `tall` of it is
    /// shown. There are as many lines on either side of it as may stay at the top, so that it isn't behind those.
    pub(super) fn revealed(&self, line: usize, how: Reveal, y: f32, tall: f32) -> f32 {
        let begins = self.editor.row(line) as f32 * self.height;
        // All of that fits in what's shown.
        let around = (((tall / self.height - 2.0) / 2.0).floor()).clamp(0.0, self.headings.most as f32);
        let (above, below) = match how {
            Reveal::Pressed => (0.0, 0.0),
            Reveal::Top => (around * self.height, (around - 1.0).max(0.0) * self.height),
            // The one after it is for the scroll bar, which lies over the last one.
            _ => (around * self.height, around.max(1.0) * self.height),
        };
        let (top, bottom) = (begins - above, begins + self.height + below);
        let to = match how {
            Reveal::Middle if top < y || bottom > y + tall => ((top + bottom - tall) / 2.0).round(),
            Reveal::Top if top < y || bottom > y + tall => {
                let over = (NEAR_TOP.0 * self.height).max(tall * NEAR_TOP.1);
                (top - over).max(bottom - tall)
            }
            Reveal::Middle | Reveal::Top => y,
            _ => y.min(top).max(bottom - tall),
        };
        to.max(0.0)
    }
}

impl Document {
    /// Puts an editor's cursors and selections where the live frame has the text they're in, and brings in the main cursor when
    /// that was asked for. Says whether that changed anything.
    pub(super) fn sync_code_marks(&mut self, view: &mut View) -> bool {
        let found = Found::of(view);
        let selections = view.editor.selections();
        let mut current = Vec::new();
        // A line with something selected isn't marked, as the two would be hard to tell apart.
        if selections.iter().all(Selection::is_empty) {
            let mut lines: Vec<usize> = selections.iter().map(|s| s.caret.line).collect();
            lines.sort_unstable();
            lines.dedup();
            let shown = view.rows.iter().filter(|r| lines.binary_search(&r.line).is_ok());
            current.extend(shown.map(|row| Mark {
                x: 0.0,
                y: row.down(view.height),
                style: None,
            }));
        }
        if !view.marks.pairs.sync(&mut view.editor, &selections) {
            self.wake_at(self.media.time);
        }
        let Some((frame, _)) = &self.current else { return false };
        let (mut selected, mut carets, mut composing) = (Vec::new(), Vec::new(), Vec::new());
        let (mut matches, mut at) = (Vec::new(), Vec::new());
        let (mut folded, mut more) = (Vec::new(), Vec::new());
        let composed = view.editor.composing();
        // Half of a letter shows that a selection goes on to the next line.
        let half = frame
            .styles
            .get(view.boxes.text)
            .map_or(4.0, |s| (s.font_size * 0.3).round());
        for row in &view.rows {
            let y = row.down(view.height);
            let closed = row.fold == Some(true);
            let here = |s: &&Selection| s.start().line <= row.line && row.line <= s.end().line;
            let mut cursors = selections.iter().filter(here).peekable();
            let before = found.matches.partition_point(|m| m.end.line < row.line);
            let mut found_here = (found.matches.iter().enumerate().skip(before))
                .take_while(|(_, m)| m.start.line <= row.line)
                .peekable();
            if !closed && cursors.peek().is_none() && found_here.peek().is_none() {
                continue;
            }
            let Some(text) = Rows::of(frame, row.node) else {
                continue;
            };
            if closed {
                let [_, x] = text.extent(0);
                folded.push(Mark { x: 0.0, y, style: None });
                more.push(Mark { x, y, style: None });
            }
            for range in composed.iter().filter(|r| r.start.line == row.line) {
                for [left, right] in letters::joined(text.pieces(0, range.start.at..range.end.at)) {
                    composing.push(Mark {
                        x: left,
                        y,
                        style: Some(format!("width: {}px", right - left)),
                    });
                }
            }
            for (i, range) in found_here {
                let to = if found.at == Some(i) { &mut at } else { &mut matches };
                if range.is_empty() {
                    // Nothing was found there, such as by `^`: a line shows where.
                    let (x, ..) = text.caret(range.start.at.min(text.shown().len()));
                    let style = Some("width: 2px".to_owned());
                    to.push(Mark { x, y, style });
                } else if let Some((x, style)) = mark_on(&text, row.line, range, half) {
                    let style = Some(style);
                    to.push(Mark { x, y, style });
                }
            }
            for s in cursors {
                if !s.is_empty()
                    && let Some((x, style)) = mark_on(&text, row.line, &s.range(), half)
                {
                    let style = Some(style);
                    selected.push(Mark { x, y, style });
                }
                if s.caret.line == row.line {
                    let (x, ..) = text.caret(s.caret.at.min(text.shown().len()));
                    carets.push(Mark { x, y, style: None });
                }
            }
        }
        let mut brackets = Vec::new();
        for range in &view.marks.pairs.brackets {
            let line = range.start.line;
            if let Some(row) = view.rows.iter().find(|row| row.line == line)
                && let Some((x, style)) = Rows::of(frame, row.node).and_then(|text| mark_on(&text, line, range, half))
            {
                let style = Some(style);
                let y = row.down(view.height);
                brackets.push(Mark { x, y, style });
            }
        }
        let [places, ends] = places(view, frame, half);
        let within = (found.within.iter())
            .map(|&y| Mark { x: 0.0, y, style: None })
            .collect::<Vec<_>>();
        let mut changed = false;
        let Boxes {
            under,
            over,
            gutter,
            scroll,
            ..
        } = view.boxes;
        changed |= self.place_code_marks(&mut view.marks.current, under, "ruin-code-current", &current);
        changed |= self.place_code_marks(&mut view.marks.folded, under, "ruin-code-folded", &folded);
        changed |= self.place_code_marks(&mut view.marks.selected, under, "ruin-code-selected", &selected);
        changed |= self.place_code_marks(&mut view.marks.within, under, "ruin-code-within", &within);
        changed |= self.place_code_marks(&mut view.marks.found, under, "ruin-code-found", &matches);
        changed |= self.place_code_marks(&mut view.marks.at, under, "ruin-code-at", &at);
        changed |= self.place_code_marks(&mut view.marks.brackets, under, "ruin-code-bracket", &brackets);
        changed |= self.place_code_marks(&mut view.marks.places, under, "ruin-code-place", &places);
        changed |= self.place_code_marks(&mut view.marks.ends, under, "ruin-code-end", &ends);
        changed |= self.place_code_marks(&mut view.marks.composing, over, "ruin-code-composing", &composing);
        changed |= self.place_code_marks(&mut view.marks.more, over, "ruin-code-more", &more);
        if self.place_code_marks(&mut view.marks.carets, over, "ruin-code-caret", &carets) {
            changed = true;
            // One that moved is seen at once.
            self.animating.restart.extend(&view.marks.carets);
        }
        if let Some(how) = view.reveal.take() {
            changed |= self.reveal_code_caret(view, how);
        }
        // The numbers stay where they are as the text goes past.
        let x = self.media.scroll_offset(scroll).0;
        changed |= self.set_translate(gutter, Some((x, 0.0))).changed();
        changed
    }

    /// Scrolls to an editor's main cursor, where the live frame has it.
    fn reveal_code_caret(&mut self, view: &View, how: Reveal) -> bool {
        let caret = view.caret();
        let Some((wide, tall)) = self.code_view(view) else {
            return false;
        };
        let Some((frame, _)) = &self.current else { return false };
        let (mut x, mut y) = self.media.scroll_offset(view.boxes.scroll);
        y = view.revealed(caret.line, how, y, tall);
        if how == Reveal::Middle
            && let Some(end) = self.problem_box_end(view)
        {
            // What's said of the problem there is in view too, when that leaves its line in view.
            y = y.max((end - tall).min(view.editor.row(caret.line) as f32 * view.height));
        }
        let gutter = frame.layout.box_of(view.boxes.gutter).map_or(0.0, |b| b.rect.w);
        if let Some(row) = view.rows.iter().find(|r| r.line == caret.line)
            && let Some(text) = Rows::of(frame, row.node)
        {
            let at = text.caret(caret.at.min(text.shown().len())).0;
            let room = wide - gutter - view.minimap.takes();
            if at < x {
                x = at - BESIDE;
            } else if at + 2.0 > x + room {
                x = at + BESIDE - room;
            }
        }
        self.scroll_set(view.boxes.scroll, (x, y))
    }

    /// Has one of `boxes` at each of `marks`, and the rest hidden.
    pub(super) fn place_code_marks(
        &mut self,
        boxes: &mut Vec<NodeId>,
        parent: NodeId,
        tag: &str,
        marks: &[Mark],
    ) -> bool {
        let mut changed = false;
        while boxes.len() < marks.len() {
            changed = true;
            boxes.push(self.append_element(parent, tag));
        }
        for (i, &node) in boxes.iter().enumerate() {
            let mark = marks.get(i);
            changed |= self.set_class(node, "on", mark.is_some()).changed();
            if let Some(mark) = mark {
                changed |= self.set_translate(node, Some((mark.x, mark.y))).changed();
                changed |= self.set_attr(node, "style", mark.style.as_deref()).changed();
            }
        }
        changed
    }
}
