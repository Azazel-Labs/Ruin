//! The code editor on a page: its lines, numbers, cursors and selections, each change as a fresh frame has it.

mod finder;
mod folding;
mod go;
mod headings;
mod hover;
mod minimap;
mod problems;
mod reader;
mod rename;
mod suggestions;
mod ways;

use super::*;
use crate::document::focus::{FocusFrom, User};

/// A look at it, for a person: `RUIN_CODE_PICTURE=<folder of extensions>;<file>;<theme>;<png>`, and with
/// `RUIN_CODE_FIND=<text>` what's found and the find box. `RUIN_CODE_STYLE` is the editor's `style`, and `RUIN_CODE_FOLD` has the
/// numbers of lines to fold, with commas between them. `RUIN_CODE_SUGGEST` is what's typed for a list of suggestions,
/// and `RUIN_CODE_SCROLL` how far down it's scrolled.
#[test]
fn draws_a_picture_when_asked() {
    let Ok(wanted) = std::env::var("RUIN_CODE_PICTURE") else {
        return;
    };
    let [folder, file, theme, png] = wanted.split(';').collect::<Vec<_>>()[..] else {
        panic!()
    };
    let mut extensions = Extensions::new();
    for f in std::fs::read_dir(folder).unwrap().flatten().map(|f| f.path()) {
        let Ok(package) = std::fs::read_to_string(f.join("package.json")) else {
            continue;
        };
        let _ = extensions.add(&package, |file| std::fs::read_to_string(f.join(file)).ok());
    }
    let mut d = Document::from_html(
        "p",
        r#"<html><head><style>body { margin: 0 } code-editor { height: 600px }</style></head><body><code-editor id="code"></code-editor></body></html>"#,
    );
    let n = d.element_by_id("code").unwrap();
    d.set_attr(n, "language", extensions.of_file(file).map(|l| l.id.as_str()));
    d.set_attr(n, "theme", Some(theme));
    d.set_attr(n, "style", std::env::var("RUIN_CODE_STYLE").ok().as_deref());
    d.set_code_extensions(extensions);
    d.set_system_fonts(true);
    d.set_media_resolution(MediaResolution::dppx(2.0).unwrap());
    d.focus(User::FIRST, Some(n), FocusFrom::Script);
    let e = d.code_editor_mut(n).unwrap();
    e.set_text(&std::fs::read_to_string(file).unwrap());
    e.set_selections([
        Selection::new(Place::new(95, 8), Place::new(98, 12)),
        Selection::at(Place::new(101, 4)),
    ]);
    for line in std::env::var("RUIN_CODE_FOLD")
        .iter()
        .flat_map(|lines| lines.split(','))
    {
        e.toggle_fold(line.parse::<usize>().unwrap() - 1, crate::code::FoldWith::Alone);
    }
    d.reveal_code(n);
    let t = std::time::Instant::now();
    d.update(viewport());
    println!("{:?}", t.elapsed());
    for i in 0..3 {
        let t = std::time::Instant::now();
        d.code_editor_mut(n).unwrap().type_text("x");
        println!("{i} {:?} {:?}", d.update(viewport()), t.elapsed());
    }
    println!("{}", d.render_diagnostics(&d.diagnostics()));
    if let Ok(find) = std::env::var("RUIN_CODE_FIND") {
        key(&mut d, "", "Escape");
        key(&mut d, "", "Escape");
        key(&mut d, "c", "h");
        d.input(User::FIRST, Input::Text(&find));
        d.update(viewport());
        key(&mut d, "", "Enter");
        d.update(viewport());
    }
    if std::env::var("RUIN_CODE_PROBLEMS").is_ok() {
        let at = |line, from, to| Place::new(line, from)..Place::new(line, to);
        let e = d.code_editor_mut(n).unwrap();
        let mut unused = crate::code::Problem::new(at(99, 4, 12), crate::code::Severity::Hint, "never used");
        unused.unnecessary = true;
        let mut old = crate::code::Problem::new(at(93, 4, 20), crate::code::Severity::Hint, "going away");
        old.deprecated = true;
        let error = crate::code::Problem::new(
            at(95, 8, 20),
            crate::code::Severity::Error,
            "mismatched types\nexpected `f32`, found `&str`",
        );
        e.set_problems([
            unused,
            old,
            error.from("rustc", "E0308"),
            crate::code::Problem::new(at(94, 8, 20), crate::code::Severity::Warning, "hm"),
            crate::code::Problem::new(at(92, 4, 20), crate::code::Severity::Info, "hm"),
            crate::code::Problem::new(at(91, 4, 20), crate::code::Severity::Hint, "hm"),
        ]);
        e.set_selections([Selection::at(Place::new(95, 2))]);
        if std::env::var("RUIN_CODE_HOVER").is_ok() {
            let places = [Selection::at(Place::new(95, 12))];
            e.set_selections(places);
            e.set_answers(crate::code::Answers {
                hovers: true,
                ..Default::default()
            });
            key(&mut d, "ctrl", "k");
            key(&mut d, "ctrl", "i");
            d.update(viewport());
            let (_, question) = d.take_code_question().unwrap();
            let code = crate::code::HoverPart::Code {
                language: "rust".to_owned(),
                text: "pub fn resolve(&self, name: &str) -> Option<Value>".to_owned(),
            };
            let says = "Finds what a name stands for.\n\nIt looks in the page first, then in what it was given.";
            let says = crate::code::HoverPart::Text(says.to_owned());
            let hover = crate::code::Hover::new([code, says]);
            d.code_editor_mut(n).unwrap().answer_hover(question.id, hover);
            d.update(viewport());
        } else {
            key(&mut d, "", "F8");
        }
        d.update(viewport());
    }
    // What's shown while something is renamed, or for a place that has no definition.
    if let Ok(what) = std::env::var("RUIN_CODE_GO") {
        let e = d.code_editor_mut(n).unwrap();
        e.set_selections([Selection::at(Place::new(95, 12))]);
        e.set_answers(crate::code::Answers {
            definitions: true,
            renames: true,
            ..Default::default()
        });
        // A place that was just gone to, with a link under the mouse.
        let goes = what == "link";
        key(&mut d, "", if goes { "F12" } else { &what });
        d.update(viewport());
        if goes {
            let to = |line, at: Range<usize>| {
                [crate::code::Target::here(
                    Place::new(line, at.start)..Place::new(line, at.end),
                )]
            };
            let (_, question) = d.take_code_question().unwrap();
            let arrives = to(101, 9..16);
            d.code_editor_mut(n).unwrap().answer_definition(question.id, arrives);
            d.update(viewport());
            let at = point(&mut d, n, 92, 14);
            moved(&mut d, at);
            d.input(User::FIRST, Input::Key(KeyEvent::down("Control", "ControlLeft")));
            d.update(viewport());
            let (_, question) = d.take_code_question().unwrap();
            d.code_editor_mut(n)
                .unwrap()
                .answer_definition(question.id, to(5, 0..3));
            d.update(viewport());
        } else if what == "F12" {
            let (_, question) = d.take_code_question().unwrap();
            d.code_editor_mut(n).unwrap().answer_definition(question.id, []);
            d.update(viewport());
            d.set_time(1.0);
        }
        d.update(viewport());
    }
    if let Ok(typed) = std::env::var("RUIN_CODE_SUGGEST") {
        suggestions::offer(&mut d, n, &typed);
        for _ in 0..3 {
            key(&mut d, "", "ArrowDown");
        }
        key(&mut d, "c", " ");
        d.update(viewport());
    }
    if let Ok(y) = std::env::var("RUIN_CODE_SCROLL") {
        let all: Vec<NodeId> = d.tree.descendants(n).collect();
        let scroll = all.into_iter().find(|&c| d.tag_name(c) == Some("ruin-code-scroll"));
        d.scroll_set(scroll.unwrap(), (0.0, y.parse().unwrap()));
        d.update(viewport());
    }
    // The pointer is on the numbers, which shows the arrows.
    if std::env::var("RUIN_CODE_GO").is_err() {
        moved(&mut d, (20.0, 100.0));
        d.update(viewport());
    }
    let frame = d.frame(viewport());
    let image = d.render(&frame, 2.0);
    let file = std::fs::File::create(png).unwrap();
    let mut out = png::Encoder::new(file, image.width, image.height);
    out.set_color(png::ColorType::Rgba);
    out.write_header().unwrap().write_image_data(&image.pixels).unwrap();
}

use crate::code::{Base, Extensions, Place, Selection, Theme};

const GRAMMAR: &str = r#"{"scopeName": "source.c", "patterns": [
    {"match": "//.*", "name": "comment.line"}, {"match": "\\b(if|let)\\b", "name": "keyword"}]}"#;
const RULES: &str = r#"{"comments": {"lineComment": "//"}, "brackets": [["{", "}"], ["(", ")"]],
    "autoClosingPairs": [["{", "}"], ["(", ")"]], "surroundingPairs": [["(", ")"]]}"#;
const THEME: &str = r##"{"name": "Night", "type": "dark", "colors": {"editor.background": "#102030", "editor.foreground": "#eeeeee"},
    "tokenColors": [{"scope": "comment", "settings": {"foreground": "#00ff00", "fontStyle": "italic"}},
    {"scope": "keyword", "settings": {"foreground": "#ff0000", "fontStyle": "bold"}}]}"##;

fn extensions() -> Extensions {
    let mut extensions = Extensions::new();
    extensions.add_grammar("c", GRAMMAR).unwrap();
    extensions.add_rules("c", RULES).unwrap();
    extensions.add_theme(Theme::new(THEME, Base::Dark, |_| None).unwrap());
    extensions
}

/// A page with an editor that has `text` in it, drawn once, with the focus in it.
fn page(attributes: &str, text: &str) -> (Document, NodeId) {
    let mut d = Document::from_html(
        "p",
        &format!(
            "<html><head><style>body {{ margin: 0 }} code-editor {{ height: 190px }}</style></head>\
             <body><code-editor id=code language=c {attributes}></code-editor><input id=next></body></html>"
        ),
    );
    d.set_code_extensions(extensions());
    d.set_platform(Some(Platform::Windows));
    let n = d.element_by_id("code").unwrap();
    d.code_editor_mut(n).unwrap().set_text(text);
    d.focus(User::FIRST, Some(n), FocusFrom::Script);
    d.update(viewport());
    (d, n)
}

fn lines(count: usize) -> String {
    (1..=count).map(|i| format!("let line{i} = {i};\n")).collect()
}

fn text(d: &Document, n: NodeId) -> String {
    d.code_editor(n).unwrap().text().to_string()
}

fn caret(d: &Document, n: NodeId) -> (usize, usize) {
    let caret = d.code_editor(n).unwrap().selections()[0].caret;
    (caret.line, caret.at)
}

/// A key goes down and up, and types what it types, as a host sends it.
fn key(d: &mut Document, mods: &str, key: &str) -> Response {
    let mods = Modifiers {
        ctrl: mods.contains('c'),
        shift: mods.contains('s'),
        alt: mods.contains('a'),
        ..Modifiers::NONE
    };
    let code = match key.chars().next() {
        Some(c) if key.len() == 1 && c.is_ascii_alphabetic() => format!("Key{}", c.to_ascii_uppercase()),
        _ => key.to_owned(),
    };
    let out = d.input(User::FIRST, Input::Key(KeyEvent::down(key, &code).with_mods(mods)));
    if key.chars().count() == 1 && !mods.ctrl && !mods.alt {
        d.input(User::FIRST, Input::Text(key));
    }
    d.input(User::FIRST, Input::Key(KeyEvent::up(key, &code).with_mods(mods)));
    out
}

/// Where a place in the text is drawn.
fn point(d: &mut Document, n: NodeId, line: usize, at: usize) -> (f32, f32) {
    let before = d.code_editor(n).unwrap().selections();
    let editor = d.code_editor_mut(n).unwrap();
    editor.set_selections([Selection::at(Place::new(line, at))]);
    d.update(viewport());
    let r = d.code_caret_rect(n).unwrap();
    d.code_editor_mut(n).unwrap().set_selections(before);
    d.update(viewport());
    (r.x + 1.0, r.y + r.h / 2.0)
}

fn down(d: &mut Document, (x, y): (f32, f32)) -> Response {
    d.input(
        User::FIRST,
        Input::PointerDown {
            pointer: Pointer::mouse(x, y),
            button: Button::Primary,
        },
    )
}

fn up(d: &mut Document, (x, y): (f32, f32)) {
    d.input(
        User::FIRST,
        Input::PointerUp {
            pointer: Pointer::mouse(x, y),
            button: Button::Primary,
        },
    );
}

fn moved(d: &mut Document, (x, y): (f32, f32)) {
    d.input(User::FIRST, Input::PointerMove(Pointer::mouse(x, y)));
}

#[derive(Clone, Default)]
struct Board(Arc<std::sync::Mutex<Option<String>>>);

impl Clipboard for Board {
    fn get_text(&mut self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }
    fn set_text(&mut self, text: &str) {
        *self.0.lock().unwrap() = Some(text.to_owned());
    }
}

#[test]
fn every_change_is_as_a_fresh_frame_has_it() {
    let (mut d, n) = page("theme=Night", &lines(200));
    for typed in ["a", "(", "b", "\u{e9}", ")"] {
        step(&mut d, |d| d.input(User::FIRST, Input::Text(typed)));
    }
    for (mods, k) in [
        ("", "Enter"),
        ("", "Tab"),
        ("s", "ArrowDown"),
        ("ca", "ArrowDown"),
        ("", "Backspace"),
        ("", "PageDown"),
        ("", "PageDown"),
        ("cs", "Home"),
        ("", "Escape"),
        ("c", "End"),
        ("c", "/"),
        ("c", "z"),
        ("c", "ArrowUp"),
        ("c", "a"),
        ("", "x"),
        ("c", "z"),
    ] {
        step(&mut d, |d| key(d, mods, k));
    }
    let scroll = d
        .tree
        .descendants(n)
        .find(|&c| d.tag_name(c) == Some("ruin-code-scroll"))
        .unwrap();
    for y in [0.0, 1000.5, 400.0, 1e6] {
        step(&mut d, |d| d.scroll_set(scroll, (0.0, y)));
    }
    step(&mut d, |d| d.set_attr(n, "theme", None));
    step(&mut d, |d| d.set_attr(n, "language", None));
    step(&mut d, |d| {
        d.set_attr(n, "style", Some("height: 400px; font-size: 20px"))
    });
    step(&mut d, |d| d.focus(User::FIRST, None, FocusFrom::Script));
    step(&mut d, |d| d.code_editor_mut(n).unwrap().set_text("one"));
    step(&mut d, |d| d.set_value(n, "if\n  two"));
    step(&mut d, |d| d.remove(n));
    assert!(d.code_editor(n).is_none());
}

#[test]
fn keys_do_what_vs_code_has_them_do() {
    let (mut d, n) = page("", "let a = 1;\nlet b = 2;\n");
    assert!(matches!(key(&mut d, "", "ArrowDown").outcome, KeyOutcome::Caret(at) if at == n));
    assert_eq!(caret(&d, n), (1, 0));
    assert!(matches!(key(&mut d, "c", "/").outcome, KeyOutcome::Edited(at) if at == n));
    assert_eq!(text(&d, n), "let a = 1;\n// let b = 2;\n");
    // Two keys for one thing: the second one's letter isn't typed.
    assert_eq!(key(&mut d, "c", "k").outcome, KeyOutcome::Pressed);
    key(&mut d, "c", "u");
    assert_eq!(text(&d, n), "let a = 1;\nlet b = 2;\n");
    key(&mut d, "c", "k");
    key(&mut d, "", "q");
    assert_eq!(text(&d, n), "let a = 1;\nlet b = 2;\n");
    key(&mut d, "", "q");
    assert_eq!(text(&d, n), "let a = 1;\nqlet b = 2;\n");
    key(&mut d, "", "Tab");
    assert_eq!(d.focused(User::FIRST), Some(n));
    // Tab leaves once Ctrl+M said so.
    key(&mut d, "c", "m");
    key(&mut d, "", "Tab");
    assert_eq!(d.focused(User::FIRST), d.element_by_id("next"));
}

#[test]
fn a_page_has_its_own_keys() {
    let (mut d, n) = page("", "one\ntwo\n");
    let mut keys = crate::code::Keymap::new(Platform::Windows);
    keys.add(r#"[{"key": "alt+x", "command": "editor.action.deleteLines"}]"#)
        .unwrap();
    d.set_code_keys(keys);
    key(&mut d, "a", "x");
    assert_eq!(text(&d, n), "two\n");
}

#[test]
fn the_mouse_puts_cursors_and_selects() {
    let (mut d, n) = page("", &lines(30));
    let selected = |d: &Document| -> Vec<((usize, usize), (usize, usize))> {
        let all = d.code_editor(n).unwrap().selections();
        all.iter()
            .map(|s| ((s.anchor.line, s.anchor.at), (s.caret.line, s.caret.at)))
            .collect()
    };
    let (a, b) = (point(&mut d, n, 2, 4), point(&mut d, n, 4, 7));
    assert_eq!(down(&mut d, a).outcome, KeyOutcome::Caret(n));
    assert_eq!(selected(&d), [((2, 4), (2, 4))]);
    step(&mut d, |d| moved(d, b));
    assert_eq!(selected(&d), [((2, 4), (4, 7))]);
    up(&mut d, b);
    moved(&mut d, a);
    assert_eq!(selected(&d), [((2, 4), (4, 7))], "it ended with the button");
    // Twice is a word, and three times a line.
    d.set_time(10.0);
    let word = point(&mut d, n, 6, 5);
    down(&mut d, word);
    up(&mut d, word);
    down(&mut d, word);
    up(&mut d, word);
    assert_eq!(selected(&d), [((6, 4), (6, 9))]);
    down(&mut d, word);
    up(&mut d, word);
    assert_eq!(selected(&d), [((6, 0), (7, 0))]);
    // A line's number is for the line, and Alt adds a cursor.
    d.set_time(20.0);
    let number = (5.0, word.1);
    down(&mut d, number);
    up(&mut d, number);
    assert_eq!(selected(&d), [((6, 0), (7, 0))]);
    d.set_time(30.0);
    down(&mut d, a);
    up(&mut d, a);
    d.set_time(40.0);
    let alt = Modifiers {
        alt: true,
        ..Modifiers::NONE
    };
    d.input(User::FIRST, Input::Key(KeyEvent::down("Alt", "AltLeft").with_mods(alt)));
    down(&mut d, b);
    up(&mut d, b);
    assert_eq!(selected(&d).len(), 2);
}

#[test]
fn a_tap_puts_the_cursor_there_and_a_swipe_scrolls() {
    let (mut d, n) = page("", &lines(300));
    let at = point(&mut d, n, 4, 7);
    d.focus(User::FIRST, None, FocusFrom::Script);
    let touch = |x, y| Pointer::touch(1, x, y);
    let button = Button::Primary;
    d.input(
        User::FIRST,
        Input::PointerDown {
            pointer: touch(at.0, at.1),
            button,
        },
    );
    assert_eq!(d.text_input_under_tap(User::FIRST).map(|t| t.field), Some(n));
    d.input(
        User::FIRST,
        Input::PointerUp {
            pointer: touch(at.0, at.1),
            button,
        },
    );
    assert_eq!((d.focused(User::FIRST), caret(&d, n)), (Some(n), (4, 7)));
    d.set_time(5.0);
    d.input(
        User::FIRST,
        Input::PointerDown {
            pointer: touch(at.0, 150.0),
            button,
        },
    );
    d.input(User::FIRST, Input::PointerMove(touch(at.0, 100.0)));
    step(&mut d, |d| d.input(User::FIRST, Input::PointerMove(touch(at.0, 20.0))));
    d.input(
        User::FIRST,
        Input::PointerUp {
            pointer: touch(at.0, 20.0),
            button,
        },
    );
    let scroll = d
        .tree
        .descendants(n)
        .find(|&c| d.tag_name(c) == Some("ruin-code-scroll"));
    assert!(d.media.scroll_offset(scroll.unwrap()).1 > 40.0);
    assert_eq!(caret(&d, n), (4, 7));
}

#[test]
fn a_selection_dragged_past_the_bottom_scrolls() {
    let (mut d, n) = page("", &lines(300));
    let a = point(&mut d, n, 2, 4);
    down(&mut d, a);
    moved(&mut d, (a.0, 230.0));
    assert!(d.moves());
    let mut last = caret(&d, n).0;
    for i in 1..20 {
        step(&mut d, |d| d.set_time(f64::from(i) / 60.0));
        let now = caret(&d, n).0;
        assert!(now >= last);
        last = now;
    }
    assert!(last > 15, "{last}");
    up(&mut d, (a.0, 230.0));
    d.set_time(2.0);
    assert_eq!(caret(&d, n).0, last);
}

#[test]
fn the_clipboard_keeps_cursors_and_lines_apart() {
    let (mut d, n) = page("", "one\ntwo\n");
    let board = Board::default();
    d.set_clipboard(Some(Box::new(board.clone())));
    // Nothing selected is the whole line.
    assert_eq!(key(&mut d, "c", "c").outcome, KeyOutcome::Copied(n));
    key(&mut d, "", "ArrowRight");
    assert_eq!(key(&mut d, "c", "v").outcome, KeyOutcome::Edited(n));
    assert_eq!(text(&d, n), "one\none\ntwo\n");
    *board.0.lock().unwrap() = Some("x\ny".into());
    key(&mut d, "s", "Insert");
    assert_eq!(text(&d, n), "one\nox\nyne\ntwo\n");
    d.undo_text(User::FIRST);
    assert_eq!(text(&d, n), "one\none\ntwo\n");
    assert!(d.can_redo_text(User::FIRST));
    key(&mut d, "c", "a");
    assert_eq!(key(&mut d, "c", "x").outcome, KeyOutcome::Cut(n));
    assert_eq!((text(&d, n).as_str(), d.copied()), ("", "one\none\ntwo\n"));
}

#[test]
fn an_input_method_composes_at_every_cursor() {
    let (mut d, n) = page("", "a\nb\n");
    let ends = [Selection::at(Place::new(0, 1)), Selection::at(Place::new(1, 1))];
    d.code_editor_mut(n).unwrap().set_selections(ends);
    let compose = |text, at| Input::Compose {
        text,
        cursor: Some((at, at)),
    };
    step(&mut d, |d| d.input(User::FIRST, compose("ni", 2)));
    assert_eq!(text(&d, n), "ani\nbni\n");
    step(&mut d, |d| d.input(User::FIRST, compose("ni hao", 3)));
    assert_eq!((text(&d, n).as_str(), caret(&d, n)), ("ani hao\nbni hao\n", (0, 4)));
    step(&mut d, |d| d.input(User::FIRST, Input::Text("\u{4f60}\u{597d}")));
    assert_eq!(text(&d, n), "a\u{4f60}\u{597d}\nb\u{4f60}\u{597d}\n");
    step(&mut d, |d| d.undo_text(User::FIRST));
    assert_eq!(text(&d, n), "a\nb\n");
    step(&mut d, |d| d.input(User::FIRST, compose("ni", 2)));
    step(&mut d, |d| d.input(User::FIRST, compose("", 0)));
    assert_eq!(text(&d, n), "a\nb\n");
    // Leaving takes it back.
    d.input(User::FIRST, compose("ni", 2));
    d.input(User::FIRST, Input::Blur);
    assert_eq!(text(&d, n), "a\nb\n");
}

#[test]
fn one_to_read_only_isnt_changed() {
    let (mut d, n) = page("readonly", "one\n");
    key(&mut d, "", "End");
    for (mods, k) in [
        ("cs", "K"),
        ("c", "Enter"),
        ("c", "Backspace"),
        ("sa", "ArrowDown"),
        ("c", "]"),
        ("", "x"),
        ("", "Enter"),
        ("", "Backspace"),
        ("c", "x"),
        ("c", "/"),
        ("c", "z"),
    ] {
        key(&mut d, mods, k);
    }
    d.input(
        User::FIRST,
        Input::Nav {
            key: Key::Delete,
            down: true,
            shift: false,
        },
    );
    d.paste(User::FIRST, "no");
    assert_eq!(text(&d, n), "one\n");
    key(&mut d, "", "ArrowLeft");
    assert_eq!(caret(&d, n), (0, 2));
    key(&mut d, "", "Tab");
    assert_eq!(d.focused(User::FIRST), d.element_by_id("next"));
}

#[test]
fn a_host_hears_where_its_typed_in() {
    let (mut d, n) = page("", "one\n");
    let input = d.text_input(User::FIRST).unwrap();
    assert_eq!(input.field, n);
    assert!(input.hints.multiline && !input.hints.autocorrect);
    let before = input.caret.x;
    key(&mut d, "", "w");
    d.update(viewport());
    assert!(d.text_input(User::FIRST).unwrap().caret.x > before);
    // Keys for hosts and pads that send what they mean.
    for k in [Key::Right, Key::Enter, Key::Backspace] {
        d.input(
            User::FIRST,
            Input::Nav {
                key: k,
                down: true,
                shift: false,
            },
        );
    }
    assert_eq!((text(&d, n).as_str(), caret(&d, n)), ("wone\n", (0, 2)));
}

/// Where the brackets are marked: the left and top of each, in pixels.
fn bracketed(d: &Document, n: NodeId) -> Vec<(f32, f32)> {
    let on = |&c: &NodeId| d.tag_name(c) == Some("ruin-code-bracket") && d.attr(c, "class") == Some("on");
    let of = |c: NodeId| d.drawn_rect(c).map(|r| (r.x, r.y));
    d.tree.descendants(n).filter(on).filter_map(of).collect()
}

#[test]
fn tab_goes_through_a_snippets_places() {
    let (mut d, n) = page("", "a\n");
    let marks = |d: &Document, tag: &str| {
        let on = |&c: &NodeId| d.tag_name(c) == Some(tag) && d.attr(c, "class") == Some("on");
        let of = |c: NodeId| d.drawn_rect(c).map(|r| r.w);
        d.tree.descendants(n).filter(on).filter_map(of).collect::<Vec<_>>()
    };
    let at = |d: &Document| d.code_editor(n).unwrap().selections()[0].range();
    let range = |line, from, to| Place::new(line, from)..Place::new(line, to);
    step(&mut d, |d| {
        let editor = d.code_editor_mut(n).unwrap();
        editor.insert_snippet("for ${1:i} in ${2} {\n\t$0\n}");
    });
    assert_eq!(at(&d), range(0, 4, 5));
    let places = marks(&d, "ruin-code-place");
    assert!(places.len() == 2 && places[0] > 2.0 && places[1] == 2.0, "{places:?}");
    assert_eq!(marks(&d, "ruin-code-end").len(), 1);
    step(&mut d, |d| key(d, "", "Tab"));
    assert_eq!(at(&d), range(0, 9, 9));
    step(&mut d, |d| key(d, "s", "Tab"));
    assert_eq!(at(&d), range(0, 4, 5));
    step(&mut d, |d| {
        key(d, "", "Tab");
        key(d, "", "Tab");
    });
    assert_eq!(at(&d), range(1, 4, 4));
    assert!(marks(&d, "ruin-code-place").is_empty() && marks(&d, "ruin-code-end").is_empty());
    // It's over, so this one indents.
    step(&mut d, |d| key(d, "", "Tab"));
    assert_eq!(at(&d), range(1, 8, 8));
    step(&mut d, |d| {
        d.code_editor_mut(n).unwrap().insert_snippet("$1,$2");
        key(d, "", "Escape");
    });
    assert!(!d.code_editor(n).unwrap().is_in_snippet());
}

#[test]
fn the_brackets_at_a_cursor_are_marked() {
    let (mut d, n) = page("", "f(a, b) {\n  g(1); // )\n}\n");
    let brackets = [(0, 1), (0, 6), (0, 8), (1, 3), (1, 5), (1, 11), (2, 0)];
    let places = brackets.map(|(line, at)| (point(&mut d, n, line, at), (line, at)));
    let mut at = |cursors: &[(usize, usize)]| {
        let to = cursors.iter().map(|&(line, at)| Selection::at(Place::new(line, at)));
        step(&mut d, |d| d.code_editor_mut(n).unwrap().set_selections(to));
        let on = |(x, y): (f32, f32)| {
            places
                .iter()
                .find(|(at, _)| (at.0 - x).abs() < 2.0 && (y..y + 19.0).contains(&at.1))
        };
        let marks = bracketed(&d, n).into_iter();
        marks
            .map(|mark| on(mark).expect("it's on a bracket").1)
            .collect::<Vec<_>>()
    };
    assert_eq!(at(&[(0, 0)]), []);
    assert_eq!(at(&[(0, 1)]), [(0, 1), (0, 6)]);
    assert_eq!(at(&[(0, 3)]), [(0, 1), (0, 6)]);
    assert_eq!(
        at(&[(1, 12)]),
        [(0, 8), (2, 0)],
        "the one in the comment isn't a bracket"
    );
    assert_eq!(at(&[(1, 1)]), [(0, 8), (2, 0)]);
    assert_eq!(at(&[(1, 4), (1, 5), (2, 1)]), [(0, 8), (1, 3), (1, 5), (2, 0)]);
    let mods = Modifiers {
        ctrl: true,
        shift: true,
        ..Modifiers::NONE
    };
    let down = KeyEvent::down("|", "Backslash").with_mods(mods);
    d.input(User::FIRST, Input::Key(down));
    d.update(viewport());
    assert_eq!(caret(&d, n), (1, 5));
    step(&mut d, |d| d.focus(User::FIRST, None, FocusFrom::Script));
}
