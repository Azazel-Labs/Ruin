//! Rows that hold 3D scenes (projections drawn directly) and clip paths, sliding into and out of a scrolling
//! list and added to and taken out of a box: spliced into a core, which draws what a fresh core does.

use super::*;

const STYLE: &str = r#"body { margin: 0; font-size: 14px } .list { height: 200px; overflow-y: scroll }
    .row { display: flex; gap: 6px; align-items: center; padding: 2px 8px; border-bottom: 1px solid #ccc }
    .stage { width: 40px; height: 40px; perspective: 200px }
    .scene { position: relative; width: 40px; height: 40px; transform-style: preserve-3d;
        transform: rotateX(-20deg) rotateY(30deg) }
    .face { position: absolute; inset: 0; background: #c33c; border: 1px solid #234 }
    .flat { width: 40px; height: 30px; background: linear-gradient(#48c, #c84); transform: perspective(120px) rotateY(35deg) }
    .dot { width: 30px; height: 30px; background: #3a6; clip-path: circle(40%) }
    .star { width: 30px; height: 30px; background: #a36; clip-path: polygon(50% 0, 61% 35%, 98% 35%, 68% 57%, 79% 91%, 50% 70%, 21% 91%, 32% 57%, 2% 35%, 39% 35%) }
    .blob { width: 30px; height: 30px; background: #36a; clip-path: path('M 2 15 C 2 0 28 0 28 15 C 28 30 2 30 2 15 Z') }"#;

/// What row `i` holds beside its text: a scene of two crossing planes, a flat box turned in perspective, or
/// boxes cut by clip paths.
fn holding(i: usize) -> &'static str {
    match i % 4 {
        0 => {
            "<div class='stage'><div class='scene'><div class='face' style='transform: rotateY(40deg)'>a</div>\
             <div class='face' style='transform: rotateY(-40deg); background: #36cc'>b</div></div></div>"
        }
        1 => "<div class='flat'></div><div class='dot'></div>",
        2 => "<div class='star'></div><div class='blob'></div>",
        _ => "",
    }
}

fn row(i: usize) -> String {
    format!("<div class='row'><span>Row {i}</span>{}</div>", holding(i))
}

fn page(rows: usize) -> String {
    let rows: String = (0..rows).map(row).collect();
    format!(
        "<html><head><style>{STYLE}</style></head><body><p>Above</p><div class='list' id='l'>{rows}</div>\
         <div id='feed'></div><p>Below</p></body></html>"
    )
}

#[test]
fn rows_holding_scenes_and_clip_paths_slide_in_spliced_as_fresh_cores_draw() {
    let ys = (0..30)
        .map(|k| k as f32 * 41.0)
        .chain((0..20).map(|k| 1200.0 - k as f32 * 67.0))
        .chain([2400.0, 2380.0, 0.0, 12.0]);
    let (spliced, built) = splice_through(&page(120), ys.clone());
    assert!(spliced >= 30 && built == 0, "{spliced} spliced, {built} built");
    // What slid in held clip paths (rows holding projections are drawn wherever the list is scrolled), and none
    // of it was taken as a list built anew.
    let doc = Document::from_html("scenes.html", &page(120));
    let list = doc.element_by_id("l").unwrap();
    let (_, clip_paths) = added(doc, ys, |doc, &y| _ = doc.scroll_to(list, (0.0, y)));
    assert!(clip_paths >= 20, "{clip_paths} clip paths added");
}

/// How many projections and clip paths the splices `change` makes in `doc` add, each step a splice or a patch.
fn added<T: std::fmt::Debug>(
    mut doc: Document,
    steps: impl IntoIterator<Item = T>,
    mut change: impl FnMut(&mut Document, &T),
) -> (usize, usize) {
    doc.update(VIEW);
    let (mut projections, mut clip_paths) = (0, 0);
    for step in steps {
        change(&mut doc, &step);
        let damage = doc.update(VIEW);
        assert!(
            !matches!(damage, Damage::Full),
            "{step:?}: {:?}",
            doc.frame_history().last()
        );
        if let Damage::Splice(edit) = &damage {
            let cmds = &doc.current().unwrap().display_list.cmds;
            let added = || edit.added().iter().flat_map(|r| &cmds[r.clone()]);
            projections += added().filter(|c| matches!(c, Cmd::PushProjection(_))).count();
            clip_paths += added().filter(|c| matches!(c, Cmd::PushClipPath(_))).count();
        }
        doc.give_back_damage(damage);
    }
    (projections, clip_paths)
}

const VIEW: Viewport = Viewport {
    width: 240.0,
    height: 300.0,
    auto_height: false,
};

#[test]
fn lines_holding_scenes_and_clip_paths_added_and_taken_out_splice_as_fresh_cores_draw() {
    let turn = |doc: &mut Document, &k: &usize| {
        let feed = doc.element_by_id("feed").unwrap();
        let kids: Vec<_> = doc.tree().children(feed).collect();
        if kids.len() > 3 || ((k / 4) % 3 == 2 && !kids.is_empty()) {
            // The oldest, the middle one or the newest out.
            doc.remove(kids[[kids.len() - 1, kids.len() / 2, 0][k % 3]]).unwrap();
        } else {
            // A scene or boxes cut by clip paths. (A box seen in perspective of its own that comes builds
            // the list again: paint's `Fallback::Projection`.)
            doc.insert_html(feed, kids.first().copied(), &row(2 * k)).unwrap();
        }
    };
    let (spliced, built) = splice_steps(Document::from_html("scenes.html", &page(8)), 1..=24usize, turn);
    // The clip programs the lines added append pile up in the stops until a build compacts them
    // (`RenderFallback::StopsGrown`), as the instances splices leave behind do.
    assert!(spliced >= 18 && built <= 2, "{spliced} spliced, {built} built");
    let (projections, clip_paths) = added(Document::from_html("scenes.html", &page(8)), 1..=24usize, turn);
    assert!(
        projections >= 8 && clip_paths >= 8,
        "{projections} projections, {clip_paths} clip paths added"
    );
}

/// A box in 3D, `n` in all with those in it, each with some of what draws: a border, a background, text, a turn.
fn piece(seed: &mut u64, n: &mut usize, deep: usize) -> String {
    let mut any = |of: u64| {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (*seed >> 33) % of
    };
    let id = *n;
    *n += 1;
    let style: String = [
        ["", "border: 1px solid #c44", "border: 3px dashed #4c4"][any(3) as usize],
        ["", "background: #fc8", "background: #8cfa"][any(3) as usize],
        [
            "",
            "transform: translateZ(9px)",
            "transform: rotateY(30deg)",
            "transform: translateX(4px)",
        ][any(4) as usize],
        ["", "", "", "overflow: hidden", "opacity: 0.6", "border-radius: 6px"][any(6) as usize],
        ["", "transform-style: preserve-3d"][any(2) as usize],
    ]
    .join(";");
    let text = ["", "some text", "x"][any(3) as usize];
    let kids = if deep == 0 { 0 } else { any(4) };
    let kids: String = (0..kids).map(|_| piece(seed, n, deep - 1)).collect();
    format!("<div class='r' id='r{id}' style='{style}'>{text}{kids}</div>")
}

/// A page of rows in 3D by `seed`, the pointer going from row to row, some of them restyled as it does.
fn hovered(seed: u64, in_world: bool) -> (usize, usize) {
    let (mut state, mut n) = (seed.wrapping_mul(7919) + 1, 0);
    let rows: String = (0..4).map(|_| piece(&mut state, &mut n, 2)).collect();
    let page = format!(
        "<style>#box {{ transform-style: preserve-3d }} .r {{ min-height: 12px }} .r:hover {{ background: #48f }} \
         .on {{ border: 2px solid #111; background: none }}</style><div id='box'>{rows}</div>"
    );
    let mut doc = Document::from_html("rows.html", &page);
    doc.set_in_world(in_world);
    splice_steps(doc, 0..14usize, |doc, &k| {
        let row = |j: usize| format!("r{}", (seed as usize + j * 5) % n);
        let over = doc.element_by_id(&row(k));
        doc.set_hovered(User::FIRST, over);
        if k % 3 == 2 {
            let node = doc.element_by_id(&row(k + 1)).unwrap();
            let on = k % 2 == 0;
            doc.set_class(node, "on", on);
        }
    })
}

#[test]
fn rows_in_3d_hovered_one_after_another_draw_as_fresh_cores_do() {
    // One row loses its background as the next gets its own: as many commands as before, but the first row's
    // group ends one sooner.
    const ROWS: &str = "<style>#box { transform-style: preserve-3d } .row { height: 30px; border: 1px solid #c44 } \
        .row:hover { background: #48f }</style><div id='box'><div class='row' id='a'></div><div class='row' id='b'></div></div>";
    for in_world in [false, true] {
        let mut doc = Document::from_html("rows.html", ROWS);
        doc.set_in_world(in_world);
        splice_steps(doc, ["b", "a", "b", "a"], |doc, id| {
            let over = doc.element_by_id(id);
            doc.set_hovered(User::FIRST, over);
        });
    }
    let seeds = std::env::var("RUIN_SEEDS").map_or(0..40, |s| 0..s.parse().unwrap());
    for seed in seeds {
        hovered(seed, seed % 2 == 0);
    }
}
