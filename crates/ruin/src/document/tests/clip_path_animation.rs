//! `clip-path` in keyframes and transitions: each value between two shapes drawn as Chrome computes it, and every
//! incremental frame the same as a fresh one.

use super::*;

const PAGE: &str = include_str!("../../../../../docs/fixtures/clip-path-animation-oracle.html");
const ORACLE: &str = include_str!("../../../../../docs/fixtures/clip-path-animation-oracle.txt");

/// Corners with two radii, which `inset()` doesn't take yet.
const ELLIPTICAL: &str = "inset-elliptical";

/// What Chrome says of `name` at `key`.
fn chrome(name: &str, key: &str) -> &'static str {
    ORACLE
        .lines()
        .find_map(|l| {
            l.strip_prefix(name)?
                .strip_prefix('|')?
                .strip_prefix(key)?
                .strip_prefix('|')
        })
        .unwrap_or_else(|| panic!("{name} at {key}"))
}

/// The page's cases, each a name and two values: `indent` spaces deep.
fn cases(indent: &str) -> Vec<[&'static str; 3]> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix(indent)?.strip_prefix("['")?.strip_suffix("'],"))
        .map(|l| l.split("', '").collect::<Vec<_>>().try_into().unwrap())
        .filter(|&[name, ..]: &[&'static str; 3]| name != ELLIPTICAL)
        .collect()
}

/// A page of 200 by 100 boxes, in pairs: one styled `a`, and beside it one styled `b`.
fn pairs(css: &str, pairs: &[(String, String, String)]) -> Document {
    let mut body = String::new();
    let mut rules = String::new();
    for (name, a, b) in pairs {
        rules += &format!("#a-{name} {{ {a} }}\n#b-{name} {{ {b} }}\n");
        body += &format!("<div class=\"row\"><p id=\"a-{name}\"></p><p id=\"b-{name}\"></p></div>");
    }
    let doc = Document::from_html(
        "clips.html",
        &format!(
            "<html><head><style>body {{ margin: 0 }} .row {{ display: flex }}
             p {{ margin: 0; width: 200px; height: 100px; background: #ff0000 }}\n{css}\n{rules}</style></head>
             <body>{body}</body></html>"
        ),
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// Each pair drawn the same, but for how an edge is antialiased: `what` says which.
fn assert_alike(doc: &mut Document, pairs: &[(String, String, String)], what: &str) {
    let view = Viewport {
        width: 400.0,
        height: 100.0 * pairs.len() as f32,
        auto_height: false,
    };
    doc.update(view);
    let frame = doc.current().unwrap().clone();
    assert!(frame.diagnostics.is_empty(), "{:?}", frame.diagnostics);
    let image = doc.render_on_white(&frame, 1.0);
    for (row, (name, a, b)) in pairs.iter().enumerate() {
        for y in 0..100 {
            for x in 0..200 {
                let at = |x| image.pixel(x, row as u32 * 100 + y);
                let (p, q) = (at(x), at(x + 200));
                let off = p.iter().zip(q).map(|(p, q)| p.abs_diff(q)).max().unwrap();
                assert!(off <= 24, "{name} {what} at ({x}, {y}): {p:?}, not {q:?}\n{a}\n{b}");
            }
        }
    }
}

#[test]
fn keyframes_mix_shapes_as_chrome_does() {
    let cases = cases("  ");
    assert_eq!(cases.len(), 26, "every case is read");
    for t in ["0.25", "0.5", "0.75"] {
        let mut css = String::new();
        let rows: Vec<_> = cases
            .iter()
            .map(|&[name, from, to]| {
                css += &format!("@keyframes k-{name} {{ from {{ clip-path: {from} }} to {{ clip-path: {to} }} }}\n");
                (
                    name.to_owned(),
                    format!("animation: k-{name} 1s linear -{t}s both paused"),
                    format!("clip-path: {}", chrome(name, t)),
                )
            })
            .collect();
        assert_alike(&mut pairs(&css, &rows), &rows, t);
    }
}

#[test]
fn keyframes_add_to_the_elements_own_shape_as_chrome_does() {
    let mut css = String::new();
    let mut rows = Vec::new();
    for composite in ["add", "accumulate"] {
        for [name, own, over] in cases("      ") {
            let id = format!("{composite}-{name}");
            css += &format!("@keyframes k-{id} {{ from, to {{ clip-path: {over} }} }}\n");
            rows.push((
                id.clone(),
                format!("clip-path: {own}; animation: k-{id} 1s both paused; animation-composition: {composite}"),
                format!("clip-path: {}", chrome(composite, name)),
            ));
        }
    }
    assert_eq!(rows.len(), 8);
    assert_alike(&mut pairs(&css, &rows), &rows, "composed");
}

#[test]
fn only_shapes_that_mix_transition() {
    let cases = cases("  ");
    let rows: Vec<_> = cases
        .iter()
        .map(|&[name, from, _]| {
            let style = format!("clip-path: {from}; transition: clip-path 1s linear");
            (name.to_owned(), style.clone(), format!("{style} allow-discrete"))
        })
        .collect();
    let mut doc = pairs("", &rows);
    doc.update(viewport());
    for &[name, _, to] in &cases {
        for id in [format!("a-{name}"), format!("b-{name}")] {
            let node = doc.element_by_id(&id).unwrap();
            doc.set_attr(node, "style", Some(&format!("clip-path: {to}")));
        }
    }
    doc.update(viewport());
    let running = doc.transitions();
    let runs = |doc: &Document, id: String| {
        let node = doc.element_by_id(&id).unwrap();
        running.iter().filter(|t| t.node == node).count().to_string()
    };
    for &[name, ..] in &cases {
        assert_eq!(runs(&doc, format!("a-{name}")), chrome(name, "transition"), "{name}");
        // Any two do when they're let switch halfway.
        assert_eq!(runs(&doc, format!("b-{name}")), "1", "{name}");
    }
}

/// Boxes, a scroll container's and an svg's shapes, clipped by shapes that move, come, go and turn back.
#[test]
fn each_step_draws_as_a_fresh_frame() {
    let mut doc = Document::from_html(
        "steps.html",
        r#"<html><head><style>
            @keyframes wipe { from { clip-path: inset(0 100% 0 0) } to { clip-path: inset(0 round 12px) } }
            @keyframes iris { from { clip-path: none } 30% { clip-path: circle(0) } to { clip-path: circle(80%) } }
            @keyframes star { to { clip-path: polygon(50% 0, 100% 50%, 50% 100%, 0 50%) } }
            @keyframes wave { from { clip-path: path("M0 0 H60 V20 H0 Z") } to { clip-path: path("M0 10 H60 V40 H0 Z") } }
            body { margin: 0 }
            .b { width: 60px; height: 40px; background: #3366cc }
            #wipe { animation: wipe 1s linear both }
            #iris { animation: iris 1s linear }
            #star { clip-path: polygon(0 0, 100% 0, 100% 100%, 0 100%); animation: star 1s ease-in-out infinite alternate }
            #wave { animation: wave 1s linear infinite }
            #list { height: 60px; overflow-y: auto }
            #moved { transition: clip-path 1s linear; clip-path: circle(10px) }
            #moved.on { clip-path: circle(100% at 0 50%) }
            #dot { animation: iris 1s linear }
            </style></head><body>
            <div id="wipe" class="b">text</div>
            <div id="iris" class="b"><div style="overflow: hidden; border-radius: 8px">inside</div></div>
            <div id="list"><div id="star" class="b">in a list</div><div class="b">next</div><div class="b">last</div></div>
            <div id="wave" class="b" style="transform: rotate(10deg)">turned</div>
            <div id="moved" class="b" style="opacity: .5">faded</div>
            <svg width="60" height="40"><g><rect id="dot" width="50" height="30" fill="green"/></g></svg>
        </body></html>"#,
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(viewport());
    let clips = |doc: &Document| {
        let list = &doc.current().unwrap().display_list;
        let clips = list.cmds.iter().filter(|c| matches!(c, Cmd::PushClipPath(_)));
        clips.cloned().collect::<Vec<_>>()
    };
    let mut last = Vec::new();
    for k in 1..=24 {
        step(&mut doc, |d| d.set_time(f64::from(k) * 0.06));
        let now = clips(&doc);
        assert_ne!(now, last, "it moves at step {k}");
        last = now;
    }
    let node = doc.element_by_id("moved").unwrap();
    step(&mut doc, |d| _ = d.set_class(node, "on", true));
    step(&mut doc, |d| d.set_time(1.8));
    // Turned back partway, then restyled while it runs.
    step(&mut doc, |d| _ = d.set_class(node, "on", false));
    step(&mut doc, |d| d.set_time(1.9));
    step(&mut doc, |d| {
        _ = d.set_attr(node, "style", Some("opacity: .5; width: 90px"))
    });
    step(&mut doc, |d| d.set_time(3.0));
    assert!(doc.transitions().iter().all(|t| t.node != node));
}

/// A clock tick that only moves a clip path changes that one command, whatever it holds.
#[test]
fn a_tick_changes_only_the_clip() {
    let mut doc = Document::from_html(
        "tick.html",
        r#"<html><head><style>
            @keyframes k { to { clip-path: inset(10px round 8px) } }
            #a { clip-path: inset(0 round 0px); animation: k 1s linear }
            </style></head><body><div id="a"><p>One</p><p>Two</p><p>Three</p></div></body></html>"#,
    );
    doc.update(viewport());
    let damage = step(&mut doc, |d| d.set_time(0.5));
    let Damage::Paint(ranges) = &damage else {
        panic!("{damage:?}")
    };
    let changed: Vec<_> = ranges
        .iter()
        .flat_map(|r| &doc.current().unwrap().display_list.cmds[r.clone()])
        .collect();
    assert!(matches!(changed[..], [Cmd::PushClipPath(_)]), "{changed:?}");
}
