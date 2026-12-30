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
        let may: Vec<bool> = found.iter().map(|(id, ..)| may_exit(&d, id)).collect();
        for ((id, alone, among_all), may) in found.into_iter().zip(may) {
            assert_eq!(alone, among_all, "{at}: #{id}");
            assert_eq!(alone, with.contains(&&*id), "{at}: #{id}");
            // What tells most of the others apart misses none.
            assert!(may || !alone || moment != Moment::Exit, "#{id} may");
            assert!(!may || id != "plain", "#{id} has none of what they ask for");
        }
    }
}

/// What [`RuleIndex::may_exit`] says of the element with this id.
fn may_exit(d: &Doc, id: &str) -> bool {
    let id = d.atoms.get(id);
    let node = d
        .tree
        .descendants(d.tree.root())
        .find(|&n| d.tree.element(n).is_some_and(|e| e.id == id));
    d.index.may_exit(d.tree.element(node.unwrap()).unwrap())
}

#[test]
fn an_exit_rule_for_every_element_may_be_for_any() {
    let page = |rule: &str| {
        doc(
            "<div id='plain' class='b'></div>",
            &format!("@-ruin-exit-style {{ {rule} }}"),
        )
    };
    for rule in [
        "* { opacity: 0 }",
        ".a, * { opacity: 0 }",
        ":not(.a) { opacity: 0 }",
        ":is(.a, .b) { opacity: 0 }",
    ] {
        assert!(may_exit(&page(rule), "plain"), "{rule}");
    }
    for rule in [
        ".a { opacity: 0 }",
        "p { opacity: 0 }",
        "#other { opacity: 0 }",
        "[title] { opacity: 0 }",
    ] {
        assert!(!may_exit(&page(rule), "plain"), "{rule}");
    }
}
