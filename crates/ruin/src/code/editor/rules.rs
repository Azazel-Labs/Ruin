//! What a language's `language-configuration.json` says about typing in it: its brackets, comments and indentation.

use ferroni::api::Regex;

use super::brackets::Brackets;
use super::own_words::Words;
use crate::code::grammar::Kind;
use crate::code::json::Json;

/// What's put in by itself after something is typed.
#[derive(Clone, Debug)]
pub(super) struct Closing {
    pub(super) open: String,
    pub(super) close: String,
    not_in: Vec<Kind>,
}

impl Closing {
    pub(super) fn is_in(&self, kind: Kind) -> bool {
        !self.not_in.contains(&kind)
    }

    /// A letter that's in neither end.
    pub(super) fn neutral(&self) -> Option<char> {
        let mut all = ('0'..='9').chain('a'..='z').chain('A'..='Z');
        all.find(|&c| !self.open.contains(c) && !self.close.contains(c))
    }
}

/// What the line after one that's ended does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Act {
    #[default]
    None,
    Indent,
    /// Indents, and puts what was after the cursor on a line of its own that isn't.
    IndentOutdent,
    Outdent,
}

/// A rule for the key Enter.
#[derive(Debug)]
struct OnEnter {
    before: Option<Pattern>,
    after: Option<Pattern>,
    line_before: Option<Pattern>,
    then: Entered,
}

/// What Enter does, besides ending the line.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Entered {
    pub(super) act: Act,
    pub(super) append: Option<String>,
    /// How many characters go from the end of the indentation.
    pub(super) remove: usize,
}

/// Which lines the ones after them, or they themselves, are indented by.
#[derive(Debug)]
pub(super) struct Indentation {
    increase: Option<Pattern>,
    decrease: Option<Pattern>,
    next: Option<Pattern>,
    ignored: Option<Pattern>,
}

impl Indentation {
    pub(super) fn increases(&self, line: &str) -> bool {
        matches(&self.increase, line)
    }

    pub(super) fn decreases(&self, line: &str) -> bool {
        matches(&self.decrease, line)
    }

    /// Whether the line after it alone is indented: an `if` without braces.
    pub(super) fn indents_next(&self, line: &str) -> bool {
        matches(&self.next, line)
    }

    pub(super) fn ignores(&self, line: &str) -> bool {
        matches(&self.ignored, line)
    }
}

/// How a language writes comments.
#[derive(Clone, Debug, Default)]
pub(super) struct Comments {
    pub(super) line: Option<String>,
    /// Whether the mark of a line's comment goes at the line's start, before the indentation.
    pub(super) at_start: bool,
    pub(super) block: Option<(String, String)>,
}

/// A mark that a language has for where lines to fold begin, such as `#region`, or end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Start,
    End,
}

#[derive(Debug)]
struct Marks {
    either: Pattern,
    start: Pattern,
    end: Pattern,
}

/// What folds in a language besides what's indented.
#[derive(Debug, Default)]
pub(super) struct Folding {
    /// Blank lines after a block aren't in it, as where the indentation alone says where one ends.
    pub(super) off_side: bool,
    marks: Option<Marks>,
}

impl Folding {
    fn read(json: &Json, pattern: &mut impl FnMut(Option<&Json>) -> Option<Pattern>) -> Folding {
        let marks = json.get("markers").and_then(|marks| {
            let (start, end) = (marks.get("start")?, marks.get("end")?);
            let either = format!("(?:{})|(?:{})", Pattern::text_of(start)?, Pattern::text_of(end)?);
            Some(Marks {
                either: pattern(Some(&Json::Text(either)))?,
                start: pattern(Some(start))?,
                end: pattern(Some(end))?,
            })
        });
        Folding {
            off_side: json.get("offSide") == Some(&Json::Bool(true)),
            marks,
        }
    }

    /// The mark on a line: of two, the first.
    pub(super) fn mark(&self, line: &str) -> Option<Mark> {
        let marks = self.marks.as_ref().filter(|marks| marks.either.is_in(line))?;
        Some(match (marks.start.place_in(line), marks.end.place_in(line)) {
            (Some(start), Some(end)) if end < start => Mark::End,
            (Some(_), _) => Mark::Start,
            _ => Mark::End,
        })
    }

    /// Whether a line has a mark that begins some.
    pub(super) fn is_start(&self, line: &str) -> bool {
        self.marks.as_ref().is_some_and(|marks| marks.start.is_in(line))
    }
}

/// What a language's files say about typing in it.
#[derive(Debug, Default)]
pub(in crate::code) struct Rules {
    pub(super) comments: Comments,
    /// Those that Enter and a closing bracket indent by.
    pub(super) brackets: Vec<(String, String)>,
    /// Those that are matched, and colored by how deep they are.
    pub(super) matched: Brackets,
    pub(super) closing: Vec<Closing>,
    pub(super) surrounding: Vec<(String, String)>,
    close_before: Option<String>,
    on_enter: Vec<OnEnter>,
    pub(super) indentation: Option<Indentation>,
    pub(super) folding: Folding,
    pub(super) words: Words,
    /// Whether the files say anything that Enter goes by.
    pub(super) has_enter: bool,
}

/// What may come after a cursor for a bracket or a quote to be closed at it.
const BEFORE_QUOTES: &str = ";:.,=}])> \n\t";
const BEFORE_BRACKETS: &str = "'\"`;:.,=}])> \n\t";

impl Rules {
    /// Reads a language's `language-configuration.json`, with what it couldn't.
    pub(in crate::code) fn read(text: &str) -> Result<(Rules, Vec<String>), String> {
        let json = Json::read(text)?;
        let mut problems = Vec::new();
        let brackets = pairs(json.get("brackets"));
        let listed = |name: &str| json.get(name);
        let closing: Vec<Closing> = match listed("autoClosingPairs") {
            Some(all) => all.list().iter().filter_map(closing).collect(),
            None => brackets
                .iter()
                .map(|(open, close)| plain_closing(open, close))
                .collect(),
        };
        let surrounding = match listed("surroundingPairs") {
            Some(all) => pairs(Some(all)),
            None => closing.iter().map(|c| (c.open.clone(), c.close.clone())).collect(),
        };
        let colored = match listed("colorizedBracketPairs") {
            Some(all) => pairs(Some(all)),
            None => Vec::new(),
        };
        let on_enter = listed("onEnterRules").map(Json::list).unwrap_or_default();
        let mut pattern = |json: Option<&Json>| match Pattern::read(json?) {
            Ok(pattern) => Some(pattern),
            Err(problem) => {
                problems.push(problem);
                None
            }
        };
        let on_enter: Vec<OnEnter> = on_enter
            .iter()
            .filter_map(|rule| on_enter_rule(rule, &mut pattern))
            .collect();
        let indentation = listed("indentationRules").map(|rules| Indentation {
            increase: pattern(rules.get("increaseIndentPattern")),
            decrease: pattern(rules.get("decreaseIndentPattern")),
            next: pattern(rules.get("indentNextLinePattern")),
            ignored: pattern(rules.get("unIndentedLinePattern")),
        });
        let folding = listed("folding").map(|folding| Folding::read(folding, &mut pattern));
        let words = listed("wordPattern").map(Words::read).transpose();
        let words = words.unwrap_or_else(|problem| {
            problems.push(problem);
            None
        });
        let rules = Rules {
            folding: folding.unwrap_or_default(),
            words: words.unwrap_or_default(),
            comments: comments(json.get("comments")),
            matched: Brackets::new(&[brackets.as_slice(), colored.as_slice()].concat()),
            has_enter: listed("brackets").is_some() || indentation.is_some() || listed("onEnterRules").is_some(),
            brackets,
            closing,
            surrounding,
            close_before: json.text_of("autoCloseBefore").map(str::to_owned),
            on_enter,
            indentation,
        };
        Ok((rules, problems))
    }

    /// Whether a bracket or a quote is closed at a cursor with this character after it, which is `\n` at a line's end.
    pub(super) fn closes_before(&self, next: char, quote: bool) -> bool {
        let otherwise = if quote { BEFORE_QUOTES } else { BEFORE_BRACKETS };
        self.close_before.as_deref().unwrap_or(otherwise).contains(next) || next == '\n'
    }

    /// What Enter does between these texts of a line, with this line above it. None when the language says nothing of it.
    pub(super) fn enter(&self, line_before: &str, before: &str, after: &str) -> Option<Entered> {
        if !self.has_enter {
            return None;
        }
        let fits = |rule: &&OnEnter| {
            let fits = |pattern: &Option<Pattern>, text| pattern.as_ref().is_none_or(|p| p.is_in(text));
            fits(&rule.before, before) && fits(&rule.after, after) && fits(&rule.line_before, line_before)
        };
        if let Some(rule) = self.on_enter.iter().find(fits) {
            return Some(rule.then.clone());
        }
        let usual = [("(", ")"), ("{", "}"), ("[", "]")];
        let mut opens = false;
        let mut closes = false;
        let mut look = |open: &str, close: &str| {
            let here = ends_with_word(before.trim_end(), open);
            opens |= here;
            closes |= here && starts_with_word(after.trim_start(), close);
        };
        if self.brackets.is_empty() {
            usual.iter().for_each(|(open, close)| look(open, close));
        } else {
            self.brackets.iter().for_each(|(open, close)| look(open, close));
        }
        let act = match (opens, closes) {
            (true, true) => Act::IndentOutdent,
            (true, false) => Act::Indent,
            _ => return None,
        };
        Some(Entered {
            act,
            ..Entered::default()
        })
    }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether `text` ends with `end`, which isn't the end of a longer word if it's a word itself.
fn ends_with_word(text: &str, end: &str) -> bool {
    text.strip_suffix(end)
        .is_some_and(|rest| !(end.starts_with(is_word) && rest.ends_with(is_word)))
}

fn starts_with_word(text: &str, start: &str) -> bool {
    text.strip_prefix(start)
        .is_some_and(|rest| !(start.ends_with(is_word) && rest.starts_with(is_word)))
}

fn on_enter_rule(rule: &Json, pattern: &mut impl FnMut(Option<&Json>) -> Option<Pattern>) -> Option<OnEnter> {
    let action = rule.get("action")?;
    let act = match action.text_of("indent").or_else(|| action.text_of("indentAction")) {
        Some("indent") => Act::Indent,
        Some("indentOutdent") => Act::IndentOutdent,
        Some("outdent") => Act::Outdent,
        _ => Act::None,
    };
    let then = Entered {
        act,
        append: action.text_of("appendText").map(str::to_owned),
        remove: match action.get("removeText") {
            Some(Json::Number(n)) => *n as usize,
            _ => 0,
        },
    };
    // Without what it can't read a rule would be for more than it says.
    let before = pattern(rule.get("beforeText"))?;
    let mut also = |name: &str| match rule.get(name) {
        Some(json) => pattern(Some(json)).map(Some),
        None => Some(None),
    };
    Some(OnEnter {
        before: Some(before),
        after: also("afterText")?,
        line_before: also("previousLineText")?,
        then,
    })
}

/// A pair of texts: `["(", ")"]`, or `{"open": "(", "close": ")"}`. Neither may be empty.
fn pair(json: &Json) -> Option<(String, String)> {
    let (open, close) = match json {
        Json::List(both) => (both.first()?.text()?, both.get(1)?.text()?),
        _ => (json.text_of("open")?, json.text_of("close")?),
    };
    (!open.is_empty() && !close.is_empty()).then(|| (open.to_owned(), close.to_owned()))
}

fn pairs(json: Option<&Json>) -> Vec<(String, String)> {
    json.map(Json::list)
        .unwrap_or_default()
        .iter()
        .filter_map(pair)
        .collect()
}

fn plain_closing(open: &str, close: &str) -> Closing {
    Closing {
        open: open.to_owned(),
        close: close.to_owned(),
        not_in: Vec::new(),
    }
}

fn closing(json: &Json) -> Option<Closing> {
    let (open, close) = pair(json)?;
    let not_in = json.get("notIn").map(Json::list).unwrap_or_default();
    Some(Closing {
        open,
        close,
        not_in: not_in.iter().filter_map(Json::text).filter_map(Kind::named).collect(),
    })
}

fn comments(json: Option<&Json>) -> Comments {
    let Some(json) = json else {
        return Comments::default();
    };
    let line = json.get("lineComment");
    Comments {
        line: line
            .and_then(|l| l.text().or_else(|| l.text_of("comment")))
            .map(str::to_owned),
        at_start: line.and_then(|l| l.get("noIndent")) == Some(&Json::Bool(true)),
        block: json.get("blockComment").and_then(pair),
    }
}

fn matches(pattern: &Option<Pattern>, text: &str) -> bool {
    pattern.as_ref().is_some_and(|p| p.is_in(text))
}

/// A regular expression as JavaScript has them, which these files are written for.
pub(super) struct Pattern(Regex);

impl std::fmt::Debug for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "/{}/", self.0)
    }
}

impl Pattern {
    /// Reads one, which is a text or `{"pattern": ..., "flags": ...}`.
    fn read(json: &Json) -> Result<Pattern, String> {
        let text = Pattern::text_of(json).ok_or("a pattern isn't a text")?;
        let any_case = json.text_of("flags").is_some_and(|flags| flags.contains('i'));
        match Regex::new(&as_oniguruma(text, any_case)) {
            Ok(pattern) => Ok(Pattern(pattern)),
            Err(problem) => Err(format!("`{text}`: {problem}")),
        }
    }

    fn text_of(json: &Json) -> Option<&str> {
        json.text().or_else(|| json.text_of("pattern"))
    }

    pub(super) fn is_in(&self, text: &str) -> bool {
        self.0.is_match(text)
    }

    /// Where in a text it first is.
    fn place_in(&self, text: &str) -> Option<usize> {
        self.0.find(text).map(|found| found.start())
    }
}

/// A JavaScript pattern for Oniguruma: its words and digits are ASCII's, and a `[` in a set stands for itself.
fn as_oniguruma(text: &str, any_case: bool) -> String {
    let mut out = String::from(if any_case { "(?iWD)" } else { "(?WD)" });
    let mut chars = text.chars().peekable();
    let mut in_set = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                // `\u00e9`, and `\u{e9}`.
                Some('u') if chars.peek() == Some(&'{') => out.push_str(r"\x"),
                Some('u') => {
                    let code: String = chars.by_ref().take(4).collect();
                    out.push_str(&format!(r"\x{{{code}}}"));
                }
                Some('/') => out.push('/'),
                Some(next) => {
                    out.extend(['\\', next]);
                    // In a set, `-` after `\w` isn't between two ends.
                    if in_set && "wWdDsS".contains(next) && chars.next_if_eq(&'-').is_some() {
                        out.push_str(r"\-");
                    }
                }
                None => out.push_str(r"\\"),
            },
            '[' if in_set => out.push_str(r"\["),
            '&' if in_set => out.push_str(r"\&"),
            '[' | ']' => {
                in_set = c == '[';
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Act, Kind, Rules};

    fn rules(text: &str) -> Rules {
        let (rules, problems) = Rules::read(text).unwrap();
        assert_eq!(problems, [""; 0]);
        rules
    }

    #[test]
    fn reads_what_a_language_says() {
        let r = rules(
            r#"{"comments": {"lineComment": {"comment": "//", "noIndent": true}, "blockComment": ["/*", "*/"]},
            "brackets": [["{", "}"], ["begin", "end"]],
            "autoClosingPairs": [["{", "}"], {"open": "'", "close": "'", "notIn": ["string", "comment"]}],
            "indentationRules": {"increaseIndentPattern": {"pattern": "^BEGIN\\b", "flags": "i"}}}"#,
        );
        assert_eq!((r.comments.line.as_deref(), r.comments.at_start), (Some("//"), true));
        assert!(r.closing[1].is_in(Kind::Code) && !r.closing[1].is_in(Kind::Text));
        assert_eq!(r.surrounding, [("{".into(), "}".into()), ("'".into(), "'".into())]);
        let indentation = r.indentation.as_ref().unwrap();
        assert!(indentation.increases("begin x") && !indentation.increases("beginning"));
        assert!(!indentation.decreases("end"));
        assert!(r.closes_before(')', true) && !r.closes_before('"', true) && r.closes_before('"', false));
    }

    #[test]
    fn enter_goes_by_rules_and_then_by_brackets() {
        let r = rules(
            r#"{"brackets": [["{", "}"], ["do", "end"]], "onEnterRules": [
            {"beforeText": "^\\s*//", "afterText": "[^/]", "action": {"indent": "none", "appendText": "// "}},
            {"beforeText": "x$", "previousLineText": "^y", "action": {"indent": "outdent", "removeText": 1}}]}"#,
        );
        let act = |above: &str, before: &str, after: &str| r.enter(above, before, after).unwrap_or_default().act;
        assert_eq!(r.enter("", "  // a", " b").unwrap().append.as_deref(), Some("// "));
        assert_eq!(r.enter("", "  // a", ""), None);
        assert_eq!((act("y", "x", ""), act("z", "x", "")), (Act::Outdent, Act::None));
        assert_eq!(
            (act("", "a {  ", ""), act("", "{", " }")),
            (Act::Indent, Act::IndentOutdent)
        );
        assert_eq!(
            (act("", "x do", "end"), act("", "undo", "end")),
            (Act::IndentOutdent, Act::None)
        );
        assert_eq!(act("", "do", "ending"), Act::Indent);
        assert_eq!(rules("{}").enter("", "{", "}"), None);
    }

    #[test]
    fn patterns_mean_what_javascripts_do() {
        let on = |pattern: &str, text: &str| {
            let json = crate::code::json::Json::Text(pattern.into());
            super::Pattern::read(&json).unwrap().is_in(text)
        };
        assert!(on(r"^[^[&&]$", "x") && !on(r"^[^[&&]$", "[") && !on(r"^[^[&&]$", "&"));
        assert!(on(r"^\u00e9\/$", "é/") && on(r"\bé", "aé") && !on(r"\w", "é"));
        assert!(on(r"^\s*{$", " {") && on(r"^[\w-.\d]+$", "a-.1"));
    }
}
