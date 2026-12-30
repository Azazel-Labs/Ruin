//! A page's files, read from Godot's file system, and looked at again while the game is made.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

use godot::classes::{FileAccess, Os};
use godot::global::godot_warn;
use godot::obj::Singleton;
use ruin::PageFiles;
use ruin::cook::{self, Cooked};

/// The time between two looks at a page's files.
const LOOK_EVERY: Duration = Duration::from_millis(500);

/// Whether there's a file at `path`, which Godot may have in the game's package.
pub fn is_there(path: &str) -> bool {
    FileAccess::file_exists(path)
}

/// The files of a page on screen, to open it again when one changes.
pub struct Watched {
    files: PageFiles,
    /// When each was last changed, in Godot's seconds: 0 for one that isn't there.
    times: Vec<u64>,
    next: Instant,
    /// What was in them ([`Watched::state`]) when they couldn't be opened, which isn't tried again.
    refused: Option<u64>,
}

impl Watched {
    /// `files`, to be watched in a debug build, which the editor runs a game in: a game that players have never looks.
    pub fn new(files: PageFiles) -> Option<Watched> {
        Os::singleton().is_debug_build().then(|| Watched {
            times: files.paths().map(modified).collect(),
            files,
            next: Instant::now() + LOOK_EVERY,
            refused: None,
        })
    }

    /// The page couldn't be opened from its files as they are now: [`Watched::changed`] waits for another change.
    pub fn refuse(&mut self) {
        self.refused = Some(self.state());
    }

    /// A hash of what's in its texts and of when its files changed.
    fn state(&self) -> u64 {
        let mut state = DefaultHasher::new();
        for path in self.files.texts() {
            read(path).ok().hash(&mut state);
        }
        for path in self.files.paths().skip(1) {
            modified(path).hash(&mut state);
        }
        state.finish()
    }

    /// Whether one of them changed since the page read it. It looks twice a second.
    pub fn changed(&mut self) -> bool {
        let now = Instant::now();
        if now < self.next {
            return false;
        }
        self.next = now + LOOK_EVERY;
        // By what's in it for a small one: Godot's times are whole seconds, and one can be saved twice in one.
        let text = |path| read(path).is_ok_and(|bytes| self.files.differs(path, &bytes));
        let newer = |(path, was): (&str, &u64)| ![0, *was].contains(&modified(path));
        (self.files.texts().any(text) || self.files.paths().zip(&self.times).skip(1).any(newer))
            && self.refused.is_none_or(|refused| refused != self.state())
    }
}

/// What's in the file at `path`: `res://`, `user://` or the system's.
pub fn read(path: &str) -> Result<Vec<u8>, String> {
    if !FileAccess::file_exists(path) {
        return Err(format!("no file at {path}"));
    }
    Ok(FileAccess::get_file_as_bytes(path).to_vec())
}

/// What exporting the game cooked of the page at `path` ([`crate::export_pages`]). Another build of Ruin's isn't used.
pub fn cooked(path: &str) -> Option<Arc<Cooked>> {
    let bytes = read(&cook::beside(path)).ok()?;
    match Cooked::read(bytes) {
        Ok(cooked) => Some(Arc::new(cooked)),
        Err(why) => {
            godot_warn!("Ruin parses {path}, though it's cooked: {why}");
            None
        }
    }
}

fn modified(path: &str) -> u64 {
    match FileAccess::file_exists(path) {
        true => FileAccess::get_modified_time(path),
        false => 0,
    }
}
