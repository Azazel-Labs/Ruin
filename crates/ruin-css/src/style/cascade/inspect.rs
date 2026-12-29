//! On-demand provenance from the real cascade. No history is retained on styled elements.
use super::*;
use crate::dom::Span;

mod inheritance;
pub use inheritance::{CascadeTarget, PropertySource, PropertyStep, PropertyTrace};

/// Where a matched declaration entered the cascade.
#[derive(Clone, Debug, PartialEq)]
pub enum DeclarationSite {
    /// Original immutable stylesheet text. `rule` covers the complete containing rule.
    Sheet {
        source: SourceId,
        span: Span,
        rule: Span,
        layer: Vec<Option<Arc<str>>>,
    },
    /// The current style attribute; authored markup offsets may no longer describe it.
    Inline,
    /// SVG attributes and HTML list-numbering hints, read from the current element.
    Presentation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CascadeStatus {
    /// Last surviving declaration for this longhand in the base cascade.
    Selected,
    /// A later surviving declaration replaces this longhand.
    Overridden,
    /// Removed by the shared revert/revert-layer selection pass (including rollback directives).
    Rollback,
}

/// One expanded longhand, including the resolved result of a var() declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct CascadeDeclaration {
    pub node: NodeId,
    pub pseudo: PseudoElement,
    pub site: DeclarationSite,
    pub origin: Origin,
    pub important: bool,
    /// Most specific matching selector in this rule: IDs, classes/attributes/pseudos, types.
    /// Inline styles and presentation hints have no selector specificity.
    pub specificity: Option<[u16; 3]>,
    /// Order after origin, importance, layer, specificity and source ordering.
    /// Custom properties and ordinary properties are separate ordered groups.
    pub order: usize,
    pub authored: Decl,
    pub resolved: Decl,
    pub status: CascadeStatus,
}

/// A replay of current base styles along the selected element's ancestry.
/// Includes matched declarations on ancestors and supported pseudo-elements so inheritance
/// can be followed. Animations, transitions, layout adjustments and runtime paint overrides
/// are not applied here; a live frame's computed style can therefore differ.
#[derive(Clone, Debug)]
pub struct CascadeReport {
    pub node: NodeId,
    pub owner: NodeId,
    pub pseudo: PseudoElement,
    pub style: ComputedStyle,
    pub declarations: Vec<CascadeDeclaration>,
    /// Root to selection, including only pseudo-elements on the inheritance path.
    pub ancestry: Vec<CascadeTarget>,
    pub diagnostics: Vec<Diagnostic>,
}

pub(crate) struct Trace {
    pub node: NodeId,
    pub kind: u32,
    sites: FastMap<usize, (DeclarationSite, (u32, u32))>,
    matches: FastMap<(u32, u32, u32), u32>,
    records: Vec<CascadeDeclaration>,
}

impl Trace {
    fn new(node: NodeId, sheets: &[StyleSheet]) -> Self {
        let mut sites = FastMap::default();
        for (si, sheet) in sheets.iter().enumerate() {
            for (ri, rule) in sheet.rules.iter().enumerate() {
                let mut layer = Vec::new();
                let mut current = rule.layer;
                while let Some(i) = current {
                    let entry = &sheet.layers[i as usize];
                    layer.push(crate::style::sheet::layer_name(entry.name.as_ref()).cloned());
                    current = entry.parent;
                }
                layer.reverse();
                for d in rule.declarations.iter() {
                    sites.insert(
                        d as *const Declaration as usize,
                        (
                            DeclarationSite::Sheet {
                                source: sheet.source,
                                span: d.span,
                                rule: rule.span,
                                layer: layer.clone(),
                            },
                            (si as u32, ri as u32),
                        ),
                    );
                }
            }
        }
        Self {
            node,
            kind: 0,
            sites,
            matches: FastMap::default(),
            records: Vec::new(),
        }
    }

    pub(super) fn record(&mut self, d: &Declaration, resolved: &Decl, scope: rollback::Scope) -> usize {
        let specificity = self
            .sites
            .get(&(d as *const Declaration as usize))
            .and_then(|(_, (s, r))| self.matches.get(&(*s, *r, self.kind)))
            .map(|&n| [(n >> 20) as u16, ((n >> 10) & 1023) as u16, (n & 1023) as u16]);
        let site = self
            .sites
            .get(&(d as *const Declaration as usize))
            .map(|(site, _)| site.clone())
            .unwrap_or_else(|| {
                if matches!(scope.placement, crate::style::layers::Placement::Inline) {
                    DeclarationSite::Inline
                } else {
                    DeclarationSite::Presentation
                }
            });
        let id = self.records.len();
        self.records.push(CascadeDeclaration {
            node: self.node,
            pseudo: pseudo(self.kind),
            site,
            origin: scope.origin,
            important: d.important,
            specificity,
            order: 0,
            authored: d.decl.clone(),
            resolved: resolved.clone(),
            status: CascadeStatus::Rollback,
        });
        id
    }

    pub(super) fn matched(&mut self, sheet: u32, rule: u32, kind: u32, specificity: u32) {
        let value = self.matches.entry((sheet, rule, kind)).or_default();
        *value = (*value).max(specificity);
    }

    pub(super) fn ordered(&mut self, declarations: &[rollback::ScopedDecl]) {
        for (order, d) in declarations.iter().enumerate() {
            if let Some(id) = d.trace {
                self.records[id].order = order;
            }
        }
    }

    pub(super) fn selected(&mut self, declarations: &[rollback::ScopedDecl]) {
        let mut names = FastSet::default();
        for d in declarations.iter().rev() {
            if let Some(id) = d.trace {
                self.records[id].status = if names.insert(d.decl.longhand_name()) {
                    CascadeStatus::Selected
                } else {
                    CascadeStatus::Overridden
                };
            }
        }
    }
}

fn pseudo(kind: u32) -> PseudoElement {
    match kind {
        1 => PseudoElement::Before,
        2 => PseudoElement::After,
        3 => PseudoElement::Marker,
        4 => PseudoElement::BeforeMarker,
        5 => PseudoElement::AfterMarker,
        8 => PseudoElement::ScrollMarkerGroup,
        9 => PseudoElement::ScrollMarker,
        10 => PseudoElement::ScrollButtonUp,
        11 => PseudoElement::ScrollButtonRight,
        12 => PseudoElement::ScrollButtonDown,
        13 => PseudoElement::ScrollButtonLeft,
        14 => PseudoElement::ScrollButtonBlockStart,
        15 => PseudoElement::ScrollButtonInlineStart,
        16 => PseudoElement::ScrollButtonInlineEnd,
        17 => PseudoElement::ScrollButtonBlockEnd,
        26 => PseudoElement::Backdrop,
        _ => PseudoElement::None,
    }
}

fn target(tree: &Tree, node: NodeId) -> Option<(NodeId, PseudoElement)> {
    tree.element(node)?;
    if let Some(part) = scroll_part(tree, node) {
        return Some(part);
    }
    if !tree.is_generated(node) {
        return Some((node, PseudoElement::None));
    }
    let parent = tree.node(node).parent()?;
    let slot = tree.generated(parent).iter().position(|&n| n == Some(node))?;
    if let Some(letter) = tree.first_letter(node) {
        return Some((letter.owner, PseudoElement::FirstLetter));
    }
    if slot == crate::dom::LINE {
        return Some((parent, PseudoElement::FirstLine));
    }
    if !tree.is_generated(parent) {
        return Some((
            parent,
            if slot == 3 {
                PseudoElement::Backdrop
            } else {
                pseudo(slot as u32 + 1)
            },
        ));
    }
    let owner = tree.node(parent).parent()?;
    let outer = tree.generated(owner).iter().position(|&n| n == Some(parent))?;
    (slot == 2 && outer < 2).then(|| (owner, pseudo(outer as u32 + 4)))
}

/// Replay only the ancestry needed to style `node`, using the same matcher, variable resolver,
/// priority and rollback passes as rendering. The supplied index must match sheets/environment.
/// Does not mutate the tree or an existing Styles store. Hidden authored elements can be inspected.
pub fn inspect(input: CascadeInput<'_>, node: NodeId) -> Option<CascadeReport> {
    let (owner, pseudo) = target(input.tree, node)?;
    let mut path: Vec<_> = input
        .tree
        .ancestors(owner)
        .filter(|&n| input.tree.element(n).is_some())
        .collect();
    path.reverse();
    path.push(owner);
    let mut ancestry: Vec<_> = path
        .iter()
        .map(|&node| CascadeTarget {
            node,
            pseudo: PseudoElement::None,
        })
        .collect();
    let outer = match pseudo {
        PseudoElement::BeforeMarker => Some(PseudoElement::Before),
        PseudoElement::AfterMarker => Some(PseudoElement::After),
        _ => None,
    };
    for pseudo in outer
        .into_iter()
        .chain((pseudo != PseudoElement::None).then_some(pseudo))
    {
        ancestry.push(CascadeTarget { node: owner, pseudo });
    }
    let trace = Trace::new(owner, input.sheets);
    let mut c = Cascader::new(
        input,
        Scratch {
            no_share: true,
            ..Scratch::default()
        },
    );
    c.trace = Some(trace);
    let mut styles = Styles::default();
    styles.root.density = c.environment.resolution.value();
    let document = styles.document();
    let mut parent = document;
    let mut diagnostics = Vec::new();
    for n in path {
        let trace = c.trace.as_mut().unwrap();
        trace.node = n;
        trace.kind = 0;
        trace.matches.clear();
        c.style_of(n, parent, true, &mut styles, &mut diagnostics);
        let style = c.scratch.fresh.take().expect("inspection disables shared styles");
        if c.tree.node(n).parent() == Some(c.tree.root()) {
            styles.root = Root {
                density: styles.root.density,
                font_size: style.font_size,
                line_height: style.lh(),
                units: style.font_units(),
            };
        }
        parent = styles.replace((parent != document).then_some(parent), style);
    }
    let style = styles.style(parent);
    let style = match pseudo {
        PseudoElement::None => style,
        // None of these is a node: a placeholder's rules are its element's own, as a control's part's are.
        PseudoElement::Selection
        | PseudoElement::TargetText
        | PseudoElement::SpellingError
        | PseudoElement::GrammarError
        | PseudoElement::Highlight
        | PseudoElement::Placeholder
        | PseudoElement::Scrollbar
        | PseudoElement::ControlPart => return None,
        PseudoElement::Before => style.generated.as_ref()?.before.as_ref()?,
        PseudoElement::After => style.generated.as_ref()?.after.as_ref()?,
        PseudoElement::Marker => style.generated.as_ref()?.marker.as_ref()?,
        PseudoElement::Backdrop => style.generated.as_ref()?.backdrop.as_ref()?,
        PseudoElement::FirstLetter => style.generated.as_ref()?.first_letter.as_deref()?,
        PseudoElement::FirstLine => style.generated.as_ref()?.first_line.as_deref()?,
        PseudoElement::BeforeMarker => style
            .generated
            .as_ref()?
            .before
            .as_ref()?
            .generated
            .as_ref()?
            .marker
            .as_ref()?,
        PseudoElement::AfterMarker => style
            .generated
            .as_ref()?
            .after
            .as_ref()?
            .generated
            .as_ref()?
            .marker
            .as_ref()?,
        part => style.generated.as_ref()?.scroll.as_ref()?.of(part)?,
    }
    .clone();
    Some(CascadeReport {
        node,
        owner,
        pseudo,
        style,
        declarations: c.trace.take().unwrap().records,
        ancestry,
        diagnostics,
    })
}
