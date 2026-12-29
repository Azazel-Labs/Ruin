//! `window-drag`: the parts of a page that move its window.

/// `window-drag`: whether pressing the element with the mouse moves the window the page is in, as a title bar does.
/// `app-region` is its older spelling: `drag` is `move`, and `no-drag` is `none`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowDrag {
    #[default]
    None,
    Move,
}
