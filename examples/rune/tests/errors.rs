//! Mistakes in a file: each is told of where it is, and leaves the page as it was. And saving a file while it runs.

mod common;

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use common::Player;

/// A UI of files made for a test.
struct Files {
    folder: PathBuf,
    /// Each save is later than the last, however fast they come.
    saves: u64,
}

impl Files {
    fn new(name: &str, main: &str) -> Files {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name).join("ui");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let mut files = Files { folder, saves: 0 };
        files.save("main.rnx", main);
        files
    }

    fn save(&mut self, name: &str, text: &str) {
        self.saves += 1;
        let path = self.folder.join(name);
        std::fs::write(&path, text).unwrap();
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(SystemTime::now() + Duration::from_secs(self.saves))
            .unwrap();
    }

    fn open(&self) -> Player {
        Player::with(self.folder.join("main.rnx"))
    }
}

fn reload(p: &mut Player) {
    let doc = p.page.document_mut();
    p.ui.reload_if_changed(doc);
    p.ui.build(doc);
    p.page.settle();
}

fn components(name: &str, main: &str) -> Files {
    let mut files = Files::new(name, main);
    files.save("page.html", include_str!("../ui/page.html"));
    files.save(
        "components.html",
        include_str!("../../binding/components/inventory.html"),
    );
    files
}

#[test]
fn rune_uses_the_html_inventory_with_typed_inputs_slots_and_actions() {
    let main = r#"
pub fn state() { #{ count: 0, shown: true } }
pub fn view(game, ui) {
    let gear = #{ id: "bow", name: "Bow" };
    <inventory-item gear={gear} on:equip={|| ui.count += 1}>
        <b slot="title">{gear.name} {ui.count}</b>
        <button onclick={|| ui.shown = !ui.shown}>{if ui.shown { "Hide" } else { "Show" }}</button>
    </inventory-item>
}
"#;
    let mut files = components("use-inventory", main);
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let button = p.page.get(ruin::Role::Button, "Equip");
    assert_eq!(p.page.document().element_by_id("equip-bow"), Some(button));
    p.click("Equip");
    assert!(p.has("Bow 1"), "{}", p.page.snapshot());
    p.click("Hide");
    p.click("Show");
    files.save("main.rnx", &main.replace("+= 1", "+= 2"));
    reload(&mut p);
    assert_eq!(p.page.get(ruin::Role::Button, "Equip"), button);
    p.click("Equip");
    assert!(p.has("Bow 3"), "{}", p.page.snapshot());

    // Add a host input and switch the heading to the template's fallback.
    let fallback = main
        .replace("gear={gear}", "gear={gear} title=\"Item\"")
        .replace("<b slot=\"title\">{gear.name} {ui.count}</b>", "");
    let hide = p.page.get(ruin::Role::Button, "Hide");
    files.save("main.rnx", &fallback);
    reload(&mut p);
    assert_eq!(p.page.get(ruin::Role::Button, "Equip"), button);
    assert_eq!(p.page.get(ruin::Role::Button, "Hide"), hide);
    assert!(!p.has("Bow 3"));
    p.click("Equip");
    files.save("main.rnx", main);
    reload(&mut p);
    assert_eq!(p.page.get(ruin::Role::Button, "Equip"), button);
    assert_eq!(p.page.get(ruin::Role::Button, "Hide"), hide);
    assert!(p.has("Bow 4"), "{}", p.page.snapshot());
}

#[test]
fn bound_component_fields_write_back_before_emitting_and_follow_the_next_view() {
    let mut files = components(
        "editable",
        r#"
pub fn state() { #{ settings: #{ name: "" }, heard: "" } }
pub fn view(game, ui) {
    <>
        <x-name bind:value={ui.settings.name} on:change={|| ui.heard = ui.settings.name} />
        <b>Last {ui.heard}</b>
        <button onclick={|| ui.settings.name = "Ada"}>Reset</button>
    </>
}
"#,
    );
    files.save(
        "components.html",
        r#"<template name="x-name"><input id="edit" value="{{value}}" on:edited="{{emit('change')}}"></template>"#,
    );
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let input = p.page.document().element_by_id("edit").unwrap();
    p.page.click(input);
    p.type_text("Bow");
    assert!(p.has("Last Bow"), "{}", p.page.snapshot());
    p.click("Reset");
    assert_eq!(p.page.document().value(input), Some("Ada"));
}

#[test]
fn a_template_can_send_a_record_from_its_own_loop_to_rune() {
    let mut files = components(
        "payload",
        r#"
pub fn state() { #{ chosen: "None" } }
pub fn view(game, ui) {
    <>
        <x-pick rows={[#{ name: "Bow", stats: [2] }, #{ name: "Axe", stats: [3] }]}
            on:choose={|row| ui.chosen = row.name + " " + (row.stats[0] + 1).to_string()} />
        <b>{ui.chosen}</b>
    </>
}
"#,
    );
    files.save(
        "components.html",
        r#"
        <template name="x-pick">{{for item in rows key item.name}}
            <button on:activated="{{emit('choose', item)}}">{{item.name}}</button>
        {{/for}}</template>
    "#,
    );
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    p.click("Axe");
    assert!(p.has("Axe 4"), "{} {}", p.ui.problems(), p.page.snapshot());
}

#[test]
fn a_forwarded_action_uses_the_same_record_as_the_live_button() {
    let mut files = components(
        "choice-action",
        r#"
pub fn state() { #{ ready: false, picked: "" } }
pub fn view(game, ui) {
    let player = if ui.ready { Some(#{ name: "Ada" }) } else { None };
    <>
        <x-chooser selected={player} guest={#{ name: "Guest" }} on:choose={|name| ui.picked = name} />
        <button onclick={|| ui.ready = !ui.ready}>Toggle</button>
        <b>Picked {ui.picked}</b>
    </>
}
"#,
    );
    files.save("components.html", r#"
        <template name="x-item"><button on:activated="{{emit('pick', player)}}">{{player.name}}</button></template>
        <template name="x-chooser"><x-item player="{{selected ?? guest}}" on:pick="{{emit('choose', $event.name)}}"/></template>
    "#);
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let button = p.page.get(ruin::Role::Button, "Guest");
    for name in ["Guest", "Ada", "Guest", "Ada"] {
        assert_eq!(p.page.get(ruin::Role::Button, name), button);
        p.click(name);
        assert!(p.has(&format!("Picked {name}")), "{}", p.page.snapshot());
        p.click("Toggle");
    }
}

#[test]
fn keyed_rune_calls_keep_their_own_actions_and_nested_slot_content() {
    let main = r#"
pub fn state() { #{ flipped: false, picked: "None" } }
pub fn view(game, ui) {
    let names = if ui.flipped { ["B", "A"] } else { ["A", "B"] };
    <>
        <button onclick={|| ui.flipped = !ui.flipped}>Reverse</button>
        {for name in names {
            <x-pick key={name} label={name} active={ui.picked == name} on:choose={|| ui.picked = name}>
                <x-parts rows={[#{ name: name, quantity: 2 }]} />
            </x-pick>
        }}
    </>
}
"#;
    let mut files = components("keyed-calls", main);
    files.save(
        "components.html",
        r#"
        <template name="x-pick">
          <button on:activated="{{emit('choose')}}">{{label}}</button>
          {{if active}}<b>Picked {{label}}</b>{{/if}}
          <slot></slot>
        </template>
        <template name="x-parts">{{for row in rows}}<span>{{row.name}} {{row.quantity + 1}}</span>{{/for}}</template>
    "#,
    );
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let a = p.page.get(ruin::Role::Button, "A");
    assert!(p.has("A 3"), "{}", p.page.snapshot());
    p.click("Reverse");
    assert_eq!(p.page.get(ruin::Role::Button, "A"), a);
    p.click("A");
    assert!(p.has("Picked A"), "{}", p.page.snapshot());
    p.click("B");
    assert!(p.has("Picked B") && !p.has("Picked A"), "{}", p.page.snapshot());
}

#[test]
fn optional_inputs_use_defaults_without_replacing_false_zero_or_empty_text() {
    let mut files = components(
        "defaults",
        r#"
pub fn state() { #{} }
pub fn view(game, ui) {
    <>
        <x-card />
        <x-card title="" level={0} showHealth={false} />
        <x-card title={()} level={3} />
    </>
}
"#,
    );
    files.save("components.html",r#"<template name="x-card"><b>[{{title ?? 'Hero'}}] level {{level ?? 1}}</b>{{if showHealth ?? true}}<p>Visible</p>{{/if}}</template>"#);
    let p = files.open();
    assert_eq!(p.ui.problems(), "");
    assert!(
        p.has("[Hero] level 1") && p.has("[] level 0") && p.has("[Hero] level 3"),
        "{}",
        p.page.snapshot()
    );
    assert_eq!(p.page.snapshot().matches("Visible").count(), 2);
}

#[test]
fn a_missing_input_warns_without_stopping_the_view_or_rejecting_a_reload() {
    let main = r#"
pub fn state() { #{ n: 0 } }
pub fn view(game, ui) {
    <x-card count={ui.n} on:add={|| ui.n += 1} />
}
"#;
    let mut files = components("required-warning", main);
    let template = r#"<template name="x-card">{{title ?? 'Hero'}}<button on:activated="{{emit('add')}}">Add {{count}}</button></template>"#;
    files.save("components.html", template);
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    files.save(
        "components.html",
        &template
            .replace("{{title ?? 'Hero'}}", "{{title}}{{title}}")
            .replace("Add", "More"),
    );
    reload(&mut p);
    let problems = p.ui.problems();
    assert!(
        problems.contains("ui/main.rnx:4:5: warning[missing-component-input]") && problems.contains("`title`"),
        "{problems}"
    );
    assert_eq!(problems.matches("warning[").count(), 1);
    let node = p.page.get(ruin::Role::Button, "More 0");
    p.page.click(node);
    p.step();
    assert!(p.has("More 1"), "{}", p.page.snapshot());
    files.save(
        "main.rnx",
        &main.replace("count={ui.n}", "count={ui.n} title=\"Ready\""),
    );
    reload(&mut p);
    assert_eq!(p.ui.problems(), "");
    p.click("More 1");
}

#[test]
fn missing_fields_follow_the_current_value_without_blocking_a_click() {
    let main = r#"
pub fn state() { #{ ready: false } }
pub fn view(game, ui) {
    let player = if ui.ready { #{ name: "Ada" } } else { #{ level: 1 } };
    <x-card player={player} on:load={|| ui.ready = !ui.ready} />
}
"#;
    let mut files = components("missing-player-name", main);
    files.save("components.html", r#"<template name="x-card">{{player.name}}{{player.name ?? 'Guest'}}{{player.name}}<button on:activated="{{emit('load')}}">Load</button></template>"#);
    let mut p = files.open();
    let warning = "ui/main.rnx:5:5: warning[missing-component-field]";
    let problems = p.ui.problems();
    assert!(
        problems.contains(warning) && problems.contains("`player.name`"),
        "{problems}"
    );
    assert_eq!(problems.matches("warning[").count(), 1);
    assert!(p.has("Guest"));
    let button = p.page.get(ruin::Role::Button, "Load");
    p.page.click(button);
    p.step();
    assert_eq!(p.ui.problems(), "");
    assert!(p.has("Ada"));
    p.page.click(button);
    p.step();
    assert!(p.ui.problems().contains(warning));
}

#[test]
fn a_misspelled_event_is_caught_before_the_screen_mounts() {
    let main = r#"
pub fn state() { #{ open: false } }
pub fn view(game, ui) {
    if ui.open { <inventory-item on:equpi={|| 0} /> } else { <p>Home</p> }
}
"#;
    let p = components("inactive-listener", main).open();
    let problems = p.ui.problems();
    assert!(
        problems.contains("no event `equpi`") && problems.contains("`equip`") && problems.contains("ui/main.rnx:4:"),
        "{problems}"
    );
}

#[test]
fn rune_reports_unknown_templates_inputs_and_actions() {
    for (name, call, problem) in [
        ("unknown", "<missing-card />", "unknown component"),
        ("typo", "<inventory-item gaer={1} />", "unknown input `gaer`"),
        (
            "event",
            "<inventory-item gear={#{ id: 1, name: \"Hat\" }} on:equpi={|| 0} />",
            "no event `equpi`",
        ),
    ] {
        let main = format!("pub fn state() {{ #{{}} }}\npub fn view(game, ui) {{ {call} }}");
        let p = components(name, &main).open();
        let message = p.ui.problems();
        assert!(
            message.contains(problem) && message.contains("ui/main.rnx:2:"),
            "{message}"
        );
    }
}

/// What's said of a `view` that returns `body`, which is on line 3.
fn said_of(name: &str, body: &str) -> String {
    let main = format!("pub fn state() {{ #{{ n: 0 }} }}\npub fn view(game, ui) {{\n{body}\n}}\n");
    Files::new(name, &main).open().ui.problems().to_owned()
}

#[track_caller]
fn assert_said(said: &str, place: &str, message: &str) {
    assert!(
        said.starts_with(place) && said.contains(message),
        "expected {place} {message}, got:\n{said}"
    );
}

#[test]
fn a_mistake_is_told_of_where_it_is() {
    let cases = [
        (
            "tag",
            "    <p>one</b>",
            "ui/main.rnx:3:11: error[markup]",
            "`</b>` doesn't close the `<p>` of line 3",
        ),
        (
            "open",
            "    <div>\n<p>one</p>",
            "ui/main.rnx:3:5: error[markup]",
            "this `<div>` is never closed",
        ),
        (
            "brace",
            "    <p>1 } 2</p>",
            "ui/main.rnx:3:10: error[markup]",
            "this `}` closes nothing",
        ),
        (
            "comment",
            "    <p>\n// one\n</p>",
            "ui/main.rnx:4:1: error[markup]",
            "this comment would be on the page",
        ),
        (
            "handler",
            "    <p onclik={|| 1}/>",
            "ui/main.rnx:3:8: error[markup]",
            "there's no `onclik`",
        ),
        ("syntax", "    <p>{1 +}</p>", "ui/main.rnx:3:12: error[rune]", "xpected"),
        (
            "unknown",
            "    <p>{nothing(1)}</p>",
            "ui/main.rnx:3:9: error[rune]",
            "nothing",
        ),
        (
            "method",
            "    let a = 1;\n    <p>{a.shout(2)}</p>",
            "ui/main.rnx:4:9: error[rune]",
            "an i64 has no method `shout`",
        ),
        (
            "field",
            "    <p>{ui.nmae}</p>",
            "ui/main.rnx:3:9: error[rune]",
            "`ui` has no `nmae`",
        ),
        (
            "game",
            "    <p>{game.gold}</p>",
            "ui/main.rnx:3:9: error[rune]",
            "`game` has no `gold`",
        ),
        (
            "shown",
            "    <p>{game}</p>",
            "ui/main.rnx:3:5: error[rune]",
            "a Game can't be shown in `<p>`",
        ),
        (
            "attribute",
            "    <p id={game}/>",
            "ui/main.rnx:3:5: error[rune]",
            "`id` is a text",
        ),
        (
            "function",
            "    <p onclick={3}/>",
            "ui/main.rnx:3:5: error[rune]",
            "`onclick` is a function, and not an i64",
        ),
        (
            "endless",
            "    loop {}",
            "ui/main.rnx:3:5: error[rune]",
            "is there a loop that doesn't end?",
        ),
        (
            "module",
            "    1\n}\nmod boats;\nfn a() {",
            "ui/main.rnx:5:1: error[rune]",
            "there's no file `boats.rnx`",
        ),
        (
            "css",
            "    <p/>\n}\n<style>\n  p { colour: red; }\n</style>\nfn a() {",
            "ui/main.rnx:6:7: error",
            "colour",
        ),
        (
            "element",
            "    <blink>1</blink>",
            "ui/main.rnx:3:5: warning[unknown-element]",
            "`<blink>`",
        ),
    ];
    for (name, body, place, message) in cases {
        assert_said(&said_of(name, body), place, message);
    }
}

#[test]
fn a_mistake_in_a_module_is_told_of_in_its_file() {
    let main = "mod boats;\npub fn state() { #{} }\npub fn view(game, ui) { <boats::Boat name=\"Tern\"/> }";
    let mut files = Files::new("in-a-module", main);
    files.save("boats.rnx", "pub fn Boat(p) {\n    <p>{p.name}</p>\n}\n");
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    files.save("boats.rnx", "pub fn Boat(p) {\n    <p>{p.name}\n}\n");
    reload(&mut p);
    assert_said(
        p.ui.problems(),
        "ui/boats.rnx:2:5: error[markup]",
        "this `<p>` is never closed",
    );
    files.save("boats.rnx", "pub fn Boat(p) {\n    <p>{p.nam}</p>\n}\n");
    reload(&mut p);
    assert_said(p.ui.problems(), "ui/boats.rnx:2:9: error[rune]", "`p` has no `nam`");
    // The page is the last good one, with the panel over it.
    assert!(p.has("Tern"), "{}", p.page.snapshot());
}

const COUNTER: &str = r#"
pub fn state() { #{ n: 0 } }
pub fn view(game, ui) {
    <button onclick={|| ui.n += 1}>Pressed {ui.n}</button>
}
"#;

#[test]
fn linked_html_reloads_atomically_and_keeps_the_running_game_and_ui() {
    let main = r#"
pub fn state() { #{ n: 0 } }
pub fn view(game, ui) {
    <x-counter count={ui.n} on:add={|step| ui.n += step} />
}
"#;
    let template = r#"<template name="x-counter"><input id="draft"><button on:activated="{{emit('add', 1)}}">Count {{count}}</button></template>"#;
    let mut files = components("watch-html", main);
    files.save("components.html", template);
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    p.click("Count 0");
    let input = p.page.document().element_by_id("draft").unwrap();
    p.page.click(input);
    p.type_text("Saved");
    files.save(
        "components.html",
        &template.replace("Count", "Total").replace("'add', 1", "'add', 3"),
    );
    reload(&mut p);
    assert_eq!(p.ui.problems(), "");
    let doc = p.page.document();
    let input = doc.element_by_id("draft").unwrap();
    assert_eq!(doc.focused(ruin::User::FIRST), Some(input));
    assert_eq!(doc.value(input), Some("Saved"));
    p.click("Total 1");
    assert!(p.has("Total 4"));
    files.save("components.html", &template.replace("{{count}}", "{{missing}}"));
    reload(&mut p);
    assert!(p.ui.problems().contains("missing"), "{}", p.ui.problems());
    let button = p.page.get(ruin::Role::Button, "Total 4");
    p.page.click(button);
    p.step();
    assert!(p.has("Total 7"));
    assert!(p.ui.problems().contains("missing"));
    files.save(
        "page.html",
        &include_str!("../ui/page.html").replace("components.html", "other.html"),
    );
    reload(&mut p);
    assert!(p.ui.problems().contains("other.html"), "{}", p.ui.problems());
    files.save("other.html", template);
    reload(&mut p);
    assert_eq!(p.ui.problems(), "");
    p.click("Count 7");
    assert!(p.has("Count 8"));
}

#[test]
fn a_saved_file_is_on_the_page_and_the_state_stays() {
    let mut files = Files::new("reload", COUNTER);
    let mut p = files.open();
    p.click("Pressed 0");
    p.click("Pressed 1");
    let new = COUNTER
        .replace("n: 0 }", "n: 0, extra: \"!\" }")
        .replace("{ui.n}<", "{ui.n} times{ui.extra}<");
    files.save("main.rnx", &new);
    reload(&mut p);
    p.click("Pressed 2 times!");
    assert!(p.has("Pressed 3 times!"), "{}", p.page.snapshot());

    // With a mistake it's as before, and still works.
    files.save("main.rnx", &new.replace("</button>", ""));
    reload(&mut p);
    assert_said(p.ui.problems(), "ui/main.rnx:4:5: error[markup]", "`<button>`");
    assert!(p.has("Pressed 3 times!"), "{}", p.page.snapshot());

    files.save("main.rnx", COUNTER);
    reload(&mut p);
    p.click("Pressed 3");
}

#[test]
fn a_handler_that_fails_is_told_of_until_one_goes_well() {
    let main = r#"
pub fn state() { #{ n: 0 } }
pub fn view(game, ui) {
    <>
        <button onclick={|| ui.n.shout()}>Shout</button>
        <button onclick={|| Err("it's locked")}>Open</button>
        <button onclick={|one, two| 1}>Two</button>
        <button onclick={|| ui.n += 1}>Add</button>
    </>
}
"#;
    let mut p = Files::new("handler", main).open();
    let mut press = |button| {
        let node = p.page.get(ruin::Role::Button, button);
        p.page.click(node);
        p.step();
        p.ui.problems().to_owned()
    };
    assert_said(
        &press("Shout"),
        "ui/main.rnx:5:29: error[rune]",
        "an i64 has no method `shout`",
    );
    assert_said(&press("Open"), "ui/main.rnx:6:9: error[unhandled-error]", "it's locked");
    assert_said(&press("Two"), "ui/main.rnx:7:", "rguments");
    assert_eq!(press("Add"), "");
}
