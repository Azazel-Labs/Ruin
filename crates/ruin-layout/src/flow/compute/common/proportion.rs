//! The size a box's style gives it where one side follows the other in proportion: a box with an `aspect-ratio`, or an
//! image as big as its file says.
use crate::flow::BoxSizing;
use crate::flow::geometry::Size;
use crate::flow::util::MaybeMath;
use crate::flow::util::sys::{f32_max, f32_min};

/// The width of an image whose file gives a shape and no size, where the room it would fill isn't known (CSS's default
/// width for a replaced element).
const DEFAULT_WIDTH: f32 = 300.0;

/// How a box's sides hang together.
#[derive(Clone, Copy)]
pub struct Proportion {
    /// Its width for each pixel of its height.
    pub ratio: Option<f32>,
    /// Whether both sides are the image's own ([`crate::flow::CoreStyle::is_natural_size`]).
    pub natural: bool,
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
        if self.natural {
            return self.natural_size(size, limits());
        }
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

    /// An image's own size, kept in proportion where a limit cuts one of its sides
    /// (<https://www.w3.org/TR/CSS22/visudet.html#min-max-widths>).
    #[cold]
    fn natural_size(self, size: Size<Option<f32>>, [min, max]: [Size<Option<f32>>; 2]) -> Size<Option<f32>> {
        let (width, height) = match (size.width, size.height, self.ratio) {
            (Some(w), Some(h), _) => (w, h),
            (w, None, Some(ratio)) => {
                let w = w.unwrap_or(DEFAULT_WIDTH);
                (w, w / ratio)
            }
            (None, Some(h), Some(ratio)) => (h * ratio, h),
            _ => return size.maybe_add(self.padding_border),
        };
        // The limits of its content, which is what has the image's proportions.
        let around = match self.box_sizing {
            BoxSizing::ContentBox => Size::ZERO,
            BoxSizing::BorderBox => self.padding_border,
        };
        let least = min
            .map(|v| v.unwrap_or(0.0))
            .zip_map(around, |v, a| f32_max(v - a, 0.0));
        let most = max
            .map(|v| v.unwrap_or(f32::INFINITY))
            .zip_map(around, |v, a| v - a)
            .zip_map(least, f32_max);
        let content = within((width, height), least, most);
        Size {
            width: Some(content.0 + self.padding_border.width),
            height: Some(content.1 + self.padding_border.height),
        }
    }
}

/// `w` by `h` held to `least` and `most`, in proportion as far as both let it.
fn within((w, h): (f32, f32), least: Size<f32>, most: Size<f32>) -> (f32, f32) {
    if w <= 0.0 || h <= 0.0 {
        return (
            f32_max(f32_min(w, most.width), least.width),
            f32_max(f32_min(h, most.height), least.height),
        );
    }
    // How much each limit would scale it by.
    let (cut_w, cut_h) = (most.width / w, most.height / h);
    let (grow_w, grow_h) = (least.width / w, least.height / h);
    let (wide, tall) = (cut_w < 1.0, cut_h < 1.0);
    let (narrow, short) = (grow_w > 1.0, grow_h > 1.0);
    if (wide && short) || (narrow && tall) {
        return (
            if wide { most.width } else { least.width },
            if short { least.height } else { most.height },
        );
    }
    if wide || tall {
        return if cut_w <= cut_h {
            (most.width, f32_max(h * cut_w, least.height))
        } else {
            (f32_max(w * cut_h, least.width), most.height)
        };
    }
    if narrow || short {
        return if grow_w >= grow_h {
            (least.width, f32_min(h * grow_w, most.height))
        } else {
            (f32_min(w * grow_h, most.width), least.height)
        };
    }
    (w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_keep_an_image_in_proportion() {
        const ANY: f32 = f32::INFINITY;
        let size = |width, height| Size { width, height };
        for (least, most, is) in [
            ((0.0, 0.0), (ANY, ANY), (200.0, 100.0)),
            ((0.0, 0.0), (100.0, ANY), (100.0, 50.0)),
            ((0.0, 80.0), (100.0, ANY), (100.0, 80.0)),
            ((300.0, 0.0), (ANY, ANY), (300.0, 150.0)),
            ((300.0, 0.0), (ANY, 120.0), (300.0, 120.0)),
            ((0.0, 0.0), (ANY, 50.0), (100.0, 50.0)),
            ((150.0, 0.0), (ANY, 50.0), (150.0, 50.0)),
            ((0.0, 150.0), (ANY, ANY), (300.0, 150.0)),
            ((0.0, 150.0), (250.0, ANY), (250.0, 150.0)),
            ((0.0, 0.0), (100.0, 25.0), (50.0, 25.0)),
            ((0.0, 0.0), (100.0, 80.0), (100.0, 50.0)),
            ((300.0, 200.0), (ANY, ANY), (400.0, 200.0)),
            ((300.0, 110.0), (ANY, ANY), (300.0, 150.0)),
            ((250.0, 0.0), (ANY, 50.0), (250.0, 50.0)),
            ((0.0, 150.0), (50.0, ANY), (50.0, 150.0)),
        ] {
            let got = within((200.0, 100.0), size(least.0, least.1), size(most.0, most.1));
            assert_eq!(got, is, "{least:?} to {most:?}");
        }
    }
}
