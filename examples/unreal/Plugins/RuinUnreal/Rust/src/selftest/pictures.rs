//! Pictures with textures of their own: plain ones, BC1 to BC7 blocks the graphics card reads as they are, a texture of the
//! game's with mip levels, and a render target another page is drawn into. Each is compared with the CPU's drawing of the
//! same picture.

use std::collections::HashSet;
use std::sync::Arc;

use ruin::image::{Alpha, Format, Image, Texels};

use super::*;

/// A picture everywhere one can be: whole, cropped with round corners, at half its size, small enough to share a texture
/// with others, repeated as a background, as a mask, and through a filter and a fade.
const PAGE: &str = r##"<html><head><style>
body { margin: 0; background: #283040 }
div, img { position: absolute }
#whole { left: 4px; top: 4px; width: 128px; height: 128px }
#big { left: 140px; top: 4px; width: 200px; height: 128px; object-fit: cover; border-radius: 14px }
#half { left: 350px; top: 4px; width: 64px; height: 64px }
#icon { left: 350px; top: 80px; width: 24px; height: 24px }
#tiled { left: 4px; top: 140px; width: 200px; height: 90px; background: url(pic) 5px 3px / 90px 90px }
#mask { left: 210px; top: 140px; width: 90px; height: 90px; background: #ffcc33; mask-image: url(pic) }
#filter { left: 310px; top: 140px; width: 90px; height: 90px; filter: grayscale(1) blur(2px) }
#fade { left: 415px; top: 120px; width: 90px; height: 90px; opacity: 0.5; transform: rotate(8deg) }
</style></head><body><img id="whole" src="pic"><img id="big" src="pic"><img id="half" src="pic"><img id="icon" src="pic">
<div id="tiled"></div><div id="mask"></div><img id="filter" src="pic"><img id="fade" src="pic"></body></html>"##;

/// What's drawn into the render target that a page then shows.
const TARGET: &str = r##"<body style="margin: 0; background: #2a9d8f"><div style="margin: 20px; height: 88px;
background: linear-gradient(90deg, #e76f51, #e9c46a); border-radius: 16px; opacity: 0.9"></div></body>"##;

const VIEW: Viewport = Viewport {
    width: 520.0,
    height: 240.0,
    auto_height: false,
};
const SIDE: u32 = 128;
const GAME: &str = "selftest texture";

/// Bytes that look random, the same each time.
fn noise(n: usize) -> Vec<u8> {
    let mut seed = 7u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    (0..n).map(|_| next()).collect()
}

fn blocks(format: Format) -> Option<Image> {
    let mut bytes = noise(format.level_bytes(SIDE, SIDE));
    if format == Format::Bc7 {
        // Mode 6, which has one pair of colors with alpha.
        for block in bytes.chunks_mut(16) {
            block[0] = block[0] & 0x80 | 0x40;
        }
    }
    Image::from_blocks(SIDE, SIDE, format, vec![bytes], Alpha::Straight).ok()
}

/// RGBA texels, opaque and the same in fours, so that a half and a quarter of the size are exact.
fn squares() -> Vec<u8> {
    let texel = |i: u32| {
        let (x, y) = (i % SIDE / 4, i / SIDE / 4);
        [(x * 37) as u8, (y * 53) as u8, ((x ^ y) * 29) as u8, 255]
    };
    (0..SIDE * SIDE).flat_map(texel).collect()
}

/// The page with `image` as its picture.
fn page(image: &Arc<Image>) -> Document {
    let mut doc = Document::from_html(
        "pictures.html",
        &PAGE
            .replace("\"pic\"", &format!("\"{GAME}\""))
            .replace("url(pic)", &format!("url('{GAME}')")),
    );
    doc.set_image(GAME, image.clone());
    doc
}

/// The share of pixels that may be off and the most a pixel may be off on average in a picture of BC1 to BC5 blocks: a
/// graphics card blends a block's colors with a little more precision than eight bits, or a little less. They're the limits
/// of Ruin's own test of these pictures, in `crates/ruin/tests/gpu/picture_formats.rs`. BC7 says what every bit comes to.
const BLENDED: (f64, f64) = (0.02, 1.0);

pub fn run(base: &impl ViewBase, slot: i32) -> Vec<Outcome> {
    let mut out = Vec::new();
    let formats = [
        ("bc1", Format::Bc1),
        ("bc2", Format::Bc2),
        ("bc3", Format::Bc3),
        ("bc4", Format::Bc4),
        ("bc5", Format::Bc5),
        ("bc6h", Format::Bc6h),
        ("bc7", Format::Bc7),
    ];
    let plain = || Image::from_rgba8(SIDE, SIDE, squares()).ok();
    let made = formats.map(|(name, format)| (name, blocks(format)));
    for (name, image) in [("rgba", plain())].into_iter().chain(made) {
        let Some(image) = image else {
            out.push(failure(&format!("pictures {name}")));
            continue;
        };
        let mut doc = page(&Arc::new(image));
        let mut surface = Surface::new();
        surface.core.set_reads_blocks(base.reads_blocks());
        let blended = matches!(name, "bc1" | "bc2" | "bc3" | "bc4" | "bc5");
        let name = format!("pictures {name}");
        let mut outcome = frame(base, slot, &name, &mut doc, &mut surface, VIEW, 1.0);
        outcome.within = blended.then_some(BLENDED);
        out.push(outcome);
        base.release_slot(slot);
    }

    // A texture of the game's, with mip levels and in sRGB as most are.
    {
        let bgra: Vec<u8> = (squares().as_chunks::<4>().0.iter())
            .flat_map(|&[r, g, b, a]| [b, g, r, a])
            .collect();
        base.test_texture(GAME, -1, SIDE as i32, SIDE as i32, &bgra);
        out.push(games(base, slot, "game texture", plain(), 3));

        // A render target: what another slot drew last, here and after it's drawn again.
        let mut target = Document::from_html("target.html", TARGET);
        let mut into = Surface::new();
        for color in ["#2a9d8f", "#8f2a9d"] {
            if let Some(body) = target.body() {
                target.set_attr(body, "style", Some(&format!("margin: 0; background: {color}")));
            }
            let view = Viewport {
                width: SIDE as f32,
                height: SIDE as f32,
                auto_height: false,
            };
            out.push(frame(
                base,
                slot + 1,
                "render target",
                &mut target,
                &mut into,
                view,
                1.0,
            ));
            let drawn = cpu_image(&mut target, 1.0).and_then(|d| Image::from_rgba8(SIDE, SIDE, d.pixels).ok());
            base.test_texture(GAME, slot + 1, 0, 0, &[]);
            out.push(games(base, slot, "render target on a page", drawn, 1));
        }
        base.release_slot(slot + 1);
    }
    base.test_texture(GAME, -1, 0, 0, &[]);
    base.image_textures(false);
    out
}

/// The page with the game's texture as its picture, compared with the CPU's with `same`, of as many mip levels.
fn games(base: &impl ViewBase, slot: i32, name: &str, same: Option<Image>, levels: u32) -> Outcome {
    let texels = Texels {
        levels,
        ..Default::default()
    };
    let same = same
        .and_then(|s| s.with_texture(1).ok())
        .map(|s| Arc::new(s.with_texels(texels)));
    let Some(same) = same else { return failure(name) };
    let Some(cpu) = ({
        let mut doc = page(&same);
        doc.update(VIEW);
        cpu_image(&mut doc, 1.0)
    }) else {
        return failure(name);
    };
    let mut doc = page(&same);
    let mut surface = Surface::new();
    let mut keys = HashSet::new();
    crate::textures::flush(base, &mut doc, &mut keys, true);
    if keys.is_empty() {
        return failure(&format!("{name} (no texture)"));
    }
    surface.game = keys;
    let damage = doc.update(VIEW);
    surface.follow(&mut doc, damage, 1.0, (cpu.width, cpu.height));
    let outcome = compare(base, slot, name, &mut surface, &cpu);
    base.release_slot(slot);
    outcome
}
