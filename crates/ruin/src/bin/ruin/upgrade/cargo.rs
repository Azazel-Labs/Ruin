//! Which Ruin a `Cargo.toml` asks for, and asking for the new one there.

use std::ops::Range;

use super::css::{Found, What};
use super::rules::{Version, version};

/// Ruin's crates, which are released together.
const OURS: [&str; 8] = [
    "ruin",
    "ruin-css",
    "ruin-layout",
    "ruin-paint",
    "ruin-macros",
    "ruin-precompiled",
    "ruin-capi",
    "ruin-app",
];

/// Whether `text` is the `Cargo.toml` of one of Ruin's own crates.
pub fn is_ruins(text: &str) -> bool {
    let mut package = false;
    text.lines().map(str::trim).any(|line| {
        if line.starts_with('[') {
            package = line == "[package]";
        }
        let name = line.strip_prefix("name").and_then(|l| l.trim_start().strip_prefix('='));
        package && name.is_some_and(|n| OURS.contains(&n.trim().trim_matches('"')))
    })
}

/// Each version of Ruin that `text` asks for, as it's written, and where: `ruin = "0.220"`, `ruin = { version = "0.220" }`,
/// `ruin.version = "0.220"`, a `[dependencies.ruin]` of its own, and any of them under another name with
/// `package = "ruin"`.
pub fn asked(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    // What the lines are in: a list of dependencies, or one of Ruin.
    let (mut list, mut one) = (false, false);
    let mut at = 0;
    while at < text.len() {
        let end = text[at..].find('\n').map_or(text.len(), |n| at + n + 1);
        let line = &text[at..end];
        let start = at;
        at = end;
        let trimmed = line.trim();
        if let Some(header) = trimmed.strip_prefix('[') {
            let header = header.split(']').next().unwrap_or("");
            let (before, name) = header.rsplit_once('.').unwrap_or(("", header));
            list = name.trim().ends_with("dependencies");
            let rest = &text[end..];
            let rest = &rest[..rest.find("\n[").unwrap_or(rest.len())];
            one = before.trim().ends_with("dependencies") && (ours(name) || renamed(rest));
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| !trimmed.starts_with('#')) else {
            continue;
        };
        let from = start + key.len() + 1;
        let (name, field) = key.split_once('.').unwrap_or((key, ""));
        if one && key.trim() == "version" || list && field.trim() == "version" && ours(name) {
            out.extend(string(text, from));
        } else if list && field.is_empty() && value.trim_start().starts_with('{') {
            let table = from..from + table(&text[from..]);
            if ours(name) && !text[table.clone()].contains("package") || renamed(&text[table.clone()]) {
                out.extend(field_at(&text[table.clone()], "version").and_then(|v| string(text, table.start + v)));
            }
            at = at.max(table.end);
        } else if list && field.is_empty() && ours(name) {
            out.extend(string(text, from));
        }
    }
    out
}

fn ours(name: &str) -> bool {
    OURS.contains(&name.trim().trim_matches(['"', '\'']))
}

/// Whether a dependency's fields say that it's Ruin under another name.
fn renamed(fields: &str) -> bool {
    field_at(fields, "package")
        .and_then(|at| string(fields, at))
        .is_some_and(|name| ours(&fields[name]))
}

/// Past the `=` of the field `name`.
fn field_at(fields: &str, name: &str) -> Option<usize> {
    fields.match_indices(name).find_map(|(i, _)| {
        let first = fields[..i].trim_end_matches([' ', '\t']).ends_with([',', '{', '\n']) || i == 0;
        let after = &fields[i + name.len()..];
        let eq = after.trim_start().strip_prefix('=')?;
        first.then_some(fields.len() - eq.len())
    })
}

/// What's in the quotes that follow `from`, when nothing but space comes before them.
fn string(text: &str, from: usize) -> Option<Range<usize>> {
    let rest = text[from..].trim_start();
    let quote = rest.chars().next().filter(|c| ['"', '\''].contains(c))?;
    let start = text.len() - rest.len() + 1;
    Some(start..start + text[start..].find(quote)?)
}

/// The length of the inline table that `text` starts with, which may run over lines in a list.
fn table(text: &str) -> usize {
    let (mut depth, mut quote) = (0, None);
    for (i, c) in text.char_indices() {
        match c {
            _ if quote.is_some() => quote = quote.filter(|q| *q != c),
            '"' | '\'' => quote = Some(c),
            '{' => depth += 1,
            '}' if depth == 1 => return i + 1,
            '}' => depth -= 1,
            _ => {}
        }
    }
    text.len()
}

/// Has `text` ask for `ruin` where it asks for an older one.
pub fn find(text: &str, ruin: Version, out: &mut Vec<Found>) {
    for span in asked(text) {
        let old = &text[span.clone()];
        let Some(v) = version(old) else {
            if old.trim() != "*" {
                let why = format!("this asks for Ruin as `{old}`: see that {} is in that", shown(ruin));
                out.push(Found {
                    span,
                    what: What::Left(why),
                });
            }
            continue;
        };
        let new = asking(old, ruin);
        if v < ruin && version(&new) > Some(v) {
            out.push(Found {
                span,
                what: What::Change(new),
            });
        }
    }
}

/// `ruin`, written with as many numbers as `old` is, and its `=` or `^`.
fn asking(old: &str, ruin: Version) -> String {
    let sign = &old[..old.len() - old.trim_start_matches(['^', '=', '~', ' ']).len()];
    let numbers: Vec<String> = ruin.iter().take(old.split('.').count()).map(u32::to_string).collect();
    format!("{sign}{}", numbers.join("."))
}

pub fn shown(v: Version) -> String {
    v.map(|n| n.to_string()).join(".")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::apply;

    #[test]
    fn the_version_moves_as_its_written() {
        for (old, new) in [
            (
                "[dependencies]\nruin = \"0.220\"\n",
                "[dependencies]\nruin = \"0.222\"\n",
            ),
            (
                "[dependencies]\r\nruin = \"=0.219.1\" # pinned\r\n",
                "[dependencies]\r\nruin = \"=0.222.0\" # pinned\r\n",
            ),
            (
                "[target.'cfg(windows)'.dev-dependencies]\nruin = { features = [\n  \"wgpu\", # \"}\"\n], version = \"0.220.0\" }\n",
                "[target.'cfg(windows)'.dev-dependencies]\nruin = { features = [\n  \"wgpu\", # \"}\"\n], version = \"0.222.0\" }\n",
            ),
            (
                "[workspace.dependencies]\nruin.version = \"0.220\"\n",
                "[workspace.dependencies]\nruin.version = \"0.222\"\n",
            ),
            (
                "[dependencies.ruin]\nversion = \"0.220\"\n",
                "[dependencies.ruin]\nversion = \"0.222\"\n",
            ),
            (
                "[dependencies.ui]\nversion = '0.220'\npackage = \"ruin\"\n",
                "[dependencies.ui]\nversion = '0.222'\npackage = \"ruin\"\n",
            ),
            (
                "[dependencies]\nui = { package = \"ruin\", version = \"0.220\" }\n",
                "[dependencies]\nui = { package = \"ruin\", version = \"0.222\" }\n",
            ),
        ] {
            for (text, changes) in [(old, 1), (new, 0)] {
                let mut out = Vec::new();
                find(text, [0, 222, 0], &mut out);
                assert_eq!((apply(text, &out), out.len()), (new.to_string(), changes), "{text}");
            }
        }
    }

    #[test]
    fn what_isnt_ruins_version() {
        for text in [
            "[package]\nname = \"game\"\nversion = \"0.1.0\"\n[package.metadata]\nruin = \"0.1\"\n",
            "[dependencies]\nruination = \"0.1\"\nruin = { path = \"../ruin\" }\n# ruin = \"0.1\"\nruin.workspace = true\n",
            "[dependencies]\nruin = { package = \"other\", version = \"0.1\" }\nruin = \"*\"\nruin = \"0\"\n",
            "[dependencies.other]\nversion = \"0.1\"\n\n[dependencies.ui]\npackage = \"ruin\"\n",
            "[dependencies]\nruin = { version",
        ] {
            let mut out = Vec::new();
            find(text, [0, 222, 0], &mut out);
            assert_eq!(out, [], "{text}");
        }
        let mut out = Vec::new();
        find("[dependencies]\nruin = \">=0.218, <0.221\"\n", [0, 222, 0], &mut out);
        assert!(matches!(
            &out[..],
            [Found {
                what: What::Left(_),
                ..
            }]
        ));
        assert!(
            is_ruins("[package]\nname = \"ruin-css\"\n")
                && !is_ruins("[package]\nname = \"game\"\n[[bin]]\nname = \"ruin\"\n")
        );
    }
}
