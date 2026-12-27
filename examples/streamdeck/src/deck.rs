//! Any page on a Stream Deck: drawn as one picture, cut into the keys' pictures, with a press on a key a touch on the
//! part of the page it shows.

use std::collections::BTreeSet;

use elgato_streamdeck::StreamDeckError;
use elgato_streamdeck::images::convert_image;
use elgato_streamdeck::info::Kind;
use image::{DynamicImage, RgbImage};
use ruin::paint::cpu;
use ruin::{Button, Damage, Document, FrameDelta, Input, Mirror, Pointer, User, Viewport};

/// How a kind of Stream Deck lays its keys out, in its own pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keys {
    pub rows: usize,
    pub columns: usize,
    /// A key's width and height.
    pub size: usize,
    /// What's hidden between two keys.
    pub gap: usize,
}

impl Keys {
    /// A key is 72 CSS pixels on every Stream Deck, so a page is the same size on each that has as many keys.
    pub const CSS_SIZE: f32 = 72.0;

    pub fn of(kind: Kind) -> Keys {
        let (rows, columns) = kind.key_layout();
        let size = kind.key_image_format().size.0;
        Keys {
            rows: rows.into(),
            columns: columns.into(),
            size,
            // 25 on the 15 keys of 72 pixels, by Elgato's drawing. Measure another before you draw a page for it.
            gap: size * 25 / 72,
        }
    }

    /// Whether these are the keys the sample's page is drawn for. Its grid has five columns and three rows.
    pub fn fit_the_page(&self) -> bool {
        (self.columns, self.rows) == (5, 3)
    }

    pub fn count(&self) -> usize {
        self.rows * self.columns
    }

    /// The picture's width and height, hidden parts and all.
    pub fn picture(&self) -> (u32, u32) {
        let along = |n: usize| (n * self.size + (n - 1) * self.gap) as u32;
        (along(self.columns), along(self.rows))
    }

    /// Device pixels to a CSS pixel.
    pub fn scale(&self) -> f32 {
        self.size as f32 / Keys::CSS_SIZE
    }

    /// The page's size, in CSS pixels.
    pub fn viewport(&self) -> Viewport {
        let (w, h) = self.picture();
        Viewport {
            width: w as f32 / self.scale(),
            height: h as f32 / self.scale(),
            auto_height: false,
        }
    }

    /// Where a key's top left corner is in the picture. They're counted along the rows, from the top.
    pub fn at(&self, key: usize) -> (usize, usize) {
        let step = self.size + self.gap;
        (key % self.columns * step, key / self.columns * step)
    }

    /// The keys that show some of a part of the picture.
    fn over(&self, (x, y, w, h): (u32, u32, u32, u32)) -> impl Iterator<Item = usize> + use<> {
        let keys = *self;
        let meet = move |at: usize, from: u32, len: u32| at < (from + len) as usize && at + keys.size > from as usize;
        (0..keys.count()).filter(move |k| {
            let (left, top) = keys.at(*k);
            meet(left, x, w) && meet(top, y, h)
        })
    }
}

/// A page on a Stream Deck.
pub struct Deck {
    keys: Keys,
    doc: Document,
    delta: FrameDelta,
    mirror: Mirror,
    renderer: cpu::Renderer,
    drawn: bool,
    /// Whether anything moved by itself at the last drawing: how it came to rest is still to be drawn.
    moving: bool,
    /// Who holds each key down. Ruin tells apart eight people on one page, so eight keys can be down at once.
    held: Vec<Option<User>>,
}

impl Deck {
    pub fn new(keys: Keys, mut doc: Document) -> Deck {
        doc.set_event_log(true);
        Deck {
            keys,
            doc,
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            renderer: cpu::Renderer::new(),
            drawn: false,
            moving: false,
            held: vec![None; keys.count()],
        }
    }

    pub fn keys(&self) -> Keys {
        self.keys
    }

    pub fn doc(&mut self) -> &mut Document {
        &mut self.doc
    }

    /// Tells the page which keys are down now, as the Stream Deck reports them: all of them, each time one changes.
    pub fn press(&mut self, down: &[bool]) {
        for key in 0..self.held.len() {
            let is = down.get(key).copied().unwrap_or(false);
            let user = match (self.held[key], is) {
                (None, true) => User::ALL.into_iter().find(|u| !self.held.contains(&Some(*u))),
                (Some(user), false) => Some(user),
                _ => None,
            };
            let Some(user) = user else { continue };
            let scale = self.keys.scale();
            let middle = |at: usize| (at as f32 + self.keys.size as f32 / 2.0) / scale;
            let (x, y) = self.keys.at(key);
            let pointer = Pointer::touch(key as u64, middle(x), middle(y));
            let button = Button::Primary;
            self.doc.input(
                user,
                match is {
                    true => Input::PointerDown { pointer, button },
                    false => Input::PointerUp { pointer, button },
                },
            );
            self.held[key] = is.then_some(user);
        }
    }

    /// Draws the page as it is `time` seconds in, only where it changed, and says which keys to send again.
    pub fn draw(&mut self, time: f64) -> BTreeSet<usize> {
        self.doc.set_time(time);
        let damage = self.doc.update(self.keys.viewport());
        // An animated picture between two frames isn't moving.
        let moves = self.doc.next_frame_at().is_some_and(|t| t <= time);
        if self.drawn && damage == Damage::None && !moves && !self.moving {
            return BTreeSet::new();
        }
        self.moving = moves;
        self.doc.record_delta(&damage, self.keys.scale(), &mut self.delta);
        self.doc.give_back_damage(damage);
        self.mirror.apply(&self.delta);
        let whole = !self.drawn || self.delta.is_full() || self.delta.splice().is_some();
        let changed = (!whole).then_some(self.delta.ranges());
        self.renderer.set_view(self.keys.picture(), (0.0, 0.0));
        self.renderer
            .render(&self.mirror.list, &mut self.mirror.glyphs, changed);
        if !self.drawn {
            self.drawn = true;
            return (0..self.keys.count()).collect();
        }
        self.renderer.redrawn().flat_map(|part| self.keys.over(part)).collect()
    }

    /// The page as last drawn, with what's hidden between the keys.
    pub fn image(&self) -> &cpu::Image {
        self.renderer.image()
    }

    /// What a key shows of it.
    pub fn picture(&self, key: usize) -> RgbImage {
        let (left, top) = self.keys.at(key);
        let page = self.renderer.image();
        RgbImage::from_fn(self.keys.size as u32, self.keys.size as u32, |x, y| {
            let [r, g, b, _] = page.pixel(left as u32 + x, top as u32 + y);
            image::Rgb([r, g, b])
        })
    }
}

/// The Stream Deck itself, with what each key shows, so a key is sent only when its picture is another one.
pub struct Usb {
    device: elgato_streamdeck::StreamDeck,
    shown: Vec<Vec<u8>>,
}

impl Usb {
    pub fn new(device: elgato_streamdeck::StreamDeck) -> Usb {
        let shown = vec![Vec::new(); device.kind().key_count().into()];
        Usb { device, shown }
    }

    pub fn device(&self) -> &elgato_streamdeck::StreamDeck {
        &self.device
    }

    /// Sends the keys whose pictures changed, and returns how many those were.
    pub fn show(&mut self, deck: &Deck, keys: impl IntoIterator<Item = usize>) -> Result<usize, StreamDeckError> {
        let mut sent = 0;
        for key in keys {
            let picture = convert_image(self.device.kind(), DynamicImage::ImageRgb8(deck.picture(key)))?;
            if self.shown[key] != picture {
                self.device.write_image(key as u8, &picture)?;
                self.device.flush()?;
                self.shown[key] = picture;
                sent += 1;
            }
        }
        Ok(sent)
    }
}
