//! What changed is worked out again once less changes on a page most of which changed frame after frame.

use super::*;
use crate::render::reuse::PROBE;

/// How many boxes the page has, 16 in a row, and how many in its corner.
const BOXES: usize = 128;
const CORNER: usize = 24;

/// Changes the color of `boxes`, and looks at what changed: how many looks in a row found most of the page to have, and
/// whether the damage is less than all of it.
fn step(doc: &mut Document, core: &mut RenderCore, boxes: Range<usize>, frame: usize) -> (u32, bool) {
    for k in boxes {
        let id = doc.element_by_id(&format!("b{k}")).unwrap();
        doc.set_attr(id, "class", Some(["", "on"][frame % 2]));
    }
    let damage = doc.update(Viewport {
        width: 640.0,
        height: 480.0,
        auto_height: false,
    });
    let Damage::Paint(ranges) = damage else {
        panic!("{damage:?}")
    };
    let list = doc.current().unwrap().display_list.clone();
    assert!(core.patch(&list, &ranges, doc.engine_mut()));
    core.passes_changed();
    (core.root_mostly_changed(), core.root_damage().is_some())
}

#[test]
fn small_changes_are_worked_out_again_after_many() {
    // The first boxes are close together over a backdrop that's worth not drawing again; the rest are larger, all over it.
    let mut html = String::from(
        "<style>body { margin: 0 } i { position: absolute; background: #36c } .on { background: #c63 }
        p { position: absolute; inset: 0; margin: 0; background: linear-gradient(#0008, #fff8) }</style><p></p><p></p><p></p>",
    );
    for k in 0..BOXES {
        let (x, y, size) = match k < CORNER {
            true => (k % 6 * 10, k / 6 * 10, 8),
            false => (k % 16 * 40, k / 16 * 60, 36),
        };
        html.push_str(&format!(
            "<i id=b{k} style='left:{x}px;top:{y}px;width:{size}px;height:{size}px'></i>"
        ));
    }
    let mut doc = Document::from_html("busy.html", &html);
    doc.update(Viewport {
        width: 640.0,
        height: 480.0,
        auto_height: false,
    });
    let mut core = RenderCore::new(4096);
    core.set_root_damage(true);
    let list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    core.passes_changed();
    assert_eq!(step(&mut doc, &mut core, 0..1, 1), (0, true), "one box");
    let mut frame = 3;
    let mut all = |doc: &mut Document, core: &mut RenderCore| {
        for big in 1..=40 {
            assert_eq!(step(doc, core, 0..BOXES, frame), (big, false));
            frame += 1;
        }
    };
    // One box: known to be small at once, and where it was from the next.
    all(&mut doc, &mut core);
    assert_eq!(step(&mut doc, &mut core, 0..1, 1), (0, false));
    assert_eq!(step(&mut doc, &mut core, 0..1, 0), (0, true));
    // More than are looked at each: found out within a few frames.
    all(&mut doc, &mut core);
    let calm = (1..)
        .position(|f| step(&mut doc, &mut core, 0..CORNER, f).0 == 0)
        .unwrap();
    assert!((1..PROBE as usize).contains(&calm), "after {calm} frames");
    for f in 2..10 {
        assert_eq!(step(&mut doc, &mut core, 0..CORNER, calm + f), (0, true));
    }
}
