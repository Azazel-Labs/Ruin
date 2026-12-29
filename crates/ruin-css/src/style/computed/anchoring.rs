//! What an element is anchored to, and what it is an anchor for (CSS Anchor Positioning 1).

use super::*;

/// CSS Anchor Positioning's properties (see docs/anchor.md).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Anchoring {
    /// `anchor-name`: the names other boxes can position themselves against this one by; empty for `none`.
    pub names: Arc<[AnchorName]>,
    /// `position-anchor`: the anchor an `anchor()` or `anchor-size()` naming none is of; `None` for `normal`, and names
    /// no style sheet can write for `none`, `auto` and what opened a popover ([`ComputedStyle::position_anchor`] has the
    /// names of anchors alone).
    pub default: Option<AnchorName>,
    /// `anchor-scope`: the names in this box's subtree that only boxes in it can be placed against.
    pub scope: AnchorScope,
    /// `position-area`: the cells around its default anchor that are an absolutely positioned box's containing
    /// block; `None` for `none`.
    pub area: Option<PositionArea>,
    /// `position-try-fallbacks`: where else it can go when its own place overflows; empty for `none`.
    pub fallbacks: Arc<[TryOption]>,
    /// `position-try-order`.
    pub try_order: TryOrder,
    /// `position-visibility`.
    pub visibility: PositionVisibility,
    /// What the `@position-try` rules its fallbacks name make of this style, by fallback (see
    /// [`ComputedStyle::tried_style`]); `None` when they name none.
    pub tried: Option<Arc<[Option<Arc<ComputedStyle>>]>>,
}

impl ComputedStyle {
    /// The anchor names it has (`anchor-name`).
    pub fn anchor_names(&self) -> &[AnchorName] {
        self.anchoring.as_deref().map_or(&[], |a| &a.names)
    }

    /// Its default anchor (`position-anchor`).
    pub fn position_anchor(&self) -> Option<AnchorName> {
        self.anchoring
            .as_deref()
            .and_then(|a| a.default)
            .filter(|n| !n.is_keyword())
    }

    /// Whether its default anchor is one no name says, where it has such: its `position-anchor` is `auto`, or it's left
    /// `normal` and its `position-area` places it.
    pub(crate) fn takes_implicit_anchor(&self) -> bool {
        match self.anchoring.as_deref().and_then(|a| a.default) {
            None => self.position_area().is_some(),
            Some(name) => name == AnchorName::AUTO,
        }
    }

    /// The anchor names it scopes to its subtree (`anchor-scope`).
    pub fn anchor_scope(&self) -> &AnchorScope {
        static NONE: AnchorScope = AnchorScope::None;
        self.anchoring.as_deref().map_or(&NONE, |a| &a.scope)
    }

    /// Its `position-area`.
    pub fn position_area(&self) -> Option<PositionArea> {
        self.anchoring.as_deref().and_then(|a| a.area)
    }

    /// Its `position-try-fallbacks`.
    pub fn position_try_fallbacks(&self) -> &[TryOption] {
        self.anchoring.as_deref().map_or(&[], |a| &a.fallbacks)
    }

    /// Its `position-try-order`.
    pub fn position_try_order(&self) -> TryOrder {
        self.anchoring.as_deref().map_or(TryOrder::Normal, |a| a.try_order)
    }

    /// Its `position-visibility`.
    pub fn position_visibility(&self) -> PositionVisibility {
        self.anchoring
            .as_deref()
            .map_or_else(PositionVisibility::default, |a| a.visibility)
    }

    /// The style its fallback `i` makes of it with the `@position-try` rule that names: `None` when it names
    /// none, or one there isn't, and so keeps its own.
    pub fn tried_style(&self, i: usize) -> Option<&ComputedStyle> {
        self.anchoring.as_deref()?.tried.as_deref()?.get(i)?.as_deref()
    }

    pub(crate) fn set_anchoring(&mut self, change: impl FnOnce(&mut Anchoring)) {
        let mut a = self.anchoring.as_deref().cloned().unwrap_or_default();
        change(&mut a);
        self.anchoring = (a != Anchoring::default()).then(|| Arc::new(a));
    }
}
