//! The 3D samples' apps, driven as a user would. The molecule: a click on an atom, the styles, and the view
//! resting under the pointer. The orbits: a click on a moon, and the hidden lines' modes. The city: a click on a
//! building, and the district list.

use sprig::{Button, Document, Input, NodeId, Pointer, User, Viewport};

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
        Page::open("molecule.html")
    }

    fn open(name: &str) -> Page {
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        let app = samples::app(name, &mut doc).expect("the sample's app");
        let mut page = Page { doc, app, time: 1.0 };
        page.step(|_| ());
        page.step(|_| ());
        page
    }

    fn step(&mut self, input: impl FnOnce(&mut Document)) {
        input(&mut self.doc);
        self.time += 1.0 / 60.0;
        self.doc.set_time(self.time);
        self.app.frame(&mut self.doc, self.time);
        self.doc.update(VIEW);
    }

    fn steps(&mut self, n: usize) {
        for _ in 0..n {
            self.step(|_| ());
        }
    }

    fn input(&mut self, x: f32, y: f32, button: Option<bool>) {
        let pointer = Pointer::mouse(x, y).at_time(self.time);
        self.step(|doc| {
            doc.input(User::FIRST, Input::PointerMove(pointer));
            let primary = Button::Primary;
            let event = match button {
                Some(true) => Input::PointerDown {
                    pointer,
                    button: primary,
                },
                Some(false) => Input::PointerUp {
                    pointer,
                    button: primary,
                },
                None => return,
            };
            doc.input(User::FIRST, event);
        });
    }

    fn click(&mut self, (x, y): (f32, f32)) {
        self.input(x, y, Some(true));
        self.input(x, y, Some(false));
    }

    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    fn middle(&self, id: &str) -> (f32, f32) {
        let r = self.doc.element_rect(self.id(id)).unwrap();
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// A page point on the stage that picks atom `want`.
    fn find(&self, want: u64) -> (f32, f32) {
        let stage = self.id("stage");
        let r = self.doc.element_rect(stage).unwrap();
        let mut y = r.y;
        while y < r.y + r.h {
            let mut x = r.x;
            while x < r.x + r.w {
                if self.doc.pick3d(stage, x, y) == Some(want) {
                    return (x, y);
                }
                x += 2.0;
            }
            y += 2.0;
        }
        panic!("nothing picked as {want} on the stage");
    }

    fn text(&self, id: &str) -> String {
        let tree = self.doc.tree();
        tree.children(self.id(id))
            .find_map(|c| tree.get(c)?.text())
            .unwrap_or_default()
            .to_string()
    }

    /// Whether element `id` has class "on".
    fn on(&mut self, id: &str) -> bool {
        let (node, class) = (self.id(id), self.doc.class("on").unwrap());
        self.doc.has_class_id(node, class).unwrap()
    }

    fn eye(&self) -> [f32; 3] {
        self.doc.view3d(self.id("stage")).unwrap().camera.eye
    }
}

#[test]
fn a_click_on_an_atom_reads_it_out_and_pins_its_name_over_it() {
    let mut page = Page::new();
    assert_eq!(page.text("a-name"), "N7");
    // O2, the ninth atom.
    let at = page.find(9);
    page.click(at);
    assert_eq!(page.text("a-name"), "O2");
    assert_eq!(page.text("a-kind"), "Oxygen");
    assert_eq!(page.text("a-bonds"), "C2");
    assert_eq!(page.text("tag-name"), "O2");
    page.steps(2);
    // The pinned name sits just over where it was clicked.
    let tag = page.doc.drawn_rect(page.id("tag")).unwrap();
    assert!((tag.x + tag.w / 2.0 - at.0).abs() < 30.0, "{tag:?} vs {at:?}");
    assert!(tag.y + tag.h < at.1 + 2.0, "{tag:?} vs {at:?}");
}

#[test]
fn it_turns_on_its_own_until_the_pointer_rests_on_it() {
    let mut page = Page::new();
    let before = page.eye();
    page.steps(30);
    let turned = page.eye();
    assert!((turned[0] - before[0]).abs() > 1e-3, "drifts");
    let (x, y) = page.middle("stage");
    page.input(x, y + 200.0, None);
    let rest = page.eye();
    page.steps(30);
    assert_eq!(page.eye(), rest, "held still under the pointer");
}

#[test]
fn space_filling_swells_the_atoms_and_backs_the_camera_off() {
    let mut page = Page::new();
    let r = |page: &Page| {
        let e = page.eye();
        (e[0] * e[0] + (e[1] + 0.4) * (e[1] + 0.4) + e[2] * e[2]).sqrt()
    };
    let near = r(&page);
    let click = page.middle("m-fill");
    page.click(click);
    page.steps(90);
    assert!(r(&page) > near + 4.0, "{near} -> {}", r(&page));
    let class = page.doc.atoms().get("class").unwrap();
    let on = |page: &Page, id: &str| {
        page.doc
            .tree()
            .element(page.id(id))
            .unwrap()
            .attr(class)
            .unwrap()
            .value
            .contains("on")
    };
    assert!(on(&page, "m-fill") && !on(&page, "m-balls"));
    let frame = page.doc.frame(VIEW);
    assert!(frame.display_list.cmds.len() > 24, "every atom drawn");
}

#[test]
fn a_click_on_a_moon_follows_it() {
    let mut page = Page::open("orbits.html");
    assert_eq!(page.text("m-name"), "Lumen");
    // Corvo, the third moon.
    let at = page.find(2);
    page.click(at);
    assert_eq!(page.text("m-name"), "Corvo");
    assert_eq!(page.text("m-kind"), "Volcanic, tidally heated");
    assert_eq!(page.text("m-tilt"), "+22°");
}

#[test]
fn the_hidden_lines_modes_set_how_lines_behind_solids_are_drawn() {
    let mut page = Page::open("orbits.html");
    let shares = |page: &Page| -> Vec<f32> {
        let view = page.doc.view3d(page.id("stage")).unwrap();
        let lines = view.shapes.iter().filter(|s| s.geometry.has_lines());
        lines.filter_map(|s| s.stroke.map(|s| s.hidden)).collect()
    };
    assert!(shares(&page).iter().all(|s| (s - 0.28).abs() < 1e-3));
    for (button, want) in [("h-gone", 0.0), ("h-shown", 1.0)] {
        let click = page.middle(button);
        page.click(click);
        page.steps(90);
        assert!(
            shares(&page).iter().all(|s| (s - want).abs() < 1e-3),
            "{button}: {:?}",
            shares(&page)
        );
    }
}

#[test]
fn a_click_on_a_building_flies_to_its_district() {
    let mut page = Page::open("city.html");
    assert_eq!(page.text("d-name"), "Saltmere");
    let far = page.eye();
    // The first building laid out is a Glass Quarter tower.
    let at = page.find(1);
    page.click(at);
    assert_eq!(page.text("d-name"), "Glass Quarter");
    assert!(page.on("pin-1"));
    page.steps(180);
    let near = page.eye();
    let length = |v: [f32; 3]| v.iter().map(|c| c * c).sum::<f32>().sqrt();
    assert!(length(near) < length(far), "{near:?} {far:?}");
}

#[test]
fn the_district_list_picks_a_district_and_back_the_whole_city() {
    let mut page = Page::open("city.html");
    let whole = page.text("d-count");
    for (button, name) in [
        ("go-2", "Hillside"),
        ("go-4", "Lighthouse Point"),
        ("go-all", "Saltmere"),
    ] {
        let at = page.middle(button);
        page.click(at);
        assert_eq!(page.text("d-name"), name);
        assert!(page.on(button), "{button}");
    }
    assert_eq!(page.text("d-count"), whole);
}

#[test]
fn every_sample_with_an_app_says_so() {
    for (name, html) in samples::SAMPLES {
        let mut doc = samples::document(name, html);
        assert_eq!(samples::has_app(name), samples::app(name, &mut doc).is_some(), "{name}");
    }
}

#[test]
fn the_repository_examples_find_their_apps() {
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    assert_eq!(
        samples::app_name(&examples.join("radar.html"), false).as_deref(),
        Some("radar.html")
    );
    assert_eq!(
        samples::app_name(std::path::Path::new("editor.rs"), true).as_deref(),
        Some("editor.rs")
    );
    assert_eq!(samples::app_name(std::path::Path::new("Cargo.toml"), false), None);
}
