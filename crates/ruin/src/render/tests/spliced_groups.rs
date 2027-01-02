//! Boxes that start or stop drawing with fades, clips and transforms of their own (a game's damage numbers,
//! a kill feed), spliced into a core whose other transforms transitions move: what a fresh core draws.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

const PAGE: &str = r##"<html><head><style>
    body { margin: 0; font-size: 12px; background: white }
    #turn { width: 40px; height: 20px; margin: 4px; background: #c84; transition: transform 3s linear }
    #turn.go { transform: rotate(90deg) }
    #nums { position: relative; height: 80px }
    .num { position: absolute; left: 20px; top: 40px; opacity: 0; color: #222; font-weight: 700 }
    .num.a { animation: pop-a 1s linear forwards }
    .num.b { animation: pop-b 1s linear forwards }
    @keyframes pop-a { 0% { transform: translateY(0); opacity: 0 } 20% { opacity: 1 }
        100% { transform: translateY(-30px) scale(0.8); opacity: 0 } }
    @keyframes pop-b { 0% { transform: translateY(0); opacity: 0 } 20% { opacity: 1 }
        100% { transform: translateY(-30px) scale(0.8); opacity: 0 } }
    #feed { display: flex; flex-direction: column; gap: 2px; height: 90px }
    .kill { overflow: hidden; height: 14px; padding: 1px 4px; border-radius: 4px; background: #eef;
        animation: feed 2s linear forwards }
    @keyframes feed { from { opacity: 0; transform: translateX(20px) } to { opacity: 1; transform: translateX(0) } }
    .fade { opacity: 0.5 }
    .clip { overflow: hidden; height: 10px }
</style></head><body>
    <div id="turn"></div>
    <div id="nums"></div>
    <div id="feed"></div>
    <p id="f">Fades and clips</p>
</body></html>"##;

/// Damage numbers restarted, kill feed lines added and taken away, a box that gains and loses a fade and a clip,
/// and a box a transition turns, frame by frame: each frame's damage, spliced where it's a splice, draws what a
/// fresh core does, and its writes are what the core holds.
#[test]
fn groups_spliced_in_and_out_draw_what_a_fresh_core_does() {
    let mut doc = Document::from_html("spliced-groups.html", PAGE);
    let [turn, nums, feed, f] = ["turn", "nums", "feed", "f"].map(|id| doc.element_by_id(id).unwrap());
    let numbers: Vec<NodeId> = (0..5)
        .map(|k| {
            let n = doc.create_element(nums, None, "div", &[("class", "num")]).unwrap();
            doc.create_text(n, None, &format!("{}", 10 + 7 * k)).unwrap();
            n
        })
        .collect();
    doc.set_time(0.0);
    doc.update(VIEW);
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    let list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    let mut kills: Vec<NodeId> = Vec::new();
    let (mut spliced, mut built) = (0, 0);
    for frame in 0..48usize {
        let step = format!("frame {frame}");
        doc.set_time(frame as f64 / 20.0);
        // A number restarts each frame, switching between its animation's two copies.
        let n = numbers[frame % numbers.len()];
        let flip = (frame / numbers.len()).is_multiple_of(2);
        doc.set_class(n, "a", flip);
        doc.set_class(n, "b", !flip);
        // A kill now and then, newest on top; the oldest goes.
        if frame % 3 == 0 {
            let first = doc.tree().children(feed).next();
            let kill = doc.create_element(feed, first, "div", &[("class", "kill")]).unwrap();
            doc.create_text(kill, None, &format!("Rook downed wraith {frame}"))
                .unwrap();
            kills.push(kill);
            if kills.len() > 4 {
                doc.remove(kills.remove(0)).unwrap();
            }
        }
        if frame == 4 {
            doc.set_class(turn, "go", true);
        }
        if frame % 5 == 2 {
            doc.set_class(f, "fade", frame % 10 == 2);
        }
        if frame % 7 == 3 {
            doc.set_class(f, "clip", frame % 14 == 3);
        }
        // The numbers' layer moves too, as a game's camera does.
        doc.set_translate(nums, Some((frame as f32 * 0.5, 0.0)));
        let damage = doc.update(VIEW);
        let list = doc.current().unwrap().display_list.clone();
        match &damage {
            Damage::None => _ = core.set_time(list.time),
            Damage::Paint(ranges) => _ = core.patch(&list, ranges, doc.engine_mut()),
            Damage::Splice(edit) => {
                if core.splice(&list, edit, doc.engine_mut()) {
                    spliced += 1;
                } else {
                    built += 1;
                }
            }
            Damage::Full => core.prepare(&list, doc.engine_mut()),
        }
        replay.apply(&mut core, &step);
        // A fresh core with the spliced core's atlas, so each glyph is where it has it.
        let mut fresh = RenderCore::new(8192);
        std::mem::swap(&mut fresh.atlas, &mut core.atlas);
        fresh.prepare(&list, doc.engine_mut());
        std::mem::swap(&mut fresh.atlas, &mut core.atlas);
        core.clear_writes();
        let (have, want) = (drawn(&core), drawn(&fresh));
        if have != want {
            let at = have
                .iter()
                .zip(&want)
                .position(|(a, b)| a != b)
                .unwrap_or(have.len().min(want.len()));
            panic!(
                "{step}: the spliced core draws otherwise than a fresh one from {at} of {} / {}:\n{:?}\n{:?}",
                have.len(),
                want.len(),
                have.get(at),
                want.get(at)
            );
        }
        // And it goes on drawing the same as the clock moves, with no new list.
        let later = list.time + 0.02;
        core.set_time(later);
        fresh.set_time(later);
        replay.apply(&mut core, &format!("{step}, later"));
        assert!(drawn(&core) == drawn(&fresh), "{step}, later");
        doc.give_back_damage(damage);
    }
    assert!(spliced >= 10 && built == 0, "{spliced} spliced, {built} built");
}

const GROWN: &str = r##"<html><head><style>
    body { margin: 0; font-size: 12px; background: white }
    .row { position: absolute; left: 4px; width: 300px; height: 16px; white-space: nowrap; overflow: hidden }
    #a { top: 4px } #b { top: 24px; transform: translateX(6px) } #c { top: 44px; color: #c42 }
</style></head><body>
    <div class="row" id="a">a</div><div class="row" id="b">b</div><div class="row" id="c">Steady text</div>
</body></html>"##;

/// Text that gets longer frame by frame (a counter, a log's row given a longer line) outgrows the room its glyph
/// run was drawn with: it's drawn anew in its place while the rest is patched, and the core draws what a fresh
/// one does.
#[test]
fn text_that_outgrows_its_room_is_drawn_anew_in_its_place() {
    let mut doc = Document::from_html("grown.html", GROWN);
    let [a, b] = ["a", "b"].map(|id| {
        let e = doc.element_by_id(id).unwrap();
        doc.tree().children(e).next().unwrap()
    });
    doc.update(VIEW);
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    let list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    let mut patched = 0;
    for frame in 1..12usize {
        let step = format!("frame {frame}");
        doc.set_text(a, &"7".repeat(3 * frame));
        doc.set_text(b, &format!("Row {}", "wide ".repeat(frame)));
        let damage = doc.update(VIEW);
        let list = doc.current().unwrap().display_list.clone();
        match &damage {
            Damage::None => _ = core.set_time(list.time),
            Damage::Paint(ranges) => patched += usize::from(core.patch(&list, ranges, doc.engine_mut())),
            Damage::Splice(edit) => _ = core.splice(&list, edit, doc.engine_mut()),
            Damage::Full => core.prepare(&list, doc.engine_mut()),
        }
        replay.apply(&mut core, &step);
        let mut fresh = RenderCore::new(8192);
        std::mem::swap(&mut fresh.atlas, &mut core.atlas);
        fresh.prepare(&list, doc.engine_mut());
        std::mem::swap(&mut fresh.atlas, &mut core.atlas);
        core.clear_writes();
        assert!(
            drawn(&core) == drawn(&fresh),
            "{step}: the patched core draws otherwise than a fresh one"
        );
        doc.give_back_damage(damage);
    }
    assert!(patched >= 8, "{patched} patched");
}
