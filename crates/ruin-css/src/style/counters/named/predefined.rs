//! Standard definitions are shared process-wide; document rules override them in the same registry.
use super::*;
use crate::hash::Names;
use std::sync::{LazyLock, OnceLock};
mod complex;
mod data;
mod ready;
pub(super) use complex::{chinese, ethiopic};

enum PresetSystem {
    /// A space-separated alphabet. Keep even long alphabets in one string until the style is used.
    Sequence(SymbolsSystem, i32, &'static str),
    Numeric(&'static [&'static str]),
    Alphabetic(&'static [&'static str]),
    Cyclic(&'static [&'static str]),
    Fixed(&'static [&'static str]),
    Additive(&'static [(u32, &'static str)]),
    /// The same as text: `10 X 9 IX`.
    Weights(&'static str),
    Extends(&'static str),
    LeadingZero,
    Disclosure(bool),
    Chinese {
        traditional: bool,
        formal: bool,
    },
    Ethiopic,
}
struct Preset {
    name: &'static str,
    system: PresetSystem,
    range: Option<(i32, i32)>,
    prefix: &'static str,
    negative: &'static str,
    suffix: &'static str,
    fallback: &'static str,
}
impl Preset {
    const DEFAULT: Self = Self {
        name: "",
        system: PresetSystem::LeadingZero,
        range: None,
        prefix: "",
        negative: "-",
        suffix: ". ",
        fallback: "decimal",
    };

    fn descriptors(&self) -> Descriptors {
        use PresetSystem::*;
        let mut d = Descriptors::default();
        d.system = match self.system {
            Numeric(s) | Alphabetic(s) | Cyclic(s) | Fixed(s) => {
                d.symbols = Some(s.iter().map(|s| Arc::from(*s)).collect());
                System::Symbols(
                    match self.system {
                        Numeric(_) => SymbolsSystem::Numeric,
                        Alphabetic(_) => SymbolsSystem::Alphabetic,
                        Cyclic(_) => SymbolsSystem::Cyclic,
                        _ => SymbolsSystem::Fixed,
                    },
                    1,
                )
            }
            Sequence(system, first, text) => {
                d.symbols = Some(text.split(' ').map(Arc::from).collect());
                System::Symbols(system, first)
            }
            Additive(s) => {
                d.additive = Some(s.iter().map(|&(n, s)| (n, Arc::from(s))).collect());
                System::Additive
            }
            Weights(text) => {
                let mut parts = text.split(' ');
                let pairs = std::iter::from_fn(|| Some((parts.next()?.parse().ok()?, Arc::from(parts.next()?))));
                d.additive = Some(pairs.collect());
                System::Additive
            }
            Extends(name) => System::Extends(name.into()),
            LeadingZero => System::LeadingZero,
            Disclosure(open) => System::Disclosure(open),
            Chinese { traditional, formal } => System::Chinese { traditional, formal },
            Ethiopic => System::Ethiopic,
        };
        // Alias rules inherit their parent's descriptors, just like authored extends rules.
        if !matches!(self.system, Extends(_)) {
            if !self.prefix.is_empty() {
                d.prefix = Some(self.prefix.into());
            }
            d.negative = Some((self.negative.into(), "".into()));
            d.suffix = Some(self.suffix.into());
            d.fallback = Some(self.fallback.into());
            d.range = self.range.map(|r| Some(Arc::from([r])));
        }
        d
    }
}
pub(super) fn contains(name: &str) -> bool {
    place(name).is_some()
}
/// Where the style is among them.
pub(super) fn place(name: &str) -> Option<usize> {
    const NAMES: [&str; CORE] = {
        let mut names = [""; CORE];
        let mut i = 0;
        while i < CORE {
            names[i] = data::DATA[i].name;
            i += 1;
        }
        names
    };
    static INDEX: Names<128> = Names::new(&NAMES);
    INDEX
        .find(name, |i| data::DATA[i].name)
        .or_else(|| Some(CORE + ready::place(name)?))
}
const CORE: usize = data::DATA.len();
pub(super) const COUNT: usize = CORE + ready::COUNT;

/// The core set includes aliases and fallbacks that page rules can override. Ready-made
/// styles are independent and fall back only to decimal, so leave them shared and lazy.
pub(super) fn descriptors() -> &'static [(Arc<str>, Descriptors)] {
    static DATA: LazyLock<Vec<(Arc<str>, Descriptors)>> =
        LazyLock::new(|| data::DATA.iter().map(|p| (p.name.into(), p.descriptors())).collect());
    &DATA
}
/// The definition at a place, made the first time it's asked for: a page uses few of them, and most only a list's bullet.
pub(super) fn definition(at: usize) -> &'static Definition {
    static MADE: [OnceLock<Box<Definition>>; COUNT] = [const { OnceLock::new() }; COUNT];
    MADE[at].get_or_init(|| {
        let own = match at.checked_sub(CORE) {
            Some(i) => ready::preset(i).descriptors(),
            None => data::DATA[at].descriptors(),
        };
        let System::Extends(parent) = &own.system else {
            return Box::new(Definition::initial(&own));
        };
        let mut made = place(parent).map_or_else(Definition::decimal, |p| definition(p).clone());
        made.apply(&own);
        Box::new(made)
    })
}
pub(super) fn registry() -> &'static Arc<Registry> {
    static REGISTRY: LazyLock<Arc<Registry>> = LazyLock::new(|| Arc::new(Registry::Predefined));
    &REGISTRY
}
pub(super) fn style(name: &str, rtl: bool) -> Option<Style> {
    // Pages share these handles rather than allocating one per computed element.
    static STYLES: [OnceLock<Box<[Style; 2]>>; COUNT] = [const { OnceLock::new() }; COUNT];
    let at = place(name)?;
    let both = STYLES[at].get_or_init(|| Box::new([false, true].map(|rtl| registry().style_at(at, name, rtl))));
    Some(both[usize::from(rtl)].clone())
}

#[cfg(test)]
pub(super) fn names() -> impl Iterator<Item = &'static str> {
    data::DATA
        .iter()
        .map(|p| p.name)
        .chain((0..ready::COUNT).map(ready::name))
}
