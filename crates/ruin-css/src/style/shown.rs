//! `display` and `visibility` on their way: a box that's hidden stays while its transition runs.
//!
//! Both are keywords, but one of their values wins while they're on their way: anything against `display: none`,
//! `visible` against `hidden` and `collapse`. So what leaves can fade first. Two other values of `display` switch halfway. As
//! `font-size`'s transition, theirs is sampled into the cascade (see [`crate::style::property::Sample`]): the
//! element has the value of the time in `display` and `visibility`, and its own in [`Own`].

use std::sync::Arc;

use super::computed::{ComputedStyle, Display, Visibility};
use super::property::Sample;

/// The names their samples and tracks go by.
pub const DISPLAY: &str = "display";
pub const VISIBILITY: &str = "visibility";

/// What an element has itself of what a transition or animation gives it another value of for now.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Own {
    /// Pixels: what a transition of `font-size` heads for.
    pub font_size: Option<f32>,
    /// `none` for one on its way out.
    pub display: Option<Display>,
    pub visibility: Option<Visibility>,
}

/// Whether an element shows, as [`crate::style::transition::AnimatedValues`] keeps it for a transition to start from.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// As drawn, and what it has without a running transition where that's another.
    pub display: Display,
    pub display_base: Option<Display>,
    /// The layout that `display` names, if it's a [`Display::Layout`].
    pub layout: Option<Arc<str>>,
    pub visibility: Visibility,
    pub visibility_base: Option<Visibility>,
}

impl Shown {
    pub fn of(style: &ComputedStyle) -> Shown {
        Shown {
            display: style.display,
            display_base: style.display_base(),
            layout: style.layout_name().cloned(),
            visibility: style.visibility,
            visibility_base: style.visibility_base(),
        }
    }

    /// `display` as CSS text.
    pub fn display_text(&self) -> Arc<str> {
        match &self.layout {
            Some(name) if self.display == Display::Layout => format!("layout({name})").into(),
            _ => self.display.text().into(),
        }
    }
}

impl Display {
    /// As CSS writes it (a [`Display::Layout`] without its name).
    pub fn text(self) -> &'static str {
        match self {
            Display::None => "none",
            Display::Contents => "contents",
            Display::Block => "block",
            Display::FlowRoot => "flow-root",
            Display::Flex => "flex",
            Display::Grid => "grid",
            Display::Inline => "inline",
            Display::InlineBlock => "inline-block",
            Display::InlineFlex => "inline-flex",
            Display::InlineGrid => "inline-grid",
            Display::GridLanes => "grid-lanes",
            Display::InlineGridLanes => "inline-grid-lanes",
            Display::ListItem => "list-item",
            Display::ListItemFlowRoot => "flow-root list-item",
            Display::InlineListItem => "inline list-item",
            Display::InlineListItemFlowRoot => "inline flow-root list-item",
            Display::Ruby => "ruby",
            Display::RubyText => "ruby-text",
            Display::Math => "block math",
            Display::InlineMath => "math",
            Display::Layout => "layout()",
            Display::Table => "table",
            Display::InlineTable => "inline-table",
            Display::TableRow => "table-row",
            Display::TableCell => "table-cell",
            Display::TableRowGroup => "table-row-group",
            Display::TableHeaderGroup => "table-header-group",
            Display::TableFooterGroup => "table-footer-group",
            Display::TableColumn => "table-column",
            Display::TableColumnGroup => "table-column-group",
            Display::TableCaption => "table-caption",
        }
    }
}

impl Visibility {
    /// As CSS writes it.
    pub fn text(self) -> &'static str {
        match self {
            Visibility::Visible => "visible",
            Visibility::Hidden => "hidden",
            Visibility::Collapse => "collapse",
        }
    }
}

impl ComputedStyle {
    /// The font size it has without a running transition or animation of it, where that's another.
    pub fn font_size_base(&self) -> Option<f32> {
        self.own.as_ref()?.font_size
    }

    /// The `display` it has without a running transition, where that's another.
    pub fn display_base(&self) -> Option<Display> {
        self.own.as_ref()?.display
    }

    /// The `visibility` it has without a running transition, where that's another.
    pub fn visibility_base(&self) -> Option<Visibility> {
        self.own.as_ref()?.visibility
    }

    pub(crate) fn set_own(&mut self, set: impl FnOnce(&mut Own)) {
        let mut own = self.own.as_deref().cloned().unwrap_or_default();
        set(&mut own);
        let own = (own != Own::default()).then_some(own);
        if self.own.as_deref() != own.as_ref() {
            self.own = own.map(Arc::new);
        }
    }

    /// Gives the element the `display` and `visibility` that `samples` have for this time.
    pub(crate) fn sample_shown(&mut self, samples: &[Sample]) {
        for s in samples.iter().filter(|s| s.transition) {
            match &*s.name {
                DISPLAY => {
                    let layout = s.value.strip_prefix("layout(").and_then(|v| v.strip_suffix(')'));
                    let display = match layout {
                        Some(_) => Some(Display::Layout),
                        None => super::props::display_named(&s.value),
                    };
                    if let Some(display) = display {
                        self.show_as(display, layout.map(Arc::from));
                    }
                }
                VISIBILITY => {
                    let now = match &*s.value {
                        "visible" => Visibility::Visible,
                        "collapse" => Visibility::Collapse,
                        _ => Visibility::Hidden,
                    };
                    let own = Some(self.visibility).filter(|&own| own != now);
                    self.set_own(|o| o.visibility = own);
                    self.visibility = now;
                }
                _ => {}
            }
        }
    }

    /// Shows the element as `display` for now (laid out by the layout named `layout`, if that's a
    /// [`Display::Layout`]), whatever its own is.
    fn show_as(&mut self, display: Display, layout: Option<Arc<str>>) {
        let own = Some(self.display).filter(|&own| own != display);
        self.set_own(|o| o.display = own);
        self.display = display;
        if self.layout_name() != layout.as_ref() {
            self.set_layout_name(layout);
        }
    }

    /// Whether going from what `was` says to this is on its way out: `display: none`, with a transition that has it
    /// stay until the end.
    pub(crate) fn leaves_from(&self, was: &ComputedStyle) -> bool {
        self.display == Display::None
            && was.display != Display::None
            // (Where `was` is on its way out, that's its `display_base`, and it has left.)
            && was.display_base().is_none()
            && self.transitions.as_ref().is_some_and(|t| t.of_display().is_some())
    }

    /// Stays as it was while it leaves.
    pub(crate) fn stay_as(&mut self, was: &ComputedStyle) {
        self.show_as(was.display, was.layout_name().cloned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_display_reads_as_it_is_written() {
        use Display::*;
        for d in [
            None,
            Contents,
            Block,
            FlowRoot,
            Flex,
            Grid,
            Inline,
            InlineBlock,
            InlineFlex,
            InlineGrid,
            GridLanes,
            InlineGridLanes,
            ListItem,
            ListItemFlowRoot,
            InlineListItem,
            InlineListItemFlowRoot,
            Ruby,
            RubyText,
            Math,
            InlineMath,
            Table,
            InlineTable,
            TableRow,
            TableCell,
            TableRowGroup,
            TableHeaderGroup,
            TableFooterGroup,
            TableColumn,
            TableColumnGroup,
            TableCaption,
        ] {
            assert_eq!(super::super::props::display_named(d.text()), Some(d), "{}", d.text());
        }
    }
}
