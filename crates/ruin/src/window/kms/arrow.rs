//! The mouse's arrow, which no window system draws here: black-edged white, with a soft shadow, so it's seen over
//! anything.

/// The arrow's outline, in CSS pixels, its tip at (0, 0).
const OUTLINE: [(f32, f32); 7] = [
    (0.0, 0.0),
    (0.0, 17.0),
    (4.2, 13.1),
    (7.0, 19.4),
    (9.7, 18.3),
    (6.9, 12.2),
    (12.4, 12.2),
];
/// How far the edge and the shadow reach past the outline's box: left and up, right and down.
const MARGIN: (f32, f32) = (2.0, 4.0);

/// The arrow at a scale, to be laid over what's on the screen.
pub(super) struct Arrow {
    pub(super) size: (u32, u32),
    /// The tip's place in it.
    pub(super) tip: (i32, i32),
    /// A gray, and how much it covers what's under it, for each pixel.
    pixels: Vec<(u8, u8)>,
}

impl Arrow {
    pub(super) fn new(scale: f32) -> Arrow {
        let tip = (MARGIN.0 * scale).ceil();
        let size = (
            (tip + (12.4 + MARGIN.1) * scale).ceil() as u32,
            (tip + (19.4 + MARGIN.1) * scale).ceil() as u32,
        );
        let mut pixels = Vec::with_capacity((size.0 * size.1) as usize);
        for y in 0..size.1 {
            for x in 0..size.0 {
                let at = |v: u32| (v as f32 + 0.5 - tip) / scale;
                pixels.push(pixel(at(x), at(y), scale));
            }
        }
        Arrow {
            size,
            tip: (tip as i32, tip as i32),
            pixels,
        }
    }

    /// `under` (0xRRGGBB) with the arrow's pixel at `(x, y)` over it.
    pub(super) fn over(&self, x: u32, y: u32, under: u32) -> u32 {
        let (gray, cover) = self.pixels[(y * self.size.0 + x) as usize];
        let (gray, cover) = (u32::from(gray), u32::from(cover));
        let channel = |shift: u32| (gray * cover + ((under >> shift) & 255) * (255 - cover) + 127) / 255;
        (channel(16) << 16) | (channel(8) << 8) | channel(0)
    }
}

/// The gray and coverage at a point, in CSS pixels from the tip.
fn pixel(x: f32, y: f32, scale: f32) -> (u8, u8) {
    const EDGE: f32 = 26.0;
    let shadow = 0.22 * (1.0 - distance(x - 0.8, y - 1.4) / 2.2).clamp(0.0, 1.0);
    let d = distance(x, y);
    let cover = (0.5 - d * scale).clamp(0.0, 1.0);
    // The edge is 1.1 pixels wide, inside the outline, and white from there in.
    let white = ((-d - 1.1) * scale + 0.5).clamp(0.0, 1.0);
    let gray = EDGE + (255.0 - EDGE) * white;
    // The arrow over its shadow, which is black.
    let all = cover + shadow * (1.0 - cover);
    if all <= 0.0 {
        return (0, 0);
    }
    ((gray * cover / all).round() as u8, (all * 255.0).round() as u8)
}

/// How far a point is from the outline, negative inside.
fn distance(px: f32, py: f32) -> f32 {
    let mut nearest = f32::MAX;
    let mut inside = false;
    for (i, &(ax, ay)) in OUTLINE.iter().enumerate() {
        let (bx, by) = OUTLINE[(i + 1) % OUTLINE.len()];
        let (ex, ey) = (bx - ax, by - ay);
        let along = (((px - ax) * ex + (py - ay) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        nearest = nearest.min((px - ax - ex * along).hypot(py - ay - ey * along));
        if (ay > py) != (by > py) && px < ax + (py - ay) / (by - ay) * ex {
            inside = !inside;
        }
    }
    if inside { -nearest } else { nearest }
}
