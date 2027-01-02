//! The styles of W3C's Ready-made Counter Styles that aren't in data.rs, adapted from its stylesheet:
//! <https://w3c.github.io/predefined-counter-styles/> — see LICENSE-counter-styles.
//!
//! ready.txt has a line for each, sorted by name: its name, system, first number, range, prefix, suffix and symbols, with
//! tabs between them. A space separates symbols, including those made up of more than one code point. As records they
//! took three times the room, most of it addresses that a shared library fills in each time it's loaded.
use super::{Preset, PresetSystem, SymbolsSystem};
use std::sync::LazyLock;

pub(super) const COUNT: usize = 134;

/// The lines, found the first time a page names a style that isn't in data.rs.
static LINES: LazyLock<Box<[&str]>> = LazyLock::new(|| include_str!("ready.txt").lines().collect());

#[cfg(test)]
pub(super) fn name(i: usize) -> &'static str {
    LINES[i].split('\t').next().unwrap_or_default()
}

pub(super) fn place(name: &str) -> Option<usize> {
    LINES
        .binary_search_by(|line| line.split('\t').next().unwrap_or_default().cmp(name))
        .ok()
}

pub(super) fn preset(i: usize) -> Preset {
    let mut fields = LINES[i].split('\t');
    let mut next = || fields.next().unwrap_or_default();
    let (name, system, first, range, prefix, suffix, symbols) =
        (next(), next(), next(), next(), next(), next(), next());
    let sequence = |system| PresetSystem::Sequence(system, first.parse().unwrap_or(1), symbols);
    Preset {
        name,
        system: match system {
            "numeric" => sequence(SymbolsSystem::Numeric),
            "alphabetic" => sequence(SymbolsSystem::Alphabetic),
            "symbolic" => sequence(SymbolsSystem::Symbolic),
            "cyclic" => sequence(SymbolsSystem::Cyclic),
            "fixed" => sequence(SymbolsSystem::Fixed),
            _ => PresetSystem::Weights(symbols),
        },
        range: range
            .split_once(' ')
            .and_then(|(from, to)| Some((from.parse().ok()?, to.parse().ok()?))),
        prefix,
        suffix,
        ..Preset::DEFAULT
    }
}
