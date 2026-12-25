//! `background-image` in keyframes and transitions: gradients drawn as the one between them, other images as their
//! weighted sum, and every incremental frame the same as a fresh one.

use super::*;
use crate::image::Image;

/// 40 by 30 boxes across the page, each with a style of its own, drawn over nothing at `time`.
pub(super) fn row(css: &str, styles: &[&str], images: &[(&str, &Arc<Image>)], time: f64) -> crate::paint::cpu::Image {
    let boxes: String = styles.iter().map(|s| format!("<p style=\"{s}\"></p>")).collect();
    let mut doc = Document::from_html(
        "row.html",
        &format!(
            "<html><head><style>body {{ margin: 0; display: flex }} p {{ margin: 0; width: 40px; height: 30px }} {css}\
             </style></head><body>{boxes}</body></html>"
        ),
    );
    for (name, image) in images {
        doc.set_image(name, Arc::clone(image));
    }
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let view = Viewport {
        width: 40.0 * styles.len() as f32,
        height: 30.0,
        auto_height: false,
    };
    // Animations start at the first frame.
    doc.update(view);
    doc.set_time(time);
    doc.update(view);
    let frame = doc.current().unwrap().clone();
    doc.render(&frame, 1.0)
}

/// What the box `k` along shows at `(x, y)` in it.
pub(super) fn at(image: &crate::paint::cpu::Image, k: usize, x: u32, y: u32) -> [u8; 4] {
    image.pixel(k as u32 * 40 + x, y)
}

#[test]
fn gradients_draw_as_the_one_between_them() {
    // From, to, and what's halfway.
    let cases = [
        [
            "linear-gradient(90deg, red, blue)",
            "linear-gradient(90deg, lime, blue 50%)",
            "linear-gradient(90deg, rgb(127.5 127.5 0), blue 75%)",
        ],
        [
            "linear-gradient(0deg, red, blue)",
            "linear-gradient(90deg, red, blue)",
            "linear-gradient(45deg, red, blue)",
        ],
        [
            "linear-gradient(to left, red 5px, blue 20px)",
            "linear-gradient(to top, red 5px, blue 30px)",
            "linear-gradient(315deg, red 5px, blue 25px)",
        ],
        [
            "radial-gradient(circle 10px at 0 0, red, blue)",
            "radial-gradient(circle 20px at 40px 30px, red, blue)",
            "radial-gradient(circle 15px at 20px 15px, red, blue)",
        ],
        [
            "conic-gradient(from 0deg, red, blue, red)",
            "conic-gradient(from 90deg, red, blue 20%, red)",
            "conic-gradient(from 45deg, red, blue 35%, red)",
        ],
        [
            "repeating-linear-gradient(90deg, red 0px 4px, blue 4px 8px)",
            "repeating-linear-gradient(90deg, red 0px 6px, blue 6px 12px)",
            "repeating-linear-gradient(90deg, red 0px 5px, blue 5px 10px)",
        ],
        [
            "linear-gradient(in oklch, red, blue)",
            "linear-gradient(in oklch, red, blue 50%)",
            "linear-gradient(in oklch, red, blue 75%)",
        ],
        // Layer by layer.
        [
            "linear-gradient(red, transparent), linear-gradient(blue, blue)",
            "linear-gradient(red, transparent 50%), linear-gradient(lime, lime)",
            "linear-gradient(red, transparent 75%), linear-gradient(rgb(0 127.5 127.5), rgb(0 127.5 127.5))",
        ],
    ];
    let mut css = String::new();
    let mut styles = Vec::new();
    for (k, [from, to, half]) in cases.iter().enumerate() {
        css += &format!("@keyframes k{k} {{ from {{ background-image: {from} }} to {{ background-image: {to} }} }}");
        styles.push(format!("animation: k{k} 1s linear"));
        styles.push(format!("background: {half}"));
    }
    let styles: Vec<&str> = styles.iter().map(String::as_str).collect();
    let image = row(&css, &styles, &[], 0.5);
    for (k, case) in cases.iter().enumerate() {
        for (x, y) in (0..30).flat_map(|y| (0..40).map(move |x| (x, y))) {
            let (p, q) = (at(&image, 2 * k, x, y), at(&image, 2 * k + 1, x, y));
            let off = p.iter().zip(q).map(|(p, q)| p.abs_diff(q)).max().unwrap();
            assert!(off <= 2, "{case:?} at ({x}, {y}): {p:?}, not {q:?}");
        }
    }
}

/// Other images are added, each as much as there is of it: see-through ones too, colors premultiplied.
#[test]
fn other_images_fade_across() {
    let picture = |c: [u8; 4], w: u32| Arc::new(Image::from_rgba8(w, 10, c.repeat(w as usize * 10)).unwrap());
    let (a, b) = (picture([255, 0, 0, 255], 40), picture([0, 0, 255, 128], 20));
    let images = [("a.png", &a), ("b.png", &b)];
    let cases = [
        // Both hide what's under them, one does, and neither.
        ["linear-gradient(red, blue)", "radial-gradient(lime, blue)"],
        ["linear-gradient(red, blue)", "radial-gradient(lime, transparent)"],
        [
            "linear-gradient(red, transparent)",
            "radial-gradient(rgb(0 255 0 / 0.5), blue, blue)",
        ],
        ["linear-gradient(#f008, #f008)", "conic-gradient(#f008, #f008)"],
        ["none", "linear-gradient(red, blue)"],
        ["url(a.png)", "linear-gradient(blue, lime)"],
        ["url(a.png)", "url(b.png)"],
        ["linear-gradient(#0f08, #0f08)", "url(b.png)"],
        ["url(a.png)", "none"],
    ];
    let mut css = "p { background-size: 100% 100% }".to_owned();
    let mut styles = Vec::new();
    for (k, [from, to]) in cases.iter().enumerate() {
        css += &format!("@keyframes k{k} {{ from {{ background-image: {from} }} to {{ background-image: {to} }} }}");
        styles.push(format!("animation: k{k} 1s linear"));
        styles.push(format!("background-image: {from}"));
        styles.push(format!("background-image: {to}"));
    }
    let styles: Vec<&str> = styles.iter().map(String::as_str).collect();
    let image = row(&css, &styles, &images, 0.25);
    let premultiplied = |c: [u8; 4]| {
        let a = f32::from(c[3]) / 255.0;
        [
            f32::from(c[0]) * a,
            f32::from(c[1]) * a,
            f32::from(c[2]) * a,
            f32::from(c[3]),
        ]
    };
    for (k, case) in cases.iter().enumerate() {
        for (x, y) in (0..30).flat_map(|y| (0..40).map(move |x| (x, y))) {
            let [now, from, to] = [0, 1, 2].map(|i| premultiplied(at(&image, 3 * k + i, x, y)));
            for i in 0..4 {
                let sum = 0.75 * from[i] + 0.25 * to[i];
                assert!(
                    (now[i] - sum).abs() <= 2.0,
                    "{case:?} at ({x}, {y}): {now:?}, not {sum} of {from:?} and {to:?}"
                );
            }
        }
    }
}

/// A tile grows from one picture's size to the other's, as both are drawn in it.
#[test]
fn a_fade_goes_from_one_size_to_the_other() {
    let picture = |w: u32| Arc::new(Image::from_rgba8(w, 10, [255, 0, 0, 255].repeat(w as usize * 10)).unwrap());
    let (a, b) = (picture(10), picture(30));
    let css = "@keyframes k { from { background-image: url(a.png) } to { background-image: url(b.png) } }";
    let style = "animation: k 1s linear; background-repeat: no-repeat";
    let image = row(css, &[style], &[("a.png", &a), ("b.png", &b)], 0.5);
    let across = (0..40).filter(|&x| at(&image, 0, x, 5)[3] > 128).count();
    assert_eq!(across, 20);
}

/// Boxes, an inline element and a scroll container's, going there, back, elsewhere and to another size.
#[test]
fn each_step_draws_as_a_fresh_frame() {
    let mut doc = Document::from_html(
        "steps.html",
        r#"<html><head><style>
            @keyframes sky { from { background-image: linear-gradient(0deg, red, blue) }
                50% { background-image: linear-gradient(200deg, #0008, lime 30px) }
                to { background-image: radial-gradient(#0f08, transparent) } }
            body { margin: 0 }
            .b { width: 80px; height: 30px; border: 3px solid black; border-radius: 6px }
            #sky { animation: sky 1s linear infinite }
            #word { animation: sky 1s linear infinite alternate }
            #list { height: 40px; overflow-y: auto }
            #inlist { animation: sky 2s linear infinite }
            #moved { transition: background 1s linear; background: linear-gradient(to left, red, blue) }
            #moved.on { background: linear-gradient(to top, red, blue 50%) #333 }
            #moved.off { background: none }
            #moved.other { background: conic-gradient(red, blue) }
            #turned { transform: rotate(10deg); opacity: .5; background-blend-mode: multiply; background-color: #ccc;
                      animation: sky 1s linear infinite }
            #clip { background-clip: text; animation: sky 1s linear infinite }
            </style></head><body>
            <div id="sky" class="b">text</div>
            <p>Some <span id="word">words of</span> a line</p>
            <div id="list"><div id="inlist" class="b">in a list</div><div class="b">next</div><div class="b">last</div></div>
            <div id="moved" class="b">moved <i>inside</i></div>
            <div id="turned" class="b">turned</div>
            <div id="clip" class="b">clipped</div>
        </body></html>"#,
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(viewport());
    let fills = |doc: &Document| {
        let list = &doc.current().unwrap().display_list;
        let fills = list.cmds.iter().filter(|c| matches!(c, Cmd::Fill { .. }));
        fills.cloned().collect::<Vec<_>>()
    };
    let mut last = Vec::new();
    for k in 1..=24 {
        step(&mut doc, |d| d.set_time(f64::from(k) * 0.06));
        let now = fills(&doc);
        assert_ne!(now, last, "it moves at step {k}");
        last = now;
    }
    let node = doc.element_by_id("moved").unwrap();
    let mut time = 1.44;
    for class in ["on", "off", "other", "on"] {
        step(&mut doc, |d| _ = d.set_class(node, class, true));
        let runs = |t: &&Track| t.node == node && t.property == Animatable::BackgroundImage;
        assert_eq!(doc.transitions().iter().filter(runs).count(), 1, "{class}");
        for _ in 0..3 {
            time += 0.1;
            step(&mut doc, |d| d.set_time(time));
        }
        // Turned back partway, then on again.
        step(&mut doc, |d| _ = d.set_class(node, class, false));
        time += 0.1;
        step(&mut doc, |d| d.set_time(time));
    }
    step(&mut doc, |d| _ = d.set_attr(node, "style", Some("width: 120px")));
    step(&mut doc, |d| d.set_time(time + 0.1));
    step(&mut doc, |d| d.set_time(time + 3.0));
    assert!(doc.transitions().iter().all(|t| t.node != node));
}

/// A clock tick that only moves a gradient changes that one fill, whatever the box holds.
#[test]
fn a_tick_changes_only_the_fill() {
    let mut doc = Document::from_html(
        "tick.html",
        r#"<html><head><style>
            @keyframes k { from { background-image: linear-gradient(red, blue) } to { background-image: linear-gradient(blue, red) } }
            #a { animation: k 1s linear }
            </style></head><body><div id="a"><p>One</p><p>Two</p><p>Three</p></div></body></html>"#,
    );
    doc.update(viewport());
    let damage = step(&mut doc, |d| d.set_time(0.5));
    let Damage::Paint(ranges) = &damage else {
        panic!("{damage:?}")
    };
    let cmds = &doc.current().unwrap().display_list.cmds;
    let changed: Vec<_> = ranges.iter().flat_map(|r| &cmds[r.clone()]).collect();
    assert!(matches!(changed[..], [Cmd::Fill { .. }]), "{changed:?}");
}

#[test]
fn lengths_with_percentages_transition_only_when_let_switch() {
    let mut doc = Document::from_html(
        "both.html",
        r#"<html><head><style>
            p { transition: background-image 1s linear; background-image: linear-gradient(red 10px, blue 50%) }
            #b { transition-behavior: allow-discrete }
            .on { background-image: linear-gradient(red 10px, lime 50%) }
            </style></head><body><p id="a">a</p><p id="b">b</p></body></html>"#,
    );
    doc.update(viewport());
    let [a, b] = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    for n in [a, b] {
        doc.set_class(n, "on", true);
    }
    doc.update(viewport());
    let running: Vec<_> = doc.transitions().iter().map(|t| t.node).collect();
    assert_eq!(running, [b]);
}

/// The images that only keyframes name are asked for.
#[test]
fn keyframes_images_are_wanted() {
    let doc = Document::from_html(
        "wanted.html",
        "<style>@keyframes k { to { background-image: url(a.png) } } p { animation: k 1s }</style><p>x</p>",
    );
    assert_eq!(doc.wanted_images(), ["a.png"]);
}
