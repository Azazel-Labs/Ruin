//! Presses the keys that `conform/code/monaco/record.mjs` pressed in Monaco, VS Code's editor, and compares the text and
//! the cursors after each. `RUIN_MONACO` names another recording, such as a longer one.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::ops::Range;

use ruin::code::json::Json;
use ruin::code::{
    Command, Copied, Edit, Editor, Extensions, Find, Fold, Place, Press, SelectBy, Selection, SnippetPlace, Suggested,
    Suggesting, Suggestion, SuggestionKind, Tabs, Text,
};

/// Where VS Code leaves a cursor where it was, or puts it a line off, when the command did something above it for another
/// cursor. Ruin's go with their text, so the cursors aren't compared, and the recording ends there.
const LEFT_BEHIND: [&str; 10] = [
    "cut",
    "paste",
    "deleteAllLeft",
    "deleteAllRight",
    "editor.action.commentLine",
    "editor.action.addCommentLine",
    "editor.action.removeCommentLine",
    "editor.action.moveLinesUpAction",
    "editor.action.moveLinesDownAction",
    "editor.action.outdentLines",
];

/// The tokens that the recording's languages have.
const GRAMMAR: &str = r#"{"scopeName": "source.plain", "patterns": [
    {"begin": "/\\*", "end": "\\*/", "name": "comment.block"},
    {"match": "//.*", "name": "comment.line"},
    {"match": "\"(?:[^\"\\\\]|\\\\.)*\"?", "name": "string.quoted"},
    {"match": "'(?:[^'\\\\]|\\\\.)*'?", "name": "string.quoted"}]}"#;

fn number(json: &Json) -> usize {
    match json {
        Json::Number(n) => *n as usize,
        other => panic!("not a number: {other:?}"),
    }
}

fn is(json: &Json, name: &str) -> bool {
    matches!(json.get(name), Some(Json::Bool(true)))
}

/// A place from a column of UTF-16, as VS Code has them.
fn place(text: &Text, line: usize, column: usize) -> Place {
    let mut units = 0;
    let found = text.line(line).char_indices().find(|(_, c)| {
        let here = units >= column;
        units += c.len_utf16();
        here
    });
    Place::new(line, found.map_or(text.line(line).len(), |(at, _)| at))
}

fn column(text: &Text, place: Place) -> usize {
    text.line(place.line)[..place.at].encode_utf16().count()
}

fn selections(editor: &Editor) -> Vec<[usize; 4]> {
    let text = editor.text();
    let of = |s: Selection| {
        [
            s.anchor.line,
            column(text, s.anchor),
            s.caret.line,
            column(text, s.caret),
        ]
    };
    editor.selections().into_iter().map(of).collect()
}

fn whole(editor: &Editor) -> String {
    let text = editor.text();
    (0..text.line_count())
        .map(|line| text.line(line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn listed(json: &Json) -> Vec<[usize; 4]> {
    let four = |s: &Json| std::array::from_fn(|i| number(&s.list()[i]));
    json.list().iter().map(four).collect()
}

fn press(text: &Text, what: &Json) -> Press {
    let of = |name| number(what.get(name).unwrap());
    Press {
        place: place(text, of("line"), of("at")),
        column: of("column"),
        by: match what.text_of("by").unwrap() {
            "Word" => SelectBy::Word,
            "Line" => SelectBy::Line,
            _ => SelectBy::Character,
        },
        grows: is(what, "grows"),
        adds: is(what, "adds"),
        columns: is(what, "columns"),
    }
}

/// Does a step of the recording, and says what the step is.
fn step(editor: &mut Editor, op: &str, what: &Json) -> String {
    let copied = || Copied {
        text: what.text_of("text").unwrap().into(),
        pieces: what
            .get("multicursorText")
            .unwrap()
            .list()
            .iter()
            .map(|p| p.text().unwrap().into())
            .collect(),
        line: is(what, "pasteOnNewLine"),
    };
    match op {
        "set" => {
            let text = editor.text();
            let of = |s: [usize; 4]| Selection::new(place(text, s[0], s[1]), place(text, s[2], s[3]));
            let all: Vec<Selection> = listed(what).into_iter().map(of).collect();
            _ = editor.set_selections(all);
        }
        "type" => editor.type_text(what.text().unwrap()),
        "press" => editor.press(press(editor.text(), what)),
        "copy" => assert_eq!(editor.copy(), copied()),
        "cut" => assert_eq!(editor.cut(), copied()),
        "paste" => editor.paste(&copied()),
        "snippet" => editor.insert_snippet(what.text().unwrap()),
        "find" | "typed" => {
            let text = |name| what.text_of(name).unwrap().to_owned();
            let find = Find {
                text: text("text"),
                replacement: text("replacement"),
                regex: is(what, "regex"),
                match_case: is(what, "matchCase"),
                whole_words: is(what, "wholeWords"),
                keep_case: is(what, "keepCase"),
            };
            _ = if op == "find" {
                editor.set_find(find)
            } else {
                editor.find_as_typed(find)
            };
        }
        "run" => {
            let id = what.text().unwrap();
            editor.run(Command::named(id).unwrap_or_else(|| panic!("no command {id}")));
            return id.into();
        }
        other => panic!("unknown step {other}"),
    }
    format!("{op} {what:?}")
}

/// What the find box has found, as the recording has it: nothing when it's closed.
/// What the find box has, as text that says so: what's looked for, its matches and the parts it looks in.
fn found(editor: &mut Editor) -> String {
    if !editor.is_finding() {
        return String::new();
    }
    let (matches, at) = (editor.matches().to_vec(), editor.current_match());
    let text = editor.text();
    let columns = |all: &[Range<Place>]| -> Vec<[usize; 4]> {
        all.iter()
            .map(|Range { start, end }| [start.line, column(text, *start), end.line, column(text, *end)])
            .collect()
    };
    said(
        &editor.find().text,
        [at.map_or(0, |at| at + 1), matches.len()],
        editor.is_replacing(),
        [
            &columns(&matches[..matches.len().min(8)]),
            &columns(editor.find_within()),
        ],
    )
}

fn said(text: &str, [at, count]: [usize; 2], replaces: bool, [first, within]: [&[[usize; 4]]; 2]) -> String {
    format!("{text:?}: {at} of {count}, replaces {replaces}, {first:?}, within {within:?}")
}

fn recorded_find(json: &Json) -> String {
    let Some(text) = json.text_of("text") else {
        return String::new();
    };
    let of = |name| number(json.get(name).unwrap());
    let ranges = |name| listed(json.get(name).unwrap());
    said(
        text,
        [of("at"), of("count")],
        is(json, "replaces"),
        [&ranges("first"), &ranges("within")],
    )
}

/// The brackets that are marked for the main cursor, as columns.
fn brackets(editor: &mut Editor) -> Vec<[usize; 4]> {
    let at = editor.selections()[0].caret;
    let pair = editor.brackets_at(at, usize::MAX).unwrap();
    let text = editor.text();
    let of = |r: Range<Place>| [r.start.line, column(text, r.start), r.end.line, column(text, r.end)];
    pair.into_iter().flat_map(|p| [of(p.open), of(p.close)]).collect()
}

/// What can be folded, and whether it is.
fn folds(editor: &Editor) -> Vec<[usize; 3]> {
    let of = |fold: Fold| [fold.first, fold.last, usize::from(fold.closed)];
    editor.folds().map(of).collect()
}

fn recorded_folds(json: &Json) -> Vec<[usize; 3]> {
    let three = |s: &Json| std::array::from_fn(|i| number(&s.list()[i]));
    json.list().iter().map(three).collect()
}

/// The places of the snippet that's being filled in, in the text's order. The last number is 1 for where it ends.
fn places(editor: &Editor) -> Vec<[usize; 5]> {
    let text = editor.text();
    let of = |p: SnippetPlace| {
        let Range { start, end } = p.range;
        [
            start.line,
            column(text, start),
            end.line,
            column(text, end),
            usize::from(p.is_last),
        ]
    };
    let mut all: Vec<_> = editor.snippet_places().into_iter().map(of).collect();
    all.sort_unstable();
    all
}

fn recorded_places(json: &Json) -> Vec<[usize; 5]> {
    let five = |s: &Json| std::array::from_fn(|i| number(&s.list()[i]));
    let all = json.get("all").map_or(&[][..], Json::list);
    let mut all: Vec<_> = all.iter().map(five).collect();
    all.sort_unstable();
    all
}

/// What the recording's app suggests where it's asked.
fn suggestion(text: &Text, at: Place, item: &Json) -> Suggestion {
    let named = |name| item.text_of(name).map(str::to_owned);
    let count = |name| item.get(name).filter(|json| **json != Json::Null).map(number);
    let (back, wide) = (count("back"), count("wide"));
    let here = column(text, at);
    let end = column(text, Place::new(at.line, text.line(at.line).len()));
    let start = back.map(|back| place(text, at.line, here.saturating_sub(back)));
    let kind = match number(item.get("kind").unwrap()) {
        0 => SuggestionKind::Method,
        1 => SuggestionKind::Function,
        13 => SuggestionKind::Value,
        _ => SuggestionKind::Text,
    };
    Suggestion {
        text: named("text"),
        is_snippet: is(item, "snippet"),
        sort: named("sort"),
        filter: named("filter"),
        commit_characters: named("commit").unwrap_or_default(),
        preselect: is(item, "preselect"),
        range: start.map(|start| start..at),
        wide_range: start
            .zip(wide)
            .map(|(start, wide)| start..place(text, at.line, (here + wide).min(end))),
        edits: named("edit")
            .map(|edit| Edit::new(Place::new(0, 0)..Place::new(0, 0), edit))
            .into_iter()
            .collect(),
        then: is(item, "again").then_some(Command::TriggerSuggest),
        ..Suggestion::new(named("label").unwrap(), kind)
    }
}

/// Answers what the editor asks, as the recording's app does.
fn answer(editor: &mut Editor, suggests: &Json) {
    while let Some(wanted) = editor.suggestions_wanted() {
        let text = editor.text();
        let items = suggests.get("items").unwrap().list();
        let all: Vec<_> = items.iter().map(|item| suggestion(text, wanted.place, item)).collect();
        let given = if is(suggests, "incomplete") {
            Suggested::Part
        } else {
            Suggested::All
        };
        assert!(editor.suggest(wanted.id, all, given).changed());
    }
}

/// How many are suggested, the row that's chosen, and what the first rows say.
fn listed_rows(editor: &Editor) -> (usize, usize, Vec<String>) {
    let count = editor.suggestion_count();
    let rows = (0..count.min(12)).map(|row| editor.suggestion(row).unwrap().label.clone());
    (count, editor.chosen_row().unwrap_or(0), rows.collect())
}

fn recorded_rows(json: &Json) -> (usize, usize, Vec<String>) {
    let of = |name| number(json.get(name).unwrap());
    let rows = json
        .get("rows")
        .unwrap()
        .list()
        .iter()
        .map(|row| row.text().unwrap().to_owned());
    (of("count"), of("chosen"), rows.collect())
}

fn open(extensions: &Extensions, case: &Json) -> Editor {
    let mut editor = Editor::new(case.text_of("text").unwrap());
    let tabs = case.get("tabs").unwrap();
    _ = editor.set_tabs(Tabs {
        width: number(tabs.get("tabSize").unwrap()),
        indent: number(tabs.get("indentSize").unwrap()),
        spaces: is(tabs, "insertSpaces"),
    });
    assert!(
        editor
            .set_language(extensions, case.text_of("language").unwrap())
            .changed()
    );
    let suggests = case.get("suggests").filter(|json| **json != Json::Null);
    _ = editor.set_suggesting(Suggesting {
        as_typed: suggests.is_some_and(|json| is(json, "typed")),
        words: suggests.is_some_and(|json| is(json, "words")),
        app: suggests.is_some(),
        characters: suggests
            .and_then(|json| json.text_of("characters"))
            .unwrap_or("")
            .into(),
        ..Suggesting::default()
    });
    editor
}

#[test]
fn does_what_monaco_does() {
    let languages = include_str!("../../../../conform/code/monaco/languages.json");
    let recording = match std::env::var("RUIN_MONACO") {
        Ok(path) => std::fs::read_to_string(path).unwrap(),
        Err(_) => include_str!("../../../../conform/code/monaco/keys.json").to_owned(),
    };
    let recording = Json::read(&recording).unwrap();
    let mut extensions = Extensions::new();
    for id in ["plain", "rich"] {
        extensions.add_grammar(id, GRAMMAR).unwrap();
        // Each language's rules are a file's worth.
        let start = languages.find(&format!("\"{id}\": {{")).unwrap() + id.len() + 4;
        let end = start + languages[start..].find("\n  }").unwrap() + 4;
        extensions.add_rules(id, &languages[start..end]).unwrap();
    }
    let (mut steps, mut ended, mut problems) = (0, 0, BTreeMap::<String, Vec<String>>::new());
    for (i, case) in recording.list().iter().enumerate() {
        let mut editor = open(&extensions, case);
        let mut done_before: Vec<String> = Vec::new();
        let suggests = case.get("suggests").filter(|json| **json != Json::Null);
        let mut expected = case.text_of("text").unwrap().to_owned();
        for (n, recorded) in case.get("steps").unwrap().list().iter().enumerate() {
            let recorded = recorded.list();
            let (before, from) = (whole(&editor), selections(&editor));
            let op = recorded[0].text().unwrap();
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let done = step(&mut editor, op, &recorded[1]);
                if let Some(suggests) = suggests {
                    answer(&mut editor, suggests);
                }
                done
            }));
            if let Some(text) = recorded.get(3).and_then(Json::text) {
                expected = text.to_owned();
            }
            let find = recorded.get(4).map(recorded_find);
            let wanted = listed(&recorded[2]);
            done_before.push(done.as_ref().cloned().unwrap_or_default());
            let finds = find.as_ref().map(|_| found(&mut editor));
            let marked = recorded.get(5).map(listed);
            let marks = marked.as_ref().map(|_| brackets(&mut editor));
            let folded = recorded.get(6).filter(|json| **json != Json::Null).map(recorded_folds);
            let lines = folded.as_ref().map(|_| folds(&editor));
            let filled = recorded.get(7).map(recorded_places);
            let fills = filled.as_ref().map(|_| places(&editor));
            let offered = recorded.get(8).filter(|json| **json != Json::Null).map(recorded_rows);
            let offers = offered.as_ref().map(|_| listed_rows(&editor));
            let same = done.is_ok()
                && offers == offered
                && filled == fills
                && whole(&editor) == expected
                && selections(&editor) == wanted
                && finds == find
                && marks == marked
                && lines == folded;
            let left_behind = from.len() > 1
                && LEFT_BEHIND.contains(&if op == "run" { recorded[1].text().unwrap() } else { op })
                && done.is_ok()
                && whole(&editor) == expected;
            // VS Code counts the space in `/* */` twice, once for each end, and the star in `/*/`, and deletes text beside
            // the comment instead.
            let counts_twice = op == "run"
                && recorded[1]
                    .text()
                    .is_some_and(|id| id.ends_with("omment") || id.ends_with("ommentLine"))
                && ["/* */", "/*/"].iter().any(|comment| before.contains(comment));
            // VS Code leaves the cursors when what it undoes put the same text in. Ruin selects what was selected.
            let nothing_undone = op == "run"
                && recorded[1].text().is_some_and(|id| ["undo", "redo"].contains(&id))
                && whole(&editor) == expected
                && before == expected;
            if !same && (left_behind || counts_twice || nothing_undone) {
                ended += 1;
                break;
            }
            if !same {
                let name = done.unwrap_or_else(|_| format!("panicked in {op} {:?}", recorded[1]));
                let mut all = format!("case {i} step {n} ({}): {name}\n", case.text_of("language").unwrap());
                _ = writeln!(
                    all,
                    "  after  {}",
                    done_before[done_before.len().saturating_sub(4)..].join(", ")
                );
                _ = writeln!(all, "  before {before:?} {from:?}\n  monaco {expected:?} {wanted:?}");
                _ = writeln!(all, "  ruin   {:?} {:?}", whole(&editor), selections(&editor));
                if finds != find {
                    _ = writeln!(all, "  monaco finds {find:?}\n  ruin   finds {finds:?}");
                }
                if marks != marked {
                    _ = writeln!(all, "  monaco marks {marked:?}\n  ruin   marks {marks:?}");
                }
                if lines != folded {
                    _ = writeln!(all, "  monaco folds {folded:?}\n  ruin   folds {lines:?}");
                }
                if fills != filled {
                    _ = writeln!(all, "  monaco fills {filled:?}\n  ruin   fills {fills:?}");
                }
                if offers != offered {
                    _ = writeln!(all, "  monaco offers {offered:?}\n  ruin   offers {offers:?}");
                }
                let kind = if op == "run" { name } else { op.to_owned() };
                problems.entry(kind).or_default().push(all);
                break;
            }
            steps += 1;
        }
    }
    let total = recording.list().len();
    let failed: usize = problems.values().map(Vec::len).sum();
    let mut report = format!(
        "{failed} of {total} recordings went another way, after {steps} steps that didn't ({ended} ended early)\n"
    );
    for (kind, mut all) in problems {
        all.sort_by_key(String::len);
        _ = writeln!(report, "{} × {kind}\n{}", all.len(), all[..all.len().min(3)].concat());
    }
    assert!(failed == 0, "{report}");
    println!("{report}");
}
