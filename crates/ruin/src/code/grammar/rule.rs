//! A grammar's rules, with those of every grammar it includes: made once from the files, then only read.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::selector::{self, Selector};
use crate::code::json::Json;
use crate::code::pattern;

/// A rule's place in [`Grammar::rules`].
pub(super) type RuleId = u32;

/// A pattern's place in [`Grammar::patterns`].
pub(super) type PatternId = u32;

/// A scope's name, or several: some have what a group took in them.
pub(super) struct Name {
    pub text: String,
    pub has_groups: bool,
}

/// What a group of a match is.
pub(super) struct Capture {
    pub name: Option<Name>,
    pub content: Option<Name>,
    /// The rule whose patterns color the group's text.
    pub inner: Option<RuleId>,
}

/// Each group's, by its number.
pub(super) type Captures = Vec<Option<Capture>>;

/// How a rule that has begun goes on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Until {
    /// A match of its second pattern ends it, tried before the rule's own patterns or after them.
    End { last: bool },
    /// It ends before the first line that its second pattern doesn't match.
    While,
}

pub(super) enum Kind {
    /// Only other rules.
    Group,
    Match {
        pattern: PatternId,
        captures: Captures,
    },
    Begin {
        pattern: PatternId,
        captures: Captures,
        until: Until,
        second: String,
        /// The second pattern has what the first's groups took in it.
        second_has_groups: bool,
        second_captures: Captures,
    },
}

pub(super) struct Rule {
    pub name: Option<Name>,
    pub content: Option<Name>,
    pub kind: Kind,
    pub inner: Vec<RuleId>,
    /// Some of its patterns are in a grammar that isn't there.
    missing: bool,
    /// The patterns to look for inside it, each with the rule it's the start of.
    scan: OnceLock<Vec<(PatternId, RuleId)>>,
}

/// A rule of this or another grammar that's looked for wherever its selector says.
pub(super) struct Injection {
    pub priority: i8,
    pub selector: Selector,
    pub rule: RuleId,
}

/// A grammar ready to use.
pub(super) struct Grammar {
    pub scope: String,
    pub root: RuleId,
    pub rules: Vec<Rule>,
    pub injections: Vec<Injection>,
    patterns: Vec<String>,
}

impl Grammar {
    pub(super) fn pattern(&self, id: PatternId) -> &str {
        &self.patterns[id as usize]
    }

    /// The patterns that Ruin can't read, each with what's wrong.
    pub(super) fn problems(&self) -> Vec<String> {
        let second = self.rules.iter().filter_map(|rule| match &rule.kind {
            Kind::Begin {
                second,
                second_has_groups: false,
                ..
            } => Some(second),
            _ => None,
        });
        let all = self.patterns.iter().chain(second);
        all.filter_map(|text| {
            let problem = pattern::problem(text)?;
            Some(format!("{}: the pattern `{text}`: {problem}", self.scope))
        })
        .collect()
    }

    /// The patterns to look for inside a rule, in order.
    pub(super) fn scan(&self, rule: RuleId) -> &[(PatternId, RuleId)] {
        self.rules[rule as usize].scan.get_or_init(|| {
            let (mut all, mut groups) = (Vec::new(), HashSet::new());
            let mut next: Vec<RuleId> = self.rules[rule as usize].inner.iter().rev().copied().collect();
            while let Some(id) = next.pop() {
                let rule = &self.rules[id as usize];
                match &rule.kind {
                    // A group seen before has nothing that would match first here.
                    Kind::Group if groups.insert(id) => next.extend(rule.inner.iter().rev()),
                    Kind::Group => {}
                    Kind::Match { pattern, .. } | Kind::Begin { pattern, .. } => all.push((*pattern, id)),
                }
            }
            all
        })
    }
}

/// The names that an `include` can mean: a repository's, and those of the ones around it.
struct Names<'a> {
    own: &'a Json,
    outer: Option<usize>,
}

/// A rule still to be made.
struct Todo<'a> {
    id: RuleId,
    json: &'a Json,
    place: Place,
}

/// Where a rule is: what its includes mean.
#[derive(Clone, Copy)]
struct Place {
    grammar: usize,
    names: usize,
}

struct File<'a> {
    json: &'a Json,
    names: usize,
    root: Option<RuleId>,
    /// The grammar that `$base` is.
    base: usize,
}

struct Builder<'a> {
    files: &'a HashMap<String, Json>,
    used: Vec<File<'a>>,
    by_scope: HashMap<&'a str, usize>,
    names: Vec<Names<'a>>,
    rules: Vec<Rule>,
    /// The rule made from each part of a file, by its address.
    made: HashMap<*const Json, RuleId>,
    patterns: Vec<String>,
    pattern_ids: HashMap<String, PatternId>,
    todo: Vec<Todo<'a>>,
}

const NO_PATTERNS: &Json = &Json::List(Vec::new());

/// Makes the rules of the grammar whose scope is `scope`, with `injected` ones from other grammars.
pub(super) fn build(files: &HashMap<String, Json>, scope: &str, injected: &[String]) -> Option<Grammar> {
    let mut b = Builder {
        files,
        used: Vec::new(),
        by_scope: HashMap::new(),
        names: Vec::new(),
        rules: Vec::new(),
        made: HashMap::new(),
        patterns: Vec::new(),
        pattern_ids: HashMap::new(),
        todo: Vec::new(),
    };
    let main = b.file(scope, None)?;
    let root = b.root(main);
    let mut injections = Vec::new();
    for (selector, json) in b.used[main].json.get("injections").map_or(&[][..], Json::map) {
        let place = Place {
            grammar: main,
            names: b.used[main].names,
        };
        let rule = b.rule(json, place);
        injections.extend(
            selector::read(selector)
                .into_iter()
                .map(|(priority, selector)| Injection {
                    priority,
                    selector,
                    rule,
                }),
        );
    }
    for scope in injected {
        let Some(file) = b.file(scope, None) else { continue };
        let Some(selector) = b.used[file].json.text_of("injectionSelector") else {
            continue;
        };
        let rule = b.root(file);
        injections.extend(
            selector::read(selector)
                .into_iter()
                .map(|(priority, selector)| Injection {
                    priority,
                    selector,
                    rule,
                }),
        );
    }
    injections.sort_by_key(|i| i.priority);
    while let Some(todo) = b.todo.pop() {
        b.make(todo);
    }
    leave_out_empty(&mut b.rules);
    Some(Grammar {
        scope: scope.to_owned(),
        root,
        rules: b.rules,
        injections,
        patterns: b.patterns,
    })
}

/// Takes out the rules whose patterns are all in grammars that aren't there, as if they weren't written.
fn leave_out_empty(rules: &mut [Rule]) {
    loop {
        let empty: HashSet<RuleId> = (0..)
            .zip(rules.iter())
            .filter(|(_, r)| r.missing && r.inner.is_empty())
            .map(|(id, _)| id)
            .collect();
        let mut changed = false;
        for rule in &mut *rules {
            let before = rule.inner.len();
            rule.inner.retain(|id| !empty.contains(id));
            if rule.inner.len() < before {
                rule.missing = true;
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

impl<'a> Builder<'a> {
    /// The grammar whose scope this is, if there's a file for it. `$base` in it is `base`, or itself.
    fn file(&mut self, scope: &str, base: Option<usize>) -> Option<usize> {
        if let Some(&at) = self.by_scope.get(scope) {
            return Some(at);
        }
        let (scope, json) = self.files.get_key_value(scope)?;
        let at = self.used.len();
        self.names.push(Names {
            own: json.get("repository").unwrap_or(&Json::Null),
            outer: None,
        });
        self.used.push(File {
            json,
            names: self.names.len() - 1,
            root: None,
            base: base.unwrap_or(at),
        });
        self.by_scope.insert(scope, at);
        Some(at)
    }

    /// The rule that's the whole of a grammar.
    fn root(&mut self, grammar: usize) -> RuleId {
        if let Some(root) = self.used[grammar].root {
            return root;
        }
        let id = self.blank();
        let File { json, names, .. } = self.used[grammar];
        self.used[grammar].root = Some(id);
        self.rules[id as usize].name = json.text_of("scopeName").map(name);
        let place = Place { grammar, names };
        self.inner(id, json.get("patterns").unwrap_or(NO_PATTERNS), place);
        id
    }

    fn blank(&mut self) -> RuleId {
        self.rules.push(Rule {
            name: None,
            content: None,
            kind: Kind::Group,
            inner: Vec::new(),
            missing: false,
            scan: OnceLock::new(),
        });
        (self.rules.len() - 1) as RuleId
    }

    /// The rule that `json` is, to be made later if it's new.
    fn rule(&mut self, json: &'a Json, place: Place) -> RuleId {
        if let Some(&id) = self.made.get(&std::ptr::from_ref(json)) {
            return id;
        }
        let id = self.blank();
        self.made.insert(json, id);
        self.todo.push(Todo { id, json, place });
        id
    }

    fn pattern(&mut self, text: &str) -> PatternId {
        if let Some(&id) = self.pattern_ids.get(text) {
            return id;
        }
        let id = self.patterns.len() as PatternId;
        self.patterns.push(text.to_owned());
        self.pattern_ids.insert(text.to_owned(), id);
        id
    }

    fn make(&mut self, Todo { id, json, mut place }: Todo<'a>) {
        let captures = |b: &mut Self, own: &str| {
            let json = json.get(own).or_else(|| json.get("captures"));
            json.map_or(Vec::new(), |json| b.captures(json, place))
        };
        let second = |end: &str| json.text_of(end).map(str::to_owned);
        let kind = if let Some(pattern) = json.text_of("match") {
            Kind::Match {
                captures: captures(self, "captures"),
                pattern: self.pattern(pattern),
            }
        } else if let Some(begin) = json.text_of("begin") {
            let (until, second, own) = match second("while") {
                Some(second) => (Until::While, second, "whileCaptures"),
                None => {
                    let last = match json.get("applyEndPatternLast") {
                        Some(Json::Bool(last)) => *last,
                        Some(Json::Number(n)) => *n != 0.0,
                        _ => false,
                    };
                    // One without an end goes on to the end of the text: `\uffff` is in none.
                    let second = second("end").unwrap_or_else(|| "\u{ffff}".to_owned());
                    (Until::End { last }, second, "endCaptures")
                }
            };
            Kind::Begin {
                captures: captures(self, "beginCaptures"),
                pattern: self.pattern(begin),
                until,
                second_has_groups: has_back_references(&second),
                second,
                second_captures: captures(self, own),
            }
        } else {
            if let Some(own) = json.get("repository") {
                self.names.push(Names {
                    own,
                    outer: Some(place.names),
                });
                place.names = self.names.len() - 1;
            }
            Kind::Group
        };
        let rule = &mut self.rules[id as usize];
        rule.name = json.text_of("name").map(name);
        rule.content = json.text_of("contentName").map(name);
        let plain = matches!(kind, Kind::Match { .. });
        let only = matches!(kind, Kind::Group) && json.get("include").is_some();
        rule.kind = kind;
        match json.get("patterns") {
            Some(patterns) if !plain => self.inner(id, patterns, place),
            None if only => {
                let inner = self.include(json, place);
                let rule = &mut self.rules[id as usize];
                rule.missing = inner.is_none();
                rule.inner = inner.into_iter().collect();
            }
            _ => {}
        }
    }

    fn inner(&mut self, id: RuleId, patterns: &'a Json, place: Place) {
        let mut inner = Vec::new();
        for json in patterns.list() {
            inner.extend(self.include(json, place));
        }
        let rule = &mut self.rules[id as usize];
        rule.missing = inner.len() < patterns.list().len();
        rule.inner = inner;
    }

    /// The rule that one of a rule's patterns is or includes, unless it isn't there.
    fn include(&mut self, json: &'a Json, place: Place) -> Option<RuleId> {
        let Some(include) = json.text_of("include") else {
            return Some(self.rule(json, place));
        };
        let base = self.used[place.grammar].base;
        match include {
            "$self" => return Some(self.root(place.grammar)),
            "$base" => return Some(self.root(base)),
            _ => {}
        }
        let (scope, name) = match include.split_once('#') {
            Some((scope, name)) => (scope, Some(name)),
            None => (include, None),
        };
        let place = match scope {
            "" => place,
            scope => {
                let grammar = self.file(scope, Some(base))?;
                let names = self.used[grammar].names;
                Place { grammar, names }
            }
        };
        let Some(name) = name else {
            return Some(self.root(place.grammar));
        };
        let mut names = Some(place.names);
        while let Some(at) = names {
            if let Some(json) = self.names[at].own.get(name) {
                return Some(self.rule(json, Place { names: at, ..place }));
            }
            names = self.names[at].outer;
        }
        None
    }

    fn captures(&mut self, json: &'a Json, place: Place) -> Captures {
        let mut all: Captures = Vec::new();
        // Some files have a list here, where a capture's number is its place.
        let listed = json.list().iter().enumerate();
        let named = json.map().iter().filter_map(|(n, json)| Some((n.parse().ok()?, json)));
        for (n, json) in named.chain(listed).filter(|&(n, _)| n < 1000) {
            let inner = json.get("patterns").map(|_| self.rule(json, place));
            if all.len() <= n {
                all.resize_with(n + 1, || None);
            }
            all[n] = Some(Capture {
                name: json.text_of("name").map(name),
                content: json.text_of("contentName").map(name),
                inner,
            });
        }
        all
    }
}

fn name(text: &str) -> Name {
    let has_groups = text
        .match_indices('$')
        .any(|(at, _)| text[at + 1..].starts_with(|c: char| c == '{' || c.is_ascii_digit()));
    Name {
        text: text.to_owned(),
        has_groups,
    }
}

fn has_back_references(pattern: &str) -> bool {
    pattern
        .match_indices('\\')
        .any(|(at, _)| pattern[at + 1..].starts_with(|c: char| c.is_ascii_digit()))
}
