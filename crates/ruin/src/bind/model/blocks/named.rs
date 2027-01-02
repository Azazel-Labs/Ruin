//! Names that markup gives to what it works out, `{{let total = item.price * item.count}}`. What a name stands for is put
//! where it's read, as a component's inputs are, so it's always what the page has now.
use super::*;

/// What's between two block markers or in an element, and the names it has so far.
pub(super) struct Block {
    pub(super) model: Model,
    given: Vec<String>,
}

/// What's after the `let` of `{{let total = 1}}`. `{{let + 1}}` and `{{let == 1}}` read a value that is called `let`.
pub(in crate::bind::model) fn named(body: &str) -> Option<&str> {
    let rest = after(body, "let")?;
    let reads = rest.starts_with("==") || rest.starts_with(['+', '-', '*', '/', '%', '?', '<', '>', '!', '&', '|']);
    (!reads).then_some(rest)
}

/// The name and the value of `total = item.price * item.count`.
pub(super) fn parts(named: &str) -> Option<(&str, &str)> {
    let (name, value) = named.split_once('=')?;
    Some((name.trim(), value.trim()))
}

impl Block {
    pub(super) fn new(model: &Model) -> Self {
        Self {
            model: model.clone(),
            given: vec![],
        }
    }

    /// Has the rest of the block read `named`, which is what a `{{let …}}` says.
    pub(super) fn name(
        &mut self,
        doc: &Document,
        node: NodeId,
        named: &str,
        scope: Option<&Scope>,
    ) -> Result<(), String> {
        let (name, value) = parts(named)
            .filter(|(name, value)| Model::is_name(name) && !value.is_empty())
            .ok_or("write a name and what it stands for, as in `{{let total = item.price * item.count}}`")?;
        if self.given.iter().any(|g| g == name) {
            return Err(format!("`{name}` has been given here already: use another name"));
        }
        let value = self.model.expr(doc, node, value, scope)?;
        let input = Input::new(value);
        let names = match &self.model.props {
            Some(names) if !self.given.is_empty() => names.and(name, input),
            around => Names::new(around.clone(), [(name.into(), input)]),
        };
        self.model.props = Some(Rc::new(names));
        self.given.push(name.into());
        Ok(())
    }
}
