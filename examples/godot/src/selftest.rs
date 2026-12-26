//! `RuinSelftest`: draws pages with the GPU backend, reads the frames back and compares them with Ruin's CPU
//! renderer, then quits with a pass or fail line and exit code. Each page is checked after its first frame (a
//! whole build), then after each change a game or a user would make that it has something for: a class, a
//! text, a hover, a wheel. Those take the core's incremental paths (patch, splice, time), whose damage each line
//! names.

use godot::classes::image::Format;
use godot::classes::{Control, IControl, Image, ProjectSettings};
use godot::prelude::*;

use ruin::{Input, Pointer, User, WHEEL_LINE};

use crate::gpu::Gpu;
use crate::page::Page;

mod pictures;
mod still;
mod views;

/// The phases of a page's check: its first frame, then the changes, in order (see [`RuinSelftest::change`]).
const PHASES: [&str; 5] = ["first frame", "class", "text", "hover", "wheel"];

/// The size every page is drawn at, in pixels.
const SIZE: (u32, u32) = (800, 600);

/// The clock every frame is drawn at: transitions and animations stand still there, the same for both renderers.
const TIME: f64 = 0.25;

/// A channel may differ by this much (rounding in the blends and the coverage math)...
const MAX_DIFFERENCE: u32 = 3;

/// ...and this many pixels in a million may differ by more than 2.
const PAST_TWO_PER_MILLION: u64 = 1000;

/// Frames drawn before a check, so images and fonts that load on the first are in.
const SETTLE: u32 = 3;

#[derive(GodotClass)]
#[class(base = Control)]
pub struct RuinSelftest {
    /// The pages to check: `res://` paths, or paths relative to the repository's `examples` folder.
    #[export]
    pages: PackedStringArray,
    page: usize,
    open: Option<Page>,
    frames: u32,
    /// The phase the next check is for, in [`PHASES`].
    phase: usize,
    checks: u32,
    failures: Vec<String>,
    done: bool,
    /// Save every frame's images, not only those that differ: `-- --ruin-save` on Godot's command line.
    save_all: bool,
    base: Base<Control>,
}

#[godot_api]
impl IControl for RuinSelftest {
    fn init(base: Base<Control>) -> RuinSelftest {
        RuinSelftest {
            pages: PackedStringArray::new(),
            page: 0,
            open: None,
            frames: 0,
            phase: 0,
            checks: 0,
            failures: Vec::new(),
            done: false,
            save_all: save_all(),
            base,
        }
    }

    fn process(&mut self, _delta: f64) {
        if self.done {
            return;
        }
        if self.page >= self.pages.len() {
            return self.finish();
        }
        let path = self.path(self.page);
        if self.open.is_none() {
            match Page::open(&path, true) {
                Ok(mut page) if page.on_gpu() => {
                    if let Err(e) = page.gpu().map_or(Ok(()), Gpu::wait) {
                        return self.fail(&path, &e);
                    }
                    self.open = Some(page);
                }
                Ok(_) => return self.fail(&path, "no RenderingDevice: the selftest needs Forward+ or Mobile"),
                Err(e) => return self.fail(&path, &e),
            }
            self.frames = 0;
            self.phase = 0;
        }
        let page = self.open.as_mut().expect("opened");
        page.frame(SIZE, 1.0, TIME);
        self.frames += 1;
        self.base_mut().queue_redraw();
        if self.frames < SETTLE {
            return;
        }
        self.check(&path, PHASES[self.phase]);
        // Again as it's drawn while the biggest shader is compiled.
        self.open.as_mut().expect("opened").draw_in_parts();
        self.check(&path, &format!("{}, in parts", PHASES[self.phase]));
        // The next change the page has something for; one frame later, its check.
        self.phase += 1;
        while self.phase < PHASES.len() {
            if self.change(self.phase) {
                self.frames = SETTLE - 1;
                return;
            }
            self.phase += 1;
        }
        self.open = None;
        self.page += 1;
    }

    fn draw(&mut self) {
        let Some(texture) = self.open.as_ref().and_then(Page::texture) else {
            return;
        };
        let size = Vector2::new(SIZE.0 as f32, SIZE.1 as f32);
        self.base_mut()
            .draw_texture_rect(&texture, Rect2::new(Vector2::ZERO, size), false);
    }
}

impl RuinSelftest {
    /// Page `i`'s path: as given when it's a Godot path, else in the repository's `examples` folder.
    fn path(&self, i: usize) -> String {
        let p = self.pages.get(i).map(|s| s.to_string()).unwrap_or_default();
        if p.contains("://") {
            return p;
        }
        let project = ProjectSettings::singleton().globalize_path("res://").to_string();
        format!("{project}../../{p}")
    }

    /// Makes the change of phase `phase`, as a game would through elements with known ids (class `on` on
    /// `#toggle`, new text in `#change`) or a user would with the mouse: false when the page has nothing for it.
    fn change(&mut self, phase: usize) -> bool {
        let Some(page) = self.open.as_mut() else { return false };
        let doc = &mut page.doc;
        let (cx, cy) = (SIZE.0 as f32 / 2.0, SIZE.1 as f32 / 2.0);
        match PHASES[phase] {
            "class" => doc
                .element_by_id("toggle")
                .is_some_and(|n| doc.set_class(n, "on", true)),
            "text" => doc
                .element_by_id("change")
                .is_some_and(|n| doc.set_text(n, "Changed: text that is longer than it was, 12345")),
            "hover" => {
                // Over `#toggle` when there's one, else somewhere on the page.
                let at = doc.element_by_id("toggle").and_then(|n| doc.element_rect(n));
                let (x, y) = at.map_or((cx * 0.6, cy * 0.6), |r| (r.x + r.w / 2.0, r.y + r.h / 2.0));
                doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(x, y)));
                true
            }
            "wheel" => {
                doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(cx, cy)));
                let r = doc.input(
                    User::FIRST,
                    Input::Wheel {
                        dx: 0.0,
                        dy: 3.0 * WHEEL_LINE,
                    },
                );
                r.unscrolled.1 < 3.0 * WHEEL_LINE
            }
            _ => false,
        }
    }

    /// Compares the GPU's frame with the CPU's and prints the numbers.
    fn check(&mut self, path: &str, phase: &str) {
        self.checks += 1;
        let name = path.rsplit('/').next().unwrap_or(path).to_owned();
        let page = self.open.as_mut().expect("opened");
        let Some(cpu) = page.cpu_image(1.0) else {
            return self.fail(&name, "no frame");
        };
        let damage = page.damage;
        let gpu = page.gpu().expect("on the GPU");
        let (skipped, layers) = (gpu.skipped_hosts, gpu.atlas_layers());
        let Some((w, h, ours)) = gpu.read_root() else {
            return self.fail(&name, "no root target");
        };
        let (cw, ch) = (cpu.width, cpu.height);
        let total = u64::from(w) * u64::from(h);
        let sized = (w, h) == (cw, ch);
        let Compared {
            worst,
            off,
            drawn,
            same,
            want,
        } = compare(&cpu, (w, h), &ours);
        let mut line = format!(
            "ruin selftest: {name} ({phase}, {damage}): max difference {worst}, {off} of {total} pixels past 2, {drawn} drawn: {}",
            if same { "match" } else { "DIFFER" }
        );
        if layers > 1 {
            line += &format!(" (an atlas of {layers} layers)");
        }
        if !sized {
            line += &format!(" (the CPU frame is {cw}x{ch}, the GPU's {w}x{h})");
        }
        if skipped > 0 {
            line += &format!(" ({skipped} canvases left to the host, not drawn)");
        }
        godot_print!("{line}");
        if !same || self.save_all {
            let stem = format!(
                "{}-{}",
                name.trim_end_matches(".html"),
                phase.replace(", ", "-").replace(' ', "-")
            );
            save(&format!("user://ruin-selftest/{stem}-gpu.png"), w, h, &ours);
            save(&format!("user://ruin-selftest/{stem}-cpu.png"), w, h, &want);
        }
        if !same {
            self.failures.push(format!("{name} ({phase})"));
        }
    }

    fn fail(&mut self, page: &str, why: &str) {
        godot_print!("ruin selftest: {page}: FAILED: {why}");
        self.failures.push(page.to_owned());
        self.open = None;
        self.page += 1;
    }

    fn finish(&mut self) {
        self.checks += 1;
        let still = still::check();
        godot_print!(
            "ruin selftest: a page is drawn when what it shows changed, and only then: {}",
            if still.is_empty() { "yes" } else { "NO" }
        );
        for why in still {
            godot_print!("ruin selftest: {why}");
            self.failures.push(why);
        }
        self.checks += 1;
        let pictures = pictures::check(&mut self.to_gd().upcast());
        godot_print!(
            "ruin selftest: pictures are drawn from textures of their own and of the game's: {}",
            if pictures.is_empty() { "yes" } else { "NO" }
        );
        for why in pictures {
            godot_print!("ruin selftest: {why}");
            self.failures.push(why);
        }
        self.checks += 1;
        let views = views::check();
        godot_print!(
            "ruin selftest: 3D views are drawn on the GPU as the CPU draws them: {}",
            if views.is_empty() { "yes" } else { "NO" }
        );
        for why in views {
            godot_print!("ruin selftest: {why}");
            self.failures.push(why);
        }
        let code = if self.failures.is_empty() {
            godot_print!(
                "RUIN SELFTEST PASSED: {} checks of {} pages",
                self.checks,
                self.pages.len()
            );
            0
        } else {
            let dir = ProjectSettings::singleton().globalize_path("user://ruin-selftest");
            godot_print!(
                "RUIN SELFTEST FAILED: {} of {} checks differ: {} (images in {dir})",
                self.failures.len(),
                self.checks,
                self.failures.join(", ")
            );
            1
        };
        self.done = true;
        self.base().get_tree().quit_ex().exit_code(code).done();
    }
}

/// Whether Godot's command line asks for every frame's images.
fn save_all() -> bool {
    let args = godot::classes::Os::singleton().get_cmdline_user_args();
    args.as_slice().iter().any(|a| *a == "--ruin-save")
}

/// A frame of the GPU's beside the CPU's.
struct Compared {
    /// The biggest difference in a channel, and the pixels where one is past 2.
    worst: u32,
    off: u64,
    /// The pixels the GPU drew something in.
    drawn: u64,
    same: bool,
    /// The CPU's pixels as the GPU's should be, premultiplied.
    want: Vec<u8>,
}

/// Compares the GPU's `size` premultiplied pixels `ours` with the CPU's.
fn compare(cpu: &ruin::Image, size: (u32, u32), ours: &[u8]) -> Compared {
    let ((w, h), (cw, ch)) = (size, (cpu.width, cpu.height));
    let mut want = vec![0u8; ours.len()];
    let (mut worst, mut off) = (0u32, 0u64);
    for y in 0..h.min(ch) as usize {
        for x in 0..w.min(cw) as usize {
            let r = &cpu.pixels[(y * cw as usize + x) * 4..][..4];
            let at = (y * w as usize + x) * 4;
            let mut pixel = 0u32;
            for k in 0..4 {
                let v = if k < 3 {
                    (u32::from(r[k]) * u32::from(r[3]) + 127) / 255
                } else {
                    u32::from(r[3])
                };
                want[at + k] = v as u8;
                pixel = pixel.max(v.abs_diff(u32::from(ours[at + k])));
            }
            worst = worst.max(pixel);
            off += u64::from(pixel > 2);
        }
    }
    let total = u64::from(w) * u64::from(h);
    // A frame both renderers left empty would match too: the GPU's must show something.
    let drawn = ours.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).count() as u64;
    let same =
        (w, h) == (cw, ch) && drawn > 0 && worst <= MAX_DIFFERENCE && off * 1_000_000 <= total * PAST_TWO_PER_MILLION;
    Compared {
        worst,
        off,
        drawn,
        same,
        want,
    }
}

/// Saves premultiplied RGBA8 pixels as a PNG, for a look at a difference.
fn save(path: &str, w: u32, h: u32, pixels: &[u8]) {
    let dir = path.rsplit_once('/').map_or("user://", |(d, _)| d);
    godot::classes::DirAccess::make_dir_recursive_absolute(dir);
    let data = PackedByteArray::from(pixels);
    if let Some(img) = Image::create_from_data(w as i32, h as i32, false, Format::RGBA8, &data) {
        img.save_png(path);
    }
}
