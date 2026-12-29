//! Parsed descriptors and immutable resolved definitions for named counter styles.
use super::{Style, Symbols, SymbolsSystem};
use std::sync::Arc;
mod parse;
mod predefined;
mod registry;
pub(crate) use parse::rule;
pub(crate) use registry::Registry;
pub use registry::Resolved;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum System {
    Symbols(SymbolsSystem, i32),
    Additive,
    Extends(Arc<str>),
    LeadingZero,
    Disclosure(bool),
    Chinese { traditional: bool, formal: bool },
    Ethiopic,
}
impl Default for System {
    fn default() -> Self {
        Self::Symbols(SymbolsSystem::Symbolic, 1)
    }
}
pub(crate) type AdditiveSymbols = Arc<[(u32, Arc<str>)]>;
/// The least characters a representation has, and what fills it up to that from the front.
pub(crate) type Pad = (u32, Arc<str>);
pub(crate) type Ranges = Arc<[(i32, i32)]>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Descriptors {
    pub system: System,
    pub symbols: Option<Arc<[Arc<str>]>>,
    pub additive: Option<AdditiveSymbols>,
    pub negative: Option<(Arc<str>, Arc<str>)>,
    pub pad: Option<Pad>,
    pub prefix: Option<Arc<str>>,
    pub suffix: Option<Arc<str>>,
    /// Outer None is unspecified; inner None explicitly requests auto.
    pub range: Option<Option<Ranges>>,
    pub fallback: Option<Arc<str>>,
}
#[derive(Clone, Debug)]
pub struct Rule {
    pub name: Arc<str>,
    pub(crate) descriptors: Descriptors,
    pub layer: Option<u32>,
    pub media: Option<u32>,
}

/// Custom identifiers are case-sensitive, except the predefined names in Counter Styles Level 3.
pub fn name(raw: &str) -> Option<Arc<str>> {
    let decoded = crate::style::token::name_value(raw);
    let lower = decoded.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "none" | "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule" | "default"
    ) {
        return None;
    }
    let predefined = predefined::contains(&lower);
    Some(if predefined {
        lower.into()
    } else {
        decoded.as_ref().into()
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Algorithm {
    Symbols(Symbols, SymbolsSystem, i32),
    Additive(AdditiveSymbols),
    Disclosure(bool),
    Chinese { traditional: bool, formal: bool },
    Ethiopic,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Definition {
    algorithm: Algorithm,
    negative: (Arc<str>, Arc<str>),
    pad: Option<Pad>,
    prefix: Arc<str>,
    suffix: Arc<str>,
    range: Option<Ranges>,
    fallback: Arc<str>,
}
impl Definition {
    fn with_algorithm(algorithm: Algorithm) -> Self {
        Self {
            algorithm,
            negative: ("-".into(), "".into()),
            pad: None,
            prefix: "".into(),
            suffix: ". ".into(),
            range: None,
            fallback: "decimal".into(),
        }
    }
    fn decimal() -> Self {
        Self::with_algorithm(Algorithm::Symbols(
            Symbols::new(
                SymbolsSystem::Numeric,
                "0123456789".chars().map(|c| Arc::from(c.to_string())).collect(),
            )
            .unwrap(),
            SymbolsSystem::Numeric,
            1,
        ))
    }
    fn apply(&mut self, d: &Descriptors) {
        if let Some(v) = &d.negative {
            self.negative = v.clone();
        }
        if let Some(v) = &d.pad {
            self.pad = Some(v.clone());
        }
        if let Some(v) = &d.prefix {
            self.prefix = v.clone();
        }
        if let Some(v) = &d.suffix {
            self.suffix = v.clone();
        }
        if let Some(v) = &d.range {
            self.range = v.clone();
        }
        if let Some(v) = &d.fallback {
            self.fallback = v.clone();
        }
    }
    fn initial(d: &Descriptors) -> Self {
        if d.system == System::LeadingZero {
            // As the specification defines it: decimal numbers of two digits, a sign counting as one.
            let mut result = Self::decimal();
            result.pad = Some((2, "0".into()));
            result.apply(d);
            return result;
        }
        let mut result = Self::with_algorithm(match d.system {
            System::Symbols(system, first) => {
                Algorithm::Symbols(Symbols::new(system, d.symbols.clone().unwrap()).unwrap(), system, first)
            }
            System::Additive => Algorithm::Additive(d.additive.clone().unwrap()),
            System::Disclosure(open) => Algorithm::Disclosure(open),
            System::Chinese { traditional, formal } => Algorithm::Chinese { traditional, formal },
            System::Ethiopic => Algorithm::Ethiopic,
            System::LeadingZero | System::Extends(_) => unreachable!("made above, or by the registry"),
        });
        result.apply(d);
        result
    }
    fn representation(&self, value: i32, rtl: bool) -> Option<String> {
        use SymbolsSystem::*;
        let negative = !matches!(
            self.algorithm,
            Algorithm::Symbols(_, Cyclic | Fixed, _) | Algorithm::Disclosure(_)
        );
        let valid = self.range.as_ref().map_or_else(
            || match self.algorithm {
                Algorithm::Symbols(_, Alphabetic | Symbolic, _) => value >= 1,
                Algorithm::Additive(_) => value >= 0,
                Algorithm::Ethiopic => value >= 1,
                Algorithm::Chinese { .. } => (-9999..=9999).contains(&value),
                _ => true,
            },
            |ranges| {
                ranges
                    .get(ranges.partition_point(|&(_, hi)| hi < value))
                    .is_some_and(|&(lo, _)| lo <= value)
            },
        );
        if !valid {
            return None;
        }
        let n = if negative {
            i64::from(value).abs()
        } else {
            i64::from(value)
        };
        let raw = match &self.algorithm {
            Algorithm::Symbols(symbols, _, first) => symbols.initial(n, *first)?,
            Algorithm::Disclosure(open) => (if *open {
                "▾"
            } else if rtl {
                "◂"
            } else {
                "▸"
            })
            .into(),
            Algorithm::Chinese { traditional, formal } => predefined::chinese(n, *traditional, *formal)?,
            Algorithm::Ethiopic => predefined::ethiopic(n)?,
            Algorithm::Additive(tuples) => {
                let mut remaining = n as u64;
                let mut result = String::new();
                let mut space = 256;
                if n == 0 {
                    result = super::symbols::bounded_join(&[&tuples.iter().find(|(weight, _)| *weight == 0)?.1])?;
                } else {
                    for (weight, symbol) in tuples.iter().filter(|(weight, _)| *weight != 0) {
                        let repeats = remaining / u64::from(*weight);
                        let size = symbol.chars().take(257).count() as u64;
                        if size.saturating_mul(repeats) > space {
                            return None;
                        }
                        space -= size * repeats;
                        if size != 0 {
                            for _ in 0..repeats {
                                result.push_str(symbol);
                            }
                        }
                        remaining %= u64::from(*weight);
                        if remaining == 0 {
                            break;
                        }
                    }
                    if remaining != 0 {
                        return None;
                    }
                }
                result
            }
        };
        let (before, after) = match negative && value < 0 {
            true => (&*self.negative.0, &*self.negative.1),
            false => ("", ""),
        };
        let mut fill = String::new();
        if let Some((least, symbol)) = &self.pad {
            use crate::grapheme::count;
            let missing = (*least as usize).saturating_sub(count(&raw) + count(before) + count(after));
            // Longer than any representation may be: the fallback's instead, without making it.
            if missing.saturating_mul(symbol.chars().take(257).count()) > 256 {
                return None;
            }
            fill = if symbol.is_empty() {
                String::new()
            } else {
                symbol.repeat(missing)
            };
        }
        super::symbols::bounded_join(&[before, &fill, &raw, after])
    }
}

crate::cook::wire::wire! {
    struct Rule { name, descriptors, layer, media }
    struct Descriptors { system, symbols, additive, negative, pad, prefix, suffix, range, fallback }
    enum System {
        Symbols(a, b), Additive, Extends(a), LeadingZero, Disclosure(a), Chinese { traditional, formal }, Ethiopic
    }
}

#[cfg(test)]
mod tests;

/// Look up a standard style without a document. Directional disclosure symbols default to LTR.
pub(super) fn builtin(name: &str) -> Option<Style> {
    predefined::style(name, false)
}
pub(super) fn builtin_format(name: &str, value: i32) -> String {
    predefined::registry().format(name, value)
}
pub(super) fn builtin_suffix(name: &str) -> &'static str {
    predefined::registry().suffix(name)
}
