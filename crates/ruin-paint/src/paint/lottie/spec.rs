//! The Lottie specification the parser reads to: the Lottie Animation Format 1.0.1 of the Lottie Animation
//! Community (<https://lottie.github.io/lottie-spec/1.0.1/>), whose JSON schema is in
//! `conform/lottie/spec/`. Each object the parser reads is a [`Def`]: the spec's object types it's made of, by
//! their schema names (`shapes/fill`, `shapes/shape-style`, ...), each property they declare with what's done
//! with it ([`Use`]), and the keys outside the spec it knows, extensions (After Effects' and Bodymovin's), each
//! labeled as one. A key in neither is named in a warning. A test walks the schema and checks every object
//! type, property and enumeration value it defines against these tables.

use super::*;

/// The spec version the parser implements, as the spec's `ver` encodes one (`MMmmpp`).
pub(crate) const SPEC_VERSION: u32 = 10001;

/// What the parser does with a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    /// Read, and drawn (or played: timing, markers) as the spec says.
    Drawn,
    /// Read; it changes nothing drawn (a name, a count editors keep).
    Label,
    /// Read; what it asks isn't drawn, and a warning names it whenever it would change the drawing.
    Warned,
}

use Use::*;

/// One of the spec's object types, by its schema name (`shapes/fill`), and the properties it declares.
pub(crate) type Part = (&'static str, &'static [(&'static str, Use)]);

/// An object as the parser reads it.
#[derive(Debug)]
pub(crate) struct Def {
    /// How warnings name it ("a fill").
    pub(crate) name: &'static str,
    /// The spec's object types it's made of, most specific first.
    pub(crate) spec: &'static [Part],
    /// Keys outside the schema it knows: extensions' properties, or a property the spec's text uses that its
    /// schema leaves out (a mask's `inv`).
    pub(crate) ext: &'static [(&'static str, Use)],
}

impl Def {
    /// What it does with `key`, and whether that's the spec's.
    pub(crate) fn find(&self, key: &str) -> Option<(Use, bool)> {
        for (_, props) in self.spec {
            if let Some(&(_, u)) = props.iter().find(|(k, _)| *k == key) {
                return Some((u, true));
            }
        }
        self.ext.iter().find(|(k, _)| *k == key).map(|&(_, u)| (u, false))
    }
}

/// An enumeration of the spec's, by its schema name, its values as the file writes them, and values extensions
/// add.
#[derive(Debug)]
pub(crate) struct Enum {
    #[cfg_attr(not(all(test, feature = "lottie")), allow(dead_code))]
    pub(crate) path: &'static str,
    /// How warnings name one ("a line cap").
    pub(crate) name: &'static str,
    pub(crate) values: &'static [&'static str],
    pub(crate) ext: &'static [&'static str],
}

/// An object of the file, read as `def`: a key it doesn't know has been named in a warning.
#[derive(Clone, Copy)]
pub(crate) struct Obj<'v> {
    pub(crate) v: &'v Value,
    def: &'static Def,
}

impl<'v> Obj<'v> {
    /// Member `key`, or `Null`. `key` is one `def` knows.
    pub(crate) fn at(&self, key: &str) -> &'v Value {
        debug_assert!(self.def.find(key).is_some(), "{} doesn't list `{key}`", self.def.name);
        self.v.at(key)
    }

    pub(crate) fn get(&self, key: &str) -> Option<&'v Value> {
        let v = self.at(key);
        (!v.is_null()).then_some(v)
    }

    /// A finite number.
    pub(crate) fn num(&self, key: &str) -> Option<f32> {
        self.at(key).as_f32().filter(|n| n.is_finite())
    }

    pub(crate) fn int(&self, key: &str) -> Option<i64> {
        self.at(key).as_f64().filter(|n| n.is_finite()).map(|n| n as i64)
    }

    pub(crate) fn str(&self, key: &str) -> Option<&'v str> {
        self.at(key).as_str()
    }

    /// A boolean, or an integer boolean (`values/int-boolean`).
    pub(crate) fn flag(&self, key: &str) -> Option<bool> {
        let v = self.at(key);
        v.as_bool().or_else(|| v.as_f64().map(|n| n != 0.0))
    }

    /// An animatable property.
    pub(crate) fn prop(&self, key: &str, w: &mut Warnings) -> Option<Prop> {
        Prop::parse(self.at(key), w)
    }

    /// The value of enumeration `e` it gives, as the file writes it; `None` when it's left out, or isn't one
    /// (which is said), for the spec's default.
    pub(crate) fn pick(&self, key: &str, e: &'static Enum, w: &mut Warnings) -> Option<&'static str> {
        let v = self.get(key)?;
        let written = match v {
            Value::String(s) => s.clone(),
            Value::Number(n) if n.fract() == 0.0 => format!("{}", *n as i64),
            Value::Bool(b) => u8::from(*b).to_string(),
            _ => String::new(),
        };
        let shown = if written.is_empty() {
            String::new()
        } else {
            format!(" {written}")
        };
        let found = e.values.iter().chain(e.ext).find(|x| **x == written).copied();
        if found.is_none() {
            w.add(&format!(
                "`{key}`{shown} on {} isn't {} Lottie 1.0.1 defines; its default is drawn",
                self.def.name, e.name
            ));
        }
        found
    }

    /// The object at `key`, read as `def`.
    pub(crate) fn obj(&self, key: &str, def: &'static Def, w: &mut Warnings) -> Obj<'v> {
        w.obj(self.at(key), def)
    }
}

impl Warnings {
    /// Reads `v` as `def`, naming each key it doesn't know.
    pub(crate) fn obj<'v>(&mut self, v: &'v Value, def: &'static Def) -> Obj<'v> {
        if let Value::Object(members) = v {
            for (k, _) in members {
                if def.find(k).is_none() {
                    self.add(&format!(
                        "`{k}` on {} is in neither Lottie 1.0.1 nor an extension Ruin reads, and is ignored",
                        def.name
                    ));
                }
            }
        }
        Obj { v, def }
    }

    /// Says what a file targeting spec version `ver` (`MMmmpp`) asks of a player of 1.0.1, as the spec's
    /// Composition § Versioning Guidelines has players do.
    pub(crate) fn version(&mut self, ver: i64) {
        let (major, minor) = (ver / 10000, ver / 100 % 100);
        if major != i64::from(SPEC_VERSION / 10000) {
            self.add(&format!(
                "the file targets Lottie {major}.{minor}, a major version Ruin doesn't read"
            ));
        } else if minor > i64::from(SPEC_VERSION / 100 % 100) {
            self.add(&format!(
                "the file targets Lottie {major}.{minor}, newer than the 1.0 Ruin reads"
            ));
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The spec's object types, as the parts objects are made of.

const VISUAL_OBJECT: Part = ("helpers/visual-object", &[("nm", Label)]);
const SLOTTABLE_OBJECT: Part = ("helpers/slottable-object", &[("sid", Drawn)]);
const SLOTTABLE_PROPERTY: Part = ("helpers/slottable-property", &[]);
const LAYER: Part = (
    "layers/layer",
    &[
        ("hd", Drawn),
        ("ty", Drawn),
        ("ind", Drawn),
        ("parent", Drawn),
        ("ip", Drawn),
        ("op", Drawn),
    ],
);
const VISUAL_LAYER: Part = (
    "layers/visual-layer",
    &[
        ("ks", Drawn),
        ("ao", Drawn),
        ("tt", Drawn),
        ("tp", Drawn),
        ("masksProperties", Drawn),
    ],
);
const GRAPHIC_ELEMENT: Part = ("shapes/graphic-element", &[("hd", Drawn), ("ty", Drawn)]);
const SHAPE: Part = ("shapes/shape", &[("d", Drawn)]);
const SHAPE_STYLE: Part = ("shapes/shape-style", &[("o", Drawn)]);
const MODIFIER: Part = ("shapes/modifier", &[]);
const BASE_STROKE: Part = (
    "shapes/base-stroke",
    &[
        ("lc", Drawn),
        ("lj", Drawn),
        ("ml", Drawn),
        ("ml2", Drawn),
        ("w", Drawn),
        ("d", Drawn),
    ],
);
const BASE_GRADIENT: Part = (
    "shapes/base-gradient",
    &[
        ("g", Drawn),
        ("s", Drawn),
        ("e", Drawn),
        ("t", Drawn),
        ("h", Drawn),
        ("a", Drawn),
    ],
);
const TRANSFORM: Part = (
    "helpers/transform",
    &[
        ("a", Drawn),
        ("p", Drawn),
        ("r", Drawn),
        ("s", Drawn),
        ("o", Drawn),
        ("sk", Drawn),
        ("sa", Drawn),
    ],
);

/// Keys After Effects' exporter writes on every layer, outside the spec.
const LAYER_EXT: &[(&str, Use)] = &[
    // Its time stretch and start, which the spec gives precomposition layers alone.
    ("sr", Drawn),
    ("st", Drawn),
    // A track matte's source, not drawn itself.
    ("td", Drawn),
    ("ef", Drawn),
    ("bm", Warned),
    ("ddd", Warned),
    ("sy", Warned),
    ("hasMask", Label),
    ("cl", Label),
    ("ln", Label),
    ("tg", Label),
    ("mn", Label),
    ("ix", Label),
    ("ct", Label),
];

/// Keys After Effects' exporter writes on shapes, outside the spec.
const SHAPE_EXT: &[(&str, Use)] = &[
    ("bm", Warned),
    ("mn", Label),
    ("ix", Label),
    ("cix", Label),
    ("ind", Label),
];

// ---------------------------------------------------------------------------------------------------------------
// Composition, assets and helpers.

/// Composition § Animation: the file.
pub(crate) static ANIMATION: Def = Def {
    name: "the animation",
    spec: &[
        (
            "composition/animation",
            &[
                ("ver", Drawn),
                ("fr", Drawn),
                ("ip", Drawn),
                ("op", Drawn),
                ("w", Drawn),
                ("h", Drawn),
                ("assets", Drawn),
                ("markers", Drawn),
                ("slots", Drawn),
            ],
        ),
        ("composition/composition", &[("layers", Drawn)]),
        VISUAL_OBJECT,
    ],
    // The exporter's version, 3D, text's fonts and glyphs, and metadata.
    ext: &[
        ("v", Label),
        ("ddd", Warned),
        ("fonts", Drawn),
        ("chars", Drawn),
        ("meta", Label),
        ("mn", Label),
        ("props", Label),
    ],
};

/// Assets § Image.
pub(crate) static IMAGE: Def = Def {
    name: "an image asset",
    spec: &[
        (
            "assets/image",
            &[("w", Drawn), ("h", Drawn), ("p", Drawn), ("u", Drawn), ("e", Drawn)],
        ),
        ("assets/asset", &[("id", Drawn)]),
        VISUAL_OBJECT,
        SLOTTABLE_OBJECT,
    ],
    ext: &[("t", Label), ("mn", Label)],
};

/// Assets § Precomposition.
pub(crate) static PRECOMPOSITION: Def = Def {
    name: "a precomposition",
    spec: &[
        ("assets/precomposition", &[]),
        ("assets/asset", &[("id", Drawn)]),
        ("composition/composition", &[("layers", Drawn)]),
        VISUAL_OBJECT,
    ],
    // Its own frame rate, which After Effects writes and players ignore.
    ext: &[("fr", Label), ("xt", Label), ("mn", Label)],
};

/// Helpers § Marker.
pub(crate) static MARKER: Def = Def {
    name: "a marker",
    spec: &[("helpers/marker", &[("cm", Drawn), ("tm", Drawn), ("dr", Drawn)])],
    ext: &[],
};

/// Helpers § Slot.
pub(crate) static SLOT: Def = Def {
    name: "a slot",
    spec: &[("helpers/slot", &[("p", Drawn)])],
    ext: &[],
};

/// Helpers § Transform, a layer's (`ks`).
pub(crate) static LAYER_TRANSFORM: Def = Def {
    name: "a layer transform",
    spec: &[TRANSFORM],
    // Rotation about each axis, and orientation, of a 3D layer: `rz` turns it in the plane.
    ext: &[
        ("rz", Drawn),
        ("rx", Warned),
        ("ry", Warned),
        ("or", Warned),
        ("ty", Label),
        ("nm", Label),
        ("mn", Label),
    ],
};

/// Helpers § Mask.
pub(crate) static MASK: Def = Def {
    name: "a mask",
    spec: &[
        ("helpers/mask", &[("mode", Drawn), ("o", Drawn), ("pt", Drawn)]),
        VISUAL_OBJECT,
    ],
    // Inverted (in the section's coverage formula, though not its schema), expanded and feathered.
    ext: &[("inv", Drawn), ("x", Drawn), ("f", Drawn), ("cl", Label), ("mn", Label)],
};

// ---------------------------------------------------------------------------------------------------------------
// Layers.

/// Layers § Precomposition Layer.
pub(crate) static PRECOMPOSITION_LAYER: Def = Def {
    name: "a precomposition layer",
    spec: &[
        (
            "layers/precomposition-layer",
            &[
                ("ty", Drawn),
                ("refId", Drawn),
                ("w", Drawn),
                ("h", Drawn),
                ("sr", Drawn),
                ("st", Drawn),
                ("tm", Drawn),
            ],
        ),
        VISUAL_LAYER,
        LAYER,
        VISUAL_OBJECT,
    ],
    // Less the time stretch and start, which are its own.
    ext: LAYER_EXT.split_at(2).1,
};

/// Layers § Solid Layer.
pub(crate) static SOLID_LAYER: Def = Def {
    name: "a solid layer",
    spec: &[
        (
            "layers/solid-layer",
            &[("ty", Drawn), ("sw", Drawn), ("sh", Drawn), ("sc", Drawn)],
        ),
        VISUAL_LAYER,
        LAYER,
        VISUAL_OBJECT,
    ],
    ext: LAYER_EXT,
};

/// Layers § Image Layer.
pub(crate) static IMAGE_LAYER: Def = Def {
    name: "an image layer",
    spec: &[
        ("layers/image-layer", &[("ty", Drawn), ("refId", Drawn)]),
        VISUAL_LAYER,
        LAYER,
        VISUAL_OBJECT,
    ],
    ext: LAYER_EXT,
};

/// Layers § Null Layer.
pub(crate) static NULL_LAYER: Def = Def {
    name: "a null layer",
    spec: &[
        ("layers/null-layer", &[("ty", Drawn)]),
        VISUAL_LAYER,
        LAYER,
        VISUAL_OBJECT,
    ],
    ext: LAYER_EXT,
};

/// Layers § Shape Layer.
pub(crate) static SHAPE_LAYER: Def = Def {
    name: "a shape layer",
    spec: &[
        ("layers/shape-layer", &[("ty", Drawn), ("shapes", Drawn)]),
        VISUAL_LAYER,
        LAYER,
        VISUAL_OBJECT,
    ],
    ext: LAYER_EXT,
};

/// A text layer (`ty` 5): an extension, After Effects'.
pub(crate) static TEXT_LAYER: Def = Def {
    name: "a text layer",
    spec: &[VISUAL_LAYER, LAYER, VISUAL_OBJECT],
    ext: &[
        ("t", Drawn),
        ("sr", Drawn),
        ("st", Drawn),
        ("td", Drawn),
        ("ef", Drawn),
        ("bm", Warned),
        ("ddd", Warned),
        ("sy", Warned),
        ("hasMask", Label),
        ("cl", Label),
        ("ln", Label),
        ("tg", Label),
        ("mn", Label),
        ("ix", Label),
        ("ct", Label),
    ],
};

/// Layers § Unknown layer types: a type the spec doesn't define (an audio layer, a camera), which is said.
pub(crate) static UNKNOWN_LAYER: Def = Def {
    name: "a layer of a type Lottie 1.0.1 doesn't define",
    spec: &[("layers/unknown-layer", &[("ty", Warned)]), LAYER, VISUAL_OBJECT],
    ext: &[
        ("ks", Drawn),
        ("ao", Label),
        ("tt", Label),
        ("tp", Label),
        ("masksProperties", Label),
        ("sr", Label),
        ("st", Label),
        ("td", Label),
        ("ef", Label),
        ("bm", Label),
        ("ddd", Label),
        ("sy", Label),
        ("au", Label),
        ("pe", Label),
        ("hasMask", Label),
        ("cl", Label),
        ("ln", Label),
        ("tg", Label),
        ("mn", Label),
        ("ix", Label),
        ("ct", Label),
        ("refId", Label),
    ],
};

// ---------------------------------------------------------------------------------------------------------------
// Shapes.

/// Shapes § Ellipse.
pub(crate) static ELLIPSE: Def = Def {
    name: "an ellipse",
    spec: &[
        ("shapes/ellipse", &[("ty", Drawn), ("p", Drawn), ("s", Drawn)]),
        SHAPE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Rectangle.
pub(crate) static RECTANGLE: Def = Def {
    name: "a rectangle",
    spec: &[
        (
            "shapes/rectangle",
            &[("ty", Drawn), ("p", Drawn), ("s", Drawn), ("r", Drawn)],
        ),
        SHAPE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Path.
pub(crate) static PATH: Def = Def {
    name: "a path",
    spec: &[
        ("shapes/path", &[("ty", Drawn), ("ks", Drawn)]),
        SHAPE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § PolyStar.
pub(crate) static POLYSTAR: Def = Def {
    name: "a polystar",
    spec: &[
        (
            "shapes/polystar",
            &[
                ("ty", Drawn),
                ("p", Drawn),
                ("or", Drawn),
                ("os", Drawn),
                ("r", Drawn),
                ("pt", Drawn),
                ("sy", Drawn),
                ("ir", Drawn),
                ("is", Drawn),
            ],
        ),
        SHAPE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Group.
pub(crate) static GROUP: Def = Def {
    name: "a group",
    spec: &[
        ("shapes/group", &[("ty", Drawn), ("np", Label), ("it", Drawn)]),
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Transform: a group's (`tr`).
pub(crate) static SHAPE_TRANSFORM: Def = Def {
    name: "a group transform",
    spec: &[
        ("shapes/transform", &[("ty", Drawn)]),
        TRANSFORM,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Fill.
pub(crate) static FILL: Def = Def {
    name: "a fill",
    spec: &[
        ("shapes/fill", &[("ty", Drawn), ("c", Drawn), ("r", Drawn)]),
        SHAPE_STYLE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Stroke.
pub(crate) static STROKE: Def = Def {
    name: "a stroke",
    spec: &[
        ("shapes/stroke", &[("ty", Drawn), ("c", Drawn)]),
        BASE_STROKE,
        SHAPE_STYLE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Gradient Fill.
pub(crate) static GRADIENT_FILL: Def = Def {
    name: "a gradient fill",
    spec: &[
        ("shapes/gradient-fill", &[("ty", Drawn), ("r", Drawn)]),
        BASE_GRADIENT,
        SHAPE_STYLE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Gradient Stroke.
pub(crate) static GRADIENT_STROKE: Def = Def {
    name: "a gradient stroke",
    spec: &[
        ("shapes/gradient-stroke", &[("ty", Drawn)]),
        BASE_STROKE,
        BASE_GRADIENT,
        SHAPE_STYLE,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Stroke Dashes: one of a stroke's dashes.
pub(crate) static STROKE_DASH: Def = Def {
    name: "a stroke dash",
    spec: &[("shapes/stroke-dash", &[("n", Drawn), ("v", Drawn)]), VISUAL_OBJECT],
    ext: &[("mn", Label)],
};

/// Shapes § Trim Path.
pub(crate) static TRIM_PATH: Def = Def {
    name: "a trim path",
    spec: &[
        (
            "shapes/trim-path",
            &[("ty", Drawn), ("s", Drawn), ("e", Drawn), ("o", Drawn), ("m", Drawn)],
        ),
        MODIFIER,
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: SHAPE_EXT,
};

/// Shapes § Unknown shape types: a type neither the spec nor an extension Ruin reads defines, which is said.
pub(crate) static UNKNOWN_SHAPE: Def = Def {
    name: "a shape of a type Lottie 1.0.1 doesn't define",
    spec: &[
        ("shapes/unknown-shape", &[("ty", Warned)]),
        GRAPHIC_ELEMENT,
        VISUAL_OBJECT,
    ],
    ext: &[],
};

/// Defines an extension's shape: a graphic element (and a modifier, `modifier`) with keys of its own.
macro_rules! shape_ext {
    ($(#[$doc:meta])* $id:ident, $name:literal, [$($key:literal: $use:ident),*]) => {
        $(#[$doc])*
        pub(crate) static $id: Def = Def {
            name: $name,
            spec: &[MODIFIER, GRAPHIC_ELEMENT, VISUAL_OBJECT],
            ext: &[$(($key, $use),)* ("bm", Warned), ("mn", Label), ("ix", Label), ("cix", Label)],
        };
    };
}

shape_ext!(
    /// A repeater (`rp`), an extension: copies, offset, composite, and the step's transform (`tr`).
    REPEATER, "a repeater", ["c": Drawn, "o": Drawn, "m": Drawn, "tr": Drawn]
);
shape_ext!(
    /// Rounded corners (`rd`), an extension.
    ROUNDED_CORNERS, "rounded corners", ["r": Drawn]
);
shape_ext!(
    /// Merge paths (`mm`), an extension.
    MERGE, "merge paths", ["mm": Drawn]
);
shape_ext!(
    /// An offset path (`op`), an extension: amount, join and miter limit.
    OFFSET_PATH, "an offset path", ["a": Drawn, "lj": Drawn, "ml": Drawn]
);
shape_ext!(
    /// Pucker and bloat (`pb`), an extension.
    PUCKER_BLOAT, "pucker and bloat", ["a": Drawn]
);
shape_ext!(
    /// A zig-zag (`zz`), an extension: size, ridges and point type.
    ZIG_ZAG, "a zig-zag", ["s": Drawn, "r": Drawn, "pt": Drawn]
);
shape_ext!(
    /// A twist (`tw`), an extension, which isn't drawn.
    TWIST, "a twist", ["a": Warned, "c": Warned]
);

/// A repeater's step (`tr`): a transform, with the first and last copies' opacity.
pub(crate) static REPEATER_TRANSFORM: Def = Def {
    name: "a repeater transform",
    spec: &[],
    ext: &[
        ("a", Drawn),
        ("p", Drawn),
        ("s", Drawn),
        ("r", Drawn),
        ("so", Drawn),
        ("eo", Drawn),
        ("o", Label),
        ("sk", Warned),
        ("sa", Warned),
        ("ty", Label),
        ("nm", Label),
        ("mn", Label),
    ],
};

// ---------------------------------------------------------------------------------------------------------------
// Properties and values.

/// Keys every animatable property may have outside the spec: an expression, and the exporter's index and
/// dimension count.
const PROPERTY_EXT: &[(&str, Use)] = &[("x", Drawn), ("ix", Label), ("l", Label)];

/// Properties § Scalar, Vector, Color and Bezier Shape: an animatable property.
pub(crate) static PROPERTY: Def = Def {
    name: "a property",
    spec: &[
        ("properties/scalar-property", &[("a", Drawn), ("k", Drawn)]),
        ("properties/vector-property", &[("a", Drawn), ("k", Drawn)]),
        ("properties/color-property", &[("a", Drawn), ("k", Drawn)]),
        ("properties/bezier-property", &[("a", Drawn), ("k", Drawn)]),
        SLOTTABLE_PROPERTY,
        SLOTTABLE_OBJECT,
    ],
    ext: PROPERTY_EXT,
};

/// Properties § Position, and Split Position's `s` when it's false.
pub(crate) static POSITION: Def = Def {
    name: "a position",
    spec: &[
        ("properties/position-property", &[("a", Drawn), ("k", Drawn)]),
        ("properties/splittable-position-property", &[("s", Drawn)]),
        SLOTTABLE_PROPERTY,
        SLOTTABLE_OBJECT,
    ],
    ext: PROPERTY_EXT,
};

/// Properties § Split Position: x and y apart.
pub(crate) static SPLIT_POSITION: Def = Def {
    name: "a split position",
    spec: &[("properties/split-position", &[("s", Drawn), ("x", Drawn), ("y", Drawn)])],
    ext: &[("ix", Label)],
};

/// Properties § Gradient.
pub(crate) static GRADIENT: Def = Def {
    name: "a gradient's colors",
    spec: &[("properties/gradient-property", &[("p", Drawn), ("k", Drawn)])],
    ext: &[("ix", Label)],
};

/// Properties § Gradient: its stops (`k`).
pub(crate) static GRADIENT_STOPS: Def = Def {
    name: "gradient stops",
    spec: &[("properties/gradient-stops", &[("a", Drawn), ("k", Drawn)])],
    ext: PROPERTY_EXT,
};

/// Properties § Keyframes, of every kind of property.
pub(crate) static KEYFRAME: Def = Def {
    name: "a keyframe",
    spec: &[
        (
            "properties/base-keyframe",
            &[("t", Drawn), ("h", Drawn), ("i", Drawn), ("o", Drawn)],
        ),
        ("properties/vector-keyframe", &[("s", Drawn)]),
        ("properties/position-keyframe", &[("ti", Drawn), ("to", Drawn)]),
        ("properties/color-keyframe", &[("s", Drawn)]),
        ("properties/gradient-keyframe", &[("s", Drawn)]),
        ("properties/bezier-keyframe", &[("s", Drawn)]),
    ],
    // The value it goes to, and its easing's name, as older exporters write them.
    ext: &[("e", Drawn), ("n", Label)],
};

/// Properties § Keyframe Easing.
pub(crate) static EASING: Def = Def {
    name: "a keyframe easing",
    spec: &[("properties/easing-handle", &[("x", Drawn), ("y", Drawn)])],
    ext: &[],
};

/// Values § Bezier Shape.
pub(crate) static BEZIER: Def = Def {
    name: "a bezier shape",
    spec: &[(
        "values/bezier",
        &[("c", Drawn), ("i", Drawn), ("o", Drawn), ("v", Drawn)],
    )],
    ext: &[],
};

// ---------------------------------------------------------------------------------------------------------------
// Extensions: effects, and text.

/// A layer effect (`ef`), an extension.
pub(crate) static EFFECT: Def = Def {
    name: "an effect",
    spec: &[],
    ext: &[
        ("ty", Drawn),
        ("en", Drawn),
        ("ef", Drawn),
        ("nm", Label),
        ("mn", Label),
        ("ix", Label),
        ("np", Label),
    ],
};

/// One of an effect's parameters.
pub(crate) static EFFECT_VALUE: Def = Def {
    name: "an effect parameter",
    spec: &[],
    ext: &[("v", Drawn), ("ty", Label), ("nm", Label), ("mn", Label), ("ix", Label)],
};

/// A text layer's text (`t`).
pub(crate) static TEXT_DATA: Def = Def {
    name: "a text layer's text",
    spec: &[],
    // Its documents, animators, path, and the grouping and alignment animators use.
    ext: &[("d", Drawn), ("a", Drawn), ("p", Warned), ("m", Drawn)],
};

/// How a text layer's animators group glyphs and where they turn them (`m`).
pub(crate) static TEXT_ALIGNMENT: Def = Def {
    name: "a text layer's animator alignment",
    spec: &[],
    ext: &[("g", Drawn), ("a", Drawn)],
};

/// A text animator: a range selector and the properties it changes.
pub(crate) static TEXT_ANIMATOR: Def = Def {
    name: "a text animator",
    spec: &[],
    ext: &[("nm", Label), ("s", Drawn), ("a", Drawn)],
};

/// A text animator's range selector.
pub(crate) static TEXT_SELECTOR: Def = Def {
    name: "a text range selector",
    spec: &[],
    ext: &[
        ("s", Drawn),
        ("e", Drawn),
        ("o", Drawn),
        ("a", Drawn),
        ("xe", Drawn),
        ("ne", Drawn),
        ("sm", Drawn),
        ("b", Drawn),
        ("sh", Drawn),
        ("r", Drawn),
        ("rn", Warned),
        ("t", Warned),
    ],
};

/// The properties a text animator changes.
pub(crate) static TEXT_STYLE: Def = Def {
    name: "a text animator's properties",
    spec: &[],
    ext: &[
        ("p", Drawn),
        ("s", Drawn),
        ("r", Drawn),
        ("o", Drawn),
        ("fc", Drawn),
        ("fo", Drawn),
        ("sc", Drawn),
        ("sw", Drawn),
        ("so", Drawn),
        ("t", Drawn),
        ("ls", Drawn),
        ("a", Warned),
        ("sk", Warned),
        ("sa", Warned),
        ("rx", Warned),
        ("ry", Warned),
        ("fh", Warned),
        ("fs", Warned),
        ("fb", Warned),
        ("bl", Warned),
    ],
};

/// A text layer's documents (`d`), keyframed.
pub(crate) static TEXT_DOCUMENTS: Def = Def {
    name: "text documents",
    spec: &[],
    ext: &[("k", Drawn), ("x", Warned), ("sid", Label)],
};

/// A text document keyframe.
pub(crate) static TEXT_KEYFRAME: Def = Def {
    name: "a text document keyframe",
    spec: &[],
    ext: &[("t", Drawn), ("s", Drawn)],
};

/// A text document.
pub(crate) static TEXT_DOCUMENT: Def = Def {
    name: "a text document",
    spec: &[],
    ext: &[
        ("t", Drawn),
        ("f", Drawn),
        ("s", Drawn),
        ("j", Drawn),
        ("tr", Drawn),
        ("lh", Drawn),
        ("ls", Drawn),
        ("fc", Drawn),
        ("sc", Drawn),
        ("sw", Drawn),
        ("of", Drawn),
        ("ps", Drawn),
        ("sz", Drawn),
        ("ca", Drawn),
    ],
};

/// The fonts a file lists (`fonts`).
pub(crate) static FONTS: Def = Def {
    name: "the font list",
    spec: &[],
    ext: &[("list", Drawn)],
};

/// A font the file lists.
pub(crate) static FONT: Def = Def {
    name: "a font",
    spec: &[],
    ext: &[
        ("fName", Drawn),
        ("fFamily", Drawn),
        ("fStyle", Drawn),
        ("ascent", Drawn),
        ("fPath", Label),
        ("fWeight", Label),
        ("fClass", Label),
        ("origin", Label),
    ],
};

/// A glyph the file carries (`chars`).
pub(crate) static CHAR: Def = Def {
    name: "a glyph",
    spec: &[],
    ext: &[
        ("ch", Drawn),
        ("fFamily", Drawn),
        ("style", Drawn),
        ("w", Drawn),
        ("data", Drawn),
        ("size", Label),
    ],
};

/// A glyph's shapes (`data`).
pub(crate) static CHAR_DATA: Def = Def {
    name: "a glyph's shapes",
    spec: &[],
    ext: &[("shapes", Drawn)],
};

/// Every object the parser reads.
#[cfg(all(test, feature = "lottie"))]
pub(crate) static DEFS: &[&Def] = &[
    &ANIMATION,
    &IMAGE,
    &PRECOMPOSITION,
    &MARKER,
    &SLOT,
    &LAYER_TRANSFORM,
    &MASK,
    &PRECOMPOSITION_LAYER,
    &SOLID_LAYER,
    &IMAGE_LAYER,
    &NULL_LAYER,
    &SHAPE_LAYER,
    &TEXT_LAYER,
    &UNKNOWN_LAYER,
    &ELLIPSE,
    &RECTANGLE,
    &PATH,
    &POLYSTAR,
    &GROUP,
    &SHAPE_TRANSFORM,
    &FILL,
    &STROKE,
    &GRADIENT_FILL,
    &GRADIENT_STROKE,
    &STROKE_DASH,
    &TRIM_PATH,
    &UNKNOWN_SHAPE,
    &REPEATER,
    &ROUNDED_CORNERS,
    &MERGE,
    &OFFSET_PATH,
    &PUCKER_BLOAT,
    &ZIG_ZAG,
    &TWIST,
    &REPEATER_TRANSFORM,
    &PROPERTY,
    &POSITION,
    &SPLIT_POSITION,
    &GRADIENT,
    &GRADIENT_STOPS,
    &KEYFRAME,
    &EASING,
    &BEZIER,
    &EFFECT,
    &EFFECT_VALUE,
    &TEXT_DATA,
    &TEXT_ALIGNMENT,
    &TEXT_ANIMATOR,
    &TEXT_SELECTOR,
    &TEXT_STYLE,
    &TEXT_DOCUMENTS,
    &TEXT_KEYFRAME,
    &TEXT_DOCUMENT,
    &FONTS,
    &FONT,
    &CHAR,
    &CHAR_DATA,
];

// ---------------------------------------------------------------------------------------------------------------
// Enumerations.

/// Constants § Fill Rule.
pub(crate) static FILL_RULE: Enum = Enum {
    path: "constants/fill-rule",
    name: "a fill rule",
    values: &["1", "2"],
    ext: &[],
};

/// Constants § Trim Multiple Shapes.
pub(crate) static TRIM_MULTIPLE_SHAPES: Enum = Enum {
    path: "constants/trim-multiple-shapes",
    name: "a way to trim multiple shapes",
    values: &["1", "2"],
    ext: &[],
};

/// Constants § Shape Direction: normal, reversed, and 0, which After Effects writes for normal.
pub(crate) static SHAPE_DIRECTION: Enum = Enum {
    path: "constants/shape-direction",
    name: "a shape direction",
    values: &["1", "3"],
    ext: &["0"],
};

/// Constants § Star Type.
pub(crate) static STAR_TYPE: Enum = Enum {
    path: "constants/star-type",
    name: "a star type",
    values: &["1", "2"],
    ext: &[],
};

/// Constants § Line Cap.
pub(crate) static LINE_CAP: Enum = Enum {
    path: "constants/line-cap",
    name: "a line cap",
    values: &["1", "2", "3"],
    ext: &[],
};

/// Constants § Line Join.
pub(crate) static LINE_JOIN: Enum = Enum {
    path: "constants/line-join",
    name: "a line join",
    values: &["1", "2", "3"],
    ext: &[],
};

/// Constants § Mask Mode, and After Effects' lighten, darken and difference.
pub(crate) static MASK_MODE: Enum = Enum {
    path: "constants/mask-mode",
    name: "a mask mode",
    values: &["n", "a", "s", "i"],
    ext: &["l", "d", "f"],
};

/// Constants § Stroke Dash Type.
pub(crate) static STROKE_DASH_TYPE: Enum = Enum {
    path: "constants/stroke-dash-type",
    name: "a stroke dash type",
    values: &["d", "g", "o"],
    ext: &[],
};

/// Constants § Matte Mode.
pub(crate) static MATTE_MODE: Enum = Enum {
    path: "constants/matte-mode",
    name: "a matte mode",
    values: &["0", "1", "2", "3", "4"],
    ext: &[],
};

/// Constants § Gradient Type.
pub(crate) static GRADIENT_TYPE: Enum = Enum {
    path: "constants/gradient-type",
    name: "a gradient type",
    values: &["1", "2"],
    ext: &[],
};

/// Every enumeration the parser reads.
#[cfg(all(test, feature = "lottie"))]
pub(crate) static ENUMS: &[&Enum] = &[
    &FILL_RULE,
    &TRIM_MULTIPLE_SHAPES,
    &SHAPE_DIRECTION,
    &STAR_TYPE,
    &LINE_CAP,
    &LINE_JOIN,
    &MASK_MODE,
    &STROKE_DASH_TYPE,
    &MATTE_MODE,
    &GRADIENT_TYPE,
];
