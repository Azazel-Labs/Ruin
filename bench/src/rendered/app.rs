use std::fmt::Write as _;

use egui::{Color32, FontId, Pos2, Rect, Shape, Stroke, pos2, vec2};
use ruin::{Damage, Document, NodeId, Viewport};

use super::gpu::{Device, Target};
use crate::compat;
use crate::scenes::{
    ARC_RADIUS, ARC_WIDTH, SPINNER, SPINNER_COLUMNS, SPINNER_GAP, SPINNER_JSON, SPINNERS, spinner, spinner_center,
};

pub(super) const COUNT: usize = 128;
pub(super) const COLS: usize = 8;
pub(super) const ROWS: usize = 10_000;
pub(super) const HEIGHT: f32 = 720.0;
const BG: Color32 = Color32::from_rgb(244, 245, 247);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scene {
    Idle,
    Redraw,
    Hover,
    Counter,
    Column,
    Numbers,
    Scroll,
    Resize,
    /// A grid of Lottie spinners, all turning.
    Spinners,
    /// One photo across the whole window.
    Photo,
    /// A window full of photos' thumbnails.
    Thumbnails,
    /// A window full of pictures about as small as any that have a texture each.
    Covers,
}

impl Scene {
    pub const ALL: [Self; 12] = [
        Self::Idle,
        Self::Redraw,
        Self::Hover,
        Self::Counter,
        Self::Column,
        Self::Numbers,
        Self::Scroll,
        Self::Resize,
        Self::Spinners,
        Self::Photo,
        Self::Thumbnails,
        Self::Covers,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Redraw => "redraw",
            Self::Hover => "hover",
            Self::Counter => "counter",
            Self::Column => "column",
            Self::Numbers => "numbers",
            Self::Scroll => "scroll",
            Self::Resize => "resize",
            Self::Spinners => "spinners",
            Self::Photo => "photo",
            Self::Thumbnails => "thumbnails",
            Self::Covers => "covers",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Redraw => "Redraw",
            Self::Hover => "Hover",
            Self::Counter => "One number",
            Self::Column => "One column of 16 numbers",
            Self::Numbers => "All 128 numbers",
            Self::Scroll => "Scroll",
            Self::Resize => "Resize",
            Self::Spinners => "Spinners",
            Self::Photo => "One photo",
            Self::Thumbnails => "Thumbnails",
            Self::Covers => "Covers",
        }
    }
    /// The pictures it's made of, in a window of `scale` device pixels per CSS pixel; `None` for a scene without any.
    pub(super) fn pictures(self, scale: f32) -> Option<Pictures> {
        let (size, file) = match self {
            Self::Photo => ((1280.0, HEIGHT), (2560, 1440)),
            Self::Thumbnails => ((120.0, 90.0), (480, 360)),
            Self::Covers => ((COVER as f32 / scale, COVER as f32 / scale), (COVER, COVER)),
            _ => return None,
        };
        let (across, down) = ((1280.0 / size.0).floor(), (HEIGHT / size.1).ceil());
        Some(Pictures {
            count: (across * down) as usize,
            size,
            file,
        })
    }
    pub(super) fn width(self, frame: usize) -> f32 {
        if self == Self::Resize && frame.is_multiple_of(2) {
            960.0
        } else {
            1280.0
        }
    }
}

/// A cover's side in device pixels, whatever the scale: past 64 a side, a picture has a texture of its own rather than a
/// place on the sheet of icons.
const COVER: u32 = 66;

/// The pictures that fill a scene's window, each from a file of its own.
#[derive(Clone, Copy)]
pub(super) struct Pictures {
    pub count: usize,
    /// Each one's size on the page, in CSS pixels.
    size: (f32, f32),
    /// Each file's, in its own pixels.
    file: (u32, u32),
}

/// Picture `k`: colors that change slowly across it, with grain over them as a photo has, so that a graphics card can't
/// compress it to nothing.
#[cfg(ruin_pictures)]
fn picture(k: usize, (w, h): (u32, u32)) -> std::sync::Arc<ruin::image::Image> {
    let mut grain = 0x9e37_79b9_u32 ^ k as u32;
    let mut pixels = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        for x in 0..w {
            grain ^= grain << 13;
            grain ^= grain >> 17;
            grain ^= grain << 5;
            let hue = k as u32 * 37 % 128;
            let slow = [x * 160 / w + hue / 2, y * 160 / h + 32, 160 - hue];
            let [r, g, b] = slow.map(|c| (c + (grain & 15)) as u8);
            pixels.extend_from_slice(&[r, g, b, 255]);
        }
    }
    std::sync::Arc::new(ruin::image::Image::from_premultiplied_rgba8(w, h, pixels).expect("a picture's pixels"))
}

/// Where frame `frame` is in time: the spinners turn once a second at 60 frames a second.
pub(super) fn seconds(frame: usize) -> f64 {
    frame as f64 / 60.0
}

/// The spinner at `frame`: its arc's start angle, sweep in turns and dot radius (see [`spinner`]).
pub(super) fn spinner_at(frame: usize) -> (f32, f32, f32) {
    spinner(seconds(frame))
}

pub(super) fn labels() -> Vec<String> {
    (0..COUNT).map(|i| format!("Item {i:03}")).collect()
}
/// The same 128 buttons in all three scenes. Only the labels that change get formatted.
pub(super) fn numbers(scene: Scene, labels: &mut [String], frame: usize, mut change: impl FnMut(usize, &mut String)) {
    let (end, step) = match scene {
        Scene::Counter => (1, 1),
        Scene::Column => (COUNT, COLS),
        Scene::Numbers => (COUNT, 1),
        _ => return,
    };
    for i in (0..end).step_by(step) {
        let text = &mut labels[i];
        text.clear();
        write!(text, "{:06}", (i * 7919 + frame * 104729) % 1_000_000).unwrap();
        change(i, text);
    }
}

#[test]
fn only_the_expected_button_labels_change() {
    for (scene, count) in [(Scene::Counter, 1), (Scene::Column, 16), (Scene::Numbers, 128)] {
        let mut grid = labels();
        for frame in 0..3 {
            let before = grid.clone();
            let mut updates = 0;
            numbers(scene, &mut grid, frame, |_, _| updates += 1);
            assert_eq!(updates, count);
            for (i, text) in grid.iter().enumerate() {
                let changed = count == 128 || i == 0 || (count == 16 && i % 8 == 0);
                assert_eq!(text != &before[i], changed);
                if changed {
                    assert_eq!(text.len(), 6);
                    assert!(text.bytes().all(|b| b.is_ascii_digit()));
                }
            }
        }
    }
}

fn viewport(width: f32) -> Viewport {
    Viewport {
        width,
        height: HEIGHT,
        auto_height: false,
    }
}
pub(super) fn pixels(width: f32, scale: f32) -> [u32; 2] {
    [(width * scale) as u32, (HEIGHT * scale) as u32]
}

pub(super) struct RuinApp {
    scene: Scene,
    scale: f32,
    width: f32,
    doc: Document,
    buttons: Vec<NodeId>,
    labels: Vec<String>,
    #[cfg(ruin_virtual_list)]
    list: Option<ruin::VirtualList>,
    #[cfg_attr(not(ruin_virtual_list), allow(dead_code))]
    scroller: NodeId,
    damage: Damage,
    scaled: compat::Scaled,
    hover: compat::Hover,
    #[cfg_attr(not(ruin_virtual_list), allow(dead_code))]
    row_text: String,
    cpu: compat::Cpu,
    gpu: Option<(ruin_wgpu::Renderer, Target)>,
}

/// The scene's page, for a window of `scale` device pixels per CSS pixel.
fn page(scene: Scene, scale: f32) -> String {
    let mut html = String::from(
        r#"<style>
body{margin:0;padding:16px;min-height:100vh;box-sizing:border-box;background:#f4f5f7;color:#1c2030;font-family:Inter;font-size:14px}
#grid{display:grid;grid-template-columns:repeat(8,1fr);gap:6px}
button{width:100%;height:30px;box-sizing:border-box;min-width:0;padding:0;text-align:center;color:#1c2030;background:#fff;border:1px solid #dde0e8;border-radius:4px;transition:none;font-family:Inter;font-size:14px;font-weight:400;font-style:normal;line-height:normal}
button:hover{background:#dce6fa}
#list{height:660px;overflow-y:scroll}
.row{height:30px;line-height:30px}
</style><body>"#,
    );
    let labels = labels();
    if scene == Scene::Scroll {
        html.push_str("<div id=\"list\"><div class=\"row\"><span>Row</span></div></div>");
    } else if scene == Scene::Spinners {
        // The page's padding is the gap, so spinner k is at `spinner_center(k)`.
        write!(
            html,
            "<style>body{{padding:{SPINNER_GAP}px}} #spinners{{display:grid;grid-template-columns:repeat({SPINNER_COLUMNS},{SPINNER}px);gap:{SPINNER_GAP}px}} lottie{{width:{SPINNER}px;height:{SPINNER}px}}</style><div id=\"spinners\">"
        )
        .unwrap();
        for _ in 0..SPINNERS {
            html.push_str(r#"<lottie src="spinner.json" loop></lottie>"#);
        }
        html.push_str("</div>");
    } else if let Some(Pictures { count, size, .. }) = scene.pictures(scale) {
        write!(
            html,
            "<style>body{{padding:0}} #pictures{{display:flex;flex-wrap:wrap}} img{{width:{}px;height:{}px}}</style><div id=\"pictures\">",
            size.0, size.1
        )
        .unwrap();
        for k in 0..count {
            write!(html, r#"<img src="picture-{k}">"#).unwrap();
        }
        html.push_str("</div>");
    } else {
        html.push_str("<div id=\"grid\">");
        for (i, text) in labels.iter().enumerate() {
            write!(html, "<button id=\"b{i}\">{text}</button>").unwrap();
        }
        html.push_str("</div>");
    }
    html.push_str("</body>");
    html
}

/// The scene's document, with the spinner or the pictures it names.
fn open(scene: Scene, scale: f32) -> Result<Document, String> {
    let mut doc = Document::from_html("rendered-bench.html", &page(scene, scale));
    if scene == Scene::Spinners {
        compat::set_animation(&mut doc, "spinner.json", SPINNER_JSON)?;
    }
    #[cfg(ruin_pictures)]
    if let Some(pictures) = scene.pictures(scale) {
        for k in 0..pictures.count {
            doc.set_image(&format!("picture-{k}"), picture(k, pictures.file));
        }
    }
    Ok(doc)
}

impl RuinApp {
    /// Why Ruin can't run `scene` in this version, if it can't: an API it lacks, or a page it doesn't read whole.
    pub fn unavailable(scene: Scene, scale: f32) -> Option<String> {
        if scene.pictures(scale).is_some() && !cfg!(ruin_pictures) {
            return Some("no pictures from pixels (Document::set_image, ruin::image)".into());
        }
        if scene == Scene::Scroll && !cfg!(all(ruin_virtual_list, ruin_scroll)) {
            return Some("no virtual lists (VirtualList) or scroll containers".into());
        }
        let mut doc = match open(scene, scale) {
            Ok(doc) => doc,
            Err(why) => return Some(why),
        };
        doc.update(viewport(1280.0));
        compat::problems(&doc)
    }

    pub fn new(scene: Scene, scale: f32, device: Option<&Device>) -> Self {
        let labels = labels();
        let mut doc = open(scene, scale).expect("the scene's page");
        doc.update(viewport(1280.0));
        let buttons = (0..COUNT).filter_map(|i| doc.element_by_id(&format!("b{i}"))).collect();
        let scroller = doc.element_by_id("list").unwrap_or(doc.tree().root());
        #[cfg(ruin_virtual_list)]
        let list =
            (scene == Scene::Scroll).then(|| ruin::VirtualList::new(&mut doc, scroller, ROWS).expect("virtual rows"));
        let gpu = device.map(|d| {
            let mut renderer = ruin_wgpu::Renderer::new(&d.device, ruin_wgpu::wgpu::TextureFormat::Rgba8Unorm);
            if scene.pictures(scale).is_some() {
                // Drawn whole every frame, as while something moves across them: nothing on the page changes, and a
                // window that keeps its frame would only copy it.
                compat::gpu_backdrop(&mut renderer);
            } else {
                compat::gpu_window(&mut renderer);
            }
            (renderer, Target::new(d))
        });
        Self {
            scene,
            scale,
            width: 1280.0,
            doc,
            buttons,
            labels,
            #[cfg(ruin_virtual_list)]
            list,
            scroller,
            damage: Damage::Full,
            scaled: compat::Scaled::default(),
            hover: compat::Hover::new(),
            row_text: String::new(),
            cpu: compat::Cpu::new(),
            gpu,
        }
    }

    pub fn update(&mut self, frame: usize) -> bool {
        if self.scene == Scene::Idle && frame > 0 {
            return false;
        }
        self.width = self.scene.width(frame);
        if self.scene == Scene::Spinners {
            self.doc.set_time(seconds(frame));
        }
        numbers(self.scene, &mut self.labels, frame, |i, text| {
            self.doc.set_text(self.buttons[i], text);
        });
        if self.scene == Scene::Hover {
            let id = self.buttons[frame % COUNT];
            let rect = compat::element_rect(&self.doc, id).expect("button geometry");
            let (x, y) = (rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);
            compat::pointer_move(&mut self.doc, &mut self.hover, x, y);
        }
        #[cfg(ruin_virtual_list)]
        if let Some(list) = &mut self.list {
            self.doc.scroll_to(self.scroller, (0.0, (frame * 17 % 200_000) as f32));
            let text = &mut self.row_text;
            list.sync(&mut self.doc, &mut |doc: &mut Document, row: &ruin::Row, k| {
                text.clear();
                write!(text, "Row {k:05}").unwrap();
                doc.set_text(row.texts[0], text);
            });
        }
        self.damage = self.doc.update(viewport(self.width));
        crate::stages::document(&mut self.doc);
        // The first renderer frame must prepare even when document setup already consumed its full damage.
        if frame == 0 {
            self.damage = Damage::Full;
        }
        true
    }

    pub fn draw(&mut self) {
        let (frame, engine) = self.doc.current_with_engine().unwrap();
        let list = if self.scale != 1.0 {
            self.scaled.update(&frame.display_list, &self.damage, self.scale)
        } else {
            &frame.display_list
        };
        if let Some((renderer, target)) = &mut self.gpu {
            match &self.damage {
                Damage::None => compat::gpu_time(renderer, list),
                Damage::Paint(ranges) => {
                    renderer.patch(&target.gpu.device, &target.gpu.queue, list, ranges, engine);
                }
                #[cfg(ruin_splice)]
                Damage::Splice(edit) => {
                    renderer.splice(&target.gpu.device, &target.gpu.queue, list, edit, engine);
                }
                Damage::Full => renderer.prepare(&target.gpu.device, &target.gpu.queue, list, engine),
            }
            crate::stages::lap("prepare");
            let view = target.view(pixels(self.width, self.scale));
            let mut encoder = target.gpu.device.create_command_encoder(&Default::default());
            renderer.render(&mut encoder, &view);
            crate::stages::lap("encode");
            target.gpu.finish(encoder);
        } else {
            let changed = match &self.damage {
                // As on the GPU, drawn whole.
                _ if self.scene.pictures(self.scale).is_some() => None,
                Damage::None => Some(&[][..]),
                Damage::Paint(ranges) => Some(ranges.as_slice()),
                _ => None,
            };
            std::hint::black_box(self.cpu.render(list, engine, changed));
            crate::stages::lap("raster");
        }
        match std::mem::replace(&mut self.damage, Damage::None) {
            Damage::Paint(ranges) => compat::give_back(&mut self.doc, ranges),
            #[cfg(ruin_splice)]
            Damage::Splice(edit) => self.doc.give_back_splice(edit),
            _ => {}
        }
    }

    pub fn capture(&self) -> ruin::Image {
        self.gpu
            .as_ref()
            .map_or_else(|| self.cpu.image().clone(), |(_, target)| target.capture())
    }

    pub fn verify_layout(&self) {
        if !matches!(self.scene, Scene::Scroll | Scene::Spinners) && self.scene.pictures(self.scale).is_none() {
            assert_eq!(self.buttons.len(), COUNT);
            let cell = (self.width - 32.0 - 6.0 * (COLS - 1) as f32) / COLS as f32;
            for &button in &self.buttons {
                let r = compat::element_rect(&self.doc, button).expect("button box");
                assert!(
                    (r.w - cell).abs() < 0.1 && (r.h - 30.0).abs() < 0.1,
                    "button workload size: {r:?}"
                );
                assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= self.width + 0.1 && r.y + r.h <= HEIGHT);
            }
        }
    }

    /// That the GPU draws many pictures at once where the device can, and each by itself where it can't: what the two
    /// libraries of the scenes of pictures compare.
    #[cfg(ruin_bindless)]
    fn verify_draws(&self) {
        if let Some((renderer, target)) = &self.gpu
            && let Some(Pictures { count, .. }) = self.scene.pictures(self.scale)
        {
            let draws = renderer.core().draw_items(0).count();
            let expected = if target.gpu.many_pictures {
                1..=count.div_ceil(ruin::render::TEXTURES_AT_ONCE as usize) + 1
            } else {
                count..=count + 1
            };
            assert!(
                expected.contains(&draws),
                "{count} pictures in {draws} draws, not {expected:?}"
            );
        }
    }

    pub fn verify(&mut self) {
        self.verify_layout();
        #[cfg(ruin_bindless)]
        self.verify_draws();
        let frame = self.doc.frame(viewport(self.width));
        assert_eq!(
            frame.display_list,
            self.doc.current().unwrap().display_list,
            "incremental document differs from fresh"
        );
        let expected = self.doc.render(&frame, self.scale);
        let actual = self.capture();
        assert_eq!((expected.width, expected.height), (actual.width, actual.height));
        if self.gpu.is_none() {
            assert_eq!(expected.pixels, actual.pixels, "retained CPU pixels differ from fresh");
        } else {
            let bad = expected
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .zip(actual.pixels.as_chunks::<4>().0)
                .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 3))
                .count();
            assert!(
                bad as f64 / f64::from(actual.width * actual.height) <= 0.001,
                "GPU parity: {bad} pixels differ"
            );
        }
    }
}

pub(super) struct EguiApp {
    scene: Scene,
    scale: f32,
    width: f32,
    ctx: egui::Context,
    labels: Vec<String>,
    centers: Vec<Pos2>,
    visible_rows: usize,
    renderer: egui_wgpu::Renderer,
    target: Target,
    meshes: Vec<egui::ClippedPrimitive>,
    textures: egui::TexturesDelta,
}

impl EguiApp {
    pub fn new(scene: Scene, scale: f32, device: &Device) -> Self {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::empty();
        fonts.font_data.insert(
            "Inter".into(),
            egui::FontData::from_static(include_bytes!("../../../crates/ruin/fonts/InterVariable.ttf")).into(),
        );
        fonts
            .families
            .insert(egui::FontFamily::Proportional, vec!["Inter".into()]);
        ctx.set_fonts(fonts);
        ctx.set_pixels_per_point(scale);
        ctx.set_theme(egui::Theme::Light);
        ctx.style_mut_of(egui::Theme::Light, |s| {
            s.override_font_id = Some(FontId::proportional(14.0));
            s.animation_time = 0.0;
            s.spacing.item_spacing = vec2(6.0, 6.0);
            s.spacing.button_padding = vec2(0.0, 0.0);
            s.visuals = egui::Visuals::light();
            s.visuals.override_text_color = Some(Color32::from_rgb(28, 32, 48));
            s.visuals.widgets.inactive.weak_bg_fill = Color32::WHITE;
            s.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(221, 224, 232));
            s.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(220, 230, 250);
        });
        let renderer = egui_wgpu::Renderer::new(
            &device.device,
            wgpu::TextureFormat::Rgba8Unorm,
            egui_wgpu::RendererOptions::default(),
        );
        Self {
            scene,
            scale,
            width: 1280.0,
            ctx,
            labels: labels(),
            centers: vec![Pos2::ZERO; COUNT],
            visible_rows: 0,
            renderer,
            target: Target::new(device),
            meshes: Vec::new(),
            textures: Default::default(),
        }
    }

    pub fn update(&mut self, frame: usize) -> bool {
        if self.scene == Scene::Idle && frame > 0 && !self.ctx.has_requested_repaint() {
            return false;
        }
        self.width = self.scene.width(frame);
        numbers(self.scene, &mut self.labels, frame, |_, _| {});
        let events = if self.scene == Scene::Hover && frame > 0 {
            vec![egui::Event::PointerMoved(self.centers[frame % COUNT])]
        } else {
            Vec::new()
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.width, HEIGHT))),
            time: Some(frame as f64 / 60.0),
            events,
            ..Default::default()
        };
        self.visible_rows = 0;
        let out = self.ctx.run_ui(input, |ui| {
            if self.scene == Scene::Spinners {
                paint_spinners(ui.painter(), frame);
                return;
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                if self.scene == Scene::Scroll {
                    ui.allocate_ui_with_layout(
                        vec2(self.width - 32.0, 660.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            egui::ScrollArea::vertical()
                                .max_height(660.0)
                                .max_width(self.width - 32.0)
                                .auto_shrink([false, false])
                                .vertical_scroll_offset((frame * 17 % 200_000) as f32)
                                .show_rows(ui, 30.0, ROWS, |ui, rows| {
                                    for k in rows {
                                        let response = ui
                                            .allocate_ui_with_layout(
                                                vec2(self.width - 32.0, 30.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| ui.label(format!("Row {k:05}")),
                                            )
                                            .response;
                                        self.visible_rows += usize::from(ui.clip_rect().intersects(response.rect));
                                    }
                                });
                        },
                    );
                } else {
                    let cell = (self.width - 32.0 - 6.0 * (COLS - 1) as f32) / COLS as f32;
                    // Responsive columns use this frame's available width. Grid caches its previous
                    // column widths and can otherwise leave buttons offscreen on alternating resizes.
                    ui.allocate_ui_with_layout(
                        vec2(self.width - 32.0, 570.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.columns(COLS, |columns| {
                                for (col, ui) in columns.iter_mut().enumerate() {
                                    for row in 0..COUNT / COLS {
                                        let i = row * COLS + col;
                                        let response = ui.add_sized(
                                            vec2(cell, 30.0),
                                            egui::Button::new(&self.labels[i]).corner_radius(4),
                                        );
                                        self.centers[i] = response.rect.center();
                                    }
                                }
                            })
                        },
                    );
                }
            });
        });
        crate::stages::lap("build");
        self.meshes = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        self.textures = out.textures_delta;
        crate::stages::lap("tessellate");
        true
    }

    pub fn draw(&mut self) {
        let view = self.target.view(pixels(self.width, self.scale));
        let gpu = &self.target.gpu;
        for (id, deltas) in &self.textures.set {
            for delta in deltas {
                self.renderer.update_texture(&gpu.device, &gpu.queue, *id, delta);
            }
        }
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: pixels(self.width, self.scale),
            pixels_per_point: self.scale,
        };
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let callbacks = self
            .renderer
            .update_buffers(&gpu.device, &gpu.queue, &mut encoder, &self.meshes, &screen);
        assert!(callbacks.is_empty(), "no custom callbacks in common UI workload");
        crate::stages::lap("upload");
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("egui benchmark"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: f64::from(BG.r()) / 255.0,
                                g: f64::from(BG.g()) / 255.0,
                                b: f64::from(BG.b()) / 255.0,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            self.renderer.render(&mut pass, &self.meshes, &screen);
        }
        crate::stages::lap("encode");
        gpu.finish(encoder);
        for id in &self.textures.free {
            self.renderer.free_texture(id);
        }
        self.textures.clear();
    }

    pub fn capture(&self) -> ruin::Image {
        self.target.capture()
    }

    pub fn verify(&self) {
        if self.scene == Scene::Spinners {
            return;
        }
        if self.scene == Scene::Scroll {
            assert!(
                (21..=24).contains(&self.visible_rows),
                "expected a full list viewport, got {} visible rows",
                self.visible_rows
            );
        } else {
            assert!(
                self.centers
                    .iter()
                    .all(|p| p.x > 0.0 && p.x < self.width && p.y > 0.0 && p.y < HEIGHT),
                "all 128 buttons must be visible"
            );
        }
    }
}

/// egui's spinners: its arcs are polylines, a segment for each 1/48 turn, as in the preparation suite.
fn paint_spinners(painter: &egui::Painter, frame: usize) {
    let color = Color32::from_rgb(92, 92, 214);
    let (start, sweep, dot) = spinner_at(frame);
    let n = (sweep * 48.0).ceil().max(2.0) as usize;
    for k in 0..SPINNERS {
        let (x, y) = spinner_center(k);
        let points: Vec<Pos2> = (0..=n)
            .map(|j| {
                let a = start + sweep * std::f32::consts::TAU * j as f32 / n as f32;
                pos2(x + ARC_RADIUS * a.cos(), y + ARC_RADIUS * a.sin())
            })
            .collect();
        painter.add(Shape::line(points, Stroke::new(ARC_WIDTH, color)));
        painter.add(Shape::circle_filled(pos2(x, y), dot, color));
    }
}
