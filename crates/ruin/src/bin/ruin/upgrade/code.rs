//! Old names in code: CSS and HTML in its strings and in `css!`, and the C API's names. It knows where a
//! language's strings and comments are, and nothing else of it.

use std::ops::Range;

use super::answers;
use super::bindings;
use super::controls::Controls;
use super::css::{Css, Found, What};
use super::markup;
use super::rules::{C_ANSWERS, Kind, Rule};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Language {
    Rust,
    /// C and C++.
    C,
    /// C#, Swift, Java and Kotlin, and Godot's scenes: strings in double quotes, and `//` before a comment.
    CSharp,
    Lua,
    /// GDScript and Python.
    Hash,
    /// JavaScript, and whatever a page's `<script>` holds.
    Script,
}

/// A string's content, and whether a backslash in it is only a backslash.
struct Text {
    span: Range<usize>,
    raw: bool,
}

/// The strings of `code`, and what's neither a string nor a comment.
fn split(code: &str, lang: Language) -> (Vec<Text>, Vec<Range<usize>>) {
    use Language::*;
    let b = code.as_bytes();
    let (mut strings, mut rest) = (Vec::new(), Vec::new());
    let (mut i, mut from) = (0, 0);
    let past = |i: usize, close: &str| {
        code[i..]
            .find(close)
            .map_or((b.len(), b.len()), |e| (i + e, i + e + close.len()))
    };
    while i < b.len() {
        let start = i;
        let s = &b[i..];
        let word = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        // A comment.
        let line = match lang {
            Lua => s.starts_with(b"--"),
            Hash => s[0] == b'#',
            _ => s.starts_with(b"//"),
        };
        if lang == Lua && s.starts_with(b"--[[") {
            i = past(i, "]]").1;
        } else if line {
            i = past(i, "\n").0;
        } else if s.starts_with(b"/*") && !matches!(lang, Lua | Hash) {
            let mut depth = 1;
            i += 2;
            while i < b.len() && depth > 0 {
                if b[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else if lang == Rust && b[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
        } else if let Some((open, close)) = long(code, i, lang, word) {
            let (end, after) = past(i + open, &close);
            strings.push(Text {
                span: i + open..end,
                raw: lang != Hash,
            });
            i = after;
        } else if s[0] == b'"' || s[0] == b'\'' && !matches!(lang, Rust | C | CSharp) || s[0] == b'`' && lang == Script
        {
            i += 1;
            let verbatim = lang == CSharp
                && start > 0
                && (b[start - 1] == b'@' || start > 1 && b[start - 2] == b'@' && b[start - 1] == b'$');
            while i < b.len() && b[i] != s[0] {
                i += if b[i] == b'\\' && !verbatim { 2 } else { 1 };
            }
            i = i.min(b.len());
            strings.push(Text {
                span: start + 1..i,
                raw: verbatim,
            });
            i = (i + 1).min(b.len());
        } else if s[0] == b'\'' {
            // A character, or a lifetime.
            let c = code[i + 1..].chars().next().map_or(0, char::len_utf8);
            if b.get(i + 1) == Some(&b'\\') {
                i = past(code.ceil_char_boundary(i + 3), "'").1;
            } else if b.get(i + 1 + c) == Some(&b'\'') {
                i += c + 2;
            } else {
                i += 1;
            }
            continue;
        } else {
            i += code[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        rest.push(from..start);
        from = i;
    }
    rest.push(from..b.len());
    (strings, rest)
}

/// The length of what opens a string that ends at a longer mark than one quote, and that mark.
fn long(code: &str, i: usize, lang: Language, word: bool) -> Option<(usize, String)> {
    let s = &code[i..];
    match lang {
        Language::Rust if s.starts_with('r') => {
            let before = code[..i].trim_end_matches(['b', 'c']);
            if word && before.ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                return None;
            }
            let n = s[1..].bytes().take_while(|c| *c == b'#').count();
            (s.as_bytes().get(1 + n) == Some(&b'"')).then(|| (n + 2, format!("\"{}", "#".repeat(n))))
        }
        Language::C if s.starts_with("R\"") => {
            let open = s.find('(').filter(|n| *n < 20)?;
            Some((open + 1, format!("){}\"", &s[2..open])))
        }
        Language::CSharp | Language::Hash if s.starts_with("\"\"\"") => Some((3, "\"\"\"".into())),
        Language::Lua if s.starts_with("[[") => Some((2, "]]".into())),
        _ => None,
    }
}

/// `text` with its escapes blanked, byte for byte: `\"` is a quote and a space.
fn unescaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(' ');
        match chars.next() {
            Some(q @ ('"' | '\'')) => out.push(q),
            Some(c) => out.extend(std::iter::repeat_n(' ', c.len_utf8())),
            None => {}
        }
    }
    out
}

/// Finds the old names in `code`, which starts `at` in its file.
pub fn find(code: &str, at: usize, lang: Language, rules: &[Rule], controls: &Controls, out: &mut Vec<Found>) {
    let with_answers = rules.iter().any(|r| r.kind == Kind::With && r.old == C_ANSWERS);
    let braces = bindings::enabled(rules);
    let has_bindings = |s: &str| braces && (s.contains("{{") || s.contains("data-"));
    if !with_answers && !has_bindings(code) && !rules.iter().any(|r| code.contains(r.old)) {
        return;
    }
    let (strings, rest) = split(code, lang);
    for s in strings {
        let raw = &code[s.span.clone()];
        if !has_bindings(raw) && !rules.iter().any(|r| raw.contains(r.old)) {
            continue;
        }
        let text = if s.raw { raw.to_string() } else { unescaped(raw) };
        let at = at + s.span.start;
        // To look a function up by its name.
        names(&text, at, rules, out);
        if markup::looks_like(&text) {
            if has_bindings(raw) {
                let delimiter = code[..s.span.start].chars().next_back();
                let prefix = code[..s.span.start].trim_end_matches(['"', '\'', '#', 'r']).trim_end();
                let formatted = match lang {
                    Language::Rust => ["format!", "format_args!", "write!", "writeln!", "print!", "println!"]
                        .iter()
                        .any(|name| {
                            prefix
                                .rsplit_once('(')
                                .is_some_and(|(call, _)| call.trim_end().ends_with(name))
                        }),
                    Language::Hash => {
                        prefix.ends_with(['f', 'F'])
                            || code[s.span.end..]
                                .trim_start_matches(['"', '\''])
                                .starts_with(".format(")
                    }
                    Language::CSharp => prefix.ends_with('$'),
                    _ => false,
                };
                let start = out.len();
                bindings::find(&text, raw, at, delimiter, out);
                if formatted && out.len() > start {
                    out.truncate(start);
                    out.push(Found {
                        span: at..at + raw.len(),
                        what: What::Left(
                            "check the binding in this format string and keep the host language's brace escapes".into(),
                        ),
                    });
                }
            }
            markup::find(&text, at, rules, controls, out);
        } else {
            Css {
                rules,
                controls,
                at,
                in_code: true,
            }
            .find(&text, out);
        }
    }
    for r in &rest {
        names(&code[r.clone()], at + r.start, rules, out);
    }
    if with_answers {
        answers::find(code, at, lang, &rest, out);
    }
    if lang == Language::Rust {
        for body in css_macros(code, &rest) {
            // As the macro reads it: without Rust's comments, whose place is kept.
            let mut text = " ".repeat(body.len());
            for r in &rest {
                let (from, to) = (r.start.max(body.start), r.end.min(body.end));
                if from < to {
                    text.replace_range(from - body.start..to - body.start, &code[from..to]);
                }
            }
            Css {
                rules,
                controls,
                at: at + body.start,
                in_code: false,
            }
            .find(&text, out);
        }
    }
}

/// The markup in `code`'s strings, for [`markup::controls`].
pub fn markup_in(code: &str, lang: Language, mut each: impl FnMut(&str)) {
    for s in split(code, lang).0 {
        let text = &code[s.span];
        if markup::looks_like(text) {
            each(&if s.raw { text.to_string() } else { unescaped(text) });
        }
    }
}

/// The bodies of `css! { ... }`.
fn css_macros(code: &str, rest: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    for r in rest {
        for (k, _) in code[r.clone()].match_indices("css!") {
            let after = r.start + k + 4;
            let open = after + (code[after..].len() - code[after..].trim_start().len());
            let (o, c) = match code.as_bytes().get(open) {
                Some(b'{') => (b'{', b'}'),
                Some(b'(') => (b'(', b')'),
                _ => continue,
            };
            let mut depth = 0;
            let end = (rest.iter().flat_map(|r| r.clone()).filter(|i| *i >= open)).find(|i| {
                let b = code.as_bytes()[*i];
                depth += i32::from(b == o) - i32::from(b == c);
                depth == 0
            });
            out.extend(end.map(|end| open + 1..end));
        }
    }
    out
}

fn names(code: &str, at: usize, rules: &[Rule], out: &mut Vec<Found>) {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    for r in rules.iter().filter(|r| r.kind == Kind::Name) {
        for (i, _) in code.match_indices(r.old) {
            let end = i + r.old.len();
            if !code[..i].ends_with(part) && !code[end..].starts_with(part) {
                out.push(Found {
                    span: at + i..at + end,
                    what: What::Change(r.new.into()),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::{apply, rules::rules};

    fn up(code: &str, lang: Language) -> String {
        let rules = rules(crate::upgrade::rules::TESTS, None).unwrap();
        let mut out = Vec::new();
        find(code, 0, lang, &rules, &Controls::default(), &mut out);
        apply(code, &out)
    }

    #[test]
    fn strings_in_each_language() {
        use Language::*;
        for (lang, old, new) in [
            (
                Rust,
                r#"let a: &'static str = "a { -ruin-curve: 1px }"; // "-ruin-curve""#,
                r#"let a: &'static str = "a { -ruin-bend: 1px }"; // "-ruin-curve""#,
            ),
            (
                Rust,
                "f('\"', '\\'', \"-ruin-curve\")",
                "f('\"', '\\'', \"-ruin-bend\")",
            ),
            (
                Rust,
                r##"r#"<p style="-ruin-curve: 1px">"#"##,
                r##"r#"<p style="-ruin-bend: 1px">"#"##,
            ),
            (
                Rust,
                r#""<p style=\"-ruin-curve: 1px\">\n""#,
                r#""<p style=\"-ruin-bend: 1px\">\n""#,
            ),
            (Rust, "/* /* */ \"-ruin-curve\" */ x", "/* /* */ \"-ruin-curve\" */ x"),
            (
                Rust,
                "ruin::css! { input > ruin-check { width: 1px } /* ruin-check */ }",
                "ruin::css! { input::checkmark, input:where([role=\"switch\"])::-ruin-slider-thumb { width: 1px } /* ruin-check */ }",
            ),
            (
                C,
                "ruin_old(1); my_ruin_old(); // ruin_old",
                "ruin_new(1); my_ruin_old(); // ruin_old",
            ),
            (C, "GetProcAddress(m, \"ruin_old\")", "GetProcAddress(m, \"ruin_new\")"),
            (C, "R\"x(a { -ruin-curve: 1px })x\"", "R\"x(a { -ruin-bend: 1px })x\""),
            (
                CSharp,
                "@\"C:\\\"; \"\"\"a { -ruin-curve: 1px }\"\"\"",
                "@\"C:\\\"; \"\"\"a { -ruin-bend: 1px }\"\"\"",
            ),
            (
                Lua,
                "x = [[a { -ruin-curve: 1px }]] -- '-ruin-curve'",
                "x = [[a { -ruin-bend: 1px }]] -- '-ruin-curve'",
            ),
            (
                Hash,
                "x = '-ruin-curve' # '-ruin-curve'",
                "x = '-ruin-bend' # '-ruin-curve'",
            ),
            (Script, "x = `-ruin-curve: ${n}px`", "x = `-ruin-bend: ${n}px`"),
        ] {
            assert_eq!(up(old, lang), new, "{lang:?}");
            assert_eq!(up(new, lang), new, "{lang:?} again");
        }
    }

    #[test]
    fn broken_code_ends() {
        use Language::*;
        for lang in [Rust, C, CSharp, Lua, Hash, Script] {
            for code in [
                "\"", "\"\\", "'", "'\\", "r#\"é", "/*", "[[", "\"\"\"", "R\"(", "é'é", "css! {", "--[[",
            ] {
                split(code, lang);
                find(
                    &format!("{code} -ruin-curve ruin_old"),
                    0,
                    lang,
                    &rules(crate::upgrade::rules::TESTS, None).unwrap(),
                    &Controls::default(),
                    &mut Vec::new(),
                );
            }
        }
    }
}
