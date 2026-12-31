//! What a renderer drew, compared with what Ruin's CPU renderer did.

use std::fmt;
use std::io;
use std::path::Path;

use crate::document::Image;

/// Differences in a channel up to this are rounding: a GPU blends in 8 bits per draw, the CPU renderer in `f32`.
pub const ROUNDING: u8 = 3;

/// The share of a frame's pixels that may differ by more than [`ROUNDING`]: those on edges, where the least difference
/// in `f32` math lands on the other side of a pixel's middle.
pub const MAX_OFF: f64 = 0.001;

/// How a renderer's pixels are laid out, 4 bytes each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Pixels {
    /// Red, green, blue, alpha, the colors not multiplied by it: as an [`Image`] has them.
    Rgba,
    /// Red, green, blue, alpha, the colors multiplied by it: as Ruin's shader draws them.
    #[default]
    RgbaPremultiplied,
    /// Blue, green, red, alpha, the colors multiplied by it: as Unreal and many windows have them.
    BgraPremultiplied,
}

/// A frame that a renderer drew, read back to be compared: `width` by `height` pixels, rows from the top, with nothing
/// between them.
///
/// ```
/// use ruin::test::{Drawing, Page};
///
/// let mut page = Page::new("<body style='margin: 0; background: #336699'>Hello</body>").with_size(64.0, 32.0);
/// let cpu = page.render();
/// # let pixels = cpu.pixels.clone();
/// // `pixels` is what your renderer drew, read back from the GPU.
/// let drawn = Drawing::premultiplied(cpu.width, cpu.height, &pixels);
/// let compared = drawn.compare(&cpu);
/// assert!(compared.matches(), "{compared}");
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Drawing<'a> {
    pub width: u32,
    pub height: u32,
    pub pixels: &'a [u8],
    pub format: Pixels,
}

impl<'a> From<&'a Image> for Drawing<'a> {
    fn from(image: &'a Image) -> Drawing<'a> {
        Drawing {
            width: image.width,
            height: image.height,
            pixels: &image.pixels,
            format: Pixels::Rgba,
        }
    }
}

impl<'a> Drawing<'a> {
    /// Pixels as Ruin's shader draws them: RGBA, premultiplied.
    pub fn premultiplied(width: u32, height: u32, pixels: &'a [u8]) -> Drawing<'a> {
        Drawing {
            width,
            height,
            pixels,
            format: Pixels::RgbaPremultiplied,
        }
    }

    /// Compares it with `cpu`, what the CPU renderer drew ([`Document::render`](crate::Document::render)).
    ///
    /// Pixels are compared as they reach the screen, over black and over white, which bound the difference over
    /// everything else: a see-through pixel's own color, which its alpha rounds, would count for up to 255 times what
    /// anyone sees.
    pub fn compare(&self, cpu: &Image) -> Comparison {
        let mut out = Comparison {
            size: (cpu.width, cpu.height),
            drawn_size: (self.width, self.height),
            off: 0,
            worst: 0,
            mean: 0.0,
            worst_at: None,
            bounds: None,
            blank: false,
        };
        let (Some(size), true) = (self.len(), out.size == out.drawn_size) else {
            out.off = pixel_count(cpu.width, cpu.height);
            out.worst = 255;
            out.mean = 255.0;
            // Fewer pixels than its size says are no picture of that size.
            if self.len().is_none() {
                out.drawn_size = (0, 0);
            }
            return out;
        };
        let (mut sum, mut shown, mut wanted) = (0u64, false, false);
        let pixels = cpu.pixels.as_chunks::<4>().0.iter().zip(self.pixels.as_chunks::<4>().0);
        for (i, (want, drawn)) in pixels.take(size).enumerate() {
            let (want, drawn) = (Pixels::Rgba.premultiplied(*want), self.format.premultiplied(*drawn));
            shown |= drawn != [0; 4];
            wanted |= want != [0; 4];
            let by = difference(want, drawn);
            if by == 0 {
                continue;
            }
            sum += u64::from(by);
            let (x, y) = (i as u32 % cpu.width, i as u32 / cpu.width);
            if by > out.worst {
                out.worst = by;
                out.worst_at = Some(Spot { x, y, want, drawn });
            }
            if by > ROUNDING {
                out.off += 1;
                let [x0, y0, x1, y1] = out.bounds.unwrap_or([x, y, x, y]);
                out.bounds = Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)]);
            }
        }
        out.mean = sum as f64 / (size as f64).max(1.0);
        out.blank = wanted && !shown;
        out
    }

    /// Saves three PNGs in folder `dir`, for a look at a difference: `NAME-cpu.png`, `NAME-gpu.png` and
    /// `NAME-diff.png`, where a pixel is the brighter the more it differs. What a file's name can't hold in `name`
    /// becomes `-`.
    pub fn save(&self, cpu: &Image, dir: impl AsRef<Path>, name: &str) -> io::Result<()> {
        let dir = dir.as_ref();
        std::fs::create_dir_all(dir)?;
        let kept = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '@');
        let name: String = name.chars().map(|c| if kept(c) { c } else { '-' }).collect();
        let write = |what: &str, width, height, pixels: &[u8]| {
            let file = std::fs::File::create(dir.join(format!("{name}-{what}.png")))?;
            let mut png = png::Encoder::new(io::BufWriter::new(file), width, height);
            png.set_color(png::ColorType::Rgba);
            png.set_depth(png::BitDepth::Eight);
            png.write_header()?.write_image_data(pixels)?;
            io::Result::Ok(())
        };
        write("cpu", cpu.width, cpu.height, &cpu.pixels)?;
        let Some(size) = self.len() else { return Ok(()) };
        let drawn = self.pixels.as_chunks::<4>().0.iter().take(size);
        let straight: Vec<u8> = drawn.clone().flat_map(|p| self.format.straight(*p)).collect();
        write("gpu", self.width, self.height, &straight)?;
        if (self.width, self.height) == (cpu.width, cpu.height) {
            let pixels = cpu.pixels.as_chunks::<4>().0.iter().zip(drawn);
            let differs = pixels.flat_map(|(want, drawn)| {
                let by = difference(Pixels::Rgba.premultiplied(*want), self.format.premultiplied(*drawn));
                let v = by.saturating_mul(16);
                [v, v, v, 255]
            });
            write("diff", self.width, self.height, &differs.collect::<Vec<_>>())?;
        }
        Ok(())
    }

    /// How many pixels it has: `None` when there are fewer than its size says, or none.
    fn len(&self) -> Option<usize> {
        let size = usize::try_from(pixel_count(self.width, self.height)).ok()?;
        (size > 0 && self.pixels.len() / 4 >= size).then_some(size)
    }
}

/// How far a renderer's drawing is from the CPU's ([`Drawing::compare`]). Printed, it says all of it in a line.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Comparison {
    /// The CPU's picture's width and height.
    pub size: (u32, u32),
    /// The renderer's: 0 by 0 when it had fewer pixels than it said.
    pub drawn_size: (u32, u32),
    /// How many pixels differ by more than [`ROUNDING`]: all of them when the sizes do.
    pub off: u64,
    /// The largest difference in a channel, over black or over white.
    pub worst: u8,
    /// The mean of every pixel's largest difference.
    pub mean: f64,
    /// The first pixel that differs by `worst`.
    pub worst_at: Option<Spot>,
    /// The first and last column and row with a pixel off: left, top, right, bottom.
    pub bounds: Option<[u32; 4]>,
    /// The renderer drew nothing at all, and the CPU did.
    pub blank: bool,
}

/// A pixel of a [`Comparison`], RGBA and premultiplied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub x: u32,
    pub y: u32,
    /// What the CPU drew there.
    pub want: [u8; 4],
    /// What the renderer did.
    pub drawn: [u8; 4],
}

impl Comparison {
    /// Whether the two are the same picture, by the rule Ruin's own GPU renderer is held to: of the same size, with at
    /// most one pixel in a thousand ([`MAX_OFF`]) off by more than [`ROUNDING`].
    pub fn matches(&self) -> bool {
        self.within(MAX_OFF, f64::INFINITY)
    }

    /// [`matches`](Comparison::matches) with limits of your own, for what two renderers may each draw their own way, as 3D
    /// views' edges: the share of pixels that may be off, and how large the `mean` may be.
    pub fn within(&self, max_off: f64, max_mean: f64) -> bool {
        self.size == self.drawn_size && !self.blank && self.share() <= max_off && self.mean <= max_mean
    }

    /// The share of pixels off, 0 to 1.
    pub fn share(&self) -> f64 {
        self.off as f64 / (pixel_count(self.size.0, self.size.1) as f64).max(1.0)
    }
}

impl fmt::Display for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ((w, h), (dw, dh)) = (self.size, self.drawn_size);
        if self.drawn_size == (0, 0) {
            return write!(f, "nothing to compare with the CPU's {w}x{h}");
        }
        if self.size != self.drawn_size {
            return write!(f, "{dw}x{dh}, where the CPU's is {w}x{h}");
        }
        write!(
            f,
            "{w}x{h}, {} pixels off by more than {ROUNDING} ({:.4}%), worst {}, mean {:.3}",
            self.off,
            self.share() * 100.0,
            self.worst,
            self.mean
        )?;
        if self.blank {
            f.write_str(", and nothing drawn")?;
        }
        if let (Some([x0, y0, x1, y1]), Some(at)) = (self.bounds, self.worst_at) {
            write!(
                f,
                ", in ({x0}, {y0}) to ({x1}, {y1}); the worst at ({}, {}): {:?} drawn, {:?} on the CPU",
                at.x, at.y, at.drawn, at.want
            )?;
        }
        Ok(())
    }
}

impl Pixels {
    /// A pixel as RGBA, premultiplied and rounded to nearest.
    fn premultiplied(self, p: [u8; 4]) -> [u8; 4] {
        match self {
            Pixels::Rgba => {
                let by = |v: u8| ((u32::from(v) * u32::from(p[3]) + 127) / 255) as u8;
                [by(p[0]), by(p[1]), by(p[2]), p[3]]
            }
            Pixels::RgbaPremultiplied => p,
            Pixels::BgraPremultiplied => [p[2], p[1], p[0], p[3]],
        }
    }

    /// A pixel as RGBA whose colors aren't multiplied by its alpha, as a PNG has them.
    fn straight(self, p: [u8; 4]) -> [u8; 4] {
        if self == Pixels::Rgba {
            return p;
        }
        let p = self.premultiplied(p);
        let alpha = u32::from(p[3]).max(1);
        let by = |v: u8| ((u32::from(v) * 255 + alpha / 2) / alpha).min(255) as u8;
        [by(p[0]), by(p[1]), by(p[2]), p[3]]
    }
}

/// The largest difference in a channel between two premultiplied pixels, over black, over white, and in their alpha.
fn difference(a: [u8; 4], b: [u8; 4]) -> u8 {
    let white = |p: [u8; 4], c: usize| p[c].saturating_add(255 - p[3]);
    let channel = |c: usize| a[c].abs_diff(b[c]).max(white(a, c).abs_diff(white(b, c)));
    (0..3).map(channel).fold(a[3].abs_diff(b[3]), u8::max)
}

fn pixel_count(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

#[cfg(test)]
mod tests;
