//! What pictures' textures are bound with: each by itself, or where the GPU's shaders choose among bound textures
//! (bindless), a page of them at once, so that many pictures are one draw.
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use crate::gpu::parsed::Reads;
use crate::gpu::records;
use crate::render::{RenderCore, TEXTURES_AT_ONCE};

/// A picture's texture.
pub(crate) struct Picture {
    /// The texture, when the renderer made it (a picture's, a 3D view's, or an image's reference) rather than the host.
    pub(crate) owned: Option<wgpu::Texture>,
    view: wgpu::TextureView,
    /// What it's drawn with, where it's bound by itself.
    bind: Option<wgpu::BindGroup>,
}

/// The pictures' textures, by the core's ids ([`RenderCore::textures`]).
#[derive(Default)]
pub(crate) struct Pictures {
    held: BTreeMap<u32, Picture>,
    /// By page, where many are bound at once: the ids there, by their place, and what binds them.
    pages: Vec<Page>,
    /// The pages with other textures than their bindings have.
    changed: BTreeSet<usize>,
}

#[derive(Default)]
struct Page {
    ids: BTreeMap<usize, u32>,
    bind: Option<wgpu::BindGroup>,
}

/// Whether shaders on `device` may choose among many bound textures.
fn bindless(device: &wgpu::Device) -> bool {
    device.features().contains(BINDLESS)
        && device.limits().max_binding_array_elements_per_shader_stage >= TEXTURES_AT_ONCE
}

/// The features that takes.
pub(crate) const BINDLESS: wgpu::Features = wgpu::Features::TEXTURE_BINDING_ARRAY
    .union(wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING);

/// The limits Ruin asks of an adapter when it makes the device itself: what an old GPU has at least, textures as big as
/// the adapter's, and as many pictures bound at once as Ruin's shaders choose among, if it can. Where shaders read no
/// storage buffers, as in WebGL 2 and on phones with an OpenGL ES 3.0 driver, what WebGL 2 has: a renderer on such a
/// device keeps its records in textures.
pub fn wanted_limits(adapter: &wgpu::Adapter) -> wgpu::Limits {
    let most = adapter.limits();
    let many = most.max_binding_array_elements_per_shader_stage;
    let reads_buffers = wgpu::DownlevelFlags::VERTEX_STORAGE | wgpu::DownlevelFlags::FRAGMENT_STORAGE;
    let buffers = adapter.get_downlevel_capabilities().flags.contains(reads_buffers)
        && most.max_storage_buffers_per_shader_stage as usize >= records::RECORDS.len();
    let least = match buffers {
        true => wgpu::Limits::downlevel_defaults(),
        false => wgpu::Limits::downlevel_webgl2_defaults(),
    };
    wgpu::Limits {
        max_binding_array_elements_per_shader_stage: many.min(TEXTURES_AT_ONCE),
        ..least.using_resolution(most)
    }
}

/// How pictures are bound, at group 2: a texture, or [`TEXTURES_AT_ONCE`] of them, and what blends their texels.
pub(crate) struct Binding {
    pub(crate) layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// Whether many are bound at once, which the shaders choose among.
    pub(crate) many: bool,
    /// Whether the records are in textures beside them ([`records`]).
    in_textures: bool,
}

impl Binding {
    pub(crate) fn new(device: &wgpu::Device) -> Binding {
        let in_textures = records::needed(device);
        let many = bindless(device) && !in_textures;
        let entry = |binding, ty, count| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count,
        };
        let texture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let smooth = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        Binding {
            layout: device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ruin picture"),
                entries: &[
                    entry(0, texture, NonZeroU32::new(TEXTURES_AT_ONCE).filter(|_| many)),
                    entry(1, smooth, None),
                ],
            }),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("ruin picture"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            many,
            in_textures,
        }
    }

    /// What the shaders that draw with it read.
    pub(crate) fn reads(&self) -> Reads {
        match (self.in_textures, self.many) {
            (true, _) => Reads::Textures,
            (false, true) => Reads::Pictures,
            (false, false) => Reads::Buffers,
        }
    }

    /// What binds the picture `view` shows, called `label`: everywhere, where many are bound at once.
    pub(crate) fn one(&self, device: &wgpu::Device, view: &wgpu::TextureView, label: &str) -> wgpu::BindGroup {
        match self.many {
            true => self.page(device, &[view; TEXTURES_AT_ONCE as usize], label),
            false => self.bind(device, wgpu::BindingResource::TextureView(view), label),
        }
    }

    /// What binds `views`, called `label`.
    fn page(&self, device: &wgpu::Device, views: &[&wgpu::TextureView], label: &str) -> wgpu::BindGroup {
        self.bind(device, wgpu::BindingResource::TextureViewArray(views), label)
    }

    fn bind(&self, device: &wgpu::Device, texture: wgpu::BindingResource<'_>, label: &str) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: texture,
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }
}

/// The label of the binding picture `id` draws with.
fn label(id: u32, key: Option<u64>) -> String {
    match key {
        Some(key) => format!("ruin image texture {key:#x}"),
        None => format!("ruin picture {id}"),
    }
}

impl Pictures {
    /// Puts in picture `id`, shown by `view`, of the host's texture `key` if it's one. Returns the texture of its own that
    /// was there.
    pub(crate) fn insert(
        &mut self,
        device: &wgpu::Device,
        binding: &Binding,
        core: &RenderCore,
        (id, key): (u32, Option<u64>),
        (owned, view): (Option<wgpu::Texture>, wgpu::TextureView),
    ) -> Option<wgpu::Texture> {
        let bind = (!binding.many).then(|| binding.one(device, &view, &label(id, key)));
        if binding.many {
            let (page, place) = core.texture_page(id);
            if self.pages.len() <= page {
                self.pages.resize_with(page + 1, Page::default);
            }
            self.pages[page].ids.insert(place, id);
            self.changed.insert(page);
        }
        self.held
            .insert(id, Picture { owned, view, bind })
            .and_then(|p| p.owned)
    }

    /// Takes out picture `id`, and returns its texture, if it's one of its own.
    pub(crate) fn remove(&mut self, core: &RenderCore, id: u32) -> Option<wgpu::Texture> {
        let gone = self.held.remove(&id)?;
        let (page, place) = core.texture_page(id);
        if let Some(p) = self.pages.get_mut(page)
            && p.ids.get(&place) == Some(&id)
        {
            p.ids.remove(&place);
            self.changed.insert(page);
        }
        gone.owned
    }

    /// Binds the pages whose textures changed, once all of them are in: a place with no picture has another's, which no
    /// shader reads there.
    pub(crate) fn bind_pages(&mut self, device: &wgpu::Device, binding: &Binding) {
        for at in std::mem::take(&mut self.changed) {
            let page = &mut self.pages[at];
            let mut shown = page
                .ids
                .iter()
                .filter_map(|(&place, id)| Some((place, &self.held.get(id)?.view)));
            page.bind = shown.next().map(|(place, first)| {
                let mut views = [first; TEXTURES_AT_ONCE as usize];
                views[place] = first;
                for (place, view) in shown {
                    views[place] = view;
                }
                binding.page(device, &views, &format!("ruin pictures {at}"))
            });
        }
        while self.pages.last().is_some_and(|p| p.ids.is_empty()) {
            self.pages.pop();
        }
    }

    /// What binds picture `id`, and a number that's another for another binding.
    pub(crate) fn binding(&self, core: &RenderCore, id: u32) -> Option<(u32, &wgpu::BindGroup)> {
        if let Some(bind) = &self.held.get(&id)?.bind {
            return Some((id, bind));
        }
        let (page, _) = core.texture_page(id);
        Some((page as u32, self.pages.get(page)?.bind.as_ref()?))
    }

    /// The textures of pictures' own.
    pub(crate) fn owned(&self) -> impl Iterator<Item = &wgpu::Texture> {
        self.held.values().filter_map(|p| p.owned.as_ref())
    }
}
