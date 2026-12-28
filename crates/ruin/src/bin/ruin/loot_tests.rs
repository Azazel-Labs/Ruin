//! The loot sample: its labels' rules, on rectangles alone, and the page driven as a player would.

use ruin::layout::Rect;
use ruin::{Input, NodeId, Pointer, User};

use crate::samples::loot_demo::labels::{GAP, Labels};
use crate::samples3d_tests::Page;

const SIZE: [f32; 2] = [140.0, 25.0];

/// Rolls from 0 up to 1, the same every time.
fn rolls(mut seed: u32) -> impl FnMut() -> f32 {
    move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / (1 << 24) as f32
    }
}

/// `n` labels of mixed widths over a pile `across` pixels wide.
fn pile(n: u32, across: f32) -> (Labels, Vec<[f32; 2]>) {
    let mut roll = rolls(0x51f1_5eed);
    let mut labels = Labels::default();
    let mut homes = Vec::new();
    for key in 0..n {
        let home = [across * roll(), across * 0.6 * roll()];
        labels.add(key, [70.0 + 150.0 * roll(), 25.0], home);
        homes.push(home);
    }
    labels.settle();
    (labels, homes)
}

fn places(labels: &Labels) -> Vec<(u32, [f32; 2])> {
    labels.iter().map(|l| (l.key, l.at())).collect()
}

#[test]
fn a_pile_of_labels_settles_with_none_over_another() {
    let (mut labels, _) = pile(70, 300.0);
    assert_eq!(labels.overlaps(), 0);
    // Settled is settled: nothing moves again.
    let before = places(&labels);
    assert_eq!(labels.settle(), 0);
    assert_eq!(places(&labels), before);
}

#[test]
fn the_labels_ride_along_as_the_camera_pans() {
    let (mut labels, homes) = pile(60, 300.0);
    let before = places(&labels);
    for step in 1..=200 {
        let by = [step as f32 * 3.7, step as f32 * -1.9];
        for (key, h) in homes.iter().enumerate() {
            labels.set_home(key as u32, [h[0] + by[0], h[1] + by[1]]);
        }
        assert_eq!(labels.settle(), 0, "step {step}");
        for ((_, was), (_, now)) in before.iter().zip(places(&labels)) {
            let off = (now[0] - was[0] - by[0]).hypot(now[1] - was[1] - by[1]);
            assert!(off < 0.05, "step {step}: {off}");
        }
    }
}

#[test]
fn a_new_label_and_one_picked_up_move_no_other() {
    let (mut labels, homes) = pile(40, 260.0);
    let before = places(&labels);
    for (i, key) in (100..120).enumerate() {
        labels.add(key, SIZE, homes[i]);
    }
    assert_eq!(labels.settle(), 0);
    assert_eq!(labels.overlaps(), 0);
    assert_eq!(places(&labels)[..40], before[..]);
    for key in (0..40).step_by(3) {
        labels.remove(key);
    }
    assert_eq!(labels.settle(), 0);
    for (key, at) in places(&labels).iter().filter(|(k, _)| *k < 40) {
        assert_eq!(before[*key as usize].1, *at);
    }
}

#[test]
fn zooming_out_moves_labels_a_little_at_a_time() {
    let (mut labels, homes) = pile(40, 900.0);
    for step in 1..=100 {
        let k = 1.0 - step as f32 * 0.006;
        for (key, h) in homes.iter().enumerate() {
            labels.set_home(key as u32, [h[0] * k, h[1] * k]);
        }
        // The oldest never gives way.
        labels.settle();
        assert_eq!(labels.get(0).unwrap().offset, [0.0; 2]);
        labels.glide(10.0);
        assert_eq!(labels.overlaps(), 0, "step {step}");
    }
}

#[test]
fn labels_go_home_when_theres_room_and_then_stay() {
    let mut labels = Labels::default();
    for key in 0..9 {
        labels.add(key, SIZE, [0.0; 2]);
    }
    labels.settle();
    let far = |l: &Labels| l.iter().map(|l| l.offset[0].hypot(l.offset[1])).sum::<f32>();
    let before = far(&labels);
    // A full stack has nothing to gain.
    assert!(!labels.relax());
    for key in 0..5 {
        labels.remove(key);
    }
    let mut moves = 0;
    while labels.relax() {
        moves += 1;
        assert!(moves < 50, "they never rest");
    }
    assert!(moves > 0 && far(&labels) < before);
    assert_eq!(labels.settle(), 0);
    labels.glide(10.0);
    assert_eq!(labels.overlaps(), 0);
    // One is right over its item again, the rest stacked against it.
    assert!(labels.iter().any(|l| l.offset == [0.0; 2]));
    let rows = SIZE[1] + GAP;
    assert!(labels.iter().all(|l| l.offset[1].abs() <= 2.0 * rows + 0.1));
}

/// The item labels that show.
fn shown(page: &mut Page) -> Vec<(NodeId, Rect)> {
    let vault = page.id("vault");
    let [loot, air] = ["loot", "air"].map(|c| page.doc.class(c).unwrap());
    let doc = &page.doc;
    let has = |n: NodeId, c| doc.has_class_id(n, c).unwrap_or(false);
    doc.tree()
        .children(vault)
        .filter(|&n| has(n, loot) && !has(n, air))
        .map(|n| (n, doc.drawn_rect(n).unwrap()))
        .collect()
}

fn covering(labels: &[(NodeId, Rect)]) -> usize {
    let over = |a: &Rect, b: &Rect| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
    let pairs = |i: usize| labels[i + 1..].iter().filter(|o| over(&labels[i].1, &o.1)).count();
    (0..labels.len()).map(pairs).sum()
}

#[test]
fn the_page_opens_with_labels_clear_of_each_other() {
    let mut page = Page::open("loot.html");
    let labels = shown(&mut page);
    assert_eq!(labels.len(), 24);
    assert_eq!(covering(&labels), 0);
}

#[test]
fn a_click_on_a_label_fetches_the_item_and_the_rest_keep_their_places() {
    let mut page = Page::open("loot.html");
    let (node, r) = shown(&mut page)[10];
    page.click((r.x + r.w / 2.0, r.y + r.h / 2.0));
    let mut moved = 0;
    for _ in 0..600 {
        if !shown(&mut page).iter().any(|(n, _)| *n == node) {
            break;
        }
        page.step(|_| ());
        assert_eq!(covering(&shown(&mut page)), 0);
        moved = moved.max(page.text("n-moved").parse::<usize>().unwrap());
    }
    // The camera went with the hero, and hardly a label had to give way.
    assert!(moved <= 3, "{moved} moves in a second");
    let labels = shown(&mut page);
    assert_eq!(labels.len(), 23);
    assert!(!labels.iter().any(|(n, _)| *n == node));
}

#[test]
fn a_fight_drops_loot_that_finds_room() {
    let mut page = Page::open("loot.html");
    let at = page.middle("fight");
    page.click(at);
    page.steps(240);
    let labels = shown(&mut page);
    assert!(labels.len() >= 33, "{}", labels.len());
    assert_eq!(covering(&labels), 0);
    let at = page.middle("rain");
    page.click(at);
    page.steps(180);
    assert!(shown(&mut page).len() >= 63);
    assert_eq!(covering(&shown(&mut page)), 0);
}

#[test]
fn off_lets_labels_cover_and_steady_clears_them_again() {
    let mut page = Page::open("loot.html");
    let (off, steady) = (page.middle("m-2"), page.middle("m-0"));
    page.click(off);
    page.steps(3);
    assert!(covering(&shown(&mut page)) > 5);
    page.click(steady);
    page.steps(90);
    assert_eq!(covering(&shown(&mut page)), 0);
}

#[test]
fn the_filter_shows_only_the_rarer_items() {
    let mut page = Page::open("loot.html");
    let all = shown(&mut page).len();
    let at = page.middle("f-2");
    page.click(at);
    page.steps(2);
    let rare = shown(&mut page);
    assert!(rare.len() < all / 2, "{} of {all}", rare.len());
    let classes = ["rare", "legend"].map(|c| page.doc.class(c).unwrap());
    for (n, _) in rare {
        assert!(classes.iter().any(|&c| page.doc.has_class_id(n, c).unwrap()));
    }
}

#[test]
fn turning_and_zooming_keep_the_labels_apart() {
    let mut page = Page::open("loot.html");
    let turn = page.middle("turn-r");
    page.click(turn);
    page.step(|doc| {
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(640.0, 600.0)));
        doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: 500.0 });
    });
    // Labels glide aside, so two may touch for a moment on the way; at rest none do.
    page.steps(200);
    assert_eq!(covering(&shown(&mut page)), 0);
}
