use super::*;

#[test]
fn sibling_dependencies_distinguish_local_descendant_and_following_mutations() {
    let d = doc(
        "<main></main>",
        ".a + .b + p {color:red} #x ~ [end] span {color:blue} [start] > .c + .d {color:green} :not(:hover) + p {width:1px} @media (width < 10px) {.inactive ~ p {width:2px}}",
    );
    let feature = |name| Feature::Class(d.atoms.get(name).unwrap());
    assert_eq!(
        d.index.affects_siblings(feature("a")),
        SiblingRestyle {
            preceding: 0,
            following: 2,
            deep: false
        }
    );
    assert_eq!(
        d.index.affects_siblings(feature("b")),
        SiblingRestyle {
            preceding: 0,
            following: 1,
            deep: false
        }
    );
    assert_eq!(
        d.index.affects_siblings(Feature::Id(d.atoms.get("x").unwrap())),
        SiblingRestyle {
            preceding: 0,
            following: usize::MAX,
            deep: true
        }
    );
    assert!(
        d.index
            .affects_descendants(Feature::Attr(d.atoms.get("start").unwrap()))
    );
    assert!(!d.index.affects_descendants(feature("a")));
    assert_eq!(
        d.index.affects_siblings(Feature::State),
        SiblingRestyle {
            preceding: 0,
            following: 1,
            deep: false
        }
    );
    assert_eq!(d.index.affects_siblings(feature("inactive")), SiblingRestyle::default());
    assert!(d.index.positional());
    assert!(d.index.positional_ancestors());
}

/// Every page has Ruin's own sheets: a rule there that asks where a child is among its siblings would have each page
/// match a list's items again whenever one is added.
#[test]
fn ruins_own_sheets_dont_ask_where_a_child_is() {
    let d = doc("<main><p>One</p></main>", "p { color: red }");
    assert!(!d.index.positional());
    assert!(!d.index.positional_ancestors());
    assert!(doc("<main></main>", "p:only-child { color: red }").index.positional());
}

#[test]
fn a_long_list_of_states_beside_one_of_classes_is_recorded_once_for_each_class() {
    let classes: Vec<_> = (0..1000).map(|i| format!(".a{i}")).collect();
    let states = [":hover", ":is(:focus, :hover)", ":not(:active)", "main > :hover"].repeat(250);
    let css = format!(":is({}):is({}) b {{ color: red }}", classes.join(","), states.join(","));
    let d = doc("<main></main>", &css);
    let recorded = d.index.states.recorded;
    assert!((3000..3100).contains(&recorded), "{recorded}");
}
