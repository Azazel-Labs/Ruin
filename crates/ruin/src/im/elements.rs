//! Elements of the page's own in immediate mode ([`Ui::element`]), and styles of its own on any widget
//! ([`Ui::style`]).

use std::panic::Location;

use super::{Context, Kind, Problem, Response, Ui, hash_str, mix};
use crate::document::Document;
use crate::dom::markup::{BUILT, is_void};
use crate::hash::FastMap;

/// A widget's style attribute when the page gave it declarations: the widget's own, and the page's after them.
struct Styled {
    own: String,
    page: String,
}

impl Styled {
    /// The style attribute they make: the page's come last, so they win.
    fn write(&self, doc: &mut Document, node: crate::document::NodeId) {
        let own = self.own.trim_end_matches(|c: char| c == ';' || c.is_whitespace());
        if own.is_empty() {
            doc.set_attr(node, "style", Some(&self.page));
        } else {
            doc.set_attr(node, "style", Some(&format!("{own}; {}", self.page)));
        }
    }
}

/// The widgets with declarations from [`Ui::style`], by their slots: the others keep nothing for it.
#[derive(Default)]
pub(super) struct Styles {
    of: FastMap<u32, Styled>,
    /// What [`Ui::style`] gave the next widget.
    pub(super) pending: String,
}

impl Styles {
    /// Slot `s`'s widget is gone.
    pub(super) fn forget(&mut self, s: u32) {
        if !self.of.is_empty() {
            self.of.remove(&s);
        }
    }
}

impl Context {
    /// Puts the declarations waiting for the next widget on slot `s`'s, and takes off those of the last frame,
    /// if they changed.
    pub(super) fn apply_style(&mut self, doc: &mut Document, s: u32) {
        let Styles { of, pending } = &mut self.styles;
        if pending.is_empty() && of.is_empty() {
            return;
        }
        let node = self.slots[s as usize].node;
        match of.get_mut(&s) {
            Some(st) if st.page == *pending => {}
            Some(_) if pending.is_empty() => {
                let own = of.remove(&s).expect("it was just found").own;
                doc.set_attr(node, "style", Some(&*own).filter(|o| !o.is_empty()));
            }
            Some(st) => {
                st.page.clone_from(pending);
                st.write(doc, node);
            }
            None if pending.is_empty() => {}
            None => {
                let own = doc.attr(node, "style").unwrap_or_default().to_owned();
                let st = Styled {
                    own,
                    page: pending.clone(),
                };
                st.write(doc, node);
                of.insert(s, st);
            }
        }
        pending.clear();
    }

    /// Sets the style widget `s` has of its own, keeping what [`Ui::style`] gave it after it.
    pub(super) fn set_own_style(&mut self, doc: &mut Document, s: u32, own: &str) {
        let node = self.slots[s as usize].node;
        match self.styles.of.get_mut(&s) {
            Some(st) if st.own == own => {}
            Some(st) => {
                own.clone_into(&mut st.own);
                st.write(doc, node);
            }
            None => {
                doc.set_attr(node, "style", Some(own).filter(|o| !o.is_empty()));
            }
        }
    }
}

/// Whether [`Ui::element`] can build a `tag`, or why not.
#[doc(hidden)]
pub fn element_tag(tag: &str) -> Result<(), String> {
    let of_the_apps_own = tag.contains('-')
        && tag.starts_with(|c: char| c.is_ascii_lowercase())
        && tag
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if is_void(tag) {
        let instead = match tag {
            "hr" => "`separator` builds a line",
            "input" => "`input_text`, `checkbox` and the others build fields",
            _ => "`html` puts one in",
        };
        Err(format!("a `{tag}` element holds nothing: {instead}"))
    } else if BUILT.contains(&tag) || of_the_apps_own {
        Ok(())
    } else {
        Err(format!(
            "`{tag}` isn't an element `element` builds: give it a tag in small letters, such as `li`, not markup"
        ))
    }
}

impl Ui<'_> {
    /// An element of the page's own, such as an `li` or a `section`, with the widgets `build` makes in it, and
    /// what `build` returned. It has no look of Ruin's: give it classes with [`Ui::class`], or a style with
    /// [`Ui::style`].
    ///
    /// ```
    /// # let mut doc = ruin::document::Document::new();
    /// # let mut im = ruin::im::Context::new(&mut doc);
    /// # im.frame(&mut doc, |ui| {
    /// let (card, _) = ui.class("card").element("button", |ui| {
    ///     ui.text("Iron sword");
    ///     ui.text("12 gold");
    /// });
    /// if card.clicked() {
    ///     // buy it
    /// }
    /// # });
    /// ```
    ///
    /// `tag` is an element's name, or the name of one the app defined ([`Document::define_element`]); the method of the
    /// same name in [`ruin::widgets`] takes markup instead. A widget with another tag is another widget, whose
    /// element is made anew.
    ///
    /// [`Response::clicked`] is for a `button`, or an `a` with an address, wherever in it the click was, as in
    /// the rest of Ruin: a key or a gamepad can press those, and a screen reader says so. So make a card that's
    /// clicked a `button`.
    ///
    /// A `tag` that isn't an element's name, or that holds nothing (`br`, `hr`, `img`, `input`), is one of
    /// [`Context::problems`], and a `div` is built in its place.
    #[track_caller]
    pub fn element<R>(&mut self, tag: &str, build: impl FnOnce(&mut Self) -> R) -> (Response, R) {
        let at = Location::caller();
        let tag = match element_tag(tag) {
            Ok(()) => tag,
            Err(message) => {
                let location = self.cx.outer.unwrap_or(at);
                self.cx.problems.push(Problem { message, location });
                "div"
            }
        };
        let id = mix(self.cx.make_id(Kind::Element, None), hash_str(tag));
        self.cx.pending_tag.clear();
        self.cx.pending_tag.push_str(tag);
        let s = self.cx.place(self.doc, Kind::Element, id, at);
        let input = self.slot(s).input;
        let r = self.response(s, input.clicks > 0, input.edited);
        (r, self.inside(s, build))
    }

    /// Gives the next widget declarations of the page's own, as its style attribute has them
    /// (`"width: 40%; color: gold"`): for what changes with the app's values, as a class's rules can't. They win
    /// over the widget's own and over the style sheets', and are gone in the first frame that doesn't give them.
    /// Given twice, both are the widget's. One that can't be read is left out, as in a style attribute.
    pub fn style(&mut self, css: &str) -> &mut Self {
        let pending = &mut self.cx.styles.pending;
        if !pending.is_empty() {
            pending.push_str("; ");
        }
        pending.push_str(css);
        self
    }
}
