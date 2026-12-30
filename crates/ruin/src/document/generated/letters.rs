//! `::first-letter`: finding the letter a block's text starts with, and giving it a box of its own before the rest of
//! its text node ([`Tree::set_first_letter`]).

use ruin_css::grapheme;

use super::*;
use crate::dom::{LETTER, Letter};
use crate::style::computed::{Display, Float, WhiteSpaceCollapse};

mod punctuation;

/// Makes, restyles, moves or removes `::first-letter` boxes so each block that has a style for one has it at the
/// start of its text. `owners` are the elements that may have such a style; those that don't are taken out.
pub(super) fn sync(
    tree: &mut Tree,
    atoms: &mut Atoms,
    styles: &mut Styles,
    owners: &mut Vec<NodeId>,
    changed: &mut Option<Changed<'_>>,
) {
    owners.sort_unstable();
    owners.dedup();
    owners.retain(|&n| tree.get(n).is_some() && style_of(styles, n).is_some());
    // By the text each letter starts.
    let mut want: ByNode<Place> = ByNode::default();
    for &owner in owners.iter() {
        let Some(p) = place(tree, atoms, styles, owner) else {
            continue;
        };
        // Of blocks that start with the same text, the innermost's rules style it.
        match want.get_mut(p.letter.text) {
            Some(w) if tree.is_inside(owner, w.letter.owner) => *w = p,
            Some(_) => {}
            None => want.push(p.letter.text, p),
        }
    }
    // Texts to lay out again: more or less of them is a letter's now.
    let mut relaid = Vec::new();
    let have: Vec<(NodeId, NodeId, Letter)> = tree.first_letters().collect();
    for (parent, node, old) in have {
        let kept = want
            .get_mut(old.text)
            .filter(|w| (w.parent, w.letter.before) == (parent, old.before));
        let Some(w) = kept else {
            remove(tree, styles, parent, node, changed);
            relaid.push(old.text);
            continue;
        };
        w.made = true;
        let made = style(styles, w);
        let (differs, layout, recolor) = styles.set_own(node, &made);
        if let Some(c) = changed.as_mut().filter(|_| differs) {
            c.changes.push(StyleChange { node, layout, recolor });
        }
        if w.letter != old {
            tree.move_first_letter(parent, w.letter);
        }
        if w.letter.len != old.len {
            relaid.push(old.text);
        }
        let text = letter_text(tree, w.letter);
        children::sync(tree, atoms, styles, node, &text, &[], changed);
    }
    for w in want.iter().filter(|w| !w.made) {
        let made = style(styles, w);
        let e = tree.create(
            NodeKind::Element(Element::new(atoms.intern(TAGS[LETTER]))),
            Span::default(),
        );
        let text = letter_text(tree, w.letter);
        children::sync(tree, atoms, styles, e, &text, &[], changed);
        tree.set_first_letter(w.parent, e, w.letter);
        styles.set_own(e, &made);
        if let Some(c) = changed.as_mut() {
            c.splices.parent(w.parent);
            c.changes.push(StyleChange {
                node: e,
                layout: true,
                recolor: false,
            });
        }
        relaid.push(w.letter.text);
    }
    if let Some(c) = changed.as_mut().filter(|_| !relaid.is_empty()) {
        let mut had: FastSet<NodeId> = c.texts.iter().copied().collect();
        c.texts
            .extend(relaid.into_iter().filter(|&n| tree.get(n).is_some() && had.insert(n)));
    }
}

fn style_of(styles: &Styles, owner: NodeId) -> Option<&ComputedStyle> {
    styles.get(owner)?.generated.as_deref()?.first_letter.as_deref()
}

/// Where a letter's box goes.
struct Place {
    parent: NodeId,
    /// The element its text is in.
    around: NodeId,
    letter: Letter,
    made: bool,
}

/// The box's style: as its owner's rules have it, inheriting from the element its text is in.
fn style(styles: &Styles, w: &Place) -> ComputedStyle {
    let owner = styles.get(w.letter.owner).expect("a styled owner");
    let own = style_of(styles, w.letter.owner).expect("a letter's style");
    match styles.get(w.around) {
        Some(around) if w.around != w.letter.owner => own.rebased(owner, around),
        _ => own.clone(),
    }
}

fn letter_text(tree: &Tree, letter: Letter) -> String {
    tree.node(letter.text).text().unwrap_or_default()[..letter.len].to_owned()
}

fn remove(tree: &mut Tree, styles: &mut Styles, parent: NodeId, node: NodeId, changed: &mut Option<Changed<'_>>) {
    for d in tree.with_generated(node) {
        styles.forget(d);
        if let Some(c) = changed.as_mut() {
            c.splices.removed.push(d);
        }
    }
    tree.remove(node);
    if let Some(c) = changed.as_mut() {
        c.splices.parent(parent);
    }
}

/// What a look for a block's first letter found.
enum Found {
    /// Text node `text`, whose first `len` bytes are the letter and what goes with it.
    Letter {
        text: NodeId,
        len: usize,
    },
    /// Something else its first line starts with.
    Other,
    Nothing,
}

/// Where the first letter of `owner`'s text goes, if its first line starts with one.
fn place(tree: &Tree, atoms: &Atoms, styles: &Styles, owner: NodeId) -> Option<Place> {
    // What's in a text field is laid out as its caret needs it.
    if tree.ancestors(owner).chain([owner]).any(|n| own_text(tree, atoms, n)) {
        return None;
    }
    let mut path = vec![owner];
    let Found::Letter { text, len } = find(tree, atoms, styles, &mut path) else {
        return None;
    };
    let around = *path.last().expect("the owner");
    let mut p = Place {
        parent: around,
        around,
        letter: Letter {
            owner,
            before: text,
            text,
            len,
        },
        made: false,
    };
    // A float isn't in a line: it goes before what the text is in, in the block whose line that starts.
    if style_of(styles, owner)?.float != Float::None {
        let block = path.iter().rposition(|&n| is_block(styles, n))?;
        p.parent = path[block];
        p.letter.before = path.get(block + 1).copied().unwrap_or(text);
    }
    Some(p)
}

pub(super) fn is_block(styles: &Styles, node: NodeId) -> bool {
    styles
        .get(node)
        .is_some_and(|s| matches!(s.display.inner(), Display::Block | Display::FlowRoot))
}

/// Whether element `node` lays out text of its own rather than what's in it: a form control, or a part of one.
pub(super) fn own_text(tree: &Tree, atoms: &Atoms, node: NodeId) -> bool {
    let Some(tag) = tree.element(node).map(|e| atoms.name(e.tag)) else {
        return false;
    };
    tag.starts_with("ruin-")
        || matches!(
            tag,
            "input" | "textarea" | "select" | "img" | "svg" | "canvas" | "lottie" | "video" | "br" | "math"
        )
}

/// Looks for a first letter in the last element of `path`, in it and in the inline elements and blocks that come
/// first in it; `path` then leads to the element with the text.
fn find(tree: &Tree, atoms: &Atoms, styles: &Styles, path: &mut Vec<NodeId>) -> Found {
    let node = *path.last().expect("an element");
    let Some(style) = styles.get(node) else {
        return Found::Nothing;
    };
    let (collapses, breaks) = match style.white_space.collapse {
        WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::Discard => (true, false),
        WhiteSpaceCollapse::PreserveBreaks => (true, true),
        _ => (false, true),
    };
    let white = |c| matches!(c, ' ' | '\t') || !breaks && matches!(c, '\n' | '\r');
    for child in tree.rendered(node) {
        if let Some(t) = tree.node(child).text() {
            if t.is_empty() || collapses && t.chars().all(white) {
                continue;
            }
            let dutch = style.text_spacing().language.primary() == "nl";
            return match first_letter(t, breaks, dutch) {
                Some(len) => Found::Letter { text: child, len },
                None => Found::Other,
            };
        }
        let Some(s) = styles.get(child) else { continue };
        if s.display == Display::None
            || s.marker.is_some()
            || s.display != Display::Contents && (s.float != Float::None || s.position.out_of_flow())
            || tree.first_letter(child).is_some()
        {
            continue;
        }
        let flows = matches!(
            s.display,
            Display::Inline
                | Display::Contents
                | Display::InlineListItem
                | Display::Ruby
                | Display::Block
                | Display::FlowRoot
                | Display::ListItem
        );
        if !flows || own_text(tree, atoms, child) {
            return Found::Other;
        }
        path.push(child);
        match find(tree, atoms, styles, path) {
            // What comes after an empty block isn't in the first line.
            Found::Nothing if !matches!(s.display, Display::Inline | Display::Ruby | Display::Contents) => {
                return Found::Other;
            }
            Found::Nothing => path.pop(),
            found => return found,
        };
    }
    Found::Nothing
}

/// How many bytes of `text` its first letter takes, with the white space before it and the punctuation around it, as
/// CSS Pseudo-Elements 4 has it; `None` when it starts with something else. `breaks` is whether its line feeds break
/// lines, and `dutch` whether IJ is one letter. Text that's only punctuation has that styled: the letter it goes with
/// is in another element.
fn first_letter(text: &str, breaks: bool, dutch: bool) -> Option<usize> {
    let rest = |at: usize| text[at..].chars().next();
    let white = |c| matches!(c, ' ' | '\t') || !breaks && matches!(c, '\n' | '\r');
    let mut at = 0;
    while rest(at).is_some_and(white) {
        at += 1;
    }
    // Where the punctuation before the letter ends.
    let mut before = None;
    while let Some(c) = rest(at) {
        if punctuation(c).is_some() {
            at = grapheme::next(text, at);
            before = Some(at);
        } else if before.is_some() && (white(c) || space(c)) {
            at += c.len_utf8();
        } else {
            break;
        }
    }
    let first = rest(at).filter(|&c| !c.is_whitespace() || c.is_control() && !matches!(c, '\t' | '\n' | '\r'));
    if first.is_none() {
        return before;
    }
    at = match dutch && (text[at..].starts_with("IJ") || text[at..].starts_with("ij")) {
        true => grapheme::next(text, at + 1),
        false => grapheme::next(text, at),
    };
    let mut end = at;
    while let Some(c) = rest(at) {
        if punctuation(c) == Some(Punctuation::Other) {
            at = grapheme::next(text, at);
            end = at;
        } else if space(c) && !matches!(c, ' ' | '\u{a0}') {
            at += c.len_utf8();
        } else {
            break;
        }
    }
    Some(end)
}

/// Whether `c` is a space (Unicode's category Zs) that may stand between a letter and its punctuation.
fn space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}'
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Punctuation {
    /// An opening bracket or a dash (Ps and Pd), which goes with what's after it.
    Opens,
    Other,
}

/// What punctuation `c` is, if it's any (Unicode's categories P).
fn punctuation(c: char) -> Option<Punctuation> {
    let kind = |opens| if opens { Punctuation::Opens } else { Punctuation::Other };
    if c.is_ascii() {
        let symbol = matches!(c, '$' | '+' | '<' | '=' | '>' | '^' | '`' | '|' | '~');
        return (c.is_ascii_punctuation() && !symbol).then(|| kind(matches!(c, '(' | '[' | '{' | '-')));
    }
    let c = u32::from(c);
    let after = punctuation::RUNS.partition_point(|r| r >> 8 <= c);
    let run = punctuation::RUNS[after.checked_sub(1)?];
    (c - (run >> 8) <= run >> 1 & 0x7f).then(|| kind(run & 1 == 1))
}

#[cfg(test)]
mod tests {
    use super::{Punctuation, first_letter, punctuation};

    #[test]
    fn a_first_letter_has_the_punctuation_around_it() {
        for (text, letter) in [
            ("Once", "O"),
            ("  \n Once", "  \n O"),
            ("“Once” more", "“O"),
            ("«\u{a0}Bonjour", "«\u{a0}B"),
            ("(a) first", "(a)"),
            ("A. B", "A."),
            ("I-beam", "I"),
            ("f(x)", "f"),
            ("e\u{301}t", "e\u{301}"),
            ("👨\u{200d}👩\u{200d}👧 us", "👨\u{200d}👩\u{200d}👧"),
            ("$5", "$"),
            ("— he said", "— h"),
            ("—\n  he said", "—\n  h"),
            ("¿Qué?", "¿Q"),
            ("T‘est", "T‘"),
            ("T\u{a0}»est", "T"),
            ("T\u{2003}.est", "T\u{2003}."),
            ("T.\u{2003}est", "T."),
            ("「東京」", "「東"),
            ("༼ཨ༽", "༼ཨ༽"),
            ("x", "x"),
            ("“ ", "“"),
            ("...", "..."),
            ("IJs", "I"),
        ] {
            assert_eq!(
                first_letter(text, false, false).map(|n| &text[..n]),
                Some(letter),
                "{text:?}"
            );
        }
        for text in ["", " \n", "\u{a0}A", " \u{a0}A", "\u{2003}A", "\u{3000}東"] {
            assert_eq!(first_letter(text, false, false), None, "{text:?}");
        }
    }

    #[test]
    fn lines_and_languages_matter() {
        assert_eq!(first_letter("  A", true, false), Some(3));
        assert_eq!(first_letter("\nA", true, false), None);
        assert_eq!(first_letter("—\nA", true, false), Some(3));
        for (text, len) in [("IJsselmeer", 2), ("ijs", 2), ("“IJs”", 5), ("Ijotalen", 1), ("Jij", 1)] {
            assert_eq!(first_letter(text, false, true), Some(len), "{text:?}");
        }
    }

    #[test]
    fn punctuation_is_unicodes() {
        for (c, kind) in [
            ('!', Some(Punctuation::Other)),
            ('-', Some(Punctuation::Opens)),
            ('~', None),
            ('a', None),
            ('\u{80}', None),
            ('¡', Some(Punctuation::Other)),
            ('–', Some(Punctuation::Opens)),
            ('\u{2044}', None),
            ('〔', Some(Punctuation::Opens)),
            ('〕', Some(Punctuation::Other)),
            ('\u{10100}', Some(Punctuation::Other)),
            ('é', None),
            ('\u{10ffff}', None),
        ] {
            assert_eq!(punctuation(c), kind, "{c:?}");
        }
    }
}
