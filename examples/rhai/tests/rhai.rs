//! The Rhai runtime on pages, driven as a host drives them: input, then the scripts, then the update.

use std::path::Path;

use ruin::document::{Document, FocusFrom, Input, Key, User, Viewport};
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
fn elements_that_are_gone_are_errors() {
    let html = "<p id=out>-</p><script type=text/rhai>set_text(12345678, \"x\");</script>";
    let (_doc, mut s) = start(html);
    let problems = s.take_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].message.contains("no element"), "{problems:?}");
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
    assert_eq!(text(&doc, "clock"), "0.7 s");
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
