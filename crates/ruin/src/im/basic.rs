//! The basic widgets: text, buttons, checkboxes, sliders, fields, containers, windows and sections.

use std::fmt::{Display, Write as _};
use std::ops::RangeInclusive;

#[cfg(feature = "code-editor")]
use crate::components::CodeOptions;
use crate::components::slider;
use crate::document::NodeId;

use crate::im::{Kind, Response, Stored, Ui, hash_str, mix, shown_part};

impl Ui<'_> {
    /// A line of text: `ui.text("hello")`, or `ui.text(format_args!("{fps} fps"))` without allocating.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let fps = 60;
    /// # im.frame(&mut doc, |ui| {
    /// ui.text("Hello");
    /// ui.text(format_args!("{fps} fps"));
    /// # });
    /// ```
    #[track_caller]
    pub fn text(&mut self, text: impl Display) -> Response {
        let s = self.widget(Kind::Text, None);
        self.set_shown(self.slot(s).label, text);
        self.response(s, false, false)
    }

    /// A button: [`Response::clicked`] when it's activated.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let mut saves = 0;
    /// # im.frame(&mut doc, |ui| {
    /// if ui.button("Save").clicked() {
    ///     saves += 1;
    /// }
    /// # });
    /// ```
    #[track_caller]
    pub fn button(&mut self, label: &str) -> Response {
        let s = self.widget(Kind::Button, Some(label));
        self.set_label(s, shown_part(label));
        let clicked = self.slot(s).input.clicks > 0;
        self.response(s, clicked, false)
    }

    /// A checkbox for `value`, which a click turns over.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let (mut vsync, mut restart) = (true, false);
    /// # im.frame(&mut doc, |ui| {
    /// if ui.checkbox("Vsync", &mut vsync).changed() {
    ///     restart = true; // `vsync` has its new value already
    /// }
    /// # });
    /// ```
    #[track_caller]
    pub fn checkbox(&mut self, label: &str, value: &mut bool) -> Response {
        let s = self.widget(Kind::Check, Some(label));
        self.set_label(s, shown_part(label));
        let flips = self.slot(s).input.clicks;
        if flips % 2 == 1 {
            *value = !*value;
        }
        self.show_flag(s, "on", *value);
        self.response(s, flips > 0, flips % 2 == 1)
    }

    /// A radio button that sets `current` to `value`, shown on while they're equal.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # im.frame(&mut doc, |ui| {
    /// #[derive(PartialEq)]
    /// enum Quality { Low, High }
    /// let mut quality = Quality::High; // kept by your app between frames
    /// ui.radio("Low", &mut quality, Quality::Low);
    /// ui.radio("High", &mut quality, Quality::High);
    /// # });
    /// ```
    #[track_caller]
    pub fn radio<T: PartialEq>(&mut self, label: &str, current: &mut T, value: T) -> Response {
        let s = self.widget(Kind::Radio, Some(label));
        self.set_label(s, shown_part(label));
        let clicked = self.slot(s).input.clicks > 0;
        let changed = clicked && *current != value;
        let on = changed || *current == value;
        if changed {
            *current = value;
        }
        self.show_flag(s, "on", on);
        self.response(s, clicked, changed)
    }

    /// A slider for `value` in `range`: pressing or dragging on its track sets it, and so do the arrow keys, Page Up
    /// and Down, Home and End while it has the focus.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let mut volume = 0.5;
    /// # im.frame(&mut doc, |ui| {
    /// ui.slider("Volume", &mut volume, 0.0..=1.0);
    /// # });
    /// ```
    #[track_caller]
    pub fn slider(&mut self, label: &str, value: &mut f32, range: RangeInclusive<f32>) -> Response {
        let s = self.widget(Kind::Slider, Some(label));
        self.set_label(s, shown_part(label));
        let (lo, hi) = (*range.start(), *range.end());
        let span = hi - lo;
        let slot = self.slot(s);
        let mut changed = false;
        if let Some((x, y)) = slot.input.drag.or(slot.input.press)
            && let Some((t, _)) = slot.handle.and_then(|track| self.doc.fraction_in(track, x, y))
        {
            let v = lo + t * span;
            changed = v != *value;
            *value = v;
        }
        let track = self.slot(s).handle.expect("a slider has a track");
        for i in 0..self.cx.keys.len() {
            let k = &self.cx.keys[i];
            if k.slot == Some(s)
                && let Some(v) = slider::key(self.doc, k.user, track, k.key, *value, (lo, hi))
            {
                changed = true;
                *value = v;
            }
        }
        let t = if span > 0.0 {
            ((*value - lo) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.slot(s).shown != t {
            self.cx.slots[s as usize].shown = t;
            let (fill, rail) = (self.slot(s).fill, self.slot(s).rail);
            self.set_shift(fill, t * 100.0);
            self.set_shift(rail, t * 100.0);
        }
        let v = *value;
        self.set_shown(self.slot(s).value, format_args!("{v:.2}"));
        slider::name(self.doc, track, shown_part(label));
        let says = mix(
            mix(u64::from(v.to_bits()), u64::from(lo.to_bits())),
            u64::from(hi.to_bits()) + 1,
        );
        if self.slot(s).shown_hash != says {
            self.cx.slots[s as usize].shown_hash = says;
            slider::describe(self.doc, track, v, (lo, hi), &format!("{v:.2}"));
        }
        self.response(s, false, changed)
    }

    /// A progress bar, `fraction` (0 to 1) of the way along.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let (loaded, total) = (3, 12);
    /// # im.frame(&mut doc, |ui| {
    /// ui.progress(loaded as f32 / total as f32);
    /// # });
    /// ```
    #[track_caller]
    pub fn progress(&mut self, fraction: f32) -> Response {
        let s = self.widget(Kind::Progress, None);
        let t = fraction.clamp(0.0, 1.0);
        if self.slot(s).shown != t {
            self.cx.slots[s as usize].shown = t;
            let fill = self.slot(s).fill;
            self.set_shift(fill, t * 100.0);
        }
        let percent = (t * 100.0).round();
        self.set_shown(self.slot(s).value, format_args!("{percent}%"));
        self.response(s, false, false)
    }

    /// A text field for `value`: typing in it changes `value`, and changing `value` changes what it shows.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let mut name = String::new();
    /// # let mut joined = None;
    /// # im.frame(&mut doc, |ui| {
    /// let field = ui.input_text("Name", &mut name);
    /// if field.submitted() {
    ///     joined = Some(name.clone()); // Enter was pressed in it
    /// }
    /// # });
    /// ```
    #[track_caller]
    pub fn input_text(&mut self, label: &str, value: &mut String) -> Response {
        self.text_field(Kind::Input, label, value)
    }

    /// A multiline text field bound both ways. Enter inserts a line break; it does not submit.
    /// Resize it with CSS on `.ru-textarea` (four control rows tall by default).
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let mut notes = String::new();
    /// # im.frame(&mut doc, |ui| {
    /// ui.input_text_multiline("Notes", &mut notes);
    /// # });
    /// ```
    #[track_caller]
    pub fn input_text_multiline(&mut self, label: &str, value: &mut String) -> Response {
        self.text_field(Kind::Textarea, label, value)
    }

    /// A code editor for `value`, as VS Code's: with its keys, several cursors, undo, and the colors, languages and themes
    /// that the page was given from its extensions ([`Document::set_code_extensions`](crate::Document::set_code_extensions)).
    /// Typing in it changes `value`, and a `value` changed elsewhere is a newly opened file to it. Resize it with CSS
    /// on `.ru-code` (20 lines tall by default).
    ///
    /// The [`Response`]'s node has the editor and its label in it. The editor, for
    /// [`Document::code_editor`](crate::Document::code_editor), is the first.
    ///
    /// ```
    /// # use ruin::im::CodeOptions;
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let mut source = String::from("fn main() {}");
    /// # im.frame(&mut doc, |ui| {
    /// ui.code_editor("Source", &mut source, CodeOptions::new("rust"));
    /// # });
    /// ```
    #[cfg(feature = "code-editor")]
    #[track_caller]
    pub fn code_editor(&mut self, label: &str, value: &mut String, options: CodeOptions<'_>) -> Response {
        let response = self.text_field(Kind::CodeEditor, label, value);
        let editor = self.doc.tree().node(response.node()).first_child();
        options.apply(self.doc, editor.expect("a code editor"));
        response
    }

    #[track_caller]
    fn text_field(&mut self, kind: Kind, label: &str, value: &mut String) -> Response {
        let hints = self.cx.pending_hints.take();
        let s = self.widget(kind, Some(label));
        self.set_label(s, shown_part(label));
        let field = self.slot(s).body.expect("a text field");
        self.apply_hints(s, field, hints);
        let edited = self.slot(s).input.edited;
        let typed = self.doc.value(field).unwrap_or("");
        let changed = edited && typed != value.as_str();
        if changed {
            value.clear();
            value.push_str(typed);
        } else if typed != value.as_str() {
            self.doc.set_value(field, value);
        }
        self.response(s, false, changed)
    }

    /// A line between widgets.
    #[track_caller]
    pub fn separator(&mut self) -> Response {
        let s = self.widget(Kind::Separator, None);
        self.response(s, false, false)
    }

    /// Empty space `height` pixels tall: what a list draws in place of the rows it leaves out. What it's in stays scrolled
    /// as it is when the height changes, with no `overflow-anchor: none`.
    #[track_caller]
    pub fn space(&mut self, height: f32) -> Response {
        let s = self.widget(Kind::Space, None);
        let h = height.max(0.0);
        if self.slot(s).shown != h {
            self.cx.slots[s as usize].shown = h;
            let node = self.slot(s).node;
            let mut buf = std::mem::take(&mut self.cx.scratch);
            buf.clear();
            _ = write!(buf, "height: {h}px");
            self.cx.set_own_style(self.doc, s, &buf);
            self.doc.place_by_hand(node);
            self.cx.scratch = buf;
        }
        self.response(s, false, false)
    }

    /// Widgets side by side.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let (mut saved, mut open) = (false, true);
    /// # im.frame(&mut doc, |ui| {
    /// ui.row(|ui| {
    ///     if ui.button("Save").clicked() {
    ///         saved = true;
    ///     }
    ///     if ui.button("Cancel").clicked() {
    ///         open = false;
    ///     }
    /// });
    /// # });
    /// ```
    #[track_caller]
    pub fn row<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        let s = self.widget(Kind::Row, None);
        self.inside(s, build)
    }

    /// Widgets one under another, as one item: a card in a grid, say.
    #[track_caller]
    pub fn group<R>(&mut self, build: impl FnOnce(&mut Self) -> R) -> R {
        let s = self.widget(Kind::Group, None);
        self.inside(s, build)
    }

    /// Widgets in a grid of `columns` equal columns, filled a row at a time.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # im.frame(&mut doc, |ui| {
    /// ui.grid(3, |ui| {
    ///     for key in ["7", "8", "9", "4", "5", "6", "1", "2", "3"] {
    ///         ui.button(key);
    ///     }
    /// });
    /// # });
    /// ```
    #[track_caller]
    pub fn grid<R>(&mut self, columns: u16, build: impl FnOnce(&mut Self) -> R) -> R {
        let s = self.widget(Kind::Grid, None);
        let n = f32::from(columns.max(1));
        if self.slot(s).shown != n {
            self.cx.slots[s as usize].shown = n;
            let mut buf = std::mem::take(&mut self.cx.scratch);
            buf.clear();
            _ = write!(buf, "grid-template-columns: repeat({n}, 1fr)");
            self.cx.set_own_style(self.doc, s, &buf);
            self.cx.scratch = buf;
        }
        self.inside(s, build)
    }

    /// A window with a title bar to drag it by, over the page; its widgets are built inside it.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let mut volume = 0.5;
    /// # im.frame(&mut doc, |ui| {
    /// ui.window("Settings", |ui| {
    ///     ui.slider("Volume", &mut volume, 0.0..=1.0);
    /// });
    /// // The next window starts out here, until it's dragged.
    /// ui.at(400.0, 40.0).window("Help", |ui| {
    ///     ui.text("Drag a window by its title.");
    /// });
    /// # });
    /// ```
    #[track_caller]
    pub fn window<R>(&mut self, title: &str, build: impl FnOnce(&mut Self) -> R) -> R {
        let at = self.cx.pending_at;
        let s = self.widget(Kind::Window, Some(title));
        self.set_label(s, shown_part(title));
        let slot = &self.cx.slots[s as usize];
        let (id, node, input) = (slot.id, slot.node, slot.input);
        let windows = &mut self.cx.windows;
        let st = self.cx.state.entry(id).or_insert_with(|| {
            let k = *windows as f32;
            *windows += 1;
            Stored {
                pos: at.unwrap_or((20.0 + 30.0 * k, 20.0 + 30.0 * k)),
                ..Stored::default()
            }
        });
        if let Some(at) = input.press {
            st.grab = Some((at, st.pos));
        }
        if let (Some((from, pos)), Some(at)) = (st.grab, input.drag) {
            st.pos = (pos.0 + at.0 - from.0, pos.1 + at.1 - from.1);
        }
        if input.released {
            st.grab = None;
        }
        let pos = st.pos;
        self.doc.set_translate(node, Some(pos));
        self.inside(s, build)
    }

    /// A section with a header that opens and closes it: `build` runs while it's open. Returns what `build` did,
    /// if it ran.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # let mut fov = 90.0;
    /// # im.frame(&mut doc, |ui| {
    /// ui.collapsing("Advanced", |ui| {
    ///     ui.slider("Field of view", &mut fov, 60.0..=120.0);
    /// });
    /// ui.default_open().collapsing("About", |ui| ui.text("Version 1.0")); // open at first
    /// # });
    /// ```
    #[track_caller]
    pub fn collapsing<R>(&mut self, label: &str, build: impl FnOnce(&mut Self) -> R) -> Option<R> {
        self.fold(Kind::Collapse, label, build)
    }

    /// A node of a tree: a [`Ui::collapsing`] section drawn as a line, its children indented under it.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # im.frame(&mut doc, |ui| {
    /// ui.tree_node("src", |ui| {
    ///     ui.text("lib.rs");
    ///     ui.tree_node("bin", |ui| ui.text("main.rs"));
    /// });
    /// # });
    /// ```
    #[track_caller]
    pub fn tree_node<R>(&mut self, label: &str, build: impl FnOnce(&mut Self) -> R) -> Option<R> {
        self.fold(Kind::Tree, label, build)
    }

    #[track_caller]
    pub(crate) fn fold<R>(&mut self, kind: Kind, label: &str, build: impl FnOnce(&mut Self) -> R) -> Option<R> {
        let first = std::mem::take(&mut self.cx.pending_open);
        let s = self.widget(kind, Some(label));
        self.set_label(s, shown_part(label));
        let slot = self.slot(s);
        let (id, clicks) = (slot.id, slot.input.clicks);
        let st = self.cx.state.entry(id).or_insert(Stored {
            open: first,
            ..Stored::default()
        });
        if clicks % 2 == 1 {
            st.open = !st.open;
        }
        let open = st.open;
        self.show_flag(s, "open", open);
        self.inside(s, |ui| open.then(|| build(ui)))
    }

    /// A line plot of `values`, scaled to fit.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # im.frame(&mut doc, |ui| {
    /// let frame_times = [16.1, 16.8, 15.9, 22.5, 16.0];
    /// ui.plot_lines("Frame time", &frame_times);
    /// # });
    /// ```
    #[track_caller]
    pub fn plot_lines(&mut self, label: &str, values: &[f32]) -> Response {
        let s = self.widget(Kind::Plot, Some(label));
        self.set_label(s, shown_part(label));
        let (lo, hi) = values.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &v| {
            (lo.min(v), hi.max(v))
        });
        let range = if hi > lo { hi - lo } else { 1.0 };
        let mut buf = std::mem::take(&mut self.cx.scratch);
        buf.clear();
        let step = if values.len() > 1 {
            100.0 / (values.len() - 1) as f32
        } else {
            0.0
        };
        for (i, &v) in values.iter().enumerate() {
            let y = 31.0 - (v - lo) / range * 30.0;
            _ = write!(buf, "{:.1},{:.1} ", i as f32 * step, y);
        }
        let hash = hash_str(&buf);
        if self.slot(s).shown_hash != hash {
            self.cx.slots[s as usize].shown_hash = hash;
            if let Some(line) = self.slot(s).fill {
                self.doc.set_attr(line, "points", Some(buf.trim_end()));
            }
        }
        self.cx.scratch = buf;
        self.response(s, false, false)
    }

    /// Markup of the page's own, in a `div`: parsed again only when it changes.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # im.frame(&mut doc, |ui| {
    /// ui.html("Press <kbd>F</kbd> to <b>open the door</b>");
    /// # });
    /// ```
    #[track_caller]
    pub fn html(&mut self, markup: &str) -> Response {
        let s = self.widget(Kind::Html, None);
        let hash = hash_str(markup);
        if self.slot(s).shown_hash != hash {
            self.cx.slots[s as usize].shown_hash = hash;
            let node = self.slot(s).node;
            let kids: Vec<NodeId> = self.doc.tree().children(node).collect();
            for k in kids {
                _ = self.doc.remove(k);
            }
            _ = self.doc.insert_html(node, None, markup);
        }
        self.response(s, false, false)
    }
}
