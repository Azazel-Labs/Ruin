//! Components written in Rune: their props, what's between their tags, and lists of them.

use ruin::Change;

use crate::{Player, app, assert_said, play, problems_of};

#[test]
fn a_component_has_the_props_it_names() {
    let p = play(
        r#"
pub fn App() {
    <>
        <Boat name="Tern" />
        <Boat name="Knot" docked note="Leaks" />
        <Boat name="Ruff" docked={false} note={()} />
    </>
}

fn Boat({ name: String, docked: bool = false, note?: String }) {
    <p>{name}: {if docked { "docked" } else { "out" }}, {note.unwrap_or("no note")}</p>
}
"#,
    );
    p.shows("Tern: out, no note");
    p.shows("Knot: docked, Leaks");
    p.shows("Ruff: out, no note");
}

#[test]
fn a_component_can_take_its_props_whole() {
    let p = play("pub fn App() { <Boat name=\"Tern\">x</Boat> }\nfn Boat(p) { <p>{p.name} {p.children}</p> }");
    p.shows("Tern x");
}

#[test]
fn a_default_can_use_the_props_before_it() {
    let p = play(
        "pub fn App() { <A first=\"Ada\"/> }\nfn A({ first, whole = `${first} ${[\"L\", \"M\"].len()}` }) { <p>{whole}</p> }",
    );
    p.shows("Ada 2");
}

#[test]
fn what_is_between_the_tags_is_children() {
    let p = play(
        r#"
pub fn App() {
    <Card title="Boats"><b>Tern</b> and {"Knot"}</Card>
}
fn Card({ title, children }) {
    <section><h2>{title}</h2><div id="in">{children}</div></section>
}
"#,
    );
    assert_eq!(p.text("in"), "Tern and Knot");
}

#[test]
fn a_prop_can_be_a_function_that_shows_something() {
    let p = play(
        r#"
pub fn App() {
    <List of={["Tern", "Knot"]} row={|name, i| <li>{i + 1}. {name}</li>} />
}
fn List({ of: Vec<String>, row: Fn }) {
    <ul>{for (i, x) in of.iter().enumerate() { row(x, i) }}</ul>
}
"#,
    );
    p.shows("1. Tern");
    p.shows("2. Knot");
}

#[test]
fn a_spread_gives_each_field_and_later_ones_win() {
    let mut p = play(
        r#"
pub fn App() {
    let n = use_state(0);
    <Press id="a" class="x" {..#{ id: "b", title: "T" }} onclick={|| n.value += 1}>Pressed {n.value}</Press>
}
fn Press({ children, ..rest }) {
    <button class="press" {..rest}>{children}</button>
}
"#,
    );
    let button = p.by_id("b");
    assert_eq!(p.page.document().attr(button, "class"), Some("x"));
    assert_eq!(p.page.document().attr(button, "title"), Some("T"));
    p.click("Pressed 0");
    p.shows("Pressed 1");
}

#[test]
fn classes_and_styles_can_be_lists_and_objects() {
    let p = play(
        r##"
pub fn App() {
    <p id="p" class={["a", #{ b: true, c: false }, if false { "d" }]}
        style={#{ color: "#123456", font_size: "20px", margin: () }}>x</p>
}
"##,
    );
    let node = p.by_id("p");
    let doc = p.page.document();
    assert_eq!(doc.attr(node, "class"), Some("a b"));
    assert_eq!(doc.attr(node, "style"), Some("color: #123456; font-size: 20px"));
}

#[test]
fn what_has_nothing_to_show_shows_nothing() {
    let p = play(
        r#"
pub fn App() {
    <p id="p">{()}{None}{Some("a")}{true}{false}{0}{1.5}{'c'}{[1, [2, ()]]}</p>
}
"#,
    );
    assert_eq!(p.text("p"), "a01.5c12");
}

#[test]
fn an_iterator_is_a_list_too() {
    let p = play(r#"pub fn App() { <p id="p">{[1, 2, 3].iter().map(|n| <b>{n * 2}</b>)}</p> }"#);
    assert_eq!(p.text("p"), "246");
}

#[test]
fn a_component_is_a_value() {
    let p = play(
        r#"
pub fn App() {
    let Chosen = if true { Loud } else { Quiet };
    <Chosen text="hi" />
}
fn Loud({ text }) { <p>{text.to_uppercase()}!</p> }
fn Quiet({ text }) { <p>{text}</p> }
"#,
    );
    p.shows("HI!");
}

#[test]
fn props_that_are_wrong_are_told_of_before_it_runs() {
    let boat = "fn Boat({ name: String, docked = false }) { <p>{name}</p> }";
    for (call, message) in [
        ("<Boat nmae=\"Tern\"/>", "no prop `nmae`: did you mean `name`?"),
        ("<Boat/>", "`name`"),
        ("<Boat name={3}/>", "a `String`"),
        ("<Boat name=\"Tern\">x</Boat>", "takes nothing between its tags"),
        ("if false { <Boat/> }", "`name`"),
    ] {
        let said = problems_of(&format!("{boat}\npub fn App() {{ {call} }}"));
        assert_said(&said, "ui/main.rnx:2:", message);
    }
}

#[test]
fn a_component_that_shows_itself_has_an_end() {
    let said = problems_of("pub fn App() { <App/> }");
    assert_said(&said, "ui/main.rnx:1:", "does it show itself");
}

#[test]
fn what_is_no_component_is_told_of() {
    let said = problems_of("pub fn App() {\n    let Boat = 3;\n    <Boat/>\n}");
    assert_said(&said, "ui/main.rnx:3:5", "`Boat` isn't a component");
}

#[test]
fn a_key_that_two_have_is_told_of() {
    let said = problems_of("pub fn App() { <ul>{for x in [1, 1] { <li key={x}>{x}</li> }}</ul> }");
    assert_said(&said, "ui/main.rnx:1:", "key `1`");
}

#[test]
fn the_app_can_give_another_prop_later() {
    let mut p = Player::new(app("pub fn App({ name }) { <p id=\"name\">{name}</p> }").prop("name", "Ada"));
    assert_eq!(p.ui.set_prop("name", "Ada"), Change::Unchanged);
    assert_eq!(p.ui.set_prop("name", "Grace"), Change::Changed);
    p.follow();
    assert_eq!(p.text("name"), "Grace");
}

#[test]
fn what_is_in_an_option_can_have_its_name() {
    let p = play(
        "pub fn App() {
            let boat = Some(#{ name: \"Tern\", at: None });
            <p id=\"is\">{if let Some(boat) = boat {
                if let Some(at) = boat.at { at } else { `${boat.name} is home` }
            } else {
                \"No boat\"
            }}</p>
        }",
    );
    assert_eq!(p.text("is"), "Tern is home");
}

/// Windows gives a program's main thread 1 MB of stack, where an app may well open its page, and unoptimized code takes the most
/// of it. More than that and the test ends with an overflowed stack.
#[test]
fn a_deep_page_fits_on_the_main_thread_of_windows() {
    let opens = || {
        let app = app("
            fn Deep({ n }) { if n == 0 { <b>end</b> } else { <div><Deep n={n - 1}/></div> } }
            pub fn App() { <Deep n={80}/> }");
        let (doc, ui) = app.open().unwrap();
        assert_eq!(ui.problems(), "");
        assert_eq!(doc.text_content(ui.root()), "end");
    };
    let thread = std::thread::Builder::new().stack_size(1 << 20).spawn(opens);
    thread.unwrap().join().unwrap();
}
