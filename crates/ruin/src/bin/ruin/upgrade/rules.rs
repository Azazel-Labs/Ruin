//! The renames each release brought, and Ruin's versions.

use super::controls::Kinds;

/// `0.220.0`, or as much of it as was written: `0.220` is `0.220.0`.
pub type Version = [u32; 3];

/// Reads a version, or a requirement of one (`^0.220`, `=0.220.1`).
pub fn version(text: &str) -> Option<Version> {
    let mut out = [0; 3];
    let text = text.trim().trim_start_matches(['^', '=', '~', 'v', ' ']);
    let mut parts = text.split('.');
    for (i, slot) in out.iter_mut().enumerate() {
        match parts.next() {
            Some(p) => *slot = p.parse().ok()?,
            None if i > 0 => {}
            None => return None,
        }
    }
    parts.next().is_none().then_some(out)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A CSS property, wherever its name is written.
    Property,
    /// An element in a form control that became a pseudo-element.
    Part,
    /// A pseudo-class.
    State,
    /// A function in `display`.
    Display,
    /// A property that people have to look at where it's the page's own (on `body`, `html` or `:root`), with why in place
    /// of a new name.
    About,
    /// What to say once to a project that has files with this ending, where the change can't be found in them.
    Files,
    /// An HTML attribute.
    Attribute,
    /// A function or constant of the C API, in code.
    Name,
    /// A change with code of its own here, by its name.
    With,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub kind: Kind,
    pub old: &'static str,
    pub new: &'static str,
    /// The control whose part it is.
    pub of: Kinds,
    /// The release that took the old name away.
    pub since: Version,
}

/// The rules of `text` for releases after `from`, or all of them when nobody knows where a project comes from: an old
/// name means nothing else, so a rule can't be wrong for a project that is newer.
pub fn rules(text: &'static str, from: Option<Version>) -> Result<Vec<Rule>, String> {
    let mut since = [0; 3];
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        if let Some(v) = line.strip_prefix("## ") {
            since = version(v)
                .or((v == "next").then_some(NEXT))
                .ok_or_else(|| format!("no version in `{line}`"))?;
        } else if !line.starts_with('#') {
            let rule = rule(line, since).ok_or_else(|| format!("can't read the rule `{line}`"))?;
            if from.is_none_or(|from| since > from) {
                out.push(rule);
            }
        }
    }
    Ok(out)
}

/// Changes with their own source transformations.
pub const BRACE_BINDINGS: &str = "brace-bindings";
pub const LINKED_ADDRESSES: &str = "linked-addresses";
pub const C_ANSWERS: &str = "c-answers";

/// The version of what the next release changes, until that has a number (`scripts/changes.py`).
const NEXT: Version = [u32::MAX; 3];

/// Whether a rule of this kind has something to say, and no new name.
fn says(kind: Kind) -> bool {
    matches!(kind, Kind::About | Kind::Files)
}

fn rule(line: &'static str, since: Version) -> Option<Rule> {
    if let Some(name) = line.strip_prefix("with ") {
        return [LINKED_ADDRESSES, C_ANSWERS, BRACE_BINDINGS]
            .contains(&name)
            .then_some(Rule {
                kind: Kind::With,
                old: name,
                new: "",
                of: Kinds::NONE,
                since,
            });
    }
    let kinds = [
        ("css property ", Kind::Property),
        ("css part ", Kind::Part),
        ("css state ", Kind::State),
        ("css display ", Kind::Display),
        ("about page property ", Kind::About),
        ("about files ", Kind::Files),
        ("html attribute ", Kind::Attribute),
        ("code name ", Kind::Name),
    ];
    let (rest, kind) = kinds.iter().find_map(|(p, k)| Some((line.strip_prefix(p)?, *k)))?;
    let (old, new) = rest.split_once(if says(kind) { ": " } else { " is " })?;
    let (old, of) = match old.split_once(" of ") {
        Some((old, of)) if kind == Kind::Part => (old, Kinds::named(of)?),
        None if kind != Kind::Part => (old, Kinds::NONE),
        _ => return None,
    };
    // Only a name that is clearly Ruin's can be replaced without knowing what it stands for.
    let by_place = matches!(
        kind,
        Kind::Attribute | Kind::State | Kind::Display | Kind::About | Kind::Files
    );
    let ours = old.to_ascii_lowercase().contains("ruin") || by_place;
    (ours && !old.contains(' ') && (says(kind) || !new.contains(' '))).then_some(Rule {
        kind,
        old,
        new,
        of,
        since,
    })
}

/// The rules that the tests go by.
#[cfg(test)]
pub const TESTS: &str = "## 0.9.0
css property -ruin-curve is -ruin-bend
css part ruin-check of checkbox is checkmark
css part ruin-check of switch is -ruin-slider-thumb
css part ruin-track of range is -ruin-slider-track
css part ruin-thumb of range is -ruin-slider-thumb
css part ruin-picker of select is picker(select)
css state drop is -ruin-drop
css state dragging is -ruin-drag
css display layout is -ruin-layout
about page property perspective: see
html attribute navscope is nav-scope
code name ruin_old is ruin_new
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(version("0.220"), Some([0, 220, 0]));
        assert_eq!(version("=0.219.3"), Some([0, 219, 3]));
        assert_eq!(version("*"), None);
        assert_eq!(version(""), None);
    }

    #[test]
    fn only_rules_after_the_projects_release() {
        let text = "## 0.3.0\ncss property -ruin-a is -ruin-b\n## 0.2.0\ncode name ruin_x is ruin_y\n";
        assert_eq!(rules(text, Some([0, 2, 0])).unwrap().len(), 1);
        assert_eq!(rules(text, None).unwrap().len(), 2);
        let next = "## next\nwith c-answers\nabout files gd: see\n## 0.3.0\ncss property -ruin-a is -ruin-b\n";
        assert_eq!(rules(next, Some([0, 3, 0])).unwrap().len(), 2);
        // Code that isn't there.
        assert!(rules("with linked-adresses", None).is_err());
        // A name anyone could have used.
        assert!(rules("css property color is colour", None).is_err());
    }

    #[test]
    fn the_rules_read() {
        rules(crate::upgrade::RULES, None).unwrap();
    }
}
