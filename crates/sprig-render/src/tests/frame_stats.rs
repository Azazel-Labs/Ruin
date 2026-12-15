use super::*;

const STACKED: &str = r#"<html><head><style>
    body { margin: 0; background: white }
    #a { position: absolute; left: 10px; top: 10px; width: 50px; height: 40px; background: red }
    #b { position: absolute; left: 30px; top: 20px; width: 50px; height: 40px; background: blue }
    #c { position: absolute; left: 100px; top: 0; width: 60px; height: 60px; overflow: hidden; border-radius: 8px }
    #c div { width: 200px; height: 200px; background: green }
    #d { position: absolute; left: 0; top: 70px; width: 30px; height: 20px; background: black; opacity: 0 }
    </style></head><body><div id="a"></div><div id="b"></div><div id="c"><div></div></div><div id="d"></div>
    </body></html>"#;

fn prepared(html: &str) -> RenderCore {
    let mut doc = Document::from_html("stats.html", html);
    let frame = doc.frame(Viewport {
        width: 200.0,
        height: 100.0,
        auto_height: false,
    });
    let mut core = RenderCore::new(4096);
    core.prepare(&frame.display_list, doc.engine_mut());
    core
}

#[test]
fn frame_stats_count_the_fragments_each_quad_shades_in_its_clips() {
    let core = prepared(STACKED);
    let s = core.frame_stats();
    assert_eq!(s.pixels, 200 * 100);
    assert_eq!(s.render_passes, 1);
    assert!(s.draws >= 1);
    // The canvas, both boxes, and the green box cut to its 60 by 60 clip; the faded-out box shades nothing.
    let want = 200 * 100 + 50 * 40 + 50 * 40 + 60 * 60;
    assert_eq!(s.fragments, want, "{s}");
    assert_eq!(s.kinds[FILL as usize].fragments, want);
    assert_eq!(s.passes.len(), 1);
    assert_eq!(s.passes[0].fragments, want);
    // Only the green box is drawn in a clip.
    assert_eq!(s.clip_tests, 60 * 60, "{s}");
    assert!((s.overdraw() - want as f64 / 20_000.0).abs() < 1e-9);
    assert!(s.to_string().contains("fill"));
}

#[test]
fn overdraw_counts_each_pixels_fragments() {
    let core = prepared(STACKED);
    let map = core.overdraw();
    assert_eq!(map.size, (200, 100));
    let at = |x: usize, y: usize| map.counts[y * 200 + x];
    assert_eq!(at(5, 5), 1);
    assert_eq!(at(35, 25), 3);
    assert_eq!(at(130, 30), 2);
    assert_eq!(at(170, 30), 1);
    assert_eq!(at(10, 80), 1);
    assert_eq!(map.max(), 3);
    let total: u64 = map.counts.iter().map(|&n| u64::from(n)).sum();
    assert_eq!(total, core.frame_stats().fragments);
    let heat = map.heat_map();
    assert_eq!(heat.len(), 200 * 100 * 4);
    assert_ne!(heat[..4], heat[(25 * 200 + 35) * 4..][..4]);
}

#[test]
fn layers_count_their_own_pass_and_composite() {
    let core = prepared(
        r#"<html><head><style>
        body { margin: 0 }
        #l { position: absolute; left: 20px; top: 20px; width: 40px; height: 30px; opacity: 0.5; isolation: isolate }
        #l div { width: 40px; height: 30px; background: red }
        </style></head><body><div id="l"><div></div></div></body></html>"#,
    );
    let s = core.frame_stats();
    // The layer's texture, then the frame: the box into the layer, and the layer composited.
    assert_eq!(s.render_passes, 2, "{s}");
    assert_eq!(s.passes.len(), 2);
    assert_eq!(s.layer_pixels, 40 * 30);
    assert_eq!(s.kinds[LAYER as usize].fragments, 40 * 30);
    assert_eq!(s.kinds[FILL as usize].fragments, 40 * 30);
    let map = core.overdraw();
    assert_eq!(map.counts[30 * 200 + 30], 2);
    assert_eq!(map.counts[5 * 200 + 5], 0);
}
