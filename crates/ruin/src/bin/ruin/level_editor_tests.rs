//! The level editor's app, driven as a user would: handles dragged, edits taken back, and things picked by click and box.

use ruin::document::KeyEvent;
use ruin::{Button, Document, Input, NodeId, Pointer, User, Viewport};

use crate::samples::{self, App};

const VIEW: Viewport = Viewport {
    width: 1200.0,
    height: 720.0,
    auto_height: false,
};

struct Page {
    doc: Document,
    app: Box<dyn App>,
    time: f64,
    down: bool,
}

impl Page {
    fn new() -> Page {
        let name = "level-editor.html";
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        let app = samples::app(name, &mut doc).expect("the level editor's app");
        let mut page = Page {
            doc,
            app,
            time: 1.0,
            down: false,
        };
        page.step(|_| ());
        page.step(|_| ());
        page
    }

    /// Does something, then runs a frame as the playground does: the app, then the update.
    fn step(&mut self, input: impl FnOnce(&mut Document)) {
        input(&mut self.doc);
        self.time += 1.0 / 60.0;
        self.doc.set_time(self.time);
        self.app.frame(&mut self.doc, self.time);
        self.doc.update(VIEW);
    }

    /// Moves the pointer there with the button up or down.
    fn to(&mut self, [x, y]: [f32; 2], down: bool) {
        let pointer = Pointer::mouse(x, y).at_time(self.time);
        let button = Button::Primary;
        let was = std::mem::replace(&mut self.down, down);
        self.step(|doc| {
            doc.input(User::FIRST, Input::PointerMove(pointer));
            match (was, down) {
                (false, true) => _ = doc.input(User::FIRST, Input::PointerDown { pointer, button }),
                (true, false) => _ = doc.input(User::FIRST, Input::PointerUp { pointer, button }),
                _ => {}
            }
        });
    }

    fn drag(&mut self, from: [f32; 2], to: [f32; 2]) {
        self.to(from, false);
        self.to(from, true);
        self.to([0, 1].map(|i| (from[i] + to[i]) / 2.0), true);
        self.to(to, true);
        self.to(to, false);
        self.step(|_| ());
    }

    fn click(&mut self, at: [f32; 2]) {
        self.drag(at, at);
    }

    fn press(&mut self, id: &str) {
        let r = self.doc.element_rect(self.id(id)).unwrap();
        self.click([r.x + r.w / 2.0, r.y + r.h / 2.0]);
    }

    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    fn text(&self, id: &str) -> String {
        let tree = self.doc.tree();
        let mut texts = tree.children(self.id(id)).filter_map(|c| tree.get(c)?.text());
        texts.next().unwrap_or_default().to_string()
    }

    /// The numbers of row `r` of the panel: `p` the position, `r` the rotation, `c` the scale.
    fn row(&self, r: &str) -> [f32; 3] {
        [0, 1, 2].map(|i| self.text(&format!("{r}{i}")).trim_end_matches('°').parse().unwrap())
    }

    /// Where scene point `p` is on the page.
    fn at(&self, p: [f32; 3]) -> [f32; 2] {
        let stage = self.id("stage");
        let (r, (x, y)) = (
            self.doc.element_rect(stage).unwrap(),
            self.doc.project3d(stage, p).unwrap(),
        );
        [r.x + x, r.y + y]
    }

    /// Clicks thing `k` in the list.
    fn pick(&mut self, k: usize) {
        let row = self.doc.tree().children(self.id("things")).nth(k).unwrap();
        let r = self.doc.element_rect(row).unwrap();
        self.click([r.x + r.w / 2.0, r.y + r.h / 2.0]);
    }

    /// Whether the pointer is on a handle at `at`.
    fn handle(&mut self, at: [f32; 2]) -> bool {
        self.to(at, false);
        self.step(|_| ());
        let class = self.doc.atoms().get("class").unwrap();
        let stage = self.doc.tree().element(self.id("stage")).unwrap();
        stage.attr(class).is_some_and(|a| a.value.contains("sizing"))
    }

    /// How many shapes the stage draws.
    fn shapes(&self) -> usize {
        self.doc.view3d(self.id("stage")).unwrap().shapes().len()
    }
}

#[test]
fn a_dragged_arrow_moves_the_crate_and_undo_and_redo_go_back_and_forth() {
    let mut page = Page::new();
    assert_eq!(page.text("name"), "Crate");
    let was = page.row("p");
    // Along the red arrow, which is some 80 pixels long.
    let o = page.at(was);
    let x = page.at([was[0] + 1.0, was[1], was[2]]);
    let along = [x[0] - o[0], x[1] - o[1]];
    let long = along[0].hypot(along[1]);
    let from = [0, 1].map(|i| o[i] + along[i] / long * 50.0);
    page.drag(from, [0, 1].map(|i| from[i] + along[i] * 1.5));
    let now = page.row("p");
    assert!((now[0] - was[0] - 1.5).abs() < 0.2, "{was:?} to {now:?}");
    assert_eq!(now[1..], was[1..]);
    // One drag, one step.
    page.press("undo");
    assert_eq!(page.row("p"), was);
    page.press("undo");
    assert_eq!(page.row("p"), was);
    page.press("redo");
    assert_eq!(page.row("p"), now);
}

#[test]
fn a_drag_beside_the_gizmo_turns_the_camera_and_a_click_picks() {
    let mut page = Page::new();
    let eye = |page: &Page| page.doc.view3d(page.id("stage")).unwrap().camera.eye;
    let (was, crate_at) = (eye(&page), page.row("p"));
    let tree = page.at([4.6, 2.0, -1.8]);
    page.drag(tree, [tree[0] - 60.0, tree[1]]);
    assert_ne!(eye(&page), was);
    assert_eq!((page.text("name").as_str(), page.row("p")), ("Crate", crate_at));
    let tree = page.at([4.6, 2.0, -1.8]);
    page.click(tree);
    assert_eq!(page.text("name"), "Tree");
}

#[test]
fn shift_adds_by_click_and_by_box() {
    let mut page = Page::new();
    page.step(|doc| _ = doc.input(User::FIRST, Input::Key(KeyEvent::down("Shift", "ShiftLeft"))));
    let tree = page.at([4.6, 2.0, -1.8]);
    page.click(tree);
    assert_eq!(page.text("name"), "2 things");
    page.click(tree);
    assert_eq!(page.text("name"), "Crate");
    // A box over the tree and the crates beside it leaves the camera alone.
    let eye = page.doc.view3d(page.id("stage")).unwrap().camera.eye;
    let (a, b) = (page.at([5.6, 3.6, -1.8]), page.at([2.4, 0.1, 0.9]));
    page.drag([a[0].max(b[0]), a[1]], [a[0].min(b[0]), b[1]]);
    assert_eq!(page.doc.view3d(page.id("stage")).unwrap().camera.eye, eye);
    let n = page.text("name");
    assert!(n.ends_with(" things") && n.as_str() >= "4", "{n}");
}

#[test]
fn a_lamps_light_and_the_steps_trigger_have_handles_of_their_own() {
    let mut page = Page::new();
    let plain = page.shapes();
    page.pick(9);
    assert_eq!(page.text("name"), "Lamp");
    assert!(page.shapes() > plain + 6);
    // The light's reach, from its side: undo takes it back, the lamp itself hasn't moved.
    let (was, frame) = (page.row("p"), page.doc.current().unwrap().display_list.clone());
    let side = |page: &Page, r: f32| page.at([was[0] + r, was[1] + 2.45, was[2]]);
    let (from, to) = (side(&page, 3.0), side(&page, 2.0));
    page.drag(from, to);
    page.to([600.0, 700.0], false);
    assert_eq!(page.row("p"), was);
    assert_ne!(page.doc.current().unwrap().display_list, frame);
    let handle = side(&page, 2.0);
    assert!(page.handle(handle), "the handle is where it was dragged");
    page.press("undo");
    assert!(!page.handle(handle), "undone, it isn't");
}

#[test]
fn the_camps_zone_is_shaped_and_delete_takes_a_corner_out() {
    let mut page = Page::new();
    page.pick(10);
    assert_eq!(page.text("name"), "Camp");
    let was = page.row("p");
    let place = |page: &Page, [x, z]: [f32; 2]| page.at([was[0] + x, was[1], was[2] + z]);
    let [corner, out] = [[3.6, 1.0], [4.1, 1.5]].map(|p| place(&page, p));
    assert!(page.handle(corner) && !page.handle(out));
    page.drag(corner, out);
    assert!(page.handle(out) && !page.handle(corner), "it's where it was dragged");
    page.press("undo");
    assert!(page.handle(corner) && !page.handle(out), "undone, it's back");
    assert_eq!(page.row("p"), was);
    // Pressed, it's the one that Delete takes.
    let delete = |page: &mut Page| {
        let key = KeyEvent::down("Delete", "Delete");
        page.step(|doc| _ = doc.input(User::FIRST, Input::Key(key)));
        page.step(|_| ());
    };
    page.click(corner);
    delete(&mut page);
    assert!(!page.handle(corner));
    delete(&mut page);
    page.press("undo");
    assert!(page.handle(corner), "one undo has it back");
}
