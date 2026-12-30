//! `window-drag`, and its older spelling `app-region`: which points of a page move the window it's in.

use super::*;

fn page(rules: &str) -> Document {
    let mut doc = Document::from_html(
        "bar",
        &format!(
            "<html><style>html, body {{ margin: 0 }}
            #bar {{ display: flex; width: 400px; height: 32px }}
            #name {{ width: 200px }} button {{ width: 40px; height: 32px }}
            {rules}</style><body>
            <div id='bar'><span id='name'>Ledger</span><button id='close'>X</button></div>
            <div style='height: 100px'>Page</div></body></html>"
        ),
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// Whether the window moves by the bar's name, its text, its button, its empty end, and the page under it.
fn moves(doc: &Document) -> [bool; 5] {
    [(150.0, 16.0), (4.0, 8.0), (220.0, 16.0), (380.0, 16.0), (150.0, 80.0)].map(|(x, y)| doc.window_drag_at(x, y))
}

#[test]
fn a_bar_moves_the_window_and_what_is_in_it_inherits_that() {
    assert_eq!(moves(&page("")), [false; 5]);
    assert_eq!(moves(&page("#bar{window-drag:move}")), [true, true, true, true, false]);
    let but_the_button = [true, true, false, true, false];
    assert_eq!(
        moves(&page("#bar{window-drag:move} button{window-drag:none}")),
        but_the_button
    );
    assert_eq!(
        moves(&page("#bar{window-drag:move} button{window-drag:initial}")),
        but_the_button
    );
}

#[test]
fn the_older_spellings_mean_the_same() {
    let but_the_button = [true, true, false, true, false];
    assert_eq!(
        moves(&page("#bar{app-region:drag} button{app-region:no-drag}")),
        but_the_button
    );
    assert_eq!(
        moves(&page(
            "#bar{-webkit-app-region:drag} button{-webkit-app-region:no-drag}"
        )),
        but_the_button
    );
    // They're one property: the last declaration wins, whichever way it's written.
    assert_eq!(moves(&page("#bar{app-region:drag;window-drag:none}")), [false; 5]);
    assert_eq!(
        moves(&page("#bar{window-drag:none;app-region:drag} button{app-region:none}")),
        but_the_button
    );
    assert_eq!(
        moves(&page("#bar{app-region:drag} button{app-region:initial}")),
        but_the_button
    );
    assert_eq!(
        moves(&page(
            ":root{--how:drag} #bar{app-region:var(--how)} button{app-region:no-drag}"
        )),
        but_the_button
    );
    assert_eq!(moves(&page("#bar{window-drag:move;all:initial}")), [false; 5]);
}

#[test]
fn each_spelling_takes_its_own_values_alone() {
    for rule in ["window-drag:drag", "window-drag:no-drag", "app-region:move"] {
        let doc = Document::from_html("bad", &format!("<style>div{{{rule}}}</style><div>A</div>"));
        assert_eq!(doc.diagnostics().len(), 1, "{rule}");
    }
}

#[test]
fn what_lies_over_the_bar_does_not_move_the_window() {
    let doc = page("#bar{window-drag:move} body > div:last-child{position:absolute;top:0;left:0;width:180px}");
    assert_eq!(moves(&doc), [false, false, true, true, false]);
    let through = page(
        "#bar{window-drag:move} body > div:last-child{position:absolute;top:0;left:0;width:180px;pointer-events:none}",
    );
    assert_eq!(moves(&through), [true, true, true, true, false]);
}

#[test]
fn it_changes_with_a_class_and_draws_nothing_anew() {
    let mut doc = page("#bar.on{window-drag:move}");
    let bar = doc.element_by_id("bar").unwrap();
    assert!(!doc.window_drag_at(150.0, 16.0));
    step(&mut doc, |d| _ = d.set_class(bar, "on", true));
    assert!(doc.window_drag_at(150.0, 16.0));
    step(&mut doc, |d| _ = d.set_class(bar, "on", false));
    assert!(!doc.window_drag_at(150.0, 16.0));
}
