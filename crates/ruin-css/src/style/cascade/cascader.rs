//! The cascader: matching rules to elements, sharing styles between alike elements, and diffing restyles.

use super::rollback::Scope;
use super::*;
use crate::dom::{LETTER, LINE};
use crate::sort::Sort as _;
use crate::style::WEB;
use crate::style::layers::Placement;
use crate::style::only_colors_differ;

/// Matches and cascades one element at a time.
pub(crate) struct Cascader<'a> {
    pub(crate) tree: &'a Tree,
    /// The names of the tree's elements and attributes, for the attributes that values name.
    pub(super) names: &'a Atoms,
    pub(crate) sheets: &'a [StyleSheet],
    pub(crate) index: &'a RuleIndex,
    pub(crate) source: SourceId,
    pub(crate) viewport: (f32, f32),
    /// The host's environment the index was last brought up to date with.
    pub(crate) environment: crate::style::media::Environment,
    pub(crate) ma: MatchAtoms,
    pub(crate) style_attr: Atom,
    /// `lang`, which declares its element's language.
    lang_attr: Atom,
    /// The replaced elements' tags other than svg's (`img`, `canvas`, `lottie`): made inline, each is a box.
    replaced: [Option<Atom>; 3],
    /// A field's caret's tag, `ruin-caret`: its `currentColor` is its field's `caret-color`.
    caret: Option<Atom>,
    list_hints: crate::style::lists::hints::Hints,
    /// Populated once per cascade, only if a stroke URL and a pattern occur together.
    pattern_ids: Option<FastSet<Atom>>,
    /// Tables' attributes, in a document with any.
    table_hints: Option<Arc<crate::style::table_hints::Names>>,
    /// What formulas' elements start from, in a document with any.
    math: Option<Arc<crate::style::math::Names>>,
    /// Its lists: `svg_tags`, the svg elements, whose presentation attributes are declarations (see
    /// [`PRESENTATION`]); `presentation`, the presentation attributes in this document, with their property names;
    /// `matched`, the rules an element matches as (sheet, rule), in cascade order.
    pub(crate) scratch: Scratch,
    /// See [`CascadeInput::fonts`].
    pub(super) fonts: Option<&'a mut MeasureFont<'a>>,
    animation_reverts: bool,
    #[cfg(feature = "inspect")]
    pub(super) trace: Option<inspect::Trace>,
}

impl<'a> Cascader<'a> {
    pub(crate) fn new(input: CascadeInput<'a>, mut scratch: Scratch) -> Cascader<'a> {
        let CascadeInput {
            tree,
            atoms,
            sheets,
            index,
            source,
            viewport,
            fonts,
        } = input;
        // The names looked up are as they were while no name was added to the table.
        let known = match scratch.known.take() {
            Some(k) if k.len == atoms.len() && atoms.name(k.style) == "style" => k,
            _ => {
                scratch.svg_tags.clear();
                if atoms.get("svg").is_some() {
                    scratch
                        .svg_tags
                        .extend(SVG_ELEMENTS.iter().filter_map(|n| atoms.get(n)));
                }
                scratch.presentation.clear();
                scratch
                    .presentation
                    .extend(PRESENTATION.iter().filter_map(|&n| Some((atoms.get(n)?, n))));
                let style = atoms.intern("style");
                let lang = atoms.intern("lang");
                let forms = crate::style::selector::FormAtoms::new(atoms);
                let list_hints = crate::style::lists::hints::Hints::new(atoms);
                KnownAtoms {
                    style,
                    lang,
                    forms,
                    replaced: ["img", "canvas", "lottie"].map(|t| atoms.get(t)),
                    caret: atoms.get("ruin-caret"),
                    list_hints,
                    table_hints: crate::style::table_hints::Names::new(atoms).map(Arc::new),
                    math: crate::style::math::Names::new(atoms).map(Arc::new),
                    len: atoms.len(),
                }
            }
        };
        let (ma, style_attr, lang_attr, replaced, caret, list_hints, table_hints, math) = (
            MatchAtoms::with(known.forms.clone()),
            known.style,
            known.lang,
            known.replaced,
            known.caret,
            known.list_hints,
            known.table_hints.clone(),
            known.math.clone(),
        );
        scratch.known = Some(known);
        scratch.fixing = None;
        scratch.siblings.clear();
        scratch.scopes.clear();
        let environment = index.media.environment();
        // Resolved `env()`s are of the variables they were resolved with, and `AccentColor`s of the accent.
        if scratch.vars.len() > SCRATCH_VARS
            || scratch.customs.len() > SCRATCH_CUSTOMS
            || scratch.variables != environment.variables
            || scratch.accent != environment.accent
        {
            scratch.variables = environment.variables;
            scratch.accent = environment.accent;
            scratch.vars.clear();
            scratch.customs.clear();
        }
        let animation_reverts = sheets
            .iter()
            .flat_map(|s| &s.keyframes)
            .flat_map(|k| &k.frames)
            .flat_map(|f| f.declarations.iter())
            .any(|d| matches!(d.decl, Decl::Wide(_, props::CssWide::Revert) | Decl::Pending { .. }));
        Cascader {
            #[cfg(feature = "inspect")]
            trace: None,
            animation_reverts,
            tree,
            names: atoms,
            pattern_ids: None,
            sheets,
            index,
            source,
            viewport,
            environment,
            ma,
            style_attr,
            lang_attr,
            replaced,
            caret,
            list_hints,
            table_hints,
            math,
            scratch,
            fonts,
        }
    }

    /// Styles the elements in `start` (node, and whether its whole subtree must be restyled), in order, and, in
    /// document order, their descendants as needed. With `changes`, only differences are recorded and unchanged
    /// subtrees are skipped; without, every element is styled.
    pub(crate) fn run(
        &mut self,
        styles: &mut Styles,
        start: &[(NodeId, bool)],
        diags: &mut Vec<Diagnostic>,
        mut changes: Option<&mut Vec<StyleChange>>,
    ) {
        self.check_kept(styles);
        styles.root.density = self.environment.resolution.value();
        let mut stack = std::mem::take(&mut self.scratch.stack);
        stack.clear();
        styles.container_units |= self.index.container_units();
        // What a restyle starts from changed itself, so it's matched again; below it, what's styled whatever its
        // style does is matched again too, and the rest is only restyled for its parent's sake.
        stack.extend(start.iter().rev().map(|&(node, deep)| {
            let level = self.tree.ancestors(node).take(MAX_DEPTH + 1).count() as u16;
            (node, deep, true, level)
        }));
        let document = styles.document();
        while let Some((node, deep, rematch, level)) = stack.pop() {
            let n = self.tree.node(node);
            let NodeKind::Element(_) = &n.kind else { continue };
            // The parent's style is held by the parent while its children are styled.
            let parent = n.parent().and_then(|p| styles.id(p)).unwrap_or(document);
            let is_root = n.parent() == Some(self.tree.root());
            let mut styled = self.style_of(node, parent, rematch, styles, diags);
            if !self.index.exiting.is_empty() {
                styled = self.exiting(node, parent, styled, styles, diags);
            }
            let style = match styled {
                Styled::Fresh(_) => self.scratch.fresh.as_ref().expect("a fresh style"),
                Styled::Shared(id) => styles.style(id),
            };
            let root = is_root.then(|| Root {
                density: styles.root.density,
                font_size: style.font_size,
                line_height: style.lh(),
                units: style.font_units(),
            });
            // What's in an element this deep isn't styled either, as if it were hidden, so nothing that goes down the
            // styled elements goes deeper.
            let bottom = usize::from(level) >= MAX_DEPTH;
            let hidden = style.display == Display::None || bottom;
            let unboxed = style.display == Display::Contents;
            styles.deepest = styles.deepest.max(level);
            if bottom {
                self.too_deep(node, styles, diags);
            }
            if let Some(root) = root {
                styles.root = root;
            }
            let old = styles.take(node);
            let (same, layout, recolor) = match (old, styled) {
                (Some(o), Styled::Shared(id)) => self.diff(styles, o, id),
                (Some(o), Styled::Fresh(_)) => {
                    let style = self.scratch.fresh.as_ref().expect("a fresh style");
                    let o = styles.style(o);
                    let same = o == style;
                    let layout = !same && affects_layout(o, style);
                    (same, layout, !same && !layout && only_colors_differ(o, style))
                }
                (None, _) => (false, true, false),
            };
            // A change of an element with transitions starts them from what it was. One with `transition: none`
            // before and after has none to start, nor any running: they stopped when it changed to `none`.
            if !same
                && changes.is_some()
                && let Some(o) = old
            {
                let new = match styled {
                    Styled::Fresh(_) => self.scratch.fresh.as_ref().expect("a fresh style"),
                    Styled::Shared(id) => styles.style(id),
                };
                let o = styles.style(o);
                let some = |s: &ComputedStyle| s.transitions.as_ref().is_some_and(|t| !t.property.is_empty());
                let from = (o.display != Display::None && (some(o) || some(new)))
                    .then(|| crate::style::transition::AnimatedValues::of(o));
                if let Some(from) = from {
                    styles.transition_from.push((node, from));
                }
            }
            // Children inherit from this element, so they're restyled when it changed; a subtree that was hidden
            // has no styles yet and is styled whole.
            let was_hidden = old.is_none_or(|o| styles.style(o).display == Display::None);
            let new = match styled {
                // A shared style takes the place of an equal one, so the elements share it from now on.
                Styled::Shared(id) => {
                    styles.retain(id);
                    if let Some(o) = old {
                        styles.release(o);
                    }
                    id
                }
                Styled::Fresh(slot) => {
                    let style = self.scratch.fresh.take().expect("a fresh style");
                    let id = if same {
                        old.expect("same as the old style")
                    } else {
                        styles.replace(old, style)
                    };
                    if let Some(slot) = slot {
                        self.scratch.shared[slot].style = Some(styles.retain(id));
                    }
                    id
                }
            };
            styles.set(node, Some(new));
            styles.contents |= unboxed;
            if styles.style(new).generated.is_some() {
                styles.generated.push(node);
            }
            // An element that starts being rendered was nothing before: its transitions start from what
            // `@starting-style` says it was.
            if was_hidden
                && !hidden
                && !self.index.starting.is_empty()
                && styles
                    .style(new)
                    .transitions
                    .as_ref()
                    .is_some_and(|t| !t.property.is_empty())
                && let Some(from) = self.starting_style(node, parent, styles, diags)
            {
                styles.transition_from.push((node, from));
            }
            if let Some(changes) = changes.as_deref_mut() {
                if !same {
                    changes.push(StyleChange { node, layout, recolor });
                }
                if hidden {
                    // Nothing under `display: none` is styled.
                    for d in self.tree.descendants(node).skip(1) {
                        if let Some(old) = styles.take(d) {
                            styles.release(old);
                            changes.push(StyleChange {
                                node: d,
                                layout: true,
                                recolor: false,
                            });
                        }
                    }
                    continue;
                }
                if !(deep || !same) {
                    continue;
                }
                let deep = deep || was_hidden;
                let start = stack.len();
                stack.extend(self.tree.children(node).map(|c| (c, deep, deep, level + 1)));
                stack[start..].reverse();
            } else if !hidden {
                let start = stack.len();
                stack.extend(self.tree.children(node).map(|c| (c, true, true, level + 1)));
                stack[start..].reverse();
            }
        }
        self.scratch.stack = stack;
        self.keep_held(styles);
    }

    /// Warns that what's in `node` isn't shown, if elements are: it's [`MAX_DEPTH`] deep.
    #[cold]
    fn too_deep(&self, node: NodeId, styles: &mut Styles, diags: &mut Vec<Diagnostic>) {
        // Once: a page with one such element often has many.
        if !self.tree.children(node).any(|c| self.tree.element(c).is_some())
            || !styles.seen.insert((self.source, 0, "too-deep"))
        {
            return;
        }
        let n = self.tree.node(node);
        let message =
            format!("this is {MAX_DEPTH} elements deep, the most there can be: the elements in it aren't shown");
        diags.push(
            Diagnostic::warning("too-deep", n.source.unwrap_or(self.source), n.span, message)
                .with_help("put fewer elements inside each other; an end tag may be missing before it"),
        );
    }

    /// Lets go of the styles kept to share or compare from restyles of other rules or another viewport.
    fn check_kept(&mut self, styles: &mut Styles) {
        let (w, h) = self.viewport;
        let epoch = (self.index.generation, [w.to_bits(), h.to_bits()]);
        if self.scratch.epoch != epoch {
            self.let_go(styles, |_, _| true);
            if std::mem::take(&mut self.scratch.called) {
                self.scratch.vars.clear();
            }
            self.scratch.epoch = epoch;
        }
    }

    /// Keeps the styles kept to share or compare that elements still hold, and lets go of the rest, so the next
    /// restyle can fill those that nothing holds in place.
    fn keep_held(&mut self, styles: &mut Styles) {
        self.let_go(styles, |styles, id| styles.refs[id.0 as usize] <= 1);
    }

    /// Lets go of the styles kept to share or compare where `gone` says so of one of them.
    fn let_go(&mut self, styles: &mut Styles, gone: impl Fn(&Styles, StyleId) -> bool) {
        for e in &mut self.scratch.shared {
            if [e.parent, e.style]
                .iter()
                .any(|id| id.is_none_or(|id| gone(styles, id)))
            {
                for id in [e.parent.take(), e.style.take()].into_iter().flatten() {
                    styles.release(id);
                }
            }
        }
        let mut diffed = std::mem::take(&mut self.scratch.diffed);
        diffed.retain(|d| {
            let keep = !gone(styles, d.old) && !gone(styles, d.new);
            if !keep {
                styles.release(d.new);
                styles.release(d.old);
            }
            keep
        });
        self.scratch.diffed = diffed;
        self.scratch.diffed_next = 0;
    }

    /// Whether an element's `old` style is the same as the shared one it now has, and if not, whether the change
    /// affects layout and whether it's only of colors: remembered, since the elements sharing a style mostly had
    /// the same one before it too.
    pub(crate) fn diff(&mut self, styles: &mut Styles, old: StyleId, new: StyleId) -> (bool, bool, bool) {
        if old == new {
            return (true, false, false);
        }
        let s = &mut self.scratch;
        if let Some(d) = s.diffed.iter().find(|d| d.old == old && d.new == new) {
            return (d.same, d.layout, d.recolor);
        }
        let (o, n) = (styles.style(old), styles.style(new));
        let same = o == n;
        let layout = !same && affects_layout(o, n);
        let recolor = !same && !layout && only_colors_differ(o, n);
        let d = Diffed {
            old: styles.retain(old),
            new: styles.retain(new),
            same,
            layout,
            recolor,
        };
        let found = (d.same, d.layout, d.recolor);
        if s.diffed.len() < DIFFED {
            s.diffed.push(d);
        } else {
            let gone = std::mem::replace(&mut s.diffed[s.diffed_next], d);
            styles.release(gone.old);
            styles.release(gone.new);
            s.diffed_next = (s.diffed_next + 1) % DIFFED;
        }
        found
    }

    /// The computed style of one element, given its parent's: one made before when it can share it, else a new
    /// one, with the slot to share it in. Unless it's to be matched again (`rematch`), it reuses the rules it
    /// matched last time.
    pub(crate) fn style_of(
        &mut self,
        node: NodeId,
        parent: StyleId,
        rematch: bool,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Styled {
        let s = &mut self.scratch;
        let reuse = match s.matched_of.get(node.index()) {
            Some(&Some(m)) if !rematch && m.generation == node.generation() => Some(m),
            _ => None,
        };
        // Rules reused are found by their set's index, and copied out only to make a style with.
        let (own, set, copied) = match reuse {
            Some(m) => (m.own, u32::from(m.set), false),
            None => {
                let (own, copied) = self.match_rules(node);
                let set = self.scratch.matched_of[node.index()].map_or(NO_SET, |m| u32::from(m.set));
                (own, set, copied)
            }
        };
        self.styled(node, parent, own, set, copied, styles, diags)
    }

    /// What `node` is before it's first rendered, when a rule in `@starting-style` matches it: its style with those
    /// rules among the others.
    fn starting_style(
        &mut self,
        node: NodeId,
        parent: StyleId,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<crate::style::transition::AnimatedValues> {
        // Most elements have none, and matching all of their rules again costs as much as it did before.
        if !self.matches_any(node, &self.index.starting) {
            return None;
        }
        let own = self.gather(node, Moment::Starting);
        let starting =
            |&(s, r): &(u32, u32)| self.sheets[s as usize].rules[(r & RULE_BITS) as usize].moment == Moment::Starting;
        if !self.scratch.matched.iter().any(starting) {
            return None;
        }
        // Nobody shares it.
        let no_share = std::mem::replace(&mut self.scratch.no_share, true);
        self.styled(node, parent, own, NO_SET, true, styles, diags);
        self.scratch.no_share = no_share;
        let style = self.scratch.fresh.take()?;
        Some(crate::style::transition::AnimatedValues::of(&style))
    }

    /// The page's own language ([`Tree::language`]), which what's outermost in it has without a `lang`.
    fn page_language(&self, node: NodeId) -> Option<&'a str> {
        let tree = self.tree;
        tree.language()
            .filter(|_| tree.node(node).parent() == Some(tree.root()))
    }

    /// Whether HTML attributes of `node`, `element`, are declarations: its language, a list's, or a table's or its cell's.
    fn hinted(&self, node: NodeId, element: &crate::dom::Element) -> bool {
        element.attr(self.lang_attr).is_some()
            || self.page_language(node).is_some()
            || self.list_hints.applies(element)
            || self
                .table_hints
                .as_ref()
                .is_some_and(|t| t.applies(self.tree, node, element))
    }

    /// The style of `node`, just styled as `styled`: with the rules in `@-ruin-exit-style` too while it's on its way to
    /// `display: none`.
    fn exiting(
        &mut self,
        node: NodeId,
        parent: StyleId,
        styled: Styled,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Styled {
        // One with a style of the time shares it with none.
        let Styled::Fresh(None) = styled else { return styled };
        let leaves = |s: &ComputedStyle| s.display_base() == Some(Display::None);
        let Some(before) = self.scratch.fresh.take_if(|s| leaves(s)) else {
            return styled;
        };
        self.scratch.fresh = Some(match self.exit_style(node, parent, styles, diags) {
            Some(mut style) => {
                // It leaves whatever they say, and in no less time.
                if !leaves(&style) {
                    style.stay_as(&before);
                    style.set_own(|o| o.display = Some(Display::None));
                }
                if !style.transitions.as_ref().is_some_and(|t| t.of_display().is_some()) {
                    style.transitions = before.transitions;
                }
                style
            }
            None => before,
        });
        Styled::Fresh(None)
    }

    /// The style of `node` with the rules in `@-ruin-exit-style` too; `None` when none is for it.
    pub(crate) fn exit_style(
        &mut self,
        node: NodeId,
        parent: StyleId,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<ComputedStyle> {
        // Most elements have none, and matching all of their rules again costs as much as it did before.
        if !self.matches_any(node, &self.index.exiting) {
            return None;
        }
        let own = self.gather(node, Moment::Exit);
        let sheets = self.sheets;
        let exits = |&(s, r): &(u32, u32)| {
            sheets[s as usize].rules[(r & RULE_BITS) as usize].moment == Moment::Exit && r >> KIND_SHIFT == 0
        };
        if !self.scratch.matched.iter().any(exits) {
            return None;
        }
        // Nobody shares it.
        let no_share = std::mem::replace(&mut self.scratch.no_share, true);
        self.styled(node, parent, own, NO_SET, true, styles, diags);
        self.scratch.no_share = no_share;
        self.scratch.fresh.take()
    }

    /// Whether an element has declarations of its own (see [`Matched::own`]).
    pub(crate) fn own_declarations(&self, node: NodeId, element: &crate::dom::Element) -> bool {
        let s = &self.scratch;
        (!s.svg_tags.is_empty() && s.svg_tags.contains(&element.tag))
            || element.attr(self.style_attr).is_some()
            || self.hinted(node, element)
            || element.namespace == Namespace::MathMl
    }

    /// Matches an element's rules into `matched`, in cascade order: with those that apply
    /// at `moment` too. Returns whether it has declarations of its own.
    pub(super) fn gather(&mut self, node: NodeId, moment: Moment) -> bool {
        let element = self.tree.element(node).expect("an element");
        self.candidates(element, moment);
        self.match_candidates(node);
        self.own_declarations(node, element)
    }

    /// Finds the rules that `element` may match, in cascade order, into `candidates`: with those that apply at
    /// `moment` too.
    pub(super) fn candidates(&mut self, element: &crate::dom::Element, moment: Moment) {
        let index = self.index;
        let s = &mut self.scratch;
        s.candidates.clear();
        if let Some(id) = element.id
            && let Some(v) = index.by_id.get(&id)
        {
            s.candidates.extend_from_slice(v);
        }
        for c in &element.classes {
            if let Some(v) = index.by_class.get(c) {
                s.candidates.extend_from_slice(v);
            }
        }
        if let Some(v) = index.by_tag.get(&element.tag) {
            s.candidates.extend_from_slice(v);
        }
        for a in element.attrs.iter() {
            if let Some(v) = index.by_attr.get(&a.name) {
                s.candidates.extend_from_slice(v);
            }
        }
        s.candidates.extend_from_slice(&index.universal);
        match moment {
            Moment::Always => {}
            Moment::Starting => s.candidates.extend_from_slice(&index.starting),
            Moment::Exit => s.candidates.extend_from_slice(&index.exiting),
        }
        s.candidates.order_by_key(|e| e.key);
        s.candidates.dedup_by_key(|e| (e.sheet, e.rule, e.selector));
    }

    /// Matches an element's rules, in cascade order, and keeps them for the next restyle. Returns whether it has
    /// declarations of its own, and whether the rules are in `matched` and not only in their set.
    pub(crate) fn match_rules(&mut self, node: NodeId) -> (bool, bool) {
        let element = self.tree.element(node).expect("an element");
        let kind = self.kind_of(element);
        let idle = self.tree.node(node).state == crate::dom::ElementState::default();
        let known = kind.filter(|_| idle).and_then(|k| self.scratch.kinds.kind(k).set);
        let own = match kind {
            Some(k) => {
                if known.is_none() {
                    self.match_kind(node, k, idle);
                }
                self.own_declarations(node, element)
            }
            None => self.gather(node, Moment::Always),
        };
        let (tree, s) = (self.tree, &mut self.scratch);
        // As one of the sets elements have.
        let set = match known {
            Some(set) => Some(set),
            None => s.set_of_matched(),
        };
        if let Some(k) = kind.filter(|_| idle) {
            s.kinds.keep_set(k, set);
        }
        if s.matched_of.len() <= node.index() {
            s.matched_of.resize(tree.capacity().max(node.index() + 1), None);
        }
        s.matched_of[node.index()] = set.map(|set| Matched {
            generation: node.generation(),
            set: set as u16,
            own,
        });
        (own, known.is_none())
    }

    /// The style of one element, given its parent's, its matched rules (set `set` of `matched_sets`, or
    /// [`NO_SET`]; in `matched` too when `copied`, and always without a set) and whether it has declarations of
    /// its own (`own`): only then is the element itself read.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn styled(
        &mut self,
        node: NodeId,
        parent: StyleId,
        own: bool,
        set: u32,
        copied: bool,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Styled {
        let tree = self.tree;
        let element = if own { tree.element(node) } else { None };
        let hinted = element.is_some_and(|e| self.hinted(node, e));
        let s = &mut self.scratch;
        // What else the style comes from: inline declarations, and an svg element's presentation attributes.
        let svg = element.is_some_and(|e| !s.svg_tags.is_empty() && s.svg_tags.contains(&e.tag));
        // An element's own declarations from a `style` attribute alone are part of what a shared style is found
        // by; an svg element's presentation attributes aren't, so it never shares.
        let inline = match element {
            Some(e) if !svg && e.namespace != Namespace::MathMl && !hinted => {
                Some(e.attr(self.style_attr).map_or("", |a| &*a.value))
            }
            Some(_) => None,
            None => Some(""),
        };
        // The size container units are of: what's in a query container reads its size.
        let cq = crate::style::container::units(
            &self.index.containers,
            tree.node(node).parent(),
            styles.style(parent).cq,
        );
        // An element with samples of custom properties (or a generated box of its with them) is styled anew: its
        // style is of the time.
        let sampled = !styles.custom_samples.is_empty()
            && (styles.custom_samples.contains_key(&node)
                || tree.generated(node).iter().flatten().any(|&g| {
                    styles.custom_samples.contains_key(&g)
                        || tree.generated(g)[2].is_some_and(|m| styles.custom_samples.contains_key(&m))
                })
                || PARTS
                    .clone()
                    .any(|k| part_box(tree, node, k).is_some_and(|n| styles.custom_samples.contains_key(&n))));
        // One over the page has a place there of its own.
        let slot = if s.no_share || sampled || tree.top_layer_place(node).is_some() {
            None
        } else if let Some(inline) = inline {
            let mut h = FastHasher::default();
            let pair = |a: u32, b: u32| (u64::from(a) << 32) | u64::from(b);
            // By the set's index when there's one: hashing and comparing it is cheaper than its rules.
            if set == NO_SET {
                s.matched.hash(&mut h);
            }
            h.write_u64(pair(parent.0, set));
            // Most elements have no `style` attribute: they hash as they did before there was one to hash.
            if !inline.is_empty() {
                inline.hash(&mut h);
            }
            let root = (styles.root.font_size.to_bits(), styles.root.line_height.to_bits());
            h.write_u64(pair(root.0, root.1));
            h.write_u64(pair(cq.0.to_bits(), cq.1.to_bits()));
            let hash = h.finish();
            if s.shared.is_empty() {
                s.shared.resize(SHARED_SLOTS, Shared::default());
            }
            s.shared_clock += 1;
            let ways_at = (hash as usize) % (SHARED_SLOTS / SHARED_WAYS) * SHARED_WAYS;
            // A style of an element's place among its siblings is shared only by elements in the same place.
            let place = (styles.tree_counting
                && s.shared[ways_at..ways_at + SHARED_WAYS]
                    .iter()
                    .any(|e| e.hash == hash && e.siblings.is_some()))
            .then(|| s.siblings.of(tree, node));
            let ways = &mut s.shared[ways_at..ways_at + SHARED_WAYS];
            let found = ways.iter_mut().find(|e| {
                e.hash == hash
                    && e.style.is_some()
                    && (e.siblings.is_none() || e.siblings == place)
                    && e.parent == Some(parent)
                    && e.root == root
                    && e.cq == cq
                    && e.set == set
                    && (set != NO_SET || e.matched == s.matched)
                    && e.inline.len() == inline.len()
                    && (inline.is_empty() || e.inline == inline)
            });
            // One on its way out has a style of the time, as one with samples does.
            let leaves = |id: &StyleId| {
                let was = |was| styles.style(*id).leaves_from(styles.style(was));
                styles.leaving && styles.id(node).is_some_and(was)
            };
            // `display: contents` isn't the same for every element.
            let names = self.names;
            let unlike = |id: &StyleId| {
                styles.contents
                    && styles.style(*id).display == Display::Contents
                    && unboxed::computed(tree, names, node, false) != Display::Contents
            };
            if let Some(e) = found.filter(|e| !e.style.as_ref().is_some_and(|id| leaves(id) || unlike(id))) {
                e.used = s.shared_clock;
                if e.viewport_dependent {
                    styles.viewport_dependent = true;
                }
                styles.tree_counting |= e.siblings.is_some();
                return Styled::Shared(e.style.expect("a style to share"));
            }
            // This element's style takes the set's emptiest or least recently used slot, once it's made.
            let way = (0..SHARED_WAYS)
                .min_by_key(|&w| ways[w].style.as_ref().map_or(0, |_| ways[w].used))
                .expect("a set has slots");
            let slot = ways_at + way;
            let e = &mut s.shared[slot];
            e.used = s.shared_clock;
            e.hash = hash;
            e.root = root;
            e.cq = cq;
            e.siblings = None;
            e.set = set;
            e.matched.clear();
            if set == NO_SET {
                e.matched.extend_from_slice(&s.matched);
            }
            e.inline.clear();
            e.inline.push_str(inline);
            let gone = [e.parent.replace(parent), e.style.take()];
            styles.retain(parent);
            for id in gone.into_iter().flatten() {
                styles.release(id);
            }
            Some(slot)
        } else {
            None
        };
        if !copied {
            s.matched.clear();
            s.matched.extend_from_slice(&s.matched_sets[set as usize]);
        }
        self.made(node, parent, own, svg, slot, cq, styles, diags)
    }

    /// [`Cascader::styled`], of an element whose style isn't one to share: its matched rules are in `matched`, and it
    /// goes in shared slot `slot`, if any. Apart, as it takes a lot of stack, which most elements needn't touch.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn made(
        &mut self,
        node: NodeId,
        parent: StyleId,
        own: bool,
        svg: bool,
        mut slot: Option<usize>,
        cq: (f32, f32),
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Styled {
        let (tree, sheets) = (self.tree, self.sheets);
        let element = if own { tree.element(node) } else { None };
        let s = &self.scratch;
        let in_svg = !s.svg_tags.is_empty() && tree.element(node).is_some_and(|e| s.svg_tags.contains(&e.tag));
        let in_svg_parent = in_svg
            && tree
                .node(node)
                .parent()
                .and_then(|p| tree.element(p))
                .is_some_and(|e| s.svg_tags.contains(&e.tag));
        let generated_of = |owner: NodeId, kind: u32| -> Option<NodeId> {
            let g = tree.generated(owner);
            match kind {
                k if k == PseudoElement::Before as u32 => g[0],
                k if k == PseudoElement::After as u32 => g[1],
                k if k == PseudoElement::Marker as u32 => g[2],
                k if k == PseudoElement::Backdrop as u32 => g[3],
                k if k == PseudoElement::FirstLetter as u32 => g[LETTER],
                k if k == PseudoElement::FirstLine as u32 => g[LINE],
                k if k == PseudoElement::BeforeMarker as u32 => g[0].and_then(|b| tree.generated(b)[2]),
                k if k == PseudoElement::AfterMarker as u32 => g[1].and_then(|a| tree.generated(a)[2]),
                k => part_box(tree, owner, k),
            }
        };
        let was = styles.id(node).filter(|_| styles.leaving);
        // The parent's style is read while the rest of the store is written.
        let Styles {
            slab,
            seen,
            root: style_root,
            viewport_dependent,
            reads_environment,
            container_units,
            custom_samples,
            read_styles,
            tree_counting,
            ..
        } = styles;
        let samples_of = |node: Option<NodeId>| -> Option<&[crate::style::property::Sample]> {
            if custom_samples.is_empty() {
                return None;
            }
            custom_samples.get(&node?).map(|s| &**s)
        };
        let (parent_style, style_root) = (&slab[parent.0 as usize], *style_root);
        let mut memo = std::mem::take(&mut self.scratch.siblings);
        let mut ctx = Ctx {
            diags,
            seen,
            sheets: self.sheets,
            viewport_dependent: false,
            reads_environment: false,
            own: false,
            called: false,
            media: false,
            reported: false,
            siblings: crate::style::calc::tree::Siblings::new(tree, self.names, node, &mut memo),
        };
        ctx.siblings.pseudo(0);
        let source = tree.node(node).source.unwrap_or(self.source);
        let mut inline_decls = std::mem::take(&mut self.scratch.inline);
        inline_decls.clear();
        let attribute = element.and_then(|e| e.attr(self.style_attr));
        let read = attribute
            .filter(|_| !read_styles.is_empty())
            .and_then(|a| read_styles.get(&node).filter(|r| *r.text() == *a.value));
        if let Some(read) = read {
            *container_units |= read.container_units;
        } else if let Some(a) = attribute {
            let mut found = Vec::new();
            self.scratch.inline_scratch.set_web(self.index.web);
            *container_units |= parse_inline_into(
                &a.value,
                source,
                a.value_span.start,
                &mut found,
                &mut self.scratch.inline_scratch,
                &mut inline_decls,
            );
            found.into_iter().for_each(|d| ctx.report(d));
        }
        let page_language = self.page_language(node);
        let Scratch {
            matched,
            presentation,
            vars,
            resolved,
            declared,
            customs,
            custom,
            fixing,
            called,
            ..
        } = &mut self.scratch;
        let matched = &*matched;
        // The declarations of the rules for the element (kind 0) or for one of its pseudo-elements.
        let layers = &self.index.layers;
        let containers = &self.index.containers;
        let decls_in = |kinds: [u32; 2]| {
            matched
                .iter()
                .enumerate()
                .filter(move |&(_, &(_, r))| kinds.contains(&(r >> KIND_SHIFT)))
                .flat_map(|(at, &(s, r))| {
                    let sheet = &sheets[s as usize];
                    let rule = &sheet.rules[(r & RULE_BITS) as usize];
                    let scope = Scope {
                        origin: sheet.origin,
                        placement: layers.placement(s as usize, rule.layer),
                        rule: at as u32,
                    };
                    rule.declarations.iter().map(move |d| (sheet.source, d, true, scope))
                })
        };
        let decls_of = |kind: u32| decls_in([kind; 2]);
        // SVG presentation attributes are author declarations with lower precedence than author rules.
        // Keep their origin through rollback; applying them directly would make `revert` unable to remove them.
        let mut presentation_decls = Vec::new();
        if let Some(e) = element {
            let own = e.attr(self.lang_attr).map(|a| (&*a.value, a.value_span));
            if let Some((tag, span)) = own.or(page_language.map(|l| (l, crate::dom::Span::default()))) {
                presentation_decls.push(Declaration {
                    decl: Decl::Spacing(props::Spacing::Language(Language::new(tag))),
                    span,
                    important: false,
                });
            }
            self.list_hints.append(e, &mut presentation_decls);
            if let Some(tables) = &self.table_hints {
                tables.append(tree, node, e, &mut presentation_decls);
            }
            if let Some(math) = &self.math {
                math.append(tree, node, e, &mut presentation_decls);
            }
        }
        if let Some(element) = element.filter(|_| svg) {
            for a in element.attrs.iter() {
                if let Some(&(_, name)) = presentation.iter().find(|(n, _)| *n == a.name)
                    && let Ok(decls) = props::parse_presentation(name, &tokenize(&a.value))
                {
                    presentation_decls.extend(decls.into_iter().map(|decl| Declaration {
                        decl,
                        span: a.value_span,
                        important: false,
                    }));
                }
            }
        }
        let decls = || {
            decls_of(0)
                .filter(|d| d.3.origin < Origin::Author)
                .chain(presentation_decls.iter().map(|d| {
                    (
                        source,
                        d,
                        false,
                        Scope {
                            origin: Origin::Author,
                            placement: Placement::Presentation,
                            rule: u32::MAX - 1,
                        },
                    )
                }))
                .chain(decls_of(0).filter(|d| d.3.origin == Origin::Author))
                .chain(read.map_or(&inline_decls, |r| &r.declarations).iter().map(|d| {
                    (
                        source,
                        d,
                        false,
                        Scope {
                            origin: Origin::Author,
                            placement: Placement::Inline,
                            rule: u32::MAX,
                        },
                    )
                }))
        };
        let mut style = ComputedStyle::inherit(parent_style);
        style.cq = cq;
        // A caret is drawn in `currentColor` (the user agent's sheet has it so), which is its field's
        // `caret-color`: `auto` keeps the field's color.
        if self.caret.is_some() && tree.element(node).is_some_and(|e| Some(e.tag) == self.caret) {
            style.color = parent_style.decor().caret_color.resolve(parent_style.color);
        }
        // What's drawn inside an svg turns about the origin of its coordinates, as browsers' own sheet has it.
        if in_svg_parent {
            style.transform_origin = (crate::style::values::Length::ZERO, crate::style::values::Length::ZERO);
        }
        let mut work = Work {
            #[cfg(feature = "inspect")]
            trace: self.trace.as_mut(),
            animation_reverts: self.animation_reverts,
            vars,
            resolved,
            declared,
            customs,
            custom,
            registry: &self.index.properties,
            functions: &self.index.functions,
            containers: &self.index.containers,
            called,
            samples: samples_of(Some(node)),
            fixing,
            environment: &self.environment,
            fonts: &mut self.fonts,
            ctx: &mut ctx,
        };
        cascade_into(&mut style, parent_style, decls(), style_root, self.viewport, &mut work);
        if let Some(was) = was {
            let was = &slab[was.0 as usize];
            if style.leaves_from(was) {
                style.stay_as(was);
                slot = None;
            }
        }
        if let Some(tried) = crate::style::anchor::tried_styles(
            &style,
            parent_style,
            style_root,
            self.viewport,
            &self.environment,
            |name| self.index.layers.position_try(self.sheets, name),
        ) {
            style.set_anchoring(|a| a.tried = Some(tried));
        }
        self.index.counter_styles.compute(&mut style);
        self.index.font_rules.compute(&mut style);
        let unlike = unboxed::unbox(tree, self.names, node, in_svg_parent, &mut style);
        style.finish_decorations(style_root, self.viewport);
        style.finish_overflow();
        style.finish_legacy_box();
        // The kinds of rule that match, a bit for each, so that asking for one doesn't go through them all.
        let kinds_matched = matched.iter().fold(0_u32, |m, &(_, r)| m | 1 << (r >> KIND_SHIFT));
        let has = |kind: u32| kinds_matched & 1 << kind != 0;
        let buttons = PseudoElement::ScrollButtonUp as u32..=PseudoElement::ScrollButtonBlockEnd as u32;
        style.hold_overflow(
            buttons.clone().any(has)
                && matched.iter().any(|&(s, r)| {
                    buttons.contains(&(r >> KIND_SHIFT)) && sheets[s as usize].origin != Origin::UserAgent
                }),
        );
        style.finish_overlay(tree.top_layer_place(node));
        // A custom layout's item: its custom properties are its inputs (see `ComputedStyle::custom_layout`).
        style.set_layout_item_of(parent_style);
        // `::before` and `::after` inherit from the element, and are kept in its style when they have content
        // and are displayed.
        let marker_group = style.snap().markers != crate::style::computed::MarkerGroup::None && style.is_scroller();
        // (The user agent's `::marker` rule matches every element, and only a list item has a marker.)
        let marker = 1 << PseudoElement::Marker as u32;
        if style.display.is_list_item() || marker_group || kinds_matched & !(1 | marker) != 0 {
            const INSIDE: [PseudoElement; 4] = [
                PseudoElement::Before,
                PseudoElement::After,
                PseudoElement::FirstLetter,
                PseudoElement::FirstLine,
            ];
            let replaced = style.content.replacement().is_some();
            let mut generate = |kinds: [u32; 2], parent: &ComputedStyle, role: Role| {
                let (kind, marker) = (kinds[0], role == Role::Marker);
                if role == Role::Box && !kinds.into_iter().any(has) {
                    return None;
                }
                // Only a list item has a marker: the user agent's `::marker` rule matches every element, and
                // cascading it for each was a second cascade per element.
                if marker && !parent.display.is_list_item() {
                    return None;
                }
                // An image in the element's place has nothing in it.
                if replaced && INSIDE.iter().any(|p| *p as u32 == kind) {
                    return None;
                }
                // Only what's over the page has a backdrop.
                if kind == PseudoElement::Backdrop as u32 && !parent.overlay.is_on() {
                    return None;
                }
                let mut pseudo = ComputedStyle::inherit(parent);
                pseudo.cq = crate::style::container::units(containers, Some(node), parent.cq);
                #[cfg(feature = "inspect")]
                if let Some(trace) = work.trace.as_mut() {
                    trace.kind = kind;
                }
                work.samples = samples_of(generated_of(node, kind));
                work.ctx.siblings.pseudo(kind);
                cascade_into(
                    &mut pseudo,
                    parent,
                    decls_in(kinds),
                    style_root,
                    self.viewport,
                    &mut work,
                );
                if marker {
                    let image = matches!(pseudo.content, Content::Normal)
                        .then(|| parent.list_style_image.clone())
                        .flatten();
                    let content = match &pseudo.content {
                        Content::Normal => parent.list_style_type.content(),
                        // A marker is never an image itself: it holds one, with an empty text to say that.
                        c if c.replacement().is_some() => c.held(),
                        c => c.clone(),
                    };
                    // Marker boxes apply text properties, not arbitrary box layout/paint or counter operations.
                    let mark = matches!(pseudo.content, Content::Normal) && parent.list_style_type.is_mark();
                    pseudo = crate::style::lists::marker_style(pseudo);
                    if mark {
                        // A picture of a bullet, not text to be spaced out.
                        pseudo.letter_spacing = 0.0;
                        if pseudo.text_spacing().word_spacing != 0.0 {
                            pseudo.set_text_spacing(|s| s.word_spacing = 0.0);
                        }
                    }
                    pseudo.content = content;
                    pseudo.marker_image = image;
                    pseudo.marker = Some(if parent.display.is_inline() {
                        crate::style::lists::Position::Inside
                    } else {
                        parent.list_style_position
                    });
                    // One in a box of its own has no text to be set apart from, and a bullet reads the same either way.
                    if pseudo.unicode_bidi == crate::style::computed::UnicodeBidi::Isolate
                        && (mark || pseudo.marker == Some(crate::style::lists::Position::Outside))
                    {
                        pseudo.unicode_bidi = crate::style::computed::UnicodeBidi::Normal;
                    }
                }
                self.index.counter_styles.compute(&mut pseudo);
                self.index.font_rules.compute(&mut pseudo);
                // Only `::before` and `::after` go without a box: the others are nothing but one.
                if pseudo.display == Display::Contents
                    && ![PseudoElement::Before as u32, PseudoElement::After as u32].contains(&kind)
                {
                    pseudo.display = Display::Block;
                }
                pseudo.finish_decorations(style_root, self.viewport);
                pseudo.finish_overflow();
                pseudo.finish_legacy_box();
                // A group scrolls to its current marker.
                pseudo.hold_overflow(role == Role::Group);
                pseudo.set_layout_item_of(parent);
                if role == Role::Group {
                    // It's only as big as it says, so markers never move the page about (`contain: size !important`
                    // of the user agent's), and has nothing of its own in it.
                    (pseudo.contain.inline_size, pseudo.contain.block_size) = (true, true);
                    pseudo.content = Content::Parts(Arc::from([]));
                    if pseudo.display == Display::Inline {
                        pseudo.display = Display::Block;
                    }
                }
                // A backdrop needs no content, and is fixed under what it's for.
                if kind == PseudoElement::Backdrop as u32 {
                    pseudo.content = Content::Parts([].into());
                    pseudo.overlay = parent.overlay.backdrop();
                    pseudo.finish_overlay(None);
                }
                (kind == PseudoElement::FirstLetter as u32
                    || kind == PseudoElement::FirstLine as u32
                    || (matches!(pseudo.content, Content::Parts(_)) || pseudo.marker_image.is_some())
                        && pseudo.display != Display::None)
                    .then_some(pseudo)
            };
            let mut before = generate([PseudoElement::Before as u32; 2], &style, Role::Box);
            let mut after = generate([PseudoElement::After as u32; 2], &style, Role::Box);
            let marker = generate([PseudoElement::Marker as u32; 2], &style, Role::Marker);
            let backdrop = generate([PseudoElement::Backdrop as u32; 2], &style, Role::Box);
            for (pseudo, kind) in [
                (&mut before, PseudoElement::BeforeMarker),
                (&mut after, PseudoElement::AfterMarker),
            ] {
                if let Some(pseudo) = pseudo
                    && let Some(marker) = generate([kind as u32; 2], pseudo, Role::Marker)
                {
                    pseudo.generated = Some(Arc::new(Generated {
                        before: None,
                        after: None,
                        marker: Some(marker),
                        backdrop: None,
                        scroll: None,
                        first_letter: None,
                        first_line: None,
                        bars: None,
                    }));
                }
            }
            let block = style.display.lays_out_text() && !style.display.is_inline();
            let mut of_text = |e: PseudoElement| {
                let made = block.then(|| generate([e as u32; 2], &style, Role::Box));
                made.flatten().map(Box::new)
            };
            let first_letter = of_text(PseudoElement::FirstLetter);
            let first_line = of_text(PseudoElement::FirstLine);
            let boxes = before.is_some() || after.is_some() || marker.is_some() || backdrop.is_some();
            if boxes || first_letter.is_some() || first_line.is_some() {
                style.generated = Some(Arc::new(Generated {
                    before,
                    after,
                    marker,
                    backdrop,
                    scroll: None,
                    first_letter,
                    first_line,
                    bars: None,
                }));
            }
            // A scroll container's buttons and marker group, and an element's marker in one, inherit from the
            // element too, though they're beside it.
            let part = |kind: u32| {
                has(kind)
                    && matched
                        .iter()
                        .any(|&(s, r)| r >> KIND_SHIFT == kind && sheets[s as usize].origin != Origin::UserAgent)
            };
            if PARTS.clone().any(part) || marker_group {
                let mut parts = crate::style::computed::ScrollParts::default();
                if style.is_scroller() && style.display.has_box() {
                    let sides = crate::style::computed::scroll_sides(&style);
                    for (slot, side) in sides.into_iter().enumerate() {
                        let logical = PseudoElement::scroll_button(slot) as u32;
                        let physical = PseudoElement::ScrollButtonUp as u32 + side as u32;
                        if part(logical) || part(physical) {
                            parts.buttons[slot] = generate([logical, physical], &style, Role::Box);
                        }
                    }
                    if marker_group {
                        let kind = PseudoElement::ScrollMarkerGroup as u32;
                        parts.group = generate([kind; 2], &style, Role::Group);
                    }
                }
                let kind = PseudoElement::ScrollMarker as u32;
                if part(kind) {
                    parts.marker = generate([kind; 2], &style, Role::Box);
                }
                if parts != crate::style::computed::ScrollParts::default() {
                    let mut g = style.generated.as_deref().cloned().unwrap_or_default();
                    g.scroll = Some(Box::new(parts));
                    style.generated = Some(Arc::new(g));
                }
            }
        }
        if in_svg {
            svg_issues(&mut ctx, &style, decls, in_svg_parent);
            if let crate::style::computed::SvgFill::Url { id, .. } = &style.svg.stroke
                && let Some(tag) = self.names.get("pattern")
                && let Some(id) = self.names.get(id)
                && let Some((src, d, ..)) =
                    decls().rfind(|(_, d, ..)| matches!(&d.decl, Decl::Stroke(v) if **v == style.svg.stroke))
                && self
                    .pattern_ids
                    .get_or_insert_with(|| {
                        tree.descendants(tree.root())
                            .filter_map(|n| tree.element(n).filter(|e| e.tag == tag)?.id)
                            .collect()
                    })
                    .contains(&id)
            {
                ctx.report(
                    Diagnostic::warning(
                        "unsupported-value",
                        src,
                        d.span,
                        "SVG patterns are supported only on fills",
                    )
                    .with_help("use a solid color or gradient for the stroke, or draw the outline as a filled path"),
                );
            }
        }
        // The panel a page is on bends as one: only the root element says how.
        if style.host_bend.is_some() && tree.node(node).parent() != Some(tree.root()) {
            let declared = decls().rfind(|(_, d, _, _)| matches!(d.decl, Decl::HostBend(Some(_))));
            if let Some((src, d, _, _)) = declared {
                ctx.report(
                    Diagnostic::warning(
                        "unsupported-value",
                        src,
                        d.span,
                        "`-ruin-host-bend` bends the whole page, so only the root element's is used",
                    )
                    .with_help("set it on `:root`"),
                );
            }
        }
        // One with no box says what the rule that takes it away gives the box.
        if style.display == Display::Contents && !in_svg {
            let author = |d: &(SourceId, &Declaration, bool, Scope)| d.3.origin == Origin::Author;
            let unboxes = decls().rfind(|d| author(d) && matches!(d.1.decl, Decl::Display(Display::Contents)));
            for (src, d, ..) in decls()
                .filter(|d| author(d) && unboxes.is_some_and(|u| u.3.rule == d.3.rule) && unboxed::is_of_box(&d.1.decl))
            {
                ctx.report(unboxed::unused(src, d.span));
            }
        }
        // A plain inline element (laid out in its parent's text, no box of its own) says what it doesn't use.
        if !in_svg
            && inline_checks::plain_inline(&style, parent_style)
            && tree
                .element(node)
                .is_some_and(|e| !self.replaced.contains(&Some(e.tag)) && style.content.replacement().is_none())
        {
            inline_checks::check(&style, |declares, code, message, help| {
                let declared = decls().rfind(|(_, d, _, _)| match &d.decl {
                    Decl::Logical(_, d) => declares(d),
                    d => declares(d),
                });
                if let Some((src, d, _, _)) = declared {
                    ctx.report(Diagnostic::warning(code, src, d.span, message).with_help(help));
                }
            });
        }
        if ctx.viewport_dependent {
            *viewport_dependent = true;
        }
        if ctx.reads_environment {
            *reads_environment = true;
        }
        // A style whose inline declarations had something to report isn't shared, so that another element with the
        // same `style` attribute is reported where its own declarations are. (The slot, never filled, is found by
        // nothing.)
        let slot = slot.filter(|_| !(own && ctx.reported) && !ctx.siblings.alone && !unlike);
        let place = ctx.siblings.found;
        *tree_counting |= place.is_some();
        if let Some(slot) = slot {
            self.scratch.shared[slot].viewport_dependent = ctx.viewport_dependent;
            self.scratch.shared[slot].siblings = place;
        }
        self.scratch.siblings = memo;
        self.scratch.inline = inline_decls;
        // Whether the rules for scroll bars are the same for another isn't in what styles are shared by.
        let bars = WEB
            && !self.index.scrollbars.is_empty()
            && style.display.has_box()
            && (style.overflow_x.user_scrolls() || style.overflow_y.user_scrolls());
        let slot = slot.filter(|_| !bars);
        if bars && let Some(bars) = self.web_bars(node, &style, styles, diags) {
            let mut g = style.generated.as_deref().cloned().unwrap_or_default();
            g.bars = Some(bars);
            style.generated = Some(Arc::new(g));
        }
        #[cfg(test)]
        {
            self.scratch.made += 1;
        }
        self.scratch.fresh = Some(style);
        Styled::Fresh(slot)
    }
}

/// What a generated box is, for how its style is made.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// One made when it has content: `::before`, `::scroll-button()`.
    Box,
    /// A list item's `::marker`.
    Marker,
    /// A scroll container's `::scroll-marker-group`, made whatever its content.
    Group,
}

pub(crate) struct Ctx<'a> {
    pub(crate) diags: &'a mut Vec<Diagnostic>,
    pub(crate) seen: &'a mut FastSet<(SourceId, u32, &'static str)>,
    /// Those whose declarations these are.
    pub(crate) sheets: &'a [StyleSheet],
    pub(crate) viewport_dependent: bool,
    /// Whether a value read `env()` or `light-dark()`, so the host changing either restyles.
    pub(crate) reads_environment: bool,
    /// Whether a value was worked out with the element's parent (`inherit()`) or its font size, so that it's not
    /// that of another element with the same custom properties.
    pub(crate) own: bool,
    /// Whether one was worked out with an `if()`, an `inherit()` or an `@function`.
    pub(crate) called: bool,
    /// Whether an `if()` asked a media query.
    pub(crate) media: bool,
    /// Whether anything was reported, seen before or not.
    pub(crate) reported: bool,
    /// Where the element is among its siblings, for `sibling-index()` and `sibling-count()`.
    pub(crate) siblings: crate::style::calc::tree::Siblings<'a>,
}

impl Ctx<'_> {
    /// An `if()` in a `style` attribute asked a media query. Those in sheets are kept with their `@media` groups, whose
    /// answers changing restyles the page; this one's element is restyled when the viewport or the scheme changes.
    pub(crate) fn asks_inline(&mut self) {
        self.viewport_dependent = true;
        self.reads_environment = true;
    }

    pub(crate) fn report(&mut self, d: Diagnostic) {
        self.reported = true;
        if self.seen.insert((d.source, d.span.start, d.code)) {
            self.diags.push(d);
        }
    }
}

pub(crate) use crate::style::computed::CustomProperties;

/// A `var()` declaration's property, value and custom properties, by address, and whether the element's color
/// scheme is dark (which `light-dark()` reads).
pub(crate) type VarKey = (usize, usize, usize, bool);

/// A `var()` declaration resolved against a set of custom properties: its declarations, or `None` if it failed
/// (and was reported). Its value and the properties are kept so their addresses, the key, stay theirs.
#[derive(Clone, Debug)]
pub(crate) struct Resolved {
    pub(crate) _value: Arc<str>,
    pub(crate) _custom: CustomProperties,
    pub(crate) decls: Vec<Decl>,
    /// Whether it read `env()` or `light-dark()`.
    pub(crate) reads_environment: bool,
}

/// A declaration that applies to an element: its sheet, whether it lives in one, and where it is in the cascade.
pub(crate) type Declared<'d> = (SourceId, &'d Declaration, bool, Scope);

/// What cascading reuses from element to element.
pub(crate) struct Work<'a, 'c, 'f> {
    #[cfg(feature = "inspect")]
    pub(crate) trace: Option<&'a mut inspect::Trace>,
    pub(crate) animation_reverts: bool,
    /// `var()` declarations resolved so far, by the declaration's and the custom properties' addresses:
    /// elements that inherit the same custom properties share the work of substituting and parsing.
    pub(crate) vars: &'a mut SlimMap<VarKey, Resolved>,
    /// See [`Scratch`].
    pub(crate) declared: &'a mut Vec<Declared<'static>>,
    /// The element's declarations with `var()`s substituted, in cascade order.
    pub(crate) resolved: &'a mut Vec<rollback::ScopedDecl>,
    /// See [`Scratch`].
    pub(crate) customs: &'a mut FastSet<CustomProperties>,
    /// The element's custom properties, as they're cascaded.
    pub(crate) custom: &'a mut Vec<(Arc<str>, Arc<str>)>,
    /// The registered custom properties.
    pub(crate) registry: &'a crate::style::property::Registry,
    /// The `@function`s in effect.
    pub(crate) functions: &'a crate::style::function::Functions,
    /// The query containers of the last layout.
    pub(crate) containers: &'a crate::style::container::Containers,
    /// See [`Scratch`].
    pub(crate) called: &'a mut bool,
    /// The values of the element's running transitions and animations of custom properties, taken by its
    /// cascade.
    pub(crate) samples: Option<&'a [crate::style::property::Sample]>,
    /// See [`Scratch`].
    pub(crate) fixing: &'a mut Option<(CustomProperties, bool)>,
    /// What `env()` and `light-dark()` read: the host's variables and preferred color scheme.
    pub(crate) environment: &'a crate::style::media::Environment,
    /// See [`CascadeInput::fonts`].
    pub(crate) fonts: &'a mut Option<&'f mut MeasureFont<'f>>,
    pub(crate) ctx: &'a mut Ctx<'c>,
}

/// Report the particular SVG declarations that cannot be drawn.
fn svg_issues<'a, D>(ctx: &mut Ctx<'_>, style: &ComputedStyle, decls: impl Fn() -> D, in_svg_parent: bool)
where
    D: DoubleEndedIterator<Item = (SourceId, &'a Declaration, bool, Scope)>,
{
    // Svg text doesn't draw decoration lines: one an svg element declares is reported.
    let none = DecorationLines::default();
    if style.text_decoration_line != none {
        let declared = decls().rfind(|(_, d, _, _)| matches!(d.decl, Decl::TextDecorationLine(l) if l != none));
        if let Some((src, d, _, _)) = declared {
            ctx.report(
                Diagnostic::warning(
                    "unsupported-value",
                    src,
                    d.span,
                    "svg text doesn't draw decoration lines",
                )
                .with_help("draw the line as a `line` or `rect` in the svg, or decorate html text instead"),
            );
        }
    }
    // Nor shadows.
    if !style.text_shadow.is_empty() {
        let declared = decls().rfind(|(_, d, _, _)| matches!(&d.decl, Decl::TextShadow(s) if !s.is_empty()));
        if let Some((src, d, _, _)) = declared {
            ctx.report(
                Diagnostic::warning("unsupported-value", src, d.span, "svg text doesn't draw text shadows")
                    .with_help("draw the shadow as a copy of the text, or shadow html text instead"),
            );
        }
    }
    // An svg element inside an svg isn't placed along a motion path.
    if in_svg_parent && style.has_motion_path() {
        let declared = decls().rfind(|(_, d, _, _)| matches!(d.decl, Decl::OffsetPath(..)));
        if let Some((src, d, _, _)) = declared {
            ctx.report(
                Diagnostic::warning(
                    "unsupported-value",
                    src,
                    d.span,
                    "an svg element isn't placed along its `offset-path`",
                )
                .with_help("put the motion path on the `svg` element, or move the shape with `transform`"),
            );
        }
    }
}
