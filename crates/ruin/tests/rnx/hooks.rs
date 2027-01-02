//! What a component remembers, and what it does once it's on the page.

use crate::{assert_said, play, problems_of};

#[test]
fn each_of_a_component_has_a_state_of_its_own() {
    let mut p = play(
        r#"
pub fn App() { <><Counter name="A"/><Counter name="B"/></> }
fn Counter({ name }) {
    let n = use_state(0);
    <button onclick={|| n.value += 1}>{name} {n.value}</button>
}
"#,
    );
    p.click("A 0");
    p.click("A 1");
    p.click("B 0");
    p.shows("A 2");
    p.shows("B 1");
}

#[test]
fn state_follows_its_key_and_goes_with_its_component() {
    let mut p = play(
        r#"
pub fn App() {
    let names = use_state(["A", "B"]);
    <>
        <button onclick={|| names.value = names.value.iter().rev().collect::<Vec>()}>Turn</button>
        <button onclick={|| names.value = ["B"]}>Less</button>
        <button onclick={|| names.value = ["A", "B"]}>More</button>
        {for name in names.value { <Counter key={name} name={name}/> }}
    </>
}
fn Counter({ name }) {
    let n = use_state(0);
    <button onclick={|| n.value += 1}>{name} {n.value}</button>
}
"#,
    );
    p.click("A 0");
    p.click("B 0");
    p.click("B 1");
    p.click("Turn");
    p.shows("A 1");
    p.shows("B 2");
    p.click("Less");
    p.click("More");
    p.shows("A 0");
    p.shows("B 2");
}

#[test]
fn a_state_has_ways_to_change() {
    let mut p = play(
        r#"
pub fn App() {
    let n = use_state(|| 1);
    let open = use_state(false);
    let list = use_state([]);
    <>
        <p>{n.value} {if open.value { "open" } else { "shut" }} {list.value.len()}</p>
        <button onclick={|| n.set(5)}>Set</button>
        <button onclick={|| n.update(|n| n * 2)}>Update</button>
        <button onclick={|| open.toggle()}>Toggle</button>
        <button onclick={|| list.value.push(1)}>Push</button>
    </>
}
"#,
    );
    p.shows("1 shut 0");
    p.click("Set");
    p.click("Update");
    p.click("Toggle");
    p.click("Push");
    p.shows("10 open 1");
}

#[test]
fn a_hook_in_a_condition_keeps_to_itself() {
    let mut p = play(
        r#"
pub fn App() {
    let first = use_state(true);
    if first.value {
        let a = use_state("a");
        return <button onclick={|| first.value = false}>{a.value}</button>;
    }
    let b = use_state("b");
    <button onclick={|| first.value = true}>{b.value}</button>
}
"#,
    );
    p.click("a");
    p.click("b");
    p.button("a");
}

const EFFECTS: &str = r#"
pub fn App() {
    let log = use_state([]);
    let n = use_state(0);
    let shown = use_state(true);
    <>
        <p id="log">{log.value.iter().map(|x| `${x} `)}</p>
        <button onclick={|| n.value += 1}>Add</button>
        <button onclick={|| n.value += 0}>Same</button>
        <button onclick={|| shown.toggle()}>Show</button>
        {if shown.value { <Timer log={log} n={n.value}/> }}
    </>
}
fn Timer({ log, n }) {
    use_effect(|| {
        log.value.push(`on${n}`);
        log.set(log.value);
        || { log.value.push(`off${n}`); log.set(log.value); }
    }, [n]);
}
"#;

#[test]
fn an_effect_runs_when_what_it_depends_on_changes_and_ends_what_it_began() {
    let mut p = play(EFFECTS);
    assert_eq!(p.text("log").trim(), "on0");
    p.click("Same");
    assert_eq!(p.text("log").trim(), "on0");
    p.click("Add");
    assert_eq!(p.text("log").trim(), "on0 off0 on1");
    p.click("Show");
    assert_eq!(p.text("log").trim(), "on0 off0 on1 off1");
}

#[test]
fn an_effect_without_an_end_is_told_of() {
    let said = problems_of(
        "pub fn App() {\n    let n = use_state(0);\n    use_effect(|| n.value += 1);\n    <p>{n.value}</p>\n}",
    );
    assert_said(&said, "ui/main.rnx:1:7: error[effect]", "use_effect");
}

#[test]
fn what_is_worked_out_is_kept_until_it_depends_on_something_else() {
    let mut p = play(
        r#"
pub fn App() {
    let times = use_ref(0);
    let n = use_state(1);
    let other = use_state(0);
    let double = use_memo(|| { times.current += 1; n.value * 2 }, [n.value]);
    <>
        <p>{double} {times.current} {other.value}</p>
        <button onclick={|| n.value += 1}>Add</button>
        <button onclick={|| other.value += 1}>Other</button>
    </>
}
"#,
    );
    p.shows("2 1 0");
    p.click("Other");
    p.shows("2 1 1");
    p.click("Add");
    p.shows("4 2 1");
}

#[test]
fn a_context_reaches_what_is_deep_in_it() {
    let mut p = play(
        r#"
pub fn App() {
    let dark = use_state(false);
    <Provide theme={if dark.value { "dark" } else { "light" }} by="App">
        <button onclick={|| dark.toggle()}>Turn</button>
        <Middle/>
        <Provide theme="red"><Leaf id="inner"/></Provide>
    </Provide>
}
fn Middle() { <div><Leaf id="outer"/></div> }
fn Leaf({ id }) { <p id={id}>{use_context("theme")} {use_context("by")} {use_context("none", "else")}</p> }
"#,
    );
    assert_eq!(p.text("outer"), "light App else");
    assert_eq!(p.text("inner"), "red App else");
    p.click("Turn");
    assert_eq!(p.text("outer"), "dark App else");
}

#[test]
fn a_context_that_nothing_gives_is_told_of() {
    let said = problems_of("pub fn App() {\n    let t = use_context(\"theme\");\n    <p>{t}</p>\n}");
    assert_said(&said, "ui/main.rnx:", "isn't in a `<Provide theme={…}>`");
}

#[test]
fn a_hook_outside_a_component_is_told_of() {
    let mut p = play("pub fn App() { <button onclick={|| { use_state(1); }}>Go</button> }");
    let said = p.click_wrong("Go");
    assert_said(&said, "ui/main.rnx:1:", "use_state");
}

#[test]
fn a_hook_of_ones_own_keeps_to_the_component_that_calls_it() {
    let mut p = play(
        r#"
pub fn App() { <><A name="x"/><A name="y"/></> }
fn use_counter(start) {
    let n = use_state(start);
    #{ n: n.value, add: || n.value += 1 }
}
fn A({ name }) {
    let a = use_counter(1);
    let b = use_counter(10);
    <p>
        <button onclick={a.add}>{name}a{a.n}</button>
        <button onclick={b.add}>{name}b{b.n}</button>
    </p>
}
"#,
    );
    p.click("xb10");
    for button in ["xa1", "xb11", "ya1", "yb10"] {
        p.button(button);
    }
}
