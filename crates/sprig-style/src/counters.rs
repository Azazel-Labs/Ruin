//! CSS counter operations and counter string representations.
use std::sync::Arc;
pub mod named;
mod symbols;
pub use symbols::{Symbols, SymbolsSystem};

/// A reset's starting value. Only a reversed counter can have an automatic start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Value(i32),
    Reversed(Option<i32>),
}
impl Start {
    pub fn value(self) -> Option<i32> {
        match self {
            Self::Value(v) => Some(v),
            Self::Reversed(v) => v,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reset {
    pub name: Arc<str>,
    pub start: Start,
}
/// Increment and set operations always have an integer value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub name: Arc<str>,
    pub value: i32,
}
/// Counter properties are not inherited. Ordinary styles allocate no counter record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Operations {
    pub reset: Arc<[Reset]>,
    pub increment: Arc<[Change]>,
    pub set: Arc<[Change]>,
}
impl Operations {
    pub fn is_empty(&self) -> bool {
        self.reset.is_empty() && self.increment.is_empty() && self.set.is_empty()
    }
    pub(crate) fn edit(slot: &mut Option<Arc<Self>>, edit: impl FnOnce(&mut Self)) {
        let ops = Arc::make_mut(slot.get_or_insert_with(|| Arc::new(Self::default())));
        edit(ops);
        if ops.is_empty() {
            *slot = None;
        }
    }
}
/// A counter() or counters() request. None selects the innermost counter; a separator selects all levels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub name: Arc<str>,
    pub separator: Option<Arc<str>>,
    pub style: Style,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Decimal,
    DecimalLeadingZero,
    LowerAlpha,
    UpperAlpha,
    LowerGreek,
    LowerRoman,
    UpperRoman,
    Disc,
    Circle,
    Square,
    None,
    Symbols(Arc<Symbols>),
    Named(Arc<str>),
    Custom(Arc<named::Resolved>),
}
impl Style {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "decimal" => Self::Decimal,
            "decimal-leading-zero" => Self::DecimalLeadingZero,
            "lower-alpha" | "lower-latin" => Self::LowerAlpha,
            "upper-alpha" | "upper-latin" => Self::UpperAlpha,
            "lower-greek" => Self::LowerGreek,
            "lower-roman" => Self::LowerRoman,
            "upper-roman" => Self::UpperRoman,
            "disc" => Self::Disc,
            "circle" => Self::Circle,
            "square" => Self::Square,
            "none" => Self::None,
            _ => return None,
        })
    }
    /// A counter representation without list-marker prefixes or suffixes. Out-of-range systems fall back to decimal.
    pub fn format(&self, value: i32) -> String {
        match self {
            Self::Custom(style) => style.format(value),
            Self::Named(name) => Self::parse(name).unwrap_or_default().format(value),
            Self::Symbols(symbols) => symbols.format(value),
            Self::None => String::new(),
            Self::Disc => "•".into(),
            Self::Circle => "◦".into(),
            Self::Square => "▪".into(),
            Self::DecimalLeadingZero if (0..=9).contains(&value) => format!("0{value}"),
            Self::LowerAlpha | Self::UpperAlpha | Self::LowerGreek if value > 0 => {
                let alphabet = match self {
                    Self::LowerAlpha => "abcdefghijklmnopqrstuvwxyz",
                    Self::UpperAlpha => "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
                    _ => "αβγδεζηθικλμνξοπρστυφχψω",
                };
                let letters: Vec<_> = alphabet.chars().collect();
                let mut n = value as usize;
                let mut out = Vec::new();
                while n > 0 {
                    n -= 1;
                    out.push(letters[n % letters.len()]);
                    n /= letters.len();
                }
                out.into_iter().rev().collect()
            }
            Self::LowerRoman | Self::UpperRoman if (1..=3999).contains(&value) => {
                let mut n = value;
                let mut out = String::new();
                for (number, symbol) in [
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
                ] {
                    while n >= number {
                        out.push_str(symbol);
                        n -= number;
                    }
                }
                if self == &Self::LowerRoman {
                    out.make_ascii_lowercase();
                }
                out
            }
            _ => value.to_string(),
        }
    }
    /// Marker punctuation belongs to the requested style, even when its representation falls back.
    pub fn suffix(&self) -> &str {
        match self {
            Self::Custom(style) => style.suffix(),
            Self::Named(name) if matches!(name.as_ref(), "disc" | "circle" | "square") => " ",
            Self::None => "",
            Self::Disc | Self::Circle | Self::Square | Self::Symbols(_) => " ",
            _ => ". ",
        }
    }
    pub fn prefix(&self) -> &str {
        match self {
            Self::Custom(style) => style.prefix(),
            _ => "",
        }
    }
    pub fn name(&self) -> Option<&str> {
        Some(match self {
            Self::Decimal => "decimal",
            Self::DecimalLeadingZero => "decimal-leading-zero",
            Self::LowerAlpha => "lower-alpha",
            Self::UpperAlpha => "upper-alpha",
            Self::LowerGreek => "lower-greek",
            Self::LowerRoman => "lower-roman",
            Self::UpperRoman => "upper-roman",
            Self::Disc => "disc",
            Self::Circle => "circle",
            Self::Square => "square",
            Self::None => "none",
            Self::Named(name) => name,
            Self::Custom(style) => style.name(),
            _ => return None,
        })
    }
}
#[cfg(test)]
mod tests;
