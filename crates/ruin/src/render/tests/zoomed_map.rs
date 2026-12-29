//! A map zoomed and panned by setting its transform each frame, as a game's world map eases toward a place: once
//! it has changed two frames in a row, it's built loose (see `XfInfo::loose`), and a step that zooms it within what
//! the scale its paths were cut for holds (see `XfInfo::cut`) rewrites its transform alone. Each step draws what a
//! fresh core that knows the transform changes, and its cut, draws.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

const PAGE: &str = r##"<html><head><style>
    body { margin: 0; background: #102030; font-size: 13px; color: #eee }
    #map { position: absolute; left: 0; top: 0; width: 400px; height: 300px; transform-origin: 0 0 }
    svg { position: absolute; left: 0; top: 0 }
    .hot { opacity: 0.6 }
    .label { position: absolute; left: 60px; top: 230px; margin: 0; font-size: 12px }
    .big { position: absolute; left: 200px; top: 30px; margin: 0; font-size: 30px }
    #pin { position: absolute; left: 0; top: 0; width: 40px; height: 40px }
    .cone { position: absolute; inset: 0; border-radius: 50%; background: #fd5;
        mask-image: radial-gradient(circle, black 15%, transparent 70%) }
</style></head><body>
<div id="map" style="transform: translate(0px, 0px) scale(1)"><svg width="400" height="300" viewBox="0 0 400 300">
    <defs><clipPath id="zone"><path d="M40 40 C 120 10, 200 80, 160 160 L 60 180 Z"/></clipPath></defs>
    <path d="M10 20 C 90 0, 180 40, 220 30 S 330 60, 380 40 L 370 260 C 300 290, 200 250, 120 280 Z" fill="#3a6"/>
    <path d="M40 60 a9 9 0 1 0 18 0 a9 9 0 1 0 -18 0 Z M120 52 a7 7 0 1 0 14 0 a7 7 0 1 0 -14 0 Z
        M230 70 a11 11 0 1 0 22 0 a11 11 0 1 0 -22 0 Z M300 58 a8 8 0 1 0 16 0 a8 8 0 1 0 -16 0 Z
        M80 210 a10 10 0 1 0 20 0 a10 10 0 1 0 -20 0 Z M330 220 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0 Z
        M150 190 H230 V250 H150 Z M165 205 V235 H215 V205 Z M180 213 H200 V227 H180 Z" fill="#264"
        fill-rule="evenodd"/>
    <path d="M30 150 C 120 120, 220 190, 360 140" fill="none" stroke="#222" stroke-width="2"
        stroke-dasharray="6 4"/>
    <g clip-path="url(#zone)"><rect x="0" y="0" width="400" height="300" fill="#c33"/></g>
    <g class="hot"><path d="M250 180 C 280 150, 330 170, 340 210 C 320 240, 270 240, 250 180 Z" fill="#fc6"/></g>
</svg><p class="label">Ember Vale</p><p class="big" id="big">Aldermere</p></div>
<div id="pin" style="transform: translate(0px, 0px)"><div class="cone"></div></div>
</body></html>"##;

/// Zoomed in and out and panned by its transform, the map's pin moved over a place: the first change, a zoom past
/// its cut, and its text turning to fields build again, every other step patches, and each draws as a fresh core
/// does.
/// (The first two changes build again: one changed once isn't built loose.)
#[test]
fn a_map_zoomed_by_its_transform_patches_within_a_doubling_and_draws_as_a_fresh_core_does() {
    let mut doc = Document::from_html("zoomed-map.html", PAGE);
    let map = doc.element_by_id("map").unwrap();
    let pin = doc.element_by_id("pin").unwrap();
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let (mut replay, mut atlas) = (Replay::default(), AtlasReplay::default());
    core.prepare(&list, doc.engine_mut());
    atlas.apply(&core);
    replay.apply(&mut core, "first");
    // (x, y, scale): eased in, across a doubling, panned, magnified past two doublings, and back out.
    let steps = [
        (0.0, 0.0, 1.05),
        (-4.0, -2.0, 1.12),
        (-9.5, -6.25, 1.3),
        (-14.0, -9.0, 1.6),
        (-20.0, -13.0, 1.95),
        (-26.0, -17.0, 2.2),
        (-31.0, -20.0, 2.6),
        (-60.0, -40.0, 2.6),
        (-90.0, -70.0, 3.4),
        (-140.0, -100.0, 4.6),
        (-150.0, -110.0, 5.3),
        (-60.0, -40.0, 2.4),
        (-10.0, -5.0, 1.2),
        (0.0, 0.0, 0.8),
        (0.0, 0.0, 0.62),
    ];
    let mut paths = Vec::new();
    for (k, &(x, y, s)) in steps.iter().enumerate() {
        let style = format!("transform: translate({x:.2}px, {y:.2}px) scale({s:.4})");
        doc.set_attr(map, "style", Some(&style));
        doc.set_translate(pin, Some((120.0 * s + x, 90.0 * s + y)));
        let damage = doc.update(VIEW);
        let Damage::Paint(ranges) = damage else {
            panic!("step {k} repaints: {damage:?}");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        core.patch(&list, &ranges, doc.engine_mut());
        doc.give_back(ranges);
        atlas.apply(&core);
        replay.apply(&mut core, &format!("step {k}"));
        paths.push(core.last_update().path);
        // A fresh core told the same commands changed before builds them the same way.
        let mut fresh = RenderCore::new(8192);
        fresh.follow(&core);
        let mut fresh_atlas = AtlasReplay::default();
        fresh.prepare(&list, doc.engine_mut());
        fresh_atlas.apply(&fresh);
        let (got, want) = (drawn_with(&core, Some(&atlas)), drawn_with(&fresh, Some(&fresh_atlas)));
        if got != want {
            let i = (0..got.len().max(want.len()))
                .find(|&i| got.get(i) != want.get(i))
                .unwrap();
            panic!(
                "step {k} (scale {s}), {:?}: {} drawn, {} fresh; first differs at {i}:\n {:?}\n {:?}",
                core.last_update().path,
                got.len(),
                want.len(),
                got.get(i),
                want.get(i)
            );
        }
    }
    let patched = paths.iter().filter(|p| **p == RenderPath::Patch).count();
    // Built again: the first two changes (a transform is built loose once two patches in a row couldn't change it),
    // crossing 2 (and 4) on the way in, and 2, 1 and 0.5 on the way out.
    assert!(patched >= steps.len() - 8, "most steps patch: {paths:?}");
}

/// A map scaled once (a page restyled, a HUD scaled to fit its window), then left still while a color in it
/// changes, is built as a fresh core builds it, told nothing: one change doesn't make it loose.
#[test]
fn a_map_scaled_once_draws_as_a_fresh_core_does() {
    let mut doc = Document::from_html("zoomed-map.html", PAGE);
    let map = doc.element_by_id("map").unwrap();
    let big = doc.element_by_id("big").unwrap();
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut atlas = AtlasReplay::default();
    core.prepare(&list, doc.engine_mut());
    atlas.apply(&core);
    doc.set_attr(map, "style", Some("transform: translate(0px, 0px) scale(1.5)"));
    for k in 0..3 {
        if k > 0 {
            doc.set_attr(big, "style", Some(&format!("color: #{k}{k}f")));
        }
        let damage = doc.update(VIEW);
        let Damage::Paint(ranges) = damage else {
            panic!("step {k} repaints: {damage:?}");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        core.patch(&list, &ranges, doc.engine_mut());
        doc.give_back(ranges);
        atlas.apply(&core);
        let mut fresh = RenderCore::new(8192);
        let mut fresh_atlas = AtlasReplay::default();
        fresh.prepare(&list, doc.engine_mut());
        fresh_atlas.apply(&fresh);
        assert!(
            drawn_with(&core, Some(&atlas)) == drawn_with(&fresh, Some(&fresh_atlas)),
            "step {k}: {:?}",
            core.last_update().path
        );
    }
}

/// A map zoomed each frame, loose by then, as a marker beside it goes (a zone's, hidden as the map eases there):
/// the list has one transform fewer, built whole, and the map's is still built loose, as the ones before it are
/// the same, so the frames after patch rather than learn again that it changes, and its paths keep their programs.
/// Each draws as a fresh core does.
#[test]
fn a_zoomed_map_stays_loose_when_a_marker_after_it_goes() {
    let camp = r#"<div id="camp" style="transform: translate(300px, 200px)"><div class="cone"></div></div>"#;
    let page = PAGE.replace("</body>", &format!("{camp}</body>"));
    let mut doc = Document::from_html("zoomed-map.html", &page);
    let map = doc.element_by_id("map").unwrap();
    let camp = doc.element_by_id("camp").unwrap();
    let mut scaled = crate::ScaledList::new();
    let mut core = RenderCore::new(8192);
    let mut atlas = AtlasReplay::default();
    let mut list = DisplayList::default();
    let scales = [1.0, 1.05, 1.1, 1.15, 1.2, 1.25, 1.3];
    let mut paths = Vec::new();
    for (k, &s) in scales.iter().enumerate() {
        doc.set_attr(
            map,
            "style",
            Some(&format!("transform: translate(0px, 0px) scale({s})")),
        );
        if k == 3 {
            doc.set_attr(camp, "style", Some("display: none"));
        }
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().display_list.clone();
        match scaled.update(&frame, &damage, 1.0) {
            crate::ListChange::Time(t) => _ = core.set_time(t),
            crate::ListChange::Patch(l, ranges) => {
                core.patch(l, ranges, doc.engine_mut());
                list.clone_from(l);
            }
            crate::ListChange::Splice(l, edit) => {
                core.splice(l, edit, doc.engine_mut());
                list.clone_from(l);
            }
            crate::ListChange::Full(l) => {
                core.prepare(l, doc.engine_mut());
                list.clone_from(l);
            }
        }
        doc.give_back_damage(damage);
        atlas.apply(&core);
        paths.push(core.last_update());
        // Built whole without the marker, the map's paths drawn as before keep their programs.
        if k == 3 {
            assert!(core.build_scratch.programs.kept > 0, "kept no programs");
        }
        let mut fresh = RenderCore::new(8192);
        let mut fresh_atlas = AtlasReplay::default();
        fresh.follow(&core);
        fresh.prepare(&list, doc.engine_mut());
        fresh_atlas.apply(&fresh);
        let (got, want) = (drawn_with(&core, Some(&atlas)), drawn_with(&fresh, Some(&fresh_atlas)));
        if let Some(i) = (0..got.len().max(want.len())).find(|&i| got.get(i) != want.get(i)) {
            panic!(
                "step {k}, {:?}: {} drawn, {} fresh; first differs at {i}:\n {:?}\n {:?}",
                core.last_update(),
                got.len(),
                want.len(),
                got.get(i),
                want.get(i)
            );
        }
    }
    // The first draw prepares, the first two changes build again (it's built loose after), and so does the one
    // with a transform fewer; the others patch.
    for (k, u) in paths.iter().enumerate().skip(4) {
        assert_eq!(u.path, RenderPath::Patch, "step {k}: {paths:#?}");
    }
}

/// A page of a map of `n` places, each a path too big for a mask, with a marker after it that opens a card.
fn many_places(n: usize) -> String {
    let places: String = (0..n)
        .map(|i| {
            let (x, y) = ((i % 10) * 38, (i / 10) * 40);
            format!(
                r##"<path d="M{x} {y} q{} 9 36 2 t-4 32 l-22 {} z" fill="#3{}6"/>"##,
                8 + i % 7,
                2 + i % 5,
                i % 10
            )
        })
        .collect();
    format!(
        r##"<html><head><style>
        body {{ margin: 0; background: #102030 }}
        #map {{ position: absolute; left: 0; top: 0; width: 400px; height: 300px; transform-origin: 0 0 }}
        svg {{ position: absolute; left: 0; top: 0 }}
        #card {{ position: absolute; left: 20px; top: 20px; width: 90px; height: 60px; background: #eee }}
        </style></head><body><div id="map" style="transform: scale(1)"><svg width="400" height="300"
        viewBox="0 0 400 300">{places}</svg></div><div id="card" style="display: none"></div></body></html>"##
    )
}

/// How many places the map has that the tests below zoom.
const PLACES: usize = 60;

/// Draws a map of `PLACES` places at each of `scales`, its card opened at step `opens`, and returns how many programs
/// each step made, how many of them ahead, and how it was drawn. `whole` steps are prepared afresh.
fn zoom_places(
    scales: &[f32],
    opens: Option<usize>,
    whole: &[usize],
    set: impl Fn(&mut RenderCore),
) -> Vec<(usize, usize, RenderPath, Vec<String>)> {
    let mut doc = Document::from_html("places.html", &many_places(PLACES));
    let map = doc.element_by_id("map").unwrap();
    let card = doc.element_by_id("card").unwrap();
    let mut scaled = crate::ScaledList::new();
    let mut core = RenderCore::new(8192);
    set(&mut core);
    let mut atlas = AtlasReplay::default();
    let mut list = DisplayList::default();
    let mut out = Vec::new();
    for (k, s) in scales.iter().enumerate() {
        doc.set_attr(map, "style", Some(&format!("transform: scale({s})")));
        if opens == Some(k) {
            doc.set_attr(card, "style", None);
        }
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().display_list.clone();
        let (made, ahead) = (core.build_scratch.programs.made, core.build_scratch.programs.ahead);
        match scaled.update(&frame, &damage, 1.0) {
            crate::ListChange::Time(t) => {
                core.set_time(t);
            }
            crate::ListChange::Patch(l, ranges) => {
                if whole.contains(&k) {
                    core.prepare(l, doc.engine_mut());
                } else {
                    core.patch(l, ranges, doc.engine_mut());
                }
                list.clone_from(l);
            }
            crate::ListChange::Splice(l, edit) => {
                core.splice(l, edit, doc.engine_mut());
                list.clone_from(l);
            }
            crate::ListChange::Full(l) => {
                core.prepare(l, doc.engine_mut());
                list.clone_from(l);
            }
        }
        doc.give_back_damage(damage);
        atlas.apply(&core);
        let drawn = drawn_with(&core, Some(&atlas));
        // (Until it's known to zoom, a patch may keep programs a fresh core would make for the scale it's at.)
        if core.xf_info.iter().any(|x| x.zoomed) || core.last_update().path != RenderPath::Patch {
            let mut fresh = RenderCore::new(8192);
            let mut fresh_atlas = AtlasReplay::default();
            fresh.follow(&core);
            fresh.prepare(&list, doc.engine_mut());
            fresh_atlas.apply(&fresh);
            assert!(
                drawn == drawn_with(&fresh, Some(&fresh_atlas)),
                "step {k} draws as a fresh core does: {:?}",
                core.last_update()
            );
        }
        let programs = &core.build_scratch.programs;
        out.push((
            programs.made - made,
            programs.ahead - ahead,
            core.last_update().path,
            drawn.iter().map(|d| format!("{d:?}")).collect(),
        ));
    }
    out
}

/// A map that starts to zoom makes its paths' programs once for each scale they're cut at, never twice in a frame,
/// and from the third step on none: however the zoom starts (patched, with a card opened beside it, or drawn afresh).
#[test]
fn a_zoom_that_starts_makes_each_paths_program_once_for_each_cut() {
    for scales in [[1.0, 1.1, 1.24, 1.36, 1.44, 1.5], [2.0, 3.1, 4.4, 5.3, 5.8, 6.1]] {
        for (what, opens, whole) in [
            ("patched", None, &[][..]),
            ("with a card opened as it starts", Some(1), &[]),
            ("with a card opened at its second step", Some(2), &[]),
            ("drawn afresh as it starts", None, &[1]),
            ("drawn afresh, then a card opened", Some(2), &[1]),
        ] {
            let steps = zoom_places(&scales, opens, whole, |_| {});
            let made: Vec<_> = steps.iter().map(|s| (s.0, s.2)).collect();
            assert!(
                made.iter().any(|m| m.0 >= PLACES),
                "{what}: the paths have programs: {made:?}"
            );
            for (k, m) in made.iter().enumerate() {
                assert!(m.0 <= PLACES, "{what}: step {k} makes each once: {made:?}");
            }
            for (k, m) in made.iter().enumerate().skip(3) {
                assert_eq!(*m, (0, RenderPath::Patch), "{what}: step {k} makes none: {made:?}");
            }
        }
    }
}

/// The programs made ahead, on several threads, are those made one after another, each once.
#[test]
fn programs_made_ahead_draw_what_those_made_in_turn_do() {
    let scales = [1.0, 1.1, 1.24, 1.36];
    let ahead = zoom_places(&scales, Some(2), &[], |core| {
        core.set_jobs(crate::jobs::Pool::new(crate::jobs::Scoped(4)));
    });
    let turn = zoom_places(&scales, Some(2), &[], |core| core.build_scratch.programs.off = true);
    assert!(ahead.iter().any(|s| s.1 > PLACES / 2), "some are made ahead");
    assert!(turn.iter().all(|s| s.1 == 0), "none are made ahead");
    for (k, (a, t)) in ahead.iter().zip(&turn).enumerate() {
        assert_eq!((a.0, a.2), (t.0, t.2), "step {k} makes as many");
        assert!(a.3 == t.3, "step {k} draws the same");
    }
}
