//! Scroll buttons, scroll markers, groups of links to scrolled targets, and initial targets (CSS Overflow 5, CSS
//! Scroll Snap 2): carousels and tabs with no code.

use super::*;
use crate::document::access::{AccessStates, Role};
use crate::document::{Button, FocusFrom, Input, Key, KeyOutcome, PadButton, Pointer, User};
use crate::dom::{ElementState, Side};

const U: User = User::FIRST;

/// Five slides of 200 pixels in a scroll container 200 wide, with a button at each side and a marker for each.
fn page(css: &str) -> Document {
    let mut doc = Document::from_html("carousel.html", &html(css));
    assert_eq!(doc.diagnostics(), &[], "{css}");
    doc.update(viewport());
    doc
}

fn html(css: &str) -> String {
    let slides: String = (0..5)
        .map(|i| format!(r#"<div class="slide" id="s{i}">Slide {i}</div>"#))
        .collect();
    format!(
        r#"<html><head><style>body {{ margin: 0 }}
        #c {{ display: flex; width: 200px; height: 60px; overflow-x: auto; scroll-snap-type: x mandatory;
            scroll-marker-group: after; scrollbar-width: none }}
        #c::scroll-button(*) {{ border: 0; padding: 0; width: 20px; height: 20px; background: #048 }}
        #c::scroll-button(left) {{ content: "<" }}
        #c::scroll-button(right) {{ content: ">" }}
        #c::scroll-button(right):disabled {{ background: #888 }}
        #c::scroll-marker-group {{ display: flex; gap: 10px; height: 10px }}
        .slide {{ flex: 0 0 200px; scroll-snap-align: start }}
        .slide::scroll-marker {{ content: ""; width: 10px; height: 10px; background: #ccc }}
        .slide::scroll-marker:target-current {{ background: #f00 }} {css}</style></head>
        <body><p id="before">before</p><div id="c">{slides}</div><p id="after">after</p></body></html>"#
    )
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// The left and right buttons.
fn buttons(doc: &Document) -> [NodeId; 2] {
    let b = doc.tree().beside(id(doc, "c")).unwrap();
    let side = |s| b.buttons.iter().zip(b.sides).find(|(b, at)| b.is_some() && *at == s);
    [Side::Left, Side::Right].map(|s| side(s).unwrap().0.unwrap())
}

/// The markers in their group, in order.
fn markers(doc: &Document) -> Vec<NodeId> {
    let group = doc.tree().beside(id(doc, "c")).unwrap().group.unwrap();
    doc.tree().children(group).collect()
}

fn has(doc: &Document, node: NodeId, state: ElementState) -> bool {
    doc.tree().node(node).state.contains(state)
}

fn current(doc: &Document) -> Vec<usize> {
    let marks = markers(doc).into_iter().enumerate();
    marks
        .filter(|&(_, m)| has(doc, m, ElementState::TARGET_CURRENT))
        .map(|(i, _)| i)
        .collect()
}

fn x(doc: &Document) -> f32 {
    doc.scroll_offset(id(doc, "c")).0
}

fn rect(doc: &Document, node: NodeId) -> (f32, f32, f32, f32) {
    let r = doc.current().unwrap().layout.box_of(node).unwrap().rect;
    (r.x, r.y, r.w, r.h)
}

fn click(doc: &mut Document, node: NodeId) {
    let (x, y, w, h) = rect(doc, node);
    let pointer = Pointer::mouse(x + w / 2.0, y + h / 2.0);
    let button = Button::Primary;
    step(doc, |d| _ = d.input(U, Input::PointerMove(pointer)));
    step(doc, |d| _ = d.input(U, Input::PointerDown { pointer, button }));
    step(doc, |d| _ = d.input(U, Input::PointerUp { pointer, button }));
}

fn press(doc: &mut Document, button: PadButton) {
    step(doc, |d| _ = d.input(U, Input::Pad { button, down: true }));
    step(doc, |d| _ = d.input(U, Input::Pad { button, down: false }));
}

#[test]
fn buttons_and_markers_are_boxes_beside_the_scroll_container() {
    let doc = page("");
    let c = id(&doc, "c");
    let [left, right] = buttons(&doc);
    let marks = markers(&doc);
    assert_eq!(marks.len(), 5);
    // The buttons come after the container on a line, and the group after them, as in Chrome.
    let end = rect(&doc, c).1 + rect(&doc, c).3;
    assert!(rect(&doc, left).1 >= end && rect(&doc, left).0 < rect(&doc, right).0);
    assert_eq!(rect(&doc, marks[0]).0, 0.0);
    assert!(rect(&doc, marks[0]).1 >= rect(&doc, right).1 + 19.9);
    assert_eq!(rect(&doc, marks[1]).0, 20.0);
    // They're no one's children, and the document says which element each is of.
    let body = doc.tree().node(c).parent().unwrap();
    assert_eq!(
        doc.tree()
            .children(body)
            .filter(|n| doc.tree().element(*n).is_some())
            .count(),
        3
    );
    assert_eq!(doc.tree().scroll_part_of(right), Some(c));
    assert_eq!(doc.tree().scroll_part_of(marks[2]), Some(id(&doc, "s2")));
}

#[test]
fn a_button_scrolls_a_page_and_is_disabled_at_its_end() {
    let mut doc = page("");
    let [left, right] = buttons(&doc);
    assert!(has(&doc, left, ElementState::DISABLED) && !has(&doc, right, ElementState::DISABLED));
    assert_eq!(current(&doc), [0]);
    click(&mut doc, left);
    assert_eq!(x(&doc), 0.0);
    click(&mut doc, right);
    assert_eq!(x(&doc), 200.0);
    assert_eq!(current(&doc), [1]);
    assert!(!has(&doc, left, ElementState::DISABLED));
    for _ in 0..3 {
        click(&mut doc, right);
    }
    assert_eq!(x(&doc), 800.0);
    assert!(has(&doc, right, ElementState::DISABLED));
    assert_eq!(current(&doc), [4]);
    // Styled so: the rule for the disabled one applies.
    let styles = &doc.current().unwrap().styles;
    assert_ne!(
        styles.get(right).unwrap().background_color,
        styles.get(left).unwrap().background_color
    );
}

#[test]
fn a_marker_scrolls_to_its_element_and_is_current() {
    let mut doc = page("");
    let marks = markers(&doc);
    click(&mut doc, marks[3]);
    assert_eq!((x(&doc), current(&doc)), (600.0, vec![3]));
    assert!(has(&doc, marks[2], ElementState::TARGET_BEFORE) && has(&doc, marks[4], ElementState::TARGET_AFTER));
    // Scrolling otherwise moves which is current.
    let c = id(&doc, "c");
    step(&mut doc, |d| _ = d.scroll_to(c, (180.0, 0.0)));
    assert_eq!((x(&doc), current(&doc)), (200.0, vec![1]));
}

#[test]
fn tab_a_pad_and_enter_use_them() {
    let mut doc = page("#c::scroll-marker-group { margin-top: 20px }");
    let ([_, right], marks) = (buttons(&doc), markers(&doc));
    // Tab goes to the markers first, wherever they are, then the buttons but the disabled one, as in Chrome.
    for want in marks.iter().chain([&right]) {
        step(&mut doc, |d| assert_eq!(d.focus_next(U, Toward::Next), Some(*want)));
    }
    step(&mut doc, |d| {
        assert!(matches!(
            d.key_down(U, Key::Enter, Modifiers::NONE),
            KeyOutcome::Scrolled(_)
        ))
    });
    assert_eq!(x(&doc), 200.0);
    // A pad moves down from the button to a marker, over to the next, and presses it.
    press(&mut doc, PadButton::Down);
    let on = doc.focused(U).unwrap();
    assert!(
        marks.contains(&on) || on == id(&doc, "c"),
        "{:?}",
        doc.tree().element(on)
    );
    step(&mut doc, |d| _ = d.focus(U, Some(marks[1]), FocusFrom::Keyboard));
    press(&mut doc, PadButton::Right);
    assert_eq!(doc.focused(U), Some(marks[2]));
    press(&mut doc, PadButton::South);
    assert_eq!((x(&doc), current(&doc)), (400.0, vec![2]));
    // A button pressed to the end keeps the focus, for the pad to go on from.
    step(&mut doc, |d| _ = d.focus(U, Some(right), FocusFrom::Keyboard));
    press(&mut doc, PadButton::South);
    press(&mut doc, PadButton::South);
    assert!(has(&doc, right, ElementState::DISABLED));
    assert_eq!(doc.focused(U), Some(right));
}

#[test]
fn tabs_take_one_tab_stop_and_the_arrow_keys() {
    let mut doc = page("#c { scroll-marker-group: after tabs }");
    let marks = markers(&doc);
    step(&mut doc, |d| _ = d.focus(U, Some(marks[0]), FocusFrom::Keyboard));
    step(&mut doc, |d| _ = d.key_down(U, Key::Right, Modifiers::NONE));
    assert_eq!(doc.focused(U), Some(marks[1]));
    assert_eq!((x(&doc), current(&doc)), (200.0, vec![1]));
    step(&mut doc, |d| _ = d.key_down(U, Key::End, Modifiers::NONE));
    assert_eq!((x(&doc), current(&doc)), (800.0, vec![4]));
    // Nothing else in the group takes Tab.
    step(&mut doc, |d| {
        assert!(!marks.contains(&d.focus_next(U, Toward::Next).unwrap()))
    });
}

#[test]
fn slides_and_styles_that_come_and_go_match_a_fresh_frame() {
    let mut doc = page(
        "#c.none { scroll-marker-group: none } #c.none::scroll-button(left), #c.none::scroll-button(right) { content: none } .slide.plain::scroll-marker { content: none }",
    );
    let c = id(&doc, "c");
    step(&mut doc, |d| {
        _ = d
            .insert_html(c, None, r#"<div class="slide" id="s5">Slide 5</div>"#)
            .unwrap()
    });
    assert_eq!(markers(&doc).len(), 6);
    let (s1, s3) = (id(&doc, "s1"), id(&doc, "s3"));
    step(&mut doc, |d| _ = d.remove(s1));
    assert_eq!(markers(&doc).len(), 5);
    // A slide taken out of the middle and one that loses its marker leave the rest in order.
    step(&mut doc, |d| _ = d.set_class(s3, "plain", true));
    let of: Vec<_> = markers(&doc)
        .iter()
        .map(|&m| doc.tree().scroll_part_of(m).unwrap())
        .collect();
    assert_eq!(of, ["s0", "s2", "s4", "s5"].map(|i| id(&doc, i)));
    step(&mut doc, |d| _ = d.set_class(s3, "plain", false));
    let of: Vec<_> = markers(&doc)
        .iter()
        .map(|&m| doc.tree().scroll_part_of(m).unwrap())
        .collect();
    assert_eq!(of, ["s0", "s2", "s3", "s4", "s5"].map(|i| id(&doc, i)));
    // Moved to the front, its marker goes with it.
    let (s0, s5) = (id(&doc, "s0"), id(&doc, "s5"));
    step(&mut doc, |d| d.move_node(s5, c, Some(s0)).unwrap());
    assert_eq!(doc.tree().scroll_part_of(markers(&doc)[0]), Some(s5));
    // All the boxes go with a class, and come back.
    step(&mut doc, |d| _ = d.set_class(c, "none", true));
    assert!(!doc.tree().has_beside());
    step(&mut doc, |d| _ = d.set_class(c, "none", false));
    assert_eq!(markers(&doc).len(), 5);
    // And with the container itself.
    let right = buttons(&doc)[1];
    step(&mut doc, |d| _ = d.focus(U, Some(right), FocusFrom::Keyboard));
    step(&mut doc, |d| _ = d.remove(c));
    assert!(doc.tree().get(right).is_none() && !doc.tree().has_beside());
    assert_eq!(doc.focused(U), None);
}

const LINKS: &str = r##"<html><head><style>body { margin: 0 }
    nav { scroll-target-group: auto; height: 40px }
    a { color: #000 } a:target-current { color: #f00 }
    #list { height: 100px; overflow-y: auto; scrollbar-width: none }
    section { height: 100px } #three { scroll-initial-target: nearest }</style></head><body>
    <nav><a id="a1" href="#one">One</a> <a id="a2" href="#two">Two</a> <a id="a3" href="#three">Three</a></nav>
    <div id="list"><section id="one">1</section><section id="two">2</section><section id="three">3</section></div>
    </body></html>"##;

#[test]
fn links_of_a_target_group_scroll_and_show_which_is_current() {
    let mut doc = Document::from_html("links.html", LINKS);
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    let list = id(&doc, "list");
    // It starts at its initial target.
    assert_eq!(doc.scroll_offset(list).1, 200.0);
    let links = ["a1", "a2", "a3"].map(|i| id(&doc, i));
    let on = |doc: &Document| links.map(|l| has(doc, l, ElementState::TARGET_CURRENT));
    assert_eq!(on(&doc), [false, false, true]);
    step(&mut doc, |d| _ = d.focus(U, Some(links[1]), FocusFrom::Keyboard));
    step(&mut doc, |d| _ = d.key_down(U, Key::Enter, Modifiers::NONE));
    assert_eq!(doc.scroll_offset(list).1, 100.0);
    assert_eq!(on(&doc), [false, true, false]);
    // Once scrolled, it's no longer put back.
    let one = id(&doc, "one");
    step(&mut doc, |d| _ = d.set_text(one, "changed"));
    assert_eq!(doc.scroll_offset(list).1, 100.0);
}

#[test]
fn a_screen_reader_has_buttons_links_and_tabs() {
    let css = r#"#c::scroll-button(right) { content: ">" / "Next slide" }
        .slide::scroll-marker { content: "" / "Go to " attr(id) }"#;
    let doc = page(css);
    let tree = doc.access_tree(U);
    let next = tree.find(Role::Button, "Next slide").unwrap();
    assert!(!next.states.contains(AccessStates::DISABLED));
    assert!(
        tree.find(Role::Button, "<")
            .unwrap()
            .states
            .contains(AccessStates::DISABLED)
    );
    let first = tree.find(Role::Link, "Go to s0").unwrap();
    assert_eq!(first.current.as_deref(), Some("true"));
    assert_eq!(tree.get(first.parent.unwrap()).unwrap().role, Role::Navigation);
    let doc = page(&format!("{css} #c {{ scroll-marker-group: before tabs }}"));
    let tree = doc.access_tree(U);
    let tabs: Vec<_> = tree
        .with_role(Role::Tab)
        .map(|t| (t.name.as_str(), t.selected))
        .collect();
    assert_eq!(tabs[..2], [("Go to s0", Some(true)), ("Go to s1", Some(false))]);
    assert_eq!(tree.with_role(Role::TabList).count(), 1);
}

#[test]
fn a_page_drawn_once_shows_where_it_is_scrolled() {
    let mut doc = page("");
    let live = doc.current().unwrap().display_list.clone();
    let mut fresh = Document::from_html("carousel.html", &html(""));
    assert_eq!(fresh.frame(viewport()).display_list, live);
    // And it's still the first update that draws everything.
    assert_eq!(fresh.update(viewport()), Damage::Full);
    assert_eq!(doc.update(viewport()), Damage::None);
}

#[test]
fn markers_first_show_as_they_are_and_change_with_their_transitions() {
    let mut doc = page(".slide::scroll-marker { transition: background-color 1s linear }");
    assert_eq!(doc.transitions(), &[], "the current one didn't become so");
    let marks = markers(&doc);
    click(&mut doc, marks[2]);
    let turning: Vec<_> = doc.transitions().iter().map(|t| t.node).collect();
    assert!(turning.len() == 2 && turning.contains(&marks[0]) && turning.contains(&marks[2]));
}

#[test]
fn pressing_any_part_restyles_it_as_what_it_is() {
    let mut doc =
        page("#c::scroll-marker-group:active { background: #0f0 } #c::scroll-button(*):active { color: #f00 }");
    let parts: Vec<NodeId> = doc.tree().scroll_parts().collect();
    assert!(parts.len() > 3);
    for part in parts {
        step(&mut doc, |d| {
            assert!(d.set_state(part, ElementState::ACTIVE, true).changed())
        });
        step(&mut doc, |d| {
            assert!(d.set_state(part, ElementState::ACTIVE, false).changed())
        });
    }
}

/// A button anchored to a carousel that's in a scroll container itself, neither positioned: the button isn't in that
/// scroll container, and goes with the carousel as it scrolls.
#[test]
fn an_anchored_button_follows_its_carousel_in_a_scroll_container() {
    let mut doc = Document::from_html(
        "nested.html",
        r#"<html><head><style>body { margin: 0 }
        #out { width: 300px; height: 100px; overflow-y: auto; scrollbar-width: none }
        #in { anchor-name: --in; width: 200px; height: 60px; overflow-x: auto; scrollbar-width: none }
        #in::scroll-button(right) { content: ">"; position: absolute; position-anchor: --in; top: anchor(top);
            left: anchor(right); width: 20px; height: 20px }
        .pad { height: 80px } #wide { width: 900px; height: 10px }</style></head>
        <body><div id="out"><div class="pad"></div><div id="in"><div id="wide"></div></div>
        <div class="pad"></div></div></body></html>"#,
    );
    assert_eq!(doc.diagnostics(), &[]);
    doc.update(viewport());
    let (out, inner) = (id(&doc, "out"), id(&doc, "in"));
    let button = doc.tree().scroll_parts().next().unwrap();
    for y in [0.0, 30.0, 75.0, 0.0] {
        step(&mut doc, |d| _ = d.scroll_to(out, (0.0, y)));
        let (b, c) = (doc.element_rect(button).unwrap(), doc.element_rect(inner).unwrap());
        assert_eq!((b.x, b.y), (200.0, 80.0 - y));
        assert_eq!(c.y, 80.0 - y);
    }
}

/// `overflow: hidden` with `css` for the scroll container: what a wheel over it, its right button and its last marker
/// scroll it to.
fn hidden(css: &str) -> [f32; 3] {
    let mut doc = page(&format!("#c {{ overflow: hidden; {css} }}"));
    let c = id(&doc, "c");
    let (cx, cy) = (rect(&doc, c).0 + 50.0, rect(&doc, c).1 + 30.0);
    doc.input(U, Input::PointerMove(Pointer::mouse(cx, cy)));
    let mut at = [0.0; 3];
    step(&mut doc, |d| _ = d.input(U, Input::Wheel { dx: 150.0, dy: 0.0 }));
    at[0] = x(&doc);
    let right = buttons(&doc)[1];
    click(&mut doc, right);
    at[1] = x(&doc);
    let last = markers(&doc)[4];
    click(&mut doc, last);
    at[2] = x(&doc);
    assert!(doc.scrollbars_of(c).iter().all(Option::is_none));
    at
}

#[test]
fn overflow_hidden_is_scrolled_by_its_style_and_the_app_alone() {
    assert_eq!(hidden(""), [0.0, 200.0, 800.0]);
    assert_eq!(hidden("scrollbar-width: auto; scroll-snap-type: none")[0], 0.0);
    // One axis hidden and the other not: a wheel moves only that.
    let html = r#"<style>body { margin: 0 } #c { width: 100px; height: 100px; overflow: hidden auto;
        scroll-snap-type: y proximity } #in { width: 300px; height: 300px }</style><body><div id="c"><div id="in">"#;
    let mut doc = Document::from_html("hidden.html", html);
    doc.update(viewport());
    let c = id(&doc, "c");
    doc.input(U, Input::PointerMove(Pointer::mouse(50.0, 50.0)));
    step(&mut doc, |d| _ = d.input(U, Input::Wheel { dx: 40.0, dy: 40.0 }));
    assert_eq!(doc.scroll_offset(c), (0.0, 40.0));
    step(&mut doc, |d| _ = d.scroll_to(c, (30.0, 40.0)));
    assert_eq!(doc.scroll_offset(c), (30.0, 40.0));
    // Without anything that scrolls it, it only clips.
    step(&mut doc, |d| {
        _ = d.set_attr(c, "style", Some("scroll-snap-type: none; overflow: hidden"))
    });
    assert_eq!(doc.scroll_range(c), None);
}

/// The states are worked out again only when something was scrolled, styled or laid out: what's painted on its own, as an
/// animation is, leaves them, and a glide that's stopped where it is doesn't.
#[test]
fn the_current_marker_follows_what_is_changed_between_scrolls() {
    let mut doc = page("#c { scroll-behavior: smooth; scroll-snap-type: none } #s0.wide { flex-basis: 700px }");
    let (c, s0) = (id(&doc, "c"), id(&doc, "s0"));
    step(&mut doc, |d| _ = d.scroll_to(c, (600.0, 0.0)));
    assert_eq!(current(&doc), [3], "where it's headed");
    step(&mut doc, |d| d.set_time(0.02));
    assert!(x(&doc) < 300.0);
    step(&mut doc, |d| d.stop_snapping(c));
    assert!(current(&doc)[0] < 2, "where it stopped");
    step(&mut doc, |d| d.set_time(5.0));
    step(&mut doc, |d| _ = d.scroll_set(c, (600.0, 0.0)));
    assert_eq!(current(&doc), [3]);
    // Nothing scrolls, but what's there moves along.
    step(&mut doc, |d| _ = d.set_class(s0, "wide", true));
    assert_eq!(current(&doc), [0]);
}

/// Counters are in what a screen reader says for a dot, too.
#[test]
fn a_marker_is_read_by_the_number_it_counts() {
    let mut doc = page(
        "#c { counter-reset: slide } #c > div { counter-increment: slide }
         #c > div::scroll-marker { content: counter(slide) / 'Slide ' counter(slide) }
         #c::scroll-button(right) { content: '>' / 'On from ' counter(slide) }",
    );
    step(&mut doc, |_| {});
    let read = |doc: &Document, n| doc.scroll_part_name(n);
    let slides: Vec<_> = markers(&doc).iter().take(2).map(|&m| read(&doc, m).unwrap()).collect();
    assert_eq!(slides, ["Slide 1", "Slide 2"]);
    assert_eq!(read(&doc, buttons(&doc)[1]).unwrap(), "On from 0");
}

/// A scroll button shows the counters its scroll container has as it starts, whatever its items count, and changes none
/// (Chrome 159).
#[test]
fn a_scroll_button_reads_counters() {
    let mut doc = Document::from_html(
        "counters.html",
        r#"<style>
        .s { width: 400px; height: 60px; overflow: auto; counter-reset: n 3 }
        .s.on { counter-reset: n 8 }
        .s div { height: 80px; counter-increment: n }
        .s::scroll-button(up) { content: "up " counter(n); counter-increment: n 5 }
        .s::scroll-button(down) { content: open-quote "down " counter(n, upper-roman) attr(data-x); quotes: "<" ">" }
        p::before { content: open-quote counter(n); quotes: "[" "]" }
        </style><div class="s" id="s" data-x="!"><div></div><div></div></div><p id="p"></p>"#,
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let s = id(&doc, "s");
    let texts = |doc: &Document| {
        let beside = doc.tree.beside(s).unwrap();
        let [up, .., down] = beside.buttons;
        let before = doc.tree.generated(id(doc, "p"))[0];
        [up, down, before].map(|n| {
            let text = doc.tree.node(n.unwrap()).first_child().unwrap();
            doc.tree.node(text).text().unwrap().to_string()
        })
    };
    assert_eq!(texts(&doc), ["up 3", "<down III!", "[5"]);
    // They stand beside it at the top of a page written without a `body`, too.
    let down = rect(&doc, doc.tree.beside(s).unwrap().buttons[3].unwrap());
    assert!(down.1 >= 60.0 && down.3 > 10.0, "{down:?}");
    step(&mut doc, |d| _ = d.set_attr(s, "class", Some("s on")));
    assert_eq!(texts(&doc), ["up 8", "<down VIII!", "[10"]);
    step(&mut doc, |d| _ = d.set_attr(s, "data-x", Some("?")));
    assert_eq!(texts(&doc), ["up 8", "<down VIII?", "[10"]);
}
