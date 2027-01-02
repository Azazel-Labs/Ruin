//! What typing does besides putting letters in: closing brackets and quotes, going over those, and indenting, all by what
//! the language's files say.

use std::ops::Range;

use ruin_css::grapheme;

use super::Editor;
use super::brackets::{Matched, Matcher};
use super::indent::{self, Lines, inherited, text_start};
use super::motion::{column, first_text, indentation};
use super::operation::{Deed, Doing, Stops};
use super::rules::{Act, Closing};
use super::text::{Edit, Place, Selection, plain};

fn is_quote(text: &str) -> bool {
    matches!(text, "'" | "\"" | "`")
}

/// The pair that's closed by itself.
struct Pair {
    open: String,
    close: String,
}

impl Editor {
    /// Types text, a character at a time, as if each were a key.
    pub fn type_text(&mut self, text: &str) {
        self.check_suggestions();
        self.compose("", 0);
        self.take_before_typing(text);
        let before = self.cursors[0].selection();
        for character in grapheme::all(&plain(text)) {
            if character == "\n" {
                self.enter();
            } else {
                let _ = self.indent_and_type(character)
                    || self.type_over(character)
                    || self.type_and_close(character)
                    || self.surround(character)
                    || self.type_closing(character)
                    || self.type_plainly(character);
            }
        }
        self.settle();
        if !text.is_empty() {
            self.suggest_after(before, text);
        }
    }

    /// What typing a character is, after what was done before it.
    fn typing(&self, character: &str) -> Doing {
        match self.doing {
            _ if character != " " => Doing::Typing,
            Doing::FirstSpace | Doing::NextSpace => Doing::NextSpace,
            _ => Doing::FirstSpace,
        }
    }

    fn type_plainly(&mut self, character: &str) -> bool {
        let doing = self.typing(character);
        let deeds = self.each(|_, selection| Deed::replace(selection.range(), character));
        self.perform(deeds, doing, Stops::before_if(self.doing.ends_before(doing)))
    }

    /// Indents a line that the character makes one that's less indented, such as one with only a `}` on it.
    fn indent_and_type(&mut self, character: &str) -> bool {
        if self.rules.indentation.is_none() {
            return false;
        }
        let mut all = Vec::with_capacity(self.cursors.len());
        for selection in self.selections() {
            let Some(indentation) = self.indentation_when_typing(selection, character) else {
                return false;
            };
            let Range { start, end } = selection.range();
            let line = self.text.line(start.line);
            if indentation
                == self
                    .tabs
                    .normalized(&line[..indent::indentation_before(line, start.at)])
            {
                return false;
            }
            let mut text = self.tabs.normalized(&indentation);
            // What's between: of the text before the cursor or, in the indentation, of that after it, as in VS Code.
            text.push_str(first_text(line).map_or("", |first| &line[first.min(start.at)..first.max(start.at)]));
            all.push((selection, Place::new(start.line, 0)..end, text));
        }
        let pair = self.pair_to_close(character, false);
        let alone = pair.as_ref().is_none_or(|pair| pair.open != character);
        let deeds = all.into_iter().map(|(selection, range, text)| {
            let deed = match &pair {
                Some(pair) if !alone => {
                    let close = pair.close.len();
                    // The bracket goes in after what's on the line, and what's selected with the indentation before it.
                    let before = range.start..selection.start();
                    Deed::new(
                        vec![
                            Edit::new(before, text),
                            Edit::new(selection.range(), format!("{character}{}", pair.close)),
                        ],
                        move |landed| {
                            let end = landed.made[1].end;
                            Selection::at(Place::new(end.line, end.at - close))
                        },
                    )
                    .closes(character.len(), close)
                }
                _ => Deed::replace(range, text + character),
            };
            deed.keep(selection, None)
        });
        let deeds = deeds.collect();
        match pair {
            Some(pair) if alone => self.type_then_close(deeds, character, &pair.close),
            _ => self.perform(deeds, Doing::Typing, Stops::Before),
        }
    }

    /// The indentation that typing a character gives a line, when it's one that changes it.
    fn indentation_when_typing(&mut self, selection: Selection, character: &str) -> Option<String> {
        let rules = self.rules.clone();
        let indents = rules.indentation.as_ref()?;
        let Range { start, end } = selection.range();
        let before = self.colors.without_brackets(&self.text, start.line, 0..start.at);
        let after = self
            .colors
            .without_brackets(&self.text, end.line, end.at..self.text.line(end.line).len());
        let typed = format!("{before}{character}{after}");
        let mut lines = Lines::new(&self.text, &mut self.colors);
        if !indents.decreases(&format!("{before}{after}")) && indents.decreases(&typed) {
            let found = inherited(&mut lines, &rules, start.line, false)?;
            return Some(if found.more {
                found.indentation
            } else {
                self.tabs.unshifted(&found.indentation)
            });
        }
        // A `{` after an `if` is where the `if` is, and not one further as its line was.
        let blank = before.trim().is_empty() && after.trim().is_empty();
        if selection.is_empty()
            && blank
            && rules.closing.iter().any(|pair| pair.open.ends_with(character))
            && indents.indents_next(self.text.line(start.line.checked_sub(1)?))
            && indents.increases(&typed)
        {
            let found = inherited(&mut lines, &rules, start.line, false)?;
            let usual = self.tabs.shifted(&found.indentation) == indentation(self.text.line(start.line));
            return usual.then_some(found.indentation);
        }
        None
    }

    /// Whether every cursor is right before a closing bracket or quote that the editor put in.
    pub(super) fn is_before_closed(&self) -> bool {
        self.cursors.iter().all(|cursor| {
            cursor.selection().is_empty()
                && self
                    .closed
                    .iter()
                    .any(|all| all.closers.iter().any(|range| range.start == cursor.caret))
        })
    }

    /// Goes over a closing bracket or quote that the editor put in, when it's typed too.
    fn type_over(&mut self, character: &str) -> bool {
        let single = |pair: &Closing| pair.close == character && pair.open.chars().count() == 1;
        let over = self.rules.closing.iter().any(single)
            && self.is_before_closed()
            && self.cursors.iter().all(|cursor| {
                let Place { line, at } = cursor.caret;
                let line = self.text.line(line);
                let escaped = is_quote(character) && at > 1 && line[..at].ends_with('\\');
                line[at..].starts_with(character) && !escaped
            });
        if !over {
            return false;
        }
        let deeds = self.each(|_, selection| {
            let Place { line, at } = selection.caret;
            Deed::replace(selection.caret..Place::new(line, at + character.len()), character)
        });
        self.perform(
            deeds,
            Doing::Typing,
            Stops::before_if(self.doing.ends_before(Doing::Typing)),
        )
    }

    /// Types a character that opens something, and what closes it after the cursor.
    fn type_and_close(&mut self, character: &str) -> bool {
        let Some(pair) = self.pair_to_close(character, false) else {
            return false;
        };
        if pair.open != character {
            let deeds = self.each(|_, selection| Deed::replace(selection.range(), character));
            return self.type_then_close(deeds, character, &pair.close);
        }
        let deeds = self.each(|_, selection| close_after(selection, character, character, &pair.close));
        self.perform(deeds, Doing::Typing, Stops::Before)
    }

    /// Types a character that ends something longer that opens, such as `begin`, and then what closes it, so that undoing
    /// takes only that away.
    fn type_then_close(&mut self, deeds: Vec<Deed>, character: &str, close: &str) -> bool {
        let count = deeds.len();
        let done = self.perform(deeds, Doing::Typing, Stops::Both);
        let after_it = |editor: &Editor, caret: Place| editor.text.line(caret.line)[..caret.at].ends_with(character);
        let all = self
            .cursors
            .iter()
            .all(|c| c.selection().is_empty() && after_it(self, c.caret));
        if done && all && self.cursors.len() == count {
            let deeds = self.each(|_, selection| close_after(selection, "", character, close));
            self.perform(deeds, Doing::Typing, Stops::No);
        }
        done
    }

    /// The pair that a character ends the opening of at every cursor, when it's one to close there. `typed` says that the
    /// character is before the cursors already.
    fn pair_to_close(&mut self, character: &str, typed: bool) -> Option<Pair> {
        let selections = self.selections();
        if selections.iter().any(|s| !s.is_empty()) {
            return None;
        }
        let rules = self.rules.clone();
        let befores: Vec<Place> = selections
            .iter()
            .map(|s| Place::new(s.caret.line, s.caret.at - if typed { character.len() } else { 0 }))
            .collect();
        let fits = |pair: &&Closing| {
            pair.open.strip_suffix(character).is_some_and(|before| {
                befores
                    .iter()
                    .all(|place| self.text.line(place.line)[..place.at].ends_with(before))
            })
        };
        // The longest, and the first of those: `f"` and not `"`, after an f.
        let pair = rules
            .closing
            .iter()
            .filter(fits)
            .rev()
            .max_by_key(|pair| pair.open.chars().count())?;
        let quote = is_quote(character);
        let comment = rules
            .comments
            .block
            .as_ref()
            .is_some_and(|(start, _)| pair.open.contains(start.as_str()));
        // `(*` closes inside what `(` closed.
        let inside = (pair.open.chars().count() > 1)
            .then(|| {
                let inside =
                    |c: &&Closing| c.open != pair.open && pair.open.contains(&c.open) && pair.close.ends_with(&c.close);
                rules
                    .closing
                    .iter()
                    .filter(inside)
                    .rev()
                    .max_by_key(|c| c.open.chars().count())
            })
            .flatten()
            .map_or("", |c| c.close.as_str());
        let mut inside_is_there = true;
        for (before, selection) in befores.iter().zip(&selections) {
            let line = self.text.line(before.line);
            let after = &line[selection.caret.at..];
            inside_is_there &= after.starts_with(inside);
            if let Some(next) = after.chars().next() {
                let closes = rules.closing.iter().any(|c| after.starts_with(&c.close))
                    && !rules.closing.iter().any(|c| after.starts_with(&c.open));
                if !closes && !rules.closes_before(next, quote) {
                    return None;
                }
            }
            // An apostrophe isn't a quote.
            let letter_before = || {
                line[..before.at]
                    .chars()
                    .next_back()
                    .is_some_and(super::words::is_letter)
            };
            if matches!(character, "'" | "\"") && pair.open == character && letter_before() {
                return None;
            }
            if !quote && !comment && !typed && self.closes_something_after(*before, &pair.open) {
                return None;
            }
            let kind = self
                .colors
                .kind(&self.text, Place::new(before.line, before.at.saturating_sub(1)));
            if !pair.is_in(kind) {
                return None;
            }
            // Whether a quote begins or ends a text shows in what a letter would be in its place.
            if let Some(letter) = pair.neutral()
                && !pair.is_in(self.colors.kind_with(&self.text, *before, letter))
            {
                return None;
            }
        }
        let close = if inside_is_there {
            &pair.close[..pair.close.len() - inside.len()]
        } else {
            &pair.close
        };
        Some(Pair {
            open: pair.open.clone(),
            close: close.to_owned(),
        })
    }

    /// Whether a closing bracket at or after a place has nothing to close, and would close this one.
    fn closes_something_after(&mut self, place: Place, open: &str) -> bool {
        let rules = self.rules.clone();
        let Some(open) = rules.matched.opening(open) else {
            return false;
        };
        // Not known before everything is colored, which a long text is once there has been time for it.
        if !self.colors.color(&self.text, usize::MAX, 1000) {
            return false;
        }
        let mut matcher = Matcher::new(&rules.matched);
        for line in 0..self.text.line_count() {
            for found in self.colors.brackets(line) {
                let at = Place::new(line, found.start);
                if matcher.add(at, found.which) == Matched::Alone
                    && at >= place
                    && rules.matched.is_closed_by(open, found.which)
                {
                    return true;
                }
            }
        }
        false
    }

    /// Puts a bracket or a quote around what every cursor has selected.
    fn surround(&mut self, character: &str) -> bool {
        let rules = self.rules.clone();
        // The last says it when several do, as in VS Code.
        let Some((_, close)) = rules.surrounding.iter().rev().find(|(open, _)| open == character) else {
            return false;
        };
        let fits = self.selections().into_iter().all(|selection| {
            let text = self.text.slice(selection.range());
            let blank = text.chars().all(|c| matches!(c, ' ' | '\t' | '\n'));
            !blank && !(is_quote(character) && is_quote(&text))
        });
        if !fits {
            return false;
        }
        let deeds = self.each(|_, selection| {
            let edits = vec![
                Edit::insert(selection.start(), character),
                Edit::insert(selection.end(), close),
            ];
            Deed::new(edits, |landed| Selection::new(landed.made[0].end, landed.made[1].start))
        });
        self.perform(deeds, Doing::Other, Stops::Both)
    }

    /// Types a closing bracket that's first on its line, and indents the line as the one with the opening bracket is.
    fn type_closing(&mut self, character: &str) -> bool {
        let [cursor] = self.cursors.as_slice() else {
            return false;
        };
        let (selection, caret) = (cursor.selection(), cursor.caret);
        let rules = self.rules.clone();
        if !selection.is_empty() || !rules.brackets.iter().any(|(_, close)| close.ends_with(character)) {
            return false;
        }
        // An empty line is code for VS Code, in a comment too.
        let line = self.text.line(caret.line);
        if !line.is_empty() && self.colors.kind(&self.text, caret) != crate::code::grammar::Kind::Code {
            return false;
        }
        let line = self.text.line(caret.line);
        let typed = format!("{}{character}", &line[..caret.at]);
        // In the indentation, what's between the cursor and the text comes before the bracket too, as in VS Code.
        let first = text_start(&typed);
        // The bracket that it ends, when that's all there is.
        let Some(close) = rules.matched.closing(&typed[first..]) else {
            return false;
        };
        let whole = format!("{line}{character}");
        let at = whole.rfind(&typed[first..]).unwrap_or(0).min(line.len());
        let Some(opener) = self.opener_of(close, Place::new(caret.line, at)) else {
            return false;
        };
        if opener.line == caret.line {
            return false;
        }
        let mut text = self.tabs.normalized(indentation(self.text.line(opener.line)));
        let line = self.text.line(caret.line);
        if let Some(start) = first_text(line).filter(|start| *start > caret.at) {
            text.push_str(&line[caret.at..start]);
        }
        text.push_str(&typed[first..]);
        let doing = self.typing(&text);
        let deed = Deed::replace(Place::new(caret.line, 0)..caret, text);
        self.perform(vec![deed.keep(selection, None)], doing, Stops::After)
    }

    /// The last opening bracket that's open at a place, or whose closing one touches it, and that `close` would close.
    fn opener_of(&mut self, close: u16, place: Place) -> Option<Place> {
        let rules = self.rules.clone();
        self.colors.color(&self.text, place.line + 1, usize::MAX);
        let mut matcher = Matcher::new(&rules.matched);
        let mut touching: Vec<(Place, u16)> = Vec::new();
        'all: for line in 0..=place.line {
            for found in self.colors.brackets(line) {
                let at = Place::new(line, found.start);
                if at > place {
                    break 'all;
                }
                let open = matcher.open.clone();
                match matcher.add(at, found.which) {
                    Matched::Closes(opener) if Place::new(line, found.end) >= place => {
                        touching.extend(open.into_iter().filter(|(at, _)| *at >= opener));
                    }
                    _ => {}
                }
            }
        }
        let all = matcher.open.iter().chain(&touching);
        all.filter(|(_, which)| rules.matched.is_closed_by(*which, close))
            .map(|(at, _)| *at)
            .max()
    }

    /// Ends the line, and indents the next.
    fn enter(&mut self) {
        let deeds = self.each(|editor, selection| editor.enter_at(selection.range(), false));
        self.perform(deeds, Doing::Typing, Stops::Before);
    }

    /// Ends the line, and stays on it.
    pub(super) fn break_line(&mut self) {
        let deeds = self.each(|editor, selection| editor.enter_at(selection.range(), true));
        self.perform(deeds, Doing::Other, Stops::Before);
    }

    /// Begins a line above the cursor's or below it.
    pub(super) fn insert_line(&mut self, below: bool) {
        let deeds = self.each(|editor, selection| {
            let line = selection.caret.line;
            if line == 0 && !below {
                let start = Place::default();
                return Deed::new(vec![Edit::insert(start, "\n")], |landed| {
                    Selection::at(landed.made[0].start)
                });
            }
            let end = editor.text.end_of(if below { line } else { line - 1 });
            editor.enter_at(end..end, false)
        });
        self.perform(deeds, Doing::Other, Stops::Before);
    }

    /// What Enter does in place of a range. With `stays` the cursor stays before it.
    fn enter_at(&mut self, mut range: Range<Place>, stays: bool) -> Deed {
        let (rules, tabs) = (self.rules.clone(), self.tabs);
        let mut lines = Lines::new(&self.text, &mut self.colors);
        let (text, back) = if let Some(enter) = indent::enter(&mut lines, &rules, range.start, range.end) {
            let normal = tabs.normalized(&enter.indentation);
            let more = tabs.normalized(&(enter.indentation.clone() + &enter.append));
            match enter.act {
                Act::None | Act::Indent => (format!("\n{more}"), 0),
                Act::Outdent => {
                    let less = tabs.unshifted(&enter.indentation) + &enter.append;
                    (format!("\n{}", tabs.normalized(&less)), 0)
                }
                // All of the last line, and its end.
                Act::IndentOutdent => (format!("\n{more}\n{normal}"), normal.len() + 1),
            }
        } else if let Some(after) = indent::after_enter(&mut lines, &rules, &tabs, range.start, range.end) {
            let after = tabs.normalized(&after);
            let line = self.text.line(range.end.line);
            let (end, first) = (range.end.at, first_text(line));
            range.end.at = first.map_or(line.len(), |first| first.max(end));
            let mut back = 0;
            if first.is_some_and(|first| end <= first) {
                // The cursor is as far into the indentation as it was.
                let mut was = column(line, end, tabs.width);
                if !tabs.spaces {
                    was = was.div_ceil(tabs.indent);
                }
                back = after.len().saturating_sub(was);
            }
            (format!("\n{after}"), back)
        } else {
            let line = self.text.line(range.start.line);
            let before = &line[..indent::indentation_before(line, range.start.at)];
            (format!("\n{}", tabs.normalized(before)), 0)
        };
        let lands = text.len() - back;
        let typed = text[..lands].to_owned();
        Deed::new(vec![Edit::new(range, text)], move |landed| {
            let start = landed.made[0].start;
            Selection::at(if stays { start } else { start.after(&typed) })
        })
        .indents(true)
    }
}

/// Puts in `typed` and what closes it, with the cursor between them. `open` is the character that it closes.
fn close_after(selection: Selection, typed: &str, open: &str, close: &str) -> Deed {
    Deed::replace_and_back(selection.range(), format!("{typed}{close}"), close.len()).closes(open.len(), close.len())
}
