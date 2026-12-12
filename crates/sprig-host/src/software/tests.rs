use super::*;
use sprig_document::{Document, ScaledList, Viewport};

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
    let mut scene = Scene::new(true);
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
                scene = Scene::new(true);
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
            scene.draw(list, doc.engine_mut(), (size, origin)),
            &expected,
            "step {step}"
        );
    }
}

#[test]
fn gpu_only_content_is_diagnosed_and_reference_pixels_are_accepted() {
    let mut doc = Document::from_html("canvas", "<canvas id='c' width='20' height='20'></canvas>");
    let frame = doc.frame(VP);
    assert!(validate(&frame.display_list.cmds).unwrap_err().contains("canvas node"));
    let image = sprig_paint::sprig_image::Image::external(1, 1, 7).unwrap();
    assert!(!image.has_cpu_pixels());
    let fallback = sprig_paint::sprig_image::Image::from_rgba8(1, 1, vec![255; 4])
        .unwrap()
        .with_texture(7)
        .unwrap();
    assert!(fallback.has_cpu_pixels());
    let mut doc = Document::from_html("image", "<img src='host'>");
    doc.set_image("host", Arc::new(image));
    assert!(
        validate(&doc.frame(VP).display_list.cmds)
            .unwrap_err()
            .contains("without a CPU reference")
    );
    doc.set_image("host", Arc::new(fallback));
    validate(&doc.frame(VP).display_list.cmds).unwrap();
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
