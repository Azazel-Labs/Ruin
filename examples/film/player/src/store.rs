//! The film's files. In the film as one file they're all packed. The website's page (`FILM_STREAMED=1`) has the voice, the
//! larger pictures and the other languages' fonts beside it, and `page.html` fetches them a little ahead of the film
//! ([`Player::wants`](crate::web::Player::wants)).

use std::collections::BTreeMap;
use std::sync::Mutex;

/// Where a file is.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    Packed(&'static [u8]),
    /// Beside the page, under this name, which is made of what's in it.
    Beside(&'static str),
}

/// What was fetched, by name. It's kept: the whole film is 12 MB.
static ARRIVED: Mutex<BTreeMap<String, &'static [u8]>> = Mutex::new(BTreeMap::new());

impl Source {
    /// What's in the file, or nothing while it isn't here.
    pub fn get(self) -> Option<&'static [u8]> {
        match self {
            Source::Packed(bytes) => Some(bytes),
            Source::Beside(name) => ARRIVED.lock().unwrap().get(name).copied(),
        }
    }

    /// The name to fetch it by, if it isn't here.
    pub fn missing(self) -> Option<&'static str> {
        match self {
            Source::Beside(name) if self.get().is_none() => Some(name),
            _ => None,
        }
    }
}

/// The file `name` is here.
pub fn arrived(name: &str, bytes: Vec<u8>) {
    ARRIVED
        .lock()
        .unwrap()
        .entry(name.into())
        .or_insert_with(|| bytes.leak());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_missing_until_it_arrives() {
        let voice = Source::Beside("test.mp3");
        assert_eq!((voice.get(), voice.missing()), (None, Some("test.mp3")));
        arrived("test.mp3", vec![1, 2]);
        // Fetched twice, the first is kept.
        arrived("test.mp3", vec![3]);
        assert_eq!((voice.get(), voice.missing()), (Some(&[1, 2][..]), None));
        assert_eq!(Source::Packed(b"a").missing(), None);
    }
}
