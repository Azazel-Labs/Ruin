//! What a setter did.

/// What a setter did: it changed what it set, that was so already, or it failed and left things as they were.
///
/// A setter that answers with one lets a program that cares tell the three apart, and one that doesn't leave the answer
/// alone.
///
/// ```
/// use ruin_css::{Change, SetError};
///
/// fn set_volume(volume: &mut u32, to: u32) -> Change {
///     if to > 100 {
///         return Change::Failed(SetError::Invalid);
///     }
///     Change::set(volume, to)
/// }
///
/// let mut volume = 40;
/// assert_eq!(set_volume(&mut volume, 60), Change::Changed);
/// assert_eq!(set_volume(&mut volume, 60), Change::Unchanged);
/// assert_eq!(set_volume(&mut volume, 101), Change::Failed(SetError::Invalid));
/// assert_eq!(volume, 60);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Change<E = SetError> {
    /// It's set, and was something else before.
    Changed,
    /// It was set to that already, so nothing changed.
    Unchanged,
    /// It couldn't be set, for this reason, and is what it was.
    Failed(E),
}

/// Why a setter failed, where nothing more particular is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SetError {
    /// What it was to be set on is gone, or never was there.
    Gone,
    /// What it was to be set on has no such thing to set: a paragraph isn't checked.
    NotTaken,
    /// The value isn't one it can have.
    Invalid,
}

impl<E> Change<E> {
    /// Whether it changed anything.
    pub fn changed(&self) -> bool {
        matches!(self, Change::Changed)
    }

    /// Whether it failed.
    pub fn failed(&self) -> bool {
        matches!(self, Change::Failed(_))
    }

    /// As a `Result`, for `?`: whether it changed anything, or why it failed.
    pub fn result(self) -> Result<bool, E> {
        match self {
            Change::Changed => Ok(true),
            Change::Unchanged => Ok(false),
            Change::Failed(why) => Err(why),
        }
    }

    /// Whether it changed anything, for a program that knows it can't fail: a test, say.
    ///
    /// # Panics
    ///
    /// Panics with the reason when it failed.
    #[track_caller]
    pub fn unwrap(self) -> bool
    where
        E: std::fmt::Debug,
    {
        self.result().unwrap()
    }

    /// Whether it changed anything, for a program that knows it can't fail.
    ///
    /// # Panics
    ///
    /// Panics with `message` and the reason when it failed.
    #[track_caller]
    pub fn expect(self, message: &str) -> bool
    where
        E: std::fmt::Debug,
    {
        self.result().expect(message)
    }

    /// `Changed` when `changed`, and `Unchanged` otherwise.
    pub fn when(changed: bool) -> Change<E> {
        if changed { Change::Changed } else { Change::Unchanged }
    }

    /// Sets `slot` to `value`, and says whether that changed it.
    pub fn set<T: PartialEq>(slot: &mut T, value: T) -> Change<E> {
        let changed = *slot != value;
        if changed {
            *slot = value;
        }
        Change::when(changed)
    }
}

impl<E> From<Result<bool, E>> for Change<E> {
    fn from(result: Result<bool, E>) -> Change<E> {
        match result {
            Ok(changed) => Change::when(changed),
            Err(why) => Change::Failed(why),
        }
    }
}

impl std::fmt::Display for SetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SetError::Gone => "what it was to be set on is gone",
            SetError::NotTaken => "what it was to be set on has no such thing to set",
            SetError::Invalid => "the value isn't one it can have",
        })
    }
}

impl std::error::Error for SetError {}
