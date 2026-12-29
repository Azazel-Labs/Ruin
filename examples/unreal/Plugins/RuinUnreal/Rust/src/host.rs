//! Unreal's part in the tests that run without it: files, and slots to draw in.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::ViewBase;

#[derive(Default)]
pub struct Host {
    /// The slots something was drawn in and that weren't let go of.
    pub slots: RefCell<Vec<i32>>,
    /// What's in each file, and when it was last changed.
    files: RefCell<HashMap<String, (Vec<u8>, u64)>>,
    clock: Cell<u64>,
    /// The game's language and whether it's read right to left, and how often that changed.
    language: RefCell<(String, bool)>,
    revision: Cell<u32>,
}

impl Host {
    /// Writes a file, later than those before it.
    pub fn write(&self, path: &str, text: &str) {
        self.write_bytes(path, text.as_bytes());
    }

    pub fn write_bytes(&self, path: &str, bytes: &[u8]) {
        self.clock.set(self.clock.get() + 1);
        let file = (bytes.to_vec(), self.clock.get());
        self.files.borrow_mut().insert(path.to_owned(), file);
    }
}

impl Host {
    /// The player's language is `language` now: every word of Ruin's is `language:word` in it.
    pub fn speak(&self, language: &str, right_to_left: bool) {
        *self.language.borrow_mut() = (language.to_owned(), right_to_left);
        self.revision.set(self.revision.get() + 1);
    }
}

impl ViewBase for Host {
    fn begin_frame(&self, slot: i32, _: i32, _: i32, _: &[u32], _: i32, _: i32, _: i32, _: &[u32]) {
        let mut slots = self.slots.borrow_mut();
        if !slots.contains(&slot) {
            slots.push(slot);
        }
    }
    fn write_buffer(&self, _: i32, _: u32, _: &[u8]) {}
    fn write_texels(&self, _: bool, _: i32, _: i32, _: i32, _: i32, _: i32, _: &[u8]) {}
    fn write_picture(&self, _: u32, _: i32, _: i32, _: i32, _: u64, _: &[u8]) {}
    fn drop_pictures(&self, _: &[u32]) {}
    fn write_view_buffer(&self, _: u32, _: u32, _: bool, _: u32, _: &[u8]) {}
    fn set_views(&self, _: &[u32], _: &[f32], _: &[u32]) {}
    fn views_drawn(&self, _: i32) -> u32 {
        0
    }
    fn in_world(&self) -> bool {
        false
    }
    fn follows_user_settings(&self) -> bool {
        false
    }
    fn text_fields_from(&self) -> f32 {
        ruin::text::FIELD_FROM
    }
    fn text_fields_zoomed_from(&self) -> f32 {
        ruin::text::ZOOMED_FIELD_FROM
    }
    fn text_fields_em(&self) -> f32 {
        ruin::text::FIELD_EM
    }
    fn reads_aloud(&self) -> bool {
        false
    }
    fn said(&self, _: &str, _: bool, _: &str) {}
    fn reads_blocks(&self) -> bool {
        false
    }
    fn image_textures(&self, _: bool) -> String {
        String::new()
    }
    fn test_texture(&self, _: &str, _: i32, _: i32, _: i32, _: &[u8]) {}
    fn set_passes(&self, _: &[u32]) {}
    fn submit_frame(&self) {}
    fn read_pixels(&self, _: i32) -> Vec<u8> {
        Vec::new()
    }
    fn check_surface(&self, _: i32) -> bool {
        true
    }
    fn release_slot(&self, slot: i32) {
        self.slots.borrow_mut().retain(|v| *v != slot);
    }
    fn set_cursor(&self, _: i32) {}
    fn handler_called(&self, _: &str, _: &str) {}
    fn read_file(&self, path: &str) -> Vec<u8> {
        self.files.borrow().get(path).map(|f| f.0.clone()).unwrap_or_default()
    }
    fn file_time(&self, path: &str) -> u64 {
        self.files.borrow().get(path).map_or(0, |f| f.1)
    }
    fn watches_files(&self) -> bool {
        true
    }
    fn page_reloaded(&self) {}
    fn text_revision(&self) -> u32 {
        self.revision.get()
    }
    fn language(&self) -> String {
        self.language.borrow().0.clone()
    }
    fn reads_right_to_left(&self) -> bool {
        self.language.borrow().1
    }
    fn word(&self, word: &str) -> String {
        match &*self.language.borrow().0 {
            "" => word.to_owned(),
            language => format!("{language}:{word}"),
        }
    }
}
