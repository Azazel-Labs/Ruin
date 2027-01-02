use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime};

use ruin::bind::ComponentLibrary;
use ruin::reconcile::Reconciler;
use ruin::{Change, Diagnostic, Document, EditError, Event, FocusFrom, NodeId, Severity, Sources, User};
use rune::{ToValue, Value};

use super::app::{App, open_page};
use super::events::{self, Happening, Sent};
use super::files::changed_at;
use super::hooks::is_same;
use super::node::Node;
use super::program::Program;
use super::report::Problems;
use super::tell::Told;
use super::tree::Tree;
use super::value::{component_value, value};

/// How often the files are looked at for a change.
const LOOK: Duration = Duration::from_millis(250);
/// How often a page is built again at once for a state that an effect changed. More is most likely without an end.
const AGAIN: usize = 25;
/// The id of what shows mistakes over the page.
const OVERLAY: &str = "ruin-rnx-problems";
const OVERLAY_STYLE: &str = "position: fixed; left: 0; right: 0; bottom: 0; max-height: 50vh; overflow: auto; \
    padding: 12px 16px; background: #2a0f12; color: #ffd7d2; border-top: 3px solid #e5484d; \
    font: 13px/1.5 monospace; white-space: pre-wrap; z-index: 2147483647";

/// Files that were read, and when each was changed.
type Watched = Vec<(PathBuf, Option<SystemTime>)>;

/// An [`App`] in a page. [`Ui::frame`] runs it.
pub struct Ui {
    app: App,
    root: NodeId,
    program: Option<Rc<Program>>,
    /// The `.rnx` files read last, also those of a version that doesn't compile, and the page's.
    watched: Watched,
    page: Watched,
    looked: Instant,
    reconciler: Reconciler,
    components: ComponentLibrary,
    tree: Tree,
    /// The elements that have handlers.
    nodes: HashMap<NodeId, Rc<Node>>,
    autofocused: HashSet<NodeId>,
    overlay: Option<NodeId>,
    /// Why the page's own HTML isn't what's in its file.
    rejected: Option<Problems>,
    /// What's wrong with the files, while the page is what they last did right.
    broken: Option<Problems>,
    /// What went wrong in a handler. The next one that goes well clears it.
    failed: Option<Problems>,
    warnings: Problems,
    problems: Problems,
    /// All of them as text.
    told: String,
    stale: bool,
    /// Effects wait until the page is the one that's shown.
    waits: bool,
}

impl Ui {
    pub(super) fn new(app: App, doc: &mut Document, root: NodeId) -> Ui {
        let mut ui = Ui::start(app, doc, root, Tree::default());
        ui.settle(doc);
        ui
    }

    /// The element of a page of its own that the app goes in.
    pub(super) fn place(doc: &Document) -> NodeId {
        let root = doc.element_by_id("app").or_else(|| doc.body());
        root.unwrap_or_else(|| doc.tree().root())
    }

    /// All but the effects, and what they lead to.
    fn start(app: App, doc: &mut Document, root: NodeId, tree: Tree) -> Ui {
        doc.set_event_log(true);
        let (components, broken) = match ComponentLibrary::new(doc, doc.tree().root()) {
            Ok(components) => (components, None),
            Err(errors) => {
                let mut all = Problems::default();
                let page = app.page.as_deref().unwrap_or(app.files.main()).display().to_string();
                for e in errors {
                    all.append(&Problems::of_file("component", &page.replace('\\', "/"), e.to_string()));
                }
                (ComponentLibrary::default(), Some(all))
            }
        };
        let works = broken.is_none();
        let mut ui = Ui {
            page: page_files(&app, doc),
            app,
            root,
            program: None,
            watched: vec![],
            looked: Instant::now(),
            reconciler: Reconciler::new(root),
            components,
            tree,
            nodes: HashMap::new(),
            autofocused: HashSet::new(),
            overlay: None,
            rejected: None,
            broken,
            failed: None,
            warnings: Problems::default(),
            problems: Problems::default(),
            told: String::new(),
            stale: false,
            waits: true,
        };
        if works {
            ui.reload(doc);
            ui.build(doc);
        }
        ui.report(doc);
        ui
    }

    /// The page is what's shown from here on: effects run.
    fn settle(&mut self, doc: &mut Document) {
        self.waits = false;
        self.stale |= self.program.is_some();
        self.build(doc);
        self.report(doc);
    }

    /// A frame of the app: what the user did since the last goes to its handlers, files that were saved are read again, and
    /// the page follows.
    pub fn frame(&mut self, doc: &mut Document) {
        let events = doc.events().to_vec();
        self.handle(doc, &events);
        if self.looked.elapsed() >= LOOK {
            self.reload_if_changed(doc);
            self.looked = Instant::now();
        }
        self.update(doc);
    }

    /// Everything that's wrong now, as text for a terminal, and empty when nothing is: mistakes in the files, in a handler,
    /// and, of a page that [`App::open`] opened, what Ruin has to say of it.
    pub fn problems(&self) -> &str {
        &self.told
    }

    /// What [`Ui::problems`] says, one by one, with their places in [`Ui::sources`]: for an editor, or a tool.
    /// [`render_json`](ruin::dom::diag::render_json) makes JSON of them.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.problems.list
    }

    /// The files that [`Ui::diagnostics`] are in.
    pub fn sources(&self) -> &Sources {
        &self.problems.sources
    }

    /// Something that the app gave its page changed, so the page may have to. It does in the next [`Ui::update`] or
    /// [`Ui::frame`].
    pub fn refresh(&mut self) {
        self.stale = true;
    }

    /// Gives `App` another `name` than [`App::prop`] did. The same text, number or `bool` as it has is no change.
    ///
    /// # Panics
    ///
    /// When Rune has no memory for it.
    pub fn set_prop(&mut self, name: &str, given: impl ToValue) -> Change {
        let given = value(given);
        match self.app.props.iter_mut().find(|(n, _)| n == name) {
            Some((_, had)) if is_same(had, &given) => return Change::Unchanged,
            Some((_, had)) => *had = given,
            None => self.app.props.push((name.to_owned(), given)),
        }
        self.stale = true;
        Change::Changed
    }

    /// Reads the files again if one was saved since, which [`Ui::frame`] does by itself. What the page remembers stays, and
    /// with a mistake in them so does the page.
    pub fn reload_if_changed(&mut self, doc: &mut Document) {
        let changed = |(path, was): &(PathBuf, Option<SystemTime>)| changed_at(path) != *was;
        let code = self.watched.iter().any(changed);
        if self.page.iter().any(changed) || (code && self.rejected.is_some()) {
            if let Err(reason) = self.reload_page(doc) {
                self.rejected = Some(reason);
                self.report(doc);
            }
        } else if code {
            self.reload(doc);
            self.report(doc);
        }
    }

    /// A new document has definitions and elements of its own, so the whole page is built in one before the one that's shown
    /// goes.
    fn reload_page(&mut self, doc: &mut Document) -> Result<(), Problems> {
        let path = self.app.page.clone().expect("only a page's own files are watched");
        self.page = page_files(&self.app, doc);
        let mut page = open_page(Some(&path)).map_err(|e| {
            let name = path.display().to_string().replace('\\', "/");
            Problems::of_file("page", &name, e.to_string())
        })?;
        self.page = page_files(&self.app, &page);
        let root = Ui::place(&page);
        let mut next = Ui::start(self.app.clone(), &mut page, root, self.tree.clone());
        if next.broken.is_some() {
            if !next.watched.is_empty() {
                self.watched = next.watched;
            }
            return Err(next.problems);
        }
        doc.replace_page(*page);
        next.settle(doc);
        *self = next;
        Ok(())
    }

    /// Gives `events` to the handlers they're for, and the animations and transitions of the page's last update.
    /// [`Ui::frame`] does it with the page's own.
    pub fn handle(&mut self, doc: &Document, events: &[Event]) {
        for event in events {
            let actions = self
                .components
                .take_events_with_payload(doc, std::slice::from_ref(event));
            // An HTML component's own are for who shows it: they're called with what it sends, and nothing around hears.
            let edits = self.components.take_edits().into_iter();
            let edits = edits.map(|(host, name, v)| {
                let edit = Happening::new("edit", vec![("value", component_value(v))], event.mods);
                (host, format!("bind:{name}"), value(edit))
            });
            let actions = actions.into_iter().map(|(action, payload)| {
                let given = payload.map_or_else(|| value(()), component_value);
                (action.host, format!("on:{}", action.name), given)
            });
            for (host, name, given) in edits.chain(actions).collect::<Vec<_>>() {
                self.call(host, &name, &given);
            }
            if let Some(sent) = events::of(doc, event) {
                self.dispatch(doc, &sent);
            }
        }
        for sent in events::of_motion(doc) {
            self.dispatch(doc, &sent);
        }
    }

    fn dispatch(&mut self, doc: &Document, sent: &Sent) {
        let given = value(sent.happening.clone());
        let mut at = Some(sent.node);
        while let Some(node) = at {
            self.call(node, &sent.name, &given);
            if !sent.bubbles || sent.happening.is_stopped() {
                return;
            }
            at = doc.tree().get(node).and_then(|n| n.parent());
        }
    }

    /// Calls the handler that `node` has for `name`, if it has one.
    fn call(&mut self, node: NodeId, name: &str, given: &Value) {
        let Some(n) = self.nodes.get(&node).cloned() else {
            return;
        };
        let Some((_, handler)) = n.handlers.iter().find(|(n, _)| **n == *name) else {
            return;
        };
        let Some(program) = &self.program else { return };
        self.failed = self.tree.takes.run(program, &n.site, handler, Some(given)).err();
        self.stale = true;
    }

    /// Builds the page again if something may have changed since it was.
    pub fn update(&mut self, doc: &mut Document) {
        if self.stale || self.tree.changed.get() {
            self.stale = true;
            self.build(doc);
            self.report(doc);
        }
    }

    fn build(&mut self, doc: &mut Document) {
        let mut left = AGAIN;
        while std::mem::take(&mut self.stale) {
            self.tree.changed.set(false);
            let Some(program) = self.program.clone() else { return };
            let built = match self.tree.build(&program, &self.app.props) {
                Ok(built) => built,
                Err(e) => {
                    self.broken = Some(e);
                    return;
                }
            };
            self.broken = None;
            let told = self.tell(doc, &program, &built.page);
            self.warnings.append(&built.warnings);
            if let Err(e) = told {
                self.broken = Some(program.at("page", &program.main, e.to_string()));
            }
            let (ends, due) = self.tree.accept(built);
            if self.waits {
                return;
            }
            for (site, end) in ends {
                let ended = self.tree.takes.run(&program, &site, &end, None);
                self.failed = ended.err().or(self.failed.take());
            }
            for id in due {
                let ran = self.tree.run_effects(&program, id);
                self.failed = ran.err().or(self.failed.take());
            }
            self.stale = self.tree.changed.get();
            left -= 1;
            if self.stale && left == 0 {
                self.stale = false;
                self.tree.changed.set(false);
                let message = format!(
                    "after {AGAIN} times, an effect still changes a state each time the page is built: give `use_effect` a \
                     list of what it depends on, such as `[]` for once"
                );
                self.failed = Some(program.at("effect", &program.main, message));
            }
        }
    }

    fn tell(&mut self, doc: &mut Document, program: &Program, page: &[super::tree::Shown]) -> Result<(), EditError> {
        let known = std::mem::take(&mut self.autofocused);
        let mut told = Told::default();
        self.reconciler.begin(doc)?;
        let result = told.tell_all(doc, &mut self.reconciler, &mut self.components, page);
        self.reconciler.end(doc);
        self.components.finish(doc);
        self.nodes = told.nodes;
        self.warnings = Problems::default();
        let mut errors = Problems::default();
        for wrong in told.wrong {
            let at = program.at(wrong.code, &wrong.site, wrong.message);
            match wrong.severity {
                Severity::Error => errors.append(&at),
                Severity::Warning => self.warnings.append(&at.into_warnings()),
            }
        }
        for (r, node) in told.refs {
            r.is_of(node);
        }
        // As browsers do for a page, but for each element that's new.
        let new = told.autofocused.iter().find(|n| !known.contains(n)).copied();
        self.autofocused = told.autofocused;
        if new.is_some() {
            doc.focus(User::FIRST, new, FocusFrom::Script);
        }
        result?;
        if !errors.is_empty() {
            self.broken = Some(errors);
        }
        Ok(())
    }

    fn reload(&mut self, doc: &mut Document) {
        let mut read = vec![];
        let program = Program::load(&self.app.files, &mut read, &self.app.modules, &self.components, doc);
        self.watched = read
            .iter()
            .filter_map(|p| self.app.files.on_disk(p))
            .map(seen)
            .collect();
        self.failed = None;
        let program = match program {
            Ok(program) => program,
            Err(e) => {
                // The last version goes on until it's saved again.
                self.broken = Some(e);
                return;
            }
        };
        let was = self.program.iter().flat_map(|p| &p.files).map(|f| f.name.clone());
        for name in was.collect::<Vec<_>>() {
            if program.file(&name).is_none() {
                doc.set_stylesheet(&name, "");
            }
        }
        for file in &program.files {
            doc.set_stylesheet(&file.name, &file.compiled.css);
            doc.set_source_text(&file.name, &file.text);
        }
        self.program = Some(Rc::new(program));
        self.tree.reloaded();
        self.stale = true;
    }

    /// Brings [`Ui::problems`] up to date, and what shows them.
    fn report(&mut self, doc: &mut Document) {
        let ruins = self.reconciler.diagnostics().to_vec();
        let mut pages = doc.diagnostics();
        if self.app.page.is_none() {
            // Another page's own are for who made that, but for what's in the `<style>` of our files.
            let files = self.program.iter().flat_map(|p| &p.files).map(|f| &*f.name);
            let files: HashSet<&str> = files.collect();
            pages.retain(|d| files.contains(&*doc.sources().get(d.source).name));
        }
        let mut all = Problems::default();
        let parts = [&self.rejected, &self.broken, &self.failed];
        parts.into_iter().flatten().for_each(|p| all.append(p));
        all.append(&self.warnings);
        all.add(&pages, doc.sources());
        all.add(&ruins, doc.sources());
        let told = all.text();
        if told == self.told {
            return;
        }
        self.told = told;
        self.problems = all;
        if let Some(old) = self.overlay.take() {
            let _ = doc.remove(old);
        }
        if self.app.overlay && !self.problems.is_empty() {
            self.overlay = self.show_problems(doc).ok();
        }
    }

    fn show_problems(&self, doc: &mut Document) -> Result<NodeId, EditError> {
        let body = doc.body().unwrap_or_else(|| doc.tree().root());
        let attrs = [("id", OVERLAY), ("role", "alert"), ("style", OVERLAY_STYLE)];
        let node = doc.create_element(body, None, "div", &attrs)?;
        doc.create_text(node, None, &self.told)?;
        Ok(node)
    }

    /// Takes the app out of the page: what its effects began is ended, and its elements go.
    pub fn unmount(mut self, doc: &mut Document) {
        if let Some(program) = &self.program {
            let _ = self.tree.end(program);
            for file in &program.files {
                doc.set_stylesheet(&file.name, "");
            }
        }
        self.reconciler.clear(doc);
        if let Some(overlay) = self.overlay {
            let _ = doc.remove(overlay);
        }
    }

    /// The element that the app is in.
    pub fn root(&self) -> NodeId {
        self.root
    }
}

fn seen(path: PathBuf) -> (PathBuf, Option<SystemTime>) {
    let time = changed_at(&path);
    (path, time)
}

/// The files of the page that [`App::open`] opened.
fn page_files(app: &App, doc: &Document) -> Watched {
    let page = app.page.iter().cloned();
    let linked = app.page.iter().flat_map(|_| doc.linked_files().iter().cloned());
    page.chain(linked).map(seen).collect()
}
