//! The stall for a web page: keys go in, and what changed comes out, for `ruin::cast`'s player to make.

use ruin::User;
use ruin::cast::{Ask, Source};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::Stall;

#[wasm_bindgen]
pub struct Phone {
    stall: Stall,
    source: Source,
    size: (f32, f32),
}

#[wasm_bindgen]
impl Phone {
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Phone {
        Phone {
            stall: Stall::new(),
            source: Source::new(),
            size: (240.0, 320.0),
        }
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.size = (width, height);
    }

    /// Takes a `KeyboardEvent`'s `key`, and says whether it was one of the app's.
    pub fn key(&mut self, key: &str) -> bool {
        self.stall.key(key)
    }

    /// Takes the phone's Back key, or says that the app has nowhere to go back to.
    pub fn back(&mut self) -> bool {
        self.stall.back()
    }

    /// Takes what the player says was clicked.
    pub fn ask(&mut self, ask: &str) {
        if let Ok(ask) = Ask::from_json(ask) {
            self.source.answer(&mut self.stall.doc, User::FIRST, &ask);
        }
    }

    /// What changed on the page since the last time, for the player.
    pub fn step(&mut self) -> Option<String> {
        let (width, height) = self.size;
        self.stall.update(width, height);
        let step = self.source.step(&mut self.stall.doc)?;
        Some(step.to_json())
    }

    /// The number the player has for the element with the focus, which steps leave out: here both ends are one person's.
    pub fn focused(&self) -> Option<u32> {
        self.source.id(self.stall.doc.focused(User::FIRST)?)
    }
}
