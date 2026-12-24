use super::*;

#[test]
fn canonical_aliases_and_extlang_forms() {
    for (raw, expected) in [
        ("iw-IL", "he-il"),
        ("i-klingon", "tlh"),
        ("zh-hakka", "zh-hak"),
        ("cmn-Hans-CN", "zh-cmn-hans-cn"),
        ("zh-cmn-Hans-CN", "zh-cmn-hans-cn"),
        ("en-BU", "en-mm"),
        ("en-b-bbb-a-aaa-x-private", "en-a-aaa-b-bbb-x-private"),
        ("de-x-BU", "de-x-bu"),
        ("en-Latn", "en-latn"),
        (" en ", " en "),
        ("*", "*"),
        ("*-BU", "*-mm"),
        ("", ""),
    ] {
        assert_eq!(canonical::extlang(raw), expected, "{raw}");
    }
    for table in [
        registry::TAGS,
        registry::LANGUAGES,
        registry::SCRIPTS,
        registry::REGIONS,
        registry::VARIANTS,
        registry::EXTLANGS,
    ] {
        assert!(table.windows(2).all(|p| p[0].0 < p[1].0));
    }
    for &(old, preferred) in registry::TAGS.iter().chain(registry::LANGUAGES) {
        assert_eq!(canonical::extlang(old), canonical::extlang(preferred), "{old}");
    }
    for &(language, prefix) in registry::EXTLANGS {
        let tag = canonical::extlang(language);
        assert_eq!(tag, canonical::extlang(&format!("{prefix}-{language}")), "{language}");
        assert_eq!(canonical::extlang(&tag), tag);
    }
}

#[test]
fn extended_filtering_handles_wildcards_singletons_and_unknown_languages() {
    for (range, tag, expected) in [
        ("de-DE", "de-Latn-DE-1996", true),
        ("de-*-DE", "de-DE", true),
        ("de-DE", "de-x-DE", false),
        ("*-CH", "fr-CH", true),
        ("*-CH", "fr-x-CH", false),
        ("*", "und", true),
        ("*", "", false),
        ("", "", true),
        ("", "und", false),
        ("en", "eng", false),
        ("en-*", "en", true),
        ("de-x-DE", "de-x-DE", true),
    ] {
        assert_eq!(extended(range, tag), expected, "{range}, {tag}");
    }
}

// Ordinary cases were captured from Chrome 158.0.8127.108. Extended filtering,
// string/list syntax and canonicalization use the normative Selectors 4 / RFC cases:
// the captured Chrome currently implements only the older identifier/prefix behavior.
#[test]
fn inherited_ranges_and_syntax_match_the_browser_subset_and_level_four_rules() {
    use crate::style::token::tokenize;
    let mut atoms = Atoms::default();
    let markup = crate::dom::parse(crate::dom::SourceId(0), HTML, &mut atoms);
    for (css, expected) in CASES {
        let parsed = parse_list(&tokenize(css), &mut atoms);
        if *expected == "INVALID" {
            assert!(parsed.is_err(), "{css}");
            continue;
        }
        let selector = parsed.unwrap_or_else(|e| panic!("{css}: {e:?}")).remove(0);
        let ma = MatchAtoms::new(&mut atoms);
        let got = markup
            .tree
            .descendants(markup.tree.root())
            .filter(|&n| matches(&selector, &markup.tree, n, &ma))
            .filter_map(|n| markup.tree.element(n).and_then(|e| e.id).map(|id| atoms.name(id)))
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(&got, expected, "{css}");
    }
}

const HTML: &str = r#"<main id="scope" lang=""><section id="inherited" lang="fr"><p id="child"></p><div lang="" id="stop"><span id="unknown"></span></div></section><section id="t0" lang="en"><span id="c0"></span></section><section id="t1" lang="en-US"><span id="c1"></span></section><section id="t2" lang="en-Latn-GB"><span id="c2"></span></section><section id="t3" lang="fr-BE"><span id="c3"></span></section><section id="t4" lang="de-DE"><span id="c4"></span></section><section id="t5" lang="de-Latn-DE-1996"><span id="c5"></span></section><section id="t6" lang="de-x-DE"><span id="c6"></span></section><section id="t7" lang="de"><span id="c7"></span></section><section id="t8" lang="zh-Hant-CN"><span id="c8"></span></section><section id="t9" lang="cmn-Hans-CN"><span id="c9"></span></section><section id="t10" lang="zh-cmn-Hans-CN"><span id="c10"></span></section><section id="t11" lang="iw"><span id="c11"></span></section><section id="t12" lang="he"><span id="c12"></span></section><section id="t13" lang="i-klingon"><span id="c13"></span></section><section id="t14" lang="tlh"><span id="c14"></span></section><section id="t15" lang="und"><span id="c15"></span></section><section id="t16" lang=""><span id="c16"></span></section><section id="t17" lang=" en "><span id="c17"></span></section><section id="t18" lang="unknown"><span id="c18"></span></section><section id="t19" lang="EN-us"><span id="c19"></span></section><section id="t20" lang="en-BU"><span id="c20"></span></section><section id="t21" lang="en-MM"><span id="c21"></span></section><section id="t22" lang="en-b-bbb-a-aaa"><span id="c22"></span></section><section id="t23" lang="en-a-aaa-b-bbb"><span id="c23"></span></section><section id="t24" lang="x-private"><span id="c24"></span></section><section id="t25" lang="de-DE-x-goethe"><span id="c25"></span></section><section id="t26" lang="bad_tag"><span id="c26"></span></section></main>"#;
const CASES: &[(&str, &str)] = &[
    (
        r#"[id]:lang(en)"#,
        "t0,c0,t1,c1,t2,c2,t19,c19,t20,c20,t21,c21,t22,c22,t23,c23",
    ),
    (
        r#"[id]:lang(EN)"#,
        "t0,c0,t1,c1,t2,c2,t19,c19,t20,c20,t21,c21,t22,c22,t23,c23",
    ),
    (r#"[id]:lang(en-US)"#, "t1,c1,t19,c19"),
    (r#"[id]:lang(fr)"#, "inherited,child,t3,c3"),
    (r#"[id]:lang(fr-be)"#, "t3,c3"),
    (r#"[id]:lang(de)"#, "t4,c4,t5,c5,t6,c6,t7,c7,t25,c25"),
    (r#"[id]:lang(und)"#, "t15,c15"),
    (r#"[id]:lang(x-private)"#, "t24,c24"),
    (
        r#"[id]:lang(\65 n)"#,
        "t0,c0,t1,c1,t2,c2,t19,c19,t20,c20,t21,c21,t22,c22,t23,c23",
    ),
    (
        r#"[id]:is(:lang(fr),:lang(de))"#,
        "inherited,child,t3,c3,t4,c4,t5,c5,t6,c6,t7,c7,t25,c25",
    ),
    (r#"[id]:nth-child(2 of :lang(fr))"#, "t3"),
    (r#"[id]:lang(en-GB)"#, "t2,c2"),
    (r#"[id]:lang(de-DE)"#, "t4,c4,t5,c5,t25,c25"),
    (r#"[id]:lang("*-DE")"#, "t4,c4,t5,c5,t25,c25"),
    (r#"[id]:lang("de-*")"#, "t4,c4,t5,c5,t6,c6,t7,c7,t25,c25"),
    (r#"[id]:lang("")"#, "scope,stop,unknown,t16,c16"),
    (
        r#"[id]:lang("*")"#,
        "inherited,child,t0,c0,t1,c1,t2,c2,t3,c3,t4,c4,t5,c5,t6,c6,t7,c7,t8,c8,t9,c9,t10,c10,t11,c11,t12,c12,t13,c13,t14,c14,t15,c15,t17,c17,t18,c18,t19,c19,t20,c20,t21,c21,t22,c22,t23,c23,t24,c24,t25,c25,t26,c26",
    ),
    (r#"[id]:lang("*-Latn")"#, "t2,c2,t5,c5"),
    (r#"[id]:lang("zh-*-CN")"#, "t8,c8,t9,c9,t10,c10"),
    (r#"[id]:lang(cmn)"#, "t9,c9,t10,c10"),
    (r#"[id]:lang(zh)"#, "t8,c8,t9,c9,t10,c10"),
    (r#"[id]:lang(iw)"#, "t11,c11,t12,c12"),
    (r#"[id]:lang(he)"#, "t11,c11,t12,c12"),
    (r#"[id]:lang(i-klingon)"#, "t13,c13,t14,c14"),
    (r#"[id]:lang(tlh)"#, "t13,c13,t14,c14"),
    (r#"[id]:lang(en-BU)"#, "t20,c20,t21,c21"),
    (r#"[id]:lang(en-MM)"#, "t20,c20,t21,c21"),
    (r#"[id]:lang("en-b-bbb-a-aaa")"#, "t22,c22,t23,c23"),
    (r#"[id]:lang("en-a-aaa-b-bbb")"#, "t22,c22,t23,c23"),
    (r#"[id]:lang("bad_tag")"#, "t26,c26"),
    (
        r#"[id]:lang(en,fr)"#,
        "inherited,child,t0,c0,t1,c1,t2,c2,t3,c3,t19,c19,t20,c20,t21,c21,t22,c22,t23,c23",
    ),
    (r#"[id]:lang("\66 r")"#, "inherited,child,t3,c3"),
    (r#"[id]:lang(" en ")"#, "t17,c17"),
    (r#"[id]:lang("de-*-DE")"#, "t4,c4,t5,c5,t25,c25"),
    (r#"[id]:lang("*-x-DE")"#, "t6,c6"),
    (r#"[id]:lang("de-DE-x-goethe")"#, "t25,c25"),
    (r#"[id]:lang("en--US")"#, ""),
    (r#"[id]:lang("bad tag")"#, ""),
    (r#"[id]:lang(en,)"#, "INVALID"),
    (r#"[id]:lang()"#, "INVALID"),
    (r#"[id]:lang(*)"#, "INVALID"),
    (r#"[id]:lang(1)"#, "INVALID"),
    (r#"[id]:lang(en fr)"#, "INVALID"),
    (r#"[id]:lang("en" i)"#, "INVALID"),
];

#[test]
fn inherited_language_resolution_visits_each_node_once() {
    use crate::style::token::tokenize;
    let mut atoms = Atoms::default();
    let markup = crate::dom::parse(
        crate::dom::SourceId(0),
        &format!(
            "<main lang='cmn-Hans-CN'>{}<p id='last'></p>{}</main>",
            "<div>".repeat(800),
            "</div>".repeat(800)
        ),
        &mut atoms,
    );
    let selectors = parse_list(&tokenize(":lang(zh), :lang(cmn), :lang(\"*-CN\")"), &mut atoms).unwrap();
    let nodes: Vec<_> = markup
        .tree
        .descendants(markup.tree.root())
        .filter(|&n| markup.tree.element(n).is_some())
        .collect();
    for reverse in [false, true] {
        let ma = MatchAtoms::new(&mut atoms);
        let mut order = nodes.clone();
        if reverse {
            order.reverse();
        }
        for node in order {
            for selector in &selectors {
                assert!(matches(selector, &markup.tree, node, &ma));
            }
        }
        assert_eq!(ma.languages.borrow().visits, nodes.len());
        assert_eq!(ma.languages.borrow().tags.len(), 1);
    }
}
