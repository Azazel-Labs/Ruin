use super::*;
use crate::render::capture::*;

/// Three overlapping boxes, the last in a half-opaque layer, on white.
const STACK: &str = r#"<html><head><style>
    body { margin: 0; background: white }
    div { position: absolute; width: 40px; height: 40px }
    #a { left: 0; top: 0; background: rgb(255, 0, 0) }
    #b { left: 20px; top: 20px; background: rgba(0, 0, 255, 0.5) }
    #c { left: 30px; top: 30px; background: rgb(0, 128, 0); opacity: 0.5; isolation: isolate }
    </style></head><body><div id="a"></div><div id="b"></div><div id="c"></div></body></html>"#;

fn stack() -> FrameCapture {
    let mut doc = Document::from_html("stack.html", STACK);
    FrameCapture::next_frame(
        &mut doc,
        Viewport {
            width: 80.0,
            height: 80.0,
            auto_height: false,
        },
        1.0,
    )
}

#[test]
fn replaying_through_the_last_draw_is_the_frame_and_earlier_draws_build_up_to_it() {
    let capture = stack();
    let n = capture.table.draws.len();
    assert!(n >= 4, "{:?}", capture.table.draws);
    assert!(capture.replay(n - 1).pixels == capture.render().pixels);
    // Before #b is drawn, its pixel shows #a's red.
    let b = capture
        .table
        .draws
        .iter()
        .position(|d| capture.element_of_draw(d).is_some_and(|e| e.label == "div#b"))
        .unwrap();
    assert_eq!(capture.replay(b - 1).pixel(25, 25), [255, 0, 0, 255]);
    assert_ne!(capture.replay(b).pixel(25, 25), [255, 0, 0, 255]);
    // #c's fill draws into its layer first; the page shows it only once the layer is composited.
    let c = capture
        .table
        .draws
        .iter()
        .position(|d| capture.element_of_draw(d).is_some_and(|e| e.label == "div#c") && d.source == NONE)
        .unwrap();
    let composite = capture.table.draws.iter().position(|d| d.source != NONE).unwrap();
    assert!(c < composite);
    assert_eq!(capture.replay(c).pixel(65, 65), [255, 255, 255, 255]);
    assert_ne!(capture.replay(composite).pixel(65, 65), [255, 255, 255, 255]);
    // The marked replay outlines the draw.
    let marked = capture.replay_marked(b);
    let q = capture.table.draws[b].quad;
    assert_eq!(marked.pixel(q[0] as u32, q[1] as u32), [255, 0, 255, 255]);
}

#[test]
fn the_pixel_stack_lists_what_shaded_a_pixel_bottom_to_top() {
    let capture = stack();
    // At (35, 35): the canvas, #a's red, #b's half blue, #c's green in its layer, and the layer's composite.
    let stack = capture.pixel_stack(35, 35);
    let labels: Vec<_> = stack
        .iter()
        .map(|l| {
            let element = capture
                .page
                .element_of(l.cmd as usize)
                .map_or("-", |e| e.label.as_str());
            (l.kind, element)
        })
        .collect();
    let at = |label: &str| labels.iter().position(|l| l.1 == label).unwrap_or(usize::MAX);
    assert!(at("div#a") < at("div#b"), "{labels:?}");
    let red = &stack[at("div#a")];
    assert_eq!(red.after, [255, 0, 0, 255]);
    assert_eq!(red.coverage, Some(1.0));
    let blue = &stack[at("div#b")];
    assert_eq!(blue.before, [255, 0, 0, 255]);
    assert!(blue.changed());
    assert!(blue.coverage.is_some_and(|c| (c - 1.0).abs() < 0.05), "{blue:?}");
    // The layer's composite is last: it makes the pixel what the frame shows.
    let last = stack.last().unwrap();
    assert_eq!(last.after, capture.render().pixel(35, 35));
    // What the renderer draws costs something; #c's layer it keeps, so drawing into it costs nothing.
    assert!(
        stack
            .iter()
            .all(|l| (l.cost > 0.0) == capture.table.draws[l.draw].drawn()),
        "{stack:#?}"
    );
    assert!(!capture.table.draws[stack[at("div#c")].draw].drawn());
    // A pixel nothing but the canvas covers.
    let corner = capture.pixel_stack(79, 0);
    assert!(corner.iter().all(|l| {
        capture
            .page
            .element_of(l.cmd as usize)
            .is_none_or(|e| e.label == "body")
    }));
    // The overdraw counts what the stack lists that the renderer draws each frame; the core's, right after a
    // build, the kept layer's draws too.
    let map = capture.overdraw();
    let drawn = |l: &&PixelLayer| capture.table.draws[l.draw].drawn();
    assert_eq!(
        map.counts[35 * 80 + 35] as usize,
        stack.iter().filter(drawn).map(|l| l.draws as usize).sum::<usize>()
    );
    let mut doc = Document::from_html("stack.html", STACK);
    let frame = doc.frame(Viewport {
        width: 80.0,
        height: 80.0,
        auto_height: false,
    });
    let mut core = RenderCore::new(4096);
    core.prepare(&frame.display_list, doc.engine_mut());
    let built = core.overdraw();
    assert_eq!(
        built.counts[35 * 80 + 35] as usize,
        stack.iter().map(|l| l.draws as usize).sum::<usize>()
    );
    // The canvas, all the corner shows, is the color the renderer clears the window to rather than a draw.
    assert_eq!((built.counts[79], map.counts[79]), (1, 0));
    assert!(
        corner
            .iter()
            .all(|l| capture.table.draws[l.draw].left_out == LeftOut::Cleared)
    );
    assert_eq!(map.heat_map().len(), 80 * 80 * 4);
}

/// Boxes under and over a backdrop's glass, a blurred group with a layer inside, and text.
const GROUPS: &str = r#"<html><head><style>
    body { margin: 0; background: white; font-size: 12px }
    div { position: absolute }
    #under { left: 10px; top: 10px; width: 60px; height: 60px; background: linear-gradient(red, blue) }
    #glass { left: 30px; top: 30px; width: 80px; height: 40px; background: rgba(255, 255, 255, 0.3);
             backdrop-filter: blur(4px) }
    #blurred { left: 100px; top: 80px; width: 50px; height: 40px; background: teal; filter: blur(3px) }
    #inner { left: 10px; top: 5px; width: 60px; height: 20px; background: gold; opacity: 0.5; isolation: isolate }
    #inner span { color: black }
    #over { left: 5px; top: 60px; width: 40px; height: 30px; background: green }
    </style></head><body><div id="under"></div><div id="glass">glass</div>
    <div id="blurred"><div id="inner"><span>in</span></div></div><div id="over"></div></body></html>"#;

/// Replays every step of `capture`, and checks that each changes the page only inside its bounds, that nothing drawn
/// into a group shows before the group does, and that together they are the frame.
fn check_steps(name: &str, capture: &FrameCapture) {
    let steps = capture.steps();
    let mut listed: Vec<u32> = steps.iter().flat_map(|s| s.draws.clone()).collect();
    listed.sort_unstable();
    assert!(
        listed.iter().copied().eq(0..capture.table.draws.len() as u32),
        "{name}: each draw is in one step: {:#?}",
        capture.table.draws
    );
    let cost: f64 = steps.iter().map(|s| s.cost).sum();
    assert!((cost - capture.table.cost()).abs() <= cost * 1e-9, "{name}: {cost}");
    let (w, h) = capture.size;
    let mut before = vec![0u8; (w * h * 4) as usize];
    for (i, s) in steps.iter().enumerate() {
        let what = || format!("{name}, step {i}: {s:?}");
        let after = capture.replay_step(s).pixels;
        assert!(s.shown_by.is_none_or(|by| by as usize > i), "{}", what());
        assert!(
            s.shown_by.is_none() || after == before,
            "{} shows before its group",
            what()
        );
        // Edges between pixels are the CPU's to round.
        let b = s.bounds.unwrap_or_default();
        let b = [b[0] - 1.0, b[1] - 1.0, b[2] + 1.0, b[3] + 1.0];
        let counted = !s.draws.is_empty();
        for (at, _) in after
            .as_chunks::<4>()
            .0
            .iter()
            .zip(before.as_chunks::<4>().0)
            .enumerate()
            .filter(|(_, (a, b))| counted && a != b)
        {
            let (x, y) = ((at as u32 % w) as f32 + 0.5, (at as u32 / w) as f32 + 0.5);
            assert!(
                s.bounds.is_some() && x > b[0] && x < b[2] && y > b[1] && y < b[3],
                "{} changes ({x}, {y})",
                what()
            );
        }
        before = after;
    }
    assert!(
        before == capture.render().pixels,
        "{name}: the last step isn't the frame"
    );
}

/// Boxes seen in perspective: one leaning back with a shadow, a border and text, one in a clip and one that reaches
/// behind the eye.
const TURNED: &str = r#"<html><head><style>
    body { margin: 0; background: white; font-size: 14px; perspective: 200px }
    div { position: absolute }
    #card { left: 30px; top: 20px; width: 60px; height: 50px; background: teal; border: 2px solid navy;
            box-shadow: 0 2px 6px black; transform: rotateY(40deg) }
    #clip { left: 110px; top: 20px; width: 40px; height: 50px; overflow: hidden; perspective: 150px }
    #in { left: 10px; top: 5px; width: 60px; height: 30px; background: gold; transform: rotateX(30deg) }
    #near { left: 20px; top: 90px; width: 120px; height: 30px; background: rgba(200, 0, 0, 0.5);
            transform: translateZ(150px) rotateY(70deg) }
    </style></head><body><div id="card">card</div><div id="clip"><div id="in"></div></div><div id="near"></div>
    </body></html>"#;

#[test]
fn a_frames_steps_build_it_up_each_inside_its_bounds() {
    check_steps("stack", &stack());
    for scale in [1.0, 2.0] {
        let mut doc = Document::from_html("turned.html", TURNED);
        let viewport = Viewport {
            width: 180.0,
            height: 130.0,
            auto_height: false,
        };
        let capture = FrameCapture::next_frame(&mut doc, viewport, scale);
        assert!(capture.steps().len() >= 6, "{:#?}", capture.steps());
        check_steps("turned", &capture);
        let mut doc = Document::from_html("groups.html", GROUPS);
        let viewport = Viewport {
            width: 180.0,
            height: 130.0,
            auto_height: false,
        };
        let capture = FrameCapture::next_frame(&mut doc, viewport, scale);
        check_steps("groups", &capture);
        // The order is the page's: what's in a group, then the group, and what's over it after.
        let steps = capture.steps();
        let label = |s: &FrameStep| s.element.map_or("-", |e| &capture.page.elements[e as usize].label);
        let group = |s: &&FrameStep| {
            steps
                .iter()
                .any(|o| o.shown_by.is_some_and(|by| std::ptr::eq(*s, &steps[by as usize])))
        };
        let groups: Vec<_> = steps.iter().filter(group).map(label).collect();
        assert_eq!(groups, ["div#inner", "div#blurred"], "{steps:#?}");
        assert_eq!(steps.last().map(label), Some("div#over"));
    }
}

#[test]
fn a_step_player_draws_each_step_as_a_fresh_drawing_does_in_any_order() {
    for (name, page) in [("stack", STACK), ("groups", GROUPS)] {
        for scale in [1.0, 2.0] {
            let mut doc = Document::from_html("page.html", page);
            let viewport = Viewport {
                width: 170.0,
                height: 130.0,
                auto_height: false,
            };
            let capture = FrameCapture::next_frame(&mut doc, viewport, scale);
            let steps = capture.steps();
            let mut player = StepPlayer::new(&capture);
            let n = steps.len();
            // On, back, and about: 7 shares no factor with either page's count of steps.
            assert!(!n.is_multiple_of(7), "{n}");
            let order = (0..n).chain((0..n).rev()).chain((0..n).map(|i| i * 7 % n));
            for i in order {
                let s = &steps[i];
                let to = StepPlayer::through(&capture, Some(s));
                let list = capture.list_keeping(|c| c < to);
                let fresh = crate::paint::cpu::render(&list, &mut capture.page.list.glyphs.clone());
                let played = player.after(&capture, Some(s));
                assert!(
                    played.pixels == fresh.pixels,
                    "{name} at {scale}x: step {i} of {n} isn't as drawn afresh"
                );
            }
            let whole = player.after(&capture, steps.last());
            assert!(whole.pixels == capture.render().pixels, "{name} at {scale}x");
        }
    }
}
