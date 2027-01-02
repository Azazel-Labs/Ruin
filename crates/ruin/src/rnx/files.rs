//! The `.rnx` files of an app: on disk, in the program, or both.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The `.rnx` files an app is made of, the main one first.
///
/// A path is enough for files on disk: what the main one has as modules is found beside it. [`files!`](crate::rnx::files!)
/// puts them in the program, and [`Files::new`] takes their texts.
#[derive(Clone, Debug)]
pub struct Files {
    main: PathBuf,
    /// Where `main` is from, when it's read from disk.
    root: Option<PathBuf>,
    texts: Vec<(PathBuf, String)>,
    /// What an editor has of those on disk, by their whole paths, that isn't saved yet.
    edited: Vec<(PathBuf, String)>,
}

impl Files {
    /// A main file's text, by the name that its mistakes are told with, with nothing read from disk.
    ///
    /// ```
    /// # use ruin::rnx::Files;
    /// let files = Files::new("main.rnx", "pub fn App() { <p>Hello</p> }");
    /// ```
    pub fn new(name: impl Into<PathBuf>, text: impl Into<String>) -> Files {
        let main = name.into();
        Files {
            texts: vec![(main.clone(), text.into())],
            main,
            root: None,
            edited: vec![],
        }
    }

    /// Adds another file: `market.rnx` beside the main one is its `mod market;`.
    pub fn with(mut self, name: impl Into<PathBuf>, text: impl Into<String>) -> Files {
        self.texts.push((name.into(), text.into()));
        self
    }

    /// What [`files!`](crate::rnx::files!) makes. With the folder of their `package` they're read from there instead.
    #[doc(hidden)]
    pub fn embedded(package: Option<&str>, texts: &[(&str, &str)]) -> Files {
        let main = PathBuf::from(texts.first().expect("an app has a file").0);
        Files {
            root: package.map(PathBuf::from).filter(|root| root.join(&main).is_file()),
            main,
            texts: texts.iter().map(|(n, t)| (n.into(), (*t).to_owned())).collect(),
            edited: vec![],
        }
    }

    /// Has `texts`, by their paths on disk, instead of what's in those files.
    pub(super) fn edited(mut self, texts: Vec<(PathBuf, String)>) -> Files {
        self.edited = texts;
        self
    }

    /// The main file, as the others are found from it.
    pub(super) fn main(&self) -> &Path {
        &self.main
    }

    /// Where file `path` is on disk, if it's read from there.
    pub(super) fn on_disk(&self, path: &Path) -> Option<PathBuf> {
        self.root.as_ref().map(|root| root.join(path))
    }

    pub(super) fn has(&self, path: &Path) -> bool {
        match self.on_disk(path) {
            Some(path) => self.edited.iter().any(|(n, _)| *n == path) || path.is_file(),
            None => self.texts.iter().any(|(n, _)| n == path),
        }
    }

    pub(super) fn read(&self, path: &Path) -> Result<String, String> {
        match self.on_disk(path) {
            Some(path) => match self.edited.iter().find(|(n, _)| *n == path) {
                Some((_, text)) => Ok(text.clone()),
                None => std::fs::read_to_string(path).map_err(|e| e.to_string()),
            },
            None => {
                let text = self.texts.iter().find(|(n, _)| n == path);
                text.map(|(_, t)| t.clone())
                    .ok_or_else(|| "it isn't in the program".to_owned())
            }
        }
    }
}

impl<P: AsRef<Path>> From<P> for Files {
    fn from(path: P) -> Files {
        let path = path.as_ref();
        // Mistakes are told with the folder the file is in, as `ui/main.rnx`, however long the way there is.
        let folder = path.parent().and_then(Path::parent);
        Files {
            main: folder
                .and_then(|f| path.strip_prefix(f).ok())
                .unwrap_or(path)
                .to_owned(),
            root: Some(folder.unwrap_or(Path::new("")).to_owned()),
            texts: vec![],
            edited: vec![],
        }
    }
}

/// When the file at `path` was changed last.
pub(super) fn changed_at(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The `.rnx` files of an app, in the program, so that it ships as one file. Paths are from the package's folder, and the
/// first is the main one.
///
/// A debug build reads them from there as it runs, when they're still there, and again each time one is saved.
///
/// ```ignore
/// let app = ruin::rnx::App::new(ruin::rnx::files!["ui/main.rnx", "ui/market.rnx"]);
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! __rnx_files {
    ($($path:literal),+ $(,)?) => {
        $crate::rnx::Files::embedded(
            ::core::cfg!(debug_assertions).then_some(::core::env!("CARGO_MANIFEST_DIR")),
            &[$(($path, ::core::include_str!(::core::concat!(::core::env!("CARGO_MANIFEST_DIR"), "/", $path)))),+],
        )
    };
}
