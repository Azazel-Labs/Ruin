//! CSS Shapes: what lines go around beside a float with a `shape-outside`, in place of its margin box.

use std::hash::{BuildHasher, BuildHasherDefault};
use std::sync::Arc;

use super::{Boxes, Kind};
use crate::flow::{AreaShape, FloatArea, NodeId, Rect as Edges, Size};
use crate::hash::{FastHasher, FastMap};
use crate::layout::Rect;
use crate::layout::basic_shape::{circle, corner_radii, ellipse, inset_box};
use crate::style::computed::{BasicShape, ComputedStyle, Float, FloatShape, ShapeBox, ShapeOutside};
use crate::style::corner;
use crate::style::path::PathNumbers;
use crate::style::values::{BgImage, Color, Length, LengthCtx};

/// How far a curve's lines may be from it, in pixels.
const TOLERANCE: f32 = 0.05;

/// The most pixels across and down that an image is looked at in to find where it's opaque. A bigger box's are bigger.
const MOST_OPAQUE: f32 = 1024.0;

/// How many floats with an image for a shape are looked at that closely. Past that many, and each four times as many,
/// each is looked at in half as many pixels across and down, so that all of them together take no longer than these do.
const CLOSE_IMAGES: usize = 16;

/// How many shapes are kept, at least, before those no float has any more are let go of.
const KEPT: usize = 32;

/// Where images are opaque, for the floats whose `shape-outside` is one: what draws them knows it (see
/// [`crate::layout::Layouter::set_opaque_rows`]).
pub trait OpaqueRows: Send + Sync + std::fmt::Debug {
    /// Where `image` is more opaque than `threshold`, in a box of size `size`. `current` is what `currentcolor` is.
    /// `None` for an image that isn't there, or whose pixels aren't known: lines go around the float's margin box then.
    /// It's looked at in at most `most` pixels across and down.
    fn rows(
        &self,
        image: &BgImage,
        size: [f32; 2],
        current: Color,
        ctx: &LengthCtx,
        threshold: f32,
        most: f32,
    ) -> Option<ImageRows>;

    /// Another number each time an image that was there isn't, or is another one, or one that wasn't there is.
    fn version(&self) -> usize;
}

/// Where an image is opaque in a box, in rows down from its top.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageRows {
    /// How tall each row is: a pixel, or more in a box of very many.
    pub tall: f32,
    /// The first and the last places in each row where it's opaque, from the box's left; `None` for a row without any.
    pub ends: Vec<Option<[f32; 2]>>,
}

/// A float's shape as its element's style has it.
#[derive(Clone, Debug)]
pub(crate) struct ShapeSpec {
    shape: Arc<FloatShape>,
    ctx: LengthCtx,
    color: Color,
    /// The radii of its border box's corners.
    corners: [[Length; 2]; 4],
    opaque: Option<Arc<dyn OpaqueRows>>,
}

/// A float that has a shape.
#[derive(Clone, Debug)]
struct Shaped {
    spec: ShapeSpec,
    /// Its shape as it last came out, and its box's place then.
    last: Option<(NodeId, Place, Option<Arc<FloatArea>>)>,
}

/// A shape worked out, for floats alike to share.
#[derive(Clone, Debug)]
struct Made {
    spec: ShapeSpec,
    place: Place,
    /// The [`OpaqueRows::version`] of its image, if it's one.
    version: Option<usize>,
    area: Option<Arc<FloatArea>>,
}

/// How many paths' lines are kept.
const PATHS: usize = 4;

/// The outlines of the `path()`s followed last: they're the same whatever the size of the box they're in.
#[derive(Clone, Debug, Default)]
struct Paths(Vec<(Arc<BasicShape>, Option<Arc<Outlines>>)>);

/// Points of a path's lines, by its subpaths.
type Outlines = Vec<Vec<[f32; 2]>>;

impl Paths {
    /// The outlines of `shape`, whose path is `d`; `None` when it isn't one.
    fn outlines(&mut self, shape: &Arc<BasicShape>, d: &str) -> Option<Arc<Outlines>> {
        if let Some((_, lines)) = self.0.iter().find(|(s, _)| Arc::ptr_eq(s, shape)) {
            return lines.clone();
        }
        let lines = PathNumbers::parse(d).map(|p| Arc::new(p.outlines(TOLERANCE)));
        if self.0.len() == PATHS {
            self.0.remove(0);
        }
        self.0.push((shape.clone(), lines.clone()));
        lines
    }
}

/// The shapes that lines go around beside floats.
#[derive(Clone, Debug, Default)]
pub(crate) struct FloatShapes {
    /// By DOM node index.
    floats: Vec<Option<Box<Shaped>>>,
    /// How many of them have an image for a shape.
    images: usize,
    /// How closely images were looked at in the last layout.
    looked: Option<f32>,
    /// The shapes worked out, by a hash of what they were for.
    made: FastMap<u64, Vec<Made>>,
    /// How many there are of them, and how many there were when those no float had were last let go of.
    kept: (usize, usize),
    paths: Paths,
    /// How many shapes were worked out.
    #[cfg(test)]
    pub(crate) worked_out: usize,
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
    /// The most pixels across and down that its image is looked at in, if it's one.
    most: f32,
}

impl Place {
    /// A hash that's the same for places alike.
    fn hash(&self) -> u64 {
        let edges = |e: Edges<f32>| [e.left, e.right, e.top, e.bottom];
        let own = [self.margin_box.width, self.margin_box.height, self.container, self.most];
        // 0 and -0 are alike.
        let bits =
            [own, edges(self.margin), edges(self.border), edges(self.padding)].map(|e| e.map(|v| (v + 0.0).to_bits()));
        BuildHasherDefault::<FastHasher>::default().hash_one(bits)
    }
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
        })
    }

    /// Whether the shape is an image.
    fn image(&self) -> bool {
        matches!(self.shape.outside, ShapeOutside::Image(_))
    }

    /// The [`OpaqueRows::version`] of the image the shape is, if it's one.
    fn version(&self) -> Option<usize> {
        if !self.image() {
            return None;
        }
        self.opaque.as_ref().map(|o| o.version())
    }

    /// Whether the shape comes out as `other` does in the same place.
    fn alike(&self, other: &ShapeSpec) -> bool {
        let same = match self.shape.outside {
            ShapeOutside::Box(_) => self.corners == other.corners,
            ShapeOutside::Image(_) => {
                self.color == other.color
                    && match (&self.opaque, &other.opaque) {
                        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                        (a, b) => a.is_none() && b.is_none(),
                    }
            }
            _ => true,
        };
        same && self.ctx == other.ctx && (Arc::ptr_eq(&self.shape, &other.shape) || self.shape == other.shape)
    }

    /// The shape and its margin, from the margin box's top left. `None` when it can't be told, and lines go around the
    /// whole margin box.
    fn shape_in(&self, place: &Place, paths: &mut Paths) -> Option<AreaShape> {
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
        let path = |lines: &Outlines, r: Rect| {
            let moved = |o: &Vec<[f32; 2]>| o.iter().map(|p| [p[0] + r.x, p[1] + r.y]).collect();
            outlines(lines.iter().map(moved).collect())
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
                    BasicShape::Path { d, .. } => path(&*paths.outlines(shape, d)?, r),
                    BasicShape::Shape { path: commands, .. } => {
                        path(&commands.resolve(r.w, r.h, ctx).outlines(TOLERANCE), r)
                    }
                }
            }
            ShapeOutside::Image(image) => {
                let r = content_box;
                let rows = (self.opaque.as_ref()?).rows(
                    image,
                    [r.w, r.h],
                    self.color,
                    ctx,
                    self.shape.threshold,
                    place.most,
                )?;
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

impl FloatShapes {
    /// Whether no float has had a shape.
    pub(super) fn is_empty(&self) -> bool {
        self.floats.is_empty()
    }

    /// Forgets every float, but not the shapes worked out, for those that come in their place.
    pub(super) fn clear(&mut self) {
        self.floats.clear();
        self.images = 0;
        self.looked = None;
    }

    fn set(&mut self, dom: usize, spec: Option<ShapeSpec>) {
        if self.floats.len() <= dom {
            if spec.is_none() {
                return;
            }
            self.floats.resize_with(dom + 1, || None);
        }
        self.images += usize::from(spec.as_ref().is_some_and(ShapeSpec::image));
        let before = std::mem::replace(
            &mut self.floats[dom],
            spec.map(|spec| Box::new(Shaped { spec, last: None })),
        );
        self.images -= usize::from(before.is_some_and(|b| b.spec.image()));
    }

    /// The most pixels across and down that each image is looked at in.
    fn most(&self) -> f32 {
        let (mut most, mut close) = (MOST_OPAQUE, CLOSE_IMAGES);
        while self.images > close && most > 1.0 {
            most /= 2.0;
            close *= 4;
        }
        most
    }

    fn area(&mut self, dom: usize, n: NodeId, place: Place) -> Option<Arc<FloatArea>> {
        let float = self.floats[dom].as_mut()?;
        if let Some((_, at, area)) = &float.last
            && *at == place
        {
            return area.clone();
        }
        let (spec, version) = (&float.spec, float.spec.version());
        let alike = self.made.entry(place.hash()).or_default();
        let known = alike
            .iter()
            .find(|m| m.place == place && m.version == version && m.spec.alike(spec));
        let area = match known {
            Some(made) => made.area.clone(),
            None => {
                #[cfg(test)]
                {
                    self.worked_out += 1;
                }
                let shape = spec.shape_in(&place, &mut self.paths);
                let area = shape.map(|s| Arc::new(FloatArea::new(place.margin_box.width, place.margin_box.height, s)));
                alike.push(Made {
                    spec: spec.clone(),
                    place,
                    version,
                    area: area.clone(),
                });
                self.kept.0 += 1;
                area
            }
        };
        float.last = Some((n, place, area.clone()));
        if self.kept.0 > (2 * self.kept.1).max(KEPT) {
            self.made.retain(|_, alike| {
                alike.retain(|m| m.area.as_ref().is_some_and(|a| Arc::strong_count(a) > 1));
                !alike.is_empty()
            });
            let left = self.made.values().map(Vec::len).sum();
            self.kept = (left, left);
        }
        area
    }
}

impl Boxes {
    /// Sets the shape lines go around beside element `dom`, when it floats.
    pub(crate) fn set_float_shape(&mut self, dom: usize, spec: Option<ShapeSpec>) {
        self.float_shapes.set(dom, spec);
    }

    /// Lays out again the lines beside the images that floats have for shapes, where there are so many more or fewer of
    /// them than in the last layout that they're looked at more or less closely.
    pub(super) fn look_at_images_again(&mut self) {
        let most = self.float_shapes.most();
        if self
            .float_shapes
            .looked
            .replace(most)
            .is_none_or(|before| before == most)
        {
            return;
        }
        let floats = self.float_shapes.floats.iter().flatten().filter(|f| f.spec.image());
        let again: Vec<NodeId> = floats.filter_map(|f| Some(f.last.as_ref()?.0)).collect();
        for n in again {
            self.mark_dirty(n);
        }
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
        let image = self.float_shapes.floats.get(dom.index())?.as_ref()?.spec.image();
        if self.frame(n).vertical() {
            return None;
        }
        let place = Place {
            margin_box,
            margin,
            border,
            padding,
            container,
            most: if image { self.float_shapes.most() } else { 0.0 },
        };
        self.float_shapes.area(dom.index(), n, place)
    }
}
