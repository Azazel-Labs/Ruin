//! The same expression syntax in text, attributes, and control flow.
use super::*;

pub(super) struct Field<'a> {
    pub open: usize,
    pub body: &'a str,
    pub end: usize,
    pub legacy: bool,
}

// A brace inside a quoted string belongs to the expression. Double braces
// still read pages made with earlier releases, but never introduce blocks.
pub(super) fn next(text: &str) -> Result<Option<Field<'_>>, String> {
    let Some(open) = text.find('{') else { return Ok(None) };
    let legacy = text[open..].starts_with("{{");
    let width = if legacy { 2 } else { 1 };
    let start = open + width;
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
            if legacy && !text[close..].starts_with("}}") {
                break;
            }
            return Ok(Some(Field {
                open,
                body: &text[start..close],
                end: close + width,
                legacy,
            }));
        }
    }
    let (left, right) = if legacy { ("{{", "}}") } else { ("{", "}") };
    Err(format!("`{left}` with no `{right}` in \"{}\"", text.trim()))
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

    pub(super) fn attrs(&self, doc: &Document, node: NodeId, path: &[u32], scope: Option<&Scope>, found: &mut Found) {
        let atoms = doc.atoms();
        let Some(e) = doc.tree().element(node) else { return };
        for a in e.attrs.iter() {
            let name = atoms.name(a.name);
            let value = a.value.as_str();
            let attr = Attr {
                doc,
                node,
                scope,
                name,
                value,
                tag: atoms.name(e.tag),
            };
            match self.attribute(&attr) {
                Ok(None) => continue,
                Ok(Some(op)) => {
                    if let (None, Op::Value(Expr::Name(name, None)) | Op::Checked(Expr::Name(name, None))) =
                        (scope, &op)
                    {
                        self.used(doc, node, name, Used::Edited);
                    }
                    self.tell_one_way(doc, node, &op, value, scope);
                    found.push(scope, node, path, op);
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
                .filter(|s| !s.legacy && s.open == 0 && s.end == value.len())
                .ok_or("give a single expression in braces")?;
            let (kind, part) = name.split_once(':').unwrap();
            if part.is_empty() {
                return Err("give a name after the colon".into());
            }
            return Ok(Some(match kind {
                "on" => Op::On(self.calls(doc, node, part, field.body, scope)?),
                "class" => Op::Class(part.into(), read(field.body)?),
                _ => style(part, field.body)?,
            }));
        }
        if let Some(what) = name.strip_prefix("data-") {
            let legacy = match what {
                "t" => Some(Op::T(value.into())),
                "if" => Some(Op::Show(read(value)?)),
                "value" => Some(Op::Value(read(value)?)),
                "checked" => Some(Op::Checked(read(value)?)),
                _ if what.starts_with("class-") => Some(Op::Class(what[6..].into(), read(value)?)),
                _ if what.starts_with("attr-") => Some(Op::Attr(what[5..].into(), read(value)?)),
                _ if what.starts_with("style-") => Some(style(&what[6..], value)?),
                _ if what.starts_with("on-") => Some(Op::On(self.calls(doc, node, &what[3..], value, scope)?)),
                _ => None,
            };
            if legacy.is_some() {
                return Ok(legacy);
            }
        }
        if !value.contains('{') || value.contains("{{") || name.starts_with("on") {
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
