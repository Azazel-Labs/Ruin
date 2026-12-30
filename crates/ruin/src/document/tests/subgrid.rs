//! `subgrid` on a live page: what changes in one card moves the others.

use super::*;

const PAGE: &str = r#"<style>
    body { margin: 0; font: 20px/30px sans-serif }
    #g { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px; width: 320px }
    .s { display: grid; grid-row: span 3; grid-template-rows: subgrid; row-gap: 4px; padding: 5px; background: #ccc;
      row-rule: 2px solid #f00 }
    .lanes { display: grid-lanes !important } .down { writing-mode: vertical-lr } .apart { contain: layout }
    .wide { grid-column: span 2; grid-template: auto / subgrid }
</style><body><div id="g"><div class="s" id="s"><div id="a">a</div><div id="b">b</div><div id="c">c</div></div><div class="s"
  id="t"><div id="d">d</div><div class="s" id="u" style="grid-row: span 2"><div id="e">e</div><div id="f">f</div></div></div><div
  id="h">h</div></div><p id="after">on</p></body>"#;

fn top(doc: &Document, name: &str) -> f32 {
    let node = doc.element_by_id(name).expect("an element of that id");
    doc.current().unwrap().layout.box_of(node).expect("a box").rect.y
}

/// Each change leaves the page, its lines too, as a fresh one of the same content is.
#[test]
fn subgrids_follow_the_grid_they_are_in() {
    for class in ["", "lanes"] {
        let mut doc = Document::from_html("subgrid.html", PAGE);
        let of = |doc: &Document, id: &str| doc.element_by_id(id).unwrap();
        let [g, s, t, u, a, b, e, h] = ["g", "s", "t", "u", "a", "b", "e", "h"].map(|id| of(&doc, id));
        step(&mut doc, |doc| _ = doc.set_attr(g, "class", Some(class)));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        step(&mut doc, |doc| {
            _ = doc.set_text(a, "words that need more lines than one")
        });
        step(&mut doc, |doc| _ = doc.set_attr(e, "style", Some("height: 90px")));
        step(&mut doc, |doc| _ = doc.set_attr(e, "style", None));
        step(&mut doc, |doc| _ = doc.set_text(a, "a"));
        step(&mut doc, |doc| {
            _ = doc.set_attr(u, "style", Some("grid-row: span 2; row-gap: 40px; padding: 9px"))
        });
        step(&mut doc, |doc| _ = doc.set_attr(t, "class", Some("s apart")));
        step(&mut doc, |doc| {
            _ = doc.set_attr(b, "style", Some("height: 70px; margin: 3px"))
        });
        step(&mut doc, |doc| _ = doc.set_attr(t, "class", Some("s wide")));
        step(&mut doc, |doc| _ = doc.set_attr(s, "class", Some("s down")));
        step(&mut doc, |doc| {
            _ = doc.set_attr(s, "style", Some("grid-template-rows: none"))
        });
        step(&mut doc, |doc| _ = doc.set_attr(h, "style", Some("display: none")));
        step(&mut doc, |doc| _ = doc.set_attr(g, "style", Some("display: block")));
        step(&mut doc, |doc| _ = doc.set_attr(b, "style", None));
        step(&mut doc, |doc| {
            _ = doc.set_attr(g, "style", Some("width: 200px; row-gap: 0"))
        });
        step(&mut doc, |doc| _ = doc.set_attr(s, "class", Some("s lanes")));
        step(&mut doc, |doc| _ = doc.set_attr(s, "style", None));
        step(&mut doc, |doc| _ = doc.set_attr(t, "class", Some("s")));
        step(&mut doc, |doc| _ = doc.set_attr(t, "style", Some("display: none")));
        step(&mut doc, |doc| _ = doc.set_attr(t, "style", None));
    }
}

/// A part that grows in one card moves the parts below it in the other, however deep they are.
#[test]
fn a_part_that_grows_moves_the_other_cards() {
    let mut doc = Document::from_html("subgrid.html", PAGE);
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |_| {});
    let had = top(&doc, "f");
    assert_eq!(top(&doc, "c"), had);
    step(&mut doc, |d| _ = d.set_attr(a, "style", Some("height: 100px")));
    assert_eq!((top(&doc, "c"), top(&doc, "f")), (had + 70.0, had + 70.0));
}

/// So it does whatever changes after whatever else: classes and styles of each box, picked at random but always the same.
#[test]
fn subgrids_follow_any_changes() {
    const CLASSES: &[&str] = &[
        "",
        "s",
        "s lanes",
        "s wide",
        "s wide lanes",
        "s down",
        "s apart",
        "s lanes down",
    ];
    const STYLES: &[&str] = &[
        "",
        "height: 70px",
        "display: none",
        "display: block",
        "row-gap: 9px; padding: 3px 7px",
        "grid-template: subgrid / subgrid; grid-area: span 2 / span 2",
        "grid-template: subgrid [x] / 40px 1fr",
        "grid-template-columns: repeat(3, auto); direction: rtl",
        "grid-column: 2; margin: 5%",
        "width: 60px; align-self: end",
    ];
    let mut seed = 1u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as usize % n
    };
    for _ in 0..12 {
        let mut doc = Document::from_html("subgrid.html", PAGE);
        let mut said = String::new();
        for _ in 0..25 {
            let id = ["g", "s", "t", "u", "a", "b", "d", "e", "h"][pick(9)];
            let node = doc.element_by_id(id).unwrap();
            let (name, value) = match pick(3) {
                0 => ("class", CLASSES[pick(CLASSES.len())]),
                1 => ("style", STYLES[pick(STYLES.len())]),
                _ => ("", ["one", "words that need more lines than one"][pick(2)]),
            };
            said += &format!("{id} {name} {value:?}\n");
            match name {
                "" if !matches!(id, "g" | "s" | "t" | "u") => _ = doc.set_text(node, value),
                "" => continue,
                _ => _ = doc.set_attr(node, name, Some(value)),
            }
            doc.update(viewport());
            let live = doc.current().unwrap();
            let live = (live.layout.size, live.display_list.clone());
            let fresh = doc.frame(viewport());
            assert_eq!(live.0, fresh.layout.size, "the page's size after\n{said}");
            assert!(live.1 == fresh.display_list, "what's drawn after\n{said}");
        }
    }
}
