//! Layouts an app defines: `display: layout(<name>)` lays an element's children out with the [`CustomLayout`]
//! defined as `name` ([`Layouts::define`], or `Document::define_layout`), beside the block, flex and grid layouts
//! CSS has. The radial menu of a game, a dial's ticks, a hexagonal grid of tiles: each is a few lines that place
//! the items, and everything else (their content, their sizes, painting and input) stays Ruin's.
//!
//! Each child of the element is an item, as a flex container's are (a run of text between them is one too). The
//! layout measures the items it needs to ([`Items::measure`]), places each ([`Items::place`]) and says how big
//! its content is; an item it doesn't place sits at the content box's top left. Positioned children aren't
//! items: they're placed as CSS places them.
//!
//! A layout declares its inputs as an effect does ([`Param`]s), read from custom properties named for the layout
//! and the input. Those of the element ([`CustomLayout::params`]) are read from it: a layout defined as `radial`
//! with a `radius` reads `--radial-radius`. Those of each item ([`CustomLayout::item_params`]) are read from the
//! item, where a value set on the element is inherited, as custom properties are. A change of either lays the
//! element out again. An input that isn't set, or doesn't parse as its kind, takes its default.
//!
//! A layout keeps no state between calls, and may be called more than once a frame (to size the element, then
//! to place its items): the same items and room give the same answer.
//!
//! ```
//! use ruin::document::{Document, Viewport};
//! use ruin::layout::custom::{CustomLayout, Extent, Items, Room};
//! use ruin::fx::effect::Param;
//!
//! /// Items in a row, each `--steps-rise` pixels lower than the one before.
//! struct Steps;
//!
//! impl CustomLayout for Steps {
//!     fn params(&self) -> Vec<Param> {
//!         vec![Param::length("rise", 10.0)]
//!     }
//!
//!     fn layout(&self, items: &mut Items<'_>, _room: Room) -> Extent {
//!         let rise = items.inputs().number("rise");
//!         let (mut x, mut bottom) = (0.0f32, 0.0f32);
//!         for i in 0..items.len() {
//!             let size = items.measure(i, None);
//!             let y = rise * i as f32;
//!             items.place(i, x, y, None);
//!             x += size.width;
//!             bottom = bottom.max(y + size.height);
//!         }
//!         Extent { width: x, height: bottom }
//!     }
//! }
//!
//! let mut doc = Document::from_html(
//!     "page",
//!     r#"<div id="s" style="display: layout(steps); --steps-rise: 20px">
//!          <p style="width: 30px; height: 10px; margin: 0"></p>
//!          <p style="width: 30px; height: 10px; margin: 0"></p>
//!        </div>"#,
//! );
//! doc.define_layout("steps", Steps);
//! let frame = doc.frame(Viewport { width: 200.0, height: 100.0, auto_height: false });
//! let s = doc.element_by_id("s").unwrap();
//! let second = doc.tree().children(s).filter(|&c| doc.tree().element(c).is_some()).nth(1).unwrap();
//! let (row, b) = (frame.layout.box_of(s).unwrap().rect, frame.layout.box_of(second).unwrap().rect);
//! assert_eq!((b.x - row.x, b.y - row.y), (30.0, 20.0));
//! assert_eq!(row.h, 30.0);
//! ```

use std::fmt;
use std::sync::Arc;

use crate::fx::effect::{Inputs, Param, Value};
use crate::style::computed::ComputedStyle;
use crate::style::values::LengthCtx;

/// A layout an app defines, which `display: layout(<name>)` lays an element's children out with. Define it with
/// [`Layouts::define`] or `Document::define_layout`.
pub trait CustomLayout: Send + Sync + 'static {
    /// The element's inputs, in the order [`Items::inputs`] has them, each read from `--<name>-<param>` on it.
    /// Asked once, when it's defined.
    fn params(&self) -> Vec<Param> {
        Vec::new()
    }

    /// Each item's inputs, in the order [`Items::item`] has them, each read from `--<name>-<param>` on the item.
    /// Asked once, when it's defined.
    fn item_params(&self) -> Vec<Param> {
        Vec::new()
    }

    /// Measures the items it needs to, places each, and returns the size of the element's content box: what's
    /// known of it is in `room`. Positions are of each item's margin box, from the content box's top left, in
    /// pixels.
    fn layout(&self, items: &mut Items<'_>, room: Room) -> Extent;
}

/// A width and a height, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extent {
    pub width: f32,
    pub height: f32,
}

/// The room an element's content box has, as its layout is asked for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Its content box's width, when that's known (set, or given by the box holding it): the layout's own answer
    /// for it is then not used.
    pub width: Option<f32>,
    /// Its content box's height, when that's known.
    pub height: Option<f32>,
    /// The room there is across for a width that isn't known: what the box holding it leaves, or a content size.
    pub available_width: Space,
    /// The room there is down for a height that isn't known.
    pub available_height: Space,
}

/// The room there is along one axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Space {
    /// This many pixels.
    Definite(f32),
    /// As little as the content can take: the element is being measured for its narrowest.
    MinContent,
    /// As much as the content wants: the element is being measured for its widest.
    MaxContent,
}

impl Space {
    /// Its pixels, if it's definite.
    pub fn definite(self) -> Option<f32> {
        match self {
            Space::Definite(v) => Some(v),
            _ => None,
        }
    }
}

/// What a layout lays out: an element's items, in the document's order, and its inputs.
pub struct Items<'a> {
    pub(crate) probe: &'a mut dyn Probe,
    pub(crate) params: &'a [Param],
    pub(crate) values: &'a [Value],
    pub(crate) item_params: &'a [Param],
}

impl Items<'_> {
    /// How many items there are.
    pub fn len(&self) -> usize {
        self.probe.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The element's inputs ([`CustomLayout::params`]).
    pub fn inputs(&self) -> Inputs<'_> {
        Inputs::new(self.params, self.values)
    }

    /// Item `i`'s inputs ([`CustomLayout::item_params`]); a run of text has their defaults.
    ///
    /// # Panics
    ///
    /// When there's no item `i`.
    pub fn item(&self, i: usize) -> Inputs<'_> {
        Inputs::new(self.item_params, self.probe.values(i))
    }

    /// Item `i`'s margin box, laid out `width` wide (that of its margin box), or as wide as its content wants
    /// for `None`. Measuring an item again at the same width costs little.
    ///
    /// # Panics
    ///
    /// When there's no item `i`.
    pub fn measure(&mut self, i: usize, width: Option<f32>) -> Extent {
        self.probe
            .measure(i, width.filter(|w| w.is_finite()).map(|w| w.max(0.0)))
    }

    /// Places item `i`'s margin box at `x`, `y` from the content box's top left, laid out `width` wide as
    /// [`Items::measure`] has it. Placing an item again moves it.
    ///
    /// # Panics
    ///
    /// When there's no item `i`.
    pub fn place(&mut self, i: usize, x: f32, y: f32, width: Option<f32>) {
        let finite = |v: f32| if v.is_finite() { v } else { 0.0 };
        self.probe.place(
            i,
            finite(x),
            finite(y),
            width.filter(|w| w.is_finite()).map(|w| w.max(0.0)),
        );
    }
}

/// What [`Items`] asks of the layout running it.
pub(crate) trait Probe {
    fn len(&self) -> usize;
    fn values(&self, i: usize) -> &[Value];
    fn measure(&mut self, i: usize, width: Option<f32>) -> Extent;
    fn place(&mut self, i: usize, x: f32, y: f32, width: Option<f32>);
}

/// A defined layout: what it is, and what it reads.
#[derive(Clone)]
pub struct Defined {
    name: Arc<str>,
    pub(crate) layout: Arc<dyn CustomLayout>,
    pub(crate) params: Arc<[Param]>,
    pub(crate) item_params: Arc<[Param]>,
    /// Each param's custom property, `--{name}-{param}`, then each item param's.
    properties: Arc<[Box<str>]>,
}

impl Defined {
    fn new(name: &str, layout: Arc<dyn CustomLayout>) -> Defined {
        let params: Arc<[Param]> = layout.params().into();
        let item_params: Arc<[Param]> = layout.item_params().into();
        let properties = params
            .iter()
            .chain(item_params.iter())
            .map(|p| format!("--{name}-{}", p.name).into_boxed_str())
            .collect();
        Defined {
            name: name.into(),
            layout,
            params,
            item_params,
            properties,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn params(&self) -> &[Param] {
        &self.params
    }

    pub fn item_params(&self) -> &[Param] {
        &self.item_params
    }

    /// The element's inputs, from its custom properties.
    pub(crate) fn values(&self, style: &ComputedStyle, ctx: &LengthCtx) -> Arc<[Value]> {
        read(&self.params, &self.properties[..self.params.len()], style, ctx)
    }

    /// An item's inputs, from its custom properties.
    pub(crate) fn item_values(&self, style: &ComputedStyle, ctx: &LengthCtx) -> Arc<[Value]> {
        read(&self.item_params, &self.properties[self.params.len()..], style, ctx)
    }

    /// An item's inputs where it has no style of its own (a run of text): their defaults.
    pub(crate) fn item_defaults(&self) -> Arc<[Value]> {
        self.item_params.iter().map(|p| p.default).collect()
    }
}

/// Each param's value from its custom property on `style`, or its default.
fn read(params: &[Param], properties: &[Box<str>], style: &ComputedStyle, ctx: &LengthCtx) -> Arc<[Value]> {
    params
        .iter()
        .zip(properties)
        .map(|(p, property)| {
            style
                .custom_property(property)
                .and_then(|text| p.parse(text, ctx, style.color))
                .unwrap_or(p.default)
        })
        .collect()
}

/// The layouts a page can name, by name. Cloning shares them.
#[derive(Clone, Default)]
pub struct Layouts {
    list: Arc<Vec<Defined>>,
}

impl Layouts {
    pub fn new() -> Layouts {
        Layouts::default()
    }

    /// Defines `layout` as `name`, which `display: layout(name)` lays out with and its inputs' custom properties
    /// start with; it replaces one defined as `name` before.
    pub fn define(&mut self, name: &str, layout: impl CustomLayout) {
        self.define_shared(name, Arc::new(layout));
    }

    /// [`Layouts::define`] with a layout that's shared.
    pub fn define_shared(&mut self, name: &str, layout: Arc<dyn CustomLayout>) {
        let d = Defined::new(name, layout);
        let list = Arc::make_mut(&mut self.list);
        match list.iter_mut().find(|e| *e.name == *name) {
            Some(e) => *e = d,
            None => list.push(d),
        }
    }

    /// Takes away the layout defined as `name`; returns whether there was one.
    pub fn remove(&mut self, name: &str) -> bool {
        let Some(i) = self.list.iter().position(|e| &*e.name == name) else {
            return false;
        };
        Arc::make_mut(&mut self.list).remove(i);
        true
    }

    /// The layout defined as `name`.
    pub fn get(&self, name: &str) -> Option<&Defined> {
        self.list.iter().find(|e| &*e.name == name)
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// The names defined, in the order they were first defined.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.list.iter().map(|d| d.name())
    }

    /// Whether two sets are the same one, shared: nothing defined in either since one was cloned.
    pub fn same(a: &Layouts, b: &Layouts) -> bool {
        Arc::ptr_eq(&a.list, &b.list)
    }
}

impl fmt::Debug for Layouts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.list.iter().map(|e| &e.name)).finish()
    }
}

impl crate::layout::Built {
    /// Sets what element `node`'s box (styled `style`, its lengths resolved with `ctx`) is to custom layouts, and
    /// notes it if it names a layout that isn't defined.
    pub(crate) fn set_custom(&mut self, node: crate::dom::NodeId, style: &ComputedStyle, ctx: &LengthCtx) {
        let c = custom_box(&self.layouts, &mut self.undefined_layouts, node, style, ctx);
        self.boxes.set_custom(node.index(), c);
    }
}

/// What element `node`'s box (styled `style`, its lengths resolved with `ctx`) is to `layouts`, noted in
/// `undefined` if it names a layout that isn't defined.
pub(crate) fn custom_box(
    layouts: &Layouts,
    undefined: &mut Vec<crate::dom::NodeId>,
    node: crate::dom::NodeId,
    style: &ComputedStyle,
    ctx: &LengthCtx,
) -> crate::layout::CustomBox {
    if style.display == crate::style::computed::Display::Layout
        && let Some(name) = style.layout_name()
        && layouts.get(name).is_none()
        && !undefined.contains(&node)
    {
        undefined.push(node);
    }
    crate::layout::CustomBox::of(layouts, style, ctx)
}

/// Lays items out evenly around a circle: the first at `--radial-start` degrees (0 is up, and angles go
/// clockwise), the rest `--radial-spread` degrees apart (0 shares a whole turn between them), each centered on
/// the circle `--radial-radius` pixels from the content box's center. Where the element's size isn't set, it's
/// as big as the circle and the items reaching past it. An item's `--radial-turn` (in degrees) moves it from its
/// place along the circle, for a menu that turns its selection to the top.
///
/// Define it as any layout is: `doc.define_layout("radial", Radial)`.
///
/// ```css
/// .wheel { display: layout(radial); --radial-radius: 120px; width: 320px; height: 320px }
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Radial;

impl CustomLayout for Radial {
    fn params(&self) -> Vec<Param> {
        vec![
            Param::length("radius", 80.0),
            Param::number("start", 0.0),
            Param::number("spread", 0.0),
        ]
    }

    fn item_params(&self) -> Vec<Param> {
        vec![Param::number("turn", 0.0)]
    }

    fn layout(&self, items: &mut Items<'_>, room: Room) -> Extent {
        let n = items.len();
        let inputs = items.inputs();
        let radius = inputs.number("radius").max(0.0);
        let start = inputs.number("start");
        let spread = match inputs.number("spread") {
            s if s == 0.0 && n > 0 => 360.0 / n as f32,
            s => s,
        };
        let sizes: Vec<Extent> = (0..n).map(|i| items.measure(i, None)).collect();
        // Each item's center, from the circle's center: up is 0 degrees, and they go clockwise.
        let centers: Vec<(f32, f32)> = (0..n)
            .map(|i| {
                let degrees = start + spread * i as f32 + items.item(i).number("turn");
                let a = degrees.to_radians();
                (radius * a.sin(), -radius * a.cos())
            })
            .collect();
        // How far each way from the center the circle and the items reach.
        let reach = |axis: fn(&Extent) -> f32, at: fn(&(f32, f32)) -> f32| {
            sizes
                .iter()
                .zip(&centers)
                .map(|(s, c)| at(c).abs() + axis(s) / 2.0)
                .fold(radius, f32::max)
        };
        let half_w = reach(|s: &Extent| s.width, |c: &(f32, f32)| c.0);
        let half_h = reach(|s: &Extent| s.height, |c: &(f32, f32)| c.1);
        let width = room.width.unwrap_or(2.0 * half_w);
        let height = room.height.unwrap_or(2.0 * half_h);
        for (i, (s, c)) in sizes.iter().zip(&centers).enumerate() {
            items.place(
                i,
                width / 2.0 + c.0 - s.width / 2.0,
                height / 2.0 + c.1 - s.height / 2.0,
                None,
            );
        }
        Extent { width, height }
    }
}
