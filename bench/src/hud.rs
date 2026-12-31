//! The game HUD sample (`examples/rust/hud_demo.rs`), the app the playground runs, built in as the playground
//! builds it: the scene runs it at its ×16 stress level, its frame before each update as a host calls it.

use std::sync::Arc;

use ruin::{Document, Input, Pointer, User};
use ruin_paint::cpu::{HostSlot, Image};
use ruin_wgpu::{HostDraw, wgpu};

#[path = "../../examples/rust/hud_demo.rs"]
#[allow(
    dead_code,
    reason = "the sample is the playground's: the bench uses what a host does"
)]
mod hud_demo;

/// What the playground calls an app's hooks by (`crates/ruin/src/bin/ruin/samples.rs`): the sample implements it.
pub trait App {
    fn frame(&mut self, doc: &mut Document, time: f64);
    #[allow(
        dead_code,
        reason = "the playground's web build calls it; the bench leaves the app to its clock"
    )]
    fn timing(&mut self, _update_ms: f64, _draw_ms: f64, _gpu_ms: Option<f64>) {}
    /// What draws the page's canvases: the HUD's world, which the bench asks for as a host that draws them does,
    /// for the page to be the one such a host shows. The bench times the page, so it doesn't draw them.
    fn canvases(&mut self, _doc: &mut Document) -> Option<Arc<dyn Canvases>> {
        None
    }
}

/// What draws a sample's canvases, as the playground has it (`crates/ruin/src/bin/ruin/samples.rs`).
#[allow(dead_code, reason = "the sample draws with it; the bench draws no canvases")]
pub trait Canvases: Send + Sync {
    fn draw(&self, canvas: &CanvasDraw<'_>, encoder: &mut wgpu::CommandEncoder);
    fn paint(&self, slot: &HostSlot, time: f64, scale: f32) -> Option<Image>;
    /// Given here, as the sample of a release before 0.219 doesn't have it.
    fn gpu_lost(&self) -> bool {
        false
    }
}

/// A canvas to draw on the GPU, as the playground has it.
#[allow(dead_code, reason = "the sample draws with it; the bench draws no canvases")]
pub struct CanvasDraw<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub draw: &'a HostDraw<'a>,
    pub time: f64,
    pub scale: f32,
}

/// The HUD's page, a game's screen: what it's laid out in.
pub const SIZE: (f32, f32) = (1280.0, 720.0);

/// The HUD's app on `doc`, as a host that draws its canvases mounts it.
pub fn mount(doc: &mut Document) -> Box<dyn App> {
    let mut app: Box<dyn App> = Box::new(hud_demo::HudDemo::new(doc));
    drop(app.canvases(doc));
    app
}

/// Clicks the HUD's ×16 button, as the user does, for the app to read in its next frame. False if it isn't
/// laid out yet.
pub fn click_x16(doc: &mut Document) -> bool {
    let Some(button) = doc.element_by_id("x16") else {
        return false;
    };
    let Some(r) = doc.element_rect(button) else {
        return false;
    };
    let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    doc.input(User::FIRST, Input::PointerMove(pointer));
    doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer,
            button: ruin::Button::Primary,
        },
    );
    doc.input(
        User::FIRST,
        Input::PointerUp {
            pointer,
            button: ruin::Button::Primary,
        },
    );
    true
}
