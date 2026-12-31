//! Runs the thermostat with no ESP32: a scripted finger, a picture of each step in `target/tmp`, how close they are to
//! Ruin's own, and a check that drawing and laying out only what changed match doing all of it. `wokwi.py` compares the
//! simulated display with the pictures.
use ruin_small::Area;
use ruin_small::color16::Letter;
use thermostat::app::App;
use thermostat::paint::{Brush, Canvas, H, Processor, W, draw};

const ROWS: usize = 16;

fn put(screen: &mut [u16], Area([l, t, r, b]): Area, pixels: &[u16]) {
    let wide = (r - l) as usize;
    for y in t..b {
        screen[(y * W + l) as usize..][..wide].copy_from_slice(&pixels[(y - t) as usize * wide..][..wide]);
    }
}

struct Run {
    app: App,
    screen: Vec<u16>,
    now: u32,
    drawn: usize,
    frames: u32,
    checked: u32,
}

impl Run {
    fn frame(&mut self, touch: Option<[i32; 2]>) {
        self.now += 20;
        let layouts = self.app.layouts;
        self.app.update(self.now, touch);
        let mut strip = [0; W as usize * ROWS];
        self.app.draw(&mut strip, |area, pixels| {
            self.drawn += pixels.len();
            put(&mut self.screen, area, pixels);
        });
        let mut all = vec![0x1234; (W * H) as usize];
        self.app
            .draw_all(&mut strip, |area, pixels| put(&mut all, area, pixels));
        assert!(all == self.screen, "frame {}: part of the screen is stale", self.frames);
        // Not each time, so that what's kept builds up over a few changes.
        if self.app.layouts != layouts && self.app.layouts.is_multiple_of(5) {
            assert!(
                self.app.layout_is_fresh(),
                "frame {}: the layout isn't what a fresh one is",
                self.frames
            );
            self.checked += 1;
        }
        self.frames += 1;
    }

    /// The screen as a picture.
    fn save(&self, name: &str) -> Vec<u8> {
        let mut out = format!("P6 {W} {H} 255\n").into_bytes();
        for p in &self.screen {
            let (r, g, b) = (p >> 11, p >> 5 & 63, p & 31);
            out.extend([(r * 255 / 31) as u8, (g * 255 / 63) as u8, (b * 255 / 31) as u8]);
        }
        std::fs::write(format!("{}/{name}.ppm", env!("CARGO_TARGET_TMPDIR")), &out).unwrap();
        out
    }

    /// Checks the screen is close to Ruin's own picture of the page. Letters are a part of a pixel off, as they're only
    /// placed at whole ones here.
    fn compare(&self, name: &str, changes: &[(&str, &str)]) {
        let ruin = ruin_small_bake::picture(include_str!("../page.html"), W as u32, H as u32, changes);
        std::fs::write(format!("{}/{name}-ruin.ppm", env!("CARGO_TARGET_TMPDIR")), &ruin).unwrap();
        let ours = self.save(name);
        let start = ruin.len() - (W * H * 3) as usize;
        assert_eq!(ours[..start], ruin[..start]);
        let far = |(a, b): (&[u8], &[u8])| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 24);
        let off = ours[start..]
            .chunks(3)
            .zip(ruin[start..].chunks(3))
            .filter(|p| far(*p))
            .count();
        println!("{name}: {off} pixels aren't Ruin's");
        assert!(off < 2500, "{name}: {off} pixels aren't Ruin's");
    }
}

#[test]
fn drawing_what_changed_is_drawing_it_all() {
    let mut r = Run {
        app: App::new(),
        screen: vec![0; (W * H) as usize],
        now: 0,
        drawn: 0,
        frames: 0,
        checked: 0,
    };
    r.frame(None);
    r.compare("1-start", &[("alt", "home")]);
    r.drawn = 0;
    let plus = r.app.middle("plus");
    r.frame(Some(plus));
    r.compare("2-plus", &[("alt", "plus"), ("temp", "22.0°")]);
    println!("a tap on + draws {} of {} pixels", r.drawn, W * H);
    for _ in 0..60 {
        r.frame(Some(plus));
    }
    r.frame(None);
    r.save("3-held");
    let away = r.app.middle("away");
    r.frame(Some(away));
    r.frame(None);
    r.save("4-away");
    // Anything at all, to look for a part of the screen left stale.
    let mut seed = 1u32;
    let mut touch = None;
    for _ in 0..20_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = (seed >> 12) as i32;
        if n % 6 == 0 {
            let id = ["minus", "plus", "home", "away", "night"][n as usize / 6 % 5];
            touch = match n / 30 % 8 {
                0..3 => None,
                3 => Some([n / 240 % W, n / 7 % H]),
                _ => Some(r.app.middle(id)),
            };
        }
        r.frame(touch);
    }
    assert!(r.checked > 100, "the layout was checked {} times", r.checked);
}

/// A device's own ways to fill and to draw letters, which count what they're given.
#[derive(Default)]
struct Own {
    filled: i32,
    letters: usize,
}

impl Brush<i32> for Own {
    fn fill(&mut self, canvas: &mut Canvas, part: Area, color: i32) {
        assert!(
            !part.is_empty() && canvas.area.holds(part),
            "{part:?} isn't in {:?}",
            canvas.area
        );
        let [l, t, r, b] = part.0;
        self.filled += (r - l) * (b - t);
        for y in t..b {
            canvas.row(part, y).fill(color as u16);
        }
    }

    fn letter(&mut self, canvas: &mut Canvas, clip: Area, letter: Letter, color: i32) {
        assert!(canvas.area.holds(clip));
        self.letters += 1;
        Processor.letter(canvas, clip, letter, color);
    }
}

/// Whatever a device does its own way, and however it cuts the page into strips, it gets the same picture.
#[test]
fn a_device_draws_its_own_way() {
    let mut app = App::new();
    let mut picture = |tall: i32, wide: i32, own: Option<&mut Own>| {
        app.redraw_all();
        let (page, area) = app.next_stale().unwrap();
        let mut screen = vec![0x1234; (W * H) as usize];
        let mut memory = vec![0; (tall * wide) as usize];
        let mut own = own;
        for strip in area.columns(wide).flat_map(|a| a.rows(tall)) {
            let mut canvas = Canvas::new(&mut memory, strip);
            match &mut own {
                Some(own) => draw(page, &mut canvas, *own),
                None => draw(page, &mut canvas, &mut Processor),
            }
            put(&mut screen, strip, canvas.pixels);
        }
        screen
    };
    let rows = picture(16, W, None);
    let mut own = Own::default();
    assert!(picture(16, W, Some(&mut own)) == rows);
    // The page's background alone is all of the screen.
    assert!(own.filled > W * H && own.letters > 20, "{} {}", own.filled, own.letters);
    assert!(picture(H, 32, Some(&mut own)) == rows);
    assert!(picture(64, 50, None) == rows);
}
