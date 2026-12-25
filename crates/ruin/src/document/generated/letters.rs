//! `::first-letter`: finding the letter a block's text starts with, and giving it a box of its own before the rest of
//! its text node ([`Tree::set_first_letter`]).

use ruin_css::grapheme;

use super::*;
use crate::dom::{LETTER, Letter};
use crate::style::computed::{Display, Float, WhiteSpaceCollapse};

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
    let mut want: Vec<Place> = Vec::with_capacity(owners.len());
    for &owner in owners.iter() {
        let Some(p) = place(tree, atoms, styles, owner) else {
            continue;
        };
        // Of blocks that start with the same text, the innermost's rules style it.
        match want.iter_mut().find(|w| w.letter.text == p.letter.text) {
            Some(w) if tree.is_inside(owner, w.letter.owner) => *w = p,
            Some(_) => {}
            None => want.push(p),
        }
    }
    let have: Vec<(NodeId, NodeId, Letter)> = tree.first_letters().collect();
    for (parent, node, old) in have {
        let kept = want.iter_mut().find(|w| {
            let n = w.letter;
            (w.parent, n.before, n.text) == (parent, old.before, old.text)
        });
        let Some(w) = kept else {
            remove(tree, styles, parent, node, old.text, changed);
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
            relaid(tree, old.text, changed);
        }
        let text = letter_text(tree, w.letter);
        children::sync(tree, atoms, styles, node, &text, None, changed);
    }
    for w in want.iter().filter(|w| !w.made) {
        let made = style(styles, w);
        let e = tree.create(
            NodeKind::Element(Element::new(atoms.intern(TAGS[LETTER]))),
            Span::default(),
        );
        let text = letter_text(tree, w.letter);
        children::sync(tree, atoms, styles, e, &text, None, changed);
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
        relaid(tree, w.letter.text, changed);
    }
}

fn style_of(styles: &Styles, owner: NodeId) -> Option<&ComputedStyle> {
    styles.get(owner)?.generated.as_deref()?.first_letter.as_ref()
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

/// Has text `text` laid out again: more or less of it is a letter's now.
fn relaid(tree: &Tree, text: NodeId, changed: &mut Option<Changed<'_>>) {
    if let Some(c) = changed.as_mut()
        && tree.get(text).is_some()
        && !c.texts.contains(&text)
    {
        c.texts.push(text);
    }
}

fn remove(
    tree: &mut Tree,
    styles: &mut Styles,
    parent: NodeId,
    node: NodeId,
    text: NodeId,
    changed: &mut Option<Changed<'_>>,
) {
    for d in tree.descendants(node) {
        styles.forget(d);
        if let Some(c) = changed.as_mut() {
            c.splices.removed.push(d);
        }
    }
    tree.remove(node);
    if let Some(c) = changed.as_mut() {
        c.splices.parent(parent);
    }
    relaid(tree, text, changed);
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
    let collapses = matches!(
        style.white_space.collapse,
        WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::PreserveBreaks | WhiteSpaceCollapse::Discard
    );
    for child in tree.rendered(node) {
        if let Some(t) = tree.node(child).text() {
            if t.is_empty() || collapses && t.trim_matches([' ', '\t', '\n', '\r']).is_empty() {
                continue;
            }
            return match first_letter(t) {
                Some(len) => Found::Letter { text: child, len },
                None => Found::Other,
            };
        }
        let Some(s) = styles.get(child) else { continue };
        if s.display == Display::None
            || s.marker.is_some()
            || s.float != Float::None
            || s.position.out_of_flow()
            || tree.first_letter(child).is_some()
        {
            continue;
        }
        let flows = matches!(
            s.display,
            Display::Inline | Display::InlineListItem | Display::Block | Display::FlowRoot | Display::ListItem
        );
        if !flows || own_text(tree, atoms, child) {
            return Found::Other;
        }
        path.push(child);
        match find(tree, atoms, styles, path) {
            Found::Nothing => path.pop(),
            found => return found,
        };
    }
    Found::Nothing
}

/// How many bytes of `text` its first letter takes, with the white space before it and the punctuation around it;
/// `None` when it's only white space.
fn first_letter(text: &str) -> Option<usize> {
    // From byte `at` on over the characters that start with one `which` takes.
    let over = |mut at: usize, which: &dyn Fn(char) -> bool| {
        while text[at..].starts_with(which) {
            at = grapheme::next(text, at);
        }
        at
    };
    let start = over(0, &char::is_whitespace);
    // The space of « Bonjour » is one that doesn't break.
    let letter = over(start, &|c| punctuation(c) || matches!(c, '\u{a0}' | '\u{202f}'));
    if text[letter..].chars().next().is_none_or(char::is_whitespace) {
        return (letter > start).then_some(letter);
    }
    Some(over(grapheme::next(text, letter), &|c| punctuation(c) && !opens(c)))
}

/// Whether `c` is punctuation that comes before what it goes with, or between words: an opening bracket or a dash.
fn opens(c: char) -> bool {
    matches!(
        c,
        '(' | '[' | '{' | '-' | '\u{a1}' | '\u{bf}' | '\u{ab}' | '\u{2010}'
            ..='\u{2015}'
                | '\u{2018}'
                | '\u{201a}'
                | '\u{201c}'
                | '\u{201e}'
                | '\u{2039}'
                | '\u{3008}'
                | '\u{300a}'
                | '\u{300c}'
                | '\u{300e}'
                | '\u{3010}'
                | '\u{3014}'
                | '\u{3016}'
                | '\u{3018}'
                | '\u{301a}'
                | '\u{301d}'
                | '\u{ff08}'
                | '\u{ff3b}'
                | '\u{ff5b}'
                | '\u{ff5f}'
                | '\u{ff62}'
    )
}

/// Whether `c` is punctuation (Unicode's categories P), of the scripts whose text has any before or after its first
/// letter.
fn punctuation(c: char) -> bool {
    match c {
        '$' | '+' | '<' | '=' | '>' | '^' | '`' | '|' | '~' => false,
        '\u{2044}' | '\u{2052}' => false,
        _ if c.is_ascii() => c.is_ascii_punctuation(),
        _ => matches!(
            c,
            '\u{a1}'
                | '\u{a7}'
                | '\u{ab}'
                | '\u{b6}'
                | '\u{b7}'
                | '\u{bb}'
                | '\u{bf}'
                | '\u{37e}'
                | '\u{387}'
                | '\u{55a}'..='\u{55f}'
                | '\u{589}'
                | '\u{58a}'
                | '\u{5be}'
                | '\u{5f3}'
                | '\u{5f4}'
                | '\u{60c}'
                | '\u{60d}'
                | '\u{61b}'
                | '\u{61d}'..='\u{61f}'
                | '\u{66a}'..='\u{66d}'
                | '\u{6d4}'
                | '\u{964}'
                | '\u{965}'
                | '\u{2010}'..='\u{2027}'
                | '\u{2030}'..='\u{205e}'
                | '\u{2e00}'..='\u{2e5d}'
                | '\u{3001}'..='\u{3003}'
                | '\u{3008}'..='\u{3011}'
                | '\u{3014}'..='\u{301f}'
                | '\u{30fb}'
                | '\u{ff01}'..='\u{ff03}'
                | '\u{ff05}'..='\u{ff0a}'
                | '\u{ff0c}'..='\u{ff0f}'
                | '\u{ff1a}'
                | '\u{ff1b}'
                | '\u{ff1f}'
                | '\u{ff20}'
                | '\u{ff3b}'..='\u{ff3d}'
                | '\u{ff5b}'
                | '\u{ff5d}'
                | '\u{ff5f}'..='\u{ff65}'
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::first_letter;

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
            ("e\u{301}t", "e\u{301}"),
            ("👨\u{200d}👩\u{200d}👧 us", "👨\u{200d}👩\u{200d}👧"),
            ("$5", "$"),
            ("— he said", "—"),
            ("「東京」", "「東"),
            ("x", "x"),
        ] {
            assert_eq!(first_letter(text).map(|n| &text[..n]), Some(letter), "{text:?}");
        }
        assert_eq!(first_letter(" \n"), None);
    }
}
