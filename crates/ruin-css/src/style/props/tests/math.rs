//! Math functions in the values of properties.
use super::*;

fn one(name: &str, value: &str) -> Decl {
    let mut decls = parse_str(name, value).unwrap_or_else(|e| panic!("{name}: {value}: {e:?}"));
    assert_eq!(decls.len(), 1);
    decls.remove(0)
}

#[test]
fn numbers_angles_and_times_take_math() {
    assert_eq!(one("opacity", "calc(2 * sin(15deg) * cos(15deg))"), Decl::Opacity(0.5));
    assert_eq!(one("opacity", "calc(50% + 10%)"), Decl::Opacity(0.6));
    assert_eq!(one("z-index", "round(2.5)"), Decl::ZIndex(Some(3)));
    assert_eq!(one("z-index", "calc(mod(-7, 5) * pow(2, 2))"), Decl::ZIndex(Some(12)));
    let Decl::Rotate(r) = one("rotate", "atan2(1, 1)") else {
        panic!()
    };
    assert!(matches!(r[..], [TransformFn::Rotate(d)] if (d - 45.0).abs() < 1e-4));
    let Decl::Rotate(r) = one("rotate", "calc(asin(1) + 0.5turn)") else {
        panic!()
    };
    assert!(matches!(r[..], [TransformFn::Rotate(d)] if (d - 270.0).abs() < 1e-3));
    assert_eq!(
        one("transition-duration", "calc(1s / 4), max(100ms, 0.2s)"),
        Decl::TransitionDuration(Arc::from([0.25, 0.2]))
    );
}

#[test]
fn durations_from_math_clamp_at_zero() {
    // A negative literal is invalid; a negative result of math is clamped, as CSS does with ranges.
    assert!(parse_str("transition-duration", "-1s").is_err());
    assert_eq!(
        one("transition-duration", "calc(1s - 2s)"),
        Decl::TransitionDuration(Arc::from([0.0]))
    );
}

#[test]
fn types_must_fit_where_they_go() {
    for (name, value) in [
        ("width", "calc(1px * sin(30px))"),
        ("width", "sqrt(4px)"),
        ("width", "pow(2px, 2)"),
        ("width", "calc(10deg * 1px)"),
        ("width", "hypot(3px, 4deg)"),
        ("width", "mod(10px, 3)"),
        ("opacity", "atan(1)"),
        ("opacity", "calc(1s)"),
        ("rotate", "calc(1deg + 1)"),
        ("transition-duration", "calc(1s + 1px)"),
        ("width", "round(up, 10px)"),
        ("width", "progress(1px, 2px)"),
        ("width", "abs(1px,)"),
    ] {
        assert!(parse_str(name, value).is_err(), "{name}: {value}");
    }
}
