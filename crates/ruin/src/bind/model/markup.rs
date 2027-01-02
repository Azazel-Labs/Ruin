//! The same expression syntax in text, attributes, and control flow.
use super::*;

pub(super) struct Field<'a> {
    pub open: usize,
    pub body: &'a str,
    pub end: usize,
    /// What's between `{raw}` and `{/raw}`, which is text. There's no expression then.
    pub raw: Option<&'a str>,
}

/// Whether `body`, which was in braces, is JSON's or code's: a name in double quotes and a colon.
fn is_json(body: &str) -> bool {
    let name = body.trim_start().strip_prefix('"').and_then(|s| s.split_once('"'));
    name.is_some_and(|(_, rest)| rest.trim_start().starts_with(':'))
}

/// What `text` has in braces, in order, until one that's wrong. The places are in `text`.
pub(super) struct Fields<'a> {
    text: &'a str,
    at: usize,
    /// There's no `{/raw}` after `at`, so it isn't looked for again.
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
        let open = self.at + text[self.at..].find('{')?;
        if !self.no_raw
            && let Some(after) = text[open..].strip_prefix("{raw}")
        {
            if let Some(len) = after.find("{/raw}") {
                self.at = open + "{raw}".len() + len + "{/raw}".len();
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

/// The expression in the braces that open at `open`. Quoted braces belong to it, and so do an object's.
fn expression(text: &str, open: usize) -> Result<Field<'_>, String> {
    if text[open..].starts_with("{{") {
        return Err(crate::dom::markup::old_braces(&text[open..]));
    }
    let start = open + 1;
    let (mut quote, mut inside) = (None, 0);
    for (offset, c) in text[start..].char_indices() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else if matches!(c, '\'' | '"') {
            quote = Some(c);
        } else if c == '{' {
            inside += 1;
        } else if c == '}' && inside > 0 {
            inside -= 1;
        } else if c == '}' {
            let close = start + offset;
            return Ok(Field {
                open,
                body: &text[start..close],
                end: close + 1,
                raw: None,
            });
        }
    }
    Err(format!(
        "`{{` with no `}}` in \"{}\": write `{{'{{'}}` to show one",
        text[open..].trim()
    ))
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
                    if is_json(field.body) {
                        let shown = if whole.len() > 80 { "{…}" } else { whole };
                        return format!(
                            "`{shown}` is JSON: write `{{json({shown})}}`, or put `{{raw}}` before it and `{{/raw}}` after"
                        );
                    }
                    if matches!(field.body, "raw" | "/raw") {
                        return format!("`{whole}`: write `{{raw}}` and `{{/raw}}` in the same text, around what has braces");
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
        if !value.contains('{') || name.starts_with("on") {
            return Ok(None);
        }
        let mut parts = self.segments(doc, node, value, scope)?;
        let control = matches!(tag, "input" | "select" | "textarea") || doc.is_code_editor(node);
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
