//! `display: -ruin-layout(<name>)`: an element that lays its children out with a layout the app defined (see
//! `ruin::layout::custom`), and its children, the layout's items.

use super::*;

/// What custom layouts make of an element: the layout it lays its children out with, and the one it's an item of.
/// One group, kept only by the elements either is set for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomLayoutUse {
    /// The name in its `display: -ruin-layout(<name>)`, which [`Display::Layout`] goes with.
    pub name: Option<Arc<str>>,
    /// Its parent's layout's name, when its parent lays it out with one: its inputs as an item are read from its
    /// own custom properties, so a change of them lays it out again.
    pub item_of: Option<Arc<str>>,
}

impl ComputedStyle {
    /// The custom layout it lays its children out with: the name in its `display: -ruin-layout(<name>)`.
    pub fn layout_name(&self) -> Option<&Arc<str>> {
        self.custom_layout.as_ref()?.name.as_ref()
    }

    /// The custom layout it's an item of: its parent's [`ComputedStyle::layout_name`].
    pub fn layout_item_of(&self) -> Option<&Arc<str>> {
        self.custom_layout.as_ref()?.item_of.as_ref()
    }

    /// Sets the custom layout it lays its children out with (by `display`).
    pub fn set_layout_name(&mut self, name: Option<Arc<str>>) {
        self.set_custom_layout(|c| c.name = name);
    }

    /// Sets the custom layout it's an item of, from its parent's style.
    pub fn set_layout_item_of(&mut self, parent: &ComputedStyle) {
        let of = match parent.display {
            Display::Layout => parent.layout_name().cloned(),
            // What's in one with no box is an item of the layout that's in.
            Display::Contents => parent.layout_item_of().cloned(),
            _ => None,
        };
        if of.as_ref() != self.layout_item_of() {
            self.set_custom_layout(|c| c.item_of = of);
        }
    }

    fn set_custom_layout(&mut self, f: impl FnOnce(&mut CustomLayoutUse)) {
        let mut c = self.custom_layout.as_deref().cloned().unwrap_or_default();
        f(&mut c);
        self.custom_layout = (c != CustomLayoutUse::default()).then(|| Arc::new(c));
    }

    /// Whether a change of its custom properties from `other`'s can move a box: those are the inputs of the
    /// custom layout it lays its children out with or is an item of.
    pub(crate) fn custom_layout_inputs_differ(&self, other: &ComputedStyle) -> bool {
        (self.custom_layout.is_some() || other.custom_layout.is_some()) && self.custom != other.custom
    }
}
