//! An editor's text as its value, and the ways a program keeps one in step with a value of its own.

use super::*;
use crate::Change;

#[test]
fn its_value_is_its_text_after_every_change() {
    let (mut d, n) = page("", "let a\r\nlet b\r\n");
    assert_eq!(d.value(n), Some("let a\r\nlet b\r\n"));
    for (mods, name) in [
        ("", "x"),
        ("", "Enter"),
        ("c", "d"),
        ("c", "/"),
        ("c", "z"),
        ("c", "y"),
        ("sa", "ArrowDown"),
        ("c", "x"),
        ("", "Backspace"),
    ] {
        let before = d.value(n).unwrap().to_owned();
        key(&mut d, mods, name);
        assert_eq!(d.value(n).unwrap(), text(&d, n), "{mods} {name}");
        if (mods, name) != ("c", "d") {
            assert_ne!(d.value(n).unwrap(), before, "{mods} {name}");
        }
    }
    // The same text again, whatever its lines end with if most of them don't say otherwise, is no change.
    let now = text(&d, n);
    assert_eq!(d.set_value(n, &now), Change::Unchanged);
    assert!(d.code_editor(n).unwrap().can_undo());
    // Another is a new file.
    assert_eq!(d.set_value(n, "if 1"), Change::Changed);
    assert_eq!(d.value(n), Some("if 1"));
    assert!(!d.code_editor(n).unwrap().can_undo());
}

#[test]
fn a_page_loaded_again_keeps_what_was_typed() {
    let html = |text: &str| {
        format!("<html><body><code-editor id=code>{text}</code-editor><code-editor>other</code-editor></body></html>")
    };
    let mut old = Document::from_html("p", &html("let a = 1;\nlet b = 2;"));
    let n = old.element_by_id("code").unwrap();
    let editor = old.code_editor_mut(n).unwrap();
    editor.set_selections([Selection::at(Place::new(1, 0))]);
    editor.type_text("// ");
    let mut next = Document::from_html("p", &html("let a = 1;\nlet b = 2;"));
    next.keep_state_from(&old);
    let n = next.element_by_id("code").unwrap();
    assert_eq!(next.value(n), Some("let a = 1;\n// let b = 2;"));
    assert_eq!(caret(&next, n), (1, 3));
    // Text that the page's file has changed is the file's.
    let mut next = Document::from_html("p", &html("let c = 1;"));
    next.keep_state_from(&old);
    assert_eq!(next.value(next.element_by_id("code").unwrap()), Some("let c = 1;"));
}

#[cfg(feature = "im")]
#[test]
fn immediate_mode_keeps_a_string_in_step() {
    use crate::im::{CodeOptions, Context};
    let mut d = Document::new();
    let mut im = Context::new(&mut d);
    let mut source = String::from("let a");
    let mut frame = |d: &mut Document, source: &mut String, options: CodeOptions<'_>| {
        let mut out = None;
        im.frame(d, |ui| out = Some(ui.code_editor("Source", source, options)));
        d.update(viewport());
        out.unwrap()
    };
    let plain = CodeOptions::new("");
    let made = frame(&mut d, &mut source, plain);
    let n = d.tree().node(made.node()).first_child().unwrap();
    assert_eq!(d.value(n), Some("let a"));
    d.focus(User::FIRST, Some(n), FocusFrom::Script);
    for (mods, name) in [("", "x"), ("", "Enter"), ("c", "z")] {
        key(&mut d, mods, name);
        assert!(frame(&mut d, &mut source, plain).changed(), "{mods} {name}");
        assert_eq!(source, d.value(n).unwrap());
    }
    let board = Board::default();
    *board.0.lock().unwrap() = Some("pasted".into());
    d.set_clipboard(Some(Box::new(board)));
    key(&mut d, "c", "v");
    assert!(frame(&mut d, &mut source, plain).changed());
    assert!(source.contains("pasted"), "{source}");
    assert!(!frame(&mut d, &mut source, plain).changed());
    source = String::from("other");
    assert!(!frame(&mut d, &mut source, plain).changed());
    assert_eq!(d.value(n), Some("other"));
    // What it's for can change from one frame to the next.
    frame(&mut d, &mut source, plain.read_only(true));
    key(&mut d, "", "y");
    assert!(!frame(&mut d, &mut source, plain).changed());
    assert_eq!(source, "other");
    key(&mut d, "", "y");
    assert!(frame(&mut d, &mut source, plain).changed());
    assert_eq!(d.diagnostics(), vec![]);
}

#[cfg(feature = "im")]
#[test]
fn a_response_stands_for_its_editor() {
    use crate::code::{Answers, Ask, Hover, HoverPart, Problem, Severity};
    use crate::im::{CodeOptions, Context};
    let mut d = Document::new();
    let mut im = Context::new(&mut d);
    let mut source = String::from("count = 1;");
    let answers = Answers {
        hovers: true,
        ..Answers::default()
    };
    let mut control = None;
    im.frame(&mut d, |ui| {
        let options = CodeOptions::new("").answers(answers);
        control = Some(ui.code_editor("Source", &mut source, options).node());
    });
    d.update(viewport());
    let control = control.unwrap();
    let editor = d.code_editor_mut(control).unwrap();
    assert_eq!(editor.answers(), answers);
    let word = Place::new(0, 0)..Place::new(0, 5);
    let problem = Problem::new(word, Severity::Error, "no such thing");
    assert_eq!(editor.set_problems([problem]), Change::Changed);
    assert_eq!(d.reveal_code(control), Change::Changed);
    let n = d.tree().node(control).first_child().unwrap();
    assert_eq!(d.code_editor(n).unwrap().problems().len(), 1);
    // What's asked names the editor itself.
    d.focus(User::FIRST, Some(n), FocusFrom::Script);
    key(&mut d, "c", "k");
    key(&mut d, "c", "i");
    d.update(viewport());
    let (asks, question) = d.take_code_question().unwrap();
    assert_eq!((asks, question.ask), (n, Ask::Hover));
    let hover = Hover::new([HoverPart::Text("How many".into())]);
    let editor = d.code_editor_mut(control).unwrap();
    assert_eq!(editor.answer_hover(question.id, hover), Change::Changed);
}

#[cfg(feature = "widgets")]
#[test]
fn widgets_keep_a_var_in_step() {
    use crate::widgets::{CodeOptions, Ui, ui};
    let mut d = Document::new();
    let mut ui = Ui::new(&mut d);
    let app = ui.root();
    let source = ui.var(String::from("let a"));
    ui! { &mut ui, &mut d, app; [source]
        code_editor("Source", source, CodeOptions::new("").read_only(false))
        text("{} bytes", source.with(String::len))
    }
    ui.update(&mut d);
    d.update(viewport());
    let n = (d.tree().descendants(app)).filter(|&n| d.code_editor(n).is_some());
    // The control, which stands for the editor in it, and the editor.
    let [_, n] = n.collect::<Vec<_>>()[..] else {
        panic!("a control and an editor");
    };
    d.focus(User::FIRST, Some(n), FocusFrom::Script);
    key(&mut d, "", "x");
    ui.update(&mut d);
    assert_eq!(source.get(), d.value(n).unwrap());
    assert_eq!(source.with(String::len), 6);
    assert!(d.text_content(app).contains("6 bytes"));
    source.set(String::from("other"));
    ui.update(&mut d);
    assert_eq!(d.value(n), Some("other"));
}

#[cfg(feature = "bind")]
#[test]
fn a_page_binds_its_value_both_ways_and_leaves_the_braces_in_code() {
    use crate::bind::{Bindings, Model};
    let mut d = Document::from_html(
        "p",
        "<html><body><code-editor id='code' value='{source}'></code-editor><b id='size'>{source}</b>\
         <code-editor id='own'>fn a() { b }</code-editor>{if shown}<code-editor id='inside'>{ c }</code-editor>{/if}</body></html>",
    );
    assert_eq!(d.diagnostics(), vec![]);
    let mut binds = Bindings::new();
    let source = binds.var(String::from("let a"));
    let shown = binds.var(false);
    let model = Model::new(&binds);
    model.value("source", &source).value("shown", &shown);
    let root = d.tree().root();
    assert_eq!(model.bind(&mut binds, &mut d, root).errors, vec![]);
    binds.flush(&mut d);
    let n = d.element_by_id("code").unwrap();
    assert_eq!(d.value(n), Some("let a"));
    assert_eq!(d.value(d.element_by_id("own").unwrap()), Some("fn a() { b }"));
    d.code_editor_mut(n)
        .unwrap()
        .set_selections([Selection::at(Place::new(0, 5))]);
    d.focus(User::FIRST, Some(n), FocusFrom::Script);
    d.update(viewport());
    d.set_event_log(true);
    key(&mut d, "", "x");
    binds.take_events(&d, d.events());
    binds.flush(&mut d);
    assert_eq!(source.get(), "let ax");
    assert_eq!(d.text_content(d.element_by_id("size").unwrap()), "let ax");
    shown.set(true);
    source.set(String::from("other"));
    binds.flush(&mut d);
    assert_eq!(d.value(n), Some("other"));
    assert_eq!(d.value(d.element_by_id("inside").unwrap()), Some("{ c }"));
}
