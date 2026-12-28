use super::*;
use crate::document::{RenderNote, Viewport};
use crate::reflector::Reflector;
use crate::render::{FrameCosts, RenderFallback};

const PAGE: &str = r#"<style>body { margin: 0 } #glow { position: absolute; top: 0; width: 40px; height: 40px;
    box-shadow: 0 0 20px red; background: teal }</style><div id="glow"></div><p>Text</p>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 200.0,
        height: 120.0,
        auto_height: false,
    }
}

fn shown(panel: &Document, what: &str) -> bool {
    let tree = panel.tree();
    tree.descendants(tree.root())
        .any(|n| tree.get(n).and_then(|n| n.text()).is_some_and(|t| t.contains(what)))
}

fn mount() -> (Document, Reflector) {
    let mut panel = Document::from_html("reflector.html", "<body><div id=panel></div></body>");
    let root = panel.element_by_id("panel").unwrap();
    let r = Reflector::mount(&mut panel, root).unwrap();
    (panel, r)
}

/// One frame of the page with the glow at `x`, as a host runs it: the update, the renderer's note (built again,
/// when `rebuilt`), then the costs when the panel wants them, then the panel's update.
fn frame(page: &mut Document, panel: &mut Document, r: &mut Reflector, x: u32, rebuilt: bool) -> bool {
    let glow = page.element_by_id("glow").unwrap();
    page.set_attr(glow, "style", Some(&format!("left: {x}px")));
    page.update(viewport());
    if rebuilt {
        page.note_render(RenderNote {
            path: "rebuilt",
            fallback: Some(RenderFallback::PassChanged.name()),
            element: Some(glow),
            ..RenderNote::default()
        });
    }
    let wanted = r.costs_wanted(page);
    if wanted {
        let list = page.current().unwrap().display_list.clone();
        let costs = FrameCosts::of_list(&list, page.engine_mut());
        r.show_costs(page, &costs, false);
    }
    r.update(panel);
    wanted
}

fn press(panel: &mut Document, r: &mut Reflector, ask: Ask) {
    r.cost.record.ask.set(Some(ask));
    r.update(panel);
}

fn pinned(r: &Reflector) -> Option<u64> {
    r.recorded_frame().map(|f| f.frame)
}

#[test]
fn recording_keeps_each_frame_then_steps_through_them_showing_each_as_it_was() {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let (mut panel, mut r) = mount();
    // Off, with the section hidden, nothing is counted.
    assert!(!(0..3).any(|i| frame(&mut page, &mut panel, &mut r, i * 10, false)));
    r.set_recorded_frames(5);
    press(&mut panel, &mut r, Ask::Record);
    assert!(r.recorder().is_recording());
    assert!(shown(&panel, "Stop"));
    for i in 0..7 {
        assert!(
            frame(&mut page, &mut panel, &mut r, i * 20, i == 4),
            "frame {i} counted"
        );
        // Once a frame: asked again with no update, it wants nothing.
        assert!(!r.costs_wanted(&page));
    }
    press(&mut panel, &mut r, Ask::Record);
    assert!(!r.recorder().is_recording());
    let frames: Vec<u64> = r.recorder().frames().iter().map(|f| f.frame).collect();
    assert_eq!(frames, [6, 7, 8, 9, 10], "the last five");
    assert!(shown(&panel, "5 frames recorded, 1 built again"));
    assert_eq!(r.cost.record.bars.peek().len(), 5);
    assert_eq!(r.cost.record.bars.peek().iter().filter(|b| b.rebuilt).count(), 1);
    // Stepping from the live frame: back is the newest, then one at a time.
    press(&mut panel, &mut r, Ask::Step(-1));
    assert_eq!(pinned(&r), Some(10));
    assert!(shown(&panel, "Recorded: Frame 10"));
    press(&mut panel, &mut r, Ask::Step(-1));
    assert_eq!(pinned(&r), Some(9));
    press(&mut panel, &mut r, Ask::Step(1));
    assert_eq!(pinned(&r), Some(10));
    // To the hitch: the frame built again, with why, in the section.
    press(&mut panel, &mut r, Ask::Rebuilt(false));
    assert_eq!(pinned(&r), Some(8));
    assert!(shown(&panel, "It was built again · rebuilt: pass-changed · div#glow"));
    assert!(shown(&panel, "Showing 3 of 5: frame 8"));
    // The live frames' rebuilds give way to it.
    assert!(shown(&panel, "Showing recorded frame 8"));
    assert!(r.cost.rebuilds.peek().is_empty());
    // The live frame's costs don't replace the frame shown, even with the section open and Live due.
    r.cost.open.set(true);
    for i in 0..30 {
        frame(&mut page, &mut panel, &mut r, 150 + i, false);
    }
    assert_eq!(pinned(&r), Some(8));
    assert_eq!(r.cost_report().map(|f| f.frame), Some(8));
    // A bar of the strip picks its frame; Live frame goes back to the live one.
    r.cost.record.pinned.set(Some(6));
    r.update(&mut panel);
    assert_eq!(pinned(&r), Some(6));
    press(&mut panel, &mut r, Ask::Live);
    assert_eq!(pinned(&r), None);
}

#[test]
fn picking_on_a_recorded_frame_finds_what_it_drew_there_and_outlines_it_where_it_was() {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let (mut panel, mut r) = mount();
    r.record_frames(true);
    for i in 0..4 {
        frame(&mut page, &mut panel, &mut r, i * 50, false);
    }
    r.record_frames(false);
    let glow = page.element_by_id("glow").unwrap();
    // Live, the glow is at 150 px: nothing of it at 60.
    r.start_picking();
    assert_ne!(r.pick(&page, 60.0, 20.0), Some(glow));
    // The second frame recorded had it at 50.
    r.show_recorded(Some(1));
    r.update(&mut panel);
    r.start_picking();
    assert_eq!(r.pick(&page, 60.0, 20.0), Some(glow));
    let picked = r.cost.picked.peek().expect("its row is marked");
    let report = r.recorded_frame().unwrap();
    assert_eq!(report.elements[picked].cost.node, Some(glow));
    let outline = r.highlight(&page).unwrap();
    assert_eq!(
        (outline.x, outline.y, outline.w),
        (50.0, 0.0, 40.0),
        "where it was, not where it is"
    );
    // Opened from a file, its elements are another page's: picked by value, nothing of the page selected.
    let saved = r.recorder().recording().save();
    let opened = Recording::load(&saved).unwrap();
    r.select(None);
    r.show_recording(opened);
    r.update(&mut panel);
    assert_eq!(pinned(&r), Some(1), "no frame was built again: the first");
    assert!(shown(&panel, "(from a file)"));
    r.start_picking();
    assert_eq!(r.pick(&page, 20.0, 20.0), None);
    assert!(r.cost.picked.peek().is_some());
    assert_eq!(r.highlight(&page).map(|o| o.x), Some(0.0));
}

#[test]
fn the_strips_bars_are_drawn_as_tall_as_their_frames_took() {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let (mut panel, mut r) = mount();
    r.show_section("Cost");
    r.update(&mut panel);
    press(&mut panel, &mut r, Ask::Record);
    for i in 0..4 {
        frame(&mut page, &mut panel, &mut r, i * 20, i == 2);
    }
    press(&mut panel, &mut r, Ask::Record);
    panel.update(Viewport {
        width: 440.0,
        height: 2000.0,
        auto_height: false,
    });
    let tree = panel.tree();
    let drawn: Vec<(f32, bool)> = tree
        .descendants(tree.root())
        .filter(|&n| panel.attr(n, "class").is_some_and(|c| c.starts_with("rf-strip-bar")))
        .map(|n| {
            let rebuilt = panel.attr(n, "class").is_some_and(|c| c.contains("rebuilt"));
            (panel.element_rect(n).map_or(0.0, |b| b.h), rebuilt)
        })
        .collect();
    let bars: Vec<(f32, bool)> = r
        .cost
        .record
        .bars
        .peek()
        .iter()
        .map(|b| (b.height as f32, b.rebuilt))
        .collect();
    assert_eq!(drawn, bars);
    assert!(bars.iter().all(|&(h, _)| h >= BAR_MIN as f32), "{bars:?}");
}
