use super::*;
use crate::dom::Status;
use crate::style::props::{self, CssWide, Decl};
use crate::style::token::tokenize;

#[test]
fn all_expands_each_supported_longhand_once_and_rejects_ordinary_values() {
    let declarations = props::parse("all", &tokenize("initial")).unwrap();
    let names: Vec<_> = declarations.iter().map(Decl::longhand_name).collect();
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(names.len(), unique.len());
    assert!(!names.contains(&"direction"));
    assert!(!names.contains(&"all"));
    for property in props::PROPERTIES
        .iter()
        .filter(|p| p.status == Status::Supported && !matches!(p.name, "direction" | "unicode-bidi"))
    {
        for decl in props::parse(property.name, &tokenize("initial")).unwrap() {
            // A flow-relative longhand is reset through the physical sides it writes.
            let name = decl.longhand_name();
            let logical = matches!(decl, Decl::Logical(..))
                || [
                    "inline-",
                    "block-",
                    "border-start-",
                    "border-end-",
                    "corner-start-",
                    "corner-end-",
                ]
                .iter()
                .any(|part| name.contains(part))
                || name.ends_with("-inline")
                || name.ends_with("-block");
            assert!(
                logical || names.contains(&decl.longhand_name()),
                "{}",
                decl.longhand_name()
            );
        }
    }
    for value in ["none", "red", "auto", "initial inherit", "revert-layer initial"] {
        assert!(props::parse("all", &tokenize(value)).is_err(), "{value}");
    }
}

#[test]
fn all_resets_both_inherited_and_noninherited_values_but_preserves_exceptions() {
    let d = doc(
        "<div id='p'><div id='c'></div></div>",
        "#p {color:blue;--size:17px} #c {display:flex;width:30px;color:red;direction:rtl;--size:21px;all:initial;height:var(--size)}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let c = d.by_id("c");
    assert_eq!(c.display, Display::Inline);
    assert_eq!(c.width, Size::Auto);
    assert_eq!(c.color, Color::BLACK);
    assert_eq!(c.direction, crate::style::computed::TextDirection::Rtl);
    assert_eq!(c.height, Size::Length(Length::Px(21.0)));
    let d = doc(
        "<div id='p'><div id='c'></div></div>",
        "#p {color:blue;width:80px;padding:7px} #c {all:inherit}",
    );
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(80.0)));
    assert_eq!(d.by_id("c").padding, [Length::Px(7.0); 4]);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x0000ff));
}

#[test]
fn all_respects_origin_priority_and_later_longhands() {
    let d = doc(
        "<div id='p'><div id='c' style='width:90px'></div></div>",
        "#p {color:blue} #c {display:flex;color:red;width:30px;all:revert !important;--size:21px;width:var(--size) !important}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").display, Display::Block);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(21.0)));
    let expanded = props::parse("all", &tokenize("revert")).unwrap();
    assert!(expanded.iter().all(|d| matches!(d, Decl::Wide(_, CssWide::Revert))));
}

#[test]
fn variable_resets_and_invalid_substitution_reset_the_whole_shorthand() {
    let d = doc(
        "<div id='p'><div id='c'></div><div id='v'></div></div>",
        "#p {color:blue;--reset:unset} #c {color:red;width:30px;all:var(--reset)} #v {color:red;width:90px;all:var(--missing)}",
    );
    for id in ["c", "v"] {
        assert_eq!(d.by_id(id).color, Color::from_hex(0x0000ff));
        assert_eq!(d.by_id(id).width, Size::Auto);
        assert_eq!(d.by_id(id).display, Display::Inline);
    }
    assert!(d.diags.iter().any(|d| d.code == "undefined-variable"));
}
