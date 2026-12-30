//! What a property grid builds by itself for a value: the field that edits its type, the rows of a struct's
//! fields, a list's items. `#[derive(Inspect)]` writes it for a struct or an enum.

use crate::components::DragSpec;

use crate::im::prop_list::Items;
use crate::im::props::Act;
use crate::im::{Prop, Response, Ui};

/// How a value's field is shown, beyond what its type says ([`Inspect::inspect_with`]).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct InspectOptions {
    /// The least and the most a number can be.
    pub range: Option<(f64, f64)>,
    /// How much a pixel's drag changes a number.
    pub speed: Option<f64>,
    /// How many digits a number shows after its point.
    pub decimals: Option<u8>,
    /// A number is a slider over its range.
    pub slider: bool,
    /// Three or four numbers are a color.
    pub color: bool,
    /// Text has several lines.
    pub multiline: bool,
}

impl InspectOptions {
    /// The least and the most a number can be.
    pub fn range(self, min: f64, max: f64) -> InspectOptions {
        InspectOptions {
            range: Some((min, max)),
            ..self
        }
    }

    /// How much a pixel's drag changes a number.
    pub fn speed(self, speed: f64) -> InspectOptions {
        InspectOptions {
            speed: Some(speed),
            ..self
        }
    }

    /// How many digits a number shows after its point.
    pub fn decimals(self, decimals: u8) -> InspectOptions {
        InspectOptions {
            decimals: Some(decimals),
            ..self
        }
    }

    /// A number as a slider over its range (0 to 1 without one).
    pub fn slider(self) -> InspectOptions {
        InspectOptions { slider: true, ..self }
    }

    /// A number's field: its type's, `base`, with what's set here.
    fn drag(&self, base: DragSpec) -> DragSpec {
        let (min, max) = self.range.unwrap_or((base.min, base.max));
        DragSpec {
            min,
            max,
            speed: self.speed.unwrap_or(base.speed),
            decimals: self.decimals.unwrap_or(base.decimals),
        }
    }

    /// `[f32; 3]` or `[f32; 4]` as a color.
    pub fn color(self) -> InspectOptions {
        InspectOptions { color: true, ..self }
    }

    /// Text of several lines.
    pub fn multiline(self) -> InspectOptions {
        InspectOptions {
            multiline: true,
            ..self
        }
    }
}

/// A type a property grid edits ([`Ui::inspect`]). Numbers, `bool`, `String`, `[f32; 2]` to `[f32; 4]`, `Option`
/// and `Vec` have it, and `#[derive(Inspect)]` gives it to a struct, whose fields are rows under its own, and to an
/// enum without fields, a pick from its variants.
///
/// ```
/// use ruin::im::{Context, Inspect};
///
/// #[derive(Inspect, Clone, Copy, PartialEq, Default)]
/// enum Falloff {
///     #[default]
///     Smooth,
///     Linear,
/// }
///
/// #[derive(Inspect, Clone, PartialEq)]
/// #[inspect(default)] // an arrow beside whatever isn't as `Light::default()` has it
/// struct Light {
///     /// How bright it is, in lux. (The field's tooltip.)
///     #[inspect(range = 0.0..=10.0, slider)]
///     intensity: f32,
///     #[inspect(color)]
///     tint: [f32; 3],
///     falloff: Falloff,
///     casts_shadows: bool,
///     #[inspect(when = casts_shadows, group = "Shadows")]
///     shadow_bias: f32,
///     #[inspect(skip)]
///     id: u64,
/// }
///
/// impl Default for Light {
///     fn default() -> Light {
///         Light {
///             intensity: 1.0,
///             tint: [1.0; 3],
///             falloff: Falloff::Smooth,
///             casts_shadows: true,
///             shadow_bias: 0.05,
///             id: 0,
///         }
///     }
/// }
///
/// let mut doc = ruin::document::Document::new();
/// let mut im = Context::new(&mut doc);
/// let mut light = Light::default();
/// im.frame(&mut doc, |ui| {
///     ui.props(|ui| {
///         if ui.inspect_rows(&mut light) {
///             println!("changed");
///         }
///     });
/// });
/// # assert!(im.problems().is_empty());
/// ```
///
/// On a field: `name = "..."` (else the field's own, `shadow_bias` as "Shadow bias"), `tip = "..."` (else its doc
/// comment), `range = 0.0..=1.0`, `speed = 0.1` and `decimals = 2` for a number, `slider`, `color`, `multiline`,
/// `read_only`, `summary` (its value is shown beside the struct's own name, to tell a list's items apart),
/// `group = "Name"` (the fields given the same one go under one header), `closed` (that group starts
/// out closed), `when = field` (its name is a checkbox for that `bool` field, which gets no row of its own) and
/// `skip`.
pub trait Inspect {
    /// Builds what edits the value, with a label of its own left out.
    fn inspect(&mut self, ui: &mut Ui<'_>) -> Response;

    /// [`Inspect::inspect`] as `options` say, where the type has a use for them.
    #[track_caller]
    fn inspect_with(&mut self, ui: &mut Ui<'_>, options: &InspectOptions) -> Response {
        _ = options;
        self.inspect(ui)
    }

    /// Whether it has rows of its own, under the one with its name.
    fn has_rows(&self) -> bool {
        false
    }

    /// Builds its own rows: whether one of them changed it.
    #[track_caller]
    fn rows(&mut self, ui: &mut Ui<'_>) -> bool {
        _ = ui;
        false
    }

    /// Whether its row's menu copies and pastes it, with [`Inspect::to_text`] and [`Inspect::set_text`].
    fn copies(&self) -> bool {
        false
    }

    /// The value as text, to copy.
    fn to_text(&self) -> String {
        String::new()
    }

    /// Sets the value from text pasted onto it: whether it could be read.
    fn set_text(&mut self, text: &str) -> bool {
        _ = text;
        false
    }

    /// The list it is, whose rows can be added to and moved.
    fn list(&mut self) -> Option<&mut dyn InspectList> {
        None
    }
}

/// A list a property grid edits: what [`Inspect::list`] returns.
pub trait InspectList {
    /// How many items there are.
    fn count(&self) -> usize;
    /// Item `at`.
    fn item(&mut self, at: usize) -> &mut dyn Inspect;
    /// Puts a new item at `at`.
    fn insert_new(&mut self, at: usize);
    /// Puts a copy of item `at` after it.
    fn duplicate(&mut self, at: usize);
    /// Takes item `at` out.
    fn take_out(&mut self, at: usize);
    /// Takes the item at `from` out and puts it back at `to`, counted without it.
    fn shift(&mut self, from: usize, to: usize);
    /// Takes every item out.
    fn empty(&mut self);
}

/// A list with its rows' options, and what puts it back to its default.
struct Listed<'v, 'r, T: ?Sized> {
    value: &'v mut T,
    options: &'v InspectOptions,
    reset: &'r mut dyn FnMut(&mut T),
}

impl<T: Inspect + ?Sized> Listed<'_, '_, T> {
    fn list(&mut self) -> &mut dyn InspectList {
        self.value.list().expect("a list stays one")
    }
}

impl<T: Inspect + ?Sized> Items for Listed<'_, '_, T> {
    fn count(&mut self) -> usize {
        self.list().count()
    }
    fn insert(&mut self, at: usize) {
        self.list().insert_new(at);
    }
    fn duplicate(&mut self, at: usize) {
        self.list().duplicate(at);
    }
    fn remove(&mut self, at: usize) {
        self.list().take_out(at);
    }
    fn shift(&mut self, from: usize, to: usize) {
        self.list().shift(from, to);
    }
    fn clear(&mut self) {
        self.list().empty();
    }
    fn reset(&mut self) {
        (self.reset)(self.value);
    }
    fn has_rows(&mut self, at: usize) -> bool {
        self.list().item(at).has_rows()
    }
    fn copies(&mut self, at: usize) -> bool {
        self.list().item(at).copies()
    }
    fn value(&mut self, ui: &mut Ui<'_>, at: usize, act: Option<&Act>) -> bool {
        let options = self.options;
        let item = self.list().item(at);
        let done = ui.act_on(item, act);
        item.inspect_with(ui, options).changed || done
    }
    fn rows(&mut self, ui: &mut Ui<'_>, at: usize) -> bool {
        self.list().item(at).rows(ui)
    }
}

impl Ui<'_> {
    /// A property shown with what edits its type ([`Inspect`]): a number field for a number, a checkbox for a
    /// `bool`, a text field for a `String`, a vector's fields for an array of 2 to 4 numbers, a struct's fields in
    /// rows of their own, a `Vec`'s items in rows that are added to and moved.
    #[track_caller]
    pub fn inspect<'p, T: Inspect + ?Sized>(&mut self, prop: impl Into<Prop<'p>>, value: &mut T) -> Response {
        self.inspect_as(prop, value, &InspectOptions::default())
    }

    /// [`Ui::inspect`], with a number's range, a slider, a color or the rest [`InspectOptions`] has.
    #[track_caller]
    pub fn inspect_as<'p, T: Inspect + ?Sized>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        value: &mut T,
        options: &InspectOptions,
    ) -> Response {
        self.inspected(prop.into(), value, options, &mut |_| {})
    }

    /// [`Ui::inspect_as`], with an arrow at the row's end while the value isn't `default` that puts it back.
    #[track_caller]
    pub fn inspect_or<'p, T: Inspect + Clone + PartialEq>(
        &mut self,
        prop: impl Into<Prop<'p>>,
        value: &mut T,
        default: &T,
        options: &InspectOptions,
    ) -> Response {
        let prop = prop.into();
        let modified = prop.modified == Some(true) || value != default;
        let prop = prop.modified(modified);
        self.inspected(prop, value, options, &mut |v| v.clone_from(default))
    }

    /// A value's own rows ([`Inspect::rows`]), with none for the value itself: a struct's fields at the top of a
    /// property grid. Whether one of them changed it.
    #[track_caller]
    pub fn inspect_rows<T: Inspect + ?Sized>(&mut self, value: &mut T) -> bool {
        self.parts(|ui| value.rows(ui))
    }

    #[track_caller]
    fn inspected<T: Inspect + ?Sized>(
        &mut self,
        prop: Prop<'_>,
        value: &mut T,
        options: &InspectOptions,
        reset: &mut dyn FnMut(&mut T),
    ) -> Response {
        self.parts(|ui| {
            if value.list().is_some() {
                return ui.list_of(prop, &mut Listed { value, options, reset });
            }
            let prop = Prop {
                text: value.copies(),
                ..prop
            };
            let mut changed = false;
            let mut build = |ui: &mut Ui<'_>, value: &mut T, act: Option<&Act>| {
                if act == Some(&Act::Reset) {
                    reset(value);
                    changed = true;
                }
                changed |= ui.act_on(value, act);
                value.inspect_with(ui, options)
            };
            let (r, inner) = if value.has_rows() {
                let (r, inner) = ui.node_of(prop, value, build, |ui, value| value.rows(ui));
                (r.inner, inner == Some(true))
            } else {
                (ui.plain_row(prop, |ui, act| build(ui, value, act)).inner, false)
            };
            Response {
                changed: r.changed || changed || inner,
                ..r
            }
        })
    }

    /// Copies `value`, or pastes over it, as its row's menu asked: whether that changed it.
    fn act_on<T: Inspect + ?Sized>(&mut self, value: &mut T, act: Option<&Act>) -> bool {
        match act {
            Some(Act::Copy) => {
                self.doc.copy_text(&value.to_text());
                false
            }
            Some(Act::Paste(text)) => value.set_text(text.trim()),
            _ => false,
        }
    }
}

macro_rules! numbers {
    ($($t:ty: $spec:expr;)*) => {$(
        impl Inspect for $t {
            #[track_caller]
            fn inspect(&mut self, ui: &mut Ui<'_>) -> Response {
                self.inspect_with(ui, &InspectOptions::default())
            }

            #[track_caller]
            fn inspect_with(&mut self, ui: &mut Ui<'_>, options: &InspectOptions) -> Response {
                let spec = options.drag($spec);
                if options.slider {
                    let bound = |v: f64, or: f32| if v.is_finite() { v as f32 } else { or };
                    let mut v = *self as f32;
                    let r = ui.slider("##value", &mut v, bound(spec.min, 0.0)..=bound(spec.max, 1.0));
                    if r.changed {
                        *self = spec.keep(f64::from(v)) as $t;
                    }
                    return r;
                }
                let (r, v) = ui.drag_field("##value", *self as f64, spec, None);
                if r.changed {
                    *self = v as $t;
                }
                r
            }

            fn copies(&self) -> bool {
                true
            }

            fn to_text(&self) -> String {
                self.to_string()
            }

            fn set_text(&mut self, text: &str) -> bool {
                text.parse().map(|v| *self = v).is_ok()
            }
        }
    )*};
}

/// An unsigned number's field.
fn unsigned() -> DragSpec {
    DragSpec::int().range(0.0, f64::INFINITY)
}

numbers! {
    f32: DragSpec::default();
    f64: DragSpec::default();
    i8: DragSpec::int().range(-128.0, 127.0);
    i16: DragSpec::int().range(-32768.0, 32767.0);
    i32: DragSpec::int();
    i64: DragSpec::int();
    isize: DragSpec::int();
    u8: DragSpec::int().range(0.0, 255.0);
    u16: DragSpec::int().range(0.0, 65535.0);
    u32: unsigned();
    u64: unsigned();
    usize: unsigned();
}

impl Inspect for bool {
    #[track_caller]
    fn inspect(&mut self, ui: &mut Ui<'_>) -> Response {
        ui.checkbox("##value", self)
    }

    fn copies(&self) -> bool {
        true
    }

    fn to_text(&self) -> String {
        self.to_string()
    }

    fn set_text(&mut self, text: &str) -> bool {
        text.parse().map(|v| *self = v).is_ok()
    }
}

impl Inspect for String {
    #[track_caller]
    fn inspect(&mut self, ui: &mut Ui<'_>) -> Response {
        ui.input_text("##value", self)
    }

    #[track_caller]
    fn inspect_with(&mut self, ui: &mut Ui<'_>, options: &InspectOptions) -> Response {
        if options.multiline {
            ui.input_text_multiline("##value", self)
        } else {
            self.inspect(ui)
        }
    }

    fn copies(&self) -> bool {
        true
    }

    fn to_text(&self) -> String {
        self.clone()
    }

    fn set_text(&mut self, text: &str) -> bool {
        text.clone_into(self);
        true
    }
}

macro_rules! vectors {
    ($($n:literal: $color:expr;)*) => {$(
        impl Inspect for [f32; $n] {
            #[track_caller]
            fn inspect(&mut self, ui: &mut Ui<'_>) -> Response {
                ui.vector("##value", self, DragSpec::default())
            }

            #[track_caller]
            fn inspect_with(&mut self, ui: &mut Ui<'_>, options: &InspectOptions) -> Response {
                let color: Option<fn(&mut Ui<'_>, &mut Self) -> Response> = $color;
                match color.filter(|_| options.color) {
                    Some(color) => ui.parts(|ui| color(ui, self)),
                    None => ui.vector("##value", self, options.drag(DragSpec::default())),
                }
            }

            fn copies(&self) -> bool {
                true
            }

            fn to_text(&self) -> String {
                let all: Vec<String> = self.iter().map(f32::to_string).collect();
                all.join(", ")
            }

            fn set_text(&mut self, text: &str) -> bool {
                let split = |c: char| c == ',' || c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']');
                let all: Result<Vec<f32>, _> = text.split(split).filter(|t| !t.is_empty()).map(str::parse).collect();
                match all.ok().and_then(|v| v.try_into().ok()) {
                    Some(v) => {
                        *self = v;
                        true
                    }
                    None => false,
                }
            }
        }
    )*};
}

vectors! {
    2: None;
    3: Some(|ui, v| ui.color3("##value", v));
    4: Some(|ui, v| ui.color("##value", v));
}

/// A checkbox for whether there's a value, and what edits it while there is.
impl<T: Inspect + Default> Inspect for Option<T> {
    #[track_caller]
    fn inspect(&mut self, ui: &mut Ui<'_>) -> Response {
        self.inspect_with(ui, &InspectOptions::default())
    }

    #[track_caller]
    fn inspect_with(&mut self, ui: &mut Ui<'_>, options: &InspectOptions) -> Response {
        let mut on = self.is_some();
        let r = ui.checkbox("##on", &mut on);
        if r.changed {
            *self = on.then(T::default);
        }
        match self {
            Some(v) => {
                let inner = v.inspect_with(ui, options);
                Response {
                    changed: r.changed || inner.changed,
                    ..inner
                }
            }
            None => r,
        }
    }

    fn has_rows(&self) -> bool {
        self.as_ref().is_some_and(T::has_rows)
    }

    #[track_caller]
    fn rows(&mut self, ui: &mut Ui<'_>) -> bool {
        self.as_mut().is_some_and(|v| v.rows(ui))
    }
}

impl<T: Inspect + Default + Clone> Inspect for Vec<T> {
    #[track_caller]
    fn inspect(&mut self, ui: &mut Ui<'_>) -> Response {
        ui.text(format_args!("{} items", self.len()))
    }

    fn list(&mut self) -> Option<&mut dyn InspectList> {
        Some(self)
    }
}

impl<T: Inspect + Default + Clone> InspectList for Vec<T> {
    fn count(&self) -> usize {
        self.len()
    }
    fn item(&mut self, at: usize) -> &mut dyn Inspect {
        &mut self[at]
    }
    fn insert_new(&mut self, at: usize) {
        self.insert(at, T::default());
    }
    fn duplicate(&mut self, at: usize) {
        self.insert(at + 1, self[at].clone());
    }
    fn take_out(&mut self, at: usize) {
        self.remove(at);
    }
    fn shift(&mut self, from: usize, to: usize) {
        let item = self.remove(from);
        self.insert(to, item);
    }
    fn empty(&mut self) {
        self.clear();
    }
}
