//! The C library's features, as its `Cargo.toml` has them: what each one is, in the comment above it, and which others it
//! turns on.

use std::collections::BTreeSet;
use std::path::Path;

use crate::toml::{self, Value};

/// The library's features.
pub struct Features(Vec<Feature>);

/// One of them.
pub struct Feature {
    pub name: String,
    /// The comment above it in `Cargo.toml`.
    pub about: String,
    /// The library's own features that it turns on.
    turns_on: Vec<String>,
    /// It's a name for some others, and nothing itself.
    pub group: bool,
}

impl Features {
    /// Those of the crate at `crate_dir`.
    pub fn of(crate_dir: &Path) -> Result<Features, String> {
        let path = crate_dir.join("Cargo.toml");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
        Features::read(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn read(cargo_toml: &str) -> Result<Features, String> {
        // The rest of the file is Cargo's to read.
        let mut table = String::new();
        let mut inside = false;
        for line in cargo_toml.lines() {
            if line.starts_with('[') {
                inside = line.trim_end() == "[features]";
            }
            table.push_str(if inside { line } else { "" });
            table.push('\n');
        }
        let tables = toml::read(&table)?;
        let entries = &tables
            .iter()
            .find(|t| t.name == "features")
            .ok_or("there's no [features]")?
            .entries;
        let mut features = Vec::new();
        for e in entries {
            let Value::List(all) = &e.value else {
                return Err(format!("line {}: a feature is a list", e.line));
            };
            let turns_on: Vec<_> = all
                .iter()
                .filter(|f| entries.iter().any(|e| e.key == **f))
                .cloned()
                .collect();
            features.push(Feature {
                name: e.key.clone(),
                about: e.about.join(" "),
                group: !all.is_empty() && turns_on.len() == all.len(),
                turns_on,
            });
        }
        Ok(Features(features))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Feature> {
        self.0.iter()
    }

    /// What naming `chosen` turns on: themselves and what they turn on, without the names that stand for others.
    pub fn on<'a>(&self, chosen: impl IntoIterator<Item = &'a str>) -> Result<BTreeSet<String>, String> {
        let mut on = BTreeSet::new();
        let mut next: Vec<&str> = chosen.into_iter().collect();
        while let Some(name) = next.pop() {
            let Some(feature) = self.0.iter().find(|f| f.name == name) else {
                let names: Vec<_> = self.0.iter().map(|f| f.name.as_str()).collect();
                return Err(format!(
                    "the C library has no feature {name:?}, only {}",
                    names.join(", ")
                ));
            };
            if on.insert(name.to_owned()) {
                next.extend(feature.turns_on.iter().map(String::as_str));
            }
        }
        on.retain(|name| self.0.iter().any(|f| f.name == *name && !f.group));
        Ok(on)
    }

    /// The ones that are on when nobody says otherwise.
    pub fn default(&self) -> Result<BTreeSet<String>, String> {
        self.on(self.0.iter().map(|f| f.name.as_str()).filter(|f| *f == "default"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feature_turns_on_others() {
        let f = Features::read(
            "[package]\nname = \"x\"\nversion = { workspace = true }\n[features]\n# All.\ndefault = [\"api\"]\napi = [\"a\", \"b\"]\n# It's a,\n# with b.\n\
             a = [\"b\", \"dep:x\"]\nb = []\nc = [\"x/c\"]\n[dependencies]\nx = 1\n",
        )
        .unwrap();
        let on = |names: &[&str]| {
            f.on(names.iter().copied())
                .unwrap()
                .into_iter()
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(on(&["default"]), "a b");
        assert_eq!(on(&["a"]), "a b");
        assert_eq!(on(&["c", "b"]), "b c");
        assert_eq!(on(&[]), "");
        assert_eq!(f.default().unwrap(), f.on(["api"]).unwrap());
        assert_eq!(f.0[2].about, "It's a, with b.");
        assert!(
            f.on(["d"])
                .unwrap_err()
                .contains("no feature \"d\", only default, api, a, b, c")
        );
    }
}
