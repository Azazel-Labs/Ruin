use super::*;

#[test]
fn single_rules_stay_with_their_names_and_later_rules_keep_source_order() {
    let d = doc(
        "<div id='a' class='one'></div><p id='b' class='many'></p>",
        ".one { width: 1px } #a { height: 2px }
         .many { width: 3px } #b { height: 4px }
         .many { width: 5px } #b { height: 6px }
         .many { width: 7px } #b { height: 8px }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let atom = |name| d.atoms.get(name).unwrap();
    assert!(matches!(d.index.by_class.get(&atom("one")), Some(Few::One(_))));
    assert!(matches!(d.index.by_id.get(&atom("a")), Some(Few::One(_))));
    assert_eq!(d.index.by_class[&atom("many")].len(), 3);
    assert_eq!(d.index.by_id[&atom("b")].len(), 3);
    for (id, w, h) in [("a", 1.0, 2.0), ("b", 7.0, 8.0)] {
        assert_eq!(d.by_id(id).width, Size::Length(Length::Px(w)));
        assert_eq!(d.by_id(id).height, Size::Length(Length::Px(h)));
    }
}

#[test]
fn a_widgets_rules_share_one_allocation_after_the_first_spill() {
    let mut entries = Few::default();
    let rule = |rule| Entry {
        sheet: 0,
        rule,
        selector: 0,
        key: (1, 1, rule),
    };
    add_named(&mut entries, rule(0));
    add_named(&mut entries, rule(1));
    let capacity = |entries: &Few<Entry>| match entries {
        Few::Many(rules) => rules.capacity(),
        _ => panic!("more than one rule"),
    };
    let room = capacity(&entries);
    for i in 2..4 {
        add_named(&mut entries, rule(i));
        assert_eq!(capacity(&entries), room);
    }
    assert!(entries.iter().enumerate().all(|(i, e)| e.rule as usize == i));
}

#[test]
fn inherited_changes_do_not_reuse_the_previous_occupants_rules() {
    let html = "<div id='parent'><p id='child'></p></div>";
    let mut d = doc(html, ".changed { color: red } p { width: 20px }");
    let child = d.node("child");
    let parent = d.node("parent");
    let other = doc(html, "").node("child");
    assert_eq!(child.index(), other.index());
    assert_ne!(child, other);
    // Leave the wrong set in the child's slot, as after a removal and insertion.
    let slots = &mut d.styles.scratch.matched_of;
    assert_eq!(size_of_val(&slots[child.index()]), 8);
    slots[child.index()] = Some(Matched {
        generation: other.generation(),
        ..slots[parent.index()].unwrap()
    });
    d.add_class("parent", "changed");
    assert_eq!(d.by_id("child").color, Color::from_hex(0xff0000));
    assert_eq!(d.by_id("child").width, Size::Length(Length::Px(20.0)));
    assert_eq!(
        d.styles.scratch.matched_of[child.index()].unwrap().generation,
        child.generation()
    );
}

#[test]
fn a_full_match_cache_still_finds_the_last_set_and_never_wraps() {
    let mut s = Scratch::default();
    for i in 0..MATCHED_SETS as u32 {
        s.matched = vec![(0, i)];
        assert_eq!(s.set_of_matched(), Some(i));
    }
    s.matched[0].1 += 1;
    assert_eq!(s.set_of_matched(), None);
    s.matched[0].1 -= 1;
    assert_eq!(s.set_of_matched(), Some(MATCHED_SETS as u32 - 1));
}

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
    // Alike elements in scopes and out of them, and ones whose nearest scope isn't the last rule's.
    let scoped = "
        .row { color: red } @scope (.list) { .row { color: green } b { left: 1px } }
        @scope (.k4) to (button) { b, .on { color: blue } :scope { top: 1px } }
        @scope (.row.on) { a { order: 1 } } @scope (.list) { a { order: 2 } .on::before { content: 'a' } }
        @scope { p { order: 3 } } @layer base { @scope (li:hover) { i { order: 4 } } }";
    compared(&html, scoped);
    // Only the kinds that a scope's rules may reach are tried one by one.
    let some = ".row { color: red } @scope (.k4) { b { left: 1px } } @scope (li.on) { b { left: 2px } }";
    let shared = compared(&html, some);
    assert!(shared > 0, "{shared}");
}

/// Of alike elements, each has the rules of the scopes it's in, and the nearest scope's of two as specific.
#[test]
fn alike_elements_in_different_scopes_have_their_own_rules() {
    let card = |id: &str| format!("<p class=\"t\" id=\"{id}\">x</p>");
    let html = format!(
        "{}<div class=\"light\">{}<div class=\"dark\">{}<div class=\"light\">{}<div class=\"end\">{}</div></div></div></div>{}",
        card("none"),
        card("light"),
        card("dark"),
        card("again"),
        card("past"),
        card("after"),
    );
    let d = doc(
        &html,
        "@scope (.light) to (.end) { .t { color: #ffffff } } @scope (.dark) { .t { color: #0000ff } }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let black = d.by_id("none").color;
    let (light, dark) = (Color::from_hex(0xffffff), Color::from_hex(0x0000ff));
    for (id, color) in [
        ("light", light),
        ("dark", dark),
        ("again", light),
        // Past the end of both light cards, but in the dark one.
        ("past", dark),
        ("after", black),
    ] {
        assert_eq!(d.by_id(id).color, color, "{id}");
    }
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

/// A rule counts at the most specific of its selectors that match, when a less specific one matches too and another rule
/// is nearer than it.
#[test]
fn a_nearer_scope_doesnt_win_over_a_more_specific_selector_of_a_list() {
    let sheet = "@scope (.in) { .t { color: #ffffff } } .t, #one { color: #0000ff }";
    let d = doc(
        "<div class='in'><p class='t' id='one'>x</p><p class='t' id='two'>x</p></div>",
        sheet,
    );
    assert_eq!(d.by_id("one").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("two").color, Color::from_hex(0xffffff));
}
