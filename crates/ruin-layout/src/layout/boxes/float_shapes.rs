//! CSS Shapes: what lines go around beside a float with a `shape-outside`, in place of its margin box.

use std::sync::Arc;

use super::{Boxes, Kind};
use crate::flow::{AreaShape, FloatArea, NodeId, Rect as Edges, Size};
use crate::layout::Rect;
use crate::layout::basic_shape::{circle, corner_radii, ellipse, inset_box};
use crate::style::computed::{BasicShape, ComputedStyle, Float, FloatShape, ShapeBox, ShapeOutside};
use crate::style::corner;
use crate::style::path::PathNumbers;
use crate::style::values::{BgImage, Color, Length, LengthCtx};

/// How far a curve's lines may be from it, in pixels.
const TOLERANCE: f32 = 0.05;

/// Where images are opaque, for the floats whose `shape-outside` is one: what draws them knows it (see
/// [`crate::layout::Layouter::set_opaque_rows`]).
pub trait OpaqueRows: Send + Sync + std::fmt::Debug {
    /// Where `image` is more opaque than `threshold`, in a box of size `size`. `current` is what `currentcolor` is.
    /// `None` for an image that isn't there, or whose pixels aren't known: lines go around the float's margin box then.
    fn rows(
        &self,
        image: &BgImage,
        size: [f32; 2],
        current: Color,
        ctx: &LengthCtx,
        threshold: f32,
    ) -> Option<ImageRows>;
}

/// Where an image is opaque in a box, in rows down from its top.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageRows {
    /// How tall each row is: a pixel, or more in a box of very many.
    pub tall: f32,
    /// The first and the last places in each row where it's opaque, from the box's left; `None` for a row without any.
    pub ends: Vec<Option<[f32; 2]>>,
}

/// A float's shape as its element's style has it, and as it last came out.
#[derive(Clone, Debug)]
pub(crate) struct ShapeSpec {
    shape: Arc<FloatShape>,
    ctx: LengthCtx,
    color: Color,
    /// The radii of its border box's corners.
    corners: [[Length; 2]; 4],
    opaque: Option<Arc<dyn OpaqueRows>>,
    last: Option<(Place, Option<Arc<FloatArea>>)>,
}

/// The boxes of a float, which its shape is in: it's made again only when they change.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    margin_box: Size<f32>,
    margin: Edges<f32>,
    border: Edges<f32>,
    padding: Edges<f32>,
    /// Percentages of the shape's margin are of it.
    container: f32,
}

/// `r` with `by` taken off its sides.
fn inside(r: Rect, by: Edges<f32>) -> Rect {
    Rect::new(
        r.x + by.left,
        r.y + by.top,
        (r.w - by.left - by.right).max(0.0),
        (r.h - by.top - by.bottom).max(0.0),
    )
}

/// A corner's radius outside a margin: as much longer, but less so for a corner that's sharper than its margin is
/// wide, so that a square one stays square.
fn outset(radius: f32, margin: f32) -> f32 {
    if radius <= 0.0 {
        0.0
    } else if margin <= radius {
        (radius + margin).max(0.0)
    } else {
        radius + margin * (1.0 + (radius / margin - 1.0).powi(3))
    }
}

impl ShapeSpec {
    /// The shape `style` gives lines to go around, if it floats and has one.
    pub(crate) fn of(
        style: &ComputedStyle,
        ctx: &LengthCtx,
        opaque: &Option<Arc<dyn OpaqueRows>>,
    ) -> Option<ShapeSpec> {
        let shape = style.shape.as_ref()?;
        if style.float == Float::None || shape.outside == ShapeOutside::None {
            return None;
        }
        Some(ShapeSpec {
            shape: shape.clone(),
            ctx: *ctx,
            color: style.color,
            corners: std::array::from_fn(|k| style.corner(k)),
            opaque: opaque.clone(),
            last: None,
        })
    }

    fn area(&mut self, place: Place) -> Option<Arc<FloatArea>> {
        if let Some((at, area)) = &self.last
            && *at == place
        {
            return area.clone();
        }
        let shape = self.shape_in(&place);
        let area = shape.map(|s| Arc::new(FloatArea::new(place.margin_box.width, place.margin_box.height, s)));
        self.last = Some((place, area.clone()));
        area
    }

    /// The shape and its margin, from the margin box's top left. `None` when it can't be told, and lines go around the
    /// whole margin box.
    fn shape_in(&self, place: &Place) -> Option<AreaShape> {
        let ctx = &self.ctx;
        let margin = self.shape.margin.resolve(place.container, ctx).max(0.0);
        let margin_box = Rect::new(0.0, 0.0, place.margin_box.width, place.margin_box.height);
        let border_box = inside(margin_box, place.margin);
        let padding_box = inside(border_box, place.border);
        let half_border = place.border.map(|w| w / 2.0);
        let content_box = inside(padding_box, place.padding);
        let rect = |b: ShapeBox| match b {
            ShapeBox::Margin => margin_box,
            ShapeBox::Border => border_box,
            ShapeBox::HalfBorder => inside(border_box, half_border),
            ShapeBox::Padding => padding_box,
            ShapeBox::Content => content_box,
        };
        let edges = |r: Rect| [r.x, r.y, r.x + r.w, r.y + r.h];
        let outlines = |outlines: Vec<Vec<[f32; 2]>>| {
            // Fewer points than three hold nothing.
            let outlines = outlines.into_iter().filter(|o| o.len() > 2).collect();
            AreaShape::Outlines { outlines, margin }
        };
        let path = |path: PathNumbers, r: Rect| {
            let mut lines = path.outlines(TOLERANCE);
            for p in lines.iter_mut().flatten() {
                *p = [p[0] + r.x, p[1] + r.y];
            }
            outlines(lines)
        };
        Some(match &self.shape.outside {
            ShapeOutside::None => return None,
            ShapeOutside::Box(b) => {
                let radii = corner_radii(&self.corners, border_box, border_box.w, border_box.h, ctx).map(corner::radii);
                let (m, b1, p) = (place.margin, place.border, place.padding);
                // How far the box's sides are outside the border box's: from the left and the top, by corner.
                let sides = |e: Edges<f32>| {
                    [
                        [e.left, e.top],
                        [e.right, e.top],
                        [e.right, e.bottom],
                        [e.left, e.bottom],
                    ]
                };
                let less = |radii: [[f32; 2]; 4], by: Edges<f32>| {
                    let by = sides(by);
                    std::array::from_fn(|k| std::array::from_fn(|axis| (radii[k][axis] - by[k][axis]).max(0.0)))
                };
                let radii = match b {
                    ShapeBox::Margin => {
                        let by = sides(m);
                        std::array::from_fn(|k| std::array::from_fn(|axis| outset(radii[k][axis], by[k][axis])))
                    }
                    ShapeBox::Border => radii,
                    ShapeBox::HalfBorder => less(radii, half_border),
                    ShapeBox::Padding => less(radii, b1),
                    ShapeBox::Content => less(less(radii, b1), p),
                };
                AreaShape::rounded(edges(rect(*b)), radii, margin)
            }
            ShapeOutside::Shape(shape, b) => {
                let r = rect(*b);
                match &**shape {
                    BasicShape::Inset { insets, radii } => {
                        let [x0, y0, x1, y1] = inset_box(insets, r, ctx);
                        let radii = corner_radii(radii, r, x1 - x0, y1 - y0, ctx).map(corner::radii);
                        AreaShape::rounded([x0, y0, x1, y1], radii, margin)
                    }
                    BasicShape::Circle { radius, at } => {
                        let ([x, y], r) = circle(*radius, *at, r, ctx);
                        AreaShape::rounded([x - r, y - r, x + r, y + r], [[r; 2]; 4], margin)
                    }
                    BasicShape::Ellipse { rx, ry, at } => {
                        let ([x, y], rx, ry) = ellipse(*rx, *ry, *at, r, ctx);
                        AreaShape::rounded([x - rx, y - ry, x + rx, y + ry], [[rx, ry]; 4], margin)
                    }
                    BasicShape::Polygon { points, .. } => outlines(vec![
                        points
                            .iter()
                            .map(|(x, y)| [r.x + x.resolve(r.w, ctx), r.y + y.resolve(r.h, ctx)])
                            .collect(),
                    ]),
                    BasicShape::Path { d, .. } => path(PathNumbers::parse(d)?, r),
                    BasicShape::Shape { path: commands, .. } => path(commands.resolve(r.w, r.h, ctx), r),
                }
            }
            ShapeOutside::Image(image) => {
                let r = content_box;
                let rows = (self.opaque.as_ref()?).rows(image, [r.w, r.h], self.color, ctx, self.shape.threshold)?;
                let within = |ends: Option<[f32; 2]>| Some(ends?.map(|x| x + r.x));
                AreaShape::Rows {
                    top: r.y,
                    tall: rows.tall,
                    rows: rows.ends.into_iter().map(within).collect(),
                    inset: 0.5,
                    margin,
                }
            }
        })
    }
}

impl Boxes {
    /// Sets the shape lines go around beside element `dom`, when it floats.
    pub(crate) fn set_float_shape(&mut self, dom: usize, spec: Option<ShapeSpec>) {
        if self.float_shapes.len() <= dom {
            if spec.is_none() {
                return;
            }
            self.float_shapes.resize_with(dom + 1, || None);
        }
        self.float_shapes[dom] = spec.map(Box::new);
    }

    /// What lines go around beside float `n`, whose margin box is `margin_box` big, if not that box: `None` too in a
    /// vertical writing mode, whose boxes are laid out on their side.
    pub(crate) fn float_area(
        &mut self,
        n: NodeId,
        margin_box: Size<f32>,
        margin: Edges<f32>,
        border: Edges<f32>,
        padding: Edges<f32>,
        container: f32,
    ) -> Option<Arc<FloatArea>> {
        let (Kind::Element(dom) | Kind::TextBox(dom, _)) = self.kind(n) else {
            return None;
        };
        if self.float_shapes.get(dom.index())?.is_none() || self.frame(n).vertical() {
            return None;
        }
        self.float_shapes[dom.index()].as_mut()?.area(Place {
            margin_box,
            margin,
            border,
            padding,
            container,
        })
    }
}
