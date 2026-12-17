//! `user-select`, and how Sprig's own defaults give way to a page's.

/// `user-select`: whether the user can select the element's text with the pointer. `auto` takes the parent's.
///
/// Sprig's pages start as UI does: nothing selectable ([`UserSelect::Ui`], the root's), but prose (paragraphs,
/// headings, list items, labels: [`UserSelect::Prose`]) selectable. Those are the user agent's alone, and give way
/// to a page's own `none`: prose inside an element the page made `none` isn't selectable, as in a browser, where
/// `auto` under `none` is `none`. A page's `text` is selectable anywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserSelect {
    /// `none`, as the page (or a control) says: nothing inside is selectable unless it says `text`.
    None,
    Text,
    /// Not selectable, as Sprig's pages start (the user agent's `none`), but prose inside still is.
    Ui,
    /// The user agent's `text` for prose: [`UserSelect::Text`] but under a page's `none`, where it's
    /// [`UserSelect::None`]. Only declared, never computed.
    Prose,
}

impl UserSelect {
    /// What a declared value computes to under `parent`'s.
    pub fn under(self, parent: UserSelect) -> UserSelect {
        match (self, parent) {
            (UserSelect::Prose, UserSelect::None) => UserSelect::None,
            (UserSelect::Prose, _) => UserSelect::Text,
            (v, _) => v,
        }
    }

    /// The user agent's own value for what a sheet of its declares as this: its `none` is [`UserSelect::Ui`],
    /// its `text` [`UserSelect::Prose`].
    pub fn user_agent(self) -> UserSelect {
        match self {
            UserSelect::None => UserSelect::Ui,
            UserSelect::Text => UserSelect::Prose,
            v => v,
        }
    }
}
