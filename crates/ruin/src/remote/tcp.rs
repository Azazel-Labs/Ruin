//! The link over TCP: a desktop, a phone or a development kit has it.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use super::Link;

/// The port the tools use when they aren't told another.
pub const PORT: u16 = 7878;
/// How long a connection has to say hello.
const HELLO: Duration = Duration::from_secs(10);
/// How long [`TcpLink::connect`] waits for each address.
const CONNECT: Duration = Duration::from_secs(5);

/// Who hears an app that listens over TCP, and at which port (0 takes a free one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listen {
    /// The programs on this device alone: [`TcpHost::here`].
    Here(u16),
    /// Every computer that can reach it, with a code: [`TcpHost::network`].
    Network(u16),
}

impl Listen {
    /// Starts to listen there.
    pub fn host(self) -> io::Result<TcpHost> {
        match self {
            Listen::Here(port) => TcpHost::here(port),
            Listen::Network(port) => TcpHost::network(port),
        }
    }
}

/// The device's end over TCP: it listens for a viewer, one at a time.
///
/// [`TcpHost::here`] is heard on this device alone, by the programs on it: a page on the machine you develop on, or a
/// phone's, whose port a tool brings over its cable (`adb forward tcp:7878 tcp:7878`). [`TcpHost::network`] is heard by
/// every computer that can reach the device, so a [`Device`](super::Device) on it takes a code that it shows. What goes
/// over the network isn't encrypted: others on it could read the page. Use it on one you trust, or bring the port of
/// [`TcpHost::here`] over with `ssh -L`.
#[derive(Debug)]
pub struct TcpHost {
    listener: TcpListener,
    /// Hears the other kind of address, where the system gives each a socket of its own.
    also: Option<TcpListener>,
    open_to_others: bool,
    viewer: Option<(TcpStream, Instant)>,
    greeted: bool,
    visit: u64,
}

impl TcpHost {
    /// Listens on this device alone, at `port`; 0 takes a free one ([`TcpHost::address`] says which).
    pub fn here(port: u16) -> io::Result<TcpHost> {
        TcpHost::at((Ipv4Addr::LOCALHOST, port).into())
    }

    /// Listens on every network the device is on, at `port`. The [`Device`](super::Device) then has a code to show.
    pub fn network(port: u16) -> io::Result<TcpHost> {
        let mut tries = 0;
        loop {
            let mut host = match TcpHost::at((Ipv6Addr::UNSPECIFIED, port).into()) {
                Ok(host) => host,
                Err(e) if e.kind() == ErrorKind::AddrInUse => return Err(e),
                // A system without IPv6.
                Err(_) => return TcpHost::at((Ipv4Addr::UNSPECIFIED, port).into()),
            };
            // One socket hears both kinds of address on Linux, a Mac and phones, and only its own on Windows and OpenBSD.
            #[allow(deprecated, reason = "it can't be changed any more, but it can be read")]
            if !host.listener.only_v6().unwrap_or(true) {
                return Ok(host);
            }
            match listen((Ipv4Addr::UNSPECIFIED, host.address()?.port()).into()) {
                Ok(listener) => {
                    host.also = Some(listener);
                    return Ok(host);
                }
                // The port that was free for one was taken for the other.
                Err(_) if port == 0 && tries < 20 => tries += 1,
                Err(e) => return Err(e),
            }
        }
    }

    /// Listens at `address`: with a code unless it's this device's own.
    pub fn at(address: SocketAddr) -> io::Result<TcpHost> {
        let listener = listen(address)?;
        Ok(TcpHost {
            open_to_others: !is_here(listener.local_addr()?.ip()),
            listener,
            also: None,
            viewer: None,
            greeted: false,
            visit: 0,
        })
    }

    /// This one as if others could reach it, for a test: heard here alone, so that no firewall asks.
    #[cfg(test)]
    pub(super) fn pretend_open(mut self) -> TcpHost {
        self.open_to_others = true;
        self
    }

    /// Where it listens.
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Takes the next connection, when there's none, and turns others away while there's one.
    fn accept(&mut self) {
        if self
            .viewer
            .as_ref()
            .is_some_and(|(_, since)| !self.greeted && since.elapsed() > HELLO)
        {
            self.hang_up();
        }
        // Whatever goes wrong with one connection is that one's trouble.
        for listener in [Some(&self.listener), self.also.as_ref()].into_iter().flatten() {
            while let Ok((stream, _)) = listener.accept() {
                if self.viewer.is_none() && ready(&stream).is_ok() {
                    self.viewer = Some((stream, Instant::now()));
                    self.greeted = false;
                    self.visit += 1;
                }
            }
        }
    }
}

fn listen(address: SocketAddr) -> io::Result<TcpListener> {
    let listener = TcpListener::bind(address)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

pub(super) fn is_here(ip: IpAddr) -> bool {
    ip.to_canonical().is_loopback()
}

fn ready(stream: &TcpStream) -> io::Result<()> {
    stream.set_nonblocking(true)?;
    // An ask is short and is waited for.
    stream.set_nodelay(true)
}

fn send(stream: &mut TcpStream, bytes: &[u8]) -> io::Result<usize> {
    if bytes.is_empty() {
        return Ok(0);
    }
    match stream.write(bytes) {
        Ok(0) => Err(ErrorKind::WriteZero.into()),
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => Ok(0),
        sent => sent,
    }
}

fn receive(stream: &mut TcpStream, into: &mut [u8]) -> io::Result<usize> {
    if into.is_empty() {
        return Ok(0);
    }
    match stream.read(into) {
        Ok(0) => Err(io::Error::new(ErrorKind::UnexpectedEof, "the other end hung up")),
        Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => Ok(0),
        read => read,
    }
}

impl Link for TcpHost {
    fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.viewer.as_mut().map_or(Ok(0), |(v, _)| send(v, bytes))
    }

    fn receive(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.accept();
        self.viewer.as_mut().map_or(Ok(0), |(v, _)| receive(v, into))
    }

    fn is_reliable(&self) -> bool {
        true
    }

    fn visit(&self) -> u64 {
        self.visit
    }

    fn is_open_to_others(&self) -> bool {
        self.open_to_others
    }

    fn greeted(&mut self) {
        self.greeted = true;
    }

    fn hang_up(&mut self) {
        if let Some((stream, _)) = self.viewer.take() {
            let_go(stream);
        }
        self.greeted = false;
    }
}

/// Ends a connection so that what was sent last still arrives.
fn let_go(mut stream: TcpStream) {
    _ = stream.shutdown(std::net::Shutdown::Write);
    // Closed with bytes unread, a connection is reset, and the other end may lose what it had yet to read.
    let mut rest = [0; 4096];
    for _ in 0..16 {
        if !matches!(stream.read(&mut rest), Ok(n) if n > 0) {
            break;
        }
    }
}

/// The computer's end over TCP.
#[derive(Debug)]
pub struct TcpLink(TcpStream);

impl TcpLink {
    /// Connects to a device: `127.0.0.1:7878`, `kit.local:7878`, or an address alone for port [`PORT`]. Unlike the rest
    /// it waits, up to a few seconds.
    pub fn connect(address: &str) -> io::Result<TcpLink> {
        let all: Vec<SocketAddr> = match address.to_socket_addrs() {
            Ok(found) => found.collect(),
            // `::1` has colons and no port.
            Err(_) => (address.trim_matches(['[', ']']), PORT).to_socket_addrs()?.collect(),
        };
        let mut error = io::Error::new(ErrorKind::NotFound, "it has no address");
        for at in all {
            match TcpStream::connect_timeout(&at, CONNECT) {
                Ok(stream) => {
                    ready(&stream)?;
                    return Ok(TcpLink(stream));
                }
                Err(e) => error = e,
            }
        }
        Err(error)
    }
}

impl Link for TcpLink {
    fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
        send(&mut self.0, bytes)
    }

    fn receive(&mut self, into: &mut [u8]) -> io::Result<usize> {
        receive(&mut self.0, into)
    }

    fn is_reliable(&self) -> bool {
        true
    }

    fn hang_up(&mut self) {
        _ = self.0.shutdown(std::net::Shutdown::Both);
    }
}
