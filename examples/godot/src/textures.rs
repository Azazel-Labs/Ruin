//! Textures of the game's as pictures on a page: `RuinView.set_image_texture`.

use std::collections::BTreeMap;
use std::sync::Arc;

use godot::classes::Texture2D;
use godot::classes::image::Format;
use godot::prelude::*;
use ruin::image::Image;

use crate::gpu::pictures::game_texture;
use crate::page::Page;

/// What a texture's alpha means where it's a picture on a page: `RuinView.OPAQUE` or `RuinView.TRANSPARENT`. They're 0 and
/// 1, as the `false` and `true` were that games said before there were names for them. An int, as godot-rust takes no
/// default for a type of Ruin's own; csharp.py has an enum for it.
pub type Alpha = i32;

/// A texture given to an address of the page's.
struct Given {
    texture: Gd<Texture2D>,
    transparent: bool,
    key: u64,
    /// What the open page's document was told of it: its texture on the RenderingDevice, its size and its mip levels.
    told: Option<(Rid, (u32, u32), u32)>,
}

/// The game's textures by the address (`src`, `url()`) the page's markup and styles draw them by. They stay as another
/// page opens.
#[derive(Default)]
pub struct Textures {
    given: BTreeMap<String, Given>,
    gone: Vec<String>,
    keys: u64,
}

impl Textures {
    pub fn set(&mut self, src: String, texture: Option<Gd<Texture2D>>, transparent: bool) {
        self.keys += 1;
        let given = texture.map(|texture| Given {
            texture,
            transparent,
            key: self.keys,
            told: None,
        });
        match given {
            Some(given) => drop(self.given.insert(src, given)),
            None => {
                self.given.remove(&src);
                self.gone.push(src);
            }
        }
    }

    /// The page opened again: it knows of none.
    pub fn close(&mut self) {
        self.gone.clear();
        for given in self.given.values_mut() {
            given.told = None;
        }
    }

    /// Tells `page` of the textures that are new, or another size than they were, before its frame.
    pub fn flush(&mut self, page: &mut Page) {
        for src in self.gone.drain(..) {
            page.doc.remove_image(&src);
        }
        for (src, given) in &mut self.given {
            let image = if let Some(gpu) = page.gpu() {
                // A viewport that hasn't drawn yet has no texture: it's looked for again next frame.
                let Some(on_device) = game_texture(&given.texture) else {
                    continue;
                };
                let (rid, size, mut texels) = (on_device.rid, on_device.size, on_device.texels);
                gpu.pictures.game.insert(given.key, rid);
                let now = Some((rid, size, texels.levels));
                if std::mem::replace(&mut given.told, now) == now {
                    continue;
                }
                texels.opaque = !given.transparent && !given.texture.has_alpha();
                Image::external(size.0, size.1, given.key).map(|image| image.with_texels(texels))
            } else {
                // The CPU draws the texture as it was when it was given.
                let now = Some((Rid::Invalid, (0, 0), 0));
                if std::mem::replace(&mut given.told, now) == now {
                    continue;
                }
                let Some(mut picture) = given.texture.get_image() else {
                    given.told = None;
                    continue;
                };
                if picture.is_compressed() {
                    picture.decompress();
                }
                picture.clear_mipmaps();
                picture.convert(Format::RGBA8);
                let (w, h) = (picture.get_width() as u32, picture.get_height() as u32);
                Image::from_rgba8(w, h, picture.get_data().to_vec())
            };
            match image {
                Ok(image) => _ = page.doc.set_image(src, Arc::new(image)),
                Err(e) => godot_warn!("Ruin can't draw the texture of {src}: {e}"),
            }
        }
    }
}
