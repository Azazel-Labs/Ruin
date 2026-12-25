use super::*;
use crate::dom::{SourceId, parse};
use crate::style::token::tokenize;

#[test]
fn sibling_combinators_match_elements_and_backtrack_through_mixed_chains() {
    let mut atoms = Atoms::default();
    let m = parse(
        SourceId(0),
        "<main><div id='a' class='start'></div>text<!--gap--><div id='b' class='mid'><i></i></div><p id='c' class='end'></p><div id='d' class='mid'></div><p id='e' class='end'><i id='f'></i></p></main><p id='g'></p>",
        &mut atoms,
    );
    let ma = MatchAtoms::new(&mut atoms);
    for (key, (css, expected)) in [
        (".start+.mid", "b"),
        (".start~.mid", "bd"),
        (".start + .mid + .end", "c"),
        (".start ~ .mid + .end", "ce"),
        (".start + .mid ~ .end", "ce"),
        (".start + .mid ~ .end > i", "f"),
        ("main > .start + .mid ~ .end", "ce"),
        (".end + .mid + .end", "e"),
        (".start ~ p + .mid ~ p", "e"),
        ("p ~ .start", ""),
        (".start ~ #g", ""),
        (":is(.start, .missing) + :not(.end)", "b"),
    ]
    .into_iter()
    .enumerate()
    {
        let sel = parse_list(&tokenize(css), &mut atoms).unwrap().remove(0);
        let got: String = m
            .tree
            .descendants(m.tree.root())
            .filter(|&n| matches(&sel, &m.tree, n, &ma))
            .filter_map(|n| m.tree.element(n).and_then(|e| e.id).map(|id| atoms.name(id)))
            .collect();
        assert_eq!(got, expected, "{css}");
        for n in m.tree.descendants(m.tree.root()) {
            assert_eq!(
                matches_indexed(&sel, &m.tree, n, &ma, [0, key as u32, 0]),
                matches(&sel, &m.tree, n, &ma),
                "cached {css}"
            );
        }
    }
    for css in [
        "+ p",
        "p +",
        "p ~ ~ p",
        "p + > p",
        "p > + p",
        "p + ~ p",
        "p || p",
        "p::before + p",
    ] {
        assert!(parse_list(&tokenize(css), &mut atoms).is_err(), "{css}");
    }
    assert_eq!(
        parse_list(&tokenize("#a + .mid ~ p"), &mut atoms).unwrap()[0].specificity,
        (1 << 20) | (1 << 10) | 1
    );
}

#[test]
fn general_sibling_prefix_cache_avoids_quadratic_repeated_scans() {
    let mut atoms = Atoms::default();
    let m = parse(
        SourceId(0),
        &format!("<main>{}</main>", "<p class='row'></p>text".repeat(1000)),
        &mut atoms,
    );
    let nodes: Vec<_> = m
        .tree
        .descendants(m.tree.root())
        .filter(|&n| m.tree.element(n).is_some_and(|e| atoms.name(e.tag) == "p"))
        .collect();
    for css in [".absent ~ .row", ".row ~ .row", ".absent ~ .row ~ .row"] {
        let sel = parse_list(&tokenize(css), &mut atoms).unwrap().remove(0);
        for reverse in [false, true] {
            let ma = MatchAtoms::new(&mut atoms);
            let order: Vec<_> = if reverse {
                nodes.iter().rev().copied().collect()
            } else {
                nodes.clone()
            };
            for n in order {
                assert_eq!(
                    matches_indexed(&sel, &m.tree, n, &ma, [0, 0, 0]),
                    css == ".row ~ .row" && n != nodes[0]
                );
            }
            assert!(
                ma.siblings.borrow().visits <= 2 * nodes.len(),
                "{css}: {} visits",
                ma.siblings.borrow().visits
            );
        }
    }
}
