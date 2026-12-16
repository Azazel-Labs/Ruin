//! Edges under a 2D transform that scales, turns or skews are antialiased over about one device pixel, as an
//! untransformed edge is: not spread over several when it's scaled up, nor cut hard when it's scaled down. A box,
//! a rounded box, a border, a rounded `overflow` clip and a `clip-path` circle are each drawn under scale(2),
//! scale(0.5), a turn and a scale, a skew and an uneven scale, on the CPU reference and on the GPU; each pixel's
//! coverage is held to the shape's exact area in that pixel (sampled 16 by 16), and every partly covered pixel to
//! lie within a pixel's reach of the edge. The transforms change in place, so the GPU's patched frames are what's
//! measured, against a fresh CPU frame each time.
//!
//! Without a GPU the tests say so and pass.

use sprig_document::{Damage, Document, Image, Viewport};

use crate::common::*;

/// The page's size, and the shape's center in it (its transform's origin): off the pixel grid, so edges that
/// stay straight across cut pixels too.
const SIZE: f32 = 200.0;
const CENTER: [f32; 2] = [100.3, 100.6];
/// The shape's untransformed width and height.
const W: f32 = 40.0;
const H: f32 = 30.0;
/// Corner radius, border width and the clip circle's radius.
const RADIUS: f32 = 10.0;
const BORDER: f32 = 5.0;
const CIRCLE: f32 = 14.0;

/// The transforms, as CSS and as the matrix [a, b, c, d] taking (x, y) to (a x + c y, b x + d y).
fn transforms() -> Vec<(&'static str, [f32; 4])> {
    let (s, c) = 30f32.to_radians().sin_cos();
    let skew = 20f32.to_radians().tan();
    vec![
        ("scale(2)", [2.0, 0.0, 0.0, 2.0]),
        ("scale(0.5)", [0.5, 0.0, 0.0, 0.5]),
        ("rotate(30deg) scale(1.5)", [1.5 * c, 1.5 * s, -1.5 * s, 1.5 * c]),
        ("skewX(20deg)", [1.0, 0.0, skew, 1.0]),
        ("scale(2, 0.75) rotate(-15deg)", {
            let (s, c) = (-15f32).to_radians().sin_cos();
            [2.0 * c, 0.75 * s, -2.0 * s, 0.75 * c]
        }),
    ]
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Box,
    Rounded,
    Border,
    Clip,
    ClipPath,
}

impl Shape {
    fn html(self) -> String {
        let (l, t) = (CENTER[0] - W / 2.0, CENTER[1] - H / 2.0);
        let base = format!("position:absolute;left:{l}px;top:{t}px;width:{W}px;height:{H}px;box-sizing:border-box");
        let (style, inner) = match self {
            Shape::Box => ("background:#000".to_string(), ""),
            Shape::Rounded => (format!("background:#000;border-radius:{RADIUS}px"), ""),
            Shape::Border => (format!("border:{BORDER}px solid #000"), ""),
            Shape::Clip => (
                format!("overflow:hidden;border-radius:{RADIUS}px"),
                "<div style='position:absolute;left:-20px;top:-20px;width:80px;height:70px;background:#000'></div>",
            ),
            Shape::ClipPath => (format!("background:#000;clip-path:circle({CIRCLE}px)"), ""),
        };
        format!(
            "<html><head><style>html,body{{margin:0;background:#fff}}#s{{{base};{style}}}</style></head>\
             <body><div id='s'>{inner}</div></body></html>"
        )
    }

    /// Signed distance (negative inside) from local point p, relative to the shape's center, to its edge.
    fn distance(self, p: [f32; 2]) -> f32 {
        let rounded = |hw: f32, hh: f32, r: f32| {
            let qx = p[0].abs() - hw + r;
            let qy = p[1].abs() - hh + r;
            let out = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
            out + qx.max(qy).min(0.0) - r
        };
        match self {
            Shape::Box => rounded(W / 2.0, H / 2.0, 0.0),
            Shape::Rounded | Shape::Clip => rounded(W / 2.0, H / 2.0, RADIUS),
            Shape::Border => {
                let outer = rounded(W / 2.0, H / 2.0, 0.0);
                let inner = rounded(W / 2.0 - BORDER, H / 2.0 - BORDER, 0.0);
                outer.max(-inner)
            }
            Shape::ClipPath => (p[0] * p[0] + p[1] * p[1]).sqrt() - CIRCLE,
        }
    }

    /// Its sharp corners, relative to its center: the approximation every renderer makes there (the nearest edge,
    /// taken as straight) isn't what's measured here.
    fn corners(self) -> Vec<[f32; 2]> {
        let quad = |hw: f32, hh: f32| vec![[-hw, -hh], [hw, -hh], [hw, hh], [-hw, hh]];
        match self {
            Shape::Box => quad(W / 2.0, H / 2.0),
            Shape::Border => [quad(W / 2.0, H / 2.0), quad(W / 2.0 - BORDER, H / 2.0 - BORDER)].concat(),
            _ => Vec::new(),
        }
    }
}

/// How a transform's device pixels map back to the shape's local coordinates, about its center.
struct Map {
    fwd: [f32; 4],
    inv: [f32; 4],
}

impl Map {
    fn new(m: [f32; 4]) -> Map {
        let det = m[0] * m[3] - m[1] * m[2];
        Map {
            fwd: m,
            inv: [m[3] / det, -m[1] / det, -m[2] / det, m[0] / det],
        }
    }

    fn local(&self, d: [f32; 2]) -> [f32; 2] {
        let (x, y) = (d[0] - CENTER[0], d[1] - CENTER[1]);
        let i = &self.inv;
        [i[0] * x + i[2] * y, i[1] * x + i[3] * y]
    }

    fn device(&self, l: [f32; 2]) -> [f32; 2] {
        let m = &self.fwd;
        [
            m[0] * l[0] + m[2] * l[1] + CENTER[0],
            m[1] * l[0] + m[3] * l[1] + CENTER[1],
        ]
    }
}

/// How far device point d is from the shape's edge, in device pixels (negative inside): its local distance over
/// how fast that distance changes across the device there.
fn device_distance(shape: Shape, map: &Map, d: [f32; 2]) -> f32 {
    let f = |x: f32, y: f32| shape.distance(map.local([x, y]));
    let h = 0.01;
    let gx = (f(d[0] + h, d[1]) - f(d[0] - h, d[1])) / (2.0 * h);
    let gy = (f(d[0], d[1] + h) - f(d[0], d[1] - h)) / (2.0 * h);
    f(d[0], d[1]) / (gx * gx + gy * gy).sqrt().max(1e-6)
}

/// The shape's exact share of pixel (x, y), sampled 16 by 16.
fn exact(shape: Shape, map: &Map, x: u32, y: u32) -> f32 {
    const N: u32 = 16;
    let mut inside = 0;
    for j in 0..N {
        for i in 0..N {
            let d = [
                x as f32 + (i as f32 + 0.5) / N as f32,
                y as f32 + (j as f32 + 0.5) / N as f32,
            ];
            if shape.distance(map.local(d)) <= 0.0 {
                inside += 1;
            }
        }
    }
    inside as f32 / (N * N) as f32
}

/// How far the drawing strays: the most a pixel's coverage is off its exact share, and the furthest from the edge
/// (in device pixels) a partly covered pixel's center is.
#[derive(Debug, Default)]
struct Strays {
    error: f32,
    reach: f32,
}

fn measure(shape: Shape, map: &Map, image: &Image) -> Strays {
    let corners: Vec<[f32; 2]> = shape.corners().into_iter().map(|c| map.device(c)).collect();
    let mut s = Strays::default();
    for y in 0..image.height {
        for x in 0..image.width {
            let center = [x as f32 + 0.5, y as f32 + 0.5];
            if corners.iter().any(|c| (c[0] - center[0]).hypot(c[1] - center[1]) < 1.5) {
                continue;
            }
            // Black on white: coverage is how far red is from white.
            let i = ((y * image.width + x) * 4) as usize;
            let cov = 1.0 - f32::from(image.pixels[i]) / 255.0;
            s.error = s.error.max((cov - exact(shape, map, x, y)).abs());
            if cov > 0.02 && cov < 0.98 {
                s.reach = s.reach.max(device_distance(shape, map, center).abs());
            }
        }
    }
    s
}

/// A half-edge-on pixel (a straight edge through its corner at 45 degrees) is partly covered 0.707 px from the
/// edge; the slack covers the 8-bit rounding of an almost empty or almost full pixel.
const REACH: f32 = 0.75;
/// Exact for straight edges (the edge cuts the pixel's square as a trapezoid); the slack covers the 16 by 16
/// sampling, a rounded corner's curve within a pixel and the circle's first-order distance. Distances scaled
/// wrongly were 0.09 off under a skew alone, 0.38 under scale(2).
const ERROR: f32 = 0.05;

#[test]
fn transformed_edges_are_one_device_pixel_soft_on_cpu_and_gpu() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: SIZE,
        height: SIZE,
        auto_height: false,
    };
    let mut failures = Vec::new();
    for shape in [Shape::Box, Shape::Rounded, Shape::Border, Shape::Clip, Shape::ClipPath] {
        let mut doc = Document::from_html("transformed-edges.html", &shape.html());
        doc.update(vp);
        let s = doc.element_by_id("s").unwrap();
        let mut list = doc.current().unwrap().display_list.clone();
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        for (css, m) in transforms() {
            doc.set_attr(s, "style", Some(&format!("transform:{css}")));
            let damage = doc.update(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let frame = doc.current().unwrap().clone();
            match &damage {
                Damage::Paint(ranges) => {
                    list.patch_scaled(&frame.display_list, ranges, 1.0);
                    gpu.renderer
                        .patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut());
                }
                Damage::None => panic!("{shape:?} {css}: a new transform didn't damage the frame"),
                _ => {
                    list = frame.display_list.clone();
                    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
                }
            }
            let image = gpu
                .renderer
                .capture(&gpu.device, &gpu.queue, (SIZE as u32, SIZE as u32));
            let cpu = doc.render(&frame, 1.0);
            let name = format!("transformed-edges-{shape:?}-{}", css.replace([' ', '(', ')', ','], "_"));
            check(&name, &cpu, &image, 1.0);
            let map = Map::new(m);
            for (renderer, img) in [("cpu", &cpu), ("gpu", &image)] {
                let strays = measure(shape, &map, img);
                eprintln!("{shape:?} {css} {renderer}: {strays:?}");
                if strays.error > ERROR || strays.reach > REACH {
                    failures.push(format!("{shape:?} under {css} on the {renderer}: {strays:?}"));
                }
            }
            doc.give_back_damage(damage);
        }
    }
    assert!(
        failures.is_empty(),
        "edges off their exact coverage (by more than {ERROR}) or soft past {REACH} px:\n{}",
        failures.join("\n")
    );
}
