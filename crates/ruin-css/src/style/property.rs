//! `@property`: custom properties registered with a syntax, whether they inherit and an initial value.
//!
//! A registered property's value is computed like any property's: `var()`s substituted, matched against its
//! syntax and absolutized (lengths to pixels, angles to degrees, colors to `rgb()`), then kept as text with the
//! unregistered ones, so `var()` reads both the same way. One that doesn't match computes to its inherited value
//! (if it inherits) or its initial value, reported. Values whose syntax interpolates transition and animate
//! (see [`Track`] and [`Sample`]).

mod rule;
mod syntax;
#[cfg(test)]
mod tests;
mod value;

use crate::sort::Sort as _;
use std::sync::Arc;

use crate::dom::NodeId;
use crate::hash::FastMap;

pub(crate) use rule::rule;
pub use syntax::{Component, Multiplier, SUPPORTED, Syntax, SyntaxError, Term};
pub(crate) use value::string;
pub use value::{Invalid, Item, Value};

use crate::style::transition::Easing;

/// A registered custom property.
#[derive(Clone, Debug, PartialEq)]
pub struct Registration {
    /// With its `--`.
    pub name: Arc<str>,
    pub syntax: Syntax,
    pub inherits: bool,
    /// `None` only for a `'*'` property without one: then it's unset until something sets it.
    pub initial: Option<Value>,
    /// `initial` as CSS text.
    pub initial_text: Option<Arc<str>>,
}

impl Registration {
    /// Registers `name` with `syntax` (as `@property`'s descriptor writes it), whether it inherits and its
    /// initial value: what [`crate::style::RuleIndex::set_registered`] takes from a host. The errors are as
    /// `@property` reports them.
    pub fn new(name: &str, syntax: &str, inherits: bool, initial: Option<&str>) -> Result<Registration, String> {
        if !name.starts_with("--") || name.len() < 3 {
            return Err(format!("`{name}` isn't a custom property name (`--name`)"));
        }
        let syntax = Syntax::parse(syntax).map_err(|e| match e {
            SyntaxError::Invalid(r) | SyntaxError::Unsupported(r) => r,
        })?;
        let initial = match (initial, &syntax) {
            (None, Syntax::Universal) => None,
            (None, _) => return Err("a syntax other than '*' needs an initial value".into()),
            (Some(text), _) => Some(syntax.compute(text, None).map_err(|e| match e {
                Invalid::Dependent => {
                    format!("the initial value `{text}` depends on the element (a relative length or a system color)")
                }
                Invalid::NoMatch => format!("the initial value `{text}` doesn't match the syntax `{syntax}`"),
            })?),
        };
        Ok(Registration {
            name: Arc::from(name),
            initial_text: initial.as_ref().map(|v| Arc::from(v.to_css())),
            syntax,
            inherits,
            initial,
        })
    }
}

/// The value a keyframe's `name: text` gives an element whose custom properties (without samples) are `custom`:
/// its `var()`s substituted, then computed by the property's registration with the element's lengths `ctx`, or
/// kept as text for an unregistered property. `None` when it's invalid there (a `var()` that doesn't resolve, a
/// value that doesn't match the syntax): then the keyframe doesn't set it.
pub fn keyframe_value(
    registration: Option<&Registration>,
    text: &str,
    custom: &[(Arc<str>, Arc<str>)],
    ctx: &crate::style::values::LengthCtx,
) -> Option<Value> {
    let substituted;
    let text = if crate::style::cascade::contains_var(text) {
        substituted = crate::style::cascade::substitute_in(text, custom, 0)?;
        substituted.trim()
    } else {
        text.trim()
    };
    match registration {
        Some(r) => r.syntax.compute(text, Some(ctx)).ok(),
        None => Some(Value::Raw(Arc::from(text))),
    }
}

/// The attribute that told [`keyframe_value`]'s value, if one did ([`crate::style::told`]).
#[doc(hidden)]
pub fn keyframe_told(text: &str, custom: &[(Arc<str>, Arc<str>)]) -> Option<Arc<str>> {
    if crate::style::cascade::contains_var(text) {
        let text = crate::style::cascade::substitute_in(text, custom, 0)?;
        return crate::style::told::by(&text).map(Arc::from);
    }
    crate::style::told::by(text).map(Arc::from)
}

/// An `@property` rule of a sheet.
#[derive(Clone, Debug)]
pub struct Rule {
    pub registration: Arc<Registration>,
    /// Its layer in the sheet, if in one.
    pub layer: Option<u32>,
    /// Its innermost media group in the sheet, if in one.
    pub media: Option<u32>,
}

/// The registrations in effect: each name's last valid `@property` rule in cascade order (origin, then layer,
/// then source order), under the host's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Registry {
    by_name: FastMap<Arc<str>, Arc<Registration>>,
    /// In order of name, so what's worked out from them is the same from run to run.
    list: Vec<Arc<Registration>>,
}

impl Registry {
    pub(crate) fn for_sheets(
        sheets: &[crate::style::StyleSheet],
        media: &crate::style::media::Matches,
        layers: &crate::style::layers::LayerOrder,
        host: &[Arc<Registration>],
    ) -> Arc<Registry> {
        if host.is_empty() && sheets.iter().all(|s| s.properties.is_empty()) {
            return Arc::default();
        }
        let mut winners: FastMap<Arc<str>, (_, Arc<Registration>)> = FastMap::default();
        for (si, sheet) in sheets.iter().enumerate() {
            for rule in &sheet.properties {
                if !media.active(si, rule.media) {
                    continue;
                }
                let priority = (sheet.origin, layers.placement(si, rule.layer));
                let r = &rule.registration;
                if winners.get(&r.name).is_none_or(|(old, _)| priority >= *old) {
                    winners.insert(r.name.clone(), (priority, r.clone()));
                }
            }
        }
        let mut by_name: FastMap<Arc<str>, Arc<Registration>> =
            winners.into_iter().map(|(name, (_, r))| (name, r)).collect();
        // A host's registration wins over the sheets', as `CSS.registerProperty()` does.
        for r in host {
            by_name.insert(r.name.clone(), r.clone());
        }
        let mut list: Vec<_> = by_name.values().cloned().collect();
        list.order_by(|a, b| a.name.cmp(&b.name));
        Arc::new(Registry { by_name, list })
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&Arc<Registration>> {
        if self.list.is_empty() {
            return None;
        }
        self.by_name.get(name)
    }

    /// In order of name.
    pub fn iter(&self) -> impl Iterator<Item = &Arc<Registration>> {
        self.list.iter()
    }

    /// Whether custom properties `custom`, inherited from a parent, need registered properties' fixing up in a
    /// child: one is missing (an initial value to add), or one that doesn't inherit has a value not its initial.
    pub(crate) fn needs_fixing(&self, custom: &[(Arc<str>, Arc<str>)]) -> bool {
        self.list.iter().any(|r| {
            let have = custom.iter().rev().find(|(n, _)| *n == r.name).map(|(_, v)| v);
            match have {
                None => r.initial_text.is_some(),
                Some(v) => !r.inherits && r.initial_text.as_ref() != Some(v),
            }
        })
    }
}

/// A registered (or, in a keyframe, unregistered) custom property's value now, of a running transition or
/// animation: what the cascade gives the element in place of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub name: Arc<str>,
    /// As CSS text, computed.
    pub value: Arc<str>,
    /// A transition's, which wins over `!important` declarations; an animation's doesn't.
    pub transition: bool,
}

/// The samples of the elements (and generated boxes) with running transitions and animations of custom
/// properties: what restyles give them, so the declarations that read them with `var()` follow.
pub type Samples = Arc<FastMap<NodeId, Arc<[Sample]>>>;

/// A transition of a registered property on one element.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub node: NodeId,
    pub name: Arc<str>,
    pub from: Value,
    pub to: Value,
    /// Seconds on the document's clock, after any delay.
    pub start: f64,
    pub duration: f32,
    pub easing: Easing,
    /// The attribute that told either value, if one did: neither its value on the way gives a URL.
    pub told: Option<Arc<str>>,
}

impl Track {
    /// How far along it is at `time`: as [`crate::style::transition::Track::progress`].
    pub fn progress(&self, time: f64) -> f32 {
        if time < self.start {
            return 0.0;
        }
        if self.duration <= 0.0 || time >= self.end() {
            return 1.0;
        }
        self.easing.at(((time - self.start) / f64::from(self.duration)) as f32)
    }

    /// Its value at `time`: mixed, or flipped halfway (for values that don't interpolate).
    pub fn at(&self, time: f64) -> Value {
        self.from.mix_or_flip(&self.to, self.progress(time))
    }

    pub fn end(&self) -> f64 {
        self.start + f64::from(self.duration)
    }
}
