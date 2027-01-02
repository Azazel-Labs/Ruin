//! The browser's side: the film and its controls drawn into two canvases, one over the other, and the sounds played
//! with Web Audio. `page.html` hands it the viewer's input.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use wasm_bindgen::Clamped;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, js_sys, spawn_local};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioScheduledSourceNode,
    CanvasRenderingContext2d, GainNode, HtmlCanvasElement, ImageData,
};

use crate::controls::{Ask, Controls, Trouble};
use crate::film::{self, Film, SIZE};
use crate::gpu::Gpu;
use crate::layout::Safe;
use crate::pace::{Pace, Painter};
use crate::sound::{Play, RATE, SOUNDS, Sounds, VOLUME};
use crate::store;
use crate::voice::{self, Line, UNDER};
use crate::words;

/// The most device pixels the CPU draws the film wide, and the GPU.
const WIDEST: f32 = 1920.0;
const GPU_WIDEST: f32 = 3840.0;

/// How often the GPU is opened again after the browser took it away.
const REOPENED: u32 = 3;

/// A speaker whose clock hasn't moved for this long is held up, in milliseconds.
const STALLED: f64 = 150.0;

/// How far ahead of the film its files are fetched, in seconds, and before anyone has started it.
const FETCHED: f64 = 120.0;
const FETCHED_FIRST: f64 = 30.0;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = performance)]
    fn now() -> f64;
}

#[wasm_bindgen]
pub struct Player {
    film: Film,
    controls: Controls,
    /// The narrator's lines, and what keeps files from arriving.
    lines: Vec<Line>,
    trouble: Trouble,
    sounds: Sounds,
    speaker: Option<Speaker>,
    film_canvas: HtmlCanvasElement,
    /// The GPU's canvas, over the CPU's: see-through until there's a frame in it.
    gpu_canvas: HtmlCanvasElement,
    gpu: Option<Gpu>,
    /// The GPU as it opens, and how often it was opened.
    opening: Rc<RefCell<Option<Result<Gpu, String>>>>,
    opened: u32,
    controls_canvas: HtmlCanvasElement,
    /// The player's size in CSS pixels, and the device pixels to each.
    size: (f32, f32),
    density: f32,
    /// How large the film is drawn, by how long its frames take.
    pace: Pace,
    /// When the last frame was, on the browser's clock.
    last: Option<f64>,
    /// The film is to be drawn although it hasn't moved.
    stale: bool,
}

#[wasm_bindgen]
impl Player {
    /// A player that draws the film into `film` until the GPU does into `gpu`, and its controls into `controls`.
    /// `full_screen` says whether the browser can fill the screen with it.
    #[wasm_bindgen(constructor)]
    pub fn new(
        film: HtmlCanvasElement,
        gpu: HtmlCanvasElement,
        controls: HtmlCanvasElement,
        full_screen: bool,
    ) -> Player {
        std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
        let mut player = Player {
            film: Film::new(),
            controls: Controls::new(full_screen),
            lines: voice::lines(),
            trouble: Trouble::None,
            sounds: Sounds::new(),
            speaker: None,
            film_canvas: film,
            gpu_canvas: gpu,
            gpu: None,
            opening: Rc::default(),
            opened: 0,
            controls_canvas: controls,
            size: SIZE,
            density: 1.0,
            pace: Pace::new(Painter::ForNow),
            last: None,
            stale: true,
        };
        player.open_gpu();
        player
    }

    fn open_gpu(&mut self) {
        self.opened += 1;
        let (opening, canvas) = (self.opening.clone(), self.gpu_canvas.clone());
        spawn_local(async move {
            let gpu = Gpu::open(canvas).await;
            *opening.borrow_mut() = Some(gpu);
        });
    }

    /// Takes the GPU up once it's open, and lets go of it when it's lost: the CPU draws then.
    fn look_after_gpu(&mut self) {
        let opened = self.opening.borrow_mut().take();
        match opened {
            Some(Ok(gpu)) => {
                self.gpu = Some(gpu);
                let _ = self.gpu_canvas.remove_attribute("hidden");
                self.pace = Pace::new(Painter::Gpu);
            }
            Some(Err(_)) => self.pace = Pace::new(Painter::Cpu),
            None => {}
        }
        if self.gpu.as_ref().is_some_and(Gpu::lost) {
            self.drop_gpu();
            if self.opened <= REOPENED {
                self.open_gpu();
                self.pace = Pace::new(Painter::ForNow);
            }
        }
    }

    fn drop_gpu(&mut self) {
        self.gpu = None;
        let _ = self.gpu_canvas.set_attribute("hidden", "");
        self.film.redraw();
        self.stale = true;
        self.pace = Pace::new(Painter::Cpu);
    }

    /// The player is this large now, in CSS pixels, with `density` device pixels to each and `safe` covered at its top,
    /// right, bottom and left. Returns where the film goes in it: its left, top, width and height.
    pub fn resize(&mut self, width: f32, height: f32, density: f32, safe: &[f32]) -> Vec<f32> {
        self.size = (width.max(1.0), height.max(1.0));
        self.density = density.clamp(0.5, 3.0);
        self.stale = true;
        let side = |i: usize| safe.get(i).copied().unwrap_or(0.0).max(0.0);
        let safe = Safe {
            top: side(0),
            right: side(1),
            bottom: side(2),
            left: side(3),
        };
        self.controls.lay_out_within(self.size, safe);
        let film = self.controls.film();
        self.film.set_room(film.room);
        vec![film.left, film.top, film.width, film.height]
    }

    /// The color of the scene playing, for what the film leaves of the screen.
    pub fn backdrop(&self) -> String {
        crate::film::backdrop(self.controls.state.time).into()
    }

    /// Device pixels to each of the scenes' own.
    fn scale(&self) -> f32 {
        // Whole pixels wide, and as many high as that makes it: a multiple of 16 by 9.
        (self.full_width() * self.pace.share() / 16.0).round().max(8.0) * 16.0 / SIZE.0
    }

    /// How many device pixels the screen has across the stage.
    fn screen_width(&self) -> f32 {
        self.controls.film().fit() * self.density * SIZE.0
    }

    /// How many are drawn across it at the film's full size.
    fn full_width(&self) -> f32 {
        let widest = self
            .gpu
            .as_ref()
            .map_or(WIDEST, |gpu| GPU_WIDEST.min(gpu.widest as f32));
        // Of which the stage has its share, on a screen wider than it.
        let widest = widest * SIZE.0 / self.film.size().0;
        self.screen_width().min(widest)
    }

    /// Goes on without sound when it failed, until the next press opens it again.
    fn silent_after(&mut self, sound: Result<(), JsValue>) {
        if let Err(e) = sound {
            web_sys::console::warn_2(&"the film goes on without sound:".into(), &e);
            if let Some(speaker) = self.speaker.take() {
                let _ = speaker.context.close();
            }
        }
    }

    /// Draws the frame for `time`, on the browser's clock in milliseconds.
    pub fn frame(&mut self, time: f64) -> Result<(), JsValue> {
        let passed = self.last.map_or(0.0, |last| (time - last) / 1e3);
        self.last = Some(time);
        // After a while with no frames (the tab was away), it goes on from where it was.
        self.controls.advance(if passed > 0.5 { 0.0 } else { passed.max(0.0) });
        let state = self.controls.state;
        let shows = self.controls.film_shows();
        // It stands still for a picture or a line that isn't here, rather than go on without it.
        let lacks = shows && self.film.lacks(state.time);
        let silent = shows && state.playing && state.sound && voice::missing(&self.lines, state.time);
        self.controls.wait(lacks || silent, self.trouble);
        self.film.set_captions(self.controls.captions());
        self.film.set_corner(self.controls.corner());
        self.film.set_lang(self.controls.lang());
        self.look_after_gpu();
        let said = match &mut self.speaker {
            Some(speaker) => {
                let says = state.playing && state.sound && shows && !self.controls.waits();
                speaker.narrate(&self.lines, state.time, says)
            }
            None => Ok(()),
        };
        self.silent_after(said);
        if shows && !lacks && !self.gpu.as_ref().is_some_and(Gpu::waits) {
            let started = now();
            let mut began = Vec::new();
            let scale = self.scale();
            if let Some(gpu) = &mut self.gpu {
                let damage = self.film.update(state.time, &mut began);
                if self.film.take_opened() {
                    gpu.forget();
                }
                let size = self.film.size();
                let size = ((size.0 * scale).round() as u32, (size.1 * scale).round() as u32);
                let drawn = gpu.draw(self.film.page(), damage, size, scale);
                if drawn.is_err() {
                    self.drop_gpu();
                }
            } else {
                let drawn = self.film.draw(state.time, scale, &mut began);
                put(&self.film_canvas, self.film.image(), &drawn, self.stale)?;
                self.stale = false;
            }
            if state.playing && state.sound {
                for play in self.sounds.of(&began) {
                    let played = self.speaker.as_ref().map_or(Ok(()), |speaker| speaker.play(play));
                    self.silent_after(played);
                }
            }
            let took = now() - started;
            let sharp = self.full_width() / self.screen_width();
            self.pace.frame(took, passed * 1e3, sharp);
            // The next scene opens in a frame that has time left.
            if took < 6.0 {
                self.film.look_ahead();
            }
        }
        let drawn = self.controls.draw(self.size, self.density);
        put(&self.controls_canvas, self.controls.image(), &drawn, false)
    }

    /// The files to fetch, by name, the first first: what the film needs now, and then what it needs next.
    pub fn wants(&self) -> Vec<String> {
        let (time, lang) = (self.controls.state.time, self.controls.wanted());
        let until = time
            + if self.controls.film_shows() {
                FETCHED
            } else {
                FETCHED_FIRST
            };
        let mut wants: Vec<&str> = film::missing(None, lang).collect();
        let (now, _) = film::at(time);
        wants.extend(film::missing(Some(now), lang));
        // Then line by line, and scene by scene, as they come.
        let mut lines = self.lines[voice::from(&self.lines, time)..].iter().peekable();
        for scene in now..film::SCENES.len() {
            let start = film::start(scene);
            if start > until {
                break;
            }
            wants.extend(film::missing(Some(scene), lang));
            let end = until.min(start + film::SCENES[scene].1);
            while let Some(line) = lines.next_if(|l| l.at < end) {
                // Someone who has the sound off needs no voice.
                wants.extend(line.mp3.missing().filter(|_| self.controls.state.sound));
            }
        }
        let mut seen = std::collections::HashSet::new();
        wants.retain(|name| seen.insert(*name));
        wants.into_iter().map(String::from).collect()
    }

    /// The file `name` is here.
    pub fn arrived(&mut self, name: &str, bytes: Vec<u8>) {
        store::arrived(name, bytes);
    }

    /// How fetching goes: 0 well, 1 when it fails, and 2 when the files are gone.
    pub fn trouble(&mut self, what: u8) {
        self.trouble = match what {
            0 => Trouble::None,
            1 => Trouble::Connection,
            _ => Trouble::Replaced,
        };
    }

    /// Whether the scene's own files aren't here, so that the one before still shows.
    pub fn lacks(&self) -> bool {
        self.film.lacks(self.controls.state.time)
    }

    /// Why the film stands still, in its language, or nothing.
    pub fn why(&self) -> String {
        self.controls.why().unwrap_or_default().into()
    }

    /// Whether the player has what it needs to show itself in the language that was chosen.
    pub fn dressed(&self) -> bool {
        self.controls.wanted() == self.controls.lang()
    }

    /// The viewer asked their system for less motion.
    pub fn calm(&mut self, calm: bool) {
        self.controls.set_calm(calm);
    }

    /// How the film is drawn: its width in device pixels, and the milliseconds a frame takes of late.
    pub fn measured(&self) -> Vec<f64> {
        vec![f64::from((self.scale() * SIZE.0).round()), self.pace.took()]
    }

    /// Whether the GPU draws the film, and its picture shows.
    pub fn on_gpu(&self) -> bool {
        self.gpu.as_ref().is_some_and(Gpu::shows)
    }

    /// The film's time in seconds, and whether it's playing.
    pub fn time(&self) -> f64 {
        self.controls.state.time
    }

    pub fn playing(&self) -> bool {
        self.controls.state.playing
    }

    /// Puts the film in the first of these languages that it has. They're as a browser names them.
    pub fn choose(&mut self, wanted: Vec<String>) {
        if let Some(lang) = words::choose(wanted.iter().map(String::as_str)) {
            self.controls.set_lang(lang);
        }
    }

    /// The film's language, its name in it, and what it says of itself to someone who can't see it.
    pub fn language(&self) -> String {
        words::LANGS[self.controls.wanted()].0.into()
    }

    pub fn name(&self) -> String {
        words::translated("player", self.controls.wanted(), "The secret life of a button").into()
    }

    pub fn label(&self) -> String {
        let label = "The secret life of a button, a film. Space plays and pauses, the arrow keys go back and forward, M is sound, C is subtitles, L is the language, F fills the screen.";
        words::translated("player", self.controls.wanted(), label).into()
    }

    /// The film's length, in seconds.
    pub fn length(&self) -> f64 {
        crate::film::length()
    }

    /// When each scene starts, in seconds.
    pub fn scenes(&self) -> Vec<f64> {
        (0..crate::film::SCENES.len()).map(crate::film::start).collect()
    }

    /// Goes to `time`, in seconds.
    pub fn seek(&mut self, time: f64) {
        self.controls.seek(time);
    }

    /// A pointer's event, by the browser's name for it, at (`x`, `y`) in CSS pixels. Returns whether the host is to fill
    /// the screen, or stop.
    pub fn pointer(&mut self, event: &str, touch: bool, id: f64, x: f32, y: f32) -> bool {
        let id = id.abs() as u64;
        let c = &mut self.controls;
        let mut ask = None;
        match event {
            "pointermove" => c.pointer_moved(touch, id, x, y),
            "pointerdown" => c.pointer_down(touch, id, x, y),
            "pointerup" => {
                ask = c.pointer_up(touch, id, x, y);
                self.listen();
            }
            "pointerleave" => c.pointer_left(touch, id),
            _ => c.pointer_cancelled(touch, id),
        }
        ask == Some(Ask::FullScreen)
    }

    /// A key went down, by the browser's name for it. Returns 0 when it does nothing here, 1 when it did something, and
    /// 2 when the host is to fill the screen, or stop.
    pub fn key(&mut self, key: &str) -> u8 {
        let (taken, ask) = self.controls.key(key);
        self.listen();
        match ask {
            Some(Ask::FullScreen) => 2,
            None => u8::from(taken),
        }
    }

    pub fn cursor(&self) -> String {
        self.controls.cursor().into()
    }

    /// The tab was put away or came back: its sounds stop and go on with it.
    pub fn hidden(&mut self, hidden: bool) {
        if let Some(speaker) = &self.speaker {
            let _ = if hidden {
                speaker.context.suspend()
            } else {
                speaker.context.resume()
            };
        }
    }

    /// Opens the speaker once the film plays, and wakes it when the browser has put it to sleep. A browser allows
    /// either only in answer to a click, a tap or a key, so the page calls this for each.
    pub fn listen(&mut self) {
        if let Some(speaker) = &self.speaker {
            if speaker.context.state() != AudioContextState::Running {
                let _ = speaker.context.resume();
            }
            return;
        }
        if self.controls.state.playing {
            match Speaker::open() {
                Ok(speaker) => self.speaker = Some(speaker),
                Err(e) => web_sys::console::warn_2(&"the film plays without sound:".into(), &e),
            }
        }
    }
}

/// Puts the parts `drawn` of `image` into `canvas`, or all of it where the canvas has another size or `whole` is set.
fn put(
    canvas: &HtmlCanvasElement,
    image: &ruin::Image,
    drawn: &[(u32, u32, u32, u32)],
    whole: bool,
) -> Result<(), JsValue> {
    let (width, height) = (image.width, image.height);
    if width == 0 || height == 0 {
        return Ok(());
    }
    let resized = (canvas.width(), canvas.height()) != (width, height);
    if resized {
        canvas.set_width(width);
        canvas.set_height(height);
    }
    let all = [(0, 0, width, height)];
    let drawn = if resized || whole { &all } else { drawn };
    let Some(top) = drawn.iter().map(|r| r.1).min() else {
        return Ok(());
    };
    let context = canvas.get_context("2d")?.ok_or("no 2D canvas")?;
    let context: CanvasRenderingContext2d = context.dyn_into()?;
    // The browser takes whole rows: the ones from the first drawn to the last, and only what was drawn of them.
    let bottom = drawn.iter().map(|r| r.1 + r.3).max().unwrap_or(height).min(height);
    let row = width as usize * 4;
    let rows = &image.pixels[top as usize * row..bottom as usize * row];
    let data = ImageData::new_with_u8_clamped_array_and_sh(Clamped(rows), width, bottom - top)?;
    for &(x, y, w, h) in drawn {
        context.put_image_data_with_dirty_x_and_dirty_y_and_dirty_width_and_dirty_height(
            &data,
            0.0,
            f64::from(top),
            f64::from(x),
            f64::from(y - top),
            f64::from(w),
            f64::from(h),
        )?;
    }
    Ok(())
}

/// Where the sounds go.
struct Speaker {
    context: AudioContext,
    out: GainNode,
    sounds: Vec<AudioBuffer>,
    /// The lines about to be said, by their place among the narrator's: `None` while the browser unpacks one.
    clips: Rc<RefCell<HashMap<usize, Option<AudioBuffer>>>>,
    /// The line that's being said, what plays it, and when the film would have started by the speaker's clock.
    saying: Option<(usize, AudioBufferSourceNode, f64)>,
    /// The other sounds are turned down.
    under: bool,
    /// The speaker's clock at the last frame, and when it last moved, in the browser's milliseconds.
    moved: (f64, f64),
}

impl Speaker {
    fn open() -> Result<Speaker, JsValue> {
        let context = AudioContext::new()?;
        let out = context.create_gain()?;
        out.gain().set_value(VOLUME);
        out.connect_with_audio_node(&context.destination())?;
        let mut sounds = Vec::with_capacity(SOUNDS.len());
        for (_, make) in SOUNDS {
            let samples = make();
            let buffer = context.create_buffer(1, samples.len() as u32, RATE as f32)?;
            buffer.copy_to_channel(&samples, 0)?;
            sounds.push(buffer);
        }
        Ok(Speaker {
            context,
            out,
            sounds,
            clips: Rc::default(),
            saying: None,
            under: false,
            moved: (0.0, f64::NEG_INFINITY),
        })
    }

    fn play(&self, play: Play) -> Result<(), JsValue> {
        // One asleep would keep the sounds until it wakes, and play them all at once. So would one that a busy computer
        // holds up: it says that it's running, but its clock stands still.
        if self.context.state() != AudioContextState::Running || now() - self.moved.1 > STALLED {
            return Ok(());
        }
        let volume = self.context.create_gain()?;
        volume.gain().set_value(play.volume);
        volume.connect_with_audio_node(&self.out)?;
        let source = self.context.create_buffer_source()?;
        source.set_buffer(Some(&self.sounds[play.sound]));
        source.playback_rate().set_value(play.speed);
        source.connect_with_audio_node(&volume)?;
        source.start()
    }

    /// Says the line that belongs at `time` in the film, from its middle after a jump there, or is quiet when `on` is
    /// false. The other sounds make way for it.
    fn narrate(&mut self, lines: &[Line], time: f64, on: bool) -> Result<(), JsValue> {
        let on = on && self.context.state() == AudioContextState::Running;
        let next = voice::from(lines, time);
        let clock = self.context.current_time();
        if clock != self.moved.0 {
            self.moved = (clock, now());
        }
        if let Some((line, source, film)) = &self.saying {
            // A line rings out past its end. One the film has left, or run away from, stops.
            let in_step = (clock - film - time).abs() < 0.2;
            if !on || !in_step || !lines[*line].covers(time, 0.3) {
                let _ = AsRef::<AudioScheduledSourceNode>::as_ref(source).stop();
                self.saying = None;
            }
        }
        if !on {
            return Ok(());
        }
        // The next few are unpacked ahead of time, and those that were said are let go of.
        self.clips
            .borrow_mut()
            .retain(|line, _| (next..next + 3).contains(line));
        for line in next..(next + 3).min(lines.len()) {
            self.unpack(lines, line)?;
        }
        let Some(at) = lines.get(next).map(|l| l.at) else {
            return self.make_way(false);
        };
        self.make_way(voice::under(lines, time))?;
        if at > time || self.saying.as_ref().is_some_and(|s| s.0 == next) {
            return Ok(());
        }
        if let Some(Some(clip)) = self.clips.borrow().get(&next) {
            let source = self.context.create_buffer_source()?;
            source.set_buffer(Some(clip));
            source.connect_with_audio_node(&self.context.destination())?;
            let into = time - at;
            source.start_with_when_and_grain_offset(0.0, if into < 0.05 { 0.0 } else { into })?;
            self.saying = Some((next, source, clock - time));
        }
        Ok(())
    }

    /// Has the browser unpack a line, unless it did or is about to, or the line isn't here.
    fn unpack(&self, lines: &[Line], line: usize) -> Result<(), JsValue> {
        if self.clips.borrow().contains_key(&line) {
            return Ok(());
        }
        let Some(mp3) = lines[line].mp3.get() else {
            return Ok(());
        };
        self.clips.borrow_mut().insert(line, None);
        let mp3 = js_sys::Uint8Array::from(mp3).buffer();
        let (unpacked, clips) = (self.context.decode_audio_data(&mp3)?, self.clips.clone());
        spawn_local(async move {
            match JsFuture::from(unpacked).await {
                Ok(clip) => {
                    if let Some(waiting) = clips.borrow_mut().get_mut(&line) {
                        *waiting = Some(clip.unchecked_into());
                    }
                }
                Err(e) => web_sys::console::warn_2(&"a line of the narrator's can't be unpacked:".into(), &e),
            }
        });
        Ok(())
    }

    /// Turns the other sounds down under the narrator, or back up, over a moment.
    fn make_way(&mut self, under: bool) -> Result<(), JsValue> {
        if self.under != under {
            self.under = under;
            let volume = if under { VOLUME * UNDER } else { VOLUME };
            // Down in 0.15 seconds, and back up in 0.4: each is three times what it's told here.
            let pace = if under { 0.05 } else { 0.133 };
            self.out
                .gain()
                .set_target_at_time(volume, self.context.current_time(), pace)?;
        }
        Ok(())
    }
}
