//! Where a [`super::Browser`] gets pages and what they link to: a host's [`Fetch`].

use std::path::PathBuf;

use super::url;

/// What a [`super::Browser`] reads pages, style sheets, images and scripts with. Sprig fetches nothing itself:
/// [`Files`] reads `file:` addresses from this machine, and a host that wants the web passes an HTTP client of
/// its own (or a closure around one), which also decides what it may reach and how long it waits.
pub trait Fetch: Send {
    /// The bytes at `url`, an absolute address, or why they can't be had.
    fn fetch(&mut self, url: &str) -> Result<Vec<u8>, String>;
}

impl<F: FnMut(&str) -> Result<Vec<u8>, String> + Send> Fetch for F {
    fn fetch(&mut self, url: &str) -> Result<Vec<u8>, String> {
        self(url)
    }
}

/// Reads `file:` addresses from this machine. With a root ([`Files::under`]) it reads only what's inside it.
#[derive(Clone, Debug, Default)]
pub struct Files {
    root: Option<PathBuf>,
}

impl Files {
    /// Reads any `file:` address.
    pub fn new() -> Files {
        Files::default()
    }

    /// Reads only files inside `root`: a page can't link its way out of its folder.
    pub fn under(root: impl Into<PathBuf>) -> Files {
        Files {
            root: Some(root.into()),
        }
    }
}

impl Fetch for Files {
    fn fetch(&mut self, address: &str) -> Result<Vec<u8>, String> {
        let (page, _) = url::split_fragment(address);
        let page = page.split_once('?').map_or(page, |(p, _)| p);
        let Some(path) = url::file_path(page) else {
            return Err(format!("only `file:` addresses are read here, not `{address}`"));
        };
        if let Some(root) = &self.root {
            let full = path.canonicalize().map_err(|e| e.to_string())?;
            let root = root.canonicalize().map_err(|e| e.to_string())?;
            if !full.starts_with(&root) {
                return Err(format!("`{}` is outside `{}`", full.display(), root.display()));
            }
        }
        std::fs::read(&path).map_err(|e| e.to_string())
    }
}
