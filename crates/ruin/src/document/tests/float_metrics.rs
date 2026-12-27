use super::*;

#[test]
fn mixed_line_metrics_beside_stacked_floats_match_chrome() {
    let mut d = Document::from_html("float-metrics.html", include_str!("data/float-metrics-browser.html"));
    d.add_font(
        "Ahem",
        include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default(),
    );
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let mut failures = Vec::new();
    for row in include_str!("data/float-metrics-browser.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let section = d.element_by_id(fields[0]).unwrap();
        let p = d.tree.children(section).last().unwrap();
        let layout = &d.current().unwrap().layout;
        let origin = layout.box_of(section).unwrap().rect;
        if fields[1] == "height" {
            let actual = layout.box_of(p).unwrap().rect.h;
            let want: f32 = fields[2].parse().unwrap();
            if (actual - want).abs() > 0.1 {
                failures.push(format!("{} height {actual} != {want}", fields[0]));
            }
            continue;
        }
        let mut owner = p;
        let mut cluster: u32 = fields[1].parse().unwrap();
        if fields[0] == "box" {
            if cluster == 3 || cluster == 4 {
                owner = d.tree.children(p).find(|&n| d.tree.element(n).is_some()).unwrap();
                cluster -= 3;
            } else if cluster > 4 {
                // The outer text stores the inline object as a three-byte U+FFFC, replacing BB.
                cluster += 1;
            }
        }
        let text = layout.texts.iter().find(|t| t.owner == owner).unwrap();
        let glyph = text.paragraph.glyphs.iter().find(|g| g.cluster == cluster).unwrap();
        let actual = [text.rect.x - origin.x + glyph.x, text.rect.y - origin.y + glyph.y];
        let want: Vec<f32> = fields[2..].iter().map(|v| v.parse().unwrap()).collect();
        if actual.iter().zip(&want).any(|(a, b)| (a - b).abs() > 0.1) {
            failures.push(format!("{} cluster {cluster}: {actual:?} != {want:?}", fields[0]));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn float_metrics_live_resources_and_worker_layouts_match_fresh_documents() {
    let html = include_str!("data/float-metrics-browser.html");
    let make = |pool| {
        let mut d = Document::from_html("float-metrics.html", html);
        d.add_font(
            "Ahem",
            include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
            FaceInfo::default(),
        );
        d.set_jobs(pool);
        d
    };
    let mut serial = make(Pool::serial());
    let mut workers = make(Pool::new(crate::jobs::Scoped(4)));
    for css in [
        "",
        ".first,.second{display:none}",
        "",
        ".tall{font-size:30px;line-height:70px}",
        ".first{height:70px}.second{height:10px}",
        ".first,.second{float:right;clear:right}",
        "section{width:180px}",
        ".tall{vertical-align:bottom}",
        ".first,.second{display:none}",
        "",
    ] {
        let mut fresh = make(Pool::serial());
        fresh.set_stylesheet("mutation.css", css);
        let expected = fresh.frame(viewport()).display_list;
        for doc in [&mut serial, &mut workers] {
            step(doc, |d| d.set_stylesheet("mutation.css", css));
            assert_eq!(doc.current().unwrap().display_list, expected, "{css}");
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}
