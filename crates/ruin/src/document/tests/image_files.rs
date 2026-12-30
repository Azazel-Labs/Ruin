//! The image files a page names through custom properties and functions, which it asks for as it does the others.

use super::*;

fn wanted(html: &str) -> Vec<String> {
    let doc = Document::from_html("p.html", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.wanted_images()
}

#[test]
fn a_custom_property_names_images() {
    for (css, expected) in [
        ("#a { --x: url(a.png); background-image: var(--x) }", &["a.png"][..]),
        (
            ":root { --x: url('a.png') } #a { background: red var(--x) no-repeat }",
            &["a.png"],
        ),
        // Through others, and either way round for good.
        (
            ":root { --x: var(--y); --y: url(a.png), var(--x) } #a { background: var(--x) }",
            &["a.png"],
        ),
        // Each value one may have.
        (
            ":root { --x: url(a.png) } .dark { --x: url(b.png) } #a { list-style: var(--x) }",
            &["a.png", "b.png"],
        ),
        // Icons as masks, and `content`.
        (
            ":root { --x: url(a.svg) } #a { mask: var(--x) center / 8px no-repeat }",
            &["a.svg"],
        ),
        (
            ":root { --x: url(a.svg), url(#m) } #a { mask-image: var(--x) }",
            &["a.svg"],
        ),
        (":root { --x: url(a.png) } #a::before { content: var(--x) }", &["a.png"]),
        ("#a { background: var(--none, url(a.png#xywh=0,0,8,8)) }", &["a.png"]),
        ("#a { background: url(a.png), var(--none, none) }", &["a.png"]),
        (
            ":root { --x: url(a.png) } #a { border-image: var(--x) 4 } #b { shape-outside: var(--x, none) }",
            &["a.png"],
        ),
        (
            "@keyframes k { to { background-image: var(--x) } } #a { --x: url(a.png); animation: k 1s }",
            &["a.png"],
        ),
        (
            "@property --x { syntax: '*'; inherits: true; initial-value: url(a.png) } #a { background: var(--x) }",
            &["a.png"],
        ),
        (
            "@function --pic(--which: url(a.png)) { result: var(--which) } #a { background: --pic() }",
            &["a.png"],
        ),
        // Of an `image-set()`'s, only those Ruin reads.
        (
            ":root { --x: image-set('a.png' 1x, 'b.heic' 2x type('image/heic')) } #a { background: var(--x) }",
            &["a.png"],
        ),
        (
            ":root { --x: 'a.png' } #a { background: image-set(var(--x) 1x type('image/png'), 'b.png' 2x) }",
            &["a.png", "b.png"],
        ),
        // Nothing shows it.
        (
            ":root { --x: url(a.png); --y: 'b.png' } #a { width: var(--x, 4px) }",
            &[],
        ),
        (
            ":root { --x: url(a.png); --y: 'b.png' } #a { background: var(--y, red) }",
            &[],
        ),
    ] {
        let doc = Document::from_html("p.html", &format!("<style>{css}</style><div id=a></div>"));
        assert_eq!(doc.wanted_images(), expected, "{css}");
    }
}

#[test]
fn a_style_attribute_names_images_through_them() {
    assert_eq!(
        wanted(
            "<style>.card { background-image: var(--art) }</style><div class='card' style='--art: url(a.png)'></div>"
        ),
        ["a.png"]
    );
    assert_eq!(
        wanted("<style>:root { --art: url(a.png) }</style><div style='background: var(--art)'></div>"),
        ["a.png"]
    );
    assert_eq!(
        wanted("<div style='--art: url(a.png)'><p style='background: var(--art)'></p></div>"),
        ["a.png"]
    );
    assert!(wanted("<div style='--w: 4px'><p style='width: var(--w)'></p></div>").is_empty());
}

/// The address asked for is the one it's drawn by, wherever the property is set.
#[test]
fn what_is_asked_for_is_what_is_drawn() {
    let html = "<link rel=stylesheet href=theme/colors.css><link rel=stylesheet href=ui/page.css><div id=a></div>";
    let mut doc = Document::from_html("p.html", html);
    doc.load_stylesheet("theme/colors.css", ":root { --art: url(a.png) }");
    doc.load_stylesheet(
        "ui/page.css",
        "body { margin: 0 } #a { width: 8px; height: 8px; background: var(--art) }",
    );
    assert_eq!(doc.wanted_images(), ["ui/a.png"]);
    let red = image::Image::from_rgba8(8, 8, [255, 0, 0, 255].repeat(64)).unwrap();
    doc.set_image("ui/a.png", Arc::new(red));
    assert!(doc.wanted_images().is_empty());
    let view = Viewport {
        width: 8.0,
        height: 8.0,
        auto_height: false,
    };
    doc.update(view);
    let frame = doc.current().unwrap().clone();
    assert_eq!(doc.render(&frame, 1.0).pixels[..4], [255, 0, 0, 255]);
    assert_eq!(frame.display_list, doc.frame(view).display_list);
}

/// An icon that a `<i>`'s style names, as a mask that a class makes of it.
#[test]
fn a_mask_named_through_one_is_drawn() {
    let html =
        "<style>body { margin: 0 } i { --i: url(icon.png); display: block; width: 8px; height: 8px; background: red }
        .a { mask: var(--i) }</style><i class=a></i>";
    let mut doc = Document::from_html("p.html", html);
    assert_eq!(doc.wanted_images(), ["icon.png"]);
    let half = [[0, 0, 0, 255].repeat(4), vec![0; 16]].concat();
    doc.set_image(
        "icon.png",
        Arc::new(image::Image::from_rgba8(8, 8, half.repeat(8)).unwrap()),
    );
    let view = Viewport {
        width: 8.0,
        height: 8.0,
        auto_height: false,
    };
    let frame = doc.frame(view);
    let pixels = doc.render(&frame, 1.0).pixels;
    assert_eq!(pixels[..4], [255, 0, 0, 255]);
    assert_ne!(pixels[28..32], [255, 0, 0, 255]);
}

/// However long the way to it is, in a sheet and in a `style` attribute.
#[test]
fn an_image_at_the_end_of_a_long_chain_is_asked_for() {
    let n = 20_000;
    let chain: String = (0..n).map(|i| format!("--a{i}:var(--a{});", i + 1)).collect();
    let chain = format!("{chain}--a{n}:url(a.png)");
    for html in [
        format!("<style>p{{background:var(--a0)}}:root{{{chain}}}</style><p>x</p>"),
        format!("<p style='{chain};background:var(--a0)'>x</p>"),
    ] {
        assert_eq!(Document::from_html("p.html", &html).wanted_images(), ["a.png"]);
    }
}
