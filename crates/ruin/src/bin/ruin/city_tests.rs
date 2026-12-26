//! The island map's app (examples/city.html), driven as a player would: zooming from the whole island to the street,
//! a waypoint and the way there, the legend, the drive and a wrong turn, by mouse, touch and gamepad. Making the island
//! takes a while without optimization, so few tests do much each.

use ruin::document::{Gesture, PadButton, PointerKind};
use ruin::view3d::Geometry;
use ruin::{Button, Input, NodeId, Pointer, User};

use crate::samples3d_tests::Page;

const U: User = User::FIRST;
/// Open country, with no panel over it.
const OPEN: (f32, f32) = (560.0, 420.0);

/// Whether element `id` has `class`.
fn has(page: &mut Page, id: &str, class: &str) -> bool {
    let (node, class) = (page.id(id), page.doc.class(class).unwrap());
    page.doc.has_class_id(node, class).unwrap()
}

/// The map's camera: where it looks, how far off it is, and how far down it's tilted.
fn aim(page: &Page) -> ([f32; 3], f32, f32) {
    let c = page.doc.view3d(page.id("map")).unwrap().camera;
    let d: [f32; 3] = std::array::from_fn(|i| c.eye[i] - c.target[i]);
    let far = d.iter().map(|v| v * v).sum::<f32>().sqrt();
    (c.target, far, (d[1] / far).asin().to_degrees())
}

/// Which way round the camera's turned, in degrees.
fn yaw(page: &Page) -> f32 {
    let c = page.doc.view3d(page.id("map")).unwrap().camera;
    (c.eye[0] - c.target[0]).atan2(c.eye[2] - c.target[2]).to_degrees()
}

/// How many models the map draws.
fn models(page: &Page) -> usize {
    let view = page.doc.view3d(page.id("map")).unwrap();
    view.shapes()
        .iter()
        .filter(|s| matches!(s.geometry, Geometry::Model { .. }))
        .count()
}

/// The elements that match `path`: names one inside another, each a `#id`, `.classes` or a tag.
fn all(page: &mut Page, path: &str) -> Vec<NodeId> {
    let mut found = vec![page.doc.tree().root()];
    for step in path.split(' ') {
        let classes: Vec<_> = (step.split('.').skip(1)).map(|c| page.doc.class(c).unwrap()).collect();
        let tag = (!step.starts_with(['.', '#'])).then(|| step.split('.').next().unwrap());
        let id = step.strip_prefix('#').map(|id| page.id(id));
        let doc = &page.doc;
        let fits = |n: NodeId| {
            let Some(e) = doc.tree().element(n) else { return false };
            id.is_none_or(|id| id == n)
                && tag.is_none_or(|t| doc.atoms().name(e.tag) == t)
                && classes.iter().all(|&c| doc.has_class_id(n, c).unwrap_or(false))
        };
        let mut next: Vec<NodeId> = Vec::new();
        for under in found {
            next.extend(doc.tree().descendants(under).filter(|&n| n != under && fits(n)));
        }
        found = next;
    }
    found
}

/// The middle of the first element at `path`, where it's drawn.
#[track_caller]
fn middle(page: &mut Page, path: &str) -> (f32, f32) {
    let n = all(page, path)[0];
    let r = page.doc.drawn_rect(n).unwrap();
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn wheel(page: &mut Page, dy: f32) {
    page.step(|doc| {
        doc.input(U, Input::PointerMove(Pointer::mouse(OPEN.0, OPEN.1)));
        doc.input(U, Input::Wheel { dx: 0.0, dy });
    });
}

#[test]
fn one_map_goes_from_the_whole_island_to_the_street() {
    let mut page = Page::open("city.html");
    page.steps(4);
    let (_, far, down) = aim(&page);
    assert!(far > 1500.0 && down > 85.0, "the island from above: {far} {down}");
    let at_first = models(&page);
    assert!(at_first >= 2, "{at_first}");
    // In toward the pointer: the ground there stays under it.
    for _ in 0..5 {
        wheel(&mut page, -400.0);
        page.steps(30);
    }
    page.steps(60);
    let (_, near, tilted) = aim(&page);
    assert!(near < 120.0 && tilted < 65.0, "{near} {tilted}");
    assert!(models(&page) > at_first, "buildings and finer ground");
    // The compass turns it as it's dragged, on or off the button, and points north again at a click.
    let north = page.middle("north");
    for by in [60.0, -10.0] {
        let was = yaw(&page);
        page.input(north.0, north.1, Some(true));
        page.input(north.0 + by, north.1, None);
        page.input(north.0 + by, north.1, Some(false));
        page.steps(60);
        assert!((yaw(&page) - was - by / 2.0).abs() < 1.0, "{was} {}", yaw(&page));
    }
    page.click(north);
    page.steps(120);
    assert!(yaw(&page).abs() < 1.0, "{}", yaw(&page));
    // Flat again, at the press of a button.
    let flat = page.middle("flat");
    page.click(flat);
    page.steps(90);
    assert!(aim(&page).2 > 85.0);
    assert_eq!(page.text("flat"), "3D");
    page.click(flat);
    // A drag moves the ground with it, and isn't a click.
    page.steps(90);
    let before = aim(&page).0;
    let (x, y) = OPEN;
    page.input(x, y, Some(true));
    for k in 1..=10 {
        page.input(x + 12.0 * k as f32, y + 8.0 * k as f32, None);
    }
    page.input(x + 120.0, y + 80.0, Some(false));
    let after = aim(&page).0;
    assert!(
        after[0] < before[0] - 3.0 && after[2] < before[2] - 2.0,
        "{before:?} {after:?}"
    );
    assert!(!page.on("card"));
    // And out, as far as it goes.
    let out = page.middle("zoom-out");
    for _ in 0..12 {
        page.click(out);
        page.steps(20);
    }
    page.steps(90);
    assert!((aim(&page).1 - far).abs() < 30.0, "{} {far}", aim(&page).1);
}

#[test]
fn a_waypoint_has_a_way_there_and_the_car_drives_it() {
    let mut page = Page::open("city.html");
    page.steps(4);
    // A kind of place, listed; one of them, picked.
    let story = middle(&mut page, ".sort.story .pick");
    page.click(story);
    page.steps(2);
    assert!(page.on("places"));
    let first = middle(&mut page, "#places button");
    page.click(first);
    page.steps(2);
    assert!(page.on("card"));
    assert_eq!(page.text("w-kind"), "Story");
    assert!(page.text("w-far").ends_with('m'), "{}", page.text("w-far"));
    assert!(middle(&mut page, "#steps li").0 > 0.0);
    // Hidden, its icons go, all but the one picked.
    let eye = middle(&mut page, ".sort.story .eye");
    page.click(eye);
    page.steps(2);
    let gone = all(&mut page, ".blip.story.gone").len();
    assert_eq!(gone, all(&mut page, ".blip.story").len() - 1);
    page.click(eye);

    // Off it goes, with the next turn and the small map.
    let go = page.middle("go");
    page.click(go);
    page.steps(240);
    assert!(page.doc.view3d(page.id("mini")).is_some(), "the small map");
    let (_, far, down) = aim(&page);
    assert!(far < 25.0 && down < 40.0, "behind the car: {far} {down}");
    assert_ne!(page.text("speed"), "0");
    assert!(!has(&mut page, "next", "idle"));
    // A turn it didn't ask for: another way is found, to the same place.
    let mut lost = false;
    for k in 0..48 {
        if lost {
            break;
        }
        let turn = page.middle(if k % 2 == 0 { "steer-left" } else { "steer-right" });
        page.click(turn);
        for _ in 0..12 {
            page.steps(10);
            lost |= has(&mut page, "again", "on");
        }
    }
    assert!(lost, "it never left the route");
    page.steps(120);
    assert!(!has(&mut page, "next", "idle"));
    let stop = page.middle("stop");
    page.click(stop);
    page.steps(120);
    assert!(aim(&page).1 > 100.0);
    let clear = page.middle("clear");
    page.click(clear);
    page.steps(2);
    assert!(!page.on("card"));
}

#[test]
fn touch_and_a_gamepad_move_the_map() {
    let mut page = Page::open("city.html");
    page.steps(4);
    let finger = |id: u64, x: f32, y: f32| Pointer::new(PointerKind::Touch, id, x, y);
    let (_, far, _) = aim(&page);
    page.step(|doc| {
        for (id, x) in [(1, 520.0), (2, 600.0)] {
            doc.input(
                U,
                Input::PointerDown {
                    pointer: finger(id, x, 420.0),
                    button: Button::Primary,
                },
            );
        }
    });
    page.step(|doc| {
        doc.input(U, Input::PointerMove(finger(1, 440.0, 420.0)));
        doc.input(U, Input::PointerMove(finger(2, 680.0, 420.0)));
    });
    let near = aim(&page).1;
    assert!(
        (near * 3.0 / far - 1.0).abs() < 0.05,
        "three times as near: {far} {near}"
    );
    page.step(|doc| {
        for (id, x) in [(1, 440.0), (2, 680.0)] {
            doc.input(
                U,
                Input::PointerUp {
                    pointer: finger(id, x, 420.0),
                    button: Button::Primary,
                },
            );
        }
    });
    page.steps(2);
    assert!(!page.on("card"), "a pinch isn't a tap");
    // A touchpad's pinch too.
    page.step(|doc| {
        doc.input(U, Input::Gesture(Gesture::at(OPEN.0, OPEN.1).with_scale(0.5)));
    });
    assert!(aim(&page).1 > near * 1.8);

    // The gamepad: the right trigger comes nearer, the reticle's shown, and A drops a waypoint under it.
    let press = |page: &mut Page, button: PadButton, down: bool| {
        page.step(|doc| {
            doc.input(U, Input::Pad { button, down });
        });
    };
    let far = aim(&page).1;
    press(&mut page, PadButton::RightTrigger, true);
    page.steps(60);
    press(&mut page, PadButton::RightTrigger, false);
    page.steps(30);
    assert!(aim(&page).1 < far * 0.5);
    assert_eq!(all(&mut page, ".with-pad").len(), 1);
    press(&mut page, PadButton::South, true);
    press(&mut page, PadButton::South, false);
    assert!(page.on("card"));
}
