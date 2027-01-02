//! What `conform/code/monaco/record.mjs --what view` wrote down of Monaco, for the tests that compare Ruin's editor with it.

use super::json::Json;
use super::{Editor, Extensions, FoldWith, Tabs};

pub fn number(json: &Json) -> f64 {
    match json {
        Json::Number(n) => *n,
        _ => panic!("{json:?} isn't a number"),
    }
}

/// Each case of the recording, and an editor that has its text, folded as it was there. `RUIN_MONACO_VIEW` names another
/// recording than the one in the repository, such as a longer one.
pub fn views() -> Vec<(Json, Editor)> {
    let recording = match std::env::var("RUIN_MONACO_VIEW") {
        Ok(path) => std::fs::read_to_string(path).unwrap(),
        Err(_) => include_str!("../../../../conform/code/monaco/view.json").to_owned(),
    };
    let mut extensions = Extensions::new();
    let rules = r##"{"folding": {"markers": {"start": "^\\s*//\\s*#region\\b", "end": "^\\s*//\\s*#endregion\\b"}}}"##;
    extensions.add_rules("marked", rules).unwrap();
    let Json::List(cases) = Json::read(&recording).unwrap() else {
        panic!("the recording isn't a list")
    };
    assert!(!cases.is_empty());
    let opened = cases.into_iter().enumerate().map(|(i, case)| {
        let mut editor = Editor::new(case.text_of("text").unwrap());
        let tabs = Tabs {
            width: 2,
            ..editor.tabs()
        };
        editor.set_tabs(tabs);
        assert!(!editor.set_language(&extensions, "marked").failed());
        for line in case.get("closed").unwrap().list() {
            let line = number(line) as usize;
            assert!(
                editor.toggle_fold(line, FoldWith::Alone).changed(),
                "case {i}: line {line}"
            );
        }
        (case, editor)
    });
    opened.collect()
}
