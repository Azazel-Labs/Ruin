//! The visual novel, read as a reader would: lines typed out and clicked through, answers picked, the language
//! switched in the middle of a line.

use std::collections::HashSet;
use std::sync::Arc;

use ruin::image::Image;
use ruin::{Button, Document, Input, Key, NodeId, Pointer, User, Viewport};

use crate::samples::{self, App};

const VIEW: Viewport = Viewport {
    width: 1280.0,
    height: 720.0,
    auto_height: false,
};

struct Page {
    doc: Document,
    app: Box<dyn App>,
    time: f64,
}

impl Page {
    /// The page with its pictures here (blank ones, as nothing's drawn).
    fn new() -> Page {
        let mut page = Page::without_pictures();
        page.bring_pictures();
        page.frame();
        page
    }

    fn bring_pictures(&mut self) {
        let blank = Image::from_rgba8(1, 1, vec![0; 4]).unwrap();
        let blank = Arc::new(blank);
        for src in self.doc.wanted_images() {
            self.doc.set_image(&src, Arc::clone(&blank));
        }
    }

    fn without_pictures() -> Page {
        let name = "visual-novel.html";
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let app = samples::app(name, &mut doc).expect("the visual novel's app");
        Page { doc, app, time: 1.0 }
    }

    /// Runs a frame as the playground does: the app, then the update.
    fn frame(&mut self) {
        self.time += 1.0 / 60.0;
        self.doc.set_time(self.time);
        self.app.frame(&mut self.doc, self.time);
        self.doc.update(VIEW);
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).ceil() as usize {
            self.frame();
        }
    }

    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    fn class(&self, node: NodeId, class: &str) -> bool {
        let classes = self.doc.attr(node, "class").unwrap_or_default();
        classes.split_ascii_whitespace().any(|c| c == class)
    }

    fn click(&mut self, x: f32, y: f32) {
        self.press(x, y);
        self.frame();
    }

    /// A click the page's next frame hears of.
    fn press(&mut self, x: f32, y: f32) {
        let (pointer, button) = (Pointer::mouse(x, y).at_time(self.time), Button::Primary);
        self.doc.input(User::FIRST, Input::PointerMove(pointer));
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
    }

    fn click_on(&mut self, node: NodeId) {
        let r = self.doc.drawn_rect(node).expect("on the page");
        self.click(r.x + r.w / 2.0, r.y + r.h / 2.0);
    }

    fn text(&self, node: NodeId) -> String {
        let tree = self.doc.tree();
        let texts = tree.descendants(node).filter_map(|n| tree.get(n)?.text());
        texts.collect::<String>()
    }

    fn line(&self) -> String {
        self.text(self.id("line"))
    }

    fn answers(&self) -> Vec<NodeId> {
        let tree = self.doc.tree();
        let choices = tree.children(self.id("choices"));
        choices.filter(|&n| tree.element(n).is_some()).collect()
    }

    /// Clicks through to the next answers.
    fn click_to_answers(&mut self) {
        for _ in 0..80 {
            if !self.answers().is_empty() {
                return;
            }
            self.click(640.0, 120.0);
        }
        panic!("no answers after {:?}", self.line());
    }

    /// The face `actor` shows.
    fn face(&self, actor: &str) -> String {
        let tree = self.doc.tree();
        let mut on = tree
            .descendants(self.id(actor))
            .filter(|&n| self.doc.attr(n, "data-face").is_some() && self.class(n, "on"));
        let face = on.next().and_then(|n| self.doc.attr(n, "data-face"));
        assert!(on.next().is_none(), "{actor} shows two faces");
        face.unwrap_or("none").to_owned()
    }
}

#[test]
fn a_line_types_out_and_a_click_finishes_it() {
    let mut page = Page::new();
    assert_eq!(page.line(), "Lost Property. We close in five minutes.");
    assert!(page.class(page.id("wren"), "talking"));
    assert!(!page.class(page.id("next"), "ready"));
    page.click(640.0, 120.0);
    assert!(!page.class(page.id("wren"), "talking"));
    assert!(page.class(page.id("next"), "ready"), "the line's all there");
    page.click(640.0, 120.0);
    assert!(page.line().starts_with("WAIT!"), "{}", page.line());
    assert!(page.class(page.id("ottoline"), "in"));
}

#[test]
fn the_story_waits_for_its_pictures_but_not_for_ever() {
    let mut page = Page::without_pictures();
    page.wait(3.0);
    assert_eq!(page.line(), "");
    page.bring_pictures();
    page.frame();
    assert!(page.line().starts_with("Lost Property"), "{}", page.line());
    let mut page = Page::without_pictures();
    page.wait(10.5);
    assert!(page.line().starts_with("Lost Property"), "{}", page.line());
}

#[test]
fn a_cue_plays_when_the_typing_reaches_it() {
    let mut page = Page::new();
    page.wait(4.0);
    assert!(page.class(page.id("next"), "ready"));
    // Enter presses the arrow, which has the focus.
    for down in [true, false] {
        let (key, shift) = (Key::Enter, false);
        page.doc.input(User::FIRST, Input::Nav { key, down, shift });
    }
    page.frame();
    assert_eq!(
        (page.face("wren"), page.face("ottoline")),
        ("neutral".into(), "worried".into())
    );
    page.wait(0.6);
    assert_eq!(page.face("wren"), "surprised", "WAIT! has been typed");
    // A reaction's class goes when its animation is over.
    let pose = page
        .doc
        .tree()
        .descendants(page.id("wren"))
        .find(|&n| page.class(n, "pose"));
    assert!(page.class(pose.unwrap(), "move-jolt"));
    page.wait(1.0);
    assert!(!page.class(pose.unwrap(), "move-jolt"));
}

#[test]
fn two_changes_of_face_in_a_frame_leave_the_one_on_screen_to_fade() {
    let mut page = Page::new();
    while page.line() != "Describe the item." {
        page.click(640.0, 120.0);
    }
    page.wait(3.0);
    page.click(640.0, 120.0);
    page.wait(0.1);
    assert!(page.line().starts_with("Green."), "{}", page.line());
    // The rest of the line, whose cue has Wren look neutral, and the next one, which has them surprised.
    page.press(640.0, 120.0);
    page.press(640.0, 120.0);
    page.frame();
    assert_eq!(page.face("wren"), "surprised");
    let doc = &page.doc;
    let mut fading = doc
        .tree()
        .descendants(page.id("wren"))
        .filter(|&n| page.class(n, "was"));
    let face = fading.next().and_then(|n| doc.attr(n, "data-face"));
    assert_eq!((face, fading.next()), (Some("stern"), None));
}

#[test]
fn every_answer_leads_to_the_end_with_a_face_for_everyone() {
    let mut ends = HashSet::new();
    for first in 0..3 {
        for second in 0..2 {
            let mut page = Page::new();
            page.click_to_answers();
            page.wait(0.6);
            let picked = page.answers()[first];
            page.click_on(picked);
            page.click_to_answers();
            page.wait(0.6);
            let picked = page.answers()[second];
            page.click_on(picked);
            page.click_to_answers();
            ends.insert(page.line());
            for actor in ["wren", "ottoline", "biscuit"] {
                assert_ne!(page.face(actor), "none", "{actor}");
            }
            // And from the top again.
            page.wait(0.6);
            let again = page.answers()[0];
            page.click_on(again);
            assert!(page.line().starts_with("Lost Property"), "{}", page.line());
            assert!(!page.class(page.id("biscuit"), "in"));
        }
    }
    assert_eq!(ends.len(), 2, "{ends:?}");
}

#[test]
fn a_language_picked_in_the_middle_of_a_line_goes_on_from_there() {
    let mut page = Page::new();
    page.wait(0.7);
    let arabic = page.doc.tree().descendants(page.doc.tree().root());
    let arabic = arabic
        .filter(|&n| page.doc.attr(n, "data-lang") == Some("ar"))
        .collect::<Vec<_>>()[0];
    page.click_on(arabic);
    assert!(page.line().starts_with("مكتب"), "{}", page.line());
    assert_eq!(page.doc.attr(page.id("tag"), "dir"), Some("rtl"));
    assert!(!page.class(page.id("next"), "ready"), "still typing");
    page.wait(4.0);
    assert!(page.class(page.id("next"), "ready"));
}

#[test]
fn the_log_has_what_was_said() {
    let mut page = Page::new();
    page.click_to_answers();
    let log = page.id("log");
    page.click_on(log);
    let said = page.id("said");
    let rows = page.doc.tree().children(said).count();
    assert_eq!(rows, 8);
    assert!(page.text(said).contains("Umbrella, hat, or other?"));
    // A press beside it shuts it, and doesn't answer.
    page.wait(0.3);
    page.click(20.0, 700.0);
    assert!(page.doc.attr(page.id("ledger"), "hidden").is_some());
    assert_eq!(page.answers().len(), 3);
}
