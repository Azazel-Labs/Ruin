//! A mask layer's placement and use: `mask-position`, `mask-size`, `mask-repeat`, `mask-origin`, `mask-clip`,
//! `mask-mode` and `mask-composite`. Sprig masks with one layer, so each holds one value.

use super::ComputedStyle;
use crate::style::values::{BG_ORIGIN, BgRepeat, BgSize, Length};
use std::sync::{Arc, LazyLock};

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
    /// A gradient's alpha, or an svg `mask`'s `mask-type`.
    #[default]
    MatchSource,
    Alpha,
    Luminance,
}

/// `mask-composite`: how a layer joins those under it. With one layer there are none, and it changes nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskComposite {
    #[default]
    Add,
    Subtract,
    Intersect,
    Exclude,
}

/// The mask layer's properties but its image.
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

impl Default for MaskLayer {
    fn default() -> MaskLayer {
        MaskLayer {
            position: BG_ORIGIN,
            size: BgSize::AUTO,
            repeat: [BgRepeat::Repeat; 2],
            origin: MaskBox::Border,
            clip: MaskBox::Border,
            mode: MaskMode::MatchSource,
            composite: MaskComposite::Add,
        }
    }
}

impl ComputedStyle {
    /// Its mask layer's placement and use.
    pub fn mask_layer(&self) -> &MaskLayer {
        static INITIAL: LazyLock<MaskLayer> = LazyLock::new(MaskLayer::default);
        self.mask_layer.as_deref().unwrap_or(&INITIAL)
    }

    pub(crate) fn set_mask_layer(&mut self, change: impl FnOnce(&mut MaskLayer)) {
        let mut m = *self.mask_layer();
        change(&mut m);
        self.mask_layer = (m != MaskLayer::default()).then(|| Arc::new(m));
    }
}
