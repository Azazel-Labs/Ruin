//! Inline elements that `position: relative` moves, in a live page: drawn as a fresh frame however they're changed, and
//! found where they're drawn.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px } p { margin: 0 } #d { width: 260px; padding-top: 20px }
    .rel { position: relative } .to { left: 9px; top: 5px } .back { right: 30px; bottom: 12px } .far { left: 10vw }
    .share { left: 10% } .deco { text-decoration: underline line-through } .ground { background: #fd0; border: 1px solid red }
    .fade { opacity: 0.5 } .ring { outline: 2px solid } .wide { letter-spacing: 3px } .shade { text-shadow: 1px 1px red }
    .narrow { width: 150px } .mid { text-align: center } .rl { writing-mode: vertical-rl; height: 120px }
    .lr { writing-mode: vertical-lr; height: 120px } .first::first-line { color: blue; font-size: 18px }
    .cut { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; width: 100px }
    q { display: inline-block; width: 20px; height: 9px; background: red } em { float: left; width: 9px; height: 9px }
    u { position: absolute; width: 5px; height: 5px; background: blue }
</style></head><body><p id="d">one two <span id="s" class="rel to">three <i id="i">four five <q></q> six</i> <em></em><u></u> seven</span> eight
    nine ten</p><p id="p">after it</p></body></html>"#;

fn open() -> Document {
    let mut doc = Document::from_html("relative_text.html", PAGE);
    assert_eq!(doc.diagnostics().len(), 0, "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    doc
}

#[test]
fn a_change_draws_as_a_fresh_frame() {
    let mut doc = open();
    let [d, s, i] = ["d", "s", "i"].map(|id| doc.element_by_id(id).unwrap());
    for around in ["", "narrow", "mid", "rl", "lr", "first", "cut"] {
        step(&mut doc, |doc| _ = doc.set_class(d, around, true));
        for node in [s, i] {
            for class in [
                "rel", "to", "back", "far", "share", "deco", "ground", "fade", "ring", "wide", "shade",
            ] {
                let on = node == s && ["rel", "to"].contains(&class);
                step(&mut doc, |doc| _ = doc.set_class(node, class, !on));
                step(&mut doc, |doc| _ = doc.set_class(node, class, on));
            }
        }
        let text = doc.tree().children(i).next().unwrap();
        step(&mut doc, |doc| _ = doc.set_text(text, "other words "));
        step(&mut doc, |doc| _ = doc.set_text(text, "four five "));
        for left in ["1px", "2px", "2.5px", "auto"] {
            step(&mut doc, |doc| {
                _ = doc.set_attr(s, "style", Some(&format!("left: {left}")))
            });
        }
        step(&mut doc, |doc| _ = doc.set_attr(s, "style", None));
        step(&mut doc, |doc| _ = doc.set_class(d, around, false));
    }
}

/// Its box and what a pointer finds are where its text is drawn, and nowhere else.
#[test]
fn it_is_found_where_it_is_drawn() {
    let mut doc = open();
    let [d, s, i] = ["d", "s", "i"].map(|id| doc.element_by_id(id).unwrap());
    let was = doc.element_rect(i).unwrap();
    step(&mut doc, |doc| {
        _ = doc.set_attr(s, "style", Some("left: 9px; top: -14px"));
    });
    let now = doc.element_rect(i).unwrap();
    assert_eq!((now.x, now.y, now.w, now.h), (was.x, was.y - 19.0, was.w, was.h));
    // Its first letter: the line it was on has none there now, and the block is there.
    let (x, y) = (now.x + now.w - 3.0, now.y + 5.0);
    assert_eq!(doc.hit_test(x, y + 14.0), Some(d));
    assert_eq!(doc.hit_test(x, y), Some(i));
}

/// Its background is behind its text, and an element's around it that isn't moved stays on the line.
#[test]
fn backgrounds_go_with_what_they_are_of() {
    let mut doc = Document::from_html(
        "relative_text.html",
        "<html><head><style>body { margin: 0; font-size: 20px } i { background: #00ff00 }
         b { position: relative; left: 8px; top: 30px; background: #0000ff }</style></head>
         <body><p>one <i>two <b>three</b> four</i></p></body></html>",
    );
    step(&mut doc, |_| {});
    let ground = |color| {
        let color = crate::style::values::Color::from_hex(color);
        let cmds = &doc.current().unwrap().display_list.cmds;
        let mut found = cmds.iter().filter_map(|c| match c {
            Cmd::Fill {
                shape,
                paint: crate::paint::Paint::Solid(c),
                ..
            } if *c == color => Some(shape.rect),
            _ => None,
        });
        let r = found.next().unwrap();
        assert_eq!(found.next(), None);
        r
    };
    let (i, b) = (ground(0x00ff00), ground(0x0000ff));
    assert_eq!(b.y, i.y + 30.0);
    assert!(b.x > i.x + 8.0 && b.right() < i.right(), "{i:?} {b:?}");
}

/// When its text is longer or shorter, and nothing else is laid out again, its line goes with all of it.
#[test]
fn all_of_a_new_text_is_moved() {
    let html =
        "<style>b { position: relative; top: 6px; text-decoration: underline }</style><p>one <b id='b'>x</b> two</p>";
    let mut doc = Document::from_html("relative_text.html", html);
    step(&mut doc, |_| {});
    let b = doc.element_by_id("b").unwrap();
    for text in ["a longer one", "x", "two words", "three"] {
        step(&mut doc, |doc| _ = doc.set_text(b, text));
        let layout = &doc.current().unwrap().layout;
        assert_eq!(layout.texts[0].moved(4 + text.len() - 1), (0.0, 6.0));
        assert_eq!(layout.texts[0].moved(4 + text.len()), (0.0, 0.0));
    }
}

/// A score's badge goes around a longer score, where that is.
#[test]
fn a_badges_box_stays_around_its_text_when_that_grows() {
    let html =
        "<style>b { position: relative; left: 5px; top: -6px; background: #0000ff; border: 2px solid #00ff00 }</style>
        <p>Score <b id='b'>9</b> points</p>";
    let mut doc = Document::from_html("relative_text.html", html);
    step(&mut doc, |_| {});
    let b = doc.element_by_id("b").unwrap();
    let blue = crate::style::values::Color::from_hex(0x0000ff);
    let ground = |doc: &Document| {
        let cmds = &doc.current().unwrap().display_list.cmds;
        let mut fills = cmds.iter().filter_map(|c| match c {
            Cmd::Fill {
                shape,
                paint: crate::paint::Paint::Solid(c),
                ..
            } if *c == blue => Some(shape.rect),
            _ => None,
        });
        fills.next().unwrap()
    };
    let one = ground(&doc);
    for text in ["250", "9", "1,000,000", "31"] {
        step(&mut doc, |doc| _ = doc.set_text(b, text));
        let now = ground(&doc);
        assert_eq!((now.x, now.y, now.h), (one.x, one.y, one.h), "{text}");
        assert!(text.len() == 1 || now.w > one.w, "{text}");
    }
}
