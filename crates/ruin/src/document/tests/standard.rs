//! What the CSS standard's own tests (web-platform-tests) found Ruin drawing wrongly.

use super::*;

const VP: Viewport = Viewport {
    width: 200.0,
    height: 160.0,
    auto_height: false,
};

fn drawn(css: &str, body: &str) -> (Document, Image) {
    let page = format!("<style>body{{margin:0;background:white}}{css}</style><body>{body}</body>");
    let mut doc = Document::from_html("standard.html", &page);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(VP);
    let frame = doc.frame(VP);
    let image = doc.render(&frame, 1.0);
    (doc, image)
}

const WHITE: [u8; 4] = [255; 4];
const RED: [u8; 4] = [255, 0, 0, 255];

#[test]
fn clip_cuts_one_way_alone() {
    let css = "#b{position:absolute;left:50px;top:50px;width:40px;height:40px;border-radius:20px}
               #c{margin:-20px;width:80px;height:80px;background:red}";
    let body = "<div id='b'><div id='c'></div></div>";
    // Each point, and whether it's shown cut across, down, and both ways.
    let points = [
        ((70, 70), [true, true, true]),
        ((70, 35), [true, false, false]),
        ((35, 70), [false, true, false]),
        ((35, 35), [false, false, false]),
        // The corners aren't rounded when only one way is cut.
        ((51, 51), [true, true, false]),
    ];
    for (k, clip) in ["overflow-x:clip", "overflow-y:clip", "overflow:clip"]
        .iter()
        .enumerate()
    {
        let (doc, image) = drawn(&format!("{css} #b{{{clip}}}"), body);
        let inner = doc.element_by_id("c").unwrap();
        for ((x, y), shown) in points {
            let want = if shown[k] { RED } else { WHITE };
            assert_eq!(image.pixel(x, y), want, "{clip} at {x},{y}");
            // Hit testing takes the padding box without its corners' curve, as before.
            if (x, y) != (51, 51) {
                let hit = doc.hit_test(x as f32 + 0.5, y as f32 + 0.5) == Some(inner);
                assert_eq!(hit, shown[k], "{clip} hit at {x},{y}");
            }
        }
    }
}

#[test]
fn a_scroller_reaches_what_a_box_cut_across_shows_below_it() {
    let (doc, _) = drawn(
        "#s{overflow:auto;width:100px;height:100px} #b{overflow-x:clip;height:20px} #c{width:300px;height:250px}",
        "<div id='s'><div id='b'><div id='c'></div></div></div>",
    );
    let s = doc.element_by_id("s").unwrap();
    assert_eq!(doc.scroll_range(s), Some((0.0, 150.0)));
}

#[test]
fn a_gradient_to_a_corner_has_its_middle_on_the_other_two() {
    let (_, image) = drawn(
        "#b{width:200px;height:50px;background:linear-gradient(to top right, red 50%, blue 50%)}",
        "<div id='b'></div>",
    );
    // Split along the diagonal from the top left to the bottom right.
    for (x, y, want) in [
        (20, 10, RED),
        (100, 30, RED),
        (180, 48, RED),
        (20, 2, [0, 0, 255, 255]),
        (100, 20, [0, 0, 255, 255]),
        (180, 40, [0, 0, 255, 255]),
    ] {
        assert_eq!(image.pixel(x, y), want, "{x},{y}");
    }
}

#[test]
fn a_gradient_in_another_space_is_exact_between_its_colors() {
    for space in ["oklab", "srgb-linear", "hsl longer hue", "oklch", "hwb decreasing hue"] {
        let (_, whole) = drawn(
            &format!("#b{{width:200px;height:20px;background:linear-gradient(to right in {space}, red, blue)}}"),
            "<div id='b'></div>",
        );
        for x in (0..200u32).step_by(7) {
            let share = (x as f32 + 0.5) / 2.0;
            let (_, one) = drawn(
                &format!(
                    "#b{{width:20px;height:20px;background:color-mix(in {space}, red {}%, blue)}}",
                    100.0 - share
                ),
                "<div id='b'></div>",
            );
            let (a, b) = (whole.pixel(x, 5), one.pixel(5, 5));
            let off = (0..4).map(|i| a[i].abs_diff(b[i])).max().unwrap();
            assert!(off <= 2, "{space} at {x}: {a:?}, not {b:?}");
        }
    }
}

#[test]
fn an_inherited_current_color_is_the_elements_own() {
    let (_, image) = drawn(
        "#a{color:blue;border:0 solid currentColor} #b{color:red;border:inherit;border-width:10px;width:20px;height:20px}",
        "<div id='a'><div id='b'></div></div>",
    );
    assert_eq!(image.pixel(5, 5), RED);
}

#[test]
fn a_gradient_borders_auto_width_is_its_slices() {
    let (_, image) = drawn(
        "#b{box-sizing:border-box;width:100px;height:100px;border:10px solid;
            border-image:linear-gradient(red,red) 30 / auto}",
        "<div id='b'></div>",
    );
    assert_eq!(image.pixel(25, 50), RED);
    assert_eq!(image.pixel(35, 50), WHITE);
}

#[test]
fn a_box_sized_as_if_empty_has_room_for_its_scrollbars() {
    let mut doc = Document::from_html(
        "gutters.html",
        "<style>#b{contain:size;display:inline-block;overflow:scroll;border:2px solid}</style><body><div id='b'>text</div></body>",
    );
    doc.set_scrollbar_width(15.0);
    let b = doc.element_by_id("b").unwrap();
    let rect = doc.frame(VP).layout.box_of(b).unwrap().rect;
    assert_eq!((rect.w, rect.h), (19.0, 19.0));
}

#[test]
fn a_clamped_box_goes_beside_a_float() {
    let mut doc = Document::from_html(
        "clamped.html",
        "<style>body{margin:0}#f{float:left;width:60px;height:60px}#b{line-clamp:1;overflow:clip;width:50px}</style>
         <div id='f'></div><div id='b'>a<br>b</div>",
    );
    let b = doc.element_by_id("b").unwrap();
    let rect = doc.frame(VP).layout.box_of(b).unwrap().rect;
    assert_eq!((rect.x, rect.y), (60.0, 0.0));
    // Nor does it grow to hold a float of its own.
    let mut doc = Document::from_html(
        "clamped.html",
        "<style>body{margin:0}#f{float:left;width:10px;height:90px}#b{line-clamp:2;line-height:20px;width:50px}</style>
         <div id='b'><div id='f'></div>a<br>b<br>c</div>",
    );
    let b = doc.element_by_id("b").unwrap();
    assert_eq!(doc.frame(VP).layout.box_of(b).unwrap().rect.h, 40.0);
}

#[test]
fn ch_and_ex_are_the_fonts_own() {
    let mut doc = Document::from_html(
        "units.html",
        "<style>:root{font-size:20px}div{width:10ch;height:10ex}span{display:inline-block}
         .mono{font-family:monospace}.bold{font-weight:900}#r{width:calc(10rch + 1px);font-family:monospace}
         #f{font-size:2ch;width:1em}</style>
         <body><div id='a'></div><p><span id='at'>0000000000</span></p>
         <div id='b' class='mono'></div><p class='mono'><span id='bt'>0000000000</span></p>
         <div id='c' class='bold'></div><p class='bold'><span id='ct'>0000000000</span></p>
         <div id='r'></div><div class='mono'><div id='f'></div></div></body>",
    );
    let wide = |doc: &mut Document, id: &str| {
        let n = doc.element_by_id(id).unwrap();
        doc.frame(VP).layout.box_of(n).unwrap().rect.w
    };
    let near = |a: f32, b: f32| (a - b).abs() < 0.1;
    let [a, b, c] = ["a", "b", "c"].map(|id| {
        let (of, text) = (wide(&mut doc, id), wide(&mut doc, &format!("{id}t")));
        assert!(near(of, text), "{id}: {of} for {text}");
        of
    });
    // Some machines' `monospace` is the font the rest is in.
    assert!(a != c, "each font has its own: {a}, {c}");
    // The root's, whatever the element's font, and a font size's is the parent's font's.
    assert!(near(wide(&mut doc, "r"), a + 1.0));
    assert!(near(wide(&mut doc, "f"), b / 5.0));
    // A change of font moves them live as in a fresh frame.
    let n = doc.element_by_id("a").unwrap();
    doc.update(VP);
    doc.set_class(n, "bold", true);
    doc.update(VP);
    let live = doc.current.as_ref().unwrap().0.layout.box_of(n).unwrap().rect;
    let fresh = doc.frame(VP).layout.box_of(n).unwrap().rect;
    assert_eq!(live, fresh);
    assert!(near(live.w, c));
}
