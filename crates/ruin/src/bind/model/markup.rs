//! The same expression syntax in text, attributes, and control flow.
use super::*;
use crate::dom::markup::{braces_end, braces_start};

pub(super) struct Field<'a> {
    pub open: usize,
    pub body: &'a str,
    pub end: usize,
    /// What's between `{{raw}}` and `{{/raw}}`, which is text. There's no expression then.
    pub raw: Option<&'a str>,
}

/// What `text` has in double braces, in order, until one that's wrong. The places are in `text`.
pub(super) struct Fields<'a> {
    text: &'a str,
    at: usize,
    /// There's no `{{/raw}}` after `at`, so it isn't looked for again.
    no_raw: bool,
}

pub(super) fn fields(text: &str) -> Fields<'_> {
    Fields {
        text,
        at: 0,
        no_raw: false,
    }
}

/// The first of them.
pub(super) fn next(text: &str) -> Result<Option<Field<'_>>, String> {
    fields(text).next().transpose()
}

impl<'a> Iterator for Fields<'a> {
    type Item = Result<Field<'a>, String>;

    fn next(&mut self) -> Option<Self::Item> {
        let text = self.text;
        let open = self.at + braces_start(&text[self.at..])?;
        if !self.no_raw
            && let Some(after) = text[open..].strip_prefix("{{raw}}")
        {
            if let Some(len) = after.find("{{/raw}}") {
                self.at = open + "{{raw}}".len() + len + "{{/raw}}".len();
                return Some(Ok(Field {
                    open,
                    body: "",
                    end: self.at,
                    raw: Some(&after[..len]),
                }));
            }
            self.no_raw = true;
        }
        let found = expression(text, open);
        self.at = found.as_ref().map_or(text.len(), |f| f.end);
        Some(found)
    }
}

/// Whether `text` has a binding whose value isn't there until a model gives it one: `{{item.icon}}`, but not `{{1}}`, nor
/// braces that are no expression.
pub(crate) fn asks_for_a_value(text: &str) -> bool {
    let sites = Cell::new(0);
    let asks = |field: Field<'_>| {
        let mut asks = false;
        if let Ok(e) = expr::parse(field.body, &sites) {
            expr::walk(&e, &mut |e| asks |= matches!(e, Expr::Name(..) | Expr::App { .. }));
        }
        asks
    };
    fields(text).map_while(Result::ok).filter(|f| f.raw.is_none()).any(asks)
}

/// The expression in the braces that open at `open`.
fn expression(text: &str, open: usize) -> Result<Field<'_>, String> {
    let end = braces_end(text, open).ok_or_else(|| {
        format!(
            "`{{{{` with no `}}}}` in \"{}\": write `{{{{'{{{{'}}}}` to show two braces",
            text[open..].trim()
        )
    })?;
    Ok(Field {
        open,
        body: &text[open + 2..end - 2],
        end,
        raw: None,
    })
}

impl Model {
    pub(super) fn segments(
        &self,
        doc: &Document,
        node: NodeId,
        text: &str,
        scope: Option<&Scope>,
    ) -> Result<Vec<Seg>, String> {
        let mut segs = Vec::new();
        let mut from = 0;
        for field in fields(text) {
            let field = field?;
            if field.open > from {
                segs.push(Seg::Lit(text[from..field.open].into()));
            }
            if let Some(raw) = field.raw {
                segs.push(Seg::Lit(raw.into()));
            } else {
                let expr = self.expr(doc, node, field.body, scope).map_err(|m| {
                    let whole = &text[field.open..field.end];
                    if matches!(field.body, "raw" | "/raw") {
                        return format!("`{whole}`: write `{{{{raw}}}}` and `{{{{/raw}}}}` in the same text, around what has double braces");
                    }
                    if field.body.trim_start().strip_prefix("let").is_some_and(|b| b.starts_with(char::is_whitespace)) {
                        return format!("`{whole}`: it goes between elements, before what reads the name");
                    }
                    format!("`{whole}`: {m}")
                })?;
                segs.push(Seg::Expr(expr));
            }
            from = field.end;
        }
        if from < text.len() {
            segs.push(Seg::Lit(text[from..].into()));
        }
        Ok(segs)
    }

    pub(super) fn attrs(
        &self,
        doc: &Document,
        node: NodeId,
        scope: Option<&Scope>,
        component: Option<&Model>,
        found: &mut Found,
    ) {
        let atoms = doc.atoms();
        let Some(e) = doc.tree().element(node) else { return };
        for a in e.attrs.iter() {
            let name = atoms.name(a.name);
            if name.starts_with("bind:") {
                if component.is_none() {
                    found.errors.push(BindError::at(
                        doc,
                        node,
                        format!("use `{name}` on a component template instance"),
                    ));
                }
                continue;
            }
            // An emitted event has already been wired to its source inside the template.
            if let Some(event) = name.strip_prefix("on:")
                && component
                    .and_then(|m| m.component.as_deref())
                    .is_some_and(|c| c.emits(event))
            {
                continue;
            }
            let value = a.value.as_str();
            let attr = Attr {
                doc,
                node,
                scope,
                name,
                value,
                tag: atoms.name(e.tag),
            };
            // The child has already checked its input at each use, including
            // any defaults. Keeping that value on its host for selectors
            // mustn't add an unconditional read to the wrapper's interface.
            let mirror;
            let model = if component
                .and_then(|m| m.props.as_ref()?.get(name))
                .is_some_and(blocks::Input::was_read)
                && braces_start(value).is_some()
            {
                mirror = Model {
                    reflecting: true,
                    ..self.clone()
                };
                &mirror
            } else {
                self
            };
            match model.attribute(&attr) {
                Ok(None) => continue,
                Ok(Some(op)) => {
                    if let Op::Value(Expr::Name(name, field)) | Op::Checked(Expr::Name(name, field)) = &op {
                        if let Some(binding) = &name.binding {
                            binding.set(true);
                        }
                        self.write_back(doc, node, name, field.is_some());
                        // In a loop too: what isn't an item of it is the model's.
                        let own = matches!(name.place.get(), Place::Model(_) | Place::Optional(_));
                        if field.is_none() && own {
                            self.used(doc, node, name, Used::Edited);
                        }
                        self.tell_one_way(doc, node, &op, value);
                    }
                    found.steps.push((node, op));
                }
                Err(m) => found
                    .errors
                    .push(BindError::at(doc, node, format!("`{name}=\"{value}\"`: {m}"))),
            }
        }
    }

    fn attribute(&self, a: &Attr<'_>) -> Result<Option<Op>, String> {
        let Attr {
            doc,
            node,
            scope,
            name,
            value,
            tag,
        } = *a;
        let read = |src| self.expr(doc, node, src, scope);
        let style = |property: &str, src| {
            crate::style::with_declaration("", property, Some("inherit"))
                .map_err(|p| StyleError::from_problem(p).to_string())?;
            read(src).map(|e| Op::Style(Rc::new(Style::new(property, e))))
        };
        // An event is a call to make later, never a function run while drawing.
        if name.starts_with("on:") || name.starts_with("class:") || name.starts_with("style:") {
            let field = next(value)?
                .filter(|s| s.open == 0 && s.end == value.len())
                .ok_or("give one expression in double braces, as in `{{ready}}`")?;
            let (kind, part) = name.split_once(':').unwrap();
            if part.is_empty() {
                return Err("give a name after the colon".into());
            }
            return Ok(Some(match kind {
                "on" => {
                    let calls = self.calls(doc, node, part, field.body, scope)?;
                    return Ok((!calls.is_empty()).then_some(Op::On(calls)));
                }
                "class" => Op::Class(part.into(), read(field.body)?),
                _ => style(part, field.body)?,
            }));
        }
        if let Some(why) = crate::dom::markup::old_binding(tag, name, value) {
            return Err(why);
        }
        if braces_start(value).is_none() || name.starts_with("on") {
            return Ok(None);
        }
        let mut parts = self.segments(doc, node, value, scope)?;
        let control = matches!(tag, "input" | "select" | "textarea");
        if parts.len() == 1 && matches!(parts[0], Seg::Expr(_)) {
            let Some(Seg::Expr(e)) = parts.pop() else {
                unreachable!()
            };
            return Ok(Some(match name {
                "value" if control => Op::Value(e),
                "checked" if tag == "input" => Op::Checked(e),
                _ => Op::Attr(name.into(), e),
            }));
        }
        Ok(Some(Op::Interpolated(name.into(), parts)))
    }
}

struct Attr<'a> {
    doc: &'a Document,
    node: NodeId,
    scope: Option<&'a Scope>,
    name: &'a str,
    value: &'a str,
    tag: &'a str,
}
