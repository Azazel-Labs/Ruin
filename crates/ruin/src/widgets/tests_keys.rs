//! Tests of a slider's keys and a picker's: the arrows, typing, a gamepad's directions, and what a screen reader hears.

use crate::document::{AccessAction, Role};
use crate::document::{Button, Input, Key, KeyOutcome, PadButton, Pointer, User};

use super::tests_tools::{mounted, run};
use super::*;

fn key(doc: &mut Document, key: Key) {
    for down in [true, false] {
        let shift = false;
        doc.input(User::FIRST, Input::Nav { key, down, shift });
    }
}

fn has_class(doc: &Document, n: NodeId, class: &str) -> bool {
    crate::components::menu::has_class(doc, n, class)
}

fn click_on(doc: &mut Document, n: NodeId) {
    let r = doc.drawn_rect(n).unwrap();
    let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let button = Button::Primary;
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(User::FIRST, Input::PointerDown { pointer, button });
    doc.input(User::FIRST, Input::PointerUp { pointer, button });
}

const FRUIT: [&str; 4] = ["Apple", "Banana", "Blueberry", "Cherry"];
const MANY: [&str; 10] = [
    "apple",
    "apricot",
    "banana",
    "blueberry",
    "cherry",
    "date",
    "elderberry",
    "fig",
    "grape",
    "Banyan",
];

struct App {
    doc: Document,
    ui: Ui,
    speed: Var<f32>,
    fruit: Var<usize>,
    more: Var<usize>,
    /// The slider's track, and the pickers' button and popup.
    track: NodeId,
    pick: (NodeId, NodeId),
    long: (NodeId, NodeId),
}

impl App {
    fn new() -> App {
        let (mut doc, mut ui) = mounted();
        let (speed, fruit, more) = (ui.var(0.5), ui.var(1usize), ui.var(0usize));
        let root = ui.root();
        let slider = ui.slider(&mut doc, root, "Speed", &speed, 0.0..=1.0);
        let pick = ui.combo(&mut doc, root, "Fruit", &fruit, &FRUIT);
        let long = ui.combo(&mut doc, root, "More", &more, &MANY);
        let part = |n, i| doc.tree().children(n).nth(i).unwrap();
        let mut app = App {
            track: doc
                .tree()
                .children(slider)
                .find(|&n| doc.attr(n, "role").is_some())
                .unwrap(),
            pick: (part(pick, 0), part(pick, 1)),
            long: (part(long, 0), part(long, 1)),
            doc,
            ui,
            speed,
            fruit,
            more,
        };
        app.run();
        app
    }

    /// What the keys did, and the focus where they sent it.
    fn run(&mut self) {
        for _ in 0..3 {
            run(&mut self.ui, &mut self.doc);
        }
    }

    fn key(&mut self, k: Key) {
        key(&mut self.doc, k);
        self.run();
    }

    fn text(&mut self, text: &str) {
        self.doc.input(User::FIRST, Input::Text(text));
        self.run();
    }

    fn focus(&mut self, n: NodeId) {
        self.doc.focus(User::FIRST, Some(n), FocusFrom::Keyboard);
        self.run();
    }

    /// The label of the option with the focus.
    fn at(&self) -> String {
        let f = self.doc.focused(User::FIRST).unwrap();
        assert!(has_class(&self.doc, f, "ru-option"), "{} has it", self.doc.selector(f));
        crate::components::combo::label(&self.doc, f)
    }

    /// What's in the search box with the focus.
    fn at_field(&self) -> &str {
        self.doc.value(self.doc.focused(User::FIRST).unwrap()).unwrap()
    }

    /// How many of the long picker's options are shown.
    fn long_shown(&self) -> usize {
        crate::components::combo::options(&self.doc, self.long.1).count()
    }

    fn is_open(&self) -> bool {
        let open = has_class(&self.doc, self.pick.1, "open");
        assert_eq!(
            self.doc.attr(self.pick.0, "aria-expanded"),
            Some(if open { "true" } else { "false" })
        );
        open
    }
}

#[test]
fn a_slider_follows_the_keys() {
    let mut app = App::new();
    app.focus(app.track);
    for (k, to) in [
        (Key::Right, 0.51),
        (Key::Up, 0.52),
        (Key::Left, 0.51),
        (Key::Down, 0.5),
        (Key::PageUp, 0.6),
        (Key::PageDown, 0.5),
        (Key::End, 1.0),
        (Key::Home, 0.0),
    ] {
        app.key(k);
        assert_eq!(app.speed.get(), to, "after {k:?}");
        assert_eq!(
            app.doc.focused(User::FIRST),
            Some(app.track),
            "{k:?} keeps the focus on it"
        );
    }
    // At its end already.
    app.key(Key::Left);
    assert_eq!(app.speed.get(), 0.0);
    app.key(Key::Tab);
    assert_eq!(app.doc.focused(User::FIRST), Some(app.pick.0));
}

#[test]
fn a_slider_written_right_to_left_fills_from_the_right() {
    let mut app = App::new();
    let root = app.doc.element_by_id("ui").unwrap();
    app.doc.set_attr(root, "dir", Some("rtl"));
    app.focus(app.track);
    app.key(Key::Left);
    assert_eq!(app.speed.get(), 0.51);
    app.key(Key::Right);
    app.key(Key::Right);
    assert_eq!(app.speed.get(), 0.49);
    app.key(Key::Up);
    assert_eq!(app.speed.get(), 0.5);
}

#[test]
fn a_gamepad_steps_sliders_and_opens_pickers() {
    let mut app = App::new();
    let press = |app: &mut App, button| {
        for down in [true, false] {
            app.doc.input(User::FIRST, Input::Pad { button, down });
        }
        app.run();
    };
    app.focus(app.track);
    press(&mut app, PadButton::Right);
    assert_eq!(app.speed.get(), 0.51);
    // In a pad's page, Up and Down go from control to control.
    let root = app.doc.element_by_id("ui").unwrap();
    app.doc.set_attr(root, "navkeys", Some("dpad"));
    press(&mut app, PadButton::Down);
    assert_eq!(
        (app.speed.get(), app.doc.focused(User::FIRST)),
        (0.51, Some(app.pick.0))
    );
    press(&mut app, PadButton::Down);
    assert_eq!(app.doc.focused(User::FIRST), Some(app.long.0));
    press(&mut app, PadButton::Up);
    assert!(!app.is_open());
    press(&mut app, PadButton::South);
    assert!(app.is_open());
    assert_eq!(app.at(), "Banana");
    press(&mut app, PadButton::Down);
    press(&mut app, PadButton::South);
    assert_eq!((app.fruit.get(), app.is_open()), (2, false));
    press(&mut app, PadButton::South);
    press(&mut app, PadButton::East);
    assert_eq!((app.fruit.get(), app.is_open()), (2, false));
    assert_eq!(app.doc.focused(User::FIRST), Some(app.pick.0));
}

#[test]
fn a_picker_follows_the_keys() {
    let mut app = App::new();
    app.focus(app.pick.0);
    app.key(Key::Down);
    assert!(app.is_open());
    assert_eq!(app.at(), "Banana", "the one chosen");
    // It stops at its ends.
    for (k, to) in [
        (Key::Down, "Blueberry"),
        (Key::Down, "Cherry"),
        (Key::Down, "Cherry"),
        (Key::Home, "Apple"),
        (Key::Up, "Apple"),
        (Key::End, "Cherry"),
        (Key::PageUp, "Apple"),
        (Key::PageDown, "Cherry"),
    ] {
        app.key(k);
        assert_eq!(app.at(), to, "after {k:?}");
    }
    assert_eq!(app.fruit.get(), 1, "nothing's chosen until Enter");
    app.key(Key::Enter);
    assert_eq!((app.fruit.get(), app.is_open()), (3, false));
    assert_eq!(app.doc.focused(User::FIRST), Some(app.pick.0));
    // Escape gives up, and the focus goes back to the button.
    app.key(Key::Enter);
    app.key(Key::Up);
    app.key(Key::Escape);
    assert_eq!((app.fruit.get(), app.is_open()), (3, false));
    assert_eq!(app.doc.focused(User::FIRST), Some(app.pick.0));
    // Tab closes it, and goes on.
    app.key(Key::Up);
    assert!(app.is_open());
    app.key(Key::Tab);
    assert_eq!((app.fruit.get(), app.is_open()), (3, false));
    assert_eq!(app.doc.focused(User::FIRST), Some(app.long.0));
}

#[test]
fn typing_goes_to_an_option() {
    let mut app = App::new();
    app.focus(app.pick.0);
    app.text("bl");
    assert!(app.is_open());
    assert_eq!(app.at(), "Blueberry");
    app.key(Key::Home);
    app.text("c");
    assert_eq!(app.at(), "Cherry");
    app.key(Key::Enter);
    assert_eq!((app.fruit.get(), app.is_open()), (3, false));
}

#[test]
fn a_long_pickers_search_box_and_options_share_the_keys() {
    let mut app = App::new();
    app.focus(app.long.0);
    app.key(Key::Down);
    let field = app.doc.focused(User::FIRST).unwrap();
    assert!(app.doc.is_text_field(field));
    app.key(Key::Down);
    assert_eq!(app.at(), "apple");
    app.key(Key::Up);
    assert_eq!(app.doc.focused(User::FIRST), Some(field));
    app.text("ban");
    app.key(Key::Down);
    assert_eq!(app.at(), "banana");
    app.key(Key::Down);
    app.key(Key::Enter);
    assert_eq!(app.more.get(), 9);
    assert_eq!(app.doc.focused(User::FIRST), Some(app.long.0));
    // Typing on the button types in the box, and Enter there takes the first one found.
    app.text("gr");
    assert_eq!(app.at_field(), "gr");
    app.text("a");
    assert_eq!(app.at_field(), "gra");
    assert_eq!(app.long_shown(), 1);
    app.key(Key::Enter);
    assert_eq!(app.more.get(), 8);
    assert!(!has_class(&app.doc, app.long.1, "open"));
    assert_eq!(app.doc.focused(User::FIRST), Some(app.long.0));
}

#[test]
fn a_screen_reader_hears_and_works_them() {
    let mut app = App::new();
    let tree = app.doc.access_tree(User::FIRST);
    let s = tree.get(app.track).unwrap();
    assert_eq!(
        (s.role, s.name.as_str(), s.value.as_deref()),
        (Role::Slider, "Speed", Some("0.50"))
    );
    let range = s.range.unwrap();
    assert_eq!((range.min, range.value, range.max), (Some(0.0), 0.5, Some(1.0)));
    let c = tree.get(app.pick.0).unwrap();
    assert_eq!(
        (c.role, c.name.as_str(), c.value.as_deref()),
        (Role::ComboBox, "Fruit", Some("Banana"))
    );
    assert_eq!(c.expanded, Some(false));
    assert_ne!(
        app.doc.access_action(User::FIRST, app.track, AccessAction::Increment),
        KeyOutcome::Ignored
    );
    app.run();
    assert_eq!(app.speed.get(), 0.51);
    app.doc.access_action(User::FIRST, app.pick.0, AccessAction::Expand);
    app.run();
    assert!(app.is_open());
    let tree = app.doc.access_tree(User::FIRST);
    assert_eq!(tree.get(app.pick.0).unwrap().expanded, Some(true));
    let options: Vec<_> = tree
        .with_role(Role::ListBoxOption)
        .map(|n| (n.name.clone(), n.selected))
        .collect();
    assert_eq!(options.len(), 4);
    assert_eq!(options[1], ("Banana".into(), Some(true)));
    assert_eq!(options[2], ("Blueberry".into(), Some(false)));
}

#[test]
fn a_click_opens_a_picker_for_the_keys() {
    let mut app = App::new();
    let button = app.pick.0;
    click_on(&mut app.doc, button);
    app.run();
    assert_eq!(app.at(), "Banana");
    app.key(Key::Down);
    app.key(Key::Space);
    assert_eq!((app.fruit.get(), app.is_open()), (2, false));
}
