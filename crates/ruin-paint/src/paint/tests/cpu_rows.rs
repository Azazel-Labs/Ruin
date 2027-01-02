//! What the CPU renderer draws a row at a time ([`cpu`]'s `rows`) is what it draws pixel by pixel, to the last bit.

use super::*;
use warpforge::wide::{Level, limit};

struct Rng(u32);

impl Rng {
    fn below(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % n
    }

    fn unit(&mut self) -> f32 {
        self.below(1001) as f32 / 1000.0
    }

    /// Up to `max`: whole, a quarter, or anything.
    fn coord(&mut self, max: f32) -> f32 {
        let v = self.unit() * max;
        match self.below(3) {
            0 => v.floor(),
            1 => (v * 4.0).floor() / 4.0,
            _ => v,
        }
    }

    fn color(&mut self) -> Color {
        let alpha = [1.0, 0.0, self.unit()][self.below(3) as usize];
        Color::rgba(self.unit(), self.unit(), self.unit(), alpha)
    }

    fn shape(&mut self) -> RRect {
        let r = self.coord(20.0);
        let radii = match self.below(3) {
            0 => [0.0; 4],
            1 => [r; 4],
            _ => [r, 0.0, r / 2.0, 3.0],
        };
        let (x, y) = (self.coord(60.0) - 20.0, self.coord(50.0) - 15.0);
        RRect::new(Rect::new(x, y, 1.0 + self.coord(120.0), 1.0 + self.coord(90.0)), radii)
    }

    /// A gradient's stops: some at one place, some past its ends.
    fn stops(&mut self) -> Arc<[Stop]> {
        let mut offset = self.unit() * 0.6 - 0.3;
        (0..1 + self.below(9))
            .map(|_| {
                offset += [0.0, 0.1, self.unit() * 0.5][self.below(3) as usize];
                Stop {
                    offset,
                    color: self.color(),
                }
            })
            .collect()
    }

    fn list(&mut self, what: &str) -> DisplayList {
        let mut cmds = Vec::new();
        let clip = self.below(3) == 0;
        let faded = self.below(3) == 0;
        if clip {
            cmds.push(Cmd::PushClip(self.shape()));
        }
        if faded {
            cmds.push(Cmd::PushOpacity { opacity: self.unit() });
        }
        // A path is drawn from its edges where it's made bigger.
        let scale = match what {
            "path" => [1.0, 1.0, 0.7, 2.5][self.below(4) as usize],
            _ => 1.0,
        };
        let turn = match what {
            "turned" => [0.0, 0.2, -0.45, 0.007][self.below(4) as usize],
            _ => 0.0,
        };
        cmds.push(Cmd::PushTransform([
            scale,
            turn,
            -turn,
            scale,
            self.coord(6.0),
            self.coord(6.0),
        ]));
        for _ in 0..3 {
            let shape = self.shape();
            // A clip inside, turned with what it clips.
            let inside = what == "turned" && self.below(3) == 0;
            if inside {
                cmds.push(Cmd::PushClip(self.shape()));
            }
            let cmd = match what {
                "gradient" | "turned" => {
                    let paint = match self.below(3 + u32::from(what == "turned")) {
                        3 => Paint::Solid(self.color()),
                        0 => Paint::Radial {
                            center: [self.coord(90.0), self.coord(60.0)],
                            // None at all is a gradient whose places aren't numbers.
                            radius: [self.coord(70.0), self.coord(70.0)],
                            stops: self.stops(),
                            repeat: false,
                            tile: None,
                        },
                        _ => Paint::Linear {
                            start: [self.coord(90.0), self.coord(60.0)],
                            end: [self.coord(90.0), self.coord(60.0)],
                            stops: self.stops(),
                            repeat: false,
                            tile: None,
                        },
                    };
                    Cmd::Fill {
                        shape,
                        paint,
                        joins: [false; 4],
                    }
                }
                "shadow" => Cmd::Shadow {
                    shape,
                    color: self.color(),
                    sigma: [0.02, 0.3, self.coord(4.0), self.coord(30.0)][self.below(4) as usize],
                    clip_out: self.shape(),
                },
                "inset shadow" => Cmd::InsetShadow {
                    shape,
                    hole: self.shape(),
                    color: self.color(),
                    sigma: [0.02, 0.3, self.coord(4.0), self.coord(30.0)][self.below(4) as usize],
                },
                "path" => self.path(),
                _ => self.image(shape),
            };
            cmds.push(cmd);
            if inside {
                cmds.push(Cmd::PopClip);
            }
        }
        cmds.push(Cmd::PopTransform);
        if faded {
            cmds.push(Cmd::PopOpacity);
        }
        if clip {
            cmds.push(Cmd::PopClip);
        }
        DisplayList {
            size: (110.0, 80.0),
            cmds,
            ..DisplayList::default()
        }
    }

    /// A path of lines and curves around the page, filled or stroked, in a color or a gradient.
    fn path(&mut self) -> Cmd {
        let mut path = vector::PathBuilder::new();
        for _ in 0..1 + self.below(2) {
            path.move_to([self.coord(110.0), self.coord(80.0)]);
            for _ in 0..2 + self.below(4) {
                let [a, b, c] = std::array::from_fn(|_| [self.coord(140.0) - 15.0, self.coord(110.0) - 15.0]);
                match self.below(2) {
                    0 => path.line_to(a),
                    _ => path.cubic_to(a, b, c),
                }
            }
        }
        let style = match self.below(3) {
            0 => vector::PathStyle::Stroke(vector::Stroke {
                width: 0.5 + self.coord(20.0),
                ..Default::default()
            }),
            1 => vector::PathStyle::Fill(vector::FillRule::EvenOdd),
            _ => vector::PathStyle::Fill(vector::FillRule::NonZero),
        };
        let center = [self.coord(90.0), self.coord(60.0)];
        let spread = [Spread::Pad, Spread::Repeat, Spread::Reflect][self.below(3) as usize];
        let gradient = match self.below(4) {
            0 => PathGradient::linear(center, [70.0, 41.0], &vector::IDENTITY, spread, self.stops()),
            1 => PathGradient::radial(center, 30.0, center, &vector::IDENTITY, spread, self.stops()),
            _ => None,
        };
        Cmd::Path {
            path: Arc::new(path.finish()),
            transform: [1.0, 0.0, 0.0, 1.0, self.coord(5.0), self.coord(5.0)],
            style,
            brush: gradient.map_or_else(|| Brush::Solid(self.color()), |g| Brush::Gradient(Arc::new(g))),
        }
    }

    fn image(&mut self, shape: RRect) -> Cmd {
        let (w, h) = (1 + self.below(70), 1 + self.below(50));
        let rgba = (0..w * h * 4).map(|_| self.below(256) as u8).collect();
        let (x, y) = (self.below(w), self.below(h));
        let region = [x, y, 1 + self.below(w - x), 1 + self.below(h - y)];
        // Texel for pixel, as big as its shape, or any size.
        let size = match self.below(3) {
            0 => [region[2] as f32, region[3] as f32],
            1 => [shape.rect.w, shape.rect.h],
            _ => [1.0 + self.coord(90.0), 1.0 + self.coord(70.0)],
        };
        let tint = match self.below(2) {
            0 => [255; 4],
            _ => std::array::from_fn(|_| self.below(256) as u8),
        };
        Cmd::Image {
            image: Arc::new(image::Image::from_rgba8(w, h, rgba).unwrap()),
            region,
            tint,
            tile: Tile {
                origin: [shape.rect.x - self.coord(5.0), shape.rect.y - self.coord(5.0)],
                size,
                repeat: [self.below(2) == 0, self.below(2) == 0],
                gap: [0.0; 2],
            },
            shape,
            filter: [ImageFilter::Smooth, ImageFilter::Smooth, ImageFilter::Pixelated][self.below(3) as usize],
            joins: [false; 4],
        }
    }
}

fn rows_are_as_pixels(what: &str, seed: u32) {
    let mut rng = Rng(seed);
    let mut engine = TextEngine::new();
    // Each level of this processor in turn. Other tests may set another meanwhile: all draw the same.
    let levels: Vec<Level> = Level::supported().collect();
    for round in 0..400 {
        limit(levels[round % levels.len()]);
        let list = rng.list(what);
        let [each, rows] = [true, false].map(|per_pixel| {
            let mut renderer = cpu::Renderer::new();
            renderer.set_jobs(crate::jobs::Pool::serial());
            renderer.raster.per_pixel = per_pixel;
            renderer.render(&list, &mut engine, None);
            renderer.raster.layers.swap_remove(0).px
        });
        assert_eq!(each.len(), 110 * 80);
        if let Some(i) = (0..each.len()).find(|&i| each[i] != rows[i] && !each[i].iter().any(|v| v.is_nan())) {
            let (x, y) = (i % 110, i / 110);
            panic!(
                "{what} {round}: pixel ({x}, {y}) is {:?}, drawn pixel by pixel {:?}: {:?}",
                rows[i], each[i], list.cmds
            );
        }
    }
}

/// What's drawn a layer at a time (mixed, masked, filtered, blurred) comes out the same on any processor: at each level this
/// one has, as at the least.
#[test]
fn layers_draw_the_same_at_every_level() {
    let css = "body { margin: 0; background: linear-gradient(40deg, #f4f5f7, #26a 60%, #fc3); font: 15px Inter }
        p { display: inline-block; width: 61px; height: 33px; margin: 2.25px; background: #a3c8 }
        .g { background: linear-gradient(90deg, #0b5c, #fc3, #a11) } .r { background: #2a6; border-radius: 9px; rotate: 11deg }
        .f { filter: saturate(1.6) hue-rotate(40deg) } .s { filter: drop-shadow(3px 5px 4px #14203c99) contrast(0.7) }
        .b { filter: blur(2.5px) } .w { filter: blur(9px) } .k { backdrop-filter: blur(3px) grayscale(1) }
        .m { mask-image: linear-gradient(90deg, #000, transparent) } .o { opacity: 0.6 }";
    let mixed: String = [
        "normal",
        "multiply",
        "screen",
        "overlay",
        "darken",
        "lighten",
        "color-dodge",
        "color-burn",
        "hard-light",
        "soft-light",
        "difference",
        "exclusion",
        "hue",
        "saturation",
        "color",
        "luminosity",
        "plus-lighter",
    ]
    .iter()
    .map(|mode| format!("<p class='g' style='mix-blend-mode: {mode}'>{mode}</p>"))
    .collect();
    let kinds = ["f", "s", "s r", "b", "w", "k", "m", "m r", "o"].map(|k| format!("<p class='r {k}'>Words</p>"));
    let (list, _, mut engine) = draw_with_engine(&(mixed + &kinds.concat()), css, 330.0, 260.0);
    let mut drawn = Level::supported().map(|level| {
        limit(level);
        (level, cpu::render(&list, &mut engine))
    });
    let (_, least) = drawn.next().expect("the least level");
    for (level, image) in drawn {
        cpu_spans::assert_same(&least, &image, level.name());
    }
}

#[test]
fn gradients_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("gradient", 0x9e37_79b9);
}

#[test]
fn turned_shapes_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("turned", 0x510e_527f);
}

#[test]
fn shadows_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("shadow", 0x2545_f491);
    rows_are_as_pixels("inset shadow", 0x1f83_d9ab);
}

#[test]
fn paths_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("path", 0x3c6e_f372);
}

#[test]
fn images_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("image", 0x6a09_e667);
}

#[test]
fn letters_from_fields_by_the_row_draw_as_pixels_do() {
    let css = "body { margin: 0 } p { font: 30px Inter; margin: 20px 0 0 30px; width: 200px; color: #0b5c }
        b { -webkit-text-stroke: 1px #c00 } i { -webkit-text-stroke: 5px #0a08 }";
    let text = "<p>Rg&amp;8<b>Og</b><i>W%</i></p>";
    for transform in [
        "scale(2)",
        "translate(-11.3px, 4.7px) scale(1.37)",
        "scale(0.7, 3.1)",
        "scale(-1.5, 1)",
        "rotate(23deg) scale(1.6)",
        "skewX(20deg)",
        "perspective(300px) rotateY(50deg)",
        "perspective(90px) rotateX(70deg)",
    ] {
        for clip in [
            "",
            "body { overflow: hidden; border-radius: 40px; height: 90px } p { opacity: 0.7 }",
        ] {
            let css = format!("{css} p {{ transform: {transform} }} {clip}");
            let (list, _, mut engine) = draw_with_engine(text, &css, 260.0, 130.0);
            let [each, rows] = [true, false].map(|per_pixel| {
                let mut renderer = cpu::Renderer::new();
                renderer.set_jobs(crate::jobs::Pool::serial());
                renderer.raster.per_pixel = per_pixel;
                renderer.render(&list, &mut engine, None);
                assert!(!renderer.raster.fields.is_empty(), "{transform}");
                renderer.raster.layers.swap_remove(0).px
            });
            let drawn = each.iter().filter(|p| p[3] > 0.0).count();
            assert!(drawn > 100, "{transform}: {drawn} pixels");
            if let Some(i) = (0..each.len()).find(|&i| each[i] != rows[i]) {
                let (x, y) = (i % 260, i / 260);
                panic!(
                    "{transform} {clip}: ({x}, {y}) is {:?}, pixel by pixel {:?}",
                    rows[i], each[i]
                );
            }
        }
    }
}
