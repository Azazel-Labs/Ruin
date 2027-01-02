//! What's said of a list whose items moved without a `key`, and of which nothing is.

use crate::{Player, app, assert_said};

/// A list of `names`, which three buttons change.
fn list(row: &str) -> Player {
    let p = Player::new(app(&format!(
        r#"
pub fn App() {{
    let names = use_state(["A", "B", "C"]);
    <>
        <button onclick={{|| names.value = ["A", "C"]}}>Take out</button>
        <button onclick={{|| names.value = ["A", "B", "C", "D"]}}>Add</button>
        <button onclick={{|| names.value = ["C", "B", "A"]}}>Turn</button>
        <button onclick={{|| names.value = ["A", "X", "C"]}}>Change</button>
        {{for name in names.value {{ {row} }}}}
    </>
}}
fn Row({{ name }}) {{ let n = use_state(0); <p>{{name}}{{n.value}}</p> }}
fn Plain({{ name }}) {{ <p>{{name}}</p> }}
"#
    )));
    assert_eq!(p.ui.problems(), "");
    p
}

fn said(row: &str, button: &str) -> String {
    list(row).click_wrong(button)
}

#[test]
fn a_list_that_loses_something_is_told_of_once() {
    for button in ["Take out", "Turn"] {
        let said = said("<Row name={name}/>", button);
        assert_said(&said, "ui/main.rnx:9:36: warning[missing-key]", "give `<Row>` a `key`");
        assert_eq!(said.matches("warning[").count(), 1, "{said}");
        assert!(!self::said("<li><input aria-label={name}/></li>", button).is_empty());
    }
}

#[test]
fn it_stays_until_the_file_is_saved() {
    let mut p = list("<Row name={name}/>");
    p.click_wrong("Turn");
    assert!(p.click_wrong("Add").contains("missing-key"));
}

#[test]
fn nothing_is_said_of_one_that_loses_nothing() {
    for row in [
        "<Row key={name} name={name}/>",
        "<Plain name={name}/>",
        "<li>{name}</li>",
        "name",
    ] {
        for button in ["Take out", "Add", "Turn", "Change"] {
            assert_eq!(said(row, button), "", "{row} {button}");
        }
    }
    // Its items are where they were.
    assert_eq!(said("<Row name={name}/>", "Add"), "");
    assert_eq!(said("<Row name={name}/>", "Change"), "");
}
