use super::*;
use crate::style::token::tokenize;

fn parse_str(s: &str) -> Option<Value> {
    let toks = tokenize(s);
    let mut i = Input::new(&toks);
    let v = parse(&mut i)?;
    i.at_end().then_some(v)
}

fn len(s: &str) -> Length {
    match parse_str(s) {
        Some(Value::Length(l)) => l,
        v => panic!("{s}: {v:?}"),
    }
}

const CTX: LengthCtx = LengthCtx {
    font_size: 20.0,
    line_height: 30.0,
    root_font_size: 16.0,
    root_line_height: 24.0,
    viewport: (800.0, 600.0),
    container: (800.0, 600.0),
    units: crate::style::values::FontUnits::DEFAULT,
    root_units: crate::style::values::FontUnits::DEFAULT,
};

#[test]
fn single_units_fold() {
    assert_eq!(len("calc(2 * 1.5em)"), Length::Em(3.0));
    assert_eq!(len("calc(1in - 16px)"), Length::Px(80.0));
    assert_eq!(len("calc((100% - 10%) / 3)"), Length::Percent(30.0));
    assert_eq!(len("calc(10px - 10px)"), Length::ZERO);
    assert_eq!(len("max(1px, 2mm)"), Length::Px(2.0 * 96.0 / 25.4));
    assert_eq!(len("calc(100vw * 2 / 4)"), Length::Vw(50.0));
}

#[test]
fn numbers_fold() {
    assert_eq!(parse_str("calc(1 + 2 * 3)"), Some(Value::Number(7.0)));
    assert_eq!(parse_str("min(3, 1, 2)"), Some(Value::Number(1.0)));
    assert_eq!(parse_str("clamp(0, 5, 1)"), Some(Value::Number(1.0)));
}

#[test]
fn mixed_units_resolve() {
    let l = len("calc(50% + 1em - 4px)");
    assert!(matches!(l, Length::Calc(c) if c.has_percent() && c.is_linear()));
    assert_eq!(l.resolve(200.0, &CTX), 100.0 + 20.0 - 4.0);
    assert_eq!(l.to_px(&CTX), None);
    assert_eq!(len("calc(1em + 50% - 4px)"), l, "terms are kept in one order");
    let v = len("calc(100vh - 2rem)");
    assert_eq!(v.to_px(&CTX), Some(600.0 - 32.0));
    assert!(matches!(v, Length::Calc(c) if c.uses_viewport()));
    assert_eq!(len("calc(2lh + 1rlh)").to_px(&CTX), Some(84.0));
}

#[test]
fn min_max_clamp_resolve() {
    let l = len("min(100%, 30em)");
    assert_eq!(l.resolve(400.0, &CTX), 400.0);
    assert_eq!(l.resolve(1000.0, &CTX), 600.0);
    let c = len("clamp(1rem, 2.5vw, 2rem)");
    assert_eq!(c.to_px(&CTX), Some(20.0));
    assert_eq!(
        c.to_px(&LengthCtx {
            viewport: (100.0, 100.0),
            container: (100.0, 100.0),
            ..CTX
        }),
        Some(16.0)
    );
    assert_eq!(
        c.to_px(&LengthCtx {
            viewport: (4000.0, 100.0),
            container: (4000.0, 100.0),
            ..CTX
        }),
        Some(32.0)
    );
    assert_eq!(len("max(10px, calc(50% - 1em), 2vw)").resolve(100.0, &CTX), 30.0);
}

#[test]
fn wrong_types_and_syntax_fail() {
    for s in [
        "calc(1px * 2px)",
        "calc(1px / 2px)",
        "calc(1px + 2)",
        "calc(1px 2px)",
        "calc()",
        "min()",
        "clamp(1px, 2px)",
        "calc(1px + )",
        "min(1px, 2)",
        "calc(1foo)",
    ] {
        assert_eq!(parse_str(s), None, "{s}");
    }
    assert_eq!(parse_str("calc(1)"), Some(Value::Number(1.0)));
}

#[test]
fn deep_nesting_fails_without_overflowing() {
    let deep = format!("{}1px{}", "calc(".repeat(200), ")".repeat(200));
    assert_eq!(parse_str(&deep), None);
    let wide = format!(
        "calc({})",
        vec!["(1px + "; 40].concat() + "1px" + ")".repeat(40).as_str()
    );
    assert_eq!(parse_str(&wide), None);
}

#[test]
fn divide_by_zero_is_finite() {
    assert_eq!(len("calc(1px / 0)"), Length::Px(1e9));
    assert_eq!(len("calc(50% + 1px / 0)").resolve(100.0, &CTX), 1e9);
}

#[test]
fn at_least_zero_clamps() {
    let Length::Calc(c) = len("calc(50% - 20px)") else {
        panic!()
    };
    let l = c.at_least_zero().unwrap();
    assert_eq!(l.resolve(10.0, &CTX), 0.0);
    assert_eq!(l.resolve(100.0, &CTX), 30.0);
}

fn num(s: &str) -> f32 {
    match parse_str(s) {
        Some(Value::Number(v)) => v,
        v => panic!("{s}: {v:?}"),
    }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn trig_takes_angles_and_radians() {
    assert_eq!(len("calc(100px * sin(30deg))"), Length::Px(50.0));
    assert_eq!(len("calc(100px * cos(60deg))"), Length::Px(50.0));
    assert!(near(num("tan(45deg)"), 1.0));
    assert!(near(num("sin(calc(pi / 2))"), 1.0), "a number is radians");
    assert!(near(num("cos(0.5turn)"), -1.0));
    assert!(near(num("sin(100grad)"), 1.0));
    assert_eq!(num("tan(90deg)"), 1e9, "an asymptote is infinite, clamped");
    assert_eq!(parse_str("asin(1)"), Some(Value::Angle(90.0)));
    assert_eq!(parse_str("acos(-1)"), Some(Value::Angle(180.0)));
    assert_eq!(parse_str("atan(1)"), Some(Value::Angle(45.0)));
    assert_eq!(parse_str("atan2(1px, 1px)"), Some(Value::Angle(45.0)));
    assert_eq!(parse_str("atan2(-1, 0)"), Some(Value::Angle(-90.0)));
    assert_eq!(parse_str("calc(asin(0.5) * 2)"), Some(Value::Angle(60.0)));
    assert_eq!(parse_str("calc(90deg - 0.25turn)"), Some(Value::Angle(0.0)));
    for s in [
        "sin(1px)",
        "asin(1deg)",
        "atan2(1px, 1deg)",
        "sin(1s)",
        "calc(1deg + 1)",
        "calc(1deg * 1px)",
    ] {
        assert_eq!(parse_str(s), None, "{s}");
    }
}

#[test]
fn exponents_fold() {
    assert_eq!(num("pow(2, 10)"), 1024.0);
    assert_eq!(num("sqrt(16)"), 4.0);
    assert_eq!(num("hypot(3, 4)"), 5.0);
    assert_eq!(len("hypot(30px, 40px)"), Length::Px(50.0));
    assert!(near(num("log(e)"), 1.0));
    assert!(near(num("log(8, 2)"), 3.0));
    assert!(near(num("exp(1)"), std::f32::consts::E));
    assert_eq!(num("sqrt(-1)"), 0.0, "NaN at the top is 0");
    assert_eq!(len("calc(1px * sqrt(-1))"), Length::ZERO);
    for s in [
        "pow(2px, 2)",
        "sqrt(4px)",
        "log(1px)",
        "exp(1deg)",
        "hypot(1px, 1)",
        "hypot()",
    ] {
        assert_eq!(parse_str(s), None, "{s}");
    }
}

#[test]
fn signs_and_steps() {
    assert_eq!(len("abs(-20px)"), Length::Px(20.0));
    assert_eq!(num("sign(-3)"), -1.0);
    assert_eq!(num("sign(0)"), 0.0);
    assert_eq!(num("sign(-5px)"), -1.0, "the sign of a length is a number");
    assert_eq!(parse_str("abs(-30deg)"), Some(Value::Angle(30.0)));
    assert_eq!(len("mod(18px, 5px)"), Length::Px(3.0));
    assert_eq!(len("mod(-18px, 5px)"), Length::Px(2.0), "mod() has the divisor's sign");
    assert_eq!(len("rem(-18px, 5px)"), Length::Px(-3.0), "rem() has the value's");
    assert_eq!(num("mod(7, infinity)"), 7.0);
    assert_eq!(num("mod(-7, infinity)"), 0.0, "NaN");
    assert_eq!(parse_str("mod(400deg, 360deg)"), Some(Value::Angle(40.0)));
    assert_eq!(num("round(2.5)"), 3.0);
    assert_eq!(num("round(-2.5)"), -2.0, "a tie rounds up");
    assert_eq!(len("round(17px, 5px)"), Length::Px(15.0));
    assert_eq!(len("round(up, 11px, 5px)"), Length::Px(15.0));
    assert_eq!(len("round(down, 14px, 5px)"), Length::Px(10.0));
    assert_eq!(len("round(to-zero, -14px, 5px)"), Length::Px(-10.0));
    assert_eq!(len("round(nearest, 12px, -5px)"), Length::Px(10.0));
    assert_eq!(num("round(up, 1, infinity)"), 1e9);
    assert_eq!(num("round(down, 1, infinity)"), 0.0);
    assert_eq!(num("round(5, 0)"), 0.0, "NaN");
    for s in [
        "round(1px)",
        "round(sideways, 1, 2)",
        "round(up 1, 2)",
        "mod(1px, 1)",
        "rem(1)",
        "min(1px,)",
    ] {
        assert_eq!(parse_str(s), None, "{s}");
    }
}

#[test]
fn progress_is_clamped_unless_asked() {
    assert_eq!(num("progress(50px, 0px, 200px)"), 0.25);
    assert_eq!(num("progress(300px, 0px, 200px)"), 1.0);
    assert_eq!(num("progress(no-clamp 300px, 0px, 200px)"), 1.5);
    assert_eq!(num("progress(1, 1, 1)"), 0.0);
    assert_eq!(num("progress(no-clamp 2, 1, 1)"), 1e9);
    assert_eq!(parse_str("progress(1px, 0, 2px)"), None);
    // A percentage's progress is known at layout.
    let l = len("calc(100px * progress(100%, 0px, 400px))");
    assert!(matches!(l, Length::Calc(c) if c.has_percent() && !c.is_linear()));
    assert_eq!(l.resolve(100.0, &CTX), 25.0);
    assert_eq!(l.resolve(800.0, &CTX), 100.0);
}

#[test]
fn functions_of_relative_lengths_resolve_late() {
    let l = len("mod(100%, 30px)");
    assert_eq!(l.resolve(100.0, &CTX), 10.0);
    assert_eq!(l.resolve(65.0, &CTX), 5.0);
    let s = len("calc(10px * sign(1em - 30px))");
    assert_eq!(s.to_px(&CTX), Some(-10.0));
    assert_eq!(s.to_px(&LengthCtx { font_size: 40.0, ..CTX }), Some(10.0));
    assert_eq!(len("hypot(3em, 80px)").to_px(&CTX), Some(100.0));
    assert_eq!(len("abs(50% - 100px)").resolve(100.0, &CTX), 50.0);
    // A number, angle or time is worked out as it's parsed, so a relative length can't be in one.
    assert_eq!(parse_str("sign(1em)"), None);
    assert_eq!(parse_str("atan2(1em, 10px)"), None);
    assert_eq!(parse_str("calc(1deg * sign(1px))"), Some(Value::Angle(1.0)));
}

#[test]
fn numbers_alone_keep_a_length_linear() {
    let l = len("calc(50% * pow(2, 2) + 1em * sin(90deg))");
    assert!(matches!(l, Length::Calc(c) if c.is_linear()));
    assert_eq!(l.resolve(100.0, &CTX), 220.0);
    assert_eq!(len("calc(25% * pow(2, 2))"), Length::Percent(100.0));
}

#[test]
fn times_and_constants() {
    assert_eq!(parse_str("calc(1s + 500ms)"), Some(Value::Time(1.5)));
    assert_eq!(parse_str("calc(100ms * 3)"), Some(Value::Time(0.3)));
    assert_eq!(parse_str("max(1s, 2000ms)"), Some(Value::Time(2.0)));
    assert_eq!(parse_str("calc(1s + 1px)"), None);
    assert_eq!(num("calc(NaN)"), 0.0);
    assert_eq!(num("calc(InFiNiTy)"), 1e9);
    assert_eq!(num("calc(-infinity)"), -1e9);
    assert_eq!(num("min(1, nan)"), 0.0, "NaN wins min()");
    assert_eq!(num("calc(1 / infinity)"), 0.0);
    assert_eq!(
        len("calc(1px * exp(1000) / infinity)"),
        Length::ZERO,
        "infinity / infinity is NaN, so 0"
    );
}

#[test]
fn equal_programs_intern_once() {
    let a = len("calc(10px * sign(1em - 30px))");
    assert_eq!(len("calc(10px * sign(1em - 30px))"), a);
    assert_ne!(len("calc(2 * abs(1em - 30px))"), a);
    assert_eq!(
        parse_str("calc(10px * abs(1em - 30px))"),
        None,
        "a length times a length"
    );
    assert_ne!(len("round(up, 100%, 7px)"), len("round(down, 100%, 7px)"));
}
