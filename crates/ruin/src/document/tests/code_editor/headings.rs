//! The lines that stay at the top of the editor, on the page: which there are and where, and what a press on one does.

use super::*;

/// 60 lines: a function with a block in it, and a second function.
fn code() -> String {
    let inside = "    let x; // one\n".repeat(20);
    format!(
        "if first {{\n  if inner {{\n{inside}  }}\n  let y;\n}}\nif second {{\n{inside}}}\n{}",
        lines(12)
    )
}

/// Each that's shown, as its number, its arrow (`v` when it's open), its text, and how far down it is.
fn headings(d: &Document, n: NodeId) -> Vec<(String, f32)> {
    let of = |tag: &str| -> Vec<NodeId> {
        let all = d.tree.descendants(n).find(|&c| d.tag_name(c) == Some(tag));
        all.map_or(Vec::new(), |all| d.tree.children(all).collect())
    };
    let (texts, numbers) = (of("ruin-code-headings-text"), of("ruin-code-headings-gutter"));
    assert_eq!(texts.len(), numbers.len());
    (texts.iter().zip(&numbers))
        .filter_map(|(&text, &number)| {
            let (a, b) = (d.drawn_rect(text)?, d.drawn_rect(number)?);
            assert_eq!(a.y, b.y, "a number is beside its line");
            Some((format!("{} {}", d.text_inside(number), d.text_inside(text)), a.y))
        })
        .collect()
}

fn scroll(d: &mut Document, n: NodeId, to: (f32, f32)) {
    let scroll = (d.tree.descendants(n))
        .find(|&c| d.tag_name(c) == Some("ruin-code-scroll"))
        .unwrap();
    step(d, |d| d.scroll_set(scroll, to));
}

fn top(d: &Document, n: NodeId) -> f32 {
    let scroll = (d.tree.descendants(n))
        .find(|&c| d.tag_name(c) == Some("ruin-code-scroll"))
        .unwrap();
    d.media.scroll_offset(scroll).1
}

fn these(all: &[(&str, f32)]) -> Vec<(String, f32)> {
    all.iter().map(|&(text, y)| (text.to_owned(), y)).collect()
}

const FIRST: &str = "1 if first {";
const INNER: &str = "2   if inner {";

#[test]
fn they_stay_at_the_top_while_what_is_in_them_goes_by() {
    let (mut d, n) = page("theme=Night", &code());
    assert_eq!(headings(&d, n), []);
    scroll(&mut d, n, (0.0, 30.0));
    assert_eq!(headings(&d, n), these(&[(FIRST, 0.0), (INNER, 19.0)]));
    scroll(&mut d, n, (40.0, 200.0));
    assert_eq!(headings(&d, n), these(&[(FIRST, 0.0), (INNER, 19.0)]));
    // The end of the block pushes its line up: it's the 23rd, and comes to where the 2nd one is.
    scroll(&mut d, n, (0.0, 21.0 * 19.0 - 9.0));
    assert_eq!(headings(&d, n), these(&[(FIRST, 0.0), (INNER, 9.0)]));
    scroll(&mut d, n, (0.0, 22.0 * 19.0));
    assert_eq!(headings(&d, n), these(&[(FIRST, 0.0)]));
    scroll(&mut d, n, (0.0, 30.0 * 19.0));
    assert_eq!(headings(&d, n), these(&[("26 if second {", 0.0)]));
    scroll(&mut d, n, (0.0, 1e6));
    assert_eq!(headings(&d, n), []);
}

#[test]
fn they_follow_what_changes() {
    let (mut d, n) = page("theme=Night", &code());
    scroll(&mut d, n, (0.0, 200.0));
    step(&mut d, |d| {
        let editor = d.code_editor_mut(n).unwrap();
        editor.set_selections([Selection::at(Place::new(0, 8))]);
        editor.type_text("!");
    });
    scroll(&mut d, n, (0.0, 200.0));
    assert_eq!(headings(&d, n), these(&[("1 if first! {", 0.0), (INNER, 19.0)]));
    step(&mut d, |d| d.set_attr(n, "sticky-scroll", Some("1")));
    assert_eq!(headings(&d, n), these(&[("1 if first! {", 0.0)]));
    step(&mut d, |d| d.set_attr(n, "sticky-scroll", Some("off")));
    assert_eq!(headings(&d, n), []);
    assert!(!d.render_diagnostics(&d.diagnostics()).contains("code-sticky-scroll"));
    step(&mut d, |d| d.set_attr(n, "sticky-scroll", Some("many")));
    assert_eq!(headings(&d, n).len(), 2);
    let said = d.render_diagnostics(&d.diagnostics());
    assert!(
        said.contains("code-sticky-scroll") && said.contains("from 0 to 20"),
        "{said}"
    );
}

#[test]
fn a_press_on_one_goes_there() {
    let (mut d, n) = page("", &code());
    scroll(&mut d, n, (0.0, 200.0));
    let on_inner = |d: &Document, column: f32| {
        let line = (d.tree.descendants(n))
            .filter(|&c| d.tag_name(c) == Some("ruin-code-line") && d.text_inside(c) == "  if inner {")
            .max_by(|&a, &b| d.drawn_rect(a).unwrap().y.total_cmp(&d.drawn_rect(b).unwrap().y))
            .unwrap();
        let r = d.drawn_rect(line).unwrap();
        (r.x + column, r.y + 9.0)
    };
    let at = on_inner(&d, 1.0);
    down(&mut d, at);
    up(&mut d, at);
    step(&mut d, |_| {});
    assert_eq!(caret(&d, n), (1, 0));
    assert_eq!(top(&d, n), 0.0, "it's in view, with room for those it's in");

    scroll(&mut d, n, (0.0, 200.0));
    let at = on_inner(&d, 1.0);
    moved(&mut d, at);
    d.input(
        User::FIRST,
        Input::Key(KeyEvent::down("Shift", "ShiftLeft").with_mods(Modifiers {
            shift: true,
            ..Modifiers::NONE
        })),
    );
    step(&mut d, |_| {});
    assert_eq!(
        headings(&d, n),
        these(&[(FIRST, 0.0), ("23   }", 19.0)]),
        "where it ends, with Shift"
    );
    down(&mut d, at);
    up(&mut d, at);
    d.input(User::FIRST, Input::Key(KeyEvent::up("Shift", "ShiftLeft")));
    step(&mut d, |_| {});
    assert_eq!(caret(&d, n), (22, 0));
}

#[test]
fn an_arrow_on_one_folds_it_where_it_is() {
    let (mut d, n) = page("", &code());
    scroll(&mut d, n, (0.0, 200.0));
    let arrows = |d: &Document| {
        let gutter = (d.tree.descendants(n))
            .find(|&c| d.tag_name(c) == Some("ruin-code-headings-gutter"))
            .unwrap();
        d.tree
            .descendants(gutter)
            .filter(|&c| d.tag_name(c) == Some("ruin-code-arrow"))
            .collect::<Vec<_>>()
    };
    let r = d.drawn_rect(arrows(&d)[1]).unwrap();
    let at = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    down(&mut d, at);
    up(&mut d, at);
    step(&mut d, |_| {});
    assert!(d.code_editor(n).unwrap().folds().any(|f| f.first == 1 && f.closed));
    assert_eq!(top(&d, n), 1.0, "its line is the second from the top");
    assert_eq!(caret(&d, n), (0, 0), "the cursor stays");
}

#[test]
fn the_cursor_is_never_behind_them() {
    let (mut d, n) = page("", &code());
    step(&mut d, |d| key(d, "c", "End"));
    let mut lines = 0;
    while caret(&d, n).0 > 0 {
        step(&mut d, |d| key(d, "", "ArrowUp"));
        step(&mut d, |_| {});
        let y = d.code_caret_rect(n).unwrap().y;
        let below = headings(&d, n).iter().map(|h| h.1 + 19.0).fold(0.0, f32::max);
        assert!(y >= below, "line {} is at {y}, behind {below}", caret(&d, n).0);
        lines += 1;
    }
    assert!(lines > 50);
}

#[test]
fn another_theme_colors_what_is_there_already() {
    let (mut d, n) = page("theme=Night", &code());
    let day = THEME
        .replace("Night", "Day")
        .replace("#00ff00", "#008800")
        .replace("#ff0000", "#880000");
    let mut extensions = extensions();
    extensions.add_theme(Theme::new(&day, Base::Dark, |_| None).unwrap());
    d.set_code_extensions(extensions);
    scroll(&mut d, n, (0.0, 200.0));
    step(&mut d, |d| d.set_attr(n, "theme", Some("Day")));
    let looks: Vec<&str> = (d.tree.descendants(n))
        .filter(|&c| d.tag_name(c) == Some("ruin-code-piece") && !d.text_inside(c).is_empty())
        .filter_map(|c| d.attr(c, "class"))
        .collect();
    assert!(looks.len() > 10 && looks.iter().all(|l| l.contains("88")), "{looks:?}");
}

#[test]
fn nothing_is_said_of_the_boxes_in_it() {
    let (mut d, n) = page("theme=Night", &code());
    let said = |d: &Document| d.render_diagnostics(&d.diagnostics());
    let before = said(&d);
    scroll(&mut d, n, (0.0, 200.0));
    suggestions::offer(&mut d, n, "p");
    assert!(
        d.tree
            .descendants(n)
            .any(|c| d.tag_name(c) == Some("ruin-code-suggestion"))
    );
    key(&mut d, "", "Escape");
    step(&mut d, |d| key(d, "c", "h"));
    assert!(d.tree.descendants(n).any(|c| d.tag_name(c) == Some("ruin-code-finder")));
    assert_eq!(said(&d), before);
}
