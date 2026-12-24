//! Clip paths of basic shapes, covered exactly per pixel from their clip programs: what the CPU reference draws,
//! for each shape, through rotations, scales and skews, at high pixel ratios, and for parts combined by every
//! operation, inverted and faded.
//!
//! Without a GPU the tests say so and pass.

use std::sync::Arc;

use ruin::document::{Cmd, Document, RRect, Rect, Viewport};
use ruin::paint::vector::{FillRule, Transform};
use ruin::paint::{ClipOp, ClipPart, ClipPath, CutEdge, ExactShape};

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 420.0,
    height: 300.0,
    auto_height: false,
};

/// Each basic shape on a box, plain, turned, scaled unevenly and skewed, and on svg shapes in a viewport that
/// scales them (an `inset()` there is a rounded rectangle clip path).
const SHAPES: &str = r##"<html><head><style>
body { margin: 0; background: #f4f0e8 }
.b { position: absolute; width: 90px; height: 70px; background: linear-gradient(135deg, #c33, #36c) }
#e1 { left: 5px; top: 5px; clip-path: ellipse(42% 35% at 45% 55%) }
#e2 { left: 105px; top: 5px; clip-path: ellipse(30px 20px at 50% 50%); transform: rotate(33deg) }
#e3 { left: 205px; top: 5px; clip-path: ellipse(40px 25px); transform: skewX(20deg) scale(1.1, 0.8) }
#p1 { left: 305px; top: 5px;
    clip-path: polygon(50% 0, 61% 35%, 98% 35%, 68% 57%, 79% 91%, 50% 70%, 21% 91%, 32% 57%, 2% 35%, 39% 35%) }
#p2 { left: 5px; top: 105px; clip-path: polygon(evenodd, 0 0, 100% 0, 0 100%, 100% 100%, 50% 10%) }
#p3 { left: 105px; top: 105px; clip-path: polygon(10% 10%, 90% 20%, 70.3% 90.7%, 20.5% 80.25%);
    transform: rotate(-17deg) scale(1.2) }
#p4 { left: 205px; top: 105px; transform: translate(0.37px, 0.61px);
    clip-path: polygon(nonzero, 0 0, 100% 0, 0 100%, 100% 100%, 50% 10%) }
#tiny { left: 330px; top: 120px; width: 6px; height: 5px; clip-path: ellipse(2.3px 1.7px) }
#flat { left: 345px; top: 120px; clip-path: ellipse(0 20px) }
svg { position: absolute; left: 5px; top: 195px }
.r1 { clip-path: inset(3px round 5px 1px 8px 0) }
.r2 { clip-path: inset(2px 6px round 4px) }
.r3 { clip-path: circle(12px at 60% 40%) }
</style></head><body>
<div class="b" id="e1"></div><div class="b" id="e2"></div><div class="b" id="e3"></div><div class="b" id="p1"></div>
<div class="b" id="p2"></div><div class="b" id="p3"></div><div class="b" id="p4"></div>
<div class="b" id="tiny"></div><div class="b" id="flat"></div>
<svg width="400" height="100" viewBox="0 0 160 40">
    <rect class="r1" width="35" height="35" fill="#963"/>
    <rect class="r2" x="40" width="35" height="35" fill="#396" transform="rotate(15 57 17)"/>
    <rect class="r3" x="80" width="35" height="35" fill="#639" transform="matrix(1 0.3 -0.2 0.9 4 0)"/>
    <rect class="r1" x="120" width="35" height="35" fill="#c63" transform="scale(1 0.6)"/>
</svg>
</body></html>"##;

#[test]
fn basic_shape_clips_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = Document::from_html("exact-clips.html", SHAPES);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let exact = doc
        .frame(VIEW)
        .display_list
        .cmds
        .iter()
        .filter(|c| matches!(c, Cmd::PushClipPath(p) if p.parts.iter().all(|p| p.exact.is_some())))
        .count();
    assert!(exact >= 12, "{exact} exact clip paths");
    for scale in [1.0, 2.0, 3.0, 4.5] {
        compare("exact-clip-shapes", &mut doc, &mut gpu, VIEW, scale);
    }
}

/// What's in clip paths covered from their edges, each kind with the shader that draws it there: fills, borders,
/// text, a gradient, a big blur and a layer after it, next to the same outside them.
#[test]
fn filters_and_boxes_in_path_clips_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let inside =
        r##"<div class="f"></div><div class="g"></div><div class="blur"></div><div class="half"><p>Clip</p></div>"##;
    let html = format!(
        r##"<html><head><style>
        body {{ margin: 0; background: #f4f0e8 }}
        .c {{ position: absolute; top: 20px; width: 160px; height: 120px; transform: rotate(5deg) scale(1.1) }}
        #in {{ left: 20px; clip-path: path('M 0 0 L 160 10 Q 120 60 150 120 L 10 110 Q 40 50 0 0 Z') }}
        #out {{ left: 230px }}
        .c div {{ position: absolute }}
        .f {{ left: 5px; top: 5px; width: 60px; height: 40px; background: #c33; border: 3px solid #222; border-radius: 8px }}
        .g {{ left: 80px; top: 0; width: 80px; height: 50px; background: linear-gradient(#36c, #fc6) }}
        .blur {{ left: 20px; top: 40px; width: 100px; height: 60px; background: #193; filter: blur(12px) }}
        .half {{ left: 60px; top: 50px; width: 90px; height: 60px; background: #639; opacity: 0.6 }}
        p {{ margin: 4px; color: white; font-size: 24px }}
        </style></head><body><div class="c" id="in">{inside}</div><div class="c" id="out">{inside}</div></body></html>"##
    );
    let mut doc = Document::from_html("path-clip-shaders.html", &html);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for scale in [1.0, 2.0] {
        compare("path-clip-shaders", &mut doc, &mut gpu, VIEW, scale);
    }
}

fn rounded(x: f32, y: f32, w: f32, h: f32, radii: [f32; 4]) -> ExactShape {
    ExactShape::Rounded(RRect::new(Rect::new(x, y, w, h), radii))
}

fn part(shape: ExactShape, rule: FillRule, op: ClipOp, inverted: bool, alpha: f32) -> ClipPart {
    ClipPart {
        op,
        inverted,
        alpha,
        ..ClipPart::exact(shape, rule)
    }
}

/// Clip paths of several parts, as a Lottie layer's masks combine: each operation, inverted parts, faded parts,
/// and an empty one, through transforms that move, turn, mirror and skew them.
fn combined(transform: Transform) -> Vec<ClipPath> {
    let star: Arc<[[f32; 2]]> = Arc::from(vec![
        [50.0, 0.0],
        [61.0, 35.0],
        [98.0, 35.0],
        [68.0, 57.0],
        [79.0, 91.0],
        [50.0, 70.0],
        [21.0, 91.0],
        [32.0, 57.0],
        [2.0, 35.0],
        [39.0, 35.0],
    ]);
    let bow: Arc<[[f32; 2]]> = Arc::from(vec![[0.0, 0.0], [100.0, 0.0], [0.0, 100.0], [100.0, 100.0]]);
    let ellipse = |cx: f32, cy: f32, rx: f32, ry: f32| ExactShape::Ellipse {
        center: [cx, cy],
        radii: [rx, ry],
    };
    let parts: Vec<Vec<ClipPart>> = vec![
        vec![
            part(
                ellipse(50.0, 50.0, 45.0, 35.0),
                FillRule::NonZero,
                ClipOp::Union,
                false,
                1.0,
            ),
            part(
                ExactShape::Polygon(star.clone()),
                FillRule::NonZero,
                ClipOp::Subtract,
                false,
                1.0,
            ),
        ],
        vec![
            part(
                rounded(5.0, 5.0, 90.0, 90.0, [20.0, 4.0, 30.0, 0.0]),
                FillRule::NonZero,
                ClipOp::Union,
                false,
                1.0,
            ),
            part(
                ellipse(60.0, 40.0, 30.0, 40.0),
                FillRule::NonZero,
                ClipOp::Intersect,
                false,
                0.8,
            ),
        ],
        vec![
            part(
                ExactShape::Polygon(bow.clone()),
                FillRule::EvenOdd,
                ClipOp::Union,
                false,
                1.0,
            ),
            part(
                ellipse(50.0, 50.0, 30.0, 30.0),
                FillRule::NonZero,
                ClipOp::Difference,
                false,
                1.0,
            ),
        ],
        vec![
            part(
                ellipse(50.0, 50.0, 25.0, 40.0),
                FillRule::NonZero,
                ClipOp::Union,
                true,
                1.0,
            ),
            part(
                rounded(20.0, 20.0, 60.0, 60.0, [10.0; 4]),
                FillRule::NonZero,
                ClipOp::Intersect,
                false,
                1.0,
            ),
        ],
        vec![
            part(ExactShape::Polygon(star), FillRule::EvenOdd, ClipOp::Union, false, 0.6),
            part(
                ellipse(30.0, 30.0, 0.0, 10.0),
                FillRule::NonZero,
                ClipOp::Union,
                true,
                0.5,
            ),
            part(ExactShape::Polygon(bow), FillRule::NonZero, ClipOp::Subtract, true, 0.7),
        ],
        // Nothing with any area: covers nothing, inverted or not.
        vec![part(
            ellipse(30.0, 30.0, 0.0, 0.0),
            FillRule::NonZero,
            ClipOp::Union,
            true,
            1.0,
        )],
    ];
    parts
        .into_iter()
        .map(|parts| ClipPath {
            parts: parts.into(),
            transform,
        })
        .collect()
}

/// A page of boxes, each clipped by a clip path of one part, whose parts the test replaces.
fn boxes(n: usize) -> String {
    let mut html = String::from(
        "<html><head><style>body { margin: 0; background: #f4f0e8 }
        div { position: absolute; width: 120px; height: 120px; background: linear-gradient(45deg, #c33, #36c);
        clip-path: ellipse(10px 10px) }</style></head><body>",
    );
    for i in 0..n {
        html += &format!(
            "<div style='left: {}px; top: {}px'></div>",
            (i % 3) * 130 + 5,
            (i / 3) * 130 + 5
        );
    }
    html + "</body></html>"
}

#[test]
fn combined_exact_clip_parts_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let viewport = Viewport {
        width: 400.0,
        height: 270.0,
        auto_height: false,
    };
    let turned = |deg: f32, sx: f32, sy: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        [c * sx, s * sx, -s * sy, c * sy, 0.0, 0.0]
    };
    let transforms: [(&str, Transform); 4] = [
        ("moved", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
        ("mirrored", [-1.1, 0.0, 0.0, 0.9, 110.0, 0.0]),
        ("turned", turned(23.0, 1.0, 0.8)),
        ("skewed", [1.0, 0.1, 0.35, 0.95, -10.0, 2.0]),
    ];
    for (name, t) in transforms {
        let clips = combined(t);
        let mut doc = Document::from_html("combined-clips.html", &boxes(clips.len()));
        let mut list = doc.frame(viewport).display_list.clone();
        let mut next = clips.into_iter();
        for cmd in &mut list.cmds {
            if let Cmd::PushClipPath(c) = cmd {
                let mut clip = next.next().expect("a box for each clip");
                // Into the box's place: the box's clip path is in the page's pixels.
                let Some(ExactShape::Ellipse { center, .. }) = c.parts[0].exact else {
                    panic!("{name}: the box's ellipse");
                };
                let (x, y) = (center[0] - 60.0, center[1] - 60.0);
                clip.transform[4] += x;
                clip.transform[5] += y;
                *c = clip;
            }
        }
        assert!(next.next().is_none(), "{name}: every clip placed");
        for scale in [1.0, 2.0, 3.0] {
            let scaled = list.scaled(scale);
            let cpu = ruin::paint::cpu::render(&scaled, doc.engine_mut());
            let image = gpu
                .renderer
                .render_image(&gpu.device, &gpu.queue, &scaled, doc.engine_mut());
            check(&format!("exact-clip-parts-{name}"), &cpu, &image, scale);
        }
    }
}

/// Cuts, the clips that split 3D planes where they cross, on both renderers, through transforms that turn and skew
/// them, alone and combined: edges taking pixels by their centers, any pixel they touch, and antialiased.
#[test]
fn cut_clips_draw_what_the_cpu_draws() {
    let Some(mut gpu) = gpu() else { return };
    let viewport = Viewport {
        width: 400.0,
        height: 400.0,
        auto_height: false,
    };
    let cut = |points: &[[f32; 2]]| ExactShape::Cut {
        points: Arc::from(points.to_vec()),
        edges: 0,
    };
    let edged = |points: &[[f32; 2]], edges: u32| ExactShape::Cut {
        points: Arc::from(points.to_vec()),
        edges,
    };
    let wedge = [[0.0, 0.0], [120.0, 0.0], [0.0, 97.3]];
    let rest = [[120.0, 0.0], [120.0, 120.0], [0.0, 120.0], [0.0, 97.3]];
    let clips: Vec<Vec<ClipPart>> = vec![
        vec![part(cut(&wedge), FillRule::NonZero, ClipOp::Union, false, 1.0)],
        vec![part(cut(&rest), FillRule::NonZero, ClipOp::Union, false, 1.0)],
        vec![
            part(cut(&rest), FillRule::NonZero, ClipOp::Union, false, 1.0),
            part(
                cut(&[[10.3, -5.0], [130.0, 40.7], [-20.0, 110.2]]),
                FillRule::NonZero,
                ClipOp::Intersect,
                false,
                1.0,
            ),
        ],
        vec![part(
            cut(&[[60.0, 3.0], [117.0, 60.0], [60.0, 117.0], [3.0, 60.0]]),
            FillRule::NonZero,
            ClipOp::Union,
            true,
            1.0,
        )],
        vec![part(
            ExactShape::Cut {
                points: Arc::from(Vec::new()),
                edges: 0,
            },
            FillRule::NonZero,
            ClipOp::Union,
            false,
            1.0,
        )],
        // Along the diagonal, the wedge reaching into every pixel it touches, and the rest antialiased.
        vec![part(
            edged(&wedge, CutEdge::Grown.at(1)),
            FillRule::NonZero,
            ClipOp::Union,
            false,
            1.0,
        )],
        vec![part(
            edged(&rest, CutEdge::Smooth.at(3)),
            FillRule::NonZero,
            ClipOp::Union,
            false,
            1.0,
        )],
        // Every edge smooth, turned the other way round, and one grown.
        vec![part(
            edged(
                &[[3.0, 60.0], [60.0, 117.0], [117.0, 60.0], [60.0, 3.0]],
                CutEdge::Smooth.at(0) | CutEdge::Smooth.at(1) | CutEdge::Grown.at(2) | CutEdge::Smooth.at(3),
            ),
            FillRule::NonZero,
            ClipOp::Union,
            false,
            1.0,
        )],
    ];
    let turned = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        [c, s, -s, c, 0.0, 0.0]
    };
    let transforms: [(&str, Transform); 3] = [
        ("moved", [1.0, 0.0, 0.0, 1.0, 0.25, 0.5]),
        ("turned", turned(17.0)),
        ("skewed", [1.0, 0.1, 0.35, 0.95, -10.0, 2.0]),
    ];
    for (name, t) in transforms {
        let mut doc = Document::from_html("cut-clips.html", &boxes(clips.len()));
        let mut list = doc.frame(viewport).display_list.clone();
        let mut next = clips.iter();
        for cmd in &mut list.cmds {
            if let Cmd::PushClipPath(c) = cmd {
                let parts = next.next().expect("a box for each clip");
                let Some(ExactShape::Ellipse { center, .. }) = c.parts[0].exact else {
                    panic!("{name}: the box's ellipse");
                };
                let mut transform = t;
                transform[4] += center[0] - 60.0;
                transform[5] += center[1] - 60.0;
                *c = ClipPath {
                    parts: parts.clone().into(),
                    transform,
                };
            }
        }
        for scale in [1.0, 2.0, 3.0] {
            let scaled = list.scaled(scale);
            let cpu = ruin::paint::cpu::render(&scaled, doc.engine_mut());
            let image = gpu
                .renderer
                .render_image(&gpu.device, &gpu.queue, &scaled, doc.engine_mut());
            check(&format!("cut-clips-{name}"), &cpu, &image, scale);
        }
    }
}
