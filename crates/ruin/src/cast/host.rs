//! A small web server for a page's viewers: the page, its player, its pictures, and the steps as they come.
//!
//! The steps go as server-sent events, which every browser reads, connects again to by itself, and which need nothing
//! but HTTP. The app's own thread does all of it, once a frame, and never waits: a viewer who's slow gets less.

use crate::Change;
use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{Ask, PLAYER_JS, Source};
use crate::document::{Document, User};

/// The port to use when there's no other in mind.
pub const PORT: u16 = 7979;

/// How long a connection has to say what it wants, or to take an answer.
const PATIENCE: Duration = Duration::from_secs(10);
/// How often a viewer hears something, so that one who left is noticed.
const PULSE: Duration = Duration::from_secs(15);
/// The most connections at once.
const CONNECTIONS: usize = 64;
/// The longest head of a request, and the longest ask.
const HEAD: usize = 16 * 1024;
const ASK: usize = 64 * 1024;
/// What may wait for a viewer who's slow: past this they miss steps, and get the whole page when they've caught up.
const WAITING: usize = 4 * 1024 * 1024;

/// What only this host's own page may do: load from here, and run its one script.
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
                      font-src 'self' data:; connect-src 'self'; frame-src 'self'; frame-ancestors 'self'; \
                      base-uri 'self'; form-action 'none'";

const OUTSIDE: &str = r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Ruin</title>
<link rel="stylesheet" href="/ruin/frame.css">
<body><script src="/ruin/frame.js"></script></body>
</html>
"#;
const FRAME_CSS: &str = "html, body { margin: 0; height: 100%; overflow: hidden; background: transparent }
iframe { position: absolute; left: 0; top: 0; width: 100%; height: 100%; border: 0; transform-origin: 0 0 }
";
const FRAME_JS: &str = "// The page has a frame of its own, to be laid out at the app's size and scaled to this one's.
const frame = document.createElement(\"iframe\");
frame.src = `/ruin/page${location.search}`;
document.body.append(frame);
";
const PAGE: &str = r#"<!doctype html>
<html data-ruin-cast>
<meta charset="utf-8">
<base href="/">
<title>Ruin</title>
<link rel="stylesheet" href="/ruin/page.css">
<body><script src="/ruin/player.js"></script></body>
</html>
"#;
/// The page's font where it names none, and no scrollbars of the browser's own around it: they'd take room Ruin's don't.
const PAGE_CSS: &str = "@font-face { font-family: Inter; src: url(/ruin/inter.ttf); font-weight: 100 900 }
@font-face { font-family: Inter; src: url(/ruin/inter-italic.ttf); font-weight: 100 900; font-style: italic }
:root { font-family: Inter; scrollbar-width: none }
";

/// Who can open the page: see [`Host::here`] and [`Host::network`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Listen {
    /// The programs on this computer, at a port (0 takes a free one).
    Here(u16),
    /// Every computer that can reach this one, with a code.
    Network { port: u16, code: String },
}

impl Listen {
    /// Starts to listen there.
    pub fn host(&self) -> io::Result<Host> {
        match self {
            Listen::Here(port) => Host::here(*port),
            Listen::Network { port, code } => Host::network(*port, code),
        }
    }
}

/// Shows the app's page in browsers as it runs: a browser source in OBS, a phone, a second screen.
///
/// ```no_run
/// # use ruin::{Document, Viewport};
/// # let mut hud = Document::new();
/// # let viewport = Viewport { width: 1920.0, height: 1080.0, auto_height: false };
/// let mut cast = ruin::cast::Host::here(ruin::cast::PORT)?;
/// println!("add a browser source in OBS: {}", cast.url());
/// loop {
///     // The game's frame:
///     hud.update(viewport);
///     cast.frame(&mut hud);
///     # break;
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Debug)]
pub struct Host {
    listener: TcpListener,
    /// What someone on another computer has to know.
    code: Option<String>,
    source: Source,
    connections: Vec<Connection>,
    files: Vec<(String, &'static str, Arc<[u8]>)>,
    folder: Option<PathBuf>,
    asks: Option<User>,
    period: Duration,
    stepped: Option<Instant>,
}

#[derive(Debug)]
struct Connection {
    stream: TcpStream,
    /// When it came, or was last heard of or sent to.
    since: Instant,
    heard: Vec<u8>,
    /// What's to go out, and how much of the first has gone.
    waiting: VecDeque<Arc<[u8]>>,
    gone: usize,
    what: Doing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Doing {
    /// Saying what it wants.
    Asking,
    /// Taking an answer, and then it's over.
    Answered,
    /// Watching, and yet to get the whole page.
    New,
    /// Watching, with every step so far on its way.
    Watching,
    /// Over.
    Over,
}

impl Host {
    /// Listens on this computer alone, at `port`; 0 takes a free one ([`Host::url`] says which). OBS on the same
    /// computer needs no more.
    pub fn here(port: u16) -> io::Result<Host> {
        Host::at((Ipv4Addr::LOCALHOST, port).into(), None)
    }

    /// Listens on every network this computer is on, at `port`, for a second computer that streams or a phone. Its
    /// address then ends in `code`, and whoever has it sees the page: make one that can't be guessed, and keep it, so
    /// that the address stays the same. What's sent isn't encrypted: others on the network could read it.
    pub fn network(port: u16, code: &str) -> io::Result<Host> {
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
        if code.len() < 8 || !code.chars().all(plain) {
            let why = "a code needs 8 characters or more, of letters, digits, - and _";
            return Err(io::Error::new(ErrorKind::InvalidInput, why));
        }
        Host::at((Ipv4Addr::UNSPECIFIED, port).into(), Some(code.to_owned()))
    }

    pub(super) fn at(address: SocketAddr, code: Option<String>) -> io::Result<Host> {
        let listener = TcpListener::bind(address)?;
        listener.set_nonblocking(true)?;
        Ok(Host {
            listener,
            code,
            source: Source::new(),
            connections: Vec::new(),
            files: Vec::new(),
            folder: None,
            asks: None,
            period: Duration::from_millis(33),
            stepped: None,
        })
    }

    /// Where it listens.
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// The page's address in a browser on this computer. On another, this computer's own goes in place of `127.0.0.1`.
    pub fn url(&self) -> String {
        let port = self.address().map_or(0, |a| a.port());
        match &self.code {
            Some(code) => format!("http://127.0.0.1:{port}/?code={code}"),
            None => format!("http://127.0.0.1:{port}/"),
        }
    }

    /// The most steps to send in a second: 30 unless told another. The page's own animations run at the viewer's own
    /// rate whatever this is; it's what the app changes by itself that moves in steps.
    pub fn set_rate(&mut self, steps: f32) -> Change {
        Change::set(
            &mut self.period,
            Duration::from_secs_f32(1.0 / steps.clamp(0.1, 1000.0)),
        )
    }

    /// Lets viewers use the page, as `user`, or only look (`None`, as it starts): see [`Source::answer`]. Whoever can
    /// open the page can then press its buttons.
    pub fn allow_asks(&mut self, user: Option<User>) {
        self.asks = user;
    }

    /// Has a file for the page: `path` is what the page calls it (`img/sword.png`), and `kind` what it is
    /// (`image/png`).
    pub fn add_file(&mut self, path: &str, kind: &'static str, bytes: impl Into<Arc<[u8]>>) {
        let path = path.trim_start_matches("./").trim_start_matches('/').to_owned();
        self.files.retain(|(p, ..)| *p != path);
        self.files.push((path, kind, bytes.into()));
    }

    /// Has every picture and font in `folder`, the page's own, and the folders in it. Other files there aren't given
    /// out.
    pub fn add_folder(&mut self, folder: impl AsRef<Path>) -> io::Result<()> {
        self.folder = Some(folder.as_ref().canonicalize()?);
        Ok(())
    }

    /// How many have the page open.
    pub fn viewers(&self) -> usize {
        let watches = |c: &&Connection| matches!(c.what, Doing::New | Doing::Watching);
        self.connections.iter().filter(watches).count()
    }

    /// What it knows of the page: which number goes for which element.
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// Hears and tells the viewers, without waiting for any: call it once a frame, after `doc`'s update. It costs
    /// next to nothing while nobody watches.
    pub fn frame(&mut self, doc: &mut Document) {
        profiling::scope!("ruin cast");
        self.accept();
        for i in 0..self.connections.len() {
            self.hear(i, doc);
        }
        let watched = self.connections.iter().any(|c| c.what == Doing::Watching);
        let new = self
            .connections
            .iter()
            .any(|c| c.what == Doing::New && c.waiting.is_empty());
        // A frame comes a little early or late.
        let slack = Duration::from_millis(4);
        let due = watched && self.stepped.is_none_or(|t| t.elapsed() + slack >= self.period);
        if due || new {
            self.stepped = Some(Instant::now());
            let step = self.source.step(doc);
            if let Some(step) = &step {
                let event = event(&step.to_json());
                for c in self.connections.iter_mut().filter(|c| c.what == Doing::Watching) {
                    c.tell(&event);
                }
            }
            if new {
                let step = step.filter(|s| s.whole).unwrap_or_else(|| self.source.whole(doc));
                let event = event(&step.to_json());
                for c in &mut self.connections {
                    if c.what == Doing::New && c.waiting.is_empty() {
                        c.waiting.push_back(event.clone());
                        c.what = Doing::Watching;
                    }
                }
            }
        }
        for c in &mut self.connections {
            c.send();
        }
        self.connections.retain(|c| c.what != Doing::Over);
    }

    fn accept(&mut self) {
        // Whatever goes wrong with one connection is that one's trouble.
        while let Ok((stream, _)) = self.listener.accept() {
            if self.connections.len() < CONNECTIONS && stream.set_nonblocking(true).is_ok() {
                _ = stream.set_nodelay(true);
                self.connections.push(Connection {
                    stream,
                    since: Instant::now(),
                    heard: Vec::new(),
                    waiting: VecDeque::new(),
                    gone: 0,
                    what: Doing::Asking,
                });
            }
        }
    }

    fn hear(&mut self, i: usize, doc: &mut Document) {
        let c = &mut self.connections[i];
        c.listen();
        if c.what != Doing::Asking {
            return;
        }
        let Some(end) = c.heard.windows(4).position(|w| w == b"\r\n\r\n") else {
            if c.heard.len() > HEAD {
                c.answer("431 Request Header Fields Too Large", "text/plain", "", b"");
            }
            return;
        };
        let head = String::from_utf8_lossy(&c.heard[..end]).into_owned();
        let Some(request) = Request::read(&head) else {
            c.answer("400 Bad Request", "text/plain", "", b"");
            return;
        };
        if request.length > ASK {
            c.answer("413 Content Too Large", "text/plain", "", b"");
            return;
        }
        let Some(body) = c.heard.get(end + 4..end + 4 + request.length) else {
            return;
        };
        let body = String::from_utf8_lossy(body).into_owned();
        self.reply(i, &request, &body, doc);
    }

    fn reply(&mut self, i: usize, request: &Request<'_>, body: &str, doc: &mut Document) {
        // A site somewhere can have its own name lead here, for a browser on this computer to read the page to it.
        let here = |host: &str| {
            let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
            name.eq_ignore_ascii_case("localhost") || name.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
        };
        let (path, query) = request.target.split_once('?').unwrap_or((request.target, ""));
        let port = self.address().map_or(0, |a| a.port());
        let cookie = format!("ruin-cast-{port}=");
        let allowed = match &self.code {
            None => here(request.host),
            Some(code) => {
                let given = query.split('&').find_map(|p| p.strip_prefix("code="));
                let kept = request.cookie.split(';').find_map(|c| c.trim().strip_prefix(&*cookie));
                given == Some(code) || kept == Some(code)
            }
        };
        let c = &mut self.connections[i];
        if !allowed {
            let why = "This page needs its code: open the whole address the app shows.";
            c.answer("403 Forbidden", "text/plain", "", why.as_bytes());
            return;
        }
        // Pictures and fonts the page asks for have no code in their address.
        let keep = self.code.as_ref().map_or(String::new(), |code| {
            format!("Set-Cookie: {cookie}{code}; Path=/; HttpOnly; SameSite=Strict\r\n")
        });
        let text = "text/plain";
        match (request.method, path) {
            ("GET", "/") => c.answer("200 OK", "text/html; charset=utf-8", &keep, OUTSIDE.as_bytes()),
            ("GET", "/ruin/page") => c.answer("200 OK", "text/html; charset=utf-8", &keep, PAGE.as_bytes()),
            ("GET", "/ruin/frame.css") => c.answer("200 OK", "text/css", "", FRAME_CSS.as_bytes()),
            ("GET", "/ruin/frame.js") => c.answer("200 OK", "text/javascript", "", FRAME_JS.as_bytes()),
            ("GET", "/ruin/player.js") => c.answer("200 OK", "text/javascript", "", PLAYER_JS.as_bytes()),
            ("GET", "/ruin/page.css") => c.answer("200 OK", "text/css", "", PAGE_CSS.as_bytes()),
            ("GET", "/ruin/inter.ttf") => c.answer("200 OK", "font/ttf", "", crate::text::INTER),
            ("GET", "/ruin/inter-italic.ttf") => c.answer("200 OK", "font/ttf", "", crate::text::INTER_ITALIC),
            ("GET", "/ruin/stream") => {
                let mut head = head("200 OK", "text/event-stream", "");
                head.push_str("\r\n");
                if self.asks.is_some() {
                    head.push_str("event: asks\ndata: \n\n");
                }
                c.waiting.push_back(head.into_bytes().into());
                c.what = Doing::New;
            }
            ("POST", "/ruin/ask") => {
                // Another site's page can send to this address too, but it can't say it's this one's.
                let origin = request.origin.strip_prefix("http://");
                let ask = Ask::from_json(body);
                match (self.asks, ask) {
                    (Some(user), Ok(ask)) if origin.is_some_and(|o| o.eq_ignore_ascii_case(request.host)) => {
                        c.answer("204 No Content", text, "", b"");
                        self.source.answer(doc, user, &ask);
                    }
                    (Some(_), Err(e)) => c.answer("400 Bad Request", text, "", e.to_string().as_bytes()),
                    _ => c.answer("403 Forbidden", text, "", b"This page is only for looking at."),
                }
            }
            ("GET", _) => {
                let name = decoded(path.trim_start_matches('/'));
                let own = self.files.iter().find(|(p, ..)| *p == name);
                let found = own.map(|(_, kind, bytes)| (*kind, bytes.to_vec()));
                match found.or_else(|| in_folder(self.folder.as_deref()?, &name)) {
                    Some((kind, bytes)) => c.answer("200 OK", kind, "", &bytes),
                    None => c.answer("404 Not Found", text, "", b""),
                }
            }
            _ => c.answer("405 Method Not Allowed", text, "", b""),
        }
    }
}

/// What a request says, as far as this server minds it.
struct Request<'a> {
    method: &'a str,
    target: &'a str,
    host: &'a str,
    origin: &'a str,
    cookie: &'a str,
    length: usize,
}

impl Request<'_> {
    fn read(head: &str) -> Option<Request<'_>> {
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let mut request = Request {
            method: first.next()?,
            target: first.next()?,
            host: "",
            origin: "",
            cookie: "",
            length: 0,
        };
        for line in lines {
            let (name, value) = line.split_once(':')?;
            let value = value.trim();
            match name.to_ascii_lowercase().as_str() {
                "host" => request.host = value,
                "origin" => request.origin = value,
                "cookie" => request.cookie = value,
                "content-length" => request.length = value.parse().ok()?,
                // It would have to be read in pieces, which no browser sends.
                "transfer-encoding" => return None,
                _ => {}
            }
        }
        Some(request)
    }
}

/// `%20` and the rest, as the characters they are.
fn decoded(path: &str) -> String {
    let b = path.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| path.get(i + 1..i + 3)).flatten();
        match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(c) => {
                out.push(c);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Whether `name` is a path down from a folder and nothing else: no drive, no other root, no way up. It's asked before
/// the disk is, and the same on every system.
pub(super) fn plain(name: &str) -> bool {
    !name.contains(['\\', ':']) && Path::new(name).components().all(|c| matches!(c, Component::Normal(_)))
}

/// A picture or a font in `folder`, and what it is. Nothing outside it, wherever a name or a link in it leads.
fn in_folder(folder: &Path, name: &str) -> Option<(&'static str, Vec<u8>)> {
    if !plain(name) {
        return None;
    }
    let path = folder.join(name).canonicalize().ok()?;
    let kind = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => return None,
    };
    path.starts_with(folder)
        .then(|| std::fs::read(&path).ok())?
        .map(|b| (kind, b))
}

fn event(json: &str) -> Arc<[u8]> {
    format!("data: {json}\n\n").into_bytes().into()
}

fn head(status: &str, kind: &str, more: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nCache-Control: no-store\r\nConnection: close\r\n\
         X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {POLICY}\r\n{more}"
    )
}

impl Connection {
    /// Reads what has come. What a viewer says while it watches is nothing, but its end is heard here.
    fn listen(&mut self) {
        let mut some = [0; 4096];
        // Not without end: the others wait.
        for _ in 0..32 {
            match self.stream.read(&mut some) {
                Ok(0) => {
                    self.what = Doing::Over;
                    return;
                }
                Ok(n) => {
                    if self.what == Doing::Asking {
                        self.heard.extend_from_slice(&some[..n]);
                    }
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.what = Doing::Over;
                    return;
                }
            }
        }
        if matches!(self.what, Doing::Asking | Doing::Answered) && self.since.elapsed() > PATIENCE {
            self.what = Doing::Over;
        }
    }

    fn answer(&mut self, status: &str, kind: &str, more: &str, body: &[u8]) {
        let mut out = head(status, kind, more).into_bytes();
        out.extend_from_slice(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes());
        out.extend_from_slice(body);
        self.waiting.push_back(out.into());
        self.what = Doing::Answered;
        self.since = Instant::now();
    }

    /// One more event for someone who watches; or, when they're far behind, the whole page once they've caught up.
    fn tell(&mut self, event: &Arc<[u8]>) {
        let waiting: usize = self.waiting.iter().map(|e| e.len()).sum();
        if waiting + event.len() > WAITING && !self.waiting.is_empty() {
            // The one that's partly gone has to end.
            self.waiting.truncate(usize::from(self.gone > 0));
            self.what = Doing::New;
            return;
        }
        self.waiting.push_back(event.clone());
    }

    fn send(&mut self) {
        if self.waiting.is_empty() && self.what == Doing::Watching && self.since.elapsed() > PULSE {
            self.waiting.push_back(b":\n\n".as_slice().into());
        }
        while let Some(first) = self.waiting.front() {
            match self.stream.write(&first[self.gone..]) {
                Ok(0) => {
                    self.what = Doing::Over;
                    return;
                }
                Ok(n) => {
                    self.since = Instant::now();
                    self.gone += n;
                    if self.gone == first.len() {
                        self.waiting.pop_front();
                        self.gone = 0;
                    }
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) if e.kind() == ErrorKind::WouldBlock => return,
                Err(_) => {
                    self.what = Doing::Over;
                    return;
                }
            }
        }
        if self.what == Doing::Answered {
            _ = self.stream.shutdown(std::net::Shutdown::Write);
            self.what = Doing::Over;
        }
    }
}
