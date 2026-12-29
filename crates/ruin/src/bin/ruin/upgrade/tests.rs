//! A whole project, taken through an upgrade by the rules people get.

use super::*;
use std::path::PathBuf;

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
        let project = Project::read(&self.0);
        let rules = rules::rules(RULES, project.version).unwrap();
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
    let (said, count) = folder.upgrade(false);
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
        "8 changes in 5 files, and 2 places left for you. ",
    ] {
        assert!(said.contains(line), "{line}\nin\n{said}");
    }

    folder.upgrade(true);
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
    assert_eq!(folder.upgrade(true).1, 0);
}

#[test]
fn a_file_that_changed_meanwhile_is_left_alone() {
    let folder = Folder::new("meanwhile", &[("a.css", "a:drop {}"), ("b.css", "b:drop {}")]);
    let project = Project::read(&folder.0);
    let rules = rules::rules(RULES, None).unwrap();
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
    let said = doc.render_diagnostics(&old_names(&doc));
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
    assert_eq!(old_names(&ruin::Document::from_html("p.html", &new)), []);
}
