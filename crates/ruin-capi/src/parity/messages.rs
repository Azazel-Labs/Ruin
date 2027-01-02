//! What comes up by itself and goes again: toasts and captions.

use ruin::widgets::ui;

use super::{Part, Row, Step, has};
use crate::immediate_captions::*;
use crate::immediate_toasts::*;

pub(super) fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "Toasts",
            about: "short messages in the corner that go by themselves, or stay until closed; the pointer or the focus on them stops their time",
            next: "",
            parts: vec![Part {
                what: "toasts",
                im: has(&["toasts"], |ui, v| ui.toasts(&mut v.toasts)),
                widgets: has(&["toasts"], |ui, doc, at, v| {
                    ui.toasts(doc, at, &v.toasts);
                }),
                markup: has(&["toasts"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] toasts(v.toasts) };
                }),
                c: has(
                    &["toasts"],
                    c!(|ui, v| {
                        ruin_ui_toasts(ui, (*v).toasts);
                    }),
                ),
                steps: &[
                    Step::Seconds(3.0),
                    Step::Hover("Saved"),
                    Step::Seconds(10.0),
                    Step::Click(".ru-toast-close:1"),
                    Step::Seconds(10.0),
                ],
            }],
        },
        Row {
            name: "Captions",
            about: "what's said and heard, at the bottom, with who speaks: at the player's size and background, beside a signed video's image",
            next: "",
            parts: vec![Part {
                what: "captions",
                im: has(&["captions"], |ui, v| ui.captions(&mut v.captions)),
                widgets: has(&["captions"], |ui, doc, at, v| {
                    ui.captions(doc, at, &v.captions);
                }),
                markup: has(&["captions"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] captions(v.captions) };
                }),
                c: has(
                    &["captions"],
                    c!(|ui, v| {
                        ruin_ui_captions(ui, (*v).captions);
                    }),
                ),
                steps: &[Step::Seconds(1.0), Step::Seconds(10.0)],
            }],
        },
    ]
}
