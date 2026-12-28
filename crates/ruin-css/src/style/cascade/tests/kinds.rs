use super::*;

/// Every element matches the rules that it does looked at by itself, whatever kinds came before it, as its states and
/// the sheets change.
#[test]
fn elements_of_a_kind_match_what_each_does_alone() {
    let rows: String = (0..90)
        .map(|i| {
            let (id, on, hidden) = (
                if i % 7 == 0 { "id=\"seven\"" } else { "" },
                if i % 3 == 0 { "on" } else { "" },
                if i % 11 == 0 { "hidden" } else { "" },
            );
            format!(
                "<li {id} class=\"row k{i} {on}\" {hidden}><b class=\"on\">{i}</b><button class=\"{on}\">x</button>\
                 <a href=\"#\" class=\"row on\">y</a><i data-n=\"{i}\"></i></li>"
            )
        })
        .collect();
    let html = format!("<body><ul class=\"list\">{rows}</ul><p class=\"on row\">z</p></body>");
    let sheet = "
        .row { color: red } .on, b, b.on { color: green } li.row.on { margin: 1px } #seven { padding: 1px }
        li:nth-child(odd) { top: 1px } .list > .row > b { left: 1px } .on::before { content: 'a' } * { gap: 1px }
        :is(.on, i) { width: 1px } :not(.on) { height: 1px } li:hover, .on:hover { opacity: 0.5 } li + li { right: 1px }
        [data-n] { order: 1 } i[data-n='4'] { order: 2 } .on.gone { order: 3 } button { order: 4 } .list { order: 5 }
        @container (width > 1px) { b { order: 6 } } .row::before, .row { order: 7 } a:lang(en) { order: 8 }";
    // One whose every rule is told by names, and one with a rule that has to be tried on every element.
    let names =
        ".row { color: red } .on, b, b.on { color: green } li.row.on { margin: 1px } b::before { content: 'a' }";
    let shared = compared(&html, names);
    assert!(shared > 400, "{shared}");
    compared(&html, sheet);
}

/// Compares every element of a page's rules with those matched for it alone, and returns how many took their kind's
/// without matching any.
fn compared(html: &str, sheet: &str) -> usize {
    let mut d = doc(html, sheet);
    let nodes: Vec<NodeId> = d
        .tree
        .descendants(d.tree.root())
        .filter(|&n| d.tree.element(n).is_some())
        .collect();
    assert!(nodes.len() > 400);
    let mut scratch = Scratch::default();
    let mut shared = 0;
    for round in 0..3 {
        if round == 1 {
            for &n in nodes.iter().step_by(4) {
                d.tree
                    .get_mut(n)
                    .unwrap()
                    .state
                    .set(crate::dom::ElementState::HOVER, true);
            }
        }
        // Another index of the same sheets: its rules are found again.
        if round == 2 {
            d.index = RuleIndex::new(&d.sheets, (800.0, 600.0));
        }
        let mut c = Cascader::new(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            std::mem::take(&mut scratch),
        );
        for &n in &nodes {
            let (own, copied) = c.match_rules(n);
            let set = c.scratch.matched_of[n.index()].expect("room for its set").set;
            let kept = c.scratch.matched_sets[set as usize].clone();
            if copied {
                assert_eq!(kept[..], c.scratch.matched[..]);
            } else {
                shared += 1;
            }
            assert_eq!(own, c.gather(n, Moment::Always));
            assert_eq!(kept[..], c.scratch.matched[..], "{:?}", c.tree.element(n));
        }
        scratch = c.scratch;
    }
    shared
}
