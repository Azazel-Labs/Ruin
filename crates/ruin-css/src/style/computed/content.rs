//! `content`, and the styles of the boxes an element generates with it.

use super::*;

/// A part of `content`: a string, an attribute lookup, an image, a quotation instruction, or a counter reference.
#[derive(Clone, Debug, PartialEq)]
pub enum ContentPart {
    /// The `/` in `"→" / "Next"`: the parts after it aren't shown, but what a screen reader says in place of those
    /// before it.
    Alt,
    Quote(crate::style::quotes::Quote),
    Counter(crate::style::counters::Reference),
    Text(Arc<str>),
    /// An image file, a gradient or an `image-set()`, on its line as an `img` would be.
    Image(Arc<BgImage>),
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

impl Content {
    /// What's shown: the parts before the `/`, after which is what a screen reader says instead.
    pub fn shown(&self) -> &[ContentPart] {
        match self {
            Content::Parts(parts) => {
                let end = parts.iter().position(|p| *p == ContentPart::Alt).unwrap_or(parts.len());
                &parts[..end]
            }
            _ => &[],
        }
    }

    /// The images among what's shown, in order.
    pub fn images(&self) -> impl Iterator<Item = &Arc<BgImage>> {
        self.shown().iter().filter_map(|p| match p {
            ContentPart::Image(image) => Some(image),
            _ => None,
        })
    }

    /// The image that an element or a generated box is replaced with, as if it were an `img`: what `content` shows is
    /// that alone. (A list of parts does nothing to an element, and is what a generated box holds.)
    #[inline]
    pub fn replacement(&self) -> Option<&Arc<BgImage>> {
        let Content::Parts(parts) = self else { return None };
        match &**parts {
            [ContentPart::Image(image)] | [ContentPart::Image(image), ContentPart::Alt, ..] => Some(image),
            _ => None,
        }
    }

    /// The same, of an image alone, for a box that holds it rather than one it's in the place of.
    pub(crate) fn held(&self) -> Content {
        match self {
            Content::Parts(parts) => {
                let (image, rest) = parts.split_at(1);
                let empty = ContentPart::Text("".into());
                Content::Parts(image.iter().chain([&empty]).chain(rest).cloned().collect())
            }
            c => c.clone(),
        }
    }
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
