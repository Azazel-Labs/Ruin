//! The cascade: which declarations apply to each element, in which order, and the computed styles they make.
mod calls;
mod cascader;
pub(crate) mod functions;
mod has;
mod highlight;
mod inline_checks;
mod keyframes;
#[doc(hidden)]
use crate::sort::Sort as _;
pub use keyframes::Player;
mod kinds;
mod matching;
mod principal;
mod siblings;
mod states;
mod unboxed;
mod web_bars;
pub use siblings::SiblingRestyle;
#[cfg(feature = "inspect")]
pub mod inspect;
mod registered;
pub(crate) mod resolve;
mod rollback;

use cascader::*;
pub(crate) use functions::check_light_dark;
pub use highlight::{HighlightKind, HighlightStyle, highlight_styles};
pub(crate) use resolve::*;

use crate::hash::{FastHasher, FastMap, FastSet, Few, SlimMap};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use crate::dom::{Atom, Atoms, Diagnostic, Namespace, NodeId, NodeKind, SourceId, Tree};

use crate::style::computed::{
    ComputedStyle, Content, ContentVisibility, DecorationLines, Display, Float, Generated, Language, Unanchors,
    affects_layout,
};
use crate::style::props::{self, Decl};
use crate::style::selector::{MatchAtoms, PseudoElement, Selector, SubjectKey, matches_indexed, matches_scoped};
use crate::style::sheet::{Declaration, InlineScratch, Moment, Origin, StyleSheet, decl_error, parse_inline_into};
use crate::style::token::{Tok, tokenize};
use crate::style::values::Root;

/// A matched rule's index keeps the [`PseudoElement`] its selector styles above this bit.
const KIND_SHIFT: u32 = 27;
const RULE_BITS: u32 = (1 << KIND_SHIFT) - 1;
/// The kinds of rule that are for scroll buttons, markers and their groups.
const PARTS: std::ops::Range<u32> =
    PseudoElement::ScrollMarkerGroup as u32..PseudoElement::ScrollButtonBlockEnd as u32 + 1;

/// Where a rule's selector is, plus what orders it.
#[derive(Clone, Copy, Debug)]
struct Entry {
    sheet: u32,
    rule: u32,
    selector: u32,
    /// (origin, specificity, source order), compared as a tuple.
    key: (u8, u32, u32),
}

/// Keep a single selector with its name. When another follows, start with the same room as
/// a plain rule list, so a class with normal, hover and active rules allocates only once.
fn add_named(entries: &mut Few<Entry>, entry: Entry) {
    match entries {
        Few::Empty => *entries = Few::One(entry),
        Few::One(first) => {
            let mut rules = Vec::with_capacity(4);
            rules.extend([*first, entry]);
            *entries = Few::Many(rules);
        }
        Few::Many(rules) => rules.push(entry),
    }
}

/// Where a matched rule goes among the others: its origin and specificity, then how near its scope's root is.
type Place = ((u8, u32), std::cmp::Reverse<u32>);

/// The rules of a document's sheets, bucketed by their subject's most selective part, so an element tests only the
/// rules that could match it.
#[derive(Clone, Debug)]
pub struct RuleIndex {
    media: crate::style::media::Matches,
    layers: crate::style::layers::LayerOrder,
    counter_styles: Arc<crate::style::counters::named::Registry>,
    font_rules: Arc<crate::style::font_rules::FontRules>,
    /// The registered custom properties in effect (`@property`, and the host's).
    properties: Arc<crate::style::property::Registry>,
    /// The `@function`s in effect.
    functions: Arc<crate::style::function::Functions>,
    /// The host's registrations ([`RuleIndex::set_registered`]), kept through media rebuilds.
    host_properties: Arc<[Arc<crate::style::property::Registration>]>,
    /// A name often picks just one rule, especially in a sheet of utility classes. Keep it with the name.
    by_id: FastMap<Atom, Few<Entry>>,
    by_class: FastMap<Atom, Few<Entry>>,
    by_tag: FastMap<Atom, Vec<Entry>>,
    by_attr: FastMap<Atom, Vec<Entry>>,
    universal: Vec<Entry>,
    /// The rules in `@starting-style`, which an element that starts being rendered matches too, for what it was
    /// before.
    starting: Vec<Entry>,
    /// The rules for `::selection` and each other kind of highlight, matched for the elements that highlighted text is
    /// in ([`highlight_styles`]).
    highlights: Vec<(HighlightKind, Vec<Entry>)>,
    /// The rules for the parts of scroll bars, on a page of the web's: matched for its scroll containers.
    scrollbars: Vec<Entry>,
    /// Whether the page is one of the web's ([`RuleIndex::on_web`]).
    web: bool,
    /// The user agent's rules for scroll buttons and markers, for every element: tried only for one that an
    /// author's rule gives such a box.
    parts: Vec<Entry>,
    /// Those in `@-ruin-exit-style`, matched only for one that's leaving.
    exiting: Vec<Entry>,
    /// What the elements they're for have one of, and whether one of them says nothing of the kind.
    exit_keys: Vec<SubjectKey>,
    exits_any: bool,
    /// What selectors test in compounds other than their subject (`.dark p` tests `dark` there): a change to
    /// one of these on an element can change its descendants' styles.
    ancestor_classes: FastSet<Atom>,
    ancestor_ids: FastSet<Atom>,
    ancestor_attrs: FastSet<Atom>,
    ancestor_states: bool,
    /// The same of states, told apart, and by which elements they're tested on.
    states: states::StateIndex,
    sibling_features: SlimMap<Feature, SiblingRestyle>,
    /// Whether any selector tests where an element is among its siblings (`:first-child` and the like), and
    /// whether one tests it of an element's ancestor (`li:nth-child(odd) span`) rather than of the element.
    positional: bool,
    positional_ancestors: bool,
    /// Whether a selector tests `:empty`, which a child added or removed, or text emptied or filled, can change.
    reads_children: bool,
    /// Whether one tests what's in a form (`:default`, `:valid`, `:invalid`; see [`crate::style::selector::Pseudo::reads_form`]).
    reads_forms: bool,
    /// What `:has()` arguments test and the compounds they're written on.
    has: has::HasIndex,
    /// Whether a rule in effect is in an `@container` group.
    container_queries: bool,
    /// Whether a sheet has an `@scope`, or is a component's.
    scoped: bool,
    /// Whether one of those groups has a scroll-state query.
    scroll_queries: bool,
    /// Whether an active sheet has a length in a container unit.
    container_units: bool,
    /// The query containers of the last layout, which `@container` groups are evaluated against.
    containers: crate::style::container::Containers,
    /// Tells this index, as it is, from any other and from itself as it was: what a restyle keeps for the next
    /// (styles made to share) is of the rules and environment it was made with (see `Scratch::epoch`).
    generation: u64,
}

/// Whether what `env()`, `light-dark()`, `AccentColor` and `image-set()` read differs between two environments: the
/// variables, the preferred color scheme, the system's accent color or the screen's density.
pub fn environment_differs(a: &crate::style::media::Environment, b: &crate::style::media::Environment) -> bool {
    a.variables != b.variables
        || a.preferences.color_scheme != b.preferences.color_scheme
        || a.accent != b.accent
        || a.resolution != b.resolution
}

/// The next [`RuleIndex::generation`]: never 0, and never one before, in any index.
fn next_generation() -> u64 {
    static NEXT: crate::atomic::AtomicU64 = crate::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Default for RuleIndex {
    fn default() -> Self {
        let media = crate::style::media::Matches::default();
        let layers = crate::style::layers::LayerOrder::default();
        Self {
            counter_styles: crate::style::counters::named::Registry::for_sheets(&[], &media, &layers),
            font_rules: crate::style::font_rules::FontRules::for_sheets(&[], &media, &layers),
            properties: Arc::default(),
            functions: Arc::default(),
            host_properties: Arc::from([]),
            web: false,
            media,
            layers,
            by_id: FastMap::default(),
            by_class: FastMap::default(),
            by_tag: FastMap::default(),
            by_attr: FastMap::default(),
            universal: Vec::new(),
            starting: Vec::new(),
            highlights: Vec::new(),
            scrollbars: Vec::new(),
            parts: Vec::new(),
            exiting: Vec::new(),
            exit_keys: Vec::new(),
            exits_any: false,
            ancestor_classes: FastSet::default(),
            ancestor_ids: FastSet::default(),
            ancestor_attrs: FastSet::default(),
            ancestor_states: false,
            states: states::StateIndex::default(),
            sibling_features: SlimMap::default(),
            positional: false,
            positional_ancestors: false,
            reads_children: false,
            reads_forms: false,
            has: has::HasIndex::default(),
            container_queries: false,
            scoped: false,
            scroll_queries: false,
            container_units: false,
            containers: crate::style::container::Containers::default(),
            generation: next_generation(),
        }
    }
}

/// Something about an element that changed, for [`RuleIndex::affects_descendants`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feature {
    Class(Atom),
    Id(Atom),
    Attr(Atom),
    /// Any state. [`RuleIndex::state_reach`] tells them apart.
    State,
}

impl RuleIndex {
    /// The winning named keyframes, using the sheets this index was built from.
    pub fn keyframes<'a>(
        &self,
        sheets: &'a [StyleSheet],
        name: &str,
    ) -> Option<&'a crate::style::animation::Keyframes> {
        self.layers.keyframes(sheets, name)
    }

    /// Build for the host environment (or a viewport tuple with default preferences).
    /// Refresh after viewport or preference changes; its viewport must match the cascade.
    pub fn new(sheets: &[StyleSheet], environment: impl Into<crate::style::media::Environment>) -> RuleIndex {
        Self::with_media(sheets, crate::style::media::Matches::new(sheets, environment.into()))
    }

    /// For a page of the web's or not ([`Place::on_web`](crate::style::Place::on_web)): how its `style` attributes are read.
    #[doc(hidden)]
    pub fn on_web(mut self, web: bool) -> RuleIndex {
        self.web = web;
        self
    }

    /// Rebuild only when a sheet or media group's active state changes. Sheet contents/order must be unchanged;
    /// after editing only sheet conditions, call `invalidate_media` first.
    /// True requires restyling the document and refreshing named animation tracks.
    /// Values that read `env()`, `light-dark()` or the screen's density ([`Styles::reads_environment`]) are to be
    /// restyled when that changes ([`environment_differs`]), which this doesn't report.
    pub fn update_media(
        &mut self,
        sheets: &[StyleSheet],
        environment: impl Into<crate::style::media::Environment>,
    ) -> bool {
        let environment = environment.into();
        if environment_differs(&self.media.environment(), &environment) {
            // Styles kept to share were made with the old values.
            self.generation = next_generation();
        }
        if !self.media.update(sheets, environment) {
            return false;
        }
        let containers = std::mem::take(&mut self.containers);
        let host = std::mem::replace(&mut self.host_properties, Arc::from([]));
        *self = Self::with_media(sheets, std::mem::take(&mut self.media)).on_web(self.web);
        self.containers = containers;
        self.set_registered(sheets, host);
        true
    }

    /// The host environment the queries were last evaluated in.
    pub fn environment(&self) -> crate::style::media::Environment {
        self.media.environment()
    }

    /// The registered custom properties in effect: each name's winning `@property` rule, or the host's.
    pub fn registry(&self) -> &Arc<crate::style::property::Registry> {
        &self.properties
    }

    /// Registers the host's custom properties (as `CSS.registerProperty()` does), in place of those it registered
    /// before. They win over `@property` rules of the same names. Styles must be computed again after.
    pub fn set_registered(&mut self, sheets: &[StyleSheet], host: Arc<[Arc<crate::style::property::Registration>]>) {
        if (host.is_empty() && self.host_properties.is_empty()) || Arc::ptr_eq(&host, &self.host_properties) {
            return;
        }
        self.host_properties = host;
        self.properties =
            crate::style::property::Registry::for_sheets(sheets, &self.media, &self.layers, &self.host_properties);
        self.generation = next_generation();
    }

    /// Whether a rule in effect is in a group with a scroll-state query.
    #[doc(hidden)]
    pub fn scroll_queries(&self) -> bool {
        self.scroll_queries
    }

    /// Whether any rule in effect is in `@-ruin-exit-style`.
    pub fn exits(&self) -> bool {
        self.exits_any || !self.exit_keys.is_empty()
    }

    /// Whether a rule in effect in `@-ruin-exit-style` may be for `element`, by its tag, id, classes and attributes:
    /// told for each element that's taken out, which mostly have none.
    pub fn may_exit(&self, element: &crate::dom::Element) -> bool {
        self.exits_any
            || self.exit_keys.iter().any(|key| match *key {
                SubjectKey::Id(id) => element.id == Some(id),
                SubjectKey::Class(c) => element.classes.contains(&c),
                SubjectKey::Tag(t) => element.tag == t,
                SubjectKey::Attr(a) => element.attr(a).is_some(),
            })
    }

    /// Whether a rule in effect is in an `@container` group, so that a layout's container sizes are fed back to
    /// styles with [`RuleIndex::set_containers`].
    pub fn container_queries(&self) -> bool {
        self.container_queries
    }

    /// Whether an active sheet has a length in a container unit (`cqw` and so on): see also
    /// [`Styles::container_units`], which `style` attributes set too.
    pub fn container_units(&self) -> bool {
        self.container_units
    }

    /// Takes the query containers a layout left, which styles are matched against from now on, and lists in
    /// `changed`, in order, the containers whose answers to `sheets`' `@container` groups changed since the last
    /// ones (or that became or stopped being containers), and with `units`, those whose sizes container units
    /// are of changed: their subtrees, and they themselves for their pseudo-elements, are to be styled again.
    /// Returns whether there was one.
    pub fn set_containers(
        &mut self,
        sheets: &[StyleSheet],
        next: crate::style::container::Containers,
        units: bool,
        changed: &mut Vec<NodeId>,
    ) -> bool {
        let start = changed.len();
        let mut scratch = Vec::new();
        for (&node, new) in &next {
            let old = self.containers.get(&node);
            if crate::style::container::answers_differ(sheets, old, Some(new), &mut scratch)
                || (units
                    && old.map(crate::style::container::unit_sizes) != Some(crate::style::container::unit_sizes(new)))
            {
                changed.push(node);
            }
        }
        changed.extend(self.containers.keys().filter(|n| !next.contains_key(n)));
        changed[start..].sort_unstable();
        self.containers = next;
        // An element's generated boxes' container units are of its own size, which isn't in what styles are kept
        // to share by.
        if changed.len() > start {
            self.generation = next_generation();
        }
        changed.len() > start
    }

    /// Reevaluate media after replacing a sheet-level condition without changing sheet contents or order.
    /// The next `update_media` compares against the retained active state, even at the same viewport.
    pub fn invalidate_media(&mut self) {
        self.media.invalidate();
    }

    fn with_media(sheets: &[StyleSheet], media: crate::style::media::Matches) -> RuleIndex {
        let mut index = RuleIndex {
            layers: crate::style::layers::LayerOrder::new(sheets, &media),
            media,
            ..RuleIndex::default()
        };
        let mut order = 0u32;
        index.counter_styles = crate::style::counters::named::Registry::for_sheets(sheets, &index.media, &index.layers);
        index.font_rules = crate::style::font_rules::FontRules::for_sheets(sheets, &index.media, &index.layers);
        index.properties = crate::style::property::Registry::for_sheets(sheets, &index.media, &index.layers, &[]);
        index.functions = crate::style::function::Functions::for_sheets(sheets, &index.media, &index.layers);
        index.container_queries = index.functions.ask_containers();
        let mut keys = Vec::new();
        for (si, sheet) in sheets.iter().enumerate() {
            // An element that starts or ends a scope, or stops, changes what applies to all that's in it.
            index.scoped |= !sheet.scopes.is_empty() || sheet.component.is_some();
            for scope in &sheet.scopes {
                for sel in scope.start.iter().chain([&scope.end]).flat_map(|list| list.iter()) {
                    index.selector_dependencies(&crate::style::scope::inside(sel));
                }
            }
            let origin = match sheet.origin {
                Origin::UserAgent => 0,
                Origin::User => 1,
                Origin::Author => 2,
            };
            for (ri, rule) in sheet.rules.iter().enumerate() {
                order += 1;
                if !index.media.active(si, rule.media) {
                    continue;
                }
                index.container_queries |= rule.container.is_some();
                let mut group = rule.container;
                while let Some(g) = group.map(|g| &sheet.containers[g as usize]) {
                    index.scroll_queries |= g.query.state;
                    group = g.parent;
                }
                index.container_units |= sheet.container_units;
                for (xi, sel) in rule.selectors.iter().enumerate() {
                    let e = Entry {
                        sheet: si as u32,
                        rule: ri as u32,
                        selector: xi as u32,
                        key: (origin, sel.specificity, order),
                    };
                    if origin == 0 && sel.element.has_state() {
                        index.parts.push(e);
                        continue;
                    }
                    index.selector_dependencies(sel);
                    // None of these is part of an element's style: each is looked at when it's asked about.
                    if rule.moment == Moment::Starting {
                        index.starting.push(e);
                        continue;
                    }
                    if rule.moment == Moment::Exit {
                        index.exiting.push(e);
                        index.exits_any |= !sel.subject().candidate_keys(&mut index.exit_keys);
                        continue;
                    }
                    if let Some(kind) = HighlightKind::of(sel) {
                        match index.highlights.iter_mut().find(|(k, _)| *k == kind) {
                            Some((_, rules)) => rules.push(e),
                            None => index.highlights.push((kind, vec![e])),
                        }
                        continue;
                    }
                    if sel.element == PseudoElement::Scrollbar {
                        index.scrollbars.push(e);
                        continue;
                    }
                    let s = sel.subject();
                    keys.clear();
                    let starts = rule.scope.and_then(|k| sheet.scopes[k as usize].start.as_deref());
                    if !s.candidate_keys(&mut keys)
                        && !starts.is_some_and(|starts| {
                            // What's a scope's root is what starts it.
                            s.is_scope_root() && starts.iter().all(|s| s.subject().candidate_keys(&mut keys))
                        })
                    {
                        index.universal.push(e);
                    } else {
                        for key in &keys {
                            match *key {
                                SubjectKey::Id(id) => add_named(index.by_id.entry(id).or_default(), e),
                                SubjectKey::Class(c) => add_named(index.by_class.entry(c).or_default(), e),
                                SubjectKey::Tag(t) => index.by_tag.entry(t).or_default().push(e),
                                SubjectKey::Attr(a) => index.by_attr.entry(a).or_default().push(e),
                            }
                        }
                    }
                }
            }
        }
        // Looked through as they are: the others are put in order with an element's other candidates.
        for (_, rules) in &mut index.highlights {
            rules.order_by_key(|e| e.key);
        }
        index.scrollbars.order_by_key(|e| e.key);
        index
    }

    /// Whether a change to `feature` on an element can change its descendants' styles through selectors (as
    /// opposed to through inheritance, which [`restyle`] follows anyway).
    pub fn affects_descendants(&self, feature: Feature) -> bool {
        match feature {
            Feature::Class(c) => self.ancestor_classes.contains(&c),
            Feature::Id(i) => self.ancestor_ids.contains(&i),
            Feature::Attr(a) => self.ancestor_attrs.contains(&a),
            Feature::State => self.ancestor_states,
        }
    }

    /// Whether any selector tests where an element is among its siblings, so that adding or removing a child
    /// can change its siblings' styles.
    pub fn positional(&self) -> bool {
        self.positional
    }

    /// Whether a selector tests where an ancestor of the element it styles is among its siblings, so that adding
    /// or removing a child can change styles all through its siblings' subtrees, not only theirs.
    pub fn positional_ancestors(&self) -> bool {
        self.positional_ancestors
    }

    /// Whether a selector tests `:empty`: an element whose children change (one added or removed, a text of
    /// theirs emptied or filled) is then restyled as for a change of [`Feature::State`].
    pub fn reads_children(&self) -> bool {
        self.reads_children
    }

    /// Whether a selector tests what's in a form (`:default`, `:valid`, `:invalid`): a form whose controls
    /// change (one added, removed, made valid or invalid, or no longer validated) is then restyled with what's in
    /// it.
    pub fn reads_forms(&self) -> bool {
        self.reads_forms
    }
}

/// How big an image is by itself, in CSS pixels, as far as it says: a photo has all of it, an SVG file may give one side,
/// or only a shape (its `viewBox`), or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct NaturalSize {
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// Its width for each pixel of its height.
    pub ratio: Option<f32>,
}

impl NaturalSize {
    /// An image `width` by `height`.
    pub fn of(width: f32, height: f32) -> NaturalSize {
        NaturalSize {
            width: Some(width),
            height: Some(height),
            ratio: (width > 0.0 && height > 0.0).then(|| width / height),
        }
    }

    /// The same, with `density` of its pixels for each CSS pixel.
    pub fn at(self, density: f32) -> NaturalSize {
        NaturalSize {
            width: self.width.map(|w| w / density),
            height: self.height.map(|h| h / density),
            ratio: self.ratio,
        }
    }

    /// How big it is where one side is `width` or `height`, if given, in `room`: a side that isn't keeps its shape, or
    /// else is as the image says, or the room's. With neither side it's its own size, and one that says only its shape
    /// is as big as fits.
    pub fn sized(self, width: Option<f32>, height: Option<f32>, room: (f32, f32)) -> (f32, f32) {
        match (width, height) {
            (Some(w), Some(h)) => (w, h),
            (Some(w), None) => (w, self.ratio.map(|r| w / r).or(self.height).unwrap_or(room.1)),
            (None, Some(h)) => (self.ratio.map(|r| h * r).or(self.width).unwrap_or(room.0), h),
            (None, None) if self.width.is_some() || self.height.is_some() => {
                let w = self.width.or_else(|| Some(self.height? * self.ratio?));
                let h = self.height.or_else(|| Some(self.width? / self.ratio?));
                (w.unwrap_or(room.0), h.unwrap_or(room.1))
            }
            (None, None) => self.fitted(false, room),
        }
    }

    /// As big as fits in `room`, or if it `covers` it, as small as leaves none of it bare: all of it, for one with no
    /// shape to keep.
    pub fn fitted(self, covers: bool, room: (f32, f32)) -> (f32, f32) {
        let Some(ratio) = self.ratio else { return room };
        let (w, h) = (room.1 * ratio, room.0 / ratio);
        if (w > room.0) == covers {
            (w, room.1)
        } else {
            (room.0, h)
        }
    }
}

/// How many elements deep a page goes: what's in elements deeper than that isn't styled or shown, with a warning. Laying
/// out and painting go a call deeper for each, so there has to be an end to it. It's as deep as browsers' parsers go.
/// On the web there's no thread with a larger stack to go down on (see `with_room_for` in `ruin-layout`'s `jobs`), so
/// it's less.
#[doc(hidden)]
pub const MAX_DEPTH: usize = if cfg!(target_family = "wasm") { 128 } else { 512 };

/// The computed styles of a document's elements, indexed by node slot.
#[derive(Clone, Debug, Default)]
pub struct Styles {
    /// Each node slot's style in `slab`, or [`NO_STYLE`].
    by_slot: Vec<u32>,
    /// The styles elements hold: elements that share one hold the same. An entry nothing holds (`refs` 0, in
    /// `free`) keeps its old style until a new one is moved in.
    slab: Vec<ComputedStyle>,
    /// How many hold each style in `slab`: elements, and what a restyle keeps to share or compare. Counted
    /// plainly: a restyle of thousands of elements takes and lets go of a style for each.
    refs: Vec<u32>,
    /// What few of the styles in `slab` do, a bit for each: [`COUNTED`] and [`REPLACES`]. Worked out once as a style is
    /// added rather than read from it for every element that holds it.
    rare: Vec<u8>,
    /// Whether any style in `slab` ever did, so that a page with none asks no further.
    replacing: bool,
    free: Vec<u32>,
    /// The style the outermost elements inherit from, made once.
    document: Option<StyleId>,
    /// The root element and the style it computed to, while its slot has one that flows as its `body` does (see
    /// `cascade/principal.rs`).
    computed_root: Option<(NodeId, StyleId)>,
    /// The root element's font size and line height, which `rem` and `rlh` are of.
    pub root: Root,
    /// Whether any computed value depends on the viewport's size (a font size or line height in `vw` or `vh`),
    /// so a resize must restyle.
    pub viewport_dependent: bool,
    /// Whether a value read `env()` or `light-dark()`, so that the host changing its environment variables or
    /// preferred color scheme must restyle. Once set, it stays.
    pub reads_environment: bool,
    /// Whether a sheet or a `style` attribute has a length in a container unit (`cqw` and so on), so that the
    /// styles of what's in a container that resized must be made again. Once set, it stays.
    pub container_units: bool,
    /// Whether a computed value is of where its element is among its siblings (`sibling-index()`,
    /// `sibling-count()`), so that adding, removing or moving a child must restyle its siblings. Once set, it
    /// stays.
    pub tree_counting: bool,
    /// Whether an element has `display: contents`, so that what's in it is laid out in the one around it (see
    /// [`Styles::laid_in`]). Once set, it stays.
    pub contents: bool,
    /// Whether a style has a `content-visibility` other than `visible`, so that content may be left out of layout.
    /// Once set, it stays.
    pub skipping: bool,
    /// Whether a style is a query container's, so that what a layout left has any to look for. Once set, it stays.
    pub containing: bool,
    /// How deep the elements styled are in each other, at most: what calls itself for each level they are goes by it to
    /// have the stack it needs. It's as deep as they ever were, since they were last styled whole.
    #[doc(hidden)]
    pub deepest: u16,
    /// Which content is left out of layout and paint: the document decides it, and layout reads it (see
    /// [`Skips`](crate::style::computed::Skips)).
    pub skips: crate::style::computed::Skips,
    /// What restyles changed of elements that have transitions (before or after): each element and its
    /// animatable values before, for the caller to start transitions from. Restyles add to it; the caller takes
    /// them.
    pub transition_from: Vec<(NodeId, crate::style::transition::AnimatedValues)>,
    /// The values of the elements' running layout transitions and animations at the document's time, which layout
    /// reads in place of these styles' (see [`crate::style::transition::LayoutSamples`]). Restyles leave them; the
    /// document samples them again before each layout.
    pub layout_samples: crate::style::transition::LayoutSamples,
    /// Replaced elements' natural sizes in CSS pixels (an `img`'s image), set by whoever loads what they show:
    /// layout sizes them by these where CSS and their attributes leave it to them.
    pub natural_sizes: FastMap<NodeId, NaturalSize>,
    /// The elements styled with `::before` or `::after` boxes ([`ComputedStyle::generated`]) since the caller
    /// last took them: what makes the boxes takes them and gives each its style with [`Styles::set_own`].
    pub generated: Vec<NodeId>,
    /// The elements and generated boxes styled with an image in their place ([`Content::replacement`]) since the caller
    /// last took them, some more than once: what lays them out needs their images' sizes in `natural_sizes`.
    pub replaced: Vec<NodeId>,
    contextual: FastSet<NodeId>,
    /// Which node slots may have a node in `contextual` (bit `slot % 64` of word `slot / 64`): almost no element
    /// is, and every restyle sets thousands, so most never touch the set.
    contextual_slots: Vec<u64>,
    /// Diagnostics already reported, so restyling doesn't report them again.
    seen: FastSet<(SourceId, u32, &'static str)>,
    /// The values of running transitions and animations of custom properties at the document's time, by
    /// element (or generated box): restyles give them to the elements in place of their own (see
    /// [`crate::style::property::Sample`]). The document sets them before each restyle.
    pub custom_samples: crate::style::property::Samples,
    /// The `style` attributes a program changes the numbers of, as they were read. One counts while its text is what
    /// the element's attribute says.
    #[doc(hidden)]
    pub read_styles: FastMap<NodeId, crate::style::ReadStyle>,
    /// Whether restyles leave an element that goes to `display: none` shown, where its `transition` has it stay until
    /// the end: the caller starts that from `transition_from`, and has it in `custom_samples` from then on.
    pub leaving: bool,
    /// What a restyle keeps for the next.
    scratch: Scratch,
}

/// What restyling keeps from one restyle to the next, so a steady one allocates next to nothing: its lists, and
/// the work of resolving `var()`s, which elements share across restyles as well as within one.
#[derive(Clone, Debug, Default)]
struct Scratch {
    candidates: Vec<Entry>,
    matched: Vec<(u32, u32)>,
    /// What evaluating `@container` queries keeps its partial answers in.
    truths: Vec<crate::style::media::Truth>,
    /// Each element's matched rules as of its last match, by node slot: the element, and the set's index in
    /// `matched_sets`. An element restyled only because its parent's style changed matches as it did, and
    /// reuses them.
    matched_of: Vec<Option<Matched>>,
    /// The different sets of matched rules elements have had, each once, and the index of each.
    matched_sets: Vec<Box<[(u32, u32)]>>,
    matched_ids: FastMap<Box<[(u32, u32)]>, u32>,
    /// What elements of the same tag and classes may match.
    kinds: kinds::Kinds,
    /// The room for an element's declarations, which it holds none of between elements.
    declared: Vec<Declared<'static>>,
    resolved: Vec<rollback::ScopedDecl>,
    /// An element's inline declarations, and the lists parsing them reuses.
    inline: Vec<Declaration>,
    inline_scratch: InlineScratch,
    /// Elements to style: each with whether its subtree is styled whatever its style does, and whether it's
    /// matched again (or reuses its matched rules).
    stack: Vec<(NodeId, bool, bool, u16)>,
    roots: Vec<RestyleRoot>,
    svg_tags: Vec<Atom>,
    presentation: Vec<(Atom, &'static str)>,
    /// The atoms of the names the cascade looks for, `svg_tags` and `presentation` with them, found when the
    /// table had `len` names.
    known: Option<KnownAtoms>,
    /// See [`Work`].
    vars: SlimMap<VarKey, Resolved>,
    /// Whether one of `vars` was worked out with an `if()` or an `@function`, whose answers are of the rules and the
    /// environment: they're kept as long as `epoch` is.
    called: bool,
    /// The `env()` variables `vars` were resolved with.
    variables: crate::style::media::Variables,
    /// The system's accent color they were resolved with.
    accent: crate::style::media::SystemAccent,
    /// Every set of custom properties an element has had, so an element that's back to a set it had (a theme
    /// toggled back) shares it, and its `var()`s are already resolved for it.
    customs: FastSet<CustomProperties>,
    custom: Vec<(Arc<str>, Arc<str>)>,
    /// The last inherited set of custom properties checked for registered properties' fixing up, and whether
    /// it needs it (see [`crate::style::property::Registry`]). Cleared with each run: the registry may be another.
    fixing: Option<(CustomProperties, bool)>,
    /// Styles made, to share with the elements that would make the same one, in sets of [`SHARED_WAYS`] by hash:
    /// kept from restyle to restyle while elements hold them and the rules and viewport are those they were made
    /// with (`epoch`), so an element going back and forth between two styles, as a hovered button does, makes
    /// neither again.
    shared: Vec<Shared>,
    /// What `shared` and `diffed` were kept with: the rule index's [`RuleIndex::generation`] and the viewport's
    /// size, bit for bit.
    epoch: (u64, [u32; 2]),
    /// Counts lookups in `shared`, to tell which style in a set was used longest ago.
    shared_clock: u64,
    /// The last few changes from one held style to a shared one (see [`Cascader::diff`]), kept as `shared` is.
    diffed: Vec<Diffed>,
    /// The entry in `diffed` to replace next.
    diffed_next: usize,
    /// Makes every style anew, for the tests to compare sharing with.
    no_share: bool,
    /// The scopes elements are in, found this run.
    scopes: crate::style::scope::Memo,
    /// The places of the rules in `matched`, when the page has an `@scope`.
    nearness: Vec<Place>,
    /// Elements' places among their siblings found this run, for `sibling-index()` and `sibling-count()`.
    siblings: crate::style::calc::tree::Memo,
    /// The style [`Cascader::styled`] last made, until it's stored: kept here rather than returned, so the
    /// many elements that share a style never move one around (see [`Styled`]).
    fresh: Option<ComputedStyle>,
    /// How many styles were made, not shared, for the tests.
    #[cfg(test)]
    made: usize,
}

/// A style an element made from its parent's and the rules it matched: another element with the same parent
/// style matching the same rules makes the same style, so it takes this one instead. The parent's style is held,
/// so its id, in the key, can't be another's while this lasts.
#[derive(Clone, Debug, Default)]
struct Shared {
    hash: u64,
    parent: Option<StyleId>,
    root: (u32, u32),
    /// The matched rules' set in `Scratch::matched_sets`, or [`NO_SET`] for rules kept in `matched` instead.
    set: u32,
    matched: Vec<(u32, u32)>,
    /// The `style` attribute of the element the style was made for, empty without one: elements with the same
    /// inline declarations share a style too.
    inline: String,
    style: Option<StyleId>,
    viewport_dependent: bool,
    /// The size container units are of for the element it was made for.
    cq: (f32, f32),
    /// The index among its siblings and their count of the element it was made for, if a value of its was of
    /// them (`sibling-index()`): only an element in the same place takes it.
    siblings: Option<(u32, u32)>,
    /// When it was last made or shared (see `Scratch::shared_clock`).
    used: u64,
}

/// The atoms of names the cascade looks for (see `Scratch::known`).
#[derive(Clone, Debug)]
struct KnownAtoms {
    style: Atom,
    lang: Atom,
    forms: crate::style::selector::FormAtoms,
    replaced: [Option<Atom>; 3],
    caret: Option<Atom>,
    list_hints: crate::style::lists::hints::Hints,
    /// Tables' attributes, in a document with any.
    table_hints: Option<Arc<crate::style::table_hints::Names>>,
    /// MathML's, in a document with a `math`.
    math: Option<Arc<crate::style::math::Names>>,
    len: usize,
}

/// What an element matched as of its last match (see `Scratch::matched_of`).
#[derive(Clone, Copy, Debug)]
struct Matched {
    /// The slot is the index in `matched_of`. A replacement in that slot must match again.
    generation: std::num::NonZeroU32,
    /// Its set's index in `Scratch::matched_sets`.
    set: u16,
    /// Whether it has declarations of its own: a `style` attribute, or an svg element's presentation attributes.
    /// Either changing restyles it as changed itself, so it's matched again.
    own: bool,
}

/// How many different sets of matched rules a document's styles keep (see `Scratch::matched_of`).
const MATCHED_SETS: usize = 4096;
const _: () = assert!(MATCHED_SETS <= u16::MAX as usize + 1);

/// No set of matched rules: more than [`MATCHED_SETS`] were kept.
const NO_SET: u32 = u32::MAX;

/// How many styles restyles keep to share, by the hash of what made them.
const SHARED_SLOTS: usize = 64;

/// A change from an element's old style to a shared one: whether they're the same, and if not, whether the
/// change affects layout. Both styles are held, so their ids can't be others' while this lasts.
#[derive(Clone, Debug)]
struct Diffed {
    old: StyleId,
    new: StyleId,
    differs: Option<Differs>,
}

/// How many such changes restyles remember.
const DIFFED: usize = 8;

/// How many of them a hash may be in: the styles elements alternate between (a card's label, then its button)
/// can share a hash's set without pushing each other out.
const SHARED_WAYS: usize = 4;

/// What [`Cascader::style_of`] made: a new style, in `Scratch::fresh` (and the shared slot it fills, if any), or
/// one an element made before to share. Small, so returning it costs nothing: with the style in it, returning it
/// copied the whole style for every element, shared or not, wherever the compiler didn't inline the return away.
#[derive(Clone, Copy)]
enum Styled {
    Fresh(Option<usize>),
    Shared(StyleId),
}

/// A style in [`Styles`]' slab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StyleId(u32);

/// Of a style: it makes an element take part in counters or quotes (see [`counted`]).
const COUNTED: u8 = 1;

/// Of a style: it replaces what it styles with an image ([`Content::replacement`]).
const REPLACES: u8 = 2;

/// A node slot without a style.
const NO_STYLE: u32 = u32::MAX;

/// How many resolved `var()`s, or sets of custom properties, [`Scratch`] keeps before starting over.
const SCRATCH_VARS: usize = 4096;
const SCRATCH_CUSTOMS: usize = 1024;

impl Styles {
    /// The style of an element; `None` for text, the document, stale ids and anything inside `display: none`.
    #[inline]
    pub fn get(&self, node: NodeId) -> Option<&ComputedStyle> {
        self.id(node).map(|id| self.style(id))
    }

    /// Whether `is` holds for the style of any element, or for one that no element has any more.
    pub fn any(&self, is: impl FnMut(&ComputedStyle) -> bool) -> bool {
        self.slab.iter().any(is)
    }

    /// Whether `is` holds for none of the styles, asked only when `nodes` are many: a theme restyles a whole page, whose
    /// elements share few styles, which are quicker to look through than the elements. False when that isn't sure.
    #[doc(hidden)]
    pub fn none_of_many(&self, nodes: &impl Iterator, is: impl FnMut(&ComputedStyle) -> bool) -> bool {
        nodes.size_hint().1.is_none_or(|n| n > 256) && !self.any(is)
    }

    /// Whether an element may ask the app for a look (`appearance: host(<name>)`): false when none does.
    pub fn any_look(&self) -> bool {
        self.slab.iter().any(|s| s.host_look.is_some())
    }

    /// [`Styles::get`], and a number for the style, the same for every element that shares it.
    #[doc(hidden)]
    #[inline]
    pub fn shared(&self, node: NodeId) -> Option<(u32, &ComputedStyle)> {
        self.id(node).map(|id| (id.0, self.style(id)))
    }

    #[inline]
    fn id(&self, node: NodeId) -> Option<StyleId> {
        let &i = self.by_slot.get(node.index())?;
        (i != NO_STYLE).then_some(StyleId(i))
    }

    #[inline]
    fn style(&self, id: StyleId) -> &ComputedStyle {
        &self.slab[id.0 as usize]
    }

    /// Holds `id` once more.
    fn retain(&mut self, id: StyleId) -> StyleId {
        self.refs[id.0 as usize] += 1;
        id
    }

    /// Lets go of `id` once: held no more, its entry is filled again.
    fn release(&mut self, id: StyleId) {
        let r = &mut self.refs[id.0 as usize];
        *r -= 1;
        if *r == 0 {
            self.free.push(id.0);
        }
    }

    /// Whether an image is in the place of `node`, by its style's `content` ([`Content::replacement`]).
    #[doc(hidden)]
    #[inline]
    pub fn shows_image(&self, node: NodeId) -> bool {
        self.replacing && self.id(node).is_some_and(|s| self.rare[s.0 as usize] & REPLACES != 0)
    }

    /// What `style` does that few do, for `rare`.
    fn rare(&mut self, style: &ComputedStyle) -> u8 {
        let replaces = style.content.replacement().is_some();
        self.replacing |= replaces;
        self.containing |=
            style.container.kind != crate::style::container::ContainerKind::Normal || style.container.scroll;
        (u8::from(counted(style)) * COUNTED) | (u8::from(replaces) * REPLACES)
    }

    /// Stores `style`, held once.
    fn add(&mut self, style: ComputedStyle) -> StyleId {
        self.skipping |= style.content_visibility() != ContentVisibility::Visible;
        let rare = self.rare(&style);
        match self.free.pop() {
            Some(i) => {
                self.rare[i as usize] = rare;
                self.slab[i as usize] = style;
                self.refs[i as usize] = 1;
                StyleId(i)
            }
            None => {
                self.rare.push(rare);
                self.slab.push(style);
                self.refs.push(1);
                StyleId(self.slab.len() as u32 - 1)
            }
        }
    }

    /// Stores `style` as an element's new style: in `old`, its old one, when nothing else holds that, so a restyle
    /// allocates nothing once there are styles to fill.
    fn replace(&mut self, old: Option<StyleId>, style: ComputedStyle) -> StyleId {
        match old {
            Some(id) if self.refs[id.0 as usize] == 1 => {
                self.skipping |= style.content_visibility() != ContentVisibility::Visible;
                self.rare[id.0 as usize] = self.rare(&style);
                self.slab[id.0 as usize] = style;
                id
            }
            Some(id) => {
                self.release(id);
                self.add(style)
            }
            None => self.add(style),
        }
    }

    /// Lets go of the style of node slot `node`, whose node was removed, so the slot has none when it's used
    /// again.
    pub fn forget(&mut self, node: NodeId) {
        self.not_contextual(node);
        if let Some(old) = self.take(node) {
            if self.rare[old.0 as usize] & REPLACES != 0 {
                self.natural_sizes.remove(&node);
            }
            self.release(old);
        }
        if let Some((_, computed)) = self.computed_root.take_if(|(root, _)| *root == node) {
            self.release(computed);
        }
    }

    /// Gives node `node` (a generated box, which the cascade doesn't style) `style`. Returns
    /// how it's different from the style it had; `None` when it isn't.
    pub fn set_own(&mut self, node: NodeId, style: &ComputedStyle) -> Option<Differs> {
        self.contents |= style.display == Display::Contents;
        let old = self.id(node);
        let (id, differs) = match old {
            Some(o) => {
                let differs = Differs::between(self.style(o), style)?;
                (self.replace(old, style.clone()), differs)
            }
            None => (self.add(style.clone()), Differs::RENDERED),
        };
        self.set(node, Some(id));
        self.not_contextual(node);
        Some(differs)
    }

    fn take(&mut self, node: NodeId) -> Option<StyleId> {
        let slot = self.by_slot.get_mut(node.index())?;
        let i = std::mem::replace(slot, NO_STYLE);
        (i != NO_STYLE).then_some(StyleId(i))
    }

    /// Takes `node` out of the elements in counters and quotes, looking in the set only when its slot may be there.
    #[inline(always)]
    fn not_contextual(&mut self, node: NodeId) {
        let bit = 1u64 << (node.index() % 64);
        if self
            .contextual_slots
            .get(node.index() / 64)
            .is_some_and(|w| w & bit != 0)
        {
            self.leave_context(node);
        }
    }

    /// Takes `node`, whose slot may be there, out of the elements in counters and quotes.
    #[cold]
    #[inline(never)]
    fn leave_context(&mut self, node: NodeId) {
        self.contextual_slots[node.index() / 64] &= !(1u64 << (node.index() % 64));
        self.contextual.remove(&node);
    }

    /// Elements that participate in generated counter or quotation evaluation.
    pub fn context_owners(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.contextual.iter().copied()
    }

    fn set(&mut self, node: NodeId, style: Option<StyleId>) {
        let rare = style.map_or(0, |s| self.rare[s.0 as usize]);
        if rare != 0 {
            self.set_rare(node, rare);
        }
        if rare & COUNTED == 0 {
            self.not_contextual(node);
        }
        let i = node.index();
        if i >= self.by_slot.len() {
            self.grow_slots(i + 1);
        }
        self.by_slot[i] = style.map_or(NO_STYLE, |s| s.0);
    }

    /// Notes that `node` has a style that does what `rare` says.
    #[cold]
    #[inline(never)]
    fn set_rare(&mut self, node: NodeId, rare: u8) {
        if rare & COUNTED != 0 {
            let word = node.index() / 64;
            if word >= self.contextual_slots.len() {
                self.contextual_slots.resize(word + 1, 0);
            }
            self.contextual_slots[word] |= 1u64 << (node.index() % 64);
            self.contextual.insert(node);
        }
        if rare & REPLACES != 0 {
            self.replaced.push(node);
        }
    }

    #[cold]
    #[inline(never)]
    fn grow_slots(&mut self, len: usize) {
        self.by_slot.resize(len, NO_STYLE);
    }

    /// The style the outermost elements inherit from.
    fn document(&mut self) -> StyleId {
        match self.document {
            Some(d) => d,
            None => {
                let d = self.add(ComputedStyle::initial());
                self.document = Some(d);
                d
            }
        }
    }
}

/// The element that scroll button, marker group or marker `node` is of, and which of its boxes that is; `None` for any
/// other node.
pub fn scroll_part(tree: &Tree, node: NodeId) -> Option<(NodeId, PseudoElement)> {
    let owner = tree.scroll_part_of(node)?;
    let is = |p: PseudoElement| part_box(tree, owner, p as u32) == Some(node);
    let kinds = [PseudoElement::ScrollMarkerGroup, PseudoElement::ScrollMarker];
    (kinds.into_iter())
        .chain(PseudoElement::SCROLL_BUTTONS)
        .find(|&p| is(p))
        .map(|p| (owner, p))
}

/// Element `node`'s scroll button, marker group or marker that is `pseudo`, once it's made.
pub fn scroll_part_box(tree: &Tree, node: NodeId, pseudo: PseudoElement) -> Option<NodeId> {
    (pseudo.has_state() && pseudo != PseudoElement::ScrollButtons)
        .then(|| part_box(tree, node, pseudo as u32))
        .flatten()
}

/// The box of `node` that rules of `kind` for a scroll button, marker group or marker are for, once it's made.
fn part_box(tree: &Tree, node: NodeId, kind: u32) -> Option<NodeId> {
    use crate::dom::Side;
    if kind == PseudoElement::ScrollMarker as u32 {
        return tree.scroll_marker(node);
    }
    let b = tree.beside(node)?;
    let toward = |side: Side| b.buttons[b.sides.iter().position(|s| *s == side)?];
    match kind {
        k if k == PseudoElement::ScrollMarkerGroup as u32 => b.group,
        k if k == PseudoElement::ScrollButtonUp as u32 => toward(Side::Up),
        k if k == PseudoElement::ScrollButtonRight as u32 => toward(Side::Right),
        k if k == PseudoElement::ScrollButtonDown as u32 => toward(Side::Down),
        k if k == PseudoElement::ScrollButtonLeft as u32 => toward(Side::Left),
        k => PseudoElement::SCROLL_BUTTONS
            .iter()
            .position(|b| *b as u32 == k)
            .and_then(|slot| b.buttons[slot]),
    }
}

/// Whether an element with this style takes part in counters or quotes: it changes a counter, is a list item, or
/// has generated boxes that do or that show one.
fn counted(s: &ComputedStyle) -> bool {
    if s.counters.is_some() || s.display.is_list_item() {
        return true;
    }
    s.generated.as_deref().is_some_and(|g| {
        let scroll = g
            .scroll
            .iter()
            .flat_map(|s| s.buttons.iter().flatten().chain(&s.marker));
        let boxes = g.before.iter().chain(&g.after).chain(&g.marker).chain(scroll);
        boxes.into_iter().any(|p| {
            if p.counters.is_some() || p.display.is_list_item() {
                return true;
            }
            let Content::Parts(parts) = &p.content else {
                return false;
            };
            parts.iter().any(|p| {
                matches!(
                    p,
                    crate::style::computed::ContentPart::Quote(_) | crate::style::computed::ContentPart::Counter(_)
                )
            })
        })
    })
}

/// Everything the cascade reads.
pub struct CascadeInput<'a> {
    pub tree: &'a Tree,
    pub atoms: &'a mut Atoms,
    /// User-agent sheet first, then author sheets in document order.
    pub sheets: &'a [StyleSheet],
    pub index: &'a RuleIndex,
    /// The page the tree came from (for `style` attribute diagnostics).
    pub source: SourceId,
    pub viewport: (f32, f32),
    /// Measures the font a style chooses, for `ex`, `ch`, `cap` and `ic`: asked once for each element whose font,
    /// `writing-mode` or `text-orientation` isn't its parent's. With none, they're
    /// [`FontUnits::DEFAULT`](crate::style::values::FontUnits::DEFAULT).
    pub fonts: Option<&'a mut MeasureFont<'a>>,
}

/// See [`CascadeInput::fonts`].
pub type MeasureFont<'a> = dyn FnMut(&ComputedStyle) -> crate::style::values::FontUnits + 'a;

/// An element whose style changed in [`restyle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleChange {
    pub node: NodeId,
    /// Whether layout has to take it in: it [`affects_layout`], or the element started or stopped being rendered.
    pub layout: bool,
    /// Whether only its colors changed ([`only_colors_differ`](crate::style::only_colors_differ)), so paint can rewrite
    /// them in place. Never with `layout`.
    pub recolor: bool,
    /// Whether scroll anchoring is to leave what it moved.
    pub unanchors: Unanchors,
}

impl StyleChange {
    /// `node` started or stopped being rendered.
    pub fn rendered(node: NodeId) -> StyleChange {
        StyleChange::of(node, Differs::RENDERED)
    }

    /// `node`'s style changed as `differs` says.
    pub fn of(node: NodeId, differs: Differs) -> StyleChange {
        let Differs {
            layout,
            recolor,
            unanchors,
        } = differs;
        StyleChange {
            node,
            layout,
            recolor,
            unanchors,
        }
    }
}

/// How two styles differ, as a [`StyleChange`] tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Differs {
    pub layout: bool,
    pub recolor: bool,
    pub unanchors: Unanchors,
}

impl Differs {
    /// There's a style only before, or only after.
    pub const RENDERED: Differs = Differs {
        layout: true,
        recolor: false,
        unanchors: Unanchors::Nothing,
    };

    /// How `new` differs from `old`; `None` when it doesn't.
    pub fn between(old: &ComputedStyle, new: &ComputedStyle) -> Option<Differs> {
        if old == new {
            return None;
        }
        let layout = affects_layout(old, new);
        Some(Differs {
            layout,
            recolor: !layout && crate::style::only_colors_differ(old, new),
            unanchors: Unanchors::of(old, new),
        })
    }
}

/// Where [`restyle`] starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestyleRoot {
    pub node: NodeId,
    /// Restyle the whole subtree, matching it again, not only the descendants whose inherited values changed
    /// (which match as they did): what a change needs when selectors could test it from an ancestor's position
    /// ([`RuleIndex::affects_descendants`]).
    pub deep: bool,
}

/// Computes every element's style. Diagnostics found only now (values that are invalid once `var()` is substituted,
/// `style` attributes) are appended to `diags`, once each.
pub fn compute(input: CascadeInput<'_>, diags: &mut Vec<Diagnostic>) -> Styles {
    compute_with(
        input,
        diags,
        Scratch::default(),
        crate::style::property::Samples::default(),
    )
}

/// [`compute`], giving the elements in `samples` those values of custom properties (see
/// [`Styles::custom_samples`]).
pub fn compute_sampled(
    input: CascadeInput<'_>,
    samples: crate::style::property::Samples,
    diags: &mut Vec<Diagnostic>,
) -> Styles {
    compute_with(input, diags, Scratch::default(), samples)
}

fn compute_with(
    input: CascadeInput<'_>,
    diags: &mut Vec<Diagnostic>,
    scratch: Scratch,
    custom_samples: crate::style::property::Samples,
) -> Styles {
    let mut styles = Styles {
        by_slot: vec![NO_STYLE; input.tree.capacity()],
        custom_samples,
        ..Styles::default()
    };
    let root = input.tree.root();
    let mut scratch = scratch;
    // The sheets may be new: everything is matched afresh.
    scratch.matched_of.clear();
    scratch.matched_sets.clear();
    scratch.matched_ids.clear();
    scratch.kinds.forget_sets();
    let mut c = Cascader::new(input, scratch);
    let start: Vec<(NodeId, bool)> = c.tree.children(root).map(|n| (n, true)).collect();
    c.run(&mut styles, &start, diags, None);
    styles.root_as_used(c.tree, c.names, None, None);
    styles.scratch = c.scratch;
    styles
}

/// Restyles the subtrees under `roots` after the tree, its states or attributes changed, and returns the elements
/// whose style is different. The rest of `styles` is kept: a change costs work in proportion to the elements it
/// can affect. A subtree is only entered past its root when that's `deep`, or when an element's style changed
/// (its children inherit from it).
pub fn restyle(
    input: CascadeInput<'_>,
    styles: &mut Styles,
    roots: &[RestyleRoot],
    diags: &mut Vec<Diagnostic>,
) -> Vec<StyleChange> {
    let mut changes = Vec::new();
    restyle_into(input, styles, roots, diags, &mut changes);
    changes
}

/// [`restyle`], adding the changes to `changes`, so a caller can keep one list from restyle to restyle.
pub fn restyle_into(
    input: CascadeInput<'_>,
    styles: &mut Styles,
    roots: &[RestyleRoot],
    diags: &mut Vec<Diagnostic>,
    changes: &mut Vec<StyleChange>,
) {
    let mut c = Cascader::new(input, std::mem::take(&mut styles.scratch));
    let was = styles.root_as_computed();
    // Outermost first, so a root inside another's subtree sees its ancestors' new styles.
    let mut sorted = std::mem::take(&mut c.scratch.roots);
    sorted.clear();
    sorted.extend_from_slice(roots);
    sorted.order_by_key(|r| c.tree.ancestors(r.node).count());
    for r in &sorted {
        if c.tree.get(r.node).is_none() {
            continue;
        }
        // A root right in an element that's `display: none`, or anywhere under one, or deeper than elements are
        // styled, is unstyled, as it would be from the start: one that was moved there loses the style it had.
        let parent = c.tree.node(r.node).parent().filter(|&p| p != c.tree.root());
        let deep = c.tree.ancestors(r.node).take(MAX_DEPTH + 1).count() > MAX_DEPTH;
        if deep || parent.is_some_and(|p| styles.get(p).is_none_or(|s| s.display == Display::None)) {
            for d in c.tree.descendants(r.node) {
                if let Some(old) = styles.take(d) {
                    styles.release(old);
                    changes.push(StyleChange::rendered(d));
                }
            }
            continue;
        }
        c.run(styles, &[(r.node, r.deep)], diags, Some(&mut *changes));
    }
    styles.root_as_used(c.tree, c.names, was, Some(changes));
    c.scratch.roots = sorted;
    styles.scratch = c.scratch;
}

/// What element `node`, drawn as `styles` have it, goes to as it's taken out of the page: its style with the rules in
/// `@-ruin-exit-style` too. `None` when none is for it.
pub fn exit_style(
    input: CascadeInput<'_>,
    styles: &mut Styles,
    node: NodeId,
    diags: &mut Vec<Diagnostic>,
) -> Option<ComputedStyle> {
    if !input.tree.element(node).is_some_and(|e| input.index.may_exit(e)) || styles.get(node).is_none() {
        return None;
    }
    let document = styles.document();
    let parent = input
        .tree
        .node(node)
        .parent()
        .and_then(|p| styles.inherited_from(p))
        .unwrap_or(document);
    let mut c = Cascader::new(input, std::mem::take(&mut styles.scratch));
    let style = c.exit_style(node, parent, styles, diags);
    styles.scratch = c.scratch;
    style
}

/// Elements of an svg drawing.
const SVG_ELEMENTS: &[&str] = &[
    "svg",
    "g",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "defs",
    "pattern",
    "lineargradient",
    "radialgradient",
    "stop",
    "clippath",
    "mask",
    "symbol",
    "use",
    "text",
    "tspan",
];

/// SVG's presentation attributes Ruin reads: each sets the CSS property of the same name, below every author
/// rule. One that doesn't parse is ignored, as in SVG.
const PRESENTATION: &[&str] = &[
    "fill",
    "fill-rule",
    "clip-rule",
    "clip-path",
    "mask",
    "mask-type",
    "fill-opacity",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-opacity",
    "stroke-dasharray",
    "stroke-dashoffset",
    "paint-order",
    "marker-start",
    "marker-mid",
    "marker-end",
    "vector-effect",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "x",
    "y",
    "stop-color",
    "stop-opacity",
    "opacity",
    "font-family",
    "font-size",
    "font-weight",
    "font-style",
    "text-anchor",
    "dominant-baseline",
    "transform-origin",
];

#[cfg(test)]
mod tests;
