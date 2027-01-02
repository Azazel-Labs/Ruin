use super::*;
use crate::paint::filter::{self, FilterStep};

/// A one-second, 10 fps animation of a 100 by 100 composition.
fn anim(layers: &str) -> Animation {
    let text = format!(r##"{{"v":"5.7.0","fr":10,"ip":0,"op":10,"w":100,"h":100,"layers":[{layers}]}}"##);
    Animation::parse(&text).unwrap()
}

fn paths(a: &Animation, f: f32) -> Vec<Cmd> {
    let mut out = Vec::new();
    a.draw(f, &IDENTITY, &mut out);
    out
}

#[test]
fn easing_follows_the_curve() {
    assert_eq!(ease((0.0, 0.0), (1.0, 1.0), 0.3), 0.3);
    // Ease in and out: slow at the ends, half way at the middle.
    let e = |p| ease((0.42, 0.0), (0.58, 1.0), p);
    assert!(e(0.1) < 0.05);
    assert!((e(0.5) - 0.5).abs() < 1e-4);
    assert!(e(0.9) > 0.95);
    // A curve that overshoots.
    assert!(ease((0.3, 0.0), (0.7, 1.5), 0.8) > 1.0);
}

#[test]
fn keyframes_interpolate_and_hold() {
    let mut w = Warnings::default();
    let v = json::parse(
        r#"{"a":1,"k":[{"t":0,"s":[0,10],"o":{"x":0,"y":0},"i":{"x":1,"y":1}},
            {"t":10,"s":[100,20],"h":1},{"t":20,"s":[50,50]}]}"#,
    )
    .unwrap();
    let p = Prop::parse(&v, &mut w).unwrap();
    assert_eq!(p.get2(-5.0, [0.0; 2]), [0.0, 10.0]);
    assert_eq!(p.get2(5.0, [0.0; 2]), [50.0, 15.0]);
    assert_eq!(p.get2(15.0, [0.0; 2]), [100.0, 20.0]);
    assert_eq!(p.get2(25.0, [0.0; 2]), [50.0, 50.0]);
    // Older files give each key's end value.
    let v = json::parse(r#"{"a":1,"k":[{"t":0,"s":[0],"e":[10]},{"t":10}]}"#).unwrap();
    let p = Prop::parse(&v, &mut w).unwrap();
    assert_eq!(p.get(5.0, 0.0), 5.0);
    assert_eq!(p.get(50.0, 0.0), 10.0);
    // A motion path bends through its tangents.
    let v = json::parse(r#"{"a":1,"k":[{"t":0,"s":[0,0],"to":[0,50],"ti":[0,50]},{"t":10,"s":[100,0]}]}"#).unwrap();
    let p = Prop::parse(&v, &mut w).unwrap();
    let [x, y] = p.get2(5.0, [0.0; 2]);
    assert!((x - 50.0).abs() < 0.5 && y > 30.0, "{x} {y}");
}

#[test]
fn layers_draw_their_shapes_in_order() {
    let a = anim(
        r##"{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{"p":{"a":0,"k":[50,50]},"a":{"a":0,"k":[0,0]}},
            "shapes":[{"ty":"gr","it":[
                {"ty":"rc","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[20,10]},"r":{"a":0,"k":0}},
                {"ty":"st","c":{"a":0,"k":[0,0,1,1]},"o":{"a":0,"k":100},"w":{"a":0,"k":2},"lc":2,"lj":1},
                {"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":50},"r":1},
                {"ty":"tr","p":{"a":0,"k":[0,0]},"a":{"a":0,"k":[0,0]},"s":{"a":0,"k":[100,100]},
                 "r":{"a":0,"k":90},"o":{"a":0,"k":100}}]}]},
           {"ty":1,"ind":2,"ip":0,"op":5,"st":0,"ks":{},"sc":"#00ff00","sw":100,"sh":100}"##,
    );
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    // The solid is the bottom layer; then the fill, under the stroke that comes before it.
    assert_eq!(cmds.len(), 3);
    let Cmd::Path { brush, .. } = &cmds[0] else { panic!() };
    assert_eq!(*brush, Brush::Solid(Color::rgba(0.0, 1.0, 0.0, 1.0)));
    let Cmd::Path {
        brush,
        transform,
        style,
        ..
    } = &cmds[1]
    else {
        panic!()
    };
    assert_eq!(*brush, Brush::Solid(Color::rgba(1.0, 0.0, 0.0, 0.5)));
    assert!(matches!(style, PathStyle::Fill(FillRule::NonZero)));
    // Turned a quarter, about the layer's position.
    let [x, y] = vector::apply(transform, [10.0, 0.0]);
    assert!((x - 50.0).abs() < 1e-4 && (y - 60.0).abs() < 1e-4, "{x} {y}");
    let Cmd::Path { style, .. } = &cmds[2] else { panic!() };
    assert!(matches!(style, PathStyle::Stroke(s) if s.width == 2.0 && s.cap == LineCap::Round));
    // Past the solid's out point, only the shapes.
    assert_eq!(paths(&a, 6.0).len(), 2);
}

#[test]
fn masks_clip_their_layers() {
    let square = r#"{"a":0,"k":{"c":true,"v":[[10,10],[30,10],[30,30],[10,30]],
        "i":[[0,0],[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0],[0,0]]}}"#;
    let solid = |masks: &str| {
        format!(
            r##"{{"ty":1,"ind":1,"ip":0,"op":10,"st":0,"ks":{{}},"sc":"#ff0000","sw":100,"sh":100,
            "hasMask":true,"masksProperties":[{masks}]}}"##
        )
    };
    // One that adds: the square, and nothing else.
    let a = anim(&solid(&format!(
        r#"{{"mode":"a","pt":{square},"o":{{"a":0,"k":100}}}}"#
    )));
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    assert_eq!(cmds.len(), 3);
    let Cmd::PushClipPath(c) = &cmds[0] else {
        panic!("{:?}", cmds[0])
    };
    assert_eq!(c.parts.len(), 1);
    assert!(c.parts[0].is_plain());
    assert!(matches!(cmds[1], Cmd::Path { .. }) && cmds[2] == Cmd::PopClip);
    // One that subtracts, at half opacity, starts from the whole frame.
    let a = anim(&solid(&format!(r#"{{"mode":"s","pt":{square},"o":{{"a":0,"k":50}}}}"#)));
    let Cmd::PushClipPath(c) = &paths(&a, 0.0)[0] else {
        panic!()
    };
    assert_eq!(c.parts.len(), 2);
    assert!(c.parts[0].is_plain(), "the frame");
    assert_eq!((c.parts[1].op, c.parts[1].alpha), (ClipOp::Subtract, 0.5));
    // An inverted one that adds marks the frame, at no coverage, for how far it reaches.
    let a = anim(&solid(&format!(r#"{{"mode":"a","inv":true,"pt":{square}}}"#)));
    let Cmd::PushClipPath(c) = &paths(&a, 0.0)[0] else {
        panic!()
    };
    assert_eq!(c.parts.len(), 2);
    assert_eq!(c.parts[0].alpha, 0.0);
    assert!(c.parts[1].inverted);
    // Its coverage: inside the frame but outside the square.
    let m = crate::paint::cpu::clip_mask(c, [0, 0]);
    let at = |x: i32, y: i32| m.cov[((y - m.y) as usize) * m.w + (x - m.x) as usize];
    assert_eq!((at(20, 20), at(5, 5), at(50, 50)), (0.0, 1.0, 1.0));
    // Masks whose mode is none don't clip.
    let a = anim(&solid(&format!(r#"{{"mode":"n","pt":{square}}}"#)));
    assert_eq!(paths(&a, 0.0).len(), 1);
}

#[test]
fn track_mattes_mask_the_layer_below() {
    let a = anim(
        r##"{"ty":1,"ind":1,"td":1,"ip":0,"op":10,"st":0,"ks":{},"sc":"#ffffff","sw":50,"sh":50},
           {"ty":1,"ind":2,"tt":3,"ip":0,"op":10,"st":0,"ks":{},"sc":"#ff0000","sw":100,"sh":100},
           {"ty":1,"ind":3,"ip":0,"op":10,"st":0,"ks":{},"sc":"#00ff00","sw":100,"sh":100,"tt":2,"tp":1}"##,
    );
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    let kinds: Vec<&str> = cmds
        .iter()
        .map(|c| match c {
            Cmd::PushMask {
                luminance: true,
                inverted: false,
            } => "luma",
            Cmd::PushMask {
                luminance: false,
                inverted: true,
            } => "alpha inverted",
            Cmd::MaskContent => "content",
            Cmd::PopMask => "pop",
            Cmd::Path { .. } => "path",
            _ => "other",
        })
        .collect();
    // Bottom first: the green solid, inverted by the white one it names; then the red one, by the white one
    // above it, which isn't drawn on its own.
    assert_eq!(
        kinds,
        [
            "alpha inverted",
            "path",
            "content",
            "path",
            "pop",
            "luma",
            "path",
            "content",
            "path",
            "pop"
        ]
    );
}

#[test]
fn parents_precomps_and_trims() {
    let text = r#"{"fr":10,"ip":0,"op":20,"w":100,"h":100,
        "assets":[{"id":"inner","layers":[
            {"ty":4,"ind":1,"ip":0,"op":100,"st":0,"ks":{},
             "shapes":[{"ty":"el","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[10,10]}},
                       {"ty":"st","c":{"a":0,"k":[0,0,0,1]},"o":{"a":0,"k":100},"w":{"a":0,"k":1}},
                       {"ty":"tm","s":{"a":0,"k":0},"e":{"a":1,"k":[{"t":0,"s":[0]},{"t":10,"s":[100]}]},
                        "o":{"a":0,"k":0},"m":1}]}]}],
        "layers":[
            {"ty":3,"ind":1,"ip":0,"op":20,"st":0,"ks":{"p":{"a":0,"k":[30,40]}}},
            {"ty":0,"ind":2,"parent":1,"refId":"inner","ip":0,"op":20,"st":5,"ks":{"p":{"a":0,"k":[5,0]}},
             "w":100,"h":100},
            {"ty":4,"ind":3,"ip":0,"op":20,"st":0,"ks":{},"hasMask":true,"shapes":[]}]}"#;
    let a = Animation::parse(text).unwrap();
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    // The precomp starts at frame 5, so its trim is empty before then; its `w` and `h` clip it.
    let clipped = |f| {
        let cmds = paths(&a, f);
        assert!(matches!(cmds.first(), Some(Cmd::PushClipPath(_))) && matches!(cmds.last(), Some(Cmd::PopClip)));
        cmds[1..cmds.len() - 1].to_vec()
    };
    assert!(clipped(4.0).is_empty());
    let cmds = clipped(10.0);
    assert_eq!(cmds.len(), 1);
    let Cmd::Path { path, transform, .. } = &cmds[0] else {
        panic!()
    };
    // Its parent moves it, then its own position.
    assert_eq!([transform[4], transform[5]], [35.0, 40.0]);
    // Half the circle's length: from the top, clockwise round to the bottom.
    let mut lines = Polylines::default();
    vector::flatten(path, &IDENTITY, &IDENTITY, &mut lines);
    let len = polylines_length(&lines, 0..lines.len());
    assert!((len - std::f32::consts::PI * 5.0).abs() < 0.2, "{len}");
    let last = *lines.get(lines.len() - 1).0.last().unwrap();
    assert!(last[0].abs() < 0.01 && (last[1] - 5.0).abs() < 0.01, "{last:?}");
    assert!(clipped(19.0).len() == 1);
}

/// Trims of shapes flattened before, by this animation or another, cut the same paths as fresh ones: a
/// spinning, trimmed arc drawn twice over with one scratch, frame by frame, against each frame drawn alone.
#[test]
fn trims_of_shapes_flattened_before_are_fresh() {
    let a = anim(
        r#"{"ty":4,"ind":1,"ip":0,"op":10,"st":0,
            "ks":{"p":{"a":0,"k":[50,50]},"r":{"a":1,"k":[{"t":0,"s":[0]},{"t":10,"s":[360]}]}},
            "shapes":[{"ty":"el","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[40,40]}},
                      {"ty":"rc","p":{"a":0,"k":[0,0]},"s":{"a":1,"k":[{"t":0,"s":[10,10]},{"t":10,"s":[30,20]}]},
                       "r":{"a":0,"k":2}},
                      {"ty":"st","c":{"a":0,"k":[0,0,0,1]},"o":{"a":0,"k":100},"w":{"a":0,"k":3}},
                      {"ty":"tm","s":{"a":1,"k":[{"t":0,"s":[0]},{"t":10,"s":[60]}]},"e":{"a":0,"k":75},
                       "o":{"a":0,"k":0},"m":1}]}"#,
    );
    let mut scratch = Scratch::default();
    let mut trimmed = 0;
    for pass in 0..2 {
        for i in 0..40 {
            let f = i as f32 / 4.0;
            let s = 1.0 + pass as f32 * 3.0;
            let to_page = [s, 0.0, 0.0, s, 10.0 * pass as f32, 0.0];
            let mut again = Vec::new();
            a.draw_with(f, &to_page, &mut again, &mut scratch);
            let mut fresh = Vec::new();
            a.draw_with(f, &to_page, &mut fresh, &mut Scratch::default());
            assert_eq!(again, fresh, "pass {pass}, frame {f}");
            trimmed += fresh.iter().filter(|c| matches!(c, Cmd::Path { .. })).count();
        }
    }
    assert!(trimmed >= 80, "{trimmed}");
}

/// A frame that draws a path just as the last frame did keeps the last frame's path, so the lists holding
/// them compare it by identity; it still draws what the frame drawn alone does. A spinning arc whose trim
/// holds still: only its transform changes from frame to frame.
#[test]
fn unchanged_paths_are_last_frames() {
    let a = anim(
        r#"{"ty":4,"ind":1,"ip":0,"op":10,"st":0,
            "ks":{"p":{"a":0,"k":[50,50]},"r":{"a":1,"k":[{"t":0,"s":[0]},{"t":10,"s":[360]}]}},
            "shapes":[{"ty":"el","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[40,40]}},
                      {"ty":"st","c":{"a":0,"k":[0,0,0,1]},"o":{"a":0,"k":100},"w":{"a":0,"k":3}},
                      {"ty":"tm","s":{"a":1,"k":[{"t":0,"s":[0]},{"t":4,"s":[30]},{"t":10,"s":[30]}]},
                       "e":{"a":0,"k":75},"o":{"a":0,"k":0},"m":1}]}"#,
    );
    let path_of = |cmds: &[Cmd]| {
        cmds.iter()
            .find_map(|c| match c {
                Cmd::Path { path, .. } => Some(Arc::clone(path)),
                _ => None,
            })
            .expect("a path")
    };
    let mut scratch = Scratch::default();
    let mut last: Option<(Vec<Cmd>, f32)> = None;
    let mut kept = 0;
    for i in 0..10 {
        let f = i as f32;
        let to_page = [1.0, 0.0, 0.0, 1.0, 5.0, 0.0];
        let mut again = Vec::new();
        a.draw_with(f, &to_page, &mut again, &mut scratch);
        let mut fresh = Vec::new();
        a.draw_with(f, &to_page, &mut fresh, &mut Scratch::default());
        assert_eq!(again, fresh, "frame {f}");
        if let Some((was, wf)) = &last {
            let (p, q) = (path_of(&again), path_of(was));
            // From frame 4 on, the trim holds: the same path, drawn again.
            assert_eq!(Arc::ptr_eq(&p, &q), *wf >= 4.0, "frame {f}");
            kept += usize::from(Arc::ptr_eq(&p, &q));
        }
        last = Some((again, f));
    }
    assert_eq!(kept, 5);
}

/// Copies of an animation, drawn at the same frame and size with one scratch, draw what each draws alone,
/// moved into place: masks, gradients and trims, at frames and sizes that come round again.
#[test]
fn copies_draw_as_alone() {
    let a = anim(
        r#"{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"hasMask":true,
            "masksProperties":[{"mode":"s","inv":false,"o":{"a":0,"k":100},
              "pt":{"a":0,"k":{"c":true,"i":[[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0]],"v":[[0,0],[60,0],[0,60]]}}}],
            "ks":{"p":{"a":0,"k":[50,50]},"r":{"a":1,"k":[{"t":0,"s":[0]},{"t":10,"s":[360]}]}},
            "shapes":[{"ty":"el","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[40,40]}},
                      {"ty":"gf","o":{"a":0,"k":100},"r":1,"t":1,"s":{"a":0,"k":[-20,0]},"e":{"a":0,"k":[20,0]},
                       "g":{"p":2,"k":{"a":0,"k":[0,1,0,0, 1,0,0,1]}}},
                      {"ty":"st","c":{"a":0,"k":[0,0,0,1]},"o":{"a":0,"k":100},"w":{"a":0,"k":3}},
                      {"ty":"tm","s":{"a":1,"k":[{"t":0,"s":[0]},{"t":10,"s":[60]}]},"e":{"a":0,"k":75},
                       "o":{"a":0,"k":0},"m":1}]}"#,
    );
    let b = Animation::parse(&format!(
        r##"{{"v":"5.7.0","fr":10,"ip":0,"op":10,"w":100,"h":100,"layers":[{}]}}"##,
        r#"{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{},
            "shapes":[{"ty":"rc","p":{"a":0,"k":[50,50]},"s":{"a":0,"k":[30,30]},"r":{"a":0,"k":0}},
                      {"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":100}}]}"#
    ))
    .unwrap();
    let mut scratch = Scratch::default();
    let mut drew = 0;
    for f in [0.0, 2.5, 2.5, 7.0, 0.0] {
        for copy in 0..6 {
            let s = if copy % 3 == 2 { 0.5 } else { 1.5 };
            let to_page = [s, 0.0, 0.0, s, 37.25 * copy as f32, -11.5 * copy as f32];
            for anim in [&a, &b] {
                let mut shared = Vec::new();
                anim.draw_with(f, &to_page, &mut shared, &mut scratch);
                let mut alone = Vec::new();
                anim.draw_with(f, &to_page, &mut alone, &mut Scratch::default());
                assert_eq!(shared, alone, "frame {f}, copy {copy}");
                drew += alone.len();
            }
        }
    }
    assert!(drew > 100, "{drew}");
    // The gradient moves with its shape: it's where it is when drawn at the origin, then moved.
    let mut at = |x: f32| {
        let mut out = Vec::new();
        a.draw_with(1.0, &[1.0, 0.0, 0.0, 1.0, x, 0.0], &mut out, &mut scratch);
        out.into_iter()
            .find_map(|c| match c {
                Cmd::Path {
                    brush: Brush::Gradient(g),
                    transform,
                    ..
                } => Some((g.to_unit_through(&transform).unwrap(), transform)),
                _ => None,
            })
            .unwrap()
    };
    let ((u0, t0), (u1, t1)) = (at(0.0), at(25.0));
    let p = [3.0, 4.0];
    let (q0, q1) = (vector::apply(&t0, p), vector::apply(&t1, p));
    assert!((q1[0] - q0[0] - 25.0).abs() < 1e-4);
    let (g0, g1) = (vector::apply(&u0, q0), vector::apply(&u1, q1));
    assert!(
        (g0[0] - g1[0]).abs() < 1e-5 && (g0[1] - g1[1]).abs() < 1e-5,
        "{g0:?} {g1:?}"
    );
}

#[test]
fn gradients_take_color_and_alpha_stops() {
    let a = anim(
        r#"{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{},"shapes":[
            {"ty":"rc","p":{"a":0,"k":[50,50]},"s":{"a":0,"k":[100,100]},"r":{"a":0,"k":0}},
            {"ty":"gf","o":{"a":0,"k":100},"r":1,"t":1,"s":{"a":0,"k":[0,0]},"e":{"a":0,"k":[100,0]},
             "g":{"p":2,"k":{"a":0,"k":[0,1,0,0, 1,0,0,1, 0,1, 0.5,0]}}}]}"#,
    );
    let cmds = paths(&a, 0.0);
    let Cmd::Path {
        brush: Brush::Gradient(g),
        ..
    } = &cmds[0]
    else {
        panic!("{cmds:?}")
    };
    assert_eq!(g.stops.len(), 3);
    assert_eq!(g.stops[1].offset, 0.5);
    assert_eq!(g.stops[1].color.a, 0.0);
    assert_eq!(g.stops[2].color.a, 0.0);
    assert!((g.t([25.0, 7.0]) - 0.25).abs() < 1e-5);
}

#[test]
fn frames_loop_or_hold() {
    let a = anim("");
    assert_eq!(a.duration(), 1.0);
    assert!((a.frame_at(0.25, Repeat::Loop) - 2.5).abs() < 1e-5);
    assert!((a.frame_at(1.25, Repeat::Loop) - 2.5).abs() < 1e-4);
    assert!(a.frame_at(3.0, Repeat::Once) < 10.0 && a.frame_at(3.0, Repeat::Once) > 9.99);
    assert!(Animation::parse("{}").is_err());
    assert!(Animation::parse("[").is_err());
}

/// A repeater draws its copies of the shapes and paints before it, each stepped on by its transform and faded
/// from its start opacity to its end, the first on top unless later copies go above.
#[test]
fn repeaters_copy_what_comes_before() {
    let layer = |m: u8, count: &str| {
        anim(&format!(
            r#"{{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{{"p":{{"a":0,"k":[50,50]}}}},
                "shapes":[{{"ty":"gr","it":[
                    {{"ty":"rc","p":{{"a":0,"k":[0,0]}},"s":{{"a":0,"k":[4,4]}},"r":{{"a":0,"k":0}}}},
                    {{"ty":"fl","c":{{"a":0,"k":[1,0,0,1]}},"o":{{"a":0,"k":100}},"r":1}},
                    {{"ty":"rp","c":{count},"o":{{"a":0,"k":1}},"m":{m},
                     "tr":{{"p":{{"a":0,"k":[10,0]}},"a":{{"a":0,"k":[0,0]}},"s":{{"a":0,"k":[100,100]}},
                           "r":{{"a":0,"k":0}},"so":{{"a":0,"k":100}},"eo":{{"a":0,"k":40}}}}}},
                    {{"ty":"tr","p":{{"a":0,"k":[0,5]}},"a":{{"a":0,"k":[0,0]}},"s":{{"a":0,"k":[100,100]}},
                     "r":{{"a":0,"k":0}},"o":{{"a":0,"k":100}}}}]}}]}}"#
        ))
    };
    let drawn = |a: &Animation, f: f32| {
        paths(a, f)
            .iter()
            .map(|c| {
                let Cmd::Path { transform, brush, .. } = c else {
                    panic!()
                };
                let Brush::Solid(c) = brush else { panic!() };
                (transform[4], transform[5], (c.a * 100.0).round())
            })
            .collect::<Vec<_>>()
    };
    let a = layer(1, r#"{"a":0,"k":3}"#);
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    // Copies 0, 1 and 2, moved on one step to start with; copy 0 on top, so drawn last.
    assert_eq!(
        drawn(&a, 0.0),
        [(80.0, 55.0, 40.0), (70.0, 55.0, 60.0), (60.0, 55.0, 80.0)]
    );
    let a = layer(2, r#"{"a":0,"k":3}"#);
    assert_eq!(
        drawn(&a, 0.0),
        [(60.0, 55.0, 80.0), (70.0, 55.0, 60.0), (80.0, 55.0, 40.0)]
    );
    // No copies draw nothing; the count drops its fraction.
    let a = layer(1, r#"{"a":1,"k":[{"t":0,"s":[0]},{"t":9,"s":[4.5]}]}"#);
    assert!(drawn(&a, 0.0).is_empty());
    assert_eq!(drawn(&a, 5.0).len(), 2);
    // Frames drawn with kept memory, as the count changes, draw what a fresh one does.
    let mut scratch = Scratch::default();
    for f in 0..10 {
        let mut again = Vec::new();
        a.draw_with(f as f32, &IDENTITY, &mut again, &mut scratch);
        assert_eq!(again, paths(&a, f as f32), "frame {f}");
    }
}

/// Star and polygon points round by their roundness, and a star's count that isn't whole draws part of a point.
#[test]
fn stars_round_and_draw_part_points() {
    let star = |sy: u8, pt: f32, round: f32| {
        let a = anim(&format!(
            r#"{{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{{}},
                "shapes":[{{"ty":"sr","sy":{sy},"pt":{{"a":0,"k":{pt}}},"p":{{"a":0,"k":[50,50]}},
                    "r":{{"a":0,"k":0}},"or":{{"a":0,"k":40}},"ir":{{"a":0,"k":20}},
                    "os":{{"a":0,"k":{round}}},"is":{{"a":0,"k":{round}}}}},
                  {{"ty":"fl","c":{{"a":0,"k":[1,0,0,1]}},"o":{{"a":0,"k":100}}}}]}}"#
        ));
        assert!(a.warnings.is_empty(), "{:?}", a.warnings);
        let cmds = paths(&a, 0.0);
        let [Cmd::Path { path, .. }] = &cmds[..] else { panic!() };
        let segs = path.segs().to_vec();
        let curves = segs.iter().filter(|s| matches!(s, Seg::Cubic(..))).count();
        let ends: Vec<Point> = segs
            .iter()
            .filter_map(|s| match *s {
                Seg::Move(p) | Seg::Line(p) | Seg::Cubic(_, _, p) => Some(p),
                _ => None,
            })
            .collect();
        (curves, ends)
    };
    // Sharp: a five-point star's ten corners, from the top, and back.
    let (curves, ends) = star(1, 5.0, 0.0);
    assert_eq!((curves, ends.len()), (0, 11));
    assert_eq!(ends[0], [50.0, 10.0]);
    // Rounded: every side curves, the corners where they were.
    let (curves, ends) = star(1, 5.0, 50.0);
    assert_eq!((curves, ends.len()), (10, 11));
    assert_eq!(ends[0], [50.0, 10.0]);
    let (curves, _) = star(2, 6.0, 30.0);
    assert_eq!(curves, 6);
    // Four and a half points: five, the first only half way out and turned back to share the top with the last.
    let (_, ends) = star(1, 4.5, 0.0);
    assert_eq!(ends.len(), 11);
    let r = |p: Point| (p[0] - 50.0).hypot(p[1] - 50.0);
    assert!((r(ends[0]) - 30.0).abs() < 1e-3, "{:?}", ends[0]);
    assert!((r(ends[2]) - 40.0).abs() < 1e-3);
    // A polygon's count drops its fraction.
    let (_, ends) = star(2, 6.7, 0.0);
    assert_eq!(ends.len(), 7);
}

/// The path of the one shape `a` draws at frame `f`, as its segments.
fn segs_at(a: &Animation, f: f32) -> Vec<Seg> {
    let cmds = paths(a, f);
    let [Cmd::Path { path, .. }] = &cmds[..] else {
        panic!("{cmds:?}")
    };
    path.segs().to_vec()
}

/// A layer at the origin of one group of `items`, filled.
fn shapes(items: &str) -> Animation {
    let a = anim(&format!(
        r#"{{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{{}},
            "shapes":[{{"ty":"gr","it":[{items},{{"ty":"fl","c":{{"a":0,"k":[1,0,0,1]}},"o":{{"a":0,"k":100}}}}]}}]}}"#
    ));
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    a
}

/// Round corners cut a path's sharp corners back along both sides and curve through them; a sharp rectangle
/// becomes a rounded one, an ellipse stays as it is, and under a unit nothing changes.
#[test]
fn round_corners_cut_sharp_corners() {
    let triangle = r#"{"ty":"sh","ks":{"a":0,"k":{"c":true,"v":[[0,0],[40,0],[0,30]],
        "i":[[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0]]}}}"#;
    let a = shapes(&format!(
        r#"{triangle},{{"ty":"rd","r":{{"a":1,"k":[{{"t":0,"s":[0.5]}},{{"t":9,"s":[9.5]}}]}}}}"#
    ));
    // Under a unit, the corners stay.
    let sharp = segs_at(&a, 0.0);
    assert!(!sharp.iter().any(|s| matches!(s, Seg::Cubic(..))), "{sharp:?}");
    // Each of the three corners curves, starting and ending on its sides, no further than the radius along.
    let segs = segs_at(&a, 5.0);
    let r = 0.5 + 9.0 * 5.0 / 9.0;
    let curves: Vec<_> = segs
        .iter()
        .filter_map(|s| match *s {
            Seg::Cubic(_, _, p) => Some(p),
            _ => None,
        })
        .collect();
    assert_eq!(curves.len(), 3, "{segs:?}");
    let Seg::Move(start) = segs[0] else { panic!() };
    // The first corner, at the origin, ends on the top side, the radius along.
    assert!((start[0] - r).abs() < 1e-3 && start[1].abs() < 1e-3, "{start:?}");
    for p in curves {
        let on_side = p[1].abs() < 1e-3 || p[0].abs() < 1e-3 || (p[0] / 40.0 + p[1] / 30.0 - 1.0).abs() < 1e-3;
        assert!(on_side, "{p:?}");
    }
    // Frames drawn with kept memory, as the radius changes, draw what a fresh one does.
    let mut scratch = Scratch::default();
    for f in 0..10 {
        let mut again = Vec::new();
        a.draw_with(f as f32, &IDENTITY, &mut again, &mut scratch);
        assert_eq!(again, paths(&a, f as f32), "frame {f}");
    }
    // A sharp rectangle is drawn rounded, its corners as round as the radius allows across its height.
    let a = shapes(
        r#"{"ty":"rc","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[40,20]},"r":{"a":0,"k":0}},
           {"ty":"rd","r":{"a":0,"k":30}}"#,
    );
    let segs = segs_at(&a, 0.0);
    assert_eq!(segs[0], Seg::Move([20.0, 0.0]));
    assert_eq!(segs.iter().filter(|s| matches!(s, Seg::Cubic(..))).count(), 4);
    // An ellipse is round already.
    let ellipse = r#"{"ty":"el","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[40,20]}}"#;
    let plain = segs_at(&shapes(ellipse), 0.0);
    assert_eq!(
        segs_at(&shapes(&format!(r#"{ellipse},{{"ty":"rd","r":{{"a":0,"k":5}}}}"#)), 0.0),
        plain
    );
}

/// The smallest and largest of the points (ends and control points) of `segs`.
fn bounds(segs: &[Seg]) -> ([f32; 2], [f32; 2]) {
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    let mut grow = |p: [f32; 2]| {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    };
    for s in segs {
        match *s {
            Seg::Move(p) | Seg::Line(p) => grow(p),
            Seg::Quad(c, p) => [c, p].into_iter().for_each(&mut grow),
            Seg::Cubic(c1, c2, p) => [c1, c2, p].into_iter().for_each(&mut grow),
            Seg::Close => {}
        }
    }
    (lo, hi)
}

/// Frames drawn with kept memory draw what fresh ones do.
fn same_kept(a: &Animation) {
    let mut scratch = Scratch::default();
    for f in 0..10 {
        let mut again = Vec::new();
        a.draw_with(f as f32, &IDENTITY, &mut again, &mut scratch);
        assert_eq!(again, paths(a, f as f32), "frame {f}");
    }
}

const SQUARE: &str = r#"{"ty":"rc","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[40,40]},"r":{"a":0,"k":0}}"#;

/// Offset paths move each side out (or in) by the offset, the corners mitered, rounded or beveled; an ellipse
/// grows its radii.
#[test]
fn offset_paths_grow_and_shrink() {
    let grow = shapes(&format!(
        r#"{SQUARE},{{"ty":"op","a":{{"a":1,"k":[{{"t":0,"s":[0]}},{{"t":9,"s":[9]}}]}},"lj":1,"ml":{{"a":0,"k":4}}}}"#
    ));
    let (lo, hi) = bounds(&segs_at(&grow, 5.0));
    assert!(
        (lo[0] + 25.0).abs() < 1e-3 && (hi[1] - 25.0).abs() < 1e-3,
        "{lo:?} {hi:?}"
    );
    same_kept(&grow);
    for lj in [2, 3] {
        let shrink = shapes(&format!(r#"{SQUARE},{{"ty":"op","a":{{"a":0,"k":-5}},"lj":{lj}}}"#));
        let (lo, hi) = bounds(&segs_at(&shrink, 0.0));
        assert!(
            (lo[0] + 15.0).abs() < 1e-3 && (hi[1] - 15.0).abs() < 1e-3,
            "{lj}: {lo:?} {hi:?}"
        );
    }
    // Round joins curve around the corners grown past.
    let round = segs_at(
        &shapes(&format!(r#"{SQUARE},{{"ty":"op","a":{{"a":0,"k":5}},"lj":2}}"#)),
        0.0,
    );
    assert!(round.iter().any(|s| matches!(s, Seg::Cubic(..))), "{round:?}");
    let ellipse = |s: f32, op: &str| {
        segs_at(
            &shapes(&format!(
                r#"{{"ty":"el","p":{{"a":0,"k":[0,0]}},"s":{{"a":0,"k":[{s},20]}}}}{op}"#
            )),
            0.0,
        )
    };
    let grown = ellipse(40.0, r#",{"ty":"op","a":{"a":0,"k":5},"lj":1}"#);
    let (lo, hi) = bounds(&grown);
    assert!(
        (lo[0] + 25.0).abs() < 1e-3 && (hi[1] - 15.0).abs() < 1e-3,
        "{lo:?} {hi:?}"
    );
}

/// Pucker and bloat pull a path's points toward its center and push its control points away, or the reverse.
#[test]
fn pucker_and_bloat_move_points_and_handles() {
    let a = shapes(&format!(
        r#"{SQUARE},{{"ty":"pb","a":{{"a":1,"k":[{{"t":0,"s":[-50]}},{{"t":9,"s":[50]}}]}}}}"#
    ));
    let segs = segs_at(&a, 9.0);
    let Seg::Move(start) = segs[0] else { panic!("{segs:?}") };
    // Halfway to the center, with handles half as far out again.
    assert!(
        (start[0].abs() - 10.0).abs() < 1e-3 && (start[1].abs() - 10.0).abs() < 1e-3,
        "{start:?}"
    );
    let (lo, hi) = bounds(&segs);
    assert!(
        (lo[0] + 30.0).abs() < 1e-3 && (hi[0] - 30.0).abs() < 1e-3,
        "{lo:?} {hi:?}"
    );
    // Puckered, the points go out and the handles in.
    let Seg::Move(start) = segs_at(&a, 0.0)[0] else {
        panic!()
    };
    assert!((start[0].abs() - 30.0).abs() < 1e-3, "{start:?}");
    same_kept(&a);
}

/// Zig-zags put ridges along each segment, out to either side in turn by the amplitude; none at all is no change.
#[test]
fn zig_zags_ridge_along_paths() {
    let line = r#"{"ty":"sh","ks":{"a":0,"k":{"c":false,"v":[[-40,0],[40,0]],"i":[[0,0],[0,0]],"o":[[0,0],[0,0]]}}}"#;
    let zz = |s: &str, pt: u8| {
        shapes(&format!(
            r#"{line},{{"ty":"zz","s":{s},"r":{{"a":0,"k":4}},"pt":{{"a":0,"k":{pt}}}}}"#
        ))
    };
    let a = zz(r#"{"a":1,"k":[{"t":0,"s":[0]},{"t":9,"s":[9]}]}"#, 1);
    assert_eq!(segs_at(&a, 0.0), segs_at(&shapes(line), 0.0));
    let segs = segs_at(&a, 5.0);
    let (lo, hi) = bounds(&segs);
    assert!(
        (lo[1] + 5.0).abs() < 1e-3 && (hi[1] - 5.0).abs() < 1e-3,
        "{lo:?} {hi:?}"
    );
    assert!(
        segs.len() > 4 && !segs.iter().any(|s| matches!(s, Seg::Cubic(..))),
        "{segs:?}"
    );
    same_kept(&a);
    let smooth = segs_at(&zz(r#"{"a":0,"k":5}"#, 2), 0.0);
    assert!(smooth.iter().any(|s| matches!(s, Seg::Cubic(..))), "{smooth:?}");
}

/// Mask expansion moves a mask's outline out (or in, when negative) by its amount, whichever way the path runs.
#[test]
fn masks_expand_either_way() {
    for v in ["[10,10],[30,10],[30,30],[10,30]", "[10,10],[10,30],[30,30],[30,10]"] {
        let a = anim(&format!(
            r##"{{"ty":1,"ind":1,"ip":0,"op":10,"st":0,"ks":{{}},"sc":"#ff0000","sw":100,"sh":100,"hasMask":true,
            "masksProperties":[{{"mode":"a","x":{{"a":1,"k":[{{"t":0,"s":[-9]}},{{"t":9,"s":[9]}}]}},"pt":{{"a":0,
            "k":{{"c":true,"v":[{v}],"i":[[0,0],[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0],[0,0]]}}}}}}]}}"##
        ));
        assert!(a.warnings.is_empty(), "{:?}", a.warnings);
        for (f, edge) in [(0.0, 19.0), (5.0, 9.0), (9.0, 1.0)] {
            let Cmd::PushClipPath(c) = &paths(&a, f)[0] else {
                panic!()
            };
            let (lo, hi) = bounds(c.parts[0].path.segs());
            assert!(
                (lo[0] - edge).abs() < 1e-3 && (hi[1] - (40.0 - edge)).abs() < 1e-3,
                "{v} {f}: {lo:?} {hi:?}"
            );
        }
        same_kept(&a);
    }
}

/// Expressions a player can run without a script engine are recognized from their text, Bodymovin's helpers and
/// all; others aren't.
#[test]
fn expressions_recognized_by_their_text() {
    let parse = |s: &str| Expr::parse(s, 30.0);
    assert_eq!(
        parse("var $bm_rt;\n$bm_rt = loopOut('cycle');"),
        Some(Expr::Loop {
            out: true,
            mode: LoopMode::Cycle,
            n: 0
        })
    );
    assert_eq!(
        parse(r#"loopIn("pingpong", 2)"#),
        Some(Expr::Loop {
            out: false,
            mode: LoopMode::PingPong,
            n: 2
        })
    );
    assert_eq!(
        parse("$bm_rt = $bm_mul(time, 90);"),
        Some(Expr::Time { k: 3.0, c: 0.0 })
    );
    assert_eq!(parse("90 * time + 10"), Some(Expr::Time { k: 3.0, c: 10.0 }));
    assert_eq!(
        parse("wiggle(3, 20)"),
        Some(Expr::Wiggle {
            freq: 0.1,
            amp: 20.0,
            octaves: 1,
            amp_mult: 0.5
        })
    );
    for other in [
        "thisComp.layer('a').transform.position",
        "loopOut('cycle'); x()",
        "loopOut('sideways')",
        "time * x",
    ] {
        assert_eq!(parse(other), None, "{other}");
    }
}

/// Loops repeat a property's keyframes past their end or before their start: cycling, ping-ponging, going on by
/// the change each time round, or on at the speed they ended at.
#[test]
fn expression_loops_repeat_keyframes() {
    let prop = |keys: &str, x: &str| {
        let mut w = Warnings::default();
        let v = json::parse(&format!(r#"{{"a":1,"k":{keys},"x":"{x}"}}"#)).unwrap();
        let p = Prop::parse(&v, &mut w).unwrap();
        assert!(w.list.is_empty(), "{:?}", w.list);
        p
    };
    let out = r#"[{"t":0,"s":[0]},{"t":10,"s":[90]}]"#;
    for (mode, at12) in [
        ("cycle", 18.0),
        ("pingpong", 72.0),
        ("offset", 108.0),
        ("continue", 108.0),
    ] {
        let p = prop(out, &format!("loopOut('{mode}')"));
        assert!((p.get(12.0, 0.0) - at12).abs() < 1e-2, "{mode}: {}", p.get(12.0, 0.0));
        assert_eq!(p.get(5.0, 0.0), 45.0, "{mode}");
    }
    let before = r#"[{"t":10,"s":[0]},{"t":20,"s":[90]}]"#;
    for (mode, at8) in [
        ("cycle", 72.0),
        ("pingpong", 18.0),
        ("offset", -18.0),
        ("continue", -18.0),
    ] {
        let p = prop(before, &format!("loopIn('{mode}')"));
        assert!((p.get(8.0, 0.0) - at8).abs() < 1e-2, "{mode}: {}", p.get(8.0, 0.0));
    }
    // The last two keyframes only.
    let p = prop(
        r#"[{"t":0,"s":[50]},{"t":10,"s":[0]},{"t":20,"s":[90]}]"#,
        "loopOut('cycle', 1)",
    );
    assert!((p.get(22.0, 0.0) - 18.0).abs() < 1e-2);
    // Time, in seconds at the file's rate; a wiggle about the keyframes, the same at the same frame.
    let mut w = Warnings::default();
    let v = json::parse(r#"{"a":0,"k":5,"x":"time * 120"}"#).unwrap();
    assert_eq!(Prop::parse(&v, &mut w).unwrap().get(30.0, 0.0), 60.0);
    let wiggle = prop(out, "wiggle(2, 10)");
    let values: Vec<f32> = (0..60).map(|f| wiggle.get(f as f32 + 10.5, 0.0)).collect();
    assert!(values.iter().all(|v| (v - 90.0).abs() <= 15.0), "{values:?}");
    assert!(values.iter().any(|v| (v - 90.0).abs() > 1.0), "{values:?}");
    assert_eq!(wiggle.get(20.5, 0.0), values[10]);
    // What isn't recognized is said, and the keyframes play.
    let v = json::parse(r#"{"a":1,"k":[{"t":0,"s":[0]},{"t":10,"s":[90]}],"x":"value * 2"}"#).unwrap();
    assert_eq!(Prop::parse(&v, &mut w).unwrap().get(5.0, 0.0), 45.0);
    assert_eq!(w.list.len(), 1);
}

/// A path's keyframes loop too, and a looping property repaints as a fresh frame does.
#[test]
fn looped_paths_repeat() {
    let a = shapes(
        r#"{"ty":"sh","ks":{"a":1,"x":"loopOut('pingpong')","k":[
            {"t":0,"s":[{"c":true,"v":[[0,0],[10,0],[0,10]],"i":[[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0]]}]},
            {"t":4,"s":[{"c":true,"v":[[0,0],[30,0],[0,30]],"i":[[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0]]}]}]}}"#,
    );
    assert_eq!(segs_at(&a, 6.0), segs_at(&a, 2.0));
    assert_eq!(segs_at(&a, 9.0), segs_at(&a, 1.0));
    same_kept(&a);
}

/// Image layers draw their asset through the layer's transform at its opacity: embedded in the file as base64,
/// or a file the host loads, which a kept frame then draws too.
#[test]
fn image_layers_draw_their_assets() {
    const PNG: &str =
        "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR42mP4z8DwH4QZYAwAR8oH+Rq28akAAAAASUVORK5CYII=";
    let file = |asset: &str| {
        Animation::parse(&format!(
            r#"{{"fr":10,"ip":0,"op":10,"w":100,"h":100,"assets":[{{"id":"a","w":20,"h":10,{asset}}}],
            "layers":[{{"ty":2,"ind":1,"refId":"a","ip":0,"op":10,"st":0,
            "ks":{{"p":{{"a":0,"k":[30,40]}},"o":{{"a":0,"k":50}}}}}}]}}"#
        ))
        .unwrap()
    };
    let a = file(&format!(r#""e":1,"u":"","p":"data:image/png;base64,{PNG}""#));
    assert!(a.warnings.is_empty() && a.image_files().is_empty(), "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    let [
        Cmd::PushTransform(t),
        Cmd::Image {
            image,
            region,
            tint,
            tile,
            ..
        },
        Cmd::PopTransform,
    ] = &cmds[..]
    else {
        panic!("{cmds:?}")
    };
    assert_eq!(
        ([t[4], t[5]], image.size(), *region),
        ([30.0, 40.0], (2, 2), [0, 0, 2, 2])
    );
    assert_eq!((tint[3], tile.size), (128, [20.0, 10.0]));
    // A file that isn't base64, or isn't an image, is said.
    assert_eq!(file(r#""e":1,"p":"data:image/png;base64,@@""#).warnings.len(), 1);
    assert_eq!(file(r#""e":1,"p":"data:image/png;base64,AAAA""#).warnings.len(), 1);
    // A file beside the animation draws nothing until it's set.
    let mut a = file(r#""e":0,"u":"images/","p":"a.png""#);
    assert_eq!(a.image_files(), ["images/a.png"]);
    let mut scratch = Scratch::default();
    let mut before = Vec::new();
    a.draw_with(0.0, &IDENTITY, &mut before, &mut scratch);
    assert!(before.is_empty());
    let red = crate::image::Image::from_rgba8(1, 1, vec![255, 0, 0, 255]).unwrap();
    a.set_image("images/a.png", Arc::new(red));
    assert!(a.image_files().is_empty());
    let mut after = Vec::new();
    a.draw_with(0.0, &IDENTITY, &mut after, &mut scratch);
    assert_eq!(after, paths(&a, 0.0));
    assert_eq!(after.len(), 3);
}

/// A solid layer scaled twice over, with `effects`.
fn with_effects(effects: &str, masks: &str) -> Animation {
    anim(&format!(
        r##"{{"ty":1,"ind":1,"ip":0,"op":10,"st":0,"ks":{{"s":{{"a":0,"k":[200,200]}}}},"sc":"#ff0000","sw":20,
        "sh":20,"hasMask":true,"masksProperties":[{masks}],"ef":[{effects}]}}"##
    ))
}

/// An effect's parameter list.
fn params(values: &[&str]) -> String {
    let v: Vec<String> = values
        .iter()
        .map(|v| format!(r#"{{"ty":0,"v":{{"a":0,"k":{v}}}}}"#))
        .collect();
    v.join(",")
}

/// Blurs, drop shadows, fills and tints run over their layer as filter steps, in order and scaled as the layer is
/// drawn; those that never change anything are left out, and turned-off effects and expression controls draw
/// nothing.
#[test]
fn effects_filter_their_layer() {
    let blur = r#"{"ty":29,"ef":[{"ty":0,"v":{"a":1,"k":[{"t":0,"s":[0]},{"t":9,"s":[10]}]}}]}"#;
    let shadow = format!(
        r#"{{"ty":25,"ef":[{}]}}"#,
        params(&["[0,0,1,1]", "255", "90", "5", "10"])
    );
    let off = r#"{"ty":29,"en":0,"ef":[{"ty":0,"v":{"a":0,"k":50}}]}"#;
    let slider = r#"{"ty":5,"ef":[{"ty":0,"v":{"a":0,"k":3}}]}"#;
    let a = with_effects(&format!("{blur},{shadow},{off},{slider}"), "");
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let steps = |f: f32| {
        let cmds = paths(&a, f);
        let [Cmd::PushFilter(steps), Cmd::Path { .. }, Cmd::PopFilter] = &cmds[..] else {
            panic!("{cmds:?}")
        };
        steps.to_vec()
    };
    let shadow = |s: &FilterStep| {
        let FilterStep::Shadow { offset, sigma, color } = *s else {
            return false;
        };
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        near(offset[0], 10.0) && near(offset[1], 0.0) && near(sigma, 6.0) && color == Color::rgba(0.0, 0.0, 1.0, 1.0)
    };
    // A blur animated from nothing keeps its step, drawing as many commands each frame.
    let first = steps(0.0);
    assert!(
        matches!(&first[..], [FilterStep::Blur(0.0), s] if shadow(s)),
        "{first:?}"
    );
    let [FilterStep::Blur(sigma), s] = steps(9.0)[..] else {
        panic!()
    };
    assert!((sigma - 6.0).abs() < 1e-4 && shadow(&s), "{sigma}");
    same_kept(&a);
    // A fill turns everything one color, at its opacity; a tint maps black and white to its two colors.
    let fill = format!(
        r#"{{"ty":21,"ef":[{}]}}"#,
        params(&["0", "0", "[0,1,0,1]", "0", "0", "0", "0.5"])
    );
    let tint = format!(
        r#"{{"ty":20,"ef":[{}]}}"#,
        params(&["[0,0,0.5,1]", "[1,1,0.5,1]", "100"])
    );
    let a = with_effects(&format!("{fill},{tint}"), "");
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    let Cmd::PushFilter(steps) = &cmds[0] else {
        panic!("{cmds:?}")
    };
    let [FilterStep::Matrix(fill), FilterStep::Matrix(tint)] = steps[..] else {
        panic!("{steps:?}")
    };
    assert_eq!(filter::apply_matrix(&fill, [1.0, 0.0, 0.0, 1.0]), [0.0, 0.5, 0.0, 0.5]);
    let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
    assert!(near(
        filter::apply_matrix(&tint, [0.0, 0.0, 0.0, 1.0]),
        [0.0, 0.0, 0.5, 1.0]
    ));
    assert!(near(
        filter::apply_matrix(&tint, [1.0, 1.0, 1.0, 1.0]),
        [1.0, 1.0, 0.5, 1.0]
    ));
    // What isn't drawn is said.
    let levels = r#"{"ty":24,"ef":[]}"#;
    let one_way = r#"{"ty":29,"ef":[{"ty":0,"v":{"a":0,"k":5}},{"ty":7,"v":{"a":0,"k":2}}]}"#;
    assert_eq!(with_effects(&format!("{levels},{one_way}"), "").warnings.len(), 2);
}

/// A tritone maps black, middle gray and white to its dark, midtone and bright colors by luminance, straight
/// between them, mixing back as much of the color as it was as its blend says; one that mixes all of it back
/// changes nothing and is left out.
#[test]
fn tritones_map_luminance_to_three_colors() {
    let tritone = |blend: &str| {
        format!(
            r#"{{"ty":23,"ef":[{}]}}"#,
            params(&["[1,1,0,1]", "[1,0,0,1]", "[0,0,1,1]", blend])
        )
    };
    let a = with_effects(&tritone("25"), "");
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    let Cmd::PushFilter(steps) = &cmds[0] else {
        panic!("{cmds:?}")
    };
    let [
        FilterStep::Tritone {
            dark,
            midtone,
            bright,
            blend,
        },
    ] = steps[..]
    else {
        panic!("{steps:?}")
    };
    assert_eq!(
        (dark, midtone, bright, blend),
        (
            Color::rgba(0.0, 0.0, 1.0, 1.0),
            Color::rgba(1.0, 0.0, 0.0, 1.0),
            Color::rgba(1.0, 1.0, 0.0, 1.0),
            0.25
        )
    );
    let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
    let tone = |c: [f32; 4]| filter::apply_tritone(dark, midtone, bright, 0.0, c);
    assert!(near(tone([0.0, 0.0, 0.0, 1.0]), [0.0, 0.0, 1.0, 1.0]));
    assert!(near(tone([0.5, 0.5, 0.5, 1.0]), [1.0, 0.0, 0.0, 1.0]));
    assert!(near(tone([1.0, 1.0, 1.0, 1.0]), [1.0, 1.0, 0.0, 1.0]));
    // A quarter gray is halfway from dark to midtone; premultiplied, its alpha kept.
    assert!(near(tone([0.125, 0.125, 0.125, 0.5]), [0.25, 0.0, 0.25, 0.5]));
    // The blend mixes the color back in.
    assert!(near(
        filter::apply_tritone(dark, midtone, bright, 0.25, [1.0, 1.0, 1.0, 1.0]),
        [1.0, 1.0, 0.25, 1.0]
    ));
    let a = with_effects(&tritone("100"), "");
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    assert!(matches!(&paths(&a, 0.0)[..], [Cmd::Path { .. }]));
}

/// A stroke effect masks its layer by a stroke along the masks it names, trimmed, in place of the masks; a
/// layer under a colored stroke turns that color.
#[test]
fn stroke_effects_mask_by_their_masks() {
    let mask = r#"{"mode":"a","pt":{"a":0,"k":{"c":false,"v":[[0,0],[10,0]],"i":[[0,0],[0,0]],"o":[[0,0],[0,0]]}}}"#;
    let stroke = |which: &str, color: &str| {
        format!(
            r#"{{"ty":22,"ef":[{},{{"ty":0,"v":{{"a":1,"k":[{{"t":0,"s":[0]}},{{"t":9,"s":[100]}}]}}}}]}}"#,
            params(&[which, "0", "0", color, "3", "0", "1", "0"])
        )
    };
    let a = with_effects(&stroke("1", "[1,1,1,1]"), mask);
    assert_eq!(a.warnings.len(), 1, "{:?}", a.warnings);
    let cmds = paths(&a, 9.0);
    let [
        Cmd::PushMask {
            luminance: false,
            inverted: false,
        },
        Cmd::Path {
            path,
            transform,
            style: PathStyle::Stroke(s),
            ..
        },
        Cmd::MaskContent,
        Cmd::Path { .. },
        Cmd::PopMask,
    ] = &cmds[..]
    else {
        panic!("{cmds:?}")
    };
    assert_eq!(
        (s.width, s.cap, s.join, transform[0]),
        (6.0, LineCap::Round, LineJoin::Round, 2.0)
    );
    assert_eq!(bounds(path.segs()), ([0.0, 0.0], [10.0, 0.0]));
    // Half way through, half the mask.
    let Cmd::Path { path, .. } = &paths(&a, 4.5)[1] else {
        panic!()
    };
    let (_, hi) = bounds(path.segs());
    assert!((hi[0] - 5.0).abs() < 0.1, "{hi:?}");
    same_kept(&a);
    // A mask it doesn't have leaves the layer's masks; a color recolors the layer.
    let cmds = paths(&with_effects(&stroke("2", "[0,0,1,1]"), mask), 9.0);
    assert!(
        matches!(
            &cmds[..],
            [
                Cmd::PushClipPath(_),
                Cmd::PushFilter(_),
                Cmd::Path { .. },
                Cmd::PopFilter,
                Cmd::PopClip
            ]
        ),
        "{cmds:?}"
    );
}

/// A file of one text layer showing `doc` (more of a text document's JSON) in a font of glyphs `A`, 60 wide, and
/// a space, 20 wide.
fn with_text(doc: &str, more: &str) -> Animation {
    let text = format!(
        r##"{{"v":"5.7.0","fr":10,"ip":0,"op":10,"w":100,"h":100,
            "fonts":{{"list":[{{"fName":"F","fFamily":"Fam","fStyle":"Regular","ascent":70}}]}},
            "chars":[{{"ch":"A","size":100,"style":"Regular","w":60,"fFamily":"Fam","data":{{"shapes":[{{"ty":"gr",
                "it":[{{"ty":"sh","ks":{{"a":0,"k":{{"c":true,"v":[[0,-70],[50,-70],[50,0],[0,0]],
                    "i":[[0,0],[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0],[0,0]]}}}}}}]}}]}}}},
                {{"ch":" ","size":100,"style":"Regular","w":20,"fFamily":"Fam","data":{{}}}}],
            "layers":[{{"ty":5,"ind":1,"ip":0,"op":10,"st":0,"ks":{{}},
                "t":{{"d":{{"k":[{{"t":0,"s":{{"s":10,"f":"F","fc":[1,0,0],"lh":12,{doc}}}}}]}},"p":{{}}{more}}}}}]}}"##
    );
    Animation::parse(&text).unwrap()
}

/// Where each command draws its path: its transform's scale and translation, and whether it strokes.
fn placed(a: &Animation) -> Vec<(f32, f32, f32, bool)> {
    paths(a, 0.0)
        .iter()
        .map(|c| match c {
            Cmd::Path {
                transform: t, style, ..
            } => {
                let r = |x: f32| (x * 1e4).round() / 1e4;
                (r(t[0]), r(t[4]), r(t[5]), matches!(style, PathStyle::Stroke(_)))
            }
            c => panic!("{c:?}"),
        })
        .collect()
}

#[test]
fn text_layers_set_their_glyphs() {
    // A line, a space's advance, and a new line at the line height; at size 10, a tenth of the glyphs' size.
    let a = with_text(r#""t":"A A\rA""#, "");
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    assert_eq!(
        placed(&a),
        [(0.1, 0.0, 0.0, false), (0.1, 8.0, 0.0, false), (0.1, 0.0, 12.0, false)]
    );
    // Tracking adds to each advance; lines aligned right end at the origin.
    let a = with_text(r#""t":"AA","tr":100,"j":1"#, "");
    assert_eq!(placed(&a), [(0.1, -14.0, 0.0, false), (0.1, -7.0, 0.0, false)]);
    // A box wraps at a space and drops the first baseline by the font's ascent; centered lines share its room.
    let a = with_text(r#""t":"A A","sz":[10,40],"ps":[5,5],"j":2"#, "");
    assert_eq!(placed(&a), [(0.1, 7.0, 12.0, false), (0.1, 7.0, 24.0, false)]);
    // A stroke is drawn over the fill unless the file says otherwise, and small capitals are smaller.
    let a = with_text(r#""t":"a","ca":2,"sc":[0,0,1],"sw":2,"of":false"#, "");
    assert_eq!(placed(&a), [(0.07, 0.0, 0.0, true), (0.07, 0.0, 0.0, false)]);
    // What isn't drawn is named.
    let a = with_text(r#""t":"AB""#, r#","a":[{"s":{"rn":1},"a":{"sk":{"a":0,"k":5}}}]"#);
    assert_eq!(
        a.warnings,
        [
            "randomized text selectors are drawn in order",
            "text animators' skews aren't drawn",
            "characters their font has no glyph for aren't drawn"
        ]
    );
    // An animator moves, turns and scales the glyphs it selects: here the second half, by index, turned a
    // quarter about their origin and doubled.
    let a = with_text(
        r#""t":"AA""#,
        r#","a":[{"s":{"a":{"a":0,"k":100},"r":2,"s":{"a":0,"k":1},"e":{"a":0,"k":2}},
            "a":{"p":{"a":0,"k":[3,4]},"r":{"a":0,"k":90},"s":{"a":0,"k":[200,200]}}}]"#,
    );
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    let Cmd::Path { transform: t, .. } = &cmds[1] else {
        panic!()
    };
    let r = |x: f32| (x * 1e4).round() / 1e4;
    assert_eq!(t.map(r), [0.0, 0.2, -0.2, 0.0, 9.0, 4.0]);
}

/// Text in a font the file carries no glyphs for, `text` set in the engine's Inter at size 100.
fn in_engine_font(text: &str) -> Vec<(f32, f32, f32, bool)> {
    let mut a = Animation::parse(&format!(
        r#"{{"v":"5.7.0","fr":10,"ip":0,"op":10,"w":100,"h":100,
            "fonts":{{"list":[{{"fName":"F","fFamily":"Inter","fStyle":"Regular","ascent":70}}]}},
            "layers":[{{"ty":5,"ind":1,"ip":0,"op":10,"st":0,"ks":{{}},
                "t":{{"d":{{"k":[{{"t":0,"s":{{"s":100,"f":"F","fc":[1,0,0],"lh":120,"t":"{text}"}}}}]}},"p":{{}}}}}}]}}"#
    ))
    .unwrap();
    a.set_fonts(&mut crate::text::TextEngine::new());
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    placed(&a)
}

#[test]
fn text_in_engine_fonts_is_shaped() {
    // Each line is shaped as one run, so a pair the font kerns sits closer than the same letters apart.
    let x = |text: &str| in_engine_font(text)[1].1;
    assert!(x("AV") < x("AH"), "{} {}", x("AV"), x("AH"));
    assert!(x("To") < x("Th"), "{} {}", x("To"), x("Th"));
    // A line break starts a new run on the next line.
    let lines = in_engine_font(r"AV\rAV");
    assert_eq!(lines.len(), 4);
    assert_eq!((lines[2].1, lines[2].2), (0.0, 120.0));
    assert_eq!(lines[3].1, lines[1].1);
}

#[test]
fn feathered_masks_blur_their_clip() {
    let a = anim(
        r##"{"ty":1,"ind":1,"ip":0,"op":10,"st":0,"ks":{},"sw":100,"sh":100,"sc":"#ff0000",
            "masksProperties":[{"mode":"a","pt":{"a":0,"k":{"c":true,"v":[[10,10],[90,10],[90,90]],
                "i":[[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0]]}},"o":{"a":0,"k":100},"f":{"a":0,"k":[8,4]}}]}"##,
    );
    assert_eq!(
        a.warnings,
        ["masks feathered differently across and down are feathered by the larger"]
    );
    let cmds = paths(&a, 0.0);
    let kinds: Vec<&str> = cmds
        .iter()
        .map(|c| match c {
            Cmd::PushMask { .. } => "mask",
            Cmd::PushFilter(steps) => {
                assert_eq!(**steps, [FilterStep::Blur(4.0)]);
                "filter"
            }
            Cmd::PushClipPath(_) => "clip",
            Cmd::Path { .. } => "path",
            Cmd::PopClip => "/clip",
            Cmd::PopFilter => "/filter",
            Cmd::MaskContent => "content",
            Cmd::PopMask => "/mask",
            c => panic!("{c:?}"),
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "mask", "filter", "clip", "path", "/clip", "/filter", "content", "path", "/mask"
        ]
    );
}

/// A shape layer whose group holds a square and a circle over its corner, then merge paths in `mode`, then
/// `paints`, the group moved by (10, 10).
fn merged(mode: u8, paints: &str) -> Animation {
    anim(&format!(
        r#"{{"ty":4,"ind":1,"ip":0,"op":10,"st":0,"ks":{{}},"shapes":[{{"ty":"gr","it":[
        {{"ty":"rc","p":{{"a":0,"k":[30,30]}},"s":{{"a":0,"k":[60,60]}},"r":{{"a":0,"k":0}}}},
        {{"ty":"el","p":{{"a":0,"k":[60,60]}},"s":{{"a":0,"k":[40,40]}}}},
        {{"ty":"mm","mm":{mode}}},{paints},
        {{"ty":"tr","p":{{"a":0,"k":[10,10]}},"a":{{"a":0,"k":[0,0]}},"s":{{"a":0,"k":[100,100]}},"r":{{"a":0,"k":0}},
        "o":{{"a":0,"k":100}}}}]}}]}}"#
    ))
}

/// Merge paths combine the shapes before them in their group, and a fill after covers what that makes: the
/// first's area with each next's added, taken away, kept where both are, or kept where one is but not both. A
/// merge that merges as they are changes nothing, and strokes of merged shapes follow their outlines, as said.
#[test]
fn merge_paths_combine_the_shapes_a_fill_covers() {
    let fill = r#"{"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":100}}"#;
    // Inside the square only, inside both (its corner), inside the circle only, outside both.
    let points = [(20, 20), (65, 65), (78, 78), (5, 95)];
    let covered = |mode: u8| -> Vec<bool> {
        let a = merged(mode, fill);
        assert!(a.warnings.is_empty(), "{:?}", a.warnings);
        let cmds = paths(&a, 0.0);
        let [Cmd::PushClipPath(c), Cmd::Path { path, transform, .. }, Cmd::PopClip] = &cmds[..] else {
            panic!("{cmds:?}")
        };
        // The rectangle filled reaches past the shapes.
        let r = vector::bounds(transform, path_box(path));
        assert!(r[0] < 10.0 && r[1] < 10.0 && r[2] > 90.0 && r[3] > 90.0, "{r:?}");
        let m = crate::paint::cpu::clip_mask(c, [0, 0]);
        // The mask is placed from the clip's translation, here whole pixels.
        let [dx, dy] = [c.transform[4] as i32, c.transform[5] as i32];
        let at = |(x, y): (i32, i32)| {
            let (x, y) = (x - dx - m.x, y - dy - m.y);
            x >= 0 && y >= 0 && (x as usize) < m.w && (y as usize) < m.h && m.cov[y as usize * m.w + x as usize] > 0.5
        };
        points.map(at).to_vec()
    };
    assert_eq!(covered(2), [true, true, true, false], "add");
    assert_eq!(covered(3), [true, false, false, false], "subtract");
    assert_eq!(covered(4), [false, true, false, false], "intersect");
    assert_eq!(covered(5), [true, false, true, false], "exclude");
    // Merged as they are: the fill covers both paths, as one.
    let a = merged(1, fill);
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    assert!(matches!(&paths(&a, 0.0)[..], [Cmd::Path { .. }]));
    // A stroke after draws along both shapes' outlines, and says so.
    let stroke = r#"{"ty":"st","c":{"a":0,"k":[0,0,1,1]},"o":{"a":0,"k":100},"w":{"a":0,"k":2},"lc":1,"lj":1}"#;
    let a = merged(3, &format!("{stroke},{fill}"));
    assert_eq!(a.warnings.len(), 1, "{:?}", a.warnings);
    let cmds = paths(&a, 0.0);
    assert!(
        matches!(
            &cmds[..],
            [
                Cmd::PushClipPath(_),
                Cmd::Path { .. },
                Cmd::PopClip,
                Cmd::Path {
                    style: PathStyle::Stroke(_),
                    ..
                }
            ]
        ),
        "{cmds:?}"
    );
}

/// The box around a path's points: x0, y0, x1, y1.
fn path_box(path: &Path) -> [f32; 4] {
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for s in path.segs() {
        if let Seg::Move(p) | Seg::Line(p) = *s {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
    }
    b
}
