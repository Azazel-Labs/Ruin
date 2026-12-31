
use super::*;
use crate::document::{Rect, Viewport};

#[test]
fn a_number_stands_under_its_color() {
    let mut panel = Document::from_html("p.html", "<body><div id=panel></div></body>");
    let root = panel.element_by_id("panel").unwrap();
    let mut ui = Ui::mount(&mut panel, root).unwrap();
    panel.set_built_in_stylesheet("ruin-reflector", crate::reflector::STYLE);
    counts(&mut ui, &mut panel, root);
    ui.update(&mut panel);
    panel.update(Viewport {
        width: 400.0,
        height: 100.0,
        auto_height: false,
    });
    let rects = |class: &str| -> Vec<Rect> {
        let tree = panel.tree();
        let has = |n: &NodeId| {
            panel
                .attr(*n, "class")
                .unwrap_or_default()
                .split(' ')
                .any(|c| c == class)
        };
        let nodes = tree.descendants(tree.root()).filter(has);
        nodes.map(|n| panel.element_rect(n).expect("it's shown")).collect()
    };
    let bar = rects("rf-legend-bar")[0];
    let mut ticks = rects("rf-tick");
    assert_eq!(ticks.len(), 6);
    for (tick, n) in ticks.iter_mut().zip([1, 2, 4, 8, 16]) {
        // Laid out from its place, and moved back by half its width by its transform.
        tick.x -= tick.w / 2.0;
        let (middle, color) = (tick.x + tick.w / 2.0, bar.x + bar.w * of_count(n));
        assert!((middle - color).abs() < 1.5, "{n}: {middle} for {color}");
    }
    // The last stays within it, and nothing runs into it.
    assert!((ticks[5].x + ticks[5].w - bar.x - bar.w).abs() < 1.5);
    assert!(ticks.windows(2).all(|t| t[0].x + t[0].w < t[1].x), "{ticks:?}");
}

#[test]
fn a_costlier_step_is_hotter_up_to_30_percent() {
    assert_eq!(
        (share_color(0.0), share_color(0.3), share_color(1.0)),
        ("#000000".into(), "#ffffff".into(), "#ffffff".into())
    );
    assert!((1..=30).all(|p| of_share(f64::from(p) / 100.0) > of_share(f64::from(p - 1) / 100.0)));
}
