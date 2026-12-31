//! BCP 47 registry aliases and RFC 5646 section 4.5 extlang form.
use super::registry::*;
use crate::sort::Sort as _;

fn lookup<'a>(table: &'a [(&str, &str)], key: &str) -> Option<&'a str> {
    table.binary_search_by_key(&key, |&(k, _)| k).ok().map(|i| table[i].1)
}

pub(super) fn extlang(raw: &str) -> String {
    normalize(raw, true)
}

pub(crate) fn canonical(raw: &str) -> String {
    normalize(raw, false)
}

fn normalize(raw: &str, extlang: bool) -> String {
    let lower = raw.to_ascii_lowercase();
    let input = lookup(TAGS, &lower).unwrap_or(&lower);
    let mut parts: Vec<_> = input.split('-').collect();
    // Invalid language codes can still be compared by :lang(). Do not trim or reinterpret them.
    if !parts
        .iter()
        .all(|p| *p == "*" || (!p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric())))
        || !(parts[0] == "*"
            || ((2..=8).contains(&parts[0].len()) && parts[0].bytes().all(|b| b.is_ascii_alphabetic())))
    {
        return input.to_owned();
    }
    while let Some(preferred) = lookup(LANGUAGES, parts[0]) {
        parts[0] = preferred;
    }
    // Canonical form removes a registered extlang's prefix; extlang form restores the
    // preferred language's registered prefix after deprecated aliases have been resolved.
    if parts.len() > 1 && lookup(EXTLANGS, parts[1]) == Some(parts[0]) {
        parts.remove(0);
        while let Some(preferred) = lookup(LANGUAGES, parts[0]) {
            parts[0] = preferred;
        }
    }
    let end = parts
        .iter()
        .position(|p| p.len() == 1 && *p != "*")
        .unwrap_or(parts.len());
    for part in &mut parts[1..end] {
        let table = if part.len() == 4 && part.bytes().all(|b| b.is_ascii_alphabetic()) {
            SCRIPTS
        } else if part.len() == 2 || (part.len() == 3 && part.bytes().all(|b| b.is_ascii_digit())) {
            REGIONS
        } else {
            VARIANTS
        };
        while let Some(preferred) = lookup(table, part) {
            *part = preferred;
        }
    }
    // Keep extension payloads opaque and private use last; sort complete extension sequences.
    let mut extensions = Vec::new();
    let mut at = end;
    while at < parts.len() {
        let stop = if parts[at] == "x" {
            parts.len()
        } else {
            (at + 1..parts.len())
                .find(|&i| parts[i].len() == 1)
                .unwrap_or(parts.len())
        };
        extensions.push(&parts[at..stop]);
        at = stop;
    }
    extensions.order_by_key(|e| (e[0] == "x", e[0]));
    let mut result = Vec::new();
    if extlang && let Some(prefix) = lookup(EXTLANGS, parts[0]) {
        result.push(prefix);
    }
    result.extend_from_slice(&parts[..end]);
    for extension in extensions {
        result.extend_from_slice(extension);
    }
    result.join("-")
}
