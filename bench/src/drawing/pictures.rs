//! Whether Ruin and ThorVG drew the same pictures. Two rasterizers never agree on every edge pixel, so a few may
//! differ, as many as each scene has edges: a shape missing, moved or in another color is many more.

use std::path::Path;

use ruin::paint::cpu::Image;

use super::{read_bmp, scenes};

/// How far apart, out of 255, two pixels of a picture are before they count as different.
const DIFFERENT: u8 = 32;

/// The most of a scene's pixels that may be different, in percent: about twice what edges alone make.
fn most(key: &str) -> f64 {
    match key {
        "one-box" => 0.05,
        "lines" => 1.2,
        _ => 0.4,
    }
}

/// Compares the last frame of every scene in two directories. Writes each pair side by side, with a third picture of
/// where they differ, and `pictures.json`, and fails when one differs by more than its edges.
pub fn compare(ruin: &Path, thorvg: &Path, out: &Path) {
    let mut rows = Vec::new();
    let mut wrong = Vec::new();
    for key in scenes::KEYS {
        let [a, b] = [ruin, thorvg].map(|dir| read_bmp(&dir.join(format!("{key}.bmp"))));
        assert_eq!((a.width, a.height), (b.width, b.height), "{key}");
        let apart: Vec<u8> = a
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .zip(b.pixels.as_chunks::<4>().0)
            .map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap_or(0))
            .collect();
        let share = |n: usize| 100.0 * n as f64 / apart.len() as f64;
        let different = share(apart.iter().filter(|&&d| d > DIFFERENT).count());
        let mean = apart.iter().map(|&d| f64::from(d)).sum::<f64>() / apart.len() as f64;
        println!("{key}: {different:.3}% of pixels differ by more than {DIFFERENT} of 255, {mean:.3} on average");
        rows.push(format!(
            "{{\"scene\":\"{key}\",\"different_percent\":{different:.4},\"mean\":{mean:.4}}}"
        ));
        if different > most(key) {
            wrong.push(key);
        }
        crate::rendered::save_bmp(&out.join(format!("{key}.bmp")), &side_by_side(&a, &b, &apart));
    }
    std::fs::write(out.join("pictures.json"), format!("[\n{}\n]\n", rows.join(",\n"))).unwrap();
    assert!(
        wrong.is_empty(),
        "Ruin and ThorVG don't draw the same picture in {wrong:?}"
    );
}

/// Ruin's picture, ThorVG's, and black where both are alike, brighter the further apart they are.
fn side_by_side(a: &Image, b: &Image, apart: &[u8]) -> Image {
    let (w, h) = (a.width as usize, a.height as usize);
    let mut pixels = Vec::with_capacity(w * h * 12);
    for y in 0..h {
        for image in [a, b] {
            pixels.extend_from_slice(&image.pixels[y * w * 4..][..w * 4]);
        }
        for &d in &apart[y * w..][..w] {
            let light = d.saturating_mul(2);
            pixels.extend_from_slice(&[light, light, light, 255]);
        }
    }
    Image {
        width: a.width * 3,
        height: a.height,
        pixels,
    }
}
