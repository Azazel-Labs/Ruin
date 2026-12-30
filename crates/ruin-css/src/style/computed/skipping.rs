//! What leaves content out of layout and paint while nobody sees it: `content-visibility`, the
//! `contain-intrinsic-size` a box is laid out with meanwhile, and `overflow-anchor`, which keeps a scroll container
//! still when what's above its view turns out another size.

use super::ComputedStyle;
use super::Display;
use crate::dom::NodeId;
use crate::hash::FastMap;
use crate::style::values::Length;
use std::sync::{Arc, LazyLock};

/// `content-visibility`: whether a box's content is laid out and drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContentVisibility {
    #[default]
    Visible,
    /// Only while it's near the view, or something in it has the focus or is selected.
    Auto,
    /// Never: the box itself is, as if it were empty.
    Hidden,
}

/// One axis of `contain-intrinsic-size`: the size a box takes its content for while size containment has it laid
/// out as if it were empty.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntrinsicSize {
    /// `auto`: the size its content had when it was last laid out, once it has been, in place of `length`.
    pub remembered: bool,
    /// `None` for `none`, as if it were empty.
    pub length: Option<Length>,
}

/// `content-visibility`, `contain-intrinsic-size` and `overflow-anchor`; [`ComputedStyle::skipping`] has them,
/// initial where unset.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skipping {
    pub content: ContentVisibility,
    /// `contain-intrinsic-width` and `-height`.
    pub intrinsic: [IntrinsicSize; 2],
    /// `overflow-anchor: none`: neither it nor what's in it keeps a scroll container still.
    pub no_anchor: bool,
}

impl Skipping {
    /// Whether a box whose content is left out is the size its content had along an axis (0 across, 1 down), once it
    /// has been laid out: as `contain-intrinsic-size` says, or since `content-visibility: auto` adds `auto` to it.
    pub fn remembers(&self, axis: usize) -> bool {
        self.intrinsic[axis].remembered || self.content == ContentVisibility::Auto
    }
}

impl ComputedStyle {
    /// The values of `content-visibility`, `contain-intrinsic-size` and `overflow-anchor`.
    pub fn skipping(&self) -> &Skipping {
        static INITIAL: LazyLock<Skipping> = LazyLock::new(Skipping::default);
        self.skipping.as_deref().unwrap_or(&INITIAL)
    }

    /// Its `content-visibility`, as it applies: `visible` for what size containment doesn't, an element inside a line
    /// (`display: inline`, wherever it is), one with no box and the parts of rubies and formulas.
    #[inline]
    pub fn content_visibility(&self) -> ContentVisibility {
        match self.skipping.as_deref() {
            Some(s)
                if self.display != Display::Contents
                    && !self.display.is_inline()
                    && !self.display.is_ruby_or_math() =>
            {
                s.content
            }
            _ => ContentVisibility::Visible,
        }
    }

    pub(crate) fn set_skipping(&mut self, change: impl FnOnce(&mut Skipping)) {
        let mut s = self.skipping.as_deref().cloned().unwrap_or_default();
        change(&mut s);
        self.skipping = (s != Skipping::default()).then(|| Arc::new(s));
    }
}

/// Which boxes' content the document leaves out of layout and paint, for layout to read beside the styles
/// ([`Styles::skips`](crate::style::Styles::skips)). The document decides it from where the last layout put each
/// `content-visibility: auto` box; with no document deciding, only `hidden` ones are left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skips {
    /// Whether `auto` boxes away from the view are left out. Off, every one is laid out.
    pub on: bool,
    /// The `auto` boxes near enough to the view to be laid out: any other is left out.
    pub shown: FastMap<NodeId, ()>,
    /// The size of the content of boxes when it was last laid out, for `contain-intrinsic-size: auto`.
    pub sizes: FastMap<NodeId, (f32, f32)>,
}

impl Skips {
    /// Whether the content of `node`, styled `style`, is left out.
    #[inline]
    pub fn skips(&self, node: NodeId, style: &ComputedStyle) -> bool {
        match style.content_visibility() {
            ContentVisibility::Visible => false,
            ContentVisibility::Hidden => true,
            ContentVisibility::Auto => self.on && !self.shown.contains_key(&node),
        }
    }

    /// The size `node`'s content had when it was last laid out along an axis (0 across, 1 down), if it's kept.
    pub fn size(&self, node: NodeId, axis: usize) -> Option<f32> {
        self.sizes.get(&node).map(|s| if axis == 0 { s.0 } else { s.1 })
    }
}

impl crate::style::Styles {
    /// Whether `node` is in a box whose content is left out, so that it has no box of its own.
    pub fn in_skipped(&self, tree: &crate::dom::Tree, node: NodeId) -> bool {
        self.skipping
            && tree
                .ancestors(node)
                .any(|a| self.get(a).is_some_and(|s| self.skips.skips(a, s)))
    }
}
