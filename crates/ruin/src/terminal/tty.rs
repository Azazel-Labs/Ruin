//! The terminal itself: taken over as the page opens, and given back as it was however the page ends.

use std::io::{self, IsTerminal as _, Read as _, Write as _};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use termina::{PlatformTerminal, Terminal as _};

use super::parse::{Heard, Parser};

/// How long an Escape waits for the rest of a sequence before it's a key.
const ESCAPE: Duration = Duration::from_millis(30);

/// How long the terminal gets to say what's still on its way when the page closes.
const LAST_WORDS: Duration = Duration::from_millis(300);

/// Another screen than the shell's, no cursor, no wrapping; the mouse (every move, by cells), focus, pastes marked as
/// such, dark and light, and keys as Kitty tells them where the terminal can: all of it (31), as Kitty 0.32 says Tab and
/// Enter again when they're let go if asked for less. What a terminal doesn't know, it leaves.
const ENTER: &str = "\x1b[22;2t\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1000h\x1b[?1002h\x1b[?1003h\x1b[?1006h\x1b[?1004h\
                     \x1b[?2004h\x1b[?2031h\x1b[>31u\x1b[5 q";

/// All of that back, last first.
const LEAVE: &str = "\x1b[?2026l\x1b[<u\x1b[0 q\x1b[?2031l\x1b[?2004l\x1b[?1004l\x1b[?1016l\x1b[?1006l\x1b[?1003l\
                     \x1b[?1002l\x1b[?1000l\x1b[?7h\x1b[0m\x1b[?25h\x1b[?1049l\x1b[23;2t";

/// Columns and rows, and pixels where it says.
pub(crate) type Size = ((usize, usize), Option<(u32, u32)>);

/// Asks what the terminal is, which is asked last of all: a frame's own question may still be on its way.
const GOODBYE: &str = "\x1b[c";

/// Whether `bytes` have the answer to [`GOODBYE`]: `CSI ? 61 ; 4 c`.
fn answered(bytes: &[u8]) -> bool {
    let starts = bytes.windows(3).enumerate().filter(|(_, w)| w == b"\x1b[?");
    let mut ends = starts.map(|(i, _)| {
        let rest = &bytes[i + 3..];
        rest.iter().find(|b| !b.is_ascii_digit() && **b != b';')
    });
    ends.any(|end| end == Some(&b'c'))
}

/// The reader's and other threads' news.
enum News {
    Bytes(Vec<u8>),
    /// A [`Waker`] was called.
    Woken,
    /// The terminal is gone, or the program is asked to end.
    Gone,
    /// The terminal has another size.
    #[cfg(unix)]
    Resized,
}

/// Wakes a page in a terminal from any thread, for something of the app's own that it's to show. Clones wake the same
/// page.
#[derive(Clone, Debug)]
pub struct Waker(Sender<News>);

impl Waker {
    /// Calls the app again soon, and shows what it changes. Does nothing once the page has closed.
    pub fn wake(&self) {
        _ = self.0.send(News::Woken);
    }
}

/// What waiting for news ended with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Woke {
    /// The time's up, or the terminal said something.
    Time,
    /// The app was woken.
    App,
    /// The page has nowhere to be any more.
    Gone,
}

pub(crate) struct Tty {
    /// `None` only while it's opened again.
    terminal: Option<PlatformTerminal>,
    news: Receiver<News>,
    sender: Sender<News>,
    parser: Parser,
    /// Whether the terminal is the page's, for the panic hook to know what to give back.
    taken: Arc<AtomicBool>,
    /// The reader is to end with what it reads next.
    closing: Arc<AtomicBool>,
    #[cfg(unix)]
    signals: signal_hook::iterator::Handle,
}

impl Tty {
    pub(crate) fn open() -> Result<Tty, String> {
        if !io::stdout().is_terminal() || (cfg!(windows) && !io::stdin().is_terminal()) {
            return Err("this program shows itself in a terminal, and its output isn't one".to_owned());
        }
        let mut terminal = PlatformTerminal::new().map_err(|e| format!("the terminal: {e}"))?;
        let taken = Arc::new(AtomicBool::new(false));
        terminal.set_panic_hook({
            let taken = taken.clone();
            // The message goes to the shell's screen, where it's still there after.
            move |out| {
                if taken.swap(false, Ordering::SeqCst) {
                    _ = out.write_all(LEAVE.as_bytes());
                }
            }
        });
        let (sender, news) = mpsc::channel();
        let closing = Arc::new(AtomicBool::new(false));
        #[cfg(unix)]
        let signals = {
            use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM, SIGWINCH};
            let mut signals = signal_hook::iterator::Signals::new([SIGHUP, SIGINT, SIGTERM, SIGWINCH])
                .map_err(|e| format!("the terminal: {e}"))?;
            let handle = signals.handle();
            let sender = sender.clone();
            thread("ruin signals", move || {
                for signal in signals.forever() {
                    let news = match signal {
                        SIGWINCH => News::Resized,
                        _ => News::Gone,
                    };
                    if sender.send(news).is_err() {
                        return;
                    }
                }
            })?;
            handle
        };
        let mut tty = Tty {
            terminal: Some(terminal),
            news,
            sender: sender.clone(),
            parser: Parser::default(),
            taken,
            closing: closing.clone(),
            #[cfg(unix)]
            signals,
        };
        tty.enter().map_err(|e| format!("the terminal: {e}"))?;
        thread("ruin terminal", move || read(&sender, &closing))?;
        Ok(tty)
    }

    pub(crate) fn waker(&self) -> Waker {
        Waker(self.sender.clone())
    }

    fn terminal(&mut self) -> io::Result<&mut PlatformTerminal> {
        self.terminal.as_mut().ok_or_else(|| io::Error::other("it's gone"))
    }

    fn enter(&mut self) -> io::Result<()> {
        self.terminal()?.enter_raw_mode()?;
        self.taken.store(true, Ordering::SeqCst);
        self.send(ENTER.as_bytes())
    }

    /// Takes the terminal again if a panic on another thread, which the program lived through, gave it back. Returns
    /// whether it did: there's nothing of the page's on it then.
    pub(crate) fn reenter(&mut self) -> io::Result<bool> {
        let gone = !self.taken.load(Ordering::SeqCst);
        if gone {
            // The hook put back every mode it had before it was first opened, which the new one takes from there.
            self.terminal = None;
            self.terminal = Some(PlatformTerminal::new()?);
            self.enter()?;
        }
        Ok(gone)
    }

    pub(crate) fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        let terminal = self.terminal()?;
        terminal.write_all(bytes)?;
        terminal.flush()
    }

    /// Its size in columns and rows, and in pixels where it says so.
    pub(crate) fn size(&mut self) -> io::Result<Size> {
        let size = self.terminal()?.get_dimensions()?;
        let pixels = size.pixel_width.zip(size.pixel_height);
        Ok((
            (size.cols.max(1).into(), size.rows.max(1).into()),
            pixels
                .map(|(w, h)| (w.into(), h.into()))
                .filter(|&(w, h)| w > 0 && h > 0),
        ))
    }

    /// Waits for news, until `until` at the latest, and tells what the terminal said. What's come already doesn't wait.
    pub(crate) fn hear(&mut self, until: Option<Instant>, heard: &mut Vec<Heard>) -> Woke {
        let mut woke = Woke::Time;
        let mut wait = true;
        loop {
            // The rest of a sequence comes at once, if it comes.
            let escape = self.parser.is_waiting().then(|| Instant::now() + ESCAPE);
            let next = if wait || escape.is_some() {
                let until = [until.filter(|_| wait), escape].into_iter().flatten().min();
                match until {
                    None => self.news.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Some(at) => self.news.recv_timeout(at.saturating_duration_since(Instant::now())),
                }
            } else {
                self.news.try_recv().map_err(|_| RecvTimeoutError::Timeout)
            };
            match next {
                Ok(News::Bytes(bytes)) => self.parser.feed(&bytes, heard),
                Ok(News::Woken) => woke = Woke::App,
                Ok(News::Gone) | Err(RecvTimeoutError::Disconnected) => return Woke::Gone,
                #[cfg(unix)]
                Ok(News::Resized) => {}
                Err(RecvTimeoutError::Timeout) => {
                    if escape.is_none_or(|at| Instant::now() < at) {
                        return woke;
                    }
                    self.parser.flush(heard);
                }
            }
            wait = false;
        }
    }
}

impl Drop for Tty {
    fn drop(&mut self) {
        #[cfg(unix)]
        self.signals.close();
        self.closing.store(true, Ordering::SeqCst);
        if self.taken.swap(false, Ordering::SeqCst) {
            // It answers when it's shown and sent all that came before: mouse moves and answers still on their way
            // would be typed into the shell. The reader ends with the answer, and leaves what's typed next alone.
            _ = self.send(format!("{LEAVE}{GOODBYE}").as_bytes());
            let until = Instant::now() + LAST_WORDS;
            let mut heard = Vec::new();
            while !heard.iter().any(|h| matches!(h, Heard::Attributes(_))) && Instant::now() < until {
                heard.clear();
                if self.hear(Some(until), &mut heard) == Woke::Gone {
                    break;
                }
            }
        }
        // The terminal's modes go back as `terminal` is dropped.
    }
}

fn thread(name: &str, run: impl FnOnce() + Send + 'static) -> Result<(), String> {
    std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(run)
        .map(drop)
        .map_err(|e| e.to_string())
}

/// Passes on what the terminal sends, until it's gone or the page has closed.
fn read(news: &Sender<News>, closing: &AtomicBool) {
    // The program's input may be something else than the terminal, which its reader has open.
    #[cfg(unix)]
    let mut input = match std::fs::File::open("/dev/tty") {
        Ok(tty) => tty,
        Err(_) => {
            _ = news.send(News::Gone);
            return;
        }
    };
    #[cfg(windows)]
    let mut input = io::stdin().lock();
    let mut bytes = [0; 4096];
    let mut last = Vec::new();
    loop {
        let said = match input.read(&mut bytes) {
            // Ctrl+Z ends what's read from a console.
            Ok(0) if cfg!(windows) => News::Bytes(vec![0x1a]),
            Ok(n) if n > 0 => News::Bytes(bytes[..n].to_vec()),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            _ => News::Gone,
        };
        let mut over = matches!(said, News::Gone);
        if let News::Bytes(bytes) = &said
            && closing.load(Ordering::SeqCst)
        {
            // The answer to the last question, which may come in two.
            last.extend_from_slice(bytes);
            over |= answered(&last);
        }
        if news.send(said).is_err() || over {
            return;
        }
    }
}
