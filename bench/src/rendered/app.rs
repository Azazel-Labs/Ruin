use std::fmt::Write as _;

use egui::{Color32, FontId, Pos2, Rect, Shape, Stroke, pos2, vec2};
use sprig::{Damage, Document, NodeId, Viewport};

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
    Numbers,
    Scroll,
    Resize,
    /// A grid of Lottie spinners, all turning.
    Spinners,
}

impl Scene {
    pub const ALL: [Self; 7] = [
        Self::Idle,
        Self::Redraw,
        Self::Hover,
        Self::Numbers,
        Self::Scroll,
        Self::Resize,
        Self::Spinners,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Redraw => "redraw",
            Self::Hover => "hover",
            Self::Numbers => "numbers",
            Self::Scroll => "scroll",
            Self::Resize => "resize",
            Self::Spinners => "spinners",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Redraw => "Redraw",
            Self::Hover => "Hover",
            Self::Numbers => "Numbers",
            Self::Scroll => "Scroll",
            Self::Resize => "Resize",
            Self::Spinners => "Spinners",
        }
    }
    pub(super) fn width(self, frame: usize) -> f32 {
        if self == Self::Resize && frame.is_multiple_of(2) {
            960.0
        } else {
            1280.0
        }
    }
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
pub(super) fn numbers(labels: &mut [String], frame: usize) {
    for (i, text) in labels.iter_mut().enumerate() {
        text.clear();
        write!(text, "{:06}", (i * 7919 + frame * 104729) % 1_000_000).unwrap();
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

pub(super) struct SprigApp {
    scene: Scene,
    scale: f32,
    width: f32,
    doc: Document,
    buttons: Vec<NodeId>,
    labels: Vec<String>,
    #[cfg(sprig_virtual_list)]
    list: Option<sprig::VirtualList>,
    #[cfg_attr(not(sprig_virtual_list), allow(dead_code))]
    scroller: NodeId,
    damage: Damage,
    scaled: compat::Scaled,
    hover: compat::Hover,
    #[cfg_attr(not(sprig_virtual_list), allow(dead_code))]
    row_text: String,
    cpu: compat::Cpu,
    gpu: Option<(sprig_wgpu::Renderer, Target)>,
}

/// The scene's page.
fn page(scene: Scene) -> String {
    let mut html = String::from(
        r#"<style>
body{margin:0;padding:16px;min-height:100vh;box-sizing:border-box;background:#f4f5f7;color:#1c2030;font-family:Inter;font-size:14px}
#grid{display:grid;grid-template-columns:repeat(8,1fr);gap:6px}
button{width:100%;height:30px;box-sizing:border-box;min-width:0;padding:0;text-align:center;background:#fff;border:1px solid #dde0e8;border-radius:4px;transition:none;font-family:Inter;font-size:14px;font-weight:400;font-style:normal;line-height:normal}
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

/// The scene's document, with the spinner it names.
fn open(scene: Scene) -> Result<Document, String> {
    let mut doc = Document::from_html("rendered-bench.html", &page(scene));
    if scene == Scene::Spinners {
        doc.set_animation("spinner.json", SPINNER_JSON)
            .map_err(|e| format!("the spinner doesn't parse: {e}"))?;
    }
    Ok(doc)
}

impl SprigApp {
    /// Why Sprig can't run `scene` in this version, if it can't: an API it lacks, or a page it doesn't read whole.
    pub fn unavailable(scene: Scene) -> Option<String> {
        if scene == Scene::Scroll && !cfg!(all(sprig_virtual_list, sprig_scroll)) {
            return Some("no virtual lists (VirtualList) or scroll containers".into());
        }
        let mut doc = match open(scene) {
            Ok(doc) => doc,
            Err(why) => return Some(why),
        };
        doc.update(viewport(1280.0));
        compat::problems(&doc)
    }

    pub fn new(scene: Scene, scale: f32, device: Option<&Device>) -> Self {
        let labels = labels();
        let mut doc = open(scene).expect("the scene's page");
        doc.update(viewport(1280.0));
        let buttons = (0..COUNT).filter_map(|i| doc.element_by_id(&format!("b{i}"))).collect();
        let scroller = doc.element_by_id("list").unwrap_or(doc.tree().root());
        #[cfg(sprig_virtual_list)]
        let list =
            (scene == Scene::Scroll).then(|| sprig::VirtualList::new(&mut doc, scroller, ROWS).expect("virtual rows"));
        let gpu = device.map(|d| {
            let mut renderer = sprig_wgpu::Renderer::new(&d.device, sprig_wgpu::wgpu::TextureFormat::Rgba8Unorm);
            compat::gpu_backdrop(&mut renderer);
            (renderer, Target::new(d))
        });
        Self {
            scene,
            scale,
            width: 1280.0,
            doc,
            buttons,
            labels,
            #[cfg(sprig_virtual_list)]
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
        if self.scene == Scene::Numbers {
            numbers(&mut self.labels, frame);
            for (&button, text) in self.buttons.iter().zip(&self.labels) {
                self.doc.set_text(button, text);
            }
        }
        if self.scene == Scene::Hover {
            let id = self.buttons[frame % COUNT];
            let rect = compat::element_rect(&self.doc, id).expect("button geometry");
            let (x, y) = (rect.x + rect.w * 0.5, rect.y + rect.h * 0.5);
            compat::pointer_move(&mut self.doc, &mut self.hover, x, y);
        }
        #[cfg(sprig_virtual_list)]
        if let Some(list) = &mut self.list {
            self.doc.scroll_to(self.scroller, (0.0, (frame * 17 % 200_000) as f32));
            let text = &mut self.row_text;
            list.sync(&mut self.doc, &mut |doc: &mut Document, row: &sprig::Row, k| {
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
                #[cfg(sprig_splice)]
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
                Damage::None => Some(&[][..]),
                Damage::Paint(ranges) => Some(ranges.as_slice()),
                _ => None,
            };
            std::hint::black_box(self.cpu.render(list, engine, changed));
            crate::stages::lap("raster");
        }
        match std::mem::replace(&mut self.damage, Damage::None) {
            Damage::Paint(ranges) => compat::give_back(&mut self.doc, ranges),
            #[cfg(sprig_splice)]
            Damage::Splice(edit) => self.doc.give_back_splice(edit),
            _ => {}
        }
    }

    pub fn capture(&self) -> sprig::Image {
        self.gpu
            .as_ref()
            .map_or_else(|| self.cpu.image().clone(), |(_, target)| target.capture())
    }

    pub fn verify_layout(&self) {
        if !matches!(self.scene, Scene::Scroll | Scene::Spinners) {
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

    pub fn verify(&mut self) {
        self.verify_layout();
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
            egui::FontData::from_static(include_bytes!("../../../crates/sprig-text/fonts/InterVariable.ttf")).into(),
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
        if self.scene == Scene::Numbers {
            numbers(&mut self.labels, frame);
        }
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

    pub fn capture(&self) -> sprig::Image {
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
