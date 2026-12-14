//! Where a [`super::Browser`] gets pages and what they link to: a host's [`Fetch`].

use std::path::PathBuf;

use super::url;

/// What a [`super::Browser`] reads pages, style sheets, images and scripts with. Sprig fetches nothing itself:
/// [`Files`] reads `file:` addresses from this machine, and a host that wants the web passes an HTTP client of
/// its own (or a closure around one), which also decides what it may reach and how long it waits.
pub trait Fetch: Send {
    /// The bytes at `url`, an absolute address, or why they can't be had.
    fn fetch(&mut self, url: &str) -> Result<Vec<u8>, String>;

    /// The bytes at `url`, as [`Fetch::fetch`] has them, and the address they came from in the end when a
    /// redirect moved it, which a page's relative links resolve against. By default nothing moves.
    fn fetch_followed(&mut self, url: &str) -> Result<(Vec<u8>, Option<String>), String> {
        self.fetch(url).map(|bytes| (bytes, None))
    }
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

/// Reads `http:` and `https:` addresses from the web (feature `web`), following redirects, and `file:` ones
/// as [`Files`] does.
#[cfg(feature = "web")]
pub struct Web {
    agent: ureq::Agent,
    files: Files,
    limit: u64,
}

#[cfg(feature = "web")]
impl Web {
    /// Waits up to 30 seconds for a response, and reads up to 32 MiB of one.
    pub fn new() -> Web {
        Web::with(std::time::Duration::from_secs(30), 32 << 20)
    }

    /// Waits up to `timeout` for a whole response, and reads up to `limit` bytes of one.
    pub fn with(timeout: std::time::Duration, limit: u64) -> Web {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .user_agent("Sprig")
            .build()
            .into();
        Web {
            agent,
            files: Files::new(),
            limit,
        }
    }

    /// Reads `file:` addresses with `files`: [`Files::under`] keeps them in a folder.
    pub fn files(mut self, files: Files) -> Web {
        self.files = files;
        self
    }
}

#[cfg(feature = "web")]
impl Default for Web {
    fn default() -> Web {
        Web::new()
    }
}

#[cfg(feature = "web")]
impl Fetch for Web {
    fn fetch(&mut self, url: &str) -> Result<Vec<u8>, String> {
        self.fetch_followed(url).map(|(bytes, _)| bytes)
    }

    fn fetch_followed(&mut self, address: &str) -> Result<(Vec<u8>, Option<String>), String> {
        use ureq::ResponseExt;
        match url::scheme(address).as_deref() {
            Some("http" | "https") => {}
            _ => return self.files.fetch(address).map(|bytes| (bytes, None)),
        }
        let mut response = self.agent.get(address).call().map_err(|e| e.to_string())?;
        let landed = response.get_uri().to_string();
        let bytes = response
            .body_mut()
            .with_config()
            .limit(self.limit)
            .read_to_vec()
            .map_err(|e| e.to_string())?;
        Ok((bytes, (landed != address).then_some(landed)))
    }
}
