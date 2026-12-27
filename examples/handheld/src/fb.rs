//! The screen where there's no desktop, as the framebuffer: a file of the kernel's, `/dev/fb0`, whose bytes are the
//! screen's pixels. Most handhelds' systems have nothing newer. The kernel says in `/sys/class/graphics/fb0` how the
//! pixels are laid out, so it takes no system calls but reading and writing files.

use std::fs::{File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use ruin::paint::cpu;
use ruin::{Damage, Document, FrameDelta, Image, MediaResolution, Mirror, Viewport};

use crate::pads;
use crate::show::{App, Shown};

type Rect = (u32, u32, u32, u32);

/// How long a frame lasts while something moves.
const FRAME: Duration = Duration::from_micros(16_667);
/// How long a still page sleeps when no button's touched, for the battery's sake.
const STILL: Duration = Duration::from_secs(30);

/// The pixels a screen may have.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pixels {
    /// Blue, green, red and one that's not used.
    Bgrx,
    /// Five bits of red, six of green, five of blue.
    Rgb565,
}

pub struct Screen {
    file: File,
    sys: PathBuf,
    size: (u32, u32),
    /// The screen is a tall one mounted on its side: the page's right is at its top.
    turned: bool,
    /// The bytes of a row.
    stride: usize,
    pixels: Pixels,
    /// The first row of each picture the framebuffer has room for: two, to draw on one while the other's shown.
    starts: Vec<u32>,
    /// What changed in the page since each was drawn on.
    stale: Vec<Vec<Rect>>,
    /// The one to draw on next.
    next: usize,
    row: Vec<u8>,
}

impl Screen {
    /// The first framebuffer, or the one FRAMEBUFFER names, as other programs have it.
    pub fn open() -> Result<Screen, String> {
        let device = std::env::var_os("FRAMEBUFFER").map_or("/dev/fb0".into(), PathBuf::from);
        let name = device.file_name().unwrap_or_default().to_owned();
        Screen::on(&device, &Path::new("/sys/class/graphics").join(name))
    }

    /// The framebuffer `device`, which the files in `sys` tell of.
    fn on(device: &Path, sys: &Path) -> Result<Screen, String> {
        let read = |name: &str| {
            let path = sys.join(name);
            std::fs::read_to_string(&path).map_err(|e| format!("no screen to draw on: {}: {e}", path.display()))
        };
        let wrong = |what: &str| format!("no screen to draw on: the kernel says {what:?} of it");
        let room = read("virtual_size")?;
        let room = pair(&room, ',').ok_or_else(|| wrong(&room))?;
        // Such as `U:640x480p-60`. With none, the picture is all there's room for.
        let mode = ["mode", "modes"]
            .into_iter()
            .filter_map(|m| read(m).ok())
            .find_map(|m| {
                let size = m.lines().next()?.split_once(':')?.1;
                pair(size, 'x')
            });
        let size = mode.filter(|m| m.0 <= room.0 && m.1 <= room.1).unwrap_or(room);
        let bits = read("bits_per_pixel")?;
        let (pixels, bytes) = match bits.trim() {
            "32" => (Pixels::Bgrx, 4),
            "16" => (Pixels::Rgb565, 2),
            _ => return Err(wrong(&bits)),
        };
        let stride = read("stride")
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .filter(|s| *s > 0);
        let stride = stride.unwrap_or(room.0 as usize * bytes);
        let file = OpenOptions::new()
            .write(true)
            .open(device)
            .map_err(|e| format!("can't draw on {}: {e}", device.display()))?;
        let mut screen = Screen {
            file,
            sys: sys.to_path_buf(),
            size,
            turned: size.1 > size.0,
            stride,
            pixels,
            starts: vec![0, size.1],
            stale: vec![vec![(0, 0, size.0.max(size.1), size.0.min(size.1))]; 2],
            next: 1,
            row: Vec::new(),
        };
        // With room for two, and a kernel that shows the one it's told to.
        let shown = read("pan").ok().and_then(|p| pair(&p, ',')).map_or(0, |p| p.1);
        if room.1 < size.1 * 2 || screen.pan(0).is_err() {
            screen.starts = vec![shown.min(room.1 - size.1)];
            screen.stale.truncate(1);
            screen.next = 0;
        }
        Ok(screen)
    }

    /// Shows the picture that starts at `row`.
    fn pan(&self, row: u32) -> std::io::Result<()> {
        let mut file = OpenOptions::new().write(true).open(self.sys.join("pan"))?;
        file.write_all(format!("0,{row}").as_bytes())
    }

    /// Shows `image`, which changed in `changed` since it was last given.
    fn show(&mut self, image: &Image, changed: impl Iterator<Item = Rect>) -> std::io::Result<()> {
        let changed: Vec<Rect> = changed.collect();
        for stale in &mut self.stale {
            stale.extend_from_slice(&changed);
        }
        let start = self.starts[self.next];
        for rect in std::mem::take(&mut self.stale[self.next]) {
            self.copy(image, rect, start)?;
        }
        if self.starts.len() > 1 {
            self.pan(start)?;
            self.next = 1 - self.next;
        } else {
            // Already shown, but where the framebuffer is a copy, as newer kernels have it, some take what's written up
            // to the end of a row for nothing (drm_fb_helper_memory_range_to_clip), and this sends all of it.
            _ = self.pan(start);
        }
        Ok(())
    }

    fn copy(&mut self, image: &Image, (x, y, w, h): Rect, start: u32) -> std::io::Result<()> {
        let bytes = match self.pixels {
            Pixels::Bgrx => 4,
            Pixels::Rgb565 => 2,
        };
        let pixels = image.pixels.as_chunks::<4>().0;
        let pixel = |x: u32, y: u32| &pixels[(y * image.width + x) as usize];
        let (left, top, across, down) = match self.turned {
            true => (y, image.width - x - w, h, w),
            false => (x, y, w, h),
        };
        for line in top..top + down {
            self.row.clear();
            for at in left..left + across {
                let p = match self.turned {
                    true => pixel(image.width - 1 - line, at),
                    false => pixel(at, line),
                };
                match self.pixels {
                    Pixels::Bgrx => self.row.extend([p[2], p[1], p[0], 255]),
                    Pixels::Rgb565 => {
                        let [r, g, b] = [p[0], p[1], p[2]].map(u16::from);
                        self.row.extend(((r >> 3) << 11 | (g >> 2) << 5 | b >> 3).to_le_bytes());
                    }
                }
            }
            let at = (start + line) as usize * self.stride + left as usize * bytes;
            self.file.seek(SeekFrom::Start(at as u64))?;
            self.file.write_all(&self.row)?;
        }
        Ok(())
    }

    /// Leaves it black, for whatever draws next.
    fn clear(&mut self) -> std::io::Result<()> {
        let black = vec![0; self.stride * self.size.1 as usize];
        for start in self.starts.clone() {
            self.file.seek(SeekFrom::Start((start as usize * self.stride) as u64))?;
            self.file.write_all(&black)?;
        }
        Ok(())
    }
}

/// Two numbers with `between` between them, whatever comes after.
fn pair(text: &str, between: char) -> Option<(u32, u32)> {
    let (a, b) = text.trim().split_once(between)?;
    let b = b.split(|c: char| !c.is_ascii_digit()).next()?;
    Some((a.parse().ok()?, b.parse().ok()?)).filter(|p| *p != (0, 0) || between == ',')
}

/// The console's own cursor, which would blink over the page, while this is held.
struct NoCursor;

impl NoCursor {
    fn new() -> NoCursor {
        NoCursor::say("\x1b[?25l");
        NoCursor
    }

    /// Where there's no console, there's no cursor.
    fn say(what: &str) {
        _ = std::fs::write("/dev/tty0", what);
    }
}

impl Drop for NoCursor {
    fn drop(&mut self) {
        NoCursor::say("\x1b[?25h");
    }
}

/// Shows `doc` on the screen until its app is done.
pub fn show<A: App>(mut doc: Document, app: A) -> Result<A, String> {
    let mut screen = Screen::open()?;
    let _cursor = NoCursor::new();
    let (w, h) = screen.size;
    let size = (w.max(h), w.min(h));
    // A page is laid out for 480 pixels of height, or 320 on the smallest screens.
    let scale = (size.0.min(size.1) as f32 / 480.0).max(1.0);
    let viewport = Viewport {
        width: size.0 as f32 / scale,
        height: size.1 as f32 / scale,
        auto_height: false,
    };
    if let Some(resolution) = MediaResolution::dppx(scale) {
        doc.set_media_resolution(resolution);
    }
    let (to, heard) = mpsc::channel();
    pads::start(move |press| to.send(press).is_ok());
    let mut shown = Shown::new(app, &mut doc);
    let mut painter = Painter::default();
    let began = Instant::now();
    let mut due = began;
    loop {
        let moves = doc.is_animating() || shown.app.is_running() || painter.moving;
        let now = Instant::now();
        due = if moves { (due + FRAME).max(now) } else { now + STILL };
        // A still page wakes for the first button, and one that moves takes what came until its next frame.
        loop {
            match heard.recv_timeout(due.saturating_duration_since(Instant::now())) {
                Ok(press) => {
                    shown.hear(&mut doc, press);
                    if !moves {
                        due = Instant::now();
                    }
                }
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return Err("nothing reads the buttons".to_owned()),
            }
            if !moves {
                break;
            }
        }
        let time = began.elapsed().as_secs_f64();
        let seconds = time - doc.time();
        doc.set_time(time);
        if !shown.app.frame(&mut doc, seconds) {
            break;
        }
        let damage = doc.update(viewport);
        if painter.paint(&mut doc, damage, scale, size) {
            let drawn = screen.show(painter.renderer.image(), painter.renderer.redrawn());
            drawn.map_err(|e| format!("can't draw on the screen: {e}"))?;
        }
    }
    screen.clear().map_err(|e| format!("can't clear the screen: {e}"))?;
    Ok(shown.app)
}

/// Draws a page on the CPU, and only what changed of it.
#[derive(Default)]
pub struct Painter {
    delta: FrameDelta,
    mirror: Mirror,
    pub renderer: cpu::Renderer,
    drawn: bool,
    /// Something moved by itself at the last drawing: how it came to rest is still to be drawn.
    moving: bool,
}

impl Painter {
    /// Draws what `doc`'s last update changed. Returns whether anything did.
    pub fn paint(&mut self, doc: &mut Document, mut damage: Damage, scale: f32, size: (u32, u32)) -> bool {
        // An animated picture between two frames isn't moving.
        let moves = doc.next_frame_at().is_some_and(|t| t <= doc.time());
        if damage == Damage::None && !moves && !self.moving && self.drawn {
            return false;
        }
        self.moving = moves;
        if !std::mem::replace(&mut self.drawn, true) {
            doc.give_back_damage(std::mem::replace(&mut damage, Damage::Full));
        }
        doc.record_delta(&damage, scale, &mut self.delta);
        doc.give_back_damage(damage);
        self.mirror.apply(&self.delta);
        let whole = self.delta.is_full() || self.delta.splice().is_some();
        self.renderer.set_view(size, (0.0, 0.0));
        let changed = (!whole).then_some(self.delta.ranges());
        self.renderer
            .render(&self.mirror.list, &mut self.mirror.glyphs, changed);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A framebuffer made of ordinary files: its folder, and the device in it.
    fn made(name: &str, says: &[(&str, &str)], bytes: usize) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("handheld-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (file, text) in says {
            std::fs::write(dir.join(file), text).unwrap();
        }
        std::fs::write(dir.join("fb"), vec![7; bytes]).unwrap();
        dir
    }

    fn image() -> Image {
        let mut image = Image {
            width: 2,
            height: 2,
            pixels: vec![0; 16],
        };
        image.pixels[..4].copy_from_slice(&[255, 128, 8, 255]);
        image
    }

    #[test]
    fn two_pictures_take_turns() {
        let says = [
            ("virtual_size", "2,4\n"),
            ("modes", "U:2x2p-60\n"),
            ("bits_per_pixel", "32\n"),
            ("stride", "12\n"),
            ("pan", "0,0\n"),
        ];
        let dir = made("two", &says, 48);
        let mut screen = Screen::on(&dir.join("fb"), &dir).unwrap();
        let pan = || std::fs::read_to_string(dir.join("pan")).unwrap();
        let all = [(0, 0, 2, 2)];
        screen.show(&image(), all.into_iter()).unwrap();
        let fb = std::fs::read(dir.join("fb")).unwrap();
        assert_eq!(
            &fb[24..32],
            [8, 128, 255, 255, 0, 0, 0, 255],
            "the second one, blue first"
        );
        assert_eq!(&fb[32..36], [7; 4], "what's past the row stays");
        assert_eq!(&fb[..24], [7; 24], "the one that's shown is left alone");
        assert!(pan().starts_with("0,2"));
        // The first hasn't had the first drawing's changes yet.
        screen.show(&image(), [].into_iter()).unwrap();
        assert_eq!(&std::fs::read(dir.join("fb")).unwrap()[..4], [8, 128, 255, 255]);
        assert!(pan().starts_with("0,0"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_picture_of_16_bits_is_drawn_where_it_changed() {
        let says = [("virtual_size", "2,2\n"), ("bits_per_pixel", "16\n"), ("mode", "\n")];
        let dir = made("one", &says, 8);
        let mut screen = Screen::on(&dir.join("fb"), &dir).unwrap();
        assert_eq!((screen.size, screen.starts.len()), ((2, 2), 1));
        screen.stale[0].clear();
        screen.show(&image(), [(0, 0, 1, 1)].into_iter()).unwrap();
        let fb = std::fs::read(dir.join("fb")).unwrap();
        assert_eq!(fb, [0x01, 0xfc, 7, 7, 7, 7, 7, 7]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_tall_screen_is_on_its_side() {
        let dir = made("tall", &[("virtual_size", "1,2\n"), ("bits_per_pixel", "32\n")], 8);
        let mut screen = Screen::on(&dir.join("fb"), &dir).unwrap();
        let page = Image {
            width: 2,
            height: 1,
            pixels: vec![1, 2, 3, 255, 4, 5, 6, 255],
        };
        screen.show(&page, [].into_iter()).unwrap();
        let fb = std::fs::read(dir.join("fb")).unwrap();
        assert_eq!(fb, [6, 5, 4, 255, 3, 2, 1, 255], "the page's right is at the top");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_screen_it_cant_draw_on_says_why() {
        let dir = made("bad", &[("virtual_size", "2,2"), ("bits_per_pixel", "8")], 4);
        let why = Screen::on(&dir.join("fb"), &dir).err().unwrap();
        assert!(why.contains("\"8\""), "{why}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
