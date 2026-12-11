//! Discard an origin's declarations before resolving computed values. Copying a
//! lower-origin computed style would freeze em/currentColor against the wrong style.
use super::*;
use crate::props::CssWide;

#[derive(Clone, Debug)]
pub(crate) struct ScopedDecl {
    pub decl: Decl,
    pub origin: Origin,
    pub important: bool,
}

/// Only properties containing a rollback need the extra selection pass. A later
/// normal declaration beats an earlier revert, and a revert skips the entire
/// origin, not merely the preceding declaration or style sheet.
pub(super) fn rollback(declarations: &mut Vec<ScopedDecl>) {
    #[derive(Default)]
    struct Selection {
        below: Option<Origin>,
        winner: Option<usize>,
    }
    let mut selected: FastMap<Arc<str>, Selection> = FastMap::default();
    for d in declarations.iter() {
        if matches!(
            d.decl,
            Decl::Wide(_, CssWide::Revert) | Decl::CustomWide(_, CssWide::Revert)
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
        if selection.winner.is_some() || selection.below.is_some_and(|origin| d.origin >= origin) {
            continue;
        }
        if matches!(
            d.decl,
            Decl::Wide(_, CssWide::Revert) | Decl::CustomWide(_, CssWide::Revert)
        ) {
            selection.below = Some(d.origin);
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
    if declarations.iter().any(|d| d.important) {
        declarations.sort_by_key(|d| {
            (
                d.important,
                if d.important {
                    u8::MAX - d.origin as u8
                } else {
                    d.origin as u8
                },
            )
        });
    }
}
