use super::*;

fn query(query: &str) -> bool {
    let d = doc(
        "<div id='c'></div>",
        &format!("@supports {query} {{#c {{width:37px}}}}"),
    );
    d.by_id("c").width == Size::Length(Length::Px(37.0))
}

#[test]
fn feature_queries_use_supported_values_and_declaration_syntax() {
    for condition in [
        "(display:grid)",
        "(display: flex !important)",
        "(width:revert-layer)",
        "(width:var(--absent))",
        "(width:var(--absent,))",
        "(--empty:)",
        "(--tokens:{a:b;c:d})",
        "(--tokens:[a ! b])",
        "(--tokens:future(value))",
        r"(d\69 splay:gr\69 d)",
        r"(--\78 :red)",
        r"(width:v\61 r(--x, 1px))",
        "(width:calc(1px + 2px))",
        "(width:calc(var(--x) + 1px))",
    ] {
        assert!(query(condition), "{condition}");
    }
    for condition in [
        "(display:contents)",
        "(display:bogus)",
        "(made-up:initial)",
        "(writing-mode:upright)",
        "(width:)",
        "(width:1px;)",
        "(width:1px!important!important)",
        "(--:red)",
        "(--tokens:!foo)",
        "(--tokens:red;)",
        "(width:var())",
        "(width:var(x))",
        "(width:var(--))",
        "(width:var(--x red))",
        "(width:var(--x, var(bad)))",
        "(width:var(--x,!important))",
        "(--tokens:var(--x,red;blue))",
        "(width:calc(1px+2px))",
        "selector(div, span)",
    ] {
        assert!(!query(condition), "{condition}");
    }
}

#[test]
fn boolean_grammar_and_future_syntax_preserve_false_vs_invalid() {
    for condition in [
        "not (display:contents)",
        "(display:grid) and (width:1px)",
        "(display:contents) or (display:flex) or (display:grid)",
        "((display:grid) and (width:1px)) or (future:unknown)",
        "not future([a] {b:c;d:e})",
        "not (future tokens)",
        "not ()",
        "not ((display:grid) and (width:1px) or (height:1px))",
        r"n\6f t (display:contents)",
        "(display:grid) AND (width:1px)",
        "not/**/(unknown:value)",
        "(display:grid)and/**/(width:1px)",
    ] {
        assert!(query(condition), "{condition}");
    }
    for condition in [
        "",
        "display:grid",
        "not not (display:grid)",
        "(display:grid) and (width:1px) or (height:1px)",
        "not (display:contents) and (width:1px)",
        "(display:grid) or garbage",
        "(display:grid) and",
        "(display:grid), (width:1px)",
        "(display:grid) trailing",
        "(display:grid) or future([)])",
        "selector([a=\"bad\nstring\"])",
    ] {
        assert!(!query(condition), "{condition}");
    }
}

#[test]
fn selector_queries_reject_unsupported_forgiving_branches_recursively() {
    for condition in [
        "selector(div > .item:hover)",
        "selector(input:checked + label)",
        "selector(:nth-child(2 of .row, .group > .item))",
        "selector(:nth-last-child(odd of :not([hidden])))",
        "selector(:is(.a, .b > .c))",
        "selector(:where(.a + .b, :not(.a ~ .c)))",
        "selector(.lead ~ .item)",
        "selector(:is(.a, :where(.b, #c)))",
        "selector([data-x='X' i])",
        "selector(::before)",
        "selector(:has(.a))",
        "selector(.card:has(> img, + .x))",
        r"s\65 lector(.x\:y)",
    ] {
        assert!(query(condition), "{condition}");
    }
    for condition in [
        "selector(:has(:has(.a)))",
        "selector(:has(::before))",
        "selector(:nth-of-type(2 of .a))",
        "selector(:nth-child(2 of .a, :unknown))",
        "selector(:nth-child(2 of :is(.a,:unknown)))",
        "selector(:nth-child(2 of :is()))",
        "selector(:is(.a > :where(.b, :unknown)))",
        "selector(:not(.a > ::before))",
        "selector(:is(.a, :unknown))",
        "selector(:is(.a, :where(.b,:unknown)))",
        "selector(::-webkit-unknown)",
        "selector(a|b)",
        "selector([x|href])",
        "selector()",
        "selector(>div)",
        "selector(:is())",
        "selector(:where())",
        "selector(:is(.a,))",
        "selector(:is(.a,:where()))",
    ] {
        assert!(!query(condition), "{condition}");
    }
}

#[test]
fn inactive_groups_cannot_register_layers_or_keyframes_or_emit_feature_errors() {
    let mut d = doc(
        "<div id='c'></div>",
        r"
        @supports (display:contents) {
            @layer theme, base;
            @keyframes absent {from {opacity:0} to {opacity:1}}
            :unknown {made-up:garbage}
        }
        @supports (display:grid) {
            @layer base, theme;
            @layer base {#c {width:20px}}
            @layer theme {
                @supports not selector(:nth-of-type(2 of *)) {
                    #c {width:40px;--value:17px}
                    #c.changed {width:revert-layer;height:var(--value)}
                    @keyframes present {from {opacity:0} to {opacity:1}}
                }
            }
        }
        #c {padding:3px}
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(40.0)));
    assert_eq!(d.by_id("c").padding[0], Length::Px(3.0));
    assert!(d.index.keyframes(&d.sheets, "absent").is_none());
    assert!(d.index.keyframes(&d.sheets, "present").is_some());
    d.add_class("c", "changed");
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(20.0)));
    assert_eq!(d.by_id("c").height, Size::Length(Length::Px(17.0)));
    assert_same_as_unshared(&mut d);
}

#[test]
fn invalid_queries_recover_after_their_blocks_and_report_source_spans() {
    let css = "@supports (display:grid) or nonsense {div{width:99px}} div{height:17px}";
    let mut atoms = Atoms::default();
    let mut diags = Vec::new();
    let sheet = parse_sheet(css, SourceId(7), 80, Origin::Author, &mut atoms, &mut diags);
    assert_eq!(sheet.rules.len(), 1);
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].code, "invalid-supports");
    assert_eq!(diags[0].span.start, 80);
    let d = doc("<div id='c'></div>", "@supports (display:grid); #c{height:17px}");
    assert!(d.diags.iter().any(|d| d.code == "invalid-supports"));
    assert_eq!(d.by_id("c").height, Size::Length(Length::Px(17.0)));
}

#[test]
fn deeply_nested_conditions_do_not_recurse_on_the_rust_stack() {
    let condition = format!("{}display:grid{}", "(".repeat(4096), ")".repeat(4096));
    assert!(query(&condition));
}

#[test]
fn malformed_variable_declarations_are_rejected_before_cascade() {
    let d = doc(
        "<div id='c'></div>",
        r"#c {
        width:19px; height:23px; --valid:31px;
        width:var(--valid junk); height:var(--valid, var(wrong)); --valid:!oops;
        --:invalid; padding-left:var(--valid);
    }",
    );
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(19.0)));
    assert_eq!(d.by_id("c").height, Size::Length(Length::Px(23.0)));
    assert_eq!(d.by_id("c").padding[3], Length::Px(31.0));
    assert_eq!(d.diags.len(), 4);
}
