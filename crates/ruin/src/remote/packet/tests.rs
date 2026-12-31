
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
