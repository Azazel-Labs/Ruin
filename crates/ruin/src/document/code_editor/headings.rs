//! The lines that stay at the top of the editor: the function and the block that what's on screen is in.

use super::*;
use crate::code::FoldWith;
use crate::code::Headings;
use crate::document::field::lines::Rows;
use crate::document::{KeyOutcome, User};

/// How many there are at most, when the page doesn't say: as in VS Code.
const MOST: usize = 5;

/// The most that a page can ask for.
const MOST_ASKED: usize = 20;

/// How much of the editor they take up at most.
const PART: f32 = 0.25;

/// Their boxes, and what those were last made for.
#[derive(Default)]
pub(super) struct Shown {
    /// What the page asks for, as it's written there, once that was read, and how many that is.
    asked: Option<String>,
    read: bool,
    pub(super) most: usize,
    boxes: Option<Boxes>,
    rows: Vec<rows::Row>,
    pub(super) lines: Headings,
    of: Of,
}

/// The box for all of them, and those of their text and numbers in it.
#[derive(Clone, Copy)]
struct Boxes {
    all: NodeId,
    text: NodeId,
    gutter: NodeId,
}

/// What they look as they do for, besides which they are.
#[derive(Default, PartialEq)]
struct Of {
    version: u64,
    problems: u64,
    places: Vec<rows::Place>,
    height: u32,
    width: u32,
    widest: u32,
}

impl Shown {
    /// What they look like is to be found again. This has their rows.
    pub(super) fn forget(&mut self) -> &mut [rows::Row] {
        self.of = Of::default();
        &mut self.rows
    }
}

impl Document {
    /// Takes in how many lines stay at the top, when the page has another number than before.
    pub(super) fn sync_code_headings_wanted(&mut self, view: &mut View) {
        let asked = self.attr(view.node, "sticky-scroll");
        if view.headings.read && asked == view.headings.asked.as_deref() {
            return;
        }
        let asked = asked.map(str::to_owned);
        let wanted = asked.as_deref().map(str::trim);
        view.headings.most = match wanted {
            None | Some("" | "on") => MOST,
            Some("off") => 0,
            Some(number) => match number.parse::<usize>() {
                Ok(number) if number <= MOST_ASKED => number,
                _ => {
                    self.warn_of_code(
                        view.node,
                        "code-sticky-scroll",
                        format!("`sticky-scroll` is `{number}`, which isn't how many lines can stay at the top"),
                        format!("give it a number from 0 to {MOST_ASKED}, or `off`"),
                    );
                    MOST
                }
            },
        };
        view.headings.asked = asked;
        view.headings.read = true;
    }

    /// Shows the lines that stay at the top where the editor is scrolled to now. Says whether that changed anything.
    pub(super) fn sync_code_headings(&mut self, view: &mut View) -> bool {
        let Some((wide, tall)) = self.code_view(view) else {
            return false;
        };
        let wide = wide - view.minimap.takes();
        let (x, y) = self.media.scroll_offset(view.boxes.scroll);
        let most = (tall / view.height * PART).round() as usize;
        let lines = view.editor.headings(y, view.height, view.headings.most.min(most));
        if lines.lines.is_empty() && view.headings.lines.lines.is_empty() {
            return false;
        }
        let ends = self.shows_heading_ends(view);
        let places: Vec<rows::Place> = (lines.lines.iter().enumerate())
            .map(|(i, heading)| {
                let line = if ends == Some(i) { heading.end } else { heading.line };
                let fold = view.editor.fold_at(line).map(|fold| fold.closed);
                (line, i, fold)
            })
            .collect();
        let of = Of {
            version: view.editor.version(),
            problems: view.editor.problems_version(),
            places,
            height: view.height.to_bits(),
            width: wide.to_bits(),
            widest: view.widest.to_bits(),
        };
        let boxes = match view.headings.boxes {
            Some(boxes) => boxes,
            None => {
                let all = self.append_element(view.boxes.space, "ruin-code-headings");
                let text = self.append_element(all, "ruin-code-headings-text");
                let gutter = self.append_element(all, "ruin-code-headings-gutter");
                *view.headings.boxes.insert(Boxes { all, text, gutter })
            }
        };
        let mut changed = self.set_translate(boxes.all, Some((x, y))).changed();
        changed |= self.set_translate(boxes.text, Some((-x, 0.0))).changed();
        // The colors of a line may come after it does.
        let end = of.places.iter().map(|place| place.0 + 1).max().unwrap_or(0);
        let colored = view.editor.color(end, rows::MOST_COLORED);
        if !colored {
            self.wake_at(self.media.time);
        }
        if colored && view.is_colored() && of == view.headings.of && lines == view.headings.lines {
            return changed;
        }
        let tall = lines.lines.len() as f32 * view.height - lines.up;
        changed |= self.set_class(boxes.all, "on", !lines.lines.is_empty()).changed();
        let style = format!("width: {wide}px; height: {tall}px");
        changed |= self.set_attr(boxes.all, "style", Some(&style)).changed();
        let style = format!("width: calc({}px + 4ch)", view.widest);
        changed |= self.set_attr(boxes.text, "style", Some(&style)).changed();
        let mut shown = std::mem::take(&mut view.headings.rows);
        changed |= self.take_rows(&mut shown, (boxes.text, boxes.gutter), &of.places);
        let last = shown.len().saturating_sub(1);
        view.find_tagged(of.places.iter().map(|place| place.0).min().unwrap_or(0), end);
        for (i, row) in shown.iter_mut().enumerate() {
            let up = if i == last { lines.up } else { 0.0 };
            let down = Some((0.0, row.down(view.height) - up));
            changed |= self.set_translate(row.node, down).changed();
            changed |= self.set_translate(row.number, down).changed();
            // The others are over it, as it goes up behind them.
            changed |= self.set_class(row.node, "last", i == last).changed();
            changed |= self.set_class(row.number, "last", i == last).changed();
            changed |= self.show_row(row, view);
        }
        view.headings.rows = shown;
        view.headings.lines = lines;
        view.headings.of = of;
        changed
    }

    /// Which of the lines at the top is to show the one that it ends at: that's for the one with the pointer on it, while
    /// Shift is held.
    fn shows_heading_ends(&self, view: &View) -> Option<usize> {
        let held = |user: &User| self.modifiers(*user).shift;
        (User::ALL.iter().copied())
            .filter(held)
            .find_map(|user| self.code_heading_at(view, self.hovered(user)?))
    }

    /// Which of the lines that stay at the top `target` is in.
    pub(super) fn code_heading_at(&self, view: &View, target: NodeId) -> Option<usize> {
        let within = |node| self.tree.is_inside(target, node);
        let rows = view.headings.rows.iter();
        (rows.clone()).position(|row| within(row.node) || within(row.number))
    }

    /// A press on a line that stays at the top goes there, to where it ends with Shift held, or folds it when it's on
    /// the arrow. `None` when it isn't on one.
    pub(super) fn press_heading(&mut self, user: User, i: usize, target: NodeId, at: (f32, f32)) -> Option<KeyOutcome> {
        let view = &self.code.list[i];
        let row = self.code_heading_at(view, target)?;
        let heading = *view.headings.lines.lines.get(row)?;
        let shown = &view.headings.rows[row];
        let shift = self.modifiers(user).shift;
        if shown.arrow == Some(target) && !shift {
            return Some(self.fold_heading(i, row, heading.line));
        }
        let place = if shift {
            Place::new(heading.end, 0)
        } else {
            let (frame, _) = self.current.as_ref()?;
            let on_text = self.tree.is_inside(target, shown.node);
            let (across, _) = self.point_in(shown.node, at.0, at.1)?;
            let text = Rows::of(frame, shown.node).filter(|_| on_text);
            Place::new(heading.line, text.map_or(0, |text| text.byte_in_row(0, across)))
        };
        let how = if shift { Reveal::Middle } else { Reveal::Near };
        let view = &mut self.code.list[i];
        view.editor.set_selections([Selection::at(place)]);
        view.reveal = Some(how);
        view.doing.leave_key();
        Some(KeyOutcome::Caret(view.node))
    }

    /// Folds or unfolds the line that's `row`th at the top, and scrolls so that it stays there.
    fn fold_heading(&mut self, i: usize, row: usize, line: usize) -> KeyOutcome {
        let view = &mut self.code.list[i];
        view.editor.toggle_fold(line, FoldWith::Alone);
        view.doing.leave_key();
        let (node, scroll) = (view.node, view.boxes.scroll);
        let top = view.editor.row(line) as f32 - row as f32;
        let y = (top * view.height + 1.0).max(0.0);
        let x = self.media.scroll_offset(scroll).0;
        self.scroll_set(scroll, (x, y));
        KeyOutcome::Caret(node)
    }
}
