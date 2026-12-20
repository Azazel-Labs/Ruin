//! Animated WebP through ffmpeg's libwebp, when it's installed: frames go to it raw on its standard input. libwebp
//! finds repeats across a frame and blends what changed, so its clips are a fraction of the built-in encoder's.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use super::webp::Quality;

/// An ffmpeg process taking raw RGBA frames and writing an animated WebP.
pub struct Ffmpeg {
    child: Child,
    out: PathBuf,
    finished: bool,
}

/// Whether `ffmpeg` is on the path and has libwebp's animation encoder.
pub fn available() -> bool {
    Command::new("ffmpeg")
        .args(["-hide_banner", "-encoders"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("libwebp_anim"))
}

impl Ffmpeg {
    /// Starts ffmpeg writing `out` from `width` x `height` frames at `fps`.
    pub fn start(out: &Path, width: u32, height: u32, fps: u32, quality: Quality) -> Result<Ffmpeg, String> {
        let size = format!("{width}x{height}");
        let rate = fps.to_string();
        let mut command = Command::new("ffmpeg");
        command
            .args(["-hide_banner", "-loglevel", "error", "-y"])
            .args([
                "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size, "-r", &rate, "-i", "-",
            ])
            .args(["-c:v", "libwebp_anim", "-loop", "0"]);
        match quality {
            // Lossless keeps UI's flat color and edges exactly; level 4 of 6 is most of the size for a fraction of the time.
            Quality::Lossless => command.args(["-lossless", "1", "-compression_level", "4", "-quality", "75"]),
            Quality::Lossy(q) => {
                command.args(["-lossless", "0", "-compression_level", "4", "-quality", &q.to_string()])
            }
        };
        let child = command
            .arg(out)
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| format!("can't start ffmpeg: {e}"))?;
        Ok(Ffmpeg {
            child,
            out: out.to_path_buf(),
            finished: false,
        })
    }

    /// Sends the next frame, `width * height * 4` bytes of opaque RGBA.
    pub fn frame(&mut self, rgba: &[u8]) -> Result<(), String> {
        let stdin = self.child.stdin.as_mut().ok_or("ffmpeg's input closed")?;
        stdin
            .write_all(rgba)
            .map_err(|e| format!("ffmpeg stopped taking frames: {e}"))
    }

    /// Ends the input and waits for ffmpeg to write the file.
    pub fn finish(mut self) -> Result<(), String> {
        self.finished = true;
        drop(self.child.stdin.take());
        let status = self.child.wait().map_err(|e| format!("ffmpeg: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("ffmpeg failed ({status})"))
        }
    }
}

/// A recording that stopped partway (a script step that failed) leaves no file behind and no ffmpeg running.
impl Drop for Ffmpeg {
    fn drop(&mut self) {
        if !self.finished {
            let _ = self.child.kill();
            let _ = self.child.wait();
            let _ = std::fs::remove_file(&self.out);
        }
    }
}
