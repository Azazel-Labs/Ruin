//! Glyphs a font draws in its own colors, on the CPU and the GPU.
use crate::common::*;
use ruin::document::{Damage, Document, FallbackFont, Image, Viewport};
use ruin::render::capture::FrameCapture;

const VIEWPORT: Viewport = Viewport {
    width: 260.0,
    height: 300.0,
    auto_height: false,
};

fn open(html: &str) -> Document {
    let mut doc = Document::from_html("emoji.html", html);
    let font = include_bytes!("../../fonts/emoji/Emoji.ttf");
    assert!(doc.add_fallback_font(&FallbackFont::new(font.to_vec())));
    doc
}

fn page() -> Document {
    open(
        r#"<html><head><style>
        body { margin: 10px; background: white; font-size: 20px; line-height: 30px; color: #222 }
        #fade { transition: color 1s linear }
        #fade.on { color: #2220 }
        #shadow { text-shadow: 3px 4px 2px #0008 }
        #stroke { -webkit-text-stroke: 1px #00f }
        #turn { position: absolute; left: 150px; top: 60px; transform: rotate(20deg) scale(1.7) }
        #big { font-size: 70px; line-height: 80px }
        #slant { font-style: italic; opacity: 0.6 }
        </style></head><body>
        <div id="line">Hi 😀 1 👩‍🚀⚫</div>
        <div id="fade">Fades 😀⚫</div>
        <div id="shadow">Shade 🇫🇷</div>
        <div id="stroke">Line 👍🏽</div>
        <div id="slant">Slant 1️⃣</div>
        <div id="big">😀A</div>
        <div id="turn">❤️ a</div>
        <svg width="100" height="30"><text x="2" y="22" fill="red">S😀</text></svg>
        </body></html>"#,
    )
}

/// How many of `image`'s pixels are `color`.
fn count(image: &Image, color: [u8; 3]) -> usize {
    image.pixels.chunks(4).filter(|p| p[..3] == color).count()
}

#[test]
fn emoji_match_the_cpu_at_any_scale_and_in_linear_light() {
    let mut doc = page();
    let frame = doc.frame(VIEWPORT);
    let cpu = doc.render(&frame, 1.0);
    let green = count(&cpu, [0, 170, 0]);
    // Six at 16 px a side, one at 56, less the edges of those off whole pixels.
    assert!(green > 4 * 250 + 55 * 55, "{green} green pixels");
    assert!(count(&cpu, [0, 0, 255]) > 200, "the heart");
    if let Some(mut gpu) = gpu() {
        for scale in [1.0, 1.25, 2.0, 3.0] {
            compare("emoji", &mut doc, &mut gpu, VIEWPORT, scale);
        }
    }
    if let Some(mut gpu) = gpu_linear() {
        compare_linear("emoji-linear", &mut doc, &mut gpu, VIEWPORT, 1.0);
    }
}

/// Text fading, moving, changing and scrolled by patches is drawn as a fresh frame's.
#[test]
fn emoji_fade_and_change_as_a_fresh_frame_has_them() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = page();
    doc.set_time(0.0);
    doc.update(VIEWPORT);
    let list = doc.current().unwrap().display_list.clone();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let fade = doc.element_by_id("fade").unwrap();
    let line = doc.element_by_id("line").unwrap();
    let text = doc.tree().children(line).next().unwrap();
    for (step, time) in [0.0, 0.25, 0.5, 0.75, 1.2, 1.3, 1.4].into_iter().enumerate() {
        doc.set_time(time);
        match step {
            1 => _ = doc.set_class(fade, "on", true),
            4 => _ = doc.set_text(text, "Now ⚫ 😀😀 1"),
            5 => _ = doc.set_attr(line, "style", Some("color: #a0a")),
            6 => _ = doc.set_attr(line, "style", Some("color: #a0a8; margin-left: 3px")),
            _ => {}
        }
        let damage = doc.update(VIEWPORT);
        let frame = doc.current().unwrap().clone();
        match damage {
            Damage::None => _ = gpu.renderer.set_time(time),
            Damage::Paint(ranges) => {
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &frame.display_list, &ranges, doc.engine_mut());
            }
            _ => gpu
                .renderer
                .prepare(&gpu.device, &gpu.queue, &frame.display_list, doc.engine_mut()),
        }
        let size = (VIEWPORT.width as u32, VIEWPORT.height as u32);
        let drawn = gpu.renderer.capture(&gpu.device, &gpu.queue, size);
        check(&format!("emoji-step-{step}"), &doc.render(&frame, 1.0), &drawn, 1.0);
    }
}

/// A saved capture draws its emoji without their font.
#[test]
fn a_capture_keeps_its_emoji() {
    let mut doc = page();
    let frame = doc.frame(VIEWPORT);
    let cpu = doc.render(&frame, 1.0);
    let saved = FrameCapture::next_frame(&mut doc, VIEWPORT, 1.0).save();
    let again = FrameCapture::load(&saved).unwrap().render();
    // They're kept as pictures, whose edges fall between other pixels.
    check_within("emoji-capture", &cpu, &again, 1.0, 0.01, Some(0.1));
}
