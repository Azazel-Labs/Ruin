//! The `ruin` command.

use crate::samples::PageFrom;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, OnceLock};

use ruin::dom::diag;
use ruin::epaper::{Inks, Sheet};
use ruin::paint::vision::ColorVision;
use ruin::{
    ColorScheme, Diagnostic, Document, EnvVariables, MediaPreferences, MediaResolution, MediaScreen, PadKind, Platform,
    Severity, UpdateRate, User, Viewport,
};

mod canvases;
mod capture;
#[cfg(test)]
mod carousel_tests;
#[cfg(test)]
mod city_tests;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod deck_tests;
mod fmt;
mod gpu_time;
mod help;
mod inspect;
#[cfg(test)]
mod launch_tests;
mod letters;
#[cfg(test)]
mod level_editor_tests;
#[cfg(test)]
mod library_tests;
#[cfg(test)]
mod loot_tests;
mod lsp;
#[cfg(test)]
mod map_frames_tests;
mod messages;
#[cfg(test)]
mod notebook_tests;
#[cfg(test)]
mod novel_tests;
mod orbit3d;
#[cfg(test)]
mod orbits_scene_tests;
#[cfg(test)]
mod phone_tests;
mod playground;
#[cfg(test)]
mod radar_tests;
mod record;
mod rnx;
mod sample_files;
mod samples;
#[cfg(test)]
mod samples3d_tests;
#[cfg(test)]
mod scale_tests;
#[cfg(test)]
mod touch_tests;
mod upgrade;
#[cfg(test)]
mod widgets_sample_tests;

struct Args {
    command: String,
    page: Option<PathBuf>,
    out: Option<PathBuf>,
    viewport: Viewport,
    scale: f32,
    json: bool,
    /// `ruin check --access`: the accessibility lints too.
    access: bool,
    /// `ruin check --deck`: laid out on a Steam Deck's screen, with text too small to read there.
    deck: bool,
    /// `--pseudo`: in a made-up language, as long as a translation may be; `ruin check` warns of what it finds then.
    pseudo: bool,
    /// `ruin check --words`: the translations whose letters the page's fonts must have.
    words: Vec<PathBuf>,
    gpu: bool,
    overdraw: bool,
    browser: bool,
    size_given: bool,
    time: f64,
    port: Option<u16>,
    /// Who may look into what `view` shows, with `ruin inspect`, and the device `capture` captures from.
    remote: Option<inspect::Who>,
    cast: bool,
    cast_code: Option<String>,
    /// The device `capture` captures from, or the Ruin `upgrade` starts at.
    from: Option<String>,
    /// `ruin upgrade --write`: changes the files, rather than only saying how.
    write: bool,
    code: Option<String>,
    page_name: Option<String>,
    open: bool,
    export: Option<PathBuf>,
    system_fonts: bool,
    on_screen_keyboard: bool,
    keyboard_layout: Option<ruin::KeyboardLayout>,
    one_thread: bool,
    inspector_in_page: bool,
    event_driven: bool,
    renderer: ruin::window::Renderer,
    fps: bool,
    gpu_passes: bool,
    perf_overlay: bool,
    vsync: bool,
    record_fps: u32,
    seconds: Option<f64>,
    script: String,
    steps: String,
    quality: record::webp::Quality,
    cursor: bool,
    encoder: record::Encoder,
    capture: capture::CaptureArgs,
    look: Look,
    /// What a page in `.rnx` files is given.
    rnx: rnx::Given,
    fmt: fmt::Given,
}

/// Another system's look, to see on this one: `--platform`, `--color-scheme`, `--text-size`,
/// `--color-vision`, `--paper` and `--pad`.
#[derive(Clone, Copy, Debug, Default)]
struct Look {
    platform: Option<Platform>,
    color_scheme: Option<ColorScheme>,
    /// The user's text size over the usual one.
    text_size: Option<f32>,
    /// How the picture's colors are seen.
    color_vision: Option<ColorVision>,
    paper: Option<Inks>,
    /// The gamepad player 1 plays with.
    pad: Option<PadKind>,
}

impl Look {
    fn preferences(self) -> Option<MediaPreferences> {
        self.color_scheme.map(|color_scheme| MediaPreferences {
            color_scheme,
            ..MediaPreferences::default()
        })
    }

    /// Has `doc` look so, drawn at `scale` pixels to each of its own.
    fn apply(self, doc: &mut Document, scale: f32) {
        doc.set_media_resolution(MediaResolution::dppx(scale).unwrap_or_default());
        if self.platform.is_some() {
            doc.set_platform(self.platform);
        }
        if let Some(preferences) = self.preferences() {
            doc.set_media_preferences(preferences);
        }
        if let Some(text_scale) = self.text_size {
            doc.set_env_variables(EnvVariables {
                text_scale,
                ..doc.env_variables()
            });
        }
        if let Some(inks) = self.paper {
            let has_color = inks.0.iter().any(|[r, g, b]| r != g || g != b);
            doc.set_media_screen(MediaScreen {
                update: UpdateRate::Slow,
                monochrome: if has_color { 0 } else { inks.bits() as u8 },
                ..doc.media_screen()
            });
        }
        if self.pad.is_some() {
            doc.set_pad(User::FIRST, self.pad);
        }
    }
}

/// The colors electronic paper comes in, by the names `--paper` takes.
const PAPERS: [(&str, Inks); 6] = [
    ("bw", Inks::BLACK_AND_WHITE),
    ("grays", Inks::GRAYS),
    ("red", Inks::RED),
    ("yellow", Inks::YELLOW),
    ("red-yellow", Inks::RED_AND_YELLOW),
    ("six", Inks::SIX),
];

/// Leaves a picture only a panel's colors.
fn on_paper(image: &mut ruin::paint::cpu::Image, inks: Inks) {
    let mut sheet = Sheet::new(image.width, image.height, inks);
    sheet.draw(&image.pixels, inks, sheet.area());
    for (i, pixel) in image.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let i = i as u32;
        let ink = inks.0[sheet.get(i % image.width, i / image.width) as usize];
        pixel[..3].copy_from_slice(&ink);
    }
}

fn parse_size(s: &str) -> Option<Viewport> {
    let (w, h) = s.split_once(['x', 'X'])?;
    let width: f32 = w.parse().ok().filter(|v: &f32| *v > 0.0)?;
    if h == "auto" {
        return Some(Viewport {
            width,
            height: width * 0.75,
            auto_height: true,
        });
    }
    let height: f32 = h.parse().ok().filter(|v: &f32| *v > 0.0)?;
    Some(Viewport {
        width,
        height,
        auto_height: false,
    })
}

/// Reads the command line after the program's name. `ruin <command> --help` is read as `ruin help <command>`.
fn parse_args(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let command = it.next().ok_or_else(|| help::USAGE.to_string())?;
    help::check_command(&command)?;
    let mut args = Args {
        command,
        page: None,
        out: None,
        viewport: parse_size("800xauto").expect("default size"),
        scale: 1.0,
        json: false,
        access: false,
        deck: false,
        pseudo: false,
        words: Vec::new(),
        gpu: false,
        overdraw: false,
        browser: false,
        size_given: false,
        time: 0.0,
        port: None,
        remote: None,
        cast: false,
        cast_code: None,
        from: None,
        write: false,
        code: None,
        page_name: None,
        open: true,
        export: None,
        system_fonts: false,
        on_screen_keyboard: false,
        keyboard_layout: None,
        one_thread: false,
        inspector_in_page: false,
        event_driven: false,
        renderer: ruin::window::Renderer::Auto,
        fps: false,
        gpu_passes: false,
        perf_overlay: false,
        vsync: true,
        record_fps: 30,
        seconds: None,
        script: String::new(),
        steps: String::new(),
        quality: record::webp::Quality::Lossless,
        encoder: record::Encoder::Auto,
        cursor: true,
        capture: capture::CaptureArgs {
            frames: 30,
            top: 10,
            ..Default::default()
        },
        look: Look::default(),
        rnx: rnx::Given::default(),
        fmt: fmt::Given::default(),
    };
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--out" => args.out = Some(it.next().ok_or("-o needs a file")?.into()),
            "--size" => {
                let v = it.next().ok_or("--size needs WxH or Wxauto")?;
                args.viewport = parse_size(&v).ok_or_else(|| format!("bad --size `{v}`: expected WxH or Wxauto"))?;
                args.size_given = true;
            }
            "--scale" => {
                let v = it.next().ok_or("--scale needs a number")?;
                args.scale = v
                    .parse()
                    .ok()
                    .filter(|s: &f32| *s > 0.0 && *s <= 8.0)
                    .ok_or_else(|| format!("bad --scale `{v}`: expected a number from 0 to 8"))?;
            }
            "--prop" => args.rnx.prop(&it.next().ok_or("--prop needs name=value")?)?,
            "--in" => args.rnx.page = Some(it.next().ok_or("--in needs a page")?.into()),
            "--time" => {
                let v = it.next().ok_or("--time needs a number of seconds")?;
                args.time = v
                    .parse()
                    .ok()
                    .filter(|t: &f64| t.is_finite() && *t >= 0.0)
                    .ok_or_else(|| format!("bad --time `{v}`: expected seconds, 0 or more"))?;
            }
            "--port" => {
                let v = it.next().ok_or("--port needs a number")?;
                let port = v
                    .parse()
                    .map_err(|_| format!("bad --port `{v}`: expected a number from 0 to 65535"))?;
                args.port = Some(port);
            }
            "--fps" if args.command == "record" => {
                let v = it.next().ok_or("--fps needs a number")?;
                args.record_fps = v
                    .parse()
                    .ok()
                    .filter(|f: &u32| (1..=120).contains(f))
                    .ok_or_else(|| format!("bad --fps `{v}`: expected 1 to 120"))?;
            }
            "--seconds" => {
                let v = it.next().ok_or("--seconds needs a number")?;
                args.seconds = Some(
                    v.parse()
                        .ok()
                        .filter(|t: &f64| t.is_finite() && *t > 0.0 && *t <= 600.0)
                        .ok_or_else(|| format!("bad --seconds `{v}`: expected more than 0, up to 600"))?,
                );
            }
            "--script" => {
                let path = it.next().ok_or("--script needs a file")?;
                args.script = std::fs::read_to_string(&path).map_err(|e| format!("can't read {path}: {e}"))?;
            }
            "--do" => args.steps = it.next().ok_or("--do needs steps")?,
            "--quality" => {
                let v = it.next().ok_or("--quality needs a number")?;
                let q = v
                    .parse()
                    .ok()
                    .filter(|q: &u8| (1..=100).contains(q))
                    .ok_or_else(|| format!("bad --quality `{v}`: expected 1 to 100"))?;
                args.quality = record::webp::Quality::Lossy(q);
            }
            "--no-cursor" => args.cursor = false,
            "--frames" => {
                let v = it.next().ok_or("--frames needs a number")?;
                args.capture.frames = v
                    .parse()
                    .ok()
                    .filter(|n: &u32| (1..=10_000).contains(n))
                    .ok_or_else(|| format!("bad --frames `{v}`: expected 1 to 10000"))?;
            }
            "--frame" => {
                let v = it.next().ok_or("--frame needs a recorded frame's number")?;
                let n = v.parse().map_err(|_| format!("bad --frame `{v}`: expected a number"))?;
                args.capture.frame = Some(n);
            }
            "--top" => {
                let v = it.next().ok_or("--top needs a number")?;
                args.capture.top = v.parse().map_err(|_| format!("bad --top `{v}`: expected a number"))?;
            }
            "--draw" => {
                let v = it.next().ok_or("--draw needs a draw's number")?;
                args.capture.draw = Some(v.parse().map_err(|_| format!("bad --draw `{v}`: expected a number"))?);
            }
            "--pixel" => {
                let (x, y) = (it.next(), it.next());
                let parse = |v: Option<String>| v.and_then(|v| v.parse::<u32>().ok());
                args.capture.pixel = Some((
                    parse(x).ok_or("--pixel needs X Y")?,
                    parse(y).ok_or("--pixel needs X Y")?,
                ));
            }
            "--png" => args.capture.png = Some(it.next().ok_or("--png needs a file")?.into()),
            "--heat" => args.capture.heat = Some(it.next().ok_or("--heat needs a file")?.into()),
            "--gpu-time" => args.capture.gpu_time = true,
            "--gpu-passes" => args.gpu_passes = true,
            "--perf-overlay" => args.perf_overlay = true,
            "--orbit" => {
                let v = it.next().ok_or("--orbit needs degrees a frame")?;
                let degrees = v
                    .parse()
                    .ok()
                    .filter(|d: &f32| d.is_finite())
                    .ok_or_else(|| format!("bad --orbit `{v}`: expected degrees a frame"))?;
                args.capture.orbit.get_or_insert_with(orbit3d::Orbit::default).degrees = degrees;
            }
            "--orbit-frames" => {
                let v = it.next().ok_or("--orbit-frames needs a number")?;
                let frames = v
                    .parse()
                    .ok()
                    .filter(|n: &u32| (1..=10_000).contains(n))
                    .ok_or_else(|| format!("bad --orbit-frames `{v}`: expected 1 to 10000"))?;
                args.capture.orbit.get_or_insert_with(orbit3d::Orbit::default).frames = frames;
            }
            "--orbit-cpu" => {
                args.capture.orbit.get_or_insert_with(orbit3d::Orbit::default).cpu = true;
            }
            "--orbit-change" => {
                let v = it.next().ok_or("--orbit-change needs what changes")?;
                let change = orbit3d::Change::parse(&v)
                    .ok_or_else(|| format!("bad --orbit-change `{v}`: expected same, moved, recolored or added"))?;
                args.capture.orbit.get_or_insert_with(orbit3d::Orbit::default).change = Some(change);
            }
            "--encoder" => {
                args.encoder = match it.next().as_deref() {
                    Some("auto") => record::Encoder::Auto,
                    Some("ffmpeg") => record::Encoder::Ffmpeg,
                    Some("builtin") => record::Encoder::Builtin,
                    _ => return Err("--encoder needs auto, ffmpeg or builtin".into()),
                }
            }
            "--remote" => args.remote = Some(inspect::Who::Here),
            "--remote-network" => args.remote = Some(inspect::Who::Network),
            "--cast" => args.cast = true,
            "--cast-network" => args.cast_code = Some(it.next().ok_or("--cast-network needs a code")?),
            "--from" if args.command == "upgrade" => {
                args.from = Some(it.next().ok_or("--from needs a version, such as 0.220")?)
            }
            "--write" if args.command == "upgrade" => args.write = true,
            "--from" => args.from = Some(it.next().ok_or("--from needs a device's address")?),
            "--code" => args.code = Some(it.next().ok_or("--code needs the code the device shows")?),
            "--page" => args.page_name = Some(it.next().ok_or("--page needs a page's name")?),
            "--no-open" => args.open = false,
            "--export" => args.export = Some(it.next().ok_or("--export needs a directory")?.into()),
            "--check" if args.command == "fmt" => args.fmt.check = true,
            "--width" if args.command == "fmt" => {
                let v = it.next().ok_or("--width needs a number of characters")?;
                let width = v.parse().ok().filter(|w| (20..=1000).contains(w));
                args.fmt.width = Some(width.ok_or_else(|| format!("bad --width `{v}`: expected 20 to 1000"))?);
            }
            // What editors give every one of these: it's the only way there is.
            "--stdio" if args.command == "lsp" => {}
            "-" if args.command == "fmt" => args.fmt.input = true,
            "--json" => args.json = true,
            "--access" => args.access = true,
            "--deck" => args.deck = true,
            "--pseudo" => args.pseudo = true,
            "--words" if args.command == "check" => {
                args.words.push(
                    it.next()
                        .ok_or("--words needs a translation file, or a folder of them")?
                        .into(),
                );
            }
            "--gpu" => args.gpu = true,
            "--overdraw" => args.overdraw = true,
            "--browser" => args.browser = true,
            "--system-fonts" => args.system_fonts = true,
            "--on-screen-keyboard" => args.on_screen_keyboard = true,
            "--keyboard-layout" => {
                let name = it.next().ok_or("--keyboard-layout needs a layout's name")?;
                let names: Vec<&str> = ruin::KeyboardLayout::ALL.iter().map(|l| l.name()).collect();
                args.keyboard_layout = Some(
                    ruin::KeyboardLayout::from_name(&name)
                        .ok_or_else(|| format!("no keyboard layout `{name}`; there are {}", names.join(", ")))?,
                );
            }
            "--platform" => {
                let name = it.next().ok_or("--platform needs a system's name")?;
                let names: Vec<&str> = Platform::ALL.iter().map(|p| p.name()).collect();
                args.look.platform = Some(
                    Platform::from_name(&name)
                        .ok_or_else(|| format!("no platform `{name}`; there are {}", names.join(", ")))?,
                );
            }
            "--paper" => {
                let name = it.next().ok_or("--paper needs a panel's colors")?;
                let names: Vec<&str> = PAPERS.iter().map(|p| p.0).collect();
                let found = PAPERS.iter().find(|p| p.0 == name);
                args.look.paper = Some(
                    found
                        .ok_or_else(|| format!("no paper `{name}`; there are {}", names.join(", ")))?
                        .1,
                );
            }
            "--pad" => {
                let name = it.next().ok_or("--pad needs a kind of gamepad")?;
                let names: Vec<&str> = PadKind::ALL.iter().map(|p| p.name()).collect();
                args.look.pad = Some(
                    PadKind::from_name(&name)
                        .ok_or_else(|| format!("no gamepad `{name}`; there are {}", names.join(", ")))?,
                );
            }
            "--color-scheme" => {
                args.look.color_scheme = match it.next().as_deref() {
                    Some("light") => Some(ColorScheme::Light),
                    Some("dark") => Some(ColorScheme::Dark),
                    _ => return Err("--color-scheme needs light or dark".into()),
                };
            }
            "--text-size" => {
                let size = it.next().and_then(|s| s.parse().ok());
                args.look.text_size = Some(
                    size.filter(|s| (0.25..=8.0).contains(s))
                        .ok_or("--text-size needs how many times the usual size, from 0.25 to 8")?,
                );
            }
            "--color-vision" => {
                let name = it.next().ok_or("--color-vision needs a kind of color blindness")?;
                let names = ColorVision::ALL.map(ColorVision::name).join(", ");
                args.look.color_vision =
                    Some(ColorVision::from_name(&name).ok_or_else(|| format!("no `{name}`; there are {names}"))?);
            }
            "--one-thread" => args.one_thread = true,
            "--inspector-in-page" => args.inspector_in_page = true,
            "--event-driven" => args.event_driven = true,
            "--renderer" => {
                args.renderer = match it.next().as_deref() {
                    Some("auto") => ruin::window::Renderer::Auto,
                    Some("gpu") => ruin::window::Renderer::Gpu,
                    Some("software") => ruin::window::Renderer::Software,
                    _ => return Err("--renderer needs auto, gpu or software".into()),
                };
            }
            "--fps" => args.fps = true,
            "--vsync" => args.vsync = true,
            "--no-vsync" => args.vsync = false,
            "--help" | "-h" => {
                args.page = Some(std::mem::replace(&mut args.command, "help".into()).into());
                return Ok(args);
            }
            s if s.starts_with('-') => {
                return Err(help::mistake(&args.command, &format!("unknown option `{s}`")));
            }
            _ if args.command == "fmt" => args.fmt.paths.push(a.into()),
            _ if args.page.is_none() => args.page = Some(a.into()),
            _ => return Err(help::mistake(&args.command, &format!("unexpected argument `{a}`"))),
        }
    }
    if args.deck {
        if !args.size_given {
            let (width, height) = ruin::DECK_SCREEN;
            args.viewport = Viewport {
                width: width / args.scale,
                height: height / args.scale,
                auto_height: false,
            };
        }
        args.look.pad.get_or_insert(PadKind::SteamDeck);
    }
    if args.look.color_vision.is_some() && !matches!(args.command.as_str(), "render" | "view") {
        return Err("--color-vision is for `ruin render` and `ruin view`".into());
    }
    Ok(args)
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}", e.trim_end());
            return ExitCode::from(2);
        }
    };
    let has_rnx = matches!(&*args.command, "fmt" | "lsp")
        || (args.command != "view" && args.page.as_deref().is_some_and(rnx::is_one));
    let ran = if has_rnx {
        rnx::with_room(|| run(args))
    } else {
        run(args)
    };
    match ran {
        Ok(code) => code,
        Err(e) => {
            eprintln!("ruin: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Args) -> Result<ExitCode, String> {
    match args.command.as_str() {
        "spec" => {
            println!("{}", ruin::spec_json());
            Ok(ExitCode::SUCCESS)
        }
        "--version" | "-V" | "version" => {
            println!("ruin {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        "help" | "--help" | "-h" => {
            match &args.page {
                Some(command) => print!("{}", help::command(&command.to_string_lossy())?),
                None => print!("{}", help::USAGE),
            }
            Ok(ExitCode::SUCCESS)
        }
        "playground" => {
            if let Some(page) = &args.page {
                let got = format!("playground takes no page (got `{}`)", page.display());
                return Err(help::mistake("playground", &got));
            }
            match &args.export {
                Some(dir) => playground::export(dir)?,
                None => playground::serve(args.port.unwrap_or(8642), |url| {
                    if args.open {
                        playground::open_in_browser(url);
                    }
                })?,
            }
            Ok(ExitCode::SUCCESS)
        }
        "view" => view(args),
        "record" => record(&args),
        "inspect" => {
            inspect::run(&args)?;
            Ok(ExitCode::SUCCESS)
        }
        "capture" => {
            capture::run(&args)?;
            Ok(ExitCode::SUCCESS)
        }
        "render" | "check" | "dump" => draw(&args),
        "cook" => cook(&args),
        "fmt" => fmt::run(&args.fmt),
        "lsp" => lsp::run(),
        "upgrade" => upgrade::run(args.page.as_deref(), args.from.as_deref(), args.write),
        "messages" => messages::run(&args),
        other => Err(help::unknown_command(other)),
    }
}

// Each command is a function of its own, so that none takes the stack the others would: see `view`.

/// How `ruin view` opens its window on `page`.
fn view_options(args: Args, page: &Path) -> Result<ruin::window::Options, String> {
    let mut options = ruin::window::Options::default();
    if args.size_given {
        options.size = (args.viewport.width, args.viewport.height);
    }
    if args.look.pad.is_some() {
        return Err("view shows the buttons of the gamepad you use; `ruin render` takes --pad".into());
    }
    options.system_fonts = args.system_fonts;
    options.on_screen_keyboard = args.on_screen_keyboard;
    options.keyboard_layout = args.keyboard_layout.unwrap_or_default();
    options.threads = !args.one_thread;
    options.inspector_window = !args.inspector_in_page;
    options.event_driven = args.event_driven;
    options.renderer = args.renderer;
    options.platform = args.look.platform;
    options.media_preferences = args.look.preferences();
    options.text_scale = args.look.text_size;
    options.color_vision = args.look.color_vision;
    options.effects = samples::effects();
    options.layouts = samples::layouts();
    options.fallback_fonts = samples::fallback_fonts().to_vec();
    options.show_fps = args.fps;
    options.gpu_passes = args.gpu_passes;
    options.perf_overlay = args.perf_overlay;
    options.perf_overlay_key = Some("Ctrl+Shift+P".into());
    options.vsync = args.vsync;
    if let Some(who) = args.remote {
        inspect::listen(&mut options, who, args.port)?;
    }
    options.cast = match &args.cast_code {
        Some(code) => Some(ruin::cast::Listen::Network {
            port: args.port.unwrap_or(ruin::cast::PORT),
            code: code.clone(),
        }),
        None => args
            .cast
            .then(|| ruin::cast::Listen::Here(args.port.unwrap_or(ruin::cast::PORT))),
    };
    // A viewer's window: Escape closes it, and what the page's controls do is printed.
    options.escape_closes = true;
    options.log_events = true;
    let file = page
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    options.title = Some(format!("{file} - Ruin"));
    Ok(options)
}

/// `ruin view`. An unoptimized build keeps room on the stack for all that a function's branches hold, and on Windows the
/// main thread, which opens the window and the GPU's driver from here, has 1 MB of it.
fn view(args: Args) -> Result<ExitCode, String> {
    let page = args
        .page
        .clone()
        .ok_or_else(|| help::mistake("view", "view needs a page"))?;
    let given = args.rnx.clone();
    let mut options = view_options(args, &page)?;
    if rnx::is_one(&page) {
        std::fs::metadata(&page).map_err(|e| format!("can't read {}: {e}", page.display()))?;
        ruin::rnx::App::run(move || given.app(&page).overlay(true), options)?;
        return Ok(ExitCode::SUCCESS);
    }
    let name = page.to_string_lossy().into_owned();
    // A sample built from Rust, unless there's a file by that name, or one of Ruin's own examples a small
    // app drives (which isn't reloaded when its file changes).
    let built = samples::SAMPLES.iter().any(|(n, html)| *n == name && html.is_empty()) && !page.exists();
    let app_name = samples::app_name(&page, PageFrom::when(built)).filter(|n| samples::has_app(n));
    if let Some(name) = app_name {
        let doc = if built {
            samples::document(&name, "")
        } else {
            let mut doc = Document::open(&page).map_err(|e| format!("can't read {}: {e}", page.display()))?;
            samples::add_fallback_fonts(&mut doc);
            doc
        };
        // The app's canvases, once the page's thread has made it.
        let canvases = Arc::new(OnceLock::new());
        options.canvases = Some(ruin::window::SharedCanvases::new(canvases::Window(canvases.clone())));
        let make = move |doc: &mut Document, _: &mut ruin::window::AppFrame<'_>| -> ruin::window::FrameFn {
            doc.set_event_log(true);
            let mut app = samples::app(&name, doc).expect("a sample with an app");
            if let Some(drawn) = app.canvases(doc) {
                _ = canvases.set(drawn);
            }
            Box::new(move |doc, frame| app.frame(doc, frame.time()))
        };
        ruin::window::run_app(page.to_string_lossy().as_ref(), doc, options, Box::new(make))?;
    } else {
        ruin::window::run(&page, options)?;
    }
    Ok(ExitCode::SUCCESS)
}

/// `ruin cook`.
fn cook(args: &Args) -> Result<ExitCode, String> {
    let from = args
        .page
        .as_ref()
        .ok_or_else(|| help::mistake("cook", "cook needs a page, or a folder of them"))?;
    let made =
        ruin::cook::folder(from, args.out.as_deref()).map_err(|e| format!("can't cook {}: {e}", from.display()))?;
    if made.is_empty() {
        return Err(format!("there's no page in {}", from.display()));
    }
    for page in &made {
        if !page.problems.is_empty() {
            eprintln!("{}", page.problems.trim_end());
        }
        println!("wrote {}", page.cooked.display());
    }
    Ok(match made.iter().any(|p| p.has_errors) {
        true => ExitCode::FAILURE,
        false => ExitCode::SUCCESS,
    })
}

/// `ruin record`.
fn record(args: &Args) -> Result<ExitCode, String> {
    let page = args
        .page
        .clone()
        .ok_or_else(|| help::mistake("record", "record needs a page"))?;
    let viewport = if args.size_given {
        args.viewport
    } else {
        parse_size("960x600").expect("record's size")
    };
    record::run(&record::Options {
        page,
        out: args.out.clone(),
        viewport,
        scale: args.scale,
        fps: args.record_fps,
        seconds: args.seconds,
        script: format!("{}\n{}", args.script, args.steps),
        quality: args.quality,
        cursor: args.cursor,
        system_fonts: args.system_fonts,
        on_screen_keyboard: args.on_screen_keyboard,
        keyboard_layout: args.keyboard_layout,
        gpu: args.gpu,
        encoder: args.encoder,
        look: args.look,
        rnx: args.rnx.clone(),
    })?;
    Ok(ExitCode::SUCCESS)
}

/// `ruin render`, `ruin check` and `ruin dump`: a page drawn once.
fn draw(args: &Args) -> Result<ExitCode, String> {
    let page = args
        .page
        .clone()
        .ok_or_else(|| help::mistake(&args.command, &format!("{} needs a page", args.command)))?;
    let name = page.to_string_lossy().into_owned();
    let built = samples::SAMPLES.iter().any(|(n, html)| *n == name && html.is_empty()) && !page.exists();
    let mut browser = None;
    let mut rnx = None;
    let mut own = if rnx::is_one(&page) {
        let (doc, page) = args.rnx.open(&page)?;
        rnx = Some(page);
        Some(doc)
    } else if args.browser {
        use ruin::components::browser::{Browser, url};
        let address = if url::scheme(&name).is_some_and(|s| s == "http" || s == "https") {
            name.clone()
        } else {
            let full = std::path::absolute(&page).map_err(|e| format!("can't find {}: {e}", page.display()))?;
            url::file_url(&full)
        };
        let mut b = Browser::web();
        b.navigate(&address).map_err(|e| format!("can't read {name}: {e}"))?;
        browser = Some(b);
        None
    } else if built {
        Some(samples::document(&name, ""))
    } else {
        Some(Document::open(&page).map_err(|e| format!("can't read {}: {e}", page.display()))?)
    };
    let doc = match (&mut own, &mut browser) {
        (Some(doc), _) => doc,
        (None, Some(b)) => b.document_mut(),
        (None, None) => unreachable!("a page or a browser"),
    };
    doc.set_system_fonts(args.system_fonts);
    args.look.apply(doc, args.scale);
    samples::add_fallback_fonts(doc);
    doc.set_effects(samples::effects());
    doc.set_layouts(samples::layouts());
    // A sample built from Rust runs a few frames first, as in a window: what it lays out one frame (a
    // popup's place, a log's lines in view) it reads back the next.
    let mut canvases = None;
    let app = (!args.browser)
        .then(|| samples::app_name(&page, PageFrom::when(built)))
        .flatten()
        .and_then(|n| samples::app(&n, doc));
    if let Some(mut app) = app {
        canvases = app.canvases(doc);
        for _ in 0..4 {
            app.frame(doc, args.time);
            doc.update(args.viewport);
        }
    }
    let own = rnx.map(|mut page| page.mistakes(doc, args.viewport));
    if args.pseudo && args.command != "check" {
        doc.show_pseudo();
    }
    // Loaded at 0 s, when its animations start, and drawn `--time` seconds on.
    if args.time > 0.0 {
        doc.update(args.viewport);
        doc.set_time(args.time);
    }
    let frame = doc.frame(args.viewport);
    let mut diagnostics = if own.is_some() { vec![] } else { doc.diagnostics() };
    diagnostics.extend(frame.diagnostics.iter().cloned());
    if args.command == "check" {
        diagnostics.extend(doc.lints());
        diagnostics.extend(upgrade::old_names(doc));
        diagnostics.extend(doc.mark_lints(args.viewport));
    }
    if args.access {
        doc.update(args.viewport);
        diagnostics.extend(doc.access_lints(User::FIRST));
    }
    if args.command == "check"
        && let Some(size) = args.look.text_size
    {
        diagnostics.extend(doc.text_size_lints(args.viewport, size));
    }
    if args.deck {
        doc.update(args.viewport);
        diagnostics.extend(doc.small_text_lints(ruin::DECK_TEXT_HEIGHT / args.scale));
    }
    diagnostics.extend(letters::lints(doc, &args.words)?);
    // It plays the page on.
    if args.access {
        diagnostics.extend(doc.flash_lints(args.viewport, 5.0));
    }
    // Last, as it leaves the page in the made-up language.
    if args.pseudo && args.command == "check" {
        diagnostics.extend(doc.translation_lints(args.viewport));
    }
    // In one list with those of its files, where the page has any.
    let (mut all, mut sources) = own.unwrap_or_default();
    for d in diagnostics {
        let source = sources.push(doc.sources().get(d.source).clone());
        all.push(Diagnostic { source, ..d });
    }
    let diagnostics = all;
    let errors = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    match args.command.as_str() {
        "check" => {
            if args.json {
                println!("{}", diag::render_json(&diagnostics, &sources));
            } else {
                print!("{}", diag::render_text(&diagnostics, &sources));
                let warnings = diagnostics.len() - errors;
                println!(
                    "{}: {errors} error{}, {warnings} warning{}",
                    page.display(),
                    s(errors),
                    s(warnings)
                );
            }
            Ok(if errors > 0 {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        "dump" => {
            if args.json {
                println!("{}", doc.dump_json(&frame));
            } else {
                print!("{}", doc.dump(&frame));
            }
            Ok(ExitCode::SUCCESS)
        }
        _ => {
            eprint!("{}", diag::render_text(&diagnostics, &sources));
            let out = args.out.clone().unwrap_or_else(|| page.with_extension("png"));
            if out.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("svg")) {
                if args.gpu || args.overdraw || args.look.paper.is_some() || args.look.color_vision.is_some() {
                    return Err(
                        "SVG output cannot be combined with --gpu, --overdraw, --paper or --color-vision".into(),
                    );
                }
                let list = frame.display_list.scaled(args.scale);
                let svg = ruin::svg::render_with(&list, doc.engine_mut(), &mut |slot| {
                    canvases.as_deref()?.paint(slot, list.time, args.scale)
                })
                .map_err(|e| e.to_string())?;
                std::fs::write(&out, svg).map_err(|e| format!("can't write {}: {e}", out.display()))?;
                eprintln!("wrote {}", out.display());
                return Ok(ExitCode::SUCCESS);
            }
            let mut image = if args.gpu || args.overdraw {
                let (device, queue) = ruin::gpu::headless_device().ok_or("no GPU adapter for --gpu")?;
                let mut renderer = ruin::gpu::Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
                let list = frame.display_list.scaled(args.scale);
                let canvases = canvases.as_deref();
                let mut image = canvases::gpu_image(
                    &mut renderer,
                    (&device, &queue),
                    &list,
                    doc.engine_mut(),
                    canvases,
                    args.scale,
                );
                if args.overdraw {
                    eprint!("{}", renderer.core().frame_stats());
                    let map = renderer.core().overdraw();
                    eprintln!("most shaded pixel: {} times", map.max());
                    (image.width, image.height) = map.size;
                    image.pixels = map.heat_map();
                }
                image
            } else if let Some(canvases) = canvases.as_deref() {
                let list = frame.display_list.scaled(args.scale);
                canvases::cpu_image(&list, doc.engine_mut(), Some(canvases), args.scale)
            } else {
                doc.render(&frame, args.scale)
            };
            // On white, as a browser shows a page.
            image.over(ruin::style::values::Color::WHITE);
            if let Some(vision) = args.look.color_vision {
                vision.show(&mut image);
            }
            if let Some(inks) = args.look.paper {
                on_paper(&mut image, inks);
            }
            write_png(&out, image.width, image.height, &image.pixels)?;
            eprintln!("wrote {} ({}x{})", out.display(), image.width, image.height);
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn s(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

pub(crate) fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("can't create {}: {e}", path.display()))?;
    encode_png(
        std::io::BufWriter::new(file),
        width,
        height,
        rgba,
        png::Compression::Balanced,
    )
    .map_err(|e| format!("can't write {}: {e}", path.display()))
}

/// Encodes an RGBA8 image as a PNG into `out`.
fn encode_png(
    out: impl std::io::Write,
    width: u32,
    height: u32,
    rgba: &[u8],
    compression: png::Compression,
) -> Result<(), String> {
    let mut enc = png::Encoder::new(out, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(compression);
    let mut w = enc.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(rgba).map_err(|e| e.to_string())?;
    w.finish().map_err(|e| e.to_string())
}
