//! The Rhai runtime on pages, driven as a host drives them: input, then the scripts, then the update.

use std::path::Path;

use ruin::document::{Document, FocusFrom, Input, Key, NodeId, User, Viewport};
use ruin::script::{BlockKey, Scripts, Value};
use ruin_rhai::Rhai;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("page.html", html);
    doc.update(VIEW);
    doc
}

fn text(doc: &Document, id: &str) -> String {
    let n = doc.element_by_id(id).unwrap();
    doc.tree()
        .descendants(n)
        .filter_map(|c| doc.tree().get(c)?.text())
        .collect()
}

/// Presses `id` with Enter, gives the frame's events to the scripts, and updates.
fn press(doc: &mut Document, scripts: &mut Scripts, id: &str) {
    let b = doc.element_by_id(id).unwrap();
    press_node(doc, scripts, b);
}

fn press_node(doc: &mut Document, scripts: &mut Scripts, b: NodeId) {
    doc.focus(User::FIRST, Some(b), FocusFrom::Keyboard);
    for down in [true, false] {
        doc.input(
            User::FIRST,
            Input::Nav {
                key: Key::Enter,
                down,
                shift: false,
            },
        );
    }
    scripts.dispatch(doc);
    doc.update(VIEW);
}

const COUNTER: &str = "<button id=go>Go</button><p id=out>-</p>
<script type=text/rhai id=hud>
state.count = state.count ?? 0;
set_text(by_id(\"out\"), `${state.count}`);
on(by_id(\"go\"), \"activated\", |e| {
    state.count += 1;
    set_text(by_id(\"out\"), `${state.count} ${e.kind}`);
});
</script>";

fn start(html: &str) -> (Document, Scripts) {
    let mut doc = page(html);
    let mut scripts = Scripts::new();
    scripts.register(&["text/rhai"], Rhai::new());
    scripts.start(&mut doc, Path::new("."));
    (doc, scripts)
}

#[test]
fn a_block_changes_the_page_and_handles_events() {
    let (mut doc, mut s) = start(COUNTER);
    assert_eq!(s.take_problems(), []);
    assert_eq!(text(&doc, "out"), "0");
    press(&mut doc, &mut s, "go");
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "2 activated");
}

#[test]
fn a_reload_keeps_state_and_swaps_the_handlers() {
    let (mut doc, mut s) = start(COUNTER);
    press(&mut doc, &mut s, "go");
    let key = BlockKey::Id("hud".into());
    let new =
        "on(by_id(\"go\"), \"activated\", || { state.count += 10; set_text(by_id(\"out\"), `${state.count}`); });";
    assert!(s.reload(&mut doc, &key, new));
    assert_eq!(s.take_problems(), []);
    assert_eq!(s.listener_count(), 1);
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "11");
}

#[test]
fn code_that_does_not_compile_keeps_the_old_running_and_says_where() {
    let (mut doc, mut s) = start(COUNTER);
    let key = BlockKey::Id("hud".into());
    s.reload(&mut doc, &key, "let a = 1;\nlet = ;");
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].line, Some(2));
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "1 activated");
}

#[test]
fn an_error_in_a_handler_is_a_problem_and_the_block_keeps_running() {
    let html = "<button id=go>Go</button><p id=out>-</p><script type=text/rhai>
let n = 0;
on(by_id(\"go\"), \"activated\", || { n += 1; if n == 1 { throw \"first\"; } set_text(by_id(\"out\"), `${n}`); });
</script>";
    let (mut doc, mut s) = start(html);
    press(&mut doc, &mut s, "go");
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].code, "script-error");
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "2");
}

#[test]
fn a_budget_stops_code_that_runs_forever() {
    let mut doc = page("<p id=out>-</p><script type=text/rhai>loop { }</script>");
    let mut s = Scripts::new();
    let mut rhai = Rhai::new();
    rhai.set_max_operations(10_000);
    s.register(&["text/rhai"], rhai);
    s.start(&mut doc, Path::new("."));
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].message.contains("operations"), "{problems:?}");
}

#[test]
fn frames_tick_and_print_goes_to_the_output() {
    let html = "<p id=out>-</p><script type=text/rhai>
let t = 0.0;
each_frame(|dt| { t += dt; set_text(by_id(\"out\"), `${t}`); });
print(\"started\");
</script>";
    let mut doc = page(html);
    let mut s = Scripts::new();
    let rhai = Rhai::new();
    let output = rhai.output();
    s.register(&["text/rhai"], rhai);
    s.start(&mut doc, Path::new("."));
    s.tick(&mut doc, 0.25);
    s.tick(&mut doc, 0.25);
    assert_eq!(text(&doc, "out"), "0.5");
    assert_eq!(*output.borrow(), ["started"]);
}

#[test]
fn state_goes_to_the_game_and_back_as_values() {
    let html = "<p id=out>-</p><script type=text/rhai id=inv>
state.items = state.items ?? [\"sword\"];
state.gold = state.gold ?? 5;
set_text(by_id(\"out\"), `${state.items.len()} ${state.gold}`);
</script>";
    let (mut doc, mut s) = start(html);
    let mut saved = s.save_all();
    let Value::Map(fields) = &mut saved[0].1 else {
        panic!("{saved:?}")
    };
    fields.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        *fields,
        [
            ("gold".to_string(), Value::Num(5.0)),
            ("items".to_string(), Value::List(vec![Value::Str("sword".into())])),
        ]
    );
    // The game's save has more.
    fields[0].1 = Value::Num(40.0);
    fields[1].1 = Value::List(vec![Value::Str("sword".into()), Value::Str("lamp".into())]);
    s.restore_all(&mut doc, saved);
    assert_eq!(text(&doc, "out"), "2 40");
}

#[test]
fn the_sample_page_runs_with_no_problems() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("page");
    let mut doc = Document::open(dir.join("counter.html")).unwrap();
    doc.update(VIEW);
    assert_eq!(doc.diagnostics(), [], "the page checks clean");
    let mut s = Scripts::new();
    s.register(&["text/rhai"], Rhai::new());
    s.start(&mut doc, &dir);
    assert_eq!(s.take_problems(), []);
    press(&mut doc, &mut s, "add");
    s.tick(&mut doc, 0.5);
    s.tick(&mut doc, 0.25);
    assert_eq!(s.take_problems(), []);
    assert_eq!(text(&doc, "count"), "1");
    assert_eq!(text(&doc, "clock"), "0.8 s");
}

#[test]
fn the_shopping_list_shows_what_the_script_has() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("page");
    let mut doc = Document::open(dir.join("shopping.html")).unwrap();
    doc.update(VIEW);
    assert_eq!(doc.diagnostics(), [], "the page checks clean");
    let mut s = Scripts::new();
    s.register(&["text/rhai"], Rhai::new());
    s.start(&mut doc, &dir);
    assert_eq!(s.take_problems(), []);
    let list = |doc: &Document| {
        let main = doc.tree().descendants(doc.tree().root()).filter(|&n| {
            let parent = doc.tree().get(n).and_then(|n| n.parent());
            let tag = |n| doc.tree().element(n).map(|e| doc.atoms().name(e.tag).to_owned());
            tag(n).as_deref() == Some("span") && parent.and_then(tag).as_deref() == Some("shopping-item")
        });
        main.map(|n| {
            let text = doc.tree().descendants(n).filter_map(|n| doc.tree().get(n)?.text());
            text.collect::<String>()
        })
        .collect::<Vec<_>>()
    };
    assert_eq!(list(&doc), ["1. Rope", "1", "2. Lamp oil", "3"]);

    // What's typed is in the script's state when the button is pressed, and the script empties the field.
    let mut add = |name: &str| {
        let field = doc.element_by_id("name").unwrap();
        doc.focus(User::FIRST, Some(field), FocusFrom::Keyboard);
        doc.input(User::FIRST, Input::Text(name));
        s.dispatch(&mut doc);
        doc.update(VIEW);
        press(&mut doc, &mut s, "add");
        assert_eq!(doc.value(field), Some(""));
        list(&doc)
    };
    assert_eq!(add("Map"), ["1. Rope", "1", "2. Lamp oil", "3", "3. Map", "1"]);
    assert_eq!(add("Rope"), ["1. Rope", "2", "2. Lamp oil", "3", "3. Map", "1"]);

    // A row's button gives the handler its place, and the total is the script's function of the whole list.
    let total = |doc: &Document| {
        let shown = doc
            .tree()
            .descendants(doc.tree().root())
            .filter_map(|n| doc.tree().get(n)?.text());
        shown
            .filter(|t| t.ends_with("to buy"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(total(&doc), ["6 things to buy"]);
    let got = doc.tree().descendants(doc.tree().root()).find(|&n| {
        let label = doc
            .tree()
            .element(n)
            .and_then(|e| e.attr(doc.atoms().get("aria-label")?));
        label.is_some_and(|l| &*l.value == "Got Lamp oil")
    });
    press_node(&mut doc, &mut s, got.expect("each row has its button"));
    assert_eq!(list(&doc), ["1. Rope", "2", "2. Map", "1"]);
    assert_eq!(total(&doc), ["3 things to buy"]);

    press(&mut doc, &mut s, "clear");
    assert_eq!(list(&doc), [""; 0]);
    assert_eq!(total(&doc), ["Nothing to buy"]);
    assert_eq!(s.take_problems(), []);
}

/// docs/binding.md's page, with its script instead of the Rust and the C.
#[test]
fn the_binding_guides_shop_runs_from_its_script() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let html = std::fs::read_to_string(root.join("../binding/shop.html")).unwrap();
    let html = html.replace(
        "</body>",
        "<script type=\"text/rhai\" src=\"shop.rhai\"></script></body>",
    );
    let mut doc = Document::from_html("shop.html", &html);
    let mut s = Scripts::new();
    s.register(&["text/rhai"], Rhai::new());
    s.start(&mut doc, &root.join("page"));
    doc.update(VIEW);
    assert_eq!(s.take_problems(), []);
    assert_eq!(
        (text(&doc, "title"), text(&doc, "gold")),
        ("Ada's shop".into(), "You have 25 g".into())
    );
    let tree = doc.tree();
    let buttons = tree.descendants(tree.root()).filter(|&n| {
        tree.element(n).is_some_and(|e| {
            doc.atoms()
                .get("on:activated")
                .is_some_and(|a| e.attr(a).is_some())
        })
    });
    let buttons: Vec<_> = buttons.collect();
    assert_eq!(buttons.len(), 2);
    press_node(&mut doc, &mut s, buttons[0]);
    assert_eq!(s.take_problems(), []);
    assert_eq!(text(&doc, "gold"), "You have 13 g");
}

#[test]
fn a_page_shows_state_as_it_changes_and_across_a_reload() {
    let html = "<button id=go>Go</button><p id=out>{{count}} for {{hero.name}}</p><script type=text/rhai id=hud>
state.count = state.count ?? 1;
state.hero = #{ name: \"Ada\" };
on(by_id(\"go\"), \"activated\", || state.count += 1);
</script>";
    let (mut doc, mut s) = start(html);
    assert_eq!(s.take_problems(), []);
    assert_eq!(text(&doc, "out"), "1 for Ada");
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "2 for Ada");
    let key = BlockKey::Id("hud".into());
    assert!(s.reload(&mut doc, &key, "state.hero = #{ name: \"Bo\" };"));
    assert_eq!(text(&doc, "out"), "2 for Bo");
    assert_eq!(s.take_problems(), []);
}

#[test]
fn markup_calls_the_scripts_functions_and_handlers() {
    let html =
        "<p id=out>{{twice(n)}} {{pick(n)}} {{pick(n, 1)}}</p><button id=go on:activated='{{go(n, 2)}}'>Go</button>
<p id=bad>{{broken(n)}}</p><p>{{state(1)}}</p><script type=text/rhai id=hud>
state.n = 3;
fn twice(n) { n * 2 }
fn pick(n) { `one ${n}` }
fn pick(n, m) { `two ${n + m}` }
fn broken(n) { throw \"no \" + n }
on(\"go\", |n, by| state.n = n * by);
</script>";
    let (mut doc, mut s) = start(html);
    assert_eq!(text(&doc, "out"), "6 one 3 two 4");
    assert_eq!(text(&doc, "bad"), "");
    let problems = s.take_problems();
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems.iter().any(|p| p.message.contains("no 3")), "{problems:?}");
    assert!(problems.iter().any(|p| p.message.contains("`state`")), "{problems:?}");
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "12 one 6 two 7");

    // New code answers what the old code did, without the page changing.
    let key = BlockKey::Id("hud".into());
    let code = "state.n = 1; fn twice(n) { n * 20 } fn pick(n) { n } fn pick(n, m) { m } fn broken(n) { n }";
    assert!(s.reload(&mut doc, &key, code));
    doc.update(VIEW);
    assert_eq!((text(&doc, "out"), text(&doc, "bad")), ("20 1 1".into(), "1".into()));
}

#[test]
fn a_name_the_script_never_sets_is_reported_where_its_read() {
    let html = "<p>{{count}}</p>
<p>{{cuont}}</p><script type=text/rhai>state.count = 1;</script>";
    let (_doc, mut s) = start(html);
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].code, "script-binding");
    assert!(problems[0].message.starts_with("page.html:2:"), "{problems:?}");
    assert!(problems[0].message.contains("`cuont`"), "{problems:?}");
}

#[test]
fn a_block_hears_the_apps_own_events_by_name() {
    let html = "<my-knob id=k></my-knob><p id=out>-</p><script type=text/rhai>
on(by_id(\"k\"), \"knob-change\", |e| set_text(by_id(\"out\"), `${e.kind} ${e.detail}`));
</script>";
    let (mut doc, mut s) = start(html);
    assert_eq!(s.take_problems(), []);
    let knob = doc.element_by_id("k").unwrap();
    assert!(doc.emit(User::FIRST, knob, "knob-change", "0.5"));
    s.dispatch(&mut doc);
    assert_eq!(text(&doc, "out"), "knob-change 0.5");
}

#[test]
fn an_element_has_a_type_of_its_own() {
    let html = "<button id=go title=Go>Go</button><p id=out></p><ul id=shop><li data-key=rope>Rope<li data-key=7>Map</ul>
<script type=text/rhai>
let button = by_id(\"go\");
let out = by_id(\"out\");
on(button, \"activated\", |e| {
    out.text += `${e.node == button} ${e.node != out} ${out == ()}`;
    row(\"shop\", \"rope\").set_text(\"Sold\");
    button.set_class(\"on\", true);
});
out.text = `${button.text} ${button.attr(\"title\")} ${button.has_class(\"on\")} ${button.exists} ${row(\"shop\", 7).text} ${row(\"shop\", \"axe\")};`;
</script>";
    let (mut doc, mut s) = start(html);
    assert_eq!(s.take_problems(), []);
    assert_eq!(text(&doc, "out"), "Go Go false true Map ;");
    press(&mut doc, &mut s, "go");
    assert_eq!(s.take_problems(), []);
    assert_eq!(text(&doc, "out"), "Go Go false true Map ;true true false");
    assert_eq!(text(&doc, "shop"), "SoldMap");
    let go = doc.element_by_id("go").unwrap();
    assert!(doc.element(go).has_class("on"));
}

#[test]
fn an_element_that_was_taken_away_says_so() {
    let html = "<button id=go>Go</button><p id=out>-</p><p id=old>Old</p><script type=text/rhai>
let old = by_id(\"old\");
on(by_id(\"go\"), \"activated\", || { by_id(\"out\").set_text(`${old.exists}`); old.text = \"x\"; });
</script>";
    let (mut doc, mut s) = start(html);
    assert_eq!(s.take_problems(), []);
    let old = doc.element_by_id("old").unwrap();
    doc.remove(old).unwrap();
    press(&mut doc, &mut s, "go");
    assert_eq!(text(&doc, "out"), "false");
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].message.contains("isn't on the page any more"),
        "{problems:?}"
    );
}
