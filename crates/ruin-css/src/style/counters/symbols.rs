//! Anonymous CSS Counter Styles Level 3 systems. Image symbols need a separate representation.
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SymbolsSystem {
    Cyclic,
    Numeric,
    Alphabetic,
    #[default]
    Symbolic,
    Fixed,
}
impl SymbolsSystem {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "cyclic" => Self::Cyclic,
            "numeric" => Self::Numeric,
            "alphabetic" => Self::Alphabetic,
            "symbolic" => Self::Symbolic,
            "fixed" => Self::Fixed,
            _ => return None,
        })
    }
}

/// A validated, immutable alphabet. Cloning a computed style shares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbols {
    system: SymbolsSystem,
    symbols: Arc<[Arc<str>]>,
}
impl Symbols {
    pub fn new(system: SymbolsSystem, symbols: Arc<[Arc<str>]>) -> Option<Self> {
        let minimum = if matches!(system, SymbolsSystem::Numeric | SymbolsSystem::Alphabetic) {
            2
        } else {
            1
        };
        (symbols.len() >= minimum).then_some(Self { system, symbols })
    }

    /// CSS permits a representation limit of at least 60 code points. Bound work and output at 256.
    /// The negative sign counts toward this implementation's limit; oversized values use decimal.
    pub fn format(&self, value: i32) -> String {
        let negative = self.system == SymbolsSystem::Numeric && value < 0;
        let n = if negative {
            i64::from(value).abs()
        } else {
            i64::from(value)
        };
        let result = self
            .initial(n, 1)
            .and_then(|s| if negative { bounded_join(&["-", &s]) } else { Some(s) });
        result.unwrap_or_else(|| value.to_string())
    }

    pub(super) fn initial(&self, value: i64, first: i32) -> Option<String> {
        use SymbolsSystem::*;
        const LIMIT: usize = 256;
        let count = self.symbols.len() as u64;
        let mut out = String::new();
        let mut remaining = LIMIT;
        let mut append = |symbol: &str, repeats: u64| -> Option<()> {
            let length = symbol.chars().take(LIMIT + 1).count();
            // Empty symbols can repeat billions of times without producing any output.
            if length == 0 {
                return Some(());
            }
            let total = (length as u64).checked_mul(repeats)?;
            if total > remaining as u64 {
                return None;
            }
            remaining -= total as usize;
            for _ in 0..repeats {
                out.push_str(symbol);
            }
            Some(())
        };
        match self.system {
            Cyclic => {
                let index = (value - 1).rem_euclid(count as i64) as usize;
                append(&self.symbols[index], 1)?;
            }
            Fixed => {
                let index = value - i64::from(first);
                if index < 0 || index as u64 >= count {
                    return None;
                }
                append(&self.symbols[index as usize], 1)?;
            }
            Symbolic => {
                if value < 1 {
                    return None;
                }
                let n = value as u64 - 1;
                append(&self.symbols[(n % count) as usize], n / count + 1)?;
            }
            Numeric | Alphabetic => {
                if self.system == Alphabetic && value < 1 {
                    return None;
                }
                if value < 0 {
                    return None;
                }
                let mut n = value as u64;
                // Even base two takes at most 32 digits for a signed 32-bit counter.
                let mut digits = [0; 32];
                let mut len = 0;
                loop {
                    if self.system == Alphabetic {
                        n -= 1;
                    }
                    digits[len] = (n % count) as usize;
                    len += 1;
                    n /= count;
                    if n == 0 {
                        break;
                    }
                }
                for &digit in digits[..len].iter().rev() {
                    append(&self.symbols[digit], 1)?;
                }
            }
        }
        Some(out)
    }
}

pub(super) fn bounded_join(parts: &[&str]) -> Option<String> {
    (parts.iter().flat_map(|s| s.chars()).take(257).count() <= 256).then(|| parts.concat())
}

crate::style::compiled::wire::wire! { struct Symbols { system, symbols } }
