//! The names of a program's values, as markup has them.

/// `name` without what doesn't count.
fn bare(name: &str) -> String {
    name.chars()
        .filter(|&c| c != '_')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether two names are one, however they're written: `max_health` and `maxHealth`.
pub fn same(a: &str, b: &str) -> bool {
    a == b || bare(a) == bare(b)
}

/// The one of `known` that a slip of the keyboard would make `name`.
pub fn closest<'a>(name: &str, known: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let known: Vec<(String, &str)> = known.map(|k| (bare(k), k)).collect();
    let name = bare(name);
    let close = crate::dom::diag::suggest(&name, known.iter().map(|(k, _)| k.as_str()))?.to_owned();
    known.iter().find(|(k, _)| *k == close).map(|&(_, k)| k)
}
