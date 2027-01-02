//! Mistakes in a file: each is told of where it is, and leaves the page as it was.

use ruin::rune::{Any, ContextError, Module};

use crate::{Player, app, assert_said};

/// A type of the app's own.
#[derive(Any)]
struct Game {
    #[rune(get, set)]
    crowns: i64,
}

fn types() -> Result<Module, ContextError> {
    let mut m = Module::with_crate("game")?;
    m.ty::<Game>()?;
    Ok(m)
}

/// What's said of an `App` that shows `body`, which is on line 3.
fn said_of(body: &str) -> String {
    let text = format!("pub fn App({{ game }}) {{\n    let ui = #{{ n: 0 }};\n{body}\n}}\n");
    let app = app(&text).module(types).prop("game", Game { crowns: 3 });
    Player::new(app).ui.problems().to_owned()
}

#[test]
fn a_mistake_is_told_of_where_it_is() {
    let cases = [
        (
            "    <p>one</b>",
            "ui/main.rnx:3:11: error[markup]",
            "`</b>` doesn't close the `<p>` of line 3",
        ),
        (
            "    <p>one</p>\n    <p>two</p>",
            "ui/main.rnx:4:5: error[markup]",
            "put all of them in `<>` and `</>`",
        ),
        (
            "    <p>one</p>\n    {game.crowns}",
            "ui/main.rnx:4:5: error[markup]",
            "code has one element as its value, and this is another after it",
        ),
        (
            "    <p>one</p></b>",
            "ui/main.rnx:3:15: error[markup]",
            "this closes an element that isn't open",
        ),
        (
            "    <div>\n<p>one</p>",
            "ui/main.rnx:3:5: error[markup]",
            "this `<div>` is never closed",
        ),
        (
            "    <p>1 } 2</p>",
            "ui/main.rnx:3:10: error[markup]",
            "this `}` closes nothing",
        ),
        (
            "    <p>\n// one\n</p>",
            "ui/main.rnx:4:1: error[markup]",
            "this comment would be on the page",
        ),
        (
            "    <p onclik={|| 1}/>",
            "ui/main.rnx:3:8: error[markup]",
            "there's no `onclik`",
        ),
        ("    <p>{1 +}</p>", "ui/main.rnx:3:12: error[rune]", "xpected"),
        ("    <p>{nothing(1)}</p>", "ui/main.rnx:3:9: error[rune]", "nothing"),
        (
            "    let a = 1;\n    <p>{a.shout(2)}</p>",
            "ui/main.rnx:4:9: error[rune]",
            "an i64 has no method `shout`",
        ),
        (
            "    <p>{ui.nmae}</p>",
            "ui/main.rnx:3:9: error[rune]",
            "`ui` has no `nmae`",
        ),
        (
            "    <p>{game.gold}</p>",
            "ui/main.rnx:3:9: error[rune]",
            "`game` has no `gold`",
        ),
        (
            "    <p>{game}</p>",
            "ui/main.rnx:3:5: error[rune]",
            "a Game can't be shown in `<p>`",
        ),
        ("    <p id={game}/>", "ui/main.rnx:3:5: error[rune]", "`id` is a text"),
        (
            "    <p onclick={3}/>",
            "ui/main.rnx:3:5: error[rune]",
            "`onclick` is a function, and not an i64",
        ),
        (
            "    loop {}",
            "ui/main.rnx:1:7: error[rune]",
            "is there a loop that doesn't end?",
        ),
        (
            "    1\n}\nmod boats;\nfn a() {",
            "ui/main.rnx:5:1: error[rune]",
            "there's no file `boats.rnx`",
        ),
        (
            "    <p/>\n}\n<style>\n  p { colour: red; }\n</style>\nfn a() {",
            "ui/main.rnx:6:7: error",
            "colour",
        ),
        (
            "    <blink>1</blink>",
            "ui/main.rnx:3:5: warning[unknown-element]",
            "`<blink>`",
        ),
    ];
    for (body, place, message) in cases {
        assert_said(&said_of(body), place, message);
    }
}

#[test]
fn a_handler_that_fails_is_told_of_until_one_goes_well() {
    let main = r#"
pub fn App() {
    let ui = use_state(#{ n: 0 }).value;
    <>
        <button onclick={|| ui.n.shout()}>Shout</button>
        <button onclick={|| Err("it's locked")}>Open</button>
        <button onclick={|one, two| 1}>Two</button>
        <button onclick={|| ui.n += 1}>Add</button>
    </>
}
"#;
    let mut p = Player::new(app(main));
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

#[test]
fn a_tool_is_given_each_mistake_with_its_place() {
    let p = Player::new(app(
        "<style>\n    h1 { colr: red }\n</style>\npub fn App() { <h1>Hi</h1> }\n",
    ));
    let [d] = p.ui.diagnostics() else {
        panic!("{}", p.ui.problems())
    };
    let source = p.ui.sources().get(d.source);
    assert_eq!((d.code, source.line_col(d.span.start)), ("unknown-property", (2, 10)));
    assert_eq!(&*source.name, "ui/main.rnx");
    assert!(d.help.as_ref().is_some_and(|h| h.contains("color")), "{d:?}");
}

#[test]
fn what_javascript_has_is_told_of_with_what_rune_has() {
    for (text, place, message, help) in [
        ("export fn App() { <p/> }", "1:1", "no `export`", "write `pub`"),
        (
            "import { Boat } from './parts';",
            "1:1",
            "no `import`",
            "`use parts::Boat;`",
        ),
        ("function App() { }", "1:1", "no `function`", "write `fn App(…) { … }`"),
        (
            "interface Boat { name: String }",
            "1:1",
            "no `interface`",
            "write `type Boat = {",
        ),
        (
            "pub fn App() { <b onclick={() => go()}/> }",
            "1:31",
            "no `(a) => b`",
            "write `|a| b`",
        ),
        (
            "pub fn App() { <p>{[1].iter().map(x => x + 1)}</p> }",
            "1:37",
            "no `(a) => b`",
            "write `|a| b`",
        ),
        ("pub fn App() { <p>{1 === 1}</p> }", "1:22", "no `===`", "write `==`"),
        ("pub fn App() { if 1 !== 1 { } <p/> }", "1:21", "no `!==`", "write `!=`"),
        ("pub fn App() { let a = null; <p/> }", "1:24", "no `null`", "`()`"),
    ] {
        let said = Player::new(app(text)).ui.problems().to_owned();
        assert_said(&said, &format!("ui/main.rnx:{place}: "), message);
        assert!(said.contains(help), "{said}");
    }
}

#[test]
fn names_that_javascript_has_words_for_are_still_names() {
    let text = "pub fn App() {
    let it = #{ function: 1, null: 2, export: 3, interface: 4 };
    let import = it.function + it.null + it.export;
    let word = match import { 6 => \"six\", n => `${n}` };
    <p>{match (import, 2) { (a, _) => a }} {word}</p>
}";
    crate::play(text).shows("6 six");
}
