//! `::selection`: the colors rules give the text a user selected. It's no box, so elements' styles don't hold it:
//! whoever draws a selection asks for the colors of the elements it's in.

use super::rollback::Scope;
use super::*;
use crate::style::values::Color;

/// What the `::selection` rules that reach an element say. With both `None`, no rule does, and a selection is drawn
/// as Ruin draws it; with either, only what they say is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectionColors {
    /// The selected text's color; `None` keeps its own.
    pub ink: Option<Color>,
    /// What's drawn behind it.
    pub background: Option<Color>,
}

impl SelectionColors {
    /// Whether a rule says anything.
    pub fn is_set(&self) -> bool {
        self.ink.is_some() || self.background.is_some()
    }
}

impl RuleIndex {
    /// Whether a rule in effect is for `::selection`.
    pub fn styles_selections(&self) -> bool {
        !self.selection.is_empty()
    }
}

/// The colors of the text selected in each of `nodes`, elements styled in `styles`: each color is the nearest
/// element's whose `::selection` rules set it, going out from the node, as highlights inherit from each other.
pub fn selection_colors(
    input: CascadeInput<'_>,
    styles: &mut Styles,
    nodes: &[NodeId],
    diags: &mut Vec<Diagnostic>,
) -> Vec<SelectionColors> {
    if !input.index.styles_selections() {
        return vec![SelectionColors::default(); nodes.len()];
    }
    let mut c = Cascader::new(input, Scratch::default());
    // The elements a selection is in share ancestors.
    let mut known: FastMap<NodeId, SelectionColors> = FastMap::default();
    let mut path = Vec::new();
    nodes
        .iter()
        .map(|&node| {
            path.clear();
            let mut found = SelectionColors::default();
            for n in std::iter::once(node).chain(c.tree.ancestors(node)) {
                if let Some(&k) = known.get(&n) {
                    found = k;
                    break;
                }
                path.push(n);
            }
            for &n in path.iter().rev() {
                if let Some(own) = c.selection_of(n, styles, diags) {
                    found = SelectionColors {
                        ink: own.ink.or(found.ink),
                        background: own.background.or(found.background),
                    };
                }
                known.insert(n, found);
            }
            found
        })
        .collect()
}

impl Cascader<'_> {
    /// What the `::selection` rules matching `node` itself set.
    fn selection_of(
        &mut self,
        node: NodeId,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<SelectionColors> {
        self.tree.element(node)?;
        // A generated box has no rules of its own: it's in the element that makes it.
        if self.tree.is_generated(node) {
            return None;
        }
        let id = styles.id(node)?;
        self.scratch.candidates.clear();
        self.scratch.candidates.extend_from_slice(&self.index.selection);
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
        ctx.siblings.pseudo(PseudoElement::Selection as u32);
        let Scratch {
            matched,
            vars,
            resolved,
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
        let mut work = Work {
            #[cfg(feature = "inspect")]
            trace: None,
            animation_reverts: false,
            vars,
            resolved,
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
        cascade_into(&mut style, own, decls, *root, self.viewport, &mut work);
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
        let colors = SelectionColors {
            ink: sets("color").then_some(style.color),
            background: sets("background-color").then(|| style.background_color.resolve(style.color)),
        };
        if ctx.reads_environment {
            styles.reads_environment = true;
        }
        self.scratch.siblings = memo;
        Some(colors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::parse;
    use crate::style::sheet::parse_sheet;

    fn colors(css: &str, html: &str, id: &str) -> SelectionColors {
        let mut atoms = Atoms::default();
        let mut diags = Vec::new();
        let page = parse(SourceId(0), html, &mut atoms);
        let sheets = [parse_sheet(css, SourceId(1), 0, Origin::Author, &mut atoms, &mut diags)];
        let index = RuleIndex::new(&sheets, (800.0, 600.0));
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
                Some(s) => (None, selection_colors(input, s, &[node], diags)),
            }
        };
        let mut styles = input(None, &mut diags).0.unwrap();
        let found = input(Some(&mut styles), &mut diags).1[0];
        assert!(diags.is_empty(), "{diags:?}");
        found
    }

    /// Each color is of the nearest element that sets it, `currentColor` and `var()` are of the element the rule
    /// matched, and with no rule there's none.
    #[test]
    fn selection_colors_come_from_the_nearest_rule() {
        let html = r#"<main id="m"><p id="p">a <b id="b">b</b></p></main>"#;
        let hex = |v| Some(Color::from_hex(v));
        assert_eq!(colors("p { color: red }", html, "b"), SelectionColors::default());
        let css = "main { --c: #0000ff } main::selection { color: #ff0000; background: var(--c) }
            p { color: #00ff00 } p::selection { background: currentColor } b::selection { color: unset }";
        let of = |ink, background| SelectionColors {
            ink: hex(ink),
            background: hex(background),
        };
        assert_eq!(colors(css, html, "m"), of(0xff0000, 0x0000ff));
        assert_eq!(colors(css, html, "p"), of(0xff0000, 0x00ff00));
        assert_eq!(colors(css, html, "b"), of(0xff0000, 0x00ff00));
        // The usual order of rules, whatever their selectors are of.
        let css = "#p::selection { color: #0000ff } p::selection { color: #ff0000 } ::selection { color: #00ff00 }";
        assert_eq!(colors(css, html, "p").ink, hex(0x0000ff));
        assert_eq!(colors(css, html, "b").ink, hex(0x00ff00));
        assert!(!colors(css, html, "b").background.is_some());
    }
}
