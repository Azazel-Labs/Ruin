//! The samples as a phone shows them: a window a few hundred pixels wide at three device pixels to each.

use ruin::render::RenderCore;
use ruin::{Rect, Viewport};

use crate::samples::map_demo::painted_land;
use crate::samples::{self, SAMPLES};
use crate::samples3d_tests::Page;

/// The playground's pane on phones, below its header: an iPhone Pro Max's, an iPhone's and a small one's, then the
/// first two on their sides.
const PHONES: [(f32, f32); 5] = [
    (430.0, 676.0),
    (393.0, 617.0),
    (320.0, 480.0),
    (932.0, 340.0),
    (734.0, 300.0),
];

fn window((width, height): (f32, f32)) -> Viewport {
    Viewport {
        width,
        height,
        auto_height: false,
    }
}

/// Every sample's masks fit the renderer's atlases at a phone's pixel ratio, so none of its text or images is left out:
/// on 0.215.0 the world map's shapes took all the room, and most of its text and icons were missing.
#[test]
fn every_sample_draws_whole_on_a_phone() {
    let mut short = Vec::new();
    for (name, html) in SAMPLES {
        let mut doc = samples::document(name, html);
        let mut app = samples::app(name, &mut doc);
        for i in 0..4 {
            let time = 1.0 + f64::from(i) / 60.0;
            doc.set_time(time);
            if let Some(app) = &mut app {
                app.frame(&mut doc, time);
            }
            let damage = doc.update(window(PHONES[0]));
            doc.give_back_damage(damage);
        }
        let list = doc.current().unwrap().display_list.scaled(3.0);
        let mut core = RenderCore::new(8192);
        core.prepare(&list, doc.engine_mut());
        if core.left_out() {
            short.push(format!(
                "{name}: {:?}, images {:?}",
                core.atlas_stats(),
                core.image_atlas_stats()
            ));
        }
    }
    assert!(short.is_empty(), "left something out:\n{}", short.join("\n"));
}

fn rect(page: &Page, id: &str) -> Option<Rect> {
    page.doc.element_rect(page.id(id))
}

/// Where the world map draws zone `zone`, or all of them.
fn land(page: &Page, zone: Option<usize>) -> [f32; 4] {
    let map = page.doc.drawn_rect(page.id("map")).unwrap();
    let z = map.w / 1100.0;
    let [x0, y0, x1, y1] = painted_land(zone);
    [map.x + x0 * z, map.y + y0 * z, map.x + x1 * z, map.y + y1 * z]
}

fn apart(a: [f32; 4], b: Rect) -> bool {
    a[2] <= b.x || b.x + b.w <= a[0] || a[3] <= b.y || b.y + b.h <= a[1]
}

/// The world map opens filling the room a phone has for it, beside or above the quest log, with nothing over it or past
/// the window's sides, and so does a zone.
#[test]
fn the_world_map_fits_a_phone() {
    for size @ (w, h) in PHONES {
        let mut page = Page::open_in("map.html", window(size));
        page.steps(3);
        for zoned in [false, true] {
            if zoned {
                page.click(page.middle("pin-4"));
                page.steps(90);
                assert_eq!(page.text("title"), "EMBER WASTES", "{size:?}");
            }
            let b = land(&page, zoned.then_some(4));
            assert!(
                b[0] >= 0.0 && b[1] >= 0.0 && b[2] <= w && b[3] <= h,
                "{size:?} {zoned}: {b:?}"
            );
            let head = rect(&page, "head").unwrap();
            for (what, r) in [("header", Some(head)), ("log", rect(&page, "quest-log"))] {
                let Some(r) = r else { continue };
                assert!(
                    apart(b, r),
                    "{size:?} {zoned}: the {what} at {r:?} is over the map at {b:?}"
                );
                assert!(
                    r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= w && r.y + r.h <= h,
                    "{size:?} {zoned}: the {what} is cut off: {r:?}"
                );
            }
            // Upright, the continent is as wide as the window but for its margins.
            if w < h && !zoned {
                assert!(b[2] - b[0] > w * 0.9, "{size:?}: {b:?}");
            }
        }
        // Nothing on it reaches past the window for the playground, which grows a page to its content, to scroll to.
        let tall = Viewport {
            auto_height: true,
            ..page.view
        };
        assert_eq!(page.doc.frame(tall).layout.size.1, h, "{size:?}");
        // Only the open zone's quest shows, and the breadcrumb leads back out.
        assert!(rect(&page, "q-3").is_some() && rect(&page, "q-0").is_none(), "{size:?}");
        page.click(page.middle("back"));
        page.steps(90);
        assert_eq!(page.text("title"), "ALDERMERE", "{size:?}");
        assert!(rect(&page, "q-0").is_some(), "{size:?}");
    }
}

/// Turned on its side, the map fits the window at once, rather than easing there.
#[test]
fn the_world_map_fits_a_phone_turned_on_its_side_at_once() {
    let mut page = Page::open_in("map.html", window(PHONES[0]));
    page.steps(3);
    page.view = window(PHONES[3]);
    page.steps(3);
    let turned = land(&page, None);
    page.steps(90);
    assert_eq!(turned, land(&page, None));
}

/// Where the elements with class `class`, or the id after a `#`, are drawn, those the page shows.
fn drawn(page: &mut Page, class: &str) -> Vec<Rect> {
    if let Some(id) = class.strip_prefix('#') {
        return page.doc.drawn_rect(page.id(id)).into_iter().collect();
    }
    let class = page.doc.class(class).unwrap();
    let tree = page.doc.tree();
    let all: Vec<_> = tree
        .descendants(tree.root())
        .filter(|&n| tree.element(n).is_some() && page.doc.has_class_id(n, class).unwrap_or(false))
        .collect();
    all.into_iter()
        .filter(|&n| page.doc.element_rect(n).is_some_and(|r| r.w > 0.0 && r.h > 0.0))
        .filter_map(|n| page.doc.drawn_rect(n))
        .collect()
}

/// The panels of a sample, by class or `#id`: none of them reaches past the window's sides, `h` pixels down either if it's
/// given, or over another.
#[track_caller]
fn panels_fit(page: &mut Page, name: &str, h: Option<f32>, classes: &[&str]) {
    let w = page.view.width;
    let mut all: Vec<(&str, Rect)> = Vec::new();
    for &class in classes {
        for r in drawn(page, class) {
            // Half a pixel's grace: some are scaled.
            assert!(
                r.x >= -0.5 && r.y >= -0.5 && r.x + r.w <= w + 0.5 && h.is_none_or(|h| r.y + r.h <= h + 0.5),
                "{name}, {w} wide: {class} is cut off: {r:?}"
            );
            let b = [r.x + 0.5, r.y + 0.5, r.x + r.w - 0.5, r.y + r.h - 0.5];
            if let Some((other, o)) = all.iter().find(|(_, o)| !apart(b, *o)) {
                panic!("{name}, {w} wide: {class} at {r:?} is over {other} at {o:?}");
            }
            all.push((class, r));
        }
    }
    assert!(!all.is_empty(), "{name} has none of {classes:?}");
}

/// The server list shows two-line rows on an upright phone and one-line rows on its side, one after another both ways
/// as it's turned, and the picked server's bar and its Join button.
#[test]
fn the_server_list_fits_a_phone() {
    for (w, h) in PHONES {
        let mut page = Page::open_in("servers.rs", window((w, h)));
        for size @ (w, h) in [(w, h), (h, w), (w, h)] {
            page.view = window(size);
            page.steps(4);
            panels_fit(&mut page, "servers.rs", Some(h), &["tools", "table", "details"]);
            let mut rows = drawn(&mut page, "row");
            rows.sort_by(|a, b| a.y.total_cmp(&b.y));
            for pair in rows.windows(2) {
                assert_eq!(pair[0].y + pair[0].h, pair[1].y, "{size:?}");
            }
            assert_eq!(rows[0].h, if w <= 600.0 { 54.0 } else { 38.0 }, "{size:?}");
            assert_eq!(rect(&page, "join").is_some(), w <= 600.0 || w > 820.0, "{size:?}");
        }
    }
}

/// The HUD's parts keep apart on a phone, whichever way it's held.
#[test]
fn the_hud_fits_a_phone() {
    for size @ (_, h) in PHONES {
        let mut page = Page::open_in("hud.rs", window(size));
        page.steps(3);
        let parts = ["player", "radar", "#boss", "member", "slots", "perf", "menu-button"];
        panels_fit(&mut page, "hud.rs", Some(h), &parts);
        // Once there have been kills, and an objective done.
        for _ in 0..12 {
            page.steps(60);
            let banner = ["player", "radar", "#boss", "member", "toast", "feed", "slots", "perf"];
            panels_fit(&mut page, "hud.rs", Some(h), &banner);
        }
        page.click(page.middle("open-menu"));
        page.steps(60);
        panels_fit(&mut page, "hud.rs", Some(h), &["sheet"]);
        panels_fit(&mut page, "hud.rs", None, &["nav", "tab"]);
    }
}

/// The island map keeps its buttons, its legend and the picked place's card on a phone, apart from each other, and so
/// does the drive.
#[test]
fn the_island_map_fits_a_phone() {
    for size @ (_, h) in PHONES {
        let mut page = Page::open_in("city.html", window(size));
        page.steps(3);
        panels_fit(
            &mut page,
            "city.html",
            Some(h),
            &["#sorts", "#zoom-in", "#zoom-out", "#me", "#flat"],
        );
        page.click(page.middle("me"));
        page.steps(90);
        page.click(page.middle("sort-0"));
        page.steps(2);
        page.click(page.middle("listed-1"));
        page.click(page.middle("sort-0"));
        page.steps(60);
        assert!(page.on("card"), "{size:?}");
        panels_fit(
            &mut page,
            "city.html",
            Some(h),
            &["#card", "#zoom-in", "#zoom-out", "#me", "#flat"],
        );
        page.click(page.middle("go"));
        page.steps(120);
        panels_fit(
            &mut page,
            "city.html",
            Some(h),
            &["#next", "#mini", "#steer-left", "#stop", "#steer-right"],
        );
    }
}

/// The voxel island's tools are all in reach on a phone, clear of what it says is under the finger.
#[test]
fn the_voxel_island_fits_a_phone() {
    for size @ (_, h) in PHONES {
        let mut page = Page::open_in("voxels.html", window(size));
        page.steps(1);
        panels_fit(&mut page, "voxels.html", Some(h), &["#bar", "#under"]);
        panels_fit(&mut page, "voxels.html", Some(h), &["tool", "stuff", "#size", "#new"]);
    }
}

/// The windows of the widget demos line up on a phone, none past its sides or over another, and the page is as tall as
/// they need, for the playground to scroll.
#[test]
fn demo_windows_line_up_on_a_phone() {
    for size in PHONES {
        for name in ["im.rs", "widgets.rs", "both.rs"] {
            let mut page = Page::open_in(name, window(size));
            page.steps(3);
            let tall = Viewport {
                auto_height: true,
                ..page.view
            };
            let height = page.doc.frame(tall).layout.size.1;
            panels_fit(&mut page, name, Some(height), &["ru-window"]);
        }
    }
}

/// The editor docks its panels in two places on a phone, and again when it's turned; the gallery's panels go in as
/// many columns as fit.
#[test]
fn the_editors_fit_a_phone() {
    for size @ (_, h) in PHONES {
        let mut page = Page::open_in("editor.rs", window(size));
        page.steps(3);
        panels_fit(
            &mut page,
            "editor.rs",
            Some(h),
            &["ru-dockpanel", "ru-toolbar", "ru-statusbar"],
        );
        // The scene's things are all in sight, though some may be over others.
        let view = drawn(&mut page, "viewport")[0];
        for r in drawn(&mut page, "entity") {
            assert!(
                r.x >= view.x && r.y >= view.y && r.x + r.w <= view.x + view.w && r.y + r.h <= view.y + view.h,
                "{size:?}: a thing at {r:?} is out of the scene at {view:?}"
            );
        }
        let mut page = Page::open_in("gallery.rs", window(size));
        page.steps(3);
        panels_fit(&mut page, "gallery.rs", None, &["ru-panel"]);
        panels_fit(&mut page, "gallery.rs", None, &["ru-tool", "ru-combo"]);
    }
}
