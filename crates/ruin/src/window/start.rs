//! A GPU window's first frames: the CPU renderer draws them while the driver compiles the shaders, which takes
//! seconds the first time a machine runs them, and their pixels are copied into the window's surface, which takes
//! no shader. Then the GPU renderer takes the page over ([`Gpu`](crate::window::gpu::Gpu)), and gives it back for
//! as long as the page needs a shader that's still compiling ([`Renderer::ready_for`]).

use crate::document::{DisplayList, GlyphSource, ListChange};
use crate::gpu::{Renderer, wgpu};
use crate::paint::cpu::Image;
use crate::window::gfx::View;
use crate::window::software::Scene;

pub(crate) struct Start {
    scene: Scene,
    /// Whether nothing shows through the window.
    opaque: bool,
    canvases: Option<crate::window::SharedCanvases>,
    /// Whether an app's textures are left out, not waited for: after a loss, the page shows before the app has made
    /// them on the new GPU.
    skips_textures: bool,
    /// The surface's pixels, kept from frame to frame.
    pixels: Vec<u8>,
}

impl Start {
    /// What draws the first frames of a window whose surface is `config`, or `None` where pixels can't be copied
    /// into it: there, the first frame waits for the shaders.
    pub(crate) fn new(
        config: &wgpu::SurfaceConfiguration,
        opaque: bool,
        canvases: Option<crate::window::SharedCanvases>,
        skips_textures: bool,
    ) -> Option<Start> {
        let takes = config.usage.contains(wgpu::TextureUsages::COPY_DST) && swaps_red(config.format).is_some();
        takes.then(|| Start {
            scene: scene(opaque, canvases.clone(), skips_textures),
            opaque,
            canvases,
            skips_textures,
            pixels: Vec::new(),
        })
    }

    /// Takes in a frame's change. An error is what the CPU renderer can't draw, such as an app's texture.
    pub(crate) fn prepare(&mut self, change: ListChange<'_>) -> Result<(), String> {
        self.scene.prepare(change)
    }

    pub(crate) fn forget_glyphs(&mut self) {
        self.scene = scene(self.opaque, self.canvases.clone(), self.skips_textures);
    }

    /// Draws `list` at `view` into the surface's `texture`, `scale` device pixels to a CSS pixel.
    pub(crate) fn draw(
        &mut self,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        (list, glyphs): (&DisplayList, &mut dyn GlyphSource),
        view: View,
        scale: f32,
    ) {
        profiling::scope!("ruin draw start");
        let image = self.scene.draw(list, glyphs, view, scale);
        let size = texture.size();
        if (image.width, image.height) != (size.width, size.height) {
            return;
        }
        surface_pixels(image, swaps_red(texture.format()) == Some(true), &mut self.pixels);
        queue.write_texture(
            texture.as_image_copy(),
            &self.pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * size.width),
                rows_per_image: None,
            },
            size,
        );
    }
}

/// What draws the page meanwhile. A canvas no app draws shows what's under it, as on the GPU.
fn scene(opaque: bool, canvases: Option<crate::window::SharedCanvases>, skips_textures: bool) -> Scene {
    let mut scene = Scene::new(opaque, canvases);
    (scene.skips_canvases, scene.skips_textures) = (true, skips_textures);
    scene
}

/// Takes a frame's change into `start` while it draws, else into the GPU's `renderer`.
pub(crate) fn prepare(
    start: &mut Option<Start>,
    renderer: &mut Renderer,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    change: ListChange<'_>,
    glyphs: &mut dyn GlyphSource,
) {
    if let Some(first) = start {
        let list = match change {
            ListChange::Full(list) | ListChange::Patch(list, _) | ListChange::Splice(list, _) => Some(list),
            ListChange::Time(_) => None,
        };
        // What the CPU can't draw waits for the shaders.
        if first.prepare(change).is_err()
            && let Some(list) = list
        {
            take_over(start, renderer, (device, queue), list, glyphs);
        }
        return;
    }
    match change {
        ListChange::Time(t) => renderer.set_time(t),
        ListChange::Full(list) => renderer.prepare(device, queue, list, glyphs),
        ListChange::Patch(list, ranges) => {
            renderer.patch(device, queue, list, ranges, glyphs);
            renderer.set_time(list.time);
        }
        ListChange::Splice(list, edit) => {
            renderer.splice(device, queue, list, edit, glyphs);
            renderer.set_time(list.time);
        }
    }
}

/// Before a frame of `list` is drawn: the GPU's `renderer` takes over once it's `ready` for it, and the CPU takes the
/// page back, with what `again` makes, while it isn't. Where the CPU can't, the GPU waits for its shaders.
pub(crate) fn hand_over(
    start: &mut Option<Start>,
    renderer: &mut Renderer,
    gpu: (&wgpu::Device, &wgpu::Queue),
    (list, glyphs): (&DisplayList, &mut dyn GlyphSource),
    ready: bool,
    again: impl FnOnce() -> Option<Start>,
) {
    match (ready, start.is_some()) {
        (true, true) => take_over(start, renderer, gpu, list, glyphs),
        (false, false) => {
            *start = again().and_then(|mut start| start.prepare(ListChange::Full(list)).is_ok().then_some(start));
        }
        _ => {}
    }
}

/// Ends the start: the GPU's `renderer` takes in the whole list, and draws from here on.
pub(crate) fn take_over(
    start: &mut Option<Start>,
    renderer: &mut Renderer,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    list: &DisplayList,
    glyphs: &mut dyn GlyphSource,
) {
    profiling::scope!("ruin GPU takes over");
    *start = None;
    renderer.prepare(device, queue, list, glyphs);
    renderer.set_time(list.time);
}

/// Whether surfaces of `format` keep blue where RGBA8 keeps red, or `None` when they aren't 8 bits a channel.
fn swaps_red(format: wgpu::TextureFormat) -> Option<bool> {
    match format.remove_srgb_suffix() {
        wgpu::TextureFormat::Rgba8Unorm => Some(false),
        wgpu::TextureFormat::Bgra8Unorm => Some(true),
        _ => None,
    }
}

/// The straight-alpha `image` as the GPU renderer would leave it in a surface, into `out`: premultiplied, red and
/// blue swapped when `swap` is.
fn surface_pixels(image: &Image, swap: bool, out: &mut Vec<u8>) {
    out.clear();
    out.extend_from_slice(&image.pixels);
    for p in out.as_chunks_mut::<4>().0 {
        if p[3] != 255 {
            let a = u32::from(p[3]);
            for c in &mut p[..3] {
                *c = ((u32::from(*c) * a + 127) / 255) as u8;
            }
        }
        if swap {
            p.swap(0, 2);
        }
    }
}

#[cfg(test)]
mod tests {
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

    const SIZE: (u32, u32) = (272, 160);
    const VIEW: Viewport = Viewport {
        width: 272.0,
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

    /// How far the button is moved, in x and y (RUIN_MOVE=-7,14).
    fn moved() -> (i32, i32) {
        let v = std::env::var("RUIN_MOVE").unwrap_or_default();
        v.split_once(',').map_or((0, 0), |(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
    }

    fn page() -> String {
        let (x, y) = moved();
        let to = format!("left: {}px; top: {}px; width: 90px", 10 + x, 60 + y);
        assert!(PAGE.contains("left: 10px; top: 60px; width: 90px"));
        PAGE.replace("left: 10px; top: 60px; width: 90px", &to)
    }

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
            // WARP, Direct3D's CPU stand-in, crashes in its own pixel shader compiler on these pages (FXC's code) or
            // takes most of an hour (DXC's). Ruin's window turns WARP down for its CPU renderer unless an app asks
            // for the GPU, and lavapipe runs these comparisons on a CPU already.
            let info = device.adapter_info();
            if info.backend == wgpu::Backend::Dx12 && info.device_type == wgpu::DeviceType::Cpu {
                eprintln!("{} is WARP: skipping the comparison", info.name);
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
                doc: Document::from_html("start.html", &page()),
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
                    let image = self.renderer.capture(device, queue, SIZE);
                    if std::env::var_os("RUIN_TELL").is_some() {
                        let core = self.renderer.core();
                        eprintln!("time {time:.3}: damage {:?} clear {:?}", core.root_damage(), core.root_clear(SIZE));
                    }
                    image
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
            let pointer = Pointer::mouse(40.0, 72.0 + moved().1 as f32);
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
                if most > 8 || pixels > 40 {
                    eprintln!("other test, switch {switch}, frame {frame} on the {on}: {pixels} pixels off, by {most}");
                    tell("shown/gpu", frame, &a, &b);
                    for (name, page, was) in [("shown", &mut shown, &a), ("gpu", &mut gpu, &b)] {
                        if page.start.is_some() {
                            continue;
                        }
                        let (device, queue) = (&page.gpu.0, &page.gpu.1);
                        let kept = page.renderer.capture(device, queue, SIZE);
                        tell(&format!("{name} then/kept"), frame, was, &kept);
                    }
                }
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
        // RUIN_LOOP runs on each of RUIN_THREADS threads, which draw at once on the one device.
        let of = |name| std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(1);
        let (loops, threads): (usize, usize) = (of("RUIN_LOOP"), of("RUIN_THREADS"));
        let begun = std::time::Instant::now();
        let wrong = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for thread in 0..threads {
                let wrong = &wrong;
                s.spawn(move || {
                    for run in 0..loops {
                        if one_run(run) {
                            wrong.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        if run % 50 == 49 {
                            let wrong = wrong.load(std::sync::atomic::Ordering::Relaxed);
                            eprintln!("thread {thread}, run {run}: {wrong} wrong, {:?}", begun.elapsed());
                        }
                    }
                });
            }
        });
        let wrong = wrong.into_inner();
        assert_eq!(wrong, 0);
    }

    #[test]
    fn what_draws_there() {
        let mut page = Shown::new(false).unwrap();
        let pointer = Pointer::mouse(40.0, 72.0 + moved().1 as f32);
        let button = Button::Primary;
        for frame in 0..=10 {
            match frame {
                4 => page.input(Input::PointerMove(pointer)),
                6 => page.input(Input::PointerDown { pointer, button }),
                9 => page.input(Input::PointerUp { pointer, button }),
                _ => {}
            }
            page.frame(f64::from(frame) / 60.0, true);
        }
        let capture = crate::render::capture::FrameCapture::current(&mut page.doc, 1.0).unwrap();
        for (i, d) in capture.table.draws.iter().enumerate() {
            eprintln!("draw {i}: {} pass {} quad {:?} fragments {}", d.kind_name(), d.pass, d.quad, d.fragments);
        }
        for l in capture.pixel_stack(102, 80) {
            eprintln!("{l:?}");
        }
        let mut fresh = page.renderer.sibling();
        fresh.set_backdrop(Some(wgpu::Color::WHITE));
        fresh.set_view(SIZE, (0.0, 0.0));
        let list = page.scaled.get().unwrap().0;
        eprintln!("{list:#?}");
        fresh.prepare(&page.gpu.0, &page.gpu.1, list, page.doc.engine_mut());
        eprintln!("clear {:?}", fresh.core().root_clear(SIZE));
        for p in fresh.core().passes() {
            eprintln!("{p:?}");
        }
    }

    fn tell(what: &str, frame: i32, a: &Image, b: &Image) {
        let w = SIZE.0 as usize;
        for (i, (p, q)) in a.pixels.as_chunks::<4>().0.iter().zip(b.pixels.as_chunks::<4>().0).enumerate() {
            if (0..4).any(|k| p[k].abs_diff(q[k]) > 8) {
                eprintln!("  frame {frame} {what} at {},{}: {p:?} against {q:?}", i % w, i / w);
            }
        }
    }

    fn one_run(run: usize) -> bool {
        let mut bad = false;
        let (Some(mut shown), Some(mut gpu)) = (Shown::new(true), Shown::new(false)) else {
            return false;
        };
        let pointer = Pointer::mouse(40.0, 72.0 + moved().1 as f32);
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
            if most > 8 || pixels > 40 {
                bad = true;
                eprintln!("run {run} frame {frame}: {pixels} pixels off, by {most} at most");
                tell("shown/gpu", frame, &a, &b);
                for (name, page, was) in [("shown", &mut shown, &a), ("gpu", &mut gpu, &b)] {
                    if page.start.is_some() {
                        continue;
                    }
                    let (device, queue) = (&page.gpu.0, &page.gpu.1);
                    let kept = page.renderer.capture(device, queue, SIZE);
                    tell(&format!("{name} then/kept"), frame, was, &kept);
                    let mut fresh = page.renderer.sibling();
                    fresh.set_backdrop(Some(wgpu::Color::WHITE));
                    fresh.set_view(SIZE, (0.0, 0.0));
                    let list = page.scaled.get().unwrap().0;
                    fresh.prepare(device, queue, list, page.doc.engine_mut());
                    fresh.set_time(list.time);
                    let fresh = fresh.capture(device, queue, SIZE);
                    tell(&format!("{name} then/fresh"), frame, was, &fresh);
                }
            }
        }
        let checked = shown.doc.element_by_id("box").and_then(|b| shown.doc.checked(b));
        assert_eq!(checked, Some(true));
        bad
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
}
