
use super::*;

fn ctx() -> LengthCtx {
    LengthCtx {
        font_size: 10.0,
        line_height: 12.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    }
}

/// Lengths and percentages mix part by part, as a `calc()` of both; relative units are pixels by then.
#[test]
fn lengths_mix_as_linear_calcs() {
    let px = LayoutValue::of_length(Length::Em(2.0), &ctx());
    let pct = LayoutValue::of_length(Length::Percent(50.0), &ctx());
    assert_eq!(
        px,
        LayoutValue::Length {
            px: 20.0,
            fraction: 0.0
        }
    );
    let mid = px.mix(&pct, 0.5);
    assert_eq!(
        mid,
        LayoutValue::Length {
            px: 10.0,
            fraction: 0.25
        }
    );
    assert_eq!(mid.resolve(200.0, &ctx()), Some(60.0));
    assert!(px.interpolates(&pct));
}

/// `auto` and a length don't interpolate: the value switches halfway.
#[test]
fn auto_switches_halfway() {
    let auto = LayoutValue::of_size(Size::Auto, &ctx());
    let px = LayoutValue::of_size(Size::Length(Length::Px(40.0)), &ctx());
    assert!(!auto.interpolates(&px));
    assert_eq!(auto.mix(&px, 0.49), auto);
    assert_eq!(auto.mix(&px, 0.5), px);
    assert_eq!(auto.resolve(100.0, &ctx()), None);
}

#[test]
fn overshoot_stays_non_negative() {
    let a = LayoutValue::Length {
        px: 10.0,
        fraction: 0.0,
    };
    let b = LayoutValue::Length { px: 0.0, fraction: 0.0 };
    assert_eq!(a.mix(&b, 1.5).at_least_zero(), b);
    assert_eq!(
        LayoutValue::Number(1.0).mix(&LayoutValue::Number(3.0), 0.25),
        LayoutValue::Number(1.5)
    );
}
