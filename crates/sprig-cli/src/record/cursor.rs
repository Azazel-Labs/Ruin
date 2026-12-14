//! The pointer drawn over a recorded frame: an arrow, white with a dark edge and a soft shadow, and a ripple where
//! each click lands, so whoever watches sees what was clicked.

use sprig::paint::cpu::Image;

use super::Player;

/// The arrow, in CSS pixels, its tip at (0, 0).
const ARROW: [(f32, f32); 7] = [
    (0.0, 0.0),
    (0.0, 17.0),
    (4.2, 13.1),
    (7.0, 19.4),
    (9.7, 18.3),
    (6.9, 12.2),
    (12.4, 12.2),
];
/// How long a click's ripple lasts, and how far it spreads.
const RIPPLE: f64 = 0.45;
const RIPPLE_RADIUS: f32 = 26.0;
const RIPPLE_COLOR: [f32; 3] = [59.0, 130.0, 246.0];

/// Draws the pointer and its click ripples into `image` at time `t`.
pub fn draw(image: &mut Image, player: &Player, t: f64, scale: f32) {
    if !player.shown {
        return;
    }
    for &(x, y, at) in &player.clicks {
        let k = (t - at) / RIPPLE;
        if (0.0..1.0).contains(&k) {
            let k = k as f32;
            let r = 6.0 + (RIPPLE_RADIUS - 6.0) * (1.0 - (1.0 - k) * (1.0 - k));
            ripple(image, x * scale, y * scale, r * scale, 2.5 * scale, 0.55 * (1.0 - k));
        }
    }
    arrow(image, player.x * scale, player.y * scale, scale, player.pressed);
}

fn blend(image: &mut Image, x: i32, y: i32, color: [f32; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= image.width as i32 || y >= image.height as i32 || alpha <= 0.0 {
        return;
    }
    let p = &mut image.pixels[(y as usize * image.width as usize + x as usize) * 4..][..4];
    let a = alpha.min(1.0);
    for c in 0..3 {
        p[c] = (f32::from(p[c]) * (1.0 - a) + color[c] * a).round() as u8;
    }
}

fn ripple(image: &mut Image, cx: f32, cy: f32, r: f32, width: f32, alpha: f32) {
    let reach = (r + width + 1.0).ceil() as i32;
    for y in (cy as i32 - reach)..=(cy as i32 + reach) {
        for x in (cx as i32 - reach)..=(cx as i32 + reach) {
            let d = ((x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) - r).abs();
            let cover = (width / 2.0 + 0.5 - d).clamp(0.0, 1.0);
            // A faint fill inside, the ring brighter.
            let inside = ((x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) < r) as u8 as f32 * 0.25;
            blend(image, x, y, RIPPLE_COLOR, alpha * cover.max(inside));
        }
    }
}

/// The distance from `p` to the arrow's edge, negative inside.
fn signed_distance(px: f32, py: f32) -> f32 {
    let mut d = f32::MAX;
    let mut inside = false;
    for i in 0..ARROW.len() {
        let (ax, ay) = ARROW[i];
        let (bx, by) = ARROW[(i + 1) % ARROW.len()];
        let (ex, ey) = (bx - ax, by - ay);
        let k = (((px - ax) * ex + (py - ay) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        d = d.min((px - ax - ex * k).hypot(py - ay - ey * k));
        if (ay > py) != (by > py) && px < ax + (py - ay) / (by - ay) * ex {
            inside = !inside;
        }
    }
    if inside { -d } else { d }
}

fn arrow(image: &mut Image, x: f32, y: f32, scale: f32, pressed: bool) {
    let fill = if pressed { [226.0, 230.0, 238.0] } else { [255.0; 3] };
    let edge = [24.0, 26.0, 32.0];
    let (x0, y0) = ((x - 3.0 * scale) as i32, (y - 3.0 * scale) as i32);
    let (x1, y1) = ((x + 16.0 * scale) as i32, (y + 24.0 * scale) as i32);
    for py in y0..=y1 {
        for px in x0..=x1 {
            // In the arrow's own CSS pixels.
            let (ax, ay) = ((px as f32 + 0.5 - x) / scale, (py as f32 + 0.5 - y) / scale);
            let pixel = 1.0 / scale;
            // A soft shadow, down and to the right.
            let shadow = signed_distance(ax - 0.8, ay - 1.4);
            blend(image, px, py, [0.0; 3], 0.22 * (1.0 - shadow / 2.2).clamp(0.0, 1.0));
            let d = signed_distance(ax, ay);
            // The edge, 1.1 px inside the outline; the fill within it.
            let cover = ((0.5 * pixel - d) / pixel).clamp(0.0, 1.0);
            if cover > 0.0 {
                let into = ((-d - 1.1) / pixel + 0.5).clamp(0.0, 1.0);
                let color = [0, 1, 2].map(|c| edge[c] * (1.0 - into) + fill[c] * into);
                blend(image, px, py, color, cover);
            }
        }
    }
}
