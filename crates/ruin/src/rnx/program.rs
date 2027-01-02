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
        if self.files.is_empty() {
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
        let name = files.main().display().to_string().replace('\\', "/");
        let whole = |e: &dyn std::fmt::Display| Problems::of_file("rune", &name, e.to_string());
        let table = Arc::new(OnceLock::new());
        let context = || -> Result<Context, ContextError> {
            let mut context = Context::with_default_modules()?;
            context.install(node::module(table.clone())?)?;
            for module in modules {
                context.install(module()?)?;
            }
            Ok(context)
        };
        let context = context().map_err(|e| whole(&e))?;
        let runtime = context.runtime().map_err(|e| whole(&e))?;
        let mut loader = Loader {
            from: files,
            read,
            files: vec![],
            found: Found::default(),
            wrong: None,
        };
        let mut sources = rune::Sources::new();
        let main = loader.source(files.main())?;
        sources.insert(main).map_err(|e| whole(&e))?;
        // Rune warns of an `if` without an `else` in a list, which is how a UI says "only then".
        let mut diagnostics = Diagnostics::without_warnings();
        let unit = rune::prepare(&mut sources)
            .with_context(&context)
            .with_diagnostics(&mut diagnostics)
            .with_source_loader(&mut loader)
            .build();
        if let Some(wrong) = loader.wrong {
            return Err(wrong);
        }
        let (files, mut found) = (loader.files, loader.found);
        let Ok(unit) = unit else {
            return Err(compile_errors(&diagnostics, &files));
        };
        check::types(&mut found, &files)?;
        check::all(&mut found, &files, components, doc)?;
        let _ = table.set(found.into());
        let unit = Arc::new(unit);
        let mut vm = Vm::new(Arc::<RuntimeContext>::new(runtime), unit.clone());
        let app = budget::with(PATIENCE, || vm.call(["__app"], ())).call();
        let app = app.map_err(|e| whole(&e))?;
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

/// The first few of what Rune found.
fn compile_errors(found: &Diagnostics, files: &[File]) -> Problems {
    let fatal = found.diagnostics().iter().filter_map(|d| match d {
        RuneDiagnostic::Fatal(f) => Some(f),
        _ => None,
    });
    let all = fatal.map(|f| match f.kind() {
        FatalDiagnosticKind::CompileError(e) => {
            let file = &files[f.source_id().into_index()];
            let span = e.span();
            file.report("rune", span.start.into_usize()..span.end.into_usize(), &e.to_string())
        }
        _ => Problems::of_file("rune", &files[0].name, f.to_string()),
    });
    let mut told = Problems::default();
    all.take(5).for_each(|p| told.append(&p));
    told
}

impl File {
    /// `message` about the piece `span` of the compiled code, at the place in the file that's from.
    fn report(&self, code: &'static str, span: Range<usize>, message: &str) -> Problems {
        let span = self.compiled.place(span);
        let written = self.text.get(span.clone()).unwrap_or_default();
        let message = plain(message, written);
        report(code, &self.name, &self.text, span, message, None)
    }
}
