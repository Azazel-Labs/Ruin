//! Parsing how an element shows its images: `object-fit`, `object-position`, `image-rendering` and
//! `image-orientation`.

use super::*;

/// Parses image property `name` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    out.push(match name {
        "object-fit" => Decl::ObjectFit(match i.ident().map(lowercase).as_deref() {
            Some("fill") => ObjectFit::Fill,
            Some("contain") => ObjectFit::Contain,
            Some("cover") => ObjectFit::Cover,
            Some("none") => ObjectFit::None,
            Some("scale-down") => ObjectFit::ScaleDown,
            _ => return Err(None),
        }),
        "object-position" => Decl::ObjectPosition(position(i).ok_or(None)?),
        "image-rendering" => Decl::ImageRendering(match i.ident().map(lowercase).as_deref() {
            Some("auto") | Some("smooth") | Some("high-quality") => ImageRendering::Auto,
            Some("pixelated") | Some("crisp-edges") => ImageRendering::Pixelated,
            _ => return Err(None),
        }),
        _ => {
            if i.eat_ident("from-image") {
                Decl::ImageOrientation(ImageOrientation::FromImage)
            } else if i.eat_ident("none") {
                Decl::ImageOrientation(ImageOrientation::None)
            } else if i.angle().is_some() || i.eat_ident("flip") {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "turning an image by an angle or flipping it is deprecated in CSS; use `transform`",
                }));
            } else {
                return Err(None);
            }
        }
    });
    Ok(())
}
