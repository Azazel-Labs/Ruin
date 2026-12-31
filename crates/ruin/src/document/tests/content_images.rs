//! Images in `content`: among the text of a generated box, and in the place of an element or a generated box.

use super::*;

const PAGE: &str = r#"<style>
    body { margin: 0; font: 20px/30px sans-serif }
    #list::before { content: "a" url(red.png) "b" url(red.png) }
    #list.gradient::before { content: "a" linear-gradient(red, blue) }
    #list.text::before { content: "ab" }
    #alone::before { content: url(red.png) }
    #alone.sized::before { width: 40px; opacity: 0.5 }
    #alone.block::before { display: block; width: 50%; height: 9px }
    #whole.shown { content: url(red.png) }
    #whole.shown::after { content: "no" }
    #whole.wide { width: 60px }
    #whole.gradient { content: linear-gradient(red, blue); height: 20px }
    #img.shown { content: url(red.png) }
    #marker { margin-left: 40px }
    #marker::marker { content: url(red.png) }
</style><body>
    <p id="list">text</p><p id="alone">text</p><div id="whole"><b id="inner">text</b></div>
    <p><img id="img" src="blue.png" width="50"></p><li id="marker">item</li>
</body>"#;

fn picture(w: u32, h: u32, color: [u8; 4]) -> Arc<image::Image> {
    Arc::new(image::Image::from_rgba8(w, h, color.repeat((w * h) as usize)).unwrap())
}

fn page() -> Document {
    let mut doc = Document::from_html("content.html", PAGE);
    doc.set_image("red.png", picture(12, 18, [255, 0, 0, 255]));
    doc.set_image("blue.png", picture(10, 10, [0, 0, 255, 255]));
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).expect("an element of that id")
}

/// The size `node` is laid out at.
fn size(doc: &Document, node: NodeId) -> (f32, f32) {
    let r = doc.current().unwrap().layout.box_of(node).expect("a box").rect;
    (r.w, r.h)
}

fn before(doc: &Document, of: &str) -> NodeId {
    doc.tree().generated(id(doc, of))[0].expect("a ::before")
}

/// What generated box `node` holds: its texts, and the size of its images.
fn held(doc: &Document, node: NodeId) -> Vec<Result<String, (f32, f32)>> {
    (doc.tree().children(node))
        .map(|n| match &doc.tree().node(n).kind {
            NodeKind::Text(t) => Ok(t.to_string()),
            _ => Err(size(doc, n)),
        })
        .collect()
}

/// How many images the live frame draws.
fn images(doc: &Document) -> usize {
    let cmds = &doc.current().unwrap().display_list.cmds;
    cmds.iter().filter(|c| matches!(c, Cmd::Image { .. })).count()
}

#[test]
fn images_among_text_sit_on_its_line() {
    let mut doc = page();
    let red = Err((12.0, 18.0));
    let (a, b) = (Ok("a".to_string()), Ok("b".to_string()));
    let list = id(&doc, "list");
    assert_eq!(
        held(&doc, before(&doc, "list")),
        [a.clone(), red.clone(), b.clone(), red.clone()]
    );
    // Each as a fresh frame has it: other parts, a gradient of no size of its own, and none.
    for class in ["gradient", "text", "", "text gradient", ""] {
        step(&mut doc, |d| _ = d.set_attr(list, "class", Some(class)));
    }
    step(&mut doc, |d| _ = d.set_class(list, "gradient", true));
    assert_eq!(held(&doc, before(&doc, "list")), [a.clone(), Err((300.0, 150.0))]);
    step(&mut doc, |d| _ = d.set_class(list, "gradient", false));

    // An image that's gone leaves no room, and one that comes back is where it was.
    let whole = size(&doc, id(&doc, "alone"));
    step(&mut doc, |d| d.remove_image("red.png"));
    assert_eq!(held(&doc, before(&doc, "list")), [Ok("ab".to_string())]);
    step(&mut doc, |d| {
        _ = d.set_image("red.png", picture(12, 18, [255, 0, 0, 255]))
    });
    assert_eq!(
        held(&doc, before(&doc, "list")),
        [a.clone(), red.clone(), b.clone(), red]
    );
    assert_eq!(size(&doc, id(&doc, "alone")), whole);
    // Another takes its place in the same box.
    let first = doc.tree().children(before(&doc, "list")).nth(1).unwrap();
    step(&mut doc, |d| _ = d.set_image("red.png", picture(30, 6, [9, 9, 9, 255])));
    assert_eq!(size(&doc, first), (30.0, 6.0));
}

#[test]
fn an_image_alone_is_what_a_generated_box_is() {
    let mut doc = page();
    let alone = id(&doc, "alone");
    let node = before(&doc, "alone");
    assert_eq!((held(&doc, node), size(&doc, node)), (vec![], (12.0, 18.0)));
    // It's sized as an `img` is: its height follows its width.
    step(&mut doc, |d| _ = d.set_class(alone, "sized", true));
    assert_eq!(size(&doc, node), (40.0, 60.0));
    step(&mut doc, |d| _ = d.set_attr(alone, "class", Some("block")));
    assert_eq!(size(&doc, node), (viewport().width / 2.0, 9.0));
    step(&mut doc, |d| _ = d.set_attr(alone, "class", Some("")));
    step(&mut doc, |d| {
        _ = d.set_image("red.png", picture(24, 10, [255, 0, 0, 255]))
    });
    assert_eq!(size(&doc, node), (24.0, 10.0));
    // It's nothing until its file is there.
    step(&mut doc, |d| d.remove_image("red.png"));
    assert_eq!(size(&doc, node), (0.0, 0.0));
}

#[test]
fn an_image_takes_the_place_of_what_an_element_holds() {
    let mut doc = page();
    let (whole, inner) = (id(&doc, "whole"), id(&doc, "inner"));
    let drawn = images(&doc);
    let was = size(&doc, whole);
    step(&mut doc, |d| _ = d.set_class(whole, "shown", true));
    assert_eq!(size(&doc, whole), (12.0, 18.0));
    assert_eq!(images(&doc), drawn + 1);
    let text = |doc: &Document| {
        let layout = &doc.current().unwrap().layout;
        layout.texts.iter().any(|t| t.owner == whole)
    };
    assert!(!text(&doc), "its text isn't laid out");
    assert_eq!(doc.tree().generated(whole)[1], None, "nor has it an ::after");
    // What's in it may change all the same.
    step(&mut doc, |d| _ = d.set_text(inner, "other"));
    step(&mut doc, |d| _ = d.set_class(whole, "wide", true));
    assert_eq!(size(&doc, whole), (60.0, 90.0));
    step(&mut doc, |d| _ = d.set_class(whole, "gradient", true));
    assert_eq!(size(&doc, whole), (60.0, 20.0));
    step(&mut doc, |d| _ = d.set_class(whole, "wide", false));
    assert_eq!(
        size(&doc, whole),
        (300.0, 20.0),
        "no width of its own, nor a shape to keep"
    );
    step(&mut doc, |d| _ = d.set_attr(whole, "class", Some("")));
    assert_eq!(size(&doc, whole), was);
    assert!(text(&doc));
}

#[test]
fn an_img_shows_its_own_image_again() {
    let mut doc = page();
    let img = id(&doc, "img");
    assert_eq!(size(&doc, img), (50.0, 50.0));
    step(&mut doc, |d| _ = d.set_class(img, "shown", true));
    assert_eq!(size(&doc, img), (50.0, 75.0), "its width attribute still counts");
    // Its own may change meanwhile.
    step(&mut doc, |d| {
        _ = d.set_image("blue.png", picture(20, 10, [0, 0, 255, 255]))
    });
    assert_eq!(size(&doc, img), (50.0, 75.0));
    step(&mut doc, |d| _ = d.set_class(img, "shown", false));
    assert_eq!(size(&doc, img), (50.0, 25.0));
}

#[test]
fn a_marker_holds_its_image() {
    let doc = page();
    let marker = doc.tree().generated(id(&doc, "marker"))[2].unwrap();
    assert_eq!(held(&doc, marker), [Err((12.0, 18.0))]);
}

/// The one file is asked for once, wherever a page names it, and a screen's own of a set.
#[test]
fn files_in_content_are_loaded() {
    let html = r#"<style>
        p::before { content: "x" url(a.png) / "alt" }
        div { content: image-set("b.png" 1x, "c.png" 2x) }
    </style><p style="content: url(a.png)">A</p><div>B</div>"#;
    let mut doc = Document::from_html("content.html", html);
    let mut asked = Vec::new();
    doc.load_images_with(|src| {
        asked.push(src.to_string());
        Err("none here".into())
    });
    assert_eq!(asked, ["a.png", "b.png", "c.png"]);
}

#[test]
fn a_reader_says_the_text_given_for_the_image() {
    let html = r#"<style>
        #logo { content: url(a.png) / "Acme " attr(data-of) }
        #h { content: url(a.png) / "Heading" }
        #bare { content: url(a.png) }
    </style><div id=logo data-of=Games>x</div><h1 id=h>old</h1><h2 id=bare>Kept</h2>"#;
    let mut doc = Document::from_html("content.html", html);
    doc.update(viewport());
    let tree = doc.access_tree(User::FIRST);
    let of = |name: &str| {
        let n = tree.get(id(&doc, name)).unwrap();
        (n.role, n.name.clone())
    };
    use crate::document::access::Role;
    assert_eq!(of("logo"), (Role::Image, "Acme Games".into()));
    assert_eq!(of("h"), (Role::Heading, "Heading".into()));
    assert_eq!(of("bare"), (Role::Heading, "Kept".into()));
}

/// What isn't an image, or has one after the `/`, is an error as before.
#[test]
fn what_content_does_not_take_is_an_error() {
    for bad in ["url()", "\"a\" / url(a.png)", "url(a.png) none", "url(a.png), \"a\""] {
        let doc = Document::from_html("c.html", &format!("<style>p {{ content: {bad} }}</style><p>x</p>"));
        assert!(!doc.diagnostics().is_empty(), "{bad}");
    }
}

/// The guide's checkbox with a picture for its mark.
#[test]
fn a_checkbox_has_a_picture_for_its_mark() {
    let html = r#"<style>::checkmark { content: url(red.png); width: 12px; height: 12px; margin: 0; border: none; transform: none }</style>
        <body><input id="box" type="checkbox"></body>"#;
    let mut doc = Document::from_html("mark.html", html);
    doc.set_image("red.png", picture(24, 24, [255, 0, 0, 255]));
    step(&mut doc, |_| {});
    assert_eq!(images(&doc), 0);
    let checkbox = id(&doc, "box");
    step(&mut doc, |d| _ = d.set_checked(checkbox, true));
    assert_eq!(images(&doc), 1);
    let mark = doc.tree().node(checkbox).first_child().unwrap();
    assert_eq!(size(&doc, mark), (12.0, 12.0));
    assert!(doc.mark_lints(viewport()).is_empty(), "the mark can be seen");
}

/// With an image in the root element's place there's no `body` to give the page its background or its direction.
#[test]
fn an_image_in_the_place_of_the_page() {
    let html = r#"<html id="root"><head><style>
        #root.shown { content: url(red.png) }
        body { margin: 0; background: #0000ff; direction: rtl }
    </style></head><body><p>text</p></body></html>"#;
    let mut doc = Document::from_html("root.html", html);
    doc.set_image("red.png", picture(24, 24, [255, 0, 0, 255]));
    step(&mut doc, |_| {});
    let root = id(&doc, "root");
    let clear = |doc: &Document| doc.current().unwrap().display_list.canvas;
    let blue = clear(&doc);
    assert_eq!(images(&doc), 0);
    step(&mut doc, |d| _ = d.set_class(root, "shown", true));
    assert_eq!((images(&doc), size(&doc, root)), (1, (24.0, 24.0)));
    assert_ne!(clear(&doc), blue);
    assert_eq!(doc.current().unwrap().layout.box_of(root).unwrap().rect.x, 0.0);
    step(&mut doc, |d| _ = d.set_class(root, "shown", false));
    assert_eq!((images(&doc), clear(&doc)), (0, blue));
}
