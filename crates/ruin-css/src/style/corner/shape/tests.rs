
use super::*;
use crate::style::token::tokenize;

fn parse(s: &str) -> Option<CornerShape> {
    let toks = tokenize(s);
    let mut i = Input::new(&toks);
    CornerShape::parse(&mut i).filter(|_| i.at_end())
}

#[test]
fn shapes_parse() {
    for (s, k) in [
        ("round", 1.0),
        ("Squircle", 2.0),
        ("square", f32::INFINITY),
        ("bevel", 0.0),
        ("scoop", -1.0),
        ("notch", f32::NEG_INFINITY),
        ("superellipse(1.5)", 1.5),
        ("superellipse(-0.25)", -0.25),
        ("superellipse(calc(1 + 2))", 3.0),
        ("SUPERELLIPSE(Infinity)", f32::INFINITY),
        ("superellipse(\\69 nfinity)", f32::INFINITY),
        ("superellipse(-infinity)", f32::NEG_INFINITY),
    ] {
        assert_eq!(parse(s), Some(CornerShape(k)), "{s}");
    }
    for s in [
        "",
        "none",
        "superellipse()",
        "superellipse(1px)",
        "superellipse(1 2)",
        "superellipse(20%)",
        "superellipse(round)",
    ] {
        assert_eq!(parse(s), None, "{s}");
    }
}

#[test]
fn halves_go_there_and_back() {
    for k in [
        f32::NEG_INFINITY,
        -3.0,
        -1.0,
        -0.25,
        0.0,
        0.5,
        1.0,
        2.0,
        4.0,
        f32::INFINITY,
    ] {
        let back = CornerShape::of_half(CornerShape(k).half()).0;
        assert!(back == k || (back - k).abs() < 1e-3, "{k}: {back}");
    }
    assert_eq!(CornerShape::NOTCH.half(), 0.0);
    assert_eq!(CornerShape::BEVEL.half(), 0.5);
    assert_eq!(CornerShape::SQUARE.half(), 1.0);
    assert!((CornerShape::ROUND.half() - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
}
