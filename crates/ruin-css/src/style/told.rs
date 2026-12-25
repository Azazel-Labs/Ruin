//! What an attribute told: whether a value came from an `attr()`, or was chosen by one, so that no URL does.
//!
//! What an element says of itself may be secret, and a URL that depended on it would tell it to whoever is at the
//! address. A custom property may hold such a value, pass it to the element's descendants, and give it to a transition
//! or an animation, so the value itself says so: a comment before it, which no parser sees, names the attribute. Text
//! put together from it has the comment too, and what's computed from its tokens gets it again ([`kept`]). One in a
//! value a page or an attribute wrote only makes it a value that can't have a URL.

use super::token::{Tok, name_eq, tokenize};
use std::borrow::Cow;

/// Starts the comment: no one writes this character by chance.
const START: &str = "/*\u{1}";
const END: &str = "*/";

/// The attribute that told what's in `text`, if one did: the first.
pub fn by(text: &str) -> Option<&str> {
    if !text.as_bytes().contains(&1) {
        return None;
    }
    let from = text.find(START)? + START.len();
    Some(&text[from..from + text[from..].find(END).unwrap_or(0)])
}

/// `text` as attribute `name` told it: said once, at its start.
pub fn mark(name: &str, text: &str) -> String {
    let name: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    format!("{START}{name}{END}{}", bare(text).trim())
}

/// `made`, which was made from `text`, saying what `text` does.
pub fn kept(text: &str, made: String) -> String {
    match by(text) {
        Some(name) => mark(name, &made),
        None => made,
    }
}

/// `text`, saying it once if it does: at its start, where [`plain`] finds it.
pub fn settled(text: String) -> String {
    match by(&text) {
        Some(name) => mark(name, &text),
        None => text,
    }
}

/// [`settled`] text as it's shown and compared.
pub fn plain(text: &str) -> &str {
    match text.strip_prefix(START).and_then(|t| t.split_once(END)) {
        Some((_, text)) => text,
        None => text,
    }
}

/// `text` without it, wherever it says so.
pub fn bare(text: &str) -> Cow<'_, str> {
    if by(text).is_none() {
        return Cow::Borrowed(text);
    }
    let mut parts = text.split(START);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        // What was apart stays apart.
        super::cascade::resolve::push_apart(&mut out, part.split_once(END).map_or("", |(_, rest)| rest));
    }
    Cow::Owned(out)
}

/// Whether `text` has a URL in it.
pub(crate) fn has_url(text: &str) -> bool {
    tokenize(text)
        .iter()
        .any(|t| matches!(t.tok, Tok::Url(_)) || matches!(t.tok, Tok::Function(f) if takes_url(f)))
}

/// Whether what's in function `f` may be a URL, a string too.
pub(crate) fn takes_url(f: &str) -> bool {
    ["url", "src", "image", "image-set", "-webkit-image-set"]
        .iter()
        .any(|n| name_eq(f, n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_says_which_attribute_told_it() {
        let told = mark("data-x", "1px");
        assert_eq!((by(&told), plain(&told), &*bare(&told)), (Some("data-x"), "1px", "1px"));
        assert_eq!(by("1px /* data-x */"), None);
        // Said again of what it's put in, and once.
        let both = settled(format!("0 {told} {}", mark("b", "2px")));
        assert_eq!((by(&both), plain(&both)), (Some("data-x"), "0 1px 2px"));
        assert_eq!(kept(&both, "3px".into()), mark("data-x", "3px"));
        assert_eq!(kept("1px", "3px".into()), "3px");
        // Tokens apart stay apart, and a name can't end the comment.
        assert_eq!(bare(&format!("a{}", mark("x", "b"))), "a/**/b");
        assert_eq!(plain(&mark("x*/y", "1")), "1");
        // One cut short still counts.
        assert_eq!(by("\u{1}"), None);
        assert_eq!(by("/*\u{1}abc"), Some(""));
        assert_eq!(mark("x", " "), mark("x", ""));
    }
}
