
use super::*;
use crate::document::{Button, Input, Pointer, User, Viewport};
use crate::reflector::Reflector;
use crate::reflector::frame::View;
use crate::render::capture::FrameCapture;

const PAGE: &str = r#"<style>body { margin: 0; background: #204060 } section { position: absolute; width: 40px; height: 30px }
        #back { left: 4px; top: 4px; background: #c03010 } #back i { position: absolute; left: 5px; top: 5px; width: 10px; height: 10px; background: #fff }
        #front { left: 20px; top: 20px; background: rgba(0, 200, 90, 0.5); border: 2px solid gold; border-radius: 6px }</style>
        <section id="back"><i></i></section><section id="front"></section>"#;

fn capture(html: &str, scale: f32) -> FrameCapture {
    let v = Viewport {
        width: 96.0,
        height: 64.0,
        auto_height: false,
    };
    FrameCapture::next_frame(&mut Document::from_html("page.html", html), v, scale)
}

#[test]
fn the_sheets_laid_flat_are_the_page() {
    for scale in [1.0, 2.0] {
        let mut o = Opened::new(capture(PAGE, scale));
        let w = o.capture.size.0;
        let mut flat = vec![0; (w * o.capture.size.1 * 4) as usize];
        let groups = groups(&o, 0..o.steps.len());
        assert!(groups.len() > 2, "{groups:?}");
        let mut before = flat.clone();
        for g in &groups {
            let after = o.pixels_after(g.steps.end - 1).to_vec();
            if let Some(c) = cut(&before, &after, w, 1) {
                for (i, p) in c.pixels.as_chunks::<4>().0.iter().enumerate().filter(|(_, p)| p[3] > 0) {
                    let (x, y) = (c.rect[0] + i as u32 % c.size.0, c.rect[1] + i as u32 / c.size.0);
                    flat[((y * w + x) * 4) as usize..][..4].copy_from_slice(p);
                }
            }
            before = after;
        }
        assert!(flat == o.pixels_after(o.steps.len() - 1), "at {scale}");
    }
}

#[test]
fn a_sheet_seen_small_averages_its_pixels() {
    let before = [0; 6 * 4 * 4];
    let mut after = before;
    // Two of the four pixels of the square at (2, 2): one red, one blue.
    after[(2 * 6 + 2) * 4..][..4].copy_from_slice(&[200, 0, 0, 255]);
    after[(3 * 6 + 3) * 4..][..4].copy_from_slice(&[0, 0, 100, 255]);
    let c = cut(&before, &after, 6, 2).unwrap();
    assert_eq!((c.rect, c.size), ([2, 2, 4, 4], (1, 1)));
    assert_eq!(c.pixels, [100, 0, 50, 127]);
    assert!(cut(&before, &before, 6, 2).is_none());
}

#[test]
fn a_page_of_many_parts_has_few_sheets_and_misses_no_step() {
    let many: String = (0..40)
        .map(|i| {
            format!(
                "<section style='position: absolute; left: {i}px; width: 9px; height: 9px; background: red'></section>"
            )
        })
        .collect();
    let o = Opened::new(capture(&many, 1.0));
    let all = groups(&o, 0..o.steps.len());
    assert_eq!(all.len(), SHEETS);
    assert_eq!((all[0].steps.start, all[SHEETS - 1].steps.end), (0, o.steps.len()));
    assert!(all.windows(2).all(|w| w[0].steps.end == w[1].steps.start));
    assert!((all.iter().map(|g| g.cost).sum::<f64>() - o.cost).abs() < 1e-6 * o.cost);
}

#[test]
fn a_sheet_is_chosen_opened_and_its_step_watched() {
    let mut panel = Document::from_html(
        "reflector.html",
        "<body><div id=panel style='height: 1800px'></div></body>",
    );
    let root = panel.element_by_id("panel").unwrap();
    let mut r = Reflector::mount(&mut panel, root).unwrap();
    assert!(r.show_section("Draw"));
    r.show_capture(capture(PAGE, 1.0));
    r.frame.view.set(View::Apart);
    let mut time = 0.0;
    let mut turn = |r: &mut Reflector, panel: &mut Document| {
        for _ in 0..2 {
            time += 1.0;
            panel.set_time(time);
            r.update(panel);
            panel.update(Viewport {
                width: 400.0,
                height: 1800.0,
                auto_height: false,
            });
        }
    };
    let of = |panel: &Document, class: &str| -> Vec<NodeId> {
        let has = |&n: &NodeId| {
            let classes = panel.attr(n, "class").unwrap_or_default();
            classes.split(' ').any(|c| c == class)
        };
        let all = panel.tree().descendants(panel.tree().root());
        all.filter(has).collect()
    };
    let press = |panel: &mut Document, node: NodeId, to: [f32; 2]| {
        let at = panel.element_rect(node).unwrap();
        let from = Pointer::mouse(at.x + at.w / 2.0, at.y + at.h / 2.0);
        let end = Pointer::mouse(from.x + to[0], from.y + to[1]);
        let button = Button::Primary;
        panel.input(User::FIRST, Input::PointerMove(from));
        panel.input(User::FIRST, Input::PointerDown { pointer: from, button });
        panel.input(User::FIRST, Input::PointerMove(end));
        panel.input(User::FIRST, Input::PointerUp { pointer: end, button });
    };
    turn(&mut r, &mut panel);
    let sheets = of(&panel, "rf-sheet").len();
    let rows = of(&panel, "rf-layer");
    assert!(sheets > 2);
    // The front sheet is the list's first: `#front`, 44 by 34 with its border.
    press(&mut panel, rows[rows.len() - sheets], [0.0; 2]);
    turn(&mut r, &mut panel);
    assert_eq!(r.frame.apart.chosen.peek(), Some(sheets - 1));
    assert_eq!(of(&panel, "dim").len(), sheets - 1);
    let on = r.frame.highlight().unwrap();
    assert_eq!((on.x, on.y, on.w, on.h), (20.0, 20.0, 44.0, 34.0));
    // A drag turns the stack, and the keyboard does.
    let scene = of(&panel, "rf-scene")[0];
    press(&mut panel, scene, [20.0, -10.0]);
    turn(&mut r, &mut panel);
    let (x, z) = r.frame.apart.turn.peek();
    assert!(
        (x - TURN.0 - 3.0).abs() < 0.01 && (z - TURN.1 + 6.0).abs() < 0.01,
        "{x} {z}"
    );
    // Into it, back out, and in again to watch one of its steps.
    for back in [true, false] {
        let into = of(&panel, "rf-into")[0];
        press(&mut panel, into, [0.0; 2]);
        turn(&mut r, &mut panel);
        assert_eq!(r.frame.apart.opened.len(), 1);
        assert_eq!(r.frame.apart.groups.len(), 2, "its background and its border");
        if back {
            r.frame.apart.ask.set(Some(Ask::Back));
            turn(&mut r, &mut panel);
            assert_eq!(of(&panel, "rf-sheet").len(), sheets);
        }
    }
    let into = of(&panel, "rf-into")[0];
    press(&mut panel, into, [0.0; 2]);
    turn(&mut r, &mut panel);
    assert!(r.frame.view.peek() == View::Watch);
    assert_eq!(r.frame.watch.at.peek() + 1, r.capture().unwrap().steps().len());
}
