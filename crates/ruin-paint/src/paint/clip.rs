//! `clip-path`: basic shapes and `clipPath` elements, as the clips around what an element draws.
//!
//! On a box, `inset()` and `circle()` are rounded-rectangle clips, exact and as cheap as `overflow: hidden`; the
//! other shapes and `url(#id)` are [`Cmd::PushClipPath`]s. Basic shapes keep their [`ExactShape`], so renderers
//! evaluate them per pixel; paths are masks. An animated one is always a [`Cmd::PushClipPath`], which renderers
//! change in place. A box's `mask` opens here too.

use std::borrow::Cow;
use std::sync::Arc;

use crate::dom::NodeId;
use crate::layout::basic_shape::{circle, corner_radii, ellipse, inset_box};
use crate::layout::{BoxLayout, Rect};
use crate::style::computed::{self, BasicShape, ClipPathValue, ComputedStyle, MaskBox, MaskMode, MaskValue};
use crate::style::corner;
use crate::style::path::PathNumbers;
use crate::style::shape::ShapePath;
use crate::style::transition::image::{ImageValue, SoleImage};
use crate::style::transition::{Animatable, AnimatedValue};
use crate::style::values::{Gradient, Length, LengthCtx};

use crate::paint::fallback::Fallback;
use crate::paint::index::{BoxCmds, Edit};
use crate::paint::tiling::Tiling;
use crate::paint::vector::{self, FillRule, IDENTITY, Point};
use crate::paint::{Builder, ClipPart, ClipPath, Cmd, DisplayList, ExactShape, RRect};

/// How far past its box a `mask-clip: no-clip` mask reaches.
const NO_CLIP: f32 = 1.0e5;

/// The box of `b` that `mask-origin` or `mask-clip` names. An element with a CSS box has no svg boxes: its
/// `fill-box` is its content box, and the others its border box.
fn mask_box(b: &BoxLayout, which: MaskBox) -> Rect {
    match which {
        MaskBox::Padding => b.padding_box(),
        MaskBox::Content | MaskBox::Fill => b.content_box(),
        MaskBox::Border | MaskBox::Stroke | MaskBox::View | MaskBox::NoClip => b.rect,
    }
}

pub(crate) fn fill_rule(r: computed::FillRule) -> FillRule {
    match r {
        computed::FillRule::NonZero => FillRule::NonZero,
        computed::FillRule::EvenOdd => FillRule::EvenOdd,
    }
}

/// `shape()`'s path in a reference box as big as `r`, from the box's corner.
pub(crate) fn shape_path(path: &ShapePath, r: Rect, ctx: &LengthCtx) -> vector::Path {
    let p = path.resolve(r.w, r.h, ctx);
    vector::parse_path_data(&PathNumbers::text(&p.commands, &p.numbers)).0
}

/// A clip's part that's `path`, drawn from `r`'s corner.
fn path_part(path: vector::Path, rule: computed::FillRule, r: Rect) -> ClipPart {
    ClipPart::new(
        Arc::new(path.transformed(&[1.0, 0.0, 0.0, 1.0, r.x, r.y])),
        fill_rule(rule),
    )
}

/// A basic shape in the coordinates its reference box `r` is in, as a clip's part: one renderers cover exactly
/// (see [`ExactShape`]), or `path()`'s or `shape()`'s path.
pub(crate) fn shape_part(shape: &BasicShape, r: Rect, ctx: &LengthCtx) -> ClipPart {
    let exact = match shape {
        BasicShape::Inset { insets, radii } => {
            let [x0, y0, x1, y1] = inset_box(insets, r, ctx);
            let (w, h) = (x1 - x0, y1 - y0);
            ExactShape::Rounded(RRect::new(Rect::new(x0, y0, w, h), corner_radii(radii, r, w, h, ctx)))
        }
        BasicShape::Circle { radius, at } => {
            let (center, radius) = circle(*radius, *at, r, ctx);
            ExactShape::Ellipse {
                center,
                radii: [radius; 2],
            }
        }
        BasicShape::Ellipse { rx, ry, at } => {
            let (center, rx, ry) = ellipse(*rx, *ry, *at, r, ctx);
            ExactShape::Ellipse {
                center,
                radii: [rx, ry],
            }
        }
        BasicShape::Polygon { rule, points } => {
            let pts: Vec<Point> = points
                .iter()
                .map(|(x, y)| [r.x + x.resolve(r.w, ctx), r.y + y.resolve(r.h, ctx)])
                .collect();
            return ClipPart::exact(ExactShape::Polygon(pts.into()), fill_rule(*rule));
        }
        BasicShape::Path { rule, d } => return path_part(vector::parse_path_data(d).0, *rule, r),
        BasicShape::Shape { rule, path } => return path_part(shape_path(path, r, ctx), *rule, r),
    };
    ClipPart::exact(exact, FillRule::NonZero)
}

/// What masks a box.
enum Mask<'a> {
    Image,
    /// The svg `mask` element with that id.
    Svg(&'a str),
}

impl Builder<'_> {
    /// Box `node`'s `mask-image` at the clock's time, when it animates.
    fn mask_now(&self, node: NodeId) -> Option<Arc<SoleImage>> {
        let k = self.track(node, Animatable::MaskImage)?;
        match self.media.tracks[k].at(self.media.time) {
            AnimatedValue::SoleImage(v) => Some(v),
            _ => None,
        }
    }

    /// The clip a box's `clip-path` makes, around everything it draws: `None` without one, or when its `url()`
    /// names no `clipPath` (which, as in CSS, clips nothing).
    /// Opens a box's `mask`, if it has one: a clip to where it masks, [`Cmd::PushMask`], what masks and
    /// [`Cmd::MaskContent`]. A gradient is placed in its `mask-origin` box by `mask-position`, `mask-size` and
    /// `mask-repeat`, cut to its `mask-clip` box, and masks by its alpha, or its luminance by `mask-mode`. An svg
    /// `mask`'s user space is the border box's, in pixels from its corner, as a clip path's is.
    pub(crate) fn box_mask(&mut self, b: &BoxLayout, style: &ComputedStyle) -> bool {
        let r = b.rect;
        let layer = style.mask_layer();
        let luminance = match layer.mode {
            MaskMode::MatchSource => None,
            MaskMode::Alpha => Some(false),
            MaskMode::Luminance => Some(true),
        };
        let now = self.mask_now(b.node);
        let mask = match now.as_deref() {
            Some(SoleImage::None) => return false,
            Some(SoleImage::Mask(id)) => Mask::Svg(id),
            Some(SoleImage::Image(_)) => Mask::Image,
            None => match &style.mask {
                MaskValue::None => return false,
                MaskValue::Url(id) => Mask::Svg(id),
                MaskValue::Image(_) => Mask::Image,
            },
        };
        match mask {
            Mask::Image => {
                let ctx = self.ctx(style);
                let area = mask_box(b, layer.origin);
                // Not cut, it reaches as far as it can draw, which is past anything on the page.
                let cut = match layer.clip {
                    MaskBox::NoClip => {
                        Rect::new(r.x - NO_CLIP, r.y - NO_CLIP, r.w + 2.0 * NO_CLIP, r.h + 2.0 * NO_CLIP)
                    }
                    clip => mask_box(b, clip),
                };
                let shape = RRect::new(cut, [0.0; 4]);
                self.cmds.push(Cmd::PushClip(shape));
                self.cmds.push(Cmd::PushMask {
                    luminance: luminance.unwrap_or(false),
                    inverted: false,
                });
                let moved = self.mask_moved(b.node);
                if let Some((rect, tile)) = Tiling::of_mask(layer, &moved, area).place(area, &ctx, None) {
                    // A gradient that fills its area is drawn without a tile.
                    let tile = (rect != area || area != cut).then_some(tile);
                    let fill = |b: &mut Self, g: &Gradient| {
                        b.cmds.push(Cmd::Fill {
                            joins: [false; 4],
                            shape,
                            paint: crate::paint::gradient(g, rect, style.color, &ctx, tile),
                        });
                    };
                    match (now.as_deref(), &style.mask) {
                        (Some(now), _) => self.faded(now.images(), cut, |b, image, share| {
                            if let ImageValue::Gradient(g) = image {
                                fill(b, &g.resolve(rect.w, rect.h, share));
                            }
                        }),
                        (None, MaskValue::Image(g)) => fill(self, g),
                        _ => {}
                    }
                }
                self.cmds.push(Cmd::MaskContent);
                true
            }
            Mask::Svg(id) => {
                let user = [1.0, 0.0, 0.0, 1.0, r.x, r.y];
                let root = self.tree.root();
                self.note_reader(b.node);
                self.svg_mask(root, id, user, Some([0.0, 0.0, r.w, r.h]), [r.w, r.h], luminance, 0)
            }
        }
    }

    /// Queues what a painted box's mask draws now. One whose region or drawing changed shape, or that came or went, is a
    /// rebuild.
    pub(crate) fn patch_mask(
        &mut self,
        list: &DisplayList,
        bc: &BoxCmds,
        b: &BoxLayout,
        style: &ComputedStyle,
        edits: &mut Vec<Edit>,
    ) -> Result<bool, Fallback> {
        let at = self.cmds.len();
        let masked = self.box_mask(b, style);
        match bc.mask() {
            None if !masked => {}
            Some(r) if masked && self.cmds.len() - at == r.len() && list.cmds.get(r.start) == self.cmds.get(at) => {
                edits.push(Edit::new(r.clone(), at));
            }
            _ => return Err(Fallback::MaskChanged),
        }
        Ok(masked)
    }

    /// Queues what a painted box's `clip-path` changed: nothing, or its one command when it's a clip path still,
    /// which renderers change in place. `false` when it clips another way now, or came or went, so that the box is
    /// drawn again whole (on the GPU, everything inside refers to a clip). Most boxes have none, before or now.
    pub(crate) fn patch_clip_path(
        &mut self,
        list: &DisplayList,
        bc: &BoxCmds,
        b: &BoxLayout,
        style: &ComputedStyle,
        edits: &mut Vec<Edit>,
    ) -> bool {
        if matches!(style.clip_path, ClipPathValue::None)
            && bc.clip_path().is_none()
            && self.track(b.node, Animatable::ClipPath).is_none()
        {
            return true;
        }
        let (at, clip) = match (bc.clip_path(), self.box_clip(b, style)) {
            (None, None) => return true,
            (Some(at), Some(clip)) => (at, clip),
            _ => return false,
        };
        match (list.cmds.get(at), &clip) {
            (Some(was), clip) if was == clip => true,
            (Some(Cmd::PushClipPath(_)), Cmd::PushClipPath(_)) => {
                edits.push(Edit::new(at..at + 1, self.cmds.len()));
                self.cmds.push(clip);
                true
            }
            _ => false,
        }
    }

    /// `node`'s `clip-path` at the clock's time, in a reference box `w` by `h`, and whether it animates.
    pub(crate) fn clip_path_now<'s>(
        &self,
        node: NodeId,
        style: &'s ComputedStyle,
        w: f32,
        h: f32,
    ) -> (Cow<'s, ClipPathValue>, bool) {
        match self
            .track(node, Animatable::ClipPath)
            .map(|k| self.media.tracks[k].at(self.media.time))
        {
            Some(AnimatedValue::ClipPath(v)) => (Cow::Owned(v.resolve(w, h)), true),
            _ => (Cow::Borrowed(&style.clip_path), false),
        }
    }

    pub(crate) fn box_clip(&mut self, b: &BoxLayout, style: &ComputedStyle) -> Option<Cmd> {
        let r = b.rect;
        let (clip_path, animated) = self.clip_path_now(b.node, style, r.w, r.h);
        match &*clip_path {
            ClipPathValue::None => None,
            ClipPathValue::Shape(shape) => {
                let ctx = self.ctx(style);
                Some(match &**shape {
                    shape if animated => Cmd::PushClipPath(ClipPath {
                        parts: Arc::from([shape_part(shape, r, &ctx)]),
                        transform: IDENTITY,
                    }),
                    BasicShape::Inset { insets, radii } => {
                        let [x0, y0, x1, y1] = inset_box(insets, r, &ctx);
                        let (w, h) = (x1 - x0, y1 - y0);
                        Cmd::PushClip(RRect::new(
                            Rect { x: x0, y: y0, w, h },
                            corner_radii(radii, r, w, h, &ctx),
                        ))
                    }
                    BasicShape::Circle { radius, at } => {
                        let (c, radius) = circle(*radius, *at, r, &ctx);
                        let square = Rect {
                            x: c[0] - radius,
                            y: c[1] - radius,
                            w: 2.0 * radius,
                            h: 2.0 * radius,
                        };
                        Cmd::PushClip(RRect::new(square, [radius; 4]))
                    }
                    shape => Cmd::PushClipPath(ClipPath {
                        parts: Arc::from([shape_part(shape, r, &ctx)]),
                        transform: IDENTITY,
                    }),
                })
            }
            ClipPathValue::Url(id) => {
                // The clip path's user space is the border box's, in pixels from its corner.
                let user = [1.0, 0.0, 0.0, 1.0, r.x, r.y];
                let root = self.tree.root();
                self.note_reader(b.node);
                self.svg_clip(root, id, user, Some([0.0, 0.0, r.w, r.h]), [r.w, r.h])
                    .map(Cmd::PushClipPath)
            }
        }
    }
}
