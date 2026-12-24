//! The firmware's side: its screen, keys and mouse, the systems on its disks, and starting one.

use std::time::Duration;

use ruin::Key;
use uefi::boot::{self, LoadImageSource, ScopedProtocol};
use uefi::proto::BootPolicy;
use uefi::proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput};
use uefi::proto::console::pointer::{AbsolutePointer, Pointer};
use uefi::proto::console::text::{Key as Typed, ScanCode};
use uefi::proto::device_path::DevicePath;
use uefi::proto::device_path::build::{DevicePathBuilder, media::FilePath};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::runtime::{self, ResetType, VariableAttributes, VariableVendor};
use uefi::{CString16, Handle, Status, cstr16, fs::FileSystem, system};

use crate::menu::{Choice, Entry, Menu};

/// The time between looks at the keys and the mouse.
const TICK: Duration = Duration::from_millis(8);

#[uefi::entry]
fn main() -> Status {
    std::panic::set_hook(Box::new(|why| say(&format!("panic: {why}"))));
    // The firmware restarts a program that hasn't started a system in five minutes, unless it's told not to.
    let _ = boot::set_watchdog_timer(0, 0x1_0000, None);
    let clock = Clock::new();
    say("menu: started");
    let systems = systems();
    say(&format!(
        "menu: {} systems found at {:.1} ms",
        systems.len(),
        clock.now() * 1e3
    ));
    #[cfg(feature = "bench")]
    bench(&clock, &systems);
    let mut waits = true;
    loop {
        match show(&clock, &systems, std::mem::take(&mut waits)) {
            Ok(Choice::Start(i)) => {
                say(&format!("menu: starting {}", systems[i].entry.name));
                // Back here, the system couldn't start, or it ended.
                say(&format!("menu: it came back: {:?}", systems[i].start()));
            }
            Ok(Choice::Setup) => {
                // OS_INDICATIONS_BOOT_TO_FW_UI
                let attributes = VariableAttributes::BOOTSERVICE_ACCESS
                    | VariableAttributes::RUNTIME_ACCESS
                    | VariableAttributes::NON_VOLATILE;
                let vendor = VariableVendor::GLOBAL_VARIABLE;
                let _ = runtime::set_variable(cstr16!("OsIndications"), &vendor, attributes, &1u64.to_le_bytes());
                runtime::reset(ResetType::COLD, Status::SUCCESS, None);
            }
            Ok(Choice::Restart) => runtime::reset(ResetType::COLD, Status::SUCCESS, None),
            Ok(Choice::Off) => runtime::reset(ResetType::SHUTDOWN, Status::SUCCESS, None),
            Err(why) => {
                say(&format!("menu: no screen to draw on: {why}"));
                return why.status();
            }
        }
    }
}

/// Shows the menu until something is picked, or the first system starts by itself if `alone`.
fn show(clock: &Clock, systems: &[System], alone: bool) -> uefi::Result<Choice> {
    let mut screen = Screen::open()?;
    let entries: Vec<&Entry> = systems.iter().map(|s| &s.entry).collect();
    let mut menu = Menu::new(&entries, &machine(screen.size), screen.size);
    if !alone {
        menu.stay();
    }
    let problems = menu.problems();
    if !problems.is_empty() {
        say(&problems);
    }
    let mut mouse = Mouse::open(screen.size);
    let began = clock.now();
    let mut first = true;
    loop {
        while let Some(key) = key() {
            menu.key(key);
        }
        if let Some(((x, y), pressed)) = mouse.read() {
            menu.pointer(x, y, pressed);
        }
        let time = clock.now() - began;
        if let Some(choice) = menu.picked(time) {
            return Ok(choice);
        }
        let parts = menu.draw(time);
        screen.show(menu.pixels(), &parts)?;
        if std::mem::take(&mut first) {
            say(&format!("menu: showing, {:.1} ms after it started", clock.now() * 1e3));
        }
        boot::stall(TICK);
    }
}

/// What the firmware says of itself.
fn machine(size: (u32, u32)) -> String {
    let uefi = system::uefi_revision();
    let mut secure = [0];
    let vendor = VariableVendor::GLOBAL_VARIABLE;
    let secure = runtime::get_variable(cstr16!("SecureBoot"), &vendor, &mut secure).is_ok_and(|(v, _)| v == [1]);
    format!(
        "{} firmware · UEFI {}.{} · {} × {} · Secure Boot {}",
        system::firmware_vendor(),
        uefi.major(),
        uefi.minor() / 10,
        size.0,
        size.1,
        if secure { "on" } else { "off" }
    )
}

/// Writes a line to the serial port, if there's one.
fn say(line: &str) {
    use uefi::proto::console::serial::Serial;
    if let Ok(port) = boot::get_handle_for_protocol::<Serial>()
        && let Ok(mut port) = boot::open_protocol_exclusive::<Serial>(port)
    {
        let _ = port.write_exact(line.as_bytes());
        let _ = port.write_exact(b"\r\n");
    }
}

/// Seconds, by the processor's own counter.
struct Clock {
    start: u64,
    per_second: f64,
}

impl Clock {
    fn new() -> Clock {
        let start = tick_counter::start();
        let wait = Duration::from_millis(20);
        boot::stall(wait);
        Clock {
            start,
            per_second: (tick_counter::start() - start) as f64 / wait.as_secs_f64(),
        }
    }

    fn now(&self) -> f64 {
        (tick_counter::start() - self.start) as f64 / self.per_second
    }
}

/// The screen, through the firmware's Graphics Output Protocol.
struct Screen {
    output: ScopedProtocol<GraphicsOutput>,
    size: (u32, u32),
    /// A part of the picture, in the firmware's order of colors.
    part: Vec<BltPixel>,
}

impl Screen {
    fn open() -> uefi::Result<Screen> {
        let handle = boot::get_handle_for_protocol::<GraphicsOutput>()?;
        let output = boot::open_protocol_exclusive::<GraphicsOutput>(handle)?;
        let (w, h) = output.current_mode_info().resolution();
        Ok(Screen {
            output,
            size: (w as u32, h as u32),
            part: Vec::new(),
        })
    }

    /// Copies `parts` of the picture `pixels` to the screen.
    fn show(&mut self, pixels: &[u8], parts: &[(u32, u32, u32, u32)]) -> uefi::Result {
        let row = self.size.0 as usize * 4;
        for &(x, y, w, h) in parts {
            let (x, y, w, h) = (x as usize, y as usize, w as usize, h as usize);
            self.part.clear();
            for line in pixels[y * row..(y + h) * row].chunks_exact(row) {
                let line = line[x * 4..(x + w) * 4].as_chunks::<4>().0;
                self.part.extend(line.iter().map(|p| BltPixel::new(p[0], p[1], p[2])));
            }
            self.output.blt(BltOp::BufferToVideo {
                buffer: &self.part,
                src: BltRegion::Full,
                dest: (x, y),
                dims: (w, h),
            })?;
        }
        Ok(())
    }
}

/// The next key pressed, of those the menu knows.
fn key() -> Option<Key> {
    loop {
        let typed = system::with_stdin(|keys| keys.read_key()).ok()??;
        let key = match typed {
            Typed::Special(ScanCode::LEFT) => Key::Left,
            Typed::Special(ScanCode::RIGHT) => Key::Right,
            Typed::Special(ScanCode::UP) => Key::Up,
            Typed::Special(ScanCode::DOWN) => Key::Down,
            Typed::Printable(c) => match char::from(c) {
                '\r' | '\n' => Key::Enter,
                '\t' => Key::Tab,
                _ => continue,
            },
            Typed::Special(_) => continue,
        };
        return Some(key);
    }
}

/// The mice, and the touchscreens and tablets, which say where they are rather than how far they went.
struct Mouse {
    mice: Vec<ScopedProtocol<Pointer>>,
    tablets: Vec<ScopedProtocol<AbsolutePointer>>,
    size: (f32, f32),
    at: (f32, f32),
    down: bool,
}

impl Mouse {
    fn open(size: (u32, u32)) -> Mouse {
        let size = (size.0 as f32, size.1 as f32);
        Mouse {
            mice: all(),
            tablets: all(),
            size,
            at: (size.0 / 2.0, size.1 / 2.0),
            down: false,
        }
    }

    /// Where it is, and whether its button went down or came up, when anything changed.
    fn read(&mut self) -> Option<((f32, f32), Option<bool>)> {
        let mut down = None;
        for mouse in &mut self.mice {
            let resolution = mouse.mode().resolution_x.max(1) as f32;
            while let Ok(Some(state)) = mouse.read_state() {
                // Millimeters to pixels: about what a desktop does.
                let step = self.size.1 / 200.0 / resolution;
                self.at.0 = (self.at.0 + state.relative_movement_x as f32 * step).clamp(0.0, self.size.0 - 1.0);
                self.at.1 = (self.at.1 + state.relative_movement_y as f32 * step).clamp(0.0, self.size.1 - 1.0);
                down = Some(bool::from(state.left_button));
            }
        }
        for tablet in &mut self.tablets {
            let mode = *tablet.mode();
            while let Ok(Some(state)) = tablet.read_state() {
                let part = |at: u64, from: u64, to: u64| (at - from) as f32 / (to - from).max(1) as f32;
                self.at.0 = part(state.current_x, mode.absolute_min_x, mode.absolute_max_x) * self.size.0;
                self.at.1 = part(state.current_y, mode.absolute_min_y, mode.absolute_max_y) * self.size.1;
                down = Some(state.active_buttons & 1 != 0);
            }
        }
        let down = down?;
        let changed = (down != self.down).then_some(down);
        self.down = down;
        Some((self.at, changed))
    }
}

/// Every device the firmware has that can do `P`.
fn all<P: uefi::proto::ProtocolPointer>() -> Vec<ScopedProtocol<P>> {
    let handles = boot::find_handles::<P>().unwrap_or_default();
    handles
        .into_iter()
        .filter_map(|h| boot::open_protocol_exclusive::<P>(h).ok())
        .collect()
}

/// A system on one of the disks.
struct System {
    entry: Entry,
    disk: Handle,
    file: CString16,
}

/// Where systems keep the program that starts them.
const KNOWN: [(&str, &str); 6] = [
    ("Windows", r"\EFI\Microsoft\Boot\bootmgfw.efi"),
    ("Ubuntu", r"\EFI\ubuntu\shimx64.efi"),
    ("Fedora", r"\EFI\fedora\shimx64.efi"),
    ("Debian", r"\EFI\debian\shimx64.efi"),
    ("Arch Linux", r"\EFI\arch\grubx64.efi"),
    ("UEFI Shell", r"\EFI\tools\shellx64.efi"),
];

/// The systems on the disks: those at the places above, and each Linux in a file of its own (`\EFI\Linux\*.efi`).
fn systems() -> Vec<System> {
    let mut found = Vec::new();
    for (n, disk) in boot::find_handles::<SimpleFileSystem>()
        .unwrap_or_default()
        .into_iter()
        .enumerate()
    {
        let Ok(files) = boot::open_protocol_exclusive::<SimpleFileSystem>(disk) else {
            continue;
        };
        let mut files = FileSystem::from(files);
        let mut add = |name: &str, file: &str| {
            let Ok(file) = CString16::try_from(file) else { return };
            let entry = Entry {
                name: name.to_owned(),
                place: format!("Disk {}", n + 1),
            };
            found.push(System { entry, disk, file });
        };
        for (name, file) in KNOWN {
            if CString16::try_from(file).is_ok_and(|f| files.try_exists(&*f).unwrap_or(false)) {
                add(name, file);
            }
        }
        for file in files.read_dir(cstr16!(r"\EFI\Linux")).into_iter().flatten().flatten() {
            let file = file.file_name().to_string();
            if let Some(name) = file.strip_suffix(".efi") {
                add(name, &format!(r"\EFI\Linux\{file}"));
            }
        }
    }
    found
}

impl System {
    /// Starts it. It returns only if it couldn't, or the program ended. With Secure Boot on, the firmware checks its
    /// signature here.
    fn start(&self) -> uefi::Result {
        let mut bytes = Vec::new();
        let image = {
            let disk = boot::open_protocol_exclusive::<DevicePath>(self.disk)?;
            let mut path = DevicePathBuilder::with_vec(&mut bytes);
            for node in disk.node_iter() {
                path = path.push(&node).map_err(|_| Status::INVALID_PARAMETER)?;
            }
            let path = path
                .push(&FilePath { path_name: &self.file })
                .map_err(|_| Status::INVALID_PARAMETER)?;
            let device_path = path.finalize().map_err(|_| Status::INVALID_PARAMETER)?;
            let source = LoadImageSource::FromDevicePath {
                device_path,
                boot_policy: BootPolicy::ExactMatch,
            };
            boot::load_image(boot::image_handle(), source)?
        };
        boot::start_image(image)
    }
}

/// Times the menu on each screen size the firmware offers of these, and says so on the serial port.
#[cfg(feature = "bench")]
fn bench(clock: &Clock, systems: &[System]) {
    let entries: Vec<&Entry> = systems.iter().map(|s| &s.entry).collect();
    let was = Screen::open().map(|s| s.size);
    let set = |size: (u32, u32)| {
        let mut screen = Screen::open().ok()?;
        let mode = screen
            .output
            .modes()
            .find(|m| m.info().resolution() == (size.0 as usize, size.1 as usize))?;
        screen.output.set_mode(&mode).ok()?;
        screen.size = size;
        Some(screen)
    };
    for size in [(1280, 800), (1920, 1080), (2560, 1440), (3840, 2160)] {
        let Some(mut screen) = set(size) else {
            say(&format!("bench: no {}x{} here", size.0, size.1));
            continue;
        };
        let start = clock.now();
        let mut menu = Menu::new(&entries, &machine(size), size);
        let made = clock.now();
        let parts = menu.draw(0.0);
        let drawn = clock.now();
        let _ = screen.show(menu.pixels(), &parts);
        let shown = clock.now();
        let ms = |from: f64, to: f64| (to - from) * 1e3;
        say(&format!(
            "bench: {}x{} first picture: page {:.1} ms, draw {:.1} ms, copy {:.1} ms",
            size.0,
            size.1,
            ms(start, made),
            ms(made, drawn),
            ms(drawn, shown)
        ));
        // The focus moves four times, each with its transition, at a pretend 60 frames a second.
        let mut frames: Vec<(f64, f64)> = Vec::new();
        for i in 0..80 {
            if i % 20 == 0 {
                menu.key(if i < 40 { Key::Right } else { Key::Left });
            }
            let start = clock.now();
            let parts = menu.draw(1.0 + f64::from(i) / 60.0);
            let drawn = clock.now();
            let _ = screen.show(menu.pixels(), &parts);
            if !parts.is_empty() {
                frames.push((ms(start, drawn), ms(drawn, clock.now())));
            }
        }
        let total = |f: &(f64, f64)| f.0 + f.1;
        frames.sort_by(|a, b| total(a).total_cmp(&total(b)));
        let (middle, worst) = (frames[frames.len() / 2], frames[frames.len() - 1]);
        say(&format!(
            "bench: {}x{} moving, {} frames: middle draw {:.2} + copy {:.2} ms, slowest draw {:.2} + copy {:.2} ms",
            size.0,
            size.1,
            frames.len(),
            middle.0,
            middle.1,
            worst.0,
            worst.1
        ));
    }
    if let Ok(size) = was {
        set(size);
    }
    say("bench: done");
}
