//! Painting an `svg` element: its shapes, painted by their computed `fill` and `stroke` (presentation attributes
//! cascade as CSS) in colors or gradients, as [`Cmd::Path`]s in its content box; `use` and `symbol`, nested
//! viewports, clip paths, masks, and group opacity as a layer.
//!
//! Each element's geometry is parsed once and kept, keyed by a hash of its attributes, so a repaint (a hover
//! that changes `fill`, say) only walks the tree and emits commands.
mod bounds;
mod marker;
mod pattern;
mod text;

use pattern::Server;

pub(crate) use bounds::Boxes;
use bounds::*;
pub(crate) use text::*;

use std::borrow::Cow;
use std::sync::Arc;

use crate::dom::{Atoms, NodeId, NodeKind, Tree};
use crate::layout::{BoxLayout, Rect};
use crate::style::computed::{
    self, BlendMode, ClipPathValue, ComputedStyle, Display, DominantBaseline, Geometry, GeometryBox, Isolation,
    MaskType, SvgFill, SvgPaint, TextAnchor, TransformBox, Visibility,
};
use crate::style::transition::{Animatable, AnimatedValue};
use crate::style::values::{Color, ColorValue, Length, Size};
use crate::text::{FontId, OutlineSegment, ParagraphParams, TextAlign, TextRun};

use crate::paint::clip::{fill_rule, shape_part};
use crate::paint::mask::MaskSpace;
use crate::paint::vector::{
    self, Dash, FillRule, Fnv, IDENTITY, LineCap, LineJoin, Path, PathBuilder, PathStyle, Point, Polyline, Seg, Stroke,
    Transform,
};
use crate::paint::{
    Brush, Builder, ClipPart, ClipPath, Cmd, ExactShape, GlyphPos, ITALIC_SKEW, PathGradient, RRect, Spread, Stop,
};

/// How many gradients a `href` chain follows before it gives up (on a loop, say).
const MAX_HREFS: usize = 8;

/// How many `use` elements deep a drawing goes before it stops (on one that draws itself, say).
pub(crate) const MAX_USES: u32 = 8;

/// How many elements one svg draws through its `use` elements: ten uses each of ten of the one before, a few times over, are
/// billions.
const MOST_USED: u32 = 100_000;

/// What an svg has used of what one may, as it's drawn.
#[derive(Clone, Copy, Default)]
pub(crate) struct Used {
    /// How many elements were drawn through its `use` elements and patterns.
    elements: u32,
    /// How many edges were made to join the tiles of its patterns.
    edges: usize,
}

/// How many `tspan` elements deep svg text goes.
const MAX_TSPANS: u32 = 16;

/// What an element of an svg is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// A `g`: its children draw.
    Group,
    /// An `svg`: its children draw in its viewport.
    Viewport,
    /// A shape: it draws.
    Shape,
    /// A `use`: the element its `href` names draws.
    Use,
    /// A `symbol`: its children draw where a `use` names it.
    Symbol,
    /// A `marker`: its children draw on the vertices of the paths that name it.
    Marker,
    /// A `clipPath`: its shapes clip what names it.
    ClipPath,
    /// A `mask`: what it draws masks what names it.
    Mask,
    /// A `text`: its text, and its `tspan`s', draws.
    Text,
    /// Anything else: neither it nor its children draw.
    Other,
}

/// What an element's attributes mean, parsed.
#[derive(Clone, Debug)]
pub(crate) struct Parsed {
    /// A hash of the attributes (and of the viewport size percentages are of) these were parsed from.
    hash: u64,
    role: Role,
    path: Option<Arc<Path>>,
    /// The shape a `rect` (with even corners), `circle` or `ellipse` is, which a clip path covers exactly.
    exact: Option<ExactShape>,
    /// A shape's `pathLength`: the length its dashes are measured along it by, in place of its own.
    path_length: Option<f32>,
    transform: Option<Transform>,
    /// The viewBox, for an `svg`.
    view_box: Option<[f32; 4]>,
    /// How the viewBox fits: the alignment on each axis (0 to 1), and whether it's scaled to cover (`slice`);
    /// `None` stretches it (`none`).
    fit: Option<([f32; 2], bool)>,
    /// A shape's bounds in user units (x0, y0, x1, y1), which `objectBoundingBox` gradients are fractions of.
    bbox: Option<[f32; 4]>,
    /// What a line along its path covers: the line it was last asked for with, and its bounds.
    lined: Option<(Stroke, Option<[f32; 4]>)>,
    /// A gradient or pattern definition.
    server: Option<Server>,
    /// A gradient `stop`'s offset, 0 to 1.
    offset: Option<f32>,
    /// The id a `use` draws.
    href: Option<Arc<str>>,
    /// `x` and `y` of a `use` or a nested `svg`, and its `width` and `height` where it sets them.
    at: [f32; 2],
    size: [Option<f32>; 2],
    /// Whether a `clipPath`'s coordinates are fractions of the clipped element's bounds (`objectBoundingBox`).
    bbox_units: bool,
    /// A `mask`'s own attributes.
    mask: Option<MaskDef>,
    /// A `marker`'s own attributes.
    marker: Option<marker::MarkerDef>,
    /// Whether it's a shape that takes markers (a `path`, `line`, `polyline` or `polygon`).
    markable: bool,
    /// A `text`'s or a `tspan`'s `x` and `y` where it sets them (the first of a list), and its `dx` and `dy`.
    placed: [Option<f32>; 2],
    shift: [f32; 2],
    /// When it was last used, so a rebuild can drop what's gone.
    pub(crate) seen: u32,
}

/// A gradient element's attributes, each `None` where it doesn't set it (and takes it from the gradient its
/// `href` names, or the default).
#[derive(Clone, Debug, PartialEq)]
struct GradientDef {
    radial: bool,
    /// `gradientUnits`: true for `userSpaceOnUse`.
    user_space: Option<bool>,
    transform: Option<Transform>,
    spread: Option<Spread>,
    /// `x1`, `y1`, `x2`, `y2` for a linear gradient; `cx`, `cy`, `r`, `fx`, `fy` for a radial one. Each is a number
    /// and whether it was a percentage (kept as a fraction).
    coords: [Option<(f32, bool)>; 5],
    /// The id of the gradient this one starts from.
    href: Option<Arc<str>>,
}

/// A `mask` element's attributes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct MaskDef {
    /// `maskUnits`: true for `userSpaceOnUse`, where the region is in user units rather than fractions of the
    /// masked element's bounds.
    user_space: bool,
    /// `maskContentUnits`: true for `objectBoundingBox`, where what it draws is in fractions of those bounds.
    content_bbox: bool,
    /// `x`, `y`, `width` and `height` of the region it masks in, where it sets them: each a number and whether it
    /// was a percentage (kept as a fraction).
    region: [Option<(f32, bool)>; 4],
}

/// A shape's or a nested svg's geometry properties (`cx`, `cy`, `r`, `rx`, `ry`, `x`, `y`, `width`, `height`), in user
/// units, as its style or a running animation gives them; `None` is `auto`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Geo {
    center: [f32; 2],
    r: f32,
    radii: [Option<f32>; 2],
    at: [f32; 2],
    /// `None` where its attributes say.
    size: [Option<f32>; 2],
}

/// A gradient coordinate: a number, or a percentage as a fraction.
fn coord(v: &str) -> Option<(f32, bool)> {
    match v.trim().strip_suffix('%') {
        Some(p) => number(p).map(|p| (p / 100.0, true)),
        None => number(v).map(|n| (n, false)),
    }
}

/// The line `svg` strokes with, `width` wide, without its dashes.
fn undashed(svg: &SvgPaint, width: f32) -> Stroke {
    Stroke {
        width,
        cap: match svg.stroke_linecap {
            computed::LineCap::Butt => LineCap::Butt,
            computed::LineCap::Round => LineCap::Round,
            computed::LineCap::Square => LineCap::Square,
        },
        join: match svg.stroke_linejoin {
            computed::LineJoin::Miter => LineJoin::Miter,
            computed::LineJoin::Round => LineJoin::Round,
            computed::LineJoin::Bevel => LineJoin::Bevel,
        },
        miter_limit: svg.stroke_miterlimit,
        dash: None,
    }
}

/// How long `path` is, in its own units.
fn path_length(path: &Path) -> f32 {
    let Some(b) = path_bounds(path) else { return 0.0 };
    // Flattened finely enough that the chords are within a thousandth of the curves.
    let size = (b[2] - b[0]).max(b[3] - b[1]);
    let s = if size > 0.0 { 1024.0 / size } else { 1.0 };
    let mut lines = vector::Polylines::default();
    vector::flatten(path, &[s, 0.0, 0.0, s, 0.0, 0.0], &IDENTITY, &mut lines);
    let mut total = 0.0;
    for (points, closed) in lines.iter() {
        let close = closed.then(|| {
            [
                *points.last().unwrap_or(&[0.0; 2]),
                *points.first().unwrap_or(&[0.0; 2]),
            ]
        });
        for w in points.windows(2).map(|w| [w[0], w[1]]).chain(close) {
            total += (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        }
    }
    total
}

/// How an svg shape's dashes are laid along it, besides its style: the value of a running animation or transition
/// of its `stroke-dashoffset`, and its `pathLength`.
#[derive(Clone, Copy, Default)]
pub(crate) struct Dashing {
    pub(crate) offset: Option<crate::style::transition::LayoutValue>,
    pub(crate) path_length: Option<f32>,
}

fn number(v: &str) -> Option<f32> {
    let v = v.trim();
    let n: f32 = v.strip_suffix("px").unwrap_or(v).trim().parse().ok()?;
    n.is_finite().then_some(n)
}

use crate::style::path::svg_length as length;

/// `preserveAspectRatio`.
/// The first length of a list of them (svg text's `x`, `y`, `dx` and `dy` can give one per character).
fn first_length(v: &str, basis: f32) -> Option<f32> {
    let first = v
        .split(|c: char| c.is_whitespace() || c == ',')
        .find(|s| !s.is_empty())?;
    length(first, basis)
}

fn fit(v: &str) -> Option<Option<([f32; 2], bool)>> {
    let mut words = v.split_ascii_whitespace();
    let align = words.next()?;
    if align == "none" {
        return Some(None);
    }
    let axis = |s: &str| match s {
        "Min" => Some(0.0),
        "Mid" => Some(0.5),
        "Max" => Some(1.0),
        _ => None,
    };
    let rest = align.strip_prefix('x')?;
    let (x, y) = rest.split_at_checked(3)?;
    let ax = axis(x)?;
    let ay = axis(y.strip_prefix('Y')?)?;
    let slice = match words.next() {
        None | Some("meet") => false,
        Some("slice") => true,
        Some(_) => return None,
    };
    Some(Some(([ax, ay], slice)))
}

/// A viewBox, and how it fits (`preserveAspectRatio`'s alignment and whether it slices).
type ViewFit = (Option<[f32; 4]>, Option<([f32; 2], bool)>);

/// The transform from an svg's user units to the page: its viewBox fitted to its content box.
fn viewport_transform(content: Rect, view_box: Option<[f32; 4]>, fit: Option<([f32; 2], bool)>) -> Transform {
    let Some([vx, vy, vw, vh]) = view_box else {
        return [1.0, 0.0, 0.0, 1.0, content.x, content.y];
    };
    let (sx, sy) = (content.w / vw, content.h / vh);
    match fit {
        None => [sx, 0.0, 0.0, sy, content.x - vx * sx, content.y - vy * sy],
        Some(([ax, ay], slice)) => {
            let s = if slice { sx.max(sy) } else { sx.min(sy) };
            let tx = content.x - vx * s + (content.w - vw * s) * ax;
            let ty = content.y - vy * s + (content.h - vh * s) * ay;
            [s, 0.0, 0.0, s, tx, ty]
        }
    }
}

/// Parses an element of an svg. `basis` is the size of the viewport its percentages are of.
fn parse(tag: &str, attrs: &[(&str, &str)], hash: u64, basis: [f32; 2], geo: Geo) -> Parsed {
    let role = match tag {
        "g" => Role::Group,
        "svg" => Role::Viewport,
        "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" => Role::Shape,
        "use" => Role::Use,
        "symbol" => Role::Symbol,
        "marker" => Role::Marker,
        "clippath" => Role::ClipPath,
        "mask" => Role::Mask,
        "text" => Role::Text,
        _ => Role::Other,
    };
    let get = |name: &str| attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
    let len = |name: &str, b: f32| get(name).and_then(|v| length(v, b));
    let x = |name: &str| len(name, basis[0]).unwrap_or(0.0);
    let y = |name: &str| len(name, basis[1]).unwrap_or(0.0);
    let size = [
        geo.size[0].or(len("width", basis[0])),
        geo.size[1].or(len("height", basis[1])),
    ];
    let path = (role == Role::Shape).then(|| {
        let mut b = PathBuilder::new();
        match tag {
            "path" => return Arc::new(get("d").map(|d| vector::parse_path_data(d).0).unwrap_or_default()),
            "rect" | "ellipse" => {
                // `auto` takes the other radius, or 0 where both are.
                let (rx, ry) = match geo.radii {
                    [Some(rx), Some(ry)] => (rx, ry),
                    [Some(r), None] | [None, Some(r)] => (r, r),
                    [None, None] => (0.0, 0.0),
                };
                if tag == "rect" {
                    b.rect(
                        geo.at[0],
                        geo.at[1],
                        size[0].unwrap_or(0.0),
                        size[1].unwrap_or(0.0),
                        rx,
                        ry,
                    );
                } else {
                    b.ellipse(geo.center[0], geo.center[1], rx, ry);
                }
            }
            "circle" => b.ellipse(geo.center[0], geo.center[1], geo.r, geo.r),
            "line" => {
                b.move_to([x("x1"), y("y1")]);
                b.line_to([x("x2"), y("y2")]);
            }
            _ => {
                let mut n = Vec::new();
                if let Some(points) = get("points") {
                    // SVG draws the points up to an error, and drops an odd one out.
                    let _ = vector::parse_numbers(points, &mut n);
                }
                let pts: Vec<Point> = n.as_chunks::<2>().0.to_vec();
                b.polyline(&pts, Polyline::when(tag == "polygon"));
            }
        }
        Arc::new(b.finish())
    });
    let exact = match tag {
        "rect" => {
            let (w, h) = (size[0].unwrap_or(0.0), size[1].unwrap_or(0.0));
            // As the path is: radii no more than half the sides, and a corner square where either is 0.
            let [rx, ry] = match geo.radii {
                [Some(rx), Some(ry)] => [rx, ry],
                [Some(r), None] | [None, Some(r)] => [r, r],
                [None, None] => [0.0, 0.0],
            };
            let (rx, ry) = (rx.clamp(0.0, w / 2.0), ry.clamp(0.0, h / 2.0));
            let r = if rx == 0.0 || ry == 0.0 { 0.0 } else { rx };
            (w > 0.0 && h > 0.0 && (r == 0.0 || rx == ry))
                .then(|| ExactShape::Rounded(RRect::new(Rect::new(geo.at[0], geo.at[1], w, h), [r; 4])))
        }
        "ellipse" => match geo.radii {
            [Some(rx), Some(ry)] | [Some(rx @ ry), None] | [None, Some(rx @ ry)] if rx > 0.0 && ry > 0.0 => {
                Some(ExactShape::Ellipse {
                    center: geo.center,
                    radii: [rx, ry],
                })
            }
            _ => None,
        },
        "circle" if geo.r > 0.0 => Some(ExactShape::Ellipse {
            center: geo.center,
            radii: [geo.r, geo.r],
        }),
        _ => None,
    };
    let gradient = matches!(tag, "lineargradient" | "radialgradient").then(|| {
        let radial = tag == "radialgradient";
        let names = if radial {
            ["cx", "cy", "r", "fx", "fy"]
        } else {
            ["x1", "y1", "x2", "y2", ""]
        };
        GradientDef {
            radial,
            user_space: get("gradientunits").and_then(|v| match v.trim() {
                "userSpaceOnUse" => Some(true),
                "objectBoundingBox" => Some(false),
                _ => None,
            }),
            transform: get("gradienttransform").and_then(vector::parse_transform),
            spread: get("spreadmethod").and_then(|v| match v.trim() {
                "pad" => Some(Spread::Pad),
                "reflect" => Some(Spread::Reflect),
                "repeat" => Some(Spread::Repeat),
                _ => None,
            }),
            coords: names.map(|n| get(n).and_then(coord)),
            href: get("href")
                .or_else(|| get("xlink:href"))
                .and_then(|v| v.trim().strip_prefix('#'))
                .map(Arc::from),
        }
    });
    let offset = (tag == "stop").then(|| get("offset").and_then(coord).map_or(0.0, |(v, _)| v.clamp(0.0, 1.0)));
    let view_box = matches!(tag, "svg" | "symbol" | "marker" | "pattern")
        .then(|| get("viewbox"))
        .flatten()
        .and_then(|v| {
            let mut n = Vec::new();
            vector::parse_numbers(v, &mut n)?;
            (n.len() == 4 && n[2] > 0.0 && n[3] > 0.0).then(|| [n[0], n[1], n[2], n[3]])
        });
    Parsed {
        hash,
        role,
        exact,
        bbox: path.as_deref().and_then(path_bounds),
        lined: None,
        server: if tag == "pattern" {
            Some(Server::Pattern(pattern::Pattern::parse(&get, basis)))
        } else {
            gradient.map(Server::Gradient)
        },
        offset,
        path_length: (role == Role::Shape)
            .then(|| get("pathlength").and_then(number))
            .flatten()
            .filter(|&l| l > 0.0),
        path,
        transform: get("transform").and_then(vector::parse_transform),
        href: (role == Role::Use)
            .then(|| get("href").or_else(|| get("xlink:href")))
            .flatten()
            .and_then(|v| v.trim().strip_prefix('#'))
            .map(Arc::from),
        // A nested svg's `x` and `y` are geometry properties; a use's are its own attributes.
        at: if tag == "svg" { geo.at } else { [x("x"), y("y")] },
        size,
        bbox_units: role == Role::ClipPath && get("clippathunits").is_some_and(|v| v.trim() == "objectBoundingBox"),
        mask: (role == Role::Mask).then(|| MaskDef {
            user_space: get("maskunits").is_some_and(|v| v.trim() == "userSpaceOnUse"),
            content_bbox: get("maskcontentunits").is_some_and(|v| v.trim() == "objectBoundingBox"),
            region: ["x", "y", "width", "height"].map(|n| get(n).and_then(coord)),
        }),
        marker: (role == Role::Marker).then(|| marker::MarkerDef::parse(&get, basis)),
        markable: matches!(tag, "path" | "line" | "polyline" | "polygon"),
        view_box,
        placed: [
            get("x").and_then(|v| first_length(v, basis[0])),
            get("y").and_then(|v| first_length(v, basis[1])),
        ],
        shift: [
            get("dx").and_then(|v| first_length(v, basis[0])).unwrap_or(0.0),
            get("dy").and_then(|v| first_length(v, basis[1])).unwrap_or(0.0),
        ],
        fit: get("preserveaspectratio")
            .and_then(fit)
            .unwrap_or(Some(([0.5, 0.5], false))),
        seen: 0,
    }
}

/// The region of mask `def` of what has the bounds `bbox` in a viewport `basis` in size, in user units: fractions of the
/// bounds by default, -10% to 120% of them.
fn mask_region(def: &MaskDef, bbox: Option<[f32; 4]>, basis: [f32; 2]) -> Option<[f32; 4]> {
    if def.user_space {
        let at = |i: usize, default: f32, of: f32| match def.region[i] {
            None => default * of,
            Some((v, true)) => v * of,
            Some((v, false)) => v,
        };
        Some([
            at(0, -0.1, basis[0]),
            at(1, -0.1, basis[1]),
            at(2, 1.2, basis[0]),
            at(3, 1.2, basis[1]),
        ])
    } else {
        bbox.map(|[x0, y0, x1, y1]| {
            let at = |i: usize, default: f32| def.region[i].map_or(default, |(v, _)| v);
            let (w, h) = (x1 - x0, y1 - y0);
            [
                x0 + at(0, -0.1) * w,
                y0 + at(1, -0.1) * h,
                at(2, 1.2) * w,
                at(3, 1.2) * h,
            ]
        })
    }
}

impl Builder<'_> {
    /// An `svg` box's drawing, if it's an svg and visible.
    pub(crate) fn svg_content(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        // An svg that no longer draws has no shapes to hit.
        if let Some(shapes) = self.svg_shapes.get_mut(&b.node) {
            shapes.clear();
        }
        if style.visibility != Visibility::Visible || self.svg_tag.is_none() {
            return;
        }
        if self.tree.element(b.node).is_none_or(|e| Some(e.tag) != self.svg_tag) {
            return;
        }
        let content = b.rect.inset(b.border).inset(b.padding);
        if content.w <= 0.0 || content.h <= 0.0 {
            return;
        }
        let Some(root) = self.svg_parsed(b.node, [content.w, content.h]) else {
            return;
        };
        let (view_box, fit) = (root.view_box, root.fit);
        let basis = view_box.map_or([content.w, content.h], |v| [v[2], v[3]]);
        let t = viewport_transform(content, view_box, fit);
        // The svg's own opacity is its box's layer.
        self.read_outside.set(false);
        self.svg_hit = Some((self.cmds.len(), None));
        self.svg_used = Used::default();
        self.svg_element(b.node, b.node, t, 1.0, basis, None, 0);
        self.svg_hit = None;
        if self.read_outside.get() {
            self.note_reader(b.node);
        }
    }

    /// Notes the paths shape `node` of the svg `root` drew from `from` on, for hit testing: as the use it's drawn
    /// through, if it is.
    fn note_svg_shapes(&mut self, root: NodeId, node: NodeId, from: usize) {
        let Some((start, through)) = self.svg_hit else {
            return;
        };
        let shapes = self.svg_shapes.entry(root).or_default();
        for (i, c) in self.cmds.iter().enumerate().skip(from) {
            if matches!(c, Cmd::Path { .. }) {
                shapes.push(((i - start) as u32, through.unwrap_or(node)));
            }
        }
    }

    /// Notes that the box of `node` draws what's in another svg, so a change there repaints it.
    pub(crate) fn note_reader(&mut self, node: NodeId) {
        if !self.readers.contains(&node) {
            self.readers.push(node);
        }
    }

    /// The parsed attributes of `node`, from the cache when they haven't changed.
    fn svg_parsed(&mut self, node: NodeId, basis: [f32; 2]) -> Option<Parsed> {
        let mut p = self.svg_read(node, basis)?;
        // One with `display: contents` only holds what's in it: it moves, places and clips nothing.
        if self.styles.unboxed(node) {
            (p.transform, p.at, p.placed, p.shift) = (None, [0.0; 2], [None; 2], [0.0; 2]);
            if p.role == Role::Viewport {
                p.role = Role::Group;
            }
        }
        Some(p)
    }

    fn svg_read(&mut self, node: NodeId, basis: [f32; 2]) -> Option<Parsed> {
        let (tree, atoms): (&Tree, &Atoms) = (self.tree, self.atoms);
        let e = tree.element(node)?;
        let mut h = Fnv::new();
        h.f32(basis[0]);
        h.f32(basis[1]);
        h.bytes(atoms.name(e.tag).as_bytes());
        for a in &e.attrs {
            h.bytes(atoms.name(a.name).as_bytes());
            h.u32(0xff);
            h.bytes(a.value.as_bytes());
            h.u32(0xfe);
        }
        let geo = self.svg_geometry(node, atoms.name(e.tag), basis);
        if geo != Geo::default() {
            let radii = geo.radii.map(|r| r.unwrap_or(-1.0));
            for v in [
                geo.center[0],
                geo.center[1],
                geo.r,
                radii[0],
                radii[1],
                geo.at[0],
                geo.at[1],
                geo.size[0].unwrap_or(-1.0),
                geo.size[1].unwrap_or(-1.0),
            ] {
                h.f32(v);
            }
        }
        let now = self.svg_gen;
        if let Some(p) = self.svg.get_mut(&node)
            && p.hash == h.0
        {
            p.seen = now;
            return Some(p.clone());
        }
        let attrs: Vec<(&str, &str)> = e.attrs.iter().map(|a| (atoms.name(a.name), a.value.as_str())).collect();
        let mut p = parse(atoms.name(e.tag), &attrs, h.0, basis, geo);
        p.seen = now;
        self.svg.insert(node, p.clone());
        Some(p)
    }

    /// The geometry properties of `node` (a `tag`), at the media's time where an animation or a transition runs
    /// them. Percentages are of `basis`, the viewport, or its diagonal over the square root of 2 for `r`.
    fn svg_geometry(&self, node: NodeId, tag: &str, basis: [f32; 2]) -> Geo {
        if !matches!(tag, "rect" | "circle" | "ellipse" | "svg") {
            return Geo::default();
        }
        let Some(style) = self.styles.get(node) else {
            return Geo::default();
        };
        let tracked = self.has_tracks(node);
        let sized = matches!(tag, "rect" | "svg");
        let given = |s: Size| sized && matches!(s, Size::Length(_));
        if style.svg_geometry.is_none() && !given(style.width) && !given(style.height) && !tracked {
            return Geo::default();
        }
        let ctx = self.ctx(style);
        let geometry = style.geometry();
        let diagonal = basis[0].hypot(basis[1]) / std::f32::consts::SQRT_2;
        let value = |g: Geometry, basis: f32| -> Option<f32> {
            if tracked
                && let Some(k) = self.track(node, Animatable::of_geometry(g))
                && let AnimatedValue::SvgLength(v) = self.media.tracks[k].at(self.media.time)
            {
                return v.resolve(basis, &ctx);
            }
            geometry.get(g).map(|l| l.resolve(basis, &ctx))
        };
        let zero = |g: Geometry, basis: f32| value(g, basis).unwrap_or(0.0);
        let side = |which: Animatable, still: Size, basis: f32| -> Option<f32> {
            if !sized {
                return None;
            }
            let v = match self
                .track(node, which)
                .map(|k| self.media.tracks[k].at(self.media.time))
            {
                Some(AnimatedValue::Layout(v)) => v.resolve(basis, &ctx),
                _ => match still {
                    Size::Length(l) => Some(l.resolve(basis, &ctx)),
                    _ => None,
                },
            };
            v.map(|v| v.max(0.0))
        };
        Geo {
            center: [zero(Geometry::Cx, basis[0]), zero(Geometry::Cy, basis[1])],
            r: zero(Geometry::R, diagonal).max(0.0),
            radii: [
                value(Geometry::Rx, basis[0]).map(|v| v.max(0.0)),
                value(Geometry::Ry, basis[1]).map(|v| v.max(0.0)),
            ],
            at: [zero(Geometry::X, basis[0]), zero(Geometry::Y, basis[1])],
            size: [
                side(Animatable::Width, style.width, basis[0]),
                side(Animatable::Height, style.height, basis[1]),
            ],
        }
    }

    /// The element `id` names: in the svg `root` first, then anywhere in the page.
    fn svg_by_id(&self, root: NodeId, id: &str) -> Option<NodeId> {
        let atom = self.atoms.get(id)?;
        let tree = self.tree;
        let is = |n: &NodeId| tree.element(*n).is_some_and(|e| e.id == Some(atom));
        tree.descendants(root).find(is).or_else(|| {
            self.read_outside.set(true);
            tree.descendants(tree.root()).find(is)
        })
    }

    /// What a shape's `fill` or `stroke` paints with: `None` for nothing. `alpha` multiplies every color (the
    /// fill or stroke opacity, and the groups'); `bbox` is the shape's bounds and `t` its transform to the page.
    #[allow(clippy::too_many_arguments)]
    fn svg_brush(
        &mut self,
        paint: &SvgFill,
        current: Color,
        alpha: f32,
        root: NodeId,
        bbox: Option<[f32; 4]>,
        t: &Transform,
        basis: [f32; 2],
    ) -> Option<Brush> {
        let solid = |v: ColorValue| {
            let mut c = v.resolve(current);
            c.a *= alpha;
            (!c.is_transparent()).then_some(Brush::Solid(c))
        };
        match paint {
            SvgFill::None => None,
            SvgFill::Color(v) => solid(*v),
            SvgFill::Url { id, fallback } => match self.svg_gradient(id, alpha, root, bbox, t, basis) {
                Some(found) => found,
                // No such gradient: the fallback, or nothing.
                None => fallback.and_then(solid),
            },
        }
    }

    /// The gradient `id` names, through its `href` chain: `None` when there's no such gradient, `Some(None)` when
    /// it paints nothing.
    #[allow(clippy::too_many_arguments)]
    fn svg_gradient(
        &mut self,
        id: &str,
        alpha: f32,
        root: NodeId,
        bbox: Option<[f32; 4]>,
        t: &Transform,
        basis: [f32; 2],
    ) -> Option<Option<Brush>> {
        let first = self.svg_by_id(root, id)?;
        let Server::Gradient(def) = self.svg_parsed(first, basis)?.server? else {
            return None;
        };
        let radial = def.radial;
        let (mut user_space, mut transform, mut spread) = (def.user_space, def.transform, def.spread);
        let mut coords = def.coords;
        let mut stops_from = None;
        let mut node = first;
        let mut href = def.href;
        for i in 0..MAX_HREFS {
            if stops_from.is_none() && self.svg_has_stops(node) {
                stops_from = Some(node);
            }
            let Some(next) = href.take().and_then(|h| self.svg_by_id(root, &h)) else {
                break;
            };
            if i + 1 == MAX_HREFS {
                break;
            }
            let Some(Server::Gradient(d)) = self.svg_parsed(next, basis).and_then(|p| p.server) else {
                break;
            };
            user_space = user_space.or(d.user_space);
            transform = transform.or(d.transform);
            spread = spread.or(d.spread);
            // Coordinates carry over from a gradient of the same kind only.
            if d.radial == radial {
                for (c, o) in coords.iter_mut().zip(d.coords) {
                    *c = c.or(o);
                }
            }
            node = next;
            href = d.href;
        }
        let Some(stops): Option<Arc<[Stop]>> = stops_from.map(|n| self.svg_stops(n, alpha, basis).into()) else {
            return Some(None);
        };
        let last = |stops: &[Stop]| {
            let c = stops.last().expect("stops").color;
            (!c.is_transparent()).then_some(Brush::Solid(c))
        };
        match stops.len() {
            0 => return Some(None),
            1 => return Some(last(&stops)),
            _ => {}
        }
        let user_space = user_space.unwrap_or(false);
        // From the gradient's coordinates to the shape's user units.
        let units = if user_space {
            IDENTITY
        } else {
            match bbox {
                Some([x0, y0, x1, y1]) if x1 > x0 && y1 > y0 => [x1 - x0, 0.0, 0.0, y1 - y0, x0, y0],
                // Fractions of nothing: the shape isn't painted.
                _ => return Some(None),
            }
        };
        let diag = basis[0].hypot(basis[1]) / std::f32::consts::SQRT_2;
        let at = |i: usize, default: f32, of: f32| match coords[i] {
            None => default,
            Some((v, true)) if user_space => v * of,
            Some((v, _)) => v,
        };
        let page = vector::concat(&vector::concat(t, &units), &transform.unwrap_or(IDENTITY));
        if stops.iter().all(|s| s.color.is_transparent()) {
            return Some(None);
        }
        let spread = spread.unwrap_or(Spread::Pad);
        let gradient = if radial {
            let (cx, cy) = (at(0, 0.5, basis[0]), at(1, 0.5, basis[1]));
            let r = at(2, 0.5, diag);
            let (fx, fy) = (at(3, cx, basis[0]), at(4, cy, basis[1]));
            if r < 0.0 {
                return Some(None);
            }
            PathGradient::radial([cx, cy], r, [fx, fy], &page, spread, Arc::clone(&stops))
        } else {
            let (x1, y1) = (at(0, 0.0, basis[0]), at(1, 0.0, basis[1]));
            let (x2, y2) = (at(2, 1.0, basis[0]), at(3, 0.0, basis[1]));
            PathGradient::linear([x1, y1], [x2, y2], &page, spread, Arc::clone(&stops))
        };
        // A gradient with no length or radius paints its last stop.
        Some(gradient.map(|g| Brush::gradient(g, t)).or_else(|| last(&stops)))
    }

    /// Whether a gradient element has `stop` children.
    fn svg_has_stops(&self, node: NodeId) -> bool {
        let (tree, atoms) = (self.tree, self.atoms);
        let Some(stop) = atoms.get("stop") else { return false };
        tree.children(node)
            .any(|c| tree.element(c).is_some_and(|e| e.tag == stop))
    }

    /// A gradient element's stops, their offsets in order and their colors times `alpha`.
    fn svg_stops(&mut self, node: NodeId, alpha: f32, basis: [f32; 2]) -> Vec<Stop> {
        let (tree, atoms) = (self.tree, self.atoms);
        let Some(stop) = atoms.get("stop") else {
            return Vec::new();
        };
        let mut out: Vec<Stop> = Vec::new();
        for c in tree.children(node) {
            if !tree.element(c).is_some_and(|e| e.tag == stop) {
                continue;
            }
            let offset = self.svg_parsed(c, basis).and_then(|p| p.offset).unwrap_or(0.0);
            // Each offset is at least the one before.
            let offset = out.last().map_or(offset, |l| offset.max(l.offset));
            // `currentColor` is the stop's own color.
            let mut color = self.styles.get(c).map_or(Color::BLACK, |s| {
                let mut c = s.svg.stop_color.resolve(s.color);
                c.a *= s.svg.stop_opacity;
                c
            });
            color.a *= alpha;
            out.push(Stop { offset, color });
        }
        out
    }

    /// Draws `node` and what's in it, in the svg `root`. `opacity` is the product of the opacities above it that
    /// didn't make a layer, applied to each shape's colors; `via` is the `use` it's drawn through, and `depth` how
    /// many uses deep it is.
    #[allow(clippy::too_many_arguments)]
    fn svg_element(
        &mut self,
        root: NodeId,
        node: NodeId,
        outer: Transform,
        opacity: f32,
        basis: [f32; 2],
        via: Option<&Through>,
        depth: u32,
    ) {
        let styles = self.styles;
        let Some(style) = styles.get(node) else { return };
        if style.display == Display::None {
            return;
        }
        if depth > 0 {
            if self.svg_used.elements >= MOST_USED {
                // Distinguish drawing exactly the last element from having to cut off a tile.
                self.svg_used.elements = MOST_USED + 1;
                return;
            }
            self.svg_used.elements += 1;
        }
        let Some(p) = self.svg_parsed(node, basis) else { return };
        let is_root = node == root;
        // Nor does one with `display: contents` have any of these.
        let bare = is_root || style.display == Display::Contents;
        // CSS's transform takes the place of the attribute's; the root's is its box's.
        let css = if bare {
            None
        } else {
            self.svg_transform(root, node, style, &p, basis, depth)
        };
        let t = match css.as_ref().or(p.transform.as_ref()) {
            Some(m) => vector::concat(&outer, m),
            None => outer,
        };
        let target = p.href.as_deref().and_then(|id| self.svg_by_id(root, id));
        // Its clip path and its mask, around everything it draws, in its user space.
        let clipped = !bare && self.svg_clip_path(root, node, style, &p, &t, basis, via, depth);
        let masked = !bare && self.may_mask(node, style) && {
            let b = self.svg_bounds(root, node, &p, basis, None, depth, true);
            let bbox = b.as_ref().map(|b| b.fill);
            let [stroke, fill] = b.map_or([Rect::default(); 2], |b| [rect_of(b.stroke), rect_of(b.fill)]);
            let space = MaskSpace {
                boxes: [stroke, fill, fill, Rect::new(0.0, 0.0, basis[0], basis[1])].map(|r| RRect::new(r, [0.0; 4])),
                shaped: None,
                root,
                user: t,
                bbox,
                basis,
                depth,
                svg: true,
            };
            self.open_mask(node, style, &space)
        };
        // Opacity on what draws more than one shape is a layer; on a shape, it's in its colors.
        let own = if bare { 1.0 } else { self.svg_opacity(node, style) };
        let many = match p.role {
            Role::Group | Role::Viewport => {
                let tree = self.tree;
                tree.children(node)
                    .filter(|&c| tree.element(c).is_some())
                    .take(2)
                    .count()
                    > 1
            }
            Role::Use => target.is_some_and(|t| self.svg_parsed(t, basis).is_some_and(|tp| tp.role != Role::Shape)),
            _ => false,
        };
        // A group fades what it draws, or with `isolation: isolate` is a layer faded whole (as a box is). One
        // with a blend mode, group or not, is a layer mixed with what's under it.
        let may_layer = self.may_layer(node);
        let blend = if bare && !is_root || !may_layer {
            BlendMode::Normal
        } else {
            style.mix_blend_mode
        };
        let layer = match blend {
            BlendMode::Normal => (own < 1.0 && many).then_some(may_layer && style.isolation == Isolation::Isolate),
            _ => Some(true),
        };
        match layer {
            Some(true) => self.cmds.push(Cmd::PushLayer { opacity: own, blend }),
            Some(false) => self.cmds.push(Cmd::PushOpacity { opacity: own }),
            None => {}
        }
        let inner = if layer.is_some() { opacity } else { opacity * own };
        match p.role {
            Role::Other | Role::ClipPath | Role::Mask | Role::Symbol | Role::Marker => {}
            Role::Text => self.svg_text(root, node, &t, inner, basis, via, depth),
            Role::Group => self.svg_children(root, node, t, inner, basis, via, depth),
            Role::Viewport if is_root => self.svg_children(root, node, t, inner, basis, via, depth),
            Role::Viewport => {
                let size = [p.size[0].unwrap_or(basis[0]), p.size[1].unwrap_or(basis[1])];
                let rect = Rect::new(p.at[0], p.at[1], size[0], size[1]);
                self.svg_viewport(root, node, &t, rect, (p.view_box, p.fit), inner, via, depth);
            }
            Role::Use => {
                let Some(target) = target.filter(|_| depth < MAX_USES) else {
                    return self.svg_close(layer, masked, clipped);
                };
                let t = vector::concat(&t, &[1.0, 0.0, 0.0, 1.0, p.at[0], p.at[1]]);
                // What it draws is hit as the outermost use.
                let hit = self.svg_hit;
                if let Some((start, None)) = hit {
                    self.svg_hit = Some((start, Some(node)));
                }
                // What the used element inherits comes from the use, where it doesn't set it itself.
                let (color, svg) = paint_through(style, via);
                let outside = self.tree.node(target).parent().and_then(|q| styles.get(q));
                let through = Through {
                    outside_color: outside.map_or(Color::BLACK, |s| s.color),
                    outside: outside.map_or_else(|| ComputedStyle::initial().svg, |s| s.svg.clone()),
                    color,
                    svg: svg.into_owned(),
                };
                match self.svg_parsed(target, basis).map(|tp| (tp.role, tp.view_box, tp.fit)) {
                    Some((Role::Symbol, view_box, fit)) => {
                        // A symbol draws in a viewport the use's size.
                        let size = [p.size[0].unwrap_or(basis[0]), p.size[1].unwrap_or(basis[1])];
                        let rect = Rect::new(0.0, 0.0, size[0], size[1]);
                        self.svg_viewport(
                            root,
                            target,
                            &t,
                            rect,
                            (view_box, fit),
                            inner,
                            Some(&through),
                            depth + 1,
                        );
                    }
                    Some(_) => self.svg_element(root, target, t, inner, basis, Some(&through), depth + 1),
                    None => {}
                }
                self.svg_hit = hit;
            }
            Role::Shape => {
                let (color, svg) = paint_through(style, via);
                let dashing = Dashing {
                    offset: self.track(node, Animatable::StrokeDashoffset).and_then(|k| {
                        match self.media.tracks[k].at(self.media.time) {
                            AnimatedValue::SvgLength(v) => Some(v),
                            _ => None,
                        }
                    }),
                    path_length: p.path_length,
                };
                let from = self.cmds.len();
                let path = p.path.clone();
                self.svg_shape(
                    root, style, p.path, p.bbox, color, &svg, &t, inner, basis, dashing, depth,
                );
                if let Some(path) = path.filter(|_| p.markable && style.visibility == Visibility::Visible) {
                    self.svg_markers(root, from, &svg, style, &path, &t, inner, basis, depth);
                }
                self.note_svg_shapes(root, node, from);
            }
        }
        self.svg_close(layer, masked, clipped);
    }

    /// The transform of svg element `node`, a running animation's or transition's at the media's time,
    /// its style's or its attribute's, about the computed `transform-origin`. Percentages are of its
    /// `transform-box`: the viewport (`basis`) for `view-box`, else its bounding box (`fill-box`, and
    /// `content-box`), or that with its stroke (`stroke-box`, and `border-box`).
    fn svg_transform(
        &mut self,
        root: NodeId,
        node: NodeId,
        style: &ComputedStyle,
        p: &Parsed,
        basis: [f32; 2],
        depth: u32,
    ) -> Option<Transform> {
        let bounds = match self.svg_transform_needs(node, style, p)? {
            Needs::Nothing => None,
            needs => self.svg_bounds(root, node, p, basis, None, depth, needs == Needs::Stroke),
        };
        self.svg_transform_in(node, style, p, basis, bounds)
    }

    /// Keep the attribute's matrix as-is for the usual pivot at the origin of user space.
    fn svg_transform_needs(&self, node: NodeId, style: &ComputedStyle, p: &Parsed) -> Option<Needs> {
        let pivot = p.transform.is_some()
            && (style.transform_origin != (Length::ZERO, Length::ZERO)
                || style.transform_box() != TransformBox::ViewBox);
        let moves = pivot || style.has_transform() || self.track(node, Animatable::Transform).is_some();
        if !moves || style.display == Display::Contents {
            return None;
        }
        Some(match style.transform_box() {
            TransformBox::ViewBox => Needs::Nothing,
            TransformBox::StrokeBox | TransformBox::BorderBox => Needs::Stroke,
            TransformBox::FillBox | TransformBox::ContentBox => Needs::Fill,
        })
    }

    /// Resolve the same pivot for shapes, clip paths and their groups' bounds.
    fn svg_transform_in(
        &self,
        node: NodeId,
        style: &ComputedStyle,
        p: &Parsed,
        basis: [f32; 2],
        bounds: Option<Bounds>,
    ) -> Option<Transform> {
        let ctx = self.ctx(style);
        let bounds = bounds.unwrap_or_default();
        let reference = match style.transform_box() {
            TransformBox::ViewBox => Rect::new(0.0, 0.0, basis[0], basis[1]),
            TransformBox::StrokeBox | TransformBox::BorderBox => rect_of(bounds.stroke),
            TransformBox::FillBox | TransformBox::ContentBox => rect_of(bounds.fill),
        };
        let matrix = if let Some(k) = self.track(node, Animatable::Transform) {
            let AnimatedValue::Transform(v) = self.media.tracks[k].at(self.media.time) else {
                return None;
            };
            v.matrix()
        } else if style.has_transform() {
            return crate::paint::box_transform(style, reference, &ctx, None);
        } else {
            p.transform?
        };
        let (ox, oy) = style.transform_origin;
        let (x, y) = (
            reference.x + ox.resolve(reference.w, &ctx),
            reference.y + oy.resolve(reference.h, &ctx),
        );
        let m = vector::concat(
            &vector::concat(&[1.0, 0.0, 0.0, 1.0, x, y], &matrix),
            &[1.0, 0.0, 0.0, 1.0, -x, -y],
        );
        m.iter().all(|v| v.is_finite()).then_some(m)
    }

    /// Svg element `node`'s opacity: a running animation's or transition's at the media's time, or its style's.
    fn svg_opacity(&self, node: NodeId, style: &ComputedStyle) -> f32 {
        match self
            .track(node, Animatable::Opacity)
            .map(|k| self.media.tracks[k].at(self.media.time))
        {
            Some(AnimatedValue::Opacity(o)) => o,
            _ => style.opacity,
        }
    }

    /// Closes the fade or layer (`Some(true)` for a layer), the mask and the clip [`Builder::svg_element`] opened.
    fn svg_close(&mut self, layer: Option<bool>, masked: bool, clipped: bool) {
        match layer {
            Some(true) => self.cmds.push(Cmd::PopLayer),
            Some(false) => self.cmds.push(Cmd::PopOpacity),
            None => {}
        }
        if masked {
            self.cmds.push(Cmd::PopMask);
            self.cmds.push(Cmd::PopClip);
        }
        if clipped {
            self.cmds.push(Cmd::PopClip);
        }
    }

    /// Draws the element children of `node`.
    #[allow(clippy::too_many_arguments)]
    fn svg_children(
        &mut self,
        root: NodeId,
        node: NodeId,
        t: Transform,
        opacity: f32,
        basis: [f32; 2],
        via: Option<&Through>,
        depth: u32,
    ) {
        let tree = self.tree;
        for child in tree.children(node) {
            if self.svg_used.elements > MOST_USED && depth > 0 {
                break;
            }
            if tree.element(child).is_some() {
                self.svg_element(root, child, t, opacity, basis, via, depth);
            }
        }
    }

    /// Draws the children of `node` (a nested svg or a used symbol) in a viewport: `rect` in user units, which
    /// its viewBox and its fit map onto, and which clips them, as `overflow: hidden` does.
    #[allow(clippy::too_many_arguments)]
    fn svg_viewport(
        &mut self,
        root: NodeId,
        node: NodeId,
        t: &Transform,
        rect: Rect,
        (view_box, fit): ViewFit,
        opacity: f32,
        via: Option<&Through>,
        depth: u32,
    ) {
        if rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        self.cmds.push(Cmd::PushClipPath(ClipPath {
            parts: Arc::from([ClipPart::exact(
                ExactShape::Rounded(RRect::new(rect, [0.0; 4])),
                FillRule::NonZero,
            )]),
            transform: *t,
        }));
        let inner = vector::concat(t, &viewport_transform(rect, view_box, fit));
        let basis = view_box.map_or([rect.w, rect.h], |v| [v[2], v[3]]);
        self.svg_children(root, node, inner, opacity, basis, via, depth);
        self.cmds.push(Cmd::PopClip);
    }

    /// Opens the clip an svg element's `clip-path` makes, if it has one that clips: `t` is its user space, and a
    /// basic shape is in its bounds with its stroke, unless it names another box.
    #[allow(clippy::too_many_arguments)]
    fn svg_clip_path(
        &mut self,
        root: NodeId,
        node: NodeId,
        style: &ComputedStyle,
        p: &Parsed,
        t: &Transform,
        basis: [f32; 2],
        via: Option<&Through>,
        depth: u32,
    ) -> bool {
        if matches!(style.clip_path.path(), ClipPathValue::None) && self.track(node, Animatable::ClipPath).is_none() {
            return false;
        }
        // The bounds, for what needs them: nothing in the viewport's box does, and only the stroke's box has strokes.
        let needs = match style.clip_path.path() {
            _ if self.track(node, Animatable::ClipPath).is_some() => Needs::Stroke,
            ClipPathValue::Shape(_, b) | ClipPathValue::Box(b) => match b.of_svg() {
                GeometryBox::View => Needs::Nothing,
                GeometryBox::Fill => Needs::Fill,
                _ => Needs::Stroke,
            },
            _ => Needs::Nothing,
        };
        let bounds = match needs {
            Needs::Nothing => None,
            needs => self.svg_bounds(root, node, p, basis, via, depth, needs == Needs::Stroke),
        };
        let reference = |b: GeometryBox| match b.of_svg() {
            GeometryBox::View => Some(Rect::new(0.0, 0.0, basis[0], basis[1])),
            GeometryBox::Fill => bounds.map(|b| rect_of(b.fill)),
            _ => bounds.map(|b| rect_of(b.stroke)),
        };
        let size = |b| reference(b).map_or([0.0; 2], |r| [r.w, r.h]);
        let clip = match &*self.clip_path_now(node, style, size).0 {
            // `clip` is for CSS boxes.
            ClipPathValue::None | ClipPathValue::Clipped(_) => return false,
            ClipPathValue::Url(id) => {
                let bbox = self.svg_bbox(root, node, p, basis, depth);
                match self.svg_clip(root, id, *t, bbox, basis) {
                    Some(c) => c,
                    None => return false,
                }
            }
            ClipPathValue::Shape(shape, b) => {
                let Some(r) = reference(*b) else { return false };
                ClipPath {
                    parts: Arc::from([shape_part(shape, r, &self.ctx(style))]),
                    transform: *t,
                }
            }
            ClipPathValue::Box(b) => {
                let Some(r) = reference(*b) else { return false };
                let shape = ExactShape::Rounded(RRect::new(r, [0.0; 4]));
                ClipPath {
                    parts: Arc::from([ClipPart::exact(shape, FillRule::NonZero)]),
                    transform: *t,
                }
            }
        };
        self.cmds.push(Cmd::PushClipPath(clip));
        true
    }

    /// Where the `mask` element `id` masks, in the coordinates of `space`'s boxes; `None` where there's no such mask.
    pub(crate) fn svg_mask_region(&mut self, space: &MaskSpace, id: &str) -> Option<Rect> {
        let node = self.svg_by_id(space.root, id)?;
        let def = self.svg_parsed(node, space.basis)?.mask?;
        let bbox = space.bbox.filter(|b| b[2] > b[0] && b[3] > b[1]);
        let [x, y, w, h] = mask_region(&def, bbox, space.basis)?;
        // A box's own are where it's drawn.
        let (dx, dy) = if space.svg {
            (0.0, 0.0)
        } else {
            (space.user[4], space.user[5])
        };
        (w > 0.0 && h > 0.0).then(|| Rect::new(x + dx, y + dy, w, h))
    }

    /// Opens the mask the `mask` element `id` makes for an element whose user space goes to the page through `user`
    /// and whose bounds in it are `bbox`: a clip to the mask's region, then [`Cmd::PushMask`], what the mask draws
    /// and [`Cmd::MaskContent`]. False when there's no such mask, which masks nothing; one whose region is empty
    /// shows nothing.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn svg_mask(
        &mut self,
        root: NodeId,
        id: &str,
        user: Transform,
        bbox: Option<[f32; 4]>,
        basis: [f32; 2],
        luminance: Option<bool>,
        depth: u32,
    ) -> bool {
        if depth >= MAX_USES {
            return false;
        }
        let Some(node) = self.svg_by_id(root, id) else {
            return false;
        };
        let Some(def) = self.svg_parsed(node, basis).and_then(|p| p.mask) else {
            return false;
        };
        let bbox = bbox.filter(|b| b[2] > b[0] && b[3] > b[1]);
        let region = mask_region(&def, bbox, basis);
        // An empty region (or bounds it needs and doesn't have) still opens the mask, which then shows nothing,
        // so the commands keep their shape when it changes.
        let [x, y, w, h] = region.filter(|r| r[2] > 0.0 && r[3] > 0.0).unwrap_or([0.0; 4]);
        self.cmds.push(Cmd::PushClipPath(ClipPath {
            parts: Arc::from([ClipPart::exact(
                ExactShape::Rounded(RRect::new(Rect::new(x, y, w, h), [0.0; 4])),
                FillRule::NonZero,
            )]),
            transform: user,
        }));
        // `mask-mode` on what it masks, or else its own `mask-type`.
        let luminance =
            luminance.unwrap_or_else(|| self.styles.get(node).is_none_or(|s| s.mask_type == MaskType::Luminance));
        self.cmds.push(Cmd::PushMask {
            luminance,
            inverted: false,
        });
        let content = match (def.content_bbox, bbox) {
            (false, _) => Some(user),
            (true, Some([x0, y0, x1, y1])) => Some(vector::concat(&user, &[x1 - x0, 0.0, 0.0, y1 - y0, x0, y0])),
            (true, None) => None,
        };
        if let Some(content) = content.filter(|_| w > 0.0 && h > 0.0) {
            // A mask's shapes aren't hit.
            let hit = self.svg_hit.take();
            self.svg_children(root, node, content, 1.0, basis, None, depth + 1);
            self.svg_hit = hit;
        }
        self.cmds.push(Cmd::MaskContent);
        true
    }

    /// The clip the `clipPath` `id` makes for an element whose user space goes to the page through `user` and
    /// whose bounds in it are `bbox`: what its visible shapes (and the shapes its uses draw) cover, each by its
    /// `clip-rule`. `None` when there's no such clip path, which clips nothing; one without shapes clips everything.
    pub(crate) fn svg_clip(
        &mut self,
        root: NodeId,
        id: &str,
        user: Transform,
        bbox: Option<[f32; 4]>,
        basis: [f32; 2],
    ) -> Option<ClipPath> {
        let node = self.svg_by_id(root, id)?;
        let p = self.svg_parsed(node, basis)?;
        if p.role != Role::ClipPath {
            return None;
        }
        let mut base = user;
        if p.bbox_units {
            let [x0, y0, x1, y1] = bbox?;
            base = vector::concat(&base, &[x1 - x0, 0.0, 0.0, y1 - y0, x0, y0]);
        }
        let (tree, styles) = (self.tree, self.styles);
        // CSS's transform takes the place of the attribute's, as on what draws.
        let own = styles
            .get(node)
            .and_then(|s| self.svg_transform(root, node, s, &p, basis, 0));
        if let Some(m) = own.or(p.transform) {
            base = vector::concat(&base, &m);
        }
        let mut parts = Vec::new();
        for child in tree.children(node) {
            let Some(style) = styles.get(child) else { continue };
            if style.display == Display::None || style.visibility != Visibility::Visible {
                continue;
            }
            let Some(cp) = self.svg_parsed(child, basis) else {
                continue;
            };
            let own = self
                .svg_transform(root, child, style, &cp, basis, 0)
                .or(cp.transform)
                .unwrap_or(IDENTITY);
            // A use draws a shape in the clip, moved.
            let (shape, m) = match cp.role {
                Role::Shape => (cp, own),
                Role::Use => {
                    let Some(target) = cp.href.as_deref().and_then(|h| self.svg_by_id(root, h)) else {
                        continue;
                    };
                    let Some(tp) = self.svg_parsed(target, basis).filter(|tp| tp.role == Role::Shape) else {
                        continue;
                    };
                    let m = vector::concat(&own, &[1.0, 0.0, 0.0, 1.0, cp.at[0], cp.at[1]]);
                    let theirs = styles
                        .get(target)
                        .and_then(|s| self.svg_transform(root, target, s, &tp, basis, 1));
                    let m = vector::concat(&m, &theirs.or(tp.transform).unwrap_or(IDENTITY));
                    (tp, m)
                }
                _ => continue,
            };
            let Some(path) = shape.path.filter(|p| !p.is_empty()) else {
                continue;
            };
            let rule = fill_rule(style.svg.clip_rule);
            if m == IDENTITY
                && let Some(exact) = shape.exact.clone()
            {
                // A rectangle, circle or ellipse, covered exactly rather than from a mask.
                parts.push(ClipPart::exact(exact, rule));
                continue;
            }
            let path = if m == IDENTITY {
                path
            } else {
                Arc::new(path.transformed(&m))
            };
            parts.push(ClipPart::new(path, rule));
        }
        Some(ClipPath {
            parts: parts.into(),
            transform: base,
        })
    }

    /// Fills and strokes a shape's `path` (whose bounds are `bbox`) through `t`, with `color` and `svg` its
    /// inherited color and paint.
    #[allow(clippy::too_many_arguments)]
    fn svg_shape(
        &mut self,
        root: NodeId,
        style: &ComputedStyle,
        path: Option<Arc<Path>>,
        bbox: Option<[f32; 4]>,
        color: Color,
        svg: &SvgPaint,
        t: &Transform,
        opacity: f32,
        basis: [f32; 2],
        dashing: Dashing,
        depth: u32,
    ) {
        let t = *t;
        let Some(path) = path.filter(|p| !p.is_empty()) else {
            return;
        };
        if style.visibility != Visibility::Visible {
            return;
        }
        let current = color;
        // `paint-order` can draw the stroke first, under the fill: it's moved there once it's pushed.
        let fill_at = self.cmds.len();
        let rule = match svg.fill_rule {
            computed::FillRule::NonZero => FillRule::NonZero,
            computed::FillRule::EvenOdd => FillRule::EvenOdd,
        };
        let alpha = svg.fill_opacity * opacity;
        if !self.svg_pattern(root, &svg.fill, &path, rule, bbox, t, alpha, basis, depth)
            && let Some(brush) = self.svg_brush(&svg.fill, current, alpha, root, bbox, &t, basis)
        {
            self.cmds.push(Cmd::Path {
                path: path.clone(),
                transform: t,
                style: PathStyle::Fill(rule),
                brush,
            });
        }
        let ctx = self.ctx(style);
        // A percentage is of the viewport's diagonal over the square root of 2.
        let diagonal = basis[0].hypot(basis[1]) / std::f32::consts::SQRT_2;
        let user = |l: Length| l.resolve(diagonal, &ctx);
        let width = user(svg.stroke_width);
        let brush = if width > 0.0 {
            self.svg_brush(
                &svg.stroke,
                current,
                svg.stroke_opacity * opacity,
                root,
                bbox,
                &t,
                basis,
            )
        } else {
            None
        };
        if let Some(mut brush) = brush {
            // `vector-effect: non-scaling-stroke` strokes the path on the page, where its width, its dashes and
            // its gradient's place are as they were in user units.
            let (path, t) = if style.geometry().non_scaling_stroke && t != IDENTITY {
                let Some(back) = vector::invert(&t) else { return };
                if let Brush::Gradient(g) = &mut brush {
                    let g = Arc::make_mut(g);
                    g.to_unit = vector::concat(&g.to_unit, &back);
                }
                (Arc::new(path.transformed(&t)), IDENTITY)
            } else {
                (path, t)
            };
            let line = Stroke {
                dash: if svg.stroke_dasharray.is_empty() {
                    None
                } else {
                    // Dashes measured along a `pathLength` are stretched to the path's own.
                    let scale = dashing.path_length.map_or(1.0, |l| path_length(&path) / l);
                    let mut lengths = [0.0; 2 * vector::MAX_DASHES];
                    let n = svg.stroke_dasharray.len().min(lengths.len());
                    for (d, &l) in lengths.iter_mut().zip(svg.stroke_dasharray.iter()) {
                        *d = user(l) * scale;
                    }
                    let offset = match dashing.offset {
                        Some(v) => v.resolve(diagonal, &ctx).unwrap_or(0.0),
                        None => user(svg.stroke_dashoffset),
                    };
                    Dash::new(&lengths[..n], offset * scale).map(Arc::new)
                },
                ..undashed(svg, width)
            };
            let stroke = Cmd::Path {
                path,
                transform: t,
                style: PathStyle::Stroke(line),
                brush,
            };
            if svg.paint_order.stroke_first() {
                self.cmds.insert(fill_at, stroke);
            } else {
                self.cmds.push(stroke);
            }
        }
    }
}

#[cfg(test)]
mod tests;
