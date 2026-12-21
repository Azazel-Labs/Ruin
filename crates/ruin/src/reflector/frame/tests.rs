use crate::document::Viewport;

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
    assert!(r.frame.image.peek().starts_with("ruin-frame:"));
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
