//! Only the chosen arm and current rows have live nodes. A retained branch
//! keeps its inputs, focus, and function results across changes to its values.
use super::*;
use crate::reconcile::Reconciler;

impl Region {
    pub(in crate::bind::model) fn bind(
        self,
        model: &Model,
        binds: &mut Bindings,
        doc: &mut Document,
        game: AnyGame<'_>,
    ) -> Binding {
        self.bind_live(model, binds, doc, game, None)
    }

    pub(super) fn bind_live(
        self,
        model: &Model,
        binds: &mut Bindings,
        doc: &mut Document,
        game: AnyGame<'_>,
        mounted: Option<Rc<RefCell<Fragment>>>,
    ) -> Binding {
        let Self {
            parent,
            after,
            original,
            program,
            events,
            own,
        } = self;
        for n in original {
            _ = doc.remove(n);
        }
        // Front ends supply their own source locations. Leave the missing
        // paths on that host's model for ComponentLibrary::missing_fields.
        let frontend = mounted.is_some();
        let live = mounted.unwrap_or_default();
        live.borrow_mut().forget();
        let mut previous = HashSet::new();
        let (plan, view, shared, starts) = (program.clone(), live.clone(), model.shared.clone(), own.clone());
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
                    host: parent,
                    item: None,
                    own: None,
                    memos: &memos,
                    game,
                };
                if frontend {
                    shared.missing_fields.borrow_mut().clear();
                }
                let mut view = view.borrow_mut();
                let kept = starts.as_ref().map(|own| view.keep(own, &env));
                let env = Env {
                    own: kept.as_ref(),
                    ..env
                };
                view.update(&plan, doc, buf, &env, &mut after);
                if !frontend && (!previous.is_empty() || !shared.missing_fields.borrow().is_empty()) {
                    let missing = shared.missing_fields.take();
                    if missing != previous {
                        doc.update_missing_fields(&previous, &missing);
                        shared.report_fields(doc, missing.difference(&previous));
                        previous = missing;
                    }
                }
                shared.keep_problems(doc);
            }),
        );
        for event in events {
            let (plan, view, model, starts) = (program.clone(), live.clone(), model.clone(), own.clone());
            binds.add_listener(event.clone(), b, move |doc, node, game| {
                let memos = Memos::default();
                let view = view.borrow();
                let kept = view.kept(starts.as_deref(), None);
                let env = Env {
                    shared: &model.shared,
                    node,
                    host: parent,
                    item: None,
                    own: kept.as_ref(),
                    memos: &memos,
                    game,
                };
                if &*event == "edited" {
                    for beside in doc.radios_beside(node) {
                        let hit = Hit { doc, event: UNPICKED };
                        view.dispatch(&plan, &hit, &Env { node: beside, ..env }, &mut vec![]);
                    }
                }
                let hit = Hit { doc, event: &event };
                view.dispatch(&plan, &hit, &env, &mut vec![]);
                if !frontend && !model.shared.missing_fields.borrow().is_empty() {
                    let missing = model.shared.missing_fields.take();
                    model.shared.report_fields(doc, missing.iter());
                }
            });
        }
        b
    }
}

/// What happens to the radio buttons beside the one that's picked, for which there's no event of the page's.
const UNPICKED: &str = "";

struct Hit<'a> {
    doc: &'a Document,
    event: &'a str,
}

#[derive(Default)]
pub(super) struct Fragment {
    pub(super) parts: Vec<Live>,
    /// What this was made of, when it's a row or is in a component.
    pub(super) seen: Option<Box<Seen>>,
    /// The component's own values, when these are its template's.
    pub(super) own: Option<Rc<[Var<Data>]>>,
}

pub(super) enum Live {
    Node(NodeId, Fragment, Memos),
    Project(Rc<str>, Box<Reconciler>),
    Arm(Option<usize>, Fragment),
    Rows(Rows),
    Empty,
}

impl Live {
    // A slot switching between its fallback and caller content has the same
    // lifetime rules as an if block. Discard only the arm that went away.
    fn arm(&mut self, doc: &mut Document, next: Option<usize>) -> &mut Fragment {
        if let Live::Empty = self {
            *self = Live::Arm(next, Fragment::default());
        }
        let Live::Arm(chosen, body) = self else { unreachable!() };
        if *chosen != next {
            body.remove(doc);
            *chosen = next;
        }
        body
    }
}

#[derive(Default)]
pub(super) struct Rows {
    rows: Vec<Row>,
    /// What's shown while there are none.
    empty: Fragment,
    /// The list's, as it was drawn.
    stamp: Option<(u32, u64)>,
    /// What all of it was made of.
    pub(super) seen: Option<Box<Seen>>,
}

#[derive(Default)]
struct Row {
    key: Option<Rc<str>>,
    content: Fragment,
}

fn next_sibling(doc: &Document, parent: NodeId, after: Option<NodeId>) -> Option<NodeId> {
    match after {
        Some(prev) => doc.tree().node(prev).next_sibling(),
        None => doc.tree().node(parent).first_child(),
    }
}

fn move_after(doc: &mut Document, node: NodeId, parent: NodeId, after: Option<NodeId>) {
    let before = next_sibling(doc, parent, after);
    #[cfg(test)]
    MOVES.set(MOVES.get() + 1);
    _ = doc.move_node(node, parent, before);
}

/// Moves `node` to after `after` unless it's there, and has the next go after it.
pub(super) fn place(doc: &mut Document, node: NodeId, parent: NodeId, after: &mut Option<NodeId>) {
    let Some(current) = doc.tree().get(node) else { return };
    if current.prev_sibling() != *after {
        move_after(doc, node, parent, *after);
    }
    *after = Some(node);
}

impl Fragment {
    fn remove(&mut self, doc: &mut Document) {
        self.seen = None;
        for p in self.parts.drain(..) {
            match p {
                Live::Node(n, ..) => {
                    _ = doc.remove(n);
                }
                Live::Project(_, mut slot) => slot.clear(doc),
                Live::Arm(_, mut body) => body.remove(doc),
                Live::Rows(rows) => {
                    let Rows { rows, mut empty, .. } = rows;
                    rows.into_iter().for_each(|mut row| row.content.remove(doc));
                    empty.remove(doc);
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
                Part::Project(name) => {
                    if let Live::Empty = state {
                        *state = Live::Project(name.clone(), Box::new(Reconciler::new(env.node)));
                    }
                    let Live::Project(_, slot) = state else { unreachable!() };
                    for node in slot.built() {
                        if let Some(n) = doc.tree().get(node)
                            && n.parent() == Some(env.node)
                        {
                            if n.prev_sibling() != *after {
                                move_after(doc, node, env.node, *after);
                            }
                            *after = Some(node);
                        }
                    }
                }
                Part::Node(spec) => {
                    if let Live::Empty = state {
                        let before = next_sibling(doc, env.node, *after);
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
                    if doc.tree().get(*node).is_none() {
                        continue;
                    }
                    place(doc, *node, env.node, after);
                    let kept = spec.own.as_ref().map(|own| children.keep(own, env));
                    let here = Env {
                        node: *node,
                        host: if spec.component { *node } else { env.host },
                        own: kept.as_ref().or(env.own),
                        memos,
                        ..*env
                    };
                    let mut update = |children: &mut Fragment, doc: &mut Document| {
                        children.update(&spec.children, doc, buf, &here, &mut None);
                        for op in &spec.ops {
                            #[cfg(test)]
                            RUNS.set(RUNS.get() + 1);
                            apply(op, *node, doc, buf, &here);
                            here.shared.saw_controls(Control::of(op, *node));
                        }
                    };
                    if spec.component {
                        let watch = spec.watch.get_or_init(|| Watch::inside(spec));
                        if !watch.is_as(children.seen.as_deref(), doc, &here) {
                            children.seen = watch.see(doc, &here, |doc| update(children, doc));
                        }
                    } else {
                        update(children, doc);
                    }
                }
                Part::Slot { filled, body } => {
                    state
                        .arm(doc, Some(usize::from(*filled)))
                        .update(body, doc, buf, env, after);
                }
                Part::If(arms) => {
                    let next = arms
                        .iter()
                        .position(|(test, _)| test.as_ref().is_none_or(|e| env.eval(e).truthy()));
                    let body = state.arm(doc, next);
                    if let Some(i) = next {
                        body.update(&arms[i].1, doc, buf, env, after);
                    }
                }
                Part::For(repeat) => {
                    if let Live::Empty = state {
                        *state = Live::Rows(Rows::default());
                    }
                    let Live::Rows(rows) = state else { unreachable!() };
                    let [all, _] = repeat.watches();
                    if all.is_as(rows.seen.as_deref(), doc, env) {
                        rows.contents().for_each(|c| c.place(doc, env.node, after));
                    } else {
                        rows.seen = all.see(doc, env, |doc| rows.update(repeat, doc, buf, env, after));
                    }
                }
            }
        }
    }

    // Revisit just the active slots after the template has settled. No wrapper
    // elements, including for adjacent slots or a slot repeated in a keyed row.
    pub(super) fn project(
        &mut self,
        after: &mut Option<NodeId>,
        fill: &mut impl FnMut(&str, &mut Reconciler, Option<NodeId>),
    ) {
        for state in &mut self.parts {
            match state {
                Live::Project(name, slot) => {
                    fill(name, slot, *after);
                    *after = slot.built().next_back().or(*after);
                }
                Live::Node(n, children, _) => {
                    children.project(&mut None, fill);
                    *after = Some(*n);
                }
                Live::Arm(_, body) => body.project(after, fill),
                Live::Rows(rows) => {
                    rows.contents_mut().for_each(|c| c.project(after, fill));
                }
                Live::Empty => {}
            }
        }
    }

    // Branches and nested loops share the row's parent. An element's own
    // children go with it in one move, so stop at the element.
    fn roots(&self, old_row: usize, out: &mut Vec<(NodeId, usize)>) {
        for part in &self.parts {
            match part {
                Live::Node(n, ..) => out.push((*n, old_row)),
                Live::Project(_, slot) => out.extend(slot.built().map(|n| (n, old_row))),
                Live::Arm(_, body) => body.roots(old_row, out),
                Live::Rows(rows) => {
                    rows.contents().for_each(|c| c.roots(old_row, out));
                }
                Live::Empty => {}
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
                // Its rows have keys of their own.
                Live::Rows(rows) => rows.empty.mark(doc, key),
                _ => {}
            }
        }
    }

    fn dispatch<'a>(&self, plan: &'a [Part], hit: &Hit<'_>, env: &Env<'_>, origin: &mut Vec<calls::InRow<'a>>) -> bool {
        for (part, state) in plan.iter().zip(&self.parts) {
            match (part, state) {
                (Part::Node(spec), Live::Node(n, body, _)) => {
                    if *n != env.node {
                        let kept = body.kept(spec.own.as_deref(), env.own);
                        let here = Env {
                            host: if spec.component { *n } else { env.host },
                            own: kept.as_ref().or(env.own),
                            ..*env
                        };
                        if body.dispatch(&spec.children, hit, &here, origin) {
                            return true;
                        }
                        continue;
                    }
                    // Handlers see the new value regardless of attribute order.
                    if matches!(hit.event, "edited" | UNPICKED) {
                        spec.ops.iter().for_each(|op| env.write(op, hit.doc));
                    }
                    for op in &spec.ops {
                        if let Op::On(calls) = op
                            && &*calls[0].event == hit.event
                        {
                            calls::run(calls, hit.doc, env, origin);
                        }
                    }
                    return true;
                }
                (Part::Slot { body: children, .. }, Live::Arm(_, body)) => {
                    if body.dispatch(children, hit, env, origin) {
                        return true;
                    }
                }
                (Part::If(arms), Live::Arm(Some(i), body)) => {
                    if body.dispatch(&arms[*i].1, hit, env, origin) {
                        return true;
                    }
                }
                (Part::For(repeat), Live::Rows(Rows { rows, empty, stamp, .. })) => {
                    if empty.dispatch(&repeat.empty, hit, env, origin) {
                        return true;
                    }
                    let Some(list) = repeat.list(env) else { continue };
                    for (drawn, row) in rows.iter().enumerate() {
                        if !row.content.contains(hit.doc, env.node) {
                            continue;
                        }
                        let mut index = drawn;
                        if let (Some(expr), Some(key)) = (&repeat.key, &row.key)
                            && (Some(list.stamp()) != *stamp || repeat.field.is_some())
                        {
                            // A duplicate on either side makes a delayed action ambiguous.
                            // The next flush reports duplicates on the new list as usual.
                            if rows.iter().enumerate().any(|(i, r)| i != drawn && r.key == row.key) {
                                return true;
                            }
                            let mut matches = (0..list.len())
                                .filter(|&i| repeat.at(env, &*list, i, 0).eval(expr).to_string() == **key);
                            let Some(now) = matches.next() else { return true };
                            if matches.next().is_some() {
                                return true;
                            }
                            index = now;
                        }
                        if index >= list.len() {
                            return true;
                        }
                        let here = repeat.at(env, &*list, index, 0);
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
            Live::Project(_, slot) => slot.built().any(|n| n == node || doc.tree().is_inside(node, n)),
            Live::Arm(_, body) => body.contains(doc, node),
            Live::Rows(rows) => rows.contents().any(|c| c.contains(doc, node)),
            Live::Empty => false,
        })
    }
}

impl Rows {
    pub(super) fn contents(&self) -> impl Iterator<Item = &Fragment> {
        self.rows.iter().map(|r| &r.content).chain([&self.empty])
    }

    pub(super) fn contents_mut(&mut self) -> impl Iterator<Item = &mut Fragment> {
        self.rows.iter_mut().map(|r| &mut r.content).chain([&mut self.empty])
    }

    fn update(
        &mut self,
        repeat: &Repeat,
        doc: &mut Document,
        buf: &mut String,
        env: &Env<'_>,
        after: &mut Option<NodeId>,
    ) {
        let (list, read) = env.shared.added.runtime().capture(|| {
            let list = repeat.list(env)?;
            // What's in a row doesn't say that it reads the list.
            list.len();
            Some(list)
        });
        self.stamp = list.as_ref().map(|l| l.stamp());
        // A record without such a list has nothing in it either.
        let Some(list) = list.filter(|l| l.len() > 0) else {
            self.rows.drain(..).for_each(|mut row| row.content.remove(doc));
            self.empty.update(&repeat.empty, doc, buf, env, after);
            return;
        };
        self.empty.remove(doc);
        let around = env.item.as_ref().map_or(0, |i| i.written);
        let written = read.iter().fold(around, |at, &(_, stamp)| at.max(stamp));
        repeat.resize(doc, env, &*list, &mut self.rows, *after);
        let [_, watch] = repeat.watches();
        for (index, row) in self.rows.iter_mut().enumerate() {
            let here = repeat.at(env, &*list, index, written);
            let content = &mut row.content;
            if watch.is_as(content.seen.as_deref(), doc, &here) {
                content.place(doc, env.node, after);
                continue;
            }
            content.seen = watch.see(doc, &here, |doc| content.update(&repeat.body, doc, buf, &here, after));
            if let Some(key) = &row.key {
                row.content.mark(doc, key);
            }
        }
    }
}

impl Repeat {
    /// For all its rows, and for one.
    fn watches(&self) -> &[Watch; 2] {
        self.watch.get_or_init(|| [Watch::rows(self), Watch::row(self)])
    }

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

    fn at<'a>(&'a self, env: &'a Env<'_>, list: &'a dyn List, index: usize, written: u64) -> Env<'a> {
        Env {
            item: Some(Item {
                scope: &self.scope,
                of: self.field.as_ref(),
                key: self.key.as_ref(),
                list,
                index,
                written,
                outer: env.item.as_ref(),
            }),
            ..*env
        }
    }

    fn resize(&self, doc: &mut Document, env: &Env<'_>, list: &dyn List, rows: &mut Vec<Row>, after: Option<NodeId>) {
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
            let key: Rc<str> = self.at(env, list, i, 0).eval(expr).to_string().into();
            if !unique.insert(key.clone()) {
                env.shared.problem(
                    env.node,
                    format!("two records of `{}` have the same key `{key}`", self.scope.list),
                );
            }
            keys.push(key);
        }
        let new_row = |key| Row {
            key: Some(key),
            ..Row::default()
        };
        // Unchanged order, including the first draw and changes at the end.
        if rows.iter().zip(&keys).all(|(row, key)| row.key.as_ref() == Some(key)) {
            while rows.len() > keys.len() {
                rows.pop().unwrap().content.remove(doc);
            }
            rows.extend(keys.into_iter().skip(rows.len()).map(new_row));
            return;
        }
        // Pop duplicate keys in their original order even after reporting them.
        let mut old = HashMap::<Rc<str>, Vec<(usize, Row)>>::with_capacity(rows.len());
        for (i, row) in rows.drain(..).enumerate().rev() {
            old.entry(row.key.clone().unwrap()).or_default().push((i, row));
        }
        let mut roots = Vec::with_capacity(keys.len());
        for key in keys {
            if let Some((i, row)) = old.get_mut(&key).and_then(Vec::pop) {
                row.content.roots(i, &mut roots);
                rows.push(row);
            } else {
                rows.push(new_row(key));
            }
        }
        for (_, mut row) in old.into_values().flatten() {
            row.content.remove(doc);
        }
        reorder(doc, env.node, after, roots);
    }
}

// Put surviving nodes in order before the forward update inserts new nodes
// and runs bindings. Keep a longest nondecreasing subsequence of old row
// numbers. Equal numbers let every sibling of a row count as a move saved.
fn reorder(doc: &mut Document, parent: NodeId, mut after: Option<NodeId>, mut roots: Vec<(NodeId, usize)>) {
    if roots.is_sorted_by_key(|&(_, row)| row) {
        return;
    }
    roots.retain(|&(n, _)| doc.tree().get(n).is_some());
    // For each length, keep the end with the lowest old row number.
    let mut ends: Vec<usize> = Vec::new();
    let mut previous = Vec::with_capacity(roots.len());
    for (i, &(_, row)) in roots.iter().enumerate() {
        let len = ends.partition_point(|&end| roots[end].1 <= row);
        previous.push(len.checked_sub(1).map(|k| ends[k]));
        if len == ends.len() {
            ends.push(i);
        } else {
            ends[len] = i;
        }
    }
    let mut stays = vec![false; roots.len()];
    let mut end = ends.last().copied();
    while let Some(i) = end {
        stays[i] = true;
        end = previous[i];
    }
    for ((node, _), stay) in roots.into_iter().zip(stays) {
        if !stay {
            move_after(doc, node, parent, after);
        }
        after = Some(node);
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
    fn item(&self, i: usize, field: Option<&str>, required: bool) -> Option<Value> {
        self.0.get(i)?.present(field, required)
    }
    fn data(&self, i: usize, field: Option<&str>) -> Option<Data> {
        let d = self.0.get(i)?;
        d.read(field).map(Cow::into_owned)
    }
    fn is_item(&self, i: usize, field: Option<&str>, required: bool, was: Option<&Value>) -> bool {
        Data::is_present(self.0.get(i).and_then(|d| d.read(field)).as_deref(), required, was)
    }
    fn is_data(&self, i: usize, field: Option<&str>, was: Option<&Data>) -> bool {
        self.0.get(i).and_then(|d| d.read(field)).as_deref() == was
    }
}
