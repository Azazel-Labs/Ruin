//! The names that markup has in a place: a component's inputs, the items of its loops, and what `{{let …}}` names. A block
//! has its own, and looks in the one around it for the rest, so that no block copies what was named before it.
use super::*;

/// The names one block gave, each with how many it had given before.
type Given = HashMap<String, (usize, Input)>;

/// The names of a block and of those around it, as of one place in it.
pub(in crate::bind::model) struct Names {
    around: Option<Rc<Names>>,
    /// Shared by every place in the block. A place has the first `count` of them.
    given: Rc<RefCell<Given>>,
    count: usize,
}

impl Names {
    /// `names` in a block inside `around`.
    pub(super) fn new(around: Option<Rc<Names>>, names: impl IntoIterator<Item = (String, Input)>) -> Self {
        let given: Given = names.into_iter().map(|(name, input)| (name, (0, input))).collect();
        #[cfg(test)]
        NAMED.set(NAMED.get() + given.len());
        Self {
            around,
            count: usize::from(!given.is_empty()),
            given: Rc::new(RefCell::new(given)),
        }
    }

    /// The names after this place, the last of its block so far, has given `name` too. What's been read up to here doesn't
    /// see it.
    pub(super) fn and(&self, name: &str, input: Input) -> Self {
        #[cfg(test)]
        NAMED.set(NAMED.get() + 1);
        self.given.borrow_mut().insert(name.into(), (self.count, input));
        Self {
            around: self.around.clone(),
            given: self.given.clone(),
            count: self.count + 1,
        }
    }

    pub(in crate::bind::model) fn get(&self, name: &str) -> Option<Input> {
        std::iter::successors(Some(self), |n| n.around.as_deref()).find_map(|n| {
            let given = n.given.borrow();
            let (at, input) = given.get(name)?;
            (*at < n.count).then(|| input.clone())
        })
    }

    /// The input that a template reads as `name`: `{{showHealth}}` is the attribute `showHealth`, which is `showhealth` in
    /// the tree.
    pub(super) fn read_as(&self, name: &str) -> Option<Input> {
        self.get(name).or_else(|| {
            let capitals = name.bytes().any(|c| c.is_ascii_uppercase());
            let lower = capitals.then(|| name.to_ascii_lowercase())?;
            self.get(&lower).filter(Input::is_attribute)
        })
    }

    pub(super) fn is_empty(&self) -> bool {
        std::iter::successors(Some(self), |n| n.around.as_deref()).all(|n| n.count == 0)
    }
}
