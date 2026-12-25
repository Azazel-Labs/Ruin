//! Checks 3D views drawn on the GPU against the CPU's: solids, a mesh, models as they are and faded, lines behind them and
//! text, as the camera moves, the view changes size, and views come and go.

use std::ops::RangeInclusive;
use std::sync::Arc;

use ruin::view3d::{Camera, Color, Draw3d, Mesh, Model3d, Px, Stroke, World};
use ruin::{Document, NodeId};

use super::{Compared, compare};
use crate::gpu::Gpu;
use crate::page::Page;
use godot::prelude::*;

const SIZE: (u32, u32) = (720, 420);

const PAGE: &str = r#"<html><head><style>
body { margin: 0; background: #9cc4e4 }
.view { position: absolute; top: 20px; height: 380px; border-radius: 24px }
#big { left: 20px; width: 440px; background: #161b22 }
#small { left: 480px; width: 220px; height: 180px }
</style></head><body><div class="view" id="big"></div><div class="view" id="small"></div></body></html>"#;

/// The pixels in a hundred that may differ by more than 2, and the most the mean may: the two smooth an edge with samples in
/// other places, so only edges may.
const MAY_DIFFER: f64 = 1.8;
const MEAN: f64 = 0.17;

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
        d.stroke(Stroke::px(2.0).color(Color::WHITE).dash(Px(8.0), Px(5.0)))
            .ring([0.0, 0.05, 0.0], World(7.0));
        d.no_stroke()
            .fill(Color::from_hex(0x3090d0).with_alpha(0.6))
            .block([5.5, 1.0, 5.0], [2.0, 2.0, 2.0]);
        d.fill(Color::WHITE).text([-3.5, 4.2, 1.0], "Home", Px(16.0));
    }
}

struct Views {
    page: Page,
    scene: Scene,
    big: NodeId,
    small: NodeId,
    failures: Vec<String>,
}

impl Views {
    fn new() -> Result<Views, String> {
        let page = Page::from_document(Document::from_html("views", PAGE), true);
        let id = |id| page.doc.element_by_id(id).ok_or("no view");
        let (big, small) = (id("big")?, id("small")?);
        Ok(Views {
            scene: Scene::new(),
            big,
            small,
            page,
            failures: Vec::new(),
        })
    }

    fn draw(&mut self, view: NodeId, turn: f32, opacity: f32) {
        let doc = &mut self.page.doc;
        doc.set_camera(view, Camera::orbit([0.0, 1.0, 0.0], turn, 28.0, 21.0).fov_deg(40.0));
        doc.draw3d(view, |d| self.scene.draw(d, opacity));
    }

    /// Draws a frame, in which the GPU should draw as many views as `views` says, and compares it with the CPU's.
    fn check(&mut self, what: &str, views: RangeInclusive<u64>) -> Result<(), String> {
        let drawn = |page: &mut Page| page.gpu().map_or(0, |gpu| gpu.views.drawn);
        let before = drawn(&mut self.page);
        self.page.frame(SIZE, 1.0, 0.0);
        let drawn = drawn(&mut self.page) - before;
        if !views.contains(&drawn) {
            self.failures
                .push(format!("{what}: the GPU drew {drawn} views, not {views:?}"));
        }
        let cpu = self.page.cpu_image(1.0).ok_or("no frame")?;
        let (w, h, pixels) = self.page.gpu().and_then(Gpu::read_root).ok_or("no picture")?;
        let Compared { worst, off, want, .. } = compare(&cpu, (w, h), &pixels);
        let total = f64::from(w * h);
        let differences = want.iter().zip(&pixels).map(|(a, b)| u64::from(a.abs_diff(*b)));
        let mean = differences.sum::<u64>() as f64 / total / 4.0;
        let share = off as f64 * 100.0 / total;
        let same = share <= MAY_DIFFER && mean <= MEAN;
        godot_print!(
            "ruin selftest: 3D views, {what}: {share:.2}% of pixels past 2, mean {mean:.3}, worst {worst}: {}",
            if same { "match" } else { "DIFFER" }
        );
        if !same || super::save_all() {
            let stem = format!("views-{}", what.replace([' ', ','], "-"));
            super::save(&format!("user://ruin-selftest/{stem}-gpu.png"), w, h, &pixels);
            super::save(&format!("user://ruin-selftest/{stem}-cpu.png"), w, h, &want);
        }
        if !same {
            self.failures
                .push(format!("3D views, {what}: {share:.2}% differ, by {mean:.3} on average"));
        }
        Ok(())
    }

    fn run(&mut self) -> Result<(), String> {
        let (big, small) = (self.big, self.small);
        let wait = |page: &mut Page| page.gpu().map_or(Err("no RenderingDevice".to_owned()), Gpu::wait);
        wait(&mut self.page)?;
        // The first views there are start their shaders, so their pictures are the CPU's.
        self.draw(big, 20.0, 1.0);
        self.draw(small, 185.0, 1.0);
        // Whatever the project draws with.
        let doc = &mut self.page.doc;
        if !doc.set_view_samples3d(big, Some(4)) || !doc.set_view_samples3d(small, Some(1)) {
            return Err("no samples".to_owned());
        }
        self.check("while their shaders compile", 0..=0)?;
        wait(&mut self.page)?;
        self.draw(big, 25.0, 1.0);
        self.check("the first one", 1..=1)?;
        self.draw(big, 70.0, 1.0);
        self.draw(small, 200.0, 1.0);
        self.check("a moved camera and a second view", 2..=2)?;
        self.draw(small, 215.0, 0.4);
        self.check("a faded model", 1..=1)?;
        self.page
            .doc
            .set_attr(big, "style", Some("width: 300px; height: 250px"));
        self.check("another size", 1..=1)?;
        self.check("nothing new", 0..=0)?;
        self.page.doc.set_attr(big, "style", Some("display: none"));
        // A view beside one that comes or goes may be drawn again.
        self.check("one gone", 0..=1)?;
        self.page.doc.set_attr(big, "style", None);
        self.draw(big, 120.0, 0.7);
        self.check("and back", 1..=2)
    }
}

/// What went wrong: nothing when it all passed.
pub fn check() -> Vec<String> {
    match Views::new() {
        Ok(mut views) => {
            if let Err(e) = views.run() {
                views.failures.push(format!("3D views: {e}"));
            }
            views.failures
        }
        Err(e) => vec![format!("3D views: {e}")],
    }
}
