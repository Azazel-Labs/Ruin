//! Whole projects upgraded with the shipped rules or a fixed set of example renames.

use super::*;
use std::path::PathBuf;

// Exercise each kind of edit even in releases without a rename of that kind.
const RENAMES: &str = "## 0.900.0
css property -ruin-bend is -ruin-host-bend
css part ruin-check of checkbox is checkmark
css state drop is -ruin-drop
css state dragging is -ruin-drag
css display layout is -ruin-layout
about page property perspective: see
with linked-addresses
with c-answers
";

/// A project in a folder of its own, gone at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let root = std::env::temp_dir().join(format!("ruin-upgrade-{}-{name}", std::process::id()));
        _ = std::fs::remove_dir_all(&root);
        let folder = Folder(root);
        for (file, text) in files {
            let path = folder.0.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        folder
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap()
    }

    /// What an upgrade says, and how many changes it has.
    fn upgrade(&self, writes: bool) -> (String, usize) {
        self.upgrade_with(RULES, writes)
    }

    fn upgrade_with(&self, text: &'static str, writes: bool) -> (String, usize) {
        let project = Project::read(&self.0);
        let rules = rules::rules(text, project.version).unwrap();
        let edits = look(&project, &rules, [0, 900, 0]);
        let mut out = String::new();
        let count = report(&project, &edits, &rules, &mut out);
        if writes {
            assert_eq!(write(&edits), Vec::<String>::new());
        }
        (out, count)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        _ = std::fs::remove_dir_all(&self.0);
    }
}

const PAGE: &str = "<link rel=\"stylesheet\" href=\"ui/main.css\">\r\n<style>:root { -ruin-bend: 40deg }</style>\r\n\
                    <input type=\"checkbox\" class=\"tick\" style=\"color: red\">\r\n";
const SHEET: &str = "/* .tick > ruin-check */\n.tick   >  ruin-check { background: url(ui/dot.png) }\n\
                     body { perspective: 600px }\n.slot:drop { display: layout(arc) }\n";

#[test]
fn brace_bindings_upgrade_pages_and_embedded_markup_once() {
    let page = r#"<!-- {{note}} --><style>.x { color: red }</style><script>let s = "{{raw}}";</script>
<div data-for="p in players" data-key="p.id" data-if="p.hp < 5">
<div data-class-low="p.low" data-style-width="p.width"><img data-attr-src="p.icon">{{p.name}}</div>
<button data-on-activated="pick(p)" data-item="mine">Pick</button></div>
<input data-value=name><input type=checkbox data-checked="ok"><p data-t="welcome">Hi</p>"#;
    let expected = r#"<!-- {{note}} --><style>.x { color: red }</style><script>let s = "{{raw}}";</script>
{{for p in players key p.id}}{{if p.hp &lt; 5}}<div>
<div class:low="{{p.low}}" style:width="{{p.width}}"><img src="{{p.icon}}">{{p.name}}</div>
<button on:activated="{{pick(p)}}" data-item="mine">Pick</button></div>{{/if}}{{/for}}
<input value="{{name}}"><input type=checkbox checked="{{ok}}"><p>{{t('welcome')}}</p>"#;
    let rust = r#"let s = "<p title=\"Hi {{name}}\" data-if=\"ok\">{{name}}</p>";"#;
    let folder = Folder::new("bindings", &[("a.html", page), ("app.rs", rust)]);
    assert!(folder.upgrade(false).1 > 0);
    assert_eq!(folder.read("a.html"), page);
    folder.upgrade(true);
    assert_eq!(folder.read("a.html"), expected);
    assert_eq!(
        folder.read("app.rs"),
        r#"let s = "{{if ok}}<p title=\"Hi {{name}}\">{{name}}</p>{{/if}}";"#
    );
    assert_eq!(folder.upgrade(true).1, 0);
}

/// Double braces in text are as they were, and single ones are text, as they were.
#[test]
fn a_pages_own_braces_and_its_double_ones_stay() {
    let page = r#"<p>{{gold}}</p><script>if (a) { b(); }</script>
<div data-options='{"speed": 3, "deep": {"loop": true}}' title="of {0}" onclick="{ go(); }">x</div>
<pre>fn main() { if a {b} }</pre><p>Hello {0}, {{gold}} {name} and { alone</p>"#;
    let old = r#"<b data-class-on="ready" title="{0}">{0} {{gold}} {"a": {"b": 1}}</b>"#;
    let new = r#"<b class:on="{{ready}}" title="{0}">{0} {{gold}} {"a": {"b": 1}}</b>"#;
    let folder = Folder::new("own-braces", &[("a.html", page), ("b.html", old)]);
    folder.upgrade(true);
    assert_eq!(folder.read("a.html"), page);
    assert_eq!(folder.read("b.html"), new);
    assert_eq!(folder.upgrade(true).1, 0);
}

/// What looks like the blocks and attributes that were in single braces for a while, in a page that never had them.
#[test]
fn a_pages_own_else_and_attributes_are_text() {
    let words = "<p>{{gold}} and {name}, or {else}</p>";
    let other = r#"<button on:click="{go()}">{name}, or {else}</button>"#;
    let folder = Folder::new("own-else", &[("a.html", words), ("b.html", other)]);
    assert_eq!(folder.upgrade(true).1, 0);
    assert_eq!(
        (folder.read("a.html"), folder.read("b.html")),
        (words.into(), other.into())
    );
}

/// As pages were written between two releases.
#[test]
fn a_page_in_single_braces_gets_double_ones_once() {
    let page = r#"<style>.a { color: red }</style>{for p in players key p.id}<p title="{p.name} {'{'}0{'}'}"
class:low="{p.hp &lt; 3}" onclick="{ go(); }">{json({a: {b: '}'}})}{if p.ok}{raw}fn a() { b(); }{/raw}{else}{raw}{{x}}{/raw}{/if}
<x-card who="{ {name: p.name} }" on:picked="{open = !open; emit('a', $event)}"/></p>{/for} a { b"#;
    let expected = r#"<style>.a { color: red }</style>{{for p in players key p.id}}<p title="{{p.name}} {0}"
class:low="{{p.hp &lt; 3}}" onclick="{ go(); }">{{json({a: {b: '}'}})}}{{if p.ok}}fn a() { b(); }{{else}}{{raw}}{{x}}{{/raw}}{{/if}}
<x-card who="{{ {name: p.name} }}" on:picked="{{open = !open; emit('a', $event)}}"/></p>{{/for}} a { b"#;
    let code = r#"let s = "<p>{if ok}yes{/if}</p>";"#;
    // Nothing says that these are bindings.
    let text = r#"<p title="{0}">{gold} {"a": 1}</p>"#;
    let folder = Folder::new("single", &[("a.html", page), ("b.html", text), ("app.rs", code)]);
    let (report, _) = folder.upgrade(true);
    assert_eq!(folder.read("a.html"), expected);
    assert_eq!(
        (folder.read("b.html"), folder.read("app.rs")),
        (text.into(), code.into())
    );
    assert!(report.contains("single ones are text"), "{report}");
    assert_eq!(folder.upgrade(true).1, 0);
}

/// What's left for a person is the same the next time, and nothing else is found.
#[test]
fn a_second_run_changes_nothing() {
    let left = r#"<p data-t="hint">Press <b>A</b></p>"#;
    let page = r#"<i data-if="a == 'x;y'" title="{{-gold}}">{0} {"a": 1} {{gold}}</i><b data-for="p in all">{{p}}</b>"#;
    let once =
        r#"{{if a == 'x;y'}}<i title="{{-gold}}">{0} {"a": 1} {{gold}}</i>{{/if}}{{for p in all}}<b>{{p}}</b>{{/for}}"#;
    let folder = Folder::new("twice", &[("a.html", &format!("{page}{left}"))]);
    folder.upgrade(true);
    let once = format!("{once}{left}");
    assert_eq!(folder.read("a.html"), once);
    let (report, count) = folder.upgrade(true);
    assert_eq!((folder.read("a.html"), count), (once, 0), "{report}");
}

#[test]
fn incomplete_loops_and_colliding_attributes_need_review() {
    let page = r#"<input value="text" data-value="name"><div data-for="i in items" data-key="i.id">"#;
    let folder = Folder::new("manual", &[("a.html", page)]);
    let (report, count) = folder.upgrade(true);
    assert_eq!(count, 0);
    assert!(
        report.contains("complete element") && report.contains("Combine data-value"),
        "{report}"
    );
    assert_eq!(folder.read("a.html"), page);
}

#[test]
fn a_project() {
    let folder = Folder::new(
        "project",
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"game\"\n\n[dependencies]\nruin = \"0.220\" # UI\n",
            ),
            ("page.html", PAGE),
            ("ui/main.css", SHEET),
            ("ui/dot.png", "\u{feff}not read"),
            (
                "src/main.rs",
                "const CSS: &str = \"a:dragging { color: red }\"; // a:dragging {}\n",
            ),
            (
                "src/c.c",
                "void f(void) { if (ruin_document_set_text(d, n, t) != RUIN_OK) fail(); }\n",
            ),
            ("target/page.html", "<p style=\"-ruin-bend: 1deg\">"),
            ("vendor/ruin/Cargo.toml", "[package]\nname = \"ruin\"\n"),
            ("vendor/ruin/src/a.css", "ruin-check { width: 1px }"),
            (
                "vendor/ruin.h",
                "// ruin.h: Ruin's C API.\n#define RUIN_VALUE_STRING 2\n",
            ),
        ],
    );
    let (said, count) = folder.upgrade_with(RENAMES, false);
    assert_eq!(count, 8, "{said}");
    assert_eq!(
        (folder.read("page.html"), folder.read("ui/main.css")),
        (PAGE.into(), SHEET.into())
    );
    for line in [
        "Cargo.toml:5\n  - ruin = \"0.220\" # UI\n  + ruin = \"0.900\" # UI\n",
        "ui/main.css:2\n  - .tick   >  ruin-check { background: url(ui/dot.png) }\n  + .tick::checkmark { background: url(dot.png) }\n",
        "    ui/main.css:3\n",
        "\n    vendor/ruin\n    vendor/ruin.h\n",
        "8 changes in 5 files, and 1 place left for you. ",
    ] {
        assert!(said.contains(line), "{line}\nin\n{said}");
    }

    folder.upgrade_with(RENAMES, true);
    assert_eq!(folder.read("page.html"), PAGE.replace("-ruin-bend", "-ruin-host-bend"));
    assert_eq!(
        folder.read("ui/main.css"),
        "/* .tick > ruin-check */\n.tick::checkmark { background: url(dot.png) }\nbody { perspective: 600px }\n\
         .slot:-ruin-drop { display: -ruin-layout(arc) }\n"
    );
    assert_eq!(
        folder.read("src/main.rs"),
        "const CSS: &str = \"a:-ruin-drag { color: red }\"; // a:dragging {}\n"
    );
    assert!(folder.read("src/c.c").contains(" == RUIN_CHANGE_FAILED)"));
    assert!(folder.read("vendor/ruin/src/a.css").contains("ruin-check"));
    // Once is enough.
    assert_eq!(folder.upgrade_with(RENAMES, true).1, 0);
}

#[test]
fn a_file_that_changed_meanwhile_is_left_alone() {
    let folder = Folder::new("meanwhile", &[("a.css", "a:drop {}"), ("b.css", "b:drop {}")]);
    let project = Project::read(&folder.0);
    let rules = rules::rules(RENAMES, None).unwrap();
    let edits = look(&project, &rules, [0, 900, 0]);
    std::fs::write(folder.0.join("a.css"), "a:drop { color: red }").unwrap();
    assert_eq!(write(&edits), ["a.css: it changed while this ran"]);
    assert_eq!(
        (folder.read("a.css"), folder.read("b.css")),
        ("a:drop { color: red }".into(), "b:-ruin-drop {}".into())
    );
}

/// The names in the rules are those that Ruin reads now.
#[test]
fn the_new_names_are_read() {
    for r in rules::rules(RULES, None).unwrap() {
        let css = match r.kind {
            Kind::Property => format!("p {{ {}: auto }}", r.new),
            Kind::Part => format!("input::{} {{ color: red }}", r.new),
            Kind::State => format!("p:{} {{ color: red }}", r.new),
            Kind::Display => format!("p {{ display: {}(x) }}", r.new),
            _ => continue,
        };
        let doc = ruin::Document::from_html("p.html", &format!("<style>{css}</style><p>x</p>"));
        let wrong: Vec<_> = doc.diagnostics().into_iter().map(|d| d.message).collect();
        assert_eq!(wrong, Vec::<String>::new(), "{css}");
    }
}

#[test]
fn a_check_points_here() {
    let page = "<style>\n.a:drop { color: red }\ninput > ruin-check { width: 9px }\n</style>\n<input type=checkbox>";
    let doc = ruin::Document::from_html("p.html", page);
    let said = doc.render_diagnostics(&old_names::with_rules(&doc, RENAMES));
    assert!(
        said.contains("p.html:2:4: warning[old-name]: `drop` is an old name: it's `-ruin-drop` now"),
        "{said}"
    );
    assert!(
        said.contains(
            "p.html:3:1: warning[old-name]: `input > ruin-check` is an old name: it's `input::checkmark` now"
        ),
        "{said}"
    );
    assert!(said.contains("`ruin upgrade` changes"), "{said}");
    let new = page
        .replace(":drop", ":-ruin-drop")
        .replace(" > ruin-check", "::checkmark");
    assert_eq!(
        old_names::with_rules(&ruin::Document::from_html("p.html", &new), RENAMES),
        []
    );
}
