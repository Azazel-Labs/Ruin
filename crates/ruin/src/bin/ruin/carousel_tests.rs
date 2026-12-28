//! The hero carousel's spin app, driven as a user would: drags, throws, and clicks on cards and pips.

use ruin::{Button, Document, Input, NodeId, Pointer, User, Viewport};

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
    fn new() -> Page {
        let name = "carousel-3d.html";
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        let app = samples::app(name, &mut doc).expect("the carousel's app");
        let mut page = Page { doc, app, time: 1.0 };
        page.step(|_| ());
        page
    }

    /// Does something, then runs a frame as the playground does: the app, then the update.
    fn step<T>(&mut self, input: impl FnOnce(&mut Document) -> T) {
        input(&mut self.doc);
        self.time += 1.0 / 60.0;
        self.doc.set_time(self.time);
        self.app.frame(&mut self.doc, self.time);
        self.doc.update(VIEW);
    }

    fn pointer(&mut self, x: f32, y: f32, button: Option<bool>) {
        let p = Pointer::mouse(x, y).at_time(self.time);
        self.step(|doc| {
            doc.input(User::FIRST, Input::PointerMove(p));
            match button {
                Some(true) => {
                    doc.input(
                        User::FIRST,
                        Input::PointerDown {
                            pointer: p,
                            button: Button::Primary,
                        },
                    );
                }
                Some(false) => {
                    doc.input(
                        User::FIRST,
                        Input::PointerUp {
                            pointer: p,
                            button: Button::Primary,
                        },
                    );
                }
                None => {}
            }
        });
    }

    /// A drag across the stage from `x0` to `x1`, in `steps` frames.
    fn drag(&mut self, x0: f32, x1: f32, steps: u32) {
        let y = self.stage_y();
        self.pointer(x0, y, Some(true));
        for k in 1..=steps {
            self.pointer(x0 + (x1 - x0) * k as f32 / steps as f32, y, None);
        }
        self.pointer(x1, y, Some(false));
    }

    fn stage_y(&self) -> f32 {
        let r = self.doc.element_rect(self.doc.element_by_id("stage").unwrap()).unwrap();
        r.y + r.h / 2.0
    }

    /// The hero picked, from 1.
    fn picked(&self) -> usize {
        (1..=8)
            .find(|k| self.doc.checked(self.doc.element_by_id(&format!("h{k}")).unwrap()) == Some(true))
            .unwrap()
    }

    /// An attribute of `node`'s.
    fn attr(&self, node: NodeId, name: &str) -> Option<String> {
        let name = self.doc.atoms().get(name)?;
        Some(self.doc.tree().element(node)?.attr(name)?.value.to_string())
    }

    /// The ring's turn, in degrees, as the app wrote it.
    fn turn(&self) -> f32 {
        let ring = self.doc.element_by_id("ring").unwrap();
        let style = self.attr(ring, "style").unwrap_or_default();
        style
            .trim_start_matches("--turn: ")
            .trim_end_matches("deg")
            .parse()
            .unwrap()
    }
}

#[test]
fn a_drag_spins_the_ring_and_settles_on_the_hero_in_front() {
    let mut page = Page::new();
    assert_eq!((page.picked(), page.turn()), (1, 0.0));
    // Slowly left by about two cards' width: the ring follows, and the third hero comes round to the front.
    page.drag(900.0, 490.0, 60);
    assert_eq!(page.picked(), 3);
    assert_eq!(page.turn(), -90.0);
    // Right past the first: the last hero, one step on from the first rather than seven back.
    page.drag(400.0, 900.0, 60);
    assert_eq!(page.picked(), 8);
    assert_eq!(page.turn(), 45.0);
}

#[test]
fn a_throw_carries_the_ring_further_than_the_drag() {
    let mut page = Page::new();
    page.drag(700.0, 600.0, 3);
    assert!(
        page.picked() > 1,
        "a quick flick turns on past the card it was let go at"
    );
}

#[test]
fn a_pip_turns_the_ring_the_short_way() {
    let mut page = Page::new();
    let tree = page.doc.tree();
    let pip = tree
        .descendants(tree.root())
        .find(|&n| page.attr(n, "for").as_deref() == Some("h8"))
        .expect("the last hero's pip");
    let r = page.doc.element_rect(pip).unwrap();
    page.pointer(r.x + r.w / 2.0, r.y + r.h / 2.0, Some(true));
    page.pointer(r.x + r.w / 2.0, r.y + r.h / 2.0, Some(false));
    page.step(|_| ());
    assert_eq!((page.picked(), page.turn()), (8, 45.0));
}

#[test]
fn a_card_showing_its_back_does_not_lift() {
    let mut page = Page::new();
    // The fifth card, straight across the ring, shows its back between the two front ones.
    let card = page.doc.element_by_id("h5").unwrap();
    let label = page.doc.tree().ancestors(card).next().unwrap();
    page.pointer(640.0, page.stage_y() - 120.0, None);
    let hovered = page.doc.hovered(User::FIRST);
    assert!(
        hovered.is_none_or(|h| h != label && !page.doc.tree().is_inside(h, label)),
        "{hovered:?}"
    );
    // The front card's face does.
    let front = page
        .doc
        .tree()
        .ancestors(page.doc.element_by_id("h1").unwrap())
        .next()
        .unwrap();
    page.pointer(640.0, page.stage_y(), None);
    let hovered = page.doc.hovered(User::FIRST).unwrap();
    assert!(page.doc.tree().is_inside(hovered, front));
}
