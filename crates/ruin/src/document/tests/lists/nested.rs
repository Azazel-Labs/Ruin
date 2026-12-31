use super::*;
fn text(d: &Document, n: NodeId) -> String {
    d.tree.descendants(n).filter_map(|n| d.tree.node(n).text()).collect()
}
fn nested(d: &Document, owner: NodeId, which: usize) -> NodeId {
    d.tree.generated(d.tree.generated(owner)[which].unwrap())[2].unwrap()
}
#[test]
fn nested_generated_list_items_number_in_rendered_order() {
    let mut d = Document::from_html("nested.html", include_str!("../data/nested-lists-browser.html"));
    d.add_font(
        "Ahem",
        include_bytes!("../../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default(),
    );
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let list = id(&d, "list");
    let b = id(&d, "b");
    for (owner, which, want, mark) in [
        (list, 0, "before 1", "[1] "),
        (b, 0, "inner 6", "F. "),
        (list, 1, "after 8", "<8> "),
    ] {
        assert_eq!(text(&d, d.tree.generated(owner)[which].unwrap()), want);
        let marker = nested(&d, owner, which);
        assert_eq!(text(&d, marker), mark);
        assert_eq!(d.tree.outside_generated(marker), owner);
    }
    assert_eq!(mark(&d, "a"), "2. ");
    assert_eq!(mark(&d, "b"), "3. ");
    assert_eq!(mark(&d, "c"), "7. ");
}

#[test]
fn nested_markers_survive_live_restyles_and_remove_all_generated_state() {
    let mut d = Document::from_html("nested.html", include_str!("../data/nested-lists-browser.html"));
    let list = id(&d, "list");
    let b = id(&d, "b");
    step(&mut d, |_| {});
    for css in [
        "#list::before{list-style-position:inside}",
        "#list::before::marker{content:'changed '}",
        "#list::before{content:none}",
        "#list::before{display:block}",
        "#list::before{list-style-image:linear-gradient(red,blue)}#list::before::marker{content:normal}",
        "#list{display:none}",
        "",
    ] {
        step(&mut d, |d| d.set_stylesheet("mutation.css", css));
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    }
    let marker = nested(&d, b, 0);
    step(&mut d, |d| {
        d.remove(b).unwrap();
    });
    assert!(d.tree.get(marker).is_none());
    step(&mut d, |d| {
        d.remove(list).unwrap();
    });
    assert!(!d.tree.has_generated());
}

#[test]
fn nested_marker_geometry_matches_chrome_independently_of_counter_values() {
    let mut d = Document::from_html("nested.html", include_str!("../data/nested-lists-browser.html"));
    d.add_font(
        "Ahem",
        include_bytes!("../../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default(),
    );
    step(&mut d, |_| {});
    for row in include_str!("../data/nested-lists-boxes.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        // Chrome exposes the inside marker's glyph bounds; Ruin has one combined inline paragraph.
        if fields[0] == "b:before:marker" {
            continue;
        }
        let mut path = fields[0].split(':');
        let mut node = id(&d, path.next().unwrap());
        let mut marker = false;
        for part in path {
            marker = part == "marker";
            let slot = match part {
                "before" => 0,
                "after" => 1,
                _ => 2,
            };
            node = d.tree.generated(node)[slot].unwrap();
        }
        let layout = &d.current().unwrap().layout;
        let rect = if marker {
            layout.texts.iter().find(|t| t.owner == node).unwrap().rect
        } else {
            layout.box_of(node).unwrap().rect
        };
        let got = [rect.x, rect.y, rect.w, rect.h];
        let want: Vec<f32> = fields[1..].iter().map(|v| v.parse().unwrap()).collect();
        assert!(
            got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 0.1),
            "{}: {got:?} != {want:?}",
            fields[0]
        );
    }
}

#[test]
fn nested_images_load_resize_fall_back_and_hit_the_authored_origin() {
    for pool in [Pool::serial(), Pool::new(crate::jobs::Scoped(4))] {
        let mut d = Document::from_html(
            "nested.html",
            r#"<style>
body{margin:0;padding:60px;font:20px/30px sans-serif}
#item::before,#item::after{display:list-item;content:'Generated';list-style:decimal url(nested.png)}
::marker{content:'Only authored markers '}
</style><body><div id="item">Body</div></body>"#,
        );
        d.set_jobs(pool);
        let owner = id(&d, "item");
        step(&mut d, |_| {});
        assert_eq!(text(&d, nested(&d, owner, 0)), "1. ");
        for (w, h, c) in [(12, 18, 100), (12, 18, 200), (24, 8, 150)] {
            step(&mut d, |d| {
                d.set_image(
                    "nested.png",
                    Arc::new(image::Image::from_rgba8(w, h, [c, 20, 80, 255].repeat((w * h) as usize)).unwrap()),
                )
            });
            for which in [0, 1] {
                let marker = nested(&d, owner, which);
                assert_eq!(text(&d, marker), " ");
                let image = d.tree.node(marker).first_child().unwrap();
                let rect = d.current().unwrap().layout.box_of(image).unwrap().rect;
                assert_eq!((rect.w, rect.h), (w as f32, h as f32));
                assert_eq!(d.hit_test(rect.x + rect.w / 2., rect.y + rect.h / 2.), Some(owner));
            }
        }
        step(&mut d, |d| d.remove_image("nested.png"));
        assert_eq!(text(&d, nested(&d, owner, 0)), "1. ");
        assert_eq!(text(&d, nested(&d, owner, 1)), "2. ");
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    }
}

#[test]
fn nested_markers_share_quote_depth_and_reversed_discovery() {
    let mut d = Document::from_html(
        "nested.html",
        r#"<style>
#list{counter-reset:reversed(list-item);quotes:'[' ']' '{' '}'}
#list::before,#list::after{display:list-item;content:open-quote counter(list-item) close-quote}
#list::before::marker,#list::after::marker{content:open-quote counter(list-item) close-quote}
#row{display:list-item}
</style><section id="list"><div id="row">Row</div></section>"#,
    );
    step(&mut d, |_| {});
    let list = id(&d, "list");
    assert_eq!(text(&d, nested(&d, list, 0)), "[3]");
    assert_eq!(text(&d, d.tree.generated(list)[0].unwrap()), "[3]");
    assert_eq!(mark(&d, "row"), "• ");
    assert_eq!(text(&d, nested(&d, list, 1)), "[1]");
    step(&mut d, |d| {
        d.set_stylesheet(
            "quotes.css",
            "#list::before::marker{content:no-open-quote counter(list-item)}#list::before{contain:style}",
        )
    });
    assert_eq!(text(&d, d.tree.generated(list)[0].unwrap()), "[3]");
    assert_eq!(text(&d, nested(&d, list, 1)), "[1]");
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn nested_marker_animation_targets_and_static_samples_match() {
    use crate::style::selector::PseudoElement;
    for (pseudo, kind) in [
        ("before", PseudoElement::BeforeMarker),
        ("after", PseudoElement::AfterMarker),
    ] {
        let html = format!(
            r#"<style>
body{{margin:0;padding:60px;font-size:20px;line-height:30px}}
#item::{pseudo}{{display:list-item;content:'Generated'}}
#item::{pseudo}::marker{{content:'X ';color:red;animation:mark 2s linear infinite}}
@keyframes mark{{to{{color:blue}}}} #item.gone::{pseudo}{{content:none}}
</style><body><div id="item">Body</div></body>"#
        );
        let mut d = Document::from_html("nested.html", &html);
        d.set_event_log(true);
        let owner = id(&d, "item");
        step(&mut d, |_| {});
        assert_eq!(d.animation_events().len(), 1);
        assert_eq!(
            (d.animation_events()[0].node, d.animation_events()[0].pseudo),
            (owner, kind)
        );
        step(&mut d, |d| d.set_time(1.));
        let frame = d.current().unwrap().clone();
        let pixels = d.render(&frame, 1.).pixels;
        let mut still = Document::from_html("still.html", &html);
        still.set_stylesheet(
            "sample.css",
            &format!("#item::{pseudo}::marker{{animation:none;color:rgb(127.5 0 127.5)}}"),
        );
        let frame = still.frame(viewport());
        assert!(pixels == still.render(&frame, 1.).pixels);
        step(&mut d, |d| {
            d.set_class(owner, "gone", true);
        });
        assert!(d.media.tracks.is_empty());
        assert_eq!(d.animation_events().len(), 1);
        let event = &d.animation_events()[0];
        assert_eq!(
            (event.node, event.pseudo, event.kind),
            (owner, kind, AnimationEventKind::Cancel)
        );
        assert_eq!(event.elapsed, 1.);
    }
}

/// A list directly in another, not in one of its items, takes none of the other's numbers: each counts its own items, as
/// HTML says, however the lists are written, and as items come and go.
#[test]
fn a_list_directly_in_a_list_leaves_the_outer_lists_numbers_alone() {
    let marks = |d: &Document, names: &[&str]| names.iter().map(|n| mark(d, n)).collect::<String>();
    let inner = "<li id=x>x</li><li id=y>y</li><li id=z>z</li>";
    for (open, close, own) in [
        ("<ol>", "</ol>", "1. 2. 3. "),
        ("<ul style='list-style:decimal'>", "</ul>", "1. 2. 3. "),
        ("<ol reversed>", "</ol>", "3. 2. 1. "),
        ("<ol start=7>", "</ol>", "7. 8. 9. "),
        ("<ol><ol><li>w</li></ol>", "</ol>", "1. 2. 3. "),
    ] {
        for (outer, want) in [("<ol>", "1. 2. 3. 4. "), ("<ol reversed>", "4. 3. 2. 1. ")] {
            let html = format!(
                "{outer}<li id=a>One</li><li id=b>Two</li>{open}{inner}{close}<li id=c>Three</li><li id=d>Four</li></ol>"
            );
            let mut d = Document::from_html("nested.html", &html);
            step(&mut d, |_| {});
            assert_eq!(marks(&d, &["a", "b", "c", "d"]), want, "{html}");
            assert_eq!(marks(&d, &["x", "y", "z"]), own, "{html}");
            // `step` compares each with a document opened afresh.
            for gone in ["y", "a", "z"] {
                let n = id(&d, gone);
                step(&mut d, |d| {
                    d.remove(n).unwrap();
                });
            }
            let left = if outer == "<ol>" { "1. 2. 3. " } else { "3. 2. 1. " };
            assert_eq!(marks(&d, &["b", "c", "d"]), left, "{html}");
        }
    }
    // An item's own number, after a list between the items.
    let mut d = Document::from_html(
        "nested.html",
        "<ol><li id=a>One</li><li id=b>Two</li><ul><li>x</li></ul><li id=c value=7>Seven</li><li id=d>Eight</li></ol>",
    );
    step(&mut d, |_| {});
    assert_eq!(marks(&d, &["a", "b", "c", "d"]), "1. 2. 7. 8. ");
}

/// A `<menu>` is an unordered list as `<ul>` is, says HTML: marks, numbers, indents and margins, wherever each is in the
/// other or in an `<ol>`.
#[test]
fn a_menu_is_a_list_as_ul_is() {
    let page = "<LIST><li id='a'>Cut</li><li id='b'>Copy<LIST id='in'><li id='c'>Text</li><li id='d'>Style<ul><li id='e'>One</li></ul>\
                </li></LIST></li></LIST><ol><li id='f'>First<LIST><li id='g'>x</li></LIST></li><li id='h'>Next</li></ol>\
                <LIST id='n' style='list-style:decimal'><li id='i'>1</li><li id='j'>2</li></LIST><p id='p'>After</p>";
    let of = |list: &str| {
        let mut d = Document::from_html("menu.html", &page.replace("LIST", list));
        step(&mut d, |_| {});
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
        d
    };
    let (menu, ul) = (of("menu"), of("ul"));
    for n in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"] {
        assert_eq!(mark(&menu, n), mark(&ul, n), "{n}");
    }
    for n in ["a", "in", "e", "g", "n", "j", "p"] {
        assert_eq!(menu.element_rect(id(&menu, n)), ul.element_rect(id(&ul, n)), "{n}");
    }
    assert_eq!(["a", "c", "e", "j"].map(|n| mark(&menu, n)), ["• ", "◦ ", "▪ ", "2. "]);
}

/// Only the outermost list has margins over and under it, says HTML: one in another, however deep, starts where the item's
/// text ends. A page's own margins win.
#[test]
fn a_list_in_a_list_has_no_margins_of_its_own() {
    let mut d = Document::from_html(
        "margins.html",
        "<style>.page { font-size: 10px; line-height: 20px } .far { margin-block: 5px }</style><div class='page'>\
         <ul id='a'><li>One<ol id='b'><li>Two<menu id='c'><li>Three</li></menu></li></ol></li>\
         <li><dl id='d'><dt>Term</dt><dd>Text<ul id='e' class='far'><li>Four</li></ul></dd></dl></li></ul>\
         <dl id='f'><dt>Five</dt></dl></div>",
    );
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let y = |n: &str| d.element_rect(id(&d, n)).unwrap().y;
    assert_eq!(
        ["a", "b", "c", "d", "e", "f"].map(y),
        [10.0, 30.0, 50.0, 70.0, 115.0, 145.0]
    );
}
