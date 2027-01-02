//! A front end supplies values, children and listeners directly. Only the
//! HTML definitions go through the markup compiler.
use ruin_css::sort::Sort as _;

use super::*;
use crate::reconcile::Reconciler;
use crate::{EditError, Event};

pub(super) const EMIT: &str = ":emit";

/// An `emit('name')` from a template, addressed to the front end's original element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComponentEvent {
    pub host: NodeId,
    pub name: String,
}

/// A template's inferred interface before mounting. Lists are sorted and unique.
/// These are possible uses, including conditional branches and slot fallbacks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentInfo {
    /// Names read from outside the component, excluding local loop names.
    pub inputs: Vec<String>,
    /// Inputs read at least once without a fallback.
    pub required: Vec<String>,
    /// Inputs for which every read supplies a fallback.
    pub optional: Vec<String>,
    /// Input names and the fallback expressions as written, including quotes.
    /// Different uses of a name can have different defaults.
    pub defaults: Vec<(String, String)>,
    /// Inputs used by controls that can write back.
    pub editable: Vec<String>,
    /// Slot names. The empty string denotes the default slot.
    pub slots: Vec<String>,
    /// Events exposed to callers, including those forwarded from other components.
    pub events: Vec<String>,
    /// Events that can carry a value.
    pub payloads: Vec<String>,
}

/// Named HTML templates and their live instances in one document. Enable `bind`.
/// Load linked component files before collecting the definitions. Leave those
/// definitions in the document while using the library.
///
/// ```
/// use ruin::bind::ComponentLibrary;
/// use ruin::Document;
///
/// let mut doc = Document::from_html("hud.html",
///     "<template name='health-bar'><b>{{hp}}%</b></template><body></body>");
/// let mut library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
/// let host = doc.create_element(doc.body().unwrap(), None, "health-bar", &[]).unwrap();
/// library.show(&mut doc, host, &[("hp", 75.into())]).unwrap();
/// library.show(&mut doc, host, &[("hp", 50.into())]).unwrap();
/// assert_eq!(doc.text_content(host), "50%");
/// ```
#[derive(Default)]
pub struct ComponentLibrary {
    definitions: Rc<HashMap<String, NodeId>>,
    plans: HashMap<Shape, Rc<Plan>>,
    mounted: HashMap<NodeId, Mounted>,
    events: Rc<RefCell<Vec<Emission>>>,
    edits: Vec<(NodeId, String, Data)>,
}

type Emission = (ComponentEvent, Option<Data>);

// Names, never values or host identities. Two equivalent calls may supply
// their inputs and slots in different orders.
#[derive(Hash, PartialEq, Eq)]
struct Shape {
    definition: NodeId,
    inputs: Vec<String>,
    slots: Vec<String>,
}

struct Plan {
    missing: Vec<String>,
    /// What components inside the template aren't given, each at its call there.
    missing_inside: Vec<(NodeId, String)>,
    program: Rc<Vec<Part>>,
    own: Option<Rc<Own>>,
    events: Vec<Rc<str>>,
    emits: HashSet<String>,
    editable: HashSet<String>,
    checks: Vec<(String, Used)>,
    targets: Vec<(String, Option<String>)>,
}

impl Plan {
    // A previous call's value is no guarantee about this call's type.
    fn validate(&self, doc: &Document, host: NodeId, inputs: &[(&str, Data)]) -> Result<(), Vec<BindError>> {
        for (name, path) in &self.targets {
            if let Some((_, value)) = inputs.iter().find(|(n, _)| n == name)
                && !value.writable(path.as_deref())
            {
                return Err(vec![BindError::at(
                    doc,
                    host,
                    format!("expected a writable field in `{name}`"),
                )]);
            }
        }
        for (name, usage) in &self.checks {
            let Some((_, value)) = inputs.iter().find(|(n, _)| n == name) else {
                continue;
            };
            let problem = match (usage, value) {
                (_, Data::Null) | (Used::List, Data::List(_)) | (Used::Field(_), Data::Map(_)) => continue,
                (Used::Field(f), Data::List(_)) if f == path::LENGTH => continue,
                (Used::List, _) => format!("`{name}` isn't a list"),
                _ => format!("`{name}` is a value, with no fields"),
            };
            return Err(vec![BindError::at(doc, host, problem)]);
        }
        Ok(())
    }
}

struct Mounted {
    binds: Bindings,
    model: Model,
    inputs: HashMap<String, Var<Data>>,
    slots: HashSet<String>,
    plan: Rc<Plan>,
    live: Rc<RefCell<live::Fragment>>,
}

impl ComponentLibrary {
    /// Indexes templates anywhere under `root`. Does not bind or change the surrounding page.
    pub fn new(doc: &Document, root: NodeId) -> Result<Self, Vec<BindError>> {
        if doc.tree().get(root).is_none() {
            return Err(vec![BindError::at(doc, root, "the component library root is gone")]);
        }
        let mut errors = vec![];
        let names = definitions(doc, root, &mut errors);
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self {
            definitions: Rc::new(names),
            ..Self::default()
        })
    }

    /// The component tags defined in this document, in alphabetical order.
    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<_> = self.definitions.keys().map(String::as_str).collect();
        names.order();
        names
    }

    /// Inspect a template without a host, application values, or running a handler.
    /// The compiler resolves loop variables and nested components just as it does
    /// for a real call. Keep the result for the lifetime of these definitions.
    ///
    /// ```
    /// use ruin::{Document, bind::ComponentLibrary};
    /// let doc = Document::from_html("ui.html",
    ///     "<template name='x-field'><slot></slot><input value='{{text}}'></template>");
    /// let library = ComponentLibrary::new(&doc, doc.tree().root()).unwrap();
    /// let info = library.describe(&doc, "x-field").unwrap();
    /// assert_eq!(info.editable, ["text"]);
    /// assert_eq!(info.slots, [""]);
    /// ```
    pub fn describe(&self, doc: &Document, name: &str) -> Result<ComponentInfo, Vec<BindError>> {
        profiling::scope!("ruin inspect component");
        let Some(&definition) = self.definitions.get(name).filter(|&&n| doc.tree().get(n).is_some()) else {
            return Err(vec![BindError::at(
                doc,
                doc.tree().root(),
                format!("unknown component `<{name}>`"),
            )]);
        };
        let binds = Bindings::new();
        let mut model = Model::new(&binds);
        model.set_accepts_late_names(true);
        model.templates = Some(self.definitions.clone());
        let mut call = Instance::frontend(&model, definition, definition, &[]);
        call.inspecting = Some(Box::default());
        let instance = Rc::new(call);
        model.component = Some(instance.clone());
        let mut errors = vec![];
        if let Err(why) = model.declare(doc, definition, definition, None) {
            errors.push(BindError::at(doc, definition, why));
        }
        let mut compiler = Compiler::new(&model, doc, &mut errors);
        compiler.expansions = 1;
        compiler.changing_slots = true;
        let program = compiler.children(&model, definition, None);
        let editable = compiler.editable;
        if let Err(error) = program {
            errors.push(error);
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        let mut info = instance.inspecting.as_ref().expect("inspection").take();
        for (name, reads) in model.shared.read.take() {
            info.inputs.push(name.clone());
            info.defaults
                .extend(reads.defaults.into_iter().map(|text| (name.clone(), text)));
            if reads.required {
                info.required.push(name);
            } else {
                info.optional.push(name);
            }
        }
        info.defaults.order();
        info.editable = editable.into_iter().collect();
        info.events = instance.emitted().into_iter().collect();
        for list in [
            &mut info.inputs,
            &mut info.required,
            &mut info.optional,
            &mut info.editable,
            &mut info.slots,
            &mut info.events,
            &mut info.payloads,
        ] {
            list.order();
            list.dedup();
        }
        Ok(info)
    }

    /// Whether a tag names an HTML template in this library.
    pub fn contains(&self, tag: &str) -> bool {
        self.definitions.contains_key(tag)
    }

    /// Bind a separate HTML subtree with the same definitions. Keep the library's
    /// templates outside that subtree, since markup binding consumes its source.
    pub fn bind(&self, model: &Model, binds: &mut Bindings, doc: &mut Document, root: NodeId) -> Bound {
        if self.definitions.values().any(|&n| doc.tree().is_inside(n, root)) {
            return Bound {
                bindings: vec![],
                errors: vec![BindError::at(
                    doc,
                    root,
                    "bind a subtree outside the shared template definitions",
                )],
            };
        }
        let mut page = model.clone();
        page.templates = Some(self.definitions.clone());
        page.bind(binds, doc, root)
    }

    /// Required inputs omitted from this host's current call, after resolving slots.
    /// A missing input renders as empty so the rest of the view can still run.
    /// Report these names as warnings at your front end's call site.
    pub fn missing_inputs(&self, host: NodeId) -> &[String] {
        self.mounted.get(&host).map_or(&[], |m| &m.plan.missing)
    }

    /// Required field paths missing when this host's template ran, such as
    /// `player.name`. Report these as warnings alongside [`Self::missing_inputs`].
    /// They follow the host's values and active branches, even on a cached plan.
    pub fn missing_fields(&self, host: NodeId) -> Vec<String> {
        let Some(instance) = self.mounted.get(&host) else {
            return vec![];
        };
        let fields = instance.model.shared.missing_fields.borrow();
        let mut paths: Vec<_> = fields.iter().map(|(_, path)| path.clone()).collect();
        paths.order();
        paths.dedup();
        paths
    }

    /// Whether the template on `host` declares this event with `emit`.
    pub fn emits(&self, host: NodeId, name: &str) -> bool {
        self.mounted.get(&host).is_some_and(|m| m.plan.emits.contains(name))
    }

    /// Whether a control can write this input in the current template and slots.
    pub fn editable(&self, host: NodeId, name: &str) -> bool {
        self.mounted.get(&host).is_some_and(|m| m.plan.editable.contains(name))
    }

    /// Drain the edits from the latest event batch as (host, input, new value).
    /// Apply them to your state before calling the event handlers or rebuilding.
    pub fn take_edits(&mut self) -> Vec<(NodeId, String, Data)> {
        std::mem::take(&mut self.edits)
    }

    /// The current value of an input, including edits from a two-way control.
    pub fn input(&self, host: NodeId, name: &str) -> Option<Data> {
        self.mounted.get(&host)?.inputs.get(name).map(Var::peek)
    }

    /// Fills an initially empty host of the template's name. Call again on the
    /// same node to update it. Changing input names keeps the live children.
    /// Values are data, even when a string contains braces or markup.
    pub fn show(
        &mut self,
        doc: &mut Document,
        host: NodeId,
        inputs: &[(&str, Data)],
    ) -> Result<Change, Vec<BindError>> {
        self.show_with(doc, host, inputs, &[], |_, _, _, _| Ok(()))
    }

    /// Like [`show`](Self::show) with children. List the slots with content
    /// (`""` for the default). Others use the template's fallback. For every
    /// active occurrence, write the children to the supplied open reconciler.
    /// The library handles begin/end. The callback can show nested components.
    /// Adding or removing a slot replaces only its fallback or projected content.
    pub fn show_with(
        &mut self,
        doc: &mut Document,
        host: NodeId,
        inputs: &[(&str, Data)],
        slots: &[&str],
        mut fill: impl FnMut(&mut Self, &mut Document, &str, &mut Reconciler) -> Result<(), EditError>,
    ) -> Result<Change, Vec<BindError>> {
        let Some(&definition) = self.definitions.get(tag(doc, host)) else {
            return Err(vec![BindError::at(
                doc,
                host,
                format!("unknown component `<{}>`", tag(doc, host)),
            )]);
        };
        if doc.tree().get(definition).is_none() {
            return Err(vec![BindError::at(doc, host, "the template definition is gone")]);
        }
        let mut changed;
        let mut errors = vec![];
        let current = self.mounted.get_mut(&host);
        if current.as_ref().is_some_and(|m| m.live.try_borrow().is_err()) {
            return Err(vec![BindError::at(
                doc,
                host,
                "cannot render a component inside itself",
            )]);
        }
        if let Some(instance) = current.filter(|m| m.matches(inputs, slots)) {
            instance.plan.validate(doc, host, inputs)?;
            for (name, value) in inputs {
                let var = &instance.inputs[*name];
                if var.with(|old| old != value) {
                    var.set(value.clone());
                }
            }
            changed = instance.binds.flush(doc) > 0;
        } else {
            let instance = self.mount(doc, host, definition, inputs, slots)?;
            self.mounted.insert(host, instance);
            changed = true;
        }
        let instance = &self.mounted[&host];
        errors.extend(instance.model.take_problems());
        if !slots.is_empty() {
            let live = instance.live.clone();
            live.borrow_mut().project(&mut None, &mut |name, slot, after| {
                let result = slot.begin_after(doc, after).and_then(|()| fill(self, doc, name, slot));
                if let Err(e) = result {
                    slot.cancel(doc);
                    errors.push(BindError::at(doc, host, e));
                    return;
                }
                changed |= slot.end(doc).changed();
                for problem in slot.diagnostics() {
                    errors.push(BindError::at(doc, host, &problem.message));
                }
            });
        }
        if errors.is_empty() {
            Ok(Change::when(changed))
        } else {
            Err(errors)
        }
    }

    fn mount(
        &mut self,
        doc: &mut Document,
        host: NodeId,
        definition: NodeId,
        inputs: &[(&str, Data)],
        slots: &[&str],
    ) -> Result<Mounted, Vec<BindError>> {
        profiling::scope!("ruin mount component");
        if !self.mounted.contains_key(&host) && doc.tree().node(host).first_child().is_some() {
            return Err(vec![BindError::at(
                doc,
                host,
                "give the component an empty host and pass children through slots",
            )]);
        }
        let mut binds = Bindings::new();
        let mut model = Model::new(&binds);
        model.templates = Some(self.definitions.clone());
        let mut vars = HashMap::new();
        let mut shape = Shape {
            definition,
            inputs: inputs.iter().map(|(name, _)| (*name).to_owned()).collect(),
            slots: slots.iter().map(|&s| s.to_owned()).collect(),
        };
        shape.inputs.order();
        shape.slots.order();
        let mut errors = vec![];
        for (i, name) in slots.iter().enumerate() {
            if slots[..i].contains(name) {
                errors.push(BindError::at(doc, host, format!("duplicate slot `{name}`")));
            }
        }
        for &(name, ref value) in inputs {
            if !Model::is_name(name) || vars.contains_key(name) {
                errors.push(BindError::at(
                    doc,
                    host,
                    format!("invalid or duplicate component input `{name}`"),
                ));
                continue;
            }
            let var = binds.var(value.clone());
            vars.insert(name.to_owned(), var);
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        // Expressions in the shared program refer to numeric model slots.
        for name in &shape.inputs {
            model.data(name, &vars[name]);
        }
        let events = self.events.clone();
        model.handler_with(EMIT, None, move |args| {
            if let [Data::Str(name), ..] = args {
                events.borrow_mut().push((
                    ComponentEvent {
                        host,
                        name: name.clone(),
                    },
                    args.get(1).cloned(),
                ));
            }
            Ok(())
        });
        let plan = if let Some(plan) = self.plans.get(&shape) {
            plan.validate(doc, host, inputs)?;
            plan.clone()
        } else {
            let plan = Rc::new(Self::compile(doc, host, &model, &shape, slots)?);
            for (call, name) in &plan.missing_inside {
                _ = warn_missing(doc, *call, name);
            }
            self.plans.insert(shape, plan.clone());
            plan
        };
        let live = self.mounted.get(&host).map(|m| m.live.clone()).unwrap_or_default();
        let region = Region {
            parent: host,
            after: None,
            original: vec![],
            program: plan.program.clone(),
            events: plan.events.clone(),
            own: plan.own.clone(),
        };
        doc.note_bound();
        model.read_edits();
        if !region.events.is_empty() {
            doc.set_event_log(true);
        }
        region.bind_live(&model, &mut binds, doc, None, Some(live.clone()));
        Ok(Mounted {
            binds,
            model,
            inputs: vars,
            slots: slots.iter().map(|&s| s.to_owned()).collect(),
            plan,
            live,
        })
    }

    fn compile(
        doc: &Document,
        host: NodeId,
        model: &Model,
        shape: &Shape,
        slots: &[&str],
    ) -> Result<Plan, Vec<BindError>> {
        profiling::scope!("ruin compile component");
        #[cfg(test)]
        PLANS.set(PLANS.get() + 1);
        let props = shape
            .inputs
            .iter()
            .map(|name| (name.clone(), Input::new(Expr::Name(Name::local(name, 0), None))))
            .collect();
        let definition = shape.definition;
        let instance = Rc::new(Instance::frontend(model, host, definition, slots));
        let mut inner = Model {
            props: Some(Rc::new(props)),
            component: Some(instance.clone()),
            ..model.clone()
        };
        let mut errors = vec![];
        let mut compiler = Compiler::new(model, doc, &mut errors);
        compiler.expansions = 1;
        compiler.changing_slots = true;
        model.shared.uses.replace(Some(vec![]));
        let declared = inner.declare(doc, host, definition, None);
        let program = match declared {
            Ok(()) => compiler.children(&inner, definition, None),
            Err(why) => Err(BindError::at(doc, host, why)),
        };
        let mut checks = vec![];
        for usage in model.shared.uses.take().unwrap_or_default() {
            if matches!(usage.what, Used::List | Used::Field(_))
                && !checks
                    .iter()
                    .any(|(n, old)| *n == usage.name && matches!(old, Used::List) == matches!(usage.what, Used::List))
            {
                checks.push((usage.name, usage.what));
            }
        }
        let events = compiler.events;
        let editable = compiler.editable;
        let targets = compiler.targets;
        for name in &shape.inputs {
            if !crate::dom::markup::is_known_attribute(name)
                && inner
                    .props
                    .as_ref()
                    .and_then(|p| p.get(name))
                    .is_some_and(|p| !p.was_read())
            {
                errors.push(inner.unknown_input(doc, host, name));
            }
        }
        instance.check_slots(doc, &mut errors);
        let program = match program {
            Ok(program) if errors.is_empty() => program,
            Err(error) => {
                errors.push(error);
                return Err(errors);
            }
            _ => return Err(errors),
        };
        let (missing, missing_inside) = model.take_missing().into_iter().partition(|&(call, _)| call == host);
        let missing: Vec<(NodeId, String)> = missing;
        Ok(Plan {
            missing: missing.into_iter().map(|(_, name)| name).collect(),
            missing_inside,
            program: Rc::new(program),
            own: inner.own(),
            events,
            emits: instance.emitted(),
            editable,
            checks,
            targets,
        })
    }

    /// Deliver the frame's events once, before the next build. Only instances
    /// on the event path participate, from the innermost outwards.
    pub fn take_events(&mut self, doc: &Document, events: &[Event]) -> Vec<ComponentEvent> {
        self.take_events_with_payload(doc, events)
            .into_iter()
            .map(|(event, _)| event)
            .collect()
    }

    /// Like [`take_events`](Self::take_events), preserving the optional second
    /// argument to `emit`. A missing argument and an explicit null are distinct.
    pub fn take_events_with_payload(
        &mut self,
        doc: &Document,
        events: &[Event],
    ) -> Vec<(ComponentEvent, Option<Data>)> {
        self.edits.clear();
        if self.mounted.is_empty() {
            return vec![];
        }
        for event in events {
            for node in std::iter::once(event.node).chain(doc.tree().ancestors(event.node)) {
                if let Some(instance) = self.mounted.get_mut(&node) {
                    instance.binds.take_events(doc, std::slice::from_ref(event));
                    for Edit { name, .. } in instance.model.read_edits() {
                        let value = instance.inputs[&name].peek();
                        self.edits.push((node, name, value));
                    }
                }
            }
        }
        self.events.take()
    }

    /// Shows what the last events changed of the components' own values, a template's `state`. A build does it for
    /// each component that it shows, so this is for a front end that doesn't build after every event.
    pub fn flush(&mut self, doc: &mut Document) -> Change {
        let mut ran = 0;
        for (&host, mounted) in &mut self.mounted {
            if doc.tree().get(host).is_some() {
                ran += mounted.binds.flush(doc);
            }
        }
        Change::when(ran > 0)
    }

    /// Drop bindings for hosts removed by the front end. Call after a build.
    pub fn finish(&mut self, doc: &Document) {
        self.mounted.retain(|&host, _| doc.tree().get(host).is_some());
        // Bound the number of idle variants retained between builds.
        if self.plans.len() > 256 {
            self.plans.retain(|_, p| Rc::strong_count(p) > 1);
        }
    }
}

impl Mounted {
    fn matches(&self, inputs: &[(&str, Data)], slots: &[&str]) -> bool {
        self.inputs.len() == inputs.len()
            && self.slots.len() == slots.len()
            && inputs.iter().enumerate().all(|(i, (name, _))| {
                self.inputs.contains_key(*name) && !inputs[..i].iter().any(|(prev, _)| prev == name)
            })
            && slots
                .iter()
                .enumerate()
                .all(|(i, name)| self.slots.contains(*name) && !slots[..i].contains(name))
    }
}
