//! The size a box's style gives it where one side follows the other in proportion: a box with an `aspect-ratio`.
use crate::flow::BoxSizing;
use crate::flow::geometry::Size;
use crate::flow::util::MaybeMath;

/// How a box's sides hang together.
#[derive(Clone, Copy)]
pub struct Proportion {
    /// Its width for each pixel of its height.
    pub ratio: Option<f32>,
    /// What its sizes include.
    pub box_sizing: BoxSizing,
    /// Its padding and border.
    pub padding_border: Size<f32>,
}

/// The aspect ratio by which a limit on one side of a box limits the other too, for one whose style says `size`: only
/// where it leaves both sides out. A side that's given is held to its own limits alone, and the other is made of it.
#[inline]
pub(crate) fn limits_ratio(ratio: Option<f32>, size: Size<Option<f32>>) -> Option<f32> {
    ratio.filter(|_| size.width.is_none() && size.height.is_none())
}

/// The aspect ratio of a box whose style says `size`: none where it says both sides, which leaves it nothing to do. A
/// share of a side that isn't known says nothing.
#[inline]
pub(crate) fn ratio_in_use(ratio: Option<f32>, size: impl FnOnce() -> Size<Option<f32>>) -> Option<f32> {
    ratio.filter(|_| {
        let size = size();
        size.width.is_none() || size.height.is_none()
    })
}

impl Proportion {
    /// The size of the border box that `size` asks for, a side left out taken from the other. `limits` are the least
    /// and most it may be, as its style says them: the side that's given is held to them before the other is made of it.
    #[inline]
    pub(crate) fn size(
        self,
        size: Size<Option<f32>>,
        limits: impl FnOnce() -> [Size<Option<f32>>; 2],
    ) -> Size<Option<f32>> {
        let content_box = self.box_sizing == BoxSizing::ContentBox;
        let size = match (self.ratio, size.width, size.height) {
            (Some(ratio), Some(width), None) => {
                let [min, max] = limits();
                Size {
                    width: Some(width),
                    height: Some(width.maybe_clamp(min.width, max.width) / ratio),
                }
            }
            (Some(ratio), None, Some(height)) => {
                let [min, max] = limits();
                Size {
                    width: Some(height.maybe_clamp(min.height, max.height) * ratio),
                    height: Some(height),
                }
            }
            _ => size,
        };
        if content_box {
            size.maybe_add(self.padding_border)
        } else {
            size
        }
    }
}
