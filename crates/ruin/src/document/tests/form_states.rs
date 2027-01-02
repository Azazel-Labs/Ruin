//! The pseudo-classes of form controls' states, links, `:empty`, `:target` and `:dir()`: each change of what
//! they read restyles what it should, as a fresh frame has it.

use super::*;
use crate::document::focus::{FocusFrom, User};

const U: User = User::FIRST;

fn width(d: &Document, n: NodeId) -> f32 {
    d.element_rect(n).unwrap().w
}

fn id(d: &Document, n: &str) -> NodeId {
    d.element_by_id(n).unwrap()
}

fn has(d: &Document, n: NodeId, s: ElementState) -> bool {
    d.tree.node(n).state.contains(s)
}

const FIELDS: &str = r#"<style>
    body { margin: 0 }
    input, select { display: block; width: 100px; height: 10px; padding: 0; border: 0 }
    input:invalid, select:invalid { width: 60px }
    input:user-invalid { width: 40px }
    input:user-valid { width: 140px }
    input:out-of-range { height: 20px }
    input:in-range { height: 30px }
    form { display: block; padding-left: 0 }
    form:invalid { padding-left: 10px }
    form:valid button { width: 90px }
    button { display: block; width: 50px; height: 10px }
    :invalid + .after { width: 33px }
    .after { display: block; width: 66px; height: 5px }
</style>
<form id="f">
    <input id="email" type="email" required><span class="after" id="after"></span>
    <input id="num" type="number" min="1" max="10" step="2">
    <input id="short" minlength="3">
    <select id="sel" required><option value="">Pick</option><option id="o2">Two</option></select>
    <button id="go">Go</button>
</form>"#;

#[test]
fn typing_moves_fields_between_valid_and_invalid_as_a_fresh_frame_does() {
    let mut d = Document::from_html("fields.html", FIELDS);
    d.update(viewport());
    let [email, after, num, short, sel, form, go] =
        ["email", "after", "num", "short", "sel", "f", "go"].map(|n| id(&d, n));
    // Empty and required; a placeholder chosen in a required select.
    assert_eq!(width(&d, email), 60.0);
    assert_eq!(width(&d, after), 33.0);
    assert_eq!(width(&d, sel), 60.0);
    assert_eq!(d.element_rect(form).unwrap().x, 0.0);
    assert_eq!(width(&d, go), 50.0);
    assert_eq!(d.element_rect(email).unwrap().x, 10.0);

    step(&mut d, |d| {
        d.focus(U, Some(email), FocusFrom::Keyboard);
    });
    step(&mut d, |d| {
        d.insert_text(U, "me");
    });
    assert_eq!(width(&d, email), 60.0, "not an address yet");
    step(&mut d, |d| {
        d.insert_text(U, "@example.com");
    });
    assert_eq!(
        width(&d, email),
        100.0,
        "valid, and :user-valid waits for the focus to leave"
    );
    assert_eq!(width(&d, after), 66.0);
    step(&mut d, |d| {
        d.focus(U, Some(num), FocusFrom::Keyboard);
    });
    assert_eq!(width(&d, email), 140.0, ":user-valid once left");
    step(&mut d, |d| {
        d.set_value(email, "nope");
    });
    assert_eq!(
        width(&d, email),
        40.0,
        ":user-invalid stays shown after a script's change"
    );

    // Numbers: in range, out of it, off its step, not a number.
    assert_eq!(d.element_rect(num).unwrap().h, 30.0, "empty is in range");
    step(&mut d, |d| {
        d.insert_text(U, "20");
    });
    assert_eq!(d.element_rect(num).unwrap().h, 20.0);
    assert_eq!(width(&d, num), 60.0);
    step(&mut d, |d| {
        d.set_value(num, "3");
    });
    assert_eq!((width(&d, num), d.element_rect(num).unwrap().h), (100.0, 30.0));
    step(&mut d, |d| {
        d.set_value(num, "4");
    });
    assert_eq!(
        (width(&d, num), d.element_rect(num).unwrap().h),
        (60.0, 30.0),
        "off the step from 1"
    );
    step(&mut d, |d| {
        d.set_attr(num, "step", Some("any"));
    });
    assert_eq!(width(&d, num), 100.0);
    step(&mut d, |d| {
        d.set_value(num, "four");
    });
    assert_eq!(width(&d, num), 60.0);
    step(&mut d, |d| {
        d.set_attr(num, "max", Some("x"));
        d.set_attr(num, "min", None);
    });
    assert_eq!(
        d.element_rect(num).unwrap().h,
        10.0,
        "no limits: neither in range nor out of it"
    );

    // `minlength` holds only for what a user typed.
    step(&mut d, |d| {
        d.set_value(short, "ab");
    });
    assert_eq!(width(&d, short), 100.0);
    step(&mut d, |d| {
        d.focus(U, Some(short), FocusFrom::Keyboard);
    });
    step(&mut d, |d| {
        d.insert_text(U, "c");
    });
    assert_eq!(width(&d, short), 100.0);
    step(&mut d, |d| {
        let end = d.value(short).unwrap().len();
        d.select(U, end - 1, end);
        d.insert_text(U, "");
    });
    assert_eq!(d.value(short), Some("ab"));
    assert_eq!(width(&d, short), 60.0);

    // What a console's keyboard hands over is what the user typed.
    step(&mut d, |d| {
        d.set_value(short, "xy");
    });
    assert_eq!(width(&d, short), 100.0);
    step(&mut d, |d| {
        d.commit_text(U, "ab", Submit::No);
    });
    assert_eq!(width(&d, short), 60.0);

    // Choosing a real option; then making controls valid so the form is.
    step(&mut d, |d| {
        d.set_value(sel, "Two");
    });
    assert_eq!(width(&d, sel), 100.0);
    step(&mut d, |d| {
        d.set_value(email, "a@b");
        d.set_value(num, "1");
        d.set_attr(short, "minlength", None);
    });
    assert!(!has(&d, form, ElementState::INVALID));
    assert_eq!(width(&d, go), 90.0, "form:valid");
    step(&mut d, |d| {
        d.set_attr(email, "disabled", Some(""));
        d.set_value(email, "x");
    });
    assert_eq!(width(&d, go), 90.0, "a disabled control isn't validated");
    step(&mut d, |d| {
        d.set_attr(email, "disabled", None);
    });
    assert_eq!(width(&d, go), 50.0);
    step(&mut d, |d| {
        d.remove(email).unwrap();
    });
    assert_eq!(width(&d, go), 90.0, "the invalid control is gone");
}

/// The app is told what `:valid` and `:invalid` show, for every kind of control, before the first update too.
#[test]
fn is_valid_says_what_the_selectors_match() {
    let mut d = Document::from_html(
        "valid.html",
        r#"<style>:valid { width: 111px } :invalid { width: 222px }
        input, button, select, textarea, form, fieldset, p { display: block; width: 50px; padding: 0; border: 0 }</style>
        <form id="outer">
            <input id="mail" type="email" required value="nope"><input id="off" required disabled>
            <input id="fixed" required readonly><input id="reset" type="reset"><button id="plain" type="button">x</button>
            <button id="go">Go</button><textarea id="area" required>text</textarea><input id="range" type="range">
            <select id="sel" required><option value="">Pick</option><option>Two</option></select>
            <input id="c" type="checkbox" required><input id="r" type="radio" name="g" required checked>
            <form><input required></form>
        </form>
        <form id="none"></form><p id="p">Hello</p>"#,
    );
    let ids = [
        "outer", "mail", "off", "fixed", "reset", "plain", "go", "area", "range", "sel", "c", "r", "none", "p",
    ];
    let valid = |d: &Document| ids.map(|n| d.is_valid(id(d, n)));
    let agrees = |d: &mut Document| {
        d.update(viewport());
        for n in ids {
            let node = id(d, n);
            // One that's never validated matches neither, and is valid.
            let shown = match width(d, node) {
                111.0 => [Some(true)].as_slice(),
                222.0 => &[Some(false)],
                _ => &[Some(true), None],
            };
            assert!(shown.contains(&d.is_valid(node)), "{n}: {:?}", d.is_valid(node));
        }
    };
    let at_first = valid(&d);
    let (yes, no) = (Some(true), Some(false));
    assert_eq!(
        at_first,
        [no, no, yes, yes, yes, yes, yes, yes, yes, no, no, yes, yes, None]
    );
    agrees(&mut d);
    assert_eq!(valid(&d), at_first);
    // At once, before the next update.
    let [mail, sel, c, outer] = ["mail", "sel", "c", "outer"].map(|n| id(&d, n));
    d.set_value(mail, "ada@example.com");
    d.set_value(sel, "Two");
    assert_eq!(d.is_valid(outer), no);
    d.set_checked(c, true);
    assert_eq!(d.is_valid(outer), yes, "the form in it is its own");
    agrees(&mut d);
    d.remove(mail).unwrap();
    assert_eq!(d.is_valid(mail), None, "it's gone");
}

const CHECKS: &str = r#"<style>
    body { margin: 0 }
    input { display: block; width: 20px; height: 20px; margin: 0 }
    input:indeterminate { width: 30px }
    input:invalid { height: 25px }
    input:default { margin-left: 5px }
    input:user-invalid { width: 44px }
    input:required { margin-top: 1px }
</style>
<input id="c" type="checkbox" checked>
<input id="r1" type="radio" name="g" required><input id="r2" type="radio" name="g">
<input id="lone" type="radio" name="h" checked>"#;

#[test]
fn checks_radio_groups_and_indeterminate_restyle_as_a_fresh_frame_does() {
    let mut d = Document::from_html("checks.html", CHECKS);
    d.update(viewport());
    let [c, r1, r2, lone] = ["c", "r1", "r2", "lone"].map(|n| id(&d, n));
    assert_eq!(d.element_rect(c).unwrap().x, 5.0, "checked in markup: :default");
    assert_eq!((width(&d, r1), width(&d, r2), width(&d, lone)), (30.0, 30.0, 20.0));
    assert_eq!(
        (d.element_rect(r1).unwrap().h, d.element_rect(r2).unwrap().h),
        (25.0, 25.0)
    );
    step(&mut d, |d| {
        assert!(d.set_checked(r2, true).changed());
    });
    assert_eq!((width(&d, r1), d.element_rect(r1).unwrap().h), (20.0, 20.0));
    step(&mut d, |d| {
        assert!(d.set_indeterminate(c, true).changed());
    });
    assert_eq!(width(&d, c), 30.0);
    assert_eq!(d.indeterminate(c), Some(true));
    step(&mut d, |d| {
        d.set_attr(c, "required", Some(""));
        d.set_checked(c, false);
    });
    assert_eq!(d.element_rect(c).unwrap().h, 25.0);
    // A user's toggle ends indeterminate, and shows validity from then on.
    step(&mut d, |d| {
        d.activate(U, c);
    });
    assert_eq!(d.indeterminate(c), Some(false));
    assert_eq!(d.checked(c), Some(true));
    step(&mut d, |d| {
        d.activate(U, c);
    });
    assert_eq!(width(&d, c), 44.0);
    step(&mut d, |d| {
        d.set_attr(c, "checked", None);
    });
    assert_eq!(d.element_rect(c).unwrap().x, 0.0, "no longer checked in markup");
    // Removing the checked radio leaves its group with none.
    step(&mut d, |d| {
        d.remove(r2).unwrap();
    });
    assert_eq!((width(&d, r1), d.element_rect(r1).unwrap().h), (30.0, 25.0));
    step(&mut d, |d| {
        d.set_attr(lone, "name", Some("g"));
    });
    assert_eq!(
        (width(&d, r1), d.element_rect(r1).unwrap().h),
        (20.0, 20.0),
        "joined by a checked one"
    );
}

const STRUCTURE: &str = r#"<style>
    body { margin: 0 }
    div, a, button, span { display: block; width: 10px; height: 10px; padding: 0; border: 0 }
    div:empty { width: 20px }
    :empty + .next { width: 25px }
    :target { height: 30px }
    :any-link { width: 40px }
    :visited { width: 1000px }
    button:default { width: 50px }
    :dir(rtl) > span { width: 60px }
    textarea:empty { width: 70px }
    textarea { display: block; width: 80px; height: 10px; padding: 0; border: 0 }
</style>
<div id="box"></div><span class="next" id="next"></span>
<div id="text">x</div>
<a id="link">link</a>
<form><button id="b1">one</button><button id="b2">two</button></form>
<main id="main"><section id="sec"><span id="s"></span></section></main>
<textarea id="area"></textarea><textarea id="full">x</textarea>"#;

#[test]
fn children_text_targets_links_buttons_and_directions_restyle_as_a_fresh_frame_does() {
    let mut d = Document::from_html("structure.html", STRUCTURE);
    d.update(viewport());
    let [boxed, next, text, link, b1, b2, sec, s, area] =
        ["box", "next", "text", "link", "b1", "b2", "sec", "s", "area"].map(|n| id(&d, n));
    assert_eq!((width(&d, boxed), width(&d, next), width(&d, text)), (20.0, 25.0, 10.0));
    assert_eq!(width(&d, area), 70.0);
    let mut child = None;
    step(&mut d, |d| {
        child = Some(d.create_element(boxed, None, "i", &[]).unwrap());
    });
    assert_eq!((width(&d, boxed), width(&d, next)), (10.0, 10.0));
    step(&mut d, |d| {
        d.remove(child.unwrap()).unwrap();
    });
    assert_eq!((width(&d, boxed), width(&d, next)), (20.0, 25.0));
    step(&mut d, |d| {
        d.create_text(boxed, None, "").unwrap();
    });
    assert_eq!(width(&d, boxed), 20.0, "empty text keeps it empty");
    step(&mut d, |d| {
        d.set_text(boxed, "now");
    });
    assert_eq!((width(&d, boxed), width(&d, next)), (10.0, 10.0));
    step(&mut d, |d| {
        d.set_text(text, "");
    });
    assert_eq!(width(&d, text), 20.0);
    assert_eq!(width(&d, id(&d, "full")), 80.0);

    // Links and the target.
    assert_eq!(width(&d, link), 10.0);
    step(&mut d, |d| {
        d.set_attr(link, "href", Some("#sec"));
    });
    assert_eq!(width(&d, link), 40.0);
    step(&mut d, |d| {
        assert!(d.set_target(Some(sec)).changed());
    });
    assert_eq!(d.element_rect(sec).unwrap().h, 30.0);
    step(&mut d, |d| {
        assert!(d.set_target(Some(link)).changed());
        assert!(!d.set_target(Some(link)).changed());
    });
    assert_eq!(d.target(), Some(link));
    assert_eq!(
        (d.element_rect(sec).unwrap().h, d.element_rect(link).unwrap().h),
        (10.0, 30.0)
    );
    step(&mut d, |d| {
        d.remove(link).unwrap();
    });
    assert_eq!(d.target(), None);

    // The first submit button is the default; inserting one before it moves it.
    assert_eq!((width(&d, b1), width(&d, b2)), (50.0, 10.0));
    step(&mut d, |d| {
        d.set_attr(b1, "type", Some("button"));
    });
    assert_eq!((width(&d, b1), width(&d, b2)), (10.0, 50.0));
    let (mut first, form) = (Vec::new(), d.tree.node(b1).parent().unwrap());
    step(&mut d, |d| {
        first = d.insert_html(form, Some(b1), "<button>zero</button>").unwrap();
    });
    assert_eq!((width(&d, first[0]), width(&d, b2)), (50.0, 10.0));

    // Directions, from the nearest `dir`.
    assert_eq!(width(&d, s), 10.0);
    step(&mut d, |d| {
        d.set_attr(id(d, "main"), "dir", Some("rtl"));
    });
    assert_eq!(width(&d, s), 60.0);
    step(&mut d, |d| {
        d.set_attr(sec, "dir", Some("ltr"));
    });
    assert_eq!(width(&d, s), 10.0);
    step(&mut d, |d| {
        d.set_attr(sec, "dir", Some("auto"));
    });
    assert_eq!(width(&d, s), 60.0, "auto is left to the parent's");
}
