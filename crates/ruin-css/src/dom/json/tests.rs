
#[test]
fn escapes() {
    assert_eq!(super::string("a\"b\\c\nd\u{1}"), r#""a\"b\\c\nd\u0001""#);
    assert_eq!(super::number(2.0), "2");
    assert_eq!(super::number(2.12345), "2.123");
    assert_eq!(super::number(f32::NAN), "null");
}

#[test]
fn reads_what_it_writes() {
    use super::{Value, parse};
    let v = parse(r#" {"a": [1, -2.5e2, true, null], "b": {"c": "x\"é😀"}, "a": 0} "#).unwrap();
    assert_eq!(v.at("a").items()[1], Value::Number(-250.0));
    assert_eq!(v.at("a").items()[2].as_bool(), Some(true));
    assert!(v.at("a").items()[3].is_null());
    assert_eq!(v.at("b").at("c").as_str(), Some("x\"\u{e9}\u{1f600}"));
    assert!(v.at("missing").at("deeper").is_null());
    let s = super::string("tab\there");
    assert_eq!(parse(&s).unwrap().as_str(), Some("tab\there"));
    for bad in ["", "[1,]", "{\"a\" 1}", "01x", "\"open", "[1] 2", "tru", "1.", "-"] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    assert!(parse(&"[".repeat(1000)).is_err());
}
