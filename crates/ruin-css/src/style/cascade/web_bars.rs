//! The styles of the parts of scroll bars, for the pages whose sheets may have `::-webkit-scrollbar` rules
//! ([`Place::on_web`](crate::style::sheet::Place::on_web)). Those rules are kept apart from elements' own, and matched for
//! scroll containers alone, so no other element pays for them, nor any page without one.

use super::matching::{place, selected};
use super::rollback::Scope;
use super::*;
use crate::style::computed::{BarBox, BarState, WebBars};
use crate::style::selector::{Bar, BarPart};

/// Rules that matched, by sheet and place in it, in cascade order.
type Rules = Vec<(u32, u32)>;

impl Cascader<'_> {
    /// The scroll bars that rules give scroll container `node`, whose style is `own`: `None` when none is for its
    /// `::-webkit-scrollbar`, as those for its parts alone do nothing in browsers. `scrollbar-width` and
    /// `scrollbar-color` win over them all.
    pub(super) fn web_bars(
        &mut self,
        node: NodeId,
        own: &ComputedStyle,
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> Option<Box<WebBars>> {
        use crate::style::computed::ScrollbarWidth;
        if own.scrollbar_width != ScrollbarWidth::Auto || own.scrollbar_color.is_some() {
            return None;
        }
        let (tree, sheets, index) = (self.tree, self.sheets, self.index);
        let s = &mut self.scratch;
        let mut matched = Vec::new();
        for e in &index.scrollbars {
            let near = selected(tree, sheets, index, &self.ma, &mut s.truths, &mut s.scopes, node, e);
            matched.extend(near.map(|near| (e, near)));
        }
        if index.scoped {
            matched.order_by_key(|&(e, near)| place(e, near));
        }
        let rules_of = |names: &Atoms, bar: Bar| -> Rules {
            let is = |e: &Entry| {
                let rule = &sheets[e.sheet as usize].rules[e.rule as usize];
                bar.is(&rule.selectors[e.selector as usize], names)
            };
            let mut rules: Rules = Vec::new();
            for (e, _) in matched.iter().filter(|(e, _)| is(e)) {
                // One that matches by two of its selectors counts where the later does.
                rules.retain(|&r| r != (e.sheet, e.rule));
                rules.push((e.sheet, e.rule));
            }
            rules
        };
        let bar = |part, vertical, start, state| Bar {
            part,
            vertical,
            start,
            hover: state != BarState::Rest,
            active: state == BarState::Active,
        };
        let any = [true, false]
            .into_iter()
            .any(|vertical| !rules_of(self.names, bar(BarPart::Bar, vertical, None, BarState::Rest)).is_empty());
        if !any {
            return None;
        }
        // Most parts have the same rules in every state and on both bars.
        let mut made: Vec<(Rules, Arc<ComputedStyle>)> = Vec::new();
        let mut style_of = |of: Bar| -> Option<Arc<ComputedStyle>> {
            let rules = rules_of(self.names, of);
            if rules.is_empty() {
                return None;
            }
            if let Some((_, style)) = made.iter().find(|(r, _)| *r == rules) {
                return Some(Arc::clone(style));
            }
            let style = Arc::new(self.bar_style(node, own, &rules, styles, diags));
            made.push((rules, Arc::clone(&style)));
            Some(style)
        };
        let boxes = [true, false].map(|vertical| {
            BarBox::ALL.map(|of| {
                let (part, start) = match of {
                    BarBox::Lane => (BarPart::Bar, None),
                    BarBox::Track => (BarPart::Track, None),
                    BarBox::Before => (BarPart::Piece, Some(true)),
                    BarBox::After => (BarPart::Piece, Some(false)),
                    BarBox::StartButton => (BarPart::Button, Some(true)),
                    BarBox::EndButton => (BarPart::Button, Some(false)),
                    BarBox::Thumb => (BarPart::Thumb, None),
                };
                BarState::ALL.map(|state| style_of(bar(part, vertical, start, state)))
            })
        });
        let corner = style_of(bar(BarPart::Corner, false, None, BarState::Rest));
        // They keep the viewport their lengths are of.
        styles.viewport_dependent = true;
        Some(Box::new(WebBars {
            boxes,
            corner,
            root: styles.root,
            viewport: self.viewport,
        }))
    }

    /// The style that `rules` make of a part of the scroll bars of `node`, styled `own`.
    fn bar_style(
        &mut self,
        node: NodeId,
        own: &ComputedStyle,
        rules: &[(u32, u32)],
        styles: &mut Styles,
        diags: &mut Vec<Diagnostic>,
    ) -> ComputedStyle {
        let Styles { seen, root, .. } = styles;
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
        ctx.siblings.pseudo(PseudoElement::Scrollbar as u32);
        let Scratch {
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
        let decls = rules.iter().enumerate().flat_map(|(at, &(s, r))| {
            let sheet = &sheets[s as usize];
            let rule = &sheet.rules[r as usize];
            let scope = Scope {
                origin: sheet.origin,
                placement: layers.placement(s as usize, rule.layer),
                rule: at as u32,
            };
            rule.declarations.iter().map(move |d| (sheet.source, d, true, scope))
        });
        let mut style = ComputedStyle::inherit(own);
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
            fonts: &mut self.fonts,
            ctx: &mut ctx,
        };
        cascade_into(&mut style, own, decls, *root, self.viewport, &mut work);
        let (reads_environment, place) = (ctx.reads_environment, ctx.siblings.found);
        styles.reads_environment |= reads_environment;
        styles.tree_counting |= place.is_some();
        self.scratch.siblings = memo;
        style
    }
}
