use super::*;
use crate::dom::{SourceId, parse};
use crate::style::token::tokenize;

const PAGE: &str = "<main id='m'>\
    <section id='a' class='card'><img id='i'><h2 id='h'>t</h2></section>\
    <section id='b' class='card'><p id='q'><span id='s' class='x'></span></p></section>\
    <section id='c' class='card'></section>\
    <div id='d' class='mark'></div>\
    <p id='e'></p>\
    </main>";

#[test]
fn has_finds_children_descendants_and_following_siblings() {
    let mut atoms = Atoms::default();
    let m = parse(SourceId(0), PAGE, &mut atoms);
    let ma = MatchAtoms::new(&mut atoms);
    for (css, expected) in [
        (".card:has(img)", "a"),
        (".card:has(> img)", "a"),
        (".card:has(> .x)", ""),
        (".card:has(.x)", "b"),
        (".card:has(> p > .x)", "b"),
        (".card:has(p .x)", "b"),
        ("section:has(+ .mark)", "c"),
        ("section:has(~ .mark)", "abc"),
        ("section:has(~ section > p)", "a"),
        ("section:has(+ section > img)", ""),
        (":has(+ .mark) ~ p", "e"),
        ("main:has(img, .nope)", "m"),
        ("*:has(.x)", "mbq"),
        (":not(:has(*))", "ihscde"),
        (".card:has(h2):has(img)", "a"),
        (":is(.card:has(.x)) p", "q"),
        (":has(> h2) > img", "i"),
        (":has(> :first-child.x)", "q"),
        (":has(> :nth-child(2 of section))", "m"),
    ] {
        let sel = parse_list(&tokenize(css), &mut atoms).unwrap().remove(0);
        let got: String = m
            .tree
            .descendants(m.tree.root())
            .filter(|&n| matches(&sel, &m.tree, n, &ma))
            .filter_map(|n| m.tree.element(n).and_then(|e| e.id).map(|id| atoms.name(id)))
            .collect();
        assert_eq!(got, expected, "{css}");
        assert_eq!(ma.scope.get(), None, "{css} left its scope set");
    }
}

#[test]
fn has_counts_its_most_specific_argument() {
    let mut atoms = Atoms::default();
    let s = |css: &str, atoms: &mut Atoms| parse_list(&tokenize(css), atoms).unwrap()[0].specificity;
    assert_eq!(s(".card:has(#x, .y p)", &mut atoms), (1 << 20) | (1 << 10));
    assert_eq!(s("a:has(> b)", &mut atoms), 2);
    assert_eq!(s(":has(+ .x .y)", &mut atoms), 2 << 10);
}

#[test]
fn has_refuses_what_css_refuses() {
    let mut atoms = Atoms::default();
    for css in [
        ":has()",
        ":has(> )",
        ":has(a,)",
        ":has(.a ~)",
        ":has(> > a)",
        ":has(::before)",
        ":has(a::after)",
        ":has(:has(a))",
        ":has(:is(:has(a)))",
        ":has(:hovr)",
        ":has(a",
    ] {
        assert!(parse_list(&tokenize(css), &mut atoms).is_err(), "{css}");
    }
    // An unreadable argument isn't dropped as `:is()` drops one: the whole selector is invalid.
    assert!(parse_list(&tokenize(":has(a, :hovr)"), &mut atoms).is_err());
    assert!(parse_list(&tokenize(":is(:has(a), .b)"), &mut atoms).is_ok());
    assert!(parse_list(&tokenize(":not(:has(> a))"), &mut atoms).is_ok());
}
