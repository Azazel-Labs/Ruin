//! Ruin's shaders, compiled ahead for Direct3D 12: a part of [Ruin](https://docs.rs/ruin), which uses it with its
//! feature `precompiled`.
//!
//! wgpu compiles a shader in two steps as a program runs: Microsoft's compiler (DXC, or the older FXC) makes the code
//! Direct3D 12 drivers take, and the driver makes the GPU's code of that. This crate's build script does the first step
//! while your program builds. It needs DXC, which comes with the Windows SDK; without it, or on another system, the
//! crate is empty and Ruin compiles its shaders as the program starts.
//!
//! wgpu can't check code compiled ahead, so handing it over is `unsafe`, and this crate is the one place Ruin does.
//! What's here is safe to call: it takes no compiled code from its caller, only the text of a shader, and answers
//! with what its own build made of exactly that text.
//!
//! The devices are wgpu 31's with the feature `wgpu`, else wgpu 30's with `wgpu-30`; with neither the crate is empty.
#![cfg(any(feature = "wgpu", feature = "wgpu-30"))]

#[cfg(not(feature = "wgpu"))]
extern crate wgpu_30 as wgpu;

mod key;
#[cfg(test)]
mod sources;

use std::borrow::Cow;

// Only to hold it to the releases the shaders are compiled for (Cargo.toml).
#[cfg(feature = "wgpu")]
use wgpu_hal as _;
#[cfg(feature = "wgpu-30")]
use {wgpu_30 as _, wgpu_hal_30 as _};

/// What the build script compiled: the [`key::key`] of the WGSL, the entry point, and its DXIL.
static SHADERS: &[(u128, &str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/shaders.rs"));

/// The features a device needs to take these shaders, if they're for `adapter`: ask for them with the device.
pub fn wanted_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    match adapter.get_info().backend {
        wgpu::Backend::Dx12 if !SHADERS.is_empty() => adapter.features() & wgpu::Features::PASSTHROUGH_SHADERS,
        _ => wgpu::Features::empty(),
    }
}

/// A WGSL source of Ruin's, compiled ahead for a device.
#[derive(Debug, Clone)]
pub struct Compiled {
    device: wgpu::Device,
    key: u128,
}

impl Compiled {
    /// `wgsl` compiled ahead for `device`, or `None` when this crate's build compiled another text, the device isn't
    /// Direct3D 12's, or it wasn't made with [`wanted_features`].
    pub fn of(device: &wgpu::Device, wgsl: &str) -> Option<Compiled> {
        if device.adapter_info().backend != wgpu::Backend::Dx12
            || !device.features().contains(wgpu::Features::PASSTHROUGH_SHADERS)
        {
            return None;
        }
        let key = key::key(wgsl);
        SHADERS.iter().any(|s| s.0 == key).then(|| Compiled {
            device: device.clone(),
            key,
        })
    }

    /// The module with the entry point `entry` alone, or `None` when it wasn't compiled.
    ///
    /// Make its pipeline in an error scope, and with the WGSL when that fails: Direct3D 12 GPUs older than shader model
    /// 6 take no DXIL, which wgpu doesn't tell.
    pub fn module(&self, entry: &'static str) -> Option<wgpu::ShaderModule> {
        let (_, name, dxil) = SHADERS.iter().find(|s| s.0 == self.key && s.1 == entry)?;
        let desc = wgpu::ShaderModuleDescriptorPassthrough {
            label: Some(name),
            entry_points: Cow::Owned(vec![wgpu::PassthroughShaderEntryPoint {
                name: Cow::Borrowed(name),
                workgroup_size: (0, 0, 0),
            }]),
            dxil: Some(Cow::Borrowed(dxil)),
            ..Default::default()
        };
        // SAFETY: wgpu passes this on without looking at it, so it must be what wgpu would have made itself. It is:
        // - It's DXIL, for Direct3D 12, and the device is one of that backend's (`Compiled::of`).
        // - Nobody can hand us other code. `SHADERS` is private, and is what this crate's build script compiled from
        //   Ruin's WGSL, after naga had validated it as wgpu does.
        // - It has the checks wgpu puts in shaders it compiles, against reading past a buffer and looping forever:
        //   the build script translates with wgpu's own translator, wgpu 31's for both, and its default options.
        // - Its registers are the ones wgpu gives Ruin's bindings in the releases Cargo.toml allows, and no other
        //   release can be used with this crate. Direct3D checks them, and the vertices it's fed, against the
        //   pipeline it's put in, and refuses one that doesn't fit: that's an error, not undefined behavior. One of
        //   the same kind in another's place would read the wrong buffer or texture, within its bounds.
        #[allow(unsafe_code)]
        let module = unsafe { self.device.create_shader_module_passthrough(desc) };
        Some(module)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With DXC when this was built, every entry point is compiled, each once.
    #[test]
    fn every_entry_point_is_compiled_or_none_is() {
        if SHADERS.is_empty() {
            assert!(
                std::env::var_os("RUIN_NEEDS_DXC").is_none() || cfg!(not(windows)),
                "no shaders were compiled ahead"
            );
            return;
        }
        let count = if cfg!(feature = "linear") { 6 } else { 3 };
        let mut listed = 0;
        for source in &sources::SOURCES[..count] {
            for entry in std::iter::once(&source.vertex).chain(source.fragments) {
                let key = key::key(source.wgsl);
                let built: Vec<_> = SHADERS.iter().filter(|s| s.0 == key && s.1 == *entry).collect();
                assert_eq!(built.len(), 1, "{}'s {entry}", source.name);
                assert!(
                    built[0].2.starts_with(b"DXBC"),
                    "{}'s {entry} is Direct3D's",
                    source.name
                );
                listed += 1;
            }
        }
        assert_eq!(SHADERS.len(), listed);
    }
}
