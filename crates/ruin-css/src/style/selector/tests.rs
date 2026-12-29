use super::*;
use crate::dom::{SourceId, parse};
use crate::style::token::tokenize;

fn sel(s: &str, atoms: &mut Atoms) -> Result<Vec<Selector>, SelectorError> {
    parse_list(&tokenize(s), atoms)
}

/// Selectors are kept as long as their sheet, so they take no more memory than they fill.
#[test]
fn selectors_keep_no_room_to_spare() {
    let mut a = Atoms::default();
    for text in ["p", "p, .a", ".a.b:hover", "ul > li a", "a b c d[x]:not(.e, .f)"] {
        let list = sel(text, &mut a).unwrap();
        assert_eq!(list.capacity(), list.len(), "{text}");
        for s in &list {
            assert_eq!(s.parts.capacity(), s.parts.len(), "{text}");
            for (c, _) in &s.parts {
                let room = [
                    (c.classes.capacity(), c.classes.len()),
                    (c.attrs.capacity(), c.attrs.len()),
                    (c.pseudos.capacity(), c.pseudos.len()),
                    (c.logical.capacity(), c.logical.len()),
                ];
                assert!(room.iter().all(|(room, len)| room == len), "{text}: {room:?}");
            }
        }
    }
}

#[test]
fn specificity_orders_like_css() {
    let mut a = Atoms::default();
    let s = |src: &str, a: &mut Atoms| sel(src, a).unwrap()[0].specificity;
    assert!(s("#x", &mut a) > s(".a.b.c", &mut a));
    assert!(s(".a", &mut a) > s("div span", &mut a));
    assert_eq!(s("div > p.x:hover[data-y]", &mut a), (3 << 10) | 2);
}

#[test]
fn pseudo_elements_end_a_selector_and_count_as_a_type() {
    let mut a = Atoms::default();
    let one = sel("a.x:hover::before", &mut a).unwrap();
    assert_eq!(one[0].element, PseudoElement::Before);
    assert_eq!(one[0].specificity, (2 << 10) | 2);
    assert_eq!(sel("p:after", &mut a).unwrap()[0].element, PseudoElement::After);
    let bare = sel("::AFTER", &mut a).unwrap();
    assert_eq!(bare[0].element, PseudoElement::After);
    assert_eq!(bare[0].subject(), &Compound::default());
    for s in ["p::first-letter", "p:First-Letter"] {
        assert_eq!(sel(s, &mut a).unwrap()[0].element, PseudoElement::FirstLetter);
    }
    for s in ["p::first-line", "p:First-Line"] {
        assert_eq!(sel(s, &mut a).unwrap()[0].element, PseudoElement::FirstLine);
    }
    assert_eq!(sel("p", &mut a).unwrap()[0].element, PseudoElement::None);
    assert_eq!(
        sel("p::Selection", &mut a).unwrap()[0].element,
        PseudoElement::Selection
    );
    for (s, element) in [
        ("p::target-text", PseudoElement::TargetText),
        ("p::Spelling-Error", PseudoElement::SpellingError),
        ("::grammar-error", PseudoElement::GrammarError),
    ] {
        assert_eq!(sel(s, &mut a).unwrap()[0].element, element, "{s}");
        assert!(sel(&s.replace("::", ":"), &mut a).is_err(), "{s}");
    }
    // The old one-colon spelling is of the first pseudo-elements alone.
    assert!(sel("p:selection", &mut a).is_err());
    assert!(sel("p::selection:hover", &mut a).is_err());
    assert!(sel(":not(p::selection)", &mut a).is_err());
}

/// `::highlight()` has a name, in the case it's written in.
#[test]
fn highlights_have_names() {
    let mut a = Atoms::default();
    let list = sel("p.x::highlight( Found ), ::HIGHLIGHT(found)", &mut a).unwrap();
    assert_eq!(list[0].element, PseudoElement::Highlight);
    assert_eq!(list[0].specificity, (1 << 10) | 2);
    assert_eq!(list[0].highlight_name(), a.get("Found"));
    assert_eq!(list[1].highlight_name(), a.get("found"));
    assert_ne!(a.get("Found"), a.get("found"));
    for s in [
        "p::highlight",
        "p::highlight()",
        "p::highlight(a b)",
        "p::highlight(a, b)",
        "p::highlight(\"a\")",
        "p:highlight(a)",
        "p::highlight(a):hover",
        "p::highlight(a) b",
    ] {
        assert!(sel(s, &mut a).is_err(), "{s}");
    }
}

/// `::placeholder` is the element a field shows its text in, while that's its placeholder.
#[test]
fn placeholders_are_the_text_of_a_field() {
    let mut a = Atoms::default();
    let one = &sel("form > input.x::placeholder", &mut a).unwrap()[0];
    assert_eq!(one.element, PseudoElement::Placeholder);
    assert_eq!(one.specificity, (1 << 10) | 3);
    assert_eq!(one.subject().tag, a.get("ruin-text"));
    assert_eq!(one.parts.len(), 3);
    assert_eq!(one.parts[0].1, Combinator::Child);
    assert_eq!(one.parts[1].0.pseudos, [Pseudo::PlaceholderShown]);
    assert_eq!(one.parts[1].1, Combinator::Child);
    assert!(sel(":not(input::placeholder)", &mut a).is_err());
    assert!(sel("input::placeholder:hover", &mut a).is_err());
}

#[test]
fn refuses_with_reasons() {
    let mut a = Atoms::default();
    assert!(sel("a + > b", &mut a).is_err());
    assert!(
        sel("p::made-up", &mut a)
            .unwrap_err()
            .message
            .contains("isn't a pseudo-element")
    );
    assert!(
        sel("p::before:hover", &mut a)
            .unwrap_err()
            .message
            .contains("must end its selector")
    );
    assert!(
        sel("li:nth-of-type(2 of .x)", &mut a)
            .unwrap_err()
            .message
            .contains("of selector list")
    );
    assert!(sel("li:nth-child(2n+)", &mut a).is_err());
    assert!(sel("li:nth-child(1.5)", &mut a).is_err());
    assert!(sel("li:nth-child()", &mut a).is_err());
    assert_eq!(
        sel(":hovr", &mut a).unwrap_err().help.as_deref(),
        Some("did you mean `:hover`?")
    );
    assert!(sel("a,", &mut a).is_err());
    assert!(sel("> a", &mut a).is_err());
}

/// `:hover-by(n)` and the others name one user, a whole number from 1 to 8, and count as a pseudo-class.
#[test]
fn user_pseudo_classes() {
    let mut a = Atoms::default();
    let one = sel("button:focus-within-by( 2 ).x", &mut a).unwrap();
    assert_eq!(one[0].subject().pseudos, [Pseudo::By(ElementState::FOCUS_WITHIN, 0b10)]);
    assert_eq!(one[0].specificity, (2 << 10) | 1);
    assert_eq!(sel(":hover-by(8), :active-by(1)", &mut a).unwrap().len(), 2);
    for bad in [
        ":hover-by(0)",
        ":hover-by(9)",
        ":hover-by(1.5)",
        ":hover-by(x)",
        ":hover-by()",
        ":hover-by(1 2)",
    ] {
        let e = sel(bad, &mut a).unwrap_err();
        assert!(e.message.contains("takes a user"), "{bad}: {}", e.message);
    }
    assert!(sel(":hover-by(1", &mut a).is_err());
}

#[test]
fn matches_against_a_tree() {
    let mut atoms = Atoms::default();
    let html = r#"<main id="m"><ul class="list"><li class="a">1</li><li data-k="x y" disabled>2</li></ul></main>"#;
    let m = parse(SourceId(0), html, &mut atoms);
    let ma = MatchAtoms::new(&mut atoms);
    let t = &m.tree;
    let lis: Vec<_> = t
        .descendants(t.root())
        .filter(|&n| t.element(n).is_some_and(|e| atoms.name(e.tag) == "li"))
        .collect();
    let check = |s: &str, atoms: &mut Atoms| -> Vec<bool> {
        let sel = &sel(s, atoms).unwrap()[0];
        lis.iter().map(|&n| matches(sel, t, n, &ma)).collect()
    };
    assert_eq!(check("li", &mut atoms), [true, true]);
    assert_eq!(check("#m li.a", &mut atoms), [true, false]);
    assert_eq!(check("main > li", &mut atoms), [false, false]);
    assert_eq!(check(".list > li:last-child", &mut atoms), [false, true]);
    assert_eq!(check("[data-k~=y]", &mut atoms), [false, true]);
    assert_eq!(check("li:disabled", &mut atoms), [false, true]);
    assert_eq!(check(":root li:first-child", &mut atoms), [true, false]);
}

#[test]
fn reads_positions() {
    let ab = |s: &str| an_plus_b(&tokenize(s));
    for (src, want) in [
        ("odd", (2, 1)),
        ("EVEN", (2, 0)),
        ("3", (0, 3)),
        ("+3", (0, 3)),
        ("-2", (0, -2)),
        ("n", (1, 0)),
        ("-n+3", (-1, 3)),
        ("2n+1", (2, 1)),
        ("2n + 1", (2, 1)),
        ("2n-1", (2, -1)),
        ("2n - 1", (2, -1)),
        ("+n", (1, 0)),
        ("-3n", (-3, 0)),
        ("10n+0", (10, 0)),
    ] {
        assert_eq!(ab(src), Some(want), "{src}");
    }
    for bad in [
        "", "2n+", "n2", "1.5", "2m+1", "odd 1", "2n+1n", "+ 3", "- n + 3", "3 2",
    ] {
        assert_eq!(ab(bad), None, "{bad}");
    }
}

/// Positions remembered over a pass are the ones counted afresh, whatever order elements are asked about
/// in: siblings in turn (as the cascade goes), backwards, or jumping about, in lists nested in each other.
#[test]
fn remembered_positions_are_counted_ones() {
    let mut atoms = Atoms::default();
    let mut html = String::from("<div>");
    let mut seed = 7u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    for i in 0..60 {
        html.push_str(match next() % 5 {
            0 => "<p>x</p>",
            1 => "text",
            2 => "<ul><li>a</li><b>b</b><li>c</li></ul>",
            _ => "<li>y</li>",
        });
        if i % 17 == 0 {
            html.push_str("<section><li>1</li><li>2</li>t<p>3</p><li>4</li></section>");
        }
    }
    html.push_str("</div>");
    let m = parse(SourceId(0), &html, &mut atoms);
    let t = &m.tree;
    let els: Vec<_> = t.descendants(t.root()).filter(|&n| t.element(n).is_some()).collect();
    let sels: Vec<Selector> = [
        ":nth-child(odd)",
        ":nth-child(3n+2)",
        ":nth-last-child(-n+4)",
        ":nth-of-type(2n)",
        ":nth-last-of-type(3)",
        ":first-of-type",
        ":last-of-type",
        ":only-of-type",
    ]
    .iter()
    .map(|s| sel(s, &mut atoms).unwrap().remove(0))
    .collect();
    let fresh = |atoms: &mut Atoms, n| -> Vec<bool> {
        sels.iter().map(|s| matches(s, t, n, &MatchAtoms::new(atoms))).collect()
    };
    let want: Vec<Vec<bool>> = els.iter().map(|&n| fresh(&mut atoms, n)).collect();
    let mut orders: Vec<Vec<usize>> = vec![(0..els.len()).collect(), (0..els.len()).rev().collect()];
    let mut jumpy: Vec<usize> = (0..els.len()).collect();
    for i in (1..jumpy.len()).rev() {
        jumpy.swap(i, next() as usize % (i + 1));
    }
    orders.push(jumpy);
    for order in orders {
        let ma = MatchAtoms::new(&mut atoms);
        for &i in &order {
            let got: Vec<bool> = sels.iter().map(|s| matches(s, t, els[i], &ma)).collect();
            assert_eq!(got, want[i], "element {i}");
        }
    }
}

#[test]
fn counts_siblings() {
    let mut atoms = Atoms::default();
    let html = "<ul><li>1</li><p>a</p><li>2</li>text<li>3</li><p>b</p><li>4</li><li>5</li></ul>";
    let m = parse(SourceId(0), html, &mut atoms);
    let ma = MatchAtoms::new(&mut atoms);
    let t = &m.tree;
    let kids: Vec<_> = t
        .descendants(t.root())
        .filter(|&n| t.element(n).is_some_and(|e| matches!(atoms.name(e.tag), "li" | "p")))
        .collect();
    assert_eq!(kids.len(), 7);
    let check = |s: &str, atoms: &mut Atoms| -> String {
        let sel = &sel(s, atoms).unwrap()[0];
        kids.iter()
            .map(|&n| if matches(sel, t, n, &ma) { '1' } else { '.' })
            .collect()
    };
    // In order: li p li li p li li; text between doesn't count.
    assert_eq!(check(":nth-child(odd)", &mut atoms), "1.1.1.1");
    assert_eq!(check(":nth-child(even)", &mut atoms), ".1.1.1.");
    assert_eq!(check(":nth-child(3)", &mut atoms), "..1....");
    assert_eq!(check(":nth-child(-n+3)", &mut atoms), "111....");
    assert_eq!(check(":nth-child(3n+1)", &mut atoms), "1..1..1");
    assert_eq!(check(":nth-child(n+5)", &mut atoms), "....111");
    assert_eq!(check(":nth-child(0)", &mut atoms), ".......");
    assert_eq!(check(":nth-last-child(2)", &mut atoms), ".....1.");
    assert_eq!(check("li:nth-of-type(2)", &mut atoms), "..1....");
    assert_eq!(check("li:nth-of-type(odd)", &mut atoms), "1..1..1");
    assert_eq!(check(":nth-last-of-type(1)", &mut atoms), "....1.1");
    assert_eq!(check(":first-of-type", &mut atoms), "11.....");
    assert_eq!(check(":last-of-type", &mut atoms), "....1.1");
    assert_eq!(check(":only-of-type", &mut atoms), ".......");
    // Each is a class's worth of specificity.
    assert_eq!(
        sel("li:nth-child(2n)", &mut atoms).unwrap()[0].specificity,
        (1 << 10) | 1
    );
}
