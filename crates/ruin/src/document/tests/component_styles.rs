//! Styles that belong to one component of a front end ([`Document::set_component_stylesheet`]): what they reach, what
//! wins, and that each change is as a fresh frame has it.

use super::*;
use crate::reconcile::{Element, Reconciler};
use crate::{Change, SetError};

const PAGE: &str = "<style>body { margin: 0 } p { height: 10px; margin: 0 }</style>\
    <div id='a'><p id='b'>b</p><p id='c' class='x'>c</p></div><p id='d'>d</p>";

fn page() -> Document {
    let mut d = Document::from_html("page.html", PAGE);
    d.update(viewport());
    d
}

fn id(d: &Document, id: &str) -> NodeId {
    d.element_by_id(id).unwrap()
}

fn style(d: &mut Document, ids: &[&str], by: &[&str]) {
    for i in ids {
        let node = id(d, i);
        assert!(d.set_styled_by(node, by).changed(), "{i}");
    }
}

fn widths(d: &mut Document, ids: &[&str]) -> Vec<f32> {
    d.update(viewport());
    ids.iter().map(|i| d.element_rect(id(d, i)).unwrap().w).collect()
}

fn told(d: &Document) -> String {
    d.render_diagnostics(&d.diagnostics())
}

#[test]
fn they_reach_the_elements_that_say_so_and_no_others() {
    let mut d = page();
    step(&mut d, |d| {
        d.set_component_stylesheet(
            "Boat",
            "boat.my",
            "p { width: 50px } .x { width: 60px } div { width: 300px }",
        )
    });
    assert_eq!(widths(&mut d, &["a", "b", "c", "d"]), [800.0; 4]);
    step(&mut d, |d| style(d, &["b", "c"], &["Boat"]));
    assert_eq!(widths(&mut d, &["a", "b", "c", "d"]), [800.0, 50.0, 60.0, 800.0]);
    step(&mut d, |d| style(d, &["a"], &["Boat"]));
    step(&mut d, |d| style(d, &["c"], &["Crew"]));
    assert_eq!(widths(&mut d, &["a", "b", "c", "d"]), [300.0, 50.0, 300.0, 800.0]);
    step(&mut d, |d| style(d, &["b"], &[]));
    assert_eq!(widths(&mut d, &["b"]), [300.0]);
    assert_eq!(told(&d), "");
    let c = id(&d, "c");
    assert_eq!(d.styled_by(c).collect::<Vec<_>>(), ["Crew"]);
}

#[test]
fn their_rules_win_over_the_pages_and_the_later_components_over_the_earlier() {
    let mut d = page();
    step(&mut d, |d| {
        d.set_component_stylesheet("Boat", "boat.my", "p { width: 50px }");
        d.set_component_stylesheet("Yard", "yard.my", "p { width: 70px }");
        style(d, &["b"], &["Boat", "Yard"]);
        style(d, &["c"], &["Yard", "Boat"]);
        style(d, &["d"], &["Boat"]);
    });
    assert_eq!(widths(&mut d, &["b", "c", "d"]), [70.0, 50.0, 50.0]);
    // The page's own is later, and as specific.
    step(&mut d, |d| d.set_stylesheet("page.css", "p { width: 20px }"));
    assert_eq!(widths(&mut d, &["b", "c", "d"]), [70.0, 50.0, 50.0]);
    step(&mut d, |d| d.set_stylesheet("page.css", "div p { width: 20px }"));
    assert_eq!(widths(&mut d, &["b", "c", "d"]), [20.0, 20.0, 50.0]);
}

#[test]
fn a_sheet_given_again_takes_the_place_of_the_one_before() {
    let mut d = page();
    style(&mut d, &["b", "c"], &["Boat"]);
    let css = "@keyframes swell { to { width: 1px } } p:first-child { width: 50px } p + p { width: 40px } p::before { content: 'o' }";
    step(&mut d, |d| {
        assert_eq!(d.set_component_stylesheet("Boat", "boat.my", css), Change::Changed);
    });
    assert_eq!(widths(&mut d, &["b", "c", "d"]), [50.0, 40.0, 800.0]);
    assert_eq!(d.set_component_stylesheet("Boat", "boat.my", css), Change::Unchanged);
    step(&mut d, |d| {
        assert!(
            d.set_component_stylesheet("Boat", "boat.my", "@media (min-width: 1px) { p { width: 30px } }")
                .changed()
        );
    });
    assert_eq!(widths(&mut d, &["b", "c", "d"]), [30.0, 30.0, 800.0]);
    step(&mut d, |d| {
        assert!(d.set_component_stylesheet("Boat", "boat.my", " \n ").changed());
    });
    assert_eq!(widths(&mut d, &["b", "c", "d"]), [800.0; 3]);
    assert_eq!(d.set_component_stylesheet("Boat", "boat.my", ""), Change::Unchanged);
    assert_eq!(
        d.set_component_stylesheet("", "boat.my", "p {}"),
        Change::Failed(SetError::Invalid)
    );
}

#[test]
fn what_its_sheet_imports_is_the_components_too_and_goes_with_it() {
    let mut d = page();
    style(&mut d, &["b"], &["Boat"]);
    d.set_component_stylesheet("Boat", "ui/boat.my", "@import 'sea.css'; p { height: 20px }");
    d.load_links_with(|address| {
        assert_eq!(
            address, "sea.css",
            "it's from the page, as those of any sheet a host sets"
        );
        Ok((address.into(), "p { width: 50px }".into()))
    });
    step(&mut d, |_| ());
    assert_eq!(widths(&mut d, &["b", "c"]), [50.0, 800.0]);
    step(&mut d, |d| d.set_component_stylesheet("Boat", "ui/boat.my", ""));
    assert_eq!(widths(&mut d, &["b", "c"]), [800.0, 800.0]);
}

#[test]
fn a_scope_without_a_start_is_the_components_outermost_element() {
    let mut d = page();
    step(&mut d, |d| {
        d.set_component_stylesheet(
            "Boat",
            "boat.my",
            "@scope { :scope { width: 200px } :scope > .x { width: 60px } }",
        );
        style(d, &["a", "b", "c", "d"], &["Boat"]);
    });
    assert_eq!(widths(&mut d, &["a", "b", "c", "d"]), [200.0, 200.0, 60.0, 200.0]);
    // `b` is another component's now, and `c` one the component is made of.
    step(&mut d, |d| style(d, &["a"], &[]));
    assert_eq!(widths(&mut d, &["a", "b", "c", "d"]), [800.0, 200.0, 200.0, 200.0]);
}

#[test]
fn whats_wrong_in_them_is_told_in_the_authors_file() {
    let mut d = page();
    let css = "\n\n      p { colr: red }\n      body { margin: 0 }\n";
    d.set_component_stylesheet("Boat", "boat.my", css);
    let said = told(&d);
    assert!(said.contains("boat.my:3:11: error[unknown-property]"), "{said}");
    assert!(said.contains("boat.my:4:7: warning[component-style]"), "{said}");
    assert!(said.contains("outside the component"), "{said}");
    d.set_component_stylesheet("Boat", "boat.my", "p { color: red }");
    assert_eq!(told(&d), "");
}

#[test]
fn only_an_element_can_be_styled_by_one_and_its_copies_are_too() {
    let mut d = page();
    let text = d.tree().children(id(&d, "b")).next().unwrap();
    assert_eq!(d.set_styled_by(text, &["Boat"]), Change::Failed(SetError::NotTaken));
    d.set_component_stylesheet("Boat", "boat.my", "p { width: 50px }");
    let b = id(&d, "b");
    assert_eq!(d.set_styled_by(b, &["Boat"]), Change::Changed);
    assert_eq!(d.set_styled_by(b, &["Boat"]), Change::Unchanged);
    step(&mut d, |d| d.remove(b).unwrap());
    assert_eq!(d.set_styled_by(b, &["Boat"]), Change::Failed(SetError::Gone));
    // What comes in its place isn't the component's.
    let parent = id(&d, "a");
    let mut new = None;
    step(&mut d, |d| new = d.create_element(parent, None, "p", &[]).ok());
    assert_eq!(d.styled_by(new.unwrap()).count(), 0);
    assert_eq!(d.element_rect(new.unwrap()).unwrap().w, 800.0);
}

#[test]
fn a_reconciler_says_whose_styles_each_element_has() {
    let mut d = page();
    let root = id(&d, "a");
    for n in ["b", "c"] {
        let node = id(&d, n);
        d.remove(node).unwrap();
    }
    d.set_component_stylesheet("Boat", "boat.my", "p { width: 50px }");
    d.set_component_stylesheet("Yard", "yard.my", "p { width: 70px }");
    let mut ui = Reconciler::new(root);
    let mut build = |d: &mut Document, rows: &[&[&str]]| -> (Vec<NodeId>, Change) {
        ui.begin(d).unwrap();
        let mut made = vec![];
        for by in rows {
            made.push(ui.open(d, &Element::new("p").styled_by(by)).unwrap());
            ui.text(d, "x").unwrap();
            ui.close(d);
        }
        (made, ui.end(d))
    };
    let mut made = vec![];
    step(&mut d, |d| {
        made = build(d, &[&["Boat"], &["Boat", "Yard"], &[]]).0;
    });
    let all = |d: &Document| -> Vec<f32> { made.iter().map(|&n| d.element_rect(n).unwrap().w).collect() };
    assert_eq!(all(&d), [50.0, 70.0, 800.0]);
    assert_eq!(build(&mut d, &[&["Boat"], &["Boat", "Yard"], &[]]).1, Change::Unchanged);
    step(&mut d, |d| {
        assert_eq!(build(d, &[&[], &["Boat"], &["Yard"]]).1, Change::Changed);
    });
    assert_eq!(all(&d), [800.0, 50.0, 70.0]);
}
