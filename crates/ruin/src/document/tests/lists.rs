use super::*;
fn id(d: &Document, n: &str) -> NodeId {
    d.element_by_id(n).unwrap()
}
fn mark(d: &Document, n: &str) -> String {
    d.tree().generated(id(d, n))[2]
        .map(|m| {
            d.tree()
                .descendants(m)
                .filter_map(|n| d.tree().get(n)?.text())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn outside_markers_hit_their_item_and_respect_ancestor_clips() {
    let mut d = Document::from_html(
        "lists.html",
        r#"<style>
body{margin:0;padding:40px}ol{margin:0;padding:0}li{font-size:20px;line-height:30px}
.clip{overflow:hidden}.ignore{pointer-events:none}.hidden{visibility:hidden}
</style><ol id="list"><li id="item">Row</li></ol>"#,
    );
    let list = id(&d, "list");
    let item = id(&d, "item");
    step(&mut d, |_| {});
    let marker = d.tree().generated(item)[2].unwrap();
    let rect = d
        .current()
        .unwrap()
        .layout
        .texts
        .iter()
        .find(|t| t.owner == marker)
        .unwrap()
        .rect;
    let point = (rect.x + rect.w * 0.25, rect.y + rect.h * 0.5);
    assert_eq!(d.hit_test(point.0, point.1), Some(item));
    for class in ["clip", "ignore", "hidden"] {
        step(&mut d, |d| {
            d.set_attr(list, "class", Some(class));
        });
        assert_ne!(d.hit_test(point.0, point.1), Some(item), "{class}");
    }
    step(&mut d, |d| {
        d.set_attr(list, "class", None);
        d.set_translate(item, Some((30.0, 15.0)));
    });
    assert_eq!(d.hit_test(point.0 + 30.0, point.1 + 15.0), Some(item));
    assert_ne!(d.hit_test(point.0, point.1), Some(item));
}
#[test]
fn native_lists_number_nested_reversed_and_attribute_values() {
    let mut d = Document::from_html(
        "lists.html",
        r#"<style>body{margin:0} li{font-size:16px}</style>
 <ol start="4"><li id="a">Four<ol type="A"><li id="b">A</li><li value="8" id="c">H</li></ol></li><li id="d">Five</li></ol>
 <ol reversed><li id="e">Three</li><li id="f">Two</li><li id="g">One</li></ol>
 <ol reversed start="10"><li id="h">Ten</li><li value="3" id="i">Three</li><li id="j">Two</li></ol>
 <ul><li id="k">Bullet</li><li id="l" style="list-style-type:'X '">Custom</li></ul>"#,
    );
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    for (n, want) in [
        ("a", "4. "),
        ("b", "A. "),
        ("c", "H. "),
        ("d", "5. "),
        ("e", "3. "),
        ("f", "2. "),
        ("g", "1. "),
        ("h", "10. "),
        ("i", "3. "),
        ("j", "2. "),
        ("k", "• "),
        ("l", "X "),
    ] {
        assert_eq!(mark(&d, n), want, "{n}");
    }
}
#[test]
fn native_list_mutations_match_fresh_layouts() {
    let mut d = Document::from_html(
        "lists.html",
        r#"<style>li{line-height:24px}li::marker{color:red}#custom::marker{content:'(' counter(list-item) ') '}</style><ol id="list"><li id="a">First</li><li id="custom">Second</li><li id="last">Third</li></ol>"#,
    );
    step(&mut d, |_| {});
    let list = id(&d, "list");
    let a = id(&d, "a");
    let last = id(&d, "last");
    let custom = id(&d, "custom");
    for n in 0..12 {
        eprintln!("list mutation {n}");
        step(&mut d, |d| match n {
            0 => {
                d.set_attr(list, "start", Some("8"));
            }
            1 => {
                d.set_attr(list, "reversed", Some(""));
            }
            2 => {
                d.set_attr(list, "start", None);
            }
            3 => {
                d.set_attr(a, "value", Some("19"));
            }
            4 => {
                d.set_attr(a, "style", Some("list-style-position:inside"));
            }
            5 => {
                d.set_attr(a, "style", Some("list-style-position:outside"));
            }
            6 => {
                d.set_attr(a, "style", Some("display:none"));
            }
            7 => {
                d.set_attr(a, "style", None);
            }
            8 => {
                d.set_text(
                    custom,
                    "An item with several words that changes its line count when the document becomes narrow.",
                );
            }
            9 => {
                d.set_attr(list, "style", Some("width:110px"));
            }
            10 => {
                d.remove(last).unwrap();
            }
            _ => {
                d.insert_html(list, Some(a), "<li>Inserted</li>").unwrap();
            }
        });
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}
#[test]
fn list_item_counter_is_independent_of_marker_visibility_and_explicit_other_counters() {
    let mut d = Document::from_html(
        "lists.html",
        r#"<style>
 main{counter-reset:list-item 10}.item{display:list-item;list-style-type:decimal}
 #a{counter-increment:none;list-style-type:none}#b{counter-increment:other 8}#c{counter-increment:list-item 0}
 #d::marker{content:none}#e::before{content:counter(list-item)}
 </style><main><div class="item" id="a">A</div><div class="item" id="b">B</div><div class="item" id="c">C</div><div class="item" id="d">D</div><div class="item" id="e">E</div></main>"#,
    );
    step(&mut d, |_| {});
    assert_eq!(mark(&d, "a"), "");
    assert_eq!(mark(&d, "b"), "12. ");
    assert_eq!(mark(&d, "c"), "12. ");
    assert_eq!(mark(&d, "d"), "");
    assert_eq!(mark(&d, "e"), "14. ");
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn lists_match_chrome_box_geometry_and_generated_markers() {
    let mut d = Document::from_html("lists.html", include_str!("data/lists-browser.html"));
    assert!(d.add_font(
        "Ahem",
        include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default()
    ));
    step(&mut d, |_| {});
    for row in include_str!("data/lists-browser.tsv").lines() {
        let (key, want) = row.split_once('\t').unwrap();
        let name = key.split_once(':').unwrap().0;
        assert_eq!(mark(&d, name), want, "{name}");
    }
    let mut failures = Vec::new();
    for row in include_str!("data/lists-browser-boxes.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let name = fields[0];
        let expected: Vec<f32> = fields[1..].iter().map(|s| s.parse().unwrap()).collect();
        let rect = d.current().unwrap().layout.box_of(id(&d, name)).unwrap().rect;
        let got = [rect.x, rect.y, rect.w, rect.h];
        if got.iter().zip(&expected).any(|(a, b)| (a - b).abs() > 0.1) {
            failures.push(format!("{name}: {got:?} != {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn outside_marker_geometry_keeps_suffix_spaces_and_stays_outside_padding() {
    let mut d = Document::from_html("lists.html", include_str!("data/lists-browser.html"));
    assert!(d.add_font(
        "Ahem",
        include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default()
    ));
    step(&mut d, |_| {});
    for row in include_str!("data/lists-browser-markers.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let name = fields[0];
        let expected: Vec<f32> = fields[1..].iter().map(|s| s.parse().unwrap()).collect();
        let owner = id(&d, name);
        let marker = d.tree().generated(owner)[2].unwrap();
        let layout = &d.current().unwrap().layout;
        let rect = layout
            .texts
            .iter()
            .find(|t| t.owner == marker)
            .unwrap_or_else(|| {
                panic!(
                    "{name} marker {marker:?}: {:?}",
                    layout
                        .texts
                        .iter()
                        .map(|t| (t.owner, t.content.text.as_str()))
                        .collect::<Vec<_>>()
                )
            })
            .rect;
        let got = [rect.x, rect.y, rect.w, rect.h];
        let want = [expected[0], expected[1], expected[2], expected[3]];
        assert!(
            got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.1),
            "{name}: {got:?} != {want:?}"
        );
    }
}

#[test]
fn a_bullet_isnt_spaced_out_as_its_items_text_is() {
    let width = |css: &str| {
        let html = format!("<style>li {{ {css} }}</style><ul><li id=a>one two</li></ul>");
        let mut d = Document::from_html("bullet.html", &html);
        step(&mut d, |_| {});
        let marker = d.tree().generated(id(&d, "a"))[2].unwrap();
        let texts = &d.current().unwrap().layout.texts;
        texts.iter().find(|t| t.owner == marker).unwrap().rect.w
    };
    let bullet = width("");
    assert_eq!(width("letter-spacing: 20px; word-spacing: 30px"), bullet);
    assert_eq!(
        width("letter-spacing: 20px; list-style-type: square"),
        width("list-style-type: square")
    );
    // A number is text.
    let number = width("list-style-type: decimal");
    assert!(width("letter-spacing: 20px; list-style-type: decimal") > number + 20.0);
}

#[test]
fn empty_list_items_keep_their_strut_when_viewport_lengths_resize() {
    let mut d = Document::from_html(
        "lists.html",
        r#"<style>
body{margin:0}li{font-size:20px;line-height:30px;width:50vw;padding-left:2vw}
</style><ol><li id="empty"></li><li>Next</li></ol>"#,
    );
    for width in [300.0, 600.0, 250.0, 900.0] {
        let v = Viewport { width, ..viewport() };
        d.update(v);
        let frame = d.current().unwrap();
        assert!((frame.layout.box_of(id(&d, "empty")).unwrap().rect.h - 30.0).abs() < 0.01);
        let live = frame.display_list.clone();
        assert_eq!(live, d.frame(v).display_list);
    }
}

#[test]
fn list_markers_and_mixed_sizes_match_serial_and_worker_frames() {
    let html = format!(
        r#"<style>
ol{{font-size:20px;line-height:30px}}li::marker{{font-size:30px}}
.inside li{{list-style-position:inside}}.short li{{line-height:10px}}
</style><ol id="list">{}</ol>"#,
        "<li>Row <small>small</small></li>".repeat(800)
    );
    let mut serial = Document::from_html("lists.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("lists.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for (class, start, reversed) in [
        ("", "1", false),
        ("inside", "90", false),
        ("inside short", "70", true),
        ("", "2", true),
    ] {
        for d in [&mut serial, &mut workers] {
            let list = id(d, "list");
            step(d, |d| {
                d.set_attr(list, "class", Some(class));
                d.set_attr(list, "start", Some(start));
                d.set_attr(list, "reversed", reversed.then_some(""));
            });
            assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
        }
        assert_eq!(
            serial.current().unwrap().display_list,
            workers.current().unwrap().display_list
        );
    }
}

#[test]
fn image_marker_resources_and_shorthand_mutations_match_fresh_frames() {
    for pool in [Pool::serial(), Pool::new(crate::jobs::Scoped(4))] {
        let mut d = Document::from_html(
            "markers.html",
            r#"<style>
body{margin:0;padding:40px;font:20px/30px sans-serif}ol{margin:0;padding:0}
li{list-style:decimal url(marker.png)}.inside{list-style-position:inside}
.gradient{list-style-image:linear-gradient(red,blue)}.none{list-style:none}
#override::marker{content:'Explicit '}
</style><body><ol><li id="a">A<span> inline</span></li><li id="b"><div>Block</div></li>
<li id="empty"></li><li id="override">Custom content</li><li id="no-type" style="list-style-type:none">No fallback</li></ol></body>"#,
        );
        d.set_jobs(pool);
        let a = id(&d, "a");
        let image =
            |w, h, c| Arc::new(image::Image::from_rgba8(w, h, [c, 20, 80, 255].repeat((w * h) as usize)).unwrap());
        step(&mut d, |_| {});
        assert_eq!(mark(&d, "a"), "1. ");
        assert!(d.tree.generated(id(&d, "no-type"))[2].is_none());
        for (w, h, c) in [(12, 18, 100), (12, 18, 200), (24, 8, 150)] {
            assert_ne!(
                step(&mut d, |d| d.set_image("marker.png", image(w, h, c))),
                Damage::None
            );
            assert_eq!(mark(&d, "a"), " ");
            assert_eq!(mark(&d, "override"), "Explicit ");
            let marker = d.tree.generated(a)[2].unwrap();
            let child = d.tree.node(marker).first_child().unwrap();
            let rect = d.current().unwrap().layout.box_of(child).unwrap().rect;
            assert_eq!((rect.w, rect.h), (w as f32, h as f32));
            assert_eq!(d.hit_test(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0), Some(a));
        }
        for class in ["inside", "gradient", "none", "", "inside"] {
            step(&mut d, |d| {
                d.set_attr(a, "class", Some(class));
            });
        }
        step(&mut d, |d| d.remove_image("marker.png"));
        assert_eq!(mark(&d, "a"), "1. ");
        assert!(d.tree.generated(id(&d, "no-type"))[2].is_none());
        step(&mut d, |d| {
            d.set_attr(a, "style", Some("list-style:inside linear-gradient(red, blue)"));
        });
        let marker = d.tree.generated(a)[2].unwrap();
        let child = d.tree.node(marker).first_child().unwrap();
        let rect = d.current().unwrap().layout.box_of(child).unwrap().rect;
        assert_eq!((rect.w, rect.h), (20.0, 20.0));
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    }
}

#[test]
fn image_markers_follow_draft_sizing_and_record_browser_differences() {
    let mut d = Document::from_html("images.html", include_str!("data/list-images-browser.html"));
    d.add_font(
        "Ahem",
        include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default(),
    );
    for (src, w, h) in [("marker.png", 12, 18), ("tall.png", 10, 48)] {
        d.set_image(
            src,
            Arc::new(image::Image::from_rgba8(w, h, [220, 20, 30, 255].repeat((w * h) as usize)).unwrap()),
        );
    }
    step(&mut d, |_| {});
    let frame = d.current().unwrap();
    for row in include_str!("data/list-images-boxes.tsv")
        .lines()
        .take_while(|r| !r.starts_with("tall\t"))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let want: Vec<f32> = fields[1..].iter().map(|v| v.parse().unwrap()).collect();
        let rect = frame.layout.box_of(id(&d, fields[0])).unwrap().rect;
        assert_eq!([rect.x, rect.y, rect.w, rect.h], want.as_slice(), "{}", fields[0]);
    }
    for (name, x, y, w, h) in [
        ("normal", 18., 3., 12., 18.),
        ("empty", 18., 33., 12., 18.),
        ("block", 18., 63., 12., 18.),
        ("inside", 50., 93., 12., 18.),
        ("gradient", 10., 151., 20., 20.),
        ("rtl", 290., 183., 12., 18.),
        ("tall", 20., 183., 10., 48.),
    ] {
        let marker = d.tree.generated(id(&d, name))[2].unwrap();
        let image = d.tree.node(marker).first_child().unwrap();
        let rect = frame.layout.box_of(image).unwrap().rect;
        assert!(
            [rect.x, rect.y, rect.w, rect.h]
                .iter()
                .zip([x, y, w, h])
                .all(|(a, b)| (a - b).abs() < 0.01),
            "{name}: {rect:?}"
        );
    }
    assert_eq!(frame.layout.box_of(id(&d, "tall")).unwrap().rect.h, 30.0);
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn marker_gradient_lengths_compute_before_inheritance_and_resize_with_viewport() {
    use crate::style::values::{BgImage, Length};
    let mut d = Document::from_html(
        "images.html",
        r#"<style>
ol{font-size:20px;list-style-image:linear-gradient(currentColor 1em, blue 10vw)}
li{font-size:40px}li::marker{font-size:30px;color:red}
</style><body><ol><li id="a">A</li></ol></body>"#,
    );
    for width in [300., 600., 200.] {
        let vp = Viewport { width, ..viewport() };
        d.update(vp);
        let frame = d.current().unwrap();
        let marker = d.tree.generated(id(&d, "a"))[2].unwrap();
        let image = d.tree.node(marker).first_child().unwrap();
        assert_eq!(frame.layout.box_of(image).unwrap().rect.w, 30.);
        let style = frame.styles.get(image).unwrap();
        let BgImage::Gradient(g) = &style.background_image.as_ref().unwrap()[0] else {
            panic!("gradient")
        };
        assert_eq!(g.stops[0].position, Some(Length::Px(20.)));
        assert_eq!(g.stops[1].position, Some(Length::Px(width / 10.)));
        let live = frame.display_list.clone();
        assert_eq!(live, d.frame(vp).display_list);
    }
}

#[test]
fn marker_image_loading_uses_sheet_and_inline_urls_once_per_source() {
    let mut d = Document::from_html(
        "images.html",
        r#"<style>
li{list-style:decimal url(marker.png#xywh=0,0,2,2)}
</style><body><ol><li style="list-style-image:url(marker.png)">A</li>
<li style="list-style-image:url(other.png)">B</li></ol></body>"#,
    );
    let mut requested = Vec::new();
    d.load_images_with(|src| {
        requested.push(src.to_string());
        Err("missing fixture".into())
    });
    assert_eq!(requested, ["marker.png", "other.png"]);
}

mod animation;

mod nested;
