use super::*;
use crate::style::navigation::NavigationContext;

#[test]
fn directional_targets_cascade_without_inheritance_and_reset_independently() {
    let d = doc(
        "<div id='p'><div id='c'></div><div id='reset'></div><div id='inherit'></div></div>",
        "#p {nav-up:#Above;nav-right:#side root;nav-down:#below \"frame\";nav-left:#left current}
         #c {nav-up:inherit;nav-right:inherit;nav-down:inherit;nav-left:inherit;nav-right:initial;nav-left:unset}
         #reset {nav-up:#target;all:initial} #inherit {all:inherit}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let p = d.by_id("p").navigation.as_ref().unwrap();
    assert_eq!(&*p[0].as_ref().unwrap().id, "Above");
    assert_eq!(p[1].as_ref().unwrap().context, NavigationContext::Root);
    assert_eq!(p[2].as_ref().unwrap().context, NavigationContext::Named("frame".into()));
    let c = d.by_id("c").navigation.as_ref().unwrap();
    assert_eq!(c[0], p[0]);
    assert_eq!(c[2], p[2]);
    assert!(c[1].is_none() && c[3].is_none());
    assert!(d.by_id("reset").navigation.is_none());
    assert_eq!(d.by_id("inherit").navigation.as_ref(), Some(p));
}

#[test]
fn directional_variables_importance_and_invalid_values() {
    let d = doc(
        "<div id='p'><div id='c'></div></div>",
        "#p {nav-left:#noinherit;--route:#CaseSensitive root}
         #c {nav-up:#first;nav-up:var(--route) !important;nav-up:#last;
             nav-right:#gone;nav-right:var(--missing);nav-down:#author;nav-down:revert}",
    );
    assert_eq!(d.diags.len(), 1);
    assert_eq!(d.diags[0].code, "undefined-variable");
    let c = d.by_id("c").navigation.as_ref().unwrap();
    assert_eq!(&*c[0].as_ref().unwrap().id, "CaseSensitive");
    assert!(c[1..].iter().all(Option::is_none));
    for value in [
        "#123",
        "#",
        "target",
        "auto root",
        "#id sidebar",
        "#id root current",
        "#a,#b",
    ] {
        assert!(props::parse("nav-up", &tokenize(value)).is_err(), "{value}");
    }
}
