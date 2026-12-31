//! Only the chosen arm and current rows have live nodes. A retained branch
//! keeps its inputs, focus, and function results across changes to its values.
use super::*;
use crate::bind::Record;

impl Region {
    pub(in crate::bind::model) fn bind(
        self,
        model: &Model,
        binds: &mut Bindings,
        doc: &mut Document,
        game: AnyGame<'_>,
    ) -> Binding {
        let Self {
            parent,
            after,
            original,
            program,
            events,
        } = self;
        for n in original {
            _ = doc.remove(n);
        }
        let program = Rc::new(program);
        let live = Rc::new(RefCell::new(Fragment::default()));
        let (plan, view, shared) = (program.clone(), live.clone(), model.shared.clone());
        let b = binds.add_of(
            doc,
            game,
            Box::new(move |doc, buf, game| {
                if doc.tree().get(parent).is_none() {
                    return;
                }
                let mut after = after.filter(|&n| doc.tree().get(n).is_some_and(|n| n.parent() == Some(parent)));
                let memos = Memos::default();
                let env = Env {
                    shared: &shared,
                    node: parent,
                    item: None,
                    memos: &memos,
                    game,
                };
                view.borrow_mut().update(&plan, doc, buf, &env, &mut after);
                shared.keep_problems(doc);
            }),
        );
        for event in events {
            let (plan, view, model) = (program.clone(), live.clone(), model.clone());
            binds.add_listener(event.clone(), b, move |doc, node, game| {
                let memos = Memos::default();
                let env = Env {
                    shared: &model.shared,
                    node,
                    item: None,
                    memos: &memos,
                    game,
                };
                let hit = Hit {
                    doc,
                    model: &model,
                    event: &event,
                };
                view.borrow().dispatch(&plan, &hit, &env, &mut vec![]);
            });
        }
        b
    }
}

struct Hit<'a> {
    doc: &'a Document,
    model: &'a Model,
    event: &'a str,
}

#[derive(Default)]
struct Fragment {
    parts: Vec<Live>,
}

enum Live {
    Node(NodeId, Fragment, Memos),
    Arm(Option<usize>, Fragment),
    Rows(Vec<Row>, Option<(u32, u64)>),
    Empty,
}

#[derive(Default)]
struct Row {
    key: Option<Rc<str>>,
    content: Fragment,
}

impl Fragment {
    fn remove(&mut self, doc: &mut Document) {
        for p in self.parts.drain(..) {
            match p {
                Live::Node(n, ..) => {
                    _ = doc.remove(n);
                }
                Live::Arm(_, mut body) => body.remove(doc),
                Live::Rows(rows, _) => {
                    for mut row in rows {
                        row.content.remove(doc);
                    }
                }
                Live::Empty => {}
            }
        }
    }

    // Follow the previous live sibling in document order. Empty branches need
    // no placeholder, and the host sees calls in the same order as the rows.
    fn update(
        &mut self,
        plan: &[Part],
        doc: &mut Document,
        buf: &mut String,
        env: &Env<'_>,
        after: &mut Option<NodeId>,
    ) {
        self.parts.resize_with(plan.len(), || Live::Empty);
        for (part, state) in plan.iter().zip(&mut self.parts) {
            match part {
                Part::Node(spec) => {
                    let before = match *after {
                        Some(prev) => doc.tree().node(prev).next_sibling(),
                        None => doc.tree().node(env.node).first_child(),
                    };
                    if let Live::Empty = state {
                        let Ok(n) = doc.insert_bound(env.node, before, spec.kind.clone(), spec.span, spec.source)
                        else {
                            continue;
                        };
                        if let Some(value) = &spec.textarea {
                            doc.set_value(n, value);
                        }
                        *state = Live::Node(n, Fragment::default(), Memos::default());
                    }
                    let Live::Node(node, children, memos) = state else {
                        unreachable!()
                    };
                    let Some(current) = doc.tree().get(*node) else { continue };
                    if current.prev_sibling() != *after {
                        _ = doc.move_node(*node, env.node, before);
                    }
                    *after = Some(*node);
                    let here = Env {
                        node: *node,
                        memos,
                        ..*env
                    };
                    children.update(&spec.children, doc, buf, &here, &mut None);
                    for op in &spec.ops {
                        apply(op, *node, doc, buf, &here);
                    }
                }
                Part::If(arms) => {
                    let next = arms
                        .iter()
                        .position(|(test, _)| test.as_ref().is_none_or(|e| env.eval(e).truthy()));
                    if let Live::Empty = state {
                        *state = Live::Arm(None, Fragment::default());
                    }
                    let Live::Arm(chosen, body) = state else { unreachable!() };
                    if *chosen != next {
                        body.remove(doc);
                        *chosen = next;
                    }
                    if let Some(i) = next {
                        body.update(&arms[i].1, doc, buf, env, after);
                    }
                }
                Part::For(repeat) => {
                    if let Live::Empty = state {
                        *state = Live::Rows(vec![], None);
                    }
                    let Live::Rows(rows, stamp) = state else { unreachable!() };
                    let list = repeat.list(env);
                    *stamp = list.as_ref().map(|l| l.stamp());
                    let Some(list) = list else {
                        for mut row in rows.drain(..) {
                            row.content.remove(doc);
                        }
                        continue;
                    };
                    repeat.resize(doc, env, &*list, rows);
                    for (index, row) in rows.iter_mut().enumerate() {
                        let here = repeat.at(env, &*list, index);
                        row.content.update(&repeat.body, doc, buf, &here, after);
                        if let Some(key) = &row.key {
                            row.content.mark(doc, key);
                        }
                    }
                }
            }
        }
    }

    fn mark(&self, doc: &mut Document, key: &str) {
        for part in &self.parts {
            match part {
                Live::Node(n, ..) if doc.tree().element(*n).is_some() => {
                    doc.set_attr(*n, KEY, Some(key));
                }
                Live::Arm(_, body) => body.mark(doc, key),
                _ => {}
            }
        }
    }

    fn dispatch<'a>(&self, plan: &'a [Part], hit: &Hit<'_>, env: &Env<'_>, origin: &mut Vec<calls::InRow<'a>>) -> bool {
        for (part, state) in plan.iter().zip(&self.parts) {
            match (part, state) {
                (Part::Node(spec), Live::Node(n, body, _)) => {
                    if *n != env.node {
                        if body.dispatch(&spec.children, hit, env, origin) {
                            return true;
                        }
                        continue;
                    }
                    // Handlers see the new value regardless of attribute order.
                    if hit.event == "edited" {
                        for op in &spec.ops {
                            if let Some((_, mut write)) = hit.model.writer(op) {
                                write(hit.doc, *n);
                            }
                        }
                    }
                    for op in &spec.ops {
                        if let Op::On(call) = op
                            && &*call.event == hit.event
                        {
                            let args = call.arguments(env);
                            env.shared.origins.replace(call.origins(origin));
                            env.shared.handle(hit.doc, &call.handler, &args, *n);
                            env.shared.origins.borrow_mut().clear();
                        }
                    }
                    return true;
                }
                (Part::If(arms), Live::Arm(Some(i), body)) => {
                    if body.dispatch(&arms[*i].1, hit, env, origin) {
                        return true;
                    }
                }
                (Part::For(repeat), Live::Rows(rows, stamp)) => {
                    let Some(list) = repeat.list(env) else { continue };
                    for (drawn, row) in rows.iter().enumerate() {
                        if !row.content.contains(hit.doc, env.node) {
                            continue;
                        }
                        let mut index = drawn;
                        if let (Some(expr), Some(key)) = (&repeat.key, &row.key)
                            && (Some(list.stamp()) != *stamp || repeat.field.is_some())
                        {
                            let Some(now) =
                                (0..list.len()).find(|&i| repeat.at(env, &*list, i).eval(expr).to_string() == **key)
                            else {
                                return true;
                            };
                            index = now;
                        }
                        if index >= list.len() {
                            return true;
                        }
                        let here = repeat.at(env, &*list, index);
                        origin.push((&repeat.scope.list, drawn, repeat.key.as_ref()));
                        let handled = row.content.dispatch(&repeat.body, hit, &here, origin);
                        origin.pop();
                        if handled {
                            return true;
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn contains(&self, doc: &Document, node: NodeId) -> bool {
        self.parts.iter().any(|p| match p {
            Live::Node(n, ..) => *n == node || doc.tree().is_inside(node, *n),
            Live::Arm(_, body) => body.contains(doc, node),
            Live::Rows(rows, _) => rows.iter().any(|r| r.content.contains(doc, node)),
            Live::Empty => false,
        })
    }
}

impl Repeat {
    fn list(&self, env: &Env<'_>) -> Option<Rc<dyn List>> {
        if let Some(field) = &self.field {
            match expr::argument(field, env) {
                Data::List(items) => return Some(Rc::new(Items(items))),
                Data::Null => return None,
                _ => {
                    env.shared
                        .problem(env.node, format!("`{}` isn't a list", self.scope.list));
                    return None;
                }
            }
        }
        match env.shared.source(self.scope.slot, &self.scope.list, env.node)? {
            Source::List(l) | Source::Data(_, l) => Some(l),
            _ => None,
        }
    }

    fn at<'a>(&'a self, env: &'a Env<'_>, list: &'a dyn List, index: usize) -> Env<'a> {
        Env {
            item: Some(Item {
                name: &self.scope.list,
                list,
                index,
                outer: env.item.as_ref(),
            }),
            ..*env
        }
    }

    fn resize(&self, doc: &mut Document, env: &Env<'_>, list: &dyn List, rows: &mut Vec<Row>) {
        let Some(expr) = &self.key else {
            while rows.len() > list.len() {
                rows.pop().unwrap().content.remove(doc);
            }
            rows.resize_with(list.len(), Row::default);
            return;
        };
        let mut keys = Vec::<Rc<str>>::with_capacity(list.len());
        let mut unique = HashSet::new();
        for i in 0..list.len() {
            let key: Rc<str> = self.at(env, list, i).eval(expr).to_string().into();
            if !unique.insert(key.clone()) {
                env.shared.problem(
                    env.node,
                    format!("two records of `{}` have the same key `{key}`", self.scope.list),
                );
            }
            keys.push(key);
        }
        if rows.iter().filter_map(|r| r.key.as_ref()).eq(&keys) {
            return;
        }
        let mut old = HashMap::<Rc<str>, Vec<Row>>::new();
        for row in rows.drain(..).rev() {
            old.entry(row.key.clone().unwrap()).or_default().push(row);
        }
        for key in keys {
            rows.push(old.get_mut(&key).and_then(Vec::pop).unwrap_or_else(|| Row {
                key: Some(key),
                ..Row::default()
            }));
        }
        for mut row in old.into_values().flatten() {
            row.content.remove(doc);
        }
    }
}

struct Items(Vec<Data>);
impl List for Items {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn stamp(&self) -> (u32, u64) {
        (0, 0)
    }
    fn item(&self, i: usize, field: Option<&str>) -> Value {
        self.data(i, field).value()
    }
    fn data(&self, i: usize, field: Option<&str>) -> Data {
        let Some(d) = self.0.get(i) else { return Data::Null };
        field.map_or(Some(d), |f| d.at(f)).cloned().unwrap_or_default()
    }
}
