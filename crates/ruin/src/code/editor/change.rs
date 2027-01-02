//! What was done to a text in one go, and what puts it back.

use std::ops::Range;

use super::text::{Edit, Moved, Place};

/// Edits, and those that put the text back as it was.
pub(super) struct Change {
    pub(super) done: Vec<Edit>,
    pub(super) undo: Vec<Edit>,
}

/// Edits of two changes that are at one part of the text that there was between them.
struct Part {
    start: Place,
    end: Place,
    /// What was there.
    text: String,
    /// What one change had in the place of pieces of that, and the other.
    pieces: [Vec<(Range<usize>, String)>; 2],
}

impl Part {
    fn take(&mut self, which: usize, between: &Edit, other: &str) {
        let at = offset(&self.text, self.start, between.range.start);
        let end = at + between.text.len();
        if end > self.text.len() {
            self.text.push_str(&between.text[self.text.len() - at..]);
            self.end = between.range.end;
        }
        self.pieces[which].push((at..end, other.to_owned()));
    }

    /// The text before both changes, or after them.
    fn other(&self, which: usize) -> String {
        let (mut out, mut from) = (String::new(), 0);
        for (range, text) in &self.pieces[which] {
            out.push_str(&self.text[from..range.start]);
            out.push_str(text);
            from = range.end;
        }
        out.push_str(&self.text[from..]);
        out
    }
}

/// How many bytes a place is into a text that starts at another.
fn offset(text: &str, start: Place, place: Place) -> usize {
    if place.line == start.line {
        return place.at - start.at;
    }
    let lines = text.split_inclusive('\n').take(place.line - start.line);
    lines.map(str::len).sum::<usize>() + place.at
}

impl Change {
    /// This and then another as one change. Edits that touch are one edit, as in VS Code.
    pub(super) fn then(&self, next: &Change) -> Change {
        // Both as edits of the text between them, and what each has instead.
        let [mut before, mut after] = [(&self.undo, &self.done), (&next.done, &next.undo)].map(|(to, back)| {
            let texts = back.iter().map(|edit| edit.text.clone());
            let between = to.iter().zip(texts).map(|(edit, text)| {
                let given = edit.text.clone();
                (Edit::new(edit.range.clone(), text), given)
            });
            between.collect::<Vec<_>>().into_iter().peekable()
        });
        let (mut done, mut undo) = (Vec::new(), Vec::new());
        let [mut old, mut new] = [Moved::default(), Moved::default()];
        loop {
            let starts = [before.peek(), after.peek()].map(|next| next.map(|(edit, _)| edit.range.start));
            let Some(start) = starts.into_iter().flatten().min() else {
                break;
            };
            let mut part = Part {
                start,
                end: start,
                text: String::new(),
                pieces: [Vec::new(), Vec::new()],
            };
            loop {
                let end = part.end;
                if let Some((edit, other)) = before.next_if(|(edit, _)| edit.range.start <= end) {
                    part.take(0, &edit, &other);
                } else if let Some((edit, other)) = after.next_if(|(edit, _)| edit.range.start <= end) {
                    part.take(1, &edit, &other);
                } else {
                    break;
                }
            }
            let (was, now) = (part.other(0), part.other(1));
            let (from, to) = (old.place(start), new.place(start));
            let (was_end, now_end) = (from.after(&was), to.after(&now));
            old.pass(part.end, was_end);
            new.pass(part.end, now_end);
            if was != now {
                done.push(Edit::new(from..was_end, now.clone()));
                undo.push(Edit::new(to..now_end, was));
            }
        }
        Change { done, undo }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::editor::text::Text;

    fn all_of(text: &Text) -> String {
        text.slice(Place::default()..text.end())
    }

    /// Two changes as one do what they do after each other, both ways, for many random ones.
    #[test]
    fn two_changes_as_one() {
        let mut seed = 7_u64;
        let mut next = |below: usize| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % below
        };
        for _ in 0..3000 {
            let given: String = (0..next(12)).map(|_| ['a', 'b', '\n', 'é'][next(4)]).collect();
            let mut text = Text::new(&given);
            let mut change = |text: &mut Text| {
                let all = all_of(text);
                let mut at: Vec<usize> = (0..2 * (1 + next(3))).map(|_| next(all.len() + 1)).collect();
                at.iter_mut().for_each(|at| *at = all.floor_char_boundary(*at));
                at.sort_unstable();
                let place = |at: usize| Place::default().after(&all[..at]);
                let edits: Vec<Edit> = at
                    .chunks(2)
                    .map(|two| Edit::new(place(two[0])..place(two[1]), ["", "x", "y\nz", "\n"][next(4)]))
                    .collect();
                let undo = text.apply(&edits);
                Change { done: edits, undo }
            };
            let (first, second) = (change(&mut text), change(&mut text));
            let after = all_of(&text);
            let both = first.then(&second);
            let mut again = Text::new(&given);
            let back = again.apply(&both.done);
            assert_eq!(all_of(&again), after);
            assert_eq!(back, both.undo);
            again.apply(&back);
            assert_eq!(all_of(&again), given);
        }
    }
}
