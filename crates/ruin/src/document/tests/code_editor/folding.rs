//! Folding on the page: the lines in sight, the arrows beside them and what says that there's more, by keys and pointer.

use super::*;
use crate::code::FoldWith;

const CODE: &str = "if a {\n  let b;\n  if c {\n    let d;\n  }\n}\nlet e;\nif f {\n  let g;\n}";

/// The numbers beside the text from its top, each with its arrow: `v` when it's open and `>` when it's folded.
fn numbers(d: &Document, n: NodeId) -> String {
    let mut all: Vec<(f32, String)> = Vec::new();
    for c in d
        .tree
        .descendants(n)
        .filter(|&c| d.tag_name(c) == Some("ruin-code-number"))
        .filter(|&c| d.tag_name(d.tree.node(c).parent().unwrap()) == Some("ruin-code-gutter"))
    {
        let arrow = d.tree.children(c).find(|&a| d.tag_name(a) == Some("ruin-code-arrow"));
        let sign = match arrow.and_then(|a| d.attr(a, "class")) {
            Some("on") => "v",
            Some("on closed") => ">",
            _ => "",
        };
        let y = d.drawn_rect(c).unwrap().y;
        all.push((y, d.text_inside(c) + sign));
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (i, (y, _)) in all.iter().enumerate() {
        assert_eq!(*y, all[0].0 + 19.0 * i as f32, "each is right under the one before");
    }
    all.into_iter().map(|(_, text)| text).collect::<Vec<_>>().join(" ")
}

/// The middle of the `i`th element of a kind that's shown, from the top.
fn shown(d: &Document, n: NodeId, tag: &str, i: usize) -> (f32, f32) {
    let on = |&c: &NodeId| d.tag_name(c) == Some(tag) && d.attr(c, "class").is_some_and(|c| c.starts_with("on"));
    let mut all: Vec<_> = d
        .tree
        .descendants(n)
        .filter(on)
        .filter_map(|c| d.drawn_rect(c))
        .collect();
    all.sort_by(|a, b| a.y.total_cmp(&b.y));
    (all[i].x + all[i].w / 2.0, all[i].y + all[i].h / 2.0)
}

fn click(d: &mut Document, n: NodeId, tag: &str, i: usize, mods: Modifiers) {
    let at = shown(d, n, tag, i);
    let held = [(mods.shift, "Shift"), (mods.alt, "Alt")].into_iter().find(|h| h.0);
    if let Some((_, k)) = held {
        d.input(User::FIRST, Input::Key(KeyEvent::down(k, k).with_mods(mods)));
    }
    down(d, at);
    up(d, at);
    if let Some((_, k)) = held {
        d.input(User::FIRST, Input::Key(KeyEvent::up(k, k)));
    }
    step(d, |_| {});
}

#[test]
fn keys_fold_lines_and_get_them_back() {
    let (mut d, n) = page("", CODE);
    assert_eq!(numbers(&d, n), "1v 2 3v 4 5 6 7 8v 9 10");
    let mut keys = |all: &[(&str, &str)], numbers_then: &str| {
        for (mods, k) in all {
            key(&mut d, mods, k);
        }
        step(&mut d, |_| {});
        assert_eq!(numbers(&d, n), numbers_then, "{all:?}");
    };
    keys(&[("c", "k"), ("c", "0")], "1> 6 7 8> 10");
    keys(&[("c", "k"), ("c", "j")], "1v 2 3v 4 5 6 7 8v 9 10");
    keys(
        &[("", "ArrowDown"), ("", "ArrowDown"), ("cs", "[")],
        "1v 2 3> 5 6 7 8v 9 10",
    );
    keys(&[("", "ArrowDown"), ("cs", "[")], "1> 6 7 8v 9 10");
    keys(&[("cs", "]")], "1v 2 3> 5 6 7 8v 9 10");
    keys(&[("c", "k"), ("c", "2")], "1v 2 3> 5 6 7 8v 9 10");
    keys(&[("c", "k"), ("c", "l")], "1> 6 7 8v 9 10");
}

#[test]
fn a_press_on_an_arrow_folds_and_the_mark_after_it_opens() {
    let (mut d, n) = page("", CODE);
    let none = Modifiers::NONE;
    let shift = Modifiers { shift: true, ..none };
    let alt = Modifiers { alt: true, ..none };
    let arrow = "ruin-code-arrow";
    step(&mut d, |d| {
        d.code_editor_mut(n)
            .unwrap()
            .set_selections([Selection::at(Place::new(6, 2))]);
    });
    click(&mut d, n, arrow, 1, none);
    assert_eq!(numbers(&d, n), "1v 2 3> 5 6 7 8v 9 10");
    click(&mut d, n, arrow, 0, none);
    assert_eq!(numbers(&d, n), "1> 6 7 8v 9 10");
    assert_eq!(caret(&d, n), (6, 2), "the cursor stays");
    click(&mut d, n, arrow, 0, shift);
    assert_eq!(
        numbers(&d, n),
        "1v 2 3v 4 5 6 7 8v 9 10",
        "all that's in there opens too"
    );
    click(&mut d, n, arrow, 2, alt);
    assert_eq!(numbers(&d, n), "1> 6 7 8v 9 10", "the others");
    click(&mut d, n, "ruin-code-more", 0, none);
    assert_eq!(numbers(&d, n), "1v 2 3> 5 6 7 8v 9 10");
    // A press on the number is still for the line.
    let (x, y) = shown(&d, n, arrow, 2);
    down(&mut d, (x - 20.0, y));
    up(&mut d, (x - 20.0, y));
    assert_eq!(d.code_editor(n).unwrap().selections()[0].start(), Place::new(7, 0));
}

#[test]
fn a_pointer_finds_the_line_that_is_there() {
    let (mut d, n) = page("", CODE);
    step(&mut d, |d| {
        _ = d.code_editor_mut(n).unwrap().toggle_fold(0, FoldWith::Alone)
    });
    // The row under the first one has line 6, and what's below the last line is its end.
    let first = shown(&d, n, "ruin-code-arrow", 0).1;
    for (row, line) in [(1, 5), (2, 6), (3, 7), (4, 8), (5, 9), (7, 9)] {
        let at = (700.0, first + 19.0 * row as f32);
        down(&mut d, at);
        up(&mut d, at);
        let end = d.code_editor(n).unwrap().text().line(line).len();
        assert_eq!(caret(&d, n), (line, end), "row {row}");
    }
}

#[test]
fn a_long_text_scrolls_by_what_is_in_sight() {
    let inside = "  let x;\n".repeat(5000);
    let (mut d, n) = page("", &format!("if a {{\n{inside}}}\n{}", lines(40)));
    step(&mut d, |d| {
        _ = d.code_editor_mut(n).unwrap().toggle_fold(0, FoldWith::Alone)
    });
    assert!(numbers(&d, n).starts_with("1> 5002 5003 5004"), "{}", numbers(&d, n));
    key(&mut d, "c", "End");
    step(&mut d, |_| {});
    assert!(numbers(&d, n).ends_with(&d.code_editor(n).unwrap().text().line_count().to_string()));
    // What's folded opens where something is found in it.
    step(&mut d, |d| {
        let editor = d.code_editor_mut(n).unwrap();
        editor.set_selections([Selection::at(Place::new(3000, 4))]);
        d.reveal_code(n);
    });
    assert!(numbers(&d, n).contains("3001"), "{}", numbers(&d, n));
}
