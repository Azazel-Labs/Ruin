//! `clip-path`: basic shapes and `clipPath` elements, as the clips around what an element draws.
//!
//! On a box, `inset()` and `circle()` are rounded-rectangle clips, exact and as cheap as `overflow: hidden`; the
//! other shapes and `url(#id)` are [`Cmd::PushClipPath`]s. Basic shapes keep their [`ExactShape`], so renderers
//! evaluate them per pixel; paths are masks. An animated one is always a [`Cmd::PushClipPath`], which renderers
//! change in place. A box's `mask` opens here too.

use std::borrow::Cow;
use std::sync::Arc;

use crate::dom::NodeId;
use crate::layout::basic_shape::{Edges, circle, corner_radii, ellipse, inset_box, polygon_points};
use crate::layout::{BoxLayout, Rect};
use crate::style::computed::{
    self, BasicShape, ClipPathValue, ComputedStyle, GeometryBox, MaskBox, MaskMode, MaskValue, ShapeBox,
};
use crate::style::corner;
use crate::style::path::PathNumbers;
use crate::style::shape::ShapePath;
use crate::style::transition::image::{ImageValue, SoleImage};
use crate::style::transition::{Animatable, AnimatedValue};
use crate::style::values::{Gradient, Length, LengthAuto, LengthCtx};

use crate::paint::corners::Shaped;
use crate::paint::fallback::Fallback;
use crate::paint::index::{BoxCmds, Edit};
use crate::paint::tiling::Tiling;
use crate::paint::vector::{self, FillRule, IDENTITY, Point};
use crate::paint::{Builder, ClipOp, ClipPart, ClipPath, Cmd, DisplayList, ExactShape, RRect};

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

/// The polygon through `points` with its corners rounded by `round`.
pub(crate) fn rounded_polygon(points: &[Point], round: f32) -> vector::Path {
    let p = PathNumbers::polygon(points, round);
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
/// (see [`ExactShape`]), or the path of a `path()`, a `shape()` or a polygon with rounded corners.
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
        BasicShape::Polygon { rule, round, points } => {
            let pts: Vec<Point> = polygon_points(points, r, ctx);
            let round = round.resolve(0.0, ctx);
            if round > 0.0 {
                return ClipPart::new(Arc::new(rounded_polygon(&pts, round)), fill_rule(*rule));
            }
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

    /// Opens a box's `mask`, if it has one: a clip to where it masks, [`Cmd::PushMask`], what masks and
    /// [`Cmd::MaskContent`]. A gradient is placed in its `mask-origin` box by `mask-position`, `mask-size` and
    /// `mask-repeat`, cut to its `mask-clip` box, and masks by its alpha, or its luminance by `mask-mode`. An svg
    /// `mask`'s user space is the border box's, in pixels from its corner, as a clip path's is.
    pub(crate) fn box_mask(&mut self, b: &BoxLayout, style: &ComputedStyle) -> bool {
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
        let r = b.rect;
        let layer = style.mask_layer();
        let luminance = match layer.mode {
            MaskMode::MatchSource => None,
            MaskMode::Alpha => Some(false),
            MaskMode::Luminance => Some(true),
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
                if let Some((rect, tile)) =
                    Tiling::of_mask(layer, &moved, area).place(area, &ctx, crate::style::NaturalSize::default())
                {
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

    /// `node`'s `clip-path` at the clock's time, and whether it animates: `size` says how big the box it's in is.
    pub(crate) fn clip_path_now<'s>(
        &self,
        node: NodeId,
        style: &'s ComputedStyle,
        size: impl FnOnce(GeometryBox) -> [f32; 2],
    ) -> (Cow<'s, ClipPathValue>, bool) {
        match self
            .track(node, Animatable::ClipPath)
            .map(|k| self.media.tracks[k].at(self.media.time))
        {
            Some(AnimatedValue::ClipPath(v)) => {
                let [w, h] = size(v.within());
                (Cow::Owned(v.resolve(w, h)), true)
            }
            _ => (Cow::Borrowed(style.clip_path.path()), false),
        }
    }

    /// What's around box `b`'s content, its margin only where box `which` needs it: layout keeps none, so a percentage
    /// is worked out again and an `auto` one is 0.
    fn edges(&self, b: &BoxLayout, style: &ComputedStyle, which: ShapeBox) -> Edges {
        let mut margin = [0.0; 4];
        if which == ShapeBox::Margin {
            let ctx = self.ctx(style);
            let within = |l: Length| {
                if !l.has_percent() {
                    return 0.0;
                }
                let Some(holder) = crate::paint::motion::holder_box(self.tree, self.styles, self.layout, b.node) else {
                    return self.viewport.0;
                };
                let upright = self
                    .styles
                    .get(holder.node)
                    .is_none_or(|s| !s.writing_mode.is_vertical());
                let r = holder.content_box();
                if upright { r.w } else { r.h }
            };
            margin = style.margin.map(|m| match m {
                LengthAuto::Auto => 0.0,
                LengthAuto::Length(l) => l.resolve(within(l), &ctx),
            });
        }
        Edges {
            margin,
            border: b.border,
            padding: b.padding,
        }
    }

    /// The clip a box's `clip-path` and `clip` make, around everything it draws: `None` without one.
    pub(crate) fn box_clip(&mut self, b: &BoxLayout, style: &ComputedStyle) -> Option<Cmd> {
        let path = self.path_clip(b, style);
        // Only a box out of flow has a `clip`.
        let Some(edges) = style.clip_path.rect().filter(|_| style.position.out_of_flow()) else {
            return path;
        };
        let ctx = self.ctx(style);
        let r = b.rect;
        let at = |edge: usize, auto: f32| match edges[edge] {
            LengthAuto::Auto => auto,
            LengthAuto::Length(l) => l.resolve(0.0, &ctx),
        };
        let (top, left) = (at(0, 0.0), at(3, 0.0));
        let (w, h) = ((at(1, r.w) - left).max(0.0), (at(2, r.h) - top).max(0.0));
        let rect = RRect::new(Rect::new(r.x + left, r.y + top, w, h), [0.0; 4]);
        let part = |r| ClipPart::exact(ExactShape::Rounded(r), FillRule::NonZero);
        let (mut parts, transform) = match path {
            None => return Some(Cmd::PushClip(rect)),
            Some(Cmd::PushClipPath(c)) => (c.parts.to_vec(), c.transform),
            Some(Cmd::PushClip(shape)) => (vec![part(shape)], IDENTITY),
            path => return path,
        };
        // In the units of the `clip-path`, which are the page's but for a `clipPath`'s.
        let mut within = part(rect);
        if transform != IDENTITY {
            let Some(back) = vector::invert(&transform) else {
                return Some(Cmd::PushClip(RRect::new(Rect::new(r.x, r.y, 0.0, 0.0), [0.0; 4])));
            };
            within = ClipPart::new(Arc::new(within.path.transformed(&back)), FillRule::NonZero);
        }
        within.op = ClipOp::Intersect;
        parts.push(within);
        Some(Cmd::PushClipPath(ClipPath {
            parts: parts.into(),
            transform,
        }))
    }

    /// The clip a box's `clip-path` makes: `None` without one, or when its `url()` names no `clipPath` (which, as in
    /// CSS, clips nothing).
    fn path_clip(&mut self, b: &BoxLayout, style: &ComputedStyle) -> Option<Cmd> {
        let (clip_path, animated) = self.clip_path_now(b.node, style, |within| {
            let which = within.of_css_box();
            let r = self.edges(b, style, which).rect(b.rect, which);
            [r.w, r.h]
        });
        match &*clip_path {
            ClipPathValue::None | ClipPathValue::Clipped(_) => None,
            ClipPathValue::Box(which) => {
                let which = which.of_css_box();
                let edges = self.edges(b, style, which);
                let r = edges.rect(b.rect, which);
                let border_box = RRect::new(b.rect, crate::paint::radii(style, b.rect, &self.ctx(style)));
                if r.w > 0.0
                    && r.h > 0.0
                    && let Some(shaped) = Shaped::of(style, border_box)
                {
                    return Some(shaped.clip(r));
                }
                let radii = border_box.radii.map(corner::radii);
                let radii = edges.radii(radii, which).map(corner::corner);
                let shape = RRect::new(r, corner::fit(radii, (r.w, r.h)));
                Some(match animated {
                    true => Cmd::PushClipPath(ClipPath {
                        parts: Arc::from([ClipPart::exact(ExactShape::Rounded(shape), FillRule::NonZero)]),
                        transform: IDENTITY,
                    }),
                    false => Cmd::PushClip(shape),
                })
            }
            ClipPathValue::Shape(shape, which) => {
                let ctx = self.ctx(style);
                let which = which.of_css_box();
                let r = self.edges(b, style, which).rect(b.rect, which);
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
                let r = b.rect;
                let user = [1.0, 0.0, 0.0, 1.0, r.x, r.y];
                let root = self.tree.root();
                self.note_reader(b.node);
                self.svg_clip(root, id, user, Some([0.0, 0.0, r.w, r.h]), [r.w, r.h])
                    .map(Cmd::PushClipPath)
            }
        }
    }
}
