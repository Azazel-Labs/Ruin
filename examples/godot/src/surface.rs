//! Where a page shows: a canvas item of Ruin's own, under the control's own drawing.
//!
//! The control's `draw` signal and `_draw` stay the game's, and so do its material and texture filter: the page's
//! premultiplied colors need a blend mode and a filter that the game's own drawing on the control doesn't.

use godot::classes::rendering_server::CanvasItemTextureFilter;
use godot::classes::{RenderingServer, Shader, ShaderMaterial, Texture2D};
use godot::prelude::*;

/// Both the GPU's targets and the CPU's uploads are premultiplied. Godot multiplies a texture by the control's
/// `modulate`, whose color isn't, so a page fading out would glow without this.
const SHADER: &str = "shader_type canvas_item;
render_mode blend_premul_alpha;
void vertex() {
	COLOR.rgb *= COLOR.a;
}
";

pub struct Surface {
    item: Rid,
    /// Keeps the material the item draws with alive.
    _material: Gd<ShaderMaterial>,
    /// What it draws now: the textures, their size and the color they're multiplied by.
    drawn: Option<(Vec<InstanceId>, Vector2, Color)>,
    /// Whether a pixel of the page is a pixel of the screen, as far as it knows.
    exact: bool,
}

impl Surface {
    pub fn new() -> Surface {
        let mut shader = Shader::new_gd();
        shader.set_code(SHADER);
        let mut material = ShaderMaterial::new_gd();
        material.set_shader(&shader);
        let mut server = RenderingServer::singleton();
        let item = server.canvas_item_create();
        server.canvas_item_set_material(item, material.get_rid());
        // The page is drawn as big as it's on the screen: a pixel is a pixel.
        server.canvas_item_set_default_texture_filter(item, CanvasItemTextureFilter::NEAREST);
        server.canvas_item_set_draw_behind_parent(item, true);
        Surface {
            item,
            _material: material,
            drawn: None,
            exact: true,
        }
    }

    /// Shows it in canvas item `parent`, behind what that draws itself.
    pub fn show_in(&self, parent: Rid) {
        RenderingServer::singleton().canvas_item_set_parent(self.item, parent);
    }

    /// Says whether a pixel of the page is one of the screen. In a window that Godot stretches it can be a part of one off,
    /// where taking the nearest would leave out a row here and there.
    pub fn set_exact(&mut self, exact: bool) {
        if self.exact != exact {
            self.exact = exact;
            let filter = if exact {
                CanvasItemTextureFilter::NEAREST
            } else {
                CanvasItemTextureFilter::LINEAR
            };
            RenderingServer::singleton().canvas_item_set_default_texture_filter(self.item, filter);
        }
    }

    /// Draws `textures` over each other, each filling `size`, instead of what it drew before. It has nothing to do when
    /// that's the same and no texture's picture `changed`. When one did, it draws again although Godot would show the
    /// new picture anyway: a game in low processor mode only shows a frame when something was drawn.
    pub fn draw(&mut self, textures: &[Gd<Texture2D>], size: Vector2, modulate: Color, changed: bool) {
        let drawn = (textures.iter().map(Gd::instance_id).collect(), size, modulate);
        if !changed && self.drawn.as_ref() == Some(&drawn) {
            return;
        }
        self.drawn = Some(drawn);
        RenderingServer::singleton().canvas_item_clear(self.item);
        let rect = Rect2::new(Vector2::ZERO, size);
        for texture in textures {
            texture.draw_rect_ex(self.item, rect, false).modulate(modulate).done();
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        RenderingServer::singleton().free_rid(self.item);
    }
}
