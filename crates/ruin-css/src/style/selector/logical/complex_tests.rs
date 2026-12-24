use super::*;
use crate::dom::{SourceId, parse};
use crate::style::token::tokenize;

// Expected match sets captured from Chrome/158.0.8127.108. Both cached and public matching
// must agree with this independent browser oracle, including right-to-left backtracking.
#[test]
fn complex_logical_arguments_match_browser_sets() {
    let mut atoms = Atoms::default();
    let m = parse(
        SourceId(0),
        "<main id='scope' class='shell'><section id='g1' class='panel highlighted'>\n<div id='a' class='row on' data-mode='warm'><span id='a1' class='target red'>A</span>text<!--gap--><span id='a2' class='target blue'>B</span></div>\n<div id='b' class='row'><span id='b1' class='target blue'>C</span><span id='b2' class='target green'>D</span></div>\n<div id='c' class='row on'><span id='c1' class='target green'>E</span></div></section>\n<section id='g2' class='panel'><div id='d' class='row'><span id='d1' class='target red'>F</span></div>\n<div id='e' class='row'><span id='e1' class='target blue'>G</span><span id='e2' class='target green'>H</span></div></section></main>",
        &mut atoms,
    );
    for (key, (css, expected)) in [
        (".target:is(.on > .target, .green)", "a1,a2,b2,c1,e2"),
        (".target:is(.on .target, .green)", "a1,a2,b2,c1,e2"),
        (".target:is(.on + .row > .target, .green)", "b1,b2,c1,e2"),
        (".target:is(.on ~ .row .target, .green)", "b1,b2,c1,e2"),
        (".target:is(.panel > .row + .row > .target, .green)", "b1,b2,c1,e1,e2"),
        (
            ".target:is(.panel .row:first-child > .target, .green)",
            "a1,a2,b2,c1,d1,e2",
        ),
        (".target:is(.missing ~ .row > .target, .green)", "b2,c1,e2"),
        (".target:is(#g2 .target, .green)", "b2,c1,d1,e1,e2"),
        (".target:is(.red + .target, .green)", "a2,b2,c1,e2"),
        (".target:is(.red ~ .target, .green)", "a2,b2,c1,e2"),
        (
            ".target:is(.panel > :is(.on + .row, .row:last-child) .target, .green)",
            "b1,b2,c1,e1,e2",
        ),
        (
            ".target:is(.panel > .row:not(.on) .target, .green)",
            "b1,b2,c1,d1,e1,e2",
        ),
        (".target:is(:is(.on > .target), .green)", "a1,a2,b2,c1,e2"),
        (
            ".target:is(.panel:is(.missing ~ .panel, main > .panel) .target, .green)",
            "a1,a2,b1,b2,c1,d1,e1,e2",
        ),
        (".target:where(.on > .target, .green)", "a1,a2,b2,c1,e2"),
        (".target:where(.on .target, .green)", "a1,a2,b2,c1,e2"),
        (".target:where(.on + .row > .target, .green)", "b1,b2,c1,e2"),
        (".target:where(.on ~ .row .target, .green)", "b1,b2,c1,e2"),
        (
            ".target:where(.panel > .row + .row > .target, .green)",
            "b1,b2,c1,e1,e2",
        ),
        (
            ".target:where(.panel .row:first-child > .target, .green)",
            "a1,a2,b2,c1,d1,e2",
        ),
        (".target:where(.missing ~ .row > .target, .green)", "b2,c1,e2"),
        (".target:where(#g2 .target, .green)", "b2,c1,d1,e1,e2"),
        (".target:where(.red + .target, .green)", "a2,b2,c1,e2"),
        (".target:where(.red ~ .target, .green)", "a2,b2,c1,e2"),
        (
            ".target:where(.panel > :is(.on + .row, .row:last-child) .target, .green)",
            "b1,b2,c1,e1,e2",
        ),
        (
            ".target:where(.panel > .row:not(.on) .target, .green)",
            "b1,b2,c1,d1,e1,e2",
        ),
        (".target:where(:is(.on > .target), .green)", "a1,a2,b2,c1,e2"),
        (
            ".target:where(.panel:is(.missing ~ .panel, main > .panel) .target, .green)",
            "a1,a2,b1,b2,c1,d1,e1,e2",
        ),
        (".target:not(.on > .target, .green)", "b1,d1,e1"),
        (".target:not(.on .target, .green)", "b1,d1,e1"),
        (".target:not(.on + .row > .target, .green)", "a1,a2,d1,e1"),
        (".target:not(.on ~ .row .target, .green)", "a1,a2,d1,e1"),
        (".target:not(.panel > .row + .row > .target, .green)", "a1,a2,d1"),
        (".target:not(.panel .row:first-child > .target, .green)", "b1,e1"),
        (".target:not(.missing ~ .row > .target, .green)", "a1,a2,b1,d1,e1"),
        (".target:not(#g2 .target, .green)", "a1,a2,b1"),
        (".target:not(.red + .target, .green)", "a1,b1,d1,e1"),
        (".target:not(.red ~ .target, .green)", "a1,b1,d1,e1"),
        (
            ".target:not(.panel > :is(.on + .row, .row:last-child) .target, .green)",
            "a1,a2,d1",
        ),
        (".target:not(.panel > .row:not(.on) .target, .green)", "a1,a2"),
        (".target:not(:is(.on > .target), .green)", "b1,d1,e1"),
        (
            ".target:not(.panel:is(.missing ~ .panel, main > .panel) .target, .green)",
            "",
        ),
        (":is(.row + .row) > .target", "b1,b2,c1,e1,e2"),
        (":not(.on + .row) > .target", "a1,a2,c1,d1,e1,e2"),
        (":where(.on ~ .row) > .target", "b1,b2,c1"),
        (":is(.missing ~ .row, .on ~ .row) > .target", "b1,b2,c1"),
        (":is(.on ~ .row, .missing ~ .row) > .target", "b1,b2,c1"),
        (".target:not(:is(#g1 .blue, .on > span))", "b2,d1,e1,e2"),
        (".target:is(:not(.on > span), .row + .row .green)", "b1,b2,c1,d1,e1,e2"),
        (":is(.panel > :not(.on + .row)) > .target", "a1,a2,c1,d1,e1,e2"),
        (":not(.on + .row) + .row > .target", "b1,b2,e1,e2"),
        (
            ":where(main > :is(.missing ~ section, .panel + .panel)) .target",
            "d1,e1,e2",
        ),
        (".target:is(.on > span, :unknown)", "a1,a2,c1"),
        (".target:not(:where(.on > span, .row + .row > .green))", "b1,d1,e1"),
    ]
    .into_iter()
    .enumerate()
    {
        let sel = parse_list(&tokenize(css), &mut atoms).unwrap().remove(0);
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
fn nested_general_sibling_arguments_keep_distinct_linear_prefix_caches() {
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
    for css in [
        ":is(.absent ~ .row, .row ~ .row)",
        ":where(.absent ~ .row, :not(:not(.row ~ .row)))",
        ":not(:is(.absent ~ .row, .absent ~ .row ~ .row))",
    ] {
        let sel = parse_list(&tokenize(css), &mut atoms).unwrap().remove(0);
        for reverse in [false, true] {
            let ma = MatchAtoms::new(&mut atoms);
            let mut order = nodes.clone();
            if reverse {
                order.reverse();
            }
            for n in order {
                let expected = css.starts_with(":not") || n != nodes[0];
                assert_eq!(matches_indexed(&sel, &m.tree, n, &ma, [0, 0, 0]), expected, "{css}");
            }
            assert!(
                ma.siblings.borrow().visits <= 3 * nodes.len(),
                "{css}: {} visits",
                ma.siblings.borrow().visits
            );
        }
    }
}
