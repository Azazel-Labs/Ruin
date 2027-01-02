//! Canonical OpenType settings, shared by cloned runs and included in shaping cache keys.

use ruin_css::sort::Sort as _;
use std::sync::Arc;

type Settings = Arc<[([u8; 4], u32)]>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontFeatures(Option<Settings>);

impl FontFeatures {
    /// Normalize by tag, retaining the last setting for each tag, including explicit zero values.
    /// Empty settings allocate nothing.
    pub fn new(settings: impl IntoIterator<Item = ([u8; 4], u32)>) -> Self {
        let mut settings: Vec<_> = settings.into_iter().collect();
        settings.order_by_key(|setting| setting.0);
        // Vec::dedup_by keeps the first element; copy the later value into it before dropping the duplicate.
        settings.dedup_by(|later, earlier| {
            if later.0 == earlier.0 {
                earlier.1 = later.1;
                true
            } else {
                false
            }
        });
        Self((!settings.is_empty()).then(|| settings.into()))
    }

    pub fn is_empty(&self) -> bool {
        self.settings().is_empty()
    }

    pub fn settings(&self) -> &[([u8; 4], u32)] {
        self.0.as_deref().unwrap_or_default()
    }

    /// Append settings for a half-open byte range, equivalent to `tag[start:end]=value`.
    /// Construct directly because CSS also permits punctuation and spaces in custom tags.
    pub(crate) fn append_to(&self, shaper: &mut glyphux_gpu::shaping::Shaper, range: std::ops::Range<usize>) {
        use glyphux_gpu::shaping::harfrust::{Feature, Tag};
        shaper
            .features
            .extend(self.settings().iter().map(|&(tag, value)| Feature {
                tag: Tag::new(&tag),
                value,
                start: range.start.min(u32::MAX as usize) as u32,
                end: range.end.min(u32::MAX as usize) as u32,
            }));
    }
}
