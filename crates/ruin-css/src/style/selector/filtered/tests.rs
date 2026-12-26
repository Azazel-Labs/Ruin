use super::*;
use crate::dom::{SourceId, parse as markup};
use crate::style::token::tokenize;

// Match sets and syntax acceptance captured independently from Chrome/158.0.8127.108.
// Two explicit normative exceptions below follow Selectors 4 sections 3.7 and 13.3.1.
#[test]
fn filtered_positions_match_browser_sets_and_strict_syntax() {
    let mut atoms = Atoms::default();
    let m = markup(
        SourceId(0),
        "<main id='scope'><section id='p' class='group on'><div id='a' class='row eligible'><span id='a1' class='label'>A</span></div>text<!--gap--><span id='b' class='row'><span id='b1' class='label'>B</span></span><div id='c' class='row eligible' hidden><span id='c1' class='label'>C</span></div><p id='d' class='row eligible' data-kind='x'><span id='d1' class='label'>D</span></p><div id='e' class='row eligible'><span id='e1' class='label'>E</span></div><div id='f' class='row other'><span id='f1' class='label'>F</span></div><div id='g' class='row eligible'><span id='g1' class='label'>G</span></div></section><section id='q' class='group'><div id='h' class='row eligible'></div><div id='i' class='row'></div><div id='j' class='row eligible'></div></section></main>",
        &mut atoms,
    );
    for (key, (css, expected)) in [
        (".row:nth-child(odd of .eligible)", Some("a,d,g,h")),
        (".row:nth-child(odd of :not([hidden]))", Some("a,d,f,h,j")),
        (".row:nth-child(odd of .row:not([hidden]))", Some("a,d,f,h,j")),
        (".row:nth-child(odd of :is(.eligible, [data-kind]))", Some("a,d,g,h")),
        (".row:nth-child(odd of .on > .row)", Some("a,c,e,g")),
        (".row:nth-child(odd of .eligible + .row)", Some("b,e,i")),
        (".row:nth-child(odd of .eligible ~ .row)", Some("b,d,f,i")),
        (".row:nth-child(odd of :nth-child(odd))", Some("a,e,h")),
        (".row:nth-child(odd of :nth-last-child(2 of .eligible))", Some("e,h")),
        (
            ".row:nth-child(odd of :not(:nth-child(2 of .eligible)))",
            Some("a,d,f,h"),
        ),
        (
            ".row:nth-child(odd of :is(.absent ~ .row, .eligible ~ .row))",
            Some("b,d,f,i"),
        ),
        (".row:nth-child(odd of :is())", Some("")),
        (".row:nth-child(even of .eligible)", Some("c,e,j")),
        (".row:nth-child(even of :not([hidden]))", Some("b,e,g,i")),
        (".row:nth-child(even of .row:not([hidden]))", Some("b,e,g,i")),
        (".row:nth-child(even of :is(.eligible, [data-kind]))", Some("c,e,j")),
        (".row:nth-child(even of .on > .row)", Some("b,d,f")),
        (".row:nth-child(even of .eligible + .row)", Some("d,f")),
        (".row:nth-child(even of .eligible ~ .row)", Some("c,e,g,j")),
        (".row:nth-child(even of :nth-child(odd))", Some("c,g,j")),
        (".row:nth-child(even of :nth-last-child(2 of .eligible))", Some("")),
        (
            ".row:nth-child(even of :not(:nth-child(2 of .eligible)))",
            Some("b,e,g,i"),
        ),
        (
            ".row:nth-child(even of :is(.absent ~ .row, .eligible ~ .row))",
            Some("c,e,g,j"),
        ),
        (".row:nth-child(even of :is())", Some("")),
        (".row:nth-child(-n+2 of .eligible)", Some("a,c,h,j")),
        (".row:nth-child(-n+2 of :not([hidden]))", Some("a,b,h,i")),
        (".row:nth-child(-n+2 of .row:not([hidden]))", Some("a,b,h,i")),
        (".row:nth-child(-n+2 of :is(.eligible, [data-kind]))", Some("a,c,h,j")),
        (".row:nth-child(-n+2 of .on > .row)", Some("a,b")),
        (".row:nth-child(-n+2 of .eligible + .row)", Some("b,d,i")),
        (".row:nth-child(-n+2 of .eligible ~ .row)", Some("b,c,i,j")),
        (".row:nth-child(-n+2 of :nth-child(odd))", Some("a,c,h,j")),
        (".row:nth-child(-n+2 of :nth-last-child(2 of .eligible))", Some("e,h")),
        (
            ".row:nth-child(-n+2 of :not(:nth-child(2 of .eligible)))",
            Some("a,b,h,i"),
        ),
        (
            ".row:nth-child(-n+2 of :is(.absent ~ .row, .eligible ~ .row))",
            Some("b,c,i,j"),
        ),
        (".row:nth-child(-n+2 of :is())", Some("")),
        (".row:nth-child(n+2 of .eligible)", Some("c,d,e,g,j")),
        (".row:nth-child(n+2 of :not([hidden]))", Some("b,d,e,f,g,i,j")),
        (".row:nth-child(n+2 of .row:not([hidden]))", Some("b,d,e,f,g,i,j")),
        (".row:nth-child(n+2 of :is(.eligible, [data-kind]))", Some("c,d,e,g,j")),
        (".row:nth-child(n+2 of .on > .row)", Some("b,c,d,e,f,g")),
        (".row:nth-child(n+2 of .eligible + .row)", Some("d,e,f")),
        (".row:nth-child(n+2 of .eligible ~ .row)", Some("c,d,e,f,g,j")),
        (".row:nth-child(n+2 of :nth-child(odd))", Some("c,e,g,j")),
        (".row:nth-child(n+2 of :nth-last-child(2 of .eligible))", Some("")),
        (
            ".row:nth-child(n+2 of :not(:nth-child(2 of .eligible)))",
            Some("b,d,e,f,g,i"),
        ),
        (
            ".row:nth-child(n+2 of :is(.absent ~ .row, .eligible ~ .row))",
            Some("c,d,e,f,g,j"),
        ),
        (".row:nth-child(n+2 of :is())", Some("")),
        (".row:nth-child(3 of .eligible)", Some("d")),
        (".row:nth-child(3 of :not([hidden]))", Some("d,j")),
        (".row:nth-child(3 of .row:not([hidden]))", Some("d,j")),
        (".row:nth-child(3 of :is(.eligible, [data-kind]))", Some("d")),
        (".row:nth-child(3 of .on > .row)", Some("c")),
        (".row:nth-child(3 of .eligible + .row)", Some("e")),
        (".row:nth-child(3 of .eligible ~ .row)", Some("d")),
        (".row:nth-child(3 of :nth-child(odd))", Some("e")),
        (".row:nth-child(3 of :nth-last-child(2 of .eligible))", Some("")),
        (".row:nth-child(3 of :not(:nth-child(2 of .eligible)))", Some("d")),
        (".row:nth-child(3 of :is(.absent ~ .row, .eligible ~ .row))", Some("d")),
        (".row:nth-child(3 of :is())", Some("")),
        (".row:nth-last-child(odd of .eligible)", Some("a,d,g,j")),
        (".row:nth-last-child(odd of :not([hidden]))", Some("b,e,g,h,j")),
        (".row:nth-last-child(odd of .row:not([hidden]))", Some("b,e,g,h,j")),
        (
            ".row:nth-last-child(odd of :is(.eligible, [data-kind]))",
            Some("a,d,g,j"),
        ),
        (".row:nth-last-child(odd of .on > .row)", Some("a,c,e,g")),
        (".row:nth-last-child(odd of .eligible + .row)", Some("d,f,i")),
        (".row:nth-last-child(odd of .eligible ~ .row)", Some("c,e,g,j")),
        (".row:nth-last-child(odd of :nth-child(odd))", Some("c,g,j")),
        (
            ".row:nth-last-child(odd of :nth-last-child(2 of .eligible))",
            Some("e,h"),
        ),
        (
            ".row:nth-last-child(odd of :not(:nth-child(2 of .eligible)))",
            Some("b,e,g,i"),
        ),
        (
            ".row:nth-last-child(odd of :is(.absent ~ .row, .eligible ~ .row))",
            Some("c,e,g,j"),
        ),
        (".row:nth-last-child(odd of :is())", Some("")),
        (".row:nth-last-child(even of .eligible)", Some("c,e,h")),
        (".row:nth-last-child(even of :not([hidden]))", Some("a,d,f,i")),
        (".row:nth-last-child(even of .row:not([hidden]))", Some("a,d,f,i")),
        (
            ".row:nth-last-child(even of :is(.eligible, [data-kind]))",
            Some("c,e,h"),
        ),
        (".row:nth-last-child(even of .on > .row)", Some("b,d,f")),
        (".row:nth-last-child(even of .eligible + .row)", Some("b,e")),
        (".row:nth-last-child(even of .eligible ~ .row)", Some("b,d,f,i")),
        (".row:nth-last-child(even of :nth-child(odd))", Some("a,e,h")),
        (".row:nth-last-child(even of :nth-last-child(2 of .eligible))", Some("")),
        (
            ".row:nth-last-child(even of :not(:nth-child(2 of .eligible)))",
            Some("a,d,f,h"),
        ),
        (
            ".row:nth-last-child(even of :is(.absent ~ .row, .eligible ~ .row))",
            Some("b,d,f,i"),
        ),
        (".row:nth-last-child(even of :is())", Some("")),
        (".row:nth-last-child(-n+2 of .eligible)", Some("e,g,h,j")),
        (".row:nth-last-child(-n+2 of :not([hidden]))", Some("f,g,i,j")),
        (".row:nth-last-child(-n+2 of .row:not([hidden]))", Some("f,g,i,j")),
        (
            ".row:nth-last-child(-n+2 of :is(.eligible, [data-kind]))",
            Some("e,g,h,j"),
        ),
        (".row:nth-last-child(-n+2 of .on > .row)", Some("f,g")),
        (".row:nth-last-child(-n+2 of .eligible + .row)", Some("e,f,i")),
        (".row:nth-last-child(-n+2 of .eligible ~ .row)", Some("f,g,i,j")),
        (".row:nth-last-child(-n+2 of :nth-child(odd))", Some("e,g,h,j")),
        (
            ".row:nth-last-child(-n+2 of :nth-last-child(2 of .eligible))",
            Some("e,h"),
        ),
        (
            ".row:nth-last-child(-n+2 of :not(:nth-child(2 of .eligible)))",
            Some("f,g,h,i"),
        ),
        (
            ".row:nth-last-child(-n+2 of :is(.absent ~ .row, .eligible ~ .row))",
            Some("f,g,i,j"),
        ),
        (".row:nth-last-child(-n+2 of :is())", Some("")),
        (".row:nth-last-child(n+2 of .eligible)", Some("a,c,d,e,h")),
        (".row:nth-last-child(n+2 of :not([hidden]))", Some("a,b,d,e,f,h,i")),
        (".row:nth-last-child(n+2 of .row:not([hidden]))", Some("a,b,d,e,f,h,i")),
        (
            ".row:nth-last-child(n+2 of :is(.eligible, [data-kind]))",
            Some("a,c,d,e,h"),
        ),
        (".row:nth-last-child(n+2 of .on > .row)", Some("a,b,c,d,e,f")),
        (".row:nth-last-child(n+2 of .eligible + .row)", Some("b,d,e")),
        (".row:nth-last-child(n+2 of .eligible ~ .row)", Some("b,c,d,e,f,i")),
        (".row:nth-last-child(n+2 of :nth-child(odd))", Some("a,c,e,h")),
        (".row:nth-last-child(n+2 of :nth-last-child(2 of .eligible))", Some("")),
        (
            ".row:nth-last-child(n+2 of :not(:nth-child(2 of .eligible)))",
            Some("a,b,d,e,f,h"),
        ),
        (
            ".row:nth-last-child(n+2 of :is(.absent ~ .row, .eligible ~ .row))",
            Some("b,c,d,e,f,i"),
        ),
        (".row:nth-last-child(n+2 of :is())", Some("")),
        (".row:nth-last-child(3 of .eligible)", Some("d")),
        (".row:nth-last-child(3 of :not([hidden]))", Some("e,h")),
        (".row:nth-last-child(3 of .row:not([hidden]))", Some("e,h")),
        (".row:nth-last-child(3 of :is(.eligible, [data-kind]))", Some("d")),
        (".row:nth-last-child(3 of .on > .row)", Some("e")),
        (".row:nth-last-child(3 of .eligible + .row)", Some("d")),
        (".row:nth-last-child(3 of .eligible ~ .row)", Some("e")),
        (".row:nth-last-child(3 of :nth-child(odd))", Some("c")),
        (".row:nth-last-child(3 of :nth-last-child(2 of .eligible))", Some("")),
        (".row:nth-last-child(3 of :not(:nth-child(2 of .eligible)))", Some("e")),
        (
            ".row:nth-last-child(3 of :is(.absent ~ .row, .eligible ~ .row))",
            Some("e"),
        ),
        (".row:nth-last-child(3 of :is())", Some("")),
        (":nth-last-child(1 of .eligible) + .row", Some("")),
        (":nth-child(2 of .eligible) > .label", Some("c1")),
        (".row:not(:nth-child(odd of .eligible))", Some("b,c,e,f,i,j")),
        // Keywords are ASCII-insensitive; this Chrome build rejects uppercase OF.
        (".row:nth-child(2 OF .eligible)", Some("c,j")),
        (".row:nth-child(2 o\\66 .eligible)", Some("c,j")),
        (".row:nth-child(2 of.eligible)", Some("c,j")),
        (".row:nth-child(2n of.eligible)", Some("c,e,j")),
        (".row:nth-child(0 of .eligible)", Some("")),
        (".row:nth-child(-1 of .eligible)", Some("")),
        (".row:nth-child(2 of #scope > .group > .row)", Some("b,i")),
        (".row:nth-child(2 of :is(:unknown,.eligible))", Some("c,j")),
        (".row:nth-child(2of .eligible)", None),
        (".row:nth-child(2nof .eligible)", None),
        (".row:nth-child(2 of)", None),
        (".row:nth-child(2 of .eligible,)", None),
        (".row:nth-child(2 of :unknown,.eligible)", None),
        (".row:nth-of-type(2 of .eligible)", None),
        (".row:nth-last-of-type(2 of .eligible)", None),
        // A complex-real-selector-list excludes pseudo-elements; Chrome accepts this.
        (".row:nth-child(2 of ::before)", None),
        (".row:nth-child(2 of > .eligible)", None),
    ]
    .into_iter()
    .enumerate()
    {
        let parsed = parse_list(&tokenize(css), &mut atoms);
        let Some(expected) = expected else {
            assert!(parsed.is_err(), "{css}");
            continue;
        };
        let sel = parsed.unwrap_or_else(|e| panic!("{css}: {e:?}")).remove(0);
        let ma = MatchAtoms::new(&mut atoms);
        let nodes: Vec<_> = m.tree.descendants(m.tree.root()).collect();
        let got = nodes
            .iter()
            .copied()
            .filter(|&n| matches(&sel, &m.tree, n, &ma))
            .filter_map(|n| m.tree.element(n).and_then(|e| e.id).map(|id| atoms.name(id)))
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(got, expected, "{css}");
        for n in nodes.into_iter().rev() {
            assert_eq!(
                matches_indexed(&sel, &m.tree, n, &ma, [0, key as u32, 0]),
                matches(&sel, &m.tree, n, &ma),
                "{css}"
            );
        }
    }
}

#[test]
fn filters_add_the_largest_argument_specificity_and_bound_nesting() {
    let mut atoms = Atoms::default();
    for (css, expected) in [
        (":nth-child(2 of .row)", 2 << 10),
        (".x:nth-last-child(2 of #id, .a)", (1 << 20) | (2 << 10)),
        (":nth-child(2 of :where(#id))", 1 << 10),
        (":nth-child(2 of :nth-child(odd of .a))", 3 << 10),
        (":not(:nth-last-child(1 of div > #id))", (1 << 20) | (1 << 10) | 1),
    ] {
        assert_eq!(
            parse_list(&tokenize(css), &mut atoms).unwrap()[0].specificity,
            expected,
            "{css}"
        );
    }
    let deep = format!("{}*{}", ":nth-child(1 of ".repeat(80), ")".repeat(80));
    assert!(
        parse_list(&tokenize(&deep), &mut atoms)
            .unwrap_err()
            .message
            .contains("32")
    );
    assert!(nth_matches(1, i32::MIN, 1));
    assert!(!nth_matches(i32::MIN, 0, 1));
    assert!(nth_matches(2, i32::MIN, 2));
}

#[test]
fn each_nested_filter_counts_a_sibling_list_once_per_cascade() {
    let mut atoms = Atoms::default();
    let m = markup(
        SourceId(0),
        &format!("<main>{}</main>", "<p class='row'></p>text".repeat(1000)),
        &mut atoms,
    );
    let nodes: Vec<_> = m
        .tree
        .descendants(m.tree.root())
        .filter(|&n| m.tree.element(n).is_some_and(|e| atoms.name(e.tag) == "p"))
        .collect();
    let selector = parse_list(&tokenize(":nth-child(odd of :nth-last-child(n of .row))"), &mut atoms)
        .unwrap()
        .remove(0);
    for reverse in [false, true] {
        let ma = MatchAtoms::new(&mut atoms);
        let mut order: Vec<_> = nodes.iter().copied().enumerate().collect();
        if reverse {
            order.reverse();
        }
        for (i, n) in order {
            assert_eq!(matches_indexed(&selector, &m.tree, n, &ma, [0, 0, 0]), i % 2 == 0);
        }
        assert_eq!(ma.filtered.borrow().evaluations, nodes.len() * 2);
    }
}

#[test]
fn public_matching_does_not_reuse_a_replaced_filters_positions() {
    let mut atoms = Atoms::default();
    let m = markup(
        SourceId(0),
        "<main><p class='a'></p><p class='b'></p></main>",
        &mut atoms,
    );
    let nodes: Vec<_> = m
        .tree
        .descendants(m.tree.root())
        .filter(|&n| m.tree.element(n).is_some_and(|e| atoms.name(e.tag) == "p"))
        .collect();
    let mut sel = parse_list(&tokenize(":nth-child(1 of .a)"), &mut atoms)
        .unwrap()
        .remove(0);
    let ma = MatchAtoms::new(&mut atoms);
    assert!(matches(&sel, &m.tree, nodes[0], &ma));
    sel.parts[0].0.filtered_nth[0].of = parse_list(&tokenize(".b"), &mut atoms).unwrap();
    assert!(!matches(&sel, &m.tree, nodes[0], &ma));
    assert!(matches(&sel, &m.tree, nodes[1], &ma));
}
