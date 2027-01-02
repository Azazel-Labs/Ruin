//! Snippets that are put in, and going through their places with Tab.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

use super::Editor;
use super::cursor::Cursor;
use super::motion::{first_text, indentation};
use super::operation::{After, Closed};
use super::text::{Edit, Place, Selection, Side, follow, plain};
use super::variables::At;
use crate::code::snippet::{Snippet, Transform, Written};

/// How a snippet is put in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Putting {
    /// How much goes before and after the caret, in UTF-16. Another cursor than the main one only has it go when it's the
    /// same text.
    pub(super) before: usize,
    pub(super) after: usize,
    /// Whether its lines are indented as the one it goes on.
    pub(super) indents: bool,
    /// Whether it's from a file, where a variable nobody knows is a place to fill in.
    pub(super) from_file: bool,
}

impl Default for Putting {
    fn default() -> Putting {
        Putting {
            before: 0,
            after: 0,
            indents: true,
            from_file: false,
        }
    }
}

/// Snippets being filled in: one for each cursor there was, the main one's first.
pub(super) struct Session {
    all: Vec<Filling>,
    /// The editor's `state` before they were put in: undoing back to there ends it.
    before: u64,
}

#[derive(Default)]
struct Filling {
    spots: Vec<Spot>,
    /// Which spots are gone to together, in the order they are.
    groups: Vec<Vec<usize>>,
    /// The one that's gone to.
    at: Option<usize>,
    /// What's before the text of the line it was put in on.
    indentation: String,
}

/// A place to go to.
struct Spot {
    number: u32,
    range: Range<Place>,
    /// What's typed at its ends is in it.
    grows: bool,
    transform: Option<Arc<Transform>>,
    /// The texts it can have. They're shared with the list that's opened for them, which knows them by that.
    options: Arc<[String]>,
    parent: Option<usize>,
    has_text: bool,
}

/// The texts that the place that's gone to can have.
pub(super) struct Choice<'a> {
    pub(super) options: &'a Arc<[String]>,
    pub(super) range: Range<Place>,
}

/// What's drawn of a snippet's place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnippetPlace {
    pub range: Range<Place>,
    /// It's where the snippet ends.
    pub is_last: bool,
}

/// The spots of a snippet that was put in at a place.
fn spots(written: &Written, start: Place) -> Vec<Spot> {
    let place = |at: usize| start.after(&written.text[..at]);
    let spot = |spot: &crate::code::snippet::Spot| Spot {
        number: spot.number,
        range: place(spot.range.start)..place(spot.range.end),
        grows: false,
        transform: spot.transform.clone(),
        options: spot.options.clone().into(),
        parent: spot.parent,
        has_text: spot.has_text,
    };
    written.places.iter().map(spot).collect()
}

impl Filling {
    fn new(spots: Vec<Spot>, indentation: String) -> Filling {
        let mut filling = Filling {
            spots,
            groups: Vec::new(),
            at: None,
            indentation,
        };
        filling.group();
        filling
    }

    fn group(&mut self) {
        let mut groups: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, spot) in self.spots.iter().enumerate() {
            // The end is after all others.
            groups.entry(spot.number.wrapping_sub(1)).or_default().push(i);
        }
        self.groups = groups.into_values().collect();
    }

    fn here(&self) -> &[usize] {
        self.at.map_or(&[], |at| &self.groups[at])
    }

    /// The spot and those it's in.
    fn around(&self, spot: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(spot), |&i| self.spots[i].parent)
    }

    fn has_text(&self, spot: usize) -> bool {
        (spot..self.spots.len()).any(|i| self.spots[i].has_text && self.around(i).any(|i| i == spot))
    }

    /// Whether its text was taken away, or that of one it's in, so that there's nothing to go to.
    fn is_gone(&self, spot: usize) -> bool {
        self.around(spot)
            .any(|i| self.spots[i].range.is_empty() && self.has_text(i))
    }

    /// What the spots that are left do to their text.
    fn transforms(&self, editor: &Editor) -> Vec<Edit> {
        let edit = |&i: &usize| {
            let spot = &self.spots[i];
            let transform = spot.transform.as_ref()?;
            let text = transform.of(&editor.text.slice(spot.range.clone()));
            let text = plain(&text);
            let mut lines = text.split('\n');
            let mut out = lines.next().unwrap_or("").to_owned();
            for line in lines {
                out.push('\n');
                out.push_str(&editor.tabs.normalized(&format!("{}{line}", self.indentation)));
            }
            Some(Edit::new(spot.range.clone(), out))
        };
        self.here().iter().filter_map(edit).collect()
    }

    /// Goes to the next group or the one before, and says whether that one may be gone over.
    fn step(&mut self, forward: bool) -> bool {
        let to = match self.at {
            None if forward && !self.groups.is_empty() => 0,
            Some(at) if forward && at + 1 < self.groups.len() => at + 1,
            Some(at) if !forward && at > 0 => at - 1,
            _ => return false,
        };
        self.at = Some(to);
        true
    }

    /// What's typed from now on is in the spots that are gone to. Says where they are.
    fn enter(&mut self) -> Vec<Selection> {
        let here: BTreeSet<usize> = self.here().iter().flat_map(|&i| self.around(i)).collect();
        for (i, spot) in self.spots.iter_mut().enumerate() {
            spot.grows = spot.number != 0 && here.contains(&i);
        }
        let selection = |&i: &usize| {
            let Range { start, end } = self.spots[i].range;
            Selection::new(start, end)
        };
        self.here().iter().map(selection).collect()
    }

    /// Puts the spots of snippets that were put in at the ones that are gone to in their place.
    fn merge(&mut self, nested: &mut impl Iterator<Item = (Written, Place)>) {
        let here: Vec<usize> = self.here().to_vec();
        let mut numbers: Vec<(u32, u32)> = Vec::new();
        let mut merged: Vec<Spot> = Vec::new();
        // Where each one went, or nothing for those that are gone with the one they were in.
        let mut moved: Vec<Option<usize>> = Vec::with_capacity(self.spots.len());
        for (i, spot) in std::mem::take(&mut self.spots).into_iter().enumerate() {
            let parent = spot.parent.and_then(|parent| moved[parent]);
            if spot.parent.is_some() && parent.is_none() {
                moved.push(None);
                continue;
            }
            if !here.contains(&i) {
                moved.push(Some(merged.len()));
                numbers.push((spot.number, 0));
                merged.push(Spot { parent, ..spot });
                continue;
            }
            moved.push(None);
            let Some((written, start)) = nested.next() else {
                continue;
            };
            if let Some(parent) = parent {
                merged[parent].has_text |= written.has_text;
            }
            let last = written.places.iter().map(|spot| spot.number).max().unwrap_or(0);
            let first = merged.len();
            for inner in spots(&written, start) {
                // Its end is one more place to go through.
                let number = if inner.number == 0 {
                    last.saturating_add(1)
                } else {
                    inner.number
                };
                numbers.push((spot.number, number));
                merged.push(Spot {
                    parent: inner.parent.map(|i| i + first).or(parent),
                    ..inner
                });
            }
        }
        let known: BTreeSet<(u32, u32)> = numbers.iter().copied().filter(|n| *n != (0, 0)).collect();
        for (spot, number) in merged.iter_mut().zip(numbers) {
            spot.number = known
                .iter()
                .position(|known| *known == number)
                .map_or(0, |i| i as u32 + 1);
        }
        self.spots = merged;
        self.group();
    }

    /// Where the spots that can be gone to are, by their number, each in the text's order.
    fn possible(&self) -> BTreeMap<u32, Vec<Range<Place>>> {
        let mut all: BTreeMap<u32, Vec<Range<Place>>> = BTreeMap::new();
        for spot in self.spots.iter().filter(|spot| spot.number != 0) {
            all.entry(spot.number).or_default().push(spot.range.clone());
        }
        all.values_mut().for_each(|ranges| sort(ranges));
        all
    }
}

fn sort(ranges: &mut [Range<Place>]) {
    ranges.sort_by_key(|range| (range.start, range.end));
}

fn is_in(selection: &Selection, range: &Range<Place>) -> bool {
    range.start <= selection.start() && selection.end() <= range.end
}

impl Session {
    /// Follows its places through edits.
    pub(super) fn edited(&mut self, edits: &[Edit], back: &[Edit]) {
        let mut places = Vec::new();
        for Spot { range, grows, .. } in self.all.iter_mut().flat_map(|filling| &mut filling.spots) {
            let (start, end) = if *grows {
                (Side::Before, Side::After)
            } else {
                (Side::After, Side::Before)
            };
            places.push((&mut range.start, start));
            places.push((&mut range.end, end));
        }
        follow(&mut places, edits, back);
        for spot in self.all.iter_mut().flat_map(|filling| &mut filling.spots) {
            spot.range.end = spot.range.end.max(spot.range.start);
        }
    }

    /// What's put in at these, where lines begin, is before the spots that begin there. Says which would have had it in them.
    fn hold(&mut self, starts: &[Place]) -> Vec<(usize, usize)> {
        let mut held = Vec::new();
        for (i, filling) in self.all.iter_mut().enumerate() {
            for (k, spot) in filling.spots.iter_mut().enumerate() {
                if spot.grows && starts.contains(&spot.range.start) {
                    spot.grows = false;
                    held.push((i, k));
                }
            }
        }
        held
    }

    fn is_at_last(&self) -> bool {
        let first = &self.all[0];
        first.at.is_some_and(|at| at + 1 == first.groups.len())
    }

    fn is_at_first(&self) -> bool {
        self.all[0].at.is_none_or(|at| at == 0)
    }

    /// Whether the cursors are all in places with one number.
    fn has(&self, selections: &[Selection]) -> bool {
        if selections.len() < self.all.len() {
            return false;
        }
        let mut found: Option<BTreeMap<u32, Vec<Range<Place>>>> = None;
        for filling in &self.all {
            let mut possible = filling.possible();
            match &mut found {
                None => {
                    possible.retain(|_, ranges| selections.iter().any(|s| is_in(s, &ranges[0])));
                    found = Some(possible);
                }
                Some(found) => found.retain(|number, ranges| {
                    let more = possible.remove(number);
                    more.map(|more| ranges.extend(more)).is_some()
                }),
            }
        }
        // Those of each are in the order the text has them by now.
        found.unwrap_or_default().values_mut().any(|ranges| {
            sort(ranges);
            ranges.len() == selections.len() && ranges.iter().zip(selections).all(|(range, s)| is_in(s, range))
        })
    }
}

impl Editor {
    /// Puts a snippet in at every cursor, in the place of what's selected, and goes to its first place. It's written as VS
    /// Code's are, such as `for (const ${1:item} of ${2:items}) {\n\t$0\n}`.
    ///
    /// [`Command::NextSnippetPlaceholder`](super::Command::NextSnippetPlaceholder), which is Tab, goes to the next place. In
    /// one that a snippet is already being filled in at, this one's places are gone through before the rest of that one's.
    ///
    /// ```
    /// use ruin::code::{Command, Editor};
    ///
    /// let mut editor = Editor::new("");
    /// editor.insert_snippet("for (const ${1:item} of ${2:items}) {\n\t$0\n}");
    /// editor.type_text("name");
    /// editor.run(Command::NextSnippetPlaceholder);
    /// editor.type_text("names");
    /// editor.run(Command::NextSnippetPlaceholder);
    /// editor.type_text("log(name);");
    /// assert_eq!(editor.text().to_string(), "for (const name of names) {\n    log(name);\n}");
    /// ```
    pub fn insert_snippet(&mut self, snippet: &str) {
        self.check_suggestions();
        let before = (self.version, self.selections());
        self.stop();
        self.put_snippet(snippet, Putting::default());
        self.stop();
        self.settle();
        self.suggest_after_change(before, false);
    }

    /// Whether one is being filled in.
    pub fn is_in_snippet(&self) -> bool {
        self.snippet.is_some()
    }

    /// The places of the snippet that's being filled in.
    pub fn snippet_places(&self) -> Vec<SnippetPlace> {
        let spots = self.snippet.iter().flat_map(|s| &s.all).flat_map(|s| &s.spots);
        let place = |spot: &Spot| SnippetPlace {
            range: spot.range.clone(),
            is_last: spot.number == 0,
        };
        spots.map(place).collect()
    }

    /// Whether the snippet has a place to go to after this one, and before it.
    pub(crate) fn snippet_goes(&self) -> (bool, bool) {
        let of = |s: &Session| (!s.is_at_last(), !s.is_at_first());
        self.snippet.as_ref().map_or((false, false), of)
    }

    /// Whether the place that's gone to is one of a few words, which are listed.
    pub(crate) fn is_in_snippet_choice(&self) -> bool {
        self.snippet_choice().is_some()
    }

    /// What can be picked from in the place that's gone to.
    pub(super) fn snippet_choice(&self) -> Option<Choice<'_>> {
        let session = self.snippet.as_ref()?;
        let at = *session.all[0].here().first()?;
        let spot = &session.all[0].spots[at];
        (!spot.options.is_empty()).then(|| Choice {
            options: &spot.options,
            range: spot.range.clone(),
        })
    }

    /// Puts a snippet in, in what's undone with what was done before unless that's [`stopped`](Self::stop).
    pub(super) fn put_snippet(&mut self, source: &str, putting: Putting) {
        let merges = self.snippet.is_some();
        let (edits, written) = self.snippet_edits(source, putting, merges);
        let before = self.state;
        let closes = self.closes_of(&edits);
        let (mut ranges, mut went) = (Vec::new(), false);
        self.replace_each(edits, |editor, made| {
            ranges.extend_from_slice(made);
            let ends = || made.iter().map(|range| Selection::at(range.end)).collect();
            let goes = editor.start_or_merge(written, made, before);
            went = !goes.is_empty();
            if went { goes } else { ends() }
        });
        if merges && went {
            self.step_snippet(None);
        }
        if let Some(closes) = closes {
            let on = |range: &Range<Place>, at: Range<usize>| {
                let Place { line, at: start } = range.start;
                Place::new(line, start + at.start)..Place::new(line, start + at.end)
            };
            let all = ranges.iter().zip(&closes);
            self.closed.push(Closed {
                around: all
                    .clone()
                    .map(|(range, (open, close))| on(range, *open..close.end))
                    .collect(),
                closers: all.map(|(range, (_, close))| on(range, close.clone())).collect(),
            });
        }
    }

    /// What each cursor puts in.
    fn snippet_edits(&self, source: &str, putting: Putting, must_end: bool) -> (Vec<Edit>, Vec<(Written, String)>) {
        let mut snippet = Snippet::read(&plain(source));
        if putting.from_file {
            snippet.mend(&|name| self.knows_variable(name));
        }
        snippet.end(must_end);
        let selections = self.selections();
        let wide = |s: Selection, before: usize, after: usize| {
            let (line, at) = (s.caret.line, self.text.units(s.caret));
            let start = self.text.at_units(line, at.saturating_sub(before));
            let end = self.text.at_units(line, at + after);
            match (before, after) {
                (0, 0) => s.range(),
                _ => start..end,
            }
        };
        let text_start = |s: Selection| first_text(self.text.line(s.caret.line));
        let main = selections[0];
        let gone = [(putting.before, 0), (0, putting.after)];
        let main_gone = gone.map(|(before, after)| self.text.slice(wide(main, before, after)));
        let one = |(nth, &selection): (usize, &Selection)| {
            let [before, after] = [0, 1].map(|i| {
                let range = wide(selection, gone[i].0, gone[i].1);
                if self.text.slice(range.clone()) == main_gone[i] {
                    range
                } else {
                    selection.range()
                }
            });
            let range = before.start..after.end;
            let line = self.text.line(range.start.line);
            let indentation = indentation(&line[..range.start.at]).to_owned();
            let mut snippet = snippet.clone();
            if putting.indents || (nth > 0 && text_start(main) != text_start(selection)) {
                snippet.indent(&indentation, &|line| self.tabs.normalized(line));
            }
            let at = At {
                selection,
                nth,
                of: selections.len(),
            };
            snippet.fill(&mut |name, before| self.variable(name, before, &at));
            let written = snippet.written();
            (Edit::new(range, written.text.clone()), (written, indentation))
        };
        selections.iter().enumerate().map(one).unzip()
    }

    /// Starts going through the snippets that were just put in, or goes through them inside those there are. Gives where the
    /// cursors go, or nothing when they have no places.
    fn start_or_merge(
        &mut self,
        written: Vec<(Written, String)>,
        made: &[Range<Place>],
        before: u64,
    ) -> Vec<Selection> {
        let starts = made.iter().map(|range| range.start);
        let Some(session) = &mut self.snippet else {
            let filling = |((written, indentation), start)| Filling::new(spots(&written, start), indentation);
            let all: Vec<Filling> = written.into_iter().zip(starts).map(filling).collect();
            if all[0].spots.is_empty() {
                return Vec::new();
            }
            let session = self.snippet.insert(Session { all, before });
            let enter = |filling: &mut Filling| {
                filling.step(true);
                filling.enter()
            };
            return session.all.iter_mut().flat_map(enter).collect();
        };
        let here: usize = session.all.iter().map(|filling| filling.here().len()).sum();
        if written[0].0.is_plain || here != written.len() {
            return Vec::new();
        }
        let mut nested = written.into_iter().map(|(written, _)| written).zip(starts);
        session.all.iter_mut().for_each(|filling| filling.merge(&mut nested));
        session.all.iter_mut().flat_map(Filling::enter).collect()
    }

    /// Goes to the snippet's next place or the one before, past those whose text was taken away.
    pub(super) fn go_in_snippet(&mut self, forward: bool) {
        self.step_snippet(Some(forward));
    }

    /// Does what the places it's at do to their text, and goes on from there or stays.
    fn step_snippet(&mut self, forward: Option<bool>) {
        let count = self.snippet.as_ref().map_or(0, |session| session.all.len());
        let mut to = Vec::new();
        for i in 0..count {
            loop {
                let Some(session) = &self.snippet else { return };
                let edits = session.all[i].transforms(self);
                self.replace_all(edits, After::Grown);
                let Some(session) = &mut self.snippet else { return };
                let filling = &mut session.all[i];
                let stepped = forward.is_some_and(|forward| filling.step(forward));
                let selections = filling.enter();
                if !stepped || !filling.here().iter().all(|&i| filling.is_gone(i)) {
                    to.extend(selections);
                    break;
                }
            }
        }
        if !to.is_empty() {
            self.put_cursors(to.into_iter().map(Cursor::new).collect());
            self.finder.moved(self.cursors[0].caret);
        }
        self.settle();
    }

    /// Does something that puts lines in where others begin, before the snippet's places there.
    pub(super) fn above_snippet(&mut self, starts: &[Place], deed: impl FnOnce(&mut Editor)) {
        let held = self.snippet.as_mut().map(|session| session.hold(starts));
        deed(self);
        if let (Some(session), Some(held)) = (&mut self.snippet, held) {
            for (i, k) in held {
                session.all[i].spots[k].grows = true;
            }
        }
    }

    /// Stops going through a snippet, and leaves what's in it.
    pub(super) fn leave_snippet(&mut self) {
        if self.snippet.take().is_some() {
            self.put_cursors(vec![self.cursors[0].clone()]);
            self.settle();
        }
    }

    /// Goes through the rest of a snippet to its end.
    pub(super) fn finish_snippet(&mut self) {
        while self.snippet.is_some() {
            self.go_in_snippet(true);
        }
    }

    /// Ends going through a snippet once it's undone, at its end, or the cursors are elsewhere.
    pub(super) fn check_snippet(&mut self) {
        let Some(session) = &self.snippet else { return };
        if session.before == self.state {
            self.snippet = None;
        } else if session.is_at_last() || !session.has(&self.in_order()) {
            self.stop();
            self.snippet = None;
        }
    }

    /// Where a bracket that was put in by itself is, in each of the texts, if each has one: typing it goes over it.
    fn closes_of(&self, edits: &[Edit]) -> Option<Vec<(usize, Range<usize>)>> {
        const CLOSERS: [char; 7] = [')', ']', '}', '>', '\'', '"', '`'];
        let one = |edit: &Edit| {
            if edit.text.contains('\n') {
                return None;
            }
            let at = edit.text.rfind(CLOSERS)?;
            let closer = &edit.text[at..at + 1];
            let single = |text: &str| text.chars().count() == 1;
            let mut pairs = (self.rules.closing.iter()).filter(|pair| single(&pair.open) && pair.close == closer);
            let (pair, None) = (pairs.next()?, pairs.next()) else {
                return None;
            };
            Some((edit.text[..at].rfind(&pair.open)?, at..at + 1))
        };
        edits.iter().map(one).collect()
    }
}

#[cfg(test)]
mod tests;
