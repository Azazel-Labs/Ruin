//! Parsed descriptors and immutable resolved definitions for named counter styles.
use super::{Style, Symbols, SymbolsSystem};
use std::sync::Arc;
mod parse;
mod registry;
pub(crate) use parse::rule;
pub(crate) use registry::Registry;
pub use registry::Resolved;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum System {
    Symbols(SymbolsSystem, i32),
    Additive,
    Extends(Arc<str>),
}
impl Default for System {
    fn default() -> Self {
        Self::Symbols(SymbolsSystem::Symbolic, 1)
    }
}
pub(crate) type AdditiveSymbols = Arc<[(u32, Arc<str>)]>;
pub(crate) type Ranges = Arc<[(i32, i32)]>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Descriptors {
    pub system: System,
    pub symbols: Option<Arc<[Arc<str>]>>,
    pub additive: Option<AdditiveSymbols>,
    pub negative: Option<(Arc<str>, Arc<str>)>,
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
    let decoded = crate::token::name_value(raw);
    let lower = decoded.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "none" | "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "default"
    ) {
        return None;
    }
    let predefined = Style::parse(&lower).is_some()
        || matches!(
            lower.as_str(),
            "arabic-indic"
                | "armenian"
                | "upper-armenian"
                | "lower-armenian"
                | "bengali"
                | "cambodian"
                | "khmer"
                | "cjk-decimal"
                | "devanagari"
                | "georgian"
                | "gujarati"
                | "gurmukhi"
                | "hebrew"
                | "kannada"
                | "lao"
                | "malayalam"
                | "mongolian"
                | "myanmar"
                | "oriya"
                | "persian"
                | "tamil"
                | "telugu"
                | "thai"
                | "tibetan"
                | "hiragana"
                | "hiragana-iroha"
                | "katakana"
                | "katakana-iroha"
                | "disclosure-open"
                | "disclosure-closed"
                | "cjk-earthly-branch"
                | "cjk-heavenly-stem"
                | "japanese-informal"
                | "japanese-formal"
                | "korean-hangul-formal"
                | "korean-hanja-informal"
                | "korean-hanja-formal"
                | "simp-chinese-informal"
                | "simp-chinese-formal"
                | "trad-chinese-informal"
                | "trad-chinese-formal"
                | "ethiopic-numeric"
        );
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
    LeadingZero,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Definition {
    algorithm: Algorithm,
    negative: (Arc<str>, Arc<str>),
    prefix: Arc<str>,
    suffix: Arc<str>,
    range: Option<Ranges>,
    fallback: Arc<str>,
}
impl Definition {
    fn decimal() -> Self {
        Self::builtin(&Style::Decimal)
    }
    fn builtin(style: &Style) -> Self {
        use SymbolsSystem::*;
        let alphabet = match style {
            Style::LowerAlpha => "abcdefghijklmnopqrstuvwxyz",
            Style::UpperAlpha => "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            Style::LowerGreek => "αβγδεζηθικλμνξοπρστυφχψω",
            Style::Disc => "•",
            Style::Circle => "◦",
            Style::Square => "▪",
            _ => "0123456789",
        };
        let system = match style {
            Style::LowerAlpha | Style::UpperAlpha | Style::LowerGreek => Alphabetic,
            Style::Disc | Style::Circle | Style::Square => Cyclic,
            _ => Numeric,
        };
        let symbols = alphabet
            .chars()
            .map(|c| Arc::from(c.to_string()))
            .collect::<Vec<_>>()
            .into();
        let mut d = Self {
            algorithm: Algorithm::Symbols(Symbols::new(system, symbols).unwrap(), system, 1),
            negative: ("-".into(), "".into()),
            prefix: "".into(),
            suffix: style.suffix().into(),
            range: None,
            fallback: "decimal".into(),
        };
        if matches!(style, Style::LowerRoman | Style::UpperRoman) {
            let tuples = [
                (1000, "M"),
                (900, "CM"),
                (500, "D"),
                (400, "CD"),
                (100, "C"),
                (90, "XC"),
                (50, "L"),
                (40, "XL"),
                (10, "X"),
                (9, "IX"),
                (5, "V"),
                (4, "IV"),
                (1, "I"),
            ];
            d.algorithm = Algorithm::Additive(
                tuples
                    .into_iter()
                    .map(|(n, s)| {
                        (
                            n,
                            Arc::from(if style == &Style::LowerRoman {
                                s.to_ascii_lowercase()
                            } else {
                                s.to_owned()
                            }),
                        )
                    })
                    .collect::<Vec<_>>()
                    .into(),
            );
            d.range = Some(Arc::from([(1, 3999)]));
        } else if style == &Style::DecimalLeadingZero {
            d.algorithm = Algorithm::LeadingZero;
        }
        d
    }
    fn apply(&mut self, d: &Descriptors) {
        if let Some(v) = &d.negative {
            self.negative = v.clone();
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
        let mut result = Self::decimal();
        result.algorithm = match d.system {
            System::Symbols(system, first) => {
                Algorithm::Symbols(Symbols::new(system, d.symbols.clone().unwrap()).unwrap(), system, first)
            }
            System::Additive => Algorithm::Additive(d.additive.clone().unwrap()),
            System::Extends(_) => unreachable!("extends is resolved by the registry"),
        };
        result.apply(d);
        result
    }
    fn representation(&self, value: i32) -> Option<String> {
        use SymbolsSystem::*;
        let negative = !matches!(self.algorithm, Algorithm::Symbols(_, Cyclic | Fixed, _));
        let valid = self.range.as_ref().map_or_else(
            || match self.algorithm {
                Algorithm::Symbols(_, Alphabetic | Symbolic, _) => value >= 1,
                Algorithm::Additive(_) => value >= 0,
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
            Algorithm::LeadingZero => {
                // The inherited two-cluster pad counts negative signs. At this width,
                // any nonempty sign already fills the remaining cluster; no segmentation is needed.
                if n < 10 && (value >= 0 || (self.negative.0.is_empty() && self.negative.1.is_empty())) {
                    format!("0{n}")
                } else {
                    n.to_string()
                }
            }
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
        if negative && value < 0 {
            super::symbols::bounded_join(&[&self.negative.0, &raw, &self.negative.1])
        } else {
            super::symbols::bounded_join(&[&raw])
        }
    }
}

#[cfg(test)]
mod tests;
