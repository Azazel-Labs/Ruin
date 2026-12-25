//! The page's document, and its elements in step with the plugin's parameters. It knows of no window.

use std::sync::Arc;

use ruin::document::{Clipboard, FocusFrom, Key};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

use crate::knob::Knob;
use crate::page::{Animation, Page, Text};
use crate::params::Controls;

/// One person has the mouse and the keyboard.
pub(crate) const USER: User = User::FIRST;

/// The page, made anew when its files change.
pub(crate) struct Shown<P> {
    pub doc: Document,
    /// What it was made of.
    pub text: Text,
    follows: Vec<Follows>,
    animation: Option<Animation<P>>,
    events: EventCursor,
}

/// An element that shows a parameter.
struct Follows {
    node: NodeId,
    which: usize,
    how: How,
    /// The value it shows; `None` for one that's to be shown again.
    value: Option<f32>,
    /// That value's text, in a field: with anything else in it, something was typed.
    text: String,
}

enum How {
    /// By its `--value`, after what its own `style` says.
    Value(String),
    Text,
    /// In a field, where a value can be typed.
    Field,
}

impl<P> Shown<P> {
    pub fn new(page: &Page<P>, text: Text, controls: &Arc<Controls>) -> Shown<P> {
        let mut doc = Document::from_html("page.html", &text.html);
        doc.set_stylesheet("page.css", &text.css);
        for (name, look) in &page.knobs {
            let knob = look.clone().focusable().behavior(Knob::new(controls.clone()));
            if let Err(e) = doc.define_element(name, knob) {
                eprintln!("{e}");
            }
        }
        if cfg!(debug_assertions) && !doc.diagnostics().is_empty() {
            eprintln!("{}", doc.render_diagnostics(&doc.diagnostics()));
        }
        doc.set_event_log(true);
        doc.set_clipboard(Some(Box::new(SystemClipboard)));
        let follows = follows(&doc, controls);
        let animation = page.animate.as_ref().map(|start| start(&mut doc));
        Shown {
            doc,
            text,
            follows,
            animation,
            events: EventCursor::default(),
        }
    }

    /// Shows what the parameters are now, whoever changed them, and runs the plugin's own animation. Returns whether
    /// that still moves.
    pub fn advance(&mut self, params: &P, controls: &Controls, passed: f32) -> bool {
        let typing = self.typing();
        for f in &mut self.follows {
            let control = controls.get(f.which);
            let value = control.value();
            if f.value == Some(value) || typing == Some(f.node) {
                continue;
            }
            f.value = Some(value);
            match &f.how {
                How::Value(style) => {
                    let style = format!("{style}--value: {value}");
                    self.doc.set_attr(f.node, "style", Some(&style));
                }
                How::Text => {
                    self.doc.set_text(f.node, &control.text());
                }
                How::Field => {
                    f.text = control.text();
                    self.doc.set_value(f.node, &f.text);
                }
            }
        }
        self.animation
            .as_mut()
            .is_some_and(|animation| animation(&mut self.doc, params, passed))
    }

    /// Does what the page's events ask for: a value that was typed goes to its parameter.
    pub fn follow_input(&mut self, controls: &Controls) {
        for event in self.events.read(&self.doc).to_vec() {
            if !self.is_field(event.node) {
                continue;
            }
            match event.kind {
                // What's there is typed over, not added to.
                EventKind::Focused => {
                    let end = self.doc.value(event.node).map_or(0, str::len);
                    self.doc.select(USER, 0, end);
                }
                EventKind::Submitted => self.leave_field(),
                EventKind::Key { key: Key::Escape, .. } => {
                    for f in self.follows.iter_mut().filter(|f| f.node == event.node) {
                        self.doc.set_value(f.node, &f.text);
                    }
                    self.leave_field();
                }
                _ => {}
            }
        }
        let typing = self.typing();
        for f in &mut self.follows {
            if !matches!(f.how, How::Field) || f.value.is_none() || typing == Some(f.node) {
                continue;
            }
            let text = self.doc.value(f.node).unwrap_or_default();
            if text == f.text {
                continue;
            }
            // Text that's no value is thrown away, and one that is comes back as the parameter writes it.
            if let Some(value) = controls.get(f.which).parse(text) {
                controls.set_once(f.which, value);
            }
            f.value = None;
        }
    }

    /// Takes the user out of the field they type in, if they do.
    pub fn leave_field(&mut self) {
        if self.typing().is_some() {
            self.doc.focus(USER, None, FocusFrom::Script);
        }
    }

    /// The field that's being typed in.
    fn typing(&self) -> Option<NodeId> {
        self.doc.text_input(USER).map(|typing| typing.field)
    }

    fn is_field(&self, node: NodeId) -> bool {
        let field = |f: &Follows| f.node == node && matches!(f.how, How::Field);
        self.follows.iter().any(field)
    }
}

/// The page's elements that show a parameter.
fn follows(doc: &Document, controls: &Controls) -> Vec<Follows> {
    let tree = doc.tree();
    let mut found = Vec::new();
    for node in tree.descendants(tree.root()).filter(|&n| tree.element(n).is_some()) {
        let mut follow = |name: &str, how: How| match controls.find(name) {
            Some(which) => found.push(Follows {
                node,
                which,
                how,
                value: None,
                text: String::new(),
            }),
            None => eprintln!("{}: the editor has no parameter `{name}`", doc.selector(node)),
        };
        if let Some(name) = doc.attr(node, "data-param") {
            let own = doc.attr(node, "style").map(|s| format!("{s}; "));
            follow(name, How::Value(own.unwrap_or_default()));
        }
        if let Some(name) = doc.attr(node, "data-param-text") {
            let name = if name.is_empty() {
                tree.ancestors(node).find_map(|n| doc.attr(n, "data-param"))
            } else {
                Some(name)
            };
            let how = if doc.value(node).is_some() {
                How::Field
            } else {
                How::Text
            };
            follow(name.unwrap_or_default(), how);
        }
    }
    found
}

/// The system's clipboard, opened for each use: several plugins share it with everything else.
struct SystemClipboard;

impl Clipboard for SystemClipboard {
    fn get_text(&mut self) -> Option<String> {
        arboard::Clipboard::new().ok()?.get_text().ok()
    }

    fn set_text(&mut self, text: &str) {
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            let _ = clipboard.set_text(text);
        }
    }
}

#[cfg(test)]
mod tests;
