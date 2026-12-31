
use super::*;
use crate::document::{Button, Document, Input, Pointer, ScaledList, User, Viewport};

#[test]
fn surfaces_get_premultiplied_pixels_in_their_own_order() {
    let image = Image {
        width: 2,
        height: 1,
        pixels: vec![10, 20, 30, 255, 200, 100, 50, 128],
    };
    let mut out = vec![9; 3];
    surface_pixels(&image, false, &mut out);
    assert_eq!(out, [10, 20, 30, 255, 100, 50, 25, 128]);
    surface_pixels(&image, true, &mut out);
    assert_eq!(out, [30, 20, 10, 255, 25, 50, 100, 128]);
}

const SIZE: (u32, u32) = (240, 160);
const VIEW: Viewport = Viewport {
    width: 240.0,
    height: 160.0,
    auto_height: false,
};

/// A box that never stops moving, a button that eases to another color under the pointer, a checkbox that
/// moves another box, and text.
const PAGE: &str = r#"<style>
        body { margin: 0; background: #eef; font-size: 14px }
        @keyframes go { from { transform: translateX(0) rotate(0deg) } to { transform: translateX(150px) rotate(90deg) } }
        #moves { position: absolute; left: 10px; top: 8px; width: 40px; height: 30px; border-radius: 8px;
            background: linear-gradient(#36c, #c63); animation: go 1s linear infinite alternate }
        #check { position: absolute; left: 10px; top: 60px; width: 90px; height: 24px; background: #cde;
            transition: background 0.2s; border: 1px solid #357 }
        #check:hover { background: #fc8 }
        #shown { position: absolute; left: 120px; top: 60px; width: 80px; height: 40px; background: #393; opacity: 0.7;
            transition: transform 0.2s; box-shadow: 0 3px 8px #0008 }
        label:has(:checked) + #shown { transform: translateY(30px) }
        input { display: none }
        </style><div id="moves"></div><label id="check"><input type="checkbox" id="box">Click</label>
        <div id="shown">Shown</div>"#;

/// A page in a window whose GPU takes over at the frame `switch`, drawn off screen.
struct Shown {
    doc: Document,
    scaled: ScaledList,
    start: Option<Start>,
    renderer: Renderer,
    gpu: (wgpu::Device, wgpu::Queue),
    surface: wgpu::Texture,
}

impl Shown {
    fn new(on_cpu: bool) -> Option<Shown> {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let Some((device, queue, mut renderer)) = crate::gpu::headless_renderer(format) else {
            eprintln!("no GPU adapter: skipping the comparison");
            return None;
        };
        // Where `WGPU_ADAPTER_NAME` asks for Windows' own WARP, which crashes on these pages. lavapipe
        // runs these comparisons on a CPU already.
        let info = device.adapter_info();
        if crate::gpu::stand_in::crashes(&info) {
            eprintln!(
                "{} {} crashes on these: skipping the comparison",
                info.name, info.driver
            );
            return None;
        }
        renderer.set_backdrop(Some(wgpu::Color::WHITE));
        renderer.set_retained(true);
        let surface = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("surface"),
            size: wgpu::Extent3d {
                width: SIZE.0,
                height: SIZE.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let config = config(format, wgpu::TextureUsages::COPY_DST);
        Some(Shown {
            doc: Document::from_html("start.html", PAGE),
            scaled: ScaledList::new(),
            start: on_cpu.then(|| Start::new(&config, true, None, false).expect("it takes pixels")),
            renderer,
            gpu: (device, queue),
            surface,
        })
    }

    /// The frame at `time`, as [`Gpu`](crate::window::gpu::Gpu) prepares and presents one, its shaders `ready`.
    fn frame(&mut self, time: f64, ready: bool) -> Image {
        let (device, queue) = (&self.gpu.0, &self.gpu.1);
        self.doc.set_time(time);
        let damage = self.doc.update(VIEW);
        let change = self
            .scaled
            .update(&self.doc.current().unwrap().display_list, &damage, 1.0);
        let glyphs = self.doc.engine_mut();
        prepare(&mut self.start, &mut self.renderer, (device, queue), change, glyphs);
        let list = self.scaled.get().unwrap().0;
        let config = config(wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureUsages::COPY_DST);
        let again = || Start::new(&config, true, None, false);
        let gpu = (device, queue);
        hand_over(&mut self.start, &mut self.renderer, gpu, (list, glyphs), ready, again);
        let image = match &mut self.start {
            Some(start) => {
                start.draw(queue, &self.surface, (list, glyphs), (SIZE, (0.0, 0.0)), 1.0);
                let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
                crate::gpu::capture::read_back(device, queue, encoder, &self.surface, crate::paint::Blend::Srgb)
            }
            None => {
                self.renderer.set_view(SIZE, (0.0, 0.0));
                self.renderer.capture(device, queue, SIZE)
            }
        };
        self.doc.give_back_damage(damage);
        image
    }

    fn input(&mut self, input: Input<'_>) {
        self.doc.input(User::FIRST, input);
    }
}

/// The most a channel of `a` is off `b`'s, and how many pixels are more than 2 off.
fn off(a: &Image, b: &Image) -> (u8, usize) {
    let pixels = a.pixels.as_chunks::<4>().0.iter().zip(b.pixels.as_chunks::<4>().0);
    let each = pixels.map(|(a, b)| (0..4).map(|k| a[k].abs_diff(b[k])).max().unwrap_or(0));
    each.fold((0, 0), |(most, n), d| (most.max(d), n + usize::from(d > 2)))
}

/// The GPU takes over a page that's moving, whose button is held down across the switch: every frame looks as
/// one drawn by the GPU all along, and the click lands.
#[test]
fn the_gpu_takes_over_a_moving_clicked_page_unseen() {
    for switch in [1, 4, 6, 7, 11] {
        let (Some(mut shown), Some(mut gpu)) = (Shown::new(true), Shown::new(false)) else {
            return;
        };
        let pointer = Pointer::mouse(40.0, 72.0);
        let button = Button::Primary;
        for frame in 0..16 {
            for page in [&mut shown, &mut gpu] {
                match frame {
                    3 => page.input(Input::PointerMove(pointer)),
                    5 => page.input(Input::PointerDown { pointer, button }),
                    8 => page.input(Input::PointerUp { pointer, button }),
                    _ => {}
                }
            }
            let time = f64::from(frame) / 60.0;
            let (a, b) = (shown.frame(time, frame >= switch), gpu.frame(time, true));
            assert_eq!(shown.start.is_none(), frame >= switch);
            let (most, pixels) = off(&a, &b);
            let on = if frame < switch { "CPU" } else { "GPU" };
            assert!(
                most <= 8 && pixels <= 40,
                "switch at {switch}, frame {frame} on the {on}: {pixels} pixels off, by {most} at most"
            );
        }
        let checked = shown.doc.element_by_id("box").and_then(|b| shown.doc.checked(b));
        assert_eq!(checked, Some(true), "the click across a switch at {switch} landed");
    }
}

/// The CPU takes the page back for the frames that need a shader still compiling, and gives it up again, while
/// it moves and is clicked: every frame looks as one drawn by the GPU all along.
#[test]
fn the_cpu_takes_the_page_back_unseen() {
    let (Some(mut shown), Some(mut gpu)) = (Shown::new(true), Shown::new(false)) else {
        return;
    };
    let pointer = Pointer::mouse(40.0, 72.0);
    let button = Button::Primary;
    for frame in 0..18 {
        for page in [&mut shown, &mut gpu] {
            match frame {
                4 => page.input(Input::PointerMove(pointer)),
                6 => page.input(Input::PointerDown { pointer, button }),
                9 => page.input(Input::PointerUp { pointer, button }),
                _ => {}
            }
        }
        let time = f64::from(frame) / 60.0;
        let ready = !matches!(frame, 0..2 | 5..10 | 12);
        let (a, b) = (shown.frame(time, ready), gpu.frame(time, true));
        assert_eq!(shown.start.is_none(), ready);
        let (most, pixels) = off(&a, &b);
        assert!(
            most <= 8 && pixels <= 40,
            "frame {frame}: {pixels} pixels off, by {most} at most"
        );
    }
    let checked = shown.doc.element_by_id("box").and_then(|b| shown.doc.checked(b));
    assert_eq!(checked, Some(true));
}

fn config(format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
        format,
        width: 1,
        height: 1,
        present_mode: wgpu::PresentMode::AutoVsync,
        desired_maximum_frame_latency: 2,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: Vec::new(),
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

#[test]
fn a_canvas_no_app_draws_does_not_wait_for_the_shaders() {
    let page = "<style>div { width: 240px; height: 160px; background: #0f0 } canvas { width: 200px; height: 100px }
            </style><div><canvas></canvas></div>";
    let mut doc = Document::from_html("canvas.html", page);
    let damage = doc.update(VIEW);
    let mut scaled = ScaledList::new();
    let list = &doc.current().unwrap().display_list;
    assert!(list.cmds.iter().any(|c| matches!(c, crate::paint::Cmd::Host { .. })));
    let change = scaled.update(list, &damage, 1.0);
    let config = config(wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureUsages::COPY_DST);
    let mut start = Start::new(&config, true, None, false).expect("it takes pixels");
    start.prepare(change).unwrap();
    let list = scaled.get().unwrap().0;
    for _ in 0..2 {
        let image = start.scene.draw(list, doc.engine_mut(), (SIZE, (0.0, 0.0)), 1.0);
        assert_eq!(image.pixels[..4], [0, 255, 0, 255], "what's under the canvas");
        // Nor after it starts over.
        start.forget_glyphs();
        start.prepare(ListChange::Full(list)).unwrap();
    }
}

#[test]
fn only_surfaces_that_take_pixels_start_on_the_cpu() {
    let copies = wgpu::TextureUsages::COPY_DST;
    for (format, usage, starts) in [
        (wgpu::TextureFormat::Bgra8Unorm, copies, true),
        (wgpu::TextureFormat::Rgba8UnormSrgb, copies, true),
        (wgpu::TextureFormat::Rgba16Float, copies, false),
        (wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureUsages::empty(), false),
    ] {
        assert_eq!(
            Start::new(&config(format, usage), true, None, false).is_some(),
            starts,
            "{format:?}"
        );
    }
}
