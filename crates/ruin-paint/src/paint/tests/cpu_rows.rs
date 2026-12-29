//! What the CPU renderer draws a row at a time ([`cpu`]'s `rows`) is what it draws pixel by pixel, to the last bit.

use super::*;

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
        cmds.push(Cmd::PushTransform([
            1.0,
            0.0,
            0.0,
            1.0,
            self.coord(6.0),
            self.coord(6.0),
        ]));
        for _ in 0..3 {
            let shape = self.shape();
            let cmd = match what {
                "gradient" => {
                    let paint = match self.below(3) {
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
                _ => self.image(shape),
            };
            cmds.push(cmd);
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
    for round in 0..400 {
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

#[test]
fn gradients_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("gradient", 0x9e37_79b9);
}

#[test]
fn shadows_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("shadow", 0x2545_f491);
    rows_are_as_pixels("inset shadow", 0x1f83_d9ab);
}

#[test]
fn images_by_the_row_draw_as_pixels_do() {
    rows_are_as_pixels("image", 0x6a09_e667);
}
