//! The game's textures as pictures on a page: `URuinViewBase::SetImageTexture`.

use std::collections::HashSet;
use std::sync::Arc;

use ruin::Document;
use ruin::image::{Image, Texels};

use crate::ViewBase;

/// What a texture's texels are, as `URuinViewBase::ImageTextures` adds it up.
const LINEAR: u32 = 1;
const STRAIGHT: u32 = 2;
const OPAQUE: u32 = 4;

/// Tells `doc` of the game's textures that are new, gone or another size, before its frame, or of `all` of them, and
/// `keys` of the keys they have. The C++ gives a line for each: `key width height levels flags address`, with key 0 for
/// one taken back.
pub fn flush(base: &impl ViewBase, doc: &mut Document, keys: &mut HashSet<u64>, all: bool) {
    for line in base.image_textures(all).lines() {
        let Some(given) = Given::read(line) else { continue };
        if given.key == 0 {
            doc.remove_image(given.src);
            continue;
        }
        match given.image() {
            Ok(image) => {
                keys.insert(given.key);
                doc.set_image(given.src, Arc::new(image));
            }
            Err(e) => ferreal::warn!("Ruin: can't draw the texture of {}: {e}", given.src),
        }
    }
}

/// A texture the game gave to an address of the page's.
#[derive(Debug, PartialEq)]
struct Given<'a> {
    key: u64,
    size: (u32, u32),
    levels: u32,
    flags: u32,
    src: &'a str,
}

impl Given<'_> {
    fn read(line: &str) -> Option<Given<'_>> {
        let mut parts = line.splitn(6, ' ');
        let mut number = || parts.next()?.parse::<u64>().ok();
        let key = number()?;
        let mut small = || number().and_then(|n| u32::try_from(n).ok());
        let (size, levels, flags) = ((small()?, small()?), small()?, small()?);
        Some(Given {
            key,
            size,
            levels,
            flags,
            src: parts.next()?,
        })
    }

    fn image(&self) -> Result<Image, ruin::image::Error> {
        let texels = Texels {
            levels: self.levels,
            linear: self.flags & LINEAR != 0,
            straight: self.flags & STRAIGHT != 0,
            opaque: self.flags & OPAQUE != 0,
        };
        Ok(Image::external(self.size.0, self.size.1, self.key)?.with_texels(texels))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_the_games_textures_reads_with_spaces_in_its_address() {
        let given = Given::read("7 640 360 3 5 textures/the bridge.png").unwrap();
        assert_eq!((given.key, given.size, given.levels), (7, (640, 360), 3));
        assert_eq!(given.src, "textures/the bridge.png");
        let texels = given.image().unwrap().texels();
        assert!(texels.linear && texels.opaque && !texels.straight);
        assert_eq!(Given::read("7 640 360"), None);
        assert_eq!(Given::read(""), None);
    }
}
