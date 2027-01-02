//! WOFF 1 keeps the original sfnt tables, optionally zlib-compressed one by one.
//! Validate the complete directory before allocating the output. Decode each
//! table straight into its final position. See <https://www.w3.org/TR/WOFF/>.

use super::*;

struct Table {
    index: usize,
    offset: usize,
    stored: usize,
    size: usize,
}

/// An sfnt with the tables in physical file order and its directory in tag order.
pub(super) fn decode(file: &[u8]) -> Option<Vec<u8>> {
    let mut r = Reader(file);
    r.bytes(4)?;
    let flavor = r.u32()?;
    if !matches!(&flavor.to_be_bytes(), [0, 1, 0, 0] | b"OTTO" | b"true") || r.u32()? as usize != file.len() {
        return None;
    }
    let n = r.u16()?;
    if r.u16()? != 0 {
        return None;
    }
    let size = r.u32()? as usize;
    if n == 0 || n > u16::MAX / 16 || size > MOST_BYTES {
        return None;
    }
    r.bytes(4)?; // font version
    let metadata = (r.u32()?, r.u32()?);
    let meta_size = r.u32()?;
    let private = (r.u32()?, r.u32()?);
    if (metadata.0 == 0 && (metadata.1 != 0 || meta_size != 0)) || (private.0 == 0 && private.1 != 0) {
        return None;
    }

    let count = usize::from(n);
    let mut tables = Vec::with_capacity(count);
    let mut needed = 12 + 16 * count;
    let mut last = None;
    for index in 0..count {
        let tag = r.u32()?;
        let offset = r.u32()? as usize;
        let stored = r.u32()? as usize;
        let length = r.u32()? as usize;
        r.u32()?; // original table checksum, copied with its tag below
        if last.is_some_and(|prev| tag <= prev) || stored > length || length > MOST_BYTES {
            return None;
        }
        last = Some(tag);
        needed = needed.checked_add(length.next_multiple_of(4))?;
        tables.push(Table {
            index,
            offset,
            stored,
            size: length,
        });
    }
    if needed != size {
        return None;
    }
    tables.order_by_key(|t| (t.offset, t.stored));
    let mut end = 44 + count * 20;
    for t in &tables {
        if t.offset != end {
            return None;
        }
        end = end.checked_add(t.stored)?.checked_next_multiple_of(4)?;
        if end > file.len() {
            return None;
        }
    }
    if !blocks_fit(file.len(), end, [metadata, private]) {
        return None;
    }

    // Leave one extra byte for detecting output overruns at the end of a stream.
    let mut out = Vec::with_capacity(size + 1);
    sfnt_header(&mut out, flavor, n);
    out.resize(12 + 16 * count, 0);
    for t in tables {
        let at = out.len();
        let entry = &file[44 + 20 * t.index..][..20];
        let dest = &mut out[12 + 16 * t.index..][..16];
        dest[..4].copy_from_slice(&entry[..4]);
        dest[4..8].copy_from_slice(&entry[16..20]);
        dest[8..12].copy_from_slice(&(at as u32).to_be_bytes());
        dest[12..].copy_from_slice(&entry[12..16]);
        let data = &file[t.offset..][..t.stored];
        if t.stored == t.size {
            out.extend_from_slice(data);
        } else {
            let mut decoder = fdeflate::Decompressor::new();
            out.resize(at + t.size + 1, 0);
            let (used, written) = decoder.read(data, &mut out[at..], 0, true).ok()?;
            if !decoder.is_done() || written != t.size || used != data.len() {
                return None;
            }
            out.truncate(at + written);
        }
        // head's checksum was computed with checkSumAdjustment set to zero.
        let mut sum = checksum(&out[at..]);
        if &entry[..4] == b"head" {
            let adjust = u32::from_be_bytes(out.get(at + 8..at + 12)?.try_into().ok()?);
            sum = sum.wrapping_sub(adjust);
        }
        if sum.to_be_bytes() != entry[16..20] {
            return None;
        }
        out.resize(out.len().next_multiple_of(4), 0);
    }
    Some(out)
}
