//! Resolve a component's inputs to expressions at bind time. An item passed
//! whole is still an item when the component reads its fields or calls a handler.
use super::*;

#[derive(Clone)]
pub(in crate::bind::model) struct Input {
    pub(super) value: Expr,
    read: Rc<Cell<bool>>,
    /// It was written as an attribute, whose name is lowercase whatever it was written as.
    attribute: bool,
}

/// The input of `props` that a template reads as `name`: `{{showHealth}}` is the attribute `showHealth`, which is
/// `showhealth` in the tree.
pub(super) fn input_of<'a>(props: &'a HashMap<String, Input>, name: &str) -> Option<&'a Input> {
    props.get(name).or_else(|| {
        let capitals = name.bytes().any(|c| c.is_ascii_uppercase());
        let lower = capitals.then(|| name.to_ascii_lowercase())?;
        props.get(&lower).filter(|i| i.attribute)
    })
}

impl Input {
    pub(super) fn new(value: Expr) -> Self {
        Self {
            value,
            read: Rc::default(),
            attribute: false,
        }
    }

    pub(in crate::bind::model) fn was_read(&self) -> bool {
        self.read.get()
    }
}

impl Model {
    pub(in crate::bind::model) fn parse_local(&self, src: &str) -> Result<Expr, String> {
        let mut e = expr::parse(src, &self.shared.sites).map_err(|e| e.to_string())?;
        self.resolve(&mut e)?;
        Ok(e)
    }

    /// Puts what the component's inputs and its own values are in place of their names.
    pub(in crate::bind::model) fn resolve(&self, e: &mut Expr) -> Result<(), String> {
        if let Some(props) = &self.props {
            // A chain of components passing `x + x` must not double its
            // expression tree at every level without a bound.
            substitute(e, props, self.component.as_deref(), &mut 4096)?;
            // Each takes room on the stack where it's worked out.
            if expr::levels(e) > 2 * expr::MOST_OPERATORS {
                return Err("expanded component expression is too deep".into());
            }
        }
        let mut missing = false;
        expr::walk(e, &mut |part| {
            missing |= matches!(part, Expr::Name(n, _) if &**n == "$event");
        });
        if missing {
            return Err("use `$event` in a listener for a component event with a payload".into());
        }
        Ok(())
    }

    pub(super) fn instance(&self, doc: &Document, n: NodeId, def: NodeId) -> Result<Model, String> {
        let mut props = HashMap::new();
        for a in &doc.tree().element(n).unwrap().attrs {
            let attr = doc.atoms().name(a.name);
            let binding = attr.strip_prefix("bind:");
            let name = binding.unwrap_or(attr);
            if binding.is_some() && !Self::is_name(name) {
                return Err("give `bind:` a component input name, as in `bind:value`".into());
            }
            if !Self::is_name(name) {
                continue;
            }
            let value = a.value.as_str();
            let mut from = 0;
            let mut parts = vec![];
            for field in markup::fields(value) {
                let field = field?;
                if field.open > from {
                    parts.push(Expr::Lit(value[from..field.open].into()));
                }
                parts.push(match field.raw {
                    Some(raw) => Expr::Lit(raw.into()),
                    None => self.parse_local(field.body)?,
                });
                from = field.end;
                if parts.len() > expr::MOST_OPERATORS {
                    return Err(format!("`{attr}` has more than {} values", expr::MOST_OPERATORS / 2));
                }
            }
            if from < value.len() || parts.is_empty() {
                parts.push(Expr::Lit(value[from..].into()));
            }
            let input = if parts.len() == 1 {
                parts.pop().unwrap()
            } else {
                parts.into_iter().fold(Expr::Lit("".into()), |a, b| {
                    Expr::Bin(expr::Op::Add, Box::new(a), Box::new(b))
                })
            };
            let mut input = input;
            if binding.is_some() {
                let bad = || format!("give `{attr}` a writable name or field in double braces");
                let Expr::Name(target, path) = &mut input else {
                    return Err(bad());
                };
                match self.shared.names.borrow().get(target) {
                    // An item of a loop is found once it's shown.
                    _ if target.level != 0 || matches!(target.place.get(), Place::Own(..)) => {}
                    Some(Source::Data(var, _)) if var.with(|d| d.writable(path.as_deref())) => {}
                    Some(Source::Value { .. }) if path.is_none() => {}
                    None if self.shared.late.get() => {}
                    _ => return Err(bad()),
                }
                target.binding.get_or_insert_with(Rc::default);
            }
            let input = Input {
                attribute: true,
                ..Input::new(input)
            };
            if props.insert(name.to_owned(), input).is_some() {
                return Err(format!("give `{name}` only once, with or without `bind:`"));
            }
        }
        Ok(Model {
            props: Some(Rc::new(props)),
            component: Some(Rc::new(Instance::new(self, doc, n, def)?)),
            ..self.clone()
        })
    }

    pub(super) fn shadow(&self, scope: &Scope) -> Model {
        let mut inner = self.clone();
        // Capture where a name was declared before passing it into a component.
        // A slot may introduce more loops between the caller and the expression.
        let props = Rc::make_mut(inner.props.get_or_insert_with(Rc::default));
        for name in std::iter::once(&scope.item).chain(&scope.index) {
            props.insert(
                name.to_string(),
                Input::new(Expr::Name(Name::local(&**name, scope.level), None)),
            );
        }
        inner
    }

    // A filled slot can hide the only use of an input or event. Read names in the
    // fallback without installing bindings or requiring its page values.
    pub(super) fn fallback_names(&self, doc: &Document, slot: NodeId) {
        let Some(props) = &self.props else { return };
        if doc.tree().node(slot).first_child().is_none() {
            return;
        }
        let read = |src: &str| {
            for step in expr::steps(src, &Cell::new(0)).unwrap_or_default() {
                let (expr::Step::Call(e) | expr::Step::Set(_, e)) = step;
                expr::walk(&e, &mut |e| {
                    if let Expr::Name(name, _) = e
                        && let Some(input) = input_of(props, name)
                    {
                        input.read.set(true);
                    }
                });
            }
        };
        let fields = |text: &str| {
            if props.is_empty() {
                return;
            }
            for field in markup::fields(text).map_while(Result::ok) {
                let body = field.body.trim();
                if let Some((_, list)) = after(body, "for").and_then(|s| s.split_once(" in ")) {
                    if let Some((src, key)) = list.split_once(" key ") {
                        read(src);
                        read(key);
                    } else {
                        read(list);
                    }
                } else {
                    let named = after(body, "let").and_then(named::parts);
                    let body = named.map_or(after(body, "else").unwrap_or(body), |(_, value)| value);
                    read(after(body, "if").unwrap_or(body));
                }
            }
        };
        for n in doc.tree().descendants(slot) {
            let node = doc.tree().node(n);
            if let Some(text) = node.text() {
                fields(text);
            } else if let Some(e) = node.element() {
                for a in &e.attrs {
                    if doc.atoms().name(a.name).starts_with("on:")
                        && let Some(instance) = &self.component
                    {
                        instance.fallback_event(doc, &a.value);
                    }
                    fields(&a.value);
                }
            }
        }
    }

    pub(super) fn unknown_input(&self, doc: &Document, host: NodeId, name: &str) -> BindError {
        let wanted = self.component.as_ref().map(|c| c.wanted.borrow());
        let candidates = wanted.iter().flat_map(|names| names.iter().map(String::as_str));
        let help = crate::dom::diag::suggest(name, candidates).map_or_else(
            || format!("check its spelling or use `data-{name}` for application data"),
            |candidate| format!("did you mean `{candidate}`?"),
        );
        BindError::at(
            doc,
            host,
            format!("unknown input `{name}` on `<{}>`: {help}", tag(doc, host)),
        )
    }

    pub(super) fn check_inputs(&self, doc: &Document, n: NodeId, errors: &mut Vec<BindError>) {
        let Some(props) = &self.props else { return };
        for attr in &doc.tree().element(n).unwrap().attrs {
            let name = doc.atoms().name(attr.name);
            if let Some(key) = name.strip_prefix("bind:") {
                if let Some(Input {
                    value: Expr::Name(target, _),
                    ..
                }) = props.get(key)
                    && target.binding.as_ref().is_some_and(|b| !b.get())
                {
                    errors.push(BindError::at(
                        doc,
                        n,
                        format!("`{name}` needs an editable control in the template"),
                    ));
                }
                continue;
            }
            if !crate::dom::markup::is_known_attribute(name) && !props.get(name).is_some_and(Input::was_read) {
                errors.push(self.unknown_input(doc, n, name));
            }
        }
    }

    pub(super) fn repeat(
        &self,
        doc: &Document,
        n: NodeId,
        header: &str,
        outer: Option<&Scope>,
    ) -> Result<Repeat, String> {
        let (src, key) = header.split_once(" key ").map_or((header, None), |(s, k)| (s, Some(k)));
        let bad = || "write `{{for item in items}}` or `{{for item, i in items key item.id}}`".to_owned();
        let (names, list) = src.split_once(" in ").ok_or_else(bad)?;
        let (item, index) = names
            .split_once(',')
            .map_or((names.trim(), None), |(x, i)| (x.trim(), Some(i.trim())));
        if !Self::is_name(item) || index.is_some_and(|i| !Self::is_name(i) || i == item) {
            return Err(bad());
        }
        let expr = self.parse_local(list.trim())?;
        let root = match &expr {
            Expr::Name(name, _) if name.level == 0 && !matches!(name.place.get(), Place::Own(..)) => {
                Some(name.to_string().into())
            }
            Expr::Name(name, _) => std::iter::successors(outer, |s| s.outer.as_deref())
                .find(|s| s.level == name.level)
                .and_then(|s| s.root.clone()),
            _ => None,
        };
        let (slot, field, list) = match &expr {
            Expr::Name(name, None)
                if name.level == 0 && name.not_given.is_none() && !matches!(name.place.get(), Place::Own(..)) =>
            {
                (self.list_slot(doc, n, name)?, None, name.to_string().into())
            }
            Expr::Name(..) | Expr::Choice(_) => {
                self.check(doc, n, &expr, outer)?;
                (Slot::MAX, Some(expr), list.trim().into())
            }
            _ => return Err(bad()),
        };
        let scope = Scope {
            outer: outer.cloned().map(Rc::new),
            level: outer.map_or(1, |s| s.level + 1),
            item: item.into(),
            index: index.map(Into::into),
            list,
            root,
            slot,
        };
        let key = key
            .map(|src| self.shadow(&scope).expr(doc, n, src, Some(&scope)))
            .transpose()?;
        Ok(Repeat {
            scope,
            key,
            field,
            body: vec![],
            empty: vec![],
            watch: Default::default(),
        })
    }
}

/// Puts what each input is where the template reads it. In `component`, a name that isn't one is marked as not given.
fn substitute(
    e: &mut Expr,
    props: &HashMap<String, Input>,
    component: Option<&Instance>,
    remaining: &mut usize,
) -> Result<(), String> {
    let mut sub = |e: &mut Expr| substitute(e, props, component, remaining);
    match e {
        Expr::Name(name, field) => {
            if let Some(input) = input_of(props, name) {
                input.read.set(true);
                let input = &input.value;
                let mut size = 0;
                expr::walk(input, &mut |_| size += 1);
                *remaining = remaining
                    .checked_sub(size)
                    .ok_or("expanded component expression is too large")?;
                *e = match field {
                    Some(f) => project_field(input.clone(), name, f)?,
                    None => input.clone(),
                };
            } else if let Some(component) = component.filter(|c| c.inspecting.is_none()) {
                name.not_given = Some(component.not_given(name));
            }
        }
        // Choices already contain the caller's resolved names.
        Expr::Lit(_) | Expr::Choice(_) | Expr::Null => {}
        Expr::Not(a) | Expr::Neg(a) => sub(a)?,
        Expr::Bin(_, a, b) | Expr::Fallback(a, b, _) => {
            sub(a)?;
            sub(b)?;
        }
        Expr::If(a, b, c) => {
            sub(a)?;
            sub(b)?;
            sub(c)?;
        }
        Expr::Call(_, args) | Expr::App { args, .. } | Expr::List(args) => args.iter_mut().try_for_each(sub)?,
        Expr::Object(fields) => fields.iter_mut().try_for_each(|(_, e)| sub(e))?,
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

// Compile the field paths once. Guard each record by its own presence so
// `{{player.name}}` never borrows the name of a different player.
fn project_field(mut input: Expr, name: &str, field: &str) -> Result<Expr, String> {
    match &mut input {
        Expr::Name(target, path) => {
            if &**target != name || path.is_some() {
                target.input_path = Some(path::spelled(name, Some(field)).into());
            }
            *path = Some(
                path.as_ref()
                    .map_or_else(|| field.to_owned(), |p| format!("{p}.{field}")),
            );
        }
        Expr::Fallback(..) => {
            let mut choices = vec![];
            alternatives(input, None, name, field, &mut choices)?;
            return Ok(Expr::Choice(choices));
        }
        Expr::Choice(choices) => {
            let mut next = Vec::with_capacity(choices.len());
            for choice in choices.drain(..) {
                next.push(expr::Choice {
                    guard: choice.guard,
                    field: project_field(choice.field, name, field)?,
                });
            }
            *choices = next;
        }
        Expr::Object(fields) => {
            let (first, rest) = match field.split_once('.') {
                Some((first, rest)) => (first, Some(rest)),
                None => (field, None),
            };
            let Some(at) = fields.iter().position(|(n, _)| n == first) else {
                return Err(format!(
                    "`{name}` has no field `{first}`: write `{first}: null` in the object for none"
                ));
            };
            let value = fields.swap_remove(at).1;
            return match rest {
                Some(rest) => project_field(value, first, rest),
                None => Ok(value),
            };
        }
        // Nothing has nothing in it.
        Expr::Null => {}
        _ => return Err(format!("`{name}` has no field `{field}`")),
    }
    Ok(input)
}

fn alternatives(
    input: Expr,
    default: Option<Rc<str>>,
    name: &str,
    field: &str,
    out: &mut Vec<expr::Choice>,
) -> Result<(), String> {
    if let Expr::Fallback(a, b, text) = input {
        alternatives(*a, Some(text), name, field, out)?;
        alternatives(*b, default, name, field, out)?;
    } else {
        out.push(expr::Choice {
            guard: default.map(|text| (input.clone(), text)),
            field: project_field(input, name, field)?,
        });
    }
    Ok(())
}
