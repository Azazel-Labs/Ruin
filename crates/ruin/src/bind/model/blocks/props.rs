//! Resolve a component's inputs to expressions at bind time. An item passed
//! whole is still an item when the component reads its fields or calls a handler.
use super::*;

impl Model {
    pub(in crate::bind::model) fn parse_local(&self, src: &str) -> Result<Expr, String> {
        let mut e = expr::parse(src, &self.shared.sites).map_err(|e| e.to_string())?;
        if let Some(props) = &self.props {
            // A chain of components passing `x + x` must not double its
            // expression tree at every level without a bound.
            substitute(&mut e, props, &mut 4096)?;
        }
        Ok(e)
    }

    pub(super) fn instance(&self, doc: &Document, n: NodeId) -> Result<Model, String> {
        let mut props = HashMap::new();
        for a in &doc.tree().element(n).unwrap().attrs {
            let name = doc.atoms().name(a.name);
            if !Self::is_name(name) {
                continue;
            }
            let value = a.value.as_str();
            let mut rest = value;
            let mut parts = vec![];
            while let Some(field) = markup::next(rest)? {
                if field.open > 0 {
                    parts.push(Expr::Lit(rest[..field.open].into()));
                }
                parts.push(self.parse_local(field.body)?);
                rest = &rest[field.end..];
            }
            if !rest.is_empty() || parts.is_empty() {
                parts.push(Expr::Lit(rest.into()));
            }
            let input = if parts.len() == 1 {
                parts.pop().unwrap()
            } else {
                parts.into_iter().fold(Expr::Lit("".into()), |a, b| {
                    Expr::Bin(expr::Op::Add, Box::new(a), Box::new(b))
                })
            };
            props.insert(name.to_owned(), input);
        }
        Ok(Model {
            props: Some(Rc::new(props)),
            ..self.clone()
        })
    }

    pub(super) fn shadow(&self, scope: &Scope) -> Model {
        let mut inner = self.clone();
        if let Some(props) = &mut inner.props {
            let props = Rc::make_mut(props);
            props.remove(&*scope.item);
            if let Some(index) = &scope.index {
                props.remove(&**index);
            }
        }
        inner
    }

    pub(super) fn repeat(
        &self,
        doc: &Document,
        n: NodeId,
        header: &str,
        outer: Option<&Scope>,
    ) -> Result<Repeat, String> {
        let (src, key) = header.split_once(" key ").map_or((header, None), |(s, k)| (s, Some(k)));
        let bad = || "write `{for item in items}` or `{for item, i in items key item.id}`".to_owned();
        let (names, list) = src.split_once(" in ").ok_or_else(bad)?;
        let (item, index) = names
            .split_once(',')
            .map_or((names.trim(), None), |(x, i)| (x.trim(), Some(i.trim())));
        if !Self::is_name(item) || index.is_some_and(|i| !Self::is_name(i) || i == item) {
            return Err(bad());
        }
        let expr = self.parse_local(list.trim())?;
        let Expr::Name(name, field) = &expr else {
            return Err(bad());
        };
        let (mut scope, field) = if field.is_some() || outer.is_some_and(|s| *s.item == **name) {
            self.check(doc, n, &expr, outer)?;
            (
                Scope {
                    outer: None,
                    item: item.into(),
                    index: index.map(Into::into),
                    list: list.trim().into(),
                    slot: u32::MAX,
                },
                Some(expr),
            )
        } else {
            (self.scope_of(doc, n, &format!("{names} in {name}"))?, None)
        };
        scope.outer = outer.cloned().map(Rc::new);
        let key = key
            .map(|src| self.shadow(&scope).expr(doc, n, src, Some(&scope)))
            .transpose()?;
        Ok(Repeat {
            scope,
            key,
            field,
            body: vec![],
        })
    }
}

fn substitute(e: &mut Expr, props: &HashMap<String, Expr>, remaining: &mut usize) -> Result<(), String> {
    let mut sub = |e: &mut Expr| substitute(e, props, remaining);
    match e {
        Expr::Name(name, field) => {
            if let Some(input) = props.get(&**name) {
                let mut size = 0;
                expr::walk(input, &mut |_| size += 1);
                *remaining = remaining
                    .checked_sub(size)
                    .ok_or("expanded component expression is too large")?;
                let mut input = input.clone();
                if let Some(f) = field {
                    let Expr::Name(_, path) = &mut input else {
                        return Err(format!("`{name}` has no field `{f}`"));
                    };
                    *path = Some(path.as_ref().map_or_else(|| f.clone(), |p| format!("{p}.{f}")));
                }
                *e = input;
            }
        }
        Expr::Lit(_) => {}
        Expr::Not(a) | Expr::Neg(a) => sub(a)?,
        Expr::Bin(_, a, b) => {
            sub(a)?;
            sub(b)?;
        }
        Expr::If(a, b, c) => {
            sub(a)?;
            sub(b)?;
            sub(c)?;
        }
        Expr::Call(_, args) | Expr::App { args, .. } => args.iter_mut().try_for_each(sub)?,
        Expr::Translate { key, attribute, args } => {
            sub(key)?;
            if let Some(a) = attribute {
                sub(a)?;
            }
            for (_, a) in args {
                sub(a)?;
            }
        }
    }
    Ok(())
}
