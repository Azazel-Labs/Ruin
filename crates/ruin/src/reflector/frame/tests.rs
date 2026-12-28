use crate::document::image::Image;
use crate::document::{Button, Input, Pointer, User, Viewport};

use super::*;
use crate::reflector::Reflector;

// `#over` is under the renderer's least occluder (32 by 32), so it still draws `#under` and the capture finds it.
const PAGE: &str = r#"<style>body { margin: 0 } div { position: absolute; top: 0; left: 0 }
    #under { width: 24px; height: 24px; background: red }
    #over { width: 31px; height: 31px; background: blue }</style><div id="under"></div><div id="over"></div>"#;

fn shown(panel: &Document, what: &str) -> bool {
    let tree = panel.tree();
    tree.descendants(tree.root())
        .any(|n| tree.get(n).and_then(|n| n.text()).is_some_and(|t| t.contains(what)))
}

#[test]
fn the_frame_section_shows_a_capture_its_findings_a_draw_and_a_pixel() {
    let viewport = Viewport {
        width: 240.0,
        height: 240.0,
        auto_height: false,
    };
    let mut page = Document::from_html("page.html", PAGE);
    let capture = FrameCapture::next_frame(&mut page, viewport, 1.0);
    let mut panel = Document::from_html("reflector.html", "<body><div id=panel></div></body>");
    let root = panel.element_by_id("panel").unwrap();
    let mut r = Reflector::mount(&mut panel, root).unwrap();
    r.frame.open.set(true);
    assert!(!r.take_capture_request());
    r.frame.want.set(1);
    assert!(r.take_capture_request());
    assert!(!r.take_capture_request());
    r.show_capture(capture);
    r.update(&mut panel);
    assert!(shown(&panel, "Drop what `div#under` draws under `div#over`"));
    assert!(shown(&panel, "GPU estimate"));
    assert!(r.frame.watch.image.peek().starts_with("ruin-frame:"));
    // A draw picked: described, and outlined on the page.
    r.frame.draw.set(Some(1));
    r.update(&mut panel);
    assert!(shown(&panel, "Draw 1 of"));
    let quad = r.frame.highlight().unwrap();
    assert_eq!(r.highlight(&page), Some(quad));
    // A pixel picked: what shaded it.
    r.pick(&page, 20.0, 20.0);
    r.update(&mut panel);
    assert!(shown(&panel, "Pixel 20, 20"));
    // Its element selected in the outline.
    r.frame.draw.set(Some(r.capture().unwrap().table.draws.len() - 1));
    r.update(&mut panel);
    r.frame.jump.set(1);
    r.update(&mut panel);
    assert_eq!(r.selected(), page.element_by_id("over"));
}

/// Brings the panel to its next frame, at `time`, as a host does.
fn frame_at(r: &mut Reflector, panel: &mut Document, time: f64) {
    panel.set_time(time);
    r.update(panel);
    panel.update(Viewport {
        width: 360.0,
        height: 1800.0,
        auto_height: false,
    });
}

#[test]
fn play_goes_through_every_part_of_the_frame_and_stops_at_its_end() {
    let viewport = Viewport {
        width: 64.0,
        height: 64.0,
        auto_height: false,
    };
    let mut page = Document::from_html("page.html", PAGE);
    let capture = FrameCapture::next_frame(&mut page, viewport, 1.0);
    let costs: Vec<f64> = capture.steps().iter().map(|s| s.cost).collect();
    let steps = costs.len();
    let mut panel = Document::from_html("reflector.html", "<body><div id=panel></div></body>");
    let root = panel.element_by_id("panel").unwrap();
    let mut r = Reflector::mount(&mut panel, root).unwrap();
    assert!(r.show_section("Draw"));
    r.show_capture(capture);
    frame_at(&mut r, &mut panel, 0.0);
    assert_eq!(r.frame.watch.at.peek(), steps - 1, "it opens on the whole frame");
    assert!(shown(&panel, "The whole frame"));
    assert_eq!(r.frame.highlight(), None);
    r.frame.watch.press_play();
    let mut seen = vec![false; steps];
    let mut last = 0;
    let mut playing = 0;
    for i in 1..200 {
        frame_at(&mut r, &mut panel, f64::from(i) * 0.1);
        let at = r.frame.watch.at.peek();
        assert!(at >= last, "it went back from {last} to {at}");
        last = at;
        seen[at] = true;
        if r.frame.watch.is_playing() {
            playing += 1;
            assert!(panel.is_animating(), "nothing draws the panel's next frame");
        }
    }
    // One that costs nothing has no width to stop on.
    assert!(
        seen.iter().zip(&costs).all(|(&s, &c)| s || c == 0.0),
        "{seen:?} {costs:?}"
    );
    assert!((85..=95).contains(&playing), "played for {playing} tenths of a second");
    assert!(shown(&panel, &format!("Step {steps} of {steps}")));
}

#[test]
fn a_track_a_pile_and_one_step_alone_show_what_paints_a_page() {
    let viewport = Viewport {
        width: 64.0,
        height: 64.0,
        auto_height: false,
    };
    let mut page = Document::from_html("page.html", PAGE);
    let capture = FrameCapture::next_frame(&mut page, viewport, 1.0);
    let mut panel = Document::from_html(
        "reflector.html",
        "<body><div id=panel style=\"height: 1800px\"></div></body>",
    );
    let root = panel.element_by_id("panel").unwrap();
    let mut r = Reflector::mount(&mut panel, root).unwrap();
    assert!(r.show_section("Draw"));
    r.show_capture(capture);
    frame_at(&mut r, &mut panel, 0.0);
    let press = |panel: &mut Document, class: &str, x: f32, y: f32| {
        let tree = panel.tree();
        let has = |&n: &NodeId| panel.selector(n).split('.').any(|c| c == class);
        let node = tree.descendants(tree.root()).find(has).unwrap();
        let at = panel.element_rect(node).unwrap();
        assert!(at.w > 0.0 && at.h > 0.0, "{class}: {at:?}");
        let pointer = Pointer::mouse(at.x + at.w * x, at.y + at.h * y);
        let button = Button::Primary;
        panel.input(User::FIRST, Input::PointerMove(pointer));
        panel.input(User::FIRST, Input::PointerDown { pointer, button });
        panel.input(User::FIRST, Input::PointerUp { pointer, button });
    };
    // Even steps, then the track pressed near its start: the page's own color, or the first box.
    r.frame.watch.set_even(true);
    frame_at(&mut r, &mut panel, 0.1);
    press(&mut panel, "rf-track", 0.01, 0.5);
    frame_at(&mut r, &mut panel, 0.2);
    assert_eq!(r.frame.watch.at.peek(), 0);
    assert!(shown(&panel, "Step 1 of"));
    // The picture pressed where both boxes are: the one on top first, then the one it hides.
    press(&mut panel, "rf-picture", 0.2, 0.2);
    frame_at(&mut r, &mut panel, 0.3);
    let tree = panel.tree();
    let texts = |n: NodeId| {
        tree.descendants(n)
            .filter_map(|n| tree.get(n)?.text())
            .collect::<String>()
    };
    let rows: Vec<String> = tree
        .descendants(tree.root())
        .filter(|&n| panel.selector(n).contains("rf-layer"))
        .map(texts)
        .collect();
    assert!(
        rows[0].contains("div#over") && rows[1].contains("div#under"),
        "{rows:?}"
    );
    // The one on top picked: its step.
    press(&mut panel, "rf-layer", 0.5, 0.5);
    frame_at(&mut r, &mut panel, 0.4);
    let c = r.capture().unwrap();
    let step = c.steps().into_iter().nth(r.frame.watch.at.peek()).unwrap();
    assert_eq!(c.page.elements[step.element.unwrap() as usize].label, "div#over");
    assert!(shown(&panel, "background: blue"), "the CSS that paints it");
}

#[test]
fn one_step_alone_leaves_what_it_changed_and_dims_the_rest() {
    let viewport = Viewport {
        width: 64.0,
        height: 64.0,
        auto_height: false,
    };
    let mut page = Document::from_html("page.html", PAGE);
    let mut opened = Opened::new(FrameCapture::next_frame(&mut page, viewport, 2.0));
    let last = opened.steps.len() - 1;
    let (whole, changed) = opened.picture(last, false);
    let (alone, counted) = opened.picture(last, true);
    assert_eq!((alone.width(), alone.height()), (128, 128));
    // `#over`, 31 by 31 px at 2x.
    assert_eq!((changed, counted), (62 * 62, 62 * 62));
    let at = |i: &Image, x: usize, y: usize| <[u8; 4]>::try_from(&i.pixels(0)[(y * 128 + x) * 4..][..4]).unwrap();
    assert_eq!(at(&whole, 20, 20), [0, 0, 255, 255]);
    assert_eq!(at(&alone, 20, 20), [0, 0, 255, 255]);
    assert!(at(&whole, 100, 100)[0] > 200 || at(&whole, 100, 100)[3] == 0);
    assert!(at(&alone, 100, 100)[0] < 60 && at(&alone, 100, 100)[3] == 255);
}
