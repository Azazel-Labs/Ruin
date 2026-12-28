//! Standard definitions are shared process-wide; document rules override them in the same registry.
use super::*;
use std::sync::LazyLock;
mod complex;
mod data;
pub(super) use complex::{chinese, ethiopic};

enum PresetSystem {
    Numeric(&'static [&'static str]),
    Alphabetic(&'static [&'static str]),
    Cyclic(&'static [&'static str]),
    Fixed(&'static [&'static str]),
    Additive(&'static [(u32, &'static str)]),
    Extends(&'static str),
    LeadingZero,
    Disclosure(bool),
    Chinese { traditional: bool, formal: bool },
    Ethiopic,
}
struct Preset {
    name: &'static str,
    system: PresetSystem,
    range: Option<(i32, i32)>,
    negative: &'static str,
    suffix: &'static str,
    fallback: &'static str,
}
impl Preset {
    const DEFAULT: Self = Self {
        name: "",
        system: PresetSystem::LeadingZero,
        range: None,
        negative: "-",
        suffix: ". ",
        fallback: "decimal",
    };
}
pub(super) fn contains(name: &str) -> bool {
    data::DATA.binary_search_by_key(&name, |p| p.name).is_ok()
}
pub(super) fn descriptors() -> &'static [(Arc<str>, Descriptors)] {
    static DATA: LazyLock<Vec<(Arc<str>, Descriptors)>> = LazyLock::new(|| {
        data::DATA
            .iter()
            .map(|p| {
                use PresetSystem::*;
                let mut d = Descriptors::default();
                d.system = match p.system {
                    Numeric(s) | Alphabetic(s) | Cyclic(s) | Fixed(s) => {
                        d.symbols = Some(s.iter().map(|s| Arc::from(*s)).collect());
                        System::Symbols(
                            match p.system {
                                Numeric(_) => SymbolsSystem::Numeric,
                                Alphabetic(_) => SymbolsSystem::Alphabetic,
                                Cyclic(_) => SymbolsSystem::Cyclic,
                                _ => SymbolsSystem::Fixed,
                            },
                            1,
                        )
                    }
                    Additive(s) => {
                        d.additive = Some(s.iter().map(|&(n, s)| (n, Arc::from(s))).collect());
                        System::Additive
                    }
                    Extends(name) => System::Extends(name.into()),
                    LeadingZero => System::LeadingZero,
                    Disclosure(open) => System::Disclosure(open),
                    Chinese { traditional, formal } => System::Chinese { traditional, formal },
                    Ethiopic => System::Ethiopic,
                };
                // Alias rules inherit their parent's descriptors, just like authored extends rules.
                if !matches!(p.system, Extends(_)) {
                    d.negative = Some((p.negative.into(), "".into()));
                    d.suffix = Some(p.suffix.into());
                    d.fallback = Some(p.fallback.into());
                    d.range = p.range.map(|r| Some(Arc::from([r])));
                }
                (p.name.into(), d)
            })
            .collect()
    });
    &DATA
}
pub(super) fn registry() -> &'static Arc<Registry> {
    static REGISTRY: LazyLock<Arc<Registry>> = LazyLock::new(|| {
        Arc::new(Registry::new(
            &[],
            &crate::style::media::Matches::new(&[], (0.0, 0.0).into()),
            &crate::style::layers::LayerOrder::default(),
        ))
    });
    &REGISTRY
}
pub(super) fn style(name: &str, rtl: bool) -> Option<Style> {
    // Handles live outside the registry, avoiding an Arc cycle. Ordinary pages share both
    // the definitions and these handles rather than allocating one per computed element.
    static STYLES: LazyLock<crate::hash::FastMap<Arc<str>, [Style; 2]>> = LazyLock::new(|| {
        descriptors()
            .iter()
            .map(|(name, _)| {
                (
                    name.clone(),
                    [
                        registry().style(name, false).unwrap(),
                        registry().style(name, true).unwrap(),
                    ],
                )
            })
            .collect()
    });
    STYLES.get(name).map(|s| s[usize::from(rtl)].clone())
}

#[cfg(test)]
pub(super) fn names() -> impl Iterator<Item = &'static str> {
    data::DATA.iter().map(|p| p.name)
}
