//! What a component says its props are, and what's told of one that isn't that.

use ruin::rnx::{App, Files};

use crate::{Player, app, assert_said, play, problems_of};

/// An app of a page and `ui/parts.rnx`.
fn with_parts(main: &str, parts: &str) -> App {
    App::new(Files::new("ui/main.rnx", main).with("ui/parts.rnx", parts)).overlay(false)
}

/// What's said of `<A {given} />`, whose props are `props`, when it's known before anything runs and when it isn't.
#[track_caller]
fn wrong(types: &str, props: &str, given: &str, message: &str) {
    for hidden in ["", "let given = || "] {
        let (name, literal) = given.split_once('=').unwrap();
        let literal = literal.trim_start_matches('{').trim_end_matches('}');
        let call = if hidden.is_empty() {
            format!("<A {given}/>")
        } else {
            format!("let given = || {literal}; <A {name}={{given()}}/>")
        };
        let said = problems_of(&format!(
            "{types}\nfn A({props}) {{ <p>a</p> }}\npub fn App() {{ {call} }}"
        ));
        assert_said(&said, "ui/main.rnx:3:", message);
    }
}

#[test]
fn a_prop_can_be_one_of_a_few_texts() {
    let p = play(
        r#"
/// How big it's drawn.
type Size = "small" | "large";

pub fn App() {
    <>
        <A size="small"/>
        <A size={["large"][0]} columns={2}/>
    </>
}

fn A({ size: Size, columns: 1 | 2 | "auto" = "auto" }) { <p>{size} {columns}</p> }
"#,
    );
    p.shows("small auto");
    p.shows("large 2");
    let size = "{ size: \"small\" | \"large\" }";
    wrong(
        "",
        size,
        "size=\"smal\"",
        "`size` of `<A>` is `\"small\"` or `\"large\"`, and not `\"smal\"`: did you mean `\"small\"`?",
    );
    wrong("", size, "size={3}", "is `\"small\"` or `\"large\"`, and not `3`");
    wrong(
        "type Size = \"small\" | \"large\";",
        "{ size: Size }",
        "size=\"larg\"",
        "did you mean `\"large\"`?",
    );
    wrong(
        "",
        "{ columns: 1 | 2 | \"auto\" }",
        "columns={3}",
        "is `1`, `2` or `\"auto\"`, and not `3`",
    );
    wrong(
        "",
        "{ of: String | i64 }",
        "of={true}",
        "is a `String` or an `i64`, and not `true`",
    );
}

#[test]
fn a_mistake_in_a_prop_points_at_the_prop() {
    let said = problems_of(
        "fn A({ size: \"s\" | \"m\" }) { <p>{size}</p> }\npub fn App() {\n    <A key=\"a\" size=\"x\"/>\n}",
    );
    assert_said(&said, "ui/main.rnx:3:16", "not `\"x\"`");
    assert!(said.contains("^^^^^^^^"), "{said}");
}

#[test]
fn a_default_is_what_its_prop_says() {
    let said = problems_of("pub fn App() { <A/> }\nfn A({ size: \"s\" | \"m\" = \"x\" }) { <p>{size}</p> }");
    assert_said(
        &said,
        "ui/main.rnx:2:26",
        "`size` of `<A>` is `\"s\"` or `\"m\"`, and not `\"x\"`",
    );
}

#[test]
fn an_object_has_the_fields_it_says() {
    let boat = "type Boat = {\n    name: String,\n    crew?: Vec<{ name: String, age: i64 }>\n    speed: f64;\n};\n";
    let of = |given: &str| {
        problems_of(&format!(
            "{boat}fn A({{ boat: Boat }}) {{ <p>{{boat.name}}</p> }}\npub fn App() {{ <A boat={{{given}}}/> }}"
        ))
    };
    assert_eq!(of("#{ name: \"Tern\", speed: 3, more: true }"), "");
    assert_eq!(
        of("#{ name: \"Tern\", speed: 3.5, crew: [#{ name: \"Ada\", age: 36 }] }"),
        ""
    );
    assert_eq!(of("#{ name: \"Tern\", speed: 3.5, crew: None }"), "");
    for (given, message) in [
        ("#{ speed: 3.0 }", "`boat` of `<A>` needs `name`, which is a `String`"),
        ("#{ name: 3, speed: 3.0 }", "`boat.name` of `<A>` is a `String`"),
        (
            "#{ name: \"T\", speed: 1.0, crew: [#{ name: \"Ada\", age: 36 }, #{ name: \"Bo\", age: \"4\" }] }",
            "`boat.crew[1].age` of `<A>` is an `i64`, and not `\"4\"`",
        ),
        ("\"Tern\"", "`boat` of `<A>` is a `Boat`, and not `\"Tern\"`"),
    ] {
        assert_said(&of(given), "ui/main.rnx:7:", message);
    }
}

#[test]
fn a_kind_says_which_object_is_meant() {
    let text = |place: &str| {
        format!(
            "type Place = {{ kind: \"buoy\", light: bool }} | {{ kind: \"wreck\", depth: i64 }};
fn A({{ place: Place }}) {{ <p>{{place.kind}}</p> }}
pub fn App() {{ <A place={{{place}}}/> }}"
        )
    };
    play(&text("#{ kind: \"wreck\", depth: 4 }")).shows("wreck");
    let said = problems_of(&text("#{ kind: \"wreck\", light: true }"));
    assert_said(
        &said,
        "ui/main.rnx:3:",
        "`place` of `<A>` needs `depth`, which is an `i64`",
    );
    let said = problems_of(&text("#{ kind: \"reef\" }"));
    assert_said(&said, "ui/main.rnx:3:", "`place` of `<A>` is an object");
}

#[test]
fn a_type_can_hold_itself() {
    let text = |leaf: &str| {
        format!(
            "type Tree = {{ name: String, of?: Vec<Tree> }};
fn A({{ tree: Tree }}) {{ <li>{{tree.name}}</li> }}
pub fn App() {{ <A tree={{#{{ name: \"a\", of: [#{{ name: \"b\", of: [{leaf}] }}] }}}}/> }}"
        )
    };
    play(&text("#{ name: \"c\" }")).shows("a");
    let said = problems_of(&text("#{ nam: \"c\" }"));
    assert_said(&said, "ui/main.rnx:3:", "`tree.of[0].of[0]` of `<A>` needs `name`");
    // What's only itself is anything.
    play("type A = B;\ntype B = A;\nfn C({ a: A }) { <p>{a}</p> }\npub fn App() { <C a=\"x\"/> }").shows("x");
}

#[test]
fn all_the_props_can_have_their_type_in_one_place() {
    let text = |call: &str| {
        format!(
            "type BoatProps = {{ name: String, docked?: bool, size?: \"s\" | \"m\" }};
fn Boat({{ name, docked = false, size }}: BoatProps) {{ <p>{{name}} {{`${{docked}}`}} {{size.unwrap_or(\"none\")}}</p> }}
fn Whole(props: BoatProps) {{ <p>{{props.name}} {{`${{props.docked.is_none()}}`}}</p> }}
pub fn App() {{ {call} }}"
        )
    };
    play(&text("<Boat name=\"Tern\"/>")).shows("Tern false none");
    play(&text("<Boat name=\"Tern\" docked size=\"m\"/>")).shows("Tern true m");
    play(&text("<Whole name=\"Tern\"/>")).shows("Tern true");
    for (call, message) in [
        ("<Boat/>", "`<Boat>` needs `name`"),
        ("<Whole/>", "`<Whole>` needs `name`"),
        (
            "<Boat name=\"T\" size=\"x\"/>",
            "`size` of `<Boat>` is `\"s\"` or `\"m\"`",
        ),
        ("<Whole name=\"T\" siz=\"s\"/>", "no prop `siz`: did you mean `size`?"),
    ] {
        assert_said(&problems_of(&text(call)), "ui/main.rnx:4:", message);
    }
    // One that the component leaves out may be given, and is no mistake.
    play("type P = { a: String, b?: i64 };\nfn A({ a }: P) { <p>{a}</p> }\npub fn App() { <A a=\"x\" b={3}/> }")
        .shows("x");
    let said =
        problems_of("type P = { name: String };\nfn A({ nam }: P) { <p>{nam}</p> }\npub fn App() { <A name=\"x\"/> }");
    assert_said(&said, "ui/main.rnx:2:15", "this type has no `nam`");
    assert!(said.contains("did you mean `name`?"), "{said}");
    let said = problems_of("type P = \"a\" | \"b\";\nfn A({ a }: P) { <p>{a}</p> }\npub fn App() { <A a=\"x\"/> }");
    assert_said(&said, "ui/main.rnx:2:13", "a component's props are an object");
}

#[test]
fn a_type_can_come_from_another_file() {
    let parts = "pub type Size = \"small\" | \"large\";\npub fn Dot({ size: Size }) { <i>{size}</i> }";
    for uses in [
        "use parts::{Size, Dot};",
        "use parts::Dot; use parts::Size;",
        "use parts::*;",
        "use parts::{Size as S, Dot};",
    ] {
        let name = if uses.contains(" as ") { "S" } else { "Size" };
        let text = |size: &str| {
            format!(
                "mod parts;\n{uses}\npub fn App() {{ <A size=\"{size}\"/> }}\nfn A({{ size: {name} }}) {{ <Dot size={{size}}/> }}"
            )
        };
        Player::new(with_parts(&text("small"), parts)).shows("small");
        let said = Player::new(with_parts(&text("big"), parts)).ui.problems().to_owned();
        assert_said(
            &said,
            "ui/main.rnx:3:",
            "`size` of `<A>` is `\"small\"` or `\"large\"`, and not `\"big\"`",
        );
    }
}

#[test]
fn a_type_that_is_written_wrong_is_told_of() {
    for (of, message, help) in [
        ("string", "there's no type `string`", "`String`"),
        ("number", "there's no type `number`", "`f64`"),
        ("boolean", "there's no type `boolean`", "`bool`"),
        ("any", "there's no type `any`", "leave the type out"),
        ("String | null", "there's no type `null`", "`?` after its name"),
        ("String[]", "a list isn't written with `[]`", "`Vec<String>`"),
        ("Array<i64>", "there's no type `Array`", "`Vec<i64>`"),
        ("Option<i64>", "what can be left out has a `?`", "`name?: i64`"),
        ("() => String", "`(` starts no type here", "`Fn`"),
        ("{ a: i64 b }", "a `,` or the `}` of the type comes here", ""),
        ("\"a\" | ", "a type comes here", ""),
    ] {
        for text in [
            format!("type T = {of};\npub fn App() {{}}"),
            format!("fn A({{ a: {of} }}) {{}}\npub fn App() {{}}"),
        ] {
            if text.starts_with("fn") && of.starts_with('{') {
                continue;
            }
            let said = problems_of(&text);
            assert_said(&said, "ui/main.rnx:1:", message);
            assert!(said.contains(help), "{said}");
        }
    }
    let said = problems_of("type T = i64;\ntype T = bool;\npub fn App() {}");
    assert_said(&said, "ui/main.rnx:2:6", "`T` is a type already");
    let said = problems_of("type List<T> = Vec<T>;\npub fn App() {}");
    assert_said(&said, "ui/main.rnx:1:6", "a type here has no others in it");
    let said = problems_of("interface Boat {\n    name: string;\n}\npub fn App() {}");
    assert_said(&said, "ui/main.rnx:1:1", "`interface`");
    assert!(said.contains("type Boat = {"), "{said}");
}

#[test]
fn type_is_still_a_name_elsewhere() {
    play("pub fn App() { let t = #{ type: \"button\" }; <button type={t.type}>Go</button> }").shows("Go");
    Player::new(app("pub fn App() { <input type=\"checkbox\"/> }"));
}
