//! Read the Linux x64 record that the history page selects for “Every machine”.

use ruin::dom::json::{self, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

// Scene, then library. Missing measurements stay missing, including a failed frame.
pub type Times = BTreeMap<String, BTreeMap<String, f64>>;

pub struct Release {
    pub version: String,
    pub cpu: String,
    pub changed: bool,
    pub prepare: Times,
    pub complete: Times,
}

fn read(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    json::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn field<'a>(object: &'a Value, key: &str) -> Result<&'a str, String> {
    object.at(key).as_str().ok_or_else(|| format!("missing {key}"))
}

// Earlier releases needed substitutions or lacked scenes. Keep them in the
// archive, outside the default comparison in page/index.html and both SVGs.
pub const FIRST: &str = "0.219.0";

fn version_key(version: &str) -> Result<([u32; 3], bool), String> {
    let (core, stable) = version
        .split_once('-')
        .map_or((version, true), |(core, _)| (core, false));
    let invalid = || format!("invalid release version: {version}");
    let mut parts = core.split('.');
    let mut numbers = [0; 3];
    for part in &mut numbers {
        *part = parts.next().ok_or_else(invalid)?.parse().map_err(|_| invalid())?;
    }
    if parts.next().is_some() {
        return Err(invalid());
    }
    Ok((numbers, stable))
}

fn times(suite: &Value, library: &str, metric: &str) -> Result<Times, String> {
    let mut times = Times::new();
    for row in suite.at("results").items() {
        let value = row.at(metric);
        if value.is_null() || row.at("completed").as_f64().is_some_and(|n| n <= 0.) {
            continue;
        }
        let us = value
            .as_f64()
            .filter(|v| v.is_finite() && *v >= 0.)
            .ok_or_else(|| format!("invalid {metric} for {:?}", row.at("scene")))?;
        times
            .entry(field(row, "scene")?.to_owned())
            .or_default()
            .insert(field(row, library)?.to_owned(), us);
    }
    Ok(times)
}

pub fn releases(data: &Path) -> Result<Vec<Release>, String> {
    let index = read(&data.join("index.json"))?;
    let Value::Array(versions) = index.at("versions") else {
        return Err("index.json has no versions array".into());
    };
    let mut history = Vec::new();
    let mut previous = None;
    let first = version_key(FIRST)?;
    for version in versions {
        let entry = version.at("platforms").at("linux-x64");
        let name = field(version, "version")?;
        if entry.is_null() || version_key(name)? < first {
            continue;
        }
        let path = field(entry, "file")?;
        let record = read(&data.join(path))?;
        // A change of harness or of another library, as in page/index.html.
        let mut libraries = BTreeMap::new();
        if let Value::Object(pairs) = record.at("libraries") {
            for (name, value) in pairs {
                if !name.starts_with("glyphux") {
                    libraries.insert(name.clone(), value.clone());
                }
            }
        }
        let setup = (field(entry, "harness")?, libraries);
        let cpu = record
            .at("hardware")
            .at("cpu")
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| entry.at("cpu").as_str())
            .unwrap_or_default();
        history.push(Release {
            version: name.to_owned(),
            cpu: cpu.to_owned(),
            changed: previous.as_ref().is_some_and(|p| p != &setup),
            prepare: times(record.at("prepare"), "library", "median_us").map_err(|e| format!("{path}: {e}"))?,
            complete: times(record.at("software").at("1x"), "backend", "complete_us")
                .map_err(|e| format!("{path}: {e}"))?,
        });
        previous = Some(setup);
    }
    Ok(history)
}
