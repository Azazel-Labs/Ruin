//! The scopes text is in, kept once each: a list of them is a number, so comparing two takes no time.

use std::collections::HashMap;

/// What a piece of code is, from the language down to the kind of word: `source.rust`, `meta.function.rust`,
/// `entity.name.function.rust`. [`Highlighter::scopes`](crate::code::Highlighter::scopes) has their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scopes(pub(super) u32);

/// No scopes at all.
pub(super) const NO_SCOPES: Scopes = Scopes(0);

pub(super) struct Kept {
    /// The list each is one longer than, and the name it adds.
    all: Vec<(Scopes, u32)>,
    ids: HashMap<(Scopes, u32), Scopes>,
    names: Vec<Box<str>>,
    name_ids: HashMap<Box<str>, u32>,
}

impl Kept {
    pub(super) fn new() -> Kept {
        Kept {
            all: vec![(NO_SCOPES, 0)],
            ids: HashMap::new(),
            names: vec!["".into()],
            name_ids: HashMap::new(),
        }
    }

    /// `to` with the names in `names`, which spaces are between.
    pub(super) fn add(&mut self, mut to: Scopes, names: &str) -> Scopes {
        for name in names.split(' ') {
            let id = match self.name_ids.get(name) {
                Some(&id) => id,
                None => {
                    let id = self.names.len() as u32;
                    self.names.push(name.into());
                    self.name_ids.insert(name.into(), id);
                    id
                }
            };
            let next = Scopes(self.all.len() as u32);
            let kept = *self.ids.entry((to, id)).or_insert(next);
            if kept == next {
                self.all.push((to, id));
            }
            to = kept;
        }
        to
    }

    /// The scopes around the innermost of `of`, and its name; `None` for no scopes.
    pub(super) fn innermost(&self, of: Scopes) -> Option<(Scopes, &str)> {
        let &(outer, name) = self.all.get(of.0 as usize).filter(|_| of != NO_SCOPES)?;
        Some((outer, &self.names[name as usize]))
    }

    /// The names, the outermost first.
    pub(super) fn names(&self, mut of: Scopes) -> Vec<&str> {
        let mut names = Vec::new();
        while let Some((outer, name)) = self.innermost(of) {
            names.push(name);
            of = outer;
        }
        names.reverse();
        names
    }
}
