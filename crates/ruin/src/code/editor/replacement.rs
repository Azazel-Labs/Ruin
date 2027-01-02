//! What's put in the place of a match: `$1` for what a group matched and `\u` for its case, as in VS Code.

/// A match's text and, after it, what each group of the pattern matched.
pub(super) type Groups<'a> = [Option<&'a str>];

/// What's put in the place of matches.
pub(super) struct Replacement {
    pieces: Vec<Piece>,
    keeps_case: bool,
}

#[derive(Debug, PartialEq)]
enum Piece {
    Text(String),
    /// What a group matched, or the whole match for 0, with each of its first letters in a case of its own.
    Group(usize, Vec<Case>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    Upper,
    UpperRest,
    Lower,
    LowerRest,
}

impl Replacement {
    /// A text that's put in as it is.
    pub(super) fn plain(text: &str, keeps_case: bool) -> Replacement {
        Replacement {
            pieces: vec![Piece::Text(text.to_owned())],
            keeps_case,
        }
    }

    /// The replacement of a regular expression.
    pub(super) fn of_pattern(source: &str, keeps_case: bool) -> Replacement {
        let mut pieces = Vec::new();
        let mut text = String::new();
        let mut cases = Vec::new();
        let mut rest = source;
        while let Some(c) = rest.chars().next() {
            let after = &rest[c.len_utf8()..];
            let next = after.chars().next();
            let mut take = c.len_utf8() + next.map_or(0, char::len_utf8);
            match (c, next) {
                ('\\', Some('\\')) => text.push('\\'),
                ('\\', Some('n')) => text.push('\n'),
                ('\\', Some('t')) => text.push('\t'),
                ('\\', Some('u')) => cases.push(Case::Upper),
                ('\\', Some('U')) => cases.push(Case::UpperRest),
                ('\\', Some('l')) => cases.push(Case::Lower),
                ('\\', Some('L')) => cases.push(Case::LowerRest),
                ('$', Some('$')) => text.push('$'),
                ('$', Some('&' | '0'..='9')) => {
                    let most = if after.starts_with(['&', '0']) { 1 } else { 2 };
                    let digits = after.bytes().take(most).take_while(u8::is_ascii_digit).count();
                    take = 1 + digits.max(1);
                    if !text.is_empty() {
                        pieces.push(Piece::Text(std::mem::take(&mut text)));
                    }
                    pieces.push(Piece::Group(
                        after[..digits].parse().unwrap_or(0),
                        std::mem::take(&mut cases),
                    ));
                }
                // What a backslash or a dollar is before isn't read again.
                ('\\' | '$', _) => text.push_str(&rest[..take]),
                _ => {
                    text.push(c);
                    take = c.len_utf8();
                }
            }
            rest = &rest[take..];
        }
        if !text.is_empty() || pieces.is_empty() {
            pieces.push(Piece::Text(text));
        }
        Replacement { pieces, keeps_case }
    }

    /// What one match becomes.
    pub(super) fn of(&self, groups: &Groups<'_>) -> String {
        if let [Piece::Text(text)] = &self.pieces[..] {
            return if self.keeps_case {
                in_case_of(groups[0].unwrap_or(""), text)
            } else {
                text.clone()
            };
        }
        let mut out = String::new();
        for piece in &self.pieces {
            match piece {
                Piece::Text(text) => out.push_str(text),
                Piece::Group(group, cases) => push_in_cases(&mut out, &group_text(*group, groups), cases),
            }
        }
        out
    }
}

/// What a group matched. When there's no such group, `$12` is group 1 and then a 2, or itself.
fn group_text(group: usize, groups: &Groups<'_>) -> String {
    let text = |group: usize| groups.get(group).map(|text| text.unwrap_or(""));
    if let Some(text) = text(group) {
        return text.to_owned();
    }
    match text(group / 10) {
        Some(text) if group >= 10 => format!("{text}{}", group % 10),
        _ => format!("${group}"),
    }
}

fn push_in_cases(out: &mut String, text: &str, cases: &[Case]) {
    let mut cases = cases.iter().peekable();
    for c in text.chars() {
        match cases.next_if(|case| matches!(case, Case::Upper | Case::Lower)) {
            Some(Case::Upper) => out.extend(c.to_uppercase()),
            Some(_) => out.extend(c.to_lowercase()),
            None => match cases.peek() {
                Some(Case::UpperRest) => out.extend(c.to_uppercase()),
                Some(_) => out.extend(c.to_lowercase()),
                None => out.push(c),
            },
        }
    }
}

/// A text in the case that another has: in capitals, in small letters, or with one or the other first. Words with hyphens or
/// underscores between them each go by their own.
fn in_case_of(model: &str, text: &str) -> String {
    let (Some(first), Some(first_of_text)) = (model.chars().next(), text.chars().next()) else {
        return text.to_owned();
    };
    let joined_alike = |joint: char| {
        let joints = model.matches(joint).count();
        joints > 0 && joints == text.matches(joint).count()
    };
    let joint = match (joined_alike('-'), joined_alike('_')) {
        (true, false) => Some('-'),
        (false, true) => Some('_'),
        _ => None,
    };
    if let Some(joint) = joint {
        let words: Vec<String> = model
            .split(joint)
            .zip(text.split(joint))
            .map(|(model, text)| in_case_of(model, text))
            .collect();
        return words.join(joint.encode_utf8(&mut [0; 4]));
    }
    let rest = &text[first_of_text.len_utf8()..];
    if model.to_uppercase() == model {
        text.to_uppercase()
    } else if model.to_lowercase() == model {
        text.to_lowercase()
    } else if !first.to_lowercase().eq([first]) {
        first_of_text.to_uppercase().chain(rest.chars()).collect()
    } else if !first.to_uppercase().eq([first]) {
        first_of_text.to_lowercase().chain(rest.chars()).collect()
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replaced(source: &str, groups: &Groups<'_>) -> String {
        Replacement::of_pattern(source, false).of(groups)
    }

    #[test]
    fn groups_go_into_the_replacement() {
        let groups = [Some("ab-cd"), Some("ab"), None, Some("cd")];
        assert_eq!(replaced("$3-$1", &groups), "cd-ab");
        assert_eq!(replaced("[$&$0]", &groups), "[ab-cdab-cd]");
        assert_eq!(replaced("<$2>", &groups), "<>");
        // There's no group 12, and no group 9.
        assert_eq!(replaced("$12 $9 $98", &groups), "ab2 $9 $98");
        assert_eq!(replaced("$01", &groups), "ab-cd1");
        assert_eq!(replaced("$$1 $x $", &groups), "$1 $x $");
    }

    #[test]
    fn a_backslash_says_what_it_does_everywhere() {
        let groups = [Some("one two"), Some("one"), Some("TWO")];
        assert_eq!(replaced(r"\t\n\\n\x\", &groups), "\t\n\\n\\x\\");
        assert_eq!(replaced(r"\u$1 \U$1 \l$2 \L$2", &groups), "One ONE tWO two");
        assert_eq!(replaced(r"\u\u\l\U$1", &groups), "ONe");
        // The case waits for a group.
        assert_eq!(replaced(r"\uyes $1", &groups), "yes One");
    }

    #[test]
    fn a_replacement_can_keep_the_case() {
        let kept = |model, text| Replacement::plain(text, true).of(&[Some(model)]);
        assert_eq!(kept("ABC", "def"), "DEF");
        assert_eq!(kept("abc", "DEF"), "def");
        assert_eq!(kept("Abc", "dEF"), "DEF");
        assert_eq!(kept("aBc", "DEF"), "dEF");
        assert_eq!(kept("Foo-bar", "newfoo-Newbar"), "Newfoo-newbar");
        assert_eq!(kept("FOO_bar", "newfoo_Newbar"), "NEWFOO_newbar");
        assert_eq!(kept("Foo-Bar", "three-words-here"), "Three-words-here");
        assert_eq!(kept("1aB", "xY"), "xY");
        assert_eq!(kept("", "xY"), "xY");
    }
}
