//! The radar's app, driven as a user would: clicks on contacts in the scope and the list, a drag that turns the
//! view, and a click on the gizmo's up axis.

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
        let name = "radar.html";
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        let app = samples::app(name, &mut doc).expect("the radar's app");
        let mut page = Page { doc, app, time: 1.0 };
        page.step(|_| ());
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

    /// Moves the pointer to (`x`, `y`), pressing the button (`Some(true)`) or letting it go there.
    fn pointer(&mut self, x: f32, y: f32, button: Option<bool>) {
        let p = Pointer::mouse(x, y).at_time(self.time);
        self.step(|doc| {
            doc.input(User::FIRST, Input::PointerMove(p));
            let pressed = Button::Primary;
            match button {
                Some(true) => {
                    doc.input(
                        User::FIRST,
                        Input::PointerDown {
                            pointer: p,
                            button: pressed,
                        },
                    );
                }
                Some(false) => {
                    doc.input(
                        User::FIRST,
                        Input::PointerUp {
                            pointer: p,
                            button: pressed,
                        },
                    );
                }
                None => {}
            }
        });
    }

    fn click(&mut self, x: f32, y: f32) {
        self.pointer(x, y, Some(true));
        self.pointer(x, y, Some(false));
    }

    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    fn middle(&self, id: &str) -> (f32, f32) {
        let r = self.doc.element_rect(self.id(id)).unwrap();
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// A page point in 3D view `view` that picks `want`, the first a scan of its box finds.
    fn find(&self, view: &str, want: u64) -> (f32, f32) {
        let r = self.doc.element_rect(self.id(view)).unwrap();
        let mut y = r.y;
        while y < r.y + r.h {
            let mut x = r.x;
            while x < r.x + r.w {
                if self.doc.pick3d(self.id(view), x, y) == Some(want) {
                    return (x, y);
                }
                x += 2.0;
            }
            y += 2.0;
        }
        panic!("nothing in {view} picks {want}");
    }

    /// The contact whose row is picked.
    fn picked(&self) -> usize {
        (0..5)
            .find(|k| {
                let class = self.attr(self.id(&format!("c{k}")), "class").unwrap_or_default();
                class.split_whitespace().any(|c| c == "picked")
            })
            .unwrap()
    }

    fn attr(&self, node: NodeId, name: &str) -> Option<String> {
        let name = self.doc.atoms().get(name)?;
        Some(self.doc.tree().element(node)?.attr(name)?.value.to_string())
    }

    fn text(&self, id: &str) -> String {
        let tree = self.doc.tree();
        tree.children(self.id(id))
            .find_map(|c| tree.get(c)?.text())
            .unwrap_or_default()
            .to_string()
    }

    /// Where 3D view `view`'s camera is.
    fn eye(&self, view: &str) -> [f32; 3] {
        self.doc.view3d(self.id(view)).unwrap().camera.eye
    }
}

#[test]
fn a_click_on_a_contact_in_the_scope_picks_it() {
    let mut page = Page::new();
    assert_eq!(page.picked(), 0);
    assert_eq!(page.text("t-name"), "Kestrel 1");
    let (x, y) = page.find("scope", 2);
    page.click(x, y);
    assert_eq!(page.picked(), 2);
    assert_eq!(page.text("t-name"), "Bandit A");
    assert!(page.text("t-range").ends_with(" km"), "{}", page.text("t-range"));
    // And from the list.
    let (x, y) = page.middle("c4");
    page.click(x, y);
    assert_eq!(page.picked(), 4);
    assert_eq!(page.text("t-name"), "Unknown");
}

#[test]
fn a_drag_turns_the_view_and_a_click_on_nothing_picks_nothing() {
    let mut page = Page::new();
    let r = page.doc.element_rect(page.id("scope")).unwrap();
    // Low in the scope's corner, away from the rings and contacts.
    let (x, y) = (r.x + 30.0, r.y + r.h - 40.0);
    let before = page.eye("scope");
    page.pointer(x, y, Some(true));
    for k in 1..=10 {
        page.pointer(x + k as f32 * 20.0, y, None);
    }
    page.pointer(x + 200.0, y, Some(false));
    let after = page.eye("scope");
    let turned = (after[0].atan2(after[2]) - before[0].atan2(before[2])).to_degrees();
    assert!(turned.abs() > 40.0, "turned {turned}");
    assert_eq!(page.picked(), 0, "a drag isn't a click");
    // The gizmo turns with the scope.
    let g = page.eye("gizmo");
    assert!((g[0].atan2(g[2]) - after[0].atan2(after[2])).abs() < 1e-3);
}

#[test]
fn the_gizmo_s_up_axis_looks_down_from_above() {
    let mut page = Page::new();
    let (x, y) = page.find("gizmo", 101);
    page.click(x, y);
    for _ in 0..90 {
        page.step(|_| ());
    }
    let eye = page.eye("scope");
    let pitch = eye[1].atan2(eye[0].hypot(eye[2])).to_degrees();
    assert!(pitch > 80.0, "pitch {pitch}");
    if let Ok(dir) = std::env::var("RUIN_RADAR_PNG") {
        let frame = page.doc.frame(VIEW);
        let image = page.doc.render(&frame, 1.0);
        crate::write_png(std::path::Path::new(&dir), image.width, image.height, &image.pixels).unwrap();
    }
}

#[test]
fn the_radar_draws_from_any_angle() {
    let mut page = Page::new();
    for _ in 0..40 {
        page.step(|_| ());
    }
    if let Ok(dir) = std::env::var("RUIN_RADAR_PNG") {
        let frame = page.doc.frame(VIEW);
        let image = page.doc.render(&frame, 1.0);
        let path = std::path::Path::new(&dir).with_file_name("radar-orbit.png");
        crate::write_png(&path, image.width, image.height, &image.pixels).unwrap();
    }
    // Low over the ground, the rings run under the camera's feet and are cut there.
    let (x, y) = page.middle("v-low");
    page.click(x, y);
    for _ in 0..90 {
        page.step(|_| ());
    }
    let frame = page.doc.frame(VIEW);
    assert!(frame.display_list.cmds.len() > 50);
    if let Ok(dir) = std::env::var("RUIN_RADAR_PNG") {
        let image = page.doc.render(&frame, 1.0);
        let path = std::path::Path::new(&dir).with_file_name("radar-low.png");
        crate::write_png(&path, image.width, image.height, &image.pixels).unwrap();
    }
}
