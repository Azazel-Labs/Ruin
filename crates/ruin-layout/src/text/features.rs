//! Canonical OpenType settings, shared by cloned runs and included in shaping cache keys.

use std::sync::Arc;

use glyphux_gpu::shaping::Shaper;
use glyphux_gpu::shaping::harfrust::{Feature, Language, Tag};

/// Feature settings, and the language the text is shaped in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontFeatures(Option<Arc<Settings>>);

#[derive(Debug, Default, PartialEq, Eq, Hash)]
struct Settings {
    features: Box<[([u8; 4], u32)]>,
    /// As HarfBuzz reads one.
    language: Option<Arc<str>>,
}

impl FontFeatures {
    /// Normalize by tag, retaining the last setting for each tag, including explicit zero values.
    /// Empty settings allocate nothing.
    pub fn new(settings: impl IntoIterator<Item = ([u8; 4], u32)>) -> Self {
        Self::in_language(settings, None)
    }

    /// The same, for text in `language`: a BCP 47 tag the font has forms for.
    pub(crate) fn in_language(settings: impl IntoIterator<Item = ([u8; 4], u32)>, language: Option<Arc<str>>) -> Self {
        let mut settings: Vec<_> = settings.into_iter().collect();
        settings.sort_by_key(|setting| setting.0);
        // Vec::dedup_by keeps the first element; copy the later value into it before dropping the duplicate.
        settings.dedup_by(|later, earlier| {
            if later.0 == earlier.0 {
                earlier.1 = later.1;
                true
            } else {
                false
            }
        });
        let features = settings.into_boxed_slice();
        Self((!features.is_empty() || language.is_some()).then(|| Arc::new(Settings { features, language })))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    pub fn settings(&self) -> &[([u8; 4], u32)] {
        self.0.as_deref().map_or(&[], |s| &s.features)
    }

    /// Append settings for a half-open byte range, equivalent to `tag[start:end]=value`.
    /// Construct directly because CSS also permits punctuation and spaces in custom tags.
    /// Glyphux shapes a paragraph in one language: the first of its runs' that has one.
    pub(crate) fn append_to(&self, shaper: &mut Shaper, range: std::ops::Range<usize>) {
        let Some(settings) = self.0.as_deref() else { return };
        if let (None, Some(language)) = (&shaper.language, &settings.language) {
            shaper.language = Language::new(language.as_bytes());
        }
        shaper
            .features
            .extend(settings.features.iter().map(|&(tag, value)| Feature {
                tag: Tag::new(&tag),
                value,
                start: range.start.min(u32::MAX as usize) as u32,
                end: range.end.min(u32::MAX as usize) as u32,
            }));
    }

    /// Takes what [`FontFeatures::append_to`] added off `shaper` again.
    pub(crate) fn clear(shaper: &mut Shaper) {
        shaper.features.clear();
        shaper.language = None;
    }
}
