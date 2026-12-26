//! The combat text sample, driven as a user would: its slider moved and its fight pressed.

use ruin::{Button, Document, Input, NodeId, Pointer, User, Viewport};

use crate::samples::{self, App};

const VIEW: Viewport = Viewport {
    width: 1000.0,
    height: 640.0,
    auto_height: false,
};

struct Page {
    doc: Document,
    app: Box<dyn App>,
    time: f64,
}

impl Page {
    fn new() -> Page {
        let name = "combat-text.html";
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        let app = samples::app(name, &mut doc).expect("the fight's app");
        let mut page = Page { doc, app, time: 1.0 };
        page.frames(1);
        assert!(page.doc.diagnostics().is_empty(), "{:?}", page.doc.diagnostics());
        page
    }

    /// Runs `n` frames as the playground does: the app, then the update.
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.time += 1.0 / 60.0;
            self.doc.set_time(self.time);
            self.app.frame(&mut self.doc, self.time);
            self.doc.update(VIEW);
        }
    }

    fn slide(&mut self, to: &str) {
        let amount = self.doc.element_by_id("amount").unwrap();
        self.doc.set_value(amount, to);
        self.frames(120);
    }

    /// Every number, and where it was thrown from.
    fn numbers(&self) -> Vec<(NodeId, Option<(f32, f32)>)> {
        let tree = self.doc.tree();
        let all = tree.children(self.doc.element_by_id("numbers").unwrap());
        all.filter(|&n| tree.element(n).is_some())
            .map(|n| (n, self.doc.translate(n)))
            .collect()
    }
}

#[test]
fn the_slider_says_how_many_numbers_fly() {
    let mut page = Page::new();
    page.slide("0");
    assert_eq!(page.numbers().len(), 12);
    page.slide("50");
    let half = page.numbers();
    assert_eq!(half.len(), 245);
    // Two seconds are longer than any throw: each has been thrown.
    assert!(half.iter().all(|(_, from)| from.is_some()));
    page.slide("0");
    assert_eq!(page.numbers().len(), 12);
}

#[test]
fn a_press_throws_numbers_from_there() {
    let mut page = Page::new();
    page.slide("50");
    let (x, y) = (120.0, 90.0);
    let (pointer, button) = (Pointer::mouse(x, y).at_time(page.time), Button::Primary);
    page.doc.input(User::FIRST, Input::PointerMove(pointer));
    page.doc.input(User::FIRST, Input::PointerDown { pointer, button });
    page.frames(2);
    let near = |from: &Option<(f32, f32)>| from.is_some_and(|(a, b)| (a - x).abs() <= 47.0 && (b - y).abs() <= 35.0);
    let there = page.numbers().iter().filter(|(_, from)| near(from)).count();
    assert!(there >= 14, "{there} numbers from the press");
}
