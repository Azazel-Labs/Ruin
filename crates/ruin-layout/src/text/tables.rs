//! Reading a font file's tables.

pub(super) fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let b = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}

pub(super) fn i16_at(data: &[u8], at: usize) -> Option<i16> {
    u16_at(data, at).map(|v| v as i16)
}

pub(super) fn u32_at(data: &[u8], at: usize) -> Option<usize> {
    Some((usize::from(u16_at(data, at)?) << 16) | usize::from(u16_at(data, at + 2)?))
}

/// Where table `tag` of the `index`th font in `data` starts, which is in `data`.
pub(super) fn table_at(data: &[u8], index: u32, tag: &[u8; 4]) -> Option<usize> {
    let font = if data.get(..4)? == b"ttcf" {
        u32_at(data, 12 + 4 * index as usize)?
    } else {
        0
    };
    data.get(font..)?;
    let count = usize::from(u16_at(data, font + 4)?);
    (0..count)
        .find_map(|i| {
            let record = font + 12 + 16 * i;
            (data.get(record..record + 4)? == tag).then(|| u32_at(data, record + 8))?
        })
        .filter(|&at| at < data.len())
}
