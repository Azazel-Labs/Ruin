//! The page read aloud with Godot's text to speech, for players who have no screen reader, or a platform that has none.

use std::collections::HashMap;

use godot::classes::{DisplayServer, ProjectSettings};
use godot::prelude::*;
use ruin::{Document, Narrator, Spoken, User};

/// The project setting without which Godot has no speech.
const SETTING: &str = "audio/general/text_to_speech";

#[derive(Default)]
pub struct Voice {
    pub narrator: Narrator,
    /// Whether it was on at the last frame.
    on: bool,
    /// The voice for each language asked for so far. Godot asks the system for all of them each time.
    voices: HashMap<String, GString>,
}

impl Voice {
    /// What there is to say of the page after its update, while it's `on`.
    pub fn follow(&mut self, doc: &Document, on: bool) -> Vec<Spoken> {
        if self.on != on {
            self.on = on;
            self.narrator.restart();
            if !on && speaks() {
                DisplayServer::singleton().tts_stop();
            }
        }
        if !on {
            return Vec::new();
        }
        self.narrator.update(doc, User::FIRST).to_vec()
    }

    /// Says `said` with the system's voice for its language, `rate` times as fast as it speaks by itself. Without the
    /// project setting it says nothing, and the game's own voice may.
    pub fn say(&mut self, said: &Spoken, rate: f32) {
        if !speaks() {
            return;
        }
        let language = match &said.language {
            Some(l) => l.replace('-', "_"),
            None => godot::classes::Os::singleton().get_locale().to_string(),
        };
        let voice = self.voices.entry(language).or_insert_with_key(|l| voice_for(l)).clone();
        DisplayServer::singleton()
            .tts_speak_ex(&said.text, &voice)
            .rate(rate)
            .interrupt(said.interrupts)
            .done();
    }
}

fn speaks() -> bool {
    let set = ProjectSettings::singleton().get_setting(SETTING);
    set.try_to::<bool>().unwrap_or(false)
}

/// The system's voice for `language`, such as `pt_BR`: one of that country, or else of the language, or else the first.
fn voice_for(language: &str) -> GString {
    let server = DisplayServer::singleton();
    let short = language.split('_').next().unwrap_or_default();
    [language, short, ""]
        .into_iter()
        .find_map(|l| server.tts_get_voices_for_language(l).get(0))
        .unwrap_or_default()
}
