//! Parse sibling ranges once. A block has no element of its own: selectors,
//! tables, flex boxes and accessible children see just the active branch.
mod live;
mod props;
use super::*;
use crate::dom::{NodeKind, SourceId, Span};

pub(super) struct Region {
    parent: NodeId,
    before: Option<NodeId>,
    original: Vec<NodeId>,
    program: Vec<Part>,
    events: Vec<Rc<str>>,
}

enum Part {
    Node(Box<Blueprint>),
    If(Vec<(Option<Expr>, Vec<Part>)>),
    For(Box<Repeat>),
}

struct Blueprint {
    kind: NodeKind,
    textarea: Option<String>,
    source: Option<SourceId>,
    span: Span,
    ops: Vec<Op>,
    children: Vec<Part>,
}

struct Repeat {
    scope: Scope,
    // A list field in dynamic data, e.g. player.inventory.
    field: Option<Expr>,
    key: Option<Expr>,
    body: Vec<Part>,
}

#[derive(Clone, Copy)]
enum Token<'a> {
    Node(NodeId),
    Text(NodeId, &'a str),
    Control(NodeId, &'a str),
}

fn control(body: &str) -> bool {
    let first = body.split_whitespace().next().unwrap_or_default();
    matches!(first, "if" | "else" | "for" | "/if" | "/for") || first.starts_with('/')
}

fn has_control(mut text: &str) -> bool {
    while let Ok(Some(field)) = markup::next(text) {
        if !field.legacy && control(field.body) {
            return true;
        }
        text = &text[field.end..];
    }
    false
}

fn after<'a>(body: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = body.strip_prefix(keyword)?;
    rest.starts_with(char::is_whitespace).then(|| rest.trim_start())
}

fn tokenize<'a>(doc: &'a Document, n: NodeId, out: &mut Vec<Token<'a>>) {
    let Some(mut text) = doc.tree().node(n).text() else {
        out.push(Token::Node(n));
        return;
    };
    let mut offset = 0;
    while let Ok(Some(field)) = markup::next(&text[offset..]) {
        if !field.legacy && control(field.body) {
            let before = &text[..offset + field.open];
            if !before.is_empty() {
                out.push(Token::Text(n, before));
            }
            out.push(Token::Control(n, field.body.trim()));
            text = &text[offset + field.end..];
            offset = 0;
        } else {
            offset += field.end;
        }
    }
    if !text.is_empty() {
        out.push(Token::Text(n, text));
    }
}

fn tag(doc: &Document, n: NodeId) -> &str {
    doc.tree().element(n).map_or("", |e| doc.atoms().name(e.tag))
}

impl Model {
    pub(super) fn scan(&self, doc: &Document, root: NodeId, found: &mut Found) {
        let mut page = self.clone();
        if let Some(t) = doc.atoms().get("template") {
            let mut names = HashMap::new();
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
                found.errors.push(BindError::at(doc, n, error));
            }
            if !names.is_empty() {
                page.templates = Some(Rc::new(names));
            }
        }
        page.walk(doc, root, &mut Vec::new(), None, found);
    }

    fn definition(&self, doc: &Document, node: NodeId) -> Option<NodeId> {
        self.templates.as_ref()?.get(tag(doc, node)).copied()
    }

    // Keep ordinary siblings and their bindings intact. Adjacent blocks share
    // a range, so its insertion point is always a stable sibling or the end.
    pub(super) fn blocks(&self, doc: &Document, parent: NodeId, path: &mut Vec<u32>, found: &mut Found) -> bool {
        if !doc.tree().children(parent).any(|n| {
            let text = doc.tree().node(n).text().unwrap_or_default();
            has_control(text) || self.definition(doc, n).is_some() || tag(doc, n) == "template"
        }) {
            return false;
        }
        let mut tokens = Vec::new();
        let mut original = Vec::new();
        let mut depth = 0usize;
        for (i, n) in doc.tree().children(parent).enumerate() {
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
                    self.region(doc, parent, std::mem::take(&mut original), &tokens, found);
                    tokens.clear();
                }
                path.push(i as u32);
                self.walk(doc, n, path, None, found);
                path.pop();
            }
        }
        if !original.is_empty() {
            self.region(doc, parent, original, &tokens, found);
        }
        true
    }

    fn region(&self, doc: &Document, parent: NodeId, original: Vec<NodeId>, tokens: &[Token<'_>], found: &mut Found) {
        let mut compiler = Compiler {
            doc,
            events: vec![],
            stack: vec![],
            errors: &mut found.errors,
            budget: 65536,
        };
        match compiler.sequence(self, &mut &*tokens, None, 0, None) {
            Ok(program) => {
                let before = doc.tree().node(*original.last().unwrap()).next_sibling();
                found.regions.push(Region {
                    parent,
                    before,
                    original,
                    program,
                    events: compiler.events,
                });
            }
            Err(error) => found.errors.push(error),
        }
    }
}

struct Compiler<'a> {
    doc: &'a Document,
    events: Vec<Rc<str>>,
    stack: Vec<NodeId>,
    errors: &'a mut Vec<BindError>,
    budget: usize,
}

type SlotContent<'a> = Option<(&'a Model, NodeId)>;
type Body = Result<Vec<Part>, BindError>;

impl Compiler<'_> {
    fn children(&mut self, model: &Model, n: NodeId, scope: Option<&Scope>, slot: SlotContent<'_>) -> Body {
        let mut tokens = vec![];
        for c in self.doc.tree().children(n) {
            // A mounted select makes its own anonymous boxes.
            if tag(self.doc, n) == "select" && tag(self.doc, c).starts_with("ruin-") {
                continue;
            }
            tokenize(self.doc, c, &mut tokens);
        }
        self.sequence(model, &mut &tokens[..], scope, 0, slot)
    }

    fn sequence(
        &mut self,
        model: &Model,
        tokens: &mut &[Token<'_>],
        scope: Option<&Scope>,
        depth: usize,
        slot: SlotContent<'_>,
    ) -> Body {
        let doc = self.doc;
        let mut parts = Vec::new();
        while let Some((&token, tail)) = tokens.split_first() {
            if let Token::Control(n, body) = token {
                let error = |msg: &str| BindError::at(doc, n, format!("`{{{body}}}`: {msg}"));
                if depth > 0 && (body.starts_with('/') || body.starts_with("else")) {
                    break;
                }
                if depth >= 64 {
                    return Err(error("blocks are nested more than 64 levels deep"));
                }
                *tokens = tail;
                if let Some(condition) = after(body, "if") {
                    let mut condition = Some(condition);
                    let mut arms = vec![];
                    loop {
                        let test = condition
                            .map(|c| model.expr(doc, n, c, scope))
                            .transpose()
                            .map_err(|m| error(&m))?;
                        let branch = self.sequence(model, tokens, scope, depth + 1, slot)?;
                        arms.push((test, branch));
                        let Some((&Token::Control(_, next), rest)) = tokens.split_first() else {
                            return Err(error("missing `{/if}` in the same parent"));
                        };
                        *tokens = rest;
                        if next == "/if" {
                            break;
                        }
                        if condition.is_none() {
                            return Err(error("expected `{/if}` after `{else}`"));
                        }
                        condition = if next == "else" {
                            None
                        } else {
                            Some(
                                after(next, "else")
                                    .and_then(|s| after(s, "if"))
                                    .ok_or_else(|| error("expected `{else if condition}`, `{else}` or `{/if}`"))?,
                            )
                        };
                    }
                    parts.push(Part::If(arms));
                } else if let Some(header) = after(body, "for") {
                    let mut repeat = model.repeat(doc, n, header, scope).map_err(|m| error(&m))?;
                    let inner = model.shadow(&repeat.scope);
                    repeat.body = self.sequence(&inner, tokens, Some(&repeat.scope), depth + 1, slot)?;
                    let Some((&Token::Control(_, "/for"), rest)) = tokens.split_first() else {
                        return Err(error("missing `{/for}` in the same parent"));
                    };
                    *tokens = rest;
                    parts.push(Part::For(Box::new(repeat)));
                } else {
                    return Err(error("unexpected block marker"));
                }
                continue;
            }
            *tokens = tail;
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
                textarea: None,
                span: node.span,
                source: node.source,
                ops: vec![],
                children: vec![],
            };
            if let Token::Text(_, text) = token {
                piece.kind = NodeKind::Text(text.into());
                if text.contains('{') {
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
                if doc.attr(n, "data-for").is_some() {
                    return Err(BindError::at(
                        doc,
                        n,
                        "inside a block or component, wrap the row in `{for item in items}…{/for}`",
                    ));
                }
                if matches!(tag, "style" | "script") {
                    return Err(BindError::at(
                        doc,
                        n,
                        format!("put `<{tag}>` outside the block or component"),
                    ));
                }
                if let ("slot", Some((caller, host))) = (tag, slot) {
                    let content = if doc.tree().node(host).first_child().is_some() {
                        self.children(caller, host, scope, None)?
                    } else {
                        self.children(model, n, scope, None)?
                    };
                    parts.extend(content);
                    continue;
                }
                let mut attrs = Found::default();
                model.attrs(doc, n, &[], scope, &mut attrs);
                self.errors.append(&mut attrs.errors);
                for (_, _, op) in attrs.steps {
                    let event: Option<Rc<str>> = match &op {
                        Op::On(call) => Some(call.event.clone()),
                        Op::Checked(_) | Op::Value(_) if model.writer(&op).is_some() => Some("edited".into()),
                        _ => None,
                    };
                    if let Some(e) = event
                        && !self.events.contains(&e)
                    {
                        self.events.push(e);
                    }
                    piece.ops.push(op);
                }
                if let Some(def) = model.definition(doc, n) {
                    if self.stack.contains(&def) || self.stack.len() >= 32 {
                        return Err(BindError::at(doc, n, format!("recursive template `{tag}`")));
                    }
                    self.stack.push(def);
                    let instance = model.instance(doc, n).map_err(|m| BindError::at(doc, n, m))?;
                    piece.children = self.children(&instance, def, scope, Some((model, n)))?;
                    self.stack.pop();
                } else if tag == "textarea" {
                    piece.textarea = doc.value(n).map(str::to_owned);
                } else if !tag.starts_with("ruin-") && tag != "input" {
                    piece.children = self.children(model, n, scope, slot)?;
                }
            }
            parts.push(Part::Node(Box::new(piece)));
        }
        Ok(parts)
    }
}
