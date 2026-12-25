//! Messages cut into pieces, each in a packet with a checksum, and put together again at the other end.
//!
//! A packet is [`HEAD`] bytes, then its piece of the message:
//!
//! | Bytes | |
//! |---|---|
//! | 2 | [`SYNC`] |
//! | 1 | A check of the rest of the head, so that a damaged length isn't waited for |
//! | 1 | What it is: a piece (0), or of a message that came, that more of it is wanted (1) or that it's all here (2) |
//! | 2 | How many bytes of the message follow, at most [`MOST_PIECE`] |
//! | 4 | The message's number |
//! | 4 | Where in the message they go |
//! | 4 | How long the whole message is |
//! | 4 | The piece's CRC-32 |
//!
//! Numbers are little-endian. The pieces of one message come in order, and other messages' may come between them: a
//! short message doesn't wait for a long one.
//!
//! On a link that loses bytes, what's sent is kept until the other end says it's all there, and a piece that didn't come
//! is asked for again, with those after it. On one that loses nothing (TCP), neither is done, and only pieces go over it.

use std::collections::VecDeque;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io;
use std::time::Duration;

use super::Link;

const SYNC: [u8; 2] = [0xd7, b'r'];
const HEAD: usize = 22;
/// The longest piece a packet has.
pub(crate) const MOST_PIECE: usize = 16 * 1024;
/// The longest message that goes before the long ones.
const SHORT: usize = 1024;
/// How many messages may be half here at once, and how many that came whole are remembered, for one sent twice.
const PARTS: usize = 8;
const REMEMBERED: usize = 64;
/// How long a link that loses bytes is given to bring what's waited for, before it's asked for or sent again, and how
/// often that's done in vain.
const PATIENCE: Duration = Duration::from_millis(250);
const TRIES: u32 = 20;

/// What a packet is.
const PIECE: u8 = 0;
const AGAIN: u8 = 1;
const GOT: u8 = 2;

/// The time, from whenever: a browser has no clock here, and there its `last` moves on by a frame.
pub(super) fn tick(last: Duration) -> Duration {
    #[cfg(target_family = "wasm")]
    return last + Duration::from_millis(16);
    #[cfg(not(target_family = "wasm"))]
    {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        _ = last;
        START.get_or_init(std::time::Instant::now).elapsed()
    }
}

/// The CRC-32 zlib and PNG use, eight bytes at a time.
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    let (eights, rest) = bytes.as_chunks::<8>();
    for b in eights {
        let low = c ^ u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let [l0, l1, l2, l3] = low.to_le_bytes();
        c = TABLES[7][l0 as usize]
            ^ TABLES[6][l1 as usize]
            ^ TABLES[5][l2 as usize]
            ^ TABLES[4][l3 as usize]
            ^ TABLES[3][b[4] as usize]
            ^ TABLES[2][b[5] as usize]
            ^ TABLES[1][b[6] as usize]
            ^ TABLES[0][b[7] as usize];
    }
    for &b in rest {
        c = TABLES[0][((c ^ u32::from(b)) & 0xff) as usize] ^ (c >> 8);
    }
    !c
}

static TABLES: [[u32; 256]; 8] = tables();

const fn tables() -> [[u32; 256]; 8] {
    let mut t = [[0u32; 256]; 8];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        t[0][i] = c;
        i += 1;
    }
    let mut n = 1;
    while n < 8 {
        let mut i = 0;
        while i < 256 {
            let c = t[n - 1][i];
            t[n][i] = t[0][(c & 0xff) as usize] ^ (c >> 8);
            i += 1;
        }
        n += 1;
    }
    t
}

fn head(what: u8, piece: &[u8], number: u32, at: u32, total: u32) -> [u8; HEAD] {
    let mut h = [0; HEAD];
    h[..2].copy_from_slice(&SYNC);
    h[3] = what;
    h[4..6].copy_from_slice(&(piece.len() as u16).to_le_bytes());
    h[6..10].copy_from_slice(&number.to_le_bytes());
    h[10..14].copy_from_slice(&at.to_le_bytes());
    h[14..18].copy_from_slice(&total.to_le_bytes());
    h[18..].copy_from_slice(&crc32(piece).to_le_bytes());
    h[2] = crc32(&h[3..]) as u8;
    h
}

#[derive(Debug)]
struct Out {
    number: u32,
    bytes: Vec<u8>,
    at: usize,
    /// Since when the other end is waited for to say it's all there, and how often it was sent again meanwhile.
    since: Duration,
    tries: u32,
}

/// What's to be sent: the short messages first, and between them the long ones a piece at a time.
#[derive(Debug)]
struct Outbox {
    next: u32,
    short: VecDeque<Out>,
    long: VecDeque<Out>,
    /// What was sent and may have to be again.
    kept: Vec<Out>,
    /// What's said of the messages that came: a head each.
    notes: VecDeque<[u8; HEAD]>,
    /// The packet being sent, and how much of it went.
    packet: Vec<u8>,
    sent: usize,
    gave_up: bool,
}

impl Outbox {
    fn new() -> Outbox {
        Outbox {
            // The other end remembers the numbers it had, whoever they were from: another sender's are elsewhere.
            next: RandomState::new().build_hasher().finish() as u32,
            short: VecDeque::new(),
            long: VecDeque::new(),
            kept: Vec::new(),
            notes: VecDeque::new(),
            packet: Vec::new(),
            sent: 0,
            gave_up: false,
        }
    }

    fn queue(&mut self, out: &Out) -> &mut VecDeque<Out> {
        if out.bytes.len() <= SHORT {
            &mut self.short
        } else {
            &mut self.long
        }
    }

    fn flush(&mut self, link: &mut dyn Link, piece: usize, budget: usize, keep: bool, now: Duration) -> io::Result<()> {
        let piece = piece.clamp(1, MOST_PIECE);
        // What nobody said is there is sent again from its last piece: the other end asks for what it misses.
        while let Some(i) = self.kept.iter().position(|o| now.saturating_sub(o.since) > PATIENCE) {
            let mut out = self.kept.remove(i);
            out.tries += 1;
            if out.tries > TRIES {
                self.gave_up = true;
                continue;
            }
            out.at = out.bytes.len().saturating_sub(1) / piece * piece;
            self.queue(&out).push_front(out);
        }
        let mut left = budget;
        while left > 0 {
            if self.sent == self.packet.len() && !self.pack(piece, keep, now) {
                break;
            }
            let end = self.packet.len().min(self.sent + left);
            let n = link.send(&self.packet[self.sent..end])?;
            if n == 0 {
                break;
            }
            self.sent += n;
            left -= n.min(left);
        }
        Ok(())
    }

    /// Makes the next packet. False when there's nothing to send.
    fn pack(&mut self, piece: usize, keep: bool, now: Duration) -> bool {
        self.packet.clear();
        self.sent = 0;
        if let Some(note) = self.notes.pop_front() {
            self.packet.extend_from_slice(&note);
            return true;
        }
        let queue = if self.short.is_empty() {
            &mut self.long
        } else {
            &mut self.short
        };
        let Some(out) = queue.front_mut() else { return false };
        let end = out.bytes.len().min(out.at + piece);
        let part = &out.bytes[out.at..end];
        let head = head(PIECE, part, out.number, out.at as u32, out.bytes.len() as u32);
        self.packet.extend_from_slice(&head);
        self.packet.extend_from_slice(part);
        out.at = end;
        if end == out.bytes.len()
            && let Some(mut out) = queue.pop_front()
            && keep
        {
            out.since = now;
            self.kept.push(out);
        }
        true
    }

    /// Hears that the other end has message `number` up to `at` and wants the rest.
    fn again(&mut self, number: u32, at: usize) {
        let mut queued = self.short.iter_mut().chain(&mut self.long);
        if let Some(out) = queued.find(|o| o.number == number) {
            out.at = out.at.min(at);
            out.tries = 0;
        } else if let Some(i) = self.kept.iter().position(|o| o.number == number) {
            let mut out = self.kept.remove(i);
            out.at = at.min(out.bytes.len());
            out.tries = 0;
            self.queue(&out).push_front(out);
        }
    }

    /// Hears that the other end has all of message `number`.
    fn got(&mut self, number: u32) {
        self.kept.retain(|o| o.number != number);
        self.short.retain(|o| o.number != number);
        self.long.retain(|o| o.number != number);
    }
}

#[derive(Debug)]
struct Part {
    number: u32,
    total: usize,
    bytes: Vec<u8>,
    /// Whether the next piece was asked for again, since when it's waited for, and how often it was asked for.
    asked: bool,
    since: Duration,
    tries: u32,
}

/// Both ways of a link, as messages.
#[derive(Debug)]
pub(crate) struct Channel {
    out: Outbox,
    bytes: Vec<u8>,
    /// Where the bytes not read yet start.
    at: usize,
    parts: Vec<Part>,
    /// The numbers of the last messages that came whole, on a link that may bring them again.
    done: VecDeque<u32>,
    /// The longest message it takes.
    most: usize,
    now: Duration,
    lost: u32,
}

impl Channel {
    /// A channel that takes messages of up to `most` bytes.
    pub(crate) fn new(most: usize) -> Channel {
        Channel {
            out: Outbox::new(),
            bytes: Vec::new(),
            at: 0,
            parts: Vec::new(),
            done: VecDeque::new(),
            most,
            now: tick(Duration::ZERO),
            lost: 0,
        }
    }

    pub(crate) fn set_most(&mut self, most: usize) {
        self.most = most;
    }

    /// Puts `bytes` among what's to be sent.
    pub(crate) fn push(&mut self, bytes: Vec<u8>) {
        self.out.next = self.out.next.wrapping_add(1);
        let out = Out {
            number: self.out.next,
            bytes,
            at: 0,
            since: Duration::ZERO,
            tries: 0,
        };
        self.out.queue(&out).push_back(out);
    }

    /// Drops what's to be sent.
    pub(crate) fn forget(&mut self) {
        // What's said of messages that came still holds, and a packet half sent is finished.
        self.out.short.clear();
        self.out.long.clear();
        self.out.kept.clear();
        self.out.gave_up = false;
    }

    /// Whether the other end said nothing to what was sent many times over, on a link that loses bytes.
    pub(crate) fn gave_up(&self) -> bool {
        self.out.gave_up
    }

    /// Bytes of messages still to be sent.
    pub(crate) fn waiting(&self) -> usize {
        let queued = self.out.short.iter().chain(&self.out.long);
        self.out.packet.len() - self.out.sent + queued.map(|o| o.bytes.len() - o.at).sum::<usize>()
    }

    /// Sends up to `budget` bytes, in pieces of at most `piece`, as many as `link` takes now.
    pub(crate) fn flush(&mut self, link: &mut dyn Link, piece: usize, budget: usize) -> io::Result<()> {
        let keep = !link.is_reliable();
        self.out.flush(link, piece, budget, keep, self.now)
    }

    /// Pieces of messages that had to be asked for again, or were given up.
    pub(crate) fn lost(&self) -> u32 {
        self.lost
    }

    /// How much of the longest message on its way is here, and how long it is.
    pub(crate) fn progress(&self) -> Option<(usize, usize)> {
        let longest = self.parts.iter().max_by_key(|p| p.total)?;
        Some((longest.bytes.len(), longest.total))
    }

    /// Reads up to about `budget` bytes of what `link` has now. The other end being gone is an error; what came before
    /// that is here still, to be taken with [`Channel::next`].
    pub(crate) fn fill(&mut self, link: &mut dyn Link, budget: usize) -> io::Result<()> {
        self.now = tick(self.now);
        // What was read makes room.
        self.bytes.drain(..self.at);
        self.at = 0;
        let mut left = budget;
        let mut buffer = [0; 16 * 1024];
        while left > 0 {
            let n = link.receive(&mut buffer)?.min(buffer.len());
            if n == 0 {
                break;
            }
            self.bytes.extend_from_slice(&buffer[..n]);
            left = left.saturating_sub(n);
        }
        if link.is_reliable() {
            return Ok(());
        }
        let (now, notes, lost) = (self.now, &mut self.out.notes, &mut self.lost);
        self.parts.retain_mut(|p| {
            if now.saturating_sub(p.since) <= PATIENCE {
                return true;
            }
            p.tries += 1;
            (p.since, p.asked) = (now, true);
            *lost += 1;
            notes.push_back(head(AGAIN, &[], p.number, p.bytes.len() as u32, 0));
            p.tries <= TRIES
        });
        Ok(())
    }

    /// The next message that's all here. `strict`, for a link that loses nothing, makes bytes that aren't a packet an
    /// error; otherwise they're skipped, and what was lost with them is asked for again.
    pub(crate) fn next(&mut self, strict: bool) -> Result<Option<Vec<u8>>, String> {
        loop {
            let bytes = &self.bytes[self.at..];
            // Told apart at the first byte: what isn't Ruin's is let go before it says more.
            let starts = bytes.iter().zip(&SYNC).all(|(a, b)| a == b);
            if !starts {
                if strict {
                    return Err("what came isn't Ruin's".to_owned());
                }
                self.skip();
                continue;
            }
            let Some(h) = bytes.first_chunk::<HEAD>() else {
                return Ok(None);
            };
            let number = |at: usize| u32::from_le_bytes([h[at], h[at + 1], h[at + 2], h[at + 3]]);
            let length = usize::from(u16::from_le_bytes([h[4], h[5]]));
            if h[2] != crc32(&h[3..]) as u8 || length > MOST_PIECE {
                if strict {
                    return Err("a packet's head is damaged".to_owned());
                }
                self.skip();
                continue;
            }
            let Some(piece) = bytes.get(HEAD..HEAD + length) else {
                return Ok(None);
            };
            if number(18) != crc32(piece) {
                if strict {
                    return Err("a packet is damaged".to_owned());
                }
                self.skip();
                continue;
            }
            let (what, message, at, total) = (h[3], number(6), number(10) as usize, number(14) as usize);
            let piece = self.at + HEAD..self.at + HEAD + length;
            self.at = piece.end;
            match what {
                PIECE if total > self.most && strict => {
                    return Err(format!("a message of {total} bytes; at most {} are taken", self.most));
                }
                // As if it came, so that it's not sent for ever.
                PIECE if total > self.most => self.out.notes.push_back(head(GOT, &[], message, 0, 0)),
                PIECE => {
                    if let Some(whole) = self.take(message, at, total, piece, strict)? {
                        return Ok(Some(whole));
                    }
                }
                AGAIN if !strict => self.out.again(message, at),
                GOT if !strict => self.out.got(message),
                _ if strict => return Err("a packet of a kind there isn't".to_owned()),
                _ => {}
            }
        }
    }

    /// Goes on to the next place a packet may start.
    fn skip(&mut self) {
        let rest = &self.bytes[self.at + 1..];
        let next = rest.iter().position(|&b| b == SYNC[0]).unwrap_or(rest.len());
        self.at += 1 + next;
    }

    /// Adds the piece of message `number` that goes `at` in it. Returns the message when that was the last.
    fn take(
        &mut self,
        number: u32,
        at: usize,
        total: usize,
        piece: std::ops::Range<usize>,
        strict: bool,
    ) -> Result<Option<Vec<u8>>, String> {
        if self.done.contains(&number) {
            // It wasn't heard that it's here.
            self.out.notes.push_back(head(GOT, &[], number, 0, 0));
            return Ok(None);
        }
        let i = self.parts.iter().position(|p| p.number == number).unwrap_or_else(|| {
            if self.parts.len() >= PARTS {
                self.parts.remove(0);
                self.lost += 1;
            }
            self.parts.push(Part {
                number,
                total,
                bytes: Vec::new(),
                asked: false,
                since: self.now,
                tries: 0,
            });
            self.parts.len() - 1
        });
        let part = &mut self.parts[i];
        let fits = part.total == total && at + piece.len() <= total;
        if strict && !(fits && at == part.bytes.len()) {
            return Err("a message's pieces are out of order".to_owned());
        }
        if !fits {
            return Ok(None);
        }
        if at > part.bytes.len() && !part.asked {
            // One before this was lost. Those on their way after it come again too.
            (part.asked, part.since) = (true, self.now);
            self.lost += 1;
            let have = part.bytes.len() as u32;
            self.out.notes.push_back(head(AGAIN, &[], number, have, 0));
        }
        if at != part.bytes.len() {
            return Ok(None);
        }
        (part.asked, part.since, part.tries) = (false, self.now, 0);
        part.bytes.extend_from_slice(&self.bytes[piece]);
        if part.bytes.len() < total {
            return Ok(None);
        }
        if !strict {
            self.out.notes.push_back(head(GOT, &[], number, 0, 0));
            if self.done.len() >= REMEMBERED {
                self.done.pop_front();
            }
            self.done.push_back(number);
        }
        Ok(Some(self.parts.remove(i).bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// What was sent, to read back whole or damaged.
    #[derive(Default)]
    struct Wire {
        bytes: Vec<u8>,
        reliable: bool,
    }

    impl Link for Wire {
        fn send(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn receive(&mut self, into: &mut [u8]) -> io::Result<usize> {
            let n = into.len().min(self.bytes.len());
            into[..n].copy_from_slice(&self.bytes[..n]);
            self.bytes.drain(..n);
            Ok(n)
        }

        fn is_reliable(&self) -> bool {
            self.reliable
        }
    }

    fn wire(bytes: Vec<u8>, reliable: bool) -> Wire {
        Wire { bytes, reliable }
    }

    fn message(seed: u8, length: usize) -> Vec<u8> {
        (0..length)
            .map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed))
            .collect()
    }

    fn read(channel: &mut Channel, strict: bool) -> Vec<Vec<u8>> {
        std::iter::from_fn(|| channel.next(strict).unwrap()).collect()
    }

    #[test]
    fn the_checksum_is_zlibs() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b""), 0);
        // Whichever way its bytes fall into eights.
        let bytes = message(3, 100);
        let step = |c: u32, b: &u8| TABLES[0][((c ^ u32::from(*b)) & 0xff) as usize] ^ (c >> 8);
        for n in 0..bytes.len() {
            assert_eq!(crc32(&bytes[..n]), !bytes[..n].iter().fold(!0u32, step));
        }
    }

    #[test]
    fn a_short_message_goes_between_a_long_ones_pieces() {
        let (mut a, mut b, mut wire) = (Channel::new(0), Channel::new(1 << 20), wire(Vec::new(), true));
        a.push(message(1, 10_000));
        // A few bytes at a time, as a slow link takes them.
        a.flush(&mut wire, 1000, 1500).unwrap();
        a.push(message(2, 40));
        while a.waiting() > 0 {
            a.flush(&mut wire, 1000, 700).unwrap();
        }
        b.fill(&mut wire, usize::MAX).unwrap();
        assert_eq!(read(&mut b, true), [message(2, 40), message(1, 10_000)]);
        assert_eq!(b.lost(), 0);
        b.flush(&mut wire, 1000, 1000).unwrap();
        assert!(wire.bytes.is_empty(), "nothing is said of what came");
    }

    #[test]
    fn an_empty_message_arrives() {
        let (mut a, mut b, mut wire) = (Channel::new(0), Channel::new(64), wire(Vec::new(), true));
        a.push(Vec::new());
        a.flush(&mut wire, 1000, 1000).unwrap();
        b.fill(&mut wire, 1000).unwrap();
        assert_eq!(read(&mut b, true), [Vec::new()]);
    }

    /// Whichever byte is lost or damaged on the way, every message arrives once.
    #[test]
    fn what_a_link_loses_is_sent_again() {
        let messages = [message(1, 1300), message(2, 90), message(0xd7, 200)];
        let mut sent = wire(Vec::new(), false);
        let new = || {
            let mut a = Channel::new(0);
            a.out.next = 7;
            for m in &messages {
                a.push(m.clone());
            }
            a
        };
        new().flush(&mut sent, 400, usize::MAX).unwrap();
        for at in 0..sent.bytes.len() {
            for damage in [true, false] {
                let (mut a, mut b) = (new(), Channel::new(1 << 20));
                let (mut there, mut back) = (wire(Vec::new(), false), wire(Vec::new(), false));
                a.flush(&mut there, 400, usize::MAX).unwrap();
                if damage {
                    there.bytes[at] ^= 0x41;
                } else {
                    there.bytes.remove(at);
                }
                let mut got = Vec::new();
                for round in 0.. {
                    b.fill(&mut there, usize::MAX).unwrap();
                    got.extend(read(&mut b, false));
                    b.flush(&mut back, 400, usize::MAX).unwrap();
                    a.fill(&mut back, usize::MAX).unwrap();
                    assert!(read(&mut a, false).is_empty());
                    if a.waiting() == 0 && a.out.kept.is_empty() {
                        break;
                    }
                    assert!(round < 10, "byte {at}, damaged {damage}: {} came", got.len());
                    // Time goes by with nothing said.
                    for out in &mut a.out.kept {
                        out.since = Duration::ZERO;
                    }
                    a.now = PATIENCE * 2;
                    a.flush(&mut there, 400, usize::MAX).unwrap();
                }
                got.sort();
                let mut all = messages.to_vec();
                all.sort();
                assert_eq!(got, all, "byte {at}, damaged {damage}");
            }
        }
    }

    #[test]
    fn it_gives_up_on_an_end_that_says_nothing() {
        let (mut a, mut wire) = (Channel::new(0), wire(Vec::new(), false));
        a.push(message(1, 5000));
        for i in 0..=TRIES {
            assert!(!a.gave_up());
            a.now = PATIENCE * 2 * (i + 1);
            a.flush(&mut wire, 1000, usize::MAX).unwrap();
        }
        a.now += PATIENCE * 2;
        a.flush(&mut wire, 1000, usize::MAX).unwrap();
        assert!(a.gave_up());
        a.forget();
        assert!(!a.gave_up());
    }

    #[test]
    fn a_link_that_loses_nothing_takes_only_ruins_bytes() {
        let mut b = Channel::new(100);
        b.fill(&mut wire(b"GET / HTTP/1.1\r\n".to_vec(), true), 1000).unwrap();
        assert!(b.next(true).is_err());
        let (mut a, mut wire) = (Channel::new(0), wire(Vec::new(), true));
        a.push(message(1, 101));
        a.flush(&mut wire, 1000, 1000).unwrap();
        let mut b = Channel::new(100);
        b.fill(&mut wire, 1000).unwrap();
        assert!(b.next(true).unwrap_err().contains("101 bytes"));
    }
}
