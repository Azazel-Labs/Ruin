//! What a handler is given, and which ones an event goes to.

use ruin::document::{FocusFrom, Key};
use ruin::{NodeId, User};

use crate::{Player, assert_said, play, problems_of};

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
    assert_eq!(p.page.document().focused(User::FIRST), Some(p.by_id("a")));
}

/// A component that logs, with `inside` as its page after the log.
fn logs(inside: &str) -> Player {
    play(&format!(
        r#"
pub fn App() {{
    let log = use_state("");
    let say = |what| log.value += `${{what}} `;
    <div>
        <p id="log" style="height: 40px">{{log.value}}</p>
        {inside}
    </div>
}}
"#
    ))
}

/// What was logged since it was last asked.
#[track_caller]
fn logged(p: &mut Player) -> String {
    p.follow();
    let all = p.text("log");
    let node = p.by_id("log");
    let before = p.page.document().attr(node, "data-read").unwrap_or_default().to_owned();
    p.page.document_mut().set_attr(node, "data-read", Some(&all));
    all[before.len()..].trim().to_owned()
}

#[track_caller]
fn click(p: &mut Player, id: &str) -> String {
    let node = p.by_id(id);
    p.page.click(node);
    logged(p)
}

#[test]
fn anything_can_be_clicked_and_a_double_click_is_told() {
    let mut p = logs(
        r#"<div id="card" onclick={|e| say(`card${e.count}`)} ondblclick={|| say("twice")}><b id="in">Card</b></div>
        <button id="go" onclick={|e| say(`${e.target.id} in ${e.current_target.id}`)}><i id="icon">x</i></button>"#,
    );
    assert_eq!(click(&mut p, "in"), "card1");
    assert_eq!(click(&mut p, "in"), "card2 twice");
    // A button's click comes from what's in it, once.
    assert_eq!(click(&mut p, "icon"), "icon in go");
    p.page.press("Enter");
    assert_eq!(logged(&mut p), "go in go");
    p.page.nav(Key::Enter);
    assert_eq!(logged(&mut p), "go in go");
}

#[test]
fn a_click_on_a_label_is_one_on_its_control_too() {
    let mut p = logs(
        r#"<label id="l" onclick={|e| say(`label:${e.target.id}`)}>Sound
            <input id="box" type="checkbox" onclick={|| say("box")} onchange={|e| say(e.checked)}/></label>"#,
    );
    let text = p.page.get_by_text("Sound");
    let (x, y) = p.page.point_of(text);
    p.page.click_at(x - 5.0, y);
    let said = logged(&mut p);
    assert!(said.contains("box") && said.ends_with("true"), "{said}");
}

#[test]
fn a_field_says_when_it_is_left_and_when_it_was_changed() {
    let mut p = logs(
        r#"<input id="a" onfocus={|| say("in")} onblur={|| say("out")} onchange={|e| say(`is:${e.value}`)}
            onsubmit={|| say("sent")}/>
        <input id="b"/>"#,
    );
    assert_eq!(click(&mut p, "a"), "in");
    p.page.type_text("x");
    assert_eq!(logged(&mut p), "");
    assert_eq!(click(&mut p, "b"), "is:x out");
    // Nothing was typed.
    assert_eq!(click(&mut p, "a"), "in");
    assert_eq!(click(&mut p, "b"), "out");
    assert_eq!(click(&mut p, "a"), "in");
    p.page.type_text("y");
    p.page.press("Enter");
    assert_eq!(logged(&mut p), "is:xy sent");
    p.page.document_mut().focus(User::FIRST, None, FocusFrom::Script);
    assert_eq!(logged(&mut p), "out");
}

#[test]
fn a_checkbox_and_a_select_say_at_once_what_they_were_changed_to() {
    let mut p = logs(
        r#"<input id="box" type="checkbox" onchange={|e| say(e.checked)}/>
        <input id="slide" type="range" min="0" max="10" value="5" oninput={|e| say("moves")}
            onchange={|e| say(e.value)}/>"#,
    );
    assert_eq!(click(&mut p, "box"), "true");
    assert_eq!(click(&mut p, "box"), "false");
    p.page.focus(p.by_id("slide"));
    p.page.press("ArrowRight");
    assert_eq!(logged(&mut p), "moves 6.0");
    let said = click(&mut p, "slide");
    assert!(said.is_empty() || said == "moves 5.0", "{said}");
}

#[test]
fn a_form_says_what_is_in_it_however_it_is_sent() {
    let mut p = logs(
        r#"<form id="f" onsubmit={|e| {
            let d = e.data;
            say(`${d.name}|${d.age}|${d.news}|${d.size}|${d.tags.len()}|${d.get("go").is_some()}`)
        }}>
            <input id="name" name="name" required/>
            <input name="age" type="number" value="7"/>
            <input name="news" type="checkbox" checked/>
            <input name="size" type="radio" value="s"/><input name="size" type="radio" value="l" checked/>
            <input name="tags" type="checkbox" value="a" checked/><input name="tags" type="checkbox" value="b"/>
            <button id="go" name="go" value="1">Go</button>
            <button id="help" type="button" onclick={|| say("help")}>Help</button>
            <button id="not" onclick={|e| e.stop()}>Not now</button>
        </form>"#,
    );
    // It needs a name, and the field is shown to whoever sent it.
    assert_eq!(click(&mut p, "go"), "");
    assert_eq!(p.page.focused(), Some(p.by_id("name")));
    p.page.type_text("Ada");
    assert_eq!(click(&mut p, "help"), "help");
    assert_eq!(click(&mut p, "not"), "");
    assert_eq!(click(&mut p, "go"), "Ada|7.0|true|l|1|true");
    p.page.focus(p.by_id("name"));
    p.page.press("Enter");
    assert_eq!(logged(&mut p), "Ada|7.0|true|l|1|false");
}

#[test]
fn keys_are_told_once_and_as_they_come_up() {
    let mut p = logs(r#"<button id="b" onkeydown={|e| say(`+${e.key}`)} onkeyup={|e| say(`-${e.key}`)}>Keys</button>"#);
    p.page.focus(p.by_id("b"));
    p.page.press("ArrowDown");
    assert_eq!(logged(&mut p), "+ArrowDown -ArrowDown");
    p.page.press("F5");
    assert_eq!(logged(&mut p), "+F5 -F5");
    // A gamepad's has no keyboard.
    p.page.nav(Key::Down);
    assert_eq!(logged(&mut p), "+ArrowDown");
}

#[test]
fn a_pointer_goes_in_and_out() {
    let mut p = logs(
        r#"<div id="out" style="padding: 20px" onpointerenter={|| say("+out")} onpointerleave={|| say("-out")}>
            <div id="in" style="height: 20px" onpointerenter={|| say("+in")} onpointerleave={|| say("-in")}
                onpointermove={|e| say("moves")}>In</div>
        </div>
        <div id="far" style="height: 20px">Far</div>"#,
    );
    p.page.hover(p.by_id("in"));
    assert_eq!(logged(&mut p), "+out +in moves");
    p.follow();
    assert_eq!(logged(&mut p), "");
    p.page.hover(p.by_id("far"));
    assert_eq!(logged(&mut p), "-in -out");
}

#[test]
fn what_scrolls_or_has_another_size_says_so() {
    let mut p = logs(
        r#"<div id="list" style="height: 50px; overflow: auto" onscroll={|e| say(e.current_target.scroll_top > 0.0)}>
            <div style="height: 500px">Long</div>
        </div>
        <div id="wide" onresize={|e| say(e.width)}>Wide</div>"#,
    );
    let first = logged(&mut p);
    assert_eq!(first.split(' ').count(), 1, "{first}");
    p.page.hover(p.by_id("list"));
    p.page.wheel(0.0, 30.0);
    p.follow();
    p.wait(0.5);
    assert!(logged(&mut p).starts_with("true"));
    p.page.resize(400.0, 600.0);
    let second = logged(&mut p);
    assert!(!second.is_empty() && second != first, "{second}");
}

#[test]
fn a_hook_hears_the_whole_page_while_its_component_is_there() {
    let mut p = play(
        r#"
fn Keys({ say }) {
    use_event("onkeydown", |e| if e.key == "Escape" { say("esc") });
    <p>Keys</p>
}

pub fn App() {
    let log = use_state("");
    let on = use_state(true);
    <div>
        <p id="log">{log.value}</p>
        <button id="a" onclick={|| on.value = !on.value}>Turn</button>
        <button id="b" onkeydown={|e| e.stop()}>Stops</button>
        {if on.value { <Keys say={|t| log.value += `${t} `}/> }}
    </div>
}
"#,
    );
    // With no focus at all.
    p.page.press("Escape");
    assert_eq!(logged(&mut p), "esc");
    p.page.focus(p.by_id("b"));
    p.page.press("Escape");
    assert_eq!(logged(&mut p), "");
    click(&mut p, "a");
    p.page.press("Escape");
    assert_eq!(logged(&mut p), "");
}

#[test]
fn what_goes_wrong_in_a_handler_says_so_whatever_the_event() {
    let mut p = play(
        r#"
pub fn App() {
    <><div id="a" style="height: 20px" onpointerenter={|e| e.prevent_default()}>A</div><button id="b">B</button></>
}
"#,
    );
    let node: NodeId = p.by_id("a");
    p.page.hover(node);
    p.step();
    assert!(
        p.ui.problems().contains("there's no `prevent_default`"),
        "{}",
        p.ui.problems()
    );
}

#[test]
fn names_from_the_web_say_what_they_are_here() {
    let said = problems_of("pub fn App() {\n    <p onMouseEnter={|| 1}>x</p>\n}\n");
    assert_said(&said, "ui/main.rnx:2:", "there's no `onMouseEnter`");
    assert!(
        said.contains("it's `onpointerenter`, for a mouse, a finger and a pen alike"),
        "{said}"
    );
    let said = problems_of("pub fn App() {\n    <p onclik={|| 1}>x</p>\n}\n");
    assert!(said.contains("did you mean `onclick`?"), "{said}");
    let said = problems_of("pub fn App() {\n    use_event(\"onscroll\", |e| ());\n    <p>x</p>\n}\n");
    assert!(said.contains("only the element itself hears `onscroll`"), "{said}");
}
