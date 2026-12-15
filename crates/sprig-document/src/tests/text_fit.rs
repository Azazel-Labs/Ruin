//! `text-fit`: lines broken as usual, then their text grown or shrunk to fill their width; changes to the fit,
//! the text or the width draw as a fresh frame does.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 20px; color: #000 }
    #label { width: 80px; white-space: nowrap; line-height: 24px; text-fit: shrink }
    #label.off { text-fit: none }
    #label.half { text-fit: shrink 90% }
    #title { width: 300px; line-height: 1; text-fit: grow }
    #title.wide { width: 400px }
    #para { width: 200px; line-height: 25px; text-fit: grow per-line }
</style></head><body>
    <div id="label">Continue the campaign</div>
    <div id="title">Victory</div>
    <div id="para">Lines broken first and then grown to fill the width, but the last</div>
</body></html>"#;

/// The glyphs drawn in the box of `n`: each one's x, its baseline and its size.
fn glyphs_in(doc: &Document, n: NodeId) -> Vec<(f32, f32, f32)> {
    let frame = doc.current().unwrap();
    let b = frame.layout.box_of(n).unwrap().rect;
    let list = &frame.display_list;
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Glyphs {
                origin, glyphs, size, ..
            } => Some(
                list.run(*glyphs)
                    .iter()
                    .map(move |g| (origin[0] + g.x, origin[1] + g.y, *size)),
            ),
            _ => None,
        })
        .flatten()
        .filter(|&(_, y, _)| y > b.y && y <= b.y + b.h)
        .collect()
}

fn rect(doc: &Document, n: NodeId) -> Rect {
    doc.current().unwrap().layout.box_of(n).unwrap().rect
}

/// Where the last glyph drawn ends, by its size's share of the 20 px it was set at.
fn ink_end(glyphs: &[(f32, f32, f32)]) -> f32 {
    glyphs.iter().map(|g| g.0).fold(0.0, f32::max)
}

#[test]
fn fitted_text_grows_or_shrinks_to_its_width() {
    let mut doc = Document::from_html("fit.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [label, title, para] = ["label", "title", "para"].map(|id| doc.element_by_id(id).unwrap());
    // The label shrinks into its 80 px, its fixed line height kept.
    let small = glyphs_in(&doc, label);
    assert!(small.iter().all(|g| g.2 < 20.0 && g.2 > 5.0), "{small:?}");
    assert!(ink_end(&small) < 80.0);
    let height = rect(&doc, label).h;
    let class = |doc: &mut Document, n, name: &str, on| step(doc, |d| assert!(d.set_class(n, name, on)));
    class(&mut doc, label, "off", true);
    let natural = glyphs_in(&doc, label);
    assert!(natural.iter().all(|g| g.2 == 20.0));
    assert!(ink_end(&natural) > 80.0);
    assert_eq!(rect(&doc, label).h, height);
    class(&mut doc, label, "off", false);
    // A limit stops it shrinking past 90%.
    class(&mut doc, label, "half", true);
    assert!(glyphs_in(&doc, label).iter().all(|g| (g.2 - 18.0).abs() < 0.01));
    class(&mut doc, label, "half", false);

    // The title grows to fill its width, and its line, set from the font size, grows with it.
    let big = glyphs_in(&doc, title);
    let size = big[0].2;
    assert!(size > 40.0 && big.iter().all(|g| g.2 == size), "{big:?}");
    assert!(
        (rect(&doc, title).h - size).abs() < 0.5,
        "{} for {size}",
        rect(&doc, title).h
    );
    class(&mut doc, title, "wide", true);
    let bigger = glyphs_in(&doc, title)[0].2;
    assert!((bigger / size - 4.0 / 3.0).abs() < 0.01, "{bigger} from {size}");
    class(&mut doc, title, "wide", false);
    // New text is fitted again.
    let text = doc.tree().children(title).next().unwrap();
    step(&mut doc, |d| _ = d.set_text(text, "Victory!!"));
    assert!(glyphs_in(&doc, title)[0].2 < size);

    // Per line: every line but the last grows; its 25 px lines keep their height.
    let lines = glyphs_in(&doc, para);
    let mut baselines: Vec<i32> = lines.iter().map(|g| g.1.round() as i32).collect();
    baselines.dedup();
    assert!(baselines.len() >= 3, "{baselines:?}");
    let last = *baselines.last().unwrap();
    assert!(lines.iter().filter(|g| g.1.round() as i32 == last).all(|g| g.2 == 20.0));
    assert!(lines.iter().filter(|g| g.1.round() as i32 != last).all(|g| g.2 > 20.0));
    assert_eq!(rect(&doc, para).h, 25.0 * baselines.len() as f32);
}
