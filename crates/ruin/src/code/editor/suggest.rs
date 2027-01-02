//! When suggestions are offered, how they follow what's typed, and what taking one does. Ported from VS Code's
//! `suggestModel.ts` and `suggestController.ts` (see this folder's LICENSE).

mod sources;

use std::ops::Range;
use std::sync::Arc;

use ruin_css::{Change, SetError};

use super::Editor;
use super::ask::{Ask as AppAsk, Question};
use super::command::Command;
use super::operation::After;
use super::snippets::Putting;
use super::text::{Edit, Place, Selection};
use crate::code::NamedSnippet;
use crate::code::grammar::Kind;
use crate::code::suggest::{Asked, Item, List, More, Source, Suggestion, units};

/// How many rows of the list a page is, which is how many it shows at most.
pub(crate) const PAGE: usize = 12;

/// What an editor suggests, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggesting {
    /// Suggestions come by themselves when a word is begun, outside comments and strings. Without it they come when asked
    /// for, with [`Command::TriggerSuggest`] or one of the [`characters`](Self::characters).
    pub as_typed: bool,
    /// The words in the text are suggested, when the app has nothing.
    pub words: bool,
    /// The language's snippets are suggested.
    pub snippets: bool,
    /// The app suggests too: it's asked with [`Editor::suggestions_wanted`], and answers with [`Editor::suggest`].
    pub app: bool,
    /// Typing one of these asks the app at once, such as `.` in most languages.
    pub characters: String,
}

impl Default for Suggesting {
    fn default() -> Suggesting {
        Suggesting {
            as_typed: true,
            words: true,
            snippets: true,
            app: false,
            characters: String::new(),
        }
    }
}

/// Why an app is asked for suggestions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestReason {
    /// A word was begun.
    Typing,
    /// One of the characters in [`Suggesting::characters`] was typed.
    Character(char),
    /// Someone asked for them.
    Command,
    /// More was typed, and what the app gave before wasn't all there is.
    Incomplete,
}

/// Whether an app's [suggestions](Editor::suggest) are all there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suggested {
    /// Every one that could go there, so the editor narrows them down by itself as more is typed.
    All,
    /// Some of them. It's asked again when more is typed, as others may fit then.
    Part,
}

/// What an app is asked: what can go at a place in the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuggestionsWanted {
    /// Which question it is, for the answer.
    pub id: u64,
    pub place: Place,
    pub reason: SuggestReason,
}

/// What the list shows when it has nothing to choose from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Message {
    Loading,
    Nothing,
}

/// The line that the cursor is in, as far as the cursor. Places in it are in UTF-16 units.
#[derive(Clone, Debug)]
struct Now {
    line: usize,
    column: usize,
    before: String,
    /// Where the word before the cursor begins, or the cursor is when there's none.
    word: usize,
}

impl Now {
    fn has_word(&self) -> bool {
        self.word < self.column
    }

    fn indentation(&self) -> &str {
        let text = self.before.trim_start_matches([' ', '\t']);
        &self.before[..self.before.len() - text.len()]
    }
}

/// Who is asked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct From {
    app: bool,
    words: bool,
    snippets: bool,
    choice: bool,
}

impl From {
    const ALL: From = From {
        app: true,
        words: true,
        snippets: true,
        choice: true,
    };
}

/// What was offered before and still is, without asking for it again.
#[derive(Default)]
struct Kept {
    items: Vec<Item>,
    /// The app has more than it gave.
    incomplete: bool,
}

struct Ask {
    /// Nobody asked for it, so that it says nothing when there's nothing.
    auto: bool,
    reason: SuggestReason,
    from: From,
    kept: Kept,
    /// The list stays until its next one is there.
    again: bool,
}

impl Ask {
    fn new(auto: bool, reason: SuggestReason) -> Ask {
        Ask {
            auto,
            reason,
            from: From::ALL,
            kept: Kept::default(),
            again: false,
        }
    }
}

/// The list that's shown.
struct Shown {
    list: List,
    chosen: usize,
    /// Nothing in it fits what was typed since, so it's as it was before that.
    frozen: bool,
}

/// From when suggestions are asked for until one is taken or they're no longer wanted.
struct Offer {
    auto: bool,
    reason: SuggestReason,
    from: From,
    kept: Kept,
    /// Where the cursor was when they were asked for, and the line then.
    began: Now,
    asked: Asked,
    /// How much of the line was after the cursor.
    after: usize,
    wanted: Option<SuggestionsWanted>,
    shown: Option<Shown>,
    /// The list that's shown is of an earlier question.
    old: bool,
    incomplete: bool,
    /// The text and the cursors it goes with. With others, someone did something else since.
    version: u64,
    at: Vec<Selection>,
}

/// What an editor keeps for its suggestions.
#[derive(Default)]
pub(super) struct Suggestions {
    settings: Suggesting,
    /// The language's.
    pub(super) snippets: Vec<NamedSnippet>,
    offer: Option<Offer>,
    /// Goes up with every question.
    asked: u64,
    /// The snippet's place whose texts were offered last.
    pub(super) choice: Option<Arc<[String]>>,
    /// What's known about the chosen one is shown beside the list.
    details: bool,
    /// Those that are in the text, while the app has yet to say what else changes for them.
    taken: Vec<Taken>,
}

/// A suggestion in the text that the app is asked about.
struct Taken {
    /// Which question asks.
    id: u64,
    /// That question, until the app has it.
    question: Option<Question>,
    /// The first place that changed since it was taken.
    changed: Option<Place>,
    /// Something was typed since, so that one undo takes back no more than that.
    typed: bool,
    /// It was taken by typing something after it.
    types_on: bool,
}

/// Whether JavaScript would read a word as a number.
fn is_number(word: &str) -> bool {
    let digits = |prefix: [&str; 2], radix| {
        let digits = prefix.iter().find_map(|prefix| word.strip_prefix(prefix))?;
        Some(!digits.is_empty() && digits.chars().all(|c| c.is_digit(radix)))
    };
    let other = digits(["0x", "0X"], 16)
        .or_else(|| digits(["0o", "0O"], 8))
        .or_else(|| digits(["0b", "0B"], 2));
    other.unwrap_or_else(|| {
        let named = word.chars().any(|c| c.is_alphabetic() && !matches!(c, 'e' | 'E'));
        word.trim_start_matches(['-', '+']) == "Infinity" || (!named && word.parse::<f64>().is_ok())
    })
}

impl Editor {
    /// What it suggests, and when.
    pub fn suggesting(&self) -> &Suggesting {
        &self.suggest.settings
    }

    pub fn set_suggesting(&mut self, suggesting: Suggesting) -> Change {
        Change::set(&mut self.suggest.settings, suggesting)
    }

    /// What the app is asked, until it has answered with [`suggest`](Self::suggest) or it's no longer wanted.
    ///
    /// ```
    /// use ruin::code::{Command, Editor, Suggested, Suggesting, Suggestion, SuggestionKind};
    ///
    /// let mut editor = Editor::new("");
    /// editor.set_suggesting(Suggesting { app: true, ..Suggesting::default() });
    /// editor.type_text("p");
    /// if let Some(wanted) = editor.suggestions_wanted() {
    ///     let all = ["pop", "push", "sort"].map(|name| Suggestion::new(name, SuggestionKind::Method));
    ///     editor.suggest(wanted.id, all, Suggested::All);
    /// }
    /// editor.type_text("u");
    /// assert_eq!(editor.chosen_suggestion().unwrap().label, "push");
    /// editor.run(Command::AcceptSelectedSuggestion);
    /// assert_eq!(editor.text().to_string(), "push");
    /// ```
    pub fn suggestions_wanted(&self) -> Option<SuggestionsWanted> {
        self.offer()?.wanted
    }

    /// Answers what the app was [asked](Self::suggestions_wanted), by its id. It fails when that's no longer what's
    /// asked.
    pub fn suggest(&mut self, id: u64, all: impl IntoIterator<Item = Suggestion>, given: Suggested) -> Change {
        if self.suggestions_wanted().is_none_or(|wanted| wanted.id != id) {
            return Change::Failed(SetError::Invalid);
        }
        self.offer_all(all.into_iter().collect(), given);
        Change::Changed
    }

    /// The app's answer to [`Ask::Suggestion`](super::Ask::Suggestion): the same suggestion with what was left out of it, such as its
    /// documentation. Its label, what it's compared with and what it replaces stay as they were in the list. When someone has
    /// taken it since, its [`edits`](Suggestion::edits) are made now, unless something before them has changed.
    pub fn answer_suggestion(&mut self, id: u64, all: Suggestion) -> Change {
        if let Some(i) = self.suggest.taken.iter().position(|taken| taken.id == id) {
            let taken = self.suggest.taken.remove(i);
            return self.edit_later(&taken, all.edits);
        }
        let list = (self.suggest.offer.as_mut()).and_then(|offer| offer.shown.as_mut());
        let Some(item) = list.and_then(|shown| shown.list.asked(id)) else {
            return Change::Unchanged;
        };
        item.more = More::Said;
        let old = std::mem::take(&mut item.suggestion);
        item.suggestion = Suggestion {
            id: old.id,
            label: old.label,
            sort: old.sort,
            filter: old.filter,
            range: old.range,
            wide_range: old.wide_range,
            ..all
        };
        Change::Changed
    }

    /// What the app is asked about a suggestion: one that was taken, or else the chosen one.
    pub(super) fn ask_about_suggestion(&mut self) -> Option<Question> {
        if let Some(question) = self.suggest.taken.iter_mut().find_map(|taken| taken.question.take()) {
            return Some(question);
        }
        if !self.waits_for_details() {
            return None;
        }
        let caret = self.cursors[0].caret;
        let chosen = self.shown()?.chosen;
        let id = self
            .shown()?
            .list
            .get(chosen)
            .filter(|item| item.more == More::Unasked)?
            .suggestion
            .id;
        let question = self.asking.question(caret, AppAsk::Suggestion(id));
        self.shown_mut()?.list.get_mut(chosen)?.more = More::Asked(question.id);
        Some(question)
    }

    /// The app has yet to say more about the chosen one.
    pub(crate) fn waits_for_details(&self) -> bool {
        let old = self.offer().is_none_or(|offer| offer.old);
        let chosen = self.shown().and_then(|shown| shown.list.get(shown.chosen));
        !old && chosen.is_some_and(|item| self.lacks_details(item))
    }

    fn lacks_details(&self, item: &Item) -> bool {
        self.asking.answers.suggestion_details && item.source == Source::App && item.more != More::Said
    }

    /// How many suggestions the list has.
    pub fn suggestion_count(&self) -> usize {
        self.shown().map_or(0, |shown| shown.list.len())
    }

    /// The suggestion in a row of the list, the best first.
    pub fn suggestion(&self, row: usize) -> Option<&Suggestion> {
        self.shown()?.list.get(row).map(|item| &item.suggestion)
    }

    /// The row of the one that Enter takes.
    pub fn chosen_row(&self) -> Option<usize> {
        let shown = self.shown().filter(|shown| shown.list.len() > 0)?;
        Some(shown.chosen)
    }

    /// The one that Enter takes.
    pub fn chosen_suggestion(&self) -> Option<&Suggestion> {
        self.suggestion(self.chosen_row()?)
    }

    /// Chooses the one in a row, which fails when there's none.
    pub fn choose_suggestion(&mut self, row: usize) -> Change {
        match self.shown_mut() {
            Some(shown) if row < shown.list.len() => Change::set(&mut shown.chosen, row),
            _ => Change::Failed(SetError::Invalid),
        }
    }

    /// Closes the list, as when someone goes elsewhere.
    pub fn close_suggestions(&mut self) -> Change {
        Change::when(self.suggest.offer.take().is_some())
    }

    /// What the list says in the place of suggestions. That it's loading is for when it has for a while.
    pub(crate) fn suggestions_message(&self) -> Option<Message> {
        let offer = self.offer().filter(|offer| !offer.auto)?;
        match &offer.shown {
            None => offer.wanted.map(|_| Message::Loading),
            Some(shown) => (shown.list.len() == 0).then_some(Message::Nothing),
        }
    }

    /// Nothing in the list fits what was typed since.
    pub(crate) fn suggestions_are_frozen(&self) -> bool {
        self.shown().is_some_and(|shown| shown.frozen)
    }

    /// What's known about the chosen one is shown beside the list.
    pub(crate) fn has_suggestion_details(&self) -> bool {
        self.suggest.details
    }

    /// The parts of a row's label that are what's typed, in bytes.
    pub(crate) fn found_in_suggestion(&mut self, row: usize) -> Vec<Range<usize>> {
        self.shown_mut().map_or(Vec::new(), |shown| shown.list.found(row))
    }

    /// Where the list goes: at the start of what the chosen one replaces.
    pub(crate) fn suggestions_at(&self) -> Option<Place> {
        let offer = self.offer()?;
        let chosen = offer.shown.as_ref().and_then(|shown| shown.list.get(shown.chosen));
        let column = chosen.map_or(offer.began.word, |item| item.start);
        Some(self.text.at_units(offer.began.line, column))
    }

    /// The list is open, or says something.
    pub(crate) fn is_suggesting(&self) -> bool {
        self.chosen_row().is_some() || self.suggestions_message().is_some()
    }

    fn offer(&self) -> Option<&Offer> {
        let same = |offer: &&Offer| offer.version == self.version && offer.at == self.selections();
        self.suggest.offer.as_ref().filter(same)
    }

    fn shown(&self) -> Option<&Shown> {
        self.offer()?.shown.as_ref()
    }

    fn shown_mut(&mut self) -> Option<&mut Shown> {
        self.offer()?;
        self.suggest.offer.as_mut()?.shown.as_mut()
    }

    /// Closes the list when something was done that it doesn't follow. Goes before what it does.
    pub(super) fn check_suggestions(&mut self) {
        if self.offer().is_none() {
            self.suggest.offer = None;
        }
    }

    fn now(&self) -> Now {
        let caret = self.cursors[0].caret;
        let word = self.word_at(caret).map_or(caret, |word| word.start);
        Now {
            line: caret.line,
            column: self.text.units(caret),
            before: self.text.line(caret.line)[..caret.at].to_owned(),
            word: self.text.units(word),
        }
    }

    /// Whether the cursor is where suggestions come by themselves: at the end of a word, or after its first letter.
    fn is_in_new_word(&self) -> bool {
        let caret = self.cursors[0].caret;
        let Some(word) = self.word_at(caret) else { return false };
        let first = self.text.line(caret.line)[word.start.at..]
            .chars()
            .next()
            .map_or(0, char::len_utf8);
        (word.end == caret || word.start.at + first == caret.at) && !is_number(&self.text.slice(word))
    }

    fn ask(&mut self, ask: Ask) {
        let shown = self
            .suggest
            .offer
            .take()
            .filter(|_| ask.again)
            .and_then(|offer| offer.shown);
        let caret = self.cursors[0].caret;
        let word = self.word_at(caret).unwrap_or(caret..caret);
        let line = self.text.line(caret.line);
        self.suggest.asked += 1;
        let wanted = SuggestionsWanted {
            id: self.suggest.asked,
            place: caret,
            reason: ask.reason,
        };
        let asks = ask.from.app && self.suggest.settings.app && self.snippet_choice().is_none();
        self.suggest.offer = Some(Offer {
            auto: ask.auto,
            reason: ask.reason,
            from: ask.from,
            kept: ask.kept,
            began: self.now(),
            asked: Asked {
                line: caret.line,
                text: line.to_owned(),
                at: caret.at,
                word: word.start.at..word.end.at,
            },
            after: units(&line[caret.at..]),
            wanted: asks.then_some(wanted),
            old: shown.is_some(),
            shown,
            incomplete: false,
            version: self.version,
            at: self.selections(),
        });
        if !asks {
            self.offer_all(Vec::new(), Suggested::All);
        }
    }

    /// Offers what the app gave, with what there is besides.
    fn offer_all(&mut self, all: Vec<Suggestion>, given: Suggested) {
        let Some(mut offer) = self.suggest.offer.take() else {
            return;
        };
        let asked = &offer.asked;
        let kept = std::mem::take(&mut offer.kept);
        let items = |all: Vec<Suggestion>, source| {
            let all = all
                .into_iter()
                .filter_map(move |suggestion| Item::new(suggestion, source, asked));
            all.collect::<Vec<_>>()
        };
        let (mut all, mut has_more) = (items(all, Source::App), false);
        let mut of: [Vec<Item>; 4] = Default::default();
        for item in kept.items {
            of[item.source as usize].push(item);
        }
        let [mut app, mut words, mut snippets, mut choice] = of;
        if offer.from.snippets && snippets.is_empty() && self.suggest.settings.snippets {
            snippets = items(self.snippets_for(asked, offer.reason), Source::Snippets);
        }
        if self.snippet_choice().is_some() {
            if offer.from.choice && choice.is_empty() {
                choice = items(self.choices(), Source::Choice);
            }
            (app, words) = (Vec::new(), Vec::new());
        } else {
            choice.clear();
            has_more = if app.is_empty() {
                app.append(&mut all);
                given == Suggested::Part && !app.is_empty()
            } else {
                kept.incomplete
            };
            if !app.is_empty() {
                words.clear();
            } else if offer.from.words && words.is_empty() && self.suggest.settings.words {
                words = items(self.words_for(asked), Source::Words);
            }
        }
        let mut all = snippets;
        all.extend(app.into_iter().chain(words).chain(choice));
        crate::code::suggest::sort(&mut all);
        let now = self.now();
        let moved = now.column as isize - offer.began.column as isize;
        offer.wanted = None;
        offer.incomplete = has_more;
        offer.old = false;
        offer.shown = Some(Shown {
            list: List::new(all, offer.began.column, &now.before, moved),
            chosen: 0,
            frozen: false,
        });
        self.suggest.offer = Some(offer);
        self.follow_cursor();
    }

    /// Takes what's offered to ask for some of it again.
    fn keep(&mut self, keeps: impl Fn(Source) -> bool) -> Kept {
        let Some(offer) = &mut self.suggest.offer else {
            return Kept::default();
        };
        let Some(shown) = offer.shown.as_ref().filter(|_| !offer.old) else {
            return Kept::default();
        };
        let items = shown.list.items().iter().filter(|item| keeps(item.source));
        Kept {
            items: items.cloned().collect(),
            incomplete: offer.incomplete,
        }
    }

    /// Goes by where the cursor is now: what's in the list, whether there's to be another, or none.
    fn follow_cursor(&mut self) {
        let now = self.now();
        let in_new_word = self.is_in_new_word();
        let Some(offer) = &mut self.suggest.offer else { return };
        let (began, auto) = (&offer.began, offer.auto);
        let again = |from, kept, reason| Ask {
            from,
            kept,
            again: true,
            ..Ask::new(auto, reason)
        };
        if now.line != began.line || now.indentation() != began.indentation() {
            self.suggest.offer = None;
            return;
        }
        if now.column < began.column {
            if now.has_word() {
                self.ask(again(From::ALL, Kept::default(), SuggestReason::Typing));
            } else {
                self.suggest.offer = None;
            }
            return;
        }
        let waits = offer.old || offer.shown.is_none();
        if waits {
            return self.followed();
        }
        if now.has_word() && now.word > began.word {
            if in_new_word {
                let kept = self.keep(|_| true);
                let has = |source| !kept.items.iter().any(|item| item.source == source);
                let from = From {
                    app: has(Source::App),
                    words: has(Source::Words),
                    snippets: has(Source::Snippets),
                    choice: has(Source::Choice),
                };
                return self.ask(again(from, kept, SuggestReason::Typing));
            }
            return self.followed();
        }
        if now.column > began.column && offer.incomplete && now.has_word() {
            let kept = self.keep(|source| source != Source::App);
            let from = From {
                app: true,
                ..From::default()
            };
            return self.ask(again(from, kept, SuggestReason::Incomplete));
        }
        let column = began.column;
        let Some(shown) = &mut offer.shown else { return };
        let (before, moved) = shown.list.line();
        let old = (before.to_owned(), moved);
        shown.list.set_line(&now.before, now.column as isize - column as isize);
        let mut frozen = false;
        if shown.list.len() == 0 {
            if in_new_word && column < now.word {
                return self.ask(again(From::ALL, Kept::default(), SuggestReason::Typing));
            }
            if auto {
                self.suggest.offer = None;
                return;
            }
            shown.list.set_line(&old.0, old.1);
            frozen = shown.list.len() > 0;
            if frozen && !now.has_word() {
                self.suggest.offer = None;
                return;
            }
        }
        if !frozen {
            shown.chosen = shown.list.first_choice();
        }
        shown.frozen = frozen;
        self.followed();
    }

    /// The list goes with the text and the cursors as they are.
    fn followed(&mut self) {
        let (version, at) = (self.version, self.selections());
        if let Some(offer) = &mut self.suggest.offer {
            (offer.version, offer.at) = (version, at);
        }
    }

    /// Has the list follow what was typed or deleted with the main cursor at `before`. `typed` is what was typed.
    pub(super) fn suggest_after(&mut self, before: Selection, typed: &str) {
        let now = self.cursors[0].selection();
        if !now.is_empty() {
            self.suggest.offer = None;
        } else {
            let asked = self.suggest.asked;
            self.follow_cursor();
            let went_on = before.end() <= now.caret || (before.start() <= now.caret && now.caret <= before.end());
            if self.suggest.offer.is_none() && self.suggest.asked == asked && went_on {
                self.suggest_as_typed();
            }
            if let Some(c) = typed.chars().next_back() {
                self.suggest_after_character(c);
            }
        }
        self.offer_choice();
    }

    fn suggest_as_typed(&mut self) {
        if !self.suggest.settings.as_typed || !self.is_in_new_word() {
            return;
        }
        let Place { line, at } = self.cursors[0].caret;
        let last = self.text.line(line)[..at].chars().next_back().map_or(0, char::len_utf8);
        let kind = self.colors.kind(&self.text, Place::new(line, at - last));
        if !matches!(kind, Kind::Comment | Kind::Text) {
            self.ask(Ask::new(true, SuggestReason::Typing));
        }
    }

    fn suggest_after_character(&mut self, c: char) {
        let settings = &self.suggest.settings;
        if !settings.app || !settings.characters.contains(c) || self.is_in_new_word() {
            return;
        }
        let kept = self.keep(|source| !matches!(source, Source::App | Source::Snippets));
        let has_list = self
            .suggest
            .offer
            .as_ref()
            .is_some_and(|offer| !offer.old && offer.shown.is_some());
        self.ask(Ask {
            from: From {
                app: true,
                snippets: true,
                ..From::default()
            },
            kept,
            again: has_list,
            ..Ask::new(true, SuggestReason::Character(c))
        });
    }

    /// Has the list follow what a key did, other than type. `before` is the text's version and the cursors before it. `steps`
    /// says that it takes the cursor somewhere by itself, rather than by words.
    pub(super) fn suggest_after_command(&mut self, command: Command, before: (u64, Vec<Selection>), steps: bool) {
        if command == Command::DeleteLeft {
            return self.suggest_after(before.1[0], "");
        }
        self.suggest_after_change(before, steps);
    }

    /// Has the list follow what was done, which closes it when that took the cursor elsewhere.
    pub(super) fn suggest_after_change(&mut self, before: (u64, Vec<Selection>), steps: bool) {
        let selections = self.selections();
        let moved = before.1 != selections;
        if moved && !(steps && selections[0].is_empty()) {
            self.suggest.offer = None;
        } else if moved || before.0 != self.version {
            self.follow_cursor();
        }
        self.offer_choice();
    }

    /// Offers the texts that the snippet's place has, when it has just been gone to.
    pub(super) fn offer_choice(&mut self) {
        let choice = self.snippet_choice().map(|choice| choice.options.clone());
        let is_same = match (&choice, &self.suggest.choice) {
            (Some(now), Some(was)) => Arc::ptr_eq(now, was),
            (now, was) => now.is_none() && was.is_none(),
        };
        if is_same {
            return;
        }
        let has = choice.is_some();
        self.suggest.choice = choice;
        if has {
            let from = From {
                choice: true,
                ..From::default()
            };
            self.ask(Ask {
                from,
                ..Ask::new(false, SuggestReason::Command)
            });
        } else if let Some(auto) = self.offer().map(|offer| offer.auto) {
            // What was listed for the place isn't to be had after it, but there may be something else.
            self.ask(Ask {
                again: true,
                ..Ask::new(auto, SuggestReason::Typing)
            });
        }
    }

    /// Does what a key does to the list, if it's that.
    pub(super) fn run_in_list(&mut self, command: Command) -> bool {
        use Command as C;
        match command {
            C::TriggerSuggest if self.is_suggesting() => {}
            C::TriggerSuggest => self.ask(Ask::new(false, SuggestReason::Command)),
            C::AcceptSelectedSuggestion => self.take_suggestion(false, false),
            C::AcceptAlternativeSelectedSuggestion => self.take_suggestion(true, false),
            C::HideSuggestions => self.suggest.offer = None,
            C::ToggleSuggestionDetails => self.suggest.details = !self.suggest.details,
            C::SelectNextSuggestion => self.go_in_list(|row, count| (row + 1) % count),
            C::SelectPreviousSuggestion => self.go_in_list(|row, count| (row + count - 1) % count),
            C::SelectNextPageSuggestion => self.go_in_list(|row, count| (row + PAGE).min(count - 1)),
            C::SelectPreviousPageSuggestion => self.go_in_list(|row, _| row.saturating_sub(PAGE)),
            C::SelectFirstSuggestion => self.go_in_list(|_, _| 0),
            C::SelectLastSuggestion => self.go_in_list(|_, count| count - 1),
            _ => return false,
        }
        true
    }

    fn go_in_list(&mut self, to: impl FnOnce(usize, usize) -> usize) {
        if let Some(shown) = self.shown_mut().filter(|shown| shown.list.len() > 0) {
            shown.chosen = to(shown.chosen, shown.list.len());
        }
    }

    /// Takes the chosen one when what's typed next says so, before it's typed.
    pub(super) fn take_before_typing(&mut self, typed: &str) {
        let Some(c) = typed.chars().next_back() else { return };
        self.type_after_taken();
        let takes = |chosen: &Suggestion| chosen.commit_characters.contains(c);
        if !self.suggestions_are_frozen() && self.chosen_suggestion().is_some_and(takes) {
            self.take_suggestion(false, true);
        }
    }

    /// Puts the chosen one in the text. A `wide` one takes the rest of the word with it. `types_on` has it undone with what's
    /// typed next.
    fn take_suggestion(&mut self, wide: bool, types_on: bool) {
        let chosen = self.shown().and_then(|shown| shown.list.get(shown.chosen)).cloned();
        let (Some(item), Some(offer)) = (chosen, self.suggest.offer.take()) else {
            return;
        };
        self.stop();
        let caret = self.cursors[0].caret;
        let after = units(&self.text.line(caret.line)[caret.at..]);
        let before = (self.text.units(caret)).saturating_sub(item.start);
        let after = (item.ends[usize::from(wide)] + after).saturating_sub(item.column + offer.after);
        self.edit_besides(&item, caret);
        let asks = self.lacks_details(&item) && item.suggestion.edits.is_empty();
        if asks {
            self.ask_later(&item, caret, types_on);
        }
        let text = if item.suggestion.is_snippet {
            item.text().to_owned()
        } else {
            sources::escaped(item.text())
        };
        let putting = Putting {
            before,
            after,
            indents: !item.suggestion.keeps_indentation,
            from_file: item.source == Source::Snippets,
        };
        self.put_snippet(&text, putting);
        if !types_on && !asks {
            self.stop();
        }
        self.settle();
        match item.suggestion.then {
            Some(Command::TriggerSuggest) => self.ask(Ask::new(true, SuggestReason::Command)),
            Some(command) => self.run(command),
            None => self.offer_choice(),
        }
    }

    /// Has the app say what else changes for an item that's put in the text before that's known.
    fn ask_later(&mut self, item: &Item, caret: Place, types_on: bool) {
        let (id, question) = match item.more {
            More::Asked(id) => (id, None),
            _ => {
                let question = self.asking.question(caret, AppAsk::Suggestion(item.suggestion.id));
                (question.id, Some(question))
            }
        };
        self.suggest.taken.push(Taken {
            id,
            question,
            changed: None,
            typed: false,
            types_on,
        });
    }

    /// Makes the edits of one that was taken before they were known. They're for the text as it was then, so they're only
    /// made before everything that changed since.
    fn edit_later(&mut self, taken: &Taken, edits: Vec<Edit>) -> Change {
        let moved = |edit: &Edit| taken.changed.is_some_and(|changed| changed < edit.range.start);
        if edits.is_empty() || edits.iter().any(moved) {
            return Change::Unchanged;
        }
        let Some(edits) = self.ordered(edits) else {
            return Change::Failed(SetError::Invalid);
        };
        if taken.typed {
            self.stop();
        }
        let changed = self.replace_all(edits, After::Grown);
        if taken.typed || !taken.types_on {
            self.stop();
        }
        self.settle();
        match changed {
            true => Change::Changed,
            false => Change::Unchanged,
        }
    }

    /// The text changed, for those that were taken before that.
    pub(super) fn edit_after_taken(&mut self, edits: &[Edit]) {
        let first = edits.iter().map(|edit| edit.range.end).min();
        for taken in &mut self.suggest.taken {
            taken.changed = taken.changed.into_iter().chain(first).min();
        }
    }

    /// What was taken is gone from the text, or nobody says more about it.
    pub(super) fn forget_taken(&mut self) {
        self.suggest.taken.clear();
    }

    /// Something is about to be typed, which one undo takes back without what was taken before it.
    fn type_after_taken(&mut self) {
        let mut stops = false;
        for taken in &mut self.suggest.taken {
            stops |= !std::mem::replace(&mut taken.typed, true) && !taken.types_on;
        }
        if stops {
            self.stop();
        }
    }

    /// Makes the edits that an item has besides its text. Those that are over each other aren't made.
    fn edit_besides(&mut self, item: &Item, caret: Place) {
        // Those after the cursor were given for where it was when they were asked for.
        let was = self.text.at_units(caret.line, item.column).at;
        let moved = |place: Place| match place.line == caret.line {
            true => Place::new(place.line, (place.at + caret.at).saturating_sub(was)),
            false => place,
        };
        let edits = item.suggestion.edits.iter().map(|edit| {
            let Edit { range, text } = edit.clone();
            if range.start.line == caret.line && range.start.at > was {
                Edit::new(moved(range.start)..moved(range.end), text)
            } else {
                Edit::new(range, text)
            }
        });
        if let Some(edits) = self
            .ordered(edits.collect::<Vec<_>>())
            .filter(|edits| !edits.is_empty())
        {
            self.replace_all(edits, After::Grown);
        }
    }
}

#[cfg(test)]
mod tests;
