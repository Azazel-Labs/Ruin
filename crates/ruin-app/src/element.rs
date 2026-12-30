//! An element of a page, by its name.

use std::fmt::Display;
use std::sync::Arc;

use ruin::document::{ElementMut, FocusFrom, NodeId, User};
use ruin::{Change, ElementRef, SetError};

use crate::page::Live;
use crate::{Page, PageError, Rect};

/// An element of a page, by its name: its `id`, or the list it's a row of and its key there.
///
/// It's looked up each time it's used, which costs next to nothing while it's still the same one. So it can be kept, and still
/// works when the element was taken away and made anew. While the page has none, all but [`Element::exists`] fail, and say which it was.
///
/// What sets something returns whether that changed anything. A page whose markup reads your values (`{{gold}}`) rarely needs it: set
/// the value.
#[derive(Debug, uniffi::Object)]
pub struct Element {
    page: Arc<Page>,
    name: ElementRef,
    /// What it's called in an error: the `id`, and the key.
    id: String,
    key: Option<String>,
}

#[uniffi::export]
impl Page {
    /// The element with this `id`, to read and change. It needn't be there yet.
    pub fn element(self: Arc<Self>, id: &str) -> Arc<Element> {
        Arc::new(Element {
            page: self,
            name: ElementRef::id(id),
            id: id.to_owned(),
            key: None,
        })
    }

    /// The row with this key in the list with the `id` `list`, wherever it is now: `<ul id="shop">` with
    /// `<li data-for="item in shop" data-key="item.name">` in it.
    pub fn row(self: Arc<Self>, list: &str, key: &str) -> Arc<Element> {
        Arc::new(Element {
            page: self,
            name: ElementRef::row(list, key),
            id: list.to_owned(),
            key: Some(key.to_owned()),
        })
    }
}

impl Element {
    fn missing(&self) -> PageError {
        let id = self.id.clone();
        match self.key.clone() {
            Some(key) => PageError::NoRow { list: id, key },
            None => PageError::NoElement { id },
        }
    }

    fn with<R>(&self, f: impl FnOnce(&mut Live, NodeId) -> Result<R, PageError>) -> Result<R, PageError> {
        self.page.with(|p| {
            let node = self.name.find(&p.doc).ok_or_else(|| self.missing())?;
            f(p, node)
        })
    }

    fn read<R>(&self, f: impl FnOnce(&ElementMut<'_>) -> R) -> Result<R, PageError> {
        self.with(|p, node| Ok(f(&p.doc.element(node))))
    }

    /// Sets something. `what` is it in an error, "its text".
    fn change(&self, what: &str, f: impl FnOnce(&mut ElementMut<'_>) -> Change) -> Result<bool, PageError> {
        self.with(|p, node| {
            f(&mut p.doc.element(node)).result().map_err(|e| match e {
                SetError::Gone => self.missing(),
                SetError::NotTaken => self.cannot(format!("can't have {what} set")),
                _ => self.cannot(format!("can't have that as {what}")),
            })
        })
    }

    fn cannot(&self, why: impl Display) -> PageError {
        let name = match &self.key {
            Some(key) => format!("the row {key:?} of {:?}", self.id),
            None => format!("{:?}", self.id),
        };
        PageError::Unusable {
            reason: format!("{name}: {why}"),
        }
    }
}

#[uniffi::export]
impl Element {
    /// Whether the page has it now.
    pub fn exists(&self) -> Result<bool, PageError> {
        self.page.with(|p| Ok(self.name.find(&p.doc).is_some()))
    }

    /// All the text in it.
    pub fn text(&self) -> Result<String, PageError> {
        self.read(|e| e.text())
    }

    /// Sets its text, in place of all that was in it.
    pub fn set_text(&self, text: &str) -> Result<bool, PageError> {
        self.change("its text", |e| e.set_text(text))
    }

    /// Puts markup in it, after what's there.
    pub fn append_html(&self, html: &str) -> Result<(), PageError> {
        self.with(|p, node| {
            let added = p.doc.element(node).append_html(html);
            added.map(|_| ()).map_err(|e| self.cannot(e))
        })
    }

    /// Takes it out of the page, with what's in it.
    pub fn remove(&self) -> Result<(), PageError> {
        self.with(|p, node| p.doc.element(node).remove().map_err(|e| self.cannot(e)))
    }

    /// An attribute, or none when it has none of that name.
    pub fn attribute(&self, name: &str) -> Result<Option<String>, PageError> {
        self.read(|e| e.attr(name).map(str::to_owned))
    }

    /// Sets an attribute, or takes it away with none.
    pub fn set_attribute(&self, name: &str, value: Option<String>) -> Result<bool, PageError> {
        self.change("that attribute", |e| e.set_attr(name, value.as_deref()))
    }

    /// Whether it has a class.
    pub fn has_class(&self, name: &str) -> Result<bool, PageError> {
        self.read(|e| e.has_class(name))
    }

    /// Gives it a class, or takes that away.
    pub fn set_class(&self, name: &str, on: bool) -> Result<bool, PageError> {
        self.change("that class", |e| e.set_class(name, on))
    }

    /// Sets a CSS property of its own, `"width"` to `"64%"`, or takes it away with none.
    pub fn set_style(&self, property: &str, value: Option<String>) -> Result<bool, PageError> {
        self.with(|p, node| {
            let set = p.doc.element(node).set_style(property, value.as_deref());
            set.result().map_err(|e| self.cannot(e))
        })
    }

    /// What a text field, slider or select holds, or none for anything else.
    pub fn value(&self) -> Result<Option<String>, PageError> {
        self.read(|e| e.value().map(str::to_owned))
    }

    /// Sets what a text field, slider or select holds. One that shows a value of yours, `data-value="name"`, follows that: set it
    /// instead.
    pub fn set_value(&self, value: &str) -> Result<bool, PageError> {
        self.change("a value", |e| e.set_value(value))
    }

    /// Whether a checkbox or radio button is checked, or none for anything else.
    pub fn checked(&self) -> Result<Option<bool>, PageError> {
        self.read(|e| e.checked())
    }

    /// Checks or unchecks a checkbox or radio button.
    pub fn set_checked(&self, on: bool) -> Result<bool, PageError> {
        self.change("a check mark", |e| e.set_checked(on))
    }

    /// Whether the focus is on it.
    pub fn is_focused(&self) -> Result<bool, PageError> {
        self.read(|e| e.is_focused(User::FIRST))
    }

    /// Puts the focus on it.
    pub fn focus(&self) -> Result<bool, PageError> {
        self.with(|p, node| {
            let focused = p.doc.focus(User::FIRST, Some(node), FocusFrom::Script);
            focused.result().map_err(|_| self.cannot("can't have the focus"))
        })
    }

    /// Scrolls what it's in so that it shows.
    pub fn scroll_into_view(&self) -> Result<(), PageError> {
        self.with(|p, node| {
            p.doc.scroll_into_view(node);
            Ok(())
        })
    }

    /// Where it was when the page was last updated.
    pub fn rect(&self) -> Result<Rect, PageError> {
        let name = self.key.as_ref().unwrap_or(&self.id);
        self.with(|p, node| p.rect(node, name))
    }

    /// Presses and releases the left button in the middle of it, and returns whether the page took it.
    pub fn click(&self) -> Result<bool, PageError> {
        self.page.click_in(self.rect()?)
    }
}
