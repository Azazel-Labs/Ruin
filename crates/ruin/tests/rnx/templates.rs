//! Components that the page defines in HTML, in `.rnx` files: their inputs, slots, actions and edits.

use crate::Disk;

const INVENTORY: &str = include_str!("../../../../examples/binding/components/inventory.html");

#[test]
fn rune_uses_the_html_inventory_with_typed_inputs_slots_and_actions() {
    let main = r#"
pub fn App() {
    let ui = use_state(#{ count: 0, shown: true }).value;
    let gear = #{ id: "bow", name: "Bow" };
    <inventory-item gear={gear} on:equip={|| ui.count += 1}>
        <b slot="title">{gear.name} {ui.count}</b>
        <button onclick={|| ui.shown = !ui.shown}>{if ui.shown { "Hide" } else { "Show" }}</button>
    </inventory-item>
}
"#;
    let mut files = Disk::with_page("use-inventory", main, INVENTORY);
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let button = p.button("Equip");
    assert_eq!(p.page.document().element_by_id("equip-bow"), Some(button));
    p.click("Equip");
    assert!(p.has("Bow 1"), "{}", p.page.snapshot());
    p.click("Hide");
    p.click("Show");
    files.save("main.rnx", &main.replace("+= 1", "+= 2"));
    p.reload();
    assert_eq!(p.button("Equip"), button);
    p.click("Equip");
    assert!(p.has("Bow 3"), "{}", p.page.snapshot());

    // Add a host input and switch the heading to the template's fallback.
    let fallback = main
        .replace("gear={gear}", "gear={gear} title=\"Item\"")
        .replace("<b slot=\"title\">{gear.name} {ui.count}</b>", "");
    let hide = p.button("Hide");
    files.save("main.rnx", &fallback);
    p.reload();
    assert_eq!(p.button("Equip"), button);
    assert_eq!(p.button("Hide"), hide);
    assert!(!p.has("Bow 3"));
    p.click("Equip");
    files.save("main.rnx", main);
    p.reload();
    assert_eq!(p.button("Equip"), button);
    assert_eq!(p.button("Hide"), hide);
    assert!(p.has("Bow 4"), "{}", p.page.snapshot());
}

#[test]
fn bound_component_fields_write_back_before_emitting_and_follow_the_next_view() {
    let mut files = Disk::with_page(
        "editable",
        r#"
pub fn App() {
    let ui = use_state(#{ settings: #{ name: "" }, heard: "" }).value;
    <>
        <x-name bind:value={ui.settings.name} on:change={|| ui.heard = ui.settings.name} />
        <b>Last {ui.heard}</b>
        <button onclick={|| ui.settings.name = "Ada"}>Reset</button>
    </>
}
"#,
        INVENTORY,
    );
    files.save(
        "components.html",
        r#"<template name="x-name"><input id="edit" value="{{value}}" on:edited="{{emit('change')}}"></template>"#,
    );
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let input = p.page.document().element_by_id("edit").unwrap();
    p.page.click(input);
    p.page.type_text("Bow");
    p.follow();
    assert!(p.has("Last Bow"), "{}", p.page.snapshot());
    p.click("Reset");
    assert_eq!(p.page.document().value(input), Some("Ada"));
}

#[test]
fn a_template_can_send_a_record_from_its_own_loop_to_rune() {
    let mut files = Disk::with_page(
        "payload",
        r#"
pub fn App() {
    let ui = use_state(#{ chosen: "None" }).value;
    <>
        <x-pick rows={[#{ name: "Bow", stats: [2] }, #{ name: "Axe", stats: [3] }]}
            on:choose={|row| ui.chosen = row.name + " " + (row.stats[0] + 1).to_string()} />
        <b>{ui.chosen}</b>
    </>
}
"#,
        INVENTORY,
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
    let mut files = Disk::with_page(
        "choice-action",
        r#"
pub fn App() {
    let ui = use_state(#{ ready: false, picked: "" }).value;
    let player = if ui.ready { Some(#{ name: "Ada" }) } else { None };
    <>
        <x-chooser selected={player} guest={#{ name: "Guest" }} on:choose={|name| ui.picked = name} />
        <button onclick={|| ui.ready = !ui.ready}>Toggle</button>
        <b>Picked {ui.picked}</b>
    </>
}
"#,
        INVENTORY,
    );
    files.save("components.html", r#"
        <template name="x-item"><button on:activated="{{emit('pick', player)}}">{{player.name}}</button></template>
        <template name="x-chooser"><x-item player="{{selected ?? guest}}" on:pick="{{emit('choose', $event.name)}}"/></template>
    "#);
    let mut p = files.open();
    assert_eq!(p.ui.problems(), "");
    let button = p.button("Guest");
    for name in ["Guest", "Ada", "Guest", "Ada"] {
        assert_eq!(p.button(name), button);
        p.click(name);
        assert!(p.has(&format!("Picked {name}")), "{}", p.page.snapshot());
        p.click("Toggle");
    }
}

#[test]
fn keyed_rune_calls_keep_their_own_actions_and_nested_slot_content() {
    let main = r#"
pub fn App() {
    let ui = use_state(#{ flipped: false, picked: "None" }).value;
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
    let mut files = Disk::with_page("keyed-calls", main, INVENTORY);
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
    let a = p.button("A");
    assert!(p.has("A 3"), "{}", p.page.snapshot());
    p.click("Reverse");
    assert_eq!(p.button("A"), a);
    p.click("A");
    assert!(p.has("Picked A"), "{}", p.page.snapshot());
    p.click("B");
    assert!(p.has("Picked B") && !p.has("Picked A"), "{}", p.page.snapshot());
}

#[test]
fn optional_inputs_use_defaults_without_replacing_false_zero_or_empty_text() {
    let mut files = Disk::with_page(
        "defaults",
        r#"
pub fn App() {
    let ui = use_state(#{}).value;
    <>
        <x-card />
        <x-card title="" level={0} showHealth={false} />
        <x-card title={()} level={3} />
    </>
}
"#,
        INVENTORY,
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
pub fn App() {
    let ui = use_state(#{ n: 0 }).value;
    <x-card count={ui.n} on:add={|| ui.n += 1} />
}
"#;
    let mut files = Disk::with_page("required-warning", main, INVENTORY);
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
    p.reload();
    let problems = p.ui.problems();
    assert!(
        problems.contains("ui/main.rnx:4:5: warning[missing-component-input]") && problems.contains("`title`"),
        "{problems}"
    );
    assert_eq!(problems.matches("warning[").count(), 1);
    let node = p.button("More 0");
    p.page.click(node);
    p.step();
    assert!(p.has("More 1"), "{}", p.page.snapshot());
    files.save(
        "main.rnx",
        &main.replace("count={ui.n}", "count={ui.n} title=\"Ready\""),
    );
    p.reload();
    assert_eq!(p.ui.problems(), "");
    p.click("More 1");
}

#[test]
fn missing_fields_follow_the_current_value_without_blocking_a_click() {
    let main = r#"
pub fn App() {
    let ui = use_state(#{ ready: false }).value;
    let player = if ui.ready { #{ name: "Ada" } } else { #{ level: 1 } };
    <x-card player={player} on:load={|| ui.ready = !ui.ready} />
}
"#;
    let mut files = Disk::with_page("missing-player-name", main, INVENTORY);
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
    let button = p.button("Load");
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
pub fn App() {
    let ui = use_state(#{ open: false }).value;
    if ui.open { <inventory-item on:equpi={|| 0} /> } else { <p>Home</p> }
}
"#;
    let p = Disk::with_page("inactive-listener", main, INVENTORY).open();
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
        let main = format!("// One\npub fn App() {{ {call} }}");
        let p = Disk::with_page(name, &main, INVENTORY).open();
        let message = p.ui.problems();
        assert!(
            message.contains(problem) && message.contains("ui/main.rnx:2:"),
            "{message}"
        );
    }
}
