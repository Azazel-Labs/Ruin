//! The map and 3D samples' apps, driven as a user would. The molecule: a click on an atom, the styles, and the
//! view resting under the pointer. The orbits: a click on a moon, and the hidden lines' modes. The city map:
//! waypoints, panning, zooming and the legend. The world map: a zone's card, opening zones and the quest log.

use ruin::{Button, Damage, Document, Input, NodeId, Pointer, User, Viewport};

use crate::samples::{self, App};

pub(crate) const VIEW: Viewport = Viewport {
    width: 1280.0,
    height: 720.0,
    auto_height: false,
};

pub(crate) struct Page {
    pub(crate) doc: Document,
    app: Box<dyn App>,
    pub(crate) time: f64,
    pub(crate) view: Viewport,
}

impl Page {
    fn new() -> Page {
        Page::open("molecule.html")
    }

    pub(crate) fn open(name: &str) -> Page {
        Page::open_in(name, VIEW)
    }

    /// The sample `name` in a window of another size: a phone's.
    pub(crate) fn open_in(name: &str, view: Viewport) -> Page {
        let html = samples::SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
        let mut doc = samples::document(name, html);
        let app = samples::app(name, &mut doc).expect("the sample's app");
        let mut page = Page {
            doc,
            app,
            time: 1.0,
            view,
        };
        page.step(|_| ());
        page.step(|_| ());
        page
    }

    pub(crate) fn step(&mut self, input: impl FnOnce(&mut Document)) {
        let damage = self.step_damage(input);
        self.doc.give_back_damage(damage);
    }

    /// A step, and what it changed in the frame, for a renderer to draw (then give back to the document).
    pub(crate) fn step_damage(&mut self, input: impl FnOnce(&mut Document)) -> Damage {
        input(&mut self.doc);
        self.time += 1.0 / 60.0;
        self.doc.set_time(self.time);
        self.app.frame(&mut self.doc, self.time);
        self.doc.update(self.view)
    }

    pub(crate) fn steps(&mut self, n: usize) {
        for _ in 0..n {
            self.step(|_| ());
        }
    }

    pub(crate) fn input(&mut self, x: f32, y: f32, button: Option<bool>) {
        let damage = self.input_damage(x, y, button);
        self.doc.give_back_damage(damage);
    }

    /// [`Page::input`], and what it changed in the frame (see [`Page::step_damage`]).
    pub(crate) fn input_damage(&mut self, x: f32, y: f32, button: Option<bool>) -> Damage {
        let pointer = Pointer::mouse(x, y).at_time(self.time);
        self.step_damage(|doc| {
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
        })
    }

    pub(crate) fn click(&mut self, (x, y): (f32, f32)) {
        self.input(x, y, Some(true));
        self.input(x, y, Some(false));
    }

    pub(crate) fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    /// The middle of element `id` where it's drawn, moved by a pin ([`Document::pin3d`]).
    pub(crate) fn middle(&self, id: &str) -> (f32, f32) {
        let r = self.doc.drawn_rect(self.id(id)).unwrap();
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// Where a click lands on node `node` of the stage's scene: its middle, if nothing is in front of it there.
    pub(crate) fn aim(&self, node: ruin::view3d::scene::SceneNode) -> (f32, f32) {
        let stage = self.id("stage");
        let p = self.doc.scene3d(stage).unwrap().world_point(node, [0.0; 3]).unwrap();
        let (x, y) = self.doc.project3d(stage, p).unwrap();
        let r = self.doc.drawn_rect(stage).unwrap();
        let at = (r.x + x, r.y + y);
        if self.doc.pick_scene3d(stage, at.0, at.1) == Some(node) {
            at
        } else {
            self.find(node.pick_id())
        }
    }

    /// A page point on the stage that picks atom `want`.
    pub(crate) fn find(&self, want: u64) -> (f32, f32) {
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

    pub(crate) fn text(&self, id: &str) -> String {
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
        let c = page.doc.view3d(page.id("stage")).unwrap().camera;
        (0..3).map(|k| (c.eye[k] - c.target[k]).powi(2)).sum::<f32>().sqrt()
    };
    let near = r(&page);
    let click = page.middle("m-fill");
    page.click(click);
    page.steps(90);
    assert!(r(&page) > near + 1.5, "{near} -> {}", r(&page));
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
    // Corvo, the third moon, a node of the stage's scene.
    let corvo = page.doc.scene3d(page.id("stage")).unwrap().find("Corvo").unwrap();
    let at = page.aim(corvo);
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
        let lines = view.shapes().iter().filter(|s| s.geometry.has_lines());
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

/// Whether element `id` has `class`.
fn has(page: &mut Page, id: &str, class: &str) -> bool {
    let (node, class) = (page.id(id), page.doc.class(class).unwrap());
    page.doc.has_class_id(node, class).unwrap()
}

/// The city map's camera: where it looks, and how far off it is.
fn aim(page: &Page) -> ([f32; 3], f32) {
    let cam = page.doc.view3d(page.id("map")).unwrap().camera;
    let d: f32 = (0..3).map(|i| (cam.eye[i] - cam.target[i]).powi(2)).sum::<f32>().sqrt();
    (cam.target, d)
}

/// A point of the city map with no icon, label or panel over it.
const OPEN_GROUND: (f32, f32) = (560.0, 560.0);

#[test]
fn a_click_on_a_place_sets_a_waypoint_and_a_right_click_clears_it() {
    let mut page = Page::open("city.html");
    assert!(!page.on("route"));
    assert!(page.text("d-2").ends_with("by road"), "{}", page.text("d-2"));
    let at = page.middle("b-2");
    page.click(at);
    assert!(page.on("route"));
    assert!(page.on("flag"));
    assert!(has(&mut page, "b-2", "target"));
    assert_eq!(page.text("w-name"), "Rosa: Millrace");
    assert!(page.text("w-time").ends_with("min by car"));
    page.step(|doc| {
        let pointer = Pointer::mouse(OPEN_GROUND.0, OPEN_GROUND.1);
        doc.input(User::FIRST, Input::PointerMove(pointer));
        doc.input(
            User::FIRST,
            Input::PointerDown {
                pointer,
                button: Button::Secondary,
            },
        );
    });
    assert!(!page.on("route"));
    assert!(!has(&mut page, "b-2", "target"));
}

#[test]
fn a_click_on_the_ground_marks_a_spot_on_the_nearest_street() {
    let mut page = Page::open("city.html");
    page.click(OPEN_GROUND);
    assert!(page.on("route"));
    assert!(
        page.text("w-name").starts_with("Marked spot, "),
        "{}",
        page.text("w-name")
    );
}

#[test]
fn a_drag_pans_the_map_without_setting_a_waypoint() {
    let mut page = Page::open("city.html");
    let (before, _) = aim(&page);
    let (x, y) = OPEN_GROUND;
    page.input(x, y, Some(true));
    for k in 1..=10 {
        page.input(x + 12.0 * k as f32, y + 6.0 * k as f32, None);
    }
    page.input(x + 120.0, y + 60.0, Some(false));
    let (after, _) = aim(&page);
    // Dragged right and down, the ground follows the pointer: the map looks further west and north.
    assert!(
        after[0] < before[0] - 3.0 && after[2] < before[2] - 1.0,
        "{before:?} {after:?}"
    );
    assert!(!page.on("route"));
}

#[test]
fn the_wheel_and_the_zoom_buttons_zoom() {
    let mut page = Page::open("city.html");
    let (_, far) = aim(&page);
    page.step(|doc| {
        doc.input(
            User::FIRST,
            Input::PointerMove(Pointer::mouse(OPEN_GROUND.0, OPEN_GROUND.1)),
        );
        doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: -400.0 });
    });
    page.steps(60);
    let (_, near) = aim(&page);
    assert!(near < far * 0.7, "{near} {far}");
    let at = page.middle("zoom-out");
    for _ in 0..6 {
        page.click(at);
    }
    page.steps(90);
    let (_, out) = aim(&page);
    assert!(out > far, "{out} {far}");
    assert!(has(&mut page, "map", "far"));
}

#[test]
fn the_legend_hides_and_shows_a_kind_of_place() {
    let mut page = Page::open("city.html");
    assert_eq!(page.text("n-0"), "3");
    let at = page.middle("k-0");
    page.click(at);
    assert!(has(&mut page, "k-0", "off"));
    for b in ["b-1", "b-2", "b-3"] {
        assert!(has(&mut page, b, "hidden"), "{b}");
    }
    assert!(!has(&mut page, "b-0", "hidden"));
    page.click(at);
    assert!(!has(&mut page, "b-1", "hidden"));
}

/// How much the world map is zoomed: its drawn width over its own.
fn map_zoom(page: &Page) -> f32 {
    page.doc.drawn_rect(page.id("map")).unwrap().w / 1100.0
}

/// The world map's name of zone `k`, where nothing but the zone takes the pointer.
fn zone_name(page: &Page, k: usize) -> (f32, f32) {
    page.middle(&format!("pin-{k}"))
}

fn hover(page: &mut Page, (x, y): (f32, f32)) {
    page.input(x, y, None);
    page.steps(2);
}

#[test]
fn a_zone_under_the_pointer_lights_up_with_its_card() {
    let mut page = Page::open("map.html");
    let at = zone_name(&page, 2);
    hover(&mut page, at);
    assert!(has(&mut page, "hot-2", "on"));
    assert!(has(&mut page, "card", "on"));
    assert_eq!(page.text("card-name"), "Mirefen");
    assert_eq!(page.text("card-levels"), "Levels 14–22 · Easy");
    assert!(has(&mut page, "card-levels", "easy"));
    assert_ne!(page.text("cursor-at"), "—");
    let at = zone_name(&page, 4);
    hover(&mut page, at);
    assert!(!has(&mut page, "hot-2", "on"));
    assert!(has(&mut page, "hot-4", "on"));
    assert_eq!(page.text("card-name"), "Ember Wastes");
    // Over the quest log, no zone is.
    let at = page.middle("q-0");
    hover(&mut page, at);
    assert!(!has(&mut page, "card", "on"));
    assert_eq!(page.text("cursor-at"), "—");
}

#[test]
fn a_click_opens_a_zone_and_the_breadcrumb_or_a_right_click_backs_out() {
    let mut page = Page::open("map.html");
    page.steps(30);
    let whole = map_zoom(&page);
    page.click(zone_name(&page, 4));
    page.steps(60);
    assert!(has(&mut page, "screen", "zoned"));
    assert_eq!(page.text("title"), "EMBER WASTES");
    assert!(has(&mut page, "shade-0", "on"));
    assert!(!has(&mut page, "shade-4", "on"));
    assert!(has(&mut page, "qa-3", "here"));
    assert!(map_zoom(&page) > whole * 1.8, "{} {whole}", map_zoom(&page));
    page.click(page.middle("back"));
    page.steps(60);
    assert!(!has(&mut page, "screen", "zoned"));
    assert!((map_zoom(&page) - whole).abs() < 0.01);
    page.click(zone_name(&page, 0));
    page.steps(30);
    assert_eq!(page.text("title"), "VERDANT MARCH");
    page.step(|doc| {
        let pointer = Pointer::mouse(640.0, 400.0);
        doc.input(User::FIRST, Input::PointerMove(pointer));
        doc.input(
            User::FIRST,
            Input::PointerDown {
                pointer,
                button: Button::Secondary,
            },
        );
    });
    assert!(!has(&mut page, "screen", "zoned"));
}

#[test]
fn the_wheel_zooms_into_the_zone_under_the_pointer_and_back_out() {
    let mut page = Page::open("map.html");
    let at = zone_name(&page, 1);
    let wheel = |page: &mut Page, dy: f32| {
        page.step(|doc| {
            doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(at.0, at.1)));
            doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy });
        })
    };
    wheel(&mut page, -20.0);
    assert!(!has(&mut page, "screen", "zoned"), "a nudge of the wheel isn't a step");
    wheel(&mut page, -100.0);
    assert_eq!(page.text("title"), "HIGHMERE VALE");
    wheel(&mut page, 120.0);
    assert!(!has(&mut page, "screen", "zoned"));
}

#[test]
fn the_quest_log_lights_a_quests_area_and_opens_its_zone() {
    let mut page = Page::open("map.html");
    assert!(!has(&mut page, "qa-1", "lit"));
    let at = page.middle("q-1");
    hover(&mut page, at);
    assert!(has(&mut page, "qa-1", "lit"));
    page.click(page.middle("q-1"));
    page.steps(30);
    assert_eq!(page.text("title"), "MIREFEN");
    assert!(has(&mut page, "qa-1", "here"));
    assert!(!has(&mut page, "qa-0", "here"));
    hover(&mut page, (640.0, 400.0));
    assert!(!has(&mut page, "qa-1", "lit"));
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
