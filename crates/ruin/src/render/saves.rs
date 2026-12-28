//! Where the inspector's and the perf overlay's Save put their `.ruincap` files: a folder, or the host.

/// A `.ruincap` file for the host to keep: what a Save button makes where there are no files to write, as in a
/// browser, which downloads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedCapture {
    /// The file's name: `ruin-frames-120-239.ruincap`.
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Where saved captures go.
#[derive(Debug, Default)]
pub(crate) struct Saves {
    to_host: bool,
    waiting: std::collections::VecDeque<SavedCapture>,
}

impl Saves {
    /// Gives what's saved from now on to the host ([`Saves::take`]) rather than writing it to a file.
    pub(crate) fn set_to_host(&mut self, on: bool) -> crate::Change {
        crate::Change::set(&mut self.to_host, on)
    }

    /// The oldest save the host hasn't had.
    pub(crate) fn take(&mut self) -> Option<SavedCapture> {
        self.waiting.pop_front()
    }

    /// Saves `bytes` as `name`: in the folder `RUIN_CAPTURE_DIR` names, or else the working folder, or for the
    /// host. Returns the file's path, its name alone when the host has it.
    pub(crate) fn save(&mut self, name: String, bytes: Vec<u8>) -> Result<std::path::PathBuf, SaveError> {
        if self.to_host {
            let path = name.clone().into();
            self.waiting.push_back(SavedCapture { name, bytes });
            return Ok(path);
        }
        let dir = std::env::var_os("RUIN_CAPTURE_DIR").map_or_else(|| std::path::PathBuf::from("."), Into::into);
        let path = dir.join(name);
        match std::fs::write(&path, bytes) {
            Ok(()) => Ok(path),
            Err(error) => Err(SaveError { path, error }),
        }
    }
}

/// A save that couldn't be written, and where.
#[derive(Debug)]
pub(crate) struct SaveError {
    path: std::path::PathBuf,
    pub(crate) error: std::io::Error,
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Couldn't save to {}: {}", self.path.display(), self.error)
    }
}
