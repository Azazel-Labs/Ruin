//! What's wrong with the text, as an app or a compiler says it: where each problem is drawn, and going from one to the
//! next. Ported from VS Code's `markerDecorationsService.ts` and `markerNavigationService.ts` (see this folder's LICENSE).

use std::ops::Range;

use ruin_css::Change;

use super::Editor;
use super::cursor::Cursor;
use super::text::{Edit, Place, Selection, Side, follow};

/// How many problems an editor has at most, as in VS Code.
const MOST: usize = 5000;

/// How bad a [`Problem`] is, the worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Info,
    /// Three dots where it begins. Going from one problem to the next leaves it out.
    Hint,
}

/// Something that's wrong with a part of the text, or could be better.
///
/// ```
/// use ruin::code::{Editor, Place, Problem, Severity};
///
/// let mut editor = Editor::new("let count = 1;");
/// let name = Place::new(0, 4)..Place::new(0, 9);
/// editor.set_problems([Problem::new(name, Severity::Warning, "`count` is never used").from("rustc", "unused_variables")]);
/// editor.type_text("    ");
/// assert_eq!(editor.problems()[0].range.start, Place::new(0, 8));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Problem {
    /// Where it is. It goes with the text until there are other problems.
    pub range: Range<Place>,
    pub severity: Severity,
    /// What's wrong, as plain text, which can have several lines.
    pub message: String,
    /// What found it, such as `rustc`.
    pub source: String,
    /// What that calls it, such as `E0308`.
    pub code: String,
    /// The text has no use, so it's faded.
    pub unnecessary: bool,
    /// What the text names is going away, so it's crossed out.
    pub deprecated: bool,
}

impl Problem {
    pub fn new(range: Range<Place>, severity: Severity, message: impl Into<String>) -> Problem {
        Problem {
            range,
            severity,
            message: message.into(),
            source: String::new(),
            code: String::new(),
            unnecessary: false,
            deprecated: false,
        }
    }

    /// With what found it, and what that calls it.
    pub fn from(self, source: impl Into<String>, code: impl Into<String>) -> Problem {
        Problem {
            source: source.into(),
            code: code.into(),
            ..self
        }
    }
}

/// The problem that's shown in a box under its line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Told {
    pub(crate) problem: Problem,
    /// Which it is of those that are gone through, from 1, and how many there are.
    pub(crate) nth: usize,
    pub(crate) count: usize,
    /// The box is under this line.
    pub(crate) place: Place,
    /// It isn't there any more.
    pub(crate) gone: bool,
}

/// What an editor keeps for its problems.
#[derive(Default)]
pub(super) struct Problems {
    /// In the text's order.
    all: Vec<Problem>,
    /// Where each is drawn, which is more than an empty range.
    drawn: Vec<Range<Place>>,
    /// Those that are unnecessary or deprecated.
    tagged: Vec<usize>,
    /// Those that are gone through, the worst first.
    order: Vec<usize>,
    /// Which of `order` was gone to last, while the cursor is in it.
    at: Option<usize>,
    told: Option<Told>,
    /// Goes up when there are others.
    version: u64,
}

impl Problems {
    /// Nothing is known about another text.
    pub(super) fn start_over(&mut self) {
        *self = Problems {
            version: self.version + 1,
            ..Problems::default()
        };
    }

    /// Follows them through edits: one doesn't grow with what's typed right beside it.
    pub(super) fn edited(&mut self, edits: &[Edit], back: &[Edit]) {
        let mut places = Vec::with_capacity(self.all.len() * 4);
        let ranges = self.all.iter_mut().map(|p| &mut p.range).chain(&mut self.drawn);
        for range in ranges {
            places.push((&mut range.start, Side::After));
            places.push((&mut range.end, Side::Before));
        }
        if let Some(told) = &mut self.told {
            places.push((&mut told.place, Side::Before));
        }
        if places.is_empty() {
            return;
        }
        follow(&mut places, edits, back);
        for range in self.all.iter_mut().map(|p| &mut p.range).chain(&mut self.drawn) {
            range.end = range.end.max(range.start);
        }
    }

    /// The first of those that are gone through with a place in it.
    fn find(&self, place: Place) -> Option<usize> {
        self.order.iter().position(|&i| holds(&self.all[i].range, place))
    }

    fn tell(&mut self, at: usize, place: Place) {
        self.told = Some(Told {
            problem: self.all[self.order[at]].clone(),
            nth: at + 1,
            count: self.order.len(),
            place,
            gone: false,
        });
    }
}

pub(super) fn holds(range: &Range<Place>, place: Place) -> bool {
    range.start <= place && place <= range.end
}

impl Editor {
    /// What's wrong with the text, in its order.
    pub fn problems(&self) -> &[Problem] {
        &self.problems.all
    }

    /// Says what's wrong with the text, in place of what was said before. Their places are in the text as it is now.
    pub fn set_problems(&mut self, problems: impl IntoIterator<Item = Problem>) -> Change {
        let mut all: Vec<(Problem, Range<Place>)> = problems
            .into_iter()
            .map(|problem| {
                let drawn = self.drawn(&problem);
                let start = self.text.nearest(problem.range.start);
                let end = self.text.nearest(problem.range.end).max(start);
                let range = start..end;
                (Problem { range, ..problem }, drawn)
            })
            .collect();
        all.sort_by_key(|(p, _)| (p.range.start, p.range.end, p.severity));
        all.truncate(MOST);
        let (all, drawn): (Vec<_>, Vec<_>) = all.into_iter().unzip();
        let known = &mut self.problems;
        if known.all == all && known.drawn == drawn {
            return Change::Unchanged;
        }
        (known.all, known.drawn) = (all, drawn);
        known.tagged = (0..known.all.len())
            .filter(|&i| known.all[i].unnecessary || known.all[i].deprecated)
            .collect();
        known.order = (0..known.all.len())
            .filter(|&i| known.all[i].severity != Severity::Hint)
            .collect();
        known.order.sort_by_key(|&i| known.all[i].severity);
        known.at = None;
        known.version += 1;
        // The one that's read is what's there now.
        if let Some(mut told) = known.told.take() {
            match known.find(told.place) {
                Some(at) => known.tell(at, told.place),
                None => {
                    told.gone = true;
                    known.told = Some(told);
                }
            }
        }
        Change::Changed
    }

    /// Where a problem is drawn: an empty one is at the word it touches.
    fn drawn(&self, problem: &Problem) -> Range<Place> {
        let Range { start, mut end } = problem.range.clone();
        if problem.severity == Severity::Hint && !problem.unnecessary && !problem.deprecated {
            // Room for the dots, and never more.
            end = Place::new(start.line, start.at.saturating_add(2));
        }
        let whole = start.at == 0 && end.at == usize::MAX && start.line == end.line;
        let start = self.text.nearest(start);
        let range = start..self.text.nearest(end).max(start);
        let line = self.text.line(start.line);
        if range.is_empty() {
            let last = line.trim_end().len();
            let past = start.at >= if last == 0 { line.len() } else { last };
            return if past {
                range
            } else {
                self.word_at(start).unwrap_or(range)
            };
        }
        let first = line.len() - line.trim_start().len();
        if whole && first < range.end.at {
            return Place::new(start.line, first)..range.end;
        }
        range
    }

    /// The problems and where each is drawn, in the order that those begin.
    pub(crate) fn drawn_problems(&self) -> impl Iterator<Item = (&Problem, &Range<Place>)> {
        self.problems.all.iter().zip(&self.problems.drawn)
    }

    /// Those whose text looks different itself, as it has no use or what it names is going away.
    pub(crate) fn tagged_problems(&self) -> impl Iterator<Item = (&Problem, &Range<Place>)> {
        let Problems { all, drawn, tagged, .. } = &self.problems;
        tagged.iter().map(|&i| (&all[i], &drawn[i]))
    }

    /// Goes up when there are other problems. An edit moves them, so what's drawn goes by [`version`](Self::version) too.
    pub(crate) fn problems_version(&self) -> u64 {
        self.problems.version
    }

    /// The problem that's shown in a box under its line.
    pub(crate) fn told(&self) -> Option<&Told> {
        self.problems.told.as_ref()
    }

    pub(super) fn close_problem(&mut self) {
        self.problems.told = None;
        self.problems.at = None;
    }

    /// Shows what the problem says that's drawn from `start`, as [`Self::go_to_problem`] does, and the cursors stay.
    pub(crate) fn show_problem(&mut self, problem: &Problem) {
        let known = &mut self.problems;
        if let Some(at) = known.order.iter().position(|&i| known.all[i] == *problem) {
            known.at = Some(at);
            known.tell(at, problem.range.start);
        }
    }

    /// Goes to the next problem or the one before, the worst first, and shows what it says.
    pub(super) fn go_to_problem(&mut self, back: bool) {
        let (caret, count) = (self.cursors[0].caret, self.problems.order.len());
        if count == 0 {
            return;
        }
        let at = match self.problems.at {
            Some(at) if back => (at + count - 1) % count,
            Some(at) => (at + 1) % count,
            None => self.first_problem(caret, back),
        };
        let range = &self.problems.all[self.problems.order[at]].range;
        let to = if holds(range, caret) { caret } else { range.start };
        self.move_cursors(vec![Cursor::new(Selection::at(to))]);
        // It may have been out of sight, and the cursor is where it can be.
        self.problems.at = Some(at);
        self.problems.tell(at, self.cursors[0].caret);
    }

    /// The first to go to from a place: the one that's there, or the next one after it.
    fn first_problem(&self, from: Place, back: bool) -> usize {
        let Problems { all, order, .. } = &self.problems;
        for (at, &i) in order.iter().enumerate() {
            let mut range = all[i].range.clone();
            if range.is_empty() {
                range = self.word_at(range.start).unwrap_or(range);
            }
            if holds(&range, from) {
                return at;
            }
            if from <= range.start {
                return if back {
                    at.checked_sub(1).unwrap_or(order.len() - 1)
                } else {
                    at
                };
            }
        }
        if back { order.len() - 1 } else { 0 }
    }

    /// Forgets which problem was gone to last once the cursor is out of it.
    pub(super) fn check_problem(&mut self) {
        let Problems { all, order, at, .. } = &mut self.problems;
        let caret = self.cursors[0].caret;
        if at.is_some_and(|at| !holds(&all[order[at]].range, caret)) {
            *at = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Command;
    use super::*;

    fn at(line: usize, at: usize) -> Place {
        Place::new(line, at)
    }

    fn problem(line: usize, from: usize, to: usize, severity: Severity) -> Problem {
        Problem::new(at(line, from)..at(line, to), severity, format!("{line}:{from}"))
    }

    fn drawn(text: &str, problem: Problem) -> (usize, usize) {
        let mut editor = Editor::new(text);
        editor.set_problems([problem]);
        let range = editor.drawn_problems().next().unwrap().1.clone();
        (range.start.at, range.end.at)
    }

    #[test]
    fn an_empty_one_is_drawn_at_its_word() {
        use Severity::{Error, Hint};
        assert_eq!(drawn("one two  ", problem(0, 5, 5, Error)), (4, 7));
        assert_eq!(
            drawn("one two  ", problem(0, 7, 7, Error)),
            (7, 7),
            "after the last letter"
        );
        assert_eq!(drawn("", problem(0, 0, 0, Error)), (0, 0));
        assert_eq!(drawn("  one", problem(0, 0, usize::MAX, Error)), (2, 5), "a whole line");
        assert_eq!(drawn("one two", problem(0, 0, 7, Hint)), (0, 2), "a hint");
        let unused = Problem {
            unnecessary: true,
            ..problem(0, 0, 7, Hint)
        };
        assert_eq!(drawn("one two", unused), (0, 7));
        assert_eq!(drawn("one", problem(9, 0, 3, Error)), (3, 3), "past the end");
    }

    #[test]
    fn they_go_with_the_text_and_come_back_with_undo() {
        let mut editor = Editor::new("one two");
        editor.set_problems([problem(0, 4, 7, Severity::Error)]);
        editor.set_selections([Selection::at(at(0, 4))]);
        editor.type_text("x");
        assert_eq!(editor.problems()[0].range, at(0, 5)..at(0, 8));
        editor.set_selections([Selection::at(at(0, 8))]);
        editor.type_text("y");
        assert_eq!(editor.problems()[0].range, at(0, 5)..at(0, 8), "it doesn't grow");
        editor.run(Command::Undo);
        editor.run(Command::Undo);
        assert_eq!(editor.problems()[0].range, at(0, 4)..at(0, 7));
        editor.set_text("another");
        assert!(editor.problems().is_empty());
    }

    #[test]
    fn going_through_them_begins_at_the_cursor_and_with_the_worst() {
        use Severity::{Error, Hint, Info, Warning};
        let mut editor = Editor::new("aa bb\ncc dd\nee ff");
        editor.set_problems([
            problem(0, 0, 2, Warning),
            problem(0, 3, 5, Error),
            problem(1, 0, 2, Hint),
            problem(2, 3, 5, Error),
            problem(2, 0, 2, Info),
        ]);
        let mut go = |command| {
            editor.run(command);
            let told = editor.told().map(|t| (t.problem.message.clone(), t.nth, t.count));
            (editor.selections()[0].caret, told.unwrap())
        };
        let (next, back) = (Command::NextProblem, Command::PreviousProblem);
        assert_eq!(go(next), (at(0, 3), ("0:3".into(), 1, 4)));
        assert_eq!(go(next), (at(2, 3), ("2:3".into(), 2, 4)));
        assert_eq!(go(next), (at(0, 0), ("0:0".into(), 3, 4)));
        assert_eq!(go(next), (at(2, 0), ("2:0".into(), 4, 4)));
        assert_eq!(go(next), (at(0, 3), ("0:3".into(), 1, 4)), "around");
        assert_eq!(go(back), (at(2, 0), ("2:0".into(), 4, 4)));
        editor.set_selections([Selection::at(at(1, 1))]);
        editor.run(back);
        assert_eq!(editor.selections()[0].caret, at(0, 3), "from where the cursor is");
        editor.run(Command::CloseProblem);
        assert_eq!(editor.told(), None);
    }

    #[test]
    fn the_one_thats_read_is_what_is_there_now() {
        let mut editor = Editor::new("aa bb");
        editor.set_problems([problem(0, 3, 5, Severity::Error)]);
        editor.run(Command::NextProblem);
        let now = Problem::new(at(0, 3)..at(0, 4), Severity::Warning, "other");
        editor.set_problems([now]);
        assert!(editor.told().is_some_and(|t| t.problem.message == "other" && !t.gone));
        editor.set_problems([]);
        assert!(editor.told().is_some_and(|t| t.gone));
    }
}
