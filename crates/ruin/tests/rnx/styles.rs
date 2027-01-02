//! A `<style>` in a component, which is for what's written in it alone.

use crate::{Disk, Player, assert_said, play, problems_of};

fn widths(p: &Player, ids: &[&str]) -> Vec<f32> {
    let doc = p.page.document();
    ids.iter()
        .map(|id| doc.element_rect(p.by_id(id)).map_or(0.0, |r| r.w))
        .collect()
}

#[test]
fn a_components_style_is_for_what_is_written_in_it() {
    let p = play(
        r#"
<style>p { width: 300px; margin: 0 }</style>
fn Card({ children }) {
    <style>
        p { width: 100px }
        div { width: 400px }
    </style>
    <div id="card"><p id="own">{"Its own"}</p>{children}{helper()}</div>
}
fn helper() { <p id="helped">By a function</p> }
pub fn App() {
    <><p id="page">The page's</p><Card><p id="given">Given</p></Card></>
}
"#,
    );
    assert_eq!(
        widths(&p, &["card", "own", "given", "helped", "page"]),
        [400.0, 100.0, 300.0, 300.0, 300.0]
    );
}

#[test]
fn who_uses_a_component_can_style_what_it_is_made_of() {
    let p = play(
        r#"
fn Inner({ id, class = "" }) {
    <style>p { width: 100px } b { display: block; width: 50px }</style>
    <p {..#{ id, class }}><b id={`${id}-b`}>in</b></p>
}
fn Outer({ id }) {
    <style>.wide { width: 200px } b { width: 1px }</style>
    <Provide size={1}><Inner id={id} class="wide"/></Provide>
}
pub fn App() {
    <style>.wide { width: 300px } .narrow { width: 20px }</style>
    <>
        <Inner id="plain"/>
        <Inner id="named" class="narrow"/>
        <Outer id="outer"/>
        <div>{for id in ["a", "b"] { <Inner key={id} id={id} class="narrow"/> }}</div>
    </>
}
"#,
    );
    assert_eq!(
        widths(&p, &["plain", "named", "outer", "a", "b", "plain-b", "outer-b"]),
        [100.0, 20.0, 300.0, 20.0, 20.0, 50.0, 50.0]
    );
}

#[test]
fn a_component_can_become_another_in_its_place() {
    let mut p = play(
        r#"
fn A() { <style>p { width: 100px }</style> <p id="it">a</p> }
fn B() { <style>p { width: 200px }</style> <p id="it">b</p> }
pub fn App() {
    let b = use_state(false);
    <>{if b.value { <B/> } else { <A/> }}<button onclick={|| b.set(!b.value)}>Other</button></>
}
"#,
    );
    assert_eq!(widths(&p, &["it"]), [100.0]);
    p.click("Other");
    assert_eq!(widths(&p, &["it"]), [200.0]);
}

#[test]
fn what_is_wrong_in_one_has_its_place_in_the_file() {
    let said = problems_of("pub fn App() {\n    <p>x<style>\n      p { colr: red }\n    </style></p>\n}\n");
    assert_said(&said, "ui/main.rnx:3:11: error[unknown-property]", "colr");
    let said = problems_of("pub fn App() {\n    <style>\n      body { margin: 0 }\n    </style>\n    <p/>\n}\n");
    assert_said(
        &said,
        "ui/main.rnx:3:7: warning[component-style]",
        "outside the component",
    );
    let said = problems_of("pub fn App() {\n    <style scoped>p {}</style>\n    <p/>\n}\n");
    assert_said(&said, "ui/main.rnx:2:5: error[markup]", "takes no attributes");
}

#[test]
fn saving_a_file_changes_its_components_styles() {
    let main = "mod parts;\nuse parts::Boat;\npub fn App() { <><Boat/><p id=\"p\">p</p></> }";
    let boat = |style: &str| format!("pub fn Boat() {{\n    {style}\n    <p id=\"boat\">Boat</p>\n}}\n");
    let mut files = Disk::new("component-styles", main);
    files.save("parts.rnx", &boat("<style>p { width: 100px }</style>"));
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let (boat_node, all) = (p.by_id("boat"), widths(&p, &["p"])[0]);
    assert_eq!(widths(&p, &["boat"]), [100.0]);
    files.save("parts.rnx", &boat("<style>p { width: 150px; colr: red }</style>"));
    p.reload();
    assert_said(p.ui.problems(), "ui/parts.rnx:2:30: error[unknown-property]", "colr");
    assert_eq!(widths(&p, &["boat", "p"]), [150.0, all]);
    files.save("parts.rnx", &boat(""));
    p.reload();
    assert_eq!(p.ui.problems(), "");
    assert_eq!(widths(&p, &["boat", "p"]), [all, all]);
    assert_eq!(p.by_id("boat"), boat_node);
}

#[test]
fn an_app_that_is_taken_out_takes_its_styles_along() {
    let Player { mut page, ui } = play("pub fn App() { <style>p { width: 100px }</style> <p>x</p> }");
    page.frame(|doc, _| {
        ui.unmount(doc);
        let root = doc.tree().root();
        let p = doc.create_element(root, None, "p", &[]).unwrap();
        let _ = doc.set_styled_by(p, &["ui/main.rnx:App"]);
        doc.update(ruin::document::Viewport {
            width: 800.0,
            height: 600.0,
            auto_height: false,
        });
        assert!(doc.element_rect(p).unwrap().w > 100.0);
    });
}
