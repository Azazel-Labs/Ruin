//! The touch controls' game, played as thumbs would: two at once, the menu that changes the controls, and dragging them
//! about. `RUIN_TOUCH_IMAGES=folder` keeps a picture of each part, at an iPhone's size on its side.

use ruin::{Button, Document, Input, NodeId, Pointer, User, Viewport};

use crate::samples::{self, App};

const VIEW: Viewport = Viewport {
    width: 844.0,
    height: 390.0,
    auto_height: false,
};

struct Page {
    doc: Document,
    app: Box<dyn App>,
    time: f64,
    view: Viewport,
}

impl Page {
    fn new(view: Viewport) -> Page {
        let name = "touch-controls.html";
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let app = samples::app(name, &mut doc).expect("the game");
        let time = 1.0;
        let mut page = Page { doc, app, time, view };
        page.wait(0.1);
        page
    }

    fn step(&mut self) {
        self.time += 1.0 / 60.0;
        self.doc.set_time(self.time);
        self.app.frame(&mut self.doc, self.time);
        self.doc.update(self.view);
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.step();
        }
    }

    fn finger(&self, id: u64, x: f32, y: f32) -> Pointer {
        Pointer::touch(id, x, y).at_time(self.time)
    }

    fn down(&mut self, id: u64, (x, y): (f32, f32)) {
        let pointer = self.finger(id, x, y);
        let button = Button::Primary;
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
        self.step();
    }

    fn to(&mut self, id: u64, (x, y): (f32, f32)) {
        let p = self.finger(id, x, y);
        self.doc.input(User::FIRST, Input::PointerMove(p));
        self.step();
    }

    fn up(&mut self, id: u64, (x, y): (f32, f32)) {
        let pointer = self.finger(id, x, y);
        let button = Button::Primary;
        self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
        self.step();
    }

    fn tap(&mut self, id: &str) {
        let at = self.middle(id);
        self.down(9, at);
        self.up(9, at);
    }

    /// Taps what's drawn round the radio button `id`: the label it's in.
    fn choose(&mut self, id: &str) {
        let label = self.doc.tree().ancestors(self.id(id)).next().unwrap();
        let r = self.doc.drawn_rect(label).unwrap();
        let at = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        self.down(9, at);
        self.up(9, at);
    }

    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    fn middle(&self, id: &str) -> (f32, f32) {
        let r = self.doc.drawn_rect(self.id(id)).unwrap();
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn eye(&self) -> [f32; 3] {
        self.doc.view3d(self.id("world")).unwrap().camera.eye
    }

    fn number(&self, id: &str) -> u32 {
        let (tree, node) = (self.doc.tree(), self.id(id));
        let text = tree.descendants(node).find_map(|n| tree.get(n)?.text());
        text.unwrap().trim().parse().unwrap()
    }

    fn picture(&mut self, name: &str) {
        let Ok(dir) = std::env::var("RUIN_TOUCH_IMAGES") else {
            return;
        };
        let frame = self.doc.frame(self.view);
        let image = self.doc.render(&frame, 2.0);
        let path = std::path::Path::new(&dir).join(format!("{name}.png"));
        crate::write_png(&path, image.width, image.height, &image.pixels).unwrap();
    }
}

#[test]
fn two_thumbs_run_look_and_throw_at_once() {
    let mut page = Page::new(VIEW);
    page.picture("rest");
    let from = page.eye();
    page.down(1, (120.0, 270.0));
    page.to(1, (150.0, 200.0));
    page.wait(0.4);
    assert!(page.eye()[2] < from[2] - 1.0, "the stick runs up the yard");
    // The other thumb turns the view while the first still holds the stick, then throws and turns with one finger.
    page.down(2, (600.0, 160.0));
    page.to(2, (570.0, 150.0));
    let before = page.eye();
    page.wait(0.2);
    assert_ne!(page.eye(), before, "it's still running");
    page.up(2, (570.0, 150.0));
    let throw = page.middle("throw");
    page.down(2, throw);
    page.to(2, (throw.0 - 20.0, throw.1));
    page.wait(0.3);
    page.picture("play");
    page.up(2, throw);
    page.up(1, (150.0, 200.0));
    page.wait(0.2);
    let still = page.eye();
    page.wait(0.2);
    assert_eq!(page.eye(), still, "nothing sticks");
    // Two fingers of the right hand zoom.
    page.down(3, (560.0, 150.0));
    page.down(4, (620.0, 150.0));
    page.to(4, (700.0, 150.0));
    page.up(4, (700.0, 150.0));
    page.up(3, (560.0, 150.0));
    assert_ne!(page.eye(), still);
}

#[test]
fn a_ball_hits_a_target_it_is_aimed_at() {
    let mut page = Page::new(VIEW);
    let aim = page.id("aim");
    page.down(1, (560.0, 200.0));
    // Sweeps the view along the targets' height until one is under the aim, as a player would.
    let mut at = (560.0, 200.0);
    let mut on = false;
    for up in [30.0, 10.0, 10.0, 10.0] {
        at.1 -= up;
        for _ in 0..180 {
            at.0 += 6.0;
            page.to(1, at);
            on = page.doc.attr(aim, "class").is_some_and(|c| c.ends_with(" on"));
            if on {
                break;
            }
        }
        if on {
            break;
        }
    }
    assert!(on, "no target came under the aim");
    let throw = page.middle("throw");
    page.down(2, throw);
    page.wait(1.2);
    assert!(page.number("hits") > 0);
}

#[test]
fn the_menu_changes_the_stick_and_the_look() {
    let mut page = Page::new(VIEW);
    page.tap("pause");
    page.wait(0.1);
    page.picture("menu");
    page.choose("m-dpad");
    page.choose("t-candy");
    page.tap("resume");
    page.wait(0.2);
    let from = page.eye();
    let (x, y) = page.middle("move");
    page.down(1, (x + 40.0, y - 40.0));
    page.wait(0.3);
    page.picture("dpad");
    let to = page.eye();
    assert!(to[0] > from[0] + 0.5 && to[2] < from[2] - 0.5, "up and right at once");
    page.up(1, (x, y));
    page.tap("pause");
    page.choose("m-follow");
    page.choose("t-neon");
    page.tap("resume");
    page.down(1, (120.0, 270.0));
    page.to(1, (260.0, 200.0));
    page.wait(0.3);
    page.picture("neon");
}

#[test]
fn controls_are_arranged_and_put_back() {
    let mut page = Page::new(VIEW);
    page.tap("pause");
    page.tap("arrange");
    let throw = page.middle("throw");
    page.down(1, throw);
    page.to(1, (throw.0 - 160.0, throw.1 - 90.0));
    page.down(2, (400.0, 260.0));
    page.to(2, (330.0, 280.0));
    page.up(2, (330.0, 280.0));
    page.up(1, (throw.0 - 160.0, throw.1 - 90.0));
    page.wait(0.3);
    page.picture("arrange");
    assert_ne!(page.middle("throw"), throw);
    assert_eq!(page.number("hits"), 0);
    page.tap("reset");
    page.tap("done");
    page.wait(0.3);
    assert_eq!(page.middle("throw"), throw);
}

#[test]
fn it_fits_a_phone_held_upright() {
    let view = Viewport {
        width: 390.0,
        height: 844.0,
        auto_height: false,
    };
    let mut page = Page::new(view);
    page.down(1, (90.0, 700.0));
    page.to(1, (90.0, 640.0));
    page.wait(0.3);
    page.picture("upright");
    page.up(1, (90.0, 640.0));
    page.tap("pause");
    page.wait(0.2);
    page.picture("upright-menu");
    for id in ["arrange", "resume"] {
        let r = page.doc.drawn_rect(page.id(id)).unwrap();
        assert!(r.x >= 0.0 && r.x + r.w <= view.width, "{id} is off the screen: {r:?}");
    }
}

#[test]
fn a_run_locks_and_the_other_thumb_steers_it() {
    let mut page = Page::new(VIEW);
    page.down(1, (120.0, 290.0));
    page.to(1, (124.0, 160.0));
    page.up(1, (124.0, 160.0));
    page.wait(0.3);
    let from = page.eye();
    page.wait(0.5);
    assert!(page.eye()[2] < from[2] - 3.5, "it runs with no thumb on it");
    page.picture("run");
    page.down(2, (600.0, 160.0));
    page.to(2, (400.0, 160.0));
    page.up(2, (400.0, 160.0));
    let turned = page.eye();
    page.wait(0.3);
    assert!(
        (page.eye()[0] - turned[0]).abs() > 1.0,
        "the way it looks is the way it runs"
    );
    page.down(1, (120.0, 290.0));
    page.up(1, (120.0, 290.0));
    page.wait(0.1);
    let still = page.eye();
    page.wait(0.2);
    assert_eq!(page.eye(), still, "a touch stops it");
}

#[test]
fn a_gamepad_puts_the_controls_away_and_a_thumb_brings_them_back() {
    let mut page = Page::new(VIEW);
    let shown = |page: &mut Page, name: &str| {
        page.wait(0.4);
        page.picture(name);
        let frame = page.doc.frame(page.view);
        page.doc.render(&frame, 1.0).pixels
    };
    let before = shown(&mut page, "rest");
    for down in [true, false] {
        let button = ruin::PadButton::South;
        page.doc.input(User::FIRST, Input::Pad { button, down });
    }
    assert!(page.doc.touch_away());
    let away = shown(&mut page, "away");
    // The jump button's icon, drawn over the yard.
    let (x, y) = page.middle("jump");
    let at = (y as usize * VIEW.width as usize + x as usize) * 4;
    assert_ne!(before[at..at + 3], away[at..at + 3]);
    page.down(1, (120.0, 290.0));
    assert!(!page.doc.touch_away());
    page.up(1, (120.0, 290.0));
}
