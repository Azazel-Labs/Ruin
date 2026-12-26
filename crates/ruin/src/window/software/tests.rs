use super::*;
use crate::document::{Document, ScaledList, Viewport};

const HTML: &str = "<style>body{margin:0}div{height:45px;background:#acf}#a{background:#c53}</style><div id='a'>First</div><div id='b'>Second</div><div>Third</div>";
const VP: Viewport = Viewport {
    width: 120.0,
    height: 80.0,
    auto_height: false,
};

#[test]
fn queued_edits_resizes_scroll_and_reload_match_fresh_cpu_frames() {
    let mut doc = Document::from_html("software-test", HTML);
    let mut scaled = ScaledList::new();
    let mut scene = Scene::new(true, None);
    for step in 0..8 {
        let scale = if step >= 4 { 1.5 } else { 1.0 };
        let a = doc.element_by_id("a").unwrap();
        match step {
            1 => {
                doc.set_attr(a, "style", Some("background:#187"));
            }
            2 => {
                doc.set_text(a, "Updated twice");
            }
            3 => {
                doc.set_attr(a, "style", Some("background:#917;height:60px"));
            }
            6 => {
                doc = Document::from_html("reloaded", HTML);
                scaled.forget();
                scene = Scene::new(true, None);
            }
            _ => {}
        }
        doc.set_time(step as f64 * 0.25);
        let damage = doc.update(VP);
        scene
            .prepare(scaled.update(&doc.current().unwrap().display_list, &damage, scale))
            .unwrap();
        doc.give_back_damage(damage);
        // Apply two updates before drawing; the second must not discard the first one's dirty pixels.
        if step == 1 {
            continue;
        }
        let list = scaled.get().unwrap().0;
        let size = if step == 5 { (117, 91) } else { (120, 80) };
        let origin = if step >= 3 { (0.0, 23.5) } else { (0.0, 0.0) };
        let mut fresh = cpu::Renderer::new();
        fresh.set_backdrop(Color::WHITE);
        fresh.set_view(size, origin);
        let expected = fresh.render(list, doc.engine_mut(), None).clone();
        assert_eq!(
            scene.draw(list, doc.engine_mut(), (size, origin), scale),
            &expected,
            "step {step}"
        );
    }
}

#[test]
fn gpu_only_content_is_diagnosed_and_reference_pixels_are_accepted() {
    let mut doc = Document::from_html("canvas", "<canvas id='c' width='20' height='20'></canvas>");
    let frame = doc.frame(VP);
    assert!(
        validate(&frame.display_list.cmds, (false, false))
            .unwrap_err()
            .contains("canvas node")
    );
    let image = crate::paint::image::Image::external(1, 1, 7).unwrap();
    assert!(!image.has_cpu_pixels());
    let fallback = crate::paint::image::Image::from_rgba8(1, 1, vec![255; 4])
        .unwrap()
        .with_texture(7)
        .unwrap();
    assert!(fallback.has_cpu_pixels());
    let mut doc = Document::from_html("image", "<img src='host'>");
    doc.set_image("host", Arc::new(image));
    assert!(
        validate(&doc.frame(VP).display_list.cmds, (false, false))
            .unwrap_err()
            .contains("without a CPU reference")
    );
    doc.set_image("host", Arc::new(fallback));
    assert!(!validate(&doc.frame(VP).display_list.cmds, (false, false)).unwrap());
}

/// Fills its canvases with one color, on the CPU.
struct Fill;

impl crate::window::Canvases for Fill {
    #[cfg(feature = "window")]
    fn draw(&self, _: &crate::window::CanvasDraw<'_>, _: &mut wgpu::CommandEncoder) {}

    fn paint(&self, slot: &cpu::HostSlot, _: f64, _: f32) -> Option<Image> {
        let (_, _, w, h) = slot.region;
        Some(Image {
            width: w,
            height: h,
            pixels: [20, 200, 90, 255].repeat((w * h) as usize),
        })
    }
}

#[test]
fn canvases_are_painted_where_the_window_shows_them_when_something_draws_them() {
    let html =
        "<style>body{margin:0}canvas{display:block;width:40px;height:30px;margin-top:50px}</style><canvas></canvas>";
    let mut doc = Document::from_html("canvas", html);
    let tall = Viewport { height: 200.0, ..VP };
    let frame = doc.frame(tall);
    assert!(validate(&frame.display_list.cmds, (true, false)).unwrap());
    let mut scene = Scene::new(true, Some(crate::window::SharedCanvases::new(Fill)));
    let mut scaled = ScaledList::new();
    let damage = doc.update(tall);
    scene
        .prepare(scaled.update(&doc.current().unwrap().display_list, &damage, 1.0))
        .unwrap();
    let list = scaled.get().unwrap().0;
    // Scrolled 40 px down: the canvas's top is 10 px into the window.
    let image = scene
        .draw(list, doc.engine_mut(), ((120, 80), (0.0, 40.0)), 1.0)
        .clone();
    assert_eq!((image.width, image.height), (120, 80));
    assert_eq!(image.pixel(5, 5), [255, 255, 255, 255]);
    assert_eq!(image.pixel(5, 15), [20, 200, 90, 255]);
    assert_eq!(image.pixel(39, 39), [20, 200, 90, 255]);
    assert_eq!(image.pixel(45, 15), [255, 255, 255, 255]);
}

#[cfg(feature = "inspector")]
#[test]
fn overlay_composites_straight_alpha_into_native_rgb() {
    let mut under = vec![0x00102030, 0x00ffffff, 0x00000000];
    let overlay = Image {
        width: 3,
        height: 1,
        pixels: vec![255, 0, 0, 128, 0, 0, 255, 0, 3, 4, 5, 255],
    };
    composite(&mut under, &overlay);
    assert_eq!(under, [0x00881018, 0x00ffffff, 0x00030405]);
    // The compositor writes the presentation buffer only; the retained page image remains its source.
    assert_eq!(overlay.pixels[3], 128);
}

#[cfg(any(windows, target_os = "linux"))]
#[path = "window_test.rs"]
mod window_test;
