//! A video of what every scene draws, so a number on the performance history page can be tied to the picture
//! that cost it: `--video DIR` runs each scene's first frames in Sprig, untimed, and writes them one after another
//! into `DIR/scenes.mp4`, each under a caption naming it, with `DIR/scenes.json` saying where each one starts.
//!
//! The preparation scenes are drawn by Sprig's CPU renderer from the document each frame updated; the
//! completed-frame scenes are the CPU backend's own pixels. Frames are piped to `ffmpeg` (built with libx264),
//! which must be on the path; no clock is read.

use std::cell::RefCell;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use sprig::{Document, Viewport};

/// The picture every frame is drawn into: a caption bar over the scene's top left.
const WIDTH: usize = 1600;
const CAPTION: usize = 64;
const HEIGHT: usize = CAPTION + 900;
/// The video's frame rate; a scene shown at fewer frames a second repeats each of its frames.
const FPS: usize = 30;
/// The shortest a scene is shown, in video frames: long enough to read its caption.
const SHORTEST: usize = 2 * FPS;
/// The video's width: the picture is scaled down to it.
const OUT_WIDTH: usize = 1280;

static RECORDING: AtomicBool = AtomicBool::new(false);

/// Whether a scene's frames are being recorded: false in every timed run.
#[inline]
pub fn recording() -> bool {
    RECORDING.load(Ordering::Relaxed)
}

/// A scene's place in the video.
struct Segment {
    suite: &'static str,
    scene: String,
    title: String,
    start: usize,
    frames: usize,
}

/// The scene being recorded.
struct Open {
    segment: Segment,
    /// How many video frames each of the scene's frames is shown for.
    repeat: usize,
    /// Where the scene's pixels start across: frames narrower than the picture are centered.
    left: usize,
    caption: Vec<u8>,
    /// The top of the last frame Sprig drew in a preparation scene, waiting for [`commit`]: its pixels, width
    /// and height.
    drawn: Option<(Vec<u8>, usize, usize)>,
}

struct Video {
    child: Child,
    stdin: Option<ChildStdin>,
    dir: PathBuf,
    picture: Vec<u8>,
    frames: usize,
    segments: Vec<Segment>,
    open: Option<Open>,
    renderer: sprig::paint::cpu::Renderer,
}

thread_local! {
    static VIDEO: RefCell<Option<Video>> = const { RefCell::new(None) };
}

/// Starts the video, written to `dir/scenes.mp4`.
pub fn start(dir: &Path) {
    std::fs::create_dir_all(dir).expect("the video's directory is made");
    let mut child = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(["-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{WIDTH}x{HEIGHT}")])
        .args(["-r", &FPS.to_string(), "-i", "-"])
        .args(["-vf", &format!("scale={OUT_WIDTH}:-2:flags=lanczos,format=yuv420p")])
        // A key frame every second, so the page can seek to any scene quickly.
        .args(["-c:v", "libx264", "-preset", "slow", "-crf", "26", "-g", &FPS.to_string()])
        .args(["-movflags", "+faststart", "-an"])
        .arg(dir.join("scenes.mp4"))
        .stdin(Stdio::piped())
        .spawn()
        .expect("--video needs ffmpeg (built with libx264) on the path");
    let stdin = child.stdin.take();
    let mut renderer = sprig::paint::cpu::Renderer::new();
    // Each frame draws the whole page and the video keeps its top left: slower than drawing only that
    // (`set_view`), but untimed, and it builds against earlier releases too, which is how they're measured.
    renderer.set_backdrop(sprig::style::values::Color::WHITE);
    VIDEO.with_borrow_mut(|v| {
        *v = Some(Video {
            child,
            stdin,
            dir: dir.to_owned(),
            picture: vec![255; WIDTH * HEIGHT * 4],
            frames: 0,
            segments: Vec::new(),
            open: None,
            renderer,
        });
    });
}

/// Starts a scene of `suite`: its frames, `width` pixels wide, are shown at `fps` a second under its `title`.
pub fn begin(suite: &'static str, scene: &str, title: &str, width: u32, fps: u32) {
    VIDEO.with_borrow_mut(|v| {
        let v = v.as_mut().expect("a video started");
        let suite_title = match suite {
            "prepare" => "preparing frames",
            _ => "completed frames, CPU renderer",
        };
        let caption = caption(&mut v.renderer, title, suite_title);
        v.open = Some(Open {
            segment: Segment {
                suite,
                scene: scene.to_owned(),
                title: title.to_owned(),
                start: v.frames,
                frames: 0,
            },
            repeat: (FPS / fps.max(1) as usize).max(1),
            left: WIDTH.saturating_sub(width as usize) / 2,
            caption,
            drawn: None,
        });
    });
    RECORDING.store(true, Ordering::Relaxed);
}

/// Finishes the scene: a short one holds its last frame until it's been shown long enough to read.
pub fn end() -> usize {
    RECORDING.store(false, Ordering::Relaxed);
    VIDEO.with_borrow_mut(|v| {
        let v = v.as_mut().expect("a video started");
        let Some(mut open) = v.open.take() else { return 0 };
        while open.segment.frames < SHORTEST {
            v.write();
            open.segment.frames += 1;
        }
        let frames = open.segment.frames;
        v.segments.push(open.segment);
        frames
    })
}

/// Finishes the video and writes `scenes.json`, where each scene starts and ends, in seconds.
pub fn finish() {
    VIDEO.with_borrow_mut(|v| {
        let mut v = v.take().expect("a video started");
        drop(v.stdin.take());
        let status = v.child.wait().expect("ffmpeg runs");
        assert!(status.success(), "ffmpeg failed writing the video");
        let seconds = |frames: usize| frames as f64 / FPS as f64;
        let segments: Vec<String> = v
            .segments
            .iter()
            .map(|s| {
                format!(
                    "  {{\"suite\": \"{}\", \"scene\": \"{}\", \"title\": \"{}\", \"start\": {}, \"end\": {}}}",
                    s.suite,
                    s.scene,
                    s.title,
                    seconds(s.start),
                    seconds(s.start + s.frames)
                )
            })
            .collect();
        let json = format!(
            "{{\"video\": \"scenes.mp4\", \"seconds\": {}, \"segments\": [\n{}\n]}}\n",
            seconds(v.frames),
            segments.join(",\n")
        );
        std::fs::write(v.dir.join("scenes.json"), json).expect("scenes.json is written");
    });
}

/// Draws the document's current frame, as the frame just updated it; [`commit`] adds it to the video.
pub fn sprig(doc: &mut Document) {
    VIDEO.with_borrow_mut(|v| {
        let Some(v) = v else { return };
        let Some((frame, engine)) = doc.current_with_engine() else {
            return;
        };
        let image = v.renderer.render(&frame.display_list, engine, None);
        // Only the rows the video shows are kept.
        let (w, h) = (image.width as usize, (image.height as usize).min(HEIGHT - CAPTION));
        let top = image.pixels[..w * h * 4].to_vec();
        if let Some(open) = &mut v.open {
            open.drawn = Some((top, w, h));
        }
    });
}

/// Adds the frame Sprig last drew to the video. Called after each of a preparation scene's frames, outside it.
pub fn commit() {
    VIDEO.with_borrow_mut(|v| {
        let Some(v) = v else { return };
        if let Some((pixels, w, h)) = v.open.as_mut().and_then(|o| o.drawn.take()) {
            v.push(&pixels, w, h);
        }
    });
}

/// Adds a frame of RGBA pixels to the video.
pub fn frame(image: &sprig::Image) {
    VIDEO.with_borrow_mut(|v| {
        if let Some(v) = v {
            v.push(&image.pixels, image.width as usize, image.height as usize);
        }
    });
}

impl Video {
    /// Draws the caption and a frame of `iw` by `ih` RGBA pixels into the picture, and writes it as many times as
    /// the scene's rate needs.
    fn push(&mut self, pixels: &[u8], iw: usize, ih: usize) {
        let Some(open) = &mut self.open else { return };
        self.picture.fill(255);
        self.picture[..open.caption.len()].copy_from_slice(&open.caption);
        let w = iw.min(WIDTH - open.left);
        for y in 0..ih.min(HEIGHT - CAPTION) {
            self.picture[((CAPTION + y) * WIDTH + open.left) * 4..][..w * 4]
                .copy_from_slice(&pixels[y * iw * 4..][..w * 4]);
        }
        // The video is opaque, as every frame is.
        for p in self.picture.as_chunks_mut::<4>().0 {
            p[3] = 255;
        }
        let repeat = open.repeat;
        open.segment.frames += repeat;
        for _ in 0..repeat {
            self.write();
        }
    }

    fn write(&mut self) {
        self.stdin
            .as_mut()
            .expect("an open video")
            .write_all(&self.picture)
            .expect("ffmpeg takes the frame");
        self.frames += 1;
    }
}

/// The caption bar's pixels, drawn by Sprig: the scene's title and its suite.
fn caption(renderer: &mut sprig::paint::cpu::Renderer, title: &str, suite: &str) -> Vec<u8> {
    let html = format!(
        "<body style=\"margin:0\"><div style=\"height:{CAPTION}px;box-sizing:border-box;padding:14px 24px;\
         background-color:#24292f;color:#ffffff;font-family:Inter;font-size:28px;line-height:36px;\
         font-weight:600\">{title}<span style=\"font-weight:400;color:#b6bfc8\"> \u{b7} {suite}</span></div></body>"
    );
    let mut doc = Document::from_html("caption.html", &html);
    doc.update(Viewport {
        width: WIDTH as f32,
        height: CAPTION as f32,
        auto_height: false,
    });
    let (frame, engine) = doc.current_with_engine().expect("the caption is laid out");
    let image = renderer.render(&frame.display_list, engine, None);
    let mut pixels = vec![255; WIDTH * CAPTION * 4];
    let w = (image.width as usize).min(WIDTH);
    for y in 0..(image.height as usize).min(CAPTION) {
        pixels[y * WIDTH * 4..][..w * 4].copy_from_slice(&image.pixels[y * image.width as usize * 4..][..w * 4]);
    }
    pixels
}
