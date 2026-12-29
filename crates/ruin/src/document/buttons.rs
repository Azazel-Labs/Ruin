//! `<input type="submit">`, `"reset"`, `"button"`, `"image"` and `"file"`: inputs a user presses rather than types
//! into, and `"color"`, whose `ruin-swatch` opens a picker ([`pickers`](super::pickers)). Each says its `value` (or
//! "Submit", "Reset") in anonymous content, or shows an `image`'s `src`, and is activated as a `<button>` is. A `file` input has a `ruin-file-button`, which `::file-selector-button` styles, and a
//! `ruin-file-name` with what was chosen.
//!
//! Ruin opens no file dialog of its own: a user activating a file input is a [`KeyOutcome::Activated`] of it, and the
//! host asks them with what it has, then gives the answer to [`Document::choose_files`].

use crate::dom::{ElementState, NodeId, NodeKind, Span};
use crate::{Change, SetError};

use crate::document::focus::{FocusFrom, KeyOutcome};
use crate::document::{Document, Event, EventKind, User};

/// The `type`s of an `input` that a user presses.
pub(crate) const BUTTON_TYPES: &[&str] = &["button", "submit", "reset", "image", "file", "color"];

/// What an input a user presses does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonKind {
    Button,
    Submit,
    Reset,
    Image,
    File,
    Color,
}

impl ButtonKind {
    /// The button an `input` with `type` is, if it's one.
    pub(crate) fn of(type_name: Option<&str>) -> Option<ButtonKind> {
        let t = type_name?.trim();
        [
            ButtonKind::Button,
            ButtonKind::Submit,
            ButtonKind::Reset,
            ButtonKind::Image,
            ButtonKind::File,
            ButtonKind::Color,
        ]
        .into_iter()
        .zip(BUTTON_TYPES)
        .find(|(_, n)| t.eq_ignore_ascii_case(n))
        .map(|(k, _)| k)
    }
}

/// An input a user presses, and its anonymous content.
#[derive(Debug)]
struct InputButton {
    node: NodeId,
    kind: ButtonKind,
    /// What it says is in this text node; an image is in this `img`.
    part: NodeId,
    /// A file input's `ruin-file-name`'s text.
    name: Option<NodeId>,
    /// The files a user chose, as the host names them.
    files: Vec<String>,
    /// A color input's color, as `#rrggbb`.
    color: String,
}

/// The document's inputs that a user presses.
#[derive(Debug, Default)]
pub(crate) struct InputButtons {
    list: Vec<InputButton>,
}

impl Document {
    /// Makes `input` element `node` a button of `kind`. The caller has emptied it, and records what's added and marks
    /// the tree restructured.
    pub(crate) fn make_input_button(&mut self, node: NodeId, kind: ButtonKind) {
        let (part, name) = match kind {
            ButtonKind::Image => (self.new_element(node, "img", &[]), None),
            ButtonKind::Color => (self.new_element(node, "ruin-swatch", &[]), None),
            ButtonKind::File => {
                let button = self.new_element(node, "ruin-file-button", &[]);
                let name = self.new_element(node, "ruin-file-name", &[]);
                (self.new_text(button), Some(self.new_text(name)))
            }
            _ => (self.new_text(node), None),
        };
        self.buttons.list.push(InputButton {
            node,
            kind,
            part,
            name,
            files: Vec::new(),
            color: String::new(),
        });
        let i = self.buttons.list.len() - 1;
        self.read_color(i);
        self.show_input_button(i);
    }

    /// Reads color input `i`'s `value`: black when it isn't a color.
    fn read_color(&mut self, i: usize) -> bool {
        let b = &self.buttons.list[i];
        if b.kind != ButtonKind::Color {
            return false;
        }
        let color = opaque_hex(self.attr(b.node, "value").unwrap_or(""));
        std::mem::replace(&mut self.buttons.list[i].color, color.clone()) != color
    }

    /// Sets input button `node`'s value, as [`Document::set_value`] does: a color input's color, or what another says.
    /// A file input's is the user's to give.
    pub(crate) fn set_input_button_value(&mut self, node: NodeId, value: &str) -> Option<Change> {
        let i = self.input_button(node)?;
        Some(match self.buttons.list[i].kind {
            ButtonKind::File => Change::Failed(SetError::NotTaken),
            ButtonKind::Color => {
                let color = opaque_hex(value);
                let changed = std::mem::replace(&mut self.buttons.list[i].color, color.clone()) != color;
                if changed {
                    self.show_input_button(i);
                }
                Change::when(changed)
            }
            _ => self.set_attr(node, "value", Some(value)),
        })
    }

    /// Puts color input `node` back to its `value`. Returns whether that changed it.
    pub(crate) fn reset_color(&mut self, node: NodeId) -> bool {
        let Some(i) = self.input_button(node) else { return false };
        let changed = self.read_color(i);
        if changed {
            self.show_input_button(i);
        }
        changed
    }

    /// Whether `node` is `<input type="color">`.
    pub(crate) fn is_color(&self, node: NodeId) -> bool {
        self.input_button_kind(node) == Some(ButtonKind::Color)
    }

    fn new_text(&mut self, parent: NodeId) -> NodeId {
        let text = self.tree.create(NodeKind::Text("".into()), Span::default());
        self.tree.append(parent, text);
        text
    }

    /// Shows what input button `i` says: its label, its picture, or its files.
    fn show_input_button(&mut self, i: usize) {
        let b = &self.buttons.list[i];
        let (node, part) = (b.node, b.part);
        let value = |default: &str| self.attr(node, "value").unwrap_or(default).to_string();
        match b.kind {
            ButtonKind::Button => _ = self.set_text(part, &value("")),
            ButtonKind::Submit => _ = self.set_text(part, &value("Submit")),
            ButtonKind::Reset => _ = self.set_text(part, &value("Reset")),
            ButtonKind::Image => {
                for name in ["src", "alt"] {
                    let value = self.attr(node, name).map(str::to_string);
                    if self.attr(part, name) != value.as_deref() {
                        self.set_attr(part, name, value.as_deref());
                    }
                }
            }
            ButtonKind::Color => {
                let style = format!("background-color: {}", b.color);
                self.set_attr(part, "style", Some(&style));
            }
            ButtonKind::File => {
                let many = self.attr(node, "multiple").is_some();
                let names = match &b.files[..] {
                    [] if many => "No files chosen".to_string(),
                    [] => "No file chosen".to_string(),
                    [one] => file_name(one).to_string(),
                    more => format!("{} files", more.len()),
                };
                let name = b.name;
                self.set_text(part, if many { "Choose files" } else { "Choose file" });
                if let Some(name) = name {
                    self.set_text(name, &names);
                }
            }
        }
        self.check_validity(node);
    }

    fn input_button(&self, node: NodeId) -> Option<usize> {
        self.buttons.list.iter().position(|b| b.node == node)
    }

    /// What kind of button input `node` is, if it's one.
    pub(crate) fn input_button_kind(&self, node: NodeId) -> Option<ButtonKind> {
        self.input_button(node).map(|i| self.buttons.list[i].kind)
    }

    /// Whether Enter, Space and a pad's confirm button press `node`, an element that takes the focus: a `button`, or an
    /// `input` that's one.
    pub(crate) fn is_pressed(&self, node: NodeId) -> bool {
        self.tag_name(node) == Some("button") || self.input_button(node).is_some()
    }

    /// Whether `node` is a button of its form's that does what `kind` does: `type="submit"` (a `button`'s without a
    /// type) or `type="reset"`. A disabled one does nothing.
    pub(crate) fn is_form_button(&self, node: NodeId, kind: ButtonKind) -> bool {
        if self.is_disabled(node) {
            return false;
        }
        let own = match self.tag_name(node) {
            Some("button") => match ButtonKind::of(self.attr(node, "type")) {
                Some(k @ (ButtonKind::Button | ButtonKind::Reset)) => k,
                _ => ButtonKind::Submit,
            },
            _ => match self.input_button_kind(node) {
                Some(ButtonKind::Image) => ButtonKind::Submit,
                Some(k) => k,
                None => return false,
            },
        };
        own == kind
    }

    /// Takes in a change to an attribute of an input button. Returns whether `node` is one.
    pub(crate) fn input_button_attr_changed(&mut self, node: NodeId, name: &str) -> bool {
        let Some(i) = self.input_button(node) else { return false };
        if matches!(name, "value" | "src" | "alt" | "multiple") {
            if name == "value" {
                self.read_color(i);
            }
            self.show_input_button(i);
        }
        true
    }

    /// Lets go of the input buttons whose nodes were removed from the tree.
    pub(crate) fn forget_input_buttons(&mut self) {
        let tree = &self.tree;
        self.buttons.list.retain(|b| tree.get(b.node).is_some());
    }

    /// Lets go of input button `node`, which its `type` makes something else.
    pub(crate) fn drop_input_button(&mut self, node: NodeId) {
        self.buttons.list.retain(|b| b.node != node);
    }

    /// An input button's value: its `value` attribute, or a file input's first file.
    pub(crate) fn input_button_value(&self, node: NodeId) -> Option<&str> {
        let b = &self.buttons.list[self.input_button(node)?];
        Some(match b.kind {
            ButtonKind::File => b.files.first().map_or("", String::as_str),
            ButtonKind::Color => &b.color,
            _ => self.attr(node, "value").unwrap_or(""),
        })
    }

    /// Whether input button `node` breaks a constraint: a `required` file input with no file. `None` when it isn't one.
    pub(crate) fn input_button_missing(&self, node: NodeId) -> Option<bool> {
        let b = &self.buttons.list[self.input_button(node)?];
        Some(b.kind == ButtonKind::File && b.files.is_empty() && self.attr(node, "required").is_some())
    }

    /// The files `user` chose in `<input type="file">` `node`, by the path or name the app has for each: what the app
    /// calls once its own file dialog, which it opens when the input is activated, answers. The input shows their
    /// names. Without `multiple` it takes the first alone, and none empties it. Fails when `node` isn't a file input. [`EventKind::Edited`] says that they
    /// changed in the event log.
    ///
    /// ```
    /// use ruin::{Document, User};
    ///
    /// let mut doc = Document::from_html("open.html", r#"<input id="picture" type="file" accept="image/*" required>"#);
    /// let picture = doc.element_by_id("picture").unwrap();
    /// assert_eq!(doc.is_valid(picture), Some(false));
    /// doc.choose_files(User::FIRST, picture, &["/home/ada/cat.png"]);
    /// assert_eq!(doc.files(picture), ["/home/ada/cat.png"]);
    /// assert_eq!(doc.is_valid(picture), Some(true));
    /// ```
    pub fn choose_files(&mut self, user: User, node: NodeId, files: &[&str]) -> Change {
        let Some(i) = self
            .input_button(node)
            .filter(|&i| self.buttons.list[i].kind == ButtonKind::File)
        else {
            return Change::Failed(self.why_not(node));
        };
        let most = if self.attr(node, "multiple").is_some() {
            files.len()
        } else {
            1
        };
        let files: Vec<String> = files.iter().take(most).map(|f| f.to_string()).collect();
        if self.buttons.list[i].files == files {
            return Change::Unchanged;
        }
        self.buttons.list[i].files = files;
        self.set_state(node, ElementState::USER_INTERACTED, true);
        self.show_input_button(i);
        self.log_edit(user, node);
        Change::Changed
    }

    /// The files chosen in `<input type="file">` `node`, as [`Document::choose_files`] was given them. Empty for
    /// anything else.
    pub fn files(&self, node: NodeId) -> &[String] {
        self.input_button(node).map_or(&[], |i| &self.buttons.list[i].files)
    }

    /// Forgets the files chosen in `node`. Returns whether there were any.
    pub(crate) fn clear_files(&mut self, node: NodeId) -> bool {
        let Some(i) = self.input_button(node) else { return false };
        let had = !std::mem::take(&mut self.buttons.list[i].files).is_empty();
        if had {
            self.show_input_button(i);
        }
        had
    }

    /// Logs that `node`'s value changed.
    pub(crate) fn log_edit(&mut self, user: User, node: NodeId) {
        if self.events.enabled() {
            self.emit_event(Event::new(user, node, EventKind::Edited));
        }
    }

    /// What a click on a `label` does for what it names that isn't a checkbox: presses a button or file input, and puts
    /// the focus in a text field or select. `None` when `node` isn't a label of one.
    pub(crate) fn activate_labelled(&mut self, user: User, node: NodeId) -> Option<KeyOutcome> {
        if self.tag_name(node) != Some("label") {
            return None;
        }
        let labelled = |n: NodeId| matches!(self.tag_name(n), Some("input" | "textarea" | "select" | "button"));
        let target = match self.attr(node, "for") {
            Some(id) => self.element_by_id(id).filter(|&n| labelled(n))?,
            None => self.tree.descendants(node).find(|&n| n != node && labelled(n))?,
        };
        if !self.is_focusable(target) {
            return None;
        }
        if self.is_pressed(target) {
            return Some(KeyOutcome::Activated(target));
        }
        self.focus(user, Some(target), FocusFrom::Pointer)
            .changed()
            .then_some(KeyOutcome::Focused(target))
    }
}

/// The CSS color `value` as a color input has it, `#rrggbb` without its alpha: black for text that isn't one.
fn opaque_hex(value: &str) -> String {
    let c = crate::style::values::color_text(value).unwrap_or(crate::style::values::Color::BLACK);
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// A path's last part, whichever way it leans.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).find(|p| !p.is_empty()).unwrap_or(path)
}

#[cfg(test)]
mod tests;
