//! Every function of the front ends is a control's, listed by [`rows`](super::rows), or is explained here.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::{Path, PathBuf};

use super::{Way, rows};

/// Functions that build no control of their own.
struct Around {
    /// What they're for, and why a front end that hasn't got them doesn't need them.
    why: &'static str,
    im: &'static [&'static str],
    widgets: &'static [&'static str],
    markup: &'static [&'static str],
    c: &'static [&'static str],
}

const AROUND: &[Around] = &[
    Around {
        why: "telling a widget from the others from one frame to the next: a retained widget is a node already",
        im: &["id", "scope", "site", "sites_unknown"],
        widgets: &[],
        markup: &[],
        c: &["id", "scope", "site"],
    },
    Around {
        why: "whether what's built next starts open: a retained one is open while its `Var` is",
        im: &["default_open"],
        widgets: &[],
        markup: &[],
        c: &["default_open"],
    },
    Around {
        why: "a modal window whose flag its own callback may write, which C's is made of",
        im: &["modal_with"],
        widgets: &[],
        markup: &[],
        c: &[],
    },
    Around {
        why: "a place for what's built next: a retained widget is a node, and the document sets it",
        im: &["at"],
        widgets: &[],
        markup: &[],
        c: &["at"],
    },
    Around {
        why: "the keyboard a phone shows for the next field",
        im: &["input_hints"],
        widgets: &["input_hints"],
        markup: &["hints"],
        c: &["input_hints"],
    },
    Around {
        why: "the page and the keys held, in the middle of a frame: the others are given the page, or own it",
        im: &["document", "modifiers"],
        widgets: &[],
        markup: &[],
        c: &[],
    },
    Around {
        why: "what makes retained widgets follow the app's values: immediate mode reads them each frame",
        im: &[],
        widgets: &[
            "bind_attr",
            "bind_class",
            "bind_text",
            "bind_text_with",
            "counts",
            "dispatch",
            "each",
            "effect",
            "flush",
            "show_if",
            "update",
            "var",
        ],
        markup: &[],
        c: &[],
    },
    Around {
        why: "handlers of a node's events: immediate mode asks a widget's response",
        im: &[],
        widgets: &[
            "on",
            "on_click",
            "on_event",
            "on_hover",
            "on_scene",
            "on_scene_click",
            "on_scene_event",
            "on_scene_hover",
        ],
        markup: &[],
        c: &[],
    },
    Around {
        why: "components of the app's own, and text with no element around it, which `ui!` writes as they are: in \
              immediate mode a component is a function",
        im: &[],
        widgets: &["component", "root", "static_text"],
        markup: &[],
        c: &[],
    },
];

/// The repository's `crates` folder.
fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crates' folder")
        .to_owned()
}

/// What `f` finds in the lines of the Rust files in `dir`, but the tests'.
fn scan(dir: PathBuf, mut f: impl FnMut(&str, &mut BTreeSet<String>)) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for path in entries.map(|e| e.expect("an entry").path()) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if !name.ends_with(".rs") || name.contains("tests") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source file");
        for line in text.lines() {
            f(line, &mut found);
        }
    }
    found
}

/// The name at the start of `s`.
fn ident(s: &str) -> &str {
    let end = s
        .find(|c: char| c != '_' && !c.is_ascii_alphanumeric())
        .unwrap_or(s.len());
    &s[..end]
}

/// The public methods of a front end's `Ui`, in `crates/ruin/src/<module>`.
fn methods(module: &str) -> BTreeSet<String> {
    let mut inside = false;
    // A signature over several lines has its `self` in a later one.
    let mut open: Option<String> = None;
    scan(crates().join("ruin/src").join(module), |line, found| {
        if line.starts_with("impl") {
            let of = line.trim_end_matches(" {").rsplit(' ').next().unwrap_or_default();
            inside = of == "Ui" || of.starts_with("Ui<");
        } else if line.starts_with('}') {
            inside = false;
        }
        if !inside {
            return;
        }
        if let Some(rest) = line.strip_prefix("    pub fn ") {
            open = Some(ident(rest).to_owned());
        }
        if line.contains("&mut self") || line.contains("&self") {
            found.extend(open.take());
        } else if line.ends_with('{') {
            open = None;
        }
    })
}

/// The widgets `ui!` has names for, and what it takes after their arguments.
fn markup() -> BTreeSet<String> {
    let names = |file: &str, before: &str| -> Vec<String> {
        let text = std::fs::read_to_string(crates().join("ruin-macros/src").join(file)).expect("the macro's words");
        let text = text.split("#[cfg(test)]").next().unwrap_or_default();
        text.lines()
            .filter_map(|l| l.trim().strip_prefix(before))
            .map(|l| ident(l).to_owned())
            .collect()
    };
    let options = names("words.rs", "(\"");
    assert_eq!(
        options,
        ["icon", "hints", "hooks", "tip", "enabled", "mixed"],
        "the options, as `TAKERS` lists them"
    );
    let mut all: BTreeSet<String> = names("specs.rs", "name: \"").into_iter().chain(options).collect();
    all.insert("class".to_owned());
    all
}

/// C's functions that build, without their `ruin_ui_`.
fn c() -> BTreeSet<String> {
    scan(crates().join("ruin-capi/src"), |line, found| {
        if let Some((_, rest)) = line.split_once("extern \"C\" fn ruin_ui_") {
            found.insert(ident(rest).to_owned());
        }
    })
}

#[test]
fn every_function_of_a_front_end_is_a_controls_or_explained() {
    let rows = rows::all();
    let parts = || rows.iter().flat_map(|r| &r.parts);
    let of = |w: Option<&'static [&'static str]>| w.unwrap_or_default().iter().copied();
    fn names<F>(w: &Way<F>) -> Option<&'static [&'static str]> {
        match w {
            Way::Has(names, _) | Way::Off(names) => Some(names),
            Way::No(_) => None,
        }
    }
    // Its name, the functions it has, and those of the controls and of what's around them.
    type Front = (
        &'static str,
        BTreeSet<String>,
        BTreeSet<&'static str>,
        BTreeSet<&'static str>,
    );
    let fronts: [Front; 4] = [
        (
            "ruin::im",
            methods("im"),
            parts().flat_map(|p| of(names(&p.im))).collect(),
            AROUND.iter().flat_map(|a| a.im).copied().collect(),
        ),
        (
            "ruin::widgets",
            methods("widgets"),
            parts().flat_map(|p| of(names(&p.widgets))).collect(),
            AROUND.iter().flat_map(|a| a.widgets).copied().collect(),
        ),
        (
            "ui!",
            markup(),
            parts().flat_map(|p| of(names(&p.markup))).collect(),
            AROUND.iter().flat_map(|a| a.markup).copied().collect(),
        ),
        (
            "C (ruin_ui_...)",
            c(),
            parts().flat_map(|p| of(names(&p.c))).collect(),
            AROUND.iter().flat_map(|a| a.c).copied().collect(),
        ),
    ];
    let mut wrong = String::new();
    for (front, there, controls, around) in fronts {
        assert!(there.len() > 40, "{front}: only {there:?} found");
        for name in &there {
            match (controls.contains(name.as_str()), around.contains(name.as_str())) {
                (true, false) | (false, true) => {}
                (true, true) => _ = writeln!(wrong, "{front}: `{name}` is a control, and explained as none"),
                (false, false) => _ = writeln!(wrong, "{front}: no control lists `{name}`"),
            }
        }
        for name in controls.union(&around).filter(|n| !there.contains(**n)) {
            _ = writeln!(wrong, "{front}: there's no `{name}`");
        }
    }
    for around in AROUND {
        assert!(!around.why.is_empty());
    }
    assert!(
        wrong.is_empty(),
        "{wrong}\nBuild what's new as a part of a row in crates/ruin-capi/src/parity, in every front end that has it \
         and with a reason in the others, or explain it in names.rs."
    );
}
