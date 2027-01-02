//! Scrolling to show something: where that goes with margins, paddings, transforms and changes just made.

use super::*;

/// A list 100 tall with rows 40 tall, from `r0` to `r9`, with `style` for it all.
fn list(style: &str) -> Document {
    let rows: String = (0..10)
        .map(|i| format!("<button class='row' id='r{i}'>{i}</button>"))
        .collect();
    let mut doc = Document::from_html(
        "list.html",
        &format!(
            "<style>body {{ margin: 0 }} #list {{ height: 100px; overflow-y: scroll; width: 200px }}
            .row {{ display: block; box-sizing: border-box; width: 100px; height: 40px }} {style}</style>
            <div id='list'>{rows}</div>"
        ),
    );
    step(&mut doc, |_| {});
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn at(doc: &Document) -> f32 {
    doc.scroll_offset(id(doc, "list")).1
}

/// Shows row `i` as the list is scrolled to `from`, and says where that scrolls it.
fn shows(doc: &mut Document, i: usize, from: f32) -> f32 {
    let (l, row) = (id(doc, "list"), id(doc, &format!("r{i}")));
    step(doc, |d| _ = d.scroll_to(l, (0.0, from)));
    step(doc, |d| _ = d.scroll_into_view(row));
    at(doc)
}

#[test]
fn what_is_shown_keeps_its_scroll_margin_clear_of_the_scroll_padding() {
    let mut doc = list(".row { scroll-margin: 7px 0 3px } #list { scroll-padding: 10px 0 20px }");
    // Row 5 is from 200 to 240.
    assert_eq!(shows(&mut doc, 5, 0.0), 240.0 + 3.0 + 20.0 - 100.0);
    assert_eq!(shows(&mut doc, 5, 300.0), 200.0 - 7.0 - 10.0);
    // One that's clear of them already stays.
    assert_eq!(shows(&mut doc, 5, 170.0), 170.0);
    // Percentages are of the list's own size.
    let mut doc = list("#list { scroll-padding-bottom: 15% }");
    assert_eq!(shows(&mut doc, 5, 0.0), 240.0 + 15.0 - 100.0);
    // Tab shows what it goes to the same.
    let mut doc = list(".row { scroll-margin: 7px } #list { scroll-padding: 10px }");
    let first = id(&doc, "r4");
    step(&mut doc, |d| _ = d.focus(User::FIRST, Some(first), FocusFrom::Script));
    step(&mut doc, |d| {
        _ = d.key_down(User::FIRST, Key::Tab, Modifiers::default())
    });
    assert_eq!(at(&doc), 240.0 + 17.0 - 100.0);
}

#[test]
fn margins_and_paddings_there_is_no_room_for_are_left_out() {
    // With its margins it's taller than the list: it's shown by itself, clear of the padding.
    let mut doc = list(".row { scroll-margin: 40px } #list { scroll-padding: 10px }");
    assert_eq!(shows(&mut doc, 5, 180.0), 180.0);
    assert_eq!(shows(&mut doc, 5, 0.0), 250.0 - 100.0);
    // And so without the padding.
    let mut doc = list(".row { height: 90px } #list { scroll-padding: 10px }");
    assert_eq!(shows(&mut doc, 2, 175.0), 175.0);
    assert_eq!(shows(&mut doc, 2, 0.0), 170.0);
    // One that's too tall for the list shows its start, under the padding.
    let mut doc = list(".row { height: 150px } #list { scroll-padding: 10px }");
    assert_eq!(shows(&mut doc, 2, 0.0), 290.0);
}

#[test]
fn what_a_transform_moves_is_shown_where_it_is_drawn() {
    let mut doc = list("#r5 { transform: translateY(100px) } #r2 { scale: 2; margin: 20px 0 }");
    // Laid out from 240 to 280, and drawn 100 further down.
    assert_eq!(shows(&mut doc, 5, 0.0), 380.0 - 100.0);
    // From 100 to 140, drawn from 80 to 160.
    assert_eq!(shows(&mut doc, 2, 200.0), 80.0);
    assert_eq!(shows(&mut doc, 2, 0.0), 60.0);
    // In a list that is itself drawn at half its size, the scroll is still in the list's own pixels.
    let mut doc = list("#list { scale: 0.5 }");
    assert_eq!(shows(&mut doc, 5, 0.0), 140.0);
    let r5 = id(&doc, "r5");
    assert_eq!(doc.scroll_into_view(r5), doc.drawn_rect(r5));
}

#[test]
fn changes_just_made_count_in_what_is_shown() {
    // The focus brings a margin, which the next update has the styles of.
    let mut doc = list(".row:focus { scroll-margin: 15px }");
    let r5 = id(&doc, "r5");
    step(&mut doc, |d| {
        d.focus(User::FIRST, Some(r5), FocusFrom::Keyboard);
        d.scroll_into_view(r5);
    });
    assert_eq!(at(&doc), 155.0);
    // It goes as far as it would have with them at once, and not from where the old styles sent it.
    let mut doc = list(".up .row { height: 20px }");
    let (l, r5) = (id(&doc, "list"), id(&doc, "r5"));
    step(&mut doc, |d| {
        d.set_class(l, "up", true);
        d.scroll_into_view(r5);
    });
    assert_eq!(at(&doc), 20.0);
    // One that isn't laid out yet is shown once it is.
    let mut doc = list("#r8 { display: none } #list.all #r8 { display: block }");
    let (l, r8) = (id(&doc, "list"), id(&doc, "r8"));
    step(&mut doc, |d| {
        d.set_class(l, "all", true);
        assert_eq!(d.scroll_into_view(r8), None);
    });
    assert_eq!(at(&doc), 260.0);
    // What the app scrolls after it stays.
    step(&mut doc, |d| {
        d.set_class(l, "all", false);
        d.scroll_into_view(r5_of(d));
        d.scroll_to(l, (0.0, 0.0));
    });
    assert_eq!(at(&doc), 0.0);
}

fn r5_of(doc: &Document) -> NodeId {
    id(doc, "r5")
}

#[test]
fn of_two_shown_before_an_update_the_last_is() {
    let mut doc = list(".big .row { height: 50px }");
    let (l, r2, r7) = (id(&doc, "list"), id(&doc, "r2"), id(&doc, "r7"));
    step(&mut doc, |d| {
        d.set_class(l, "big", true);
        d.scroll_into_view(r7);
        d.scroll_into_view(r2);
    });
    assert!((50.0..=100.0).contains(&at(&doc)), "{}", at(&doc));
}

#[test]
fn a_list_that_glides_goes_on_to_where_the_styles_just_made_have_it() {
    let mut doc = list("#list { scroll-behavior: smooth } .row:focus { scroll-margin: 15px }");
    let r5 = id(&doc, "r5");
    step(&mut doc, |d| {
        d.focus(User::FIRST, Some(r5), FocusFrom::Keyboard);
        d.scroll_into_view(r5);
    });
    step(&mut doc, |d| d.set_time(5.0));
    assert_eq!(at(&doc), 155.0);
}

#[test]
fn a_list_over_a_scrolled_page_goes_by_its_own_scroll_alone() {
    let rows: String = (0..10)
        .map(|i| format!("<div class='row' id='r{i}'>{i}</div>"))
        .collect();
    for over in [
        "<div class='over' style='position: fixed'>",
        "<dialog class='over' id='dialog' style='margin: 0; padding: 0; border: 0'>",
    ] {
        let end = if over.starts_with("<div") {
            "</div>"
        } else {
            "</dialog>"
        };
        let mut doc = Document::from_html(
            "over.html",
            &format!(
                "<style>body {{ margin: 0 }} #page {{ height: 300px; overflow-y: scroll }} .tall {{ height: 2000px }}
                .over {{ top: 0; left: 0 }} #list {{ height: 100px; overflow-y: scroll }} .row {{ height: 40px }}</style>
                <div id='page'><div class='tall'></div>{over}<div id='list'>{rows}</div>{end}</div>"
            ),
        );
        step(&mut doc, |_| {});
        if let Some(dialog) = doc.element_by_id("dialog") {
            step(&mut doc, |d| _ = d.show_modal(User::FIRST, dialog));
        }
        let (page, r5) = (id(&doc, "page"), id(&doc, "r5"));
        step(&mut doc, |d| _ = d.scroll_to(page, (0.0, 500.0)));
        step(&mut doc, |d| _ = d.scroll_into_view(r5));
        assert_eq!((doc.scroll_offset(page).1, at(&doc)), (500.0, 140.0), "{over}");
    }
}
