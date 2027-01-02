//! Checks pictures with textures of their own: blocks the graphics card reads as they are, and textures of the game's, a
//! viewport's among them. Each frame is compared with the CPU's drawing of the same picture.

use std::sync::Arc;

use godot::classes::rendering_device::{DataFormat, TextureUsageBits};
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::{ImageTexture, RenderingServer, SubViewport, Texture2D, Texture2Drd};
use godot::prelude::*;
use ruin::Document;
use ruin::image::{Alpha, Format, Image, Texels};
use ruin::test::{Comparison, Drawing};

use crate::gpu::{Gpu, make_texture};
use crate::page::Page;
use crate::textures::Textures;

const SIZE: (u32, u32) = (520, 240);
const SIDE: u32 = 128;

/// A picture everywhere one can be: whole, cropped with round corners, at half its size, small enough to share a texture
/// with others, repeated as a background, as a mask, and through a filter and a fade.
const PAGE: &str = r#"<html><head><style>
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
<div id="tiled"></div><div id="mask"></div><img id="filter" src="pic"><img id="fade" src="pic"></body></html>"#;

/// Blocks of bytes that look random, the same each time.
fn blocks(format: Format) -> Option<Image> {
    let mut seed = 7u32;
    let mut bytes: Vec<u8> = (0..format.level_bytes(SIDE, SIDE))
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        })
        .collect();
    if format == Format::Bc7 {
        // Mode 6, which has one pair of colors with alpha.
        for block in bytes.chunks_mut(16) {
            block[0] = block[0] & 0x80 | 0x40;
        }
    }
    Image::from_blocks(SIDE, SIDE, format, vec![bytes], Alpha::Straight).ok()
}

/// RGBA texels, opaque and the same in fours, so that a half and a quarter of the size are exact.
fn squares(add: u8) -> Vec<u8> {
    let texel = |i: u32| {
        let (x, y) = (i % SIDE / 4, i / SIDE / 4);
        [(x * 37) as u8 ^ add, (y * 53) as u8, ((x ^ y) * 29) as u8, 255]
    };
    (0..SIDE * SIDE).flat_map(texel).collect()
}

fn open() -> Result<Page, String> {
    let mut page = Page::from_document(Document::from_html("pictures", PAGE), true);
    page.gpu().map_or(Err("no RenderingDevice".to_owned()), Gpu::wait)?;
    Ok(page)
}

/// The page with `image`, as the CPU draws it.
fn drawn_by_cpu(image: Arc<Image>) -> Option<ruin::Image> {
    let mut page = Page::from_document(Document::from_html("pictures", PAGE), false);
    page.doc.set_image("pic", image);
    page.frame(SIZE, 1.0, 0.0);
    page.cpu_image(1.0)
}

/// Whether a picture whose blocks are of `format` is drawn as near to the CPU's as its graphics card has to be.
///
/// A card may mix the colors between a BC1 to BC5 block's two in its own way: an RTX 2080 Ti's are up to 7 levels of 255
/// off. Direct3D's specification ("Error Tolerance" in 19.5.2) allows less than 1/255 and 0.03 of the way between the two
/// together, so 8 levels at most, and has BC7 exact. Vulkan's names no limit.
fn near(format: Option<Format>, compared: &Comparison) -> bool {
    match format {
        Some(Format::Bc1 | Format::Bc1Opaque | Format::Bc2 | Format::Bc3 | Format::Bc4 | Format::Bc5) => {
            compared.worst <= 8 && compared.within(0.02, f64::INFINITY)
        }
        Some(Format::Bc7) | None => compared.matches(),
    }
}

/// What went wrong with `page`'s picture against `want`: nothing when it's the same.
fn differs(what: &str, page: &mut Page, want: Option<ruin::Image>) -> Option<String> {
    differs_by(what, page, want, Comparison::matches)
}

/// [`differs`], with a rule of its own for what's the same.
fn differs_by(
    what: &str,
    page: &mut Page,
    want: Option<ruin::Image>,
    same: impl Fn(&Comparison) -> bool,
) -> Option<String> {
    let (Some(want), Some((w, h, pixels))) = (want, page.gpu().and_then(|g| g.read_root())) else {
        return Some(format!("{what}: no picture"));
    };
    let drawing = Drawing::premultiplied(w, h, &pixels);
    let compared = drawing.compare(&want);
    godot_print!("ruin selftest: {what}: {compared}");
    if same(&compared) {
        return None;
    }
    super::save(&drawing, &want, what);
    Some(format!("{what}: {compared}"))
}

/// The page with a texture of the game's, compared with the CPU's of the same `texels`, `levels` mip levels of them.
struct Game {
    page: Page,
    textures: Textures,
}

impl Game {
    fn new(texture: &Gd<Texture2D>) -> Result<Game, String> {
        let mut textures = Textures::default();
        textures.set("pic".to_owned(), Some(texture.clone()), false);
        Ok(Game {
            page: open()?,
            textures,
        })
    }

    fn check(&mut self, what: &str, texels: Vec<u8>, levels: u32) -> Option<String> {
        self.textures.flush(&mut self.page);
        if !self.page.frame(SIZE, 1.0, 0.0) {
            return Some(format!("{what}: it didn't draw"));
        }
        let kind = Texels {
            levels,
            ..Default::default()
        };
        let same = Image::from_rgba8(SIDE, SIDE, texels).and_then(|i| i.with_texture(1));
        let want = same.ok().and_then(|i| drawn_by_cpu(Arc::new(i.with_texels(kind))));
        differs(what, &mut self.page, want)
    }
}

/// What went wrong: nothing when it all passed. `node` is in the scene.
pub fn check(node: &mut Gd<Node>) -> Vec<String> {
    let mut failures = Vec::new();
    match run(node, &mut failures) {
        Ok(()) => {}
        Err(e) => failures.push(format!("pictures: {e}")),
    }
    failures
}

fn run(node: &mut Gd<Node>, failures: &mut Vec<String>) -> Result<(), String> {
    let formats = [
        ("BC1", Format::Bc1),
        ("BC2", Format::Bc2),
        ("BC3", Format::Bc3),
        ("BC4", Format::Bc4),
        ("BC5", Format::Bc5),
        ("BC6H", Format::Bc6h),
        ("BC7", Format::Bc7),
    ];
    let plain = Image::from_rgba8(SIDE, SIDE, squares(0)).ok();
    let pictures = formats.map(|(name, format)| (name, blocks(format)));
    for (name, image) in [("RGBA", plain)].into_iter().chain(pictures) {
        let image = Arc::new(image.ok_or("a picture that can't be made")?);
        let mut page = open()?;
        page.doc.set_image("pic", image.clone());
        page.frame(SIZE, 1.0, 0.0);
        let format = image.format();
        let near = |compared: &Comparison| near(format, compared);
        let what = format!("a picture in {name}");
        failures.extend(differs_by(&what, &mut page, drawn_by_cpu(image), near));
    }

    // A file's texture, with the mip levels Godot makes of it.
    let data = PackedByteArray::from(squares(0));
    let mut image = godot::classes::Image::create_from_data(
        SIDE as i32,
        SIDE as i32,
        false,
        godot::classes::image::Format::RGBA8,
        &data,
    )
    .ok_or("no image")?;
    image.generate_mipmaps();
    let texture = ImageTexture::create_from_image(&image).ok_or("no texture")?;
    let mut game = Game::new(&texture.upcast())?;
    failures.extend(game.check("a texture with mip levels", squares(0), 8));
    drop(game);

    // One on the graphics card alone, which changes without the page being told.
    let mut rd = RenderingServer::singleton()
        .get_rendering_device()
        .ok_or("no RenderingDevice")?;
    let usage = TextureUsageBits::SAMPLING_BIT | TextureUsageBits::CAN_UPDATE_BIT;
    let format = DataFormat::R8G8B8A8_UNORM;
    let on_device = make_texture(&mut rd, format, (SIDE, SIDE), usage, Some(&squares(0)));
    let mut texture = Texture2Drd::new_gd();
    texture.set_texture_rd_rid(on_device);
    let mut game = Game::new(&texture.clone().upcast())?;
    failures.extend(game.check("a texture on the graphics card", squares(0), 1));
    rd.texture_update(on_device, 0, &PackedByteArray::from(squares(99)));
    failures.extend(game.check("the same one, drawn again", squares(99), 1));
    drop(game);
    texture.set_texture_rd_rid(Rid::Invalid);
    rd.free_rid(on_device);

    // A viewport, as a camera draws into one.
    let mut viewport = SubViewport::new_alloc();
    viewport.set_size(Vector2i::new(SIDE as i32, SIDE as i32));
    viewport.set_update_mode(UpdateMode::ALWAYS);
    node.add_child(&viewport);
    // What a node in it would draw, which it does at the frame's end.
    let mut server = RenderingServer::singleton();
    let world = viewport.find_world_2d().ok_or("a viewport without a world")?;
    let inside = server.canvas_item_create();
    server.canvas_item_set_parent(inside, world.get_canvas());
    let whole = Rect2::new(Vector2::ZERO, Vector2::new(SIDE as f32, SIDE as f32));
    let texture = viewport.get_texture().ok_or("a viewport without a texture")?;
    let mut game = Game::new(&texture.upcast())?;
    for (what, [r, g, b]) in [
        ("a viewport", [230, 60, 20]),
        ("the viewport's next frame", [20, 90, 240]),
    ] {
        server.canvas_item_clear(inside);
        server.canvas_item_add_rect(inside, whole, Color::from_rgba8(r, g, b, 255));
        server.force_draw();
        failures.extend(game.check(what, [r, g, b, 255].repeat((SIDE * SIDE) as usize), 1));
    }
    drop(game);
    server.free_rid(inside);
    viewport.queue_free();
    Ok(())
}
