use super::*;

#[test]
fn escaped_selectors_properties_variables_layers_and_keyframes_share_identity() {
    let mut d = doc(
        r"<div id='parent'><div id='1:item' class='x:y' data-name='A B'></div></div>",
        r"
        @\6c ayer ba\73 e, theme;
        @layer base {#\31 \:item {width:23px; --Mi\78 : 37px}}
        @layer theme {
            #parent {--saved:v\61 r(--base);--base:41px}
            d\69 v.x\:y[data\2d name='A\20 B' \73 ] {c\6f lor:r\65 d; width:r\65 vert-layer; height:v\61 r(--Mix);padding-left:var(--saved)}
            .changed {--base:99px; c\6flor:bl\75 e !\69 mportant}
            .x\:y::be\66 ore {content:attr(data\2d name);color:inherit}
            .x\:y {animation:sp\69 n 1s linear}
            @keyframes s\70 in {fr\6f m {opacity:.2} to {opacity:1}}
        }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let c = d.by_id("1:item");
    assert_eq!(c.color, Color::from_hex(0xff0000));
    assert_eq!(c.width, Size::Length(Length::Px(23.0)));
    assert_eq!(c.height, Size::Length(Length::Px(37.0)));
    assert_eq!(c.padding[3], Length::Px(41.0));
    assert!(d.index.keyframes(&d.sheets, "spin").is_some());
    d.add_class("1:item", "changed");
    assert_eq!(d.by_id("1:item").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("1:item").padding[3], Length::Px(41.0));
    assert_same_as_unshared(&mut d);
}

#[test]
fn escaped_names_remain_case_sensitive_and_are_decoded_once() {
    let d = doc(
        r"<div id='a\b' class='a,b' data-x='a\b'></div>",
        r"
        #a\\b.a\,b[data-x='a\\b'] {--A:17px; --a:29px; --slash\\name:31px;
            width:var(--\41); height:var(--a); padding-left:var(--slash\\name)}
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let c = d.by_id(r"a\b");
    assert_eq!(c.width, Size::Length(Length::Px(17.0)));
    assert_eq!(c.height, Size::Length(Length::Px(29.0)));
    assert_eq!(c.padding[3], Length::Px(31.0));
}

#[test]
fn escaped_reserved_layer_names_are_rejected_after_decoding() {
    let d = doc(
        "<div id='c'></div>",
        r"@layer \69 nitial {#c {width:99px}} #c {height:20px}",
    );
    assert!(d.sheets[1].layers.is_empty());
    assert!(d.diags.iter().any(|d| d.code == "invalid-layer"));
    assert_eq!(d.by_id("c").width, Size::Auto);
    assert_eq!(d.by_id("c").height, Size::Length(Length::Px(20.0)));
}

#[test]
fn numeric_id_selectors_require_an_escape() {
    let d = doc("<div id='123'></div>", r"#123 {width:99px} #\31 23 {height:20px}");
    assert_eq!(d.by_id("123").width, Size::Auto);
    assert_eq!(d.by_id("123").height, Size::Length(Length::Px(20.0)));
    assert!(d.diags.iter().any(|d| d.code == "unsupported-selector"));
}

#[test]
fn named_values_and_strings_decode_consistently() {
    use crate::style::props::parse;
    use crate::style::token::tokenize;
    for (property, ordinary, escaped) in [
        (
            "font-family",
            "'My Font', Other Family",
            r"'My\20 Font', O\74 her F\61mily",
        ),
        (
            "animation",
            "Spin 2s linear infinite",
            r"S\70in 2\73  l\69 near i\6e finite",
        ),
        ("animation-name", "'Spin'", r"'Sp\69n'"),
        (
            "grid-template-columns",
            "[side] 2fr [end]",
            r"[s\69 de] 2\66 r [e\6e d]",
        ),
        ("grid-template-areas", "'main main'", r"'ma\69n ma\69n'"),
        ("grid-column", "span 2 side", r"sp\61n 2 s\69 de"),
        ("background-image", "url('a b.png')", r"u\72l(a\20 b.png)"),
        ("fill", "url(#paint)", r"url(#p\61int)"),
        (
            "clip-path",
            "path('M0 0L10 0L10 10Z')",
            r"p\61th('\4d 0 0L10 0L10 10Z')",
        ),
        ("color", "#ff0000", r"#\66 f0000"),
        ("width", "calc(2px + 3px)", r"c\61lc(2p\78  + 3p\78)"),
        ("nav-right", "#target root", r"#t\61rget r\6fot"),
    ] {
        let a = parse(property, &tokenize(ordinary)).unwrap();
        let b = parse(property, &tokenize(escaped)).unwrap_or_else(|e| panic!("{property}: {escaped}: {e:?}"));
        assert_eq!(a, b, "{property}: {escaped}");
    }
}

#[test]
fn calc_operator_whitespace_is_not_supplied_by_a_hex_escape_terminator() {
    for value in [
        r"calc(2p\78 + 3px)",
        "calc(2px+ 3px)",
        "calc(2px +3px)",
        "calc(2px/**/+/**/3px)",
    ] {
        assert!(props::parse("width", &tokenize(value)).is_err(), "{value}");
    }
    for value in [
        r"calc(2p\78  + 3px)",
        "calc(2px + 3px)",
        "calc(2px *3)",
        "calc(2px/**/ +/**/ 3px)",
    ] {
        assert!(props::parse("width", &tokenize(value)).is_ok(), "{value}");
    }
}
