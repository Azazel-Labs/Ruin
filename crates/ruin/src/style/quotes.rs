//! CSS quotation marks, with pinned CLDR language defaults and author-supplied pairs.
use std::sync::Arc;
mod data;
/// A quotation-depth instruction in generated content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quote {
    Open,
    Close,
    NoOpen,
    NoClose,
}
/// The inherited `quotes` property. Auto is resolved against the pseudo-element's parent language.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Quotes {
    #[default]
    Auto,
    None,
    Pairs(Arc<[(Arc<str>, Arc<str>)]>),
}
impl Quotes {
    /// Choose a mark at zero-based depth, repeating the last pair for deeper nesting.
    pub fn mark(&self, language: &str, depth: usize, close: bool) -> &str {
        match self {
            Self::None => "",
            Self::Pairs(pairs) => pairs
                .get(depth.min(pairs.len().saturating_sub(1)))
                .map_or("", |(a, b)| if close { b } else { a }),
            Self::Auto => {
                let marks = automatic(language);
                marks[depth.min(1) * 2 + usize::from(close)]
            }
        }
    }
}
/// Exact CLDR locale, then progressively less-specific BCP 47 tags, then English for unknown language.
fn automatic(language: &str) -> &'static [&'static str; 4] {
    let canonical = crate::style::selector::language::canonical::canonical(language);
    let mut at = canonical.as_str();
    loop {
        if let Ok(i) = data::LOCALES.binary_search_by_key(&at, |&(tag, _)| tag) {
            return &data::SYSTEMS[data::LOCALES[i].1];
        }
        let Some((parent, _)) = at.rsplit_once('-') else { break };
        at = parent;
    }
    let en = data::LOCALES
        .binary_search_by_key(&"en", |&(tag, _)| tag)
        .expect("CLDR English");
    &data::SYSTEMS[data::LOCALES[en].1]
}

#[cfg(test)]
mod tests;
