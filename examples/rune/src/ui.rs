//! A UI written in Rune: reads its files, runs them, tells Ruin what they made, and gives the player's clicks and typing
//! back to them. Nothing in here knows the game, so it can be copied into another as it is.
//!
//! The main file has two functions. `state()` makes what the UI remembers for itself: the screen that's open, what's
//! typed in a search box. `view(game, ui)` is given the game and that state, and returns the page. It runs again
//! whenever something may have changed, and [`Reconciler`] changes only what's different.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use ruin::bind::{ComponentInfo, ComponentLibrary, Data, Model};
use ruin::document::AnimationEventKind;
use ruin::dom::diag::render_text;
use ruin::reconcile::{Element, Reconciler};
use ruin::{Diagnostic, Document, Event, EventKind, FocusFrom, NodeId, Sources, Span};
use rune::ast::Spanned;
use rune::compile::{self, SourceLoader};
use rune::diagnostics::{Diagnostic as RuneDiagnostic, FatalDiagnosticKind};
use rune::runtime::{Function, Object, RuntimeContext, Unit, VmError, VmResult, budget};
use rune::{Any, Context, ContextError, Diagnostics, Item, Module, Source, Value, Vm};

use crate::markup::{self, Compiled, Site};

/// How many of its instructions Rune may run in a go, so that a loop without an end is an error and not a game that
/// hangs. A screen of the sample takes some thousands.
const PATIENCE: usize = 5_000_000;
/// How often the files are looked at for a change.
const LOOK: Duration = Duration::from_millis(250);

pub struct Ui {
    main: PathBuf,
    /// The types that the game has for Rune.
    game_types: fn() -> Result<Module, ContextError>,
    game: Value,
    state: Option<Value>,
    program: Option<Program>,
    /// The files read last, and when each was changed: also those of a version that doesn't compile.
    watched: Vec<(PathBuf, Option<SystemTime>)>,
    html: Vec<(PathBuf, Option<SystemTime>)>,
    rejected: Option<String>,
    looked: Instant,
    reconciler: Reconciler,
    components: ComponentLibrary,
    /// The elements that have handlers, or a value that's the UI's to say.
    nodes: HashMap<NodeId, Rc<Node>>,
    autofocused: HashSet<NodeId>,
    panel: NodeId,
    /// What's wrong with the files, while the page is what they last did right.
    broken: Option<String>,
    /// What went wrong in a handler. The next one that goes well clears it.
    failed: Option<String>,
    problems: String,
    warnings: String,
    stale: bool,
}

impl Ui {
    /// The UI of `main` and the files it has as modules, in a page with #ui and #problems.
    pub fn open(
        doc: &mut Document,
        main: impl Into<PathBuf>,
        game: Value,
        game_types: fn() -> Result<Module, ContextError>,
    ) -> Ui {
        Self::start(doc, main.into(), game, game_types, None)
    }

    fn start(
        doc: &mut Document,
        main: PathBuf,
        game: Value,
        game_types: fn() -> Result<Module, ContextError>,
        state: Option<Value>,
    ) -> Ui {
        doc.set_event_log(true);
        let of = |id| doc.element_by_id(id).expect("the page needs #ui and #problems");
        let components = ComponentLibrary::new(doc, doc.tree().root());
        let mut ui = Ui {
            html: watch_page(&main, doc),
            rejected: None,
            main,
            game_types,
            game,
            state,
            program: None,
            watched: vec![],
            looked: Instant::now(),
            reconciler: Reconciler::new(of("ui")),
            components: ComponentLibrary::default(),
            nodes: HashMap::new(),
            autofocused: HashSet::new(),
            panel: of("problems"),
            broken: None,
            failed: None,
            problems: String::new(),
            warnings: String::new(),
            stale: true,
        };
        match components {
            Ok(components) => ui.components = components,
            Err(errors) => {
                ui.broken = Some(errors.into_iter().map(|e| format!("error: {e}\n")).collect());
                ui.stale = false;
                ui.report(doc);
                return ui;
            }
        }
        ui.reload(doc);
        ui.build(doc);
        ui
    }

    /// A frame of the UI: what the player did since the last goes to the code, files that were saved are read again,
    /// and the page follows.
    pub fn frame(&mut self, doc: &mut Document) {
        let events = doc.events().to_vec();
        self.handle(doc, &events);
        if self.looked.elapsed() >= LOOK {
            self.reload_if_changed(doc);
            self.looked = Instant::now();
        }
        self.build(doc);
    }

    /// Everything that's wrong now, as text for a terminal: empty when nothing is. It's also in the panel.
    pub fn problems(&self) -> &str {
        &self.problems
    }

    /// The game changed, so the page may have to.
    pub fn refresh(&mut self) {
        self.stale = true;
    }

    /// Reads the files again if any was saved since. The game goes on, and so does the UI's state. With a mistake in
    /// them the page stays as it is.
    pub fn reload_if_changed(&mut self, doc: &mut Document) {
        let changed = |(path, was): &(PathBuf, Option<SystemTime>)| changed_at(path) != *was;
        let code = self.watched.iter().any(changed);
        if self.html.iter().any(changed) || (code && self.rejected.is_some()) {
            if let Err(reason) = self.reload_page(doc) {
                self.rejected = Some(reason);
                self.report(doc);
            }
        } else if code {
            self.reload(doc);
        }
    }

    // A new document owns new definitions, programs and node handles. Validate
    // the whole view before replacing any of the running page's bindings.
    fn reload_page(&mut self, doc: &mut Document) -> Result<(), String> {
        let path = self.main.with_file_name("page.html");
        let mut page = Document::open(&path).map_err(|e| {
            self.html = watch_page(&self.main, doc);
            format!("{}: error[page]: {e}\n", path.display())
        })?;
        self.html = watch_page(&self.main, &page);
        if page.element_by_id("ui").is_none() || page.element_by_id("problems").is_none() {
            return Err(format!(
                "{}: error[page]: the page needs #ui and #problems\n",
                path.display()
            ));
        }
        let candidate = Self::start(
            &mut page,
            self.main.clone(),
            self.game.clone(),
            self.game_types,
            self.state.clone(),
        );
        if candidate.problems != candidate.warnings {
            if !candidate.watched.is_empty() {
                self.watched = candidate.watched;
            }
            return Err(candidate.problems);
        }
        doc.replace_page(page);
        *self = candidate;
        Ok(())
    }

    /// Gives `events`, and the animations that ended in the page's last update, to the handlers they're for.
    pub fn handle(&mut self, doc: &Document, events: &[Event]) {
        for event in events {
            let actions = self
                .components
                .take_events_with_payload(doc, std::slice::from_ref(event));
            for (host, name, value) in self.components.take_edits() {
                self.dispatch(doc, host, &format!("bind:{name}"), Some(component_value(value)), false);
            }
            for (action, payload) in actions {
                self.dispatch(
                    doc,
                    action.host,
                    &format!("on:{}", action.name),
                    payload.map(component_value),
                    false,
                );
            }
            let (name, given) = match event.kind {
                EventKind::Activated => ("onclick", None),
                EventKind::Edited => ("oninput", Some(value_of(doc, event.node))),
                EventKind::Submitted => ("onsubmit", Some(value_of(doc, event.node))),
                EventKind::Focused => ("onfocus", None),
                EventKind::Close => ("onclose", Some(text_value(doc.dialog_return_value(event.node)))),
                _ => continue,
            };
            self.dispatch(doc, event.node, name, given, true);
        }
        for event in doc
            .animation_events()
            .iter()
            .filter(|e| e.kind == AnimationEventKind::End)
        {
            self.dispatch(doc, event.node, "onanimationend", None, true);
        }
    }

    // A template action belongs to its host. Ordinary input can bubble up to a parent.
    fn dispatch(&mut self, doc: &Document, node: NodeId, name: &str, given: Option<Value>, bubble: bool) {
        let mut at = Some(node);
        while let Some(node) = at {
            if let Some(n) = self.nodes.get(&node)
                && let Some((_, handler)) = n.handlers.iter().find(|(i, _)| n.site.given[*i] == name)
            {
                self.failed = self.call(&n.site, handler, given).err();
                self.stale = true;
                break;
            }
            if !bubble {
                break;
            }
            at = doc.tree().get(node).and_then(|n| n.parent());
        }
    }

    fn call(&self, site: &Site, handler: &Value, given: Option<Value>) -> Result<(), String> {
        let run = || {
            let f = handler.borrow_ref::<Function>().map_err(VmError::from)?;
            f.call::<Value>(given.into_iter().collect::<Vec<_>>()).into_result()
        };
        let returned = budget::with(PATIENCE, run).call().map_err(|e| match &self.program {
            Some(program) => program.explain(&e, site),
            None => e.to_string(),
        })?;
        // `|| game.buy(id)` returns what the game said to it.
        let Ok(result) = returned.borrow_ref::<Result<Value, Value>>() else {
            return Ok(());
        };
        let Err(why) = &*result else { return Ok(()) };
        let why = text_of(why).unwrap_or_else(|| type_name(why));
        let message = format!("a handler of this `<{}>` returned an error: {why}", site.tag);
        let text = self.program.as_ref().and_then(|p| p.text(&site.file));
        Err(at_site("unhandled-error", site, text.unwrap_or_default(), message))
    }

    /// Runs `view` if something may have changed since, and brings the page up to date.
    pub fn build(&mut self, doc: &mut Document) {
        if !std::mem::take(&mut self.stale) {
            return;
        }
        if let Some(program) = &self.program {
            let state = self
                .state
                .clone()
                .unwrap_or_else(|| rune::to_value(()).expect("a unit is a value"));
            match program.call("page", (self.game.clone(), state)) {
                Ok(page) => {
                    self.broken = None;
                    let page = page.borrow_ref::<Made>().expect("`page` returns one").0.clone();
                    if let Err(e) = self.tell(doc, &page) {
                        self.broken = Some(format!("error: {e}\n"));
                    }
                }
                Err(e) => self.broken = Some(e),
            }
        }
        self.report(doc);
    }

    /// Tells Ruin the whole page. Nothing of Rune's runs here, so it can't fail halfway for a mistake in a file.
    fn tell(&mut self, doc: &mut Document, page: &[Child]) -> Result<(), ruin::EditError> {
        self.nodes.clear();
        let known = std::mem::take(&mut self.autofocused);
        self.reconciler.begin(doc)?;
        let mut build = Build {
            nodes: &mut self.nodes,
            autofocused: &mut self.autofocused,
            errors: String::new(),
            warnings: String::new(),
            warned: HashSet::new(),
        };
        build.tell_all(doc, &mut self.reconciler, &mut self.components, page)?;
        self.reconciler.end(doc);
        self.components.finish(doc);
        self.warnings = build.warnings;
        if !build.errors.is_empty() {
            self.broken = Some(build.errors);
        }
        // As browsers do for a page, but for each element that's new.
        let new = self.autofocused.iter().find(|n| !known.contains(n)).copied();
        if new.is_some() {
            doc.focus(ruin::User::FIRST, new, FocusFrom::Script);
        }
        Ok(())
    }

    fn reload(&mut self, doc: &mut Document) {
        let mut files = Files::new(&self.main);
        let program = Program::load(&mut files, self.game_types, &self.components, doc);
        self.watched = files.read.iter().map(|p| (p.clone(), changed_at(p))).collect();
        self.stale = true;
        self.failed = None;
        let program = match program {
            Ok(program) => program,
            Err(e) => {
                self.broken = Some(e);
                // Nothing runs until it's saved again, but the panel says why.
                self.stale = false;
                self.report(doc);
                return;
            }
        };
        match program.call("state", ()) {
            Ok(new) => self.state = Some(self.state.take().map_or(new.clone(), |old| kept(old, &new))),
            Err(e) => {
                self.broken = Some(e);
                self.stale = false;
                self.report(doc);
                return;
            }
        }
        let was = self.program.iter().flat_map(|p| &p.files).map(|f| f.name.clone());
        for name in was.collect::<Vec<_>>() {
            if !program.files.iter().any(|f| f.name == name) {
                doc.set_stylesheet(&name, "");
            }
        }
        for file in &program.files {
            doc.set_stylesheet(&file.name, &file.compiled.css);
            doc.set_source_text(&file.name, &file.text);
        }
        self.program = Some(program);
    }

    /// Brings [`Ui::problems`] and the panel up to date: mistakes in the code, and what Ruin has to say of the page.
    fn report(&mut self, doc: &mut Document) {
        let ruins = doc.render_diagnostics(&[doc.diagnostics(), self.reconciler.diagnostics().to_vec()].concat());
        let all = [
            self.rejected.as_deref(),
            self.broken.as_deref(),
            self.failed.as_deref(),
            Some(&*self.warnings),
            Some(&*ruins),
        ];
        let all = all.into_iter().flatten().collect::<Vec<_>>().concat();
        if all != self.problems {
            doc.set_attr(self.panel, "hidden", all.is_empty().then_some(""));
            for old in doc.tree().children(self.panel).collect::<Vec<_>>() {
                let _ = doc.remove(old);
            }
            let _ = doc.create_text(self.panel, None, &all);
            self.problems = all;
        }
    }
}

// The same builder writes the whole page and the caller's children in each live slot.
struct Build<'a> {
    nodes: &'a mut HashMap<NodeId, Rc<Node>>,
    autofocused: &'a mut HashSet<NodeId>,
    errors: String,
    warnings: String,
    warned: HashSet<(String, u32, u32, String)>,
}

impl Build<'_> {
    fn tell_all<'a>(
        &mut self,
        doc: &mut Document,
        ui: &mut Reconciler,
        components: &mut ComponentLibrary,
        children: impl IntoIterator<Item = &'a Child>,
    ) -> Result<(), ruin::EditError> {
        for child in children {
            let node = match child {
                Child::Text(text) => {
                    ui.text(doc, text)?;
                    continue;
                }
                Child::Element(node) => node,
            };
            let site = &node.site;
            let fixed = site.fixed.iter().map(|(n, v)| (n.as_str(), v.as_str()));
            let given = node.attrs.iter().map(|(i, v)| (site.given[*i].as_str(), v.as_str()));
            let attrs: Vec<_> = fixed.chain(given).collect();
            let mut element = Element::new(&site.tag)
                .attrs(&attrs)
                .at(&site.file, site.line, site.column)
                .within(&site.function);
            if let Some(key) = &node.key {
                element = element.key(key);
            }
            let id = ui.open(doc, &element)?;
            if site.template {
                self.component(doc, components, id, node);
            } else {
                self.tell_all(doc, ui, components, &*node.children)?;
            }
            ui.close(doc);
            let attr = |name| attrs.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
            if attr("autofocus").is_some() {
                self.autofocused.insert(id);
            }
            // A field shows what the game says, and not what was typed or ticked since.
            if let Some(value) = attr("value")
                && doc.value(id).is_some_and(|v| v != value)
            {
                doc.set_value(id, value);
            }
            if site.given.iter().any(|n| n == "checked") {
                doc.set_checked(id, attr("checked").is_some());
            }
            if !node.handlers.is_empty() {
                self.nodes.insert(id, node.clone());
            }
        }
        Ok(())
    }

    fn component(&mut self, doc: &mut Document, library: &mut ComponentLibrary, host: NodeId, node: &Node) {
        let site = &node.site;
        let fixed = site
            .fixed
            .iter()
            .filter(|(n, _)| is_input(n))
            .map(|(n, v)| (n.as_str(), Data::from(v.as_str())));
        let given = node.inputs.iter().map(|(i, v)| (site.given[*i].as_str(), v.clone()));
        let inputs = fixed.chain(given).collect::<Vec<_>>();
        let mut slots = vec![];
        for child in node.children.iter() {
            let name = child.slot();
            if !slots.contains(&name) {
                slots.push(name);
            }
        }
        let result = library.show_with(doc, host, &inputs, &slots, |library, doc, name, out| {
            self.tell_all(
                doc,
                out,
                library,
                node.children.iter().filter(|child| child.slot() == name),
            )
        });
        if let Err(errors) = result {
            for error in errors {
                self.errors.push_str(&format!("error[component]: {error}\n"));
            }
            return;
        }
        // Rows from the same call site can each lack different fields.
        let mut warn = |kind: &str, name: &str, help: String| {
            if self
                .warned
                .insert((site.file.clone(), site.line, site.column, name.to_owned()))
            {
                self.warnings.push_str(&format!(
                    "{}:{}:{}: warning[missing-component-{kind}]: missing required {kind} `{name}` on `<{}>`. {help} or add a default with `??`.\n",
                    site.file, site.line, site.column, site.tag
                ));
            }
        };
        for name in library.missing_inputs(host) {
            warn("input", name, format!("Pass `{name}={{…}}`"));
        }
        for path in library.missing_fields(host) {
            warn("field", &path, format!("Supply `{path}`"));
        }
        for name in site.given.iter().filter_map(|n| n.strip_prefix("bind:")) {
            if !library.editable(host, name) {
                self.errors.push_str(&format!(
                    "{}:{}:{}: error[component]: `bind:{name}` needs an editable control in `<{}>`\n",
                    site.file, site.line, site.column, site.tag
                ));
            }
        }
    }
}

impl Child {
    fn slot(&self) -> &str {
        let Self::Element(n) = self else { return "" };
        n.site
            .fixed
            .iter()
            .find(|(name, _)| name == "slot")
            .map_or("", |(_, v)| v)
    }
}

// Check every call site, even one on a screen the player hasn't visited.
// Filled slots and the types of actual values are still checked at build time.
fn check_site(site: &Site, info: &ComponentInfo) -> Option<String> {
    for name in site.fixed.iter().map(|(n, _)| n).chain(&site.given) {
        if let Some(event) = name.strip_prefix("on:") {
            if !info.events.iter().any(|e| e == event) {
                return Some(format!(
                    "`<{}>` has no event `{event}`. {}",
                    site.tag,
                    available("events", &info.events)
                ));
            }
        } else if let Some(input) = name.strip_prefix("bind:") {
            if !info.editable.iter().any(|i| i == input) {
                return Some(format!(
                    "`{name}` needs an editable control in `<{}>`. {}",
                    site.tag,
                    available("editable inputs", &info.editable)
                ));
            }
        } else if name != "key" && !ruin::dom::markup::is_known_attribute(name) && !info.inputs.contains(name) {
            let hint = ruin::dom::diag::suggest(name, info.inputs.iter().map(String::as_str))
                .map_or_else(|| available("inputs", &info.inputs), |s| format!("Did you mean `{s}`?"));
            return Some(format!("unknown input `{name}` on `<{}>`. {hint}", site.tag));
        }
    }
    None
}

fn available(kind: &str, names: &[String]) -> String {
    if names.is_empty() {
        format!("This template has no {kind}.")
    } else {
        format!("Available {kind} include `{}`.", names.join("`, `"))
    }
}

fn is_input(name: &str) -> bool {
    Model::is_name(name) || !ruin::dom::markup::is_known_attribute(name)
}

/// `old` state with what's only in `new`: fields added to `state()` in a version of the files since.
fn kept(old: Value, new: &Value) -> Value {
    let (Ok(state), Ok(mut defaults)) = (old.borrow_ref::<Object>(), new.borrow_mut::<Object>()) else {
        return new.clone();
    };
    // Keep newly added defaults off the live state until this view succeeds.
    for (name, value) in state.iter() {
        let name = name.as_str().try_into().expect("there's memory for a name");
        defaults
            .insert(name, value.clone())
            .expect("there's memory for a field");
    }
    drop(defaults);
    new.clone()
}

fn watch_page(main: &Path, doc: &Document) -> Vec<(PathBuf, Option<SystemTime>)> {
    std::iter::once(main.with_file_name("page.html"))
        .chain(doc.linked_files().iter().cloned())
        .map(|p| {
            let time = changed_at(&p);
            (p, time)
        })
        .collect()
}

fn changed_at(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// What a control has: a checkbox `true` or `false`, a slider a number, and a field its text.
fn value_of(doc: &Document, node: NodeId) -> Value {
    if let Some(on) = doc.checked(node) {
        return rune::to_value(on).expect("a bool is a value");
    }
    let value = doc.value(node).unwrap_or_default();
    match value.parse::<f64>() {
        Ok(number) if doc.attr(node, "type") == Some("range") => rune::to_value(number).expect("a number is a value"),
        _ => text_value(value),
    }
}

fn text_value(text: &str) -> Value {
    rune::to_value(text.to_owned()).expect("a text is a value")
}

// ------------------------------------------------------------------------------------------------- what elements make

/// An element that the code made, with all of its values worked out.
pub struct Node {
    site: Arc<Site>,
    key: Option<String>,
    /// Each by its number in [`Site::given`].
    attrs: Vec<(usize, String)>,
    handlers: Vec<(usize, Value)>,
    inputs: Vec<(usize, Data)>,
    children: Rc<[Child]>,
}

#[derive(Clone)]
enum Child {
    Text(Rc<str>),
    Element(Rc<Node>),
}

/// What Rune has of an element: one, or several in a row.
#[derive(Any, Clone)]
#[rune(item = ::ruin, name = Element)]
struct Made(Rc<[Child]>);

/// `::ruin`, which compiled markup calls: see `markup.rs`.
fn elements(sites: Arc<OnceLock<Vec<Arc<Site>>>>) -> Result<Module, ContextError> {
    let mut m = Module::with_crate("ruin")?;
    m.ty::<Made>()?;
    let element = move |site: usize, given: Vec<Value>, children: Vec<Value>| -> VmResult<Made> {
        let site = &sites.get().expect("it runs only once it's compiled")[site];
        match Node::new(site.clone(), given, children) {
            Ok(n) => VmResult::Ok(Made([Child::Element(Rc::new(n))].into())),
            Err(e) => VmResult::Err(e),
        }
    };
    m.function("element", element).build()?;
    m.function("list", |children: Vec<Value>| -> VmResult<Made> {
        let mut out = vec![];
        for child in children {
            if let Err(e) = show(child, "the page", &mut out) {
                return VmResult::Err(e);
            }
        }
        VmResult::Ok(Made(out.into()))
    })
    .build()?;
    // A component's element with the key the component was given.
    m.function("keyed", |key: Value, made: Value| -> VmResult<Value> {
        let Some(key) = text_of(&key) else {
            return VmResult::panic(format!("{} can't be a key", type_name(&key)));
        };
        let keyed = match made.borrow_ref::<Made>() {
            Ok(m) => match &*m.0 {
                [Child::Element(n)] => {
                    let n = Node {
                        site: n.site.clone(),
                        key: Some(key),
                        attrs: n.attrs.clone(),
                        inputs: n.inputs.clone(),
                        handlers: n.handlers.clone(),
                        children: n.children.clone(),
                    };
                    Some(Made([Child::Element(Rc::new(n))].into()))
                }
                _ => None,
            },
            Err(_) => None,
        };
        match keyed {
            Some(keyed) => VmResult::Ok(rune::to_value(keyed).expect("an element is a value")),
            None => VmResult::Ok(made),
        }
    })
    .build()?;
    Ok(m)
}

impl Node {
    fn new(site: Arc<Site>, given: Vec<Value>, children: Vec<Value>) -> Result<Node, VmError> {
        let mut node = Node {
            key: None,
            attrs: vec![],
            inputs: vec![],
            handlers: vec![],
            children: Rc::new([]),
            site: site.clone(),
        };
        for (i, (name, value)) in site.given.iter().zip(given).enumerate() {
            let wrong = |v: &Value, what| Err(VmError::panic(format!("`{name}` is {what}, and not {}", type_name(v))));
            if site.key == Some(i) {
                match text_of(&value) {
                    Some(key) => node.key = Some(key),
                    None => return wrong(&value, "a text or a number"),
                }
            } else if markup::HANDLERS.contains(&name.as_str()) || name.starts_with("on:") || name.starts_with("bind:")
            {
                if value.borrow_ref::<Function>().is_ok() {
                    node.handlers.push((i, value));
                } else if value.into_unit().is_err() {
                    return wrong(&value, "a function");
                }
            } else {
                if site.template && is_input(name) {
                    let Some(data) = component_data(&value, 0, &mut 65536) else {
                        return wrong(&value, "a component value, record or list");
                    };
                    let structured = matches!(data, Data::Map(_) | Data::List(_));
                    node.inputs.push((i, data));
                    if structured && !ruin::dom::markup::is_known_attribute(name) {
                        continue;
                    }
                }
                match attr_of(&value) {
                    Ok(Some(text)) => node.attrs.push((i, text)),
                    Ok(None) => {}
                    Err(_) if site.template && is_input(name) => {}
                    Err(v) => return wrong(&v, "a text, a number, a bool or a list of them"),
                }
            }
        }
        let mut out = vec![];
        for child in children {
            show(child, &format!("`<{}>`", site.tag), &mut out)?;
        }
        node.children = out.into();
        Ok(node)
    }
}

fn component_value(data: Data) -> Value {
    match data {
        Data::Null => rune::to_value(()),
        Data::Bool(b) => rune::to_value(b),
        Data::Num(n) if n.fract() == 0.0 && n.abs() <= 9007199254740991.0 => rune::to_value(n as i64),
        Data::Num(n) => rune::to_value(n),
        Data::Str(s) => rune::to_value(s),
        Data::List(items) => rune::to_value(items.into_iter().map(component_value).collect::<Vec<_>>()),
        Data::Map(fields) => {
            let mut obj = Object::new();
            for (name, value) in fields {
                obj.insert(name.as_str().try_into().expect("a field name"), component_value(value))
                    .expect("a record field");
            }
            rune::to_value(obj)
        }
    }
    .expect("a component value")
}

// This conversion runs outside the VM's instruction counter. Limit the walk
// even for a cyclic object or many references to the same list.
fn component_data(value: &Value, depth: usize, left: &mut usize) -> Option<Data> {
    if depth >= 64 || *left == 0 {
        return None;
    }
    *left -= 1;
    if let Ok(text) = value.borrow_string_ref() {
        return Some(text.to_owned().into());
    }
    if let Ok(n) = value.as_integer::<i64>() {
        return Some((n as f64).into());
    }
    if let Ok(n) = rune::from_value::<f64>(value.clone()) {
        return Some(n.into());
    }
    if let Ok(b) = rune::from_value::<bool>(value.clone()) {
        return Some(b.into());
    }
    if value.into_unit().is_ok() {
        return Some(Data::Null);
    }
    if let Ok(option) = value.borrow_ref::<Option<Value>>() {
        return match &*option {
            Some(v) => component_data(v, depth + 1, left),
            None => Some(Data::Null),
        };
    }
    if let Ok(object) = value.borrow_ref::<Object>() {
        let mut fields = vec![];
        for (key, v) in object.iter() {
            fields.push((key.as_str().to_owned(), component_data(v, depth + 1, left)?));
        }
        return Some(Data::Map(fields));
    }
    if let Ok(list) = value.borrow_ref::<rune::runtime::Vec>() {
        let values = list
            .iter()
            .map(|v| component_data(v, depth + 1, left))
            .collect::<Option<Vec<_>>>()?;
        return Some(Data::List(values));
    }
    text_of(value).map(Data::from)
}

/// An attribute's value. `()`, `false` and `None` leave the attribute out, `true` is one without a value, and a list is
/// what's in it with spaces between, for `class={["boat", if out { "out" }]}`.
fn attr_of(value: &Value) -> Result<Option<String>, Value> {
    if let Some(text) = text_of(value) {
        return Ok(Some(text));
    }
    if value.into_unit().is_ok() {
        return Ok(None);
    }
    if let Ok(on) = rune::from_value::<bool>(value.clone()) {
        return Ok(on.then(String::new));
    }
    if let Ok(option) = value.borrow_ref::<Option<Value>>() {
        return match &*option {
            Some(v) => attr_of(v),
            None => Ok(None),
        };
    }
    if let Ok(list) = rune::from_value::<Vec<Value>>(value.clone()) {
        let mut words = vec![];
        for v in &list {
            words.extend(attr_of(v)?);
        }
        return Ok(Some(words.join(" ")));
    }
    Err(value.clone())
}

/// Adds what `value` shows in `place` to `out`: a text, a number, elements, or a list or an iterator of those. `()` and
/// `None` show nothing, so an `if` needs no `else`.
fn show(value: Value, place: &str, out: &mut Vec<Child>) -> Result<(), VmError> {
    if let Some(text) = text_of(&value) {
        // `{b.speed} knots` is one text, as a screen reader should say it.
        match out.last_mut() {
            Some(Child::Text(before)) => *before = format!("{before}{text}").into(),
            _ => out.push(Child::Text(text.into())),
        }
        return Ok(());
    }
    if value.into_unit().is_ok() {
        return Ok(());
    }
    if let Ok(made) = value.borrow_ref::<Made>() {
        out.extend(made.0.iter().cloned());
        return Ok(());
    }
    if let Ok(option) = value.borrow_ref::<Option<Value>>() {
        return match &*option {
            Some(v) => show(v.clone(), place, out),
            None => Ok(()),
        };
    }
    let name = type_name(&value);
    let is_object = value.borrow_ref::<Object>().is_ok();
    let mut list = rune::runtime::Vec::new();
    // What a lazy iterator still has to run, runs here.
    match list.extend(value).into_result() {
        Err(e) if e.to_string().contains("INTO_ITER") => {}
        Err(e) => return Err(e),
        Ok(()) if is_object => {}
        Ok(()) => return list.iter().try_for_each(|v| show(v.clone(), place, out)),
    }
    Err(VmError::panic(format!("{name} can't be shown in {place}")))
}

/// A text or a number as text.
fn text_of(value: &Value) -> Option<String> {
    if let Ok(text) = value.borrow_string_ref() {
        return Some(text.to_owned());
    }
    if let Ok(n) = value.as_integer::<i64>() {
        return Some(n.to_string());
    }
    if let Ok(n) = rune::from_value::<f64>(value.clone()) {
        return Some(n.to_string());
    }
    rune::from_value::<char>(value.clone()).ok().map(String::from)
}

/// `a Boat` or `an Object`, for a message.
fn type_name(value: &Value) -> String {
    with_article(&value.type_info().to_string())
}

/// The type at `path`, as [`type_name`] has it.
fn with_article(path: &str) -> String {
    let name = path.rsplit("::").next().unwrap_or(path);
    let article = if name.starts_with(['A', 'E', 'I', 'O', 'i']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {name}")
}

// ------------------------------------------------------------------------------------------------- files and their code

struct File {
    /// As it's shown: from the folder the UI's own is in.
    name: String,
    text: String,
    compiled: Compiled,
}

/// The files of a UI, as Rune asks for them.
struct Files {
    main: PathBuf,
    read: Vec<PathBuf>,
    files: Vec<File>,
    sites: Vec<Site>,
    /// What's wrong with the markup of one, or with reading it.
    wrong: Option<String>,
}

impl Files {
    fn new(main: &Path) -> Files {
        Files {
            main: main.to_owned(),
            read: vec![],
            files: vec![],
            sites: vec![],
            wrong: None,
        }
    }

    /// Reads file `path` and compiles its markup. In the main one goes the function that a build calls.
    fn source(&mut self, path: &Path) -> Result<Source, String> {
        self.read.push(path.to_owned());
        let folder = self.main.parent().and_then(Path::parent).unwrap_or(Path::new(""));
        let name = path
            .strip_prefix(folder)
            .unwrap_or(path)
            .display()
            .to_string()
            .replace('\\', "/");
        let text = std::fs::read_to_string(path).map_err(|e| format!("error: can't read {name}: {e}\n"))?;
        let mut compiled = markup::compile(&name, &text, &mut self.sites)
            .map_err(|m| report("markup", &name, &text, m.span, m.message, m.help))?;
        if self.files.is_empty() {
            compiled
                .code
                .push_str("\npub fn page(game, ui) { ::ruin::list([view(game, ui)]) }");
        }
        let source = Source::with_path(&name, &compiled.code, path).map_err(|e| e.to_string())?;
        self.files.push(File { name, text, compiled });
        Ok(source)
    }
}

impl SourceLoader for Files {
    /// `mod market;` is `market.rnx` beside the main file.
    fn load(&mut self, _: &rune::alloc::path::Path, item: &Item, at: &dyn Spanned) -> compile::Result<Source> {
        let name = item.to_string().replace("::", "/");
        let path = self.main.with_file_name(format!("{name}.rnx"));
        if !path.is_file() {
            self.read.push(path);
            return Err(compile::Error::msg(
                at,
                format!("there's no file `{name}.rnx` for this"),
            ));
        }
        self.source(&path).map_err(|e| {
            self.wrong.get_or_insert(e);
            compile::Error::msg(at, "it has a mistake")
        })
    }
}

/// A version of the files that compiled.
struct Program {
    runtime: Arc<RuntimeContext>,
    unit: Arc<Unit>,
    files: Vec<File>,
}

impl Program {
    fn load(
        files: &mut Files,
        game_types: fn() -> Result<Module, ContextError>,
        components: &ComponentLibrary,
        doc: &Document,
    ) -> Result<Program, String> {
        let sites = Arc::new(OnceLock::new());
        let context = || -> Result<Context, ContextError> {
            let mut context = Context::with_default_modules()?;
            context.install(elements(sites.clone())?)?;
            context.install(game_types()?)?;
            Ok(context)
        };
        let context = context().map_err(|e| format!("error: {e}\n"))?;
        let runtime = context.runtime().map_err(|e| format!("error: {e}\n"))?;
        let mut sources = rune::Sources::new();
        let main = files.source(&files.main.clone())?;
        sources.insert(main).map_err(|e| e.to_string())?;
        // Rune warns of an `if` without an `else` in a list, which is how a UI says "only then".
        let mut found = Diagnostics::without_warnings();
        let unit = rune::prepare(&mut sources)
            .with_context(&context)
            .with_diagnostics(&mut found)
            .with_source_loader(files)
            .build();
        if let Some(wrong) = files.wrong.take() {
            return Err(wrong);
        }
        let Ok(unit) = unit else {
            let fatal = found.diagnostics().iter().filter_map(|d| match d {
                RuneDiagnostic::Fatal(f) => Some(f),
                _ => None,
            });
            let all = fatal.map(|f| match f.kind() {
                FatalDiagnosticKind::CompileError(e) => {
                    let file = &files.files[f.source_id().into_index()];
                    let span = e.span();
                    file.report("rune", span.start.into_usize()..span.end.into_usize(), &e.to_string())
                }
                _ => format!("error: {f}\n"),
            });
            return Err(all.take(5).collect());
        };
        let mut interfaces = HashMap::new();
        for site in &mut files.sites {
            site.template = components.contains(&site.tag);
            let error =
                if !site.template && ruin::dom::markup::is_custom_element_name(&site.tag) && !doc.is_defined(&site.tag)
                {
                    Some(format!(
                        "unknown component `<{}>`: define it in the page or a linked component file",
                        site.tag
                    ))
                } else if !site.template && site.given.iter().any(|n| n.starts_with("bind:")) {
                    Some("only an HTML component accepts a two-way input".to_owned())
                } else if !site.template && site.given.iter().any(|n| n.starts_with("on:")) {
                    Some("only a component template can emit this event".to_owned())
                } else if site.given.iter().any(|n| n == "slot") {
                    Some("a slot assignment needs a fixed name".to_owned())
                } else if site.template {
                    let info = match interfaces.entry(site.tag.as_str()) {
                        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            let info = components.describe(doc, &site.tag).map_err(|errors| {
                                errors
                                    .into_iter()
                                    .map(|e| format!("error[component]: {e}\n"))
                                    .collect::<String>()
                            })?;
                            entry.insert(info)
                        }
                    };
                    check_site(site, info)
                } else {
                    None
                };
            if let Some(message) = error {
                let source = files.files.iter().find(|f| f.name == site.file).map_or("", |f| &f.text);
                return Err(at_site("component", site, source, message));
            }
        }
        let _ = sites.set(std::mem::take(&mut files.sites).into_iter().map(Arc::new).collect());
        Ok(Program {
            runtime: Arc::new(runtime),
            unit: Arc::new(unit),
            files: std::mem::take(&mut files.files),
        })
    }

    fn call(&self, function: &str, args: impl rune::runtime::GuardedArgs) -> Result<Value, String> {
        let mut vm = Vm::new(self.runtime.clone(), self.unit.clone());
        let result = budget::with(PATIENCE, || vm.call([function], args)).call();
        result.map_err(|e| match self.place(e.first_location().map_or(vm.ip(), |l| l.ip)) {
            Some((file, span)) => file.report("rune", span, &e.to_string()),
            None => format!("error: {}\n", plain(&e.to_string(), "")),
        })
    }

    /// Where the code is that instruction `ip` is of, as a span of what was compiled.
    fn place(&self, ip: usize) -> Option<(&File, Range<usize>)> {
        let inst = self.unit.debug_info()?.instruction_at(ip)?;
        let span = inst.span.start.into_usize()..inst.span.end.into_usize();
        Some((&self.files[inst.source_id.into_index()], span))
    }

    fn text(&self, name: &str) -> Option<&str> {
        self.files.iter().find(|f| f.name == name).map(|f| f.text.as_str())
    }

    /// What went wrong in a handler: where in the code, or when Rune can't tell, that element.
    fn explain(&self, e: &VmError, handler_of: &Site) -> String {
        let location = e.first_location().filter(|l| Arc::ptr_eq(&l.unit, &self.unit));
        match location.and_then(|l| self.place(l.ip)) {
            Some((file, span)) => file.report("rune", span, &e.to_string()),
            None => {
                let text = self.text(&handler_of.file).unwrap_or_default();
                at_site("rune", handler_of, text, plain(&e.to_string(), ""))
            }
        }
    }
}

impl File {
    /// `message` about the piece `span` of the compiled code, at the place in the file that's from.
    fn report(&self, code: &'static str, span: Range<usize>, message: &str) -> String {
        let span = self.compiled.place(span);
        let written = self.text.get(span.clone()).unwrap_or_default();
        report(
            code,
            &self.name,
            &self.text,
            span.clone(),
            plain(message, written),
            None,
        )
    }
}

/// What Rune says, about the code `written`, in words for who wrote it.
fn plain(message: &str, written: &str) -> String {
    let message = message.strip_prefix("Panicked: ").unwrap_or(message);
    if message.contains("reason `limited`") {
        return "this ran for too long: is there a loop that doesn't end?".into();
    }
    if message.starts_with("Missing index by static string") || message.starts_with("Field `") {
        // `boat.nmae`, of an object or a type of the game's
        if let Some((of, field)) = written.rsplit_once('.') {
            return format!("`{}` has no `{}`", of.trim(), field.trim());
        }
    }
    if message.starts_with("Missing instance function") {
        // `b.crew.lenght()`, whose last call is the one that's missing
        let of = with_article(message.rsplit('`').nth(1).unwrap_or_default());
        let mut depth = 0;
        let open = written.char_indices().rev().find(|&(_, c)| {
            depth += i32::from(c == ')') - i32::from(c == '(');
            c == '(' && depth == 0
        });
        if let Some((_, method)) = open.and_then(|(i, _)| written[..i].rsplit_once('.')) {
            return format!("{of} has no method `{}`", method.trim());
        }
    }
    message.to_owned()
}

/// A mistake as Ruin writes its own: where it is, what's wrong, and the line it's in.
fn report(
    code: &'static str,
    file: &str,
    text: &str,
    span: Range<usize>,
    message: String,
    help: Option<String>,
) -> String {
    let mut sources = Sources::default();
    let source = sources.add(file, text);
    // The rest of a long piece of code is on lines that aren't shown.
    let end = text[span.start..span.end.min(text.len())]
        .find('\n')
        .map_or(span.end, |i| span.start + i);
    let mut d = Diagnostic::error(code, source, Span::new(span.start, end), message);
    d.help = help;
    render_text(&[d], &sources)
}

/// A mistake at an element's tag.
fn at_site(code: &'static str, site: &Site, text: &str, message: String) -> String {
    let line: usize = text
        .split_inclusive('\n')
        .take(site.line as usize - 1)
        .map(str::len)
        .sum();
    let column: usize = text[line..]
        .chars()
        .take(site.column as usize - 1)
        .map(char::len_utf8)
        .sum();
    let start = line + column;
    report(code, &site.file, text, start..start + 1 + site.tag.len(), message, None)
}
