//! `<Portal>`: what a component shows elsewhere in the page.

use ruin::NodeId;

use crate::{Disk, Player, app, assert_said, play, problems_of};

fn parent(p: &Player, id: &str) -> Option<NodeId> {
    p.page.document().tree().node(p.by_id(id)).parent()
}

const MENU: &str = r#"
pub fn App() {
    let open = use_state(false);
    let heard = use_state("");
    <Provide word="Sell">
        <div id="around" onclick={|e| heard.value += "around "}>
            <button onclick={|| open.toggle()}>Menu</button>
            {if open.value { <Portal><Item heard={heard}/></Portal> }}
        </div>
        <p id="heard">{heard.value}</p>
    </Provide>
}
fn Item({ heard }) {
    let n = use_state(0);
    <div id="menu"><button onclick={|| { n.value += 1; heard.value += "item "; }}>{use_context("word")} {n.value}</button></div>
}
"#;

#[test]
fn its_content_is_in_the_body_and_events_go_on_where_its_written() {
    let mut p = play(MENU);
    p.click("Menu");
    assert_eq!(parent(&p, "menu"), p.page.document().body());
    assert_eq!(p.text("heard"), "around ");
    p.click("Sell 0");
    p.click("Sell 1");
    assert_eq!(p.text("heard"), "around item around item around ");
    p.click("Menu");
    assert!(!p.has("Sell"));
    assert!(p.page.document().element_by_id("menu").is_none());
}

#[test]
fn its_last_in_the_body_whatever_else_is_there() {
    let p = play(r#"pub fn App() { <><Portal><i id="over"/></Portal><main id="main"/></> }"#);
    let doc = p.page.document();
    assert_eq!(doc.tree().node(p.by_id("over")).prev_sibling(), Some(p.by_id("main")));
}

#[test]
fn it_goes_in_an_element_by_id_or_ref_of_its_own_app_too() {
    let mut p = play(
        r#"
pub fn App() {
    let side = use_ref();
    let here = use_state("left");
    <>
        <button onclick={|| here.value = "right"}>Right</button>
        <button onclick={|| here.value = None}>Nowhere</button>
        <Portal to={side}><i id="by-ref">one</i></Portal>
        <Portal to={here.value}><i id="by-id">two</i></Portal>
        <div id="left"/>
        <div id="right" ref={side}></div>
    </>
}
"#,
    );
    assert_eq!(parent(&p, "by-ref"), Some(p.by_id("right")));
    assert_eq!(parent(&p, "by-id"), Some(p.by_id("left")));
    p.click("Right");
    assert_eq!(parent(&p, "by-id"), Some(p.by_id("right")));
    assert_eq!(p.text("right"), "onetwo");
    assert_eq!(p.text("left"), "");
    p.click("Nowhere");
    assert_eq!(p.text("right"), "one");
}

#[test]
fn one_can_be_in_another() {
    let p = play(
        r#"
pub fn App() {
    <>
        <Portal to="inner"><i id="deep">deep</i></Portal>
        <Portal><div id="outer"><div id="inner"/><Portal><b id="third">third</b></Portal></div></Portal>
    </>
}
"#,
    );
    assert_eq!(parent(&p, "deep"), Some(p.by_id("inner")));
    assert_eq!(parent(&p, "third"), p.page.document().body());
}

#[test]
fn what_it_goes_in_may_leave() {
    let mut p = play(
        r#"
pub fn App() {
    let there = use_state(true);
    <>
        <button onclick={|| there.toggle()}>Switch</button>
        {if there.value { <div id="side"/> }}
        <Portal to="side"><i id="in">in</i></Portal>
    </>
}
"#,
    );
    let said = p.click_wrong("Switch");
    assert_said(&said, "ui/main.rnx:7:9", "no element of the page has the id `side`");
    p.click("Switch");
    assert_eq!(parent(&p, "in"), Some(p.by_id("side")));
}

#[test]
fn the_pointer_is_still_in_what_its_written_in() {
    let mut p = play(
        r#"
pub fn App() {
    let heard = use_state("");
    <>
        <div style="height: 50px" onpointerenter={|| heard.value += "in "} onpointerleave={|| heard.value += "out "}>
            <b id="word">Word</b>
            <Portal><p id="tip" style="position: fixed; top: 200px; left: 0; width: 90px; height: 50px">Tip</p></Portal>
        </div>
        <p id="heard">{heard.value}</p>
    </>
}
"#,
    );
    let (word, tip, heard) = (p.by_id("word"), p.by_id("tip"), p.by_id("heard"));
    p.page.hover(word);
    p.follow();
    p.page.hover(tip);
    p.follow();
    assert_eq!(p.text("heard"), "in ");
    p.page.hover(heard);
    p.follow();
    assert_eq!(p.text("heard"), "in out ");
}

#[test]
fn styles_of_the_component_reach_it() {
    let mut p = play(
        r#"
pub fn App() {
    <main><style>i { width: 33px; display: block }</style><Portal><i id="i"/></Portal></main>
}
"#,
    );
    p.step();
    let i = p.by_id("i");
    assert_eq!(p.page.document().element_rect(i).unwrap().w, 33.0);
}

#[test]
fn it_leaves_with_the_app() {
    let mut p = play(r#"pub fn App() { <Portal><i id="over"/></Portal> }"#);
    p.by_id("over");
    let Player { page, ui } = &mut p;
    let ui = std::mem::replace(ui, app("pub fn App() { () }").open().unwrap().1);
    page.frame(|doc, _| ui.unmount(doc));
    assert!(p.page.document().element_by_id("over").is_none());
}

#[test]
fn its_in_the_next_page_too() {
    let main = "pub fn App() { let n = use_state(0);\n<Portal><button onclick={|| n.value += 1}>Times {n.value}</button></Portal> }";
    let mut files = Disk::with_page("portal-page", main, "<template name=\"x-a\"><b/></template>");
    let mut p = files.open();
    p.click("Times 0");
    files.save("page.html", &format!("{}<p>New</p>", crate::PAGE));
    p.reload();
    p.shows("New");
    p.click("Times 1");
    p.shows("Times 2");
}

#[test]
fn what_it_cant_go_in_is_told() {
    assert_said(
        &problems_of("pub fn App() {\n    <Portal to={#{}}><p/></Portal>\n}"),
        "ui/main.rnx:2:",
        "`to` is an element's `id`",
    );
    assert_said(
        &problems_of("pub fn App() {\n    <Portal into=\"x\"><p/></Portal>\n}"),
        "ui/main.rnx:2:13",
        "`<Portal>` has no `into`: it takes `to`",
    );
}
