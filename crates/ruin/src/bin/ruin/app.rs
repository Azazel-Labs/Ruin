//! What the hosts of the playground's pages (the `ruin` command, and the web build) know of the apps that come with
//! them, whichever pages those are: `samples.rs` has them, and a web build without its samples has none.

use std::sync::Arc;

use ruin::Document;
pub use ruin::gpu::{HostDraw, wgpu};
pub use ruin::paint::cpu::{HostSlot, Image};

/// The document for page `name`: an empty [`Document::new`] for one built all from Rust, with no markup.
pub fn document(name: &str, html: &str) -> Document {
    if html.trim().is_empty() {
        Document::new()
    } else {
        Document::from_html(name, html)
    }
}

/// An app that builds a page's UI from Rust and runs with it, frame by frame.
pub trait App {
    /// Called every frame before the page's update, with the page's time in seconds: handles what the user did
    /// since the last frame, and builds or changes the UI.
    fn frame(&mut self, doc: &mut Document, time: f64);

    /// What the host measured the last frame to cost, in milliseconds: the app's frame and the page's update,
    /// then drawing it, and what the GPU took for the newest frame it timed, where the host times the GPU. Hosts
    /// with no clock in the app's reach call it (the web playground: WebAssembly has none in `std`); an app that
    /// shows its cost can take it, and the rest ignore it.
    #[allow(
        dead_code,
        reason = "the command's own hosts leave apps to their clock; the web build calls it"
    )]
    fn timing(&mut self, _update_ms: f64, _draw_ms: f64, _gpu_ms: Option<f64>) {}

    /// What draws the page's `canvas` elements, if the app draws any: a game's world under its HUD, say. A host
    /// that draws canvases asks once, after mounting the app, and calls it every frame; the app may change the
    /// page for it (drop a still backdrop the canvas now covers). Hosts that don't draw canvases never ask.
    fn canvases(&mut self, _doc: &mut Document) -> Option<Arc<dyn Canvases>> {
        None
    }
}

/// A page's canvases, drawn by an app as a game draws its own view: on the GPU in a pass of its own between
/// Ruin's, and on the CPU, where there's no GPU, as the same pixels. Natively, a host may draw it on a thread of
/// its own.
pub trait Canvases: wgpu::WasmNotSendSync {
    /// Draws `canvas.draw`'s canvas: into its target, inside its scissor, in passes recorded on `encoder`.
    fn draw(&self, canvas: &CanvasDraw<'_>, encoder: &mut wgpu::CommandEncoder);

    /// The same canvas drawn on the CPU, at the page's `time` and `scale` device pixels to a CSS pixel: an image
    /// the size of `slot`'s region, or `None` to leave what's under it.
    fn paint(&self, slot: &HostSlot, time: f64, scale: f32) -> Option<Image>;

    /// The GPU was lost: lets go of what was made on it, and returns whether [`Canvases::draw`] makes it anew.
    fn gpu_lost(&self) -> bool {
        false
    }
}

/// A canvas to draw on the GPU, with what to draw it with.
pub struct CanvasDraw<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub draw: &'a HostDraw<'a>,
    /// The page's time, in seconds.
    pub time: f64,
    /// Device pixels to a CSS pixel.
    pub scale: f32,
}

/// `s` as JSON has it, in quotes.
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
