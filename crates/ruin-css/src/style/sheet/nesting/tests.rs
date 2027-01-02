use crate::dom::{Atoms, Diagnostic, SourceId};

use crate::style::sheet::{Origin, StyleSheet, parse_sheet};
use crate::style::token::tokenize;

fn sheets(nested: &str, flat: &str) -> (StyleSheet, StyleSheet, Vec<Diagnostic>) {
    let mut atoms = Atoms::default();
    let mut diags = Vec::new();
    let a = parse_sheet(nested, SourceId(0), 0, Origin::Author, &mut atoms, &mut diags);
    let mut flat_diags = Vec::new();
    let b = parse_sheet(flat, SourceId(1), 0, Origin::Author, &mut atoms, &mut flat_diags);
    assert!(flat_diags.is_empty(), "{flat_diags:?}");
    (a, b, diags)
}

/// The nested sheet reads as the flat one: the same rules in the same order, with the same selectors,
/// declarations and media groups.
fn same(nested: &str, flat: &str) {
    let (a, b, diags) = sheets(nested, flat);
    assert!(diags.is_empty(), "{diags:?}");
    assert_eq!(a.rules.len(), b.rules.len(), "{nested}");
    for (x, y) in a.rules.iter().zip(&b.rules) {
        assert_eq!(x.selectors, y.selectors, "{nested}");
        let decls = |r: &crate::style::sheet::Rule| r.declarations.iter().map(|d| d.decl.clone()).collect::<Vec<_>>();
        assert_eq!(decls(x), decls(y), "{nested}");
        assert_eq!(x.media.is_some(), y.media.is_some(), "{nested}");
        assert_eq!(x.layer, y.layer, "{nested}");
    }
}

#[test]
fn nested_rules_flatten_in_order() {
    same(
        ".a { color: red; &:hover { color: blue } .b { color: green } > i { color: gray } padding: 1px }",
        ".a { color: red } .a:hover { color: blue } .a .b { color: green } .a > i { color: gray } .a { padding: 1px }",
    );
    same(".a { .b { .c { color: red } } }", ".a .b .c { color: red }");
    same(".a { & + & { color: red } }", ":is(.a) + :is(.a) { color: red }");
}

#[test]
fn a_parent_list_is_matched_with_is() {
    same(
        ".a, .b { & .c { color: red } .d & { color: blue } &.e { color: green } }",
        ":is(.a, .b) .c { color: red } .d :is(.a, .b) { color: blue } :is(.a, .b).e { color: green }",
    );
    same(".a .b { .c & { color: red } }", ".c :is(.a .b) { color: red }");
    same(".a { .x, .y { color: red } }", ".a .x, .a .y { color: red }");
}

#[test]
fn nested_media_supports_and_layers_wrap_their_rules() {
    same(
        ".a { color: red; @media (min-width: 10px) { color: blue; & .b { color: green } } }",
        ".a { color: red } @media (min-width: 10px) { .a { color: blue } .a .b { color: green } }",
    );
    same(
        "@layer base; .a { @layer base { color: red } }",
        "@layer base; @layer base { .a { color: red } }",
    );
    same(
        ".a { @supports (display: grid) { display: grid } }",
        "@supports (display: grid) { .a { display: grid } }",
    );
    same(
        "@media (min-width: 10px) { .a { & .b { color: red } } }",
        "@media (min-width: 10px) { .a .b { color: red } }",
    );
}

#[test]
fn custom_properties_with_blocks_and_other_at_rules_are_left_alone() {
    same(
        ".a { --x: { b }; & .c { color: red } }",
        ".a { --x: { b }; } .a .c { color: red }",
    );
    same(
        "@keyframes k { from { opacity: 0 } } .a { & .b { animation-name: k } }",
        "@keyframes k { from { opacity: 0 } } .a .b { animation-name: k }",
    );
}

#[test]
fn nested_selectors_have_the_specificity_of_is() {
    let (a, b, _) = sheets(".a, #b { .c & { color: red } }", ".c :is(.a, #b) { color: red }");
    assert_eq!(a.rules[0].selectors[0].specificity, b.rules[0].selectors[0].specificity);
    assert_eq!(
        a.rules[0].selectors[0].specificity,
        (1 << 20) + (1 << 10),
        "an id and a class"
    );
}

#[test]
fn what_cant_nest_is_reported() {
    let codes = |css: &str| {
        let (_, _, d) = sheets(css, "");
        d.iter().map(|d| d.code).collect::<Vec<_>>()
    };
    assert_eq!(
        codes(".a { @keyframes k { from { opacity: 0 } } }"),
        ["invalid-nested-at-rule"]
    );
    assert_eq!(codes(".a { @layer { color: red } }"), ["invalid-nested-at-rule"]);
    let deep = format!("{}color: red{}", ".a { ".repeat(40), " }".repeat(40));
    assert!(codes(&deep).contains(&"nesting-too-deep"));
    let doubling = format!("{}color: red{}", ".a { & & & & & & & & { ".repeat(12), " }".repeat(12));
    assert!(codes(&doubling).contains(&"nested-selector-too-long"));
    // Lists without a `&` multiply as well: ten in each of nine are a billion selectors.
    let lists = format!(
        "{}color: red{}",
        ".a,.b,.c,.d,.e,.f,.g,.h,.i,.j { ".repeat(9),
        " }".repeat(9)
    );
    assert!(codes(&lists).contains(&"nested-selector-too-long"));
    assert_eq!(codes(".a { &::before { color: red } }"), Vec::<&str>::new());
}

#[test]
fn a_long_list_nests_in_a_long_list() {
    for (n, amp) in [(40, ""), (40, "& "), (100, ""), (100, "& ")] {
        let parents = list(n, ".a");
        same(
            &format!("{parents} {{ {} {{ color: red }} }}", list(n, &format!("{amp}.b"))),
            &format!("{} {{ color: red }}", list(n, &format!(":is({parents}) .b"))),
        );
    }
}

/// `n` selectors that start with `by`.
fn list(n: usize, by: &str) -> String {
    (0..n).map(|i| format!("{by}{i}")).collect::<Vec<_>>().join(",")
}

/// Each of them is short enough, and together they'd be a hundred times what all of a sheet's may be.
#[test]
fn long_lists_nested_in_one_stop_together() {
    let nested = |body: &str| format!("{} {{ {} {{ {body} }}", list(100, ".a"), list(100, ".b"));
    for css in [
        nested("color: red").replace(
            "{ .b0",
            &format!(
                "{{ {} .b0",
                format!("{} {{ color: red }}", list(100, ".c")).repeat(9000)
            ),
        ),
        nested(&"color: red; i { } ".repeat(9000)),
    ] {
        let mut diags = Vec::new();
        let flat = super::flatten(tokenize(&css), SourceId(0), 0, &mut diags);
        assert!(flat.len() < super::SHEET_TOKENS + 200_000, "{}", flat.len());
        let codes: Vec<_> = diags
            .iter()
            .map(|d| d.code)
            .filter(|&c| c != "unclosed-block")
            .collect();
        assert_eq!(codes, ["nested-selector-too-long"], "once");
    }
}

/// Where each `{` that `css` reports as never closed is.
fn unclosed(css: &str) -> Vec<usize> {
    let (_, _, d) = sheets(css, "");
    let open = d.iter().filter(|d| d.code == "unclosed-block");
    open.map(|d| d.span.start as usize).collect()
}

/// A rule left open takes in the rules after it, as if they were nested in it: its `{` is reported, once.
#[test]
fn an_unclosed_rule_before_others_is_reported_at_its_brace() {
    let css = ".a { color: red;\n.c { color: blue }\n.d { color: green }";
    assert_eq!(unclosed(css), [3]);
    assert_eq!(unclosed(".b { color: red } .a { color: red\n.c { color: blue }"), [21]);
    assert_eq!(unclosed(".a { &:hover { color: red }"), [3]);
    // Each rule left open, and the at-rule around one.
    assert_eq!(unclosed(".a { .b { color: red"), [3, 8]);
    assert_eq!(unclosed("@media (min-width: 1px) { .a { .b { color: red } }"), [24]);
}

/// Nesting that's closed is never reported as open, whatever braces its strings, comments and values hold.
#[test]
fn closed_nesting_is_not_reported_as_open() {
    for css in [
        ".a { color: red; .c { color: blue } } .d { }",
        "@media (min-width: 1px) { .a { .b { color: red } } }",
        "@media (min-width: 1px) { .a { .b { color: red } } } .c { &:hover { color: red } }",
        ".a { @media (min-width: 1px) { color: red; .b { color: blue } } }",
        ".a { @supports (display: grid) { @media (min-width: 1px) { .b { color: blue } } } }",
        "@layer x { @media (min-width: 1px) { .a { @container (min-width: 1px) { color: red } } } }",
        ".a { &::before { content: '{' } /* { */ .b { color: red } }",
        ".a { --x: { b }; .b { --y: { { } }; color: red } }",
    ] {
        assert_eq!(unclosed(css), Vec::<usize>::new(), "{css}");
    }
}

/// While a rule is typed above others, as in the playground, each `{` typed is reported until its `}` is, and
/// nothing is once the rule is whole.
#[test]
fn a_rule_being_typed_is_reported_only_while_its_open() {
    let typed = ".a { color: red; &:hover { color: blue } @media (min-width: 1px) { color: green } }";
    for n in 0..=typed.len() {
        let so_far = &typed[..n];
        let css = format!("{so_far}\n.b {{ color: blue }}\n.c {{ &:hover {{ color: green }} }}");
        let mut open = Vec::new();
        for (k, c) in so_far.char_indices() {
            match c {
                '{' => open.push(k),
                '}' => drop(open.pop()),
                _ => {}
            }
        }
        assert_eq!(unclosed(&css), open, "{so_far}");
    }
}

#[test]
fn a_sheet_without_nesting_is_not_rewritten() {
    for css in [
        ".a { color: red } @media (x) { .b { color: blue } }",
        "@keyframes k { from { opacity: 0 } to { opacity: 1 } }",
        "@font-face { font-family: x }",
    ] {
        assert!(!super::nests(&tokenize(css)), "{css}");
    }
    assert!(super::nests(&tokenize(".a { .b { } }")));
    assert!(super::nests(&tokenize("@media (x) { .a { &:hover { } } }")));
}

#[test]
fn broken_nesting_is_reported_without_panicking() {
    for css in [
        ".a { .b { color: red",
        ".a { .b { color: red }",
        ".a { & { } } }",
        ".a { @media { color: red } }",
        ".a { @media (min-width: 1px) { .b { } ",
        ".a { { } }",
        ".a { , { color: red } }",
        "@media (x) { .a { .b { } }",
        ".a { --x: { ; .b { color: red } }",
        "{ .b { } }",
        ".a { & }",
    ] {
        let (_, _, _) = sheets(css, "");
    }
}

/// Sheets made of nesting's punctuation in random order parse without panicking.
#[test]
fn random_nesting_soup_parses_without_panicking() {
    const PIECES: [&str; 14] = [
        ".a",
        " ",
        "{",
        "}",
        "&",
        ";",
        ":",
        "color: red",
        "@media (min-width: 1px)",
        "@layer",
        ",",
        ">",
        "--x:",
        "(",
    ];
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for _ in 0..4000 {
        let mut css = String::new();
        let n = (seed % 24) as usize + 1;
        for _ in 0..n {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            css.push_str(PIECES[(seed % PIECES.len() as u64) as usize]);
        }
        let _ = sheets(&css, "");
    }
}
