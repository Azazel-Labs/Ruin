//! Discard an origin's declarations before resolving computed values. Copying a
//! lower-origin computed style would freeze em/currentColor against the wrong style.
use super::*;
use crate::style::layers::Placement;
use crate::style::props::CssWide;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Scope {
    pub origin: Origin,
    pub placement: Placement,
    /// Which of the element's rules it's in, or its `style` attribute or presentation attributes.
    pub rule: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct ScopedDecl {
    #[cfg(feature = "inspect")]
    pub trace: Option<usize>,
    pub decl: Decl,
    pub scope: Scope,
    pub important: bool,
    /// Whether it named a system color.
    pub system: bool,
}

/// Only properties containing a rollback need the extra selection pass. A later
/// normal declaration beats an earlier revert, and a revert skips the entire
/// origin, not merely the preceding declaration or style sheet.
pub(super) fn rollback(declarations: &mut Vec<ScopedDecl>) {
    #[derive(Default)]
    struct Selection {
        below: Option<Origin>,
        winner: Option<usize>,
        layer: Option<Scope>,
        /// The rules that say `revert-rule`: an important declaration's rule has its others further down.
        rules: Vec<u32>,
    }
    let mut selected: FastMap<Arc<str>, Selection> = FastMap::default();
    for d in declarations.iter() {
        if matches!(
            d.decl,
            Decl::Wide(_, CssWide::Revert | CssWide::RevertLayer | CssWide::RevertRule)
                | Decl::CustomWide(_, CssWide::Revert | CssWide::RevertLayer | CssWide::RevertRule)
        ) {
            selected.entry(Arc::from(d.decl.longhand_name())).or_default();
        }
    }
    if selected.is_empty() {
        return;
    }
    for (index, d) in declarations.iter().enumerate().rev() {
        let Some(selection) = selected.get_mut(d.decl.longhand_name()) else {
            continue;
        };
        if selection.winner.is_some()
            || selection.rules.contains(&d.scope.rule)
            || selection.below.is_some_and(|origin| d.scope.origin >= origin)
        {
            continue;
        }
        if selection.layer.is_some_and(|scope| {
            d.scope.origin > scope.origin
                || d.scope.origin == scope.origin
                    && match scope.placement {
                        Placement::Inline => d.scope.placement == Placement::Inline,
                        // For important rollback, remove the interval between this layer's
                        // normal and important positions, including intervening layers.
                        Placement::Layer(rank) => d.scope.placement >= Placement::Layer(rank),
                        Placement::Presentation => true,
                    }
        }) {
            continue;
        }
        if matches!(
            d.decl,
            Decl::Wide(_, CssWide::RevertLayer) | Decl::CustomWide(_, CssWide::RevertLayer)
        ) {
            selection.layer = Some(d.scope);
        } else if matches!(
            d.decl,
            Decl::Wide(_, CssWide::Revert) | Decl::CustomWide(_, CssWide::Revert)
        ) {
            selection.below = Some(d.scope.origin);
        } else if matches!(
            d.decl,
            Decl::Wide(_, CssWide::RevertRule) | Decl::CustomWide(_, CssWide::RevertRule)
        ) {
            selection.rules.push(d.scope.rule);
        } else {
            selection.winner = Some(index);
        }
    }
    let mut index = 0;
    declarations.retain(|d| {
        let keep = selected
            .get(d.decl.longhand_name())
            .is_none_or(|s| s.winner == Some(index));
        index += 1;
        keep
    });
}

/// Preserve specificity/source order within each rank; important origins run in reverse order.
pub(super) fn prioritize(declarations: &mut [ScopedDecl]) {
    if declarations
        .windows(2)
        .any(|pair| priority(&pair[0]) > priority(&pair[1]))
    {
        declarations.order_by_key(priority);
    }
}

fn priority(d: &ScopedDecl) -> (bool, u8, (u8, u32)) {
    (
        d.important,
        if d.important {
            u8::MAX - d.scope.origin as u8
        } else {
            d.scope.origin as u8
        },
        d.scope.placement.priority(d.important),
    )
}
