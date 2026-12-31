//! The scale under a picture or a track whose colors stand for an amount: the colors, with numbers where they are.

use std::fmt::Write;

use crate::document::{Document, NodeId};
use crate::paint::heat::{HEAT, heat};
use crate::render::heat::of_count;
use crate::widgets::{Ui, ui};

/// The share of the painting that's as hot as it gets. One step with more than this is what to look at.
const HOT: f64 = 0.3;

/// Where a share of the painting (from 0 to 1) is on the scale. Most steps take little, so the low shares get more of it.
pub(super) fn of_share(share: f64) -> f32 {
    (share.max(0.0) / HOT).powf(0.4).min(1.0) as f32
}

/// The color of a share of the painting, for CSS.
pub(super) fn share_color(share: f64) -> String {
    let [r, g, b] = heat(of_share(share));
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Mounts the scale of shares of the painting.
pub(super) fn shares(ui: &mut Ui, panel: &mut Document, root: NodeId) {
    let ticks = [(0.005, "0.5%"), (0.03, "3%"), (0.1, "10%"), (HOT, "30% or more")];
    let ticks = ticks.map(|(share, words)| (of_share(share), words));
    mount(ui, panel, root, "Of the painting", &ticks);
}

/// Mounts the scale of how many times a pixel is painted.
pub(super) fn counts(ui: &mut Ui, panel: &mut Document, root: NodeId) {
    let ticks = [(1, "1"), (2, "2"), (4, "4"), (8, "8"), (16, "16"), (32, "32 or more")];
    let ticks = ticks.map(|(n, words)| (of_count(n), words));
    mount(ui, panel, root, "Times painted", &ticks);
}

fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId, title: &str, ticks: &[(f32, &str)]) {
    let mut colors = String::from("background: linear-gradient(to right");
    for [r, g, b] in HEAT {
        _ = write!(colors, ", #{r:02x}{g:02x}{b:02x}");
    }
    colors.push(')');
    let title = title.to_owned();
    ui! { ui, panel, root;
        legend @ div.rf-legend {
            div.rf-legend-title { text("{title}") }
        }
    }
    let root = legend;
    ui! { ui, panel, root;
        scale @ div.rf-legend-scale {
            div.rf-legend-bar(style = colors.clone()) {}
        }
    }
    for &(at, words) in ticks {
        let (root, words) = (scale, words.to_owned());
        // The last stands left of its place, to stay in the panel.
        let place = match at < 1.0 {
            true => format!("left: {:.2}%", 100.0 * at),
            false => "right: 0".to_owned(),
        };
        ui! { ui, panel, root;
            div.rf-tick(class:end = at >= 1.0, style = place.clone()) { text("{words}") }
        }
    }
}

#[cfg(test)]
mod tests {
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
}
