//! The box that says what the text under the mouse is: what's wrong with it, and what the app knows of it. When it shows,
//! stays and goes is ported from VS Code's `contentHoverController.ts`, `contentHoverWidgetWrapper.ts` and
//! `hoverOperation.ts` (see `code/editor/LICENSE`).

use super::problems::KINDS;
use super::*;
use crate::code::{Extensions, HoverPart, Problem, Scroll, Severity};
use crate::document::field::lines::Rows;
use crate::document::{Key, KeyOutcome, User};
use crate::layout::Rect;

/// How long the mouse rests on something before the app is asked about it, before the box shows, and before the box says that
/// the app hasn't answered yet.
const ASKS: f64 = 0.15;
const SHOWS: f64 = 0.3;
const WAITS: f64 = 0.9;
/// How long it stays after the mouse left what it's about, which is the time to get to the box.
const STAYS: f64 = 0.3;

/// How much further from the box than it was the mouse may be and still be on its way there.
const ASTRAY: f32 = 4.0;

/// The box is at most so big, or so much of the editor when that's more.
const MOST_TALL: (f32, f32) = (250.0, 0.25);
const MOST_WIDE: (f32, f32) = (750.0, 0.66);
/// What's left free of the window over the box, under it and beside it.
const OVER: f32 = 30.0;
const UNDER: f32 = 24.0;
const BESIDE: f32 = 14.0;

/// How far the left and right arrows scroll it.
const ACROSS: f32 = 30.0;

const MARKUP: &str =
    r#"<ruin-code-hover role="tooltip" tabindex="-1"><ruin-code-hover-body></ruin-code-hover-body></ruin-code-hover>"#;

const PROBLEM: &str = r#"<ruin-code-hover-part><ruin-code-hover-icon role="img"><svg viewBox="0 0 16 16"><path/></svg></ruin-code-hover-icon><ruin-code-hover-problem><ruin-code-hover-text></ruin-code-hover-text><ruin-code-hover-from></ruin-code-hover-from></ruin-code-hover-problem></ruin-code-hover-part>"#;

const ACTIONS: &str = r#"<ruin-code-hover-actions><ruin-code-hover-action role="button" tabindex="0">View Problem</ruin-code-hover-action></ruin-code-hover-actions>"#;

/// What a box has a part for.
#[derive(Clone, Debug, PartialEq)]
enum What {
    Problem(Box<Problem>),
    Part(HoverPart),
    /// The app hasn't answered yet.
    Loading,
}

/// A part, and what it's about.
#[derive(Clone, Debug, PartialEq)]
struct Item {
    range: Range<Place>,
    what: What,
}

/// Finding out what there's to say.
#[derive(Clone, Debug)]
struct Run {
    /// What it's about.
    anchor: Range<Place>,
    start: f64,
    /// Someone asked with a key, so there's nothing to wait for.
    at_once: bool,
    /// What's shown stays unless there's something else to say.
    keeps: bool,
    asked: bool,
    /// Everything there is was found, so it isn't looked for again while the mouse stays on it.
    done: bool,
}

#[derive(Debug)]
struct Showing {
    anchor: Range<Place>,
    items: Vec<Item>,
    at_once: bool,
    /// The app has answered too.
    complete: bool,
}

/// How near the mouse has come to the box.
#[derive(Clone, Copy, Debug, Default)]
enum Near {
    #[default]
    Unknown,
    From((f32, f32)),
    By(f32),
}

/// Where the mouse was last.
#[derive(Clone, Debug)]
struct Mouse {
    user: User,
    at: (f32, f32),
    /// The letter that's there.
    on: Option<Range<Place>>,
}

#[derive(Clone, Copy)]
struct HoverBox {
    root: NodeId,
    body: NodeId,
}

/// The box of one editor.
#[derive(Default)]
pub(super) struct Shown {
    nodes: Option<HoverBox>,
    /// What's in the box now.
    built: Vec<What>,
    mouse: Option<Mouse>,
    /// When what the mouse is on is looked at, once it has left what's shown.
    reacts: Option<f64>,
    run: Option<Run>,
    showing: Option<Showing>,
    near: Near,
    /// The text, and how far it was scrolled: with another, what's shown is over.
    of: Option<(u64, u64, (f32, f32))>,
    /// What it's about, in the text.
    marks: Vec<NodeId>,
}

impl Shown {
    pub(super) fn is_open(&self) -> bool {
        self.showing.is_some()
    }

    /// Hides it, and what was being looked for isn't any more.
    pub(super) fn close(&mut self) {
        self.showing = None;
        self.cancel();
        self.near = Near::Unknown;
        self.of = None;
    }

    /// The letter that `user`'s mouse is on.
    pub(super) fn letter(&self, user: User) -> Option<Range<Place>> {
        self.mouse.as_ref().filter(|mouse| mouse.user == user)?.on.clone()
    }

    fn cancel(&mut self) {
        self.run = None;
        self.reacts = None;
    }

    /// Looks for what there's to say about `anchor`, unless that's what was looked for last.
    fn start(&mut self, anchor: Range<Place>, now: f64, at_once: bool, keeps: bool) {
        if self.run.as_ref().is_some_and(|run| run.anchor == anchor && !at_once) {
            return;
        }
        if self.showing.is_none() {
            self.of = None;
        }
        self.run = Some(Run {
            anchor,
            start: now,
            at_once,
            keeps,
            asked: false,
            done: false,
        });
    }

    fn set(&mut self, showing: Option<Showing>) {
        self.showing = showing.filter(|s| !s.items.is_empty());
        self.near = Near::Unknown;
    }

    /// Whether the mouse is on its way to the box, which is at `place`.
    fn is_closer(&mut self, mouse: (f32, f32), place: Option<Rect>) -> bool {
        let Some(place) = place else { return false };
        let nearest = match self.near {
            Near::Unknown => {
                self.near = Near::From(mouse);
                return false;
            }
            Near::From(from) => distance(from, place),
            Near::By(nearest) => nearest,
        };
        let far = distance(mouse, place);
        self.near = Near::By(nearest.min(far));
        far <= nearest + ASTRAY
    }

    /// Does what the mouse's place calls for.
    fn react(&mut self, now: f64, place: Option<Rect>) {
        let Some(Mouse { at, on, .. }) = self.mouse.clone() else {
            return;
        };
        let Some(showing) = &mut self.showing else {
            match on {
                Some(on) => self.start(on, now, false, false),
                None => self.cancel(),
            }
            return;
        };
        let anchor = showing.anchor.clone();
        if self.is_closer(at, place) {
            if let Some(on) = on {
                self.start(on, now, false, true);
            }
            return;
        }
        match on {
            None => self.close(),
            Some(on) if on == anchor => {}
            Some(on) => {
                if on.start.line != anchor.start.line {
                    self.close();
                } else if let Some(mut showing) = self.showing.take() {
                    // What's about the whole word is still so.
                    showing.items.retain(|item| holds(&item.range, &on));
                    self.set(Some(showing));
                }
                self.start(on, now, false, false);
            }
        }
    }

    /// Takes in what was found. `complete` is when nothing else is to come.
    fn found(&mut self, run: &Run, items: Vec<Item>, complete: bool) {
        if let Some(showing) = &self.showing {
            let empty = items.is_empty();
            if (showing.complete && !complete) || (showing.complete && empty && run.keeps) {
                return;
            }
            let same = showing.anchor == run.anchor && showing.items == items && showing.complete == complete;
            if same {
                return;
            }
        }
        self.set(Some(Showing {
            anchor: run.anchor.clone(),
            items,
            at_once: run.at_once,
            complete,
        }));
    }

    /// When there's something to do next by itself.
    fn next(&self, now: f64) -> Option<f64> {
        let run = self.run.as_ref().filter(|run| !run.done && !run.at_once);
        let steps = run.map(|run| [ASKS, SHOWS, WAITS].map(|after| run.start + after));
        let steps = steps.into_iter().flatten();
        steps.chain(self.reacts).filter(|&t| t > now).reduce(f64::min)
    }
}

/// How far a point is from a box, counted from the middle of it.
fn distance((x, y): (f32, f32), place: Rect) -> f32 {
    let away = |p: f32, start: f32, size: f32| ((p - start - size / 2.0).abs() - size / 2.0).max(0.0);
    away(x, place.x, place.w).hypot(away(y, place.y, place.h))
}

fn holds(range: &Range<Place>, inner: &Range<Place>) -> bool {
    range.start <= inner.start && inner.end <= range.end
}

/// The letter of a line that's `across` from its start, or the line's end when that's less than `half` a letter away.
fn letter_at(text: &Rows<'_>, across: f32, half: f32) -> Option<Range<usize>> {
    let shown = text.shown();
    let at = text.byte_in_row(0, across).min(shown.len());
    let before = shown[..at].char_indices().next_back().map(|(i, _)| i..at);
    let after = shown[at..].chars().next().map(|c| at..at + c.len_utf8());
    let under = |range: &Range<usize>| {
        let mut pieces = text.pieces(0, range.clone()).into_iter();
        pieces.any(|[left, right]| left <= across && across <= right)
    };
    (before.into_iter().chain(after))
        .find(under)
        .or_else(|| ((text.extent(0)[1] - across).abs() < half).then_some(shown.len()..shown.len()))
}

/// What's wrong with the text at `anchor`, the worst first.
fn wrong_at(editor: &Editor, anchor: &Range<Place>) -> Vec<Item> {
    let here = editor.drawn_problems().filter(|(_, range)| holds(range, anchor));
    let mut all: Vec<(Severity, Item)> = here
        .map(|(problem, range)| {
            let item = Item {
                range: range.clone(),
                what: What::Problem(Box::new(problem.clone())),
            };
            (problem.severity, item)
        })
        .collect();
    all.sort_by_key(|(severity, _)| *severity);
    all.into_iter().map(|(_, item)| item).collect()
}

/// The pieces of some code that look the same, each with its classes.
pub(super) fn colored(
    text: &str,
    language: &str,
    extensions: &Extensions,
    theme: Option<&str>,
) -> Vec<(String, String)> {
    let plain = || vec![(text.to_owned(), String::new())];
    let theme = theme.and_then(|name| extensions.theme(name));
    let (Some(theme), Some(mut highlighter)) = (theme, extensions.highlighter(language)) else {
        return plain();
    };
    // The editor's own go by its language's scopes.
    let mut looks = theme::Looks::default();
    let mut out: Vec<(String, String)> = Vec::new();
    let mut before = None;
    for (i, line) in text.split('\n').enumerate() {
        if let (Some(last), true) = (out.last_mut(), i > 0) {
            last.0.push('\n');
        } else if i > 0 {
            out.push(("\n".to_owned(), String::new()));
        }
        let (tokens, state) = highlighter.line(line, before.as_ref());
        before = Some(state);
        let mut start = 0;
        for token in tokens {
            let end = token.end.min(line.len());
            if end <= start {
                continue;
            }
            let look = looks.of(theme, &highlighter, token.scopes);
            let class = looks.class(look).to_owned();
            match out.last_mut() {
                Some(last) if last.1 == class => last.0 += &line[start..end],
                _ => out.push((line[start..end].to_owned(), class)),
            }
            start = end;
        }
    }
    out
}

impl Document {
    /// Takes something that one of the page's code editors asks the app, and which of them asks: each question once. See
    /// [`Editor::take_question`](crate::code::Editor::take_question).
    ///
    /// ```
    /// # use ruin::code::{Answers, Ask, Hover, HoverPart};
    /// # let mut doc = ruin::Document::from_html("page", "<code-editor id=code>let a = 1;</code-editor>");
    /// # let node = doc.element_by_id("code").unwrap();
    /// // Once, when the editor is there:
    /// doc.code_editor_mut(node).unwrap().set_answers(Answers { hovers: true, ..Default::default() });
    ///
    /// // In each frame, for all of the page's editors, however they were made:
    /// while let Some((editor, question)) = doc.take_code_question() {
    ///     let editor = doc.code_editor_mut(editor).unwrap();
    ///     match question.ask {
    ///         // `editor.text()` and `question.place` say what the mouse is on.
    ///         Ask::Hover => {
    ///             let code = HoverPart::Code { language: "rust".into(), text: "let a: i32".into() };
    ///             editor.answer_hover(question.id, Hover::new([code, HoverPart::Text("A number.".into())]));
    ///         }
    ///         _ => {}
    ///     }
    /// }
    /// ```
    pub fn take_code_question(&mut self) -> Option<(NodeId, Question)> {
        let mut all = self.code.list.iter_mut();
        all.find_map(|view| Some((view.node, view.editor.take_question()?)))
    }

    /// `user`'s mouse is at `at`, and holds a button down when it's `pressed`.
    pub(in crate::document) fn hover_code(&mut self, user: User, at: (f32, f32), pressed: bool) {
        if self.code.list.is_empty() {
            return;
        }
        let target = self.hovered(user);
        let inside = |v: &View| target.is_some_and(|t| self.tree.is_inside(t, v.node));
        let here = self.code.list.iter().position(inside);
        for i in 0..self.code.list.len() {
            if Some(i) != here {
                self.leave_code_hover(user, i);
            }
        }
        let (Some(i), Some(target)) = (here, target) else {
            return;
        };
        let on_box = self.hover_box_of(target) == Some(i);
        self.point_by_message(i, at);
        if pressed {
            self.leave_link(user, i);
            if !on_box {
                self.close_hover(i);
            }
            return;
        }
        let on = self.letter_under(&self.code.list[i], target, at);
        let now = self.media.time;
        let keeps = on_box || self.hover_box_user(i).is_some();
        let hover = &mut self.code.list[i].hover;
        hover.mouse = Some(Mouse { user, at, on });
        if keeps || hover.showing.as_ref().is_some_and(|s| s.at_once) {
            hover.reacts = None;
            // What's being looked for on the way to the box isn't what it's about.
            let other = |run: &Run| hover.showing.as_ref().is_some_and(|s| s.anchor != run.anchor);
            if hover.run.as_ref().is_some_and(other) {
                hover.run = None;
            }
        } else if hover.is_open() {
            hover.reacts.get_or_insert(now + STAYS);
        } else {
            hover.react(now, None);
        }
        self.point_link(user, i);
    }

    /// `user`'s mouse isn't on the page any more.
    pub(in crate::document) fn leave_code(&mut self, user: User) {
        for i in 0..self.code.list.len() {
            self.leave_code_hover(user, i);
        }
    }

    fn leave_code_hover(&mut self, user: User, i: usize) {
        let mouse = &self.code.list[i].hover.mouse;
        if mouse.as_ref().is_some_and(|mouse| mouse.user == user) {
            self.close_hover(i);
            self.leave_link(user, i);
            self.code.list[i].hover.mouse = None;
        }
    }

    /// Someone pressed on `target`: what's shown goes, unless that's in it.
    pub(super) fn press_by_hover(&mut self, target: Option<NodeId>) {
        let on = target.and_then(|target| self.hover_box_of(target));
        for i in 0..self.code.list.len() {
            if Some(i) != on {
                self.close_hover(i);
            }
        }
    }

    /// Hides an editor's box. Whoever was in it is in the text again.
    pub(super) fn close_hover(&mut self, i: usize) {
        let inside = self.hover_box_user(i);
        self.code.list[i].hover.close();
        if let Some(user) = inside {
            self.focus(user, Some(self.code.list[i].node), FocusFrom::Script);
        }
    }

    /// The letter that's at a point, when that's on the text and nothing is over it.
    pub(super) fn letter_under(&self, view: &View, target: NodeId, at: (f32, f32)) -> Option<Range<Place>> {
        if !self.tree.is_inside(target, view.boxes.scroll)
            || self.is_in_code_box(target)
            || self.code_heading_at(view, target).is_some()
            || self.bar_at(Some(target), at).is_some()
        {
            return None;
        }
        let pointed = self.point_in_code(view, at)?;
        if pointed.gutter || pointed.outside != 0.0 {
            return None;
        }
        let (across, down) = self.point_in(view.boxes.text, at.0, at.1)?;
        let row = (view.rows.iter()).find(|row| (0.0..view.height).contains(&(down - row.down(view.height))))?;
        let (frame, _) = self.current.as_ref()?;
        let gutter = frame.layout.box_of(view.boxes.gutter)?.rect.w;
        let half = rows::letter_width(view.editor.text().line_count(), gutter) / 2.0;
        let letter = letter_at(&Rows::of(frame, row.node)?, across, half)?;
        Some(Place::new(row.line, letter.start)..Place::new(row.line, letter.end))
    }

    /// Shows what there's to say about the text at the main cursor, or has `user` go into the box that says it.
    pub(super) fn show_code_hover(&mut self, user: User, i: usize) {
        let now = self.media.time;
        let view = &mut self.code.list[i];
        if view.hover.is_open() {
            view.hover.reacts = None;
            let root = view.hover.nodes.map(|nodes| nodes.root);
            self.focus(user, root, FocusFrom::Keyboard);
            return;
        }
        let caret = view.caret();
        view.hover.close();
        view.hover.start(caret..caret, now, true, false);
    }

    pub(super) fn scroll_code_hover(&mut self, i: usize, by: Scroll) {
        let view = &self.code.list[i];
        let (Some(nodes), line) = (view.hover.nodes, view.height) else {
            return;
        };
        let (x, y) = self.media.scroll_offset(nodes.body);
        let page = self.drawn_rect(nodes.body).map_or(line, |r| r.h);
        let most = self.scroll_range(nodes.body).map_or(0.0, |(_, tall)| tall);
        let to = match by {
            Scroll::Up => (x, y - line),
            Scroll::Down => (x, y + line),
            Scroll::Left => (x - ACROSS, y),
            Scroll::Right => (x + ACROSS, y),
            Scroll::PageUp => (x, y - page),
            Scroll::PageDown => (x, y + page),
            Scroll::Top => (x, 0.0),
            Scroll::Bottom => (x, most),
        };
        self.scroll_set(nodes.body, to);
    }

    /// What a key means in the box, for a host that says what keys do.
    pub(super) fn hover_box_action(&mut self, user: User, key: Key) -> Option<KeyOutcome> {
        let i = self.hovering_code(user)?;
        let by = match key {
            Key::Up => Scroll::Up,
            Key::Down => Scroll::Down,
            Key::Left => Scroll::Left,
            Key::Right => Scroll::Right,
            Key::PageUp => Scroll::PageUp,
            Key::PageDown => Scroll::PageDown,
            Key::Home => Scroll::Top,
            Key::End => Scroll::Bottom,
            Key::Escape => {
                self.close_hover(i);
                return Some(KeyOutcome::Pressed);
            }
            _ => return None,
        };
        self.scroll_code_hover(i, by);
        Some(KeyOutcome::Pressed)
    }

    /// The code editor whose box `user` is in.
    pub(super) fn hovering_code(&self, user: User) -> Option<usize> {
        self.hover_box_of(self.focused(user)?)
    }

    /// Who is in an editor's box.
    fn hover_box_user(&self, i: usize) -> Option<User> {
        let root = self.code.list[i].hover.nodes?.root;
        let is_in = |&user: &User| self.focused(user).is_some_and(|n| self.tree.is_inside(n, root));
        User::ALL.iter().copied().find(is_in)
    }

    /// Which code editor `node` is in the box of.
    pub(super) fn hover_box_of(&self, node: NodeId) -> Option<usize> {
        let of = |view: &View| (view.hover.nodes).is_some_and(|nodes| self.tree.is_inside(node, nodes.root));
        self.code.list.iter().position(of)
    }

    /// The box that says what something is in code editor `node`, while it's shown.
    pub(in crate::document) fn open_hover_box(&self, node: NodeId) -> Option<NodeId> {
        let view = self.code_view_of(node)?;
        view.hover
            .nodes
            .filter(|_| view.hover.is_open())
            .map(|nodes| nodes.root)
    }

    /// Where an editor's box is drawn, while it's shown.
    fn hover_box_place(&self, view: &View) -> Option<Rect> {
        let nodes = view.hover.nodes.filter(|_| view.hover.is_open())?;
        self.drawn_rect(nodes.root)
    }

    /// Presses `node` when it's the button that shows a problem in the text.
    pub(in crate::document) fn press_hover_button(&mut self, user: User, node: NodeId) -> Option<KeyOutcome> {
        if self.tag_name(node) != Some("ruin-code-hover-action") {
            return None;
        }
        let i = self.hover_box_of(node)?;
        let view = &mut self.code.list[i];
        let worst = view.hover.built.iter().find_map(|what| match what {
            What::Problem(problem) => Some(problem.clone()),
            _ => None,
        });
        if let Some(problem) = worst {
            view.editor.show_problem(&problem);
        }
        let node = view.node;
        view.hover.close();
        self.focus(user, Some(node), FocusFrom::Script);
        Some(KeyOutcome::Caret(node))
    }

    /// Goes on with what the box does as time passes, and has it say what was found. Says whether that changed anything.
    pub(super) fn sync_hover_box(&mut self, view: &mut View) -> bool {
        let now = self.media.time;
        let of = (
            view.editor.version(),
            view.opened,
            self.media.scroll_offset(view.boxes.scroll),
        );
        if view.hover.is_open() || view.hover.run.is_some() {
            // What was found is about the text as it was, where it was.
            if *view.hover.of.get_or_insert(of) != of {
                view.hover.close();
            }
        }
        if view.hover.reacts.is_some_and(|at| at <= now) {
            view.hover.reacts = None;
            let place = self.hover_box_place(view);
            view.hover.react(now, place);
        }
        run(view, now);
        if let Some(next) = view.hover.next(now) {
            self.wake_at(next);
        }
        self.show_hover_box(view)
    }

    /// Has whoever was in a box that went by itself be in the text again.
    pub(super) fn leave_closed_hovers(&mut self) {
        for i in 0..self.code.list.len() {
            if !self.code.list[i].hover.is_open() && self.hover_box_user(i).is_some() {
                self.close_hover(i);
            }
        }
    }

    fn show_hover_box(&mut self, view: &mut View) -> bool {
        let Some(showing) = &view.hover.showing else {
            let root = view.hover.nodes.map(|nodes| nodes.root);
            return root.is_some_and(|root| self.set_class(root, "on", false).changed());
        };
        let Some(nodes) = view.hover.nodes.or_else(|| {
            let root = self.insert_own(view.boxes.space, MARKUP)?;
            let body = self.part(root, "ruin-code-hover-body")?;
            Some(HoverBox { root, body })
        }) else {
            return false;
        };
        let what: Vec<What> = showing.items.iter().map(|item| item.what.clone()).collect();
        view.hover.nodes = Some(nodes);
        let mut changed = self.set_class(nodes.root, "on", true).changed();
        if what != view.hover.built {
            changed = true;
            self.build_hover_box(nodes, &what, view.theme.as_deref());
            view.hover.built = what;
        }
        changed
    }

    fn build_hover_box(&mut self, nodes: HoverBox, all: &[What], theme: Option<&str>) {
        let children = |doc: &Document, of| doc.tree.children(of).collect::<Vec<_>>();
        let mut old = children(self, nodes.body);
        old.extend(children(self, nodes.root).into_iter().filter(|&n| n != nodes.body));
        for child in old {
            // It's in the page, so this doesn't fail.
            let _ = self.remove(child);
        }
        self.scroll_set(nodes.body, (0.0, 0.0));
        for what in all {
            match what {
                What::Problem(problem) => {
                    self.build_problem(nodes.body, problem);
                }
                What::Part(HoverPart::Text(text)) => self.append_hover_text(nodes.body, text),
                What::Part(HoverPart::Code { language, text }) => {
                    let part = self.append_element(nodes.body, "ruin-code-hover-part");
                    let code = self.append_element(part, "ruin-code-hover-code");
                    let extensions = self.code.extensions.clone();
                    for (text, class) in colored(text.trim_end(), language, &extensions, theme) {
                        let piece = self.append_element(code, "ruin-code-piece");
                        let inside = self.append_text(piece);
                        self.set_text(inside, &text);
                        self.set_attr(piece, "class", Some(class.as_str()).filter(|c| !c.is_empty()));
                    }
                }
                What::Part(HoverPart::Markdown(text)) => {
                    let extensions = self.code.extensions.clone();
                    let html = markdown::markup(text, |code, language| colored(code, language, &extensions, theme));
                    let part = self.append_element(nodes.body, "ruin-code-hover-part");
                    self.insert_own(part, &html);
                }
                What::Loading => self.append_hover_text(nodes.body, "Loading..."),
            }
        }
        // A hint is hardly a problem to go to.
        let worst = all.iter().find_map(|what| match what {
            What::Problem(problem) => Some(problem.severity),
            _ => None,
        });
        if worst.is_some_and(|severity| severity != Severity::Hint) {
            self.insert_own(nodes.root, ACTIONS);
        }
    }

    fn append_hover_text(&mut self, body: NodeId, text: &str) {
        let part = self.append_element(body, "ruin-code-hover-part");
        let says = self.append_element(part, "ruin-code-hover-text");
        let inside = self.append_text(says);
        self.set_text(inside, text.trim_end());
    }

    fn build_problem(&mut self, body: NodeId, problem: &Problem) -> Option<()> {
        let part = self.insert_own(body, PROBLEM)?;
        let (class, path) = KINDS[problem.severity as usize];
        self.set_class(part, class, true);
        let icon = self.part(part, "ruin-code-hover-icon")?;
        let name = match problem.severity {
            Severity::Error => "Error",
            Severity::Warning => "Warning",
            Severity::Info => "Info",
            Severity::Hint => "Hint",
        };
        self.set_attr(icon, "aria-label", Some(name));
        let drawn = self.part(part, "path")?;
        self.set_attr(drawn, "d", Some(path));
        let says = self.part(part, "ruin-code-hover-text")?;
        self.set_text(says, problem.message.trim_end());
        let from = self.part(part, "ruin-code-hover-from")?;
        self.set_text(from, &problems::source_of(problem));
        Some(())
    }

    /// Puts the box by what it's about, where the live frame has that. Says whether that changed anything.
    pub(super) fn place_hover_box(&mut self, view: &mut View) -> bool {
        let marks = view.hover_marks(self.current.as_ref().map(|c| &c.0));
        let mut boxes = std::mem::take(&mut view.hover.marks);
        let changed = self.place_code_marks(&mut boxes, view.boxes.under, "ruin-code-hovered", &marks);
        view.hover.marks = boxes;
        changed | self.move_hover_box(view).unwrap_or(false)
    }

    fn move_hover_box(&mut self, view: &View) -> Option<bool> {
        let (showing, nodes) = (view.hover.showing.as_ref()?, view.hover.nodes?);
        let inside = self.drawn_rect(view.boxes.scroll)?;
        let at = self.code_place_in_sight(view, showing.anchor.start);
        let mut changed = self.set_class(nodes.root, "away", at.is_none()).changed();
        let Some(at) = at else { return Some(changed) };
        let window = self.window_rect()?;
        let drawn = self.drawn_rect(nodes.root)?;
        // All of it, when it doesn't fit.
        let hidden = self.scroll_range(nodes.body).map_or(0.0, |(_, tall)| tall);
        let size = (drawn.h + hidden).min(MOST_TALL.0.max(inside.h * MOST_TALL.1)).ceil();
        let over = (at.y - window.y - OVER).max(0.0);
        let under = (window.bottom() - at.bottom() - UNDER).max(0.0);
        let above = size <= over || (size > under && over > under);
        let room = if above { over } else { under };
        let tall = size.min(room.max(2.0 * view.height));
        let wide = (MOST_WIDE.0.max(inside.w * MOST_WIDE.1))
            .min(window.w - BESIDE)
            .max(0.0);
        let style = format!("max-width: {}px; max-height: {}px", wide.floor(), tall.floor());
        changed |= self.set_attr(nodes.root, "style", Some(&style)).changed();
        let x = at.x.min(window.right() - drawn.w.min(wide)).max(window.x);
        let y = if above { at.y - drawn.h.min(tall) } else { at.bottom() };
        Some(changed | self.move_to(nodes.root, (x, y)))
    }
}

/// Takes what's being looked for as far as it has come by now.
fn run(view: &mut View, now: f64) {
    let Some(mut run) = view.hover.run.take() else {
        view.editor.stop_asking_hover();
        return;
    };
    let after = |time: f64| run.at_once || now >= run.start + time;
    let (asks, shows, waits) = (after(ASKS), after(SHOWS), after(WAITS));
    if run.done || !asks {
        view.hover.run = Some(run);
        return;
    }
    if !run.asked {
        run.asked = true;
        view.editor.ask_hover(run.anchor.start);
    }
    if shows {
        let mut items = wrong_at(&view.editor, &run.anchor);
        let answer = view.editor.hover_answer();
        let complete = answer.is_some();
        match answer {
            Some(Some(hover)) => {
                let range = hover.range.clone().unwrap_or(run.anchor.clone());
                items.extend(hover.parts.iter().map(|part| Item {
                    range: range.clone(),
                    what: What::Part(part.clone()),
                }));
            }
            Some(None) => {}
            None if waits => items.push(Item {
                range: run.anchor.clone(),
                what: What::Loading,
            }),
            None => {}
        }
        view.hover.found(&run, items, complete);
        run.done = complete;
    }
    view.hover.run = Some(run);
}

impl View {
    /// Where the text is that the box is about, in the lines in view.
    fn hover_marks(&self, frame: Option<&Frame>) -> Vec<marks::Mark> {
        let (Some(frame), Some(showing)) = (frame, &self.hover.showing) else {
            return Vec::new();
        };
        let ranges = || showing.items.iter().map(|item| &item.range);
        let (Some(start), Some(end)) = (ranges().map(|r| r.start).min(), ranges().map(|r| r.end).max()) else {
            return Vec::new();
        };
        self.marks_of(frame, &(start..end))
    }
}
