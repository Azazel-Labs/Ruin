//! The CSS of the files: the classes and variables it has, and what could come next in it.

use std::ops::Range;
use std::path::Path;

use ruin::style::props::{PROPERTIES, PropSpec};
use ruin::style::selector::pseudo_classes;
use ruin::style::values::color_names;

use super::project::Project;
use super::scan::What;

/// A `.class` or a `--variable` where the CSS says it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Name<'a> {
    pub path: &'a Path,
    /// With its `.` or `--`.
    pub name: &'a str,
    /// Without the `.`.
    pub at: Range<usize>,
    /// The rule around it, or what the variable is.
    pub about: &'a str,
}

impl Project {
    /// Each piece of CSS that the files and pages have, and where it starts.
    pub fn styles(&self) -> impl Iterator<Item = (&Path, &str, Range<usize>)> {
        let of_files = self.paths.iter().zip(&self.files).flat_map(|(path, file)| {
            let css = file.tokens.iter().filter(|t| t.what == What::Css);
            css.map(move |t| (&**path, &*file.text, t.at.clone()))
        });
        let of_pages = self.pages.iter().flat_map(|(path, text)| {
            let all: Vec<Range<usize>> = match path.extension().is_some_and(|e| e == "css") {
                true => std::iter::once(0..text.len()).collect(),
                false => styles_in(text).collect(),
            };
            all.into_iter().map(move |at| (&**path, &**text, at))
        });
        of_files.chain(of_pages)
    }

    /// The classes that the CSS has rules for, each as often as it's there.
    pub fn classes(&self) -> Vec<Name<'_>> {
        self.named('.')
    }

    /// The variables that it gives a value.
    pub fn css_variables(&self) -> Vec<Name<'_>> {
        self.named('-')
    }

    fn named(&self, first: char) -> Vec<Name<'_>> {
        let mut found = vec![];
        for (path, text, piece) in self.styles() {
            let css = &text[piece.clone()];
            for (i, _) in css.match_indices(if first == '.' { "." } else { "--" }) {
                let from = i + usize::from(first == '.');
                let len = css[from..].find(|c| !is_in_ident(c)).unwrap_or(css.len() - from);
                let name = &css[i..from + len];
                let before = css[..i].trim_end().chars().next_back();
                let about = if first == '.' {
                    if len == 0 || css[from..].starts_with(|c: char| c.is_ascii_digit()) || !is_selector(css, i) {
                        continue;
                    }
                    let start = css[..i].rfind(['{', '}', ';', '/']).map_or(0, |i| i + 1);
                    let end = css[i..].find('{').map_or(css.len(), |e| i + e);
                    css[start..end].trim()
                } else {
                    let after = css[from + len..].trim_start();
                    if len < 3 || !before.is_none_or(|c| matches!(c, '{' | '}' | ';' | '/')) || !after.starts_with(':')
                    {
                        continue;
                    }
                    after[1..].split([';', '}']).next().unwrap_or_default().trim()
                };
                let at = piece.start + from..piece.start + from + len;
                found.push(Name { path, name, at, about });
            }
        }
        found
    }
}

/// Where the `<style>`s of a page are.
fn styles_in(text: &str) -> impl Iterator<Item = Range<usize>> {
    text.match_indices("<style").filter_map(|(i, _)| {
        let start = i + text[i..].find('>')? + 1;
        Some(start..start + text[start..].find("</style>")?)
    })
}

pub(super) fn is_in_ident(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '-' | '_')
}

/// Where CSS is written.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CssIn {
    /// A `<style>`, which has rules.
    Sheet,
    /// A `style` attribute, which has the inside of one.
    Attribute,
}

/// Whether place `at` is in a rule's selector: a `{` comes before the next `;` or `}`, and no text or comment is around it.
fn is_selector(css: &str, at: usize) -> bool {
    let after = css[at..].find(['{', '}', ';']).map(|i| css.as_bytes()[at + i]);
    let comment = css[..at].rfind("/*").is_some_and(|i| !css[i..at].contains("*/"));
    after == Some(b'{') && !comment
}

/// What comes at the end of some CSS.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Next<'a> {
    Nothing,
    /// A selector, or a property too when it's in a rule's braces.
    Selector {
        is_in_rule: bool,
    },
    /// After a `.` or `:` of one.
    Class,
    Pseudo,
    AtRule,
    /// A value of this property.
    Value(&'a str),
    /// In `var(…)`.
    Variable,
}

/// What can come at the end of `css`, of which the last `len` bytes are what's typed of it so far.
pub(super) fn next(css: &str, place: CssIn) -> (Next<'_>, usize) {
    let bare = css.trim_end_matches(is_in_ident);
    let typed = css.len() - bare.len();
    if css.rfind("/*").is_some_and(|i| !css[i..].contains("*/")) {
        return (Next::Nothing, typed);
    }
    let start = bare.rfind(['{', '}', ';']).map_or(0, |i| i + 1);
    let start = bare[start..].rfind("*/").map_or(start, |i| start + i + 2);
    let here = bare[start..].trim_start();
    let count = |c| bare.matches(c).count();
    let is_in_rule = place == CssIn::Attribute || {
        // In `@media … {`, a rule comes, and no property.
        let open = innermost(bare);
        count('{') > count('}') && !open.is_some_and(|head| head.starts_with('@') && !head.starts_with("@font-face"))
    };
    if here.starts_with('@') {
        let next = if here.len() == 1 { Next::AtRule } else { Next::Nothing };
        return (next, typed);
    }
    if let Some((name, value)) = here.split_once(':')
        && is_in_rule
        && name.trim().chars().all(is_in_ident)
        && !name.is_empty()
        && !matches!(name.chars().next(), Some('&'))
    {
        let quotes = value.matches('"').count();
        let next = match () {
            () if quotes % 2 == 1 => Next::Nothing,
            () if value.trim_end().ends_with("var(") => Next::Variable,
            () => Next::Value(name.trim()),
        };
        return (next, typed);
    }
    let next = match here.chars().next_back() {
        Some('.') => Next::Class,
        Some(':') => Next::Pseudo,
        Some('#' | '[' | '=' | '"') => Next::Nothing,
        None => Next::Selector { is_in_rule },
        Some(_) => Next::Selector { is_in_rule: false },
    };
    (next, typed)
}

/// What's before the innermost `{` that's open at the end of `css`.
fn innermost(css: &str) -> Option<&str> {
    let mut depth = 0;
    let open = css.char_indices().rev().find(|(_, c)| {
        depth += match c {
            '}' => 1,
            '{' => -1,
            _ => 0,
        };
        depth < 0
    })?;
    let head = &css[..open.0];
    Some(head[head.rfind(['{', '}', ';']).map_or(0, |i| i + 1)..].trim())
}

pub(super) fn property(name: &str) -> Option<&'static PropSpec> {
    PROPERTIES.iter().find(|p| p.name == name)
}

/// The words that the value of property `name` can have. One that ends in `(` is a function.
pub(super) fn values(name: &str) -> Vec<&'static str> {
    let mut all: Vec<&str> = vec![];
    let mut takes_color = false;
    if let Some(p) = property(name) {
        takes_color = p.syntax.contains("color>") || p.syntax.contains("<shadow>") || p.syntax.contains("<bg-layer>");
        let mut rest = p.syntax;
        while let Some(i) = rest.find(|c: char| c.is_ascii_alphabetic() || c == '<') {
            rest = &rest[i..];
            if rest.starts_with('<')
                && rest[1..].starts_with(|c: char| c.is_ascii_alphabetic())
                && !rest.starts_with("<start")
            {
                let end = rest.find('>').map_or(rest.len(), |i| i + 1);
                match &rest[..end] {
                    "<border-style>" | "<outline-style>" => all.extend(["solid", "dashed", "dotted", "double", "none"]),
                    "<easing>" | "<timing-function>" => {
                        all.extend([
                            "linear",
                            "ease",
                            "ease-in",
                            "ease-out",
                            "ease-in-out",
                            "cubic-bezier(",
                            "steps(",
                        ]);
                    }
                    _ => {}
                }
                rest = &rest[end..];
                continue;
            }
            rest = rest.trim_start_matches('<');
            let len = rest.find(|c| !is_in_ident(c)).unwrap_or(rest.len());
            let is_function = rest[len..].starts_with('(');
            let word = &rest[..len + usize::from(is_function)];
            if !matches!(word, "where" | "and" | "or" | "") {
                all.push(word);
            }
            rest = &rest[len..];
        }
    }
    if takes_color {
        all.extend(["rgb(", "hsl(", "oklch(", "color-mix(", "currentcolor", "transparent"]);
        all.extend(color_names().filter(|n| *n != "transparent"));
    }
    all.extend(["var(", "calc(", "inherit", "initial", "unset", "revert"]);
    let mut seen = std::collections::HashSet::new();
    all.retain(|w| seen.insert(*w));
    all
}

/// The pseudo-classes and pseudo-elements, without their colons.
pub(super) fn pseudos() -> impl Iterator<Item = &'static str> {
    pseudo_classes()
}

pub(super) const AT_RULES: [(&str, &str); 8] = [
    ("media", "media (${1:min-width: 600px}) {\n\t$0\n}"),
    ("keyframes", "keyframes ${1:name} {\n\tfrom { $2 }\n\tto { $0 }\n}"),
    ("container", "container (${1:min-width: 400px}) {\n\t$0\n}"),
    ("supports", "supports (${1:display: grid}) {\n\t$0\n}"),
    ("layer", "layer ${1:name} {\n\t$0\n}"),
    (
        "font-face",
        "font-face {\n\tfont-family: \"${1:name}\";\n\tsrc: url(\"$0\");\n}",
    ),
    (
        "property",
        "property --${1:name} {\n\tsyntax: \"${2:<length>}\";\n\tinherits: ${3:false};\n\tinitial-value: $0;\n}",
    ),
    ("starting-style", "starting-style {\n\t$0\n}"),
];
