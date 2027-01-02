//! Packs bytes as `launch.s` unpacks them. A 0 bit is followed by a byte. A 1 is followed by how many bytes to copy, less
//! one, then a 0 to copy from as far back as the last time, or a 1 and how far.
use std::collections::HashMap;

/// Bits go into the last byte that was started for them, between the whole bytes.
struct Bits {
    out: Vec<u8>,
    at: usize,
    left: u32,
}

impl Bits {
    fn bit(&mut self, bit: bool) {
        if self.left == 0 {
            (self.at, self.left) = (self.out.len(), 8);
            self.out.push(0);
        }
        self.left -= 1;
        self.out[self.at] |= u8::from(bit) << self.left;
    }

    /// A number from 1: its bits after the first, each after a 1, and then a 0.
    fn number(&mut self, n: usize) {
        for i in (0..n.ilog2()).rev() {
            self.bit(true);
            self.bit(n >> i & 1 == 1);
        }
        self.bit(false);
    }
}

fn bits_of(n: usize) -> u32 {
    2 * n.ilog2() + 1
}

const MOST: usize = 0x8000;
const TRIES: usize = 400;

#[derive(Clone, Copy)]
struct Step {
    cost: u32,
    /// How far back was copied from last on the cheapest way here.
    last: usize,
    /// How many bytes this step gives, and from how far back, or 0 for one as it is.
    len: usize,
    back: usize,
}

pub fn pack(data: &[u8]) -> Vec<u8> {
    let far = Step {
        cost: u32::MAX,
        last: 0,
        len: 0,
        back: 0,
    };
    let mut best = vec![far; data.len() + 1];
    best[0].cost = 0;
    let mut seen: HashMap<[u8; 2], Vec<usize>> = HashMap::new();
    let same = |a: usize, b: usize| {
        (0..(data.len() - b).min(MOST))
            .take_while(|i| data[a + i] == data[b + i])
            .count()
    };
    for at in 0..data.len() {
        let here = best[at];
        let mut offer = |len: usize, back: usize, cost: u32| {
            let to = &mut best[at + len];
            if here.cost + cost < to.cost {
                let last = if back == 0 { here.last } else { back };
                *to = Step {
                    cost: here.cost + cost,
                    last,
                    len,
                    back,
                };
            }
        };
        offer(1, 0, 9);
        if here.last != 0 {
            for len in 2..=same(at - here.last, at) {
                offer(len, here.last, 2 + bits_of(len - 1));
            }
        }
        if at + 1 < data.len() {
            let places = seen.entry([data[at], data[at + 1]]).or_default();
            let mut longest = 1;
            // From the nearest: one further back is only worth it when it's longer.
            for place in places.iter().rev().take(TRIES) {
                let len = same(*place, at);
                let back = at - place;
                for len in longest + 1..=len {
                    offer(len, back, 2 + bits_of(len - 1) + bits_of(((back - 1) >> 8) + 1) + 8);
                }
                longest = longest.max(len);
            }
            places.push(at);
        }
    }
    let mut steps = Vec::new();
    let mut at = data.len();
    while at > 0 {
        steps.push((at - best[at].len, best[at]));
        at -= best[at].len;
    }
    let mut bits = Bits {
        out: Vec::new(),
        at: 0,
        left: 0,
    };
    let mut last = 0;
    for (at, step) in steps.into_iter().rev() {
        bits.bit(step.back != 0);
        if step.back == 0 {
            bits.out.push(data[at]);
            continue;
        }
        bits.number(step.len - 1);
        bits.bit(step.back != last);
        if step.back != last {
            bits.number(((step.back - 1) >> 8) + 1);
            bits.out.push((step.back - 1) as u8);
            last = step.back;
        }
    }
    let packed = bits.out;
    assert!(unpack(&packed, data.len()) == data, "it doesn't unpack");
    packed
}

/// What `launch.s` does.
fn unpack(packed: &[u8], len: usize) -> Vec<u8> {
    let (mut at, mut byte, mut left) = (0, 0, 0);
    let mut out: Vec<u8> = Vec::new();
    let mut last = 0;
    // The next byte, or, with `bit`, the next bit.
    let mut next = |bit: bool| {
        if bit {
            if left == 0 {
                (byte, left) = (packed[at], 8);
                at += 1;
            }
            left -= 1;
            (byte >> left & 1) as usize
        } else {
            at += 1;
            packed[at - 1] as usize
        }
    };
    let number = |next: &mut dyn FnMut(bool) -> usize| {
        let mut n = 1;
        while next(true) == 1 {
            n = n * 2 + next(true);
        }
        n
    };
    while out.len() < len {
        if next(true) == 0 {
            out.push(next(false) as u8);
            continue;
        }
        let copy = number(&mut next) + 1;
        if next(true) == 1 {
            last = ((number(&mut next) - 1) << 8) + next(false) + 1;
        }
        for _ in 0..copy {
            out.push(out[out.len() - last]);
        }
    }
    out
}
