//! What could come next, where someone is typing.

use std::collections::HashSet;
use std::ops::Range;

use super::css::CssIn;
use super::infer::{Infer, Shape, members};
use super::outline::{File, Item, Kind};
use super::project::{Project, Target};
use super::scan::{Frame, Scan, What, is_in_word, scan};
use super::words::{self, Word, words};
use super::{Completion, Edit, Sort};

/// The middle of [`Project::complete`]: where it is, and what's found.
pub(super) struct Completer<'a> {
    pub project: &'a Project,
    pub file: &'a File,
    pub infer: Infer<'a>,
    pub at: usize,
    /// What's before `at`.
    pub before: Scan,
    /// What's typed of it so far.
    pub typed: Range<usize>,
    pub found: Vec<Completion>,
    seen: HashSet<String>,
}

impl Project {
    /// What could come at `at` of the file that's asked about: all of it, whatever is typed of it so far.
    pub fn complete(&self, at: usize) -> Vec<Completion> {
        let file = self.file();
        let Some(text) = file.text.get(..at) else { return vec![] };
        let mut completer = Completer {
            project: self,
            file,
            infer: Infer::new(self),
            at,
            before: scan(text),
            typed: text.trim_end_matches(is_in_word).len()..at,
            found: vec![],
            seen: HashSet::new(),
        };
        completer.find();
        completer.found
    }
}

impl<'a> Completer<'a> {
    fn find(&mut self) {
        let last = self.before.tokens.last().cloned();
        if let Some(last) = last.filter(|_| self.before.open) {
            match last.what {
                What::Css => self.css(last.at.start, CssIn::Sheet),
                What::Given => self.given(last.at.start),
                What::Text => self.text(last.at.start),
                _ => {}
            }
            return;
        }
        match self.before.inside.last() {
            Some(Frame::Tag(..)) => self.tag(),
            Some(Frame::Element(_)) => self.close(),
            Some(Frame::Template) => {}
            None | Some(Frame::Bracket(..)) => {
                let is_close = self
                    .before
                    .tokens
                    .last()
                    .is_some_and(|t| t.what == What::Close && t.at.end == self.at);
                if is_close { self.close() } else { self.code() }
            }
        }
    }

    /// Adds one, unless there's one of its name.
    pub fn add(&mut self, sort: Sort, label: &str, order: u8) -> Option<&mut Completion> {
        if !self.seen.insert(label.to_owned()) {
            return None;
        }
        self.found.push(Completion {
            label: label.to_owned(),
            sort,
            detail: String::new(),
            about: String::new(),
            insert: label.replace('$', "\\$"),
            replace: self.typed.clone(),
            also: None,
            order,
            again: false,
        });
        self.found.last_mut()
    }

    /// The character that comes after what's typed.
    pub fn next_char(&self) -> Option<char> {
        self.file.text[self.at..].chars().next()
    }

    /// The token before what's typed: its number, which is the same in the file.
    fn previous(&self) -> Option<usize> {
        self.before
            .tokens
            .partition_point(|t| t.at.start < self.typed.start)
            .checked_sub(1)
    }

    fn code(&mut self) {
        let f = self.file;
        if f.text[self.typed.clone()].starts_with(|c: char| c.is_ascii_digit()) {
            return;
        }
        let previous = self.previous();
        let before = |back: usize| previous.and_then(|p| p.checked_sub(back));
        let is = |back: usize, sign: char| before(back).is_some_and(|i| f.is(i, sign));
        if let Some(path) = f.use_path(self.before.tokens.partition_point(|t| t.at.start < self.typed.start)) {
            return self.path(&path, true);
        }
        if is(0, '.') && !is(1, '.') {
            return before(1).map_or((), |last| self.members(last));
        }
        if is(0, ':') && is(1, ':') {
            let path = before(2).filter(|&i| f.tokens[i].what == What::Word);
            return path.map_or((), |i| self.path(&self.project.path_to(self.project.here, i), false));
        }
        match previous.map_or("", |i| f.str(i)) {
            "mod" => return self.modules(),
            "let" | "fn" | "type" | "const" | "for" | "struct" | "enum" => return,
            "as" => {
                for name in ["i64", "f64", "u64"] {
                    self.add(Sort::Type, name, 0);
                }
                return;
            }
            _ => {}
        }
        // A name that's being given to something
        if !self.typed.is_empty() && f.locals.iter().any(|l| l.at == self.typed) {
            return;
        }
        if self.before.inside.is_empty() {
            return match self.is_in_alias() {
                true => self.types(),
                false => self.top(),
            };
        }
        match self.in_signature() {
            Some(true) => self.types(),
            Some(false) => {}
            None => self.names(),
        }
    }

    /// Where a file's own things start.
    fn top(&mut self) {
        let snippets = [
            (
                "component",
                "pub fn ${1:Name}({ $2 }) {\n\t<${3:div}>$0</${3:div}>\n}",
                "A component",
            ),
            ("pub", "pub ", "Other files can use it"),
            ("fn", "fn ${1:name}($2) {\n\t$0\n}", "A function"),
            ("type", "type ${1:Name} = $0;", "A type"),
            ("use", "use $0;", "Names of another file's"),
            ("mod", "mod $0;", "Another file, beside the main one"),
            ("const", "const ${1:NAME} = $0;", "A value that stays"),
        ];
        for (name, insert, about) in snippets {
            if let Some(new) = self.add(Sort::Keyword, name, 0) {
                new.insert = insert.into();
                new.about = about.into();
                new.again = matches!(name, "use" | "mod");
            }
        }
    }

    /// Whether what's typed is after the `=` of a `type`.
    fn is_in_alias(&self) -> bool {
        let tokens = &self.before.tokens;
        let words = tokens
            .iter()
            .enumerate()
            .rev()
            .take_while(|(_, t)| t.what != What::Sign(';'));
        let mut words = words.filter(|(_, t)| t.depth == 0 && t.what == What::Word);
        words.any(|(i, _)| self.file.str(i) == "type")
            && tokens.iter().rev().take(200).any(|t| t.what == What::Sign('='))
    }

    /// In a function's arguments: whether a type comes here. Something's name doesn't come from anywhere.
    fn in_signature(&self) -> Option<bool> {
        let f = self.file;
        let here = self.previous()?;
        // A type's fields have names and types too.
        let is_in = |i: &Item| {
            let is_args = i.args.contains(&here) && here + 1 < i.args.end;
            is_args || (i.kind == Kind::Type && i.at.end < self.at && self.at < i.all.end)
        };
        f.items.iter().find(|i| is_in(i))?;
        for i in (0..=here).rev() {
            match f.tokens[i].what {
                What::Sign(':') => return Some(true),
                // A prop's default
                What::Sign('=') => return None,
                What::Sign(',' | '{' | '(') => return Some(false),
                _ => {}
            }
        }
        Some(false)
    }

    fn types(&mut self) {
        for word in words(words::TYPES) {
            if let Some(new) = self.add(Sort::Type, word.name, 1) {
                new.about = word.about.into();
                if matches!(word.name, "Vec" | "Option") {
                    new.insert = format!("{}<$1>", word.name);
                }
            }
        }
        let at = self.at;
        for (f, i) in self.items(|i| matches!(i.kind, Kind::Type) && i.all.end != at) {
            self.item(Sort::Type, f, i);
        }
        // The app's own
        let here = self.project.here;
        for import in &self.file.imports {
            if import.name.starts_with(char::is_uppercase)
                && self.project.imported(here, import, 0).is_none()
                && let Some(new) = self.add(Sort::Type, &import.name, 0)
            {
                new.detail = import.path.join("::");
            }
        }
    }

    /// The items of the files that this one can use, and pass `is_it`.
    pub fn items(&self, is_it: impl Fn(&Item) -> bool) -> Vec<(usize, usize)> {
        let files = self.project.files.iter().enumerate();
        let all = files.flat_map(|(f, file)| file.items.iter().enumerate().map(move |(i, item)| (f, i, item)));
        let can = all.filter(|(f, _, item)| (*f == self.project.here || item.is_pub) && is_it(item));
        can.map(|(f, i, _)| (f, i)).collect()
    }

    /// Adds item `i` of file `f`, with the `use` that it needs here.
    pub fn item(&mut self, sort: Sort, f: usize, i: usize) -> Option<&mut Completion> {
        let item = self.project.item((f, i));
        let here = self.project.here;
        // What it's called here, if it has a name.
        let imports = self.file.imports.iter();
        let mut named = imports.filter(|import| {
            let end = import.path.last() == Some(&item.name);
            end && self.project.imported(here, import, 0) == Some(Target::Item(f, i))
        });
        let (name, also, order) = if f == here {
            (item.name.clone(), None, 0)
        } else if let Some(import) = named.next() {
            (import.name.clone(), None, 1)
        } else if self.project.find(here, &[&item.name]) == Some(Target::Item(f, i)) {
            // `use parts::*;`
            (item.name.clone(), None, 1)
        } else {
            (item.name.clone(), Some(self.project.import(f, &item.name)), 4)
        };
        let from = self.project.module_path(here, f).join("::");
        let detail = match also {
            Some(_) => format!("use {from}::{}", item.name),
            None => self.project.written(f, item),
        };
        let about = item.about.clone();
        let new = self.add(sort, &name, order)?;
        (new.detail, new.about, new.also) = (detail, about, also);
        Some(new)
    }

    /// The files beside this one's that no `mod` names.
    fn modules(&mut self) {
        let module = &self.file.module;
        let main = self.project.main();
        let folder = match module.is_empty() {
            true => main.parent().map(ToOwned::to_owned),
            false => Some(main.with_file_name(module.join("/"))),
        };
        for path in super::project::files_in(&folder.unwrap_or_default(), &super::project::Open::new()) {
            let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            if path.extension().is_some_and(|e| e == "rnx") && !self.project.paths.contains(&path) {
                self.add(Sort::Module, name, 0);
            }
        }
    }

    /// What can come after `path::`.
    fn path(&mut self, path: &[String], is_use: bool) {
        let project = self.project;
        let here = project.here;
        if path.is_empty() {
            for name in project.files[0]
                .items
                .iter()
                .filter(|i| i.kind == Kind::Module)
                .map(|i| &i.name)
            {
                let in_main = here == 0;
                if in_main || is_use {
                    let label = if in_main {
                        name.clone()
                    } else {
                        format!("crate::{name}")
                    };
                    if let Some(new) = self.add(Sort::Module, &label, 0) {
                        new.insert = format!("{label}::");
                        new.again = true;
                    }
                }
            }
        }
        let target = project
            .find(here, path)
            .or_else(|| (path == ["crate"]).then_some(Target::File(0)));
        if let Some(Target::File(f)) = target.filter(|_| !path.is_empty()) {
            for i in 0..project.files[f].items.len() {
                let item = project.item((f, i));
                if item.kind != Kind::Module && !item.is_pub && f != here {
                    continue;
                }
                let sort = match item.kind {
                    Kind::Module => Sort::Module,
                    Kind::Function if item.is_component() => Sort::Component,
                    Kind::Function => Sort::Function,
                    Kind::Const => Sort::Constant,
                    Kind::Type | Kind::Struct => Sort::Type,
                };
                let (name, about, detail) = (item.name.clone(), item.about.clone(), project.written(f, item));
                let is_called = item.kind == Kind::Function && !is_use && !item.is_component();
                let has_args = item.args.len() > 2;
                let followed = self.next_char() == Some('(');
                if let Some(new) = self.add(sort, &name, 0) {
                    (new.about, new.detail) = (about, detail);
                    if is_called && !followed {
                        new.insert = called(&name, has_args);
                    }
                }
            }
            return;
        }
        // The app's own: what the files have of it already.
        for name in self.seen_after(path) {
            self.add(Sort::Variable, &name, 2);
        }
    }

    /// The names that the files have after `path::`.
    fn seen_after(&self, path: &[String]) -> Vec<String> {
        let mut seen = vec![];
        for file in &self.project.files {
            for import in &file.imports {
                if import.path.len() > path.len() && import.path.starts_with(path) {
                    seen.push(import.path[path.len()].clone());
                }
            }
        }
        seen.sort();
        seen.dedup();
        seen
    }

    /// What's in a value that ends with token `last`.
    fn members(&mut self, last: usize) {
        let here = self.project.here;
        let of = self.infer.settled(self.infer.ending_at(here, last));
        let followed = self.next_char() == Some('(');
        if let Shape::Object(fields) = &of {
            for (name, of) in fields {
                let detail = self.infer.code(of);
                if let Some(new) = self.add(Sort::Field, name, 0) {
                    new.detail = detail;
                }
            }
        }
        let inside = match &of {
            Shape::State(it) | Shape::Reducer(it) | Shape::Ref(it) | Shape::Option(it) | Shape::List(it) => {
                self.infer.code(it)
            }
            _ => String::new(),
        };
        for word in members(&of) {
            let sort = if word.args.is_some() { Sort::Method } else { Sort::Field };
            if let Some(new) = self.add(sort, word.name, 1) {
                new.detail = match word.gives {
                    "it" if word.args.is_none() => inside.clone(),
                    "it" if inside != "_" => format!("{} -> {inside}", signature(&word)),
                    _ => signature(&word),
                };
                new.about = word.about.into();
                if word.args.is_some() && !followed {
                    new.insert = method(&word);
                }
            }
        }
        if matches!(of, Shape::Unknown | Shape::App(_)) {
            self.seen_in(&of, last, followed);
        }
    }

    /// What the files have after a `.` of such a value as the one that ends with token `last`. Nothing else says what the
    /// app's own types have.
    fn seen_in(&mut self, of: &Shape, last: usize, followed: bool) {
        let f = self.file;
        let name = f.str(last);
        let mut others = vec![];
        for (n, file) in self.project.files.iter().enumerate() {
            for dot in 1..file.tokens.len() {
                let is_one = file.is(dot, '.')
                    && !file.is(dot - 1, '.')
                    && file.tokens.get(dot + 1).is_some_and(|t| t.what == What::Word);
                let is_here = n == self.project.here && file.tokens[dot].at.end == self.typed.start;
                if !is_one || is_here || file.tokens[dot].at.end != file.tokens[dot + 1].at.start {
                    continue;
                }
                let is_same = match of {
                    Shape::App(_) => Infer::new(self.project).ending_at(n, dot - 1) == *of || file.str(dot - 1) == name,
                    _ => file.str(dot - 1) == name,
                };
                let found = (
                    file.str(dot + 1).to_owned(),
                    file.is(dot + 2, '('),
                    file.is(dot + 3, ')'),
                );
                others.push((if is_same { 0 } else { 5 }, found));
            }
        }
        others.sort();
        // With something of its own, the rest says nothing.
        let most = if others.first().is_some_and(|(order, _)| *order == 0) {
            0
        } else {
            5
        };
        for (order, (name, is_called, is_empty)) in others.into_iter().filter(|(order, _)| *order <= most) {
            let sort = if is_called { Sort::Method } else { Sort::Field };
            if let Some(new) = self.add(sort, &name, order)
                && is_called
                && !followed
            {
                new.insert = called(&name, !is_empty);
            }
        }
    }

    /// What a value or a statement can start with.
    fn names(&mut self) {
        self.expected();
        let followed = self.next_char() == Some('(');
        let here = self.project.here;
        let locals: Vec<_> = self.file.variables(self.typed.start).cloned().collect();
        for (number, local) in locals.iter().enumerate() {
            let of = self.infer.variable(here, local);
            let detail = self.infer.code(&of);
            if let Some(new) = self.add(Sort::Variable, &local.name, 1 + u8::from(number > 12)) {
                new.detail = if detail == "_" { String::new() } else { detail };
            }
        }
        for (f, i) in self.items(|i| matches!(i.kind, Kind::Function | Kind::Const) && !i.is_component()) {
            let item = self.project.item((f, i));
            let (is_function, has_args) = (item.kind == Kind::Function, item.args.len() > 2);
            let sort = if is_function { Sort::Function } else { Sort::Constant };
            if let Some(new) = self.item(sort, f, i) {
                new.order += 2;
                if is_function && !followed {
                    new.insert = called(&new.label, has_args);
                }
            }
        }
        for import in &self.file.imports {
            if import.name != "*" && self.project.imported(here, import, 0).is_none() {
                let detail = import.path.join("::");
                if let Some(new) = self.add(Sort::Variable, &import.name, 2) {
                    new.detail = detail;
                }
            }
        }
        for word in words(words::HOOKS) {
            if let Some(new) = self.add(Sort::Function, word.name, 4) {
                new.detail = signature(&word);
                new.about = word.about.into();
                if !followed {
                    new.insert = hook(&word);
                }
            }
        }
        for word in words(words::MACROS) {
            if let Some(new) = self.add(Sort::Function, word.name, 6) {
                new.about = word.about.into();
                new.insert = if word.name == "format!" {
                    "format!(\"$1\", $2)".into()
                } else {
                    format!("{}($1)", word.name)
                };
            }
        }
        for word in words(words::KEYWORDS) {
            if let Some(new) = self.add(Sort::Keyword, word.name, 5) {
                new.about = word.about.into();
                new.insert = match word.name {
                    "if" => "if $1 { $0 }".into(),
                    "for" => "for ${1:one} in ${2:all} {\n\t$0\n}".into(),
                    "match" => "match $1 {\n\t$0\n}".into(),
                    "let" => "let ${1:name} = $0;".into(),
                    "Some" | "Ok" | "Err" => format!("{}($1)", word.name),
                    name => name.into(),
                };
            }
        }
    }

    /// The values that the one here has to be one of: after `size={` and `size ==`.
    fn expected(&mut self) {
        let f = self.file;
        let here = self.project.here;
        let Some(previous) = self.previous() else { return };
        let of = if f.is(previous, '{')
            && previous >= 2
            && f.is(previous - 1, '=')
            && f.tokens[previous - 2].what == What::Attribute
        {
            self.prop_of(previous - 2)
        } else if previous >= 2 && f.is(previous, '=') && (f.is(previous - 1, '=') || f.is(previous - 1, '!')) {
            Some(self.infer.ending_at(here, previous - 2))
        } else {
            None
        };
        for literal in of.map_or(vec![], |of| self.infer.literals(&of)) {
            self.add(Sort::Value, &literal, 0);
        }
    }

    /// What the prop is that token `attribute` gives to a component.
    pub fn prop_of(&self, attribute: usize) -> Option<Shape> {
        let f = self.file;
        let depth = f.tokens[attribute].depth;
        let tag = (0..attribute)
            .rev()
            .find(|&i| f.tokens[i].depth < depth && f.tokens[i].what == What::Tag)?;
        let Target::Item(n, i) = self
            .project
            .find(self.project.here, &self.project.path_to(self.project.here, tag))?
        else {
            return None;
        };
        let props = self.project.item((n, i)).props.as_ref()?;
        let prop = props.props.iter().find(|p| p.name == f.str(attribute))?;
        Some(Shape::Of(prop.of.clone(), n))
    }
}

impl Project {
    /// The change that gives the file that's asked about a `use` of `name`, which file `of` has.
    pub fn import(&self, of: usize, name: &str) -> Edit {
        let file = self.file();
        let is_from =
            |path: &[String]| path.len() > 1 && self.find(self.here, &path[..path.len() - 1]) == Some(Target::File(of));
        let beside = file.imports.iter().rev().find(|i| i.name != "*" && is_from(&i.path));
        if let Some(beside) = beside {
            let all = file.statement_of(beside.at.start);
            let end = match file.text[beside.at.end..all.end].trim_start().starts_with("as ") {
                true => file.text[beside.at.end..all.end]
                    .find([',', '}', ';'])
                    .map_or(beside.at.end, |i| beside.at.end + i),
                false => beside.at.end,
            };
            // `use parts::Panel;`, or `use parts::{Panel};`
            return match file.text[all.start..beside.at.start].contains('{') {
                true => Edit {
                    span: end..end,
                    text: format!(", {name}"),
                },
                false => Edit {
                    text: format!("{{{}, {name}}}", &file.text[beside.at.start..end]),
                    span: beside.at.start..end,
                },
            };
        }
        let line = format!("use {}::{name};", self.module_path(self.here, of).join("::"));
        let last = file.imports.iter().map(|i| file.statement_of(i.at.start).end).max();
        if let Some(end) = last {
            return Edit {
                span: end..end,
                text: format!("\n{line}"),
            };
        }
        let last = file
            .items
            .iter()
            .filter(|i| i.kind == Kind::Module)
            .map(|i| i.all.end)
            .max();
        if let Some(end) = last {
            return Edit {
                span: end..end,
                text: format!("\n\n{line}"),
            };
        }
        // After what the file says about itself
        let first = file.tokens.iter().find(|t| !file.text[t.at.clone()].starts_with("//!"));
        let start = first.map_or(file.text.len(), |t| t.at.start);
        Edit {
            span: start..start,
            text: format!("{line}\n\n"),
        }
    }
}

/// `name($1)`, or `name()` for one that takes nothing.
fn called(name: &str, has_args: bool) -> String {
    format!("{name}({})", if has_args { "$1" } else { "" })
}

/// How a method of the tables is put in.
fn method(word: &Word) -> String {
    match (word.name, word.args) {
        ("parse", _) => "parse::<${1:i64}>()".into(),
        ("collect", _) => "collect::<Vec>()".into(),
        ("sum", _) => "sum::<${1:i64}>()".into(),
        ("sort_by", _) => "sort_by(|a, b| $1)".into(),
        ("fold", _) => "fold($1, |sum, it| $2)".into(),
        (name, Some("change" | "is_wanted" | "is_it")) => format!("{name}(|${{1:it}}| $2)"),
        (name, args) => called(name, args.is_some_and(|a| !a.is_empty())),
    }
}

fn hook(word: &Word) -> String {
    match word.name {
        "use_memo" | "use_resource" => format!("{}(|| $1, [$2])", word.name),
        "use_effect" => "use_effect(|| {\n\t$1\n}, [$2])".into(),
        "use_event" => "use_event(\"${1:onkeydown}\", |e| $2)".into(),
        "use_frame" => "use_frame(|seconds| $1)".into(),
        "use_timeout" | "use_interval" => format!("{}(|| $1, ${{2:1.0}})", word.name),
        "use_context" => "use_context(\"$1\")".into(),
        "after" | "every" => format!("{}(${{1:1.0}}, || $2)", word.name),
        name => called(name, word.args.is_some_and(|a| !a.is_empty())),
    }
}

/// `(to)`, as a method of the tables is called.
pub(super) fn signature(word: &Word) -> String {
    word.args.map_or(String::new(), |args| format!("({args})"))
}
