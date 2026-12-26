use super::*;
use crate::dom::{SourceId, parse};
use crate::style::token::tokenize;

fn parsed(src: &str) -> AttrSel {
    let mut atoms = Atoms::default();
    parse_list(&tokenize(src), &mut atoms).unwrap()[0].subject().attrs[0].clone()
}

#[test]
fn flags_apply_to_every_operator_without_unicode_case_folding() {
    for (op, needle, value) in [
        ("=", "AbCd", "aBcD"),
        ("~=", "AbCd", "one\taBcD\ntwo"),
        ("|=", "AbCd", "aBcD-US"),
        ("^=", "AbCd", "aBcDef"),
        ("$=", "AbCd", "efaBcD"),
        ("*=", "AbCd", "efaBcDgh"),
        ("*=", "éA", "xéay"),
    ] {
        for flag in ["i", "I"] {
            assert!(parsed(&format!("[data-x{op}'{needle}' {flag}]")).matches(value, Namespace::Html));
            assert!(parsed(&format!("[data-x{op}'{needle}' {flag}]")).matches(value, Namespace::Svg));
        }
        for flag in ["", "s", "S"] {
            assert!(!parsed(&format!("[data-x{op}'{needle}' {flag}]")).matches(value, Namespace::Html));
        }
    }
    for (needle, value) in [("é", "É"), ("i", "İ"), ("ss", "ß")] {
        assert!(!parsed(&format!("[data-x*='{needle}' i]")).matches(value, Namespace::Html));
    }
    // Empty substrings/words match nothing; empty equality still matches an existing empty attribute.
    for op in ["~=", "^=", "$=", "*="] {
        for value in ["", "abc", " "] {
            assert!(!parsed(&format!("[data-x{op}'' i]")).matches(value, Namespace::Html));
        }
    }
    assert!(parsed("[data-x='' i]").matches("", Namespace::Html));
    assert!(!parsed("[data-x~='a b' i]").matches("a b", Namespace::Html));
    assert!(!parsed("[data-x~='b' i]").matches("a\u{b}b", Namespace::Html));
    assert!(!parsed("[data-x~='b' i]").matches("a\u{a0}b", Namespace::Html));
    assert!(!parsed("[data-x|='en' i]").matches("english", Namespace::Html));
    assert!(!parsed("[data-x^='longer' i]").matches("x", Namespace::Html));
    assert!(!parsed("[data-x$='longer' i]").matches("x", Namespace::Html));
}

#[test]
fn html_defaults_and_explicit_sensitive_flags_preserve_attribute_values() {
    for name in [
        "dir",
        "type",
        "lang",
        "rel",
        "accept-charset",
        "bgcolor",
        "target",
        "media",
    ] {
        assert!(parsed(&format!("[{name}='mixed']")).matches("MiXeD", Namespace::Html));
        assert!(!parsed(&format!("[{name}='mixed']")).matches("MiXeD", Namespace::Svg));
        assert!(!parsed(&format!("[{name}='mixed' s]")).matches("MiXeD", Namespace::Html));
    }
    for name in ["id", "class", "data-x", "title", "href", "aria-label"] {
        assert!(!parsed(&format!("[{name}='mixed']")).matches("MiXeD", Namespace::Html));
    }
    let mut atoms = Atoms::default();
    let m = parse(
        SourceId(0),
        "<div dir='RTL'></div><svg lang='EN'><g lang='EN'/></svg>",
        &mut atoms,
    );
    assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
    let ma = MatchAtoms::new(&mut atoms);
    let nodes: Vec<_> = m
        .tree
        .descendants(m.tree.root())
        .filter(|&n| m.tree.element(n).is_some())
        .collect();
    for (src, expected) in [
        ("[dir=rtl]", [true, false, false]),
        ("[dir=rtl s]", [false, false, false]),
        ("[dir=RTL s]", [true, false, false]),
        ("[lang=en]", [false, false, false]),
        ("[lang=en i]", [false, true, true]),
    ] {
        let selector = &parse_list(&tokenize(src), &mut atoms).unwrap()[0];
        assert_eq!(
            nodes
                .iter()
                .map(|&n| matches(selector, &m.tree, n, &ma))
                .collect::<Vec<_>>(),
            expected,
            "{src}"
        );
    }
    assert_eq!(
        m.tree
            .element(nodes[0])
            .unwrap()
            .attr(atoms.get("dir").unwrap())
            .unwrap()
            .value,
        "RTL"
    );
}

#[test]
fn flag_syntax_and_specificity_follow_selectors() {
    let mut atoms = Atoms::default();
    for valid in ["[x=y i]", "[x='y'i]", "[x=y S]", "[x='y'/**/i]", "[x=y\nI]"] {
        assert_eq!(
            parse_list(&tokenize(valid), &mut atoms).unwrap()[0].specificity,
            1 << 10
        );
    }
    for invalid in [
        "[x i]",
        "[x=y q]",
        "[x=y i s]",
        "[x=y 'i']",
        "[x=]",
        "[x~ =y]",
        "[x^/**/=y]",
    ] {
        assert!(parse_list(&tokenize(invalid), &mut atoms).is_err(), "{invalid}");
    }
    let selector = &parse_list(&tokenize(":where([dir=rtl i]):not([type=text s])"), &mut atoms).unwrap()[0];
    assert_eq!(selector.specificity, 1 << 10);
}

#[test]
fn of_type_counts_namespace_as_well_as_tag_after_moves() {
    let mut atoms = Atoms::default();
    let mut m = parse(SourceId(0), "<g></g><svg><g/></svg>", &mut atoms);
    let nodes: Vec<_> = m
        .tree
        .descendants(m.tree.root())
        .filter(|&n| m.tree.element(n).is_some())
        .collect();
    m.tree.append(nodes[1], nodes[0]);
    let ma = MatchAtoms::new(&mut atoms);
    for src in [
        ":first-of-type",
        ":last-of-type",
        ":only-of-type",
        ":nth-of-type(1)",
        ":nth-last-of-type(1)",
    ] {
        let selector = &parse_list(&tokenize(src), &mut atoms).unwrap()[0];
        for n in [nodes[0], nodes[2]] {
            assert!(matches(selector, &m.tree, n, &ma), "{src}");
        }
    }
}
