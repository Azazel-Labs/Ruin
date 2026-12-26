//! Boxes moved with clips inside them (a health bar's track, a clip-path body, a fade), patched in place: what a
//! fresh core draws, the clips' bounds moved with them.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

/// A game's foes, each translated every frame with a clipped bar, a clip-path body and a faded label inside,
/// and one turned: each frame is a patch, and draws what a fresh core does, its writes what it holds.
#[test]
fn boxes_moved_with_clips_inside_patch_as_a_fresh_core_draws() {
    let html = r##"<html><head><style>
        body { margin: 0; background: white }
        #field { position: absolute; left: 20px; top: 10px; width: 360px; height: 260px; overflow: hidden }
        .foe { position: absolute; left: 0; top: 0; width: 80px; height: 80px }
        .body { position: absolute; left: 10px; top: 10px; width: 60px; height: 50px; background: #c33;
            clip-path: polygon(50% 0, 100% 40%, 80% 100%, 20% 100%, 0 40%) }
        .bar { position: absolute; left: 0; top: 64px; width: 80px; height: 8px; overflow: hidden;
            border-radius: 3px; background: #222 }
        .fill { position: absolute; inset: 0; background: #3c3 }
        .name { position: absolute; left: 0; top: 72px; opacity: 0.6; font-size: 8px }
        .ring { position: absolute; left: 30px; top: 30px; width: 20px; height: 20px; overflow: hidden;
            border-radius: 50%; background: #36c; transform: rotate(20deg) }
    </style></head><body><div id="field">
        <div class="foe" id="a"><div class="body"></div><div class="bar"><div class="fill" id="af"></div></div>
            <div class="name">Imp</div><div class="ring"></div></div>
        <div class="foe" id="b"><div class="body"></div><div class="bar"><div class="fill"></div></div>
            <div class="name">Ghoul</div></div>
    </div></body></html>"##;
    let mut doc = Document::from_html("moved-clips.html", html);
    let a = doc.element_by_id("a").unwrap();
    let b = doc.element_by_id("b").unwrap();
    let fill = doc.element_by_id("af").unwrap();
    doc.set_translate(a, Some((30.0, 40.0)));
    doc.set_translate(b, Some((200.0, 90.0)));
    doc.set_translate(fill, Some((0.0, 0.0)));
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    // Fractions, half out of the field, all the way out and back, and the bar's fill inside its moved clip.
    let moves = [
        (31.5, 42.25, 201.0, 88.5),
        (-50.0, 40.0, 330.0, 220.0),
        (-200.0, -150.0, 500.0, 90.0),
        (120.0, 100.0, 200.0, 90.0),
        (121.0, 100.5, 199.0, 91.0),
    ];
    let mut patched = 0;
    for (k, &(ax, ay, bx, by)) in moves.iter().enumerate() {
        doc.set_translate(a, Some((ax, ay)));
        doc.set_translate(b, Some((bx, by)));
        doc.set_translate(fill, Some((-8.0 * k as f32, 0.0)));
        let damage = doc.update(VIEW);
        let Damage::Paint(ranges) = damage else {
            panic!("move {k} repaints: {damage:?}");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        if core.patch(&list, &ranges, doc.engine_mut()) {
            patched += 1;
        }
        doc.give_back(ranges);
        replay.apply(&mut core, &format!("move {k}"));
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "move {k}");
        let words = |c: &RenderCore| bytemuck::cast_slice::<_, u32>(&c.cpu_clips).to_vec();
        assert_eq!(words(&core), words(&fresh), "move {k}: the clips");
    }
    assert_eq!(patched, moves.len(), "every move patched");
}
