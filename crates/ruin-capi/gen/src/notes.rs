//! What the sources say about the C API for wrappers, that C's types don't.
//!
//! A note is written `#[cfg_attr(abi, ...)]` on a function, a type, a field or, for a whole module, as
//! `#![cfg_attr(abi, ...)]` at its top. Nothing sets the `abi` cfg, so rustc skips what's in it and only this
//! generator reads it. On a function, or on the function type a callback names:
//!
//! - `out(a, b)`: these pointers are written to. A pointer named `out`, or starting with `out_`, needs no note.
//! - `inout(a)`: this one is read and written.
//! - `optional(a)`: null, or `RUIN_NO_NODE` for an element, is allowed for it and means something, which the docs say.
//! - `required(out)`: null is refused for an out pointer, which otherwise skips what it's for.
//! - `count(a = width * height * 4)`: how many `a` points to, where no `count` or `len` comes right after it.
//! - `total(out = count)`: how many there were for `out`, which holds only as many as its count says.
//! - `host(window)`: a pointer of the host's that isn't a callback's `data`.
//! - `values(button = RuinButton)`: the constants it's one of; `values(returns = ...)` for the result.
//! - `returns(owned)`: the handle returned is the caller's to free; `returns(borrowed)`: it's another handle's.
//! - `returns(forever)`, `returns(until_next_failure)`: how long a string lasts when no handle holds it.
//! - `returns(optional)`: a string whose null pointer means there's none, unlike an empty one.
//! - `fails(-1)`: what it returns on a failure, where that isn't zero, false or null; `fails(never)`; or
//!   `fails("in words")`.
//! - `free_before(doc)`: what it returns is freed before that handle is.
//! - `element(get)`, `element(set)` or `element(method)`: what a function that takes a document and an element is to the
//!   element, in a language with a type for one. Its name there is the function's after `ruin_document_`, or the one
//!   given (`element(get = text)`). `element(no = "why")`: it isn't the element's own. On a module, that's for all of its
//!   functions.
//! - `called(during)`, `called(later)`, `called(once)` or `called(by_host)`, on a callback: during the call it's
//!   given to, until what it's registered with is gone, once at the end, or Ruin's own, which the host calls.
//!   `called(later, any_thread)`: from any thread, and from several at once.
//!
//! On an opaque struct: `scoped` for a handle that's valid only in the callback given it, and `thread(any)` or
//! `thread(owner)` where it isn't used by one thread at a time. On a field: `optional`, `inout` and
//! `values(RuinMods)`. On a module: `values(RuinButton = RUIN_BUTTON_*)` names a group of its constants, of which a
//! number is one, and `flags(RuinMods = RUIN_MOD_*)` one whose constants are or'ed together. A group lists names and
//! prefixes, `!NAME` leaving one out; a constant is in the group that matches the most of its name.

use proc_macro2::{TokenStream, TokenTree};
use syn::punctuated::Punctuated;
use syn::{Attribute, Meta, Token};

/// One entry of a note: a name alone (`out(a)`), or a name and what it's given (`count(a = 4)`).
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    name: String,
    value: Option<String>,
}

/// The notes on an item.
#[derive(Debug, Default)]
pub struct Notes(Vec<(String, Vec<Entry>)>);

impl Notes {
    /// The notes among `attrs`, which may be any of `known`.
    pub fn read(attrs: &[Attribute], known: &[&str]) -> Result<Notes, String> {
        let mut notes = Vec::new();
        for a in attrs.iter().filter(|a| a.path().is_ident("cfg_attr")) {
            let metas = a
                .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
                .map_err(|e| format!("can't read a cfg_attr: {e}"))?;
            if !matches!(metas.first(), Some(Meta::Path(p)) if p.is_ident("abi")) {
                continue;
            }
            for m in metas.into_iter().skip(1) {
                let name = m.path().get_ident().map(ToString::to_string).unwrap_or_default();
                if !known.contains(&name.as_str()) {
                    return Err(format!(
                        "`{name}` isn't a note it can have: it takes {}",
                        known.join(", ")
                    ));
                }
                let entries = match m {
                    Meta::Path(_) => Vec::new(),
                    Meta::List(l) => entries(l.tokens),
                    Meta::NameValue(_) => return Err(format!("write the note as {name}(...)")),
                };
                notes.push((name, entries));
            }
        }
        Ok(Notes(notes))
    }

    /// Whether note `note` is here with nothing given (`optional`), or names `name` (`optional(a)`).
    pub fn has(&self, note: &str, name: &str) -> bool {
        self.all(note).any(|e| e.name == name) || self.0.iter().any(|(n, e)| n == note && e.is_empty())
    }

    /// What note `note` gives `name`: `4`, of `count(a = 4)`.
    pub fn value(&self, note: &str, name: &str) -> Option<&str> {
        self.all(note).find(|e| e.name == name).and_then(|e| e.value.as_deref())
    }

    /// The first entry of note `note`, as it's written.
    pub fn first(&self, note: &str) -> Option<&str> {
        self.all(note).next().map(|e| e.name.as_str())
    }

    /// Note `note`'s entries that give something, in order.
    pub fn pairs(&self, note: &str) -> impl Iterator<Item = (&str, &str)> {
        self.all(note)
            .filter_map(|e| Some((e.name.as_str(), e.value.as_deref()?)))
    }

    /// Note `note`'s entries, each a name and what it gives it, if anything.
    pub fn entries(&self, note: &str) -> Vec<(&str, Option<&str>)> {
        self.all(note).map(|e| (e.name.as_str(), e.value.as_deref())).collect()
    }

    /// Fails unless each entry of the notes `about` names one of `names`.
    pub fn check(&self, about: &[&str], names: &[&str]) -> Result<(), String> {
        for (note, entries) in self.0.iter().filter(|(n, _)| about.contains(&n.as_str())) {
            if let Some(e) = entries.iter().find(|e| !names.contains(&e.name.as_str())) {
                return Err(format!("its note {note}({}) names no parameter", e.name));
            }
        }
        Ok(())
    }

    fn all<'a, 'n>(&'a self, note: &'n str) -> impl Iterator<Item = &'a Entry> + use<'a, 'n> {
        self.0.iter().filter(move |(n, _)| n == note).flat_map(|(_, e)| e)
    }
}

/// `a, b = c * 4` as entries.
fn entries(tokens: TokenStream) -> Vec<Entry> {
    let mut all = vec![(TokenStream::new(), None::<TokenStream>)];
    for t in tokens {
        let last = all.len() - 1;
        match &t {
            TokenTree::Punct(p) if p.as_char() == ',' => all.push(Default::default()),
            TokenTree::Punct(p) if p.as_char() == '=' && all[last].1.is_none() => {
                all[last].1 = Some(TokenStream::new())
            }
            _ => match &mut all[last] {
                (_, Some(value)) => value.extend([t]),
                (name, None) => name.extend([t]),
            },
        }
    }
    all.into_iter()
        .filter(|(name, _)| !name.is_empty())
        .map(|(name, value)| Entry {
            name: name.to_string(),
            value: value.map(|v| v.to_string()),
        })
        .collect()
}

/// Whether a group's pattern, names and prefixes such as `RUIN_NAV_* !RUIN_NAV_MAX`, takes constant `name`, and how
/// much of the name what matched it spells out.
pub fn group_match(pattern: &str, name: &str) -> Option<usize> {
    let pattern = pattern.replace(" *", "*").replace("! ", "!");
    let mut best = None;
    for word in pattern.split_whitespace() {
        if word.strip_prefix('!') == Some(name) {
            return None;
        }
        let matched = match word.strip_suffix('*') {
            Some(prefix) if name.starts_with(prefix) => prefix.len(),
            None if word == name => usize::MAX,
            _ => continue,
        };
        best = best.max(Some(matched));
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_read_from_cfg_attr() {
        let f: syn::ItemFn = syn::parse_quote! {
            #[cfg_attr(abi, out(a, b), count(p = width * height * 4), fails(-1))]
            #[cfg_attr(feature = "x", inline)]
            fn f() {}
        };
        let notes = Notes::read(&f.attrs, &["out", "count", "fails"]).expect("reads");
        assert!(notes.has("out", "a") && notes.has("out", "b") && !notes.has("out", "p"));
        assert_eq!(notes.value("count", "p"), Some("width * height * 4"));
        assert_eq!(notes.first("fails").map(|s| s.replace(' ', "")).as_deref(), Some("-1"));
        assert!(notes.check(&["out"], &["a"]).is_err());
        assert!(Notes::read(&f.attrs, &["out"]).is_err());
    }

    #[test]
    fn a_group_takes_names_and_prefixes() {
        assert_eq!(group_match("RUIN_A_ *", "RUIN_A_ONE"), Some(7));
        assert_eq!(group_match("RUIN_A_ * ! RUIN_A_ONE", "RUIN_A_ONE"), None);
        assert_eq!(group_match("RUIN_A RUIN_B", "RUIN_B"), Some(usize::MAX));
        assert_eq!(group_match("RUIN_A", "RUIN_B"), None);
    }
}
