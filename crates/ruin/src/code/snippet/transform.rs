//! What a stop or a variable does to its text: a JavaScript pattern, and what's put in the place of its matches.

use std::sync::LazyLock;

use regress::{BudgetedMatch, Regex};

/// How often a pattern can go back and try again for one match. One that needs more changes nothing.
const TRIES: u64 = 200_000;

#[derive(Clone, Debug)]
pub(in crate::code) struct Transform {
    /// As it's written, with its flags.
    source: (String, String),
    regex: Regex,
    parts: Vec<Part>,
}

impl PartialEq for Transform {
    fn eq(&self, other: &Transform) -> bool {
        self.source == other.source && self.parts == other.parts
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Part {
    Text(String),
    /// What a group matched, or the whole match for 0.
    Group(usize, Format),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Format {
    AsItIs,
    Upper,
    Lower,
    Capital,
    Pascal,
    Camel,
    Kebab,
    Snake,
    /// What's there when the group matched something, and when it didn't.
    If(Option<String>, Option<String>),
}

impl Transform {
    /// None when JavaScript can't read the pattern or its flags.
    pub(super) fn new(pattern: &str, flags: &str, parts: Vec<Part>) -> Option<Transform> {
        let once = |(i, flag): (usize, char)| "dgimsuvy".contains(flag) && !flags[..i].contains(flag);
        if !flags.char_indices().all(once) {
            return None;
        }
        let of_pattern: String = flags.chars().filter(|flag| "imsuv".contains(*flag)).collect();
        Some(Transform {
            source: (pattern.to_owned(), flags.to_owned()),
            regex: Regex::with_flags(pattern, of_pattern.as_str()).ok()?,
            parts,
        })
    }

    pub(in crate::code) fn of(&self, text: &str) -> String {
        let (everywhere, sticky) = (self.source.1.contains('g'), self.source.1.contains('y'));
        let mut out = String::new();
        let (mut at, mut copied) = (0, 0);
        let mut matches = false;
        while at <= text.len() {
            let BudgetedMatch::Match(found) = self.regex.find_from_budgeted(text, at, TRIES) else {
                break;
            };
            let range = found.range();
            if sticky && range.start != at {
                break;
            }
            matches = true;
            out.push_str(&text[copied..range.start]);
            let groups: Vec<&str> = found
                .groups()
                .map(|group| group.map_or("", |range| &text[range]))
                .collect();
            self.put_in(&mut out, &groups);
            copied = range.end;
            at = range.end;
            if range.is_empty() {
                at += text[at..].chars().next().map_or(1, char::len_utf8);
            }
            if !everywhere {
                break;
            }
        }
        let has_else = |part: &Part| matches!(part, Part::Group(_, Format::If(_, Some(_))));
        if !matches && self.parts.iter().any(has_else) {
            self.put_in(&mut out, &[]);
            return out;
        }
        out.push_str(&text[copied..]);
        out
    }

    #[cfg(test)]
    pub(super) fn parts(&self) -> &[Part] {
        &self.parts
    }

    fn put_in(&self, out: &mut String, groups: &[&str]) {
        for part in &self.parts {
            match part {
                Part::Text(text) => out.push_str(text),
                Part::Group(group, format) => out.push_str(&format.of(groups.get(*group).copied().unwrap_or(""))),
            }
        }
    }
}

impl Format {
    /// By VS Code's name for it. One it doesn't have changes nothing.
    pub(super) fn named(name: &str) -> Format {
        match name {
            "upcase" => Format::Upper,
            "downcase" => Format::Lower,
            "capitalize" => Format::Capital,
            "pascalcase" => Format::Pascal,
            "camelcase" => Format::Camel,
            "kebabcase" => Format::Kebab,
            "snakecase" => Format::Snake,
            _ => Format::AsItIs,
        }
    }

    fn of(&self, text: &str) -> String {
        match self {
            Format::If(Some(then), _) if !text.is_empty() => then.clone(),
            Format::If(_, Some(otherwise)) if text.is_empty() => otherwise.clone(),
            Format::AsItIs | Format::If(..) => text.to_owned(),
            Format::Upper => text.to_uppercase(),
            Format::Lower => text.to_lowercase(),
            Format::Capital => with_first(text, str::to_uppercase),
            Format::Pascal => in_words(text, str::to_uppercase),
            Format::Camel => in_words(text, str::to_lowercase),
            Format::Kebab => kebab(text),
            Format::Snake => snake(text),
        }
    }
}

fn with_first(word: &str, change: fn(&str) -> String) -> String {
    let (first, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
    change(first) + rest
}

fn pattern(source: &str) -> Regex {
    Regex::with_flags(source, "u").expect("it's one of Ruin's own")
}

static WORDS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\p{L}0-9]+"));
static PARTS_OF_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"\p{Lu}{2,}(?=\p{Lu}\p{Ll}+[0-9]*|[\s_-]|$)|\p{Lu}?\p{Ll}+[0-9]*|",
        r"\p{Lu}(?=\p{Lu}\p{Ll})|\p{Lu}(?=[\s_-]|$)|[0-9]+",
    ))
});
static LOWER_THEN_UPPER: LazyLock<Regex> = LazyLock::new(|| pattern(r"(\p{Ll})(\p{Lu})"));
static GAPS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\s\-]+"));

/// The words of a text with nothing between them, each with a capital, but for the first one as `first` has it.
fn in_words(text: &str, first: fn(&str) -> String) -> String {
    let words = WORDS.find_iter(text).enumerate().map(|(i, word)| {
        let change = if i == 0 { first } else { str::to_uppercase };
        with_first(&text[word.range()], change)
    });
    let words: String = words.collect();
    if words.is_empty() { text.to_owned() } else { words }
}

fn kebab(text: &str) -> String {
    if WORDS.find(text).is_none() {
        return text.to_owned();
    }
    let text = text.trim().trim_matches('_');
    let mut words: Vec<String> = PARTS_OF_WORDS
        .find_iter(text)
        .map(|word| text[word.range()].to_lowercase())
        .collect();
    if words.is_empty() {
        // Its letters have no case.
        let gap = |c: char| c.is_whitespace() || c == '_' || c == '-';
        words = text
            .split(gap)
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect();
    }
    words.join("-")
}

fn snake(text: &str) -> String {
    let apart = LOWER_THEN_UPPER.replace_all(text, "$1_$2");
    GAPS.replace_all(&apart, "_").to_lowercase()
}
