
use super::*;

fn set(style: &str, property: &str, value: &str) -> String {
    with_declaration(style, property, Some(value))
        .unwrap_or_else(|e| panic!("{}", e.message))
        .unwrap_or_else(|| style.to_owned())
}

fn refused(property: &str, value: &str) -> String {
    with_declaration("color: red", property, Some(value))
        .expect_err("a declaration that isn't one")
        .message
}

/// What an attribute leaves open doesn't take in what's set after it.
#[test]
fn whats_left_open_is_closed() {
    for (open, whole) in [
        ("color: red; --x: (", "color: red; --x: ()"),
        ("--x: f([{", "--x: f([{}])"),
        ("--x: 'a", "--x: 'a'"),
        ("--x: '", "--x: ''"),
        ("--x: 'a\\'", "--x: 'a\\''"),
        ("--x: f(\"a", "--x: f(\"a\")"),
        ("--x: url(a", "--x: url(a)"),
    ] {
        let once = set(open, "width", "4px");
        assert_eq!(once, format!("{whole}; width: 4px"));
        assert_eq!(set(&once, "width", "4px"), once);
        assert_eq!(set(&once, "width", "5px"), format!("{whole}; width: 5px"));
    }
}

#[test]
fn the_others_stay_as_they_are() {
    assert_eq!(set("", "width", "40%"), "width: 40%");
    assert_eq!(set("color: red;", "width", "40%"), "color: red; width: 40%");
    assert_eq!(set("Width: 1px; color:red", "width", "2px"), "width: 2px; color:red");
    assert_eq!(set("width: 1px", "WIDTH", "2px !important"), "width: 2px !important");
    assert_eq!(set("--Hp: 1; --hp: 2", "--hp", "3"), "--Hp: 1; --hp: 3");
    let data = "background: url(data:image/png;base64,AA==); --s: 'a;b' /* c; */";
    assert_eq!(
        set(data, "top", "0"),
        "background: url(data:image/png;base64,AA==); --s: 'a;b'; top: 0"
    );
    // What Ruin doesn't know is the page's own business.
    assert_eq!(set("widht: 3px; oops", "width", "4px"), "widht: 3px; oops; width: 4px");
    assert_eq!(set("width: wide", "width", "4px"), "width: 4px");
}

#[test]
fn the_same_again_changes_nothing() {
    assert_eq!(
        with_declaration("width:2px; top: 1px", "width", Some(" 2px ")),
        Ok(None)
    );
    assert_eq!(with_declaration("top: 1px", "width", None), Ok(None));
    assert_eq!(with_declaration("", "width", Some("")), Ok(None));
    assert_ne!(
        with_declaration("width: 2px", "width", Some("2px !important")),
        Ok(None)
    );
}

#[test]
fn taking_one_away_leaves_the_others() {
    let without = |style: &str, property: &str| with_declaration(style, property, None).unwrap();
    assert_eq!(
        without("width: 1px; color: red", "width").as_deref(),
        Some("color: red")
    );
    assert_eq!(without("width: 1px", "width").as_deref(), Some(""));
    // A shorthand's parts go with it; it stays when only a part of it is asked for.
    assert_eq!(
        without("margin-left: 1px; top: 0; margin: 2px", "margin").as_deref(),
        Some("top: 0")
    );
    assert_eq!(without("margin: 2px", "margin-left"), None);
}

#[test]
fn what_is_set_wins_over_what_was() {
    // In place, unless a later one would win.
    assert_eq!(
        set("margin-left: 1px; margin: 2px; top: 0", "margin-left", "3px"),
        "margin: 2px; top: 0; margin-left: 3px"
    );
    assert_eq!(
        set("margin: 2px; margin-left: 1px; top: 0", "margin", "3px"),
        "margin: 3px; top: 0"
    );
    assert_eq!(
        set("margin: 2px; margin-left: 1px", "margin", "var(--m)"),
        "margin: var(--m)"
    );
    assert_eq!(
        set("left: 1px; inset-inline-start: 2px", "left", "3px"),
        "inset-inline-start: 2px; left: 3px"
    );
    assert_eq!(
        set(
            "background-position: 0 0; background-position-x: 1px",
            "background-position",
            "2px 2px"
        ),
        "background-position-x: 1px; background-position: 2px 2px"
    );
    assert_eq!(
        set("border: 1px solid; color: red", "border-color", "blue"),
        "border: 1px solid; color: red; border-color: blue"
    );
    assert_eq!(
        set("color: red; --a: 1; width: 1px", "all", "initial"),
        "--a: 1; all: initial"
    );
}

#[test]
fn only_one_declaration_is_taken() {
    assert_eq!(set("", "width", "4px;"), "width: 4px");
    assert_eq!(set("", "width", "4px /* of; it */"), "width: 4px");
    assert!(refused("width", "4px; color: blue").contains("more than one"));
    assert!(refused("width", "4px; nonsense").contains("more than one"));
    assert!(refused("width", "4px; }").contains("more than one"));
    assert!(refused("--a: 1; width", "4px").contains("more than one"));
    assert!(refused("--a", "calc(1px").contains("isn't closed"));
    assert!(refused("--a", "\"open").contains("isn't closed"));
    assert!(refused("--a", "1 /* open").contains("isn't closed"));
    assert!(refused("widht", "4px").contains("widht"));
    assert!(refused("width", "wide").contains("wide"));
    assert!(refused("", "4px").contains("property"));
}
