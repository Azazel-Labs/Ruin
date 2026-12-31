
use super::*;
use crate::style::sheet::{parse_inline, with_declaration};

fn value(property: &str, around: &[&str]) -> Option<NumberValue> {
    NumberValue::new(property, around.iter().map(|s| (*s).to_owned()).collect())
}

/// Sets `value` as text, then as each of `numbers`, and compares with the text read afresh each time.
fn as_read(style: &str, property: &str, around: &[&str], numbers: &[&[f32]]) {
    let value = value(property, around).unwrap_or_else(|| panic!("{property}: {around:?}"));
    let mut text = String::new();
    value.write(numbers[0], &mut text);
    let style = with_declaration(style, property, Some(&text))
        .unwrap()
        .unwrap_or(style.to_owned());
    let Some(mut read) = ReadStyle::read(&style, SourceId(0), 7, &value, ReadStyle::default()) else {
        panic!("{style}: {:?}", with_declaration("", property, Some(&text)));
    };
    for n in numbers {
        text.clear();
        value.write(n, &mut text);
        let slow = with_declaration(read.text(), property, Some(&text));
        let before = read.text().to_owned();
        let set = read.set(&value, n, &mut Vec::new());
        match slow {
            Err(_) => assert_eq!((set, read.text()), (None, before.as_str()), "{property}: {text}"),
            Ok(new) => {
                assert_eq!(set, Some(new.is_some()), "{property}: {text}");
                assert_eq!(read.text(), new.unwrap_or(before), "{property}: {text}");
            }
        }
        let fresh = parse_inline(read.text(), SourceId(0), 7, &mut Vec::new());
        assert_eq!(read.declarations, fresh, "{property}: {text}");
    }
}

const NUMBERS: &[&[f32]] = &[
    &[1.0],
    &[0.0],
    &[40.0],
    &[-3.0],
    &[0.1],
    &[33.333_332],
    &[-0.0],
    &[700.0],
    &[1e9],
];

#[test]
fn a_number_means_what_its_text_would() {
    let units = ["", "%", "px", "em", "rem", "vw", "cqw", "deg", "turn", "s", "ms", "fr"];
    let mut taken = 0;
    for p in props::PROPERTIES {
        for unit in units {
            if value(p.name, &["", unit]).is_none() || with_declaration("", p.name, Some(&format!("1{unit}"))).is_err()
            {
                continue;
            }
            taken += 1;
            as_read("top: 1px; --a: b; color: red", p.name, &["", unit], NUMBERS);
        }
    }
    assert!(taken > 300, "{taken} properties and units were tried");
}

#[test]
fn several_numbers_go_in_their_places() {
    let two: &[&[f32]] = &[&[1.0, 2.0], &[-1.5, 40.0], &[0.0, 0.0]];
    as_read("", "translate", &["", "px ", "%"], two);
    as_read("width: 2px", "transform", &["translate(", "px, ", "px) scaleX(2)"], two);
    as_read("", "width", &["calc(", "% - ", "px)"], two);
    as_read("", "background", &["linear-gradient(#f00 ", "%, blue ", "%)"], two);
    as_read("margin: 1px 2px; width: 1px", "margin", &["", "px ", "px 3px"], two);
}

#[test]
fn what_numbers_dont_settle_stays_text() {
    assert!(value("--full", &["", "%"]).is_none(), "a custom property is its text");
    assert!(value("width", &["calc(var(--w) * ", ")"]).is_none(), "a variable");
    assert!(value("grid-area", &["cell-", ""]).is_none(), "a part of a name");
    assert!(value("width", &["", "0px"]).is_none(), "a part of a number");
    assert!(value("width", &["", "px !important"]).is_none());
    assert!(value("width", &["", "px; color: red"]).is_none());
    assert!(value("content", &["'", "'"]).is_none(), "in a string");
}

#[test]
fn a_property_is_settled_by_setting_it_as_text() {
    let (margin, left) = (
        value("margin", &["", "px"]).unwrap(),
        value("margin-left", &["", "px"]).unwrap(),
    );
    let read = |text: &str, value, before| ReadStyle::read(text, SourceId(0), 0, value, before).unwrap();
    let set = |style: &mut ReadStyle, value| style.set(value, &[3.0], &mut Vec::new());
    let mut style = read("margin: 1px; margin-left: 2px", &left, ReadStyle::default());
    assert_eq!(set(&mut style, &left), Some(true));
    assert_eq!(set(&mut style, &margin), None, "`margin-left` after it would stay");
    let mut style = read("margin: 1px", &margin, style);
    assert_eq!(set(&mut style, &left), None, "it went with `margin`");
    assert_eq!(set(&mut style, &margin), Some(true));
}
