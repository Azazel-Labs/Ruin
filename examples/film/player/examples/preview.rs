//! The README's moving picture of the player, frame by frame: its cover, then a few moments of the film over the bar.
//!
//!   cargo run --release --example preview -- target/preview
//!   python ../../../scripts/webp-anim.py target/preview ../../../docs/readme/film.webp --fps 20 --quality 80

use ruin_film_player::controls::Controls;
use ruin_film_player::film::{self, Film, SCENES, SIZE};

const FPS: u32 = 20;

/// Pixels to each of the scenes' own.
const SCALE: f32 = 0.75;

/// How long the cover shows, in seconds: its button hops once.
const COVER: f64 = 2.4;

/// The scenes it shows a little of, from this many seconds in, for this many.
const MOMENTS: [(&str, f64, f64); 7] = [
    ("1-hatch", 4.6, 1.8),
    ("3-dress", 7.0, 1.8),
    ("4-territory", 11.0, 1.8),
    ("5-queue", 8.5, 1.8),
    ("14-field", 8.0, 1.8),
    ("19-event", 8.8, 1.8),
    ("21-migrate", 18.3, 3.2),
];

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("a folder for the frames"));
    std::fs::create_dir_all(&out).expect("a folder for the frames");
    let (mut film, mut controls) = (Film::new(), Controls::new(true));
    controls.lay_out(SIZE);
    let step = 1.0 / f64::from(FPS);
    let mut frames = 0;
    let mut save = |film: Option<&ruin::Image>, over: &ruin::Image| {
        let mut rgb = Vec::with_capacity(over.pixels.len() / 4 * 3);
        for (i, p) in over.pixels.as_chunks::<4>().0.iter().enumerate() {
            let alpha = u32::from(p[3]);
            for c in 0..3 {
                let under = film.map_or(0, |f| u32::from(f.pixels[i * 4 + c]));
                rgb.push(((u32::from(p[c]) * alpha + under * (255 - alpha) + 127) / 255) as u8);
            }
        }
        let head = format!("P6 {} {} 255\n", over.width, over.height);
        std::fs::write(out.join(format!("{frames:05}.ppm")), [head.as_bytes(), &rgb].concat())
            .expect("a frame is written");
        frames += 1;
    };
    for _ in 0..(COVER / step) as u32 {
        controls.draw(SIZE, SCALE);
        save(None, controls.image());
        controls.advance(step);
    }
    controls.play_pause();
    for (name, from, seconds) in MOMENTS {
        let scene = SCENES.iter().position(|s| s.0 == name).expect("a scene of the film");
        controls.seek(film::start(scene) + from);
        for _ in 0..(seconds / step) as u32 {
            film.set_captions(controls.captions());
            film.set_corner(controls.corner());
            film.draw(controls.state.time, SCALE, &mut Vec::new());
            controls.draw(SIZE, SCALE);
            save(Some(film.image()), controls.image());
            controls.advance(step);
        }
    }
}
