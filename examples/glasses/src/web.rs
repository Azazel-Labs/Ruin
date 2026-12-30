//! What JavaScript calls: `ray-ban/main.js`, in the glasses' browser, and `g2/main.js`, in the phone's.
use crate::app::{App, Hand};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Guide {
    app: App,
    #[cfg(feature = "g2")]
    pictures: crate::pictures::Pictures,
}

#[wasm_bindgen]
impl Guide {
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Guide {
        Guide {
            app: App::new(),
            #[cfg(feature = "g2")]
            pictures: Default::default(),
        }
    }

    /// `next`, `before`, `look` or `back`. Whether anything came of it.
    pub fn hand(&mut self, does: &str) -> bool {
        self.app.hand(match does {
            "next" => Hand::Next,
            "before" => Hand::Before,
            "look" => Hand::Look,
            "back" => Hand::Back,
            _ => return false,
        })
    }

    pub fn looking(&self) -> bool {
        self.app.is_looking()
    }

    pub fn moving(&self) -> bool {
        self.app.is_moving()
    }

    pub fn says(&self) -> String {
        self.app.says()
    }

    /// Draws what changed, `now` milliseconds in, and says whether anything did.
    pub fn frame(&mut self, now: f64) -> bool {
        !self.app.frame(now).is_empty()
    }

    /// The screen: red, green, blue and alpha, row by row.
    #[cfg(not(feature = "g2"))]
    pub fn pixels(&self) -> Vec<u8> {
        self.app.pixels().to_vec()
    }

    /// The next picture to send, its number first and then its pixels, or nothing when the glasses have them all.
    #[cfg(feature = "g2")]
    pub fn picture(&mut self) -> Option<Vec<u8>> {
        let (i, pixels) = self.pictures.next(self.app.pixels())?;
        Some([&[i as u8], pixels].concat())
    }

    #[cfg(feature = "g2")]
    pub fn lost(&mut self, picture: usize) {
        self.pictures.lost(picture);
    }
}
