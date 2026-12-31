//! Draws the page for a screen of ink, and takes fingers and buttons to the app.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use ruin::paint::cpu;
use ruin::{Document, FrameDelta, Input, MediaResolution, Mirror, Pointer, User, Viewport};

use crate::ink::{Ink, Screen};
use crate::reader::{Button, Reader, Touch};

/// How wide every page is laid out, in CSS pixels: half of the reMarkable's screen, where a letter is then as big as on
/// paper. A Kobo's page is as wide, and drawn smaller.
const WIDTH: f32 = 702.0;
/// How long after the last finger what was shown quickly gets its grays.
const SETTLE: Duration = Duration::from_millis(400);

/// What the e-reader's own reader heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// A finger, in the screen's dots.
    Touch(Touch),
    Button(Button),
}

/// The page, the app and the screen.
pub struct Shown<S> {
    pub doc: Document,
    pub reader: Reader,
    pub screen: S,
    view: Viewport,
    scale: f32,
    ink: Ink,
    delta: FrameDelta,
    mirror: Mirror,
    renderer: cpu::Renderer,
    began: Instant,
}

impl<S: Screen> Shown<S> {
    pub fn new(mut doc: Document, reader: Reader, screen: S) -> Shown<S> {
        let size = screen.size();
        let scale = size.0 as f32 / WIDTH;
        if let Some(resolution) = MediaResolution::dppx(scale) {
            doc.set_media_resolution(resolution);
        }
        Shown {
            doc,
            reader,
            view: Viewport {
                width: WIDTH,
                height: size.1 as f32 / scale,
                auto_height: false,
            },
            scale,
            ink: Ink::new(size),
            screen,
            delta: FrameDelta::default(),
            mirror: Mirror::default(),
            renderer: cpu::Renderer::default(),
            began: Instant::now(),
        }
    }

    pub fn hear(&mut self, heard: Heard) {
        let touch = match heard {
            Heard::Button(button) => return self.reader.button(&mut self.doc, button),
            Heard::Touch(touch) => touch,
        };
        let scale = self.scale;
        let touch = match touch {
            Touch::Down(x, y) => Touch::Down(x / scale, y / scale),
            Touch::Move(x, y) => Touch::Move(x / scale, y / scale),
            Touch::Up(x, y) => Touch::Up(x / scale, y / scale),
        };
        if !self.reader.touch(&mut self.doc, touch, WIDTH) {
            return;
        }
        let button = ruin::document::Button::Primary;
        let input = match touch {
            Touch::Down(x, y) => Input::PointerDown {
                pointer: Pointer::touch(1, x, y),
                button,
            },
            Touch::Move(x, y) => Input::PointerMove(Pointer::touch(1, x, y)),
            Touch::Up(x, y) => Input::PointerUp {
                pointer: Pointer::touch(1, x, y),
                button,
            },
        };
        self.doc.input(User::FIRST, input);
    }

    /// Lays the page out, and puts what changed on the screen.
    pub fn frame(&mut self) -> Result<(), String> {
        self.doc.set_time(self.began.elapsed().as_secs_f64());
        let mut whole = false;
        let mut laid_out = 0;
        loop {
            // The app goes on where a layout has left it, as with how many pages a book has.
            let again = self.reader.frame(&mut self.doc);
            if laid_out > 0 && !again {
                break;
            }
            let damage = self.doc.update(self.view);
            self.doc.record_delta(&damage, self.scale, &mut self.delta);
            self.doc.give_back_damage(damage);
            self.mirror.apply(&self.delta);
            laid_out += 1;
            whole |= self.delta.is_full() || self.delta.splice().is_some() || laid_out > 1;
        }
        self.renderer.set_view(self.screen.size(), (0.0, 0.0));
        let changed = (!whole).then_some(self.delta.ranges());
        self.renderer
            .render(&self.mirror.list, &mut self.mirror.glyphs, changed);
        let drawn = self.renderer.redrawn();
        self.ink.show(&self.renderer.image().pixels, drawn, &mut self.screen)
    }

    /// Goes on until the app is closed. `keep` keeps what the app says to.
    pub fn run(&mut self, heard: &Receiver<Heard>, mut keep: impl FnMut(&str)) -> Result<(), String> {
        let mut kept = self.reader.kept();
        self.frame()?;
        while !self.reader.is_done() {
            // It sleeps until something is touched. With a page still as paper, there's nothing else to wake for.
            let first = if self.ink.is_settled() {
                heard.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                heard.recv_timeout(SETTLE)
            };
            match first {
                Ok(first) => {
                    self.hear(first);
                    // All that came while the ink moved.
                    heard.try_iter().for_each(|next| self.hear(next));
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.ink.settle(&mut self.screen)?;
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return Err("nothing reads the screen's touches".to_owned()),
            }
            self.frame()?;
            let now = self.reader.kept();
            if now != kept {
                keep(&now);
                kept = now;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
