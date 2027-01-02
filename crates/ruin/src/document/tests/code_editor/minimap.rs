//! The minimap on the page: where it is, what its picture has, and what the pointer does on it.

use super::*;

fn part(d: &Document, n: NodeId, tag: &str) -> Option<NodeId> {
    d.tree.descendants(n).find(|&c| d.tag_name(c) == Some(tag))
}

fn map(d: &Document, n: NodeId) -> Rect {
    d.drawn_rect(part(d, n, "ruin-code-minimap").unwrap()).unwrap()
}

/// Where the mark is, when there's one.
fn mark(d: &Document, n: NodeId) -> Option<Rect> {
    d.drawn_rect(part(d, n, "ruin-code-minimap-mark")?)
}

fn has(d: &Document, n: NodeId, class: &str) -> bool {
    let mark = part(d, n, "ruin-code-minimap-mark").unwrap();
    d.attr(mark, "class")
        .is_some_and(|all| all.split(' ').any(|c| c == class))
}

/// The picture's pixels as they're drawn, one of the page's for each: the colors that are in it.
fn colors(d: &Document, n: NodeId, row: usize) -> Vec<[u8; 4]> {
    let node = part(d, n, "ruin-code-minimap-picture").unwrap();
    let style = d.attr(node, "style").unwrap();
    let source = style.split("url(").nth(1).unwrap().trim_end_matches(')');
    let image = d.media.sources.get(source).unwrap();
    let wide = image.width() as usize * 4;
    let pixels = image.pixels(0);
    let mut all: Vec<[u8; 4]> = pixels[row * 2 * wide..(row + 1) * 2 * wide].as_chunks::<4>().0.to_vec();
    all.sort_unstable();
    all.dedup();
    all
}

fn scroll_box(d: &Document, n: NodeId) -> NodeId {
    part(d, n, "ruin-code-scroll").unwrap()
}

fn top(d: &Document, n: NodeId) -> f32 {
    d.media.scroll_offset(scroll_box(d, n)).1
}

#[test]
fn it_is_beside_the_text_and_marks_what_is_on_screen() {
    let (mut d, n) = page("theme=Night", &lines(100));
    let (editor, at) = (d.drawn_rect(n).unwrap(), map(&d, n));
    assert!(at.w > 40.0 && at.w < editor.w / 4.0, "{at:?}");
    assert_eq!((at.y, at.h), (0.0, 190.0));
    assert_eq!(at.x + at.w, editor.w);
    let first = mark(&d, n).unwrap();
    // Ten lines are on screen, of two pixels each, and 101 don't fit in 95.
    assert_eq!((first.y, first.h, first.w), (0.0, 20.0, at.w - 14.0));
    let scroll = scroll_box(&d, n);
    step(&mut d, |d| d.scroll_set(scroll, (0.0, 1e6)));
    let last = mark(&d, n).unwrap();
    assert!((last.y + last.h - 190.0).abs() <= 2.0, "{last:?}");
    // What's typed past the text's room scrolls that, and isn't behind it.
    step(&mut d, |d| {
        d.input(User::FIRST, Input::Text(&"wide ".repeat(40)));
    });
    let caret = d.code_caret_rect(n).unwrap();
    assert!(caret.x + caret.w < map(&d, n).x, "{caret:?}");
    assert_eq!(map(&d, n).x, at.x);
    // With nothing more to scroll to there's no mark, and nothing keeps the room that the text had.
    step(&mut d, |d| d.code_editor_mut(n).unwrap().set_text("one"));
    assert_eq!(mark(&d, n), None);
    assert_eq!(d.scroll_range(scroll), Some((0.0, 0.0)));
    assert_eq!(map(&d, n), at);
}

#[test]
fn its_picture_has_the_colors_of_the_text() {
    let (mut d, n) = page("theme=Night", "let\n// one\nplain\n\n");
    let all = |color: [u8; 3], of: &[[u8; 4]]| {
        of.iter()
            .any(|c| (0..3).all(|i| (c[i] > 0) == (color[i] > 0)) && c[3] > 0)
    };
    assert!(all([1, 0, 0], &colors(&d, n, 0)));
    assert!(all([0, 1, 0], &colors(&d, n, 1)));
    assert!(all([1, 1, 1], &colors(&d, n, 2)));
    assert_eq!(colors(&d, n, 3), [[0; 4]]);
    // What's selected is in it, on a whole line at half of that where it goes on to the next.
    step(&mut d, |d| {
        d.code_editor_mut(n)
            .unwrap()
            .set_selections([Selection::new(Place::new(2, 0), Place::new(3, 0))])
    });
    assert!(!colors(&d, n, 2).contains(&[0; 4]) || colors(&d, n, 2).len() > 2);
    assert_ne!(colors(&d, n, 2), colors(&d, n, 3));
    step(&mut d, |d| d.set_attr(n, "theme", None));
    assert!(!all([1, 0, 0], &colors(&d, n, 0)), "{:?}", colors(&d, n, 0));
}

#[test]
fn a_press_goes_there_and_the_mark_can_be_pulled() {
    let (mut d, n) = page("theme=Night", &lines(400));
    let at = map(&d, n);
    let x = at.x + 20.0;
    step(&mut d, |d| down(d, (x, 101.0)));
    step(&mut d, |d| up(d, (x, 101.0)));
    // The 51st line is in the middle, and the cursor is where it was.
    assert_eq!(top(&d, n), 50.5 * 19.0 - 95.0);
    assert_eq!(caret(&d, n), (0, 0));
    let held = mark(&d, n).unwrap();
    let y = held.y + 4.0;
    step(&mut d, |d| down(d, (x, y)));
    assert!(has(&d, n, "active"));
    let before = top(&d, n);
    step(&mut d, |d| moved(d, (x, y + 30.0)));
    let pulled = top(&d, n);
    assert!(pulled > before + 30.0 * 19.0, "{pulled}");
    assert!((mark(&d, n).unwrap().y - held.y - 30.0).abs() < 2.0);
    // Far beside it, it's as if it was never pulled on Windows.
    step(&mut d, |d| moved(d, (x - 200.0, y + 30.0)));
    assert_eq!(top(&d, n), if cfg!(windows) { before } else { pulled });
    step(&mut d, |d| moved(d, (x, y + 30.0)));
    assert_eq!(top(&d, n), pulled);
    step(&mut d, |d| up(d, (x, y + 30.0)));
    assert!(!has(&d, n, "active"));
    step(&mut d, |d| moved(d, (x, y)));
    assert_eq!(top(&d, n), pulled);
}

#[test]
fn the_mark_goes_where_a_finger_does() {
    let (mut d, n) = page("theme=Night", &lines(400));
    let x = map(&d, n).x + 20.0;
    let button = Button::Primary;
    let under = |d: &Document, y: f32| {
        let mark = mark(d, n).unwrap();
        assert!((mark.y + mark.h / 2.0 - y).abs() < 2.0, "{mark:?} {y}");
    };
    step(&mut d, |d| {
        let pointer = Pointer::touch(1, x, 100.0);
        d.input(User::FIRST, Input::PointerDown { pointer, button })
    });
    under(&d, 100.0);
    assert!(has(&d, n, "active"));
    for y in [130.0, 131.0, 60.0] {
        step(&mut d, |d| {
            d.input(User::FIRST, Input::PointerMove(Pointer::touch(1, x, y)))
        });
        under(&d, y);
    }
    let pointer = Pointer::touch(1, x, 60.0);
    step(&mut d, |d| d.input(User::FIRST, Input::PointerUp { pointer, button }));
    under(&d, 60.0);
    assert!(!has(&d, n, "active"));
    assert_eq!(caret(&d, n), (0, 0));
}

#[test]
fn the_mark_is_seen_for_a_while_after_scrolling() {
    let (mut d, n) = page("theme=Night", &lines(400));
    assert!(!has(&d, n, "seen"));
    let scroll = scroll_box(&d, n);
    d.set_time(10.0);
    step(&mut d, |d| d.scroll_set(scroll, (0.0, 300.0)));
    assert!(has(&d, n, "seen"));
    step(&mut d, |d| d.set_time(10.3));
    assert!(has(&d, n, "seen"));
    step(&mut d, |d| d.set_time(10.6));
    assert!(!has(&d, n, "seen"));
}

#[test]
fn a_page_can_go_without_it() {
    let (mut d, n) = page("theme=Night minimap=off", &lines(100));
    assert_eq!(part(&d, n, "ruin-code-minimap"), None);
    step(&mut d, |d| d.set_attr(n, "minimap", Some("on")));
    assert!(map(&d, n).w > 40.0);
    assert_eq!(d.media.sources.len(), 1);
    let odd = |d: &Document| -> Vec<&'static str> {
        let mut all: Vec<_> = d.diagnostics().iter().map(|d| d.code).collect();
        all.retain(|&c| c != "unquoted-attribute");
        all
    };
    assert_eq!(odd(&d), [""; 0]);
    step(&mut d, |d| d.set_attr(n, "minimap", Some("off")));
    assert_eq!(part(&d, n, "ruin-code-minimap"), None);
    assert_eq!(d.media.sources.len(), 0);
    step(&mut d, |d| d.set_attr(n, "minimap", Some("left")));
    assert_eq!(odd(&d), ["code-minimap"]);
    step(&mut d, |d| d.remove(n));
    assert_eq!(d.media.sources.len(), 0);
}
