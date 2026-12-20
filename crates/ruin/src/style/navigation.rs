//! CSS UI directional focus targets. The four slots are up, right, down and left.

use std::sync::Arc;

use crate::style::token::{Tok, is_ident, unescape};
use crate::style::values::Input;

/// The browsing context named by a directional focus property.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NavigationContext {
    #[default]
    Current,
    Root,
    Named(Arc<str>),
}

/// An explicit target; `None` in a navigation slot means `auto`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavigationTarget {
    pub id: Arc<str>,
    pub context: NavigationContext,
}

/// Absent on ordinary elements, shared when computed styles are cloned.
pub type Navigation = Option<Arc<[Option<NavigationTarget>; 4]>>;

pub(crate) fn set(style: &mut Navigation, side: usize, value: Option<NavigationTarget>) {
    if style.is_none() && value.is_none() {
        return;
    }
    Arc::make_mut(style.get_or_insert_with(|| Arc::new(Default::default())))[side] = value;
    if style.as_ref().is_some_and(|v| v.iter().all(Option::is_none)) {
        *style = None;
    }
}

pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<Option<NavigationTarget>> {
    if i.eat_ident("auto") {
        return Some(None);
    }
    let Tok::Hash(id) = i.peek()? else { return None };
    // A hash used as an ID selector must contain an identifier, not a numeric hash.
    if !is_ident(id) {
        return None;
    }
    i.eat(Tok::Hash(id));
    let context = if i.eat_ident("root") {
        NavigationContext::Root
    } else if i.eat_ident("current") || i.at_end() {
        NavigationContext::Current
    } else if let Some(Tok::Str(name)) = i.peek() {
        i.eat(Tok::Str(name));
        NavigationContext::Named(unescape(name).into())
    } else {
        return None;
    };
    Some(Some(NavigationTarget {
        id: crate::style::token::name_value(id).into(),
        context,
    }))
}
