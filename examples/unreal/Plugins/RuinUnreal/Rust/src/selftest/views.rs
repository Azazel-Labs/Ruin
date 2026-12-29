//! 3D views drawn by the graphics card: solids, a mesh, models as they are and faded, lines behind them and text, as the
//! camera moves, a view changes size, and views come and go.

use std::ops::RangeInclusive;
use std::sync::Arc;

use ruin::NodeId;
use ruin::view3d::{Camera, Color, Draw3d, Mesh, Model3d, Px, Stroke, World};

use super::*;

const PAGE: &str = r#"<html><head><style>
body { margin: 0; background: #9cc4e4 }
.view { position: absolute; top: 20px; height: 380px; border-radius: 24px }
#big { left: 20px; width: 440px; background: #161b22 }
#small { left: 480px; width: 220px; height: 180px }
.glass { position: absolute; left: 150px; top: 300px; width: 90px; height: 70px; backdrop-filter: invert(1) }
</style></head><body><div class="view" id="big"></div><div class="view" id="small"></div><div class="glass"></div></body></html>"#;

const VIEW: Viewport = Viewport {
    width: 720.0,
    height: 420.0,
    auto_height: false,
};

/// The share of pixels that may be off by more than rounding, and the most a pixel may be off on average: the CPU and
/// the graphics card smooth an edge with samples in other places, so only edges may, by as much as in Godot's selftest,
/// which draws the same houses.
const MAY_DIFFER: f64 = 0.018;
const MEAN: f64 = 0.34;
/// The mean when both views are smoothed. With one sample a pixel the CPU and the graphics card test the same point, so a
/// view's edges are alike; with four, the CPU's are in a square and the card's aren't. The small view has one sample in every
/// frame but this, which came to 0.37.
const MEAN_BOTH: f64 = 0.4;

struct Scene {
    house: Model3d,
    ground: Arc<Mesh>,
}

impl Scene {
    fn new() -> Scene {
        let house = Model3d::record(|d| {
            d.no_stroke()
                .fill(Color::from_hex(0xd8c8a8))
                .block([0.0, 0.9, 0.0], [3.0, 1.8, 2.2]);
            d.stroke(Stroke::px(1.5).color(Color::from_hex(0x302820)))
                .fill(Color::from_hex(0xb4553c))
                .block([0.0, 2.4, 0.0], [3.5, 1.2, 2.6])
                .taper(1.0);
            d.no_stroke()
                .fill(Color::from_hex(0x70b050))
                .sphere([2.6, 1.6, 0.4], World(0.9));
            d.capsule([2.6, 0.0, 0.4], [2.6, 1.2, 0.4], World(0.2));
            // A flag, whose indices are in one buffer with the outlines'.
            let corners = vec![[0.0, 3.0, 0.0], [0.0, 4.4, 0.0], [1.6, 3.7, 0.0]];
            d.fill(Color::from_hex(0xf0c040))
                .mesh(&Arc::new(Mesh::new(corners, vec![[0, 1, 2]]).matte()));
        });
        let corners = [[-9.0, 0.0, -9.0], [9.0, 0.0, -9.0], [9.0, 0.0, 9.0], [-9.0, 0.0, 9.0]];
        let ground = Mesh::new(corners.to_vec(), vec![[0, 2, 1], [0, 3, 2]]).matte();
        Scene {
            house,
            ground: Arc::new(ground),
        }
    }

    /// Two houses on their ground, one at `opacity`, and what's drawn over them.
    fn draw(&self, d: &mut Draw3d<'_>, opacity: f32) {
        d.no_stroke().fill(Color::from_hex(0x508030)).mesh(&self.ground);
        // Before the houses' outlines, and the other lines after them.
        d.stroke(Stroke::px(2.0).color(Color::WHITE).dash(Px(8.0), Px(5.0)))
            .ring([0.0, 0.05, 0.0], World(7.0));
        d.no_stroke();
        d.model(&self.house)
            .at([-3.5, 0.0, 1.0])
            .turn([0.0, 1.0, 0.0], 30.0)
            .fade(opacity);
        d.model(&self.house)
            .at([2.0, 0.0, -3.0])
            .turn([0.0, 1.0, 0.0], 110.0)
            .stretch([1.0, 1.3, 0.8]);
        d.fill(Color::from_hex(0x6ca8ff)).sphere([1.0, 0.9, 4.0], World(0.9));
        // Fainter where the houses hide it.
        d.stroke(Stroke::px(3.0).color(Color::from_hex(0xff3020)))
            .segment([-7.0, 1.0, -5.0], [7.0, 1.0, 4.0]);
        // Inside a house, where it isn't dashed.
        d.segment([-4.7, 1.0, 1.0], [-2.3, 1.0, 1.0]);
        d.no_stroke()
            .fill(Color::from_hex(0x3090d0).with_alpha(0.6))
            .block([5.5, 1.0, 5.0], [2.0, 2.0, 2.0]);
        d.fill(Color::WHITE).text([-3.5, 4.2, 1.0], "Home", Px(16.0));
    }
}

struct Views<'a, B> {
    base: &'a B,
    slot: i32,
    doc: Document,
    surface: Surface,
    scene: Scene,
    out: Vec<Outcome>,
}

impl<B: ViewBase> Views<'_, B> {
    fn draw(&mut self, view: NodeId, turn: f32, opacity: f32) {
        let camera = Camera::orbit([0.0, 1.0, 0.0], turn, 28.0, 21.0).fov_deg(40.0);
        self.doc.set_camera3d(view, camera);
        self.doc.draw3d(view, |d| self.scene.draw(d, opacity));
    }

    /// Draws a frame, in which the graphics card should draw as many views as `views` says, and compares it with the CPU's.
    fn check(&mut self, name: &str, views: RangeInclusive<u32>) {
        self.check_within(name, views, MEAN);
    }

    fn check_within(&mut self, name: &str, views: RangeInclusive<u32>, mean: f64) {
        let name = format!("views-{name}");
        let before = self.base.views_drawn(self.slot);
        let mut outcome = frame(self.base, self.slot, &name, &mut self.doc, &mut self.surface, VIEW, 1.0);
        outcome.within = Some((MAY_DIFFER, mean));
        self.out.push(outcome);
        let drawn = self.base.views_drawn(self.slot) - before;
        if !views.contains(&drawn) {
            self.out
                .push(failure(&format!("{name}: {drawn} views drawn, not {views:?}")));
        }
    }
}

pub fn run(base: &impl ViewBase, slot: i32) -> Vec<Outcome> {
    let doc = Document::from_html("views.html", PAGE);
    let (Some(big), Some(small)) = (doc.element_by_id("big"), doc.element_by_id("small")) else {
        return vec![failure("views")];
    };
    let mut views = Views {
        base,
        slot,
        doc,
        surface: Surface::new(),
        scene: Scene::new(),
        out: Vec::new(),
    };
    views.draw(big, 20.0, 1.0);
    // Whatever pages are drawn with.
    if views.doc.set_view_samples3d(big, Some(4)).failed() {
        views.out.push(failure("views: samples"));
    }
    views.check("first", 1..=1);
    views.draw(big, 70.0, 1.0);
    views.draw(small, 200.0, 1.0);
    views.doc.set_view_samples3d(small, Some(1));
    views.check("moved-and-second", 2..=2);
    views.draw(small, 215.0, 0.4);
    views.check("faded", 1..=1);
    views
        .doc
        .set_attr(big, "style", Some("width: 300px; height: 250px; opacity: 0.8"));
    views.check("smaller-in-a-layer", 1..=1);
    views.check("same", 0..=0);
    views.doc.set_attr(big, "style", Some("display: none"));
    // A view beside one that comes or goes may be drawn again.
    views.check("one-gone", 0..=1);
    views.doc.set_attr(big, "style", None);
    views.draw(big, 120.0, 0.7);
    views.check("back", 1..=2);
    // Neither moves nor changes size, but its picture is drawn into another way.
    views.doc.set_view_samples3d(small, Some(4));
    views.check_within("more-samples", 1..=2, MEAN_BOTH);
    views.doc.set_view_samples3d(small, Some(1));
    views.check("fewer-samples", 1..=2);
    base.release_slot(slot);
    views.out
}
