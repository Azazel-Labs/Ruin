use super::*;
use crate::dom::Namespace;

#[test]
fn case_flags_restyle_live_attributes_and_uppercase_direction_shapes_text() {
    let html = r#"<style>
        body{margin:0} #p{width:180px} [data-state=READY i]{color:red}
        :is([data-state=ready s]){background:blue} :where([dir=RTL s]){border:1px solid green}
        </style><p id="p" dir="RTL" data-state="Ready">123!</p>"#;
    let mut doc = Document::from_html("case.html", html);
    let p = doc.element_by_id("p").unwrap();
    let mut renderer = crate::paint::cpu::Renderer::new();
    for (state, direction) in [("Ready", "RTL"), ("ready", "LtR"), ("READY", "rTl"), ("waiting", "ltr")] {
        let damage = step(&mut doc, |d| {
            d.set_attr(p, "data-state", Some(state));
            d.set_attr(p, "dir", Some(direction));
        });
        let frame = doc.current().unwrap().clone();
        let t = frame.layout.texts.iter().find(|t| t.owner == p).unwrap();
        let mut glyphs: Vec<_> = t.paragraph.glyphs.iter().collect();
        glyphs.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(
            glyphs.iter().map(|g| g.cluster).collect::<Vec<_>>(),
            if direction.eq_ignore_ascii_case("rtl") {
                vec![3, 0, 1, 2]
            } else {
                vec![0, 1, 2, 3]
            }
        );
        let changed = match &damage {
            Damage::Paint(r) => Some(r.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        let image = renderer.render(&frame.display_list, doc.engine_mut(), changed).clone();
        assert_eq!(image, doc.render(&frame, 1.0));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}

#[test]
fn svg_namespace_survives_creation_fragments_clones_and_moves() {
    let html = r#"<style>[lang=en]{opacity:.25} [lang=EN s]{fill:red}</style>
        <div id="host"></div><svg id="svg" width="100" height="100"><g id="group" lang="EN"/></svg>"#;
    let mut doc = Document::from_html("namespace.html", html);
    let svg = doc.element_by_id("svg").unwrap();
    let group = doc.element_by_id("group").unwrap();
    let host = doc.element_by_id("host").unwrap();
    let made = doc.create_element(svg, None, "g", &[("lang", "EN")]).unwrap();
    let fragment = doc.insert_html(svg, None, "<g lang='EN'><circle r='2'/></g>").unwrap()[0];
    let cloned = doc.insert_clone(svg, None, group).unwrap();
    for n in [svg, group, made, fragment, cloned] {
        assert_eq!(doc.tree().element(n).unwrap().namespace, Namespace::Svg);
    }
    for n in [group, made, fragment, cloned] {
        step(&mut doc, |_| {});
        assert_eq!(doc.current().unwrap().styles.get(n).unwrap().opacity, 1.0);
    }
    step(&mut doc, |d| {
        d.move_node(fragment, host, None).unwrap();
    });
    assert_eq!(doc.tree().element(fragment).unwrap().namespace, Namespace::Svg);
    assert_eq!(doc.current().unwrap().styles.get(fragment).unwrap().opacity, 1.0);
    let html_child = doc.create_element(host, None, "span", &[("lang", "EN")]).unwrap();
    step(&mut doc, |_| {});
    assert_eq!(doc.current().unwrap().styles.get(html_child).unwrap().opacity, 0.25);
    step(&mut doc, |d| {
        d.move_node(html_child, svg, None).unwrap();
    });
    assert_eq!(doc.tree().element(html_child).unwrap().namespace, Namespace::Html);
    assert_eq!(doc.current().unwrap().styles.get(html_child).unwrap().opacity, 0.25);
}
