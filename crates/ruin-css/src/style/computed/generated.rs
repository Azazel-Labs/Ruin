//! `content`, and the styles of the boxes it makes, which an element's own style keeps.

use std::sync::Arc;

use super::{ComputedStyle, WebBars};

/// A part of `content`: a string, an attribute lookup, a quotation instruction, or a counter reference.
#[derive(Clone, Debug, PartialEq)]
pub enum ContentPart {
    /// The `/` in `"→" / "Next"`: the parts after it aren't shown, but what a screen reader says in place of those
    /// before it.
    Alt,
    Quote(crate::style::quotes::Quote),
    Counter(crate::style::counters::Reference),
    Text(Arc<str>),
    /// `attr(name)`: the attribute's value, or nothing without one.
    Attr(Arc<str>),
}

/// `content`: what an element's `::before` or `::after` holds. With `normal` or `none` it isn't made.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Content {
    #[default]
    Normal,
    None,
    /// Its parts, one after the other (`""` is none, an empty box).
    Parts(Arc<[ContentPart]>),
}

/// Generated `::before`, `::after`, `::marker`, `::backdrop`, `::first-letter` and `::first-line` styles. A
/// before/after list item holds its own marker here too. Kept in the originating style so that restyling it updates
/// all generated boxes.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Generated {
    pub before: Option<ComputedStyle>,
    pub after: Option<ComputedStyle>,
    pub marker: Option<ComputedStyle>,
    pub backdrop: Option<ComputedStyle>,
    /// Its scroll buttons, marker group and scroll marker.
    pub scroll: Option<Box<ScrollParts>>,
    /// The element's `::first-letter`, as a child of the element is styled; what its letter is in may be deeper
    /// ([`ComputedStyle::rebased`]).
    pub first_letter: Option<Box<ComputedStyle>>,
    /// The element's `::first-line`, likewise.
    pub first_line: Option<Box<ComputedStyle>>,
    /// Its scroll bars, on a page of the web's that styles them ([`ComputedStyle::web_bars`]).
    pub bars: Option<Box<WebBars>>,
}

/// The styles of `::scroll-button()`, `::scroll-marker-group` and `::scroll-marker`: boxes that aren't in their
/// element's, but beside it, or in the group beside the scroll container it's in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScrollParts {
    /// The buttons to its block start, inline start, inline end and block end.
    pub buttons: [Option<ComputedStyle>; 4],
    pub group: Option<ComputedStyle>,
    pub marker: Option<ComputedStyle>,
}

impl ScrollParts {
    /// The style of the box that is pseudo-element `pseudo`.
    pub fn of(&self, pseudo: crate::style::selector::PseudoElement) -> Option<&ComputedStyle> {
        use crate::style::selector::PseudoElement;
        match pseudo {
            PseudoElement::ScrollMarkerGroup => self.group.as_ref(),
            PseudoElement::ScrollMarker => self.marker.as_ref(),
            button => {
                let slot = PseudoElement::SCROLL_BUTTONS.iter().position(|b| *b == button)?;
                self.buttons[slot].as_ref()
            }
        }
    }
}

impl Generated {
    /// Whether the boxes in the element itself are styled alike, and its scroll bars take as much room: those beside it
    /// are laid out, and change, by themselves.
    pub(crate) fn same_inside(a: Option<&Self>, b: Option<&Self>) -> bool {
        fn inside(g: Option<&Generated>) -> [Option<&ComputedStyle>; 6] {
            g.map_or([None; 6], |g| {
                let [before, after, marker, backdrop] =
                    [&g.before, &g.after, &g.marker, &g.backdrop].map(Option::as_ref);
                let (letter, line) = (g.first_letter.as_deref(), g.first_line.as_deref());
                [before, after, marker, backdrop, letter, line]
            })
        }
        let bars = |g: Option<&'_ Generated>| g.is_some_and(|g| g.bars.is_some());
        inside(a) == inside(b)
            && (!(bars(a) || bars(b))
                || WebBars::same_room(a.and_then(|g| g.bars.as_deref()), b.and_then(|g| g.bars.as_deref())))
    }
}
