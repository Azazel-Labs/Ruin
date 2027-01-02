//! A version of an app's files: read, compiled to Rune, compiled by Rune, and checked.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use ruin::Document;
use ruin::bind::ComponentLibrary;
use rune::ast::Spanned;
use rune::compile::{self, SourceLoader};
use rune::diagnostics::{Diagnostic as RuneDiagnostic, FatalDiagnosticKind};
use rune::runtime::{RuntimeContext, Unit, VmError, budget};
use rune::{Context, ContextError, Diagnostics, Item, Module, Source, Value, Vm};

use super::files::Files;
use super::markup::{self, Compiled, Found, Kind, Site};
use super::report::{Problems, at_site, plain, report};
use super::{check, node};

/// How many of its instructions Rune may run in a go, so that a loop without an end is an error and not an app that hangs.
/// A screen takes some thousands.
pub(super) const PATIENCE: usize = 5_000_000;

/// What an app has for its `.rnx` files.
pub(super) type MakeModule = Rc<dyn Fn() -> Result<Module, ContextError>>;

pub(super) struct File {
    /// As its mistakes are told.
    pub name: String,
    pub text: String,
    pub compiled: Compiled,
}

/// The files as Rune asks for them.
struct Loader<'a> {
    from: &'a Files,
    read: &'a mut Vec<PathBuf>,
    files: Vec<File>,
    found: Found,
    /// What's wrong with the markup of one, or with reading it.
    wrong: Option<Problems>,
    /// Whether the main file has to have an `App`, as it's going to run.
    has_app: bool,
}

impl Loader<'_> {
    /// Reads file `path` and compiles its markup.
    fn source(&mut self, path: &Path) -> Result<Source, Problems> {
        self.read.push(path.to_owned());
        let name = path.display().to_string().replace('\\', "/");
        let text = self
            .from
            .read(path)
            .map_err(|e| Problems::of_file("read", &name, format!("it can't be read: {e}")))?;
        let mut compiled = markup::compile(&name, &text, &mut self.found)
            .map_err(|m| report("markup", &name, &text, m.span, m.message, m.help))?;
        if self.files.is_empty() && self.has_app {
            if !text.contains("App") {
                let message = "the page is what `App` shows, and there's none: `pub fn App() { … }`";
                return Err(Problems::of_file("rune", &name, message));
            }
            // It's found by this name whether it's `pub`, and wherever it's from.
            compiled.code.push_str("\npub fn __app() { App }");
        }
        let source = Source::with_path(&name, &compiled.code, path)
            .map_err(|e| Problems::of_file("rune", &name, e.to_string()))?;
        self.files.push(File { name, text, compiled });
        Ok(source)
    }
}

impl SourceLoader for Loader<'_> {
    /// `mod market;` is `market.rnx` beside the main file, and `mod stall;` in that is `market/stall.rnx`.
    fn load(&mut self, _: &Path, item: &Item, at: &dyn Spanned) -> compile::Result<Source> {
        let name = item.to_string().replace("::", "/");
        let path = self.from.main().with_file_name(format!("{name}.rnx"));
        if !self.from.has(&path) {
            self.read.push(path);
            let message = format!("there's no file `{name}.rnx` for this");
            return Err(compile::Error::msg(at, message));
        }
        self.source(&path).map_err(|e| {
            self.wrong.get_or_insert(e);
            compile::Error::msg(at, "it has a mistake")
        })
    }
}

/// How many mistakes are told at once.
const SHOWN: usize = 5;

fn main_name(files: &Files) -> String {
    files.main().display().to_string().replace('\\', "/")
}

fn of_all(name: &str, e: &dyn std::fmt::Display) -> Problems {
    Problems::of_file("rune", name, e.to_string())
}

/// What the files can use: Rune's own, ours and the app's.
fn context(table: &Arc<OnceLock<node::Table>>, modules: &[MakeModule]) -> Result<Context, ContextError> {
    let mut context = Context::with_default_modules()?;
    context.install(node::module(table.clone())?)?;
    for module in modules {
        context.install(module()?)?;
    }
    Ok(context)
}

type Built = (Option<Unit>, Diagnostics, Vec<File>, Found);

/// Has Rune compile `files`. There's no unit when it found something.
fn build(context: &Context, files: &Files, read: &mut Vec<PathBuf>, has_app: bool) -> Result<Built, Problems> {
    let mut loader = Loader {
        from: files,
        read,
        files: vec![],
        found: Found::default(),
        wrong: None,
        has_app,
    };
    let mut sources = rune::Sources::new();
    let main = loader.source(files.main())?;
    sources.insert(main).map_err(|e| of_all(&main_name(files), &e))?;
    // Rune warns of an `if` without an `else` in a list, which is how a UI says "only then".
    let mut diagnostics = Diagnostics::without_warnings();
    let unit = rune::prepare(&mut sources)
        .with_context(context)
        .with_diagnostics(&mut diagnostics)
        .with_source_loader(&mut loader)
        .build();
    match loader.wrong {
        Some(wrong) => Err(wrong),
        None => Ok((unit.ok(), diagnostics, loader.files, loader.found)),
    }
}

/// What's wrong with `files`, whose markup has no mistake, as an editor shows it: nothing of theirs runs. What only the app
/// has, its own types and components, isn't held against them.
pub(super) fn look_at(files: &Files) -> Result<(), Problems> {
    let of_all = |e: &dyn std::fmt::Display| of_all(&main_name(files), e);
    let mut apps: Vec<Vec<String>> = vec![];
    let (diagnostics, compiled, mut found) = loop {
        let stand_ins: Vec<_> = apps.iter().map(|path| stand_in(path.clone())).collect();
        let context = context(&Arc::default(), &stand_ins).map_err(|e| of_all(&e))?;
        let (_, diagnostics, compiled, found) = build(&context, files, &mut vec![], false)?;
        // Rune goes on only once it has what's named. One is often in another, as in `game::Port::new()`.
        let known = apps.len();
        for path in missing(&diagnostics) {
            let is_ours = compiled.iter().any(|f| f.name.ends_with(&format!("{}.rnx", path[0])));
            if path.len() > 1 && !is_ours && !apps.contains(&path) {
                apps.push(path);
            }
        }
        if apps.len() == known || known > 100 {
            break (diagnostics, compiled, found);
        }
    };
    let is_ours = |message: &str, written: &str| {
        // What stands in for the app's type is no type.
        let first = written.split("::").next().unwrap_or_default().trim();
        !apps.iter().any(|p| {
            p.iter()
                .any(|name| name == first || message.ends_with(&format!("{}::{name}", p[0])))
        })
    };
    let mut all = compile_errors(&diagnostics, &compiled, is_ours);
    match check::types(&mut found, &compiled) {
        Err(wrong) => all.append(&wrong),
        Ok(()) => {
            if let Err(wrong) = check::all(&mut found, &compiled, |_| true, None) {
                all.append(&wrong);
            }
        }
    }
    if all.is_empty() { Ok(()) } else { Err(all) }
}

/// The paths that Rune didn't find anything at.
fn missing(found: &Diagnostics) -> Vec<Vec<String>> {
    let fatal = found.diagnostics().iter().filter_map(|d| match d {
        RuneDiagnostic::Fatal(f) => match f.kind() {
            FatalDiagnosticKind::CompileError(e) => Some(e.to_string()),
            _ => None,
        },
        _ => None,
    });
    let paths = fatal.filter_map(|m| m.strip_prefix("Missing item ").map(|p| p.trim_matches('`').to_owned()));
    paths.map(|p| p.split("::").map(str::to_owned).collect()).collect()
}

/// Something at `path`, as the app will have it.
fn stand_in(path: Vec<String>) -> MakeModule {
    Rc::new(move || {
        let (name, of) = path.split_last().expect("a path has a name");
        let mut module = Module::with_item(of.iter().map(String::as_str))?;
        module.function(name.as_str(), || ()).build()?;
        Ok(module)
    })
}

/// A version of the files that compiled.
pub(super) struct Program {
    unit: Arc<Unit>,
    pub files: Vec<File>,
    /// Where the main file has its `App`, and `App`.
    pub main: Arc<Site>,
    pub app: Value,
}

impl Program {
    /// Compiles `files`. The paths of those it looked at are added to `read`, also when one has a mistake.
    pub fn load(
        files: &Files,
        read: &mut Vec<PathBuf>,
        modules: &[MakeModule],
        components: &ComponentLibrary,
        doc: &Document,
    ) -> Result<Program, Problems> {
        let name = main_name(files);
        let table = Arc::new(OnceLock::new());
        let context = context(&table, modules).map_err(|e| of_all(&name, &e))?;
        let runtime = context.runtime().map_err(|e| of_all(&name, &e))?;
        let (unit, diagnostics, files, mut found) = build(&context, files, read, true)?;
        let Some(unit) = unit else {
            return Err(compile_errors(&diagnostics, &files, |_, _| true).first(SHOWN));
        };
        check::types(&mut found, &files)?;
        check::all(&mut found, &files, |tag| doc.is_defined(tag), Some((components, doc)))
            .map_err(|wrong| wrong.first(SHOWN))?;
        let _ = table.set(found.into());
        let unit = Arc::new(unit);
        let mut vm = Vm::new(Arc::<RuntimeContext>::new(runtime), unit.clone());
        let app = budget::with(PATIENCE, || vm.call(["__app"], ())).call();
        let app = app.map_err(|e| of_all(&name, &e))?;
        Ok(Program {
            unit,
            main: Arc::new(main_site(&files[0])),
            files,
            app,
        })
    }

    pub fn file(&self, name: &str) -> Option<&File> {
        self.files.iter().find(|f| f.name == name)
    }

    /// What's wrong with element or component `site`.
    pub fn at(&self, code: &'static str, site: &Site, message: String) -> Problems {
        at_site(code, site, self.file(&site.file).map_or("", |f| &f.text), message)
    }

    /// What's wrong with what component `site` is given as `prop`.
    pub fn at_prop(&self, code: &'static str, site: &Site, prop: Option<&str>, message: String) -> Problems {
        let given = site.given.iter().position(|(name, _)| Some(&**name) == prop);
        let (Some(i), Some(file)) = (given, self.file(&site.file)) else {
            return self.at(code, site, message);
        };
        report(code, &site.file, &file.text, site.written[i].0.clone(), message, None)
    }

    /// What went wrong in the code: where that is, or when Rune can't tell, the element or component it's for.
    pub fn explain(&self, e: &VmError, of: &Site) -> Problems {
        let location = e.first_location().filter(|l| Arc::ptr_eq(&l.unit, &self.unit));
        match location.and_then(|l| self.place(l.ip)) {
            Some((file, span)) => file.report("rune", span, &e.to_string()),
            None => self.at("rune", of, plain(&e.to_string(), "")),
        }
    }

    /// Where the code is that instruction `ip` is of, as a span of what was compiled.
    fn place(&self, ip: usize) -> Option<(&File, Range<usize>)> {
        let inst = self.unit.debug_info()?.instruction_at(ip)?;
        let span = inst.span.start.into_usize()..inst.span.end.into_usize();
        Some((&self.files[inst.source_id.into_index()], span))
    }
}

/// Where the main file has its `App`, which nothing in it uses: the page does.
fn main_site(file: &File) -> Site {
    let at = file.text.find("fn App").map_or(0, |i| i + 3);
    let before = &file.text[..at];
    Site {
        tag: "App".into(),
        kind: Kind::Component,
        fixed: vec![],
        given: vec![],
        written: vec![],
        key: None,
        file: file.name.as_str().into(),
        line: before.matches('\n').count() as u32 + 1,
        // As a tag's, whose name is after its `<`.
        column: (before.chars().rev().take_while(|&c| c != '\n').count() as u32).max(1),
        function: "".into(),
        styled_by: None,
    }
}

/// What Rune found, but for what `is_ours` says no to: that's given the message, and the code it's about.
fn compile_errors(found: &Diagnostics, files: &[File], is_ours: impl Fn(&str, &str) -> bool) -> Problems {
    let mut told = Problems::default();
    for d in found.diagnostics() {
        let RuneDiagnostic::Fatal(f) = d else { continue };
        let FatalDiagnosticKind::CompileError(e) = f.kind() else {
            told.append(&of_all(&files[0].name, f));
            continue;
        };
        let file = &files[f.source_id().into_index()];
        let (span, message) = (e.span(), e.to_string());
        let span = span.start.into_usize()..span.end.into_usize();
        if is_ours(&message, &file.text[file.compiled.place(span.clone())]) {
            told.append(&file.report("rune", span, &message));
        }
    }
    told
}

impl File {
    /// `message` about the piece `span` of the compiled code, at the place in the file that's from.
    fn report(&self, code: &'static str, span: Range<usize>, message: &str) -> Problems {
        let mut span = self.compiled.place(span);
        // `<Panel/>` is a call in there, of which only the start is at the same place.
        let is_in_word = |c: char| c.is_alphanumeric() || c == '_';
        if self.text.get(span.clone()).is_some_and(|s| s.ends_with(is_in_word)) {
            let rest = &self.text[span.end..];
            span.end += rest.find(|c| !is_in_word(c)).unwrap_or(rest.len());
        }
        let written = self.text.get(span.clone()).unwrap_or_default();
        let message = plain(message, written);
        report(code, &self.name, &self.text, span, message, None)
    }
}
