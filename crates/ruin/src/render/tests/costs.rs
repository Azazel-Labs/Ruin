//! What each element costs a frame ([`RenderCore::costs`], [`FrameCosts::by_element`]).

use super::*;
use crate::document::{Input, Pointer, User};

const PAGE: &str = r#"<body style="margin: 0">
    <div id="glow" style="width: 60px; height: 60px; box-shadow: 0 0 40px red"></div>
    <div id="faded" style="width: 50px; height: 50px; background: blue; opacity: 0.5; filter: blur(2px)"></div>
    <div id="box" style="width: 40px; height: 40px; overflow: hidden"><p id="text">Some text</p></div>
</body>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 256.0,
        height: 256.0,
        auto_height: false,
    }
}

fn page() -> (Document, DisplayList) {
    let mut doc = Document::from_html("costs.html", PAGE);
    doc.update(viewport());
    let list = doc.current().unwrap().display_list.clone();
    (doc, list)
}

#[test]
fn a_frames_costs_are_its_elements_and_add_up() {
    let (mut doc, list) = page();
    let mut core = RenderCore::new(4096);
    core.prepare(&list, doc.engine_mut());
    let costs = core.costs(&list);
    let fresh = FrameCosts::of_list(&list, doc.engine_mut());
    assert_eq!(
        (costs.total.instances, costs.total.fragments),
        (fresh.total.instances, fresh.total.fragments)
    );
    let owners = doc.command_owners();
    assert_eq!(owners.len(), list.cmds.len());
    // The element of one command is the one all of them list.
    for (i, &owner) in owners.iter().enumerate() {
        assert_eq!(doc.command_owner(i), owner, "command {i}: {:?}", list.cmds[i]);
    }
    let elements = costs.by_element(&owners);
    let total = |f: fn(&ElementCost) -> f64| elements.iter().map(f).sum::<f64>();
    assert!((total(|e| e.cost) - costs.total.cost).abs() < 1e-6 * costs.total.cost.max(1.0));
    assert_eq!(total(|e| f64::from(e.instances)), f64::from(costs.total.instances));
    assert!(elements.windows(2).all(|w| w[0].cost >= w[1].cost), "costliest first");
    let shares: f64 = elements.iter().map(|e| costs.share(e).cost).sum();
    assert!((shares - 1.0).abs() < 1e-9, "{shares}");
    let of = |id: &str| {
        let node = doc.element_by_id(id);
        *elements
            .iter()
            .find(|e| e.node == node)
            .unwrap_or_else(|| panic!("#{id} costs nothing"))
    };
    let glow = of("glow");
    assert_eq!((glow.kind_name(), glow.css()), ("shadow", &["box-shadow"][..]));
    assert!(glow.fragments > 60 * 60, "{glow:?}");
    // A filtered, faded element holds a layer texture, and is what holds them all.
    let faded = of("faded");
    assert!(faded.layers >= 1 && faded.layer_pixels > 0, "{faded:?}");
    assert_eq!(costs.share(&faded).layer_pixels, 1.0);
    assert_eq!(of("text").kind_name(), "glyph");
}

#[test]
fn a_layer_kept_from_the_frame_before_is_counted_as_kept() {
    let (mut doc, list) = page();
    let mut core = RenderCore::new(4096);
    core.prepare(&list, doc.engine_mut());
    // As a backend draws two frames: the second keeps the layers nothing changed in.
    core.clear_writes();
    core.passes_changed();
    core.set_time(list.time + 1.0 / 60.0);
    core.clear_writes();
    core.passes_changed();
    let costs = core.costs(&list);
    let faded = doc.element_by_id("faded");
    let elements = costs.by_element(&doc.command_owners());
    let kept: u64 = elements.iter().filter(|e| e.node == faded).map(|e| e.kept).sum();
    assert!(kept > 0, "{elements:?}");
    assert_eq!(costs.total.kept, elements.iter().map(|e| e.kept).sum::<u64>());
}

#[test]
fn a_counter_kept_from_frame_to_frame_and_page_to_page_counts_what_a_fresh_core_does() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut pages: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    assert!(pages.len() > 50, "{} examples", pages.len());
    let mut counter = CostCounter::default();
    for path in pages {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let mut doc = Document::open(&path).unwrap();
        assert_eq!(counter.count(&mut doc, 1.0), None, "{name}: no frame yet");
        // The clock moves, then the pointer comes over the page, then the display's scale changes.
        for (i, scale) in [1.0, 1.0, 1.0, 1.5].into_iter().enumerate() {
            doc.set_time(i as f64 * 0.3);
            if i == 2 {
                doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(320.0, 200.0)));
            }
            doc.update(Viewport {
                width: 1000.0,
                height: 750.0,
                auto_height: false,
            });
            let list = doc.current().unwrap().display_list.scaled(scale);
            let fresh = FrameCosts::of_list(&list, doc.engine_mut());
            let kept = counter.count(&mut doc, scale).unwrap();
            assert!(
                kept == fresh,
                "{name}, frame {i}: {:?} isn't {:?}",
                kept.total,
                fresh.total
            );
            let core = counter.core.as_ref().unwrap();
            assert_eq!(
                core.atlas_writes().count() + core.image_writes().count(),
                0,
                "{name}: uploads pile up"
            );
        }
    }
}
