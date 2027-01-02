//! The same expression syntax in text, attributes, and control flow.
use super::*;

pub(super) struct Field<'a> {
    pub open: usize,
    pub body: &'a str,
    pub end: usize,
}

// Quoted braces belong to the expression.
pub(super) fn next(text: &str) -> Result<Option<Field<'_>>, String> {
    let Some(open) = text.find('{') else { return Ok(None) };
    if text[open..].starts_with("{{") {
        return Err(crate::dom::markup::old_braces(&text[open..]));
    }
    let start = open + 1;
    let mut quote = None;
    for (offset, c) in text[start..].char_indices() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else if matches!(c, '\'' | '"') {
            quote = Some(c);
        } else if c == '}' {
            let close = start + offset;
            return Ok(Some(Field {
                open,
                body: &text[start..close],
                end: close + 1,
            }));
        }
    }
    Err(format!("`{{` with no `}}` in \"{}\"", text.trim()))
}

impl Model {
    pub(super) fn segments(
        &self,
        doc: &Document,
        node: NodeId,
        mut text: &str,
        scope: Option<&Scope>,
    ) -> Result<Vec<Seg>, String> {
        let mut segs = Vec::new();
        while let Some(field) = next(text)? {
            if field.open > 0 {
                segs.push(Seg::Lit(text[..field.open].into()));
            }
            let expr = self
                .expr(doc, node, field.body, scope)
                .map_err(|m| format!("`{}`: {m}", &text[field.open..field.end]))?;
            segs.push(Seg::Expr(expr));
            text = &text[field.end..];
        }
        if !text.is_empty() {
            segs.push(Seg::Lit(text.into()));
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
                && value.contains('{')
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
                        // In a loop too: what isn't an item of it is the model's.
                        let own = matches!(name.place.get(), Place::Model(_) | Place::Optional(_));
                        if field.is_none() && (own || name.binding.is_some()) {
                            self.used(doc, node, name, Used::Edited);
                        }
                    }
                    self.tell_one_way(doc, node, &op, value, scope);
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
                .ok_or("give a single expression in braces")?;
            let (kind, part) = name.split_once(':').unwrap();
            if part.is_empty() {
                return Err("give a name after the colon".into());
            }
            return Ok(Some(match kind {
                "on" => return self.calls(doc, node, part, field.body, scope).map(|c| c.map(Op::On)),
                "class" => Op::Class(part.into(), read(field.body)?),
                _ => style(part, field.body)?,
            }));
        }
        if let Some(why) = crate::dom::markup::old_binding(tag, name, value) {
            return Err(why);
        }
        if !value.contains('{') || name.starts_with("on") {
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
