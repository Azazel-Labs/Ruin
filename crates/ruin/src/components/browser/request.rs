//! What a [`super::Browser`] asks its host for, and how the host answers: in its own time, from any thread.

use std::sync::{Arc, Mutex};

/// Which of a [`super::Browser`]'s requests an answer is for. Plain data: it goes to other threads, and into C
/// as its number ([`RequestId::get`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RequestId(pub(crate) u64);

impl RequestId {
    /// Its number, unique in its browser, never 0.
    pub fn get(self) -> u64 {
        self.0
    }

    /// The id numbered `n` ([`RequestId::get`]).
    pub fn from_raw(n: u64) -> RequestId {
        RequestId(n)
    }
}

/// What a request is for, so a host can treat them differently: give pages priority, say, or cache images.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestKind {
    /// A page to show.
    Page,
    /// A style sheet a page links to. The page is shown once all of its are answered.
    StyleSheet,
    /// An image a page or its style sheets name.
    Image,
    /// A script a page names (`src`), asked for only with a scripting engine.
    Script,
    /// A font file a page's `@font-face` rules name. Its text is drawn in the next font of its `font-family`
    /// until it's answered.
    Font,
}

/// Something a [`super::Browser`] needs: the bytes at `url`. Answer it with [`super::Browser::respond`] or a
/// [`Responder`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: RequestId,
    /// An absolute address, without a `#fragment`.
    pub url: String,
    pub kind: RequestKind,
}

/// The answer to a [`Request`] that got its bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Response {
    pub bytes: Vec<u8>,
    /// Where the bytes came from in the end, when a redirect moved the request: what a page's relative links
    /// resolve against. `None` when it's the address asked for.
    pub url: Option<String>,
}

impl Response {
    /// Bytes from the address asked for.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Response {
        Response {
            bytes: bytes.into(),
            url: None,
        }
    }

    /// Bytes from `url`, where a redirect moved the request.
    pub fn moved(bytes: impl Into<Vec<u8>>, url: impl Into<String>) -> Response {
        Response {
            bytes: bytes.into(),
            url: Some(url.into()),
        }
    }
}

/// Answers a [`super::Browser`]'s requests from anywhere: a network callback, another thread. The browser takes
/// the answers at its next [`super::Browser::poll`]. Clones answer the same browser.
#[derive(Clone, Default)]
pub struct Responder(pub(crate) Arc<Mutex<Vec<Answer>>>);

/// A request's answer, as a host gave it.
pub(crate) type Answer = (RequestId, Result<Response, String>);

impl Responder {
    /// Answers request `id`: its bytes, or why there are none. An answer to a request the browser no longer
    /// wants (its page was left) is dropped.
    pub fn respond(&self, id: RequestId, result: Result<Response, String>) {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((id, result));
    }

    pub(crate) fn take(&self) -> Vec<Answer> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
    }
}

impl std::fmt::Debug for Responder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Responder").finish()
    }
}
