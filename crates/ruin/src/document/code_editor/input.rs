//! What people do in a code editor: keys, text, the clipboard and the pointer, each of which comes here from where a text
//! field's does.

use super::finder::{In, is_for_finding};
use super::*;
use crate::code::FoldWith;
use crate::code::{Act, Answers, Chord, Command, Context, Copied, Found, Keymap, Place, Press, SelectBy};
use crate::document::field::lines::Rows;
use crate::document::input::{action, types};
use crate::document::{Capitalize, InputMode, Key, KeyEvent, KeyOutcome, Platform, Response, TextInputHints, User};
use crate::layout::Rect;

/// How many lines a second a drag scrolls by past the editor's top or bottom, as in VS Code: when the pointer is at most so
/// many lines past it, at least so many, and that many times what's in view.
const DRAG_SPEEDS: [(f32, f32, f32); 3] = [(1.5, 30.0, 1.0), (3.0, 60.0, 2.0), (f32::INFINITY, 200.0, 7.0)];

/// What people are doing in an editor.
#[derive(Default)]
pub(super) struct Doing {
    /// The first of two keys, such as Ctrl+K, which the next one goes with.
    first: Option<Chord>,
    /// Tab goes to the next thing on the page rather than indent.
    tab_leaves: bool,
    /// What was last copied here: several cursors' texts go to as many again.
    copied: Option<Copied>,
    drag: Option<Drag>,
    /// Someone is in its text.
    pub(super) here: bool,
}

/// A press that the pointer goes on with.
#[derive(Clone, Copy)]
struct Drag {
    user: User,
    /// As [`Press`] has them.
    adds: bool,
    columns: bool,
    /// The line that was pressed on with the key for going to what's defined there.
    goes: Option<usize>,
    /// Where the pointer is.
    at: (f32, f32),
}

/// What's so for VS Code's conditions.
struct Now<'a> {
    place: In,
    finding: bool,
    read_only: bool,
    tab_leaves: bool,
    selected: bool,
    several: bool,
    /// Whether a snippet is being filled in, and whether it has a place after this one and before it.
    snippet: bool,
    goes: (bool, bool),
    /// Whether what's gone to there is one of a few words.
    picks: bool,
    /// Whether the box that says what's wrong is open.
    telling: bool,
    /// Whether the box that says what something is is open.
    hovering: bool,
    /// Whether a message is at the cursor, and whether the field for another name is open.
    said: bool,
    renaming: bool,
    answers: Answers,
    /// How many suggestions are listed. `None` with no list.
    suggested: Option<usize>,
    /// Whether what's said about the chosen one is open.
    detailed: bool,
    language: &'a str,
    platform: Platform,
}

impl Context for Now<'_> {
    fn value(&self, name: &str) -> &str {
        let so = match name {
            "editorFocus" | "inputFocus" => true,
            "editorTextFocus" | "textInputFocus" => self.place == In::Text,
            "findWidgetVisible" => self.finding,
            "findWidgetFocused" => matches!(self.place, In::Find | In::Replacement | In::Box),
            "editorHoverVisible" => self.hovering,
            "editorHoverFocused" => self.place == In::Hover,
            "findInputFocussed" => self.place == In::Find,
            "replaceInputFocussed" => self.place == In::Replacement,
            "editorReadonly" => self.read_only,
            "editorTabMovesFocus" => self.tab_leaves,
            "editorHasSelection" => self.selected,
            "editorHasMultipleSelections" => self.several,
            "inSnippetMode" => self.snippet,
            "hasNextTabstop" => self.goes.0,
            "hasPrevTabstop" => self.goes.1,
            "inSnippetChoice" => self.picks,
            "markersNavigationVisible" => self.telling,
            "messageVisible" => self.said,
            "renameInputVisible" => self.renaming,
            "editorHasDefinitionProvider" => self.answers.definitions,
            "editorHasRenameProvider" => self.answers.renames,
            "suggestWidgetVisible" => self.suggested.is_some(),
            "suggestWidgetHasFocusedSuggestion" => self.suggested > Some(0),
            "suggestWidgetMultipleSuggestions" => self.suggested > Some(1),
            "suggestWidgetDetailsVisible" => self.suggested > Some(0) && self.detailed,
            // As they are until someone changes VS Code's settings.
            "acceptSuggestionOnEnter" | "suggestionMakesTextEdit" => true,
            "isWindows" => self.platform == Platform::Windows,
            "isLinux" => matches!(self.platform, Platform::Linux | Platform::Kde),
            "isMac" => matches!(self.platform, Platform::MacOs | Platform::Ios),
            "editorLangId" => return self.language,
            _ => false,
        };
        if so { "true" } else { "" }
    }
}

/// What a key does to the editor's suggestions while they're listed, or to what's said of a problem or at the cursor, for a
/// host that says what keys do.
fn for_list(editor: &Editor, key: Key, shift: bool) -> Option<Command> {
    use Command as C;
    if !editor.is_suggesting() {
        return match key {
            Key::Escape if editor.notice().is_some() => Some(C::LeaveMessage),
            Key::Escape if editor.told().is_some() => Some(C::CloseProblem),
            _ => None,
        };
    }
    let count = editor.suggestion_count();
    match key {
        Key::Escape => Some(C::HideSuggestions),
        Key::Tab if shift && editor.is_in_snippet_choice() && editor.snippet_goes().1 => None,
        Key::Tab | Key::Enter if count > 0 && shift => Some(C::AcceptAlternativeSelectedSuggestion),
        Key::Tab | Key::Enter if count > 0 => Some(C::AcceptSelectedSuggestion),
        Key::Down if count > 1 && !shift => Some(C::SelectNextSuggestion),
        Key::Up if count > 1 && !shift => Some(C::SelectPreviousSuggestion),
        Key::PageDown if count > 1 && !shift => Some(C::SelectNextPageSuggestion),
        Key::PageUp if count > 1 && !shift => Some(C::SelectPreviousPageSuggestion),
        _ => None,
    }
}

/// Where a pointer is in an editor.
pub(super) struct Pointed {
    place: Place,
    column: usize,
    /// On the lines' numbers.
    pub(super) gutter: bool,
    /// How many lines past the editor's bottom it is, or above its top when that's less than 0.
    pub(super) outside: f32,
}

impl Pointed {
    pub(super) fn line(&self) -> usize {
        self.place.line
    }
}

impl Doing {
    /// What was being done with keys is over, as someone pressed on something.
    pub(super) fn leave_key(&mut self) {
        self.first = None;
    }
}

impl Document {
    /// The keys of the page's code editors, which are VS Code's own for this system otherwise.
    ///
    /// ```
    /// use ruin::code::Keymap;
    /// use ruin::document::{Document, Platform};
    ///
    /// let mut doc = Document::from_html("page", "<code-editor></code-editor>");
    /// let mut keys = Keymap::new(Platform::Linux);
    /// keys.add(r#"[{"key": "ctrl+d", "command": "editor.action.deleteLines"}]"#)?;
    /// doc.set_code_keys(keys);
    /// # Ok::<(), String>(())
    /// ```
    pub fn set_code_keys(&mut self, keys: Keymap) -> Change {
        self.code.keys = Some(keys);
        Change::Changed
    }

    /// Which of the code editors `user` is in.
    fn focused_code(&self, user: User) -> Option<usize> {
        let node = self.focused(user)?;
        self.code.list.iter().position(|v| v.node == node)
    }

    /// The code editor `user` is in.
    pub(in crate::document) fn typing_code(&self, user: User) -> Option<NodeId> {
        self.focused_code(user).map(|i| self.code.list[i].node)
    }

    pub(super) fn code_is_read_only(&self, i: usize) -> bool {
        self.attr(self.code.list[i].node, "readonly").is_some()
    }

    /// Does something to an editor, which comes into view, and says what that did.
    pub(super) fn in_code(&mut self, i: usize, act: impl FnOnce(&mut Editor)) -> KeyOutcome {
        let view = &mut self.code.list[i];
        let version = view.editor.version();
        act(&mut view.editor);
        view.reveal = Some(Reveal::Near);
        if view.editor.version() == version {
            KeyOutcome::Caret(view.node)
        } else {
            KeyOutcome::Edited(view.node)
        }
    }

    pub(super) fn code_platform(&self) -> Platform {
        self.platform().unwrap_or(if cfg!(target_vendor = "apple") {
            Platform::MacOs
        } else if cfg!(windows) {
            Platform::Windows
        } else {
            Platform::Linux
        })
    }

    /// A key that goes down in a code editor or its find box. `None` leaves it to the page.
    pub(in crate::document) fn code_key(&mut self, user: User, k: &KeyEvent<'_>) -> Option<Response> {
        let (i, place) = (self.focused_code(user).map(|i| (i, In::Text)))
            .or_else(|| self.finding_code(user))
            .or_else(|| self.hovering_code(user).map(|i| (i, In::Hover)))
            .or_else(|| self.renaming_code(user).map(|i| (i, In::Rename)))?;
        self.link_key(user, i, k);
        if !k.down
            || matches!(
                k.key,
                "Shift" | "Control" | "Alt" | "Meta" | "AltGraph" | "OS" | "Super"
            )
        {
            return None;
        }
        let read_only = self.code_is_read_only(i);
        let platform = self.code_platform();
        let view = &mut self.code.list[i];
        let first = view.doing.first.take();
        let tab_leaves = view.doing.tab_leaves;
        let selections = view.editor.selections();
        let now = Now {
            place,
            finding: view.editor.is_finding(),
            read_only,
            tab_leaves,
            selected: selections.iter().any(|s| !s.is_empty()),
            several: selections.len() > 1,
            snippet: view.editor.is_in_snippet(),
            goes: view.editor.snippet_goes(),
            picks: view.editor.is_in_snippet_choice(),
            telling: view.editor.told().is_some(),
            hovering: view.hover.is_open(),
            said: view.editor.notice().is_some(),
            renaming: view.editor.renaming().is_some(),
            answers: view.editor.answers(),
            suggested: view.editor.is_suggesting().then(|| view.editor.suggestion_count()),
            detailed: view.editor.has_suggestion_details(),
            language: view.editor.language().unwrap_or(""),
            platform,
        };
        let keys = self.code.keys.as_ref().unwrap_or_else(|| Keymap::usual(platform));
        // In the boxes the rest are their fields' own.
        let found = keys.find(first, k, &now).filter(|found| match found {
            Found::Act(Act::Run(Command::AcceptRename | Command::CancelRename)) => {
                matches!(place, In::Text | In::Rename)
            }
            Found::Act(Act::Run(command)) => place == In::Text || (place != In::Rename && is_for_finding(*command)),
            Found::Act(Act::HideHover | Act::ScrollHover(_)) => place == In::Hover,
            _ => place == In::Text,
        });
        let stays = match &found {
            Some(Found::First(_) | Found::Act(Act::ShowHover | Act::ScrollHover(_))) => true,
            // Tab goes through the box, and its button takes a key.
            None => place == In::Hover,
            _ => false,
        };
        let hid = !stays && self.code.list[i].hover.is_open();
        if !stays {
            self.close_hover(i);
        }
        if (found.is_some() || first.is_some()) && k.key.chars().nth(1).is_none() {
            // What it types comes after it, and isn't for the text.
            self.users[user.index()].access_key_down = true;
        }
        match found {
            Some(Found::First(chord)) => {
                self.code.list[i].doing.first = Some(chord);
                return Some(Response::taken(KeyOutcome::Pressed));
            }
            Some(Found::Act(act)) => return Some(Response::taken(self.act_in_code(user, i, act))),
            // The second key of two that do nothing together.
            None if first.is_some() => return Some(Response::taken(KeyOutcome::Pressed)),
            // It has done something.
            None if hid && k.key == "Escape" => return Some(Response::taken(KeyOutcome::Pressed)),
            None => {}
        }
        if place == In::Hover {
            return None;
        }
        if place != In::Text {
            // Enter goes to the next match, so a line break takes another key too.
            let breaks =
                k.key == "Enter" && (k.mods.ctrl || k.mods.meta) && matches!(place, In::Find | In::Replacement);
            return breaks.then(|| {
                self.insert_text(user, "\n");
                Response::taken(KeyOutcome::Caret(self.code.list[i].node))
            });
        }
        if types(k) {
            return Some(Response::over(true));
        }
        let (key, _) = action(k.key, k.code, k.mods)?;
        match key {
            Key::Tab | Key::Escape | Key::ContextMenu => None,
            Key::Enter | Key::Copy | Key::Cut | Key::Paste | Key::SelectAll => None,
            // One that means nothing here doesn't go to something else on the page.
            _ => Some(Response::over(true)),
        }
    }

    /// What a key means in a code editor for a host that sends only that, and for what a menu does by it.
    pub(in crate::document) fn code_action(&mut self, user: User, key: Key, shift: bool) -> Option<KeyOutcome> {
        use Command as C;
        let Some(i) = self.focused_code(user) else {
            return (self.hover_box_action(user, key))
                .or_else(|| self.rename_box_action(user, key))
                .or_else(|| self.find_box_action(user, key));
        };
        let hid = self.code.list[i].hover.is_open();
        self.close_hover(i);
        if let Some(command) = for_list(&self.code.list[i].editor, key, shift) {
            return Some(self.run_in_code(user, i, command));
        }
        if hid && key == Key::Escape {
            return Some(KeyOutcome::Pressed);
        }
        let changes = match key {
            Key::Copy => return Some(self.act_in_code(user, i, Act::Copy)),
            Key::Cut => return Some(self.act_in_code(user, i, Act::Cut)),
            Key::Paste => return Some(self.act_in_code(user, i, Act::Paste)),
            Key::Tab if self.code.list[i].doing.tab_leaves || self.code_is_read_only(i) => return None,
            Key::Tab => Some(if shift { C::Outdent } else { C::Tab }),
            Key::Backspace => Some(C::DeleteLeft),
            Key::BackspaceWord => Some(C::DeleteWordLeft),
            Key::Delete => Some(C::DeleteRight),
            Key::DeleteWord => Some(C::DeleteWordRight),
            _ => None,
        };
        if key == Key::Enter || changes.is_some() {
            if self.code_is_read_only(i) {
                return Some(self.refuse_edit(i));
            }
            return Some(self.in_code(i, |editor| match changes {
                Some(command) => editor.run(command),
                None => editor.type_text("\n"),
            }));
        }
        let (goes, selects) = match key {
            Key::Left => (C::CursorLeft, C::CursorLeftSelect),
            Key::Right => (C::CursorRight, C::CursorRightSelect),
            Key::Up => (C::CursorUp, C::CursorUpSelect),
            Key::Down => (C::CursorDown, C::CursorDownSelect),
            Key::WordLeft => (C::CursorWordLeft, C::CursorWordLeftSelect),
            Key::WordRight => (C::CursorWordEndRight, C::CursorWordEndRightSelect),
            Key::Home => (C::CursorHome, C::CursorHomeSelect),
            Key::End => (C::CursorEnd, C::CursorEndSelect),
            Key::PageUp => (C::CursorPageUp, C::CursorPageUpSelect),
            Key::PageDown => (C::CursorPageDown, C::CursorPageDownSelect),
            Key::SelectAll => (C::SelectAll, C::SelectAll),
            _ => return None,
        };
        Some(self.in_code(i, |editor| editor.run(if shift { selects } else { goes })))
    }

    fn act_in_code(&mut self, user: User, i: usize, act: Act) -> KeyOutcome {
        let node = self.code.list[i].node;
        match act {
            Act::Run(command) => return self.run_in_code(user, i, command),
            Act::Copy => {
                let copied = self.code.list[i].editor.copy();
                self.copy_code(i, copied);
                return KeyOutcome::Copied(node);
            }
            Act::Cut if self.code_is_read_only(i) => return self.refuse_edit(i),
            Act::Cut => {
                let view = &mut self.code.list[i];
                let copied = view.editor.cut();
                view.reveal = Some(Reveal::Near);
                self.copy_code(i, copied);
                return KeyOutcome::Cut(node);
            }
            Act::Paste if self.code_is_read_only(i) => return self.refuse_edit(i),
            Act::Paste => return self.paste_from_clipboard(user, node),
            Act::ScrollLines(lines) => self.scroll_code(i, f32::from(lines)),
            Act::ScrollPages(pages) => {
                let page = self.code.list[i].editor.page() as f32;
                self.scroll_code(i, f32::from(pages) * page);
            }
            Act::TabMovesFocus => {
                let doing = &mut self.code.list[i].doing;
                doing.tab_leaves = !doing.tab_leaves;
            }
            Act::ShowHover => self.show_code_hover(user, i),
            // That a key is pressed has hidden it.
            Act::HideHover | Act::Nothing => {}
            Act::ScrollHover(by) => self.scroll_code_hover(i, by),
        }
        KeyOutcome::Pressed
    }

    fn copy_code(&mut self, i: usize, copied: Copied) {
        self.input.copied.clear();
        self.input.copied.push_str(&copied.text);
        self.send_copied();
        self.code.list[i].doing.copied = Some(copied);
    }

    fn scroll_code(&mut self, i: usize, lines: f32) {
        let View { boxes, height, .. } = &self.code.list[i];
        let (scroll, by) = (boxes.scroll, lines * height);
        let (x, y) = self.media.scroll_offset(scroll);
        self.scroll_set(scroll, (x, y + by));
    }

    /// Text that `user` typed, when it's in a code editor.
    pub(in crate::document) fn type_in_code(&mut self, user: User, text: &str) -> Option<KeyOutcome> {
        let i = self.focused_code(user)?;
        let node = self.code.list[i].node;
        // What a key does besides text comes as the key.
        let control = |c: char| c.is_control() && !matches!(c, '\n' | '\r' | '\t');
        if text.is_empty() || text.chars().all(control) {
            return Some(KeyOutcome::Caret(node));
        }
        if self.code_is_read_only(i) {
            return Some(self.refuse_edit(i));
        }
        // Nobody types several lines at once: a host sends what's pasted that way.
        if text.contains(['\n', '\r']) {
            return self.paste_in_code(user, text);
        }
        Some(self.in_code(i, |editor| editor.type_text(&text.replace(control, ""))))
    }

    /// The clipboard's text, for the code editor that `user` is in.
    pub(in crate::document) fn paste_in_code(&mut self, user: User, text: &str) -> Option<KeyOutcome> {
        let i = self.focused_code(user)?;
        let node = self.code.list[i].node;
        if text.is_empty() {
            return Some(KeyOutcome::Caret(node));
        }
        if self.code_is_read_only(i) {
            return Some(self.refuse_edit(i));
        }
        let plain = |text: &str| text.replace('\r', "");
        let copied = self.code.list[i].doing.copied.clone();
        let copied = copied
            .filter(|c| plain(&c.text) == plain(text))
            .unwrap_or_else(|| text.into());
        Some(self.in_code(i, |editor| {
            editor.compose("", 0);
            editor.paste(&copied);
        }))
    }

    /// What an input method is composing, when `user` is in a code editor.
    pub(in crate::document) fn compose_in_code(
        &mut self,
        user: User,
        text: &str,
        caret: Option<usize>,
    ) -> Option<KeyOutcome> {
        let i = self.focused_code(user)?;
        if self.code_is_read_only(i) {
            self.refuse_edit(i);
            return Some(KeyOutcome::Ignored);
        }
        Some(self.in_code(i, |editor| editor.compose(text, caret.unwrap_or(text.len()))))
    }

    /// Takes back what `user` is composing in the code editor they're in.
    pub(in crate::document) fn end_compose_in_code(&mut self, user: User) {
        if let Some(i) = self.focused_code(user) {
            self.code.list[i].editor.compose("", 0);
        }
    }

    pub(in crate::document) fn composes_in_code(&self, user: User) -> bool {
        self.focused_code(user)
            .is_some_and(|i| !self.code.list[i].editor.composing().is_empty())
    }

    /// Undoes or does again what was last done in the code editor that `user` is in.
    pub(in crate::document) fn replay_code(&mut self, user: User, redo: bool) -> Option<KeyOutcome> {
        let i = self.focused_code(user)?;
        if self.code_is_read_only(i) {
            return Some(KeyOutcome::Caret(self.code.list[i].node));
        }
        let command = if redo { Command::Redo } else { Command::Undo };
        Some(self.in_code(i, |editor| editor.run(command)))
    }

    /// Whether there's something to undo, or to do again, in the code editor that `user` is in.
    pub(in crate::document) fn can_replay_code(&self, user: User, redo: bool) -> bool {
        let editor = self.focused_code(user).map(|i| &self.code.list[i].editor);
        editor.is_some_and(|e| if redo { e.can_redo() } else { e.can_undo() })
    }

    /// What an on-screen keyboard is told of a code editor.
    pub(in crate::document) fn code_input_hints(&self, node: NodeId) -> Option<TextInputHints> {
        self.own_code_editor(node).map(|_| TextInputHints {
            mode: InputMode::Text,
            enter: Default::default(),
            capitalize: Capitalize::None,
            autocorrect: false,
            multiline: true,
            secret: false,
        })
    }

    /// Where a code editor's main cursor was last drawn on the page.
    pub(in crate::document) fn code_caret_rect(&self, node: NodeId) -> Option<Rect> {
        let view = self.code.list.iter().find(|v| v.node == node)?;
        let caret = view.caret();
        let (frame, _) = self.current.as_ref()?;
        let row = view.rows.iter().find(|r| r.line == caret.line)?;
        let text = Rows::of(frame, row.node)?;
        let (x, top, h) = text.caret(caret.at.min(text.shown().len()));
        let pad = frame.layout.box_of(row.node)?.padding_box();
        self.drawn_from(row.node, Rect::new(pad.x + x, pad.y + top, 1.0, h))
    }

    /// The code editor at `target`, or the one that it's in the text of.
    pub(super) fn code_at(&self, target: Option<NodeId>) -> Option<usize> {
        let target = target.filter(|&t| !self.is_in_code_box(t))?;
        self.code.list.iter().position(|v| self.tree.is_inside(target, v.node))
    }

    /// Whether `node` is in one of the boxes that an editor shows over its text.
    pub(super) fn is_in_code_box(&self, node: NodeId) -> bool {
        self.is_in_find_box(node)
            || self.is_in_list_box(node)
            || self.is_in_problem_box(node)
            || self.hover_box_of(node).is_some()
            || self.rename_box_of(node).is_some()
            || self.is_in_message(node)
    }

    pub(super) fn point_in_code(&self, view: &View, (x, y): (f32, f32)) -> Option<Pointed> {
        let (_, tall) = self.code_view(view)?;
        let (_, down) = self.point_in(view.boxes.space, x, y)?;
        let (across, _) = self.point_in(view.boxes.text, x, y)?;
        let top = self.media.scroll_offset(view.boxes.scroll).1;
        let outside = if down < top {
            (down - top) / view.height
        } else {
            ((down - top - tall) / view.height).max(0.0)
        };
        let (lines, rows) = (view.editor.text().line_count(), view.editor.rows());
        let row = (down.clamp(top, top + tall - 1.0) / view.height) as usize;
        let (frame, _) = self.current.as_ref()?;
        let gutter = frame.layout.box_of(view.boxes.gutter)?.rect.w;
        let column = (across / rows::letter_width(lines, gutter)).round().max(0.0) as usize;
        let line = view.editor.line_on_row(row);
        let place = match view.rows.iter().find(|r| r.line == line) {
            // Under the last line.
            _ if row >= rows => view.editor.in_sight(view.editor.text().end()),
            Some(row) => Place::new(line, Rows::of(frame, row.node)?.byte_in_row(0, across)),
            // It was just scrolled to, and the next frame has it.
            None => {
                let text = view.editor.text().line(line);
                Place::new(line, text.char_indices().nth(column).map_or(text.len(), |(at, _)| at))
            }
        };
        let (beside, _) = self.point_in(view.boxes.gutter, x, y)?;
        Some(Pointed {
            place,
            column,
            gutter: beside < gutter,
            outside,
        })
    }

    /// A mouse's press on `target`, the `count`th at that place, when that's in a code editor.
    pub(in crate::document) fn press_code(
        &mut self,
        user: User,
        target: Option<NodeId>,
        at: (f32, f32),
        count: u8,
    ) -> Option<(NodeId, KeyOutcome)> {
        self.press_by_hover(target);
        let i = self.code_at(target)?;
        if let Some(out) = self.press_code_minimap(user, i, target?, at) {
            return Some((self.code.list[i].node, out));
        }
        if let Some(out) = self.press_heading(user, i, target?, at) {
            return Some((self.code.list[i].node, out));
        }
        let pointed = self.point_in_code(&self.code.list[i], at)?;
        if let Some(out) = self.press_fold(user, i, target, pointed.place.line) {
            return Some((self.code.list[i].node, out));
        }
        let held = self.modifiers(user);
        let alt = held.alt && !held.ctrl && !held.meta;
        let columns = alt && held.shift && count == 1 && !pointed.gutter;
        let press = Press {
            place: pointed.place,
            column: pointed.column,
            by: match count {
                _ if pointed.gutter => SelectBy::Line,
                3 => SelectBy::Line,
                2 => SelectBy::Word,
                _ => SelectBy::Character,
            },
            // The cursor that the third press is about came with the first.
            grows: held.shift || (alt && count == 3),
            adds: alt && !columns,
            columns,
        };
        let goes = (press
            == Press {
                place: pointed.place,
                column: pointed.column,
                ..Press::default()
            })
            && self.presses_link(user, i, target?, at);
        let out = self.in_code(i, |editor| editor.press(press));
        let view = &mut self.code.list[i];
        view.reveal = Some(Reveal::Pressed);
        view.doing.first = None;
        view.doing.drag = Some(Drag {
            user,
            adds: press.adds,
            columns,
            goes: goes.then_some(pointed.place.line),
            at,
        });
        Some((view.node, out))
    }

    /// A press on the arrow beside a line, or on what says after it that there's more, folds or unfolds it.
    fn press_fold(&mut self, user: User, i: usize, target: Option<NodeId>, line: usize) -> Option<KeyOutcome> {
        let target = target?;
        let held = self.modifiers(user);
        let view = &mut self.code.list[i];
        let arrows = view.rows.iter().filter_map(|row| row.arrow);
        if !arrows.chain(view.marks.more.iter().copied()).any(|n| n == target) {
            return None;
        }
        let with = match (held.alt, held.shift) {
            (true, _) => FoldWith::Others,
            (_, true) => FoldWith::Inside,
            _ => FoldWith::Alone,
        };
        view.editor.toggle_fold(line, with);
        view.doing.first = None;
        Some(KeyOutcome::Caret(view.node))
    }

    /// The press on code editor `node` following the pointer. `None` when it isn't one.
    pub(in crate::document) fn drag_code(&mut self, user: User, node: NodeId, at: (f32, f32)) -> Option<KeyOutcome> {
        let i = self.code.list.iter().position(|v| v.node == node)?;
        if let Some(out) = self.pull_code_minimap(user, i, at) {
            return Some(out);
        }
        let drag = self.code.list[i].doing.drag.as_mut().filter(|d| d.user == user)?;
        drag.at = at;
        let drag = *drag;
        let pointed = self.point_in_code(&self.code.list[i], at)?;
        // Past its edges the clock goes on with it.
        if pointed.outside != 0.0 {
            return Some(KeyOutcome::Caret(node));
        }
        Some(self.drag_code_to(i, drag, &pointed))
    }

    fn drag_code_to(&mut self, i: usize, drag: Drag, pointed: &Pointed) -> KeyOutcome {
        let press = Press {
            place: pointed.place,
            column: pointed.column,
            by: SelectBy::Character,
            grows: true,
            adds: drag.adds,
            columns: drag.columns,
        };
        let out = self.in_code(i, |editor| editor.press(press));
        self.code.list[i].reveal = Some(Reveal::Pressed);
        out
    }

    /// The press on code editor `node` ends. It does nothing when it isn't one.
    pub(in crate::document) fn release_code(&mut self, node: NodeId) {
        let Some(i) = self.code.list.iter().position(|v| v.node == node) else {
            return;
        };
        let view = &mut self.code.list[i];
        let drag = view.doing.drag.take();
        view.minimap.let_go();
        let Some((drag, line)) = drag.and_then(|drag| Some((drag, drag.goes?))) else {
            return;
        };
        // Someone who selected something, or went elsewhere with it, didn't click.
        let at = self.point_in_code(&self.code.list[i], drag.at);
        let clicked = self.code.list[i].editor.selections().iter().all(|s| s.is_empty());
        if clicked && at.is_some_and(|pointed| pointed.line() == line) {
            self.follow_link(i);
        }
    }

    /// A finger tapped `user`'s code editor: its cursor goes there, unless that's in the find box or the
    /// list of suggestions.
    pub(in crate::document) fn tap_code(&mut self, user: User, at: (f32, f32)) -> Option<KeyOutcome> {
        let i = self.focused_code(user)?;
        let target = self.hit_test(at.0, at.1);
        self.press_by_hover(target);
        if target.is_some_and(|n| self.is_in_code_box(n)) {
            return None;
        }
        if let Some(out) = target.and_then(|target| self.press_heading(user, i, target, at)) {
            return Some(out);
        }
        let pointed = self.point_in_code(&self.code.list[i], at)?;
        if let Some(out) = self.press_fold(user, i, target, pointed.place.line) {
            return Some(out);
        }
        let press = Press {
            place: pointed.place,
            column: pointed.column,
            ..Press::default()
        };
        let out = self.in_code(i, |editor| editor.press(press));
        self.code.list[i].reveal = Some(Reveal::Pressed);
        Some(out)
    }

    /// Whether a code editor's text is being selected, which may scroll it.
    pub(in crate::document) fn dragging_code(&self) -> bool {
        self.code.list.iter().any(|v| v.doing.drag.is_some())
    }

    /// Scrolls the code editors whose text is being selected past their top or bottom, `dt` seconds of it.
    pub(in crate::document) fn advance_code_drags(&mut self, dt: f32) {
        for i in 0..self.code.list.len() {
            let view = &self.code.list[i];
            let Some(drag) = view.doing.drag else { continue };
            let Some(pointed) = self.point_in_code(view, drag.at) else {
                continue;
            };
            if pointed.outside == 0.0 {
                continue;
            }
            let outside = pointed.outside.abs();
            let shown = self.code_view(view).map_or(1.0, |(_, tall)| tall / view.height);
            let &(_, least, times) = DRAG_SPEEDS.iter().find(|s| outside <= s.0).unwrap_or(&DRAG_SPEEDS[2]);
            let speed = least.max(shown * (times + outside));
            self.scroll_code(i, speed.copysign(pointed.outside) * dt);
            if let Some(pointed) = self.point_in_code(&self.code.list[i], drag.at) {
                self.drag_code_to(i, drag, &pointed);
            }
        }
    }
}
