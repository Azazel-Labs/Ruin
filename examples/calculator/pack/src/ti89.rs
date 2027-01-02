//! The TI-89's files.
use crate::lz;
use object::{Object, ObjectSection, RelocationFlags, elf};
use std::path::Path;

/// What the calculator gives at once.
const MOST_MEMORY: u64 = 65_520;
/// The kinds of file, and what each ends with.
const PROGRAM: (u8, &[u8]) = (0x21, &[0, 0, 0xf3]);
const OTHER: (u8, &[u8]) = (0x1c, b"\0ruin\0\xf8");

/// A file as TI's cable software takes it: a header, and what will be on the calculator with its length before it.
fn file(name: &str, (kind, end): (u8, &[u8]), content: &[u8]) -> Vec<u8> {
    let len = u16::try_from(content.len() + end.len()).expect("a file on the calculator has at most 64 KB");
    let mut out = b"**TI89**\x01\0main\0\0\0\0".to_vec();
    out.resize(out.len() + 40, 0);
    out.extend([1, 0]);
    out.extend(0x52u32.to_le_bytes());
    let mut padded = name.as_bytes().to_vec();
    padded.resize(8, 0);
    out.extend(padded);
    out.extend([kind, 0, 0, 0]);
    out.extend((0x52 + 4 + 2 + len as u32 + 2).to_le_bytes());
    out.extend([0xa5, 0x5a, 0, 0, 0, 0]);
    let start = out.len();
    out.extend(len.to_be_bytes());
    out.extend(content);
    out.extend(end);
    let sum = out[start..].iter().fold(0u16, |sum, b| sum.wrapping_add(*b as u16));
    out.extend(sum.to_le_bytes());
    out
}

/// The places in a piece with an address in them, as `launch.s` reads them: how many words on from the last.
fn places(mut at: Vec<u64>) -> Vec<u8> {
    at.sort_unstable();
    let (mut out, mut last) = (Vec::new(), -1i64);
    for at in at {
        assert!(at % 2 == 0, "an address at an odd place");
        let mut words = at as i64 / 2 - last;
        last += words;
        while words > 254 {
            out.push(255);
            words -= 254;
        }
        out.push(words as u8);
    }
    out.push(0);
    out
}

pub fn pack(launch: &str, table: &str, out: &str) {
    let elf = std::fs::read(table).expect(table);
    let elf = object::File::parse(&elf[..]).expect("an ELF file");
    let piece = |name| elf.section_by_name(name).expect(name);
    let (mut sizes, mut packed, mut moves) = (Vec::new(), Vec::new(), Vec::new());
    for name in [".one", ".two"] {
        let section = piece(name);
        let mut data = section.data().unwrap().to_vec();
        data.resize(data.len().next_multiple_of(4), 0);
        let mut at = Vec::new();
        for (place, relocation) in section.relocations() {
            match relocation.flags() {
                RelocationFlags::Elf { r_type: elf::R_68K_32 } => at.push(place - section.address()),
                // From one place to another: it's the same wherever the piece is, if both are in it.
                RelocationFlags::Elf {
                    r_type: elf::R_68K_PC32 | elf::R_68K_PC16,
                } => {
                    let object::RelocationTarget::Symbol(symbol) = relocation.target() else {
                        panic!("no symbol")
                    };
                    let to = object::ObjectSymbol::address(&elf.symbol_by_index(symbol).unwrap());
                    assert!(to >> 20 == section.address() >> 20, "a distance to the other piece");
                }
                other => panic!("{other:?}"),
            }
        }
        sizes.push(data.len() as u64);
        let small = lz::pack(&data);
        println!(
            "{name}: {} bytes, {} packed, {} addresses",
            data.len(),
            small.len(),
            at.len()
        );
        packed.extend(small);
        moves.extend(places(at));
    }
    sizes.push(piece(".room").size());
    println!("memory: {} bytes", sizes.iter().sum::<u64>());
    let mut data = Vec::new();
    for size in sizes {
        assert!(size <= MOST_MEMORY, "a piece of {size} bytes");
        data.extend((size as u32).to_be_bytes());
    }
    data.extend(packed);
    data.extend(moves);
    let launch = std::fs::read(launch).expect(launch);
    for (name, kind, extension, content) in [("elements", PROGRAM, "89z", launch), ("elemdata", OTHER, "89y", data)] {
        let made = file(name, kind, &content);
        println!("{name}.{extension}: {} bytes", made.len());
        std::fs::write(Path::new(out).join(format!("{name}.{extension}")), made).unwrap();
    }
}
