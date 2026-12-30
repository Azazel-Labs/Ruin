//! What masks an element: `mask-image`'s layers, and where each is placed and how it's used, as `mask-position`,
//! `mask-size`, `mask-repeat`, `mask-origin`, `mask-clip`, `mask-mode` and `mask-composite` say. Each of those is a list
//! of its own, repeated until there's an entry for every image.

use super::ComputedStyle;
use crate::style::values::{BG_ORIGIN, BgImage, BgRepeat, BgSize, Length};
use std::sync::Arc;

/// The image of one of `mask-image`'s layers.
#[derive(Clone, Debug, PartialEq)]
pub enum MaskImage {
    /// `none`, one of several: a layer with nothing in it.
    None,
    /// `url(#id)`: the svg `mask` element with that id.
    Element(Arc<str>),
    /// A gradient or a picture.
    Image(BgImage),
}

/// A box a mask is placed in (`mask-origin`) or cut to (`mask-clip`). On an element with a CSS box, the svg
/// boxes are the border box, but `fill-box`, which is the content box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskBox {
    #[default]
    Border,
    Padding,
    Content,
    Fill,
    Stroke,
    View,
    /// `no-clip` (`mask-clip` only): not cut at all.
    NoClip,
}

/// `mask-mode`: what of a mask masks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskMode {
    /// An image's alpha, or what an svg `mask`'s `mask-type` says.
    #[default]
    MatchSource,
    Alpha,
    Luminance,
}

/// `mask-composite`: how a layer joins those under it. The last has none under it, and is what it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskComposite {
    #[default]
    Add,
    Subtract,
    Intersect,
    Exclude,
}

/// One mask layer's properties but its image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaskLayer {
    pub position: (Length, Length),
    pub size: BgSize,
    pub repeat: [BgRepeat; 2],
    pub origin: MaskBox,
    pub clip: MaskBox,
    pub mode: MaskMode,
    pub composite: MaskComposite,
}

/// The mask properties but `mask-image`, each a list that repeats, or `None` where every entry is the initial value.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct MaskLayers {
    pub position: Option<Arc<[(Length, Length)]>>,
    pub size: Option<Arc<[BgSize]>>,
    pub repeat: Option<Arc<[[BgRepeat; 2]]>>,
    pub origin: Option<Arc<[MaskBox]>>,
    pub clip: Option<Arc<[MaskBox]>>,
    pub mode: Option<Arc<[MaskMode]>>,
    pub composite: Option<Arc<[MaskComposite]>>,
}

impl MaskLayers {
    /// Layer `k`'s.
    pub fn layer(&self, k: usize) -> MaskLayer {
        fn nth<T: Copy>(list: &Option<Arc<[T]>>, k: usize, initial: T) -> T {
            match list.as_deref() {
                Some(l) if !l.is_empty() => l[k % l.len()],
                _ => initial,
            }
        }
        MaskLayer {
            position: nth(&self.position, k, BG_ORIGIN),
            size: nth(&self.size, k, BgSize::AUTO),
            repeat: nth(&self.repeat, k, [BgRepeat::Repeat; 2]),
            origin: nth(&self.origin, k, MaskBox::Border),
            clip: nth(&self.clip, k, MaskBox::Border),
            mode: nth(&self.mode, k, MaskMode::MatchSource),
            composite: nth(&self.composite, k, MaskComposite::Add),
        }
    }
}

impl ComputedStyle {
    /// Mask layer `k`'s placement and use.
    pub fn mask_layer(&self, k: usize) -> MaskLayer {
        match self.mask_layers.as_deref() {
            Some(l) => l.layer(k),
            None => MaskLayers::default().layer(k),
        }
    }

    pub(crate) fn set_mask_layers(&mut self, change: impl FnOnce(&mut MaskLayers)) {
        let mut m = self.mask_layers.as_deref().cloned().unwrap_or_default();
        change(&mut m);
        self.mask_layers = (m != MaskLayers::default()).then(|| Arc::new(m));
    }
}
