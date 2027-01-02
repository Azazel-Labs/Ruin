//! Saving a file while the app runs: the page follows, and what it remembers stays.

use crate::{Disk, PAGE, assert_said};

#[test]
fn a_mistake_in_a_module_is_told_of_in_its_file() {
    let main = "mod boats;\n\npub fn App() { <boats::Boat name=\"Tern\"/> }";
    let mut files = Disk::new("in-a-module", main);
    files.save("boats.rnx", "pub fn Boat(p) {\n    <p>{p.name}</p>\n}\n");
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    files.save("boats.rnx", "pub fn Boat(p) {\n    <p>{p.name}\n}\n");
    p.reload();
    assert_said(
        p.ui.problems(),
        "ui/boats.rnx:2:5: error[markup]",
        "this `<p>` is never closed",
    );
    files.save("boats.rnx", "pub fn Boat(p) {\n    <p>{p.nam}</p>\n}\n");
    p.reload();
    assert_said(p.ui.problems(), "ui/boats.rnx:2:9: error[rune]", "`p` has no `nam`");
    // The page is the last good one, with the panel over it.
    assert!(p.has("Tern"), "{}", p.page.snapshot());
}

const COUNTER: &str = r#"
pub fn App() {
    let ui = use_state(#{ n: 0 }).value;
    <button onclick={|| ui.n += 1}>Pressed {ui.n}</button>
}
"#;

#[test]
fn linked_html_reloads_atomically_and_keeps_the_running_game_and_ui() {
    let main = r#"
pub fn App() {
    let ui = use_state(#{ n: 0 }).value;
    <x-counter count={ui.n} on:add={|step| ui.n += step} />
}
"#;
    let template = r#"<template name="x-counter"><input id="draft"><button on:activated="{{emit('add', 1)}}">Count {{count}}</button></template>"#;
    let mut files = Disk::with_page("watch-html", main, template);
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    p.click("Count 0");
    let input = p.page.document().element_by_id("draft").unwrap();
    p.page.click(input);
    p.page.type_text("Saved");
    p.follow();
    files.save(
        "components.html",
        &template.replace("Count", "Total").replace("'add', 1", "'add', 3"),
    );
    p.reload();
    assert_eq!(p.ui.problems(), "");
    let doc = p.page.document();
    let input = doc.element_by_id("draft").unwrap();
    assert_eq!(doc.focused(ruin::User::FIRST), Some(input));
    assert_eq!(doc.value(input), Some("Saved"));
    p.click("Total 1");
    assert!(p.has("Total 4"));
    files.save("components.html", &template.replace("{{count}}", "{{missing}}"));
    p.reload();
    assert!(p.ui.problems().contains("missing"), "{}", p.ui.problems());
    let button = p.button("Total 4");
    p.page.click(button);
    p.step();
    assert!(p.has("Total 7"));
    assert!(p.ui.problems().contains("missing"));
    files.save("page.html", &PAGE.replace("components.html", "other.html"));
    p.reload();
    assert!(p.ui.problems().contains("other.html"), "{}", p.ui.problems());
    files.save("other.html", template);
    p.reload();
    assert_eq!(p.ui.problems(), "");
    p.click("Count 7");
    assert!(p.has("Count 8"));
}

#[test]
fn a_saved_file_is_on_the_page_and_the_state_stays() {
    let mut files = Disk::new("reload", COUNTER);
    let mut p = files.open();
    p.click("Pressed 0");
    p.click("Pressed 1");
    let new = COUNTER
        .replace("n: 0 }", "n: 0, extra: \"!\" }")
        .replace("{ui.n}<", "{ui.n} times{ui.extra}<");
    files.save("main.rnx", &new);
    p.reload();
    p.click("Pressed 2 times!");
    assert!(p.has("Pressed 3 times!"), "{}", p.page.snapshot());

    // With a mistake it's as before, and still works.
    files.save("main.rnx", &new.replace("</button>", ""));
    p.reload();
    assert_said(p.ui.problems(), "ui/main.rnx:4:5: error[markup]", "`<button>`");
    assert!(p.has("Pressed 3 times!"), "{}", p.page.snapshot());

    files.save("main.rnx", COUNTER);
    p.reload();
    p.click("Pressed 3");
}
