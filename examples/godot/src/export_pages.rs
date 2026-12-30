//! Cooks the game's pages as Godot exports it, so that it reads them rather than parse them: each `menu.html` that's exported
//! gets a `menu.html.cooked` beside it in the game, never in the project. It's in the editor alone.
//!
//! Every export cooks them anew, so a page or a Ruin that changed leaves nothing old.

use godot::classes::{EditorExportPlugin, IEditorExportPlugin};
use godot::prelude::*;
use ruin::{PageFiles, Severity, cook};

use crate::files;

#[derive(GodotClass)]
#[class(tool, internal, init, base = EditorExportPlugin)]
pub struct RuinPageExport {
    base: Base<EditorExportPlugin>,
}

#[godot_api]
impl IEditorExportPlugin for RuinPageExport {
    fn get_name(&self) -> GString {
        "RuinPages".into()
    }

    // Godot asks for these three only of a plugin that changes the project's resources; this one doesn't.
    fn customize_resource(&mut self, _resource: Gd<Resource>, _path: GString) -> Option<Gd<Resource>> {
        None
    }

    fn customize_scene(&mut self, _scene: Gd<Node>, _path: GString) -> Option<Gd<Node>> {
        None
    }

    fn get_customization_configuration_hash(&self) -> u64 {
        0
    }

    fn export_file(&mut self, path: GString, _type: GString, _features: PackedStringArray) {
        let path = path.to_string();
        if !path.to_ascii_lowercase().ends_with(".html") {
            return;
        }
        let page = match PageFiles::open(&path, files::read) {
            Ok((page, _)) => page,
            Err(why) => {
                godot_warn!("Ruin can't cook {path}: {why}");
                return;
            }
        };
        let found = page.diagnostics();
        if !found.is_empty() {
            let text = page.render_diagnostics(&found);
            if found.iter().any(|d| d.severity == Severity::Error) {
                godot_error!("Ruin: {text}");
            } else {
                godot_warn!("Ruin: {text}");
            }
        }
        let bytes = PackedByteArray::from(page.cook());
        self.base_mut().add_file(&cook::beside(&path), &bytes, false);
    }
}
