//! Pictures' textures: every picture bigger than an icon has one of its own, freed when nothing draws it, and a texture
//! of the game's (a SubViewport's, a camera's, any `Texture2D`) is drawn from as it is, never copied.

use std::collections::BTreeMap;

use godot::classes::rendering_device::{DataFormat, TextureUsageBits, UniformType};
use godot::classes::{RdTextureView, RenderingDevice, RenderingServer, Texture2D};
use godot::prelude::*;
use ruin::image::{Format, Texels};
use ruin::render::{RenderCore, TextureWrite};

use super::views::Drawn;
use super::{Gpu, free_texture, make_texture, uniform};

#[derive(Clone, Copy, PartialEq)]
enum Picture {
    /// One made for a picture of the page's.
    Own(Rid),
    /// One a 3D view was drawn into.
    View(Drawn),
    /// The game's by its key, and the mip level it's read from.
    Game(u64, u32),
}

impl Picture {
    /// Frees what's Ruin's of it.
    fn free(self, rd: &mut Gd<RenderingDevice>) {
        match self {
            Picture::Own(rid) => free_texture(rd, rid),
            Picture::View(drawn) => drawn.free(rd),
            Picture::Game(..) => {}
        }
    }
}

/// A backend's pictures, by the ids the core's draws name.
#[derive(Default)]
pub struct Pictures {
    textures: BTreeMap<u32, Picture>,
    /// The game's textures on the RenderingDevice, by the keys their images have ([`ruin::image::Image::external`]).
    pub game: BTreeMap<u64, Rid>,
    /// Views of one mip level of the game's textures.
    views: Vec<((Rid, u32), Rid)>,
    /// Group 2 of the paint programs, by the shader it's for and the texture it binds.
    sets: Vec<((Rid, Rid), Rid)>,
}

impl Pictures {
    /// Whether the page draws a texture of the game's, which may change without the page changing.
    pub fn draws_the_games(&self) -> bool {
        self.textures.values().any(|t| matches!(t, Picture::Game(..)))
    }
}

/// What a texture of the game's is on the RenderingDevice: its size, and how its texels are read.
pub struct GameTexture {
    pub rid: Rid,
    pub size: (u32, u32),
    pub texels: Texels,
}

/// `texture` on the RenderingDevice: `None` while it has no picture yet, or without a RenderingDevice.
pub fn game_texture(texture: &Gd<Texture2D>) -> Option<GameTexture> {
    let server = RenderingServer::singleton();
    let mut rd = server.get_rendering_device()?;
    let rid = server.texture_get_rd_texture(texture.get_rid());
    if !rid.is_valid() || !rd.texture_is_valid(rid) {
        return None;
    }
    let format = rd.texture_get_format(rid)?;
    // Godot blends a viewport's transparent picture into it, which leaves it premultiplied; a file's isn't.
    let drawn = texture.is_class("ViewportTexture") || texture.is_class("Texture2DRD");
    Some(GameTexture {
        rid,
        size: (format.get_width(), format.get_height()),
        texels: Texels {
            levels: format.get_mipmaps(),
            linear: matches!(
                format.get_format(),
                DataFormat::R16G16B16A16_SFLOAT | DataFormat::R32G32B32A32_SFLOAT | DataFormat::R8G8B8A8_SRGB
            ),
            straight: !drawn,
            opaque: false,
        },
    })
}

fn block_format(format: Format) -> DataFormat {
    match format {
        Format::Bc1 | Format::Bc1Opaque => DataFormat::BC1_RGBA_UNORM_BLOCK,
        Format::Bc2 => DataFormat::BC2_UNORM_BLOCK,
        Format::Bc3 => DataFormat::BC3_UNORM_BLOCK,
        Format::Bc4 => DataFormat::BC4_UNORM_BLOCK,
        Format::Bc5 => DataFormat::BC5_UNORM_BLOCK,
        Format::Bc6h => DataFormat::BC6H_UFLOAT_BLOCK,
        Format::Bc7 => DataFormat::BC7_UNORM_BLOCK,
    }
}

const USAGE: TextureUsageBits = TextureUsageBits::SAMPLING_BIT;

/// Whether the graphics card reads BC1 to BC7, so pictures made of them stay as they are.
pub fn reads_blocks(rd: &Gd<RenderingDevice>) -> bool {
    [
        Format::Bc1,
        Format::Bc2,
        Format::Bc3,
        Format::Bc4,
        Format::Bc5,
        Format::Bc6h,
        Format::Bc7,
    ]
    .into_iter()
    .all(|f| rd.texture_is_format_supported_for_usage(block_format(f), USAGE))
}

impl Gpu {
    /// Whether the graphics card reads block-compressed textures, for [`RenderCore::set_reads_blocks`].
    pub fn reads_blocks(&self) -> bool {
        reads_blocks(&self.rd)
    }

    /// Lets go of the textures nothing draws any more, makes those that are new, and draws the 3D views that changed.
    pub(super) fn copy_pictures(&mut self, core: &RenderCore) {
        for id in core.texture_drops() {
            if let Some(old) = self.pictures.textures.remove(id) {
                self.free_picture(old);
            }
        }
        let games = |w: &TextureWrite<'_>, pictures: &Pictures| w.key.filter(|key| pictures.game.contains_key(key));
        let views = core.texture_writes().filter(|w| games(w, &self.pictures).is_none());
        self.views.update(&mut self.rd, core, views);
        let mut drew = false;
        for w in core.texture_writes() {
            let old = self.pictures.textures.get(&w.id).copied();
            let into = match old {
                Some(Picture::View(drawn)) => Some(drawn),
                _ => None,
            };
            let picture = if let Some(key) = games(&w, &self.pictures) {
                Picture::Game(key, w.level)
            } else if let Some(drawn) = self.views.draw(&mut self.rd, w.id, into) {
                drew = true;
                Picture::View(drawn)
            } else {
                let (format, size) = match w.format {
                    Some(f) => (
                        block_format(f),
                        (w.width.next_multiple_of(4), w.height.next_multiple_of(4)),
                    ),
                    None => (DataFormat::R8G8B8A8_UNORM, (w.width, w.height)),
                };
                Picture::Own(make_texture(&mut self.rd, format, size, USAGE, Some(&w.bytes())))
            };
            if old != Some(picture) {
                self.pictures.textures.insert(w.id, picture);
                if let Some(old) = old {
                    self.free_picture(old);
                }
            }
        }
        let views = self.pictures.textures.values().filter_map(|p| match p {
            Picture::View(drawn) => Some(*drawn),
            _ => None,
        });
        self.views.finish(&mut self.rd, drew, views);
    }

    /// The texture of id `id`: the 1x1 transparent one for a texture of the game's that's gone.
    pub(super) fn picture(&mut self, id: u32) -> Rid {
        let rid = match self.pictures.textures.get(&id) {
            Some(&Picture::Own(rid)) => rid,
            Some(&Picture::View(drawn)) => drawn.texture,
            Some(&Picture::Game(key, level)) => match self.pictures.game.get(&key) {
                Some(&rid) if self.rd.texture_is_valid(rid) => self.level_of(rid, level),
                _ => self.empty,
            },
            None => self.empty,
        };
        if rid.is_valid() { rid } else { self.empty }
    }

    /// Mip level `level` of the game's texture `rid`.
    fn level_of(&mut self, rid: Rid, level: u32) -> Rid {
        if level == 0 {
            return rid;
        }
        let rd = &mut self.rd;
        // A view goes with the texture it's of.
        self.pictures.views.retain(|&(_, view)| rd.texture_is_valid(view));
        if let Some(&(_, view)) = self.pictures.views.iter().find(|(of, _)| *of == (rid, level)) {
            return view;
        }
        let view = rd.texture_create_shared_from_slice(&RdTextureView::new_gd(), rid, 0, level);
        self.pictures.views.push(((rid, level), view));
        view
    }

    /// Group 2 of a paint program: a picture's texture.
    pub(super) fn picture_set(&mut self, shader: Rid, picture: Rid) -> Rid {
        let rd = &mut self.rd;
        if let Some(&(_, set)) = self.pictures.sets.iter().find(|(of, _)| *of == (shader, picture))
            && rd.uniform_set_is_valid(set)
        {
            return set;
        }
        // Godot frees a set with what it binds: a viewport's old texture, when it's resized.
        self.pictures.sets.retain(|&(_, set)| rd.uniform_set_is_valid(set));
        let mut uniforms = Array::new();
        uniforms.push(&uniform(UniformType::TEXTURE, 0, picture));
        let set = self.rd.uniform_set_create(&uniforms, shader, 2);
        self.pictures.sets.push(((shader, picture), set));
        set
    }

    fn free_picture(&mut self, picture: Picture) {
        let rid = match picture {
            Picture::Own(rid) => rid,
            Picture::View(drawn) => drawn.texture,
            Picture::Game(..) => return,
        };
        let rd = &mut self.rd;
        self.pictures.sets.retain(|&((_, of), set)| {
            if of == rid && rd.uniform_set_is_valid(set) {
                rd.free_rid(set);
            }
            of != rid
        });
        picture.free(rd);
    }

    /// Frees all that's here, but the game's own textures.
    pub(super) fn free_pictures(&mut self) {
        let Pictures {
            textures, views, sets, ..
        } = std::mem::take(&mut self.pictures);
        for (_, set) in sets {
            if self.rd.uniform_set_is_valid(set) {
                self.rd.free_rid(set);
            }
        }
        for picture in textures.into_values() {
            picture.free(&mut self.rd);
        }
        for (_, view) in views {
            free_texture(&mut self.rd, view);
        }
        self.views.free(&mut self.rd);
    }
}
