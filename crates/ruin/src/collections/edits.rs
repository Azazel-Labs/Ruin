use std::collections::HashMap;
use std::hash::Hash;

/// A proposed change, suitable for an undo record once accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit<V> {
    /// The value the user started from, or explicitly rebased onto.
    pub before: V,
    /// The user's draft.
    pub after: V,
}

/// Why an edit wasn't accepted. A failed check or commit leaves every draft intact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditError {
    /// There is no edit with this key.
    NoDraft,
    /// The model no longer has this key, or the item hasn't loaded yet.
    Missing,
    /// The model changed since the edit started.
    Conflict,
}

/// Drafts keyed independently of row order and widget lifetime. Use a pair of keys for editing
/// individual cells. Cancel, rebase or commit explicitly, even if the item has left the view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edits<K: Eq + Hash, V> {
    drafts: HashMap<K, Edit<V>>,
}

impl<K: Eq + Hash, V> Default for Edits<K, V> {
    fn default() -> Self {
        Self { drafts: HashMap::new() }
    }
}

impl<K: Eq + Hash, V> Edits<K, V> {
    /// Start an edit, or keep an existing one unchanged when its editor opens again.
    pub fn begin(&mut self, key: K, original: V) -> &Edit<V>
    where
        V: Clone,
    {
        self.drafts.entry(key).or_insert_with(|| Edit {
            before: original.clone(),
            after: original,
        })
    }

    /// Change just the draft. Returns an error if the edit hasn't begun.
    pub fn update(&mut self, key: &K, draft: V) -> Result<(), EditError> {
        self.drafts.get_mut(key).ok_or(EditError::NoDraft)?.after = draft;
        Ok(())
    }

    /// Accept a new base value after reviewing a conflict. Keeps the user's draft.
    pub fn rebase(&mut self, key: &K, current: V) -> Result<(), EditError> {
        self.drafts.get_mut(key).ok_or(EditError::NoDraft)?.before = current;
        Ok(())
    }

    /// Read an edit by key, even when the item is out of view.
    pub fn get(&self, key: &K) -> Option<&Edit<V>> {
        self.drafts.get(key)
    }

    /// Pending edits, in unspecified order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&K, &Edit<V>)> {
        self.drafts.iter()
    }

    /// Discard a draft, returning it if there was one.
    pub fn cancel(&mut self, key: &K) -> Option<Edit<V>> {
        self.drafts.remove(key)
    }
}

impl<K: Eq + Hash, V: PartialEq> Edits<K, V> {
    /// Check a draft against the current model without ending the edit.
    pub fn check(&self, key: &K, current: Option<&V>) -> Result<&Edit<V>, EditError> {
        let edit = self.get(key).ok_or(EditError::NoDraft)?;
        if current.ok_or(EditError::Missing)? != &edit.before {
            return Err(EditError::Conflict);
        }
        Ok(edit)
    }

    /// End an edit only if its original still matches. Apply the returned change to the model
    /// before drawing again. Do validation or other fallible work before committing.
    pub fn commit(&mut self, key: &K, current: Option<&V>) -> Result<Edit<V>, EditError> {
        self.check(key, current)?;
        self.drafts.remove(key).ok_or(EditError::NoDraft)
    }

    /// End every edit together. If any item is absent or changed, return one failing key and leave
    /// the whole batch for review. Apply the returned batch to the same snapshot used for the checks.
    pub fn commit_all<'a>(
        &mut self,
        mut current: impl FnMut(&K) -> Option<&'a V>,
    ) -> Result<HashMap<K, Edit<V>>, (K, EditError)>
    where
        K: Clone,
        V: 'a,
    {
        for key in self.drafts.keys() {
            self.check(key, current(key)).map_err(|e| (key.clone(), e))?;
        }
        Ok(std::mem::take(&mut self.drafts))
    }
}
