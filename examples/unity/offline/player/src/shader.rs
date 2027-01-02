//! A stage of a pass, from the SPIR-V dxc made, with what it reads by the names the engine's code binds it by.

use std::borrow::Cow;
use std::path::Path;

use wgpu::naga;

/// Something a stage reads. Its binding is its place in [`Stage::vars`].
pub enum Kind {
    /// What HLSL has outside any buffer: each one's name, the byte it's at and its size.
    Values {
        size: u32,
        members: Vec<(String, u32, u32)>,
    },
    Buffer(String),
    Texture(String, wgpu::TextureViewDimension),
    Sampler(String),
}

pub struct Stage {
    pub module: wgpu::ShaderModule,
    pub entry: String,
    pub vars: Vec<Kind>,
}

/// SPIR-V's numbers for OpDecorate, and for what it says of a binding.
const DECORATE: u32 = 71;
const BINDING: u32 = 33;
const DESCRIPTOR_SET: u32 = 34;

impl Stage {
    /// The stage in `file`, whose entry point is `entry`, with its bindings in group `group`.
    pub fn new(device: &wgpu::Device, file: &Path, entry: &str, group: u32) -> Stage {
        let bytes = std::fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let mut words: Vec<u32> = bytes.as_chunks().0.iter().map(|w| u32::from_le_bytes(*w)).collect();
        // wgpu numbers a layout's bindings one after another from 0, in the order they're given.
        let mut places = Vec::new();
        let mut at = 5;
        while at < words.len() {
            let (op, len) = (words[at] & 0xffff, words[at] as usize >> 16);
            if op == DECORATE && words[at + 2] == DESCRIPTOR_SET {
                words[at + 3] = group;
            } else if op == DECORATE && words[at + 2] == BINDING {
                places.push((words[at + 3], at + 3));
            }
            at += len;
        }
        places.sort_unstable();
        for (new, (_, at)) in (0..).zip(&places) {
            words[*at] = new;
        }
        // naga reads what the bindings are and what they're called.
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let module = naga::front::spv::parse_u8_slice(&bytes, &Default::default())
            .unwrap_or_else(|e| panic!("{}: {e:?}", file.display()));
        let mut vars: Vec<(u32, Kind)> = (module.global_variables.iter())
            .filter_map(|(_, var)| Some((var.binding.as_ref()?.binding, kind(&module, var))))
            .collect();
        vars.sort_unstable_by_key(|(binding, _)| *binding);
        assert!(
            (0..).zip(&vars).all(|(i, (binding, _))| i == *binding),
            "every binding is found"
        );
        // SAFETY: dxc made it, for Vulkan, and its bindings are those of the layout made from `vars`. wgpu's own reader of
        // SPIR-V doesn't take all that dxc writes.
        let module = unsafe {
            device.create_shader_module_passthrough(wgpu::ShaderModuleDescriptorPassthrough {
                label: file.to_str(),
                entry_points: Cow::Owned(vec![wgpu::PassthroughShaderEntryPoint {
                    name: entry.to_owned().into(),
                    workgroup_size: (0, 0, 0),
                }]),
                spirv: Some(Cow::Owned(words)),
                ..Default::default()
            })
        };
        Stage {
            module,
            entry: entry.to_owned(),
            vars: vars.into_iter().map(|(_, kind)| kind).collect(),
        }
    }
}

fn kind(module: &naga::Module, var: &naga::GlobalVariable) -> Kind {
    let name = var.name.clone().expect("dxc keeps names");
    match (&module.types[var.ty].inner, var.space) {
        (naga::TypeInner::Struct { members, span }, naga::AddressSpace::Uniform) => {
            let members = members.iter().map(|m| {
                let size = module.types[m.ty].inner.size(module.to_ctx());
                (m.name.clone().expect("dxc keeps names"), m.offset, size)
            });
            Kind::Values {
                size: *span,
                members: members.collect(),
            }
        }
        (naga::TypeInner::Image { arrayed, .. }, _) => Kind::Texture(
            name,
            if *arrayed {
                wgpu::TextureViewDimension::D2Array
            } else {
                wgpu::TextureViewDimension::D2
            },
        ),
        (naga::TypeInner::Sampler { .. }, _) => Kind::Sampler(name),
        _ => Kind::Buffer(name),
    }
}
