//! The background properties each layer takes besides its image, position, size and repeat: `background-clip`,
//! `background-origin`, `background-attachment` and `background-blend-mode`.

use super::BlendMode;
use std::sync::Arc;

/// A box of an element's: `background-origin`'s values, and `background-clip`'s but `text`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BgBox {
    BorderBox,
    #[default]
    PaddingBox,
    ContentBox,
}

impl BgBox {
    /// Its CSS keyword.
    pub fn name(self) -> &'static str {
        match self {
            BgBox::BorderBox => "border-box",
            BgBox::PaddingBox => "padding-box",
            BgBox::ContentBox => "content-box",
        }
    }

    /// The box a keyword names.
    pub fn from_name(name: &str) -> Option<BgBox> {
        Some(match name {
            "border-box" => BgBox::BorderBox,
            "padding-box" => BgBox::PaddingBox,
            "content-box" => BgBox::ContentBox,
            _ => return None,
        })
    }
}

/// `background-clip`: where a layer shows, a box of the element's or its text's glyphs (`text`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BgClip {
    #[default]
    BorderBox,
    PaddingBox,
    ContentBox,
    /// Only through the glyphs of the element's text and its in-flow descendants'.
    Text,
}

impl BgClip {
    /// Its CSS keyword.
    pub fn name(self) -> &'static str {
        match self {
            BgClip::BorderBox => "border-box",
            BgClip::PaddingBox => "padding-box",
            BgClip::ContentBox => "content-box",
            BgClip::Text => "text",
        }
    }

    /// The clip a keyword names.
    pub fn from_name(name: &str) -> Option<BgClip> {
        Some(match name {
            "text" => BgClip::Text,
            name => match BgBox::from_name(name)? {
                BgBox::BorderBox => BgClip::BorderBox,
                BgBox::PaddingBox => BgClip::PaddingBox,
                BgBox::ContentBox => BgClip::ContentBox,
            },
        })
    }
}

/// `background-attachment`: what a layer is placed in and moves with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BgAttachment {
    /// The element's box: it stays put when the element's own content scrolls.
    #[default]
    Scroll,
    /// The viewport: it stays put on the screen whatever scrolls.
    Fixed,
    /// The element's content: a scroll container's moves with what it scrolls, over all of it.
    Local,
}

impl BgAttachment {
    /// Its CSS keyword.
    pub fn name(self) -> &'static str {
        match self {
            BgAttachment::Scroll => "scroll",
            BgAttachment::Fixed => "fixed",
            BgAttachment::Local => "local",
        }
    }

    /// The attachment a keyword names.
    pub fn from_name(name: &str) -> Option<BgAttachment> {
        Some(match name {
            "scroll" => BgAttachment::Scroll,
            "fixed" => BgAttachment::Fixed,
            "local" => BgAttachment::Local,
            _ => return None,
        })
    }
}

/// `background-clip`, `-origin`, `-attachment` and `-blend-mode`, each a list a layer takes the entry of its
/// place in (repeated when it's shorter than the layers, as `background-position`'s is); an empty list is the
/// property's initial value. Kept together, as they're rare, in a style's
/// [`background_layers`](super::ComputedStyle::background_layers), which is `None` while all four are initial.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct BackgroundLayers {
    pub clip: Option<Arc<[BgClip]>>,
    pub origin: Option<Arc<[BgBox]>>,
    pub attachment: Option<Arc<[BgAttachment]>>,
    pub blend: Option<Arc<[BlendMode]>>,
}

fn nth<T: Copy + Default>(list: &Option<Arc<[T]>>, k: usize) -> T {
    list.as_ref().map_or(T::default(), |l| l[k % l.len()])
}

impl BackgroundLayers {
    /// Whether every property has its initial value.
    pub fn is_initial(&self) -> bool {
        self.clip.is_none() && self.origin.is_none() && self.attachment.is_none() && self.blend.is_none()
    }

    /// Layer `k`'s `background-clip`.
    pub fn clip(this: Option<&Self>, k: usize) -> BgClip {
        this.map_or(BgClip::BorderBox, |l| nth(&l.clip, k))
    }

    /// Layer `k`'s `background-origin`.
    pub fn origin(this: Option<&Self>, k: usize) -> BgBox {
        this.map_or(BgBox::PaddingBox, |l| nth(&l.origin, k))
    }

    /// Layer `k`'s `background-attachment`.
    pub fn attachment(this: Option<&Self>, k: usize) -> BgAttachment {
        this.map_or(BgAttachment::Scroll, |l| nth(&l.attachment, k))
    }

    /// Layer `k`'s `background-blend-mode`.
    pub fn blend(this: Option<&Self>, k: usize) -> BlendMode {
        this.map_or(BlendMode::Normal, |l| nth(&l.blend, k))
    }

    /// `layers` with `edit` made to them, `None` again when that leaves them all initial.
    pub fn edited(layers: &Option<Arc<Self>>, edit: impl FnOnce(&mut Self)) -> Option<Arc<Self>> {
        let mut now = layers.as_deref().cloned().unwrap_or_default();
        edit(&mut now);
        (!now.is_initial()).then(|| Arc::new(now))
    }
}
