//! One operation of the editor: what each cursor does to the text, done for all of them at once, and how it's undone.

use std::ops::Range;

use super::Editor;
use super::change::Change;
use super::cursor::{Cursor, join};
use super::motion::first_text;
use super::text::{Edit, Place, Selection, Side, follow};

/// As many cursors as there can be, as in VS Code.
const MOST_CURSORS: usize = 10_000;

/// What an operation did, which says whether the next one is undone with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Doing {
    #[default]
    Other,
    Typing,
    /// Typed a space, and the one before it wasn't.
    FirstSpace,
    NextSpace,
    DeletingLeft,
    DeletingRight,
}

impl Doing {
    fn is_typing(self) -> bool {
        matches!(self, Doing::Typing | Doing::FirstSpace | Doing::NextSpace)
    }

    /// Whether what's typed next is undone by itself.
    pub(super) fn ends_before(self, next: Doing) -> bool {
        let kind = |doing| {
            if doing == Doing::NextSpace {
                Doing::FirstSpace
            } else {
                doing
            }
        };
        match self {
            _ if self.is_typing() && !next.is_typing() => true,
            // One space is undone with the word after it.
            Doing::FirstSpace => false,
            _ => kind(self) != kind(next),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Doing::Other => "Edit",
            Doing::DeletingLeft | Doing::DeletingRight => "Delete",
            Doing::Typing | Doing::FirstSpace | Doing::NextSpace => "Typing",
        }
    }
}

/// What's there once the edits are made, for a cursor to go by.
pub(super) struct Landed {
    /// Where the texts of its own edits are, in the order it gave them.
    pub(super) made: Vec<Range<Place>>,
    /// The selection it asked to keep, moved with the text.
    pub(super) kept: Selection,
}

type Land = Box<dyn FnOnce(&Landed) -> Selection>;

/// What one cursor does.
pub(super) struct Deed {
    edits: Vec<Edit>,
    /// A selection that's moved with the text and, when it's empty, the side of what's put in there that it goes to.
    keep: Option<(Selection, Option<Side>)>,
    /// It puts in only indentation, which goes again when nothing is typed after it.
    indents: bool,
    /// How long the last of its text is that closes something by itself, after what opens it and how long that is.
    closes: Option<(usize, usize)>,
    /// The cursor goes to the selection it keeps though nothing changes.
    goes: bool,
    land: Land,
}

impl Deed {
    pub(super) fn new(edits: Vec<Edit>, land: impl FnOnce(&Landed) -> Selection + 'static) -> Deed {
        Deed {
            edits,
            keep: None,
            indents: false,
            closes: None,
            goes: false,
            land: Box::new(land),
        }
    }

    /// Puts text in, and the cursor at its end.
    pub(super) fn replace(range: Range<Place>, text: impl Into<String>) -> Deed {
        Deed::new(vec![Edit::new(range, text)], |landed| Selection::at(landed.made[0].end))
    }

    /// Puts text in, and the cursor as many bytes before its end, on its last line.
    pub(super) fn replace_and_back(range: Range<Place>, text: impl Into<String>, back: usize) -> Deed {
        Deed::new(vec![Edit::new(range, text)], move |landed| {
            let end = landed.made[0].end;
            Selection::at(Place::new(end.line, end.at - back))
        })
    }

    /// Changes nothing. What's selected goes along with what the other cursors change.
    pub(super) fn nothing(selection: Selection) -> Deed {
        Deed::around(selection, Vec::new())
    }

    /// Changes nothing, and puts the cursor somewhere.
    pub(super) fn go(to: Selection) -> Deed {
        Deed {
            goes: true,
            ..Deed::nothing(to)
        }
    }

    /// Makes edits that what's selected goes along with.
    pub(super) fn around(selection: Selection, edits: Vec<Edit>) -> Deed {
        Deed::new(edits, |landed| landed.kept).keep(selection, None)
    }

    pub(super) fn keep(self, selection: Selection, side: Option<Side>) -> Deed {
        Deed {
            keep: Some((selection, side)),
            ..self
        }
    }

    pub(super) fn indents(self, indents: bool) -> Deed {
        Deed { indents, ..self }
    }

    pub(super) fn is_over_lines(&self) -> bool {
        self.edits
            .iter()
            .any(|edit| edit.range.start.line != edit.range.end.line)
    }

    pub(super) fn closes(self, open: usize, close: usize) -> Deed {
        Deed {
            closes: Some((open, close)),
            ..self
        }
    }
}

/// A closing bracket or quote that the editor put in itself, for every cursor of one operation: typing it goes over it.
pub(super) struct Closed {
    /// From the opening one to its end.
    pub(super) around: Vec<Range<Place>>,
    pub(super) closers: Vec<Range<Place>>,
}

/// Edits that are undone together, and where the cursors were and went.
pub(super) struct Step {
    change: Change,
    before: Vec<Selection>,
    after: Vec<Selection>,
    /// The editor's `state` before it and after.
    states: [u64; 2],
}

/// Where undoing stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stops {
    No,
    Before,
    After,
    Both,
}

impl Stops {
    pub(super) fn before_if(before: bool) -> Stops {
        if before { Stops::Before } else { Stops::No }
    }

    fn is_before(self) -> bool {
        matches!(self, Stops::Before | Stops::Both)
    }

    fn is_after(self) -> bool {
        matches!(self, Stops::After | Stops::Both)
    }
}

/// An edit and whose it is, or nobody's.
struct Owned {
    edit: Edit,
    by: Option<usize>,
    /// Which of its owner's.
    nth: usize,
    indents: bool,
}

/// A selection that goes with the text, and which side of what's put in at its ends they go to.
struct Kept {
    selection: Selection,
    start: Side,
    end: Side,
}

/// Where the cursors go when the text is changed as a whole.
pub(super) enum After {
    /// With their text. What's put in at a selection's edge is selected with it.
    Grown,
    /// With their text, and after what's put in where they are.
    Pushed,
    At(Vec<Selection>),
}

impl Kept {
    /// One that what's put in at its edges isn't in. An empty one goes to `side`.
    fn new(selection: Selection, side: Side) -> Kept {
        let (start, end) = if selection.is_empty() {
            (side, side)
        } else {
            (Side::After, Side::Before)
        };
        Kept { selection, start, end }
    }

    /// One that goes to the end of what's put in at its edges.
    fn pushed(selection: Selection) -> Kept {
        Kept {
            selection,
            start: Side::After,
            end: Side::After,
        }
    }

    fn growing(selection: Selection) -> Kept {
        let start = if selection.is_empty() {
            Side::After
        } else {
            Side::Before
        };
        Kept {
            selection,
            start,
            end: Side::After,
        }
    }

    fn places(&mut self) -> [(&mut Place, Side); 2] {
        let back = self.selection.caret < self.selection.anchor;
        let Selection { anchor, caret } = &mut self.selection;
        let (start, end) = if back { (caret, anchor) } else { (anchor, caret) };
        [(start, self.start), (end, self.end)]
    }
}

impl Editor {
    /// What's done from here on is undone by itself.
    pub(super) fn stop(&mut self) {
        self.apart = true;
    }

    /// What every cursor does, by its selection.
    pub(super) fn each(&mut self, deed: impl FnMut(&mut Editor, Selection) -> Deed) -> Vec<Deed> {
        self.each_of(self.selections(), deed)
    }

    /// What every cursor does, from the text's start to its end, which is the cursors' order from then on.
    pub(super) fn each_in_order(&mut self, deed: impl FnMut(&mut Editor, Selection) -> Deed) -> Vec<Deed> {
        self.each_of(self.in_order(), deed)
    }

    fn each_of(
        &mut self,
        selections: Vec<Selection>,
        mut deed: impl FnMut(&mut Editor, Selection) -> Deed,
    ) -> Vec<Deed> {
        let keeping = |selection| {
            let mut deed = deed(self, selection);
            deed.keep.get_or_insert((selection, None));
            deed
        };
        selections.into_iter().map(keeping).collect()
    }

    /// What the cursors have selected, from the text's start to its end.
    pub(super) fn in_order(&self) -> Vec<Selection> {
        let mut selections = self.selections();
        selections.sort_by_key(|s| (s.start(), s.end()));
        selections
    }

    /// Which of the cursors, from the text's start to its end, are on a line that an earlier one does something to already.
    pub(super) fn repeated(&self) -> Vec<bool> {
        let mut all: Vec<(Selection, usize)> = self.selections().into_iter().zip(0..).collect();
        all.sort_by_key(|(s, _)| (s.start(), s.end()));
        let mut repeated = vec![false; all.len()];
        let mut before = 0;
        for i in 1..all.len() {
            if all[before].0.end().line != all[i].0.start().line {
                continue;
            }
            // The cursor that was there first does it.
            if all[before].1 < all[i].1 {
                repeated[i] = true;
            } else {
                repeated[before] = true;
                before = i;
            }
        }
        repeated
    }

    /// Does what each cursor has to do, which are the cursors from then on, and says whether that was anything. When two cursors'
    /// edits are over each other, the one added later goes.
    pub(super) fn perform(&mut self, deeds: Vec<Deed>, doing: Doing, stops: Stops) -> bool {
        if stops.is_before() {
            self.stop();
        }
        let done = self.perform_deeds(deeds, doing);
        if stops.is_after() {
            self.stop();
        }
        done
    }

    fn perform_deeds(&mut self, deeds: Vec<Deed>, doing: Doing) -> bool {
        let before = self.selections();
        let mut edits: Vec<Owned> = Vec::new();
        let mut lands: Vec<Option<Land>> = Vec::with_capacity(deeds.len());
        let mut counts = vec![0; deeds.len()];
        let mut closes = Vec::new();
        let mut goes = false;
        let mut stay = before.clone();
        let mut kept: Vec<Kept> = Vec::with_capacity(deeds.len());
        for (i, deed) in deeds.into_iter().enumerate() {
            counts[i] = deed.edits.len();
            closes.extend(deed.closes.map(|closes| (i, closes)));
            let (selection, side) = deed.keep.unwrap_or((before[i], None));
            if deed.goes {
                goes = true;
                stay[i] = selection;
            }
            let at_end = selection.caret.at == self.text.line(selection.caret.line).len();
            kept.push(Kept::new(
                selection,
                side.unwrap_or(if at_end { Side::Before } else { Side::After }),
            ));
            let some = deed.edits.iter().any(|e| !e.range.is_empty() || !e.text.is_empty());
            lands.push(some.then_some(deed.land));
            edits.extend(deed.edits.into_iter().enumerate().map(|(nth, edit)| Owned {
                edit,
                by: Some(i),
                nth,
                indents: deed.indents,
            }));
        }
        // An edit that changes nothing isn't made, and its place is where it would have been.
        let is_nothing = |o: &mut Owned| o.edit.range.is_empty() && o.edit.text.is_empty();
        let mut nothing: Vec<Owned> = edits.extract_if(.., is_nothing).collect();
        if edits.is_empty() {
            if goes {
                self.put_cursors(stay.into_iter().map(Cursor::new).collect());
            }
            return goes;
        }
        // Stable, as edits at one place go in in the order they were given.
        edits.sort_by_key(|o| (o.edit.range.end, o.edit.range.start));
        let Some(gone) = drop_losers(&mut edits, lands.len()) else {
            return false;
        };
        // One past the text's end was only there to be over others.
        let end = self.text.end();
        edits
            .iter_mut()
            .for_each(|o| o.edit.range.end = o.edit.range.end.min(end));
        nothing.extend(edits.extract_if(.., is_nothing));
        if edits.is_empty() {
            let left = before
                .into_iter()
                .zip(gone)
                .filter_map(|(s, gone)| (!gone).then_some(Cursor::new(s)));
            self.put_cursors(left.collect());
            return false;
        }

        let mut places: Vec<Vec<Range<Place>>> = counts
            .iter()
            .map(|&n| vec![Place::default()..Place::default(); n])
            .collect();
        for Owned { edit, by, nth, .. } in nothing {
            places[by.expect("a cursor gave it")][nth] = edit.range;
        }
        let was = self.state;
        let change = self.make(edits, &mut kept, &mut places);
        let closed = closes.iter().filter(|(i, _)| !gone[*i]).map(|&(i, (open, close))| {
            let end = places[i].last().expect("it has an edit").end;
            let back = |by: usize| Place::new(end.line, end.at - by)..end;
            (back(open + close), back(close))
        });
        let (around, closers): (Vec<_>, Vec<_>) = closed.unzip();
        if !around.is_empty() {
            self.closed.push(Closed { around, closers });
        }
        let mut after = Vec::with_capacity(lands.len());
        for (i, (land, (made, kept))) in lands.into_iter().zip(places.into_iter().zip(kept)).enumerate() {
            if gone[i] {
                continue;
            }
            after.push(match land {
                Some(land) => land(&Landed {
                    made,
                    kept: kept.selection,
                }),
                None => kept.selection,
            });
        }
        self.land(change, [before, after], was, doing);
        self.doing = doing;
        true
    }

    /// Makes edits that belong to no cursor. The cursors then are where they're said to be, or go with the text.
    pub(super) fn replace_all(&mut self, edits: Vec<Edit>, after: After) -> bool {
        let before = self.selections();
        let mut edits: Vec<Owned> = edits
            .into_iter()
            .filter(|edit| !edit.range.is_empty() || !edit.text.is_empty())
            .map(|edit| Owned {
                edit,
                by: None,
                nth: 0,
                indents: false,
            })
            .collect();
        if edits.is_empty() {
            return false;
        }
        edits.sort_by_key(|o| (o.edit.range.end, o.edit.range.start));
        // What's put in at a selection's edge is selected with it.
        let keep = |keeping: fn(Selection) -> Kept| before.iter().map(|&selection| keeping(selection)).collect();
        let mut kept: Vec<Kept> = match after {
            After::Grown => keep(Kept::growing),
            After::Pushed => keep(Kept::pushed),
            After::At(_) => Vec::new(),
        };
        let was = self.state;
        let change = self.make(edits, &mut kept, &mut []);
        let near = |place| self.text.nearest(place);
        let from = before.iter().map(|s| Selection::new(near(s.anchor), near(s.caret)));
        let from: Vec<Selection> = from.collect();
        let after = match after {
            After::At(places) => places,
            _ => kept.into_iter().map(|kept| kept.selection).collect(),
        };
        self.land(change, [before, after], was, Doing::Other);
        // Where the cursors were can be gone back to, as they didn't do this themselves.
        let moved = self.selections() != from;
        self.been.put(from, self.version, moved);
        self.doing = Doing::Other;
        true
    }

    /// Makes one edit for each cursor, in their order, and puts the cursors where `to` says, which is given where the edits'
    /// texts are.
    pub(super) fn replace_each(
        &mut self,
        edits: Vec<Edit>,
        to: impl FnOnce(&mut Editor, &[Range<Place>]) -> Vec<Selection>,
    ) {
        let before = self.selections();
        let mut made: Vec<Vec<Range<Place>>> = edits.iter().map(|edit| vec![edit.range.clone()]).collect();
        // An edit that changes nothing isn't made, but its place goes with the others'.
        let here = |edit: &Edit| Kept::new(Selection::at(edit.range.start), Side::Before);
        let mut kept: Vec<Kept> = edits.iter().map(here).collect();
        let owned = edits.into_iter().enumerate().map(|(i, edit)| Owned {
            edit,
            by: Some(i),
            nth: 0,
            indents: false,
        });
        let mut edits: Vec<Owned> = owned
            .filter(|o| !o.edit.range.is_empty() || !o.edit.text.is_empty())
            .collect();
        let some: Vec<usize> = edits.iter().filter_map(|o| o.by).collect();
        edits.sort_by_key(|o| (o.edit.range.end, o.edit.range.start));
        let was = self.state;
        let change = (!edits.is_empty()).then(|| self.make(edits, &mut kept, &mut made));
        let mut ranges: Vec<Range<Place>> = made.into_iter().flatten().collect();
        for (i, kept) in kept.iter().enumerate().filter(|(i, _)| !some.contains(i)) {
            ranges[i] = kept.selection.range();
        }
        let after = to(self, &ranges);
        match change {
            Some(change) => self.land(change, [before, after], was, Doing::Other),
            None => {
                self.blank.clear();
                self.put_cursors(after.into_iter().map(Cursor::new).collect());
            }
        }
        self.doing = Doing::Other;
    }

    /// Makes edits that are undone by themselves, and puts the cursors somewhere.
    pub(super) fn replace_apart(&mut self, edits: Vec<Edit>, after: Vec<Selection>) {
        self.stop();
        self.replace_all(edits, After::At(after));
        self.stop();
        self.settle();
    }

    /// Changes the text, and follows with everything that has a place in it.
    fn make(&mut self, mut edits: Vec<Owned>, kept: &mut [Kept], made: &mut [Vec<Range<Place>>]) -> Change {
        self.trim(&mut edits);
        let owners: Vec<(Option<usize>, usize, bool)> = edits.iter().map(|o| (o.by, o.nth, o.indents)).collect();
        let done: Vec<Edit> = edits.into_iter().map(|o| o.edit).collect();
        let blank_before: Vec<bool> = done
            .iter()
            .map(|edit| first_text(self.text.line(edit.range.start.line)).is_none())
            .collect();
        let old_lines: Vec<Option<String>> = owners
            .iter()
            .zip(&done)
            .map(|((.., indents), edit)| indents.then(|| self.text.line(edit.range.start.line).to_owned()))
            .collect();
        let undo = self.text.apply(&done);

        for (i, (by, nth, indents)) in owners.into_iter().enumerate() {
            let range = undo[i].range.clone();
            if indents && done[i].range.is_empty() {
                let (first, last) = (range.start.line, range.end.line);
                self.blank.extend((first..=last).filter(|&line| {
                    let content = self.text.line(line);
                    let was = if line == first {
                        old_lines[i].as_deref().unwrap_or("")
                    } else {
                        ""
                    };
                    (line != first || blank_before[i])
                        && !content.is_empty()
                        && content != was
                        && first_text(content).is_none()
                }));
            }
            if let Some(by) = by {
                made[by][nth] = range;
            }
        }
        self.blank.sort_unstable();
        self.blank.dedup();

        let back: Vec<bool> = kept.iter().map(|k| k.selection.caret < k.selection.anchor).collect();
        let places = kept.iter_mut().flat_map(Kept::places).collect();
        follow_all(&mut self.closed, places, &done, &undo);
        // One whose text went, with something put in where it was, is after that.
        for (Kept { selection, .. }, back) in kept.iter_mut().zip(back) {
            if selection.caret != selection.anchor && (selection.caret < selection.anchor) != back {
                *selection = Selection::at(if back { selection.caret } else { selection.anchor });
            }
        }
        self.colors.edited(&done);
        self.finder.edited(&done, &undo);
        if let Some(snippet) = &mut self.snippet {
            snippet.edited(&done, &undo);
        }
        self.problems.edited(&done, &undo);
        self.forget_answers();
        self.edit_after_taken(&done);
        self.folds
            .edited(&self.text, self.tabs.width, &self.rules.folding, &done, &undo);
        self.text_changed();
        Change { done, undo }
    }

    /// Takes out the indentation that an earlier edit put on lines nothing was typed on, unless an edit is at it.
    fn trim(&mut self, edits: &mut Vec<Owned>) {
        let blank = std::mem::take(&mut self.blank);
        let near = blank.is_empty()
            || self.cursors.iter().all(|cursor| {
                let Range { start, end } = cursor.selection().range();
                edits
                    .iter()
                    .any(|o| o.edit.range.start.line <= end.line && o.edit.range.end.line >= start.line)
            });
        if blank.is_empty() || !near {
            return;
        }
        let given = edits.len();
        for line in blank {
            let end = self.text.end_of(line);
            let used = edits[..given].iter().any(|o| {
                let Edit { range, text } = &o.edit;
                let on = range.start.line <= line && line <= range.end.line;
                let below = range.is_empty() && range.start == end && text.starts_with('\n');
                let above = range.is_empty() && range.start == Place::new(line, 0) && text.ends_with('\n');
                on && !below && !above
            });
            if !used && end.at > 0 {
                edits.push(Owned {
                    edit: Edit::delete(Place::new(line, 0)..end),
                    by: None,
                    nth: 0,
                    indents: false,
                });
            }
        }
        edits.sort_by_key(|o| (o.edit.range.end, o.edit.range.start));
    }

    /// Takes out that indentation by itself, as VS Code does after a command that had nothing to delete.
    pub(super) fn trim_apart(&mut self) {
        let here = self.cursors.iter().map(|cursor| Owned {
            edit: Edit::insert(cursor.caret, ""),
            by: None,
            nth: 0,
            indents: false,
        });
        let mut edits = here.collect();
        self.trim(&mut edits);
        let cursors = self.selections();
        self.replace_apart(edits.into_iter().map(|o| o.edit).collect(), cursors);
    }

    /// Puts the cursors where they go, and remembers the change for undoing it, which goes back to the state there was.
    fn land(&mut self, change: Change, [before, after]: [Vec<Selection>; 2], was: u64, doing: Doing) {
        let near = |place| self.text.nearest(place);
        let after = after
            .into_iter()
            .map(|s| Cursor::new(Selection::new(near(s.anchor), near(s.caret))));
        self.put_cursors(after.collect());
        self.finder.moved(self.cursors[0].caret);
        let step = Step {
            change,
            before,
            after: self.selections(),
            states: [was, self.state],
        };
        if std::mem::take(&mut self.apart) {
            self.history.record(doing.label(), step);
        } else {
            self.history.record_or_merge(doing.label(), step, |last, new| {
                Some(Step {
                    change: last.change.then(&new.change),
                    before: last.before.clone(),
                    after: new.after.clone(),
                    states: [last.states[0], new.states[1]],
                })
            });
        }
    }

    pub(super) fn undo(&mut self) -> bool {
        self.go_through_history(false)
    }

    pub(super) fn redo(&mut self) -> bool {
        self.go_through_history(true)
    }

    fn go_through_history(&mut self, again: bool) -> bool {
        self.forget_taken();
        let Editor {
            history,
            text,
            colors,
            closed,
            finder,
            folds,
            rules,
            tabs,
            version,
            whole,
            snippet,
            problems,
            ..
        } = self;
        let mut apply = |edits: &[Edit]| {
            if edits.is_empty() {
                return;
            }
            let back = text.apply(edits);
            follow_all(closed, Vec::new(), edits, &back);
            colors.edited(edits);
            finder.edited(edits, &back);
            if let Some(snippet) = snippet {
                snippet.edited(edits, &back);
            }
            problems.edited(edits, &back);
            folds.edited(text, tabs.width, &rules.folding, edits, &back);
            *version += 1;
            whole.take();
        };
        let (mut cursors, mut state) = (Vec::new(), 0);
        let went = if again {
            history.redo(|step: &Step| {
                apply(&step.change.done);
                (cursors, state) = (step.after.clone(), step.states[1]);
            })
        } else {
            history.undo(|step: &Step| {
                apply(&step.change.undo);
                (cursors, state) = (step.before.clone(), step.states[0]);
            })
        };
        if went {
            self.state = state;
            self.blank.clear();
            self.apart = true;
            self.doing = Doing::Other;
            self.put_cursors(cursors.into_iter().map(Cursor::new).collect());
            self.finder.moved(self.cursors[0].caret);
            self.settle();
        }
        went
    }

    /// Puts the cursors somewhere, those that meet as one. The first is the main one.
    pub(super) fn put_cursors(&mut self, mut cursors: Vec<Cursor>) {
        cursors.truncate(MOST_CURSORS);
        if cursors.is_empty() {
            return;
        }
        let before = self.selections();
        self.last = if cursors.len() > self.cursors.len() {
            cursors.len() - 1
        } else {
            self.last.min(cursors.len() - 1)
        };
        self.cursors = cursors;
        join(&mut self.cursors, &mut self.last);
        self.columns = None;
        let moved = self.selections() != before;
        self.been.put(before, self.version, moved);
    }

    /// Forgets the brackets that were put in by themselves once a cursor isn't inside them any more.
    pub(super) fn check_closed(&mut self) {
        if self.closed.is_empty() {
            return;
        }
        let mut selections: Vec<Range<Place>> = self.cursors.iter().map(|c| c.selection().range()).collect();
        selections.sort_by_key(|range| (range.start, range.end));
        self.closed.retain_mut(|closed| {
            closed.around.sort_by_key(|range| (range.start, range.end));
            closed.around.len() >= selections.len()
                && closed.around.iter().all(|range| range.start.line == range.end.line)
                && closed
                    .around
                    .iter()
                    .zip(&selections)
                    .all(|(around, s)| around.start < s.start && s.end < around.end)
        });
    }
}

/// Moves places, and the brackets that were put in by themselves, with the text.
fn follow_all<'a>(closed: &'a mut [Closed], mut places: Vec<(&'a mut Place, Side)>, done: &[Edit], undo: &[Edit]) {
    for range in closed
        .iter_mut()
        .flat_map(|c| c.around.iter_mut().chain(&mut c.closers))
    {
        places.push((&mut range.start, Side::After));
        places.push((&mut range.end, Side::Before));
    }
    follow(&mut places, done, undo);
}

/// Takes out the edits of cursors whose edits are over those of an earlier one, and says which cursors those are. None when
/// one cursor's own are over each other.
fn drop_losers(edits: &mut Vec<Owned>, cursors: usize) -> Option<Vec<bool>> {
    let mut gone = vec![false; cursors];
    // From the last, as which of more than two go depends on the order.
    let mut left: Vec<(&Edit, usize)> = edits.iter().filter_map(|o| Some((&o.edit, o.by?))).collect();
    left.sort_by_key(|(edit, _)| std::cmp::Reverse((edit.range.end, edit.range.start)));
    let mut at = 1;
    while at < left.len() {
        let ((after, a), (before, b)) = (left[at - 1], left[at]);
        if after.range.start >= before.range.end {
            at += 1;
            continue;
        }
        let loser = a.max(b);
        if a == b || loser == 0 {
            return None;
        }
        gone[loser] = true;
        at -= left[..at].iter().filter(|(_, by)| *by == loser).count();
        left.retain(|(_, by)| *by != loser);
        at = at.max(1);
    }
    edits.retain(|o| o.by.is_none_or(|by| !gone[by]));
    Some(gone)
}
