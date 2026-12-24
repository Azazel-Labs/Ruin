use super::*;

#[test]
fn languages_share_styles_and_have_one_pseudo_class_specificity() {
    let mut d = doc(
        "<main lang='fr'><p id='a'></p><p id='b' lang='en'></p><p id='c'></p></main>",
        r#"
        p:lang(fr, en) {color:red}
        p:lang(en) {color:blue}
        @supports selector(:lang("*-Latn", fr)) { p {padding:3px} }
        @supports selector(:lang(*)) { p {padding:9px} }
        p:not(:lang(en)) {height:20px}
    "#,
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("a").color, Color::from_hex(0xff0000));
    assert_eq!(d.by_id("b").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("c").color, Color::from_hex(0xff0000));
    assert_eq!(d.by_id("c").padding, [Length::Px(3.0); 4]);
    assert_same_as_unshared(&mut d);
}

#[test]
fn inherited_language_dependencies_reach_descendants_and_related_siblings() {
    for (selector, following, preceding, deep) in [
        (":lang(fr)", 0, 0, false),
        (":lang(fr) + p", 1, 0, false),
        (":not(:lang(fr)) ~ p span", usize::MAX, 0, true),
        (":nth-last-child(2 of :lang(fr)) span", 0, usize::MAX, true),
    ] {
        let d = doc("<main></main>", &format!("{selector} {{color:red}}"));
        let lang = Feature::Attr(d.atoms.get("lang").unwrap());
        assert!(d.index.affects_descendants(lang), "{selector}");
        assert_eq!(
            d.index.affects_siblings(lang),
            SiblingRestyle {
                following,
                preceding,
                deep
            },
            "{selector}"
        );
    }
    let d = doc(
        "<main lang='fr'></main>",
        "@media (width > 1000px) { :lang(fr) {color:red} }",
    );
    assert!(!d.index.affects_descendants(Feature::Attr(d.atoms.get("lang").unwrap())));
}
