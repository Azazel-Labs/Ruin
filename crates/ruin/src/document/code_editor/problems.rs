//! What's wrong with the text: what's under it, the box that says what a problem is, and the marks beside the scroll bar,
//! which have what was found and the cursors too. Ported from VS Code's `decorations.ts`, `gotoErrorWidget.ts` and
//! `overviewRuler.ts` (see `code/editor/LICENSE`).

use super::marks::{Mark, mark_on};
use super::*;
use crate::code::{Command, Problem, Severity};
use crate::document::field::lines::Rows;
use crate::document::{KeyOutcome, User};

/// How many lines of what a problem says are shown before it scrolls.
const MOST_LINES: usize = 17;

/// How tall a mark beside the scroll bar is at least, and a cursor's always, in pixels.
const LEAST: f32 = 6.0;
const CARET: f32 = 2.0;

const MARKUP: &str = r#"<ruin-code-problem>
<ruin-code-problem-arrow></ruin-code-problem-arrow>
<ruin-code-problem-head><ruin-code-problem-icon aria-hidden="true"><svg viewBox="0 0 16 16"><path/></svg></ruin-code-problem-icon><ruin-code-problem-count></ruin-code-problem-count>
<ruin-code-button role="button" aria-label="Go to Next Problem"><svg viewBox="0 0 16 16"><path d="M8 3v10M4 9l4 4 4-4"/></svg></ruin-code-button>
<ruin-code-button role="button" aria-label="Go to Previous Problem"><svg viewBox="0 0 16 16"><path d="M8 13V3M4 7l4-4 4 4"/></svg></ruin-code-button>
<ruin-code-button role="button" aria-label="Close"><svg viewBox="0 0 16 16"><path d="M3.5 3.5l9 9M12.5 3.5l-9 9"/></svg></ruin-code-button></ruin-code-problem-head>
<ruin-code-problem-body role="alert"><ruin-code-problem-text></ruin-code-problem-text><ruin-code-problem-from></ruin-code-problem-from></ruin-code-problem-body>
</ruin-code-problem>"#;

/// What its buttons do, in the order that they're in.
const BUTTONS: [Command; 3] = [Command::NextProblem, Command::PreviousProblem, Command::CloseProblem];

/// The classes of the box, one for each kind of problem, and what its icon is drawn with.
pub(super) const KINDS: [(&str, &str); 4] = [
    (
        "error",
        "M8 1.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13zM5.5 5.5l5 5M10.5 5.5l-5 5",
    ),
    ("warning", "M8 2L14.5 13.5H1.5zM8 6.5v3.5M8 11.4v0.8"),
    (
        "info",
        "M8 1.5a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13zM8 7v4.2M8 4.6v0.8",
    ),
    ("hint", "M4 8h0.1M8 8h0.1M12 8h0.1"),
];

/// What's under the text, a list for each of these. A hint for what has no use has a mark of its own.
const LINES: [&str; 5] = [
    "ruin-code-error",
    "ruin-code-warning",
    "ruin-code-info",
    "ruin-code-hint",
    "ruin-code-unused",
];

/// What's marked beside the scroll bar. Where there are two in a place, the last is over the others.
const RULED: [&str; 5] = [
    "ruin-code-ruler-found",
    "ruin-code-ruler-info",
    "ruin-code-ruler-warning",
    "ruin-code-ruler-error",
    "ruin-code-ruler-caret",
];

/// The boxes of what's wrong in one editor.
#[derive(Default)]
pub(super) struct Shown {
    lines: [Vec<NodeId>; 5],
    told: Option<ToldBox>,
    /// The text that looks different in the lines that are being shown, and how: see [`FADED`].
    tagged: Vec<(Range<Place>, u8)>,
    ruler: Option<Ruler>,
}

impl Shown {
    /// What [`View::find_tagged`] found.
    pub(super) fn tagged(&self) -> &[(Range<Place>, u8)] {
        &self.tagged
    }
}

/// Text that has no use.
const FADED: u8 = 1;
/// Text that names something that's going away.
const OLD: u8 = 2;
/// A click goes to where it's defined.
const LINK: u8 = 4;

/// The box that says what a problem is.
#[derive(Clone, Copy)]
struct ToldBox {
    root: NodeId,
    arrow: NodeId,
    icon: NodeId,
    count: NodeId,
    buttons: [NodeId; 3],
    text: NodeId,
    from: NodeId,
}

/// The marks beside the scroll bar, and what they were last placed for.
struct Ruler {
    root: NodeId,
    marks: [Vec<NodeId>; 5],
    of: RulerOf,
}

#[derive(Default, PartialEq)]
struct RulerOf {
    version: u64,
    problems: u64,
    rows: usize,
    /// How much of the editor is shown and how much there is, as bits.
    tall: u32,
    all: u32,
    carets: Vec<usize>,
    found: Vec<Range<Place>>,
}

/// A part of the ruler, from its top.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    top: f32,
    bottom: f32,
}

/// Where lines that are `all` pixels tall together are beside what's `tall`: the marks for those between each of `parts`, which
/// are in order. Those that touch are one.
fn bands(parts: impl Iterator<Item = (f32, f32)>, tall: f32, all: f32) -> Vec<Band> {
    let ratio = tall / all.max(tall).max(1.0);
    let mut out: Vec<Band> = Vec::new();
    for (top, bottom) in parts {
        let (mut top, mut bottom) = ((top * ratio).floor(), (bottom * ratio).floor());
        if bottom - top < LEAST {
            let middle = ((top + bottom) / 2.0).floor().max(LEAST / 2.0).min(tall - LEAST / 2.0);
            (top, bottom) = (middle - LEAST / 2.0, middle + LEAST / 2.0);
        }
        join(&mut out, Band { top, bottom });
    }
    out
}

/// The same for the lines of cursors.
fn caret_bands(tops: impl Iterator<Item = f32>, tall: f32, all: f32) -> Vec<Band> {
    let ratio = tall / all.max(tall).max(1.0);
    let half = CARET / 2.0;
    let mut out: Vec<Band> = Vec::new();
    for top in tops {
        let middle = (top * ratio).floor().min(tall - half).max(half);
        let (top, bottom) = (middle - half, middle + half);
        join(&mut out, Band { top, bottom });
    }
    out
}

fn join(out: &mut Vec<Band>, band: Band) {
    match out.last_mut() {
        Some(last) if band.top <= last.bottom + 1.0 => last.bottom = last.bottom.max(band.bottom),
        _ => out.push(band),
    }
}

/// Which of [`LINES`] is under a problem.
fn line_of(problem: &Problem) -> Option<usize> {
    match problem.severity {
        Severity::Error => Some(0),
        Severity::Warning => Some(1),
        Severity::Info => Some(2),
        Severity::Hint if problem.deprecated => None,
        Severity::Hint if problem.unnecessary => Some(4),
        Severity::Hint => Some(3),
    }
}

/// What found a problem, and its code for it.
pub(super) fn source_of(problem: &Problem) -> String {
    match (problem.source.as_str(), problem.code.as_str()) {
        ("", "") => String::new(),
        (source, "") => source.to_owned(),
        (source, code) => format!("{source}({code})"),
    }
}

/// The last line that a range has something of: one that ends where a line begins has nothing of that.
fn last_line(range: &Range<Place>) -> usize {
    let Range { start, end } = range;
    end.line - usize::from(end.at == 0 && end.line > start.line)
}

/// The classes of a piece of text with these flags, after those of its colors.
pub(super) fn tagged_class(class: &str, flags: u8) -> String {
    let mut class = class.to_owned();
    for (flag, name) in [(FADED, " faded"), (OLD, " old"), (LINK, " link")] {
        if flags & flag != 0 {
            class += name;
        }
    }
    class.trim_start().to_owned()
}

/// Splits the pieces of a line where text that has no use, or that's going away, begins and ends.
pub(super) fn split(pieces: Vec<(usize, u16)>, tagged: &[(Range<Place>, u8)], line: usize) -> Vec<(usize, u16, u8)> {
    let len = pieces.last().map_or(0, |last| last.0);
    let here: Vec<(usize, usize, u8)> = (tagged.iter())
        .filter(|(range, _)| range.start.line <= line && line <= range.end.line)
        .map(|(range, flags)| {
            let from = if range.start.line == line { range.start.at } else { 0 };
            let to = if range.end.line == line { range.end.at } else { len };
            (from.min(len), to.min(len), *flags)
        })
        .collect();
    let mut cuts: Vec<usize> = here.iter().flat_map(|&(from, to, _)| [from, to]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut out = Vec::with_capacity(pieces.len() + cuts.len());
    let mut start = 0;
    for (end, look) in pieces {
        let inside = cuts.iter().copied().filter(|&cut| start < cut && cut < end);
        for end in inside.chain([end]).collect::<Vec<_>>() {
            let flags = (here.iter())
                .filter(|&&(from, to, _)| from <= start && end <= to)
                .fold(0, |all, part| all | part.2);
            out.push((end, look, flags));
            start = end;
        }
    }
    out
}

impl View {
    /// Finds which text in the lines from `first` to `last` looks different for what's wrong with it, for [`split`].
    pub(super) fn find_tagged(&mut self, first: usize, last: usize) {
        let all = self.editor.tagged_problems();
        let here = all.filter(|(_, range)| range.start.line <= last && first <= range.end.line);
        self.problems.tagged = here
            .map(|(problem, range)| {
                let flags = if problem.unnecessary { FADED } else { 0 } | if problem.deprecated { OLD } else { 0 };
                (range.clone(), flags)
            })
            .chain(self.link.text.clone().map(|link| (link, LINK)))
            .collect();
    }

    /// Where the lines under each kind of problem go, in the lines in view.
    fn problem_marks(&self, frame: &Frame) -> [Vec<Mark>; 5] {
        let mut out: [Vec<Mark>; 5] = Default::default();
        let (Some(first), Some(last)) = (
            self.rows.iter().map(|r| r.line).min(),
            self.rows.iter().map(|r| r.line).max(),
        ) else {
            return out;
        };
        let here: Vec<(usize, &Range<Place>)> = (self.editor.drawn_problems())
            .filter(|(_, range)| range.start.line <= last && first <= last_line(range))
            .filter_map(|(problem, range)| Some((line_of(problem)?, range)))
            .collect();
        if here.is_empty() {
            return out;
        }
        let gutter = frame.layout.box_of(self.boxes.gutter).map_or(0.0, |b| b.rect.w);
        let letter = rows::letter_width(self.editor.text().line_count(), gutter);
        for row in &self.rows {
            let on = |range: &Range<Place>| range.start.line <= row.line && row.line <= last_line(range);
            if !here.iter().any(|(_, range)| on(range)) {
                continue;
            }
            let Some(text) = Rows::of(frame, row.node) else {
                continue;
            };
            let len = text.shown().len();
            for (kind, out) in out.iter_mut().enumerate() {
                let mut parts: Vec<(usize, usize)> = (here.iter())
                    .filter(|(k, range)| *k == kind && on(range))
                    .map(|(_, range)| {
                        let from = if range.start.line == row.line {
                            range.start.at
                        } else {
                            0
                        };
                        let to = if range.end.line == row.line { range.end.at } else { len };
                        (from.min(len), to.min(len))
                    })
                    .collect();
                parts.sort_unstable();
                // Two of a kind that touch are drawn as one.
                parts.dedup_by(|next, last| {
                    let joins = next.0 <= last.1;
                    if joins {
                        last.1 = last.1.max(next.1);
                    }
                    joins
                });
                let y = row.down(self.height);
                out.extend((parts.into_iter()).map(|(from, to)| problem_mark(&text, row.line, (from, to), y, letter)));
            }
        }
        out
    }
}

/// What's under the letters between two places of a line. One that would hardly be seen is as wide as a letter.
fn problem_mark(text: &Rows<'_>, line: usize, (from, to): (usize, usize), y: f32, letter: f32) -> Mark {
    let pieces = text.pieces(0, from..to);
    let (left, right) = match pieces.as_slice() {
        [] => {
            let (x, ..) = text.caret(from);
            (x, x)
        }
        [[left, right]] => (*left, *right),
        // Text of both directions has several, so it's as wide as they are together.
        _ => {
            let range = Place::new(line, from)..Place::new(line, to);
            if let Some((x, style)) = mark_on(text, line, &range, 0.0) {
                return Mark {
                    x,
                    y,
                    style: Some(style),
                };
            }
            (0.0, 0.0)
        }
    };
    let (mut x, mut wide) = (left, right - left);
    if wide < letter / 2.0 {
        let middle = (left + wide / 2.0).round();
        x = (middle - letter / 2.0).round().max(0.0);
        wide = letter;
    }
    let style = Some(format!("width: {wide}px"));
    Mark { x, y, style }
}

impl Document {
    /// Puts the lines under what's wrong where the live frame has the text. Says whether that changed anything.
    pub(super) fn sync_problem_lines(&mut self, view: &mut View) -> bool {
        let Some((frame, _)) = &self.current else { return false };
        let marks = view.problem_marks(frame);
        let mut changed = false;
        for ((boxes, tag), marks) in view.problems.lines.iter_mut().zip(LINES).zip(&marks) {
            changed |= self.place_code_marks(boxes, view.boxes.under, tag, marks);
        }
        changed | self.place_problem_arrow(view)
    }

    /// Shows the box that says what a problem is, under its line. Says whether that changed anything.
    pub(super) fn sync_problem_box(&mut self, view: &mut View) -> bool {
        let Some(told) = view.editor.told() else {
            let shown = view.problems.told.as_ref().map(|shown| shown.root);
            return shown.is_some_and(|root| self.set_class(root, "on", false).changed());
        };
        let Some((wide, _)) = self.code_view(view) else {
            // Where it goes is for the next pass, once there's a layout.
            return false;
        };
        let Some(shown) = view.problems.told.or_else(|| self.make_problem_box(view.boxes.space)) else {
            return false;
        };
        view.problems.told = Some(shown);
        let problem = &told.problem;
        let lines = problem.message.lines().count().clamp(1, MOST_LINES);
        // DEBT(until lines can be moved apart, for the diff view): it lies over the lines under it. VS Code makes room for it.
        let style = format!(
            "top: {}px; width: {}px; height: calc({} * 1lh)",
            (view.editor.row(told.place.line) + 1) as f32 * view.height,
            (wide - view.minimap.takes()).max(0.0),
            lines + 3,
        );
        let x = self.media.scroll_offset(view.boxes.scroll).0;
        let mut changed = self.set_attr(shown.root, "style", Some(&style)).changed();
        changed |= self.set_translate(shown.root, Some((x, 0.0))).changed();
        let (_, icon) = KINDS[problem.severity as usize];
        for (kind, (class, _)) in KINDS.iter().enumerate() {
            changed |= self
                .set_class(shown.root, class, kind == problem.severity as usize)
                .changed();
        }
        changed |= self.set_class(shown.root, "on", true).changed();
        changed |= self.set_class(shown.root, "gone", told.gone).changed();
        changed |= self.set_attr(shown.icon, "d", Some(icon)).changed();
        let many = if told.count == 1 { "problem" } else { "problems" };
        let count = format!("{} of {} {many}", told.nth, told.count);
        changed |= self.set_text(shown.count, &count).changed();
        changed |= self.set_text(shown.text, problem.message.trim_end()).changed();
        changed | self.set_text(shown.from, &source_of(problem)).changed()
    }

    fn make_problem_box(&mut self, space: NodeId) -> Option<ToldBox> {
        let root = self.insert_own(space, MARKUP)?;
        let buttons: Vec<NodeId> = (self.tree.descendants(root))
            .filter(|&n| self.tag_name(n) == Some("ruin-code-button"))
            .collect();
        Some(ToldBox {
            root,
            arrow: self.part(root, "ruin-code-problem-arrow")?,
            icon: self.part(root, "path")?,
            count: self.part(root, "ruin-code-problem-count")?,
            buttons: buttons.try_into().ok()?,
            text: self.part(root, "ruin-code-problem-text")?,
            from: self.part(root, "ruin-code-problem-from")?,
        })
    }

    /// Has the box's arrow point at the problem.
    fn place_problem_arrow(&mut self, view: &View) -> bool {
        let (Some(told), Some(shown)) = (view.editor.told(), view.problems.told) else {
            return false;
        };
        let Some((frame, _)) = &self.current else { return false };
        let Some(row) = view.rows.iter().find(|row| row.line == told.place.line) else {
            return false;
        };
        let Some(text) = Rows::of(frame, row.node) else {
            return false;
        };
        let (x, ..) = text.caret(told.place.at.min(text.shown().len()));
        let gutter = frame.layout.box_of(view.boxes.gutter).map_or(0.0, |b| b.rect.w);
        let x = gutter + x - self.media.scroll_offset(view.boxes.scroll).0;
        self.set_translate(shown.arrow, Some((x, 0.0))).changed()
    }

    /// How far down the box ends that says what the problem at an editor's main cursor is, while it's shown.
    pub(super) fn problem_box_end(&self, view: &View) -> Option<f32> {
        let told = view.editor.told()?;
        let (frame, _) = self.current.as_ref()?;
        let tall = frame.layout.box_of(view.problems.told?.root)?.rect.h;
        Some((view.editor.row(told.place.line) + 1) as f32 * view.height + tall)
    }

    /// Marks where in the whole text what's wrong is, what was found and the cursors, beside the scroll bar. Says whether that
    /// changed anything.
    pub(super) fn sync_code_ruler(&mut self, view: &mut View) -> bool {
        let Some(((_, tall), range)) = self.code_view(view).zip(self.scroll_range(view.boxes.scroll)) else {
            return false;
        };
        let mut carets: Vec<usize> = (view.editor.selections().iter())
            .map(|s| view.editor.row(s.caret.line))
            .collect();
        carets.sort_unstable();
        carets.dedup();
        let (version, rows) = (view.editor.version(), view.editor.rows());
        let found = if view.editor.is_finding() {
            view.editor.matches().to_vec()
        } else {
            Vec::new()
        };
        let all = tall + range.1;
        let of = RulerOf {
            version,
            problems: view.editor.problems_version(),
            rows,
            tall: tall.to_bits(),
            all: all.to_bits(),
            carets,
            found,
        };
        if view.problems.ruler.as_ref().is_some_and(|ruler| ruler.of == of) {
            return false;
        }
        profiling::scope!("ruin code ruler");
        let mut ruler = view.problems.ruler.take().unwrap_or_else(|| {
            let root = self.append_element(view.node, "ruin-code-ruler");
            self.set_attr(root, "aria-hidden", Some("true"));
            Ruler {
                root,
                marks: Default::default(),
                of: RulerOf::default(),
            }
        });
        let bands = view.ruled(&of, tall, all);
        let mut changed = false;
        for ((boxes, tag), bands) in ruler.marks.iter_mut().zip(RULED).zip(bands) {
            let marks: Vec<Mark> = (bands.iter())
                .map(|band| Mark {
                    x: 0.0,
                    y: band.top,
                    style: Some(format!("height: {}px", band.bottom - band.top)),
                })
                .collect();
            changed |= self.place_code_marks(boxes, ruler.root, tag, &marks);
        }
        ruler.of = of;
        view.problems.ruler = Some(ruler);
        changed
    }

    /// Which code editor `node` is in the problem's box of.
    fn problem_box_of(&self, node: NodeId) -> Option<(usize, &ToldBox)> {
        let of = |(i, v): (usize, &'_ View)| Some((i, v.problems.told?.root));
        let mut all = self.code.list.iter().enumerate().filter_map(of);
        let (i, _) = all.find(|&(_, root)| self.tree.is_inside(node, root))?;
        Some((i, self.code.list[i].problems.told.as_ref()?))
    }

    pub(super) fn is_in_problem_box(&self, node: NodeId) -> bool {
        self.problem_box_of(node).is_some()
    }

    /// The box that says what a problem is in code editor `node`, while it's shown.
    pub(in crate::document) fn open_problem_box(&self, node: NodeId) -> Option<NodeId> {
        let view = self.code_view_of(node)?;
        view.editor.told()?;
        view.problems.told.map(|shown| shown.root)
    }

    /// What has the focus when `hit` is pressed in a problem's box: the text that it's for.
    pub(in crate::document) fn problem_box_focus(&self, hit: NodeId) -> Option<NodeId> {
        self.problem_box_of(hit).map(|(i, _)| self.code.list[i].node)
    }

    /// Presses `node` when it's a button of a problem's box.
    pub(in crate::document) fn press_problem_button(&mut self, user: User, node: NodeId) -> Option<KeyOutcome> {
        let (i, shown) = self.problem_box_of(node)?;
        let button = shown.buttons.iter().position(|&b| b == node)?;
        Some(self.run_in_code(user, i, BUTTONS[button]))
    }
}

impl View {
    /// What's in the ruler, for each of [`RULED`].
    fn ruled(&self, of: &RulerOf, tall: f32, all: f32) -> [Vec<Band>; 5] {
        let editor = &self.editor;
        let part = |range: &Range<Place>| {
            let bottom = editor.row(range.end.line) + 1;
            (
                editor.row(range.start.line) as f32 * self.height,
                bottom as f32 * self.height,
            )
        };
        let wrong = |severity| {
            let those = editor.drawn_problems().filter(move |(p, _)| p.severity == severity);
            bands(those.map(|(_, range)| part(range)), tall, all)
        };
        [
            bands(of.found.iter().map(part), tall, all),
            wrong(Severity::Info),
            wrong(Severity::Warning),
            wrong(Severity::Error),
            caret_bands(of.carets.iter().map(|&row| row as f32 * self.height), tall, all),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_ones_are_seen_and_those_that_touch_are_one() {
        let band = |top, bottom| Band { top, bottom };
        // A hundred lines beside what ten of them fit in.
        let line = |n: f32| (n * 20.0, (n + 1.0) * 20.0);
        let all = [line(0.0), line(20.0), line(22.0), line(23.0), line(99.0)];
        assert_eq!(
            bands(all.into_iter(), 200.0, 2000.0),
            [band(0.0, 6.0), band(38.0, 50.0), band(194.0, 200.0)]
        );
        // With room for all of them, each is as tall as its line.
        assert_eq!(bands([line(2.0)].into_iter(), 200.0, 100.0), [band(40.0, 60.0)]);
        let carets = [0.0, 20.0, 1980.0];
        assert_eq!(
            caret_bands(carets.into_iter(), 200.0, 2000.0),
            [band(0.0, 3.0), band(197.0, 199.0)]
        );
    }

    #[test]
    fn a_line_is_split_where_its_text_looks_different() {
        let at = Place::new;
        let tagged = [(at(0, 5)..at(1, 4), FADED), (at(1, 2)..at(1, 8), OLD)];
        assert_eq!(
            split(vec![(3, 1), (10, 2)], &tagged, 1),
            [
                (2, 1, FADED),
                (3, 1, FADED | OLD),
                (4, 2, FADED | OLD),
                (8, 2, OLD),
                (10, 2, 0)
            ]
        );
        assert_eq!(
            split(vec![(3, 1), (10, 2)], &tagged, 0),
            [(3, 1, 0), (5, 2, 0), (10, 2, FADED)]
        );
        assert_eq!(split(vec![(3, 1)], &tagged, 2), [(3, 1, 0)]);
        assert_eq!(tagged_class("", OLD), "old");
    }
}
