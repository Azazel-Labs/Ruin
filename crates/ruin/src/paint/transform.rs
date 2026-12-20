//! Transforms and pivots of boxes, as drawn and as hit tested.

use super::*;
use crate::style::transform3d::{self as t3, M4};
use crate::style::transition::AnimatedValue;

/// The matrix a box's `transform` and `transform-origin` make, from the box's coordinates to its parent's (both
/// in page pixels, as the box is laid out); `None` for `transform: none`. Percentages are of the border box.
pub fn box_transform(style: &ComputedStyle, rect: Rect, ctx: &LengthCtx) -> Option<vector::Transform> {
    let fns = style.transforms();
    if fns.is_empty() {
        return None;
    }
    let (ox, oy) = style.transform_origin;
    let origin = [rect.x + ox.resolve(rect.w, ctx), rect.y + oy.resolve(rect.h, ctx)];
    let mut m = [1.0, 0.0, 0.0, 1.0, origin[0], origin[1]];
    for f in fns.iter() {
        let f = match *f {
            TransformFn::Translate(x, y) => [1.0, 0.0, 0.0, 1.0, x.resolve(rect.w, ctx), y.resolve(rect.h, ctx)],
            TransformFn::Scale(x, y) => [x, 0.0, 0.0, y, 0.0, 0.0],
            TransformFn::Rotate(deg) => {
                let (s, c) = deg.to_radians().sin_cos();
                [c, s, -s, c, 0.0, 0.0]
            }
            TransformFn::Skew(x, y) => [1.0, y.to_radians().tan(), x.to_radians().tan(), 1.0, 0.0, 0.0],
            TransformFn::Matrix(m) => m,
            // Off the plane: what they do to it is [`placement`]'s, through its 4×4 matrix. Alone, they leave a
            // flat box where it was (a 2D list never holds one: see `TransformFn::is_3d`).
            TransformFn::TranslateZ(_)
            | TransformFn::ScaleZ(_)
            | TransformFn::Rotate3d(..)
            | TransformFn::Perspective(_)
            | TransformFn::Matrix3d(_) => t3::as_2d(&t3::flatten(&fn_matrix4(f, rect, ctx)))?,
        };
        m = vector::concat(&m, &f);
    }
    let m = vector::concat(&m, &[1.0, 0.0, 0.0, 1.0, -origin[0], -origin[1]]);
    m.iter().all(|v| v.is_finite()).then_some(m)
}

/// [`box_transform`] after a translate the host moved the box by (see [`Media::translate`]), which comes first
/// as CSS's `translate` property does: a box with one has a transform, even a translate by nothing.
pub fn element_transform(
    style: &ComputedStyle,
    rect: Rect,
    ctx: &LengthCtx,
    translate: Option<(f32, f32)>,
) -> Option<vector::Transform> {
    let t = box_transform(style, rect, ctx);
    let Some((x, y)) = translate else { return t };
    let moved = [1.0, 0.0, 0.0, 1.0, x, y];
    let m = match t {
        Some(t) => vector::concat(&moved, &t),
        None => moved,
    };
    m.iter().all(|v| v.is_finite()).then_some(m)
}

/// Whether the commands inside the transform opened at `at` hold something a renderer can't move by rewriting
/// the transform alone (a mask, a clip path, a filter, a backdrop or a canvas, whose textures are where they're drawn): a transition of
/// it then isn't tied to the command, which is painted again each frame instead.
pub(crate) fn pins_transform(cmds: &[Cmd], at: usize) -> bool {
    let mut depth = 0u32;
    for c in &cmds[at..] {
        match c {
            Cmd::PushTransform(_) => depth += 1,
            Cmd::PopTransform => {
                depth -= 1;
                if depth == 0 {
                    return false;
                }
            }
            Cmd::PushMask { .. }
            | Cmd::PushClipPath(_)
            | Cmd::PushFilter(_)
            | Cmd::Backdrop { .. }
            | Cmd::Host { .. }
            | Cmd::Effect { .. } => return true,
            _ => {}
        }
    }
    false
}

/// Where a box's transform turns about, `[x, y, x', y']` as [`Track::pivot`] has it: its `transform-origin`,
/// moved by the translate the host added (see [`element_transform`]).
pub fn transform_pivot(style: &ComputedStyle, rect: Rect, ctx: &LengthCtx, translate: Option<(f32, f32)>) -> [f32; 4] {
    let (ox, oy) = style.transform_origin;
    let (x, y) = (rect.x + ox.resolve(rect.w, ctx), rect.y + oy.resolve(rect.h, ctx));
    let (tx, ty) = translate.unwrap_or_default();
    [x + tx, y + ty, x, y]
}

/// The transform a box is drawn through: [`element_transform`], or while its transform transitions (`moves`), at
/// least the host's `translate` (the transition's value takes the place of the transform, see [`animated`]).
fn drawn_transform(
    style: &ComputedStyle,
    rect: Rect,
    ctx: &LengthCtx,
    translate: Option<(f32, f32)>,
    moves: bool,
) -> Option<vector::Transform> {
    element_transform(style, rect, ctx, translate).or_else(|| {
        moves.then(|| {
            let (x, y) = translate.unwrap_or_default();
            [1.0, 0.0, 0.0, 1.0, x, y]
        })
    })
}

/// [`element_transform`] as it's drawn at the media's time: a running transition's value in place of the
/// transform. `rect` is the box in the page.
pub fn transform_now(
    style: &ComputedStyle,
    rect: Rect,
    ctx: &LengthCtx,
    media: &Media,
    node: NodeId,
) -> Option<vector::Transform> {
    let translate = media.translate(node, rect.w, rect.h);
    match media.track(node, Animatable::Transform) {
        Some(k) => Track {
            pivot: transform_pivot(style, rect, ctx, translate),
            ..media.tracks[k].clone()
        }
        .transform_at(media.time),
        None => element_transform(style, rect, ctx, translate),
    }
}

/// How a box is drawn through its transform: flat, as a 2D matrix; seen in perspective, through a projective map
/// ([`Cmd::PushProjection`]); or not at all, turned to show its back with `backface-visibility: hidden`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Placement {
    Flat(vector::Transform),
    Projected(vector::Projective),
    Hidden,
}

/// Where the eye a box's transform is seen through is: its parent's `perspective`, `[x, y, d]`, the eye `d`
/// pixels in front of `(x, y)` (its `perspective-origin`), in the coordinates the box is drawn in, which are the
/// page's moved by `origin`. `None` when the parent has none.
pub fn holder_eye(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    node: NodeId,
    origin: (f32, f32),
) -> Option<[f32; 3]> {
    let parent = tree.get(node)?.parent()?;
    let style = styles.get(parent)?;
    let d = style.perspective?;
    let ctx = style.length_ctx(styles.root, viewport);
    let r = layout.boxes[layout.box_index(parent)?].rect;
    let (ox, oy) = style.perspective_origin;
    let d = d.resolve(0.0, &ctx);
    Some([
        r.x - origin.0 + ox.resolve(r.w, &ctx),
        r.y - origin.1 + oy.resolve(r.h, &ctx),
        d.max(0.0),
    ])
}

/// One transform function as a 4×4 matrix, its lengths' percentages of `rect`.
fn fn_matrix4(f: &TransformFn, rect: Rect, ctx: &LengthCtx) -> M4 {
    match *f {
        TransformFn::Translate(x, y) => t3::translate(x.resolve(rect.w, ctx), y.resolve(rect.h, ctx), 0.0),
        TransformFn::TranslateZ(z) => t3::translate(0.0, 0.0, z.resolve(0.0, ctx)),
        TransformFn::Scale(x, y) => t3::scale(x, y, 1.0),
        TransformFn::ScaleZ(z) => t3::scale(1.0, 1.0, z),
        TransformFn::Rotate(deg) => t3::rotate(0.0, 0.0, 1.0, deg),
        TransformFn::Rotate3d(x, y, z, deg) => t3::rotate(x, y, z, deg),
        TransformFn::Skew(x, y) => t3::from_2d(&[1.0, y.to_radians().tan(), x.to_radians().tan(), 1.0, 0.0, 0.0]),
        TransformFn::Matrix(m) => t3::from_2d(&m),
        TransformFn::Perspective(d) => t3::perspective(d.map(|d| d.resolve(0.0, ctx))),
        TransformFn::Matrix3d(m) => m,
    }
}

/// The 4×4 matrix a box's `transform` makes about its `transform-origin`, after the host's translate and seen
/// through the holder's `eye` ([`holder_eye`]): `None` for a list with no 3D function, which [`box_transform`]
/// draws (an eye doesn't change what's on the plane).
pub fn box_matrix4(
    style: &ComputedStyle,
    rect: Rect,
    ctx: &LengthCtx,
    translate: Option<(f32, f32)>,
    eye: Option<[f32; 3]>,
) -> Option<M4> {
    let all = style.transforms();
    if !all.iter().any(TransformFn::is_3d) {
        return None;
    }
    let pivot = transform_pivot(style, rect, ctx, translate);
    let fns = all
        .iter()
        .fold(t3::IDENTITY, |m, f| t3::mul(&m, &fn_matrix4(f, rect, ctx)));
    let m = crate::style::transition::placed(pivot, eye.unwrap_or_default(), &fns);
    m.iter().all(|v| v.is_finite()).then_some(m)
}

/// What a 4×4 matrix makes of a box: [`Placement`].
pub fn placement_of(style: &ComputedStyle, m: &M4) -> Placement {
    if style.backface_visibility == crate::style::computed::BackfaceVisibility::Hidden && t3::back_facing(m) {
        return Placement::Hidden;
    }
    let p = t3::flatten(m);
    match t3::as_2d(&p) {
        Some(t) => Placement::Flat(t),
        None => Placement::Projected(p),
    }
}

/// Whether `track`, a transform's, takes its box off the plane at `time` or at either end: drawn then always
/// through a projection (one facing away, through [`HIDDEN`]), so each frame rewrites the same command.
fn track_is_3d(track: &Track, time: f64) -> bool {
    let is_3d = |v: &AnimatedValue| matches!(v, AnimatedValue::Transform(t) if t.is_3d());
    is_3d(&track.at(time)) || is_3d(&track.from) || is_3d(&track.to)
}

/// A projection that shows nothing: what a box turned away with `backface-visibility: hidden` is drawn through
/// while its transform runs (it has no inverse).
pub const HIDDEN: vector::Projective = [0.0; 9];

/// How box `node` is drawn at the media's time ([`Placement`]): through [`drawn_transform`] when its transform is
/// flat, else through its 4×4 matrix, a running transition's in place of its own, seen from the holder's `eye`
/// ([`holder_eye`]). `None` for a box drawn untransformed. `track` is where its transform's track is in the
/// media's tracks, if it has one.
fn drawn_placement(
    style: &ComputedStyle,
    rect: Rect,
    ctx: &LengthCtx,
    media: &Media,
    node: NodeId,
    eye: Option<[f32; 3]>,
    track: Option<usize>,
) -> Option<Placement> {
    let translate = media.translate(node, rect.w, rect.h);
    if let Some(k) = track {
        let track = &media.tracks[k];
        if track_is_3d(track, media.time) {
            let AnimatedValue::Transform(v) = track.at(media.time) else {
                return None;
            };
            let pivot = transform_pivot(style, rect, ctx, translate);
            let m = crate::style::transition::placed(pivot, eye.unwrap_or_default(), &v.matrix4());
            return Some(match placement_of(style, &m) {
                Placement::Hidden => Placement::Projected(HIDDEN),
                Placement::Flat(t) => Placement::Projected(vector::projective_of(&t)),
                p => p,
            });
        }
    } else if let Some(m) = box_matrix4(style, rect, ctx, translate, eye) {
        return Some(placement_of(style, &m));
    }
    drawn_transform(style, rect, ctx, translate, track.is_some()).map(Placement::Flat)
}

impl Builder<'_> {
    /// [`holder_eye`] for box `node`, in the coordinates being drawn in.
    pub(crate) fn eye(&self, node: NodeId) -> Option<[f32; 3]> {
        holder_eye(self.tree, self.styles, self.layout, self.viewport, node, self.origin)
    }

    /// [`drawn_placement`] for box `b` (in the coordinates being drawn in), its track found as the builder's
    /// others are (see [`Builder::track`]).
    pub(crate) fn placement(&self, style: &ComputedStyle, b: &BoxLayout) -> Option<Placement> {
        let eye = self.eye(b.node);
        let track = self.track(b.node, Animatable::Transform);
        drawn_placement(style, b.rect, &self.ctx(style), self.media, b.node, eye, track)
    }
}

/// Whether anything may move element `node`'s box, styled `style`, from where layout put it: a transform, a
/// transition of one or the host's translate. Nothing moves most boxes, and [`placement_now`] has none for them;
/// hit testing, which asks of every box it passes, asks this first, without looking the box up.
#[inline]
pub fn may_move(style: &ComputedStyle, media: &Media, node: NodeId) -> bool {
    media.track(node, Animatable::Transform).is_some() || media.translated(node) || !style.transforms().is_empty()
}

/// How element `node`'s box is drawn at the media's time, in page coordinates ([`Placement`]), as hit testing and
/// geometry take points through it: its transform as [`transform_now`] has it, or, off the plane, as the painter
/// draws it. `None` for a box drawn untransformed (or no box).
pub fn placement_now(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    media: &Media,
    node: NodeId,
) -> Option<Placement> {
    let (style, b) = (styles.get(node)?, layout.box_of(node)?);
    if !may_move(style, media, node) {
        return None;
    }
    let track = media.track(node, Animatable::Transform);
    let ctx = style.length_ctx(styles.root, viewport);
    let off_plane = match track {
        Some(k) => track_is_3d(&media.tracks[k], media.time),
        None => style.transforms().iter().any(TransformFn::is_3d),
    };
    if off_plane {
        let eye = holder_eye(tree, styles, layout, viewport, node, (0.0, 0.0));
        return match drawn_placement(style, b.rect, &ctx, media, node, eye, track)? {
            Placement::Projected(HIDDEN) => Some(Placement::Hidden),
            p => Some(p),
        };
    }
    transform_now(style, b.rect, &ctx, media, node).map(Placement::Flat)
}

impl Placement {
    /// Page point `p` taken back into the box's own coordinates: `None` where nothing of it is (a box turned
    /// away or flattened, or a point past the horizon).
    pub fn unproject(&self, p: vector::Point) -> Option<vector::Point> {
        match self {
            Placement::Flat(t) => Some(vector::apply(&vector::invert(t)?, p)),
            Placement::Projected(m) => vector::project(&vector::invert_projective(m)?, p),
            Placement::Hidden => None,
        }
    }

    /// The bounds `r` (`[x0, y0, x1, y1]`, in the box's own coordinates) come to on the page: `None` where
    /// nothing of it shows.
    pub fn bounds(&self, r: [f32; 4]) -> Option<[f32; 4]> {
        match self {
            Placement::Flat(t) => Some(vector::bounds(t, r)),
            Placement::Projected(m) => vector::projective_bounds(m, r),
            Placement::Hidden => None,
        }
    }
}

/// For each [`Cmd::PushProjection`] of `cmds`, in order, whether it's drawn into a layer shown through it rather than
/// directly: when what's inside, at any depth, reads or writes page pixels as they are, which a map that isn't
/// affine can't take to its own coordinates. Filters and backdrops read what's drawn around a pixel; clip paths are
/// placed on device pixels; canvases and effects draw into device pixels themselves. A projection around one
/// that's drawn into a layer is too, so the layer's own transforms stay affine. Both renderers follow it.
pub fn projection_layers(cmds: &[Cmd]) -> Vec<bool> {
    let mut layers = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for cmd in cmds {
        match cmd {
            Cmd::PushProjection(_) => {
                open.push(layers.len());
                layers.push(false);
            }
            Cmd::PopProjection => {
                if let Some(k) = open.pop()
                    && layers[k]
                    && let Some(&outer) = open.last()
                {
                    layers[outer] = true;
                }
            }
            Cmd::PushFilter(_)
            | Cmd::Backdrop { .. }
            | Cmd::PushClipPath(_)
            | Cmd::Host { .. }
            | Cmd::Effect { .. } => {
                if let Some(&k) = open.last() {
                    layers[k] = true;
                }
            }
            _ => {}
        }
    }
    layers
}
