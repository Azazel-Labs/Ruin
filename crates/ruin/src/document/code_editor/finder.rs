//! The find box: VS Code's own, over the top right of the text. It's made when it's first opened.
//!
//! [`Editor`] has all of its state, so what opens it, such as a key or an app, needs no page. The fields are text fields
//! like any other: what's typed in them goes to the editor at once, and what the editor looks for goes back to them with
//! the next update.

use super::*;
use crate::code::{Command, Find};
use crate::document::focus::FocusFrom;
use crate::document::{KeyOutcome, User};

/// More than this many matches aren't counted.
const MANY: usize = 19_999;

/// What a button does, by its place in [`BUTTONS`].
struct Button {
    /// `None` shows the field for the replacement, or hides it.
    command: Option<Command>,
    label: &'static str,
    /// What's in it: letters, or the lines of a picture on a grid of 16 by 16.
    face: &'static str,
    /// It's on or off.
    option: bool,
}

const fn option(command: Command, label: &'static str, face: &'static str) -> Button {
    Button {
        command: Some(command),
        label,
        face,
        option: true,
    }
}

const fn push(command: Command, label: &'static str, face: &'static str) -> Button {
    Button {
        command: Some(command),
        label,
        face,
        option: false,
    }
}

const SHOW_REPLACE: usize = 0;
const CASE: usize = 1;
const WORDS: usize = 2;
const REGEX: usize = 3;
const KEEP_CASE: usize = 4;
const PREVIOUS: usize = 5;
const NEXT: usize = 6;
const WITHIN: usize = 7;
const REPLACE: usize = 8;
const REPLACE_ALL: usize = 9;
const CLOSE: usize = 10;

const BUTTONS: [Button; 11] = [
    Button {
        command: None,
        label: "Toggle Replace",
        face: r#"<path d="M6 4l4 4-4 4"/>"#,
        option: false,
    },
    option(Command::ToggleFindCaseSensitive, "Match Case", "Aa"),
    option(Command::ToggleFindWholeWord, "Match Whole Word", "<u>ab</u>"),
    option(Command::ToggleFindRegex, "Use Regular Expression", ".*"),
    option(Command::TogglePreserveCase, "Preserve Case", "AB"),
    push(
        Command::PreviousMatchFind,
        "Previous Match",
        r#"<path d="M8 13V3M4 7l4-4 4 4"/>"#,
    ),
    push(
        Command::NextMatchFind,
        "Next Match",
        r#"<path d="M8 3v10M4 9l4 4 4-4"/>"#,
    ),
    option(
        Command::ToggleFindInSelection,
        "Find in Selection",
        r#"<path d="M2.5 4h11M2.5 8h7M2.5 12h4"/>"#,
    ),
    push(
        Command::ReplaceOne,
        "Replace",
        r#"<path d="M3 3.5h6a3 3 0 0 1 3 3V12M9 9.5l3 3 3-3"/>"#,
    ),
    push(
        Command::ReplaceAll,
        "Replace All",
        r#"<path d="M2 2.5h7a3 3 0 0 1 3 3V12M9 9.5l3 3 3-3M2 6.5h5M2 10.5h5"/>"#,
    ),
    push(Command::CloseFind, "Close", r#"<path d="M3.5 3.5l9 9M12.5 3.5l-9 9"/>"#),
];

/// The box of one editor.
pub(super) struct FindBox {
    root: NodeId,
    /// The fields for what's looked for and for what goes in its place, and the text that each had last.
    fields: [(NodeId, String); 2],
    count: NodeId,
    wrong: NodeId,
    buttons: [NodeId; BUTTONS.len()],
}

/// Which part of an editor someone is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum In {
    Text,
    Find,
    Replacement,
    /// Something else in the find box.
    Box,
    /// The box that says what something is.
    Hover,
    /// The field for another name.
    Rename,
}

/// The markup of a find box. Tab goes through it in this order, which has the two fields one after the other.
fn markup() -> String {
    let button = |i: usize| {
        let Button {
            label, face, option, ..
        } = &BUTTONS[i];
        let role = if *option { "checkbox" } else { "button" };
        let face = if face.starts_with("<path") {
            format!(r#"<svg viewBox="0 0 16 16" aria-hidden="true">{face}</svg>"#)
        } else {
            (*face).to_owned()
        };
        format!(r#"<ruin-code-button role="{role}" tabindex="0" aria-label="{label}">{face}</ruin-code-button>"#)
    };
    let group = |tag: &str, buttons: Range<usize>| {
        let all: String = buttons.map(button).collect();
        format!("<{tag}>{all}</{tag}>")
    };
    let field = |tag: &str, label: &str| {
        format!(
            r#"<{tag}><textarea rows="1" aria-label="{label}" placeholder="{label}" spellcheck="false"></textarea></{tag}>"#
        )
    };
    [
        r#"<ruin-code-finder role="dialog" aria-label="Find / Replace">"#,
        &button(SHOW_REPLACE),
        &field("ruin-code-find", "Find"),
        &field("ruin-code-replace", "Replace"),
        &group("ruin-code-find-options", CASE..KEEP_CASE),
        &group("ruin-code-replace-options", KEEP_CASE..PREVIOUS),
        r#"<ruin-code-count role="status"></ruin-code-count>"#,
        &group("ruin-code-find-buttons", PREVIOUS..REPLACE),
        &group("ruin-code-replace-buttons", REPLACE..CLOSE),
        &group("ruin-code-close", CLOSE..CLOSE + 1),
        r#"<ruin-code-wrong role="alert"></ruin-code-wrong>"#,
        "</ruin-code-finder>",
    ]
    .concat()
}

impl Document {
    fn make_find_box(&mut self, editor: NodeId) -> Option<FindBox> {
        let root = self.insert_own(editor, &markup())?;
        let parts: Vec<NodeId> = self.tree.descendants(root).collect();
        let all = |tag: &str| -> Vec<NodeId> {
            let has = |&n: &NodeId| self.tag_name(n) == Some(tag);
            parts.iter().copied().filter(has).collect()
        };
        let &[find, replacement] = &all("textarea")[..] else {
            return None;
        };
        Some(FindBox {
            root,
            fields: [find, replacement].map(|field| (field, String::new())),
            count: *all("ruin-code-count").first()?,
            wrong: *all("ruin-code-wrong").first()?,
            buttons: all("ruin-code-button").try_into().ok()?,
        })
    }

    /// Has the find box show what its editor looks for and what it found. Says whether that changed anything.
    pub(super) fn sync_find_box(&mut self, view: &mut View) -> bool {
        let open = view.editor.is_finding();
        if view.find_box.is_none() {
            if !open {
                return false;
            }
            view.find_box = self.make_find_box(view.node);
        }
        let Some(find_box) = &mut view.find_box else {
            return false;
        };
        let mut changed = self.set_class(find_box.root, "on", open).changed();
        let beside = (view.minimap.takes() > 0.0).then(|| format!("--ruin-code-beside: {}px", view.minimap.takes()));
        changed |= self.set_attr(find_box.root, "style", beside.as_deref()).changed();
        if !open {
            return changed;
        }
        let editor = &mut view.editor;
        let read_only = self.attr(view.node, "readonly").is_some();
        let replaces = editor.is_replacing() && !read_only;
        changed |= self.set_class(find_box.root, "replaces", replaces).changed();
        changed |= self.set_class(find_box.root, "readonly", read_only).changed();
        let find = editor.find().clone();
        for ((field, had), text) in find_box.fields.iter_mut().zip([&find.text, &find.replacement]) {
            if had != text {
                had.clone_from(text);
                changed |= self.set_value(*field, text).changed();
            }
        }
        let count = editor.matches().len();
        let current = editor.current_match();
        let wrong = editor.find_error().unwrap_or("").to_owned();
        let within = !editor.find_within().is_empty();
        let selected = editor.selections().iter().any(|s| !s.is_empty());
        let text = match (count, current) {
            (0, _) => "No results".to_owned(),
            (_, current) => {
                let current = current.map_or("?".to_owned(), |i| (i + 1).to_string());
                let more = if count >= MANY { "+" } else { "" };
                format!("{current} of {count}{more}")
            }
        };
        changed |= self.set_text(find_box.count, &text).changed();
        let none = count == 0 && !find.text.is_empty();
        changed |= self.set_class(find_box.count, "none", none).changed();
        changed |= self.set_text(find_box.wrong, &wrong).changed();
        changed |= self.set_class(find_box.wrong, "on", !wrong.is_empty()).changed();
        let invalid = (!wrong.is_empty()).then_some("true");
        changed |= self.set_attr(find_box.fields[0].0, "aria-invalid", invalid).changed();
        let yes = |so: bool| if so { "true" } else { "false" };
        let expanded = Some(yes(replaces));
        changed |= (self.set_attr(find_box.buttons[SHOW_REPLACE], "aria-expanded", expanded)).changed();
        for (i, on) in [
            (CASE, find.match_case),
            (WORDS, find.whole_words),
            (REGEX, find.regex),
            (KEEP_CASE, find.keep_case),
            (WITHIN, within),
        ] {
            changed |= (self.set_attr(find_box.buttons[i], "aria-checked", Some(yes(on)))).changed();
        }
        for (i, off) in [
            (PREVIOUS, count == 0),
            (NEXT, count == 0),
            (WITHIN, !within && !selected),
            (REPLACE, find.text.is_empty()),
            (REPLACE_ALL, find.text.is_empty()),
        ] {
            let disabled = off.then_some("true");
            changed |= (self.set_attr(find_box.buttons[i], "aria-disabled", disabled)).changed();
        }
        changed
    }

    /// What someone typed in a field, which may be one of a find box's: its editor looks for that. Or it's for another name.
    pub(in crate::document) fn code_field_changed(&mut self, field: NodeId) {
        if self.rename_changed(field) {
            return;
        }
        let list = self.code.list.iter().enumerate();
        let found = list.filter_map(|(i, view)| Some((i, view.find_box.as_ref()?)));
        let at = |f: &FindBox| f.fields.iter().position(|f| f.0 == field);
        let Some((i, which)) = found.filter_map(|(i, f)| Some((i, at(f)?))).next() else {
            return;
        };
        let value = self.value(field).unwrap_or("").to_owned();
        let view = &mut self.code.list[i];
        if let Some(find_box) = &mut view.find_box {
            find_box.fields[which].1.clone_from(&value);
        }
        let find = view.editor.find().clone();
        if which == 1 {
            let replacement = value;
            view.editor.set_find(Find { replacement, ..find });
        } else if find.text != value {
            view.editor.find_as_typed(Find { text: value, ..find });
            view.reveal = Some(Reveal::Middle);
        }
    }

    /// Which code editor `node` is in the find box of.
    fn find_box_of(&self, node: NodeId) -> Option<usize> {
        let has = |v: &View| v.find_box.as_ref().is_some_and(|f| self.tree.is_inside(node, f.root));
        self.code.list.iter().position(has)
    }

    /// The find box of the code editor `node`, while it's open.
    pub(in crate::document) fn open_find_box(&self, node: NodeId) -> Option<NodeId> {
        let view = self.code_view_of(node)?;
        view.find_box
            .as_ref()
            .filter(|_| view.editor.is_finding())
            .map(|f| f.root)
    }

    pub(super) fn is_in_find_box(&self, node: NodeId) -> bool {
        self.find_box_of(node).is_some()
    }

    /// The code editor whose find box `user` is in, and where in it.
    pub(super) fn finding_code(&self, user: User) -> Option<(usize, In)> {
        let node = self.focused(user)?;
        let i = self.find_box_of(node)?;
        let fields = &self.code.list[i].find_box.as_ref()?.fields;
        let place = match fields.iter().position(|f| f.0 == node) {
            Some(0) => In::Find,
            Some(_) => In::Replacement,
            None => In::Box,
        };
        Some((i, place))
    }

    /// What an app hears of someone who typed in a find box, or another name: that something happened in the editor, as the field isn't one it
    /// knows of.
    pub(in crate::document) fn code_outcome(&self, outcome: KeyOutcome) -> KeyOutcome {
        use KeyOutcome as O;
        let (O::Edited(node) | O::Caret(node) | O::Copied(node) | O::Cut(node)) = outcome else {
            return outcome;
        };
        let Some(i) = self.find_box_of(node).or_else(|| self.rename_box_of(node)) else {
            return outcome;
        };
        let editor = self.code.list[i].node;
        match outcome {
            O::Copied(_) => O::Copied(editor),
            O::Cut(_) => O::Cut(editor),
            _ => O::Caret(editor),
        }
    }

    /// What keeps or takes the focus when `hit` is pressed in a find box: its buttons and what's around them leave it where it
    /// is in the editor. `None` when that's for the page to say.
    pub(in crate::document) fn find_box_focus(&self, user: User, hit: NodeId) -> Option<NodeId> {
        let view = &self.code.list[self.find_box_of(hit)?];
        let fields = &view.find_box.as_ref()?.fields;
        if fields.iter().any(|f| self.tree.is_inside(hit, f.0)) {
            return None;
        }
        let here = self.focused(user).filter(|&n| self.tree.is_inside(n, view.node));
        Some(here.unwrap_or(fields[0].0))
    }

    /// Presses `node` when it's a button of a find box.
    pub(in crate::document) fn press_find_button(&mut self, user: User, node: NodeId) -> Option<KeyOutcome> {
        let i = self.find_box_of(node)?;
        let button = (self.code.list[i].find_box.as_ref()?.buttons.iter()).position(|&b| b == node)?;
        if self.attr(node, "aria-disabled").is_some() {
            return Some(KeyOutcome::Pressed);
        }
        if let Some(command) = BUTTONS[button].command {
            return Some(self.run_in_code(user, i, command));
        }
        let view = &mut self.code.list[i];
        let shows = !view.editor.is_replacing();
        view.editor.show_replacement(shows);
        if !shows
            && self
                .finding_code(user)
                .is_some_and(|(_, place)| place == In::Replacement)
        {
            self.focus_find_field(user, i, In::Find);
        }
        Some(KeyOutcome::Caret(self.code.list[i].node))
    }

    /// Puts `user` in one of an open find box's fields, with all that's in it selected.
    fn focus_find_field(&mut self, user: User, i: usize, place: In) {
        // The box may not be made yet, or have another text in it.
        let mut list = std::mem::take(&mut self.code.list);
        self.sync_find_box(&mut list[i]);
        self.code.list = list;
        let Some(find_box) = &self.code.list[i].find_box else {
            return;
        };
        let (field, text) = &find_box.fields[usize::from(place == In::Replacement)];
        let (field, end) = (*field, text.len());
        self.focus(user, Some(field), FocusFrom::Script);
        self.select(user, 0, end);
    }

    /// Runs a command in an editor for someone who is in its text or its find box, and puts them where it has them go on.
    pub(super) fn run_in_code(&mut self, user: User, i: usize, command: Command) -> KeyOutcome {
        use Command as C;
        let node = self.code.list[i].node;
        let read_only = self.code_is_read_only(i);
        if read_only && (command.edits() || command == C::StartFindReplace) {
            return match command {
                C::StartFindReplace | C::Undo | C::Redo | C::Rename | C::AcceptRename => KeyOutcome::Caret(node),
                _ => self.refuse_edit(i),
            };
        }
        let place = self.finding_code(user).filter(|f| f.0 == i).map(|f| f.1);
        if command == C::StartFindReplace {
            // What's looked for stays while someone is typing it.
            let editor = &mut self.code.list[i].editor;
            let seeds = place != Some(In::Find) && one_line(editor);
            editor.start_replace(seeds);
            let to = if seeds || place == Some(In::Find) {
                In::Replacement
            } else {
                In::Find
            };
            self.focus_find_field(user, i, to);
            return KeyOutcome::Caret(node);
        }
        let was = self.code.list[i].reveal;
        let outcome = self.in_code(i, |editor| editor.run(command));
        self.code.list[i].reveal = match command {
            C::StartFind
            | C::StartFindWithSelection
            | C::CloseFind
            | C::ToggleFindCaseSensitive
            | C::ToggleFindWholeWord
            | C::ToggleFindRegex
            | C::ToggleFindInSelection
            | C::TogglePreserveCase
            | C::SelectAllMatches
            | C::TriggerSuggest
            | C::HideSuggestions
            | C::ToggleSuggestionDetails
            | C::SelectNextSuggestion
            | C::SelectPreviousSuggestion
            | C::SelectNextPageSuggestion
            | C::SelectPreviousPageSuggestion
            | C::SelectFirstSuggestion
            | C::SelectLastSuggestion
            | C::CloseProblem
            | C::RevealDefinition
            | C::AcceptRename
            | C::CancelRename
            | C::LeaveMessage => was,
            C::NextMatchFind
            | C::PreviousMatchFind
            | C::NextSelectionMatchFind
            | C::PreviousSelectionMatchFind
            | C::ReplaceOne
            | C::NextProblem
            | C::PreviousProblem
            | C::NextProblemInFiles
            | C::PreviousProblemInFiles
            | C::AddSelectionToNextFindMatch
            | C::AddSelectionToPreviousFindMatch
            | C::MoveSelectionToNextFindMatch
            | C::MoveSelectionToPreviousFindMatch => Some(Reveal::Middle),
            _ => Some(Reveal::Near),
        };
        match command {
            C::StartFind => self.focus_find_field(user, i, In::Find),
            C::Rename => {
                self.ask_for_rename(user, i);
                self.sync_rename(i);
            }
            C::AcceptRename | C::CancelRename => {
                self.sync_rename(i);
            }
            C::CloseFind | C::SelectAllMatches if place.is_some() => {
                self.focus(user, Some(node), FocusFrom::Script);
            }
            _ => {}
        }
        outcome
    }

    /// A key that means something in every find box, for a host that sends only that.
    pub(super) fn find_box_action(&mut self, user: User, key: Key) -> Option<KeyOutcome> {
        let (i, place) = self.finding_code(user)?;
        let command = match (key, place) {
            (Key::Escape, _) => Command::CloseFind,
            (Key::Enter, In::Find) => Command::NextMatchFind,
            (Key::Enter, In::Replacement) => Command::ReplaceOne,
            (Key::Enter | Key::Space, In::Box) => {
                let node = self.focused(user)?;
                return self.press_find_button(user, node);
            }
            _ => return None,
        };
        Some(self.run_in_code(user, i, command))
    }
}

/// Whether what's selected is on one line, and something.
fn one_line(editor: &Editor) -> bool {
    let main = editor.selections()[0];
    !main.is_empty() && main.anchor.line == main.caret.line
}

/// The commands that are for the find box as much as for the text.
pub(super) fn is_for_finding(command: Command) -> bool {
    use Command as C;
    matches!(
        command,
        C::StartFind
            | C::StartFindWithSelection
            | C::StartFindReplace
            | C::NextMatchFind
            | C::PreviousMatchFind
            | C::NextSelectionMatchFind
            | C::PreviousSelectionMatchFind
            | C::CloseFind
            | C::ToggleFindCaseSensitive
            | C::ToggleFindWholeWord
            | C::ToggleFindRegex
            | C::ToggleFindInSelection
            | C::TogglePreserveCase
            | C::SelectAllMatches
            | C::ReplaceOne
            | C::ReplaceAll
            | C::AddSelectionToNextFindMatch
            | C::AddSelectionToPreviousFindMatch
            | C::MoveSelectionToNextFindMatch
            | C::MoveSelectionToPreviousFindMatch
            | C::SelectHighlights
            | C::NextProblem
            | C::PreviousProblem
            | C::NextProblemInFiles
            | C::PreviousProblemInFiles
            | C::CloseProblem
    )
}
