//! The bytes between a device and the computer that inspects it: whatever carries them is a [`Link`].

use std::collections::VecDeque;
use std::io;
use std::sync::{Arc, Mutex, PoisonError};

/// What carries a [`Device`](super::Device)'s bytes to a [`Viewer`](super::Viewer) and back: a TCP connection
/// ([`TcpHost`](super::TcpHost) and [`TcpLink`](super::TcpLink)), a serial port, a console's own debug channel.
///
/// Both ends ask it once a frame, so nothing here waits: a call does what it can at once and returns. It may lose or
/// damage bytes (say so with [`Link::is_reliable`]): messages are cut into pieces with a checksum each, and a piece that
/// didn't arrive is sent again.
///
/// ```
/// use ruin::remote::Link;
/// use std::io::{self, Read, Write};
///
/// /// A serial port opened so that its reads and writes return at once.
/// struct Serial(std::fs::File);
///
/// impl Link for Serial {
///     fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
///         match self.0.write(bytes) {
///             Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(0),
///             sent => sent,
///         }
///     }
///
///     fn receive(&mut self, into: &mut [u8]) -> io::Result<usize> {
///         match self.0.read(into) {
///             Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(0),
///             read => read,
///         }
///     }
/// }
/// ```
pub trait Link {
    /// Sends as many of `bytes`, from the first, as it can without waiting, and says how many: 0 when it can't take
    /// any now. An error when the other end is gone.
    fn send(&mut self, bytes: &[u8]) -> io::Result<usize>;

    /// Reads what has come into `into` without waiting, and says how many bytes: 0 when there are none now. An error
    /// when the other end is gone.
    fn receive(&mut self, into: &mut [u8]) -> io::Result<usize>;

    /// Whether every byte sent arrives, in order, as TCP's do. A damaged piece on such a link is no accident: the
    /// other end speaks something else, and is let go. False unless told: then what's damaged is skipped and asked
    /// for again.
    fn is_reliable(&self) -> bool {
        false
    }

    /// A number that changes when another viewer takes the link, for a link that can tell: the device starts afresh.
    fn visit(&self) -> u64 {
        0
    }

    /// Whether others than who holds the device can reach it, as on a network. A [`Device`](super::Device) on such a
    /// link answers only a viewer that gives the code the device shows ([`Device::code`](super::Device::code)).
    fn is_open_to_others(&self) -> bool {
        false
    }

    /// The viewer now on the link said a proper hello, with the code if there's one.
    fn greeted(&mut self) {}

    /// Lets go of the viewer now on the link, where the link has connections to end.
    fn hang_up(&mut self) {}
}

impl<L: Link + ?Sized> Link for Box<L> {
    fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
        (**self).send(bytes)
    }

    fn receive(&mut self, into: &mut [u8]) -> io::Result<usize> {
        (**self).receive(into)
    }

    fn is_reliable(&self) -> bool {
        (**self).is_reliable()
    }

    fn visit(&self) -> u64 {
        (**self).visit()
    }

    fn is_open_to_others(&self) -> bool {
        (**self).is_open_to_others()
    }

    fn greeted(&mut self) {
        (**self).greeted();
    }

    fn hang_up(&mut self) {
        (**self).hang_up();
    }
}

/// The most bytes on their way in one direction of a [`pipe`].
const PIPE: usize = 1 << 20;

#[derive(Debug, Default)]
struct Way {
    bytes: VecDeque<u8>,
    closed: bool,
}

/// One end of a link inside one program: see [`pipe`].
#[derive(Debug)]
pub struct Pipe {
    out: Arc<Mutex<Way>>,
    back: Arc<Mutex<Way>>,
}

/// A link inside one program, both its ends: for a page inspected by the program that shows it, and for tests.
pub fn pipe() -> (Pipe, Pipe) {
    let (a, b) = (Arc::<Mutex<Way>>::default(), Arc::<Mutex<Way>>::default());
    let other = Pipe {
        out: b.clone(),
        back: a.clone(),
    };
    (Pipe { out: a, back: b }, other)
}

fn gone() -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, "the other end of the link is gone")
}

impl Link for Pipe {
    fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut way = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        if way.closed {
            return Err(gone());
        }
        let n = bytes.len().min(PIPE - way.bytes.len().min(PIPE));
        way.bytes.extend(&bytes[..n]);
        Ok(n)
    }

    fn receive(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let mut way = self.back.lock().unwrap_or_else(PoisonError::into_inner);
        if way.closed && way.bytes.is_empty() {
            return Err(gone());
        }
        let n = into.len().min(way.bytes.len());
        for (to, from) in into.iter_mut().zip(way.bytes.drain(..n)) {
            *to = from;
        }
        Ok(n)
    }

    fn is_reliable(&self) -> bool {
        true
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        for way in [&self.out, &self.back] {
            way.lock().unwrap_or_else(PoisonError::into_inner).closed = true;
        }
    }
}
