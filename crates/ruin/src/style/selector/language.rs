//! Inherited content languages and Selectors 4 extended language-range matching.
use super::*;
use crate::hash::FastMap;

pub(crate) mod canonical;
mod registry;
#[cfg(test)]
mod tests;

/// One :lang() test: OR between its language ranges, AND with other tests on the compound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Language {
    pub(crate) attribute: Atom,
    ranges: Vec<String>,
}

#[derive(Debug, Default)]
pub(super) struct Cache {
    owners: FastMap<NodeId, Option<NodeId>>,
    tags: FastMap<NodeId, String>,
    path: Vec<NodeId>,
    #[cfg(test)]
    visits: usize,
}

impl Cache {
    fn owner(&mut self, tree: &Tree, node: NodeId, attr: Atom) -> Option<NodeId> {
        self.path.clear();
        let mut at = Some(node);
        let owner = loop {
            let Some(n) = at else { break None };
            if let Some(&known) = self.owners.get(&n) {
                break known;
            }
            #[cfg(test)]
            {
                self.visits += 1;
            }
            self.path.push(n);
            // An explicit empty language stops inheritance, just like a nonempty one.
            if tree.element(n).is_some_and(|e| e.attr(attr).is_some()) {
                break Some(n);
            }
            at = tree.node(n).parent();
        };
        for n in self.path.drain(..) {
            self.owners.insert(n, owner);
        }
        owner
    }
}

impl Language {
    pub(super) fn matches(&self, tree: &Tree, node: NodeId, ma: &MatchAtoms) -> bool {
        let mut cache = ma.languages.borrow_mut();
        let Some(owner) = cache.owner(tree, node, self.attribute) else {
            return self.ranges.iter().any(String::is_empty);
        };
        let tag = cache.tags.entry(owner).or_insert_with(|| {
            canonical::extlang(
                &tree
                    .element(owner)
                    .expect("language owner is an element")
                    .attr(self.attribute)
                    .expect("language owner has its attribute")
                    .value,
            )
        });
        self.ranges.iter().any(|range| extended(range, tag))
    }
}

/// RFC 4647 section 3.3.2, with Selectors 4's explicit unknown-language handling.
fn extended(range: &str, tag: &str) -> bool {
    if tag.is_empty() || range.is_empty() {
        return tag == range;
    }
    let mut ranges = range.split('-');
    let mut tags = tag.split('-');
    let first = ranges.next().expect("split always has a first subtag");
    if first != "*" && !first.eq_ignore_ascii_case(tags.next().unwrap_or_default()) {
        return false;
    }
    if first == "*" {
        tags.next();
    }
    for part in ranges {
        if part == "*" {
            continue;
        }
        loop {
            let Some(subtag) = tags.next() else {
                return false;
            };
            if part.eq_ignore_ascii_case(subtag) {
                break;
            }
            if subtag.len() == 1 && subtag.as_bytes()[0].is_ascii_alphanumeric() {
                return false;
            }
        }
    }
    true
}

pub(super) fn parse(toks: &[Token<'_>], span: Span, atoms: &mut Atoms) -> Result<Language, SelectorError> {
    let mut ranges = Vec::new();
    for part in logical::items(toks) {
        let part = trim_ws(part);
        let value = match part {
            [
                Token {
                    tok: Tok::Ident(raw), ..
                },
            ] => crate::style::token::name_value(raw).into_owned(),
            [Token { tok: Tok::Str(raw), .. }] => crate::style::token::unescape(raw),
            _ => {
                return Err(err(
                    span,
                    "`:lang()` takes a nonempty list of identifiers or strings",
                    Some("quote language ranges containing wildcards, for example :lang(\"*-Latn\")"),
                ));
            }
        };
        ranges.push(canonical::extlang(&value));
    }
    Ok(Language {
        attribute: atoms.intern("lang"),
        ranges,
    })
}
