//! Optional batching for backends that resolve an image source per instance.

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
        ImageBatches { remaining: &self.items }
    }
}

/// Ordered draw items from [`Pass::image_batches`], with no temporary allocation.
pub struct ImageBatches<'a> {
    remaining: &'a [PassItem],
}

fn run(item: &PassItem) -> Option<Range<u32>> {
    match item {
        PassItem::Instances(r) => Some(r.clone()),
        PassItem::Image(_, i) => Some(*i..*i + 1),
        _ => None,
    }
}

impl Iterator for ImageBatches<'_> {
    type Item = PassItem;

    fn next(&mut self) -> Option<Self::Item> {
        let (first, rest) = self.remaining.split_first()?;
        self.remaining = rest;
        let Some(mut range) = run(first) else {
            return Some(first.clone());
        };
        while let Some((next, rest)) = self.remaining.split_first() {
            let Some(next) = run(next) else { break };
            if range.end != next.start {
                break;
            }
            range.end = next.end;
            self.remaining = rest;
        }
        Some(PassItem::Instances(range))
    }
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
        let actual: Vec<_> = ImageBatches { remaining: &items }.collect();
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
    }
}
