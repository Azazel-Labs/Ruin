//! Ruin in Godot 4, as a GDExtension: [`view::RuinView`], a Control that shows an HTML/CSS page drawn with
//! Godot's RenderingDevice and takes the control's input, [`panel::RuinPanel3D`], which stands one in the 3D scene, and
//! [`selftest::RuinSelftest`], which checks the GPU
//! frames against Ruin's CPU renderer.

use godot::init::InitStage;
use godot::prelude::*;

mod access;
mod background;
mod baked;
mod by_name;
mod compose;
mod data;
mod edits;
mod element;
mod elements;
mod export_pages;
mod files;
mod given;
mod gpu;
mod input;
#[cfg(feature = "inspector")]
mod inspector;
mod jobs;
mod keyboard;
mod language;
mod listen;
mod page;
mod panel;
mod scenes;
#[cfg(feature = "selftest")]
mod selftest;
mod shader;
mod surface;
mod sync;
mod textures;
mod touch;
mod view;
mod voice;

struct RuinExtension;

// SAFETY: gdext requires the extension's entry point to be an `unsafe impl`: it promises Godot loads this library
// with the GDExtension interface it was built against (api-4-4 or later), which Godot checks against the
// `compatibility_minimum` in ruin.gdextension. Nothing else in this crate is unsafe.
#[gdextension]
unsafe impl ExtensionLibrary for RuinExtension {
    fn on_stage_deinit(stage: InitStage) {
        // The nodes are gone by now, and with them the pages.
        if stage == InitStage::Scene {
            gpu::programs::stop();
            jobs::stop();
        }
    }
}
