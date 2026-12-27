//! ## A page's shapes
//!
//! What a page draws, as shapes rather than pixels: each letter, box, border and vector path, with its element, its
//! place and its color at that moment of a transition, and the curves around it. An engine makes something else of them
//! than a picture: solid letters, particles that each have a place on a word, a spline to string beads on. Once a frame,
//! after `ruin_document_update`:
//!
//! ```c
//! size_t count;
//! const RuinShape *shapes = ruin_document_shapes(doc, &count);
//! for (size_t i = 0; i < count; i++) {
//!     // Shapes with the same key have the same outline: make a letter's mesh once, and move it each frame.
//!     Mesh *mesh = find_mesh(shapes[i].key);
//!     RuinShapeOutline outline;
//!     if (!mesh && ruin_document_shape_outline(doc, i, &outline) == RUIN_OK)
//!         mesh = make_mesh(shapes[i].key, &outline);
//!     draw_mesh(mesh, shapes[i].to_target, shapes[i].color);
//! }
//! ```

#![cfg_attr(abi, values(RuinShapeKind = RUIN_SHAPE_*))]

use ruin::paint::vector::FillRule;
use ruin::shapes::ShapeKind;

use crate::document::{RuinDocument, RuinNode, RuinRect, handle_of};
use crate::ffi::{Fail, RUIN_ERROR_STATE, RuinStatus, put, with, with_status};

/// A letter, or any other character with an outline. Its units are ems, with y up, from its place on the baseline.
pub const RUIN_SHAPE_LETTER: u32 = 0;
/// A box's background, an underline, a caret. Its units are CSS pixels, from its top left corner.
pub const RUIN_SHAPE_BOX: u32 = 1;
/// The ring between a box and its padding, in the same units: solid, also where it's drawn dashed.
pub const RUIN_SHAPE_BORDER: u32 = 2;
/// A vector path, an svg's or a Lottie animation's, in its own units.
pub const RUIN_SHAPE_PATH: u32 = 3;

/// Something a page drew ([`ruin_document_shapes`]).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinShape {
    /// The element it's of.
    pub element: RuinNode,
    /// Shapes with the same key have the same outline, for as long as the document lives.
    pub key: u64,
    /// [`RUIN_SHAPE_LETTER`] and the rest.
    #[cfg_attr(abi, values(RuinShapeKind))]
    pub kind: u32,
    /// Whether something it's in cuts it off (a list that scrolls), at `clip`. What's all cut off isn't among the shapes.
    pub clipped: bool,
    /// From its outline's units to the target's pixels: a, b, c, d, e and f, as CSS' `matrix()` has them. A point's x
    /// there is `a * x + c * y + e`, and its y `b * x + d * y + f`.
    pub to_target: [f32; 6],
    /// Its color now, red, green, blue and alpha: sRGB-encoded with straight alpha, the opacity of what it's in included.
    /// One with a gradient has the average of its stops.
    pub color: [f32; 4],
    /// The rectangle it shows in when it's `clipped`, in target pixels.
    pub clip: RuinRect,
}

/// One of a [`RuinShapeOutline`]'s lines: cubic curves, end to end.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinContour {
    /// Its first point, in the outline's `points`.
    pub first: u32,
    /// How many it has: where it starts, then for each curve its two middle points and its end. A straight line has its
    /// middle points on it, a third of the way from each end.
    pub count: u32,
    /// Whether it ends where it starts. What's filled is as good as closed.
    pub closed: bool,
}

/// A point of an outline, in its shape's own units ([`RUIN_SHAPE_LETTER`] and the rest).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinShapePoint {
    pub x: f32,
    pub y: f32,
}

/// The curves around a shape ([`ruin_document_shape_outline`]). The arrays stay valid until the document's next outline,
/// or until it's freed.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinShapeOutline {
    /// Its lines, `contour_count` of them.
    pub contours: *const RuinContour,
    pub contour_count: usize,
    /// The points of them all, `point_count` of them.
    pub points: *const RuinShapePoint,
    pub point_count: usize,
    /// The width of the line drawn along them, or 0 when they're filled: every point they wind around is inside.
    pub stroke: f32,
    /// Whether only those they wind around an odd number of times are.
    pub even_odd: bool,
}

/// The shapes a document handed out last.
#[derive(Default)]
pub(crate) struct Shapes {
    of: Vec<ruin::shapes::Shape>,
    out: Vec<RuinShape>,
    contours: Vec<RuinContour>,
    points: Vec<RuinShapePoint>,
}

/// What the page drew in its last update, from the first drawn to the last, as it is at this moment of its transitions and
/// animations, and how many there are at `count`: none before the first update. The array stays valid until this is called
/// again or the document is freed.
///
/// Text whose background shows through it (`background-clip: text`) is letters in that background's color. Shadows,
/// blurred text, pictures and emoji, effects and what's drawn in perspective aren't among them, and a `filter` or a
/// `mask` doesn't change what is.
///
/// # Safety
///
/// `doc` is null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_shapes(doc: *mut RuinDocument, count: *mut usize) -> *const RuinShape {
    // SAFETY: the caller promises `doc` is null or live, and `count` null or writable.
    unsafe {
        put(count, 0);
        with(doc, std::ptr::null(), |d| {
            let s = d.scale;
            d.shapes.of = d.doc.shapes();
            d.shapes.out.clear();
            d.shapes.out.extend(d.shapes.of.iter().map(|shape| RuinShape {
                element: handle_of(shape.element),
                key: shape.key,
                kind: match shape.kind {
                    ShapeKind::Letter => RUIN_SHAPE_LETTER,
                    ShapeKind::Box => RUIN_SHAPE_BOX,
                    ShapeKind::Border => RUIN_SHAPE_BORDER,
                    ShapeKind::Path => RUIN_SHAPE_PATH,
                },
                clipped: shape.clip.is_some(),
                to_target: shape.to_page.map(|v| v * s),
                color: [shape.color.r, shape.color.g, shape.color.b, shape.color.a],
                clip: shape.clip.map_or_else(RuinRect::default, |r| RuinRect {
                    x: r.x * s,
                    y: r.y * s,
                    width: r.w * s,
                    height: r.h * s,
                }),
            }));
            put(count, d.shapes.out.len());
            Ok(d.shapes.out.as_ptr())
        })
    }
}

/// Writes the curves around shape `shape` of the last [`ruin_document_shapes`] to `out`. Most frames change no shape's:
/// keep what you make of one by its `key`. Fails with [`RUIN_ERROR_STATE`] before the first `ruin_document_shapes`, and
/// with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when there's no such shape.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_shape_outline(
    doc: *mut RuinDocument,
    shape: usize,
    out: *mut RuinShapeOutline,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with_status(doc, |d| {
            if out.is_null() {
                return Err(Fail::null("out"));
            }
            let Shapes {
                of, contours, points, ..
            } = &mut d.shapes;
            let Some(s) = of.get(shape) else {
                return Err(match of.is_empty() {
                    true => Fail::new(RUIN_ERROR_STATE, "ruin_document_shapes has given no shapes"),
                    false => Fail::range(format!("there's no shape {shape}: there are {}", of.len())),
                });
            };
            let outline = s.outline();
            contours.clear();
            points.clear();
            for c in &outline.contours {
                contours.push(RuinContour {
                    first: points.len() as u32,
                    count: c.points.len() as u32,
                    closed: c.closed,
                });
                points.extend(c.points.iter().map(|&[x, y]| RuinShapePoint { x, y }));
            }
            put(
                out,
                RuinShapeOutline {
                    contours: contours.as_ptr(),
                    contour_count: contours.len(),
                    points: points.as_ptr(),
                    point_count: points.len(),
                    stroke: outline.stroke,
                    even_odd: outline.rule == FillRule::EvenOdd,
                },
            );
            Ok(())
        })
    }
}
