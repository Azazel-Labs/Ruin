//! Reading a font file's tables, where Glyphux has no way to ask.

use super::*;

pub(crate) fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let b = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}

pub(crate) fn u32_at(data: &[u8], at: usize) -> Option<usize> {
    let b = data.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_be_bytes([b[0], b[1], b[2], b[3]])).ok()
}

/// Where table `tag` of the `index`th font in `data` starts.
pub(crate) fn table_at(data: &[u8], index: u32, tag: &[u8; 4]) -> Option<usize> {
    let font = if data.get(..4)? == b"ttcf" {
        u32_at(data, 12 + 4 * index as usize)?
    } else {
        0
    };
    let count = usize::from(u16_at(data, font + 4)?);
    (0..count).find_map(|i| {
        let record = font + 12 + 16 * i;
        (data.get(record..record + 4)? == tag).then(|| u32_at(data, record + 8))?
    })
}

impl TextEngine {
    /// Whether `font` has the OpenType substitution feature `tag`, in any script.
    pub(crate) fn has_feature(&mut self, font: FontId, tag: [u8; 4]) -> bool {
        if let Some(&has) = self.features.get(&(font, tag)) {
            return has;
        }
        let has = self.instance_of.get(font.0 as usize).is_some_and(|&(face, _)| {
            lists_feature(&self.faces[face].data, self.faces[face].index, tag).unwrap_or(false)
        });
        self.features.insert((font, tag), has);
        has
    }
}

/// Whether the substitution table of the `index`th font in `data` lists feature `tag`.
fn lists_feature(data: &[u8], index: u32, tag: [u8; 4]) -> Option<bool> {
    let table = table_at(data, index, b"GSUB")?;
    let list = table + usize::from(u16_at(data, table + 6)?);
    let count = usize::from(u16_at(data, list)?);
    let tags = data.get(list + 2..)?.as_chunks::<6>().0.iter().take(count);
    Some(tags.into_iter().any(|r| r[..4] == tag))
}
