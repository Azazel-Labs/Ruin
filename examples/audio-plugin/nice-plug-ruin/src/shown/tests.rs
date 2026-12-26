use std::sync::Mutex;

use ruin::document::ElementDef;
use ruin::{Button, Input, KeyEvent, Modifiers, Pointer, Viewport, WHEEL_LINE};

use super::*;
use crate::params::Control;

const HTML: &str = r#"<body>
    <a-knob data-param="cutoff" style="color: red"><input data-param-text></a-knob>
    <p data-param-text="cutoff">-</p>
</body>"#;
const CSS: &str = "body { margin: 0 }
    a-knob { display: block; width: 100px; height: 120px }
    input { display: block; box-sizing: border-box; width: 100px; height: 20px; margin: 0; border: 0; padding: 0 }";

/// A parameter from 0 to 200 Hz, and what the host heard of it.
#[derive(Default)]
struct Cutoff(Mutex<(f32, Vec<String>)>);

impl Cutoff {
    fn heard(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().1)
    }
}

impl Control for Arc<Cutoff> {
    fn name(&self) -> &str {
        "cutoff"
    }
    fn value(&self) -> f32 {
        self.0.lock().unwrap().0
    }
    fn default_value(&self) -> f32 {
        0.5
    }
    fn text(&self) -> String {
        format!("{:.0} Hz", self.value() * 200.0)
    }
    fn parse(&self, text: &str) -> Option<f32> {
        Some(text.trim_end_matches(" Hz").parse::<f32>().ok()? / 200.0)
    }
    fn step(&self, value: f32, up: bool, fine: bool) -> f32 {
        let by = if fine { 0.01 } else { 0.1 };
        if up { value + by } else { value - by }
    }
    fn begin(&self) {
        self.0.lock().unwrap().1.push("begin".into());
    }
    fn set(&self, value: f32) {
        let mut held = self.0.lock().unwrap();
        held.0 = value;
        held.1.push(format!("{value:.3}"));
    }
    fn end(&self) {
        self.0.lock().unwrap().1.push("end".into());
    }
}

struct Editor {
    shown: Shown<()>,
    controls: Arc<Controls>,
    cutoff: Arc<Cutoff>,
    time: f64,
}

impl Editor {
    fn open() -> Editor {
        let page = Page::new((100.0, 200.0), HTML, CSS).knob("a-knob", ElementDef::new());
        let cutoff = Arc::new(Cutoff::default());
        let controls = Arc::new(Controls::new(vec![Box::new(cutoff.clone())]));
        let mut editor = Editor {
            shown: Shown::new(&page, page.text(), &controls),
            controls,
            cutoff,
            time: 0.0,
        };
        editor.frame();
        editor
    }

    fn frame(&mut self) {
        self.time += 1.0;
        self.shown.advance(&(), &self.controls, 1.0);
        self.shown.doc.set_time(self.time);
        self.shown.doc.update(Viewport {
            width: 100.0,
            height: 200.0,
            auto_height: false,
        });
    }

    fn input(&mut self, input: Input<'_>) {
        self.shown.doc.input(USER, input);
        self.shown.follow_input(&self.controls);
    }

    fn mouse(&mut self, y: f32) {
        self.input(Input::PointerMove(Pointer::mouse(50.0, y)));
    }

    fn button(&mut self, y: f32, down: bool) {
        let (pointer, button) = (Pointer::mouse(50.0, y), Button::Primary);
        self.input(if down {
            Input::PointerDown { pointer, button }
        } else {
            Input::PointerUp { pointer, button }
        });
    }

    fn click(&mut self, y: f32) {
        self.mouse(y);
        self.button(y, true);
        self.button(y, false);
    }

    fn typed(&mut self, text: &str) {
        for c in text.chars() {
            let mut buffer = [0; 4];
            self.input(Input::Text(c.encode_utf8(&mut buffer)));
        }
    }

    fn key(&mut self, key: &str) {
        self.input(Input::Key(KeyEvent::down(key, key)));
        self.input(Input::Key(KeyEvent::up(key, key)));
    }

    /// What the knob, its field and the paragraph show.
    fn shows(&mut self) -> [String; 3] {
        self.frame();
        let doc = &self.shown.doc;
        let of = |i: usize| self.shown.follows[i].node;
        let tree = doc.tree();
        let text = tree.descendants(of(2)).filter_map(|n| tree.node(n).text()).collect();
        [
            doc.attr(of(0), "style").unwrap().to_owned(),
            doc.value(of(1)).unwrap().to_owned(),
            text,
        ]
    }
}

#[test]
fn the_page_shows_what_the_host_sets() {
    let mut editor = Editor::open();
    assert_eq!(editor.shows(), ["color: red; --value: 0", "0 Hz", "0 Hz"]);
    editor.cutoff.0.lock().unwrap().0 = 0.25;
    assert_eq!(editor.shows(), ["color: red; --value: 0.25", "50 Hz", "50 Hz"]);
    assert!(editor.cutoff.heard().is_empty(), "the host has its own word back");
}

#[test]
fn a_drag_is_one_gesture() {
    let mut editor = Editor::open();
    editor.mouse(80.0);
    editor.button(80.0, true);
    editor.mouse(71.0);
    editor.mouse(62.0);
    editor.button(62.0, false);
    editor.mouse(10.0);
    assert_eq!(editor.cutoff.heard(), ["begin", "0.050", "0.100", "end"]);
    assert_eq!(editor.shows()[1], "20 Hz");
}

#[test]
fn shift_turns_finely_and_a_double_click_goes_back() {
    let mut editor = Editor::open();
    let shift = KeyEvent::up("Unidentified", "").with_mods(Modifiers::new(true, false, false, false));
    editor.input(Input::Key(shift));
    editor.mouse(80.0);
    editor.button(80.0, true);
    editor.mouse(62.0);
    editor.button(62.0, false);
    assert_eq!(editor.cutoff.heard(), ["begin", "0.013", "end"]);
    editor.frame();
    editor.click(80.0);
    editor.click(80.0);
    assert_eq!(editor.cutoff.heard(), ["begin", "end", "begin", "0.500", "end"]);
}

#[test]
fn the_wheel_steps() {
    let mut editor = Editor::open();
    editor.mouse(80.0);
    editor.input(Input::Wheel {
        dx: 0.0,
        dy: -WHEEL_LINE,
    });
    assert_eq!(editor.cutoff.heard(), ["begin", "0.100", "end"]);
}

#[test]
fn a_typed_value_goes_to_the_host_once() {
    let mut editor = Editor::open();
    assert_eq!(editor.shown.typing(), None);
    editor.click(10.0);
    assert!(editor.shown.typing().is_some());
    editor.typed("150");
    assert_eq!(editor.cutoff.heard(), [""; 0], "not while it's typed");
    // What the host does meanwhile doesn't take the text away.
    editor.cutoff.0.lock().unwrap().0 = 0.1;
    assert_eq!(editor.shows()[1], "150");
    editor.key("Enter");
    assert_eq!(editor.shown.typing(), None, "the host has its keys again");
    assert_eq!(editor.cutoff.heard(), ["begin", "0.750", "end"]);
    assert_eq!(editor.shows()[1..], ["150 Hz", "150 Hz"]);
    editor.key("Enter");
    assert!(editor.cutoff.heard().is_empty());
}

#[test]
fn escape_and_nonsense_change_nothing() {
    let mut editor = Editor::open();
    for (text, key) in [("150", "Escape"), ("loud", "Enter")] {
        editor.click(10.0);
        editor.typed(text);
        editor.key(key);
        assert_eq!(editor.shown.typing(), None, "{key}");
        assert!(editor.cutoff.heard().is_empty(), "{key}");
        assert_eq!(editor.shows()[1], "0 Hz", "{key}");
    }
}

#[test]
fn an_editor_closed_mid_drag_lets_go() {
    let mut editor = Editor::open();
    editor.mouse(80.0);
    editor.button(80.0, true);
    let cutoff = editor.cutoff.clone();
    drop(editor);
    assert_eq!(cutoff.heard(), ["begin", "end"]);
}
