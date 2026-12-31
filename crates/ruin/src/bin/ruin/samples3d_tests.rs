//! The map and 3D samples' apps, driven as a user would. The molecule: a click on an atom, the styles, and the
//! view resting under the pointer. The orbits: a click on a moon, and the hidden lines' modes. The voxel island: digging,
//! building and turning it. The world map: a zone's card, opening zones and the quest log. The visualizers: a handle, a turned
//! view and the cube.

use ruin::{Button, Damage, Document, Input, NodeId, Pointer, User, Viewport};

use crate::samples::{self, App, PageFrom};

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

    pub(crate) fn step<T>(&mut self, input: impl FnOnce(&mut Document) -> T) {
        let damage = self.step_damage(input);
        self.doc.give_back_damage(damage);
    }

    /// A step, and what it changed in the frame, for a renderer to draw (then give back to the document).
    pub(crate) fn step_damage<T>(&mut self, input: impl FnOnce(&mut Document) -> T) -> Damage {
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
    pub(crate) fn on(&mut self, id: &str) -> bool {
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

/// How high the voxel island is under the pointer, as the page says.
fn high(page: &Page) -> f32 {
    page.text("under-high").trim_end_matches(" m").parse().unwrap()
}

#[test]
fn the_voxel_island_is_dug_and_built_on_where_it_is_pressed() {
    let mut page = Page::open("voxels.html");
    let (x, y) = page.middle("stage");
    page.input(x, y, None);
    assert!(page.on("under"));
    let first = high(&page);
    let hold = |page: &mut Page| {
        page.input(x, y, Some(true));
        page.steps(40);
        page.input(x, y, Some(false));
    };
    hold(&mut page);
    let dug = high(&page);
    assert!(dug < first - 2.0, "{first} m, dug to {dug} m");
    // A swatch picks the tool that builds with it.
    page.click(page.middle("s-gold"));
    hold(&mut page);
    assert!(high(&page) > dug + 2.0, "{dug} m, built up to {} m", high(&page));
    assert_eq!(page.text("under-name"), "Gold");
    // A pit with nothing over it, then a new island.
    page.click(page.middle("new"));
    page.input(x, y, None);
    assert_ne!(page.text("under-name"), "Gold");
}

#[test]
fn a_drag_on_the_sky_turns_the_voxel_island_and_digs_nothing() {
    let mut page = Page::open("voxels.html");
    let stage = page.id("stage");
    let (x, y) = page.middle("stage");
    let shapes = |page: &Page| page.doc.view3d(stage).unwrap().shapes()[0].clone();
    let (eye, ground) = (page.eye(), shapes(&page));
    page.input(8.0, 300.0, None);
    assert!(!page.on("under"), "the sky");
    page.input(8.0, 300.0, Some(true));
    page.input(x, y, None);
    page.steps(20);
    page.input(x, y, Some(false));
    assert!((page.eye()[0] - eye[0]).abs() > 5.0);
    assert_eq!(shapes(&page), ground);
}

/// Whether element `id` has `class`.
fn has(page: &mut Page, id: &str, class: &str) -> bool {
    let (node, class) = (page.id(id), page.doc.class(class).unwrap());
    page.doc.has_class_id(node, class).unwrap()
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

/// Where scene point `p` of view `id` is on the page.
fn seen(page: &Page, id: &str, p: [f32; 3]) -> (f32, f32) {
    let view = page.id(id);
    let r = page.doc.drawn_rect(view).unwrap();
    let (x, y) = page.doc.project3d(view, p).unwrap();
    (r.x + x, r.y + y)
}

fn eye_of(page: &Page, id: &str) -> [f32; 3] {
    page.doc.view3d(page.id(id)).unwrap().camera.eye
}

#[test]
fn a_visualizers_handle_changes_what_it_shows_and_elsewhere_a_drag_turns_the_view() {
    let mut page = Page::open("visualizers.html");
    // The dial's far end goes to and fro by itself; its start doesn't, and is where the dial's zero is.
    let (dial, was) = ("v4", eye_of(&page, "v4"));
    let (x, y) = seen(&page, dial, [2.2, 0.02, 0.0]);
    page.input(x, y, None);
    page.steps(2);
    assert!(has(&mut page, dial, "over"));
    page.input(x, y, Some(true));
    page.input(x - 20.0, y + 20.0, None);
    page.input(x - 40.0, y + 30.0, None);
    // Still over it: the start came with the pointer, and the view didn't turn.
    assert_eq!(eye_of(&page, dial), was);
    page.input(x - 40.0, y + 30.0, Some(false));
    page.steps(2);
    assert!(has(&mut page, dial, "over"));
    page.input(x, y, None);
    page.steps(2);
    assert!(!has(&mut page, dial, "over"));

    // Where there's no handle the view turns.
    let r = page.doc.drawn_rect(page.id(dial)).unwrap();
    let (x, y) = (r.x + 12.0, r.y + 12.0);
    page.input(x, y, Some(true));
    page.input(x + 60.0, y, None);
    page.input(x + 60.0, y, Some(false));
    page.steps(1);
    assert_ne!(eye_of(&page, dial), was);
}

#[test]
fn a_click_on_the_corner_cube_looks_from_that_side() {
    // Tall enough for the last row.
    let view = Viewport { height: 2400.0, ..VIEW };
    let mut page = Page::open_in("visualizers.html", view);
    let at = page.middle("cube");
    let top = seen(&page, "cube", [0.0, 1.0, 0.0]);
    // The cube fills most of its corner, whatever its view's camera does.
    assert!(top.1 < at.1 - 8.0, "{top:?} over {at:?}");
    page.click(top);
    page.steps(90);
    let [x, y, z] = eye_of(&page, "v14");
    assert!(y > 10.0 && x.hypot(z) < 0.5, "from {x}, {y}, {z}");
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
        samples::app_name(&examples.join("radar.html"), PageFrom::File).as_deref(),
        Some("radar.html")
    );
    assert_eq!(
        samples::app_name(std::path::Path::new("editor.rs"), PageFrom::Rust).as_deref(),
        Some("editor.rs")
    );
    assert_eq!(
        samples::app_name(std::path::Path::new("Cargo.toml"), PageFrom::File),
        None
    );
}
