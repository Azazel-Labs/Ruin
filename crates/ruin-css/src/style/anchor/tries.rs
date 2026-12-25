//! `position-try-fallbacks`, `position-try-order` and `@position-try`: the other places an anchored box can go
//! when where its own style puts it overflows (see [docs/anchor.md](../../../../docs/anchor.md)).

use std::sync::Arc;

use super::{AnchorName, PositionArea};
use crate::style::computed::ComputedStyle;
use crate::style::props::Decl;
use crate::style::token::{Tok, lowercase};
use crate::style::values::{Input, Root};

/// A way `position-try-fallbacks` moves a box to the other side of its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tactic {
    /// `flip-block`: swaps its block axis's (top and bottom) insets, margins and alignment.
    Block,
    /// `flip-inline`: swaps its inline axis's (left and right).
    Inline,
    /// `flip-start`: swaps its block-start with its inline-start, and so on, and its axes' sizes.
    Start,
    /// `flip-x`: swaps left and right.
    X,
    /// `flip-y`: swaps top and bottom.
    Y,
}

/// One entry of `position-try-fallbacks`.
#[derive(Clone, Debug, PartialEq)]
pub struct TryOption {
    /// The `@position-try` rule whose declarations replace the box's own; `None` for its own.
    pub rule: Option<AnchorName>,
    /// The tactics, as written, applied after the rule.
    pub tactics: Arc<[Tactic]>,
    /// A `position-area` in place of the box's own (and no rule or tactics).
    pub area: Option<PositionArea>,
}

/// `position-visibility`: when an anchored box isn't drawn. `always` is none of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PositionVisibility(u8);

impl PositionVisibility {
    /// Drawn whatever happens.
    pub const ALWAYS: PositionVisibility = PositionVisibility(0);
    /// `anchors-valid`: hidden when its default anchor can't be found.
    pub const ANCHORS_VALID: u8 = 1;
    /// `anchors-visible`: hidden when its default anchor is scrolled out of every scroll container around it
    /// that the box isn't in too.
    pub const ANCHORS_VISIBLE: u8 = 2;
    /// `no-overflow`: hidden when it overflows its containing block wherever it's tried.
    pub const NO_OVERFLOW: u8 = 4;

    /// Whether it has `flag` (one of the constants).
    pub fn has(self, flag: u8) -> bool {
        self.0 & flag != 0
    }

    /// `position-visibility`'s value next in `i`: `always`, or the others in any order, each once.
    pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<PositionVisibility> {
        if lowercase(peek_ident(i)?) == "always" {
            i.next();
            return Some(PositionVisibility::ALWAYS);
        }
        let mut flags = 0;
        while let Some(word) = peek_ident(i) {
            let flag = match lowercase(word).as_str() {
                "anchors-valid" => Self::ANCHORS_VALID,
                "anchors-visible" => Self::ANCHORS_VISIBLE,
                "no-overflow" => Self::NO_OVERFLOW,
                _ => return None,
            };
            if flags & flag != 0 {
                return None;
            }
            flags |= flag;
            i.next();
        }
        (flags != 0).then_some(PositionVisibility(flags))
    }
}

impl Default for PositionVisibility {
    /// `anchors-visible`, CSS's initial value.
    fn default() -> Self {
        PositionVisibility(Self::ANCHORS_VISIBLE)
    }
}

/// `position-try-order`: which fallbacks are tried first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TryOrder {
    /// As written.
    #[default]
    Normal,
    /// Those with the most room in that axis first.
    MostWidth,
    MostHeight,
    MostBlockSize,
    MostInlineSize,
}

impl TryOrder {
    /// `position-try-order`'s value next in `i`.
    pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<TryOrder> {
        let order = match lowercase(peek_ident(i)?).as_str() {
            "normal" => TryOrder::Normal,
            "most-width" => TryOrder::MostWidth,
            "most-height" => TryOrder::MostHeight,
            "most-block-size" => TryOrder::MostBlockSize,
            "most-inline-size" => TryOrder::MostInlineSize,
            _ => return None,
        };
        i.next();
        Some(order)
    }

    /// Whether it sorts by the room across, rather than down (with the horizontal writing mode Ruin has).
    pub fn across(self) -> Option<bool> {
        match self {
            TryOrder::Normal => None,
            TryOrder::MostWidth | TryOrder::MostInlineSize => Some(true),
            TryOrder::MostHeight | TryOrder::MostBlockSize => Some(false),
        }
    }
}

fn peek_ident<'t>(i: &mut Input<'_, 't>) -> Option<&'t str> {
    match i.peek()? {
        Tok::Ident(s) => Some(s),
        _ => None,
    }
}

fn tactic(name: &str) -> Option<Tactic> {
    Some(match name {
        "flip-block" => Tactic::Block,
        "flip-inline" => Tactic::Inline,
        "flip-start" => Tactic::Start,
        "flip-x" => Tactic::X,
        "flip-y" => Tactic::Y,
        _ => return None,
    })
}

/// `position-try-fallbacks`' value next in `i`: empty for `none`.
pub(crate) fn parse_fallbacks(i: &mut Input<'_, '_>) -> Option<Arc<[TryOption]>> {
    if i.eat_ident("none") {
        return Some(Arc::from([]));
    }
    let mut options = Vec::new();
    loop {
        let first = lowercase(peek_ident(i)?);
        let option = if first.starts_with("--") || tactic(&first).is_some() {
            let (mut rule, mut tactics) = (None, Vec::new());
            while let Some(word) = peek_ident(i) {
                let lower = lowercase(word);
                if lower.starts_with("--") && rule.is_none() {
                    rule = Some(AnchorName::parse(i)?);
                } else {
                    // A tactic, once.
                    let t = tactic(&lower).filter(|t| !tactics.contains(t))?;
                    i.next();
                    tactics.push(t);
                }
            }
            TryOption {
                rule,
                tactics: tactics.into(),
                area: None,
            }
        } else {
            TryOption {
                rule: None,
                tactics: Arc::from([]),
                area: Some(PositionArea::parse(i)??),
            }
        };
        options.push(option);
        if !i.eat(Tok::Comma) {
            break;
        }
    }
    Some(options.into())
}

/// Whether `@position-try` can set the property `name`: insets, margins, sizes, self-alignment,
/// `position-anchor` and `position-area`.
pub(crate) fn tried_property(name: &str) -> bool {
    matches!(
        name,
        "top"
            | "right"
            | "bottom"
            | "left"
            | "inset"
            | "width"
            | "height"
            | "min-width"
            | "min-height"
            | "max-width"
            | "max-height"
            | "inline-size"
            | "block-size"
            | "min-inline-size"
            | "min-block-size"
            | "max-inline-size"
            | "max-block-size"
            | "margin"
            | "align-self"
            | "justify-self"
            | "place-self"
            | "position-anchor"
            | "position-area"
    ) || name.starts_with("inset-")
        || name.starts_with("margin-")
}

/// A `@position-try` rule.
#[derive(Clone, Debug)]
pub struct PositionTryRule {
    /// Innermost media group in the declaring sheet.
    pub media: Option<u32>,
    /// Index into the declaring sheet's layers.
    pub layer: Option<u32>,
    pub name: AnchorName,
    /// Its declarations, those it can set alone.
    pub declarations: Arc<[Decl]>,
}

/// The styles the `@position-try` rules `rule` finds make of `style`, by fallback: `None` for a fallback naming
/// no rule, or a rule there isn't. A rule's declarations go over the box's own, as their origin outranks the
/// author's; with `parent` the parent's style, for `inherit`.
pub(crate) fn tried_styles<'r>(
    style: &ComputedStyle,
    parent: &ComputedStyle,
    root: Root,
    viewport: (f32, f32),
    environment: &crate::style::media::Environment,
    rule: impl Fn(AnchorName) -> Option<&'r PositionTryRule>,
) -> Option<Arc<[Option<Arc<ComputedStyle>>]>> {
    let a = style.anchoring.as_deref()?;
    if !a.fallbacks.iter().any(|f| f.rule.is_some()) {
        return None;
    }
    let mut base = style.clone();
    base.set_anchoring(|a| {
        a.fallbacks = Arc::from([]);
        a.tried = None;
    });
    let styles = a
        .fallbacks
        .iter()
        .map(|f| {
            let rule = rule(f.rule?)?;
            let mut s = base.clone();
            for d in rule.declarations.iter() {
                match d {
                    Decl::Pending { name, value, .. } => {
                        // A `var()` in the rule is substituted with the box's custom properties; one that doesn't
                        // resolve is `unset`, as in a style rule.
                        let decls = crate::style::cascade::functions::substitute_all(value, style, environment)
                            .and_then(|text| {
                                crate::style::props::parse(name, &crate::style::token::tokenize(&text)).ok()
                            })
                            .unwrap_or_else(|| vec![Decl::Wide(name, crate::style::props::CssWide::Unset)]);
                        for d in &decls {
                            crate::style::props::apply(&mut s, d, parent, root, viewport);
                        }
                    }
                    d => crate::style::props::apply(&mut s, d, parent, root, viewport),
                }
            }
            Some(Arc::new(s))
        })
        .collect();
    Some(styles)
}

crate::style::compiled::wire::wire! { struct PositionVisibility(a) }
