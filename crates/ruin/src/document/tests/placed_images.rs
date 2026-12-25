//! `background-position`, `background-size`, masks and `border-image-source` in keyframes and transitions: halfway, they
//! draw what the values between draw, and every incremental frame is the same as a fresh one.

use super::background_animation::{at, row};
use super::*;
use crate::image::Image;

const TILE: &str = "background: linear-gradient(90deg, red, blue) no-repeat";
const TILES: &str = "background-image: linear-gradient(90deg, red, blue), linear-gradient(lime, #ff0)";
const MASK: &str = "background: #26c; mask-image: linear-gradient(90deg, #000, #0004); mask-repeat: no-repeat";
const RING: &str = "border: 6px solid #000; box-sizing: border-box; border-image: linear-gradient(red, blue) 1";

fn picture(color: [u8; 4], w: u32) -> Arc<Image> {
    Arc::new(Image::from_rgba8(w, 9, color.repeat(w as usize * 9)).unwrap())
}

/// The largest difference of any channel between box `j` and box `k`.
fn off(image: &crate::paint::cpu::Image, j: usize, k: usize) -> u8 {
    let all = (0..30).flat_map(|y| (0..40).map(move |x| (x, y)));
    all.flat_map(|(x, y)| {
        let (p, q) = (at(image, j, x, y), at(image, k, x, y));
        (0..4).map(move |i| p[i].abs_diff(q[i]))
    })
    .max()
    .unwrap()
}

/// Each halfway value is Chrome's, but for the images', which Ruin mixes as CSS Images 4 says and Chrome doesn't.
#[test]
fn halfway_draws_as_the_value_between() {
    // What else the box has, the property, from, to, and what's halfway.
    let cases = [
        (
            TILE,
            "background-size: 10px 10px; background-position",
            ["0% 0%", "100% 100%", "50% 50%"],
        ),
        (
            TILE,
            "background-size: 10px 10px; background-position",
            [
                "right 10px bottom 20%",
                "left 20px top 5px",
                "calc(50% + 5px) calc(40% + 2.5px)",
            ],
        ),
        (
            TILE,
            "background-size: 10px 10px; background-position-x",
            ["10px", "50%", "calc(25% + 5px)"],
        ),
        (
            TILE,
            "background-size: 10px 10px; background-position-y",
            ["0", "20px", "10px"],
        ),
        (
            TILES,
            "background-size: 9px 9px; background-repeat: no-repeat; background-position",
            ["0 0, 10px 10px", "20px 20px", "10px 10px, 15px 15px"],
        ),
        (TILE, "background-size", ["10px 20px", "30px 40px", "20px 30px"]),
        (TILE, "background-size", ["10px", "30px", "20px"]),
        (
            TILE,
            "background-size",
            ["10px 20px", "50% 50%", "calc(25% + 5px) calc(25% + 10px)"],
        ),
        // These switch halfway.
        (TILE, "background-size", ["auto", "30px 20px", "30px 20px"]),
        (TILE, "background-size", ["10px 20px", "10%", "10%"]),
        (
            TILES,
            "background-size",
            ["10px 20px, 50% 50%", "20px 10px, 100% 100%", "15px 15px, 75% 75%"],
        ),
        (
            MASK,
            "mask-size: 10px 10px; mask-position",
            ["0% 0%", "100% 50%", "50% 25%"],
        ),
        (MASK, "mask-size", ["10px 20px", "30px 40px", "20px 30px"]),
        (MASK, "mask-size", ["auto", "10px 10px", "10px 10px"]),
        (
            MASK,
            "mask-image",
            [
                "linear-gradient(90deg, #000, transparent)",
                "linear-gradient(90deg, transparent, #000)",
                "linear-gradient(rgb(0 0 0 / 0.5), rgb(0 0 0 / 0.5))",
            ],
        ),
        (
            MASK,
            "mask-image",
            ["none", "linear-gradient(#000, #0002)", "linear-gradient(#000, #0002)"],
        ),
        (MASK, "mask-image", ["linear-gradient(#000, #0002)", "none", "none"]),
        (
            RING,
            "border-image-source",
            [
                "linear-gradient(90deg, red, blue)",
                "linear-gradient(90deg, lime, blue 50%)",
                "linear-gradient(90deg, rgb(127.5 127.5 0), blue 75%)",
            ],
        ),
        (
            RING,
            "border-image-source",
            ["none", "linear-gradient(red, lime)", "linear-gradient(red, lime)"],
        ),
        (
            RING,
            "border-image-source",
            ["linear-gradient(red, lime)", "none", "none"],
        ),
        // Its source alone is animated: a box with no border image has all of it cut and placed as it is at first.
        (
            "border: 6px solid #000; box-sizing: border-box",
            "border-image-source",
            ["none", "linear-gradient(red, lime)", "linear-gradient(red, lime)"],
        ),
    ];
    let mut css = String::new();
    let mut styles = Vec::new();
    for (k, (base, property, [from, to, half])) in cases.iter().enumerate() {
        let (more, name) = property.rsplit_once("; ").unwrap_or(("", property));
        css += &format!("@keyframes k{k} {{ from {{ {name}: {from} }} to {{ {name}: {to} }} }}");
        styles.push(format!("{base}; {more}; animation: k{k} 1s linear"));
        styles.push(format!("{base}; {more}; {name}: {half}"));
    }
    let styles: Vec<&str> = styles.iter().map(String::as_str).collect();
    let image = row(&css, &styles, &[], 0.5);
    for (k, case) in cases.iter().enumerate() {
        let off = off(&image, 2 * k, 2 * k + 1);
        assert!(off <= 2, "{case:?}: {off} apart");
    }
}

/// Border images that aren't gradients of a kind are added, each as much as there is of it.
#[test]
fn border_images_fade_across() {
    let (a, b) = (picture([255, 0, 0, 255], 9), picture([0, 0, 255, 255], 9));
    let css = "p { box-sizing: border-box; border: 6px solid #000; border-image-slice: 3 }
        @keyframes k { from { border-image-source: url(a.png) } to { border-image-source: url(b.png) } }
        @keyframes g { from { border-image-source: url(a.png) } to { border-image-source: linear-gradient(#0f0, #0f0) } }
        @keyframes missing { from { border-image-source: url(c.png) } to { border-image-source: url(d.png) } }";
    let styles = [
        "animation: k 1s linear",
        "animation: g 1s linear",
        "animation: missing 1s linear",
    ];
    let image = row(css, &styles, &[("a.png", &a), ("b.png", &b)], 0.25);
    let near = |k, want: [u8; 4]| {
        let is = at(&image, k, 2, 15);
        assert!(
            is.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 2),
            "{k}: {is:?}, not {want:?}"
        );
    };
    near(0, [191, 0, 64, 255]);
    near(1, [191, 64, 0, 255]);
    // Neither is loaded: the border is the color's.
    near(2, [0, 0, 0, 255]);
}

const STEPS: &str = r#"<html><head><style>
    @keyframes slide { from { background-position: 0 0 } to { background-position: 100% 20px } }
    @keyframes grow { from { background-size: 5px 5px } 50% { background-size: 50% 100% } to { background-size: cover } }
    @keyframes sweep { from { mask-position: -40px 0 } to { mask-position: 80px 0 } }
    @keyframes open { from { mask-size: 0px 100% } to { mask-size: 100% 100% } }
    @keyframes wipe { from { mask-image: linear-gradient(90deg, #000, transparent 1px) }
        50% { mask-image: linear-gradient(90deg, #000, transparent) } to { mask-image: radial-gradient(#000, #0004) } }
    @keyframes appear { from { mask-image: none } to { mask-image: linear-gradient(#000, transparent) } }
    @keyframes ring { from { border-image-source: linear-gradient(0deg, red, blue) }
        50% { border-image-source: linear-gradient(200deg, #0008, lime 30px) }
        to { border-image-source: radial-gradient(#0f08, black) } }
    @keyframes framed { from { border-image-source: none } to { border-image-source: conic-gradient(red, lime, red) } }
    body { margin: 0 }
    .b { width: 80px; height: 24px; border: 3px solid black; animation: 1s linear infinite alternate;
         background: linear-gradient(90deg, #fc0, #06c) }
    #slide, #turned { background-size: 12px 8px; animation-name: slide }
    #turned { transform: rotate(8deg); opacity: .5 }
    #grow { animation-name: grow; border-radius: 9px }
    #word { background: radial-gradient(#fc0, #06c) 0 0 / 6px 6px; border: 2px solid; animation: slide 1s linear infinite,
            ring 1s linear infinite }
    #sweep { mask: linear-gradient(90deg, transparent, #000, transparent) 0 0 / 40px no-repeat; animation-name: sweep }
    #open { mask: linear-gradient(#000, #000) no-repeat; animation-name: open }
    #wipe { animation-name: wipe }
    #appear { animation-name: appear }
    #ring { border-image: linear-gradient(red, blue) 1 / 1 / 4px; animation-name: ring }
    #framed { animation-name: framed; border-image-outset: 5px }
    #list { height: 40px; overflow-y: auto }
    #inlist { animation-name: sweep; mask: linear-gradient(90deg, transparent, #000, transparent) 0 0 / 40px }
    #moved { animation: none; transition: background 1s linear, mask 1s linear, border-image 1s linear;
             background-size: 10px 10px; mask: linear-gradient(90deg, #000, #0008) 0 0 / 30px 30px;
             border-image: linear-gradient(red, blue) 1 }
    #moved.on { background-size: 30px 20px; background-position: right 4px bottom 10% }
    #moved.off { mask-position: 50% 100%; mask-size: 20px 100% }
    #moved.other { mask-image: linear-gradient(90deg, #0004, #000); border-image-source: linear-gradient(90deg, lime, blue) }
    </style></head><body>
    <div id="slide" class="b">text</div><div id="turned" class="b">turned</div><div id="grow" class="b">grow</div>
    <p>Some <span id="word">words of</span> a line</p>
    <div id="sweep" class="b">sweep <i>in</i></div><div id="open" class="b">open</div><div id="wipe" class="b">wipe</div>
    <div id="appear" class="b">appear</div><div id="ring" class="b">ring</div><div id="framed" class="b">framed</div>
    <div id="list"><div id="inlist" class="b">in a list</div><div class="b">next</div><div class="b">last</div></div>
    <div id="moved" class="b">moved</div>
    </body></html>"#;

/// Boxes, an inline element and a scroll container's, moving by themselves and by transitions.
#[test]
fn each_step_draws_as_a_fresh_frame() {
    let mut doc = Document::from_html("steps.html", STEPS);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(viewport());
    let mut last = Vec::new();
    for k in 1..=24 {
        step(&mut doc, |d| d.set_time(f64::from(k) * 0.06));
        let now = doc.current().unwrap().display_list.cmds.clone();
        assert_ne!(now, last, "it moves at step {k}");
        last = now;
    }
    let node = doc.element_by_id("moved").unwrap();
    let mut time = 1.44;
    for (class, moving) in [("on", 3), ("off", 2), ("other", 2), ("on", 3)] {
        step(&mut doc, |d| _ = d.set_class(node, class, true));
        assert_eq!(
            doc.transitions().iter().filter(|t| t.node == node).count(),
            moving,
            "{class}"
        );
        for _ in 0..3 {
            time += 0.1;
            step(&mut doc, |d| d.set_time(time));
        }
        // Turned back partway.
        step(&mut doc, |d| _ = d.set_class(node, class, false));
        time += 0.1;
        step(&mut doc, |d| d.set_time(time));
        time += 1.0;
        step(&mut doc, |d| d.set_time(time));
        assert!(doc.transitions().iter().all(|t| t.node != node), "{class}");
    }
}

/// A clock tick that only moves a mask changes what masks, whatever the box holds.
#[test]
fn a_tick_changes_only_the_mask() {
    let mut doc = Document::from_html(
        "tick.html",
        r#"<html><head><style>
            @keyframes k { from { mask-position: 0 0 } to { mask-position: 50px 0 } }
            #a { mask: linear-gradient(90deg, #000, #0000) 0 0 / 50px; animation: k 1s linear }
            </style></head><body><div id="a"><p>One</p><p>Two</p><p>Three</p></div></body></html>"#,
    );
    doc.update(viewport());
    let damage = step(&mut doc, |d| d.set_time(0.5));
    let Damage::Paint(ranges) = &damage else {
        panic!("{damage:?}")
    };
    let cmds = &doc.current().unwrap().display_list.cmds;
    let changed: Vec<_> = ranges.iter().flat_map(|r| &cmds[r.clone()]).collect();
    assert!(
        !changed.iter().any(|c| matches!(c, Cmd::Glyphs { .. })) && changed.len() <= 4,
        "{changed:?}"
    );
}

/// What switches doesn't transition, unless it's let.
#[test]
fn what_switches_transitions_only_when_let() {
    let mut doc = Document::from_html(
        "both.html",
        r#"<html><head><style>
            p { transition: background-size 1s, mask-image 1s, border-image-source 1s }
            #b { transition-behavior: allow-discrete }
            .on { background-size: 10px; mask-image: linear-gradient(red, blue);
                  border-image-source: linear-gradient(red, lime) }
            </style></head><body><p id="a">a</p><p id="b">b</p></body></html>"#,
    );
    doc.update(viewport());
    let [a, b] = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    for n in [a, b] {
        doc.set_class(n, "on", true);
    }
    doc.update(viewport());
    let running: Vec<_> = doc.transitions().iter().map(|t| t.node).collect();
    assert_eq!(running, [b, b, b]);
}

/// A border image that only keyframes name is asked for, and drawn once it's there.
#[test]
fn keyframes_border_images_are_wanted() {
    let mut doc = Document::from_html(
        "wanted.html",
        "<style>@keyframes k { from { border-image-source: url(a.png) } to { border-image-source: url(a.png) } }
         p { border: 4px solid black; border-image-slice: 3; animation: k 1s infinite }</style><p>x</p>",
    );
    assert_eq!(doc.wanted_images(), ["a.png"]);
    doc.update(viewport());
    let drawn = |doc: &Document| {
        let list = &doc.current().unwrap().display_list;
        list.cmds.iter().any(|c| matches!(c, Cmd::Image { .. }))
    };
    assert!(!drawn(&doc));
    step(&mut doc, |d| d.set_image("a.png", picture([255, 0, 0, 255], 9)));
    assert!(drawn(&doc));
}

/// An important value keeps its place against an animation's, one axis or part at a time.
#[test]
fn important_parts_stay() {
    let css = "p { background: linear-gradient(90deg, red, blue) no-repeat; background-size: 10px 10px }
        @keyframes k { from { background-position: 0 0 } to { background-position: 40px 20px } }
        @keyframes m { from { mask-size: 10px; mask-position: 0 0 } to { mask-size: 10px; mask-position: 20px 0 } }";
    let styles = [
        "animation: k 1s linear; background-position-x: 3px !important",
        "background-position: 3px 10px",
        "animation: k 1s linear; background-position: 3px 4px !important",
        "background-position: 3px 4px",
        "mask: linear-gradient(#000, #000) no-repeat; animation: m 1s linear; mask-position: 5px 0 !important",
        "mask: linear-gradient(#000, #000) 5px 0 / 10px no-repeat",
    ];
    let image = row(css, &styles, &[], 0.5);
    for k in 0..3 {
        assert_eq!(off(&image, 2 * k, 2 * k + 1), 0, "{}", styles[2 * k]);
    }
}

/// Added places move on from where the box has them (`animation-composition`).
#[test]
fn places_are_added() {
    let css = "p { background: linear-gradient(90deg, red, blue) no-repeat 5px 5px / 10px 10px }
        @keyframes k { from { background-position: 0 0 } to { background-position: 20px 10px } }";
    let image = row(
        css,
        &[
            "animation: k 1s linear; animation-composition: add",
            "background-position: 15px 10px",
        ],
        &[],
        0.5,
    );
    assert_eq!(off(&image, 0, 1), 0);
}
