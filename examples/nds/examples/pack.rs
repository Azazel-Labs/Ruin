//! Packs the programs of the console's two chips into one file, as a game card has them: `pack ARM9 ARM7 TO`. What goes
//! where is from https://problemkaputt.de/gbatek.htm#dscartridgeheader. Nintendo's logo isn't in it.
use std::{env, fs};

/// The card's header, which the first program comes after.
const HEADER: usize = 0x4000;
/// What only a DSi has is left out, so that it's a program for any DS.
const DSI_ONLY: u32 = 0x10_0000;

struct Program {
    bytes: Vec<u8>,
    /// Where in the memory it's loaded, and where it starts there.
    at: u32,
    entry: u32,
}

fn word(elf: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(elf[at..at + 4].try_into().unwrap())
}

fn half(elf: &[u8], at: usize) -> usize {
    u16::from_le_bytes([elf[at], elf[at + 1]]).into()
}

/// The parts of a program that are loaded, as they lie in the memory.
fn load(path: &str) -> Program {
    let elf = fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(elf.starts_with(b"\x7fELF\x01\x01"), "{path} isn't a 32-bit program");
    let (first, size, count) = (word(&elf, 28) as usize, half(&elf, 42), half(&elf, 44));
    // Of each part: what it is, where it is in the file, the addresses it runs and loads at, how long it is, its flags.
    let parts: Vec<[u32; 7]> = (0..count)
        .map(|i| std::array::from_fn(|n| word(&elf, first + i * size + n * 4)))
        .filter(|&[kind, _, _, _, len, _, flags]| kind == 1 && len > 0 && flags & DSI_ONLY == 0)
        .collect();
    let at = parts.iter().map(|p| p[3]).min().expect("a program has parts");
    let end = parts.iter().map(|p| p[3] + p[4]).max().unwrap();
    let mut bytes = vec![0; (end - at).next_multiple_of(4) as usize];
    let (mut entry, starts) = (None, word(&elf, 24));
    for [_, from, runs, loads, len, ..] in parts {
        let to = (loads - at) as usize;
        bytes[to..to + len as usize].copy_from_slice(&elf[from as usize..(from + len) as usize]);
        if (runs..runs + len).contains(&starts) {
            entry = Some(loads + (starts - runs));
        }
    }
    Program {
        bytes,
        at,
        entry: entry.expect("it starts in one of its parts"),
    }
}

/// The checksum the console uses.
fn crc(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xffff, |crc, b| {
        (0..8).fold(crc ^ u16::from(*b), |crc, _| {
            if crc & 1 == 1 { crc >> 1 ^ 0xa001 } else { crc >> 1 }
        })
    })
}

/// What the console's menu shows: a picture of 32 by 32 pixels in 16 colors, and a name in six languages.
fn banner() -> Vec<u8> {
    // The page's background, and its bars from the lowest note to the highest.
    const COLORS: [u32; 10] = [
        0, 0xfff6de, 0xdc4238, 0xec7a1c, 0xe0aa12, 0x5fab35, 0x1fa08d, 0x2b8fd6, 0x5b62cf, 0xa04fb5,
    ];
    let mut banner = vec![0; 0x840];
    banner[0] = 1;
    for y in 0..32usize {
        for x in 0..32usize {
            let (bar, down) = ((x - x.min(2)) * 8 / 28, y.min(31 - y));
            let corner = x.min(31 - x) + down < 3;
            let on = (2..30).contains(&x) && (x - 2) % 7 != 3 && bar < 8 && down >= 4 + bar;
            let color = if corner {
                0
            } else if on {
                2 + bar
            } else {
                1
            };
            // Tiles of 8 by 8, with two pixels in a byte.
            banner[0x20 + (y / 8 * 4 + x / 8) * 32 + y % 8 * 4 + x % 8 / 2] |= (color as u8) << (x % 2 * 4);
        }
    }
    for (i, c) in COLORS.into_iter().enumerate() {
        let color = (c >> 19 & 31 | (c >> 11 & 31) << 5 | (c >> 3 & 31) << 10) as u16;
        banner[0x220 + i * 2..][..2].copy_from_slice(&color.to_le_bytes());
    }
    for language in 0..6 {
        for (i, unit) in "Xylophone\nMade with Ruin".encode_utf16().enumerate() {
            banner[0x240 + language * 0x100 + i * 2..][..2].copy_from_slice(&unit.to_le_bytes());
        }
    }
    let sum = crc(&banner[0x20..]);
    banner[2..4].copy_from_slice(&sum.to_le_bytes());
    banner
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [arm9, arm7, to] = args.as_slice() else {
        panic!("pack ARM9 ARM7 TO")
    };
    let mut card = vec![0; HEADER];
    // Each part starts at a multiple of 512, as the console reads that much at a time.
    let mut add = |bytes: &[u8]| {
        let at = card.len();
        card.extend(bytes);
        card.resize(card.len().next_multiple_of(512), 0xff);
        at as u32
    };
    let programs = [arm9, arm7].map(|path| {
        let p = load(path);
        [add(&p.bytes), p.entry, p.at, p.bytes.len() as u32]
    });
    let pictured = add(&banner());
    let size = card.len();

    let mut put = |at: usize, bytes: &[u8]| card[at..at + bytes.len()].copy_from_slice(bytes);
    put(0, b"XYLOPHONE");
    // The code of programs that aren't sold.
    put(0x0c, b"####");
    // How much a card for it holds, as 128 KB doubled this many times.
    put(0x14, &[size.div_ceil(128 << 10).next_power_of_two().ilog2() as u8]);
    let words = programs.into_iter().flatten().enumerate();
    words.for_each(|(i, w)| put(0x20 + i * 4, &w.to_le_bytes()));
    // How quickly the card is read, as on those that are sold.
    let speeds = [
        (0x60, 0x0058_6000),
        (0x64, 0x0018_08f8),
        (0x68, pictured),
        (0x80, size as u32),
        (0x84, HEADER as u32),
    ];
    speeds
        .into_iter()
        .for_each(|(at, w): (usize, u32)| put(at, &w.to_le_bytes()));
    let sum = crc(&card[..0x15e]);
    card[0x15e..0x160].copy_from_slice(&sum.to_le_bytes());
    fs::write(to, card).unwrap_or_else(|e| panic!("{to}: {e}"));
    println!("{to}: {} KB", size.div_ceil(1024));
}
