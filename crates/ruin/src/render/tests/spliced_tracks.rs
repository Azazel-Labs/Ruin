//! Animations' records made anew by a patch that also splices in what outgrew its room.

use super::*;

/// The first change after a while in which only the clock moved: the box grows, so where it turns around changes and
/// the animations' records are made anew, counting from now; and its text, big enough to be drawn from distance fields,
/// outgrows its room, so it's drawn after the rest, which moves those records and writes the time again. That was the
/// time last set, counted from the records before: for a frame, everything was drawn at twice its time, and what was
/// still to come in the page was there already.
#[test]
fn what_waits_for_its_time_waits_through_a_change() {
    let viewport = Viewport {
        width: 400.0,
        height: 200.0,
        auto_height: false,
    };
    let mut doc = Document::from_html(
        "waits.html",
        r#"<html><head><style>
        body { margin: 0; font-size: 60px; line-height: 1 }
        #turns { width: 60px; height: 60px; background: #36c; animation: turn 20s linear }
        #later { position: absolute; left: 0; top: 60px; width: 90px; height: 40px; background: #c33;
            animation: appear 1s linear 9s both }
        @keyframes turn { to { transform: rotate(90deg) } }
        @keyframes appear { from { opacity: 0 } }
    </style></head><body><div id="turns"><b id="t">1</b></div><div id="later"></div></body></html>"#,
    );
    let turns = doc.element_by_id("turns").unwrap();
    let text = doc.tree().children(doc.element_by_id("t").unwrap()).next().unwrap();
    doc.update(viewport);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    doc.set_time(6.0);
    assert_eq!(doc.update(viewport), Damage::None);
    core.set_time(6.0);
    replay.apply(&mut core, "clock");
    let colds = core.cpu_colds.len();

    doc.set_time(6.1);
    _ = doc.set_attr(turns, "style", Some("width: 380px"));
    _ = doc.set_text(text, "1234567890");
    let damage = doc.update(viewport);
    let now = &doc.current().unwrap().display_list;
    assert!(list.tracks != now.tracks, "it turns around another point");
    match damage {
        Damage::Paint(ranges) => {
            list.patch_scaled(now, &ranges, 1.0);
            core.patch(&list, &ranges, doc.engine_mut());
        }
        damage => panic!("{damage:?}"),
    }
    assert_eq!(core.path, RenderPath::Patch, "{:?}", core.fallback);
    assert!(core.cpu_colds.len() > colds, "the text is drawn after the rest");
    replay.apply(&mut core, "a box that grew, and its text");
}
