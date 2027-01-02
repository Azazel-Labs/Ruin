//! Puts Ruin's compiled shaders in a game as Godot exports it. It's in the editor alone.

use godot::classes::{EditorExportPlugin, EditorPlugin, IEditorExportPlugin, IEditorPlugin, ProjectSettings};

use super::*;
use crate::export_pages::RuinPageExport;
use crate::language::RuinPageWords;

/// Gives the editor [`RuinShaderExport`], what cooks the game's pages and what lists their words for translators.
#[derive(GodotClass)]
#[class(tool, internal, init, base = EditorPlugin)]
struct RuinEditorPlugin {
    export: Option<Gd<RuinShaderExport>>,
    pages: Option<Gd<RuinPageExport>>,
    words: Option<Gd<RuinPageWords>>,
    base: Base<EditorPlugin>,
}

#[godot_api]
impl IEditorPlugin for RuinEditorPlugin {
    fn enter_tree(&mut self) {
        let export = RuinShaderExport::new_gd();
        self.base_mut().add_export_plugin(&export);
        self.export = Some(export);
        let pages = RuinPageExport::new_gd();
        self.base_mut().add_export_plugin(&pages);
        self.pages = Some(pages);
        let words = RuinPageWords::new_gd();
        self.base_mut().add_translation_parser_plugin(&words);
        self.words = Some(words);
    }

    fn exit_tree(&mut self) {
        if let Some(export) = self.export.take() {
            self.base_mut().remove_export_plugin(&export);
        }
        if let Some(pages) = self.pages.take() {
            self.base_mut().remove_export_plugin(&pages);
        }
        if let Some(words) = self.words.take() {
            self.base_mut().remove_translation_parser_plugin(&words);
        }
    }
}

/// Adds the shaders to each game that's exported, compiled for the drivers it can run on: the one the editor runs on,
/// and any other the project was run on before.
#[derive(GodotClass)]
#[class(tool, internal, init, base = EditorExportPlugin)]
struct RuinShaderExport {
    base: Base<EditorExportPlugin>,
}

#[godot_api]
impl IEditorExportPlugin for RuinShaderExport {
    fn get_name(&self) -> GString {
        "RuinShaders".into()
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

    fn export_begin(&mut self, features: PackedStringArray, _is_debug: bool, _path: GString, _flags: u32) {
        if self
            .base()
            .get_export_preset()
            .is_some_and(|preset| preset.is_dedicated_server())
        {
            return;
        }
        let has = |feature: &str| features.contains(feature);
        let mut has_direct3d = false;
        for driver in DRIVERS.into_iter().filter(|driver| runs_on(driver, &has)) {
            let Some(key) = Key::of(driver) else { continue };
            let Some(compiled) = compiled(&key) else { continue };
            for (shader, compiled) in shader::all().zip(&compiled) {
                self.base_mut().add_file(&key.path(PROJECT, shader), compiled, false);
            }
            has_direct3d |= driver == "d3d12";
        }
        // Only there does a game without them wait long enough to notice.
        if !has_direct3d && has("windows") && self.uses_direct3d() {
            godot_warn!(
                "This game draws with Direct3D 12 and Ruin's shaders aren't compiled in it, so its first start takes \
                 seconds longer. To compile them, export from an editor that runs on Direct3D 12 \
                 (--rendering-driver d3d12), without --headless."
            );
        }
    }
}

impl RuinShaderExport {
    /// Whether the game exported for Windows draws with Direct3D 12.
    fn uses_direct3d(&self) -> bool {
        let settings = ProjectSettings::singleton();
        let setting = |name: &str| {
            // Godot 4.6 and later: the setting as the preset's features have it.
            let of_preset = self.base().get_export_preset().and_then(|mut preset| {
                preset
                    .has_method("get_project_setting")
                    .then(|| preset.call("get_project_setting", &[name.to_variant()]))
            });
            of_preset
                .unwrap_or_else(|| settings.get_setting(&format!("{name}.windows")))
                .to_string()
        };
        setting("rendering/rendering_device/driver") == "d3d12"
            && settings.get_setting("rendering/renderer/rendering_method").to_string() != "gl_compatibility"
    }
}

/// The shaders compiled for `key`'s driver: what the project keeps of them, and the rest compiled now, when the editor
/// runs on that driver.
fn compiled(key: &Key) -> Option<Vec<PackedByteArray>> {
    let kept: Vec<Option<PackedByteArray>> = shader::all()
        .map(|shader| {
            let path = key.path(PROJECT, shader);
            let exists = FileAccess::file_exists(&path);
            exists
                .then(|| FileAccess::get_file_as_bytes(&path))
                .filter(|kept| !kept.is_empty())
        })
        .collect();
    let server = RenderingServer::singleton();
    let rd = server
        .get_rendering_device()
        .filter(|_| server.get_current_rendering_driver_name().to_string() == key.driver);
    if rd.is_none() && kept.iter().any(Option::is_none) {
        return None;
    }
    // All at once: each takes seconds on Direct3D 12.
    let jobs: Vec<Option<Job>> = kept
        .iter()
        .zip(shader::all())
        .map(|(kept, shader)| rd.as_ref().filter(|_| kept.is_none()).map(|rd| compile(rd, shader)))
        .collect();
    let all: Vec<_> = kept
        .into_iter()
        .zip(jobs)
        .zip(shader::all())
        .map(|((kept, job), shader)| {
            let Some(job) = job else { return kept };
            let compiled = job.wait().try_to::<PackedByteArray>().ok().filter(|c| !c.is_empty())?;
            key.keep_in(PROJECT, shader, &compiled);
            Some(compiled)
        })
        .collect();
    all.into_iter().collect()
}

/// Whether a game with these features can run on `driver`.
fn runs_on(driver: &str, has: &dyn Fn(&str) -> bool) -> bool {
    match driver {
        "d3d12" => has("windows"),
        "vulkan" => !["web", "macos", "ios", "visionos"].iter().any(|os| has(os)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::runs_on;

    #[test]
    fn shaders_go_only_where_their_driver_is() {
        let windows = |f: &str| f == "windows";
        let linux = |f: &str| f == "linux";
        let web = |f: &str| f == "web";
        assert!(runs_on("d3d12", &windows) && runs_on("vulkan", &windows));
        assert!(!runs_on("d3d12", &linux) && runs_on("vulkan", &linux));
        assert!(!runs_on("d3d12", &web) && !runs_on("vulkan", &web));
    }
}
