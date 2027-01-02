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
mod tests;
