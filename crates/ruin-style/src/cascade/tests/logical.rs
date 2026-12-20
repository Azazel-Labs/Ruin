use super::*;

#[test]
fn functional_specificity_and_bucket_unions_cascade_once() {
    let mut d = doc(
        "<div id='parent'><span id='x' class='a b'>x</span><span id='y'>y</span></div>",
        r"
        span { display:inline-block; color:green; width:20px }
        :where(#x) { color:red }
        :is(.a, #unused) { color:blue }
        .a.b { color:red }
        :is(.a, .b) { padding:2px }
        :not(.missing) { height:10px }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("x").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("y").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("x").padding, [Length::Px(2.0); 4]);
    assert_eq!(d.by_id("y").height, Size::Length(Length::Px(10.0)));
    assert_same_as_unshared(&mut d);
}

#[test]
fn nested_ancestor_dependencies_rematch_children_when_only_matching_changes() {
    let mut d = doc(
        "<div id='p'><span id='c'></span></div>",
        r"
        span { color:blue }
        :not(:is(.off, [disabled])) > span { color:red }
        :where(#other:hover, :nth-child(2)) span { width:40px }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").color, Color::from_hex(0xff0000));
    assert!(d.index.affects_descendants(Feature::Class(d.atoms.get("off").unwrap())));
    assert!(
        d.index
            .affects_descendants(Feature::Attr(d.atoms.get("disabled").unwrap()))
    );
    assert!(d.index.affects_descendants(Feature::Id(d.atoms.get("other").unwrap())));
    assert!(d.index.affects_descendants(Feature::State));
    assert!(d.index.positional());
    assert!(d.index.positional_ancestors());
    d.add_class("p", "off");
    assert_eq!(d.by_id("c").color, Color::from_hex(0x0000ff));
    assert_same_as_unshared(&mut d);
}

#[test]
fn forgiving_branches_are_reported_without_dropping_valid_rules() {
    let d = doc(
        "<div id='x' class='ok'></div>",
        ":is(.ok, :unknown) { color:red } :not(.ok, :unknown) { color:blue }",
    );
    assert_eq!(d.by_id("x").color, Color::from_hex(0xff0000));
    assert_eq!(d.diags.iter().filter(|d| d.code == "discarded-selector").count(), 1);
    assert_eq!(d.diags.iter().filter(|d| d.code == "unsupported-selector").count(), 1);
}

#[test]
fn nested_relationship_paths_keep_mutation_scope() {
    for (selector, follow, deep, descendants) in [
        (":is(.a + .b) + .target", 2, false, false),
        (":is(.a .b) + .target", 0, false, true),
        (":is(.a + .b) .target", 1, true, false),
        (".target:is(.a + .b)", 1, false, false),
        (".target:not(.a ~ .b > .c)", usize::MAX, true, false),
        ("p:where(:not(.a + .b)) + .target", 2, false, false),
        (".target:not(.b > .a)", 0, false, false),
    ] {
        let d = doc("<div></div>", &format!("{selector} {{color:red}}"));
        assert!(d.diags.is_empty(), "{:?}", d.diags);
        let feature = Feature::Class(d.atoms.get("a").unwrap());
        assert_eq!(
            d.index.affects_siblings(feature),
            SiblingRestyle {
                preceding: 0,
                following: follow,
                deep
            },
            "{selector}"
        );
        assert_eq!(d.index.affects_descendants(feature), descendants, "{selector}");
    }
}

#[test]
fn complex_alternatives_index_only_their_subject_and_share_cascade_rules() {
    let mut d = doc(
        "<div class='parent'><span id='x' class='a b'></span><span id='y'></span></div>",
        r"
        span {display:inline-block; color:green}
        :where(.parent > #x) {color:red}
        :is(.parent > .a, #unused > span) {color:blue}
        .a.b {color:red}
        :is(.parent > .a, .parent > .b) {padding:2px}
        span:not(.missing > span) {height:10px}
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("x").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("y").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("x").padding, [Length::Px(2.0); 4]);
    assert_same_as_unshared(&mut d);
}

#[test]
fn filtered_position_dependencies_compose_both_sibling_directions() {
    for (selector, following, preceding, deep, descendants) in [
        (":nth-child(2 of .a)", usize::MAX, 0, false, false),
        (":nth-last-child(2 of .a)", 0, usize::MAX, false, false),
        (":nth-last-child(2 of .a) + .target", 1, usize::MAX, false, false),
        (":nth-last-child(2 of .a + .b) .target", 1, usize::MAX, true, true),
        (":nth-child(2 of .a) .target", usize::MAX, 0, true, true),
        (":nth-child(2 of .a > .b) .target", 0, 0, false, true),
        (
            ":nth-last-child(1 of :nth-child(2 of .a))",
            usize::MAX,
            usize::MAX,
            false,
            false,
        ),
    ] {
        let d = doc("<div></div>", &format!("{selector} {{color:red}}"));
        assert!(d.diags.is_empty(), "{:?}", d.diags);
        let feature = Feature::Class(d.atoms.get("a").unwrap());
        assert_eq!(
            d.index.affects_siblings(feature),
            SiblingRestyle {
                following,
                preceding,
                deep
            },
            "{selector}"
        );
        assert_eq!(d.index.affects_descendants(feature), descendants, "{selector}");
        assert!(d.index.positional());
    }
}

#[test]
fn filtered_position_specificity_and_subject_buckets_cascade_correctly() {
    let mut d = doc(
        "<main class='group'><p id='x' class='a'></p><p id='y' class='a'></p><p id='z'></p></main>",
        r"
        p {color:green}
        :nth-child(2 of .group > .a, #absent) {color:blue}
        p.a:nth-child(2) {color:red}
        :nth-child(1 of :where(.a)) {height:10px}
        .a {height:20px}
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("y").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("x").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("z").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("x").height, Size::Length(Length::Px(20.0)));
    assert_same_as_unshared(&mut d);
}
