//! Scrollbars that a page of the web's styles with `::-webkit-scrollbar`.

use super::*;
use crate::document::{Damage, NodeId};
use crate::paint::Cmd;
use crate::style::values::Color;

/// A page whose list is 100 by 100 inside, with 400px of content, shown in a browser.
fn page(css: &str) -> Browser {
    let html = format!(
        r#"<!doctype html><html><head><style>
            body {{ margin: 0 }}
            #list {{ width: 100px; height: 100px; overflow-y: scroll }}
            #in {{ height: 400px }}
            {css}
        </style></head><body><div id="list"><div id="in"></div></div></body></html>"#
    );
    let mut b = Browser::queued();
    b.show_html("https://a.example/", &html);
    b.document_mut().update(VIEW);
    let told = b.diagnostics();
    assert!(told.is_empty(), "{told:?}");
    b
}

fn id(b: &Browser, id: &str) -> NodeId {
    b.document().element_by_id(id).unwrap()
}

/// Every solid fill on the page, as its rectangle and color.
fn fills(b: &Browser) -> Vec<([f32; 4], u32)> {
    let list = &b.document().current().unwrap().display_list;
    let hex = |c: Color| {
        let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u32);
        r << 16 | g << 8 | b
    };
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Fill {
                shape,
                paint: crate::paint::Paint::Solid(color),
                ..
            } => Some(([shape.rect.x, shape.rect.y, shape.rect.w, shape.rect.h], hex(*color))),
            _ => None,
        })
        .collect()
}

/// Updates, and checks that what's drawn is what a fresh frame draws.
fn update(b: &mut Browser) -> Damage {
    let doc = b.document_mut();
    let damage = doc.update(VIEW);
    let fresh = doc.frame(VIEW);
    let live = doc.current().unwrap();
    assert_eq!(live.display_list.cmds, fresh.display_list.cmds);
    damage
}

fn mouse(x: f32, y: f32) -> Pointer {
    Pointer::mouse(x, y)
}

fn down(pointer: Pointer) -> Input<'static> {
    let button = Button::Primary;
    Input::PointerDown { pointer, button }
}

fn up(pointer: Pointer) -> Input<'static> {
    let button = Button::Primary;
    Input::PointerUp { pointer, button }
}

const PLAIN: &str = "::-webkit-scrollbar { width: 10px }
    ::-webkit-scrollbar-track { background: #00ff00 }
    ::-webkit-scrollbar-thumb { background: #ff0000 }
    ::-webkit-scrollbar-thumb:hover { background: #0000ff }
    ::-webkit-scrollbar-thumb:active { background: #ffff00 }";

#[test]
fn they_take_the_room_and_have_the_colors_their_rules_say() {
    let b = page(PLAIN);
    let content = b.document().element_rect(id(&b, "in")).unwrap();
    assert_eq!(content.w, 90.0);
    assert_eq!(
        fills(&b),
        [
            ([90.0, 0.0, 10.0, 100.0], 0x00ff00),
            ([90.0, 0.0, 10.0, 25.0], 0xff0000)
        ]
    );
}

#[test]
fn hidden_ones_take_no_room_and_draw_nothing() {
    let b = page("#list::-webkit-scrollbar { display: none }");
    assert_eq!(b.document().element_rect(id(&b, "in")).unwrap().w, 100.0);
    assert!(fills(&b).is_empty());
}

#[test]
fn a_mouse_hovers_presses_and_drags_their_thumbs() {
    let mut b = page(PLAIN);
    let (user, list) = (User::FIRST, id(&b, "list"));
    let thumb = |b: &Browser| fills(b)[1];
    b.document_mut().input(user, Input::PointerMove(mouse(95.0, 10.0)));
    update(&mut b);
    assert_eq!(thumb(&b).1, 0x0000ff);
    // On the track, the thumb isn't hovered.
    b.document_mut().input(user, Input::PointerMove(mouse(95.0, 60.0)));
    update(&mut b);
    assert_eq!(thumb(&b).1, 0xff0000);
    b.document_mut().input(user, Input::PointerMove(mouse(95.0, 10.0)));
    b.document_mut().input(user, down(mouse(95.0, 10.0)));
    update(&mut b);
    assert_eq!(thumb(&b).1, 0xffff00);
    // Dragged away from the bar, it's still pressed. It goes 75px for the 300 there are.
    b.document_mut().input(user, Input::PointerMove(mouse(40.0, 40.0)));
    update(&mut b);
    assert_eq!(b.document().scroll_offset(list), (0.0, 120.0));
    assert_eq!(thumb(&b), ([90.0, 30.0, 10.0, 25.0], 0xffff00));
    b.document_mut().input(user, up(mouse(40.0, 40.0)));
    b.document_mut().input(user, Input::PointerMove(mouse(40.0, 41.0)));
    update(&mut b);
    assert_eq!(thumb(&b).1, 0xff0000);
}

#[test]
fn buttons_and_margins_shorten_the_track() {
    let mut b = page(
        "::-webkit-scrollbar { width: 10px }
        ::-webkit-scrollbar-button { height: 8px; background: #ff0000 }
        ::-webkit-scrollbar-track { margin: 2px 0; background: #00ff00 }
        ::-webkit-scrollbar-thumb { background: #0000ff; min-height: 40px }",
    );
    assert_eq!(
        fills(&b),
        [
            ([90.0, 10.0, 10.0, 80.0], 0x00ff00),
            ([90.0, 0.0, 10.0, 8.0], 0xff0000),
            ([90.0, 92.0, 10.0, 8.0], 0xff0000),
            ([90.0, 10.0, 10.0, 40.0], 0x0000ff),
        ]
    );
    let (user, list) = (User::FIRST, id(&b, "list"));
    for (y, to) in [(96.0, 40.0), (96.0, 80.0), (3.0, 40.0)] {
        let at = mouse(95.0, y);
        b.document_mut().input(user, Input::PointerMove(at));
        b.document_mut().input(user, down(at));
        b.document_mut().input(user, up(at));
        update(&mut b);
        assert_eq!(b.document().scroll_offset(list), (0.0, to));
    }
}

#[test]
fn borders_gradients_and_shadows_draw_as_on_a_box() {
    let mut b = page(
        "::-webkit-scrollbar { width: 14px; height: 6px }
        ::-webkit-scrollbar-track { box-shadow: inset 0 0 6px rgba(0, 0, 0, 0.3) }
        ::-webkit-scrollbar-thumb { border: 3px solid transparent; background: #ff0000 content-box; border-radius: 7px }
        ::-webkit-scrollbar-thumb:hover { background: linear-gradient(red, blue); border: 1px solid #00ff00 }
        ::-webkit-scrollbar-corner { background: #0000ff }
        #list { overflow: scroll } #in { width: 300px }",
    );
    let drawn = fills(&b);
    // The lanes stop at the corner: 94px and 86px long.
    assert!(
        drawn.contains(&([89.0, 3.0, 8.0, drawn[0].0[3]], 0xff0000)),
        "{drawn:?}"
    );
    assert_eq!(drawn.last(), Some(&([86.0, 94.0, 14.0, 6.0], 0x0000ff)));
    b.document_mut()
        .input(User::FIRST, Input::PointerMove(mouse(95.0, 5.0)));
    update(&mut b);
    let list = &b.document().current().unwrap().display_list;
    assert!(list.cmds.iter().any(|c| matches!(c, Cmd::InsetShadow { .. })));
    assert!(list.cmds.iter().any(|c| matches!(c, Cmd::Border { .. })));
    // Scrolled, they're drawn again in place.
    let node = id(&b, "list");
    b.document_mut().scroll_to(node, (20.0, 50.0));
    assert!(matches!(update(&mut b), Damage::Paint(_)));
}

#[test]
fn a_class_makes_them_thicker_and_the_page_has_its_bodys() {
    let mut b = page(
        "body::-webkit-scrollbar { width: 20px } body::-webkit-scrollbar-thumb { background: #ff0000 }
        #list { height: auto; overflow: visible }
        .wide #two::-webkit-scrollbar { width: 30px } #two::-webkit-scrollbar { width: 6px }",
    );
    assert_eq!(fills(&b), [([380.0, 0.0, 20.0, 225.0], 0xff0000)]);
    let html = r#"<style>body { margin: 0 } #list { width: 100px; height: 50px; overflow-y: scroll }
        ::-webkit-scrollbar { width: 6px } .wide::-webkit-scrollbar { width: 30px }</style>
        <div id="list"><div id="in"></div></div>"#;
    b.show_html("https://a.example/2", html);
    update(&mut b);
    let width = |b: &Browser| b.document().element_rect(id(b, "in")).unwrap().w;
    assert_eq!(width(&b), 94.0);
    let list = id(&b, "list");
    b.document_mut().set_class(list, "wide", true);
    update(&mut b);
    assert_eq!(width(&b), 70.0);
}

#[test]
fn each_axis_keeps_its_own_room() {
    for mode in ["horizontal-tb", "vertical-rl"] {
        let b = page(&format!(
            "::-webkit-scrollbar {{ width: 14px; height: 6.5px }}
            #list {{ overflow: scroll; writing-mode: {mode} }} #in {{ width: 100%; height: 100% }}"
        ));
        let r = b.document().element_rect(id(&b, "in")).unwrap();
        assert_eq!((r.w, r.h), (86.0, 93.5), "{mode}");
    }
}

#[test]
fn an_ordinary_page_keeps_its_own() {
    let css = format!("<style>#list {{ overflow: scroll; height: 50px }} {PLAIN}</style>");
    let html = format!(r#"{css}<div id="list"><p style="height: 200px"></p></div>"#);
    let mut doc = Document::from_html("page.html", &html);
    doc.update(VIEW);
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["unsupported-selector"]);
    let list = doc.element_by_id("list").unwrap();
    let style = doc.current().unwrap().styles.get(list).unwrap();
    assert!(style.web_bars().is_none());
}

/// Buttons too long for the bar share it, however long they ask to be.
#[test]
fn buttons_as_long_as_a_number_gets_fit_in_the_bar() {
    let mut b = page(
        "::-webkit-scrollbar { width: 10px }
         ::-webkit-scrollbar-button { height: 1e38px; background: #f00; box-shadow: 0 0 9px #f00 }",
    );
    let red: f32 = (fills(&b).iter().filter(|f| f.1 == 0xff0000)).map(|f| f.0[3]).sum();
    assert_eq!(red, 100.0);
    let frame = b.document_mut().frame(VIEW);
    b.document_mut().render(&frame, 1.0);
}
