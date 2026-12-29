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
    let mut known: FastMap<(HighlightKind, NodeId), HighlightStyle> = FastMap::default();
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
            drawing: Drawing::No,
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
mod tests {
    use super::*;
    use crate::dom::parse;
    use crate::style::computed::DecorationStyle;
    use crate::style::sheet::parse_sheet;
    use crate::style::values::Length;

    /// How text marked as `kind`, or under the name `kind` is, is drawn in the element of id `id`.
    fn style(css: &str, html: &str, id: &str, kind: Result<HighlightKind, &str>) -> HighlightStyle {
        let mut atoms = Atoms::default();
        let mut diags = Vec::new();
        let page = parse(SourceId(0), html, &mut atoms);
        let sheets = [parse_sheet(css, SourceId(1), 0, Origin::Author, &mut atoms, &mut diags)];
        let index = RuleIndex::new(&sheets, (800.0, 600.0));
        let kind = kind.unwrap_or_else(|name| HighlightKind::Named(atoms.intern(name)));
        let name = atoms.get(id);
        let node = page
            .tree
            .descendants(page.tree.root())
            .find(|&n| page.tree.element(n).is_some_and(|e| e.id == name))
            .unwrap();
        let mut input = |styles: Option<&mut Styles>, diags: &mut Vec<Diagnostic>| {
            let input = CascadeInput {
                tree: &page.tree,
                atoms: &mut atoms,
                sheets: &sheets,
                index: &index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            };
            match styles {
                None => (Some(compute(input, diags)), Vec::new()),
                Some(s) => (None, highlight_styles(input, s, &[(kind, node)], diags)),
            }
        };
        let mut styles = input(None, &mut diags).0.unwrap();
        let found = input(Some(&mut styles), &mut diags).1.remove(0);
        assert!(diags.is_empty(), "{diags:?}");
        found
    }

    fn colors(css: &str, html: &str, id: &str) -> HighlightStyle {
        style(css, html, id, Ok(HighlightKind::Selection))
    }

    const HTML: &str = r#"<main id="m"><p id="p">a <b id="b">b</b></p></main>"#;

    /// Each color is of the nearest element that sets it, `currentColor` and `var()` are of the element the rule
    /// matched, and with no rule there's none.
    #[test]
    fn selection_colors_come_from_the_nearest_rule() {
        let hex = |v| Some(Color::from_hex(v));
        assert_eq!(colors("p { color: red }", HTML, "b"), HighlightStyle::default());
        let css = "main { --c: #0000ff } main::selection { color: #ff0000; background: var(--c) }
            p { color: #00ff00 } p::selection { background: currentColor } b::selection { color: unset }";
        let of = |ink, background| HighlightStyle {
            ink: hex(ink),
            background: hex(background),
            ..HighlightStyle::default()
        };
        assert_eq!(colors(css, HTML, "m"), of(0xff0000, 0x0000ff));
        assert_eq!(colors(css, HTML, "p"), of(0xff0000, 0x00ff00));
        assert_eq!(colors(css, HTML, "b"), of(0xff0000, 0x00ff00));
        // The usual order of rules, whatever their selectors are of.
        let css = "#p::selection { color: #0000ff } p::selection { color: #ff0000 } ::selection { color: #00ff00 }";
        assert_eq!(colors(css, HTML, "p").ink, hex(0x0000ff));
        assert_eq!(colors(css, HTML, "b").ink, hex(0x00ff00));
        assert!(!colors(css, HTML, "b").background.is_some());
    }

    /// Each kind has its own rules, and each name of `::highlight()`.
    #[test]
    fn kinds_and_names_have_their_own_rules() {
        let css = "::highlight(a) { color: #ff0000 } ::highlight(b), ::target-text { color: #00ff00 }
            p::spelling-error { color: #0000ff }";
        let ink = |kind| style(css, HTML, "b", kind).ink;
        assert_eq!(ink(Err("a")), Some(Color::from_hex(0xff0000)));
        assert_eq!(ink(Err("b")), Some(Color::from_hex(0x00ff00)));
        assert_eq!(ink(Err("c")), None);
        assert_eq!(ink(Ok(HighlightKind::TargetText)), Some(Color::from_hex(0x00ff00)));
        assert_eq!(ink(Ok(HighlightKind::SpellingError)), Some(Color::from_hex(0x0000ff)));
        assert_eq!(ink(Ok(HighlightKind::GrammarError)), None);
        assert_eq!(ink(Ok(HighlightKind::Selection)), None);
    }

    /// Lines and shadows are the highlight's own, not the text's, in its color unless they say another.
    #[test]
    fn lines_and_shadows_are_the_highlights_own() {
        let css = "p { text-decoration: line-through; text-shadow: 1px 1px red; -webkit-text-fill-color: gray;
                text-underline-offset: 9px; font-size: 20px }
            p::highlight(a) { color: #ff0000; text-decoration: underline wavy; text-shadow: 0.5em 0 currentColor }
            b::highlight(a) { text-decoration: none } main::highlight(b) { background: #0000ff }";
        let a = style(css, HTML, "p", Err("a"));
        let red = Color::from_hex(0xff0000);
        assert_eq!(a.ink, Some(red));
        let lines = a.lines.unwrap();
        assert!(lines.line_through.is_none() && lines.overline.is_none());
        let line = lines.underline.unwrap();
        assert_eq!(
            (line.color, line.style, line.offset),
            (red, DecorationStyle::Wavy, None)
        );
        let shadow = a.shadow.unwrap();
        assert_eq!(shadow.len(), 1);
        assert_eq!(
            (shadow[0].x, shadow[0].color),
            (Length::Px(10.0), ColorValue::Color(red))
        );
        // Taken away inside, while the rest goes on.
        let inside = style(css, HTML, "b", Err("a"));
        assert_eq!(inside.lines, Some(Decorations::default()));
        assert_eq!(inside.ink, Some(red));
        let b = style(css, HTML, "b", Err("b"));
        assert_eq!(
            (b.lines.is_none(), b.shadow.is_none(), b.sets_colors()),
            (true, true, true)
        );
    }
}
