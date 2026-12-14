//! Dear ImGui with its maintained wgpu backend, including submission and completion.

use std::fmt::Write as _;

use dear_imgui_rs::{
    Condition, Context, DrawFlags, DrawSegmentCount, FontSource, ListClipper, StyleColor, StyleVar, WindowFlags,
};
use dear_imgui_wgpu::{FramebufferExtent, WgpuInitInfo, WgpuRenderer};
use sprig_wgpu::wgpu;

use super::app::{COLS, COUNT, HEIGHT, ROWS, Scene, labels, numbers, pixels, spinner_at};
use super::gpu::{Device, Target};
use crate::scenes::{ARC_RADIUS, ARC_WIDTH, SPINNERS, spinner_center};

pub(super) struct ImguiApp {
    renderer: WgpuRenderer,
    ctx: Context,
    target: Target,
    scene: Scene,
    scale: f32,
    width: f32,
    labels: Vec<String>,
    row_text: String,
    centers: Vec<[f32; 2]>,
    visible_rows: usize,
}

impl ImguiApp {
    pub fn new(scene: Scene, scale: f32, gpu: &Device) -> Self {
        let mut ctx = Context::create();
        ctx.set_ini_filename(None::<String>).unwrap();
        // SAFETY: the repository's complete, immutable Inter font is valid stb_truetype input.
        let font = unsafe {
            FontSource::ttf_data_with_size(
                include_bytes!("../../../crates/sprig-text/fonts/InterVariable.ttf"),
                14.0,
            )
        };
        ctx.font_atlas().add_font(&[font]);
        let style = ctx.style_mut();
        style.set_font_size_base(14.0);
        style.set_window_padding([16.0, 16.0]);
        style.set_window_border_size(0.0);
        style.set_window_rounding(0.0);
        style.set_frame_border_size(1.0);
        style.set_frame_rounding(4.0);
        style.set_item_spacing([6.0, 6.0]);
        for (color, rgb) in [
            (StyleColor::WindowBg, [244, 245, 247]),
            (StyleColor::Text, [28, 32, 48]),
            (StyleColor::Button, [255, 255, 255]),
            (StyleColor::ButtonHovered, [220, 230, 250]),
            (StyleColor::Border, [221, 224, 232]),
        ] {
            style.set_color(
                color,
                [rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0, 1.0],
            );
        }
        let renderer = WgpuRenderer::new(
            WgpuInitInfo::new(gpu.device.clone(), gpu.queue.clone(), wgpu::TextureFormat::Rgba8Unorm),
            &mut ctx,
        )
        .expect("Dear ImGui renderer");
        Self {
            renderer,
            ctx,
            target: Target::new(gpu),
            scene,
            scale,
            width: 1280.0,
            labels: labels(),
            row_text: String::new(),
            centers: Vec::with_capacity(COUNT),
            visible_rows: 0,
        }
    }

    pub fn update(&mut self, frame: usize) -> bool {
        if self.scene == Scene::Idle && frame > 0 {
            return false;
        }
        self.width = self.scene.width(frame);
        if self.scene == Scene::Numbers {
            numbers(&mut self.labels, frame);
            for label in &mut self.labels {
                label.push_str("###value");
            }
        }
        let io = self.ctx.io_mut();
        io.set_display_size([self.width, HEIGHT]);
        io.set_display_framebuffer_scale([self.scale; 2]);
        io.set_delta_time(1.0 / 60.0);
        if self.scene == Scene::Hover && !self.centers.is_empty() {
            io.add_mouse_pos_event(self.centers[frame % COUNT]);
        }
        self.centers.clear();
        self.visible_rows = 0;
        let ui = self.ctx.frame();
        ui.window("main")
            .position([0.0, 0.0], Condition::Always)
            .size([self.width, HEIGHT], Condition::Always)
            .flags(WindowFlags::NO_DECORATION | WindowFlags::NO_SAVED_SETTINGS | WindowFlags::NO_SCROLLBAR)
            .build(|| {
                if self.scene == Scene::Spinners {
                    // Arcs and dots on the window's draw list, as in the preparation suite.
                    let list = ui.get_window_draw_list();
                    let color = [0.36, 0.36, 0.84, 1.0];
                    let (start, sweep, dot) = spinner_at(frame);
                    for k in 0..SPINNERS {
                        let (x, y) = spinner_center(k);
                        list.path_clear();
                        list.path_arc_to(
                            [x, y],
                            ARC_RADIUS,
                            start,
                            start + sweep * std::f32::consts::TAU,
                            DrawSegmentCount::AUTO,
                        );
                        list.path_stroke(color, ARC_WIDTH, DrawFlags::NONE);
                        list.add_circle([x, y], dot, color).filled(true).build();
                    }
                } else if self.scene == Scene::Scroll {
                    ui.child_window("list").size([self.width - 32.0, 660.0]).build(ui, || {
                        ui.set_scroll_y((frame * 17 % 200_000) as f32);
                        let _spacing = ui.push_style_var(StyleVar::ItemSpacing([0.0, 0.0]));
                        for k in ListClipper::new(ROWS).items_height(30.0).begin(ui).iter() {
                            self.row_text.clear();
                            write!(&mut self.row_text, "Row {k:05}").unwrap();
                            ui.text(&self.row_text);
                            ui.dummy([0.0, (30.0 - ui.text_line_height()).max(0.0)]);
                            self.visible_rows += 1;
                        }
                    });
                } else {
                    let cell = (self.width - 32.0 - 6.0 * (COLS - 1) as f32) / COLS as f32;
                    for (i, label) in self.labels.iter().enumerate() {
                        let _id = ui.push_id(i as i32);
                        ui.button_with_size(label, [cell, 30.0]);
                        let (a, b) = (ui.item_rect_min(), ui.item_rect_max());
                        self.centers.push([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
                        if i % COLS != COLS - 1 {
                            ui.same_line();
                        }
                    }
                }
            });
        crate::stages::lap("build");
        true
    }

    pub fn draw(&mut self) {
        let size = pixels(self.width, self.scale);
        let view = self.target.view(size);
        let gpu = &self.target.gpu;
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let frame = self.ctx.render(self.renderer.renderer_consumer().unwrap());
        crate::stages::lap("draw data");
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Dear ImGui benchmark"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.renderer
                .render(frame, &mut pass, FramebufferExtent::new(size[0], size[1]))
                .unwrap();
        }
        // Its renderer uploads the vertices and indices as it encodes.
        crate::stages::lap("upload + encode");
        gpu.finish(encoder);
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
                (21..=25).contains(&self.visible_rows),
                "visible rows: {}",
                self.visible_rows
            );
        } else {
            assert_eq!(self.centers.len(), COUNT);
            for &[x, y] in &self.centers {
                assert!(
                    x > 0.0 && x < self.width && y > 0.0 && y < HEIGHT,
                    "offscreen button {x}, {y}"
                );
            }
        }
    }
}
