//! Animated custom properties: transitions of registered ones (`@property`), and keyframe animations of any.
//!
//! The renderers don't draw them. Each update samples them at the clock's time ([`samples`]) and restyles the
//! elements whose samples changed with them (the cascade puts a sample in place of the element's own value), so
//! the declarations that read them with `var()` follow, and so do the descendants that inherit them. Nothing is
//! restyled while nothing animates, and a fresh frame computes its styles with the same samples.

mod shown;

use super::*;
use crate::document::input::TouchControls;
use crate::style::StyleChange;
use crate::style::property::{Item, Registry, Sample, Samples, Track as PropertyTrack, Value};
use crate::style::told;
use crate::style::transition::{AnimatedFont, FontAxes, TransitionBehavior};

/// The values at the clock's time of the running transitions of registered properties (`media.properties`) and
/// of the keyframe animations of custom properties, by element (or generated box). An animation of a property
/// is drawn over a transition of it. `touch` has those its controls show where fingers are with.
pub(crate) fn samples(media: &Media, animating: &animate::Animating, touch: &TouchControls) -> Samples {
    let (tracks, custom) = (&media.properties, animating.custom());
    if tracks.is_empty() && custom.is_empty() && touch.at_rest() {
        return Samples::default();
    }
    let time = media.time;
    let mut by_node: FastMap<NodeId, Vec<Sample>> = FastMap::default();
    // One that ended has the element's own value: it's taken away at this update.
    for t in tracks.iter().filter(|t| time < t.end()) {
        let value = match shown::is(&t.name) {
            true => shown::at(t, time),
            false => Some(t.at(time)),
        };
        let Some(value) = value else { continue };
        by_node.entry(t.node).or_default().push(Sample {
            name: t.name.clone(),
            value: said(t.told.as_deref(), value),
            transition: true,
        });
    }
    // What a touch control is doing, which the page's own animations may still move.
    for (node, list) in touch.samples() {
        by_node.entry(node).or_default().extend(list.iter().cloned());
    }
    // In the order they're named: of several animations of a property, the last with a value now stays.
    for t in custom {
        let Some(value) = t.at(time) else { continue };
        let list = by_node.entry(t.node).or_default();
        list.retain(|s| s.name != t.name);
        list.push(Sample {
            name: t.name.clone(),
            value: said(t.told.as_deref(), value),
            transition: false,
        });
    }
    by_node.retain(|_, list| !list.is_empty());
    if by_node.is_empty() {
        return Samples::default();
    }
    Arc::new(
        by_node
            .into_iter()
            .map(|(node, list)| (node, Arc::from(list)))
            .collect(),
    )
}

/// `value` as a custom property's text, saying which attribute told it, if one did.
fn said(told: Option<&str>, value: Value) -> Arc<str> {
    let text = value.to_css();
    Arc::from(match told {
        Some(by) => told::mark(by, &text),
        None => text,
    })
}

/// Where to restyle from for samples that changed from `old` to `new`: each element whose samples changed, or
/// that owns a generated box whose did. Its descendants are restyled as its new style says (when what they
/// inherit changed).
pub(crate) fn changed(old: &Samples, new: &Samples, tree: &Tree) -> Vec<RestyleRoot> {
    if Arc::ptr_eq(old, new) || (old.is_empty() && new.is_empty()) {
        return Vec::new();
    }
    let mut nodes: Vec<NodeId> = new
        .iter()
        .filter(|(n, s)| old.get(n) != Some(s))
        .map(|(&n, _)| n)
        .chain(old.keys().filter(|n| !new.contains_key(n)).copied())
        .filter(|&n| tree.get(n).is_some())
        .map(|n| animate::event_target(tree, n).0)
        // What's on its way out has the style it was given, which no rule makes again.
        .filter(|&n| tree.element(n).is_some() && !tree.is_leaving(n))
        .collect();
    nodes.sort_unstable();
    nodes.dedup();
    nodes
        .into_iter()
        .map(|node| RestyleRoot { node, deep: false })
        .collect()
}

/// What restyling for new samples reads and changes, besides the styles.
pub(crate) struct Restyle<'a> {
    pub tree: &'a mut Tree,
    pub atoms: &'a mut Atoms,
    pub sheets: &'a [StyleSheet],
    pub index: &'a RuleIndex,
    pub page: SourceId,
    pub viewport: (f32, f32),
    pub context: &'a mut generated::ContextState,
    pub media: &'a Media,
    pub engine: &'a mut TextEngine,
}

impl Restyle<'_> {
    /// Restyles `roots` with `styles`' samples (and the generated boxes of what that changed), appending what
    /// changed to `changes`. A sample's change isn't a change of style that starts transitions: what it would
    /// have started them from is dropped. With `update`, the generated boxes made or taken away are splices and
    /// their texts that changed are pushed to its texts.
    pub fn run(
        self,
        styles: &mut Styles,
        roots: &[RestyleRoot],
        diagnostics: &mut Vec<Diagnostic>,
        changes: &mut Vec<StyleChange>,
        update: Option<(&mut edit::Splices, &mut Vec<NodeId>, bool)>,
    ) {
        profiling::scope!("ruin restyle custom properties");
        if roots.is_empty() {
            return;
        }
        let from = styles.transition_from.len();
        let before = changes.len();
        crate::style::restyle_into(
            CascadeInput {
                tree: self.tree,
                atoms: self.atoms,
                sheets: self.sheets,
                index: self.index,
                source: self.page,
                viewport: self.viewport,
                fonts: Some(&mut |s| self.engine.font_units(s)),
            },
            styles,
            roots,
            diagnostics,
            changes,
        );
        if !styles.generated.is_empty()
            || self.tree.has_generated()
            || self.tree.has_beside()
            || !self.context.is_idle()
        {
            let restyled: Vec<NodeId> = changes[before..].iter().map(|c| c.node).collect();
            let (changed, structural) = match update {
                Some((splices, texts, spliced)) => (
                    Some(generated::Changed {
                        splices,
                        changes,
                        texts,
                    }),
                    spliced,
                ),
                None => (None, false),
            };
            generated::sync(
                self.tree,
                self.atoms,
                styles,
                &restyled,
                changed,
                self.context,
                structural,
                self.media,
            );
        }
        styles.transition_from.truncate(from);
    }
}

/// Whether what `node` is in is drawn, whether or not it is.
fn placed(tree: &Tree, styles: &Styles, node: NodeId) -> bool {
    let parent = tree.get(node).and_then(|n| n.parent());
    parent.is_none_or(|p| rendered(tree, styles, p))
}

/// The value of registered property `name` in custom properties `custom`, computed by its syntax.
fn value_in(
    registration: &crate::style::property::Registration,
    custom: &[(Arc<str>, Arc<str>)],
    ctx: &crate::style::values::LengthCtx,
) -> Option<Value> {
    let (_, text) = custom.iter().rev().find(|(n, _)| *n == registration.name)?;
    registration.syntax.compute(text, Some(ctx)).ok()
}

/// Starts, turns and stops transitions of registered properties after a restyle, as [`transition`] does those of
/// the properties the renderers draw: `from` holds what restyled elements were. Their own values are compared
/// (what they'd have without samples); a transition starts from where a running one is, or from the value the
/// element had. Values that don't interpolate (keywords, a length and a percentage) transition only with
/// `transition-behavior: allow-discrete`, flipping halfway. Tracks that ended, or whose elements left the page
/// or aren't drawn, go.
pub(crate) fn transition(
    media: &mut Media,
    registry: &Registry,
    tree: &Tree,
    styles: &Styles,
    viewport: (f32, f32),
    from: &[(NodeId, AnimatedValues)],
) {
    let time = media.time;
    for (node, was) in from {
        let node = *node;
        let Some(style) = styles.get(node).filter(|_| placed(tree, styles, node)) else {
            continue;
        };
        shown::start(media, node, was, style);
        if style.display == crate::style::computed::Display::None {
            continue;
        }
        for &f in AnimatedFont::ALL {
            font(f, media, node, was, style);
        }
        if !registry.is_empty() {
            let before = was.custom_base.as_ref().unwrap_or(&was.custom);
            let after = style.custom_base.as_ref().unwrap_or(&style.custom);
            // (The tracks of properties that aren't custom are kept or stopped where they're started.)
            let covered = |name: &str| {
                !name.starts_with("--") || style.transitions.as_ref().is_some_and(|t| t.covers_custom(name))
            };
            // A running track whose property no longer transitions stops.
            let lo = media.properties.partition_point(|t| t.node < node);
            let hi = lo + media.properties[lo..].partition_point(|t| t.node == node);
            let kept = media.properties[lo..hi].iter().filter(|t| covered(&t.name)).count();
            if kept < hi - lo {
                media.properties.retain(|t| t.node != node || covered(&t.name));
            }
            if Arc::ptr_eq(before, after) {
                continue;
            }
            let ctx = style.length_ctx(styles.root, viewport);
            for r in registry.iter() {
                let old = before.iter().rev().find(|(n, _)| *n == r.name).map(|(_, v)| v);
                let new = after.iter().rev().find(|(n, _)| *n == r.name).map(|(_, v)| v);
                if old == new {
                    continue;
                }
                let at = media
                    .properties
                    .binary_search_by(|t| (t.node, &*t.name).cmp(&(node, &*r.name)));
                let running = at.ok().map(|k| &media.properties[k]);
                let to = value_in(r, after, &ctx);
                // From where it is: a running transition's value now, or the value the element had (drawn).
                let start = running.map(|t| t.at(time)).or_else(|| value_in(r, &was.custom, &ctx));
                // What it passes through is of all three.
                let drawn = was.custom.iter().rev().find(|(n, _)| *n == r.name).map(|(_, v)| v);
                let told = running.and_then(|t| t.told.clone()).or_else(|| {
                    drawn
                        .into_iter()
                        .chain(old)
                        .chain(new)
                        .find_map(|v| told::by(v))
                        .map(Arc::from)
                });
                let timing = style.transitions.as_ref().and_then(|t| t.of_custom(&r.name));
                let track = match (timing, start, to) {
                    (Some(tm), Some(start), Some(to)) if start != to => {
                        let discrete = tm.behavior == TransitionBehavior::AllowDiscrete;
                        (discrete || start.interpolates(&to)).then(|| {
                            // Going back to where a running transition started takes as long as it took to get
                            // here (CSS's reversing shortening).
                            let factor = match running {
                                Some(t) if t.from == to && time >= t.start => t.progress(time).clamp(0.0, 1.0),
                                _ => 1.0,
                            };
                            let delay = if tm.delay < 0.0 { tm.delay * factor } else { tm.delay };
                            PropertyTrack {
                                node,
                                name: r.name.clone(),
                                from: start,
                                to,
                                start: time + f64::from(delay),
                                duration: tm.duration * factor,
                                easing: tm.easing,
                                told,
                            }
                        })
                    }
                    _ => None,
                };
                match (at, track) {
                    (Ok(k), Some(t)) => media.properties[k] = t,
                    (Err(k), Some(t)) => media.properties.insert(k, t),
                    (Ok(k), None) => {
                        media.properties.remove(k);
                    }
                    (Err(_), None) => {}
                }
            }
        }
    }
    media.properties.retain(|t| {
        time < t.end()
            && (!t.name.starts_with("--") || registry.get(&t.name).is_some())
            && tree.get(t.node).is_some()
            && styles.get(t.node).is_some()
            && match shown::is(&t.name) {
                // One that leaves was styled as gone, where every element was styled afresh: it's yet to have a sample.
                true => placed(tree, styles, t.node),
                false => rendered(tree, styles, t.node),
            }
    });
}

/// Starts, turns or stops element `node`'s transition of the font property `f`, of what was `was`: its own values (what it
/// has without a sample) are compared, as for registered properties.
fn font(f: AnimatedFont, media: &mut Media, node: NodeId, was: &AnimatedValues, style: &ComputedStyle) {
    let time = media.time;
    let at = media
        .properties
        .binary_search_by(|t| (t.node, &*t.name).cmp(&(node, f.name())));
    let transitions = style.transitions.as_ref();
    if !transitions.is_some_and(|t| t.covers_font(f)) {
        if let Ok(k) = at {
            media.properties.remove(k);
        }
        return;
    }
    let (before, to, drawn) = if f == AnimatedFont::Size {
        let px = |v: f32| Value::One(Item::Length(v));
        (
            px(was.font_size_base.unwrap_or(was.font_size)),
            px(style.font_size_base().unwrap_or(style.font_size)),
            px(was.font_size),
        )
    } else {
        let own = style.font_axes_base().map(|a| a.value(f));
        (
            was.font_axes_base.as_ref().unwrap_or(&was.font_axes).value(f),
            own.unwrap_or_else(|| FontAxes::of(style).value(f)),
            was.font_axes.value(f),
        )
    };
    if before == to {
        return;
    }
    let running = at.ok().map(|k| &media.properties[k]);
    // From where it is: a running transition's value now, or the one the element had (drawn).
    let start = running.map_or(drawn, |t| t.at(time));
    let track = transitions
        .and_then(|t| t.of_font(f))
        .filter(|tm| start != to && (tm.behavior == TransitionBehavior::AllowDiscrete || start.interpolates(&to)))
        .map(|tm| {
            // Going back to where a running transition started takes as long as it took to get here.
            let factor = match running {
                Some(t) if t.from == to && time >= t.start => t.progress(time).clamp(0.0, 1.0),
                _ => 1.0,
            };
            let delay = if tm.delay < 0.0 { tm.delay * factor } else { tm.delay };
            PropertyTrack {
                node,
                name: Arc::from(f.name()),
                from: start,
                to,
                start: time + f64::from(delay),
                duration: tm.duration * factor,
                easing: tm.easing,
                told: None,
            }
        });
    match (at, track) {
        (Ok(k), Some(t)) => media.properties[k] = t,
        (Err(k), Some(t)) => media.properties.insert(k, t),
        (Ok(k), None) => {
            media.properties.remove(k);
        }
        (Err(_), None) => {}
    }
}

/// Whether an element takes a custom property's value from its parent, where nothing sets it: `@property`'s `inherits`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Inherits {
    No,
    Yes,
}

ruin_css::when!(Inherits: Yes else No);

/// Why [`Document::register_property`] didn't register a custom property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyError(pub String);

impl std::fmt::Display for PropertyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PropertyError {}

impl Document {
    /// Registers custom property `name` (`--` and all) as an `@property` rule does, and as a page's
    /// `CSS.registerProperty()` does: with `syntax` as the rule's `syntax` descriptor writes it (`"<length>"`,
    /// `"<color>+"`, `"small | large"`, `"*"`), whether it inherits, and its initial value (which every syntax
    /// but `"*"` needs, and which mustn't depend on the element, as `em` does). It wins over `@property` rules
    /// of the same name, and replaces what the host registered as that before. The next update styles the page
    /// anew.
    ///
    /// ```
    /// # use ruin::document::{Document, Inherits, Viewport};
    /// let mut doc = Document::from_html("page", r#"<div id="box" style="width: var(--size)"></div>"#);
    /// doc.register_property("--size", "<length>", Inherits::No, Some("40px")).unwrap();
    /// assert!(doc.register_property("--size", "<length>", Inherits::No, Some("2em")).is_err());
    /// let frame = doc.frame(Viewport { width: 100.0, height: 100.0, auto_height: false });
    /// let div = doc.element_by_id("box").unwrap();
    /// assert_eq!(frame.styles.get(div).unwrap().custom_property("--size"), Some("40px"));
    /// ```
    ///
    /// # Errors
    ///
    /// When `name` isn't a custom property's name, `syntax` doesn't parse (or names a type Ruin doesn't support),
    /// or the initial value is missing, doesn't match the syntax or depends on the element.
    pub fn register_property(
        &mut self,
        name: &str,
        syntax: &str,
        inherits: Inherits,
        initial_value: Option<&str>,
    ) -> Result<(), PropertyError> {
        let inherits = inherits == Inherits::Yes;
        let registration =
            crate::style::property::Registration::new(name, syntax, inherits, initial_value).map_err(PropertyError)?;
        let mut registered: Vec<_> = self
            .registered
            .iter()
            .filter(|r| r.name != registration.name)
            .cloned()
            .collect();
        registered.push(Arc::new(registration));
        self.registered = registered.into();
        if let Some(index) = &mut self.index {
            index.set_registered(&self.sheets, self.registered.clone());
        }
        self.current = None;
        Ok(())
    }
}
