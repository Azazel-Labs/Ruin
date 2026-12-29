//! `pattern`: a small regular expression engine, for whether a field's whole value matches one. It has what patterns
//! are written with (classes, groups, alternatives, repeats, `\d`, `\w`, `\s`, `\p{L}`), and reads each character of
//! the value once however the pattern is written, so none can stall a page. What that rules out (`\1`, `(?=…)`,
//! `(?<=…)`) isn't supported, and a pattern with one is a diagnostic and checks nothing, as an invalid one does.

/// Why a pattern can't be checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PatternError {
    /// It isn't a regular expression.
    Invalid,
    /// It's one, with something that isn't supported, which this names.
    Unsupported(&'static str),
}

/// The most instructions a pattern is made of: past it, repeats like `(a{99}){99}` would take the memory.
const MOST: usize = 20_000;

/// Whether a character is in `\d`, `\w` or `\s`.
type ClassTest = fn(char) -> bool;

/// A set of characters: ranges, and Unicode's classes by what tells them.
#[derive(Clone, Debug, Default)]
struct Set {
    ranges: Vec<(char, char)>,
    classes: Vec<(ClassTest, bool)>,
    negated: bool,
}

impl Set {
    fn one(c: char) -> Set {
        Set {
            ranges: vec![(c, c)],
            ..Set::default()
        }
    }

    fn of(class: fn(char) -> bool, negated: bool) -> Set {
        Set {
            classes: vec![(class, !negated)],
            ..Set::default()
        }
    }

    fn has(&self, c: char) -> bool {
        let within = self.ranges.iter().any(|&(a, b)| (a..=b).contains(&c))
            || self.classes.iter().any(|&(class, on)| class(c) == on);
        within != self.negated
    }
}

/// A part of a pattern.
#[derive(Clone, Debug)]
enum Part {
    Set(Set),
    All(Vec<Part>),
    Any(Vec<Part>),
    /// The part, from this many times to that many.
    Repeat(Box<Part>, u32, Option<u32>),
    At(Place),
}

/// Where in the value something is asked to be.
#[derive(Clone, Copy, Debug)]
enum Place {
    Start,
    End,
    /// At a word's edge, or not at one.
    Edge(bool),
}

/// A step of a pattern as it's matched.
#[derive(Clone, Debug)]
enum Step {
    Take(Set),
    /// Goes on at both.
    Either(usize, usize),
    Go(usize),
    At(Place),
    Done,
}

/// A pattern, ready to match.
#[derive(Clone, Debug)]
pub(crate) struct Pattern {
    steps: Vec<Step>,
}

impl Pattern {
    pub(crate) fn new(source: &str) -> Result<Pattern, PatternError> {
        let mut parser = Parser {
            rest: source.chars().collect(),
            at: 0,
            deep: 0,
        };
        let whole = parser.any()?;
        if parser.at < parser.rest.len() {
            return Err(PatternError::Invalid);
        }
        let mut steps = Vec::new();
        compile(&whole, &mut steps)?;
        steps.push(Step::Done);
        Ok(Pattern { steps })
    }

    /// Whether it matches all of `value`.
    pub(crate) fn matches(&self, value: &str) -> bool {
        let chars: Vec<char> = value.chars().collect();
        // The steps it's at, each once: as many as there are, whatever the value.
        let (mut now, mut next) = (Vec::new(), Vec::new());
        let mut seen = vec![usize::MAX; self.steps.len()];
        self.reach(0, 0, &chars, &mut now, &mut seen);
        for (i, &c) in chars.iter().enumerate() {
            next.clear();
            for &at in &now {
                if let Step::Take(set) = &self.steps[at]
                    && set.has(c)
                {
                    self.reach(at + 1, i + 1, &chars, &mut next, &mut seen);
                }
            }
            std::mem::swap(&mut now, &mut next);
            if now.is_empty() {
                return false;
            }
        }
        now.iter().any(|&at| matches!(self.steps[at], Step::Done))
    }

    /// Adds the steps reached from `from` before character `i` without taking one.
    fn reach(&self, from: usize, i: usize, chars: &[char], to: &mut Vec<usize>, seen: &mut [usize]) {
        let mut pending = vec![from];
        while let Some(at) = pending.pop() {
            if std::mem::replace(&mut seen[at], i) == i {
                continue;
            }
            match &self.steps[at] {
                Step::Take(_) | Step::Done => to.push(at),
                &Step::Either(a, b) => pending.extend([b, a]),
                &Step::Go(a) => pending.push(a),
                Step::At(place) => {
                    let word = |k: Option<usize>| k.and_then(|k| chars.get(k)).is_some_and(|&c| is_word(c));
                    let holds = match place {
                        Place::Start => i == 0,
                        Place::End => i == chars.len(),
                        Place::Edge(on) => (word(i.checked_sub(1)) != word(Some(i))) == *on,
                    };
                    if holds {
                        pending.push(at + 1);
                    }
                }
            }
        }
    }
}

fn compile(part: &Part, steps: &mut Vec<Step>) -> Result<(), PatternError> {
    if steps.len() > MOST {
        return Err(PatternError::Unsupported("so many repeats"));
    }
    match part {
        Part::Set(set) => steps.push(Step::Take(set.clone())),
        Part::At(place) => steps.push(Step::At(*place)),
        Part::All(parts) => {
            for p in parts {
                compile(p, steps)?;
            }
        }
        Part::Any(parts) => {
            let mut ends = Vec::new();
            for (k, p) in parts.iter().enumerate() {
                if k + 1 == parts.len() {
                    compile(p, steps)?;
                    break;
                }
                let fork = steps.len();
                steps.push(Step::Go(0));
                compile(p, steps)?;
                ends.push(steps.len());
                steps.push(Step::Go(0));
                steps[fork] = Step::Either(fork + 1, steps.len());
            }
            let end = steps.len();
            for e in ends {
                steps[e] = Step::Go(end);
            }
        }
        Part::Repeat(part, least, most) => {
            for _ in 0..*least {
                compile(part, steps)?;
            }
            match most {
                None => {
                    let fork = steps.len();
                    steps.push(Step::Go(0));
                    compile(part, steps)?;
                    steps.push(Step::Go(fork));
                    steps[fork] = Step::Either(fork + 1, steps.len());
                }
                Some(most) => {
                    let mut forks = Vec::new();
                    for _ in *least..*most {
                        forks.push(steps.len());
                        steps.push(Step::Go(0));
                        compile(part, steps)?;
                    }
                    let end = steps.len();
                    for f in forks {
                        steps[f] = Step::Either(f + 1, end);
                    }
                }
            }
        }
    }
    Ok(())
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

struct Parser {
    rest: Vec<char>,
    at: usize,
    deep: u32,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.rest.get(self.at).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        let is = self.peek() == Some(c);
        self.at += usize::from(is);
        is
    }

    fn next(&mut self) -> Result<char, PatternError> {
        let c = self.peek().ok_or(PatternError::Invalid)?;
        self.at += 1;
        Ok(c)
    }

    /// Alternatives, up to the end or the group's `)`.
    fn any(&mut self) -> Result<Part, PatternError> {
        self.deep += 1;
        if self.deep > 50 {
            return Err(PatternError::Unsupported("groups so deep"));
        }
        let mut parts = vec![self.all()?];
        while self.eat('|') {
            parts.push(self.all()?);
        }
        self.deep -= 1;
        Ok(match parts.len() {
            1 => parts.remove(0),
            _ => Part::Any(parts),
        })
    }

    fn all(&mut self) -> Result<Part, PatternError> {
        let mut parts = Vec::new();
        while let Some(c) = self.peek().filter(|&c| c != '|' && c != ')') {
            let part = self.atom()?;
            let (least, most) = match self.peek() {
                Some('*') => (0, None),
                Some('+') => (1, None),
                Some('?') => (0, Some(1)),
                Some('{') => (0, Some(0)),
                _ => {
                    parts.push(part);
                    continue;
                }
            };
            if c == '^' || c == '$' {
                return Err(PatternError::Invalid);
            }
            let (least, most) = match self.next()? {
                '{' => self.count()?,
                _ => (least, most),
            };
            // As few as match is as many, when all of the value has to.
            self.eat('?');
            parts.push(Part::Repeat(Box::new(part), least, most));
        }
        Ok(Part::All(parts))
    }

    /// What a `{` starts: `{3}`, `{3,}` or `{3,5}`.
    fn count(&mut self) -> Result<(u32, Option<u32>), PatternError> {
        let least = self.number()?.ok_or(PatternError::Invalid)?;
        let most = if self.eat(',') { self.number()? } else { Some(least) };
        if !self.eat('}') || most.is_some_and(|m| m < least) {
            return Err(PatternError::Invalid);
        }
        Ok((least, most))
    }

    fn number(&mut self) -> Result<Option<u32>, PatternError> {
        let from = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.at += 1;
        }
        let digits: String = self.rest[from..self.at].iter().collect();
        if digits.is_empty() {
            return Ok(None);
        }
        digits
            .parse()
            .map(Some)
            .map_err(|_| PatternError::Unsupported("so many repeats"))
    }

    fn atom(&mut self) -> Result<Part, PatternError> {
        Ok(match self.next()? {
            '.' => Part::Set(Set::of(is_line_end, true)),
            '^' => Part::At(Place::Start),
            '$' => Part::At(Place::End),
            '(' => {
                if self.eat('?') {
                    match self.next()? {
                        ':' => {}
                        '=' | '!' => return Err(PatternError::Unsupported("looking ahead (`(?=`, `(?!`)")),
                        '<' => match self.peek() {
                            Some('=' | '!') => {
                                return Err(PatternError::Unsupported("looking behind (`(?<=`, `(?<!`)"));
                            }
                            _ => while self.next()? != '>' {},
                        },
                        _ => return Err(PatternError::Invalid),
                    }
                }
                let inside = self.any()?;
                if !self.eat(')') {
                    return Err(PatternError::Invalid);
                }
                inside
            }
            '[' => Part::Set(self.class()?),
            '\\' => match self.peek() {
                Some('b') => {
                    self.at += 1;
                    Part::At(Place::Edge(true))
                }
                Some('B') => {
                    self.at += 1;
                    Part::At(Place::Edge(false))
                }
                Some('1'..='9' | 'k') => return Err(PatternError::Unsupported("a group again (`\\1`)")),
                _ => Part::Set(self.escape()?),
            },
            '*' | '+' | '?' | '{' | '}' | ')' | ']' => return Err(PatternError::Invalid),
            c => Part::Set(Set::one(c)),
        })
    }

    /// What's after a `\`: a class, or a character.
    fn escape(&mut self) -> Result<Set, PatternError> {
        Ok(match self.next()? {
            'd' => Set::of(is_digit, false),
            'D' => Set::of(is_digit, true),
            'w' => Set::of(is_word, false),
            'W' => Set::of(is_word, true),
            's' => Set::of(is_space, false),
            'S' => Set::of(is_space, true),
            c @ ('p' | 'P') => {
                if !self.eat('{') {
                    return Err(PatternError::Invalid);
                }
                let mut name = String::new();
                loop {
                    match self.next()? {
                        '}' => break,
                        c => name.push(c),
                    }
                }
                let class: fn(char) -> bool = match name.as_str() {
                    "L" | "Letter" | "Alphabetic" | "Alpha" => char::is_alphabetic,
                    "Lu" | "Uppercase_Letter" | "Uppercase" => char::is_uppercase,
                    "Ll" | "Lowercase_Letter" | "Lowercase" => char::is_lowercase,
                    "N" | "Number" => char::is_numeric,
                    "White_Space" => char::is_whitespace,
                    "ASCII" => |c| c.is_ascii(),
                    _ => return Err(PatternError::Unsupported("that `\\p{…}`")),
                };
                Set::of(class, c == 'P')
            }
            't' => Set::one('\t'),
            'n' => Set::one('\n'),
            'r' => Set::one('\r'),
            'v' => Set::one('\u{b}'),
            'f' => Set::one('\u{c}'),
            '0' => Set::one('\0'),
            'x' => Set::one(self.code(2)?),
            'u' if self.eat('{') => {
                let mut code = 0u32;
                loop {
                    match self.next()? {
                        '}' => break,
                        c => {
                            let digit = c.to_digit(16).ok_or(PatternError::Invalid)?;
                            code = code.checked_mul(16).ok_or(PatternError::Invalid)? + digit;
                        }
                    }
                }
                Set::one(char::from_u32(code).ok_or(PatternError::Invalid)?)
            }
            'u' => Set::one(self.code(4)?),
            c if c.is_ascii_alphanumeric() => return Err(PatternError::Invalid),
            c => Set::one(c),
        })
    }

    fn code(&mut self, digits: u32) -> Result<char, PatternError> {
        let mut code = 0;
        for _ in 0..digits {
            code = code * 16 + self.next()?.to_digit(16).ok_or(PatternError::Invalid)?;
        }
        char::from_u32(code).ok_or(PatternError::Invalid)
    }

    /// What a `[` starts, up to its `]`.
    fn class(&mut self) -> Result<Set, PatternError> {
        let mut set = Set {
            negated: self.eat('^'),
            ..Set::default()
        };
        loop {
            let one = match self.next()? {
                ']' => return Ok(set),
                '[' => return Err(PatternError::Unsupported("a class in a class")),
                '\\' if self.eat('b') => Set::one('\u{8}'),
                '\\' => self.escape()?,
                c => Set::one(c),
            };
            let ([(from, _)], []) = (&one.ranges[..], &one.classes[..]) else {
                set.classes.extend(one.classes);
                continue;
            };
            let from = *from;
            let range = self.peek() == Some('-') && self.rest.get(self.at + 1).is_some_and(|&c| c != ']');
            if !range {
                set.ranges.push((from, from));
                continue;
            }
            self.at += 1;
            let to = match self.next()? {
                '\\' => self.escape()?,
                c => Set::one(c),
            };
            let Some(&(to, _)) = to.ranges.first() else {
                return Err(PatternError::Invalid);
            };
            if to < from {
                return Err(PatternError::Invalid);
            }
            set.ranges.push((from, to));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_matches_a_whole_value() {
        for (pattern, yes, no) in [
            ("[A-Z]{3}", &["ABC"][..], &["AB", "ABCD", "abc", "xABC"][..]),
            (r"\d{3}-?\d{4}", &["555-1234", "5551234"], &["555--1234", "555-123"]),
            (r"\d{2,}", &["12", "123456"], &["1", ""]),
            ("a|bc|", &["a", "bc", ""], &["abc", "b"]),
            ("(?:ab)+c*", &["ab", "ababcc"], &["", "abc a"]),
            ("(a*)*b?", &["", "aaaab", "aa"], &["ba"]),
            (
                r"[^\s@]+@[^\s@]+\.[a-z]{2,4}",
                &["a.b@c.io"],
                &["a b@c.io", "a@b", "a@b.x"],
            ),
            (r"[\w.\-]+", &["a_b-c.d"], &["a b"]),
            (r"\p{Lu}\p{L}*", &["Élan"], &["élan", "A1"]),
            (r"^\bone\b.*$", &["one two"], &["ones"]),
            (r"\u0041\x42\u{1F600}", &["AB\u{1F600}"], &["AB"]),
            (r"(?<year>\d{4})(-\d\d?)?", &["2026", "2026-1"], &["26"]),
            ("a{2,3}?", &["aa", "aaa"], &["a", "aaaa"]),
            (r"[0-9a-fA-F]+", &["DEADbeef01"], &["xyz"]),
        ] {
            let p = Pattern::new(pattern).unwrap();
            for v in yes {
                assert!(p.matches(v), "{pattern} matches {v:?}");
            }
            for v in no {
                assert!(!p.matches(v), "{pattern} doesn't match {v:?}");
            }
        }
    }

    #[test]
    fn what_cant_be_checked_says_so() {
        for pattern in ["(", "a)", "[a", "*a", "a{2", "a{3,2}", "[z-a]", r"\q", "a**", "]"] {
            assert_eq!(Pattern::new(pattern).unwrap_err(), PatternError::Invalid, "{pattern}");
        }
        for pattern in ["(?=a)b", "(?<!a)b", r"(a)\1", r"\p{Script=Greek}", "(a{999}){999}"] {
            let unsupported = matches!(Pattern::new(pattern), Err(PatternError::Unsupported(_)));
            assert!(unsupported, "{pattern}");
        }
        // What takes other engines forever.
        let p = Pattern::new("(a+)+(a+)+(a+)+b").unwrap();
        assert!(!p.matches(&"a".repeat(5000)));
    }
}
