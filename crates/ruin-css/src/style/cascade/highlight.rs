//! `::selection`, `::highlight()`, `::target-text`, `::spelling-error` and `::grammar-error`: how rules draw text that's
//! selected or marked. None of it is a box, so elements' styles don't hold it: whoever draws marked text asks for the
//! styles of the elements it's in, and a page that marks none pays for none.

use super::rollback::Scope;
use super::*;
use crate::style::computed::Decorations;
use crate::style::values::{Color, ColorValue, Shadow};

/// A kind of marked text, whose own rules style it. In the order they're drawn, each over the ones before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HighlightKind {
    /// `::highlight(name)`.
    Named(Atom),
    /// `::grammar-error`.
    GrammarError,
    /// `::spelling-error`.
    SpellingError,
    /// `::target-text`.
    TargetText,
    /// `::selection`.
    Selection,
}

impl HighlightKind {
    /// The kind `selector` styles, if it styles one.
    pub(super) fn of(selector: &Selector) -> Option<HighlightKind> {
        Some(match selector.element {
            PseudoElement::Highlight => HighlightKind::Named(selector.highlight_name()?),
            PseudoElement::GrammarError => HighlightKind::GrammarError,
            PseudoElement::SpellingError => HighlightKind::SpellingError,
            PseudoElement::TargetText => HighlightKind::TargetText,
            PseudoElement::Selection => HighlightKind::Selection,
            _ => return None,
        })
    }

    /// The pseudo-element its rules name.
    pub fn pseudo_element(self) -> PseudoElement {
        match self {
            HighlightKind::Named(_) => PseudoElement::Highlight,
            HighlightKind::GrammarError => PseudoElement::GrammarError,
            HighlightKind::SpellingError => PseudoElement::SpellingError,
            HighlightKind::TargetText => PseudoElement::TargetText,
            HighlightKind::Selection => PseudoElement::Selection,
        }
    }
}

/// What the rules for one kind of marked text that reach an element say: `None` where no rule does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HighlightStyle {
    /// The text's color; `None` keeps its own.
    pub ink: Option<Color>,
    /// What's drawn behind it.
    pub background: Option<Color>,
    /// The lines drawn along it, besides the text's own.
    pub lines: Option<Decorations>,
    /// The shadows drawn under it, besides the text's own: their lengths in pixels.
    pub shadow: Option<Arc<[Shadow]>>,
}

impl HighlightStyle {
    /// Whether a rule says anything.
    pub fn is_set(&self) -> bool {
        self.sets_colors() || self.lines.is_some() || self.shadow.is_some()
    }

    /// Whether a rule sets a color, or what's behind the text: neither is then drawn as it is without rules.
    pub fn sets_colors(&self) -> bool {
        self.ink.is_some() || self.background.is_some()
    }

    /// This, and what `outer` says where this doesn't.
    fn over(self, outer: &HighlightStyle) -> HighlightStyle {
        HighlightStyle {
            ink: self.ink.or(outer.ink),
            background: self.background.or(outer.background),
            lines: self.lines.or_else(|| outer.lines.clone()),
            shadow: self.shadow.or_else(|| outer.shadow.clone()),
        }
    }
}

impl RuleIndex {
    /// The rules in effect for `kind`.
    fn highlight_rules(&self, kind: HighlightKind) -> Option<&[Entry]> {
        let (_, rules) = self.highlights.iter().find(|(k, _)| *k == kind)?;
        Some(rules)
    }

    /// Whether a rule in effect is for `kind`.
    pub fn styles_highlight(&self, kind: HighlightKind) -> bool {
        self.highlight_rules(kind).is_some()
    }
}

/// How marked text is drawn, for each of `wanted`: a kind of it, in an element styled in `styles`. Each property is the
/// nearest element's whose rules for that kind set it, going out from the element, as highlights inherit from each other.
pub fn highlight_styles(
    input: CascadeInput<'_>,
    styles: &mut Styles,
    wanted: &[(HighlightKind, NodeId)],
    diags: &mut Vec<Diagnostic>,
) -> Vec<HighlightStyle> {
    if !wanted.iter().any(|&(kind, _)| input.index.styles_highlight(kind)) {
        return vec![HighlightStyle::default(); wanted.len()];
    }
    let mut c = Cascader::new(input, Scratch::default());
    // The elements marked text is in share ancestors.
    let mut known: SlimMap<(HighlightKind, NodeId), HighlightStyle> = SlimMap::default();
    let mut path = Vec::new();
    wanted
        .iter()
        .map(|&(kind, node)| {
            path.clear();
            let mut found = HighlightStyle::default();
            if !c.index.styles_highlight(kind) {
                return found;
            }
            for n in std::iter::once(node).chain(c.tree.ancestors(node)) {
                if let Some(k) = known.get(&(kind, n)) {
                    found = k.clone();
                    break;
                }
                path.push(n);
            }
            for &n in path.iter().rev() {
                if let Some(own) = c.highlight_of(kind, n, styles, diags) {
                    found = own.over(&found);
                }
                known.insert((kind, n), found.clone());
            }
            found
        })
        .collect()
}

impl Cascader<'_> {
    /// What the rules for `kind` matching `node` itself set.
    fn highlight_of(
        &mut self,
        kind: HighlightKind,
        node: NodeId,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<HighlightStyle> {
        self.tree.element(node)?;
        // A generated box has no rules of its own: it's in the element that makes it.
        if self.tree.is_generated(node) {
            return None;
        }
        let id = styles.id(node)?;
        self.scratch.candidates.clear();
        self.scratch
            .candidates
            .extend_from_slice(self.index.highlight_rules(kind)?);
        self.match_candidates(node);
        if self.scratch.matched.is_empty() {
            return None;
        }
        let Styles { slab, seen, root, .. } = styles;
        let own = &slab[id.0 as usize];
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
            siblings: crate::style::calc::tree::Siblings::new(self.tree, self.names, node, &mut memo),
        };
        ctx.siblings.pseudo(kind.pseudo_element() as u32);
        let Scratch {
            matched,
            vars,
            resolved,
            declared,
            customs,
            custom,
            fixing,
            called,
            ..
        } = &mut self.scratch;
        let (sheets, layers) = (self.sheets, &self.index.layers);
        let decls = || {
            matched.iter().enumerate().flat_map(|(at, &(s, r))| {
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
        let mut style = ComputedStyle::inherit(own);
        // The element's own fill and underline placement are of its text, not of what marks it.
        style.text_fill_color = ColorValue::CurrentColor;
        style.text_decor = None;
        let mut work = Work {
            #[cfg(feature = "inspect")]
            trace: None,
            animation_reverts: false,
            vars,
            resolved,
            declared,
            customs,
            custom,
            registry: &self.index.properties,
            functions: &self.index.functions,
            containers: &self.index.containers,
            called,
            samples: None,
            fixing,
            environment: &self.environment,
            fonts: &mut None,
            ctx: &mut ctx,
        };
        cascade_into(&mut style, own, decls(), *root, self.viewport, &mut work);
        // Which it says: a value that's to be inherited is the highlight's of the element outside.
        let sets = |name: &str| {
            let last = work.resolved.iter().rfind(|d| d.decl.longhand_name() == name);
            last.is_some_and(|d| {
                !matches!(
                    d.decl,
                    Decl::Wide(
                        _,
                        props::CssWide::Inherit
                            | props::CssWide::Unset
                            | props::CssWide::Revert
                            | props::CssWide::RevertLayer
                            | props::CssWide::RevertRule
                    )
                )
            })
        };
        let (inked, backed) = (
            sets("color") || sets("-webkit-text-fill-color"),
            sets("background-color"),
        );
        let (lined, shadowed) = (sets("text-decoration-line"), sets("text-shadow"));
        let made = HighlightStyle {
            ink: inked.then(|| style.text_color()),
            background: backed.then(|| style.background_color.resolve(style.color)),
            lines: lined.then(|| {
                // Those of its own alone: the text's are drawn with the text.
                style.decorations = Decorations::default();
                style.finish_decorations(*root, self.viewport);
                std::mem::take(&mut style.decorations)
            }),
            shadow: shadowed.then(|| {
                let own = |s: &Shadow| Shadow {
                    color: ColorValue::Color(s.color.resolve(style.color)),
                    ..*s
                };
                style.text_shadow.iter().map(own).collect()
            }),
        };
        if ctx.reads_environment {
            styles.reads_environment = true;
        }
        self.scratch.siblings = memo;
        Some(made)
    }
}

#[cfg(test)]
mod tests;
