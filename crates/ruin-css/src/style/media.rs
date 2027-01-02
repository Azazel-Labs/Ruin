//! Compiled screen media queries. Sizes are CSS pixels; font-relative queries use initial font metrics.
//! Unsupported features remain unknown under negation, following Media Queries Level 4.

mod env;
mod environment;
mod feature;
mod resolution;
pub use env::{EdgeInsets, EnvRect, Value as EnvValue, Variables};
pub use environment::{
    ColorScheme, Contrast, DisplayMode, Environment, InputCapabilities, PointerAccuracy, Preferences, Resolution,
    Screen, SystemAccent, UpdateRate,
};
#[cfg(test)]
mod device_tests;
#[cfg(test)]
mod display_tests;
#[cfg(test)]
mod tests;

use crate::style::container::{ScrollState, StateFeature};
use crate::style::sheet::components;
use crate::style::token::{Tok, Token, lowercase, name_eq};
use feature::Feature;
pub(crate) use resolution::parse as resolution;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Truth {
    False,
    True,
    Unknown,
}

impl Truth {
    pub(crate) fn not(self) -> Self {
        match self {
            Self::False => Self::True,
            Self::True => Self::False,
            Self::Unknown => Self::Unknown,
        }
    }
    pub(crate) fn and(self, rhs: Self) -> Self {
        match (self, rhs) {
            (Self::False, _) | (_, Self::False) => Self::False,
            (Self::True, Self::True) => Self::True,
            _ => Self::Unknown,
        }
    }
    pub(crate) fn or(self, rhs: Self) -> Self {
        match (self, rhs) {
            (Self::True, _) | (_, Self::True) => Self::True,
            (Self::False, Self::False) => Self::False,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Debug)]
enum Node {
    Constant(Truth),
    Feature(Feature),
    State(StateFeature),
    Not(usize),
    And(usize, usize),
    Or(usize, usize),
}

/// A parsed media-query list, kept as an arena so nesting never recurses during evaluation or drop. Copies share it: a
/// sheet's are around all it imports.
#[derive(Clone, Debug, Default)]
pub struct QueryList {
    nodes: Arc<Vec<Node>>,
    roots: Arc<Vec<usize>>,
    /// Number of malformed comma-separated queries, each replaced with `not all`.
    pub invalid: usize,
    /// Whether a query contains unsupported or invalid feature syntax.
    pub unknown: bool,
    /// A container query's: it reads sizes only, and `inline-size` and `block-size` among them.
    container: bool,
    /// Whether a container query reads the block axis (`height`, `block-size`, `aspect-ratio`, `orientation`),
    /// which only `container-type: size` answers.
    pub(crate) block: bool,
    /// Whether a container query reads a size, and whether it reads a scroll state.
    pub(crate) size: bool,
    pub(crate) state: bool,
}

impl QueryList {
    /// Parse a query list and report malformed queries or unsupported features at the containing source span.
    pub fn parse_reported(
        toks: &[Token<'_>],
        source: crate::dom::SourceId,
        span: crate::dom::Span,
        diagnostics: &mut Vec<crate::dom::Diagnostic>,
    ) -> Self {
        let query = Self::parse(toks);
        if query.invalid != 0 {
            diagnostics.push(crate::dom::Diagnostic::error(
                "invalid-media",
                source,
                span,
                "invalid media queries are replaced with `not all`; other comma-separated queries still apply",
            ));
        }
        if query.unknown {
            diagnostics.push(
                crate::dom::Diagnostic::warning(
                    "unsupported-media-feature",
                    source,
                    span,
                    "a media feature is unsupported or has an invalid value; it remains unknown even under `not`",
                )
                .with_help(
                    "supported features: width, height, aspect-ratio, orientation, device-width, device-height, device-aspect-ratio, resolution, color, color-index, monochrome, color-gamut, dynamic-range, grid, update, overflow-block, overflow-inline, scripting, display-mode, shape, prefers-color-scheme, prefers-reduced-motion, prefers-contrast, forced-colors, pointer, hover, any-pointer and any-hover; ranges apply to dimensions, ratios, resolution and the color depths",
                ),
            );
        }
        query
    }
    pub fn parse(toks: &[Token<'_>]) -> Self {
        let mut result = Self::default();
        if trim(toks).is_empty() {
            let root = result.push(Node::Constant(Truth::True));
            Arc::make_mut(&mut result.roots).push(root);
            return result;
        }
        let mut start = 0;
        let mut depth = 0usize;
        for i in 0..=toks.len() {
            if i == toks.len() || (depth == 0 && toks[i].tok == Tok::Comma) {
                let before = result.nodes.len();
                let root = result.query(trim(&toks[start..i])).unwrap_or_else(|| {
                    Arc::make_mut(&mut result.nodes).truncate(before);
                    result.invalid += 1;
                    result.push(Node::Constant(Truth::False))
                });
                Arc::make_mut(&mut result.roots).push(root);
                start = i + 1;
            } else {
                match toks[i].tok {
                    Tok::Function(_) | Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
                    Tok::RParen | Tok::RBracket | Tok::RBrace => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
        result.mark_unknown();
        result
    }

    /// Notes whether a query has an unknown part: only reachable ones matter, since failed grammar may have left
    /// unused partial expressions.
    fn mark_unknown(&mut self) {
        let mut stack = self.roots.to_vec();
        while let Some(i) = stack.pop() {
            match self.nodes[i] {
                Node::Constant(Truth::Unknown) => self.unknown = true,
                Node::Not(a) => stack.push(a),
                Node::And(a, b) | Node::Or(a, b) => stack.extend([a, b]),
                _ => {}
            }
        }
    }

    /// A container query's condition (`@container`'s, after its name): size features combined with `not`, `and`
    /// and `or`, and scroll-state queries. `None` when it isn't one; `style()` and others are unknown.
    pub(crate) fn parse_container(toks: &[Token<'_>]) -> Option<Self> {
        let mut result = Self {
            container: true,
            ..Self::default()
        };
        let toks = trim(toks);
        let (ends, values) = result.parenthesized(toks)?;
        let root = result.condition(toks, 0, toks.len(), &ends, &values, true)?;
        Arc::make_mut(&mut result.roots).push(root);
        result.mark_unknown();
        Some(result)
    }

    /// Whether a container query holds for a container's content box size and scroll state.
    pub(crate) fn matches_container(&self, size: (f32, f32), state: ScrollState, scratch: &mut Vec<Truth>) -> bool {
        self.evaluate_in(Environment::from(size), state, scratch)
    }

    /// Evaluate for a host environment, or a viewport tuple with default preferences.
    /// Retained documents use the rule index's shared scratch storage.
    pub fn matches(&self, environment: impl Into<Environment>) -> bool {
        self.evaluate(environment.into(), &mut Vec::new())
    }

    fn evaluate(&self, environment: Environment, scratch: &mut Vec<Truth>) -> bool {
        self.evaluate_in(environment, ScrollState::default(), scratch)
    }

    fn evaluate_in(&self, environment: Environment, state: ScrollState, scratch: &mut Vec<Truth>) -> bool {
        let truth = |holds| if holds { Truth::True } else { Truth::False };
        scratch.clear();
        for node in &*self.nodes {
            let value = match *node {
                Node::Constant(v) => v,
                Node::Feature(f) => truth(f.matches(environment)),
                Node::State(f) => truth(f.matches(state)),
                Node::Not(a) => scratch[a].not(),
                Node::And(a, b) => scratch[a].and(scratch[b]),
                Node::Or(a, b) => scratch[a].or(scratch[b]),
            };
            scratch.push(value);
        }
        self.roots.iter().any(|&i| scratch[i] == Truth::True)
    }

    fn push(&mut self, node: Node) -> usize {
        let i = self.nodes.len();
        Arc::make_mut(&mut self.nodes).push(node);
        i
    }

    /// Each parenthesized part's end, and the node it's parsed into: a nested condition, or a feature.
    fn parenthesized(&mut self, toks: &[Token<'_>]) -> Option<(Vec<usize>, Vec<Option<usize>>)> {
        let ends = components::ends(toks)?;
        let mut values = vec![None; toks.len()];
        // Where a scroll-state query's own condition is: `scroll-state((snapped: x) and (scrollable: left))`.
        let states: Vec<(usize, usize)> = (0..toks.len())
            .filter(|&i| self.container && matches!(toks[i].tok, Tok::Function(n) if name_eq(n, "scroll-state")))
            .map(|i| (i, ends[i]))
            .collect();
        for i in (0..toks.len()).rev() {
            if !matches!(toks[i].tok, Tok::LParen | Tok::Function(_)) {
                continue;
            }
            let inner = &toks[i + 1..ends[i]];
            let state = states.iter().any(|&(a, b)| (a..b).contains(&i));
            values[i] = Some(
                if state && (toks[i].tok == Tok::LParen || states.iter().any(|&(a, _)| a == i)) {
                    self.condition(toks, i + 1, ends[i], &ends, &values, true)
                        .unwrap_or_else(|| {
                            self.state = true;
                            self.push(StateFeature::parse(inner).map_or(Node::Constant(Truth::Unknown), Node::State))
                        })
                } else if toks[i].tok == Tok::LParen {
                    self.condition(toks, i + 1, ends[i], &ends, &values, true)
                        .unwrap_or_else(|| {
                            let feature = Feature::parse(inner, self.container);
                            if let Some(f) = feature {
                                self.size = true;
                                self.block |= f.reads_block();
                            }
                            self.push(feature.map_or(Node::Constant(Truth::Unknown), Node::Feature))
                        })
                } else {
                    self.push(Node::Constant(Truth::Unknown))
                },
            );
        }
        Some((ends, values))
    }

    fn query(&mut self, toks: &[Token<'_>]) -> Option<usize> {
        let (ends, values) = self.parenthesized(toks)?;
        if let Some(root) = self.condition(toks, 0, toks.len(), &ends, &values, true) {
            return Some(root);
        }
        let mut i = 0;
        let modifier = if matches!(toks.first()?.tok, Tok::Ident(n) if name_eq(n,"not") || name_eq(n,"only")) {
            i += 1;
            space(toks, &mut i, toks.len());
            Some(toks[0].tok)
        } else {
            None
        };
        let Tok::Ident(kind) = toks.get(i)?.tok else {
            return None;
        };
        let kind = lowercase(kind);
        if matches!(kind.as_str(), "not" | "only" | "and" | "or" | "layer") {
            return None;
        }
        let mut root = self.push(Node::Constant(if matches!(kind.as_str(), "all" | "screen") {
            Truth::True
        } else {
            Truth::False
        }));
        i += 1;
        space(toks, &mut i, toks.len());
        if i < toks.len() {
            if !matches!(toks[i].tok, Tok::Ident(n) if name_eq(n,"and")) {
                return None;
            }
            let rhs = self.condition(toks, i + 1, toks.len(), &ends, &values, false)?;
            root = self.push(Node::And(root, rhs));
        }
        if matches!(modifier, Some(Tok::Ident(n)) if name_eq(n,"not")) {
            root = self.push(Node::Not(root));
        }
        Some(root)
    }

    fn condition(
        &mut self,
        toks: &[Token<'_>],
        mut i: usize,
        limit: usize,
        ends: &[usize],
        values: &[Option<usize>],
        allow_or: bool,
    ) -> Option<usize> {
        space(toks, &mut i, limit);
        let negate = i < limit && matches!(toks[i].tok, Tok::Ident(n) if name_eq(n,"not"));
        if negate {
            i += 1;
        }
        let operand = |i: &mut usize| {
            space(toks, i, limit);
            if *i >= limit {
                return None;
            }
            let value = values[*i]?;
            *i = ends[*i] + 1;
            Some(value)
        };
        let mut root = operand(&mut i)?;
        space(toks, &mut i, limit);
        if negate {
            return (i == limit).then(|| self.push(Node::Not(root)));
        }
        let mut conjunction = None;
        while i < limit {
            let Tok::Ident(n) = toks[i].tok else { return None };
            let and = if name_eq(n, "and") {
                true
            } else if name_eq(n, "or") && allow_or {
                false
            } else {
                return None;
            };
            if conjunction.is_some_and(|previous| previous != and) {
                return None;
            }
            conjunction = Some(and);
            i += 1;
            let rhs = operand(&mut i)?;
            root = self.push(if and { Node::And(root, rhs) } else { Node::Or(root, rhs) });
            space(toks, &mut i, limit);
        }
        Some(root)
    }
}

fn space(toks: &[Token<'_>], i: &mut usize, limit: usize) {
    while *i < limit && toks[*i].tok == Tok::Whitespace {
        *i += 1;
    }
}
fn trim<'t, 'a>(mut toks: &'t [Token<'a>]) -> &'t [Token<'a>] {
    while toks.first().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[1..];
    }
    while toks.last().is_some_and(|t| t.tok == Tok::Whitespace) {
        toks = &toks[..toks.len() - 1];
    }
    toks
}

/// A nested group refers to its earlier parent rather than cloning a chain of conditions.
#[derive(Clone, Debug)]
pub struct Group {
    pub parent: Option<u32>,
    pub query: QueryList,
}

/// A font under a condition such as `not all` can never enter the document's font set.
/// Leave environment-dependent queries intact for the cascade.
pub(crate) fn can_match(groups: &[Group], mut at: Option<u32>) -> bool {
    while let Some(i) = at {
        let group = &groups[i as usize];
        let query = &group.query;
        if !query
            .nodes
            .iter()
            .any(|n| matches!(n, Node::Feature(_) | Node::State(_)))
            && !query.matches(Environment::default())
        {
            return false;
        }
        at = group.parent;
    }
    true
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Matches {
    pub sheets: Vec<Vec<bool>>,
    conditions: Vec<bool>,
    scratch: Vec<Truth>,
    environment: Option<Environment>,
    /// The environment of the last update, kept through [`Matches::invalidate`].
    last: Environment,
}

impl Matches {
    /// The environment the queries were last evaluated in.
    pub fn environment(&self) -> Environment {
        self.last
    }

    pub fn new(sheets: &[crate::style::StyleSheet], environment: Environment) -> Self {
        let mut result = Self {
            sheets: sheets.iter().map(|s| vec![false; s.media.len()]).collect(),
            conditions: vec![false; sheets.len()],
            scratch: Vec::new(),
            environment: None,
            last: environment,
        };
        result.update(sheets, environment);
        result
    }
    pub fn update(&mut self, sheets: &[crate::style::StyleSheet], environment: Environment) -> bool {
        if self.environment == Some(environment) {
            return false;
        }
        self.environment = Some(environment);
        self.last = environment;
        let mut changed = false;
        for ((sheet, active), condition) in sheets.iter().zip(&mut self.sheets).zip(&mut self.conditions) {
            let applies = sheet
                .condition
                .as_ref()
                .is_none_or(|q| q.evaluate(environment, &mut self.scratch));
            changed |= *condition != applies;
            *condition = applies;
            for (i, group) in sheet.media.iter().enumerate() {
                let value = applies
                    && group.parent.is_none_or(|p| active[p as usize])
                    && group.query.evaluate(environment, &mut self.scratch);
                changed |= active[i] != value;
                active[i] = value;
            }
        }
        changed
    }
    pub fn active(&self, sheet: usize, group: Option<u32>) -> bool {
        self.conditions[sheet] && group.is_none_or(|g| self.sheets[sheet][g as usize])
    }
    pub fn invalidate(&mut self) {
        self.environment = None;
    }
}

crate::cook::wire::wire! {
    enum Truth { False, True, Unknown }
    enum Node { Constant(a), Feature(a), State(a), Not(a), And(a, b), Or(a, b) }
    struct QueryList { nodes, roots, invalid, unknown, container, block, size, state }
}
