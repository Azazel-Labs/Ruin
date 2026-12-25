use super::*;

/// A page of `n` sections of a heading and two paragraphs, each left out while it's away from the view if `auto`.
fn long_page(n: usize, auto: &str) -> String {
    let mut html = format!(
        "<style>body {{ margin: 0; font-size: 14px }} p, h2 {{ margin: 0 }}
        section {{ {auto} }} #list {{ height: 300px; overflow-y: auto }}</style><div id=list>"
    );
    for i in 0..n {
        html += &format!(
            "<section id=s{i}><h2>Section {i}</h2><p id=p{i}>Some <b>words</b> of it</p><p><a href=x id=a{i}>More</a></p></section>"
        );
    }
    html + "</div>"
}

const AUTO: &str = "content-visibility: auto; contain-intrinsic-size: auto 60px";

fn id(doc: &Document, s: &str) -> NodeId {
    doc.element_by_id(s).unwrap_or_else(|| panic!("no {s}"))
}

/// How many boxes and texts the live frame laid out, and how many commands it draws with.
fn work(doc: &Document) -> (usize, usize, usize) {
    let f = doc.current().unwrap();
    (f.layout.boxes.len(), f.layout.texts.len(), f.display_list.cmds.len())
}

/// Whether what's in section `i` is laid out.
fn shown(doc: &Document, i: usize) -> bool {
    doc.element_rect(id(doc, &format!("p{i}"))).is_some()
}

#[test]
fn a_long_list_lays_out_only_what_is_near_its_view() {
    let mut whole = Document::from_html("whole.html", &long_page(1000, ""));
    whole.update(viewport());
    let mut doc = Document::from_html("long.html", &long_page(1000, AUTO));
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    let (all, some) = (work(&whole), work(&doc));
    println!("whole {all:?} skipping {some:?}");
    assert!(all.0 > 4000 && all.1 >= 3000, "{all:?}");
    assert!(some.0 < 1100 && some.1 < 50, "{some:?}");
    assert!(shown(&doc, 0) && !shown(&doc, 500));
    // Scrolled bit by bit, sections come as they get near and go as they get far.
    for y in (0..3000).step_by(130) {
        step(&mut doc, |d| {
            d.scroll_to(list, (0.0, y as f32));
        });
        let (_, texts, _) = work(&doc);
        assert!(texts < 60, "{texts} texts at {y}");
    }
    assert!(!shown(&doc, 0) && shown(&doc, 45));
    // And all at once, to the end and back.
    for y in [1e6, 20000.0, 0.0] {
        step(&mut doc, |d| {
            d.scroll_to(list, (0.0, y));
        });
        assert!(work(&doc).1 < 60);
    }
    assert!(shown(&doc, 0) && !shown(&doc, 999));
}
