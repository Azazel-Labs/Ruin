//! What compiled markup makes: elements, calls of components that wait for their turn, and lists of those.

use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use ruin::bind::{Data, Model};
use rune::runtime::{Function, Object, VmError, VmResult};
use rune::{Any, ContextError, Module, Value};

use super::events;
use super::hooks::{self, Ref};
use super::markup::{Found, Given, Kind, Site};
use super::page::{self, Refers};
use super::tasks;
use super::tree;
use super::value::{attr_of, component_data, text_of, type_name, value};

/// Something that's shown. A list and what shows nothing stay, as what comes after them is told apart by its place.
#[derive(Clone)]
pub(super) enum Child {
    Nothing,
    Text(Rc<str>),
    Element(Rc<Node>),
    Component(Rc<Call>),
    List(Rc<[Child]>),
    /// The same, of a list or an iterator of the code's, whose items may move.
    Each(Rc<[Child]>),
}

/// An element with all of its values worked out.
pub(super) struct Node {
    pub site: Arc<Site>,
    pub key: Option<Rc<str>>,
    pub attrs: Vec<(Arc<str>, String)>,
    pub handlers: Vec<(Arc<str>, Value)>,
    /// What an HTML component is given.
    pub inputs: Vec<(Arc<str>, Data)>,
    pub refers: Option<Refers>,
    pub children: Rc<[Child]>,
}

/// A component with its props, which runs once what's around it has.
pub(super) struct Call {
    pub site: Arc<Site>,
    pub key: Option<Rc<str>>,
    /// Its function: none for [`BUILT_IN`] ones.
    pub function: Option<Value>,
    pub props: Value,
}

/// The components that are ours: `Provide` gives its props to every [`hooks::use_context`] in it, `Fragment` is `<>` with a
/// key, `Portal` has what's in it elsewhere in the page, and `ErrorBoundary` shows something else when what's in it fails.
pub(super) const BUILT_IN: [&str; 4] = ["Provide", "Fragment", "Portal", "ErrorBoundary"];

/// What Rune has of something that's shown.
#[derive(Any, Clone)]
#[rune(item = ::ruin, name = Element)]
pub(super) struct Made(pub Child);

/// `::ruin`, which compiled markup calls: see `markup.rs`.
pub(super) fn module(found: Arc<OnceLock<Table>>) -> Result<Module, ContextError> {
    let mut m = Module::with_crate("ruin")?;
    m.ty::<Made>()?;
    let table = found.clone();
    m.function(
        "element",
        move |site: usize, given: Vec<Value>, children: Vec<Value>| -> VmResult<Made> {
            let site = &table.get().expect("it runs only once it's compiled").sites[site];
            made(Node::new(site.clone(), given, children).map(|n| Child::Element(Rc::new(n))))
        },
    )
    .build()?;
    let table = found.clone();
    m.function(
        "component",
        move |site: usize, function: Value, given: Vec<Value>, children: Vec<Value>| -> VmResult<Made> {
            let site = &table.get().expect("it runs only once it's compiled").sites[site];
            made(Call::new(site.clone(), function, given, children).map(|c| Child::Component(Rc::new(c))))
        },
    )
    .build()?;
    m.function("list", |children: Vec<Value>| -> VmResult<Made> {
        made(shown_all(children, "`<>`").map(Child::List))
    })
    .build()?;
    hooks::install(&mut m, found)?;
    events::install(&mut m)?;
    page::install(&mut m)?;
    tree::install(&mut m)?;
    tasks::install(&mut m)?;
    Ok(m)
}

/// What the compiled code has the numbers of.
pub(super) struct Table {
    pub sites: Vec<Arc<Site>>,
    pub signatures: Vec<super::markup::Signature>,
    pub types: Vec<super::types::Alias>,
}

impl From<Found> for Table {
    fn from(found: Found) -> Table {
        Table {
            sites: found.sites.into_iter().map(Arc::new).collect(),
            signatures: found.signatures,
            types: found.types,
        }
    }
}

fn made(child: Result<Child, VmError>) -> VmResult<Made> {
    match child {
        Ok(child) => VmResult::Ok(Made(child)),
        Err(e) => VmResult::Err(e),
    }
}

/// Each name with its value, in order, those of a spread too.
fn each_given(site: &Site, given: Vec<Value>) -> Result<Vec<(Arc<str>, Value)>, VmError> {
    let mut all = Vec::with_capacity(given.len());
    for (i, ((name, kind), value)) in site.given.iter().zip(given).enumerate() {
        if *kind != Given::Spread {
            if site.key != Some(i) {
                all.push((name.clone(), value));
            }
            continue;
        }
        if value.into_unit().is_ok() {
            continue;
        }
        let Ok(object) = value.borrow_ref::<Object>() else {
            return Err(VmError::panic(format!(
                "a spread is an object's fields, and this is {}",
                type_name(&value)
            )));
        };
        let mut fields: Vec<_> = object.iter().map(|(k, v)| (Arc::from(k.as_str()), v.clone())).collect();
        fields.sort_by(|a: &(Arc<str>, Value), b| a.0.cmp(&b.0));
        all.extend(fields);
    }
    Ok(all)
}

fn key_of(site: &Site, given: &[Value]) -> Result<Option<Rc<str>>, VmError> {
    let Some(value) = site.key.map(|i| &given[i]) else {
        return Ok(None);
    };
    match text_of(value) {
        Some(key) => Ok(Some(key.into())),
        None => Err(wrong("key", "a text or a number", value)),
    }
}

pub(super) fn wrong(name: &str, what: &str, value: &Value) -> VmError {
    // `oninput={|text| …}`, where the text is in what it's given.
    let hint = if events::is_event(value) {
        ": its `.value` may be what's meant"
    } else {
        ""
    };
    VmError::panic(format!("`{name}` is {what}, and not {}{hint}", type_name(value)))
}

impl Call {
    fn new(site: Arc<Site>, function: Value, given: Vec<Value>, children: Vec<Value>) -> Result<Call, VmError> {
        let key = key_of(&site, &given)?;
        let function = if BUILT_IN.contains(&&*site.tag) {
            None
        } else if function.borrow_ref::<Function>().is_ok() {
            Some(function)
        } else {
            let what = type_name(&function);
            return Err(VmError::panic(format!("`{}` isn't a component: it's {what}", site.tag)));
        };
        let mut props = Object::new();
        let mut put = |name: &str, value: Value| {
            let name = name.try_into().expect("there's memory for a name");
            props.insert(name, value).expect("there's memory for a prop");
        };
        let inside = shown_all(children, &format!("`<{}>`", site.tag))?;
        let all = each_given(&site, given)?;
        if !inside.is_empty() || !all.iter().any(|(name, _)| &**name == "children") {
            put("children", value(Made(Child::List(inside.clone()))));
        }
        for (name, value) in all {
            if &*name != "children" || inside.is_empty() {
                put(&name, value);
            }
        }
        Ok(Call {
            site,
            key,
            function,
            props: value(props),
        })
    }
}

impl Node {
    fn new(site: Arc<Site>, given: Vec<Value>, children: Vec<Value>) -> Result<Node, VmError> {
        let mut node = Node {
            key: key_of(&site, &given)?,
            attrs: vec![],
            inputs: vec![],
            handlers: vec![],
            refers: None,
            children: shown_all(children, &format!("`<{}>`", site.tag))?,
            site: site.clone(),
        };
        let spreads = site.given.iter().any(|(_, kind)| *kind == Given::Spread);
        for (name, value) in each_given(&site, given)? {
            // What's later is said over what a spread had.
            if spreads {
                node.attrs.retain(|(n, _)| *n != name);
                node.handlers.retain(|(n, _)| *n != name);
                node.inputs.retain(|(n, _)| *n != name);
            }
            node.give(name, value)?;
        }
        Ok(node)
    }

    fn give(&mut self, name: Arc<str>, value: Value) -> Result<(), VmError> {
        if &*name == "ref" {
            match value.borrow_ref::<Ref>() {
                Ok(r) => self.refers = Some(Refers::To(r.clone())),
                Err(_) if value.into_unit().is_ok() => {}
                Err(_) if value.borrow_ref::<Function>().is_ok() => self.refers = Some(Refers::Calls(value.clone())),
                Err(_) => {
                    let what = "what `use_ref()` made, or a function that takes the element";
                    return Err(wrong("ref", what, &value));
                }
            }
            return Ok(());
        }
        if &*name == "children" {
            // `<div {..rest}>` of a component's props: what was between its tags.
            if self.children.is_empty() {
                self.children = [shown(value, &format!("`<{}>`", self.site.tag))?].into();
            }
            return Ok(());
        }
        if events::is_handler(&name) {
            if value.borrow_ref::<Function>().is_ok() {
                self.handlers.push((name, value));
                return Ok(());
            }
            let absent = match value.borrow_ref::<Option<Value>>() {
                Ok(option) => match &*option {
                    Some(f) => return self.give(name.clone(), f.clone()),
                    None => true,
                },
                Err(_) => value.into_unit().is_ok() || value.as_bool().is_ok_and(|b| !b),
            };
            return if absent {
                Ok(())
            } else {
                Err(wrong(&name, "a function", &value))
            };
        }
        let template = self.site.kind == Kind::Template && is_input(&name);
        if template {
            let Some(data) = component_data(&value, 0, &mut 65536) else {
                return Err(wrong(&name, "a component value, record or list", &value));
            };
            let structured = matches!(data, Data::Map(_) | Data::List(_));
            self.inputs.push((name.clone(), data));
            if structured && !ruin::dom::markup::is_known_attribute(&name) {
                return Ok(());
            }
        }
        match attr_of(&name, &value) {
            Ok(Some(text)) => self.attrs.push((name, text)),
            Ok(None) => {}
            Err(_) if template => {}
            Err(v) => return Err(wrong(&name, "a text, a number, a bool or a list of them", &v)),
        }
        Ok(())
    }

    /// Its attributes, those that are the same every time first.
    pub fn attrs(&self) -> impl Iterator<Item = (&str, &str)> {
        let fixed = self.site.fixed.iter().map(|(n, v)| (&**n, &**v));
        fixed.chain(self.attrs.iter().map(|(n, v)| (&**n, v.as_str())))
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs().find(|(n, _)| *n == name).map(|(_, v)| v)
    }
}

pub(super) fn is_input(name: &str) -> bool {
    Model::is_name(name) || !ruin::dom::markup::is_known_attribute(name)
}

fn shown_all(values: Vec<Value>, place: &str) -> Result<Rc<[Child]>, VmError> {
    values.into_iter().map(|v| shown(v, place)).collect()
}

/// What `value` shows in `place`: a text, a number, elements, or a list or an iterator of those. `()`, `None` and a bool
/// show nothing, so an `if` needs no `else`, and `{is_out && <b>out</b>}` is as in JSX.
pub(super) fn shown(value: Value, place: &str) -> Result<Child, VmError> {
    if let Some(text) = text_of(&value) {
        return Ok(Child::Text(text.into()));
    }
    if value.into_unit().is_ok() || value.as_bool().is_ok() {
        return Ok(Child::Nothing);
    }
    if let Ok(made) = value.borrow_ref::<Made>() {
        return Ok(made.0.clone());
    }
    if let Ok(option) = value.borrow_ref::<Option<Value>>() {
        return match &*option {
            Some(v) => shown(v.clone(), place),
            None => Ok(Child::Nothing),
        };
    }
    if value.borrow_ref::<hooks::State>().is_ok() {
        return Err(VmError::panic(
            "a state can't be shown, and its `.value` can".to_owned(),
        ));
    }
    let name = type_name(&value);
    let is_object = value.borrow_ref::<Object>().is_ok();
    let mut list = rune::runtime::Vec::new();
    // What a lazy iterator still has to run, runs here.
    match list.extend(value).into_result() {
        Err(e) if e.to_string().contains("INTO_ITER") => {}
        Err(e) => return Err(e),
        Ok(()) if is_object => {}
        Ok(()) => {
            let all: Result<Rc<[Child]>, VmError> = list.iter().map(|v| shown(v.clone(), place)).collect();
            return Ok(Child::Each(all?));
        }
    }
    Err(VmError::panic(format!("{name} can't be shown in {place}")))
}
