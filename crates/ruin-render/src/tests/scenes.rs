//! 3D scenes turning: each step sorts and draws the scene again, written over what it drew, and the core patches it.

use super::*;

const VIEW: Viewport = Viewport {
    width: 420.0,
    height: 260.0,
    auto_height: false,
};

fn page(body: &str, style: &str) -> String {
    format!(
        r#"<html><head><style>
body {{ margin: 0; background: #f4f0e8; font-size: 13px; color: #223 }}
.stage {{ position: absolute; width: 200px; height: 200px; perspective: 500px }}
.scene {{ position: absolute; left: 40px; top: 40px; width: 120px; height: 120px; transform-style: preserve-3d }}
.plane {{ position: absolute; inset: 0; border: 3px solid #234; border-radius: 10px; padding: 6px }}
.a {{ background: linear-gradient(135deg, #c33c, #fd5c) }}
.b {{ background: linear-gradient(45deg, #36cc, #3a6c) }}
.c {{ background: #a3cc }}
{style}
</style></head><body>{body}</body></html>"#
    )
}

fn faces() -> String {
    [
        "translateZ(60px)",
        "rotateY(180deg) translateZ(60px)",
        "rotateY(90deg) translateZ(60px)",
        "rotateY(-90deg) translateZ(60px)",
        "rotateX(90deg) translateZ(60px)",
        "rotateX(-90deg) translateZ(60px)",
    ]
    .iter()
    .enumerate()
    .map(|(k, t)| {
        let class = ["a", "b", "c"][k % 3];
        format!(r#"<div class="plane {class}" style="transform: {t}">{k}</div>"#)
    })
    .collect()
}

/// Turns the scene `html` draws by its animation for `steps` steps, patching or splicing a core each step: each
/// draws what a fresh core does. What the core did each step.
fn turn(html: &str, steps: u32) -> Vec<RenderUpdate> {
    let mut doc = Document::from_html("scene.html", html);
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let (mut replay, mut atlas) = (Replay::default(), AtlasReplay::default());
    core.prepare(&list, doc.engine_mut());
    atlas.apply(&core);
    replay.apply(&mut core, "first");
    let mut updates = Vec::new();
    for k in 1..=steps {
        doc.set_time(f64::from(k) * 0.23);
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        match &damage {
            Damage::Paint(ranges) => {
                list.patch_scaled(&frame.display_list, ranges, 1.0);
                core.patch(&list, ranges, doc.engine_mut());
            }
            Damage::Splice(edit) => {
                list.splice_scaled(&frame.display_list, edit, 1.0);
                core.splice(&list, edit, doc.engine_mut());
            }
            other => panic!("step {k}: {other:?}"),
        }
        doc.give_back_damage(damage);
        assert_eq!(list, frame.display_list, "step {k}");
        atlas.apply(&core);
        replay.apply(&mut core, &format!("step {k}"));
        let mut fresh = RenderCore::new(8192);
        let mut fresh_atlas = AtlasReplay::default();
        fresh.prepare(&list, doc.engine_mut());
        fresh_atlas.apply(&fresh);
        fresh.clear_writes();
        assert!(
            drawn_with(&core, Some(&atlas)) == drawn_with(&fresh, Some(&fresh_atlas)),
            "step {k} isn't what a fresh core draws"
        );
        updates.push(core.last_update());
    }
    updates
}

const TURN: &str = ".scene { animation: turn 4s linear infinite }
    @keyframes turn { from { transform: rotateX(-25deg) rotateY(0deg) } to { transform: rotateX(-25deg) rotateY(360deg) } }";

/// A cube turning: its faces change order every few steps, each step patching their places (its own box, which
/// draws nothing, takes none whichever order it sorts in).
#[test]
fn a_turning_cube_patches_each_step() {
    let cube = page(
        &format!(r#"<div class="stage"><div class="scene">{}</div></div>"#, faces()),
        TURN,
    );
    for (k, u) in turn(&cube, 16).iter().enumerate() {
        assert_eq!((u.path, u.fallback), (RenderPath::Patch, None), "step {}", k + 1);
    }
}

/// Three planes passing through each other, turning: their cuts change each step, clips holding the pieces'
/// projections, and are patched over the old.
#[test]
fn crossing_planes_turning_patch_their_cuts() {
    let crossing = page(
        r#"<div class="stage"><div class="scene"><div class="plane a" style="transform: rotateY(40deg)">1</div>
        <div class="plane b" style="transform: rotateY(-40deg)">2</div>
        <div class="plane c" style="transform: rotateX(60deg)">3</div></div></div>"#,
        TURN,
    );
    for (k, u) in turn(&crossing, 16).iter().enumerate() {
        assert_eq!((u.path, u.fallback), (RenderPath::Patch, None), "step {}", k + 1);
    }
}

/// A cube turning in a scrolling list's row: drawn again in its run in the row each step, and patched.
#[test]
fn a_turning_cube_in_a_scrolling_list_patches_each_step() {
    let rows: String = (0..12).map(|k| format!("<p>Row {k}</p>")).collect();
    let cube = page(
        &format!(
            r#"<div class="list"><p>Above</p><div class="row"><div class="stage"><div class="scene">{}</div></div></div>{rows}</div>"#,
            faces()
        ),
        &format!(
            ".list {{ width: 300px; height: 240px; overflow-y: scroll }} .row {{ position: relative; height: 200px }} {TURN}"
        ),
    );
    for (k, u) in turn(&cube, 16).iter().enumerate() {
        assert_eq!((u.path, u.fallback), (RenderPath::Patch, None), "step {}", k + 1);
    }
}

/// A card flipping, each face hidden while it's turned away and holding text: the step a face turns into or out of
/// view builds again (its text draws from glyph fields only while seen in perspective), and the rest patch.
#[test]
fn a_flipping_card_draws_its_text_as_a_fresh_core_does() {
    let card = page(
        r#"<div class="stage"><div class="card"><div class="plane a face">Ember<br>Attack 7</div>
        <div class="plane b face back">Tide<br>Cost 2</div></div></div>"#,
        ".card { position: absolute; left: 40px; top: 40px; width: 120px; height: 120px; perspective: 400px }
        .face { backface-visibility: hidden; animation: flip 4s linear infinite }
        .back { animation-name: flip-back }
        @keyframes flip { from { transform: rotateY(0deg) } to { transform: rotateY(360deg) } }
        @keyframes flip-back { from { transform: rotateY(-180deg) } to { transform: rotateY(180deg) } }",
    );
    let updates = turn(&card, 20);
    assert!(
        updates
            .iter()
            .all(|u| u.fallback.is_none() || u.fallback == Some(RenderFallback::TransformChanged))
    );
    assert!(updates.iter().any(|u| u.fallback.is_some()), "{updates:?}");
    assert!(
        updates
            .iter()
            .filter(|u| (u.path, u.fallback) == (RenderPath::Patch, None))
            .count()
            > 10,
        "{updates:?}"
    );
}
