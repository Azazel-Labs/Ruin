//! `corner-shape`: corners cut along superellipses as Chrome cuts them, and every incremental frame of a box that has
//! them the same as a fresh one.

use super::*;

/// docs/fixtures/superellipse-oracle.html, as Chrome draws it.
const ORACLE: &str = include_str!("../../../../../docs/fixtures/superellipse-oracle.txt");

#[test]
fn shapes_are_cut_as_chrome_cuts_them() {
    // Chrome bends a border's inner curves a little less than the standard says, by up to half a pixel.
    assert_eq!(corner_shapes::assert_as_chrome(ORACLE, 0.25), 21);
}

/// Boxes, a scroll container, an inline span and an outline whose shapes, radii, borders, shadows and colors move.
const MOVING: &str = r#"<html><head><style>
    @keyframes morph { from { corner-shape: squircle } 50% { corner-shape: notch } to { corner-shape: bevel scoop } }
    @keyframes grow { from { border-radius: 2px } to { border-radius: 18px } }
    @keyframes tint { from { border-color: #cc3300; background-color: #ffeecc } to { border-color: #0033cc; background-color: #ccffee } }
    @keyframes glow { from { box-shadow: 0 0 0 #000 } to { box-shadow: 3px 4px 6px #800, inset 0 0 0 3px #080 } }
    @keyframes sweep { from { background-image: linear-gradient(red, blue) } to { background-image: linear-gradient(90deg, lime, blue) } }
    body { margin: 0; font-size: 14px }
    .b { width: 70px; height: 36px; margin: 6px; border: 3px solid #223; border-radius: 12px; corner-shape: bevel; background: #abc }
    #morph { animation: morph 1.5s linear infinite }
    #grow { animation: grow 1s linear infinite alternate; border-width: 2px 6px 3px 8px }
    #tint { animation: tint 1s linear infinite alternate; border-style: dashed solid }
    #glow { animation: glow 1s linear infinite alternate; corner-shape: scoop }
    #ring { animation: morph 1.5s linear infinite; outline: 2px solid red; outline-offset: 2px }
    #sweep { animation: sweep 1s linear infinite alternate; corner-shape: squircle }
    #clip { overflow: hidden; animation: grow 1s linear infinite alternate, morph 1.5s linear infinite }
    #list { overflow-y: auto; corner-shape: superellipse(1.5) }
    #list p { margin: 0; height: 20px; background: #fc8 }
    span { padding: 2px 6px; border: 1px solid #555; border-radius: 6px; corner-shape: bevel; background: #dfd; animation: tint 1s linear infinite alternate }
    #moved { transition: corner-shape 1s linear, border-radius .5s linear, background-color 1s linear, box-shadow 1s linear }
    #moved.on { corner-shape: superellipse(-2) round; border-radius: 20px 4px; background: #fed; box-shadow: 0 2px 4px #0008 }
    #moved.plain { corner-shape: round }
    #moved.square { border-radius: 0 }
    </style></head><body>
    <div id="morph" class="b">morph</div><div id="grow" class="b">grow</div><div id="tint" class="b">tint</div>
    <div id="glow" class="b">glow</div><div id="ring" class="b">ring</div><div id="sweep" class="b">sweep</div>
    <div id="clip" class="b"><p style="margin: 0; height: 60px; background: #f80">clipped</p></div>
    <div id="list" class="b"><p>one</p><p>two</p><p>three</p><p>four</p></div>
    <div>Some <span>shaped</span> words</div>
    <div id="moved" class="b">moved</div>
</body></html>"#;

#[test]
fn each_step_draws_as_a_fresh_frame() {
    let mut doc = Document::from_html("shaped.html", MOVING);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(viewport());
    for k in 1..=30 {
        step(&mut doc, |d| d.set_time(f64::from(k) * 0.07));
    }
    let moved = doc.element_by_id("moved").unwrap();
    let mut time = 2.1;
    for (class, on) in [
        ("on", true),
        ("plain", true),
        ("on", false),
        ("plain", false),
        ("square", true),
        ("on", true),
        ("square", false),
    ] {
        step(&mut doc, |d| _ = d.set_class(moved, class, on));
        for _ in 0..3 {
            time += 0.2;
            step(&mut doc, |d| d.set_time(time));
        }
    }
    let list = doc.element_by_id("list").unwrap();
    step(&mut doc, |d| _ = d.scroll_to(list, (0.0, 17.0)));
    step(&mut doc, |d| d.set_time(time + 0.1));
    step(&mut doc, |d| _ = d.set_attr(moved, "style", Some("width: 90px")));
    step(&mut doc, |d| d.set_time(time + 0.2));
}

/// Halfway between two shapes is the one that crosses the corner's diagonal halfway between them, as Chrome says it.
#[test]
fn shapes_mix_along_the_diagonal_as_in_chrome() {
    for (from, to, k) in [
        ("round", "bevel", 0.713814),
        ("squircle", "notch", 0.588492),
        ("square", "scoop", 1.83319),
        ("superellipse(3)", "superellipse(-1.5)", 1.21647),
    ] {
        let [a, b] = [from, to].map(|s| {
            let mut doc = Document::from_html("s.html", &format!("<p id='p' style='corner-shape: {s}'></p>"));
            let node = doc.element_by_id("p").unwrap();
            doc.update(viewport());
            doc.current().unwrap().styles.get(node).unwrap().corner_shapes()[0].half()
        });
        let got = crate::style::corner::CornerShape::of_half(a + (b - a) * 0.25).0;
        assert!((got - k).abs() < 1e-3, "{from} to {to}: {got}, Chrome {k}");
    }
}

/// Shadows that reach far past the page, as one that dims all around a box does, and an svg's clip to two shapes far
/// apart, each with what it leaves somewhere, and where.
const FAR: [(&str, (usize, usize), [u8; 4]); 4] = [
    (
        "<div style='width:100px;height:60px;border-radius:30px;corner-shape:scoop;box-shadow:0 0 0 9999px #000'></div>",
        (180, 100),
        [0, 0, 0, 255],
    ),
    (
        "<div style='width:100px;height:60px;border-radius:30px;corner-shape:squircle;box-shadow:0 0 0 1e6px red'></div>",
        (180, 100),
        [255, 0, 0, 255],
    ),
    (
        "<div style='width:100px;height:60px;border-radius:30px;corner-shape:scoop;box-shadow:-9000px 0 0 9000px red'></div>",
        (180, 100),
        [0; 4],
    ),
    (
        "<svg width=100 height=60><clipPath id=c><path d='M0 0Q90 0 90 50L0 50Z'/>\
         <path d='M100000 100000Q100090 100000 100090 100050L100000 100050Z'/></clipPath>\
         <rect width=100 height=60 fill=red clip-path='url(#c)'/></svg>",
        (20, 30),
        [255, 0, 0, 255],
    ),
];

#[test]
fn clips_that_reach_far_draw_what_is_seen_of_them() {
    let view = Viewport {
        width: 200.0,
        height: 120.0,
        auto_height: false,
    };
    for (body, (x, y), color) in FAR {
        let mut doc = Document::from_html("far.html", &format!("<style>body{{margin:0}}</style>{body}"));
        let frame = doc.frame(view);
        let mut n = 0;
        for c in &frame.display_list.cmds {
            if let Cmd::PushClipPath(c) = c {
                let exact = crate::paint::cpu::exact_clip(c, &crate::paint::cpu::Xf::IDENTITY);
                assert!(exact.is_some(), "{body} makes a mask");
                n += 1;
            }
        }
        assert!(n > 0, "{body} has no clip");
        let image = doc.render(&frame, 1.0);
        let pixel = |x: usize, y: usize| &image.pixels[(y * image.width as usize + x) * 4..][..4];
        assert_eq!(pixel(x, y), color, "{body}");
        // Inside the box the shadow isn't drawn.
        if body.starts_with("<div") {
            assert_eq!(pixel(50, 30), [0; 4], "{body}");
        }
    }
}
