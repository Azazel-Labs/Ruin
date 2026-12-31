//! `sibling-index()` and `sibling-count()`: where an element is among its parent's element children, from 1, and
//! how many there are. They're numbers only an element knows, so a declaration with one is kept as written, as one
//! with `var()` is, and each element's cascade puts its numbers in their places before parsing it. A pseudo-element
//! has its element's.

use crate::dom::{Atoms, Diagnostic, NodeId, SourceId, Span, Tree};
use crate::hash::SlimMap;

use crate::style::token::{Tok, Token, name_eq, tokenize};

/// Whether `name` is `sibling-index` or `sibling-count`.
pub(crate) fn is_tree_counting(name: &str) -> bool {
    name_eq(name, "sibling-index") || name_eq(name, "sibling-count")
}

/// Whether `text` has a `sibling-index()` or `sibling-count()`. Most values don't say `sibling-` at all, so most
/// aren't tokenized.
pub(crate) fn uses(text: &str) -> bool {
    let b = text.as_bytes();
    if !text.contains('\\') && !b.windows(8).any(|w| w.eq_ignore_ascii_case(b"sibling-")) {
        return false;
    }
    tokenize(text)
        .iter()
        .any(|t| matches!(t.tok, Tok::Function(f) if is_tree_counting(f)))
}

/// `text` with each `sibling-index()` and `sibling-count()` (with nothing in its parentheses) as the number
/// `index` or `count` gives, or `None` if it has neither.
pub(crate) fn replace(text: &str, index: impl FnOnce() -> (u32, u32)) -> Option<String> {
    if !uses(text) {
        return None;
    }
    let toks = tokenize(text);
    let (i, n) = index();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut k = 0;
    while k < toks.len() {
        let Tok::Function(f) = toks[k].tok else {
            k += 1;
            continue;
        };
        let close = (k + 1..toks.len()).find(|&j| toks[j].tok != Tok::Whitespace);
        let Some(close) = close.filter(|&j| toks[j].tok == Tok::RParen && is_tree_counting(f)) else {
            k += 1;
            continue;
        };
        let (start, end) = (toks[k].span.start as usize, toks[close].span.end as usize);
        out.push_str(&text[last..start]);
        // A space keeps the number from running into what's around it (`.` before, a unit after).
        let joins = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || "-+.%\\_".contains(c) || !c.is_ascii());
        if joins(text[..start].chars().next_back()) {
            out.push(' ');
        }
        let v = if name_eq(f, "sibling-index") { i } else { n };
        out.push_str(&v.to_string());
        if joins(text[end..].chars().next()) {
            out.push(' ');
        }
        last = end;
        k = close + 1;
    }
    out.push_str(&text[last..]);
    Some(out)
}

/// Whether the tokens of a declaration's value have a tree-counting function, checking each has nothing in its
/// parentheses: `None` if one has.
pub(crate) fn in_value(toks: &[Token<'_>]) -> Option<bool> {
    let mut found = false;
    for (k, t) in toks.iter().enumerate() {
        if let Tok::Function(f) = t.tok
            && is_tree_counting(f)
        {
            found = true;
            toks[k + 1..]
                .iter()
                .find(|t| t.tok != Tok::Whitespace)
                .is_some_and(|t| t.tok == Tok::RParen)
                .then_some(())?;
        }
    }
    Some(found)
}

/// Whether `decl` is kept as written for a tree-counting function in it.
pub(crate) fn pending(decl: &crate::style::props::Decl) -> bool {
    matches!(decl, crate::style::props::Decl::Pending { value, .. } if uses(value))
}

/// The warning for a tree-counting function where there's no element to count: in `place`.
pub(crate) fn unsupported_in(source: SourceId, span: Span, place: &str) -> Diagnostic {
    Diagnostic::warning(
        "unsupported-value",
        source,
        span,
        format!("`sibling-index()` and `sibling-count()` aren't supported in {place}; the declaration is ignored"),
    )
    .with_help(
        "register a custom property with @property (syntax '<integer>'), set it to `sibling-index()` on the \
         element, and read it here with var()",
    )
}

/// What finding elements' places among their siblings keeps for the next element in one cascade, which styles
/// siblings one after another: the last element found in each parent, with its index, and each parent's count.
/// It holds only while the tree doesn't change: [`Memo::clear`] it for each cascade.
#[derive(Clone, Debug, Default)]
pub(crate) struct Memo {
    last: SlimMap<NodeId, (NodeId, u32)>,
    counts: SlimMap<NodeId, u32>,
}

impl Memo {
    pub(crate) fn clear(&mut self) {
        self.last.clear();
        self.counts.clear();
    }

    /// Element `node`'s index among its parent's element children, from 1, and how many there are.
    pub(crate) fn of(&mut self, tree: &Tree, node: NodeId) -> (u32, u32) {
        let Some(parent) = tree.node(node).parent() else {
            return (1, 1);
        };
        let known = self.last.get(&parent).copied();
        let mut index = 1;
        let mut cur = node;
        while let Some(s) = tree.node(cur).prev_sibling() {
            if let Some((n, i)) = known
                && n == s
            {
                index += i;
                break;
            }
            if tree.element(s).is_some() {
                index += 1;
            }
            cur = s;
        }
        self.last.insert(parent, (node, index));
        let count = *self
            .counts
            .entry(parent)
            .or_insert_with(|| tree.children(parent).filter(|&c| tree.element(c).is_some()).count() as u32);
        (index, count)
    }
}

/// An element's place among its siblings, for its cascade: found once a value asks for it.
pub(crate) struct Siblings<'a> {
    pub(crate) tree: &'a Tree,
    names: &'a Atoms,
    pub(crate) node: NodeId,
    /// Whether it's a pseudo-element's cascade.
    pub(crate) generated: bool,
    pub(crate) memo: &'a mut Memo,
    /// Its index and count, once asked for.
    pub(crate) found: Option<(u32, u32)>,
    /// Whether they were asked for since this was last cleared, or a `random()` that's the element's own.
    pub(crate) asked: bool,
    /// Whether the element's style is no other's: it has a `random()` of its own, or read an attribute.
    pub(crate) alone: bool,
    /// Where the next `random()` is (see [`Siblings::start`]).
    pub(crate) place: super::random::Place,
}

impl<'a> Siblings<'a> {
    pub(crate) fn new(tree: &'a Tree, names: &'a Atoms, node: NodeId, memo: &'a mut Memo) -> Self {
        Siblings {
            tree,
            names,
            node,
            generated: false,
            memo,
            found: None,
            asked: false,
            alone: false,
            place: super::random::Place::default(),
        }
    }

    /// Goes on to a value of `property`'s, of the element's pseudo-element `pseudo` (0 for itself).
    pub(crate) fn start(&mut self, property: &str) {
        self.place.property = super::random::hash(property);
        self.place.index = 0;
    }

    /// Goes on to pseudo-element `kind`, or the element for 0.
    pub(crate) fn pseudo(&mut self, kind: u32) {
        self.generated = kind != 0;
        self.place.element = self.tree.number(self.node) ^ u64::from(kind) << 32;
    }

    /// The element's attribute `name`, or its originating element's for a pseudo-element.
    pub(crate) fn attribute(&mut self, name: &str) -> Option<&'a str> {
        self.alone = true;
        // Ruin keeps every attribute's name in lowercase.
        let name = self.names.get(&crate::style::token::lowercase(name))?;
        Some(&self.tree.element(self.node)?.attr(name)?.value)
    }

    /// `text` with what only an element knows in it worked out: [`replace`] with its numbers, and its `random()`s.
    pub(crate) fn replace(&mut self, text: &str) -> Option<String> {
        let counted = self.count(text);
        let mut own = false;
        let drawn = super::random::replace(counted.as_deref().unwrap_or(text), &mut self.place, &mut own);
        self.asked |= own;
        self.alone |= own;
        drawn.or(counted)
    }

    fn count(&mut self, text: &str) -> Option<String> {
        replace(text, || {
            self.asked = true;
            let (tree, node) = (self.tree, self.node);
            *self.found.get_or_insert_with(|| self.memo.of(tree, node))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_only_empty_calls() {
        let at = || (3, 7);
        assert_eq!(
            replace("calc(10px * sibling-index())", at).as_deref(),
            Some("calc(10px * 3)")
        );
        assert_eq!(
            replace("calc(sibling-count( ) / 2)", at).as_deref(),
            Some("calc(7 / 2)")
        );
        assert_eq!(replace("SIBLING-INDEX()", at).as_deref(), Some("3"));
        assert_eq!(
            replace("calc(sibling-index()px)", at).as_deref(),
            Some("calc(3 px)"),
            "no new dimension"
        );
        assert_eq!(replace("sibling-index(1)", at).as_deref(), Some("sibling-index(1)"));
        assert_eq!(replace("calc(1px + 2px)", at), None);
        assert_eq!(replace("\"sibling-index()\"", at), None, "a string isn't a call");
        assert_eq!(in_value(&tokenize("calc(sibling-index() * 1px)")), Some(true));
        assert_eq!(in_value(&tokenize("sibling-count(2)")), None);
        assert_eq!(in_value(&tokenize("1px")), Some(false));
    }

    #[test]
    fn counts_element_siblings() {
        let mut atoms = Atoms::default();
        let html = "<ul><li>a</li> text <li>b</li><!-- c --><li>c</li></ul>";
        let tree = crate::dom::parse(SourceId(0), html, &mut atoms).tree;
        let ul = tree
            .descendants(tree.root())
            .find(|&n| tree.element(n).is_some_and(|e| atoms.name(e.tag) == "ul"))
            .unwrap();
        let items: Vec<_> = tree.children(ul).filter(|&n| tree.element(n).is_some()).collect();
        let mut memo = Memo::default();
        assert_eq!(memo.of(&tree, items[0]), (1, 3));
        assert_eq!(memo.of(&tree, items[1]), (2, 3));
        assert_eq!(memo.of(&tree, items[2]), (3, 3));
        // Out of order too.
        assert_eq!(memo.of(&tree, items[1]), (2, 3));
        memo.clear();
        assert_eq!(memo.of(&tree, items[2]), (3, 3));
    }
}
