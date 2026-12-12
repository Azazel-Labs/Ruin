//! Optional ordered batching for backends that resolve textures per instance.

use super::*;

impl Pass {
    /// Draw items for a backend with non-uniform image texture selection. Adjacent
    /// instance/image runs merge only when their instance indices are contiguous.
    /// All other items remain boundaries, including host draws, effects and composites.
    ///
    /// Before drawing, the backend must resolve every [`RenderCore::image_sources`]
    /// entry and make its texture selectable by that instance's vertex. Other image
    /// instances use the image atlas. Ordinary backends keep using [`Pass::items`].
    pub fn image_batches(&self) -> ImageBatches<'_> {
        TextureBatches {
            remaining: &self.items,
            layers: false,
        }
    }

    /// Like [`Self::image_batches`], also merging unmasked layer composites. Resolve
    /// every [`RenderCore::texture_sources`] entry, including late backdrop passes,
    /// before drawing. The vertex must select the layer source for LAYER, BLUR and
    /// HOST instances; MASKED still uses its per-draw layer and mask bindings.
    /// Passes, masks, host callbacks, effects and backdrop copies remain boundaries.
    pub fn texture_batches(&self) -> TextureBatches<'_> {
        TextureBatches {
            remaining: &self.items,
            layers: true,
        }
    }
}

/// Ordered draw items from [`Pass::image_batches`], with no temporary allocation.
pub type ImageBatches<'a> = TextureBatches<'a>;

/// Ordered draw items from [`Pass::texture_batches`], with no temporary allocation.
pub struct TextureBatches<'a> {
    remaining: &'a [PassItem],
    layers: bool,
}

fn run(item: &PassItem, layers: bool) -> Option<Range<u32>> {
    match item {
        PassItem::Instances(r) => Some(r.clone()),
        PassItem::Image(_, i) => Some(*i..*i + 1),
        PassItem::Layer(_, i) if layers => Some(*i..*i + 1),
        _ => None,
    }
}

impl Iterator for TextureBatches<'_> {
    type Item = PassItem;

    fn next(&mut self) -> Option<Self::Item> {
        let (first, rest) = self.remaining.split_first()?;
        self.remaining = rest;
        let Some(mut range) = run(first, self.layers) else {
            return Some(first.clone());
        };
        while let Some((next, rest)) = self.remaining.split_first() {
            let Some(next) = run(next, self.layers) else { break };
            if range.end != next.start {
                break;
            }
            range.end = next.end;
            self.remaining = rest;
        }
        Some(PassItem::Instances(range))
    }
}

/// A primary texture selected by a global instance in [`Pass::texture_batches`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureSource {
    /// A borrowed image's opaque host key, not a descriptor index.
    Image(u64),
    /// The texture target of this composited pass (including late passes).
    Layer(usize),
}

impl RenderCore {
    /// The instance address space currently drawn, including reserved/unused slots.
    /// An image-source side buffer indexed by the vertex's instance index needs this
    /// many entries. It is independent of buffer capacity, which can retain extra room.
    pub fn instance_count(&self) -> u32 {
        self.cpu_hot.len() as u32
    }

    /// External image instances and their opaque texture keys. Other image instances
    /// use the image atlas. Rebuild a backend's resolved table after core changes or
    /// texture registration changes; retain all borrowed textures until GPU completion.
    pub fn image_sources(&self) -> impl Iterator<Item = (u32, u64)> + '_ {
        self.passes.iter().flat_map(|p| &p.items).filter_map(|item| match item {
            PassItem::Image(image, instance) => Some((*instance, image.texture_key().expect("external image"))),
            _ => None,
        })
    }

    /// Sources for [`Pass::texture_batches`]. Other IMAGE instances and all FIELD
    /// instances use the image atlas. MASKED retains its ordinary per-draw bindings.
    /// Each returned instance has exactly one source. Includes late backdrop passes;
    /// a selector does not change when that pass must be drawn or copied.
    /// Resolve again after core changes, target allocation or image slot rebinding,
    /// and keep textures and immutable selector generations alive until GPU completion.
    pub fn texture_sources(&self) -> impl Iterator<Item = (u32, TextureSource)> + '_ {
        self.passes.iter().flat_map(|p| &p.items).filter_map(|item| match item {
            PassItem::Image(image, instance) => Some((
                *instance,
                TextureSource::Image(image.texture_key().expect("external image")),
            )),
            PassItem::Layer(pass, instance) => Some((*instance, TextureSource::Layer(*pass))),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batches_preserve_boundaries_and_do_not_cross_instance_gaps() {
        let image = Arc::new(Image::external(16, 16, 7).unwrap());
        let items = vec![
            PassItem::Instances(0..2),
            PassItem::Image(image.clone(), 2),
            PassItem::Image(image.clone(), 3),
            PassItem::Instances(4..5),
            PassItem::Host(0),
            PassItem::Image(image.clone(), 5),
            PassItem::Effect(1),
            PassItem::Instances(6..7),
            PassItem::Layer(2, 7),
            PassItem::Image(image.clone(), 8),
            PassItem::Masked(3, Some(4), 9),
            PassItem::Instances(10..11),
            PassItem::Backdrop(5),
            PassItem::Image(image.clone(), 11),
            PassItem::Image(image, 14),
            PassItem::Instances(12..13),
        ];
        let actual: Vec<_> = TextureBatches {
            remaining: &items,
            layers: false,
        }
        .collect();
        assert_eq!(
            actual,
            vec![
                PassItem::Instances(0..5),
                PassItem::Host(0),
                PassItem::Instances(5..6),
                PassItem::Effect(1),
                PassItem::Instances(6..7),
                PassItem::Layer(2, 7),
                PassItem::Instances(8..9),
                PassItem::Masked(3, Some(4), 9),
                PassItem::Instances(10..11),
                PassItem::Backdrop(5),
                PassItem::Instances(11..12),
                PassItem::Instances(14..15),
                PassItem::Instances(12..13),
            ]
        );
        let textured: Vec<_> = TextureBatches {
            remaining: &items,
            layers: true,
        }
        .collect();
        assert_eq!(
            textured,
            vec![
                PassItem::Instances(0..5),
                PassItem::Host(0),
                PassItem::Instances(5..6),
                PassItem::Effect(1),
                PassItem::Instances(6..9),
                PassItem::Masked(3, Some(4), 9),
                PassItem::Instances(10..11),
                PassItem::Backdrop(5),
                PassItem::Instances(11..12),
                PassItem::Instances(14..15),
                PassItem::Instances(12..13),
            ]
        );
    }
}
