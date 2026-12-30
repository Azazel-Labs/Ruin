//! Ruin's shaders compiled for Godot's driver ahead of time, as Godot's Shader Baker does for its own (it takes only
//! the engine's shaders and materials, so the extension brings its own).
//!
//! Direct3D 12 needs it: there Godot translates SPIR-V to DXIL each time a shader is made, which takes seconds for
//! Ruin's paint shader. [`crate::gpu::programs`] looks for the compiled shader in two places ([`Key::find`]), and compiles
//! it when neither has it:
//!
//! - `res://.godot/ruin`, where exporting the game puts it ([`export`]). A project that's run before it's
//!   exported keeps what it compiled there too, so only its first run waits.
//! - `user://ruin_shaders`, where an exported game keeps what it had to compile itself: one exported with `--headless`,
//!   say, where Godot has no RenderingDevice to compile with.
//!
//! What's compiled depends on the driver, the Godot build and Ruin's shaders, so all three name its folder. It
//! doesn't depend on the GPU: that part, the pipelines, only the player's own driver can compile.

use godot::classes::file_access::ModeFlags;
use godot::classes::rendering_device::ShaderStage;
use godot::classes::{DirAccess, Engine, FileAccess, Os, RdShaderSpirv, RenderingDevice, RenderingServer};
use godot::global::Error;
use godot::prelude::*;

use crate::background::Job;
use crate::shader::{self, Shader};

pub mod export;

const PROJECT: &str = "res://.godot/ruin";
const USER: &str = "user://ruin_shaders";

/// The drivers whose compiled shaders work on every PC. Metal's are for one Mac's GPU and system.
const DRIVERS: [&str; 2] = ["d3d12", "vulkan"];

/// Where [`Key::find`] looks, in order.
const ROOTS: [&str; 2] = [PROJECT, USER];

/// `shader` as RenderingDevice takes it, to compile.
pub fn spirv(shader: &Shader) -> Gd<RdShaderSpirv> {
    let mut spirv = RdShaderSpirv::new_gd();
    spirv.set_stage_bytecode(ShaderStage::VERTEX, &PackedByteArray::from(shader.vertex));
    spirv.set_stage_bytecode(ShaderStage::FRAGMENT, &PackedByteArray::from(shader.fragment));
    spirv
}

/// Compiles `shader` for `rd`'s driver: the job returns the bytes, none when Godot can't.
pub fn compile(rd: &Gd<RenderingDevice>, shader: &Shader) -> Job {
    let args = [spirv(shader).to_variant(), shader.name.to_variant()];
    Job::start(rd, "shader_compile_binary_from_spirv", &args)
}

/// What a compiled shader is good for: its folder's name, `<driver>-<Godot's build>-<Ruin's shaders>`.
pub struct Key {
    driver: String,
    folder: String,
}

impl Key {
    /// This run's, or None when its driver's shaders are for this computer alone, or there's no RenderingDevice.
    pub fn of_this_run() -> Option<Key> {
        let driver = RenderingServer::singleton()
            .get_current_rendering_driver_name()
            .to_string();
        DRIVERS.contains(&driver.as_str()).then(|| Key::of(&driver)).flatten()
    }

    /// This Godot's, on `driver`.
    fn of(driver: &str) -> Option<Key> {
        // The commit Godot was built from, the same for an editor and its export templates.
        let version = Engine::singleton().get_version_info();
        let of = |key: &str| version.get(key).map(|v| v.to_string()).filter(|v| !v.is_empty());
        Some(Key::new(driver, &of("hash").or_else(|| of("string"))?))
    }

    fn new(driver: &str, build: &str) -> Key {
        // A version's name can have spaces and brackets.
        let build: String = build
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '_' })
            .collect();
        Key {
            driver: driver.to_owned(),
            folder: format!("{driver}-{build}-{}", shader::HASH),
        }
    }

    /// `shader` compiled, from the first of the places it may be kept in, after skipping `skip` of them, and how many
    /// to skip to look past it.
    pub fn find(&self, shader: &Shader, skip: usize) -> Option<(PackedByteArray, usize)> {
        ROOTS.iter().enumerate().skip(skip).find_map(|(i, root)| {
            let path = self.path(root, shader);
            FileAccess::file_exists(&path).then(|| (FileAccess::get_file_as_bytes(&path), i + 1))
        })
    }

    /// Keeps `compiled` for the next run. When it can't be written, that one compiles it again.
    pub fn keep(&self, shader: &Shader, compiled: &PackedByteArray) {
        let in_project = FileAccess::file_exists("res://project.godot") && self.keep_in(PROJECT, shader, compiled);
        if !in_project {
            self.keep_in(USER, shader, compiled);
        }
    }

    fn path(&self, root: &str, shader: &Shader) -> String {
        format!("{root}/{}/{}.shader", self.folder, shader.name)
    }

    /// Keeps `compiled` in `root`, in place of what other versions of Godot or Ruin compiled for the driver.
    /// Whether it could.
    fn keep_in(&self, root: &str, shader: &Shader, compiled: &PackedByteArray) -> bool {
        DirAccess::make_dir_recursive_absolute(&format!("{root}/{}", self.folder));
        for old in DirAccess::get_directories_at(root).as_slice() {
            let old = old.to_string();
            if self.replaces(&old) {
                let folder = format!("{root}/{old}");
                for file in DirAccess::get_files_at(&folder).as_slice() {
                    DirAccess::remove_absolute(&format!("{folder}/{file}"));
                }
                DirAccess::remove_absolute(&folder);
            }
        }
        // Written beside its place and moved there, so a game that stops halfway leaves no half a shader.
        let path = self.path(root, shader);
        let part = format!("{path}.{}.part", Os::singleton().get_process_id());
        let Some(mut file) = FileAccess::open(&part, ModeFlags::WRITE) else {
            return false;
        };
        let whole = file.store_buffer(compiled);
        file.close();
        if whole && DirAccess::rename_absolute(&part, &path) == Error::OK {
            return true;
        }
        DirAccess::remove_absolute(&part);
        false
    }

    /// Whether `folder` is what another version compiled for the same driver.
    fn replaces(&self, folder: &str) -> bool {
        folder != self.folder && folder.split_once('-').is_some_and(|(driver, _)| driver == self.driver)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_names_the_driver_the_godot_build_and_the_shaders() {
        let key = Key::new("d3d12", "4.7.2-stable (official)");
        assert_eq!(key.folder, format!("d3d12-4.7.2_stable__official_-{}", shader::HASH));
        assert_eq!(
            key.path(USER, &shader::SHADERS[0]),
            format!("user://ruin_shaders/{}/paint_plain.shader", key.folder)
        );
    }

    #[test]
    fn a_new_version_replaces_the_same_drivers_old_one() {
        let new = Key::new("d3d12", "abc");
        assert!(new.replaces("d3d12-def-0123"));
        assert!(!new.replaces(&new.folder));
        assert!(!new.replaces("vulkan-def-0123"));
        assert!(!new.replaces("something else"));
    }
}
