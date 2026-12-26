use super::ClipboardTap;
use crate::document::input::{Button, Input, KeyEvent, Pointer};
use crate::document::{Clipboard, Document, EventKind, KeyOutcome, NodeId, Platform, User, Viewport};
use crate::layout::Rect;
use crate::style::computed::Visibility;

const P1: User = User::FIRST;
/// The clock's step: a phone's frame.
const TICK: f64 = 1.0 / 60.0;

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 800.0,
        auto_height: false,
    }
}

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; padding-top: 100px; font-size: 16px; line-height: 20px }
    p { margin: 0 0 20px 20px }
    input { margin: 0 0 20px 20px; width: 200px; height: 24px; font-size: 16px }
    #plain { margin: 40px 0 }
    .list { margin-top: 40px; height: 60px; overflow-y: scroll }
    .list p { height: 30px; margin: 0 }
</style></head><body>
    <p id="one">Hello there world</p>
    <p id="two">Second <a id="link" href="next.html">line</a> here</p>
    <div id="plain">Not selectable</div>
    <input id="name" value="Ada Lovelace"><input id="empty"><input id="secret" type="password" value="hunter two">
    <button id="b">Press</button>
    <div class="list" id="list"><p id="r1">Row one</p><p id="r2">Row two</p><p>Three</p><p>Four</p><p id="r5">Five</p></div>
</body></html>"#;

/// A page, and a finger on it.
struct Phone {
    doc: Document,
    time: f64,
}

impl Phone {
    fn new(html: &str) -> Phone {
        let mut doc = Document::from_html("touch.html", html);
        doc.set_event_log(true);
        doc.set_time(3.0);
        doc.update(viewport());
        // After a while with nothing moving, the clock's next step is a long one.
        Phone { doc, time: 10.0 }
    }

    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    /// The middle of a word: `nth` of element `name`'s first text's, by the letters before it.
    fn at(&self, name: &str, before: &str, word: &str) -> (f32, f32) {
        let node = self.id(name);
        let frame = self.doc.current().unwrap();
        let t = frame
            .layout
            .texts
            .iter()
            .find(|t| t.owner == node || self.doc.tree().is_inside(t.owner, node))
            .unwrap();
        let middle = before.len() + word.len() / 2;
        let g = t
            .paragraph
            .glyphs
            .iter()
            .find(|g| g.cluster as usize >= middle)
            .unwrap();
        let line = t.paragraph.lines.first().unwrap();
        let r = self.doc.drawn_from(t.owner, t.rect).unwrap();
        (r.x + t.shift(line) + g.x + 1.0, r.y + line.height / 2.0)
    }

    /// Brings the page up to date, and checks it against a fresh frame.
    fn update(&mut self) {
        let damage = self.doc.update(viewport());
        let live = self.doc.current().unwrap().display_list.clone();
        assert_eq!(live, self.doc.frame(viewport()).display_list, "after {damage:?}");
        assert!(self.doc.diagnostics().is_empty(), "{:?}", self.doc.diagnostics());
    }

    fn touch(&self, (x, y): (f32, f32)) -> Pointer {
        Pointer::touch(1, x, y).at_time(self.time)
    }

    fn down(&mut self, at: (f32, f32)) {
        let pointer = self.touch(at);
        let button = Button::Primary;
        self.doc.input(P1, Input::PointerDown { pointer, button });
        self.update();
    }

    fn drag(&mut self, at: (f32, f32)) {
        self.doc.input(P1, Input::PointerMove(self.touch(at)));
        self.update();
    }

    fn up(&mut self, at: (f32, f32)) -> KeyOutcome {
        let pointer = self.touch(at);
        let button = Button::Primary;
        let out = self.doc.input(P1, Input::PointerUp { pointer, button }).outcome;
        self.update();
        out
    }

    /// Lets `seconds` go by, frame by frame.
    fn wait(&mut self, seconds: f64) {
        let end = self.time + seconds;
        while self.time < end {
            self.time += TICK;
            self.doc.set_time(self.time);
        }
        self.update();
    }

    /// A press as long as selects, and a lift.
    fn hold(&mut self, at: (f32, f32)) {
        self.down(at);
        self.wait(0.6);
        self.up(at);
    }

    fn tap(&mut self, at: (f32, f32)) -> KeyOutcome {
        self.down(at);
        self.wait(0.05);
        self.up(at)
    }

    /// The element `selector`'s tag and attribute name, when it shows.
    fn tool(&self, tag: &str, attr: Option<(&str, &str)>) -> Option<(NodeId, Rect)> {
        let tree = self.doc.tree();
        let node = tree.descendants(tree.root()).find(|&n| {
            self.doc.tag_name(n) == Some(tag) && attr.is_none_or(|(name, value)| self.doc.attr(n, name) == Some(value))
        })?;
        let style = self.doc.current()?.styles.get(node)?;
        let shows = style.visibility == Visibility::Visible && self.doc.attr(node, "hidden").is_none();
        shows.then_some((node, self.doc.drawn_rect(node)?))
    }

    fn handle(&self, end: &str) -> Option<Rect> {
        self.tool("ruin-handle", Some(("data-end", end))).map(|(_, r)| r)
    }

    fn menu(&self) -> Option<Rect> {
        self.tool("ruin-edit-menu", None).map(|(_, r)| r)
    }

    /// The menu's items that show, in order.
    fn items(&self) -> Vec<&'static str> {
        ["cut", "copy", "paste", "select-all"]
            .into_iter()
            .filter(|a| self.tool("ruin-edit-item", Some(("data-action", a))).is_some())
            .collect()
    }

    /// Taps an item of the menu.
    fn choose(&mut self, action: &str) -> KeyOutcome {
        let (_, r) = self
            .tool("ruin-edit-item", Some(("data-action", action)))
            .unwrap_or_else(|| panic!("no {action} in {:?}", self.items()));
        self.tap(center(r))
    }

    fn selected(&self) -> String {
        let field = self.doc.selected_text(P1).map(str::to_owned);
        field.or_else(|| self.doc.page_selection(P1)).unwrap_or_default()
    }
}

fn center(r: Rect) -> (f32, f32) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

#[test]
fn a_long_press_selects_a_word_with_handles_and_a_menu() {
    let mut p = Phone::new(PAGE);
    let there = p.at("one", "Hello ", "there");
    p.down(there);
    assert!(p.doc.is_animating(), "the clock goes on while a finger waits");
    p.wait(0.3);
    assert_eq!(p.selected(), "", "too soon");
    p.wait(0.3);
    assert_eq!(p.selected(), "there");
    assert!(!p.doc.is_animating(), "nothing more to wait for");
    assert!(p.handle("start").is_some() && p.handle("end").is_some());
    assert_eq!(p.menu(), None, "not under the finger");
    p.up(there);
    assert_eq!(p.items(), ["copy", "select-all"]);
    let (menu, line) = (p.menu().unwrap(), p.doc.element_rect(p.id("one")).unwrap());
    assert!(menu.bottom() < line.y, "over the text: {menu:?} {line:?}");
    assert!(p.handle("start").unwrap().y >= line.bottom() - 1.0, "under it");
}

#[test]
fn a_press_on_what_isnt_selectable_waits_for_nothing() {
    let mut p = Phone::new(PAGE);
    for name in ["plain", "b"] {
        let at = center(p.doc.element_rect(p.id(name)).unwrap());
        p.down(at);
        assert!(!p.doc.is_animating(), "{name}");
        p.wait(1.0);
        assert_eq!(p.selected(), "");
        let out = p.up(at);
        assert_eq!(
            out == KeyOutcome::Activated(p.id("b")),
            name == "b",
            "a long press still clicks a button"
        );
    }
    // Beside a paragraph's text.
    p.down((390.0, p.at("one", "", "Hello").1));
    assert!(!p.doc.is_animating());
    p.up((390.0, 0.0));
    p.doc.set_touch_selection(false);
    let there = p.at("one", "Hello ", "there");
    p.hold(there);
    assert_eq!(p.selected(), "", "turned off");
}

/// A page with no `html` element, as a snippet is, has its handles and menu too.
#[test]
fn a_snippet_has_them_too() {
    let mut p = Phone::new("<style>p { margin: 100px 20px }</style><p id='one'>Hello there</p><button>Go</button>");
    let there = p.at("one", "Hello ", "there");
    p.hold(there);
    assert_eq!(p.selected(), "there");
    assert!(p.handle("start").is_some() && p.handle("end").is_some());
    assert!(p.menu().is_some());
}

/// A tap on text beside a button presses the button, but a long press is on the text.
#[test]
fn text_beside_a_button_is_selected() {
    let mut p = Phone::new(
        "<html><body><p id='one' style='margin: 100px 20px 0'>Marmalade</p>\
         <button id='b' style='display: block; margin: 4px 20px; width: 100px; height: 30px'>Go</button></body></html>",
    );
    let word = p.at("one", "", "Marmalade");
    // Still on the letters' line, a few pixels from the button.
    let word = (word.0, word.1 + 6.0);
    assert_eq!(p.tap(word), KeyOutcome::Activated(p.id("b")));
    p.hold(word);
    assert_eq!(p.selected(), "Marmalade");
    assert_eq!(p.items(), ["copy"]);
}

#[test]
fn a_finger_that_moves_scrolls_rather_than_selects() {
    let mut p = Phone::new(PAGE);
    let (x, y) = p.at("r2", "", "Row");
    p.down((x, y));
    p.wait(0.2);
    p.drag((x, y - 20.0));
    p.wait(1.0);
    assert_eq!(p.selected(), "");
    assert_eq!(p.doc.scroll_offset(p.id("list")).1, 20.0);
}

#[test]
fn a_long_press_on_a_link_doesnt_follow_it() {
    let mut p = Phone::new(PAGE);
    let line = p.at("two", "Second ", "line");
    p.down(line);
    p.wait(0.6);
    assert_eq!(p.up(line), KeyOutcome::Ignored);
    assert_eq!(p.selected(), "line");
    let events = p.doc.events();
    assert!(
        !events.iter().any(|e| matches!(e.kind, EventKind::Activated)),
        "{events:?}"
    );
}

#[test]
fn dragging_on_takes_in_words_both_ways() {
    let mut p = Phone::new(PAGE);
    let (hello, there, world) = (
        p.at("one", "", "Hello"),
        p.at("one", "Hello ", "there"),
        p.at("one", "Hello there ", "world"),
    );
    p.down(there);
    p.wait(0.6);
    p.drag(world);
    assert_eq!(p.selected(), "there world");
    p.drag(hello);
    assert_eq!(p.selected(), "Hello there");
    p.drag(there);
    assert_eq!(p.selected(), "there");
    let second = p.at("two", "", "Second");
    p.drag(second);
    assert_eq!(p.selected(), "there world\nSecond");
    p.up(second);
    assert!(p.menu().is_some());
}

#[test]
fn a_handle_moves_its_end_and_past_the_other() {
    let mut p = Phone::new(PAGE);
    let there = p.at("one", "Hello ", "there");
    p.hold(there);
    let grip = center(p.handle("end").unwrap());
    let world = p.at("one", "Hello there ", "world");
    p.down(grip);
    assert_eq!(p.selected(), "there", "taking it moves nothing");
    assert_eq!(p.menu(), None);
    // From the end of "there" to the middle of "world".
    let ends = p.doc.page_selection_ends(P1).unwrap().0;
    let by = world.0 - ends[1].x;
    p.drag((grip.0 + by, grip.1));
    assert_eq!(p.selected(), "there wo");
    // Back past the start.
    let hello = p.at("one", "", "Hello");
    p.drag((grip.0 + hello.0 - ends[1].x, grip.1));
    assert_eq!(p.selected(), "llo ");
    p.drag((grip.0 + ends[0].x - ends[1].x, grip.1));
    assert!(!p.selected().is_empty(), "never nothing");
    p.up((grip.0 + hello.0 - ends[1].x, grip.1));
    assert!(p.menu().is_some());
    let start = center(p.handle("start").unwrap());
    p.down(start);
    p.drag((start.0 - 200.0, start.1));
    p.up((start.0 - 200.0, start.1));
    assert!(p.selected().starts_with("Hello"), "{:?}", p.selected());
}

#[test]
fn copying_keeps_the_selection_and_a_tap_elsewhere_ends_it() {
    let mut p = Phone::new(PAGE);
    let there = p.at("one", "Hello ", "there");
    p.hold(there);
    let copied = p.choose("copy");
    assert_eq!(copied, KeyOutcome::Copied(p.id("one")));
    assert_eq!(p.doc.copied(), "there");
    assert_eq!((p.selected().as_str(), p.menu()), ("there", None));
    assert!(p.handle("end").is_some());
    // On the text, the menu comes and goes.
    p.tap(there);
    assert!(p.menu().is_some());
    p.tap(there);
    assert_eq!(p.menu(), None);
    p.tap(there);
    p.choose("select-all");
    assert!(
        p.selected().starts_with("Hello there world\nSecond line here"),
        "{}",
        p.selected()
    );
    assert_eq!(p.items(), ["copy"], "it's all selected");
    let press = center(p.doc.element_rect(p.id("b")).unwrap());
    p.doc.clear_page_selection(P1);
    p.update();
    assert_eq!(
        (p.menu(), p.handle("start")),
        (None, None),
        "they go with the selection"
    );
    p.hold(there);
    assert_eq!(p.tap(press), KeyOutcome::Activated(p.id("b")));
    assert_eq!((p.selected().as_str(), p.menu()), ("", None));
}

#[test]
fn a_field_cuts_copies_and_pastes() {
    #[derive(Default)]
    struct Mine(String);
    impl Clipboard for Mine {
        fn get_text(&mut self) -> Option<String> {
            Some(self.0.clone())
        }
        fn set_text(&mut self, text: &str) {
            self.0 = text.into();
        }
    }
    let mut p = Phone::new(PAGE);
    p.doc.set_clipboard(Some(Box::<Mine>::default()));
    let name = p.id("name");
    let lovelace = p.at("name", "Ada ", "Lovelace");
    p.hold(p.at("one", "Hello ", "there"));
    assert_eq!(p.doc.page_selection(P1).as_deref(), Some("there"));
    p.down(lovelace);
    p.wait(0.6);
    assert_eq!(p.doc.page_selection(P1), None, "one selection at a time");
    // A phone's keyboard comes up as the finger lifts, as a tap has it.
    assert_eq!(p.doc.text_input_under_tap(P1).map(|t| t.field), Some(name));
    p.up(lovelace);
    assert_eq!(p.doc.text_input_under_tap(P1), None);
    assert_eq!(p.doc.focused(P1), Some(name));
    assert_eq!(p.selected(), "Lovelace");
    assert_eq!(p.items(), ["cut", "copy", "paste", "select-all"]);
    assert_eq!(p.choose("cut"), KeyOutcome::Cut(name));
    assert_eq!(p.doc.value(name), Some("Ada "));
    assert_eq!((p.menu(), p.handle("start")), (None, None));
    assert_eq!(p.doc.focused(P1), Some(name), "the menu doesn't take the focus");
    // A long press in an empty field puts the caret there, to paste.
    let empty = p.id("empty");
    let at = center(p.doc.element_rect(empty).unwrap());
    p.hold(at);
    assert_eq!(p.items(), ["paste"]);
    assert_eq!(p.handle("start"), None);
    assert_eq!(p.choose("paste"), KeyOutcome::Edited(empty));
    assert_eq!(p.doc.value(empty), Some("Lovelace"));
}

#[test]
fn a_password_is_selected_whole_and_never_copied() {
    let mut p = Phone::new(PAGE);
    let secret = p.id("secret");
    let r = p.doc.element_rect(secret).unwrap();
    p.hold((r.x + 20.0, r.y + r.h / 2.0));
    let e = p.doc.selection(P1).unwrap();
    assert_eq!((e.field, e.range()), (secret, 0..10));
    assert_eq!(p.items(), ["paste"]);
}

#[test]
fn a_fields_handles_and_typing_over() {
    let mut p = Phone::new(PAGE);
    let ada = p.at("name", "", "Ada");
    p.hold(ada);
    assert_eq!(p.selected(), "Ada");
    let grip = center(p.handle("end").unwrap());
    p.down(grip);
    p.drag((grip.0 + 300.0, grip.1 + 30.0));
    p.up((grip.0 + 300.0, grip.1 + 30.0));
    assert_eq!(p.selected(), "Ada Lovelace");
    p.doc.input(P1, Input::Text("Grace"));
    p.update();
    assert_eq!(p.doc.value(p.id("name")), Some("Grace"));
    assert_eq!((p.menu(), p.handle("start")), (None, None));
}

#[test]
fn escape_and_a_mouse_put_them_away() {
    let mut p = Phone::new(PAGE);
    let there = p.at("one", "Hello ", "there");
    p.hold(there);
    assert!(p.doc.input(P1, Input::Key(KeyEvent::down("Escape", "Escape"))).taken);
    p.update();
    assert_eq!((p.selected().as_str(), p.menu()), ("", None));
    p.hold(there);
    let pointer = Pointer::mouse(there.0, there.1).at_time(p.time);
    let button = Button::Primary;
    p.doc.input(P1, Input::PointerDown { pointer, button });
    p.update();
    assert_eq!((p.menu(), p.handle("end")), (None, None));
}

#[test]
fn the_menu_stays_in_sight() {
    let mut p = Phone::new(&PAGE.replace("padding-top: 100px", "padding-top: 0"));
    let there = p.at("one", "Hello ", "there");
    p.hold(there);
    let line = p.doc.element_rect(p.id("one")).unwrap();
    assert!(p.menu().unwrap().y > line.bottom(), "under the first line");
    // The host scrolled its view: over the text is out of sight.
    let mut p = Phone::new(PAGE);
    p.hold(there_in(&p));
    assert!(p.menu().unwrap().y < 100.0);
    p.doc.set_page_scroll(0.0, 95.0);
    p.update();
    assert!(p.menu().unwrap().y > 120.0);
    p.doc.set_page_scroll(0.0, 300.0);
    p.update();
    assert_eq!(p.menu(), None, "what's selected is out of sight");
    // In a list scrolled past it, the handles go, and come back.
    p.doc.set_page_scroll(0.0, 0.0);
    let row = p.at("r1", "", "Row");
    p.hold(row);
    assert!(p.handle("start").is_some());
    let list = p.id("list");
    p.doc.scroll_to(list, (0.0, 60.0));
    p.update();
    assert_eq!((p.handle("start"), p.menu()), (None, None));
    p.doc.scroll_to(list, (0.0, 0.0));
    p.update();
    assert!(p.handle("start").is_some() && p.menu().is_some());
}

fn there_in(p: &Phone) -> (f32, f32) {
    p.at("one", "Hello ", "there")
}

#[test]
fn what_a_tap_does_with_the_clipboard_is_known_ahead() {
    let mut p = Phone::new(PAGE);
    let at = p.at("name", "", "Ada");
    p.hold(at);
    assert_eq!(p.doc.clipboard_under_tap(P1), None);
    let place = |p: &Phone, a| center(p.tool("ruin-edit-item", Some(("data-action", a))).unwrap().1);
    let (copy, paste, all) = (place(&p, "copy"), place(&p, "paste"), place(&p, "select-all"));
    p.down(copy);
    assert_eq!(p.doc.clipboard_under_tap(P1), Some(ClipboardTap::Copy("Ada".into())));
    // Off it, nothing happens as the finger lifts.
    p.drag((copy.0, copy.1 + 100.0));
    assert_eq!(p.doc.clipboard_under_tap(P1), None);
    assert_eq!(p.up((copy.0, copy.1 + 100.0)), KeyOutcome::Ignored);
    p.down(all);
    assert_eq!(p.doc.clipboard_under_tap(P1), None);
    p.up(all);
    assert_eq!(p.selected(), "Ada Lovelace");
    let paste = if p.items().contains(&"paste") {
        place(&p, "paste")
    } else {
        paste
    };
    p.down(paste);
    assert_eq!(p.doc.clipboard_under_tap(P1), Some(ClipboardTap::Paste));
    // With no clipboard plugged in, the host pastes.
    assert_eq!(p.up(paste), KeyOutcome::Paste(p.id("name")));
}

#[test]
fn a_press_on_the_end_of_a_words_last_letter_selects_that_word() {
    let mut p = Phone::new(PAGE);
    let (x, y) = p.at("one", "Hello", " ");
    // The glyph after "Hello" starts a pixel before.
    p.hold((x - 2.0, y));
    assert_eq!(p.selected(), "Hello");
}

#[test]
fn the_native_styles_give_them_the_systems_look() {
    for platform in Platform::ALL {
        let mut doc = Document::from_html("native.html", PAGE);
        doc.use_native_style();
        doc.set_platform(Some(platform));
        doc.update(viewport());
        let mut p = Phone { doc, time: 10.0 };
        // Its pages select text in fields only, as the systems' apps do.
        let there = p.at("name", "Ada ", "Lovelace");
        p.hold(there);
        let (start, end, menu) = (p.handle("start").unwrap(), p.handle("end").unwrap(), p.menu().unwrap());
        assert!(start.x < there.0 && there.0 < end.right(), "{platform:?}");
        let small = if matches!(platform, Platform::Ios | Platform::Android) {
            40.0
        } else {
            28.0
        };
        assert!(menu.h >= small, "{platform:?}: a finger hits it: {menu:?}");
        assert!(p.doc.diagnostics().is_empty(), "{:?}", p.doc.diagnostics());
    }
}
