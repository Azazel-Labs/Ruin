//! BC6H blocks: 4 by 4 pixels of half-float color in 16 bytes, of the kind with nothing below 0 (UF16), decoded bit for bit as
//! GPUs decode them.

use super::bc::{ANCHORS2, Bits, PARTITIONS2, WEIGHTS3, WEIGHTS4};

use std::sync::LazyLock;

/// How a block of a mode is laid out.
struct Mode {
    /// The bits that name it, 2 of them for the first two and 5 for the rest.
    code: u32,
    /// The bits of the first endpoint, and of the others in red, green and blue.
    first: u32,
    others: [u32; 3],
    /// Whether the others are differences from the first.
    differences: bool,
    /// Its endpoints' bits as they come, before the partition and the indices: a color's channel, which of the four
    /// endpoints it's of (`w` to `z`), and the bits, lowest first, or highest first when they're written so.
    bits: &'static str,
}

const fn mode(code: u32, first: u32, others: [u32; 3], differences: bool, bits: &'static str) -> Mode {
    Mode {
        code,
        first,
        others,
        differences,
        bits,
    }
}

/// The modes, as the format's specification numbers them: ten of two regions, then four of one.
#[rustfmt::skip]
const MODES: [Mode; 14] = [
    mode(0, 10, [5, 5, 5], true, "gy4 by4 bz4 rw9:0 gw9:0 bw9:0 rx4:0 gz4 gy3:0 gx4:0 bz0 gz3:0 bx4:0 bz1 by3:0 ry4:0 bz2 rz4:0 bz3"),
    mode(1, 7, [6, 6, 6], true, "gy5 gz4 gz5 rw6:0 bz0 bz1 by4 gw6:0 by5 bz2 gy4 bw6:0 bz3 bz5 bz4 rx5:0 gy3:0 gx5:0 gz3:0 bx5:0 by3:0 ry5:0 rz5:0"),
    mode(2, 11, [5, 4, 4], true, "rw9:0 gw9:0 bw9:0 rx4:0 rw10 gy3:0 gx3:0 gw10 bz0 gz3:0 bx3:0 bw10 bz1 by3:0 ry4:0 bz2 rz4:0 bz3"),
    mode(6, 11, [4, 5, 4], true, "rw9:0 gw9:0 bw9:0 rx3:0 rw10 gz4 gy3:0 gx4:0 gw10 gz3:0 bx3:0 bw10 bz1 by3:0 ry3:0 bz0 bz2 rz3:0 gy4 bz3"),
    mode(10, 11, [4, 4, 5], true, "rw9:0 gw9:0 bw9:0 rx3:0 rw10 by4 gy3:0 gx3:0 gw10 bz0 gz3:0 bx4:0 bw10 by3:0 ry3:0 bz1 bz2 rz3:0 bz4 bz3"),
    mode(14, 9, [5, 5, 5], true, "rw8:0 by4 gw8:0 gy4 bw8:0 bz4 rx4:0 gz4 gy3:0 gx4:0 bz0 gz3:0 bx4:0 bz1 by3:0 ry4:0 bz2 rz4:0 bz3"),
    mode(18, 8, [6, 5, 5], true, "rw7:0 gz4 by4 gw7:0 bz2 gy4 bw7:0 bz3 bz4 rx5:0 gy3:0 gx4:0 bz0 gz3:0 bx4:0 bz1 by3:0 ry5:0 rz5:0"),
    mode(22, 8, [5, 6, 5], true, "rw7:0 bz0 by4 gw7:0 gy5 gy4 bw7:0 gz5 bz4 rx4:0 gz4 gy3:0 gx5:0 gz3:0 bx4:0 bz1 by3:0 ry4:0 bz2 rz4:0 bz3"),
    mode(26, 8, [5, 5, 6], true, "rw7:0 bz1 by4 gw7:0 by5 gy4 bw7:0 bz5 bz4 rx4:0 gz4 gy3:0 gx4:0 bz0 gz3:0 bx5:0 by3:0 ry4:0 bz2 rz4:0 bz3"),
    mode(30, 6, [6, 6, 6], false, "rw5:0 gz4 bz0 bz1 by4 gw5:0 gy5 by5 bz2 gy4 bw5:0 gz5 bz3 bz5 bz4 rx5:0 gy3:0 gx5:0 gz3:0 bx5:0 by3:0 ry5:0 rz5:0"),
    mode(3, 10, [10, 10, 10], false, "rw9:0 gw9:0 bw9:0 rx9:0 gx9:0 bx9:0"),
    mode(7, 11, [9, 9, 9], true, "rw9:0 gw9:0 bw9:0 rx8:0 rw10 gx8:0 gw10 bx8:0 bw10"),
    mode(11, 12, [8, 8, 8], true, "rw9:0 gw9:0 bw9:0 rx7:0 rw10:11 gx7:0 gw10:11 bx7:0 bw10:11"),
    mode(15, 16, [4, 4, 4], true, "rw9:0 gw9:0 bw9:0 rx3:0 rw10:15 gx3:0 gw10:15 bx3:0 bw10:15"),
];

/// Each mode's [`Mode::bits`], one after another: which endpoint, channel and bit of it each is.
static LAYOUTS: LazyLock<[Vec<[u8; 3]>; 14]> = LazyLock::new(|| {
    MODES.each_ref().map(|mode| {
        let mut layout = Vec::new();
        for run in mode.bits.split(' ') {
            let (name, which) = run.split_at(2);
            let name = name.as_bytes();
            let channel = b"rgb".iter().position(|&c| c == name[0]).expect("a channel");
            let number = |s: &str| s.parse::<u8>().expect("a bit's number");
            let (high, low) = which.split_once(':').unwrap_or((which, which));
            let (high, low) = (number(high), number(low));
            for k in 0..=high.abs_diff(low) {
                // Written backwards, the highest comes first.
                let at = if high >= low { low + k } else { low - k };
                layout.push([name[1] - b'w', channel as u8, at]);
            }
        }
        layout
    })
});

/// The lowest `n` bits of `v` as a signed number.
fn signed(v: i32, n: u32) -> i32 {
    v << (32 - n) >> (32 - n)
}

/// An endpoint of `n` bits, widened to 16.
fn widen(v: i32, n: u32) -> i32 {
    match v {
        _ if n >= 15 => v,
        0 => 0,
        v if v == (1 << n) - 1 => 0xffff,
        v => ((v << 16) + 0x8000) >> n,
    }
}

/// The half floats of a block's 16 texels, red, green and blue.
pub(super) fn block(block: &[u8]) -> [[u16; 3]; 16] {
    let mut bits = Bits::new(block);
    let mut code = bits.take(2);
    if code > 1 {
        code |= bits.take(3) << 2;
    }
    // The codes kept for later are black.
    let Some(k) = MODES.iter().position(|m| m.code == code) else {
        return [[0; 3]; 16];
    };
    let mode = &MODES[k];
    let mut ends = [[0i32; 3]; 4];
    for &[end, channel, at] in &LAYOUTS[k] {
        ends[usize::from(end)][usize::from(channel)] |= (bits.take(1) as i32) << at;
    }
    let two = code & 3 != 3;
    let partition = if two { bits.take(5) as usize } else { 0 };
    let count = if two { 4 } else { 2 };
    for c in 0..3 {
        let first = ends[0][c];
        for end in &mut ends[1..count] {
            if mode.differences {
                end[c] = (signed(end[c], mode.others[c]) + first) & ((1 << mode.first) - 1);
            }
        }
        for end in &mut ends[..count] {
            end[c] = widen(end[c], mode.first);
        }
    }
    let (weights, index_bits) = if two { (&WEIGHTS3[..], 3) } else { (&WEIGHTS4[..], 4) };
    std::array::from_fn(|k| {
        let region = if two {
            usize::from(PARTITIONS2[partition] >> k & 1)
        } else {
            0
        };
        // An anchor's highest bit is 0, and left out.
        let anchor = k == 0 || (two && k == usize::from(ANCHORS2[partition]));
        let w = weights[bits.take(index_bits - u32::from(anchor)) as usize] as i32;
        let (a, b) = (ends[region * 2], ends[region * 2 + 1]);
        std::array::from_fn(|c| {
            let v = (a[c] * (64 - w) + b[c] * w + 32) >> 6;
            ((v * 31) >> 6) as u16
        })
    })
}

#[cfg(test)]
mod tests {
    /// Six blocks of random bits in each mode and in a code that's no mode, as bcdec decodes them: the blocks, then their
    /// halves, 16 texels of 3 for each.
    #[test]
    fn every_mode_decodes_to_the_bit() {
        const FIXTURE: &[u8] = include_bytes!("../../tests/image/fixtures/bc6h.bin");
        const BLOCKS: usize = 15 * 6;
        let (blocks, halves) = FIXTURE.split_at(BLOCKS * 16);
        let (blocks, halves) = (blocks.as_chunks::<16>().0, halves.as_chunks::<2>().0);
        assert_eq!(halves.len(), BLOCKS * 48);
        for (block, want) in blocks.iter().zip(halves.chunks(48)) {
            let want: Vec<u16> = want.iter().map(|v| u16::from_le_bytes(*v)).collect();
            assert_eq!(
                super::block(block).as_flattened(),
                want,
                "the mode of code {}",
                block[0] & 31
            );
        }
    }
}
