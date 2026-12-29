//! Text that's scaled or turned is drawn from distance fields at a smaller size than text that isn't, and the same way for as long
//! as a transition runs: patched, spliced or only moved on in time, a core draws what a fresh one does, and so does the
//! CPU's renderer.

use super::*;
use crate::paint::cpu;

const VIEW: Viewport = Viewport {
    width: 420.0,
    height: 420.0,
    auto_height: false,
};

/// Text still and moved, scaled, turned, and in a box whose own transform changes, one of each size.
const PAGE: &str = r#"<html><head><style>
    body { margin: 0; background: #fff; color: #123; font-size: 14px } p { margin: 0 0 6px 0 }
    .b { font-size: 30px } .s { font-size: 9px }
    #a, #b, #c, #d { width: 200px; transform-origin: 0 0; transition: transform 1s linear }
    #a.on { transform: scale(1.8) } #b.on { transform: rotate(6deg) } #c.on { transform: translate(40px, 3px) }
    #d.on { transform: translate(5px, 0) scale(1.2) } #d.far { transform: scale(2.4) }
</style></head><body>
<div id="a"><p>Grows</p><p class="b">Big</p><p class="s">fine print</p></div>
<div id="b"><p>Turns</p><p class="b">Bold</p></div>
<div id="c"><p>Slides</p><p class="b">Moved</p></div>
<div id="d"><p>Nested</p><div id="e"><p class="b">Inner</p><p>quiz</p></div></div>
<p class="b">Still</p></body></html>"#;

struct Drawn {
    doc: Document,
    list: DisplayList,
    core: RenderCore,
    replay: Replay,
    atlas: AtlasReplay,
    kept: cpu::Renderer,
    patched: usize,
}

impl Drawn {
    fn new(html: &str) -> Drawn {
        let mut doc = Document::from_html("shown.html", html);
        doc.update(VIEW);
        let list = doc.current().unwrap().display_list.clone();
        let mut out = Drawn {
            doc,
            list,
            core: RenderCore::new(8192),
            replay: Replay::default(),
            atlas: AtlasReplay::default(),
            kept: cpu::Renderer::new(),
            patched: 0,
        };
        out.core.prepare(&out.list, out.doc.engine_mut());
        out.kept.render(&out.list, out.doc.engine_mut(), None);
        out.atlas.apply(&out.core);
        out.replay.apply(&mut out.core, "first");
        out
    }

    /// Draws what changed, and checks that against drawing it all afresh.
    fn step(&mut self, step: &str) {
        let damage = self.doc.update(VIEW);
        let now = self.doc.current().unwrap().display_list.clone();
        let engine = self.doc.engine_mut();
        let changed = match damage {
            Damage::None => {
                self.core.set_time(now.time);
                self.list = now;
                Some(Vec::new())
            }
            Damage::Paint(ranges) => {
                self.list.patch_scaled(&now, &ranges, 1.0);
                self.patched += usize::from(self.core.patch(&self.list, &ranges, engine));
                Some(ranges)
            }
            Damage::Splice(edit) => {
                self.list.splice_scaled(&now, &edit, 1.0);
                self.core.splice(&self.list, &edit, engine);
                None
            }
            Damage::Full => {
                self.list = now;
                self.core.prepare(&self.list, engine);
                None
            }
        };
        self.atlas.apply(&self.core);
        self.replay.apply(&mut self.core, step);
        let engine = self.doc.engine_mut();
        let mut fresh = RenderCore::new(8192);
        fresh.follow(&self.core);
        let mut fresh_atlas = AtlasReplay::default();
        fresh.prepare(&self.list, engine);
        fresh_atlas.apply(&fresh);
        let got = drawn_with(&self.core, Some(&self.atlas));
        let want = drawn_with(&fresh, Some(&fresh_atlas));
        if got != want {
            panic!(
                "{step}, {:?}: {} drawn, not as the {} a fresh core draws, from {:?} on",
                self.core.last_update(),
                got.len(),
                want.len(),
                got.iter().zip(&want).position(|(a, b)| a != b)
            );
        }
        let live = self.kept.render(&self.list, engine, changed.as_deref()).clone();
        let mut anew = cpu::Renderer::new();
        assert!(
            live == *anew.render(&self.list, engine, None),
            "{step}: not what the CPU draws afresh"
        );
    }

    fn set(&mut self, id: &str, name: &str, value: &str) {
        let at = self.doc.element_by_id(id).unwrap();
        self.doc.set_attr(at, name, Some(value));
    }

    /// How many letters it has distance fields of.
    fn fields(&self) -> usize {
        self.core.atlas.fields.len()
    }
}

/// What `body` draws has distance fields for `letters` letters.
fn has_fields(body: &str, letters: usize) {
    let html = format!("<style>body {{ font-size: 14px }} p {{ margin: 0 }} .b {{ font-size: 30px }}</style>{body}");
    let drawn = Drawn::new(&html);
    assert_eq!(drawn.fields(), letters, "{body}");
}

#[test]
fn text_scaled_or_turned_draws_from_fields_sooner_than_text_that_is_not() {
    has_fields("<p class='b'>abc</p>", 0);
    has_fields("<p class='b' style='font-size: 48px'>abc</p>", 3);
    has_fields("<p class='b' style='transform: translate(3.5px, 2px)'>abc</p>", 0);
    has_fields("<p class='b' style='transform: rotate(3deg)'>abc</p>", 3);
    has_fields("<p style='transform: rotate(3deg)'>abc</p>", 0);
    has_fields("<p style='transform: scale(1.5)'>abc</p>", 3);
    has_fields("<p class='b' style='transform: scale(0.5)'>abc</p>", 0);
    // Scaled up inside what's scaled down as much, and moved inside what's turned.
    has_fields(
        "<div style='transform: scale(0.5)'><p class='b' style='transform: scale(2)'>abc</p></div>",
        0,
    );
    has_fields(
        "<div style='transform: rotate(3deg)'><p class='b' style='transform: translate(3px, 0)'>abc</p></div>",
        3,
    );
}

#[test]
fn text_turned_by_quarters_onto_whole_pixels_draws_from_masks() {
    let turned = |by: &str, inner: &str| {
        format!(
            "<div style='transform-origin: 0 0; transform: {by}'><p class='b' style='transform-origin: 0 0; transform: {inner}'>abc</p></div>"
        )
    };
    has_fields(
        "<p class='b' style='writing-mode: vertical-rl; line-height: 40px'>abc</p>",
        0,
    );
    has_fields(&turned("matrix(0, 1, -1, 0, 60, 4)", "none"), 0);
    has_fields(&turned("matrix(0, 1, -1, 0, 60, 4)", "translate(3px, 1px)"), 0);
    has_fields(&turned("matrix(0, 1, -1, 0, 60, 4)", "matrix(-1, 0, 0, 1, 40, 0)"), 0);
    // Turns whose sines and cosines are rounded.
    for by in ["rotate(180deg)", "rotate(-90deg)", "rotate(45deg) rotate(45deg)"] {
        has_fields(
            &format!("<p class='b' style='width: 100px; height: 40px; transform: {by}'>abc</p>"),
            0,
        );
    }
    // Between pixels, a mask would be blurred.
    has_fields(
        "<p class='b' style='writing-mode: vertical-rl; line-height: 40.5px'>abc</p>",
        3,
    );
    has_fields(&turned("matrix(0, 1, -1, 0, 60.5, 4)", "none"), 3);
    has_fields(&turned("matrix(0, 1, -1, 0, 60, 4)", "translate(3.5px, 1px)"), 3);
    has_fields(&turned("matrix(0, 2, -2, 0, 60, 4)", "none"), 3);
}

/// Vertical and mirrored text, moved onto whole pixels and off them, by itself and by what it's in.
#[test]
fn text_turned_by_quarters_that_moves_draws_what_a_fresh_core_does() {
    let mut drawn = Drawn::new(
        "<style>p { margin: 0; font-size: 30px } .t { transition: transform 1s linear }</style>\
         <div id='a'><p style='writing-mode: vertical-rl'>abc</p></div>\
         <div id='b' style='transform-origin: 0 0'><p id='c'>xyz</p></div>",
    );
    let mirrored = "matrix(-1, 0, 0, 1, 90, 0)";
    for (k, (id, transform)) in [
        ("a", "translate(4px, 1px)"),
        ("a", "translate(4.5px, 1px)"),
        ("a", "translate(4.25px, 1px)"),
        ("a", "translate(7px, 1px)"),
        ("b", mirrored),
        ("c", "translate(2px, 0)"),
        ("c", "translate(3px, 0)"),
        ("c", "translate(3.5px, 0)"),
        ("c", "translate(3.25px, 0)"),
        ("b", "matrix(-1, 0, 0, 1, 90.5, 0)"),
        ("c", "translate(5px, 0)"),
        ("b", "matrix(0, 1, -1, 0, 90, 0)"),
        ("b", "matrix(0, 1, -1, 0, 95, 3)"),
        ("c", "translate(5.5px, 0)"),
        ("b", "translate(1.5px, 0)"),
        ("b", mirrored),
        ("c", "none"),
    ]
    .into_iter()
    .enumerate()
    {
        drawn.set(id, "style", &format!("transform-origin: 0 0; transform: {transform}"));
        drawn.step(&format!("{k}: #{id} set to {transform}"));
    }
    assert!(drawn.patched > 3, "{} patched", drawn.patched);
    // A transition that only moves them takes them off whole pixels, and is drawn one way from start to end.
    drawn.set("a", "class", "t");
    drawn.step("a transition to come");
    drawn.set("a", "style", "transform-origin: 0 0; transform: translate(20px, 9px)");
    drawn.step("starts");
    let letters = drawn.fields();
    for k in 1..=5 {
        drawn.doc.set_time(f64::from(k) * 0.23);
        drawn.step(&format!("at {k}"));
        assert_eq!(drawn.fields(), letters, "at {k}");
    }
}

#[test]
fn text_a_transition_scales_or_turns_draws_from_fields_from_its_first_frame() {
    for (id, class, letters) in [
        // 14 pixels grow to 25 and 30 to 54, and 9 to 16.
        ("a", "on", 8),
        // 30 pixels turned, not 14.
        ("b", "on", 4),
        ("c", "on", 0),
        // 30 pixels to 36; 14 only to 17.
        ("d", "on", 4),
    ] {
        let mut drawn = Drawn::new(PAGE);
        assert_eq!(drawn.fields(), 0);
        drawn.set(id, "class", class);
        drawn.step("starts");
        assert_eq!(drawn.fields(), letters, "#{id} starts");
        for k in 1..=5 {
            drawn.doc.set_time(f64::from(k) * 0.25);
            drawn.step(&format!("#{id} at {k}"));
            assert_eq!(drawn.fields(), letters, "#{id} at {k}");
        }
    }
}

#[test]
fn text_in_transforms_that_change_draws_what_a_fresh_core_does() {
    let mut drawn = Drawn::new(PAGE);
    let mut time = 0.0;
    // Transitions that start, turn back halfway, run out, and go another way than the last.
    for (k, (id, class)) in [
        ("a", "on"),
        ("d", "on"),
        ("a", ""),
        ("d", "far"),
        ("b", "on"),
        ("c", "on"),
        ("d", ""),
        ("b", ""),
        ("d", "far"),
        ("c", ""),
    ]
    .into_iter()
    .enumerate()
    {
        drawn.set(id, "class", class);
        drawn.step(&format!("{k}: #{id} is {class:?}"));
        for at in 1..=[3, 1, 6][k % 3] {
            time += 0.2;
            drawn.doc.set_time(time);
            drawn.step(&format!("{k}: #{id} is {class:?}, {at} later"));
        }
    }
    // Set at once, on boxes no transition moves and inside one that does.
    let still = "transition: none; transform: ";
    for (k, (id, transform)) in [
        ("b", "none"),
        ("b", "translate(3px, 1px)"),
        ("b", "translate(8px, 2px)"),
        ("b", "scale(1)"),
        ("b", "scale(1.2)"),
        ("b", "scale(1.6)"),
        ("b", "scale(1.3) rotate(1deg)"),
        ("b", "rotate(2deg)"),
        ("b", "translate(8px, 2px)"),
        ("e", "translate(2px, 1px)"),
        ("e", "scale(0.6)"),
        ("e", "scale(0.7)"),
        ("e", "rotate(2deg)"),
        ("d", "scale(1.5)"),
        ("e", "scale(0.9)"),
        ("d", "translate(1px, 0px)"),
    ]
    .into_iter()
    .enumerate()
    {
        drawn.set(id, "style", &format!("{still}{transform}"));
        drawn.step(&format!("{k}: #{id} set to {transform}"));
    }
    assert!(drawn.patched > 5, "{} patched", drawn.patched);
}
