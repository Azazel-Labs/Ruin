//! What an inline element's background covers of the text before it, in a live page: drawn as a fresh frame however it's
//! changed.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 20px; line-height: 20px } p { margin: 0 } #d { width: 200px }
    .ground { background: #00ff00 } .edge { border: 2px solid #0000ff } .tall { padding: 12px 0 } .back { margin-left: -30px }
    .before { margin-right: -30px } .rel { position: relative; top: -10px } .deco { text-decoration: underline }
    .fade { opacity: 0.5 } .shade { text-shadow: 1px 1px red } .ink { color: #ff0000 } .round { border-radius: 4px }
    .clip { background-image: linear-gradient(red, blue); background-clip: text } .open { line-height: 60px }
    .mid { text-align: center } .rl { writing-mode: vertical-rl; height: 160px } .cut { overflow: hidden; height: 30px }
    q { display: inline-block; width: 20px; height: 9px; background: red }
</style></head><body><p id="d">MMMM MMMM MMMM <span id="s" class="ground">HHH <i id="i">HHHH HHHH <q></q> HH</i> HHH</span> MMM
    MMMM MM</p></body></html>"#;

fn open() -> Document {
    let mut doc = Document::from_html("text_order.html", PAGE);
    assert_eq!(doc.diagnostics().len(), 0, "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    doc
}

/// Where in `doc`'s commands text and fills of green come: `t` for each run of glyphs, `g` for each fill.
fn order(doc: &Document) -> String {
    let green = crate::style::values::Color::from_hex(0x00ff00);
    let cmds = &doc.current().unwrap().display_list.cmds;
    let each = cmds.iter().filter_map(|c| match c {
        Cmd::Fill {
            paint: crate::paint::Paint::Solid(c),
            ..
        } if *c == green => Some('g'),
        Cmd::Glyphs { .. } => Some('t'),
        _ => None,
    });
    each.collect()
}

#[test]
fn a_change_draws_as_a_fresh_frame() {
    let mut doc = open();
    let [d, s, i] = ["d", "s", "i"].map(|id| doc.element_by_id(id).unwrap());
    let text = doc.tree().children(i).next().unwrap();
    for around in ["", "open", "mid", "rl", "cut", "deco", "shade"] {
        step(&mut doc, |doc| _ = doc.set_class(d, around, true));
        for lift in ["tall", "back", "before", "rel"] {
            for node in [s, i] {
                step(&mut doc, |doc| _ = doc.set_class(node, lift, true));
                for class in ["ground", "edge", "deco", "fade", "shade", "ink", "round", "clip"] {
                    let on = node == s && class == "ground";
                    step(&mut doc, |doc| _ = doc.set_class(node, class, !on));
                    step(&mut doc, |doc| _ = doc.set_class(node, class, on));
                }
                step(&mut doc, |doc| _ = doc.set_text(text, "HH "));
                step(&mut doc, |doc| _ = doc.set_text(text, "HHHH HHHH "));
                step(&mut doc, |doc| _ = doc.set_class(node, lift, false));
            }
        }
        step(&mut doc, |doc| _ = doc.set_class(d, around, false));
    }
}

/// A line's background goes over the letters of the line above, and a negative margin puts one over those before it.
#[test]
fn a_background_is_over_the_text_before_it() {
    let mut doc = open();
    let [d, s] = ["d", "s"].map(|id| doc.element_by_id(id).unwrap());
    // Apart, every background is under all the text.
    let apart = order(&doc);
    assert!(
        apart.starts_with('g') && apart.trim_start_matches('g').chars().all(|c| c == 't'),
        "{apart}"
    );
    for lift in ["tall", "back"] {
        step(&mut doc, |doc| _ = doc.set_class(s, lift, true));
        assert!(order(&doc).contains("tg"), "{lift}: {}", order(&doc));
        step(&mut doc, |doc| _ = doc.set_class(s, lift, false));
        assert_eq!(order(&doc), apart);
    }
    // Tall padding is over nothing where the lines have room for it.
    step(&mut doc, |doc| _ = doc.set_class(d, "open", true));
    let open = order(&doc);
    step(&mut doc, |doc| _ = doc.set_class(s, "tall", true));
    assert_eq!(order(&doc), open);
}

/// Spaces a line ends with have no background, but preserved ones do.
#[test]
fn spaces_at_a_lines_end_have_no_background() {
    let width = |style: &str| {
        let mut doc = Document::from_html(
            "spaces.html",
            &format!(
                "<html><head><style>body {{ margin: 0; font-size: 20px }} p {{ margin: 0; width: 100px; {style} }}
                 i {{ background: #00ff00 }}</style></head><body><p>MM<i> </i><q>MMMMM</q></p></body></html>"
            ),
        );
        step(&mut doc, |_| {});
        let green = crate::style::values::Color::from_hex(0x00ff00);
        let cmds = &doc.current().unwrap().display_list.cmds;
        let fills = cmds.iter().filter_map(|c| match c {
            Cmd::Fill {
                shape,
                paint: crate::paint::Paint::Solid(c),
                ..
            } if *c == green => Some(shape.rect.w),
            _ => None,
        });
        fills.sum::<f32>()
    };
    assert_eq!(width(""), 0.0);
    assert!(width("white-space: pre-wrap") > 1.0);
    // In the middle of a line it's drawn.
    assert!(width("white-space: nowrap") > 1.0);
}
