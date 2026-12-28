//! The rules in `@starting-style` and `@-ruin-exit-style`: who has one is found by trying them alone.

use super::*;

/// Each element's id, and whether it has a rule for `moment`: by trying those alone, and by matching all of its rules
/// with them.
fn both_ways(d: &mut Doc, moment: Moment) -> Vec<(String, bool, bool)> {
    let elements: Vec<(NodeId, Atom)> = d
        .tree
        .descendants(d.tree.root())
        .filter_map(|n| Some((n, d.tree.element(n)?.id?)))
        .collect();
    let names: Vec<String> = elements.iter().map(|&(_, id)| d.atoms.name(id).to_string()).collect();
    let input = CascadeInput {
        tree: &d.tree,
        atoms: &mut d.atoms,
        sheets: &d.sheets,
        index: &d.index,
        source: SourceId(0),
        viewport: (800.0, 600.0),
        fonts: None,
    };
    let entries = match moment {
        Moment::Starting => &d.index.starting,
        Moment::Exit => &d.index.exiting,
        Moment::Always => panic!("every rule but those of a moment"),
    };
    let mut c = Cascader::new(input, Scratch::default());
    let mut found = Vec::new();
    for ((node, _), name) in elements.into_iter().zip(names) {
        // First, so that nothing the whole match keeps can help it.
        let alone = c.matches_any(node, entries);
        c.gather(node, moment);
        let among_all = c
            .scratch
            .matched
            .iter()
            .any(|&(s, r)| d.sheets[s as usize].rules[(r & RULE_BITS) as usize].moment == moment);
        found.push((name, alone, among_all));
    }
    found
}

#[test]
fn the_rules_of_a_moment_tried_alone_find_the_same_elements() {
    const RULES: &str = "
        .a { opacity: 0 }
        #by-id, .nobody { opacity: 0 }
        ul > li:first-child { opacity: 0 }
        .near + p { opacity: 0 }
        [data-in='yes']:not(.a) { opacity: 0 }
        section:has(> .inner) { opacity: 0 }
        @media (min-width: 9999px) { .wide { opacity: 0 } }
        @media (min-width: 10px) { .narrow { opacity: 0 } }
        @layer low { .layered { opacity: 0 } }
        @scope (.from) to (.until) { .scoped { opacity: 0 } }";
    let html = "<div id='plain' class='b'></div><div id='class' class='a b'></div><div id='by-id'></div>
        <ul id='list'><li id='first'></li><li id='second'></li></ul>
        <p id='before' class='near'></p><p id='after'></p>
        <div id='attr' data-in='yes'></div><div id='other-attr' data-in='no'></div>
        <section id='has'><b class='inner'></b></section><section id='has-not'><i><b class='inner'></b></i></section>
        <div id='wide' class='wide'></div><div id='narrow' class='narrow'></div><div id='layered' class='layered'></div>
        <div class='from'><i id='in-scope' class='scoped'></i><div class='until'><i id='past-scope' class='scoped'></i>
        </div></div><i id='no-scope' class='scoped'></i>";
    let with = [
        "class", "by-id", "first", "after", "attr", "has", "narrow", "layered", "in-scope",
    ];
    for (moment, at) in [
        (Moment::Starting, "@starting-style"),
        (Moment::Exit, "@-ruin-exit-style"),
    ] {
        // Those that apply always are found by neither, though they're for the same elements.
        let mut d = doc(
            html,
            &format!("div, li, p, i, section {{ color: red }} {at} {{ {RULES} }}"),
        );
        assert!(d.diags.is_empty(), "{:?}", d.diags);
        let found = both_ways(&mut d, moment);
        assert_eq!(found.len(), 18);
        for (id, alone, among_all) in found {
            assert_eq!(alone, among_all, "{at}: #{id}");
            assert_eq!(alone, with.contains(&&*id), "{at}: #{id}");
        }
    }
}
