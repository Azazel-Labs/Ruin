
use super::*;

#[test]
fn values_read_as_css() {
    assert_eq!(num(0.0627), "0.063");
    assert_eq!(num(12.0), "12");
    assert_eq!(num(-0.0001), "0");
    assert_eq!(keyword(&crate::style::computed::Display::InlineFlex), "inline-flex");
    assert_eq!(length(&Length::Px(0.0)), "0");
    assert_eq!(length(&Length::Em(1.5)), "1.5em");
    assert_eq!(size(&Size::FitContent), "fit-content");
    let px = |v| Length::Px(v);
    assert_eq!(sides(&[px(6.0), px(14.0), px(6.0), px(14.0)], length), "6px 14px");
    assert_eq!(sides(&[px(1.0), px(2.0), px(3.0), px(2.0)], length), "1px 2px 3px");
    assert_eq!(sides(&[px(1.0), px(2.0), px(3.0), px(4.0)], length), "1px 2px 3px 4px");
    assert_eq!(sides(&[px(2.0); 4], length), "2px");
    assert_eq!(
        color(&Color::rgba(59.0 / 255.0, 108.0 / 255.0, 246.0 / 255.0, 1.0)),
        "#3b6cf6"
    );
    assert_eq!(color(&Color::rgba(0.0, 0.0, 0.0, 0.5)), "rgb(0 0 0 / 0.5)");
    assert_eq!(
        transform(&[TransformFn::Rotate(15.0), TransformFn::Scale(0.7, 0.7)]),
        "rotate(15deg) scale(0.7)"
    );
    assert_eq!(families(&["Inter".into(), "Noto Sans".into()]), "Inter, \"Noto Sans\"");
}
