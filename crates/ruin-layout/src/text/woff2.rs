//! Font files as the shaper reads them: TrueType and OpenType as they are, WOFF unpacked, WOFF2 decompressed and its tables
//! rebuilt (<https://www.w3.org/TR/WOFF2/>).

use ruin_css::sort::Sort as _;
use std::borrow::Cow;
use std::io::Read;

mod woff1;

/// A font file's TrueType or OpenType bytes: `bytes` themselves for a `.ttf`, `.otf` or `.ttc`, decoded for a
/// WOFF or WOFF2 file. Returns an error for other formats and broken web fonts.
pub fn font_file(bytes: &[u8]) -> Result<Cow<'_, [u8]>, String> {
    match bytes.get(..4) {
        Some([0, 1, 0, 0] | b"OTTO" | b"true" | b"ttcf") => Ok(Cow::Borrowed(bytes)),
        Some(b"wOF2") => match decode(bytes) {
            Some(Ok(font)) => Ok(Cow::Owned(font)),
            Some(Err(why)) => Err(format!("a broken WOFF2 file: {why}")),
            None => Err("a broken WOFF2 file".to_string()),
        },
        Some(b"wOFF") => woff1::decode(bytes)
            .map(Cow::Owned)
            .ok_or_else(|| "a broken WOFF 1 file".to_string()),
        _ => Err("not a font file (TrueType, OpenType, WOFF or WOFF2)".to_string()),
    }
}

/// The most a web font may decompress to: far more than any real font, so a hostile file can't take the
/// memory.
const MOST_BYTES: usize = 256 << 20;

/// The tags a table directory entry names by index.
const KNOWN_TAGS: [&[u8; 4]; 63] = [
    b"cmap", b"head", b"hhea", b"hmtx", b"maxp", b"name", b"OS/2", b"post", b"cvt ", b"fpgm", b"glyf", b"loca",
    b"prep", b"CFF ", b"VORG", b"EBDT", b"EBLC", b"gasp", b"hdmx", b"kern", b"LTSH", b"PCLT", b"VDMX", b"vhea",
    b"vmtx", b"BASE", b"GDEF", b"GPOS", b"GSUB", b"EBSC", b"JSTF", b"MATH", b"CBDT", b"CBLC", b"COLR", b"CPAL",
    b"SVG ", b"sbix", b"acnt", b"avar", b"bdat", b"bloc", b"bsln", b"cvar", b"fdsc", b"feat", b"fmtx", b"fvar",
    b"gvar", b"hsty", b"just", b"lcar", b"mort", b"morx", b"opbd", b"prop", b"trak", b"Zapf", b"Silf", b"Glat",
    b"Gloc", b"Feat", b"Sill",
];

/// Reads big-endian numbers off the front of bytes.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }

    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_be_bytes(self.bytes(2)?.try_into().ok()?))
    }

    fn i16(&mut self) -> Option<i16> {
        Some(self.u16()? as i16)
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_be_bytes(self.bytes(4)?.try_into().ok()?))
    }

    /// A `UIntBase128`: seven bits a byte, the high bit saying more follow, at most five.
    fn base128(&mut self) -> Option<u32> {
        let mut v: u32 = 0;
        for i in 0..5 {
            let b = self.u8()?;
            if i == 0 && b == 0x80 {
                return None;
            }
            v = v.checked_mul(128)? | u32::from(b & 0x7F);
            if b & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }

    /// A `255UInt16`.
    fn u255(&mut self) -> Option<u16> {
        Some(match self.u8()? {
            253 => self.u16()?,
            255 => u16::from(self.u8()?) + 253,
            254 => u16::from(self.u8()?) + 506,
            b => u16::from(b),
        })
    }
}

/// A table as the directory gives it.
struct Entry {
    tag: [u8; 4],
    /// Its length once rebuilt.
    length: u32,
    /// Its length in the decompressed stream.
    stored: u32,
    transformed: bool,
}

/// Whether a file's blocks follow each other as the standard has them, each on four bytes, with nothing between them nor
/// after the last: its tables, which end at `tables_end`, then its metadata and private data where it has them. `blocks`
/// are those two, each its offset and length.
fn blocks_fit(file: usize, tables_end: usize, blocks: [(u32, u32); 2]) -> bool {
    let mut end = tables_end.next_multiple_of(4);
    for (offset, length) in blocks {
        if offset == 0 {
            continue;
        }
        if offset as usize != end {
            return false;
        }
        match end.checked_add(length as usize).filter(|&e| e <= file) {
            Some(e) => end = e.next_multiple_of(4),
            None => return false,
        }
    }
    end == file.next_multiple_of(4)
}

/// The font in a WOFF2 file, or why the standard says to refuse it. `None` for one that ends early or makes no sense.
fn decode(file: &[u8]) -> Option<Result<Vec<u8>, &'static str>> {
    let mut r = Reader(file);
    r.bytes(4)?;
    let flavor = r.u32()?;
    if flavor == u32::from_be_bytes(*b"ttcf") {
        return None;
    }
    if r.u32()? as usize != file.len() {
        return Some(Err("it isn't as long as it says"));
    }
    let count = r.u16()?;
    if count == 0 || count > u16::MAX / 16 {
        return None;
    }
    r.u16()?;
    let _sfnt_size = r.u32()?;
    let compressed = r.u32()? as usize;
    r.bytes(4)?;
    let metadata = (r.u32()?, r.u32()?);
    r.u32()?;
    let private = (r.u32()?, r.u32()?);
    let mut entries = Vec::with_capacity(usize::from(count));
    for _ in 0..count {
        let flags = r.u8()?;
        let tag = match flags & 0x3F {
            63 => r.bytes(4)?.try_into().ok()?,
            i => *KNOWN_TAGS[usize::from(i)],
        };
        let version = flags >> 6;
        let length = r.base128()?;
        // glyf and loca are transformed by version 0 (3 is none); the rest by any but 0.
        let transformed = if &tag == b"glyf" || &tag == b"loca" {
            version == 0
        } else {
            version != 0
        };
        let stored = if transformed { r.base128()? } else { length };
        entries.push(Entry {
            tag,
            length,
            stored,
            transformed,
        });
    }
    let total = entries
        .iter()
        .try_fold(0usize, |t, e| t.checked_add(e.stored as usize))?;
    if total > MOST_BYTES {
        return None;
    }
    let tables = r.bytes(compressed)?;
    if !blocks_fit(file.len(), file.len() - r.0.len(), [metadata, private]) {
        return Some(Err("its parts overlap, or have something between them"));
    }
    let mut data = Vec::with_capacity(total + 1);
    // One byte more than there should be, to see whether there is one.
    brotli_decompressor::Decompressor::new(tables, 4096)
        .take(total as u64 + 1)
        .read_to_end(&mut data)
        .ok()?;
    if data.len() != total {
        return Some(Err("its tables aren't as long as it says"));
    }
    // Each table's bytes as stored.
    let mut at = 0;
    let stored: Vec<&[u8]> = entries
        .iter()
        .map(|e| {
            let s = &data[at..at + e.stored as usize];
            at += e.stored as usize;
            s
        })
        .collect();
    let find = |tag: &[u8; 4]| entries.iter().position(|e| &e.tag == tag);
    let mut tables: Vec<([u8; 4], Vec<u8>)> = Vec::with_capacity(entries.len());
    // glyf and loca, rebuilt together, and the glyphs' left edges for hmtx.
    let mut x_mins = Vec::new();
    let mut loca_format = None;
    if let Some(g) = find(b"glyf").filter(|&g| entries[g].transformed) {
        let (glyf, loca, mins, format) = glyf(stored[g])?;
        // loca is made of glyf alone, and its length is known.
        let l = &entries[find(b"loca")?];
        if !l.transformed || l.stored != 0 || l.length as usize != loca.len() {
            return Some(Err("its `loca` table isn't what its glyphs make it"));
        }
        tables.push((*b"glyf", glyf));
        tables.push((*b"loca", loca));
        x_mins = mins;
        loca_format = Some(format);
    }
    for (e, s) in entries.iter().zip(&stored) {
        if (&e.tag == b"glyf" || &e.tag == b"loca") && loca_format.is_some() {
            continue;
        }
        let mut bytes = if e.transformed {
            if &e.tag != b"hmtx" {
                return None;
            }
            let hhea = stored[find(b"hhea")?];
            let metrics = u16::from_be_bytes(hhea.get(34..36)?.try_into().ok()?);
            hmtx(s, metrics, &x_mins)?
        } else {
            s.to_vec()
        };
        if &e.tag == b"head" {
            // Its checksum adjustment is worked out afresh, and its loca format is the rebuilt loca's.
            bytes.get_mut(8..12)?.fill(0);
            if let Some(format) = loca_format {
                bytes.get_mut(50..52)?.copy_from_slice(&format.to_be_bytes());
            }
        }
        if !e.transformed && bytes.len() != e.length as usize {
            return None;
        }
        tables.push((e.tag, bytes));
    }
    Some(Ok(sfnt(flavor, tables)))
}

/// A rebuilt glyf table, with loca, each glyph's `xMin` and loca's format (0 for short).
type Glyf = (Vec<u8>, Vec<u8>, Vec<i16>, u16);

/// The glyf table rebuilt from its transform.
fn glyf(t: &[u8]) -> Option<Glyf> {
    let mut h = Reader(t);
    h.u16()?;
    let options = h.u16()?;
    let glyphs = usize::from(h.u16()?);
    let format = h.u16()?;
    let sizes: [usize; 7] = std::array::from_fn(|_| h.u32().map_or(usize::MAX, |s| s as usize));
    let mut take = |n: usize| h.bytes(n);
    let mut contours = Reader(take(sizes[0])?);
    let mut points = Reader(take(sizes[1])?);
    let mut flags = Reader(take(sizes[2])?);
    let mut stream = Reader(take(sizes[3])?);
    let mut composite = Reader(take(sizes[4])?);
    let bbox = take(sizes[5])?;
    let mut instructions = Reader(take(sizes[6])?);
    let overlaps = if options & 1 != 0 {
        take(glyphs.div_ceil(8))?
    } else {
        &[][..]
    };
    let bitmap_len = glyphs.div_ceil(32) * 4;
    let (bitmap, mut boxes) = (bbox.get(..bitmap_len)?, Reader(bbox.get(bitmap_len..)?));
    let has_box = |i: usize| bitmap[i / 8] & (0x80 >> (i % 8)) != 0;
    let (mut glyf, mut offsets, mut x_mins) = (Vec::new(), Vec::with_capacity(glyphs + 1), Vec::with_capacity(glyphs));
    for i in 0..glyphs {
        offsets.push(glyf.len());
        let n = contours.i16()?;
        let start = glyf.len();
        if n == 0 {
            if has_box(i) {
                return None;
            }
            x_mins.push(0);
            continue;
        }
        let explicit = if has_box(i) {
            Some([boxes.i16()?, boxes.i16()?, boxes.i16()?, boxes.i16()?])
        } else {
            None
        };
        if n < 0 {
            // Composite: its components as they are, then any instructions.
            let bounds = explicit?;
            let from = composite.0;
            let mut instructed = false;
            loop {
                let f = composite.u16()?;
                composite.u16()?;
                let args = if f & 0x0001 != 0 { 4 } else { 2 };
                let scale = if f & 0x0008 != 0 {
                    2
                } else if f & 0x0040 != 0 {
                    4
                } else if f & 0x0080 != 0 {
                    8
                } else {
                    0
                };
                composite.bytes(args + scale)?;
                instructed |= f & 0x0100 != 0;
                if f & 0x0020 == 0 {
                    break;
                }
            }
            let parts = &from[..from.len() - composite.0.len()];
            glyf.extend_from_slice(&(-1i16).to_be_bytes());
            for v in bounds {
                glyf.extend_from_slice(&v.to_be_bytes());
            }
            glyf.extend_from_slice(parts);
            if instructed {
                let len = stream.u255()?;
                glyf.extend_from_slice(&len.to_be_bytes());
                glyf.extend_from_slice(instructions.bytes(usize::from(len))?);
            }
            x_mins.push(bounds[0]);
        } else {
            // Simple: its contours' ends, its points from triplets, then its instructions.
            let mut ends = Vec::with_capacity(n as usize);
            let mut total: u32 = 0;
            for _ in 0..n {
                total += u32::from(points.u255()?);
                ends.push(u16::try_from(total.checked_sub(1)?).ok()?);
            }
            let (mut pts, mut x, mut y) = (Vec::with_capacity(total as usize), 0i32, 0i32);
            for _ in 0..total {
                let flag = flags.u8()?;
                let (dx, dy) = triplet(flag & 0x7F, &mut stream)?;
                x = x.checked_add(dx)?;
                y = y.checked_add(dy)?;
                pts.push((x, y, flag & 0x80 == 0));
            }
            let len = stream.u255()?;
            let code = instructions.bytes(usize::from(len))?;
            let bounds = match explicit {
                Some(b) => b,
                None => {
                    let fit = |v: i32| i16::try_from(v).ok();
                    [
                        fit(pts.iter().map(|p| p.0).min()?)?,
                        fit(pts.iter().map(|p| p.1).min()?)?,
                        fit(pts.iter().map(|p| p.0).max()?)?,
                        fit(pts.iter().map(|p| p.1).max()?)?,
                    ]
                }
            };
            glyf.extend_from_slice(&n.to_be_bytes());
            for v in bounds {
                glyf.extend_from_slice(&v.to_be_bytes());
            }
            for e in ends {
                glyf.extend_from_slice(&e.to_be_bytes());
            }
            glyf.extend_from_slice(&len.to_be_bytes());
            glyf.extend_from_slice(code);
            let overlap = overlaps.get(i / 8).is_some_and(|b| b & (0x80 >> (i % 8)) != 0);
            simple_points(&pts, overlap, &mut glyf)?;
            x_mins.push(bounds[0]);
        }
        // Each glyph starts on four bytes.
        while (glyf.len() - start) % 4 != 0 {
            glyf.push(0);
        }
    }
    offsets.push(glyf.len());
    let mut loca = Vec::new();
    for o in offsets {
        if format == 0 {
            loca.extend_from_slice(&u16::try_from(o / 2).ok()?.to_be_bytes());
        } else {
            loca.extend_from_slice(&u32::try_from(o).ok()?.to_be_bytes());
        }
    }
    Some((glyf, loca, x_mins, format))
}

/// A point's move from its triplet: its flag (without the on-curve bit) and the bytes after it in `s`.
fn triplet(f: u8, s: &mut Reader<'_>) -> Option<(i32, i32)> {
    let sign = |bit: u8, v: i32| if bit & 1 != 0 { v } else { -v };
    let f32_ = i32::from(f);
    Some(if f < 10 {
        (0, sign(f, ((f32_ & 14) << 7) + i32::from(s.u8()?)))
    } else if f < 20 {
        (sign(f, (((f32_ - 10) & 14) << 7) + i32::from(s.u8()?)), 0)
    } else if f < 84 {
        let (b0, b1) = (f32_ - 20, i32::from(s.u8()?));
        (
            sign(f, 1 + (b0 & 0x30) + (b1 >> 4)),
            sign(f >> 1, 1 + ((b0 & 0x0C) << 2) + (b1 & 0x0F)),
        )
    } else if f < 120 {
        let b0 = f32_ - 84;
        let (b1, b2) = (i32::from(s.u8()?), i32::from(s.u8()?));
        (
            sign(f, 1 + ((b0 / 12) << 8) + b1),
            sign(f >> 1, 1 + (((b0 % 12) >> 2) << 8) + b2),
        )
    } else if f < 124 {
        let (b1, b2, b3) = (i32::from(s.u8()?), i32::from(s.u8()?), i32::from(s.u8()?));
        (sign(f, (b1 << 4) + (b2 >> 4)), sign(f >> 1, ((b2 & 0x0F) << 8) + b3))
    } else {
        let b: [i32; 4] = std::array::from_fn(|_| s.u8().map_or(-1, i32::from));
        if b.contains(&-1) {
            return None;
        }
        (sign(f, (b[0] << 8) + b[1]), sign(f >> 1, (b[2] << 8) + b[3]))
    })
}

/// A simple glyph's flags and coordinates, as glyf stores them, from its points (absolute, and whether on the
/// curve).
fn simple_points(pts: &[(i32, i32, bool)], overlap: bool, out: &mut Vec<u8>) -> Option<()> {
    let (mut flags, mut xs, mut ys) = (Vec::with_capacity(pts.len()), Vec::new(), Vec::new());
    let (mut px, mut py) = (0, 0);
    for (k, &(x, y, on)) in pts.iter().enumerate() {
        let mut flag = u8::from(on);
        if overlap && k == 0 {
            flag |= 0x40;
        }
        let coord = |d: i32, short: u8, same: u8, out: &mut Vec<u8>| -> Option<u8> {
            if d == 0 {
                Some(same)
            } else if (-255..=255).contains(&d) {
                out.push(d.unsigned_abs() as u8);
                Some(short | if d > 0 { same } else { 0 })
            } else {
                out.extend_from_slice(&i16::try_from(d).ok()?.to_be_bytes());
                Some(0)
            }
        };
        flag |= coord(x - px, 0x02, 0x10, &mut xs)?;
        flag |= coord(y - py, 0x04, 0x20, &mut ys)?;
        (px, py) = (x, y);
        flags.push(flag);
    }
    // Runs of a flag repeated.
    let mut k = 0;
    while k < flags.len() {
        let mut run = 1;
        while k + run < flags.len() && flags[k + run] == flags[k] && run < 256 {
            run += 1;
        }
        if run > 2 {
            out.push(flags[k] | 0x08);
            out.push((run - 1) as u8);
        } else {
            out.extend(std::iter::repeat_n(flags[k], run));
        }
        k += run;
    }
    out.extend_from_slice(&xs);
    out.extend_from_slice(&ys);
    Some(())
}

/// The hmtx table rebuilt from its transform: advances, and the left side bearings it left out from the glyphs'
/// `xMin`.
fn hmtx(t: &[u8], metrics: u16, x_mins: &[i16]) -> Option<Vec<u8>> {
    let mut r = Reader(t);
    let flags = r.u8()?;
    // One or both of the two bits, as otherwise nothing is left out. The rest are for standards to come.
    if !(1..=3).contains(&flags) {
        return None;
    }
    let (metrics, glyphs) = (usize::from(metrics), x_mins.len());
    if metrics == 0 || metrics > glyphs {
        return None;
    }
    let advances: Vec<u16> = (0..metrics).map(|_| r.u16()).collect::<Option<_>>()?;
    let lsbs: Vec<i16> = if flags & 1 != 0 {
        x_mins[..metrics].to_vec()
    } else {
        (0..metrics).map(|_| r.i16()).collect::<Option<_>>()?
    };
    let rest: Vec<i16> = if flags & 2 != 0 {
        x_mins[metrics..].to_vec()
    } else {
        (metrics..glyphs).map(|_| r.i16()).collect::<Option<_>>()?
    };
    let mut out = Vec::with_capacity(metrics * 4 + rest.len() * 2);
    for (a, l) in advances.iter().zip(&lsbs) {
        out.extend_from_slice(&a.to_be_bytes());
        out.extend_from_slice(&l.to_be_bytes());
    }
    for l in rest {
        out.extend_from_slice(&l.to_be_bytes());
    }
    Some(out)
}

/// The sfnt offset table. Both web formats omit these search fields.
fn sfnt_header(out: &mut Vec<u8>, flavor: u32, n: u16) {
    let pow = 15 - n.leading_zeros() as u16;
    let range = (1u16 << pow) * 16;
    out.extend_from_slice(&flavor.to_be_bytes());
    for v in [n, range, pow, n * 16 - range] {
        out.extend_from_slice(&v.to_be_bytes());
    }
}

/// An sfnt of `tables`, sorted by tag, each on four bytes, with their checksums and head's adjustment.
fn sfnt(flavor: u32, mut tables: Vec<([u8; 4], Vec<u8>)>) -> Vec<u8> {
    tables.order_by_key(|t| t.0);
    let mut out = Vec::new();
    sfnt_header(&mut out, flavor, tables.len() as u16);
    let mut offset = 12 + 16 * tables.len();
    for (tag, bytes) in &tables {
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum(bytes).to_be_bytes());
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        offset += bytes.len().next_multiple_of(4);
    }
    let mut head = None;
    for (tag, bytes) in &tables {
        if tag == b"head" {
            head = Some(out.len());
        }
        out.extend_from_slice(bytes);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    if let Some(at) = head.filter(|&at| out.len() >= at + 12) {
        let adjust = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        out[at + 8..at + 12].copy_from_slice(&adjust.to_be_bytes());
    }
    out
}

/// An sfnt table's checksum: its big-endian words summed, the last padded with zeros.
fn checksum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0u32, |sum, c| {
        let mut w = [0u8; 4];
        w[..c.len()].copy_from_slice(c);
        sum.wrapping_add(u32::from_be_bytes(w))
    })
}

#[cfg(test)]
mod tests;
