use std::path::{Path, PathBuf};

use super::*;

/// An editor with `files` open, none of which is on disk.
fn editor(files: &[(&str, &str)]) -> Editor {
    let mut editor = Editor::default();
    for (name, text) in files {
        editor.set(&at(name), (*text).to_owned());
    }
    editor
}

fn at(name: &str) -> PathBuf {
    Path::new("nowhere/ui").join(name)
}

/// What's wrong with `files`, as `main.rnx: error `let`: message`.
fn wrong(files: &[(&str, &str)]) -> Vec<String> {
    let mut said = vec![];
    for (path, list) in editor(files).problems(&at(files[0].0)) {
        let name = path.file_name().unwrap().to_str().unwrap();
        let text = files.iter().find(|(n, _)| at(n) == path).unwrap().1;
        said.extend(
            list.iter()
                .map(|t| format!("{name}: {:?} `{}`: {}", t.level, &text[t.span.clone()], t.message)),
        );
    }
    said
}

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/rune/ui/yard.rnx")
}

#[test]
fn the_sample_has_nothing_wrong() {
    let all = Editor::default().problems(&sample());
    assert_eq!(all.len(), 8);
    for (path, list) in all {
        assert_eq!(list, [], "{}", path.display());
    }
}

/// Files beside the main one, for what goes from one to another.
const PARTS: (&str, &str) = (
    "parts.rnx",
    r#"mod deep;
/// A panel.
pub fn Panel({ title, size: Size = "small", wide?, onclose?: Fn, children }) {
    <div class={["panel", #{ wide }]}>{title}{children}</div>
}
/// Adds them.
pub fn add(a, b) { a + b }
pub type Size = "small" | "large";
pub type Boat = { name: String };
fn hidden() { 1 }
"#,
);
const DEEP: (&str, &str) = ("parts/deep.rnx", "pub fn Deep() { <p/> }");

#[test]
fn mistakes_of_every_kind_are_told_at_once_and_where_they_are() {
    let main = r#"
use game::types::Boat;
use game::{sail, Port};
use parts::Nothing;
mod parts;
type Size = "small" | "large";
fn Card({ size: Size = "small", boat: Boat, other }) { <p clas={size} role="buton" hidden>{boat.name}</p> }
pub fn App() {
    <style>
        p { colr: red; color: bleu }
    </style>
    let unused = 3;
    sail(1);
    game::dock();
    missing();
    <main><Card size="smal"/><Card boat={3} siz={1} /><dvi/></main>
}"#;
    let expected = [
        "main.rnx: Unused `Port`: the import `Port` isn't used",
        "main.rnx: Error `parts::Nothing`: `parts` has no `Nothing`",
        "main.rnx: Unused `Nothing`: the import `Nothing` isn't used",
        "main.rnx: Unused `other`: the variable `other` isn't used",
        "main.rnx: Warning `clas`: `clas` isn't an attribute Ruin knows on `<p>`",
        "main.rnx: Warning `buton`: `buton` isn't a role Ruin knows",
        "main.rnx: Error `colr`: `colr` isn't a property Ruin knows",
        "main.rnx: Error `bleu`: `bleu` isn't a valid value for `color`",
        "main.rnx: Unused `unused`: the variable `unused` isn't used",
        "main.rnx: Error `size=\"smal\"`: `size` of `<Card>` is `\"small\"` or `\"large\"`, and not `\"smal\"`: did you mean \
         `\"small\"`?",
        "main.rnx: Error `boat={3}`: `boat` of `<Card>` is a `Boat`, and not an i64",
        "main.rnx: Warning `dvi`: `<dvi>` isn't an element Ruin knows",
    ];
    // What the app gives isn't known here, so `sail`, `game::dock` and `Port` can't be wrong. `missing` is told once what
    // comes before it is right, as Rune stops there.
    assert_eq!(
        wrong(&[("main.rnx", main), ("parts.rnx", "pub fn A() { 1 }")]),
        expected
    );
}

#[test]
fn a_mistake_in_a_line_that_is_being_written_says_what_is_missing() {
    for (code, expected) in [
        (
            "pub fn App() { missing(); <p/> }",
            "Error `missing`: there's no `missing` here",
        ),
        (
            "use game::dock; pub fn App() { dock(); missing() }",
            "Error `missing`: there's no `missing` here",
        ),
        ("pub fn App() { <Panel/> }", "Error `Panel`: there's no `Panel` here"),
        (
            "mod nothere; pub fn App() { 1 }",
            "Error `mod nothere;`: there's no file `nothere.rnx` for this",
        ),
        (
            "pub fn App() { let a = 1; a.foo(; }",
            "Error `}`: `}` doesn't close the `(` of line 1",
        ),
        (
            "pub fn App() { for }",
            "Error `}`: Expected pattern but got `}` delimiter",
        ),
        ("pub fn App() { <p>{x.}</p> }", "Error `.}`: Unsupported field access"),
    ] {
        assert_eq!(
            wrong(&[("main.rnx", code)]),
            [format!("main.rnx: {expected}")],
            "{code}"
        );
    }
    let of_app =
        "use game::Port; pub fn App() { let a = Port::new(1); match a { Port::North => 1, Port::South(x) => x } }";
    assert_eq!(wrong(&[("main.rnx", of_app)]), Vec::<String>::new());
}

/// `files` without the `‸` that's in one of them, and where it was.
fn with_cursor(files: &[(&str, &str)]) -> (Editor, PathBuf, usize) {
    let (name, at_) = files
        .iter()
        .find_map(|(name, text)| Some((*name, text.find('‸')?)))
        .expect("a `‸`");
    let mut editor = Editor::default();
    for (name, text) in files {
        editor.set(&at(name), text.replace('‸', ""));
    }
    (editor, at(name), at_)
}

/// What completion gives at the `‸`, in the order it's shown, with no more than what's typed leaves.
fn completions(files: &[(&str, &str)]) -> Vec<Completion> {
    let (editor, path, at) = with_cursor(files);
    let text = editor.text(&path).unwrap().to_owned();
    let mut all = editor.complete(&path, at);
    all.retain(|c| c.label.starts_with(&text[c.replace.start..at]));
    all.sort_by_key(|c| c.order);
    all
}

/// The labels that completion gives for `code`, which is the main file beside [`PARTS`].
fn labels(code: &str) -> Vec<String> {
    completions(&[("main.rnx", code), PARTS, DEEP])
        .into_iter()
        .map(|c| c.label)
        .collect()
}

/// The main file after the completion called `label` is taken.
fn taken(code: &str, label: &str) -> String {
    let all = completions(&[("main.rnx", code), PARTS, DEEP]);
    let one = all
        .into_iter()
        .find(|c| c.label == label)
        .unwrap_or_else(|| panic!("no {label}: {code}"));
    let edit = Edit {
        span: one.replace,
        text: one.insert,
    };
    edited(&code.replace('‸', ""), [edit].into_iter().chain(one.also).collect())
}

#[test]
fn a_component_of_another_file_comes_with_its_use() {
    for (code, expected) in [
        (
            "mod parts;\npub fn App() { <Pan‸ }",
            "mod parts;\n\nuse parts::Panel;\npub fn App() { <Panel }",
        ),
        (
            "mod parts;\nuse parts::add;\nfn A() { <Pan‸ }",
            "mod parts;\nuse parts::{add, Panel};\nfn A() { <Panel }",
        ),
        (
            "mod parts;\nuse parts::{add};\nfn A() { <b><Pan‸</b> }",
            "mod parts;\nuse parts::{add, Panel};\nfn A() { <b><Panel</b> }",
        ),
        (
            "mod parts;\nuse game::x;\nfn A() { <Pan‸ }",
            "mod parts;\nuse game::x;\nuse parts::Panel;\nfn A() { <Panel }",
        ),
        (
            "mod parts;\nuse parts::Panel;\nfn A() { <Pan‸ }",
            "mod parts;\nuse parts::Panel;\nfn A() { <Panel }",
        ),
        (
            "mod parts;\nuse parts::*;\nfn A() { <Pan‸ }",
            "mod parts;\nuse parts::*;\nfn A() { <Panel }",
        ),
        (
            "mod parts;\nfn A() { <parts::‸ }",
            "mod parts;\nfn A() { <parts::Panel }",
        ),
    ] {
        assert_eq!(taken(code, "Panel"), expected);
    }
    assert_eq!(
        taken("mod parts;\nfn A() { ad‸ }", "add"),
        "mod parts;\n\nuse parts::add;\nfn A() { add($1) }"
    );
    // Another file says `crate::`.
    let code = "fn Deep() { <Pan‸ }";
    let all = completions(&[("parts/deep.rnx", code), ("main.rnx", "mod parts;"), PARTS]);
    assert_eq!(
        all[0].also,
        Some(Edit {
            span: 0..0,
            text: "use crate::parts::Panel;\n\n".into()
        })
    );
}

#[test]
fn a_component_s_props_and_what_they_can_be_are_offered() {
    let of = |inside: &str| format!("mod parts;\nuse parts::Panel;\nfn A() {{ <Panel {inside}></Panel> }}");
    assert_eq!(labels(&of("‸")), ["title", "size", "wide", "onclose", "key"]);
    assert_eq!(labels(&of("wide title=\"a\" ‸")), ["size", "onclose", "key"]);
    assert_eq!(labels(&of("size=‸")), ["\"small\"", "\"large\"", "{…}", "\"…\""]);
    assert_eq!(labels(&of("size=\"‸\"")), ["small", "large"]);
    assert_eq!(labels(&of("size={\"‸\"}")), ["small", "large"]);
    assert_eq!(labels(&of("size={‸}"))[..2], ["\"small\"", "\"large\""]);
    assert_eq!(taken(&of("‸"), "size"), of("size=\"$1\""));
    assert_eq!(taken(&of("‸"), "onclose"), of("onclose={|$1| $2}"));
    assert_eq!(taken(&of("‸"), "title"), of("title={$1}"));
    let equals = "type Size = \"a\" | \"b\"; fn A({ size: Size }) { if size == \"‸\" {} }";
    assert_eq!(labels(equals), ["a", "b"]);
}

#[test]
fn an_element_has_its_attributes_and_a_tag_its_end() {
    let button = labels("fn A() { <button ‸></button> }");
    for name in ["class", "disabled", "onclick", "key", "ref", "aria-label", "role"] {
        assert!(button.iter().any(|l| l == name), "{name}");
    }
    for name in ["href", "viewbox", "cellpadding", "checked"] {
        assert!(!button.iter().any(|l| l == name), "{name}");
    }
    assert_eq!(
        taken("fn A() { <button oncl‸></button> }", "onclick"),
        "fn A() { <button onclick={|| $1}></button> }"
    );
    assert_eq!(
        taken("fn A() { <input oni‸/> }", "oninput"),
        "fn A() { <input oninput={|e| $1}/> }"
    );
    assert_eq!(labels("fn A() { <button type=\"‸\"/> }"), ["button", "submit", "reset"]);
    assert_eq!(
        taken("fn A() { <div><b>x</‸</div> }", "b"),
        "fn A() { <div><b>x</b></div> }"
    );
    assert_eq!(labels("fn A() { <label for=\"‸\"/>; <input id=\"name\"/> }"), ["name"]);
}

#[test]
fn css_has_its_properties_values_variables_and_the_classes_of_the_markup() {
    let of = |css: &str| format!("fn A() {{ <style>.card {{ --gap: 3px; {css} }}</style><p class=\"card big\"/> }}");
    assert_eq!(
        taken(&of("gri‸"), "grid-template-columns"),
        of("grid-template-columns: $1;")
    );
    assert_eq!(labels(&of("display: fl‸")), ["flow-root", "flex", "flow"]);
    assert!(labels(&of("color: re‸")).contains(&"red".to_owned()));
    assert_eq!(labels(&of("width: var(‸")), ["--gap"]);
    let selectors = labels("fn A() { <style>.‸</style><p class=\"card big\"/> }");
    assert_eq!(
        selectors,
        Vec::<String>::new(),
        "only classes that have a rule, after a `.`"
    );
    let classes = ["<p class=\"‸\"/>", "<p class={[\"‸\"]}/>", "<p class=\"a ‸\"/>"];
    for given in classes {
        assert_eq!(
            labels(&format!("fn A() {{ <style>.card {{ color: red }}</style>{given} }}")),
            ["card"],
            "{given}"
        );
    }
}

#[test]
fn a_value_has_what_its_kind_has() {
    let of = |code: &str| labels(&format!("fn A({{ game }}) {{ {code} }}"));
    assert_eq!(of("let n = use_state([1]); n.‸"), ["value", "set", "toggle", "update"]);
    assert_eq!(of("let n = use_state([1]); n.value.pu‸"), ["push"]);
    assert_eq!(of("let n = #{ a: 1, b: \"x\" }; n.‸")[..2], ["a", "b"]);
    assert_eq!(of("<p onclick={|e| e.cu‸}/>"), ["current_target"]);
    // Of what's the app's, it's what the files have of it already.
    assert_eq!(of("game.boats(); let x = game.crowns; game.‸"), ["boats", "crowns"]);
    assert_eq!(
        of("let name = 3; let f = |event| { ‸ };")[..3],
        ["event", "name", "game"]
    );
    for nothing in ["let ‸", "<p>hi ‸</p>", "1‸", "// a ‸", "\"a ‸\"", "for ‸"] {
        assert_eq!(of(nothing), Vec::<String>::new(), "{nothing}");
    }
}

#[test]
fn a_file_has_its_modules_types_and_what_starts_an_item() {
    assert_eq!(labels("‸"), ["component", "pub", "fn", "type", "use", "mod", "const"]);
    assert_eq!(labels("mod parts;\nuse ‸"), ["parts"]);
    assert_eq!(
        labels("mod parts;\nuse parts::{Panel, ‸}"),
        ["deep", "Panel", "add", "Size", "Boat"]
    );
    assert_eq!(
        labels("mod parts;\nfn A() { parts::‸ }"),
        ["deep", "Panel", "add", "Size", "Boat"]
    );
    assert_eq!(labels("type Size = S‸"), ["String"]);
    assert_eq!(labels("mod parts;\nfn A({ a: S‸ }) { }"), ["String", "Size"]);
    assert_eq!(labels("fn A({ ‸ }) { }"), Vec::<String>::new());
}

/// `text` with `edits` made in it.
fn edited(text: &str, mut edits: Vec<Edit>) -> String {
    edits.sort_by_key(|e| std::cmp::Reverse(e.span.start));
    let mut text = text.to_owned();
    edits.into_iter().for_each(|e| text.replace_range(e.span, &e.text));
    text
}

/// What's said at the `‸` of `code`, which is the main file beside [`PARTS`].
fn hover(code: &str) -> String {
    let (editor, path, at) = with_cursor(&[("main.rnx", code), PARTS, DEEP]);
    editor.hover(&path, at).map_or(String::new(), |h| {
        h.text
            .replace("```rnx\n", "")
            .replace("\n```", "")
            .replace("\n\n", " / ")
    })
}

#[test]
fn a_name_says_what_it_is() {
    let panel = "fn Panel({ title, size: Size = \"small\", wide?, onclose?: Fn, children }) / A panel.";
    for (code, expected) in [
        ("mod parts;\nuse parts::Pa‸nel;", panel),
        ("mod parts;\nuse parts::Panel as P;\nfn A() { <‸P/> }", panel),
        ("mod parts;\nfn A() { <parts::Pan‸el/> }", panel),
        ("mod par‸ts;", "mod parts / `parts.rnx`"),
        (
            "mod parts;\nuse parts::Panel;\nfn A() { <Panel si‸ze=\"small\"/> }",
            "size?: Size = \"small\" / A prop of `<Panel>`. One of `\"small\"`, `\"large\"`.",
        ),
        (
            "mod parts;\nuse parts::add;\nfn A() { ad‸d(1, 2) }",
            "fn add(a, b) / Adds them.",
        ),
        (
            "mod parts;\nuse parts::Boat;\nfn A({ boat: Boat }) { boat.na‸me }",
            "name: String",
        ),
        ("fn A() { let n = use_state(0); n‸.value }", "let n: State<i64>"),
        (
            "fn A() { let n = use_state(0); n.val‸ue }",
            "value: i64 / What it is now. Giving it another shows the component again.",
        ),
        ("fn A() { for boat in [1] { bo‸at } }", "let boat: i64"),
        (
            "fn A() { \"abc\".spl‸it(\"b\") }",
            "split(at) / The parts between each `at`.",
        ),
        (
            "fn A() { <style>p { col‸or: blue }</style><p/> }",
            "`color: <color>` / What's in the element has it too.",
        ),
        (
            "fn A() { <style>.a { --b: 2px; margin: var(--‸b) }</style><p/> }",
            "- `--b: 2px`",
        ),
        ("fn A() { <style>.a b { top: 0 }</style><p class=\"‸a\"/> }", "- `.a b`"),
        (
            "fn A() { <p class=\"‸a\"/> }",
            "No rule of the files and pages here has this class.",
        ),
        (
            "use game::sail;\nfn A() { sa‸il() }",
            "game::sail / The app gives this.",
        ),
        ("fn A() { le‸t a = 1; a }", ""),
    ] {
        assert_eq!(hover(code), expected, "{code}");
    }
}

/// The main file and `parts.rnx`, after what's at the `‸` of `code` is called `new`. Nothing for one that stays the same.
fn renamed(code: &str, new: &str) -> Result<[String; 2], String> {
    let (editor, path, here) = with_cursor(&[("main.rnx", code), PARTS, DEEP]);
    let edits = editor.rename(&path, here, new)?;
    Ok(["main.rnx", "parts.rnx"].map(|name| {
        let of: Vec<_> = edits
            .iter()
            .filter(|(p, _)| *p == at(name))
            .map(|(_, e)| e.clone())
            .collect();
        if of.is_empty() {
            String::new()
        } else {
            edited(&editor.text(&at(name)).unwrap(), of)
        }
    }))
}

#[test]
fn a_new_name_goes_everywhere_the_old_one_was() {
    let parts = |from: &str, to: &str| PARTS.1.replace(from, to);
    let of = |code: &str| format!("mod parts;\nuse parts::Panel;\n{code}");
    let found = renamed(&of("fn A() { <Pan‸el title=\"Panel\"></Panel> }"), "Box").unwrap();
    assert_eq!(
        found[0],
        "mod parts;\nuse parts::Box;\nfn A() { <Box title=\"Panel\"></Box> }"
    );
    assert_eq!(found[1], parts("fn Panel", "fn Box"));
    // A prop is a name in the component too, where `#{ wide }` is its name and its value.
    let found = renamed(&of("fn A() { let wide = 1; <Panel wi‸de={wide}/> }"), "broad").unwrap();
    assert_eq!(found[0], of("fn A() { let wide = 1; <Panel broad={wide}/> }"));
    assert_eq!(
        found[1],
        parts("wide?", "broad?").replace("#{ wide }", "#{ wide: broad }")
    );
    // What a file calls it is that file's.
    let found = renamed("mod parts;\nuse parts::Panel as P;\nfn A() { <‸P></P> }", "Q").unwrap();
    assert_eq!(found, ["mod parts;\nuse parts::Panel as Q;\nfn A() { <Q></Q> }", ""]);
    // Only the variable that's meant
    let found = renamed("fn A() { let it = 3; let f = |it| it; f(i‸t, `${it}`, #{ it }); }", "a").unwrap();
    assert_eq!(
        found[0],
        "fn A() { let a = 3; let f = |it| it; f(a, `${a}`, #{ it: a }); }"
    );
}

#[test]
fn a_class_of_a_component_s_own_is_renamed_there_alone() {
    let code = "fn A() { <style>.ca‸rd b { top: 0 } .card:hover { top: 1px }</style><p class=\"card big-card\"/>; \
                <p class={[\"card\", #{ card, big: card }]}/> }\nfn O() { <p class=\"card\"/> }";
    let expected = "fn A() { <style>.a-b b { top: 0 } .a-b:hover { top: 1px }</style><p class=\"a-b big-card\"/>; \
                    <p class={[\"a-b\", #{ \"a-b\": card, big: card }]}/> }\nfn O() { <p class=\"card\"/> }";
    assert_eq!(renamed(code, "a-b").unwrap()[0], expected);
    let found = renamed(
        "fn A() { <style>.a { --b‸: 2px; margin: var(--b) var(--bc) }</style><p/> }",
        "--c",
    )
    .unwrap();
    assert_eq!(
        found[0],
        "fn A() { <style>.a { --c: 2px; margin: var(--c) var(--bc) }</style><p/> }"
    );
}

#[test]
fn what_cannot_be_renamed_says_why() {
    let why = |code: &str, new: &str| renamed(code, new).unwrap_err();
    assert_eq!(why("fn A() { use_st‸ate(0) }", "x"), "`use_state` is a part of Ruin");
    assert_eq!(why("fn A() { <di‸v/> }", "x"), "`div` is a name that HTML or CSS has");
    assert_eq!(
        why("mod par‸ts;", "x"),
        "a file's name is its module's: rename the file, and its `mod`"
    );
    assert_eq!(
        why("use game::sa‸il;", "x"),
        "`game::sail` is the app's own, and has its name in Rust"
    );
    assert_eq!(why("fn A() { let a‸ = 1; a }", "let"), "`let` can't be a name here");
    assert_eq!(
        why("fn A‸() { <p/> }", "a"),
        "a component's name starts with a capital letter"
    );
    assert_eq!(
        why("fn A() { 1 +‸ 1 }", "a"),
        "there's no name here that can be changed"
    );
}

#[test]
fn a_name_leads_to_where_it_is_declared() {
    let of = |code: &str| {
        let (editor, path, here) = with_cursor(&[("main.rnx", code), PARTS, DEEP]);
        let places = editor.declared(&path, here);
        let told = places.iter().map(|p| {
            let text = editor.text(&p.path).unwrap();
            let line = text[..p.span.start].matches('\n').count() + 1;
            format!(
                "{}:{line} {}",
                p.path.file_name().unwrap().display(),
                &text[p.span.clone()]
            )
        });
        told.collect::<Vec<_>>().join(", ")
    };
    for (code, expected) in [
        ("mod parts;\nfn A() { <parts::Pa‸nel/> }", "parts.rnx:3 Panel"),
        ("mod parts;\nfn A() { <par‸ts::Panel/> }", "parts.rnx:1 "),
        (
            "mod parts;\nuse parts::Panel;\nfn A() { <Panel wi‸de/> }",
            "parts.rnx:3 wide",
        ),
        (
            "mod parts;\nuse parts::Boat;\nfn A({ boat: Boat }) { boat.na‸me }",
            "parts.rnx:9 name",
        ),
        ("fn A() {\nlet a = 1;\na‸ }", "main.rnx:2 a"),
        (
            "fn A() { <style>.a {} \n.a:hover {}</style><p class=\"‸a\"/> }",
            "main.rnx:1 a, main.rnx:2 a",
        ),
        ("fn A() { <di‸v/> }", ""),
    ] {
        assert_eq!(of(code), expected, "{code}");
    }
}

#[test]
fn a_call_says_which_argument_comes_next() {
    let of = |code: &str| {
        let (editor, path, here) = with_cursor(&[("main.rnx", code), PARTS, DEEP]);
        editor.call(&path, here).map(|c| {
            (
                c.arguments.get(c.active).map(|a| c.label[a.clone()].to_owned()),
                c.label,
            )
        })
    };
    let told = |argument: &str, label: &str| Some((Some(argument.to_owned()), label.to_owned()));
    assert_eq!(
        of("mod parts;\nuse parts::add;\nfn A() { add(#{ a: 1, b: 2 }, ‸) }"),
        told("b", "add(a, b)")
    );
    let memo = told("[depends_on]", "use_memo(make, [depends_on])");
    assert_eq!(of("fn A() { use_memo(|| 1, [a‸]) }"), memo);
    assert_eq!(of("fn A() { use_memo(|| { ‸ }, []) }"), None);
    assert_eq!(
        of("fn A() { let n = use_state(1); n.update(‸ }"),
        told("change", "update(change)")
    );
    assert_eq!(of("fn A() { nothing(‸) }"), None);
}

#[test]
fn a_tag_gets_its_end_once() {
    for (code, expected) in [
        ("<div>‸", "</div>"),
        ("<div>‸</div>", ""),
        ("<div><div>‸</div>", "</div>"),
        ("<section><div>‸</section>", "</div>"),
        ("<parts::Panel a={|| 1}>‸", "</parts::Panel>"),
        ("<br>‸", ""),
        ("<p/>‸", ""),
        ("<p>a</p>‸", ""),
        ("a >‸ b", ""),
    ] {
        let (editor, path, here) = with_cursor(&[("main.rnx", &format!("fn A() {{ {code} }}"))]);
        assert_eq!(editor.close_tag(&path, here).unwrap_or_default(), expected, "{code}");
    }
    let (editor, path, here) = with_cursor(&[("main.rnx", "fn A() { <div><b>x</b></di‸v> }")]);
    assert_eq!(editor.tag_pair(&path, here), Some((10..13, 24..27)));
}

#[test]
fn mistakes_come_with_what_mends_them() {
    let of = |code: &str| {
        let (editor, path, _) = with_cursor(&[("main.rnx", &format!("{code}‸")), PARTS, DEEP]);
        let all = editor.actions(&path, &(0..code.len()));
        all.into_iter()
            .map(|a| (a.title, edited(code, a.edits.into_iter().map(|e| e.1).collect())))
            .collect::<Vec<_>>()
    };
    let one = |title: &str, code: &str| vec![(title.to_owned(), code.to_owned())];
    assert_eq!(
        of("mod parts;\nfn A() { <Panel/> }"),
        one(
            "Import `Panel` from `parts`",
            "mod parts;\n\nuse parts::Panel;\nfn A() { <Panel/> }"
        ),
    );
    assert_eq!(
        of("pub fn App() { <dvi>a</dvi> }"),
        one("Change it to `div`", "pub fn App() { <div>a</div> }")
    );
    assert_eq!(
        of("pub fn App() { <p onclik={|| 1}/> }"),
        one("Change it to `onclick`", "pub fn App() { <p onclick={|| 1}/> }")
    );
    assert_eq!(
        of("mod parts;\nuse parts::Panel;\npub fn App() { <Panel titel=\"x\"/> }"),
        one(
            "Change it to `title`",
            "mod parts;\nuse parts::Panel;\npub fn App() { <Panel title=\"x\"/> }"
        ),
    );
    assert_eq!(
        of("type Size = \"a\"; fn B({ a: Siz }) { a } pub fn App() { <B a={1}/> }"),
        one(
            "Change it to `Size`",
            "type Size = \"a\"; fn B({ a: Size }) { a } pub fn App() { <B a={1}/> }"
        ),
    );
    let unused = "mod parts;\nuse parts::{add, Panel};\nuse parts::Size;\npub fn App() { <p/> }";
    let without = |code: &str| format!("mod parts;\n{code}\npub fn App() {{ <p/> }}");
    assert_eq!(
        of(unused).into_iter().map(|(_, code)| code).collect::<Vec<_>>(),
        [
            without("use parts::{Panel};\nuse parts::Size;"),
            without("use parts::{add};\nuse parts::Size;"),
            without("use parts::{add, Panel};"),
        ],
    );
}

/// The tables of names are written by hand: each method in them is one that Rune has.
#[test]
fn every_method_that_is_offered_exists() {
    let mut missing = vec![];
    for (of, table) in [
        ("\"a\"", words::TEXT),
        ("[1]", words::LIST),
        ("#{ a: 1 }", words::OBJECT),
        ("Some(1)", words::OPTION),
        ("Ok(1)", words::RESULT),
        ("[1].iter()", words::ITERATOR),
        ("1", words::INT),
        ("1.0", words::FLOAT),
        ("'a'", words::CHAR),
    ] {
        for word in words::words(table) {
            // One that isn't there is told differently from one that's called with the wrong things.
            let name = match word.name {
                "parse" | "sum" => format!("{}::<i64>", word.name),
                "collect" => "collect::<Vec>".into(),
                name => name.into(),
            };
            let code = format!("pub fn main() {{ let it = {of}; it.{name}() }}");
            if run(&code).contains("Missing") {
                missing.push(format!("{of}.{}", word.name));
            }
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}

/// The error of running `code` with what Rune has itself.
fn run(code: &str) -> String {
    use std::sync::Arc;
    let context = rune::Context::with_default_modules().unwrap();
    let mut sources = rune::Sources::new();
    sources.insert(rune::Source::memory(code).unwrap()).unwrap();
    let unit = rune::prepare(&mut sources).with_context(&context).build().unwrap();
    let mut vm = rune::Vm::new(Arc::new(context.runtime().unwrap()), Arc::new(unit));
    vm.call(["main"], ()).err().map_or(String::new(), |e| e.to_string())
}

/// Half a word, a tag with no end, or a bracket too many is what an editor asks about all day: it may have no answer, and it
/// has to come back with that.
#[test]
fn a_file_cut_anywhere_is_no_trouble() {
    let step = std::env::var("RUIN_RNX_STEP").map_or(1979, |s| s.parse().unwrap());
    for (path, _) in Editor::default().problems(&sample()) {
        let text = std::fs::read_to_string(&path).unwrap();
        for at in (0..=text.len()).step_by(step).filter(|&at| text.is_char_boundary(at)) {
            let mut editor = Editor::default();
            let rest = text[at..].find('\n').map_or(text.len(), |i| i + at);
            for now in [
                text.clone(),
                text[..at].to_owned(),
                [&text[..at], &text[rest..]].concat(),
            ] {
                editor.set(&path, now.clone());
                let all = editor.complete(&path, at);
                assert!(
                    all.iter()
                        .all(|c| now.get(c.replace.clone()).is_some() && c.replace.end >= at && c.replace.start <= at)
                );
                let _ = (
                    editor.hover(&path, at),
                    editor.declared(&path, at),
                    editor.uses(&path, at),
                    editor.call(&path, at),
                );
                let _ = (
                    editor.tag_pair(&path, at),
                    editor.close_tag(&path, at),
                    editor.symbols(&path),
                );
                let _ = editor.rename(&path, at, "other");
            }
            editor.problems(&path);
        }
    }
}
