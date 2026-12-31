//! Tab stops once in a group of radio buttons, where Chrome does: each case's stops are what it focuses between the
//! buttons A and Z, forward from A and back from Z.

use super::*;

const U: User = User::FIRST;

fn page(body: &str) -> Document {
    // `(a g checked)` is a radio button with id `a`, name `g` (`-` for none) and those attributes.
    let mut html = String::from("<html><body><button id=\"A\">A</button>");
    for part in body.split_inclusive(')') {
        let (before, radio) = part.split_once('(').unwrap_or((part, ""));
        html += before;
        if let Some(radio) = radio.strip_suffix(')') {
            let mut words = radio.splitn(3, ' ');
            let (id, name) = (words.next().unwrap(), words.next().unwrap());
            let name = if name == "-" {
                String::new()
            } else {
                format!("name=\"{name}\"")
            };
            html += &format!(
                "<input type=\"radio\" id=\"{id}\" {name} {}>",
                words.next().unwrap_or("")
            );
        }
    }
    html += "<button id=\"Z\">Z</button></body></html>";
    let mut doc = Document::from_html("radio.html", &html);
    assert!(doc.diagnostics().is_empty(), "{html}: {:?}", doc.diagnostics());
    doc.update(viewport());
    doc
}

/// The ids Tab (`back`, with Shift) stops at from `from` until the other of A and Z.
fn stops(doc: &mut Document, from: &str, back: bool) -> String {
    let start = doc.element_by_id(from);
    doc.focus(U, start, FocusFrom::Script);
    let mut out = Vec::new();
    for _ in 0..9 {
        let KeyOutcome::Focused(n) = doc.key_down(U, Key::Tab, Modifiers::NONE.with_shift(back)) else {
            panic!("Tab moved nothing");
        };
        let id = doc.attr(n, "id").unwrap().to_string();
        if id == "A" || id == "Z" {
            break;
        }
        out.push(id);
    }
    out.join(" ")
}

#[test]
fn tab_stops_once_in_a_group_of_radio_buttons_where_chrome_does() {
    for (body, forward, back) in [
        ("(a g)(b g checked)(c g)", "b", "b"),
        ("(a g)(b g)(c g)", "a", "c"),
        ("(a -)(b -)", "a b", "b a"),
        ("(a g checked)(d h)(b g)(e h checked)", "a e", "e a"),
        ("(a g)(d h)(b g)(e h)", "a d", "e b"),
        ("(a g)<button id=\"m\">m</button>(b g)", "a m", "b m"),
        ("(a g)(b g checked disabled)(c g)", "a", "c"),
        ("(a g)(b g checked style=\"display: none\")(c g)", "a", "c"),
        ("(a g)(b g checked tabindex=\"-1\")(c g)", "a", "c"),
        (
            "<form>(a g checked)(b g)</form><form>(c g)(d g checked)</form>",
            "a d",
            "d a",
        ),
        ("(a g disabled)(b g)(c g)", "b", "c"),
    ] {
        let mut doc = page(body);
        assert_eq!(stops(&mut doc, "A", false), forward, "{body}");
        assert_eq!(stops(&mut doc, "Z", true), back, "{body}, back");
    }
}

#[test]
fn tab_from_an_unchecked_radio_button_goes_to_the_checked_one_on_its_way() {
    let mut doc = page("(a g)(b g checked)(c g)");
    assert_eq!(stops(&mut doc, "a", false), "b");
    assert_eq!(stops(&mut doc, "c", true), "b");
    assert_eq!(stops(&mut doc, "c", false), "");
}

#[test]
fn the_arrow_keys_move_the_stop() {
    let mut doc = page("(a g)(b g checked)(c g)");
    let c = doc.element_by_id("c").unwrap();
    let b = doc.element_by_id("b");
    doc.focus(U, b, FocusFrom::Script);
    assert_eq!(doc.key_down(U, Key::Down, Modifiers::NONE), KeyOutcome::Edited(c));
    assert_eq!(stops(&mut doc, "A", false), "c");
    assert_eq!(stops(&mut doc, "Z", true), "c");
}
