//! `<code-editor id="code">`: the lines, numbers, cursors and selections that show a [`code::Editor`](crate::code::Editor) on the page.
//!
//! Only the lines in view have boxes, and they're used again for others as the editor scrolls. What an update does is in
//! [`Document::sync_code`]: it changes those boxes to show the editor as it is now, and puts cursors and selections where
//! the last layout has the text they're in.

use std::ops::Range;
use std::sync::Arc;

use super::*;
use crate::Change;
use crate::code::{Editor, Extensions, Keymap, Place, Question, Selection, SuggestionsWanted};

mod finder;
mod headings;
mod hover;
mod input;
mod link;
mod markdown;
mod marks;
mod message;
mod minimap;
mod problems;
mod rename;
mod rows;
mod spoken;
mod suggestions;
mod theme;

/// The element's name.
const TAG: &str = "code-editor";

/// How many times an update lays out again for what it found in the layout: once for the lines, once for the cursors in
/// them, and twice when a cursor out of view is brought in.
const PASSES: usize = 4;

/// The code editors on a page.
#[derive(Default)]
pub(crate) struct CodeEditors {
    list: Vec<View>,
    extensions: Arc<Extensions>,
    /// Goes up when `extensions` is another.
    read: u64,
    /// Whether the element is Ruin's: an app that defined one of that name first has its own.
    ours: bool,
    /// The themes that have a style sheet, by name, and it.
    themes: Vec<(String, String)>,
    /// Whether the page has the sheet for problems in an editor without a theme.
    styled: bool,
    /// How many minimaps had a picture so far, each of which has an address of its own.
    pictures: u64,
    /// The keys, when they aren't VS Code's for this system.
    keys: Option<Keymap>,
}

/// One of them.
struct View {
    node: NodeId,
    boxes: Boxes,
    editor: Editor,
    language: Option<String>,
    theme: Option<String>,
    /// Which of [`CodeEditors::read`] they were looked up in.
    read: u64,
    looks: theme::Looks,
    rows: Vec<rows::Row>,
    shown: rows::Shown,
    marks: marks::Marks,
    headings: headings::Shown,
    minimap: minimap::Shown,
    problems: problems::Shown,
    hover: hover::Shown,
    link: link::Shown,
    message: message::Shown,
    rename: rename::Shown,
    /// How tall a line is.
    height: f32,
    /// The widest line that was shown so far, of this text: which that is of those that were opened.
    widest: f32,
    opened: u64,
    /// The main cursor is to be in view.
    reveal: Option<Reveal>,
    doing: input::Doing,
    /// Once it was open.
    find_box: Option<finder::FindBox>,
    list_box: Option<suggestions::ListBox>,
    /// The last question that the app took, of what to suggest.
    asked: u64,
}

/// How the main cursor comes into view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reveal {
    /// At the edge that it's past.
    Near,
    /// The same, for a place that someone pressed on: it stays where it is when it's in view at all.
    Pressed,
    /// In the middle, when it isn't in view, so that what's around a match is too.
    Middle,
    /// A few lines under the top, when it isn't in view, so that most of what's there is: where something is defined.
    Top,
}

/// What an editor is made of.
#[derive(Clone, Copy)]
struct Boxes {
    /// Where its starting text is.
    default: NodeId,
    /// What scrolls, and all that there is to scroll to.
    scroll: NodeId,
    space: NodeId,
    /// What's behind the text, the lines, and what's over them.
    under: NodeId,
    text: NodeId,
    over: NodeId,
    gutter: NodeId,
}

impl Document {
    /// The code editor that element `node` is, when it's a `code-editor`, or the one in the control that immediate mode or
    /// [`widgets`](crate::widgets) made.
    pub fn code_editor(&self, node: NodeId) -> Option<&Editor> {
        self.editor_in(node).map(|i| &self.code.list[i].editor)
    }

    /// Which editor `node` is, or has in it as a control does.
    fn editor_in(&self, node: NodeId) -> Option<usize> {
        let of = |node| self.code.list.iter().position(|v| v.node == node);
        of(node).or_else(|| {
            let first = self.tree.get(node)?.first_child()?;
            let class = self.attr(node, "class")?;
            class.split_ascii_whitespace().find(|&c| c == "ru-field")?;
            of(first)
        })
    }

    /// The code editor that element `node` itself is.
    pub(super) fn own_code_editor(&self, node: NodeId) -> Option<&Editor> {
        self.code.list.iter().find(|v| v.node == node).map(|v| &v.editor)
    }

    /// The same, to change: the next update shows it as it is then.
    ///
    /// ```
    /// # use ruin::document::Document;
    /// let mut doc = Document::from_html("page", r#"<code-editor id="code">let a = 1;</code-editor>"#);
    /// let node = doc.element_by_id("code").unwrap();
    /// let editor = doc.code_editor_mut(node).unwrap();
    /// editor.type_text("// ");
    /// assert_eq!(editor.text().to_string(), "// let a = 1;");
    /// ```
    pub fn code_editor_mut(&mut self, node: NodeId) -> Option<&mut Editor> {
        self.editor_in(node).map(|i| &mut self.code.list[i].editor)
    }

    /// Takes what an app is asked to suggest and which code editor asks, each question once. Editors ask when
    /// [`Suggesting::app`](crate::code::Suggesting::app) says that the app suggests, as someone types or asks for it. Answer
    /// with [`Editor::suggest`], now or later: an answer to a question that's no longer asked does nothing.
    ///
    /// ```
    /// # use ruin::code::{Suggested, Suggesting, Suggestion, SuggestionKind};
    /// # let mut doc = ruin::Document::from_html("page", "<code-editor id=code></code-editor>");
    /// # let node = doc.element_by_id("code").unwrap();
    /// # let editor = doc.code_editor_mut(node).unwrap();
    /// # editor.set_suggesting(Suggesting { app: true, ..Suggesting::default() });
    /// # editor.type_text("p");
    /// // In each frame, for all of the page's editors, however they were made:
    /// while let Some((editor, wanted)) = doc.take_suggestions_wanted() {
    ///     let editor = doc.code_editor_mut(editor).unwrap();
    ///     // `editor.text()` and `wanted.place` say what fits there.
    ///     let all = ["pop", "push"].map(|name| Suggestion::new(name, SuggestionKind::Method));
    ///     editor.suggest(wanted.id, all, Suggested::All);
    /// }
    /// # assert_eq!(doc.code_editor(node).unwrap().suggestion_count(), 2);
    /// ```
    pub fn take_suggestions_wanted(&mut self) -> Option<(NodeId, SuggestionsWanted)> {
        self.code.list.iter_mut().find_map(|view| {
            let wanted = view.editor.suggestions_wanted().filter(|w| w.id != view.asked)?;
            view.asked = wanted.id;
            Some((view.node, wanted))
        })
    }

    /// Gives code editor `node` another text: a new file, or what a user has put in the place of it all, which they can undo.
    /// `None` when it isn't a code editor.
    pub(super) fn set_code_value(&mut self, node: NodeId, value: &str, user: Option<User>) -> Option<Change> {
        let editor = (self.code.list.iter_mut().find(|v| v.node == node)).map(|v| &mut v.editor)?;
        let change = match user {
            None => editor.set_text(value),
            Some(_) => editor.replace_text(value),
        };
        self.access_edits += u64::from(change == Change::Changed);
        Some(change)
    }

    /// Puts the cursors of code editor `node` where `old` has them, which was on the page before this one.
    pub(super) fn keep_code_cursors(&mut self, node: NodeId, old: Option<&Editor>) {
        if let (Some(editor), Some(old)) = (self.code_editor_mut(node), old) {
            editor.set_tabs(old.tabs());
            editor.set_selections(old.selections());
        }
    }

    /// Scrolls code editor `node` to its main cursor, with the next update. It fails when it isn't a code editor.
    pub fn reveal_code(&mut self, node: NodeId) -> Change {
        match self.editor_in(node) {
            Some(i) => Change::set(&mut self.code.list[i].reveal, Some(Reveal::Near)),
            None => Change::Failed(self.why_not(node)),
        }
    }

    /// The languages and themes that the page's code editors have, read from VS Code's extensions: an editor's `language`
    /// and `theme` attributes name them.
    pub fn set_code_extensions(&mut self, extensions: impl Into<Arc<Extensions>>) -> Change {
        let extensions = extensions.into();
        if Arc::ptr_eq(&extensions, &self.code.extensions) {
            return Change::Unchanged;
        }
        self.code.extensions = extensions;
        self.code.read += 1;
        Change::Changed
    }

    /// Gives each `code-editor` in `root`'s subtree what shows it, when the page is read or nodes are added.
    pub(super) fn find_code_editors(&mut self, root: NodeId) {
        let Some(tag) = self.atoms.get(TAG) else { return };
        let found: Vec<NodeId> = self
            .tree
            .descendants(root)
            .filter(|&n| self.tree.element(n).is_some_and(|e| e.tag == tag))
            .collect();
        if found.is_empty() {
            return;
        }
        if !self.code.ours {
            let def = ElementDef::new().css(include_str!("editor.css")).focusable();
            // That's before the elements are filled in, as defining it looks for them too.
            self.code.ours = true;
            if self.define_element(TAG, def).is_err() {
                self.code.ours = false;
                return;
            }
        }
        for node in found {
            if !self.code.list.iter().any(|v| v.node == node) {
                self.make_code_editor(node);
            }
        }
    }

    fn make_code_editor(&mut self, node: NodeId) {
        self.style_code_problems();
        let children: Vec<NodeId> = self.tree.children(node).collect();
        let kept = children
            .first()
            .copied()
            .filter(|&c| self.tag_name(c) == Some("ruin-default"));
        let default = match kept {
            // A copy of one has copies of its boxes: they're made afresh.
            Some(default) => {
                for &c in &children[1..] {
                    self.tree.remove(c);
                }
                default
            }
            None => {
                let default = self.new_element(node, "ruin-default", &[]);
                for c in children {
                    self.tree.append(default, c);
                }
                default
            }
        };
        let scroll = self.new_element(node, "ruin-code-scroll", &[]);
        let space = self.new_element(scroll, "ruin-code-space", &[]);
        let [under, text, over] =
            ["ruin-code-under", "ruin-code-text", "ruin-code-over"].map(|tag| self.new_element(space, tag, &[]));
        let gutter = self.new_element(space, "ruin-code-gutter", &[]);
        let starts = self.text_inside(default);
        // A line break right after the tag is for the markup to look well, as in a `pre`.
        let starts = starts
            .strip_prefix("\r\n")
            .or(starts.strip_prefix('\n'))
            .unwrap_or(&starts);
        self.code.list.push(View {
            node,
            boxes: Boxes {
                default,
                scroll,
                space,
                under,
                text,
                over,
                gutter,
            },
            editor: Editor::new(starts),
            language: None,
            theme: None,
            read: 0,
            looks: theme::Looks::default(),
            rows: Vec::new(),
            shown: rows::Shown::default(),
            marks: marks::Marks::default(),
            headings: headings::Shown::default(),
            minimap: minimap::Shown::default(),
            problems: problems::Shown::default(),
            hover: hover::Shown::default(),
            link: link::Shown::default(),
            message: message::Shown::default(),
            rename: rename::Shown::default(),
            height: 0.0,
            widest: 0.0,
            opened: 0,
            reveal: None,
            doing: input::Doing::default(),
            find_box: None,
            list_box: None,
            asked: 0,
        });
    }

    /// Lets go of the editors that were removed.
    pub(super) fn forget_code_editors(&mut self) {
        let tree = &self.tree;
        let mut pictures = Vec::new();
        self.code.list.retain(|v| {
            let stays = tree.get(v.node).is_some() && tree.get(v.boxes.default).is_some();
            if !stays {
                pictures.extend(v.minimap.source().map(str::to_owned));
            }
            stays
        });
        for picture in pictures {
            self.remove_image(&picture);
        }
    }

    pub(super) fn has_code_editors(&self) -> bool {
        !self.code.list.is_empty()
    }

    /// Has the page's code editors show what they have now, as far as the live frame says where that is: says whether that
    /// changed anything, after which a layout may have it do more.
    pub(super) fn sync_code(&mut self, viewport: Viewport) -> bool {
        if self.code.list.is_empty() {
            return false;
        }
        profiling::scope!("ruin code editors");
        let mut list = std::mem::take(&mut self.code.list);
        let mut changed = false;
        for view in &mut list {
            changed |= self.sync_code_settings(view);
            self.sync_code_headings_wanted(view);
            self.sync_code_minimap_place(view);
            changed |= self.sync_find_box(view);
            changed |= self.sync_list_box(view);
            changed |= self.sync_problem_box(view);
            self.sync_link(view);
            let rows = self.sync_code_rows(view, viewport);
            changed |= rows;
            changed |= self.sync_hover_box(view);
            changed |= self.sync_message(view);
            changed |= self.sync_code_headings(view);
            changed |= self.sync_code_minimap(view);
            changed |= self.sync_code_ruler(view);
            // Where the text in a line is, only its layout says.
            if !rows && self.current.is_some() {
                changed |= self.sync_problem_lines(view);
                changed |= self.sync_code_marks(view);
                changed |= self.place_list_box(view);
                changed |= self.place_hover_box(view);
                changed |= self.place_arrival(view);
                changed |= self.place_message(view).unwrap_or(false);
                changed |= self.place_rename(view).unwrap_or(false);
            }
        }
        // None came while they were out: what's made is in an editor.
        self.code.list = list;
        self.leave_closed_hovers();
        for i in 0..self.code.list.len() {
            changed |= self.sync_rename(i);
        }
        changed
    }

    /// [`Document::sync_code`] after a layout, until that has nothing more to do.
    pub(super) fn settle_code(&mut self, mut damage: Damage, viewport: Viewport) -> Damage {
        for _ in 0..PASSES {
            if damage == Damage::None || !self.sync_code(viewport) {
                break;
            }
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        damage
    }

    /// [`Document::settle_code`] for the first frame of a page that's never updated.
    pub(super) fn settle_fresh_code(&mut self, mut frame: Frame, viewport: Viewport) -> Frame {
        for _ in 0..PASSES {
            self.current = Some((frame, PaintIndex::default()));
            let changed = self.sync_code(viewport);
            // A style sheet it added takes the frame away.
            let live = self.current.take().map(|c| c.0);
            frame = match live {
                Some(frame) if !changed => return frame,
                _ => self.run(viewport, false, &mut Stopwatch::start(false)).0,
            };
        }
        frame
    }

    /// Takes in an editor's `language` and `theme` when they're others than before.
    fn sync_code_settings(&mut self, view: &mut View) -> bool {
        let again = view.read != self.code.read;
        let (language, theme) = (self.attr(view.node, "language"), self.attr(view.node, "theme"));
        let other_language = again || language != view.language.as_deref();
        let other_theme = again || theme != view.theme.as_deref();
        if !other_language && !other_theme {
            return false;
        }
        view.language = language.map(str::to_owned);
        view.theme = theme.map(str::to_owned);
        view.read = self.code.read;
        let extensions = self.code.extensions.clone();
        if other_language {
            view.hover.close();
            let id = view.language.as_deref().unwrap_or("").trim();
            if again && view.editor.language() == Some(id) {
                // The same language may be read from other files now.
                view.editor.set_language(&extensions, "");
            }
            if let Change::Failed(_) = view.editor.set_language(&extensions, id) {
                view.editor.set_language(&extensions, "");
                self.warn_of_code(
                    view.node,
                    "unknown-code-language",
                    format!("no extension has the language `{id}`"),
                    {
                        let mut all: Vec<&str> = extensions.languages().iter().map(|l| l.id.as_str()).collect();
                        all.sort_unstable();
                        there_is(&all)
                    },
                );
            }
        }
        if other_theme && let Some(name) = view.theme.as_deref() {
            match extensions.theme(name) {
                Some(theme) => self.style_code_theme(theme),
                None => {
                    let all: Vec<&str> = extensions.themes().iter().map(|t| t.name()).collect();
                    self.warn_of_code(
                        view.node,
                        "unknown-code-theme",
                        format!("no extension has the theme `{name}`"),
                        there_is(&all),
                    );
                }
            }
        }
        view.looks = theme::Looks::default();
        for row in view.rows.iter_mut().chain(view.headings.forget()) {
            row.forget();
        }
        view.shown = rows::Shown::default();
        view.minimap.forget();
        true
    }

    /// Puts Ruin's own markup in an editor, without what's said of names like those when a page has them.
    fn insert_own(&mut self, parent: NodeId, html: &str) -> Option<NodeId> {
        let said = self.parse_diagnostics.len();
        let made = self.insert_html(parent, None, html).ok()?.first().copied();
        self.parse_diagnostics.truncate(said);
        made
    }

    fn warn_of_code(&mut self, node: NodeId, code: &'static str, problem: String, help: String) {
        let span = self.tree.node(node).span;
        let found = Diagnostic::warning(code, self.page, span, problem).with_help(help);
        if !self.parse_diagnostics.contains(&found) {
            self.parse_diagnostics.push(found);
        }
    }
}

/// What can be named, for who named something else.
fn there_is(all: &[&str]) -> String {
    match all {
        [] => "`Document::set_code_extensions` gives the page VS Code's languages and themes".to_owned(),
        _ => format!("there's {}", all.join(", ")),
    }
}

impl View {
    /// Where the main cursor is.
    fn caret(&self) -> Place {
        self.editor.selections()[0].caret
    }
}
