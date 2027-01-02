//! What a handler is given, and which ones an event goes to.

use crate::play;

#[test]
fn a_field_says_its_value_and_shows_the_apps() {
    let mut p = play(
        r#"
pub fn App() {
    let name = use_state("");
    <>
        <input id="name" value={name.value} oninput={|e| name.value = e.value.to_uppercase()}/>
        <p id="said">Hi {name.value}</p>
    </>
}
"#,
    );
    p.type_in("name", "ada");
    assert_eq!(p.text("said"), "Hi ADA");
    let node = p.by_id("name");
    assert_eq!(p.page.document().value(node), Some("ADA"));
}

#[test]
fn a_checkbox_says_if_it_is_checked_and_follows_the_app() {
    let mut p = play(
        r#"
pub fn App() {
    let on = use_state(false);
    <>
        <label><input id="box" type="checkbox" checked={on.value} oninput={|e| on.value = e.checked}/>Sound</label>
        <button onclick={|| on.value = false}>Off</button>
        <p>{if on.value { "Loud" } else { "Quiet" }}</p>
    </>
}
"#,
    );
    let node = p.by_id("box");
    p.page.click(node);
    p.follow();
    p.shows("Loud");
    p.click("Off");
    p.shows("Quiet");
    assert_eq!(p.page.document().checked(node), Some(false));
}

#[test]
fn a_click_goes_to_what_is_around_it_unless_it_is_stopped() {
    let mut p = play(
        r#"
pub fn App() {
    let log = use_state("");
    <div onclick={|| log.value += "outer "}>
        <p id="log">{log.value}</p>
        <button onclick={|| log.value += "one "}>One</button>
        <button onclick={|e| { log.value += "two "; e.stop(); }}>Two</button>
        <button>Three</button>
    </div>
}
"#,
    );
    p.click("One");
    assert_eq!(p.text("log").trim(), "one outer");
    p.click("Two");
    p.click("Three");
    assert_eq!(p.text("log").trim(), "one outer two outer");
}

#[test]
fn a_key_has_its_name_and_what_was_held() {
    let mut p = play(
        r#"
pub fn App() {
    let said = use_state("none");
    <>
        <button id="b" onkeydown={|e| said.value = `${e.key} ${e.shift}`}>Keys</button>
        <p id="said">{said.value}</p>
    </>
}
"#,
    );
    let node = p.by_id("b");
    p.page.click(node);
    p.press("ArrowDown");
    assert_eq!(p.text("said"), "ArrowDown false");
}

#[test]
fn a_ref_is_the_element_it_is_on() {
    let p = play(
        r#"
pub fn App() {
    let field = use_ref();
    <input id="a" ref={field} autofocus/>
}
"#,
    );
    assert_eq!(p.page.document().focused(ruin::User::FIRST), Some(p.by_id("a")));
}
