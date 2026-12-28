//! Every control Ruin has, in the order the documentation lists them.

use super::{Part, Row, basic, frames, lists, menus, no, props, tools};

pub(super) fn all() -> Vec<Row> {
    let mut rows = basic::rows();
    rows.extend(tools::rows());
    rows.extend(lists::rows());
    rows.extend(frames::rows());
    rows.extend(menus::rows());
    rows.extend(props::rows());
    rows.extend(planned());
    rows
}

/// What no front end has yet.
fn planned() -> Vec<Row> {
    let none = |name, next| Row {
        name,
        about: "",
        next,
        parts: vec![Part {
            what: name,
            im: no("not built yet"),
            widgets: no("not built yet"),
            markup: no("not built yet"),
            c: no("not built yet"),
            steps: &[],
        }],
    };
    vec![
        none("Modal", "next"),
        none("Toasts", "next"),
        none("Breadcrumbs", "next"),
        none("Asset browser grid", "later"),
        none("Curve, gradient editor", "later"),
    ]
}
