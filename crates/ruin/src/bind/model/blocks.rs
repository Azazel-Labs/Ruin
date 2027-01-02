//! Parse sibling ranges once. A block has no element of its own: selectors,
//! tables, flex boxes and accessible children see just the active branch.
pub(super) mod edit;
mod instance;
mod library;
mod live;
mod named;
mod names;
mod own;
mod props;
mod seen;
use super::*;
use crate::dom::{NodeKind, SourceId, Span};
pub(super) use instance::Instance;
pub use library::{ComponentEvent, ComponentInfo, ComponentLibrary};
use named::Block;
pub(super) use named::named;
pub(super) use names::Names;
pub(super) use own::Kept;
use own::Own;
pub(super) use props::Input;
pub(super) use seen::Control;
use seen::{Seen, Watch};

#[cfg(test)]
thread_local! {
    pub(super) static MOVES: Cell<usize> = const { Cell::new(0) };
    pub(super) static PLANS: Cell<usize> = const { Cell::new(0) };
    /// How many texts, classes, attributes and the like were worked out.
    pub(super) static RUNS: Cell<usize> = const { Cell::new(0) };
    /// How many names were put where a block finds them.
    pub(super) static NAMED: Cell<usize> = const { Cell::new(0) };
}

pub(super) struct Region {
    parent: NodeId,
    after: Option<NodeId>,
    original: Vec<NodeId>,
    program: Rc<Vec<Part>>,
    events: Vec<Rc<str>>,
    /// The own values of the component whose template this is.
    own: Option<Rc<Own>>,
}

enum Part {
    Node(Box<Blueprint>),
    Project(Rc<str>),
    // Keep one position per slot when a front end can change which slots
    // are filled. Even an empty fallback occupies that same position.
    Slot { filled: bool, body: Vec<Part> },
    If(Vec<(Option<Expr>, Vec<Part>)>),
    For(Box<Repeat>),
}

struct Blueprint {
    kind: NodeKind,
    component: bool,
    /// The component's own values, if its template has any.
    own: Option<Rc<Own>>,
    textarea: Option<String>,
    source: Option<SourceId>,
    span: Span,
    ops: Vec<Op>,
    children: Vec<Part>,
    watch: std::cell::OnceCell<Watch>,
}

struct Repeat {
    scope: Scope,
    // A list field in dynamic data, e.g. player.inventory.
    field: Option<Expr>,
    key: Option<Expr>,
    body: Vec<Part>,
    /// What's after its `{{else}}`, shown while the list has nothing in it.
    empty: Vec<Part>,
    watch: std::cell::OnceCell<[Watch; 2]>,
}

#[derive(Clone, Copy)]
enum Token<'a> {
    Node(NodeId),
    Text(NodeId, &'a str),
    Control(NodeId, &'a str),
}

fn control(body: &str) -> bool {
    let first = body.split_whitespace().next().unwrap_or_default();
    matches!(first, "if" | "else" | "for" | "/if" | "/for") || first.starts_with('/') || named(body.trim()).is_some()
}

fn has_control(text: &str) -> bool {
    markup::fields(text).map_while(Result::ok).any(|f| control(f.body))
}

fn after<'a>(body: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = body.strip_prefix(keyword)?;
    rest.starts_with(char::is_whitespace).then(|| rest.trim_start())
}

fn tokenize<'a>(doc: &'a Document, n: NodeId, out: &mut Vec<Token<'a>>) {
    let Some(text) = doc.tree().node(n).text() else {
        out.push(Token::Node(n));
        return;
    };
    let mut from = 0;
    for field in markup::fields(text).map_while(Result::ok).filter(|f| control(f.body)) {
        if field.open > from {
            out.push(Token::Text(n, &text[from..field.open]));
        }
        out.push(Token::Control(n, field.body.trim()));
        from = field.end;
    }
    if from < text.len() {
        out.push(Token::Text(n, &text[from..]));
    }
}

fn tag(doc: &Document, n: NodeId) -> &str {
    doc.tree().element(n).map_or("", |e| doc.atoms().name(e.tag))
}

impl Model {
    pub(super) fn scan(&self, doc: &Document, root: NodeId, found: &mut Found) {
        let mut page = self.clone();
        // Binding one host directly (including through ruin_model_bind) keeps
        // that node. Its definitions normally live elsewhere in the page.
        let scope = if self.templates.is_none() && crate::dom::markup::is_custom_element_name(tag(doc, root)) {
            doc.tree().root()
        } else {
            root
        };
        let mut names = definitions(doc, scope, &mut found.errors);
        if !names.is_empty() {
            if let Some(outer) = &self.templates {
                for (name, &definition) in &**outer {
                    if let Some(local) = names.insert(name.clone(), definition)
                        && local != definition
                    {
                        found.errors.push(BindError::at(
                            doc,
                            local,
                            "a component with this name is already defined",
                        ));
                    }
                }
            }
            page.templates = Some(Rc::new(names));
        }
        if let Some(def) = page.definition(doc, root) {
            let mut compiler = Compiler::new(&page, doc, &mut found.errors);
            match compiler.expand(&page, root, def, None) {
                Ok((program, instance)) => {
                    found.regions.push(Region {
                        parent: root,
                        after: None,
                        original: doc.tree().children(root).collect(),
                        program: Rc::new(program),
                        events: compiler.events,
                        own: instance.own(),
                    });
                    page.attrs(doc, root, None, Some(&instance), found);
                }
                Err(e) => found.errors.push(e),
            }
        } else {
            page.walk(doc, root, found);
        }
    }
}

fn definitions(doc: &Document, root: NodeId, errors: &mut Vec<BindError>) -> HashMap<String, NodeId> {
    let mut names = HashMap::new();
    for (node, address) in doc.pending_components() {
        if doc.tree().is_inside(node, root) {
            errors.push(BindError::at(
                doc,
                node,
                format!("component file `{address}` hasn't been loaded: load links before binding the page"),
            ));
        }
    }
    if let Some(t) = doc.atoms().get("template") {
        for n in doc.tree().descendants(root) {
            if !doc.tree().element(n).is_some_and(|e| e.tag == t) {
                continue;
            }
            let name = doc.attr(n, "name").unwrap_or_default();
            let error = if !crate::dom::markup::is_custom_element_name(name) {
                "give the template a lowercase component name with a hyphen"
            } else if names.insert(name.to_owned(), n).is_some() {
                "a component with this name is already defined"
            } else {
                continue;
            };
            errors.push(BindError::at(doc, n, error));
        }
    }
    names
}

impl Model {
    pub(super) fn check_component(&self, doc: &Document, n: NodeId, errors: &mut Vec<BindError>) {
        let name = tag(doc, n);
        if crate::dom::markup::is_custom_element_name(name)
            && self.definition(doc, n).is_none()
            && !doc.is_defined(name)
        {
            errors.push(BindError::at(
                doc,
                n,
                format!("unknown component `<{name}>`: check the spelling or define `<template name=\"{name}\">`"),
            ));
        }
    }

    fn definition(&self, doc: &Document, node: NodeId) -> Option<NodeId> {
        self.templates
            .as_ref()?
            .get(tag(doc, node))
            .copied()
            .filter(|&n| doc.tree().get(n).is_some())
    }

    // Keep ordinary siblings and their bindings intact. Adjacent blocks share
    // a range, so its insertion point is always a stable sibling or the end.
    pub(super) fn blocks(&self, doc: &Document, parent: NodeId, found: &mut Found) -> bool {
        if !doc.tree().children(parent).any(|n| {
            let text = doc.tree().node(n).text().unwrap_or_default();
            has_control(text) || self.definition(doc, n).is_some() || tag(doc, n) == "template"
        }) {
            return false;
        }
        let mut tokens = Vec::new();
        let mut original = Vec::new();
        let mut depth = 0usize;
        // What a `{{let}}` names is there for the siblings after it.
        let mut block = Block::new(self);
        for n in doc.tree().children(parent) {
            let start = tokens.len();
            tokenize(doc, n, &mut tokens);
            let mut inside = depth > 0 || self.definition(doc, n).is_some() || tag(doc, n) == "template";
            for token in &tokens[start..] {
                if let Token::Control(_, body) = token {
                    inside = true;
                    match body.split_whitespace().next() {
                        Some("if" | "for") => depth += 1,
                        Some("/if" | "/for") => depth = depth.saturating_sub(1),
                        _ => {}
                    }
                }
            }
            if inside {
                original.push(n);
            } else {
                tokens.truncate(start);
                if !original.is_empty() {
                    region(&mut block, doc, parent, std::mem::take(&mut original), &tokens, found);
                    tokens.clear();
                }
                block.model.walk(doc, n, found);
            }
        }
        if !original.is_empty() {
            region(&mut block, doc, parent, original, &tokens, found);
        }
        true
    }
}

fn region(
    block: &mut Block,
    doc: &Document,
    parent: NodeId,
    original: Vec<NodeId>,
    tokens: &[Token<'_>],
    found: &mut Found,
) {
    let mut compiler = Compiler::new(&block.model, doc, &mut found.errors);
    match compiler.rest(block, &mut &*tokens, None, 0) {
        Ok(program) => {
            let after = doc.tree().node(original[0]).prev_sibling();
            found.regions.push(Region {
                parent,
                after,
                original,
                program: Rc::new(program),
                events: compiler.events,
                own: None,
            });
        }
        Err(error) => found.errors.push(error),
    }
}

struct Compiler<'a> {
    doc: &'a Document,
    events: Vec<Rc<str>>,
    expansions: usize,
    errors: &'a mut Vec<BindError>,
    budget: usize,
    changing_slots: bool,
    editable: HashSet<String>,
    targets: Vec<(String, Option<String>)>,
}

type Body = Result<Vec<Part>, BindError>;

impl<'a> Compiler<'a> {
    fn new(model: &Model, doc: &'a Document, errors: &'a mut Vec<BindError>) -> Self {
        model.shared.passed_on.set(MOST_PASSED_ON);
        Self {
            doc,
            events: vec![],
            expansions: 0,
            errors,
            budget: 65536,
            changing_slots: false,
            editable: HashSet::new(),
            targets: vec![],
        }
    }

    /// Notes the input that a control writes, or writes in.
    fn edits(&mut self, name: &Name, path: Option<&str>, scope: Option<&Scope>) {
        match name.place.get() {
            Place::Model(_) | Place::Optional(_) => {
                self.editable.insert(name.to_string());
                if name.binding.is_some() {
                    self.targets.push((name.to_string(), path.map(str::to_owned)));
                }
            }
            Place::Item(depth) => {
                let mut loops = std::iter::successors(scope, |s| s.outer.as_deref());
                let root = loops.nth(depth).and_then(|s| s.root.as_deref());
                self.editable.extend(root.map(str::to_owned));
            }
            _ => {}
        }
    }

    fn expand(
        &mut self,
        model: &Model,
        n: NodeId,
        def: NodeId,
        scope: Option<&Scope>,
    ) -> Result<(Vec<Part>, Model), BindError> {
        let doc = self.doc;
        if self.expansions >= 32 {
            return Err(BindError::at(doc, n, "components are nested more than 32 levels deep"));
        }
        let mut inner = model.instance(doc, n, def).map_err(|m| BindError::at(doc, n, m))?;
        inner
            .declare(doc, n, def, scope)
            .map_err(|m| BindError::at(doc, n, m))?;
        self.expansions += 1;
        let children = self.children(&inner, def, scope);
        self.expansions -= 1;
        let children = children?;
        inner.check_inputs(doc, n, self.errors);
        let instance = inner.component.as_ref().expect("a template instance");
        instance.check_slots(doc, self.errors);
        Ok((children, inner))
    }

    fn children(&mut self, model: &Model, n: NodeId, scope: Option<&Scope>) -> Body {
        let mut tokens = vec![];
        for c in self.doc.tree().children(n) {
            // A mounted select makes its own anonymous boxes.
            if tag(self.doc, n) == "select" && tag(self.doc, c).starts_with("ruin-") {
                continue;
            }
            tokenize(self.doc, c, &mut tokens);
        }
        self.sequence(model, &mut &tokens[..], scope, 0)
    }

    fn sequence(&mut self, model: &Model, tokens: &mut &[Token<'_>], scope: Option<&Scope>, depth: usize) -> Body {
        self.rest(&mut Block::new(model), tokens, scope, depth)
    }

    /// What's left of a block, in which `block` has the names that were given so far.
    fn rest(&mut self, block: &mut Block, tokens: &mut &[Token<'_>], scope: Option<&Scope>, depth: usize) -> Body {
        let doc = self.doc;
        let mut parts = Vec::new();
        while let Some((&token, tail)) = tokens.split_first() {
            if let Token::Control(n, body) = token {
                let error = |msg: &str| BindError::at(doc, n, format!("`{{{{{body}}}}}`: {msg}"));
                if depth > 0 && (body.starts_with('/') || body.starts_with("else")) {
                    break;
                }
                if depth >= 64 {
                    return Err(error("blocks are nested more than 64 levels deep"));
                }
                *tokens = tail;
                if let Some(named) = named(body) {
                    block.name(doc, n, named, scope).map_err(|m| error(&m))?;
                    continue;
                }
                let model = &block.model;
                if let Some(condition) = after(body, "if") {
                    let mut condition = Some(condition);
                    let mut arms = vec![];
                    loop {
                        let test = condition
                            .map(|c| model.expr(doc, n, c, scope))
                            .transpose()
                            .map_err(|m| error(&m))?;
                        let branch = self.sequence(model, tokens, scope, depth + 1)?;
                        arms.push((test, branch));
                        let Some((&Token::Control(_, next), rest)) = tokens.split_first() else {
                            return Err(error("missing `{{/if}}` in the same parent"));
                        };
                        *tokens = rest;
                        if next == "/if" {
                            break;
                        }
                        if condition.is_none() {
                            return Err(error("expected `{{/if}}` after `{{else}}`"));
                        }
                        condition =
                            if next == "else" {
                                None
                            } else {
                                Some(after(next, "else").and_then(|s| after(s, "if")).ok_or_else(|| {
                                    error("expected `{{else if condition}}`, `{{else}}` or `{{/if}}`")
                                })?)
                            };
                    }
                    parts.push(Part::If(arms));
                } else if let Some(header) = after(body, "for") {
                    let mut repeat = model.repeat(doc, n, header, scope).map_err(|m| error(&m))?;
                    let inner = model.shadow(&repeat.scope);
                    repeat.body = self.sequence(&inner, tokens, Some(&repeat.scope), depth + 1)?;
                    if let Some((&Token::Control(_, "else"), rest)) = tokens.split_first() {
                        *tokens = rest;
                        repeat.empty = self.sequence(model, tokens, scope, depth + 1)?;
                    }
                    match tokens.split_first() {
                        Some((&Token::Control(_, "/for"), rest)) => *tokens = rest,
                        Some((&Token::Control(_, next), _)) if next.starts_with("else") => {
                            return Err(error(
                                "one `{{else}}` can come before its `{{/for}}`, for when the list is empty",
                            ));
                        }
                        _ => return Err(error("missing `{{/for}}` in the same parent")),
                    }
                    parts.push(Part::For(Box::new(repeat)));
                } else if body == "/raw" {
                    return Err(error(
                        "put `{{{{raw}}}}` before it, in the same text: an element between them isn't taken",
                    ));
                } else {
                    return Err(error("unexpected block marker"));
                }
                continue;
            }
            *tokens = tail;
            let model = &block.model;
            let n = match token {
                Token::Node(n) | Token::Text(n, _) => n,
                _ => unreachable!(),
            };
            self.budget = self
                .budget
                .checked_sub(1)
                .ok_or_else(|| BindError::at(doc, n, "expanded template is too large"))?;
            let node = doc.tree().node(n);
            let mut piece = Blueprint {
                kind: node.kind.clone(),
                component: false,
                own: None,
                textarea: None,
                span: node.span,
                source: node.source,
                ops: vec![],
                children: vec![],
                watch: Default::default(),
            };
            if let Token::Text(_, text) = token {
                piece.kind = NodeKind::Text(text.into());
                if crate::dom::markup::braces_start(text).is_some() {
                    let segs = model
                        .segments(doc, n, text, scope)
                        .map_err(|m| BindError::at(doc, n, m))?;
                    piece.ops.push(Op::Text(segs));
                }
            } else {
                let tag = tag(doc, n);
                if tag == "template" {
                    continue;
                }
                let own = depth == 0
                    && doc
                        .tree()
                        .node(n)
                        .parent()
                        .is_some_and(|p| self::tag(doc, p) == "template");
                if tag == "style" && own {
                    // The document has it already, with the component it's for.
                    continue;
                }
                if tag == "style" {
                    let message = "put `<style>` right inside the `<template>`, for its component alone, or with the page's styles";
                    return Err(BindError::at(doc, n, message));
                }
                if tag == "script" {
                    return Err(BindError::at(doc, n, "put `<script>` outside the block or component"));
                }
                if tag == "slot" {
                    parts.extend(self.project(model, n, scope)?);
                    continue;
                }
                model.check_component(doc, n, self.errors);
                let mut instance = None;
                if let Some(def) = model.definition(doc, n) {
                    let (children, call) = self.expand(model, n, def, scope)?;
                    piece.component = true;
                    piece.own = call.own();
                    piece.children = children;
                    instance = Some(call);
                } else if tag == "textarea" {
                    piece.textarea = doc.value(n).map(str::to_owned);
                } else if !tag.starts_with("ruin-") && tag != "input" {
                    piece.children = self.children(model, n, scope)?;
                }
                let mut attrs = Found::default();
                model.attrs(doc, n, scope, instance.as_ref(), &mut attrs);
                self.errors.append(&mut attrs.errors);
                for (_, op) in attrs.steps {
                    let event: Option<Rc<str>> = match &op {
                        Op::On(calls) => Some(calls[0].event.clone()),
                        op => op.written().map(|(name, path)| {
                            if self.changing_slots {
                                self.edits(name, path, scope);
                            }
                            "edited".into()
                        }),
                    };
                    if let Some(e) = event
                        && !self.events.contains(&e)
                    {
                        self.events.push(e);
                    }
                    piece.ops.push(op);
                }
            }
            parts.push(Part::Node(Box::new(piece)));
        }
        Ok(parts)
    }
}
