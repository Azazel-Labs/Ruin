//! The rings of the picked element's box: what each kind of box has, and what the panel shows of it.
use crate::document::Viewport;

use super::*;

const PAGE: &str = r#"<html><head><style>
body { margin: 0; font: 16px/20px sans-serif }
#block { width: 200px; margin: 8px auto; padding: 5% 10px 6px; border: 2px solid; border-left-width: 4px }
#bordered { box-sizing: border-box; width: 100px; height: 60px; padding: 10px }
#flex { display: flex; width: 300px }
#item { flex: 1; margin-left: auto; margin-right: 10%; padding: 3px }
#grid { display: grid; grid-template-columns: 100px }
#cell { margin: 4px 5px 6px 7px }
#float { float: right; margin: 1px 2px 3px 4px; width: 20px; height: 20px }
#abs { position: absolute; left: 0; right: 0; width: 100px; margin: 0 auto; height: 10px }
#inline { margin: 9px 5%; padding: 1px 2px 3px 4px; border: 1px solid }
#moved { width: 50px; height: 50px; transform: scale(2) }
#scrolls { width: 100px; height: 50px; overflow-y: scroll; padding: 5px }
table { border-spacing: 0; margin: 11px; padding: 7px; border: 3px solid }
#shared { border-collapse: collapse; padding: 0 }
tr, td { margin: 5px; padding: 6px }
caption { padding: 2px; height: 30px }
</style></head><body>
<div id=block>Text</div><div id=bordered></div>
<div id=flex><div id=item>a</div></div><div id=grid><div id=cell>b</div></div>
<div id=float></div><div id=abs></div>
<div style="width: 200px">Some <b id=inline>bold</b> text</div>
<div id=moved></div><div id=scrolls>c</div>
<table id=table><caption id=caption>Name</caption><tr id=row><td id=data>1</td></tr></table>
<table id=shared><tr><td>1</td></tr></table>
<p id=gone style="display: none">Gone</p><p id=through style="display: contents">Through</p>
<svg width=20 height=20><rect id=shape width=10 height=10 /></svg>
</body></html>"#;

fn page() -> Document {
    let mut page = Document::from_html("app.html", PAGE);
    page.update(Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    });
    page
}

fn sizes(page: &Document, id: &str) -> BoxSizes {
    let node = page.element_by_id(id).unwrap();
    details(page, node).sizes.unwrap_or_else(|| panic!("#{id} has sizes"))
}

const NOT_THERE: [Option<f32>; 4] = [None; 4];

#[test]
fn a_box_has_its_used_sizes() {
    let page = page();
    // 5% of the page's 800, and what's left of it beside the box, halved.
    let b = sizes(&page, "block");
    assert_eq!(b.content, [200.0, 20.0]);
    assert_eq!(b.set, [true, false]);
    assert_eq!(b.padding, [40.0, 10.0, 6.0, 10.0].map(Some));
    assert_eq!(b.border, [2.0, 2.0, 2.0, 4.0].map(Some));
    assert_eq!(b.margin, [8.0, 287.0, 8.0, 287.0].map(Some));
    // The content is inside the padding whatever `width` is of.
    let b = sizes(&page, "bordered");
    assert_eq!((b.content, b.set), ([80.0, 40.0], [true, true]));
    assert_eq!(sizes(&page, "moved").content, [50.0, 50.0], "a transform isn't in it");
}

#[test]
fn margins_are_the_used_ones_in_every_layout() {
    let page = page();
    let margin = |id| sizes(&page, id).margin.map(Option::unwrap);
    assert_eq!(margin("item"), [0.0, 30.0, 0.0, 0.0]);
    assert_eq!(margin("cell"), [4.0, 5.0, 6.0, 7.0]);
    assert_eq!(margin("float"), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(margin("abs"), [0.0, 350.0, 0.0, 350.0]);
}

#[test]
fn an_inline_element_has_no_margin_across_its_line() {
    let page = page();
    let b = sizes(&page, "inline");
    let side = b.margin[1].unwrap();
    assert!((side - 10.0).abs() < 0.1, "5% of the block's 200: {side}");
    assert_eq!((b.margin[0], b.margin[2], b.margin[3]), (None, None, Some(side)));
    assert_eq!(b.padding, [1.0, 2.0, 3.0, 4.0].map(Some));
    assert_eq!(b.border, [Some(1.0); 4]);
    assert_eq!(b.set, [false, false]);
    assert!(b.content[0] > 10.0 && b.content[1] > 10.0, "{:?}", b.content);
}

#[test]
fn a_tables_parts_have_the_edges_css_gives_them() {
    let page = page();
    let table = sizes(&page, "table");
    assert_eq!(table.margin, [Some(11.0); 4]);
    assert_eq!((table.border, table.padding), ([Some(3.0); 4], [Some(7.0); 4]));
    let row = sizes(&page, "row");
    assert_eq!((row.margin, row.border, row.padding), (NOT_THERE, NOT_THERE, NOT_THERE));
    // Its caption isn't inside its border.
    assert_eq!(table.content, row.content);
    let data = sizes(&page, "data");
    assert_eq!((data.margin, data.padding), (NOT_THERE, [Some(6.0); 4]));
    assert_eq!(sizes(&page, "caption").padding, [Some(2.0); 4]);
    assert_eq!(sizes(&page, "shared").padding, NOT_THERE);
}

#[test]
fn what_has_no_box_has_no_sizes() {
    let page = page();
    for id in ["gone", "shape"] {
        let node = page.element_by_id(id).unwrap();
        assert_eq!(details(&page, node).sizes, None, "#{id}");
    }
}

/// The panel with element `id` of the page picked.
fn picked(page: &Document, id: &str) -> Document {
    let mut panel = Document::from_html(
        "reflector.html",
        "<body style='margin:0'><div id=panel style='height:100vh'></div></body>",
    );
    let root = panel.element_by_id("panel").unwrap();
    let mut r = Reflector::mount(&mut panel, root).unwrap();
    r.select(page.element_by_id(id));
    r.inspect(page);
    r.update(&mut panel);
    panel.update(Viewport {
        width: 380.0,
        height: 900.0,
        auto_height: false,
    });
    panel
}

/// The words the rings show, from the outside in and from the top.
fn words(panel: &Document) -> String {
    let tree = panel.tree();
    let rings = tree
        .descendants(tree.root())
        .find(|&n| panel.selector(n).starts_with("div.rf-rings"))
        .unwrap();
    tree.descendants(rings)
        .filter(|&n| tree.element(n).is_none() && panel.around(tree.node(n).parent().unwrap()).is_some())
        .filter_map(|n| tree.get(n)?.text())
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_panel_shows_a_ring_for_each_edge_there_is() {
    let page = page();
    assert_eq!(
        words(&picked(&page, "block")),
        "margin 8 287 border 2 4 padding 40 10 200 \u{d7} 20 10 6 2 2 287 8"
    );
    assert_eq!(words(&picked(&page, "gone")), "");
    let row = words(&picked(&page, "row"));
    assert!(
        row.contains('\u{d7}') && !row.contains("margin") && !row.contains("padding"),
        "{row}"
    );
    let inline = words(&picked(&page, "inline"));
    assert!(inline.starts_with("margin \u{2013} 10"), "{inline}");
}

#[test]
fn the_style_leaves_out_what_the_rings_say() {
    let page = page();
    let names = |id: &str| -> Vec<String> {
        let d = details(&page, page.element_by_id(id).unwrap());
        rings::style_rows(&d).into_iter().map(|r| r.name).collect()
    };
    let has = |id: &str, name: &str| names(id).iter().any(|n| n == name);
    // `auto` and a percentage are why it's that wide.
    assert!(has("block", "margin") && has("block", "padding") && !has("block", "border-width"));
    assert!(!has("cell", "margin"));
    // What does nothing is still said.
    assert!(has("row", "margin") && has("row", "padding"));
    assert!(has("gone", "margin"));
}
