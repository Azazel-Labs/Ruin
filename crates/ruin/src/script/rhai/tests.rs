use std::path::Path;

use super::super::tests::{page, press, text};
use super::super::{BlockKey, Scripts, Value};
use super::Rhai;
use crate::document::Document;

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
