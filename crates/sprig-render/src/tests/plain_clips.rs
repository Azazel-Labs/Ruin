//! Plain clips: those that can't cut what's drawn in them are marked for the shader to skip, and stay marked
//! only while that holds, through patches that move them and views that move the page.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

/// Clips nested three deep, as a game's screens are, with a box inside that overflows them and a panel that
/// moves, its own clip inside.
const NESTED: &str = r##"<html><head><style>
    body { margin: 0; background: white }
    #app { position: absolute; inset: 0; overflow: hidden }
    #game { position: absolute; left: 10px; top: 10px; width: 380px; height: 280px; overflow: hidden }
    #scene { position: absolute; inset: 0; overflow: hidden; background: #234 }
    #wide { position: absolute; left: -40px; top: 20px; width: 500px; height: 30px; background: #c33 }
    #panel { position: absolute; left: 50px; top: 80px; width: 120px; height: 90px; overflow: hidden;
        background: #eee }
    #inner { position: absolute; left: -20px; top: 10px; width: 200px; height: 40px; background: #36c }
    #round { position: absolute; left: 200px; top: 80px; width: 60px; height: 60px; overflow: hidden;
        border-radius: 8px; background: #3c3 }
</style></head><body><div id="app"><div id="game"><div id="scene">
    <div id="wide"></div><div id="panel"><div id="inner"></div></div><div id="round"></div>
</div></div></div></body></html>"##;

fn plain(core: &RenderCore) -> usize {
    core.cpu_clips.iter().filter(|c| c.flags & PLAIN != 0).count()
}

/// Every clip as it is now: none marked plain but those that cover everything drawn in them.
fn check_marks(core: &RenderCore, step: &str) {
    for (k, c) in core.cpu_clips.iter().enumerate().skip(1) {
        let want = is_plain(c, &core.xf_info, whole_origin(core.view));
        assert_eq!(c.flags & PLAIN != 0, want, "{step}: clip {k} {c:?}");
        assert!(
            c.flags & PLAIN == 0 || c.flags == FADES | PLAIN,
            "{step}: clip {k} {c:?}"
        );
    }
}

#[test]
fn whole_pixel_clips_are_plain_and_rounded_ones_are_not() {
    let mut doc = Document::from_html("plain.html", NESTED);
    doc.update(VIEW);
    for scale in [1.0, 2.0, 1.5] {
        let list = doc.current().unwrap().display_list.scaled(scale);
        let mut core = RenderCore::new(4096);
        core.prepare(&list, doc.engine_mut());
        check_marks(&core, &format!("@{scale}x"));
        // #app, #game, #scene and #panel; #round has corners.
        assert_eq!(plain(&core), 4, "@{scale}x");
        let fades = core.cpu_clips.iter().filter(|c| c.fades()).count();
        assert_eq!(fades, 0, "@{scale}x: plain clips aren't fades");
    }
    // Off whole pixels, at 1.25x, #game's edges (10px) and the panel's (50px, 80px) aren't on pixels.
    let list = doc.current().unwrap().display_list.scaled(1.25);
    let mut core = RenderCore::new(4096);
    core.prepare(&list, doc.engine_mut());
    check_marks(&core, "@1.25x");
    assert!(plain(&core) < 4, "@1.25x: {}", plain(&core));
}

/// The panel moved by whole pixels, by fractions, partly and wholly out of the clips around it, and back: each
/// move a patch whose clips (bounds and marks) and drawing are a fresh core's.
#[test]
fn moved_clips_are_marked_again_as_a_fresh_core_marks_them() {
    let mut doc = Document::from_html("plain-moved.html", NESTED);
    let panel = doc.element_by_id("panel").unwrap();
    let inner = doc.element_by_id("inner").unwrap();
    doc.set_translate(panel, Some((0.0, 0.0)));
    doc.set_translate(inner, Some((0.0, 0.0)));
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    let was = plain(&core);
    let moves = [
        ((5.0, 3.0), (0.0, 0.0), true),
        ((5.5, 3.0), (0.0, 0.0), false),
        ((-80.0, 20.0), (7.0, 0.0), true),
        ((300.0, 250.0), (0.25, 0.0), true),
        ((900.0, 900.0), (0.0, 0.0), true),
        ((0.0, 0.0), (0.0, 0.0), true),
    ];
    let mut patched = 0;
    for (k, &(p, i, whole)) in moves.iter().enumerate() {
        doc.set_translate(panel, Some(p));
        doc.set_translate(inner, Some(i));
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
        check_marks(&core, &format!("move {k}"));
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "move {k}");
        let words = |c: &RenderCore| bytemuck::cast_slice::<_, u32>(&c.cpu_clips).to_vec();
        assert_eq!(words(&core), words(&fresh), "move {k}: the clips");
        // Off whole pixels, the panel's clip cuts what's in it.
        assert_eq!(plain(&core) == was, whole, "move {k}: {} plain", plain(&core));
    }
    assert_eq!(patched, moves.len(), "every move patched");
}

/// A view whose origin is off whole pixels has every clip cut, and one back on them has them plain again: each a
/// small write, which leaves the core as a fresh one with that view.
#[test]
fn a_view_off_whole_pixels_cuts_with_every_clip() {
    let mut doc = Document::from_html("plain-view.html", NESTED);
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(4096);
    let mut replay = Replay::default();
    core.set_view((400, 300), (0.0, 0.0));
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    let was = plain(&core);
    assert!(was > 0);
    for (k, origin) in [(0.0, 12.5), (0.0, 13.0), (3.25, 0.0), (-4.0, 7.0)]
        .into_iter()
        .enumerate()
    {
        core.set_view((400, 300), origin);
        replay.apply(&mut core, &format!("view {k}"));
        check_marks(&core, &format!("view {k}"));
        let whole = origin.0.fract() == 0.0 && origin.1.fract() == 0.0;
        assert_eq!(plain(&core), if whole { was } else { 0 }, "view {k}");
        let mut fresh = RenderCore::new(4096);
        fresh.set_view((400, 300), origin);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "view {k}");
    }
}

/// A host sets the view every frame: the view as it was writes nothing, a moved one its uniforms.
#[test]
fn the_view_as_it_was_writes_nothing() {
    let mut doc = Document::from_html("plain-view.html", NESTED);
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(4096);
    core.set_view((400, 300), (0.0, 0.0));
    core.prepare(&list, doc.engine_mut());
    core.clear_writes();
    for _ in 0..3 {
        core.set_view((400, 300), (0.0, 0.0));
        assert_eq!(core.writes().count(), 0);
    }
    core.set_view((400, 300), (0.0, 8.0));
    assert!(core.writes().any(|w| w.buffer == Buffer::Globals));
}
