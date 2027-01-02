//! A row kept in blocks ends up as one whose every pixel is blended by itself.

use super::*;

/// Numbers that look random, the same each time.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }

    fn part(&mut self) -> f32 {
        self.below(256) as f32 / 255.0
    }

    /// A premultiplied color, every third of them opaque.
    fn color(&mut self) -> [f32; 4] {
        let a = match self.below(3) {
            0 => 1.0,
            _ => self.part(),
        };
        [self.part() * a, self.part() * a, self.part() * a, a]
    }
}

#[test]
fn a_row_in_blocks_is_what_its_pixels_would_be() {
    let (wide, high) = (203, 3);
    let mut dice = Dice(7);
    for space in [Blend::Srgb, Blend::Linear] {
        for round in 0..300 {
            let mut raster = Raster {
                space,
                ..Raster::default()
            };
            let canvas = dice.color();
            let limit = Region {
                x0: 40,
                y0: 10,
                x1: 40 + wide,
                y1: 10 + high,
            };
            raster.start(300, 20, Color::TRANSPARENT, limit);
            (raster.left, raster.top, raster.stride) = (limit.x0, limit.y0, wide);
            raster.even.start_blocks(&mut raster.layers[0].px, (wide, high), canvas);
            let mut plain = vec![[canvas; 203]; high];
            for _ in 0..dice.below(40) {
                let y = dice.below(high);
                let (a, b) = (dice.below(wide), dice.below(wide + 1));
                let (a, b) = (a.min(b), a.max(b));
                // Now and then from end to end.
                let (a, b) = if dice.below(6) == 0 { (0, wide) } else { (a, b) };
                let (c, cov) = (dice.color(), [1.0, dice.part()][dice.below(2)]);
                match dice.below(4) {
                    0 if a < b => {
                        let x = a + dice.below(b - a);
                        for (x, d) in (x..wide).zip(&mut plain[y][x..]).take(3) {
                            blend(raster.pixel_mut(x + 40, y + 10), c, cov);
                            blend(d, c, cov);
                        }
                    }
                    1 => {
                        for d in raster.row_mut(y + 10, (a + 40, b + 40)) {
                            blend(d, c, cov);
                        }
                        plain[y][a..b].iter_mut().for_each(|d| blend(d, c, cov));
                    }
                    _ if a < b => {
                        raster.blend_run(y + 10, (a + 40, b + 40), c, cov);
                        plain[y][a..b].iter_mut().for_each(|d| blend(d, c, cov));
                    }
                    _ => {}
                }
            }
            for (y, plain) in plain.iter().enumerate() {
                let (mut stored, mut expected) = (vec![0; wide * 4], vec![0; wide * 4]);
                let (a, b) = (dice.below(wide), wide);
                let px = (&raster.layers[0].px[..], space);
                raster.even.store(px, (y, wide), (0, a), &mut stored[..a * 4]);
                raster.even.store(px, (y, wide), (a, b), &mut stored[a * 4..]);
                store_row(space, plain, &mut expected);
                assert_eq!(stored, expected, "row {y} of round {round}");
            }
        }
    }
}
